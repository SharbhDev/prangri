**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Add the polyglot `PN_STATIC_ASSERT` macro (`static_assert` in `C++`, `_Static_assert` in `C`) to `crates/pn-ffi/abi/pn_host.h` and replace raw `_Static_assert(` assertions.
* Add `crates/pn-ffi/abi/pn_host_cpp23_check.cpp` and extend `.github/workflows/ci.yml` to verify `pn_host.h` under strict `C11`, `C23`, and `C++23` with `UBSan`.
* Add `all_abi_headers_and_cpp23_smokes_enforce_polyglot_guards` in `crates/pn-ffi/tests/abi_parity.rs` to guard all `20` Wave 2/3 headers, `pn_host.h`, and all `11` `C++23` smoke files.
* Upgrade `.srx/shulni.lock` from `a28105fd675aa96d1ed82e5516f73263ff0dccde` to `67d9365bfe14b6b22ba011025b0a13bde583b29d` with zero ABI header drift and identical `20`-target `wasm32` sizes (`155,241 B` raw, `62,157 B` gzip).
