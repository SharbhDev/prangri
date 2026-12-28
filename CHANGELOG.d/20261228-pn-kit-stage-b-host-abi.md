**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add tracked C11/C23 six-surface host ABI header `crates/pn-ffi/abi/pn_host.h` (`PN_HOST_ABI_VERSION = 1u`) and standalone layout check `crates/pn-ffi/abi/pn_host_check.c`.
* Add allocation-free `FfiFaultRing` (`2_048 B`, `Target`) with sticky `first_fault` and `8` per-leaf fail-closed circuit breakers in `crates/pn-ffi/src/fault_ring.rs`.
* Add `#[repr(C)]` mirrors, compile-time `size_of`/`offset_of!` assertions, fail-closed vtable validation, and `catch_unwind` wrappers (`OsLeafBridgeV1`) in `crates/pn-ffi/src/host_abi.rs`.
* Add opt-in `--features native-fonts` zero-`zbus` providers (`CoreText`, `Fontconfig`/`FreeType`, `DirectWrite`) with `Rom8x16Provider` fallback in `crates/pn-ffi/src/fonts/`.
* Add opt-in `--features surface-leaves` mobile, tablet, and `10-foot` TV adapters (`clamp_safe_insets`, UTF-16 IME sync, `5%` overscan, Tarjan SCC focus, `ReadOnly` text posture) in `crates/pn-ffi/src/surfaces/`.

### Changed

* Mark `t-pn13-stage-b-host-abi-faults`, `e-pn13-pn-kit-host-abi`, and `design/pn-kit-and-host-abi.md` complete (`Implemented`) and update the `FfiFaultEntry` snippet to the zero-padding 32-byte field order.
