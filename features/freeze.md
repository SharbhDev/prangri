# Prangri Pre-Preview Feature Freeze and Anti-Features

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Frozen (`v0.0.1` Baseline)
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-22
* **References:** [Features Index](./README.md) | [YAML Ledger](./ledger.yaml) | [Plan Backlog](../plan/README.md)

This ledger freezes the `41` committed Prangri features (`PN-F-001`–`PN-F-041`) and `10` permanently refused anti-features (`PN-AF-001`–`PN-AF-010`). Changes require an ADR in [adr/README.md](../adr/README.md).

## 1. Frozen Features (`PN-F-001`–`PN-F-041`)

| ID | Feature | Owner | Wave | Status |
| :--- | :--- | :--- | :--- | :--- |
| `PN-F-001` | Bounded non-reentrant `IntentQueue` (`MAX = 256`) | `pn-seam` | `0.0.1` | `done` |
| `PN-F-002` | Resettable `FrameArena` and `PaneEpochArena` | `pn-seam` | `0.0.1` | `done` |
| `PN-F-003` | Bounded LRU `AtlasSlab` cache | `pn-seam` | `0.0.1` | `done` |
| `PN-F-004` | `RenderGuard` with `BufferRev` IME freeze | `pn-seam` | `0.0.1` | `done` |
| `PN-F-005` | Closed 10-primitive `SrxDisplayList` IR (`ADR-0014` border and radius fields) | `pn-core` | `0.0.1` | `done` |
| `PN-F-006` | Band 2 `OverlayDispatcher` (`INV-GUI-08`) | `pn-core` | `0.0.1` | `done` |
| `PN-F-007` | `NormalizedTileGrid` with Tarjan SCC (`VER-SURF-50`) | `pn-core` | `0.0.1` | `done` |
| `PN-F-008` | `A11yCoalescer` (`0 ms` input, `<= 15 Hz` stream) | `pn-core` | `0.0.1` | `done` |
| `PN-F-009` | `RingTelemetrySink` with `K-INV-12` scrub | `pn-core` | `0.0.1` | `done` |
| `PN-F-010` | Integer Flex/Split `LayoutTree` (`MAX = 10,000`) | `pn-layout` | `0.0.1` | `done` |
| `PN-F-011` | Cycle-breaking reactive `SignalGraph` | `pn-layout` | `0.0.1` | `done` |
| `PN-F-012` | Typed `Byte`/`Char`/`Utf16` offsets & `HeightIndex` | `pn-layout` | `0.0.1` | `done` |
| `PN-F-013` | Clipboard quarantine (`INV-GUI-02`, no `SVG`) | `pn-platform` | `0.0.1` | `done` |
| `PN-F-014` | `PROT_READ` SHM seqlock (`MAX_RETRIES = 4`) | `pn-platform` | `0.0.1` | `done` |
| `PN-F-015` | Atomic `UiStateStore` with `.bak` rotation | `pn-platform` | `0.0.1` | `done` |
| `PN-F-016` | CUJ 2 `GpuRecoveryController` (`3`-in-`60 s`) | `pn-platform` | `0.0.1` | `done` |
| `PN-F-017` | Context-scoped `KeybindingResolver` modal trap | `pn-platform` | `0.0.1` | `done` |
| `PN-F-018` | 3-band `SoftwareCompositor` & LRU `VectorTileCache` | `pn-render` | `0.0.1` | `done` |
| `PN-F-019` | Demand-driven `FramePacer` (`0 Hz` dormant) | `pn-render` | `0.0.1` | `done` |
| `PN-F-020` | `WebGpuFailoverMachine` (`<= 1.5 s` latch) | `pn-render` | `0.0.1` | `done` |
| `PN-F-021` | Clean-room `8x16` monochrome font ROM (`95` ASCII + box) | `pn-sbc` | `0.0.1` | `done` |
| `PN-F-022` | `DirtyGrid` + `1,000`-frame ping-pong swapchain (`G13`) | `pn-sbc` | `0.0.1` | `done` |
| `PN-F-023` | `48`-state `RGB565`/`C8` WCAG/CVD audit (`G13`) | `pn-sbc` | `0.0.1` | `done` |
| `PN-F-024` | Wave 2 `sbc.sn` + tracked `abi/sbc.h` (`G16`) | `wave2/sbc` | `0.0.1` | `done` |
| `PN-F-025` | Zero-`wgpu` `GLYPH_GRID_WGSL` + `Canvas2dBackend` | `pn-web` | `0.0.1` | `done` |
| `PN-F-026` | DOM IME/ARIA/find bridge & `VER-SURF-67` CSP | `pn-web` | `0.0.1` | `done` |
| `PN-F-027` | `VirtualViewport`, `CodeEditorWidget`, `UnifiedDiffWidget` | `pn-widgets` | `0.0.1` | `done` |
| `PN-F-028` | `CommandPaletteWidget`, `SafetyCapsuleCard`, `TileWallboardWidget` | `pn-widgets` | `0.0.1` | `done` |
| `PN-F-029` | Binary `P6` PPM decoder, `pixeldiff`, heatmap, swatch sheets | `pn-diff` | `0.0.1` | `done` |
| `PN-F-030` | `PrangriWorkbench` & `20`-gate `srx-gui` CLI | `pn-shell` | `0.0.1` | `done` |
| `PN-F-031` | Physical `512 MiB` Pi Zero 2 W `G14` validation | `pn-sbc` | `0.2.0` | `planned` |
| `PN-F-032` | `< 200 LOC` OS CJK IME/`1x`-DPI spike + `pn-ffi` leaf | `pn-ffi` | `0.2.0` | `done` |
| `PN-F-033` | Lean offline `dump-state` and `replay` CLI (`ADR-0008`) | `pn-shell` | `0.1.0` | `done` |
| `PN-F-034` | Layer 1 widget primitives, sealed `PaintContext`, `C8` `37..=52`, `DisplayListCellBackend` | `pn-widgets` | `0.2.0` | `done` |
| `PN-F-035` | Core controls (`TextField`, `ActionList`, `SplitTabStrip`) & `pn-web` ARIA mirror | `pn-widgets` | `0.2.0` | `done` |
| `PN-F-036` | Factorized showcase runner & `VER-SURF-68` component catalog gate | `pn-shell` | `0.2.0` | `done` |
| `PN-F-037` | Allocation-free adaptive fidelity unification, `SealedSafety`, APCA scrim LUT, and Wave 3 `.sn` parity (`ADR-0011`) | `pn-core` | `0.0.1` | `done` |
| `PN-F-038` | Scoped `deny.desktop-host.toml`, `publish = false`, and opt-in `desktop-host` manifest (`ADR-0013`) | `pn-ffi` | `0.2.0` | `done` |
| `PN-F-039` | CPU-first concrete `DesktopHost` spike, `SRX_GUI_BACKEND=prangri`, and three-OS CI (`ADR-0013`) | `pn-ffi` | `0.2.0` | `done` |
| `PN-F-040` | Public unstable desktop preview: `pn-kit` `window`, `pn-desktop`, `pn-gui`, hello-world, and first-hour receipt (`ADR-0016`) | `pn-kit` | `0.1.0-alpha` | `done` |
| `PN-F-041` | `Gfx-M1` graphics policy and `Gfx-M2` pure-data foundations: `shader_pack`, `RenderGraphPlan`, `VramAccounting`, and `OffscreenPool` (`ADR-0018`) | `pn-core`, `pn-render` | `0.0.1` | `done` |

## 2. Refused Anti-Features (`PN-AF-001`–`PN-AF-010`)

| ID | Refused Anti-Feature | Reason |
| :--- | :--- | :--- |
| `PN-AF-001` | Embedded Chromium / Electron / WebView primary shell | Breaks `<= 32 MiB` SBC and `<= 180 MiB` desktop budgets; expands CVE surface. |
| `PN-AF-002` | Linking `wgpu` or `naga` inside `pn-web` `wasm32` | Blows `<= 2.0 MiB` gzip cap and degrades browser `Cmd+F`/IME/ARIA. |
| `PN-AF-003` | Bundling `OFL-1.1` or `Bitstream-Vera` font binaries | Outside the closed SPDX allowlist (`P-01`). |
| `PN-AF-004` | Linking `GPL`, `AGPL`, `LGPL`, `MPL-2.0`, or `cbindgen` | Violates clean-room `Apache-2.0` license boundary (`P-01`). |
| `PN-AF-005` | Commercial royalties for embedded SBC/MCU deployments | Directly refutes the `Apache-2.0` Misery-Floor wedge against `Slint`/`Qt`. |
| `PN-AF-006` | Unscoped `unsafe` blocks inside pure logic crates | Violates `#![forbid(unsafe_code)]` and `pn-ffi` leaf isolation (`P-02`). |
| `PN-AF-007` | Periodic `60 Hz`/`120 Hz` timers when UI is dormant | Violates `0 Hz` tickless idle contract (`P-07`). |
| `PN-AF-008` | Permanent dual Rust and `.sn` module implementations | Guarantees divergence and double bug surface (`P-06`). |
| `PN-AF-009` | Client-side `.js`/`.mjs` scripts on `prangri.dev` | Breaks permanent `0 B JS` and `script-src 'none'` policy. |
| `PN-AF-010` | Publishing `Target` budgets as `Measured` benchmarks | Violates epistemic honesty (`P-04`). |
