//! Deterministic offline JSON replay runner (`ADR-0008`, `PN-F-033`).
//!
//! Reuses `pn_platform::JsonParser` so runtime renderer crates stay parser-free.

use core::fmt;
use std::collections::BTreeSet;

use pn_core::{OverlayLayer, SafetyDecision};
use pn_platform::{ClipboardPayload, JsonParser, KeyChord};
use pn_render::{MAX_SURFACE_HEIGHT, MAX_SURFACE_WIDTH};
use pn_sbc::{KeyEvent, PaneId, RiskTier, SbcThemeId, WorkspaceKind};

use crate::snapshot::{SnapshotCaps, dump_workbench_state_json};
use crate::workbench::PrangriWorkbench;

/// Canonical schema version accepted by [`run_replay_json`].
pub const REPLAY_SCHEMA_VERSION: u32 = 1;

/// Default maximum number of events accepted in one replay fixture (`ADR-0008`: `1_024`).
pub const DEFAULT_MAX_REPLAY_EVENTS: usize = 1_024;

/// Default maximum replay fixture file bytes (`ADR-0008`: `262_144`).
pub const DEFAULT_MAX_REPLAY_FILE_BYTES: usize = 262_144;

/// Exit-code-mapped errors returned by offline replay execution (`ADR-0008`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplayError {
    /// I/O or runtime initialization error (`exit 1`).
    Io(String),
    /// Malformed JSON, unknown field/kind, schema skew, or event cap violation (`exit 2`).
    Schema(String),
    /// Workbench invariant failure during replay (`exit 3`).
    Invariant(String),
    /// Final rendered surface FNV-1a digest mismatch (`exit 4`).
    ParityMismatch { expected: u64, actual: u64 },
}

impl ReplayError {
    /// Returns the documented `ADR-0008` CLI exit code for this error variant.
    #[must_use]
    pub const fn exit_code(&self) -> u8 {
        match self {
            Self::Io(_) => 1,
            Self::Schema(_) => 2,
            Self::Invariant(_) => 3,
            Self::ParityMismatch { .. } => 4,
        }
    }
}

impl fmt::Display for ReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(msg) => write!(f, "io error: {msg}"),
            Self::Schema(msg) => write!(f, "schema error: {msg}"),
            Self::Invariant(msg) => write!(f, "invariant violation: {msg}"),
            Self::ParityMismatch { expected, actual } => {
                write!(
                    f,
                    "parity mismatch: expected 0x{expected:016x}, got 0x{actual:016x}"
                )
            }
        }
    }
}

impl core::error::Error for ReplayError {}

/// Single deterministic event executed against [`PrangriWorkbench`] during replay.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplayEvent {
    KeyChord {
        chord: KeyChord,
        now_ms: u64,
    },
    SetPaneText {
        pane: PaneId,
        text: String,
    },
    ClipboardText {
        text: String,
        now_ms: u64,
    },
    OpenLaneBQuarantine {
        bundle_id: String,
        diff: String,
        now_ms: u64,
    },
    ResolveSafetyModal {
        decision: SafetyDecision,
    },
    ReopenMinimizedSafetyModal,
    PointerClick {
        x: i32,
        y: i32,
    },
    StepFrame {
        now_us: u64,
    },
}

/// Parsed offline replay fixture (`schema_version: 1`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayFixture {
    pub schema_version: u32,
    pub width: u32,
    pub height: u32,
    pub theme: SbcThemeId,
    pub workspace: WorkspaceKind,
    pub cvd_safe: bool,
    pub events: Vec<ReplayEvent>,
}

/// Output emitted after a deterministic replay completes cleanly.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayOutput {
    pub fnv1a64: u64,
    pub events_applied: usize,
    pub snapshot_json: String,
}

const MAX_ERR_TOKEN_RAW_BYTES: usize = 4_096;
const MAX_ERR_TOKEN_CHARS: usize = 64;

fn truncate_utf8(raw: &str, max_bytes: usize) -> &str {
    if raw.len() <= max_bytes {
        return raw;
    }
    let mut end = max_bytes;
    while end > 0 && !raw.is_char_boundary(end) {
        end -= 1;
    }
    &raw[..end]
}

fn sanitize_err_token(raw: &str) -> String {
    let bounded = truncate_utf8(raw, MAX_ERR_TOKEN_RAW_BYTES);
    let mut out = String::new();
    let mut count = 0usize;
    for ch in bounded.chars() {
        if ch.is_control() || pn_core::is_unsafe_ui_char(ch) {
            continue;
        }
        if count >= MAX_ERR_TOKEN_CHARS {
            out.push_str("...");
            break;
        }
        out.push(ch);
        count += 1;
    }
    out
}

fn schema_err(msg: impl Into<String>) -> ReplayError {
    ReplayError::Schema(msg.into())
}

fn parse_pane(s: &str) -> Result<PaneId, ReplayError> {
    match s {
        "rail" => Ok(PaneId::Rail),
        "editor" => Ok(PaneId::Editor),
        "diff" => Ok(PaneId::Diff),
        "terminal" => Ok(PaneId::Terminal),
        _ => Err(schema_err(format!(
            "unknown pane '{}'",
            sanitize_err_token(s)
        ))),
    }
}

fn parse_workspace(s: &str) -> Result<WorkspaceKind, ReplayError> {
    match s {
        "ide_full" => Ok(WorkspaceKind::IdeFull),
        "thread_first" => Ok(WorkspaceKind::ThreadFirst),
        _ => Err(schema_err(format!(
            "unknown workspace '{}'",
            sanitize_err_token(s)
        ))),
    }
}

fn parse_i32_field(p: &mut JsonParser<'_>, field: &'static str) -> Result<i32, ReplayError> {
    p.skip_ws();
    let negative = if p.peek_byte() == Some(b'-') {
        let _ = p.next_byte();
        true
    } else {
        false
    };
    if !p.peek_byte().is_some_and(|b| b.is_ascii_digit()) {
        return Err(schema_err(format!("invalid {field}")));
    }
    let mag = p
        .parse_u64(field)
        .map_err(|_| schema_err(format!("invalid {field}")))?;
    if negative {
        let min_mag = (i32::MAX as u64) + 1;
        if mag > min_mag {
            return Err(schema_err(format!("{field} out of i32 range")));
        }
        if mag == min_mag {
            Ok(i32::MIN)
        } else {
            Ok(-(mag as i32))
        }
    } else {
        i32::try_from(mag).map_err(|_| schema_err(format!("{field} out of i32 range")))
    }
}

fn check_allowed_event_fields(
    kind: &str,
    seen: &BTreeSet<String>,
    allowed: &[&str],
) -> Result<(), ReplayError> {
    for field in seen {
        if !allowed.contains(&field.as_str()) {
            return Err(schema_err(format!(
                "field '{}' is not valid for event kind '{}'",
                sanitize_err_token(field),
                sanitize_err_token(kind)
            )));
        }
    }
    Ok(())
}

fn parse_event(p: &mut JsonParser<'_>) -> Result<ReplayEvent, ReplayError> {
    p.skip_ws();
    p.expect_byte(b'{')
        .map_err(|_| schema_err("event must be a JSON object"))?;

    let mut kind: Option<String> = None;
    let mut key: Option<String> = None;
    let mut ch: Option<String> = None;
    let mut ctrl = false;
    let mut alt = false;
    let mut pane: Option<String> = None;
    let mut text: Option<String> = None;
    let mut bundle_id: Option<String> = None;
    let mut diff: Option<String> = None;
    let mut decision: Option<String> = None;
    let mut x: Option<i32> = None;
    let mut y: Option<i32> = None;
    let mut now_ms = 0u64;
    let mut now_us = 0u64;
    let mut seen_fields = BTreeSet::new();

    p.skip_ws();
    if p.peek_byte() == Some(b'}') {
        let _ = p.next_byte();
        return Err(schema_err("event missing 'kind'"));
    }
    loop {
        p.skip_ws();
        let field = p
            .parse_string()
            .map_err(|_| schema_err("invalid event field name"))?;
        if !seen_fields.insert(field.clone()) {
            return Err(schema_err(format!(
                "duplicate event field '{}'",
                sanitize_err_token(&field)
            )));
        }
        p.skip_ws();
        p.expect_byte(b':')
            .map_err(|_| schema_err("expected ':' after field name"))?;
        p.skip_ws();
        match field.as_str() {
            "kind" => kind = Some(p.parse_string().map_err(|_| schema_err("invalid kind"))?),
            "key" => key = Some(p.parse_string().map_err(|_| schema_err("invalid key"))?),
            "ch" => ch = Some(p.parse_string().map_err(|_| schema_err("invalid ch"))?),
            "ctrl" => {
                ctrl = p
                    .parse_bool("ctrl")
                    .map_err(|_| schema_err("invalid ctrl"))?
            }
            "alt" => alt = p.parse_bool("alt").map_err(|_| schema_err("invalid alt"))?,
            "pane" => pane = Some(p.parse_string().map_err(|_| schema_err("invalid pane"))?),
            "text" => text = Some(p.parse_string().map_err(|_| schema_err("invalid text"))?),
            "bundle_id" => {
                bundle_id = Some(
                    p.parse_string()
                        .map_err(|_| schema_err("invalid bundle_id"))?,
                )
            }
            "diff" => diff = Some(p.parse_string().map_err(|_| schema_err("invalid diff"))?),
            "decision" => {
                decision = Some(
                    p.parse_string()
                        .map_err(|_| schema_err("invalid decision"))?,
                )
            }
            "x" => x = Some(parse_i32_field(p, "x")?),
            "y" => y = Some(parse_i32_field(p, "y")?),
            "now_ms" => {
                now_ms = p
                    .parse_u64("now_ms")
                    .map_err(|_| schema_err("invalid now_ms"))?
            }
            "now_us" => {
                now_us = p
                    .parse_u64("now_us")
                    .map_err(|_| schema_err("invalid now_us"))?
            }
            other => {
                return Err(schema_err(format!(
                    "unknown event field '{}'",
                    sanitize_err_token(other)
                )));
            }
        }
        p.skip_ws();
        match p.peek_byte() {
            Some(b',') => {
                let _ = p.next_byte();
            }
            Some(b'}') => {
                let _ = p.next_byte();
                break;
            }
            _ => return Err(schema_err("expected ',' or '}' in event object")),
        }
    }

    let kind_str = kind.ok_or_else(|| schema_err("event missing 'kind'"))?;
    match kind_str.as_str() {
        "key_chord" => {
            let key_str = key.ok_or_else(|| schema_err("key_chord missing 'key'"))?;
            let allowed: &[&str] = if key_str == "char" {
                &["kind", "key", "ch", "ctrl", "alt", "now_ms"]
            } else {
                &["kind", "key", "ctrl", "alt", "now_ms"]
            };
            check_allowed_event_fields("key_chord", &seen_fields, allowed)?;
            let ev = match key_str.as_str() {
                "escape" => KeyEvent::Escape,
                "enter" => KeyEvent::Enter,
                "tab" => KeyEvent::Tab,
                "backtab" => KeyEvent::BackTab,
                "char" => {
                    let s = ch.ok_or_else(|| schema_err("char key_chord missing 'ch'"))?;
                    let mut chars = s.chars();
                    let c = chars
                        .next()
                        .ok_or_else(|| schema_err("char key_chord 'ch' is empty"))?;
                    if chars.next().is_some() {
                        return Err(schema_err("char key_chord 'ch' must be one scalar"));
                    }
                    KeyEvent::Char(c)
                }
                other => {
                    return Err(schema_err(format!(
                        "unknown key '{}'",
                        sanitize_err_token(other)
                    )));
                }
            };
            Ok(ReplayEvent::KeyChord {
                chord: KeyChord {
                    key: ev,
                    ctrl,
                    alt,
                    shift: false,
                    meta: false,
                },
                now_ms,
            })
        }
        "set_pane_text" => {
            check_allowed_event_fields("set_pane_text", &seen_fields, &["kind", "pane", "text"])?;
            let pane = parse_pane(&pane.ok_or_else(|| schema_err("missing 'pane'"))?)?;
            let text = text.ok_or_else(|| schema_err("set_pane_text missing 'text'"))?;
            Ok(ReplayEvent::SetPaneText { pane, text })
        }
        "clipboard_text" => {
            check_allowed_event_fields(
                "clipboard_text",
                &seen_fields,
                &["kind", "text", "now_ms"],
            )?;
            let text = text.ok_or_else(|| schema_err("clipboard_text missing 'text'"))?;
            Ok(ReplayEvent::ClipboardText { text, now_ms })
        }
        "open_lane_b_quarantine" => {
            check_allowed_event_fields(
                "open_lane_b_quarantine",
                &seen_fields,
                &["kind", "bundle_id", "diff", "now_ms"],
            )?;
            Ok(ReplayEvent::OpenLaneBQuarantine {
                bundle_id: bundle_id
                    .ok_or_else(|| schema_err("open_lane_b_quarantine missing 'bundle_id'"))?,
                diff: diff.ok_or_else(|| schema_err("open_lane_b_quarantine missing 'diff'"))?,
                now_ms,
            })
        }
        "resolve_safety_modal" => {
            check_allowed_event_fields(
                "resolve_safety_modal",
                &seen_fields,
                &["kind", "decision"],
            )?;
            let dec = match decision
                .ok_or_else(|| schema_err("resolve_safety_modal missing 'decision'"))?
                .as_str()
            {
                "allow" => SafetyDecision::Allow,
                "deny" => SafetyDecision::Deny,
                other => {
                    return Err(schema_err(format!(
                        "unknown decision '{}'",
                        sanitize_err_token(other)
                    )));
                }
            };
            Ok(ReplayEvent::ResolveSafetyModal { decision: dec })
        }
        "reopen_minimized_safety_modal" => {
            check_allowed_event_fields("reopen_minimized_safety_modal", &seen_fields, &["kind"])?;
            Ok(ReplayEvent::ReopenMinimizedSafetyModal)
        }
        "pointer_click" => {
            check_allowed_event_fields("pointer_click", &seen_fields, &["kind", "x", "y"])?;
            let x = x.ok_or_else(|| schema_err("pointer_click missing 'x'"))?;
            let y = y.ok_or_else(|| schema_err("pointer_click missing 'y'"))?;
            Ok(ReplayEvent::PointerClick { x, y })
        }
        "step_frame" => {
            check_allowed_event_fields("step_frame", &seen_fields, &["kind", "now_us"])?;
            Ok(ReplayEvent::StepFrame { now_us })
        }
        other => Err(schema_err(format!(
            "unknown event kind '{}'",
            sanitize_err_token(other)
        ))),
    }
}

/// Parses a bounded `schema_version: 1` replay fixture JSON string.
pub fn parse_replay_fixture(src: &str) -> Result<ReplayFixture, ReplayError> {
    if src.len() > DEFAULT_MAX_REPLAY_FILE_BYTES {
        return Err(schema_err(format!(
            "replay JSON exceeds {DEFAULT_MAX_REPLAY_FILE_BYTES} byte cap"
        )));
    }
    let mut p = JsonParser::new(src);
    p.skip_ws();
    p.expect_byte(b'{')
        .map_err(|_| schema_err("fixture must be a JSON object"))?;

    let mut schema_version: Option<u32> = None;
    let mut width = 640u32;
    let mut height = 360u32;
    let mut theme = SbcThemeId::PrangriDark;
    let mut workspace = WorkspaceKind::IdeFull;
    let mut cvd_safe = false;
    let mut events = Vec::new();
    let mut saw_events = false;
    let mut seen_fields = BTreeSet::new();

    p.skip_ws();
    if p.peek_byte() == Some(b'}') {
        let _ = p.next_byte();
    } else {
        loop {
            p.skip_ws();
            let field = p
                .parse_string()
                .map_err(|_| schema_err("invalid fixture field name"))?;
            if !seen_fields.insert(field.clone()) {
                return Err(schema_err(format!(
                    "duplicate fixture field '{}'",
                    sanitize_err_token(&field)
                )));
            }
            p.skip_ws();
            p.expect_byte(b':')
                .map_err(|_| schema_err("expected ':' in fixture object"))?;
            p.skip_ws();
            match field.as_str() {
                "schema_version" => {
                    schema_version = Some(
                        p.parse_u32("schema_version")
                            .map_err(|_| schema_err("invalid schema_version"))?,
                    );
                }
                "width" => {
                    width = p
                        .parse_u32("width")
                        .map_err(|_| schema_err("invalid width"))?
                }
                "height" => {
                    height = p
                        .parse_u32("height")
                        .map_err(|_| schema_err("invalid height"))?
                }
                "theme" => {
                    let slug = p.parse_string().map_err(|_| schema_err("invalid theme"))?;
                    theme = SbcThemeId::from_slug(&slug).ok_or_else(|| {
                        schema_err(format!("unknown theme '{}'", sanitize_err_token(&slug)))
                    })?;
                }
                "workspace" => {
                    let slug = p
                        .parse_string()
                        .map_err(|_| schema_err("invalid workspace"))?;
                    workspace = parse_workspace(&slug)?;
                }
                "cvd_safe" => {
                    cvd_safe = p
                        .parse_bool("cvd_safe")
                        .map_err(|_| schema_err("invalid cvd_safe"))?
                }
                "events" => {
                    saw_events = true;
                    p.expect_byte(b'[')
                        .map_err(|_| schema_err("events must be an array"))?;
                    p.skip_ws();
                    if p.peek_byte() == Some(b']') {
                        let _ = p.next_byte();
                    } else {
                        loop {
                            if events.len() >= DEFAULT_MAX_REPLAY_EVENTS {
                                return Err(schema_err(format!(
                                    "events exceed cap of {DEFAULT_MAX_REPLAY_EVENTS}"
                                )));
                            }
                            events.push(parse_event(&mut p)?);
                            p.skip_ws();
                            match p.peek_byte() {
                                Some(b',') => {
                                    let _ = p.next_byte();
                                }
                                Some(b']') => {
                                    let _ = p.next_byte();
                                    break;
                                }
                                _ => return Err(schema_err("expected ',' or ']' in events array")),
                            }
                        }
                    }
                }
                other => {
                    return Err(schema_err(format!(
                        "unknown fixture field '{}'",
                        sanitize_err_token(other)
                    )));
                }
            }
            p.skip_ws();
            match p.peek_byte() {
                Some(b',') => {
                    let _ = p.next_byte();
                }
                Some(b'}') => {
                    let _ = p.next_byte();
                    break;
                }
                _ => return Err(schema_err("expected ',' or '}' in fixture object")),
            }
        }
    }

    p.skip_ws();
    if !p.is_eof() {
        return Err(schema_err("trailing data after fixture object"));
    }
    let ver = schema_version.ok_or_else(|| schema_err("missing schema_version"))?;
    if ver != REPLAY_SCHEMA_VERSION {
        return Err(schema_err(format!(
            "unsupported schema_version {ver} (expected {REPLAY_SCHEMA_VERSION})"
        )));
    }
    if !saw_events {
        return Err(schema_err("missing events array"));
    }
    if width == 0 || width > MAX_SURFACE_WIDTH || height == 0 || height > MAX_SURFACE_HEIGHT {
        return Err(schema_err(format!(
            "surface dimensions {width}x{height} out of bounds (1..={MAX_SURFACE_WIDTH} x 1..={MAX_SURFACE_HEIGHT})"
        )));
    }

    Ok(ReplayFixture {
        schema_version: ver,
        width,
        height,
        theme,
        workspace,
        cvd_safe,
        events,
    })
}

/// Executes a replay fixture deterministically and checks workbench invariants and optional hash.
pub fn run_replay_json(
    input_json: &str,
    expected_fnv1a: Option<u64>,
    caps: SnapshotCaps,
) -> Result<ReplayOutput, ReplayError> {
    let fixture = parse_replay_fixture(input_json)?;
    let mut wb = PrangriWorkbench::new(
        fixture.width,
        fixture.height,
        fixture.theme,
        fixture.workspace,
        RiskTier::High,
        fixture.cvd_safe,
    )
    .map_err(|e| ReplayError::Io(e.to_string()))?;

    let mut events_applied = 0usize;
    for ev in fixture.events {
        match ev {
            ReplayEvent::KeyChord { chord, now_ms } => {
                let safety_active_before = wb
                    .overlays()
                    .top()
                    .is_some_and(|e| e.layer == OverlayLayer::SafetyModal);
                let is_esc = chord.key == KeyEvent::Escape && !chord.ctrl && !chord.alt;
                let _ = wb.handle_key_chord(chord, now_ms);
                if safety_active_before
                    && is_esc
                    && !wb.overlays().contains_layer(OverlayLayer::SafetyModal)
                {
                    return Err(ReplayError::Invariant(
                        "Escape dismissed active SafetyModal".to_owned(),
                    ));
                }
            }
            ReplayEvent::SetPaneText { pane, text } => wb.set_pane_text_sanitized(pane, &text),
            ReplayEvent::ClipboardText { text, now_ms } => {
                let _ = wb
                    .handle_clipboard(ClipboardPayload::PlainText(text.into_bytes()), now_ms)
                    .map_err(|e| ReplayError::Invariant(e.to_string()))?;
            }
            ReplayEvent::OpenLaneBQuarantine {
                bundle_id,
                diff,
                now_ms,
            } => {
                let _ = wb
                    .open_lane_b_quarantine_diff(bundle_id, &diff, now_ms)
                    .map_err(|e| ReplayError::Invariant(e.to_string()))?;
            }
            ReplayEvent::ResolveSafetyModal { decision } => {
                let _ = wb.resolve_active_safety_modal(decision);
            }
            ReplayEvent::ReopenMinimizedSafetyModal => {
                let _ = wb.reopen_minimized_safety_modal();
            }
            ReplayEvent::PointerClick { x, y } => {
                let safety_active_before = wb
                    .overlays()
                    .top()
                    .is_some_and(|e| e.layer == OverlayLayer::SafetyModal);
                let _ = wb.handle_pointer_click(x, y);
                if safety_active_before && !wb.overlays().contains_layer(OverlayLayer::SafetyModal)
                {
                    return Err(ReplayError::Invariant(
                        "PointerClick dismissed active SafetyModal".to_owned(),
                    ));
                }
            }
            ReplayEvent::StepFrame { now_us } => {
                let rep = wb
                    .step_frame(now_us)
                    .map_err(|e| ReplayError::Invariant(e.to_string()))?;
                if rep.frame_arena_used_after_reset != 0 {
                    return Err(ReplayError::Invariant(
                        "FrameArena was not reset to 0".to_owned(),
                    ));
                }
            }
        }
        events_applied += 1;
    }

    let actual = wb.fnv1a64();
    if let Some(expected) = expected_fnv1a
        && actual != expected
    {
        return Err(ReplayError::ParityMismatch { expected, actual });
    }

    Ok(ReplayOutput {
        fnv1a64: actual,
        events_applied,
        snapshot_json: dump_workbench_state_json(&wb, caps),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replay_runs_deterministically_protects_safety_modal_and_maps_exit_codes() {
        let fixture = r#"{
            "schema_version": 1,
            "width": 640,
            "height": 360,
            "theme": "prangri-dark",
            "workspace": "ide_full",
            "cvd_safe": true,
            "events": [
                {"kind": "open_lane_b_quarantine", "bundle_id": "b-1", "diff": "+safe", "now_ms": 10},
                {"kind": "key_chord", "key": "escape", "now_ms": 20},
                {"kind": "key_chord", "key": "char", "ch": "a", "alt": true, "now_ms": 30},
                {"kind": "reopen_minimized_safety_modal"},
                {"kind": "resolve_safety_modal", "decision": "allow"},
                {"kind": "clipboard_text", "text": "hello", "now_ms": 40},
                {"kind": "step_frame", "now_us": 50000}
            ]
        }"#;

        let r1 = run_replay_json(fixture, None, SnapshotCaps::default())
            .unwrap_or_else(|e| panic!("replay 1 failed: {e}"));
        let r2 = run_replay_json(fixture, Some(r1.fnv1a64), SnapshotCaps::default())
            .unwrap_or_else(|e| panic!("replay 2 failed: {e}"));
        assert_eq!(r1.snapshot_json, r2.snapshot_json);
        assert_eq!(r1.events_applied, 7);
        assert!(r1.snapshot_json.contains("\"safety_modal_present\":false"));

        let mismatch = run_replay_json(fixture, Some(r1.fnv1a64 ^ 1), SnapshotCaps::default());
        assert_eq!(mismatch.err().map(|e| e.exit_code()), Some(4));

        let bad_schema = r#"{"schema_version":99,"events":[]}"#;
        assert_eq!(
            run_replay_json(bad_schema, None, SnapshotCaps::default())
                .err()
                .map(|e| e.exit_code()),
            Some(2)
        );
    }

    #[test]
    fn parse_replay_fixture_rejects_duplicate_keys_and_trailing_commas() {
        for bad in [
            r#"{"schema_version":2,"schema_version":1,"events":[]}"#,
            r#"{"schema_version":1,"events":[],"events":[]}"#,
            r#"{"schema_version":1,"events":[],}"#,
            r#"{"schema_version":1,"events":[{"kind":"step_frame","kind":"step_frame"}]}"#,
            r#"{"schema_version":1,"events":[{"kind":"pointer_click","x":1,"x":2,"y":3}]}"#,
            r#"{"schema_version":1,"events":[{"kind":"pointer_click","x":1,"y":2,}]}"#,
            r#"{}"#,
        ] {
            let err = parse_replay_fixture(bad).err();
            assert!(
                matches!(err, Some(ReplayError::Schema(_))),
                "expected schema error for {bad}, got {err:?}"
            );
            assert_eq!(err.map(|e| e.exit_code()), Some(2));
        }
    }

    #[test]
    fn replay_pointer_click_focuses_panes_absorbs_safety_scrim_and_handles_negative_coords() {
        let focus_fixture = r#"{
            "schema_version": 1,
            "width": 640,
            "height": 360,
            "theme": "prangri-dark",
            "workspace": "ide_full",
            "events": [
                {"kind": "pointer_click", "x": 320, "y": 300},
                {"kind": "step_frame", "now_us": 16667}
            ]
        }"#;
        let focused_out = run_replay_json(focus_fixture, None, SnapshotCaps::default())
            .unwrap_or_else(|e| panic!("focus pointer_click replay failed: {e}"));
        assert!(
            focused_out
                .snapshot_json
                .contains("\"focused\":\"terminal\"")
        );

        let fixture = r#"{
            "schema_version": 1,
            "width": 640,
            "height": 360,
            "theme": "prangri-dark",
            "workspace": "ide_full",
            "events": [
                {"kind": "pointer_click", "x": 320, "y": 300},
                {"kind": "open_lane_b_quarantine", "bundle_id": "b-click", "diff": "+ok", "now_ms": 10},
                {"kind": "pointer_click", "x": 320, "y": 300},
                {"kind": "pointer_click", "x": -5, "y": -5},
                {"kind": "pointer_click", "x": -2147483648, "y": 2147483647},
                {"kind": "step_frame", "now_us": 16667}
            ]
        }"#;
        let out = run_replay_json(fixture, None, SnapshotCaps::default())
            .unwrap_or_else(|e| panic!("pointer_click replay failed: {e}"));
        assert_eq!(out.events_applied, 6);
        assert!(out.snapshot_json.contains("\"focused\":\"diff\""));
        assert!(out.snapshot_json.contains("\"safety_modal_present\":true"));

        let out2 = run_replay_json(fixture, Some(out.fnv1a64), SnapshotCaps::default())
            .unwrap_or_else(|e| panic!("pointer_click replay 2 failed: {e}"));
        assert_eq!(out.snapshot_json, out2.snapshot_json);
    }

    #[test]
    fn parse_replay_fixture_rejects_cross_kind_fields_and_invalid_dimensions() {
        for bad in [
            r#"{"schema_version":1,"events":[{"kind":"step_frame","x":1}]}"#,
            r#"{"schema_version":1,"events":[{"kind":"key_chord","key":"escape","ch":"a"}]}"#,
            r#"{"schema_version":1,"events":[{"kind":"pointer_click","x":1,"y":2,"now_ms":5}]}"#,
            r#"{"schema_version":1,"events":[{"kind":"reopen_minimized_safety_modal","text":"x"}]}"#,
            r#"{"schema_version":1,"width":0,"height":360,"events":[]}"#,
            r#"{"schema_version":1,"width":640,"height":99999,"events":[]}"#,
        ] {
            let err = run_replay_json(bad, None, SnapshotCaps::default()).err();
            assert!(
                matches!(err, Some(ReplayError::Schema(_))),
                "expected schema error for {bad}, got {err:?}"
            );
            assert_eq!(err.map(|e| e.exit_code()), Some(2));
        }
    }

    #[test]
    fn parse_replay_fixture_sanitizes_and_bounds_schema_error_tokens() {
        let oversized = "x".repeat(8_192);
        let hostile_cases = [
            r#"{"schema_version":1,"bad\u001b[31m\u202e\u061c\u200b\ufe00\ufff9\udb40\udc41key":1,"events":[]}"#
                .to_owned(),
            r#"{"schema_version":1,"theme":"dark\u001b[31m\u202e\u200b\ufe00\ufff9","events":[]}"#
                .to_owned(),
            r#"{"schema_version":1,"events":[{"kind":"set_pane_text","pane":"ed\u001b\u202e\u206a","text":"ok"}]}"#
                .to_owned(),
            r#"{"schema_version":1,"events":[{"kind":"ev\u001b[32m\u202e\u034f\u180b"}]}"#
                .to_owned(),
            format!(r#"{{"schema_version":1,"{oversized}":1,"events":[]}}"#),
            format!(r#"{{"schema_version":1,"theme":"{oversized}","events":[]}}"#),
            format!(
                r#"{{"schema_version":1,"events":[{{"kind":"set_pane_text","pane":"{oversized}","text":"ok"}}]}}"#
            ),
            format!(r#"{{"schema_version":1,"events":[{{"kind":"{oversized}"}}]}}"#),
        ];
        for bad in &hostile_cases {
            let Err(ReplayError::Schema(msg)) = parse_replay_fixture(bad) else {
                panic!("expected ReplayError::Schema for hostile replay fixture");
            };
            assert!(
                msg.len() < 160,
                "unbounded schema error ({} bytes): {msg}",
                msg.len()
            );
            assert!(
                !msg.chars()
                    .any(|c| c.is_control() || pn_core::is_unsafe_ui_char(c)),
                "unsafe char leaked into schema error: {msg:?}"
            );
        }
    }
}
