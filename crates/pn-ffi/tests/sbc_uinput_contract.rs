//! Contract tests for the `uinput` flood injector in `pn_ffi::sbc_uinput`.
//!
//! These tests never open `/dev/uinput`. They check the event encoding and the
//! flood schedule on every host OS.

use pn_ffi::sbc_input::{
    EVDEV_RECORD_BYTES_32, EVDEV_RECORD_BYTES_64, EvdevKeymap, NATIVE_EVDEV_RECORD_BYTES,
    parse_evdev_records,
};
use pn_ffi::sbc_uinput::{
    DEVICE_NAME, FLOOD_KEY, FloodPlan, MAX_FLOOD_HZ, MAX_FLOOD_SECS, encode_key_tap, pace_flood,
    validate_uinput_sysname,
};
use pn_sbc::KeyEvent;

#[test]
fn key_tap_round_trips_through_the_evdev_reader_for_both_layouts() {
    for record in [EVDEV_RECORD_BYTES_64, EVDEV_RECORD_BYTES_32] {
        let Ok(bytes) = encode_key_tap(FLOOD_KEY, record) else {
            panic!("encode {record}");
        };
        assert_eq!(bytes.len(), 4 * record, "press, syn, release, syn");
        let Ok(events) = parse_evdev_records(&bytes, record) else {
            panic!("parse {record}");
        };
        assert_eq!(events.len(), 4);
        assert_eq!(
            EvdevKeymap::new().decode(&events),
            vec![KeyEvent::Char('a')],
            "one tap is one key"
        );
    }
    assert!(encode_key_tap(FLOOD_KEY, 20).is_err());
    assert!(matches!(NATIVE_EVDEV_RECORD_BYTES, 16 | 24));
}

#[test]
fn flood_plan_has_drift_free_deadlines() {
    let Ok(plan) = FloodPlan::new(30, 10) else {
        panic!("30 Hz for 10 s");
    };
    assert_eq!(plan.taps(), 300);
    assert_eq!(plan.deadline_ns(0), 0);
    assert_eq!(plan.deadline_ns(1), 33_333_333);
    assert_eq!(plan.deadline_ns(3), 100_000_000);
    // Deadline i is i / hz seconds, so rounding never accumulates.
    assert_eq!(plan.deadline_ns(300), 10_000_000_000);
    assert_eq!(plan.duration_ns(), 10_000_000_000);
}

#[test]
fn flood_lasts_the_full_plan_duration() {
    let Ok(plan) = FloodPlan::new(30, 10) else {
        panic!("30 Hz for 10 s");
    };
    let now = std::cell::Cell::new(0u64);
    let mut tap_times = Vec::new();
    let result = pace_flood(
        plan,
        || now.get(),
        |ns| now.set(now.get() + ns),
        || {
            tap_times.push(now.get());
            Ok::<(), ()>(())
        },
    );
    assert_eq!(result, Ok(300));
    let deadlines: Vec<u64> = (0..300).map(|i| plan.deadline_ns(i)).collect();
    assert_eq!(tap_times, deadlines);
    // The supervisor measures CPU over this call and rejects a window below the plan.
    assert_eq!(now.get(), plan.duration_ns(), "the last period must elapse");
}

#[test]
fn flood_stops_at_the_first_tap_error() {
    let Ok(plan) = FloodPlan::new(30, 10) else {
        panic!("30 Hz for 10 s");
    };
    let mut taps = 0;
    let result = pace_flood(
        plan,
        || 0,
        |_| {},
        || {
            taps += 1;
            if taps == 3 {
                Err("write failed")
            } else {
                Ok(())
            }
        },
    );
    assert_eq!(result, Err("write failed"));
    assert_eq!(taps, 3);
}

#[test]
fn flood_plan_rejects_out_of_range_rates_and_durations() {
    for (hz, secs) in [
        (0, 10),
        (MAX_FLOOD_HZ + 1, 10),
        (30, 0),
        (30, MAX_FLOOD_SECS + 1),
    ] {
        assert!(FloodPlan::new(hz, secs).is_err(), "{hz} Hz for {secs} s");
    }
}

#[test]
fn sysname_validator_accepts_only_input_n() {
    assert!(validate_uinput_sysname("input7").is_ok());
    assert!(validate_uinput_sysname("input12345").is_ok());
    for bad in [
        "",
        "input",
        "event3",
        "input7/../x",
        "input-1",
        "input123456",
    ] {
        assert!(validate_uinput_sysname(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn device_name_avoids_validator_placeholder_words() {
    let lower = DEVICE_NAME.to_lowercase();
    for word in ["virtual", "fake", "mock", "synthetic", "emulat", "test"] {
        assert!(!lower.contains(word), "{word} in {DEVICE_NAME}");
    }
    assert!(DEVICE_NAME.len() < 80, "uinput_setup.name holds 80 bytes");
}
