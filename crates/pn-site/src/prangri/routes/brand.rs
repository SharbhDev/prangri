//! Brand, glossary, route map, and LLM text outputs.

use super::*;

pub(super) fn render_brand_page(
    data: &SiteData,
    resolver: &UrlResolver,
    target: SiteTarget,
) -> String {
    let dark = data.themes.get("prangri-dark");
    let light = data.themes.get("prangri-light");

    let keys: &[(&str, &str, &str)] = &[
        ("bg_canvas", "sw-bg", "Primary canvas"),
        ("bg_recessed", "sw-band", "Recessed band"),
        ("bg_elevated", "sw-panel", "Elevated panel"),
        ("fg_primary", "sw-ink", "Primary text ink"),
        ("fg_muted", "sw-muted", "Muted caption ink"),
        ("accent_primary", "sw-accent", "Primary brand accent"),
        ("focus_ring", "sw-focus", "Keyboard focus ring"),
        ("status_pass", "sw-ok", "Pass / Interop signal"),
        ("status_warn", "sw-warn", "Warning / Caution signal"),
        ("status_fail", "sw-danger", "Fail / Blocked signal"),
        ("status_info", "sw-info", "Info / Foundation signal"),
    ];

    let dark_canvas = dark
        .and_then(|t| t.chrome.get("bg_canvas"))
        .map(String::as_str)
        .unwrap_or("#051925");
    let light_canvas = light
        .and_then(|t| t.chrome.get("bg_canvas"))
        .map(String::as_str)
        .unwrap_or("#E4F4FF");
    let dark_ink = dark
        .and_then(|t| t.chrome.get("fg_primary"))
        .map(String::as_str)
        .unwrap_or("#F8FAFC");
    let light_ink = light
        .and_then(|t| t.chrome.get("fg_primary"))
        .map(String::as_str)
        .unwrap_or("#0A1929");

    let mut swatches = String::new();
    for &(key, cls, role) in keys {
        let d_hex = dark
            .and_then(|t| t.chrome.get(key))
            .map(String::as_str)
            .unwrap_or("#000000");
        let l_hex = light
            .and_then(|t| t.chrome.get(key))
            .map(String::as_str)
            .unwrap_or("#FFFFFF");
        let (d_bg, l_bg) = if key.starts_with("bg_") {
            (dark_ink, light_ink)
        } else {
            (dark_canvas, light_canvas)
        };
        let d_ratio = contrast_ratio_hex(d_hex, d_bg).unwrap_or(1.0);
        let l_ratio = contrast_ratio_hex(l_hex, l_bg).unwrap_or(1.0);
        swatches.push_str(&format!(
            "<div class=\"card swatch-card\">\
<div class=\"swatch-chip {cls}\"></div>\
<strong><code>{key}</code></strong>\
<span class=\"muted\">{role}</span>\
<div class=\"swatch-meta\"><code>{d_hex}</code> ({d_ratio:.1}:1) / <code>{l_hex}</code> ({l_ratio:.1}:1)</div>\
</div>\n"
        ));
    }

    let brand_dir = data.repo_root.join("brand/assets");
    let wide_files: &[(&str, &str, &str, bool, bool)] = &[
        (
            "trinity-banner.jpg",
            "Tantrh Banner",
            "gallery-img--wide",
            true,
            false,
        ),
        (
            "foundry-hero.jpg",
            "Indranila Foundry — Hybrid Wave 5 + Cobra",
            "gallery-img--wide",
            false,
            false,
        ),
        (
            "social-preview.png",
            "GitHub Social Preview",
            "gallery-img--banner",
            false,
            true,
        ),
        (
            "hero.jpg",
            "Prangri Hero Artwork",
            "gallery-img--wide",
            false,
            false,
        ),
        (
            "social-banner.jpg",
            "Social Banner",
            "gallery-img--wide",
            false,
            false,
        ),
    ];
    let mut wide_entries = Vec::new();
    for &(file, label, img_cls, full_width, contain) in wide_files {
        let path = brand_dir.join(file);
        if path.is_file() {
            wide_entries.push((file, label, img_cls, full_width, contain, path));
        }
    }
    let wide_len = wide_entries.len();
    let mut wide_primary = String::new();
    let mut wide_clone = String::new();
    let mut wide_dots = String::new();
    for (idx, (file, label, img_cls, full_width, contain, path)) in wide_entries.iter().enumerate()
    {
        let prev = if wide_len == 0 {
            0
        } else {
            (idx + wide_len - 1) % wide_len
        };
        let next = if wide_len == 0 {
            0
        } else {
            (idx + 1) % wide_len
        };
        let (w, h) = probe_image_dimensions(path).unwrap_or((1280, 720));
        let asset_url = resolver.asset(&format!("brand/{file}"));
        let media_cls = if *contain {
            "carousel-media carousel-media--contain"
        } else {
            "carousel-media"
        };
        let badge = format!("{w}&times;{h}");
        let card_cls = if *full_width {
            "carousel-slide gallery-card gallery-card--full"
        } else {
            "carousel-slide gallery-card"
        };
        wide_primary.push_str(&format!(
            "<figure id=\"brand-art-{idx}\" class=\"{card_cls}\"><div class=\"{media_cls}\"><span class=\"carousel-badge\">{badge}</span><img class=\"{img_cls}\" src=\"{}\" alt=\"{}\" width=\"{w}\" height=\"{h}\" loading=\"lazy\"></div>\
<figcaption class=\"gallery-label\"><span>{}</span><span class=\"carousel-actions\"><a class=\"carousel-btn\" href=\"{}\">{file}</a><a class=\"carousel-btn\" href=\"#brand-art-{prev}\" aria-label=\"Previous slide\">&larr;</a><a class=\"carousel-btn\" href=\"#brand-art-{next}\" aria-label=\"Next slide\">&rarr;</a></span></figcaption></figure>\n",
            html_escape(&asset_url),
            html_escape(label),
            html_escape(label),
            html_escape(&asset_url),
        ));
        wide_clone.push_str(&format!(
            "<figure class=\"carousel-slide gallery-card\"><div class=\"{media_cls}\"><span class=\"carousel-badge\">{badge}</span><img class=\"{img_cls}\" src=\"{}\" alt=\"\" width=\"{w}\" height=\"{h}\" loading=\"lazy\"></div>\
<figcaption class=\"gallery-label\"><span>{}</span><span class=\"carousel-actions\"><a class=\"carousel-btn\" tabindex=\"-1\" href=\"{}\">{file}</a></span></figcaption></figure>\n",
            html_escape(&asset_url),
            html_escape(label),
            html_escape(&asset_url),
        ));
        wide_dots.push_str(&format!(
            "<a class=\"carousel-dot\" href=\"#brand-art-{idx}\">{}</a>",
            html_escape(label),
        ));
    }
    let mark_files: &[(&str, &str, &str, &str)] = &[
        (
            "face.jpg",
            "Prangri Face Card Portrait",
            "gallery-img--portrait",
            "",
        ),
        ("emblem.jpg", "Crest Emblem", "gallery-img--square", ""),
        ("icon.jpg", "App Icon", "gallery-img--square", ""),
        (
            "mark.svg",
            "Vector App Mark",
            "gallery-img--mark",
            " carousel-media--contain",
        ),
        (
            "mono.svg",
            "Monochrome Mark",
            "gallery-img--mono",
            " carousel-media--contain carousel-media--mono",
        ),
    ];
    let mut mark_entries = Vec::new();
    for &(file, label, cls, extra_media) in mark_files {
        let path = brand_dir.join(file);
        if path.is_file() {
            mark_entries.push((file, label, cls, extra_media, path));
        }
    }
    let mark_len = mark_entries.len();
    let mut mark_primary = String::new();
    let mut mark_clone = String::new();
    let mut mark_dots = String::new();
    for (idx, (file, label, cls, extra_media, path)) in mark_entries.iter().enumerate() {
        let prev = if mark_len == 0 {
            0
        } else {
            (idx + mark_len - 1) % mark_len
        };
        let next = if mark_len == 0 {
            0
        } else {
            (idx + 1) % mark_len
        };
        let (w, h) = probe_image_dimensions(path).unwrap_or((1024, 1024));
        let asset_url = resolver.asset(&format!("brand/{file}"));
        let badge = format!("{w}&times;{h}");
        mark_primary.push_str(&format!(
            "<figure id=\"brand-mark-{idx}\" class=\"carousel-slide carousel-slide--compact gallery-card\"><div class=\"carousel-media carousel-media--square{extra_media}\"><span class=\"carousel-badge\">{badge}</span><img class=\"{cls}\" src=\"{}\" alt=\"{}\" width=\"{w}\" height=\"{h}\" loading=\"lazy\"></div>\
<figcaption class=\"gallery-label\"><span>{}</span><span class=\"carousel-actions\"><a class=\"carousel-btn\" href=\"{}\">{file}</a><a class=\"carousel-btn\" href=\"#brand-mark-{prev}\" aria-label=\"Previous slide\">&larr;</a><a class=\"carousel-btn\" href=\"#brand-mark-{next}\" aria-label=\"Next slide\">&rarr;</a></span></figcaption></figure>\n",
            html_escape(&asset_url),
            html_escape(label),
            html_escape(label),
            html_escape(&asset_url),
        ));
        mark_clone.push_str(&format!(
            "<figure class=\"carousel-slide carousel-slide--compact gallery-card\"><div class=\"carousel-media carousel-media--square{extra_media}\"><span class=\"carousel-badge\">{badge}</span><img class=\"{cls}\" src=\"{}\" alt=\"\" width=\"{w}\" height=\"{h}\" loading=\"lazy\"></div>\
<figcaption class=\"gallery-label\"><span>{}</span><span class=\"carousel-actions\"><a class=\"carousel-btn\" tabindex=\"-1\" href=\"{}\">{file}</a></span></figcaption></figure>\n",
            html_escape(&asset_url),
            html_escape(label),
            html_escape(&asset_url),
        ));
        mark_dots.push_str(&format!(
            "<a class=\"carousel-dot\" href=\"#brand-mark-{idx}\">{}</a>",
            html_escape(label),
        ));
    }

    let wp_total = data.wallpapers.len();
    let wp_desktop = data
        .wallpapers
        .iter()
        .filter(|w| w.device_kind == "desktop")
        .count();
    let wp_ultrawide = data
        .wallpapers
        .iter()
        .filter(|w| w.device_kind == "ultrawide")
        .count();
    let wp_mobile = data
        .wallpapers
        .iter()
        .filter(|w| w.device_kind == "mobile")
        .count();
    let mut wp_primary = String::new();
    let mut wp_clone = String::new();
    let mut wallpaper_dots = String::new();
    let mut wallpaper_rows = String::new();
    for (idx, wp) in data.wallpapers.iter().enumerate() {
        let prev = if wp_total == 0 {
            0
        } else {
            (idx + wp_total - 1) % wp_total
        };
        let next = if wp_total == 0 {
            0
        } else {
            (idx + 1) % wp_total
        };
        let file = html_escape(&wp.filename);
        let label = html_escape(&wp.label);
        let device = html_escape(&wp.device_label);
        let res = html_escape(&wp.resolution);
        let kind = html_escape(&wp.device_kind);
        match target {
            SiteTarget::Website => {
                let url = html_escape(&resolver.asset(&format!("wallpapers/{}", wp.filename)));
                wp_primary.push_str(&format!(
                    "<figure id=\"wp-slide-{idx}\" data-wp=\"{kind}\" class=\"carousel-slide gallery-card\"><div class=\"carousel-media\"><span class=\"carousel-badge\">{device} &middot; {res}</span><img src=\"{url}\" alt=\"{label} — {device} ({res})\" width=\"{}\" height=\"{}\" loading=\"lazy\"></div><figcaption class=\"gallery-label\"><span>{label}</span><span class=\"carousel-actions\"><a class=\"carousel-btn\" href=\"{url}\" download=\"{file}\">Download</a><a class=\"carousel-btn\" href=\"#wp-slide-{prev}\" aria-label=\"Previous slide\">&larr;</a><a class=\"carousel-btn\" href=\"#wp-slide-{next}\" aria-label=\"Next slide\">&rarr;</a></span></figcaption></figure>\n",
                    wp.width, wp.height
                ));
                wp_clone.push_str(&format!(
                    "<figure data-wp=\"{kind}\" class=\"carousel-slide gallery-card\"><div class=\"carousel-media\"><span class=\"carousel-badge\">{device} &middot; {res}</span><img src=\"{url}\" alt=\"\" width=\"{}\" height=\"{}\" loading=\"lazy\"></div><figcaption class=\"gallery-label\"><span>{label}</span><span class=\"carousel-actions\"><a class=\"carousel-btn\" tabindex=\"-1\" href=\"{url}\" download=\"{file}\">Download</a></span></figcaption></figure>\n",
                    wp.width, wp.height
                ));
                wallpaper_rows.push_str(&format!(
                    "<tr data-wp=\"{kind}\"><td>{device}</td><td class=\"nowrap\"><code>{res}</code></td><td>{label}</td><td><a href=\"{url}\" download=\"{file}\">{file}</a></td></tr>\n"
                ));
            }
            SiteTarget::GhPages => {
                let url = format!("https://prangri.dev/assets/wallpapers/{file}");
                wp_primary.push_str(&format!(
                    "<figure id=\"wp-slide-{idx}\" data-wp=\"{kind}\" class=\"carousel-slide gallery-card\"><div class=\"carousel-media carousel-media--gh\"><span class=\"status-pill status-pill--accent\">{device}</span><h3>{label}</h3><p class=\"muted\"><code>{res}</code></p></div><figcaption class=\"gallery-label\"><a href=\"{url}\" rel=\"noopener noreferrer\">{file}</a><span class=\"carousel-actions\"><a class=\"carousel-btn\" href=\"#wp-slide-{prev}\" aria-label=\"Previous slide\">&larr;</a><a class=\"carousel-btn\" href=\"#wp-slide-{next}\" aria-label=\"Next slide\">&rarr;</a></span></figcaption></figure>\n"
                ));
                wp_clone.push_str(&format!(
                    "<figure data-wp=\"{kind}\" class=\"carousel-slide gallery-card\"><div class=\"carousel-media carousel-media--gh\"><span class=\"status-pill status-pill--accent\">{device}</span><h3>{label}</h3><p class=\"muted\"><code>{res}</code></p></div><figcaption class=\"gallery-label\"><a tabindex=\"-1\" href=\"{url}\" rel=\"noopener noreferrer\">{file}</a></figcaption></figure>\n"
                ));
                wallpaper_rows.push_str(&format!(
                    "<tr data-wp=\"{kind}\"><td>{device}</td><td class=\"nowrap\"><code>{res}</code></td><td>{label}</td><td><a href=\"{url}\" rel=\"noopener noreferrer\">{file}</a></td></tr>\n"
                ));
            }
        }
        wallpaper_dots.push_str(&format!(
            "<a class=\"carousel-dot\" data-wp=\"{kind}\" href=\"#wp-slide-{idx}\">{label}</a>"
        ));
    }

    format!(
        "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / Brand</p>\n\
<div class=\"eyebrow\">{} BRAND &amp; THEME STUDIO</div>\n\
<h1>Prangri Indranila Tokens &amp; Identity</h1>\n\
<p class=\"lead\">Canonical dark and light palettes parsed directly from <code>brand/themes/prangri.toml</code> and reconciled with <code>pn-sbc/src/theme.rs</code>. Use the header mode and CVD toggles to preview tokens live.</p>\n\
<p class=\"muted\">Looking for the full 11-family Tantrh theme studio? Visit <a href=\"https://sharbh.dev/brand/\" rel=\"noopener noreferrer\">sharbh.dev/brand/</a> &middot; <a href=\"https://shulni.dev/brand/\" rel=\"noopener noreferrer\">shulni.dev/brand/</a> &middot; <a href=\"https://mandrh.dev/brand/\" rel=\"noopener noreferrer\">mandrh.dev/brand/</a>.</p>\n\
<h2>Chrome Token Swatches &amp; Computed Contrast</h2>\n\
<div class=\"grid grid-3\">\n{swatches}</div>\n\
<h2>Typography &amp; Sharbh Nerd Font Suite</h2>\n\
<p class=\"muted\"><code>prangri.dev</code> serves self-hosted, subsetted <code>Apache-2.0</code> WOFF 1.0 webfonts built automatically from <code>Tantrh/sharbh</code> (<code>0 B</code> font binaries in Git, <code>font-src 'self'</code>). Documentation prose promotes <code>&quot;Sharbh Nerd Font&quot;</code> via <code>--pn-font-sans</code>, while code blocks and proof tables promote <code>&quot;Sharbh Mono Nerd Font&quot;</code> and <code>&quot;Sharbh Symbols Nerd Font&quot;</code> via <code>--pn-font-mono</code>; <code>pn-sbc</code> retains its clean-room <code>Apache-2.0</code> <code>8x16</code> monochrome bitmap ROM.</p>\n\
<p><a class=\"btn btn-primary\" href=\"https://sharbh.dev/fonts/\" rel=\"noopener noreferrer\">Open Sharbh Live Font Specimen {arrow_r}</a></p>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Target / Token</th><th>Family Stack</th><th>License</th><th>Role</th></tr></thead><tbody>\n\
<tr><td><code>--pn-font-mono</code></td><td><code>&quot;Sharbh Mono Nerd Font&quot;, &quot;Sharbh Symbols Nerd Font&quot;, ui-monospace</code></td><td><code>Apache-2.0</code></td><td>Code blocks, proof logs, ABI signatures, and PUA icons</td></tr>\n\
<tr><td><code>--pn-font-sans</code></td><td><code>&quot;Sharbh Nerd Font&quot;, &quot;SF Pro Display&quot;, system-ui</code></td><td><code>Apache-2.0</code></td><td>Documentation prose and desktop/web UI</td></tr>\n\
<tr><td><code>pn-sbc</code> ROM</td><td><code>pn-sbc-8x16-ascii-box</code> (<code>95</code> ASCII + box-drawing glyphs)</td><td><code>Apache-2.0</code></td><td><code>512 MiB</code> SBC <code>RGB565</code> / <code>C8</code> framebuffer fallback</td></tr>\n\
</tbody></table></div>\n\
<div class=\"card prose\"><pre><code>// StranglerSeam + Safety Capsule contract\nif risk &gt;= Risk::High &amp;&amp; !capsule.is_sealed() {{\n    return GateDecision::Deny;\n}}</code></pre>\n\
<p class=\"muted\">Install the full 14-variant desktop suite locally by running <code>cargo xtask font install</code> inside <code>Tantrh/sharbh</code>.</p></div>\n\
<h2>Brand Asset Gallery</h2>\n\
<section class=\"brand-carousel\" aria-roledescription=\"carousel\" aria-label=\"Brand Asset Gallery\">\n\
<input class=\"carousel-radio\" type=\"checkbox\" id=\"art-manual\">\n\
<div class=\"carousel-toolbar\"><span class=\"carousel-hint\">Scroll-snap rail (0 Hz idle) &middot; Hover to zoom</span><label class=\"carousel-toggle\" for=\"art-manual\"><span class=\"carousel-dot-live\" aria-hidden=\"true\"></span> Auto-glide</label></div>\n\
<div class=\"carousel-viewport\" tabindex=\"0\">\n\
<div class=\"carousel-track\">\n\
<div class=\"carousel-group\">\n{wide_primary}</div>\n\
<div class=\"carousel-group carousel-group--clone\" aria-hidden=\"true\">\n{wide_clone}</div>\n\
</div>\n</div>\n\
<nav class=\"carousel-dots\" aria-label=\"Brand artwork slides\">{wide_dots}</nav>\n\
</section>\n\
<h3>Emblems &amp; Marks</h3>\n\
<section class=\"brand-carousel\" aria-roledescription=\"carousel\" aria-label=\"Emblems and Marks\">\n\
<input class=\"carousel-radio\" type=\"checkbox\" id=\"mark-manual\">\n\
<div class=\"carousel-toolbar\"><span class=\"carousel-hint\">Scroll-snap rail (0 Hz idle) &middot; Hover to zoom</span><label class=\"carousel-toggle\" for=\"mark-manual\"><span class=\"carousel-dot-live\" aria-hidden=\"true\"></span> Auto-glide</label></div>\n\
<div class=\"carousel-viewport\" tabindex=\"0\">\n\
<div class=\"carousel-track carousel-track--marks\">\n\
<div class=\"carousel-group\">\n{mark_primary}</div>\n\
<div class=\"carousel-group carousel-group--clone\" aria-hidden=\"true\">\n{mark_clone}</div>\n\
</div>\n</div>\n\
<nav class=\"carousel-dots\" aria-label=\"Emblems and marks slides\">{mark_dots}</nav>\n\
</section>\n\
<h3>Wallpapers</h3>\n\
<div class=\"wp-stage\">\n\
<input class=\"carousel-radio\" type=\"radio\" name=\"wp-filter\" id=\"wp-all\" checked>\
<input class=\"carousel-radio\" type=\"radio\" name=\"wp-filter\" id=\"wp-desktop\">\
<input class=\"carousel-radio\" type=\"radio\" name=\"wp-filter\" id=\"wp-ultrawide\">\
<input class=\"carousel-radio\" type=\"radio\" name=\"wp-filter\" id=\"wp-mobile\">\n\
<div class=\"wp-filter-bar\" role=\"group\" aria-label=\"Filter wallpapers by device\">\
<label class=\"wp-filter-pill\" for=\"wp-all\">All ({wp_total})</label>\
<label class=\"wp-filter-pill\" for=\"wp-desktop\">Desktop 16:9 ({wp_desktop})</label>\
<label class=\"wp-filter-pill\" for=\"wp-ultrawide\">Ultrawide 21:9 ({wp_ultrawide})</label>\
<label class=\"wp-filter-pill\" for=\"wp-mobile\">Mobile 9:19.5 ({wp_mobile})</label>\
</div>\n\
<section class=\"brand-carousel\" aria-roledescription=\"carousel\" aria-label=\"Wallpapers\">\n\
<input class=\"carousel-radio\" type=\"checkbox\" id=\"wp-manual\">\n\
<div class=\"carousel-toolbar\"><span class=\"carousel-hint\">Scroll-snap rail (0 Hz idle) &middot; Hover to zoom</span><label class=\"carousel-toggle\" for=\"wp-manual\"><span class=\"carousel-dot-live\" aria-hidden=\"true\"></span> Auto-glide</label></div>\n\
<div class=\"carousel-viewport\" tabindex=\"0\">\n\
<div class=\"carousel-track carousel-track--wallpapers\">\n\
<div class=\"carousel-group\">\n{wp_primary}</div>\n\
<div class=\"carousel-group carousel-group--clone\" aria-hidden=\"true\">\n{wp_clone}</div>\n\
</div>\n</div>\n\
<nav class=\"carousel-dots\" aria-label=\"Wallpaper slides\">{wallpaper_dots}</nav>\n\
</section>\n\
<div class=\"table-scroll\" tabindex=\"0\"><table><thead><tr><th>Device</th><th>Resolution</th><th>Artwork</th><th>Download</th></tr></thead><tbody>\n{wallpaper_rows}\
</tbody></table></div>\n\
</div>\n\
<h3 id=\"print-pack\">Print &amp; Sticker Vector Pack</h3>\n\
<p class=\"muted\">Print-flattened Register A vector masters for personal laptop stickers and free non-profit meetup giveaways under <a href=\"https://github.com/Tantrh/prangri/blob/main/TRADEMARKS.md\" rel=\"noopener noreferrer\">TRADEMARKS.md</a>.</p>\n\
<div class=\"grid-3 print-pack-grid\">\n\
<figure class=\"gallery-card\"><div class=\"carousel-media carousel-media--square carousel-media--contain print-media--dark\"><span class=\"carousel-badge\">256&times;256 &middot; SVG</span><img src=\"{print_dark_url}\" alt=\"Prangri dark-substrate print mark\" width=\"256\" height=\"256\" loading=\"lazy\"></div><figcaption class=\"gallery-label\"><span>Dark Substrate Mark</span><span class=\"carousel-actions\"><a class=\"carousel-btn\" href=\"{print_dark_url}\" download=\"prangri-mark-dark.svg\">Download</a></span></figcaption></figure>\n\
<figure class=\"gallery-card\"><div class=\"carousel-media carousel-media--square carousel-media--contain print-media--light\"><span class=\"carousel-badge\">256&times;256 &middot; SVG</span><img src=\"{print_light_url}\" alt=\"Prangri light-substrate print mark\" width=\"256\" height=\"256\" loading=\"lazy\"></div><figcaption class=\"gallery-label\"><span>Light Substrate Mark</span><span class=\"carousel-actions\"><a class=\"carousel-btn\" href=\"{print_light_url}\" download=\"prangri-mark-light.svg\">Download</a></span></figcaption></figure>\n\
<figure class=\"gallery-card\"><div class=\"carousel-media carousel-media--square carousel-media--contain print-media--dark\"><span class=\"carousel-badge\">300&times;300 &middot; SVG</span><img src=\"{print_sticker_url}\" alt=\"Prangri die-cut sticker artwork with bleed and cut contour\" width=\"300\" height=\"300\" loading=\"lazy\"></div><figcaption class=\"gallery-label\"><span>Die-Cut Sticker</span><span class=\"carousel-actions\"><a class=\"carousel-btn\" href=\"{print_sticker_url}\" download=\"prangri-sticker-diecut.svg\">Download</a></span></figcaption></figure>\n\
</div>\n\
<h2 id=\"lockups\">Wordmark Lockups &amp; Guardrails</h2>\n\
<p class=\"muted\">Official horizontal SVG lockups pairing the geometric mark with the <code>PRAHN-gree</code> wordmark. Use on headers, slides, and docs with at least 20% clear space.</p>\n\
<div class=\"lockup-grid\">\n\
<figure class=\"gallery-card\"><div class=\"lockup-stage lockup-stage--dark\"><img src=\"{lockup_dark_url}\" alt=\"Prangri horizontal wordmark lockup for dark backgrounds\" width=\"520\" height=\"128\" loading=\"lazy\"></div><figcaption class=\"gallery-label\"><span>Dark Background Lockup</span><span class=\"carousel-actions\"><a class=\"carousel-btn\" href=\"{lockup_dark_url}\" download=\"prangri-lockup-dark.svg\">Download SVG</a></span></figcaption></figure>\n\
<figure class=\"gallery-card\"><div class=\"lockup-stage lockup-stage--light\"><img src=\"{lockup_light_url}\" alt=\"Prangri horizontal wordmark lockup for light backgrounds\" width=\"520\" height=\"128\" loading=\"lazy\"></div><figcaption class=\"gallery-label\"><span>Light Background Lockup</span><span class=\"carousel-actions\"><a class=\"carousel-btn\" href=\"{lockup_light_url}\" download=\"prangri-lockup-light.svg\">Download SVG</a></span></figcaption></figure>\n\
</div>\n\
<div class=\"guardrail-grid\">\n\
<div class=\"guardrail-card guardrail-card--do\"><h4>Do</h4><ul><li>Pronounce <strong>PRAHN-gree</strong> and use prefix <code>pn</code>.</li><li>State license as <code>Apache-2.0</code>.</li><li>Keep the silver crescent moon upright with horns pointing up.</li><li>Preserve at least 20% empty clear space around the outer tile.</li></ul></div>\n\
<div class=\"guardrail-card guardrail-card--dont\"><h4>Do Not</h4><ul><li>Do not use retired legacy two-letter or banned three-letter prefixes.</li><li>Do not rotate, stretch, or add drop shadows to SVG marks.</li><li>Do not place text or UI badges inside raster artwork.</li><li>Do not ship <code>brand/drafts/</code> or <code>brand/social/</code> in public sites.</li></ul></div>\n\
</div>\n\
<h2 id=\"origin\">Why the Name Prangri?</h2>\n\
<div class=\"card prose\">\
<p>In Tantrh, <strong>Prangri</strong> (<code>PRAHN-gree</code>) represents disciplined interface containment: isolating untrusted external inputs and keeping every rendered surface deterministic and bounded.</p>\
<p class=\"muted\">Brand kits: <a href=\"https://sharbh.dev/brand/\" rel=\"noopener noreferrer\">sharbh.dev/brand/</a> &middot; <a href=\"https://shulni.dev/brand/\" rel=\"noopener noreferrer\">shulni.dev/brand/</a> &middot; <a href=\"https://mandrh.dev/brand/\" rel=\"noopener noreferrer\">mandrh.dev/brand/</a>. Exploration drafts and social media packs are excluded from public site builds.</p>\
</div>\n",
        html_escape(&resolver.href("/")),
        icon("sparkles"),
        arrow_r = icon("arrow-right"),
        print_dark_url = html_escape(&resolver.asset("print/mark-dark.svg")),
        print_light_url = html_escape(&resolver.asset("print/mark-light.svg")),
        print_sticker_url = html_escape(&resolver.asset("print/sticker-diecut.svg")),
        lockup_dark_url = html_escape(&resolver.asset("brand/lockup-dark.svg")),
        lockup_light_url = html_escape(&resolver.asset("brand/lockup-light.svg")),
    )
}

pub(super) fn render_glossary_page(resolver: &UrlResolver) -> String {
    let entries: &[(&str, &str, &str)] = &[
        (
            "StranglerSeam",
            "Boundary",
            "Trait boundary that lets hosts swap UI backends (gpui, pn-render, or pn-sbc) without coupling domain state.",
        ),
        (
            "Safety Capsules",
            "Accessibility",
            "High-contrast, colorblind-safe risk badges locked across all 24 themes and hardware C8 palette slots 0..32.",
        ),
        (
            "Misery Floor",
            "Hardware",
            "Worst-case hardware target: a 512 MiB RAM Linux SBC with no GPU driver (<= 32 MiB idle VmRSS).",
        ),
        (
            "W1 – W5",
            "Benchmarks",
            "W1 startup and 0 Hz idle; W2 500-keystroke isolation; W3 PTY flood and a11y throttle; W4 50-morph leak check; W5 WebGPU-to-Canvas2D failover.",
        ),
        (
            "G11 / G13 / G14 / G16",
            "Gates",
            "G11 intent non-reentrancy; G13 48-state quantized RGB565/C8 contrast audit; G14 SBC workloads budget; G16 byte-exact C11 sbc.h ABI match.",
        ),
        (
            "CUJ 1 – CUJ 4",
            "Journeys",
            "Critical User Journeys covering 120 Hz editing, GPU-less fallback, single-bundle Web boot, and 10-foot TV kiosk operation.",
        ),
        (
            "INV-GUI-02",
            "Security",
            "Clipboard quarantine rule rejecting oversized or hostile HTML/image paste bytes before editor insertion.",
        ),
        (
            "INV-GUI-08",
            "Security",
            "Fail-closed overlay occlusion rule so Band 2 SafetyModals occlude embedded views and trap focus.",
        ),
        (
            "K-INV-12",
            "Security",
            "Pre-write secret scrubbing applied to telemetry rings before logs hit disk.",
        ),
        (
            "Wave 0 / Wave 2",
            "Milestones",
            "Wave 0 is the <= 300 LOC KMS/DRM probe (probes/sbc/). Wave 2 is the ABI-frozen C11 core (wave2/sbc/).",
        ),
        (
            "Track A / Track B",
            "Tracks",
            "Track A is pure-Rust desktop/IDE code (sharbh). Track B holds Shulni and low-memory SBC display cores.",
        ),
        (
            "sr / srx / pn / sn",
            "Prefixes",
            "Sharbh uses sr/srx (sharbh.dev). Prangri uses pn (prangri.dev). Shulni uses sn/.sn (shulni.dev).",
        ),
    ];

    let mut rows = String::new();
    for (term, cat, def) in entries {
        rows.push_str(&format!(
            "<tr><td><strong><code>{}</code></strong></td><td><span class=\"badge-pill\">{cat}</span></td><td>{}</td></tr>\n",
            html_escape(term),
            html_escape(def),
        ));
    }

    format!(
        "<p class=\"breadcrumb\"><a href=\"{}\">Home</a> / Glossary</p>\n\
<div class=\"eyebrow\">{} ZERO-JS TERMINOLOGY INDEX</div>\n\
<h1>Glossary &amp; Gate Index</h1>\n\
<p class=\"lead\">Plain-English definitions for internal gate IDs, invariants, hardware targets, and Tantrh naming prefixes.</p>\n\
<div class=\"table-scroll\"><table><thead><tr><th>Term / Code</th><th>Category</th><th>Meaning</th></tr></thead><tbody>\n{rows}</tbody></table></div>\n",
        html_escape(&resolver.href("/")),
        icon("book-open"),
    )
}

pub(super) fn build_route_map(data: &SiteData) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for d in &data.design_docs {
        map.insert(d.rel_path.clone(), format!("/docs/design/{}/", d.slug));
    }
    for d in &data.spec_docs {
        map.insert(d.rel_path.clone(), format!("/docs/specs/{}/", d.slug));
    }
    for d in &data.adr_docs {
        map.insert(d.rel_path.clone(), format!("/docs/adr/{}/", d.slug));
    }
    for d in &data.guide_docs {
        map.insert(d.rel_path.clone(), format!("/docs/guides/{}/", d.slug));
    }
    for d in &data.principle_docs {
        map.insert(d.rel_path.clone(), format!("/docs/principles/{}/", d.slug));
    }
    for d in &data.feature_docs {
        map.insert(d.rel_path.clone(), format!("/docs/features/{}/", d.slug));
    }
    for d in &data.brand_docs {
        map.insert(d.rel_path.clone(), format!("/docs/brand/{}/", d.slug));
    }
    for d in &data.dossier_docs {
        map.insert(d.rel_path.clone(), format!("/docs/dossiers/{}/", d.slug));
    }
    for d in &data.research_docs {
        map.insert(d.rel_path.clone(), format!("/docs/research/{}/", d.slug));
    }
    for d in &data.learn_docs {
        map.insert(d.rel_path.clone(), format!("/docs/learn/{}/", d.slug));
    }
    for d in &data.plan_docs {
        map.insert(d.rel_path.clone(), format!("/docs/plan/{}/", d.slug));
    }
    map.insert("design/README.md".to_owned(), "/docs/design/".to_owned());
    map.insert("specs/README.md".to_owned(), "/docs/specs/".to_owned());
    map.insert("adr/README.md".to_owned(), "/docs/adr/".to_owned());
    map.insert(
        "principles/README.md".to_owned(),
        "/docs/principles/".to_owned(),
    );
    map.insert(
        "features/README.md".to_owned(),
        "/docs/features/".to_owned(),
    );
    map.insert(
        "dossiers/README.md".to_owned(),
        "/docs/dossiers/".to_owned(),
    );
    map.insert(
        "research/README.md".to_owned(),
        "/docs/research/".to_owned(),
    );
    map.insert("learn/README.md".to_owned(), "/learn/".to_owned());
    map.insert(
        "learn/quickstart.md".to_owned(),
        "/learn/quickstart/".to_owned(),
    );
    map.insert("learn/katas.yaml".to_owned(), "/learn/katas/".to_owned());
    map.insert("plan/README.md".to_owned(), "/docs/plan/".to_owned());
    map
}

pub(super) fn build_llms_txt(
    data: &SiteData,
    proofs: &ProofBundle,
    resolver: &UrlResolver,
) -> String {
    let gates_passed = proofs.gate_report.gates.iter().filter(|g| g.passed).count();
    let gates_total = proofs.gate_report.gates.len();
    let mut out = format!(
        "# Prangri\n\n> Security-hardened Apache-2.0 UI toolkit in Shulni for every screen — across desktop, web (<= 2.0 MiB gzip), mobile, tablet, TV, and 512 MiB SBCs — with zero Electron bloat, zero embedded royalties, and unspoofable Safety Capsules. {} Wave 2 .sn modules, {} Wave 3 .sn packages, 120 Hz pn-ffi leaf, 6 Arcade games. Version: {}. Gates: {gates_passed}/{gates_total} passed.\n\n## Key Pages\n",
        data.wave2_modules.len(),
        data.wave3_packages.len(),
        data.version
    );
    for (route, label) in [
        ("/", "Overview"),
        ("/proofs/", "Visual Proofs & Live Verification Gates"),
        ("/crates/", "Workspace Crates & SBC ABI"),
        ("/reference/", "Source-Verified Prangri Reference"),
        ("/reference/abi/", "C11 ABI Golden Manifest"),
        ("/docs/", "Documentation Hub"),
        ("/docs/principles/", "Core Principles (P-01 to P-10)"),
        (
            "/docs/dossiers/",
            "Eighteen Contemporary GUI Toolkit Dossiers",
        ),
        ("/docs/research/", "Verified Research Corpus (T1-T5)"),
        ("/learn/", "Learn Prangri (5-Minute Onboarding Hub)"),
        ("/learn/quickstart/", "Five-Minute Standalone Quickstart"),
        ("/learn/katas/", "Onboarding Katas"),
        ("/learn/cookbook-gates/", "Cookbook: Gates and ABI"),
        ("/learn/cookbook-abi/", "Cookbook: Verify C11 ABI"),
        (
            "/learn/cookbook-morph/",
            "Cookbook: Verify Gates, Morph, and Katas",
        ),
        (
            "/learn/cookbook-sbc/",
            "Cookbook: Verify SBC Budgets, SBOM, and Site",
        ),
        (
            "/learn/cookbook-pr/",
            "Cookbook: Ship Your First Signed PR in 15 Minutes",
        ),
        (
            "/learn/cookbook-pn-kit/",
            "Cookbook: Export Prangri Widgets Across Six Surfaces with pn-kit",
        ),
        (
            "/learn/first-hour/",
            "First-Hour Desktop Preview Quickstart",
        ),
        ("/learn/troubleshooting/", "Troubleshooting Guide"),
        ("/docs/learn/", "Role-Based Learning Guides"),
        ("/docs/plan/", "Feature Backlog & Plan DAG"),
        ("/brand/", "Brand & Theme Studio"),
        ("/showcase/", "Morph Fidelity Showcase"),
        ("/components/", "Component Gallery (108 Widgets)"),
        ("/play/studio/", "Live SBC Studio (WASM)"),
        ("/glossary/", "Glossary & Gate Index"),
    ] {
        out.push_str(&format!("- [{label}]({})\n", resolver.canonical(route)));
    }
    out.push_str(&format!(
        "\n## Tantrh\n\
- [Tantrh (company hub)](https://tantrh.com/llms.txt): Parent company and repository index.\n\
- [Sharbh](https://sharbh.dev/): {}\n\
- [Sharbh Hub (hub.sharbh.dev)](https://hub.sharbh.dev/)\n\
- [Sharbh Marketplace (market.sharbh.dev)](https://market.sharbh.dev/)\n\
- [Prangri](https://prangri.dev/): {}\n\
- [Prangri Hub (hub.prangri.dev)](https://hub.prangri.dev/)\n\
- [Prangri Marketplace (market.prangri.dev)](https://market.prangri.dev/)\n\
- [Shulni](https://shulni.dev/): {}\n\
- [Shulni Hub (hub.shulni.dev)](https://hub.shulni.dev/)\n\
- [Shulni Marketplace (market.shulni.dev)](https://market.shulni.dev/)\n\
- [Mandrh](https://mandrh.dev/): {}\n\
- [Investors (Tantrh)](https://tantrh.com/investors/)\n",
        data.narrative.trinity_sharbh,
        data.narrative.trinity_prangri,
        data.narrative.trinity_shulni,
        data.narrative.trinity_mandrh,
    ));
    out.push_str("\n## Design & Specifications\n");
    for d in data.design_docs.iter().filter(|d| !d.is_superseded) {
        out.push_str(&format!(
            "- [{}]({})\n",
            d.title,
            resolver.canonical(&format!("/docs/design/{}/", d.slug))
        ));
    }
    for d in &data.spec_docs {
        out.push_str(&format!(
            "- [{}]({})\n",
            d.title,
            resolver.canonical(&format!("/docs/specs/{}/", d.slug))
        ));
    }
    for d in &data.adr_docs {
        out.push_str(&format!(
            "- [{}]({})\n",
            d.title,
            resolver.canonical(&format!("/docs/adr/{}/", d.slug))
        ));
    }
    out
}

pub(super) fn build_llms_full_txt(data: &SiteData) -> String {
    let mut out = format!(
        "# Prangri Normative Corpus (v{})\n\n> Active principles, design documents, normative specifications, and accepted ADRs.\n",
        data.version
    );
    for d in data
        .principle_docs
        .iter()
        .chain(data.design_docs.iter().filter(|d| !d.is_superseded))
        .chain(data.spec_docs.iter())
        .chain(data.adr_docs.iter())
    {
        out.push_str(&format!(
            "\n---\n\n<!-- source: {} -->\n{}\n",
            d.rel_path,
            protect_emails(d.body_md.trim())
        ));
    }
    out
}
