// SPDX-License-Identifier: MIT
// Upstream: src/terminal/size.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Offset-based page structures. Mirrors upstream `src/terminal/size.zig`.

/// The maximum size of a page in bytes. We use a u32 here because 4 GB is a
/// reasonable upper bound and everything else is derived from this.
pub const max_page_size: u32 = u32::MAX;

/// The int type that can contain the maximum memory offset in bytes.
pub type OffsetInt = u32;

/// Total number of cells that are possible in each dimension (row/col).
pub type CellCountInt = u16;
/// Total number of styles that are possible in a page.
pub type StyleCountInt = CellCountInt;
/// Total number of hyperlinks that are possible in a page.
pub type HyperlinkCountInt = CellCountInt;
/// Total bytes of grapheme data.
pub type GraphemeBytesInt = u32;
/// Total bytes of string data.
pub type StringBytesInt = u32;

/// The offset from the base address of the page to the start of some data.
#[derive(Debug, Clone, Copy)]
pub struct Offset<T> {
    pub offset: OffsetInt,
    _marker: core::marker::PhantomData<T>,
}

impl<T> Offset<T> {
    /// Returns a pointer to the start of the data, properly typed.
    ///
    /// # Safety
    /// `base` must be a pointer to the true base of an allocation that
    /// contains `self.offset` bytes followed by a valid `T`.
    pub unsafe fn ptr(self, base: *const u8) -> *mut T {
        let addr = base as usize + self.offset as usize;
        debug_assert_eq!(addr % core::mem::align_of::<T>(), 0);
        addr as *mut T
    }
}

/// A slice of type T that stores via a base offset and len.
#[derive(Debug, Clone, Copy)]
pub struct OffsetSlice<T> {
    pub offset: Offset<T>,
    pub len: usize,
}

impl<T> OffsetSlice<T> {
    /// Returns a slice for the data, properly typed.
    ///
    /// # Safety
    /// The same base/allocation contract as [`Offset::ptr`] applies, and
    /// `len` elements must be initialized.
    pub unsafe fn slice<'a>(self, base: *const u8) -> &'a [T] {
        core::slice::from_raw_parts(self.offset.ptr(base), self.len)
    }
}

/// Represents a buffer that is offset from some base pointer.
#[derive(Debug, Clone, Copy)]
pub struct OffsetBuf {
    pub base: *mut u8,
    pub offset: usize,
}

impl OffsetBuf {
    /// Initialize a zero-offset buffer from a base.
    pub fn init(base: *mut u8) -> OffsetBuf {
        Self::init_offset(base, 0)
    }

    /// Initialize from some base pointer and offset.
    pub fn init_offset(base: *mut u8, offset: usize) -> OffsetBuf {
        OffsetBuf { base, offset }
    }

    /// The base address for the start of the data for the user.
    pub fn start(self) -> *mut u8 {
        unsafe { self.base.add(self.offset) }
    }

    /// Returns an Offset calculation for some child member of your struct.
    pub fn member<T>(self, len: usize) -> Offset<T> {
        Offset {
            offset: (self.offset + len) as OffsetInt,
            _marker: core::marker::PhantomData,
        }
    }

    /// Add an offset to the current offset.
    pub fn add(self, offset: usize) -> OffsetBuf {
        OffsetBuf {
            base: self.base,
            offset: self.offset + offset,
        }
    }

    /// Rebase the offset to have a zero offset by rebasing onto start.
    pub fn rebase(self, offset: usize) -> OffsetBuf {
        OffsetBuf {
            base: unsafe { self.start().add(offset) },
            offset: 0,
        }
    }
}

/// Get the offset for a given type from some base pointer to the actual
/// pointer to the type.
pub fn getOffset<T>(base: *const T, ptr: *const T) -> Offset<T> {
    let offset = ptr as usize - base as usize;
    Offset {
        offset: offset as OffsetInt,
        _marker: core::marker::PhantomData,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "Offset"
    #[test]
    fn offset() {
        // This test is here so that if Offset changes, we can be very aware
        // of this effect and think about the implications of it.
        assert_eq!(u32::MAX, OffsetInt::MAX);
    }

    // upstream test: "Offset ptr u8"
    #[test]
    fn offset_ptr_u8() {
        let offset: Offset<u8> = Offset {
            offset: 42,
            _marker: core::marker::PhantomData,
        };
        let base_int = &offset as *const Offset<u8> as usize;
        let actual = unsafe { offset.ptr(&offset as *const Offset<u8> as *const u8) };
        assert_eq!(base_int + 42, actual as usize);
    }

    // upstream test: "Offset ptr structural"
    #[test]
    fn offset_ptr_structural() {
        #[repr(C)]
        struct Struct {
            x: u32,
            y: u32,
        }
        let offset: Offset<Struct> = Offset {
            offset: (core::mem::align_of::<Struct>() * 4) as OffsetInt,
            _marker: core::marker::PhantomData,
        };
        let addr = &offset as *const Offset<Struct> as usize;
        let base_int = (addr + core::mem::align_of::<Struct>() - 1) & !(core::mem::align_of::<Struct>() - 1);
        let base = base_int as *mut u8;
        let off = offset.offset;
        let actual = unsafe { offset.ptr(base) };
        assert_eq!(base_int + off as usize, actual as usize);
    }

    // upstream test: "getOffset bytes"
    #[test]
    fn get_offset_bytes() {
        let widgets: &[u8] = b"ABCD";
        let offset = getOffset(widgets.as_ptr(), &widgets[2]);
        assert_eq!(2 as OffsetInt, offset.offset);
    }

    // upstream test: "getOffset structs"
    #[test]
    fn get_offset_structs() {
        #[repr(C)]
        struct Widget {
            x: u32,
            y: u32,
        }
        let widgets = [
            Widget { x: 1, y: 2 },
            Widget { x: 3, y: 4 },
            Widget { x: 5, y: 6 },
            Widget { x: 7, y: 8 },
            Widget { x: 9, y: 10 },
        ];
        let offset = getOffset(widgets.as_ptr(), &widgets[2]);
        assert_eq!((core::mem::size_of::<Widget>() * 2) as OffsetInt, offset.offset);
    }
}
