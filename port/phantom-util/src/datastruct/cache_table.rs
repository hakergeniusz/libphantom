// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/datastruct/cache_table.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Fixed-size-bucket LRU cache ported from upstream/src/datastruct/cache_table.zig.
//! Zig comptime duck typing -> Rust trait + const generics (D11 section 3).

use std::any::Any;

pub trait Context<K> {
    fn hash(&self, key: &K) -> u64;
    fn eql(&self, a: &K, b: &K) -> bool;
    /// Optional eviction callback (upstream's optional `evicted` decl).
    fn evicted(&self, _key: &K, _value: &dyn Any) {}
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KV<K, V> {
    pub key: K,
    pub value: V,
}

pub struct CacheTable<K, V, C, const BUCKETS: usize, const BUCKET_SIZE: u8> {
    pub buckets: Vec<Vec<KV<K, V>>>,
    pub lengths: [u8; BUCKETS],
    pub context: C,
}

impl<K, V: 'static, C: Context<K>, const BUCKETS: usize, const BUCKET_SIZE: u8>
    CacheTable<K, V, C, BUCKETS, BUCKET_SIZE>
{
    /// Build a table with `BUCKETS` empty buckets.
    pub fn init(context: C) -> Self {
        assert!(BUCKETS.is_power_of_two());
        CacheTable {
            buckets: (0..BUCKETS).map(|_| Vec::with_capacity(BUCKET_SIZE as usize)).collect(),
            lengths: [0; BUCKETS],
            context,
        }
    }

    fn index(&self, key: &K) -> usize {
        (self.context.hash(key) % BUCKETS as u64) as usize
    }

    /// Add an item. If an old value was evicted to make room, it is returned.
    pub fn put(&mut self, key: K, value: V) -> Option<KV<K, V>> {
        let idx = self.index(&key);
        let bucket = &mut self.buckets[idx];

        if (self.lengths[idx] as usize) < BUCKET_SIZE as usize {
            bucket.push(KV { key, value });
            self.lengths[idx] += 1;
            return None;
        }

        // Append the new item and rotate the oldest (index 0) out, matching
        // upstream's fastmem.rotateIn.
        let evicted = bucket.remove(0);
        bucket.push(KV { key, value });
        self.context.evicted(&evicted.key, &evicted.value);
        Some(evicted)
    }

    /// Retrieve an item by key. Access moves it to the end of its bucket
    /// (most-recently-used), matching upstream's rotate-on-get behavior.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        let idx = self.index(key);
        let len = self.lengths[idx] as usize;
        let bucket = &mut self.buckets[idx];
        let mut i = len;
        while i > 0 {
            i -= 1;
            if self.context.eql(key, &bucket[i].key) {
                // fastmem.rotateOnce(&bucket[i..len]): move the found item to
                // the end, shifting the rest left to fill the gap.
                for j in i..len - 1 {
                    bucket.swap(j, j + 1);
                }
                return Some(&bucket[len - 1].value);
            }
        }
        None
    }

    /// Remove all items, invoking `evicted` for each when present.
    pub fn clear(&mut self) {
        for bucket in &self.buckets {
            for kv in bucket {
                self.context.evicted(&kv.key, &kv.value as &dyn Any);
            }
        }
        for bucket in &mut self.buckets {
            bucket.clear();
        }
        self.lengths = [0; BUCKETS];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "CacheTable"
    #[test]
    fn CacheTable() {
        // A table with a predictable hash so all edge cases are reachable.
        struct Ctx;
        impl Context<u32> for Ctx {
            fn hash(&self, key: &u32) -> u64 {
                *key as u64
            }
            fn eql(&self, a: &u32, b: &u32) -> bool {
                a == b
            }
        }

        let mut t = CacheTable::<u32, u32, Ctx, 2, 2>::init(Ctx);

        // Fill the table
        assert!(t.put(0, 0).is_none());
        assert!(t.put(1, 0).is_none());
        assert!(t.put(2, 0).is_none());
        assert!(t.put(3, 0).is_none());

        // It should now be full, so any insert evicts the oldest item.
        // NOTE: upstream only assumes the first item is evicted for this test.
        let evicted = t.put(4, 0).unwrap();
        assert_eq!(evicted, KV { key: 0, value: 0 });

        // The first item should now be gone
        assert!(t.get(&0).is_none());
    }
}
