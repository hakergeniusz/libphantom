// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/datastruct/intrusive_linked_list.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! `pub fn DoublyLinkedList(comptime T: type) type`.

pub struct Node<T> {
    pub value: T,
    pub prev: Option<Box<Node<T>>>,
    pub next: Option<Box<Node<T>>>,
}

pub struct DoublyLinkedList<T> {
    pub first: Option<Box<Node<T>>>,
    pub last: Option<Box<Node<T>>>,
    pub len: usize,
}

impl<T> DoublyLinkedList<T> {
    pub fn init() -> Self {
        todo!()
    }
    pub fn append(&mut self, value: T) -> &mut Node<T> {
        todo!()
    }
    pub fn remove(&mut self, node: &mut Node<T>) {
        todo!()
    }
}
