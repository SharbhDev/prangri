//! Contract tests for `pn-web-wasm` exported scalar C-ABI entry points.

use std::sync::Mutex;

use pn_web_wasm::{
    pn_web_atlas_checksum_fnv1a64, pn_web_atlas_height, pn_web_atlas_rebuilds,
    pn_web_atlas_rom_bytes, pn_web_atlas_width, pn_web_backend, pn_web_dom_announce_aria,
    pn_web_dom_sync_utf16, pn_web_init, pn_web_inject_gpu_loss, pn_web_losses, pn_web_scratch_cap,
    pn_web_scratch_write_byte, pn_web_session_hash, pn_web_submit_sample_frame,
    pn_web_verify_contracts, pn_web_verify_optical_qr_and_airgap, pn_web_virtualized_find,
};

static SERIAL: Mutex<()> = Mutex::new(());

fn write_scratch(offset: u32, data: &[u8]) {
    for (i, &b) in data.iter().enumerate() {
        assert_eq!(pn_web_scratch_write_byte(offset + i as u32, b), 1);
    }
}

#[test]
fn web_probe_origin_failover_dom_and_csp_contracts() {
    let _guard = match SERIAL.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };

    assert_eq!(pn_web_scratch_cap(), 4096);
    assert_eq!(pn_web_scratch_write_byte(4096, 0xAA), 0);
    assert_eq!(pn_web_verify_contracts(), 1);

    // SRX-WEB-E01 fail-closed when crossOriginIsolated or WebCrypto is missing.
    assert_eq!(pn_web_init(640, 360, 1, 0, 1, 0xDEAD_BEEF), 1);
    assert_eq!(pn_web_init(640, 360, 1, 1, 0, 0xDEAD_BEEF), 1);

    // Absent navigator.gpu latches Canvas2dFallback (1) immediately.
    assert_eq!(pn_web_init(640, 360, 0, 1, 1, 0x1111_2222), 0);
    assert_eq!(pn_web_backend(), 1);
    assert!(pn_web_submit_sample_frame() > 0);
    assert_eq!(pn_web_session_hash(), 0x1111_2222);

    // WebGPU (0) -> fast loss #1 re-inits -> loss #2 latches Canvas2D with session intact.
    assert_eq!(pn_web_init(640, 360, 1, 1, 1, 0xCAFE_BABE_1234_5678), 0);
    assert_eq!(pn_web_backend(), 0);
    assert!(pn_web_submit_sample_frame() > 0);
    assert_eq!(pn_web_inject_gpu_loss(100, 400), 0);
    assert_eq!(pn_web_losses(), 1);
    assert_eq!(pn_web_atlas_rebuilds(), 1);
    assert_eq!(pn_web_inject_gpu_loss(600, 900), 1);
    assert_eq!(pn_web_backend(), 1);
    assert_eq!(pn_web_losses(), 2);
    assert_eq!(pn_web_session_hash(), 0xCAFE_BABE_1234_5678);
    assert!(pn_web_submit_sample_frame() > 0);

    // Slow loss #1 (> 500 ms) latches Canvas2dFallback immediately.
    assert_eq!(pn_web_init(640, 360, 1, 1, 1, 0xABCD), 0);
    assert_eq!(pn_web_inject_gpu_loss(200, 750), 1);
    assert_eq!(pn_web_backend(), 1);
    assert_eq!(pn_web_session_hash(), 0xABCD);

    // UTF-16 surrogate/boundary guard on "A🚀日" (bytes: 1 + 4 + 3 = 8; UTF-16: 1 + 2 + 1 = 4).
    let sample = "A🚀日";
    write_scratch(0, sample.as_bytes());
    let packed = pn_web_dom_sync_utf16(sample.len() as u32, 0, 5, 16, 32, 16);
    assert_eq!(packed, 3);
    assert_eq!(
        pn_web_dom_sync_utf16(sample.len() as u32, 0, 2, 16, 32, 16),
        u64::MAX
    );

    // Monotonic ARIA live seq even for repeated identical text.
    let notice = b"Build ready";
    write_scratch(0, notice);
    assert_eq!(pn_web_dom_announce_aria(notice.len() as u32), 1);
    assert_eq!(pn_web_dom_announce_aria(notice.len() as u32), 2);

    // Virtualized Cmd+F search over multi-line text in scratch buffer.
    let hay = b"alpha beta\ngamma alpha\nalpha";
    let query = b"alpha";
    write_scratch(0, hay);
    write_scratch(256, query);
    assert_eq!(
        pn_web_virtualized_find(hay.len() as u32, 256, query.len() as u32, 10),
        3
    );
    assert_eq!(
        pn_web_virtualized_find(hay.len() as u32, 256, query.len() as u32, 2),
        2
    );
    assert_eq!(pn_web_virtualized_find(5000, 0, 1, 1), u32::MAX);
}

#[test]
fn web_probe_r8unorm_atlas_and_optical_qr_airgap_contracts() {
    assert_eq!(pn_web_atlas_width(), 128);
    assert_eq!(pn_web_atlas_height(), 96);
    assert_eq!(pn_web_atlas_rom_bytes(), 1_536);

    let digest1 = pn_web_atlas_checksum_fnv1a64();
    let digest2 = pn_web_atlas_checksum_fnv1a64();
    assert_ne!(digest1, 0);
    assert_eq!(digest1, digest2);

    assert_eq!(pn_web_verify_optical_qr_and_airgap(1), 1);
    assert_eq!(pn_web_verify_optical_qr_and_airgap(0), 1);
}
