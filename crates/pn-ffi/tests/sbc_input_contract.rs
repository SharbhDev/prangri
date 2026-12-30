//! Contract tests for the opt-in `sbc-kms` evdev input path.
//!
//! The tests replay a recorded evdev capture through the bounded record parser and
//! the `pn-sbc` key decoder. They run on every host OS.

use std::path::Path;

use pn_ffi::sbc_input::{
    EV_KEY, EVDEV_RECORD_BYTES_32, EVDEV_RECORD_BYTES_64, EvdevEvent, EvdevKeymap, EvdevReader,
    MAX_EVDEV_READ_RECORDS, NATIVE_EVDEV_RECORD_BYTES, parse_evdev_records,
    validate_evdev_device_path,
};
use pn_ffi::sbc_kms::{KmsError, MAX_DRM_DEVICE_PATH_BYTES, kms_host_supported};
use pn_sbc::KeyEvent;

const KIOSK_FIXTURE: &str = include_str!("fixtures/evdev_kiosk_keys_le64.hex");

fn fixture_bytes(text: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        for tok in line.split_ascii_whitespace() {
            let Ok(byte) = u8::from_str_radix(tok, 16) else {
                panic!("bad hex token in fixture: {tok:?}");
            };
            out.push(byte);
        }
    }
    out
}

fn record32(kind: u16, code: u16, value: i32) -> Vec<u8> {
    let mut rec = Vec::with_capacity(EVDEV_RECORD_BYTES_32);
    rec.extend_from_slice(&1u32.to_ne_bytes());
    rec.extend_from_slice(&2u32.to_ne_bytes());
    rec.extend_from_slice(&kind.to_ne_bytes());
    rec.extend_from_slice(&code.to_ne_bytes());
    rec.extend_from_slice(&value.to_ne_bytes());
    rec
}

#[test]
fn native_record_size_matches_the_kernel_input_event_layout() {
    let expected = if cfg!(target_pointer_width = "64") {
        EVDEV_RECORD_BYTES_64
    } else {
        EVDEV_RECORD_BYTES_32
    };
    assert_eq!(NATIVE_EVDEV_RECORD_BYTES, expected);
    assert_eq!(EVDEV_RECORD_BYTES_64, 24);
    assert_eq!(EVDEV_RECORD_BYTES_32, 16);
}

#[cfg(target_endian = "little")]
#[test]
fn recorded_kiosk_capture_decodes_through_the_pn_sbc_key_decoder() {
    let bytes = fixture_bytes(KIOSK_FIXTURE);
    assert!(bytes.len().is_multiple_of(EVDEV_RECORD_BYTES_64));
    assert!(bytes.len() / EVDEV_RECORD_BYTES_64 > MAX_EVDEV_READ_RECORDS);

    let mut keymap = EvdevKeymap::new();
    let mut keys = Vec::new();
    // Replay in bounded chunks, as the kernel returns them from `read`.
    for chunk in bytes.chunks(MAX_EVDEV_READ_RECORDS * EVDEV_RECORD_BYTES_64) {
        let events = match parse_evdev_records(chunk, EVDEV_RECORD_BYTES_64) {
            Ok(events) => events,
            Err(err) => panic!("fixture chunk rejected: {err}"),
        };
        keys.extend(keymap.decode(&events));
    }
    assert_eq!(
        keys,
        vec![
            KeyEvent::Char('h'),
            KeyEvent::Char('i'),
            KeyEvent::Enter,
            KeyEvent::Char('A'),
            KeyEvent::Ctrl(b'c'),
            KeyEvent::Up,
            KeyEvent::Up,
            KeyEvent::F6,
            KeyEvent::BackTab,
            KeyEvent::Char('B'),
            KeyEvent::Escape,
            KeyEvent::Backspace,
            KeyEvent::Char('@'),
        ]
    );
}

#[test]
fn thirty_two_bit_records_parse_with_the_16_byte_layout() {
    let mut bytes = record32(EV_KEY, 30, 1);
    bytes.extend(record32(0, 0, 0));
    let events = parse_evdev_records(&bytes, EVDEV_RECORD_BYTES_32);
    assert_eq!(
        events,
        Ok(vec![
            EvdevEvent {
                kind: EV_KEY,
                code: 30,
                value: 1
            },
            EvdevEvent {
                kind: 0,
                code: 0,
                value: 0
            },
        ])
    );
    let mut keymap = EvdevKeymap::new();
    assert_eq!(
        keymap.decode(&events.unwrap_or_default()),
        vec![KeyEvent::Char('a')]
    );
}

#[test]
fn parser_fails_closed_on_partial_oversized_and_bad_layout_input() {
    let rec = record32(EV_KEY, 30, 1);
    assert!(matches!(
        parse_evdev_records(&rec[..10], EVDEV_RECORD_BYTES_32),
        Err(KmsError::InputDevice { .. })
    ));
    let oversized = rec.repeat(MAX_EVDEV_READ_RECORDS + 1);
    assert!(matches!(
        parse_evdev_records(&oversized, EVDEV_RECORD_BYTES_32),
        Err(KmsError::InputDevice { .. })
    ));
    let exact = rec.repeat(MAX_EVDEV_READ_RECORDS);
    assert_eq!(
        parse_evdev_records(&exact, EVDEV_RECORD_BYTES_32).map(|v| v.len()),
        Ok(MAX_EVDEV_READ_RECORDS)
    );
    for bad_layout in [0usize, 8, 20, 32] {
        assert!(matches!(
            parse_evdev_records(&rec, bad_layout),
            Err(KmsError::InputDevice { .. })
        ));
    }
    assert_eq!(parse_evdev_records(&[], EVDEV_RECORD_BYTES_32), Ok(vec![]));
}

#[test]
fn keymap_ignores_releases_unknown_codes_and_non_key_events() {
    let mut keymap = EvdevKeymap::new();
    let events = [
        EvdevEvent {
            kind: EV_KEY,
            code: 30,
            value: 0,
        },
        EvdevEvent {
            kind: EV_KEY,
            code: 0xFFFF,
            value: 1,
        },
        EvdevEvent {
            kind: 2,
            code: 0,
            value: 5,
        },
        EvdevEvent {
            kind: EV_KEY,
            code: 30,
            value: -7,
        },
    ];
    assert!(keymap.decode(&events).is_empty());
}

#[test]
fn keymap_releases_modifiers_so_later_keys_are_plain() {
    let mut keymap = EvdevKeymap::new();
    let press = |code| EvdevEvent {
        kind: EV_KEY,
        code,
        value: 1,
    };
    let release = |code| EvdevEvent {
        kind: EV_KEY,
        code,
        value: 0,
    };
    let keys = keymap.decode(&[press(97), press(46), release(97), press(46)]);
    assert_eq!(keys, vec![KeyEvent::Ctrl(b'c'), KeyEvent::Char('c')]);
}

#[test]
fn evdev_path_validator_accepts_only_dev_input_event_nodes() {
    for good in [
        "/dev/input/event0",
        "/dev/input/event7",
        "/dev/input/event1234",
    ] {
        assert_eq!(
            validate_evdev_device_path(Path::new(good)),
            Ok(()),
            "{good}"
        );
    }
    let oversized = format!("/dev/input/event{}", "1".repeat(MAX_DRM_DEVICE_PATH_BYTES));
    for bad in [
        "",
        "input/event0",
        "/dev/input/event",
        "/dev/input/event0a",
        "/dev/input/event12345",
        "/dev/input/mice",
        "/dev/input/mouse0",
        "/dev/dri/card0",
        "/dev/input/../input/event0",
        "/dev/input//event0",
        "/dev/input/event0/",
        "/dev/input/event\u{0663}",
        "/dev/input/event0\n",
        "/dev/input/event0\0",
        "/dev/input/event\u{202E}0",
        "/dev/input/event 0",
        oversized.as_str(),
    ] {
        let Err(err) = validate_evdev_device_path(Path::new(bad)) else {
            panic!("expected bad evdev path rejected: {bad:?}");
        };
        assert!(
            matches!(err, KmsError::InputDevice { .. }),
            "unexpected error variant for {bad:?}: {err:?}"
        );
        let msg = err.to_string();
        assert!(
            msg.len() < 512,
            "error message too long: {} bytes",
            msg.len()
        );
        assert!(
            !msg.chars().any(|ch| ch.is_control() || ch == '\u{202E}'),
            "unsafe character leaked into error: {msg:?}"
        );
    }
}

#[test]
fn evdev_reader_fails_closed_without_linux_or_device() {
    let missing = Path::new("/dev/input/event9999");
    let err = EvdevReader::open(missing).err();
    if kms_host_supported() {
        assert!(
            matches!(err, Some(KmsError::InputDevice { .. })),
            "unexpected open error: {err:?}"
        );
    } else {
        assert_eq!(err, Some(KmsError::UnsupportedHost));
    }
    assert!(matches!(
        EvdevReader::open(Path::new("/dev/dri/card0")).err(),
        Some(KmsError::InputDevice { .. })
    ));
}
