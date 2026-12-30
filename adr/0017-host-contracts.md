# ADR-0017: Frame Host Contracts and Input Type Boundaries

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-30
* **Scope:** `pn-seam::SeamHost` and `UiIntent`, `pn-sbc::SbcHost` and `SbcIntent`, `pn-shell::PrangriWorkbench`, `pn-kit::PnWindow`, `pn-desktop::DesktopHost`, `pn-layout::LayoutTree`, and `wave3/pn_seam`, `wave3/pn_shell`, `wave3/pn_layout` parity.
* **References:** [Issue #320](https://github.com/Tantrh/prangri/issues/320) | [ADR-0001](./0001-toolkit.md) | [ADR-0009](./0009-morph.md) | [ADR-0010](./0010-component-architecture.md) | [ADR-0015](./0015-pn-kit-and-host-abi.md) | [ADR-0016](./0016-desktop-preview.md) | [Component Architecture](../design/component-architecture.md) | [Seam Spec](../specs/seam.md)

## Context

[ADR-0001](./0001-toolkit.md) defines one `StranglerSeam`. UI hosts consume `ViewModel` snapshots and emit `UiIntent` commands. The README showed one pipeline: Sharbh host, then `pn-seam`, then the core crates. The code on `main` has four frame hosts with four input types.

| Host | File | Input type | Output | Production consumers |
| :--- | :--- | :--- | :--- | :--- |
| `SeamHost` | `crates/pn-seam/src/host.rs` | `UiIntent` via `IntentQueue` | `SbcScene` cells into `SbcFramebuffer` | None. Only `crates/pn-seam/tests/seam_contract.rs`. |
| `SbcHost` | `crates/pn-sbc/src/seam.rs` | `SbcIntent` and `SbcViewModel` | `SbcScene` cells into `HeadlessDisplay`, PPM, FNV-1a digest | `srx-sbc`, `pn-island`, `pn-site` proofs, `pn-ffi` fuzz-smoke |
| `PrangriWorkbench` | `crates/pn-shell/src/workbench.rs` | `KeyChord`, pointer clicks, clipboard payloads | `SrxDisplayList` into `SoftwareCompositor` | `srx-gui`, `pn-ffi` tests and examples, `pn-site` |
| `PnWindow` over `DesktopHost` | `crates/pn-kit/src/window.rs`, `crates/pn-desktop/src/lib.rs` | `WidgetEvent` | `SrxDisplayList` into `softbuffer` | `hello_world`, `pn-gui` |

The code shows these facts:

1. `UiIntent` has 7 `Copy` variants. Its C11 wire form `srx_intent__IntentItem_t` in `wave3/pn_seam/abi/pn_seam.h` is 8 bytes (`op_tag`, `payload`).
2. `SbcIntent` has 10 variants. `SbcIntent::Paste(Vec<u8>)` and `SbcIntent::Key(KeyEvent)` do not fit the 8-byte wire form.
3. `pn-seam` depends on `pn-sbc`. `pn-sbc` cannot consume `UiIntent` without a dependency cycle.
4. `PrangriWorkbench` pushes `UiIntent` values into a private `IntentQueue`. Each push is followed by `drain_with(|_| Ok(()))`. The drain discards the intent, and the workbench mutates its state directly. The queue records nothing that a caller can read. **Update:** `428e8ae3` removed this behavior. See [Follow-up Status](#follow-up-status).
5. `PrangriWorkbench::pane_rect` uses `split_pane_rects_pair`. It does not use `LayoutTree`. `wave3/pn_shell/src/workbench.sn` and `wave3/pn_layout/src/flex.sn` mirror the fixed split functions. No `.sn` module mirrors `LayoutTree`.
6. `LayoutTree` has no runtime host consumer. `pn-kit::internal` re-exports it for toolkit authors. Tests and the `pn-xtask` consumer check also use it.
7. [Component Architecture](../design/component-architecture.md) already routes fine-grained input through `pn_core::WidgetEvent`. It keeps `UiIntent` for coarse host outcomes only.

## Options

### Option A: Unify All Hosts on `UiIntent`

Route `PrangriWorkbench`, `SbcHost`, and `PnWindow` input through one widened `UiIntent`. Replace `SbcIntent`. Drive workbench layout from `LayoutTree`.

* **Pros:** One input type. One drain path. The README pipeline becomes literally true.
* **Cons:** Paste bytes, key events, and pointer events do not fit the 8-byte `IntentItem`. The wire form needs a variable payload and an `SRX_ABI_VERSION` bump. `SbcHost` must move out of `pn-sbc`, or shared enums must move to `pn-core`, to break the cycle. `UiIntent` stops being a coarse Sharbh boundary.
* **Shulni wave3 impact:** High. `wave3/pn_seam` changes its ABI. `crates/pn-ffi/tests/wave3_dual_run_parity.rs` intent-ring vectors change. `wave3/pn_shell/src/workbench.sn` needs a new intent apply path. A `LayoutTree` port to `.sn` does not exist yet.

### Option B: Documented Layered Split With Truthful Intent Use

Keep the hosts. Assign each input type one layer, and state the boundaries in specs and the README.

* `WidgetEvent` is the device input type for live windowed hosts (`PnWindow`, later the workbench).
* `KeyChord` stays a workbench keymap input. `KeybindingResolver` resolves it to `KeyAction`.
* `UiIntent` is the only coarse semantic command at `StranglerSeam`. Only `UiIntent` crosses the Sharbh and C11 wire boundary.
* `SbcIntent` is the SBC appliance adapter. Each semantic `SbcIntent` variant maps to one `UiIntent` variant or to a documented host-local action.
* `SeamHost` is the reference host for the cell seam contract and `wave3/pn_seam` parity. It is not a product host.
* `LayoutTree` is the author layout engine in `pn-kit`. The workbench keeps fixed split functions for `.sn` parity.

* **Pros:** Zero ABI change. Zero public `pn-kit` change. Matches [Component Architecture](../design/component-architecture.md). Small, testable follow-ups.
* **Cons:** Four hosts stay. Contributors must learn the layer table. The `SbcIntent` to `UiIntent` mapping needs a test to stop drift.
* **Shulni wave3 impact:** None for the ABI. `IntentItem` stays 8 bytes. `workbench.sn` and `flex.sn` keep parity with the fixed split functions.

### Option C: Single Product Host

Keep `PrangriWorkbench` as the only product host. Delete `SeamHost`. Rebuild `srx-sbc` and `pn-island` on the workbench with an SBC cell backend.

* **Pros:** One product host. Less duplicate frame code.
* **Cons:** The workbench carries overlays, fidelity, posture, and optical QR state. That cost conflicts with the `512 MiB` SBC budget and the `pn-island` `120 KiB` gzip cap. Site proofs and public examples that name `SbcHost` must change. `SeamHost` is the only Rust oracle that drives `IntentQueue` end to end into cells.
* **Shulni wave3 impact:** Medium. `wave3/pn_seam` loses its Rust host oracle. `wave3/pn_shell` must absorb SBC paths.

### Option D: Shared Vocabulary Crate, Then Adapter Intents

Move `PaneId`, `WorkspaceKind`, and `RiskTier` from `pn-sbc` into `pn-core`. Make `pn-sbc` depend on `pn-seam`. Make `SbcIntent` wrap `UiIntent` plus SBC-only variants.

* **Pros:** The type system enforces the mapping. The cycle goes away.
* **Cons:** Large cross-crate move. It touches the `wave2/sbc` ABI names and many re-exports. It adds a `pn-core` dependency to `pn-seam`, which reverses Locked Decision #3 in [agentic-ui-hardening.md](../design/agentic-ui-hardening.md).
* **Shulni wave3 impact:** Medium. Type names in `wave2/sbc` and `wave3/pn_sbc` headers move.

## Decision

The maintainer accepted **Option B** on 2026-12-30. It keeps the C11 ABI stable.

Do follow-ups 1 to 3 in separate commits. Each one has an issue:

1. Make the workbench intent queue truthful ([#335](https://github.com/Tantrh/prangri/issues/335)). Drain `UiIntent` values in `PrangriWorkbench::step_frame` through one apply function. Alternatively, remove the pushes. Prefer the apply path, because replay can then record intents.
2. Add `sbc_intent_to_ui_intent` in `pn-seam` ([#336](https://github.com/Tantrh/prangri/issues/336)). The crate already depends on `pn-sbc`. Add a test that covers every `SbcIntent` variant.
3. Mark `SeamHost` as the reference cell host ([#337](https://github.com/Tantrh/prangri/issues/337)). State this in its rustdoc and in [Seam Spec](../specs/seam.md).

Follow-ups 4 and 5 are recorded policy. They have no issue:

4. Keep `LayoutTree` for `pn-kit` authors. Do not wire it into the workbench until a `.sn` port exists.
5. Revisit Option D before `v1.0.0`, when the `pn-kit` API freeze makes the type move harder.

## Follow-up Status

Follow-ups 1 to 3 are done. The text above records the state at the time of the decision.

| Follow-up | Issue | Commit | Result |
| :--- | :--- | :--- | :--- |
| 1 | [#335](https://github.com/Tantrh/prangri/issues/335) | `428e8ae3` | `step_frame` applies queued `UiIntent` values for pane focus, workspace morph, and text input. |
| 2 | [#336](https://github.com/Tantrh/prangri/issues/336) | `886870f4` | `sbc_intent_to_ui_intent` maps `SbcIntent` in `pn-seam`. Host-local actions return `None`. |
| 3 | [#337](https://github.com/Tantrh/prangri/issues/337) | `aa66c199` | The `SeamHost` rustdoc and [Seam Spec](../specs/seam.md) label it as the reference host. |

## Consequences

* The README Architecture section now names four hosts and their input types. It does not show one pipeline.
* No runtime code changes with this ADR.
* A later choice of Option A, C, or D needs a new ADR that supersedes this record.

## Cross-References

* [ADR Index](./README.md) | [Seam Spec](../specs/seam.md) | [SBC Spec](../specs/sbc.md) | [Component Architecture](../design/component-architecture.md)
