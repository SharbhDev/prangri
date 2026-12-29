# Prangri Web and TV Surface Specification

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-23
* **References:** [Renderer Spec](./renderer.md) | [P-02 Confinement](../principles/confinement.md) | [P-08 Surfaces](../principles/surfaces.md) | [W3C WebGPU](https://www.w3.org/TR/webgpu/)

This specification defines the normative contracts for Prangri's zero-`wgpu` Web surface (`pn-web`) and read-only `10-foot` TV Kiosk surface (`pn-core::tv` and `pn-widgets::TileWallboardWidget`).

## 1. Web Surface (`pn-web`)

| Requirement | Rule | Gate |
| :--- | :--- | :--- |
| Bundle budget (`Target`) | `<= 2.0 MiB` gzip total; zero `wgpu`, zero `naga`, zero bundled font binaries. | `VER-SURF-67-web-csp-isolation` |
| Static WGSL shader | `GLYPH_GRID_WGSL` contains vertex/fragment stages only; zero `@compute` passes. | `W5-webgpu-failover` |
| Device-loss failover | After `2` `GPUDevice.lost` events, latch `Canvas2dFallback` within `<= 1.5 s` (`Target`) with session intact. Flag a slower failover as over budget and record it in telemetry. | `W5-webgpu-failover` |
| Document headers | `Cross-Origin-Opener-Policy: same-origin`, `Cross-Origin-Embedder-Policy: require-corp`, `X-Frame-Options: DENY`, `connect-src 'self'`. | `VER-SURF-67-web-csp-isolation` |
| Worker CSP & errors | Restrict relay dials to `https://` allowlist; enforce `SRX-WEB-E01`..`E05` and stop camera tracks on error. | `VER-SURF-67-web-csp-isolation` |
| DOM bridge & IME | Sync caret selection using typed UTF-16 offsets (reject split surrogates), ARIA live sequence counter, and virtualized find. | `W5-web-dom-bridge` |

## 2. TV Kiosk Surface (`10-foot`)

| Requirement | Rule | Gate |
| :--- | :--- | :--- |
| Grid reachability | `NormalizedTileGrid` must form one strongly connected component (Tarjan SCC count equals `1`) with zero D-pad dead ends. | `VER-SURF-50-tv-scc` |
| Overscan safe inset | `5%` margin on all four edges (`Rect::new(96, 54, 1728, 972)` at `1920x1080`). | `VER-SURF-06-widgets-a11y-palette-tv` |
| OLED pixel shift | Triangular wave shift clamped symmetrically to `[-6, +6]` pixels in `x` and `y`. | `VER-SURF-50-tv-scc` |
| Update & soak ceiling | `<= 2 Hz` wallboard updates; `72 h` soak RSS slope `<= MAX_TV_SOAK_RSS_SLOPE_BYTES` (`Target` on real TV). | `W5-web-dom-bridge` |

## 3. Deferred Hardware Verification

Real browser bundle timing, live `GPUDevice.lost` injection, and physical `72 h` Smart TV soak logs remain tracked in [DEFERRED.md](../DEFERRED.md) (`PN-DEF-007`, `PN-DEF-008`).
