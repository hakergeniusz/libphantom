// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/datastruct/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Facade for upstream `src/datastruct/main.zig`.

pub mod blocking_queue;
pub mod cache_table;
pub mod circ_buf;
pub mod comparison;
pub mod comptime_int_set;
pub mod intrusive_linked_list;
pub mod limited_allocator;
pub mod message_data;
pub mod segmented_list;
pub mod split_tree;
pub mod untouched_pool;
pub mod wasm_page_pool;
