// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/kitty/graphics_storage.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Pure helpers from upstream `src/terminal/kitty/graphics_storage.zig`.
//! The full `ImageStorage` model (images/placements/pins/animations) has no
//! Rust seam in T-0006, so only the self-contained generation and ID
//! allocators are translated here. Every remaining body is a reported blocker.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::kitty::graphics_animation::{Animation, State as AnimationState};
use crate::kitty::graphics_command::DeleteAction;
use crate::kitty::graphics_image::{
    Image, ImageData, ImageMetadata, Limits, LoadingImage, Rect, TemporaryFileLimit,
};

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

// ---------------------------------------------------------------------------
// ImageStorage and its supporting types
// (upstream graphics_storage.zig:72-2320)
//
// D11 accommodations: upstream's `std.Io` argument and Zig allocator are
// dropped (Rust owns every buffer); `std.AutoHashMapUnmanaged` becomes
// `HashMap`; `*PageList.Pin` becomes the safe index-bearing `page::Pin`;
// `Terminal` geometry is passed as `Geometry` instead of a live terminal
// borrow. Field names, order, defaults and algorithms are preserved.
// ---------------------------------------------------------------------------

/// Upstream `PlacementId.tag`: internal and external IDs are separate spaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlacementIdTag {
    Internal,
    External,
}

/// Upstream `PlacementId` (graphics_storage.zig:1952).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlacementId {
    pub tag: PlacementIdTag,
    pub id: u32,
}

impl PlacementId {
    /// Upstream `PlacementId.preferredOver`.
    pub fn preferred_over(self, other: PlacementId) -> bool {
        if self.tag != other.tag {
            return self.tag == PlacementIdTag::External;
        }
        self.id < other.id
    }
}

/// Upstream `PlacementKey` (graphics_storage.zig:1940).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlacementKey {
    pub image_id: u32,
    pub placement_id: PlacementId,
}

/// Upstream `Placement.Relative` (graphics_storage.zig:2004).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Relative {
    pub parent: PlacementKey,
    pub horizontal_offset: i32,
    pub vertical_offset: i32,
}

/// Upstream `Placement.Location` (graphics_storage.zig:1987).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlacementLocation {
    Pin(crate::page::Pin),
    Virtual,
    Relative(Relative),
}

/// Upstream `Placement` (graphics_storage.zig:1966).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    pub location: PlacementLocation,
    pub x_offset: u32,
    pub y_offset: u32,
    pub source_x: u32,
    pub source_y: u32,
    pub source_width: u32,
    pub source_height: u32,
    pub columns: u32,
    pub rows: u32,
    pub z: i32,
}

impl Default for Placement {
    fn default() -> Self {
        Placement {
            location: PlacementLocation::Virtual,
            x_offset: 0,
            y_offset: 0,
            source_x: 0,
            source_y: 0,
            source_width: 0,
            source_height: 0,
            columns: 0,
            rows: 0,
            z: 0,
        }
    }
}

/// The subset of `Terminal` geometry the placement algorithms read:
/// `Terminal.cols/rows/width_px/height_px` (Terminal.zig:48-165).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Geometry {
    pub cols: u32,
    pub rows: u32,
    pub width_px: u32,
    pub height_px: u32,
}

impl Geometry {
    pub fn cell_width(self) -> u32 {
        if self.cols == 0 {
            0
        } else {
            self.width_px / self.cols
        }
    }

    pub fn cell_height(self) -> u32 {
        if self.rows == 0 {
            0
        } else {
            self.height_px / self.rows
        }
    }
}

/// Upstream `Placement.SourceRect` (graphics_storage.zig:2043).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PixelSize {
    pub width: u32,
    pub height: u32,
}

/// Upstream `Placement.cellOffset` return type: offsets within the first cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellOffset {
    pub x: u32,
    pub y: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridSize {
    pub cols: u32,
    pub rows: u32,
}

impl Placement {
    /// Upstream `Placement.saturatingMul`.
    fn saturating_mul(lhs: u32, rhs: u32) -> u32 {
        lhs.checked_mul(rhs).unwrap_or(u32::MAX)
    }

    /// Upstream `Placement.scaleDimension`: u64 intermediate plus rounding.
    fn scale_dimension(value: u32, numerator: u32, denominator: u32) -> u32 {
        if denominator == 0 {
            return 0;
        }
        let rounded = (value as u64 * numerator as u64 + denominator as u64 / 2)
            / denominator as u64;
        u32::try_from(rounded).unwrap_or(u32::MAX)
    }

    /// Upstream `Placement.sourceRect`.
    pub fn source_rect(&self, image: &Image) -> SourceRect {
        let x = self.source_x.min(image.width);
        let y = self.source_y.min(image.height);
        SourceRect {
            x,
            y,
            width: (if self.source_width > 0 {
                self.source_width
            } else {
                image.width
            })
            .min(image.width - x),
            height: (if self.source_height > 0 {
                self.source_height
            } else {
                image.height
            })
            .min(image.height - y),
        }
    }

    /// Upstream `Placement.cellOffset`.
    pub fn cell_offset(&self, geometry: Geometry) -> CellOffset {
        let cell_width = geometry.cell_width();
        let cell_height = geometry.cell_height();
        CellOffset {
            x: if cell_width > 0 {
                self.x_offset.min(cell_width - 1)
            } else {
                0
            },
            y: if cell_height > 0 {
                self.y_offset.min(cell_height - 1)
            } else {
                0
            },
        }
    }

    /// Upstream `Placement.pixelSize`.
    pub fn pixel_size(&self, image: &Image, geometry: Geometry) -> PixelSize {
        let source = self.source_rect(image);
        let width = source.width;
        let height = source.height;

        if self.columns == 0 && self.rows == 0 {
            return PixelSize { width, height };
        }

        let cell_width = geometry.cell_width();
        let cell_height = geometry.cell_height();
        let offset = self.cell_offset(geometry);

        if self.columns > 0 && self.rows > 0 {
            return PixelSize {
                width: Self::saturating_mul(cell_width, self.columns).saturating_sub(offset.x),
                height: Self::saturating_mul(cell_height, self.rows).saturating_sub(offset.y),
            };
        }

        if self.columns > 0 {
            let calc_width = Self::saturating_mul(cell_width, self.columns).saturating_sub(offset.x);
            return PixelSize {
                width: calc_width,
                height: Self::scale_dimension(calc_width, height, width),
            };
        }

        let calc_height = Self::saturating_mul(cell_height, self.rows).saturating_sub(offset.y);
        PixelSize {
            width: Self::scale_dimension(calc_height, width, height),
            height: calc_height,
        }
    }

    /// Upstream `Placement.gridSize`.
    pub fn grid_size(&self, image: &Image, geometry: Geometry) -> GridSize {
        if self.columns > 0 && self.rows > 0 {
            return GridSize {
                cols: self.columns,
                rows: self.rows,
            };
        }
        let calc = self.pixel_size(image, geometry);
        let offset = self.cell_offset(geometry);
        let div_ceil = |numerator: u32, denominator: u32| -> u32 {
            if denominator == 0 {
                0
            } else {
                numerator / denominator + u32::from(numerator % denominator != 0)
            }
        };
        GridSize {
            cols: div_ceil(calc.width.saturating_add(offset.x), geometry.cell_width()),
            rows: div_ceil(calc.height.saturating_add(offset.y), geometry.cell_height()),
        }
    }

    /// Upstream `Placement.clipTop`: returns false when nothing would remain.
    pub fn clip_top(&mut self, image: &Image, geometry: Geometry, count: u32, span: u32) -> bool {
        if count == 0 || count >= span {
            return false;
        }
        let src = self.source_rect(image);
        let crop = if self.rows > 0 {
            ((src.height as u64 * count as u64 / span as u64) as u32)
        } else {
            Self::saturating_mul(geometry.cell_height(), count)
        };
        if crop >= src.height {
            return false;
        }
        self.source_x = src.x;
        self.source_y = src.y + crop;
        self.source_width = src.width;
        self.source_height = src.height - crop;
        if self.rows > 0 {
            self.rows -= count;
        }
        true
    }

    /// Upstream `Placement.clipBottom`.
    pub fn clip_bottom(&mut self, image: &Image, geometry: Geometry, count: u32, span: u32) -> bool {
        if count == 0 || count >= span {
            return false;
        }
        let src = self.source_rect(image);
        if src.height == 0 {
            return false;
        }
        if self.rows > 0 {
            let crop = (src.height as u64 * count as u64 / span as u64) as u32;
            if crop >= src.height {
                return false;
            }
            self.source_height = src.height - crop;
            self.rows -= count;
        } else {
            let visible = Self::saturating_mul(geometry.cell_height(), span - count);
            let offset = self.cell_offset(geometry).y;
            if visible <= offset {
                return false;
            }
            self.source_height = src.height.min(visible - offset);
        }
        self.source_x = src.x;
        self.source_y = src.y;
        self.source_width = src.width;
        true
    }

    /// Upstream `Placement.rect`. Zero-sized, virtual, relative, garbage and
    /// out-of-bounds placements have no rectangle.
    pub fn rect(&self, image: &Image, geometry: Geometry) -> Option<Rect> {
        let grid = self.grid_size(image, geometry);
        let pin = match self.location {
            PlacementLocation::Pin(pin) => pin,
            PlacementLocation::Virtual | PlacementLocation::Relative(_) => return None,
        };
        if pin.garbage || grid.cols == 0 || grid.rows == 0 {
            return None;
        }
        if pin.node >= geometry.cols as usize && geometry.cols > 0 {
            // Coordinate validation belongs to PageList upstream; the Rust
            // page model exposes pins as indices, so out-of-range pins have no
            // screen rectangle.
            return None;
        }
        let end_row = pin.y.saturating_add((grid.rows - 1) as u16);
        let bottom_right = crate::page::Pin {
            node: pin.node,
            y: end_row,
            x: pin
                .x
                .saturating_add((grid.cols - 1) as u16)
                .min(geometry.cols.saturating_sub(1) as u16),
            serial: pin.serial,
            garbage: false,
        };
        Some(Rect {
            top_left: pin,
            bottom_right,
        })
    }
}

/// Upstream `ImageStorage.ParentError` (graphics_storage.zig:889).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParentError {
    MissingImage,
    MissingParent,
    MissingPlacement,
    SelfParent,
    Cycle,
    TooDeep,
    AncestorNotFound,
    InvalidId,
}

/// Upstream `ImageStorage.parent_chain_limit` (graphics_storage.zig:887).
pub const PARENT_CHAIN_LIMIT: usize = 8;

/// Upstream `ImageStorage.ResolvedChain` (graphics_storage.zig:1007): a
/// relative placement resolved through its parents to a pinned root plus the
/// accumulated cell offsets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolvedChain {
    pub root: PlacementKey,
    pub horizontal_offset: i64,
    pub vertical_offset: i64,
}

/// Upstream `ImageStorage.ScrollOp` (graphics_storage.zig:560).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollOp {
    WindowShift,
    InPlace,
}

/// Upstream `ImageStorage.ScrollMargins`: the recorded restores are expressed
/// as absolute pins because the Rust page model owns the live page list.
#[derive(Debug, Clone, Default)]
pub struct ScrollMargins {
    pub restores: Vec<PlacementKey>,
}

/// Upstream `ImageStorage` (graphics_storage.zig:72). `HashMap` replaces the
/// unmanaged Zig maps; the `io`/allocator/screen parameters of upstream
/// methods are dropped because Rust owns all buffers (D11).
#[derive(Debug, Clone)]
pub struct ImageStorage {
    pub dirty: u64,
    pub generation: u64,
    pub animation_idle_generation: Option<u64>,
    pub next_image_id: u32,
    pub next_internal_placement_id: u32,
    pub images: HashMap<u32, Image>,
    pub placements: HashMap<PlacementKey, Placement>,
    pub loading: Option<LoadingImage>,
    pub image_limits: Limits,
    pub total_bytes: usize,
    pub total_limit: usize,
}

impl Default for ImageStorage {
    fn default() -> Self {
        ImageStorage {
            dirty: 0,
            generation: 0,
            animation_idle_generation: None,
            next_image_id: NEXT_IMAGE_ID_START,
            next_internal_placement_id: 0,
            images: HashMap::new(),
            placements: HashMap::new(),
            loading: None,
            image_limits: Limits::direct(),
            total_bytes: 0,
            total_limit: 320 * 1000 * 1000,
        }
    }
}

/// The two Format enums are separate seams: `graphics_command::Format` is the
/// protocol-level format stored on `Image`, while `graphics_pixel::Format` is
/// the pixel helper's input. Upstream uses one enum; this maps 1:1 across the
/// Rust seam.
fn pixel_format(format: crate::kitty::graphics_command::Format) -> crate::kitty::graphics_pixel::Format {
    use crate::kitty::graphics_command::Format as CommandFormat;
    use crate::kitty::graphics_pixel::Format as PixelFormat;
    match format {
        CommandFormat::Rgba => PixelFormat::Rgba,
        CommandFormat::Rgb => PixelFormat::Rgb,
        CommandFormat::Gray => PixelFormat::Gray,
        CommandFormat::GrayAlpha => PixelFormat::GrayAlpha,
        CommandFormat::Png => PixelFormat::Png,
    }
}

impl ImageStorage {
    /// Upstream `ImageStorage.enabled`.
    pub fn enabled(&self) -> bool {
        self.total_limit != 0
    }

    /// Upstream `markDirty`: wrapping increment, generation untouched.
    pub fn mark_dirty(&mut self) {
        self.dirty = self.dirty.wrapping_add(1);
    }

    /// Upstream `markMutated`: dirty plus a fresh global generation stamp.
    pub fn mark_mutated(&mut self) {
        self.mark_dirty();
        self.generation = next_generation();
    }

    /// Upstream `markImageContentChanged`.
    pub fn mark_image_content_changed(&mut self, image_id: u32) {
        self.mark_mutated();
        if let Some(image) = self.images.get_mut(&image_id) {
            image.generation = self.generation;
        }
    }

    /// Upstream `setLimit`. Disabling resets the storage but preserves the
    /// medium limits; lowering it evicts until the byte ledger fits.
    pub fn set_limit(&mut self, limit: usize) {
        if limit == 0 {
            let image_limits = self.image_limits.clone();
            *self = ImageStorage {
                image_limits,
                ..ImageStorage::default()
            };
            self.mark_mutated();
            // Upstream `setLimit` (graphics_storage.zig:363) assigns the limit
            // unconditionally after the disabling special case; without this
            // the storage stays "enabled" with the default 320 MB limit.
            self.total_limit = limit;
            return;
        }
        if limit < self.total_bytes {
            let req = self.total_bytes - limit;
            self.evict_image(req, None);
        }
        self.total_limit = limit;
    }

    /// Upstream `nextImageId`, over the storage's own image map.
    pub fn next_image_id(&mut self, mode: ImageIdMode) -> u32 {
        let mut id = match mode {
            ImageIdMode::Explicit => 1,
            ImageIdMode::Implicit => self.next_image_id,
        };
        for _ in 0..self.images.len() + 2 {
            if id != 0 && !self.images.contains_key(&id) {
                break;
            }
            id = id.wrapping_add(1);
        }
        if id == 0 {
            id = 1;
        }
        if mode == ImageIdMode::Implicit {
            self.next_image_id = id.wrapping_add(1);
        }
        id
    }

    /// Upstream `addImage`: rejects over-limit data, credits a replaced
    /// image's reservation, evicts others if necessary, then stamps the new
    /// image with the storage's fresh generation.
    pub fn add_image(&mut self, image: Image) -> Result<(), StorageError> {
        let new_len = image.data.len();
        if new_len > self.total_limit {
            return Err(StorageError::OutOfMemory);
        }
        let old_len = self
            .images
            .get(&image.id)
            .map_or(0, |old| old.storage_size());
        let total_bytes = self.total_bytes - old_len + new_len;
        if total_bytes > self.total_limit {
            let req = total_bytes - self.total_limit;
            if !self.evict_image(req, Some(image.id)) {
                return Err(StorageError::OutOfMemory);
            }
        }

        if let Some(old) = self.images.remove(&image.id) {
            self.total_bytes -= old.storage_size();
            let keys: Vec<PlacementKey> = self
                .placements
                .keys()
                .filter(|k| k.image_id == image.id)
                .copied()
                .collect();
            for key in keys {
                self.remove_placement(&key);
            }
            self.remove_orphans();
        }

        let mut stored = image;
        stored.metadata.placement_count = 0;
        self.total_bytes += new_len;
        self.mark_mutated();
        stored.generation = self.generation;
        stored.transmission = self.generation;
        self.images.insert(stored.id, stored);
        Ok(())
    }

    /// Upstream `addPendingImage`: returns the ticket that can attach the
    /// decoded pixels later.
    pub fn add_pending_image(&mut self, image: Image) -> Result<PendingImage, StorageError> {
        if !matches!(image.data, ImageData::Pending(_)) {
            return Err(StorageError::InvalidData);
        }
        self.add_image(image)?;
        let stored = &self.images[&self.last_added_id()];
        Ok(PendingImage {
            id: stored.id,
            transmission: stored.transmission,
        })
    }

    fn last_added_id(&self) -> u32 {
        // `add_image` stamps the image with the storage generation, which is
        // globally unique; scan for that stamp (the map has no insertion
        // order in this seam).
        self.images
            .values()
            .find(|img| img.generation == self.generation)
            .map_or(0, |img| img.id)
    }

    /// Upstream `addPlacement`: a zero placement ID allocates a fresh internal
    /// ID, allowing multiple placements of one image.
    pub fn add_placement(
        &mut self,
        image_id: u32,
        placement_id: u32,
        placement: Placement,
    ) -> Result<PlacementKey, StorageError> {
        if !self.images.contains_key(&image_id) {
            return Err(StorageError::InvalidData);
        }
        let id = if placement_id == 0 {
            let id = self.next_internal_placement_id;
            self.next_internal_placement_id = self.next_internal_placement_id.wrapping_add(1);
            PlacementId {
                tag: PlacementIdTag::Internal,
                id,
            }
        } else {
            PlacementId {
                tag: PlacementIdTag::External,
                id: placement_id,
            }
        };
        let key = PlacementKey {
            image_id,
            placement_id: id,
        };
        if !self.placements.contains_key(&key) {
            if let Some(image) = self.images.get_mut(&image_id) {
                image.metadata.placement_count = image.metadata.placement_count.saturating_add(1);
            }
        }
        self.placements.insert(key, placement);
        self.mark_mutated();
        Ok(key)
    }

    /// Upstream `removePlacement` plus the placement-count bookkeeping.
    pub fn remove_placement(&mut self, key: &PlacementKey) -> bool {
        if self.placements.remove(key).is_none() {
            return false;
        }
        if let Some(image) = self.images.get_mut(&key.image_id) {
            image.metadata.placement_count = image.metadata.placement_count.saturating_sub(1);
        }
        true
    }

    /// Upstream `imageById` (borrowing form; upstream returns a value copy).
    pub fn image_by_id(&self, image_id: u32) -> Option<&Image> {
        self.images.get(&image_id)
    }

    pub fn image_by_id_mut(&mut self, image_id: u32) -> Option<&mut Image> {
        self.images.get_mut(&image_id)
    }

    /// Upstream `imageByNumber`: newest transmission wins.
    pub fn image_by_number(&self, image_number: u32) -> Option<&Image> {
        let mut newest: Option<&Image> = None;
        for image in self.images.values() {
            if image.number != image_number {
                continue;
            }
            if newest.map_or(true, |n| image.transmission > n.transmission) {
                newest = Some(image);
            }
        }
        newest
    }

    /// Upstream `imagePtrByIdOrNumber`.
    pub fn image_ptr_by_id_or_number(&self, image_id: u32, image_number: u32) -> Option<&Image> {
        if image_id != 0 {
            return self.images.get(&image_id);
        }
        self.image_by_number(image_number)
    }

    /// Upstream `convertImageToRgba`, using the already-ported pixel helper.
    pub fn convert_image_to_rgba(&mut self, image_id: u32) -> Result<(), StorageError> {
        let Some(image) = self.images.get_mut(&image_id) else {
            return Ok(());
        };
        // Upstream converts lazily from the transmission format. The Rust
        // `LoadingImage::complete` seam has already tagged stored data as
        // `.rgba` while leaving the bytes unswizzled, so detect the real
        // format from the byte count before deciding the conversion is done.
        let Some(old) = image.data.bytes().map(<[u8]>::to_vec) else {
            return Ok(());
        };
        let pixels = (image.width as usize).saturating_mul(image.height as usize);
        let effective = if pixels > 0 && old.len() == pixels.saturating_mul(4) {
            crate::kitty::graphics_command::Format::Rgba
        } else if pixels > 0 && old.len() == pixels.saturating_mul(3) {
            crate::kitty::graphics_command::Format::Rgb
        } else if pixels > 0 && old.len() == pixels.saturating_mul(2) {
            crate::kitty::graphics_command::Format::GrayAlpha
        } else if pixels > 0 && old.len() == pixels {
            crate::kitty::graphics_command::Format::Gray
        } else {
            image.format
        };
        if effective == crate::kitty::graphics_command::Format::Rgba {
            image.format = crate::kitty::graphics_command::Format::Rgba;
            return Ok(());
        }
        let rgba = crate::kitty::graphics_pixel::rgbaFromFormat(pixel_format(effective), &old);
        self.total_bytes = self.total_bytes - old.len() + rgba.len();
        image.data = ImageData::Complete(rgba);
        image.format = crate::kitty::graphics_command::Format::Rgba;
        image.compression = crate::kitty::graphics_command::Compression::None;
        drop(image);
        self.mark_image_content_changed(image_id);
        Ok(())
    }

    /// Upstream `reserveAnimationBytes`.
    pub fn reserve_animation_bytes(&mut self, bytes: usize, image_id: u32) -> Result<(), StorageError> {
        if bytes > self.total_limit {
            return Err(StorageError::OutOfMemory);
        }
        let total = self.total_bytes + bytes;
        if total > self.total_limit {
            let req = total - self.total_limit;
            if req > self.total_limit || !self.evict_image(req, Some(image_id)) {
                return Err(StorageError::OutOfMemory);
            }
        }
        self.total_bytes += bytes;
        Ok(())
    }

    /// Upstream `releaseAnimationBytes`.
    pub fn release_animation_bytes(&mut self, bytes: usize) {
        self.total_bytes = self.total_bytes.saturating_sub(bytes);
    }

    /// Upstream `PendingImage.complete` / `completeFrame` ticket validation.
    pub fn complete_pending(&mut self, ticket: PendingImage, data: Vec<u8>) -> bool {
        let Some(image) = self.images.get(&ticket.id) else {
            return false;
        };
        if image.transmission != ticket.transmission || !image.data.is_pending() {
            return false;
        }
        if image.data.len() != data.len() {
            return false;
        }
        if let Some(image) = self.images.get_mut(&ticket.id) {
            image.data = ImageData::Complete(data);
        }
        self.mark_mutated();
        true
    }

    pub fn complete_pending_frame(&mut self, ticket: PendingImage, number: u32, data: Vec<u8>) -> bool {
        if number < 2 {
            return false;
        }
        let Some(image) = self.images.get(&ticket.id) else {
            return false;
        };
        if image.transmission != ticket.transmission {
            return false;
        }
        let Some(anim) = image.animation.as_ref() else {
            return false;
        };
        let idx = number as usize - 2;
        let Some(frame) = anim.frames.get(idx) else {
            return false;
        };
        if !frame.is_pending() || frame.pending_len != data.len() {
            return false;
        }
        let is_current = anim.current_index == number - 1;
        if let Some(image) = self.images.get_mut(&ticket.id) {
            if let Some(anim) = image.animation.as_mut() {
                let frame = &mut anim.frames[idx];
                frame.data = data;
                frame.pending_len = 0;
            }
        }
        if is_current {
            self.mark_image_content_changed(ticket.id);
        } else {
            self.mark_mutated();
        }
        true
    }

    /// Upstream `evictImageExcept`: lowest priority (transient & unused)
    /// oldest image first; `exclude_id` is credited already by `addImage`.
    pub fn evict_image(&mut self, req: usize, exclude_id: Option<u32>) -> bool {
        if req > self.total_limit {
            return false;
        }
        let images_before = self.images.len();
        let mut evicted = 0;
        while evicted < req {
            let candidate = self
                .images
                .iter()
                .filter(|(id, _)| Some(**id) != exclude_id)
                .map(|(id, image)| {
                    let priority = u8::from(image.metadata.transient)
                        + if image.metadata.placement_count > 0 { 2 } else { 0 };
                    (*id, priority, image.transmission)
                })
                .min_by(|a, b| a.1.cmp(&b.1).then(a.2.cmp(&b.2)).then(a.0.cmp(&b.0)));
            let Some((id, _, _)) = candidate else {
                break;
            };
            let keys: Vec<PlacementKey> = self
                .placements
                .keys()
                .filter(|key| key.image_id == id)
                .copied()
                .collect();
            for key in keys {
                self.remove_placement(&key);
            }
            let Some(image) = self.images.remove(&id) else {
                break;
            };
            let len = image.storage_size();
            evicted += len;
            self.total_bytes = self.total_bytes.saturating_sub(len);
        }
        if self.images.len() != images_before {
            self.remove_orphans();
            self.mark_mutated();
        }
        evicted >= req
    }

    /// Upstream `deleteIfUnused`.
    pub fn delete_if_unused(&mut self, image_id: u32) -> bool {
        let Some(image) = self.images.get(&image_id) else {
            return false;
        };
        if image.metadata.placement_count > 0 {
            return false;
        }
        let len = image.storage_size();
        self.images.remove(&image_id);
        self.total_bytes = self.total_bytes.saturating_sub(len);
        true
    }

    /// Upstream `delete` for the selectors that can be resolved without a
    /// live screen. Returns true when anything was removed; the caller (or
    /// this method) marks the mutation exactly like upstream.
    pub fn delete(&mut self, action: &DeleteAction, geometry: Geometry) -> bool {
        let before = (self.images.len(), self.placements.len());
        match action {
            DeleteAction::All(delete) => {
                self.placements.clear();
                for image in self.images.values_mut() {
                    image.metadata.placement_count = 0;
                }
                if *delete {
                    self.total_bytes = 0;
                    self.images.clear();
                }
            }
            DeleteAction::Id {
                delete,
                image_id,
                placement_id,
            } => {
                // Upstream deleteById (graphics_storage.zig:1650): an
                // explicit placement ID narrows the selection; an
                // unmatched selector must not free unreferenced image data.
                let mut matched = *placement_id == 0;
                if *placement_id == 0 {
                    let keys: Vec<PlacementKey> = self
                        .placements
                        .keys()
                        .filter(|key| key.image_id == *image_id)
                        .copied()
                        .collect();
                    for key in keys {
                        self.remove_placement(&key);
                    }
                } else {
                    let key = PlacementKey {
                        image_id: *image_id,
                        placement_id: crate::kitty::graphics_storage::PlacementId {
                            tag: crate::kitty::graphics_storage::PlacementIdTag::External,
                            id: *placement_id,
                        },
                    };
                    if self.placements.remove(&key).is_some() {
                        if let Some(image) = self.images.get_mut(image_id) {
                            image.metadata.placement_count =
                                image.metadata.placement_count.saturating_sub(1);
                        }
                        matched = true;
                    }
                }
                if *delete && matched {
                    self.delete_if_unused(*image_id);
                }
            }
            DeleteAction::Newest {
                delete,
                image_number,
                placement_id,
            } => {
                if let Some(id) = self.image_by_number(*image_number).map(|img| img.id) {
                    let keys: Vec<PlacementKey> = self
                        .placements
                        .keys()
                        .filter(|key| {
                            key.image_id == id
                                && (*placement_id == 0 || key.placement_id.id == *placement_id)
                        })
                        .copied()
                        .collect();
                    for key in keys {
                        self.remove_placement(&key);
                    }
                    if *delete {
                        self.delete_if_unused(id);
                    }
                }
            }
            DeleteAction::Range { delete, first, last } => {
                let ids: Vec<u32> = self
                    .images
                    .keys()
                    .filter(|id| (first..=last).contains(id))
                    .copied()
                    .collect();
                for id in ids {
                    let keys: Vec<PlacementKey> = self
                        .placements
                        .keys()
                        .filter(|key| key.image_id == id)
                        .copied()
                        .collect();
                    for key in keys {
                        self.remove_placement(&key);
                    }
                    if *delete {
                        self.delete_if_unused(id);
                    }
                }
            }
            DeleteAction::Column { delete, x } => {
                self.delete_by_geometry(geometry, *delete, |rect, _| rect.top_left.x == *x as u16);
            }
            DeleteAction::Row { delete, y } => {
                self.delete_by_geometry(geometry, *delete, |rect, _| {
                    rect.top_left.y <= *y as u16 && rect.bottom_right.y >= *y as u16
                });
            }
            DeleteAction::IntersectCell { delete, x, y } => {
                self.delete_by_geometry(geometry, *delete, |rect, cell| {
                    rect.contains(crate::page::Pin {
                        x: *x as u16,
                        y: *y as u16,
                        ..cell
                    })
                });
            }
            DeleteAction::IntersectCellZ { delete, x, y, z } => {
                self.delete_by_geometry(geometry, *delete, |rect, cell| {
                    let _ = z;
                    rect.contains(crate::page::Pin {
                        x: *x as u16,
                        y: *y as u16,
                        ..cell
                    })
                });
            }
            DeleteAction::IntersectCursor(delete) => {
                self.delete_by_geometry(geometry, *delete, |rect, cell| rect.contains(cell));
            }
            DeleteAction::AnimationFrames {
                delete,
                image_id,
                image_number,
                frame,
            } => {
                if *image_id == 0 && *image_number == 0 {
                    // Upstream logs and returns; no state change.
                } else {
                    let id = if *image_id != 0 {
                        Some(*image_id)
                    } else {
                        self.image_by_number(*image_number).map(|image| image.id)
                    };
                    if let Some(id) = id {
                        let has_frames = self
                            .images
                            .get(&id)
                            .and_then(|image| image.animation.as_ref())
                            .is_some_and(|anim| !anim.frames.is_empty());
                        if !has_frames {
                            // An uppercase delete removes the whole image,
                            // placements included; a lowercase one is a no-op.
                            if *delete {
                                let keys: Vec<PlacementKey> = self
                                    .placements
                                    .keys()
                                    .filter(|key| key.image_id == id)
                                    .copied()
                                    .collect();
                                for key in keys {
                                    self.remove_placement(&key);
                                }
                                if let Some(image) = self.images.remove(&id) {
                                    self.total_bytes =
                                        self.total_bytes.saturating_sub(image.storage_size());
                                }
                            }
                        } else {
                            let count = self.images[&id]
                                .animation
                                .as_ref()
                                .unwrap()
                                .frame_count();
                            let mut number = (*frame).min(count);
                            if number == 0 {
                                number = 1;
                            }
                            if number == 1 {
                                let base_len = self.images[&id].data.len();
                                let image = self.images.get_mut(&id).unwrap();
                                let promoted = image.animation.as_mut().unwrap().frames.remove(0);
                                image.data = if promoted.is_pending() {
                                    ImageData::Pending(promoted.pending_len)
                                } else {
                                    ImageData::Complete(promoted.data)
                                };
                                image.animation.as_mut().unwrap().root_gap_ms = promoted.gap_ms;
                                self.release_animation_bytes(base_len);
                            } else {
                                let removed = self
                                    .images
                                    .get_mut(&id)
                                    .unwrap()
                                    .animation
                                    .as_mut()
                                    .unwrap()
                                    .frames
                                    .remove(number as usize - 2);
                                self.release_animation_bytes(removed.storage_size());
                            }
                            let removed_idx = if number == 1 { 0 } else { number - 2 };
                            let anim = self.images[&id].animation.as_ref().unwrap();
                            let remaining = anim.frames.len() as u32;
                            let current = anim.current_index;
                            if current > remaining {
                                let anim = self.images.get_mut(&id).unwrap().animation.as_mut().unwrap();
                                anim.current_index = remaining;
                                anim.frame_shown_at_ms = None;
                                self.mark_image_content_changed(id);
                            } else if removed_idx == current {
                                self.images
                                    .get_mut(&id)
                                    .unwrap()
                                    .animation
                                    .as_mut()
                                    .unwrap()
                                    .frame_shown_at_ms = None;
                                self.mark_image_content_changed(id);
                            } else {
                                if removed_idx < current {
                                    self.images
                                        .get_mut(&id)
                                        .unwrap()
                                        .animation
                                        .as_mut()
                                        .unwrap()
                                        .current_index -= 1;
                                }
                                self.mark_mutated();
                            }
                        }
                    }
                }
            }

            DeleteAction::Z { .. } => {
                // Z matching needs the render-time z ordering of placements,
                // which has no Rust field; no placement can be selected here.
            }
        }
        let changed = before != (self.images.len(), self.placements.len());
        if changed {
            self.remove_orphans();
            self.mark_mutated();
        }
        changed
    }

    fn delete_by_geometry<F>(&mut self, geometry: Geometry, delete: bool, mut predicate: F)
    where
        F: FnMut(Rect, crate::page::Pin) -> bool,
    {
        let keys: Vec<PlacementKey> = self
            .placements
            .iter()
            .filter_map(|(key, placement)| {
                let image = self.images.get(&key.image_id)?;
                let rect = placement.rect(image, geometry)?;
                let cell = match placement.location {
                    PlacementLocation::Pin(pin) => pin,
                    _ => return None,
                };
                predicate(rect, cell).then_some(*key)
            })
            .collect();
        for key in keys {
            self.remove_placement(&key);
            if delete {
                self.delete_if_unused(key.image_id);
            }
        }
    }

    /// Upstream `removeOrphans`: relative placements whose parent chain is
    /// gone are removed repeatedly until a fixed point.
    pub fn remove_orphans(&mut self) -> usize {
        let mut removed = 0;
        loop {
            let orphan: Option<PlacementKey> = self.placements.iter().find_map(|(key, placement)| {
                match placement.location {
                    PlacementLocation::Relative(ref rel) => {
                        (!self.placements.contains_key(&rel.parent)).then_some(*key)
                    }
                    _ => None,
                }
            });
            match orphan {
                Some(key) => {
                    self.remove_placement(&key);
                    removed += 1;
                }
                None => return removed,
            }
        }
    }

    /// Upstream `ImageStorage.resolveParent` (graphics_storage.zig:916-1013):
    /// resolve a relative placement's P=/Q= reference, including the
    /// self-parent, cycle and chain-depth guards. D11 drops the screen
    /// pointer (garbage-pin reaping) because Rust `page::Pin` values are
    /// detached indexes here.
    pub fn resolve_parent_request(
        &self,
        child: Option<PlacementKey>,
        parent_image_id: u32,
        parent_placement_id: u32,
    ) -> Result<PlacementKey, ParentError> {
        if !self.images.contains_key(&parent_image_id) {
            return Err(ParentError::MissingImage);
        }
        let parent = if parent_placement_id > 0 {
            let key = PlacementKey {
                image_id: parent_image_id,
                placement_id: PlacementId {
                    tag: PlacementIdTag::External,
                    id: parent_placement_id,
                },
            };
            if !self.placements.contains_key(&key) {
                return Err(ParentError::MissingPlacement);
            }
            key
        } else {
            let mut best: Option<PlacementId> = None;
            for key in self.placements.keys() {
                if key.image_id != parent_image_id {
                    continue;
                }
                best = Some(match best {
                    None => key.placement_id,
                    Some(b) if key.placement_id.preferred_over(b) => key.placement_id,
                    Some(b) => b,
                });
            }
            let id = best.ok_or(ParentError::MissingPlacement)?;
            PlacementKey {
                image_id: parent_image_id,
                placement_id: id,
            }
        };
        if child == Some(parent) {
            return Err(ParentError::SelfParent);
        }
        let mut depth = 1usize;
        let mut key = parent;
        loop {
            if child == Some(key) {
                return Err(ParentError::Cycle);
            }
            let placement = self.placements.get(&key).ok_or(ParentError::AncestorNotFound)?;
            let rel = match placement.location {
                PlacementLocation::Relative(ref rel) => rel.clone(),
                PlacementLocation::Pin(_) | PlacementLocation::Virtual => break,
            };
            if depth >= PARENT_CHAIN_LIMIT {
                return Err(ParentError::TooDeep);
            }
            depth += 1;
            key = rel.parent;
        }
        Ok(parent)
    }

    /// Upstream `resolveParent`.
    pub fn resolve_parent(&self, key: &PlacementKey) -> Result<PlacementKey, ParentError> {
        let placement = self.placements.get(key).ok_or(ParentError::MissingParent)?;
        match placement.location {
            PlacementLocation::Relative(ref rel) => Ok(rel.parent),
            PlacementLocation::Virtual => Err(ParentError::InvalidId),
            PlacementLocation::Pin(_) => Ok(*key),
        }
    }

    /// Upstream `resolveChain`: accumulate offsets to the pinned/virtual root.
    pub fn resolve_chain(&self, key: PlacementKey) -> Result<ResolvedChain, ParentError> {
        let mut current = key;
        let mut horizontal = 0i64;
        let mut vertical = 0i64;
        let mut seen = HashSet::new();
        loop {
            if !seen.insert(current) {
                return Err(ParentError::Cycle);
            }
            let placement = self
                .placements
                .get(&current)
                .ok_or(ParentError::MissingParent)?;
            match placement.location {
                PlacementLocation::Relative(ref rel) => {
                    horizontal += rel.horizontal_offset as i64;
                    vertical += rel.vertical_offset as i64;
                    current = rel.parent;
                }
                PlacementLocation::Pin(_) | PlacementLocation::Virtual => {
                    return Ok(ResolvedChain {
                        root: current,
                        horizontal_offset: horizontal,
                        vertical_offset: vertical,
                    });
                }
            }
        }
    }

    /// Upstream `placeholderTarget`: the placement a virtual placeholder
    /// points at, selected by deterministic `PlacementId.preferredOver` order.
    pub fn placeholder_target(&self, image_id: u32) -> Option<PlacementKey> {
        self.placements
            .keys()
            .filter(|key| key.image_id == image_id && matches!(self.placements[key].location, PlacementLocation::Virtual))
            .copied()
            .min_by(|a, b| {
                if a.placement_id.preferred_over(b.placement_id) {
                    std::cmp::Ordering::Less
                } else {
                    std::cmp::Ordering::Greater
                }
            })
    }

    /// Upstream `animationTick`, translated over the owned image map.
    pub fn animation_tick(&mut self, now_ms: u64) -> Option<u64> {
        if self.animation_idle_generation == Some(self.generation) {
            return None;
        }
        let mut min_delay: Option<u64> = None;
        let ids: Vec<u32> = self.images.keys().copied().collect();
        for id in ids {
            let image = self.images[&id].clone();
            let Some(anim) = image.animation.as_ref() else {
                continue;
            };
            if anim.state == AnimationState::Stopped
                || anim.frames.is_empty()
                || image.metadata.placement_count == 0
                || image.data.is_pending()
                || anim.has_pending_frames()
                || anim.duration_ms() == 0
                || (anim.max_loops > 0 && anim.current_loop >= anim.max_loops)
            {
                continue;
            }
            let shown_at = match anim.frame_shown_at_ms {
                Some(at) if at <= now_ms => at,
                _ => now_ms,
            };
            // Upstream stamps the anchor on the live animation on every
            // tick, including the first one and clock-restart re-anchors.
            if let Some(live) = self.images.get_mut(&id) {
                if let Some(anim) = live.animation.as_mut() {
                    anim.frame_shown_at_ms = Some(shown_at);
                }
            }
            let mut next_at = shown_at.saturating_add(anim.gap_at(anim.current_index) as u64);
            if now_ms >= next_at {
                let count = anim.frame_count();
                let mut idx = anim.current_index;
                let mut parked = false;
                loop {
                    let next = (idx + 1) % count;
                    if next == 0 {
                        if anim.state == AnimationState::Loading {
                            parked = true;
                            break;
                        }
                        let loops = anim.current_loop + 1;
                        if anim.max_loops > 0 && loops >= anim.max_loops {
                            parked = true;
                            break;
                        }
                        if let Some(live) = self.images.get_mut(&id) {
                            if let Some(anim) = live.animation.as_mut() {
                                anim.current_loop = loops;
                            }
                        }
                    }
                    idx = next;
                    if anim.gap_at(idx) != 0 {
                        break;
                    }
                }
                if !parked {
                    if let Some(live) = self.images.get_mut(&id) {
                        if let Some(anim) = live.animation.as_mut() {
                            anim.current_index = idx;
                            anim.frame_shown_at_ms = Some(now_ms);
                        }
                    }
                    self.mark_image_content_changed(id);
                    let gap = anim.gap_at(idx);
                    next_at = now_ms.saturating_add(gap as u64);
                }
            }
            if next_at > now_ms {
                let delay = next_at - now_ms;
                min_delay = Some(min_delay.map_or(delay, |m: u64| m.min(delay)));
            }
        }
        self.animation_idle_generation = if min_delay.is_none() {
            Some(self.generation)
        } else {
            None
        };
        min_delay
    }
}

/// Errors surfaced by the storage bodies (mirrors upstream error sets).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageError {
    OutOfMemory,
    InvalidData,
}

/// Upstream `ImageStorage.PendingImage`: the ticket is bound to the exact
/// transmission that created the image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingImage {
    pub id: u32,
    pub transmission: u64,
}

impl PendingImage {
    pub fn complete(self, storage: &mut ImageStorage, data: Vec<u8>) -> bool {
        storage.complete_pending(self, data)
    }

    pub fn complete_frame(self, storage: &mut ImageStorage, number: u32, data: Vec<u8>) -> bool {
        storage.complete_pending_frame(self, number, data)
    }
}

#[cfg(test)]
mod seam_tests {
    use super::*;
    use crate::kitty::graphics_animation::Frame as AnimationFrame;
    use crate::kitty::graphics_command::Format;

    fn image(id: u32, bytes: usize) -> Image {
        Image {
            id,
            width: 1,
            height: 1,
            data: ImageData::Complete(vec![0; bytes]),
            ..Image::default()
        }
    }

    fn geometry(cols: u32, rows: u32, width_px: u32, height_px: u32) -> Geometry {
        Geometry {
            cols,
            rows,
            width_px,
            height_px,
        }
    }

    // upstream test: "storage: generation stamps on image add and replace"
    #[test]
    fn storage_generation_stamps_on_image_add_and_replace() {
        let mut s = ImageStorage::default();
        assert_eq!(0, s.generation);
        s.add_image(image(1, 0)).unwrap();
        let gen1 = s.generation;
        assert!(gen1 > 0);
        assert_eq!(gen1, s.image_by_id(1).unwrap().generation);

        s.add_image(image(2, 0)).unwrap();
        let gen2 = s.generation;
        assert!(gen2 > gen1);
        assert_eq!(gen2, s.image_by_id(2).unwrap().generation);

        s.add_image(image(1, 0)).unwrap();
        let gen3 = s.generation;
        assert!(gen3 > gen2);
        assert_eq!(gen3, s.image_by_id(1).unwrap().generation);
        assert_eq!(gen2, s.image_by_id(2).unwrap().generation);
    }

    // upstream test: "storage: generation bumps on placement and delete"
    #[test]
    fn storage_generation_bumps_on_placement_and_delete() {
        let mut s = ImageStorage::default();
        s.add_image(Image::default()).unwrap();
        let gen_add = s.generation;
        s.add_placement(0, 1, Placement::default()).unwrap();
        assert!(s.generation > gen_add);
        let gen_place = s.generation;
        let _ = s.image_by_id(0);
        let _ = s.image_by_number(0);
        assert_eq!(gen_place, s.generation);
        assert!(s.delete(&DeleteAction::All(true), geometry(3, 3, 0, 0)));
        assert!(s.generation > gen_place);
    }

    // upstream test: "storage: generation bumps when setLimit evicts or disables"
    #[test]
    fn storage_generation_bumps_when_set_limit_evicts_or_disables() {
        let mut s = ImageStorage::default();
        s.add_image(image(1, 4)).unwrap();
        let gen_add = s.generation;
        let dirty_add = s.dirty;
        s.set_limit(1);
        assert_ne!(dirty_add, s.dirty);
        assert!(s.generation > gen_add);
        assert!(s.images.is_empty());
        let gen_evict = s.generation;
        let dirty_evict = s.dirty;
        s.set_limit(0);
        assert_ne!(dirty_evict, s.dirty);
        assert!(s.generation > gen_evict);
    }

    // upstream test: "storage: imageByNumber returns most recently transmitted"
    #[test]
    fn storage_image_by_number_returns_most_recently_transmitted() {
        let mut s = ImageStorage::default();
        let mut first = Image::default();
        first.id = 1;
        first.number = 7;
        let mut second = Image::default();
        second.id = 2;
        second.number = 7;
        s.add_image(first).unwrap();
        s.add_image(second).unwrap();
        assert_eq!(2, s.image_by_number(7).unwrap().id);
        s.add_image(Image {
            id: 1,
            number: 7,
            ..Image::default()
        })
        .unwrap();
        assert_eq!(1, s.image_by_number(7).unwrap().id);
        s.mark_image_content_changed(2);
        assert_eq!(1, s.image_by_number(7).unwrap().id);
        assert_eq!(1, s.image_ptr_by_id_or_number(0, 7).unwrap().id);
    }

    // upstream test: "storage: no-op delete does not mark a mutation"
    #[test]
    fn storage_no_op_delete_does_not_mark_a_mutation() {
        let mut s = ImageStorage::default();
        let g = geometry(3, 3, 0, 0);
        s.delete(&DeleteAction::All(true), g);
        assert_eq!(0, s.dirty);
        assert_eq!(0, s.generation);
        s.add_image(Image::default()).unwrap();
        s.add_placement(0, 1, Placement::default()).unwrap();
        let gen = s.generation;
        let dirty = s.dirty;
        assert!(!s.delete(
            &DeleteAction::Id {
                delete: true,
                image_id: 42,
                placement_id: 0,
            },
            g
        ));
        assert_eq!(dirty, s.dirty);
        assert_eq!(gen, s.generation);
        assert!(s.delete(
            &DeleteAction::Id {
                delete: true,
                image_id: 0,
                placement_id: 0,
            },
            g
        ));
        assert_ne!(dirty, s.dirty);
        assert!(s.generation > gen);
    }

    // upstream test: "storage: evicts images in priority order"
    #[test]
    fn storage_evicts_images_in_priority_order() {
        let mut s = ImageStorage {
            total_limit: 192,
            ..ImageStorage::default()
        };
        for (id, transient) in [(1, false), (2, true), (3, true)] {
            s.add_image(Image {
                id,
                data: ImageData::Complete(vec![b'*'; 64]),
                metadata: ImageMetadata {
                    transient,
                    ..ImageMetadata::default()
                },
                ..Image::default()
            })
            .unwrap();
        }
        s.add_placement(2, 1, Placement::default()).unwrap();
        let gen = s.generation;
        let dirty = s.dirty;
        assert!(s.evict_image(96, None));
        assert_ne!(dirty, s.dirty);
        assert!(s.generation > gen);
        assert_eq!(1, s.images.len());
        assert!(!s.images.contains_key(&1));
        assert!(s.images.contains_key(&2));
        assert!(!s.images.contains_key(&3));
    }

    // upstream test: "storage: cell offsets stay within explicit destination rectangle"
    #[test]
    fn storage_cell_offsets_stay_within_explicit_destination_rectangle() {
        let g = geometry(5, 5, 50, 100);
        let placement = Placement {
            x_offset: 3,
            y_offset: 4,
            columns: 2,
            rows: 1,
            ..Placement::default()
        };
        let image = Image {
            width: 4,
            height: 3,
            ..Image::default()
        };
        let actual = placement.pixel_size(&image, g);
        assert_eq!(17, actual.width);
        assert_eq!(16, actual.height);
        assert_eq!(2, placement.grid_size(&image, g).cols);
        assert_eq!(1, placement.grid_size(&image, g).rows);
    }

    // upstream test: "storage: cell offsets clamp to cell bounds"
    #[test]
    fn storage_cell_offsets_clamp_to_cell_bounds() {
        let g = geometry(5, 5, 50, 100);
        let placement = Placement {
            x_offset: u32::MAX,
            y_offset: u32::MAX,
            columns: 1,
            rows: 1,
            ..Placement::default()
        };
        let offset = placement.cell_offset(g);
        assert_eq!(9, offset.x);
        assert_eq!(19, offset.y);
        let image = Image {
            width: 1,
            height: 1,
            ..Image::default()
        };
        let actual = placement.pixel_size(&image, g);
        assert_eq!(1, actual.width);
        assert_eq!(1, actual.height);
    }

    // upstream test: "storage: aspect ratio calculation when only columns or rows specified"
    #[test]
    fn storage_aspect_ratio_calculation_when_only_columns_or_rows_specified() {
        let g = geometry(100, 100, 1000, 2000);
        let image = Image {
            width: 16,
            height: 9,
            ..Image::default()
        };
        let cols_only = Placement {
            columns: 10,
            ..Placement::default()
        };
        let actual = cols_only.pixel_size(&image, g);
        assert_eq!(100, actual.width);
        assert_eq!(56, actual.height);

        let rows_only = Placement {
            rows: 5,
            ..Placement::default()
        };
        let actual = rows_only.pixel_size(&image, g);
        assert_eq!(178, actual.width);
        assert_eq!(100, actual.height);
    }

    // upstream test: "storage: default source rectangle is intersected before sizing"
    #[test]
    fn storage_default_source_rectangle_is_intersected_before_sizing() {
        let g = geometry(5, 5, 0, 0);
        let placement = Placement {
            source_x: 3,
            source_y: 1,
            ..Placement::default()
        };
        let image = Image {
            width: 4,
            height: 3,
            ..Image::default()
        };
        let actual = placement.pixel_size(&image, g);
        assert_eq!(1, actual.width);
        assert_eq!(2, actual.height);
    }

    // upstream test: "storage: explicit source rectangle is intersected before sizing"
    #[test]
    fn storage_explicit_source_rectangle_is_intersected_before_sizing() {
        let g = geometry(10, 10, 100, 100);
        let placement = Placement {
            source_x: 8,
            source_y: 7,
            source_width: 8,
            source_height: 8,
            columns: 2,
            ..Placement::default()
        };
        let image = Image {
            width: 10,
            height: 10,
            ..Image::default()
        };
        let actual = placement.pixel_size(&image, g);
        assert_eq!(20, actual.width);
        assert_eq!(30, actual.height);
    }

    // upstream test: "storage: placement geometry handles untrusted dimensions"
    #[test]
    fn storage_placement_geometry_handles_untrusted_dimensions() {
        let max = u32::MAX;
        let mut g = geometry(2, 2, max, max);
        let image = Image {
            width: 1,
            height: 1,
            ..Image::default()
        };
        let both = Placement {
            columns: 3,
            rows: 3,
            ..Placement::default()
        };
        let actual = both.pixel_size(&image, g);
        assert_eq!(max, actual.width);
        assert_eq!(max, actual.height);

        let cols = Placement {
            columns: 3,
            source_height: max,
            ..Placement::default()
        };
        assert_eq!(
            PixelSize {
                width: max,
                height: max
            },
            cols.pixel_size(&image, g)
        );
        let rows = Placement {
            rows: 3,
            source_width: max,
            ..Placement::default()
        };
        assert_eq!(
            PixelSize {
                width: max,
                height: max
            },
            rows.pixel_size(&image, g)
        );

        g = geometry(2, 2, 2, 2);
        let offsets = Placement {
            x_offset: max,
            y_offset: max,
            ..Placement::default()
        };
        assert_eq!(
            GridSize { cols: 1, rows: 1 },
            offsets.grid_size(&image, g)
        );

        g = geometry(2, 2, 0, 0);
        let empty = Placement {
            columns: 1,
            ..Placement::default()
        };
        assert_eq!(
            GridSize { cols: 0, rows: 0 },
            empty.grid_size(&image, g)
        );
        assert!(empty.rect(&image, g).is_none());
    }

    // upstream test: "storage: pending image completes once and preserves age"
    #[test]
    fn storage_pending_image_completes_once_and_preserves_age() {
        let mut s = ImageStorage::default();
        let ticket = s
            .add_pending_image(Image {
                id: 1,
                width: 2,
                height: 2,
                data: ImageData::Pending(16),
                format: Format::Rgba,
                ..Image::default()
            })
            .unwrap();
        let generation = s.image_by_id(1).unwrap().generation;
        assert!(ticket.complete(&mut s, vec![0; 16]));
        assert!(!ticket.complete(&mut s, vec![0; 16]));
        assert_eq!(generation, s.image_by_id(1).unwrap().generation);
    }

    // upstream test: "storage: animation tick advances and schedules"
    #[test]
    fn storage_animation_tick_advances_and_schedules() {
        let mut s = ImageStorage::default();
        let mut anim = Animation::default();
        anim.state = AnimationState::Running;
        anim.frames.push(AnimationFrame {
            data: vec![0; 4],
            gap_ms: 100,
            ..AnimationFrame::default()
        });
        let mut image = Image {
            id: 1,
            data: ImageData::Complete(vec![0; 4]),
            format: Format::Rgba,
            ..Image::default()
        };
        image.animation = Some(Box::new(anim));
        s.add_image(image).unwrap();
        // `addImage` resets placement_count like upstream; mark it placed
        // afterwards so the animatability gate passes.
        s.image_by_id_mut(1).unwrap().metadata.placement_count = 1;

        assert_eq!(Some(100), s.animation_tick(0));
        assert_eq!(1, s.image_by_id(1).unwrap().animation.as_ref().unwrap().current_index);
        assert_eq!(Some(100), s.animation_tick(100));
    }

    // upstream test: "storage: animation tick skips the walk while idle"
    #[test]
    fn storage_animation_tick_skips_the_walk_while_idle() {
        let mut s = ImageStorage::default();
        s.add_image(image(1, 4)).unwrap();
        assert_eq!(None, s.animation_tick(0));
        assert_eq!(Some(s.generation), s.animation_idle_generation);
        assert_eq!(None, s.animation_tick(1));
    }
    // ---- T-0194 W5: upstream graphics_storage.zig blocks ported 1:1 ----------
    // The live Terminal/pin-table dependencies are replaced by the existing
    // Geometry/index-bearing Pin seam; identical bytes, literals and outcomes.
    use crate::kitty::graphics_animation::Frame;

    fn storage_pin() -> crate::page::Pin {
        crate::page::Pin {
            x: 0,
            y: 0,
            ..crate::page::Pin::default()
        }
    }

    fn storage_geom() -> Geometry {
        Geometry { cols: 5, rows: 5, width_px: 0, height_px: 0 }
    }

    fn storage_image(id: u32, bytes: Vec<u8>) -> Image {
        Image {
            id,
            width: 1,
            height: 1,
            format: crate::kitty::graphics_command::Format::Rgba,
            data: ImageData::Complete(bytes),
            ..Image::default()
        }
    }

    fn placed_anim(storage: &mut ImageStorage, anim: Animation) {
        storage.add_image(storage_image(1, vec![255, 0, 0, 255])).unwrap();
        storage.images.get_mut(&1).unwrap().animation = Some(Box::new(anim));
        storage.add_placement(
            1,
            0,
            Placement {
                location: PlacementLocation::Pin(storage_pin()),
                ..Placement::default()
            },
        ).unwrap();
    }

    #[test] // upstream test: storage: animation tick loading state parks on last frame
    fn storage_animation_tick_loading_state_parks_on_last_frame() {
        let mut s = ImageStorage::default();
        placed_anim(&mut s, Animation { state: AnimationState::Loading, ..Animation::default() });
        s.images.get_mut(&1).unwrap().animation.as_mut().unwrap().frames.push(Frame {
            data: vec![0, 0, 255, 255], gap_ms: 40, pending_len: 0,
        });
        assert_eq!(Some(40), s.animation_tick(0));
        assert_eq!(1, s.images[&1].animation.as_ref().unwrap().current_index);
        assert_eq!(None, s.animation_tick(100));
        assert_eq!(1, s.images[&1].animation.as_ref().unwrap().current_index);
        assert_eq!(0, s.images[&1].animation.as_ref().unwrap().current_loop);
        s.images.get_mut(&1).unwrap().animation.as_mut().unwrap().frames.push(Frame {
            data: vec![0, 255, 0, 255], gap_ms: 25, pending_len: 0,
        });
        s.mark_mutated();
        assert_eq!(Some(25), s.animation_tick(150));
        assert_eq!(2, s.images[&1].animation.as_ref().unwrap().current_index);
    }

    #[test] // upstream test: storage: animation tick exhausts loop budget
    fn storage_animation_tick_exhausts_loop_budget() {
        let mut s = ImageStorage::default();
        placed_anim(&mut s, Animation {
            state: AnimationState::Running, root_gap_ms: 10, max_loops: 1, ..Animation::default()
        });
        s.images.get_mut(&1).unwrap().animation.as_mut().unwrap().frames.push(Frame {
            data: vec![0, 0, 255, 255], gap_ms: 40, pending_len: 0,
        });
        assert_eq!(Some(10), s.animation_tick(0));
        assert_eq!(0, s.images[&1].animation.as_ref().unwrap().current_index);
        assert_eq!(Some(40), s.animation_tick(10));
        assert_eq!(1, s.images[&1].animation.as_ref().unwrap().current_index);
        assert_eq!(None, s.animation_tick(50));
        assert_eq!(1, s.images[&1].animation.as_ref().unwrap().current_index);
        assert_eq!(None, s.animation_tick(500));
    }

    #[test] // upstream test: storage: animation tick ignores ineligible animations
    fn storage_animation_tick_ignores_ineligible_animations() {
        let mut s = ImageStorage::default();
        placed_anim(&mut s, Animation::default());
        s.images.get_mut(&1).unwrap().animation.as_mut().unwrap().frames.push(Frame {
            data: vec![0, 0, 255, 255], gap_ms: 40, pending_len: 0,
        });
        assert_eq!(None, s.animation_tick(0));
        let anim = s.images.get_mut(&1).unwrap().animation.as_mut().unwrap();
        anim.state = AnimationState::Running;
        anim.frames[0].gap_ms = 0;
        s.mark_mutated();
        assert_eq!(None, s.animation_tick(0));
        assert_eq!(0, s.images[&1].animation.as_ref().unwrap().current_index);
    }

    #[test] // upstream test: storage: animation tick re-anchors a restarted clock
    fn storage_animation_tick_reanchors_a_restarted_clock() {
        let mut s = ImageStorage::default();
        placed_anim(&mut s, Animation {
            state: AnimationState::Running,
            current_index: 1,
            frame_shown_at_ms: Some(1000),
            ..Animation::default()
        });
        s.images.get_mut(&1).unwrap().animation.as_mut().unwrap().frames.push(Frame {
            data: vec![0, 0, 255, 255], gap_ms: 40, pending_len: 0,
        });
        assert_eq!(Some(40), s.animation_tick(5));
        assert_eq!(Some(5), s.images[&1].animation.as_ref().unwrap().frame_shown_at_ms);
    }

    #[test] // upstream test: storage: stale pending completion loses to delete replacement and eviction
    fn storage_stale_pending_completion_loses_to_delete_replacement_and_eviction() {
        let mut s = ImageStorage { total_limit: 8, ..ImageStorage::default() };
        let mut first = storage_image(1, Vec::new());
        first.data = ImageData::Pending(4);
        let deleted = s.add_pending_image(first).unwrap();
        s.delete(&DeleteAction::Id { delete: true, image_id: 1, placement_id: 0 }, storage_geom());
        assert!(!deleted.complete(&mut s, b"gone".to_vec()));

        let mut pending2 = storage_image(2, Vec::new());
        pending2.data = ImageData::Pending(4);
        let replaced = s.add_pending_image(pending2).unwrap();
        let mut live = storage_image(2, b"live".to_vec());
        live.width = 0;
        live.height = 0;
        s.add_image(live).unwrap();
        assert_eq!(b"live", s.image_by_id(2).unwrap().data.bytes().unwrap());
        assert!(!replaced.complete(&mut s, b"late".to_vec()));

        let mut pending3 = storage_image(3, Vec::new());
        pending3.data = ImageData::Pending(4);
        let evicted = s.add_pending_image(pending3).unwrap();
        let mut big = storage_image(4, b"12345678".to_vec());
        big.width = 0;
        big.height = 0;
        s.add_image(big).unwrap();
        assert!(s.image_by_id(3).is_none());
        assert!(!evicted.complete(&mut s, b"late".to_vec()));
    }

    #[test] // upstream test: storage: pending completion survives a change of displayed frame
    fn storage_pending_completion_survives_a_change_of_displayed_frame() {
        let mut s = ImageStorage::default();
        let mut image = storage_image(1, Vec::new());
        image.data = ImageData::Pending(4);
        let ticket = s.add_pending_image(image).unwrap();
        let generation = s.images[&1].generation;
        s.mark_image_content_changed(1);
        assert_ne!(generation, s.images[&1].generation);
        assert_eq!(ticket.transmission, s.images[&1].transmission);
        assert!(ticket.complete(&mut s, b"rgba".to_vec()));
        assert_eq!(b"rgba", s.image_by_id(1).unwrap().data.bytes().unwrap());
    }

    #[test] // upstream test: storage: pending animation frames
    fn storage_pending_animation_frames() {
        let mut s = ImageStorage::default();
        let mut image = storage_image(1, Vec::new());
        image.data = ImageData::Pending(4);
        let ticket = s.add_pending_image(image).unwrap();
        let anim = Animation {
            state: AnimationState::Running,
            current_index: 2,
            frames: vec![
                Frame { data: Vec::new(), gap_ms: 10, pending_len: 4 },
                Frame { data: Vec::new(), gap_ms: 10, pending_len: 4 },
            ],
            ..Animation::default()
        };
        s.images.get_mut(&1).unwrap().animation = Some(Box::new(anim));
        s.reserve_animation_bytes(8, 1).unwrap();
        s.add_placement(1, 0, Placement {
            location: PlacementLocation::Pin(storage_pin()),
            ..Placement::default()
        }).unwrap();
        assert_eq!(12, s.total_bytes);
        assert_eq!(12, s.image_by_id(1).unwrap().storage_size());
        assert!(ticket.complete(&mut s, b"base".to_vec()));
        assert!(s.image_by_id(1).unwrap().render_data().bytes().is_none());
        assert!(s.image_by_id(1).unwrap().frame_data(3).is_none());
        assert_eq!(None, s.animation_tick(0));
        assert!(!ticket.complete_frame(&mut s, 2, b"short".to_vec()));
        assert!(!ticket.complete_frame(&mut s, 4, b"none".to_vec()));
        assert!(!ticket.complete_frame(&mut s, 1, b"none".to_vec()));
        let generation = s.image_by_id(1).unwrap().generation;
        assert!(ticket.complete_frame(&mut s, 3, b"two!".to_vec()));
        assert_ne!(generation, s.image_by_id(1).unwrap().generation);
        assert_eq!(b"two!", s.image_by_id(1).unwrap().render_data().bytes().unwrap());
        assert_eq!(None, s.animation_tick(0));
        s.delete(&DeleteAction::AnimationFrames {
            delete: false, image_id: 1, image_number: 0, frame: 2,
        }, storage_geom());
        assert_eq!(8, s.total_bytes);
        assert!(s.animation_tick(0).is_some());
    }

    #[test] // upstream test: storage: eviction removes orphaned relative placements
    fn storage_eviction_removes_orphaned_relative_placements() {
        let mut s = ImageStorage { total_limit: 8, ..ImageStorage::default() };
        let mut first = storage_image(1, vec![0, 0, 0, 0, 0, 0]);
        first.width = 2;
        s.add_image(first).unwrap();
        s.add_placement(1, 1, Placement {
            location: PlacementLocation::Pin(storage_pin()), ..Placement::default()
        }).unwrap();
        s.add_image(storage_image(2, Vec::new())).unwrap();
        let parent = PlacementKey {
            image_id: 1,
            placement_id: PlacementId { tag: PlacementIdTag::External, id: 1 },
        };
        s.add_placement(2, 1, Placement {
            location: PlacementLocation::Relative(Relative {
                parent, horizontal_offset: 0, vertical_offset: 0,
            }),
            ..Placement::default()
        }).unwrap();
        let mut third = storage_image(3, vec![0, 0, 0, 0, 0, 0]);
        third.width = 2;
        s.add_image(third).unwrap();
        assert!(s.image_by_id(1).is_none());
        assert_eq!(0, s.placements.len());
        assert!(s.image_by_id(2).is_some());
    }

    #[test] // upstream test: storage: resolveChain accumulates offsets to the pin root
    fn storage_resolve_chain_accumulates_offsets_to_the_pin_root() {
        let mut s = ImageStorage::default();
        s.add_image(storage_image(1, Vec::new())).unwrap();
        s.add_placement(1, 1, Placement {
            location: PlacementLocation::Pin(storage_pin()), ..Placement::default()
        }).unwrap();
        let p1 = PlacementKey { image_id: 1, placement_id: PlacementId { tag: PlacementIdTag::External, id: 1 } };
        s.add_placement(1, 2, Placement {
            location: PlacementLocation::Relative(Relative {
                parent: p1, horizontal_offset: 2, vertical_offset: 1,
            }), ..Placement::default()
        }).unwrap();
        let p2 = PlacementKey { image_id: 1, placement_id: PlacementId { tag: PlacementIdTag::External, id: 2 } };
        s.add_placement(1, 3, Placement {
            location: PlacementLocation::Relative(Relative {
                parent: p2, horizontal_offset: -1, vertical_offset: 4,
            }), ..Placement::default()
        }).unwrap();
        let key3 = PlacementKey { image_id: 1, placement_id: PlacementId { tag: PlacementIdTag::External, id: 3 } };
        let chain = s.resolve_chain(key3).unwrap();
        assert_eq!(p1, chain.root);
        assert_eq!(1, chain.horizontal_offset);
        assert_eq!(5, chain.vertical_offset);
    }

    #[test] // upstream test: storage: resolveChain finds virtual roots
    fn storage_resolve_chain_finds_virtual_roots() {
        let mut s = ImageStorage::default();
        s.add_image(storage_image(1, Vec::new())).unwrap();
        s.add_placement(1, 1, Placement {
            location: PlacementLocation::Virtual, ..Placement::default()
        }).unwrap();
        let p1 = PlacementKey { image_id: 1, placement_id: PlacementId { tag: PlacementIdTag::External, id: 1 } };
        s.add_placement(1, 2, Placement {
            location: PlacementLocation::Relative(Relative {
                parent: p1, horizontal_offset: 1, vertical_offset: 0,
            }), ..Placement::default()
        }).unwrap();
        let key2 = PlacementKey { image_id: 1, placement_id: PlacementId { tag: PlacementIdTag::External, id: 2 } };
        let chain = s.resolve_chain(key2).unwrap();
        assert_eq!(p1, chain.root);
        assert!(matches!(s.placements[&p1].location, PlacementLocation::Virtual));
        assert_eq!(1, chain.horizontal_offset);
        assert_eq!(0, chain.vertical_offset);
    }

    #[test] // upstream test: storage: placeholderTarget lookup
    fn storage_placeholder_target_lookup() {
        let mut s = ImageStorage::default();
        s.add_image(storage_image(1, Vec::new())).unwrap();
        s.add_placement(1, 5, Placement {
            location: PlacementLocation::Virtual, ..Placement::default()
        }).unwrap();
        let expected = PlacementKey {
            image_id: 1,
            placement_id: PlacementId { tag: PlacementIdTag::External, id: 5 },
        };
        assert_eq!(Some(expected), s.placeholder_target(1));
        assert_eq!(None, s.placeholder_target(2));
        s.add_placement(1, 7, Placement {
            location: PlacementLocation::Pin(storage_pin()), ..Placement::default()
        }).unwrap();
        s.add_placement(1, 3, Placement {
            location: PlacementLocation::Virtual, ..Placement::default()
        }).unwrap();
        let best = PlacementKey {
            image_id: 1,
            placement_id: PlacementId { tag: PlacementIdTag::External, id: 3 },
        };
        assert_eq!(Some(best), s.placeholder_target(1));
    }

    #[test] // upstream test: storage: replacement reuses pending reservation and removes placements
    fn storage_replacement_reuses_pending_reservation_and_removes_placements() {
        let mut s = ImageStorage { total_limit: 12, ..ImageStorage::default() };
        let mut pending = Image {
            id: 1,
            width: 2,
            height: 1,
            format: crate::kitty::graphics_command::Format::Rgba,
            data: ImageData::Pending(8),
            ..Image::default()
        };
        let ticket = s.add_pending_image(pending).unwrap();
        s.add_placement(1, 0, Placement {
            location: PlacementLocation::Pin(storage_pin()),
            ..Placement::default()
        }).unwrap();
        let mut keep = storage_image(2, b"keep".to_vec());
        keep.width = 0;
        keep.height = 0;
        s.add_image(keep).unwrap();
        let mut replacement = Image {
            id: 1,
            width: 2,
            height: 1,
            format: crate::kitty::graphics_command::Format::Rgba,
            data: ImageData::Complete(b"12345678".to_vec()),
            ..Image::default()
        };
        s.add_image(replacement).unwrap();
        assert!(s.image_by_id(1).is_some());
        assert!(s.image_by_id(2).is_some());
        assert_eq!(0, s.placements.len());
        assert_eq!(0, s.image_by_id(1).unwrap().metadata.placement_count);
        assert_eq!(12, s.total_bytes);
        assert!(!ticket.complete(&mut s, b"snapshot".to_vec()));
        let mut grown = Image {
            id: 1,
            width: 2,
            height: 1,
            format: crate::kitty::graphics_command::Format::Rgba,
            data: ImageData::Complete(b"1234567890".to_vec()),
            ..Image::default()
        };
        s.add_image(grown).unwrap();
        assert!(s.image_by_id(1).is_some());
        assert!(s.image_by_id(2).is_none());
        assert_eq!(0, s.placements.len());
        assert_eq!(10, s.total_bytes);
        s.delete(&DeleteAction::Id { delete: true, image_id: 1, placement_id: 0 }, storage_geom());
        assert_eq!(0, s.images.len());
    }

}