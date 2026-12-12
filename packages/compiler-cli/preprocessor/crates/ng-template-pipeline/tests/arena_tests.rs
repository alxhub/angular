use ng_template_pipeline::ir::arena::OpArena;

#[test]
fn test_empty_arena() {
    let arena: OpArena<i32> = OpArena::new();
    assert_eq!(arena.len(), 0);
    assert!(arena.is_empty());
    assert_eq!(arena.head(), None);
    assert_eq!(arena.tail(), None);
    assert_eq!(arena.iter().count(), 0);
    assert_eq!(arena.ids(), Vec::<_>::new());
}

#[test]
fn test_push_back_and_iteration() {
    let mut arena = OpArena::new();
    let id1 = arena.push_back("a");
    let id2 = arena.push_back("b");
    let id3 = arena.push_back("c");

    assert_eq!(arena.len(), 3);
    assert!(!arena.is_empty());
    assert_eq!(arena.head(), Some(id1));
    assert_eq!(arena.tail(), Some(id3));

    let items: Vec<&str> = arena.iter().copied().collect();
    assert_eq!(items, vec!["a", "b", "c"]);

    let with_ids: Vec<_> = arena.iter_with_ids().map(|(id, &s)| (id, s)).collect();
    assert_eq!(with_ids, vec![(id1, "a"), (id2, "b"), (id3, "c")]);
    assert_eq!(arena.ids(), vec![id1, id2, id3]);
}

#[test]
fn test_push_front() {
    let mut arena = OpArena::new();
    let id1 = arena.push_front("c");
    let _id2 = arena.push_front("b");
    let id3 = arena.push_front("a");

    assert_eq!(arena.len(), 3);
    assert_eq!(arena.head(), Some(id3));
    assert_eq!(arena.tail(), Some(id1));

    let items: Vec<&str> = arena.iter().copied().collect();
    assert_eq!(items, vec!["a", "b", "c"]);
}

#[test]
fn test_insert_after() {
    let mut arena = OpArena::new();
    let id1 = arena.push_back("a");
    let id2 = arena.push_back("c");

    // Insert "b" between "a" and "c"
    let id_b = arena.insert_after(id1, "b");
    let items: Vec<&str> = arena.iter().copied().collect();
    assert_eq!(items, vec!["a", "b", "c"]);

    // Insert "d" after tail "c"
    let id_d = arena.insert_after(id2, "d");
    let items: Vec<&str> = arena.iter().copied().collect();
    assert_eq!(items, vec!["a", "b", "c", "d"]);
    assert_eq!(arena.tail(), Some(id_d));
    assert_eq!(arena.len(), 4);
    assert_eq!(arena.ids(), vec![id1, id_b, id2, id_d]);
}

#[test]
fn test_insert_before() {
    let mut arena = OpArena::new();
    let id1 = arena.push_back("b");
    let id2 = arena.push_back("c");

    // Insert "a" before head "b"
    let id_a = arena.insert_before(id1, "a");
    let items: Vec<&str> = arena.iter().copied().collect();
    assert_eq!(items, vec!["a", "b", "c"]);
    assert_eq!(arena.head(), Some(id_a));

    // Insert "b.5" before "c"
    let id_mid = arena.insert_before(id2, "b.5");
    let items: Vec<&str> = arena.iter().copied().collect();
    assert_eq!(items, vec!["a", "b", "b.5", "c"]);
    assert_eq!(arena.len(), 4);
    assert_eq!(arena.ids(), vec![id_a, id1, id_mid, id2]);
}

#[test]
fn test_replace() {
    let mut arena = OpArena::new();
    let id1 = arena.push_back(10);
    let id2 = arena.push_back(20);
    let id3 = arena.push_back(30);

    let old = arena.replace(id2, 25);
    assert_eq!(old, Some(20));

    let items: Vec<i32> = arena.iter().copied().collect();
    assert_eq!(items, vec![10, 25, 30]);
    assert_eq!(arena.ids(), vec![id1, id2, id3]);
    assert_eq!(arena.get(id2), Some(&25));
}

#[test]
fn test_remove_head_middle_tail() {
    let mut arena = OpArena::new();
    let id1 = arena.push_back("first");
    let id2 = arena.push_back("middle");
    let id3 = arena.push_back("last");

    // Remove middle
    let removed = arena.remove(id2);
    assert_eq!(removed, Some("middle"));
    assert_eq!(arena.len(), 2);
    assert_eq!(
        arena.iter().copied().collect::<Vec<_>>(),
        vec!["first", "last"]
    );
    assert_eq!(arena.get(id2), None);

    // Double remove on id2 should return None and not corrupt anything
    assert_eq!(arena.remove(id2), None);

    // Remove head
    let removed_head = arena.remove(id1);
    assert_eq!(removed_head, Some("first"));
    assert_eq!(arena.head(), Some(id3));
    assert_eq!(arena.tail(), Some(id3));
    assert_eq!(arena.len(), 1);
    assert_eq!(arena.iter().copied().collect::<Vec<_>>(), vec!["last"]);

    // Remove last remaining element
    let removed_last = arena.remove(id3);
    assert_eq!(removed_last, Some("last"));
    assert_eq!(arena.head(), None);
    assert_eq!(arena.tail(), None);
    assert_eq!(arena.len(), 0);
    assert!(arena.is_empty());
    assert_eq!(arena.iter().count(), 0);
}

#[test]
fn test_for_each_mut() {
    let mut arena = OpArena::new();
    arena.push_back(1);
    arena.push_back(2);
    let id3 = arena.push_back(3);

    arena.for_each_mut(|_id, val| {
        *val *= 10;
    });

    assert_eq!(arena.iter().copied().collect::<Vec<_>>(), vec![10, 20, 30]);
    assert_eq!(arena.get_mut(id3), Some(&mut 30));
}

#[test]
fn test_into_iter() {
    let mut arena = OpArena::new();
    arena.push_back(String::from("hello"));
    arena.push_back(String::from("world"));

    let items: Vec<String> = arena.into_iter().collect();
    assert_eq!(items, vec!["hello", "world"]);
}
