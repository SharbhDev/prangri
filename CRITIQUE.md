# Prangri Industry Critique

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Active Review Record
* **Standard:** ASD-STE100 Issue 9
* **Date:** 2026-12-28
* **Basis:** `origin/main` `3a4bf03`, `VERSION` `0.0.1`
* **References:** [README](./README.md) | [DEFERRED.md](./DEFERRED.md) | [Gates Ledger](./.srx/gates.yaml) | [Plan Backlog](./plan/README.md) | [ADR-0013](./adr/0013-desktop-host-and-staged-shulni.md)

This file records a skeptical industry critique of Prangri. The review used the tree, gates, plan DAG, and README claims at commit `3a4bf03` on 28 Dec 2026. Hardware numbers are absent because the repository had not measured them.

## Verdict

**Verdict: CONCERN.**

Prangri has real engineering structure. The public product story exceeds the shipped product. After seven days and `700` commits, the tree is still a verification scaffold. The tree also holds a marketing site, a game arcade, and a Shulni migration. That migration has not retired the Rust oracle.

A buyer would keep the oracle, the seam, and the deferred register. A buyer would not staff this tree, buy this tree, or let Sharbh bet Track A on it until the six demands below close.

## Snapshot at `3a4bf03`

| Metric | Value |
| :--- | :--- |
| Commits in 7 days | `700` |
| Measured hardware `G14`/`G13` | `0` |
| Plan tasks marked in progress | `9` |
| Version | `0.0.1` |
| Live CPU gates in the ledger | `23` |

## Where the code went

Line counts below come from `origin/main` `3a4bf03`. The ten oracle crates are real. Site, FFI, and play engines together exceed those ten crates.

| Surface | Lines |
| :--- | ---: |
| Ten oracle crates | `56891` |
| `pn-site` generator | `39332` |
| `pn-ffi` leaf | `28229` |
| Arcade, island, and flagship | `24439` |
| `pn-xtask` | `11722` |
| Shulni `.sn` Wave 2 and Wave 3 | `11889` |

The Shulni count is `.sn` only: `2875` Wave 2 lines and `9014` Wave 3 lines.

## Commit velocity, 21–28 Dec 2026

| Day | Commits |
| :--- | ---: |
| 21 | `20` |
| 22 | `25` |
| 23 | `96` |
| 24 | `99` |
| 25 | `86` |
| 26 | `205` |
| 27 | `107` |
| 28 | `62` |

The peak day was `205` commits on 26 Dec. That rate is agent throughput. That rate is not a reviewable engineering cadence.

## Claim versus evidence

| Public claim | What the tree did at `3a4bf03` | Severity |
| :--- | :--- | :--- |
| Shulni-exclusive UI runtime (`ADR-0003`) | Default path is the Rust oracle. `srx-gui gates` does not need `srx-sn`. The compiler lives in another repo. | High |
| Any-screen GUI toolkit | Default `srx-gui` is a PPM and gates CLI. Windowed `DesktopHost` is an opt-in `pn-ffi` spike. `ADR-0013` is still Proposed. | High |
| `G14` / `512 MiB` SBC wedge | `G14-sbc-workloads` detail string is `Target`, simulated `W1`–`W4`. Physical Pi Zero 2 W is still a roadmap gate. | High |
| `22` or `23` live gates | Ledger lists `23` IDs. README badge, Quick Start, and architecture SVG still said `22`. Preview fixture still printed `22/22`. | Medium |
| `48`-state WCAG/CVD lock | README said `48`. Gate ID and `.srx/gates.yaml` still said `G13-theme-44-state` and `44` quantized states. | Medium |
| `0 B JS` primary pages | Verifier requires exactly one `assets/prefs.js`, gzip cap `1024 B`. README also admits `prefs.js`. | Medium |
| One authoritative implementation (`P-06`) | Full Rust crates remain. Retirement plan keeps `DESKTOP_ARENA` Rust-authoritative. Migration tasks were still in progress. | High |
| `W1` idle `<= 180 MiB` PSS, `0 Hz`, `90 s` | `W1` gate builds a `640x360` workbench, settles `10000 ms` of simulated time, and checks `idle_timers == 0`. | High |

## Findings a buyer would fail

### No product surface

A GUI toolkit that cannot open a window by default is a research kernel. `srx-gui` help lists `gates`, `showcase`, `morph-probe`, `bench-compositor`, `dump-state`, `replay`, `preview-ppm`, `diff-ppm`, and `swatch-sheet`. `DesktopHost` can open a window only through `crates/pn-ffi --features desktop-host`. Epic `e-pn11` is marked done. [ADR-0013](./adr/0013-desktop-host-and-staged-shulni.md) is still Proposed. Sharbh Track A still ships on `gpui 0.3.x`.

Evidence: `crates/pn-shell/src/bin/srx-gui.rs`, `adr/0013`, plan epic `e-pn11`.

### Gates prove the harness, not the budget

Twenty-three CPU gates are useful unit and pixel contracts. They do not measure desktop PSS, `120 Hz` typing latency, browser gzip, or Pi Zero RSS. `G14` says so in its own detail string: `Target, simulated W1-W4; physical Pi Zero 2 W tracked under G14-HW-PI-ZERO`. [DEFERRED.md](./DEFERRED.md) is the honest document. The README trust strip still sells Pure-CPU Oracle Verified as if that were the product.

Evidence: `crates/pn-shell/src/gates.rs` `W1` and `G14`, `DEFERRED.md` `PN-DEF-001`, `PN-DEF-002`, `PN-DEF-006`, `PN-DEF-007`, and `PN-DEF-008`.

### Shulni migration has not retired anything

Wave 2 holds `2875` `.sn` lines. Wave 3 holds `9014`. The Rust oracle holds `56891`. Dual-run soak numbers on a MacBook prove ABI parity for bounded slabs. They do not make Shulni the runtime. [design/wave3-oracle-retirement.md](./design/wave3-oracle-retirement.md) still lists deletion as a future wave. That plan keeps display list, morph, font, and `50k`-line editor paths in Rust.

Evidence: `wave2/`, `wave3/`, `crates/pn-*`, `rollback.rs` `RuntimeBackend` default path, retirement plan section 2.

## Scope that would get a toolkit lead fired

| Surface | Scale | Why it hurts |
| :--- | :--- | :--- |
| Arcade, flagship, and island | `24439` Rust lines; README cites a `56`-game Vyuha directory | A `0.0.1` GUI repo that ships PBR billiards and light-cycles is a studio demo reel. |
| `pn-site` | `39332` lines, larger than `pn-core` + `pn-render` + `pn-sbc` | The website generator outweighs core rendering. Governance became the product. |
| Dossiers | `29` entries, including Hashbrown, a React/Angular AI chat kit | The catalog left GUI toolkits and started collecting adjacent fashion. |
| `third_party` forks | `12` Tantrh forks: `gpui`, `iced`, `floem`, `dioxus`, `blitz`, and others | Clean-room study does not require twelve rival trees as submodules. |
| Investor surface | `/investors` `301` to `tantrh.com`; `pitch-v0.0.1-r5` linked from README | Pre-revenue pages sit on a toolkit that has not measured its first hardware gate. |

## Plan DAG at review time

At `3a4bf03`, `plan/README.md` reported `13` epics, `33` tasks, `24` done, `9` in progress, `0` todo, and Next Ready Task: none. The nine in-progress tasks included physical Pi Zero `G14`, KMS soak, and Wave 3 migration. They also included browser bundle, `72 h` TV soak, `gpui` beat-gates, standalone GTM, and `v1.0` ABI freeze. ABI freeze cannot be in progress while the hardware wedge is unmeasured. Marking every remaining task in progress hides the fact that nothing is ready.

## Honesty failures inside an honesty culture

### Docs that disagreed with themselves

README badge: `22` gates. README body: `23` gates. `CHANGELOG.md` still described the `20`-gate suite dated 23 Dec. `learn/quickstart.md` still said `22`. `G13` ledger: `44` states. README: `48` states. Trust-strip ADR count said `12` ADRs (`0001`–`0011`) while `adr/` held `0001`–`0014`.

### Governance that does not match the log

`MAINTAINERS.md` lists one person. `git shortlog` on `origin/main` showed `551` commits from Sarvex Jatasra, `138` from Krishna Bairagi, and `10` from Rishav Kumar. A lead-maintainer file that omits the second author is a process smell.

## What is actually good

A veteran would still keep several parts. The ten oracle crates compile with zero Cargo deps and `forbid(unsafe_code)`. Clipboard quarantine and Band 2 capsule rules are the right hostile-input instincts. Flat-slab C11 ABI with tracked headers is a sane FFI shape. `DEFERRED.md` and `Target` versus `Measured` labels exist, even when the README outruns them. Apache-2.0 with a closed SPDX allowlist is the correct license posture against Slint and Qt. The failure is priority, claim control, and shipping. The failure is not the absence of engineering taste.

## What this review demands

| Order | Demand | Exit proof |
| :--- | :--- | :--- |
| 1 | Freeze arcade, flagship, dossier expansion, and investor pages. | No new `/play` titles until a `G14` hardware receipt exists. |
| 2 | Make one default binary open one window on one OS and type. | A human can edit a file without reading `ADR-0013`. |
| 3 | Measure Pi Zero 2 W `G14` and one KMS soak, or stop saying SBC wedge. | Delete `DEFERRED.md` `PN-DEF-001` and `PN-DEF-002` with named hardware. |
| 4 | Pick Rust or Shulni as the default runtime and delete the loser per module. | `P-06` holds in the tree, not only in the ADR. |
| 5 | Make README, CHANGELOG, `gates.yaml`, and `learn/` agree on gate count and theme-state count. | `pn-site check` fails on `22` vs `23` and `44` vs `48`. |
| 6 | Put the plan DAG back in series: hardware, then migration, then GA. | At most two tasks in progress. Next Ready Task is a real task. |

Until those demands close, this review would keep the oracle, the seam, and the deferred register. This review would discard the extra public costume.

## Response status after the review

The maintainer accepted demands `5` and `6` on 28 Dec 2026. Branch `feat/docs-plan-honesty` records that response.

| Demand | Status on `feat/docs-plan-honesty` |
| :--- | :--- |
| 1 Freeze spectacle surfaces | Open |
| 2 Default windowed binary | Open |
| 3 Measure hardware `G14` and KMS soak | Open |
| 4 Retire the duplicate runtime per module | Open |
| 5 Align gate count and theme-state count | Closed for `README.md`, `CHANGELOG.md`, `.srx/gates.yaml`, and `learn/` |
| 6 Restore a serial plan DAG | Closed: `0` tasks in progress; Next Ready Task is `t-pn02-pi-zero-g14` |

### Trust-strip claim (closed 2026-12-30)

The "Gates prove the harness, not the budget" finding flagged the README trust strip. That item is closed ([#302](https://github.com/Tantrh/prangri/issues/302)):

* The README hero and first section now describe the source-build desktop preview, the install path, and the `pn.first-hour.v1` receipt.
* The trust strip no longer uses the "Pure-CPU Oracle Verified" label. It states that the `23` gates check contracts and do not measure hardware.
* Every budget row carries a `Target` status. Web, TV, and SBC budgets sit in a separate later-tag table below the fold.

Demand `5` left the stable gate ID `G13-theme-44-state` in the ledger. The `G13` threshold text now says `48` states. Stale `22` and `44` wording can still remain in `design/`, `dossiers/`, `DEFERRED.md`, and the `srx-gui` preview fixture. Those files were outside the accepted scope of demands `5` and `6`.
