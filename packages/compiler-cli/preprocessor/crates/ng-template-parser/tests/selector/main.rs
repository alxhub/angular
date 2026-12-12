//! Port of upstream `test/selector/selector_spec.ts`.
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/test/selector/selector_spec.ts

use ng_template_parser::directive_matching::{CssSelector, SelectorMatcher};

type Matched = Vec<(CssSelector, i32)>;

/// `matcher.match(selector, selectableCollector)`, where the collector pushes each matched
/// selector and its context onto `matched`.
fn match_into(
    matcher: &SelectorMatcher<i32>,
    selector: &CssSelector,
    matched: &mut Matched,
) -> bool {
    matcher.match_selector(
        selector,
        Some(&mut |selector: &CssSelector, context: &i32| {
            matched.push((selector.clone(), *context))
        }),
    )
}

fn parse(selector: &str) -> Vec<CssSelector> {
    CssSelector::parse(selector).expect("valid selector")
}

/// `getSelectorFor({tag, attrs, classes})`.
fn get_selector_for(tag: &str, attrs: &[(&str, &str)], classes: &str) -> CssSelector {
    let mut selector = CssSelector::new();
    selector.set_element(Some(tag.to_string()));

    for (name, value) in attrs {
        selector.add_attribute(name, value);
    }

    // `classes.trim().split(/\s+/g)`: an empty string splits into one empty class name.
    let trimmed = classes.trim();
    if trimmed.is_empty() {
        selector.add_class_name("");
    } else {
        for c_name in trimmed.split_whitespace() {
            selector.add_class_name(c_name);
        }
    }

    selector
}

fn tag(tag: &str) -> CssSelector {
    get_selector_for(tag, &[], "")
}

fn classes(classes: &str) -> CssSelector {
    get_selector_for("", &[], classes)
}

fn attrs(attrs: &[(&str, &str)]) -> CssSelector {
    get_selector_for("", attrs, "")
}

fn m(selector: &CssSelector, context: i32) -> (CssSelector, i32) {
    (selector.clone(), context)
}

mod selector_matcher {
    use super::*;

    #[test]
    fn should_select_by_element_name_case_sensitive() {
        let mut matcher = SelectorMatcher::new();
        let mut matched = Matched::new();
        let s1 = parse("someTag");
        matcher.add_selectables(&s1, 1);

        assert!(!match_into(&matcher, &tag("SOMEOTHERTAG"), &mut matched));
        assert_eq!(matched, vec![]);

        assert!(!match_into(&matcher, &tag("SOMETAG"), &mut matched));
        assert_eq!(matched, vec![]);

        assert!(match_into(&matcher, &tag("someTag"), &mut matched));
        assert_eq!(matched, vec![m(&s1[0], 1)]);
    }

    #[test]
    fn should_select_by_class_name_case_insensitive() {
        let mut matcher = SelectorMatcher::new();
        let mut matched = Matched::new();
        let s1 = parse(".someClass");
        matcher.add_selectables(&s1, 1);
        let s2 = parse(".someClass.class2");
        matcher.add_selectables(&s2, 2);

        assert!(!match_into(
            &matcher,
            &classes("SOMEOTHERCLASS"),
            &mut matched
        ));
        assert_eq!(matched, vec![]);

        assert!(match_into(&matcher, &classes("SOMECLASS"), &mut matched));
        assert_eq!(matched, vec![m(&s1[0], 1)]);

        matched.clear();
        assert!(match_into(
            &matcher,
            &classes("someClass class2"),
            &mut matched
        ));
        assert_eq!(matched, vec![m(&s1[0], 1), m(&s2[0], 2)]);
    }

    #[test]
    fn should_not_throw_for_class_name_constructor() {
        let matcher = SelectorMatcher::new();
        let mut matched = Matched::new();
        assert!(!match_into(&matcher, &classes("constructor"), &mut matched));
        assert_eq!(matched, vec![]);
    }

    #[test]
    fn should_select_by_attr_name_case_sensitive_independent_of_the_value() {
        let mut matcher = SelectorMatcher::new();
        let mut matched = Matched::new();
        let s1 = parse("[someAttr]");
        matcher.add_selectables(&s1, 1);
        let s2 = parse("[someAttr][someAttr2]");
        matcher.add_selectables(&s2, 2);

        assert!(!match_into(
            &matcher,
            &attrs(&[("SOMEOTHERATTR", "")]),
            &mut matched
        ));
        assert_eq!(matched, vec![]);

        assert!(!match_into(
            &matcher,
            &attrs(&[("SOMEATTR", "")]),
            &mut matched
        ));
        assert_eq!(matched, vec![]);

        assert!(!match_into(
            &matcher,
            &attrs(&[("SOMEATTR", "someValue")]),
            &mut matched
        ));
        assert_eq!(matched, vec![]);

        assert!(match_into(
            &matcher,
            &attrs(&[("someAttr", ""), ("someAttr2", "")]),
            &mut matched
        ));
        assert_eq!(matched, vec![m(&s1[0], 1), m(&s2[0], 2)]);

        matched.clear();
        assert!(match_into(
            &matcher,
            &attrs(&[("someAttr", "someValue"), ("someAttr2", "")]),
            &mut matched
        ));
        assert_eq!(matched, vec![m(&s1[0], 1), m(&s2[0], 2)]);

        matched.clear();
        assert!(match_into(
            &matcher,
            &attrs(&[("someAttr2", ""), ("someAttr", "someValue")]),
            &mut matched
        ));
        assert_eq!(matched, vec![m(&s1[0], 1), m(&s2[0], 2)]);

        matched.clear();
        assert!(match_into(
            &matcher,
            &attrs(&[("someAttr2", "someValue"), ("someAttr", "")]),
            &mut matched
        ));
        assert_eq!(matched, vec![m(&s1[0], 1), m(&s2[0], 2)]);
    }

    #[test]
    fn should_support_dot_in_attribute_names() {
        let mut matcher = SelectorMatcher::new();
        let mut matched = Matched::new();
        let s1 = parse("[foo.bar]");
        matcher.add_selectables(&s1, 1);

        assert!(!match_into(
            &matcher,
            &attrs(&[("barfoo", "")]),
            &mut matched
        ));
        assert_eq!(matched, vec![]);

        matched.clear();
        assert!(match_into(
            &matcher,
            &attrs(&[("foo.bar", "")]),
            &mut matched
        ));
        assert_eq!(matched, vec![m(&s1[0], 1)]);
    }

    #[test]
    fn should_support_dollar_in_attribute_names() {
        let mut matcher = SelectorMatcher::new();
        let mut matched = Matched::new();
        let s1 = parse("[someAttr\\$]");
        matcher.add_selectables(&s1, 1);

        assert!(!match_into(
            &matcher,
            &attrs(&[("someAttr", "")]),
            &mut matched
        ));
        assert_eq!(matched, vec![]);
        matched.clear();

        assert!(match_into(
            &matcher,
            &attrs(&[("someAttr$", "")]),
            &mut matched
        ));
        assert_eq!(matched, vec![m(&s1[0], 1)]);
        matched.clear();

        let s1 = parse("[some\\$attr]");
        matcher.add_selectables(&s1, 1);

        assert!(!match_into(
            &matcher,
            &attrs(&[("someattr", "")]),
            &mut matched
        ));
        assert_eq!(matched, vec![]);

        assert!(match_into(
            &matcher,
            &attrs(&[("some$attr", "")]),
            &mut matched
        ));
        assert_eq!(matched, vec![m(&s1[0], 1)]);
        matched.clear();

        let s1 = parse("[\\$someAttr]");
        matcher.add_selectables(&s1, 1);

        assert!(!match_into(
            &matcher,
            &attrs(&[("someAttr", "")]),
            &mut matched
        ));
        assert_eq!(matched, vec![]);

        assert!(match_into(
            &matcher,
            &attrs(&[("$someAttr", "")]),
            &mut matched
        ));
        assert_eq!(matched, vec![m(&s1[0], 1)]);
        matched.clear();

        let s1 = parse("[some-\\$Attr]");
        matcher.add_selectables(&s1, 1);
        let s2 = parse("[some-\\$Attr][some-\\$-attr]");
        matcher.add_selectables(&s2, 2);

        assert!(!match_into(
            &matcher,
            &attrs(&[("some\\$Attr", "")]),
            &mut matched
        ));
        assert_eq!(matched, vec![]);

        assert!(match_into(
            &matcher,
            &attrs(&[("some-$-attr", "someValue"), ("some-$Attr", "")]),
            &mut matched
        ));
        assert_eq!(matched, vec![m(&s1[0], 1), m(&s2[0], 2)]);
        matched.clear();

        assert!(!match_into(
            &matcher,
            &attrs(&[("someattr$", "")]),
            &mut matched
        ));
        assert_eq!(matched, vec![]);

        assert!(!match_into(
            &matcher,
            &attrs(&[("some-simple-attr", "")]),
            &mut matched
        ));
        assert_eq!(matched, vec![]);
    }

    #[test]
    fn should_select_by_attr_name_only_once_if_the_value_is_from_the_dom() {
        let mut matcher = SelectorMatcher::new();
        let mut matched = Matched::new();
        let s1 = parse("[some-decor]");
        matcher.add_selectables(&s1, 1);

        let mut element_selector = CssSelector::new();
        // `el('<div attr></div>').getAttribute('attr')`: the DOM reports an empty value.
        let empty = "";
        element_selector.add_attribute("some-decor", empty);
        match_into(&matcher, &element_selector, &mut matched);
        assert_eq!(matched, vec![m(&s1[0], 1)]);
    }

    #[test]
    fn should_select_by_attr_name_case_sensitive_and_value_case_insensitive() {
        let mut matcher = SelectorMatcher::new();
        let mut matched = Matched::new();
        let s1 = parse("[someAttr=someValue]");
        matcher.add_selectables(&s1, 1);

        assert!(!match_into(
            &matcher,
            &attrs(&[("SOMEATTR", "SOMEOTHERATTR")]),
            &mut matched
        ));
        assert_eq!(matched, vec![]);

        assert!(!match_into(
            &matcher,
            &attrs(&[("SOMEATTR", "SOMEVALUE")]),
            &mut matched
        ));
        assert_eq!(matched, vec![]);

        assert!(match_into(
            &matcher,
            &attrs(&[("someAttr", "SOMEVALUE")]),
            &mut matched
        ));
        assert_eq!(matched, vec![m(&s1[0], 1)]);
    }

    #[test]
    fn should_select_by_element_name_class_name_and_attribute_name_with_value() {
        let mut matcher = SelectorMatcher::new();
        let mut matched = Matched::new();
        let s1 = parse("someTag.someClass[someAttr=someValue]");
        matcher.add_selectables(&s1, 1);

        assert!(!match_into(
            &matcher,
            &get_selector_for("someOtherTag", &[("someOtherAttr", "")], "someOtherClass"),
            &mut matched
        ));
        assert_eq!(matched, vec![]);

        assert!(!match_into(
            &matcher,
            &get_selector_for("someTag", &[("someOtherAttr", "")], "someOtherClass"),
            &mut matched
        ));
        assert_eq!(matched, vec![]);

        assert!(!match_into(
            &matcher,
            &get_selector_for("someTag", &[("someOtherAttr", "")], "someClass"),
            &mut matched
        ));
        assert_eq!(matched, vec![]);

        assert!(!match_into(
            &matcher,
            &get_selector_for("someTag", &[("someAttr", "")], "someClass"),
            &mut matched
        ));
        assert_eq!(matched, vec![]);

        assert!(match_into(
            &matcher,
            &get_selector_for("someTag", &[("someAttr", "someValue")], "someClass"),
            &mut matched
        ));
        assert_eq!(matched, vec![m(&s1[0], 1)]);
    }

    #[test]
    fn should_select_by_many_attributes_and_independent_of_the_value() {
        let mut matcher = SelectorMatcher::new();
        let mut matched = Matched::new();
        let s1 = parse("input[type=text][control]");
        matcher.add_selectables(&s1, 1);

        let mut css_selector = CssSelector::new();
        css_selector.set_element(Some("input".to_string()));
        css_selector.add_attribute("type", "text");
        css_selector.add_attribute("control", "one");

        assert!(match_into(&matcher, &css_selector, &mut matched));
        assert_eq!(matched, vec![m(&s1[0], 1)]);
    }

    #[test]
    fn should_select_independent_of_the_order_in_the_css_selector() {
        let mut matcher = SelectorMatcher::new();
        let mut matched = Matched::new();
        let s1 = parse("[someAttr].someClass");
        matcher.add_selectables(&s1, 1);
        let s2 = parse(".someClass[someAttr]");
        matcher.add_selectables(&s2, 2);
        let s3 = parse(".class1.class2");
        matcher.add_selectables(&s3, 3);
        let s4 = parse(".class2.class1");
        matcher.add_selectables(&s4, 4);

        assert!(match_into(
            &matcher,
            &parse("[someAttr].someClass")[0],
            &mut matched
        ));
        assert_eq!(matched, vec![m(&s1[0], 1), m(&s2[0], 2)]);

        matched.clear();
        assert!(match_into(
            &matcher,
            &parse(".someClass[someAttr]")[0],
            &mut matched
        ));
        assert_eq!(matched, vec![m(&s1[0], 1), m(&s2[0], 2)]);

        matched.clear();
        assert!(match_into(
            &matcher,
            &parse(".class1.class2")[0],
            &mut matched
        ));
        assert_eq!(matched, vec![m(&s3[0], 3), m(&s4[0], 4)]);

        matched.clear();
        assert!(match_into(
            &matcher,
            &parse(".class2.class1")[0],
            &mut matched
        ));
        assert_eq!(matched, vec![m(&s4[0], 4), m(&s3[0], 3)]);
    }

    #[test]
    fn should_not_select_with_a_matching_not_selector() {
        let mut matcher = SelectorMatcher::new();
        let mut matched = Matched::new();
        matcher.add_selectables(&parse("p:not(.someClass)"), 1);
        matcher.add_selectables(&parse("p:not([someAttr])"), 2);
        matcher.add_selectables(&parse(":not(.someClass)"), 3);
        matcher.add_selectables(&parse(":not(p)"), 4);
        matcher.add_selectables(&parse(":not(p[someAttr])"), 5);

        assert!(!match_into(
            &matcher,
            &get_selector_for("p", &[("someAttr", "")], "someClass"),
            &mut matched
        ));
        assert_eq!(matched, vec![]);
    }

    #[test]
    fn should_select_with_a_non_matching_not_selector() {
        let mut matcher = SelectorMatcher::new();
        let mut matched = Matched::new();
        let s1 = parse("p:not(.someClass)");
        matcher.add_selectables(&s1, 1);
        let s2 = parse("p:not(.someOtherClass[someAttr])");
        matcher.add_selectables(&s2, 2);
        let s3 = parse(":not(.someClass)");
        matcher.add_selectables(&s3, 3);
        let s4 = parse(":not(.someOtherClass[someAttr])");
        matcher.add_selectables(&s4, 4);

        assert!(match_into(
            &matcher,
            &get_selector_for("p", &[("someOtherAttr", "")], "someOtherClass"),
            &mut matched
        ));
        assert_eq!(
            matched,
            vec![m(&s1[0], 1), m(&s2[0], 2), m(&s3[0], 3), m(&s4[0], 4)]
        );
    }

    #[test]
    fn should_match_star_with_not_selector() {
        let mut matcher = SelectorMatcher::new();
        matcher.add_selectables(&parse(":not([a])"), 1);
        assert!(matcher.match_selector(&tag("div"), Some(&mut |_: &CssSelector, _: &i32| {})));
    }

    #[test]
    fn should_match_with_multiple_not_selectors() {
        let mut matcher = SelectorMatcher::new();
        let mut matched = Matched::new();
        let s1 = parse("div:not([a]):not([b])");
        matcher.add_selectables(&s1, 1);
        assert!(!match_into(
            &matcher,
            &get_selector_for("div", &[("a", "")], ""),
            &mut matched
        ));
        assert!(!match_into(
            &matcher,
            &get_selector_for("div", &[("b", "")], ""),
            &mut matched
        ));
        assert!(match_into(
            &matcher,
            &get_selector_for("div", &[("c", "")], ""),
            &mut matched
        ));
    }

    #[test]
    fn should_select_with_one_match_in_a_list() {
        let mut matcher = SelectorMatcher::new();
        let mut matched = Matched::new();
        let s1 = parse("input[type=text], textbox");
        matcher.add_selectables(&s1, 1);

        assert!(match_into(&matcher, &tag("textbox"), &mut matched));
        assert_eq!(matched, vec![m(&s1[1], 1)]);

        matched.clear();
        assert!(match_into(
            &matcher,
            &get_selector_for("input", &[("type", "text")], ""),
            &mut matched
        ));
        assert_eq!(matched, vec![m(&s1[0], 1)]);
    }

    #[test]
    fn should_not_select_twice_with_two_matches_in_a_list() {
        let mut matcher = SelectorMatcher::new();
        let mut matched = Matched::new();
        let s1 = parse("input, .someClass");
        matcher.add_selectables(&s1, 1);

        assert!(match_into(
            &matcher,
            &get_selector_for("input", &[], "someclass"),
            &mut matched
        ));
        // Upstream's `matched.length` is 2: the flattened `[selector, context]` of one match.
        assert_eq!(matched.len(), 1);
        assert_eq!(matched, vec![m(&s1[0], 1)]);
    }
}

mod css_selector_parse {
    use super::*;

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(|v| v.to_string()).collect()
    }

    #[test]
    fn should_detect_element_names() {
        let css_selector = &parse("sometag")[0];
        assert_eq!(css_selector.element.as_deref(), Some("sometag"));
        assert_eq!(css_selector.to_string(), "sometag");
    }

    #[test]
    fn should_detect_attr_names_with_escaped_dollar() {
        let css_selector = &parse("[attrname\\$]")[0];
        assert_eq!(css_selector.attrs, strings(&["attrname$", ""]));
        assert_eq!(css_selector.to_string(), "[attrname\\$]");

        let css_selector = &parse("[\\$attrname]")[0];
        assert_eq!(css_selector.attrs, strings(&["$attrname", ""]));
        assert_eq!(css_selector.to_string(), "[\\$attrname]");

        let css_selector = &parse("[foo\\$bar]")[0];
        assert_eq!(css_selector.attrs, strings(&["foo$bar", ""]));
        assert_eq!(css_selector.to_string(), "[foo\\$bar]");
    }

    #[test]
    fn should_error_on_attr_names_with_unescaped_dollar() {
        assert_eq!(
            CssSelector::parse("[attrname$]"),
            Err("Error in attribute selector \"attrname$\". Unescaped \"$\" is not supported. Please escape with \"\\$\".".to_string())
        );
        assert_eq!(
            CssSelector::parse("[$attrname]"),
            Err("Error in attribute selector \"$attrname\". Unescaped \"$\" is not supported. Please escape with \"\\$\".".to_string())
        );
        assert_eq!(
            CssSelector::parse("[foo$bar]"),
            Err("Error in attribute selector \"foo$bar\". Unescaped \"$\" is not supported. Please escape with \"\\$\".".to_string())
        );
        assert_eq!(
            CssSelector::parse("[foo\\$bar$]"),
            Err("Error in attribute selector \"foo\\$bar$\". Unescaped \"$\" is not supported. Please escape with \"\\$\".".to_string())
        );
    }

    #[test]
    fn should_detect_class_names() {
        let css_selector = &parse(".someClass")[0];
        assert_eq!(css_selector.class_names, strings(&["someclass"]));

        assert_eq!(css_selector.to_string(), ".someclass");
    }

    #[test]
    fn should_detect_attr_names() {
        let css_selector = &parse("[attrname]")[0];
        assert_eq!(css_selector.attrs, strings(&["attrname", ""]));

        assert_eq!(css_selector.to_string(), "[attrname]");
    }

    #[test]
    fn should_detect_attr_values() {
        let css_selector = &parse("[attrname=attrvalue]")[0];
        assert_eq!(css_selector.attrs, strings(&["attrname", "attrvalue"]));
        assert_eq!(css_selector.to_string(), "[attrname=attrvalue]");
    }

    #[test]
    fn should_detect_attr_values_with_double_quotes() {
        let css_selector = &parse("[attrname=\"attrvalue\"]")[0];
        assert_eq!(css_selector.attrs, strings(&["attrname", "attrvalue"]));
        assert_eq!(css_selector.to_string(), "[attrname=attrvalue]");
    }

    #[test]
    fn should_detect_hash_some_value_syntax_and_treat_as_attribute() {
        let css_selector = &parse("#some-value")[0];
        assert_eq!(css_selector.attrs, strings(&["id", "some-value"]));
        assert_eq!(css_selector.to_string(), "[id=some-value]");
    }

    #[test]
    fn should_detect_attr_values_with_single_quotes() {
        let css_selector = &parse("[attrname='attrvalue']")[0];
        assert_eq!(css_selector.attrs, strings(&["attrname", "attrvalue"]));
        assert_eq!(css_selector.to_string(), "[attrname=attrvalue]");
    }

    #[test]
    fn should_detect_multiple_parts() {
        let css_selector = &parse("sometag[attrname=attrvalue].someclass")[0];
        assert_eq!(css_selector.element.as_deref(), Some("sometag"));
        assert_eq!(css_selector.attrs, strings(&["attrname", "attrvalue"]));
        assert_eq!(css_selector.class_names, strings(&["someclass"]));

        assert_eq!(
            css_selector.to_string(),
            "sometag.someclass[attrname=attrvalue]"
        );
    }

    #[test]
    fn should_detect_multiple_attributes() {
        let css_selector = &parse("input[type=text][control]")[0];
        assert_eq!(css_selector.element.as_deref(), Some("input"));
        assert_eq!(
            css_selector.attrs,
            strings(&["type", "text", "control", ""])
        );

        assert_eq!(css_selector.to_string(), "input[type=text][control]");
    }

    #[test]
    fn should_detect_not() {
        let css_selector = &parse("sometag:not([attrname=attrvalue].someclass)")[0];
        assert_eq!(css_selector.element.as_deref(), Some("sometag"));
        assert_eq!(css_selector.attrs.len(), 0);
        assert_eq!(css_selector.class_names.len(), 0);

        let not_selector = &css_selector.not_selectors[0];
        assert_eq!(not_selector.element, None);
        assert_eq!(not_selector.attrs, strings(&["attrname", "attrvalue"]));
        assert_eq!(not_selector.class_names, strings(&["someclass"]));

        assert_eq!(
            css_selector.to_string(),
            "sometag:not(.someclass[attrname=attrvalue])"
        );
    }

    #[test]
    fn should_detect_not_without_truthy() {
        let css_selector = &parse(":not([attrname=attrvalue].someclass)")[0];
        assert_eq!(css_selector.element.as_deref(), Some("*"));

        let not_selector = &css_selector.not_selectors[0];
        assert_eq!(not_selector.attrs, strings(&["attrname", "attrvalue"]));
        assert_eq!(not_selector.class_names, strings(&["someclass"]));

        assert_eq!(
            css_selector.to_string(),
            "*:not(.someclass[attrname=attrvalue])"
        );
    }

    #[test]
    fn should_throw_when_nested_not() {
        assert_eq!(
            CssSelector::parse("sometag:not(:not([attrname=attrvalue].someclass))"),
            Err("Nesting :not in a selector is not allowed".to_string())
        );
    }

    #[test]
    fn should_throw_when_multiple_selectors_in_not() {
        assert_eq!(
            CssSelector::parse("sometag:not(a,b)"),
            Err("Multiple selectors in :not are not supported".to_string())
        );
    }

    #[test]
    fn should_detect_lists_of_selectors() {
        let css_selectors = parse(".someclass,[attrname=attrvalue], sometag");
        assert_eq!(css_selectors.len(), 3);

        assert_eq!(css_selectors[0].class_names, strings(&["someclass"]));
        assert_eq!(css_selectors[1].attrs, strings(&["attrname", "attrvalue"]));
        assert_eq!(css_selectors[2].element.as_deref(), Some("sometag"));
    }

    #[test]
    fn should_detect_lists_of_selectors_with_not() {
        let css_selectors = parse("input[type=text], :not(textarea), textbox:not(.special)");
        assert_eq!(css_selectors.len(), 3);

        assert_eq!(css_selectors[0].element.as_deref(), Some("input"));
        assert_eq!(css_selectors[0].attrs, strings(&["type", "text"]));

        assert_eq!(css_selectors[1].element.as_deref(), Some("*"));
        assert_eq!(
            css_selectors[1].not_selectors[0].element.as_deref(),
            Some("textarea")
        );

        assert_eq!(css_selectors[2].element.as_deref(), Some("textbox"));
        assert_eq!(
            css_selectors[2].not_selectors[0].class_names,
            strings(&["special"])
        );
    }
}
