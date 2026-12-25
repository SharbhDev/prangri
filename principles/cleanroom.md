# P-01: Clean-Room Apache-2.0 and Permissive Dependency Boundary

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9
* **Precedence:** Rank 1 — Hard Boundary
* **Scope:** `Apache-2.0` core, closed SPDX allowlist, zero embedded commercial fees, and zero copyleft links.
* **References:** [Principles Index](./README.md) | [Slint Dossier](../dossiers/slint/README.md) | [Qt/QML Dossier](../dossiers/qt-qml/README.md) | [Sharbh P-01](https://github.com/SharbhDev/sharbh/blob/main/principles/cleanroom.md)

## 1. Normative Rule

All first-party Prangri code ships under the `Apache-2.0` license (`LICENSE`). Runtime workspace crates link strictly zero external crates where pure Rust suffices, and only closed-allowlist permissive dependencies otherwise.

* **Allowed SPDX licenses:** `MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Unlicense`, `CC0-1.0`, `Apache-2.0 WITH LLVM-exception`.
* **Forbidden licenses:** `GPL`, `AGPL`, `LGPL`, `MPL-2.0`, `EPL`, `BSD-4-Clause`, `OFL-1.1` bundled fonts, `BSL-1.1`, `FSL`, `SUL-1.0`, and mandatory embedded commercial fees.
* **Clean-room rule:** Study public specifications, protocols, and observable behavior. Never copy source code, shaders, fonts, or templates from incompatible toolkits.

## 2. Mechanism and Crate Bindings

* **Owned crates (`>= 2`):** All ten runtime crates (`pn-core`, `pn-diff`, `pn-layout`, `pn-platform`, `pn-render`, `pn-sbc`, `pn-seam`, `pn-shell`, `pn-web`, `pn-widgets`) carry zero external dependencies.
* **Site generator boundary:** Excluded `crates/pn-site` uses exactly two permissive crates (`pulldown-cmark` and `flate2` with `rust_backend`).
* **Font hygiene:** Use native OS font stacks and Prangri's clean-room `8x16` monochrome font ROM (`pn-sbc/src/font.rs`). Bundle zero `OFL-1.1` font binaries.

## 3. Enforcement Gates

| Gate | Status | Check |
| :--- | :--- | :--- |
| Workspace SPDX and ban check | Live | `cargo deny check` via `.github/workflows/ci.yml` |
| Site generator SPDX check | Live | `cargo deny --manifest-path crates/pn-site/Cargo.toml check --config deny.toml` |
| Zero `.js`/`.mjs`/`.wasm` in site repo | Live | `pn-site check --repo .` |

## 4. Refused Anti-Patterns

* Requiring commercial royalties for embedded SBC or MCU deployments (the `Slint` embedded trap).
* Linking `WebKitGTK` (`LGPL`), `GTK4` (`LGPL`), `Stylo` (`MPL-2.0`), or `cbindgen` (`MPL-2.0`).
* Copying `Qt` (`LGPL`/`GPL`) widgets or bundling `OFL-1.1` fonts inside crate assets.

## 5. Trade-Offs and Conflict Precedence

* **Accepted cost:** Implementing clean-room minimal font bitmaps, flat TOML parsing, and SVG helpers takes more initial code than pulling heavy crates.
* **Conflict precedence:** Under `M-01`, `P-01` holds Rank 1 and overrides `P-06`–`P-10`.

## 6. Cross-References

* [AGENTS.md](../AGENTS.md) · [ADR-0001](../adr/0001-toolkit.md) · [ADR-0005](../adr/0005-namespace-and-governance.md)

## 7. Evidence and Limits

| Role | Citation | Tier | Key Finding or Limit |
| :--- | :--- | :--- | :--- |
| Supporting | [Zed `gpui`](https://github.com/zed-industries/zed) | `T5` | Permissive `Apache-2.0` Rust UI confirms hybrid GPU viability without copyleft. |
| Limit | [Dossiers Index](../dossiers/README.md) | `T5` | Zero-dep clean-room crates need extra first-party font and TOML code; no turnkey widgets exist. |
