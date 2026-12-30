# Patched `zbus` and `zvariant` in Desktop Lockfiles

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Update `zbus` to `5.19.2` and `zvariant` to `5.15.2` in the `pn-desktop` and `pn-ffi` lockfiles.
* This update fixes `RUSTSEC-2026-0740` and `RUSTSEC-2026-0741`, which made the Linux desktop `cargo deny` step fail.
* Remove the obsolete `RUSTSEC-2026-0724` ignore from the `pn-desktop`, `pn-ffi`, and `pn-kit` scoped `cargo deny` configurations.
