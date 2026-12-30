# ADR-0006: OS Leaf CJK IME, 1x-DPI Hinting, and AccessKit Contract

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-23
* **Scope:** OS leaf input method composition, `1x`-DPI rasterization, editable `AccessKit` throttling, and `t-pn04-ime-dpi-spike`

## Context

Prangri requires native CJK input method composition, crisp `1x`-DPI text legibility, and responsive editable accessibility before replacing `gpui 0.3.x` on desktop (`VER-SURF-36`, `t-pn04-ime-dpi-spike`).

Two constraints shape the OS leaf boundary:

1. Core Prangri logic crates remain zero-dependency under `#![forbid(unsafe_code)]` ([ADR-0004](./0004-shulni-evolution.md)).
2. Platform input protocols (`zwp_text_input_v3`, `NSTextInputClient`, and Windows `IMM`/`TSF`) carry OS-specific UTF-16, serial, and commit semantics.

## Decision

1. **Thin OS leaf inside `pn-ffi`:** Confine OS windowing, IME, CoreText/DirectWrite/Fontconfig rasterization, and `AccessKit` adapters to the isolated `#![deny(unsafe_code)]` `pn-ffi` leaf crate.
2. **Preedit and Vim Normal mode invariant:** Buffer active CJK `preedit` text separately from document state. Never increment `BufferRev` during `preedit`. Reject `preedit` immediately when IME is disabled (Vim Normal mode).
3. **Wayland double-buffered commit:** Apply pending `zwp_text_input_v3` `preedit_string` and `commit_string` state only on `done(serial)`. Reject stale serial values below `active_serial`.
4. **Fail-closed UTF-16 surrogate guard:** Validate all `IMM`/`TSF` and `NSTextInputClient` character ranges against UTF-16 surrogate pairs. Return zero geometry (`NSZeroRect`) and reject mid-surrogate offsets.
5. **`1x`-DPI integer grid-fitting:** Disable subpixel font smoothing at `1x` scale (`CGContextSetShouldSmoothFonts(ctx, false)`). Snap baselines and advances to integer pixels and require vertical stem peak intensity `>= 200/255`.
6. **Editable `AccessKit` throttle:** Require non-zero node IDs and non-empty labels on `TextInput` roles. Flush direct user input at `0 ms` and coalesce stream updates to `>= 67 ms` (`<= 15 Hz`).

## Measured Spike Evidence

Both standalone spikes stay strictly under the `200 LOC` ceiling. `.github/workflows/ci-macos.yml` runs both. `.github/workflows/ci.yml` also runs `protocol_spike.c`.

* **`probes/os-leaf/protocol_spike.c` (`197` LOC, ISO C11 + UBSan):** Measured on Apple Silicon macOS with `cc -std=c11 -pedantic-errors -Wall -Wextra -Werror -ffp-contract=off -fsanitize=undefined`. Output: `PASS: probes/os-leaf/protocol_spike.c (wayland=ok tsf=ok nstext=ok 1x_peak=240 a11y=3)`.
* **`probes/os-leaf/macos_spike.m` (`181` LOC, headless AppKit + CoreText + CoreGraphics):** Measured on Apple Silicon macOS with `clang -Wall -Wextra -Werror -fobjc-arc -framework AppKit -framework CoreText -framework CoreGraphics`. Verified `NSTextInputClient` preedit (`BufferRev=0`), Vim Normal mode rejection, commit (`日本語`, `9` UTF-8 bytes), emoji split-surrogate rejection (`utf16=5`), `1x`-DPI rasterization (`M`, `g`, `_`, `日`, `min_peak_1x=211`), and `NSAccessibility` throttling (`a11y=3`).

## Consequences

* Gate `OS-IME-DPI-SPIKE` and task `t-pn04-ime-dpi-spike` close with reproducible CI verification.
* Core crates keep `#![forbid(unsafe_code)]` while future live OS calls wire strictly into `pn-ffi`.
* `PN-DEF-004` narrows to live Linux Wayland compositor and Windows `TSF` runtime leaf bindings.

## Cross-References

* [ADR Index](./README.md)
* [ADR-0004](./0004-shulni-evolution.md)
* [Deferred Register](../DEFERRED.md)
* [Gates Ledger](../.srx/gates.yaml)
* [Task t-pn04-ime-dpi-spike](../plan/tasks/t-pn04-ime-dpi-spike.md)
* [Task t-pn04-pn-ffi-leaf](../plan/tasks/t-pn04-pn-ffi-leaf.md)
