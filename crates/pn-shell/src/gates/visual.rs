//! Visual gates: theme contrast, SBC budget, pixel diff, and swatch sheets.

use pn_core::Rect;
use pn_diff::{
    PixelDiffConfig, audit_all_swatch_sheets, decode_ppm, diff_surfaces, render_diff_heatmap,
};
use pn_render::RgbaSurface;
use pn_sbc::{
    G14BudgetSample, TARGET_SBC_DORMANT_CPU_MILLIPCT, TARGET_SBC_PROBE_RSS_BYTES,
    audit_all_quantized_themes, audit_all_quantized_themes_apca, evaluate_g14_budget,
    run_sbc_workloads,
};

use super::GateResult;

pub(super) fn gate_g13_theme_44_state() -> GateResult {
    let wcag = audit_all_quantized_themes();
    let apca = audit_all_quantized_themes_apca();
    let builtin = pn_core::theme::audit_builtin_themes();
    let passed = wcag.passed && apca.passed && builtin.is_ok();
    GateResult {
        id: "G13-theme-44-state",
        passed,
        detail: format!(
            "states={} min_fg={:.2} min_cap={:.2} min_apca={:.1} builtin_ok={}",
            wcag.states_checked,
            wcag.min_fg_canvas_ratio,
            wcag.min_capsule_ratio,
            apca.min_fg_canvas_lc,
            builtin.is_ok()
        ),
    }
}

pub(super) fn gate_g14_sbc_workloads() -> GateResult {
    let budget = evaluate_g14_budget(&G14BudgetSample {
        width: 1280,
        height: 720,
        idle_rss_bytes: TARGET_SBC_PROBE_RSS_BYTES,
        dormant_cpu_millipct: TARGET_SBC_DORMANT_CPU_MILLIPCT,
        idle_timers: 0,
        busy_write_rejects: 0,
    });
    let wl = run_sbc_workloads();
    let passed = budget.passed && matches!(wl, Ok(r) if r.all_passed);
    GateResult {
        id: "G14-sbc-workloads",
        passed,
        detail: "G14a_BudgetFormula (Target, simulated W1-W4; physical Pi Zero 2 W tracked under G14-HW-PI-ZERO)".to_owned(),
    }
}

pub(super) fn gate_ver_surf_66_pixeldiff_pyramid() -> GateResult {
    let Ok(mut surf) = RgbaSurface::new(24, 20) else {
        return GateResult {
            id: "VER-SURF-66-pixeldiff-pyramid",
            passed: false,
            detail: "surface init failed".to_owned(),
        };
    };
    surf.clear(0xFF10_1820);
    let ppm_ok = decode_ppm(&surf.encode_ppm()) == Ok(surf.clone());
    let mut mutated = surf.clone();
    let _ = mutated.blend_pixel(10, 12, 0xFFE0_4080);
    let exact_ok = matches!(
        diff_surfaces(&surf, &surf, PixelDiffConfig::default()),
        Ok(r) if r.passed && r.diff_pixels == 0
    );
    let diff_ok = matches!(
        diff_surfaces(&surf, &mutated, PixelDiffConfig::default()),
        Ok(r) if !r.passed && r.diff_pixels == 1 && r.diff_bbox == Some(Rect::new(10, 12, 1, 1))
    );
    let heat_ok = render_diff_heatmap(&surf, &mutated, 0).is_ok();
    GateResult {
        id: "VER-SURF-66-pixeldiff-pyramid",
        passed: ppm_ok && exact_ok && diff_ok && heat_ok,
        detail: "P6 PPM roundtrip, exact bbox diff, and heatmap verified".to_owned(),
    }
}

pub(super) fn gate_ver_surf_66_swatch_sheets() -> GateResult {
    let Ok(summaries) = audit_all_swatch_sheets() else {
        return GateResult {
            id: "VER-SURF-66-swatch-sheets",
            passed: false,
            detail: "swatch sheet render failed".to_owned(),
        };
    };
    let expected = pn_sbc::THEME_COUNT * 2;
    let mut pairs_ok = summaries.len() == expected;
    for pair in summaries.as_chunks::<2>().0 {
        if pair[0].fnv1a64 == 0 || pair[1].fnv1a64 == 0 || pair[0].fnv1a64 == pair[1].fnv1a64 {
            pairs_ok = false;
        }
    }
    GateResult {
        id: "VER-SURF-66-swatch-sheets",
        passed: pairs_ok,
        detail: format!("{expected} theme/CVD swatch sheets rendered with distinct digests"),
    }
}
