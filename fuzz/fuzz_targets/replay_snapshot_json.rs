#![no_main]

use libfuzzer_sys::fuzz_target;
use pn_shell::{SnapshotCaps, parse_replay_fixture, run_replay_json};

fuzz_target!(|data: &[u8]| {
    let Ok(src) = core::str::from_utf8(data) else {
        return;
    };
    let _ = parse_replay_fixture(src);
    let caps = SnapshotCaps {
        max_bytes: 2_048,
        max_ops: 16,
    };
    if let Ok(out) = run_replay_json(src, None, caps) {
        assert!(!out.snapshot_json.chars().any(|c| (c as u32) < 0x20));
        if let Ok(out2) = run_replay_json(src, Some(out.fnv1a64), caps) {
            assert_eq!(out2.snapshot_json, out.snapshot_json);
        } else {
            panic!("deterministic replay parity mismatch");
        }
    }
});
