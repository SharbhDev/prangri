//! Steady-state zero-allocation verification inside `ADR-0004`'s sole `#![deny(unsafe_code)]` crate.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use pn_core::{
    DisplayOp, OverlayDispatcher, OverlayEntry, OverlayLayer, Rect, RenderBackend as _, RenderBand,
    SrxDisplayList, WidgetId,
};
use pn_render::SoftwareCompositor;
use pn_widgets::{
    ActionItem, ActionList, ActionListOrientation, CommandPaletteWidget, PaletteItem,
};

struct CountingAlloc;

static COUNTING: AtomicBool = AtomicBool::new(false);
static ALLOC_COUNT: AtomicU64 = AtomicU64::new(0);

#[allow(unsafe_code)]
// SAFETY: Delegates every allocation call verbatim to `std::alloc::System` while updating atomics.
unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if COUNTING.load(Ordering::SeqCst) {
            ALLOC_COUNT.fetch_add(1, Ordering::SeqCst);
        }
        // SAFETY: Caller upholds `GlobalAlloc::alloc` layout contract.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: Caller upholds `GlobalAlloc::dealloc` pointer and layout contract.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if COUNTING.load(Ordering::SeqCst) {
            ALLOC_COUNT.fetch_add(1, Ordering::SeqCst);
        }
        // SAFETY: Caller upholds `GlobalAlloc::alloc_zeroed` layout contract.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if COUNTING.load(Ordering::SeqCst) {
            ALLOC_COUNT.fetch_add(1, Ordering::SeqCst);
        }
        // SAFETY: Caller upholds `GlobalAlloc::realloc` pointer, layout, and new_size contract.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: CountingAlloc = CountingAlloc;

fn with_zero_alloc<F: FnOnce()>(f: F) -> u64 {
    ALLOC_COUNT.store(0, Ordering::SeqCst);
    COUNTING.store(true, Ordering::SeqCst);
    f();
    COUNTING.store(false, Ordering::SeqCst);
    ALLOC_COUNT.load(Ordering::SeqCst)
}

fn steady_state_compositor_palette_action_list_and_overlay_allocate_zero() {
    let mut comp = match SoftwareCompositor::new_with_tile_budget(640, 480, 0xFF05_1925, 0, 0, true)
    {
        Ok(c) => c,
        Err(err) => panic!("compositor init failed: {err}"),
    };
    let sample = "Prangri Zero-Alloc · Café Straße ﬁle";
    comp.set_glyph_buffer_str(sample);

    let mut list = SrxDisplayList::new();
    assert!(
        list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(0, 0, 640, 480),
                color_argb: 0xFF05_1925,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        )
        .is_ok()
    );
    assert!(
        list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(16, 40, 300, 320),
                color_argb: 0xFF0B_2230,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        )
        .is_ok()
    );
    assert!(
        list.push(
            RenderBand::GlyphGrid,
            DisplayOp::GlyphSlab {
                rect: Rect::new(24, 56, 280, 16),
                cols: sample.chars().count() as u16,
                rows: 1,
                cell_w: 8,
                cell_h: 16,
                fg_argb: 0xFFEB_F3F9,
                bg_argb: 0x0000_0000,
                glyph_offset: 0,
                glyph_len: sample.len() as u32,
            },
        )
        .is_ok()
    );
    assert!(
        list.push(
            RenderBand::Overlay,
            DisplayOp::FillRect {
                rect: Rect::new(0, 0, 640, 480),
                color_argb: 0x6600_0000,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        )
        .is_ok()
    );
    assert!(
        list.push(
            RenderBand::Overlay,
            DisplayOp::FillRect {
                rect: Rect::new(120, 120, 400, 200),
                color_argb: 0xFF10_2A3A,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        )
        .is_ok()
    );
    // Warm compositor buffers.
    assert!(comp.submit_frame(&list, &[]).is_ok());
    assert!(comp.submit_frame(&list, &[]).is_ok());

    let comp_allocs = with_zero_alloc(|| {
        for _ in 0..10 {
            let _ = comp.submit_frame(&list, &[]);
        }
    });
    assert_eq!(comp_allocs, 0, "warm SoftwareCompositor allocated");

    let mut items = Vec::with_capacity(1_000);
    for i in 0..1_000u32 {
        let label = match i % 5 {
            0 => format!("git_open_{i}"),
            1 => format!("go_top_{i}"),
            2 => format!("Café_{i}"),
            3 => format!("Straße_{i}"),
            _ => format!("open_ﬁle_{i}"),
        };
        items.push(PaletteItem {
            id: i + 1,
            label,
            shortcut: String::new(),
            category: "cmd".to_owned(),
        });
    }
    let mut palette = CommandPaletteWidget::new(10, "Palette", items, 12);
    // Warm query and match capacities with max-size and Unicode queries.
    palette.set_query_str("");
    palette.set_query_str("istanbul");

    let actions: Vec<ActionItem> = (0..200u64)
        .map(|i| ActionItem::new(i + 1, format!("Café Straße ﬁle {i}")))
        .collect();
    let action_list = ActionList::new(
        WidgetId(20),
        "Actions",
        actions,
        ActionListOrientation::Vertical,
    );
    let mut action_hits = Vec::with_capacity(200);
    action_list.matching_indices("cafe", &mut action_hits);

    let mut overlays = OverlayDispatcher::new();
    for (id, layer) in [
        (1, OverlayLayer::ContextMenu),
        (2, OverlayLayer::CommandPalette),
        (3, OverlayLayer::SafetyModal),
    ] {
        assert!(
            overlays
                .push(OverlayEntry {
                    id,
                    layer,
                    title: "Overlay".to_owned(),
                    bounds: Rect::new(0, 0, 100, 100),
                    traps_focus: true,
                })
                .is_ok()
        );
    }
    let mut order_buf = Vec::with_capacity(8);
    overlays.write_render_order_indices(&mut order_buf);

    let widget_allocs = with_zero_alloc(|| {
        for q in ["go", "cafe", "strasse", "file"] {
            palette.set_query_str(q);
            action_list.matching_indices(q, &mut action_hits);
            overlays.write_render_order_indices(&mut order_buf);
        }
    });
    assert_eq!(widget_allocs, 0, "warm widget/overlay hot path allocated");
}

fn steady_state_workbench_step_frame_allocates_zero() {
    use pn_sbc::{PaneId, RiskTier, SbcThemeId, WorkspaceKind};
    use pn_shell::PrangriWorkbench;

    let mut wb = match PrangriWorkbench::new(
        640,
        360,
        SbcThemeId::SharbhDark,
        WorkspaceKind::IdeFull,
        RiskTier::Low,
        false,
    ) {
        Ok(w) => w,
        Err(err) => panic!("workbench init failed: {err}"),
    };
    assert!(wb.step_frame(0).is_ok());
    wb.set_pane_text_str(PaneId::Editor, "steady-state frame 1");
    assert!(wb.step_frame(16_667).is_ok());

    let mut now_us = 33_334u64;
    let mut dirty_ok = true;
    let mut idle_ok = true;
    let wb_allocs = with_zero_alloc(|| {
        for _ in 0..30 {
            wb.set_pane_text_str(PaneId::Editor, "steady-state frame X");
            match wb.step_frame(now_us) {
                Ok(report) => {
                    if !report.painted || report.dirty_panes != 1 || report.untouched_panes != 3 {
                        dirty_ok = false;
                    }
                }
                Err(_) => dirty_ok = false,
            }
            now_us = now_us.saturating_add(16_667);
        }
        for _ in 0..10 {
            match wb.step_frame(now_us) {
                Ok(report) => {
                    if report.painted {
                        idle_ok = false;
                    }
                }
                Err(_) => idle_ok = false,
            }
            now_us = now_us.saturating_add(16_667);
        }
    });
    assert!(dirty_ok, "dirty repaint frame report mismatch");
    assert!(idle_ok, "dormant idle tick unexpectedly repainted");
    assert_eq!(wb_allocs, 0, "warm PrangriWorkbench::step_frame allocated");
}

// Run both checks under one #[test] so libtest has no sibling worker thread
// whose result-reporting allocations can bleed into CountingAlloc.
#[test]
fn steady_state_compositor_widgets_overlay_and_workbench_allocate_zero() {
    steady_state_compositor_palette_action_list_and_overlay_allocate_zero();
    steady_state_workbench_step_frame_allocates_zero();
}
