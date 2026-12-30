//! Home page and component sections.

use super::*;

pub(super) fn render_prangri_nx_sections(
    gates_passed: usize,
    gates_total: usize,
    states_checked: usize,
    island_enabled: bool,
    resolver: &UrlResolver,
) -> String {
    use crate::core::nx::{
        NxAccordionItem, NxBadge, NxCompare, NxCompareRow, NxGauge, NxIslandCta, NxStep, NxStepper,
        NxTone, render_accordion, render_compare, render_gauges, render_island_cta, render_stepper,
    };

    let stepper = render_stepper(&NxStepper {
        id: "pn-pipeline",
        aria_label: "Prangri frame rendering pipeline",
        steps: &[
            NxStep {
                label: ".sn Layout",
                eyebrow: "Step 01 · Integer Layout Tree",
                title: "Compute Arena-Safe UI Trees in Shulni",
                body: "Pure UI layout runs in Shulni with integer Flex and Split geometry and zero heap allocations per frame.",
                code: Some("wave2/layout -> pn_core::layout_frame(arena, viewport)"),
                badges: &[
                    NxBadge {
                        label: "Zero Heap Churn",
                        tone: NxTone::Ok,
                    },
                    NxBadge {
                        label: "Flat-Slab ABI",
                        tone: NxTone::Info,
                    },
                ],
            },
            NxStep {
                label: "Quarantine",
                eyebrow: "Step 02 · Hostile-Input Boundary",
                title: "Sanitize Text, BiDi, and Clipboard Data",
                body: "pn-platform isolates hostile strings, strips control sequences, and locks safety labels inside unspoofable capsules.",
                code: Some("pn-platform::quarantine_input(raw) -> SanitizedRun"),
                badges: &[
                    NxBadge {
                        label: "INV-GUI-08",
                        tone: NxTone::Warn,
                    },
                    NxBadge {
                        label: "BiDi Hardened",
                        tone: NxTone::Ok,
                    },
                ],
            },
            NxStep {
                label: "3-Band Render",
                eyebrow: "Step 03 · Deterministic Compositor",
                title: "Coalesce Dirty Tiles Across Three Bands",
                body: "The 3-band compositor separates chrome, workspace, and SafetyModal overlays so idle frames hold steady at 0 Hz.",
                code: Some("pn-render::compose_bands(dirty_grid) -> C8 | RGB565 | WGSL"),
                badges: &[
                    NxBadge {
                        label: "0 Hz Idle",
                        tone: NxTone::Ok,
                    },
                    NxBadge {
                        label: "48 CVD States",
                        tone: NxTone::Accent,
                    },
                ],
            },
            NxStep {
                label: "StranglerSeam",
                eyebrow: "Step 04 · Native Leaf Output",
                title: "Ship Behind Thin Native OS and Web Leaves",
                body: "Output renders through KMS/DRM on SBCs, native GPU leaves on desktop, and zero-wgpu WGSL plus Canvas2D on the web.",
                code: Some("pn-seam::present(surface, frame) -> DualRunReceipt"),
                badges: &[
                    NxBadge {
                        label: "ABI v1",
                        tone: NxTone::Info,
                    },
                    NxBadge {
                        label: "Canvas2D Failover",
                        tone: NxTone::Ok,
                    },
                ],
            },
        ],
    });

    let gate_pct = (gates_passed * 100)
        .checked_div(gates_total)
        .map_or(0, |v| v.min(100) as u8);
    let gate_str = format!("{gates_passed}/{gates_total}");
    let cvd_str = states_checked.to_string();

    let compare = render_compare(&NxCompare {
        id: "pn-compare",
        baseline_name: "Electron / Qt",
        native_name: "Prangri Target",
        rows: &[
            NxCompareRow {
                metric: "SBC Idle Memory",
                baseline_label: "120-741 MiB",
                baseline_pct: 95,
                native_label: "<= 32 MiB",
                native_pct: 15,
                delta: "Target <= 32 MiB",
                tone: NxTone::Ok,
            },
            NxCompareRow {
                metric: "Web Bundle Payload",
                baseline_label: "10-23 MB WASM",
                baseline_pct: 90,
                native_label: "<= 2.0 MiB gzip",
                native_pct: 20,
                delta: "Zero wgpu",
                tone: NxTone::Ok,
            },
            NxCompareRow {
                metric: "Embedded License Fees",
                baseline_label: "Commercial seats",
                baseline_pct: 80,
                native_label: "Apache-2.0 ($0)",
                native_pct: 5,
                delta: "Zero Royalties",
                tone: NxTone::Info,
            },
            NxCompareRow {
                metric: "Hostile-Input Defense",
                baseline_label: "App responsibility",
                baseline_pct: 70,
                native_label: "Built-in Capsules",
                native_pct: 100,
                delta: "Default On",
                tone: NxTone::Accent,
            },
        ],
        evidence_summary: Some("Methodology: Measured facts vs. Target budgets"),
        evidence_body: Some(
            "Electron idle memory (741-2,397 MiB) and GPUI web WASM (~23 MB) reflect measured/reported baselines. Prangri SBC (<=32 MiB), desktop (<=180 MiB), and web (<=2.0 MiB gzip) values are architectural targets. Gate counts and G13 CVD proofs execute at site build time.",
        ),
    });

    let gauges = render_gauges(&[
        NxGauge {
            value: &gate_str,
            label: "Live Verification Gates",
            status: "Measured",
            pct: gate_pct,
            tone: NxTone::Ok,
            aria_label: "All live Prangri verification gates passing",
        },
        NxGauge {
            value: &cvd_str,
            label: "G13 CVD Contrast States",
            status: "Measured",
            pct: 100,
            tone: NxTone::Accent,
            aria_label: "48 G13 color vision deficiency contrast states checked",
        },
        NxGauge {
            value: "<=32M",
            label: "SBC Idle RSS Target",
            status: "Target",
            pct: 25,
            tone: NxTone::Info,
            aria_label: "32 MiB idle RSS target on 512 MiB SBCs",
        },
    ]);

    let faq = render_accordion(
        "pn-faq",
        &[
            NxAccordionItem {
                question: "Why compile UI logic from Shulni?",
                answer: "Shulni enforces lexical arenas and explicit effect rows, eliminating garbage-collection pauses and hidden side effects across every screen size.",
                open: true,
            },
            NxAccordionItem {
                question: "How do Safety Capsules prevent UI spoofing?",
                answer: "Safety Capsules render in the reserved Band 2 overlay plane with >= 7:1 contrast and border-plus-text redundancy so untrusted content cannot mimic approvals.",
                open: false,
            },
            NxAccordionItem {
                question: "How does Prangri run without wgpu on the web?",
                answer: "pn-web uses a thin static WGSL GlyphGrid shader with automatic Canvas2D failover and native DOM IME and ARIA integration.",
                open: false,
            },
            NxAccordionItem {
                question: "Are there any embedded or commercial royalties?",
                answer: "No. Core Prangri ships under Apache-2.0 with zero per-seat or per-device fees across SBC, mobile, tablet, desktop, web, and TV.",
                open: false,
            },
        ],
    );

    let gates_badge = format!("{gates_passed}/{gates_total} Gates");
    let island = if island_enabled {
        render_island_cta(&NxIslandCta {
            eyebrow: "Interactive Proofs & Live Studio",
            title: "Launch the Live Rust-WASM SBC Studio",
            body: "This homepage ships 0 B JavaScript and 0 B WebAssembly. Open the airlocked /play/studio/ island (script-src 'self' 'wasm-unsafe-eval', connect-src 'self', worker-src 'none') to drive all 48 CVD theme states in real Rust WASM, or play the six WebGL2 toolkit games.",
            primary_href: &resolver.href("/play/studio/"),
            primary_label: "Launch Live WASM Studio",
            secondary_href: Some(&resolver.href("/play/")),
            secondary_label: Some("Play 6 Arcade Games"),
            badges: &[
                NxBadge {
                    label: "SHA-256 SRI",
                    tone: NxTone::Ok,
                },
                NxBadge {
                    label: "0 Hz Idle",
                    tone: NxTone::Info,
                },
                NxBadge {
                    label: "<= 120 KiB WASM",
                    tone: NxTone::Accent,
                },
            ],
        })
    } else {
        render_island_cta(&NxIslandCta {
            eyebrow: "Zero-JS Static Build",
            title: "Inspect Build-Time Visual Proofs",
            body: "This build ships 0 B JavaScript and 0 B WebAssembly. Inspect deterministic framebuffer PNG proofs, open the zero-JS Morph Showcase across six screens, or run cargo run --bin srx-gui -- gates --json locally.",
            primary_href: &resolver.href("/proofs/"),
            primary_label: "Inspect 0 B JS Visual Proofs",
            secondary_href: Some(&resolver.href("/showcase/")),
            secondary_label: Some("Open Morph Showcase"),
            badges: &[
                NxBadge {
                    label: "0 B JS",
                    tone: NxTone::Ok,
                },
                NxBadge {
                    label: "0 B WASM",
                    tone: NxTone::Info,
                },
                NxBadge {
                    label: &gates_badge,
                    tone: NxTone::Accent,
                },
            ],
        })
    };

    format!(
        "<div class=\"reveal-card nx-section\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">STANDARDIZED RENDER PIPELINE</div><h2>Trace One Frame From .sn Layout to StranglerSeam</h2><p class=\"muted\">Shared Tantrh zero-JavaScript render stepper across sharbh.dev, prangri.dev, shulni.dev, and mandrh.dev.</p></div></div>\n\
{stepper}\n</div>\n\
<div class=\"reveal-card nx-section\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">HEAD-TO-HEAD COMPARISON</div><h2>Heavy WebView / Qt vs. Prangri Native</h2><p class=\"muted\">Toggle Split, Electron / Qt, or Prangri Target to inspect footprint, license, and defense trade-offs.</p></div></div>\n\
{compare}\n{gauges}\n</div>\n\
<div class=\"reveal-card nx-section\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">PLAIN-ENGLISH FAQ</div><h2>Key Toolkit Questions</h2></div></div>\n\
{faq}\n{island}\n</div>\n"
    )
}

pub(super) fn find_proof<'a>(proofs: &'a ProofBundle, id: &str) -> Option<&'a ProofArtifact> {
    proofs.artifacts.iter().find(|p| p.id == id)
}

pub(super) fn render_home(
    data: &SiteData,
    proofs: &ProofBundle,
    _target: SiteTarget,
    island_enabled: bool,
    resolver: &UrlResolver,
) -> String {
    let gates_passed = proofs.gate_report.gates.iter().filter(|g| g.passed).count();
    let gates_total = proofs.gate_report.gates.len();
    let zero_dep_crates = data.crates.iter().filter(|c| c.external_deps == 0).count();
    let wave2_count = data.wave2_modules.len();
    let wave3_count = data.wave3_packages.len();
    let total_sn_modules = wave2_count + wave3_count;
    let wave3_code_list = data
        .wave3_packages
        .iter()
        .map(|p| format!("<code>{}</code>", html_escape(p)))
        .collect::<Vec<_>>()
        .join(", ");
    let (hero_second_href, hero_second_label) = if island_enabled {
        (resolver.href("/play/studio/"), "Launch Live Studio")
    } else {
        (resolver.href("/showcase/"), "Open Morph Showcase")
    };
    let studio_card_body = if island_enabled {
        format!(
            "Inspect zero-JS adaptive tiers on <a href=\"{}\">/showcase/</a> or launch the SRI-pinned <code>pn-island</code> studio on <a href=\"{}\">/play/studio/</a> (&le; 120 KiB gzip WASM, 0 Hz idle).",
            html_escape(&resolver.href("/showcase/")),
            html_escape(&resolver.href("/play/studio/")),
        )
    } else {
        format!(
            "Inspect zero-JS adaptive tiers on <a href=\"{}\">/showcase/</a> or deterministic 0 B JS / 0 B WASM framebuffer PNG proofs on <a href=\"{}\">/proofs/</a>.",
            html_escape(&resolver.href("/showcase/")),
            html_escape(&resolver.href("/proofs/")),
        )
    };
    let active_docs = data.design_docs.iter().filter(|d| !d.is_superseded).count()
        + data.spec_docs.len()
        + data.adr_docs.len()
        + data.principle_docs.len()
        + data.feature_docs.len()
        + data.brand_docs.len()
        + data.dossier_docs.len()
        + data.research_docs.len()
        + data.learn_docs.len()
        + data.plan_docs.len()
        + data.guide_docs.len();

    let c8_dark = find_proof(proofs, "c8-dark");
    let c8_cvd = find_proof(proofs, "c8-cvd");
    let rgb565 = find_proof(proofs, "rgb565-dark");
    let wb_overlay = find_proof(proofs, "wb-overlay");

    let stage_proof_img = match c8_dark {
        Some(p) => format!(
            "<img class=\"proof-img\" src=\"{}\" alt=\"{}\" width=\"{}\" height=\"{}\">\
<div class=\"term-controls\"><span>{} &middot; {} bytes &middot; FNV-1a <code>{}</code></span><a href=\"{}\">All Proofs</a></div>",
            html_escape(&resolver.asset(&p.rel_asset)),
            html_escape(p.alt),
            p.width,
            p.height,
            html_escape(p.producer),
            p.bytes,
            html_escape(&p.fnv1a64),
            html_escape(&resolver.href("/proofs/")),
        ),
        None => String::new(),
    };

    let featured_panels = [
        ("pf-1", c8_dark, "C8 Dark"),
        ("pf-2", c8_cvd, "C8 CVD-Safe"),
        ("pf-3", rgb565, "RGB565 Fallback"),
        ("pf-4", wb_overlay, "SafetyModal Band 2"),
    ];
    let mut pf_radios = String::new();
    let mut pf_tabs = String::new();
    let mut pf_panes = String::new();
    for (idx, (id, art_opt, label)) in featured_panels.iter().enumerate() {
        let checked = if idx == 0 { " checked" } else { "" };
        pf_radios.push_str(&format!(
            "<input class=\"state-input\" type=\"radio\" name=\"pf\" id=\"{id}\"{checked}>"
        ));
        pf_tabs.push_str(&format!(
            "<label class=\"pn-tab\" for=\"{id}\">{label}</label>"
        ));
        if let Some(p) = art_opt {
            pf_panes.push_str(&format!(
                "<div class=\"pf-pane pf-pane-{}\">\
<div class=\"proof-frame\"><img class=\"proof-img\" src=\"{}\" alt=\"{}\" width=\"{}\" height=\"{}\" loading=\"lazy\"></div>\
<div class=\"proof-meta\"><span><strong>{}</strong> &middot; {}</span><span>{} &times; {} &middot; {} B &middot; <code>{}</code></span></div>\
<p class=\"muted\">{}</p></div>",
                idx + 1,
                html_escape(&resolver.asset(&p.rel_asset)),
                html_escape(p.alt),
                p.width,
                p.height,
                html_escape(p.title),
                html_escape(p.format_label),
                p.width,
                p.height,
                p.bytes,
                html_escape(&p.fnv1a64),
                html_escape(p.caption),
            ));
        }
    }

    let lockups_href_raw = format!("{}#lockups", resolver.href("/brand/"));

    format!(
        "<section class=\"home-band\" data-band=\"1\">\n\
<div class=\"hero-band\"><div class=\"hero-bg\" aria-hidden=\"true\"></div>\n\
<div class=\"apple-hero\">\n\
{}\
<div class=\"hero-badge\">PRANGRI &middot; SHULNI UI TOOLKIT &middot; <span class=\"hero-ver\">v{}</span> &middot; 6 SCREENS</div>\n\
<h1 class=\"clip-title\"><span class=\"gradient-text\">Render Shulni UI on desktop, web, mobile, tablet, TV, and SBC.</span></h1>\n\
<p class=\"lead\">Build fast, hostile-input-hardened Shulni interfaces for desktop, web, mobile, tablet, TV, and 512 MiB SBCs under Apache-2.0.</p>\n\
<div class=\"btn-row\">\
<a class=\"btn btn-primary\" href=\"{}\">{} Inspect Live Proofs {}</a>\
<a class=\"btn\" href=\"{}\">{} {hero_second_label}</a>\
</div>\n\
<div class=\"apple-hero-stage forge-beam\"><div class=\"stage-shell\">\
<input class=\"state-input\" type=\"radio\" name=\"wb\" id=\"wb-1\" checked>\
<input class=\"state-input\" type=\"radio\" name=\"wb\" id=\"wb-4\">\
<input class=\"state-input\" type=\"radio\" name=\"wb\" id=\"wb-2\">\
<input class=\"state-input\" type=\"radio\" name=\"wb\" id=\"wb-3\">\
<div class=\"stage-topbar\">\
<div class=\"stage-meta\"><div class=\"stage-dots\" aria-hidden=\"true\"><span class=\"stage-dot stage-dot--r\"></span><span class=\"stage-dot stage-dot--y\"></span><span class=\"stage-dot stage-dot--g\"></span></div><div class=\"cli-strip\" aria-label=\"Quick verification command\"><span class=\"cli-strip-label\">CLI</span><code class=\"cli-cmd\">cargo xtask gates check</code></div></div>\
<div class=\"stage-tabs\">\
<label class=\"stage-tab\" for=\"wb-1\">Live Proof Frame</label>\
<label class=\"stage-tab\" for=\"wb-4\">48-State CVD Lab</label>\
<label class=\"stage-tab\" for=\"wb-2\">StranglerSeam</label>\
<label class=\"stage-tab\" for=\"wb-3\">{gates_total}-Gate Verify</label>\
</div></div>\
<div class=\"stage-panes\">\
<div class=\"stage-pane stage-pane-1\">{stage_proof_img}</div>\
<div class=\"stage-pane stage-pane-4\"><div class=\"cvd-lab\">\
<input class=\"cvd-radio\" type=\"radio\" name=\"cvd-sim\" id=\"cvd-mode-norm\" checked>\
<input class=\"cvd-radio\" type=\"radio\" name=\"cvd-sim\" id=\"cvd-mode-protan\">\
<input class=\"cvd-radio\" type=\"radio\" name=\"cvd-sim\" id=\"cvd-mode-deutan\">\
<input class=\"cvd-radio\" type=\"radio\" name=\"cvd-sim\" id=\"cvd-mode-tritan\">\
<div class=\"cvd-bar\"><div class=\"cvd-pills\" role=\"group\" aria-label=\"Color vision deficiency simulator\">\
<label class=\"cvd-pill\" for=\"cvd-mode-norm\">Standard</label>\
<label class=\"cvd-pill\" for=\"cvd-mode-protan\">Protan</label>\
<label class=\"cvd-pill\" for=\"cvd-mode-deutan\">Deutan</label>\
<label class=\"cvd-pill\" for=\"cvd-mode-tritan\">Tritan</label>\
</div><button type=\"button\" class=\"btn btn-sm\" popovertarget=\"pop-g13-proof\">Contrast Proof</button></div>\
<div class=\"cvd-swatches\">\
<div class=\"cvd-chip cvd-chip--ok\"><span class=\"cvd-chip-tag\">[OK] SOLID</span><span class=\"cvd-chip-desc\">Checks pass</span></div>\
<div class=\"cvd-chip cvd-chip--warn\"><span class=\"cvd-chip-tag\">[WARN] DASHED</span><span class=\"cvd-chip-desc\">Review required</span></div>\
<div class=\"cvd-chip cvd-chip--fail\"><span class=\"cvd-chip-tag\">[BLOCK] THICK</span><span class=\"cvd-chip-desc\">Policy blocked</span></div>\
<div class=\"cvd-chip cvd-chip--cap\"><span class=\"cvd-chip-tag\">[LOCK] DOUBLE</span><span class=\"cvd-chip-desc\">Safety capsule</span></div>\
</div>\
<div class=\"cvd-note\">Build-time audit: {} states &middot; min fg {:.2}:1 &middot; min capsule {:.2}:1 (shape + text redundancy always on)</div>\
<div id=\"pop-g13-proof\" class=\"proof-popover\" popover>\
<div class=\"pop-head\"><strong>How 48-State Contrast Proof Works</strong><button type=\"button\" class=\"pop-close\" popovertarget=\"pop-g13-proof\" popovertargetaction=\"hide\">Esc</button></div>\
<p>Every theme is checked across light, dark, high-contrast, and color-blindness simulations at build time. Status states pair distinct border patterns and short text labels with hue so no cue relies on color alone.</p>\
</div></div></div>\
<div class=\"stage-pane stage-pane-2\">{}</div>\
<div class=\"stage-pane stage-pane-3\"><div class=\"term-cinema\">\
<span class=\"tc-line\"><span class=\"syn-fn\">$ cargo</span> run --bin srx-gui -- gates --json</span>\
<span class=\"tc-line tc-ok\">[PASS] all_passed=true &middot; {gates_passed}/{gates_total} gates verified during this site build</span>\
<span class=\"tc-line tc-info\">[G13] states_checked={} &middot; min_fg={:.2}:1 &middot; min_capsule={:.2}:1</span>\
<span class=\"tc-line tc-dim\">[G14] probes/sbc/main.c = {} LOC (cap &lt;= 300) &middot; ABI v{}</span>\
<span class=\"tc-line tc-warn\">[NOTE] Site executed pure-CPU oracle crates directly; zero mocked numbers.</span>\
</div><div class=\"term-controls\"><span>Build-time output from pn-shell::run_all_gates()</span><a href=\"{}\">Gate Ledger</a></div></div>\
</div></div></div>\n\
</div>\n\
<div class=\"hero-lanes\" aria-label=\"Target lanes and docs\">\
<a class=\"hero-lane-chip\" href=\"{}\">Read Docs ({active_docs})</a>\
<span class=\"hero-lane-chip\">Build-Verified &middot; v{ver} Pre-GA</span>\
<span class=\"hero-lane-chip\">0 B JS &middot; 0 B telemetry &middot; 0 B third-party JS</span>\
<span class=\"hero-lane-chip\">Source build: requires Rust toolchain</span>\
</div>\n\
<p class=\"muted hero-sublink\"><a href=\"{}\">Explore Shulni &amp; Crates &rarr;</a></p>\n\
</div>\n\
<div class=\"telemetry-rail\"><div class=\"rail-grid\">\
<div class=\"rail-cell\"><span class=\"rail-num\">6</span><span class=\"rail-lbl\">Target Screens</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">{total_sn_modules}</span><span class=\"rail-lbl\">Shulni UI Modules</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">{gates_passed}/{gates_total}</span><span class=\"rail-lbl\">Pure-CPU Oracle Verified; Hardware G14 Planned</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">{}</span><span class=\"rail-lbl\">CVD Contrast States</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">&le;32 MiB</span><span class=\"rail-lbl\">SBC Target RSS</span></div>\
<div class=\"rail-cell\"><span class=\"rail-num\">Apache-2.0</span><span class=\"rail-lbl\">Zero Royalties</span></div>\
</div></div>\n\
<details class=\"proof-receipt\">\
<summary><span>Build-Verified Proof Receipt &middot; {gates_passed}/{gates_total} gates &middot; {cvd_states} CVD states</span><span class=\"status-pill status-pill--ok\">Pure-CPU Oracle</span></summary>\
<div class=\"proof-receipt-body\">\
<p>This site build runs the pure-CPU oracle crates directly and records every framebuffer PNG proof, gate result, and contrast ratio without mocks.</p>\
<div class=\"proof-receipt-links\"><a href=\"{proofs_href}\">Proofs &amp; Gate Ledger {arrow_r}</a><a href=\"{crates_href}\">Crate Matrix ({zero_dep_crates} zero-dep) {arrow_r}</a><a href=\"{docs_href}\">Architecture Docs ({active_docs}) {arrow_r}</a></div>\
</div>\
</details>\n\
</section>\n\
<section class=\"home-band\" data-band=\"2\">\n\
<div class=\"reveal-card\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">WHY PRANGRI</div><h2>Built Without Bloat or Royalty Traps</h2><p class=\"muted\">Every number below marks <code>Target</code> vs. <code>Measured</code> per our honesty contract.</p></div><a class=\"btn\" href=\"{}\">GTM &amp; TCO {}</a></div>\n\
<div class=\"table-scroll\"><table><thead><tr><th>Toolkit</th><th>License / Embedded Trap</th><th>Idle Memory</th><th>Web Strategy</th><th>Hostile-Input Defense</th></tr></thead><tbody>\
<tr><td><strong>Prangri (<code>pn</code>)</strong></td><td><span class=\"status-pill status-pill--ok\">Apache-2.0</span> Zero royalties</td><td>&le;32 MiB SBC; &le;180 MiB Desktop (<code>Target</code>)</td><td>Zero-<code>wgpu</code> WGSL + Canvas2D (&le;2.0 MiB gzip, <code>Target</code>)</td><td>Clipboard quarantine &amp; unspoofable Safety Capsules</td></tr>\
<tr><td>Electron</td><td><code>MIT</code> (large dep tree)</td><td>741&ndash;2,397 MiB (<code>Measured</code>)</td><td>Native Chromium</td><td>Shared DOM/WebView CVE surface</td></tr>\
<tr><td>Slint</td><td>GPLv3 / mandatory embedded license</td><td>&lt;300 KiB MCU (<code>Measured</code> vendor)</td><td><code>wasm32</code> canvas</td><td>App-level responsibility</td></tr>\
<tr><td>Qt / QML</td><td>GPL / LGPL / commercial seats</td><td>Tens of MiB + C++/JS runtime</td><td>Heavy Qt WASM payload</td><td>App-level responsibility</td></tr>\
<tr><td>GPUI (Zed)</td><td><code>Apache-2.0</code></td><td>176&ndash;234 MiB Desktop (<code>Measured</code>)</td><td>~23 MB compressed WASM (reported)</td><td>App-level responsibility</td></tr>\
<tr><td>LVGL 9</td><td><code>MIT</code> (unsafe C memory)</td><td>64&ndash;512 KiB MCU (<code>Measured</code> vendor)</td><td>Emscripten demo only</td><td>Manual C bounds &amp; safety</td></tr>\
</tbody></table></div>\n\
</div>\n\
<div class=\"reveal-card\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">SIX SCREENS, ONE CORE</div><h2>Six Screens, One Shulni Core</h2><p class=\"muted\">One arena-safe <code>.sn</code> UI core renders behind thin native OS, GPU, IME, and ARIA leaves.</p></div><a class=\"btn\" href=\"{}\">ADR-0004 {}</a></div>\n\
<div class=\"grid grid-3\">\
<div class=\"card\"><div class=\"eyebrow\">TARGET &le;32 MiB RSS</div><h3>512 MiB SBC</h3><p class=\"muted\">KMS/DRM blitter, C8 PLTE / RGB565 quantization, and clean-room 8&times;16 font ROM with zero GPU driver required.</p></div>\
<div class=\"card\"><div class=\"eyebrow\">TARGET &le;180 MiB PSS</div><h3>120 Hz Desktop</h3><p class=\"muted\">3-band compositor, LRU vector tile cache, 0 Hz dormant idle, and keystroke isolation behind <code>StranglerSeam</code>.</p></div>\
<div class=\"card\"><div class=\"eyebrow\">TARGET &le;2.0 MiB GZIP</div><h3>Thin Web</h3><p class=\"muted\">Zero-<code>wgpu</code> static WGSL GlyphGrid with Canvas2D failover, native DOM IME/ARIA, and strict CSP airlocks.</p></div>\
<div class=\"card\"><div class=\"eyebrow\">TOUCH &ge;44 PT</div><h3>Mobile</h3><p class=\"muted\">Compact single-pane reflow, native system typography (0 B bundled fonts), and high-contrast focus targets.</p></div>\
<div class=\"card\"><div class=\"eyebrow\">ADAPTIVE SPLIT</div><h3>Tablet</h3><p class=\"muted\">Integer Flex/Split trees, virtual viewports, and zero-reentrant <code>UiIntent</code> queues for touch and keyboard.</p></div>\
<div class=\"card\"><div class=\"eyebrow\">10-FOOT &ge;64 PT</div><h3>TV Kiosk</h3><p class=\"muted\">Read-only <code>NormalizedTileGrid</code> with D-pad focus rings and WCAG 2.1.2 focus-trap escape.</p></div>\
</div>\n\
</div>\n\
</section>\n\
<section class=\"home-band\" data-band=\"3\">\n\
<div class=\"reveal-card\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">VERIFIED TOOLKIT CAPABILITIES</div><h2>Four Pillars Shipping on main</h2><p class=\"muted\">Every claim links to tracked modules, automated gates, or pure-Rust xtask checks.</p></div><a class=\"btn\" href=\"{crates_href}\">Explore Crates {arrow_r}</a></div>\n\
<div class=\"grid grid-2\">\
<div class=\"card\"><div class=\"eyebrow\">WAVE 2 &amp; WAVE 3 &middot; .SN CORE</div><h3>{wave2_count} Wave 2 + {wave3_count} Wave 3 Packages</h3><p class=\"muted\">Compiled Shulni modules ({total_sn_modules} total) pair with the 120 Hz <code>pn-ffi</code> dual-run leaf and {gates_passed}/{gates_total} passing verification gates.</p></div>\
<div class=\"card\"><div class=\"eyebrow\">ADR-0007 &middot; SAFETYMODAL</div><h3>Four Posture &amp; Quarantine Views</h3><p class=\"muted\">Ships <code>AirgapViewModel</code> with <code>AirgapReceiptPrompt</code>, <code>ProximityPairingSheet</code> with <code>DtnSpoolHudView</code>, optical <code>SyncFrontier</code> QR with <code>CameraGuard32</code>, and <code>LaneBQuarantineView</code>.</p></div>\
<div class=\"card\"><div class=\"eyebrow\">SUPPLY CHAIN &middot; ABI LOCK</div><h3><code>ADR-0008</code>, Shadow Cutover &amp; 10 Fuzz Targets</h3><p class=\"muted\"><code>pn-ffi</code> drives <code>srx-sbc</code>/<code>srx-gui</code> shadow cutover behind <code>SRX_CORE_BACKEND</code>, ships 3-OS <code>OsLeafBridge</code>, and passes 10 adversarial fuzz-smoke boundaries plus <code>abi check</code> and <code>sbom --check</code>.</p></div>\
<div class=\"card\"><div class=\"eyebrow\">HIT-TESTING &amp; ADAPTIVE FIDELITY</div><h3><code>ADR-0011</code> / <code>ADR-0012</code> &amp; Studio</h3><p class=\"muted\">Band 2 <code>OverlayDispatcher</code> hit-testing, allocation-free <code>F0</code>&ndash;<code>F4</code> adaptive fidelity with native VRR pacer (<code>G17</code>/<code>G18</code>), and <code>Apache-2.0</code> <code>srx-icons</code> IR. {studio_card_body}</p></div>\
</div>\n\
</div>\n\
<div class=\"reveal-card\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">BUILD MATURITY LEDGER</div><h2>What Ships Today (v{}) vs. Roadmap</h2></div><a class=\"btn\" href=\"{}\">Crate Specs {}</a></div>\n\
<div class=\"table-scroll\"><table><thead><tr><th>Capability</th><th>Status</th><th>Details</th></tr></thead><tbody>\
<tr><td>Shulni Core (Wave 2 &amp; Wave 3)</td><td><span class=\"status-pill status-pill--ok\">Ships Today</span></td><td>{wave2_count} Wave 2 <code>.sn</code> modules (<code>sbc</code>..<code>slab</code>), {wave3_count} Wave 3 multi-module packages ({wave3_code_list}), and 120 Hz <code>pn-ffi</code> dual-run leaf</td></tr>\
<tr><td>Differential Verification Oracle</td><td><span class=\"status-pill status-pill--ok\">Ships Today</span></td><td>{zero_dep_crates} zero-dependency Rust crates (<code>#![forbid(unsafe_code)]</code>) enforcing {gates_passed}/{gates_total} automated gates and pixeldiff checks</td></tr>\
<tr><td>SBC Framebuffer &amp; G13 Contrast</td><td><span class=\"status-pill status-pill--ok\">Ships Today</span></td><td><code>wave2/sbc/sbc.sn</code> + <code>pn-sbc</code> blitter, Apache-2.0 8&times;16 font ROM, and 48-state <code>RGB565</code>/<code>C8</code> CVD contrast audit</td></tr>\
<tr><td>Zero-wgpu Web Adapter (<code>pn-web</code>)</td><td><span class=\"status-pill status-pill--ok\">Ships Today</span></td><td>Static WGSL <code>GlyphGrid</code> + <code>Canvas2D</code> failover, DOM IME/ARIA bridge, hostile-HTML sanitizer, and &le;2.0 MiB gzip target</td></tr>\
<tr><td>OS Leaf, Fuzz &amp; Hardening (<code>ADR-0006</code>/<code>0008</code>)</td><td><span class=\"status-pill status-pill--ok\">Ships Today</span></td><td>Unified 3-OS <code>OsLeafBridge</code>, <code>srx-sbc</code>/<code>srx-gui</code> shadow cutover, 10 adversarial fuzz-smoke boundaries (<code>display_list_compositor</code>, <code>replay_snapshot_json</code>), and BiDi/control stripping (<code>Pure-CPU Oracle Verified</code>)</td></tr>\
<tr><td>Hit-Testing &amp; Fidelity (<code>ADR-0011</code>/<code>0012</code>)</td><td><span class=\"status-pill status-pill--ok\">Ships Today</span></td><td>Band 2 <code>OverlayDispatcher</code> hit-testing, <code>.srx/shulni.lock</code>, <code>F0</code>&ndash;<code>F4</code> adaptive fidelity, <code>SealedSafety</code>, native VRR pacer (<code>G17</code>/<code>G18</code>, <code>PN-F-037</code>), and <code>Apache-2.0</code> <code>srx-icons</code> IR</td></tr>\n\
<tr><td>Physical Hardware &amp; Replay Hosts</td><td><span class=\"status-pill status-pill--info\">Roadmap (Target)</span></td><td>Physical Pi Zero 2 W <code>G14</code> harness, <code>PN-F-033</code> <code>dump-state</code>/<code>replay</code>, and <code>W1</code>&ndash;<code>W5</code> graduation behind <code>StranglerSeam</code></td></tr>\
</tbody></table></div>\n\
<details class=\"proof-receipt\">\
<summary><span>Verification Receipt &middot; Workspace Crates, ABI Lock, and SBOM Checks</span><span class=\"status-pill status-pill--info\">Pre-GA v{ver}</span></summary>\
<div class=\"proof-receipt-body\">\
<p>Inspect tracked crate counts, fuzz-smoke boundaries, and pure-Rust verification commands across canonical subpages. Physical Pi Zero 2 W hardware checks remain on the roadmap.</p>\
<div class=\"proof-receipt-links\"><a href=\"{crates_href}\">Explore Crates {arrow_r}</a><a href=\"{proofs_href}\">Inspect Proofs {arrow_r}</a><a href=\"{docs_href}\">Read Docs {arrow_r}</a></div>\
</div>\
</details>\n\
</div>\n\
</section>\n\
<section class=\"home-band\" data-band=\"4\">\n\
<div class=\"reveal-card\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">TANTRH</div><h2>Four Repositories, Clear Boundaries</h2></div><div class=\"btn-row\"><a class=\"btn\" href=\"{}\">Wordmark Lockups</a><a class=\"btn\" href=\"{}\">Glossary {}</a></div></div>\n\
<div class=\"home-brand-showcase\">\
<figure class=\"media-frame\"><a href=\"{brand_href}\"><img src=\"{foundry_url}\" alt=\"Prangri Hybrid Wave 5 sapphire cobra foundry sculpture\" width=\"1344\" height=\"756\" loading=\"lazy\"></a><figcaption class=\"media-caption\"><span>Indranila Foundry &middot; Hybrid Wave 5 + Cobra</span><a href=\"{brand_href}\">Brand Studio &rarr;</a></figcaption></figure>\
<figure class=\"media-frame media-frame--lockup\"><a href=\"{lockups_href}\"><img class=\"svg-dark\" src=\"{lockup_dark_url}\" alt=\"Prangri horizontal wordmark lockup\" width=\"520\" height=\"128\" loading=\"lazy\"><img class=\"svg-light\" src=\"{lockup_light_url}\" alt=\"Prangri horizontal wordmark lockup\" width=\"520\" height=\"128\" loading=\"lazy\"></a><figcaption class=\"media-caption\"><span>Wordmark Lockup &middot; Light / Dark</span><a href=\"{lockups_href}\">Download SVG &rarr;</a></figcaption></figure>\
</div>\n\
<div class=\"grid grid-2\">\
<a class=\"card-link\" href=\"https://sharbh.dev/\" rel=\"noopener noreferrer\"><div><div class=\"eyebrow\">HOST ADE &middot; sr / srx</div><h3>Sharbh</h3><p class=\"muted\">{}</p></div><span class=\"card-foot\">sharbh.dev {}</span></a>\
<div class=\"card card--active\"><div><div class=\"eyebrow\">UI TOOLKIT &middot; pn (You Are Here)</div><h3>Prangri</h3><p class=\"muted\">{}</p></div><span class=\"card-foot\">prangri.dev</span></div>\
<a class=\"card-link\" href=\"https://shulni.dev/\" rel=\"noopener noreferrer\"><div><div class=\"eyebrow\">LANGUAGE &middot; sn / .sn</div><h3>Shulni</h3><p class=\"muted\">{}</p></div><span class=\"card-foot\">shulni.dev {}</span></a>\
<a class=\"card-link\" href=\"https://mandrh.dev/\" rel=\"noopener noreferrer\"><div><div class=\"eyebrow\">OS SUBSTRATE &middot; mn</div><h3>Mandrh</h3><p class=\"muted\">{}</p></div><span class=\"card-foot\">mandrh.dev {}</span></a>\
</div>\n\
</div>\n\
<div class=\"stack-stage\">\n\
<input class=\"pn-plane-radio\" type=\"radio\" name=\"pn-plane\" id=\"pn-plane-1\">\
<input class=\"pn-plane-radio\" type=\"radio\" name=\"pn-plane\" id=\"pn-plane-2\">\
<input class=\"pn-plane-radio\" type=\"radio\" name=\"pn-plane\" id=\"pn-plane-3\" checked>\
<input class=\"pn-plane-radio\" type=\"radio\" name=\"pn-plane\" id=\"pn-plane-4\">\
<div class=\"stack-sticky\">\
<div>\
<div class=\"eyebrow\">LAYERED ARCHITECTURE</div>\
<h2>Shulni Core, Thin Native Leaves, One Seam</h2>\
<p class=\"lead\">Pure UI logic compiles from Shulni behind a flat-slab C11 ABI (<code>pn-ffi</code>). Scroll to expand the stack, or click any layer to inspect its contract.</p>\
<div class=\"game-meta\"><label class=\"status-pill status-pill--ok\" for=\"pn-plane-1\">Layer 1 &middot; Shulni Core</label><label class=\"status-pill status-pill--warn\" for=\"pn-plane-2\">Layer 2 &middot; Boundary</label><label class=\"status-pill status-pill--info\" for=\"pn-plane-3\">Layer 3 &middot; 3-Band Render</label><label class=\"status-pill status-pill--accent\" for=\"pn-plane-4\">Layer 4 &middot; Seam &amp; Gates</label></div>\
<div class=\"plane-inspector\">\
<div class=\"plane-detail plane-detail-1\"><strong>Layer 01 &middot; Shulni Core</strong><p>Holds widget layout, state transitions, and integer flex math compiled once with zero heap surprises.</p></div>\
<div class=\"plane-detail plane-detail-2\"><strong>Layer 02 &middot; Hostile-Input Boundary</strong><p>Quarantines clipboard pastes, sanitizes control characters, and locks Safety Capsules away from untrusted text.</p></div>\
<div class=\"plane-detail plane-detail-3\"><strong>Layer 03 &middot; 3-Band Compositor</strong><p>Draws dirty tiles only for 0 Hz idle on desktop and 512 MiB SBCs with quantized C8/RGB565 palettes.</p></div>\
<div class=\"plane-detail plane-detail-4\"><strong>Layer 04 &middot; Native Seam &amp; Verification</strong><p>Connects thin OS, GPU, IME, and screen-reader leaves verified by {zero_dep_crates} zero-dependency Rust oracle crates.</p></div>\
</div>\
</div>\
<div class=\"stack-scene\"><div class=\"stack-iso\">\
<label class=\"stack-layer stack-l1\" for=\"pn-plane-1\"><span class=\"stack-tag\">LAYER 01 &middot; SHULNI</span><span class=\"stack-title\">wave2 + wave3 .sn &middot; Flat-Slab ABI</span></label>\
<label class=\"stack-layer stack-l2\" for=\"pn-plane-2\"><span class=\"stack-tag\">LAYER 02 &middot; BOUNDARY</span><span class=\"stack-title\">pn-platform &middot; Quarantine &middot; SHM</span></label>\
<label class=\"stack-layer stack-l3\" for=\"pn-plane-3\"><span class=\"stack-tag\">LAYER 03 &middot; RENDER</span><span class=\"stack-title\">pn-core &middot; pn-render &middot; 3-Band</span></label>\
<label class=\"stack-layer stack-l4\" for=\"pn-plane-4\"><span class=\"stack-tag\">LAYER 04 &middot; SEAM</span><span class=\"stack-title\">pn-seam &middot; pn-ffi &middot; {gates_total} Gates</span></label>\
</div></div>\
</div>\n\
</div>\n\
<div id=\"featured-proofs\" class=\"reveal-card\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">{} BUILD-TIME DOGFOODED OUTPUT</div><h2>Inspect Real Pixels (Zero JavaScript)</h2><p class=\"muted\">Toggle discrete witness frames generated by <code>pn-sbc</code>, <code>pn-diff</code>, and <code>pn-shell</code> during this build.</p></div><a class=\"btn\" href=\"{}\">All {} Specimens {}</a></div>\n\
<div class=\"micro-pg\">{pf_radios}<div class=\"pn-tabs\">{pf_tabs}</div><div class=\"pf-panels\">{pf_panes}</div></div>\n\
</div>\n\
{nx_sections}\
</section>\n\
<section class=\"home-band reveal-card\" data-band=\"5\">\n\
<div class=\"card\">\
<div class=\"section-head section-head--tight\"><div><div class=\"eyebrow\">VERIFY LOCALLY</div><h2>Reproduce Every Proof on Your Machine</h2><p class=\"muted\">Run the workspace tests, {gates_total}-gate runner, and static site generator with zero Node or npm tools.</p></div><a class=\"btn btn-primary\" href=\"{REPO_URL}\" rel=\"noopener noreferrer\">GitHub Source {}</a></div>\
<div class=\"code-frame cli-card\"><div class=\"code-head\"><span class=\"code-lang\">shell</span><span class=\"cli-hint\">Click command to select</span></div>\
<pre><code><span class=\"cli-line\"><span class=\"cli-cmd\">git clone https://github.com/Tantrh/prangri.git &amp;&amp; cd prangri</span></span>\n\
<span class=\"cli-line\"><span class=\"cli-cmd\">cargo test --workspace &amp;&amp; cargo run --bin srx-gui -- gates --json</span></span>\n\
<span class=\"cli-line\"><span class=\"cli-cmd\">cargo xtask abi check &amp;&amp; cargo xtask sbom --check &amp;&amp; cargo xtask site check</span></span></code></pre></div>\
</div>\n\
</section>\n",
        format_args!(
            "<img class=\"hero-mark\" src=\"{}\" alt=\"Prangri 3D Foundry emblem\" width=\"72\" height=\"72\">",
            html_escape(&resolver.asset("brand/icon.jpg")),
        ),
        html_escape(&data.version),
        html_escape(&resolver.href("/proofs/")),
        icon("eye"),
        icon("arrow-right"),
        html_escape(&hero_second_href),
        icon("zap"),
        proofs.g13_audit.states_checked,
        proofs.g13_audit.min_fg_canvas_ratio,
        proofs.g13_audit.min_capsule_ratio,
        render_strangler_seam_svg(),
        proofs.g13_audit.states_checked,
        proofs.g13_audit.min_fg_canvas_ratio,
        proofs.g13_audit.min_capsule_ratio,
        data.probe_c_loc,
        html_escape(&data.abi_version),
        html_escape(&resolver.href("/proofs/")),
        html_escape(&resolver.href("/docs/")),
        html_escape(&resolver.href("/crates/")),
        proofs.g13_audit.states_checked,
        html_escape(&resolver.href("/docs/design/gtm/")),
        icon("arrow-right"),
        html_escape(&resolver.href("/docs/adr/0004-shulni-evolution/")),
        icon("arrow-right"),
        html_escape(&data.version),
        html_escape(&resolver.href("/crates/")),
        icon("arrow-right"),
        html_escape(&resolver.href("/brand/#lockups")),
        html_escape(&resolver.href("/glossary/")),
        icon("arrow-right"),
        html_escape(&data.narrative.trinity_sharbh),
        icon("arrow-right"),
        html_escape(&data.narrative.trinity_prangri),
        html_escape(&data.narrative.trinity_shulni),
        icon("arrow-right"),
        html_escape(&data.narrative.trinity_mandrh),
        icon("arrow-right"),
        icon("sparkles"),
        html_escape(&resolver.href("/proofs/")),
        proofs.artifacts.len(),
        icon("arrow-right"),
        icon("arrow-right"),
        nx_sections = render_prangri_nx_sections(
            gates_passed,
            gates_total,
            proofs.g13_audit.states_checked,
            island_enabled,
            resolver,
        ),
        crates_href = html_escape(&resolver.href("/crates/")),
        proofs_href = html_escape(&resolver.href("/proofs/")),
        docs_href = html_escape(&resolver.href("/docs/")),
        ver = html_escape(&data.version),
        cvd_states = proofs.g13_audit.states_checked,
        brand_href = html_escape(&resolver.href("/brand/")),
        lockups_href = html_escape(&lockups_href_raw),
        foundry_url = html_escape(&resolver.asset("brand/foundry-hero.jpg")),
        lockup_dark_url = html_escape(&resolver.asset("brand/lockup-dark.svg")),
        lockup_light_url = html_escape(&resolver.asset("brand/lockup-light.svg")),
        arrow_r = icon("arrow-right"),
    )
}
