//! Host directives: their declaration types and `ɵɵHostDirectivesFeature`. Host bindings are
//! compiled through the template pipeline (`host_bindings`).

/// Information about a host directive binding (input or output).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostDirectiveBinding {
    pub source_name: String,
    pub alias: String,
}

/// Information about a host directive declared on a component or directive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostDirectiveInfo {
    Type {
        directive: String,
        is_forward_ref: bool,
    },
    Config {
        directive: String,
        is_forward_ref: bool,
        inputs: Vec<HostDirectiveBinding>,
        outputs: Vec<HostDirectiveBinding>,
    },
}

impl HostDirectiveInfo {
    pub fn directive(&self) -> &str {
        match self {
            Self::Type { directive, .. } => directive,
            Self::Config { directive, .. } => directive,
        }
    }

    pub fn is_forward_ref(&self) -> bool {
        match self {
            Self::Type { is_forward_ref, .. } => *is_forward_ref,
            Self::Config { is_forward_ref, .. } => *is_forward_ref,
        }
    }
}

/// Formats the 9th type argument for DirectiveDeclaration or ComponentDeclaration.
pub fn format_host_directives_type(host_directives: &[HostDirectiveInfo]) -> String {
    if host_directives.is_empty() {
        return "never".to_string();
    }

    let format_bindings = |bindings: &[HostDirectiveBinding]| -> String {
        if bindings.is_empty() {
            "{}".to_string()
        } else {
            let entries: Vec<String> = bindings
                .iter()
                .map(|b| {
                    format!(
                        "{}: {};",
                        crate::abstract_emitter::escape_identifier(&b.source_name, true, false),
                        crate::abstract_emitter::escape_identifier(&b.alias, true, false)
                    )
                })
                .collect();
            format!("{{ {} }}", entries.join(" "))
        }
    };

    let entries: Vec<String> = host_directives
        .iter()
        .map(|hd| match hd {
            HostDirectiveInfo::Type { directive, .. } => {
                format!("{{ directive: typeof {directive}; inputs: {{}}; outputs: {{}}; }}")
            }
            HostDirectiveInfo::Config {
                directive,
                inputs,
                outputs,
                ..
            } => format!(
                "{{ directive: typeof {directive}; inputs: {}; outputs: {}; }}",
                format_bindings(inputs),
                format_bindings(outputs)
            ),
        })
        .collect();

    format!("[{}]", entries.join(", "))
}

/// Formats the inner `ɵɵHostDirectivesFeature(...)` expression; `core` is the file's namespace
/// alias for `@angular/core`.
pub fn format_host_directives_feature_inner(
    core: &str,
    host_directives: &[HostDirectiveInfo],
) -> String {
    let has_forward_ref = host_directives.iter().any(|hd| hd.is_forward_ref());

    let mut entries = Vec::new();
    for hd in host_directives {
        match hd {
            HostDirectiveInfo::Type { directive, .. } => {
                entries.push(directive.clone());
            }
            HostDirectiveInfo::Config {
                directive,
                inputs,
                outputs,
                ..
            } => {
                let mut parts = vec![format!("directive: {directive}")];
                if !inputs.is_empty() {
                    let in_items: Vec<String> = inputs
                        .iter()
                        .flat_map(|b| {
                            vec![
                                crate::abstract_emitter::escape_identifier(
                                    &b.source_name,
                                    true,
                                    false,
                                ),
                                crate::abstract_emitter::escape_identifier(&b.alias, true, false),
                            ]
                        })
                        .collect();
                    parts.push(format!("inputs: [{}]", in_items.join(", ")));
                }
                if !outputs.is_empty() {
                    let out_items: Vec<String> = outputs
                        .iter()
                        .flat_map(|b| {
                            vec![
                                crate::abstract_emitter::escape_identifier(
                                    &b.source_name,
                                    true,
                                    false,
                                ),
                                crate::abstract_emitter::escape_identifier(&b.alias, true, false),
                            ]
                        })
                        .collect();
                    parts.push(format!("outputs: [{}]", out_items.join(", ")));
                }
                entries.push(format!("{{{}}}", parts.join(", ")));
            }
        }
    }

    let joined = entries.join(", ");
    if has_forward_ref {
        format!("{core}.ɵɵHostDirectivesFeature(function(): any {{\n  return [{joined}];\n}})")
    } else {
        format!("{core}.ɵɵHostDirectivesFeature([{joined}])")
    }
}

/// Formats the `features: [ ɵɵHostDirectivesFeature(...) ]` property.
pub fn format_host_directives_feature(core: &str, host_directives: &[HostDirectiveInfo]) -> String {
    if host_directives.is_empty() {
        return String::new();
    }
    format!(
        "features: [{}]",
        format_host_directives_feature_inner(core, host_directives)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_host_directives_type_and_feature_single_line() {
        let hds = vec![HostDirectiveInfo::Config {
            directive: "HostDir".into(),
            is_forward_ref: false,
            inputs: vec![
                HostDirectiveBinding {
                    source_name: "value".into(),
                    alias: "value".into(),
                },
                HostDirectiveBinding {
                    source_name: "color".into(),
                    alias: "colorAlias".into(),
                },
            ],
            outputs: vec![
                HostDirectiveBinding {
                    source_name: "opened".into(),
                    alias: "opened".into(),
                },
                HostDirectiveBinding {
                    source_name: "closed".into(),
                    alias: "closedAlias".into(),
                },
            ],
        }];

        assert_eq!(
            format_host_directives_type(&hds),
            "[{ directive: typeof HostDir; inputs: { 'value': 'value'; 'color': 'colorAlias'; }; outputs: { 'opened': 'opened'; 'closed': 'closedAlias'; }; }]"
        );
        assert_eq!(
            format_host_directives_feature_inner("i0", &hds),
            "i0.ɵɵHostDirectivesFeature([{directive: HostDir, inputs: ['value', 'value', 'color', 'colorAlias'], outputs: ['opened', 'opened', 'closed', 'closedAlias']}])"
        );

        let multi = vec![
            HostDirectiveInfo::Type {
                directive: "DirectiveA".into(),
                is_forward_ref: false,
            },
            HostDirectiveInfo::Type {
                directive: "DirectiveB".into(),
                is_forward_ref: false,
            },
        ];
        assert_eq!(
            format_host_directives_type(&multi),
            "[{ directive: typeof DirectiveA; inputs: {}; outputs: {}; }, { directive: typeof DirectiveB; inputs: {}; outputs: {}; }]"
        );
    }
}
