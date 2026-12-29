**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Changed

* Upgrade `.srx/shulni.lock` from `0cc2b7a7fb811bd90dbd8ce12dc5ea0746419649` to `a8fe77b86844606a49f6bc8703a48b08294d4468` (including `sn-verify` `v1.32`/`v1.33`, `SN-ASSURE-02`/`05` TaintRank IR and Wasm allowlist, and `e2c622a8` WASM emitter updates).
* Re-verify all `10` Wave 2 modules (`169/169` functions, `60/60` obligations), `10` Wave 3 packages (`439/439` functions, `737/737` obligations, including `d0423111` `pn_platform`/`pn_sbc` and `357f4bd0` `pn_render`/`pn_seam`), `examples/shulni/` (`5/5` functions), and `probes/sbc/main.sn` (`2/2` proved) with `0` unknown and `0` refuted.
* Confirm all `20` Wave 2/3 ABI headers and `examples/shulni/abi/hello_sn.h` match byte-for-byte, `pn_host.h` passes `C11`/`C23`/`C++23` `UBSan`, all `10` Wave 3 `C23`/`C++23` `UBSan` harnesses pass, and `pn-ffi --all-features` passes all suites.
* Update `20`-target `wasm32` metrics to `158,014 B` raw and `63,286 B` gzip total (`pn_seam.wasm` `3,081 B`, `pn_render.wasm` `2,148 B`, `pn_platform.wasm` `4,448 B`, `pn_sbc.wasm` `4,978 B`, `pn_web.wasm` `2,547 B`, `pn_shell.wasm` `3,543 B` gzip) with zero `wgpu`/`naga` references.
