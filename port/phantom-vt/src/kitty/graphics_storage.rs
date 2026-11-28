// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/kitty/graphics_storage.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Pure helpers from upstream `src/terminal/kitty/graphics_storage.zig`.
//! The full `ImageStorage` model (images/placements/pins/animations) has no
//! Rust seam in T-0006, so only the self-contained generation and ID
//! allocators are translated here. Every remaining body is a reported blocker.

use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};

/// Upstream `generation_counter` (`graphics_storage.zig:32`). A single global
/// keeps stamps unique across storages, resets and terminals. On 64-bit targets
/// upstream lowers this to a lock-free atomic; stable Rust has the same
/// primitive, so the mutex fallback for 32-bit targets is not needed here.
static GENERATION_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Upstream `nextGeneration` (`graphics_storage.zig:37-39`). Stamps start at 1;
/// zero is reserved for "never stamped". The upstream `io` argument is unused
/// on 64-bit targets and therefore has no Rust counterpart.
pub fn next_generation() -> u64 {
    GENERATION_COUNTER.fetch_add(1, Ordering::Relaxed) + 1
}

/// Upstream `ImageStorage.next_image_id` default (`graphics_storage.zig:143`).
pub const NEXT_IMAGE_ID_START: u32 = 2_147_483_647;

/// Upstream `nextImageId` mode enum (`graphics_storage.zig:372`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageIdMode {
    Explicit,
    Implicit,
}

/// Upstream `ImageStorage.nextImageId` (`graphics_storage.zig:370-398`).
/// D11 accommodation: the `ImageStorage` seam is absent, so the pure ID
/// allocator is a free function over the used-ID set and the implicit cursor.
pub fn next_image_id(
    used: &HashSet<u32>,
    next_image_id: &mut u32,
    mode: ImageIdMode,
) -> u32 {
    let mut id: u32 = match mode {
        ImageIdMode::Explicit => 1,
        ImageIdMode::Implicit => *next_image_id,
    };

    // Upstream iterates count + 2 because the map can exceed the count by one.
    for _ in 0..used.len() + 2 {
        if id != 0 && !used.contains(&id) {
            break;
        }
        id = id.wrapping_add(1);
    }

    if id == 0 {
        id = 1;
    }

    if mode == ImageIdMode::Implicit {
        *next_image_id = id.wrapping_add(1);
    }

    id
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "storage: nextGeneration is unique and monotonic"
    #[test]
    fn storage_next_generation_is_unique_and_monotonic() {
        let a = next_generation();
        let b = next_generation();
        assert!(b > a);
        assert!(a > 0);
    }

    // upstream test: "storage: nextImageId number matches Kitty get_free_client_id"
    #[test]
    fn storage_next_image_id_number_matches_kitty_get_free_client_id() {
        let mut used = HashSet::new();
        let mut next = NEXT_IMAGE_ID_START;

        // Empty storage returns 1, as Kitty does.
        assert_eq!(1, next_image_id(&used, &mut next, ImageIdMode::Explicit));

        // Contiguous IDs from 1: the next ID after them.
        used.insert(1);
        used.insert(2);
        used.insert(3);
        assert_eq!(4, next_image_id(&used, &mut next, ImageIdMode::Explicit));

        // The first gap is filled, even when higher IDs exist.
        used.insert(100);
        used.remove(&2);
        assert_eq!(2, next_image_id(&used, &mut next, ImageIdMode::Explicit));

        // 1 is reused as soon as it is free.
        used.remove(&1);
        assert_eq!(1, next_image_id(&used, &mut next, ImageIdMode::Explicit));
    }

    // upstream test: "storage: nextImageId implicit skips in-use ids and zero"
    #[test]
    fn storage_next_image_id_implicit_skips_in_use_ids_and_zero() {
        let mut used = HashSet::new();
        let mut next = NEXT_IMAGE_ID_START;

        // A client image already sits on the counter's first two values.
        used.insert(2_147_483_647);
        used.insert(2_147_483_648);
        assert_eq!(2_147_483_649, next_image_id(&used, &mut next, ImageIdMode::Implicit));
        assert_eq!(2_147_483_650, next_image_id(&used, &mut next, ImageIdMode::Implicit));

        // Wrapping skips zero, which means "no ID" protocol-wide.
        next = u32::MAX;
        assert_eq!(u32::MAX, next_image_id(&used, &mut next, ImageIdMode::Implicit));
        assert_eq!(1, next_image_id(&used, &mut next, ImageIdMode::Implicit));
    }
}
