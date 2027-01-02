# ADR-0020: Clean-Room shadcn Catalog Parity Across Six Surfaces

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2027-01-01
* **Scope:** `crates/pn-widgets` kit catalog, `pn-kit` internal exports, `pn-web` zero-JS kit HTML, `VER-SURF-68` showcase coverage, and six `SurfaceProfile` hosts.
* **References:** [ADR-0010](./0010-component-architecture.md) | [ADR-0016](./0016-desktop-preview.md) | [Component Architecture](../design/component-architecture.md) | [shadcn Map](../design/shadcn.md)

## Context

`WIDGET_CATALOG` holds `78` retained widgets. Public shadcn/ui lists `66` components plus `Form` and `Sonner`. Many names already map to existing Prangri widgets. Gaps remain for Badge, Card, Spinner, Sidebar, Carousel, chat parts, and related controls.

shadcn/ui ships React and Tailwind source under MIT. Prangri keeps a clean-room `Apache-2.0` boundary. Authors study public names and observable jobs. They do not copy React, Radix, or Tailwind source.

## Decision

1. **Map every public shadcn component to one Prangri catalog ID.**
   * Reuse an existing widget when the job already exists.
   * Add a dedicated retained widget when the job is missing.
   * Record the map in `SHADCN_PARITY_MAP` and [design/shadcn.md](../design/shadcn.md).

2. **Implement missing widgets as first-party `pn-widgets` types.**
   * Keep zero third-party runtime dependencies and `#![forbid(unsafe_code)]`.
   * Sanitize text with `sanitize_bounded_ui_text`.
   * Paint through `PaintContext` and the closed display list.
   * Keep `0 Hz` idle. Spinners and carousels stay host-driven.

3. **Cover all six surfaces for each kit widget.**
   * Desktop and Web canvas use `Full` paint.
   * Web ARIA uses the pull-only mirror (`DEG-WEB-ARIA`).
   * Mobile and tablet use `DEG-MOB-SHEET` and `44 pt` targets.
   * TV uses `DEG-TV-DPAD` or `ReadOnly`.
   * SBC uses `DEG-SBC-QUANT`.
   * `pn-web` emits zero-JS HTML for the website surface.

4. **Keep the closed `0.x` `pn-kit` allowlist unchanged.**
   * New widgets stay on `pn_kit::internal` through the existing `pn_widgets` glob.
   * Public hello-world exports stay `ButtonBar` and `TextField`.

## Rejected Options

* **Copy shadcn React source.** This breaks the clean-room boundary.
* **Wrap a browser or Node kit.** Prangri has no JS runtime on primary surfaces.
* **Alias missing jobs onto unrelated widgets.** A Card is not a KPI card. A Sidebar is not a drawer.

## Consequences

* **Positive:** Authors get a named control for each public shadcn job on every surface.
* **Positive:** `VER-SURF-68` still requires `100%` catalog coverage.
* **Trade-off:** Catalog size grows past `78`. Showcase scenes add kit batches.
* **Trade-off:** Wave 3 `.sn` parity for kit widgets stays `Host` until a later migration.

## Cross-References

* [ADR Index](./README.md)
* [Six-Surface Matrix](../features/matrix.md)
* [Cookbook: pn-kit](../learn/cookbook-pn-kit.md)
