# Prangri `StranglerSeam` Boundary Specification

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-23
* **References:** [Renderer Spec](./renderer.md) | [Morph Spec](./morph.md) | [P-05 Seam](../principles/seam.md) | [ADR-0004](../adr/0004-shulni-evolution.md) | [ADR-0009](../adr/0009-morph.md) | [ADR-0011](../adr/0011-adaptive-fidelity-unification.md) | [Gates Ledger](../.srx/gates.yaml)

This specification defines the headless `pn-seam` boundary that decouples domain state and Sharbh hosts from concrete UI backends (`gpui`, `pn-render`, `pn-sbc`, or migrated `.sn` modules).

## 1. Core Contracts

| Component | Bound / Invariant | Gate |
| :--- | :--- | :--- |
| `IntentQueue` | Fixed capacity `MAX_INTENT_QUEUE = 256`; rejects overflow with `SeamError::QueueFull`. | `G11-intent-reentrancy` |
| Non-reentrant drain | Rejects nested drain calls fail-closed with `SeamError::ReentrantDrain` and clears drain flag cleanly. | `G11-intent-reentrancy` |
| `FrameArena` | Resets used bytes to `0` after every committed frame. | `W2-keystroke-isolation` |
| `PaneEpochArena` | Bounds active observers across `50` consecutive workspace morphs (`observers == 4`). | `W4-morph-50-zero-leak` |
| `AtlasSlab` | Strict LRU cap prevents unbounded glyph memory growth. | `W4-morph-50-zero-leak` |
| `RingTelemetrySink` | Scrubs secret values before bytes enter the ring (`K-INV-12`). | `P-02` |

### Reference Host

`SeamHost` is the reference host for the cell seam contract and `wave3/pn_seam` parity ([ADR-0017](../adr/0017-host-contracts.md)). It is not a product host. Only the `pn-seam` tests use it.

### `SbcIntent` Mapping

`sbc_intent_to_ui_intent` maps the SBC appliance input to `UiIntent` ([ADR-0017](../adr/0017-host-contracts.md)). The caller gives the current risk tier and CVD mode.

| `SbcIntent` | Result |
| :--- | :--- |
| `FocusPane` | `UiIntent::FocusPane` |
| `MorphWorkspace` | `UiIntent::MorphWorkspace` |
| `SetRiskTier`, `ToggleCvdSafe` | `UiIntent::SetSafetyTier` |
| `Key`, `Paste`, `FocusNext`, `FocusPrev`, `SetTheme`, `Resize` | Host-local, no `UiIntent` |

## 2. Wave 2 Shulni Module (`wave2/seam`)

* `wave2/seam/seam.sn` implements pure `! {}` state machines for `IntentQueueState`, `FrameArenaState`, `PaneEpochState`, and `RenderGuardState`.
* `wave2/seam/abi/seam.h` tracks the `SRX_ABI_VERSION = 1u` C11 ABI header verified against `srx-sn emit-c11`.
* `wave2/seam/seam_harness.c` verifies `G11`, `W4`, and `VER-SURF-26` invariants under strict ISO C11 `-fsanitize=undefined`.
* `pn-seam` preserves `UiIntent::SetMorphLevel` (`ADR-0009`), while `PrangriWorkbench` host methods handle external pressure and theme clamps (`ADR-0011`).

## 3. Backend Switching and Rollback

1. Select the active host UI shell via `SRX_GUI_BACKEND` (`gpui` or `srx-sbc`, expanding to `prangri` after Track A graduation). Select internal Wave 3 core oracles inside `pn-ffi` via `SRX_CORE_BACKEND` (`rust`, `shulni`, or `dual`).
2. Preserve `ui-state.v1.json` layout state, active sessions, and sealed Safety Capsules across backend switches (`VER-SURF-29-ui-state`).
3. Keep rollback cost to `<= 1` process restart during every `.sn` module soak period (`P-06`).
4. Never expose `gpui::Entity`, `wgpu::Device`, or raw C11 pointers inside `ViewModel` or `UiIntent`.

## 4. Graduation Gate for Replacing `gpui 0.3.x`

Prangri replaces `gpui 0.3.x` in Sharbh Track A only after clearing:

* Live Metal, Vulkan, and DX12 `W1`–`W4` benchmarks matching or beating `gpui 0.3.x` ([t-pn06-tv-soak-and-gpui-beat](../plan/tasks/t-pn06-tv-soak-and-gpui-beat.md)).
* `< 200 LOC` native OS CJK IME preedit, `1x`-DPI hinting, and `AccessKit` spike ([t-pn04-ime-dpi-spike](../plan/tasks/t-pn04-ime-dpi-spike.md)).
* Real browser `W5` bundle and failover verification ([t-pn06-web-bundle-failover](../plan/tasks/t-pn06-web-bundle-failover.md)).
