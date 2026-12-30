# Prangri Five-Minute Quickstart

* **Author:** Sarvex Jatasra
* **Version:** `0.0.1`
* **Status:** Active Canon
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-26
* **References:** [Learn Index](./README.md) | [CONTRIBUTING.md](../CONTRIBUTING.md) | [ABI Spec](../specs/abi.md) | [Backlog](../plan/README.md)

Use this guide to build, test, and verify **Prangri (`pn`)** locally with stable Rust `1.92.0+`.

## 1. Standalone Pure-Rust Check (No External Tools)

Run the 23-gate pure-Rust suite first. You do not need `srx-flow` or `srx-sn` for this step.

```bash
cargo run --bin srx-gui -- gates --json
cargo run --bin srx-sbc -- workloads --json
cargo test --workspace
cargo run --bin srx-gui -- preview-ppm --out /tmp/preview.ppm
```

Install local Git hooks and check agent projections without external binaries:

```bash
cargo xtask install-hooks
cargo xtask agents check
cargo xtask docs check
```

## 2. Zero-Dependency Probe Harnesses

Run the standalone `wasm32`, TV soak, `W1`–`W5`, and SBC harnesses:

```bash
# Web W5 bundle and failover probe (<= 2.0 MiB gzip, zero wgpu/naga/fonts)
cargo test --manifest-path probes/web/Cargo.toml
cargo build --manifest-path probes/web/Cargo.toml --lib --target wasm32-unknown-unknown --release
WASM_PATH="probes/web/target/wasm32-unknown-unknown/release/pn_web_wasm.wasm"
GZ_BYTES="$(gzip -9 -c "$WASM_PATH" | wc -c | tr -d ' ')"
cargo run --release --manifest-path probes/web/Cargo.toml --bin pn-web-bundle-check -- --wasm "$WASM_PATH" --gzip-bytes "$GZ_BYTES"

# Accelerated 72 h TV soak and headless W1-W5 graduation benchmark
cargo test --manifest-path probes/graduation/Cargo.toml
cargo run --release --manifest-path probes/graduation/Cargo.toml --bin pn-tv-soak -- --ticks 4320 --hours 72
cargo run --release --manifest-path probes/graduation/Cargo.toml --bin pn-w1-w5-bench -- --iters 50

# Headless G14 and G13 SBC probe harnesses
cargo test --manifest-path probes/sbc/Cargo.toml
cargo test --manifest-path crates/pn-ffi/Cargo.toml --features sbc-kms --test sbc_kms_contract
cargo test --manifest-path crates/pn-ffi/Cargo.toml --features sbc-kms --test sbc_input_contract
cargo test --manifest-path crates/pn-ffi/Cargo.toml --features sbc-kms --test sbc_session_contract
cargo test --manifest-path crates/pn-ffi/Cargo.toml --features sbc-kms --test sbc_kiosk_contract
cargo test --manifest-path examples/sbc-kiosk/Cargo.toml
```

### Raspberry Pi Kiosk: 64-bit OS Required

Prangri release archives target `aarch64-unknown-linux-gnu` and `aarch64-unknown-linux-musl` only.
Prangri does not ship a 32-bit `armv7-unknown-linux-gnueabihf` archive.

* Install the 64-bit Raspberry Pi OS (`arm64`) on a Pi Zero 2 W, Pi 3, Pi 4, or Pi 5.
* Do not use the 32-bit Raspberry Pi OS (`armhf`). The `aarch64` binaries do not run on it.
* Check the user space before you install: `dpkg --print-architecture` must print `arm64`.
* The Pi Zero 2 W and the Pi 3 have 64-bit cores. The original Pi Zero and Pi Zero W do not, so Prangri does not support them.

To run the example kiosk on a Pi Zero 2 W, follow [quickstart-sbc.md](./quickstart-sbc.md).

`srx-sbc-kms` is a source-build tool and is not in the release archives.
Build it with `--features sbc-kms`, then start it on the Pi console with one keyboard:

```bash
srx-sbc-kms --run --input /dev/input/event0
```

The run mode blocks in `poll` with no timeout and repaints only on input or flip events.
It exits and restores the console on `SIGTERM` or `SIGINT`.
`--run` stops at start with a nonzero exit when it cannot control the console VT.
From an SSH session, set `SRX_VT_DEVICE=/dev/tty1` to name the Pi console VT.
The `--allow-no-vt` flag skips that check for tests. Keys then also reach the console shell.

Measure `G14` from outside the display process on the Pi:

```bash
sudo SRX_VT_DEVICE=/dev/tty1 srx-sbc-supervise --commit "$(git rev-parse HEAD)"
```

The supervisor starts `srx-sbc-kms --run` on a `uinput` keyboard and waits `60 s` in dormancy.
It samples `/proc/<pid>` and then floods the keyboard at `30 Hz` for `10 s`.
It prints one `pn-measured-evidence/1` record (format: `specs/evidence.md`) on stdout and writes no file.
Only a Raspberry Pi Zero 2 W gets the `Measured` tag.

Measure `G13` on the Pi with a build that has `--features sbc-kms`:

```bash
sudo pn-sbc-g13-soak --require-kms --frames 1000 --evidence-commit "$(git rev-parse HEAD)"
```

The soak counts flip-complete events, missed vblanks, and busy writes for `C8` and `RGB565`.
For `C8`, it programs each theme into `GAMMA_LUT`, reads the blob back, and audits `48` contrast states.
It prints one `G13-HW-KMS-SOAK` record on stdout and the probe report on stderr.

Physical Pi verification stays open in issue `#316`. All Pi metrics stay `Target` until that run records `Measured` evidence.

## 3. Standalone Starter Template (Pure Rust)

Run the pure-Rust starter template under `examples/rust/`:

```bash
cargo test --manifest-path examples/rust/Cargo.toml
cargo run --release --manifest-path examples/rust/Cargo.toml -- --theme dark --cvd-safe --out /tmp/starter.ppm
```

Verify the C11 ABI golden manifest and SPDX 2.3 SBOM:

```bash
cargo xtask abi check
cargo xtask sbom --check --out /tmp/prangri-sbom.spdx.json
```

## 4. Optional: Shulni Wave 2/3 Parity (`SRX_SN_BIN`)

Skip this section unless you edit `.sn` modules or `wave2/`/`wave3/` ABI files.
Set `SRX_SN_BIN` to a pinned `srx-sn` build from [Tantrh/shulni](https://github.com/Tantrh/shulni):

```bash
SRX_SN_BIN=/path/to/srx-sn cargo test --manifest-path crates/pn-ffi/Cargo.toml --features link-wave2,link-wave3
SRX_CORE_BACKEND=dual SRX_SN_BIN=/path/to/srx-sn cargo run --release --manifest-path crates/pn-ffi/Cargo.toml --features link-wave3 --bin pn-wave3-soak -- --iters 500
srx-sn pkg-lock --check examples/shulni/sn.toml
srx-sn pkg-check examples/shulni/sn.toml
srx-sn pkg-emit-wasm --locked --out-dir /tmp/ex_sn/wasm examples/shulni/sn.toml
```

## 5. AI-Assisted Contributors

Canonical agent rules and front-doors live under `.agents/`.
Seven coding-agent runtimes share the same projections (`cargo xtask agents check`).
Grok Build loads project files after folder trust.
Run `grok inspect` to list discovered rules, skills, and hooks.

* Run `/start` ([.agents/doors/start.md](../.agents/doors/start.md)) before editing.
* Run `/land` ([.agents/doors/land.md](../.agents/doors/land.md)) before pushing.
* Commit every change with a DCO 1.1 trailer (`git commit -s`).
* Review every AI-generated diff yourself before you push `HEAD:main`.
* Do not edit generated command files directly; edit `.agents/` and run `cargo xtask agents render`.

## 6. Next Steps

* Follow [cookbook-gates.md](./cookbook-gates.md) for the offline gate and ABI workflow.
* Follow [cookbook-pr.md](./cookbook-pr.md) to land your first signed DCO change on `origin/main` in 15 minutes.
* Check [troubleshooting.md](./troubleshooting.md) for ABI, `REUSE.toml`, DCO, and `SRX_SN_BIN` fixes.
* Label every performance claim `Target` or `Measured (<hardware>, <command>)` (`P-04`).
* Read [design/usability.md](../design/usability.md) for the `v0.1.0-alpha.N` desktop preview contract.
* Follow [first-hour.md](./first-hour.md) to open the desktop preview window and write the first-hour receipt.
* Run the source-build hello-world in [cookbook-pn-kit.md](./cookbook-pn-kit.md) while `VERSION` stays `0.0.1`.
