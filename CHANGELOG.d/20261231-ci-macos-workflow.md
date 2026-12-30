# Separate macOS CI Workflow

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Changed

* Moved the macOS CI jobs to `.github/workflows/ci-macos.yml`, so they do not block Linux and Windows results.
* A test now requires each macOS job to have the same steps as its `ci.yml` job.
