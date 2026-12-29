# Prangri Procedural 3D Developer Arcade (`pn-arcade`)

* **Author:** Sarvex ☠ Jatasra
* **Date:** 2026-12-23
* **Version:** `0.0.1`
* **Status:** Implemented (`pn-arcade` six titles); hub scope amended 2026-12-30
* **Standard:** ASD-STE100 Issue 9
* **References:** [Renderer Design](./renderer.md) | [Website Portal](./portal.md) | [SBC Design](./sbc.md) | [Workspace Rules](../AGENTS.md) | [Sharbh Arcade](https://github.com/Tantrh/sharbh/blob/main/design/arcade.md)

---

## Overview

### Current Hub Scope

This document specifies the six `pn-arcade` titles. The `/play/` hub now holds more than these six titles. `crates/pn-site/src/prangri/routes.rs` renders these hub cards:

| Engine | Cards | Routes | Scoped Assets |
| :--- | :---: | :--- | :--- |
| `pn-island` live SBC studio | `1` | `/play/studio/` | `--island-dir` |
| `pn-flagship` Tier-2 WebGL2 PBR titles | `29` | `/play/skyrail/`, `/play/prism/`, `/play/shatter/`, and `26` `/play/prism*/` routes | `--flagship-dir` |
| `pn-arcade` procedural safety titles | `6` | `/play/{capsule,tile,contrast,seam,text,input}/` | `--arcade-dir` |

Thus the hub shows `35` games and `1` studio. The "six games" count in this document applies to `pn-arcade` only.

### `pn-arcade` Titles

`pn-arcade` adds the zero-JS arcade hub at `prangri.dev/play/` and six procedural 3D WebGL2 games (`capsule`, `tile`, `contrast`, `seam`, `text`, `input`). A declarative `TitleSpec` table drives each title through one `boot.js` (`data-game-id="1|2|3|4|5|6"`). Each run lasts 2 to 4 minutes inside pure-Rust WebAssembly crates (`crates/pn-arcade` and `crates/pn-arcade-sys`). Both crates stay outside the ten-crate runtime workspace alongside `crates/pn-site` and hold zero cross-repository dependencies on `sharbh`.

The arcade targets two outcomes:

1. **Tactile GUI security pedagogy:** Teach clipboard quarantine, `INV-GUI-08` occlusion, `G13` CVD contrast, `StranglerSeam` failover, glyph atlas safety, and keyboard focus traps.
2. **Organic developer growth:** Turn Rust UI engineers and systems builders into visitors and contributors of [Tantrh/prangri](https://github.com/Tantrh/prangri), [Tantrh/sharbh](https://github.com/Tantrh/sharbh), and [Tantrh/shulni](https://github.com/Tantrh/shulni).

JavaScript and WebAssembly ship only on `prangri.dev/play/{capsule,tile,contrast,seam,text,input}/` when `--arcade-dir` is active. The `/play/` hub and every other route on `prangri.dev` stay permanently at `0 B` JS and `0 B` WASM with `script-src 'none'`. Together with `srx-arcade` and `sn-arcade`, the Sharbh Trinity ships 18 games total.

M3 to M14 add these visual and gameplay upgrades:

* Dual-light Cook-Torrance GGX shading, a dynamic gate point light, iridescent specular highlights, clearcoat sheen, and ACES tone mapping.
* HiDPI Retina viewport resize, dual-voice harmonic WebAudio, perfect-hit chimes, and optional DualSense `dual-rumble` haptics.
* Live `streak`, `mult`, `grade`, and `rule` HUD fields, tactile action buttons, a `CVD-Safe` toggle, and a 6-game switcher.
* Per-title `TitleSpec` tuning, Wave-4 multi-hit Boss encounters (`3` HP with halo, armor pips, and crimson spire), and Overdrive conduits.
* Wet-obsidian floor reflections, horizon plasma glow, dual-ring shockwaves, contact ambient occlusion, and a visual gate precision band.
* Sculpted vault arches, framed shield emitters, diegetic 3D integrity and focus gauges, mutation alert rings, and ambient corridor motes.
* 3D target lock-on halos, lane sightlines, intercept beams, touch-swipe input, pure-CSS tactical callouts, and reactive stage bezels.

### Key Terms

* **`StranglerSeam` (`pn-seam`):** Trait boundary that separates `ViewModel`/`UiIntent` state from renderer backends (`gpui` or `srx-sbc`).
* **`SafetyCapsuleCard` (`pn-widgets`):** Sealed high-contrast risk card that untrusted popovers must never obscure.
* **`INV-GUI-08`:** Overlay occlusion invariant enforced by `pn-core`, `pn-sbc`, and `pn-widgets`.
* **Clipboard Quarantine (`pn-platform`):** Sanitizer that strips malformed ANSI, OSC, and bidi control sequences from OS input.
* **`G13` 44-State Audit (`pn-sbc`):** Palette verification across dark/light, `CVD`, quantized `RGB565`, and indexed `C8` modes.
* **`SignalGraph` (`pn-layout`):** Reactive layout graph equipped with a deterministic cycle breaker.
* **`W1` Zero-Idle (`VER-SURF-28`):** Dormant state target (`0 Hz`, `< 0.5%` CPU) when no input or animation occurs.
* **`WebGpuFailoverState` (`pn-render`):** Bounded GPU recovery state machine.
* **Machado `ΔE_OK`:** Perceptual color-vision-deficiency distance metric (`>= 0.12`).

---

## The Problem

1. **Static framebuffer PNGs hide hostile-UI pressure:** `/proofs/` shows crisp snapshots, yet visitors cannot feel active clickjack occlusion or clipboard spoof triage.
2. **Low discovery for the ten-crate architecture:** Engineers rarely explore `pn-platform`, `pn-layout`, `pn-render`, or `pn-widgets` without interactive telemetry.
3. **Heavy browser GPU stacks break `pn-site` budgets:** Full `wgpu` WASM stacks emit roughly `23 MB` compressed and violate `pn-site`'s `12 MiB` total site budget and zero-tracked-JS gate.

`pn-arcade` solves these gaps with one pure-Rust WebGL2 engine, zero external crates, zero tracked `.js` files, and route-scoped SHA-256 Subresource Integrity (SRI).

---

## Goals and Hard CI Gates

| Metric | Target | Hard CI Gate |
| :--- | :--- | :--- |
| Runtime workspace isolation | Ten runtime crates unchanged | `crates/pn-arcade` and `crates/pn-arcade-sys` sit in root `[workspace].exclude` |
| Cross-repo coupling | Zero `../../` Cargo deps | `cargo deny` passes root `deny.toml` with zero external crates |
| Memory safety boundary | Safe engine (`0` `unsafe` blocks) | `pn-arcade` uses `unsafe_code = "forbid"`; `pn-arcade-sys` caps at `<= 200` SLOC under `unsafe_code = "deny"` |
| Tracked JavaScript files | `0` `.js` files in Git | `git ls-files '*.js'` stays empty in CI |
| Non-arcade static purity | `0 B` JS and `0 B` WASM | `pn-site` enforces zero non-arcade JS/WASM on every other route |
| HTML and site byte budgets | `pn-site` caps preserved | Each HTML page `<= 153_600 B` gzip; total site `<= 12 MiB` |
| Payload budget (M1 and M2) | `<= 163_840 B` gzip `.wasm` | Hard cap `512_000 B` gzip `.wasm` and `4_096 B` gzip `boot.js` |
| Code size cap (M1 and M2) | Engine plus Title 1 (`capsule`) | `<= 2_500` non-test SLOC combined |
| Shader budget | Combined `VS_SRC` and `FS_SRC` | `GLSL ES 3.00` source `<= 5_120 B` |
| Accessibility | Target 60 to 120 fps | `max_flash_hz <= 3`, contrast `>= 4.5:1`, Machado `ΔE_OK >= 0.12` |

Note: SLOC counts non-blank, non-comment Rust lines outside `#[cfg(test)]` modules.

---

## Non-Goals

* Third-party game engines, bundlers, or JS toolchains (`Bevy`, `wgpu`, `naga`, `vello`, `wasm-bindgen`, `web-sys`, Node/npm, TypeScript).
* External 3D models, texture files, recorded audio, or font files (`.ttf`, `.woff2`).
* WebGPU/WGSL backend, Canvas2D fallback renderer, bloom, GPU bitmap HUD, PCM/reverb/HRTF audio, `COOP`/`COEP`, or `SharedArrayBuffer` in M1 and M2.
* Cookies, Web Storage, `ServiceWorker`, accounts, analytics trackers, or backend leaderboards.
* Weakening `script-src 'none'` on any route outside `prangri.dev/play/capsule/`.

---

## Title 1: `CAPSULE: OCCLUDE` (`prangri.dev/play/capsule/`)

`CAPSULE: OCCLUDE` runs on 3 lanes inside an Indranila sapphire viewport derived from `brand/themes/prangri.toml` (`#051925` canvas, `#ED9C0A` accent, `#ED537C` fail, `#38BDF8` info, `#4ADE80` pass, `#FDE68A` focus ring, CVD-safe `#38BDF8`/`#FDE68A`/`#F87171`/`#C4B5FD`). Players defend a sealed `SafetyCapsuleCard` with `100` Integrity HP and a `0` to `100` Focus meter (`2.5 s` slow-motion at `0.35x` speed, `+25` per correct action).

### Payload Classes and Actions

| Payload Class | 3D Silhouette | Action | Damage if Missed | Points |
| :--- | :--- | :--- | :---: | :---: |
| Clean UTF-8 paste / valid `UiIntent` | Smooth hexagonal prism | `PASS` (`P`/`2`) | `0` (`-100` penalty if blocked) | `+100` |
| Malformed ANSI / OSC / bidi clipboard spoof | Spiked octahedron | `QUARANTINE` (`F`/`1`) | `-25` HP | `+200` |
| `INV-GUI-08` clickjack popover veil | Double-ring torus | `SHIELD` (`F`/`1` or `X`) | `-30` HP | `+300` |
| `SignalGraph` feedback cycle spike | Jagged spinning prism | `BREAK` (`E`/`3`) | `-25` HP | `+250` |
| `G13` `RGB565`/`C8` low-contrast drift | Amber-ringed prism | `AUDIT` (`E`/`3`) | `-20` HP | `+250` |
| Rogue idle redraw timer (`W1` violation) | Pulsing octahedron | `ZERO-HZ` (`F`/`1`) | `-25` HP | `+300` |

### Four-Wave Progression

1. **Wave 1 — Clipboard Quarantine (`pn-platform`):** Introduces one slow ANSI/bidi spoof in Focus Mode, then mixes clean UTF-8 events with hostile pastes.
2. **Wave 2 — Occlusion Shield (`INV-GUI-08`):** Popover veils attempt to cover the `SafetyCapsuleCard`. Players trigger the overlay shield to repel them and preserve unobstructed risk text.
3. **Wave 3 — `G13` Contrast and `SignalGraph` Cycles:** Introduces quantized `RGB565`/`C8` contrast checks and reactive graph cycle spikes that threaten the `8 ms` / `16.67 ms` frame target.
4. **Wave 4 — `StranglerSeam` Failover Preset:** Presents a 3-choice verified preset selector (`LockOverlayZ`, `QuarantineClipboard`, `ThrottleIdleZeroHz`) that updates live Rust gate rules and clears its threat class.

### Scoring, Grades, and Daily Seed

* **Formula:** `score = base_points * min(streak_mult, 4) + focus_bonus + hp_remaining * 10`.
* **Grades:** `S+` (`>= 9_500`), `S` (`>= 7_500`), `A` (`>= 5_500`), `B` (`>= 3_500`), `C` (`>= 1_500`), `D` (`< 1_500`).
* **Daily Seed:** `SplitMix64` seeded from `utc_day: u32`. Every player on one UTC date faces the exact same sequence.
* **Share Summary:** Clipboard plain text with UTC date, game ID, grade, score, streak, fastest intercept ms, and `https://prangri.dev/play/capsule/`.

---

## Technical Architecture

```mermaid
flowchart TD
    subgraph PrangriRepo["Tantrh/prangri (Excluded Tooling)"]
        Engine["crates/pn-arcade (unsafe_code forbid, 0 deps)"]
        SysAbi["crates/pn-arcade-sys (unsafe_code deny, max 200 SLOC)"]
        Stage["target/arcade (pn_arcade.wasm and boot.js)"]
        Site["crates/pn-site (optional --arcade-dir)"]
    end

    subgraph Surfaces["Published Outputs"]
        MainSite["prangri.dev non-arcade (0 B JS, 0 B WASM)"]
        PlayRoute["prangri.dev/play/capsule/ (CSP Airlock and SRI)"]
    end

    Engine --> SysAbi
    SysAbi -->|"wasm32-unknown-unknown max 163840 B gz"| Stage
    Stage -->|"SHA-256 SRI"| Site
    Site --> MainSite
    Site --> PlayRoute
```

### Crate Split and 6-Export WASM ABI

* **`crates/pn-arcade` (`unsafe_code = "forbid"`, 0 external crates):** Holds `Vec3`/`Mat4`, fixed 60 Hz clock, `SplitMix64` PRNG, procedural meshes with `gl.LINES` edge indices, `GLSL ES 3.00` GGX PBR shaders (`<= 5_120 B`), `boot.rs` JS emitter using `core::mem::offset_of!`, and `capsule.rs` game logic.
* **`crates/pn-arcade-sys` (`unsafe_code = "deny"`, `<= 200` SLOC, 0 external crates):** `crate-type = ["cdylib", "rlib"]`, path dependency `pn-arcade = { path = "../pn-arcade" }`, `[profile.release]` (`opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`), state inside `std::sync::Mutex<Option<ArcadeEngine>>`, and `// SAFETY:` comments above every export.
* **Exports:** `arcade_init(game_id, utc_day, width, height, flags)`, `arcade_resize(width, height)`, `arcade_tick(dt_us)`, `arcade_render()`, `arcade_cmd_ptr()`, `arcade_input_ptr()`.
* **Return Codes:** `0` OK, `1` invalid game, `2` uninitialized, `3` buffer overflow.
* **One-Shot Input Guard:** Clear `OPT_RESTART`, `lane_click`, and `preset_choice` after the first fixed step inside `tick`, and honor `OPT_RESTART` on sub-tick frames (`dt < TICK_US`).

### Controls, Audio, and Progressive Enhancement

* **Controls:** `A`/`D`, Arrow keys, or `H`/`L` move lanes; `P`/`2` Pass; `F`/`1` Quarantine/Shield; `E`/`3` Break/Audit; `Space` Focus; `X` or backtick `` ` `` toggles `gl.LINES` X-Ray Blueprint wireframe mode; `Esc` closes drawer or releases focus (WCAG 2.1.2). Standard Gamepad API is optional.
* **Audio:** `boot.js` triggers `OscillatorNode`, `GainNode`, and `BiquadFilterNode` synth cues from 1-byte IDs. Create `AudioContext` only after a user gesture (`Ignite Crest`).
* **Classic Fallback:** Render the pure-HTML/CSS `INV-GUI-08` and clipboard drill normally in DOM (no `<noscript>`). Add class `arcade-active` only after WebGL2 starts; clicking `Classic Pure-CSS Drill` removes it and stops `requestAnimationFrame`, and toggling back resumes `requestAnimationFrame`.
* **Honest Labels:** Label Phase-1 telemetry panels `"Arcade Telemetry (pn-sbc ABI v1 Schema)"` until direct `pn-sbc` `SrxDisplayList` linkage lands.

### Route-Scoped Security Airlock (`crates/pn-site`)

Add optional `--arcade-dir <dir>` to `crates/pn-site`. When omitted, `pn-site` emits `0 B` JS and `0 B` WASM. When supplied, `pn-site` stages `pn_arcade.wasm` and `boot.js` into `assets/arcade/`, computes dual `sha256-...` SRI digests, and injects one empty-body `<script type="module">` strictly on `/play/capsule/index.html`. Keep the existing `<!--email_off-->` wrapper rule active across all arcade copy.

```text
/*
  Content-Security-Policy: default-src 'none'; script-src 'none'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'
  X-Frame-Options: DENY
  X-Content-Type-Options: nosniff
  Referrer-Policy: strict-origin-when-cross-origin
  Permissions-Policy: camera=(), microphone=(), geolocation=()

/play/capsule/*
  ! Content-Security-Policy
  Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'self'; worker-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'

/assets/*
  Cache-Control: public, max-age=300, must-revalidate
```

Split `ci.yml` website deployment into a secretless `build` job and an artifact-only `deploy` job holding Cloudflare secrets. Run post-deploy `curl` checks after the `build-manifest.json` `git_sha` propagation retry loop.

---

## Alternatives Considered

### Alternative A: Import `sharbh/crates/srx-arcade` via Relative Path (`../../`)

* **Pros:** Shares engine code directly across repositories.
* **Cons:** Violates `prangri/design/portal.md`'s rule against `../../` cross-repo Cargo dependencies.
* **Decision Trade-Off:** Keep `crates/pn-arcade` self-contained inside `Tantrh/prangri`.

### Alternative B: Bundle `wgpu` or `pn-render` Software Compositor on Day One

* **Pros:** Reuses desktop rendering abstractions.
* **Cons:** `wgpu` breaks the `<= 163_840 B` gzip `.wasm` budget and `12 MiB` total site budget.
* **Decision Trade-Off:** Use one zero-dependency WebGL2 command-buffer engine in M1 and M2.

### Alternative C: Relax `script-src 'none'` Across All of `prangri.dev`

* **Pros:** Removes the route-scoped `_headers` detach block.
* **Cons:** Weakens static security on `/`, `/proofs/`, `/crates/`, and `/docs/`.
* **Decision Trade-Off:** Detach `! Content-Security-Policy` strictly on `/play/capsule/*`.

---

## Risks and Mitigations

| Risk | Impact | Likelihood | Mitigation |
| :--- | :--- | :---: | :--- |
| Cloudflare `_headers` CSP append | Blocks WASM load on `/play/capsule/*`. | Medium | Use `! Content-Security-Policy` detach, assert section-scoped parsing in `pn-site`, and verify live headers in CI. |
| `memory.grow` detachment | Stale `TypedArray` throws or reads zeros. | Medium | Re-acquire `new DataView(ex.memory.buffer)` on every frame and use `.slice()` for `Float32Array` uploads. |
| Total site size drift | Breaks `12 MiB` `pn-site` cap. | Low | Enforce `<= 163_840 B` gzip `.wasm` target (`<= 512_000 B` cap) and `<= 4_096 B` gzip `boot.js`. |
| CI secret exposure | Build step sees Cloudflare credentials. | Low | Split `build` (no secrets) from artifact-only `deploy` in `.github/workflows/ci.yml`. |

---

## Future Improvements

* **Title 2 — `TILE: PACER`:** Dirty-row `DirtyGrid` and `LRU` vector tile pacing challenge after Title 1 proves conversion.
* **Direct `pn-sbc` Telemetry Bridge:** Link `pn-sbc` `SrxDisplayList` telemetry structs directly inside `pn-arcade`.
* **Cross-Portal Discovery Link:** Add an optional outbound card on `sharbh.dev/learn/play/` pointing to `https://prangri.dev/play/capsule/`.

---

## Detailed Implementation Plan

### M0: Workspace Exclusion, Stub Crates, Airlock, and CI Split

1. **`Cargo.toml` (Modify):** Add `"crates/pn-arcade"` and `"crates/pn-arcade-sys"` to `[workspace].exclude`.
2. **`crates/pn-arcade` and `crates/pn-arcade-sys` (Create):** Create compiling stub crates with zero external dependencies, matching Edition `2024` lints and 6 ABI exports.
3. **`crates/pn-site` (Modify):** Add `--arcade-dir <dir>`, pure-Rust SHA-256 SRI pinning, scoped `_headers` detach for `/play/capsule/*`, normal-DOM classic fallback drill, and 6 negative security verifier tests.
4. **`.github/workflows/ci.yml` (Modify):** Add `cargo-deny` entries for `pn-arcade` and `pn-arcade-sys`, `wasm32-unknown-unknown` clippy, and secretless `build` / artifact-only `deploy` split.

### M1 and M2: Shared WebGL2 Engine and `CAPSULE: OCCLUDE`

5. **`crates/pn-arcade/src/{math,mesh,shaders,protocol,boot,capsule}.rs` (Create):** Implement math, `SplitMix64`, procedural meshes with `gl.LINES` edges, `GLSL ES 3.00` GGX PBR (`<= 5_120 B`), `boot.rs` (`<= 4_096 B` gzip), and all 4 waves of `CAPSULE: OCCLUDE` (`<= 2_500` total non-test SLOC).

### Verification Plan

* Run `cargo build --manifest-path crates/pn-arcade-sys/Cargo.toml --target wasm32-unknown-unknown --release`.
* Run `cargo fmt --check`, host and `wasm32` `cargo clippy -- -D warnings`, and `cargo test --release` on `pn-arcade`, `pn-arcade-sys`, and `pn-site`.
* Run `cargo deny --config deny.toml --manifest-path crates/pn-arcade/Cargo.toml check` and repeat for `pn-arcade-sys`.
* Run `cargo run --release --manifest-path crates/pn-site/Cargo.toml -- check --repo .` with and without `--arcade-dir`.
* Verify `prangri.dev/play/capsule/` in Chrome, Firefox, and Safari: WebGL2 render, `Ignite Crest` gesture and retry-after-breach, `X`/`Esc` X-Ray drawer, `Classic Pure-CSS Drill` toggle, JS-disabled fallback, and `0 B` JS on all other routes.
