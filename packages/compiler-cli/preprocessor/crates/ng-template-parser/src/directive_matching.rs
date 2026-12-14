//! CSS selector parsing and matching: port of upstream `directive_matching.ts`.
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/directive_matching.ts

use std::cell::Cell;
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

/// A match of upstream's `_SELECTOR_REGEXP`:
///
/// ```text
/// (\:not\()|                                      1: ":not("
/// (([\.\#]?)[-\w]+)|                              2: "tag"; 3: "."/"#";
/// (?:\[([-.\w*\\$]+)(?:=(["']?)([^\]"']*)\5)?\])| 4: attribute; 5: attribute_string;
///                                                 6: attribute_value
/// (\))|                                           7: ")"
/// (\s*,\s*)                                       8: ","
/// ```
///
/// Each variant is the alternative that matched (`SelectorRegexp`'s groups).
enum SelectorRegexpMatch<'a> {
    /// `:not(` (group 1).
    Not,
    /// `tag`, `.class` or `#id` (groups 2 and 3): the prefix (`.`/`#`, if any) and the whole
    /// token including it.
    Tag { prefix: Option<char>, tag: &'a str },
    /// `[name]`, `[name=value]`, `[name="value"]`, `[name='value']` (groups 4 and 6).
    Attribute {
        name: &'a str,
        value: Option<&'a str>,
    },
    /// `)` (group 7).
    NotEnd,
    /// `\s*,\s*` (group 8).
    Separator,
}

/// `\w` in a JavaScript regular expression without the `u` flag.
fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// `\s` in a JavaScript regular expression: `WhiteSpace` and `LineTerminator`, i.e. Rust's
/// `char::is_whitespace` less U+0085 plus U+FEFF.
fn is_js_space(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

/// Tries each alternative of `_SELECTOR_REGEXP` at byte offset `pos`, in the regexp's order.
/// Returns the match and the offset right after it.
fn match_selector_regexp_at(s: &str, pos: usize) -> Option<(SelectorRegexpMatch<'_>, usize)> {
    let rest = &s[pos..];
    // 1: ":not("
    if rest.starts_with(":not(") {
        return Some((SelectorRegexpMatch::Not, pos + ":not(".len()));
    }
    // 2: "tag"; 3: "."/"#". `[\.\#]?` is greedy but backtracks to the empty prefix, after which
    // `[-\w]+` cannot match a `.`/`#`, so a prefix without a name never matches.
    let (prefix, name_start) = match rest.chars().next() {
        Some(c @ ('.' | '#')) => (Some(c), 1),
        _ => (None, 0),
    };
    let name_len = rest[name_start..]
        .find(|c: char| !(c == '-' || is_word(c)))
        .unwrap_or(rest.len() - name_start);
    if name_len > 0 {
        let end = name_start + name_len;
        return Some((
            SelectorRegexpMatch::Tag {
                prefix,
                tag: &rest[..end],
            },
            pos + end,
        ));
    }
    // 4: attribute; 5: attribute_string; 6: attribute_value
    if let Some((attribute, len)) = match_attribute(rest) {
        return Some((attribute, pos + len));
    }
    // 7: ")"
    if rest.starts_with(')') {
        return Some((SelectorRegexpMatch::NotEnd, pos + 1));
    }
    // 8: ","
    let after_leading = rest.trim_start_matches(is_js_space);
    if let Some(after_comma) = after_leading.strip_prefix(',') {
        let after_trailing = after_comma.trim_start_matches(is_js_space);
        return Some((
            SelectorRegexpMatch::Separator,
            pos + rest.len() - after_trailing.len(),
        ));
    }
    None
}

/// `(?:\[([-.\w*\\$]+)(?:=(["']?)([^\]"']*)\5)?\])`, with the regexp's backtracking: the quote
/// group is tried with a quote first, then empty, and when the `=value` part does not close the
/// whole optional group is retried without it. Returns the match and its length.
fn match_attribute(rest: &str) -> Option<(SelectorRegexpMatch<'_>, usize)> {
    let body = rest.strip_prefix('[')?;
    let name_len = body
        .find(|c: char| !(c == '-' || c == '.' || c == '*' || c == '\\' || c == '$' || is_word(c)))
        .unwrap_or(body.len());
    if name_len == 0 {
        return None;
    }
    let name = &body[..name_len];
    let after_name = &body[name_len..];
    if let Some(value_part) = after_name.strip_prefix('=') {
        let quote = value_part
            .chars()
            .next()
            .filter(|c| *c == '"' || *c == '\'');
        let candidates: &[Option<char>] = if quote.is_some() {
            &[quote, None]
        } else {
            &[None]
        };
        for &q in candidates {
            let value_str = &value_part[q.map_or(0, char::len_utf8)..];
            let value_len = value_str.find([']', '"', '\'']).unwrap_or(value_str.len());
            let mut tail = &value_str[value_len..];
            if let Some(q) = q {
                let Some(after_quote) = tail.strip_prefix(q) else {
                    continue;
                };
                tail = after_quote;
            }
            if tail.starts_with(']') {
                return Some((
                    SelectorRegexpMatch::Attribute {
                        name,
                        value: Some(&value_str[..value_len]),
                    },
                    rest.len() - tail.len() + 1,
                ));
            }
        }
    }
    if after_name.starts_with(']') {
        return Some((
            SelectorRegexpMatch::Attribute { name, value: None },
            1 + name_len + 1,
        ));
    }
    None
}

/// A css selector contains an element name, css classes and attribute/value pairs with the
/// purpose of selecting subsets out of them (`CssSelector`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CssSelector {
    pub element: Option<String>,
    pub class_names: Vec<String>,
    /// The selectors are encoded in pairs where:
    /// - even locations are attribute names
    /// - odd locations are attribute values.
    ///
    /// Example:
    /// Selector: `[key1=value1][key2]` would parse to:
    /// ```text
    /// ['key1', 'value1', 'key2', '']
    /// ```
    pub attrs: Vec<String>,
    pub not_selectors: Vec<CssSelector>,
}

impl CssSelector {
    pub fn new() -> Self {
        Self::default()
    }

    /// `CssSelector.parse`: parses a comma-separated selector list.
    ///
    /// Upstream throws on a nested `:not`, on a selector list inside `:not` and on an unescaped
    /// `$` in an attribute name; those are returned as `Err` with upstream's message.
    pub fn parse(selector: &str) -> Result<Vec<CssSelector>, String> {
        let mut results = Vec::new();
        let add_result = |res: &mut Vec<CssSelector>, mut css_sel: CssSelector| {
            if !css_sel.not_selectors.is_empty()
                && css_sel.element.as_deref().is_none_or(str::is_empty)
                && css_sel.class_names.is_empty()
                && css_sel.attrs.is_empty()
            {
                css_sel.element = Some("*".to_string());
            }
            res.push(css_sel);
        };
        let mut css_selector = CssSelector::new();
        // Upstream's `current` is either `cssSelector` or the last of its `notSelectors`; here
        // `in_not` tells which.
        let mut in_not = false;
        let mut pos = 0;
        while pos < selector.len() {
            // `_SELECTOR_REGEXP.exec`: the leftmost match at or after `pos`.
            let Some((m, next)) = match_selector_regexp_at(selector, pos) else {
                pos += selector[pos..].chars().next().map_or(1, char::len_utf8);
                continue;
            };
            pos = next;
            match m {
                SelectorRegexpMatch::Not => {
                    if in_not {
                        return Err("Nesting :not in a selector is not allowed".to_string());
                    }
                    in_not = true;
                    css_selector.not_selectors.push(CssSelector::new());
                }
                SelectorRegexpMatch::Tag { prefix, tag } => {
                    let current = current_selector(&mut css_selector, in_not);
                    match prefix {
                        // #hash
                        Some('#') => current.add_attribute("id", &tag[1..]),
                        // Class
                        Some(_) => current.add_class_name(&tag[1..]),
                        // Element
                        None => current.set_element(Some(tag.to_string())),
                    }
                }
                SelectorRegexpMatch::Attribute { name, value } => {
                    let current = current_selector(&mut css_selector, in_not);
                    let name = current.unescape_attribute(name)?;
                    current.add_attribute(&name, value.unwrap_or(""));
                }
                SelectorRegexpMatch::NotEnd => in_not = false,
                SelectorRegexpMatch::Separator => {
                    if in_not {
                        return Err("Multiple selectors in :not are not supported".to_string());
                    }
                    add_result(&mut results, std::mem::take(&mut css_selector));
                }
            }
        }
        add_result(&mut results, css_selector);
        Ok(results)
    }

    /// Unescape `\$` sequences from the CSS attribute selector (`unescapeAttribute`).
    ///
    /// This is needed because `$` can have a special meaning in CSS selectors, but we might want
    /// to match an attribute that contains `$`.
    /// [MDN web link for more
    /// info](https://developer.mozilla.org/en-US/docs/Web/CSS/Attribute_selectors).
    pub fn unescape_attribute(&self, attr: &str) -> Result<String, String> {
        let mut result = String::with_capacity(attr.len());
        let mut escaping = false;
        for c in attr.chars() {
            if c == '\\' {
                escaping = true;
                continue;
            }
            if c == '$' && !escaping {
                return Err(format!(
                    "Error in attribute selector \"{attr}\". \
                     Unescaped \"$\" is not supported. Please escape with \"\\$\"."
                ));
            }
            escaping = false;
            result.push(c);
        }
        Ok(result)
    }

    /// Escape `$` sequences from the CSS attribute selector (`escapeAttribute`).
    ///
    /// This is needed because `$` can have a special meaning in CSS selectors, with this method
    /// we are escaping `$` with `\$'.
    /// [MDN web link for more
    /// info](https://developer.mozilla.org/en-US/docs/Web/CSS/Attribute_selectors).
    pub fn escape_attribute(&self, attr: &str) -> String {
        attr.replace('\\', "\\\\").replace('$', "\\$")
    }

    /// `isElementSelector`: an element name and nothing else.
    pub fn is_element_selector(&self) -> bool {
        self.has_element_selector()
            && self.class_names.is_empty()
            && self.attrs.is_empty()
            && self.not_selectors.is_empty()
    }

    /// `hasElementSelector`: `!!this.element`.
    pub fn has_element_selector(&self) -> bool {
        self.element.as_deref().is_some_and(|e| !e.is_empty())
    }

    /// `setElement`.
    pub fn set_element(&mut self, element: Option<String>) {
        self.element = element;
    }

    /// `getAttrs`: the attribute name/value pairs, flattened, with the class names first as a
    /// `class` attribute.
    pub fn get_attrs(&self) -> Vec<String> {
        let mut result = Vec::new();
        if !self.class_names.is_empty() {
            result.push("class".to_string());
            result.push(self.class_names.join(" "));
        }
        result.extend(self.attrs.iter().cloned());
        result
    }

    /// `addAttribute`: values are lower-cased.
    pub fn add_attribute(&mut self, name: &str, value: &str) {
        self.attrs.push(name.to_string());
        self.attrs.push(value.to_lowercase());
    }

    /// `addClassName`: class names are lower-cased.
    pub fn add_class_name(&mut self, name: &str) {
        self.class_names.push(name.to_lowercase());
    }

    /// The attribute name/value pairs of [`Self::attrs`].
    pub fn attr_pairs(&self) -> impl Iterator<Item = (&str, &str)> {
        self.attrs
            .chunks(2)
            .map(|pair| (pair[0].as_str(), pair.get(1).map_or("", String::as_str)))
    }
}

/// Upstream's `current`: the `:not(...)` being parsed, or the selector itself.
fn current_selector(css_selector: &mut CssSelector, in_not: bool) -> &mut CssSelector {
    // `in_not` is only set after a `:not(` pushed a selector, so the list is never empty then.
    let len = css_selector.not_selectors.len();
    if in_not && len > 0 {
        return &mut css_selector.not_selectors[len - 1];
    }
    css_selector
}

/// `CssSelector.toString`.
impl fmt::Display for CssSelector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.element.as_deref().unwrap_or(""))?;
        for klass in &self.class_names {
            write!(f, ".{klass}")?;
        }
        for (name, value) in self.attr_pairs() {
            let name = self.escape_attribute(name);
            if value.is_empty() {
                write!(f, "[{name}]")?;
            } else {
                write!(f, "[{name}={value}]")?;
            }
        }
        for not_selector in &self.not_selectors {
            write!(f, ":not({not_selector})")?;
        }
        Ok(())
    }
}

/// The callback `SelectorMatcher::match_selector` calls with each matched selector and its
/// context (`(c: CssSelector, a: T) => void`, or `null`).
pub type MatchedCallback<'c, T> = Option<&'c mut dyn FnMut(&CssSelector, &T)>;

/// A `SelectorMatcher` map from a name to the selectables ending there.
type TerminalMap<T> = HashMap<String, Vec<Rc<SelectorContext<T>>>>;

/// Reads a list of CssSelectors and allows to calculate which ones are contained in a given
/// CssSelector (`SelectorMatcher`).
#[derive(Debug)]
pub struct SelectorMatcher<T> {
    element_map: TerminalMap<T>,
    element_partial_map: HashMap<String, SelectorMatcher<T>>,
    class_map: TerminalMap<T>,
    class_partial_map: HashMap<String, SelectorMatcher<T>>,
    attr_value_map: HashMap<String, TerminalMap<T>>,
    attr_value_partial_map: HashMap<String, HashMap<String, SelectorMatcher<T>>>,
    list_contexts: Vec<Rc<SelectorListContext>>,
}

impl<T> Default for SelectorMatcher<T> {
    fn default() -> Self {
        Self {
            element_map: HashMap::new(),
            element_partial_map: HashMap::new(),
            class_map: HashMap::new(),
            class_partial_map: HashMap::new(),
            attr_value_map: HashMap::new(),
            attr_value_partial_map: HashMap::new(),
            list_contexts: Vec::new(),
        }
    }
}

impl SelectorMatcher<()> {
    /// `SelectorMatcher.createNotMatcher` (whose context is `null`).
    pub fn create_not_matcher(not_selectors: &[CssSelector]) -> SelectorMatcher<()> {
        let mut not_matcher = SelectorMatcher::new();
        not_matcher.add_selectables(not_selectors, ());
        not_matcher
    }
}

impl<T: Clone> SelectorMatcher<T> {
    pub fn new() -> Self {
        Self::default()
    }

    /// `addSelectables`.
    pub fn add_selectables(&mut self, css_selectors: &[CssSelector], callback_ctxt: T) {
        let list_context = (css_selectors.len() > 1).then(|| {
            let list_context = Rc::new(SelectorListContext::new(css_selectors.to_vec()));
            self.list_contexts.push(list_context.clone());
            list_context
        });
        for css_selector in css_selectors {
            self.add_selectable(css_selector, callback_ctxt.clone(), list_context.clone());
        }
    }

    /// Add an object that can be found later on by calling `match_selector` (`_addSelectable`).
    ///
    /// - `css_selector`: A css selector
    /// - `callback_ctxt`: An opaque object that will be given to the callback of the
    ///   `match_selector` function
    fn add_selectable(
        &mut self,
        css_selector: &CssSelector,
        callback_ctxt: T,
        list_context: Option<Rc<SelectorListContext>>,
    ) {
        let class_names = &css_selector.class_names;
        let attrs = &css_selector.attrs;
        let selectable = Rc::new(SelectorContext::new(
            css_selector.clone(),
            callback_ctxt,
            list_context,
        ));
        let mut matcher: &mut SelectorMatcher<T> = self;

        if let Some(element) = css_selector.element.as_ref().filter(|e| !e.is_empty()) {
            let is_terminal = attrs.is_empty() && class_names.is_empty();
            if is_terminal {
                add_terminal(&mut matcher.element_map, element, selectable.clone());
            } else {
                matcher = add_partial(&mut matcher.element_partial_map, element);
            }
        }

        for (i, class_name) in class_names.iter().enumerate() {
            let is_terminal = attrs.is_empty() && i == class_names.len() - 1;
            if is_terminal {
                add_terminal(&mut matcher.class_map, class_name, selectable.clone());
            } else {
                matcher = add_partial(&mut matcher.class_partial_map, class_name);
            }
        }

        for i in (0..attrs.len()).step_by(2) {
            let is_terminal = i + 2 == attrs.len();
            let name = &attrs[i];
            let value = attrs.get(i + 1).map_or("", String::as_str);
            if is_terminal {
                let terminal_values_map = matcher.attr_value_map.entry(name.clone()).or_default();
                add_terminal(terminal_values_map, value, selectable.clone());
            } else {
                let partial_values_map = matcher
                    .attr_value_partial_map
                    .entry(name.clone())
                    .or_default();
                matcher = add_partial(partial_values_map, value);
            }
        }
    }
}

/// `_addTerminal`.
fn add_terminal<T>(map: &mut TerminalMap<T>, name: &str, selectable: Rc<SelectorContext<T>>) {
    map.entry(name.to_string()).or_default().push(selectable);
}

/// `_addPartial`.
fn add_partial<'m, T>(
    map: &'m mut HashMap<String, SelectorMatcher<T>>,
    name: &str,
) -> &'m mut SelectorMatcher<T> {
    map.entry(name.to_string()).or_default()
}

impl<T> SelectorMatcher<T> {
    /// Find the objects that have been added via `add_selectables` whose css selector is
    /// contained in the given css selector (upstream `match`).
    ///
    /// - `css_selector`: A css selector
    /// - `matched_callback`: This callback will be called with the object handed into
    ///   `add_selectables`
    ///
    /// Returns true if a match was found.
    pub fn match_selector(
        &self,
        css_selector: &CssSelector,
        mut matched_callback: MatchedCallback<'_, T>,
    ) -> bool {
        let mut result = false;
        let class_names = &css_selector.class_names;
        let attrs = &css_selector.attrs;

        for list_context in &self.list_contexts {
            list_context.already_matched.set(false);
        }

        // `typeof name !== 'string'`: a `null` element matches nothing.
        if let Some(element) = &css_selector.element {
            result = match_terminal(
                Some(&self.element_map),
                element,
                css_selector,
                &mut matched_callback,
            ) || result;
            result = match_partial(
                Some(&self.element_partial_map),
                element,
                css_selector,
                &mut matched_callback,
            ) || result;
        }

        for class_name in class_names {
            result = match_terminal(
                Some(&self.class_map),
                class_name,
                css_selector,
                &mut matched_callback,
            ) || result;
            result = match_partial(
                Some(&self.class_partial_map),
                class_name,
                css_selector,
                &mut matched_callback,
            ) || result;
        }

        for i in (0..attrs.len()).step_by(2) {
            let name = &attrs[i];
            let value = attrs.get(i + 1).map_or("", String::as_str);

            let terminal_values_map = self.attr_value_map.get(name);
            if !value.is_empty() {
                result =
                    match_terminal(terminal_values_map, "", css_selector, &mut matched_callback)
                        || result;
            }
            result = match_terminal(
                terminal_values_map,
                value,
                css_selector,
                &mut matched_callback,
            ) || result;

            let partial_values_map = self.attr_value_partial_map.get(name);
            if !value.is_empty() {
                result = match_partial(partial_values_map, "", css_selector, &mut matched_callback)
                    || result;
            }
            result = match_partial(
                partial_values_map,
                value,
                css_selector,
                &mut matched_callback,
            ) || result;
        }
        result
    }
}

/// `_matchTerminal`.
fn match_terminal<T>(
    map: Option<&TerminalMap<T>>,
    name: &str,
    css_selector: &CssSelector,
    matched_callback: &mut MatchedCallback<'_, T>,
) -> bool {
    let Some(map) = map else {
        return false;
    };
    let selectables = map.get(name).into_iter().flatten();
    let star_selectables = map.get("*").into_iter().flatten();
    let mut result = false;
    for selectable in selectables.chain(star_selectables) {
        result = selectable.finalize(css_selector, matched_callback) || result;
    }
    result
}

/// `_matchPartial`.
fn match_partial<T>(
    map: Option<&HashMap<String, SelectorMatcher<T>>>,
    name: &str,
    css_selector: &CssSelector,
    matched_callback: &mut MatchedCallback<'_, T>,
) -> bool {
    let Some(nested_selector) = map.and_then(|m| m.get(name)) else {
        return false;
    };
    // TODO(perf): get rid of recursion and measure again
    // TODO(perf): don't pass the whole selector into the recursion,
    // but only the not processed parts
    match matched_callback {
        Some(callback) => nested_selector.match_selector(css_selector, Some(&mut **callback)),
        None => nested_selector.match_selector(css_selector, None),
    }
}

/// `SelectorListContext`: shared by the selectors of one comma-separated list, so a list
/// matches at most once per `match_selector`.
#[derive(Debug)]
pub struct SelectorListContext {
    pub already_matched: Cell<bool>,
    pub selectors: Vec<CssSelector>,
}

impl SelectorListContext {
    pub fn new(selectors: Vec<CssSelector>) -> Self {
        Self {
            already_matched: Cell::new(false),
            selectors,
        }
    }
}

/// Store context to pass back selector and context when a selector is matched
/// (`SelectorContext`).
#[derive(Debug)]
pub struct SelectorContext<T> {
    pub selector: CssSelector,
    pub cb_context: T,
    pub list_context: Option<Rc<SelectorListContext>>,
}

impl<T> SelectorContext<T> {
    pub fn new(
        selector: CssSelector,
        cb_context: T,
        list_context: Option<Rc<SelectorListContext>>,
    ) -> Self {
        Self {
            selector,
            cb_context,
            list_context,
        }
    }

    /// `notSelectors`.
    pub fn not_selectors(&self) -> &[CssSelector] {
        &self.selector.not_selectors
    }

    /// `finalize`.
    pub fn finalize(
        &self,
        css_selector: &CssSelector,
        callback: &mut MatchedCallback<'_, T>,
    ) -> bool {
        let mut result = true;
        let already_matched = self
            .list_context
            .as_ref()
            .is_some_and(|list_context| list_context.already_matched.get());
        if !self.not_selectors().is_empty() && !already_matched {
            let not_matcher = SelectorMatcher::<()>::create_not_matcher(self.not_selectors());
            result = !not_matcher.match_selector(css_selector, None);
        }
        if result && !already_matched {
            if let Some(callback) = callback {
                if let Some(list_context) = &self.list_context {
                    list_context.already_matched.set(true);
                }
                callback(&self.selector, &self.cb_context);
            }
        }
        result
    }
}

/// `SelectorlessMatcher`: matches selectorless directives and components by name.
#[derive(Debug)]
pub struct SelectorlessMatcher<T> {
    registry: HashMap<String, Vec<T>>,
}

impl<T> SelectorlessMatcher<T> {
    pub fn new(registry: HashMap<String, Vec<T>>) -> Self {
        Self { registry }
    }

    /// `match`: the values registered under `name`.
    pub fn match_name(&self, name: &str) -> &[T] {
        self.registry.get(name).map_or(&[], Vec::as_slice)
    }
}
