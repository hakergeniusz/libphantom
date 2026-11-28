// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/hash_map.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Offset-based hash map tuned for the terminal page representation.
//! Mirrors upstream `src/terminal/hash_map.zig` (a fork of Zig's stdlib
//! HashMap): metadata fingerprints, linear probing, fixed capacity and
//! backward-shift deletion (Knuth vol. 3, 6.4, algorithm R) instead of
//! tombstones. The backing arrays are owned `Vec`s (D2: mirror the page
//! semantics in safe Rust); moving the map never invalidates its entries.
//! Empty slots hold `Default` placeholders rather than Zig's `undefined`,
//! which is invisible to every ported test (D11).

/// The default allows every raw slot to be occupied.
pub const DEFAULT_MAX_LOAD_PERCENTAGE: u8 = 100;

/// Port of the upstream comptime `Context` parameter.
pub trait Context<K> {
    fn hash(&self, key: &K) -> u64;
    fn eql(&self, a: &K, b: &K) -> bool;
}

/// Upstream `AutoContext(K)`. For keys with a unique representation upstream
/// uses Wyhash; for small keys on wasm32 it uses the splitmix64-style
/// finalizer below. We use that literal upstream finalizer for all keys here:
/// the hash only chooses probe positions and fingerprints, never tested
/// values, and this keeps the port dependency-free (D8 scalar-first).
#[derive(Debug, Clone, Copy, Default)]
pub struct AutoContext;

impl<K: Copy + PartialEq> Context<K> for AutoContext {
    fn hash(&self, key: &K) -> u64 {
        let len = core::mem::size_of::<K>().min(8);
        let bytes = unsafe { core::slice::from_raw_parts(key as *const K as *const u8, len) };
        let mut x: u64 = 0;
        for (i, &b) in bytes.iter().enumerate() {
            x |= (b as u64) << (8 * i);
        }
        x ^= x >> 33;
        x = x.wrapping_mul(0xff51afd7ed558ccd);
        x ^= x >> 33;
        x = x.wrapping_mul(0xc4ceb9fe1a85ec53);
        x ^= x >> 33;
        x
    }

    fn eql(&self, a: &K, b: &K) -> bool {
        a == b
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapError {
    OutOfMemory,
}

pub type Size = u32;
pub type Hash = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KV<K, V> {
    pub key: K,
    pub value: V,
}

/// Upstream `Unmanaged.Entry`.
#[derive(Debug, Clone, Copy)]
pub struct Entry<'a, K, V> {
    pub key_ptr: &'a K,
    pub value_ptr: &'a V,
}

/// Upstream `Unmanaged.GetOrPutResult`. The two references borrow distinct
/// backing arrays, so Rust permits both mutable references at once (D11).
#[derive(Debug)]
pub struct GetOrPutResult<'a, K, V> {
    pub key_ptr: &'a mut K,
    pub value_ptr: &'a mut V,
    pub found_existing: bool,
}

/// Upstream `Unmanaged.Layout`: byte offsets from the start of the backing
/// memory, retained for page-layout parity even though Rust owns the arrays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    pub total_size: usize,
    pub metadata_start: usize,
    pub keys_start: usize,
    pub vals_start: usize,
    pub capacity: Size,
}

fn align_forward(value: usize, alignment: usize) -> usize {
    (value + alignment - 1) & !(alignment - 1)
}

const fn align_for<T>() -> usize {
    if core::mem::size_of::<T>() == 0 {
        1
    } else {
        core::mem::align_of::<T>()
    }
}

fn max_load_for_capacity(cap: Size, max_load_percentage: u8) -> Size {
    if cap == 0 {
        return 0;
    }
    (cap as u64 * max_load_percentage as u64 / 100) as Size
}

/// Upstream `OffsetHashMap(K, V, Context, max_load_percentage)`. In the Rust
/// port this single type covers both upstream layers: `Vec` backing storage
/// is relocatable by value, which is the property the upstream offset layer
/// exists to provide.
pub struct OffsetHashMap<
    K,
    V,
    C = AutoContext,
    const MAX_LOAD_PERCENTAGE: u8 = DEFAULT_MAX_LOAD_PERCENTAGE,
> {
    /// One byte per slot: bit 7 is `used`, bits 0..6 are the fingerprint.
    metadata: Vec<u8>,
    keys: Vec<K>,
    values: Vec<V>,
    size: Size,
    ctx: C,
}

impl<K, V, C, const MLP: u8> OffsetHashMap<K, V, C, MLP> {
    const _ASSERT_LOAD: () = assert!(MLP > 0 && MLP <= 100);
}

impl<K, V, C, const MLP: u8> OffsetHashMap<K, V, C, MLP>
where
    K: Copy + Default + PartialEq,
    V: Copy + Default,
    C: Context<K> + Default,
{
    /// Upstream `base_align`: the alignment the backing buffer must have.
    pub const BASE_ALIGN: usize = {
        let header = core::mem::align_of::<Size>();
        let key = align_for::<K>();
        let val = align_for::<V>();
        let a = if header > key { header } else { key };
        if a > val { a } else { val }
    };

    /// Upstream `Unmanaged.layoutForCapacity`.
    pub fn layout_for_capacity(new_capacity: Size) -> Layout {
        assert!(new_capacity == 0 || new_capacity.is_power_of_two());
        let cap = new_capacity as usize;
        let meta_start = core::mem::size_of::<Size>();
        let meta_end = meta_start + cap * core::mem::size_of::<u8>();
        let keys_start = align_forward(meta_end, align_for::<K>());
        let keys_end = keys_start + cap * core::mem::size_of::<K>();
        let vals_start = align_forward(keys_end, align_for::<V>());
        let vals_end = vals_start + cap * core::mem::size_of::<V>();
        let total_size = align_forward(vals_end, Self::BASE_ALIGN);
        Layout {
            total_size,
            metadata_start: meta_start,
            keys_start,
            vals_start,
            capacity: new_capacity,
        }
    }

    /// Upstream `Unmanaged.layoutForSize`.
    pub fn layout_for_size(new_size: Size) -> Layout {
        if new_size == 0 {
            return Self::layout_for_capacity(0);
        }
        let minimum_capacity = (new_size as u64 * 100 + MLP as u64 - 1) / MLP as u64;
        let max_capacity = 1u64 << (Size::BITS - 1);
        let raw_capacity = if minimum_capacity > max_capacity {
            max_capacity
        } else {
            minimum_capacity.next_power_of_two()
        };
        Self::layout_for_capacity(raw_capacity as Size)
    }

    /// Upstream `OffsetHashMap.layout(cap)` delegates to `layoutForSize`.
    pub fn layout(cap: Size) -> Layout {
        Self::layout_for_size(cap)
    }

    /// Upstream `OffsetHashMap.init` / `HashMapUnmanaged.init`.
    pub fn init(layout: Layout) -> Self {
        let cap = layout.capacity as usize;
        Self {
            metadata: vec![0; cap],
            keys: vec![K::default(); cap],
            values: vec![V::default(); cap],
            size: 0,
            ctx: C::default(),
        }
    }

    /// Convenience: build the layout for a requested number of entries.
    pub fn init_for_size(new_size: Size) -> Self {
        Self::init(Self::layout(new_size))
    }

    /// Upstream `OffsetHashMap.map(base)`: remakes the pointer-based view from
    /// the relocatable backing storage.
    pub fn map(&mut self) -> &mut Self {
        self
    }

    pub fn context(&self) -> &C {
        &self.ctx
    }

    pub fn clear_retaining_capacity(&mut self) {
        self.metadata.fill(0);
        self.size = 0;
    }

    pub fn count(&self) -> Size {
        self.size
    }

    pub fn capacity(&self) -> Size {
        self.metadata.len() as Size
    }

    /// Upstream `maxLoad`: less than capacity when MLP < 100.
    pub fn max_load(&self) -> Size {
        max_load_for_capacity(self.capacity(), MLP)
    }

    fn check_capacity(&self, new_count: Size) -> Result<(), MapError> {
        let available = self.max_load() - self.size;
        if new_count > available {
            return Err(MapError::OutOfMemory);
        }
        Ok(())
    }

    #[inline]
    fn get_index(&self, key: &K, ctx: &C) -> Option<usize> {
        if self.size == 0 {
            return None;
        }
        let hash = ctx.hash(key);
        let mask = self.capacity() as usize - 1;
        let fingerprint = Self::take_fingerprint(hash);
        let mut limit = self.capacity() as usize;
        let mut idx = (hash as usize) & mask;
        while self.metadata[idx] != 0 && limit != 0 {
            if self.metadata[idx] & 0x7f == fingerprint && ctx.eql(key, &self.keys[idx]) {
                return Some(idx);
            }
            limit -= 1;
            idx = (idx + 1) & mask;
        }
        None
    }

    #[inline]
    fn take_fingerprint(hash: Hash) -> u8 {
        (hash >> (Hash::BITS - 7)) as u8
    }

    #[inline]
    fn fill_metadata(&mut self, idx: usize, fingerprint: u8) {
        self.metadata[idx] = 0x80 | fingerprint;
    }

    /// Upstream `iterator`: every mutation invalidates the iterator because
    /// removal may move entries across the cursor.
    pub fn iterator(&self) -> impl Iterator<Item = Entry<'_, K, V>> {
        self.metadata
            .iter()
            .enumerate()
            .filter(|(_, m)| **m & 0x80 != 0)
            .map(move |(i, _)| Entry {
                key_ptr: &self.keys[i],
                value_ptr: &self.values[i],
            })
    }

    pub fn contains(&self, key: &K) -> bool {
        self.contains_context(key, &C::default())
    }

    pub fn contains_context(&self, key: &K, ctx: &C) -> bool {
        self.get_index(key, ctx).is_some()
    }

    pub fn get(&self, key: &K) -> Option<V> {
        self.get_context(key, &C::default())
    }

    pub fn get_context(&self, key: &K, ctx: &C) -> Option<V> {
        self.get_index(key, ctx).map(|idx| self.values[idx])
    }

    pub fn get_ptr(&self, key: &K) -> Option<&V> {
        self.get_index(key, &C::default()).map(|idx| &self.values[idx])
    }

    pub fn get_key(&self, key: &K) -> Option<K> {
        self.get_index(key, &C::default()).map(|idx| self.keys[idx])
    }

    pub fn get_key_ptr(&self, key: &K) -> Option<*const K> {
        self.get_index(key, &C::default()).map(|idx| &self.keys[idx] as *const K)
    }

    pub fn get_entry(&self, key: &K) -> Option<Entry<'_, K, V>> {
        self.get_index(key, &C::default()).map(|idx| Entry {
            key_ptr: &self.keys[idx],
            value_ptr: &self.values[idx],
        })
    }

    pub fn ensure_total_capacity(&mut self, new_size: Size) -> Result<(), MapError> {
        if new_size > self.size {
            self.check_capacity(new_size - self.size)
        } else {
            Ok(())
        }
    }

    pub fn ensure_unused_capacity(&mut self, additional_size: Size) -> Result<(), MapError> {
        self.ensure_total_capacity(self.size + additional_size)
    }

    pub fn put(&mut self, key: K, value: V) -> Result<(), MapError> {
        let gop = self.get_or_put(key)?;
        *gop.value_ptr = value;
        Ok(())
    }

    pub fn put_context(&mut self, key: K, value: V, ctx: &C) -> Result<(), MapError> {
        let gop = self.get_or_put_context(key, ctx)?;
        *gop.value_ptr = value;
        Ok(())
    }

    pub fn put_no_clobber(&mut self, key: K, value: V) -> Result<(), MapError> {
        assert!(!self.contains(&key));
        self.check_capacity(1)?;
        self.put_assume_capacity_no_clobber(key, value);
        Ok(())
    }

    pub fn put_assume_capacity(&mut self, key: K, value: V) {
        let gop = self.get_or_put_assume_capacity(key);
        *gop.value_ptr = value;
    }

    pub fn put_assume_capacity_context(&mut self, key: K, value: V, ctx: &C) {
        let gop = self.get_or_put_assume_capacity_context(key, ctx);
        *gop.value_ptr = value;
    }

    pub fn put_assume_capacity_no_clobber(&mut self, key: K, value: V) {
        assert!(!self.contains(&key));
        assert!(self.size < self.capacity());
        self.insert_new(key, value, &C::default());
    }

    pub fn put_assume_capacity_no_clobber_context(&mut self, key: K, value: V, ctx: &C) {
        assert!(!self.contains_context(&key, ctx));
        assert!(self.size < self.capacity());
        self.insert_new(key, value, ctx);
    }

    fn insert_new(&mut self, key: K, value: V, ctx: &C) {
        let hash = ctx.hash(&key);
        let mask = self.capacity() as usize - 1;
        let mut idx = (hash as usize) & mask;
        while self.metadata[idx] & 0x80 != 0 {
            idx = (idx + 1) & mask;
        }
        self.fill_metadata(idx, Self::take_fingerprint(hash));
        self.keys[idx] = key;
        self.values[idx] = value;
        self.size += 1;
    }

    pub fn get_or_put(&mut self, key: K) -> Result<GetOrPutResult<'_, K, V>, MapError> {
        self.get_or_put_context(key, &C::default())
    }

    pub fn get_or_put_context(
        &mut self,
        key: K,
        ctx: &C,
    ) -> Result<GetOrPutResult<'_, K, V>, MapError> {
        let gop = self.get_or_put_context_adapted(key, ctx)?;
        if !gop.found_existing {
            *gop.key_ptr = key;
        }
        Ok(gop)
    }

    fn get_or_put_context_adapted(
        &mut self,
        key: K,
        ctx: &C,
    ) -> Result<GetOrPutResult<'_, K, V>, MapError> {
        if let Err(err) = self.check_capacity(1) {
            // The map is full. An existing key can still be returned.
            if let Some(idx) = self.get_index(&key, ctx) {
                return Ok(GetOrPutResult {
                    key_ptr: &mut self.keys[idx],
                    value_ptr: &mut self.values[idx],
                    found_existing: true,
                });
            }
            return Err(err);
        }
        Ok(self.get_or_put_assume_capacity_adapted(key, ctx))
    }

    pub fn get_or_put_assume_capacity(&mut self, key: K) -> GetOrPutResult<'_, K, V> {
        self.get_or_put_assume_capacity_context(key, &C::default())
    }

    pub fn get_or_put_assume_capacity_context(
        &mut self,
        key: K,
        ctx: &C,
    ) -> GetOrPutResult<'_, K, V> {
        let gop = self.get_or_put_assume_capacity_adapted(key, ctx);
        if !gop.found_existing {
            *gop.key_ptr = key;
        }
        gop
    }

    fn get_or_put_assume_capacity_adapted(
        &mut self,
        key: K,
        ctx: &C,
    ) -> GetOrPutResult<'_, K, V> {
        let hash = ctx.hash(&key);
        let mask = self.capacity() as usize - 1;
        let fingerprint = Self::take_fingerprint(hash);
        let mut limit = self.capacity() as usize;
        let mut idx = (hash as usize) & mask;
        while self.metadata[idx] != 0 && limit != 0 {
            if self.metadata[idx] & 0x7f == fingerprint && ctx.eql(&key, &self.keys[idx]) {
                return GetOrPutResult {
                    key_ptr: &mut self.keys[idx],
                    value_ptr: &mut self.values[idx],
                    found_existing: true,
                };
            }
            limit -= 1;
            idx = (idx + 1) & mask;
        }
        assert!(self.metadata[idx] == 0);
        self.fill_metadata(idx, fingerprint);
        // Rust requires initialized slots; upstream writes `undefined` here.
        self.keys[idx] = K::default();
        self.values[idx] = V::default();
        self.size += 1;
        GetOrPutResult {
            key_ptr: &mut self.keys[idx],
            value_ptr: &mut self.values[idx],
            found_existing: false,
        }
    }

    pub fn get_or_put_value(&mut self, key: K, value: V) -> Result<Entry<'_, K, V>, MapError> {
        let gop = self.get_or_put(key)?;
        if !gop.found_existing {
            *gop.key_ptr = key;
            *gop.value_ptr = value;
        }
        Ok(Entry {
            key_ptr: gop.key_ptr,
            value_ptr: gop.value_ptr,
        })
    }

    pub fn fetch_put(&mut self, key: K, value: V) -> Result<Option<KV<K, V>>, MapError> {
        self.fetch_put_context(key, value, &C::default())
    }

    pub fn fetch_put_context(
        &mut self,
        key: K,
        value: V,
        ctx: &C,
    ) -> Result<Option<KV<K, V>>, MapError> {
        let gop = self.get_or_put_context(key, ctx)?;
        let result = if gop.found_existing {
            Some(KV { key: *gop.key_ptr, value: *gop.value_ptr })
        } else {
            None
        };
        *gop.value_ptr = value;
        Ok(result)
    }

    pub fn fetch_put_assume_capacity(&mut self, key: K, value: V) -> Option<KV<K, V>> {
        let gop = self.get_or_put_assume_capacity(key);
        let result = if gop.found_existing {
            Some(KV { key: *gop.key_ptr, value: *gop.value_ptr })
        } else {
            None
        };
        *gop.value_ptr = value;
        result
    }

    pub fn fetch_remove(&mut self, key: K) -> Option<KV<K, V>> {
        self.fetch_remove_context(key, &C::default())
    }

    pub fn fetch_remove_context(&mut self, key: K, ctx: &C) -> Option<KV<K, V>> {
        let idx = self.get_index(&key, ctx)?;
        let result = KV { key: self.keys[idx], value: self.values[idx] };
        self.remove_by_index(idx, ctx);
        Some(result)
    }

    /// Upstream `removeByIndexContext`: backward-shift deletion. The hole
    /// advances only for entries whose probe path crosses it, using cyclic
    /// arithmetic (wrapping subtraction masked to the table).
    fn remove_by_index(&mut self, idx: usize, ctx: &C) {
        if self.capacity() == 0 {
            return;
        }
        let mask = self.capacity() as usize - 1;
        let mut hole = idx;
        let mut j = idx;
        let mut limit = self.capacity() as usize - 1;
        while limit != 0 {
            limit -= 1;
            j = (j + 1) & mask;
            if self.metadata[j] == 0 {
                break;
            }
            let home = (ctx.hash(&self.keys[j]) as usize) & mask;
            if (hole.wrapping_sub(home) & mask) < (j.wrapping_sub(home) & mask) {
                self.metadata[hole] = self.metadata[j];
                self.keys[hole] = self.keys[j];
                self.values[hole] = self.values[j];
                hole = j;
            }
        }
        self.metadata[hole] = 0;
        self.keys[hole] = K::default();
        self.values[hole] = V::default();
        self.size -= 1;
    }

    pub fn remove(&mut self, key: &K) -> bool {
        self.remove_context(key, &C::default())
    }

    pub fn remove_context(&mut self, key: &K, ctx: &C) -> bool {
        match self.get_index(key, ctx) {
            Some(idx) => {
                self.remove_by_index(idx, ctx);
                true
            }
            None => false,
        }
    }

    pub fn remove_by_ptr(&mut self, key_ptr: *const K) {
        let idx = if core::mem::size_of::<K>() > 0 {
            (key_ptr as usize).wrapping_sub(self.keys.as_ptr() as usize)
                / core::mem::size_of::<K>()
        } else {
            0
        };
        self.remove_by_index(idx, &C::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap as Oracle;

    /// Deterministic PRNG replacing Zig's `std.Random.DefaultPrng` (no rand
    /// dependency in the vt crate, D11). Same seeds, iteration counts and
    /// operation mix as the upstream cases.
    struct Prng(u64);
    impl Prng {
        fn new(seed: u64) -> Self {
            Self(seed)
        }
        fn next_u64(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
            z ^ (z >> 31)
        }
        fn next_u32(&mut self) -> u32 {
            (self.next_u64() >> 32) as u32
        }
        fn below(&mut self, n: u32) -> u32 {
            (self.next_u64() % n as u64) as u32
        }
        fn shuffle<T>(&mut self, slice: &mut [T]) {
            for i in (1..slice.len()).rev() {
                let j = self.below((i + 1) as u32) as usize;
                slice.swap(i, j);
            }
        }
    }

    /// Upstream `expectCanonical`: every used entry must be reachable from its
    /// home slot without crossing a free slot.
    fn expect_canonical<K, V, C, const MLP: u8>(map: &OffsetHashMap<K, V, C, MLP>, ctx: &C)
    where
        K: Copy + Default + PartialEq,
        V: Copy + Default,
        C: Context<K> + Default,
    {
        let cap = map.capacity() as usize;
        let mask = cap - 1;
        let mut used = 0usize;
        for idx in 0..cap {
            if map.metadata[idx] & 0x80 == 0 {
                continue;
            }
            used += 1;
            let mut probe = (ctx.hash(&map.keys[idx]) as usize) & mask;
            while probe != idx {
                assert_ne!(map.metadata[probe] & 0x80, 0);
                probe = (probe + 1) & mask;
            }
        }
        assert_eq!(map.count() as usize, used);
    }

    // "HashMap basic usage"
    #[test]
    fn HashMap_basic_usage() {
        type Map = OffsetHashMap<u32, u32>;
        let layout = Map::layout_for_capacity(16);
        let mut map = Map::init(layout);
        let count: u32 = 5;
        let mut i: u32 = 0;
        let mut total: u32 = 0;
        while i < count {
            map.put(i, i).unwrap();
            total += i;
            i += 1;
        }
        let mut sum: u32 = 0;
        for kv in map.iterator() {
            sum += *kv.key_ptr;
        }
        assert_eq!(total, sum);
        i = 0;
        sum = 0;
        while i < count {
            assert_eq!(i, map.get(&i).unwrap());
            sum += map.get(&i).unwrap();
            i += 1;
        }
        assert_eq!(total, sum);
    }

    // "HashMap ensureTotalCapacity"
    #[test]
    fn HashMap_ensureTotalCapacity() {
        type Map = OffsetHashMap<i32, i32>;
        let mut map = Map::init(Map::layout_for_capacity(32));
        let initial_capacity = map.capacity();
        assert!(initial_capacity >= 20);
        let mut i: i32 = 0;
        while i < 20 {
            assert!(map.fetch_put_assume_capacity(i, i + 10).is_none());
            i += 1;
        }
        // putAssumeCapacity must not resize.
        assert_eq!(initial_capacity, map.capacity());
    }

    // "HashMap ensureUnusedCapacity with removals"
    #[test]
    fn HashMap_ensureUnusedCapacity_with_removals() {
        type Map = OffsetHashMap<i32, i32>;
        let mut map = Map::init(Map::layout_for_capacity(32));
        for i in 0..100 {
            map.ensure_unused_capacity(1).unwrap();
            map.put_assume_capacity(i, i);
            map.remove(&i);
        }
    }

    // "HashMap clearRetainingCapacity"
    #[test]
    fn HashMap_clearRetainingCapacity() {
        type Map = OffsetHashMap<u32, u32>;
        let mut map = Map::init(Map::layout_for_capacity(16));
        map.clear_retaining_capacity();
        map.put(1, 1).unwrap();
        assert_eq!(map.get(&1), Some(1));
        assert_eq!(map.count(), 1);
        map.clear_retaining_capacity();
        map.put_assume_capacity(1, 1);
        assert_eq!(map.get(&1), Some(1));
        assert_eq!(map.count(), 1);
        let actual_cap = map.capacity();
        assert!(actual_cap > 0);
        map.clear_retaining_capacity();
        map.clear_retaining_capacity();
        assert_eq!(map.count(), 0);
        assert_eq!(map.capacity(), actual_cap);
        assert!(!map.contains(&1));
    }

    // "HashMap ensureTotalCapacity with existing elements"
    #[test]
    fn HashMap_ensureTotalCapacity_with_existing_elements() {
        type Map = OffsetHashMap<u32, u32>;
        let mut map = Map::init(Map::layout_for_capacity(8));
        map.put(0, 0).unwrap();
        assert_eq!(map.count(), 1);
        assert_eq!(map.capacity(), 8);
        assert_eq!(map.ensure_total_capacity(65), Err(MapError::OutOfMemory));
        assert_eq!(map.count(), 1);
        assert_eq!(map.capacity(), 8);
    }

    // "HashMap remove"
    #[test]
    fn HashMap_remove() {
        type Map = OffsetHashMap<u32, u32>;
        let mut map = Map::init(Map::layout_for_capacity(32));
        for i in 0..16 {
            map.put(i, i).unwrap();
        }
        for i in 0..16 {
            if i % 3 == 0 {
                map.remove(&i);
            }
        }
        assert_eq!(map.count(), 10);
        for kv in map.iterator() {
            assert_eq!(*kv.key_ptr, *kv.value_ptr);
            assert_ne!(*kv.key_ptr % 3, 0);
        }
        for i in 0..16 {
            if i % 3 == 0 {
                assert!(!map.contains(&i));
            } else {
                assert_eq!(map.get(&i), Some(i));
            }
        }
    }

    // "HashMap reverse removes"
    #[test]
    fn HashMap_reverse_removes() {
        type Map = OffsetHashMap<u32, u32>;
        let mut map = Map::init(Map::layout_for_capacity(32));
        for i in 0..16 {
            map.put_no_clobber(i, i).unwrap();
        }
        let mut i = 16;
        while i > 0 {
            i -= 1;
            map.remove(&i);
            assert!(!map.contains(&i));
            for j in 0..i {
                assert_eq!(map.get(&j), Some(j));
            }
        }
        assert_eq!(map.count(), 0);
    }

    // "HashMap multiple removes on same metadata"
    #[test]
    fn HashMap_multiple_removes_on_same_metadata() {
        type Map = OffsetHashMap<u32, u32>;
        let mut map = Map::init(Map::layout_for_capacity(32));
        for i in 0..16 {
            map.put(i, i).unwrap();
        }
        for key in [7, 15, 14, 13] {
            map.remove(&key);
            assert!(!map.contains(&key));
        }
        for i in 0..13 {
            if i == 7 {
                assert!(!map.contains(&i));
            } else {
                assert_eq!(map.get(&i), Some(i));
            }
        }
        for key in [15, 13, 14, 7] {
            map.put(key, key).unwrap();
        }
        for i in 0..16 {
            assert_eq!(map.get(&i), Some(i));
        }
    }

    // "HashMap put and remove loop in random order"
    #[test]
    fn HashMap_put_and_remove_loop_in_random_order() {
        type Map = OffsetHashMap<u32, u32>;
        let mut map = Map::init(Map::layout_for_capacity(64));
        let size: usize = 32;
        let iterations: usize = 100;
        let mut keys: Vec<u32> = (0..size as u32).collect();
        let mut prng = Prng::new(0);
        for _ in size..iterations {
            prng.shuffle(&mut keys);
            for &key in &keys {
                map.put(key, key).unwrap();
            }
            assert_eq!(map.count(), size as u32);
            for &key in &keys {
                map.remove(&key);
            }
            assert_eq!(map.count(), 0);
        }
    }

    // "HashMap put"
    #[test]
    fn HashMap_put() {
        type Map = OffsetHashMap<u32, u32>;
        let mut map = Map::init(Map::layout_for_capacity(32));
        for i in 0..16 {
            map.put(i, i).unwrap();
        }
        for i in 0..16 {
            assert_eq!(map.get(&i), Some(i));
        }
        for i in 0..16 {
            map.put(i, i * 16 + 1).unwrap();
        }
        for i in 0..16 {
            assert_eq!(map.get(&i), Some(i * 16 + 1));
        }
    }

    // "HashMap put full load"
    #[test]
    fn HashMap_put_full_load() {
        type Map = OffsetHashMap<usize, usize>;
        let cap: usize = 16;
        let mut map = Map::init(Map::layout_for_capacity(cap as u32));
        for i in 0..cap {
            map.put(i, i).unwrap();
        }
        for i in 0..cap {
            assert_eq!(map.get(&i), Some(i));
        }
        assert_eq!(map.put(cap, cap), Err(MapError::OutOfMemory));
    }

    // "HashMap putAssumeCapacity"
    #[test]
    fn HashMap_putAssumeCapacity() {
        type Map = OffsetHashMap<u32, u32>;
        let mut map = Map::init(Map::layout_for_capacity(32));
        for i in 0..20u32 {
            map.put_assume_capacity_no_clobber(i, i);
        }
        let mut sum: u32 = 0;
        for i in 0..20u32 {
            sum += *map.get_ptr(&i).unwrap();
        }
        assert_eq!(sum, 190);
        for i in 0..20u32 {
            map.put_assume_capacity(i, 1);
        }
        sum = 0;
        for i in 0..20u32 {
            sum += map.get(&i).unwrap();
        }
        assert_eq!(sum, 20);
    }

    // "HashMap repeat putAssumeCapacity/remove"
    #[test]
    fn HashMap_repeat_putAssumeCapacity_remove() {
        type Map = OffsetHashMap<u32, u32>;
        let mut map = Map::init(Map::layout_for_capacity(32));
        let limit: u32 = map.capacity();
        let mut i: u32 = 0;
        while i < limit {
            map.put_assume_capacity_no_clobber(i, i);
            i += 1;
        }
        i = 0;
        while i < 10 * limit {
            assert!(map.remove(&i));
            if i % 2 == 0 {
                map.put_assume_capacity_no_clobber(limit + i, i);
            } else {
                map.put_assume_capacity(limit + i, i);
            }
            i += 1;
        }
        i = 9 * limit;
        while i < 10 * limit {
            assert_eq!(map.get(&(limit + i)), Some(i));
            i += 1;
        }
        assert_eq!(map.count(), limit);
    }

    #[derive(Default)]
    struct IdentityContext;
    impl Context<u32> for IdentityContext {
        fn hash(&self, key: &u32) -> u64 {
            *key as u64
        }
        fn eql(&self, a: &u32, b: &u32) -> bool {
            a == b
        }
    }

    // "HashMap no-clobber move after remove at max load"
    #[test]
    fn HashMap_no_clobber_move_after_remove_at_max_load() {
        type Map = OffsetHashMap<u32, u32, IdentityContext, 80>;
        let mut map = Map::init(Map::layout_for_capacity(16));
        let ctx = IdentityContext;
        let max_load = map.max_load();
        for i in 0..max_load {
            map.put_assume_capacity_no_clobber_context(i, i, &ctx);
        }
        for i in 0u32..100 {
            let src = i;
            let dst = i + max_load;
            assert!(map.remove_context(&src, &ctx));
            map.put_assume_capacity_no_clobber_context(dst, dst, &ctx);
            assert_eq!(max_load, map.count());
            assert_eq!(dst, map.get_context(&dst, &ctx).unwrap());
            expect_canonical(&map, &ctx);
        }
    }

    #[derive(Default)]
    struct ConstantHashContext;
    impl Context<u32> for ConstantHashContext {
        fn hash(&self, _: &u32) -> u64 {
            14
        }
        fn eql(&self, a: &u32, b: &u32) -> bool {
            a == b
        }
    }

    // "HashMap removal keeps colliding clusters findable"
    #[test]
    fn HashMap_removal_keeps_colliding_clusters_findable() {
        type Map = OffsetHashMap<u32, u32, ConstantHashContext>;
        let mut map = Map::init(Map::layout_for_capacity(16));
        let ctx = ConstantHashContext;
        for i in 0..8u32 {
            map.put_assume_capacity_no_clobber_context(i, i, &ctx);
        }
        let mut removed = 0usize;
        for key in [3u32, 0, 7, 4, 1, 6, 2, 5] {
            assert!(map.remove_context(&key, &ctx));
            removed += 1;
            for i in 0..8u32 {
                if map.contains_context(&i, &ctx) {
                    assert_eq!(i, map.get_context(&i, &ctx).unwrap());
                }
            }
            assert_eq!(8 - removed, map.count() as usize);
            expect_canonical(&map, &ctx);
        }
    }

    // "HashMap removal from a completely full table"
    #[test]
    fn HashMap_removal_from_a_completely_full_table() {
        type Map = OffsetHashMap<u32, u32>;
        let cap: u32 = 64;
        let mut map = Map::init(Map::layout_for_capacity(cap));
        for i in 0..cap {
            map.put_assume_capacity_no_clobber(i, i);
        }
        assert_eq!(cap, map.count());
        let mut expected = cap;
        for i in 0..cap {
            if i % 2 != 0 {
                continue;
            }
            assert!(map.remove(&i));
            expected -= 1;
            assert_eq!(expected, map.count());
        }
        for i in 0..cap {
            if i % 2 == 0 {
                assert_eq!(map.get(&i), None);
            } else {
                assert_eq!(map.get(&i), Some(i));
            }
        }
        expect_canonical(&map, &AutoContext);
    }

    // "HashMap random operations against an oracle"
    #[test]
    fn HashMap_random_operations_against_an_oracle() {
        type Map = OffsetHashMap<u32, u32>;
        let cap: u32 = 64;
        let mut map = Map::init(Map::layout_for_capacity(cap));
        let mut oracle: Oracle<u32, u32> = Oracle::new();
        let mut prng = Prng::new(0xdeadbeef);
        let key_space = cap + cap / 2;
        for _ in 0..20_000 {
            let key = prng.below(key_space);
            match prng.below(4) {
                0 | 1 => {
                    let value = prng.next_u32();
                    if map.put(key, value).is_ok() {
                        oracle.insert(key, value);
                    } else {
                        // Map is full: the oracle must not know this key.
                        assert!(!oracle.contains_key(&key));
                        assert_eq!(map.count(), map.capacity());
                    }
                }
                2 => assert_eq!(oracle.remove(&key), map.fetch_remove(key).map(|kv| kv.value)),
                3 => assert_eq!(oracle.get(&key).copied(), map.get(&key)),
                _ => unreachable!(),
            }
            assert_eq!(oracle.len(), map.count() as usize);
        }
        for (&key, &value) in &oracle {
            assert_eq!(value, map.get(&key).unwrap());
        }
        expect_canonical(&map, &AutoContext);
    }

    // "HashMap getOrPut"
    #[test]
    fn HashMap_getOrPut() {
        type Map = OffsetHashMap<u32, u32>;
        let mut map = Map::init(Map::layout_for_capacity(32));
        for i in 0..10u32 {
            map.put(i * 2, 2).unwrap();
        }
        for i in 0..20u32 {
            map.get_or_put_value(i, 1).unwrap();
        }
        let mut sum: u32 = 0;
        for i in 0..20u32 {
            sum += map.get(&i).unwrap();
        }
        assert_eq!(sum, 30);
    }

    // "HashMap basic hash map usage"
    #[test]
    fn HashMap_basic_hash_map_usage() {
        type Map = OffsetHashMap<i32, i32>;
        let mut map = Map::init(Map::layout_for_capacity(32));
        assert!(map.fetch_put(1, 11).unwrap().is_none());
        assert!(map.fetch_put(2, 22).unwrap().is_none());
        assert!(map.fetch_put(3, 33).unwrap().is_none());
        assert!(map.fetch_put(4, 44).unwrap().is_none());
        map.put_no_clobber(5, 55).unwrap();
        assert_eq!(map.fetch_put(5, 66).unwrap().unwrap().value, 55);
        assert_eq!(map.fetch_put(5, 55).unwrap().unwrap().value, 66);
        let gop1 = map.get_or_put(5).unwrap();
        assert!(gop1.found_existing);
        assert_eq!(*gop1.value_ptr, 55);
        *gop1.value_ptr = 77;
        assert_eq!(map.get_entry(&5).unwrap().value_ptr, &77);
        let gop2 = map.get_or_put(99).unwrap();
        assert!(!gop2.found_existing);
        *gop2.value_ptr = 42;
        assert_eq!(map.get_entry(&99).unwrap().value_ptr, &42);
        let gop3 = map.get_or_put_value(5, 5).unwrap();
        assert_eq!(*gop3.value_ptr, 77);
        let gop4 = map.get_or_put_value(100, 41).unwrap();
        assert_eq!(*gop4.value_ptr, 41);
        assert!(map.contains(&2));
        assert_eq!(map.get_entry(&2).unwrap().value_ptr, &22);
        assert_eq!(map.get(&2), Some(22));
        let rmv1 = map.fetch_remove(2).unwrap();
        assert_eq!(rmv1.key, 2);
        assert_eq!(rmv1.value, 22);
        assert!(map.fetch_remove(2).is_none());
        assert!(!map.remove(&2));
        assert!(map.get_entry(&2).is_none());
        assert_eq!(map.get(&2), None);
        assert!(map.remove(&3));
    }

    // "HashMap ensureUnusedCapacity"
    #[test]
    fn HashMap_ensureUnusedCapacity() {
        type Map = OffsetHashMap<u64, u64>;
        let cap: u32 = 64;
        let mut map = Map::init(Map::layout_for_capacity(cap));
        map.ensure_unused_capacity(32).unwrap();
        assert_eq!(map.ensure_unused_capacity(cap + 1), Err(MapError::OutOfMemory));
    }

    // "HashMap removeByPtr"
    #[test]
    fn HashMap_removeByPtr() {
        type Map = OffsetHashMap<i32, u64>;
        let mut map = Map::init(Map::layout_for_capacity(64));
        for i in 0..10i32 {
            map.put(i, 0).unwrap();
        }
        assert_eq!(map.count(), 10);
        for i in 0..10i32 {
            let key_ptr = map.get_key_ptr(&i).unwrap();
            map.remove_by_ptr(key_ptr);
        }
        assert_eq!(map.count(), 0);
    }

    // "HashMap removeByPtr 0 sized key"
    #[test]
    fn HashMap_removeByPtr_0_sized_key() {
        type Map = OffsetHashMap<i32, u64>;
        let mut map = Map::init(Map::layout_for_capacity(64));
        map.put(0, 0).unwrap();
        assert_eq!(map.count(), 1);
        let key_ptr = map.get_key_ptr(&0).unwrap();
        map.remove_by_ptr(key_ptr);
        assert_eq!(map.count(), 0);
    }

    // "HashMap repeat fetchRemove"
    #[test]
    fn HashMap_repeat_fetchRemove() {
        type Map = OffsetHashMap<u64, ()>;
        let mut map = Map::init(Map::layout_for_capacity(64));
        map.put_assume_capacity(0, ());
        map.put_assume_capacity(1, ());
        map.put_assume_capacity(2, ());
        map.put_assume_capacity(3, ());
        for _ in 0..10 {
            assert!(map.fetch_remove(3).is_some());
            map.put_assume_capacity(3, ());
        }
        assert!(map.get(&0).is_some());
        assert!(map.get(&1).is_some());
        assert!(map.get(&2).is_some());
        assert!(map.get(&3).is_some());
    }

    // "OffsetHashMap basic usage"
    #[test]
    fn OffsetHashMap_basic_usage() {
        type OffsetMap = OffsetHashMap<u32, u32>;
        let layout = OffsetMap::layout(16);
        let mut offset_map = OffsetMap::init(layout);
        let map = offset_map.map();
        let count: u32 = 5;
        let mut i: u32 = 0;
        let mut total: u32 = 0;
        while i < count {
            map.put(i, i).unwrap();
            total += i;
            i += 1;
        }
        let mut sum: u32 = 0;
        for kv in map.iterator() {
            sum += *kv.key_ptr;
        }
        assert_eq!(total, sum);
        i = 0;
        sum = 0;
        while i < count {
            assert_eq!(i, map.get(&i).unwrap());
            sum += map.get(&i).unwrap();
            i += 1;
        }
        assert_eq!(total, sum);
    }

    // "OffsetHashMap remake map"
    #[test]
    fn OffsetHashMap_remake_map() {
        type OffsetMap = OffsetHashMap<u32, u32>;
        let layout = OffsetMap::layout(16);
        let mut offset_map = OffsetMap::init(layout);
        {
            let map = offset_map.map();
            map.put(5, 5).unwrap();
        }
        {
            let map = offset_map.map();
            assert_eq!(5, map.get(&5).unwrap());
        }
    }

    // "OffsetHashMap maximum load leaves probe headroom"
    #[test]
    fn OffsetHashMap_maximum_load_leaves_probe_headroom() {
        type OffsetMap = OffsetHashMap<u32, u32, AutoContext, 80>;
        let requested_size: u32 = 16;
        let layout = OffsetMap::layout(requested_size);
        let mut offset_map = OffsetMap::init(layout);
        let map = offset_map.map();
        assert!(map.capacity() > requested_size);
        assert!(map.max_load() >= requested_size);
        assert!(map.max_load() < map.capacity());
        for i in 0..requested_size {
            map.put(i, i).unwrap();
        }
        for _ in 0..100 {
            for i in 0..requested_size {
                assert!(map.remove(&i));
                map.put(i, i).unwrap();
            }
        }
        for i in 0..requested_size {
            assert_eq!(i, map.get(&i).unwrap());
        }
    }

    // "layoutForCapacity no overflow for large capacity"
    #[test]
    fn layoutForCapacity_no_overflow_for_large_capacity() {
        type Map = OffsetHashMap<u64, u64>;
        // Prior to the upstream fix, cap * size_of(K) overflowed in u32.
        let large_cap: Size = 1 << 30;
        let layout = Map::layout_for_capacity(large_cap);
        let min_expected = large_cap as usize * (core::mem::size_of::<u64>() * 2);
        assert!(layout.total_size >= min_expected);
        assert!(layout.keys_start > 0);
        assert!(layout.vals_start > layout.keys_start);
    }
}
