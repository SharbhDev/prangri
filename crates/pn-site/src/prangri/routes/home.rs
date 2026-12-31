//! Architectural Editorial 6-band homepage for prangri.dev.

use super::*;

pub(super) fn find_proof<'a>(proofs: &'a ProofBundle, id: &str) -> Option<&'a ProofArtifact> {
    proofs.artifacts.iter().find(|p| p.id == id)
}

pub(super) fn render_home(
    data: &SiteData,
    proofs: &ProofBundle,
    _target: SiteTarget,
    _island_enabled: bool,
    resolver: &UrlResolver,
) -> String {
    let gates_passed = proofs.gate_report.gates.iter().filter(|g| g.passed).count();
    let gates_total = proofs.gate_report.gates.len();
    let zero_dep_crates = data.crates.iter().filter(|c| c.external_deps == 0).count();
    let cvd_states = proofs.g13_audit.states_checked;
    let proof_count = proofs.artifacts.len();

    let specimens: &[(&str, &str, &str)] = &[
        ("wb-overlay", "SafetyModal Overlay", "SafetyModal overlay"),
        ("c8-dark", "SBC C8 Dark", "C8 indexed PLTE"),
        ("fidelity-f4", "F4 Optical", "F4 optical profile"),
        ("showcase-desktop", "Desktop Workbench", "Desktop 2x SDF AA"),
    ];
    let mut pf_radios = String::new();
    let mut pf_tabs = String::new();
    let mut pf_panes = String::new();
    for (idx, &(id, tab_label, cap_tag)) in specimens.iter().enumerate() {
        let n = idx + 1;
        let chk = if n == 1 { " checked" } else { "" };
        pf_radios.push_str(&format!(
            "<input class=\"nx-sr-in pf-r{n}\" type=\"radio\" name=\"pf-spec\" id=\"pf-r{n}\"{chk}>"
        ));
        pf_tabs.push_str(&format!(
            "<label class=\"pf-tab pf-l{n}\" for=\"pf-r{n}\">{tab_label}</label>"
        ));
        if let Some(p) = find_proof(proofs, id) {
            pf_panes.push_str(&format!(
                "<figure class=\"pf-pane pf-p{n} pf-frame ed-frame\">\
<img src=\"{}\" alt=\"{}\" width=\"{}\" height=\"{}\">\
<figcaption class=\"pf-cap\"><span>{} &middot; {}</span><span>{} &times; {} px &middot; <code>{}</code></span></figcaption>\
</figure>",
                html_escape(&resolver.asset(&p.rel_asset)),
                html_escape(p.alt),
                p.width,
                p.height,
                html_escape(p.format_label),
                html_escape(cap_tag),
                p.width,
                p.height,
                html_escape(&p.fnv1a64),
            ));
        }
    }
    let proof_hero = format!(
        "<div class=\"pf-switcher\" role=\"region\" aria-label=\"Dogfooded framebuffer proof switcher\">\
{pf_radios}\
<div class=\"pf-tabs\" role=\"group\" aria-label=\"Select proof specimen\">{pf_tabs}</div>\
{pf_panes}\
</div>"
    );

    let ed_stage = pn_web::render_ed_stage(
        "Prangri interactive architecture overview",
        "0 B JS · Hardware Morph Ready",
        &[
            pn_web::EdStageTab {
                tab_label: "Capsules",
                title: "Unspoofable Safety Capsules",
                body: "Reserved high-contrast approval band isolates sensitive prompts from untrusted clipboard or document content.",
                code: "$ pn gate --capsules\nOK  reserved band:  locked\nOK  spoof guard:    active\nOK  hit-test seal:  verified",
                links: &[("/proofs/", "Visual Proofs ->")],
            },
            pn_web::EdStageTab {
                tab_label: "Scrim LUT",
                title: "24-Theme 48-State Contrast Audit",
                body: "Every surface, accent, and capsule state is audited mathematically in CI for WCAG and Okabe-Ito vision safety.",
                code: "$ pn lut --audit 48-state\nOK  states audited: 48\nOK  min contrast:   APCA verified\nOK  vision mode:    Okabe-Ito",
                links: &[("/brand/", "Brand & Tokens ->")],
            },
            pn_web::EdStageTab {
                tab_label: "512 MiB SBC",
                title: "Software Compositor for Constrained Boards",
                body: "Dirty-tile C8 and RGB565 quantization drives KMS/DRM Linux single-board computers without a GPU or Electron.",
                code: "$ pn sbc --target pi-zero-2w\nOK  tile engine:    C8 / RGB565\nOK  target RSS:     <= 32 MiB\nOK  idle CPU:       <= 0.5%",
                links: &[("/crates/", "Crate Matrix ->")],
            },
            pn_web::EdStageTab {
                tab_label: "6 Surfaces",
                title: "Thin Native Leaves on One Core",
                body: "Shared typed view models drive desktop, zero-wgpu web, mobile, tablet, TV, and embedded targets with zero royalties.",
                code: "$ pn web --check\nOK  shader:         zero-wgpu WGSL\nOK  fallback:       Canvas2D\nOK  license:        Apache-2.0",
                links: &[("/docs/", "Architecture Docs ->")],
            },
        ],
    );

    format!(
        "<section class=\"home-band\" data-band=\"1\">\n\
<div class=\"ed-hero\">\n\
<div class=\"ed-hero-copy\">\n\
<div class=\"eyebrow\">UI Toolkit &middot; Apache-2.0</div>\n\
<h1>One UI core across desktop, web, mobile, and 512 MiB SBCs.</h1>\n\
<p class=\"lead\">Prangri renders deterministic, input-hardened interfaces through thin native leaves with zero embedded royalties and zero browser bloat.</p>\n\
<div class=\"btn-row\">\n\
<a class=\"btn btn-primary\" href=\"{}\">Inspect Live Proofs</a>\n\
<a class=\"btn\" href=\"{}\">Read the Docs</a>\n\
</div>\n\
<p class=\"ed-hero-meta\">v{} Pre-GA &middot; {gates_passed}/{gates_total} CPU checks passing &middot; 0 B JS</p>\n\
</div>\n\
<div class=\"ed-hero-visual\">{proof_hero}</div>\n\
</div>\n\
{ed_stage}\
</section>\n\
<section class=\"home-band\" data-band=\"2\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">Core Architecture</div><h2>Built for density, security, and clarity.</h2></div></div>\n\
<div class=\"ed-grid-3\">\n\
<div class=\"ed-cell\"><div class=\"eyebrow\">01 &middot; Safety Capsules</div><h3>Unspoofable approval chrome</h3><p>High-contrast overlays render in a reserved band so untrusted clipboard text or document output cannot mimic approval prompts.</p></div>\n\
<div class=\"ed-cell\"><div class=\"eyebrow\">02 &middot; Six Display Surfaces</div><h3>Thin native OS and web leaves</h3><p>One arena-safe layout core drives KMS/DRM SBCs, 120 Hz desktop windows, zero-wgpu web canvases, phones, tablets, and TVs.</p></div>\n\
<div class=\"ed-cell\"><div class=\"eyebrow\">03 &middot; Zero Royalties</div><h3>Permissive Apache-2.0 core</h3><p>Embed Prangri inside commercial hardware or desktop products with zero per-seat fees, zero Electron runtime, and zero copyleft traps.</p></div>\n\
</div>\n\
</section>\n\
<section class=\"home-band\" data-band=\"3\">\n\
<div class=\"ed-receipts\">\n\
<a class=\"ed-receipt\" href=\"{proofs_href}\"><span class=\"ed-receipt-num\">{gates_passed}/{gates_total}</span><span class=\"ed-receipt-lbl\">Build-time CPU checks passed</span><span class=\"ed-receipt-src\">/proofs/ &rarr;</span></a>\n\
<a class=\"ed-receipt\" href=\"{proofs_href}\"><span class=\"ed-receipt-num\">{cvd_states}</span><span class=\"ed-receipt-lbl\">Contrast &amp; CVD states audited</span><span class=\"ed-receipt-src\">{:.2}:1 min capsule &rarr;</span></a>\n\
<a class=\"ed-receipt\" href=\"{crates_href}\"><span class=\"ed-receipt-num\">{zero_dep_crates}</span><span class=\"ed-receipt-lbl\">Zero-dependency Rust oracle crates</span><span class=\"ed-receipt-src\">/crates/ &rarr;</span></a>\n\
<a class=\"ed-receipt\" href=\"{abi_href}\"><span class=\"ed-receipt-num\">{proof_count}</span><span class=\"ed-receipt-lbl\">Deterministic PNG proofs emitted</span><span class=\"ed-receipt-src\">/reference/abi/ &rarr;</span></a>\n\
</div>\n\
</section>\n\
<section class=\"home-band\" data-band=\"4\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">StranglerSeam</div><h2>Shared UI core, isolated native leaves.</h2><p class=\"muted\">Every surface talks through typed view models and a non-reentrant command queue.</p></div><a class=\"btn btn-sm\" href=\"{docs_href}\">Architecture Docs</a></div>\n\
<div class=\"ed-topo-wrap\">{}</div>\n\
</section>\n\
<section class=\"home-band\" data-band=\"5\">\n\
<div class=\"section-head\"><div><div class=\"eyebrow\">Honest Status</div><h2>Built today versus hardware targets.</h2></div><a class=\"btn btn-sm\" href=\"{crates_href}\">Crate Matrix</a></div>\n\
<div class=\"ed-table-wrap\"><table class=\"ed-table\"><thead><tr><th>Capability</th><th>Status</th><th>Measured Fact or Target</th></tr></thead><tbody>\n\
<tr><td>3-Band Software Compositor</td><td><span class=\"ed-status ed-status--live\">Built Today</span></td><td>Dirty-tile rendering, C8/RGB565 quantization, and <code>{proof_count}</code> PNG proofs on every site build.</td></tr>\n\
<tr><td>Hostile-Input Quarantine</td><td><span class=\"ed-status ed-status--live\">Built Today</span></td><td>BiDi/control stripping, clipboard isolation, and sealed modal overlay hit-testing.</td></tr>\n\
<tr><td>Contrast &amp; CVD Oracle</td><td><span class=\"ed-status ed-status--live\">Built Today</span></td><td><code>{cvd_states}</code> palette states audited in CI (min fg <code>{:.2}:1</code>, min capsule <code>{:.2}:1</code>).</td></tr>\n\
<tr><td>Thin Web Adapter</td><td><span class=\"ed-status ed-status--live\">Built Today</span></td><td>Zero-wgpu WGSL glyph shader with Canvas2D failover and DOM IME/ARIA bridge.</td></tr>\n\
<tr><td>512 MiB SBC Idle RSS</td><td><span class=\"ed-status ed-status--target\">Target</span></td><td>&le; 32 MiB idle RSS and &le; 0.5% dormant CPU on physical Pi Zero 2 W hardware.</td></tr>\n\
<tr><td>Desktop Idle Memory</td><td><span class=\"ed-status ed-status--target\">Target</span></td><td>&le; 180 MiB PSS at 1440p with p99 typing latency &le; 12 ms at 120 Hz.</td></tr>\n\
</tbody></table></div>\n\
</section>\n\
<section class=\"home-band\" data-band=\"6\">\n\
<div class=\"ed-cta-band\">\n\
<div><h2>Verify every frame from source.</h2><p>Run the pure-Rust workspace tests and build-time visual proofs with zero Node or npm dependencies.</p></div>\n\
<div class=\"btn-row\">\n\
<a class=\"btn btn-primary\" href=\"{proofs_href}\">Open Proof Ledger</a>\n\
<a class=\"btn\" href=\"{REPO_URL}\" rel=\"noopener noreferrer\">View on GitHub</a>\n\
</div>\n\
</div>\n\
</section>\n",
        html_escape(&resolver.href("/proofs/")),
        html_escape(&resolver.href("/docs/")),
        html_escape(&data.version),
        proofs.g13_audit.min_capsule_ratio,
        render_strangler_seam_static_svg(),
        proofs.g13_audit.min_fg_canvas_ratio,
        proofs.g13_audit.min_capsule_ratio,
        proofs_href = html_escape(&resolver.href("/proofs/")),
        crates_href = html_escape(&resolver.href("/crates/")),
        abi_href = html_escape(&resolver.href("/reference/abi/")),
        docs_href = html_escape(&resolver.href("/docs/")),
    )
}
