//! Pure-Rust Prangri integer Flex/Split layout tree, owner-scoped reactive signals,
//! typed text offsets, complex-script line promotion, and `O(log N)` [`HeightIndex`].

#![forbid(unsafe_code)]

pub mod signals;
pub mod text;
pub mod tree;

pub use signals::{
    MAX_PROPAGATION_STEPS, MAX_SIGNAL_EDGES_PER_NODE, MAX_SIGNAL_NODES, OwnerId, SignalError,
    SignalGraph, SignalId,
};
pub use text::{
    ByteOffset, CharOffset, HeightIndex, LineRenderPath, MAX_HEIGHT_INDEX_LINES, Utf16UnitOffset,
    byte_to_char_offset, byte_to_utf16_offset, char_to_byte_offset, classify_line,
    display_cell_width, utf16_to_byte_offset, wrap_line_cells,
};
pub use tree::{
    ComputedBox, FlexDirection, Insets, LayoutError, LayoutNodeId, LayoutStyle, LayoutTree,
    MAX_LAYOUT_NODES, SizeSpec, split_pane_rects, split_pane_rects_pair,
};
