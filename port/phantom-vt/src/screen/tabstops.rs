// SPDX-License-Identifier: MIT
// Upstream: src/terminal/Tabstops.zig @ c4b980bff796ec248a395241593779c5bfa08a29
// Port date: 2026-11-28
//! Keep track of the location of tabstops. Mirrors upstream
//! `src/terminal/Tabstops.zig`: a bit set with a preallocated segment and a
//! dynamically allocated segment for screens larger than the preallocation.

/// Unit is the type we use per tabstop unit (see file docs).
type Unit = u8;
const unit_bits: usize = 8;
const prealloc_columns: usize = 512;
const prealloc_count: usize = prealloc_columns / unit_bits;

/// We precompute all the possible masks since we never use a huge bit size.
const masks: [Unit; unit_bits] = {
    let mut res = [0u8; unit_bits];
    let mut i = 0;
    while i < unit_bits {
        res[i] = 1u8 << i;
        i += 1;
    }
    res
};

#[cfg(test)]
pub(crate) static FAIL_DYNAMIC_ALLOC: core::sync::atomic::AtomicBool =
    core::sync::atomic::AtomicBool::new(false);

/// Injects an allocation failure into the next `resize` that would grow the
/// dynamic segment. Mirrors upstream's `tripwire.module` test hook.
#[cfg(test)]
fn tripwire_check() -> Result<(), AllocError> {
    if FAIL_DYNAMIC_ALLOC.swap(false, core::sync::atomic::Ordering::SeqCst) {
        Err(AllocError::OutOfMemory)
    } else {
        Ok(())
    }
}

#[cfg(not(test))]
fn tripwire_check() -> Result<(), AllocError> {
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllocError {
    OutOfMemory,
}

pub struct Tabstops {
    /// The number of columns this tabstop is set to manage.
    pub cols: usize,
    /// Preallocated tab stops.
    prealloc_stops: [Unit; prealloc_count],
    /// Dynamically expanded stops above the preallocated stops.
    dynamic_stops: Vec<Unit>,
}

impl Tabstops {
    /// Initialize with `cols` columns and tabstops every `interval` columns.
    pub fn init(cols: usize, interval: usize) -> Result<Tabstops, AllocError> {
        let mut res = Tabstops {
            cols: 0,
            prealloc_stops: [0; prealloc_count],
            dynamic_stops: Vec::new(),
        };
        res.resize(cols)?;
        res.reset(interval);
        Ok(res)
    }

    /// Returns the entry in the stops array that would contain this column.
    #[inline]
    fn entry(col: usize) -> usize {
        col / unit_bits
    }

    #[inline]
    fn index(col: usize) -> usize {
        col % unit_bits
    }

    /// Set the tabstop at a certain column. The columns are 0-indexed.
    pub fn set(&mut self, col: usize) {
        let i = Self::entry(col);
        let idx = Self::index(col);
        if i < prealloc_count {
            self.prealloc_stops[i] |= masks[idx];
            return;
        }
        let dynamic_i = i - prealloc_count;
        debug_assert!(dynamic_i < self.dynamic_stops.len());
        self.dynamic_stops[dynamic_i] |= masks[idx];
    }

    /// Unset the tabstop at a certain column. The columns are 0-indexed.
    pub fn unset(&mut self, col: usize) {
        let i = Self::entry(col);
        let idx = Self::index(col);
        if i < prealloc_count {
            self.prealloc_stops[i] &= !masks[idx];
            return;
        }
        let dynamic_i = i - prealloc_count;
        debug_assert!(dynamic_i < self.dynamic_stops.len());
        self.dynamic_stops[dynamic_i] &= !masks[idx];
    }

    /// Get the value of a tabstop at a specific column. 0-indexed.
    pub fn get(&self, col: usize) -> bool {
        let i = Self::entry(col);
        let idx = Self::index(col);
        let mask = masks[idx];
        let unit = if i < prealloc_count {
            self.prealloc_stops[i]
        } else {
            let dynamic_i = i - prealloc_count;
            debug_assert!(dynamic_i < self.dynamic_stops.len());
            self.dynamic_stops[dynamic_i]
        };
        unit & mask == mask
    }

    /// Resize this to support up to `cols` columns.
    pub fn resize(&mut self, cols: usize) -> Result<(), AllocError> {
        // Do nothing if it fits.
        if cols <= prealloc_columns {
            self.cols = cols;
            return Ok(());
        }

        // Number of units needed beyond the preallocated columns.
        let dynamic_count = cols - prealloc_columns + unit_bits - 1; // divCeil
        let dynamic_count = dynamic_count / unit_bits;
        if dynamic_count <= self.dynamic_stops.len() {
            self.cols = cols;
            return Ok(());
        }

        tripwire_check()?;
        self.dynamic_stops.resize(dynamic_count, 0);
        self.cols = cols;
        Ok(())
    }

    /// Return the maximum number of columns this can support currently.
    pub fn capacity(&self) -> usize {
        (prealloc_count + self.dynamic_stops.len()) * unit_bits
    }

    /// Unset all tabstops and reset the initial tabstops to the given
    /// interval. An interval of 0 sets no tabstops.
    pub fn reset(&mut self, interval: usize) {
        self.prealloc_stops.fill(0);
        self.dynamic_stops.fill(0);

        if interval == 0 || self.cols <= 1 {
            return;
        }

        let mut i = interval;
        while i < self.cols - 1 {
            self.set(i);
            i += interval;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // upstream test: "Tabstops: basic"
    #[test]
    fn tabstops_basic() {
        let mut t = Tabstops {
            cols: 0,
            prealloc_stops: [0; prealloc_count],
            dynamic_stops: Vec::new(),
        };
        assert_eq!(0, Tabstops::entry(4));
        assert_eq!(1, Tabstops::entry(8));
        assert_eq!(0, Tabstops::index(0));
        assert_eq!(1, Tabstops::index(1));
        assert_eq!(1, Tabstops::index(9));

        assert_eq!(0b00001000, masks[3]);
        assert_eq!(0b00010000, masks[4]);

        assert!(!t.get(4));
        t.set(4);
        assert!(t.get(4));
        assert!(!t.get(3));

        t.reset(0);
        assert!(!t.get(4));

        t.set(4);
        assert!(t.get(4));
        t.unset(4);
        assert!(!t.get(4));

        // Unsetting a column with no tabstop should be a no-op, not a toggle.
        t.unset(4);
        assert!(!t.get(4));
    }

    // upstream test: "Tabstops: dynamic allocations"
    #[test]
    fn tabstops_dynamic_allocations() {
        let mut t = Tabstops {
            cols: 0,
            prealloc_stops: [0; prealloc_count],
            dynamic_stops: Vec::new(),
        };

        // Grow by less than one unit to verify the allocation rounds up.
        let cap = t.capacity();
        t.resize(cap + 5).unwrap();
        assert_eq!(cap + unit_bits, t.capacity());

        // Set something that was out of range of the first.
        t.set(cap + 4);
        assert!(t.get(cap + 4));
        assert!(!t.get(cap + 3));

        // Unsetting a column with no tabstop should be a no-op, not a toggle.
        t.unset(cap + 3);
        assert!(!t.get(cap + 3));

        // Growing again preserves existing stops and clears the new unit.
        t.resize(cap + unit_bits + 1).unwrap();
        assert!(t.get(cap + 4));
        assert!(!t.get(cap + unit_bits));

        // Prealloc still works
        assert!(!t.get(5));
    }

    // upstream test: "Tabstops: resize to existing capacity does not allocate"
    #[test]
    fn tabstops_resize_to_existing_capacity_does_not_allocate() {
        let mut t = Tabstops::init(prealloc_columns * 2, 0).unwrap();
        let ptr = t.dynamic_stops.as_ptr();
        t.resize(prealloc_columns * 2).unwrap();
        assert_eq!(ptr, t.dynamic_stops.as_ptr());
    }

    // upstream test: "Tabstops: interval"
    #[test]
    fn tabstops_interval() {
        let t = Tabstops::init(80, 4).unwrap();
        assert!(!t.get(0));
        assert!(t.get(4));
        assert!(!t.get(5));
        assert!(t.get(8));
    }

    // upstream test: "Tabstops: interval with zero columns"
    #[test]
    fn tabstops_interval_with_zero_columns() {
        let t = Tabstops::init(0, 8).unwrap();
        assert_eq!(0, t.cols);
    }

    // upstream test: "Tabstops: count on 80"
    #[test]
    fn tabstops_count_on_80() {
        // https://superuser.com/questions/710019/why-there-are-11-tabstops-on-a-80-column-console
        let t = Tabstops::init(80, 8).unwrap();
        let count: usize = (0..80).filter(|&i| t.get(i)).count();
        assert_eq!(9, count);
    }

    // upstream test: "Tabstops: resize alloc failure preserves state"
    #[test]
    fn tabstops_resize_alloc_failure_preserves_state() {
        let mut t = Tabstops::init(80, 8).unwrap();
        let original_cols = t.cols;

        // Trigger allocation failure when resizing beyond prealloc.
        FAIL_DYNAMIC_ALLOC.store(true, core::sync::atomic::Ordering::SeqCst);
        let result = t.resize(prealloc_columns * 2);
        assert_eq!(Err(AllocError::OutOfMemory), result);

        // cols should be unchanged after failed resize.
        assert_eq!(original_cols, t.cols);
    }
}
