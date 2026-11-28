// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/benchmark/Benchmark.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! A single benchmark case (upstream `Benchmark.zig`).
//! macOS signposts are omitted (deferred platform path); `std.Io.Timestamp`
//! maps to `std::time::Instant`.

use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BenchmarkFailed;

/// Upstream `RunMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunMode {
    Once,
    /// Run until this many nanoseconds have elapsed.
    Duration(u64),
}

/// Upstream `RunResult`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RunResult {
    pub iterations: u32,
    pub duration: u64,
}

/// Upstream `VTable`.
pub struct VTable<T> {
    pub step_fn: fn(&mut T) -> Result<(), BenchmarkFailed>,
    pub setup_fn: Option<fn(&mut T) -> Result<(), BenchmarkFailed>>,
    pub teardown_fn: Option<fn(&mut T)>,
}

/// Upstream `Benchmark`: pointer + vtable (type-safe in Rust).
pub struct Benchmark<'a, T> {
    pub ptr: &'a mut T,
    pub vtable: VTable<T>,
}

impl<'a, T> Benchmark<'a, T> {
    /// Mirrors `Benchmark.init(pointer, vtable)`.
    pub fn init(pointer: &'a mut T, vtable: VTable<T>) -> Benchmark<'a, T> {
        Benchmark { ptr: pointer, vtable }
    }

    /// Mirrors `Benchmark.run(mode)`.
    pub fn run(&mut self, mode: RunMode) -> Result<RunResult, BenchmarkFailed> {
        if let Some(setup) = self.vtable.setup_fn {
            setup(self.ptr)?;
        }

        let mut result = RunResult::default();
        let start = Instant::now();
        loop {
            (self.vtable.step_fn)(self.ptr)?;
            result.iterations += 1;

            let elapsed = start.elapsed().as_nanos().min(u64::MAX as u128) as u64;
            let exit = match mode {
                RunMode::Once => true,
                RunMode::Duration(ns) => elapsed >= ns,
            };
            if exit {
                result.duration = elapsed;
                if let Some(teardown) = self.vtable.teardown_fn {
                    teardown(self.ptr);
                }
                return Ok(result);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Upstream decltest: `test Benchmark`.
    #[test]
    fn benchmark() {
        struct Simple {
            setup_i: usize,
            step_i: usize,
        }
        impl Simple {
            fn benchmark(&mut self) -> Benchmark<'_, Simple> {
                Benchmark::init(
                    self,
                    VTable {
                        step_fn: step,
                        setup_fn: Some(setup),
                        teardown_fn: None,
                    },
                )
            }
        }
        fn setup(ptr: &mut Simple) -> Result<(), BenchmarkFailed> {
            ptr.setup_i += 1;
            Ok(())
        }
        fn step(ptr: &mut Simple) -> Result<(), BenchmarkFailed> {
            ptr.step_i += 1;
            Ok(())
        }

        let mut s = Simple { setup_i: 0, step_i: 0 };
        let result = {
            let mut b = s.benchmark();
            b.run(RunMode::Once).unwrap()
        };
        assert_eq!(1, s.setup_i);
        assert_eq!(1, s.step_i);
        assert_eq!(1, result.iterations);
        assert!(result.duration > 0);
    }
}
