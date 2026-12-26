# ADR-0007: Zero-RF Air-Gap UI and Zero-BLE Toolkit Boundary

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Accepted
* **Standard:** ASD-STE100 Issue 9
* **Date:** `2026-12-23`
* **Scope:** `pn-*` and `srx-sbc`/`srx-gui` zero-BLE wall, zero-`depot` wall, offline `StranglerSeam` views for Sharbh `ADR-0017` and `ADR-0018`, and `512 MiB` ARM SBC parity.

## Context

Sharbh accepted [ADR-0017 (Zero-RF Air-Gap Operation and Offline Transfer Bundles)](https://github.com/SharbhDev/sharbh/blob/main/adr/0017-airgap.md) and [ADR-0018 (Orthogonal BLE 5 Proximity Mesh)](https://github.com/SharbhDev/sharbh/blob/main/adr/0018-proximity.md).

Under [ADR-0001](./0001-toolkit.md), [ADR-0004](./0004-shulni-evolution.md), and [ADR-0005](./0005-namespace-and-governance.md), Prangri keeps portable `pn-*` logic crates zero-dependency under `#![forbid(unsafe_code)]`, isolates OS leaves inside `#![deny(unsafe_code)]` `pn-ffi`, and communicates with Sharbh hosts through `StranglerSeam` (`srx-kit` `ViewModel` and `UiIntent`).

Linking Bluetooth stacks, `depot` transfer IO, or `srx-pqc-sys` inside the GUI toolkit breaks isolation, triggers macOS TCC Bluetooth dialogs for every user, and pulls prohibited `GPL-2.0+` `libdbus-sys` transitives.

## Decision

1. **Zero-BLE and zero-`depot` toolkit wall:**
   * `pn-*` portable crates, default `pn-ffi`, `srx-sbc`, and `srx-gui` never link `CoreBluetooth`, `WinRT` BLE, `zbus`, `BlueZ`, `libdbus-sys`, `btleplug`, `bluer`, `srx-sys/depot`, or `srx-pqc-sys`.
   * Amendment ([ADR-0013](./0013-desktop-host-and-staged-shulni.md)): opt-in `crates/pn-ffi --features desktop-host` permits pure-safe non-BLE `zbus` strictly behind `wrappers = ["accesskit_unix", "atspi-common", "atspi-proxies"]` for Linux AT-SPI2 (`VER-SURF-06`, with `DBUS_SYSTEM_BUS_ADDRESS` unset in tests). `btleplug`, `bluer`, `libdbus-sys`, `objc2-core-bluetooth`, `srx-pqc-sys`, and system-bus BLE access remain forbidden everywhere.
   * Radio and offline transfer overhead inside the GUI toolkit stays at **`Target: 0 MiB` idle RSS** with zero macOS TCC Bluetooth prompts.
2. **Offline `StranglerSeam` air-gap views (`Sharbh ADR-0017`):**
   * Sharbh hosts emit `AirgapLocal` badge state, `HostRadioAdvisory` (`Clear`, `Active`, `Partial`), Lane B ANSI/BiDi-stripped diff views, and `AirgapExportReceipt` confirmation prompts as semantic `ViewModel` payloads.
   * Both `SRX_GUI_BACKEND=gpui` and Track B `SRX_GUI_BACKEND=srx-sbc` (**`Target: <= 32 MiB` idle `VmRSS`** on `512 MiB` ARM SBCs per `G4`) render offline with zero network calls and zero web font fetches.
3. **Offline `StranglerSeam` proximity views (`Sharbh ADR-0018`):**
   * Sharbh hosts emit the persistent radio badge, TTL countdown, `ForegroundManual` pairing sheet, `0x2A00` hostname exposure warning, controller-power-after-stop disclosure, and `> 256 KiB` fallback hint (`srx bundle export --change <id>`) as semantic `ViewModel` and `UiIntent` payloads.
   * All new `ViewModel` and `UiIntent` fields stay additive-only under `G16` `N-1` decoders so older `srx-sbc` builds ignore unknown fields safely.
4. **SBC host deployment model:**
   * On `512 MiB` Linux ARM SBCs running `srx-sbc`, Track A `srx-proximity` runs out-of-process behind `srxd` via pure-safe `zbus` (`MIT`) to host `BlueZ`. `srx-sbc` only renders host-supplied status.

## Consequences

* Desktop and SBC users see identical air-gap and proximity disclosures across `gpui` and `srx-sbc`.
* Zero Bluetooth, transfer, or PQC crates enter `pn-*` dependency trees or `pn-site check`.
* Sharbh keeps `AirgapLocal` and `ProximityPosture` enforcement centralized in `srxd` and `Cedar`.

## Cross-References

* [ADR Index](./README.md) | [ADR-0001](./0001-toolkit.md) | [ADR-0002](./0002-sbc-architecture.md) | [ADR-0004](./0004-shulni-evolution.md) | [ADR-0005](./0005-namespace-and-governance.md) | [ADR-0013](./0013-desktop-host-and-staged-shulni.md)
* [Sharbh ADR-0017: Air-Gap and Offline Bundles](https://github.com/SharbhDev/sharbh/blob/main/adr/0017-airgap.md)
* [Sharbh ADR-0018: BLE 5 Proximity Mesh](https://github.com/SharbhDev/sharbh/blob/main/adr/0018-proximity.md)
* [Shulni Companion ADR-0006](https://github.com/SharbhDev/shulni/blob/main/adr/0006-airgap-proximity.md)
