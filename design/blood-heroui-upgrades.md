# Prangri (`pn`) Staged BloodHeroUI-Derived Upgrades

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Implemented
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-27
* **References:** [Component Architecture](./component-architecture.md) | [Renderer](./renderer.md) | [Architecture](./architecture.md) | [Landscape](./landscape.md) | [Workflows](./workflows.md) | [ADR-0004](../adr/0004-shulni-evolution.md) | [Workspace Rules](../AGENTS.md)

---

## Overview

This document specifies three staged pull requests for **Prangri (`pn`)**, derived from a clean-room study of `Porabuild/BloodHeroUI` v0.1.3 on `Blood` 0.0.23. The design applies across all six surfaces: `Desktop`, `Web-Canvas`, `Web-ARIA`, `Mobile / Tablet`, `TV 10-foot`, and `512 MiB SBC`.

It is re-baselined against `origin/main` (`60ccb6a`), which already ships:

* `28` prior dossiers (`design/landscape.md` already fixed to `Apache-2.0`) and `.agents/skills/dossier-audit/SKILL.md` (`6` frameworks).
* `M1` primitives (`5327b0b`), `M2` controls including `ActionList` (`d3c506a`), and `GlyphSlab` UTF-8 byte alignment (`11fa1fc`).
* `C8Palette` slots `37..=52` with OKLab `delta_e_ok` and `audit_all_component_tokens` inside `crates/pn-sbc/src/theme.rs`.
* `SoftwareCompositor::new_with_tile_budget` inside `crates/pn-render/src/compositor.rs`.

This plan keeps [component-architecture.md](./component-architecture.md) as the sole `M0`–`M4` authority and `crates/pn-ffi` as the single `#![deny(unsafe_code)]` crate ([ADR-0004](../adr/0004-shulni-evolution.md)).

1. **PR 1 — Dossier, Governance Sync, and `component-architecture.md` Amendment (Docs-Only):** Add `dossiers/blood-heroui/README.md` (`28 -> 29`), sync counts, land this doc, and amend `component-architecture.md` for remaining unlanded items.
2. **PR 2 — Core, Focus/Overlay, and `SoftwareCompositor` Hardening:** Add `pn-core::text_fold::fold_char`, folded palette and `ActionList` filtering, `FocusModality`, `mount_generation >= 1`, `LocalEditGuard`, `pn-render` feature isolation, allocation cleanup, Stage A fast paths, and `srx-gui bench-compositor --json`.
3. **PR 3 — Pure-Rust Verification Hardening:** Add integer `fg_iou_ppm` to `pn-diff`, two-tick `0 Hz` `settle` to `pn-shell`, `CountingAlloc` inside `crates/pn-ffi`, and offline two-profile `cargo xtask consumer check`.

Fixed constraints apply to every PR: `Apache-2.0`, `bundled_ofl_bytes = 0`, zero third-party runtime dependencies in the ten workspace crates, `#![forbid(unsafe_code)]` outside `pn-ffi`, `SRX_ABI_VERSION = 1u` parity, `pn-seam` depending only on `pn-sbc`, pure-Rust tooling, `<= 32 MiB` SBC `VmRSS` (`Target`), `<= 2.0 MiB` `pn-web` gzip (`Target`), and `0 Hz` idle dormancy (`PN-AF-007`, `Target`). Follow [AGENTS.md](../AGENTS.md) and [workflows.md](./workflows.md) for worktree and commit rules.

---

## Glossary

| Term | Definition |
| :--- | :--- |
| `Sharbh` / `Shulni` / `Trinity` | `Sharbh` is the center ADE; `Shulni` (`.sn`) is the right-wing language; `Prangri` (`pn`) is the left-wing GUI toolkit. |
| `wave3` | Verified Shulni `.sn` widget modules under `wave3/pn_widgets` dual-run against Rust for ABI parity (`SRX_ABI_VERSION = 1u`). |
| `pn-seam` | Minimal UI-intent adapter crate whose sole workspace dependency is `pn-sbc`. |
| `G13` | `pn-sbc` contrast gate auditing `48` quantized states (`24` themes in normal and `CVD` modes). |
| `PN-AF-007` | Requirement for `0 Hz` tickless idle dormancy (`Target`) when no UI state changes. |
| `OFL-1.1` | SIL Open Font License 1.1; excluded from Prangri bundles (`bundled_ofl_bytes = 0`). |
| `Band 0..2` | Three compositor layers: Band 0 canvas, Band 1 panes and text, Band 2 overlays and scrims. |
| `GlyphSlab` / `shaped_runs` | `GlyphSlab` draws UTF-8 text slices from a shared buffer; `shaped_runs` stores pre-shaped text strings by ID. |
| `Supersede` / `Foundation` | Dossier verdicts: `Supersede` builds a clean-room replacement; `Foundation` marks selective permissive reuse or reference. |
| `C8Palette` / `CVD` | `256`-slot indexed SBC palette; `CVD` mode adjusts hues for color-vision deficiency safety. |

---

## Upstream `Blood + BloodHeroUI` Limits (`U1`–`U6`)

The clean-room audit of `Porabuild/BloodHeroUI` v0.1.3 confirms six `Blood` 0.0.23 engine limits:

| ID | Upstream Defect | Prangri Design Lesson |
| :--- | :--- | :--- |
| `U1` | `cmds.focus` clears `pointer_focus`, flashing rings after clicks. | Track `FocusModality` explicitly in `FocusScope` and overlays. |
| `U2` | Editable fields always show GPU focus rings on click. | Render caret and field border only on `Pointer` input. |
| `U3` | Focus outset (`3.5 pt`), width (`1.5`), and ink are hardcoded. | Read focus geometry and ink from theme tokens (`C8Palette`). |
| `U4` | Scalar `border_w` only; no per-side borders or `text_decoration`. | Keep per-side border and decoration hooks in `M1` tokens. |
| `U5` | RTL `directed_slot` swaps padding but skips `CornerRadii` and alignment. | Mirror padding, radii, alignment, and arrows together later. |
| `U6` | Light switch renders a black thumb on crimson (`1.66:1` Reported). | Audit all `48` post-`RGB565` states with OKLab in `G13`. |

---

## Remaining Gaps on `origin/main` (`60ccb6a`)

1. **Missing `BloodHeroUI` dossier:** `dossiers/` tracks `28` toolkits and protocols without `blood-heroui` (`U1`–`U6`, `OFL-1.1` rejection).
2. **ASCII-only filtering:** `fuzzy_score` (`crates/pn-widgets/src/palette.rs:29`) matches raw ASCII bytes only; `pn-core::text_fold` does not exist.
3. **Unmodeled `FocusModality` and overlay generation `0`:** `FocusScope` lacks modality rules across six surfaces and `HcDark`. `StoredOverlay::next_order` (`crates/pn-core/src/overlay.rs:147,203`) starts at `0`, colliding with static control generation `0`. No typed `LocalEditGuard` exists.
4. **Feature ownership mismatch:** `desktop-vector-tiles` sits on `crates/pn-widgets/Cargo.toml` instead of `crates/pn-render/Cargo.toml`, while `crates/pn-render/Cargo.toml` has no Cargo features.
5. **Remaining compositor allocations:** `compositor.rs:210` allocates `clip_stack = vec![viewport]`, `set_glyph_buffer` (`line 155`) consumes an owned `String`, `draw_shaped_run` (`line 532`) and `draw_cached_tile` (`line 695`) need split-borrow cleanup, and Stage A zero-RAM fast paths (`band0_clears`, `flat_rect_fast_fills`) are absent.
6. **Verification blind spots:** `pn-diff/src/pixeldiff.rs` lacks `fg_iou_ppm` and `diff_surfaces_with_bg`. `pn-shell` lacks `settle` and `bench-compositor`. `crates/pn-ffi/tests/` lacks `steady_state_zero_alloc.rs`. `cargo xtask` lacks `consumer check`.

---

## Goals

All performance, memory, and bundle figures below are `Target` budgets unless tagged `Measured (<hardware>, <command>)`.

### PR 1 — Dossier, Governance Sync, and `component-architecture.md` Amendment

* Add `dossiers/blood-heroui/README.md` (`Supersede`, `U1`–`U6`, `bundled_ofl_bytes = 0`, six frameworks).
* Update dossier counts (`28 -> 29`, `Supersede` `16 -> 17`, `Lineage A` `8 -> 9`) across indexes.
* Amend `design/component-architecture.md` for `FocusModality`, `mount_generation >= 1`, `LocalEditGuard`, `pn-render` feature ownership, and shared `pn-core::text_fold::fold_char`.

### PR 2 — Core, Focus/Overlay, and `SoftwareCompositor` Hardening

* Add `pn-core::text_fold::fold_char` (`< 1.5 KiB` `.rodata` `Target`, `11` lowercase and `15` total ligatures).
* Update `CommandPaletteWidget` (`fuzzy_score`, `set_query_str`, `sort_unstable_by`, `wave3` ASCII parity) and add folded substring filtering to `ActionList`.
* Add `FocusModality` policy in `pn-widgets`, pre-increment `StoredOverlay::next_order` (`>= 1`), and add typed `LocalEditGuard`.
* Move `desktop-vector-tiles` to `crates/pn-render` with `default-features = false` on internal `pn-render` edges (`pn-diff`, `pn-web`, `pn-shell`).
* Remove remaining `compositor.rs` allocations, add `surface.rs` row helpers, add Stage A fast paths with `damage` canonicalization, and add `srx-gui bench-compositor --json`.

### PR 3 — Pure-Rust Verification Hardening

* Add integer `fg_left_pixels`, `fg_right_pixels`, `fg_iou_ppm`, and `diff_surfaces_with_bg` in `pn-diff`.
* Add `PrangriWorkbench::settle_with` and `settle` in `pn-shell` and reuse inside `gate_w1_dormant_0hz`.
* Add `crates/pn-ffi/tests/steady_state_zero_alloc.rs` (`< 60 LOC` `Target` `CountingAlloc`) verifying `0` steady-state allocations (`Target`).
* Add offline two-profile `cargo xtask consumer check` and run it in `.github/workflows/ci.yml` (`xtask-check`).

---

## Non-Goals

* **No copied upstream files:** Copy zero code, shaders, SVGs, or `OFL-1.1` fonts (`bundled_ofl_bytes = 0`).
* **No consumer CRUD expansion:** Exclude BloodHeroUI's `74`-control consumer catalog.
* **No non-Rust scripts:** Implement all checks in pure Rust.
* **No speculative Stage B retention cache:** Do not add a full-screen Band 0/1 cache (`+7.91 MiB` at `1080p`, `+31.64 MiB` at `4K` `Target`) ahead of measured Stage A data.
* **No ABI or crate-graph widening:** Keep `SRX_ABI_VERSION = 1u`, keep `pn-seam` independent of `pn-core`, and keep `#![forbid(unsafe_code)]` outside `pn-ffi`.
* **No deferred external-agent IPC:** Exclude `surface_id`, `ActionOrigin`, and `WidgetEvent::A11yAction`.
* **No wall-clock CI gates:** Gate CI only on deterministic pixel equality, fast-path counters, and `0` steady-state allocations (`Target`).

---

## Technical Plan (Architecture)

```mermaid
flowchart TD
    PR1["PR 1: Dossier and spec amendment"]
    Core["pn-core: text_fold, overlay"]
    Wid["pn-widgets: palette, FocusModality"]
    Ren["pn-render: Stage A, features"]
    Diff["pn-diff: integer fg_iou_ppm"]
    Shell["pn-shell: settle, bench"]
    Ffi["pn-ffi: CountingAlloc test"]
    Xtask["pn-xtask: consumer check"]

    Core --> Wid
    Core --> Ren
    Wid --> Shell
    Ren --> Shell
    Diff --> Shell
    Wid --> Ffi
    Ren --> Ffi
    Xtask -.->|"checks"| PR1
    Xtask -.->|"checks"| Ffi
```

### PR 1 — Specification Amendments (`component-architecture.md`)

* **`FocusModality` policy:** Add `FocusModality { Pointer, Keyboard, Programmatic }` and a ring-visibility policy helper in `pn-widgets` (`primitives/focus.rs`). Enforce top-down precedence: `HcDark` and `HcLight` always show rings; `TV 10-foot` always shows rings; `512 MiB SBC` follows `Keyboard` and `Programmatic` visibility; un-triggered `Programmatic` defaults to visible on non-text controls; `TextField` shows caret and border only on `Pointer`.
* **`mount_generation >= 1` and `LocalEditGuard`:** Pre-increment `StoredOverlay::next_order` from `0` so overlay generations are strictly `>= 1` (static controls use `0`). Note `OverlayError` is not `#[non_exhaustive]`. Pair generation checks with a typed `LocalEditGuard` struct (`expected_rev`, `current_rev`, `expected_gen`, `current_gen`, `is_focused`, `is_enabled`, `is_readonly`, `safety_modal_active`, `ime_preedit_active`, `utf8_bytes <= 1_023`).
* **Feature ownership:** Move `desktop-vector-tiles` from `crates/pn-widgets/Cargo.toml` to `crates/pn-render/Cargo.toml`, with `default-features = false` on internal edges (`pn-diff`, `pn-web`, `pn-shell`).
* **Shared `pn-core::text_fold::fold_char`:** Defer `StreamingKmpMatcher`; `CommandPaletteWidget` preserves exact `wave3` ASCII scores, and `ActionList` uses a simple folded substring scan (`~15 LOC` `Target`).

### PR 2 — Core, Focus/Overlay, and Stage A Compositor

* **`pn-core::text_fold::fold_char` (`< 1.5 KiB` `.rodata` `Target`):** ASCII fast path; strip five combining-mark ranges; dispatch `11` lowercase (`ß`, `æ`, `ĳ`, `œ`, `ﬀ`, `ﬁ`, `ﬂ`, `ﬃ`, `ﬄ`, `ﬅ`, `ﬆ`) and `4` uppercase (`Æ`, `Œ`, `Ĳ`, `ẞ`) ligatures before `64 B + 128 B` Latin-1 and Latin Extended-A tables (`0` sentinel, Turkish `İ -> 'i'`, and `Ø`/`ø`, `Ð`/`ð`, `Þ`/`þ`, `Ł`/`ł`, `Đ`/`đ`, `ı`).
* **Feature isolation:** Add `default = ["desktop-vector-tiles"]` and `desktop-vector-tiles = []` on `crates/pn-render/Cargo.toml`. Set `default-features = false` on `pn-render` in `pn-diff`, `pn-web`, and `pn-shell`; forward only in `pn-shell` default features.
* **Allocation cleanup:** Replace `clip_stack` with `[Rect; MAX_CLIP_DEPTH as usize + 1]`; add `set_glyph_buffer_str` (or `glyph_buffer_mut`); remove string clones in `draw_shaped_run` and `draw_cached_tile` via split borrows; add `OverlayDispatcher::write_render_order_indices` and `entry_at`; add `CommandPaletteWidget::set_query_str` using `sort_unstable_by` and buffer reuse.
* **Stage A zero-RAM fast paths:** Canonicalize viewport-covering `damage` to `&[]` at `submit_frame` entry; skip `alpha == 0`; use `(+ 127) / 255` integer blend rounding; run disjoint-span row fills when `damage.len() <= 16` without overlap; add `surface.rs` row helpers; add `srx-gui bench-compositor --json` emitting `schema_version`, `hardware`, `workload`, `frames`, `p50_us`, `p95_us`, `max_us`, `band0_clears`, `flat_rect_fast_fills`, and `diff_pixels` (checked internally to equal `0`).

### PR 3 — Pure-Rust Verification Hardening

* **`pn-diff`:** Add `fg_left_pixels`, `fg_right_pixels`, `fg_iou_ppm`, and `diff_surfaces_with_bg(left, right, config, bg_argb)`. Unpack `ARGB` to `[r, g, b, a]`, reuse `pixel_max_delta`, and compute IoU with `u128` arithmetic. Keep `PixelDiffConfig` struct literals intact. Pass `swatches.bg_canvas` explicitly for workbench and showcase frames because `(0, 0)` holds `hdr_bg`.
* **`pn-shell`:** Add `SettleReport`, `WorkbenchError::FailedToSettle` (with `Display`), `is_dirty`, `settle_with<F: FnMut(&mut Self, u32)>`, and `settle`. Require two consecutive idle ticks (`!self.is_dirty()` and `self.pacer.next_deadline_us(now_us, any_dirty).is_none()`). Advance by `self.pacer.interval_us().unwrap_or(8_333)` with `saturating_add`. Reuse `settle` in `gate_w1_dormant_0hz`.
* **`crates/pn-ffi/tests/steady_state_zero_alloc.rs`:** Add `< 60 LOC` (`Target`) `CountingAlloc` wrapping `std::alloc::System`. Instrument `alloc`, `alloc_zeroed`, and `realloc` with `Ordering::SeqCst` and zero I/O in the counted window. Test warm `SoftwareCompositor::submit_frame` and `CommandPaletteWidget::set_query_str`.
* **`cargo xtask consumer check`:** Generate two standalone manifests under `target/xtask-consumer-check`, each with an empty `[workspace]` table. Slice A verifies SBC `--no-default-features` (`desktop-vector-tiles` off). Slice B verifies all ten desktop crates offline. Delete before each run and on success; preserve on failure. Run in `.github/workflows/ci.yml` (`xtask-check`).

---

## Risks and Mitigations

| Risk | Impact | Mitigation |
| :--- | :--- | :--- |
| Cargo feature unification silently enables `desktop-vector-tiles` on SBC. | Violates `0 B` (`Target`) SBC tile RAM. | Set `default-features = false` on internal `pn-render` edges; test Slice A separately in `consumer check`. |
| Overlapping damage rects double-blend translucent Band 2 scrims. | Darkened modal backdrops. | Limit row blend to `damage.len() <= 1` or disjoint sets (`<= 16`); fall back to per-pixel membership otherwise. |
| `CountingAlloc` misses `realloc` or `alloc_zeroed`, or counts test I/O. | False passes or false failures. | Instrument all three `GlobalAlloc` methods with `SeqCst`; forbid I/O while counting is enabled. |
| Workbench `(0, 0)` header bar pollutes `fg_iou_ppm` background detection. | False foreground-mask ratios. | Pass `swatches.bg_canvas` explicitly through `diff_surfaces_with_bg`. |
| `wave3_dual_run_parity` silently runs `0` tests without feature flag. | Unverified Shulni parity drift. | Require `SRX_SN_BIN` and `--features link-wave3` in PR 2 exit verification. |

---

## Alternatives Considered

* **Replace `fuzzy_score` with KMP everywhere:** Contiguous KMP rejects `"go"` against `"git_open"` and breaks `wave3` parity. Defer `StreamingKmpMatcher`; use a simple folded substring scan in `ActionList`.
* **Build Stage B whole-screen Band 0/1 retention immediately:** Costs `+7.91 MiB` (`1080p`) or `+31.64 MiB` (`4K`) (`Target`), conflicting with `<= 32 MiB` SBC `VmRSS` (`Target`). Measure Stage A first.
* **Create a separate `crates/pn-alloc-check` crate:** Violates [ADR-0004](../adr/0004-shulni-evolution.md) and duplicates `crates/pn-ffi`, which already sets `unsafe_code = "deny"`. Host `steady_state_zero_alloc.rs` inside `crates/pn-ffi`.
* **External Unicode crates:** Break zero-dependency rules and inflate WASM `.rodata` by roughly `50` to `200 KiB` (`Target`). Use `< 1.5 KiB` (`Target`) static Latin/combining/ligature tables.

---

## Implementation Record

All three staged pull requests landed directly on `main` as SSH-signed commits with DCO 1.1 trailers:

| Stage | Commit | Scope |
| :--- | :--- | :--- |
| PR 1 | `6987cd3` | Added `dossiers/blood-heroui/README.md`, synced dossier counts (`28 -> 29`), and amended `design/component-architecture.md`. |
| PR 2 | `bdae50a` | Added `pn-core::text_fold`, `FocusModality`, overlay mount guards, `LocalEditGuard`, `pn-render` feature isolation, Stage A fast paths, and `srx-gui bench-compositor`. |
| PR 3 | `4ee3c26` | Added `fg_iou_ppm`, `PrangriWorkbench::settle`, `steady_state_zero_alloc.rs`, and `cargo xtask consumer check`. |
| Sync | `d79d355` | Marked this doc `Implemented` and updated `/docs/dossiers/` summary copy to `Twenty-nine`. |
| Zero-alloc | `e8d9217` | Eliminated steady-state allocations across `PrangriWorkbench::step_frame` and expanded `steady_state_zero_alloc.rs`. |
| Wave 3 | `844253c` | Graduated `text_fold` to `wave3/pn_core/src/text_fold.sn` with strict C23 and C++23 parity (`63,488` BMP scalars). |
| C23 sweep | `25da4f2` | Migrated all Wave 2/3 harnesses and CI checks to strict C23. |
| Wave 3 `M2` | `c8a34bb` | Graduated `M2` `ActionList` roving focus and UTF-8 folded filtering to `wave3/pn_widgets/src/action_list.sn` with C23 and C++23 parity. |
| Wave 3 guard/focus | `6e5c228` | Graduated `LocalEditGuard` (`wave3/pn_core/src/a11y_guard.sn`) and `focus_ring_visible` (`wave3/pn_widgets/src/focus.sn`) with C23 and C++23 parity. |

Wave 3 `fg_iou_ppm` (`wave3/pn_diff/src/fg_iou.sn`) also lives in Wave 3 with C23 and C++23 parity.

`Measured (macos-aarch64, cargo run --release --bin srx-gui -- bench-compositor --json)`:

| Workload | Frames | `p50_us` | `p95_us` | `max_us` | `band0_clears` | `flat_rect_fast_fills` | `diff_pixels` |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `desktop_1280x720` | `60` | `1065` | `1369` | `1611` | `60` | `180` | `0` |
| `sbc_640x480` | `60` | `287` | `519` | `701` | `60` | `180` | `0` |

## Additional Resources

* [Prangri Three-Layer Component Architecture](./component-architecture.md)
* [Prangri GPU Renderer and `StranglerSeam` Design](./renderer.md)
* [Prangri Competitive Landscape Matrix](./landscape.md)
* [Prangri Dossiers Index](../dossiers/README.md) and [Sources Ledger](../dossiers/sources.md)
* [BloodHeroUI Dossier](../dossiers/blood-heroui/README.md)

## Future Improvements

* **Opt-in Stage B bounded save-under (`<= 1 MiB` `Target`):** Add only if measured Stage A moving-overlay p95 exceeds `8.33 ms` (`Target`), disabled in `--no-default-features`.
* **Unified RTL mirroring policy:** Mirror padding, `CornerRadii`, alignment, and horizontal arrows together when RTL enters scope (avoiding `U5`).
