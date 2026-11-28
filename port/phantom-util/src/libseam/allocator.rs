// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/lib/allocator.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! C ABI allocator vtable (`pub const VTable`, `pub const Allocator`).

pub type AllocFn = unsafe extern "C" fn(*mut std::ffi::c_void, usize, u8, usize) -> *mut std::ffi::c_void;
pub type ResizeFn = unsafe extern "C" fn(*mut std::ffi::c_void, *mut std::ffi::c_void, usize, u8, usize, usize) -> bool;
pub type RemapFn = unsafe extern "C" fn(*mut std::ffi::c_void, *mut std::ffi::c_void, usize, u8, usize, usize) -> *mut std::ffi::c_void;
pub type FreeFn = unsafe extern "C" fn(*mut std::ffi::c_void, *mut std::ffi::c_void, usize, u8, usize);

#[repr(C)]
pub struct VTable {
    pub alloc: AllocFn,
    pub resize: ResizeFn,
    pub remap: RemapFn,
    pub free: FreeFn,
}

#[repr(C)]
pub struct Allocator {
    pub ptr: *mut std::ffi::c_void,
    pub vtable: &'static VTable,
}

pub const max_alignment: u16 = 16;
