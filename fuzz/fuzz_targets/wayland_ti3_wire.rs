#![no_main]

use libfuzzer_sys::fuzz_target;
use pn_ffi::os_leaf::{
    MacOsTextInputClient, NsRange, WaylandTextInputV3, WaylandTi3ClientSession,
    WindowsTsfComposition, decode_wayland_ti3_frame, nstext_first_rect, utf16_to_utf8_offset,
};

fuzz_target!(|data: &[u8]| {
    if let Ok(ev) = decode_wayland_ti3_frame(data) {
        let mut enabled = WaylandTextInputV3::new(true, 0);
        let _ = enabled.apply_wire_event(&ev);
        let mut disabled = WaylandTextInputV3::new(false, 0);
        let _ = disabled.apply_wire_event(&ev);
    }

    if let Ok(mut session) = WaylandTi3ClientSession::new(1, true, 0) {
        let step = data.first().map_or(1, |b| usize::from(*b % 17) + 1);
        for chunk in data.chunks(step) {
            if session.ingest_wire_bytes(chunk).is_err() {
                break;
            }
        }
    }

    let units: Vec<u16> = data
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .collect();
    let caret = data.first().map_or(0, |b| usize::from(*b));
    let mut tsf = WindowsTsfComposition::new(true);
    let _ = tsf.update_composition_utf16(&units, caret);
    let _ = tsf.commit_composition();
    let _ = tsf.caret_rect(8, 16);

    if let Ok(text) = core::str::from_utf8(data) {
        let _ = utf16_to_utf8_offset(text, caret);
        let _ = nstext_first_rect(text, caret, 1, 8, 16);

        let range = NsRange {
            location: caret,
            length: 1,
        };
        let mut mac = MacOsTextInputClient::new(true);
        let _ = mac.set_marked_text(text, range);
        let _ = mac.insert_text(text);
        let _ = mac.attributed_substring_for_proposed_range(range);
        let _ = mac.first_rect_for_character_range(range, 8, 16);
    }
});
