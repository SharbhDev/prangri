use super::*;

#[test]
fn large_padding_and_spans_saturate_without_negative_wraparound() -> Result<(), LayoutError> {
    let mut tree = LayoutTree::new();
    let root = tree.add_root(LayoutStyle {
        direction: FlexDirection::Row,
        padding: Insets {
            top: u32::MAX,
            right: 0,
            bottom: 0,
            left: (i32::MAX as u32) + 50,
        },
        gap: (i32::MAX as u32) + 10,
        ..LayoutStyle::default()
    })?;
    let a = tree.add_child(
        root,
        LayoutStyle {
            width: SizeSpec::Fixed(100),
            ..LayoutStyle::default()
        },
    )?;
    let b = tree.add_child(
        root,
        LayoutStyle {
            width: SizeSpec::Fixed(100),
            ..LayoutStyle::default()
        },
    )?;
    let boxes = tree.compute(Rect::new(0, 0, u32::MAX, u32::MAX))?;
    assert_eq!(boxes[a.0].rect.x, i32::MAX);
    assert_eq!(boxes[a.0].rect.y, i32::MAX);
    assert_eq!(boxes[b.0].rect.x, i32::MAX);

    let splits = split_pane_rects(
        Rect::new(0, 0, u32::MAX, 100),
        FlexDirection::Row,
        &[0.5, 0.5],
        (i32::MAX as u32) + 100,
    );
    assert_eq!(splits.len(), 2);
    assert!(splits[1].x >= splits[0].x);
    Ok(())
}

#[test]
fn extents_past_i32_max_clamp_so_siblings_stay_disjoint() -> Result<(), LayoutError> {
    let mut violations = Vec::new();

    let mut row = LayoutTree::new();
    let row_root = row.add_root(LayoutStyle::default())?;
    let mut row_children = Vec::new();
    for _ in 0..3 {
        row_children.push(row.add_child(row_root, LayoutStyle::default())?);
    }
    let row_boxes = row.compute(Rect::new(0, 0, u32::MAX, 100))?;
    let row_rects: Vec<Rect> = row_children.iter().map(|c| row_boxes[c.0].rect).collect();
    if let Some(v) = disjoint_violation(&row_rects) {
        violations.push(format!("row fill x3 at width u32::MAX: {v}"));
    }

    let mut col = LayoutTree::new();
    let col_root = col.add_root(LayoutStyle {
        direction: FlexDirection::Column,
        ..LayoutStyle::default()
    })?;
    let fixed = LayoutStyle {
        height: SizeSpec::Fixed(40),
        ..LayoutStyle::default()
    };
    let col_a = col.add_child(col_root, fixed)?;
    let col_b = col.add_child(col_root, fixed)?;
    let col_boxes = col.compute(Rect::new(0, i32::MAX - 20, 100, 100))?;
    let col_rects = [col_boxes[col_a.0].rect, col_boxes[col_b.0].rect];
    if let Some(v) = disjoint_violation(&col_rects) {
        violations.push(format!("column fixed x2 at y = i32::MAX - 20: {v}"));
    }

    let splits = split_pane_rects(
        Rect::new(0, 0, u32::MAX, 100),
        FlexDirection::Row,
        &[0.33, 0.33, 0.34],
        0,
    );
    if let Some(v) = disjoint_violation(&splits) {
        violations.push(format!("split_pane_rects at width u32::MAX: {v}"));
    }

    let pair = split_pane_rects_pair(
        Rect::new(i32::MAX - 10, 0, 100, 100),
        FlexDirection::Row,
        0.5,
        0.5,
        0,
    );
    if let Some(v) = disjoint_violation(&pair) {
        violations.push(format!("split_pane_rects_pair at x = i32::MAX - 10: {v}"));
    }

    assert!(violations.is_empty(), "{}", violations.join("\n"));
    let row_total: u64 = row_rects.iter().map(|r| u64::from(r.width)).sum();
    assert_eq!(row_total, 1u64 << 31);
    assert_eq!(pair[0], Rect::new(i32::MAX - 10, 0, 5, 100));
    assert_eq!(pair[1], Rect::new(i32::MAX - 5, 0, 6, 100));
    Ok(())
}

/// Returns the first overlap of two non-empty rects, or the first far edge past `i32::MAX + 1`.
fn disjoint_violation(rects: &[Rect]) -> Option<String> {
    let x0 = |r: &Rect| i64::from(r.x);
    let y0 = |r: &Rect| i64::from(r.y);
    let x1 = |r: &Rect| i64::from(r.x) + i64::from(r.width);
    let y1 = |r: &Rect| i64::from(r.y) + i64::from(r.height);
    for (i, a) in rects.iter().enumerate() {
        if a.width == 0 || a.height == 0 {
            continue;
        }
        for b in rects.iter().skip(i + 1) {
            if b.width == 0 || b.height == 0 {
                continue;
            }
            let overlap_x = x1(a).min(x1(b)) - x0(a).max(x0(b));
            let overlap_y = y1(a).min(y1(b)) - y0(a).max(y0(b));
            if overlap_x > 0 && overlap_y > 0 {
                return Some(format!(
                    "{a:?} overlaps {b:?} by {overlap_x} x {overlap_y} px"
                ));
            }
        }
    }
    let limit = i64::from(i32::MAX) + 1;
    rects
        .iter()
        .find(|r| x1(r) > limit || y1(r) > limit)
        .map(|r| format!("far edge of {r:?} exceeds i32::MAX + 1"))
}

#[test]
fn inverted_minmax_clamps_to_lower_bound_and_deep_chain_completes() -> Result<(), LayoutError> {
    let mut tree = LayoutTree::new();
    let root = tree.add_root(LayoutStyle::default())?;
    let child = tree.add_child(
        root,
        LayoutStyle {
            width: SizeSpec::MinMax { min: 250, max: 60 },
            ..LayoutStyle::default()
        },
    )?;
    let boxes = tree.compute(Rect::new(0, 0, 500, 100))?;
    assert_eq!(boxes[child.0].rect.width, 60);

    let mut deep = LayoutTree::new();
    let mut parent = deep.add_root(LayoutStyle::default())?;
    for _ in 0..5_000 {
        parent = deep.add_child(parent, LayoutStyle::default())?;
    }
    let deep_boxes = deep.compute(Rect::new(0, 0, 400, 300))?;
    assert_eq!(deep_boxes.len(), 5_001);
    assert!(deep_boxes[5_000].visible);
    Ok(())
}

#[test]
fn cross_axis_inverted_minmax_respects_max_and_excess_padding_stays_in_parent()
-> Result<(), LayoutError> {
    let mut row_tree = LayoutTree::new();
    let row_root = row_tree.add_root(LayoutStyle {
        direction: FlexDirection::Row,
        ..LayoutStyle::default()
    })?;
    let row_child = row_tree.add_child(
        row_root,
        LayoutStyle {
            height: SizeSpec::MinMax { min: 250, max: 60 },
            ..LayoutStyle::default()
        },
    )?;
    let row_boxes = row_tree.compute(Rect::new(0, 0, 500, 100))?;
    assert_eq!(row_boxes[row_child.0].rect.height, 60);

    let mut col_tree = LayoutTree::new();
    let col_root = col_tree.add_root(LayoutStyle {
        direction: FlexDirection::Column,
        padding: Insets {
            top: 90,
            right: 0,
            bottom: 0,
            left: 200,
        },
        ..LayoutStyle::default()
    })?;
    let col_child = col_tree.add_child(
        col_root,
        LayoutStyle {
            width: SizeSpec::MinMax { min: 250, max: 60 },
            ..LayoutStyle::default()
        },
    )?;
    let col_boxes = col_tree.compute(Rect::new(10, 20, 100, 50))?;
    assert_eq!(col_boxes[col_child.0].rect.x, 110);
    assert_eq!(col_boxes[col_child.0].rect.y, 70);
    assert_eq!(col_boxes[col_child.0].rect.width, 0);

    let mut col_fit = LayoutTree::new();
    let fit_root = col_fit.add_root(LayoutStyle {
        direction: FlexDirection::Column,
        ..LayoutStyle::default()
    })?;
    let fit_child = col_fit.add_child(
        fit_root,
        LayoutStyle {
            width: SizeSpec::MinMax { min: 250, max: 60 },
            ..LayoutStyle::default()
        },
    )?;
    let fit_boxes = col_fit.compute(Rect::new(0, 0, 100, 200))?;
    assert_eq!(fit_boxes[fit_child.0].rect.width, 60);

    let nan_splits = split_pane_rects(
        Rect::new(0, 0, 1_000, 100),
        FlexDirection::Row,
        &[f32::NAN, 0.95],
        0,
    );
    assert!(nan_splits[0].width < nan_splits[1].width);
    let inf_splits = split_pane_rects(
        Rect::new(0, 0, 1_000, 100),
        FlexDirection::Row,
        &[f32::INFINITY, f32::NEG_INFINITY],
        0,
    );
    assert_eq!(inf_splits[0].width, 500);
    assert_eq!(inf_splits[1].width, 500);
    Ok(())
}

#[test]
fn split_pane_rects_pair_matches_slice_variant() {
    let cases = [
        (FlexDirection::Row, 0.2f32, 0.8f32, 0u32),
        (FlexDirection::Column, 0.67, 0.33, 0),
        (FlexDirection::Row, 0.5, 0.5, 4),
        (FlexDirection::Row, 0.0, 2.0, 8),
        (FlexDirection::Column, f32::NAN, 0.95, 2),
        (FlexDirection::Row, f32::INFINITY, f32::NEG_INFINITY, 0),
    ];
    let container = Rect::new(10, 20, 640, 344);
    for (dir, r0, r1, gap) in cases {
        let expected = split_pane_rects(container, dir, &[r0, r1], gap);
        let actual = split_pane_rects_pair(container, dir, r0, r1, gap);
        assert_eq!(actual.as_slice(), expected.as_slice());
    }
}
