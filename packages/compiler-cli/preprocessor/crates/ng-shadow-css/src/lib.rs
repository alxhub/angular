// Security policy: `unsafe` is disallowed by default. AI agents and contributors
// MUST NOT introduce new `unsafe` usage without receiving explicit human approval.
#![forbid(unsafe_code)]

//! CSS scoping for `ViewEncapsulation.Emulated`: a port of Angular's `ShadowCss`.
//!
//! This mirrors `packages/compiler/src/shadow_css.ts` function for function and regex for
//! regex, so that the scoped CSS this compiler emits is byte-identical to what `ngtsc` emits.
//! Upstream is itself a port of webcomponents.js' ShadowCSS shim; its file-level comment,
//! which documents the shimmed features, is reproduced on [`ShadowCss`].
//!
//! Porting notes, applying throughout:
//!
//! - Upstream's regular expressions use lookahead and backreferences, so they are compiled with
//!   `fancy_regex`, which backtracks like JavaScript's engine. Each keeps upstream's name (in
//!   `SCREAMING_CASE`) and source. Where JavaScript and Rust regex syntax differ, the pattern is
//!   rewritten to match what the JavaScript one matches: `.` becomes [`JS_DOT`] (JavaScript's
//!   `.` also stops at `\r`, U+2028 and U+2029), `\w` and `\d` are spelled as their ASCII classes
//!   (they are ASCII-only in JavaScript but Unicode-aware in Rust), and a `[` inside a character
//!   class is escaped.
//! - `String.prototype.replace` is [`replace_all`] for a global regex and [`replace_first`]
//!   otherwise, and `String.prototype.split` is [`js_split`]. Callbacks receive the match, and an
//!   unmatched group is `None` where JavaScript passes `undefined`.
//! - JavaScript strings index UTF-16 code units; this port indexes bytes. Every position upstream
//!   cuts a string at is next to an ASCII delimiter, so the two agree, and non-ASCII text passes
//!   through untouched.

use std::collections::HashSet;
use std::sync::LazyLock;

use fancy_regex::{Captures, Regex, RegexBuilder};

/// JavaScript's `.`: any character except a line terminator.
const JS_DOT: &str = "[^\n\r\u{2028}\u{2029}]";

/// The following set contains all keywords that can be used in the animation css shorthand
/// property and is used during the scoping of keyframes to make sure such keywords
/// are not modified.
const ANIMATION_KEYWORDS: &[&str] = &[
    // global values
    "inherit",
    "initial",
    "revert",
    "unset",
    // animation-direction
    "alternate",
    "alternate-reverse",
    "normal",
    "reverse",
    // animation-fill-mode
    "backwards",
    "both",
    "forwards",
    "none",
    // animation-play-state
    "paused",
    "running",
    // animation-timing-function
    "ease",
    "ease-in",
    "ease-in-out",
    "ease-out",
    "linear",
    "step-start",
    "step-end",
    // `steps()` function
    "end",
    "jump-both",
    "jump-end",
    "jump-none",
    "jump-start",
    "start",
];

/// The following array contains all of the CSS at-rule identifiers which are scoped.
const SCOPED_AT_RULE_IDENTIFIERS: &[&str] = &[
    "@media",
    "@supports",
    "@document",
    "@layer",
    "@container",
    "@scope",
    "@starting-style",
];

/// The following class has its origin from a port of shadowCSS from webcomponents.js to
/// TypeScript. It has since diverge in many ways to tailor Angular's needs.
///
/// Source:
/// <https://github.com/webcomponents/webcomponentsjs/blob/4efecd7e0e/src/ShadowCSS/ShadowCSS.js>
///
/// The original file level comment is reproduced below
///
/// ```text
///   This is a limited shim for ShadowDOM css styling.
///   https://dvcs.w3.org/hg/webcomponents/raw-file/tip/spec/shadow/index.html#styles
///
///   The intention here is to support only the styling features which can be
///   relatively simply implemented. The goal is to allow users to avoid the
///   most obvious pitfalls and do so without compromising performance significantly.
///   For ShadowDOM styling that's not covered here, a set of best practices
///   can be provided that should allow users to accomplish more complex styling.
///
///   The following is a list of specific ShadowDOM styling features and a brief
///   discussion of the approach used to shim.
///
///   Shimmed features:
///
///   * :host, :host-context: ShadowDOM allows styling of the shadowRoot's host
///   element using the :host rule. To shim this feature, the :host styles are
///   reformatted and prefixed with a given scope name and promoted to a
///   document level stylesheet.
///   For example, given a scope name of .foo, a rule like this:
///
///     :host {
///         background: red;
///       }
///     }
///
///   becomes:
///
///     .foo {
///       background: red;
///     }
///
///   * encapsulation: Styles defined within ShadowDOM, apply only to
///   dom inside the ShadowDOM.
///   The selectors are scoped by adding an attribute selector suffix to each
///   simple selector that contains the host element tag name. Each element
///   in the element's ShadowDOM template is also given the scope attribute.
///   Thus, these rules match only elements that have the scope attribute.
///   For example, given a scope name of x-foo, a rule like this:
///
///     div {
///       font-weight: bold;
///     }
///
///   becomes:
///
///     div[x-foo] {
///       font-weight: bold;
///     }
///
///   Note that elements that are dynamically added to a scope must have the scope
///   selector added to them manually.
///
///   * upper/lower bound encapsulation: Styles which are defined outside a
///   shadowRoot should not cross the ShadowDOM boundary and should not apply
///   inside a shadowRoot.
///
///   This styling behavior is not emulated. Some possible ways to do this that
///   were rejected due to complexity and/or performance concerns include: (1) reset
///   every possible property for every possible selector for a given scope name;
///   (2) re-implement css in javascript.
///
///   As an alternative, users should make sure to use selectors
///   specific to the scope in which they are working.
///
///   * ::distributed: This behavior is not emulated. It's often not necessary
///   to style the contents of a specific insertion point and instead, descendants
///   of the host element can be styled selectively. Users can also create an
///   extra node around an insertion point and style that node's contents
///   via descendent selectors. For example, with a shadowRoot like this:
///
///     <style>
///       ::content(div) {
///         background: red;
///       }
///     </style>
///     <content></content>
///
///   could become:
///
///     <style>
///       / *@polyfill .content-container div * /
///       ::content(div) {
///         background: red;
///       }
///     </style>
///     <div class="content-container">
///       <content></content>
///     </div>
///
///   Note the use of @polyfill in the comment above a ShadowDOM specific style
///   declaration. This is a directive to the styling shim to use the selector
///   in comments in lieu of the next selector when running under polyfill.
/// ```
#[derive(Default)]
pub struct ShadowCss {
    /// Upstream `_safeSelector`: the placeholders of the parent selector being scoped, which
    /// nested (pseudo-function) selectors restore through as well.
    safe_selector: Option<SafeSelector>,
    /// Upstream `_shouldScopeIndicator` (`undefined` reads as `false`).
    should_scope_indicator: bool,
    /// The last regex built by `_makeScopeMatcher`, keyed by its scope selector. Upstream builds
    /// the regex on every call; the scope selector is fixed for a whole stylesheet, so caching
    /// the last one avoids recompiling it per selector without changing what it matches.
    scope_matcher: Option<(String, Option<Regex>)>,
}

impl ShadowCss {
    pub fn new() -> Self {
        Self::default()
    }

    /// Shim some cssText with the given selector. Returns cssText that can be included in the
    /// document
    ///
    /// The selector is the attribute added to all elements inside the host,
    /// The hostSelector is the attribute added to the host itself.
    pub fn shim_css_text(&mut self, css_text: &str, selector: &str, host_selector: &str) -> String {
        // **NOTE**: Do not strip comments as this will cause component sourcemaps to break
        // due to shift in lines.

        // Collect comments and replace them with a placeholder, this is done to avoid
        // complicating the rule parsing RegExp and keep it safer.
        let mut comments: Vec<String> = Vec::new();
        let css_text = replace_all(&COMMENT_RE, css_text, |caps| {
            let m = group(caps, 0);
            if is_match(&COMMENT_WITH_HASH_RE, m) {
                comments.push(m.to_string());
            } else {
                // Replace non hash comments with empty lines.
                // This is done so that we do not leak any sensitive data in comments.
                let new_lines: String = NEW_LINES_RE
                    .find_iter(m)
                    .filter_map(Result::ok)
                    .map(|nl| nl.as_str())
                    .collect();
                comments.push(new_lines);
            }

            COMMENT_PLACEHOLDER.to_string()
        });

        let scoped_css_text = self.scope_css_text(&css_text, selector, host_selector);
        // Add back comments at the original position.
        let mut comment_idx = 0;
        replace_all(&COMMENT_WITH_HASH_PLACE_HOLDER_RE, &scoped_css_text, |_| {
            // Upstream indexes past the end as `undefined`, which interpolates as that word.
            let comment = comments
                .get(comment_idx)
                .map_or("undefined", String::as_str)
                .to_string();
            comment_idx += 1;
            comment
        })
    }

    /// Process styles to add scope to keyframes.
    ///
    /// Modify both the names of the keyframes defined in the component styles and also the css
    /// animation rules using them.
    ///
    /// Animation rules using keyframes defined elsewhere are not modified to allow for globally
    /// defined keyframes.
    ///
    /// For example, we convert this css:
    ///
    /// ```scss
    /// .box {
    ///   animation: box-animation 1s forwards;
    /// }
    ///
    /// @keyframes box-animation {
    ///   to {
    ///     background-color: green;
    ///   }
    /// }
    /// ```
    ///
    /// to this:
    ///
    /// ```scss
    /// .box {
    ///   animation: scopeName_box-animation 1s forwards;
    /// }
    ///
    /// @keyframes scopeName_box-animation {
    ///   to {
    ///     background-color: green;
    ///   }
    /// }
    /// ```
    ///
    /// Returns the scoped css text.
    fn scope_keyframes_related_css(&self, css_text: &str, scope_selector: &str) -> String {
        let mut unscoped_keyframes_set = HashSet::new();
        let scoped_keyframes_css_text = process_rules(css_text, |rule| {
            self.scope_local_keyframe_declarations(
                rule,
                scope_selector,
                &mut unscoped_keyframes_set,
            )
        });
        process_rules(&scoped_keyframes_css_text, |rule| {
            self.scope_animation_rule(rule, scope_selector, &unscoped_keyframes_set)
        })
    }

    /// Scopes local keyframes names, returning the updated css rule and it also
    /// adds the original keyframe name to a provided set to collect all keyframes names
    /// so that it can later be used to scope the animation rules.
    ///
    /// For example, it takes a rule such as:
    ///
    /// ```scss
    /// @keyframes box-animation {
    ///   to {
    ///     background-color: green;
    ///   }
    /// }
    /// ```
    ///
    /// and returns:
    ///
    /// ```scss
    /// @keyframes scopeName_box-animation {
    ///   to {
    ///     background-color: green;
    ///   }
    /// }
    /// ```
    /// and as a side effect it adds "box-animation" to the `unscopedKeyframesSet` set
    fn scope_local_keyframe_declarations(
        &self,
        rule: CssRule,
        scope_selector: &str,
        unscoped_keyframes_set: &mut HashSet<String>,
    ) -> CssRule {
        let selector = replace_first(&KEYFRAMES_DECLARATION_RE, &rule.selector, |caps| {
            let start = group(caps, 1);
            let quote = group(caps, 2);
            let keyframe_name = group(caps, 3);
            let end_spaces = group(caps, 4);
            unscoped_keyframes_set.insert(unescape_quotes(keyframe_name, !quote.is_empty()));
            format!("{start}{quote}{scope_selector}_{keyframe_name}{quote}{end_spaces}")
        });
        CssRule { selector, ..rule }
    }

    /// Function used to scope a keyframes name (obtained from an animation declaration)
    /// using an existing set of unscopedKeyframes names to discern if the scoping needs to be
    /// performed (keyframes names of keyframes not defined in the component's css need not to be
    /// scoped).
    ///
    /// Returns the scoped name of the keyframe, or the original name is the name need not to be
    /// scoped.
    fn scope_animation_keyframe(
        &self,
        keyframe: &str,
        scope_selector: &str,
        unscoped_keyframes_set: &HashSet<String>,
    ) -> String {
        replace_first(&ANIMATION_KEYFRAME_RE, keyframe, |caps| {
            let spaces1 = group(caps, 1);
            let quote = group(caps, 2);
            let name = group(caps, 3);
            let spaces2 = group(caps, 4);
            let prefix =
                if unscoped_keyframes_set.contains(&unescape_quotes(name, !quote.is_empty())) {
                    format!("{scope_selector}_")
                } else {
                    String::new()
                };
            format!("{spaces1}{quote}{prefix}{name}{quote}{spaces2}")
        })
    }

    /// Scope an animation rule so that the keyframes mentioned in such rule
    /// are scoped if defined in the component's css and left untouched otherwise.
    ///
    /// It can scope values of both the 'animation' and 'animation-name' properties.
    fn scope_animation_rule(
        &self,
        rule: CssRule,
        scope_selector: &str,
        unscoped_keyframes_set: &HashSet<String>,
    ) -> CssRule {
        let content = replace_all(&ANIMATION_RULE_RE, &rule.content, |caps| {
            let start = group(caps, 1);
            let animation_declarations = group(caps, 2);
            let declarations = replace_all(
                &ANIMATION_DECLARATION_KEYFRAMES_RE,
                animation_declarations,
                |caps| {
                    let original = group(caps, 0);
                    let leading_spaces = group(caps, 1);
                    let quote = group(caps, 2);
                    let quoted_name = group(caps, 3);
                    let non_quoted_name = group(caps, 4);
                    if !quoted_name.is_empty() {
                        format!(
                            "{leading_spaces}{}",
                            self.scope_animation_keyframe(
                                &format!("{quote}{quoted_name}{quote}"),
                                scope_selector,
                                unscoped_keyframes_set,
                            )
                        )
                    } else if ANIMATION_KEYWORDS.contains(&non_quoted_name) {
                        original.to_string()
                    } else {
                        format!(
                            "{leading_spaces}{}",
                            self.scope_animation_keyframe(
                                non_quoted_name,
                                scope_selector,
                                unscoped_keyframes_set,
                            )
                        )
                    }
                },
            );
            format!("{start}{declarations}")
        });
        let content = replace_all(&ANIMATION_NAME_RULE_RE, &content, |caps| {
            let start = group(caps, 1);
            let comma_separated_keyframes = group(caps, 2);
            let keyframes: Vec<String> = comma_separated_keyframes
                .split(',')
                .map(|keyframe| {
                    self.scope_animation_keyframe(keyframe, scope_selector, unscoped_keyframes_set)
                })
                .collect();
            format!("{start}{}", keyframes.join(","))
        });
        CssRule { content, ..rule }
    }

    /// Ensure styles are scoped. Pseudo-scoping takes a rule like:
    ///
    ///  .foo {... }
    ///
    ///  and converts this to
    ///
    ///  scopeName .foo { ... }
    fn scope_css_text(
        &mut self,
        css_text: &str,
        scope_selector: &str,
        host_selector: &str,
    ) -> String {
        // replace :host and :host-context with -shadowcsshost and -shadowcsshostcontext
        // respectively
        let mut css_text = self.insert_polyfill_host_in_css_text(css_text);
        css_text = self.convert_colon_host(&css_text);
        css_text = self.convert_colon_host_context(&css_text);
        if !scope_selector.is_empty() {
            css_text = self.scope_keyframes_related_css(&css_text, scope_selector);
            css_text = self.scope_selectors(&css_text, scope_selector, host_selector);
        }
        js_trim(&css_text).to_string()
    }

    /// convert a rule like :host(.foo) > .bar { }
    ///
    /// to
    ///
    /// .foo<scopeName> > .bar
    fn convert_colon_host(&self, css_text: &str) -> String {
        replace_all(&CSS_COLON_HOST_RE, css_text, |caps| {
            let host_selectors = caps.get(1).map(|m| m.as_str());
            let other_selectors = group(caps, 2);
            if let Some(host_selectors) = host_selectors.filter(|s| !s.is_empty()) {
                let parts = self.split_on_top_level_commas(host_selectors, true);
                if parts.len() > 1 {
                    return format!(":host({host_selectors}){other_selectors}");
                }
                let trimmed_host_selector = js_trim(parts[0]);
                if !trimmed_host_selector.is_empty() {
                    return format!(
                        "{POLYFILL_HOST_NO_COMBINATOR}{}{other_selectors}",
                        trimmed_host_selector.replacen(POLYFILL_HOST, "", 1)
                    );
                }
            }
            format!("{POLYFILL_HOST_NO_COMBINATOR}{other_selectors}")
        })
    }

    /// Splits a string on top-level commas (commas that are not inside parentheses).
    /// Returns each part of the string between top-level commas. Terminates if an extra closing
    /// paren is found.
    ///
    /// Upstream is a generator; every caller consumes it whole, so this collects the parts.
    ///
    /// `return_on_closing_paren`: Whether to return when exiting the current level of
    /// parentheses nesting
    fn split_on_top_level_commas<'a>(
        &self,
        text: &'a str,
        return_on_closing_paren: bool,
    ) -> Vec<&'a str> {
        let mut parts = Vec::new();
        let mut parens: i32 = 0;
        let mut prev = 0;

        for (i, char_code) in text.bytes().enumerate() {
            if char_code == b'(' {
                parens += 1;
            } else if char_code == b')' {
                parens -= 1;
                if parens < 0 && return_on_closing_paren {
                    // Found an extra closing paren.
                    parts.push(&text[prev..i]);
                    return parts;
                }
            } else if char_code == b',' && parens == 0 {
                // Found a top-level comma, yield the current chunk
                parts.push(&text[prev..i]);
                prev = i + 1;
            }
        }

        // Yield the final chunk
        parts.push(&text[prev..]);
        parts
    }

    /// convert a rule like :host-context(.foo) > .bar { }
    ///
    /// to
    ///
    /// .foo<scopeName> > .bar, .foo <scopeName> > .bar { }
    ///
    /// and
    ///
    /// :host-context(.foo:host) .bar { ... }
    ///
    /// to
    ///
    /// .foo<scopeName> .bar { ... }
    fn convert_colon_host_context(&self, css_text: &str) -> String {
        // Splits up the selectors on their top-level commas, processes the :host-context in them
        // individually and stitches them back together. This ensures that individual selectors
        // don't affect each other.
        let results: Vec<String> = self
            .split_on_top_level_commas(css_text, false)
            .into_iter()
            .map(|part| self.convert_colon_host_context_in_selector_part(part))
            .collect();
        results.join(",")
    }

    fn convert_colon_host_context_in_selector_part(&self, css_text: &str) -> String {
        replace_all(&CSS_COLON_HOST_CONTEXT_RE_GLOBAL, css_text, |caps| {
            let mut selector_text = group(caps, 0).to_string();
            let pseudo_prefix = group(caps, 1);
            // We have captured a selector that contains a `:host-context` rule.

            // For backward compatibility `:host-context` may contain a comma separated list of
            // selectors. Each context selector group will contain a list of host-context
            // selectors that must match an ancestor of the host.
            // (Normally `contextSelectorGroups` will only contain a single array of context
            // selectors.)
            let mut context_selector_groups: Vec<Vec<String>> = vec![vec![]];

            // There may be more than `:host-context` in this selector so `selectorText` could
            // look like: `:host-context(.one):host-context(.two)`.
            // Loop until every :host-context in the compound selector has been processed.
            let mut start_index = selector_text.find(POLYFILL_HOST_CONTEXT);
            while let Some(index) = start_index {
                let after_prefix = selector_text[index + POLYFILL_HOST_CONTEXT.len()..].to_string();

                if !after_prefix.starts_with('(') {
                    // Edge case of :host-context with no parens (e.g. `:host-context .inner`)
                    selector_text = after_prefix;
                    start_index = selector_text.find(POLYFILL_HOST_CONTEXT);
                    continue;
                }

                // Extract comma-separated selectors between the parentheses
                let mut new_context_selectors: Vec<String> = Vec::new();
                let mut end_index = 0; // Index of the closing paren of the :host-context()
                for selector in self.split_on_top_level_commas(&after_prefix[1..], true) {
                    end_index += selector.len() + 1;
                    let trimmed = js_trim(selector);
                    if !trimmed.is_empty() {
                        new_context_selectors.push(trimmed.to_string());
                    }
                }

                // We must duplicate the current selector group for each of these new selectors.
                // For example if the current groups are:
                // ```
                // [
                //   ['a', 'b', 'c'],
                //   ['x', 'y', 'z'],
                // ]
                // ```
                // And we have a new set of comma separated selectors: `:host-context(m,n)` then
                // the new groups are:
                // ```
                // [
                //   ['a', 'b', 'c', 'm'],
                //   ['x', 'y', 'z', 'm'],
                //   ['a', 'b', 'c', 'n'],
                //   ['x', 'y', 'z', 'n'],
                // ]
                // ```
                let context_selector_groups_length = context_selector_groups.len();
                repeat_groups(&mut context_selector_groups, new_context_selectors.len());
                for (i, new_context_selector) in new_context_selectors.iter().enumerate() {
                    for j in 0..context_selector_groups_length {
                        context_selector_groups[j + i * context_selector_groups_length]
                            .push(new_context_selector.clone());
                    }
                }

                // Update the `selectorText` and see repeat to see if there are more
                // `:host-context`s. (`substring` clamps an index past the end.)
                selector_text = after_prefix.get(end_index + 1..).unwrap_or("").to_string();
                start_index = selector_text.find(POLYFILL_HOST_CONTEXT);
            }

            // The context selectors now must be combined with each other to capture all the
            // possible selectors that `:host-context` can match. See
            // `_combineHostContextSelectors()` for more info about how this is done.
            let combined: Vec<String> = context_selector_groups
                .into_iter()
                .map(|context_selectors| {
                    combine_host_context_selectors(context_selectors, &selector_text, pseudo_prefix)
                })
                .collect();
            combined.join(", ")
        })
    }

    /// change a selector like 'div' to 'name div'
    fn scope_selectors(
        &mut self,
        css_text: &str,
        scope_selector: &str,
        host_selector: &str,
    ) -> String {
        process_rules(css_text, |rule| {
            let mut selector = rule.selector.clone();
            let mut content = rule.content.clone();
            if !rule.selector.starts_with('@') {
                if rule.is_block {
                    let selector_parts = js_split(&SELECTOR_SPLIT_RE, &selector);
                    let contains_deep = selector_parts
                        .iter()
                        .any(|part| is_match(&SHADOW_DEEP_SELECTOR_RE, part));

                    selector = self.scope_selector(&selector, scope_selector, host_selector, true);

                    content =
                        // Only recurse into content if there might be any child blocks.
                        // TODO: support something like `.parent { ::ng-deep { .child {} } }`
                        if !contains_deep && rule.content.contains('{') {
                            self.scope_selectors(&rule.content, scope_selector, host_selector)
                        } else {
                            self.strip_scoping_selectors(&rule.content)
                        };
                }
            } else if SCOPED_AT_RULE_IDENTIFIERS
                .iter()
                .any(|at_rule| rule.selector.starts_with(at_rule))
            {
                content = self.scope_selectors(&rule.content, scope_selector, host_selector);
            } else if rule.selector.starts_with("@font-face") || rule.selector.starts_with("@page")
            {
                content = self.strip_scoping_selectors(&rule.content);
            }
            CssRule::new(selector, content, rule.is_block)
        })
    }

    /// Handle a css text that is within a rule that should not contain scope selectors by simply
    /// removing them! An example of such a rule is `@font-face`.
    ///
    /// `@font-face` rules cannot contain nested selectors. Nor can they be nested under a
    /// selector. Normally this would be a syntax error by the author of the styles. But in some
    /// rare cases, such as importing styles from a library, and applying `:host ::ng-deep` to the
    /// imported styles, we can end up with broken css if the imported styles happen to contain
    /// @font-face rules.
    ///
    /// For example:
    ///
    /// ```text
    /// :host ::ng-deep {
    ///   import 'some/lib/containing/font-face';
    /// }
    ///
    /// Similar logic applies to `@page` rules which can contain a particular set of properties,
    /// as well as some specific at-rules. Since they can't be encapsulated, we have to strip
    /// any scoping selectors from them. For more information: https://www.w3.org/TR/css-page-3
    /// ```
    fn strip_scoping_selectors(&self, css_text: &str) -> String {
        process_rules(css_text, |rule| {
            let selector = replace_all(&SHADOW_DEEP_SELECTORS, &rule.selector, |_| " ".to_string());
            let selector = replace_first(&POLYFILL_HOST_NO_COMBINATOR_RE, &selector, |_| {
                " ".to_string()
            });
            CssRule::new(selector, rule.content, rule.is_block)
        })
    }

    /// `is_parent_selector` is used to distinguish the selectors which are coming from
    /// the initial selector string and any nested selectors, parsed recursively,
    /// for example `selector = 'a:where(.one)'` could be the parent, while recursive call
    /// would have `selector = '.one'`.
    fn scope_selector(
        &mut self,
        selector: &str,
        scope_selector: &str,
        host_selector: &str,
        is_parent_selector: bool,
    ) -> String {
        let scoped: Vec<String> = js_split(&SELECTOR_SPLIT_RE, selector)
            .into_iter()
            .map(|part| js_split(&SHADOW_DEEP_SELECTORS, part))
            .map(|deep_parts| {
                let (shallow_part, other_parts) = deep_parts
                    .split_first()
                    .map_or(("", &[][..]), |(first, rest)| (*first, rest));
                let scoped_shallow_part =
                    if self.selector_needs_scoping(shallow_part, scope_selector) {
                        self.apply_selector_scope(
                            shallow_part,
                            scope_selector,
                            host_selector,
                            is_parent_selector,
                        )
                    } else {
                        shallow_part.to_string()
                    };
                let mut joined = vec![scoped_shallow_part.as_str()];
                joined.extend_from_slice(other_parts);
                joined.join(" ")
            })
            .collect();
        scoped.join(", ")
    }

    fn selector_needs_scoping(&mut self, selector: &str, scope_selector: &str) -> bool {
        let re = self.make_scope_matcher(scope_selector);
        // A scope selector that is not a valid pattern matches nothing (upstream's `RegExp`
        // constructor would throw instead).
        !re.is_some_and(|re| is_match(re, selector))
    }

    fn make_scope_matcher(&mut self, scope_selector: &str) -> Option<&Regex> {
        let cached = self
            .scope_matcher
            .as_ref()
            .is_some_and(|(key, _)| key == scope_selector);
        if !cached {
            let escaped = scope_selector.replace('[', "\\[").replace(']', "\\]");
            let re = compile_regex(&format!("(?m)^({escaped}){SELECTOR_RE_SUFFIX}")).ok();
            self.scope_matcher = Some((scope_selector.to_string(), re));
        }
        self.scope_matcher.as_ref().and_then(|(_, re)| re.as_ref())
    }

    /// scope via name and [is=name]
    fn apply_simple_selector_scope(
        &self,
        selector: &str,
        scope_selector: &str,
        host_selector: &str,
    ) -> String {
        if is_match(&POLYFILL_HOST_RE, selector) {
            let replace_by = format!("[{host_selector}]");
            let mut result = selector.to_string();
            while is_match(&POLYFILL_HOST_NO_COMBINATOR_RE, &result) {
                result = replace_first(&POLYFILL_HOST_NO_COMBINATOR_RE, &result, |caps| {
                    let selector = group(caps, 1);
                    replace_first(&HOST_BEFORE_COLON_AFTER_RE, selector, |caps| {
                        let before = group(caps, 1);
                        let colon = group(caps, 2);
                        let after = group(caps, 3);
                        format!("{before}{replace_by}{colon}{after}")
                    })
                });
            }
            return replace_all(&POLYFILL_HOST_RE, &result, |_| replace_by.clone());
        }

        format!("{scope_selector} {selector}")
    }

    /// return a selector with [name] suffix on each simple selector
    /// e.g. .foo.bar > .zot becomes .foo[name].bar[name] > .zot[name]  /** @internal */
    fn apply_selector_scope(
        &mut self,
        selector: &str,
        scope_selector: &str,
        host_selector: &str,
        is_parent_selector: bool,
    ) -> String {
        let scope_selector = replace_all(&IS_RE, scope_selector, |caps| group(caps, 1).to_string());

        let attr_name = format!("[{scope_selector}]");

        let mut selector = selector.to_string();
        if is_parent_selector {
            let safe_selector = SafeSelector::new(&selector);
            selector = safe_selector.content().to_string();
            self.safe_selector = Some(safe_selector);
        }

        let mut scoped_selector = String::new();
        let mut start_index = 0;
        // Combinators aren't used as a delimiter if they are within parenthesis,
        // for example `:where(.one .two)` stays intact.
        // Similarly to selector separation by comma initially, negative lookahead
        // is used here to not break selectors within nested parenthesis up to three
        // nested layers.
        let sep = &*SELECTOR_COMBINATOR_SEP_RE;

        // If a selector appears before :host it should not be shimmed as it
        // matches on ancestor elements and not on elements in the host's shadow
        // `:host-context(div)` is transformed to
        // `-shadowcsshost-no-combinatordiv, div -shadowcsshost-no-combinator`
        // the `div` is not part of the component in the 2nd selectors and should not be scoped.
        // Historically `component-tag:host` was matching the component so we also want to
        // preserve this behavior to avoid breaking legacy apps (it should not match).
        // The behavior should be:
        // - `tag:host` -> `tag[h]` (this is to avoid breaking legacy apps, should not match
        //   anything)
        // - `tag :host` -> `tag [h]` (`tag` is not scoped because it's considered part of a
        //   `:host-context(tag)`)
        let has_host = selector.contains(POLYFILL_HOST_NO_COMBINATOR);
        // Only scope parts after or on the same level as the first
        // `-shadowcsshost-no-combinator` when it is present. The selector has the same level when
        // it is a part of a pseudo selector, like `:where()`, for example `:where(:host, .foo)`
        // would result in `.foo` being scoped.
        if is_parent_selector || self.should_scope_indicator {
            self.should_scope_indicator = !has_host;
        }

        let mut last_index = 0;
        while let Ok(Some(res)) = sep.captures_from_pos(selector.as_str(), last_index) {
            let Some(whole) = res.get(0) else {
                break;
            };
            last_index = whole.end();
            let separator = group(&res, 1);
            // Do not trim the selector, as otherwise this will break sourcemaps
            // when they are defined on multiple lines
            // Example:
            //  div,
            //  p { color: red}
            let part = &selector[start_index..whole.start()];

            // A space following an escaped hex value and followed by another hex character
            // (ie: ".\fc ber" for ".über") is not a separator between 2 selectors
            // also keep in mind that backslashes are replaced by a placeholder by SafeSelector
            // These escaped selectors happen for example when esbuild runs with
            // optimization.minify.
            if is_match(&ESC_PLACEHOLDER_RE, part)
                && selector
                    .as_bytes()
                    .get(whole.start() + 1)
                    .is_some_and(u8::is_ascii_hexdigit)
            {
                continue;
            }

            let scoped_part = self.pseudo_function_aware_scope_selector_part(
                part,
                &scope_selector,
                host_selector,
                &attr_name,
            );
            scoped_selector.push_str(&format!("{scoped_part} {separator} "));
            start_index = last_index;
        }

        let part = &selector[start_index..];
        let scoped_part = self.pseudo_function_aware_scope_selector_part(
            part,
            &scope_selector,
            host_selector,
            &attr_name,
        );
        scoped_selector.push_str(&scoped_part);

        // replace the placeholders with their original values
        // using values stored inside the `safeSelector` instance.
        match &self.safe_selector {
            Some(safe_selector) => safe_selector.restore(&scoped_selector),
            None => scoped_selector,
        }
    }

    /// Upstream's `_scopeSelectorPart` closure inside `_applySelectorScope`.
    fn scope_selector_part(
        &self,
        p: &str,
        scope_selector: &str,
        host_selector: &str,
        attr_name: &str,
    ) -> String {
        let mut scoped_p = js_trim(p).to_string();

        // Comments are replaced with placeholders before scoping. A part that only consists of
        // comments is not a selector and must be left untouched.
        if scoped_p.is_empty()
            || scoped_p == "&"
            || is_match(&ONLY_COMMENT_PLACEHOLDERS_RE, &scoped_p)
        {
            return p.to_string();
        }

        if p.contains(POLYFILL_HOST_NO_COMBINATOR) {
            scoped_p = self.apply_simple_selector_scope(p, scope_selector, host_selector);
            if !is_match(&POLYFILL_HOST_NO_COMBINATOR_OUTSIDE_PSEUDO_FUNCTION, p) {
                if let Ok(Some(caps)) = BEFORE_COLON_AFTER_RE.captures(scoped_p.as_str()) {
                    let before = group(&caps, 1);
                    let colon = group(&caps, 2);
                    let after = group(&caps, 3);
                    scoped_p = format!("{before}{attr_name}{colon}{after}");
                }
            }
        } else {
            // remove :host since it should be unnecessary
            let t = replace_all(&POLYFILL_HOST_RE, p, |_| String::new());
            if !t.is_empty() {
                if let Ok(Some(matches)) = BEFORE_COLON_AFTER_RE.captures(t.as_str()) {
                    scoped_p = format!(
                        "{}{attr_name}{}{}",
                        group(&matches, 1),
                        group(&matches, 2),
                        group(&matches, 3)
                    );
                }
            }
        }

        scoped_p
    }

    /// Upstream's `_pseudoFunctionAwareScopeSelectorPart` closure inside `_applySelectorScope`.
    ///
    /// Wraps `_scopeSelectorPart()` to not use it directly on selectors with
    /// pseudo selector functions like `:where()`. Selectors within pseudo selector
    /// functions are recursively sent to `_scopeSelector()`.
    fn pseudo_function_aware_scope_selector_part(
        &mut self,
        selector_part: &str,
        scope_selector: &str,
        host_selector: &str,
        attr_name: &str,
    ) -> String {
        // Collect all outer `:where()` and `:is()` selectors,
        // counting parenthesis to keep nested selectors intact.
        let mut pseudo_selector_parts: Vec<String> = Vec::new();
        let mut last_index = 0;
        while let Ok(Some(pseudo_selector_match)) =
            CSS_PREFIX_WITH_PSEUDO_SELECTOR_FUNCTION.find_from_pos(selector_part, last_index)
        {
            let mut opened_brackets = 1;
            let mut index = pseudo_selector_match.end();
            let bytes = selector_part.as_bytes();

            while index < bytes.len() {
                let current_symbol = bytes[index];
                index += 1;
                if current_symbol == b'(' {
                    opened_brackets += 1;
                    continue;
                }
                if current_symbol == b')' {
                    opened_brackets -= 1;
                    if opened_brackets == 0 {
                        break;
                    }
                    continue;
                }
            }

            pseudo_selector_parts.push(format!(
                "{}{}",
                pseudo_selector_match.as_str(),
                &selector_part[pseudo_selector_match.end()..index]
            ));
            last_index = index;
        }

        // If selector consists of only `:where()` and `:is()` on the outer level
        // scope those pseudo-selectors individually, otherwise scope the whole
        // selector.
        if pseudo_selector_parts.concat() == selector_part {
            pseudo_selector_parts
                .iter()
                .map(|selector_part| {
                    let css_pseudo_selector_function = CSS_PREFIX_WITH_PSEUDO_SELECTOR_FUNCTION
                        .find(selector_part)
                        .ok()
                        .flatten()
                        .map_or("", |m| m.as_str());

                    // Unwrap the pseudo selector to scope its contents.
                    // For example,
                    // - `:where(selectorToScope)` -> `selectorToScope`;
                    // - `:is(.foo, .bar)` -> `.foo, .bar`.
                    let selector_to_scope =
                        js_slice_to_last(selector_part, css_pseudo_selector_function.len());

                    if selector_to_scope.contains(POLYFILL_HOST_NO_COMBINATOR) {
                        self.should_scope_indicator = true;
                    }

                    let scoped_inner_part = self.scope_selector(
                        selector_to_scope,
                        scope_selector,
                        host_selector,
                        false,
                    );

                    // Put the result back into the pseudo selector function.
                    format!("{css_pseudo_selector_function}{scoped_inner_part})")
                })
                .collect()
        } else {
            self.should_scope_indicator =
                self.should_scope_indicator || selector_part.contains(POLYFILL_HOST_NO_COMBINATOR);
            if self.should_scope_indicator {
                self.scope_selector_part(selector_part, scope_selector, host_selector, attr_name)
            } else {
                selector_part.to_string()
            }
        }
    }

    fn insert_polyfill_host_in_css_text(&self, selector: &str) -> String {
        let selector = replace_all(&COLON_HOST_CONTEXT_RE, selector, |_| {
            POLYFILL_HOST_CONTEXT.to_string()
        });
        replace_all(&COLON_HOST_RE, &selector, |_| POLYFILL_HOST.to_string())
    }
}

struct SafeSelector {
    placeholders: Vec<String>,
    content: String,
}

impl SafeSelector {
    fn new(selector: &str) -> Self {
        let mut placeholders: Vec<String> = Vec::new();
        let mut index = 0;

        // Replaces attribute selectors with placeholders.
        // The WS in [attr="va lue"] would otherwise be interpreted as a selector separator.
        let selector = Self::escape_regex_matches(
            selector,
            &ATTRIBUTE_SELECTOR_RE,
            &mut placeholders,
            &mut index,
        );

        // CSS allows for certain special characters to be used in selectors if they're escaped.
        // E.g. `.foo:blue` won't match a class called `foo:blue`, because the colon denotes a
        // pseudo-class, but writing `.foo\:blue` will match, because the colon was escaped.
        // Replace all escape sequences (`\` followed by a character) with a placeholder so
        // that our handling of pseudo-selectors doesn't mess with them.
        // Escaped characters have a specific placeholder so they can be detected separately.
        let selector = replace_all(&ESCAPE_SEQUENCE_RE, &selector, |caps| {
            let replace_by = format!("__esc-ph-{index}__");
            placeholders.push(group(caps, 1).to_string());
            index += 1;
            replace_by
        });

        // Replaces the expression in `:nth-child(2n + 1)` with a placeholder.
        // WS and "+" would otherwise be interpreted as selector separators.
        let content = replace_all(&NTH_REGEX, &selector, |caps| {
            let pseudo = group(caps, 1);
            let exp = group(caps, 2);
            let replace_by = format!("__ph-{index}__");
            placeholders.push(format!("({exp})"));
            index += 1;
            format!("{pseudo}{replace_by}")
        });

        Self {
            placeholders,
            content,
        }
    }

    fn restore(&self, content: &str) -> String {
        replace_all(&RESTORE_PLACEHOLDER_RE, content, |caps| {
            // Upstream reads an index past the end as `undefined`, which interpolates as that
            // word.
            group(caps, 1)
                .parse::<usize>()
                .ok()
                .and_then(|index| self.placeholders.get(index))
                .map_or("undefined", String::as_str)
                .to_string()
        })
    }

    fn content(&self) -> &str {
        &self.content
    }

    /// Replaces all of the substrings that match a regex within a
    /// special string (e.g. `__ph-0__`, `__ph-1__`, etc).
    fn escape_regex_matches(
        content: &str,
        pattern: &Regex,
        placeholders: &mut Vec<String>,
        index: &mut usize,
    ) -> String {
        replace_all(pattern, content, |caps| {
            let replace_by = format!("__ph-{index}__");
            placeholders.push(group(caps, 1).to_string());
            *index += 1;
            replace_by
        })
    }
}

fn compile_regex(pattern: &str) -> Result<Regex, fancy_regex::Error> {
    RegexBuilder::new(pattern)
        .seek(true)
        .backtrack_limit(usize::MAX)
        .build()
}

/// Compiles one of upstream's module-level regexes once.
macro_rules! regex {
    ($name:ident, $pattern:expr) => {
        static $name: LazyLock<Regex> = LazyLock::new(|| {
            compile_regex(&$pattern).expect(concat!("invalid regex ", stringify!($name)))
        });
    };
}

const CSS_SCOPED_PSEUDO_FUNCTION_PREFIX: &str = r"(:(where|is)\()?";
regex!(
    CSS_PREFIX_WITH_PSEUDO_SELECTOR_FUNCTION,
    r"(?i):(where|is)\("
);
const POLYFILL_HOST: &str = "-shadowcsshost";
// note: :host-context pre-processed to -shadowcsshostcontext.
const POLYFILL_HOST_CONTEXT: &str = "-shadowcsscontext";
// Matches text content with no parentheses, e.g., "foo"
const NO_PARENS: &str = r"[^)(]*";
// Matches content with at most ONE level of nesting, e.g., "a(b)c"
static LEVEL1_PARENS: LazyLock<String> =
    LazyLock::new(|| format!(r"(?:\({NO_PARENS}\)|{NO_PARENS})+?"));
// Matches content with at most TWO levels of nesting, e.g., "a(b(c)d)e"
static LEVEL2_PARENS: LazyLock<String> =
    LazyLock::new(|| format!(r"(?:\({}\)|{NO_PARENS})+?", *LEVEL1_PARENS));
static PAREN_SUFFIX: LazyLock<String> = LazyLock::new(|| format!(r"(?:\(({})\))", *LEVEL2_PARENS));
regex!(
    NTH_REGEX,
    format!(r"(:nth-[-A-Za-z0-9_]+){}", *PAREN_SUFFIX)
);
regex!(
    CSS_COLON_HOST_RE,
    format!("(?im){POLYFILL_HOST}{}?([^,{{]*)", *PAREN_SUFFIX)
);
// note: :host-context patterns are terminated with `{`, as opposed to :host which
// is both `{` and `,` because :host-context handles top-level commas differently.
static HOST_CONTEXT_PATTERN: LazyLock<String> =
    LazyLock::new(|| format!("{POLYFILL_HOST_CONTEXT}{}([^{{]*)", *PAREN_SUFFIX));
regex!(
    CSS_COLON_HOST_CONTEXT_RE_GLOBAL,
    format!(
        "(?im){CSS_SCOPED_PSEUDO_FUNCTION_PREFIX}({})",
        *HOST_CONTEXT_PATTERN
    )
);
const POLYFILL_HOST_NO_COMBINATOR: &str = "-shadowcsshost-no-combinator";
regex!(
    POLYFILL_HOST_NO_COMBINATOR_OUTSIDE_PSEUDO_FUNCTION,
    format!(r"{POLYFILL_HOST_NO_COMBINATOR}(?![^(]*\))")
);
regex!(
    POLYFILL_HOST_NO_COMBINATOR_RE,
    r"-shadowcsshost-no-combinator([^\s,]*)"
);

// The deep combinator is deprecated in the CSS spec
// Support for `>>>`, `deep`, `::ng-deep` is then also deprecated and will be removed in the
// future. see https://github.com/angular/angular/pull/17677
regex!(SHADOW_DEEP_SELECTORS, r"(?:>>>)|(?:/deep/)|(?:::ng-deep)");
// Upstream keeps a non-global copy for `.test()`; Rust regexes carry no `lastIndex`, so it is the
// same pattern.
regex!(SHADOW_DEEP_SELECTOR_RE, r"(?:>>>)|(?:/deep/)|(?:::ng-deep)");

// Splits the selector into independent parts by `,` (comma) unless comma is within parenthesis,
// for example `:is(.one, two)`. Negative lookup after comma allows not splitting inside nested
// parenthesis, up to three levels (((,))).
regex!(
    SELECTOR_SPLIT_RE,
    r" ?,(?!(?:[^)(]*(?:\([^)(]*(?:\([^)(]*(?:\([^)(]*\)[^)(]*)*\)[^)(]*)*\)[^)(]*)*\))) ?"
);
const SELECTOR_RE_SUFFIX: &str = r"([>\s~+\[.,{:][\s\S]*)?$";
regex!(POLYFILL_HOST_RE, r"(?im)-shadowcsshost");
regex!(COLON_HOST_RE, r"(?im):host(?!\-context)");
regex!(COLON_HOST_CONTEXT_RE, r"(?im):host-context(?=\(\s*[^)\s])");

regex!(NEW_LINES_RE, r"\r?\n");
regex!(COMMENT_RE, r"/\*[\s\S]*?\*/");
regex!(COMMENT_WITH_HASH_RE, r"/\*\s*#\s*source(Mapping)?URL=");
const COMMENT_PLACEHOLDER: &str = "%COMMENT%";
regex!(COMMENT_WITH_HASH_PLACE_HOLDER_RE, COMMENT_PLACEHOLDER);
regex!(
    ONLY_COMMENT_PLACEHOLDERS_RE,
    format!("^(?:{COMMENT_PLACEHOLDER})+$")
);

const BLOCK_PLACEHOLDER: &str = "%BLOCK%";
// Upstream writes `{%BLOCK%}?`, whose braces JavaScript reads as literals; Rust needs them
// escaped.
regex!(
    RULE_RE,
    format!(
        r"(\s*(?:{COMMENT_PLACEHOLDER}\s*)*)([^;\{{\}}]+?)(\s*)((?:\{{%BLOCK%\}}?\s*;?)|(?:\s*;)|$)"
    )
);
const CONTENT_PAIRS: &[(u8, u8)] = &[(b'{', b'}')];

const COMMA_IN_PLACEHOLDER: &str = "%COMMA_IN_PLACEHOLDER%";
const SEMI_IN_PLACEHOLDER: &str = "%SEMI_IN_PLACEHOLDER%";
const COLON_IN_PLACEHOLDER: &str = "%COLON_IN_PLACEHOLDER%";
const LBRACE_IN_PLACEHOLDER: &str = "%LBRACE_IN_PLACEHOLDER%";
const RBRACE_IN_PLACEHOLDER: &str = "%RBRACE_IN_PLACEHOLDER%";

// Matches any CSS variable name, defined by a double-hyphen followed by any valid ident.
// https://www.w3.org/TR/css-syntax-3/#ident-token-diagram
regex!(
    CSS_VARIABLE_RE,
    r"(var\(\s*|@property\s+)?(--(?:[a-zA-Z0-9_-]|[^\x00-\x7F])+)(\s*:)?"
);

// Inline regexes upstream writes at their use sites, named after what they match.

// `_scopeLocalKeyframeDeclarations`
regex!(
    KEYFRAMES_DECLARATION_RE,
    format!(r#"(^@(?:-webkit-)?keyframes(?:\s+))(['"]?)({JS_DOT}+)\2(\s*)$"#)
);
// `_scopeAnimationKeyframe`
regex!(
    ANIMATION_KEYFRAME_RE,
    format!(r#"^(\s*)(['"]?)({JS_DOT}+?)\2(\s*)$"#)
);
/// Upstream `_animationDeclarationKeyframesRe`: Regular expression used to extrapolate the
/// possible keyframes from an animation declaration (with possibly multiple animation
/// definitions)
///
/// The regular expression can be divided in three parts
///  - (^|\s+|,)
///    captures how many (if any) leading whitespaces are present or a comma
///  - (?:(?:(['"])((?:\\\\|\\\2|(?!\2).)+)\2)|(-?[A-Za-z][\w\-]*))
///    captures two different possible keyframes, ones which are quoted or ones which are valid
///    css indents (custom properties excluded)
///  - (?=[,\s;]|$)
///    simply matches the end of the possible keyframe, valid endings are: a comma, a space, a
///    semicolon or the end of the string
static ANIMATION_DECLARATION_KEYFRAMES_RE: LazyLock<Regex> = LazyLock::new(|| {
    compile_regex(&format!(
        r#"(^|\s+|,)(?:(?:(['"])((?:\\\\|\\\2|(?!\2){JS_DOT})+)\2)|(-?[A-Za-z][A-Za-z0-9_\-]*))(?=[,\s]|$)"#
    ))
    .expect("invalid regex ANIMATION_DECLARATION_KEYFRAMES_RE")
});
// `_scopeAnimationRule`
regex!(
    ANIMATION_RULE_RE,
    r"((?:^|[\s;{])(?:-webkit-)?animation\s*:\s*)([^;}]+)"
);
regex!(
    ANIMATION_NAME_RULE_RE,
    r"((?:^|[\s;{])(?:-webkit-)?animation-name(?:\s*):(?:\s*))([^;}]+)"
);
// `_applySimpleSelectorScope`
regex!(
    HOST_BEFORE_COLON_AFTER_RE,
    format!(r"([^:\)]*)(:*)({JS_DOT}*)")
);
// `_applySelectorScope`
regex!(IS_RE, r"\[is=([^\]]*)\]");
regex!(BEFORE_COLON_AFTER_RE, r"([^:]*)(:*)([\s\S]*)");
regex!(
    SELECTOR_COMBINATOR_SEP_RE,
    r"( |>|\+|~(?!=))(?!([^)(]*(?:\([^)(]*(?:\([^)(]*(?:\([^)(]*\)[^)(]*)*\)[^)(]*)*\)[^)(]*)*\)))\s*"
);
regex!(ESC_PLACEHOLDER_RE, r"__esc-ph-([0-9]+)__");
// `SafeSelector`
regex!(ATTRIBUTE_SELECTOR_RE, r"(\[[^\]]*\])");
regex!(ESCAPE_SEQUENCE_RE, format!(r"(\\{JS_DOT})"));
regex!(RESTORE_PLACEHOLDER_RE, r"__(?:ph|esc-ph)-([0-9]+)__");
// `unescapeQuotes`
regex!(UNESCAPE_QUOTES_RE, r#"((?:^|[^\\])(?:\\\\)*)\\(?=['"])"#);

/// Transforms CSS variables within a stylesheet to include a namespace placeholder.
///
/// E.g. `--foo: bar;` becomes `--%NS%foo: bar;`
/// E.g. `color: var(--foo);` becomes `color: var(--%NS%foo);`
/// E.g. `@property --foo` becomes `@property --%NS%foo`
///
/// If a variable is prefixed with `--global--`, it is NOT namespaced and the prefix is removed.
/// E.g. `--global--mycolor: red;` becomes `--mycolor: red;`
pub fn namespace_css_variables(css_text: &str) -> String {
    replace_all(&CSS_VARIABLE_RE, css_text, |caps| {
        let prefix = caps.get(1).map(|m| m.as_str());
        let var_name = group(caps, 2);
        let trailing_colon = caps.get(3).map(|m| m.as_str());
        // Check for a leading `var(`, `@property`, or trailing `:` to approximate whether we're
        // operating on a real CSS variable, not another piece of syntax that resembles it.
        // For example, this guards against:
        // - `.foo--bar {}`
        // - `/* --foo */`
        // - `p { content: "--foo" }`
        // - `[data---bar] {}`
        // - `[data-status=foo--bar] {}`
        // etc.
        if prefix.is_none() && trailing_colon.is_none() {
            return group(caps, 0).to_string();
        }
        format!(
            "{}{}{}",
            prefix.unwrap_or(""),
            namespace_css_variable(var_name),
            trailing_colon.unwrap_or("")
        )
    })
}

/// Upstream `namespaceCssVariable` (`packages/compiler/src/util.ts`).
pub fn namespace_css_variable(var_name: &str) -> String {
    // TODO: Enforce this in v23. This is a breaking change.
    //       Enable tests under platform-browser and compiler matching "has a single hyphen".
    // (Upstream keeps the enforcement commented out between g3-only markers.)

    if let Some(rest) = var_name.strip_prefix("--global--") {
        format!("--{rest}")
    } else {
        format!("--%NS%{}", var_name.get(2..).unwrap_or(""))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CssRule {
    pub selector: String,
    pub content: String,
    pub is_block: bool,
}

impl CssRule {
    pub fn new(selector: impl Into<String>, content: impl Into<String>, is_block: bool) -> Self {
        Self {
            selector: selector.into(),
            content: content.into(),
            is_block,
        }
    }
}

pub fn process_rules(input: &str, mut rule_callback: impl FnMut(CssRule) -> CssRule) -> String {
    let escaped = escape_in_strings(input);
    let input_with_escaped_blocks = escape_blocks(&escaped, CONTENT_PAIRS, BLOCK_PLACEHOLDER);
    let mut next_block_index = 0;
    let escaped_result = replace_all(&RULE_RE, &input_with_escaped_blocks.escaped_string, |m| {
        let selector = group(m, 2);
        let mut content = String::new();
        let mut suffix = group(m, 4);
        let mut content_prefix = "";
        let mut has_block = false;
        if suffix.starts_with(&format!("{{{BLOCK_PLACEHOLDER}")) {
            // A `{%BLOCK%` the input itself spelled has no block behind it; upstream reads
            // `undefined` there, which this reads as empty content.
            content = input_with_escaped_blocks
                .blocks
                .get(next_block_index)
                .cloned()
                .unwrap_or_default();
            next_block_index += 1;
            suffix = &suffix[BLOCK_PLACEHOLDER.len() + 1..];
            content_prefix = "{";
            has_block = true;
        }
        let rule = rule_callback(CssRule::new(selector, content, has_block));
        format!(
            "{}{}{}{content_prefix}{}{suffix}",
            group(m, 1),
            rule.selector,
            group(m, 3),
            rule.content
        )
    });
    unescape_in_strings(&escaped_result)
}

struct StringWithEscapedBlocks {
    escaped_string: String,
    blocks: Vec<String>,
}

fn escape_blocks(
    input: &str,
    char_pairs: &[(u8, u8)],
    placeholder: &str,
) -> StringWithEscapedBlocks {
    let mut result_parts: Vec<&str> = Vec::new();
    let mut escaped_blocks: Vec<String> = Vec::new();
    let mut open_char_count = 0;
    let mut non_block_start_index = 0;
    let mut block_start_index: Option<usize> = None;
    let mut open_char: Option<u8> = None;
    let mut close_char: Option<u8> = None;

    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let char = bytes[i];
        if char == b'\\' {
            i += 1;
        } else if Some(char) == close_char {
            open_char_count -= 1;
            if open_char_count == 0 {
                let start = block_start_index.unwrap_or(i);
                escaped_blocks.push(input[start..i].to_string());
                result_parts.push(placeholder);
                non_block_start_index = i;
                block_start_index = None;
                open_char = None;
                close_char = None;
            }
        } else if Some(char) == open_char {
            open_char_count += 1;
        } else if open_char_count == 0 {
            if let Some(&(open, close)) = char_pairs.iter().find(|(open, _)| *open == char) {
                open_char = Some(open);
                close_char = Some(close);
                open_char_count = 1;
                block_start_index = Some(i + 1);
                result_parts.push(&input[non_block_start_index..i + 1]);
            }
        }
        i += 1;
    }

    if let Some(block_start_index) = block_start_index {
        escaped_blocks.push(input[block_start_index..].to_string());
        result_parts.push(placeholder);
    } else {
        result_parts.push(&input[non_block_start_index..]);
    }

    StringWithEscapedBlocks {
        escaped_string: result_parts.concat(),
        blocks: escaped_blocks,
    }
}

/// Object containing as keys characters that should be substituted by placeholders
/// when found in strings during the css text parsing, and as values the respective
/// placeholders
fn escape_in_string_placeholder(char: char) -> Option<&'static str> {
    match char {
        ';' => Some(SEMI_IN_PLACEHOLDER),
        ',' => Some(COMMA_IN_PLACEHOLDER),
        ':' => Some(COLON_IN_PLACEHOLDER),
        '{' => Some(LBRACE_IN_PLACEHOLDER),
        '}' => Some(RBRACE_IN_PLACEHOLDER),
        _ => None,
    }
}

/// Parse the provided css text and inside strings (meaning, inside pairs of unescaped single or
/// double quotes) replace specific characters with their respective placeholders as indicated
/// by the `ESCAPE_IN_STRING_MAP` map.
///
/// For example convert the text
///  `animation: "my-anim:at\"ion" 1s;`
/// to
///  `animation: "my-anim%COLON_IN_PLACEHOLDER%at\"ion" 1s;`
///
/// This is necessary in order to remove the meaning of some characters when found inside strings
/// (for example `;` indicates the end of a css declaration, `,` the sequence of values and `:` the
/// division between property and value during a declaration, none of these meanings apply when
/// such characters are within strings and so in order to prevent parsing issues they need to be
/// replaced with placeholder text for the duration of the css manipulation process).
///
/// Upstream splices each placeholder into the string it scans; this builds a new string instead,
/// which visits the same characters.
fn escape_in_strings(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let mut current_quote_char: Option<char> = None;
    let mut chars = input.chars();
    while let Some(char) = chars.next() {
        if char == '\\' {
            result.push(char);
            if let Some(escaped) = chars.next() {
                result.push(escaped);
            }
            continue;
        }
        if let Some(quote) = current_quote_char {
            // index i is inside a quoted sub-string
            if char == quote {
                current_quote_char = None;
            } else if let Some(placeholder) = escape_in_string_placeholder(char) {
                result.push_str(placeholder);
                continue;
            }
        } else if char == '\'' || char == '"' {
            current_quote_char = Some(char);
        }
        result.push(char);
    }
    result
}

/// Replace in a string all occurrences of keys in the `ESCAPE_IN_STRING_MAP` map with their
/// original representation, this is simply used to revert the changes applied by the
/// escapeInStrings function.
///
/// For example it reverts the text:
///  `animation: "my-anim%COLON_IN_PLACEHOLDER%at\"ion" 1s;`
/// to it's original form of:
///  `animation: "my-anim:at\"ion" 1s;`
///
/// Note: For the sake of simplicity this function does not check that the placeholders are
/// actually inside strings as it would anyway be extremely unlikely to find them outside of
/// strings.
fn unescape_in_strings(input: &str) -> String {
    input
        .replace(COMMA_IN_PLACEHOLDER, ",")
        .replace(SEMI_IN_PLACEHOLDER, ";")
        .replace(COLON_IN_PLACEHOLDER, ":")
        .replace(LBRACE_IN_PLACEHOLDER, "{")
        .replace(RBRACE_IN_PLACEHOLDER, "}")
}

/// Unescape all quotes present in a string, but only if the string was actually already
/// quoted.
///
/// This generates a "canonical" representation of strings which can be used to match strings
/// which would otherwise only differ because of differently escaped quotes.
///
/// For example it converts the string (assumed to be quoted):
///  `this \\"is\\" a \\'\\\\'test`
/// to:
///  `this "is" a '\\\\'test`
/// (note that the latter backslashes are not removed as they are not actually escaping the single
/// quote)
///
/// `is_quoted`: boolean indicating whether the string was quoted inside a bigger string (if not
/// then it means that it doesn't represent an inner string and thus no unescaping is required)
fn unescape_quotes(str: &str, is_quoted: bool) -> String {
    if !is_quoted {
        return str.to_string();
    }
    replace_all(&UNESCAPE_QUOTES_RE, str, |caps| group(caps, 1).to_string())
}

/// Combine the `contextSelectors` with the `hostMarker` and the `otherSelectors`
/// to create a selector that matches the same as `:host-context()`.
///
/// Given a single context selector `A` we need to output selectors that match on the host and as
/// an ancestor of the host:
///
/// ```text
/// A <hostMarker>, A<hostMarker> {}
/// ```
///
/// When there is more than one context selector we also have to create combinations of those
/// selectors with each other. For example if there are `A` and `B` selectors the output is:
///
/// ```text
/// AB<hostMarker>, AB <hostMarker>, A B<hostMarker>,
/// B A<hostMarker>, A B <hostMarker>, B A <hostMarker> {}
/// ```
///
/// And so on...
fn combine_host_context_selectors(
    mut context_selectors: Vec<String>,
    other_selectors: &str,
    pseudo_prefix: &str,
) -> String {
    let host_marker = POLYFILL_HOST_NO_COMBINATOR;
    let other_selectors_has_host = is_match(&POLYFILL_HOST_RE, other_selectors);

    // If there are no context selectors then just output a host marker
    let Some(last) = context_selectors.pop() else {
        return format!("{host_marker}{other_selectors}");
    };

    let mut combined: Vec<String> = vec![last];
    while let Some(context_selector) = context_selectors.pop() {
        let length = combined.len();
        combined.resize(length * 3, String::new());
        for i in 0..length {
            let previous_selectors = combined[i].clone();
            // Add the new selector as a descendant of the previous selectors
            combined[length * 2 + i] = format!("{previous_selectors} {context_selector}");
            // Add the new selector as an ancestor of the previous selectors
            combined[length + i] = format!("{context_selector} {previous_selectors}");
            // Add the new selector to act on the same element as the previous selectors
            combined[i] = format!("{context_selector}{previous_selectors}");
        }
    }
    // Finally connect the selector to the `hostMarker`s: either acting directly on the host
    // (A<hostMarker>) or as an ancestor (A <hostMarker>).
    let selectors: Vec<String> = combined
        .iter()
        .map(|s| {
            if other_selectors_has_host {
                format!("{pseudo_prefix}{s}{other_selectors}")
            } else {
                format!(
                    "{pseudo_prefix}{s}{host_marker}{other_selectors}, {pseudo_prefix}{s} {host_marker}{other_selectors}"
                )
            }
        })
        .collect();
    selectors.join(",")
}

/// Mutate the given `groups` array so that there are `multiples` clones of the original array
/// stored.
///
/// For example `repeatGroups([a, b], 3)` will result in `[a, b, a, b, a, b]` - but importantly
/// the newly added groups will be clones of the original.
pub fn repeat_groups(groups: &mut Vec<Vec<String>>, multiples: usize) {
    let length = groups.len();
    for _ in 1..multiples {
        for j in 0..length {
            let clone = groups[j].clone();
            groups.push(clone);
        }
    }
}

/// The attribute `compileComponentFromMetadata` scopes the host element with (upstream
/// `HOST_ATTR`); the runtime replaces `%COMP%` with the component's id.
pub const HOST_ATTR: &str = "_nghost-%COMP%";
/// The attribute `compileComponentFromMetadata` scopes elements in the component's view with
/// (upstream `CONTENT_ATTR`).
pub const CONTENT_ATTR: &str = "_ngcontent-%COMP%";

/// Upstream `compileStyles` (`render3/view/compiler.ts`): shims each stylesheet of one component
/// with a single `ShadowCss` instance, as upstream does.
pub fn compile_styles(styles: &[String], selector: &str, host_selector: &str) -> Vec<String> {
    let mut shadow_css = ShadowCss::new();
    styles
        .iter()
        .map(|style| shadow_css.shim_css_text(style, selector, host_selector))
        .collect()
}

// JavaScript string and regex semantics.

/// The text of capture group `index`, or `""` when it did not participate (where a JavaScript
/// replace callback receives `undefined`, which upstream only ever tests for truthiness or
/// interpolates after defaulting).
fn group<'t>(caps: &Captures<'t, str>, index: usize) -> &'t str {
    caps.get(index).map_or("", |m| m.as_str())
}

/// `RegExp.prototype.test`. A match that exceeds the backtracking limit counts as no match.
fn is_match(re: &Regex, text: &str) -> bool {
    re.is_match(text).unwrap_or(false)
}

/// `String.prototype.replace` with a global regex and a replacer function.
fn replace_all(
    re: &Regex,
    text: &str,
    replacer: impl FnMut(&Captures<'_, str>) -> String,
) -> String {
    replace_matches(re, text, true, replacer)
}

/// `String.prototype.replace` with a non-global regex and a replacer function.
fn replace_first(
    re: &Regex,
    text: &str,
    replacer: impl FnMut(&Captures<'_, str>) -> String,
) -> String {
    replace_matches(re, text, false, replacer)
}

fn replace_matches(
    re: &Regex,
    text: &str,
    global: bool,
    mut replacer: impl FnMut(&Captures<'_, str>) -> String,
) -> String {
    let mut result = String::with_capacity(text.len());
    let mut last_end = 0;
    let mut search_from = 0;
    while search_from <= text.len() {
        let Ok(Some(caps)) = re.captures_from_pos(text, search_from) else {
            break;
        };
        let Some(whole) = caps.get(0) else {
            break;
        };
        result.push_str(&text[last_end..whole.start()]);
        result.push_str(&replacer(&caps));
        last_end = whole.end();
        if !global {
            break;
        }
        // Like JavaScript, step past an empty match so the search makes progress.
        search_from = if whole.start() == whole.end() {
            next_char_boundary(text, whole.end())
        } else {
            whole.end()
        };
    }
    result.push_str(&text[last_end..]);
    result
}

fn next_char_boundary(text: &str, index: usize) -> usize {
    text[index..]
        .chars()
        .next()
        .map_or(index + 1, |c| index + c.len_utf8())
}

/// `String.prototype.split` with a regex separator that has no capture groups and never matches
/// the empty string, which is true of every separator upstream splits on. For such a separator
/// JavaScript splits at each leftmost non-overlapping match, and an empty input yields `[""]`.
fn js_split<'t>(re: &Regex, text: &'t str) -> Vec<&'t str> {
    let mut parts = Vec::new();
    let mut last_end = 0;
    while let Ok(Some(m)) = re.find_from_pos(text, last_end) {
        if m.start() == m.end() {
            // Not reachable with upstream's separators; stop rather than loop.
            break;
        }
        parts.push(&text[last_end..m.start()]);
        last_end = m.end();
    }
    parts.push(&text[last_end..]);
    parts
}

/// `str.slice(start, -1)`: from `start` up to, but excluding, the last character.
fn js_slice_to_last(text: &str, start: usize) -> &str {
    let end = text
        .char_indices()
        .next_back()
        .map_or(0, |(index, _)| index);
    text.get(start..end).unwrap_or("")
}

/// JavaScript's `WhiteSpace` and `LineTerminator`, which `String.prototype.trim` strips: Rust's
/// `char::is_whitespace` less U+0085 (not JavaScript whitespace) plus U+FEFF (which is).
fn is_js_whitespace(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

/// `String.prototype.trim`.
fn js_trim(text: &str) -> &str {
    text.trim_matches(is_js_whitespace)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upstream_regexes_compile() {
        for re in [
            &*CSS_PREFIX_WITH_PSEUDO_SELECTOR_FUNCTION,
            &*NTH_REGEX,
            &*CSS_COLON_HOST_RE,
            &*CSS_COLON_HOST_CONTEXT_RE_GLOBAL,
            &*POLYFILL_HOST_NO_COMBINATOR_OUTSIDE_PSEUDO_FUNCTION,
            &*POLYFILL_HOST_NO_COMBINATOR_RE,
            &*SHADOW_DEEP_SELECTORS,
            &*SHADOW_DEEP_SELECTOR_RE,
            &*SELECTOR_SPLIT_RE,
            &*POLYFILL_HOST_RE,
            &*COLON_HOST_RE,
            &*COLON_HOST_CONTEXT_RE,
            &*NEW_LINES_RE,
            &*COMMENT_RE,
            &*COMMENT_WITH_HASH_RE,
            &*COMMENT_WITH_HASH_PLACE_HOLDER_RE,
            &*ONLY_COMMENT_PLACEHOLDERS_RE,
            &*RULE_RE,
            &*CSS_VARIABLE_RE,
            &*KEYFRAMES_DECLARATION_RE,
            &*ANIMATION_KEYFRAME_RE,
            &*ANIMATION_DECLARATION_KEYFRAMES_RE,
            &*ANIMATION_RULE_RE,
            &*ANIMATION_NAME_RULE_RE,
            &*HOST_BEFORE_COLON_AFTER_RE,
            &*IS_RE,
            &*BEFORE_COLON_AFTER_RE,
            &*SELECTOR_COMBINATOR_SEP_RE,
            &*ESC_PLACEHOLDER_RE,
            &*ATTRIBUTE_SELECTOR_RE,
            &*ESCAPE_SEQUENCE_RE,
            &*RESTORE_PLACEHOLDER_RE,
            &*UNESCAPE_QUOTES_RE,
        ] {
            assert!(re.is_match("").is_ok());
        }
    }

    #[test]
    fn caret_does_not_match_at_search_offset() {
        // `replace_all` resumes searches mid-string; `^` must still mean start of input, as
        // with a JavaScript global regex's `lastIndex`.
        assert_eq!(unescape_quotes(r#"\"\""#, true), r#""""#);
        assert_eq!(
            replace_all(&ANIMATION_RULE_RE, "xanimation: a", |_| "!".into()),
            "xanimation: a"
        );
    }

    #[test]
    fn js_split_matches_javascript() {
        assert_eq!(js_split(&SELECTOR_SPLIT_RE, ""), vec![""]);
        assert_eq!(js_split(&SELECTOR_SPLIT_RE, "a, b"), vec!["a", "b"]);
        assert_eq!(
            js_split(&SELECTOR_SPLIT_RE, ":is(a, b), c"),
            vec![":is(a, b)", "c"]
        );
    }

    #[test]
    fn js_slice_to_last_drops_last_character() {
        assert_eq!(js_slice_to_last(":is(a)", 4), "a");
        assert_eq!(js_slice_to_last(":is(", 4), "");
        assert_eq!(js_slice_to_last(":is(ü", 4), "");
    }

    #[test]
    fn shims_trailing_host_in_over_1mb_stylesheet() {
        let filler = ".a { color: red; }\n";
        let repeat_count = (1_100_000 / filler.len()) + 1;
        let mut css = String::with_capacity(repeat_count * filler.len() + 64);
        for _ in 0..repeat_count {
            css.push_str(filler);
        }
        css.push_str(":host { display: block; }\n");
        assert!(css.len() > 1_000_000);

        let shimmed = ShadowCss::new().shim_css_text(&css, "_ngcontent-c0", "_nghost-c0");
        assert!(
            shimmed.ends_with("[_nghost-c0] { display: block; }"),
            "expected trailing :host to be shimmed, tail was: {:?}",
            &shimmed[shimmed.len().saturating_sub(80)..]
        );
    }
}
