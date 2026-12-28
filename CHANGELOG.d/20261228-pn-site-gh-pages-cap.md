**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Raise `SITE_TOTAL_HARD_CAP` in `crates/pn-site/src/core/verify.rs` from `12 MiB` to `16 MiB` so `gh-pages` builds with webfonts succeed.
* Update `design/portal.md` byte budgets to list `16 MiB` for `gh-pages` and `32 MiB` for `prangri.dev`.
