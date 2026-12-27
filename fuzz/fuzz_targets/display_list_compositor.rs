#![no_main]

use libfuzzer_sys::fuzz_target;
use pn_core::{
    DisplayOp, OverlayDispatcher, OverlayEntry, OverlayLayer, Rect, RenderBackend, RenderBand,
    SafetyDecision, SafetyModalMeta, SrxDisplayList,
};
use pn_layout::{FlexDirection, Insets, LayoutStyle, LayoutTree, SizeSpec, split_pane_rects};
use pn_render::{CachedTile, RgbaAtlas, SoftwareCompositor};
use pn_web::Canvas2dBackend;

struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn next_u8(&mut self) -> u8 {
        if self.bytes.is_empty() {
            return 0;
        }
        let b = self.bytes[self.pos % self.bytes.len()];
        self.pos = self.pos.wrapping_add(1);
        b
    }

    fn next_u16(&mut self) -> u16 {
        let lo = u16::from(self.next_u8());
        let hi = u16::from(self.next_u8());
        lo | (hi << 8)
    }

    fn next_u32(&mut self) -> u32 {
        let b0 = u32::from(self.next_u8());
        let b1 = u32::from(self.next_u8());
        let b2 = u32::from(self.next_u8());
        let b3 = u32::from(self.next_u8());
        b0 | (b1 << 8) | (b2 << 16) | (b3 << 24)
    }

    fn next_i32(&mut self) -> i32 {
        self.next_u32() as i32
    }

    fn next_u64(&mut self) -> u64 {
        let lo = u64::from(self.next_u32());
        let hi = u64::from(self.next_u32());
        lo | (hi << 32)
    }

    fn next_rect(&mut self) -> Rect {
        Rect::new(
            self.next_i32(),
            self.next_i32(),
            self.next_u32(),
            self.next_u32(),
        )
    }
}

fn band_from_byte(b: u8) -> RenderBand {
    match b % 3 {
        0 => RenderBand::Chrome,
        1 => RenderBand::GlyphGrid,
        _ => RenderBand::Overlay,
    }
}

fn layer_from_byte(b: u8) -> OverlayLayer {
    match b % 5 {
        0 => OverlayLayer::EmbeddedWebView,
        1 => OverlayLayer::Tooltip,
        2 => OverlayLayer::ContextMenu,
        3 => OverlayLayer::CommandPalette,
        _ => OverlayLayer::SafetyModal,
    }
}

fuzz_target!(|data: &[u8]| {
    if data.is_empty() {
        return;
    }
    let mut cur = Cursor::new(data);

    // 1. SrxDisplayList -> SoftwareCompositor & Canvas2dBackend
    let mut list = SrxDisplayList::new();
    let op_count = usize::from(cur.next_u8() % 64);
    let mut clip_depth = 0u16;
    for _ in 0..op_count {
        let band = band_from_byte(cur.next_u8());
        let op = match cur.next_u8() % 10 {
            0 => DisplayOp::FillRect {
                rect: cur.next_rect(),
                color_argb: cur.next_u32(),
                radius_px: cur.next_u16(),
                border_width_px: 0,
                border_argb: 0,
            },
            1 => DisplayOp::ShadowRect {
                rect: cur.next_rect(),
                spread_px: cur.next_u16(),
                blur_px: cur.next_u16(),
                radius_px: 0,
                color_argb: cur.next_u32(),
            },
            2 => DisplayOp::HairlineRule {
                x0: cur.next_i32(),
                y0: cur.next_i32(),
                x1: cur.next_i32(),
                y1: cur.next_i32(),
                color_argb: cur.next_u32(),
            },
            3 => {
                clip_depth = clip_depth.saturating_add(1);
                DisplayOp::ClipPush {
                    rect: cur.next_rect(),
                    radius_px: cur.next_u16(),
                }
            }
            4 => {
                if clip_depth > 0 {
                    clip_depth -= 1;
                }
                DisplayOp::ClipPop
            }
            5 => DisplayOp::GlyphSlab {
                rect: cur.next_rect(),
                cols: cur.next_u16(),
                rows: cur.next_u16(),
                cell_w: cur.next_u16(),
                cell_h: cur.next_u16(),
                fg_argb: cur.next_u32(),
                bg_argb: cur.next_u32(),
                glyph_offset: cur.next_u32(),
                glyph_len: cur.next_u32(),
            },
            6 => DisplayOp::ShapedRun {
                rect: cur.next_rect(),
                fg_argb: cur.next_u32(),
                run_id: cur.next_u64() % 2,
            },
            7 => DisplayOp::ImeUnderline {
                x: cur.next_i32(),
                y: cur.next_i32(),
                width: cur.next_u32(),
                color_argb: cur.next_u32(),
                dashed: cur.next_u8() & 1 != 0,
            },
            8 => DisplayOp::AtlasQuad {
                dst: cur.next_rect(),
                src: cur.next_rect(),
                atlas_id: cur.next_u32() % 2,
                tint_argb: cur.next_u32(),
            },
            _ => DisplayOp::CachedVectorTile {
                rect: cur.next_rect(),
                tile_hash: cur.next_u64() % 2,
            },
        };
        let _ = list.push(band, op);
    }

    let damage_count = usize::from(cur.next_u8() % 16);
    let mut damage = Vec::with_capacity(damage_count);
    for _ in 0..damage_count {
        damage.push(cur.next_rect());
    }

    let text = String::from_utf8_lossy(&data[..data.len().min(256)]).into_owned();
    if let Ok(mut comp) = SoftwareCompositor::new(64, 64, 0xFF00_0000) {
        comp.set_glyph_buffer(text.clone());
        comp.register_shaped_run(1, text);
        if let Some(atlas) = RgbaAtlas::new(1, 4, 4, vec![0xAAu8; 4 * 4 * 4]) {
            comp.register_atlas(atlas);
        }
        let _ = comp.tile_cache_mut().insert(CachedTile {
            tile_hash: 1,
            width: 4,
            height: 4,
            pixels: vec![0xBBu8; 4 * 4 * 4],
        });
        let _ = comp.submit_frame(&list, &damage);
    }
    if let Ok(mut c2d) = Canvas2dBackend::new(64, 64) {
        let _ = c2d.submit_frame(&list, &damage);
    }

    // 2. OverlayDispatcher hit-testing and SafetyModal invariants
    let mut overlays = OverlayDispatcher::new();
    let overlay_ops = usize::from(cur.next_u8() % 24);
    for i in 0..overlay_ops {
        let id = u64::from(cur.next_u8() % 16);
        let layer = layer_from_byte(cur.next_u8());
        match i % 5 {
            0 => {
                let entry = OverlayEntry {
                    id,
                    layer,
                    title: format!("ov-{id}"),
                    bounds: cur.next_rect(),
                    traps_focus: cur.next_u8() & 1 != 0,
                };
                if layer == OverlayLayer::SafetyModal {
                    let _ = overlays.push_safety_modal(
                        entry,
                        SafetyModalMeta {
                            summary: "sum".to_owned(),
                            risk_tier_code: cur.next_u8() % 4,
                            cvd_safe: cur.next_u8() & 1 != 0,
                        },
                    );
                } else {
                    let _ = overlays.push(entry);
                }
            }
            1 => {
                let _ = overlays.hit_test(cur.next_i32(), cur.next_i32());
            }
            2 => {
                let _ = overlays.dispatch_pointer_click(cur.next_i32(), cur.next_i32());
            }
            3 => {
                let _ = overlays.toggle_minimize_top_safety_modal();
            }
            _ => {
                let dec = if cur.next_u8() & 1 == 0 {
                    SafetyDecision::Allow
                } else {
                    SafetyDecision::Deny
                };
                let _ = overlays.resolve_safety_modal(id, dec);
            }
        }
        let _ = overlays.render_order();
    }

    // 3. LayoutTree and split_pane_rects
    let mut tree = LayoutTree::new();
    let node_count = usize::from(cur.next_u8() % 32);
    let mut ids = Vec::new();
    let size_spec = |c: &mut Cursor<'_>| match c.next_u8() % 3 {
        0 => SizeSpec::Fixed(c.next_u32()),
        1 => SizeSpec::Fill(c.next_u16()),
        _ => SizeSpec::MinMax {
            min: c.next_u32(),
            max: c.next_u32(),
        },
    };
    let make_style = |c: &mut Cursor<'_>| LayoutStyle {
        direction: if c.next_u8() & 1 == 0 {
            FlexDirection::Row
        } else {
            FlexDirection::Column
        },
        width: size_spec(c),
        height: size_spec(c),
        padding: Insets {
            top: c.next_u32(),
            right: c.next_u32(),
            bottom: c.next_u32(),
            left: c.next_u32(),
        },
        gap: c.next_u32(),
        hidden: c.next_u8() & 1 != 0,
    };
    if let Ok(root) = tree.add_root(make_style(&mut cur)) {
        ids.push(root);
        for _ in 0..node_count {
            let parent = ids[usize::from(cur.next_u8()) % ids.len()];
            if let Ok(cid) = tree.add_child(parent, make_style(&mut cur)) {
                ids.push(cid);
            }
        }
        let _ = tree.compute(cur.next_rect());
    }

    let ratio_count = usize::from(cur.next_u8() % 8);
    let mut ratios = Vec::with_capacity(ratio_count);
    for _ in 0..ratio_count {
        ratios.push(f32::from_le_bytes(cur.next_u32().to_le_bytes()));
    }
    let dir = if cur.next_u8() & 1 == 0 {
        FlexDirection::Row
    } else {
        FlexDirection::Column
    };
    let _ = split_pane_rects(cur.next_rect(), dir, &ratios, cur.next_u32());
});
