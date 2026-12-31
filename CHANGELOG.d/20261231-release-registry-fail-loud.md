# Release Registry Credentials Fail Closed

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Changed

* A real release tag now fails before the GitHub Release when a Homebrew tap or Scoop bucket secret is missing.
* The release notes now state when the Homebrew tap and Scoop bucket update does not complete.
* `cargo xtask gates check` now rejects a `release.yml` that can skip these updates silently.
