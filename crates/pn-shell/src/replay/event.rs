//! Parser for one replay event object.

use std::collections::BTreeSet;

use pn_core::SafetyDecision;
use pn_platform::{JsonParser, KeyChord};
use pn_sbc::{KeyEvent, PaneId};

use super::sanitize::{sanitize_err_token, schema_err};
use super::{ReplayError, ReplayEvent};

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

pub(super) fn parse_event(p: &mut JsonParser<'_>) -> Result<ReplayEvent, ReplayError> {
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
                    if c.is_control() || pn_core::is_unsafe_ui_char(c) {
                        return Err(schema_err(
                            "char key_chord 'ch' contains disallowed control or unsafe Unicode scalar",
                        ));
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
