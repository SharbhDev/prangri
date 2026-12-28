//! Integration contract tests for `pn-layout`.

use pn_core::Rect;
use pn_layout::{
    ByteOffset, CharOffset, FlexDirection, HeightIndex, Insets, LayoutError, LayoutStyle,
    LayoutTree, LineRenderPath, OwnerId, SignalError, SignalGraph, SizeSpec, Utf16UnitOffset,
    byte_to_char_offset, byte_to_utf16_offset, char_to_byte_offset, classify_line,
    display_cell_width, split_pane_rects, utf16_to_byte_offset, wrap_line_cells,
};

#[test]
fn layout_tree_flex_row_col_padding_gap_minmax_and_split_ratios() -> Result<(), LayoutError> {
    let mut tree = LayoutTree::new();
    let root = tree.add_root(LayoutStyle {
        direction: FlexDirection::Row,
        width: SizeSpec::Fill(1),
        height: SizeSpec::Fill(1),
        padding: Insets::all(10),
        gap: 10,
        hidden: false,
    })?;
    let rail = tree.add_child(
        root,
        LayoutStyle {
            direction: FlexDirection::Column,
            width: SizeSpec::Fixed(200),
            height: SizeSpec::Fill(1),
            padding: Insets::zero(),
            gap: 0,
            hidden: false,
        },
    )?;
    let main = tree.add_child(
        root,
        LayoutStyle {
            direction: FlexDirection::Column,
            width: SizeSpec::Fill(1),
            height: SizeSpec::Fill(1),
            padding: Insets::zero(),
            gap: 0,
            hidden: false,
        },
    )?;
    let hidden_panel = tree.add_child(
        root,
        LayoutStyle {
            direction: FlexDirection::Column,
            width: SizeSpec::Fixed(100),
            height: SizeSpec::Fill(1),
            padding: Insets::zero(),
            gap: 0,
            hidden: true,
        },
    )?;
    let flex_a = tree.add_child(
        main,
        LayoutStyle {
            direction: FlexDirection::Row,
            width: SizeSpec::Fill(1),
            height: SizeSpec::Fill(2),
            padding: Insets::zero(),
            gap: 0,
            hidden: false,
        },
    )?;
    let flex_b = tree.add_child(
        main,
        LayoutStyle {
            direction: FlexDirection::Row,
            width: SizeSpec::Fill(1),
            height: SizeSpec::MinMax { min: 100, max: 300 },
            padding: Insets::zero(),
            gap: 0,
            hidden: false,
        },
    )?;

    let boxes = tree.compute(Rect::new(0, 0, 1000, 600))?;
    assert_eq!(boxes[rail.0].rect, Rect::new(10, 10, 200, 580));
    assert_eq!(boxes[main.0].rect, Rect::new(220, 10, 770, 580));
    assert!(!boxes[hidden_panel.0].visible);
    assert_eq!(boxes[hidden_panel.0].rect, Rect::new(0, 0, 0, 0));
    assert_eq!(boxes[flex_a.0].rect, Rect::new(220, 10, 770, 480));
    assert_eq!(boxes[flex_b.0].rect, Rect::new(220, 490, 770, 100));

    // Split ratios partition container with zero remainder lost.
    let splits = split_pane_rects(
        Rect::new(0, 0, 1001, 400),
        FlexDirection::Row,
        &[0.2, 0.5, 0.3],
        4,
    );
    assert_eq!(splits.len(), 3);
    let total_w: u32 = splits.iter().map(|r| r.width).sum();
    assert_eq!(total_w + 8, 1001);
    assert_eq!(splits[0].x, 0);
    assert!(splits[1].x == splits[0].x + splits[0].width as i32 + 4);
    assert!(splits[2].x == splits[1].x + splits[1].width as i32 + 4);

    // Extents clamp so `x + width` is at most `i32::MAX + 1` and siblings abut without overlap.
    let wide = split_pane_rects(
        Rect::new(0, 0, u32::MAX, 100),
        FlexDirection::Row,
        &[0.33, 0.33, 0.34],
        0,
    );
    assert_eq!(wide.len(), 3);
    for pair in wide.windows(2) {
        let far_edge = i64::from(pair[0].x) + i64::from(pair[0].width);
        assert_eq!(i64::from(pair[1].x), far_edge);
    }
    let last_edge = i64::from(wide[2].x) + i64::from(wide[2].width);
    assert!(last_edge <= i64::from(i32::MAX) + 1);
    Ok(())
}

#[test]
fn signal_graph_owner_disposal_zero_leaks_and_cycle_breaker() -> Result<(), SignalError> {
    let mut g = SignalGraph::new();
    let owner_a = OwnerId(1);
    let owner_b = OwnerId(2);

    let s1 = g.create_signal(owner_a, 10)?;
    let d1 = g.create_derived(owner_a, &[s1])?;
    let d2 = g.create_derived(owner_b, &[d1])?;

    // Self-loop and multi-hop cycle are both rejected fail-closed.
    assert_eq!(g.add_dependency(s1, s1), Err(SignalError::CycleDetected));
    assert_eq!(g.add_dependency(s1, d2), Err(SignalError::CycleDetected));

    // Setting same value yields zero invalidations.
    assert!(g.set(s1, 10)?.is_empty());
    // Changing source invalidates downstream derived nodes in BFS order.
    let inv = g.set(s1, 42)?;
    assert_eq!(inv, vec![d1, d2]);
    assert_eq!(g.get(s1), Some(42));

    // Disposing owner_a reclaims s1 and d1 cleanly with zero dangling edges on d2.
    assert_eq!(g.dispose_owner(owner_a), 2);
    assert_eq!(g.live_count_for_owner(owner_a), 0);
    assert_eq!(g.live_count_for_owner(owner_b), 1);
    assert_eq!(g.get(s1), None);
    assert_eq!(g.set(d2, 7)?, Vec::new());
    assert_eq!(g.dispose_owner(owner_b), 1);
    assert!(g.is_empty());
    Ok(())
}

#[test]
fn text_typed_offsets_utf16_surrogates_complex_promotion_and_cell_wrap() {
    let sample = "a😀中b";
    // 'a' (1B, 1 char, 1 u16), '😀' (4B, 1 char, 2 u16), '中' (3B, 1 char, 1 u16), 'b' (1B, 1 char, 1 u16)
    assert_eq!(
        byte_to_char_offset(sample, ByteOffset(5)),
        Some(CharOffset(2))
    );
    assert_eq!(
        char_to_byte_offset(sample, CharOffset(2)),
        Some(ByteOffset(5))
    );
    assert_eq!(
        byte_to_utf16_offset(sample, ByteOffset(5)),
        Some(Utf16UnitOffset(3))
    );
    assert_eq!(
        utf16_to_byte_offset(sample, Utf16UnitOffset(3)),
        Some(ByteOffset(5))
    );
    // Mid-surrogate UTF-16 offset fails closed.
    assert_eq!(utf16_to_byte_offset(sample, Utf16UnitOffset(2)), None);
    // Mid-UTF-8 byte offset fails closed.
    assert_eq!(byte_to_char_offset(sample, ByteOffset(2)), None);

    assert_eq!(
        classify_line("fn main() {}"),
        LineRenderPath::MonospaceGlyphGrid
    );
    assert_eq!(classify_line("日本語"), LineRenderPath::ShapedComplex);
    assert_eq!(classify_line("مرحبا"), LineRenderPath::ShapedComplex);
    assert_eq!(classify_line("👩‍💻"), LineRenderPath::ShapedComplex);
    assert_eq!(classify_line("e\u{0301}"), LineRenderPath::ShapedComplex);

    assert_eq!(display_cell_width('a'), 1);
    assert_eq!(display_cell_width('中'), 2);
    assert_eq!(display_cell_width('😀'), 2);
    assert_eq!(display_cell_width('\u{200D}'), 0);

    let spans = wrap_line_cells(sample, 4);
    let slices: Vec<&str> = spans.into_iter().map(|(s, e)| &sample[s..e]).collect();
    assert_eq!(slices, vec!["a😀", "中b"]);
    assert_eq!(wrap_line_cells("", 10), vec![(0, 0)]);
}

#[test]
fn height_index_binary_search_100k_lines_and_visible_range() {
    let mut heights = vec![16u32; 100_000];
    heights[42] = 32;
    let index = HeightIndex::from_line_heights(&heights);
    assert_eq!(index.line_count(), 100_000);
    assert_eq!(index.total_height_px(), 100_000 * 16 + 16);
    assert_eq!(index.y_of_line(42), Some(42 * 16));
    assert_eq!(index.line_at_y(42 * 16 + 20), Some((42, 20)));
    assert_eq!(index.line_at_y(43 * 16 + 16), Some((43, 0)));
    assert_eq!(index.line_at_y(index.total_height_px()), None);

    let vis = index.visible_range(1000, 64);
    assert!(!vis.is_empty());
    assert_eq!(
        vis.start,
        index.line_at_y(1000).map(|(i, _)| i).unwrap_or(0)
    );
    assert!(index.visible_range(0, 0).is_empty());
}
