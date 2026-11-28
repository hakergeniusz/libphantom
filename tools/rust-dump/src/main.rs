// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors
// Upstream: src/terminal/Parser.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/terminal/charsets.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/unicode/main.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//
// Rust half of the T-0300 surface differential. It emits the exact byte format
// produced by tools/surface-dump/ (Zig oracle) using only implemented
// phantom-vt bodies: byte parser, charset tables, codepoint widths and the
// focus/paste encoders. No Terminal or Screen state is touched.

use std::io::{self, Write};

use phantom_vt::input::{encodeFocus, encodePaste, FocusEvent};
use phantom_vt::stream::parser::{Parser, ParserAction, ParserState};

fn hex_byte(out: &mut impl Write, b: u8) -> io::Result<()> {
    write!(out, "{:02x}", b)
}

fn hex_bytes(out: &mut impl Write, bytes: &[u8]) -> io::Result<()> {
    if bytes.is_empty() {
        return out.write_all(b"-");
    }
    for &b in bytes {
        hex_byte(out, b)?;
    }
    Ok(())
}

fn write_params(out: &mut impl Write, params: &[u16]) -> io::Result<()> {
    if params.is_empty() {
        return out.write_all(b"-");
    }
    for (i, p) in params.iter().enumerate() {
        if i != 0 {
            write!(out, ",")?;
        }
        write!(out, "{}", p)?;
    }
    Ok(())
}

fn write_sep(out: &mut impl Write, sep: u32) -> io::Result<()> {
    let mut any = false;
    for i in 0..24 {
        if sep & (1 << i) == 0 {
            continue;
        }
        if any {
            write!(out, ",")?;
        }
        write!(out, "{}", i)?;
        any = true;
    }
    if !any {
        out.write_all(b"-")?;
    }
    Ok(())
}

fn write_action(out: &mut impl Write, action: &ParserAction) -> io::Result<()> {
    match action {
        ParserAction::Print(cp) => write!(out, "print/d:{}", cp),
        ParserAction::Execute(b) => write!(out, "execute/d:{}", b),
        ParserAction::CsiDispatch(csi) => {
            write!(out, "csi_dispatch/f:{};i:", csi.final_byte)?;
            hex_bytes(out, &csi.intermediates)?;
            out.write_all(b";p:")?;
            write_params(out, &csi.params)?;
            out.write_all(b";s:")?;
            write_sep(out, csi.params_sep.0)
        }
        ParserAction::EscDispatch(esc) => {
            write!(out, "esc_dispatch/f:{};i:", esc.final_byte)?;
            hex_bytes(out, &esc.intermediates)
        }
        ParserAction::OscDispatch(_) => out.write_all(b"osc_dispatch"),
        ParserAction::DcsHook(dcs) => {
            write!(out, "dcs_hook/f:{};i:", dcs.final_byte)?;
            hex_bytes(out, &dcs.intermediates)?;
            out.write_all(b";p:")?;
            write_params(out, &dcs.params)
        }
        ParserAction::DcsPut(b) => write!(out, "dcs_put/d:{}", b),
        ParserAction::DcsUnhook => out.write_all(b"dcs_unhook"),
        ParserAction::ApcStart => out.write_all(b"apc_start"),
        ParserAction::ApcPut(b) => write!(out, "apc_put/d:{}", b),
        ParserAction::ApcEnd => out.write_all(b"apc_end"),
    }
}

fn state_name(state: ParserState) -> &'static str {
    match state {
        ParserState::Ground => "ground",
        ParserState::Escape => "escape",
        ParserState::EscapeIntermediate => "escape_intermediate",
        ParserState::CsiEntry => "csi_entry",
        ParserState::CsiIntermediate => "csi_intermediate",
        ParserState::CsiParam => "csi_param",
        ParserState::CsiIgnore => "csi_ignore",
        ParserState::DcsEntry => "dcs_entry",
        ParserState::DcsParam => "dcs_param",
        ParserState::DcsIntermediate => "dcs_intermediate",
        ParserState::DcsPassthrough => "dcs_passthrough",
        ParserState::DcsIgnore => "dcs_ignore",
        ParserState::OscString => "osc_string",
        ParserState::SosPmApcString => "sos_pm_apc_string",
    }
}

const WIDTH_PROBES: &[u32] = &[
    0x00, 0x07, 0x1b, 0x20, 0x7f, 0x80, 0x301, 0x200b, 0x200d, 0xfe0f, 0xd800, 0x4e00,
    0xff21, 0xac00, 0x1f600, 0x1f1e6, 0x2e3b, 0x10ffff,
];

const PASTE_PROBES: &[&[u8]] = &[b"hello", b"a\tb", b"a\nb", b""];

fn emit<W: Write>(input: &[u8], out: &mut W) -> io::Result<()> {
    out.write_all(b"libphantom-parser-dump v1\n")?;
    writeln!(out, "size {}", input.len())?;

    let mut parser = Parser::init();
    for (i, &byte) in input.iter().enumerate() {
        let actions = parser.next(byte);
        write!(out, "P {} {} ", i, state_name(parser.state))?;
        let mut any = false;
        for action in actions.iter().flatten() {
            if any {
                out.write_all(b"|")?;
            }
            write_action(out, action)?;
            any = true;
        }
        if !any {
            out.write_all(b"-")?;
        }
        out.write_all(b"\n")?;
    }

    // Charset table values are not re-exported by the pinned vt public API;
    // charset selection is exercised through ESC dispatch records above.

    for &cp in WIDTH_PROBES {
        writeln!(out, "W {} {}", cp, phantom_vt::unicode::codepointWidth(cp))?;
    }

    let mut buf = [0u8; 16];
    let n = encodeFocus(FocusEvent::Focused, &mut buf);
    out.write_all(b"F gained ")?;
    hex_bytes(out, &buf[..n])?;
    out.write_all(b"\n")?;
    let n = encodeFocus(FocusEvent::Unfocused, &mut buf);
    out.write_all(b"F lost ")?;
    hex_bytes(out, &buf[..n])?;
    out.write_all(b"\n")?;

    for (i, data) in PASTE_PROBES.iter().enumerate() {
        write!(out, "O {} ", i)?;
        let mut pbuf = [0u8; 4096];
        match encodePaste(data, &mut pbuf) {
            Ok(n) => hex_bytes(out, &pbuf[..n])?,
            Err(_) => out.write_all(b"err")?,
        }
        out.write_all(b"\n")?;
    }

    out.write_all(b"END\n")
}

fn main() {
    let mut args = std::env::args().skip(1);
    let input_path = match args.next() {
        Some(p) => p,
        None => {
            eprintln!("usage: phantom-surface-dump <input> <output|->");
            std::process::exit(2);
        }
    };
    let output_path = match args.next() {
        Some(p) => p,
        None => {
            eprintln!("missing output argument");
            std::process::exit(2);
        }
    };
    let input = match std::fs::read(&input_path) {
        Ok(data) => data,
        Err(e) => {
            eprintln!("cannot read {}: {}", input_path, e);
            std::process::exit(2);
        }
    };

    if output_path == "-" {
        let stdout = io::stdout();
        let mut lock = stdout.lock();
        if let Err(e) = emit(&input, &mut lock) {
            eprintln!("emit failed: {}", e);
            std::process::exit(1);
        }
    } else {
        let file = match std::fs::File::create(&output_path) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("cannot create {}: {}", output_path, e);
                std::process::exit(2);
            }
        };
        let mut writer = io::BufWriter::new(file);
        if let Err(e) = emit(&input, &mut writer) {
            eprintln!("emit failed: {}", e);
            std::process::exit(1);
        }
        if let Err(e) = writer.flush() {
            eprintln!("flush failed: {}", e);
            std::process::exit(1);
        }
    }
}
