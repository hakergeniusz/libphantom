// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/synthetic/Bytes.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/synthetic/Utf8.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/synthetic/Kitty.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/synthetic/Osc.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/synthetic/cli/Styled.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Upstream: src/benchmark/PageCompression.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Criterion benches for the ported synthetic generators (upstream generates
//! corpora with `ghostty-gen`, then benchmarks consumers with `ghostty-bench`).

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use phantom_corpus::benchmark::lz4::{self, HashTable};
use phantom_corpus::cli::styled::{Options as StyledOptions, Styled};
use phantom_corpus::prng::Random;
use phantom_corpus::writer::FixedWriter;
use phantom_corpus::{Bytes, Kitty, Osc, Utf8};

fn bytes(c: &mut Criterion) {
    c.bench_function("synthetic/bytes", |b| {
        b.iter(|| {
            let mut buf = [0u8; 4096];
            let mut writer = FixedWriter::new(&mut buf);
            let gen = Bytes {
                rand: Random::init(1),
                min_len: 4096,
                max_len: 4096,
                alphabet: None,
            };
            gen.next(&mut writer, 4096).unwrap();
            black_box(writer.buffered().len());
        });
    });
}

fn utf8(c: &mut Criterion) {
    c.bench_function("synthetic/utf8", |b| {
        b.iter(|| {
            let mut buf = [0u8; 4096];
            let mut writer = FixedWriter::new(&mut buf);
            let mut gen = Utf8 {
                rand: Random::init(1),
                min_len: 4096,
                max_len: 4096,
                ..Utf8::default()
            };
            gen.next(&mut writer, 4096).unwrap();
            black_box(writer.buffered().len());
        });
    });
}

fn kitty(c: &mut Criterion) {
    c.bench_function("synthetic/kitty", |b| {
        b.iter(|| {
            let mut buf = [0u8; 8192];
            let mut writer = FixedWriter::new(&mut buf);
            let mut gen = Kitty {
                rand: Random::init(1),
                data_len: 4096,
            };
            gen.next(&mut writer, 8192).unwrap();
            black_box(writer.buffered().len());
        });
    });
}

fn osc(c: &mut Criterion) {
    c.bench_function("synthetic/osc", |b| {
        b.iter(|| {
            let mut buf = [0u8; 1024];
            let mut writer = FixedWriter::new(&mut buf);
            let mut gen = Osc {
                rand: Random::init(0xC0FF_EEEE_EEEE_EEEE),
                ..Osc::default()
            };
            gen.next(&mut writer, 1024).unwrap();
            black_box(writer.buffered().len());
        });
    });
}

fn styled(c: &mut Criterion) {
    c.bench_function("synthetic/styled", |b| {
        b.iter(|| {
            let impl_ = Styled::create(StyledOptions {
                seed: Some(1),
                style_rate: 0.5,
                osc8_rate: 0.2,
                ..StyledOptions::default()
            })
            .unwrap();
            let mut buf = [0u8; 4096];
            let mut writer = FixedWriter::new(&mut buf);
            let _ = impl_.run(&mut writer, Random::init(1));
            black_box(writer.buffered().len());
        });
    });
}

fn page_compression(c: &mut Criterion) {
    let input = vec![0u8; 400 * 1024];
    let mut output = vec![0u8; lz4::compress_bound(input.len()).unwrap()];
    let mut table: HashTable = [0; 4096];
    c.bench_function("benchmark/page-compression/compress", |b| {
        b.iter(|| {
            let n = lz4::compress(&input, &mut output, &mut table).unwrap();
            black_box(n);
        });
    });
    let encoded_len = lz4::compress(&input, &mut output, &mut table).unwrap();
    let encoded = output[..encoded_len].to_vec();
    let mut decoded = vec![0u8; input.len()];
    c.bench_function("benchmark/page-compression/decompress", |b| {
        b.iter(|| {
            let n = lz4::decompress(&encoded, &mut decoded).unwrap();
            black_box(n);
        });
    });
}

criterion_group!(
    benches,
    bytes,
    utf8,
    kitty,
    osc,
    styled,
    page_compression
);
criterion_main!(benches);
