# Prangri Flat-Slab C11 and Shulni ABI Specification

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-23
* **References:** [ADR-0004](../adr/0004-shulni-evolution.md) | [ADR-0008](../adr/0008-abi-parity-and-snapshot-replay.md) | [ADR-0009](../adr/0009-morph.md) | [ADR-0011](../adr/0011-adaptive-fidelity-unification.md) | [Morph Spec](./morph.md) | [SBC Spec](./sbc.md) | [Architecture](./../design/architecture.md) | [P-06 Shulni](../principles/shulni.md)

This specification defines the handle-indexed flat-slab C11 ABI shared between **Shulni (`.sn`)** modules under `wave2/` and future Rust host calls inside `pn-ffi`.

## 1. Versioning and Header Rules (`G16`)

1. Every emitted header defines `#define SRX_ABI_VERSION 1u`.
2. Zero `cbindgen` usage (`MPL-2.0` excluded under `P-01`).
3. Every `wave2/<mod>/abi/<mod>.h` header is checked into Git and verified byte-for-byte with `diff -u` in `.github/workflows/ci.yml`.
4. Every struct includes `_Static_assert` checks for both total byte size and every field offset.
5. `crates/pn-ffi` (`#![deny(unsafe_code)]`) mirrors every assertion with `core::mem::size_of` and `core::mem::offset_of!`.

## 2. Shared Flat-Slab Slice Handle

All ten Wave 2 modules share the exact 16-byte handle-indexed slab descriptor:

| Field | C Type | Offset | Role |
| :--- | :--- | ---: | :--- |
| `arena_id` | `uint32_t` | `0` | Identifies the owning arena slab. |
| `offset` | `uint32_t` | `4` | Byte offset from slab base. |
| `len` | `uint32_t` | `8` | Valid byte count within the slab. |
| `reserved` | `uint32_t` | `12` | Must be zero in `SRX_ABI_VERSION = 1u`. |

## 3. Active Wave 2 ABI Modules

| Module | Header | Primary POD Types | Core Entry Points |
| :--- | :--- | :--- | :--- |
| `wave2/sbc` | `wave2/sbc/abi/sbc.h` | `srx_PlaneCaps_t`, `srx_SwapchainSpec_t`, `srx_DirtyRowSpan_t`, `srx_DamageRect_t`, `srx_LayoutMetricsPod_t`, `srx_SafetyBadgePod_t`, `srx_FrameSwapState_t` | `sn_sbc_select_format`, `sn_sbc_pack_rgb565`, `sn_sbc_coalesce_row_span`, `sn_sbc_safety_badge`, `sn_sbc_swap_*` |
| `wave2/runtime` | `wave2/runtime/abi/runtime.h` | `srx_FramePacerState_t`, `srx_FailoverState_t`, `srx_A11yCoalescerState_t`, `srx_OledShiftPod_t` (`int32_t dx, dy`), `srx_GpuRecoveryState_t` | `sn_pacer_*`, `sn_failover_*`, `sn_a11y_*`, `sn_tv_oled_shift`, `sn_recovery_*`, `sn_overlay_*` |
| `wave2/layout` | `wave2/layout/abi/layout.h` | `srx_RectPod_t`, `srx_InsetsPod_t`, `srx_SplitPairPod_t` | `sn_rect_*`, `sn_split_rect_2`, `sn_scroll_clamp_signed`, `sn_tv_safe_inset_rect` |
| `wave2/seam` | `wave2/seam/abi/seam.h` | `srx_IntentQueueState_t`, `srx_IntentOpResult_t`, `srx_FrameArenaState_t`, `srx_FrameAllocResult_t`, `srx_PaneEpochState_t`, `srx_RenderGuardState_t` | `sn_intent_queue_*`, `sn_frame_arena_*`, `sn_epoch_*`, `sn_guard_*` |
| `wave2/render` | `wave2/render/abi/render.h` | `srx_DisplayListState_t`, `srx_RenderBandKind`, `srx_DisplayOpKind`, `srx_DisplayListStatus` | `sn_dl_*`, `sn_argb_blend_source_over`, `sn_fnv1a64_*`, `sn_pixel_max_channel_delta`, `sn_diff_ratio_ppm` |
| `wave2/web` | `wave2/web/abi/web.h` | `srx_BrowserCapsPod_t`, `srx_WebBundleMetricsPod_t`, `srx_CameraGuardState_t`, `srx_CameraRequestResult_t`, `srx_ImeCaretState_t`, `srx_AriaLiveState_t` | `sn_web_validate_*`, `sn_web_check_*`, `sn_web_camera_*`, `sn_web_ime_*`, `sn_web_aria_*` |
| `wave2/platform` | `wave2/platform/abi/platform.h` | `srx_PackedViewportHeaderPod_t`, `srx_SeqlockReaderState_t`, `srx_SeqlockStepResult_t`, `srx_KeyChordPod_t`, `srx_TelemetryRateState_t`, `srx_TelemetryDecision_t` | `sn_shm_*`, `sn_clip_*`, `sn_keymap_resolve_default`, `sn_ui_state_validate_header`, `sn_telemetry_*` |
| `wave2/widgets` | `wave2/widgets/abi/widgets.h` | `srx_ViewportScrollState_t`, `srx_ScrollbarThumbPod_t`, `srx_DiffSummaryPod_t`, `srx_PaletteSelectionState_t`, `srx_FuzzyScoreState_t`, `srx_TileCellPod_t` | `sn_viewport_*`, `sn_diff_*`, `sn_palette_*`, `sn_fuzzy_*`, `sn_safety_risk_tag_len`, `sn_tv_tile_cell_rect` |
| `wave2/text` | `wave2/text/abi/text.h` | `srx_CellWrapState_t`, `srx_CellWrapStepResult_t`, `srx_LineYLookupPod_t`, `srx_VisibleRangePod_t` | `sn_text_is_complex_codepoint`, `sn_text_display_cell_width`, `sn_text_utf16_len`, `sn_text_utf8_len`, `sn_text_wrap_*`, `sn_text_height_uniform_*` |
| `wave2/slab` | `wave2/slab/abi/slab.h` | `srx_SlabHandlePod_t`, `srx_SlabRegionPod_t`, `srx_SlabTableState_t`, `srx_SlabAllocResult_t`, `srx_SlabArenaCursor_t`, `srx_SlabArenaAllocResult_t`, `srx_MarshalFrameBatchPod_t` | `sn_slab_table_*`, `sn_slab_arena_*`, `sn_slab_region_valid`, `sn_slab_marshal_frame_batch` |

## 4. Panic, UB, and `SN-PREREQ-2` Rules

1. Compile all emitted C11 code with `-std=c11 -pedantic-errors -Wall -Wextra -Werror -ffp-contract=off -fsanitize=undefined`.
2. Never pass raw host pointers or unvalidated heap graphs across the C11 boundary at `120 Hz`.
3. `crates/pn-ffi::trampoline::srx_ffi_invoke_guarded` wraps every Rust-to-C callback with `std::panic::catch_unwind` to block unwinding across `extern "C"`.
4. Upstream prerequisites `SN-PREREQ-1`, `SN-PREREQ-2`, and `SN-PREREQ-3` are closed (`plan/epics/e-pn03-shulni-prereqs.md`).
5. Under `--features link-wave2`, `crates/pn-ffi/build.rs` invokes `SRX_SN_BIN emit-c11` on all ten Wave 2 modules, verifies each header byte-for-byte, and archives `libprangri_wave2.a` for live dual-run differential parity tests in `crates/pn-ffi/tests/dual_run_parity.rs`. Under `--features link-wave3`, `crates/pn-ffi/build.rs` runs `pkg-lock --check` and `pkg-emit-c11` on all ten Wave 3 packages (`pn_seam`, `pn_core`, `pn_widgets`, `pn_layout`, `pn_render`, `pn_platform`, `pn_diff`, `pn_web`, `pn_sbc`, `pn_shell`), verifies each header byte-for-byte, and archives `libprangri_wave3.a` for live dual-run tests in `crates/pn-ffi/tests/wave3_dual_run_parity.rs` and `pn-wave3-soak`. Default `pn-ffi` builds stay standalone without `srx-sn` or a C compiler.
6. `pn-ffi-bench` (under `--features link-wave2`) benchmarks `12,000` zero-allocation `120 Hz` flat-slab marshaling frames (`64` aligned slab ops plus handle check and `FNV-1a` frame seal) and fails closed if `p99` reaches `8,333 us`.
7. `crates/pn-ffi/src/os_leaf.rs` implements the pure-Rust `ADR-0006` contract (`WaylandTextInputV3`, UTF-16 surrogate guard, `1x`-DPI grid hint, and editable `AccessKit` throttle).

## 5. Wave 3 Multi-Module Shulni Packages

* `wave3/pn_seam/`: multi-module `sn.toml` package (`sn.lock`, tracked `abi/pn_seam.h`, and `pn_seam_harness.c`) implementing mutable `IntentRing256`, `FrameSlab4096`, and `ObserverTable64` (`Handle<U64>`) contracts against `G11` and `W4`.
* `wave3/pn_core/`: multi-module `sn.toml` package (`sn.lock`, tracked `abi/pn_core.h`, and `pn_core_harness.c`) implementing mutable `SignalGraph64` (`G12`), `OverlayStack32` (`INV-GUI-08`), `TvGrid16` (`VER-SURF-50` and `VER-SURF-49`), `fidelity.sn` (`FidelityPolicyState_t`, `296 B`), `theme.sn` (`OklabQ16Pod_t`, `16 B`, fixed-point `Q16.16` APCA-W3 and Machado OKLab LUTs), and `theme_pack.sn` (`ThemePackHeaderOut_t`, `24 B`, `ThemePackV1` `PNT1` wire codec, `FNV-1a` checksum, untrusted anti-spoof admission gate, and integer sRGB basis-point compositor).
* `wave3/pn_render/`: adds `pacer_deadline_core` clock-regression guard and additive `16 B` `srx_pacer__NativeFramePacerState_t` plus `srx_pacer__NativeDeadlineResult_t` (`SRX_ABI_VERSION = 1u`).
* `wave3/pn_shell/`: sets `TOTAL_PRANGRI_GATES = 22` matching `G17-adaptive-fidelity` and `G18-optical-safety`.
* `wave3/pn_widgets/`: multi-module `sn.toml` package (`sn.lock`, tracked `abi/pn_widgets.h`, and `pn_widgets_harness.c`) with `viewport.sn`, `diff.sn`, `palette.sn`, `safety.sn`, and `editor.sn` covering all `6/6` widgets (`VirtualViewport128`, `UnifiedDiff64`, `Palette32`, `SafetyCapsuleState`, `TileWallboard`, `CodeEditor128`).
* `wave3/pn_layout/`: multi-module `sn.toml` package (`sn.lock`, tracked `abi/pn_layout.h`, and `pn_layout_harness.c`) covering `VER-SURF-36` (typed UTF-8/Char/UTF-16 offsets, complex classification, cell wrap, `O(log N)` `HeightIndex128`) and `G12` (`SplitOut8` integer split).
* `wave3/pn_render/`: multi-module `sn.toml` package (`sn.lock`, tracked `abi/pn_render.h`, and `pn_render_harness.c`) implementing `FramePacerState` (`0 Hz` dormant idle), `WebGpuFailoverState` (`VER-SURF-44`), `TileCache32` bounded LRU eviction, `sdf.sn` (`SdfRectPod_t` `16 B`, `SdfInsetOut_t` `20 B`, `SdfBlendOut_t` `8 B`, integer half-pixel SDF AA, shadow coverage, and single-pass fill+border blending), `glyph_atlas.sn` (`GlyphPageShelf_t` `24 B`, `GlyphShelfAllocOut_t` `8 B`, `GlyphAtlasPlanOut_t` `16 B`, `GlyphAtlasState_t` `120 B`, shelf-packed `R8` atlas allocation with pinned page `0` and whole-page LRU eviction), and `optical.sn` (`OpticalScissorOut_t` `20 B`, `OpticalFootprintOut_t` `32 B`, `OpticalPipelineState_t` `120 B`, `OpticalPassPlanOut_t` `56 B`, Phase-B `F5 Optical` Dual Kawase policy, scissor, footprint, and channel math; `109/109` functions, `62/62` obligations, `21,562 B` raw / `8,960 B` gzip Wasm).
* `wave3/pn_platform/`: multi-module `sn.toml` package (`sn.lock`, tracked `abi/pn_platform.h`, and `pn_platform_harness.c`) implementing `GpuRecovery16`, `ShmReaderState` seqlock with `FNV-1a`, clipboard quarantine (`INV-GUI-02`), and `KeymapTable32` with `SafetyModal` isolation.
* `wave3/pn_diff/`: multi-module `sn.toml` package (`sn.lock`, tracked `abi/pn_diff.h`, and `pn_diff_harness.c`) implementing streaming `PixelDiffAcc` (`FNV-1a`, exact bbox, heatmap ARGB), binary `P6` `PpmBuf256` header parser, and `48`-state `SwatchRectOp` emitter (`VER-SURF-66`).
* `wave3/pn_web/`: multi-module `sn.toml` package (`sn.lock`, tracked `abi/pn_web.h`, and `pn_web_harness.c`) implementing `CameraGuard32` (`SRX-WEB-E05`), `DomBridge256` (UTF-16 caret sync, monotonic ARIA seq, bounded `Cmd+F` scan), and `security.sn` (`SRX-WEB-E01`..`E03`, W5 bundle budget, TV soak slope guard).
* `wave3/pn_sbc/`: multi-module `sn.toml` package (`sn.lock`, tracked `abi/pn_sbc.h`, and `pn_sbc_harness.c`) implementing `RGB565`/`C8Palette256`, age-2 `DirtyGrid64`, `FocusRing8` SCC, `AnsiBuf64` key decoder, `G14` budget evaluator, and `SbcSwapState`.
* `wave3/pn_shell/`: multi-module `sn.toml` package (`sn.lock`, tracked `abi/pn_shell.h`, and `pn_shell_harness.c`) implementing `PostureState`, `ShellModalState`, `WorkbenchState` geometry and frame steps, and `GateSuiteState` (`10/10` Prangri runtime crates hosted).
* `crates/pn-ffi/src/rollback.rs`: `SRX_CORE_BACKEND=rust|shulni|dual` runtime rollback switch paired with `pn-wave3-soak`, covering all 10 Wave 3 packages (`pn_seam`, `pn_core`, `pn_layout`, `pn_widgets`, `pn_render`, `pn_platform`, `pn_diff`, `pn_web`, `pn_sbc`, `pn_shell`).
* Backend Tier 2 `wasm32` gate (`SN-PREREQ-3`): CI compiles all 10 `wave2/*` modules and all 10 `wave3/*` packages to valid `.wasm` artifacts with zero `wgpu`/`naga` references and total `gzip -9` size at or below `2,097,152` bytes (`69,997 B` gzip total, `156,959 B` raw, `pn_web.wasm` `3,073 B` gzip, `pn_sbc.wasm` `4,949 B` gzip, `pn_shell.wasm` `3,449 B` gzip under `SHULNI_SHA=044356fe73ef2a94bd230aff1846b688c59ccc30`). All `10` Wave 2 modules (`169/169` functions, `60/60` obligations), all `10` Wave 3 packages (`500/500` functions, `941/941` obligations), and `examples/shulni/` (`5/5` functions) pass `sn-verify --strict-no-trap` (`0` unknown, `0` refuted). All `10` `wave3/*/*_cpp23_smoke.cpp` harnesses and `crates/pn-ffi/abi/pn_host_cpp23_check.cpp` include their headers directly with zero caller shims and pass under strict `C++23` and `UBSan`.

## 6. `SBC_SLAB` Parity Scope and Overlay Safety (`ADR-0008`)

1. Preserve all frozen `SRX_ABI_VERSION = 1u` struct layouts (`srx_overlay__OverlayStack32_t = 592u`, `srx_intent__IntentItem_t = 8u`, `srx_res_* = 16u/24u`, `srx_res_tv__TvGrid16_tv__TvErr_t = 232u`).
2. Append `sn_overlay__overlay_pop_protected` and guard `sn_overlay__overlay_dismiss` against `OverlayLayer::SafetyModal` in `wave3/pn_core`. Reconstruct bounds diagnostics caller-side inside `pn-ffi` with zero parallel `_diag` wrappers.
3. Scope `DualVerify` (`pn-wave3-soak`, `100_000` max iterations, `0` mismatches) and submodule retirement strictly to fixed `SBC_SLAB` limits (`IntentRing256`, `FrameSlab4096`, `ObserverTable64`, `SignalGraph64`, `OverlayStack32`, `TvGrid16`, `CodeEditor128`, `UnifiedDiff64`, `Palette32`). Keep `DESKTOP_ARENA` Rust-authoritative until a later slab-backed ABI wave.
4. Select internal Wave 3 core oracles via `SRX_CORE_BACKEND=rust|shulni|dual`, keeping `SRX_GUI_BACKEND=gpui|srx-sbc` reserved for host UI shells.
