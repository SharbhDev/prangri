# Migrate `@no_trap` Integer Arithmetic to `SN-SEM-01`

**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Replace unproven `+`, `-`, `*`, and unary `-` operations inside `@no_trap` functions with `wrap_add`, `wrap_sub`, and `wrap_mul` across `examples/shulni/`, `wave2/`, and `wave3/`.
* Replace the implicit `U32` to `I32` narrowing in `wave2/runtime/runtime.sn` with `as_i32_wrap`, widen `sbc_pack_rgb565` intermediates to `U16` in `wave2/sbc/sbc.sn`, and type the `I32` minimum expression in `wave3/pn_widgets/src/safety.sn`.
* Preserve byte-exact `abi/*.h` headers across all 21 tracked C headers and bit-exact parity across `pn-ffi --all-features`.
