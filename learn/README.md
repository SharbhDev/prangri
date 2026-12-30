# Prangri Learning Hub

* **Author:** Sarvex Jatasra
* **Version:** `0.0.1`
* **Status:** Active Canon
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-26
* **References:** [Overview](../README.md) | [CONTRIBUTING.md](../CONTRIBUTING.md) | [AGENTS.md](../AGENTS.md) | [Roadmap](../design/roadmap.md)

Start with **Prangri (`pn`)** in five minutes.
Every command below runs locally with stable Rust `1.92.0+` and zero external tool downloads.

## Three Entry Doors

| Door | Purpose | Action |
| :--- | :--- | :--- |
| **1. First Run** | Run the 23-gate pure-Rust suite locally. | Follow [quickstart.md](./quickstart.md) or run `/onboard` ([.agents/doors/onboard.md](../.agents/doors/onboard.md)). |
| **2. Practice** | Run offline `rustc_test` katas in `.srx/learn-scratch/` (not an OS sandbox). | Run `cargo xtask learn list` ([katas.yaml](./katas.yaml)). |
| **3. Start Work** | Open a detached worktree and check hooks. | Run `/start` ([.agents/doors/start.md](../.agents/doors/start.md)). |
| **4. Land Work** | Verify changes, add a DCO 1.1 trailer, rebase, and push. | Run `/land` ([.agents/doors/land.md](../.agents/doors/land.md)). |

## Key Terms

* **Vyuha:** Four sibling repositories under `Tantrh`: `sharbh` (ADE), `shulni` (language), `prangri` (UI toolkit), and `mandrh` (OS substrate).
* **Trika:** Three sibling repositories under `Tantrh`: `sharbh` (ADE), `shulni` (language), and `prangri` (UI toolkit).
* **Shulni (`.sn`):** Systems and UI language that compiles to strict ISO C11 and WebAssembly.
* **`StranglerSeam`:** Stable trait and ABI boundary between a host ADE and the Prangri UI core.
* **Safety Capsule:** High-contrast, non-occludable prompt for high-risk actions across 44 theme and CVD states.
* **DCO 1.1:** Developer Certificate of Origin trailer (`Signed-off-by: Name <email>`) added by `git commit -s`.

## Role-Based Guides

| Guide | Audience | Focus |
| :--- | :--- | :--- |
| [first-hour.md](./first-hour.md) | Rust toolkit authors | Open the `v0.1.0-alpha.N` desktop preview window, write `./pn-first-hour.json`, and read the known limits. |
| [quickstart.md](./quickstart.md) | First-time contributors | Standalone `srx-gui gates`, probe harnesses, optional `SRX_SN_BIN` checks, and AI rules. |
| [cookbook-gates.md](./cookbook-gates.md) | First-time contributors | Run 23 live gates, SBC workloads, ABI check, and docs check offline. |
| [cookbook-abi.md](./cookbook-abi.md) | Toolkit and ABI engineers | Verify `.srx/abi-golden.yaml`, run `pn-ffi` tests, and check all ten katas. |
| [cookbook-pn-kit.md](./cookbook-pn-kit.md) | Host and Sharbh integrators | Export `pn-kit` widgets across six surfaces, compile `ThemePackV1`, and verify Slice C offline. |
| [cookbook-morph.md](./cookbook-morph.md) | UI and fidelity engineers | Validate gates, morph probes, docs checks, and all ten katas offline. |
| [cookbook-sbc.md](./cookbook-sbc.md) | Embedded and web engineers | Verify ABI stability, SPDX SBOM, katas, and static portal outputs. |
| [quickstart-sbc.md](./quickstart-sbc.md) | Raspberry Pi kiosk builders | Pi Zero 2 W image, KMS overlay, groups without root, device configuration, and the example kiosk. Not verified on hardware. |
| [cookbook-pr.md](./cookbook-pr.md) | First-time contributors | Install hooks, verify ABI and katas, and land a signed DCO change on `origin/main`. |
| [troubleshooting.md](./troubleshooting.md) | All contributors | Four-part cards for ABI drift, `REUSE.toml`, DCO hooks, and `SRX_SN_BIN`. |
| [intern.md](./intern.md) | New contributors | Detached worktree setup, `cargo xtask install-hooks`, first checks, and DCO commits. |
| [developer.md](./developer.md) | Toolkit and ABI engineers | Ten pure-Rust oracle crates, `StranglerSeam`, Wave 2/3 `.sn` parity, and `pn-site`. |
| [architect.md](./architect.md) | Systems architects | `ADR-0001`–`ADR-0016`, `P-01`–`P-10` precedence, `SRX_ABI_VERSION`, and `pn-ffi`. |
| [manager.md](./manager.md) | Engineering and product leads | `plan/` DAG governance, `DEFERRED.md`, `Target` vs. `Measured` rules, and licensing. |

## Vyuha Learning Portals

* **Sharbh ADE (`sr` / `srx`):** [sharbh.dev/learn/](https://sharbh.dev/learn/) · [Tantrh/sharbh](https://github.com/Tantrh/sharbh)
* **Shulni Language (`sn` / `.sn`):** [shulni.dev/learn/](https://shulni.dev/learn/) · [Tantrh/shulni](https://github.com/Tantrh/shulni)
* **Mandrh Substrate (`mn`):** [mandrh.dev/learn/](https://mandrh.dev/learn/) · [Tantrh/mandrh](https://github.com/Tantrh/mandrh)
* **Contributing Policy:** [CONTRIBUTING.md](../CONTRIBUTING.md)
