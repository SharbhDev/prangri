# Prangri Fuzzing Harnesses

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Canon
* **Standard:** ASD-STE100 Issue 9

This out-of-workspace crate hosts ten `cargo-fuzz` (`libfuzzer-sys`) targets for hostile-input parsers and policy checks. It adds zero dependencies to the core workspace.

## Targets

| Target | Entry Point | Boundary Exercised |
| :--- | :--- | :--- |
| `clipboard_quarantine` | `fuzz_targets/clipboard_quarantine.rs` | `pn_platform::quarantine_clipboard` (`INV-GUI-02`) |
| `ppm_decode` | `fuzz_targets/ppm_decode.rs` | `pn_diff::decode_ppm` (`P6` PPM parser) |
| `ui_state_json` | `fuzz_targets/ui_state_json.rs` | `pn_platform::decode_ui_state_json` (`VER-SURF-29`) |
| `text_offsets` | `fuzz_targets/text_offsets.rs` | `pn_layout` UTF-8/UTF-16 offsets and line classifier (`VER-SURF-36`) |
| `web_policy` | `fuzz_targets/web_policy.rs` | `pn_web` pairing, relay dial, Worker CSP, optical QR, and DTN HUD (`VER-SURF-67`) |
| `wayland_ti3_wire` | `fuzz_targets/wayland_ti3_wire.rs` | `pn_ffi::os_leaf` Wayland `zwp_text_input_v3` decoder and Windows TSF bridge (`ADR-0006`) |
| `ansi_input` | `fuzz_targets/ansi_input.rs` | `pn_sbc::{decode_ansi_keys, sanitize_paste_bytes}` hostile byte streams |
| `lane_b_posture` | `fuzz_targets/lane_b_posture.rs` | `pn_seam` Lane B sanitizer, DTN HUD, receipt, and pairing validators (`ADR-0007`) |
| `replay_snapshot_json` | `fuzz_targets/replay_snapshot_json.rs` | `pn_shell` offline replay JSON parser and `K-INV-12` snapshot dumper (`ADR-0008`) |
| `display_list_compositor` | `fuzz_targets/display_list_compositor.rs` | `pn_core` overlays, `pn_render` compositor, `pn_web::Canvas2dBackend`, and `pn_layout` tree |

## Usage

```sh
cargo +nightly fuzz run --fuzz-dir fuzz clipboard_quarantine -- -max_total_time=60
```

Stable Rust CI also runs the deterministic adversarial smoke suite in `crates/pn-ffi/tests/hostile_input_fuzz_smoke.rs`.
