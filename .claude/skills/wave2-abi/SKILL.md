---
name: wave2-abi
description: Add or verify a wave2/<mod> Shulni (.sn) module, tracked abi/<mod>.h header, and strict C23 UBSan harness.
---

1. Write pure `! {}` POD logic inside `wave2/<mod>/<mod>.sn` with explicit struct padding.
2. Format and type-check using the pinned `srx-sn` binary from `Tantrh/shulni`.
3. Emit `wave2/<mod>/abi/<mod>.h` (`SRX_ABI_VERSION 1u`) and keep it checked into Git.
4. Add `wave2/<mod>/<mod>_harness.c` with `static_assert` checks for every struct size.
5. Compile and run with `clang -std=c23 -pedantic-errors -Wall -Wextra -Werror -ffp-contract=off -fsanitize=undefined`.
6. Wire `wave2/<mod>` into `.github/workflows/ci.yml`, `specs/abi.md`, and `.srx/gates.yaml`.
