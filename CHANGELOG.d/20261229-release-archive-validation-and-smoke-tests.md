**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Added pure-Rust ZIP central-directory validation (`validate_zip_entries`) rejecting traversal paths, drive prefixes, control or BiDi characters, ZIP64 sentinels, oversized central directories, and Unix non-regular entries before extraction.
- Added unit tests covering archive path checks, synthetic ZIP traversal and symlink rejection, `tar` symlink rejection, musl vs non-musl `pn-gui` smoke contracts, and `v0.1.0-alpha.N` prerelease tag routing.

### Fixed

- Strengthened `validate_tar_entries` in `crates/pn-xtask/src/release.rs` to cap entry count at `MAX_DIR_ENTRIES` and reject symlinks, hardlinks, devices, FIFOs, and sockets via `tar -tvzf`.
- Replaced `.is_file()` checks in `cmd_smoke` with `is_real_file` so extracted symlinks cannot satisfy binary, header, or receipt checks.
