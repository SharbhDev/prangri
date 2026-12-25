---
name: map
description: "Map Prangri pn-* crates, wave2/ .sn modules, gates, and plan/ DAG dependencies."
disable-model-invocation: true
---

Inspect `Cargo.toml`, `crates/`, `wave2/`, `plan/README.md`, and `.srx/gates.yaml`.
Trace boundaries across `pn-seam`, `pn-core`, `pn-layout`, `pn-platform`, `pn-render`, `pn-sbc`, `pn-web`, `pn-widgets`, `pn-diff`, `pn-shell`, `pn-xtask`, and `pn-site`.
Report how each `wave2/<mod>` `.sn` module maps to `abi/*.h` headers and live gates.
Flag excluded crate version drift or missing dependency edges before editing code.

<!-- srx:door:generated -->
