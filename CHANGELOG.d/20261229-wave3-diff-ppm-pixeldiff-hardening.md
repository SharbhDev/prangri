**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Aligned `wave3/pn_diff/src/ppm.sn` magic delimiters, comment control-byte checks, unterminated comments, and token delimiters with `pn-diff::decode_ppm`.
* Added overflow-free 96-bit ratio math, bounding-box saturation, and counter saturation to `wave3/pn_diff/src/pixeldiff.sn`.
* Added C23, C++23, and dual-run parity tests for these `wave3/pn_diff` edge cases.
