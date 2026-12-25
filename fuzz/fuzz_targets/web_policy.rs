#![no_main]

use libfuzzer_sys::fuzz_target;
use pn_web::{
    CameraGuard, render_dtn_spool_hud_html, validate_optical_frontier_qr_frame,
    validate_pairing_ticket, validate_relay_dial, worker_csp,
};

fuzz_target!(|data: &[u8]| {
    let Ok(text) = core::str::from_utf8(data) else {
        return;
    };
    let _ = validate_pairing_ticket(u64::from(data.len() as u8), false, false, text);
    let _ = validate_relay_dial(text, &["https://relay.sharbh.dev"], false);
    let _ = worker_csp(&[text]);
    let _ = validate_optical_frontier_qr_frame(text);
    let mut camera = CameraGuard::new();
    let _ = camera.request_track(1, true, true);
    let _ = camera.complete_optical_qr_scan(text);
    let _ = render_dtn_spool_hud_html(false, true, Some(text), 1, 1, 1, 0);
});
