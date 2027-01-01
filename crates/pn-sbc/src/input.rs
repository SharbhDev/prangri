//! Hostile-boundary input sanitizer, ANSI key decoder, and strongly connected `FocusRing`.

use core::fmt;

use crate::scene::{PaneId, SbcScene};

/// Maximum byte length accepted for one paste or key-stream payload (`64 KiB`).
pub const MAX_INPUT_BYTES: usize = 65_536;

/// Canonical pane traversal order inside the `W2` four-pane layout.
const CANONICAL_PANES: [PaneId; 4] = [PaneId::Rail, PaneId::Editor, PaneId::Diff, PaneId::Terminal];

/// Normalized keyboard event decoded from raw terminal or host bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyEvent {
    Char(char),
    Enter,
    Backspace,
    Tab,
    BackTab,
    Escape,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    Ctrl(u8),
    F6,
}

/// Fail-closed validation errors returned by [`sanitize_paste_bytes`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputError {
    /// Payload exceeds [`MAX_INPUT_BYTES`].
    OversizedPayload { len: usize, max: usize },
    /// Payload is not valid UTF-8.
    InvalidUtf8,
    /// Payload holds bracketed-paste escape delimiters (`ESC[200~` or `ESC[201~`).
    BracketedPasteEscape,
    /// Payload holds disallowed escape, DEL, or C0 control bytes.
    ControlInjection,
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OversizedPayload { len, max } => {
                write!(f, "input payload length {len} exceeds maximum {max} bytes")
            }
            Self::InvalidUtf8 => f.write_str("input payload is not valid UTF-8"),
            Self::BracketedPasteEscape => {
                f.write_str("input payload contains bracketed-paste escape delimiters")
            }
            Self::ControlInjection => {
                f.write_str("input payload contains disallowed control or escape bytes")
            }
        }
    }
}

impl core::error::Error for InputError {}

pub(crate) const fn is_disallowed_invisible_or_bidi(ch: char) -> bool {
    matches!(
        ch,
        '\u{00AD}'
            | '\u{034F}'
            | '\u{0600}'..='\u{0605}'
            | '\u{061C}'
            | '\u{06DD}'
            | '\u{070F}'
            | '\u{0890}'..='\u{0891}'
            | '\u{08E2}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180B}'..='\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FE00}'..='\u{FE0E}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D173}'..='\u{1D17A}'
            | '\u{E0000}'..='\u{E007F}'
            | '\u{E0100}'..='\u{E01EF}'
    )
}

/// Validates untrusted paste bytes fail-closed and normalizes CRLF and CR line endings to LF.
pub fn sanitize_paste_bytes(raw: &[u8]) -> Result<String, InputError> {
    if raw.len() > MAX_INPUT_BYTES {
        return Err(InputError::OversizedPayload {
            len: raw.len(),
            max: MAX_INPUT_BYTES,
        });
    }
    let text = core::str::from_utf8(raw).map_err(|_| InputError::InvalidUtf8)?;
    if text.contains("\x1b[200~")
        || text.contains("\x1b[201~")
        || text.contains("\u{009B}200~")
        || text.contains("\u{009B}201~")
    {
        return Err(InputError::BracketedPasteEscape);
    }

    const MAX_INPUT_PREALLOC_BYTES: usize = 16_384;
    let mut out = String::with_capacity(text.len().min(MAX_INPUT_PREALLOC_BYTES));
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\x1b' | '\x7f' => return Err(InputError::ControlInjection),
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    let _ = chars.next();
                }
                out.push('\n');
            }
            '\n' | '\t' => out.push(ch),
            c if c.is_control() || is_disallowed_invisible_or_bidi(c) => {
                return Err(InputError::ControlInjection);
            }
            c => out.push(c),
        }
    }
    Ok(out)
}

/// Decodes up to [`MAX_INPUT_BYTES`] of raw ANSI input bytes into [`KeyEvent`] values.
///
/// Unknown or truncated escape sequences are skipped fail-closed without panicking.
#[must_use]
pub fn decode_ansi_keys(bytes: &[u8]) -> Vec<KeyEvent> {
    let limit = bytes.len().min(MAX_INPUT_BYTES);
    let input = &bytes[..limit];
    let mut events = Vec::new();
    let mut i = 0usize;

    while i < input.len() {
        let b = input[i];
        if b == 0x1b {
            if i + 1 >= input.len() {
                events.push(KeyEvent::Escape);
                break;
            }
            match input[i + 1] {
                b'[' => {
                    let (ev, next_idx) = decode_csi(input, i + 2);
                    if let Some(key) = ev {
                        events.push(key);
                    }
                    i = next_idx;
                }
                b'O' => {
                    // Skip SS3 final byte only if it is printable ASCII (do not swallow ESC/controls).
                    if i + 2 < input.len() && (0x20..=0x7e).contains(&input[i + 2]) {
                        i += 3;
                    } else {
                        i += 2;
                    }
                }
                b']' => {
                    // Skip OSC payload up to BEL (0x07) or ST (ESC \), failing closed on EOF.
                    i = skip_string_escape(input, i + 2, true);
                }
                b'P' | b'X' | b'^' | b'_' => {
                    // Skip DCS/SOS/PM/APC payload up to ST (ESC \), failing closed on EOF.
                    i = skip_string_escape(input, i + 2, false);
                }
                0x20..=0x2f => {
                    // Skip ECMA-48 nF escape sequence (intermediate 0x20..=0x2F, final 0x30..=0x7E).
                    let mut pos = i + 2;
                    while pos < input.len() && (0x20..=0x2f).contains(&input[pos]) {
                        pos += 1;
                    }
                    if pos < input.len() && (0x30..=0x7e).contains(&input[pos]) {
                        pos += 1;
                    }
                    i = pos;
                }
                _ => {
                    events.push(KeyEvent::Escape);
                    i += 1;
                }
            }
            continue;
        }

        match b {
            b'\r' | b'\n' => {
                if b == b'\r' && i + 1 < input.len() && input[i + 1] == b'\n' {
                    i += 2;
                } else {
                    i += 1;
                }
                events.push(KeyEvent::Enter);
            }
            b'\t' => {
                events.push(KeyEvent::Tab);
                i += 1;
            }
            0x7f | 0x08 => {
                events.push(KeyEvent::Backspace);
                i += 1;
            }
            0x01..=0x1a => {
                events.push(KeyEvent::Ctrl(b'a' + (b - 1)));
                i += 1;
            }
            0x00 | 0x1c..=0x1f => {
                i += 1;
            }
            _ => {
                let tail = &input[i..];
                if let Some(ch) = decode_one_utf8_char(tail) {
                    let next = i + ch.len_utf8();
                    match ch {
                        '\u{009B}' => {
                            let (ev, next_idx) = decode_csi(input, next);
                            if let Some(key) = ev {
                                events.push(key);
                            }
                            i = next_idx;
                        }
                        '\u{008F}' => {
                            // Skip C1 SS3 final byte only if it is printable ASCII.
                            if next < input.len() && (0x20..=0x7e).contains(&input[next]) {
                                i = next + 1;
                            } else {
                                i = next;
                            }
                        }
                        '\u{009D}' => {
                            // Skip C1 OSC payload up to BEL, ESC \, or C1 ST (U+009C).
                            i = skip_string_escape(input, next, true);
                        }
                        '\u{0090}' | '\u{0098}' | '\u{009E}' | '\u{009F}' => {
                            // Skip C1 DCS/SOS/PM/APC payload up to ESC \ or C1 ST (U+009C).
                            i = skip_string_escape(input, next, false);
                        }
                        _ => {
                            if !ch.is_control() && !is_disallowed_invisible_or_bidi(ch) {
                                events.push(KeyEvent::Char(ch));
                            }
                            i = next;
                        }
                    }
                } else {
                    i += 1;
                }
            }
        }
    }

    events
}

fn skip_string_escape(input: &[u8], start: usize, allow_bel: bool) -> usize {
    let mut i = start;
    while i < input.len() {
        let b = input[i];
        if allow_bel && b == 0x07 {
            return i + 1;
        }
        if b == 0x1b && i + 1 < input.len() && input[i + 1] == b'\\' {
            return i + 2;
        }
        if b == 0xC2 && i + 1 < input.len() && input[i + 1] == 0x9C {
            return i + 2;
        }
        i += 1;
    }
    input.len()
}

fn decode_csi(input: &[u8], start: usize) -> (Option<KeyEvent>, usize) {
    if start >= input.len() {
        return (None, input.len());
    }
    let mut pos = start;
    while pos < input.len() && (0x30..=0x3f).contains(&input[pos]) {
        pos += 1;
    }
    let params_end = pos;
    while pos < input.len() && (0x20..=0x2f).contains(&input[pos]) {
        pos += 1;
    }
    if pos >= input.len() || !(0x40..=0x7e).contains(&input[pos]) {
        return (None, pos);
    }
    let params = &input[start..params_end];
    let has_intermediates = pos > params_end;
    let final_byte = input[pos];
    let event = if has_intermediates {
        None
    } else {
        match (params, final_byte) {
            (b"", b'A') => Some(KeyEvent::Up),
            (b"", b'B') => Some(KeyEvent::Down),
            (b"", b'C') => Some(KeyEvent::Right),
            (b"", b'D') => Some(KeyEvent::Left),
            (b"", b'H') => Some(KeyEvent::Home),
            (b"", b'F') => Some(KeyEvent::End),
            (b"", b'Z') => Some(KeyEvent::BackTab),
            (b"5", b'~') => Some(KeyEvent::PageUp),
            (b"6", b'~') => Some(KeyEvent::PageDown),
            (b"17", b'~') => Some(KeyEvent::F6),
            _ => None,
        }
    };
    (event, pos + 1)
}

fn decode_one_utf8_char(bytes: &[u8]) -> Option<char> {
    let max_len = bytes.len().min(4);
    for len in 1..=max_len {
        if let Ok(s) = core::str::from_utf8(&bytes[..len]) {
            return s.chars().next();
        }
    }
    None
}

/// Cyclic keyboard focus ring over active panes in an [`SbcScene`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FocusRing {
    panes: Vec<PaneId>,
    index: usize,
}

impl FocusRing {
    /// Builds a focus ring from the visible panes of `scene` in canonical order.
    #[must_use]
    pub fn from_scene(scene: &SbcScene) -> Self {
        let mut panes = Vec::with_capacity(CANONICAL_PANES.len());
        for id in CANONICAL_PANES {
            if scene.pane(id).is_some() {
                panes.push(id);
            }
        }
        Self { panes, index: 0 }
    }

    /// Returns the currently focused pane, if any pane is visible.
    #[must_use]
    pub fn active(&self) -> Option<PaneId> {
        self.panes.get(self.index).copied()
    }

    /// Borrows the ordered slice of focusable panes.
    #[must_use]
    pub fn panes(&self) -> &[PaneId] {
        &self.panes
    }

    /// Advances focus forward by one pane with wrap-around.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<PaneId> {
        if self.panes.is_empty() {
            return None;
        }
        self.index = (self.index + 1) % self.panes.len();
        self.active()
    }

    /// Moves focus backward by one pane with wrap-around.
    pub fn prev(&mut self) -> Option<PaneId> {
        if self.panes.is_empty() {
            return None;
        }
        if self.index == 0 {
            self.index = self.panes.len() - 1;
        } else {
            self.index -= 1;
        }
        self.active()
    }

    /// Moves focus directly to `id` if it is present in the ring.
    pub fn focus(&mut self, id: PaneId) -> bool {
        if let Some(pos) = self.panes.iter().position(|&p| p == id) {
            self.index = pos;
            true
        } else {
            false
        }
    }

    /// Verifies that the ring is empty or every active pane is reachable in `<= len` steps
    /// via both forward (`next`) and backward (`prev`) traversal, with zero traps.
    #[must_use]
    pub fn verify_strongly_connected(&self) -> bool {
        let n = self.panes.len();
        if n == 0 {
            return true;
        }
        for &start in &self.panes {
            let mut probe = self.clone();
            if !probe.focus(start) {
                return false;
            }
            let mut fwd = vec![false; n];
            for _ in 0..n {
                if let Some(cur) = probe.next()
                    && let Some(pos) = self.panes.iter().position(|&p| p == cur)
                {
                    fwd[pos] = true;
                }
            }
            if !fwd.into_iter().all(|v| v) {
                return false;
            }

            if !probe.focus(start) {
                return false;
            }
            let mut rev = vec![false; n];
            for _ in 0..n {
                if let Some(cur) = probe.prev()
                    && let Some(pos) = self.panes.iter().position(|&p| p == cur)
                {
                    rev[pos] = true;
                }
            }
            if !rev.into_iter().all(|v| v) {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_paste_rejects_bidi_zero_width_and_unicode_tags() {
        for bad in [
            "safe\u{202E}evil",
            "safe\u{2066}iso",
            "safe\u{200B}zwsp",
            "safe\u{2028}ls",
            "safe\u{2029}ps",
            "safe\u{00AD}shy",
            "safe\u{3164}hf",
            "\u{FEFF}bom",
            "tag\u{E0041}x",
        ] {
            assert_eq!(
                sanitize_paste_bytes(bad.as_bytes()),
                Err(InputError::ControlInjection)
            );
        }
        for paste in ["x\u{009B}200~y", "x\u{009B}201~y"] {
            assert_eq!(
                sanitize_paste_bytes(paste.as_bytes()),
                Err(InputError::BracketedPasteEscape)
            );
        }
    }

    #[test]
    fn decode_ansi_keys_skips_osc_dcs_apc_bodies_and_invisibles() {
        let stream = concat!(
            "a",
            "\x1b]52;c;ZXZpbA==\x07",
            "\x1b]0;title\x1b\\",
            "\x1bP+q544e\x1b\\",
            "\x1b_Gi=1\x1b\\",
            "\u{202E}\u{200B}\u{E0041}",
            "b",
            "\x1b]unterminated_evil"
        );
        assert_eq!(
            decode_ansi_keys(stream.as_bytes()),
            vec![KeyEvent::Char('a'), KeyEvent::Char('b')]
        );
    }

    #[test]
    fn decode_ansi_keys_handles_c1_csi_osc_dcs_apc_and_c1_st() {
        let stream = concat!(
            "\u{009B}A",
            "\u{009B}31m",
            "\u{009D}0;title\x07",
            "\u{009D}0;title\u{009C}",
            "\u{0090}dcs\u{009C}",
            "\u{009F}apc\u{009C}",
            "\u{008F}P",
            "x",
            "\u{009D}evil"
        );
        assert_eq!(
            decode_ansi_keys(stream.as_bytes()),
            vec![KeyEvent::Up, KeyEvent::Char('x')]
        );
    }

    #[test]
    fn rejects_non_vs16_variation_selectors_and_deprecated_format_controls() {
        for bad in [
            "ok\u{206A}fmt",
            "ok\u{206F}fmt",
            "ok\u{FE00}vs",
            "ok\u{FE0E}vs",
            "ok\u{E0100}vs",
            "ok\u{E01EF}vs",
            "ok\u{FFF9}ann",
            "ok\u{FFFB}ann",
        ] {
            assert_eq!(
                sanitize_paste_bytes(bad.as_bytes()),
                Err(InputError::ControlInjection)
            );
        }
        assert_eq!(
            sanitize_paste_bytes("ok\u{FE0F}".as_bytes()),
            Ok("ok\u{FE0F}".to_owned())
        );
        let stream = "a\u{FE00}\u{FE0F}\u{E0100}\u{206A}b";
        assert_eq!(
            decode_ansi_keys(stream.as_bytes()),
            vec![
                KeyEvent::Char('a'),
                KeyEvent::Char('\u{FE0F}'),
                KeyEvent::Char('b')
            ]
        );
    }

    #[test]
    fn rejects_m26_pn_assure_03_invisible_format_ranges_and_keeps_vs16() {
        let hostile_chars = [
            '\u{0600}',
            '\u{06DD}',
            '\u{070F}',
            '\u{0890}',
            '\u{08E2}',
            '\u{180B}',
            '\u{1BCA0}',
            '\u{1D173}',
        ];
        for ch in hostile_chars {
            let payload = format!("ok{ch}end");
            assert_eq!(
                sanitize_paste_bytes(payload.as_bytes()),
                Err(InputError::ControlInjection),
                "expected U+{:04X} rejected in sanitize_paste_bytes",
                ch as u32
            );
            let stream = format!("a{ch}b");
            assert_eq!(
                decode_ansi_keys(stream.as_bytes()),
                vec![KeyEvent::Char('a'), KeyEvent::Char('b')],
                "expected U+{:04X} dropped in decode_ansi_keys",
                ch as u32
            );
        }
        assert_eq!(
            sanitize_paste_bytes("ok\u{FE0F}".as_bytes()),
            Ok("ok\u{FE0F}".to_owned())
        );
    }

    #[test]
    fn decode_ansi_keys_stops_malformed_csi_and_consumes_nf_escapes_cleanly() {
        assert_eq!(
            decode_ansi_keys(b"\x1b[31\nhi"),
            vec![KeyEvent::Enter, KeyEvent::Char('h'), KeyEvent::Char('i')]
        );
        assert_eq!(decode_ansi_keys(b"\x1b[31\x1b[A"), vec![KeyEvent::Up]);
        assert_eq!(
            decode_ansi_keys(b"\x1b(B\x1b#8\x1b%G\x1b[2 qok"),
            vec![KeyEvent::Char('o'), KeyEvent::Char('k')]
        );
        assert_eq!(decode_ansi_keys(b"\x1bO\x1b[A"), vec![KeyEvent::Up]);
        assert_eq!(
            decode_ansi_keys("\u{008F}\x1b[B".as_bytes()),
            vec![KeyEvent::Down]
        );
    }
}
