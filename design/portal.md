# Prangri Dedicated Static Website (`pn-site`)

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Approved
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-21
* **Scope:** `crates/pn-site`, Cloudflare Pages (`prangri-web`), and `https://prangri.dev`

## Overview

**Prangri (`pn`)** operates a dedicated static website at `https://prangri.dev`. All site generator code, stylesheets, tests, and deployment workflows stay inside `Tantrh/prangri`.

The site serves engineers who evaluate Prangri across all six screens (`512 MiB` SBCs, mobile, tablet, `120 Hz` desktops, thin Web `<= 2.0 MiB` gzip, and `10-foot` TV). Per [ADR-0003](../adr/0003-shulni-exclusive.md) and [ADR-0004](../adr/0004-shulni-evolution.md), pure Prangri UI logic compiles from Shulni (`.sn`) under `Apache-2.0` behind flat-slab C11 ABI seams (`pn-ffi`), while thin OS, GPU, IME, and ARIA leaves stay native. On each build, `crates/pn-site` runs the pure-CPU differential oracle crates (`pn-sbc`, `pn-diff`, `pn-render`, and `pn-shell`). It emits deterministic PNG framebuffer proofs, quantized palette audits (`RGB565` and indexed `C8`), color-vision deficiency (`CVD`) checks, pixeldiff heatmaps, and live 22-gate verdicts. Documentation and proof pages enforce `0 B JS`, `0 B WASM`, and `script-src 'none'`; only the six `/play/<game>/` routes receive scoped WebGL2 WASM CSP headers when `--arcade-dir` is enabled.

Cloudflare Pages (`prangri-web`) hosts the site via the zero-Node pure-Rust `pn-site deploy` command (`crates/pn-site/src/core/pages_deploy.rs`). Every canonical URL, sitemap entry, Open Graph tag, and `llms.txt` link reads from the `--origin` CLI flag. Dedicated `0 B JS`, `0 B WASM`, `connect-src 'none'` Cloudflare Pages origins `https://hub.prangri.dev/` (`prangri-hub`) and `https://market.prangri.dev/` (`prangri-market`) are built and deployed from `Tantrh/hub`. A future move to an independent apex domain requires only DNS cutover and a Cloudflare Redirect Rule.

## Architecture Decisions

1. **Workspace isolation:** `Cargo.toml` sets `exclude = ["crates/pn-site"]`. The ten bootstrap Rust oracle crates keep zero external dependencies and a separate `Cargo.lock`. Build tooling (`pn-site`) stays in Rust until Shulni host tooling supports static site builds.
2. **Permissive dependency floor:** `crates/pn-site` uses strictly two external crates:
   * `pulldown-cmark` (`default-features = false`) for Markdown parsing.
   * `flate2` (`default-features = false`, `features = ["rust_backend"]`) for gzip size budgets, PNG `IDAT` compression, and CRC-32 checksums.
3. **Zero-dependency helpers:** A flat TOML parser reads `brand/themes/prangri.toml`. A pure-Rust PNG encoder emits indexed `C8` (`PLTE` color type 3), `RGB8`, and `RGBA8` images with no `tIME` metadata.
4. **Cross-OS determinism:** A constant 256-entry sRGB lookup table replaces `f64::powf` in WCAG contrast math. All maps use `BTreeMap`. A test builds the site twice with a fixed `PN_GIT_SHA` and checks byte equality.
5. **Two-layer module boundary:**
   * `src/core/` holds domain-agnostic code: Markdown, Mermaid flowchart SVG compilation, syntax highlighting, PNG encoding, image header probing, TOML theme parsing, URL resolution, edge headers, and fail-closed verification.
   * `src/prangri/` holds Prangri ingestion, live proof emission, architecture SVG diagrams, route templates, and CLI commands.
6. **Palette single source of truth:** `SbcThemeId::PrangriDark` and `PrangriLight` in `crates/pn-sbc/src/theme.rs` match `brand/themes/prangri.toml` exactly.
7. **Zero-JS interactivity:** Discrete witness states (dark, light, `CVD`, `RGB565`, `C8`, and `INV-GUI-08` modal overlay) switch through native HTML radio inputs and CSS `:checked` rules. The global header `FX` popover Morph Slider (`popover="auto"`, `name="srx-morph"`) selects `F0` through `F4` CSS `:has()` tiers with `0 B` JS and `0 B` WASM.
8. **Shared Trinity `nx` component kit:** `crates/pn-site/assets/nx.css` and `crates/pn-site/src/core/nx.rs` stay byte-identical with `sharbh` and `shulni`. The kit provides `nx-flow` inline SVG pipelines, `.nx-studio-banner`, `.nx-studio-actions`, cross-document `@view-transition`, and `:target` deep-link flash under `prefers-reduced-motion: no-preference`. Legacy non-F4 CSS animations use finite iterations for true `0 Hz` idle rest.

## Routes and Artifacts

| Route | Purpose |
| :--- | :--- |
| `/` | Overview, live verification stage, ships-today matrix, Trinity strip, and featured proof. |
| `/showcase/` | Zero-JS adaptive fidelity playground for `F0`–`F4` visual morph tiers, glass telemetry, and color proofs under `script-src 'none'`. |
| `/proofs/` | Eleven build-time PNG proof specimens, live 22-gate table, and `G13` 48-state theme audit. |
| `/crates/` | Ten Wave 2 `.sn` modules, three Wave 3 `.sn` packages, `pn-ffi` leaf, ten Rust differential oracle crates, and `sbc.h` ABI layout. |
| `/play/` | Zero-JS Prangri Arcade hub linking six dedicated `/play/<game>/` routes with scoped WebGL2 WASM and pure-HTML/CSS fallback drills. |
| `/play/studio/` | Airlocked `pn-island` Rust-WASM SBC studio (`0 Hz` idle, `worker-src 'none'`, SHA-256 SRI, live `nx-flow` SVG, hash permalinks with Copy/Reset buttons, zero `<noscript>`). |
| `/docs/` | Filterable documentation hub with rendered `principles/`, `design/`, `specs/`, `adr/`, `features/`, `brand/`, `dossiers/`, `plan/`, and guides. |
| `/brand/` | Live `prangri.toml` swatch studio, contrast proofs, vector marks, and origin story. |
| `/glossary/` | Plain-English index for gates, invariants, tracks, and Trinity prefixes. |
| `/404.html` | Fallback page with navigation links. |

Edge and machine outputs include `_headers`, `_redirects`, `sitemap.xml`, `robots.txt`, `llms.txt`, `llms-full.txt`, `rss.xml`, and `build-manifest.json`.

## Security and Verification Gates

* **Zero client code on docs/proofs:** Fail if any unexpected `.js`, `.mjs`, or `.wasm` file exists outside `/play/studio/` (`assets/islands/<sha12>-pn_island.{js,wasm}`) and the six scoped `/play/<game>/` arcade routes (`boot.js` and `pn_arcade.wasm` with SRI hashes).
* **Route OG card gate:** Emit deterministic pure-Rust `1200x630` PNG cards under `assets/og/` (`studio.png`, `proofs.png`). Verify valid PNG signatures and `<= 64 KiB` size on every build.
* **Strict CSP headers:** Emit `default-src 'none'; script-src 'none'; style-src 'self'; img-src 'self'; font-src 'self'; connect-src 'none'; frame-ancestors 'none'; form-action 'none'; base-uri 'none'; object-src 'none'` and `X-Frame-Options: DENY`.
* **Banned HTML checks:** Reject `<script`, `javascript:`, `<iframe`, `<object`, `<embed`, `<applet`, `style="`, and any `on[a-z]+=` attribute.
* **Email protection:** Wrap every `@` in `<!--email_off-->...<!--/email_off-->` across text, inline code, fenced code blocks, and metadata.
* **Governance checks:** Enforce acyclic `plan/` task DAGs, required ASD-STE100 headers in canon directories, and hex anchor parity between `brand/tokens.toml` and `brand/themes/prangri.toml`.
* **Intrinsic image checks:** Read real PNG `IHDR`, JPEG `SOF`, and SVG `viewBox` dimensions. Fail on missing or mismatched `width` and `height` attributes, invalid PNG headers, or single-color blank frames.
* **Asset hygiene:** Copy only `brand/assets/` files. Reject any `brand/drafts/` or `brand/social/` path in the output.
* **Superseded doc policy:** Render `design/gui.md` with a top-of-page banner linking to `/docs/design/renderer/` and `<meta name="robots" content="noindex, follow">`.
* **Byte budgets:** Limit each HTML page to `153,600 B` gzipped, each proof PNG to `100 KiB`, `gh-pages` output to `16 MiB`, and `prangri.dev` output to `32 MiB`.

## Non-Goals

* No client JavaScript, `wasm32` bundles, or external fonts outside the opt-in `/play/studio/` island and six `/play/<game>/` WebGL2 arcade routes on `prangri.dev`.
* No live GPU initialization or hardware timing runs during CI site builds.
* No cross-repo `../../` Cargo dependencies or clones of `Tantrh/sharbh`.
* No checked-in generated proof PNGs in Git.
* No GitHub Pages mirror in version `0.0.1`.

## Domain Migration Plan

Prangri migrated from `prangri.sharbh.dev` to its independent apex domain `https://prangri.dev`:

1. Both `prangri.dev` and `www.prangri.dev` resolve through Cloudflare Pages (`prangri-web`).
2. Cloudflare Dynamic Redirect Rules send permanent `301` redirects (path and query preserved) from `www.prangri.dev`, `prangri.com`, `www.prangri.com`, and `prangri.sharbh.dev` to `https://prangri.dev`.
3. `Strict-Transport-Security` omits `includeSubDomains` and `preload` during transition.
