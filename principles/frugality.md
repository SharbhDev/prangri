# P-07: Misery-Floor Frugality and `0 Hz` Dormancy

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9
* **Precedence:** Rank 3 — Runtime Architecture
* **Scope:** `<= 32 MiB` SBC `VmRSS`, `<= 180 MiB` desktop PSS, `<= 2.0 MiB` zero-`wgpu` Web, and `0 Hz` idle pacing.
* **References:** [Principles Index](./README.md) | [SBC Design](../design/sbc.md) | [Renderer Design](../design/renderer.md) | [Clay Dossier](../dossiers/clay/README.md) | [Sharbh P-07](https://github.com/Tantrh/sharbh/blob/main/principles/frugality.md)

## 1. Normative Rule

Design for constrained hardware first (the **Misery Floor**: `512 MiB` RAM Linux ARM SBC with zero GPU drivers and zero Mesa `Lavapipe`). Idle screens consume zero periodic timers and zero background redraws.

* **Tickless dormant idle (`VER-SURF-28`):** Draw at `0 Hz` with `0` periodic idle timers when state is synchronized (`< 0.5%` CPU target).
* **Strict dirty-region isolation (`W2`):** A keystroke repaints only the edited pane and status row. Untouched panes never repaint.
* **Arena reset discipline:** Reset per-frame `FrameArena` allocations to `0` bytes after commit; reject unbounded retained caches (`AtlasSlab` and `VectorTileCache` use strict LRU caps).
* **Zero `wgpu` in Web bundles:** Keep `pn-web` on static vertex/fragment WGSL plus `Canvas2D` fallback and browser DOM chrome (`<= 2.0 MiB` gzip hard cap, `Target`).

## 2. Mechanism and Crate Bindings

* **Owned crates (`>= 2`):** `pn-seam` (`FrameArena`, `AtlasSlab`), `pn-render` (`FramePacer`, `VectorTileCache`), `pn-sbc` (`DirtyGrid`, `evaluate_g14_budget`, `0` idle timers), `pn-layout` (`MAX_LAYOUT_NODES = 10_000`), and `pn-web` (`GLYPH_GRID_WGSL`, zero `@compute` shaders).

## 3. Enforcement Gates

| Gate | Status | Label / Check |
| :--- | :--- | :--- |
| `W1` dormant `0 Hz` pacing | Live (logic) | `srx-gui gates --json`; hardware RSS stays `Target` |
| `W2` 500-keystroke pane isolation | Live | `srx-gui gates --json` |
| `G14` `512 MiB` SBC `<= 32 MiB` `VmRSS` | Live (model) / Planned (Pi Zero 2 W) | `srx-sbc workloads --json` |
| `W5` Web bundle `<= 2.0 MiB` gzip | Live (budget guard) | `pn-web/src/security.rs` |

## 4. Refused Anti-Patterns

* Running a fixed `60 Hz` or `120 Hz` render loop when no input or animation exists (common immediate-mode pitfall).
* Shipping Chromium, WebView, or `wgpu`+`naga` shader compilers inside thin browser clients.
* Relying on Mesa `Lavapipe` on `512 MiB` SBCs.

## 5. Trade-Offs and Conflict Precedence

* **Accepted cost:** Retained dirty-region bookkeeping and integer flex/split trees require more state tracking than naive full-frame immediate-mode redraws.
* **Conflict precedence:** Under `M-01`, `P-07` holds Rank 3 and yields to `P-01`–`P-03` security checks when validation overhead applies.

## 6. Cross-References

* [features/matrix.md](../features/matrix.md) · [design/gtm.md](../design/gtm.md) · [LVGL Dossier](../dossiers/lvgl/README.md)

## 7. Evidence and Limits

| Role | Citation | Tier | Key Finding or Limit |
| :--- | :--- | :--- | :--- |
| Supporting | [Loop & Blinn (2005)](https://doi.org/10.1145/1073204.1073303) | `T1` | Shader-level curve rendering avoids heavy CPU path tessellation on GPU surfaces. |
| Supporting | [Green (2007)](https://doi.org/10.1145/1281500.1281665) | `T1` | Signed distance fields keep glyph atlases compact across scale factors. |
| Supporting | [Boehm, Atkinson & Plass (1995)](https://doi.org/10.1002/spe.4380251203) | `T1` | Tree-structured text avoids linear scans and copies in large editor viewports. |
| Limit | [DEFERRED.md](../DEFERRED.md) | `T5` | `<= 32 MiB` Pi Zero 2 W `VmRSS` and `<= 2.0 MiB` Web bundle remain `Target` until measured. |
