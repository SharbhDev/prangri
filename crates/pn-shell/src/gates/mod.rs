//! Unified 23-gate Prangri verification suite emitting machine-readable JSON verdicts.

mod fidelity;
mod json;
mod platform;
mod visual;
mod web;
mod widgets;
mod workbench;

pub use fidelity::morph_probe_json;
pub use json::write_json_escaped;

use fidelity::{gate_g17_adaptive_fidelity, gate_g18_optical_safety};
use platform::{
    gate_g11_intent_reentrancy, gate_g12_layout_signals_cycle, gate_inv_gui_02_clipboard,
    gate_inv_gui_08_occlusion, gate_ver_surf_29_ui_state, gate_ver_surf_50_tv_scc,
};
use visual::{
    gate_g13_theme_44_state, gate_g14_sbc_workloads, gate_ver_surf_66_pixeldiff_pyramid,
    gate_ver_surf_66_swatch_sheets,
};
use web::{gate_ver_surf_67_web_csp_isolation, gate_w5_web_dom_bridge, gate_w5_webgpu_failover};
use widgets::{
    gate_ver_surf_06_widgets_a11y_palette_tv, gate_ver_surf_36_text_offsets,
    gate_ver_surf_68_component_catalog_showcase, gate_w3_pty_a11y_throttle,
    gate_w3_virtual_editor_50k,
};
use workbench::{gate_w1_dormant_0hz, gate_w2_keystroke_isolation, gate_w4_morph_50_zero_leak};

/// Canonical IDs for all 23 live Prangri verification gates.
pub const GATE_IDS: &[&str] = &[
    "W1-dormant-0hz",
    "W2-keystroke-isolation",
    "W3-pty-a11y-throttle",
    "W4-morph-50-zero-leak",
    "W5-webgpu-failover",
    "W5-web-dom-bridge",
    "VER-SURF-67-web-csp-isolation",
    "G11-intent-reentrancy",
    "G13-theme-44-state",
    "G14-sbc-workloads",
    "INV-GUI-02-clipboard",
    "INV-GUI-08-occlusion",
    "VER-SURF-29-ui-state",
    "VER-SURF-50-tv-scc",
    "G12-layout-signals-cycle",
    "VER-SURF-36-text-offsets",
    "W3-virtual-editor-50k",
    "VER-SURF-06-widgets-a11y-palette-tv",
    "VER-SURF-66-pixeldiff-pyramid",
    "VER-SURF-66-swatch-sheets",
    "G17-adaptive-fidelity",
    "G18-optical-safety",
    "VER-SURF-68-component-catalog-showcase",
];

/// Outcome of one named Prangri verification gate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateResult {
    pub id: &'static str,
    pub passed: bool,
    pub detail: String,
}

/// Aggregate verdict matching the `design/renderer.md` JSON gate schema.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateSuiteReport {
    pub candidate: &'static str,
    pub version: &'static str,
    pub tier0_pass: bool,
    pub hard_fail_breached: bool,
    pub gates: Vec<GateResult>,
    pub all_passed: bool,
}

/// Executes all 23 real verification gates across every Prangri crate.
#[must_use]
pub fn run_all_gates() -> GateSuiteReport {
    let gates = vec![
        gate_w1_dormant_0hz(),
        gate_w2_keystroke_isolation(),
        gate_w3_pty_a11y_throttle(),
        gate_w3_virtual_editor_50k(),
        gate_w4_morph_50_zero_leak(),
        gate_w5_webgpu_failover(),
        gate_w5_web_dom_bridge(),
        gate_g11_intent_reentrancy(),
        gate_g12_layout_signals_cycle(),
        gate_g13_theme_44_state(),
        gate_g14_sbc_workloads(),
        gate_inv_gui_02_clipboard(),
        gate_inv_gui_08_occlusion(),
        gate_ver_surf_06_widgets_a11y_palette_tv(),
        gate_ver_surf_29_ui_state(),
        gate_ver_surf_36_text_offsets(),
        gate_ver_surf_50_tv_scc(),
        gate_ver_surf_66_pixeldiff_pyramid(),
        gate_ver_surf_66_swatch_sheets(),
        gate_ver_surf_67_web_csp_isolation(),
        gate_g17_adaptive_fidelity(),
        gate_g18_optical_safety(),
        gate_ver_surf_68_component_catalog_showcase(),
    ];
    summarize_gates(gates)
}

/// Builds the suite verdict; `tier0_pass` mirrors `wave3/pn_shell/src/gates.sn`.
fn summarize_gates(gates: Vec<GateResult>) -> GateSuiteReport {
    let all_passed = gates.iter().all(|g| g.passed);
    GateSuiteReport {
        candidate: "prangri-pure-rust",
        version: env!("CARGO_PKG_VERSION"),
        tier0_pass: all_passed,
        hard_fail_breached: !all_passed,
        gates,
        all_passed,
    }
}

#[cfg(test)]
mod tests;
