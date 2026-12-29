# M3 Zero-JS Tier-1 and Strict CSP for `pn-site`

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Changed

- Remove `assets/prefs.js` emission and script tags from Tier-1 `pn-site` output (`tier1_js_bytes: 0`).
- Switch `/*` `_headers` and GitHub Pages meta CSP from `script-src 'self'` to `script-src 'none'`.
- Require `Cache-Control: no-cache, must-revalidate` on `/*` and reject `assets/prefs.js` in verification.
- Label pure-CSS `:has()` appearance and showcase controls `This page only.`
