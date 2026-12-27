# P-05: Headless Semantic `StranglerSeam` Portability

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9
* **Precedence:** Rank 2 — Epistemic Integrity
* **Scope:** `ViewModel` / `UiIntent` separation, `SRX_GUI_BACKEND` switching, and zero framework leakage into domain specs.
* **References:** [Principles Index](./README.md) | [ADR-0001](../adr/0001-toolkit.md) | [Renderer Design](../design/renderer.md) | [Sharbh P-12](https://github.com/Tantrh/sharbh/blob/main/principles/toolkit.md)

## 1. Normative Rule

Domain crates, daemon IPC schemas, and behavioral specifications must never reference concrete UI widget IDs, GPU shader types, or framework handles. All hosts exchange logical `ViewModel` snapshots and bounded `UiIntent` commands across `StranglerSeam`.

* **Bounded non-reentrant intent queue:** Reject re-entrant queue drains fail-closed (`MAX_INTENT_QUEUE = 256`, `G11`) to avoid state-corruption feedback loops.
* **Swap without data loss:** Switching backends (`SRX_GUI_BACKEND=gpui|srx-sbc` or future `prangri`) must preserve `ui-state.v1.json` layout state, active `srxd` sessions, and sealed Safety Capsules.
* **Zero wall-clock coupling in headless seam:** Keep `pn-seam` and `pn-layout` free of implicit timers so tests execute deterministically across hosts.

## 2. Mechanism and Crate Bindings

* **Owned crates (`>= 2`):** `pn-seam` (`IntentQueue`, `FrameArena`, `PaneEpochArena`, `AtlasSlab`, `RenderGuard`, `SeamHost`), `pn-core` (`SrxDisplayList`), `pn-sbc` (`SbcHost`), and `pn-shell` (`PrangriWorkbench`).

## 3. Enforcement Gates

| Gate | Status | Check |
| :--- | :--- | :--- |
| `G11` intent non-reentrancy | Live | `srx-gui gates --json` |
| `W4` zero leaked observers (50 morphs) | Live | `pn-seam` `PaneEpochArena` tests |
| `VER-SURF-29` `UiStateStore` atomic `.bak` | Live | `pn-platform` contract tests |

## 4. Refused Anti-Patterns

* Leaking `gpui::Entity<T>`, `wgpu::Device`, or C11 pointers into `ViewModel` contracts.
* Allowing a widget callback to drain the intent queue recursively during rendering.
* Binding editor scroll position or focus stacks to ephemeral pixel coordinates across morphs.

## 5. Trade-Offs and Conflict Precedence

* **Accepted cost:** Translating between logical `ViewModel` snapshots and backend render trees adds one thin adapter layer per surface.
* **Conflict precedence:** Under `M-01`, `P-05` holds Rank 2 and enables both Track A safety and incremental Shulni migration (`P-06`).

## 6. Cross-References

* [ADR-0004](../adr/0004-shulni-evolution.md) · [design/architecture.md](../design/architecture.md) · [specs/renderer.md](../specs/renderer.md)

## 7. Evidence and Limits

| Role | Citation | Tier | Key Finding or Limit |
| :--- | :--- | :--- | :--- |
| Supporting | [Parnas (1972)](https://doi.org/10.1145/361598.361623) | `T1` | Information hiding isolates volatile backend details behind narrow module contracts. |
| Supporting | [Myers, Hudson & Pausch (2000)](https://doi.org/10.1145/344949.344959) | `T1` | Semantic UI boundaries outlast individual graphics APIs and widget generations. |
| Limit | [specs/seam.md](../specs/seam.md) | `T5` | Extra translation layers add minor snapshot overhead versus direct framework calls. |
