# Normative Specification: Prangri SBC Core (`srx-sbc`)

* **Author:** Sarvex ☠ Jatasra (`sarvex.jatasra@gmail.com`)
* **Version:** `0.0.1`
* **Status:** Normative (Wave 0 Probe + Wave 2 Core)
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-21
* **Scope:** `probes/sbc`, `wave2/sbc`, and `SRX_ABI_VERSION = 1u`

This document defines the normative ABI, quantization, and swapchain contract for `srx-sbc` in **Prangri (`pn`)**.

## 1. Wave 0 Probe Contract (`probes/sbc`)

* `probes/sbc/main.c` MUST stay at or below `300` lines.
* `probes/sbc/main.c` compiles cleanly under `-std=c11 -pedantic-errors -Wall -Wextra -Werror -ffp-contract=off -DSRX_SBC_STANDALONE`.
* `probes/sbc/main.sn` passes `srx-sn fmt --check`, `srx-sn check`, and `srx-sn emit-c11`.

## 2. Wave 2 ModuleSeam ABI (`wave2/sbc/abi/sbc.h`)

* `SRX_ABI_VERSION` MUST equal `1u`.
* Generated `sbc.h` from `srx-sn emit-c11 wave2/sbc/sbc.sn` MUST match tracked `wave2/sbc/abi/sbc.h` byte-for-byte (`G16`).
* Struct sizes and field offsets are verified by C11 `_Static_assert`:

| Struct | Size | Key Fields |
| :--- | :--- | :--- |
| `srx_PlaneCaps_t` | `4 B` | `has_c8`, `has_gamma_lut` |
| `srx_SwapchainSpec_t` | `24 B` | `width`, `height`, `format`, `stride_bytes`, `buffer_bytes`, `double_buffer_bytes` |
| `srx_DirtyRowSpan_t` | `12 B` | `x0`, `x1`, `dirty` |
| `srx_DamageRect_t` | `16 B` | `x`, `y`, `width`, `height` |
| `srx_LayoutMetricsPod_t` | `8 B` | `breakpoint`, `min_touch_pt`, `left_rail_open`, `fold_breadcrumb` |
| `srx_SafetyBadgePod_t` | `8 B` | `risk_tier`, `bg_lut_idx`, `fg_lut_idx`, `border_lut_idx`, `sealed` |
| `srx_FrameSwapState_t` | `12 B` | `front_slot`, `slot0_busy`, `slot1_busy`, `frames_presented`, `busy_write_rejects` |

## 3. Swapchain and Quantization Rules (`G13`)

* `sn_sbc_blitter_within_1080p_cap` rejects dimensions above `1920 x 1080`.
* `sn_sbc_swap_can_write_slot` returns `0` when the target slot is busy or equals `front_slot`.
* `sn_sbc_swap_present` and `sn_sbc_swap_release` run `1,000` frames in `wave2/sbc/sbc_harness.c` with zero busy-slot mutations.
* `sn_sbc_pack_rgb565` uses hardware bit shifts (`r >> 3`, `g >> 2`, `b >> 3`).
* `sn_sbc_idle_timer_count` returns `0u` to enforce tickless dormant idle.

## 4. Retained Surface Renderer (`crates/pn-sbc`)

* `src/font.rs` supplies clean-room `8 x 16` monochrome bitmaps for `95` printable ASCII characters plus edge-connecting box-drawing glyphs (`MIT`).
* `src/grid.rs` (`DirtyGrid`) coalesces row spans via `sbc_coalesce_row_span` and tracks age-2 damage across ping-pong swapchain slots.
* `src/scene.rs` (`SbcScene`) composes the sealed `SafetyBadgePod` header bar and responsive panes (`Rail`, `Editor`, `Diff`, `Terminal`).
* Untouched panes never repaint during `500` consecutive keystroke cycles (`W2`).
* Busy or front swapchain rejections keep dirty-row state intact and fail closed.
* `src/theme.rs` builds `24` Trinity `C8` palettes (`slot 0 == bg_canvas`, sealed normal and `CVD` Safety Capsule banks) and audits all `48` states after `RGB565` quantization (`G13`, WCAG AA `>= 4.5:1`, HC AAA `>= 7.0:1`).
* `src/display.rs` defines `DisplaySurface`, `HeadlessDisplay`, `evaluate_g14_budget` (`<= 32 MiB` idle `VmRSS`, `<= 5.0%` stop-loss CPU, `0` idle timers, `0` busy-slot writes), and `run_sbc_workloads` (`W1`–`W4`, `1,000` frames).
* `src/input.rs` enforces the `64 KiB` input cap, rejects bracketed-paste escapes and control injection fail-closed, decodes ANSI key streams, and provides `FocusRing` with strong-connectivity proofs across breakpoints.
* `src/seam.rs` implements the `SbcHost` `StranglerSeam` host (`SbcViewModel`, `SbcIntent`, `0 Hz` tickless idle when synchronized), binary `P6` PPM export, and deterministic 64-bit FNV-1a frame digests.
* `src/bin/srx-sbc.rs` provides the zero-dependency `srx-sbc` CLI (`audit-themes`, `workloads`, `g14-check`, and `render-ppm`).
* `crates/pn-ffi --features sbc-kms` owns Linux KMS/DRM scanout. `srx-sbc-kms` presents the `srx-sbc` scene at the active connector mode.
* `src/config.rs` parses the on-device kiosk file fail-closed: `theme`, `cvd`, `resolution`, and `format`, at most `4096` bytes.
* `pn_ffi::sbc_kiosk` runs the KMS loop for a safe `KioskScreen` application. `examples/sbc-kiosk/` is the template.
* With `format = auto`, a failed `C8` setup gets one more attempt in `RGB565`.

## 5. Verification

* Compile `sbc.c` and `wave2/sbc/sbc_harness.c` with `-std=c11 -pedantic-errors -Wall -Wextra -Werror -ffp-contract=off -fsanitize=undefined`.
* Run the resulting binary and confirm exit code `0`.
* Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, and `cargo test --release --workspace` for `crates/pn-sbc`.

## Cross-References

* [Prangri Design](../design/sbc.md)
* [ADR-0002](../adr/0002-sbc-architecture.md)
* [Tantrh/shulni Compiler Spec](https://github.com/Tantrh/shulni/blob/main/specs/sn.md)
