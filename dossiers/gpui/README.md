# GPUI — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** B — Flagship IDE / Editor / Desktop-Driven Rust Toolkits
* **Canonical Verdict:** `Foundation`
* **License:** `Apache-2.0` (`cbindgen` `MPL-2.0` build dep requires checked-in `scene.h` patch)
* **Upstream:** https://github.com/zed-industries/zed (`crates/gpui`)

## Overview and Evolutionary Lineage

Zed Industries built **GPUI** specifically for the **Zed** code editor and later extracted it as a standalone `Apache-2.0` crate on `crates.io`. It treats the desktop UI like a game engine: `taffy` Flexbox layout, reactive Rust entity updates (`cx.notify()`), native Metal/DX11/Vulkan shaders, and a `wasm32` target powering Zed's Delta collaboration app.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | None | GUI framework only. |
| TUI | None | Not supported. |
| Desktop GUI | Flagship | `120 Hz` Metal, DirectX 11, Vulkan (`176–234 MiB` *Measured* on Zed/RSCode). |
| IDE | Primary | Powers Zed and Sharbh Track A (`srx-ui`). |
| Web | Heavy | Reported ~`23 MB` compressed WASM bundle. |
| Mobile / Tablet | Early / None | Desktop-first architecture. |
| TV | Kiosk possible | Needs custom SCC focus engine. |
| SBC / MCU | None | Requires GPU stack or Mesa `Lavapipe`; misses `<= 32 MiB` SBC floor. |

## How Prangri Surpasses or Uses This

### 1. What Makes GPUI Effective Today
Proven `120 Hz` editor typing latency, mature native OS IME and `AccessKit` integration, `Apache-2.0` standalone crate availability, and zero browser/Chromium runtime overhead.

### 2. How Prangri Outperforms or Uses It
Sharbh Track A uses patched `gpui 0.3.x` (`scene.h` checked in to remove `MPL-2.0` `cbindgen`) as its interim host behind `StranglerSeam`. Prangri does **not** rush to replace GPUI: it graduates to replace GPUI in Sharbh only after beating GPUI on `W1`–`W5`, `< 200 LOC` CJK IME/`1x`-DPI spike, and `AccessKit`, while already covering gaps GPUI ignores (`<= 32 MiB` `MIT` SBCs, `<= 2.0 MiB` zero-`wgpu` Web with native DOM, and sealed `44`-state `CVD` Safety Capsules).

### 3. Structural Weaknesses Prangri Refuses to Inherit
Roughly `23 MB` compressed WebAssembly payload, cyclic `Entity<T>` observer-leak hazards (`VER-SURF-26`), `Lavapipe`-only software Linux fallback, and absence of SBC/MCU targets.

## SWOT Analysis

* **Strengths:** Proven `120 Hz` desktop speed, standalone `Apache-2.0` crate, real-world Zed backing, active community.
* **Weaknesses:** Oversized Web bundle, no pure-CPU/SBC path, `cbindgen` build-dep hygiene issue, no sealed Safety Capsules.
* **Opportunities:** Gives Sharbh a production Track A desktop while Prangri proves its Shulni-evolved architecture without rushing.
* **Threats:** Standalone `gpui` + `Delta` WASM momentum could reduce urgency for desktop migration if GPUI shrinks its Web bundle.

## STRIDE Threat Model

* **Supply chain:** Unpatched `gpui_platform_apple/build.rs` pulls `MPL-2.0` `cbindgen`.
* **Spoofing / Tampering:** Applications must build their own clipboard quarantine and modal occlusion layers.

## Competitive Positioning and TCO

Zero license fee and strongest current Rust ADE desktop baseline. Higher Web/SBC TCO if forced outside desktop GPU workstations.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets high-refresh Rust desktop developer tools. Switching Sharbh off GPUI has **low domain cost** because `srx-kit` `StranglerSeam` isolates `ViewModel` and `UiIntent`.

## Failure-Mode and Effects Analysis (FMEA)

* **Desktop IME/DPI failure:** GPUI already handles native IME; Prangri must pass its `< 200 LOC` spike before attempting replacement (`e-pn04`).
* **Observer leak (`VER-SURF-26`):** Mitigated in Prangri by `PaneEpochArena` (`0` leaks across `50` morphs).

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Zed promotes `gpui` through its fast desktop editor, `Apache-2.0` licensing, and vibrant Rust developer community.
* **Prangri counter-wedge:** Keep `gpui` as Sharbh's Track A interim host and earn migration strictly by beating `gpui` on `W1`–`W5`, thin Web, and `512 MiB` SBC.
* **Adoption hook:** Offer `StranglerSeam` compatibility so teams adopt `pn-sbc`, `pn-web`, and `pn-diff` before switching desktop rendering.
