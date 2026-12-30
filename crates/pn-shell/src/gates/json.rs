//! Zero-dependency RFC 8259 JSON encoding for gate reports and probes.

use super::GateSuiteReport;

/// Writes RFC 8259 JSON-escaped text to any [`core::fmt::Write`] sink with zero per-call allocation.
pub fn write_json_escaped<W: core::fmt::Write>(out: &mut W, input: &str) -> core::fmt::Result {
    for ch in input.chars() {
        match ch {
            '"' => out.write_str("\\\"")?,
            '\\' => out.write_str("\\\\")?,
            '\x08' => out.write_str("\\b")?,
            '\x0C' => out.write_str("\\f")?,
            '\n' => out.write_str("\\n")?,
            '\r' => out.write_str("\\r")?,
            '\t' => out.write_str("\\t")?,
            c if (c as u32) < 0x20 => {
                let code = c as u32;
                write!(out, "\\u{code:04x}")?;
            }
            c => out.write_char(c)?,
        }
    }
    Ok(())
}

pub(super) fn push_json_escaped(out: &mut String, input: &str) {
    let _ = write_json_escaped(out, input);
}

impl GateSuiteReport {
    /// Serializes the report into compact deterministic JSON with zero external crates.
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut out = String::with_capacity(256 + self.gates.len() * 96);
        out.push_str("{\"candidate\":\"");
        push_json_escaped(&mut out, self.candidate);
        out.push_str("\",\"version\":\"");
        push_json_escaped(&mut out, self.version);
        let _ = std::fmt::Write::write_fmt(
            &mut out,
            format_args!(
                "\",\"tier0_pass\":{},\"hard_fail_breached\":{},\"all_passed\":{},\"gates\":[",
                self.tier0_pass, self.hard_fail_breached, self.all_passed
            ),
        );
        for (idx, g) in self.gates.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            out.push_str("{\"id\":\"");
            push_json_escaped(&mut out, g.id);
            let _ = std::fmt::Write::write_fmt(
                &mut out,
                format_args!("\",\"passed\":{},\"detail\":\"", g.passed),
            );
            push_json_escaped(&mut out, &g.detail);
            out.push_str("\"}");
        }
        out.push_str("]}");
        out
    }
}
