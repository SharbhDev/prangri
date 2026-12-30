# Miri Megapixel Test Skip

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Changed

* Miri now skips the 1001x1001 pixel test in `pn-diff`, because it can exceed the CI job limit. Normal test runs still execute it.
