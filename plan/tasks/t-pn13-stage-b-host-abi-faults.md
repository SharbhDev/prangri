<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-13b"
key = "t-pn13-stage-b-host-abi-faults"
kind = "task"
title = "Implement OsSurfaceLeafV1 C11 header, FfiFaultRing, native fonts, and mobile/TV leaves"
status = "done"
priority = "p1"
epic = "e-pn13-pn-kit-host-abi"
depends_on = ["t-pn13-stage-a-pn-kit-atlas-pack"]

[ext]
milestone = "v0.3.0"
```

# Task: Stage B `OsSurfaceLeafV1`, `FfiFaultRing`, Native Fonts, and Surface Leaves

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Add tracked `crates/pn-ffi/abi/pn_host.h` (`PN_HOST_ABI_VERSION = 1u`) with C11 `_Static_assert` and Rust `size_of`/`offset_of!` mirrors.
* Implement allocation-free `FfiFaultRing` (`2_048 B`, `Target`) with sticky `first_fault` and `8` per-leaf circuit breakers.
* Add opt-in `--features native-fonts` providers (`CoreText`, `Fontconfig`/`FreeType` zero-`zbus`, `DirectWrite`) falling back to `Rom8x16Provider`.
* Add feature-gated mobile, tablet, and TV `OsSurfaceLeafV1` adapters extending `DesktopHost`.
