//! Strict readers for `.srx/gates.yaml` and the `DEFERRED.md` register.
//!
//! `gates::inspect_gates` reads the ledger line by line. This reader accepts only the one
//! line shape that the ledger uses, so no YAML form can hide an entry from either reader.

const GATE_KEYS: [&str; 4] = ["wave", "status", "threshold", "evidence"];

pub(super) struct Entry<'a> {
    pub id: &'a str,
    pub live: bool,
    /// Values in the order of [`GATE_KEYS`].
    values: [Option<&'a str>; GATE_KEYS.len()],
}

impl<'a> Entry<'a> {
    pub fn status(&self) -> Option<&'a str> {
        self.values[1]
    }

    pub fn evidence(&self) -> Option<&'a str> {
        self.values[3]
    }
}

/// One double-quoted scalar on one line, with no escape or inner quote.
fn quoted(raw: &str) -> Option<&str> {
    raw.strip_prefix('"')?
        .strip_suffix('"')
        .filter(|v| !v.contains(['"', '\\']))
}

pub(super) fn parse(ledger: &str) -> Result<Vec<Entry<'_>>, String> {
    let mut entries: Vec<Entry<'_>> = Vec::new();
    let mut live = None;
    let mut seen_sections = [false; 2];
    let mut in_entry = false;
    for (number, line) in ledger.lines().enumerate() {
        let bad = |why: &str| format!(".srx/gates.yaml line {}: {why}", number + 1);
        if line
            .chars()
            .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
        {
            return Err(bad("control or line separator character"));
        }
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some(section) = match line {
            "live_gates:" => Some(true),
            "roadmap_gates:" => Some(false),
            _ => None,
        } {
            if std::mem::replace(&mut seen_sections[usize::from(section)], true) {
                return Err(bad("repeated section"));
            }
            live = Some(section);
            in_entry = false;
            continue;
        }
        let Some(live) = live else {
            if line == "schema_version: 1" {
                continue;
            }
            return Err(bad("unexpected line before the gate sections"));
        };
        if let Some(id) = line.strip_prefix("  - id: ").and_then(quoted) {
            if entries.iter().any(|e| e.id == id) {
                return Err(bad("repeated gate id"));
            }
            entries.push(Entry {
                id,
                live,
                values: [None; GATE_KEYS.len()],
            });
            in_entry = true;
            continue;
        }
        let field = line
            .strip_prefix("    ")
            .and_then(|rest| rest.split_once(": "))
            .and_then(|(key, value)| {
                Some((GATE_KEYS.iter().position(|k| *k == key)?, quoted(value)?))
            });
        match (field, entries.last_mut()) {
            (Some((slot, value)), Some(entry)) if in_entry => {
                if entry.values[slot].replace(value).is_some() {
                    return Err(bad("repeated key"));
                }
            }
            _ => return Err(bad("unsupported line shape in a gate section")),
        }
    }
    Ok(entries)
}

fn first_cell(line: &str) -> &str {
    let row = line.trim().trim_start_matches('|');
    row.split('|').next().unwrap_or_default().trim()
}

/// Returns `text` without HTML comments. An open comment hides the rest of the file.
fn without_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once("<!--") {
        out.push_str(before);
        rest = after.split_once("-->").map_or("", |(_, tail)| tail);
    }
    out.push_str(rest);
    out
}

/// True when the rendered `| ID |` register table has a row for `id`.
pub(super) fn register_has_row(deferred: &str, id: &str) -> bool {
    let visible = without_comments(deferred);
    let mut fenced = false;
    let mut in_table = false;
    for line in visible.lines() {
        if line.trim_start().starts_with("```") || line.trim_start().starts_with("~~~") {
            fenced = !fenced;
            in_table = false;
        } else if !fenced && line.starts_with("| ID |") {
            in_table = true;
        } else if in_table && line.starts_with('|') {
            if first_cell(line).trim_matches('`') == id {
                return true;
            }
        } else {
            in_table = false;
        }
    }
    false
}

/// True when any line, visible or not, still has `id` as its first table cell.
pub(super) fn any_row_names(deferred: &str, id: &str) -> bool {
    deferred
        .lines()
        .any(|line| line.contains('|') && first_cell(line).trim_matches(['`', '~', '*', ' ']) == id)
}
