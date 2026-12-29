# Changelog

All notable changes to Prangri are documented in this file. This project follows SemVer.

## [Unreleased]

### Added

* Record the 28 Dec 2026 industry critique in `CRITIQUE.md`.

### Changed

* Record the live suite as `23` gates in `README.md`, `learn/`, and `.srx/gates.yaml`.
* Record the live `G13` audit as `48` quantized theme and `CVD` states (`24` themes by `2` modes).
* Keep gate ID `G13-theme-44-state` as the stable ledger key.

## [0.0.1] - 2026-12-23

### Added

* Initialized repository scaffold for Prangri (`pn`), the Shulni-evolving GUI toolkit of the Sharbh Trinity.
* Added ten zero-dependency pure-Rust runtime oracle crates (`#![forbid(unsafe_code)]`): `pn-core`, `pn-diff`, `pn-layout`, `pn-platform`, `pn-render`, `pn-sbc`, `pn-seam`, `pn-shell`, `pn-web`, and `pn-widgets`.
* Added unified 20-gate verification suite (`srx-gui gates --json`) and SBC workload runner (`srx-sbc workloads --json`).
* Added standalone `crates/pn-site` static generator (`prangri.sharbh.dev` + `gh-pages` mirror) with build-time PNG proof renders, `G13` palette audit, Mermaid inline SVG compiler, and strict `0 B JS` / `0 B WASM` core guarantees.
* Added standalone procedural WebGL2 arcade crates (`crates/pn-arcade`, `crates/pn-arcade-sys`) behind the scoped `/play/capsule/` airlock.
* Added Wave 0 probe (`probes/sbc/`), all ten Wave 2 Shulni C11 ABI modules (`wave2/{sbc,runtime,layout,seam,render,web,platform,widgets,text,slab}/`) with byte-exact header diffs and UBSan harnesses, isolated `#![deny(unsafe_code)]` `crates/pn-ffi` ABI mirror with `catch_unwind` trampoline, and `120 Hz` `pn-ffi-bench` (`SN-PREREQ-2`, `p99=792 ns < 8,333 us`).
* Added `< 200 LOC` OS leaf spikes (`probes/os-leaf/protocol_spike.c`, `probes/os-leaf/macos_spike.m`) and `ADR-0006` covering CJK IME preedit, UTF-16 surrogate guards, `1x`-DPI hinting, and editable `AccessKit` throttling.
* Added multi-module Wave 3 Shulni packages (`wave3/pn_seam`, `wave3/pn_core`) and opt-in `pn-ffi --features link-wave3` C11 linkage with live dual-run parity tests (`G11`, `G12`, `INV-GUI-08`, `VER-SURF-50`, `W4`).
* Added `ADR-0001` through `ADR-0007`, ten normative principles (`principles/P-01`..`P-10`) with verified literature citations, `brand/{tokens.toml,DESIGN.md,ICONOGRAPHY.md}`, and `features/{matrix,defaults,freeze}.md` + `features/ledger.yaml`.
* Added `design/` canon (`prangri`, `architecture`, `roadmap`, `gtm`, `workflows`, `journeys`, `landscape`) and normative specs (`renderer`, `sbc`, `abi`, `seam`, `web`).
* Added 16 contemporary GUI toolkit dossiers under `dossiers/` with 6-framework GTM parity, verified literature corpus under `research/` (`20` `T1`–`T5` records, `references.bib`, `receipts.jsonl`, and 5 domain briefs), 4 role-based `learn/` guides, shrink-only `DEFERRED.md` register, and `.srx/gates.yaml`.
* Added Git-native backlog under `plan/` (`8` epics, `18` acyclic tasks) with automated sync and cycle detection.
* Added zero-dependency `crates/pn-xtask` (`docs check`, `plan sync/check`, `agents render/check`, `gates check`, `changelog check`, `site check`, `hook`), `.cargo/config.toml` alias, `.agents/doors/` (`13` doors) and `3` hand-authored skills projected across Core 6 runtimes (`73` files), `GEMINI.md`, and `.github/` governance templates.
* Added root tooling configs (`rust-toolchain.toml`, `rustfmt.toml`, `about.toml`), `CHANGELOG.d/`, out-of-workspace `fuzz/` (`5` targets), `scripts/README.md`, `.srx/{allowed_signers,c11-toolchains.yaml}`, pure-Rust Cloudflare Pages deployer, and `.github/workflows/{docs,miri,soak,release}.yml`.

### Changed

* Switched core license to `Apache-2.0` with `DCO`, `TRADEMARKS.md`, `REUSE.toml`, and aligned `.agents/rules/prangri.md` projections.
* Reconciled `SbcThemeId::PrangriDark` and `PrangriLight` in `crates/pn-sbc/src/theme.rs` with `brand/themes/prangri.toml`.
* Switched `.githooks/pre-commit` to a minimal POSIX trampoline invoking `cargo xtask hook pre-commit`.
