#![no_main]

use libfuzzer_sys::fuzz_target;
use pn_seam::{AirgapReceiptPrompt, DtnSpoolHudView, ProximityPairingSheet, sanitize_lane_b_text};

fuzz_target!(|data: &[u8]| {
    let Ok(text) = core::str::from_utf8(data) else {
        return;
    };
    let _ = sanitize_lane_b_text(text);
    let _ = DtnSpoolHudView::from_wire(Some(text), 1, 2, 3, 4);
    let receipt = AirgapReceiptPrompt {
        receipt_id: text.to_owned(),
        issuer_key_id: text.to_owned(),
        org_mdm_authorized: data.first().is_some_and(|b| b & 1 == 1),
        expires_in_secs: u64::from(data.len() as u16),
    };
    let _ = receipt.validate();
    let sheet = ProximityPairingSheet {
        peer_short_fingerprint: text.to_owned(),
        session_ttl_secs: u64::from(data.len() as u16),
        foreground_manual_only: data.first().is_some_and(|b| b & 2 == 2),
    };
    let _ = sheet.validate();
});
