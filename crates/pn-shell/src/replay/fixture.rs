//! Parser for the bounded `schema_version: 1` replay fixture.

use std::collections::BTreeSet;

use pn_platform::JsonParser;
use pn_render::{MAX_SURFACE_HEIGHT, MAX_SURFACE_WIDTH};
use pn_sbc::{SbcThemeId, WorkspaceKind};

use super::event::parse_event;
use super::sanitize::{sanitize_err_token, schema_err};
use super::{
    DEFAULT_MAX_REPLAY_EVENTS, DEFAULT_MAX_REPLAY_FILE_BYTES, REPLAY_SCHEMA_VERSION, ReplayError,
    ReplayFixture,
};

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
