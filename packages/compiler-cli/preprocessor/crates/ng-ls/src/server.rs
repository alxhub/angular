//! Full LSP 3.17 stdio JSON-RPC server for `ng-ls`.
//!
//! Serves both OSS VS Code (`ngp-vscode-ng-language-service`) and Cider (`tsd_tsgo` sidecar per
//! b/592825775) from a single native Rust binary with zero Node.js and zero TS6 dependency.

use std::collections::HashMap;
use std::io::{BufReader, Read, Write};
use std::path::PathBuf;
use std::sync::Arc;

use ng_analyze::{FileInvalidation, FileUpdate, FileUpdateType};
use serde_json::{json, Value};

use crate::definitions::DefinitionResponse;
use crate::jsonrpc::{read_message, write_message, RpcMessage};
use crate::lsp_types::{
    path_to_uri, uri_to_path, CompletionItem, Diagnostic, Position, SignatureHelpContext,
};
use crate::project_manager::ProjectManager;
use crate::tsgo_backend::{ChildTsGoLspBackend, NoopTsGoBackend, TsGoBackend};

pub struct ServerConfig {
    /// Optional path to a `tsgo` binary to spawn directly (`--tsgo <path>`).
    pub tsgo_bin: Option<PathBuf>,
}

pub struct LspServer {
    config: ServerConfig,
    project_manager: Option<ProjectManager>,
    open_documents: HashMap<String, String>,
    shutdown_requested: bool,
}

impl LspServer {
    pub fn new(config: ServerConfig) -> Self {
        Self {
            config,
            project_manager: None,
            open_documents: HashMap::new(),
            shutdown_requested: false,
        }
    }

    pub fn with_backend(backend: Arc<dyn TsGoBackend>) -> Self {
        Self {
            config: ServerConfig { tsgo_bin: None },
            project_manager: Some(ProjectManager::new(backend)),
            open_documents: HashMap::new(),
            shutdown_requested: false,
        }
    }

    /// Runs the LSP main loop over `reader` / `writer` until `exit` or EOF.
    pub fn run<R: Read, W: Write>(&mut self, reader: R, mut writer: W) -> std::io::Result<()> {
        let mut buf_reader = BufReader::new(reader);
        while let Some(msg) = read_message(&mut buf_reader)? {
            if let Some(method) = msg.method.as_deref() {
                if let Some(id) = msg.id.clone() {
                    let params = msg.params.unwrap_or(Value::Null);
                    let resp = match self.handle_request(method, params, &mut writer) {
                        Ok(result) => RpcMessage::response(id, result),
                        Err(err) => RpcMessage::error_response(id, -32603, err),
                    };
                    write_message(&mut writer, &resp)?;
                } else {
                    let params = msg.params.unwrap_or(Value::Null);
                    if method == "exit" {
                        break;
                    }
                    let _ = self.handle_notification(method, params, &mut writer);
                }
            }
        }
        Ok(())
    }

    fn ensure_pm(&mut self, workspace_root: Option<&str>) -> Result<&mut ProjectManager, String> {
        if self.project_manager.is_none() {
            let backend: Arc<dyn TsGoBackend> = if let Some(ref tsgo) = self.config.tsgo_bin {
                let root = workspace_root
                    .map(PathBuf::from)
                    .or_else(|| std::env::current_dir().ok())
                    .unwrap_or_else(|| PathBuf::from("/"));
                Arc::new(ChildTsGoLspBackend::spawn(tsgo, &root)?)
            } else {
                Arc::new(NoopTsGoBackend)
            };
            self.project_manager = Some(ProjectManager::new(backend));
        }
        Ok(self.project_manager.as_mut().unwrap())
    }

    fn handle_request<W: Write>(
        &mut self,
        method: &str,
        params: Value,
        _writer: &mut W,
    ) -> Result<Value, String> {
        match method {
            "initialize" => {
                let root = params
                    .get("rootUri")
                    .and_then(Value::as_str)
                    .map(uri_to_path)
                    .or_else(|| {
                        params
                            .get("rootPath")
                            .and_then(Value::as_str)
                            .map(str::to_string)
                    });
                let _ = self.ensure_pm(root.as_deref())?;
                Ok(json!({
                    "capabilities": {
                        "textDocumentSync": 1,
                        "hoverProvider": true,
                        "definitionProvider": true,
                        "referencesProvider": true,
                        "renameProvider": { "prepareProvider": true },
                        "completionProvider": {
                            "resolveProvider": true,
                            "triggerCharacters": [".", "[", "(", "*", "@", "|", "<", " "]
                        },
                        "signatureHelpProvider": {
                            "triggerCharacters": ["(", ","],
                            "retriggerCharacters": [","]
                        },
                        "documentSymbolProvider": true,
                        "foldingRangeProvider": true,
                        "selectionRangeProvider": true,
                        "linkedEditingRangeProvider": true,
                        "diagnosticProvider": {
                            "interFileDependencies": true,
                            "workspaceDiagnostics": true
                        }
                    },
                    "serverInfo": {
                        "name": "ng-ls",
                        "version": "0.1.0"
                    }
                }))
            }
            "shutdown" => {
                self.shutdown_requested = true;
                Ok(Value::Null)
            }
            "$/syncProject" => {
                let pm = self.ensure_pm(None)?;
                if let Some(tsconfig) = params
                    .get("tsconfigPath")
                    .or_else(|| params.get("projectPath"))
                    .and_then(Value::as_str)
                {
                    let _ = pm.sync_project(tsconfig)?;
                }
                Ok(Value::Null)
            }
            "$/closeProject" => {
                let pm = self.ensure_pm(None)?;
                if let Some(tsconfig) = params
                    .get("tsconfigPath")
                    .or_else(|| params.get("projectPath"))
                    .and_then(Value::as_str)
                {
                    pm.close_project(tsconfig);
                }
                Ok(Value::Null)
            }
            "angular/getTcb" => {
                let (file_path, pos) = extract_doc_pos(&params)?;
                let pm = self.ensure_pm(None)?;
                let Some(ls) = pm.get_project_for_file(&file_path)? else {
                    return Ok(Value::Null);
                };
                let res = ls.get_tcb(&file_path, pos)?;
                serde_json::to_value(res).map_err(|e| e.to_string())
            }
            "textDocument/hover" => {
                let (file_path, pos) = extract_doc_pos(&params)?;
                let pm = self.ensure_pm(None)?;
                let Some(ls) = pm.get_project_for_file(&file_path)? else {
                    return Ok(Value::Null);
                };
                let Some(hover) = ls.get_hover(&file_path, pos)? else {
                    return Ok(Value::Null);
                };
                let content = ls
                    .session
                    .get_file_content(&file_path)
                    .unwrap_or_default();
                serde_json::to_value(hover.into_lsp(&content)).map_err(|e| e.to_string())
            }
            "textDocument/definition" => {
                let (file_path, pos) = extract_doc_pos(&params)?;
                let pm = self.ensure_pm(None)?;
                let Some(ls) = pm.get_project_for_file(&file_path)? else {
                    return Ok(Value::Null);
                };
                let Some(def) = ls.get_definition(&file_path, pos)? else {
                    return Ok(Value::Null);
                };
                match def {
                    DefinitionResponse::Locations(locs) => {
                        serde_json::to_value(locs).map_err(|e| e.to_string())
                    }
                    DefinitionResponse::Links(links) => {
                        serde_json::to_value(links).map_err(|e| e.to_string())
                    }
                }
            }
            "textDocument/completion" => {
                let (file_path, pos) = extract_doc_pos(&params)?;
                let pm = self.ensure_pm(None)?;
                let Some(ls) = pm.get_project_for_file(&file_path)? else {
                    return Ok(Value::Null);
                };
                let list = ls.get_completions_at_position(&file_path, pos)?;
                serde_json::to_value(list).map_err(|e| e.to_string())
            }
            "completionItem/resolve" => {
                let item: CompletionItem =
                    serde_json::from_value(params).map_err(|e| e.to_string())?;
                let pm = self.ensure_pm(None)?;
                let resolved = pm.backend().resolve_completion_item(&item)?;
                serde_json::to_value(resolved).map_err(|e| e.to_string())
            }
            "textDocument/references" => {
                let (file_path, pos) = extract_doc_pos(&params)?;
                let pm = self.ensure_pm(None)?;
                let Some(ls) = pm.get_project_for_file(&file_path)? else {
                    return Ok(Value::Null);
                };
                let refs = ls.get_references_at_position(&file_path, pos)?;
                serde_json::to_value(refs).map_err(|e| e.to_string())
            }
            "textDocument/prepareRename" => {
                let (file_path, pos) = extract_doc_pos(&params)?;
                let pm = self.ensure_pm(None)?;
                let Some(ls) = pm.get_project_for_file(&file_path)? else {
                    return Ok(Value::Null);
                };
                let Some(info) = ls.get_rename_info(&file_path, pos)? else {
                    return Ok(Value::Null);
                };
                if !info.can_rename {
                    return Ok(Value::Null);
                }
                if let (Some(range), Some(placeholder)) = (info.range, info.display_name) {
                    Ok(json!({ "range": range, "placeholder": placeholder }))
                } else {
                    serde_json::to_value(info.range).map_err(|e| e.to_string())
                }
            }
            "textDocument/rename" => {
                let (file_path, pos) = extract_doc_pos(&params)?;
                let new_name = params
                    .get("newName")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "missing newName".to_string())?;
                let pm = self.ensure_pm(None)?;
                let Some(ls) = pm.get_project_for_file(&file_path)? else {
                    return Ok(Value::Null);
                };
                let edit = ls.rename(&file_path, pos, new_name)?;
                serde_json::to_value(edit).map_err(|e| e.to_string())
            }
            "textDocument/signatureHelp" => {
                let (file_path, pos) = extract_doc_pos(&params)?;
                let ctx: Option<SignatureHelpContext> = params
                    .get("context")
                    .and_then(|v| serde_json::from_value(v.clone()).ok());
                let pm = self.ensure_pm(None)?;
                let Some(ls) = pm.get_project_for_file(&file_path)? else {
                    return Ok(Value::Null);
                };
                let help = ls.get_signature_help(&file_path, pos, ctx.as_ref())?;
                serde_json::to_value(help).map_err(|e| e.to_string())
            }
            "textDocument/diagnostic" => {
                let uri = params
                    .get("textDocument")
                    .and_then(|td| td.get("uri"))
                    .and_then(Value::as_str)
                    .ok_or_else(|| "missing textDocument.uri".to_string())?;
                let file_path = uri_to_path(uri);
                let pm = self.ensure_pm(None)?;
                let items: Vec<Diagnostic> = match pm.get_project_for_file(&file_path)? {
                    Some(ls) => ls.get_diagnostics_for_file(&file_path)?,
                    None => Vec::new(),
                };
                Ok(json!({ "kind": "full", "items": items }))
            }
            "workspace/diagnostic" => {
                let mut reports = Vec::new();
                let open_uris: Vec<String> = self.open_documents.keys().cloned().collect();
                let pm = self.ensure_pm(None)?;
                for uri in open_uris {
                    let fp = uri_to_path(&uri);
                    let items = match pm.get_project_for_file(&fp)? {
                        Some(ls) => ls.get_diagnostics_for_file(&fp)?,
                        None => Vec::new(),
                    };
                    reports.push(json!({
                        "uri": uri,
                        "kind": "full",
                        "items": items,
                    }));
                }
                Ok(json!({ "items": reports }))
            }
            "textDocument/documentSymbol" => {
                let uri = params
                    .get("textDocument")
                    .and_then(|td| td.get("uri"))
                    .and_then(Value::as_str)
                    .ok_or_else(|| "missing textDocument.uri".to_string())?;
                let fp = uri_to_path(uri);
                let pm = self.ensure_pm(None)?;
                let syms = match pm.get_project_for_file(&fp)? {
                    Some(ls) => ls.get_document_symbols(&fp)?,
                    None => Vec::new(),
                };
                serde_json::to_value(syms).map_err(|e| e.to_string())
            }
            "textDocument/foldingRange" => {
                let uri = params
                    .get("textDocument")
                    .and_then(|td| td.get("uri"))
                    .and_then(Value::as_str)
                    .ok_or_else(|| "missing textDocument.uri".to_string())?;
                let fp = uri_to_path(uri);
                let pm = self.ensure_pm(None)?;
                let ranges = match pm.get_project_for_file(&fp)? {
                    Some(ls) => ls.get_folding_ranges(&fp)?,
                    None => Vec::new(),
                };
                serde_json::to_value(ranges).map_err(|e| e.to_string())
            }
            "textDocument/selectionRange" => {
                let uri = params
                    .get("textDocument")
                    .and_then(|td| td.get("uri"))
                    .and_then(Value::as_str)
                    .ok_or_else(|| "missing textDocument.uri".to_string())?;
                let positions: Vec<Position> = params
                    .get("positions")
                    .and_then(|v| serde_json::from_value(v.clone()).ok())
                    .unwrap_or_default();
                let fp = uri_to_path(uri);
                let pm = self.ensure_pm(None)?;
                let ranges = match pm.get_project_for_file(&fp)? {
                    Some(ls) => ls.get_selection_ranges(&fp, &positions)?,
                    None => Vec::new(),
                };
                serde_json::to_value(ranges).map_err(|e| e.to_string())
            }
            "textDocument/linkedEditingRange" => {
                let (file_path, pos) = extract_doc_pos(&params)?;
                let pm = self.ensure_pm(None)?;
                let Some(ls) = pm.get_project_for_file(&file_path)? else {
                    return Ok(Value::Null);
                };
                let res = ls.get_linked_editing_ranges(&file_path, pos)?;
                serde_json::to_value(res).map_err(|e| e.to_string())
            }
            _ => Ok(Value::Null),
        }
    }

    fn handle_notification<W: Write>(
        &mut self,
        method: &str,
        params: Value,
        writer: &mut W,
    ) -> Result<(), String> {
        match method {
            "initialized" => Ok(()),
            "textDocument/didOpen" => {
                let Some(td) = params.get("textDocument") else {
                    return Ok(());
                };
                let Some(uri) = td.get("uri").and_then(Value::as_str) else {
                    return Ok(());
                };
                let Some(text) = td.get("text").and_then(Value::as_str) else {
                    return Ok(());
                };
                let file_path = uri_to_path(uri);
                if file_path.ends_with(".ngtypecheck.ts") {
                    return Ok(());
                }
                self.open_documents.insert(uri.to_string(), text.to_string());
                if file_path.ends_with(".html") || file_path.ends_with(".ts") {
                    let pm = self.ensure_pm(None)?;
                    if file_path.ends_with(".ts") {
                        let _ = pm.backend().send_raw_notification(method, params.clone());
                    }
                    let _ = pm.update_file_content(vec![FileUpdate {
                        file_path: file_path.clone(),
                        content: text.to_string(),
                        id_kind: None,
                        format: None,
                    }]);
                    self.publish_diagnostics_for(uri, &file_path, writer);
                }
                Ok(())
            }
            "textDocument/didChange" => {
                let Some(uri) = params
                    .get("textDocument")
                    .and_then(|td| td.get("uri"))
                    .and_then(Value::as_str)
                else {
                    return Ok(());
                };
                let Some(text) = params
                    .get("contentChanges")
                    .and_then(Value::as_array)
                    .and_then(|arr| arr.last())
                    .and_then(|c| c.get("text"))
                    .and_then(Value::as_str)
                else {
                    return Ok(());
                };
                let file_path = uri_to_path(uri);
                if file_path.ends_with(".ngtypecheck.ts") {
                    return Ok(());
                }
                self.open_documents.insert(uri.to_string(), text.to_string());
                if file_path.ends_with(".html") || file_path.ends_with(".ts") {
                    let pm = self.ensure_pm(None)?;
                    if file_path.ends_with(".ts") {
                        let _ = pm.backend().send_raw_notification(method, params.clone());
                    }
                    let _ = pm.update_file_content(vec![FileUpdate {
                        file_path: file_path.clone(),
                        content: text.to_string(),
                        id_kind: None,
                        format: None,
                    }]);
                    self.publish_diagnostics_for(uri, &file_path, writer);
                }
                Ok(())
            }
            "textDocument/didClose" => {
                let Some(uri) = params
                    .get("textDocument")
                    .and_then(|td| td.get("uri"))
                    .and_then(Value::as_str)
                else {
                    return Ok(());
                };
                self.open_documents.remove(uri);
                let file_path = uri_to_path(uri);
                if file_path.ends_with(".html") || file_path.ends_with(".ts") {
                    let pm = self.ensure_pm(None)?;
                    if file_path.ends_with(".ts") {
                        let _ = pm.backend().send_raw_notification(method, params.clone());
                    }
                    let _ = pm.invalidate_files(vec![FileInvalidation {
                        file_path,
                        update_type: FileUpdateType::Changed,
                        id_kind: None,
                    }]);
                }
                let notif = RpcMessage::notification(
                    "textDocument/publishDiagnostics",
                    json!({ "uri": uri, "diagnostics": [] }),
                );
                let _ = write_message(writer, &notif);
                Ok(())
            }
            "workspace/didChangeWatchedFiles" => {
                let Some(changes) = params.get("changes").and_then(Value::as_array) else {
                    return Ok(());
                };
                let mut invalidations = Vec::new();
                for ch in changes {
                    let Some(uri) = ch.get("uri").and_then(Value::as_str) else {
                        continue;
                    };
                    if self.open_documents.contains_key(uri) {
                        continue;
                    }
                    let file_path = uri_to_path(uri);
                    if file_path.ends_with(".ngtypecheck.ts") {
                        continue;
                    }
                    let update_type = match ch.get("type").and_then(Value::as_u64) {
                        Some(1) => FileUpdateType::Created,
                        Some(3) => FileUpdateType::Deleted,
                        _ => FileUpdateType::Changed,
                    };
                    invalidations.push(FileInvalidation {
                        file_path,
                        update_type,
                        id_kind: None,
                    });
                }
                if !invalidations.is_empty() {
                    let pm = self.ensure_pm(None)?;
                    let _ = pm.invalidate_files(invalidations);
                }
                Ok(())
            }
            "$/syncProject" => {
                let pm = self.ensure_pm(None)?;
                if let Some(tsconfig) = params
                    .get("tsconfigPath")
                    .or_else(|| params.get("projectPath"))
                    .and_then(Value::as_str)
                {
                    let _ = pm.sync_project(tsconfig);
                }
                Ok(())
            }
            "$/closeProject" => {
                let pm = self.ensure_pm(None)?;
                if let Some(tsconfig) = params
                    .get("tsconfigPath")
                    .or_else(|| params.get("projectPath"))
                    .and_then(Value::as_str)
                {
                    pm.close_project(tsconfig);
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }

    fn publish_diagnostics_for<W: Write>(&mut self, uri: &str, file_path: &str, writer: &mut W) {
        let Ok(pm) = self.ensure_pm(None) else {
            return;
        };
        let Ok(Some(ls)) = pm.get_project_for_file(file_path) else {
            return;
        };
        if let Ok(diags) = ls.get_diagnostics_for_file(file_path) {
            let notif = RpcMessage::notification(
                "textDocument/publishDiagnostics",
                json!({
                    "uri": if uri.starts_with("file://") { uri.to_string() } else { path_to_uri(file_path) },
                    "diagnostics": diags,
                }),
            );
            let _ = write_message(writer, &notif);
        }
    }
}

fn extract_doc_pos(params: &Value) -> Result<(String, Position), String> {
    let uri = params
        .get("textDocument")
        .and_then(|td| td.get("uri"))
        .and_then(Value::as_str)
        .ok_or_else(|| "missing textDocument.uri".to_string())?;
    let pos_val = params
        .get("position")
        .ok_or_else(|| "missing position".to_string())?;
    let pos: Position = serde_json::from_value(pos_val.clone()).map_err(|e| e.to_string())?;
    Ok((uri_to_path(uri), pos))
}
