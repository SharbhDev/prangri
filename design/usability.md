# Prangri Usability and v0.1.0 Scope Brief

* **Author:** Sarvex ☠ Jatasra
* **Date:** 2026-12-29
* **Version:** `0.0.1`
* **Status:** Implemented
* **Standard:** ASD-STE100 Issue 9
* **References:** [Roadmap](./roadmap.md) | [GTM](./gtm.md) | [Journeys](./journeys.md) | [Plan](../plan/README.md) | [ADR-0016](../adr/0016-desktop-preview.md) | [ADR-0003](../adr/0003-shulni-exclusive.md)

## Overview

This brief records a usability review of Prangri against widely adopted software. The author first asked to plan every required item into `v0.1.0`. A seven-lens review rejected that all-in tag. The author then narrowed the tag.

The current working hypothesis is:

Prangri `v0.1.0-alpha.N` is a public unstable Rust desktop toolkit. The primary user is a Rust toolkit author. That author installs public `pn-kit` with the `window` feature, runs one documented hello-world, and sees a live window. Default `cargo add pn-kit` stays headless. Packaged `pn-gui` is the labeled follow-up. The public API is the closed `0.x` `pn-kit` list. Shulni `.sn` stays experimental. Sharbh stays on `gpui`. Physical Pi Zero 2 W `G14`/`G13` moves to a later SBC tag. Native mobile, native tablet, TV GA, standalone GA, `1.0` ABI freeze, and ecosystem launch stay on later tags.

`VERSION` stays `0.0.1` until the repository enables crates.io publishing for the alpha release. The source tree opens the named window. Authors cannot yet install `pn-kit` from crates.io.

## Analysis

### What widely adopted software did in the first hour

Adopted toolkits won the first hour. They did not win on gate count.

| Product | First public cut | First-hour path |
| :--- | :--- | :--- |
| egui / iced / gpui | One Rust API | `cargo add`, then a window |
| Qt | Desktop widgets | Installer, then a documented hello-world |
| Flutter | Mobile first | `flutter create`, then one window |
| LVGL / Slint | Embedded boards | Board example and a framebuffer |
| Prangri today | Contributor oracle | Clone, gate JSON, PPM dump |

The narrowed cut matches the Rust desktop first hour. Source-build hello-world now opens a live window. Public crate install is not live.

### First review pass: all-in `v0.1.0`

Seven lenses rejected the all-in tag. That tag made four users, six native surfaces, dual APIs, `gpui` replacement, GA, and `1.0` freeze into one ship gate. The tree cannot install a public crate or host native mobile apps from `VERSION 0.0.1`.

### Second review pass: narrowed desktop preview

Reviewer status: all seven lenses completed.

Most lenses accept the narrowed cut as a feasible first public unstable toolkit. The zoom-out lens rejects it as the wrong first public product. That lens keeps `v0.1.0` as the SBC hardware wedge and moves the desktop window to `v0.2.0-alpha`.

The author rejected the zoom-out objection and kept the desktop preview as the first public tag.

### Third review pass: named contract

Reviewer status: all seven lenses completed.

The named contract needed a publish topology, a window owner, a closed allowlist, a split host ABI, a receipt schema, and an alpha tag. The author closed those gaps.

### Fourth review pass: closed contract

Reviewer status: all seven lenses completed.

The closed contract is a feasible later preview. It is not yet legal, publishable, or first-hour complete. The author then closed the remaining contract gaps:

1. Split published `pn-desktop` so `pn-kit` `window` does not cycle with `pn-ffi` `kit-driver`.
2. Name one canonical first-hour command.
3. Name the `ButtonBar` pointer-click path.
4. Name `PnWindow` as the desktop window type.
5. Name the hello-world program, publish order, and receipt file.

Canon still forbids the public tag until `VERSION` matches `v0.1.0-alpha.N`. Source-build hello-world implements the named window.

### Disk facts that bound any later plan

* Next ready task is `t-pn02-pi-zero-g14`. That task needs a physical Pi Zero 2 W.
* `pn-kit`, `pn-desktop`, and `pn-ffi` set `publish = false` while `VERSION` is `0.0.1`.
* Default `srx-gui` does not open a window.
* `e-pn11` and `e-pn14` are marked done. ADR-0013 stays Proposed.
* `SUPPORT.md` names the public repository. `VERSION` stays `0.0.1`.
* `pn-ffi --features kit-driver` depends on `pn-kit`. `pn-kit` `window` depends on `pn-desktop`.

## Goals vs. Non-Goals

* **In-Scope Goals:** Rust toolkit author; desktop window; public unstable Rust API; public crate; packaged desktop binary; documented hello-world with a live window; local first-hour receipt; governance rewrite of the first public tag.
* **Out-of-Scope Non-Goals:** SBC HMI hard gate; Sharbh `gpui` replacement; public Shulni `.sn` API; native iOS and tablet shells; web and TV GA; standalone GA; `1.0` ABI freeze; ecosystem launch; physical `G14`/`G13` Measured proof on this tag.

## Closed `0.x` allowlist

Stop glob-exporting `pn_widgets`. Default `pn-kit` exports only this hello-world set:

* Host: `PnKitHost`, `KitSurface`, `KitError`, `KitHandle`
* Theme: `DesignSystem`, `PRANGRI_DARK`, `PRANGRI_LIGHT`
* Display: `Rect`, `WidgetId`, `DisplayOp`, `SrxDisplayList`
* Widgets: `ButtonBar`, `ActionItem`, `TextField`
* Input: `WidgetEvent`, `WidgetAction`, `WidgetKey`, `KeyModifiers`, `PointerButton`

The optional `window` feature adds `PnWindow`. That type opens a window, polls pointer and ASCII events, presents one frame, and closes. Other catalog widgets stay internal until a later tag names them.

Keep these symbols off the public `0.x` list: `WIDGET_CATALOG`, SBC types, web wire types, glyph-atlas internals, theme-pack encode helpers, six-surface driver SPI, and `PN_HOST_ABI_VERSION`.

`SrxDisplayList` stays on the `0.x` list until `v0.3.0`. ADR-0005 already allows that alias until that tag. A later wave may add a `pn-*` alias.

`ActionList` stays internal. Public docs and rustdoc use `ButtonBar`.

## Hello-world contract

Canonical first-hour command:

```bash
cargo add pn-kit --features window --vers <alpha>
```

Bare `cargo add pn-kit` stays headless. It does not select an alpha crate. Authors must never type `desktop-host`.

The hello-world program uses only `pn_kit` imports. It opens `PnWindow` with title `Prangri Hello`. It shows one `ButtonBar` labeled `Hello`. It presents frames until close. It writes `./pn-first-hour.json`.

Required `PnWindow` methods:

* `open` takes a title, width, and height.
* `poll` returns the next `WidgetEvent` or none.
* `present` paints one widget frame.
* `close_requested` reports the close event.
* `write_receipt` writes `./pn-first-hour.json`.

Required widget methods:

* `ButtonBar::new` takes a `WidgetId`, a label, and `ActionItem` values.
* `ButtonBar::handle_event` accepts `WidgetEvent`.
* A pointer click hit-tests, focuses the bar, then sends `PointerDown`.
* `ButtonBar` emits `Activated` on that click.
* `TextField` accepts ASCII keys after focus.

A missing `window` feature must fail with one message that names `window` and the repair command.

## Publish order

Publish implementation crates first. Then publish `pn-desktop`. Then publish `pn-kit`. Authors import only `pn-kit`.

1. `pn-core`
2. `pn-layout`
3. `pn-sbc`
4. `pn-platform`
5. `pn-render`
6. `pn-seam`
7. `pn-web`
8. `pn-widgets`
9. `pn-desktop`
10. `pn-kit`

Keep `pn-ffi`, `pn-diff`, `pn-shell`, `pn-site`, and `pn-xtask` unpublished. `pn-gui` is the packaged binary. It uses `pn-desktop`. Do not publish while `VERSION` is `0.0.1`. First public crate versions must match the alpha tag.

## First-hour receipt

Write one local receipt. Keep third-party telemetry off.

| Field | Meaning |
| :--- | :--- |
| `schema` | `pn.first-hour.v1` |
| `status` | `ok` or `fail` |
| `version` | crate or binary version |
| `os` | macOS, Linux, or Windows |
| `arch` | host architecture |
| `artifact` | `pn-kit` or `pn-gui` |
| `surface` | `desktop` |
| `backend` | `pn-desktop` |
| `input` | `pointer`, `ascii`, or `none` |
| `frame_digest` | FNV-1a 64-bit digest of the first presented frame |
| `error_class` | fail-closed class below |
| `error_code` | stable local code |
| `input_events` | up to `32` pointer and ASCII events with source `os` or `synthetic` |

Fail-closed error classes:

* `missing_toolchain`
* `crate_resolve`
* `missing_display`
* `window_init`
* `input_unhandled`

Each class gets one troubleshooting card. Headless smoke cannot mark `status` as `ok`. First-hour `ok` requires a live window, a visible widget, and a frame digest. Pointer click and ASCII keys stay required for the ship gate. They are not required for first-hour `ok`.

## Alternatives Weighed

* **Rejected by author after first review: all-in `v0.1.0` GA.** Reason: four users, six surfaces, dual APIs, `gpui` swap, and `1.0` freeze cannot ship from `0.0.1`.
* **Rejected by author: Sharbh ADE user as the first public hard gate.** Reason: that gate requires a `gpui` swap the author kept on a later tag.
* **Rejected by author: Shulni-only public API for a Rust author.** Reason: those two choices do not share a first hour.
* **Rejected by author: keep the first public tag as the SBC wedge.** Zoom-out review. The author kept the desktop preview.
* **Rejected by author: GitHub source install without crates.io.** The author chose a public crate plus packaged binary.
* **Rejected by author: crate only, no packaged binary.** The author chose both artifacts.
* **Rejected by author: vendor sibling sources into `pn-kit`.** The author chose published implementation crates.
* **Rejected by author: git or packaged-source install.** The author kept crates.io.
* **Rejected by author: `pn-gui` as the only live window.** The author kept an optional `pn-kit` window feature.
* **Rejected by author: a second public window crate besides `pn-desktop`.** The author kept `pn-kit` plus `pn-gui` plus `pn-desktop`.
* **Rejected by author: `pn-kit` owns the window by default.** The author kept the default facade headless and `#![forbid(unsafe_code)]`.
* **Rejected by author: keep `PN_HOST_ABI_VERSION` on the Rust-author ship gate.** The author split that C ABI off as an internal `pn-ffi` contract.
* **Rejected by author: widen the `0.x` allowlist to the current glob exports.** The author kept the closed hello-world list.
* **Rejected by author: ButtonBar-only hello-world.** The author kept `TextField` and ASCII keys on this tag.
* **Rejected by author: a plain `v0.1.0` tag for the unstable preview.** The author chose `v0.1.0-alpha.N`.
* **Rejected by author: drop `kit-driver` to keep `pn-kit` on published `pn-ffi`.** The author split `pn-desktop`.
* **Rejected by author: remove the `pn-kit` window feature.** The author kept the crate window path.
* **Rejected by author: move the window host into `pn-kit`.** The author kept `unsafe` out of `pn-kit`.
* **Rejected by author: packaged `pn-gui` as the canonical first hour.** The author kept the crate `window` feature as the canonical path.
* **Rejected by author: two equal first-hour paths.** The author named one canonical command.
* **Rejected by author: default `cargo add pn-kit` opens a window.** The author kept the default crate headless.
* **Rejected by author: widget-only or host-only click handling.** The author kept host hit-test plus a `ButtonBar` `PointerDown` arm.
* **Rejected by author: drop pointer click from this tag.** The author kept the named input floor.
* **Rejected by author: publish whole `pn-ffi` for the window feature.** The author chose `pn-desktop`.
* **Rejected by author: make `pn-gui` the desktop library.** The author kept `pn-gui` as the packaged binary.
* **Rejected by author: require click and ASCII for first-hour `ok`.** The author kept those checks on the ship gate.
* **Rejected by author: `pn-gui`-only receipt or stdout-only success.** The author kept a local receipt file from the hello-world.

## Key Decisions and Staging for Next Steps

Closed by the author:

1. Narrow the first public tag to one primary user, one surface, one public API, and a visible hello-world.
2. Primary user: Rust toolkit author.
3. Surface: desktop window.
4. Public API: Rust only. Shulni stays experimental.
5. Install: public crate plus packaged desktop binary.
6. Move physical `G14`/`G13` to a later SBC tag.
7. Keep Sharbh on `gpui`. Keep GA and `1.0` freeze later.
8. Public crate: `pn-kit`. Authors import only `pn-kit`.
9. Packaged window binary: `pn-gui`.
10. OS proof: macOS, Linux, and Windows.
11. Unstable contract: closed `0.x` `pn-kit` API. `1.0` freeze stays on `v1.0.0`.
12. Input floor: visible widget, pointer click, and ASCII keys. CJK IME and full AccessKit actions stay later and labeled.
13. Publish topology: publish sibling crates as implementation crates. `pn-kit` lists crates.io versions. `pn-desktop` publishes. `pn-ffi` stays unpublished.
14. Window owner: `pn-desktop` owns `DesktopHost`. `pn-gui` owns the packaged window. `pn-kit` gets an optional `window` feature that depends on `pn-desktop`. Default `cargo add pn-kit` stays headless. `pn-kit` keeps `#![forbid(unsafe_code)]`.
15. Rust-author contract: closed `0.x` `pn-kit` API only. `PN_HOST_ABI_VERSION` stays an internal `pn-ffi` contract.
16. Closed `0.x` allowlist and first-hour receipt: accept the lists in this brief.
17. Public tag form: `v0.1.0-alpha.N`. Keep `VERSION` at `0.0.1` until the crate, window, and canon wave exist.
18. Cycle break: `pn-kit` `window` depends on `pn-desktop`. `pn-ffi` `kit-driver` may still depend on `pn-kit`. `pn-gui` uses `pn-desktop`.
19. Canonical first hour: `cargo add pn-kit --features window --vers <alpha>`, then the documented hello-world. Packaged `pn-gui` is the labeled follow-up.
20. Pointer-click path: `pn-desktop` hit-tests the click, focuses the widget, then sends `PointerDown`. `ButtonBar` gains a `PointerDown` arm that emits `Activated`.
21. Desktop leaf crate: publish `pn-desktop`. It owns `DesktopHost` and desktop-host deps. `pn-ffi` stays unpublished.
22. First-hour receipt: the hello-world writes `./pn-first-hour.json`. `status: ok` requires a live window, a visible widget, and a frame digest.
23. Window type name: `PnWindow`.
24. Hello-world title: `Prangri Hello`. Widget label: `Hello`.

Implemented on `main`:

* `pn-desktop` window leaf, `LiveWindow`, and `FirstHourReceipt` (`ff81b08d`, `4db3c441`, `10b04e51`).
* `pn-kit --features window` and the closed `0.x` author API (`c4fdc9b2`).
* `hello_world`, packaged `pn-gui`, and `pn.first-hour.v1` receipts (`c037c1c9`).
* `ADR-0016` desktop preview boundary gate (`3a77d6e4`).
* `pn-gui` release packaging in desktop archives, Homebrew, and Scoop (`c7266e28`).

Still open before tagging `v0.1.0-alpha.1`:

1. Bump `VERSION` from `0.0.1` to `0.1.0-alpha.1` and synchronize crate manifests.
2. Enable `publish = true` and publish the ten crates in the documented order.
3. Tag `v0.1.0-alpha.1` and verify the GitHub Release workflow output.

The named contract is closed. Source-build hello-world opens a live window. The public crate and `v0.1.0-alpha.N` tag are not live.
