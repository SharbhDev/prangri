---
name: spec
description: "Draft or update a Prangri specification, ADR, or ABI contract with checks."
disable-model-invocation: true
---

Update `specs/` and `adr/` together when display lists, `StranglerSeam`, ABI, or surface rules change.
Keep `Target` and `Measured (<hardware>, <command>)` labels distinct.
Verify `cargo xtask docs check`, `cargo xtask gates check`, and `cargo xtask site check` pass.

<!-- srx:door:generated -->
