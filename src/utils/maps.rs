#![allow(clippy::disallowed_types)]
use std::collections::HashSet;
use std::{any::TypeId, collections::HashMap};

use twox_hash::RandomXxHashBuilder64;
use fnv::FnvBuildHasher;
use std::hash::Hash;

pub struct TypeMap<T> {
    map: BigMap<TypeId, T>,
}

impl<T> TypeMap<T> {
    pub fn new() -> Self {
        Self {
            map: BigMap::default(),
        }
    }
    pub fn insert(&mut self, type_id: TypeId, value: T) -> Option<T> {
        self.map.insert(type_id, value)
    }
}

impl<T> Default for TypeMap<T> {
    fn default() -> Self {
        Self::new()
    }
}

pub type BigMap<K, V> = HashMap<K, V, RandomXxHashBuilder64>;
pub type BigSet<K> = HashSet<K, RandomXxHashBuilder64>;

pub type TinyMap<K, V> = HashMap<K, V, FnvBuildHasher>;
pub type TinySet<K> = HashSet<K, FnvBuildHasher>;

pub trait FastMapPrelude {
    type IteratorType;
    fn new() -> Self;
    fn with_capacity(capacity: usize) -> Self;
    fn from_iterator(iter: impl ExactSizeIterator<Item = Self::IteratorType>) -> Self;
}

impl<K: Eq + Hash, V> FastMapPrelude for BigMap<K, V> {
    fn new() -> Self {
        HashMap::with_hasher(RandomXxHashBuilder64::default())
    }

    fn with_capacity(capacity: usize) -> Self {
        HashMap::with_capacity_and_hasher(capacity, RandomXxHashBuilder64::default())
    }

    type IteratorType = (K, V);

    fn from_iterator(iter: impl ExactSizeIterator<Item = Self::IteratorType>) -> Self {
        let mut map = Self::with_capacity(iter.len());
        iter.for_each(|x| {map.insert(x.0, x.1);});
        map
    }
}

impl<K: Eq + Hash> FastMapPrelude for BigSet<K> {
    fn new() -> Self {
        HashSet::with_hasher(RandomXxHashBuilder64::default())
    }

    fn with_capacity(capacity: usize) -> Self {
        HashSet::with_capacity_and_hasher(capacity, RandomXxHashBuilder64::default())
    }

    type IteratorType = K;

    fn from_iterator(iter: impl ExactSizeIterator<Item = Self::IteratorType>) -> Self {
        let mut map = Self::with_capacity(iter.len());
        iter.for_each(|x| {map.insert(x);});
        map
    }
}


impl<K: Eq + Hash, V> FastMapPrelude for TinyMap<K, V> {
    fn new() -> Self {
        HashMap::with_hasher(FnvBuildHasher::default())
    }

    fn with_capacity(capacity: usize) -> Self {
        HashMap::with_capacity_and_hasher(capacity, FnvBuildHasher::default())
    }

    type IteratorType = (K, V);

    fn from_iterator(iter: impl ExactSizeIterator<Item = Self::IteratorType>) -> Self {
        let mut map = Self::with_capacity(iter.len());
        iter.for_each(|x| {map.insert(x.0, x.1);});
        map
    }
    
}

impl<K: Eq + Hash> FastMapPrelude for TinySet<K> {
    fn new() -> Self {
        HashSet::with_hasher(FnvBuildHasher::default())
    }

    fn with_capacity(capacity: usize) -> Self {
        HashSet::with_capacity_and_hasher(capacity, FnvBuildHasher::default())
    }

    type IteratorType = K;

    fn from_iterator(iter: impl ExactSizeIterator<Item = Self::IteratorType>) -> Self {
        let mut map = Self::with_capacity(iter.len());
        iter.for_each(|x| {map.insert(x);});
        map
    }

}
