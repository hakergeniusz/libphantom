// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/datastruct/intrusive_linked_list.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Intrusive doubly-linked list ported from
//! upstream/src/datastruct/intrusive_linked_list.zig. Upstream links raw
//! pointers held by the caller; safe Rust uses `Rc<RefCell<Node>>` for the
//! links and `Weak` for `prev` to avoid cycles. Node mutation and traversal
//! order are otherwise identical to the Zig source.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

pub type NodeRef<T> = Rc<RefCell<Node<T>>>;
pub type WeakNode<T> = Weak<RefCell<Node<T>>>;

/// An intrusive node: `T` supplies the `next`/`prev` links upstream; here the
/// links live on this wrapper node, with `prev` weak to break the cycle.
pub struct Node<T> {
    pub value: T,
    pub prev: Option<WeakNode<T>>,
    pub next: Option<NodeRef<T>>,
}

impl<T> Node<T> {
    pub fn new(value: T) -> NodeRef<T> {
        Rc::new(RefCell::new(Node { value, prev: None, next: None }))
    }
}

pub struct DoublyLinkedList<T> {
    pub first: Option<NodeRef<T>>,
    pub last: Option<WeakNode<T>>,
}

impl<T> DoublyLinkedList<T> {
    pub fn init() -> Self {
        DoublyLinkedList { first: None, last: None }
    }

    /// Insert `new_node` after `node`.
    pub fn insertAfter(&mut self, node: &NodeRef<T>, new_node: &NodeRef<T>) {
        {
            let mut new = new_node.borrow_mut();
            new.prev = Some(Rc::downgrade(node));
            if let Some(next_node) = node.borrow().next.clone() {
                new.next = Some(next_node.clone());
                next_node.borrow_mut().prev = Some(Rc::downgrade(new_node));
            } else {
                new.next = None;
                self.last = Some(Rc::downgrade(new_node));
            }
        }
        node.borrow_mut().next = Some(new_node.clone());
    }

    /// Insert `new_node` before `node`.
    pub fn insertBefore(&mut self, node: &NodeRef<T>, new_node: &NodeRef<T>) {
        {
            let mut new = new_node.borrow_mut();
            new.next = Some(node.clone());
            if let Some(prev_node) = node.borrow().prev.as_ref().and_then(|p| p.upgrade()) {
                new.prev = Some(Rc::downgrade(&prev_node));
                prev_node.borrow_mut().next = Some(new_node.clone());
            } else {
                new.prev = None;
                self.first = Some(new_node.clone());
            }
        }
        node.borrow_mut().prev = Some(Rc::downgrade(new_node));
    }

    /// Insert `new_node` at the end.
    pub fn append(&mut self, new_node: &NodeRef<T>) {
        if let Some(last) = self.last.as_ref().and_then(|l| l.upgrade()) {
            self.insertAfter(&last, new_node);
        } else {
            self.prepend(new_node);
        }
    }

    /// Insert `new_node` at the beginning.
    pub fn prepend(&mut self, new_node: &NodeRef<T>) {
        if let Some(first) = self.first.clone() {
            self.insertBefore(&first, new_node);
        } else {
            self.first = Some(new_node.clone());
            self.last = Some(Rc::downgrade(new_node));
            let mut new = new_node.borrow_mut();
            new.prev = None;
            new.next = None;
        }
    }

    /// Remove `node` from the list.
    pub fn remove(&mut self, node: &NodeRef<T>) {
        let (prev, next) = {
            let n = node.borrow();
            (n.prev.as_ref().and_then(|p| p.upgrade()), n.next.clone())
        };
        if let Some(prev_node) = prev.as_ref() {
            prev_node.borrow_mut().next = next.clone();
        } else {
            self.first = next.clone();
        }
        if let Some(next_node) = next {
            next_node.borrow_mut().prev = prev.as_ref().map(|p| Rc::downgrade(p));
        } else {
            // Removing the last node: it is now its predecessor (or none).
            self.last = prev.as_ref().map(|p| Rc::downgrade(p));
        }
    }

    /// Remove and return the last node.
    pub fn pop(&mut self) -> Option<NodeRef<T>> {
        let last = self.last.as_ref().and_then(|l| l.upgrade())?;
        self.remove(&last);
        Some(last)
    }

    /// Remove and return the first node.
    pub fn popFirst(&mut self) -> Option<NodeRef<T>> {
        let first = self.first.clone()?;
        self.remove(&first);
        Some(first)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "basic DoublyLinkedList test"
    #[test]
    fn basic_DoublyLinkedList_test() {
        let mut list = DoublyLinkedList::<u32>::init();

        let one = Node::new(1);
        let two = Node::new(2);
        let three = Node::new(3);
        let four = Node::new(4);
        let five = Node::new(5);

        list.append(&two); // {2}
        list.append(&five); // {2, 5}
        list.prepend(&one); // {1, 2, 5}
        list.insertBefore(&five, &four); // {1, 2, 4, 5}
        list.insertAfter(&two, &three); // {1, 2, 3, 4, 5}

        // Traverse forwards.
        {
            let mut it = list.first.clone();
            let mut index = 1;
            while let Some(node) = it {
                assert_eq!(node.borrow().value, index);
                index += 1;
                it = node.borrow().next.clone();
            }
        }

        // Traverse backwards.
        {
            let mut it = list.last.as_ref().and_then(|l| l.upgrade());
            let mut index = 1;
            while let Some(node) = it {
                assert_eq!(node.borrow().value, 6 - index);
                index += 1;
                it = node.borrow().prev.as_ref().and_then(|p| p.upgrade());
            }
        }

        list.popFirst(); // {2, 3, 4, 5}
        list.pop(); // {2, 3, 4}
        list.remove(&three); // {2, 4}

        assert_eq!(list.first.as_ref().unwrap().borrow().value, 2);
        assert_eq!(
            list.last.as_ref().and_then(|l| l.upgrade()).unwrap().borrow().value,
            4
        );
    }
}
