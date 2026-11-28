// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/datastruct/cache_table.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! `pub fn CacheTable(K, V, Context, bucket_count, bucket_size) type`.
//! Zig comptime duck typing -> Rust trait + const generics (D11 section 3).

pub trait Context<K> {
    fn hash(&self, key: &K) -> usize;
    fn evicted(&self, _key: &K, _value: &dyn std::any::Any) {}
}

#[derive(Debug)]
pub struct KV<K, V> {
    pub key: K,
    pub value: V,
}

pub struct CacheTable<K, V, C, const BUCKETS: usize, const BUCKET_SIZE: u8> {
    pub buckets: Vec<Vec<KV<K, V>>>,
    pub lengths: [u8; BUCKETS],
    pub context: C,
}

impl<K, V, C: Context<K>, const BUCKETS: usize, const BUCKET_SIZE: u8>
    CacheTable<K, V, C, BUCKETS, BUCKET_SIZE>
{
    pub fn put(&mut self, key: K, value: V) -> Option<KV<K, V>> {
        todo!()
    }
    pub fn get(&self, key: &K) -> Option<&V> {
        todo!()
    }
    pub fn clear(&mut self) {
        todo!()
    }
}
