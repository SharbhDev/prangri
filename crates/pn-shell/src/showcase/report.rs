//! Showcase result and report types with compact JSON output.

use std::fmt::Write as _;

use crate::gates::write_json_escaped;

/// Outcome and optional binary `P6` PPM payload for one Phase-S1 surface preset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SurfacePresetResult {
    pub preset: &'static str,
    pub width: u32,
    pub height: u32,
    pub fnv1a64: u64,
    pub expected_fnv1a64: u64,
    pub passed: bool,
    pub ppm_bytes: Option<Vec<u8>>,
}

/// Outcome and optional binary `P6` PPM payload for one showcase scene.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShowcaseSceneResult {
    pub id: &'static str,
    pub fnv1a64: u64,
    pub expected_fnv1a64: u64,
    pub hash_matched: bool,
    pub band2_ops: usize,
    pub hit_entries: usize,
    pub aria_nodes: usize,
    pub shadow_ops_after_seal: usize,
    pub passed: bool,
    pub detail: String,
    pub ppm_bytes: Option<Vec<u8>>,
}

/// Aggregate verdict across Tier 1 contrast, Tier 2 behavioral/dormancy, and Tier 3 hashes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShowcaseReport {
    pub tier1_states_checked: usize,
    pub tier1_passed: bool,
    pub tier2_catalog_covered: usize,
    pub tier2_catalog_total: usize,
    pub tier2_dormancy_passed: bool,
    pub tier2_passed: bool,
    pub tier3_passed: bool,
    pub all_passed: bool,
    pub scenes: Vec<ShowcaseSceneResult>,
    pub presets: Vec<SurfacePresetResult>,
}

impl ShowcaseReport {
    /// Serializes the showcase report into compact single-line RFC 8259 JSON.
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut out =
            String::with_capacity(512 + self.scenes.len() * 160 + self.presets.len() * 96);
        let _ = write!(
            out,
            "{{\"tier1_states_checked\":{},\"tier1_passed\":{},\"tier2_catalog_covered\":{},\"tier2_catalog_total\":{},\"tier2_dormancy_passed\":{},\"tier2_passed\":{},\"tier3_passed\":{},\"all_passed\":{},\"scenes\":[",
            self.tier1_states_checked,
            self.tier1_passed,
            self.tier2_catalog_covered,
            self.tier2_catalog_total,
            self.tier2_dormancy_passed,
            self.tier2_passed,
            self.tier3_passed,
            self.all_passed,
        );
        for (idx, s) in self.scenes.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            out.push_str("{\"id\":\"");
            let _ = write_json_escaped(&mut out, s.id);
            let _ = write!(
                out,
                "\",\"fnv1a64\":\"0x{:016x}\",\"expected_fnv1a64\":\"0x{:016x}\",\"hash_matched\":{},\"band2_ops\":{},\"hit_entries\":{},\"aria_nodes\":{},\"shadow_ops_after_seal\":{},\"passed\":{},\"detail\":\"",
                s.fnv1a64,
                s.expected_fnv1a64,
                s.hash_matched,
                s.band2_ops,
                s.hit_entries,
                s.aria_nodes,
                s.shadow_ops_after_seal,
                s.passed,
            );
            let _ = write_json_escaped(&mut out, &s.detail);
            out.push_str("\"}");
        }
        out.push_str("],\"presets\":[");
        for (idx, p) in self.presets.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            out.push_str("{\"preset\":\"");
            let _ = write_json_escaped(&mut out, p.preset);
            let _ = write!(
                out,
                "\",\"width\":{},\"height\":{},\"fnv1a64\":\"0x{:016x}\",\"passed\":{}}}",
                p.width, p.height, p.fnv1a64, p.passed,
            );
        }
        out.push_str("]}");
        out
    }
}
