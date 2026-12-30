//! Bounded deterministic RFC 8259 JSON snapshot dumper (`ADR-0008`, `PN-F-033`).

use core::fmt::Write as _;

use pn_core::{DisplayOp, OverlayLayer, RenderBand, sanitize_bounded_ui_text};
use pn_sbc::{PaneId, WorkspaceKind};

use crate::gates::write_json_escaped;
use crate::workbench::PrangriWorkbench;

/// Canonical schema version emitted by [`dump_workbench_state_json`].
pub const SNAPSHOT_SCHEMA_VERSION: u32 = 1;

/// Default maximum snapshot output bytes (`ADR-0008`: `65_536`).
pub const DEFAULT_MAX_SNAPSHOT_BYTES: usize = 65_536;

/// Default maximum display-list operation summaries emitted (`ADR-0008`: `1_024`).
pub const DEFAULT_MAX_SNAPSHOT_OPS: usize = 1_024;

/// Maximum trailing telemetry event notes retained per snapshot.
const MAX_SNAPSHOT_TELEMETRY_NOTES: usize = 16;

/// Maximum UTF-8 bytes retained per free-text snapshot field (overlay title, note, glyph text).
pub const MAX_SNAPSHOT_TEXT_FIELD_BYTES: usize = 256;

/// Reserved trailing byte headroom so closing braces and `truncation_reason` always fit.
const FOOTER_RESERVE_BYTES: usize = 64;

/// Reserved headroom while streaming `telemetry_ring.notes` so `display_op_count` and footer fit.
const NOTES_FOOTER_RESERVE_BYTES: usize = 128;

/// Resource caps enforced while streaming a workbench state snapshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SnapshotCaps {
    pub max_bytes: usize,
    pub max_ops: usize,
}

impl Default for SnapshotCaps {
    fn default() -> Self {
        Self {
            max_bytes: DEFAULT_MAX_SNAPSHOT_BYTES,
            max_ops: DEFAULT_MAX_SNAPSHOT_OPS,
        }
    }
}

fn workspace_slug(ws: WorkspaceKind) -> &'static str {
    match ws {
        WorkspaceKind::IdeFull => "ide_full",
        WorkspaceKind::ThreadFirst => "thread_first",
    }
}

fn pane_slug(pane: PaneId) -> &'static str {
    match pane {
        PaneId::Rail => "rail",
        PaneId::Editor => "editor",
        PaneId::Diff => "diff",
        PaneId::Terminal => "terminal",
    }
}

fn layer_slug(layer: OverlayLayer) -> &'static str {
    match layer {
        OverlayLayer::EmbeddedWebView => "embedded_webview",
        OverlayLayer::Tooltip => "tooltip",
        OverlayLayer::ContextMenu => "context_menu",
        OverlayLayer::CommandPalette => "command_palette",
        OverlayLayer::SafetyModal => "safety_modal",
    }
}

fn band_slug(band: RenderBand) -> &'static str {
    match band {
        RenderBand::Chrome => "chrome",
        RenderBand::GlyphGrid => "glyph_grid",
        RenderBand::Overlay => "overlay",
    }
}

fn op_kind_slug(op: &DisplayOp) -> &'static str {
    match op {
        DisplayOp::FillRect { .. } => "fill_rect",
        DisplayOp::ShadowRect { .. } => "shadow_rect",
        DisplayOp::HairlineRule { .. } => "hairline_rule",
        DisplayOp::ClipPush { .. } => "clip_push",
        DisplayOp::ClipPop => "clip_pop",
        DisplayOp::GlyphSlab { .. } => "glyph_slab",
        DisplayOp::ShapedRun { .. } => "shaped_run",
        DisplayOp::ImeUnderline { .. } => "ime_underline",
        DisplayOp::AtlasQuad { .. } => "atlas_quad",
        DisplayOp::CachedVectorTile { .. } => "cached_vector_tile",
    }
}

fn safe_glyph_slice(glyph_text: &str, offset: u32, len: u32) -> &str {
    let total = glyph_text.len();
    let start = (offset as usize).min(total);
    let end = start.saturating_add(len as usize).min(total);
    if !glyph_text.is_char_boundary(start) || !glyph_text.is_char_boundary(end) {
        return "";
    }
    &glyph_text[start..end]
}

#[cfg(test)]
fn truncate_utf8(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

fn sanitize_snapshot_text(raw: &str) -> String {
    sanitize_bounded_ui_text(raw, MAX_SNAPSHOT_TEXT_FIELD_BYTES)
}

fn write_json_str(out: &mut String, s: &str) {
    out.push('"');
    let _ = write_json_escaped(out, s);
    out.push('"');
}

/// Streams a bounded, deterministic, `K-INV-12`-scrubbed RFC 8259 JSON snapshot of `wb`.
///
/// Active overlays and modal state emit before `display_ops` so budget truncation never hides them.
#[must_use]
pub fn dump_workbench_state_json(wb: &PrangriWorkbench, caps: SnapshotCaps) -> String {
    let max_bytes = caps.max_bytes.max(FOOTER_RESERVE_BYTES);
    let mut out = String::with_capacity(max_bytes.min(4_096));

    let _ = write!(
        out,
        "{{\"schema_version\":{SNAPSHOT_SCHEMA_VERSION},\"fnv1a64\":\"0x{:016x}\",\"width\":{},\"height\":{},\"workspace\":\"{}\",\"theme\":\"{}\",\"left_rail_open\":{},\"focused\":\"{}\",\"overlay_stack\":[",
        wb.fnv1a64(),
        wb.width(),
        wb.height(),
        workspace_slug(wb.workspace()),
        wb.theme().slug(),
        wb.left_rail_open(),
        pane_slug(wb.focused()),
    );

    let mut mid = String::new();
    let chrome = wb.resolved_chrome_policy();
    let _ = write!(
        mid,
        "],\"modal_state\":{{\"safety_modal_present\":{},\"safety_modal_minimized\":{},\"esc_hint_visible\":{},\"lane_b_quarantine_active\":{},\"optical_frontier_active\":{},\"airgap_pending_receipt_active\":{},\"proximity_pairing_active\":{}}},\"chrome_policy\":{{\"posture\":\"{}\",\"override_reason\":\"{}\",\"zone0_pierced\":{},\"restore_hc_hairlines\":{},\"reveal_duration_ms\":{},\"status_bar_peek_open\":{}}},\"pane_rects\":{{",
        wb.overlays().contains_layer(OverlayLayer::SafetyModal),
        wb.overlays().has_minimized_safety_modal(),
        wb.is_safety_esc_hint_visible(),
        wb.lane_b_quarantine_view().is_some_and(|q| q.active),
        wb.optical_frontier_sheet().is_some(),
        wb.airgap_pending_receipt_active(),
        wb.proximity_pairing_active(),
        chrome.effective_posture.as_str(),
        chrome.override_reason.as_str(),
        chrome.zone0_pierced,
        chrome.restore_hc_hairlines,
        chrome.reveal_duration_ms,
        wb.status_bar_peek_open(),
    );

    for (idx, pane) in [PaneId::Rail, PaneId::Editor, PaneId::Diff, PaneId::Terminal]
        .into_iter()
        .enumerate()
    {
        if idx > 0 {
            mid.push(',');
        }
        let _ = write!(mid, "\"{}\":", pane_slug(pane));
        match wb.pane_rect(pane) {
            Some(r) => {
                let _ = write!(
                    mid,
                    "{{\"x\":{},\"y\":{},\"w\":{},\"h\":{}}}",
                    r.x, r.y, r.width, r.height
                );
            }
            None => mid.push_str("null"),
        }
    }

    let counters = wb.telemetry().security_counters();
    let events = wb.telemetry().events();
    let skip = events.len().saturating_sub(MAX_SNAPSHOT_TELEMETRY_NOTES);
    let _ = write!(
        mid,
        "}},\"telemetry_ring\":{{\"events_count\":{},\"dropped_rate_limited\":{},\"security_counters\":{{\"safety_modal_esc_blocks\":{},\"overlay_errors\":{},\"sanitized_payload_count\":{},\"stale_handle_rejects\":{}}},\"notes\":[",
        events.len(),
        wb.telemetry().dropped_rate_limited(),
        counters.safety_modal_esc_blocks,
        counters.overlay_errors,
        counters.sanitized_payload_count,
        counters.stale_handle_rejects,
    );

    let overlay_reserve = mid.len().saturating_add(NOTES_FOOTER_RESERVE_BYTES);
    let mut truncation_reason: Option<&'static str> = None;
    for (idx, entry) in wb.overlays().render_order().into_iter().enumerate() {
        let mut item = String::new();
        if idx > 0 {
            item.push(',');
        }
        let bounded_title = sanitize_snapshot_text(&entry.title);
        let _ = write!(
            item,
            "{{\"id\":{},\"layer\":\"{}\",\"state\":\"active\",\"title\":",
            entry.id,
            layer_slug(entry.layer)
        );
        write_json_str(&mut item, &bounded_title);
        let _ = write!(item, ",\"traps_focus\":{}}}", entry.traps_focus);
        if out
            .len()
            .saturating_add(item.len())
            .saturating_add(overlay_reserve)
            > max_bytes
        {
            truncation_reason = Some("max_bytes");
            break;
        }
        out.push_str(&item);
    }

    out.push_str(&mid);
    if truncation_reason.is_none() {
        for (idx, ev) in events.iter().skip(skip).enumerate() {
            let mut entry = String::new();
            if idx > 0 {
                entry.push(',');
            }
            let bounded = sanitize_snapshot_text(&ev.note);
            write_json_str(&mut entry, &bounded);
            if out
                .len()
                .saturating_add(entry.len())
                .saturating_add(NOTES_FOOTER_RESERVE_BYTES)
                > max_bytes
            {
                truncation_reason = Some("max_bytes");
                break;
            }
            out.push_str(&entry);
        }
    }

    let ops = wb.last_display_ops();
    let glyph_text = wb.compositor().glyph_text();
    let _ = write!(
        out,
        "]}},\"display_op_count\":{},\"display_ops\":[",
        ops.len()
    );

    if truncation_reason.is_none() {
        for (idx, tagged) in ops.iter().enumerate() {
            if idx >= caps.max_ops {
                truncation_reason = Some("max_ops");
                break;
            }
            let mut entry = String::new();
            if idx > 0 {
                entry.push(',');
            }
            let _ = write!(
                entry,
                "{{\"band\":\"{}\",\"kind\":\"{}\"",
                band_slug(tagged.band),
                op_kind_slug(&tagged.op)
            );
            if let DisplayOp::GlyphSlab {
                glyph_offset,
                glyph_len,
                ..
            } = tagged.op
            {
                let bounded =
                    sanitize_snapshot_text(safe_glyph_slice(glyph_text, glyph_offset, glyph_len));
                entry.push_str(",\"text\":");
                write_json_str(&mut entry, &bounded);
            }
            entry.push('}');

            if out
                .len()
                .saturating_add(entry.len())
                .saturating_add(FOOTER_RESERVE_BYTES)
                > max_bytes
            {
                truncation_reason = Some("max_bytes");
                break;
            }
            out.push_str(&entry);
        }
    }

    out.push_str("],\"truncation_reason\":");
    match truncation_reason {
        Some(reason) => write_json_str(&mut out, reason),
        None => out.push_str("null"),
    }
    out.push('}');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use pn_core::{OverlayEntry, OverlayLayer, Rect};
    use pn_sbc::{RiskTier, SbcThemeId};

    #[test]
    fn snapshot_is_deterministic_scrubs_secrets_and_reports_truncation() {
        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::High,
            true,
        )
        .unwrap_or_else(|e| panic!("init failed: {e}"));
        wb.set_pane_text(PaneId::Editor, "café token=sk-supersecret123456");
        let _ = wb.open_overlay(OverlayEntry {
            id: 7,
            layer: OverlayLayer::CommandPalette,
            title: "Palette Bearer secret_tok".to_owned(),
            bounds: Rect::new(10, 10, 120, 40),
            traps_focus: true,
        });
        assert!(wb.step_frame(0).is_ok());

        let s1 = dump_workbench_state_json(&wb, SnapshotCaps::default());
        let s2 = dump_workbench_state_json(&wb, SnapshotCaps::default());
        assert_eq!(s1, s2);
        assert!(s1.contains("\"schema_version\":1"));
        assert!(!s1.contains("sk-supersecret123456"));
        assert!(!s1.contains("secret_tok"));
        assert!(s1.contains("[REDACTED:secret]"));
        assert!(s1.contains("café"));
        assert!(s1.contains("\"truncation_reason\":null"));

        let trunc_ops = dump_workbench_state_json(
            &wb,
            SnapshotCaps {
                max_bytes: DEFAULT_MAX_SNAPSHOT_BYTES,
                max_ops: 2,
            },
        );
        assert!(trunc_ops.contains("\"truncation_reason\":\"max_ops\""));

        let trunc_bytes = dump_workbench_state_json(
            &wb,
            SnapshotCaps {
                max_bytes: 512,
                max_ops: DEFAULT_MAX_SNAPSHOT_OPS,
            },
        );
        assert!(trunc_bytes.contains("\"truncation_reason\":\"max_bytes\""));
    }

    #[test]
    fn snapshot_bounds_oversized_overlay_titles_and_telemetry_notes_against_max_bytes() {
        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::High,
            true,
        )
        .unwrap_or_else(|e| panic!("init failed: {e}"));
        let title = "é".repeat(128);
        assert_eq!(title.len(), MAX_SNAPSHOT_TEXT_FIELD_BYTES);
        assert!(
            wb.open_overlay(OverlayEntry {
                id: 42,
                layer: OverlayLayer::CommandPalette,
                title: title.clone(),
                bounds: Rect::new(10, 10, 120, 40),
                traps_focus: true,
            })
            .is_ok()
        );
        let pressure = pn_core::FidelityPressureEvent {
            host_ceiling: None,
            software_fallback: false,
            memory_pressure: false,
            thermal_level: None,
            power_source: None,
            pressure_active: false,
        };
        let long_note = "ñ".repeat(1_000);
        for i in 0..16u64 {
            let _ = wb.apply_external_pressure(pressure, &long_note, i);
        }

        // Verify truncate_utf8 never splits a multi-byte UTF-8 sequence.
        let over_cap = "é".repeat(200);
        assert_eq!(
            truncate_utf8(&over_cap, MAX_SNAPSHOT_TEXT_FIELD_BYTES - 1).len(),
            MAX_SNAPSHOT_TEXT_FIELD_BYTES - 2
        );

        // Without step_frame(), display_ops is empty; notes truncation must still stick.
        let cap = 2_048usize;
        let json = dump_workbench_state_json(
            &wb,
            SnapshotCaps {
                max_bytes: cap,
                max_ops: DEFAULT_MAX_SNAPSHOT_OPS,
            },
        );
        assert!(
            json.len() <= cap,
            "snapshot len {} exceeded cap {cap}: {json}",
            json.len()
        );
        assert!(json.contains("\"id\":42,\"layer\":\"command_palette\""));
        assert!(json.contains("\"display_ops\":[]"));
        assert!(json.contains("\"truncation_reason\":\"max_bytes\""));
        assert!(json.contains(&format!("\"title\":\"{title}\"")));
    }

    #[test]
    fn snapshot_bounds_many_long_overlays_within_max_bytes() {
        let mut wb = PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::High,
            true,
        )
        .unwrap_or_else(|e| panic!("init failed: {e}"));
        let long_title = "a".repeat(MAX_SNAPSHOT_TEXT_FIELD_BYTES);
        for id in 1..=8u64 {
            assert!(
                wb.open_overlay(OverlayEntry {
                    id,
                    layer: OverlayLayer::Tooltip,
                    title: long_title.clone(),
                    bounds: Rect::new(10, 10, 100, 40),
                    traps_focus: false,
                })
                .is_ok()
            );
        }
        let cap = 1_536usize;
        let json = dump_workbench_state_json(
            &wb,
            SnapshotCaps {
                max_bytes: cap,
                max_ops: DEFAULT_MAX_SNAPSHOT_OPS,
            },
        );
        assert!(
            json.len() <= cap,
            "snapshot len {} exceeded cap {cap}: {json}",
            json.len()
        );
        assert!(json.contains("\"truncation_reason\":\"max_bytes\""));
    }

    #[test]
    fn m28_sanitize_snapshot_text_strips_unsafe_redacts_secrets_and_bounds() {
        let hostile = format!(
            "café\x1b\x7f\u{009B}\u{202E}\u{0600}\u{1BCA0}\u{E0041} token=sk-supersecret123456 {}",
            "a".repeat(32_768)
        );
        let clean = sanitize_snapshot_text(&hostile);
        assert!(clean.len() <= MAX_SNAPSHOT_TEXT_FIELD_BYTES);
        assert!(clean.contains("café"));
        assert!(clean.contains("[REDACTED:secret]"));
        assert!(!clean.contains("sk-supersecret123456"));
        for bad in [
            '\x1b',
            '\x7f',
            '\u{009B}',
            '\u{202E}',
            '\u{0600}',
            '\u{1BCA0}',
            '\u{E0041}',
        ] {
            assert!(
                !clean.contains(bad),
                "forbidden U+{:04X} leaked into snapshot text",
                bad as u32
            );
        }
    }

    #[test]
    fn snapshot_emits_chrome_policy_for_canvas_pinned_zone0_and_a11y() {
        let mut wb = match PrangriWorkbench::new(
            640,
            360,
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        ) {
            Ok(w) => w,
            Err(err) => panic!("workbench init: {err}"),
        };
        let canvas_json = dump_workbench_state_json(&wb, SnapshotCaps::default());
        assert!(canvas_json.contains(
            "\"chrome_policy\":{\"posture\":\"canvas\",\"override_reason\":\"default\",\"zone0_pierced\":false,\"restore_hc_hairlines\":false,\"reveal_duration_ms\":150,\"status_bar_peek_open\":false}"
        ));

        let _ = wb.set_chrome_posture(pn_core::ChromePosture::Pinned, false);
        let pinned_json = dump_workbench_state_json(&wb, SnapshotCaps::default());
        assert!(pinned_json.contains(
            "\"chrome_policy\":{\"posture\":\"pinned\",\"override_reason\":\"user_global\",\"zone0_pierced\":false,\"restore_hc_hairlines\":false,\"reveal_duration_ms\":150,\"status_bar_peek_open\":false}"
        ));

        wb.set_chrome_accessibility(true, true);
        let _ = wb.open_overlay(pn_core::OverlayEntry {
            id: 77,
            layer: OverlayLayer::SafetyModal,
            title: "Check".to_owned(),
            bounds: pn_core::Rect::new(20, 20, 120, 80),
            traps_focus: true,
        });
        let pierced_json = dump_workbench_state_json(&wb, SnapshotCaps::default());
        assert!(pierced_json.contains(
            "\"chrome_policy\":{\"posture\":\"pinned\",\"override_reason\":\"zone0_safety_pierce\",\"zone0_pierced\":true,\"restore_hc_hairlines\":true,\"reveal_duration_ms\":0,\"status_bar_peek_open\":false}"
        ));
    }

    #[test]
    fn m33_sanitize_snapshot_text_blocks_zero_width_and_bidi_split_secrets() {
        let hostile = concat!(
            "sk-\u{200B}m33leak12345 ",
            "pass\u{200C}word=m33hunter2 ",
            "Bea\u{202E}rer m33tok9876 ",
            "sk-\nm33nlsecret ",
            "\x1b[31m\u{0600}\u{1BCA0}\u{1D173}\u{E0041}"
        );
        let clean = sanitize_snapshot_text(hostile);
        assert!(clean.len() <= MAX_SNAPSHOT_TEXT_FIELD_BYTES);
        assert!(!clean.chars().any(pn_core::is_unsafe_ui_char));
        for leak in ["m33leak12345", "m33hunter2", "m33tok9876", "m33nlsecret"] {
            assert!(!clean.contains(leak), "leaked {leak} in: {clean}");
        }
    }
}
