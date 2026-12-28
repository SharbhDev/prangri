**Author:** Rishav Kumar
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Return `None` from `SelectionModel::contiguous_range` when the span ends at `u32::MAX`. A half-open `Range<u32>` cannot represent that end, and the old result was an empty range for a one-item selection.
