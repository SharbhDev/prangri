<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./brand/assets/lockup-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="./brand/assets/lockup-light.svg" />
    <img src="./brand/assets/lockup-dark.svg" width="460" alt="Prangri horizontal wordmark lockup: geometric crest with PRAHN-gree UI toolkit wordmark" />
  </picture>
</p>

<p align="center">
  <strong>Open a live Rust desktop window today. Build from source on macOS, Linux, and Windows.</strong><br />
  The <code>v0.1.0-alpha.N</code> desktop preview runs one <code>pn-kit</code> hello-world, a packaged <code>pn-gui</code> binary, and writes a local first-hour receipt. Web, mobile, tablet, TV, and SBC surfaces stay <code>Target</code>.<br />
  Pronounced <strong><code>PRAHN-gree</code></strong> (<code>/ˈprɑːŋɡriː/</code>) · <a href="./brand/VOICE.md">Verbal Identity Kit</a>.<br />
  Built as the <strong>gated Act-2 UI toolkit (<code>pn</code>)</strong> of the Sharbh Trika under <a href="./adr/0003-shulni-exclusive.md"><strong>ADR-0003</strong></a> and <a href="./adr/0004-shulni-evolution.md"><strong>ADR-0004</strong></a>.
</p>

<p align="center">
  <a href="./LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-1D4ED8?style=flat-square" alt="License: Apache-2.0" /></a>
  <a href="./adr/0003-shulni-exclusive.md"><img src="https://img.shields.io/badge/Runtime-Shulni_%C2%B7_ADR--0003%2F0004-030F17?style=flat-square" alt="Runtime: Shulni, ADR-0003 and ADR-0004" /></a>
  <a href="./crates/pn-shell/src/gates/mod.rs"><img src="https://img.shields.io/badge/Gates-23_CPU_Oracle_%C2%B7_G14_Planned-047857?style=flat-square" alt="23 pure-CPU oracle gates verified; hardware G14 planned" /></a>
  <a href="#architecture"><img src="https://img.shields.io/badge/Targets-SBC_%C2%B7_Mobile_%C2%B7_Tablet_%C2%B7_Desktop_%C2%B7_Web_%C2%B7_TV-0B2435?style=flat-square" alt="Targets: SBC, Mobile, Tablet, Desktop, Web, and TV" /></a>
  <a href="https://github.com/Tantrh/prangri/actions/workflows/ci.yml"><img src="https://github.com/Tantrh/prangri/actions/workflows/ci.yml/badge.svg" alt="CI status" /></a>
</p>

<p align="center">
  <a href="https://prangri.dev/"><strong>Website</strong></a> &nbsp;·&nbsp;
  <a href="https://prangri.dev/play/studio/">Live Studio</a> &nbsp;·&nbsp;
  <a href="https://prangri.dev/showcase/">Morph Showcase</a> &nbsp;·&nbsp;
  <a href="#architecture">Architecture</a> &nbsp;·&nbsp;
  <a href="#problem-statement">Problem</a> &nbsp;·&nbsp;
  <a href="#crate-architecture">Crates</a> &nbsp;·&nbsp;
  <a href="#performance-and-gate-budgets">Budgets &amp; Gates</a> &nbsp;·&nbsp;
  <a href="#security-model">Security</a> &nbsp;·&nbsp;
  <a href="#quick-start">Quick Start</a> &nbsp;·&nbsp;
  <a href="#roadmap">Roadmap</a>
</p>

<p align="center">
  <img src="./brand/assets/demo.gif" alt="Animated Prangri demo showing workbench preview, Safety Capsule modal, CVD-safe palette, 512 MiB SBC framebuffer renders, and 23 pure-CPU oracle gates" width="100%" />
</p>
<p align="center"><sub>Build-time framebuffer captures from <code>23</code> CPU unit and pixel gates. These gates check contracts. They do not measure hardware memory, latency, or bundle size.</sub></p>

## What the Alpha Does Today

Prangri `VERSION` is `0.0.1`. The first public tag is the `v0.1.0-alpha.N` desktop preview ([ADR-0016](./adr/0016-desktop-preview.md)). The source build below works now. The public crate is not live yet.

| Capability | State Today | Proof Command |
| :--- | :--- | :--- |
| **Live desktop window** | `pn-kit` with feature `window` opens `Prangri Hello` with one `Hello` button. Pointer click and ASCII keys reach the widget. | `cargo run --manifest-path crates/pn-kit/Cargo.toml --features window --example hello_world` |
| **Packaged binary** | `pn-gui` opens the same window through `pn-desktop`. | `cargo run --manifest-path crates/pn-desktop/Cargo.toml --bin pn-gui` |
| **First-hour receipt** | Each run writes `./pn-first-hour.json` with schema `pn.first-hour.v1`. `status: ok` needs a live window, a visible widget, and a frame digest. | Add `-- --receipt ./pn-first-hour.json` |
| **OS coverage** | CI opens the live window on macOS, Windows, and Linux (`xvfb`) in the `pn-ffi-desktop-host` job. macOS runs in a separate workflow. | [ci.yml](./.github/workflows/ci.yml), [ci-macos.yml](./.github/workflows/ci-macos.yml) |
| **Public install** | Pending the alpha tag: `cargo add pn-kit --features window --vers <alpha>`. | [learn/first-hour.md](./learn/first-hour.md) |
| **Known limits** | No CJK IME. Partial `AccessKit`. Closed `0.x` API. Shulni `.sn` stays experimental. | [learn/first-hour.md](./learn/first-hour.md#8-known-limitations) |

Prangri makes no performance claim today. Every memory, latency, CPU, and bundle number in this README is a `Target` until a `Measured (<hardware>, <command>)` run replaces it. See [DEFERRED.md](./DEFERRED.md).

## `0.0.1` Trust Strip

| Status Tier | What Exists Today (`VERSION 0.0.1`) | Proof Time &amp; Command |
| :--- | :--- | :--- |
| **`Desktop Preview (Source Build)`** | Live window from `hello_world` and `pn-gui`, plus the local `pn.first-hour.v1` receipt. | Minutes from local clone (Rust `1.92.0+`): see [learn/first-hour.md](./learn/first-hour.md). |
| **`CPU Contract Gates`** | `23` unit and pixel gates, `10` zero-dependency Rust oracle crates, `10` Wave 2 `.sn` modules, `10` Wave 3 `.sn` packages, and `pn-ffi`. Gates check contracts only. Hardware `G14` is not measured. | `cargo run --bin srx-gui -- gates --json` |
| **`Docs & Specs`** | Architecture specs, `10` principles, `16` ADRs (`0001`–`0016`), `33` toolkit dossiers, and static `0 B JS` proof galleries on [prangri.dev/proofs/](https://prangri.dev/proofs/). | Any browser, zero install, zero JS. |
| **`License & Privacy`** | Clean-room `Apache-2.0`, zero CLA (DCO `Signed-off-by:`), zero cookies, zero third-party telemetry, `0 B JS / 0 B WASM` primary pages. | [LICENSE](./LICENSE) · [SECURITY.md](./SECURITY.md) |

## Start Here (5 Minutes)

| Door | What You Do | Link |
| :--- | :--- | :--- |
| **1. First Hour** | Open the desktop preview window and write the first-hour receipt. | [learn/first-hour.md](./learn/first-hour.md) |
| **1b. Gate Suite** | Run the 23-gate pure-Rust suite with zero external tools. | [learn/quickstart.md](./learn/quickstart.md) |
| **2. Learn Hub** | Role guides, key terms, and Vyuha links (Sharbh, Shulni, Prangri, Mandrh). | [learn/README.md](./learn/README.md) · [prangri.dev/learn/](https://prangri.dev/learn/) |
| **3. Contribute** | Fork branch or portable worktree, hooks, DCO 1.1, and signing rules. | [CONTRIBUTING.md](./CONTRIBUTING.md) · [.agents/doors/start.md](./.agents/doors/start.md) |

## Install (`0.0.1`)

Pre-GA `0.0.1` binaries, manifests, and multi-arch OCI images ship on every supported channel.

| Channel | Command |
| :--- | :--- |
| **Homebrew** | `brew tap Tantrh/tap && brew install Tantrh/tap/prangri` |
| **Scoop (Windows)** | `scoop bucket add sharbh https://github.com/Tantrh/scoop-bucket && scoop install sharbh/prangri` |
| **Verified POSIX Installer** | `curl -fsSL https://sharbh.dev/install.sh \| sh -s -- --tool prangri` |
| **Verified PowerShell Installer** | `iwr -useb https://sharbh.dev/install.ps1 \| iex` (pass `-Tool prangri`) |
| **Nix Flake** | `nix run github:Tantrh/prangri -- --version` (or `github:Tantrh/packages#prangri`) |
| **WinGet, AUR, Chocolatey** | Manifests live at [Tantrh/packages](https://github.com/Tantrh/packages) |
| **`cargo-binstall`** | `[package.metadata.binstall]` in `crates/{pn-sbc,pn-shell}/Cargo.toml` |
| **OCI Container (`linux/amd64`, `arm64`)** | `docker run --rm ghcr.io/tantrh/prangri:0.0.1 --version` |

Verify `SHA256SUMS.sig` with OpenSSH and `.srx/allowed_signers` (principal `sarvex@prangri`), or verify SLSA v1 provenance:

```sh
ssh-keygen -Y verify -f .srx/allowed_signers -I sarvex@prangri -n file -s SHA256SUMS.sig < SHA256SUMS
gh attestation verify <archive-file> --repo Tantrh/prangri
gh attestation verify oci://ghcr.io/tantrh/prangri:0.0.1 --owner Tantrh
```

> **In one line:** Security-hardened `Apache-2.0` UI toolkit in **Shulni (`.sn`)** for every screen — across desktop, web (`<= 2.0 MiB` gzip), mobile, tablet, TV, and `512 MiB` SBCs — with zero Electron bloat, zero embedded royalties, and unspoofable Safety Capsules.

**Prangri (`pn`, pronounced `PRAHN-gree`)** is the gated Act-2 UI toolkit in the **Sharbh Trika**, paired with [**Sharbh**](https://sharbh.dev/) (`sr` / `srx`), [**Shulni**](https://shulni.dev/) (`sn` / `.sn`), and [**Mandrh**](https://mandrh.dev/) (`mn`, capability-isolated Agentic OS substrate) in the **Sharbh Vyuha**.

* **Any-screen footprint & zero royalties (`Apache-2.0`):** Targets `512 MiB` SBCs (`<= 32 MiB` RSS, `Target`), mobile (`>= 44 pt`), tablet, `120 Hz` desktops (`<= 180 MiB` PSS, `Target`), thin Web (`<= 2.0 MiB` gzip, `Target`), and `10-foot` TV (`>= 64 pt`).
* **Shulni (`.sn`) core + thin native leaves (`ADR-0003` / `ADR-0004`):** `10` Wave 2 `.sn` modules, `10` Wave 3 multi-module `.sn` packages (`pn_seam`, `pn_core`, `pn_widgets`, `pn_layout`, `pn_render`, `pn_platform`, `pn_diff`, `pn_web`, `pn_sbc`, `pn_shell`), and the `120 Hz` `pn-ffi` dual-run leaf ship today; OS, GPU, IME, and ARIA leaves stay native.
* **Hostile-boundary defense & `23` live gates:** Sanitizes clipboard bytes, rejects malformed fonts, enforces `PROT_READ` SHM seqlocks, and verifies `48`-state `WCAG 2.1` + `CVD` unspoofable Safety Capsules against `10` zero-dependency Rust differential oracle crates.
* **M1/M2 primitives, controls & hardening:** Adds `M1` primitives, tokens, and cell backend (`5327b0b`), canonical `WidgetDefaults` (`21d7fb7`), `M2` controls, ARIA shadow mirror, and `wasm32` web host (`d3c506a`, `052fb33`, `d489bd6`), `srx-gui` isolation (`fc947ea`), ARIA mirror `style=` closure and `M2` fuzz-smoke (`bb41e61`, `7aec81b`, `d0fa716`), Wave Q hardening across `pn-web`, `pn-sbc`, `pn-platform`/`pn-shell`, and `pn-site`/`pn-ffi` (`2fa6a08`, `046d9b6`, `2be9292`, `41d857b`), `PaintContext` Band 2 `M3A` seal (`857e6e4`), `pn_core` scrim sync (`d627c71`), Billiards Quartet 36-game parity (`c6aa8c6`), Phase 4 visual craft (`695bff9`), katas 04–05 + ABI cookbook (`682c3d5`), 3D `Prism Cue` billiards (`60ccb6a`), `Sharbh Nerd Font` primary sans (`9d8c6cf`), Phase 0 CSS parity + 3D stack slabs (`a1fd0b4`), and the 3D `Prism Pulsar` rail-shooter (`8d1dc42`). Wave S adds the M4 showcase runner and `VER-SURF-68` gate (`23` live gates, `be7bd898`), Phase-0/S1 HiDPI rendering spec (`790f4d3`), `Prism Bowl` 3D bowling and 40-game Vyuha directory (`863d9d0`), `/investors` 301 redirect to `tantrh.com` (`8ce83a4`), and icon-only header utility controls (`4e532c4b`). Wave T adds flagship PBR v2 shaders, sculpted meshes, animation, and volumetric VFX (`11585205b`), `10` katas and `4` cookbooks with 1:1 game links (`1ea013148`), `pn_core` 24-theme Mandrh scrim LUT and `sn.lock` sync (`a5039e8fa`), and `TOKEN_DIFF_WASHOUT` diff tokens (`18cded206`). Wave U adds `Prism Rink` 3D air hockey and 44-game Vyuha directory (`37ff18202`), unified `#morph-popover` density, 44 px mobile targets, `mark.svg`/icons, cobalt light theme, and mobile tabs (`6ea6461f8`, `c49482755`), and `fg_iou_ppm` settle harness, zero-alloc FFI test, and consumer check (`4ee3c2669`). Wave V adds expanded blueprint grid and ambient backdrop (`4002baa6e`), `Prism Stack` (48-game Vyuha directory), bowl PBR v2, and katas 11–12 (`a47aec157`), and `pn-core` live `VRAM_PRESSURE` clamping in the morph policy engine (`5843a65d5`). Wave W updates `specs/morph.md` and `ADR-0011` for `VRAM_PRESSURE` and unified popover rules (`e29f94ee1`), restores standalone `#density-popover` with pill spacing tokens (`3ca2bb794`), fixes full-site `.page-backdrop` stacking context (`0e9400ce4`), and adds `learn/cookbook-pr.md` and flagship core SLOC cleanup (`8f8392554`). Wave X adds OS fidelity probe soak iterations to `pn-wave3-soak` (`3cb8fc8e7`), removes remaining legacy org references (`aff81f9d3`), applies the unified canonical navbar spec (`498d64511`), and adds `Prism Maze` 3D neon maze (`52`-game, 13-genre Vyuha directory, `f1455682f`). Wave Y ships unified PBR v3 core and Kata 13 (52 Vyuha katas, `c91c02710`), plus an 8-commit `pn-render`/`pn-seam`/`pn-widgets`/`pn-shell` hardening sweep (`6b77db5e0`–`3ae4f5e4c`: 1–1000 Hz pacer clamp, Lane-B ECMA-48/invisible sanitization, `SeamHost` atlas/IME/pre-drain guards, O(1) `VecDeque` `PaneEpochArena` eviction, hairline clip-before-cap, and `desktop-m3b-controls` solid shadow golden hash). Wave Z halves site padding and fixes theme-radio backdrop rendering (`381948880`) and ships `Prism Cycle` 3D neon light-cycles (56-game, 14-genre Vyuha directory, `63102498a`). Wave AA adds `pn_core` theme, `DisplayOp v2` SDF AA, and zero-alloc `GlyphProvider` (`e38d572a8`), and hardens `pn-island` render bounds, WASM `boot.js` guards, and `pn-island-boot` CLI (`60ac1ea1b`). Wave AB ships `Prism Roll` 3D marble sky-run and katas 14–15 (`e59654cc8`, 60 games, 15 katas), eliminates steady-state allocations in `PrangriWorkbench::step_frame` (`e8d921733`), hardens `pn-arcade` (`5d59f0ccc`), graduates `text_fold` to `wave3/pn_core` with C23/C++23 parity (`844253cfd`), wires the `G13` builtin audit, `DisplayListWireV1`, and multi-surface studio (`0369def96`), adds `M3B Batch 2` (`28/28` widget catalog and `VER-SURF-68` scene, `52c6c8899`), standardizes Prangri 3D Foundry icons (`3a4bf0371`), and polishes PBR v3.1 (`aa6aa3ea8`). Wave AC adds the `17`-byte binary wire codec for `DtnSpoolHudView` in `pn-seam` matching Shulni (`689ecdd1f`), graduates Lynx, DVUI, KAS, and Ratatui watchlist to `33` audited toolkit dossiers (`682986ac8`), and ships `Prism Cross` 3D neon lane-hopper with Kata 16 (`8c05bb650`, 64-game, 16-genre, 64-kata Vyuha parity). Wave AD wires M3B Batch 1 chrome in `PrangriWorkbench` and `srx-gui preview-ppm` (`90b6f050e`), hardens `DisplayListWireV1` and `STUDIO_BOOT_JS` replay guards (`abb621036`), fixes `DialogSheet`/`ProgressMeter`/`DataTable`/`BreadcrumbTrail` widgets (`beabbe7d0`), adds `M14` hostile-input fuzz-smoke (`8750ba7c1`), wires `17`-byte binary DTN telemetry ingestion in `PrangriWorkbench` (`a48a9266c`), migrates all Wave 2/Wave 3/probe C harnesses and CI jobs to strict `C23` (`25da4f21a`), aligns `48`-state APCA/WCAG audits across all `24` themes (`251d9b365`), and ships `Prism Tank` 3D tank arena with Kata 17 (`eea87e2bd`, 68-game, 17-kata suite). Wave AE adds RFC 9285 `Base45` optical QR byte reassembly in `pn-web` and `pn-shell` (`85ec39c14`), registers `srx_fidelity__VramHeadroomPod_t` in ABI parity (`8f65031c6`), implements Stage B `OsSurfaceLeafV1` C11 ABI, `FfiFaultRing`, and `native-fonts` surface leaves (`54e2cb670`), graduates `LocalEditGuard` and `FocusModality` policy with C23/C++23 parity (`6e5c228fe`), and shows the foundry backdrop in system light mode (`d4acfe212`). Wave AF adds `Grok Build` runtime projection and trunk-based worktrees (`2f0d1c02d`, `3093c3880`), aligns live gate counts and restores the serial DAG (`1ba819ec2`), and records the 28 Dec industry review (`787c076ff`). Wave AG adds `Prism Hop` 3D iso-pyramid and Kata 18 (`025a86dde`, 72-game, 72-kata suite), ships `M3B Batch 4`–`5` widgets (`43/43` catalog, `09dcc759d`, `4316aefc2`), completes `10/10` Wave 3 strict C++23 UBSan interop coverage (`e9ed08482`), graduates `pn-diff` `fg_iou_ppm`, SHM/clipboard, `PointerCapture`, `EscPrecedence`, and `SplitRatioKernel` with C23/C++23 parity (`1d8661d6b`, `ab5472da3`, `4d6fee7d0`), and hardens `pn-platform`/`pn-ffi` vtable, seqlock, and HTML/MIME guards (`2bd97997a`, `c2b3d53a7`, `e220ee982`, `de2e9271c`). Wave AH wires `WebSurfaceHost` air-gap guard, optical QR collector, and strict CSP 17-byte binary DTN spool HUD (`08924a363`, `2155df124`), wires `M3B Batches 4`–`6` into `WorkbenchM3bChrome` and `PnKitHost` six-surface export (`fab5d45cc`), clamps `pn-layout` sibling extents at `i32::MAX` (`58788ac9c`), and updates copy to all six surfaces (desktop, web, mobile, tablet, TV, and SBC, `a5d1c1d3f`) with 44 px mobile theme drawer (`4ff0009c2`). Wave AI completes `M3B Batch 8` controls and composites (`58/58` catalog, `2d1ff2ea3`, `4e6303090`), adds pluggable `PnBackendDriver` registration and `cookbook-pn-kit` (`212d934e3`), graduates overlay `mount_generation >= 1` with `0 Hz` `workbench_settle` (`65d53d170`), adds Unicode folded fuzzy scoring to `Palette32` (`380f59d80`), and upgrades Tank/Hop/Invade to PBR v5 hero rigs across 76 games and 76 katas (`8ae4cdee5`). Wave AJ adds opt-in `kit-driver` `PnBackendDriver` adapters for `OsLeaf`, mobile, and TV surfaces with theme validation and ceiled TV safe insets (`0f46177b2`, `240184c14`), upgrades flagship core to PBR v6 rain ripples, micro-normals, Fresnel plasma, and prism FX (`3a50381c4`), graduates the CSP inline-style guard with relay `#`/`@` rejection (`46536456a`), and ships `Prism Bomber` 3D grid arena with Kata 20 (`d3d4c2a99`, 80-game, 80-kata suite). Wave AK wires native fonts into `kit-driver` and publishes the `/cookbook-pn-kit/` route (`3bb4ac76a`), retries live CSP header edge propagation checks (`3dc28aba9`), and ships the light-mode hero-mark emblem variant (`511c647ee`). Wave AL ships `Prism Meteor` 3D vector field and Kata 21 (`f41e726e3`, 84-game, 84-kata quartet parity) and retries live font header checks on edge propagation (`36c11c840`), and `Prism Missile` 3D sky shield and Kata 22 (88-game, 88-kata quartet parity, `e5c3de3d2`). Wave AM completes M3B Batch 9 for the `63/63` widget catalog (`239011fbb`), adds `CachedGlyphProvider` atlas caching and full `pn-kit` re-exports (`012340ecf`), sanitizes proximity disclosures and surfaces the active DTN HUD (`77fd4ebfb`), upgrades runner, match3, breaker, and drift to PBR v7 (`a6e058e6c`), and aligns 24-theme 48-state copy with the studio `F5` button (`22299a4a4`). Wave 17 adds `Prism Lander` 3D lunar descent, PBR v7 sync, and Kata 23 (92-game, 92-kata quartet parity, `99be5970f`). Wave AN completes M3B Batch 10 for the `68/68` widget catalog (`ad4e04ebf`), upgrades tower, pinball, and star to PBR v8 (`33956ef0a`), publishes preventive GUI and trusted-chrome assurance `PN-ASSURE-01..06` (`260929b21`), makes `pn_host.h` polyglot C++23 (`46b304227`), adds `xtask` theme parity check and Miri `kit-driver` coverage (`75db7be61`), and adds `M17`–`M18` hostile-input fuzz-smoke coverage (`764d9c5aa`, `77603e593`). Wave 18 adds `Prism Viper` 3D centipede shooter with `Prism Twin` and Kata 24 (96-game, 96-kata quartet parity). Wave AP adds `pn-kit` RGBA framebuffer readback, surface widget introspection, and Batch 9–10 six-surface verification (`fb1016688`), wires M3B Batches 9–10 into `WorkbenchM3bChrome` and `PnKitHost` (`aff9453b3`), adds scrubbed `panic`/`gpu_reset` counters and the `FfiFaultRing` telemetry bridge (`399661e83`), fails closed on DTN `u32` counter overflow (`b885cfa34`), hardens `scrub_k_inv_12` and PEM UTF-8 slicing (`8c4113f44`), and requires opaque ARGB channels and bounded `alpha_bps` in theme admission (`62759065e`). Wave 19 adds `Prism Vortex` 3D tube shooter with `Prism Echo` and Kata 25 (100-game, 100-kata quartet parity). Wave AQ tracks `Prism Viper` (`72977c8f6`), completes M3B Batch 11 for the `73/73` widget catalog (`ab5c02087`), implements `PN-ASSURE-01`, `02`, `03`, and `06` TrustedChrome `0x0008` banners, six-surface taint provenance/APCA floor, and Unicode glyph spoof guard (`36f9e60bc`, `a5b19a3ad`, `e11130396`, `1d3dfc3a9`), adds `M19` hostile-input fuzz-smoke (`9ccfbef6b`), upgrades flagship rendering to PBR v10 (`b278e32ad`) and PBR v11 (`dc4c0075b`), adds `flake.nix` and multi-arch OCI (`d82f87507`), and hardens `pn-render` shadows, cell backend, and glyph-atlas LRU (`a1fe14c59`, `1445c3979`, `5047c8a8f`). Wave AR adds `Prism Vortex` 3D tube shooter and Kata 25 (100-game, 100-kata quartet parity), completes M3B Batch 12 website component widgets (`78/78` catalog, `c6f179a30`), houses canonical zero-JS website components in `pn-web`/`pn-kit`/`pn-site` (`79ed05920`), exports `PN-ASSURE` overlay primitives with Batch 11 six-surface verification and `PN-ASSURE-05` clean-twin/planted-positive liveness gates (`b989d8b1d`, `5e21d14cf`), adds `M20` hostile-input fuzz-smoke for `FfiFaultRing` tail and Batch 2/4/5 widgets (`2d7eff21c`), hardens airgap receipt/pairing, 4 KiB fault-ring, and `TextArea`/`Combobox`/ARIA (`90fa4df1d`, `e42f450ef`, `cccd729b4`), and derives 3D Foundry favicons, `icon.jpg` marks, and unified `foundry-hero` backdrop (`9f3ea554c`). Wave 20 adds `Prism Dig` 3D subterranean tunneler with `Prism Pulse` and Kata 26 (104-game, 104-kata quartet parity). Wave AS adds `Prism Dig` 3D subterranean tunneler and Kata 26 (`77536c3b9`, 104-game, 104-kata quartet parity) and rejects TOML leading-zero integers in `OpticalFrontierSheet` (`1cc979dea`). Wave 21 adds `Prism Defend` 3D wrap-around planet defender with `Prism Warp` and Kata 27 (108-game, 108-kata quartet parity). Wave AT adds PBR v11.1 grounded nocturnal skyline, Nyquist 3D AA, brushed titanium, and spinning drift tires (`162964037`), M3B Batch 11-12 chrome (`78/78`) and zero-JS website kit verified across six surfaces and CI Sharbh example (`029719a71`, `fee337123`, `47e5347cd`), Prangri P3 `pn-ffi` boundary caps and zero-unsafe gate (`PN-ASSURE-04`/`05`, `2f167120d`, `c575b25f4`), `M21` hostile-input fuzz-smoke for `pn-web` and Batch 11-12 href/disabled ARIA guards (`d43437e10`), `M1` minifier, immutable SHA-256 CSS, dynamic scan, and manifest v2 (`6a060e8bc`), `v0.1.0-alpha.N` public desktop preview (`def674a10`), `SHULNI_SHA` `7ea53ff9` (`55bc015c8`), and `pn-web`/`pn-widgets`/optical QR hardening (`29ec54751`, `75accd6c9`, `c5c0aa3e4`, `357f4bd05`). Wave AU adds `Prism Defend` Kata 27 (108-game, 108-kata quartet parity), `M22` hostile-input fuzz-smoke (`c2cb6b67a`), `no-FOCUSED` ARIA invariant on `DISABLED`/`INERT` nodes (`5169e5243`), `TextField` scrubbing and `PnKitHost::register_driver` bounds (`5caf398b6`), `PN-ASSURE-04` gate (`a4d0b7923`), `SHULNI_SHA` `612132ca` (`3f03076f3`), CSP/relay/href/WGSL hardening (`ea3ce0f2d`), manifest v2 workflows (`46267885a`), locked `nx.<sha12>.css` extraction and immutable hashed CSS headers (`47c807a`, `f54c7f8`), and unused `third_party`/SVG cleanup (`990738dfd`, `3ca53a64c`). Wave AV adds `M3` removal of `prefs.js` enforcing `0 B` JS and Tier-1 `script-src 'none'` (`f43281aa4`), `PBR v13` TRON Legacy/Ares obsidian glass and anamorphic bloom (`91dc6caa7`), `hello_world`, `pn-gui`, `PnWindow`, and `FirstHourReceipt` (`c4fdc9b24`, `c037c1c97`, `3a36bb8e6`, `e3e1e0d27`), `M24` `desktop_host_contract` receipt and title sanitization coverage (`f767a7193`), Wave 3 `pn_diff` PPM parser parity and overflow-safe pixeldiff (`bf7dc800a`), `SHULNI_SHA` `7f5fa86e` sync (`cfafd2a32`), and `ADR-0016` desktop preview gate (`3a77d6e`). Wave 22 adds `Prism Joust` 3D aerial lance dueler with `Prism Dive` and Kata 28 (112-game, 112-kata quartet parity). Wave AW tracks `Prism Joust` (`6828e4a07`), `PBR v14` TRON Legacy ISO prism-silver optics (`de4562fa1`), `M4` hero fold, light solid bg, header consolidation, and selector normalization (`383666c46`), `pn-gui` packaging in desktop archives, Homebrew, and Scoop (`c7266e287`), `M25` hostile-input fuzz-smoke for `os_leaf`/`rollback` `PN-ASSURE-03` sanitization (`1953365e4`, `942f15e6e`, `72fcdab51`, `783abb39a`, `10b04e51d`), six-surface Band 2 seal verification for `M2`, `M3A`, and `M3B Batches 1-3` (`bb71d249b`, `6c2e98ae0`), `SHULNI_SHA` `f0331d39` (`999939867`), and `libxkbcommon-x11-dev` CI and `pn_assure_04_bounds` (`48cc3d915`). Wave 23 adds `Prism Climb` 3D neon girder climber with `Prism Lift` and Kata 29 (`29-ladder-align-window`, 116-game, 116-kata quartet parity). Wave 24 adds `Prism Blitz` 3D neon arena survivor with `Prism Orbit` and Kata 30 (`30-bolt-spread-angle`, 120-game, 120-kata quartet parity). Wave 25 adds `Prism Slice` 3D neon territory slicer with `Prism Cut` and Kata 31 (`31-trail-self-hit`, 124-game, 124-kata quartet parity). Wave 26 adds `Prism Burst` 3D neon odd-r hex orb cannon with `Prism Laser` and Kata 32 (`32-cluster-match-count`, 128-game, 128-kata quartet parity). Wave 27 adds `Prism Dash` 3D neon subterranean cavern digger with `Prism Shift` and Kata 33 (`33-gem-quota-exit`, 132-game, 132-kata quartet parity). Wave 28 adds `Prism Slide` 3D neon ice-block slider arena with `Prism Freeze` and Kata 34 (`34-crush-combo-score`, 136-game, 136-kata quartet parity). Wave 29 adds `Prism Vial` 3D neon capsule-and-virus purge chamber with `Prism Purge` and Kata 35 (`35-chain-cascade-score`, 140-game, 140-kata quartet parity). Wave 30 adds `Prism Raid` 3D vertical-scrolling canyon jet raid with `Prism Stealth` and Kata 36 (`36-bridge-gate-score`, 144-game, 144-kata quartet parity). Wave 31 adds `Prism Lode` 3D neon dig-and-escape vault platformer with `Prism Magnet` and Kata 37 (`37-gold-exit-unlock`, 148-game, 148-kata quartet parity). Wave 32 adds `Prism Rover` 3D side-scrolling lunar patrol buggy with `Prism Beam` and Kata 38 (`38-twin-cannon-hit`, 152-game, 152-kata quartet parity). Wave 33 adds `Prism Heli` 3D side-view rescue helicopter with `Prism Lift` and Kata 39 (`39-bunker-door-crack`, 156-game, 156-kata quartet parity). Wave 34 adds `Prism Lift` 3D multi-floor skyscraper spy heist with `Prism Cloak` and Kata 40 (`40-blackout-sight-cap`, 160-game, 160-kata quartet parity). Wave 35 adds `Prism Dive` 3D deep-sea submarine rescue with `Prism Bubble` and Kata 41 (`41-torpedo-depth-hit`, 164-game, 164-kata quartet parity). Wave 36 adds `Prism Dome` 3D orbital ring siege with `Prism Orbit` and Kata 42 (`42-mine-homing-step`, 168-game, 168-kata quartet parity). Wave 37 adds `Prism Fort` 3D isometric fortress trench assault with `Prism Shadow` and Kata 43 (`43-shadow-alt-band`, 172-game, 172-kata quartet parity). Wave 38 adds `Prism Disc` 3D dual-court light-disc duel with `Prism Deflect` and Kata 44 (`44-bank-angle-clamp`, 176-game, 176-kata quartet parity). Wave 39 adds `Prism Chef` 3D multi-floor girder kitchen slab-cascade platformer with `Prism Spice` and Kata 45 (`45-crush-cascade-bonus`, 180-game, 180-kata quartet parity). Wave AX tracks `Prism Climb` (`03b6eb020`), `PBR v15` nocturnal obsidian glass TRON Legacy look-dev (`49356a487`), `pn-kit` and `pn-desktop` on `/crates/` with usability spec (`9bd938d24`), closed source-build desktop preview gaps (`3230f2ecc`), Tantrh naming sync (`4b1ee2664`), Lane B bundle ID and QR drop clear (`4109272d3`), `pn-xtask` archive validation (`74c53f43c`), and Wave 3 `PN-ASSURE-03` `Cf` invisible-format parity (`228187334`). Wave AY tracks `Prism Blitz` (`0ad2b849e`, 120-game, 120-kata quartet parity), `PBR v17` Wave 3 TRON cinema optics (`25a2d599c`), `PROT_READ` SHM seqlock reader (`405e51e3b`), WebView rect-intersection occlusion (`db744561e`), `M28` hostile-input fuzz-smoke with `PN-ASSURE-03/04` inert-ARIA/snapshot/clipboard guards (`d09406cd9`, `e189927d1`, `e09a0e944`), Wave 3 `pn_web` Windows reserved slugs and atomic PPM writes (`d2e2d5921`, `ff1df9f87`), Tantrh arcade headings and canonical `500` CSS font weights (`6399162b0`, `c15db8512`), `20` ABI headers in release bundles (`7f4c2949c`), `pn-xtask` `version` and standalone `hook pre-push` (`5d0c6140e`, `e400d3009`), and `Rust 1.101.0` pin (`b9ab54e42`). Wave AZ tracks `Prism Slice` Kata 31 and `PBR v18` parity (`1039fb70b`, 124-game, 124-kata quartet parity), `prangri` flow manifest and `srx-flow` delegator (`634c863cb`), `pn-shell` `ProximityViewModel` disclosure sanitization (`8c59487f5`), and `pn-web` numeric-IPv4/IPv6-transition SSRF and extended Windows reserved stems (`4f614c4f5`), `safe_href` hostname validation (`4827b784e`), and `MAX_ARIA_PATCH_OPS` focus guard (`ce856544d`). Wave BA tracks `Prism Burst` Kata 32 (`3efec9d7b`, 128-game, 128-kata quartet parity), `pn-shell` Zone-0 airgap badge and optical modal validation (`980c455bb`), 13-crate modular source split and `pn-xtask` large-file guard (`78b7bc6bf`–`bb4c0eb50`, `5d116ed84`), and prebuilt `tools-target` hook routing (`1fbf2e94b`). Wave BB tracks `Prism Dash` Kata 33 (`d21e96511`, 132-game, 132-kata quartet parity) and `pn-seam` `AirgapViewModel::validate` with `CONIN$`/`CONOUT$` Windows reserved stems (`27fec1359`). Wave BC tracks Architectural Editorial `nx.css` v2 redesign (`659d57248`), Wave 28 `Prism Slide` Kata 34 (`ea45b64d2`, 136-game, 136-kata quartet parity), `pn-shell` dismissible turn-0 hint chip and DTN HUD proximity validation (`c43452b66`, `cf84e1193`), `M30` streaming and tabular bounded sanitization (`b047ba1e9`, `b1476aaa4`), `pn-ffi` `sbc_evidence`/`sbc_uinput` hardening (`3643ad16a`), and 3-commit `pn-site` symlink, Markdown URL, and CLI `K-INV-12` hardening (`f9ff5fd05`, `3623159fc`, `7a9cdb8ac`). Wave BD tracks `Prism Vial` Kata 35 (`74d86656`, 140-game, 140-kata quartet parity), `sbc` and `web` probe CLI, symlink, and stderr hardening (`79170295a`), and `pn-xtask` non-incremental pre-push checks (`746069373`). Wave BE tracks Wave 30 `Prism Raid` Kata 36 (`3b440448f`, 144-game, 144-kata quartet parity), `M31` 22-composite bounded UI text migration (`47b075814`, `0d8c2605b`, `18c7a8d1c`), `DtnSpoolHudView::validate` (`b4c3b95f5`), `ci-macos` (`c37e103d9`), and `pn-desktop`/`pn-arcade`/`pn-island` hardening (`347fe5443`, `314269dde`). Wave BF tracks Wave 31 `Prism Lode` Kata 37 (`97c097b48`, 148-game, 148-kata quartet parity), hardware-adaptive morphing `nx.css` v3 and v3.1 editorial polish (`b47c557b3`, `04065ab71`), zero-JS `/components/` gallery (`04aad6be7`), live multi-widget theme gallery (`a402e3979`), `M32` and `M33` hostile-input fuzz-smoke (`f35218157`, `c7e4bee68`), `pn-platform`/`pn-core`/`pn-shell` reparse-point and `K-INV-12` hardening (`62161f488`–`425befa10`), and `SHULNI_SHA` `45f341b5` (`28cdca2a0`). Wave BG tracks Wave 32 `Prism Rover` Kata 38 (`56eead229`, 152-game, 152-kata quartet parity), Wave 3 `Q16.16` `APCA-W3` and `OKLab` LUTs in `wave3/pn_core/src/theme.sn` (`744c4912f`), `vkms` SBC KMS/VT/uinput CI (`b4d2deb1c`, `42893ef48`, `55f7f9fe4`), v2 brand assets (`dac21a2af`), 9-lane parallel Miri CI (`ee119b1e2`), `M34`–`M35` hostile-input fuzz-smoke (`3a2d2b80c`, `f685c221e`), and `pn-xtask`/`pn-site`/`pn-desktop`/`pn-web`/`pn-sbc` `K-INV-12` and Windows reparse-point hardening (`90a65e2f0`–`c221be24d`). Wave BH tracks Wave 33 `Prism Heli` Kata 39 (`db057d55`, 156-game, 156-kata quartet parity), `nx.css` v3.2 morph coverage and eyebrow pills (`3bc22842`), `M36` CSI `K-INV-12` and `CopyableCodeChip` fuzz-smoke (`9edc8d719`), fail-closed `dtn_spool_hud` (`3ce8e00b0`), and `pn-cli`/`pn-core`/`pn-desktop`/`pn-xtask`/`pn-sbc`/`pn-widgets`/`pn-site` `K-INV-12`, HTTP, symlink, and Windows reparse-point hardening (`b59dcbd6`, `00aa898b`, `2536457f`, `003ea93dd`, `9b621b046`). Wave BI tracks Wave 34 `Prism Lift` Kata 40 (`aed147675`, 160-game, 160-kata quartet parity), brand v3 emblem cutouts and bold lockups (`f1fdbc7f9`), Wave 3 integer SDF AA rasterizer in `wave3/pn_render/src/sdf.sn` (`b8c09dde6`), `SHULNI_SHA` `8c495047` (`53ab34430`), per-crate and borrow-model Miri CI (`7df291a93`), `M37`–`M38` fuzz-smoke (`eaf18e6c0`, `7bd7c1fd7`), and `pn-shell`/`pn-sbc`/`pn-seam`/`pn-flagship`/`pn-widgets`/`pn-desktop`/`pn-ffi` `K-INV-12` and Windows reparse-point hardening (`417d2ddee`–`d3a0b93cd`). Wave BJ tracks Wave 35 `Prism Dive` Kata 41 (`599b50f51`, 164-game, 164-kata quartet parity), `nx.css` v3.3 borderless tonal elevation (`e68cce50d`), brand v4 Trio shields (`889245bfb`), `Gfx-M1` `BackdropLeaf`, opacity guardrails, telemetry fault pin, and `pn-backdrop-sys` (`dd914f153`, `dcb23bbd5`, `2316e45dd`), `ThemePackV1` codec graduated to `wave3/pn_core/src/theme_pack.sn` (`a3765a085`, `ffa96bcb7`), 47 grounded game narratives (`37305e042`), `M39`–`M40` fuzz-smoke #50 (`4d159a69e`, `b6374ee95`), `posture.rs` split (`4f160925e`), and `K-INV-12`, prealloc, and example hardening (`9f7f176dc`–`f6e18ac6a`). Wave BK tracks Wave 36 `Prism Dome` Kata 42 (`56a71a31f`, 168-game, 168-kata quartet parity), Wave 3 R8 glyph atlas shelf and LRU planner in `wave3/pn_render/src/glyph_atlas.sn` (`feba21069`), and bounded six-surface framebuffer sizes under `cfg(miri)` (`0be3e031d`). Wave BL tracks Wave 37 `Prism Fort` Kata 43 (`9d5ccb297`, 172-game, 172-kata quartet parity), `Gfx-M2` `shader_pack` validator, `RenderGraphPlan`, `OffscreenPool`, and `ADR-0018` (`0b89816c7`), fail-closed `pn-shell` receipt/proximity modal accessors (`7bcbd52a6`), and `pn-xtask`/`pn-ffi` fail-closed `fsio` and CLI hardening (`80b37557c`, `47824db3b`, `fc7868546`). Wave BM tracks Wave 38 `Prism Disc` Kata 44 (`35259e066`, 176-game, 176-kata quartet parity), `nx.css` v3.4 borderless tables, diptychs, and chrome (`800107e02`), `M41` fuzz-smoke #51 and `K-INV-12` CSI/prealloc hardening (`a4a7d0acf`–`596245312`), `pn-seam` whitespace posture rejection (`eda3e4a76`), and `pn-shell` workbench `cfg(miri)` framebuffer bounds (`e05e72a3b`). Wave BN tracks Wave 39 `Prism Chef` Kata 45 (`b6799476c`, 180-game quartet parity), Wave 3 `F5` optical blur control plane and Kawase math in `wave3/pn_render/src/optical.sn` (`5401133b5`), `pn-site` game narratives split under the 800-line ceiling (`1a03b6ccf`), and live `AirgapLocal` optical frontier enforcement in `pn-shell` (`751c8eabf`). Wave BO tracks Wave 40 `Prism Serve` Kata 46 (`667a7b337`, 184-game quartet parity), pure-data `SRXSPK01` binary parser and `pn-kit` exports (`09c5e9e22`), fail-closed `lane_b_quarantine_view` in `pn-shell` (`bafd5c221`), Proposed `ADR-0019` gated single-OS desktop launcher addendum (`25b8b5830`), quarantined `xr_peer_v1` RFC in `design/xr.md` (`436f93379`), `zbus` `5.19.3` (`RUSTSEC-2026-0752`, `7653d2afd`), `pn-xtask` fd-based nofollow release and hook hardening (`da32bdfb`, `69d2f99c`), v4 vector brand marks (`a460cd654`), and sovereignty `.srx/ratchet.toml` (`15bf801f9`). Wave BQ tracks Wave 41 `Prism Rally` Kata 47 (`893bce2db`, 188-game quartet parity) and `pn-site` subpage borders converted to Rex elevation levels (`417355e82`). Wave BR tracks Wave 42 `Prism Pipe` Kata 48 (192-game quartet parity). Wave BS tracks Wave 43 `Prism Sweep` Kata 49 (196-game quartet parity).

> [!NOTE]
> **Release status (`VERSION 0.0.1`):** Per [ADR-0003](./adr/0003-shulni-exclusive.md) and [ADR-0004](./adr/0004-shulni-evolution.md), pure **Prangri (`pn`)** UI logic compiles from **Shulni (`.sn`)** behind flat-slab C11 ABI seams (`pn-ffi`), while thin OS, GPU, IME, and ARIA leaves remain native. Today this repository ships `10` Wave 2 `.sn` modules, `10` Wave 3 multi-module `.sn` packages (`pn_seam`, `pn_core`, `pn_widgets`, `pn_layout`, `pn_render`, `pn_platform`, `pn_diff`, `pn_web`, `pn_sbc`, `pn_shell`), `pn-ffi`, `10` zero-dependency Rust differential verification oracle crates (`23/23` gates), and the dedicated website ([prangri.dev](https://prangri.dev/)). The Shulni compiler (`srx-sn`) lives in [Tantrh/shulni](https://github.com/Tantrh/shulni). The host ADE lives in [Tantrh/sharbh](https://github.com/Tantrh/sharbh).

<!-- srx:sync:start:readme_inventory -->
**Verified repository inventory (`cargo xtask docs sync`):** `10` Wave 2 `.sn` modules, `10` Wave 3 multi-module `.sn` packages (`pn_core`, `pn_diff`, `pn_layout`, `pn_platform`, `pn_render`, `pn_sbc`, `pn_seam`, `pn_shell`, `pn_web`, `pn_widgets`), `20` total Shulni UI modules/packages, `10` zero-dependency Rust differential oracle crates, `23/23` live verification gates (`.srx/gates.yaml`), and `20` ADRs (`0001`–`0020`).
<!-- srx:sync:end:readme_inventory -->

---

## Architecture

Ten zero-dependency Rust workspace crates hold the runtime today. Shulni (`.sn`) mirrors in `wave2/` and `wave3/` run dual-run parity through C11 ABI seams in `pn-ffi`. Native window, font, and `AccessKit` leaves stay in `pn-desktop`. Prangri graduates behind `StranglerSeam` without blocking Sharbh Track A:

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./brand/assets/architecture-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="./brand/assets/architecture-light.svg" />
    <img alt="Prangri StranglerSeam and any-screen topology diagram showing pn-seam, core/layout/platform/widgets/diff crates, render/web/sbc backends, and pn-shell 23-gate runner" src="./brand/assets/architecture-dark.svg" width="100%" />
  </picture>
</p>

```mermaid
flowchart TD
    OsIn["OS window input"] --> Ev["pn-core WidgetEvent"]
    Ev --> Win["pn-kit PnWindow (pn-desktop)"]
    Chord["pn-platform KeyChord, clicks"] --> Wb["pn-shell PrangriWorkbench"]
    Wb --> Split["pn-layout split_pane_rects_pair"]
    Wb --> Widgets["pn-widgets (M3B catalog)"]
    Win --> DL["pn-core SrxDisplayList"]
    Widgets --> DL
    DL --> Comp["pn-render SoftwareCompositor"]
    DL --> Web["pn-web (Canvas2D, WGSL, DOM)"]
    Comp --> Px["Desktop and TV pixels"]
    Intent["UiIntent (8-byte C11 IntentItem)"] --> Seam["pn-seam SeamHost (reference)"]
    SbcIn["SbcIntent and SbcViewModel"] --> Sbc["pn-sbc SbcHost (srx-sbc)"]
    Seam --> Scene["pn-sbc SbcScene cells"]
    Sbc --> Scene
    Scene --> Fb["SBC framebuffer, PPM, FNV-1a"]
    Wb --> Gates["pn-shell 23-gate suite, srx-gui"]
```

The code has four frame hosts. Each host has one input type. [ADR-0017](./adr/0017-host-contracts.md) (`Accepted`) records the boundaries and the accepted layered split.

| Host | Input | Output | Status |
| :--- | :--- | :--- | :--- |
| `pn-kit::PnWindow` over `pn-desktop::DesktopHost` | `WidgetEvent` | `SrxDisplayList` to `softbuffer` | Public desktop preview (`ADR-0016`) |
| `pn-shell::PrangriWorkbench` | `KeyChord`, pointer clicks, clipboard | `SrxDisplayList` to `SoftwareCompositor` | `srx-gui` and gate suite host |
| `pn-sbc::SbcHost` | `SbcIntent`, `SbcViewModel` | `SbcScene` cells, PPM | `srx-sbc`, `pn-island`, site proofs |
| `pn-seam::SeamHost` | `UiIntent` | `SbcScene` cells | Reference host, test consumers only |

`UiIntent` is the coarse `StranglerSeam` command type. Its C11 wire form is 8 bytes. `PrangriWorkbench` queues `UiIntent` values for focus, morph, and text input, and `step_frame` applies them. The workbench uses fixed `split_pane_rects_pair` layout, which `wave3/pn_shell` mirrors. `LayoutTree` serves `pn-kit` authors only.

---

## Crate Architecture

Ten temporary Rust bootstrap oracle crates share one workspace (`#![forbid(unsafe_code)]`) until Shulni (`.sn`) ports pass all `23` gates per [ADR-0003](./adr/0003-shulni-exclusive.md), plus excluded tooling and support crates:

| Crate | Binary | Purpose |
| :--- | :--- | :--- |
| `crates/pn-core` | — | Display list IR (`SrxDisplayList`), `SealedSafety` `CachedVectorTile` rejection (`8ffd662`), `F0`–`F5` adaptive morph kernel, concentric fidelity radii and 3-mode density spacing (`a9e1a76e`), overlay stack, TV tile focus grid, `AccessKit` coalescer, and telemetry sink. |
| `crates/pn-diff` | — | Binary `P6` PPM decoder, `pixeldiff` regression comparator, heatmap renderer, and `48`-state theme swatch sheets. |
| `crates/pn-layout` | — | Integer Flex/Split `LayoutTree`, reactive `SignalGraph` with cycle breaker, typed text offsets, and `HeightIndex`. |
| `crates/pn-platform` | — | Clipboard quarantine, SHM seqlock, `UiStateStore` (`ui_state` byte/duplicate-key limits and `save_atomic` retries, `76b6cbb`), CUJ 2 GPU recovery, `KeybindingResolver`, and `GlyphRasterizer`. |
| `crates/pn-render` | — | 3-band software compositor, Phase-B `F5 Optical` Dual Kawase pipeline, 1-strike breaker, and `Dormant0Hz` purge (`d5b67345`), LRU vector tile cache, frame pacer, and `WebGPU` failover state machine. |
| `crates/pn-sbc` | `srx-sbc` | Blitter, clean-room `8x16` font ROM, dirty-row grid, `W2` 4-pane scene, `G13` 48-state theme audit, `DisplaySurface`, hostile input sanitizer, `FocusRing`, `SbcHost`, PPM export, and Wave 2 ABI parity. |
| `crates/pn-seam` | — | `StranglerSeam` trait contracts, retained arenas, `AtlasSlab`, and `SeamHost`. |
| `crates/pn-web` | — | Zero-`wgpu` `GLYPH_GRID_WGSL` packer, `Canvas2dBackend`, DOM IME/ARIA/search bridge, and `VER-SURF-67` CSP guards. |
| `crates/pn-widgets` | — | Pull-based virtual viewport, code editor, unified diff, command palette, sealed `SafetyCapsuleCard`, and TV tile wallboard. |
| `crates/pn-shell` | `srx-gui` | Integrated `PrangriWorkbench`, `23`-gate verification suite, `pn-shell` reference catalog and `refcheck_core` (`2e856298`), Workbench `Dormant0Hz` optical purge and `G18` Phase-B `F5` verification (`dccf3df3`), and `diff-ppm` / `swatch-sheet` CLI. |
| `crates/pn-site` | *(excluded)* | Pure-Rust zero-JS static site generator for `prangri.dev`. |
| `crates/pn-xtask` | *(excluded)* | Pure-Rust repository checks, docs sync, plan DAG, ABI, SBOM, and site CLI. |
| `crates/pn-arcade` | *(excluded)* | Interactive browser arcade game core compiled to WASM for `/play/`. |
| `crates/pn-arcade-sys` | *(excluded)* | Thin `wasm32` bindings and WebGL2 host bridge for `pn-arcade`. |
| `crates/pn-island` | *(excluded)* | Event-driven Rust-WASM SBC studio core for `/play/studio/` (`48` CVD theme states, RGB565/C8, pixeldiff heatmap, `OverlayDispatcher` Band 2 hit-test, and `F0`–`F5 Optical` probe tiers, `55b08ced`). |
| `crates/pn-island-sys` | *(excluded)* | Thin `wasm32` bindings and SRI boot loader for `pn-island` (`<= 120 KiB` gzip cap). |
| `crates/pn-ffi` | *(excluded)* | C-ABI facade, Wave 4 zero-dep live OS fidelity probes (`f2a292a`, `1d888d4d`), CPU-first `DesktopHost` spike (`SRX_GUI_BACKEND`, `eab016ed`, `ebf58ccf`), atomic `DesktopHost::resize` (`ec352b1f`), and `AccessKit`/`ShapedRunCache` hardening (`34d7387f`). |

Core routes on [prangri.dev](https://prangri.dev/) and `gh-pages` ship `0 B` WebAssembly and use `prefs.js` (`script-src 'self'`, `connect-src 'none'`, zero `wasm-unsafe-eval`) for theme, morph, and density state. Opt-in `/play/studio/` and `/play/<game>/` islands (including [`SKYRAIL`](https://prangri.dev/play/skyrail/), [`PRISM`](https://prangri.dev/play/prism/), [`SHATTER`](https://prangri.dev/play/shatter/), [`PRISM BEACON`](https://prangri.dev/play/beacon/), [`PRISM RICOCHET`](https://prangri.dev/play/ricochet/), [`PRISM APEX`](https://prangri.dev/play/apex/), [`PRISM PULSAR`](https://prangri.dev/play/pulsar/), [`PRISM PUTT`](https://prangri.dev/play/prismputt/), [`PRISM CUE`](https://prangri.dev/play/prismcue/), [`PRISM BOWL`](https://prangri.dev/play/prismbowl/), [`PRISM RINK`](https://prangri.dev/play/prismrink/), [`PRISM STACK`](https://prangri.dev/play/prismstack/), [`PRISM MAZE`](https://prangri.dev/play/prismmaze/), [`PRISM CYCLE`](https://prangri.dev/play/prismcycle/), [`PRISM ROLL`](https://prangri.dev/play/prismroll/), [`PRISM CROSS`](https://prangri.dev/play/prismcross/), [`PRISM TANK`](https://prangri.dev/play/prismtank/), [`PRISM HOP`](https://prangri.dev/play/prismhop/), [`PRISM INVADE`](https://prangri.dev/play/prisminvade/), [`PRISM BOMBER`](https://prangri.dev/play/prismbomber/), and [`PRISM METEOR`](https://prangri.dev/play/prismmeteor/)) run behind SHA-256 SRI and scoped CSP headers (`script-src 'self' 'wasm-unsafe-eval'`, `connect-src 'self'`, `worker-src 'none'`).

---

## Problem Statement

Current GUI stacks for developer tools and code agents create five failures across desktop, web, and low-memory hardware:

1. **Electron memory bloat:** Chromium and Node shells consume `741`-`2,397 MiB` idle RAM. That footprint fails on `512 MiB` ARM single-board computers without GPU drivers or Mesa `Lavapipe`.
2. **Framework lock-in in specs:** Direct references to one UI toolkit's internal state types leak into domain specifications and block clean renderer swaps.
3. **Oversized browser GPU bundles:** Compiling full GPU shader stacks to `wasm32` yields roughly `23 MB` compressed payloads and breaks native `Cmd+F`, IME, clipboard, and ARIA support.
4. **Hostile OS input surfaces:** Unfiltered clipboard bytes, malformed font tables, untrusted control sequences, and occluded risk badges expose security boundaries to spoofing and crashes.
5. **Incompatible transitive licenses:** Copyleft and excluded dependencies (`MPL-2.0`, `LGPL`, and bundled `OFL-1.1` fonts) violate the clean-room `Apache-2.0` license boundary.

### How Prangri Compares

| Toolkit | Core License | Embedded / Commercial Trap | Idle Memory Class | Web Bundle Strategy | Hostile-Input Defense |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Prangri (`pn`)** | `Apache-2.0` | **None** (permissive all tiers) | `<= 32 MiB` SBC; `<= 180 MiB` Desktop (`Target`) | Zero-`wgpu` WGSL + Canvas2D (`<= 2.0 MiB` gzip, `Target`) | Clipboard quarantine and unspoofable Safety Capsules |
| **Electron** | `MIT` (large dep tree) | High RAM/battery & Chromium CVE surface | `741–2,397 MiB` (`Measured`) | Native Chromium | Shared DOM/WebView surface |
| **Slint** | GPLv3 / Royalty-free / Commercial | **Mandatory commercial license for embedded systems** | `< 300 KiB` MCU (`Measured` vendor) | `wasm32` canvas | App-level responsibility |
| **Qt / QML** | GPL / LGPL / Commercial | Dynamic-link LGPL burden or per-seat royalties | Tens of MiB + C++/JS runtime | Heavy Qt WASM payload | App-level responsibility |
| **GPUI (`Zed`)** | `Apache-2.0` | None (`cbindgen` patch for strict allowlists) | `176–234 MiB` Desktop (`Measured`) | ~`23 MB` compressed WASM (reported) | App-level responsibility |
| **LVGL 9** | `MIT` | None (unsafe C memory model) | `64–512 KiB` MCU (`Measured` vendor) | Emscripten demo only | Manual C bounds and safety |

---

## Performance and Gate Budgets

> **All values in this section are `Target`.** No row below has a `Measured (<hardware>, <command>)` result yet. The `23` CPU gates (`cargo run --bin srx-gui -- gates --json`) and SBC workloads (`cargo run --bin srx-sbc -- workloads --json`) check contracts. They do not measure these budgets. [DEFERRED.md](./DEFERRED.md) tracks each open hardware run.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./brand/assets/budgets-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="./brand/assets/budgets-light.svg" />
    <img alt="Prangri any-screen memory and bundle budgets chart comparing desktop PSS, SBC VmRSS, and pn-web gzip payload against Electron and full wgpu stacks" src="./brand/assets/budgets-dark.svg" width="100%" />
  </picture>
</p>

### Desktop Preview Budgets (`Target`)

| Surface | Gate / Metric | Status | Target | Hard Fail Limit |
| :--- | :--- | :--- | :--- | :--- |
| **Desktop** | `W1` idle memory (`1440p`, `t=90 s`) | `Target` | `<= 180 MiB` PSS | `> 250 MiB` `VmRSS` |
| **Desktop** | `W1` dormant rate (`VER-SURF-28`) | `Target` | `0 Hz`, `< 0.5%` CPU | `> 0 Hz` or `>= 1.0%` CPU |
| **Desktop** | `W2` keystroke isolation | `Target` | Untouched panes never repaint | Any spurious repaint |
| **Desktop** | `W3` typing latency (`120 Hz`) | `Target` | `p50 <= 8 ms`, `p99 <= 12 ms` | `p99 > 16.67 ms` |
| **Desktop** | `W4` observer leaks (`VER-SURF-26`) | `Target` | `0` leaked observers (`50` morphs) | `> 0` leaks |

### Later-Tag Budgets: Web, TV, and SBC (`Target`)

These surfaces are not in the desktop preview. Their budgets are later-tag `Target` values only.

| Surface | Gate / Metric | Status | Target | Hard Fail Limit |
| :--- | :--- | :--- | :--- | :--- |
| **Web** | `W5` `srx-web` gzip payload | `Target` (`v0.3.0`) | `<= 1.5 MiB` | `> 2.0 MiB` (`2,097,152 B`) |
| **Web** | `W5` `GPUDevice.lost` x2 failover | `Target` (`v0.3.0`) | `<= 1.0 s` | `> 1.5 s` or dropped session |
| **Web** | `VER-SURF-67` DOM bridge and CSP | `Target` (`v0.3.0`) | Strict CSP, zero `wgpu` link | Any CSP bypass |
| **TV** | `VER-SURF-49`/`50` kiosk soak | `Target` (`v0.3.0`) | `72 h`, `<= 1 MiB` RSS slope, `100%` D-pad reach | Any unreachable tile |
| **SBC** | `G14` idle `VmRSS` (`512 MiB` SBC) | `Target` (`v0.2.0`) | `<= 32 MiB` (`<= 24 MiB` probe) | `> 32 MiB` |
| **SBC** | `G14` dormant and flood CPU ([ADR-0002](./adr/0002-sbc-architecture.md)) | `Target` (`v0.2.0`) | `<= 0.5%` dormant, `<= 5.0%` at `30 Hz` flood | `> 5.0%` (stop-loss) |
| **SBC** | `G14` probe C11 source budget | `Target` (`v0.2.0`) | `<= 300 LOC` | `> 300 LOC` |
| **SBC** | `G13` blitter cap and swapchain | `Target` (`v0.2.0`) | `1080p` max, `1,000` tear-free frames | Any busy-slot write |
| **SBC** | `G13` palette and accessibility parity | `Target` (`v0.2.0`) | `48` theme/`CVD` states pass `WCAG 2.1` | Any contrast or `CVD` failure |

---

## Security Model

Prangri treats every OS event, clipboard byte, font table, and embedded view as untrusted input:

1. **Hostile OS input quarantine (`INV-GUI-02`):** `pn-platform` and `pn-sbc` sanitize clipboard payloads, reject malformed fonts, and strip untrusted control sequences.
2. **Unoccludable Safety Capsules (`INV-GUI-08`):** `pn-sbc` enforces non-occlusion and locks `48` theme and `CVD` states to `WCAG 2.1` contrast rules.
3. **Web CSP airlock (`VER-SURF-67`):** `pn-web` enforces strict CSP isolation and links zero `wgpu` or `naga` code.
4. **Read-only shared memory framing:** `pn-platform` maps viewport frames read-only (`PROT_READ`) with bounded seqlock retries.
5. **Zero-unsafe bootstrap boundary:** All `10` Rust bootstrap oracle crates enforce `#![forbid(unsafe_code)]`, `unwrap_used = "deny"`, and `expect_used = "deny"`.

### Verified Toolkit Capabilities

* **Four `SafetyModal` posture views ([ADR-0007](./adr/0007-airgap-proximity.md)):** `AirgapViewModel` with `AirgapReceiptPrompt`, `ProximityPairingSheet` with `DtnSpoolHudView` (`crates/pn-seam/src/posture.rs`), optical `SyncFrontier` QR summary sheet (`crates/pn-shell/src/workbench/optical.rs`) with `CameraGuard32` teardown (`crates/pn-web/src/security.rs` and `wave3/pn_web/`), and `LaneBQuarantineView` with `LaneBDecision` approval/rejection gate (`crates/pn-shell/src/workbench/modals.rs`).
* **ABI parity, shadow cutover, and hardening ([ADR-0008](./adr/0008-abi-parity-and-snapshot-replay.md)):** `pn-ffi` drives `srx-sbc` and `srx-gui` shadow host cutover behind `SRX_CORE_BACKEND` (`rust|shulni|dual`), enforces guarded `SafetyModal` `overlay_pop_protected` / `overlay_dismiss`, ships the unified 3-OS `OsLeafBridge` (`ADR-0006`) with fuzz-verified `MacOsTextInputClient`, and passes `10` adversarial fuzz-smoke boundaries (`display_list_compositor`, `replay_snapshot_json`).
* **Hit-testing, adaptive fidelity, and icons (`ADR-0011` / `ADR-0012`):** `OverlayDispatcher` enforces Band 2 pointer hit-testing and scrim absorption with `.srx/shulni.lock` pinning (`ADR-0012`). Unified allocation-free adaptive fidelity (`F0`–`F5`), `SealedSafety`, and native VRR pacing (`G17`/`G18`, `PN-F-037`) ship under `ADR-0011`, with `Apache-2.0` `srx-icons` IR replacing Lucide SVGs.
* **C11 ABI golden lock and SPDX 2.3 SBOM:** `cargo xtask abi check` verifies `.srx/abi-golden.yaml` against all Wave 2 and Wave 3 C11 headers. `cargo xtask sbom --check` verifies permissive license compliance and emits a deterministic `SPDX 2.3` JSON SBOM.
* **Live WASM Studio and Morph Showcase:** [`/play/studio/`](https://prangri.dev/play/studio/) runs `pn-island` (`<= 120 KiB` gzip WASM, `0 Hz` idle) including View Mode 2 BiDi/C0 Trojan-Source sanitization, and [`/showcase/`](https://prangri.dev/showcase/) presents zero-JS adaptive screen tiers across all six surfaces.

---

## Quick Start

Run the workspace checks, SBC workload gates, 23-gate suite, and static site verification locally:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Run SBC workload gates and the 23-gate Prangri suite
cargo run --bin srx-sbc -- workloads --json
cargo run --bin srx-gui -- gates --json

# Render a deterministic proof frame to PPM
cargo run --bin srx-gui -- preview-ppm --out target/prangri-preview.ppm

# Verify docs sync, C11 ABI lock, SPDX 2.3 SBOM, and dual-target static site (website + gh-pages)
cargo xtask docs check
cargo xtask abi check
cargo xtask sbom --check
cargo xtask site check
```

---

## Roadmap

| Stage | Scope | Status |
| :--- | :--- | :--- |
| **Wave 0 (`probes/sbc`)** | Throwaway KMS/DRM probe (`main.sn` and `main.c`, `<= 300 LOC`) under `G14`. | Active Scaffold |
| **Wave 2 (`srx-sbc` + `pn-sbc`)** | Tracked `wave2/sbc/abi/sbc.h` (`SRX_ABI_VERSION = 1`), UBSan harness, and `pn-sbc` ABI parity. | Active |
| **Phase B1 (`gpui`)** | Track A `srx-ui` on patched `gpui 0.3.x` behind `srx-kit` `StranglerSeam`. | Track A |
| **Phase B2 (`srx-gui`, conditional)** | `< 200 LOC` IME/`1x`-DPI spike and 3-crate desktop fallback if Phase B1 hits a Hard Fail. | Contingency Only |
| **Web and TV (`v0.3.0`)** | Single-bundle `srx-web` (`<= 2.0 MiB` gzip) with `WebGPU`-to-`Canvas2D` failover and TV kiosk. | Active Scaffold (`pn-web`) |
| **Telemetry Ring (`v0.4.0`)** | Attach `srx-telemetry` downstream to `UiTelemetrySink` with zero forward coupling. | Planned |

---

## Repository Structure

| Path | Purpose |
| :--- | :--- |
| `brand/assets/` | Official Prangri hero, face card, marks, architecture/budget SVGs, and Trika banners. |
| `brand/social/` | Platform-sized social media kits for X, YouTube, Instagram, Threads, and LinkedIn. |
| `brand/themes/prangri.toml` | Canonical `prangri-dark` and `prangri-light` OKLCH theme definitions. |
| `brand/drafts/` | Archived visual drafts and exploration renders for Prangri. |
| `design/` | Toolkit architecture briefs, layout studies, website design, and competitive audits (`gui.md`, `portal.md`, `renderer.md`, `sbc.md`). |
| `specs/` | Normative scene-graph, GPU compositor, input, accessibility, and SBC specifications (`renderer.md`, `sbc.md`). |
| `adr/` | Architecture Decision Records (`0001-toolkit.md`–`0011-adaptive-fidelity-unification.md`, `12` ADRs). |
| `principles/` | Ten normative constitutional principles (`P-01`–`P-10`) with `M-01` precedence. |
| `features/` | Six-surface capability matrix, sensible defaults, freeze ledger (`PN-F-001`–`033`), and YAML ledger. |
| `dossiers/` | Thirty-three contemporary GUI toolkit and agentic UI protocol dossiers across language, IDE, Misery-Floor, and agentic lineages. |
| `plan/` | Git-native backlog (`11` epics, `28` tasks) with acyclic TOML dependency DAG. |
| `probes/sbc/` | Wave 0 throwaway KMS/DRM probe (`main.sn` and `main.c`, `<= 300 LOC`). |
| `wave2/sbc/` | Wave 2 `srx-sbc` core (`sbc.sn`), tracked ABI header (`abi/sbc.h`), and UBSan harness (`sbc_harness.c`). |
| `wave2/runtime/` | Wave 2 Shulni runtime state machines (`runtime.sn`), tracked ABI header (`abi/runtime.h`), and UBSan parity harness (`runtime_harness.c`). |
| `wave2/layout/` | Wave 2 Shulni layout geometry (`layout.sn`), tracked ABI header (`abi/layout.h`), and UBSan parity harness (`layout_harness.c`). |
| `wave2/seam/` | Wave 2 Shulni `StranglerSeam` state machines (`seam.sn`), tracked ABI header (`abi/seam.h`), and UBSan parity harness (`seam_harness.c`). |
| `wave2/render/` | Wave 2 Shulni display-list and pixel math (`render.sn`), tracked ABI header (`abi/render.h`), and UBSan parity harness (`render_harness.c`). |
| `wave2/web/` | Wave 2 Shulni web isolation, bundle budget, camera guard, IME, and ARIA helpers (`web.sn`), tracked ABI header (`abi/web.h`), and UBSan harness (`web_harness.c`). |
| `wave2/platform/` | Wave 2 Shulni SHM seqlock, clipboard quarantine, keymap isolation, state header, and telemetry rate limits (`platform.sn`), tracked ABI header (`abi/platform.h`), and UBSan harness (`platform_harness.c`). |
| `wave2/widgets/` | Wave 2 Shulni viewport scroll, diff summary, palette selection, fuzzy scoring, safety tags, and TV tile geometry (`widgets.sn`), tracked ABI header (`abi/widgets.h`), and UBSan harness (`widgets_harness.c`). |
| `wave2/text/` | Wave 2 Shulni text classification, cell width, `UTF-8`/`UTF-16` lengths, cell wrap, and height index (`text.sn`), tracked ABI header (`abi/text.h`), and UBSan harness (`text_harness.c`). |
| `wave2/slab/` | Wave 2 `SN-PREREQ-2` handle-indexed flat-slab table, aligned bump arena, and `FNV-1a` frame batch ABI (`slab.sn`), tracked ABI header (`abi/slab.h`), and UBSan harness (`slab_harness.c`). |
| `wave3/pn_seam/` | First Wave 3 multi-module `sn.toml` package (`IntentRing256`, `FrameSlab4096`, `ObserverTable64` with `Handle<U64>`), deterministic `sn.lock`, tracked `abi/pn_seam.h`, and UBSan harness (`pn_seam_harness.c`). |
| `wave3/pn_core/` | Second Wave 3 multi-module `sn.toml` package (`SignalGraph64`, `OverlayStack32`, `TvGrid16` SCC graph), deterministic `sn.lock`, tracked `abi/pn_core.h`, and UBSan harness (`pn_core_harness.c`). |
| `wave3/pn_widgets/` | Third Wave 3 multi-module `sn.toml` package (`VirtualViewport128`, `UnifiedDiff64`, `Palette32`, `SafetyCapsuleState`, `TileWallboard`, `CodeEditor128`), deterministic `sn.lock`, tracked `abi/pn_widgets.h`, and UBSan harness (`pn_widgets_harness.c`). |
| `wave3/pn_layout/` | Fourth Wave 3 multi-module `sn.toml` package (`VER-SURF-36` UTF-8/UTF-16 offsets, cell wrap, `HeightIndex128`, and `G12` `SplitOut8`), deterministic `sn.lock`, tracked `abi/pn_layout.h`, and UBSan harness (`pn_layout_harness.c`). |
| `wave3/pn_render/` | Fifth Wave 3 multi-module `sn.toml` package (`FramePacerState`, `WebGpuFailoverState`, and `TileCache32` LRU cache), deterministic `sn.lock`, tracked `abi/pn_render.h`, and UBSan harness (`pn_render_harness.c`). |
| `wave3/pn_platform/` | Sixth Wave 3 multi-module `sn.toml` package (`GpuRecovery16`, `ShmReaderState`, clipboard quarantine, and `KeymapTable32`), deterministic `sn.lock`, tracked `abi/pn_platform.h`, and UBSan harness (`pn_platform_harness.c`). |
| `wave3/pn_diff/` | Seventh Wave 3 multi-module `sn.toml` package (`PixelDiffAcc`, binary `P6` `PpmBuf256` parser, and `SwatchRectOp` emitter), deterministic `sn.lock`, tracked `abi/pn_diff.h`, and UBSan harness (`pn_diff_harness.c`). |
| `wave3/pn_web/` | Eighth Wave 3 multi-module `sn.toml` package (`CameraGuard32`, `DomBridge256`, and `security.sn` origin/pairing/relay/budget/TV guards), deterministic `sn.lock`, tracked `abi/pn_web.h`, and UBSan harness (`pn_web_harness.c`). |
| `wave3/pn_sbc/` | Ninth Wave 3 multi-module `sn.toml` package (`C8Palette256`, `DirtyGrid64`, `FocusRing8`, `AnsiBuf64`, `G14` evaluator, and `SbcSwapState`), deterministic `sn.lock`, tracked `abi/pn_sbc.h`, and UBSan harness (`pn_sbc_harness.c`). |
| `wave3/pn_shell/` | Tenth Wave 3 multi-module `sn.toml` package (`PostureState`, `ShellModalState`, `WorkbenchState`, and `GateSuiteState`; `10/10` runtime crates hosted), deterministic `sn.lock`, tracked `abi/pn_shell.h`, and UBSan harness (`pn_shell_harness.c`). |
| `crates/pn-ffi/` | Excluded `#![deny(unsafe_code)]` FFI leaf mirroring all ten Wave 2 and ten Wave 3 C11 ABI headers with `size_of`/`offset_of!` parity, 3-OS `ADR-0006` `OsLeafBridge` and fuzz-verified `MacOsTextInputClient`, `SRX_CORE_BACKEND` rollback switch (`rust|shulni|dual`), `catch_unwind` guard, opt-in `link-wave2`/`link-wave3` dual-run tests, `pn-wave3-soak`, and `pn-ffi-bench`. |
| `crates/` | Ten temporary Rust bootstrap oracle crates and excluded `pn-site` build tooling (see [Crate Architecture](#crate-architecture) and [ADR-0003](./adr/0003-shulni-exclusive.md)). |

---

## Why the Name Prangri

<p align="center">
  <img src="./brand/assets/foundry-hero.jpg" alt="Prangri Hybrid Wave 5 + Cobra 3D foundry render in Indranila obsidian titanium, cobalt glass wings, Trishula on top, crescent moon, crystal cobra, and zero base" width="100%" />
</p>

<p align="center">
  <img src="./brand/assets/hero.jpg" alt="Prangri: Eight-armed luminous fair cosmic sapphire-blue winged guardian swooping downward with hooked raptor wings, viewer-right silver crescent moon, bare-neck hooded cobra, short ivory bead garland, and four uniform crowned companions" width="100%" />
</p>

<p align="center">
  <img src="./brand/assets/face.jpg" alt="Prangri close-up dark-oil face card portrait in cosmic sapphire-blue living-human realism with viewer-right silver crescent moon and bare-neck cobra" width="360" />
</p>

**Prangri** (`PRAHN-gree`) applies disciplined containment to user interfaces: it isolates untrusted external inputs and keeps every rendered surface deterministic and bounded. See [brand/ICONOGRAPHY.md](./brand/ICONOGRAPHY.md) for artwork and token rules.

<p align="center">
  <img src="./brand/assets/trinity-banner.jpg" alt="Sharbh Trika banner showing luminous fair-emerald Shulni rising inward from the left, harmonized Sharbh atop Mount Mandara (Mandar Parvat) with bipedal winged lion-minotaurs at the center apex, and cosmic sapphire-blue Prangri descending inward from the right" width="100%" />
</p>

<p align="center">
  <img src="./brand/assets/social-preview.png" alt="Prangri (pn) social preview card: Render .sn UI on desktop, web, mobile, tablet, TV, and SBC. Hybrid Wave 5 + Cobra 3D foundry emblem and matching squircle icon on deep Indranila grid canvas." width="100%" />
</p>

Explore the full Sharbh Vyuha: [**Sharbh**](https://sharbh.dev/) (`sr` / `srx`, ADE kernel), [**Shulni**](https://shulni.dev/) (`sn` / `.sn`, systems and UI language), [**Prangri**](https://prangri.dev/) (`pn`, Shulni-exclusive UI toolkit), and [**Mandrh**](https://mandrh.dev/) (`mn`, capability-isolated Agentic OS substrate).

---

## Documentation

| Doc | Contents |
| :--- | :--- |
| [principles/README.md](./principles/README.md) | Normative constitution (`P-01`–`P-10`) and conflict precedence. |
| [design/README.md](./design/README.md) | Vision (`prangri.md`), architecture, roadmap, GTM, workflows, journeys, and technical designs. |
| [features/README.md](./features/README.md) | Six-surface capability matrix, sensible defaults, and feature freeze ledger. |
| [dossiers/README.md](./dossiers/README.md) | Thirty-three contemporary GUI toolkit and agentic UI protocol dossiers and verdict matrix. |
| [plan/README.md](./plan/README.md) | Git-native backlog (`11` epics, `28` tasks) and Mermaid dependency DAG. |
| [brand/DESIGN.md](./brand/DESIGN.md) | Prangri visual design system, quantized palette rules, and iconography. |
| [brand/VOICE.md](./brand/VOICE.md) | Canonical verbal identity kit, locked taglines, phonetics, and copy caps. |
| [specs/README.md](./specs/README.md) | Normative `pn` toolkit specification index. |
| [adr/README.md](./adr/README.md) | Architecture Decision Records (`0001`–`0011`, `12` ADRs). |
| [AGENTS.md](./AGENTS.md) | Clean-room rules, license allowlist, naming, and ASD-STE100 standard. |
| [CONTRIBUTING.md](./CONTRIBUTING.md) | Worktree workflow, commit signing, hooks, and review rules. |
| [SECURITY.md](./SECURITY.md) | Vulnerability reporting process and security scope. |

---

## License and Author

Apache-2.0 License — Copyright 2026 Sarvex Jatasra (`sarvex.jatasra@gmail.com`). Zero CLA required. Permissive Cargo dependencies only ([LICENSE](./LICENSE)).

* **Community:** [CONDUCT.md](./CONDUCT.md) · [SUPPORT.md](./SUPPORT.md) · [GOVERNANCE.md](./GOVERNANCE.md) · [MAINTAINERS.md](./MAINTAINERS.md) · [CHANGELOG.md](./CHANGELOG.md).
* **Writing standard:** Version `0.0.1` · Active Scaffold · Simplified Technical English (`ASD-STE100 Issue 9`).
* **Sharbh Vyuha (four repositories):** [Sharbh](https://sharbh.dev/) (`sr`/`srx` ADE) · [Shulni](https://shulni.dev/) (`sn`/`.sn` language) · [Prangri](https://prangri.dev/) (`pn` GUI toolkit) · [Mandrh](https://mandrh.dev/) ([GitHub](https://github.com/Tantrh/mandrh), `mn` OS substrate, `ADR-0033`).
* **Presentation video, audio, and thesis deck (informational only):** Pre-revenue and pre-incorporation at `0.0.1`. Signed release [`pitch-v0.0.1-r5`](https://github.com/Tantrh/sharbh/releases/tag/pitch-v0.0.1-r5) (`SHA256SUMS` digest `a2999564e6a4`). Hosted solely on Sharbh to keep this repository standalone: [sharbh.dev/investors/#labs](https://sharbh.dev/investors/#labs).
