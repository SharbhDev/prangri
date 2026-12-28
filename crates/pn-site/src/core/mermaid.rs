use crate::core::markdown::html_escape;

/// Hard node cap for Mermaid DAG compilation.
pub const MAX_MERMAID_NODES: usize = 250;
/// Hard unique-edge cap for Mermaid DAG compilation.
pub const MAX_MERMAID_EDGES: usize = 1_000;
/// Hard subgraph cap for Mermaid DAG compilation.
pub const MAX_MERMAID_SUBGRAPHS: usize = 64;
/// Hard byte cap for Mermaid DAG source (`32 KiB`).
pub const MAX_MERMAID_BYTES: usize = 32 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutRect {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}

pub fn rects_overlap(a: LayoutRect, b: LayoutRect) -> bool {
    a.x < b.x.saturating_add(b.w)
        && a.x.saturating_add(a.w) > b.x
        && a.y < b.y.saturating_add(b.h)
        && a.y.saturating_add(a.h) > b.y
}

pub fn sanitize_mermaid_block(raw: &str) -> Option<String> {
    if raw.len() > MAX_MERMAID_BYTES {
        return None;
    }
    let mut kept = Vec::new();
    for line in raw.lines() {
        if line.chars().any(|c| {
            (c.is_control() && c != '\t')
                || matches!(
                    c,
                    '\u{00AD}'
                        | '\u{034F}'
                        | '\u{061C}'
                        | '\u{115F}'..='\u{1160}'
                        | '\u{17B4}'..='\u{17B5}'
                        | '\u{180E}'
                        | '\u{200B}'..='\u{200F}'
                        | '\u{2028}'..='\u{202E}'
                        | '\u{2060}'..='\u{2069}'
                        | '\u{3164}'
                        | '\u{FEFF}'
                        | '\u{FFA0}'
                        | '\u{E0000}'..='\u{E007F}'
                )
        }) {
            continue;
        }
        let trimmed = line.trim();
        let blocked = is_dangerous_mermaid_segment(trimmed)
            || trimmed
                .split(';')
                .any(|seg| is_dangerous_mermaid_segment(seg.trim()));
        if blocked {
            continue;
        }
        kept.push(line);
    }
    Some(kept.join("\n"))
}

fn is_dangerous_mermaid_segment(segment: &str) -> bool {
    let lower = segment.to_ascii_lowercase();
    let stripped_arrows = segment
        .replace("-.->", "")
        .replace("-->", "")
        .replace("==>", "")
        .replace("->", "");
    lower == "click"
        || lower.starts_with("click ")
        || lower.starts_with("click\t")
        || lower.starts_with("%%{")
        || lower.contains("href")
        || lower.contains("javascript:")
        || lower.contains("vbscript:")
        || lower.contains("data:")
        || lower.contains("url(")
        || lower.contains("callback")
        || lower.contains("&#")
        || ((lower.starts_with("classdef")
            || lower.starts_with("style")
            || lower.starts_with("linkstyle"))
            && (lower.contains("http") || lower.contains("url(")))
        || segment.contains('<')
        || stripped_arrows.contains('>')
}

#[derive(Debug, Clone)]
struct FlowEdge {
    from: usize,
    to: usize,
    dashed: bool,
    cycle: bool,
}

#[derive(Debug, Clone)]
struct FlowSubgraph {
    label: String,
    members: Vec<usize>,
}

/// Pure-Rust Sugiyama layered DAG compiler for Mermaid `flowchart TD`/`LR` blocks.
pub fn compile_mermaid_layout(src: &str) -> Option<(Vec<LayoutRect>, String)> {
    let clean = sanitize_mermaid_block(src)?;
    let mut lines = clean
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("%%"));
    let header = lines.next()?;
    let h_upper = header.to_ascii_uppercase();
    let is_lr = if h_upper.starts_with("FLOWCHART LR")
        || h_upper.starts_with("FLOWCHART RL")
        || h_upper.starts_with("GRAPH LR")
        || h_upper.starts_with("GRAPH RL")
    {
        true
    } else if h_upper.starts_with("FLOWCHART TD")
        || h_upper.starts_with("FLOWCHART TB")
        || h_upper.starts_with("GRAPH TD")
        || h_upper.starts_with("GRAPH TB")
    {
        false
    } else {
        return None;
    };

    let mut nodes: Vec<(String, String)> = Vec::new();
    let mut edges: Vec<FlowEdge> = Vec::new();
    let mut seen_edges: std::collections::BTreeSet<(usize, usize, bool)> =
        std::collections::BTreeSet::new();
    let mut subgraphs: Vec<FlowSubgraph> = Vec::new();
    let mut sg_stack: Vec<usize> = Vec::new();

    for line in lines {
        let lower = line.to_ascii_lowercase();
        if lower.starts_with("classdef ")
            || lower.starts_with("style ")
            || lower.starts_with("linkstyle ")
            || lower.starts_with("class ")
            || lower.starts_with("direction ")
        {
            continue;
        }
        if lower.starts_with("subgraph ") {
            if subgraphs.len() >= MAX_MERMAID_SUBGRAPHS {
                return None;
            }
            let rest = line[9..].trim();
            let (_id, lbl) = parse_node_token(rest);
            let idx = subgraphs.len();
            subgraphs.push(FlowSubgraph {
                label: lbl,
                members: Vec::new(),
            });
            sg_stack.push(idx);
            continue;
        }
        if lower == "end" {
            sg_stack.pop();
            continue;
        }

        let segments = split_edge_segments(line);
        if segments.len() == 1 {
            for part in split_fanout(segments[0].1) {
                let _ = upsert_node_tracked(&mut nodes, part, &mut subgraphs, &sg_stack);
                if nodes.len() > MAX_MERMAID_NODES {
                    return None;
                }
            }
            continue;
        }

        let mut prev_group: Vec<usize> = Vec::new();
        for (i, (sep, raw_part)) in segments.iter().enumerate() {
            let cleaned = strip_edge_label(raw_part);
            let mut cur_group = Vec::new();
            for part in split_fanout(cleaned) {
                if let Some(id) = upsert_node_tracked(&mut nodes, part, &mut subgraphs, &sg_stack) {
                    if nodes.len() > MAX_MERMAID_NODES {
                        return None;
                    }
                    cur_group.push(id);
                }
            }
            if i > 0 {
                let dashed = *sep == "-.->";
                for &from in &prev_group {
                    for &to in &cur_group {
                        if seen_edges.insert((from, to, dashed)) {
                            if edges.len() >= MAX_MERMAID_EDGES {
                                return None;
                            }
                            edges.push(FlowEdge {
                                from,
                                to,
                                dashed,
                                cycle: false,
                            });
                        }
                    }
                }
            }
            prev_group = cur_group;
        }
    }

    let n = nodes.len();
    if n == 0 || n > MAX_MERMAID_NODES {
        return None;
    }

    let mut layer = vec![0usize; n];
    let max_iters = n.clamp(1, MAX_MERMAID_NODES);
    for _ in 0..max_iters {
        let mut changed = false;
        for e in &edges {
            let cand = layer[e.from] + 1;
            if cand > layer[e.to] && cand <= max_iters {
                layer[e.to] = cand;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    for e in &mut edges {
        if e.from == e.to || layer[e.from] >= layer[e.to] {
            e.cycle = true;
        }
    }
    let max_layer = layer.iter().copied().max().unwrap_or(0);
    let num_layers = max_layer + 1;

    let mut layers: Vec<Vec<usize>> = vec![Vec::new(); num_layers];
    for (idx, &l) in layer.iter().enumerate() {
        layers[l].push(idx);
    }
    layers.retain(|g| !g.is_empty());
    let num_layers = layers.len();
    let max_layer = num_layers.saturating_sub(1);
    for (l_idx, group) in layers.iter().enumerate() {
        for &nid in group {
            layer[nid] = l_idx;
        }
    }
    let mut pos_in_layer = vec![0usize; n];
    refresh_pos(&layers, &mut pos_in_layer);

    for _ in 0..2 {
        for l in 1..num_layers {
            layers[l].sort_by(|&a, &b| {
                let ba = barycenter(a, l - 1, &edges, &layer, &pos_in_layer, false);
                let bb = barycenter(b, l - 1, &edges, &layer, &pos_in_layer, false);
                ba.total_cmp(&bb).then_with(|| a.cmp(&b))
            });
            refresh_pos(&layers, &mut pos_in_layer);
        }
        for l in (0..max_layer).rev() {
            layers[l].sort_by(|&a, &b| {
                let ba = barycenter(a, l + 1, &edges, &layer, &pos_in_layer, true);
                let bb = barycenter(b, l + 1, &edges, &layer, &pos_in_layer, true);
                ba.total_cmp(&bb).then_with(|| a.cmp(&b))
            });
            refresh_pos(&layers, &mut pos_in_layer);
        }
    }

    let max_line_chars = if is_lr { 26 } else { 32 };
    let wrapped_labels: Vec<Vec<String>> = nodes
        .iter()
        .map(|(_, l)| wrap_node_label(l, max_line_chars, 4))
        .collect();
    let heights: Vec<usize> = wrapped_labels
        .iter()
        .map(|lines| (24 + lines.len() * 16).max(44))
        .collect();
    let max_w = if is_lr { 300 } else { 340 };
    let widths: Vec<usize> = wrapped_labels
        .iter()
        .map(|lines| {
            let longest = lines.iter().map(|s| s.chars().count()).max().unwrap_or(0);
            (longest * 8 + 32).clamp(124, max_w)
        })
        .collect();

    let mut rects = vec![
        LayoutRect {
            x: 0,
            y: 0,
            w: 0,
            h: 44,
        };
        n
    ];

    let pad = 24usize;
    let (svg_w, svg_h) = if !is_lr {
        let gap_x = 24usize;
        let gap_y = 48usize;
        let row_widths: Vec<usize> = layers
            .iter()
            .map(|group| {
                if group.is_empty() {
                    0
                } else {
                    group.iter().map(|&id| widths[id]).sum::<usize>()
                        + gap_x * group.len().saturating_sub(1)
                }
            })
            .collect();
        let row_heights: Vec<usize> = layers
            .iter()
            .map(|group| group.iter().map(|&id| heights[id]).max().unwrap_or(44))
            .collect();
        let max_row_w = row_widths.iter().copied().max().unwrap_or(160);
        let total_w = max_row_w + pad * 2;
        let mut y = pad;
        for (l_idx, group) in layers.iter().enumerate() {
            let row_h = row_heights[l_idx];
            let mut x = (total_w - row_widths[l_idx]) / 2;
            for &nid in group {
                let ny = y + (row_h - heights[nid]) / 2;
                rects[nid] = LayoutRect {
                    x,
                    y: ny,
                    w: widths[nid],
                    h: heights[nid],
                };
                x += widths[nid] + gap_x;
            }
            y += row_h + gap_y;
        }
        let total_h = if num_layers == 0 {
            pad * 2
        } else {
            y - gap_y + pad
        };
        (total_w, total_h)
    } else {
        let gap_x = 48usize;
        let gap_y = 22usize;
        let col_widths: Vec<usize> = layers
            .iter()
            .map(|group| group.iter().map(|&id| widths[id]).max().unwrap_or(112))
            .collect();
        let col_heights: Vec<usize> = layers
            .iter()
            .map(|group| {
                if group.is_empty() {
                    0
                } else {
                    group.iter().map(|&id| heights[id]).sum::<usize>()
                        + gap_y * group.len().saturating_sub(1)
                }
            })
            .collect();
        let max_col_h = col_heights.iter().copied().max().unwrap_or(44);
        let total_h = max_col_h + pad * 2;
        let mut x = pad;
        for (l_idx, group) in layers.iter().enumerate() {
            let col_w = col_widths[l_idx];
            let mut y = (total_h - col_heights[l_idx]) / 2;
            for &nid in group {
                let nx = x + (col_w - widths[nid]) / 2;
                rects[nid] = LayoutRect {
                    x: nx,
                    y,
                    w: widths[nid],
                    h: heights[nid],
                };
                y += heights[nid] + gap_y;
            }
            x += col_w + gap_x;
        }
        let total_w = x - gap_x + pad;
        (total_w, total_h)
    };

    let mut out = format!(
        "<svg class=\"mmd-svg\" viewBox=\"0 0 {svg_w} {svg_h}\" width=\"{svg_w}\" height=\"{svg_h}\" role=\"img\" aria-label=\"Flowchart diagram\">\n"
    );

    for sg in &subgraphs {
        if sg.members.is_empty() {
            continue;
        }
        let min_x = sg
            .members
            .iter()
            .map(|&i| rects[i].x)
            .min()
            .unwrap_or(0)
            .saturating_sub(12);
        let min_y = sg
            .members
            .iter()
            .map(|&i| rects[i].y)
            .min()
            .unwrap_or(0)
            .saturating_sub(20);
        let max_x = sg
            .members
            .iter()
            .map(|&i| rects[i].x + rects[i].w)
            .max()
            .unwrap_or(0)
            + 12;
        let max_y = sg
            .members
            .iter()
            .map(|&i| rects[i].y + rects[i].h)
            .max()
            .unwrap_or(0)
            + 10;
        let gbox = LayoutRect {
            x: min_x,
            y: min_y,
            w: max_x.saturating_sub(min_x),
            h: max_y.saturating_sub(min_y),
        };
        let collides_foreign =
            (0..n).any(|idx| !sg.members.contains(&idx) && rects_overlap(gbox, rects[idx]));
        if !collides_foreign {
            out.push_str(&format!(
                "<g class=\"mmd-group\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"12\"/><text x=\"{}\" y=\"{}\">{}</text></g>\n",
                gbox.x,
                gbox.y,
                gbox.w,
                gbox.h,
                gbox.x + 10,
                gbox.y + 13,
                html_escape(&truncate_label(&sg.label, 28))
            ));
        }
    }

    for e in &edges {
        let a = rects[e.from];
        let b = rects[e.to];
        let is_dashed = e.dashed || e.cycle;
        let edge_cls = if is_dashed {
            "mmd-edge mmd-edge--dashed"
        } else {
            "mmd-edge"
        };
        let arr_cls = if is_dashed {
            "mmd-arrow mmd-arrow--dashed"
        } else {
            "mmd-arrow"
        };
        if !is_lr {
            let x1 = a.x + a.w / 2;
            let y1 = a.y + a.h;
            let x2 = b.x + b.w / 2;
            let y2 = b.y;
            let mid_y = (y1 as isize + y2 as isize) / 2;
            out.push_str(&format!(
                "<path class=\"{edge_cls}\" d=\"M{x1} {y1} C{x1} {mid_y}, {x2} {mid_y}, {x2} {y2}\"/>\n"
            ));
            let ay = y2.saturating_sub(6);
            out.push_str(&format!(
                "<polygon class=\"{arr_cls}\" points=\"{x2},{y2} {},{ay} {},{ay}\"/>\n",
                x2.saturating_sub(4),
                x2.saturating_add(4)
            ));
        } else {
            let x1 = a.x + a.w;
            let y1 = a.y + a.h / 2;
            let x2 = b.x;
            let y2 = b.y + b.h / 2;
            let mid_x = (x1 as isize + x2 as isize) / 2;
            out.push_str(&format!(
                "<path class=\"{edge_cls}\" d=\"M{x1} {y1} C{mid_x} {y1}, {mid_x} {y2}, {x2} {y2}\"/>\n"
            ));
            let ax = x2.saturating_sub(6);
            out.push_str(&format!(
                "<polygon class=\"{arr_cls}\" points=\"{x2},{y2} {ax},{} {ax},{}\"/>\n",
                y2.saturating_sub(4),
                y2.saturating_add(4)
            ));
        }
    }

    for (idx, lines) in wrapped_labels.iter().enumerate() {
        let r = rects[idx];
        let cx = r.x + r.w / 2;
        let text_svg = if lines.len() <= 1 {
            let line = lines.first().map(String::as_str).unwrap_or("");
            format!(
                "<text x=\"{cx}\" y=\"{}\" text-anchor=\"middle\">{}</text>",
                r.y + r.h / 2 + 4,
                html_escape(line)
            )
        } else {
            let line_h = 15usize;
            let total_text_h = (lines.len() - 1) * line_h;
            let first_y = r.y + (r.h.saturating_sub(total_text_h)) / 2 + 4;
            let mut tspans = String::new();
            for (li, line) in lines.iter().enumerate() {
                let dy = if li == 0 { 0 } else { line_h };
                tspans.push_str(&format!(
                    "<tspan x=\"{cx}\" dy=\"{dy}\">{}</tspan>",
                    html_escape(line)
                ));
            }
            format!("<text x=\"{cx}\" y=\"{first_y}\" text-anchor=\"middle\">{tspans}</text>")
        };
        out.push_str(&format!(
            "<g class=\"mmd-node\"><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"9\"/>{text_svg}</g>\n",
            r.x, r.y, r.w, r.h,
        ));
    }
    out.push_str("</svg>\n");
    Some((rects, out))
}

pub fn render_mermaid_flowchart_svg(src: &str) -> Option<String> {
    compile_mermaid_layout(src).map(|(_, svg)| svg)
}

fn refresh_pos(ls: &[Vec<usize>], pos: &mut [usize]) {
    for group in ls {
        for (rank, &nid) in group.iter().enumerate() {
            pos[nid] = rank;
        }
    }
}

fn barycenter(
    node: usize,
    adj_layer: usize,
    edges: &[FlowEdge],
    layer: &[usize],
    pos_in_layer: &[usize],
    use_outgoing: bool,
) -> f64 {
    let mut sum = 0usize;
    let mut count = 0usize;
    for e in edges {
        let neighbor = if use_outgoing && e.from == node && layer[e.to] == adj_layer {
            Some(e.to)
        } else if !use_outgoing && e.to == node && layer[e.from] == adj_layer {
            Some(e.from)
        } else {
            None
        };
        if let Some(nb) = neighbor {
            sum += pos_in_layer[nb];
            count += 1;
        }
    }
    if count == 0 {
        pos_in_layer[node] as f64
    } else {
        sum as f64 / count as f64
    }
}

fn split_edge_segments(line: &str) -> Vec<(&'static str, &str)> {
    let bytes = line.as_bytes();
    let mut out = Vec::new();
    let mut in_quotes = false;
    let mut bracket_depth = 0usize;
    let mut start = 0usize;
    let mut pending_sep: &'static str = "";
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' {
            in_quotes = !in_quotes;
            i += 1;
            continue;
        }
        if !in_quotes {
            match b {
                b'[' | b'(' | b'{' => {
                    bracket_depth += 1;
                    i += 1;
                    continue;
                }
                b']' | b')' | b'}' => {
                    bracket_depth = bracket_depth.saturating_sub(1);
                    i += 1;
                    continue;
                }
                _ => {}
            }
            if bracket_depth == 0 {
                let tail = &line[i..];
                let mut matched = false;
                for sep in ["-.->", "==>", "-->", "---"] {
                    if tail.starts_with(sep) {
                        out.push((pending_sep, line[start..i].trim()));
                        pending_sep = sep;
                        i += sep.len();
                        start = i;
                        matched = true;
                        break;
                    }
                }
                if matched {
                    continue;
                }
            }
        }
        i += 1;
    }
    out.push((pending_sep, line[start..].trim()));
    out
}

fn split_fanout(raw: &str) -> Vec<&str> {
    let bytes = raw.as_bytes();
    let mut out = Vec::new();
    let mut in_quotes = false;
    let mut bracket_depth = 0usize;
    let mut start = 0usize;
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'"' {
            in_quotes = !in_quotes;
            continue;
        }
        if !in_quotes {
            match b {
                b'[' | b'(' | b'{' => bracket_depth += 1,
                b']' | b')' | b'}' => bracket_depth = bracket_depth.saturating_sub(1),
                b'&' if bracket_depth == 0 => {
                    let s = raw[start..i].trim();
                    if !s.is_empty() {
                        out.push(s);
                    }
                    start = i + 1;
                }
                _ => {}
            }
        }
    }
    let tail = raw[start..].trim();
    if !tail.is_empty() {
        out.push(tail);
    }
    out
}

fn strip_edge_label(raw: &str) -> &str {
    let s = raw.trim();
    if let Some(rest) = s.strip_prefix('|')
        && let Some(end) = rest.find('|')
    {
        return rest[end + 1..].trim();
    }
    s
}

fn parse_node_token(raw: &str) -> (String, String) {
    let s = raw.trim();
    if s.is_empty() {
        return (String::new(), String::new());
    }
    let split_pos = s.find(['[', '(', '{']);
    if let Some(pos) = split_pos {
        let id = s[..pos].trim();
        let rest = s[pos..].trim();
        let inner = rest
            .strip_prefix("([")
            .and_then(|t| t.strip_suffix("])"))
            .or_else(|| rest.strip_prefix("((").and_then(|t| t.strip_suffix("))")))
            .or_else(|| rest.strip_prefix('[').and_then(|t| t.strip_suffix(']')))
            .or_else(|| rest.strip_prefix('(').and_then(|t| t.strip_suffix(')')))
            .or_else(|| rest.strip_prefix('{').and_then(|t| t.strip_suffix('}')))
            .unwrap_or(rest);
        let label = inner.trim().trim_matches('"').trim();
        if !id.is_empty() {
            return (
                id.to_owned(),
                if label.is_empty() {
                    id.to_owned()
                } else {
                    label.to_owned()
                },
            );
        }
        return (label.to_owned(), label.to_owned());
    }
    let clean = s.trim_matches('"').trim();
    (clean.to_owned(), clean.to_owned())
}

fn upsert_node_tracked(
    nodes: &mut Vec<(String, String)>,
    raw: &str,
    subgraphs: &mut [FlowSubgraph],
    sg_stack: &[usize],
) -> Option<usize> {
    let (id, label) = parse_node_token(raw);
    if id.is_empty() {
        return None;
    }
    let idx = if let Some(pos) = nodes.iter().position(|(k, _)| k == &id) {
        if nodes[pos].1 == id && label != id {
            nodes[pos].1 = label;
        }
        pos
    } else {
        let new_idx = nodes.len();
        nodes.push((id, label));
        new_idx
    };
    if let Some(&active_sg) = sg_stack.last()
        && !subgraphs[active_sg].members.contains(&idx)
    {
        subgraphs[active_sg].members.push(idx);
    }
    Some(idx)
}

fn wrap_node_label(s: &str, max_line_chars: usize, max_lines: usize) -> Vec<String> {
    if max_line_chars == 0 || max_lines == 0 {
        return vec![String::new()];
    }
    let words: Vec<&str> = s.split_whitespace().collect();
    if words.is_empty() {
        return vec![String::new()];
    }
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut wi = 0usize;
    while wi < words.len() {
        let word = words[wi];
        if lines.len() + 1 == max_lines {
            let mut rest = String::new();
            if !current.is_empty() {
                rest.push_str(&current);
                rest.push(' ');
            }
            rest.push_str(&words[wi..].join(" "));
            lines.push(truncate_label(&rest, max_line_chars));
            return lines;
        }
        let word_len = word.chars().count();
        if current.is_empty() {
            if word_len <= max_line_chars {
                current.push_str(word);
                wi += 1;
            } else {
                let mut chars = word.chars();
                let chunk: String = chars.by_ref().take(max_line_chars).collect();
                let rem: String = chars.collect();
                lines.push(chunk);
                if rem.is_empty() {
                    wi += 1;
                } else {
                    let mut rest_words = vec![rem.as_str()];
                    rest_words.extend_from_slice(&words[wi + 1..]);
                    let mut next = wrap_node_label(
                        &rest_words.join(" "),
                        max_line_chars,
                        max_lines.saturating_sub(lines.len()),
                    );
                    lines.append(&mut next);
                    return lines;
                }
            }
        } else if current.chars().count() + 1 + word_len <= max_line_chars {
            current.push(' ');
            current.push_str(word);
            wi += 1;
        } else {
            lines.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

fn truncate_label(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        return s.to_owned();
    }
    let p: String = s.chars().take(max_chars.saturating_sub(1)).collect();
    format!("{p}…")
}

#[cfg(test)]
mod bidi_control_tests {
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
}
