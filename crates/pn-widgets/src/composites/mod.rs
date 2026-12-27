//! Layer 3 composite widgets built from Layer 1 primitives (`ADR-0010`, Milestone `M2`).

pub mod split_tab_strip;

pub use split_tab_strip::{
    MAX_SPLIT_TABS, MAX_TAB_LABEL_BYTES, SplitTabLayout, SplitTabStrip, TabItem,
};
