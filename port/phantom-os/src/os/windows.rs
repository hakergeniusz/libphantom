// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/os/windows.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Windows NT constants and type aliases. Deferred on Linux (Windows-only API).

#![allow(dead_code)]

pub const MAX_PATH: usize = 260;
pub const INVALID_HANDLE_VALUE: isize = -1;
pub const FALSE: i32 = 0;
pub const TRUE: i32 = 1;
pub const INFINITE: u32 = 0xffff_ffff;
pub const ERROR_SUCCESS: u32 = 0;
pub const STARTF_USESTDHANDLES: u32 = 0x00000100;
pub const CREATE_UNICODE_ENVIRONMENT: u32 = 0x00000400;
pub const EXTENDED_STARTUPINFO_PRESENT: u32 = 0x00080000;
pub const FILE_ATTRIBUTE_NORMAL: u32 = 0x80;
pub const FILE_FLAG_FIRST_PIPE_INSTANCE: u32 = 0x00080000;
pub const FILE_FLAG_OVERLAPPED: u32 = 0x40000000;
pub const FILE_NAME_NORMALIZED: u32 = 0x0;
pub const FILE_NON_DIRECTORY_FILE: u32 = 0x00000040;
pub const FILE_OPEN: u32 = 0x00000001;
pub const FILE_OPEN_REPARSE_POINT: u32 = 0x00200000;
pub const FILE_SHARE_DELETE: u32 = 0x00000004;
pub const FILE_SHARE_READ: u32 = 0x00000001;
pub const FILE_SHARE_WRITE: u32 = 0x00000002;
pub const FILE_SYNCHRONOUS_IO_NONALERT: u32 = 0x00000020;
pub const GENERIC_READ: u32 = 0x8000_0000;
pub const HANDLE_FLAG_INHERIT: u32 = 0x00000001;
pub const MEM_COMMIT: u32 = 0x1000;
pub const MEM_RELEASE: u32 = 0x8000;
pub const MEM_RESERVE: u32 = 0x2000;
pub const OPEN_EXISTING: u32 = 3;
pub const PAGE_READWRITE: u32 = 0x04;
pub const PIPE_ACCESS_OUTBOUND: u32 = 0x00000002;
pub const PIPE_TYPE_BYTE: u32 = 0x00000000;
pub const S_OK: i32 = 0;
pub const SYNCHRONIZE: u32 = 0x0010_0000;
pub const VOLUME_NAME_DOS: u32 = 0x0;
pub const WAIT_FAILED: u32 = 0xffff_ffff;

pub type HANDLE = *mut std::ffi::c_void;
pub type HINSTANCE = *mut std::ffi::c_void;
pub type HPCON = *mut std::ffi::c_void;
pub type DWORD = u32;
pub type DWORD_PTR = usize;
pub type BOOL = i32;
pub type LONG = i32;
pub type LPVOID = *mut std::ffi::c_void;
pub type LPWSTR = *mut u16;
pub type LPCWSTR = *const u16;
pub type NTSTATUS = i32;
pub type HRESULT = i32;
pub type SIZE_T = usize;
pub type UINT = u32;
pub type ULONG = u32;
pub type ULONG_PTR = usize;

#[repr(C)]
pub struct COORD {
    pub x: i16,
    pub y: i16,
}

#[repr(C)]
pub struct IO_STATUS_BLOCK {
    pub anonymous: [usize; 2],
}

#[repr(C)]
pub struct LARGE_INTEGER {
    pub low: u32,
    pub high: i32,
}

#[repr(C)]
pub struct OVERLAPPED {
    pub internal: usize,
    pub internal_high: usize,
    pub offset: DWORD,
    pub offset_high: DWORD,
    pub h_event: HANDLE,
}

#[repr(C)]
pub struct PROCESS_INFORMATION {
    pub process: HANDLE,
    pub thread: HANDLE,
    pub process_id: DWORD,
    pub thread_id: DWORD,
}

#[repr(C)]
pub struct STARTUPINFOW {
    pub cb: DWORD,
    pub reserved: LPWSTR,
    pub desktop: LPWSTR,
    pub title: LPWSTR,
    pub x: DWORD,
    pub y: DWORD,
    pub x_size: DWORD,
    pub y_size: DWORD,
    pub x_count_chars: DWORD,
    pub y_count_chars: DWORD,
    pub fill_attribute: DWORD,
    pub flags: DWORD,
    pub show_window: u16,
    pub lp_reserved: u16,
    pub reserved2: *mut u8,
    pub cb_reserved2: DWORD,
    pub std_input: HANDLE,
    pub std_output: HANDLE,
    pub std_error: HANDLE,
}

#[repr(C)]
pub struct STARTUPINFOEX {
    pub startup_info: STARTUPINFOW,
    pub attribute_list: *mut std::ffi::c_void,
}
