//! Three-tier M4 component catalog showcase runner (`VER-SURF-68-component-catalog-showcase`).

#![forbid(unsafe_code)]

mod harness;
mod presets;
mod report;
mod scenes_base;
mod scenes_kit;
mod scenes_m3b_1_6;
mod scenes_m3b_7_12;
#[cfg(test)]
mod tests;

pub use presets::{
    SURFACE_PRESET_GOLDEN_HASHES, SURFACE_PRESETS, SurfacePreset, render_surface_preset,
    run_surface_presets,
};
pub use report::{ShowcaseReport, ShowcaseSceneResult, SurfacePresetResult};

use std::collections::BTreeSet;

use pn_sbc::{ALL_THEMES, audit_all_component_tokens};
use pn_widgets::WIDGET_CATALOG;

use harness::verify_two_tick_dormancy;
use scenes_base::{
    scene_desktop_ade_widgets, scene_desktop_core_controls, scene_desktop_overlays_sealed,
    scene_sbc_high_contrast_forced, scene_tv_wallboard_10ft,
};
use scenes_kit::{
    scene_desktop_kit_batch1, scene_desktop_kit_batch2, scene_desktop_kit_batch3,
    scene_desktop_kit_batch4, scene_desktop_kit_batch5,
};
use scenes_m3b_1_6::{
    scene_desktop_m3b_batch2, scene_desktop_m3b_batch3, scene_desktop_m3b_batch4,
    scene_desktop_m3b_batch5, scene_desktop_m3b_batch6, scene_desktop_m3b_controls,
};
use scenes_m3b_7_12::{
    scene_desktop_m3b_batch7, scene_desktop_m3b_batch8, scene_desktop_m3b_batch9,
    scene_desktop_m3b_batch10, scene_desktop_m3b_batch11, scene_desktop_m3b_batch12,
};

/// Canonical compact showcase canvas width in pixels.
pub const SHOWCASE_WIDTH: u32 = 320;
/// Canonical compact showcase canvas height in pixels.
pub const SHOWCASE_HEIGHT: u32 = 180;

/// Rust `const` golden FNV-1a 64-bit hashes for the seven covering-array showcase scenes.
pub const SHOWCASE_GOLDEN_HASHES: &[(&str, u64)] = &[
    ("desktop-core-controls", 0x0aec_25e5_1f89_a6a1),
    ("desktop-ade-widgets", 0x6e6c_884d_f1ed_9931),
    ("desktop-overlays-sealed", 0x51fa_7af3_e7e2_d824),
    ("tv-wallboard-10ft", 0x6487_411a_ee7d_c93f),
    ("sbc-high-contrast-forced", 0xcae4_df4b_24cd_543e),
    ("desktop-m3b-controls", 0xbf1d_86a6_5d28_7f12),
    ("desktop-m3b-batch2", 0x861f_393f_ff94_54b3),
    ("desktop-m3b-batch3", 0xd91e_c75a_ea08_3d11),
    ("desktop-m3b-batch4", 0xddd5_c4ea_55c0_3590),
    ("desktop-m3b-batch5", 0xf09d_c6b1_c350_6a1e),
    ("desktop-m3b-batch6", 0x3292_a1e5_b900_9e05),
    ("desktop-m3b-batch7", 0x3805_1849_e295_e013),
    ("desktop-m3b-batch8", 0x82df_a30e_1cc1_9f13),
    ("desktop-m3b-batch9", 0x9202_69e7_d921_f1cb),
    ("desktop-m3b-batch10", 0xe9bf_77e0_e86b_9151),
    ("desktop-m3b-batch11", 0xd3a5_f352_d437_59f9),
    ("desktop-m3b-batch12", 0x6edb_ba7a_c186_5f59),
    ("desktop-kit-batch1", 0x7393_5014_187c_17df),
    ("desktop-kit-batch2", 0x4787_a690_2822_4898),
    ("desktop-kit-batch3", 0x1321_716c_3d0a_8e4f),
    ("desktop-kit-batch4", 0x751d_5239_d7f4_54bf),
    ("desktop-kit-batch5", 0xa3bc_f53b_e479_db37),
];

/// Runs all three M4 showcase verification tiers across `100%` of `WIDGET_CATALOG`.
pub fn run_showcase(capture_ppm: bool) -> Result<ShowcaseReport, String> {
    let audit = audit_all_component_tokens();
    let tier1_passed = audit.passed && audit.states_checked == ALL_THEMES.len() * 2;

    let mut seen = BTreeSet::new();
    let scenes = vec![
        scene_desktop_core_controls(capture_ppm, &mut seen)?,
        scene_desktop_ade_widgets(capture_ppm, &mut seen)?,
        scene_desktop_overlays_sealed(capture_ppm, &mut seen)?,
        scene_tv_wallboard_10ft(capture_ppm, &mut seen)?,
        scene_sbc_high_contrast_forced(capture_ppm, &mut seen)?,
        scene_desktop_m3b_controls(capture_ppm, &mut seen)?,
        scene_desktop_m3b_batch2(capture_ppm, &mut seen)?,
        scene_desktop_m3b_batch3(capture_ppm, &mut seen)?,
        scene_desktop_m3b_batch4(capture_ppm, &mut seen)?,
        scene_desktop_m3b_batch5(capture_ppm, &mut seen)?,
        scene_desktop_m3b_batch6(capture_ppm, &mut seen)?,
        scene_desktop_m3b_batch7(capture_ppm, &mut seen)?,
        scene_desktop_m3b_batch8(capture_ppm, &mut seen)?,
        scene_desktop_m3b_batch9(capture_ppm, &mut seen)?,
        scene_desktop_m3b_batch10(capture_ppm, &mut seen)?,
        scene_desktop_m3b_batch11(capture_ppm, &mut seen)?,
        scene_desktop_m3b_batch12(capture_ppm, &mut seen)?,
        scene_desktop_kit_batch1(capture_ppm, &mut seen)?,
        scene_desktop_kit_batch2(capture_ppm, &mut seen)?,
        scene_desktop_kit_batch3(capture_ppm, &mut seen)?,
        scene_desktop_kit_batch4(capture_ppm, &mut seen)?,
        scene_desktop_kit_batch5(capture_ppm, &mut seen)?,
    ];

    let presets = run_surface_presets(capture_ppm)?;
    let tier2_catalog_total = WIDGET_CATALOG.len();
    let tier2_catalog_covered = WIDGET_CATALOG
        .iter()
        .filter(|spec| seen.contains(spec.id))
        .count();
    let tier2_dormancy_passed = verify_two_tick_dormancy();
    let tier2_passed = tier2_catalog_covered == tier2_catalog_total && tier2_dormancy_passed;
    let tier3_passed =
        scenes.iter().all(|s| s.passed && s.hash_matched) && presets.iter().all(|p| p.passed);
    let all_passed = tier1_passed && tier2_passed && tier3_passed;

    Ok(ShowcaseReport {
        tier1_states_checked: audit.states_checked,
        tier1_passed,
        tier2_catalog_covered,
        tier2_catalog_total,
        tier2_dormancy_passed,
        tier2_passed,
        tier3_passed,
        all_passed,
        scenes,
        presets,
    })
}
