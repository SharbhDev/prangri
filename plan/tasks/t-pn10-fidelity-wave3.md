<!-- srx:plan:meta -->
```toml
schema_version = 1
id = "pn-t-10c"
key = "t-pn10-fidelity-wave3"
kind = "task"
title = "Ship Wave 3 fidelity.sn, native VRR pacer, DualVerify, and pn-site proofs"
status = "done"
priority = "p1"
epic = "e-pn10-adaptive-fidelity"
depends_on = ["t-pn10-fidelity-gates"]

[ext]
milestone = "v0.0.1"
```

# Task: Wave 3 `.sn` Parity and `pn-site` Proofs

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Done
* **Standard:** ASD-STE100 Issue 9

## Acceptance Criteria

* Add `wave3/pn_core/src/fidelity.sn`, native VRR pacer in `wave3/pn_render/src/pacer.sn`, and `TOTAL_PRANGRI_GATES = 22` in `wave3/pn_shell/src/gates.sn`.
* Pass `sn-verify --strict-no-trap`, C11 UBSan harnesses, `28`-vector `DualVerify`, `cargo xtask abi check`, and `pn-site check` (`11` proof specimens, `0 B` JS).
