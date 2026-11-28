// SPDX-License-Identifier: MIT
// Upstream: src/terminal/bitmap_allocator.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! A naive bitmap allocator over a fixed backing buffer. Mirrors upstream
//! `src/terminal/bitmap_allocator.zig`. Offsets are kept against the backing
//! buffer so the buffer can be moved without updating pointers; in safe Rust
//! the backing storage is owned by the allocator and raw pointers are only
//! materialized for the duration of an allocation.

const bitmap_bit_size: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllocError {
    OutOfMemory,
}

#[derive(Debug, Clone, Copy)]
pub struct Layout {
    pub total_size: usize,
    pub bitmap_count: usize,
    pub bitmap_start: usize,
    pub chunks_start: usize,
}

fn align_forward(value: usize, alignment: usize) -> usize {
    (value + alignment - 1) & !(alignment - 1)
}

pub struct BitmapAllocator<const CHUNK: usize> {
    /// Backing storage: the bitmap words followed by the chunk bytes.
    /// `Vec<u64>` guarantees 8-byte alignment for the bitmap and for chunk
    /// types whose alignment divides CHUNK.
    backing: Vec<u64>,
    bitmap_count: usize,
    chunks_start: usize,
    /// Lowest bitmap word index that may contain a free bit.
    pub search_start: usize,
}

impl<const CHUNK: usize> BitmapAllocator<CHUNK> {
    const _ASSERT_POWER_OF_TWO: () = assert!(CHUNK.is_power_of_two());

    /// Get the layout for the given capacity in bytes.
    pub fn layout(cap: usize) -> Layout {
        let aligned_cap = align_forward(cap, CHUNK);
        let chunk_count = aligned_cap / CHUNK;
        let aligned_chunk_count = align_forward(chunk_count, bitmap_bit_size);
        let bitmap_count = aligned_chunk_count / bitmap_bit_size;
        let bitmap_start = 0;
        let bitmap_end = 8 * bitmap_count;
        let chunks_start = bitmap_end; // align_forward(bitmap_end, align_of::<u8>())
        let total_size = chunks_start + aligned_chunk_count * CHUNK;
        Layout {
            total_size,
            bitmap_count,
            bitmap_start,
            chunks_start,
        }
    }

    /// Number of bytes required to allocate n elements of type T.
    pub fn bytes_required<T>(n: usize) -> usize {
        align_forward(core::mem::size_of::<T>() * n, CHUNK)
    }

    /// Initialize the allocator over freshly zeroed backing storage.
    pub fn init(cap: usize) -> BitmapAllocator<CHUNK> {
        let l = Self::layout(cap);
        let mut backing = vec![0u64; l.total_size / 8];
        // Clear our bitmaps to note that all chunks are free.
        for word in backing[0..l.bitmap_count].iter_mut() {
            *word = 0;
        }
        BitmapAllocator {
            backing,
            bitmap_count: l.bitmap_count,
            chunks_start: l.chunks_start,
            search_start: 0,
        }
    }

    #[inline]
    fn bitmap_ptr(&mut self) -> *mut u64 {
        self.backing.as_mut_ptr()
    }

    #[inline]
    fn chunks_ptr(&mut self) -> *mut u8 {
        unsafe { (self.backing.as_mut_ptr() as *mut u8).add(self.chunks_start) }
    }

    /// Allocate `n` elements of type T. Returns a raw pointer into the
    /// backing buffer, or OutOfMemory if there isn't enough space.
    pub fn alloc<T>(&mut self, n: usize) -> Result<*mut T, AllocError> {
        assert_eq!(CHUNK % core::mem::align_of::<T>(), 0);
        assert!(n > 0);

        let byte_count = core::mem::size_of::<T>()
            .checked_mul(n)
            .ok_or(AllocError::OutOfMemory)?;
        let chunk_count = (byte_count + CHUNK - 1) / CHUNK;

        let bitmaps = self.bitmap_ptr();
        let start = self.search_start.min(self.bitmap_count);
        let slice = unsafe { core::slice::from_raw_parts_mut(bitmaps.add(start), self.bitmap_count - start) };
        let rel = find_free_chunks(slice, chunk_count).ok_or(AllocError::OutOfMemory)?;
        let idx = start * bitmap_bit_size + rel;

        // Advance past any words the allocation just filled.
        let mut new_start = start;
        while new_start < self.bitmap_count && unsafe { *bitmaps.add(new_start) } == u64::MAX {
            new_start += 1;
        }
        self.search_start = new_start;

        let chunks = self.chunks_ptr();
        Ok(unsafe { chunks.add(idx * CHUNK) as *mut T })
    }

    /// Free a slice previously returned by `alloc`.
    ///
    /// # Safety
    /// `ptr` and `n` must describe a live allocation from this allocator.
    pub unsafe fn free<T>(&mut self, ptr: *mut T, n: usize) {
        let bytes = core::mem::size_of::<T>() * n;
        let aligned_len = align_forward(bytes, CHUNK);
        let chunk_count = aligned_len / CHUNK;

        let chunks = self.chunks_ptr();
        let chunk_idx = (ptr as usize - chunks as usize) / CHUNK;
        self.search_start = self.search_start.min(chunk_idx / bitmap_bit_size);

        let bitmaps = self.bitmap_ptr();
        let mut i = chunk_idx / bitmap_bit_size;
        let mut rem = chunk_count;

        // Mark any bits in the starting bitmap that need to be marked.
        {
            let bit = chunk_idx % bitmap_bit_size;
            let bits = rem.min(bitmap_bit_size - bit);
            let mask = !(u64::MAX >> (bitmap_bit_size - bits) << bit);
            *bitmaps.add(i) &= mask;
            rem -= bits;
        }

        // Mark any full bitmaps worth of bits that need to be marked.
        i += 1;
        while rem > bitmap_bit_size {
            *bitmaps.add(i) = 0;
            rem -= bitmap_bit_size;
            i += 1;
        }

        // Mark any bits at the start of this last bitmap if it needs it.
        if rem > 0 {
            *bitmaps.add(i) &= !(u64::MAX >> (bitmap_bit_size - rem));
        }
    }

    /// Returns the total capacity in bytes.
    pub fn capacity_bytes(&self) -> usize {
        self.bitmap_count * bitmap_bit_size * CHUNK
    }

    /// Returns the number of bytes currently in use.
    pub fn used_bytes(&self) -> usize {
        let bitmaps = unsafe { core::slice::from_raw_parts(self.backing.as_ptr(), self.bitmap_count) };
        let used_chunks: usize = bitmaps.iter().map(|b| b.count_ones() as usize).sum();
        used_chunks * CHUNK
    }

    /// For testing only: whether every chunk of the allocation is marked used.
    pub fn is_allocated<T>(&mut self, ptr: *mut T, n: usize) -> bool {
        let bytes = core::mem::size_of::<T>() * n;
        let aligned_len = align_forward(bytes, CHUNK);
        let chunk_count = aligned_len / CHUNK;
        let chunks = self.chunks_ptr();
        let chunk_idx = (ptr as usize - chunks as usize) / CHUNK;
        let bitmaps = self.bitmap_ptr();
        for i in chunk_idx..chunk_idx + chunk_count {
            let bitmap = unsafe { *bitmaps.add(i / bitmap_bit_size) };
            let bit = i % bitmap_bit_size;
            if bitmap & (1u64 << bit) == 0 {
                return false;
            }
        }
        true
    }

    #[allow(dead_code)]
    fn bitmap_slice(&self) -> &[u64] {
        unsafe { core::slice::from_raw_parts(self.backing.as_ptr(), self.bitmap_count) }
    }
}

/// Find `n` sequential free chunks in the given bitmaps, marking them used.
fn find_free_chunks(bitmaps: &mut [u64], n: usize) -> Option<usize> {
    // Large chunks require special handling.
    if n > bitmap_bit_size {
        let mut i: usize = 0;
        'search: while i < bitmaps.len() {
            // Number of chunks available at the end of this bitmap.
            let prefix = bitmaps[i].leading_zeros() as usize;
            if prefix == 0 {
                i += 1;
                continue;
            }

            let start_bitmap = i;
            let start_bit = bitmap_bit_size - prefix;
            let mut rem = n - prefix;
            i += 1;
            while rem > bitmap_bit_size {
                if i >= bitmaps.len() {
                    return None;
                }
                if bitmaps[i] != 0 {
                    continue 'search;
                }
                rem -= bitmap_bit_size;
                i += 1;
            }

            if (bitmaps[i].trailing_zeros() as usize) < rem {
                continue;
            }

            let suffix = (n - prefix) % bitmap_bit_size;
            bitmaps[start_bitmap] |= u64::MAX >> start_bit << start_bit;
            let full_bitmaps = (n - prefix - suffix) / bitmap_bit_size;
            for bitmap in bitmaps[start_bitmap + 1..][..full_bitmaps].iter_mut() {
                *bitmap = u64::MAX;
            }
            if suffix > 0 {
                bitmaps[i] |= u64::MAX >> (bitmap_bit_size - suffix);
            }
            return Some(start_bitmap * bitmap_bit_size + start_bit);
        }
        return None;
    }

    assert!(n <= bitmap_bit_size);
    for (idx, bitmap) in bitmaps.iter_mut().enumerate() {
        // Work on the inverted word so free chunks are 1 bits.
        let free = !*bitmap;
        let mut shifted = free;
        for i in 1..n {
            shifted &= free >> i;
        }
        if shifted == 0 {
            continue;
        }
        let bit = shifted.trailing_zeros() as usize;
        let mask = (u64::MAX >> (bitmap_bit_size - n)) << bit;
        *bitmap |= mask;
        return Some(idx * bitmap_bit_size + bit);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "findFreeChunks single found"
    #[test]
    fn find_free_chunks_single_found() {
        let mut bitmaps = [0b01111111_11111111_11111111_11111111_11111111_11111111_11110001_11111111u64];
        let idx = find_free_chunks(&mut bitmaps, 2).unwrap();
        assert_eq!(9, idx);
        assert_eq!(
            0b01111111_11111111_11111111_11111111_11111111_11111111_11110111_11111111u64,
            bitmaps[0]
        );
    }

    // upstream test: "findFreeChunks single not found"
    #[test]
    fn find_free_chunks_single_not_found() {
        let mut bitmaps = [0b01111000_11111111_11111111_11111111_11111111_11111111_11111111_11111111u64];
        assert_eq!(None, find_free_chunks(&mut bitmaps, 4));
    }

    // upstream test: "findFreeChunks multiple found"
    #[test]
    fn find_free_chunks_multiple_found() {
        let mut bitmaps = [
            0b01111000_11111111_11111111_11111111_11111111_11111111_11111111_10001111u64,
            0b01111111_11000001_11111111_11111111_11111111_11111111_11000001_11111111u64,
        ];
        let idx = find_free_chunks(&mut bitmaps, 4).unwrap();
        assert_eq!(73, idx);
        assert_eq!(
            0b01111111_11000001_11111111_11111111_11111111_11111111_11011111_11111111u64,
            bitmaps[1]
        );
    }

    // upstream test: "findFreeChunks exactly 64 chunks"
    #[test]
    fn find_free_chunks_exactly_64_chunks() {
        let mut bitmaps = [0u64];
        let idx = find_free_chunks(&mut bitmaps, 64).unwrap();
        assert_eq!(u64::MAX, bitmaps[0]);
        assert_eq!(0, idx);
    }

    // upstream test: "findFreeChunks larger than 64 chunks"
    #[test]
    fn find_free_chunks_larger_than_64_chunks() {
        let mut bitmaps = [0u64, 0u64];
        let idx = find_free_chunks(&mut bitmaps, 65).unwrap();
        assert_eq!(u64::MAX, bitmaps[0]);
        assert_eq!(1u64, bitmaps[1]);
        assert_eq!(0, idx);
    }

    // upstream test: "findFreeChunks larger than 64 chunks not at beginning"
    #[test]
    fn find_free_chunks_larger_than_64_not_at_beginning() {
        let mut bitmaps = [
            0b00000000_11111111_11111111_11111111_11111111_11111111_11111111_11111111u64,
            0u64,
            0u64,
        ];
        let idx = find_free_chunks(&mut bitmaps, 65).unwrap();
        assert_eq!(u64::MAX, bitmaps[0]);
        assert_eq!(0b00000001_11111111_11111111_11111111_11111111_11111111_11111111_11111111u64, bitmaps[1]);
        assert_eq!(0u64, bitmaps[2]);
        assert_eq!(56, idx);
    }

    // upstream test: "findFreeChunks larger than 64 chunks exact"
    #[test]
    fn find_free_chunks_larger_than_64_exact() {
        let mut bitmaps = [0u64, 0u64];
        let idx = find_free_chunks(&mut bitmaps, 128).unwrap();
        assert_eq!(u64::MAX, bitmaps[0]);
        assert_eq!(u64::MAX, bitmaps[1]);
        assert_eq!(0, idx);
    }

    // upstream test: "BitmapAllocator layout"
    #[test]
    fn bitmap_allocator_layout() {
        let cap = 64 * 4;
        let layout = BitmapAllocator::<4>::layout(cap);
        assert_eq!(1, layout.bitmap_count);
    }

    // upstream test: "BitmapAllocator layout chunks region matches bitmap addressable bytes"
    #[test]
    fn bitmap_allocator_layout_chunks_region_matches_bitmap_addressable_bytes() {
        for chunk in [1usize, 2, 4, 16, 32] {
            macro_rules! check {
                ($c:expr) => {{
                    for cap in [1usize, $c, $c + 1, 48, 64, 512, 1024, 2048, 8192, 8193] {
                        let layout = BitmapAllocator::<$c>::layout(cap);
                        let chunks_size = layout.total_size - layout.chunks_start;
                        assert_eq!(layout.bitmap_count * 64 * $c, chunks_size);
                        assert!(chunks_size >= cap);
                    }
                }};
            }
            match chunk {
                1 => check!(1),
                2 => check!(2),
                4 => check!(4),
                16 => check!(16),
                32 => check!(32),
                _ => unreachable!(),
            }
        }
    }

    // upstream test: "BitmapAllocator layout small capacity cannot alloc out of bounds"
    #[test]
    fn bitmap_allocator_layout_small_capacity_cannot_alloc_out_of_bounds() {
        let cap = 48;
        let mut bm = BitmapAllocator::<16>::init(cap);
        let mut count: usize = 0;
        while let Ok(slice) = bm.alloc::<u8>(16) {
            let ptr = slice as usize;
            assert!(ptr >= bm.backing.as_ptr() as usize);
            assert!(ptr + 16 <= bm.backing.as_ptr() as usize + bm.backing.len() * 8);
            unsafe { core::slice::from_raw_parts_mut(slice, 16).fill(0xAA) };
            count += 1;
        }
        assert_eq!(64, count);
    }

    // upstream test: "BitmapAllocator alloc sequentially"
    #[test]
    fn bitmap_allocator_alloc_sequentially() {
        let mut bm = BitmapAllocator::<4>::init(64);
        let p1 = bm.alloc::<u8>(1).unwrap();
        unsafe { *p1 = b'A' };
        let p2 = bm.alloc::<u8>(1).unwrap();
        assert_ne!(p1 as usize, p2 as usize);
        assert_eq!(p1 as usize + 4, p2 as usize);
        unsafe { bm.free(p1, 1) };
        let p3 = bm.alloc::<u8>(1).unwrap();
        assert_eq!(p1 as usize, p3 as usize);
    }

    // upstream test: "BitmapAllocator alloc non-byte"
    #[test]
    fn bitmap_allocator_alloc_non_byte() {
        let mut bm = BitmapAllocator::<4>::init(128);
        let p1 = bm.alloc::<u32>(1).unwrap();
        unsafe { *p1 = b'A' as u32 };
        let p2 = bm.alloc::<u32>(1).unwrap();
        assert_ne!(p1 as usize, p2 as usize);
        assert_eq!(p1 as usize + 4, p2 as usize);
        unsafe { bm.free(p1, 1) };
        let p3 = bm.alloc::<u32>(1).unwrap();
        assert_eq!(p1 as usize, p3 as usize);
    }

    // upstream test: "BitmapAllocator alloc non-byte multi-chunk"
    #[test]
    fn bitmap_allocator_alloc_non_byte_multi_chunk() {
        let mut bm = BitmapAllocator::<16>::init(128);
        let p1 = bm.alloc::<u32>(6).unwrap();
        let p2 = bm.alloc::<u32>(1).unwrap();
        assert_ne!(p1 as usize, p2 as usize);
        assert_eq!(p1 as usize + 4 * 4 * 2, p2 as usize);
        unsafe { bm.free(p1, 6) };
        let p3 = bm.alloc::<u32>(1).unwrap();
        assert_eq!(p1 as usize, p3 as usize);
    }

    // upstream test: "BitmapAllocator alloc large"
    #[test]
    fn bitmap_allocator_alloc_large() {
        let mut bm = BitmapAllocator::<2>::init(256);
        let p = bm.alloc::<u8>(129).unwrap();
        unsafe { *p = b'A' };
        unsafe { bm.free(p, 129) };
    }

    // upstream test: "BitmapAllocator alloc and free one bitmap"
    #[test]
    fn bitmap_allocator_alloc_and_free_one_bitmap() {
        let cap = 64 * 3;
        let mut bm = BitmapAllocator::<1>::init(cap);
        let p = bm.alloc::<u8>(64).unwrap();
        let slice = unsafe { core::slice::from_raw_parts_mut(p, 64) };
        slice.fill(0x11);
        assert_eq!(&[0x11u8; 64], slice);
        assert!(bm.is_allocated(p, 64));
        unsafe { bm.free(p, 64) };
        assert!(!bm.is_allocated(p, 64));
        assert_eq!(&[0u64; 3], bm.bitmap_slice());
    }

    // upstream test: "BitmapAllocator search hint skips full words"
    #[test]
    fn bitmap_allocator_search_hint_skips_full_words() {
        let cap = 64 * 3;
        let mut bm = BitmapAllocator::<1>::init(cap);
        assert_eq!(0, bm.search_start);
        let mut first = core::ptr::null_mut::<u8>();
        for i in 0..64 {
            let slice = bm.alloc::<u8>(1).unwrap();
            if i == 0 {
                first = slice;
            }
        }
        assert_eq!(1, bm.search_start);
        let next = bm.alloc::<u8>(1).unwrap();
        assert_eq!(first as usize + 64, next as usize);
        unsafe { bm.free(first, 1) };
        assert_eq!(0, bm.search_start);
        let again = bm.alloc::<u8>(1).unwrap();
        assert_eq!(first as usize, again as usize);
    }

    // upstream test: "BitmapAllocator search hint does not skip partial words"
    #[test]
    fn bitmap_allocator_search_hint_does_not_skip_partial_words() {
        let cap = 64 * 2;
        let mut bm = BitmapAllocator::<1>::init(cap);
        let mut first = core::ptr::null_mut::<u8>();
        for i in 0..64 - 4 {
            let slice = bm.alloc::<u8>(1).unwrap();
            if i == 0 {
                first = slice;
            }
        }
        let big = bm.alloc::<u8>(8).unwrap();
        assert_eq!(first as usize + 64, big as usize);
        assert_eq!(0, bm.search_start);
        let small = bm.alloc::<u8>(4).unwrap();
        assert_eq!(first as usize + 64 - 4, small as usize);
        assert_eq!(1, bm.search_start);
    }

    // upstream test: "BitmapAllocator alloc and free half bitmap"
    #[test]
    fn bitmap_allocator_alloc_and_free_half_bitmap() {
        let cap = 64 * 3;
        let mut bm = BitmapAllocator::<1>::init(cap);
        let p = bm.alloc::<u8>(32).unwrap();
        let slice = unsafe { core::slice::from_raw_parts_mut(p, 32) };
        slice.fill(0x11);
        assert_eq!(&[0x11u8; 32], slice);
        assert!(bm.is_allocated(p, 32));
        unsafe { bm.free(p, 32) };
        assert!(!bm.is_allocated(p, 32));
        assert_eq!(&[0u64; 3], bm.bitmap_slice());
    }

    // upstream test: "BitmapAllocator alloc and free two half bitmaps"
    #[test]
    fn bitmap_allocator_alloc_and_free_two_half_bitmaps() {
        let cap = 64 * 3;
        let mut bm = BitmapAllocator::<1>::init(cap);
        let p1 = bm.alloc::<u8>(32).unwrap();
        let s1 = unsafe { core::slice::from_raw_parts_mut(p1, 32) };
        s1.fill(0x11);
        assert_eq!(&[0x11u8; 32], s1);
        let p2 = bm.alloc::<u8>(32).unwrap();
        let s2 = unsafe { core::slice::from_raw_parts_mut(p2, 32) };
        s2.fill(0x22);
        assert_eq!(&[0x22u8; 32], s2);
        assert_eq!(&[0x11u8; 32], s1);
        assert!(bm.is_allocated(p2, 32));
        unsafe { bm.free(p2, 32) };
        assert!(!bm.is_allocated(p2, 32));
        assert!(bm.is_allocated(p1, 32));
        unsafe { bm.free(p1, 32) };
        assert!(!bm.is_allocated(p1, 32));
        assert_eq!(&[0u64; 3], bm.bitmap_slice());
    }

    // upstream test: "BitmapAllocator alloc and free 1.5 bitmaps"
    #[test]
    fn bitmap_allocator_alloc_and_free_1_5_bitmaps() {
        let cap = 64 * 3;
        let mut bm = BitmapAllocator::<1>::init(cap);
        let p = bm.alloc::<u8>(96).unwrap();
        let s = unsafe { core::slice::from_raw_parts_mut(p, 96) };
        s.fill(0x11);
        assert_eq!(&[0x11u8; 96], s);
        assert!(bm.is_allocated(p, 96));
        unsafe { bm.free(p, 96) };
        assert!(!bm.is_allocated(p, 96));
        assert_eq!(&[0u64; 3], bm.bitmap_slice());
    }

    // upstream test: "BitmapAllocator alloc and free two 1.5 bitmaps"
    #[test]
    fn bitmap_allocator_alloc_and_free_two_1_5_bitmaps() {
        let cap = 64 * 3;
        let mut bm = BitmapAllocator::<1>::init(cap);
        let p1 = bm.alloc::<u8>(96).unwrap();
        let s1 = unsafe { core::slice::from_raw_parts_mut(p1, 96) };
        s1.fill(0x11);
        let p2 = bm.alloc::<u8>(96).unwrap();
        let s2 = unsafe { core::slice::from_raw_parts_mut(p2, 96) };
        s2.fill(0x22);
        assert_eq!(&[0x22u8; 96], s2);
        assert_eq!(&[0x11u8; 96], s1);
        assert!(bm.is_allocated(p2, 96));
        unsafe { bm.free(p2, 96) };
        assert!(bm.is_allocated(p1, 96));
        unsafe { bm.free(p1, 96) };
        assert_eq!(&[0u64; 3], bm.bitmap_slice());
    }

    // upstream test: "BitmapAllocator alloc and free 1.5 bitmaps offset by 0.75"
    #[test]
    fn bitmap_allocator_alloc_and_free_1_5_bitmaps_offset_by_0_75() {
        let cap = 64 * 3;
        let mut bm = BitmapAllocator::<1>::init(cap);
        let p1 = bm.alloc::<u8>(48).unwrap();
        let s1 = unsafe { core::slice::from_raw_parts_mut(p1, 48) };
        s1.fill(0x11);
        let p2 = bm.alloc::<u8>(96).unwrap();
        let s2 = unsafe { core::slice::from_raw_parts_mut(p2, 96) };
        s2.fill(0x22);
        assert_eq!(&[0x11u8; 48], s1);
        assert!(bm.is_allocated(p2, 96));
        unsafe { bm.free(p2, 96) };
        assert!(bm.is_allocated(p1, 48));
        unsafe { bm.free(p1, 48) };
        assert_eq!(&[0u64; 3], bm.bitmap_slice());
    }

    // upstream test: "BitmapAllocator alloc and free three 0.75 bitmaps"
    #[test]
    fn bitmap_allocator_alloc_and_free_three_0_75_bitmaps() {
        let cap = 64 * 3;
        let mut bm = BitmapAllocator::<1>::init(cap);
        let p1 = bm.alloc::<u8>(48).unwrap();
        let s1 = unsafe { core::slice::from_raw_parts_mut(p1, 48) };
        s1.fill(0x11);
        let p2 = bm.alloc::<u8>(48).unwrap();
        let s2 = unsafe { core::slice::from_raw_parts_mut(p2, 48) };
        s2.fill(0x22);
        let p3 = bm.alloc::<u8>(48).unwrap();
        let s3 = unsafe { core::slice::from_raw_parts_mut(p3, 48) };
        s3.fill(0x33);
        assert_eq!(&[0x11u8; 48], s1);
        assert_eq!(&[0x22u8; 48], s2);
        assert_eq!(&[0x33u8; 48], s3);
        unsafe { bm.free(p2, 48) };
        unsafe { bm.free(p1, 48) };
        unsafe { bm.free(p3, 48) };
        assert_eq!(&[0u64; 3], bm.bitmap_slice());
    }

    // upstream test: "BitmapAllocator alloc and free two 1.5 bitmaps offset 0.75"
    #[test]
    fn bitmap_allocator_alloc_and_free_two_1_5_bitmaps_offset_0_75() {
        let cap = 64 * 4;
        let mut bm = BitmapAllocator::<1>::init(cap);
        let p1 = bm.alloc::<u8>(48).unwrap();
        let s1 = unsafe { core::slice::from_raw_parts_mut(p1, 48) };
        s1.fill(0x11);
        let p2 = bm.alloc::<u8>(96).unwrap();
        let s2 = unsafe { core::slice::from_raw_parts_mut(p2, 96) };
        s2.fill(0x22);
        let p3 = bm.alloc::<u8>(96).unwrap();
        let s3 = unsafe { core::slice::from_raw_parts_mut(p3, 96) };
        s3.fill(0x33);
        assert_eq!(&[0x11u8; 48], s1);
        assert_eq!(&[0x22u8; 96], s2);
        assert_eq!(&[0x33u8; 96], s3);
        unsafe { bm.free(p2, 96) };
        unsafe { bm.free(p1, 48) };
        unsafe { bm.free(p3, 96) };
        assert_eq!(&[0u64; 4], bm.bitmap_slice());
    }

    // upstream test: "BitmapAllocator bytesRequired"
    #[test]
    fn bitmap_allocator_bytes_required() {
        assert_eq!(16, BitmapAllocator::<16>::bytes_required::<u8>(1));
        assert_eq!(16, BitmapAllocator::<16>::bytes_required::<u8>(16));
        assert_eq!(32, BitmapAllocator::<16>::bytes_required::<u8>(17));
        assert_eq!(16, BitmapAllocator::<16>::bytes_required::<u32>(1));
        assert_eq!(16, BitmapAllocator::<16>::bytes_required::<u32>(4));
        assert_eq!(32, BitmapAllocator::<16>::bytes_required::<u32>(5));
        assert_eq!(32, BitmapAllocator::<16>::bytes_required::<u32>(6));

        assert_eq!(4, BitmapAllocator::<4>::bytes_required::<u8>(1));
        assert_eq!(4, BitmapAllocator::<4>::bytes_required::<u8>(4));
        assert_eq!(8, BitmapAllocator::<4>::bytes_required::<u8>(5));
        assert_eq!(4, BitmapAllocator::<4>::bytes_required::<u32>(1));
        assert_eq!(8, BitmapAllocator::<4>::bytes_required::<u32>(2));

        assert_eq!(32, BitmapAllocator::<32>::bytes_required::<u8>(1));
        assert_eq!(32, BitmapAllocator::<32>::bytes_required::<u8>(32));
        assert_eq!(64, BitmapAllocator::<32>::bytes_required::<u8>(33));
    }
}
