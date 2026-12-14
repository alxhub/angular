//! The diagnostic the type check block generator's out-of-band recorder and DOM schema checker
//! collect, and the template semantics and extended template checks report (port of ngp's
//! `src/diagnostic.ts`).

use ng_typecheck::api::{TcbSpanFile, TypeCheckId};
use ng_typecheck::oob::OutOfBandDiagnosticCategory;

/// Related information of a [`Diagnostic`] (ngp `DiagnosticRelatedInformation`).
///
/// Like the diagnostic's, `start` and `end` are recorded as UTF-8 byte offsets into `file`, and
/// `generateTcbCode` re-expresses them in UTF-16 code units.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticRelatedInformation {
    pub message: String,
    pub start: usize,
    pub end: usize,
    /// The file the span points into, if not the one the diagnostic's template is reported in.
    pub source_file_path: Option<String>,
    /// The text `start` and `end` point into (see [`Diagnostic::file`]).
    pub file: TcbSpanFile,
}

/// A diagnostic found while generating a type check block (ngp `Diagnostic`).
///
/// The recorder and the DOM schema checker record `start` and `end` as the UTF-8 byte offsets of
/// the span the diagnostic was reported on (`ParseLocation::offset`) into `file`;
/// `generateTcbCode` re-expresses them in the UTF-16 code units of that text, which ngp's
/// diagnostics hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub type_check_id: TypeCheckId,
    pub category: OutOfBandDiagnosticCategory,
    pub code: Option<u32>,
    pub message: String,
    pub start: usize,
    pub end: usize,
    /// The text `start` and `end` point into: the template's for the out-of-band diagnostics and
    /// the template's DOM schema checks, the class's file for host bindings and the generator's
    /// own errors. ngp's `Diagnostic` leaves this as a TODO.
    pub file: TcbSpanFile,
    /// The file the diagnostic is reported in when it is not the component's template (ngp
    /// `sourceFilePath`): the component's file for `unusedStandaloneImports`.
    pub source_file_path: Option<String>,
    /// ngp `relatedInformation`; empty when there is none.
    pub related_information: Vec<DiagnosticRelatedInformation>,
}
