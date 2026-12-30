# P-02: Hostile-Boundary Confinement and Input Quarantine

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9
* **Precedence:** Rank 1 — Hard Boundary
* **Scope:** `INV-GUI-02` clipboard quarantine, `VER-SURF-67` Web CSP, `PROT_READ` SHM seqlock, and `unsafe` leaf isolation.
* **References:** [Principles Index](./README.md) | [Renderer Spec](../specs/renderer.md) | [SBC Spec](../specs/sbc.md) | [Sharbh P-02](https://github.com/Tantrh/sharbh/blob/main/principles/confinement.md)

## 1. Normative Rule

Treat every operating-system event, clipboard byte, font table, terminal escape sequence, shared-memory frame, and embedded view as untrusted input. Validate bounds and reject malformed inputs fail-closed before they reach retained widget state or display surfaces.

* **Pure-core memory safety:** Keep every pure logic crate under `#![forbid(unsafe_code)]`, `unwrap_used = "deny"`, and `expect_used = "deny"`.
* **FFI leaf isolation:** Isolate future `.sn` C11 `extern "C"` calls and OS windowing primitives inside one `#![deny(unsafe_code)]` leaf crate (`pn-ffi`) with documented safety invariants.
* **Bounded input caps:** Reject oversized clipboard payloads (`> 64 KiB` on SBC), strip scripts/HTML comments, block `SVG` paste vectors, and validate raster magic bytes before decode.
* **Web CSP airlock:** Enforce `default-src 'none'; script-src 'none'` on static portals and strict Document/Worker CSP separation in `pn-web`.

## 2. Mechanism and Crate Bindings

* **`PROT_READ` mapping location:** `pn-ffi` maps the viewport segment in `crates/pn-ffi/src/shm_reader.rs` (`--features shm-reader`, Linux and macOS). It feeds the unsafe-free `pn-platform` seqlock reader. See [Renderer Spec](../specs/renderer.md) Section 7.
* **Owned crates (`>= 2`):** `pn-platform` (clipboard quarantine, `PROT_READ` seqlock reader with `MAX_SEQLOCK_RETRIES = 4`), `pn-sbc` (`64 KiB` hostile input sanitizer, bracketed-paste escape rejection), `pn-web` (`SRX-WEB-E01`..`E05` CSP guards), and `pn-core` (`K-INV-12` secret scrubbing in `RingTelemetrySink`).

## 3. Enforcement Gates

| Gate | Status | Check |
| :--- | :--- | :--- |
| `INV-GUI-02` clipboard quarantine | Live | `srx-gui gates --json` (`pn-shell/src/gates/mod.rs`) |
| `VER-SURF-67` Web CSP isolation | Live | `srx-gui gates --json` (`pn-web/src/security.rs`) |
| `K-INV-12` telemetry secret scrub | Live | `pn-core` unit and contract tests |
| `PROT_READ` SHM torn-write rejection | Live | `cargo test --manifest-path crates/pn-ffi/Cargo.toml --features shm-reader --test shm_reader_contract` |
| `#![forbid(unsafe_code)]` audit | Live | Workspace `Cargo.toml` lints and `pn-site` ingest check |

## 4. Refused Anti-Patterns

* Passing raw OS clipboard HTML or unvalidated `SVG` directly into editor or overlay buffers.
* Scattering `unsafe` `extern "C"` blocks across widget, layout, or renderer crates.
* Blocking indefinitely on contended shared-memory seqlocks instead of retaining the last verified frame.

## 5. Trade-Offs and Conflict Precedence

* **Accepted cost:** Rejecting rich untrusted clipboard payloads removes HTML paste convenience unless users opt in explicitly.
* **Conflict precedence:** Under `M-01`, `P-02` holds Rank 1 and overrides frame-rate or convenience goals (`P-07`, `P-09`).

## 6. Cross-References

* [ADR-0004](../adr/0004-shulni-evolution.md) · [features/defaults.md](../features/defaults.md) · [design/journeys.md](../design/journeys.md)

## 7. Evidence and Limits

| Role | Citation | Tier | Key Finding or Limit |
| :--- | :--- | :--- | :--- |
| Supporting | [Saltzer & Schroeder (1975)](https://doi.org/10.1109/PROC.1975.9939) | `T1` | Least privilege, fail-safe defaults, and complete mediation constrain untrusted inputs. |
| Supporting | [Unicode UAX #9](https://unicode.org/reports/tr9/) | `T2` | Bidirectional controls can reorder displayed source text unless isolated or rejected. |
| Supporting | [W3C WebGPU](https://www.w3.org/TR/webgpu/) | `T2` | Browser graphics require strict origin isolation and explicit device-loss handling. |
| Limit | [DEFERRED.md](../DEFERRED.md) | `T5` | Real OS IME and `pn-ffi` leaf safety audits remain pending until `t-pn04-pn-ffi-leaf`. |
