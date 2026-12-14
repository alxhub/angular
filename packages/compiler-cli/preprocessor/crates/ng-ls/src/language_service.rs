//! Top-level [`LanguageService`] facade tying [`CompilerSession`], [`TsGoBackend`], and all
//! Angular IDE handlers together.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use ng_analyze::{FileInvalidation, FileUpdate};

use crate::compiler_session::CompilerSession;
use crate::completions::{get_completions_at_position, resolve_completion_item};
use crate::definitions::{get_definition, DefinitionResponse};
use crate::diagnostics::{get_diagnostics_for_file, map_tcb_diagnostics};
use crate::document_features::{
    get_document_symbols, get_folding_ranges, get_linked_editing_ranges, get_selection_ranges,
};
use crate::hover::{get_hover, HoverResult};
use crate::lsp_types::{
    CompletionItem, CompletionList, Diagnostic, DocumentSymbol, FoldingRange, LinkedEditingRanges,
    Location, Position, RenameInfo, SelectionRange, SignatureHelp, SignatureHelpContext, TcbResult,
    WorkspaceEdit,
};
use crate::references_and_rename::{get_references_at_position, get_rename_info, rename_symbol};
use crate::signature_help::get_signature_help;
use crate::tcb::get_tcb;
use crate::tsgo_backend::TsGoBackend;

pub struct LanguageService {
    pub session: CompilerSession,
    pub backend: Arc<dyn TsGoBackend>,
}

impl LanguageService {
    pub fn open(tsconfig_path: &Path, backend: Arc<dyn TsGoBackend>) -> Result<Self, String> {
        let session = CompilerSession::open(tsconfig_path)?;
        Ok(Self { session, backend })
    }

    pub fn ensure_ready(&mut self) -> Result<(), String> {
        self.session.ensure_ready()
    }

    pub fn update_file_content(&mut self, updates: Vec<FileUpdate>) -> Result<Vec<String>, String> {
        self.session.update_file_content(updates)
    }

    pub fn invalidate_files(
        &mut self,
        updates: Vec<FileInvalidation>,
    ) -> Result<Vec<String>, String> {
        self.session.invalidate_files(updates)
    }

    pub fn get_tcb(&mut self, file_path: &str, position: Position) -> Result<Option<TcbResult>, String> {
        get_tcb(&mut self.session, file_path, position)
    }

    pub fn get_hover(
        &mut self,
        file_path: &str,
        position: Position,
    ) -> Result<Option<HoverResult>, String> {
        get_hover(&mut self.session, self.backend.as_ref(), file_path, position)
    }

    pub fn get_definition(
        &mut self,
        file_path: &str,
        position: Position,
    ) -> Result<Option<DefinitionResponse>, String> {
        get_definition(&mut self.session, self.backend.as_ref(), file_path, position)
    }

    pub fn get_completions_at_position(
        &mut self,
        file_path: &str,
        position: Position,
    ) -> Result<Option<CompletionList>, String> {
        get_completions_at_position(&mut self.session, self.backend.as_ref(), file_path, position)
    }

    pub fn resolve_completion_item(
        &self,
        item: &CompletionItem,
    ) -> Result<Option<CompletionItem>, String> {
        resolve_completion_item(self.backend.as_ref(), item)
    }

    pub fn get_diagnostics_for_file(&mut self, file_path: &str) -> Result<Vec<Diagnostic>, String> {
        get_diagnostics_for_file(&mut self.session, self.backend.as_ref(), file_path)
    }

    pub fn map_tcb_diagnostics(
        &mut self,
        tcb_file_path: &str,
        diagnostics: &[Diagnostic],
    ) -> Result<HashMap<String, Vec<Diagnostic>>, String> {
        map_tcb_diagnostics(&mut self.session, tcb_file_path, diagnostics)
    }

    pub fn get_references_at_position(
        &mut self,
        file_path: &str,
        position: Position,
    ) -> Result<Option<Vec<Location>>, String> {
        get_references_at_position(&mut self.session, self.backend.as_ref(), file_path, position)
    }

    pub fn get_rename_info(
        &mut self,
        file_path: &str,
        position: Position,
    ) -> Result<Option<RenameInfo>, String> {
        get_rename_info(&mut self.session, self.backend.as_ref(), file_path, position)
    }

    pub fn rename(
        &mut self,
        file_path: &str,
        position: Position,
        new_name: &str,
    ) -> Result<Option<WorkspaceEdit>, String> {
        rename_symbol(
            &mut self.session,
            self.backend.as_ref(),
            file_path,
            position,
            new_name,
        )
    }

    pub fn get_signature_help(
        &mut self,
        file_path: &str,
        position: Position,
        context: Option<&SignatureHelpContext>,
    ) -> Result<Option<SignatureHelp>, String> {
        get_signature_help(
            &mut self.session,
            self.backend.as_ref(),
            file_path,
            position,
            context,
        )
    }

    pub fn get_document_symbols(&mut self, file_path: &str) -> Result<Vec<DocumentSymbol>, String> {
        get_document_symbols(&mut self.session, file_path)
    }

    pub fn get_folding_ranges(&mut self, file_path: &str) -> Result<Vec<FoldingRange>, String> {
        get_folding_ranges(&mut self.session, file_path)
    }

    pub fn get_selection_ranges(
        &mut self,
        file_path: &str,
        positions: &[Position],
    ) -> Result<Vec<SelectionRange>, String> {
        get_selection_ranges(&mut self.session, file_path, positions)
    }

    pub fn get_linked_editing_ranges(
        &mut self,
        file_path: &str,
        position: Position,
    ) -> Result<Option<LinkedEditingRanges>, String> {
        get_linked_editing_ranges(&mut self.session, file_path, position)
    }
}
