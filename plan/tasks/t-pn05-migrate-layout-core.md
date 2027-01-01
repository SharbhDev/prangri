<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-05b"
key = "t-pn05-migrate-layout-core"
kind = "task"
title = "Migrate pn-layout and pn-core IR into .sn with parity"
status = "todo"
priority = "p1"
epic = "e-pn05-sn-core-migration"
depends_on = ["t-pn05-migrate-seam"]

[ext]
milestone = "v0.2.0"
```

# Task: Migrate pn-layout and pn-core IR into Shulni

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Todo
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Pass bit-exact dual-run parity on `G12`, `VER-SURF-36`, `VER-SURF-50`, and `INV-GUI-08`, then retire duplicate Rust core modules (`P-06`).

## Progress

* Landed multi-module `wave3/pn_core` (`G12`, `INV-GUI-08`, `VER-SURF-50`), `wave3/pn_layout` (`VER-SURF-36` UTF-8/UTF-16 offsets, complex classification, cell wrap, `O(log N)` `HeightIndex`, and `G12` multi-pane integer splits), `wave3/pn_render` (`FramePacerState`, `WebGpuFailoverState`, and `TileCache32` LRU cache), `wave3/pn_platform` (`GpuRecovery16`, `ShmReaderState`, clipboard quarantine, and `KeymapTable32`), `wave3/pn_diff` (`PixelDiffAcc`, binary `P6` `PpmBuf256`, and `44`-state `SwatchRectOp`), `wave3/pn_web` (`CameraGuard32`, `DomBridge256`, and `security.sn`), `wave3/pn_sbc` (`C8Palette256`, `DirtyGrid64`, `FocusRing8`, `AnsiBuf64`, `G14` budget, and `SbcSwapState`), and `wave3/pn_shell` (`PostureState`, `ShellModalState`, `WorkbenchState`, and `GateSuiteState`; `10/10` runtime crates hosted).
* Verified bit-exact dual-run parity (`pn_core_dual_run_matches_rust_oracle`, `pn_layout_dual_run_matches_rust_oracle`, `pn_render_dual_run_matches_rust_oracle`, `pn_platform_dual_run_matches_rust_oracle`, `pn_diff_dual_run_matches_rust_oracle`, `pn_web_dual_run_matches_rust_oracle`, `pn_sbc_dual_run_matches_rust_oracle`, `pn_shell_dual_run_matches_rust_oracle`) and `wave3/pn_diff` ceiling-division parity (`f7e2e37`).
* Completed `100,000`-iteration 10-package `pn-wave3-soak` (`Measured (macOS, SRX_CORE_BACKEND=dual SRX_SN_BIN=/opt/homebrew/bin/srx-sn cargo run --release --manifest-path crates/pn-ffi/Cargo.toml --features link-wave3 --bin pn-wave3-soak -- --iters 100000)`): `2,500,000` `core_ops`, `1,600,000` `layout_ops`, `1,300,000` `render_ops`, `1,200,000` `platform_ops`, `3,600,000` `diff_ops`, `1,300,000` `web_ops`, `1,700,000` `sbc_ops`, `1,400,000` `shell_ops`, `0` mismatches, `p99_us=34 < 8,333 us` `Target`.
* Landed `Alt+A` and `OverlayState::Minimized` parity (`73ed628`), `srx-sbc` and `srx-gui` shadow cutovers (`125f561`, `04086aa`), and passed the `20`-package `SN-PREREQ-3` `wasm32` audit (`Measured (macOS, srx-sn emit-wasm + pkg-emit-wasm --locked, gzip -9)`: `181,918 B` raw / `82,350 B` gzip vs. `2,097,152 B` `Target`). Post-soak Rust oracle retirement stays gated per [wave3-oracle-retirement.md](../../design/wave3-oracle-retirement.md).
* Graduated `crates/pn-core/src/theme_lut.rs` (`Q16.16` APCA-W3 and Machado OKLab LUTs, `3,660 B` ROM) into `wave3/pn_core/src/theme.sn` (`OklabQ16Pod_t`, `16 B`), passing `sn-verify --strict-no-trap` (`104/104` functions, `261/261` obligations) and bit-exact dual-run parity (`pn_core_theme_lut_dual_run_bit_exact`).
* Graduated `crates/pn-render/src/sdf.rs` (integer `Q8` half-pixel SDF AA, rounded shadow coverage, and single-pass fill+border blending) into `wave3/pn_render/src/sdf.sn` (`SdfRectPod_t` `16 B`, `SdfInsetOut_t` `20 B`, `SdfBlendOut_t` `8 B`), passing `sn-verify --strict-no-trap` (`54/54` functions, `48/48` obligations) and `pn_render_sdf_dual_run_bit_exact`.
* Graduated `crates/pn-core/src/theme_pack.rs` (`ThemePackV1` `PNT1` wire codec, `FNV-1a` checksum, untrusted anti-spoof admission gate, and `composite_srgb_bps`) into `wave3/pn_core/src/theme_pack.sn` (`ThemePackHeaderOut_t`, `24 B`), passing `sn-verify --strict-no-trap` (`114/114` functions, `301/301` obligations) and bit-exact dual-run parity (`pn_core_theme_pack_dual_run_bit_exact`).
* Wired `theme.sn`, `theme_pack.sn`, and `sdf.sn` into `pn-wave3-soak` and split `theme_cases.rs` out of `seam_core_widgets_cases.rs` (`< 800` lines). Completed `5,000`-iteration `SRX_CORE_BACKEND=dual` soak (`Measured (macOS, SRX_CORE_BACKEND=dual SRX_SN_BIN=/tmp/shulni-pinned/target/debug/srx-sn cargo run --release --manifest-path crates/pn-ffi/Cargo.toml --features link-wave3 --bin pn-wave3-soak -- --iters 5000)`): `265,000` `core_ops`, `85,000` `render_ops`, `0` mismatches, `p99_us=202 < 8,333 us` `Target`.
* Graduated `crates/pn-render/src/glyph_atlas/` (shelf-packed multi-page `R8` atlas control plane with pinned page `0` and whole-page LRU eviction) into `wave3/pn_render/src/glyph_atlas.sn` (`GlyphPageShelf_t` `24 B`, `GlyphShelfAllocOut_t` `8 B`, `GlyphAtlasPlanOut_t` `16 B`, `GlyphAtlasState_t` `120 B`), passing `sn-verify --strict-no-trap` (`83/83` functions, `48/48` obligations), `pn_render_glyph_atlas_dual_run_bit_exact`, and `5,000`-iteration `SRX_CORE_BACKEND=dual` soak (`Measured (macOS, SRX_CORE_BACKEND=dual SRX_SN_BIN=/tmp/shulni-pinned/target/debug/srx-sn cargo run --release --manifest-path crates/pn-ffi/Cargo.toml --features link-wave3 --bin pn-wave3-soak -- --iters 5000)`): `130,000` `render_ops`, `0` mismatches, `p99_us=44 < 8,333 us` `Target`.
* Graduated `crates/pn-render/src/optical/` and `ShaderFaultBreaker`/`OffscreenTargetBudget` policy (`F5 Optical` scissor clip, checked quarter-res footprint, Dual Kawase channel math, opaque scrim composite, and one-strike breaker) into `wave3/pn_render/src/optical.sn` (`OpticalScissorOut_t` `20 B`, `OpticalFootprintOut_t` `32 B`, `OpticalPipelineState_t` `120 B`, `OpticalPassPlanOut_t` `56 B`), passing `sn-verify --strict-no-trap` (`109/109` functions, `62/62` obligations), `pn_render_optical_dual_run_bit_exact`, and `5,000`-iteration `SRX_CORE_BACKEND=dual` soak (`Measured (macOS, SRX_CORE_BACKEND=dual SRX_SN_BIN=/tmp/shulni-pinned/target/debug/srx-sn cargo run --release --manifest-path crates/pn-ffi/Cargo.toml --features link-wave3 --bin pn-wave3-soak -- --iters 5000)`): `165,000` `render_ops`, `0` mismatches, `p99_us=46 < 8,333 us` `Target`.
