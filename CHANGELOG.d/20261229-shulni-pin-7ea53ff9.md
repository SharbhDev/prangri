**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Changed

* Upgrade `.srx/shulni.lock` from `a8fe77b86844606a49f6bc8703a48b08294d4468` to `7ea53ff9f9010855864a26602984ebc2d0b0de57` (including `sn-verify` `v1.34`/`v2.31`, `SN-ASSURE-04`/`06` attested SARIF and verifier liveness, `30f5cc1c` WASM `strip_export_prefix` and `cabi_realloc` bounds hardening, and `003347b4` zero-oracle updates).
* Re-verify all `10` Wave 2 modules (`169/169` functions, `60/60` obligations), `10` Wave 3 packages (`439/439` functions, `737/737` obligations), `examples/shulni/` (`5/5` functions), and `probes/sbc/main.sn` (`2/2` proved) with `0` unknown and `0` refuted.
* Confirm all `20` Wave 2/3 ABI headers and `examples/shulni/abi/hello_sn.h` match byte-for-byte, `pn_host.h` passes `C11`/`C23`/`C++23` `UBSan`, all `10` Wave 3 `C23`/`C++23` `UBSan` harnesses pass, and `pn-ffi --all-features` passes all suites.
* Confirm `20`-target `wasm32` totals remain `158,014 B` raw and `63,286 B` gzip (`pn_web.wasm` `2,547 B`, `pn_sbc.wasm` `4,978 B`, `pn_shell.wasm` `3,543 B` gzip) with zero `wgpu`/`naga` references.
