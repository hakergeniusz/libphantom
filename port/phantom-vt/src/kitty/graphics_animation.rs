// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/kitty/graphics_animation.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Kitty graphics protocol animation support.
//!
//! 1:1 translation of upstream `graphics_animation.zig`. The upstream
//! `std.ArrayList` becomes a Rust `Vec` and the explicit allocator is dropped
//! (D11: `Vec` owns its buffer); field names, order and defaults are preserved.
//! `Animation` is owned by `graphics_image::Image`, which is in turn owned by
//! `graphics_storage::ImageStorage`.

/// Upstream `default_gap_ms`: Kitty's DEFAULT_GAP, used when a frame command
/// omits `z`.
pub const DEFAULT_GAP_MS: u32 = 40;

/// Upstream `Animation.State`. Every image starts `.stopped`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum State {
    /// Not advancing; frames change only via `a=a c=N`.
    #[default]
    Stopped,
    /// Advancing but parking on the last frame (a=a s=2).
    Loading,
    /// Advancing and looping (a=a s=3).
    Running,
}

/// Upstream `Animation.Frame`: one frame after the root frame.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Frame {
    /// Fully composed image-sized RGBA pixels. Empty while pending.
    pub data: Vec<u8>,
    /// Milliseconds this frame is displayed. Zero means gapless/skipped.
    pub gap_ms: u32,
    /// Expected byte length while pending; zero when complete.
    pub pending_len: usize,
}

impl Frame {
    /// Upstream `Frame.isPending`.
    pub fn is_pending(&self) -> bool {
        self.pending_len > 0
    }

    /// Upstream `Frame.storageSize`: pending frames reserve their full size.
    pub fn storage_size(&self) -> usize {
        if self.is_pending() {
            self.pending_len
        } else {
            self.data.len()
        }
    }
}

/// Upstream `Animation`: frames following the root frame (frame 1, which is
/// the image's own base data and is stored on `Image` instead).
#[derive(Debug, Clone, Default)]
pub struct Animation {
    /// `frames[i]` is protocol frame number `i + 2`.
    pub frames: Vec<Frame>,
    /// Gap of the root frame. Zero means gapless.
    pub root_gap_ms: u32,
    /// Zero-based index of the displayed frame; 0 is the root frame.
    pub current_index: u32,
    /// Playback state.
    pub state: State,
    /// Maximum loops (0 = infinite), from `a=a v` as `v-1`.
    pub max_loops: u32,
    /// Number of completed loops.
    pub current_loop: u32,
    /// Timestamp of the current frame on the ticker clock; `None` stamps it
    /// on the next tick.
    pub frame_shown_at_ms: Option<u64>,
}

impl Animation {
    /// Upstream `Animation.frameCount`: includes the root frame.
    pub fn frame_count(&self) -> u32 {
        (self.frames.len() + 1) as u32
    }

    /// Upstream `Animation.gapAt` (zero-based index).
    pub fn gap_at(&self, index: u32) -> u32 {
        if index == 0 {
            self.root_gap_ms
        } else {
            self.frames[index as usize - 1].gap_ms
        }
    }

    /// Upstream `Animation.setGapAt`.
    pub fn set_gap_at(&mut self, index: u32, gap_ms: u32) {
        if index == 0 {
            self.root_gap_ms = gap_ms;
        } else {
            self.frames[index as usize - 1].gap_ms = gap_ms;
        }
    }

    /// Upstream `Animation.durationMs`: sum of every gap, including root.
    pub fn duration_ms(&self) -> u64 {
        let mut total = self.root_gap_ms as u64;
        for frame in &self.frames {
            total += frame.gap_ms as u64;
        }
        total
    }

    /// Upstream `Animation.frameBytes`: pending frames count at full size.
    pub fn frame_bytes(&self) -> usize {
        self.frames.iter().map(Frame::storage_size).sum()
    }

    /// Upstream `Animation.hasPendingFrames`.
    pub fn has_pending_frames(&self) -> bool {
        self.frames.iter().any(Frame::is_pending)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "animation gap helpers"
    #[test]
    fn animation_gap_helpers() {
        let mut anim = Animation::default();
        anim.frames.push(Frame {
            data: vec![0; 4],
            gap_ms: 100,
            ..Frame::default()
        });

        assert_eq!(2, anim.frame_count());
        assert_eq!(0, anim.gap_at(0));
        assert_eq!(100, anim.gap_at(1));
        assert_eq!(100, anim.duration_ms());
        assert_eq!(4, anim.frame_bytes());

        anim.set_gap_at(0, 40);
        anim.set_gap_at(1, 60);
        assert_eq!(100, anim.duration_ms());
        assert_eq!(40, anim.root_gap_ms);
    }

    // Extra parity check for the pending-frame branch of `frame_bytes` and
    // `has_pending_frames` (no standalone upstream test block).
    #[test]
    fn pending_frames_reserve_their_full_size() {
        let mut anim = Animation::default();
        anim.frames.push(Frame {
            data: Vec::new(),
            gap_ms: DEFAULT_GAP_MS,
            pending_len: 16,
        });
        assert!(anim.frames[0].is_pending());
        assert!(anim.has_pending_frames());
        assert_eq!(16, anim.frame_bytes());
    }
}
