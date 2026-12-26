# Wave 3 Post-Soak Rust Oracle Submodule Retirement Plan

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Proposed
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-26`
* **References:** [ADR-0004](../adr/0004-shulni-evolution.md) | [ADR-0008](../adr/0008-abi-parity-and-snapshot-replay.md) | [Roadmap](./roadmap.md) | [Agentic UI Hardening](./agentic-ui-hardening.md) | [Feature Backlog](../plan/README.md) | [ABI Spec](../specs/abi.md)

---

## 1. Purpose and Entry Criteria (Satisfied)

This plan governs post-soak deletion of duplicate Rust oracle submodules after Wave 3 Shulni (`.sn`) migration.

Six prerequisite commits are merged on `main`:

* `ea09602`: `ADR-0008` Stage 3 guarded `wave3/pn_core` overlay ABI, migrated `GlyphSlab` byte offsets, and added offline `dump-state` and `replay` CLI commands.
* `f7e2e37`: Aligned `wave3/pn_diff/src/pixeldiff.sn` `diff_ratio_ppm` with ceiling division to match `crates/pn-diff/src/pixeldiff.rs`.
* `125c2b7`: Updated `pn-wave3-soak` `SafetyModal` checks for `ADR-0008`.
* `73ed628`: Added `Alt+A` (`ACT_MINIMIZE_SAFETY`) in `wave3/pn_platform` and `OverlayState::Minimized` in `wave3/pn_core` with `592u` struct layout frozen.
* `125f561`: Added `srx-sbc` shadow host cutover (`crates/pn-ffi/examples/srx_sbc_shadow.rs`, `tests/sbc_shadow_cutover.rs`, and CI `SRX_CORE_BACKEND=dual` checks).
* `04086aa`: Added `srx-gui` shadow host cutover (`crates/pn-ffi/examples/srx_gui_shadow.rs`, `tests/gui_shadow_cutover.rs`, and CI `SRX_CORE_BACKEND=dual` checks).

Measured post-cutover soak evidence (`Measured (macOS, SRX_CORE_BACKEND=dual SRX_SN_BIN=/opt/homebrew/bin/srx-sn cargo run --release --manifest-path crates/pn-ffi/Cargo.toml --features link-wave3 --bin pn-wave3-soak -- --iters 100000)`):

* Iterations: `100,000` across all `10` Wave 3 packages with `0` mismatches and `passed=true`.
* Frame latency: `p99_us=34` against the `8,333 us` `Target` (`120 Hz`).
* Operation counts: `1,500,000` `seam_ops`, `2,500,000` `core_ops`, `1,600,000` `layout_ops`, `3,900,000` `widget_ops`, `1,300,000` `render_ops`, `1,200,000` `platform_ops`, `3,600,000` `diff_ops`, `1,300,000` `web_ops`, `1,700,000` `sbc_ops`, and `1,400,000` `shell_ops`.

Measured `SN-PREREQ-3` 20-package `wasm32` audit (`Measured (macOS, /opt/homebrew/bin/srx-sn emit-wasm + pkg-emit-wasm --locked, gzip -9)`):

* Wave 2 subtotal (`10` modules): `42,467 B` raw / `20,507 B` gzip.
* Wave 3 subtotal (`10` packages): `139,451 B` raw / `61,843 B` gzip.
* Combined total (`20` artifacts): `181,918 B` raw / `82,350 B` gzip against the `2,097,152 B` (`2.0 MiB`) `Target` (`0` `wgpu`/`naga` strings, valid `0061736d01000000` magic).

Dual-run parity and shadow cutover status under `cargo test --manifest-path crates/pn-ffi/Cargo.toml --features link-wave2,link-wave3`:

* Wave 2 parity tests: `10/10` passed.
* Wave 3 parity tests: `14/14` passed.
* `srx-sbc` shadow cutover tests (`sbc_shadow_cutover`): `3/3` passed.
* `srx-gui` shadow cutover tests (`gui_shadow_cutover`): `3/3` passed.
* Shadow CLIs (`SRX_CORE_BACKEND=dual`): `srx-sbc-shadow` (`workloads`, `audit-themes` `44` states, `g14-check`) and `srx-gui-shadow` (`gates` `22/22`, `workbench-probe`, `dump-state --safety-modal`) passed with `0` mismatches.
* CI remediation (`9ea7e9b`) verified `pn-xtask`, `cargo-deny`, `pn-site`, `ubuntu-latest`, and `rust-macos-latest` green on the shadow cutover baseline (`macos-latest` was cancelled by a concurrent push).

---

## 2. Retirement Boundary (`SBC_SLAB` vs. `DESKTOP_ARENA`)

Per [ADR-0004](../adr/0004-shulni-evolution.md) and [ADR-0008](../adr/0008-abi-parity-and-snapshot-replay.md), Wave 3 retirement follows four rules:

* Bootstrap workspace crates stay `#![forbid(unsafe_code)]` with zero external dependencies until host binaries cut over to `pn-ffi`.
* Only `SBC_SLAB`-bounded state-machine submodules qualify for Wave 3 retirement: `IntentRing256`, `FrameSlab4096`, `ObserverTable64`, `SignalGraph64`, `OverlayStack32`, `TvGrid16`, `CodeEditor128`, `UnifiedDiff64`, `Palette32`, and bounded Wave 3 POD modules in `pn_render`, `pn_platform`, `pn_diff`, `pn_web`, `pn_sbc`, and `pn_shell`.
* `DESKTOP_ARENA` capacities stay Rust-authoritative until a later slab-backed ABI wave. This includes `10,000` signals, `50,000` editor lines, `100,000` viewport and height lines, full-frame `RgbaSurface` and PPM decode, `SrxDisplayList`, `A11yCoalescer`, `scrub_k_inv_12`, `morph.rs`, `snapshot.rs`, `replay.rs`, `wgsl.rs`, and `font.rs`.
* Each retired submodule keeps **one authoritative implementation** (`P-06`). Delete the duplicate Rust logic in the same wave once host cutover and one shadow soak cycle pass.

---

## 3. Cutover Flow

```mermaid
flowchart LR
    S1["1. Parity Prerequisites"] --> S2["2. pn-ffi Host Cutover"]
    S2 --> S3["3. Shadow Soak Cycle"]
    S3 --> S4["4. Delete Rust Oracle"]
    S4 --> S5["5. Tag Rollback Point"]
```

---

## 4. Pre-Cutover Parity Prerequisites

Close these three items before executing Wave 3B or Wave 3C deletion pull requests:

1. **Complete:** Added `OverlayState::Minimized` (`overlay_set_minimized`, `overlay_is_minimized`, and `overlay_restore_minimized_safety_modal`) in `wave3/pn_core/src/overlay.sn` using `FLAG_TRAPS_FOCUS` and `FLAG_MINIMIZED` bits with `sizeof(srx_overlay__OverlayStack32_t) == 592u` frozen.
2. **Complete:** Added the `Alt+A` (`MinimizeSafetyModal`, action `8`) binding under `KeyContext::SafetyModal` in `wave3/pn_platform/src/keymap.sn` to match `crates/pn-platform/src/keymap.rs`.
3. **Landed (shadow soak active) for `srx-sbc` and `srx-gui`:** `srx_sbc_shadow.rs`, `sbc_shadow_cutover.rs`, `srx_gui_shadow.rs`, `gui_shadow_cutover.rs`, and CI `SRX_CORE_BACKEND=dual` checks run both hosts behind `SRX_CORE_BACKEND=rust|shulni|dual`. Complete one shadow release cycle per [roadmap.md](./roadmap.md) before Wave 3A–3D deletion PRs.

---

## 5. Exact Submodule Retirement Matrix

| Wave | Rust Source Path | Wave 3 `.sn` Counterpart | Classification | Deletion Precondition |
| :--- | :--- | :--- | :--- | :--- |
| Wave 3A (`t-pn05-migrate-seam`) | `crates/pn-seam/src/intent.rs` | `wave3/pn_seam/src/intent.sn` | Split (SBC Retirable / Desktop Retained) | Host cutover and shadow soak; keep thin `DrainError` / `RefCell` callback adapter. |
| Wave 3A (`t-pn05-migrate-seam`) | `crates/pn-seam/src/arena.rs` | `wave3/pn_seam/src/arena.sn` | Split (SBC Retirable / Desktop Retained) | Host cutover and shadow soak; retain dynamic desktop `FrameArena`. |
| Wave 3A (`t-pn05-migrate-seam`) | `crates/pn-seam/src/host.rs` | `wave3/pn_seam/src/epoch.sn` | Split (SBC Retirable / Desktop Retained) | Host cutover and shadow soak; keep thin `StranglerSeam` trait adapter. |
| Deferred | `crates/pn-seam/src/posture.rs` | None | Rust-Authoritative Retained | Keep UTF-8 `sanitize_lane_b_text` and posture validators in Rust. |
| Wave 3B (`t-pn05-migrate-layout-core`) | `crates/pn-core/src/overlay.rs` | `wave3/pn_core/src/overlay.sn` | Split (SBC Retirable / Desktop Retained) | `Minimized` parity complete; gate on host cutover and retain modal metadata and strings. |
| Wave 3B (`t-pn05-migrate-layout-core`) | `crates/pn-core/src/tv.rs` | `wave3/pn_core/src/tv.sn` | `SBC_SLAB` Retirable | Host cutover and shadow soak on `TvGrid16` Tarjan SCC and OLED shift. |
| Wave 3B (`t-pn05-migrate-layout-core`) | `crates/pn-layout/src/signals.rs` | `wave3/pn_core/src/signals.sn` | Split (SBC Retirable / Desktop Retained) | Host cutover and shadow soak; retain `10,000`-node desktop graph. |
| Wave 3B (`t-pn05-migrate-layout-core`) | `crates/pn-layout/src/tree.rs` | `wave3/pn_layout/src/flex.sn` | Split (SBC Retirable / Desktop Retained) | Host cutover and shadow soak; retain dynamic flex tree. |
| Wave 3B (`t-pn05-migrate-layout-core`) | `crates/pn-layout/src/text.rs` | `wave3/pn_layout/src/text.sn`, `wave3/pn_layout/src/heights.sn` | Split (SBC Retirable / Desktop Retained) | Host cutover and shadow soak; retain `100,000`-line `HeightIndex`. |
| Deferred | `crates/pn-core/src/display_list.rs`, `a11y.rs`, `telemetry.rs`, `morph.rs` | None | Rust-Authoritative Retained | Keep display list, A11y coalescer, secret scrubber, and morph policy in Rust. |
| Wave 3C | `crates/pn-render/src/pacer.rs`, `failover.rs` | `wave3/pn_render/src/pacer.sn`, `failover.sn`, `cache.sn` | `SBC_SLAB` Retirable | Host cutover and shadow soak. |
| Deferred | `crates/pn-render/src/compositor.rs`, `surface.rs` | None | Rust-Authoritative Retained | Keep software compositor and full-frame `RgbaSurface` in Rust. |
| Wave 3C | `crates/pn-platform/src/recovery.rs`, `shm.rs`, `clipboard.rs`, `keymap.rs` | `wave3/pn_platform/src/recovery.sn`, `shm.sn`, `clipboard.sn`, `keymap.sn` | `SBC_SLAB` Retirable | `Alt+A` (`MinimizeSafetyModal`, action `8`) parity complete; gate on host cutover. |
| Deferred | `crates/pn-platform/src/state.rs` | None | Rust-Authoritative Retained | Keep bounded `JsonParser` and RFC 8259 escaper in Rust. |
| Wave 3C | `crates/pn-diff/src/pixeldiff.rs`, `swatch.rs` | `wave3/pn_diff/src/pixeldiff.sn`, `swatch.sn` | `SBC_SLAB` Retirable | Ceiling-division parity (`f7e2e37`) complete; gate on host cutover. |
| Wave 3C | `crates/pn-diff/src/ppm.rs` | `wave3/pn_diff/src/ppm.sn` | Split (SBC Retirable / Desktop Retained) | Retire `PpmBuf256` SBC path; retain full-frame desktop PPM decode. |
| Wave 3C | `crates/pn-web/src/dom.rs`, `security.rs` | `wave3/pn_web/src/camera.sn`, `dom.sn`, `security.sn` | `SBC_SLAB` Retirable | Host cutover and shadow soak. |
| Deferred | `crates/pn-web/src/wgsl.rs`, `canvas2d.rs`, `host.rs` | None | Rust-Authoritative Retained | Keep WebGPU shader contract, Canvas2D fallback, and web host in Rust. |
| Wave 3C | `crates/pn-sbc/src/color.rs`, `grid.rs`, `input.rs`, `display.rs` | `wave3/pn_sbc/src/color.sn`, `grid.sn`, `input.sn`, `display.sn` | `SBC_SLAB` Retirable | `srx-sbc` cutover and physical Pi Zero 2 W check. |
| Deferred | `crates/pn-sbc/src/font.rs`, `blitter.rs`, `theme.rs`, `scene.rs`, `seam.rs`, `bin/srx-sbc.rs` | None | Rust-Authoritative Retained | Keep clean-room font ROM, blitter, theme tokens, scene, and binary in Rust. |
| Wave 3D (`t-pn05-migrate-widgets`) | `crates/pn-widgets/src/viewport.rs`, `diff.rs`, `palette.rs`, `safety.rs`, `editor.rs` | `wave3/pn_widgets/src/viewport.sn`, `diff.sn`, `palette.sn`, `safety.sn`, `editor.sn` | Split (SBC Retirable / Desktop Retained) | Host cutover; retain `50,000`/`100,000`-line desktop limits and `SrxDisplayList` painters. |
| Deferred | `crates/pn-widgets/src/plan.rs`, `thread.rs`, `usage.rs` | None | Rust-Authoritative Retained | Keep widgets without Wave 3 `.sn` parity in Rust. |
| Wave 3D (`t-pn05-migrate-widgets`) | `crates/pn-shell/src/workbench.rs`, `gates.rs` | `wave3/pn_shell/src/posture.sn`, `modals.sn`, `workbench.sn`, `gates.sn` | Split (SBC Retirable / Desktop Retained) | Host cutover; retain compositor driver, `snapshot.rs`, `replay.rs`, and `bin/srx-gui.rs`. |

---

## 6. Per-PR Deletion Checklist and Rollback Protocol

Run all commands below before merging any Wave 3A–3D deletion pull request:

1. Run `cargo test --workspace` and `cargo run --bin srx-gui -- gates --json` (`22/22` gates pass).
2. Run `SRX_SN_BIN=/opt/homebrew/bin/srx-sn cargo clippy --manifest-path crates/pn-ffi/Cargo.toml --features link-wave2,link-wave3 --all-targets -- -D warnings`.
3. Run `SRX_SN_BIN=/opt/homebrew/bin/srx-sn cargo test --manifest-path crates/pn-ffi/Cargo.toml --features link-wave2,link-wave3`.
4. Run `SRX_CORE_BACKEND=dual SRX_SN_BIN=/opt/homebrew/bin/srx-sn cargo run --release --manifest-path crates/pn-ffi/Cargo.toml --features link-wave3 --bin pn-wave3-soak -- --iters 100000` (`0` mismatches, `p99_us < 8333` `Target`).
5. Confirm `srx-sn pkg-emit-wasm --locked` total gzip size stays at or below `2,097,152 B` (`Target`).
6. Run `cargo xtask` checks (`abi`, `docs`, `plan`, `agents`, `gates`, `changelog`, `sbom --check`, `site`) and `pn-site check --repo .`.

Rollback rules:

* Before deleting a Rust duplicate, set `SRX_CORE_BACKEND=rust` and restart to return immediately to the Rust oracle.
* After a pull request deletes a Rust duplicate, rollback checks out or reverts to the signed pre-deletion release tag per [ADR-0008](../adr/0008-abi-parity-and-snapshot-replay.md).
