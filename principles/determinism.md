# P-04: Deterministic Proofs and Honest Benchmarks

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9
* **Precedence:** Rank 2 — Epistemic Integrity
* **Scope:** 20+ automated verification gates, `pn-diff` pixel heatmaps, deterministic builds, and `Target` vs. `Measured` labeling.
* **References:** [Principles Index](./README.md) | [Renderer Spec](../specs/renderer.md) | [Portal Design](../design/portal.md) | [Sharbh P-04](https://github.com/Tantrh/sharbh/blob/main/principles/determinism.md)

## 1. Normative Rule

Every engineering claim about rendering fidelity, memory footprint, contrast, or latency must map to a deterministic automated check or carry an explicit `Target` label. Never present unmeasured target budgets as benchmark results.

* **`Target` vs. `Measured` rule:** Tag every numeric metric in docs and portals as either `Target` (design budget cap) or `Measured (<hardware>, <command>)`.
* **Cross-OS determinism:** Avoid platform-dependent float transcendental functions (`f64::powf`) in WCAG contrast math and proof rendering. Use constant sRGB lookup tables and ordered `BTreeMap` collections.
* **Pixel-diff evidence:** Verify visual regressions with `pn-diff` binary `P6` PPM decoding, deterministic FNV-1a frame digests, and opaque heatmap outputs.
* **Byte-exact ABI checks:** Verify generated C11 headers (`wave2/sbc/abi/sbc.h`) byte-for-byte in CI alongside `-fsanitize=undefined` harness execution.

## 2. Mechanism and Crate Bindings

* **Owned crates (`>= 2`):** `pn-diff` (pixeldiff, `P6` PPM decoder, swatch sheets), `pn-shell` (20-gate JSON suite), `pn-sbc` (workload runner and FNV-1a digest export), and `pn-site` (byte-identical rebuild test and proof PNG emission).

## 3. Enforcement Gates

| Gate | Status | Check |
| :--- | :--- | :--- |
| 20-gate automated verification suite | Live | `cargo run --bin srx-gui -- gates --json` |
| `VER-SURF-66` pixeldiff and swatch sheets | Live | `pn-diff` and `srx-gui gates --json` |
| `G16` byte-exact `sbc.h` ABI parity | Live | `sbc-parity` CI job with UBSan |
| Deterministic static site rebuild | Live | `crates/pn-site/tests/integration.rs` |

## 4. Refused Anti-Patterns

* Comparing `0.0.1` target budgets directly against measured competitor RAM without clear labels.
* Committing generated proof PNGs into Git instead of regenerating them deterministically during builds.
* Using `HashMap` iteration order or wall-clock timestamps inside rendered output artifacts.

## 5. Trade-Offs and Conflict Precedence

* **Accepted cost:** Pure-CPU software proofs verify logical correctness and visual fidelity, not real GPU shader timing. Real hardware timing stays flagged `Target` until device runners land.
* **Conflict precedence:** Under `M-01`, `P-04` holds Rank 2 and vetoes marketing claims (`P-10`) or unverified `.sn` migrations (`P-06`).

## 6. Cross-References

* [design/gtm.md](../design/gtm.md) · [design/workflows.md](../design/workflows.md) · [specs/sbc.md](../specs/sbc.md)

## 7. Evidence and Limits

| Role | Citation | Tier | Key Finding or Limit |
| :--- | :--- | :--- | :--- |
| Supporting | [Tarjan (1972)](https://doi.org/10.1137/0201010) | `T1` | Linear-time graph algorithms give deterministic cycle and reachability proofs. |
| Supporting | [Zed `gpui`](https://github.com/zed-industries/zed) | `T5` | Repeatable ADE workloads establish an objective `W1`–`W4` benchmark baseline. |
| Limit | [DEFERRED.md](../DEFERRED.md) | `T5` | Pure-CPU proof suites cannot replace live GPU frame-time or Pi Zero 2 W power logs. |
