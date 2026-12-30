//! Opt-in Linux evdev keyboard input path for `pn-ffi --features sbc-kms`.
//!
//! The reader accepts only `/dev/input/event<N>` nodes, reads at most
//! [`MAX_EVDEV_READ_RECORDS`] records per call, and feeds the decoded key stream
//! into the `pn-sbc` [`KeyEvent`] model. The record parser and keymap are
//! host-independent, so contract tests replay recorded captures on every OS.

use std::path::Path;

use pn_sbc::KeyEvent;

use crate::sbc_kms::{KmsError, sanitize_drm_path_for_error, validate_drm_device_path};

/// Required prefix for an evdev device node.
pub const EVDEV_PATH_PREFIX: &str = "/dev/input/event";
/// Maximum count of decimal digits after [`EVDEV_PATH_PREFIX`].
pub const MAX_EVDEV_INDEX_DIGITS: usize = 4;
/// Maximum count of `input_event` records parsed from one read.
pub const MAX_EVDEV_READ_RECORDS: usize = 64;
/// `input_event` record size on 64-bit Linux (`timeval` of two 64-bit words).
pub const EVDEV_RECORD_BYTES_64: usize = 24;
/// `input_event` record size on 32-bit Linux (`timeval` of two 32-bit words).
pub const EVDEV_RECORD_BYTES_32: usize = 16;
/// `input_event` record size for the host pointer width.
pub const NATIVE_EVDEV_RECORD_BYTES: usize = 2 * size_of::<usize>() + 8;
/// `EV_KEY` event type.
pub const EV_KEY: u16 = 0x01;

const KEY_RELEASE: i32 = 0;
const KEY_PRESS: i32 = 1;
const KEY_REPEAT: i32 = 2;

const KEY_LEFTCTRL: u16 = 29;
const KEY_LEFTSHIFT: u16 = 42;
const KEY_RIGHTSHIFT: u16 = 54;
const KEY_CAPSLOCK: u16 = 58;
const KEY_RIGHTCTRL: u16 = 97;

/// One decoded `input_event` record without its timestamp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EvdevEvent {
    /// Event type (`EV_KEY`, `EV_SYN`, `EV_MSC`, and others).
    pub kind: u16,
    /// Event code (key code for `EV_KEY`).
    pub code: u16,
    /// Event value (`0` release, `1` press, `2` repeat for `EV_KEY`).
    pub value: i32,
}

fn input_err(path: &Path, detail: impl Into<String>) -> KmsError {
    KmsError::InputDevice {
        path: sanitize_drm_path_for_error(path),
        detail: detail.into(),
    }
}

fn stream_err(detail: impl Into<String>) -> KmsError {
    KmsError::InputDevice {
        path: String::new(),
        detail: detail.into(),
    }
}

/// Validates an evdev path with the DRM path rules, then requires the exact
/// form `/dev/input/event<N>` with one to four ASCII digits.
pub fn validate_evdev_device_path(path: &Path) -> Result<(), KmsError> {
    if let Err(err) = validate_drm_device_path(path) {
        let detail = match err {
            KmsError::DeviceUnavailable { detail, .. } => detail.replace("DRM", "evdev"),
            other => other.to_string(),
        };
        return Err(input_err(path, detail));
    }
    let raw = path.to_string_lossy();
    let index = raw.strip_prefix(EVDEV_PATH_PREFIX).unwrap_or("");
    if index.is_empty()
        || index.len() > MAX_EVDEV_INDEX_DIGITS
        || !index.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(input_err(
            path,
            format!(
                "evdev device path must match {EVDEV_PATH_PREFIX}N with 1 to {MAX_EVDEV_INDEX_DIGITS} digits"
            ),
        ));
    }
    Ok(())
}

/// Parses whole `input_event` records in host byte order.
///
/// `record_bytes` must be [`EVDEV_RECORD_BYTES_64`] or [`EVDEV_RECORD_BYTES_32`].
/// Partial records and reads above [`MAX_EVDEV_READ_RECORDS`] fail closed.
pub fn parse_evdev_records(bytes: &[u8], record_bytes: usize) -> Result<Vec<EvdevEvent>, KmsError> {
    let header = match record_bytes {
        EVDEV_RECORD_BYTES_64 => 16,
        EVDEV_RECORD_BYTES_32 => 8,
        other => {
            return Err(stream_err(format!(
                "unsupported evdev record size {other} (expected 16 or 24)"
            )));
        }
    };
    if !bytes.len().is_multiple_of(record_bytes) {
        return Err(stream_err(format!(
            "partial evdev record: {} bytes is not a multiple of {record_bytes}",
            bytes.len()
        )));
    }
    let count = bytes.len() / record_bytes;
    if count > MAX_EVDEV_READ_RECORDS {
        return Err(stream_err(format!(
            "evdev read of {count} records exceeds cap {MAX_EVDEV_READ_RECORDS}"
        )));
    }
    Ok(bytes
        .chunks_exact(record_bytes)
        .map(|rec| EvdevEvent {
            kind: u16::from_ne_bytes([rec[header], rec[header + 1]]),
            code: u16::from_ne_bytes([rec[header + 2], rec[header + 3]]),
            value: i32::from_ne_bytes([
                rec[header + 4],
                rec[header + 5],
                rec[header + 6],
                rec[header + 7],
            ]),
        })
        .collect())
}

/// Stateful US-layout keymap from evdev key codes to [`KeyEvent`] values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EvdevKeymap {
    left_shift: bool,
    right_shift: bool,
    left_ctrl: bool,
    right_ctrl: bool,
    caps_lock: bool,
}

const LETTERS: [(u16, u8); 26] = [
    (30, b'a'),
    (48, b'b'),
    (46, b'c'),
    (32, b'd'),
    (18, b'e'),
    (33, b'f'),
    (34, b'g'),
    (35, b'h'),
    (23, b'i'),
    (36, b'j'),
    (37, b'k'),
    (38, b'l'),
    (50, b'm'),
    (49, b'n'),
    (24, b'o'),
    (25, b'p'),
    (16, b'q'),
    (19, b'r'),
    (31, b's'),
    (20, b't'),
    (22, b'u'),
    (47, b'v'),
    (17, b'w'),
    (45, b'x'),
    (21, b'y'),
    (44, b'z'),
];

const SYMBOLS: [(u16, u8, u8); 21] = [
    (2, b'1', b'!'),
    (3, b'2', b'@'),
    (4, b'3', b'#'),
    (5, b'4', b'$'),
    (6, b'5', b'%'),
    (7, b'6', b'^'),
    (8, b'7', b'&'),
    (9, b'8', b'*'),
    (10, b'9', b'('),
    (11, b'0', b')'),
    (12, b'-', b'_'),
    (13, b'=', b'+'),
    (26, b'[', b'{'),
    (27, b']', b'}'),
    (39, b';', b':'),
    (40, b'\'', b'"'),
    (41, b'`', b'~'),
    (43, b'\\', b'|'),
    (51, b',', b'<'),
    (52, b'.', b'>'),
    (53, b'/', b'?'),
];

impl EvdevKeymap {
    /// Returns a keymap with every modifier released and Caps Lock off.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            left_shift: false,
            right_shift: false,
            left_ctrl: false,
            right_ctrl: false,
            caps_lock: false,
        }
    }

    const fn shift(&self) -> bool {
        self.left_shift || self.right_shift
    }

    const fn ctrl(&self) -> bool {
        self.left_ctrl || self.right_ctrl
    }

    /// Decodes `events` into key events. Releases, unknown codes, and non-key
    /// events produce no output. Press and auto-repeat both emit a key.
    pub fn decode(&mut self, events: &[EvdevEvent]) -> Vec<KeyEvent> {
        let mut out = Vec::new();
        for ev in events {
            if ev.kind != EV_KEY || !matches!(ev.value, KEY_RELEASE | KEY_PRESS | KEY_REPEAT) {
                continue;
            }
            let down = ev.value != KEY_RELEASE;
            match ev.code {
                KEY_LEFTSHIFT => self.left_shift = down,
                KEY_RIGHTSHIFT => self.right_shift = down,
                KEY_LEFTCTRL => self.left_ctrl = down,
                KEY_RIGHTCTRL => self.right_ctrl = down,
                KEY_CAPSLOCK => {
                    if ev.value == KEY_PRESS {
                        self.caps_lock = !self.caps_lock;
                    }
                }
                code if down => {
                    if let Some(key) = self.map_key(code) {
                        out.push(key);
                    }
                }
                _ => {}
            }
        }
        out
    }

    fn map_key(&self, code: u16) -> Option<KeyEvent> {
        let fixed = match code {
            1 => Some(KeyEvent::Escape),
            14 => Some(KeyEvent::Backspace),
            15 if self.shift() => Some(KeyEvent::BackTab),
            15 => Some(KeyEvent::Tab),
            28 | 96 => Some(KeyEvent::Enter),
            57 => Some(KeyEvent::Char(' ')),
            64 => Some(KeyEvent::F6),
            102 => Some(KeyEvent::Home),
            103 => Some(KeyEvent::Up),
            104 => Some(KeyEvent::PageUp),
            105 => Some(KeyEvent::Left),
            106 => Some(KeyEvent::Right),
            107 => Some(KeyEvent::End),
            108 => Some(KeyEvent::Down),
            109 => Some(KeyEvent::PageDown),
            _ => None,
        };
        if fixed.is_some() {
            return fixed;
        }
        if let Some(&(_, letter)) = LETTERS.iter().find(|(c, _)| *c == code) {
            if self.ctrl() {
                return Some(KeyEvent::Ctrl(letter));
            }
            let upper = self.shift() != self.caps_lock;
            let byte = if upper {
                letter.to_ascii_uppercase()
            } else {
                letter
            };
            return Some(KeyEvent::Char(char::from(byte)));
        }
        if self.ctrl() {
            return None;
        }
        SYMBOLS
            .iter()
            .find(|(c, _, _)| *c == code)
            .map(|&(_, plain, shifted)| {
                KeyEvent::Char(char::from(if self.shift() { shifted } else { plain }))
            })
    }
}

/// Bounded, non-blocking evdev reader for one validated `/dev/input/event<N>` node.
pub struct EvdevReader {
    #[cfg(target_os = "linux")]
    file: std::fs::File,
    keymap: EvdevKeymap,
}

impl EvdevReader {
    /// Validates and opens `path` read-only, non-blocking, and close-on-exec.
    pub fn open(path: &Path) -> Result<Self, KmsError> {
        validate_evdev_device_path(path)?;
        #[cfg(target_os = "linux")]
        {
            use std::os::unix::fs::OpenOptionsExt;
            const O_NONBLOCK: i32 = 0o4000;
            const O_CLOEXEC: i32 = 0o2000000;
            let meta =
                std::fs::symlink_metadata(path).map_err(|e| input_err(path, e.to_string()))?;
            if meta.file_type().is_symlink() {
                return Err(input_err(path, "evdev device path must not be a symlink"));
            }
            let file = std::fs::OpenOptions::new()
                .read(true)
                .custom_flags(O_NONBLOCK | O_CLOEXEC)
                .open(path)
                .map_err(|e| input_err(path, e.to_string()))?;
            Ok(Self {
                file,
                keymap: EvdevKeymap::new(),
            })
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = EvdevKeymap::new();
            Err(KmsError::UnsupportedHost)
        }
    }

    /// Returns the raw descriptor for `poll`.
    #[cfg(target_os = "linux")]
    #[must_use]
    pub fn raw_fd(&self) -> std::os::unix::io::RawFd {
        use std::os::unix::io::AsRawFd;
        self.file.as_raw_fd()
    }

    /// Reads at most [`MAX_EVDEV_READ_RECORDS`] records and decodes them.
    ///
    /// Returns an empty list when no input is pending.
    pub fn read_keys(&mut self) -> Result<Vec<KeyEvent>, KmsError> {
        #[cfg(target_os = "linux")]
        {
            use std::io::Read;
            let mut buf = [0u8; MAX_EVDEV_READ_RECORDS * EVDEV_RECORD_BYTES_64];
            let len = MAX_EVDEV_READ_RECORDS * NATIVE_EVDEV_RECORD_BYTES;
            let n = match self.file.read(&mut buf[..len]) {
                Ok(n) => n,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => 0,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => 0,
                Err(e) => return Err(stream_err(e.to_string())),
            };
            let events = parse_evdev_records(&buf[..n], NATIVE_EVDEV_RECORD_BYTES)?;
            Ok(self.keymap.decode(&events))
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = &mut self.keymap;
            Err(KmsError::UnsupportedHost)
        }
    }
}
