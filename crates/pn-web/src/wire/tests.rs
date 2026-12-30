use super::*;
use pn_core::{DisplayOp, Rect, RenderBackend, RenderBand, SrxDisplayList};

fn make_backend() -> Canvas2dBackend {
    match Canvas2dBackend::new(1280, 720) {
        Ok(b) => b,
        Err(err) => panic!("backend init failed: {err}"),
    }
}

#[test]
fn wire_rejects_bad_magic_and_truncated_slab() {
    assert_eq!(validate_wire_v1(&[0u8; 8]), Err(WireError::TruncatedHeader));

    let mut bad_magic = vec![0u8; WIRE_HEADER_BYTES];
    bad_magic[0..4].copy_from_slice(b"NOPE");
    assert_eq!(validate_wire_v1(&bad_magic), Err(WireError::BadMagic));

    let mut bad_ver = vec![0u8; WIRE_HEADER_BYTES];
    bad_ver[0..4].copy_from_slice(&WIRE_MAGIC);
    bad_ver[4..6].copy_from_slice(&2u16.to_le_bytes());
    assert_eq!(
        validate_wire_v1(&bad_ver),
        Err(WireError::UnsupportedVersion(2))
    );

    let mut trunc_slab = vec![0u8; WIRE_HEADER_BYTES];
    trunc_slab[0..4].copy_from_slice(&WIRE_MAGIC);
    trunc_slab[4..6].copy_from_slice(&WIRE_VERSION.to_le_bytes());
    trunc_slab[12..16].copy_from_slice(&20u32.to_le_bytes());
    trunc_slab[16..20].copy_from_slice(&10u32.to_le_bytes());
    assert_eq!(
        validate_wire_v1(&trunc_slab),
        Err(WireError::InvalidTextSlab)
    );
}

#[test]
fn wire_handles_atlas_quad_and_vector_tile_safely() {
    let mut backend = make_backend();
    let mut list = SrxDisplayList::new();
    assert!(
        list.push(
            RenderBand::Chrome,
            DisplayOp::AtlasQuad {
                dst: Rect::new(10, 20, 64, 32),
                src: Rect::new(0, 0, 64, 32),
                atlas_id: 7,
                tint_argb: 0xAA11_2233,
            },
        )
        .is_ok()
    );
    assert!(
        list.push(
            RenderBand::Chrome,
            DisplayOp::CachedVectorTile {
                rect: Rect::new(100, 120, 48, 48),
                tile_hash: 0xDEAD_BEEF,
            },
        )
        .is_ok()
    );
    assert!(
        backend
            .submit_frame(&list, &[Rect::new(0, 0, 1280, 720)])
            .is_ok()
    );

    let mut wire = Vec::new();
    assert_eq!(encode_wire_v1(&backend, &mut wire), Ok(()));
    let hdr = match validate_wire_v1(&wire) {
        Ok(h) => h,
        Err(err) => panic!("wire validation failed: {err}"),
    };
    assert_eq!(hdr.op_count, 2);
    assert_eq!(hdr.text_slab_len, 0);
    assert_eq!(wire[WIRE_HEADER_BYTES], TAG_ATLAS_QUAD);
    assert_eq!(wire[WIRE_HEADER_BYTES + 1 + 20], TAG_CACHED_VECTOR_TILE);
}

#[test]
fn wire_pre_insets_translucent_border() {
    let mut backend = make_backend();
    let mut list = SrxDisplayList::new();
    // Normal case: 2 * 2 < min(100, 40) -> inset translucent fill + inner border stroke.
    assert!(
        list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(10, 20, 100, 40),
                color_argb: 0x801B_445E,
                radius_px: 8,
                border_width_px: 2,
                border_argb: 0xFF8F_A4B2,
            },
        )
        .is_ok()
    );
    // Collapsed case: 2 * 10 >= min(16, 40) -> single solid border_argb fill.
    assert!(
        list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(200, 20, 16, 40),
                color_argb: 0x801B_445E,
                radius_px: 4,
                border_width_px: 10,
                border_argb: 0xFFED_9C0A,
            },
        )
        .is_ok()
    );
    assert!(
        backend
            .submit_frame(&list, &[Rect::new(0, 0, 1280, 720)])
            .is_ok()
    );

    let mut wire = Vec::new();
    assert_eq!(encode_wire_v1(&backend, &mut wire), Ok(()));
    let hdr = match validate_wire_v1(&wire) {
        Ok(h) => h,
        Err(err) => panic!("wire validation failed: {err}"),
    };
    assert_eq!(hdr.op_count, 3);

    // Op 0: inset fill (12, 22, 96, 36, r=6, bw=0).
    let o0 = WIRE_HEADER_BYTES + 1;
    assert_eq!(wire[WIRE_HEADER_BYTES], TAG_FILL_RECT);
    assert_eq!(read_u32_le(&wire, o0).map(|v| v as i32), Some(12));
    assert_eq!(read_u32_le(&wire, o0 + 4).map(|v| v as i32), Some(22));
    assert_eq!(read_u32_le(&wire, o0 + 8), Some(96));
    assert_eq!(read_u32_le(&wire, o0 + 12), Some(36));
    assert_eq!(read_u32_le(&wire, o0 + 16), Some(0x801B_445E));
    assert_eq!(read_u16_le(&wire, o0 + 20), Some(6));
    assert_eq!(read_u16_le(&wire, o0 + 22), Some(0));

    // Op 1: stroke-only border (10, 20, 100, 40, color=0, r=8, bw=2).
    let o1 = o0 + 28 + 1;
    assert_eq!(wire[o0 + 28], TAG_FILL_RECT);
    assert_eq!(read_u32_le(&wire, o1 + 16), Some(0));
    assert_eq!(read_u16_le(&wire, o1 + 22), Some(2));
    assert_eq!(read_u32_le(&wire, o1 + 24), Some(0xFF8F_A4B2));

    // Op 2: collapsed solid border fill.
    let o2 = o1 + 28 + 1;
    assert_eq!(read_u32_le(&wire, o2 + 16), Some(0xFFED_9C0A));
    assert_eq!(read_u16_le(&wire, o2 + 22), Some(0));
}

#[test]
fn wire_resolves_shaped_run_text_offset() {
    let mut backend = make_backend();
    let label = "PRANGRI · WEB";
    let run = "Shaped · Text";
    backend.set_glyph_buffer(label);
    backend.register_shaped_run(42, run);

    let mut list = SrxDisplayList::new();
    assert!(
        list.push(
            RenderBand::GlyphGrid,
            DisplayOp::GlyphSlab {
                rect: Rect::new(8, 8, 120, 16),
                cols: 15,
                rows: 1,
                cell_w: 8,
                cell_h: 16,
                fg_argb: 0xFFEB_F3F9,
                bg_argb: 0,
                glyph_offset: 0,
                glyph_len: label.len() as u32,
            },
        )
        .is_ok()
    );
    assert!(
        list.push(
            RenderBand::GlyphGrid,
            DisplayOp::ShapedRun {
                rect: Rect::new(8, 32, 160, 18),
                fg_argb: 0xFFED_9C0A,
                run_id: 42,
            },
        )
        .is_ok()
    );
    assert!(
        backend
            .submit_frame(&list, &[Rect::new(0, 0, 1280, 720)])
            .is_ok()
    );

    let mut wire = Vec::new();
    assert_eq!(encode_wire_v1(&backend, &mut wire), Ok(()));
    let hdr = match validate_wire_v1(&wire) {
        Ok(h) => h,
        Err(err) => panic!("wire validation failed: {err}"),
    };
    assert_eq!(hdr.op_count, 2);
    let slab_start = hdr.text_slab_offset as usize;
    let slab = &wire[slab_start..slab_start + hdr.text_slab_len as usize];
    let run_op = WIRE_HEADER_BYTES + 1 + 40;
    assert_eq!(wire[run_op], TAG_SHAPED_RUN);
    let off = read_u32_le(&wire, run_op + 1 + 20).unwrap_or(0) as usize;
    let len = read_u32_le(&wire, run_op + 1 + 24).unwrap_or(0) as usize;
    assert_eq!(off, label.len());
    assert_eq!(&slab[off..off + len], run.as_bytes());
}

fn build_wire(op_count: u32, ops_buf: &[u8], slab: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(WIRE_HEADER_BYTES + ops_buf.len() + slab.len());
    out.extend_from_slice(&WIRE_MAGIC);
    push_u16(&mut out, WIRE_VERSION);
    push_u16(&mut out, 0);
    push_u32(&mut out, op_count);
    push_u32(&mut out, (WIRE_HEADER_BYTES + ops_buf.len()) as u32);
    push_u32(&mut out, slab.len() as u32);
    out.extend_from_slice(ops_buf);
    out.extend_from_slice(slab);
    out
}

#[test]
fn wire_rejects_nonzero_flags_trailing_bytes_and_invalid_ime_payload() {
    let mut nonzero_flags = build_wire(0, &[], &[]);
    nonzero_flags[6..8].copy_from_slice(&1u16.to_le_bytes());
    assert_eq!(
        validate_wire_v1(&nonzero_flags),
        Err(WireError::UnsupportedFlags(1))
    );

    let mut trailing = build_wire(0, &[], b"ok");
    trailing.push(0xAA);
    assert_eq!(validate_wire_v1(&trailing), Err(WireError::InvalidTextSlab));

    let mut bad_dash = Vec::new();
    bad_dash.push(TAG_IME_UNDERLINE);
    bad_dash.extend_from_slice(&[0u8; 16]);
    bad_dash.push(2);
    bad_dash.extend_from_slice(&[0u8; 3]);
    assert_eq!(
        validate_wire_v1(&build_wire(1, &bad_dash, &[])),
        Err(WireError::InvalidPayload { index: 0 })
    );

    let mut bad_pad = bad_dash;
    bad_pad[17] = 1;
    bad_pad[18] = 7;
    assert_eq!(
        validate_wire_v1(&build_wire(1, &bad_pad, &[])),
        Err(WireError::InvalidPayload { index: 0 })
    );
}

#[test]
fn wire_enforces_clip_balance_and_max_clip_depth() {
    let push_op = {
        let mut v = vec![TAG_CLIP_PUSH];
        v.extend_from_slice(&[0u8; 20]);
        v
    };

    // Unmatched pop fails closed.
    assert_eq!(
        validate_wire_v1(&build_wire(1, &[TAG_CLIP_POP], &[])),
        Err(WireError::UnbalancedClipStack)
    );

    // Unclosed push fails closed.
    assert_eq!(
        validate_wire_v1(&build_wire(1, &push_op, &[])),
        Err(WireError::UnbalancedClipStack)
    );

    // Balanced push/pop up to MAX_WIRE_CLIP_DEPTH succeeds.
    let mut exact_ops = Vec::new();
    for _ in 0..MAX_WIRE_CLIP_DEPTH {
        exact_ops.extend_from_slice(&push_op);
    }
    exact_ops.extend(std::iter::repeat_n(TAG_CLIP_POP, MAX_WIRE_CLIP_DEPTH));
    assert!(
        validate_wire_v1(&build_wire(
            (MAX_WIRE_CLIP_DEPTH * 2) as u32,
            &exact_ops,
            &[]
        ))
        .is_ok()
    );

    // Depth MAX_WIRE_CLIP_DEPTH + 1 fails closed.
    let mut deep_ops = Vec::new();
    for _ in 0..=MAX_WIRE_CLIP_DEPTH {
        deep_ops.extend_from_slice(&push_op);
    }
    deep_ops.extend(std::iter::repeat_n(TAG_CLIP_POP, MAX_WIRE_CLIP_DEPTH + 1));
    assert_eq!(
        validate_wire_v1(&build_wire(
            ((MAX_WIRE_CLIP_DEPTH + 1) * 2) as u32,
            &deep_ops,
            &[]
        )),
        Err(WireError::UnbalancedClipStack)
    );
}

#[test]
fn wire_rejects_nonzero_reserved_padding_on_clip_and_shadow() {
    let mut bad_clip = vec![TAG_CLIP_PUSH];
    let mut clip_payload = [0u8; 20];
    clip_payload[18] = 1;
    bad_clip.extend_from_slice(&clip_payload);
    bad_clip.push(TAG_CLIP_POP);
    assert_eq!(
        validate_wire_v1(&build_wire(2, &bad_clip, &[])),
        Err(WireError::InvalidPayload { index: 0 })
    );

    let mut bad_shadow = vec![TAG_SHADOW_RECT];
    let mut shadow_payload = [0u8; 28];
    shadow_payload[23] = 2;
    bad_shadow.extend_from_slice(&shadow_payload);
    assert_eq!(
        validate_wire_v1(&build_wire(1, &bad_shadow, &[])),
        Err(WireError::InvalidPayload { index: 0 })
    );
}
