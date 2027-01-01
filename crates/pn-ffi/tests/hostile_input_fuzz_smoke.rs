//! Deterministic adversarial fuzz-smoke suite across all ten hostile-input boundaries.
//!
//! Runs on stable Rust in CI with zero external dependencies and complements the
//! out-of-workspace `libfuzzer-sys` harnesses under `fuzz/fuzz_targets/`.

#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]

use pn_core::{
    Direction, DisplayListError, DisplayOp, NormalizedTileGrid, OverlayDispatcher, OverlayEntry,
    OverlayLayer, Rect, RenderBackend, RenderBand, RenderError, SafetyDecision, SafetyModalMeta,
    SrxDisplayList, TileSlot,
};
use pn_diff::decode_ppm;
use pn_ffi::os_fidelity::{
    OsFidelityProbeInput, build_os_fidelity_probe_report, is_software_or_vdd_adapter,
    parse_linux_drm_mode_hz, parse_linux_psi_some_avg10_bps, parse_linux_thermal_milli_c,
    parse_macos_bool_default, parse_macos_pmset_power, parse_macos_pmset_thermal,
};
use pn_ffi::os_leaf::{
    EditableA11yThrottle, MAX_A11Y_LABEL_BYTES, MAX_UNIX_SUN_PATH_BYTES, MAX_WIRE_BUFFER_BYTES,
    MacOsTextInputClient, NsRange, OsImeLeaf, OsLeafBridge, OsLeafError, WaylandTextInputV3,
    WaylandTi3ClientSession, WaylandTi3WireRequest, WaylandWireFrameBuffer, WindowsTsfComposition,
    decode_wayland_ti3_frame, encode_wayland_ti3_request, nstext_first_rect,
    resolve_wayland_socket_path, utf16_to_utf8_offset,
};
use pn_layout::{
    ByteOffset, FlexDirection, Insets, LayoutStyle, LayoutTree, SizeSpec, Utf16UnitOffset,
    byte_to_utf16_offset, classify_line, split_pane_rects, utf16_to_byte_offset,
};
use pn_platform::{
    ClipboardPayload, SanitizedClipboard, decode_ui_state_json, quarantine_clipboard,
};
use pn_render::compositor::MAX_DAMAGE_RECTS as RENDER_MAX_DAMAGE_RECTS;
use pn_render::{CachedTile, RgbaAtlas, SoftwareCompositor};
use pn_sbc::{RiskTier, SbcThemeId, WorkspaceKind, decode_ansi_keys, sanitize_paste_bytes};
use pn_seam::{AirgapReceiptPrompt, DtnSpoolHudView, ProximityPairingSheet, sanitize_lane_b_text};
use pn_shell::{
    DEFAULT_MAX_REPLAY_FILE_BYTES, PrangriWorkbench, ReplayError, SnapshotCaps,
    dump_workbench_state_json, parse_replay_fixture, run_replay_json, write_json_escaped,
};
use pn_web::canvas2d::MAX_DAMAGE_RECTS as WEB_MAX_DAMAGE_RECTS;
use pn_web::{
    CameraGuard, Canvas2dBackend, render_dtn_spool_hud_html, validate_optical_frontier_qr_frame,
    validate_pairing_ticket, validate_relay_dial, worker_csp,
};

const ITERS_PER_BOUNDARY: usize = 1_024;

#[derive(Clone, Copy)]
struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn next_usize(&mut self, upper: usize) -> usize {
        if upper == 0 {
            return 0;
        }
        (self.next_u64() as usize) % upper
    }

    fn fill_bytes(&mut self, max_len: usize) -> Vec<u8> {
        let len = self.next_usize(max_len + 1);
        let mut out = Vec::with_capacity(len);
        for _ in 0..len {
            out.push((self.next_u64() & 0xFF) as u8);
        }
        out
    }

    fn next_adversarial_text(&mut self, max_chars: usize) -> String {
        const POOL: &[&str] = &[
            "a",
            "Z",
            "0",
            "-",
            "_",
            ".",
            ":",
            "/",
            ";",
            "*",
            "%",
            " ",
            "\t",
            "\n",
            "\r",
            "\x00",
            "\x07",
            "\x1b",
            "\x1b[31m",
            "\x1b[200~",
            "\x1b[201~",
            "\x1b]0;spoof\x07",
            "\x1b]8;;https://evil.invalid\x1b\\",
            "\x7f",
            "\u{0085}",
            "\u{061C}",
            "\u{200B}",
            "\u{200E}",
            "\u{200F}",
            "\u{202A}",
            "\u{202E}",
            "\u{2066}",
            "\u{2069}",
            "日",
            "🚀",
            "GATT",
            "L2CAP",
            "SRX-FRONTIER-V1:1/2:",
            "https://relay.sharbh.dev",
            "{\"schema_version\":",
            "<script>",
        ];
        let count = self.next_usize(max_chars + 1);
        let mut out = String::new();
        for _ in 0..count {
            out.push_str(POOL[self.next_usize(POOL.len())]);
        }
        out
    }
}

fn is_disallowed_paste_char(ch: char) -> bool {
    ch == '\x1b' || ch == '\x7f' || ch == '\r' || (ch.is_control() && ch != '\n' && ch != '\t')
}

fn is_bidi_override_char(ch: char) -> bool {
    matches!(
        ch,
        '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
    )
}

include!("hostile_input_fuzz_smoke/input_cases.rs");

include!("hostile_input_fuzz_smoke/compositor_cases.rs");

include!("hostile_input_fuzz_smoke/layout_rollback_cases.rs");

include!("hostile_input_fuzz_smoke/theme_host_cases.rs");

include!("hostile_input_fuzz_smoke/m3b_batch7_cases.rs");

include!("hostile_input_fuzz_smoke/m17_widget_cases.rs");

include!("hostile_input_fuzz_smoke/m19_widget_cases.rs");

include!("hostile_input_fuzz_smoke/m3b_batch12_cases.rs");

include!("hostile_input_fuzz_smoke/m22_cases.rs");

include!("hostile_input_fuzz_smoke/m29_cases.rs");

include!("hostile_input_fuzz_smoke/m35_cases.rs");

include!("hostile_input_fuzz_smoke/m42_cases.rs");
