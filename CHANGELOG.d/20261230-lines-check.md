# Warn About New Large Source Files

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Added `cargo xtask lines check`. It warns about a new hand-written source file over 800 lines.
* Added the check to the `pre-commit` hook and to CI. A warning does not fail the run.
