//! Identity keys for borrowed nodes.
//!
//! Upstream keys its `Map`s and `Set`s by object identity. A [`ByAddress`] compares and hashes a
//! borrowed value by its address, which gives the same semantics for nodes borrowed from a
//! template that outlives the map.

use std::hash::{Hash, Hasher};

/// A reference compared and hashed by the address of its referent.
#[derive(Debug)]
pub struct ByAddress<'a, T>(pub &'a T);

impl<T> Clone for ByAddress<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for ByAddress<'_, T> {}

impl<T> PartialEq for ByAddress<'_, T> {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}

impl<T> Eq for ByAddress<'_, T> {}

impl<T> Hash for ByAddress<'_, T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (self.0 as *const T as usize).hash(state);
    }
}
