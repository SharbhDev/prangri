use super::*;

#[test]
fn rejects_deeply_nested_unknown_json_and_oversize_state_file() {
    let mut nested = String::from(
        "{\"schema_ver\":1,\"repo_root_hash\":\"abc\",\"mode\":\"ide_full\",\"left_rail_open\":true,\"split_ratios\":[0.5],\"extra\":",
    );
    for _ in 0..80 {
        nested.push('[');
    }
    for _ in 0..80 {
        nested.push(']');
    }
    nested.push('}');
    assert_eq!(
        decode_ui_state_json(&nested),
        Err(StateDecodeError::InvalidJson)
    );

    static SEQ: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "pn-platform-state-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&dir);
    assert!(fs::create_dir_all(&dir).is_ok());
    let state_path = dir.join("ui-state.v1.json");
    let rec = UiStateRecord::default();
    assert!(UiStateStore::save_atomic(&state_path, &rec).is_ok());
    assert_eq!(
        UiStateStore::load_or_rotate(&state_path).ok(),
        Some((rec, false))
    );

    let big = "a".repeat((MAX_UI_STATE_BYTES as usize) + 32);
    assert!(fs::write(&state_path, big).is_ok());
    assert!(UiStateStore::load_or_rotate(&state_path).is_err());

    #[cfg(unix)]
    {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let real = dir.join("real.json");
        assert!(fs::write(&real, "{}").is_ok());
        let link = dir.join("link.json");
        assert!(symlink(&real, &link).is_ok());
        assert!(UiStateStore::load_or_rotate(&link).is_err());
        assert!(UiStateStore::save_atomic(&link, &UiStateRecord::default()).is_err());

        let real_dir = dir.join("real-dir");
        assert!(fs::create_dir_all(&real_dir).is_ok());
        let link_dir = dir.join("link-dir");
        assert!(symlink(&real_dir, &link_dir).is_ok());
        let via_link_dir = link_dir.join("ui-state.v1.json");
        assert!(UiStateStore::save_atomic(&via_link_dir, &UiStateRecord::default()).is_err());

        let private_path = real_dir.join("private.json");
        assert!(UiStateStore::save_atomic(&private_path, &UiStateRecord::default()).is_ok());
        let mode = fs::metadata(&private_path)
            .ok()
            .map(|m| m.permissions().mode() & 0o777);
        assert_eq!(mode, Some(0o600));
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn roundtrips_rfc8259_escapes_and_rejects_malformed_numbers_duplicates_and_oversized_fields() {
    let with_escapes = UiStateRecord {
        schema_ver: UI_STATE_SCHEMA_VERSION,
        repo_root_hash: "a\x08b\x0cc\x1bd\u{1F680}".to_owned(),
        mode: WorkspaceKind::IdeFull,
        left_rail_open: true,
        split_ratios: vec![0.25, 0.75],
    };
    let encoded = encode_ui_state_json(&with_escapes);
    assert_eq!(decode_ui_state_json(&encoded), Ok(with_escapes));

    let mut p = JsonParser::new(r#""\u0041\uD83D\uDE80\b\f""#);
    assert_eq!(p.parse_string(), Ok("A\u{1F680}\x08\x0C".to_owned()));

    let mut lone_hi = JsonParser::new(r#""\uD83D""#);
    assert_eq!(lone_hi.parse_string(), Err(StateDecodeError::InvalidJson));
    let mut lone_lo = JsonParser::new(r#""\uDE80""#);
    assert_eq!(lone_lo.parse_string(), Err(StateDecodeError::InvalidJson));

    let dup_key = r#"{"schema_ver":1,"schema_ver":1,"repo_root_hash":"a","mode":"ide_full","left_rail_open":true,"split_ratios":[0.5]}"#;
    assert_eq!(
        decode_ui_state_json(dup_key),
        Err(StateDecodeError::InvalidJson)
    );

    let leading_zero = r#"{"schema_ver":01,"repo_root_hash":"a","mode":"ide_full","left_rail_open":true,"split_ratios":[0.5]}"#;
    assert_eq!(
        decode_ui_state_json(leading_zero),
        Err(StateDecodeError::InvalidJson)
    );

    let plus_sign = r#"{"schema_ver":+1,"repo_root_hash":"a","mode":"ide_full","left_rail_open":true,"split_ratios":[0.5]}"#;
    assert_eq!(
        decode_ui_state_json(plus_sign),
        Err(StateDecodeError::InvalidJson)
    );

    let trailing_dot = r#"{"schema_ver":1,"repo_root_hash":"a","mode":"ide_full","left_rail_open":true,"split_ratios":[1.]}"#;
    assert_eq!(
        decode_ui_state_json(trailing_dot),
        Err(StateDecodeError::InvalidJson)
    );

    let too_many_ratios = format!(
        r#"{{"schema_ver":1,"repo_root_hash":"a","mode":"ide_full","left_rail_open":true,"split_ratios":[{}]}}"#,
        vec!["0.5"; MAX_SPLIT_RATIOS + 1].join(",")
    );
    assert_eq!(
        decode_ui_state_json(&too_many_ratios),
        Err(StateDecodeError::InvalidValue("split_ratios"))
    );

    let huge_hash = format!(
        r#"{{"schema_ver":1,"repo_root_hash":"{}","mode":"ide_full","left_rail_open":true,"split_ratios":[0.5]}}"#,
        "a".repeat(MAX_REPO_ROOT_HASH_LEN + 1)
    );
    assert_eq!(
        decode_ui_state_json(&huge_hash),
        Err(StateDecodeError::InvalidValue("repo_root_hash"))
    );

    let dup_unknown = r#"{"schema_ver":1,"repo_root_hash":"a","mode":"ide_full","left_rail_open":true,"split_ratios":[0.5],"extra":1,"extra":2}"#;
    assert_eq!(
        decode_ui_state_json(dup_unknown),
        Err(StateDecodeError::InvalidJson)
    );

    let dup_nested = r#"{"schema_ver":1,"repo_root_hash":"a","mode":"ide_full","left_rail_open":true,"split_ratios":[0.5],"extra":{"a":1,"a":2}}"#;
    assert_eq!(
        decode_ui_state_json(dup_nested),
        Err(StateDecodeError::InvalidJson)
    );

    let huge_raw = " ".repeat((MAX_UI_STATE_BYTES as usize) + 1);
    assert_eq!(
        decode_ui_state_json(&huge_raw),
        Err(StateDecodeError::InvalidJson)
    );
}

#[test]
fn save_atomic_retries_past_preexisting_temp_file() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("pn-state-retry-{}-{nanos}", std::process::id()));
    assert!(fs::create_dir_all(&dir).is_ok());
    let target = dir.join("ui-state.v1.json");
    let pid = std::process::id();
    // Pre-seed several candidate sequence numbers so save_atomic exercises retry.
    for seq in 0..8u64 {
        let stale = dir.join(format!(".ui-state.v1.json.tmp.{pid}.{seq}"));
        assert!(fs::write(&stale, "stale").is_ok());
    }
    let rec = UiStateRecord {
        repo_root_hash: "retry-ok".to_owned(),
        ..UiStateRecord::default()
    };
    assert!(UiStateStore::save_atomic(&target, &rec).is_ok());
    assert_eq!(
        UiStateStore::load_or_rotate(&target).ok(),
        Some((rec, false))
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn load_or_rotate_rotates_non_utf8_file_and_json_parser_checks_literal_boundaries() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("pn-state-utf8-{}-{nanos}", std::process::id()));
    assert!(fs::create_dir_all(&dir).is_ok());
    let target = dir.join("ui-state.v1.json");
    let bak = dir.join("ui-state.v1.json.bak");
    assert!(fs::write(&target, [0xFFu8, 0xFE, 0x00, 0x80]).is_ok());
    assert_eq!(
        UiStateStore::load_or_rotate(&target).ok(),
        Some((UiStateRecord::default(), true))
    );
    assert!(bak.is_file());
    assert!(!target.exists());
    let _ = fs::remove_dir_all(&dir);

    let mut p_true = JsonParser::new("trueish");
    assert_eq!(
        p_true.parse_bool("flag"),
        Err(StateDecodeError::InvalidValue("flag"))
    );
    let mut p_false = JsonParser::new("false0");
    assert_eq!(
        p_false.parse_bool("flag"),
        Err(StateDecodeError::InvalidValue("flag"))
    );
    let mut p_null = JsonParser::new("nullx");
    assert_eq!(p_null.skip_value(0), Err(StateDecodeError::InvalidJson));
}

#[test]
fn encode_ui_state_json_caps_split_ratios_and_multibyte_repo_root_hash() {
    let mut ratios = Vec::with_capacity(100);
    for i in 0..100usize {
        let val = match i % 4 {
            0 => f32::NAN,
            1 => f32::INFINITY,
            2 => -5.0,
            _ => 2.0,
        };
        ratios.push(val);
    }
    let oversized = UiStateRecord {
        schema_ver: UI_STATE_SCHEMA_VERSION,
        repo_root_hash: "é".repeat(200),
        mode: WorkspaceKind::IdeFull,
        left_rail_open: true,
        split_ratios: ratios,
    };
    let encoded = encode_ui_state_json(&oversized);
    let decoded = decode_ui_state_json(&encoded);
    assert!(
        decoded.is_ok(),
        "capped encoded JSON failed decode: {decoded:?}"
    );
    if let Ok(rec) = decoded {
        assert_eq!(rec.split_ratios.len(), MAX_SPLIT_RATIOS);
        assert!(
            rec.split_ratios
                .iter()
                .all(|r| r.is_finite() && (0.05..=0.95).contains(r))
        );
        assert!(rec.repo_root_hash.len() <= MAX_REPO_ROOT_HASH_LEN);
        assert_eq!(rec.repo_root_hash.len(), 256);
    }
}

#[test]
fn rejects_nested_symlink_ancestors_and_trailing_garbage_json_numbers() {
    let mut p_u32 = JsonParser::new("123abc");
    assert_eq!(p_u32.parse_u32("x"), Err(StateDecodeError::InvalidJson));
    let mut p_u64 = JsonParser::new("999_000");
    assert_eq!(p_u64.parse_u64("x"), Err(StateDecodeError::InvalidJson));
    let mut p_skip = JsonParser::new("-4.5e2foo");
    assert_eq!(p_skip.skip_value(0), Err(StateDecodeError::InvalidJson));

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root =
            std::env::temp_dir().join(format!("pn-state-ancestors-{}-{nanos}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let real_dir = root.join("real/nested");
        assert!(fs::create_dir_all(&real_dir).is_ok());
        assert!(fs::write(real_dir.join("ui-state.v1.json"), "{}").is_ok());
        let link_dir = root.join("sym_dir");
        assert!(symlink(root.join("real"), &link_dir).is_ok());
        let nested_via_sym = link_dir.join("nested/ui-state.v1.json");
        assert!(UiStateStore::save_atomic(&nested_via_sym, &UiStateRecord::default()).is_err());
        assert!(UiStateStore::load_or_rotate(&nested_via_sym).is_err());
        let _ = fs::remove_dir_all(&root);
    }
}

#[test]
fn load_or_rotate_refuses_non_regular_or_symlink_bak_target() {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let root =
        std::env::temp_dir().join(format!("pn-state-bak-guard-{}-{nanos}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    assert!(fs::create_dir_all(&root).is_ok());

    let state = root.join("ui-state.v1.json");
    let bak_dir = root.join("ui-state.v1.json.bak");
    assert!(fs::write(&state, "{corrupt").is_ok());
    assert!(fs::create_dir_all(&bak_dir).is_ok());
    assert!(UiStateStore::load_or_rotate(&state).is_err());
    assert!(state.is_file());

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        assert!(fs::remove_dir(&bak_dir).is_ok());
        let outside = root.join("outside.txt");
        assert!(fs::write(&outside, "keep").is_ok());
        assert!(symlink(&outside, &bak_dir).is_ok());
        assert!(UiStateStore::load_or_rotate(&state).is_err());
        assert_eq!(fs::read_to_string(&outside).ok().as_deref(), Some("keep"));
    }

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn json_parser_bounds_string_length_skip_nodes_and_top_level_keys() {
    let huge_str = format!("\"{}\"", "a".repeat(MAX_JSON_STRING_BYTES + 1));
    let mut p_str = JsonParser::new(&huge_str);
    assert_eq!(p_str.parse_string(), Err(StateDecodeError::InvalidJson));

    let wide_arr = format!("[{}]", vec!["0"; MAX_SKIP_NODES + 1].join(","));
    let mut p_arr = JsonParser::new(&wide_arr);
    assert_eq!(p_arr.skip_value(0), Err(StateDecodeError::InvalidJson));

    let mut many_keys = String::from(
        r#"{"schema_ver":1,"repo_root_hash":"ok","mode":"ide_full","left_rail_open":true,"split_ratios":[0.5]"#,
    );
    for idx in 0..MAX_UI_STATE_KEYS {
        many_keys.push_str(&format!(",\"k{idx}\":1"));
    }
    many_keys.push('}');
    assert_eq!(
        decode_ui_state_json(&many_keys),
        Err(StateDecodeError::InvalidJson)
    );
}
