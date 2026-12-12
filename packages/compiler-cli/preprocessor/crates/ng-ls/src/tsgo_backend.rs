//! Pluggable TS7 (`tsgo`) backend trait and transports (`TsGoBackend`).
//!
//! - [`ChildTsGoLspBackend`]: spawns & drives `tsgo --lsp --stdio` directly (standard LSP mode,
//!   matching today's `TsGoFacade` on TS 7.1 RC, plus optional `custom/initializeAPISession` for
//!   `getDefaultProjectForFile`).
//! - [`RelayTsGoLspBackend`]: relays LSP requests through an outer VS Code extension connection
//!   via `angular/sendTsServerRequest` / `angular/sendTsServerNotification`, compatible with
//!   `ngp-vscode-ng-language-service/client/src/extension.ts`.
//! - [`NoopTsGoBackend`]: zero-TS7 fallback for pure-Rust mode and offline unit tests.

use crate::jsonrpc::JsonRpcClient;
use crate::lsp_types::{
    path_to_uri, CompletionItem, CompletionList, DefinitionTarget, Diagnostic, Hover, Location,
    Position, Range, SignatureHelp, SignatureHelpContext, WorkspaceEdit,
};
use crate::quick_info_built_ins::StructuralQuickInfo;
use crate::text::canonicalize_path;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

/// Abstract TS7 type-checking and language-service query backend.
///
/// Today backed by standard LSP calls against `tsgo --lsp` (`didOpen`/`didChange` + LSP requests,
/// matching `TsGoFacade` in `packages/compiler-cli/preprocessor/language-service/src/facade.ts`),
/// and structured so a post-7.1 `internal/api` (`PR #65815` + `RequestFileSystem` `KindLayer`)
/// implementation swaps in cleanly without changing any Angular handler.
pub trait TsGoBackend: Send + Sync {
    /// Ensures a virtual `.ngtypecheck.ts` document is open and up to date in TS7.
    fn ensure_document(&self, file_path: &str, text: &str) -> Result<(), String>;

    fn is_document_open(&self, file_path: &str) -> bool;

    fn get_definition_at_position(
        &self,
        file_path: &str,
        position: Position,
    ) -> Result<Option<Vec<DefinitionTarget>>, String>;

    fn get_type_definition_at_position(
        &self,
        file_path: &str,
        position: Position,
    ) -> Result<Option<Vec<DefinitionTarget>>, String>;

    fn get_quick_info_at_position(
        &self,
        file_path: &str,
        position: Position,
    ) -> Result<Option<StructuralQuickInfo>, String>;

    fn get_references_at_position(
        &self,
        file_path: &str,
        position: Position,
        include_declaration: bool,
    ) -> Result<Option<Vec<Location>>, String>;

    fn prepare_rename(&self, file_path: &str, position: Position) -> Result<Option<Range>, String>;

    fn rename(
        &self,
        file_path: &str,
        position: Position,
        new_name: &str,
    ) -> Result<Option<WorkspaceEdit>, String>;

    fn get_diagnostics(&self, file_path: &str) -> Result<Vec<Diagnostic>, String>;

    fn get_completions_at_position(
        &self,
        file_path: &str,
        position: Position,
    ) -> Result<Option<CompletionList>, String>;

    fn resolve_completion_item(
        &self,
        item: &CompletionItem,
    ) -> Result<Option<CompletionItem>, String>;

    fn get_signature_help_at_position(
        &self,
        file_path: &str,
        position: Position,
        context: Option<&SignatureHelpContext>,
    ) -> Result<Option<SignatureHelp>, String>;

    /// Resolves the owning `tsconfig.json` path for `file_path` via TS7's API session, if connected.
    fn get_default_project_for_file(&self, _file_path: &str) -> Result<Option<String>, String> {
        Ok(None)
    }

    /// Sends a raw LSP notification (e.g. forwarding `didOpen`/`didChange`/`didClose` on `.ts` files).
    fn send_raw_notification(&self, _method: &str, _params: Value) -> Result<(), String> {
        Ok(())
    }
}

/// Shared state tracking virtual document versions pushed via `didOpen`/`didChange`.
#[derive(Default)]
struct VirtualDocTracker {
    versions: HashMap<String, i32>,
    contents: HashMap<String, String>,
}

/// Generic LSP-over-RPC transport shared by [`ChildTsGoLspBackend`] and [`RelayTsGoLspBackend`].
pub struct LspRpcTransport {
    send_request: Arc<dyn Fn(&str, Value) -> Result<Value, String> + Send + Sync>,
    send_notification: Arc<dyn Fn(&str, Value) -> Result<(), String> + Send + Sync>,
    docs: Mutex<VirtualDocTracker>,
}

impl LspRpcTransport {
    pub fn new(
        send_request: Arc<dyn Fn(&str, Value) -> Result<Value, String> + Send + Sync>,
        send_notification: Arc<dyn Fn(&str, Value) -> Result<(), String> + Send + Sync>,
    ) -> Self {
        Self {
            send_request,
            send_notification,
            docs: Mutex::new(VirtualDocTracker::default()),
        }
    }

    fn to_uri(file_path: &str) -> String {
        if file_path.starts_with("file://") {
            return file_path.to_string();
        }
        path_to_uri(&canonicalize_path(file_path))
    }
}

impl TsGoBackend for LspRpcTransport {
    fn ensure_document(&self, file_path: &str, text: &str) -> Result<(), String> {
        let uri = Self::to_uri(file_path);
        let mut tracker = self.docs.lock().unwrap();
        if let Some(&existing_ver) = tracker.versions.get(&uri) {
            if tracker.contents.get(&uri).map(String::as_str) != Some(text) {
                let version = existing_ver + 1;
                tracker.versions.insert(uri.clone(), version);
                tracker.contents.insert(uri.clone(), text.to_string());
                drop(tracker);
                (self.send_notification)(
                    "textDocument/didChange",
                    json!({
                        "textDocument": { "uri": uri, "version": version },
                        "contentChanges": [{ "text": text }],
                    }),
                )?;
            }
        } else {
            let version = 1;
            tracker.versions.insert(uri.clone(), version);
            tracker.contents.insert(uri.clone(), text.to_string());
            drop(tracker);
            (self.send_notification)(
                "textDocument/didOpen",
                json!({
                    "textDocument": {
                        "uri": uri,
                        "languageId": "typescript",
                        "version": version,
                        "text": text,
                    }
                }),
            )?;
        }
        Ok(())
    }

    fn is_document_open(&self, file_path: &str) -> bool {
        let uri = Self::to_uri(file_path);
        self.docs.lock().unwrap().versions.contains_key(&uri)
    }

    fn get_definition_at_position(
        &self,
        file_path: &str,
        position: Position,
    ) -> Result<Option<Vec<DefinitionTarget>>, String> {
        let uri = Self::to_uri(file_path);
        let val = (self.send_request)(
            "textDocument/definition",
            json!({ "textDocument": { "uri": uri }, "position": position }),
        )?;
        Ok(normalize_locations(val))
    }

    fn get_type_definition_at_position(
        &self,
        file_path: &str,
        position: Position,
    ) -> Result<Option<Vec<DefinitionTarget>>, String> {
        let uri = Self::to_uri(file_path);
        let val = (self.send_request)(
            "textDocument/typeDefinition",
            json!({ "textDocument": { "uri": uri }, "position": position }),
        )?;
        Ok(normalize_locations(val))
    }

    fn get_quick_info_at_position(
        &self,
        file_path: &str,
        position: Position,
    ) -> Result<Option<StructuralQuickInfo>, String> {
        let uri = Self::to_uri(file_path);
        let val = (self.send_request)(
            "textDocument/hover",
            json!({ "textDocument": { "uri": uri }, "position": position }),
        )?;
        if val.is_null() {
            return Ok(None);
        }
        let hover: Hover = serde_json::from_value(val).map_err(|e| e.to_string())?;
        Ok(Some(map_hover_response(&hover)))
    }

    fn get_references_at_position(
        &self,
        file_path: &str,
        position: Position,
        include_declaration: bool,
    ) -> Result<Option<Vec<Location>>, String> {
        let uri = Self::to_uri(file_path);
        let val = (self.send_request)(
            "textDocument/references",
            json!({
                "textDocument": { "uri": uri },
                "position": position,
                "context": { "includeDeclaration": include_declaration },
            }),
        )?;
        if val.is_null() {
            return Ok(None);
        }
        let locs: Vec<Location> = serde_json::from_value(val).map_err(|e| e.to_string())?;
        Ok(Some(locs))
    }

    fn prepare_rename(&self, file_path: &str, position: Position) -> Result<Option<Range>, String> {
        let uri = Self::to_uri(file_path);
        let val = (self.send_request)(
            "textDocument/prepareRename",
            json!({ "textDocument": { "uri": uri }, "position": position }),
        )?;
        if val.is_null() {
            return Ok(None);
        }
        if let Some(range_val) = val.get("range") {
            let r: Range = serde_json::from_value(range_val.clone()).map_err(|e| e.to_string())?;
            return Ok(Some(r));
        }
        if val.get("start").is_some() && val.get("end").is_some() {
            let r: Range = serde_json::from_value(val).map_err(|e| e.to_string())?;
            return Ok(Some(r));
        }
        Ok(None)
    }

    fn rename(
        &self,
        file_path: &str,
        position: Position,
        new_name: &str,
    ) -> Result<Option<WorkspaceEdit>, String> {
        let uri = Self::to_uri(file_path);
        let val = (self.send_request)(
            "textDocument/rename",
            json!({
                "textDocument": { "uri": uri },
                "position": position,
                "newName": new_name,
            }),
        )?;
        if val.is_null() {
            return Ok(None);
        }
        let edit: WorkspaceEdit = serde_json::from_value(val).map_err(|e| e.to_string())?;
        Ok(Some(edit))
    }

    fn get_diagnostics(&self, file_path: &str) -> Result<Vec<Diagnostic>, String> {
        let uri = Self::to_uri(file_path);
        let val = (self.send_request)(
            "textDocument/diagnostic",
            json!({ "textDocument": { "uri": uri } }),
        )?;
        let Some(items) = val.get("items") else {
            return Ok(Vec::new());
        };
        serde_json::from_value(items.clone()).map_err(|e| e.to_string())
    }

    fn get_completions_at_position(
        &self,
        file_path: &str,
        position: Position,
    ) -> Result<Option<CompletionList>, String> {
        let uri = Self::to_uri(file_path);
        let val = (self.send_request)(
            "textDocument/completion",
            json!({ "textDocument": { "uri": uri }, "position": position }),
        )?;
        if val.is_null() {
            return Ok(None);
        }
        if val.is_array() {
            let items: Vec<CompletionItem> =
                serde_json::from_value(val).map_err(|e| e.to_string())?;
            return Ok(Some(CompletionList {
                is_incomplete: false,
                items,
            }));
        }
        let list: CompletionList = serde_json::from_value(val).map_err(|e| e.to_string())?;
        Ok(Some(list))
    }

    fn resolve_completion_item(
        &self,
        item: &CompletionItem,
    ) -> Result<Option<CompletionItem>, String> {
        if item.data.is_none() {
            return Ok(Some(item.clone()));
        }
        let val = (self.send_request)(
            "completionItem/resolve",
            serde_json::to_value(item).map_err(|e| e.to_string())?,
        )?;
        if val.is_null() {
            return Ok(Some(item.clone()));
        }
        let resolved: CompletionItem = serde_json::from_value(val).map_err(|e| e.to_string())?;
        Ok(Some(resolved))
    }

    fn get_signature_help_at_position(
        &self,
        file_path: &str,
        position: Position,
        context: Option<&SignatureHelpContext>,
    ) -> Result<Option<SignatureHelp>, String> {
        let uri = Self::to_uri(file_path);
        let mut params = json!({
            "textDocument": { "uri": uri },
            "position": position,
        });
        if let Some(ctx) = context {
            params["context"] = serde_json::to_value(ctx).map_err(|e| e.to_string())?;
        }
        let val = (self.send_request)("textDocument/signatureHelp", params)?;
        if val.is_null() {
            return Ok(None);
        }
        let help: SignatureHelp = serde_json::from_value(val).map_err(|e| e.to_string())?;
        Ok(Some(help))
    }

    fn send_raw_notification(&self, method: &str, params: Value) -> Result<(), String> {
        (self.send_notification)(method, params)
    }
}

/// Spawns and manages a real `tsgo --lsp --stdio` child process.
pub struct ChildTsGoLspBackend {
    transport: LspRpcTransport,
    child: Mutex<Child>,
}

impl ChildTsGoLspBackend {
    pub fn spawn(tsgo_bin: &Path, workspace_root: &Path) -> Result<Self, String> {
        let mut child = Command::new(tsgo_bin)
            .args(["--lsp", "--stdio"])
            .current_dir(workspace_root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("failed to spawn tsgo at {}: {e}", tsgo_bin.display()))?;

        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| "tsgo child missing stdin".to_string())?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "tsgo child missing stdout".to_string())?;

        let client = Arc::new(JsonRpcClient::start(stdout, stdin));
        let root_uri = path_to_uri(&canonicalize_path(&workspace_root.to_string_lossy()));

        // Perform LSP initialize + initialized handshake.
        client.send_request(
            "initialize",
            json!({
                "processId": std::process::id(),
                "rootUri": root_uri,
                "capabilities": {
                    "textDocument": {
                        "hover": { "contentFormat": ["markdown", "plaintext"] },
                        "completion": { "completionItem": { "snippetSupport": true } },
                        "diagnostic": {},
                    }
                },
                "workspaceFolders": [{ "uri": root_uri, "name": "workspace" }],
            }),
        )?;
        client.send_notification("initialized", json!({}))?;

        let req_client = client.clone();
        let notif_client = client;
        let transport = LspRpcTransport::new(
            Arc::new(move |m, p| req_client.send_request(m, p)),
            Arc::new(move |m, p| notif_client.send_notification(m, p)),
        );

        Ok(Self {
            transport,
            child: Mutex::new(child),
        })
    }
}

impl Drop for ChildTsGoLspBackend {
    fn drop(&mut self) {
        if let Ok(mut child) = self.child.lock() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl TsGoBackend for ChildTsGoLspBackend {
    fn ensure_document(&self, file_path: &str, text: &str) -> Result<(), String> {
        self.transport.ensure_document(file_path, text)
    }
    fn is_document_open(&self, file_path: &str) -> bool {
        self.transport.is_document_open(file_path)
    }
    fn get_definition_at_position(
        &self,
        file_path: &str,
        position: Position,
    ) -> Result<Option<Vec<DefinitionTarget>>, String> {
        self.transport
            .get_definition_at_position(file_path, position)
    }
    fn get_type_definition_at_position(
        &self,
        file_path: &str,
        position: Position,
    ) -> Result<Option<Vec<DefinitionTarget>>, String> {
        self.transport
            .get_type_definition_at_position(file_path, position)
    }
    fn get_quick_info_at_position(
        &self,
        file_path: &str,
        position: Position,
    ) -> Result<Option<StructuralQuickInfo>, String> {
        self.transport
            .get_quick_info_at_position(file_path, position)
    }
    fn get_references_at_position(
        &self,
        file_path: &str,
        position: Position,
        include_declaration: bool,
    ) -> Result<Option<Vec<Location>>, String> {
        self.transport
            .get_references_at_position(file_path, position, include_declaration)
    }
    fn prepare_rename(&self, file_path: &str, position: Position) -> Result<Option<Range>, String> {
        self.transport.prepare_rename(file_path, position)
    }
    fn rename(
        &self,
        file_path: &str,
        position: Position,
        new_name: &str,
    ) -> Result<Option<WorkspaceEdit>, String> {
        self.transport.rename(file_path, position, new_name)
    }
    fn get_diagnostics(&self, file_path: &str) -> Result<Vec<Diagnostic>, String> {
        self.transport.get_diagnostics(file_path)
    }
    fn get_completions_at_position(
        &self,
        file_path: &str,
        position: Position,
    ) -> Result<Option<CompletionList>, String> {
        self.transport
            .get_completions_at_position(file_path, position)
    }
    fn resolve_completion_item(
        &self,
        item: &CompletionItem,
    ) -> Result<Option<CompletionItem>, String> {
        self.transport.resolve_completion_item(item)
    }
    fn get_signature_help_at_position(
        &self,
        file_path: &str,
        position: Position,
        context: Option<&SignatureHelpContext>,
    ) -> Result<Option<SignatureHelp>, String> {
        self.transport
            .get_signature_help_at_position(file_path, position, context)
    }
    fn send_raw_notification(&self, method: &str, params: Value) -> Result<(), String> {
        self.transport.send_raw_notification(method, params)
    }
}

/// No-op backend for pure-Rust operation without a running `tsgo` process.
#[derive(Default)]
pub struct NoopTsGoBackend;

impl TsGoBackend for NoopTsGoBackend {
    fn ensure_document(&self, _file_path: &str, _text: &str) -> Result<(), String> {
        Ok(())
    }
    fn is_document_open(&self, _file_path: &str) -> bool {
        false
    }
    fn get_definition_at_position(
        &self,
        _file_path: &str,
        _position: Position,
    ) -> Result<Option<Vec<DefinitionTarget>>, String> {
        Ok(None)
    }
    fn get_type_definition_at_position(
        &self,
        _file_path: &str,
        _position: Position,
    ) -> Result<Option<Vec<DefinitionTarget>>, String> {
        Ok(None)
    }
    fn get_quick_info_at_position(
        &self,
        _file_path: &str,
        _position: Position,
    ) -> Result<Option<StructuralQuickInfo>, String> {
        Ok(None)
    }
    fn get_references_at_position(
        &self,
        _file_path: &str,
        _position: Position,
        _include_declaration: bool,
    ) -> Result<Option<Vec<Location>>, String> {
        Ok(None)
    }
    fn prepare_rename(
        &self,
        _file_path: &str,
        _position: Position,
    ) -> Result<Option<Range>, String> {
        Ok(None)
    }
    fn rename(
        &self,
        _file_path: &str,
        _position: Position,
        _new_name: &str,
    ) -> Result<Option<WorkspaceEdit>, String> {
        Ok(None)
    }
    fn get_diagnostics(&self, _file_path: &str) -> Result<Vec<Diagnostic>, String> {
        Ok(Vec::new())
    }
    fn get_completions_at_position(
        &self,
        _file_path: &str,
        _position: Position,
    ) -> Result<Option<CompletionList>, String> {
        Ok(None)
    }
    fn resolve_completion_item(
        &self,
        item: &CompletionItem,
    ) -> Result<Option<CompletionItem>, String> {
        Ok(Some(item.clone()))
    }
    fn get_signature_help_at_position(
        &self,
        _file_path: &str,
        _position: Position,
        _context: Option<&SignatureHelpContext>,
    ) -> Result<Option<SignatureHelp>, String> {
        Ok(None)
    }
}

fn normalize_locations(val: Value) -> Option<Vec<DefinitionTarget>> {
    if val.is_null() {
        return None;
    }
    let items: Vec<Value> = if let Some(arr) = val.as_array() {
        arr.clone()
    } else {
        vec![val]
    };
    if items.is_empty() {
        return None;
    }
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        if let Some(target_uri) = item.get("targetUri").and_then(Value::as_str) {
            let range_val = item
                .get("targetSelectionRange")
                .or_else(|| item.get("targetRange"))?;
            let range: Range = serde_json::from_value(range_val.clone()).ok()?;
            out.push(DefinitionTarget {
                uri: target_uri.to_string(),
                range,
            });
        } else if let Some(uri) = item.get("uri").and_then(Value::as_str) {
            let range: Range = serde_json::from_value(item.get("range")?.clone()).ok()?;
            out.push(DefinitionTarget {
                uri: uri.to_string(),
                range,
            });
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

pub fn map_hover_response(hover: &Hover) -> StructuralQuickInfo {
    let text = match &hover.contents {
        Value::String(s) => s.clone(),
        Value::Array(arr) => arr
            .iter()
            .filter_map(|v| {
                if let Some(s) = v.as_str() {
                    Some(s.to_string())
                } else {
                    v.get("value").and_then(Value::as_str).map(str::to_string)
                }
            })
            .collect::<Vec<_>>()
            .join("\n"),
        Value::Object(obj) => obj
            .get("value")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        _ => String::new(),
    };
    StructuralQuickInfo {
        text,
        kind: "unknown".to_string(),
    }
}
