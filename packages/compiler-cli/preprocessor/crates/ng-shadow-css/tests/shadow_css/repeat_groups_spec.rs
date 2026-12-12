//! Translated from `packages/compiler/test/shadow_css/repeat_groups_spec.ts`.

use ng_shadow_css::repeat_groups;

fn groups_of(groups: &[&[&str]]) -> Vec<Vec<String>> {
    groups
        .iter()
        .map(|g| g.iter().map(|s| s.to_string()).collect())
        .collect()
}

// describe('ShadowCss, repeatGroups()') > it('should do nothing if `multiples` is 0')
#[test]
fn should_do_nothing_if_multiples_is_0() {
    let mut groups = groups_of(&[&["a1", "b1", "c1"], &["a2", "b2", "c2"]]);
    repeat_groups(&mut groups, 0);
    assert_eq!(
        groups,
        groups_of(&[&["a1", "b1", "c1"], &["a2", "b2", "c2"]])
    );
}

// describe('ShadowCss, repeatGroups()') > it('should do nothing if `multiples` is 1')
#[test]
fn should_do_nothing_if_multiples_is_1() {
    let mut groups = groups_of(&[&["a1", "b1", "c1"], &["a2", "b2", "c2"]]);
    repeat_groups(&mut groups, 1);
    assert_eq!(
        groups,
        groups_of(&[&["a1", "b1", "c1"], &["a2", "b2", "c2"]])
    );
}

// describe('ShadowCss, repeatGroups()') > it('should add clones of the original groups if `multiples` is greater than 1')
#[test]
fn should_add_clones_of_the_original_groups_if_multiples_is_greater_than_1() {
    let group1: Vec<String> = groups_of(&[&["a1", "b1", "c1"]]).remove(0);
    let group2: Vec<String> = groups_of(&[&["a2", "b2", "c2"]]).remove(0);
    let mut groups = vec![group1.clone(), group2.clone()];
    repeat_groups(&mut groups, 3);
    assert_eq!(
        groups,
        vec![
            group1.clone(),
            group2.clone(),
            group1.clone(),
            group2.clone(),
            group1.clone(),
            group2.clone(),
        ]
    );
    // Upstream also checks object identity: `groups[0]`/`groups[1]` are the
    // original arrays (`toBe`) and `groups[2..6]` are clones (`not.toBe`).
    // Rust ownership makes identity checks moot (clones are distinct values by
    // construction), so these are translated as equality checks.
    assert_eq!(groups[0], group1);
    assert_eq!(groups[1], group2);
    assert_eq!(groups[2], group1);
    assert_eq!(groups[3], group2);
    assert_eq!(groups[4], group1);
    assert_eq!(groups[5], group2);
}
