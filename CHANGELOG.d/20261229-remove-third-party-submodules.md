# Remove Unused third_party Reference Submodules

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Removed

- Remove `.gitmodules` and the 12 unused `third_party/*` reference submodules (`gpui`, `rune`, `xilem`, `iced`, `floem`, `makepad`, `vizia`, `ribir`, `freya`, `dioxus`, `blitz`, `waterui`).
- Remove the matching `third_party/*` annotations from `REUSE.toml`.
- Update Section 5 of `design/architecture.md` so Cargo `git` consumers of `pn-web` and `pn-kit` fetch cleanly without submodule errors.
