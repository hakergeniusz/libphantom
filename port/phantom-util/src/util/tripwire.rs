// SPDX-License-Identifier: MIT
// Copyright (c) 2026 libphantom contributors (MIT)
// Upstream: src/tripwire.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Failure injection helper ported from upstream/src/tripwire.zig.
//!
//! Upstream's `tripwire.module(P, E)` is a comptime factory returning a struct
//! with a *module-global* `EnumMap(P, Tripwire)` and `enabled = builtin.is_test`.
//! Rust has no per-instantiation module globals on stable, so the state is an
//! ordinary field of `Module<P, E>` and the per-module global becomes a
//! per-instance map. Behavior of `check`/`errorAlways`/`errorAfter`/`end` is
//! preserved exactly; callers own the module value (the "no raw globals"
//! mapping from D11 section 5).

use std::collections::HashMap;
use std::hash::Hash;

/// Reset mode for `Module::end`, mirroring upstream's anonymous enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResetMode {
    Reset,
    Retain,
}

/// Upstream `error{UntrippedError}` from `end`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndError {
    UntrippedError,
}

/// A configured tripwire, mirroring upstream's inner `Tripwire` struct.
#[derive(Debug, Clone)]
struct Tripwire<E> {
    /// Error to return when tripped.
    err: E,
    /// Times this point has been reached (not times tripped).
    reached: usize,
    /// Minimum reaches before tripping (a "before" check).
    min: usize,
    /// True once it has tripped at least once.
    tripped: bool,
}

/// A tripwire module over fail points `P` and error type `E`.
pub struct Module<P: Copy + Eq + Hash, E> {
    tripwires: HashMap<P, Tripwire<E>>,
}

/// Upstream `pub fn module(comptime P, comptime E) type`; here it constructs
/// a fresh module instance with no configured tripwires.
pub fn module<P: Copy + Eq + Hash, E>() -> Module<P, E> {
    Module::new()
}

impl<P: Copy + Eq + Hash, E> Module<P, E> {
    pub fn new() -> Self {
        Module {
            tripwires: HashMap::new(),
        }
    }

    /// Check for a failure at `point`. Place directly before the fallible op.
    /// Upstream is a no-op outside `builtin.is_test`; the module is only used
    /// from `#[cfg(test)]` code here, so the check is always live.
    pub fn check(&mut self, point: P) -> Result<(), E>
    where
        E: Clone,
    {
        let Some(tw) = self.tripwires.get_mut(&point) else {
            return Ok(());
        };
        tw.reached += 1;
        if tw.reached <= tw.min {
            return Ok(());
        }
        tw.tripped = true;
        Err(tw.err.clone())
    }

    /// Mark a failure point to always trip with `err`.
    pub fn errorAlways(&mut self, point: P, err: E) {
        self.errorAfter(point, err, 0);
    }

    /// Mark a failure point to trip with `err` after it has been reached at
    /// least `min` times. `min == 0` is equivalent to `errorAlways`.
    pub fn errorAfter(&mut self, point: P, err: E, min: usize) {
        self.tripwires.insert(
            point,
            Tripwire {
                err,
                reached: 0,
                min,
                tripped: false,
            },
        );
    }

    /// End the session. Returns `UntrippedError` if an expectation was never
    /// tripped. Expectations are always reset first when mode is `Reset`.
    pub fn end(&mut self, reset_mode: ResetMode) -> Result<(), EndError> {
        let untripped = self
            .tripwires
            .values()
            .any(|tw| !tw.tripped);
        if reset_mode == ResetMode::Reset {
            self.reset();
        }
        if untripped {
            Err(EndError::UntrippedError)
        } else {
            Ok(())
        }
    }

    /// Unset all tripwires. Callers should normally use `end` instead.
    pub fn reset(&mut self) {
        self.tripwires.clear();
    }
}

impl<P: Copy + Eq + Hash, E> Default for Module<P, E> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    enum Point {
        Read,
        Write,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum IoError {
        OutOfMemory,
    }

    // upstream test: <anonymous test block> (tripwire.zig:227-251)
    #[test]
    fn tripwire_anonymous_smoke() {
        let mut io: Module<Point, IoError> = module();

        // Reset should work
        io.end(ResetMode::Reset).unwrap();

        // By default, it's pass-through
        io.check(Point::Read).unwrap();

        // Always trip
        io.errorAlways(Point::Read, IoError::OutOfMemory);
        assert_eq!(io.check(Point::Read), Err(IoError::OutOfMemory));
        // Happens again
        assert_eq!(io.check(Point::Read), Err(IoError::OutOfMemory));
        io.end(ResetMode::Reset).unwrap();
    }

    // upstream test: "module as error set"
    #[test]
    fn module_as_error_set() {
        // The error type comes from a function's error set upstream; here it
        // is an explicit enum with the two cases Foo and Bar.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        enum MyError {
            Foo,
            Bar,
        }
        fn _func() -> Result<(), MyError> {
            Err(MyError::Foo)
        }

        let mut io: Module<Point, MyError> = module();
        io.end(ResetMode::Reset).unwrap();
        // Preserve the referenced function so the test exercises the same
        // error-set shape instead of dropping it.
        assert_eq!(_func(), Err(MyError::Foo));
    }

    // upstream test: "errorAfter"
    #[test]
    fn errorAfter() {
        let mut io: Module<Point, IoError> = module();
        // Trip after 2 calls (on the 3rd call)
        io.errorAfter(Point::Read, IoError::OutOfMemory, 2);

        // First two calls succeed
        io.check(Point::Read).unwrap();
        io.check(Point::Read).unwrap();

        // Third call and on trips
        assert_eq!(io.check(Point::Read), Err(IoError::OutOfMemory));
        assert_eq!(io.check(Point::Read), Err(IoError::OutOfMemory));

        io.end(ResetMode::Reset).unwrap();
    }

    // upstream test: "errorAfter untripped error if min not reached"
    #[test]
    fn errorAfter_untripped_error_if_min_not_reached() {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        enum OnlyRead {
            Read,
        }
        let mut io: Module<OnlyRead, IoError> = module();
        io.errorAfter(OnlyRead::Read, IoError::OutOfMemory, 2);
        // Only call once, not enough to trip
        io.check(OnlyRead::Read).unwrap();
        // end should fail because tripwire was set but never tripped
        assert_eq!(io.end(ResetMode::Reset), Err(EndError::UntrippedError));
    }
}
