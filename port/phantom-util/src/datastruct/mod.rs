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

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: <anonymous test block> (datastruct/main.zig:21-25).
    // `std.testing.refAllDecls(@This())` has no Rust equivalent; naming the
    // public items in a test module is the idiom-guide (D11 section 8) mapping.
    #[test]
    fn datastruct_main_ref_all_decls() {
        let _ = std::any::type_name::<blocking_queue::BlockingQueue<u8, 1>>();
        let _ = std::any::type_name::<cache_table::CacheTable<u8, u8, cache_table_tests::Ctx, 2, 2>>();
        let _ = std::any::type_name::<circ_buf::CircBuf<u8>>();
        let _ = std::any::type_name::<comptime_int_set::ComptimeIntSet<u8, 1>>();
        let _ = std::any::type_name::<intrusive_linked_list::DoublyLinkedList<u8>>();
        let _ = std::any::type_name::<limited_allocator::LimitedAllocator>();
        let _ = std::any::type_name::<message_data::MessageData<u8, 4>>();
        let _ = std::any::type_name::<segmented_list::SegmentedList<u8, 1>>();
        let _ = std::any::type_name::<split_tree::SplitTree<u8>>();
        let _ = std::any::type_name::<untouched_pool::UntouchedPool<u8>>();
        let _ = std::any::type_name::<wasm_page_pool::WasmPagePool>();
        let _ = comparison::deepEqual(&0u8, &0u8);
    }

    // Minimal Context impl used only to name the CacheTable type above.
    mod cache_table_tests {
        use super::cache_table::Context;
        pub struct Ctx;
        impl Context<u8> for Ctx {
            fn hash(&self, key: &u8) -> u64 { *key as u64 }
            fn eql(&self, a: &u8, b: &u8) -> bool { a == b }
        }
    }
}
