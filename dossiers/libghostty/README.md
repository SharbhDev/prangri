# libghostty — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** C — Misery-Floor & Multi-Surface Toolkits
* **Canonical Verdict:** `Foundation`
* **License:** `MIT` (`libghostty` / `libghostty-vt` Zig core and C ABI; proprietary macOS app icons excluded)
* **Upstream:** https://github.com/ghostty-org/ghostty

## Overview and Evolutionary Lineage

**Ghostty** separates its embeddable terminal core (`libghostty`) and virtual terminal engine (`libghostty-vt`) as Zig libraries with a versioned C ABI (`1.0`/`1.1` SemVer). `libghostty-vt` handles escape-sequence parsing, scrollback, screen state, and text reflow with zero libc requirement.

Prangri classifies the `MIT` terminal engine as `Foundation` strictly as a C ABI architectural reference and optional future `pn-ffi` leaf candidate. Proprietary Ghostty macOS app icons and branding assets are excluded under `P-01`.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | Indirect | Hosts link `libghostty-vt` for VT parsing and headless state. |
| TUI | Reference | Strong VT sequence parsing and screen reflow engine. |
| Desktop GUI | Primary | Powers native macOS and Linux Ghostty terminals. |
| IDE | Strong | Embedded via C ABI by third-party editors and IDEs. |
| Web | Indirect | Zig core can target WASM, without a DOM widget layer. |
| Mobile / Tablet | Early / None | Host app must supply touch UI and native chrome. |
| TV | None | No `10-foot` tile grid or SCC focus engine. |
| SBC / MCU | Possible | Lean `libghostty-vt` fits small hosts; full GPU shell exceeds `<= 32 MiB` (`Target`). |

## How Prangri Surpasses or Uses This

### 1. What Makes libghostty Effective Today
`libghostty-vt` provides a focused `MIT` virtual terminal state machine with zero libc dependency and a SemVer-governed C ABI. That clean seam avoids tying terminal emulation to one GUI framework.

### 2. How Prangri Outperforms or Uses It
Prangri keeps `pn-core` and `pn-widgets` as pure-Rust/Shulni zero-dependency crates under `#![forbid(unsafe_code)]`. Any future optional `libghostty-vt` linkage stays isolated inside the `#![deny(unsafe_code)]` `pn-ffi` leaf. Prangri adds full six-surface UI layout, `0 Hz` dormant pacing (`Target`), sealed `44`-state `CVD` Safety Capsules, and deterministic pixel-diff gates that a VT library does not cover.

### 3. Structural Weaknesses Prangri Refuses to Inherit
Cross-language Zig build toolchain requirements inside the zero-dependency bootstrap workspace, non-code proprietary icon assets, and absence of host-level modal occlusion (`INV-GUI-08`) or `K-INV-12` telemetry scrubbing.

## SWOT Analysis

* **Strengths:** `MIT` license, zero-libc `libghostty-vt`, stable SemVer C ABI, proven terminal reflow and escape-sequence handling.
* **Weaknesses:** Terminal engine only (no general GUI widgets or Safety Capsules); Zig toolchain adds build complexity for Rust-only hosts.
* **Opportunities:** Validates Prangri's own handle-based C11 flat-slab ABI posture inside `pn-ffi`.
* **Threats:** Tight dependency on external VT releases could widen supply-chain and FFI memory-safety exposure if linked unconditionally.

## STRIDE Threat Model

* **Supply chain:** Exclude proprietary Ghostty icon assets (`P-01`); pin exact source commits if `pn-ffi` links `libghostty-vt` in the future.
* **Tampering / Injection:** Terminal escape sequences (`OSC`/`CSI`/BiDi) remain hostile input; sanitize before surfacing to `SafetyModal`, `A11y`, or telemetry (`INV-GUI-02`, `K-INV-12`).

## Competitive Positioning and TCO

Zero license fee under `MIT` for terminal emulation. Lower TCO than writing full VT conformance from scratch, but linking Zig artifacts raises CI matrix and FFI audit cost compared with pure-Rust/Shulni cores.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets IDE, multiplexer, and terminal authors who want fast VT parsing behind a clean C ABI. Keeping VT behind `pn-ffi` keeps host switching costs low across terminal implementations.

## Failure-Mode and Effects Analysis (FMEA)

* **FFI memory-safety defect:** Mitigated by keeping `pn-core` and the ten bootstrap crates `#![forbid(unsafe_code)]` and isolating external C ABIs inside `pn-ffi`.
* **Hostile escape-sequence injection:** Mitigated by `sanitize_lane_b_text`, clipboard quarantine (`INV-GUI-02`), and `scrub_k_inv_12` before display or logging.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Ghostty earns developer trust through fast native terminals and an embeddable `MIT` `libghostty-vt` C ABI.
* **Prangri counter-wedge:** Deliver an integrated `Apache-2.0` six-surface GUI toolkit with deterministic CI gates, `<= 32 MiB` SBC budgets (`Target`), and Shulni-native flat-slab safety.
* **Adoption hook:** Mirror `libghostty-vt`'s clean C ABI discipline in `SRX_ABI_VERSION = 1u` so C, Zig, and Rust hosts embed Prangri with minimal glue.
