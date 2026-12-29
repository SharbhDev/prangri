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
