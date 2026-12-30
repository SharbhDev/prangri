use super::{compile_mermaid_layout, rects_overlap, sanitize_mermaid_block};

#[test]
fn cyclic_lr_compacts_empty_layers_and_wraps_long_label_without_ellipsis() {
    let src = r#"flowchart LR
            A["srx-gui-render (3-band wgpu, GlyphGrid, vello_hybrid or vello_cpu)"] --> B["Frame Present"]
            B --> C["Dirty Damage"]
            C --> A
        "#;
    let Some((rects, svg)) = compile_mermaid_layout(src) else {
        panic!("should compile cyclic LR flowchart");
    };
    let min_x = rects.iter().map(|r| r.x).min().unwrap_or(usize::MAX);
    assert_eq!(
        min_x, 24,
        "leftmost node must sit at pad=24 with no empty columns"
    );
    assert!(
        !svg.contains('…'),
        "expected zero ellipsis truncation: {svg}"
    );
    assert!(
        svg.contains("vello_cpu"),
        "expected full vello_cpu token: {svg}"
    );
    for i in 0..rects.len() {
        for j in (i + 1)..rects.len() {
            assert!(
                !rects_overlap(rects[i], rects[j]),
                "rects {i} and {j} overlap"
            );
        }
    }
}

#[test]
fn sanitize_mermaid_block_strips_bidi_bom_and_c1_control_lines() {
    let input = "flowchart TD\nA[Safe] --> B[Ok]\nC[\u{202e}spoof] --> D\nE[\u{0085}c1] --> F\n\u{feff}G --> H";
    let out = sanitize_mermaid_block(input).unwrap_or_default();
    assert!(out.contains("A[Safe] --> B[Ok]"));
    assert!(!out.contains("spoof"));
    assert!(!out.contains("c1"));
    assert!(!out.contains("G --> H"));
}

#[test]
fn sanitize_mermaid_block_strips_zwsp_fillers_line_separators_and_unicode_tags() {
    let input = concat!(
        "flowchart TD\n",
        "A[Safe] --> B[Ok]\n",
        "Z1[\u{200b}zwsp] --> Z2\n",
        "F1[\u{00ad}shy] --> F2\n",
        "F3[\u{034f}cgj] --> F4\n",
        "F5[\u{115f}hangul] --> F6\n",
        "F7[\u{17b4}khmer] --> F8\n",
        "F9[\u{180e}mvs] --> F10\n",
        "L1[\u{2028}lsep] --> L2\n",
        "L3[\u{2029}psep] --> L4\n",
        "W1[\u{2060}wj] --> W2\n",
        "H1[\u{3164}hf] --> H2\n",
        "H3[\u{ffa0}hw] --> H4\n",
        "T1[\u{e0041}tag] --> T2",
    );
    let out = sanitize_mermaid_block(input).unwrap_or_default();
    assert!(out.contains("A[Safe] --> B[Ok]"));
    for marker in [
        "zwsp", "shy", "cgj", "hangul", "khmer", "mvs", "lsep", "psep", "wj", "hf", "hw", "tag",
    ] {
        assert!(!out.contains(marker), "expected {marker} line stripped");
    }
}

#[test]
fn compile_mermaid_layout_enforces_edge_and_subgraph_caps_and_deduplicates_edges() {
    use std::fmt::Write as _;

    // Duplicate edges collapse into a single edge so many repeated lines stay under MAX_MERMAID_EDGES.
    let mut dup_src = String::from("flowchart TD\n");
    for _ in 0..(super::MAX_MERMAID_EDGES + 50) {
        dup_src.push_str("A --> B\n");
    }
    assert!(
        compile_mermaid_layout(&dup_src).is_some(),
        "duplicate edges must deduplicate cleanly"
    );

    // Over MAX_MERMAID_SUBGRAPHS subgraphs fails closed.
    let mut sg_src = String::from("flowchart TD\n");
    for i in 0..=super::MAX_MERMAID_SUBGRAPHS {
        let _ = writeln!(sg_src, "subgraph S{i}\nN{i}[N{i}]\nend");
    }
    assert!(
        compile_mermaid_layout(&sg_src).is_none(),
        "exceeding MAX_MERMAID_SUBGRAPHS must fail closed"
    );

    // Over MAX_MERMAID_EDGES unique edges fails closed (46 nodes -> 46*45/2 = 1035 > 1000).
    let mut edge_src = String::from("flowchart LR\n");
    let mut count = 0usize;
    'outer: for i in 0..50usize {
        for j in (i + 1)..50usize {
            let _ = writeln!(edge_src, "N{i} --> N{j}");
            count += 1;
            if count > super::MAX_MERMAID_EDGES {
                break 'outer;
            }
        }
    }
    assert!(
        compile_mermaid_layout(&edge_src).is_none(),
        "exceeding MAX_MERMAID_EDGES unique edges must fail closed"
    );
}
