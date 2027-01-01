# ADR-0019: Single-OS Desktop Launcher Addendum (Track B, Gated)

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Proposed
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2027-01-01`
* **Scope:** Future single-OS (`macOS`) launcher proof-point over `pn-desktop::DesktopHost`, `PrangriWorkbench`, `pn-seam`, and `Tantrh/sharbh` Track A trigger plumbing (`srx palette`, `srx open-link -- <uri>`). Zero runtime or crate edits while `Status` stays `Proposed`.
* **References:** [ADR-0001](./0001-toolkit.md) | [ADR-0004](./0004-shulni-evolution.md) | [ADR-0006](./0006-os-leaf-ime-dpi-a11y.md) | [ADR-0013](./0013-desktop-host-and-staged-shulni.md) | [ADR-0016](./0016-desktop-preview.md) | [ADR-0017](./0017-host-contracts.md) | [Tantrh/sharbh ADR-0009](https://github.com/Tantrh/sharbh/blob/main/adr/0009-shulini.md) | [Tantrh/sharbh Switchblade Design](https://github.com/Tantrh/sharbh/blob/main/design/switchblade.md) | [Tantrh/shulni ADR-0015](https://github.com/Tantrh/shulni/blob/main/adr/0015-desktop-launcher-seam.md)

## Context

The post-Switchblade review in [Tantrh/sharbh `design/switchblade.md`](https://github.com/Tantrh/sharbh/blob/main/design/switchblade.md) split Track A desktop work from any Track B desktop launcher experiment. Track A already ships daemon-verified deep-link review (`srx open-link -- <uri>`) and local IPC palette summon (`srx palette`) on `gpui 0.3.x`.

This addendum records the proposed Track B launcher contract for `Prangri` (`pn`). It grants zero authority to add runtime code, crates, or FFI leaves until Track B gates `G0`, `G2`, and `G14` transition from `harness_ready` to `pass`.

## Glossary of Bounded Terms

| Term | Meaning |
| :--- | :--- |
| **`G0`–`G16`** | Sharbh Track B exit gates recorded in [Tantrh/sharbh ADR-0009](https://github.com/Tantrh/sharbh/blob/main/adr/0009-shulini.md) and `shulni/.srx/gates.yaml`. |
| **`Palette32`** | Quantized 32-entry color palette LUT verified for WCAG contrast and CVD separation across displays. |
| **`pn-shell`** | Prangri shell crate that hosts `PrangriWorkbench`, keymap resolution, overlays, and live gate proofs. |
| **`pn-seam`** | Prangri seam crate that defines `SeamHost`, `IntentQueue`, and the 8-byte `UiIntent` wire contract. |
| **`StranglerSeam`** | Coarse `ViewModel` and `UiIntent` boundary that isolates Sharbh Track A from Prangri backends. |
| **`Dormant0Hz`** | Clean idle state with zero render operations and zero periodic wake timers. |
| **`SandboxTier 2`** | OS confinement tier enforced by Track A `srx-sandbox` (`Seatbelt`, `Landlock`/`seccomp`, or Job Objects). |
| **`AirgapLocal`** | Default Sharbh network tier that allows loopback traffic only and denies outbound release or link fetches. |
| **`O(1) Cedar`** | Constant-shape `Cedar` policy evaluation inside `srx-policy` that gates `InvokeDeepLink` with `forbid`-only rules. |
| **`Safety Capsule`** | Opaque Zone 0 approval prompt bound to a server digest with a `500 ms` dwell lock. |
| **`Wallboard`** | Synced appearance configuration scope (`VaultId::AppearanceWallboard`) kept separate from local host secrets. |
| **`IdLog`** | Append-only identity and revocation audit log owned exclusively by Track A. |

## Decision

1. **Hard prerequisite gate (`G0`, `G2`, `G14`):** Keep this ADR at `Status: Proposed` with zero implementation work until `G0` (Blood spike and ARM64 overhead), `G2` (three-arm local `7B`/`14B` benchmark), and `G14` (physical Pi Zero 2 W hardware receipt) all pass.
2. **Single initial host OS (`macOS`):** Restrict the first launcher proof-point strictly to `macOS` over `pn-desktop::DesktopHost` and `PrangriWorkbench` ([ADR-0013](./0013-desktop-host-and-staged-shulni.md), [ADR-0016](./0016-desktop-preview.md), [ADR-0017](./0017-host-contracts.md)). Defer Linux and Windows launcher hosts until `macOS` passes all gates.
3. **Track A owns OS triggers and security:** Track A (`srxd`, `srx palette`, `srx open-link -- <uri>`, `O(1) Cedar` `InvokeDeepLink`) owns OS protocol registration, global hotkey handoff, `AirgapLocal` defaults, `SandboxTier 2` confinement, `Wallboard` sync scope, and `IdLog`. Keep zero `unsafe` global hotkey FFI inside `pn-core` through `pn-shell`.
4. **Coarse `StranglerSeam` and `Dormant0Hz` contract:** `PrangriWorkbench` renders the palette (`Palette32` tokens) and Zone 0 `Safety Capsule` (`INV-GUI-08-occlusion`, `500 ms` dwell) over coarse `UiIntent` commands. Idle launcher windows hold `Dormant0Hz` with zero render operations and zero periodic timers. Performance goals are **`Target`** `<= 16 MiB` idle `VmRSS` and **`Target`** `< 5 ms` warm summon paint on `macOS` arm64.
5. **Clean-room license and zero-JIT boundary:** Keep every launcher module under `Apache-2.0` with permissive dependencies only. Exclude `bwasm` and runtime JIT code generation from `Prangri`.

```mermaid
flowchart LR
    Trigger["macOS Hotkey or URI"] --> TrackA["srx palette or open-link"]
    TrackA --> Policy["srxd O(1) Cedar Gate"]
    Policy --> Seam["UiIntent StranglerSeam"]
    Seam --> Host["DesktopHost PrangriWorkbench"]
    Host --> Pure["Shulni ADR-0015 Pure Logic"]
```

## Consequences

### Positive

* Track A releases ship on `gpui 0.3.x` with zero dependency on Track B launcher work.
* Limiting the proof-point to `macOS` prevents three-OS maintenance before `G0`, `G2`, and `G14` show value.
* Security authority (`O(1) Cedar`, `AirgapLocal`, `SandboxTier 2`, `IdLog`) stays in one auditable Rust plane.

### Trade-offs and Mitigations

* **No Linux or Windows launcher in phase 1:** Cross-OS users keep Track A `srx palette` until `macOS` clears all gates.
* **Subprocess or IPC hop from trigger to paint:** Track A passes coarse `UiIntent` events over owner-verified local IPC to keep the **`Target`** `< 5 ms` warm summon budget.
* **Dual-repo ADR coordination:** Keep pure-logic ranking contracts in [Tantrh/shulni ADR-0015](https://github.com/Tantrh/shulni/blob/main/adr/0015-desktop-launcher-seam.md) and window contracts in this ADR.

## Exit Trigger

Archive this addendum without implementation if `G0`, `G2`, or `G14` hits a stop-loss threshold defined in [Tantrh/sharbh ADR-0009](https://github.com/Tantrh/sharbh/blob/main/adr/0009-shulini.md), or if Track B pauses for two consecutive review cycles.
