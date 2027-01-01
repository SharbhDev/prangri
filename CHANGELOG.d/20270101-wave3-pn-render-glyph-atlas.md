**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

- Graduated the bounded multi-page `R8` glyph atlas control plane (`crates/pn-render/src/glyph_atlas/`) into pure `@no_trap` Shulni module `wave3/pn_render/src/glyph_atlas.sn` (`GlyphPageShelf_t` `24 B`, `GlyphShelfAllocOut_t` `8 B`, `GlyphAtlasPlanOut_t` `16 B`, `GlyphAtlasState_t` `120 B`, `render_glyph_atlas_verify`), passing `sn-verify --strict-no-trap` (`83/83` functions, `48/48` obligations).
- Updated `wave3/pn_render/abi/pn_render.h`, `.srx/abi-golden.yaml`, `pn_render_harness.c`, `pn_render_cpp23_smoke.cpp`, CI `fmt --check` steps, `specs/abi.md`, and `plan/tasks/t-pn05-migrate-layout-core.md`.
- Added safe `pn-ffi` bindings in `crates/pn-ffi/src/wave3/render.rs`, `crates/pn-ffi/tests/abi_parity/wave3_render_layouts.rs`, bit-exact dual-run parity test `pn_render_glyph_atlas_dual_run_bit_exact`, and zero-allocation `pn-wave3-soak` coverage while keeping `VERSION` at `0.0.1`.
