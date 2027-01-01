# Normative Specification: Prangri Scene Graph, StranglerSeam, and Surface Gates

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9
* **Cross-References:** [Specs Index](./README.md) | [Morph Spec](./morph.md) | [Renderer Design](../design/renderer.md) | [GUI Audit](../design/gui.md) | [ADR-0001](../adr/0001-toolkit.md) | [ADR-0008](../adr/0008-abi-parity-and-snapshot-replay.md) | [ADR-0009](../adr/0009-morph.md) | [ADR-0011](../adr/0011-adaptive-fidelity-unification.md) | [ADR-0018](../adr/0018-graphics.md) | [Sharbh Surfaces Spec](https://github.com/Tantrh/sharbh/blob/main/specs/surfaces.md)

This specification defines the normative toolkit boundary for Prangri (`pn`). It links the desktop `StranglerSeam`, software fallback rules, and SBC display artifacts.

---

## 1. Display Boundary (`StranglerSeam`)

* Headless ViewModels and `UiIntent` commands stay free of windowing, GPU, and OS dependencies.
* Desktop hosts paint retained dirty regions and never repaint untouched panes during typing.
* Idle tabs and dormant shells tick at `0 Hz`.

## 2. Benchmark Gates (`W1`–`W5`)

* `W1`: Cold start, warm frame, and `0 Hz` dormant tick check.
* `W2`: Four-pane keystroke isolation (`500` keystrokes, zero untouched repaints).
* `W3`: `100,000`-line PTY flood, `50`-file diff, and throttled `AccessKit` commits (`10–15 Hz`).
* `W4`: `10,000` mixed-script glyph frames, `50` workspace morph cycles, and zero child WebViews.
* `W5`: Single `srx-web` bundle (`<= 2.0 MiB` gzip) and `<= 1.5 s` `WebGPU` to `Canvas2D` failover (`v0.3.0`).

Full threshold tables live in [design/renderer.md](../design/renderer.md) and [Sharbh specs/surfaces.md](https://github.com/Tantrh/sharbh/blob/main/specs/surfaces.md).

## 3. Low-Memory SBC Wing (`srx-sbc`)

* `probes/sbc/` holds the Wave 0 throwaway SBC probe (`main.sn`, `main.c`).
* `wave2/sbc/` holds the Wave 2 KMS/DRM parity core (`sbc.sn`, `abi/sbc.h`, `sbc_harness.c`).
* At startup, `srx-sbc` probes `DRM_FORMAT_C8` plus `GAMMA_LUT` and falls back to double-buffered `RGB565`.
* `abi/sbc.h` freezes the `ModuleSeam` C11 header with zero `cbindgen` usage.

## 4. Headless `StranglerSeam` Host (`crates/pn-seam`)

* `src/intent.rs`: bounded `IntentQueue` (`MAX_INTENT_QUEUE = 256`) rejecting re-entrant drains (`G11`).
* `src/arena.rs`: `FrameArena` (reset to `0` per frame), `PaneEpochArena` (`0` leaked observers across `50` morphs), and bounded LRU `AtlasSlab` (`W4`).
* `src/host.rs`: `RenderGuard` (`BufferRev` freeze during IME preedit, `0` periodic idle timers) and `SeamHost`.

## 5. Renderer IR and Surface Contracts (`crates/pn-core`)

* `src/display_list.rs`: closed ten-primitive `SrxDisplayList` (`MAX_DISPLAY_OPS = 65_536`, `MAX_CLIP_DEPTH = 32`), one-way `begin_sealed_safety()` cursor, and `RenderBackend` trait.
* `src/morph/`: unified zero-dependency `F0`–`F5` `MorphPolicyEngine` and `FidelityPolicyKernel`, `64 B` `TumblingHistogram`, inline `10`-entry transition ring, and `24`-theme APCA scrim table.
* `src/overlay.rs`: layered `OverlayDispatcher` (`INV-GUI-08` WebView occlusion and strict focus ownership). A higher-layer overlay occludes a WebView only when their rectangles intersect. A `SafetyModal` always occludes (fail-closed).
* `src/tv.rs`: `NormalizedTileGrid` with Tarjan SCC reachability (`VER-SURF-50`), `(row, col)` spanning tie-break, `60 s` stale retention (`VER-SURF-49`), and clamped OLED pixel shift.
* `src/a11y.rs`: `A11yNodeSpec` checks and `A11yCoalescer` (`0 ms` input flush, `<= 15 Hz` stream cap, and `BufferRev` CAS guard, `VER-SURF-06`).
* `src/telemetry.rs`: `UiTelemetrySink` and `RingTelemetrySink` with `K-INV-12` secret scrubbing, pinned startup records, and `1/s` device-lost throttling.

## 6. Software Compositor and Failover (`crates/pn-render`)

* `src/surface.rs`: bounded `RgbaSurface` (`3840 x 2160` max, integer source-over blending, `P6` PPM export), `RgbaAtlas`, and LRU `VectorTileCache`.
* `src/compositor/`: three-band `SoftwareCompositor` implementing `pn_core::RenderBackend` with strict clip stacks and damage-rectangle scissoring.
* `src/pacer.rs`: demand-driven `FramePacer` (`Interactive120Hz`, `InteractiveNative { refresh_mhz }` for `1–1,000 Hz` with nanosecond helpers, `15 Hz`, `2 Hz`, and `0 Hz` dormant with zero timers).
* `src/failover.rs`: `WebGpuFailoverMachine` (`<= 500 ms` reinit, `<= 1,500 ms` `Canvas2D` latch, `VER-SURF-44`).

## 7. Platform Boundary and Recovery (`crates/pn-platform`)

* `src/clipboard.rs`: clipboard quarantine (`INV-GUI-02`) stripping HTML tags/scripts/comments, blocking `SVG`, and validating raster image magic bytes.
* `src/shm.rs`: `PackedViewportFrameV1` seqlock reader (`MAX_SEQLOCK_RETRIES = 4`) retaining the last verified frame on contention. This module stays `#![forbid(unsafe_code)]` and maps no memory.
* `crates/pn-ffi/src/shm_reader.rs` (`--features shm-reader`, Linux and macOS): the only `PROT_READ` mapping. `ShmViewportReader::open` calls `shm_open(O_RDONLY)` and `mmap(PROT_READ, MAP_SHARED)`, then feeds `PackedViewportReader`.
  * The segment holds one `SrxPackedViewportHeaderPod` (`40` bytes) and the payload. The header `generation` word is the seqlock counter.
  * The leaf rejects names outside `/[A-Za-z0-9._-]{1,30}` and segments outside `41` to `MAX_SHM_SEGMENT_BYTES` bytes (`4 MiB` payload cap plus header, rounded up to `64 KiB`).
  * A stable header that declares a payload above the mapped capacity returns `SizeMismatch`. The leaf reads shared bytes only through atomics and unmaps on drop.
  * `crates/pn-ffi/tests/shm_reader_contract.rs` drives torn writes from a writer thread and a writer child process.
* `src/state.rs`: zero-dependency `UiStateStore` (`ui-state.v1.json`) with atomic writes, strict schema validation, and `.bak` rotation (`VER-SURF-29`).
* `src/recovery.rs`: CUJ 2 `GpuRecoveryController` (`3`-in-`60 s` resets, WAL flushes, `VulkanLavapipe`/`WARP`, `srx-tui`, non-zero exit, and dialog outcomes).
* `src/keymap.rs`: context-scoped `KeybindingResolver` isolating `SafetyModal` from global shortcuts, plus `GlyphRasterizer` (`Builtin8x16Rasterizer`).

## 8. Integrated Workbench and Verification CLI (`crates/pn-shell`)

* `src/workbench/`: `PrangriWorkbench` uniting `pn-core`, `pn-layout`, `pn-platform`, `pn-render`, `pn-sbc`, and `pn-seam` with strict dirty-pane damage isolation.
* `src/gates/`: unified 20-gate suite (`W1`–`W5`, `G11`–`G14`, `INV-GUI-02`, `INV-GUI-08`, `VER-SURF-06`, `VER-SURF-29`, `VER-SURF-36`, `VER-SURF-50`, `VER-SURF-66`, `VER-SURF-67`) emitting JSON verdicts.
* `src/bin/srx-gui.rs`: zero-dependency `srx-gui` CLI (`gates --json`, `preview-ppm`, `diff-ppm`, and `swatch-sheet`).

## 9. Layout, Signals, and Text Engine (`crates/pn-layout`)

* `src/tree.rs`: integer Flex/Split `LayoutTree` (`MAX_LAYOUT_NODES = 10_000`) and clamped `split_pane_rects`.
* `src/signals.rs`: owner-scoped reactive `SignalGraph` rejecting cycles fail-closed and disposing owners with zero leaks.
* `src/text.rs`: typed `ByteOffset`/`CharOffset`/`Utf16UnitOffset` conversions, CJK/ZWJ/BiDi line promotion, cell wrapping, and `O(log N)` `HeightIndex`.

## 10. Zero-`wgpu` Web Surface Adapter (`crates/pn-web`)

* `src/wgsl.rs`: static `GLYPH_GRID_WGSL` vertex/fragment shader contract (zero `@compute`, zero `naga`) and `32`-byte `GlyphInstance` packing.
* `src/canvas2d.rs`: deterministic three-band `Canvas2dBackend` implementing `pn_core::RenderBackend`.
* `src/dom.rs`: hidden IME textarea UTF-16 sync, counter-keyed ARIA live announcements, and direct `virtualized_find` text search.
* `src/security.rs`: Document vs. Worker CSP split, `SRX-WEB-E01`..`E05` fail-closed guards, `CameraGuard` teardown, `W5` bundle budget (`<= 2.0 MiB`), and `72 h` TV soak RSS slope check (`<= 120 MiB`).
* `src/host.rs`: `WebSurfaceHost` preserving `WebSessionState` across `GPUDevice.lost` failover from `WebGpu` to `Canvas2dFallback`.

## 11. Retained ADE Widget Primitives (`crates/pn-widgets`)

* `src/viewport.rs`: `VirtualViewport` wrapping `O(log N)` `HeightIndex`, minimal scroll reveal, and right-edge scrollbar emission.
* `src/editor.rs`: pull-based `CodeEditorWidget` painting only visible rows, promoting complex scripts to `ShapedRun`, emitting IME underlines, and implementing `A11yNodeSpec`.
* `src/diff.rs`: `UnifiedDiffWidget` computing summaries and painting non-color CVD sigils (`+`, `-`, `@`).
* `src/palette.rs`: deterministic fuzzy-ranked `CommandPaletteWidget` with wrapping roving selection and `Overlay` emission.
* `src/safety.rs`: sealed `SafetyCapsuleCard` (`[LOW]`/`[MED]`/`[HIGH]`/`[BLKD]`, `ShunyaDark` zero-shadow rule, `Alt+A` minimize, `APPROVAL_ESC_MICRO_HINT` paired with `OverlayDispatcher::pop_protected`) and `10-foot` TV `TileWallboardWidget` enforcing `5%` overscan inset and OLED pixel shift.
* `src/thread.rs`: `DensityProfile` (`Spacious`/`Compact`), typed `ThreadCard`, `ChangeProvenance`, and virtualized `ThreadTimelineWidget` for `ThreadFirst` and `IdeFull` morphs.

## 12. Visual Regression and Swatch Sheets (`crates/pn-diff`)

* `src/ppm.rs`: fail-closed binary `P6` PPM decoder (`maxval = 255`, `3840 x 2160` cap, comment skipping).
* `src/pixeldiff.rs`: deterministic `diff_surfaces` comparator with tight bounding boxes, JSON reports, and `render_diff_heatmap`.
* `src/swatch.rs`: `render_theme_swatch_sheet` and `audit_all_swatch_sheets` rendering all `48` `(theme, cvd_safe)` states with six core swatches and four sealed `SafetyCapsule` cards.

## 13. Shulni Runtime State Machines (`wave2/runtime`)

* `runtime.sn`: pure `! {}` Shulni ports of `FramePacer`, `WebGpuFailover`, `A11yCoalescer`, direct signed `I32` `OledShiftPod`, `GpuRecovery`, and `OverlayOcclusion`.
* `abi/runtime.h`: tracked `ModuleSeam` C11 header (`SRX_ABI_VERSION = 1u`) checked byte-for-byte against `srx-sn emit-c11`.
* `runtime_harness.c`: strict ISO C11 `-fsanitize=undefined` parity harness covering `while`-loop pacing, failover latches, `67 ms` stream throttling, `64`-tick OLED shifts, `3`-in-`60 s` recovery, and `INV-GUI-08` occlusion.

## 14. Shulni Layout Geometry (`wave2/layout`)

* `layout.sn`: pure `! {}` Shulni ports of signed `RectPod`, `InsetsPod`, nested `SplitPairPod`, point containment, rectangle intersection, clipping, inset saturation, `split_rect_2` remainder conservation, signed scroll clamping, and `5%` TV safe insets.
* `abi/layout.h`: tracked `ModuleSeam` C11 header (`SRX_ABI_VERSION = 1u`) checked byte-for-byte against `srx-sn emit-c11`.
* `layout_harness.c`: strict ISO C11 `-fsanitize=undefined` parity harness covering negative coordinates, disjoint clips, exact split conservation, `INT32_MIN`/`INT32_MAX` scroll bounds, and `1920 x 1080` TV overscan insets.

## 15. Shulni StranglerSeam State Machines (`wave2/seam`)

* `seam.sn`: pure `! {}` Shulni ports of `IntentQueueState` (`MAX_INTENT_QUEUE = 256`, non-reentrant drain), `FrameArenaState` (overflow-safe alloc and reset), `PaneEpochState` (`50`-morph zero-leak loop via `for`), and `RenderGuardState` (IME preedit freeze, pane repaint counters, dormant frame count).
* `abi/seam.h`: tracked `ModuleSeam` C11 header (`SRX_ABI_VERSION = 1u`) checked byte-for-byte against `srx-sn emit-c11`.
* `seam_harness.c`: strict ISO C11 `-fsanitize=undefined` parity harness verifying exact struct sizes and `G11`/`W4`/`VER-SURF-26` invariants.

## 16. Shulni Display-List and Pixel Math (`wave2/render`)

* `render.sn`: pure `! {}` Shulni ports of `DisplayListState` (`65_536` ops, `32`-level clip balance, band counters), integer source-over `argb_blend_source_over`, `fnv1a64` hash steps, `pixel_max_channel_delta`, and `diff_ratio_ppm`.
* `abi/render.h`: tracked `ModuleSeam` C11 header (`SRX_ABI_VERSION = 1u`) checked byte-for-byte against `srx-sn emit-c11`.
* `render_harness.c`: strict ISO C11 `-fsanitize=undefined` parity harness verifying clip balance, capacity overflow, exact alpha blending, FNV-1a 64-bit digest, and PPM diff ratios.

## 17. Shulni Platform Boundary and Telemetry Rate Limits (`wave2/platform`)

* `platform.sn`: pure `! {}` Shulni ports of `PackedViewportHeaderPod` seqlock validation (`MAX_SEQLOCK_RETRIES = 4`), clipboard byte/length/image magic quarantine (`INV-GUI-02`), `SafetyModal` keymap isolation, `ui-state.v1.json` header checks (`VER-SURF-29`), and `device_lost` burst rate limiting.
* `abi/platform.h`: tracked `ModuleSeam` C11 header (`SRX_ABI_VERSION = 1u`) checked byte-for-byte against `srx-sn emit-c11`.
* `platform_harness.c`: strict ISO C11 `-fsanitize=undefined` parity harness verifying exact struct sizes, FNV-1a header hash, torn-read exhaustion, SVG blocking, shortcut isolation, and telemetry burst throttling.

## 18. Shulni Retained Widget Geometry and Ranking (`wave2/widgets`)

* `widgets.sn`: pure `! {}` Shulni ports of `ViewportScrollState`, proportional `ScrollbarThumbPod`, `UnifiedDiff` CVD sigils and `DiffSummaryPod`, `PaletteSelectionState` roving wrap, `FuzzyScoreState` ranking steps, `SafetyCapsule` tag lengths, and `tv_tile_cell_rect` (`5%` overscan plus OLED shift).
* `abi/widgets.h`: tracked `ModuleSeam` C11 header (`SRX_ABI_VERSION = 1u`) checked byte-for-byte against `srx-sn emit-c11`.
* `widgets_harness.c`: strict ISO C11 `-fsanitize=undefined` parity harness verifying exact struct sizes, signed scroll clamps, `16 px` minimum scrollbar thumb, diff summaries, fuzzy scoring parity, and `1920 x 1080` TV tile geometry.

## 19. Shulni Text Classification, Wrapping, and Height Index (`wave2/text`)

* `text.sn`: pure `! {}` Shulni ports of complex-script promotion, terminal cell width, `UTF-8`/`UTF-16` scalar lengths, continuation byte checks, `CellWrapState`, and uniform `HeightIndex` lookup and visible range math.
* `abi/text.h`: tracked `ModuleSeam` C11 header (`SRX_ABI_VERSION = 1u`) checked byte-for-byte against `srx-sn emit-c11`.
* `text_harness.c`: strict ISO C11 `-fsanitize=undefined` parity harness verifying combining/CJK/emoji paths, surrogate rejection, cell wrap transitions, and `100_000`-line height indexing.

## 20. UTF-8 `GlyphSlab` Offsets and Offline Snapshot Replay (`ADR-0008`)

* `DisplayOp::GlyphSlab` offsets migrate from character counts to validated UTF-8 byte offsets (`is_char_boundary`) across `pn-render`, `pn-widgets`, and `pn-shell`.
* `SoftwareCompositor` exposes read-only getters for `glyph_text`, `shaped_runs`, and `atlases` for offline inspection.
* `srx-gui dump-state` and `srx-gui replay --events` (`PN-F-033`) emit bounded RFC 8259 JSON (`schema_version: 1`, `max_bytes = 65_536`, `max_ops = 1_024`, `max_events = 1_024`, `max_file_bytes = 262_144`) reusing `gates::write_json_escaped`, `scrub_k_inv_12`, and `pn-platform::state::JsonParser`. Runtime renderer crates remain parser-free.

## 21. `OverlayDispatcher` Hit-Test and Occlusion Contract (`ADR-0012`)

Per proposed [ADR-0012](../adr/0012-testing.md) and [Sharbh ADR-0028](https://github.com/Tantrh/sharbh/blob/main/adr/0028-testing.md), `crates/pn-shell/tests/hittest_and_overlay.rs` validates Band 2 pointer and focus routing:

* **Modal scrim absorption:** Clicks on active modal cards must stop propagation before reaching scrim dismissal handlers.
* **Band 2 occlusion order:** Topmost overlay entries own pointer hit-testing and focus dispatch; lower layers receive zero unintended events.
* **Deterministic compositor diffs:** Render hit-test frames through `pn-render::SoftwareCompositor` and compare bounded state and pixel deltas via `pn-diff`.
* **Shulni lock file:** `.srx/shulni.lock` holds one line formatted as `sha=<40-hex-commit>` with a trailing newline and zero comments.
* **Preserved gates:** Keep `.srx/gates.yaml` (`20` core and `8` adoption gates) unchanged.

## 22. `Gfx-M1` Policy and `Gfx-M2` Foundations (`ADR-0018`)

Per accepted [ADR-0018](../adr/0018-graphics.md) and `PN-F-041`:

* **`pn-core::shader_pack`:** Pure-data canonical `sn-shader` `EnvelopeV1` parser (`target`, `cost_receipt`, optional `payload_utf8`/`payload_b64`, `<= 80 KiB`, nesting depth `<= 16`) and static-cap validator (`schema_ver == 1`, `no_fast_math == true`, lowercase 64-hex digests, `source_bytes <= 16_384`, `weighted_ir_ops <= 256`, `texture_samples == 0` for `Layer0BgV1` and `<= 8` for `BuiltinPostFxV1`, `uniform_bytes <= 256`, `local_bytes <= 1_024`, `payload_bytes <= 65_536`, `max_loop_trip <= 16`). Cryptographic verification stays outside `pn-core`.
* **`pn-render::optical::graph`:** Five-pass `RenderGraphPlan` (`BackgroundPass`, `ChromePass`, `GlyphGridPass`, `OverlayPass`, `SealedSafetyPass`), split `VramAccounting`, and bounded `OffscreenPool` (`Target <= 48 MiB`, `120`-frame idle retention, `deferred_reclaim` on fence timeout, exact-byte reclaim on completed fences).
* **Safety and refresh invariants:** `SealedSafety` pauses `BackgroundPass` user shaders, clears `BackgroundPass` to `bg_canvas`, and forces `SealedSafetyPass` opaque and SDR clamped. `GlyphGridPass` stays SDR clamped. Refresh rates above `Target 144 Hz` disable Dual Kawase blur in `ChromePass`.
