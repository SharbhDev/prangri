# Prangri Six-Surface and Developer Journeys

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Reference
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-22
* **References:** [Prangri Vision](./prangri.md) | [Renderer Design](./renderer.md) | [SBC Design](./sbc.md) | [Feature Matrix](../features/matrix.md)

This document traces eight concrete end-to-end journeys across developers, end users, and all six Prangri surfaces.

---

## 1. First-Time Evaluator Runs Local Proofs (`v0.0.1`)

* **Given:** A Rust engineer clones `Tantrh/prangri` on macOS, Linux, or Windows with zero GPU setup.
* **When:** They run `cargo test --workspace`, `cargo run --bin srx-gui -- gates --json`, and `cargo run --release --manifest-path crates/pn-site/Cargo.toml -- check --repo .`.
* **Then:** All `20` gates pass, deterministic PNG proofs emit under `dist/`, and `pn-site check` confirms zero `.js`, zero broken links, valid plan DAG, and exact brand token parity.

## 2. `120 Hz` Desktop Editing Under Concurrent PTY Flood (`CUJ 1`)

* **Given:** A developer runs a four-pane workbench (large Rust file, `srx-pty`, 50-file diff, rail) with `AccessKit` active.
* **When:** A build floods `100,000` ANSI lines while the user types at `10 Hz` with active CJK IME `preedit`.
* **Then:** `W2` guarantees untouched panes never repaint; `W3` targets `p99 <= 12 ms` (`Target`); `BufferRev` freezes during `preedit`; `AccessKit` flushes input at `0 ms` and coalesces streams to `<= 15 Hz`.

## 3. GPU-Less Host and Repeated Device-Lost Recovery (`CUJ 2`)

* **Given:** A host lacks a hardware GPU or records `3` GPU resets inside `60 s`.
* **When:** `GpuRecoveryController` trips.
* **Then:** Dirty drafts flush to WAL, startup/fallback metadata pins outside the rotating log ring (`K-INV-12` scrubbed), and the host steps down cleanly (`VulkanLavapipe`/`WARP` -> `srx-tui` -> explicit attach command) without dropping `srxd` sessions.

## 4. `512 MiB` ARM SBC KMS/DRM Deployment (`G14`)

* **Given:** An operator deploys `srx-sbc` on a `512 MiB` Raspberry Pi Zero 2 W without Mesa `Lavapipe`.
* **When:** `srx-sbc` probes `drmModeGetPlane` at startup.
* **Then:** It selects `DRM_FORMAT_C8` + `GAMMA_LUT` or falls back to double-buffered `RGB565`, renders clean-room `8x16` glyphs with sealed Safety Capsules, idles ticklessly at `0 Hz` (`0` timers), and targets `<= 32 MiB` `VmRSS` (`Measured` gate planned in `e-pn02`).

## 5. Single-Bundle Browser Boot and `WebGPU` Failover (`CUJ 3`)

* **Given:** A user opens the web workspace in Chromium, Firefox, or Safari.
* **When:** `GPUDevice.lost` fires twice during an active PTY session.
* **Then:** The zero-`wgpu` bundle (`<= 2.0 MiB` gzip, `Target`) keeps native `Cmd+F`, IME, clipboard, and ARIA via DOM chrome, latches `Canvas2dBackend` in `<= 1.5 s` (`Target`), and preserves `WebSessionState` under strict CSP (`VER-SURF-67`).

## 6. Read-Only `10-Foot` TV Wallboard (`CUJ 4`)

* **Given:** An operator launches TV kiosk mode on `1080p` or `4K`.
* **When:** The wallboard runs for `72 h` with D-pad navigation.
* **Then:** `NormalizedTileGrid` enforces `<= 2 Hz` updates, `5%` overscan inset, clamped OLED pixel shift, `64 pt` focus targets, `60 s` stale retention (`VER-SURF-49`), and Tarjan SCC focus reachability (`VER-SURF-50`).

## 7. Hostile Clipboard and `SafetyModal` Containment (`INV-GUI-02`/`08`)

* **Given:** A user pastes untrusted HTML/SVG bytes while a `SafetyModal` opens above an embedded view.
* **When:** `pn-platform` and `OverlayDispatcher` process the input.
* **Then:** Clipboard quarantine strips tags/scripts/comments, blocks `SVG`, and validates raster magic bytes. Band 2 `SafetyModal` strictly occludes underlying views, displays `[HIGH]`/`[BLKD]` sigils, and traps global shortcuts inside `KeybindingResolver`.

## 8. Crate-to-`.sn` Shadow-Parity Migration and Rollback (`P-06`)

* **Given:** Upstream Shulni completes `SN-PREREQ-1` and `SN-PREREQ-2`.
* **When:** A contributor ports pure logic from `pn-layout` into `.sn` behind the `pn-ffi` flat-slab C11 ABI.
* **Then:** CI runs dual-run equivalence across all `20+` gates (asserting identical layout rects and FNV-1a digests), flips default behind a one-restart rollback switch during soak, and deletes the duplicate Rust logic once soak completes.
