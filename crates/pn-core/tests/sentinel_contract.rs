//! Contract tests for `pn_core::sentinel` (`graphics-boot-sentinel.v1`).

use pn_core::sentinel::{
    BootSentinelState, MAX_SENTINEL_BYTES, SENTINEL_SCHEMA_V1, SentinelParseError, SentinelStatus,
    parse_v1,
};

#[test]
fn clean_boot_frame0_disarm_keeps_next_boot_nominal() {
    let (mut state, quarantined) = BootSentinelState::on_startup(None);
    assert!(!quarantined);
    assert!(!state.is_quarantined());
    assert_eq!(state.status(), SentinelStatus::Armed { boot_seq: 1 });

    state.on_frame0_fence_complete();
    assert_eq!(state.status(), SentinelStatus::Disarmed);

    let (next, next_quarantined) = BootSentinelState::on_startup(Some(state.status()));
    assert!(!next_quarantined);
    assert_eq!(next.status(), SentinelStatus::Armed { boot_seq: 1 });
}

#[test]
fn dormant_0hz_clean_exit_disarm_keeps_next_boot_nominal() {
    let (mut state, quarantined) = BootSentinelState::on_startup(Some(SentinelStatus::Disarmed));
    assert!(!quarantined);
    assert_eq!(state.status(), SentinelStatus::Armed { boot_seq: 1 });

    // Single-frame quit without Frame-0 fence still disarms on clean exit.
    state.on_clean_exit();
    assert_eq!(state.status(), SentinelStatus::Disarmed);

    let (next, next_quarantined) = BootSentinelState::on_startup(Some(state.status()));
    assert!(!next_quarantined);
    assert_eq!(next.status(), SentinelStatus::Armed { boot_seq: 1 });
}

#[test]
fn crash_while_armed_latches_quarantine_until_explicit_reset() {
    let (mut state, quarantined) =
        BootSentinelState::on_startup(Some(SentinelStatus::Armed { boot_seq: 7 }));
    assert!(quarantined);
    assert!(state.is_quarantined());
    assert_eq!(
        state.status(),
        SentinelStatus::Quarantined { failed_boot_seq: 7 }
    );

    // Frame-0 completion and clean exit must not clear quarantine.
    state.on_frame0_fence_complete();
    state.on_clean_exit();
    assert!(state.is_quarantined());
    assert_eq!(
        state.status(),
        SentinelStatus::Quarantined { failed_boot_seq: 7 }
    );

    // Subsequent startup while persisted status is Quarantined stays Quarantined.
    let (still, still_quarantined) = BootSentinelState::on_startup(Some(state.status()));
    assert!(still_quarantined);
    assert_eq!(
        still.status(),
        SentinelStatus::Quarantined { failed_boot_seq: 7 }
    );

    // Explicit user recovery clears quarantine.
    state.reset_quarantine();
    assert!(!state.is_quarantined());
    assert_eq!(state.status(), SentinelStatus::Disarmed);
}

#[test]
fn serialize_and_parse_round_trip_all_variants() {
    let cases = [
        SentinelStatus::Disarmed,
        SentinelStatus::Armed { boot_seq: 1 },
        SentinelStatus::Quarantined {
            failed_boot_seq: u64::MAX,
        },
    ];
    for expected in cases {
        let state = match expected {
            SentinelStatus::Disarmed => BootSentinelState::default(),
            SentinelStatus::Armed { .. } => BootSentinelState::on_startup(None).0,
            SentinelStatus::Quarantined { failed_boot_seq } => {
                BootSentinelState::on_startup(Some(SentinelStatus::Armed {
                    boot_seq: failed_boot_seq,
                }))
                .0
            }
        };
        let encoded = state.serialize_v1();
        assert!(encoded.len() <= MAX_SENTINEL_BYTES);
        assert!(encoded.contains(SENTINEL_SCHEMA_V1));
        assert_eq!(parse_v1(&encoded), Ok(expected));
        assert_eq!(parse_v1(encoded.trim_end_matches('\n')), Ok(expected));
    }
}

#[test]
fn parse_v1_rejects_malformed_and_hostile_inputs() {
    let dup = format!("schema={SENTINEL_SCHEMA_V1}\nstatus=armed\nstatus=disarmed\nboot_seq=1\n");
    assert_eq!(parse_v1(&dup), Err(SentinelParseError::DuplicateKey));

    let unknown = format!("schema={SENTINEL_SCHEMA_V1}\nstatus=disarmed\nboot_seq=0\nextra=1\n");
    assert_eq!(parse_v1(&unknown), Err(SentinelParseError::UnknownKey));

    let ctrl = format!("schema={SENTINEL_SCHEMA_V1}\r\nstatus=disarmed\nboot_seq=0\n");
    assert_eq!(parse_v1(&ctrl), Err(SentinelParseError::UnsafeChar));

    let bidi = format!("schema={SENTINEL_SCHEMA_V1}\nstatus=disarmed\u{202E}\nboot_seq=0\n");
    assert_eq!(parse_v1(&bidi), Err(SentinelParseError::UnsafeChar));

    let non_ascii = format!("schema={SENTINEL_SCHEMA_V1}\nstatus=disarméd\nboot_seq=0\n");
    assert_eq!(parse_v1(&non_ascii), Err(SentinelParseError::NonAscii));

    let trailing_blank = format!("schema={SENTINEL_SCHEMA_V1}\nstatus=disarmed\nboot_seq=0\n\n");
    assert_eq!(
        parse_v1(&trailing_blank),
        Err(SentinelParseError::TrailingJunk)
    );

    let bad_line = format!("schema={SENTINEL_SCHEMA_V1}\nstatus=disarmed\nboot_seq=0\njunk\n");
    assert_eq!(parse_v1(&bad_line), Err(SentinelParseError::InvalidLine));

    let too_large = "a".repeat(MAX_SENTINEL_BYTES + 1);
    assert_eq!(
        parse_v1(&too_large),
        Err(SentinelParseError::TooLarge {
            len: MAX_SENTINEL_BYTES + 1,
            max: MAX_SENTINEL_BYTES,
        })
    );

    let armed_zero = format!("schema={SENTINEL_SCHEMA_V1}\nstatus=armed\nboot_seq=0\n");
    assert_eq!(
        parse_v1(&armed_zero),
        Err(SentinelParseError::InvalidBootSeq)
    );

    let quarantined_zero = format!("schema={SENTINEL_SCHEMA_V1}\nstatus=quarantined\nboot_seq=0\n");
    assert_eq!(
        parse_v1(&quarantined_zero),
        Err(SentinelParseError::InvalidBootSeq)
    );

    let overflow =
        format!("schema={SENTINEL_SCHEMA_V1}\nstatus=armed\nboot_seq=18446744073709551616\n");
    assert_eq!(parse_v1(&overflow), Err(SentinelParseError::InvalidBootSeq));

    let bad_num = format!("schema={SENTINEL_SCHEMA_V1}\nstatus=armed\nboot_seq=+1\n");
    assert_eq!(parse_v1(&bad_num), Err(SentinelParseError::InvalidBootSeq));

    let bad_schema = "schema=other.v1\nstatus=disarmed\nboot_seq=0\n";
    assert_eq!(parse_v1(bad_schema), Err(SentinelParseError::InvalidSchema));

    let missing_key = format!("schema={SENTINEL_SCHEMA_V1}\nstatus=disarmed\n");
    assert_eq!(
        parse_v1(&missing_key),
        Err(SentinelParseError::MissingKey("boot_seq"))
    );

    let bad_status = format!("schema={SENTINEL_SCHEMA_V1}\nstatus=unknown\nboot_seq=1\n");
    assert_eq!(
        parse_v1(&bad_status),
        Err(SentinelParseError::InvalidStatus)
    );

    let disarmed_nonzero = format!("schema={SENTINEL_SCHEMA_V1}\nstatus=disarmed\nboot_seq=5\n");
    assert_eq!(
        parse_v1(&disarmed_nonzero),
        Err(SentinelParseError::InvalidBootSeq)
    );

    let leading_zero = format!("schema={SENTINEL_SCHEMA_V1}\nstatus=armed\nboot_seq=01\n");
    assert_eq!(
        parse_v1(&leading_zero),
        Err(SentinelParseError::InvalidBootSeq)
    );

    assert_eq!(parse_v1(""), Err(SentinelParseError::MissingKey("schema")));
}
