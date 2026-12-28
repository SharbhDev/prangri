# Ratatui (Rust) — Prangri GUI Toolkit Dossier

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9
* **Lineage:** C — Misery-Floor & Multi-Surface Toolkits
* **Canonical Verdict:** `Interop`
* **License:** `MIT` (Rust)
* **Upstream:** https://github.com/ratatui/ratatui

## Overview and Evolutionary Lineage

**Ratatui** is a mature immediate-mode Rust library for building terminal user interfaces (TUIs) over character cell grids (`crossterm`, `termion`, or custom backends). In the Sharbh Trinity, `ratatui 0.30.x` powers the separate `srx-tui` binary for headless SSH and TTY fallback sessions (`< 30 MiB` RSS `Target`).

Prangri classifies Ratatui as `Interop` rather than `Supersede` or `Foundation` because terminal cell grids belong outside graphical `pn-*` toolkit crates.

## Multi-Surface Audit

| Surface | Support | Notes |
| :--- | :--- | :--- |
| CLI | Companion | Pairs naturally with headless CLI tools and scripts. |
| TUI | Primary | Powers Sharbh `srx-tui` over TTY and SSH (`< 30 MiB` RSS `Target`). |
| Desktop GUI | None | Character cell grid only; no pixel or vector windowing. |
| IDE | Fallback | Terminal ADE fallback surface inside `srx-tui`. |
| Web | External | Possible via WASM terminal emulators only. |
| Mobile / Tablet | None | Requires SSH terminal emulator apps; no native touch sheets. |
| TV | None | No `10-foot` framebuffer, overscan, or SCC graphical focus grid. |
| SBC / MCU | Strong (TTY) | Runs over serial or SSH; no `RGB565`/`C8` graphical KMS/DRM. |

## How Prangri Surpasses or Uses This

### 1. What Makes Ratatui Effective Today

Ratatui delivers deterministic cell-buffer diffing, a large widget ecosystem, active community governance, and `MIT` licensing. It keeps SSH and headless recovery sessions lightweight (`< 30 MiB` RSS `Target`) when GPU or framebuffer displays are absent.

### 2. How Prangri Outperforms or Uses It

Sharbh keeps `ratatui 0.30.x` strictly inside the separate `srx-tui` process (`Interop`). Prangri `pn-*` crates never depend on `ratatui`, keeping graphical surfaces zero-dependency and evolving into Shulni (`.sn`). For graphical `Desktop`, `Web`, `Mobile`, `Tablet`, `TV`, and `512 MiB` SBC framebuffer surfaces, Prangri delivers sub-pixel typography, `0 Hz` idle dormancy (`Target`), and sealed `44`-state `CVD` Safety Capsules (`INV-GUI-08`).

### 3. Structural Weaknesses Prangri Refuses to Inherit

Prangri refuses to conflate terminal cell layouts with graphical pixel surfaces or pull terminal backend crates (`crossterm`) into `pn-core`. Prangri also refuses to rely on terminal color approximations for `G13` OKLab contrast audits or unescaped ANSI pass-through without `INV-GUI-02` sanitization.

## SWOT Analysis

* **Strengths:** `MIT` license, strong community maintenance, minimal cell-diff rendering, reliable headless SSH and TTY reach.
* **Weaknesses:** Cell-grid resolution only, terminal emulator quirks for color/IME/clipboard, lacks native graphical surfaces.
* **Opportunities:** Keeps Sharbh usable over constrained SSH links while Prangri owns all six graphical surfaces cleanly.
* **Threats:** Duplicating complex ADE features in both `srx-tui` and `srx-gui` can cause behavioral drift unless shared policies stay below `StranglerSeam`.

## STRIDE Threat Model

* **Tampering / Escape Injection:** Untrusted text emitted to terminal grids can inject ANSI/OSC escape sequences (`INV-GUI-02`). Mitigate in `srx-tui` by stripping control sequences before writing cells.
* **Spoofing:** Terminal emulators can remap colors or ignore attributes, weakening visual `Safety Capsule` distinction compared to Prangri `Band 2` rendering.
* **Information Disclosure:** Terminal scrollback buffers can persist sensitive strings unless `K-INV-12` scrubs output prior to rendering.

## Competitive Positioning and TCO

Zero license fee under `MIT`. Lowest TCO in the Rust ecosystem for SSH, serial, and headless terminal tools. Inapplicable as a replacement for graphical desktop, web, mobile, TV, or `RGB565` framebuffer applications.

## Jobs-to-be-Done, Personas, and Switching Costs

Targets systems engineers, SREs, and remote developers working inside SSH, tmux, and serial consoles. Keeping `srx-tui` isolated behind Sharbh process boundaries preserves low switching costs for both TUI and graphical tracks.

## Failure-Mode and Effects Analysis (FMEA)

* **TUI/GUI state drift:** Duplicate logic diverges between `srx-tui` and `srx-gui`. Mitigate by sharing core data contracts and keeping `ui-state.v1.json` consistent across binaries.
* **Terminal capability mismatch:** Truecolor, Unicode width, and bracketed-paste support vary by emulator. Mitigate with conservative fallback rendering and strict escape stripping (`INV-GUI-02`).
* **Accidental dependency leak into `pn-*`:** Mitigate via workspace `Cargo.toml` isolation so `pn-*` crates stay zero-dependency.

## Go-to-Market (GTM) Strategy

* **Rival wedge:** Ratatui is the default Rust TUI framework for fast SSH and terminal dashboards.
* **Prangri counter-wedge:** Do not compete on TTY grids; pair `srx-tui` (`Interop`) with Prangri for all six graphical surfaces and deterministic `pn-diff` visual proofs.
* **Adoption hook:** Show seamless Sharbh continuity from `< 30 MiB` SSH `srx-tui` sessions (`Target`) to `120 Hz` desktop and `<= 32 MiB` SBC framebuffer hosts (`Target`).
