# Miri Slow Tests

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Changed

* Miri now skips the showcase golden hash test, because it can exceed the CI job limit.
* Miri now runs the `ActionList` cap test with smaller inputs that still exceed both caps.
* Normal test runs do not change.
