// SPDX-License-Identifier: MIT
// Upstream: src/renderer/State.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Render state given to a renderer (`upstream/src/renderer/State.zig`).
//! The mutex is held while reading any member of this state; the state itself
//! is not thread-safe, only the values it points to are protected.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Duration;

pub type CellCountInt = u16;

/// Mirror of `inputpkg.Mods` for the mouse state. `phantom-render` cannot
/// depend on `phantom-core` (core -> render), so the renderer-local mirror is
/// kept here; W2 wires the shared type when the app is assembled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Mods {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub super_key: bool,
}

impl Mods {
    pub fn equal(self, other: Mods) -> bool {
        self == other
    }
}

/// The render state handed to the renderer thread.
pub struct State {
    /// Protects the data pointed to by `terminal`, `inspector`, etc.
    pub mutex: Mutex<()>,
    /// Futex-equivalent word used by `yieldToDemand` (generation counter).
    pub handoff: (Mutex<u32>, Condvar),
    pub terminal: *mut phantom_vt::Terminal,
    pub inspector: Option<*mut std::ffi::c_void>,
    pub preedit: Option<Preedit>,
    pub mouse: Mouse,
    /// Number of threads waiting via `lockDemand`.
    pub demand: AtomicU32,
    /// Incremented with a wake by `unlockDemand`.
    pub handoff_gen: AtomicU32,
}

/// How long `yieldToDemand` sleeps waiting for a demanding waiter before
/// giving up (1 ms upstream).
pub const HANDOFF_TIMEOUT: Duration = Duration::from_millis(1);

impl State {
    /// Acquire `mutex` while signaling demand for it. Must be released with
    /// `unlockDemand`; the returned guard is the Rust equivalent of holding
    /// the upstream lock across the critical section.
    pub fn lockDemand(&self) -> MutexGuard<'_, ()> {
        let _ = self.demand.fetch_add(1, Ordering::Relaxed);
        let guard = self.mutex.lock().expect("render state mutex poisoned");
        let prev = self.demand.fetch_sub(1, Ordering::Relaxed);
        assert!(prev > 0);
        guard
    }

    /// Release a mutex acquired via `lockDemand` and notify hot loops parked
    /// in `yieldToDemand` that the demanding waiter had its turn.
    pub fn unlockDemand(&self, guard: MutexGuard<'_, ()>) {
        drop(guard);
        let gen = self.handoff_gen.fetch_add(1, Ordering::Relaxed);
        let (lock, cv) = &self.handoff;
        let mut stored = lock.lock().expect("handoff mutex poisoned");
        *stored = gen.wrapping_add(1);
        cv.notify_all();
    }

    /// Called by hot lock/unlock loops between critical sections, with the
    /// mutex NOT held: if a `lockDemand` waiter exists, sleep until it has
    /// acquired and released the mutex (or the timeout passes).
    pub fn yieldToDemand(&self) {
        if self.demand.load(Ordering::Relaxed) == 0 {
            return;
        }

        // Snapshot the generation before rechecking demand: if the waiter
        // acquires and releases between our check and the wait below, the
        // generation no longer matches and the wait returns immediately.
        let gen = self.handoff_gen.load(Ordering::Relaxed);
        if self.demand.load(Ordering::Relaxed) == 0 {
            return;
        }

        let (lock, cv) = &self.handoff;
        let mut stored = lock.lock().expect("handoff mutex poisoned");
        if *stored == gen {
            let _ = cv.wait_timeout(stored, HANDOFF_TIMEOUT);
        }
    }
}

/// Local POD mirror of `terminal.point.Coordinate`. The vt `Coordinate` body
/// is a T-0102 seam (no derives yet), so the renderer keeps this view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MousePoint {
    pub x: u16,
    pub y: u32,
}

/// Mouse state relevant to rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Mouse {
    /// Viewport point where the mouse currently is.
    pub point: Option<MousePoint>,
    /// Mods active for the last mouse event.
    pub mods: Mods,
}

/// Pre-edit state: renders preedit text over the cursor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preedit {
    pub codepoints: Vec<Codepoint>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Codepoint {
    pub codepoint: u32,
    pub wide: bool,
}

impl Preedit {
    /// The width in cells of all codepoints in the preedit.
    pub fn width(&self) -> usize {
        let mut result = 0;
        for cp in &self.codepoints {
            result += if cp.wide { 2 } else { 1 };
        }
        result
    }

    /// Range returns the start and end x positions of the preedit text along
    /// with any codepoint offset necessary to fit into the available space.
    pub fn range(&self, start: CellCountInt, max: CellCountInt) -> Range {
        // If our width is greater than the number of cells we have then we
        // need to adjust our codepoint start to a point where our width would
        // be less than the number of cells we have.
        let (w, cp_offset): (CellCountInt, usize) = 'width: {
            // max is inclusive, so we need to add 1 to it.
            let max_width = max - start + 1;

            // Rebuild our width in reverse order: we want to offset by the
            // end cells, not the start cells (if we have to).
            let mut w: CellCountInt = 0;
            for i in 0..self.codepoints.len() {
                let reverse_i = self.codepoints.len() - i - 1;
                let cp = self.codepoints[reverse_i];
                w += if cp.wide { 2 } else { 1 };
                if w > max_width {
                    break 'width (w, reverse_i);
                }
            }
            // Width fit in the max width so no offset necessary.
            (w, 0)
        };

        // If our preedit goes off the end of the screen, shift it left.
        let end = if w > 0 { start + (w - 1) } else { start };
        let start_offset = if end > max { end - max } else { 0 };
        Range {
            start: start.saturating_sub(start_offset),
            end: end.saturating_sub(start_offset),
            cp_offset,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    pub start: CellCountInt,
    pub end: CellCountInt,
    pub cp_offset: usize,
}

const TEST_HANGUL_GA: u32 = 0xAC00; // U+AC00 HANGUL SYLLABLE GA

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "preedit range covers exact cell width"
    #[test]
    fn preedit_range_covers_exact_cell_width() {
        {
            let p = Preedit {
                codepoints: vec![Codepoint {
                    codepoint: 'a' as u32,
                    wide: false,
                }],
            };
            let range = p.range(2, 9);
            assert_eq!(2, range.start);
            assert_eq!(2, range.end);
            assert_eq!(0, range.cp_offset);
        }
        {
            let p = Preedit {
                codepoints: vec![Codepoint {
                    codepoint: TEST_HANGUL_GA,
                    wide: true,
                }],
            };
            let range = p.range(2, 9);
            assert_eq!(2, range.start);
            assert_eq!(3, range.end);
            assert_eq!(0, range.cp_offset);
        }
    }

    // upstream test: "preedit range shifts left at right edge"
    #[test]
    fn preedit_range_shifts_left_at_right_edge() {
        let p = Preedit {
            codepoints: vec![Codepoint {
                codepoint: TEST_HANGUL_GA,
                wide: true,
            }],
        };
        let range = p.range(9, 9);
        assert_eq!(8, range.start);
        assert_eq!(9, range.end);
        assert_eq!(0, range.cp_offset);
    }
}
