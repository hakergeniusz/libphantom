// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/ref_counted_set.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Self-contained reference-counted set (upstream `src/terminal/ref_counted_set.zig`).
//!
//! The backing store is an open-addressed Robin-Hood hash table of item IDs
//! plus a flat item array. All offset arithmetic and `base` parameters are
//! replaced by owned `Vec`s (D2 safe-Rust mirror); the probing, dead-ID
//! reaping and ID reuse rules are translated literally, not redesigned.
//!
//! `MAX_ID` mirrors the upstream `IdT` width: 255 for `u8`, 65535 for `u16`.
//! When `MAX_ID + 1 == table_cap`, the default bucket value is also a real
//! bucket, which is exactly the case two upstream tests exercise.

/// Load factor 0.8125 (13/16), unchanged from upstream.
pub const LOAD_FACTOR: f64 = 0.8125;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddError {
    OutOfMemory,
    NeedsRehash,
}

/// The two hash contexts used by upstream's tests. `Int` is Zig 0.17
/// `std.hash.int(u32)` (mx3); `Identity` returns the value itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HashMode {
    Int,
    Identity,
}

#[derive(Debug, Clone, Copy)]
struct Item {
    value: Option<u32>,
    bucket: usize,
    psl: usize,
    refs: u16,
}

impl Default for Item {
    fn default() -> Item {
        Item {
            value: None,
            bucket: usize::MAX,
            psl: 0,
            refs: 0,
        }
    }
}

/// Memory layout for a requested capacity (upstream `RefCountedSet.Layout`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    /// Number of addressable IDs minus one (ID 0 is reserved).
    pub cap: usize,
    pub table_cap: usize,
    pub table_mask: usize,
    pub total_size: usize,
}

/// `Layout.init(cap)`: round the table up to a power of two and size the item
/// array at `floor(0.8125 * table_cap)`.
pub fn layout_init(cap: usize, max_id: usize) -> Layout {
    assert!(cap <= max_id + 1);
    if cap == 0 {
        return Layout { cap: 0, table_cap: 0, table_mask: 0, total_size: 0 };
    }
    let table_cap = cap.next_power_of_two();
    let items_cap = (LOAD_FACTOR * table_cap as f64) as usize;
    let table_mask = (table_cap - 1) & max_id;
    let table_end = table_cap * std::mem::size_of::<u16>();
    let item_align = std::mem::align_of::<Item>();
    let items_start = (table_end + item_align - 1) / item_align * item_align;
    let total_size = items_start + items_cap * std::mem::size_of::<Item>();
    Layout { cap: items_cap, table_cap, table_mask, total_size }
}

pub struct RefCountedSet<const MAX_ID: usize> {
    table: Vec<usize>,
    items: Vec<Item>,
    max_psl: usize,
    psl_stats: [usize; 32],
    living: usize,
    next_id: usize,
    free_cursor: usize,
    layout: Layout,
    mode: HashMode,
}

impl<const MAX_ID: usize> RefCountedSet<MAX_ID> {
    /// An unused item: upstream's `Item` default carries `bucket = maxInt(Id)`.
    fn empty_item() -> Item {
        Item { value: None, bucket: MAX_ID, psl: 0, refs: 0 }
    }

    pub fn init(layout: Layout, mode: HashMode) -> RefCountedSet<MAX_ID> {
        RefCountedSet {
            table: vec![0; layout.table_cap],
            items: (0..layout.cap).map(|_| Self::empty_item()).collect(),
            max_psl: 0,
            psl_stats: [0; 32],
            living: 0,
            next_id: 1,
            free_cursor: 1,
            layout,
            mode,
        }
    }

    pub fn next_id(&self) -> usize {
        self.next_id
    }

    pub fn count(&self) -> usize {
        self.living
    }

    pub fn ref_count(&self, id: usize) -> u16 {
        self.items[id].refs
    }

    pub fn get(&self, id: usize) -> u32 {
        self.items[id].value.expect("live item")
    }

    pub fn use_ref(&mut self, id: usize) {
        assert!(self.items[id].refs > 0);
        self.items[id].refs += 1;
    }

    pub fn release(&mut self, id: usize) {
        assert!(self.items[id].refs > 0);
        self.items[id].refs -= 1;
        if self.items[id].refs == 0 {
            self.living -= 1;
        }
    }

    fn hash(&self, value: u32) -> u64 {
        match self.mode {
            HashMode::Identity => value as u64,
            HashMode::Int => {
                // Zig 0.17 std/hash.zig:81-88, `uint32`.
                let mut x = value;
                x = (x ^ (x >> 17)).wrapping_mul(0xed5ad4bb);
                x = (x ^ (x >> 11)).wrapping_mul(0xac4c1b51);
                x = (x ^ (x >> 15)).wrapping_mul(0x31848bab);
                (x ^ (x >> 14)) as u64
            }
        }
    }

    /// ID-typed wrapping addition, used by `reclaimDeadId` (`id +%= 1`).
    fn wrap(a: usize, n: usize) -> usize {
        (a + n) & MAX_ID
    }

    /// Probe-step wrapping inside the hash table (`(p +% 1) & table_mask`).
    fn table_wrap(&self, p: usize, n: usize) -> usize {
        (p + n) & self.layout.table_mask
    }

    /// Find an item in the table and return its ID, or `None` if absent.
    pub fn lookup(&self, value: u32) -> Option<usize> {
        if self.layout.table_cap == 0 {
            return None;
        }
        let hash = self.hash(value);
        for i in 0..=self.max_psl {
            let p = (hash.wrapping_add(i as u64) as usize) & self.layout.table_mask;
            let id = self.table[p];
            if id == 0 {
                return None;
            }
            let item = &self.items[id];
            if item.psl < i {
                return None;
            }
            if item.psl == i && item.refs > 0 && item.value == Some(value) {
                return Some(id);
            }
        }
        None
    }

    /// Live entries in ascending ID order (upstream `Iterator`).
    pub fn entries(&self) -> Vec<(usize, u32)> {
        let mut result = Vec::new();
        for id in 1..self.next_id {
            let item = &self.items[id];
            if item.refs > 0 {
                result.push((id, item.value.expect("live item")));
            }
        }
        result
    }

    /// Add `value` and take one reference. Returns its existing or new ID.
    pub fn add(&mut self, value: u32) -> Result<usize, AddError> {
        // Trim dead items from the end of the ID list.
        while self.next_id > 1 && self.items[self.next_id - 1].refs == 0 {
            self.next_id -= 1;
            self.delete_item(self.next_id);
        }

        if let Some(id) = self.lookup(value) {
            self.items[id].refs += 1;
            return Ok(id);
        }

        // Never insert an item with a PSL that would overflow psl_stats.
        if self.psl_stats[self.psl_stats.len() - 1] > 0 {
            return Err(AddError::OutOfMemory);
        }

        if self.next_id >= self.layout.cap {
            // Every ID is taken. Reuse a dead one only if at least 10% are dead.
            let threshold = (self.layout.cap as f64 * 0.9) as usize;
            if self.living < threshold {
                let dead_id = self.reclaim_dead_id().ok_or(AddError::NeedsRehash)?;
                let id = self.insert(value, dead_id);
                self.items[id].refs += 1;
                self.living += 1;
                if id != dead_id {
                    self.free_cursor = dead_id;
                }
                return Ok(id);
            }
            return Err(AddError::OutOfMemory);
        }

        let id = self.insert(value, self.next_id);
        self.items[id].refs += 1;
        self.living += 1;
        if id == self.next_id {
            self.next_id += 1;
        }
        Ok(id)
    }

    /// Add `value`, using `id` when possible. `None` means the requested ID
    /// was used; `Some(existing_id)` means an equal value was already live.
    pub fn add_with_id(&mut self, value: u32, id: usize) -> Result<Option<usize>, AddError> {
        assert!(id > 0);
        if id < self.next_id {
            if self.items[id].refs == 0 {
                if let Some(existing_id) = self.lookup(value) {
                    self.items[existing_id].refs += 1;
                    return Ok(Some(existing_id));
                }
                if self.psl_stats[self.psl_stats.len() - 1] > 0 {
                    return Err(AddError::OutOfMemory);
                }
                self.delete_item(id);
                let added_id = self.insert(value, id);
                self.items[added_id].refs += 1;
                self.living += 1;
                return Ok(if added_id == id { None } else { Some(added_id) });
            } else if self.items[id].value == Some(value) {
                self.items[id].refs += 1;
                return Ok(None);
            }
        }
        self.add(value).map(Some)
    }

    fn reclaim_dead_id(&mut self) -> Option<usize> {
        let mut id = self.free_cursor;
        for _ in 1..self.next_id {
            if id == 0 || id >= self.next_id {
                id = 1;
            }
            if self.items[id].refs == 0 {
                self.delete_item(id);
                self.free_cursor = Self::wrap(id, 1);
                return Some(id);
            }
            id = Self::wrap(id, 1);
        }
        None
    }

    fn delete_item(&mut self, id: usize) {
        let item = self.items[id];
        // Do nothing if the item already left the table. With
        // `table_cap == MAX_ID + 1` the default bucket is a real bucket, so
        // the table back-pointer check is required as well as the range one.
        if item.bucket >= self.layout.table_cap || self.table[item.bucket] != id {
            assert_eq!(item.bucket, MAX_ID);
            return;
        }

        self.psl_stats[item.psl] -= 1;
        self.table[item.bucket] = 0;
        self.items[id] = Self::empty_item();

        let mut p = item.bucket;
        let mut n = self.table_wrap(p, 1);
        while self.table[n] != 0 && self.items[self.table[n]].psl > 0 {
            let moved = self.table[n];
            self.items[moved].bucket = p;
            self.psl_stats[self.items[moved].psl] -= 1;
            self.items[moved].psl -= 1;
            self.psl_stats[self.items[moved].psl] += 1;
            self.table[p] = moved;
            p = n;
            n = self.table_wrap(p, 1);
        }
        while self.max_psl > 0 && self.psl_stats[self.max_psl] == 0 {
            self.max_psl -= 1;
        }
        self.table[p] = 0;
    }

    fn insert(&mut self, value: u32, new_id: usize) -> usize {
        // Upstream keeps a local `new_item` plus a `held_item` pointer that
        // alternates between `new_item` and an item being displaced. With
        // owned arrays we write every placed held item back under its own ID
        // and keep `new_item` separate, so a reaped ID can be substituted at
        // the very end (`table[new_item.bucket] = chosen_id`).
        let mut new_item = Item {
            value: Some(value),
            bucket: MAX_ID,
            psl: 0,
            refs: 0,
        };
        let mut held = new_item;
        let mut held_id = new_id;
        let mut chosen_id = new_id;
        let hash = self.hash(value);

        for i in 0..self.layout.table_cap.saturating_sub(1) {
            let p = (hash.wrapping_add(i as u64) as usize) & self.layout.table_mask;
            let id = self.table[p];

            if id == 0 {
                self.table[p] = held_id;
                held.bucket = p;
                self.psl_stats[held.psl] += 1;
                self.max_psl = self.max_psl.max(held.psl);
                if held_id == new_id {
                    new_item = held;
                } else {
                    self.items[held_id] = held;
                }
                break;
            }

            let item = self.items[id];
            if item.refs == 0 && item.psl <= held.psl {
                // Reap a dead item whose PSL permits taking its bucket.
                self.psl_stats[item.psl] -= 1;
                self.items[id] = Self::empty_item();
                if id < new_id {
                    chosen_id = id;
                }
                self.table[p] = held_id;
                held.bucket = p;
                self.psl_stats[held.psl] += 1;
                self.max_psl = self.max_psl.max(held.psl);
                if held_id == new_id {
                    new_item = held;
                } else {
                    self.items[held_id] = held;
                }
                break;
            }

            if item.psl < held.psl || (item.psl == held.psl && item.refs < held.refs) {
                self.table[p] = held_id;
                held.bucket = p;
                self.psl_stats[held.psl] += 1;
                self.max_psl = self.max_psl.max(held.psl);
                if held_id == new_id {
                    new_item = held;
                } else {
                    self.items[held_id] = held;
                }

                held_id = id;
                held = item;
                self.psl_stats[item.psl] -= 1;
            }

            held.psl += 1;
        }

        // The new item's bucket may have handed off to a displaced item, so
        // make sure the chosen (possibly reaped) ID is stored there.
        self.table[new_item.bucket] = chosen_id;
        self.items[chosen_id] = new_item;
        chosen_id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Set16 = RefCountedSet<{ u16::MAX as usize }>;
    type Set8 = RefCountedSet<{ u8::MAX as usize }>;

    #[test]
    fn addWithId_dead_id_resolving_to_an_existing_value() {
        let layout = layout_init(8, u16::MAX as usize);
        let mut set = Set16::init(layout, HashMode::Int);

        let live = set.add(11).unwrap();
        let released = set.add(22).unwrap();
        let _last = set.add(33).unwrap();
        set.release(released);
        assert_eq!(2, set.count());

        let resolved = set.add_with_id(11, released).unwrap().unwrap();
        assert_eq!(live, resolved);
        assert_eq!(2, set.ref_count(live));
        assert_eq!(2, set.count());
        assert_eq!(set.count(), set.entries().len());

        assert_eq!(None, set.add_with_id(44, released).unwrap());
        assert_eq!(1, set.ref_count(released));
        assert_eq!(3, set.count());
    }

    #[test]
    fn iterator_visits_live_entries_in_ID_order() {
        let layout = layout_init(8, u16::MAX as usize);
        let mut set = Set16::init(layout, HashMode::Int);

        let first = set.add(11).unwrap();
        let released = set.add(22).unwrap();
        let last = set.add(33).unwrap();
        set.add(11).unwrap();
        set.release(released);

        let entries = set.entries();
        assert_eq!(2, entries.len());
        assert_eq!(first, entries[0].0);
        assert_eq!(11, entries[0].1);
        assert_eq!(last, entries[1].0);
        assert_eq!(33, entries[1].1);
    }

    #[test]
    fn add_reclaims_dead_IDs_in_place_instead_of_NeedsRehash() {
        for requested_cap in [3usize, 5, 16] {
            let layout = layout_init(requested_cap, u16::MAX as usize);
            let mut set = Set16::init(layout, HashMode::Int);

            let n = layout.cap - 1;
            let mut ids = [0usize; 64];
            for (i, id) in ids.iter_mut().enumerate().take(n) {
                *id = set.add((i + 1000) as u32).unwrap();
            }
            assert_eq!(layout.cap, set.next_id());
            assert_eq!(Err(AddError::OutOfMemory), set.add(5000));

            for i in 0..n {
                if i % 2 == 0 {
                    set.release(ids[i]);
                }
            }

            let threshold = (layout.cap as f64 * 0.9) as usize;
            let addable = threshold - n / 2;
            let mut new_ids = [0usize; 64];
            for (j, id) in new_ids.iter_mut().enumerate().take(addable) {
                *id = set.add((j + 7000) as u32).unwrap();
            }
            assert_eq!(threshold, set.count());
            for j in 0..addable {
                assert_eq!(new_ids[j], set.lookup((j + 7000) as u32).unwrap());
            }
            assert_eq!(Err(AddError::OutOfMemory), set.add(9000));

            let rounds = 200;
            for round in 0..rounds {
                for j in 0..addable {
                    set.release(new_ids[j]);
                }
                for j in 0..addable {
                    new_ids[j] = set.add((100_000 + round * 1000 + j) as u32).unwrap();
                }
            }
            assert_eq!(threshold, set.count());
            assert_eq!(layout.cap, set.next_id());

            for j in 0..addable {
                let value = (100_000 + (rounds - 1) * 1000 + j) as u32;
                assert_eq!(new_ids[j], set.lookup(value).unwrap());
                assert_eq!(1, set.ref_count(new_ids[j]));
                for k in 0..j {
                    assert_ne!(new_ids[j], new_ids[k]);
                }
            }
            for i in 0..n {
                if i % 2 == 1 {
                    assert_eq!(ids[i], set.lookup((i + 1000) as u32).unwrap());
                    assert_eq!(1, set.ref_count(ids[i]));
                }
            }
        }
    }

    #[test]
    fn add_does_not_hide_live_items_behind_a_reaped_dead_item() {
        let layout = layout_init(8, u16::MAX as usize);
        let mut set = Set16::init(layout, HashMode::Identity);

        let a = set.add(8).unwrap();
        let b = set.add(16).unwrap();
        let c = set.add(24).unwrap();
        set.release(b);

        let d = set.add(1).unwrap();
        assert_eq!(3, set.count());
        assert_eq!(a, set.lookup(8).unwrap());
        assert_eq!(c, set.lookup(24).unwrap());
        assert_eq!(d, set.lookup(1).unwrap());

        assert_eq!(c, set.add(24).unwrap());
        assert_eq!(2, set.ref_count(c));
        assert_eq!(3, set.count());
    }

    #[test]
    fn deleting_a_reaped_item_when_the_default_bucket_is_a_real_bucket() {
        let layout = layout_init(255, u8::MAX as usize);
        assert_eq!(256, layout.table_cap);
        let mut set = Set8::init(layout, HashMode::Identity);

        let last = set.add(255).unwrap();
        let a = set.add(10).unwrap();
        let b = set.add(20).unwrap();
        set.release(a);
        set.release(b);

        assert_eq!(None, set.add_with_id(20 + 256, a).unwrap());
        let c = set.add(30).unwrap();
        assert_eq!(b, c);
        assert_eq!(last, set.lookup(255).unwrap());
        assert_eq!(a, set.lookup(20 + 256).unwrap());
        assert_eq!(c, set.lookup(30).unwrap());
        assert_eq!(3, set.count());
    }

    #[test]
    fn add_reclaims_a_reaped_item_when_the_default_bucket_is_a_real_bucket() {
        let layout = layout_init(255, u8::MAX as usize);
        let mut set = Set8::init(layout, HashMode::Identity);

        let n = layout.cap - 1;
        for id in 1..=n {
            assert_eq!(id, set.add((id + 48) as u32).unwrap());
        }
        for id in 1..=22 {
            set.release(id);
        }

        assert_eq!(1, set.add(50 + 256).unwrap());
        assert_eq!(2, set.add(5).unwrap());
        assert_eq!(n, set.lookup((n + 48) as u32).unwrap());
        assert_eq!(1, set.lookup(50 + 256).unwrap());
        assert_eq!(2, set.lookup(5).unwrap());
        assert_eq!(n - 20, set.count());
    }

    #[test]
    fn add_reclaims_the_dead_ID_that_insert_passed_over() {
        let layout = layout_init(16, u16::MAX as usize);
        let mut set = Set16::init(layout, HashMode::Identity);

        let n = layout.cap - 1;
        for id in 1..=n {
            assert_eq!(id, set.add(id as u32).unwrap());
        }

        set.release(9);
        set.release(10);
        assert_eq!(9, set.add(13).unwrap());

        set.release(3);
        assert_eq!(3, set.add(3 + 16).unwrap());

        set.release(5);
        assert_eq!(10, set.add(14).unwrap());

        assert_eq!(9, set.lookup(13).unwrap());
        assert_eq!(3, set.lookup(3 + 16).unwrap());
        assert_eq!(10, set.lookup(14).unwrap());
        assert_eq!(None, set.lookup(5));
        assert_eq!(n - 1, set.count());
    }
}
