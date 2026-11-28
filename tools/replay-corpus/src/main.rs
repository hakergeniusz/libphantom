// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors
// Upstream harness mirrored: test/fuzz-libghostty/src/fuzz_stream.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream harness mirrored: test/fuzz-libghostty/src/fuzz_osc.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream harness mirrored: test/fuzz-libghostty/src/fuzz_parser.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// New harness (T-0301), not ported upstream source. Port date: 2026-11-28.
//! Deterministic replay of every file in the pinned upstream AFL corpus through
//! the implemented `phantom-vt` stream parser and OSC capture state machine.
//!
//! Three layers mirror the three upstream fuzz targets:
//!   1. parser  = `fuzz_parser.zig`: all bytes -> `stream::Parser::next`.
//!   2. stream  = `fuzz_stream.zig`: first byte selects slice/scalar, remainder
//!                -> `stream::Stream<KindCollector>` (a counting handler).
//!   3. osc     = `fuzz_osc.zig`: first byte % 3 selects BEL/ST/none, remainder
//!                -> `stream::osc_parser::Parser::{next,end}`.
//!
//! The upstream `fuzz_stream.zig` target creates a full `Terminal`; in this
//! port `Terminal::init`, `Terminal::vtStream` and `TerminalHandler::vt` are
//! still `todo!()`. Seeds are therefore NOT silently dropped: the terminal
//! layer is recorded as SKIPPED-BY-BLOCKER with an exact reason, while the
//! three implemented seams are replayed in full for every seed.
//!
//! No RNG is used. Iteration order is the byte order of corpus-relative paths.

use phantom_vt::stream::{self, Action, Handler, Stream};
use std::any::Any;
use std::collections::BTreeMap;
use std::fmt::Debug;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::mpsc;
use std::time::Duration;
use std::{env, panic, process, thread};

const HARNESS_VERSION: &str = "1";
const UPSTREAM_PIN: &str = "c4b980bff796ec248a395241593779c5bfa08a29";
const STAGE_PARSER: u8 = 1;
const STAGE_STREAM: u8 = 2;
const STAGE_OSC: u8 = 3;

#[derive(Default)]
struct SeedResult {
    parser_status: String,
    parser_actions: usize,
    stream_status: String,
    stream_mode: String,
    stream_actions: usize,
    osc_status: String,
    osc_command: String,
    action_kinds: BTreeMap<String, usize>,
    osc_gap: bool,
    osc_mismatch: bool,
}

#[derive(Default)]
struct Summary {
    total_files: usize,
    seed_files: usize,
    non_seed_files: Vec<String>,
    total_seed_bytes: u64,
    family_counts: BTreeMap<String, usize>,
    parser_statuses: BTreeMap<String, usize>,
    stream_statuses: BTreeMap<String, usize>,
    osc_statuses: BTreeMap<String, usize>,
    terminal_statuses: BTreeMap<String, usize>,
    skipped_by_blocker: usize,
    blocker_reasons: BTreeMap<String, usize>,
    action_histogram: BTreeMap<String, usize>,
    osc_commands: BTreeMap<String, usize>,
    osc_dispatch_gap: usize,
    osc_emit_mismatch: usize,
    empty_inputs: usize,
}

/// Counts handler actions without touching the unported Terminal/Screen bodies.
#[derive(Default)]
struct KindCollector {
    count: usize,
    kinds: BTreeMap<String, usize>,
}

impl Handler for KindCollector {
    type Error = std::convert::Infallible;
    fn vt(&mut self, action: Action) -> Result<(), Self::Error> {
        let name = debug_name(&action);
        self.count += 1;
        *self.kinds.entry(name).or_insert(0) += 1;
        Ok(())
    }
}

/// First token of a derived `Debug` string: `Print(Print { .. })` -> `Print`.
fn debug_name<T: Debug>(value: &T) -> String {
    let text = format!("{:?}", value);
    let name = text
        .split(|c| c == '(' || c == '{' || c == ' ' || c == '\n')
        .next()
        .unwrap_or("?");
    if name.is_empty() { "?".to_string() } else { name.to_string() }
}

fn clean_cell(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len().min(200));
    for ch in raw.chars() {
        if ch == '\t' || ch == '\n' || ch == '\r' { out.push(' '); }
        else { out.push(ch); }
        if out.len() >= 180 { break; }
    }
    out
}

fn panic_message(payload: &(dyn Any + Send)) -> String {
    let raw = if let Some(s) = payload.downcast_ref::<&str>() {
        *s
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.as_str()
    } else {
        "unknown panic payload"
    };
    format!("PANIC:{}", clean_cell(raw))
}

fn catch_layer<T>(stage: &AtomicU8, code: u8, f: impl FnOnce() -> T) -> (String, Option<T>) {
    stage.store(code, Ordering::SeqCst);
    match panic::catch_unwind(panic::AssertUnwindSafe(f)) {
        Ok(value) => ("PASS".to_string(), Some(value)),
        Err(payload) => (panic_message(payload.as_ref()), None),
    }
}

/// Replays all three implemented layers for one seed. Never calls `Terminal`.
fn replay_seed(data: &[u8], stage: &AtomicU8) -> SeedResult {
    let mut result = SeedResult::default();

    // Layer 1: fuzz_parser.zig equivalent, every byte including the selector.
    let (parser_status, parser_actions) = catch_layer(stage, STAGE_PARSER, || {
        let mut parser = stream::Parser::init();
        let mut count = 0usize;
        for &byte in data {
            for action in parser.next(byte).into_iter().flatten() {
                // Force the action payload to be built, as the Zig parser does.
                let _ = debug_name(&action);
                count += 1;
            }
        }
        parser.deinit();
        count
    });
    result.parser_status = parser_status;
    result.parser_actions = parser_actions.unwrap_or(0);

    if data.is_empty() {
        result.stream_status = "SKIP-empty-input".to_string();
        result.stream_mode = "none".to_string();
        result.osc_status = "SKIP-empty-input".to_string();
        return result;
    }

    // Layer 2: fuzz_stream.zig equivalent. Our `write_slice` is the D8 scalar
    // implementation; the SIMD fast path is not ported yet.
    let mode = if data[0] & 1 == 0 { "slice" } else { "scalar" };
    result.stream_mode = mode.to_string();
    let payload = &data[1..];
    let (stream_status, stream_result) = catch_layer(stage, STAGE_STREAM, || {
        let mut stream: Stream<KindCollector> = Stream::init(KindCollector::default());
        if mode == "slice" {
            stream.write_slice(payload).expect("stream slice replay failed");
        } else {
            for &byte in payload {
                stream.next(byte).expect("stream scalar replay failed");
            }
        }
        (stream.handler.count, stream.handler.kinds)
    });
    result.stream_status = stream_status;
    if let Some((count, kinds)) = stream_result {
        result.stream_actions = count;
        result.action_kinds = kinds;
    }

    // Layer 3: fuzz_osc.zig equivalent, using the implemented T-0100 capture
    // state machine (`stream::osc_parser`). `osc::Parser` itself is still a
    // todo!() skeleton owned by T-0118 and is deliberately not called.
    let terminator = match data[0] % 3 {
        0 => Some(0x07u8),
        1 => Some(0x9cu8),
        _ => None,
    };
    let (osc_status, osc_command) = catch_layer(stage, STAGE_OSC, || {
        let mut parser = stream::osc_parser::Parser::init();
        for &byte in payload {
            parser.next(byte);
        }
        match parser.end(terminator) {
            Some(command) => debug_name(&command),
            None => "none".to_string(),
        }
    });
    result.osc_status = osc_status;
    result.osc_command = osc_command.unwrap_or_else(|| "n/a".to_string());
    result
}

fn enumerate(root: &Path) -> Vec<PathBuf> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
        let mut entries: Vec<_> = fs::read_dir(dir)
            .unwrap_or_else(|e| panic!("cannot read {}: {}", dir.display(), e))
            .filter_map(Result::ok)
            .collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let kind = entry.file_type().unwrap_or_else(|e| panic!("file type: {}", e));
            if kind.is_dir() {
                walk(root, &entry.path(), out);
            } else if kind.is_file() {
                out.push(entry.path().strip_prefix(root).unwrap().to_path_buf());
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}

fn family_of(rel: &Path) -> (String, bool) {
    match rel.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => {
            let name = parent.to_string_lossy().into_owned();
            (name.clone(), name != "non-seed")
        }
        None | Some(_) => (rel.to_string_lossy().into_owned(), false),
    }
}

fn bump(map: &mut BTreeMap<String, usize>, key: impl Into<String>) {
    *map.entry(key.into()).or_insert(0) += 1;
}

fn status_bucket(status: &str) -> &'static str {
    if status.starts_with("PASS") { "pass" }
    else if status.starts_with("PANIC") { "panic" }
    else if status.starts_with("TIMEOUT") { "timeout" }
    else if status.starts_with("SKIP") { "skip" }
    else { "not_run" }
}

fn json_escape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 2);
    for ch in raw.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn json_string_map(map: &BTreeMap<String, usize>) -> String {
    let items: Vec<String> = map
        .iter()
        .map(|(k, v)| format!("\"{}\": {}", json_escape(k), v))
        .collect();
    format!("{{{}}}", items.join(", "))
}

fn json_string_array(items: &[String]) -> String {
    let items: Vec<String> = items.iter().map(|s| format!("\"{}\"", json_escape(s))).collect();
    format!("[{}]", items.join(", "))
}

fn parse_args() -> (PathBuf, PathBuf, u64) {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let default_corpus = repo.join("upstream/test/fuzz-libghostty/corpus");
    let default_out = PathBuf::from("/var/cache/zstd5/libphantom-replay");
    let mut corpus = default_corpus;
    let mut out = default_out;
    let mut timeout = 10u64;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" => {
                println!("usage: phantom-corpus-replay [--corpus DIR] [--out-dir DIR] [--timeout SECONDS]");
                process::exit(0);
            }
            "--corpus" => corpus = PathBuf::from(args.next().expect("--corpus needs a path")),
            "--out-dir" => out = PathBuf::from(args.next().expect("--out-dir needs a path")),
            "--timeout" => {
                timeout = args.next().expect("--timeout needs seconds").parse().expect("bad timeout");
            }
            other => panic!("unknown argument: {}", other),
        }
    }
    let out_resolved = out.canonicalize().unwrap_or_else(|_| out.clone());
    let repo_resolved = repo.canonicalize().unwrap_or(repo);
    if out_resolved.starts_with(&repo_resolved)
        || out_resolved.to_string_lossy().contains("/mnt/bad-computer")
    {
        panic!("refusing to write replay output inside the repo or on the cache mount: {}", out_resolved.display());
    }
    (corpus, out, timeout)
}

fn main() {
    // Keep a caught panic from flooding stderr; each panic is in the TSV.
    // REPLAY_PANIC_BACKTRACE=1 keeps the default hook so one seed can be
    // re-run with RUST_BACKTRACE=1 for a root-cause report (offline only).
    if env::var_os("REPLAY_PANIC_BACKTRACE").is_none() {
        panic::set_hook(Box::new(|_| {}));
    }
    let (corpus_root, out_dir, timeout_secs) = parse_args();
    fs::create_dir_all(&out_dir).expect("cannot create output directory");

    let relative_paths = enumerate(&corpus_root);
    let total_files = relative_paths.len();
    let mut summary = Summary { total_files, ..Summary::default() };
    let tsv_path = out_dir.join("results.tsv");
    let mut tsv = BufWriter::new(File::create(&tsv_path).expect("cannot create results.tsv"));
    writeln!(tsv, "family\trelpath\tbytes\tparser\tparser_actions\tstream\tstream_mode\tstream_actions\tosc\tosc_command\tterminal\tblocker\taction_kinds\tosc_gap\tosc_mismatch").unwrap();

    for (index, rel) in relative_paths.iter().enumerate() {
        let data = fs::read(corpus_root.join(rel)).unwrap_or_else(|e| panic!("read {}: {}", rel.display(), e));
        let data_len = data.len();
        let data_empty = data.is_empty();
        let (family, is_seed) = family_of(rel);
        if is_seed { summary.seed_files += 1; }
        else { summary.non_seed_files.push(rel.to_string_lossy().into_owned()); }
        bump(&mut summary.family_counts, &family);
        summary.total_seed_bytes += data_len as u64;
        if data_empty { summary.empty_inputs += 1; }

        let stage = std::sync::Arc::new(AtomicU8::new(0));
        let worker_stage = stage.clone();
        let (tx, rx) = mpsc::channel::<SeedResult>();
        thread::spawn(move || {
            let result = replay_seed(&data, &worker_stage);
            let _ = tx.send(result);
        });

        let mut result = match rx.recv_timeout(Duration::from_secs(timeout_secs)) {
            Ok(result) => result,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                let reached = stage.load(Ordering::SeqCst);
                let mut r = SeedResult::default();
                for code in [STAGE_PARSER, STAGE_STREAM, STAGE_OSC] {
                    let status = if code <= reached {
                        "TIMEOUT".to_string()
                    } else {
                        "NOT-RUN(timeout in earlier layer)".to_string()
                    };
                    match code {
                        STAGE_PARSER => r.parser_status = status,
                        STAGE_STREAM => r.stream_status = status,
                        _ => r.osc_status = status,
                    }
                }
                r
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                let mut r = SeedResult::default();
                r.parser_status = "PANIC:worker disconnected".to_string();
                r
            }
        };

        bump(&mut summary.parser_statuses, status_bucket(&result.parser_status));
        bump(&mut summary.stream_statuses, status_bucket(&result.stream_status));
        bump(&mut summary.osc_statuses, status_bucket(&result.osc_status));
        for (kind, count) in &result.action_kinds {
            *summary.action_histogram.entry(kind.clone()).or_insert(0) += count;
        }
        if result.osc_status == "PASS" {
            bump(&mut summary.osc_commands, &result.osc_command);
            // Heuristic gap check: which OSC commands can the Stream engine
            // currently turn into Actions? See engine.rs `osc_dispatch`.
            if result.osc_command != "none" && result.stream_status == "PASS" {
                let expected = match result.osc_command.as_str() {
                    "ChangeWindowTitle" => Some("WindowTitle"),
                    "ReportPwd" => Some("ReportPwd"),
                    "HyperlinkEnd" => Some("EndHyperlink"),
                    "MouseShape" => Some("MouseShape"),
                    _ => None,
                };
                match expected {
                    Some(action) if !result.action_kinds.contains_key(action) => {
                        summary.osc_emit_mismatch += 1;
                        result.osc_mismatch = true;
                    }
                    None => {
                        summary.osc_dispatch_gap += 1;
                        result.osc_gap = true;
                    }
                    _ => {}
                }
            }
        }

        // Terminal/Screen full-state replay is blocked in this port. Every
        // non-empty input would construct a Terminal; inputs emitting actions
        // would additionally enter TerminalHandler::vt. Both are counted.
        let (terminal_status, blocker) = if data_empty {
            ("NOT-REACHED(empty; upstream returns early)".to_string(), "-".to_string())
        } else {
            let mut reasons = vec!["T0102_TERMINAL_INIT_VTSTREAM_TODO"];
            if result.stream_actions > 0 {
                reasons.push("T0102_TERMINALHANDLER_VT_TODO");
            }
            summary.skipped_by_blocker += 1;
            for reason in &reasons { bump(&mut summary.blocker_reasons, *reason); }
            ("SKIPPED-BY-BLOCKER".to_string(), reasons.join("+"))
        };
        bump(&mut summary.terminal_statuses, status_bucket(&terminal_status));

        let kind_cell = {
            let mut kinds: Vec<&str> = result.action_kinds.keys().map(String::as_str).collect();
            kinds.sort_unstable();
            let shown: Vec<&str> = kinds.iter().take(10).copied().collect();
            let hidden = kinds.len().saturating_sub(shown.len());
            if hidden == 0 { shown.join(",") } else { format!("{}+{}more", shown.join(","), hidden) }
        };
        let cells: Vec<String> = [
            family.clone(),
            rel.to_string_lossy().into_owned(),
            data_len.to_string(),
            result.parser_status.clone(),
            result.parser_actions.to_string(),
            result.stream_status.clone(),
            result.stream_mode.clone(),
            result.stream_actions.to_string(),
            result.osc_status.clone(),
            result.osc_command.clone(),
            terminal_status.clone(),
            blocker.clone(),
            kind_cell.clone(),
            if result.osc_gap { "1".to_string() } else { "0".to_string() },
            if result.osc_mismatch { "1".to_string() } else { "0".to_string() },
        ]
        .iter()
        .map(|c| clean_cell(c))
        .collect();
        writeln!(tsv, "{}", cells.join("\t")).unwrap();
        if (index + 1) % 500 == 0 {
            eprintln!("progress {}/{} files", index + 1, total_files);
        }
    }
    tsv.flush().unwrap();

    let counts = |map: &BTreeMap<String, usize>| -> String {
        format!(
            "pass:{} panic:{} timeout:{} skip:{} not_run:{}",
            map.get("pass").copied().unwrap_or(0),
            map.get("panic").copied().unwrap_or(0),
            map.get("timeout").copied().unwrap_or(0),
            map.get("skip").copied().unwrap_or(0),
            map.get("not_run").copied().unwrap_or(0)
        )
    };
    let mut histogram: Vec<(&String, &usize)> = summary.action_histogram.iter().collect();
    histogram.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
    let top_actions: Vec<String> = histogram
        .iter()
        .take(40)
        .map(|(k, v)| format!("\"{}\": {}", json_escape(k), v))
        .collect();

    let summary_json = format!(
        concat!(
            "{{\n",
            "  \"schema\": \"libphantom-corpus-replay/1\",\n",
            "  \"harness_version\": \"{}\",\n",
            "  \"upstream_pin\": \"{}\",\n",
            "  \"corpus_dir\": \"{}\",\n",
            "  \"iteration_order\": \"corpus-relative path byte order, no RNG\",\n",
            "  \"layers\": [\"parser\",\"stream\",\"osc\"],\n",
            "  \"terminal_note\": \"not called: Terminal::init/vtStream and TerminalHandler::vt are todo!()\",\n",
            "  \"total_files\": {},\n",
            "  \"seed_files\": {},\n",
            "  \"non_seed_files\": {},\n",
            "  \"total_seed_bytes\": {},\n",
            "  \"empty_inputs\": {},\n",
            "  \"family_counts\": {},\n",
            "  \"parser\": {},\n",
            "  \"stream\": {},\n",
            "  \"osc\": {},\n",
            "  \"terminal\": {},\n",
            "  \"skipped_by_blocker\": {},\n",
            "  \"blocker_reasons\": {},\n",
            "  \"osc_commands\": {},\n",
            "  \"osc_dispatch_gap\": {},\n",
            "  \"osc_emit_mismatch\": {},\n",
            "  \"action_kind_histogram_top40\": {{{}}}\n",
            "}}\n"
        ),
        HARNESS_VERSION,
        UPSTREAM_PIN,
        json_escape(&corpus_root.to_string_lossy()),
        summary.total_files,
        summary.seed_files,
        json_string_array(&summary.non_seed_files),
        summary.total_seed_bytes,
        summary.empty_inputs,
        json_string_map(&summary.family_counts),
        json_string_map(&summary.parser_statuses),
        json_string_map(&summary.stream_statuses),
        json_string_map(&summary.osc_statuses),
        json_string_map(&summary.terminal_statuses),
        summary.skipped_by_blocker,
        json_string_map(&summary.blocker_reasons),
        json_string_map(&summary.osc_commands),
        summary.osc_dispatch_gap,
        summary.osc_emit_mismatch,
        top_actions.join(", ")
    );
    let summary_path = out_dir.join("summary.json");
    fs::write(&summary_path, &summary_json).expect("cannot write summary.json");

    println!("REPLAY harness_version={} pin={}", HARNESS_VERSION, UPSTREAM_PIN);
    println!("REPLAY total_files={} seed_files={} non_seed_files={} bytes={}",
        summary.total_files, summary.seed_files, summary.non_seed_files.len(), summary.total_seed_bytes);
    println!("REPLAY parser {}", counts(&summary.parser_statuses));
    println!("REPLAY stream {}", counts(&summary.stream_statuses));
    println!("REPLAY osc {}", counts(&summary.osc_statuses));
    println!("REPLAY terminal {}", counts(&summary.terminal_statuses));
    println!("REPLAY osc_commands={}", json_string_map(&summary.osc_commands));
    println!("REPLAY osc_dispatch_gap={} osc_emit_mismatch={}",
        summary.osc_dispatch_gap, summary.osc_emit_mismatch);
    println!("REPLAY skipped_by_blocker={} reasons={}",
        summary.skipped_by_blocker, json_string_map(&summary.blocker_reasons));
    println!("RESULTS_TSV={}", tsv_path.display());
    println!("SUMMARY_JSON={}", summary_path.display());
}
