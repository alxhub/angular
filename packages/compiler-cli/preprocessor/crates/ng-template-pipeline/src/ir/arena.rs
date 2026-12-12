//! Index-based doubly linked list arena for IR operations.

/// Unique identifier for an operation inside an `OpArena`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OpId(pub u32);

impl std::fmt::Display for OpId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "OpId({})", self.0)
    }
}

/// A node within the `OpArena` doubly linked list.
#[derive(Debug, Clone, PartialEq)]
pub struct OpNode<T> {
    pub id: OpId,
    pub op: Option<T>,
    pub prev: Option<OpId>,
    pub next: Option<OpId>,
}

/// An index-based doubly linked list arena holding IR operations.
/// All mutations maintain the doubly linked list order without requiring raw pointers or unsafe code.
#[derive(Debug, Clone, PartialEq)]
pub struct OpArena<T> {
    nodes: Vec<OpNode<T>>,
    head: Option<OpId>,
    tail: Option<OpId>,
    count: usize,
}

impl<T> Default for OpArena<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> OpArena<T> {
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            head: None,
            tail: None,
            count: 0,
        }
    }

    /// Number of active operations in the arena.
    pub fn len(&self) -> usize {
        self.count
    }

    /// Whether the arena contains zero active operations.
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// The first operation in the linked list order, if any.
    pub fn head(&self) -> Option<OpId> {
        self.head
    }

    /// The last operation in the linked list order, if any.
    pub fn tail(&self) -> Option<OpId> {
        self.tail
    }

    /// Retrieve an operation by its `OpId`.
    pub fn get(&self, id: OpId) -> Option<&T> {
        let node = self.nodes.get(id.0 as usize)?;
        node.op.as_ref()
    }

    /// Retrieve a mutable reference to an operation by its `OpId`.
    pub fn get_mut(&mut self, id: OpId) -> Option<&mut T> {
        let node = self.nodes.get_mut(id.0 as usize)?;
        node.op.as_mut()
    }

    /// Query the next `OpId` in the linked list order.
    pub fn next_id(&self, id: OpId) -> Option<OpId> {
        let node = self.nodes.get(id.0 as usize)?;
        node.next
    }

    /// Query the previous `OpId` in the linked list order.
    pub fn prev_id(&self, id: OpId) -> Option<OpId> {
        let node = self.nodes.get(id.0 as usize)?;
        node.prev
    }

    /// Appends an operation to the end of the list.
    pub fn push_back(&mut self, op: T) -> OpId {
        let new_id = OpId(self.nodes.len() as u32);
        let old_tail = self.tail;

        let node = OpNode {
            id: new_id,
            op: Some(op),
            prev: old_tail,
            next: None,
        };
        self.nodes.push(node);

        if let Some(tail_id) = old_tail {
            self.nodes[tail_id.0 as usize].next = Some(new_id);
        } else {
            self.head = Some(new_id);
        }

        self.tail = Some(new_id);
        self.count += 1;
        new_id
    }

    /// Prepends an operation to the start of the list.
    pub fn push_front(&mut self, op: T) -> OpId {
        let new_id = OpId(self.nodes.len() as u32);
        let old_head = self.head;

        let node = OpNode {
            id: new_id,
            op: Some(op),
            prev: None,
            next: old_head,
        };
        self.nodes.push(node);

        if let Some(head_id) = old_head {
            self.nodes[head_id.0 as usize].prev = Some(new_id);
        } else {
            self.tail = Some(new_id);
        }

        self.head = Some(new_id);
        self.count += 1;
        new_id
    }

    /// Inserts the given operations, in order, at the start of the list (upstream
    /// `OpList.prepend`).
    pub fn prepend(&mut self, ops: Vec<T>) {
        for op in ops.into_iter().rev() {
            self.push_front(op);
        }
    }

    /// Collects all active `OpId`s in reverse linked list order (upstream `OpList.reversed`).
    pub fn ids_reversed(&self) -> Vec<OpId> {
        let mut ids = self.ids();
        ids.reverse();
        ids
    }

    /// Inserts a new operation immediately after `target`.
    pub fn insert_after(&mut self, target: OpId, op: T) -> OpId {
        let Some(target_node) = self.nodes.get(target.0 as usize) else {
            panic!("insert_after: target {:?} does not exist in arena", target);
        };
        assert!(
            target_node.op.is_some(),
            "insert_after: target {:?} has been removed",
            target
        );

        let target_next = target_node.next;
        let new_id = OpId(self.nodes.len() as u32);

        let new_node = OpNode {
            id: new_id,
            op: Some(op),
            prev: Some(target),
            next: target_next,
        };
        self.nodes.push(new_node);

        self.nodes[target.0 as usize].next = Some(new_id);

        if let Some(next_id) = target_next {
            self.nodes[next_id.0 as usize].prev = Some(new_id);
        } else {
            self.tail = Some(new_id);
        }

        self.count += 1;
        new_id
    }

    /// Inserts a new operation immediately before `target`.
    pub fn insert_before(&mut self, target: OpId, op: T) -> OpId {
        let Some(target_node) = self.nodes.get(target.0 as usize) else {
            panic!("insert_before: target {:?} does not exist in arena", target);
        };
        assert!(
            target_node.op.is_some(),
            "insert_before: target {:?} has been removed",
            target
        );

        let target_prev = target_node.prev;
        let new_id = OpId(self.nodes.len() as u32);

        let new_node = OpNode {
            id: new_id,
            op: Some(op),
            prev: target_prev,
            next: Some(target),
        };
        self.nodes.push(new_node);

        self.nodes[target.0 as usize].prev = Some(new_id);

        if let Some(prev_id) = target_prev {
            self.nodes[prev_id.0 as usize].next = Some(new_id);
        } else {
            self.head = Some(new_id);
        }

        self.count += 1;
        new_id
    }

    /// Replaces the operation at `target` with `op`.
    /// Returns the old operation if `target` was active.
    pub fn replace(&mut self, target: OpId, op: T) -> Option<T> {
        let target_node = self.nodes.get_mut(target.0 as usize)?;
        target_node.op.as_ref()?;
        target_node.op.replace(op)
    }

    /// Removes the operation at `target` from the doubly linked list.
    /// Returns the removed operation if `target` was active.
    pub fn remove(&mut self, target: OpId) -> Option<T> {
        let target_node = self.nodes.get_mut(target.0 as usize)?;
        let old_op = target_node.op.take()?;
        let prev_id = target_node.prev.take();
        let next_id = target_node.next.take();

        if let Some(prev) = prev_id {
            self.nodes[prev.0 as usize].next = next_id;
        } else {
            self.head = next_id;
        }

        if let Some(next) = next_id {
            self.nodes[next.0 as usize].prev = prev_id;
        } else {
            self.tail = prev_id;
        }

        self.count -= 1;
        Some(old_op)
    }

    /// Iterates over references to operations in linked list order.
    pub fn iter(&self) -> OpArenaIter<'_, T> {
        OpArenaIter {
            arena: self,
            curr: self.head,
        }
    }

    /// Iterates over `(OpId, &T)` in linked list order.
    pub fn iter_with_ids(&self) -> OpArenaIterWithIds<'_, T> {
        OpArenaIterWithIds {
            arena: self,
            curr: self.head,
        }
    }

    /// Collects all active `OpId`s in linked list order.
    pub fn ids(&self) -> Vec<OpId> {
        let mut ids = Vec::with_capacity(self.count);
        let mut curr = self.head;
        while let Some(id) = curr {
            ids.push(id);
            curr = self.nodes[id.0 as usize].next;
        }
        ids
    }

    /// Executes a closure on each active node in linked list order with mutable access.
    pub fn for_each_mut<F>(&mut self, mut f: F)
    where
        F: FnMut(OpId, &mut T),
    {
        let mut curr = self.head;
        while let Some(id) = curr {
            let next = self.nodes[id.0 as usize].next;
            if let Some(ref mut op) = self.nodes[id.0 as usize].op {
                f(id, op);
            }
            curr = next;
        }
    }

    /// Clears all nodes from the arena.
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.head = None;
        self.tail = None;
        self.count = 0;
    }
}

/// Iterator over shared references in `OpArena`.
#[derive(Debug, Clone)]
pub struct OpArenaIter<'a, T> {
    arena: &'a OpArena<T>,
    curr: Option<OpId>,
}

impl<'a, T> Iterator for OpArenaIter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        let id = self.curr?;
        let node = &self.arena.nodes[id.0 as usize];
        self.curr = node.next;
        node.op.as_ref()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(self.arena.count))
    }
}

/// Iterator over `(OpId, &T)` in `OpArena`.
#[derive(Debug, Clone)]
pub struct OpArenaIterWithIds<'a, T> {
    arena: &'a OpArena<T>,
    curr: Option<OpId>,
}

impl<'a, T> Iterator for OpArenaIterWithIds<'a, T> {
    type Item = (OpId, &'a T);

    fn next(&mut self) -> Option<Self::Item> {
        let id = self.curr?;
        let node = &self.arena.nodes[id.0 as usize];
        self.curr = node.next;
        node.op.as_ref().map(|op| (id, op))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(self.arena.count))
    }
}

impl<'a, T> IntoIterator for &'a OpArena<T> {
    type Item = &'a T;
    type IntoIter = OpArenaIter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// Owning iterator for `OpArena`.
#[derive(Debug)]
pub struct OpArenaIntoIter<T> {
    arena: OpArena<T>,
    curr: Option<OpId>,
}

impl<T> Iterator for OpArenaIntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        let id = self.curr?;
        let next = self.arena.nodes[id.0 as usize].next;
        self.curr = next;
        self.arena.nodes[id.0 as usize].op.take()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(self.arena.count))
    }
}

impl<T> IntoIterator for OpArena<T> {
    type Item = T;
    type IntoIter = OpArenaIntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        let head = self.head;
        OpArenaIntoIter {
            arena: self,
            curr: head,
        }
    }
}
