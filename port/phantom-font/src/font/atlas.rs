// SPDX-License-Identifier: MIT
// Upstream: src/font/Atlas.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Texture atlas using the skyline bin-packing algorithm. Mirrors
//! `src/font/Atlas.zig` structure and behavior.

use std::sync::atomic::{AtomicUsize, Ordering};

/// Data is the raw texture data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Format {
    Grayscale = 0,
    Bgr = 1,
    Bgra = 2,
}

impl Format {
    pub fn depth(self) -> u8 {
        match self {
            Format::Grayscale => 1,
            Format::Bgr => 3,
            Format::Bgra => 4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Region {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy)]
struct Node {
    x: u32,
    y: u32,
    width: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum AtlasError {
    /// Atlas cannot fit the desired region.
    AtlasFull,
    OutOfMemory,
}

/// Number of nodes to preallocate in the list on init.
const node_prealloc: usize = 64;

// W3-B2 D1: named test-only fail points mirror upstream tripwires
// (init_tw, reserve_tw, grow_tw). Upstream injects error.OutOfMemory at
// each named logical allocation site; production builds are a no-op. No
// global allocator and no public signature changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FailPoint {
    InitAllocData,
    InitAllocNodes,
    ReserveInsertNode,
    GrowEnsureNodeCapacity,
    GrowAllocData,
}

#[cfg(test)]
mod failpoint {
    use super::FailPoint;
    use crate::font::atlas::AtlasError;
    use std::cell::Cell;

    thread_local! {
        static ARMED: Cell<Option<FailPoint>> = const { Cell::new(None) };
    }

    pub(crate) fn arm(point: FailPoint) {
        ARMED.with(|c| c.set(Some(point)));
    }

    pub(crate) fn disarm() {
        ARMED.with(|c| c.set(None));
    }

    pub(crate) fn check(point: FailPoint) -> Result<(), AtlasError> {
        ARMED.with(|c| {
            if c.get() == Some(point) {
                Err(AtlasError::OutOfMemory)
            } else {
                Ok(())
            }
        })
    }
}

#[cfg(not(test))]
mod failpoint {
    use super::FailPoint;
    use crate::font::atlas::AtlasError;

    pub(crate) fn check(_: FailPoint) -> Result<(), AtlasError> {
        Ok(())
    }
}

pub struct Atlas {
    pub data: Vec<u8>,
    pub size: u32,
    nodes: Vec<Node>,
    pub format: Format,
    pub modified: AtomicUsize,
    pub resized: AtomicUsize,
}

impl Atlas {
    pub fn init(size: u32, format: Format) -> Result<Atlas, AtlasError> {
        let len = (size as usize)
            .checked_mul(size as usize)
            .and_then(|v| v.checked_mul(format.depth() as usize))
            .ok_or(AtlasError::OutOfMemory)?;
        failpoint::check(FailPoint::InitAllocData)?;
        let mut data = Vec::new();
        data.try_reserve_exact(len).map_err(|_| AtlasError::OutOfMemory)?;
        data.resize(len, 0);
        failpoint::check(FailPoint::InitAllocNodes)?;
        let mut nodes = Vec::new();
        nodes
            .try_reserve_exact(node_prealloc)
            .map_err(|_| AtlasError::OutOfMemory)?;
        let mut result = Atlas {
            data,
            size,
            nodes,
            format,
            modified: AtomicUsize::new(0),
            resized: AtomicUsize::new(0),
        };
        result.clear();
        Ok(result)
    }

    /// Reserve a region within the atlas with the given width and height.
    pub fn reserve(&mut self, width: u32, height: u32) -> Result<Region, AtlasError> {
        let mut region = Region {
            x: 0,
            y: 0,
            width,
            height,
        };
        if width == 0 && height == 0 {
            return Ok(region);
        }

        let mut best_height = u32::MAX;
        let mut best_width = best_height;
        let mut chosen: Option<usize> = None;
        let mut i = 0;
        while i < self.nodes.len() {
            if let Some(y) = self.fit(i, width, height) {
                let node = self.nodes[i];
                if (y + height) < best_height
                    || ((y + height) == best_height && node.width > 0 && node.width < best_width)
                {
                    chosen = Some(i);
                    best_width = node.width;
                    best_height = y + height;
                    region.x = node.x;
                    region.y = y;
                }
            }
            i += 1;
        }
        let best_idx = chosen.ok_or(AtlasError::AtlasFull)?;

        failpoint::check(FailPoint::ReserveInsertNode)?;
        self.nodes
            .try_reserve(1)
            .map_err(|_| AtlasError::OutOfMemory)?;
        self.nodes.insert(
            best_idx,
            Node {
                x: region.x,
                y: region.y + height,
                width,
            },
        );

        let mut i = best_idx + 1;
        while i < self.nodes.len() {
            if i == 0 {
                i += 1;
                continue;
            }
            let prev = self.nodes[i - 1];
            let node = &mut self.nodes[i];
            if node.x < prev.x.saturating_add(prev.width) {
                let shrink = prev.x + prev.width - node.x;
                node.x += shrink;
                node.width = node.width.saturating_sub(shrink);
                if node.width == 0 {
                    self.nodes.remove(i);
                    if i > 0 {
                        i -= 1;
                    }
                    continue;
                }
            }
            i += 1;
        }
        self.merge();
        Ok(region)
    }

    /// Attempts to fit a rectangle of width x height into the node at idx.
    fn fit(&self, idx: usize, width: u32, height: u32) -> Option<u32> {
        let node = self.nodes[idx];
        if node.x.saturating_add(width) > self.size.saturating_sub(1) {
            return None;
        }
        let mut y = node.y;
        let mut i = idx;
        let mut width_left = width;
        while width_left > 0 {
            let n = *self.nodes.get(i)?;
            if n.y > y {
                y = n.y;
            }
            if y.saturating_add(height) > self.size.saturating_sub(1) {
                return None;
            }
            width_left = width_left.saturating_sub(n.width);
            i += 1;
        }
        Some(y)
    }

    /// Merge adjacent nodes with the same y value.
    fn merge(&mut self) {
        let mut i = 0;
        while i + 1 < self.nodes.len() {
            if self.nodes[i].y == self.nodes[i + 1].y {
                let w = self.nodes[i + 1].width;
                self.nodes[i].width += w;
                self.nodes.remove(i + 1);
                continue;
            }
            i += 1;
        }
    }

    /// Set the data associated with a reserved region.
    pub fn set(&mut self, reg: Region, data: &[u8]) {
        assert!(reg.x < self.size.saturating_sub(1));
        assert!(reg.x + reg.width <= self.size.saturating_sub(1));
        assert!(reg.y < self.size.saturating_sub(1));
        assert!(reg.y + reg.height <= self.size.saturating_sub(1));
        let depth = self.format.depth() as usize;
        let mut i = 0;
        while i < reg.height {
            let tex_offset = (((reg.y + i) * self.size + reg.x) as usize) * depth;
            let data_offset = (i * reg.width) as usize * depth;
            let count = (reg.width as usize) * depth;
            self.data[tex_offset..tex_offset + count]
                .copy_from_slice(&data[data_offset..data_offset + count]);
            i += 1;
        }
        self.modified.fetch_add(1, Ordering::Relaxed);
    }

    /// Like `set` but allows a section of a larger buffer to be copied in.
    pub fn setFromLarger(
        &mut self,
        reg: Region,
        src: &[u8],
        src_width: u32,
        src_x: u32,
        src_y: u32,
    ) {
        assert!(reg.x < self.size.saturating_sub(1));
        assert!(reg.x + reg.width <= self.size.saturating_sub(1));
        assert!(reg.y < self.size.saturating_sub(1));
        assert!(reg.y + reg.height <= self.size.saturating_sub(1));
        let depth = self.format.depth() as usize;
        let mut i = 0;
        while i < reg.height {
            let tex_offset = (((reg.y + i) * self.size + reg.x) as usize) * depth;
            let src_offset = (((src_y + i) * src_width + src_x) as usize) * depth;
            let count = (reg.width as usize) * depth;
            self.data[tex_offset..tex_offset + count]
                .copy_from_slice(&src[src_offset..src_offset + count]);
            i += 1;
        }
        self.modified.fetch_add(1, Ordering::Relaxed);
    }

    /// Grow the texture to the new size, preserving all previously written data.
    pub fn grow(&mut self, size_new: u32) -> Result<(), AtlasError> {
        assert!(size_new >= self.size);
        if size_new == self.size {
            return Ok(());
        }
        failpoint::check(FailPoint::GrowEnsureNodeCapacity)?;
        self.nodes
            .try_reserve(1)
            .map_err(|_| AtlasError::OutOfMemory)?;
        let len = (size_new as usize)
            .checked_mul(size_new as usize)
            .and_then(|v| v.checked_mul(self.format.depth() as usize))
            .ok_or(AtlasError::OutOfMemory)?;
        failpoint::check(FailPoint::GrowAllocData)?;
        let mut data_new = Vec::new();
        data_new
            .try_reserve_exact(len)
            .map_err(|_| AtlasError::OutOfMemory)?;
        data_new.resize(len, 0);

        let data_old = std::mem::replace(&mut self.data, data_new);
        let size_old = self.size;
        self.size = size_new;

        let depth = self.format.depth() as usize;
        self.set(
            Region {
                x: 0,
                y: 1,
                width: size_old,
                height: size_old - 2,
            },
            &data_old[size_old as usize * depth..],
        );
        self.nodes.push(Node {
            x: size_old - 1,
            y: 1,
            width: size_new - size_old,
        });
        self.modified.fetch_add(1, Ordering::Relaxed);
        self.resized.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }

    /// Empty the atlas. This doesn't reclaim any previously allocated memory.
    pub fn clear(&mut self) {
        self.modified.fetch_add(1, Ordering::Relaxed);
        self.data.fill(0);
        self.nodes.clear();
        self.nodes.push(Node {
            x: 1,
            y: 1,
            width: self.size.saturating_sub(2),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream: test "happy path"
    // Port note: the upstream block exercises the wasm `atlas_*` exports;
    // the Rust v1 has no wasm runtime, so the same reserve/set/modified
    // assertions are made against the portable API.
    #[test]
    fn happy_path() {
        let mut atlas = Atlas::init(512, Format::Grayscale).unwrap();
        let reg = atlas.reserve(2, 2).unwrap();
        assert!(reg.width > 0);
        let before = atlas.modified.load(Ordering::Relaxed);
        atlas.set(reg, &[1, 2, 3, 4]);
        assert!(atlas.modified.load(Ordering::Relaxed) > before);
    }

    // upstream: test "exact fit"
    #[test]
    fn exact_fit() {
        let mut atlas = Atlas::init(34, Format::Grayscale).unwrap();
        let modified = atlas.modified.load(Ordering::Relaxed);
        let _ = atlas.reserve(32, 32).unwrap();
        assert_eq!(modified, atlas.modified.load(Ordering::Relaxed));
        assert_eq!(Err(AtlasError::AtlasFull), atlas.reserve(1, 1));
    }

    // upstream: test "doesn't fit"
    #[test]
    fn doesnt_fit() {
        let mut atlas = Atlas::init(32, Format::Grayscale).unwrap();
        assert_eq!(Err(AtlasError::AtlasFull), atlas.reserve(32, 32));
    }

    // upstream: test "fit multiple"
    #[test]
    fn fit_multiple() {
        let mut atlas = Atlas::init(32, Format::Grayscale).unwrap();
        let _ = atlas.reserve(15, 30).unwrap();
        let _ = atlas.reserve(15, 30).unwrap();
        assert_eq!(Err(AtlasError::AtlasFull), atlas.reserve(1, 1));
    }

    // upstream: test "writing data"
    #[test]
    fn writing_data() {
        let mut atlas = Atlas::init(32, Format::Grayscale).unwrap();
        let reg = atlas.reserve(2, 2).unwrap();
        let old = atlas.modified.load(Ordering::Relaxed);
        atlas.set(reg, &[1, 2, 3, 4]);
        let new = atlas.modified.load(Ordering::Relaxed);
        assert!(new > old);
        assert_eq!(1, atlas.data[33]);
        assert_eq!(2, atlas.data[34]);
        assert_eq!(3, atlas.data[65]);
        assert_eq!(4, atlas.data[66]);
    }

    // upstream: test "writing data from a larger source"
    #[test]
    fn writing_data_from_a_larger_source() {
        let mut atlas = Atlas::init(32, Format::Grayscale).unwrap();
        let reg = atlas.reserve(2, 2).unwrap();
        let old = atlas.modified.load(Ordering::Relaxed);
        atlas.setFromLarger(
            reg,
            &[
                8, 8, 8, 8, 8, 8, 8, 1, 2, 8, 8, 8, 3, 4, 8, 8, 8, 8, 8, 8,
            ],
            5,
            2,
            1,
        );
        let new = atlas.modified.load(Ordering::Relaxed);
        assert!(new > old);
        assert_eq!(1, atlas.data[33]);
        assert_eq!(2, atlas.data[34]);
        assert_eq!(3, atlas.data[65]);
        assert_eq!(4, atlas.data[66]);
        assert_eq!(None, atlas.data.iter().position(|&b| b == 8));
    }

    // upstream: test "grow"
    #[test]
    fn grow() {
        let mut atlas = Atlas::init(4, Format::Grayscale).unwrap();
        let reg = atlas.reserve(2, 2).unwrap();
        assert_eq!(Err(AtlasError::AtlasFull), atlas.reserve(1, 1));
        atlas.set(reg, &[1, 2, 3, 4]);
        assert_eq!(1, atlas.data[5]);
        assert_eq!(2, atlas.data[6]);
        assert_eq!(3, atlas.data[9]);
        assert_eq!(4, atlas.data[10]);
        let old_modified = atlas.modified.load(Ordering::Relaxed);
        let old_resized = atlas.resized.load(Ordering::Relaxed);
        let size = atlas.size;
        atlas.grow(size + 1).unwrap();
        assert!(atlas.modified.load(Ordering::Relaxed) > old_modified);
        assert!(atlas.resized.load(Ordering::Relaxed) > old_resized);
        let _ = atlas.reserve(1, 1).unwrap();
        let size = atlas.size as usize;
        assert_eq!(1, atlas.data[size + 1]);
        assert_eq!(2, atlas.data[size + 2]);
        assert_eq!(3, atlas.data[size * 2 + 1]);
        assert_eq!(4, atlas.data[size * 2 + 2]);
    }

    // upstream: test "writing BGR data"
    #[test]
    fn writing_bgr_data() {
        let mut atlas = Atlas::init(32, Format::Bgr).unwrap();
        let reg = atlas.reserve(1, 2).unwrap();
        atlas.set(reg, &[1, 2, 3, 4, 5, 6]);
        let depth = atlas.format.depth() as usize;
        assert_eq!(1, atlas.data[33 * depth]);
        assert_eq!(2, atlas.data[33 * depth + 1]);
        assert_eq!(3, atlas.data[33 * depth + 2]);
        assert_eq!(4, atlas.data[65 * depth]);
        assert_eq!(5, atlas.data[65 * depth + 1]);
        assert_eq!(6, atlas.data[65 * depth + 2]);
    }

    // upstream: test "grow BGR"
    #[test]
    fn grow_bgr() {
        let mut atlas = Atlas::init(4, Format::Bgr).unwrap();
        let reg = atlas.reserve(2, 2).unwrap();
        assert_eq!(Err(AtlasError::AtlasFull), atlas.reserve(1, 1));
        atlas.set(reg, &[10, 11, 12, 13, 14, 15, 20, 21, 22, 23, 24, 25]);
        let depth = atlas.format.depth() as usize;
        let mut tl = (atlas.size as usize * depth) + depth;
        assert_eq!(&[10, 11, 12, 13, 14, 15, 0], &atlas.data[tl..tl + 7]);
        tl += atlas.size as usize * depth;
        assert_eq!(&[20, 21, 22, 23, 24, 25, 0], &atlas.data[tl..tl + 7]);
        let size = atlas.size;
        atlas.grow(size + 1).unwrap();
        let depth = atlas.format.depth() as usize;
        let mut tl = (atlas.size as usize * depth) + depth;
        assert_eq!(&[10, 11, 12, 13, 14, 15, 0], &atlas.data[tl..tl + 7]);
        tl += atlas.size as usize * depth;
        assert_eq!(&[20, 21, 22, 23, 24, 25, 0], &atlas.data[tl..tl + 7]);
        let _ = atlas.reserve(1, 3).unwrap();
        let _ = atlas.reserve(2, 1).unwrap();
        assert_eq!(Err(AtlasError::AtlasFull), atlas.reserve(1, 1));
    }

    // upstream: test "grow OOM" (Atlas.zig:780). Upstream uses a
    // FixedBufferAllocator sized to exactly 4x4 pixels + the node list;
    // the named fail point injects the same failure at grow's data site.
    #[test]
    fn grow_oom() {
        let mut atlas = Atlas::init(4, Format::Grayscale).unwrap();
        let reg = atlas.reserve(2, 2).unwrap();
        assert_eq!(Err(AtlasError::AtlasFull), atlas.reserve(1, 1));
        atlas.set(reg, &[1, 2, 3, 4]);
        let old_modified = atlas.modified.load(Ordering::Relaxed);
        let old_resized = atlas.resized.load(Ordering::Relaxed);
        failpoint::arm(FailPoint::GrowAllocData);
        let err = atlas.grow(atlas.size + 1);
        failpoint::disarm();
        assert_eq!(Err(AtlasError::OutOfMemory), err);
        assert_eq!(old_modified, atlas.modified.load(Ordering::Relaxed));
        assert_eq!(old_resized, atlas.resized.load(Ordering::Relaxed));
        assert_eq!(1, atlas.data[5]);
        assert_eq!(2, atlas.data[6]);
        assert_eq!(3, atlas.data[9]);
        assert_eq!(4, atlas.data[10]);
    }

    // upstream: test "init error" (Atlas.zig:826): every init_tw FailPoint
    #[test]
    fn init_error() {
        for point in [FailPoint::InitAllocData, FailPoint::InitAllocNodes] {
            failpoint::arm(point);
            let result = Atlas::init(32, Format::Grayscale);
            failpoint::disarm();
            assert_eq!(Err(AtlasError::OutOfMemory), result.map(|_| ()));
        }
    }

    // upstream: test "reserve error" (Atlas.zig:840): every reserve_tw
    // FailPoint fails the insertion after a successful init.
    #[test]
    fn reserve_error() {
        for point in [FailPoint::ReserveInsertNode] {
            let mut atlas = Atlas::init(32, Format::Grayscale).unwrap();
            failpoint::arm(point);
            let result = atlas.reserve(2, 2);
            failpoint::disarm();
            assert_eq!(Err(AtlasError::OutOfMemory), result.map(|_| ()));
        }
    }

    // upstream: test "grow error" (Atlas.zig:858): every grow_tw FailPoint
    // fails while preserving modified/resized/data.
    #[test]
    fn grow_error() {
        for point in [FailPoint::GrowEnsureNodeCapacity, FailPoint::GrowAllocData] {
            let mut atlas = Atlas::init(4, Format::Grayscale).unwrap();
            let reg = atlas.reserve(2, 2).unwrap();
            atlas.set(reg, &[1, 2, 3, 4]);
            let old_modified = atlas.modified.load(Ordering::Relaxed);
            let old_resized = atlas.resized.load(Ordering::Relaxed);
            failpoint::arm(point);
            let result = atlas.grow(atlas.size + 1);
            failpoint::disarm();
            assert_eq!(Err(AtlasError::OutOfMemory), result);
            assert_eq!(old_modified, atlas.modified.load(Ordering::Relaxed));
            assert_eq!(old_resized, atlas.resized.load(Ordering::Relaxed));
            assert_eq!(1, atlas.data[5]);
            assert_eq!(2, atlas.data[6]);
            assert_eq!(3, atlas.data[9]);
            assert_eq!(4, atlas.data[10]);
        }
    }
}
