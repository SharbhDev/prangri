# Read-Only Shared-Memory Viewport Leaf in `pn-ffi`

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Added the `pn-ffi --features shm-reader` leaf. It maps a named viewport segment `PROT_READ` on Linux and macOS and feeds `PackedViewportReader`.
* Added contract tests that reject torn writes from a writer thread and from a writer child process.
