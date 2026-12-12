//! Checks non-Angular elements and properties against the DOM schema (port of ngp's
//! `src/dom_schema_checker.ts`).

use std::cell::RefCell;
use std::sync::OnceLock;

use ng_template_parser::core::{SchemaMetadata, CUSTOM_ELEMENTS_SCHEMA, NO_ERRORS_SCHEMA};
use ng_template_parser::parse_util::ParseSourceSpan;
use ng_template_parser::r3_ast::HostElement;
use ng_template_parser::schema::dom_element_schema_registry::DomElementSchemaRegistry;
use ng_template_parser::schema::element_schema_registry::ElementSchemaRegistry;
use ng_typecheck::api::TcbSpanFile;
use ng_typecheck::oob::OutOfBandDiagnosticCategory;
use ng_typecheck::schema::DomSchemaChecker;

use super::diagnostic::Diagnostic;

/// The module-level `REGISTRY`.
fn registry() -> &'static DomElementSchemaRegistry {
    static REGISTRY: OnceLock<DomElementSchemaRegistry> = OnceLock::new();
    REGISTRY.get_or_init(DomElementSchemaRegistry::new)
}

/// `REMOVE_XHTML_REGEX` (`/^:xhtml:/`): the namespace prefix of HTML elements inside an SVG
/// `foreignObject`.
const XHTML_PREFIX: &str = ":xhtml:";

/// `UNCLAIMED_EVENT_CANDIDATE_REGEX` (`/^[a-zA-Z][a-zA-Z0-9$_]*$/`): whether `event_name` is a
/// single identifier.
fn is_unclaimed_event_candidate(event_name: &str) -> bool {
    let mut chars = event_name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_alphabetic() && chars.all(|c| c.is_ascii_alphanumeric() || c == '$' || c == '_')
}

/// Checks non-Angular elements and properties against the `DomElementSchemaRegistry`, a schema
/// maintained by the Angular team via extraction from a browser IDL.
#[derive(Debug, Default)]
pub struct RegistryDomSchemaChecker {
    diagnostics: RefCell<Vec<Diagnostic>>,
}

impl RegistryDomSchemaChecker {
    pub fn new() -> Self {
        Self::default()
    }

    /// The diagnostics recorded so far.
    pub fn diagnostics(&self) -> Vec<Diagnostic> {
        self.diagnostics.borrow().clone()
    }

    /// Consumes the checker, returning the diagnostics it recorded.
    pub fn into_diagnostics(self) -> Vec<Diagnostic> {
        self.diagnostics.into_inner()
    }

    /// Records a diagnostic on `span`, which points into `file`.
    fn push(
        &self,
        id: &str,
        code: u32,
        message: String,
        span: &ParseSourceSpan,
        file: TcbSpanFile,
    ) {
        self.diagnostics.borrow_mut().push(Diagnostic {
            type_check_id: id.to_string(),
            category: OutOfBandDiagnosticCategory::Error,
            code: Some(code),
            message,
            start: span.start.offset,
            end: span.end.offset,
            file,
            source_file_path: None,
            related_information: Vec::new(),
        });
    }
}

impl DomSchemaChecker for RegistryDomSchemaChecker {
    fn check_element(
        &self,
        id: &str,
        tag_name: &str,
        source_span_for_diagnostics: &ParseSourceSpan,
        schemas: &[SchemaMetadata],
        host_is_standalone: bool,
    ) {
        // HTML elements inside an SVG `foreignObject` are declared in the `xhtml` namespace.
        // We need to strip it before handing it over to the registry because all HTML tag names
        // in the registry are without a namespace.
        let name = tag_name.strip_prefix(XHTML_PREFIX).unwrap_or(tag_name);

        if registry().has_element(name, schemas) {
            return;
        }

        let schemas_str = format!(
            "'{}.schemas'",
            if host_is_standalone {
                "@Component"
            } else {
                "@NgModule"
            }
        );
        let mut error_msg = format!("'{name}' is not a known element:\n");
        error_msg += &format!(
            "1. If '{name}' is an Angular component, then verify that it is {}.\n",
            if host_is_standalone {
                "included in the '@Component.imports' of this component"
            } else {
                "part of this module"
            }
        );
        if name.contains('-') {
            error_msg += &format!(
                "2. If '{name}' is a Web Component then add 'CUSTOM_ELEMENTS_SCHEMA' to the {schemas_str} of this component to suppress this message."
            );
        } else {
            error_msg += &format!(
                "2. To allow any element add 'NO_ERRORS_SCHEMA' to the {schemas_str} of this component."
            );
        }

        self.push(
            id,
            8001,
            error_msg,
            source_span_for_diagnostics,
            TcbSpanFile::Template,
        );
    }

    fn check_template_element_property(
        &self,
        id: &str,
        tag_name: &str,
        name: &str,
        span: &ParseSourceSpan,
        schemas: &[SchemaMetadata],
        host_is_standalone: bool,
    ) {
        let report = registry().validate_property(name);
        if report.error {
            self.push(
                id,
                8002,
                report.msg.unwrap_or_default(),
                span,
                TcbSpanFile::Template,
            );
            return;
        }

        if registry().has_property(tag_name, name, schemas) {
            return;
        }

        let decorator = if host_is_standalone {
            "@Component"
        } else {
            "@NgModule"
        };
        let schemas_str = format!("'{decorator}.schemas'");
        let mut error_msg =
            format!("Can't bind to '{name}' since it isn't a known property of '{tag_name}'.");
        if tag_name.starts_with("ng-") {
            error_msg += &format!(
                "\n1. If '{name}' is an Angular directive, then add 'CommonModule' to the '{decorator}.imports' of this component.\
                 \n2. To allow any property add 'NO_ERRORS_SCHEMA' to the {schemas_str} of this component."
            );
        } else if tag_name.contains('-') {
            error_msg += &format!(
                "\n1. If '{tag_name}' is an Angular component and it has '{name}' input, then verify that it is {}.\
                 \n2. If '{tag_name}' is a Web Component then add 'CUSTOM_ELEMENTS_SCHEMA' to the {schemas_str} of this component to suppress this message.\
                 \n3. To allow any property add 'NO_ERRORS_SCHEMA' to the {schemas_str} of this component.",
                if host_is_standalone {
                    "included in the '@Component.imports' of this component"
                } else {
                    "part of this module"
                }
            );
        }

        self.push(id, 8002, error_msg, span, TcbSpanFile::Template);
    }

    fn check_host_element_property(
        &self,
        id: &str,
        element: &HostElement,
        name: &str,
        span: &ParseSourceSpan,
        schemas: &[SchemaMetadata],
    ) {
        let report = registry().validate_property(name);
        if report.error {
            self.push(
                id,
                8002,
                report.msg.unwrap_or_default(),
                span,
                TcbSpanFile::Class,
            );
            return;
        }

        for tag_name in &element.tag_names {
            if registry().has_property(tag_name, name, schemas) {
                continue;
            }

            let error_message =
                format!("Can't bind to '{name}' since it isn't a known property of '{tag_name}'.");
            self.push(id, 8002, error_message, span, TcbSpanFile::Class);
            break;
        }
    }

    fn check_template_element_event(
        &self,
        id: &str,
        tag_name: &str,
        event_name: &str,
        span: &ParseSourceSpan,
        schemas: &[SchemaMetadata],
        has_component: bool,
    ) {
        // Native DOM events are almost all lowercase and custom events conventionally use
        // dash-separated names, so only names that look like misspelled directive outputs (single
        // camelCase identifiers) are candidates for this check.
        if !is_unclaimed_event_candidate(event_name)
            || !event_name.chars().any(|c| c.is_ascii_uppercase())
        {
            return;
        }

        // Events bubble, so a native event of any element may legitimately be observed on this
        // element, regardless of its tag. Some native events do have camelCase names (e.g. the
        // vendor-prefixed `webkitAnimationEnd`, which the schema stores in lowercase), so they have
        // to be exempted explicitly.
        if registry().is_known_event_of_any_element(event_name) {
            return;
        }

        // `CUSTOM_ELEMENTS_SCHEMA` signals that custom elements are in use, whose custom events may
        // bubble up to any element in the template. It doesn't exempt elements with a matched
        // component though: those are Angular components rather than custom elements, no matter
        // their tag name.
        if schemas.iter().any(|schema| {
            schema.name == NO_ERRORS_SCHEMA.name
                || (schema.name == CUSTOM_ELEMENTS_SCHEMA.name && !has_component)
        }) {
            return;
        }

        let error_msg = format!(
            "Event '{event_name}' is not emitted by any directive applied to '{tag_name}' and it isn't a known native DOM event.\
             \n1. If '{event_name}' is an output of a directive, make sure the directive is applied to the element and check the output's name for typos.\
             \n2. If you're listening to a custom event dispatched by a descendant element, dash-separated event names (e.g. 'my-event') are exempt from this check.\
             \n3. To disable this check entirely, set 'strictUnclaimedEventNames' to false or remove it from the compiler options."
        );

        self.push(id, 8030, error_msg, span, TcbSpanFile::Template);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use ng_template_parser::parse_util::{ParseLocation, ParseSourceFile};

    use super::*;

    fn span(start: usize, end: usize) -> ParseSourceSpan {
        let file: Arc<ParseSourceFile> = ParseSourceFile::new("", "test.html");
        ParseSourceSpan::new(
            ParseLocation::new(file.clone(), start, 0, start),
            ParseLocation::new(file, end, 0, end),
        )
    }

    #[test]
    fn known_elements_and_namespaced_html_produce_no_diagnostics() {
        let checker = RegistryDomSchemaChecker::new();
        checker.check_element("tcb1", "div", &span(0, 5), &[], true);
        checker.check_element("tcb1", ":xhtml:div", &span(0, 5), &[], true);
        assert!(checker.diagnostics().is_empty());
    }

    #[test]
    fn unknown_element_messages() {
        let checker = RegistryDomSchemaChecker::new();
        checker.check_element("tcb1", "my-comp", &span(1, 8), &[], true);
        checker.check_element("tcb1", "foo", &span(10, 13), &[], false);
        let diagnostics = checker.diagnostics();
        assert_eq!(diagnostics.len(), 2);
        assert_eq!(
            diagnostics[0],
            Diagnostic {
                type_check_id: "tcb1".to_string(),
                category: OutOfBandDiagnosticCategory::Error,
                code: Some(8001),
                message: "'my-comp' is not a known element:\n\
                    1. If 'my-comp' is an Angular component, then verify that it is included in the '@Component.imports' of this component.\n\
                    2. If 'my-comp' is a Web Component then add 'CUSTOM_ELEMENTS_SCHEMA' to the '@Component.schemas' of this component to suppress this message."
                    .to_string(),
                start: 1,
                end: 8,
                file: TcbSpanFile::Template,
                source_file_path: None,
                related_information: Vec::new(),
            }
        );
        assert_eq!(
            diagnostics[1].message,
            "'foo' is not a known element:\n\
             1. If 'foo' is an Angular component, then verify that it is part of this module.\n\
             2. To allow any element add 'NO_ERRORS_SCHEMA' to the '@NgModule.schemas' of this component."
        );
    }

    #[test]
    fn custom_elements_schema_allows_dashed_elements() {
        let checker = RegistryDomSchemaChecker::new();
        checker.check_element(
            "tcb1",
            "my-comp",
            &span(0, 1),
            &[CUSTOM_ELEMENTS_SCHEMA],
            true,
        );
        assert!(checker.diagnostics().is_empty());
    }

    #[test]
    fn unknown_property_messages() {
        let checker = RegistryDomSchemaChecker::new();
        checker.check_template_element_property("tcb1", "div", "title", &span(0, 1), &[], true);
        assert!(checker.diagnostics().is_empty());

        checker.check_template_element_property("tcb1", "div", "foo", &span(5, 10), &[], true);
        checker.check_template_element_property(
            "tcb1",
            "ng-container",
            "ngIf",
            &span(0, 1),
            &[],
            false,
        );
        checker.check_template_element_property("tcb1", "my-comp", "foo", &span(0, 1), &[], true);
        let diagnostics = checker.diagnostics();
        assert_eq!(diagnostics.len(), 3);
        assert_eq!(diagnostics[0].code, Some(8002));
        assert_eq!((diagnostics[0].start, diagnostics[0].end), (5, 10));
        assert_eq!(
            diagnostics[0].message,
            "Can't bind to 'foo' since it isn't a known property of 'div'."
        );
        assert_eq!(
            diagnostics[1].message,
            "Can't bind to 'ngIf' since it isn't a known property of 'ng-container'.\n\
             1. If 'ngIf' is an Angular directive, then add 'CommonModule' to the '@NgModule.imports' of this component.\n\
             2. To allow any property add 'NO_ERRORS_SCHEMA' to the '@NgModule.schemas' of this component."
        );
        assert_eq!(
            diagnostics[2].message,
            "Can't bind to 'foo' since it isn't a known property of 'my-comp'.\n\
             1. If 'my-comp' is an Angular component and it has 'foo' input, then verify that it is included in the '@Component.imports' of this component.\n\
             2. If 'my-comp' is a Web Component then add 'CUSTOM_ELEMENTS_SCHEMA' to the '@Component.schemas' of this component to suppress this message.\n\
             3. To allow any property add 'NO_ERRORS_SCHEMA' to the '@Component.schemas' of this component."
        );
    }

    #[test]
    fn host_element_property_reports_first_unknown_tag_only() {
        let checker = RegistryDomSchemaChecker::new();
        let element = HostElement::new(
            vec!["div".to_string(), "span".to_string()],
            Vec::new(),
            Vec::new(),
            span(0, 1),
        );
        checker.check_host_element_property("tcb1", &element, "foo", &span(2, 4), &[]);
        checker.check_host_element_property("tcb1", &element, "title", &span(2, 4), &[]);
        let diagnostics = checker.diagnostics();
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].code, Some(8002));
        assert_eq!(
            diagnostics[0].message,
            "Can't bind to 'foo' since it isn't a known property of 'div'."
        );
    }

    #[test]
    fn disallows_event_property_bindings_starting_with_on() {
        let checker = RegistryDomSchemaChecker::new();
        checker.check_template_element_property("tcb1", "div", "onclick", &span(5, 23), &[], true);
        checker.check_template_element_property(
            "tcb1",
            "div",
            "svg:onclick",
            &span(25, 45),
            &[NO_ERRORS_SCHEMA],
            true,
        );
        checker.check_template_element_property(
            "tcb1",
            "div",
            ":onclick",
            &span(50, 65),
            &[],
            true,
        );

        let element = HostElement::new(vec!["div".to_string()], Vec::new(), Vec::new(), span(0, 1));
        checker.check_host_element_property("tcb2", &element, "onclick", &span(10, 19), &[]);

        let diagnostics = checker.diagnostics();
        assert_eq!(diagnostics.len(), 4);

        assert_eq!(diagnostics[0].code, Some(8002));
        assert_eq!(diagnostics[0].file, TcbSpanFile::Template);
        assert_eq!((diagnostics[0].start, diagnostics[0].end), (5, 23));
        assert_eq!(
            diagnostics[0].message,
            "Binding to event property 'onclick' is disallowed for security reasons, please use (click)=...\n\
             If 'onclick' is a directive input, make sure the directive is imported by the current module."
        );

        assert_eq!(diagnostics[1].code, Some(8002));
        assert_eq!(
            diagnostics[1].message,
            "Binding to event property 'svg:onclick' is disallowed for security reasons, please use (click)=...\n\
             If 'svg:onclick' is a directive input, make sure the directive is imported by the current module."
        );

        assert_eq!(diagnostics[2].code, Some(8002));
        assert_eq!(
            diagnostics[2].message,
            "Invalid property name ':onclick'. Property names cannot start with a colon."
        );

        assert_eq!(diagnostics[3].code, Some(8002));
        assert_eq!(diagnostics[3].file, TcbSpanFile::Class);
        assert_eq!((diagnostics[3].start, diagnostics[3].end), (10, 19));
        assert_eq!(
            diagnostics[3].message,
            "Binding to event property 'onclick' is disallowed for security reasons, please use (click)=...\n\
             If 'onclick' is a directive input, make sure the directive is imported by the current module."
        );
    }

    #[test]
    fn unclaimed_event_checks() {
        let checker = RegistryDomSchemaChecker::new();
        // Lowercase, dashed and known camelCase native events are not candidates.
        checker.check_template_element_event("tcb1", "div", "click", &span(0, 1), &[], false);
        checker.check_template_element_event("tcb1", "div", "my-Event", &span(0, 1), &[], false);
        checker.check_template_element_event(
            "tcb1",
            "div",
            "webkitAnimationEnd",
            &span(0, 1),
            &[],
            false,
        );
        // `CUSTOM_ELEMENTS_SCHEMA` exempts elements without a component.
        checker.check_template_element_event(
            "tcb1",
            "div",
            "valueChange",
            &span(0, 1),
            &[CUSTOM_ELEMENTS_SCHEMA],
            false,
        );
        assert!(checker.diagnostics().is_empty());

        checker.check_template_element_event(
            "tcb1",
            "my-comp",
            "valueChange",
            &span(3, 14),
            &[CUSTOM_ELEMENTS_SCHEMA],
            true,
        );
        let diagnostics = checker.diagnostics();
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].code, Some(8030));
        assert_eq!((diagnostics[0].start, diagnostics[0].end), (3, 14));
        assert_eq!(
            diagnostics[0].message,
            "Event 'valueChange' is not emitted by any directive applied to 'my-comp' and it isn't a known native DOM event.\n\
             1. If 'valueChange' is an output of a directive, make sure the directive is applied to the element and check the output's name for typos.\n\
             2. If you're listening to a custom event dispatched by a descendant element, dash-separated event names (e.g. 'my-event') are exempt from this check.\n\
             3. To disable this check entirely, set 'strictUnclaimedEventNames' to false or remove it from the compiler options."
        );
    }
}
