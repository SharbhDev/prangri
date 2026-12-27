# P-08: Any-Screen Proportionality and Fault Cushioning

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9
* **Precedence:** Rank 3 — Runtime Architecture
* **Scope:** Six-surface proportionality (Desktop, Web, Mobile, Tablet, TV, SBC), CUJ 2 GPU recovery, and `WebGPU`-to-`Canvas2D` failover.
* **References:** [Principles Index](./README.md) | [Renderer Design](../design/renderer.md) | [Journeys](../design/journeys.md) | [Sharbh P-12](https://github.com/Tantrh/sharbh/blob/main/principles/toolkit.md)

## 1. Normative Rule

Match rendering architecture to each screen's hardware, input mode, and OS capabilities instead of forcing one lowest-common-denominator canvas everywhere. When a graphics backend fails, degrade cleanly without losing active user state or terminal sessions.

* **Surface-proportional rendering:**
  * **Desktop:** Native GPU (or software fallback `VulkanLavapipe`/`WARP`), `120 Hz` interactive target, full `AccessKit`.
  * **Web:** Semantic DOM chrome (preserving `Cmd+F`, IME, clipboard, and ARIA) plus static WebGPU `GlyphGrid` and `Canvas2D` fallback.
  * **Mobile / Tablet:** Responsive breakpoints (`44 pt` minimum touch targets) via thin native C-ABI shells.
  * **TV Kiosk (`10-foot`):** Read-only `NormalizedTileGrid`, `<= 2 Hz` updates, `5%` overscan inset, OLED pixel shift, and `64 pt` focus targets.
  * **SBC (`512 MiB`):** KMS/DRM ping-pong swapchain (`C8` + `GAMMA_LUT` or `RGB565`), `1080p` blitter cap, `8x16` monochrome font ROM.
* **Graceful fault cushioning:** After `3` GPU resets in `60 s` (CUJ 2), flush dirty drafts to WAL and fall back (`VulkanLavapipe`/`WARP` -> `srx-tui` -> explicit attach command). On repeated Web `GPUDevice.lost`, latch `Canvas2D` in `<= 1.5 s` (`Target`) with session state intact.

## 2. Mechanism and Crate Bindings

* **Owned crates (`>= 2`):** `pn-platform` (`GpuRecoveryController`), `pn-render` (`WebGpuFailoverMachine`, `SoftwareCompositor`), `pn-web` (`WebSurfaceHost`, `Canvas2dBackend`), `pn-core` (`NormalizedTileGrid`), `pn-widgets` (`TileWallboardWidget`), and `pn-sbc` (`DisplaySurface`, `sbc_swap_*`).

## 3. Enforcement Gates

| Gate | Status | Check |
| :--- | :--- | :--- |
| `W5` `WebGPU`-to-`Canvas2D` failover | Live (state machine) | `srx-gui gates --json` |
| `VER-SURF-50` TV Tarjan SCC reachability | Live | `srx-gui gates --json` |
| `G13` 1,000-frame tear-free swapchain | Live | `wave2/sbc/sbc_harness.c` + `pn-sbc` |

## 4. Refused Anti-Patterns

* Replacing browser native text search, IME, and ARIA with a canvas-only Web shell.
* Dropping active `srxd` / PTY sessions when a GPU adapter resets.
* Allowing unreachable D-pad dead ends on TV kiosk grids.

## 5. Trade-Offs and Conflict Precedence

* **Accepted cost:** Maintaining surface-specific adapters (KMS/DRM, Web DOM+Canvas2D, Desktop GPU) increases adapter surface area over a single WebView wrapper.
* **Conflict precedence:** Under `M-01`, `P-08` holds Rank 3 and yields to `P-02` CSP and `P-03` read-only TV modal guards.

## 6. Cross-References

* [features/matrix.md](../features/matrix.md) · [specs/renderer.md](../specs/renderer.md) · [design/architecture.md](../design/architecture.md)

## 7. Evidence and Limits

| Role | Citation | Tier | Key Finding or Limit |
| :--- | :--- | :--- | :--- |
| Supporting | [Myers, Hudson & Pausch (2000)](https://doi.org/10.1145/344949.344959) | `T1` | Input diversity and screen geometry prevent one canvas from fitting every device class. |
| Supporting | [W3C WebGPU](https://www.w3.org/TR/webgpu/) | `T2` | Specified `GPUDevice.lost` events motivate automatic `Canvas2D` fallback paths. |
| Supporting | [Tarjan (1972)](https://doi.org/10.1137/0201010) | `T1` | SCC reachability guarantees zero dead-end D-pad cells on TV kiosk grids. |
| Limit | [DEFERRED.md](../DEFERRED.md) | `T5` | Real `72 h` Smart TV soak and mobile/tablet native shells stay planned post-`v0.1.0`. |
