//! Ordered maps whose clones share unchanged storage, so an undo snapshot costs what changed.
use crate::dungeon::{BoundaryId, NodeId};
use crate::spatial::{Cell, Edge};
use std::collections::BTreeMap;
use std::fmt;
use std::ops::{Bound, Index, RangeBounds};
use std::sync::Arc;

/// A key's bucket. A greater key never has a smaller bucket.
pub trait Bucketed: Ord {
    fn bucket(&self) -> i64;
}

impl Bucketed for NodeId {
    fn bucket(&self) -> i64 {
        (self.0 >> 7) as i64
    }
}

impl Bucketed for BoundaryId {
    fn bucket(&self) -> i64 {
        (self.0 >> 7) as i64
    }
}

/// Orders by x, then by 64-row band of z. For any cell or edge corner the band lies
/// within ±2^25, so one step of x outweighs it.
fn band(x: i64, z: i64) -> i64 {
    (x << 29) + (z >> 6)
}

impl Bucketed for Cell {
    fn bucket(&self) -> i64 {
        band(self.x.into(), self.z.into())
    }
}

impl Bucketed for Edge {
    fn bucket(&self) -> i64 {
        let [x, z] = self.endpoints()[0];
        band(x, z)
    }
}

/// A `BTreeMap` split into shared buckets: a clone copies only the bucket index, and a
/// write copies the whole bucket it touches, so one revision costs at most one copy of the
/// map. IDs group 128 consecutive values. Cells and edges order by x first, so they group
/// 64 rows of one column: a filled 128² map has 64–128 cells and up to 128 edges per bucket.
#[derive(Clone)]
pub struct Chunked<K, V> {
    // No bucket is empty, so equal maps have equal bucket keys.
    buckets: BTreeMap<i64, Arc<BTreeMap<K, V>>>,
}

impl<K, V> Default for Chunked<K, V> {
    fn default() -> Self {
        Self {
            buckets: BTreeMap::new(),
        }
    }
}

impl<K: Bucketed + Clone, V: Clone> Chunked<K, V> {
    pub fn get(&self, key: &K) -> Option<&V> {
        self.buckets.get(&key.bucket())?.get(key)
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (&K, &V)> + '_ {
        self.buckets.values().flat_map(|bucket| bucket.iter())
    }

    pub fn keys(&self) -> impl DoubleEndedIterator<Item = &K> + '_ {
        self.iter().map(|(key, _)| key)
    }

    pub fn values(&self) -> impl DoubleEndedIterator<Item = &V> + '_ {
        self.iter().map(|(_, value)| value)
    }

    /// Expects start ≤ end.
    pub fn range<R: RangeBounds<K>>(&self, range: R) -> impl Iterator<Item = (&K, &V)> + '_ {
        let (start, end) = (range.start_bound().cloned(), range.end_bound().cloned());
        let bucket = |bound: &Bound<K>| match bound {
            Bound::Included(key) | Bound::Excluded(key) => Bound::Included(key.bucket()),
            Bound::Unbounded => Bound::Unbounded,
        };
        self.buckets
            .range((bucket(&start), bucket(&end)))
            .flat_map(move |(_, bucket)| bucket.range((start.clone(), end.clone())))
    }

    pub fn len(&self) -> usize {
        self.buckets.values().map(|bucket| bucket.len()).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.buckets.is_empty()
    }

    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        Arc::make_mut(self.buckets.entry(key.bucket()).or_default()).insert(key, value)
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        let index = key.bucket();
        let shared = self.buckets.get_mut(&index)?;
        if !shared.contains_key(key) {
            return None;
        }
        let bucket = Arc::make_mut(shared);
        let value = bucket.remove(key);
        if bucket.is_empty() {
            self.buckets.remove(&index);
        }
        value
    }
}

impl<K: Bucketed + Clone, V: Clone> FromIterator<(K, V)> for Chunked<K, V> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(entries: I) -> Self {
        let mut map = Self::default();
        for (key, value) in entries {
            map.insert(key, value);
        }
        map
    }
}

impl<K: Bucketed + Clone, V: Clone> Index<&K> for Chunked<K, V> {
    type Output = V;

    fn index(&self, key: &K) -> &V {
        self.get(key).expect("key not in map")
    }
}

impl<K: PartialEq, V: PartialEq> PartialEq for Chunked<K, V> {
    fn eq(&self, other: &Self) -> bool {
        self.buckets.len() == other.buckets.len()
            && self
                .buckets
                .iter()
                .zip(&other.buckets)
                .all(|((a, x), (b, y))| a == b && (Arc::ptr_eq(x, y) || x == y))
    }
}

impl<K: Eq, V: Eq> Eq for Chunked<K, V> {}

impl<K: fmt::Debug, V: fmt::Debug> fmt::Debug for Chunked<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_map()
            .entries(self.buckets.values().flat_map(|bucket| bucket.iter()))
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spatial::Side;

    fn ids(range: impl Iterator<Item = u64>) -> Chunked<NodeId, u64> {
        range.map(|id| (NodeId(id), id)).collect()
    }

    fn shared(a: &Chunked<NodeId, u64>, b: &Chunked<NodeId, u64>) -> Vec<(i64, bool)> {
        a.buckets
            .iter()
            .zip(&b.buckets)
            .map(|((&index, x), (_, y))| (index, Arc::ptr_eq(x, y)))
            .collect()
    }

    #[test]
    fn iterates_in_key_order_across_buckets() {
        let map = ids((0..1000).rev().step_by(7));
        assert!(map.buckets.len() > 4);
        let keys: Vec<u64> = map.keys().map(|id| id.0).collect();
        let mut expected: Vec<u64> = (0..1000).rev().step_by(7).collect();
        expected.sort_unstable();
        assert_eq!(keys, expected);
        assert_eq!(map.len(), expected.len());

        let coordinates = [i32::MIN, -200, -65, -64, -1, 0, 63, 64, 200, i32::MAX];
        let (mut cells, mut chunked_cells) = (BTreeMap::new(), Chunked::default());
        let (mut edges, mut chunked_edges) = (BTreeMap::new(), Chunked::default());
        for x in coordinates {
            for z in coordinates {
                for level in [i16::MIN, -1, 0, 1, i16::MAX] {
                    let cell = Cell::new(x, z, level);
                    cells.insert(cell, ());
                    chunked_cells.insert(cell, ());
                    for side in Side::ALL {
                        edges.insert(cell.edge(side), ());
                        chunked_edges.insert(cell.edge(side), ());
                    }
                }
            }
        }
        assert!(chunked_cells.keys().eq(cells.keys()));
        assert!(chunked_edges.keys().eq(edges.keys()));
    }

    #[test]
    fn range_spans_buckets_like_a_btree_map() {
        let map = ids(0..1000);
        let all: BTreeMap<NodeId, u64> = (0..1000).map(|id| (NodeId(id), id)).collect();
        let bounds = [
            (Bound::Included(NodeId(100)), Bound::Included(NodeId(400))),
            (Bound::Excluded(NodeId(200)), Bound::Excluded(NodeId(300))),
            (Bound::Unbounded, Bound::Included(NodeId(300))),
            (Bound::Excluded(NodeId(900)), Bound::Unbounded),
        ];
        for range in bounds {
            assert!(map.range(range).eq(all.range(range)), "{range:?}");
        }
    }

    #[test]
    fn a_clone_shares_every_bucket() {
        let map = ids(0..1000);
        let snapshot = map.clone();
        assert!(shared(&map, &snapshot).iter().all(|&(_, same)| same));
    }

    #[test]
    fn a_write_copies_only_its_bucket() {
        let mut map = ids(0..1000);
        let snapshot = map.clone();
        map.insert(NodeId(300), 0);
        let copied: Vec<i64> = shared(&map, &snapshot)
            .into_iter()
            .filter_map(|(index, same)| (!same).then_some(index))
            .collect();
        assert_eq!(copied, [NodeId(300).bucket()]);
        assert_eq!(snapshot[&NodeId(300)], 300);

        map.insert(NodeId(300), 300);
        map.insert(NodeId(5000), 0);
        map.remove(&NodeId(5000));
        assert_eq!(map, snapshot);
        map.remove(&NodeId(7));
        let before = map.clone();
        assert_eq!(map.remove(&NodeId(7)), None);
        assert!(shared(&map, &before).iter().all(|&(_, same)| same));
    }
}
