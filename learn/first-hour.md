# Prangri First-Hour Desktop Preview Quickstart

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Canon
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-30
* **References:** [Learn Index](./README.md) | [ADR-0016](../adr/0016-desktop-preview.md) | [Usability Brief](../design/usability.md) | [Cookbook: pn-kit](./cookbook-pn-kit.md) | [Troubleshooting](./troubleshooting.md)

Use this guide to open a live Prangri window in your first hour. It follows the `v0.1.0-alpha.N` desktop preview contract in [ADR-0016](../adr/0016-desktop-preview.md).

The public crate is not live. `VERSION` is `0.0.1`, so you build from source. The steps below run on macOS, Linux, and Windows.

## 1. What You Get

* One live desktop window titled `Prangri Hello`.
* One visible `ButtonBar` labeled `Hello`.
* One local receipt file, `./pn-first-hour.json`, with schema `pn.first-hour.v1`.
* Zero third-party telemetry. The receipt stays on your disk.

## 2. Install Prerequisites

Install stable Rust `1.92.0` or later with `rustup`. Then check the version:

```bash
rustc --version
```

Install the operating system packages for your host:

| Host | Packages |
| :--- | :--- |
| macOS | Xcode Command Line Tools (`xcode-select --install`). |
| Windows | Visual Studio Build Tools with the "Desktop development with C++" workload. |
| Linux (Debian, Ubuntu) | The `apt-get` command below. |

```bash
sudo apt-get install -y --no-install-recommends libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-dev libxcb1-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libfontconfig1-dev pkg-config
```

The Linux package list matches the `pn-ffi-desktop-host` CI job in `.github/workflows/ci.yml`.

## 3. Clone the Repository

```bash
git clone https://github.com/Tantrh/prangri.git
cd prangri
```

Run every command below from the repository root. The commands are the same in `bash`, `zsh`, and PowerShell.

## 4. Run the Hello-World Window

```bash
cargo run --manifest-path crates/pn-kit/Cargo.toml --features window --example hello_world -- --receipt ./pn-first-hour.json
```

A window titled `Prangri Hello` opens. Click `Hello`, then close the window. The program writes `./pn-first-hour.json`.

The example uses only `pn_kit` imports. Read the source in `crates/pn-kit/examples/hello_world.rs`.

Add `--auto-close-ms 3000` to close the window after `3` seconds. Use this option in scripts.

If you omit `--features window`, Cargo stops with this message:

```text
error: target `hello_world` in package `pn-kit` requires the features: `window`
```

Add `--features window` to repair the command.

## 5. Read the Receipt

Open `./pn-first-hour.json`. A good run on Apple silicon macOS looks like this:

```json
{
  "schema": "pn.first-hour.v1",
  "status": "ok",
  "version": "0.0.1",
  "os": "macOS",
  "arch": "aarch64",
  "artifact": "pn-kit",
  "surface": "desktop",
  "backend": "pn-desktop",
  "input": "none",
  "frame_digest": "0xea7b5f7a0923d5ed",
  "error_class": null,
  "error_code": null
}
```

* `status` is `ok` only after a live window, a visible widget, and a frame digest.
* `input` records `pointer` or `ascii` after you click or type. An auto-close run records `none`.
* `frame_digest` is the FNV-1a 64-bit digest of the first presented frame. The value changes with OS, scale, and fonts.
* `error_class` names one fail-closed class when `status` is `fail`. See [design/usability.md](../design/usability.md) for the five classes.

## 6. Run the Packaged `pn-gui` Binary

`pn-gui` is the labeled follow-up to the hello-world. It uses `pn-desktop` and writes the same receipt schema with `"artifact": "pn-gui"`.

```bash
cargo run --manifest-path crates/pn-desktop/Cargo.toml --bin pn-gui -- --version
cargo run --manifest-path crates/pn-desktop/Cargo.toml --bin pn-gui -- --receipt ./pn-first-hour.json
```

## 7. Run the Headless Smoke Check

Use the headless smoke check in CI or on a host without a display:

```bash
cargo run --manifest-path crates/pn-kit/Cargo.toml --features window --example hello_world -- --headless-smoke --receipt ./pn-first-hour-smoke.json
```

The smoke check tests click routing and ASCII keys without a window. It always records `"status": "fail"`, `"error_class": "missing_display"`, and `"error_code": "PN_HEADLESS_NO_LIVE_WINDOW"`. This is correct behavior. Headless smoke can never mark a first hour as `ok`.

## 8. Known Limitations

These limitations apply to the `v0.1.0-alpha.N` desktop preview per [ADR-0016](../adr/0016-desktop-preview.md) decision 8.

| Limitation | Label | Detail |
| :--- | :--- | :--- |
| Public crate not published | Pending alpha tag | `cargo add pn-kit --features window --vers <alpha>` does not resolve while `VERSION` is `0.0.1`. Build from source. |
| No CJK IME | Later tag | The window accepts pointer clicks and ASCII keys only. OS CJK preedit and composition stay later and labeled. |
| Partial `AccessKit` | Later tag | `pn-desktop` emits an `AccessKit` tree for `17` roles. Full `AccessKit` actions stay later and labeled. |
| Closed `0.x` API | Unstable | Only the closed `0.x` `pn-kit` list in [design/usability.md](../design/usability.md) is public. It can change before `v1.0.0`. |
| Shulni `.sn` core | Experimental | The window runs the Rust oracle crates. `.sn` stays experimental per ADR-0016 decision 3. |
| SBC, web, mobile, and TV | Later tags | The preview covers the desktop surface only. Their budgets stay `Target`. |
| Homebrew and Scoop | Pending alpha tag | Packaged `pn-gui` archives publish with the first `v0.1.0-alpha.N` release only. |
| Performance numbers | `Target` | This guide makes no performance claim. All desktop budgets stay `Target` until a `Measured` run. |

## 9. Next Steps

* Read [Cookbook: pn-kit](./cookbook-pn-kit.md) to export widgets across six surfaces.
* Read [troubleshooting.md](./troubleshooting.md) when a command fails.
* Read [quickstart.md](./quickstart.md) to run the `23`-gate verification suite.
* Delete `./pn-first-hour.json` and `./pn-first-hour-smoke.json` when you finish.
