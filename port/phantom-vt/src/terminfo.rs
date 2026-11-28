// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/terminfo/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminfo/Source.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminfo/ghostty.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Terminfo parsing/encoding (A4). Data files ship verbatim in W1.

#[derive(Debug, Clone)]
pub struct Capability {
    pub name: String,
    pub value: Value,
}

#[derive(Debug, Clone)]
pub enum Value {
    Bool(bool),
    Number(i32),
    String(String),
}

pub struct Source {
    pub name: String,
    pub aliases: Vec<String>,
    pub capabilities: Vec<Capability>,
}

impl Source {
    pub fn encode(&self, writer: &mut dyn std::io::Write) -> Result<(), std::io::Error> {
        todo!()
    }
    pub fn xtgettcapMap(&self) -> Vec<(String, String)> {
        todo!()
    }
}

pub const ghostty: Source = Source {
    name: String::new(),
    aliases: Vec::new(),
    capabilities: Vec::new(),
};
pub const version: &str = "";
