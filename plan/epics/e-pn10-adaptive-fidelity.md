<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-e-10"
key = "e-pn10-adaptive-fidelity"
kind = "epic"
title = "Adaptive Fidelity Unification, SealedSafety, and Wave 3 Parity"
status = "done"
priority = "p1"

[ext]
milestone = "v0.0.1"
wave = "Stage 1-4"
```

# Epic: Adaptive Fidelity Unification, `SealedSafety`, and Wave 3 Parity

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Scope

Unify adaptive fidelity (`F0`–`F4`) inside one allocation-free `pn-core::morph` module extending [ADR-0009](../../adr/0009-morph.md), enforce `SealedSafety` and a `22`-theme APCA scrim table, wire `G17`/`G18` (`22` live gates), ship Wave 3 `.sn` `DualVerify` parity, and update `pn-site` proofs per [ADR-0011](../../adr/0011-adaptive-fidelity-unification.md) and [morph.md](../../design/morph.md).
