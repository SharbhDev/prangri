# Pure-Rust Automation and Packaging (`scripts/`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Active Canon
* **Standard:** ASD-STE100 Issue 9

Prangri runs all repository automation, documentation checks, gate checks, and static portal builds in pure Rust via `crates/pn-xtask` (`cargo xtask`). Shell and PowerShell scripts (`.sh`, `.bash`, `.ps1`) are forbidden under `scripts/` and `benches/`.

```mermaid
flowchart LR
    Src["Repository Sources and VERSION"] --> Xtask["crates/pn-xtask (cargo xtask)"]
    Xtask --> Checks["docs, plan, agents, gates, changelog checks"]
    Xtask --> Site["pn-site dual-target portal builds"]
    Src --> Rel["GitHub Release workflow (.github/workflows/release.yml)"]
    Rel --> Bins["srx-sbc, srx-gui, wave2 ABI headers"]
    Rel --> Sig["SHA256SUMS + SHA256SUMS.sig (.srx/allowed_signers)"]
```

## Policy Rules

* Do not commit `.sh`, `.bash`, or `.ps1` files inside `scripts/` or `benches/`.
* Keep `.githooks/*` as minimal POSIX trampolines that call `cargo xtask hook`.
* Verify release checksums with `ssh-keygen -Y verify -f .srx/allowed_signers -I sarvex@prangri -n file -s SHA256SUMS.sig < SHA256SUMS`.
* Use `crates/pn-xtask` (zero external dependencies) for all local and CI checks.

## Source File Size Policy

`cargo xtask lines check` warns about each new hand-written source file over 800 lines. The warning does not fail the check. A file with `@generated` in its first five lines is not hand-written.

* Split a new large file. Do not add it to the exemption list to silence a warning.
* `KNOWN_LARGE_FILES` in `crates/pn-xtask/src/lines.rs` is the exemption list.
* Mirrored and parity-gated files stay exempt. `cargo xtask flagship sync` in `sharbh` requires equal copies of `crates/pn-flagship/src/core/`.
* Files that sibling sites share stay exempt.
* SHA-256 locked `xtask` cores stay exempt.
* Split a mirrored or locked file only in all copies at the same time. Then remove its exemption.
* `.github/workflows/ci.yml` and `wave3/pn_core/src/fidelity.sn` stay exempt until a later split. That split changes CI jobs or generated C11.

## Planned Release Artifacts

| Artifact | Milestone | Purpose |
| :--- | :--- | :--- |
| `srx-sbc` binary | `v0.1.0` | SBC workload runner and budget model CLI. |
| `srx-gui` binary | `v0.1.0` | Unified 20-gate Prangri proof harness CLI. |
| `wave2/*/abi/*.h` and `wave3/*/abi/*.h` headers | `v0.1.0` | All 20 versioned handle-indexed flat-slab C11 ABI headers from `.srx/abi-golden.yaml`, installed flat under `include/prangri/`. |
| `SHA256SUMS` and `SHA256SUMS.sig` | `v0.1.0` | SHA-256 inventory and SSH signature verified against `.srx/allowed_signers`. |

## Version Bump Procedure

1. Run `cargo xtask version set <semver> --dry-run` and read the file list.
2. Run `cargo xtask version set <semver>` to write all version sites in one pass.
3. Run `cargo xtask version check`, `cargo xtask docs check`, and `cargo xtask abi check`.
4. Commit the result as one signed commit.

`version set` accepts `MAJOR.MINOR.PATCH` with an optional `-alpha.N`, `-beta.N`, or `-rc.N` suffix. It updates `VERSION`, every `Cargo.toml` package and path dependency version, local `pn-*` entries in every `Cargo.lock`, authored Markdown `Version:` headers, and `.srx` metadata keys.

## Rust Toolchain Bump Procedure

`rust-toolchain.toml` pins one exact Rust release. Every `dtolnay/rust-toolchain` step in `.github/workflows/` passes the same version in `with: toolchain:`.

1. Read the new stable version from `https://static.rust-lang.org/dist/channel-rust-stable.toml`.
2. Set `channel` in `rust-toolchain.toml` to that exact `MAJOR.MINOR.PATCH` version.
3. Set every `toolchain:` value for `dtolnay/rust-toolchain` steps to the same version. Keep `nightly` for Miri only.
4. Run `cargo xtask toolchain check`, `cargo fmt`, and the Clippy and test gates. Fix new lints in the same commit.
5. Commit the bump as one signed commit.

`cargo xtask toolchain check` fails when the pin is not exact, when a workflow step drifts, or when the pin is older than the workspace `rust-version`. Pre-commit runs this check.

## C11 Toolchain Pin Policy

Each `.srx/c11-toolchains.yaml` target carries `pin: "host-dev"` or a 64-hex `sha256` compiler digest. All targets use `pin: "host-dev"` now: CI uses the runner image compiler. `cargo xtask toolchain record` writes the actual `rustc`, `cargo`, and C11 compiler versions. CI logs this record, and `cargo xtask release dist` writes it into each bundle as `TOOLCHAIN.txt`. `cargo xtask release smoke` requires this file.
