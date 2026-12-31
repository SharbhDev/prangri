# Unify `pn-xtask` Reparse Guards and Harden CLI Scrubbing

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Centralize canonical `O_NOFOLLOW`, `O_NONBLOCK`, and Windows reparse-point checks across `crates/pn-xtask/src/`.
* Bound `pn-xtask` CLI arguments with `env::args_os`, strip ANSI escapes without swallowing payloads, and scrub `K-INV-12` secrets from stderr.
* Gate Unix-only test imports in `crates/pn-xtask/src/consumer.rs` for clean Windows `clippy` builds.
