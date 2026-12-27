**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Added

* Add `crates/pn-widgets/src/controls/` (`TextField`, `TextFieldValidation`, `ActionItem`, `ActionList`, `ActionListOrientation`, `ButtonBar`) and `crates/pn-widgets/src/composites/split_tab_strip.rs` (`TabItem`, `SplitTabLayout`, `SplitTabStrip`).
* Add `controls.text_field`, `controls.action_list`, `controls.button_bar`, and `composites.split_tab_strip` (`milestone: "M2"`) to `WIDGET_CATALOG`.
* Add `crates/pn-widgets/tests/core_controls_suite.rs` covering generic validation, IME preedit underlines, disabled skipping, `MobileTablet` collapse, and single-frame `glyph_buf` composition.
* Add `IME_GRID_CSS_COLS`, `IME_GRID_CSS_ROWS`, `STATIC_ARIA_MIRROR_CSS`, and `validate_no_inline_style_attr` in `pn-web::security`.
* Add `MAX_ARIA_PATCH_OPS`, `aria_role_attr` (`17` roles), `ime_grid_class`, `AriaShadowNode`, `AriaShadowPatch`, `WebDomBridge::{sync_aria_mirror, announce_redaction, mirror_nodes, mirror_focus_id, mirror_safety_inert, render_aria_mirror_html}` in `pn-web::dom`.
* Add `MAX_CANVAS_GLYPH_BUF_BYTES`, `Canvas2dBackend::set_glyph_buffer`, and `Canvas2dBackend::glyph_text` in `pn-web::canvas2d`.
* Add `crates/pn-shell/src/web_host.rs` (`WebShellSession`, `WebShellFrame`) binding M2 widgets to `WebSurfaceHost`.

### Changed

* Route non-glyph ops in `WebSurfaceHost::submit_display_list` to `Canvas2dBackend` per frame without latching `WebRenderBackend::Canvas2dFallback`.
* Reuse `pn_core::is_unsafe_ui_char` and `pn_core::scrub_k_inv_12` inside `pn-web::dom`.
* Gate `pn-shell` native-only modules (`gates`, `ref_catalog`, `replay`, `snapshot`) and `srx-gui` behind `default = ["native"]`, adding `web-host = []` for `wasm32-unknown-unknown`.
* Mark `t-pn09-m2-core-controls` done.
