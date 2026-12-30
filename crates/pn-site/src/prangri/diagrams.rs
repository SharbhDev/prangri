/// Minimal inline geometric Prangri crest (left lion-aegis spine, upright crescent, right flame-gold wing blades).
#[allow(dead_code)]
pub fn render_hero_crest_svg() -> &'static str {
    r#"<svg class="hero-crest" viewBox="0 0 120 120" width="56" height="56" role="img" aria-label="Prangri crest mark">
  <rect class="crest-tile" x="8" y="8" width="104" height="104" rx="24" fill="none" stroke-width="1.5"/>
  <path class="crest-stroke crest-wing" d="M62 66 C74 56 84 44 92 31 C86 50 76 64 64 74" fill="none" stroke-width="2.4" stroke-linecap="round" pathLength="100"/>
  <path class="crest-stroke crest-wing" d="M63 77 C75 70 83 62 88 53 C83 66 74 78 63 83" fill="none" stroke-width="2" stroke-linecap="round" pathLength="100"/>
  <path class="crest-stroke crest-steel" d="M51 22 L63 29 L60 47 L51 56 L42 47 L39 29 Z" fill="none" stroke-width="2.2" stroke-linejoin="round" pathLength="100"/>
  <path class="crest-stroke crest-steel" d="M51 56 L51 98" fill="none" stroke-width="2.6" stroke-linecap="round" pathLength="100"/>
  <path class="crest-stroke crest-moon" d="M36 62 C39 74 44 79 51 79 C58 79 63 74 66 62" fill="none" stroke-width="2.3" stroke-linecap="round" pathLength="100"/>
</svg>"#
}

/// Interactive hover-spotlight StranglerSeam and multi-surface architecture diagram (0 B JS).
pub fn render_strangler_seam_svg() -> &'static str {
    r#"<svg class="topo-svg" viewBox="0 0 960 390" width="960" height="390" role="img" aria-label="Prangri Shulni-exclusive StranglerSeam and ten-crate multi-screen architecture diagram">
  <path class="ipc-wire wire-desktop" d="M150 86 V150" fill="none" stroke-width="1.8"/>
  <path class="ipc-packet pkt-gold wire-desktop" pathLength="100" d="M150 86 V150" fill="none" stroke-width="2.8"/>
  <path class="ipc-wire wire-sbc" d="M370 86 V150" fill="none" stroke-width="1.8"/>
  <path class="ipc-packet pkt-ok pkt-d2 wire-sbc" pathLength="100" d="M370 86 V150" fill="none" stroke-width="2.8"/>
  <path class="ipc-wire wire-web" d="M590 86 V150" fill="none" stroke-width="1.8"/>
  <path class="ipc-packet pkt-info pkt-d3 wire-web" pathLength="100" d="M590 86 V150" fill="none" stroke-width="2.8"/>
  <path class="ipc-wire wire-tv" d="M810 86 V150" fill="none" stroke-width="1.8"/>
  <path class="ipc-packet pkt-info pkt-d4 wire-tv" pathLength="100" d="M810 86 V150" fill="none" stroke-width="2.8"/>

  <path class="ipc-wire wire-core" d="M170 236 V296" fill="none" stroke-width="1.8"/>
  <path class="ipc-packet pkt-gold pkt-d2 wire-core" pathLength="100" d="M170 236 V296" fill="none" stroke-width="2.8"/>
  <path class="ipc-wire wire-render" d="M480 236 V296" fill="none" stroke-width="1.8"/>
  <path class="ipc-packet pkt-ok pkt-d3 wire-render" pathLength="100" d="M480 236 V296" fill="none" stroke-width="2.8"/>
  <path class="ipc-wire wire-platform" d="M790 236 V296" fill="none" stroke-width="1.8"/>
  <path class="ipc-packet pkt-info pkt-d4 wire-platform" pathLength="100" d="M790 236 V296" fill="none" stroke-width="2.8"/>

  <g class="topo-node topo-node-desktop"><rect x="44" y="24" width="212" height="62" rx="10"/><text x="150" y="51" text-anchor="middle" class="topo-title">Desktop &amp; Mobile</text><text x="150" y="70" text-anchor="middle" class="topo-sub">Native Host · Breakpoints</text></g>
  <g class="topo-node topo-node-sbc"><rect x="268" y="24" width="204" height="62" rx="10"/><text x="370" y="51" text-anchor="middle" class="topo-title">SBC (pn-sbc)</text><text x="370" y="70" text-anchor="middle" class="topo-sub">512 MiB · C8 / RGB565</text></g>
  <g class="topo-node topo-node-web"><rect x="484" y="24" width="212" height="62" rx="10"/><text x="590" y="51" text-anchor="middle" class="topo-title">Web (pn-web)</text><text x="590" y="70" text-anchor="middle" class="topo-sub">DOM · WebGPU · Canvas2D</text></g>
  <g class="topo-node topo-node-tv"><rect x="708" y="24" width="208" height="62" rx="10"/><text x="812" y="51" text-anchor="middle" class="topo-title">Tablet &amp; TV</text><text x="812" y="70" text-anchor="middle" class="topo-sub">NormalizedTileGrid · 10ft</text></g>

  <g class="topo-node topo-core"><rect x="44" y="150" width="872" height="86" rx="14"/><text x="480" y="185" text-anchor="middle" class="topo-core-title">pn-seam — Shulni StranglerSeam</text><text x="480" y="212" text-anchor="middle" class="topo-badge">ViewModels  ·  Non-Reentrant UiIntent Queue  ·  RenderGuard  ·  0 Hz Idle</text></g>

  <g class="topo-node topo-node-core"><rect x="44" y="296" width="252" height="72" rx="12"/><text x="170" y="327" text-anchor="middle" class="topo-title">pn-core · layout · widgets</text><text x="170" y="349" text-anchor="middle" class="topo-sub">DisplayList · Layout · Widgets</text></g>
  <g class="topo-node topo-node-render"><rect x="354" y="296" width="252" height="72" rx="12"/><text x="480" y="327" text-anchor="middle" class="topo-title">pn-render · pn-diff</text><text x="480" y="349" text-anchor="middle" class="topo-sub">3-Band Compositor · Pixeldiff</text></g>
  <g class="topo-node topo-node-platform"><rect x="664" y="296" width="252" height="72" rx="12"/><text x="790" y="327" text-anchor="middle" class="topo-title">pn-platform</text><text x="790" y="349" text-anchor="middle" class="topo-sub">Quarantine · SHM · Recovery</text></g>
</svg>"#
}

/// Static flat Architectural Editorial StranglerSeam diagram (`<= 8 KiB`, zero `style=`, zero motion).
pub fn render_strangler_seam_static_svg() -> &'static str {
    r#"<svg class="ed-topo-svg" viewBox="0 0 960 320" width="960" height="320" role="img" aria-label="Prangri StranglerSeam architecture connecting six display surfaces to the shared UI core">
  <path class="ed-topo-wire" d="M136 74V124M366 74V124M594 74V124M824 74V124M176 200V246M480 200V246M784 200V246"/>
  <rect class="ed-topo-box" x="32" y="18" width="208" height="56" rx="4"/>
  <text x="136" y="42" text-anchor="middle" class="ed-topo-title">Desktop &amp; Mobile</text>
  <text x="136" y="60" text-anchor="middle" class="ed-topo-sub">Native host leaves</text>
  <rect class="ed-topo-box" x="262" y="18" width="208" height="56" rx="4"/>
  <text x="366" y="42" text-anchor="middle" class="ed-topo-title">512 MiB SBC</text>
  <text x="366" y="60" text-anchor="middle" class="ed-topo-sub">C8 PLTE / RGB565</text>
  <rect class="ed-topo-box" x="490" y="18" width="208" height="56" rx="4"/>
  <text x="594" y="42" text-anchor="middle" class="ed-topo-title">Thin Web</text>
  <text x="594" y="60" text-anchor="middle" class="ed-topo-sub">WGSL + Canvas2D</text>
  <rect class="ed-topo-box" x="720" y="18" width="208" height="56" rx="4"/>
  <text x="824" y="42" text-anchor="middle" class="ed-topo-title">Tablet &amp; TV</text>
  <text x="824" y="60" text-anchor="middle" class="ed-topo-sub">10-foot focus grid</text>
  <rect class="ed-topo-core" x="32" y="124" width="896" height="76" rx="4"/>
  <text x="480" y="156" text-anchor="middle" class="ed-topo-core-title">StranglerSeam (pn-seam)</text>
  <text x="480" y="180" text-anchor="middle" class="ed-topo-sub">ViewModels · Non-reentrant UiIntent queue · RenderGuard · 0 Hz idle</text>
  <rect class="ed-topo-box" x="32" y="246" width="288" height="56" rx="4"/>
  <text x="176" y="270" text-anchor="middle" class="ed-topo-title">Layout &amp; Widgets</text>
  <text x="176" y="288" text-anchor="middle" class="ed-topo-sub">DisplayList · integer flex</text>
  <rect class="ed-topo-box" x="336" y="246" width="288" height="56" rx="4"/>
  <text x="480" y="270" text-anchor="middle" class="ed-topo-title">Compositor &amp; Diff</text>
  <text x="480" y="288" text-anchor="middle" class="ed-topo-sub">3-band dirty tiles · pixeldiff</text>
  <rect class="ed-topo-box" x="640" y="246" width="288" height="56" rx="4"/>
  <text x="784" y="270" text-anchor="middle" class="ed-topo-title">Input Quarantine</text>
  <text x="784" y="288" text-anchor="middle" class="ed-topo-sub">BiDi strip · SafetyModal</text>
</svg>"#
}
