//! Source-verified catalog of `srx-gui`, `srx-sbc`, gates, crates, and canonical env vars.
//!
//! Exports flat, lexicographically sorted `schema: 1` records for `.srx/reference-facts.yaml`.

use crate::gates::GATE_IDS;

/// Shipped CLI subcommand descriptor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CmdSpec {
    pub binary: &'static str,
    pub name: &'static str,
    pub anchor: &'static str,
    pub maturity: &'static str,
    pub flags: &'static [&'static str],
    pub summary: &'static str,
}

/// Shipped crate descriptor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CrateSpec {
    pub name: &'static str,
    pub zero_dep: bool,
    pub maturity: &'static str,
    pub summary: &'static str,
}

/// Gate descriptor emitted as `diag:` records so `refcheck_core` validates gate IDs offline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GateDesc {
    pub id: &'static str,
    pub category: &'static str,
    pub summary: &'static str,
}

/// Canonical environment variable descriptor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnvSpec {
    pub name: &'static str,
    pub maturity: &'static str,
    pub summary: &'static str,
}

/// Shipped CLI commands for `srx-gui`, `srx-sbc`, and `cargo xtask`.
pub const CLI_COMMANDS: &[CmdSpec] = &[
    CmdSpec {
        binary: "cargo",
        name: "xtask abi check",
        anchor: "cargo-xtask-abi-check",
        maturity: "shipped",
        flags: &[],
        summary: "Verify Wave 2 and Wave 3 C11 headers against .srx/abi-golden.yaml.",
    },
    CmdSpec {
        binary: "cargo",
        name: "xtask agents check",
        anchor: "cargo-xtask-agents-check",
        maturity: "shipped",
        flags: &[],
        summary: "Verify projected agent configs match canonical .agents sources.",
    },
    CmdSpec {
        binary: "cargo",
        name: "xtask docs check",
        anchor: "cargo-xtask-docs-check",
        maturity: "shipped",
        flags: &[],
        summary: "Run doc headers, links, ABI, ASD-STE100, and refcheck checks offline.",
    },
    CmdSpec {
        binary: "cargo",
        name: "xtask gates check",
        anchor: "cargo-xtask-gates-check",
        maturity: "shipped",
        flags: &[],
        summary: "Validate .srx/gates.yaml and zero-entitlement invariants.",
    },
    CmdSpec {
        binary: "cargo",
        name: "xtask install-hooks",
        anchor: "cargo-xtask-install-hooks",
        maturity: "shipped",
        flags: &[],
        summary: "Configure Git core.hooksPath to use .githooks.",
    },
    CmdSpec {
        binary: "cargo",
        name: "xtask learn",
        anchor: "cargo-xtask-learn",
        maturity: "shipped",
        flags: &["--all", "--json"],
        summary: "Run local onboarding katas in gitignored .srx/learn-scratch/.",
    },
    CmdSpec {
        binary: "cargo",
        name: "xtask sbom",
        anchor: "cargo-xtask-sbom",
        maturity: "shipped",
        flags: &["--check", "--out"],
        summary: "Generate or verify the SPDX 2.3 software bill of materials.",
    },
    CmdSpec {
        binary: "cargo",
        name: "xtask site check",
        anchor: "cargo-xtask-site-check",
        maturity: "shipped",
        flags: &[],
        summary: "Build and verify website and gh-pages static outputs.",
    },
    CmdSpec {
        binary: "cargo",
        name: "xtask toolchain check",
        anchor: "cargo-xtask-toolchain-check",
        maturity: "shipped",
        flags: &[],
        summary: "Verify the exact Rust pin, workflow toolchain pins, and C11 pin markers.",
    },
    CmdSpec {
        binary: "cargo",
        name: "xtask toolchain record",
        anchor: "cargo-xtask-toolchain-record",
        maturity: "shipped",
        flags: &["--out"],
        summary: "Record actual rustc, cargo, and C11 compiler versions as YAML.",
    },
    CmdSpec {
        binary: "cargo",
        name: "xtask version check",
        anchor: "cargo-xtask-version-check",
        maturity: "shipped",
        flags: &[],
        summary: "Fail on drift between VERSION, crate versions, lockfiles, and doc headers.",
    },
    CmdSpec {
        binary: "cargo",
        name: "xtask version set",
        anchor: "cargo-xtask-version-set",
        maturity: "shipped",
        flags: &["--dry-run"],
        summary: "Set VERSION, crate versions, lockfiles, and doc headers in one pass.",
    },
    CmdSpec {
        binary: "srx-gui",
        name: "diff-ppm",
        anchor: "srx-gui-diff-ppm",
        maturity: "shipped",
        flags: &["--heatmap", "--left", "--max-ppm", "--right", "--tolerance"],
        summary: "Compare two PPM images with pixel tolerances and optional heatmap.",
    },
    CmdSpec {
        binary: "srx-gui",
        name: "dump-state",
        anchor: "srx-gui-dump-state",
        maturity: "shipped",
        flags: &[
            "--chrome-posture",
            "--cvd",
            "--height",
            "--max-bytes",
            "--max-ops",
            "--out",
            "--safety-modal",
            "--theme",
            "--width",
        ],
        summary: "Emit a deterministic JSON snapshot of workbench state.",
    },
    CmdSpec {
        binary: "srx-gui",
        name: "gates",
        anchor: "srx-gui-gates",
        maturity: "shipped",
        flags: &["--json"],
        summary: "Run all 23 live pure-Rust Prangri verification gates.",
    },
    CmdSpec {
        binary: "srx-gui",
        name: "morph-probe",
        anchor: "srx-gui-morph-probe",
        maturity: "shipped",
        flags: &["--json"],
        summary: "Emit adaptive fidelity morph probe diagnostics as JSON.",
    },
    CmdSpec {
        binary: "srx-gui",
        name: "showcase",
        anchor: "srx-gui-showcase",
        maturity: "shipped",
        flags: &["--dump-ppm", "--json", "--verify"],
        summary: "Run the three-tier M4 component catalog showcase verification suite.",
    },
    CmdSpec {
        binary: "srx-gui",
        name: "preview-ppm",
        anchor: "srx-gui-preview-ppm",
        maturity: "shipped",
        flags: &[
            "--chrome-posture",
            "--cvd",
            "--height",
            "--m3b-chrome",
            "--out",
            "--safety-modal",
            "--theme",
            "--width",
        ],
        summary: "Render a deterministic workbench frame to a PPM image.",
    },
    CmdSpec {
        binary: "srx-gui",
        name: "replay",
        anchor: "srx-gui-replay",
        maturity: "shipped",
        flags: &[
            "--events",
            "--expected-fnv1a",
            "--max-bytes",
            "--max-ops",
            "--out",
        ],
        summary: "Replay a JSON event fixture and check its FNV-1a digest.",
    },
    CmdSpec {
        binary: "srx-gui",
        name: "swatch-sheet",
        anchor: "srx-gui-swatch-sheet",
        maturity: "shipped",
        flags: &["--cvd", "--out", "--theme"],
        summary: "Render a theme swatch sheet to a PPM image.",
    },
    CmdSpec {
        binary: "srx-sbc",
        name: "audit-themes",
        anchor: "srx-sbc-audit-themes",
        maturity: "shipped",
        flags: &["--json"],
        summary: "Audit all quantized SBC themes for APCA contrast compliance.",
    },
    CmdSpec {
        binary: "srx-sbc",
        name: "g14-check",
        anchor: "srx-sbc-g14-check",
        maturity: "shipped",
        flags: &[
            "--busy-rejects",
            "--cpu-millipct",
            "--height",
            "--idle-timers",
            "--json",
            "--rss-bytes",
            "--width",
        ],
        summary: "Evaluate G14 memory, CPU, and idle-timer budget samples.",
    },
    CmdSpec {
        binary: "srx-sbc",
        name: "render-ppm",
        anchor: "srx-sbc-render-ppm",
        maturity: "shipped",
        flags: &[
            "--cvd", "--height", "--out", "--rgb565", "--theme", "--width",
        ],
        summary: "Render one headless SBC display frame to a PPM image.",
    },
    CmdSpec {
        binary: "srx-sbc",
        name: "workloads",
        anchor: "srx-sbc-workloads",
        maturity: "shipped",
        flags: &["--json"],
        summary: "Run headless SBC reference workloads and report timings.",
    },
];

/// Shipped Prangri workspace and automation crates.
pub const CRATES: &[CrateSpec] = &[
    CrateSpec {
        name: "pn-core",
        zero_dep: true,
        maturity: "shipped",
        summary: "Display list, overlay, accessibility, TV grid, and morph fidelity core.",
    },
    CrateSpec {
        name: "pn-diff",
        zero_dep: true,
        maturity: "shipped",
        summary: "Deterministic PPM decoder, pixel diff pyramid, and swatch auditor.",
    },
    CrateSpec {
        name: "pn-ffi",
        zero_dep: true,
        maturity: "shipped",
        summary: "Wave 2/3 C11 ABI mirror, DesktopHost leaf, and rollback harness.",
    },
    CrateSpec {
        name: "pn-layout",
        zero_dep: true,
        maturity: "shipped",
        summary: "Reactive signal graph, height index, and UTF-8/UTF-16 layout math.",
    },
    CrateSpec {
        name: "pn-platform",
        zero_dep: true,
        maturity: "shipped",
        summary: "Clipboard quarantine, keybinding resolver, and UI state codecs.",
    },
    CrateSpec {
        name: "pn-render",
        zero_dep: true,
        maturity: "shipped",
        summary: "Software compositor, frame pacer, and WebGPU failover machine.",
    },
    CrateSpec {
        name: "pn-sbc",
        zero_dep: true,
        maturity: "shipped",
        summary: "Pure-Rust SBC renderer, dirty grid, and srx-sbc CLI.",
    },
    CrateSpec {
        name: "pn-seam",
        zero_dep: true,
        maturity: "shipped",
        summary: "Renderer-agnostic ViewModel, IntentQueue, and AtlasSlab boundary.",
    },
    CrateSpec {
        name: "pn-shell",
        zero_dep: true,
        maturity: "shipped",
        summary: "Integrated workbench shell, 23-gate suite, and srx-gui CLI.",
    },
    CrateSpec {
        name: "pn-site",
        zero_dep: false,
        maturity: "shipped",
        summary: "Static documentation and reference site generator for prangri.dev.",
    },
    CrateSpec {
        name: "pn-web",
        zero_dep: true,
        maturity: "shipped",
        summary: "Browser capability bridge, CSP contracts, and WGSL glyph grid rules.",
    },
    CrateSpec {
        name: "pn-widgets",
        zero_dep: true,
        maturity: "shipped",
        summary: "Core widgets including Safety Capsule, diff view, palette, and editor.",
    },
    CrateSpec {
        name: "pn-xtask",
        zero_dep: true,
        maturity: "shipped",
        summary: "Zero-dependency ABI, hook, docs, SBOM, and refcheck automation crate.",
    },
];

/// Canonical environment variables (sole backend switch is `SRX_CORE_BACKEND`).
pub const ENV_VARS: &[EnvSpec] = &[
    EnvSpec {
        name: "SRX_CORE_BACKEND",
        maturity: "shipped",
        summary: "Canonical backend selector (rust, shulni, or dual) for shadow cutover.",
    },
    EnvSpec {
        name: "SRX_SN_BIN",
        maturity: "shipped",
        summary: "Path to pinned srx-sn binary for optional Wave 2/3 parity tests.",
    },
    EnvSpec {
        name: "SRX_UPDATE_FACTS",
        maturity: "shipped",
        summary: "Rewrite .srx/reference-facts.yaml during reference_facts golden test.",
    },
];

fn gate_summary(id: &str) -> (&'static str, &'static str) {
    match id {
        "W1-dormant-0hz" => ("perf", "Dormant shell emits zero idle frames per second."),
        "W2-keystroke-isolation" => (
            "perf",
            "Keystroke input path avoids unrelated pane redraws.",
        ),
        "W3-pty-a11y-throttle" => (
            "a11y",
            "High-rate PTY accessibility stream stays throttled.",
        ),
        "W4-morph-50-zero-leak" => ("memory", "Fifty morph cycles leave zero leaked observers."),
        "W5-webgpu-failover" => (
            "web",
            "WebGPU loss fails over deterministically to Canvas2D.",
        ),
        "W5-web-dom-bridge" => (
            "web",
            "DOM bridge preserves UTF-16 caret and ARIA live state.",
        ),
        "VER-SURF-67-web-csp-isolation" => {
            ("security", "Web CSP headers isolate scripts and workers.")
        }
        "G11-intent-reentrancy" => ("seam", "IntentQueue rejects reentrant drain calls safely."),
        "G13-theme-44-state" => (
            "color",
            "All 44 theme and CVD states meet APCA contrast floors.",
        ),
        "G14-sbc-workloads" => ("sbc", "SBC workloads stay inside RAM and CPU ceilings."),
        "INV-GUI-02-clipboard" => ("security", "Clipboard quarantine strips unsafe payloads."),
        "INV-GUI-08-occlusion" => (
            "security",
            "Safety modal occludes lower bands unconditionally.",
        ),
        "VER-SURF-29-ui-state" => ("state", "UI state codec enforces schema and byte bounds."),
        "VER-SURF-50-tv-scc" => (
            "tv",
            "TV tile navigation handles spanning grids without loops.",
        ),
        "G12-layout-signals-cycle" => ("layout", "SignalGraph breaks reactive cycles fail-closed."),
        "VER-SURF-36-text-offsets" => ("layout", "UTF-8 byte and UTF-16 unit offsets round-trip."),
        "W3-virtual-editor-50k" => ("widgets", "Virtual editor handles 50k lines within bounds."),
        "VER-SURF-06-widgets-a11y-palette-tv" => {
            ("widgets", "Widgets preserve roles, palette, and TV focus.")
        }
        "VER-SURF-66-pixeldiff-pyramid" => {
            ("diff", "Pixel diff pyramid detects localized regressions.")
        }
        "VER-SURF-66-swatch-sheets" => {
            ("diff", "Theme swatch sheets match quantized expectations.")
        }
        "G17-adaptive-fidelity" => ("morph", "Adaptive fidelity kernel switches F0-F5 cleanly."),
        "G18-optical-safety" => (
            "security",
            "Sealed safety band blocks translucent overrides.",
        ),
        "VER-SURF-68-component-catalog-showcase" => (
            "widgets",
            "All catalog widgets pass three-tier showcase and dormancy checks.",
        ),
        _ => ("gate", "Live Prangri verification gate."),
    }
}

/// Render flat, lexicographically sorted `schema: 1` records for `.srx/reference-facts.yaml`.
pub fn render_reference_facts_yaml() -> String {
    let mut cmds: Vec<&CmdSpec> = CLI_COMMANDS.iter().collect();
    cmds.sort_by(|a, b| a.binary.cmp(b.binary).then_with(|| a.name.cmp(b.name)));

    let mut crates: Vec<&CrateSpec> = CRATES.iter().collect();
    crates.sort_by(|a, b| a.name.cmp(b.name));

    let mut gates: Vec<GateDesc> = GATE_IDS
        .iter()
        .map(|id| {
            let (category, summary) = gate_summary(id);
            GateDesc {
                id,
                category,
                summary,
            }
        })
        .collect();
    gates.sort_by(|a, b| a.id.cmp(b.id));

    let mut envs: Vec<&EnvSpec> = ENV_VARS.iter().collect();
    envs.sort_by(|a, b| a.name.cmp(b.name));

    let mut out = String::new();
    out.push_str("schema: 1\n");
    out.push_str("repo: prangri\n");
    out.push_str(&format!("version: \"{}\"\n", env!("CARGO_PKG_VERSION")));

    for c in cmds {
        let mut flags: Vec<&str> = c.flags.to_vec();
        flags.sort_unstable();
        out.push_str(&format!(
            "cmd: {}|{}|{}|{}|{}|{}\n",
            c.binary,
            c.name,
            c.anchor,
            c.maturity,
            flags.join(","),
            c.summary
        ));
    }
    for cr in crates {
        out.push_str(&format!(
            "crate: {}|{}|{}|{}\n",
            cr.name, cr.zero_dep, cr.maturity, cr.summary
        ));
    }
    for g in gates {
        out.push_str(&format!(
            "diag: {}|{}|gate_check|false|shipped|{}\n",
            g.id, g.category, g.summary
        ));
    }
    for e in envs {
        out.push_str(&format!("env: {}|{}|{}\n", e.name, e.maturity, e.summary));
    }
    out
}
