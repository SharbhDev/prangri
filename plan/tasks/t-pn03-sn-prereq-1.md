<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-03a"
key = "t-pn03-sn-prereq-1"
kind = "task"
title = "Track upstream SN-PREREQ-1 arrays, writes, strings, modules"
status = "done"
priority = "p1"
epic = "e-pn03-shulni-prereqs"
depends_on = ["t-pn01-oracle-crates"]

[ext]
milestone = "v0.1.0"
```

# Task: Track Upstream SN-PREREQ-1 Arrays, Writes, Strings, and Modules

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Confirm `Tantrh/shulni` replaces `0u` / `uint64_t` stubs in `c11.rs` and `ir.rs` with real mutable arrays/slices, struct field writes, string byte emission, and multi-module imports.
* Update the pinned `shulni` commit SHA in `.github/workflows/ci.yml`.

## Verified Evidence

* Pinned `SHULNI_SHA` to `037b12a69ee57199c07bf994df98ee7f031ce542` in `.github/workflows/ci.yml`.
* `wave3/pn_seam` compiles as a multi-module `sn.toml` package with mutable fixed arrays (`[U32; 256]`, `[U8; 4096]`, `[U32; 64]`), `&T`/`&mut T` borrows, `Result<T, E>`, `Handle<U64>`, deterministic `sn.lock`, and strict ISO C11 `-fsanitize=undefined` parity.
