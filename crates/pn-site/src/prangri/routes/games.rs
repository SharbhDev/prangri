//! Studio and arcade game pages.

use super::*;

pub(super) fn render_studio_page(
    proofs: &ProofBundle,
    island_enabled: bool,
    resolver: &UrlResolver,
) -> String {
    let fallback_img = match find_proof(proofs, "c8-dark") {
        Some(p) => format!(
            "<img class=\"proof-img\" src=\"{}\" alt=\"{}\" width=\"{}\" height=\"{}\">",
            html_escape(&resolver.asset(&p.rel_asset)),
            html_escape(p.alt),
            p.width,
            p.height,
        ),
        None => String::new(),
    };
    let mut theme_opts = String::new();
    for (idx, theme) in pn_sbc::ALL_THEMES.iter().enumerate() {
        let sel = if *theme == pn_sbc::SbcThemeId::PrangriDark {
            " selected"
        } else {
            ""
        };
        theme_opts.push_str(&format!(
            "<option value=\"{idx}\"{sel}>{}</option>",
            html_escape(theme.slug())
        ));
    }
    let canvas_html = if island_enabled {
        "<canvas id=\"studio-canvas\" class=\"nx-island-canvas\" width=\"640\" height=\"360\" aria-hidden=\"true\"></canvas>"
    } else {
        ""
    };
    let initial_status = if island_enabled {
        "Initializing SRI-pinned pn-island WASM studio (0 Hz idle)..."
    } else {
        "Static build (0 B JS / 0 B WASM). Rebuild with --island-dir to activate live Canvas2D rendering."
    };
    format!(
        "<!--email_off-->\n<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">Play</a> / Live Studio</p>\n\
<div class=\"eyebrow\">WAVE 2A &middot; EVENT-DRIVEN RUST-WASM ISLAND &middot; 0 HZ IDLE</div>\n\
<h1>Prangri Live SBC Studio</h1>\n\
<p class=\"lead\">Runs the real pure-Rust <code>pn-sbc</code> framebuffer engine inside a sandboxed WebAssembly island with zero <code>requestAnimationFrame</code> loops. Switch themes, CVD bank, pixel format, risk tier, or live pixeldiff heatmap.</p>\n\
<div class=\"nx-island-stage\">\n\
<div id=\"studio-stage\" class=\"studio-canvas-wrap\">{canvas_html}\
<div class=\"studio-fallback\">{fallback_img}<p class=\"muted\">Build-time static proof frame from <code>pn-sbc</code> (PrangriDark C8 PLTE). Zero <code>&lt;noscript&gt;</code> tags used.</p></div>\
</div>\n\
<div class=\"nx-island-controls\">\n\
<label class=\"studio-field\" for=\"st-surf\">Surface<select id=\"st-surf\" class=\"studio-select\"><option value=\"0\" selected>SBC (640x360 Pixel)</option><option value=\"1\">Desktop (1280x720 DPR)</option><option value=\"2\">Web (1280x720 DPR)</option></select></label>\n\
<label class=\"studio-field\" for=\"st-theme\">Theme (24 Tantrh Palettes)<select id=\"st-theme\" class=\"studio-select\">{theme_opts}</select></label>\n\
<label class=\"studio-check\" for=\"st-cvd\"><input type=\"checkbox\" id=\"st-cvd\"><span>CVD-Safe Bank (16..32)</span></label>\n\
<label class=\"studio-field\" for=\"st-fmt\">Pixel Format<select id=\"st-fmt\" class=\"studio-select\"><option value=\"0\" selected>C8 Indexed PLTE</option><option value=\"1\">RGB565 (5-6-5)</option></select></label>\n\
<label class=\"studio-field\" for=\"st-risk\">Safety Capsule Risk Tier<select id=\"st-risk\" class=\"studio-select\"><option value=\"0\">Low</option><option value=\"1\">Medium</option><option value=\"2\" selected>High</option><option value=\"3\">Blocked</option></select></label>\n\
<label class=\"studio-field\" for=\"st-view\">View Mode<select id=\"st-view\" class=\"studio-select\"><option value=\"0\" selected>Live Framebuffer</option><option value=\"1\">Normal vs. CVD Pixeldiff Heatmap</option><option value=\"2\">SafetyCapsuleCard BiDi/C0 Sanitization</option><option value=\"3\">OverlayDispatcher Band 2 Hit-Test (ADR-0010)</option><option value=\"4\">Adaptive Fidelity F0-F5 Policy (ADR-0011)</option></select></label>\n\
<div class=\"nx-studio-actions\" role=\"group\" aria-label=\"Overlay Band 2 Probes\"><button type=\"button\" class=\"btn nx-studio-btn\" data-probe-x=\"90\" data-probe-y=\"120\">WebView Scrim (90,120)</button><button type=\"button\" class=\"btn nx-studio-btn\" data-probe-x=\"320\" data-probe-y=\"164\">SafetyModal Card (320,164)</button><button type=\"button\" class=\"btn nx-studio-btn\" data-probe-x=\"520\" data-probe-y=\"110\">Tooltip Scrim (520,110)</button></div>\n\
<div class=\"nx-studio-actions\" role=\"group\" aria-label=\"Adaptive Fidelity Tiers\"><button type=\"button\" class=\"btn nx-studio-btn\" data-fidelity=\"0\">F0</button><button type=\"button\" class=\"btn nx-studio-btn\" data-fidelity=\"1\">F1</button><button type=\"button\" class=\"btn nx-studio-btn\" data-fidelity=\"2\">F2</button><button type=\"button\" class=\"btn nx-studio-btn\" data-fidelity=\"3\">F3</button><button type=\"button\" class=\"btn nx-studio-btn\" data-fidelity=\"4\">F4</button><button type=\"button\" class=\"btn nx-studio-btn\" data-fidelity=\"5\">F5</button></div>\n\
<div class=\"nx-studio-actions\"><button type=\"button\" class=\"btn nx-studio-btn\" id=\"studio-copy\">Copy Permalink</button><button type=\"button\" class=\"btn nx-studio-btn\" id=\"studio-reset\">Reset Defaults</button></div>\n\
<output id=\"studio-status\" class=\"nx-studio-banner\" data-state=\"ok\" aria-live=\"polite\">{initial_status}</output>\n\
<a class=\"btn\" href=\"{}\">Back to Arcade Hub</a>\n\
</div>\n</div>\n\
<section class=\"reveal-card\" aria-label=\"Native OS bridge proof card\">\n\
<div class=\"eyebrow\"><span class=\"status-pill status-pill--info\">Real pn-core Policy + Software Framebuffer &middot; Native GPU VRR &amp; OS Bridges Run Locally</span> &middot; 0 B JS Proof Card</div>\n\
<h2>3-OS OsLeafBridge, SRX_CORE_BACKEND, and 120 Hz Dual-Run Leaf</h2>\n\
<p class=\"muted\">Browser studio executes the pure-Rust <code>pn-sbc</code> framebuffer engine, <code>pn-core</code> overlay/fidelity policy, and hostile-paste BiDi/C0 sanitizer directly. Native OS windowing bridges and GPU VRR run locally outside the browser.</p>\n\
<div class=\"table-scroll\"><table><thead><tr><th>Boundary</th><th>Contract</th><th>Details</th></tr></thead><tbody>\
<tr><td><code>OsLeafBridge</code> (ADR-0008)</td><td>3-OS native leaf adapters</td><td>macOS, Linux, and Windows host surfaces</td></tr>\
<tr><td><code>SRX_CORE_BACKEND</code></td><td>Explicit backend selection</td><td>Fail-closed switching without silent fallback</td></tr>\
<tr><td><code>pn-ffi</code> Dual-Run Leaf</td><td>120 Hz frame handoff</td><td>Bounded C-ABI surface between Sharbh and Prangri</td></tr>\
<tr><td><code>OverlayDispatcher</code> Band 2 (ADR-0010)</td><td>Sealed <code>SafetyModal</code> scrim rejects lower-layer clicks</td><td>Live in View Mode 3 via click &amp; keyboard probes</td></tr>\
<tr><td><code>FidelityProfile</code> <code>F0</code>&ndash;<code>F5</code> (ADR-0011)</td><td>Deterministic shadow, scrim, vibrancy, optical shader, and motion gates</td><td>Live in View Mode 4 (simulated software framebuffer)</td></tr>\
<tr><td>Trojan-Source Sanitizer</td><td>Blocks <code>U+202E</code>, <code>U+200B</code>, and C0 escapes</td><td>Active in View Mode 2 via <code>sanitize_paste_bytes</code></td></tr>\\
</tbody></table></div>\n\
</section>\n{flow_svg}<!--/email_off-->\n",
        html_escape(&resolver.href("/")),
        html_escape(&resolver.href("/play/")),
        html_escape(&resolver.href("/play/")),
        flow_svg = crate::core::nx::render_flow(&crate::core::nx::NxFlow {
            id: "pn-flow",
            aria_label: "Prangri SBC rendering pipeline",
            nodes: &[
                crate::core::nx::NxFlowNode {
                    id: "pn-f1",
                    eyebrow: "01 Palette",
                    title: "Theme & CVD",
                    sub: "PrangriDark",
                    tone: crate::core::nx::NxTone::Info,
                },
                crate::core::nx::NxFlowNode {
                    id: "pn-f2",
                    eyebrow: "02 Format",
                    title: "Pixel Format",
                    sub: "C8 Indexed PLTE",
                    tone: crate::core::nx::NxTone::Accent,
                },
                crate::core::nx::NxFlowNode {
                    id: "pn-f3",
                    eyebrow: "03 Capsule",
                    title: "Risk Tier",
                    sub: "High",
                    tone: crate::core::nx::NxTone::Warn,
                },
                crate::core::nx::NxFlowNode {
                    id: "pn-f4",
                    eyebrow: "04 Output",
                    title: "APCA & View",
                    sub: "Live Framebuffer",
                    tone: crate::core::nx::NxTone::Ok,
                },
            ],
        }),
    )
}

pub(super) fn render_arcade_game_page(
    slug: &str,
    arcade_enabled: bool,
    resolver: &UrlResolver,
) -> String {
    let mut switcher =
        String::from("<nav class=\"arcade-switcher\" aria-label=\"Switch arcade game\">");
    for &(s, _gid, lbl, _desc) in ARCADE_TITLES {
        let cur = if s == slug {
            " aria-current=\"page\""
        } else {
            ""
        };
        switcher.push_str(&format!(
            "<a href=\"{}\"{cur}>{lbl}</a>",
            html_escape(&resolver.href(&format!("/play/{s}/")))
        ));
    }
    switcher.push_str("</nav>\n");
    let (title, lead, veil, start_note, start_btn, p0, p1, p2, rule_def, drill_head, cards) =
        match slug {
            "tile" => (
                "TILE: PACER",
                "Coalesce DirtyGrid bursts, batch glyph atlas LRU updates, and hold frames inside 8 ms / 16.67 ms.",
                "VSYNC OVERRUN veil active. Press X or Dismiss Veil.",
                "Press Ignite Pacer to start WebAudio cues and the daily UTC seed.",
                "Ignite Pacer",
                "CoalesceDirtyRows",
                "PinGlyphAtlasLru",
                "CapFrameBudget8Ms",
                "tile.pace(ev) =&gt; dirty_grid &amp;&amp; frame_ms &lt;= 16.67",
                "DirtyGrid &amp; Frame Pacing Check",
                "<div class=\"card\"><h3>1. Overlapping Dirty Rows</h3><p>Coalesce adjacent dirty rects into one blit pass before submitting to the compositor.</p><span class=\"status-pill status-pill--ok\">Action: COALESCE (F/1)</span></div>\n\
<div class=\"card\"><h3>2. Clean Single-Tile Update</h3><p>Pass minimal single-tile invalidations directly inside the 8 ms target window.</p><span class=\"status-pill status-pill--info\">Action: PASS (P/2)</span></div>\n\
<div class=\"card\"><h3>3. Glyph Atlas LRU Spike</h3><p>Batch atlas evictions off the active frame to keep frametimes stable.</p><span class=\"status-pill status-pill--warn\">Action: BATCH (E/3)</span></div>\n\
<div class=\"card\"><h3>4. Idle Redraw Storm</h3><p>Clamp idle redraw timers to 0 Hz when no input or animation runs.</p><span class=\"status-pill status-pill--danger\">Action: COALESCE (F/1)</span></div>\n",
            ),
            "contrast" => (
                "PALETTE: G13",
                "Keep 48-state G13 palettes legible across deutan/protan simulation, RGB565 quantization, and C8 PLTE tables.",
                "RGB565 / CVD COLLISION veil active. Press X or Dismiss Veil.",
                "Press Ignite Auditor to start WebAudio cues and the daily UTC seed.",
                "Ignite Auditor",
                "LockCvdDeltaE",
                "GuardCapsule7To1",
                "PinC8PlteIndex",
                "g13.audit(c) =&gt; delta_e_ok &gt;= 0.12 &amp;&amp; ratio &gt;= 7.0",
                "G13 48-State Contrast &amp; CVD Check",
                "<div class=\"card\"><h3>1. Valid OKLab Pair</h3><p>Pairs clearing delta_e_ok &gt;= 0.12 under simulated CVD pass immediately.</p><span class=\"status-pill status-pill--ok\">Action: VERIFY (P/2)</span></div>\n\
<div class=\"card\"><h3>2. Deutan Collision</h3><p>Remap colliding status tones so alerts never merge under colorblind simulation.</p><span class=\"status-pill status-pill--warn\">Action: REMAP (F/1)</span></div>\n\
<div class=\"card\"><h3>3. RGB565 Rounding Drift</h3><p>Quantize back to safe luminance steps when 16-bit channels collapse contrast.</p><span class=\"status-pill status-pill--info\">Action: QUANTIZE (E/3)</span></div>\n\
<div class=\"card\"><h3>4. SafetyCapsuleCard Ratio</h3><p>Enforce &gt;= 7:1 contrast on security-critical capsule labels.</p><span class=\"status-pill status-pill--danger\">Action: REMAP (F/1)</span></div>\n",
            ),
            "seam" => (
                "SEAM: FAILOVER",
                "Guard StranglerSeam with WebGPU failover, pn-web hostile-HTML sanitization, and 10-foot TV focus grids.",
                "GPU CONTEXT LOST veil active. Press X or Dismiss Veil.",
                "Press Ignite Seam to start WebAudio cues and the daily UTC seed.",
                "Ignite Seam",
                "FallbackSoftwareSbc",
                "StripHostileDom",
                "LockTenFootFocus",
                "seam.route(ev) =&gt; sanitize_html &amp;&amp; sbc_fallback",
                "StranglerSeam &amp; Failover Check",
                "<div class=\"card\"><h3>1. Healthy GPU Frame</h3><p>Route valid WebGpuFailoverState frames directly through the active GPU backend.</p><span class=\"status-pill status-pill--ok\">Action: ROUTE (P/2)</span></div>\n\
<div class=\"card\"><h3>2. Lost GPU Context</h3><p>Switch cleanly to the deterministic software srx-sbc tile renderer.</p><span class=\"status-pill status-pill--warn\">Action: FALLBACK (F/1)</span></div>\n\
<div class=\"card\"><h3>3. Hostile DOM Injection</h3><p>Strip unsafe scripts and event handlers inside pn-web before rendering.</p><span class=\"status-pill status-pill--danger\">Action: SANITIZE (E/3)</span></div>\n\
<div class=\"card\"><h3>4. 10-Foot Focus Grid</h3><p>Keep NormalizedTileGrid navigation deterministic across TV remotes.</p><span class=\"status-pill status-pill--info\">Action: ROUTE (P/2)</span></div>\n",
            ),
            "text" => (
                "GLYPH: ATLAS",
                "Pin hot monospace glyphs in LRU pages, scrub hostile BiDi overrides, and cap font-bomb uploads.",
                "ATLAS THRASH veil active. Press X or Dismiss Veil.",
                "Press Ignite Atlas to start WebAudio cues and the daily UTC seed.",
                "Ignite Atlas",
                "StripBidiOverride",
                "EvictColdPages",
                "CapGlyphSize256",
                "atlas.shape(g) =&gt; bidi_safe &amp;&amp; lru_pin",
                "Glyph Atlas &amp; BiDi Guard Check",
                "<div class=\"card\"><h3>1. Hot Monospace Glyph</h3><p>Keep active code glyphs pinned in the resident LRU atlas page.</p><span class=\"status-pill status-pill--ok\">Action: PIN (P/2)</span></div>\n\
<div class=\"card\"><h3>2. BiDi Override (U+202E)</h3><p>Strip directional override controls before shaping visible text.</p><span class=\"status-pill status-pill--danger\">Action: STRIP (F/1)</span></div>\n\
<div class=\"card\"><h3>3. Cold CJK Fallback Page</h3><p>Evict unused pages off the active frame to avoid thrashing.</p><span class=\"status-pill status-pill--warn\">Action: EVICT (E/3)</span></div>\n\
<div class=\"card\"><h3>4. Font-Bomb Glyph</h3><p>Reject oversized raster requests above the 256 px atlas cap.</p><span class=\"status-pill status-pill--info\">Action: STRIP (F/1)</span></div>\n",
            ),
            "input" => (
                "FOCUS: LOCK",
                "Defend WCAG 2.1.2 keyboard escape, high-contrast 3 px focus rings, and non-reentrant UiIntent queues.",
                "KEYBOARD TRAP veil active. Press X or Dismiss Veil.",
                "Press Ignite Focus Ring to start WebAudio cues and the daily UTC seed.",
                "Ignite Focus Ring",
                "ReleaseModalTrapEsc",
                "EnforceFocusRing3Px",
                "BlockReentrantIntent",
                "focus.trap(ev) =&gt; wcag_212 &amp;&amp; esc_release",
                "WCAG 2.1.2 &amp; UiIntent Queue Check",
                "<div class=\"card\"><h3>1. Clean Landmark Tab Step</h3><p>Move focus deterministically across visible interactive controls.</p><span class=\"status-pill status-pill--ok\">Action: PASS (P/2)</span></div>\n\
<div class=\"card\"><h3>2. Modal Focus Trap</h3><p>Always release focus cleanly when the user presses Esc.</p><span class=\"status-pill status-pill--danger\">Action: RELEASE (F/1)</span></div>\n\
<div class=\"card\"><h3>3. Re-Entrant UiIntent</h3><p>Reject nested UI dispatches inside the non-reentrant intent queue.</p><span class=\"status-pill status-pill--warn\">Action: RELEASE (F/1)</span></div>\n\
<div class=\"card\"><h3>4. 3 px High-Contrast Ring</h3><p>Keep focus outlines unmistakable across keyboard and TV remotes.</p><span class=\"status-pill status-pill--info\">Action: SCOPE (E/3)</span></div>\n",
            ),
            _ => (
                "CAPSULE: OCCLUDE",
                "Defend SafetyCapsuleCard across 3 lanes and 4 waves against clipboard spoofs, clickjack veils, contrast drift, and idle timers.",
                "INV-GUI-08 clickjack popover veil active. Press X or Dismiss Veil.",
                "Press Ignite Crest to start WebAudio cues and the daily UTC seed.",
                "Ignite Crest",
                "LockOverlayZ",
                "QuarantineClipboard",
                "ThrottleIdleZeroHz",
                "seam.check(ev) =&gt; inv_gui_08 &amp;&amp; g13_ok",
                "INV-GUI-08 &amp; Clipboard Quarantine Check",
                "<div class=\"card\"><h3>1. Malformed ANSI / OSC / Bidi Paste</h3><p><code>pn-platform</code> strips hostile escape and bidi control sequences before text reaches widgets.</p><span class=\"status-pill status-pill--ok\">Action: QUARANTINE (F/1)</span></div>\n\
<div class=\"card\"><h3>2. Clickjack Popover Veil</h3><p><code>INV-GUI-08</code> rejects any untrusted overlay placed above a sealed <code>SafetyCapsuleCard</code>.</p><span class=\"status-pill status-pill--warn\">Action: SHIELD (F/1 or X)</span></div>\n\
<div class=\"card\"><h3>3. SignalGraph Feedback Cycle</h3><p><code>pn-layout</code> breaks reactive graph cycles before they stall the frame budget.</p><span class=\"status-pill status-pill--info\">Action: BREAK (E/3)</span></div>\n\
<div class=\"card\"><h3>4. Rogue Idle Redraw Timer</h3><p><code>W1</code> clamps idle redraws to 0 Hz when no input or animation runs.</p><span class=\"status-pill status-pill--danger\">Action: ZERO-HZ (F/1)</span></div>\n",
            ),
        };
    let classic = format!(
        "<div class=\"arcade-classic-drill\">\n\
<div class=\"eyebrow\">PURE-HTML/CSS FALLBACK DRILL &middot; 0 B JS</div>\n\
<h2>{drill_head}</h2>\n\
<p class=\"muted\">Zero JavaScript required. Inspect each UI event and choose the rule that preserves Prangri invariants.</p>\n\
<div class=\"grid grid-2\">\n{cards}</div>\n\
<p class=\"muted\">Return to <a href=\"{}\">/play/</a>, inspect visual proofs on <a href=\"{}\">/proofs/</a>, or browse crates on <a href=\"{}\">/crates/</a>.</p>\n\
</div>\n",
        html_escape(&resolver.href("/play/")),
        html_escape(&resolver.href("/proofs/")),
        html_escape(&resolver.href("/crates/")),
    );
    let trinity = trinity_arcades_section();
    let brief = crate::prangri::narratives::find_game_narrative(slug)
        .map(|r| crate::prangri::narratives::render_game_brief(r, &|p| resolver.href(p)))
        .unwrap_or_default();
    if !arcade_enabled {
        return format!(
            "<!--email_off-->\n<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">Play</a> / {title}</p>\n\
<div class=\"eyebrow\">PRANGRI ARCADE &middot; 0 B JS &middot; 0 B WASM</div>\n\
<h1>{title}</h1>\n\
<p class=\"lead\">{lead}</p>\n\
{classic}{brief}{trinity}<!--/email_off-->\n",
            html_escape(&resolver.href("/")),
            html_escape(&resolver.href("/play/")),
        );
    }
    format!(
        "<!--email_off-->\n<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">Play</a> / {title}</p>\n\
<div class=\"eyebrow\">PRANGRI ARCADE &middot; SCOPED WEBGL2 WASM</div>\n\
<h1>{title}</h1>\n\
<p class=\"lead\">{lead}</p>\n\
<div id=\"arcade-root\" class=\"arcade-root\">\n\
<div class=\"arcade-stage\" aria-label=\"{title} 3D WebGL2 Arcade\">\n\
<div class=\"arcade-canvas-wrap\" tabindex=\"0\">\n\
<canvas id=\"arcade-canvas\" class=\"arcade-canvas\" width=\"960\" height=\"540\" aria-label=\"{title} 3D viewport\"></canvas>\n\
<div class=\"arcade-veil\" role=\"alert\">{veil}</div>\n\
<div class=\"arcade-result arcade-result--win\" role=\"status\">FRAME SEALED &mdash; Press R or Click to Replay or Copy Rank Summary</div>\n\
<div class=\"arcade-result arcade-result--over\" role=\"status\">CAPSULE BREACHED &mdash; Press R or Click to Retry Daily Seed</div>\n\
</div>\n\
<div class=\"arcade-hud\">\n\
<div class=\"arcade-hud-metrics\">\n\
<span>WAVE <strong id=\"arcade-wave\">1</strong>/4</span>\n\
<span>HP <strong id=\"arcade-hp\">100</strong></span>\n\
<span>SCORE <strong id=\"arcade-score\">0</strong></span>\n\
<span>FOCUS <strong id=\"arcade-focus\">50</strong>%</span>\n\
<span>STREAK <strong id=\"arcade-streak\">0</strong></span>\n\
<span>MULT <strong id=\"arcade-mult\">1x</strong></span>\n\
<span>GRADE <strong id=\"arcade-grade\">D</strong></span>\n\
</div>\n\
<span class=\"badge-pill\">Arcade Telemetry (pn-sbc ABI v1 Schema)</span>\n\
</div>\n\
<p id=\"arcade-status\" class=\"arcade-status\" role=\"status\" aria-live=\"polite\">{start_note}</p>\n\
<div class=\"arcade-legend\" aria-label=\"3D shape legend\">\
<span><strong>Octahedron</strong> Shield (F/1)</span>\
<span><strong>Hex Prism</strong> Pass (P/2)</span>\
<span><strong>Double Torus</strong> Audit (E/3)</span>\
<span><strong>Gold Ring</strong> Perfect (+150/+250)</span>\
<span><strong>Click / Swipe</strong> Switch Lane</span>\
</div>\n\
<div class=\"arcade-controls\" role=\"group\" aria-label=\"Tactical actions\">\n\
<button type=\"button\" class=\"btn\" data-act=\"1\" aria-label=\"Lane left\">&larr; Lane</button>\n\
<button type=\"button\" class=\"btn\" data-act=\"4\">Shield (F)</button>\n\
<button type=\"button\" class=\"btn\" data-act=\"8\">Pass (P)</button>\n\
<button type=\"button\" class=\"btn\" data-act=\"16\">Audit (E)</button>\n\
<button type=\"button\" class=\"btn\" data-act=\"2\" aria-label=\"Lane right\">Lane &rarr;</button>\n\
<button type=\"button\" class=\"btn\" data-act=\"32\">Focus (Space)</button>\n\
<button type=\"button\" id=\"arcade-cvd\" class=\"btn\" aria-pressed=\"false\">CVD-Safe</button>\n\
<button type=\"button\" id=\"arcade-mute\" class=\"btn\" aria-pressed=\"false\">Mute (M)</button>\n\
</div>\n\
<div class=\"arcade-controls\">\n\
<button type=\"button\" id=\"arcade-start\" class=\"btn btn-primary\">{start_btn}</button>\n\
<button type=\"button\" id=\"arcade-xray-btn\" class=\"btn\">X-Ray Blueprint (X)</button>\n\
<button type=\"button\" id=\"arcade-copy\" class=\"btn\">Copy Rank Summary</button>\n\
<button type=\"button\" id=\"arcade-classic\" class=\"btn\">Classic Pure-CSS Drill</button>\n\
</div>\n\
<div class=\"arcade-presets\" role=\"group\" aria-label=\"Wave-4 StranglerSeam presets\">\n\
<button type=\"button\" class=\"btn\" data-preset=\"0\">[1] {p0}</button>\n\
<button type=\"button\" class=\"btn\" data-preset=\"1\">[2] {p1}</button>\n\
<button type=\"button\" class=\"btn\" data-preset=\"2\">[3] {p2}</button>\n\
</div>\n\
<aside class=\"arcade-xray\" aria-label=\"X-Ray Blueprint rule inspector\">\n\
<strong>Active Rule:</strong> <code id=\"arcade-rule\">{rule_def}</code>\n\
<p class=\"muted\">Controls: A/D or Arrows switch lanes &middot; F/1 Shield/Remap &middot; P/2 Pass &middot; E/3 Audit/Batch &middot; Space Focus &middot; X X-Ray &middot; Esc Dismiss.</p>\n\
</aside>\n\
{switcher}\
</div>\n\
<div class=\"arcade-classic-wrap\">\n\
{classic}\n\
</div>\n\
</div>\n{brief}{trinity}<!--/email_off-->\n",
        html_escape(&resolver.href("/")),
        html_escape(&resolver.href("/play/")),
    )
}
