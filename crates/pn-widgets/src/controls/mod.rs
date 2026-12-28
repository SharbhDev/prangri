//! Layer 2 generic reusable UI controls (`ADR-0010`, Milestones `M2`, `M3B`).

pub mod action_list;
pub mod breadcrumb;
pub mod chips;
pub mod progress;
pub mod select;
pub mod stepper;
pub mod text_field;
pub mod toggle;

pub use action_list::{
    ActionItem, ActionList, ActionListOrientation, ButtonBar, MAX_ACTION_LABEL_BYTES,
    MAX_ACTION_LIST_ITEMS,
};
pub use breadcrumb::{
    BreadcrumbSegment, BreadcrumbTrail, MAX_BREADCRUMB_LABEL_BYTES, MAX_BREADCRUMB_SEGMENTS,
};
pub use chips::{ChipGroup, ChipItem, MAX_CHIP_LABEL_BYTES, MAX_CHIPS};
pub use progress::{
    MAX_PROGRESS_BPS, MAX_PROGRESS_LABEL_BYTES, MAX_SPARKLINE_SAMPLES, ProgressMeter,
};
pub use select::{MAX_SELECT_LABEL_BYTES, MAX_SELECT_OPTIONS, SelectControl};
pub use stepper::{MAX_STEPPER_LABEL_BYTES, MAX_STEPPER_UNIT_BYTES, NumericStepper};
pub use text_field::{
    MAX_TEXT_FIELD_BYTES, MAX_TEXT_FIELD_META_BYTES, TextField, TextFieldValidation,
};
pub use toggle::{MAX_TOGGLE_LABEL_BYTES, ToggleControl, ToggleKind};
