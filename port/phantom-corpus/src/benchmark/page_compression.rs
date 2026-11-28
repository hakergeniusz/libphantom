// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/benchmark/PageCompression.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Benchmarks raw LZ4 compression/decompression on page-sized byte buffers.
//! Setup work (loading and preparing blocks) stays outside the timed step.

use std::io::Read;

use super::harness::{Benchmark, BenchmarkFailed, VTable};
use super::lz4::{self, HashTable};

const MAX_DATA_SIZE: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Noop,
    Compress,
    Store,
    Decompress,
    Report,
}

#[derive(Debug, Clone)]
pub struct Options {
    pub mode: Mode,
    pub loops: u32,
    pub page_size: usize,
    pub retained_pages: usize,
    pub data: Option<String>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            mode: Mode::Compress,
            loops: 1,
            page_size: 400 * 1024,
            retained_pages: 25,
            data: None,
        }
    }
}

#[derive(Debug, Clone)]
struct Encoded {
    bytes: Vec<u8>,
    raw_len: usize,
}

#[derive(Debug)]
pub struct PageCompression {
    pub opts: Options,
    data: Vec<u8>,
    encoded: Vec<Encoded>,
    stored: Vec<Option<Vec<u8>>>,
    stored_next: usize,
    compression_output: Vec<u8>,
    decompression_output: Vec<u8>,
    table: HashTable,
}

impl PageCompression {
    pub fn create(opts: Options) -> PageCompression {
        PageCompression {
            opts,
            data: Vec::new(),
            encoded: Vec::new(),
            stored: Vec::new(),
            stored_next: 0,
            compression_output: Vec::new(),
            decompression_output: Vec::new(),
            table: [0; 4096],
        }
    }

    pub fn destroy(self) {}

    pub fn benchmark(&mut self) -> Benchmark<'_, PageCompression> {
        let step_fn: fn(&mut PageCompression) -> Result<(), BenchmarkFailed> = match self.opts.mode {
            Mode::Noop => step_noop,
            Mode::Compress => step_compress,
            Mode::Store => step_store,
            Mode::Decompress => step_decompress,
            Mode::Report => step_report,
        };
        Benchmark::init(
            self,
            VTable {
                step_fn,
                setup_fn: Some(setup),
                teardown_fn: Some(teardown),
            },
        )
    }

    fn setup_data(&mut self) -> Result<(), BenchmarkFailed> {
        if self.opts.loops == 0 {
            return Err(BenchmarkFailed);
        }
        if self.opts.page_size == 0 {
            return Err(BenchmarkFailed);
        }
        if self.opts.mode == Mode::Store && self.opts.retained_pages == 0 {
            return Err(BenchmarkFailed);
        }

        let path = match self.opts.data.as_deref() {
            Some(path) => path,
            None => return Ok(()),
        };
        let bytes = if path == "-" {
            let mut bytes = Vec::new();
            std::io::stdin().read_to_end(&mut bytes).map_err(|_| BenchmarkFailed)?;
            bytes
        } else {
            std::fs::read(path).map_err(|_| BenchmarkFailed)?
        };
        if bytes.len() > MAX_DATA_SIZE {
            return Err(BenchmarkFailed);
        }
        self.data = bytes;
        if self.data.is_empty() || self.opts.mode == Mode::Noop {
            return Ok(());
        }

        let largest_page = self.opts.page_size.min(self.data.len());
        let bound = lz4::compress_bound(largest_page).map_err(|_| BenchmarkFailed)?;
        self.compression_output = vec![0; bound];

        if self.opts.mode == Mode::Store {
            self.prepare_stored();
        }
        if self.opts.mode == Mode::Decompress {
            self.prepare_encoded().map_err(|_| BenchmarkFailed)?;
        }
        Ok(())
    }

    fn prepare_stored(&mut self) {
        self.stored = vec![None; self.opts.retained_pages];
        self.stored_next = 0;
    }

    fn prepare_encoded(&mut self) -> Result<(), ()> {
        self.decompression_output = vec![0; self.opts.page_size.min(self.data.len())];
        let pages: Vec<(usize, usize)> = {
            let mut out = Vec::new();
            let mut offset = 0;
            while offset < self.data.len() {
                let len = self.opts.page_size.min(self.data.len() - offset);
                out.push((offset, len));
                offset += len;
            }
            out
        };
        for (offset, len) in &pages {
            let encoded_len = lz4::compress(
                &self.data[*offset..*offset + *len],
                &mut self.compression_output,
                &mut self.table,
            )
            .map_err(|_| ())?;
            self.encoded.push(Encoded {
                bytes: self.compression_output[..encoded_len].to_vec(),
                raw_len: *len,
            });
        }
        for (i, block) in self.encoded.iter().enumerate() {
            let (offset, len) = pages[i];
            let output = &mut self.decompression_output[..block.raw_len];
            let written = lz4::decompress(&block.bytes, output).map_err(|_| ())?;
            if written != len
                || output != &self.data[offset..offset + len]
            {
                return Err(());
            }
        }
        Ok(())
    }

    fn clear_prepared_data(&mut self) {
        self.encoded.clear();
        self.stored.clear();
        self.stored_next = 0;
        self.compression_output.clear();
        self.decompression_output.clear();
        self.data.clear();
    }

    /// Fixed-size page boundaries as `(offset, len)` pairs. Ranges are used
    /// instead of slices so a step can borrow `data` and `compression_output`
    /// as disjoint fields simultaneously.
    fn page_ranges(&self) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        let mut offset = 0;
        while offset < self.data.len() {
            let len = self.opts.page_size.min(self.data.len() - offset);
            out.push((offset, len));
            offset += len;
        }
        out
    }
}

fn setup(ptr: &mut PageCompression) -> Result<(), BenchmarkFailed> {
    assert!(ptr.data.is_empty());
    assert!(ptr.encoded.is_empty());
    ptr.setup_data()
}

fn teardown(ptr: &mut PageCompression) {
    ptr.clear_prepared_data();
}

fn step_noop(ptr: &mut PageCompression) -> Result<(), BenchmarkFailed> {
    for _ in 0..ptr.opts.loops {
        for (offset, len) in ptr.page_ranges() {
            std::hint::black_box(&ptr.data[offset..offset + len]);
        }
    }
    Ok(())
}

fn step_compress(ptr: &mut PageCompression) -> Result<(), BenchmarkFailed> {
    for _ in 0..ptr.opts.loops {
        let ranges = ptr.page_ranges();
        for (offset, len) in ranges {
            let page = &ptr.data[offset..offset + len];
            let encoded_len = lz4::compress(page, &mut ptr.compression_output, &mut ptr.table)
                .map_err(|_| BenchmarkFailed)?;
            std::hint::black_box(encoded_len);
        }
    }
    Ok(())
}

fn step_store(ptr: &mut PageCompression) -> Result<(), BenchmarkFailed> {
    if ptr.data.is_empty() {
        return Ok(());
    }
    assert!(!ptr.stored.is_empty());
    let page_size = ptr.opts.page_size;
    for _ in 0..ptr.opts.loops {
        let ranges = ptr.page_ranges();
        for (offset, len) in ranges {
            let page = &ptr.data[offset..offset + len];
            let encoded = lz4::compress(page, &mut ptr.compression_output, &mut ptr.table)
                .map_err(|_| BenchmarkFailed)?;
            let bytes = ptr.compression_output[..encoded].to_vec();
            let slot = &mut ptr.stored[ptr.stored_next];
            *slot = Some(bytes);
            ptr.stored_next = (ptr.stored_next + 1) % ptr.stored.len();
            std::hint::black_box(page_size);
        }
    }
    Ok(())
}

fn step_decompress(ptr: &mut PageCompression) -> Result<(), BenchmarkFailed> {
    for _ in 0..ptr.opts.loops {
        for block in &ptr.encoded {
            let output = &mut ptr.decompression_output[..block.raw_len];
            let _ = lz4::decompress(&block.bytes, output).map_err(|_| BenchmarkFailed)?;
            std::hint::black_box(&*output);
        }
    }
    Ok(())
}

fn step_report(ptr: &mut PageCompression) -> Result<(), BenchmarkFailed> {
    if ptr.data.is_empty() {
        return Ok(());
    }
    let mut raw_total = 0;
    let mut encoded_total = 0;
    let ranges = ptr.page_ranges();
    for (offset, len) in ranges {
        let page = &ptr.data[offset..offset + len];
        let encoded_len = lz4::compress(page, &mut ptr.compression_output, &mut ptr.table)
            .map_err(|_| BenchmarkFailed)?;
        raw_total += page.len();
        encoded_total += encoded_len;
        eprintln!(
            "page-compression page={} raw={} encoded={}",
            ptr.encoded.len(),
            page.len(),
            encoded_len
        );
    }
    eprintln!(
        "page-compression total raw={} encoded={}",
        raw_total, encoded_total
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Upstream bare-identifier test: PageCompression.
    #[test]
    fn page_compression() {
        let mut impl_ = PageCompression::create(Options::default());
        let result = impl_
            .benchmark()
            .run(crate::benchmark::harness::RunMode::Once)
            .unwrap();
        assert_eq!(1, result.iterations);
        impl_.destroy();
    }

    // Upstream test: "PageCompression store retains exact encoded allocations".
    #[test]
    fn page_compression_store_retains_exact_encoded_allocations() {
        let page_size = 1024;
        let mut impl_ = PageCompression::create(Options {
            mode: Mode::Store,
            page_size,
            retained_pages: 2,
            ..Options::default()
        });
        impl_.data = vec![0; 3 * page_size];
        impl_.compression_output = vec![0; lz4::compress_bound(page_size).unwrap()];
        impl_.prepare_stored();

        step_store(&mut impl_).unwrap();
        assert_eq!(1, impl_.stored_next);
        for block in &impl_.stored {
            let encoded = block.as_ref().unwrap();
            assert!(encoded.len() < page_size);
            let mut decoded = [0u8; 1024];
            let written = lz4::decompress(encoded, &mut decoded).unwrap();
            assert_eq!(page_size, written);
            assert!(decoded.iter().all(|b| *b == 0));
        }
    }
}
