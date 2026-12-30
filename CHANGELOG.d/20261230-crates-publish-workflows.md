# Crate Publish Dry Run and Alpha Publish Job

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Added the `crates-publish-dry-run` job to `.github/workflows/ci.yml`. The job bumps a temporary checkout to `0.1.0-alpha.1` with `cargo xtask version set`. Then it joins `pn-desktop` and `pn-kit` to the root workspace and runs `cargo publish --workspace --dry-run` for the ten publish-order crates.
* Added the `publish-crates` job to `.github/workflows/release.yml`. The job publishes the crates in the `design/usability.md` order after the signed GitHub Release. It runs only on a `v0.1.0-alpha.N` tag that matches `VERSION`. It skips when `CARGO_REGISTRY_TOKEN` is empty.
* Added the `cargo xtask gates check` rule `check_crate_publish_workflows`. The rule requires both jobs, the alpha tag pattern, and the token guard. It also requires the exact `release::PUBLISH_ORDER` and no real `cargo publish` in `ci.yml`.

### Changed

* Kept `publish = false` on the publish-order crates while `VERSION` is `0.0.1` (`ADR-0016`). The release bump removes it.
