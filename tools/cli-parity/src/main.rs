// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
//! T-0302 parity harness: invokes the public `phantom_cli::cli::main` seam
//! with the process argv and exits with the returned action status code.
//! No port/ crate is modified; this is a test-only executable under tools/.

fn main() {
    let argv: Vec<String> = std::env::args().collect();
    let code = match phantom_cli::cli::main(&argv) {
        Ok(code) => code,
        // Zig's action dispatch prints help for this case; the library seam
        // returns it to the caller. Keep the harness exit status deterministic.
        Err(phantom_cli::cli::ghostty::RunError::ActionHelpRequested) => 0,
        Err(_) => 1,
    };
    std::process::exit(code as i32);
}
