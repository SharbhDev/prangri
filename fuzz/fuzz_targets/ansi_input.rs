#![no_main]

use libfuzzer_sys::fuzz_target;
use pn_sbc::{decode_ansi_keys, sanitize_paste_bytes};

fuzz_target!(|data: &[u8]| {
    let _ = decode_ansi_keys(data);
    let _ = sanitize_paste_bytes(data);
});
