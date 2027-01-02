# Prangri External Ambient Spatial XR Peer Protocol (xr_peer_v1)

* **Author:** Sarvex ☠ Jatasra
* **Date:** 2027-01-01
* **Version:** `0.0.1`
* **Status:** Implemented (`pn-seam` DTOs and codec; external `srx-xr-peer` binary gated post-`Gfx-M2`)
* **Standard:** ASD-STE100 Issue 9
* **References:** [Design Index](./README.md) | [Graphics Roadmap](./graphics.md) | [Morph Design](./morph.md) | [Assurance](./assurance.md) | [Host ABI](./pn-kit-and-host-abi.md) | [ADR-0013](../adr/0013-desktop-host-and-staged-shulni.md) | [ADR-0017](../adr/0017-host-contracts.md) | [ADR-0018](../adr/0018-graphics.md) | [Workspace Rules](../AGENTS.md) | [Sharbh HAVO Umbrella](https://github.com/Tantrh/sharbh/blob/main/design/havo.md)

---

## Glossary

| Term | Definition |
| :--- | :--- |
| `xr_peer_v1` | UTF-8 capability token negotiated inside `EXT_TAG_CAP_EXT_V2` (`0x0009`) for out-of-process spatial XR peers. |
| `XrSceneDeltaV1` | Bounded read-only graph snapshot sent from `Sharbh` `srxd` to an external XR peer (`<= 256` nodes, `<= 64 KiB` frame). |
| `XrIntentProposalV1` | Stage-only proposal emitted by an XR peer on voice or gesture input (`mode = "stage"`). |
| `StranglerSeam` | Headless `pn-seam` host boundary that decouples pure-Rust layout and intent state from OS renderers. |
| `SealedSafety` | `pn-core::morph` posture that forces flat, opaque, high-contrast chrome during safety alerts or thermal limits. |
| `inv-4-voice-only-mutation` | `Sharbh` Cedar deny rule that forbids destructive or confirm-mode mutations from voice-only input. |
| `inv-8-peer-biometric-required` | `Sharbh` Cedar deny rule that requires biometric step-up before remote peer actions dispatch or promote. |
| `P-06 §4` | `Sharbh` boundary rule that keeps zero built-in 3D canvas inside Track A core ADE crates. |

---

## Overview

This document specifies the quarantined `xr_peer_v1` protocol for Capability `#18` (ambient spatial development) inside the [Sharbh HAVO Umbrella](https://github.com/Tantrh/sharbh/blob/main/design/havo.md). It runs strictly out-of-process after `Gfx-M2` and adds zero 3D canvas code to `Sharbh` Track A (`P-06 §4`).

This single-authority table assigns ownership across the ecosystem:

| Scope | Owner | Responsibility |
| :--- | :--- | :--- |
| Graph projection, `Lane::Review`, Cedar policy | `Tantrh/sharbh` (`srxd`, `srx-policy`) | Emit read-only `XrSceneDeltaV1`, enforce `inv-4` and `inv-8`, keep zero built-in 3D canvas (`P-06 §4`). |
| IPC DTOs, text scrub, `SealedSafety`, APCA/CVD rules | `Tantrh/prangri` (`pn-seam`, `pn-core::morph`) | Define `xr_peer_v1` schema, call `sanitize_lane_b_text`, enforce `F0`–`F4` degradation and color contrast. |
| Stereo rendering, eye tracking, OS XR host SDKs | External peer (`OpenXR`, `visionOS`, `WebXR`) | Render `XrSceneDeltaV1` out-of-process; submit stage-only `XrIntentProposalV1` over framed IPC. |

---

## The Problem

Ambient spatial tools create three concrete risks for an agentic development environment:

1. **Core ADE bloat:** An embedded 3D scene graph increases binary size, idle RAM, and GPU driver attack surface for users who never wear headsets.
2. **Voice and gaze spoofing:** Unverified headset voice commands or stray gestures can trigger destructive refactors without explicit human confirmation.
3. **Untrusted spatial labels:** Raw telemetry, file paths, or agent names can carry ANSI escapes, BiDi overrides, or low-contrast colors that mislead reviewers in 3D space.

`xr_peer_v1` addresses these risks by confining XR rendering to an external peer process and routing every action through typed, sanitized, policy-gated IPC.

---

## Goals

* Keep zero built-in 3D canvas or XR SDK crates inside `Sharbh` Track A (`P-06 §4`) and default `pn-seam` / `pn-ffi`.
* Negotiate `"xr_peer_v1"` inside `EXT_TAG_CAP_EXT_V2` (`0x0009`) and spend `0` primary `CapFlags` bits.
* Bound every `XrSceneDeltaV1` frame to `<= 256` visible nodes and `<= 64 KiB` serialized bytes.
* Scrub every label field through `pn_seam::sanitize_lane_b_text` (`PN-ASSURE-01`) before transmission to any XR peer.
* Restrict voice and gesture output to `XrIntentProposalV1` with `mode = "stage"` (`inv-4-voice-only-mutation`).
* Require biometric step-up (`inv-8-peer-biometric-required`) in `Sharbh` before any staged proposal dispatches or promotes.
* Degrade spatial scenes deterministically across `F0`–`F4` tiers and enforce `SealedSafety` on anomaly alerts.

## Non-Goals

* Do not embed OpenXR, VisionKit, WebXR, or Vulkan/Metal 3D scene engines inside `Sharbh` Track A or default `pn-ffi`.
* Do not spend primary `CapFlags` bits on XR negotiation.
* Do not stream raw desktop framebuffers across `xr_peer_v1`.
* Do not let voice-only input execute confirm-mode, destructive, or force-push actions.
* Do not treat headset proximity or gaze dwell as trust elevation or biometric proof.
* Do not bypass `pn-core::morph` APCA contrast or Machado CVD rules inside spatial status badges.

## Open Questions

* **`OQ-XR-1` (First external host target):** Should the first reference `srx-xr-peer` binary target desktop `OpenXR`, `visionOS`, or `WebXR` after `Gfx-M2`?
* **`OQ-XR-2` (Resolved — Spatial coordinate scale):** `XrSceneDeltaV1` encodes node coordinates in `Q16.16` signed fixed-point meters bounded to `[-16, +16]` m (`MAX_XR_COORD_Q16` in `crates/pn-seam/src/xr.rs`).
* **`OQ-XR-3` (Thermal cadence fallback):** When a headset drops to `F0`/`F1`, should `srx-xr-peer` render flat 2D pinned panels or pause delta updates?

---

## Critical User Journeys (CUJs)

### CUJ 1: Read-Only Spatial Architecture Walk

* **Given:** A developer launches an external `xr_peer_v1` client paired to `Sharbh` `srxd`.
* **When:** The peer requests a service-hotspot view for the active repository.
* **Then:** `srxd` sends one `XrSceneDeltaV1` frame (`<= 256` nodes, `<= 64 KiB`) with `sanitize_lane_b_text` labels and `0x0008` taint badges.

### CUJ 2: Voice-Initiated Staged Proposal

* **Given:** The developer points at a hotspot node and says `"survive 10x traffic"`.
* **When:** The XR peer emits `XrIntentProposalV1` with `mode = "stage"`.
* **Then:** `Sharbh` queues the proposal in `Lane::Review` and refuses direct execution under `inv-4-voice-only-mutation`.

### CUJ 3: Biometric-Gated Promotion

* **Given:** A staged `XrIntentProposalV1` waits in `Lane::Review`.
* **When:** The developer requests promotion from the XR peer.
* **Then:** `Sharbh` rejects the request until a human completes biometric step-up (`inv-8-peer-biometric-required`) on a trusted authenticator.

---

## Technical Plan (Architecture)

```mermaid
flowchart LR
    SRXD["Sharbh srxd (Read-Only Graph)"]
    SEAM["Prangri pn-seam (xr_peer_v1 DTOs + Scrub)"]
    MORPH["pn-core::morph (SealedSafety + APCA/CVD)"]
    PEER["External XR Peer (OpenXR / visionOS / WebXR)"]
    GATE["Sharbh Policy Gate (inv-4 + inv-8)"]
    REV["Lane::Review (Human Approval)"]
    SRXD -->|"XrSceneDeltaV1 <= 64 KiB"| SEAM
    MORPH -->|"F0-F4 Tier + Contrast"| SEAM
    SEAM -->|"Sanitized Framed IPC"| PEER
    PEER -->|"XrIntentProposalV1 (stage)"| GATE
    GATE -->|"Stage Only"| REV
```

### 1. Capability Negotiation and Framed IPC

* Advertise token `"xr_peer_v1"` in `EXT_TAG_CAP_EXT_V2` (`0x0009`). Spend `0` primary `CapFlags` bits.
* Carry frames over local loopback or authenticated peer transport with a `64 KiB` hard ceiling.
* Drop unknown opcodes, oversized frames, and malformed fields fail-closed without panics.
* Keep `pn-seam` zero-dependency and `#![forbid(unsafe_code)]`.

### 2. Read-Only Scene Projection and Label Sanitization

* Cap each `XrSceneDeltaV1` snapshot at `256` visible nodes and `512` directed edges.
* Require both endpoints of each edge to identify nodes in the same snapshot.
* Reject missing endpoints with `XrError::InvalidNodeId` during encoding and decoding.
* Pass every node title, metric label, and error token through `pn_seam::sanitize_lane_b_text`.
* Strip ANSI escapes, C0 controls, BiDi overrides (`UAX #9`), and Unicode Tag characters (`PN-ASSURE-01`).
* Attach `0x0008` taint indicators to untrusted external telemetry nodes (`PN-ASSURE-02`).
* Validate status badge colors against APCA contrast and Machado CVD matrices from `pn-core::morph`.

### 3. Voice and Gesture Mutation Firewall

* Accept only `mode = "stage"` inside `XrIntentProposalV1` from any XR peer.
* Reject `mode = "confirm"`, `mode = "apply"`, or destructive opcodes under `inv-4-voice-only-mutation`.
* Require explicit `inv-8-peer-biometric-required` step-up before `Sharbh` promotes or dispatches any staged proposal.
* Treat headset proximity, gaze dwell, and voice recognition as untrusted UI hints with zero trust elevation.

### 4. Post-`Gfx-M2` Rendering and Thermal Degradation

* Gate external `srx-xr-peer` client work behind `Gfx-M2` ([ADR-0018](../adr/0018-graphics.md)).
* Map thermal and battery budgets to `pn-core::morph` tiers `F0`–`F4`.
* Force flat, opaque, high-contrast panels whenever `SealedSafety` activates or `F0`/`F1` thermal limits trigger.
* Keep OS XR SDK crates completely outside `Tantrh/prangri` default runtime builds and `Tantrh/sharbh` Track A.

---

## Alternatives Considered

### Alternative A: Embed a 3D Canvas Inside `Sharbh` `srx-ui`

* **Pros:** Zero IPC hop between graph state and stereo view.
* **Cons:** Violates `P-06 §4`, adds heavy GPU/XR dependencies to Track A, and increases idle memory for non-XR users.
* **Decision (`P-06 §4` / `ADR-0018`):** Quarantine XR rendering in an out-of-process peer over `"xr_peer_v1"`.

### Alternative B: Permit Direct Voice-Triggered Mutations From XR

* **Pros:** Shorter path from spoken command to applied patch.
* **Cons:** Breaks `inv-4-voice-only-mutation` and `inv-8-peer-biometric-required`; enables spoofed audio and stray gesture mutations.
* **Decision (`inv-4` / `inv-8`):** Restrict `XrIntentProposalV1` to `mode = "stage"` inside `Lane::Review`.

### Alternative C: Stream Raw Desktop Framebuffers Instead of `XrSceneDeltaV1`

* **Pros:** Reuses 2D desktop pixels without typed graph DTOs.
* **Cons:** Exceeds `64 KiB` frame budgets, blocks `sanitize_lane_b_text` label guards, and loses `0x0008` taint metadata.
* **Decision (`PN-ASSURE-01..02`):** Send bounded, typed `XrSceneDeltaV1` deltas with sanitized text fields.

---

## Strategic Analysis Frameworks

### 1. SWOT Analysis

* **Strengths:** Reuses `pn-seam::sanitize_lane_b_text`, `pn-core::morph` `SealedSafety`, and `Sharbh` `inv-4`/`inv-8` rules with zero Track A bloat.
* **Weaknesses:** Depends on post-`Gfx-M2` external XR host SDKs that are not yet built or profiled on target headsets.
* **Opportunities:** Supports spatial architecture review across `OpenXR`, `visionOS`, and `WebXR` behind one narrow IPC contract.
* **Threats:** Headset OS API churn, motion-sickness frame drops under thermal throttling, or spoofed spatial overlays.

### 2. STRIDE Threat Model

| Threat | Surface | Mitigation |
| :--- | :--- | :--- |
| **Spoofing** | Rogue local process claims `"xr_peer_v1"`. | Authenticated peer handshake plus `inv-8-peer-biometric-required`. |
| **Tampering** | BiDi or ANSI escape inside node label. | `pn_seam::sanitize_lane_b_text` (`PN-ASSURE-01`, `UAX #9`). |
| **Repudiation** | Disputed voice command origin. | `XrIntentProposalV1` queues strictly in `Lane::Review` with audit trail. |
| **Disclosure** | Oversized or secret graph dump to headset. | `<= 256` node / `<= 64 KiB` caps; zero secret payloads in `XrSceneDeltaV1`. |
| **DoS** | Flood of XR scene updates or proposals. | Bounded `IntentQueue` and `64 KiB` frame drop rules. |
| **EoP** | Voice or gaze bypasses human confirmation. | `inv-4-voice-only-mutation` and `mode = "stage"` firewall. |

### 3. Competitive Positioning and TCO

* **Differentiation:** Typical XR coding experiments embed full game engines inside the IDE. `xr_peer_v1` keeps the core ADE lean and ships a bounded, policy-verified protocol any external XR client can consume.
* **TCO impact:** Zero XR SDK maintenance inside Track A and zero GPU driver cost for headless, CLI, TUI, and laptop users.

### 4. Jobs-to-be-Done, Personas, and Switching Costs

* **Systems architect:** Walks service dependencies in 3D, identifies latency hotspots, and stages targeted change requests without leaving review gates.
* **Security reviewer:** Verifies that voice commands cannot apply unreviewed patches and that untrusted labels carry `0x0008` taint badges.
* **Switching costs:** Developers disable `"xr_peer_v1"` at zero cost because 2D desktop, TUI, web, and CLI workflows stay authoritative.

### 5. Failure-Mode and Effects Analysis (FMEA)

| Failure Mode | Severity | Mitigation |
| :--- | :--- | :--- |
| Voice command attempts direct apply | Critical | `inv-4-voice-only-mutation` rejects non-`"stage"` mode fail-closed. |
| Unsanitized BiDi/ANSI label misleads reviewer | High | `sanitize_lane_b_text` runs on every `XrSceneDeltaV1` text field. |
| Thermal drop breaks stereo frame rate | Medium | `F0`–`F4` degradation falls back to flat 2D `SealedSafety` panels. |
| Peer disconnect during proposal submit | Low | `Lane::Review` drops partial frames; repository state stays unchanged. |

### 6. Go-to-Market (GTM) Strategy

* Keep `xr_peer_v1` quarantined as a Draft RFC until `Gfx-M2` closes.
* Validate typed DTOs and negative tests inside `pn-seam` before shipping any external `srx-xr-peer` binary.
* Publish an open protocol spec so third-party `OpenXR`, `visionOS`, and `WebXR` clients connect with zero Track A patches.

---

## Research Evidence Base

| Paper | Relation | Grounding in This RFC |
| :--- | :--- | :--- |
| [`10.1145/108844.108874`](https://doi.org/10.1145/108844.108874) | `adopt` | *The Information Visualizer* grounds bounded 3D graph focus-plus-context layouts (`<= 256` nodes). |
| [`10.1109/MC.1983.1654471`](https://doi.org/10.1109/MC.1983.1654471) | `adopt` | *Direct Manipulation* informs point-and-stage spatial hotspot selection inside `CUJ 2`. |
| [`10.1109/PROC.1975.9939`](https://doi.org/10.1109/PROC.1975.9939) | `adopt` | *Protection of Information* backs default-deny `mode = "stage"` and `inv-4`/`inv-8` mediation. |
| [`10.1145/361598.361623`](https://doi.org/10.1145/361598.361623) | `adopt` | Parnas modularity backs isolating OS XR SDKs behind the `pn-seam` IPC boundary. |
| [`10.1109/TVCG.2009.113`](https://doi.org/10.1109/TVCG.2009.113) | `adopt` | Machado CVD simulation validates color-safe spatial status badges under `pn-core::morph`. |
| [`UAX #9`](https://unicode.org/reports/tr9/) | `threat` | Unicode Bidirectional Algorithm grounds BiDi override rejection in `sanitize_lane_b_text`. |

---

## Detailed Implementation Plan

### Target Files (Post-`Gfx-M2`, `Tantrh/prangri` Only)

1. `crates/pn-seam/src/xr.rs` (`Create`): Define `XrSceneDeltaV1`, `XrIntentProposalV1`, `MAX_XR_NODES = 256`, `MAX_XR_FRAME_BYTES = 65_536`, strict codec, and `sanitize_lane_b_text` enforcement.
2. `crates/pn-seam/src/lib.rs` (`Modify`): Export `pub mod xr;` and public DTO symbols without adding external crates.
3. `crates/pn-seam/tests/xr_peer_v1.rs` (`Create`): Test round-trip encoding, `> 256` node rejection, `> 64 KiB` frame rejection, BiDi/ANSI label scrub, and non-`"stage"` proposal rejection.
4. `adr/0019-xr.md` (`Create` — post-review): Record accepted `xr_peer_v1` wire contract after `OQ-XR-1..3` close.
5. External `srx-xr-peer` binary (`Post-Gfx-M2`, out-of-process): Implement chosen host SDK (`OpenXR`, `visionOS`, or `WebXR`) outside Track A and default `pn-ffi`.

### Verification Plan

* Run `cargo test -p pn-seam --test xr_peer_v1`.
* Run `cargo xtask docs check`.
* Run `cargo xtask plan check`.
* Run `cargo xtask agents check`.
* Run `cargo xtask gates check`.
* Run `cargo xtask changelog check`.
* Run `cargo xtask site check`.
