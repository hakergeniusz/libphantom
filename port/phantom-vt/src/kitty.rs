// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminal/kitty.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/kitty/graphics.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/kitty/graphics_command.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/kitty/graphics_storage.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/kitty/clipboard.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/kitty/color.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/kitty/dnd.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/kitty/key.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Kitty protocol seam (T-0118).

pub mod color {
    #[derive(Debug, Clone)]
    pub struct Osc {
        pub kind: u16,
        pub data: Vec<u8>,
    }
}

pub mod clipboard {
    #[derive(Debug, Clone)]
    pub struct Command {
        pub action: String,
        pub data: String,
    }
}

pub mod dnd {
    #[derive(Debug, Clone)]
    pub struct State {
        pub active: bool,
    }
}

pub mod graphics {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Action {
        Transmit,
        TransmitDisplay,
        Display,
        Hide,
        Query,
        Animate,
        Delete,
    }

    #[derive(Debug, Clone)]
    pub struct Command {
        pub action: Action,
        pub image_id: u32,
    }

    #[derive(Debug, Clone)]
    pub struct Image {
        pub id: u32,
        pub width: u32,
        pub height: u32,
        pub data: Vec<u8>,
    }

    pub struct Storage {
        pub images: Vec<Image>,
        pub limit_bytes: usize,
    }

    impl Storage {
        pub fn init(limit_bytes: usize) -> Storage {
            todo!()
        }
        pub fn deinit(self) {
            todo!()
        }
    }

    #[derive(Debug, Clone, Copy)]
    pub struct LoadingImageLimits {
        pub direct: bool,
        pub file: bool,
    }
}

#[derive(Debug, Clone, Copy)]
pub struct KeyFlags(pub u16);

pub struct KeyFlagStack {
    pub flags: Vec<KeyFlags>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeySetMode {
    Set,
    Unset,
    Push,
    Pop,
}
