//! Flagship game page body.

use super::*;

pub(super) fn render_flagship_body(slug: &str, enabled: bool, resolver: &UrlResolver) -> String {
    let (title, lead, genre_tag, start_lbl, controls_note, ma_l, mb_l, alts) = flagship_copy(slug);
    let mut alt_links = String::new();
    for (s, lbl) in alts {
        alt_links.push_str(&format!(
            " <a class=\"btn\" href=\"{}\">Switch to {lbl} {}</a>",
            html_escape(&resolver.href(&format!("/play/{s}/"))),
            icon("arrow-right"),
        ));
    }
    let pills = if enabled {
        "<span class=\"status-pill status-pill--accent\">WebGL2 PBR WASM</span> <span class=\"status-pill status-pill--info\">SHA-256 SRI</span>"
    } else {
        "<span class=\"status-pill status-pill--accent\">0 B JS Preview</span> <span class=\"status-pill status-pill--info\">Build with --flagship-dir</span>"
    };
    let (kata_id, kata_title) = match slug {
        "prism" => ("02-scrim-snap", "Snap High Scrim Alpha"),
        "shatter" => ("03-bidi-strip", "Strip BiDi and Control Characters"),
        "beacon" => ("04-band2-seal", "Seal Band-2 Safety Capsules"),
        "ricochet" => ("05-concentric-radii", "Compute Concentric Inner Radius"),
        "apex" => ("06-dormant-wake", "Guard Dormant0Hz Step-Up"),
        "pulsar" => ("07-overlay-priority", "Protect SafetyModal Overlay Stack"),
        "prismputt" => ("08-frame-budget", "Latch Degraded Fidelity Tier"),
        "prismcue" => ("09-contrast-apca", "Enforce Contrast Ratio Floor"),
        "prismbowl" => ("10-grid-bounds", "Validate Framebuffer Cell Bounds"),
        "prismrink" => ("11-hidpi-scale-clamp", "Clamp HiDPI Display Scale"),
        "prismstack" => (
            "12-clip-stack-balance",
            "Enforce Per-Band Clip Stack Balance",
        ),
        "prismmaze" => ("13-focus-trap-escape", "Restore Focus on Modal Escape"),
        "prismcycle" => ("14-dirty-tile-cap", "Cap Dirty Tile Counter"),
        "prismroll" => ("15-scroll-velocity-clamp", "Clamp Scroll Velocity Bounds"),
        "prismcross" => ("16-blink-row-clamp", "Clamp Phase Blink Row Target"),
        "prismtank" => ("17-prism-bounce-gain", "Compute Bounded Ricochet Bonus"),
        "prismhop" => ("18-warp-disc-quota", "Consume Pyramid Warp Disc Once"),
        "prisminvade" => (
            "19-tempo-cadence-curve",
            "Scale March Cadence With Survivors",
        ),
        "prismbomber" => (
            "20-fuse-tick-scheduler",
            "Schedule Saturating Bomb Fuse Ticks",
        ),
        "prismmeteor" => ("21-inertia-drag-clamp", "Damp and Clamp Velocity Magnitude"),
        "prismmissile" => (
            "22-mirv-split-altitude",
            "Guard MIRV Split Altitude and Cap",
        ),
        "prismlander" => (
            "23-pad-score-multiplier",
            "Compute Checked Pad Score Multiplier",
        ),
        "prismviper" => ("24-zone-bounds-clamp", "Clamp Turret Zone Bounds"),
        "prismvortex" => ("25-zapper-charge-gate", "Gate Zapper On Charge And Targets"),
        "prismdig" => (
            "26-boulder-crush-bonus",
            "Compute Escalating Boulder Crush Bonus",
        ),
        "prismdefend" => ("27-lander-abduct-state", "Guard Lander Abduction State"),
        "prismjoust" => ("28-flap-velocity-clamp", "Clamp Flap And Gravity Velocity"),
        "prismclimb" => ("29-ladder-align-window", "Check Ladder Entry Alignment"),
        "prismblitz" => (
            "30-bolt-spread-angle",
            "Compute Symmetric Bolt Spread Angles",
        ),
        "prismslice" => ("31-trail-self-hit", "Detect Trail Self-Intersection"),
        "prismburst" => ("32-cluster-match-count", "Count Same-Color Cluster Match"),
        "prismdash" => ("33-gem-quota-exit", "Compute Gem Quota and Exit Unlock"),
        "prismslide" => ("34-crush-combo-score", "Score Ice-Block Crush Combo Chain"),
        "prismvial" => ("35-chain-cascade-score", "Score Vial Cascade Chain"),
        "prismraid" => ("36-bridge-gate-score", "Score Canyon Bridge Clear"),
        "prismlode" => ("37-gold-exit-unlock", "Check Gold Quota and Escape Unlock"),
        "prismrover" => (
            "38-twin-cannon-hit",
            "Evaluate Forward and Upward Plasma Hits",
        ),
        "prismheli" => ("39-bunker-door-crack", "Crack Bunker Door HP"),
        "prismlift" => ("40-blackout-sight-cap", "Clamp Guard Sight Under Blackout"),
        "prismdive" => (
            "41-torpedo-depth-hit",
            "Check Torpedo Hit Within Depth Band",
        ),
        "prismdome" => ("42-mine-homing-step", "Step Homing Mine Toward Target"),
        "prismfort" => ("43-shadow-alt-band", "Check Fighter Altitude Band"),
        "prismdisc" => ("44-bank-angle-clamp", "Clamp Disc Bank Angle"),
        "prismchef" => ("45-crush-cascade-bonus", "Score Slab Crush Cascade"),
        "prismserve" => ("46-patron-push-clamp", "Clamp Patron Push-Back Safely"),
        "prismrally" => ("47-smoke-stun-radius", "Check Chaser Smoke Stun Radius"),
        "prismpipe" => ("48-fluid-quota-bonus", "Score Conduit Flow Quota Bonus"),
        "prismsweep" => ("49-chord-sweep-bonus", "Score Chord Sweep Exact Bonus"),
        _ => ("01-clamp-bounds", "Clamp Scroll Offset"),
    };
    let uth_links = format!(
        "<p class=\"muted\">Under the Hood: <a href=\"{}\">Five-Minute Quickstart</a> &middot; <a href=\"{}#kata-{kata_id}\">Kata: {kata_title}</a> (<code>cargo xtask learn start {kata_id}</code>) &middot; <a href=\"{}\">Reference</a>.</p>\n",
        html_escape(&resolver.href("/learn/quickstart/")),
        html_escape(&resolver.href("/learn/katas/")),
        html_escape(&resolver.href("/reference/")),
    );
    let body = if enabled {
        format!(
            "<div id=\"fs-root\" class=\"fs-root\">\n\
<section class=\"fs-stage\" aria-label=\"{title} Flagship Stage\">\n\
<div class=\"fs-canvas-wrap\"><canvas id=\"fs-canvas\" class=\"fs-canvas\" width=\"960\" height=\"540\"></canvas>\n\
<div class=\"fs-result fs-result--win\" role=\"status\">STAGE CLEARED &mdash; Next Stage or Copy Share Card</div>\n\
<div class=\"fs-result fs-result--over\" role=\"status\">RUN ENDED &mdash; Press R or Restart</div></div>\n\
<div class=\"fs-hud\" aria-live=\"polite\"><div class=\"fs-metrics\">\
<span>Score <strong id=\"fs-score\">0</strong></span>\
<span><span id=\"fs-ma-l\">{ma_l}</span> <strong id=\"fs-ma\">0</strong></span>\
<span><span id=\"fs-mb-l\">{mb_l}</span> <strong id=\"fs-mb\">0</strong></span>\
</div><span class=\"status-pill status-pill--warn\">Daily Seed (UTC)</span></div>\n\
<p id=\"fs-status\" class=\"fs-status\" aria-live=\"polite\">{controls_note}</p>\n\
<div class=\"fs-controls\">\
<button type=\"button\" id=\"fs-start\" class=\"btn btn-primary\">{start_lbl}</button>\
<button type=\"button\" id=\"fs-mute\" class=\"btn\" aria-pressed=\"false\">Mute (M)</button>\
<button type=\"button\" id=\"fs-cvd\" class=\"btn\" aria-pressed=\"false\">CVD-Safe</button>\
<button type=\"button\" id=\"fs-restart\" class=\"btn\">Restart (R)</button>\
<button type=\"button\" id=\"fs-next\" class=\"btn\">Next Stage</button>\
<button type=\"button\" id=\"fs-share\" class=\"btn\">Copy Share Card</button>\
</div></section>\n\
<details class=\"fs-drawer\"><summary>Under the Hood &mdash; Live WebGL2 PBR Telemetry</summary>\n\
<dl class=\"fs-telemetry\">\
<div><dt>Instanced Draws</dt><dd id=\"fs-tel-draws\">&mdash;</dd></div>\
<div><dt>Startup Bake</dt><dd id=\"fs-tel-bake\">&mdash;</dd></div>\
<div><dt>Frame p90</dt><dd id=\"fs-tel-p90\">&mdash;</dd></div>\
<div><dt>Active DPR</dt><dd id=\"fs-tel-dpr\">&mdash;</dd></div>\
<div><dt>Shadow Map</dt><dd id=\"fs-tel-sh\">&mdash;</dd></div>\
<div><dt>HDR Format</dt><dd id=\"fs-tel-fmt\">&mdash;</dd></div>\
</dl>\n\
<p class=\"muted\">Pure-Rust zero-dependency <code>pn-flagship</code> engine (<code>Apache-2.0</code>). Source: <a href=\"https://github.com/Tantrh/prangri\" rel=\"noopener noreferrer\">Tantrh/prangri</a>.</p>\n\
{uth_links}\
</details></div>\n"
        )
    } else {
        format!(
            "<section class=\"card\"><p>{controls_note}</p><p class=\"muted\">Static zero-JS preview mode. Pass <code>--flagship-dir target/flagship</code> to <code>pn-site build</code> to enable the airlocked WebGL2 PBR runtime.</p>{uth_links}</section>\n"
        )
    };
    let tier_label = match slug {
        "beacon" => "TANTRH TD TRIAD",
        "ricochet" => "TANTRH PINBALL TRIAD",
        _ => "3D LAB",
    };
    let brief = crate::prangri::narratives::find_game_narrative(slug)
        .map(|r| crate::prangri::narratives::render_game_brief(r, &|p| resolver.href(p)))
        .unwrap_or_default();
    format!(
        "<!--email_off-->\n<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / <a href=\"{}\">Play</a> / {title}</p>\n\
<div class=\"eyebrow\">{} {tier_label} &middot; {genre_tag}</div>\n\
<h1>{title}</h1>\n\
<p class=\"lead\">{lead}</p>\n\
<div class=\"game-meta\">{pills}</div>\n\
{body}\
{brief}\
<p class=\"btn-row\"><a class=\"btn\" href=\"{}\">Play Hub</a>{alt_links}</p>\n{}\
<!--/email_off-->\n",
        html_escape(&resolver.href("/")),
        html_escape(&resolver.href("/play/")),
        icon("zap"),
        html_escape(&resolver.href("/play/")),
        trinity_arcades_section(),
    )
}
