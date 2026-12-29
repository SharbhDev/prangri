**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Changed

* Upgrade `.srx/shulni.lock` from `0900d7d2e0ff8cce2e2a3cbb94e4bf129b0c56e1` to `7f5fa86e5bd80f3ed823abe901c89f58ffa1a26d` (including `6903c820` `sn-verify` `v1.36`/`v2.33` borrow-alias, non-scalar bound, and if-block let fixes, `58c5bb81` `srx-sn` CAS/repomap/depot hardening, `671cd181` and `38951609` `sn-xtask` hardening, and `7f5fa86e`).
* Re-verify all `10` Wave 2 modules (`169/169` functions, `60/60` obligations), `10` Wave 3 packages (`443/443` functions, `791/791` obligations), `examples/shulni/` (`5/5` functions), and `probes/sbc/main.sn` (`2/2` proved) with `0` unknown and `0` refuted.
* Confirm all `20` Wave 2/3 ABI headers and `examples/shulni/abi/hello_sn.h` match byte-for-byte, `pn_host.h` passes `C11`/`C23`/`C++23` `UBSan`, all `10` Wave 3 `C23`/`C++23` `UBSan` harnesses pass, and `pn-ffi --all-features` passes all suites.
* Confirm `20`-target `wasm32` totals remain `160,403 B` raw and `63,974 B` gzip (`pn_widgets.wasm` `9,198 B`, `pn_web.wasm` `2,952 B`, `pn_sbc.wasm` `4,978 B`, `pn_shell.wasm` `3,602 B` gzip) with zero `wgpu`/`naga` references.
