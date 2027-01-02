//! Layer 2 generic reusable UI controls (`ADR-0010`, Milestones `M2`, `M3B`).

pub mod action_list;
pub mod avatar_badge;
pub mod breadcrumb;
pub mod calendar;
pub mod chips;
pub mod collapsible;
pub mod color_swatch;
pub mod combobox;
pub mod copyable_chip;
pub mod dual_range_slider;
pub mod hotkey_recorder;
pub mod kit_atoms;
pub mod kit_forms;
pub mod link_button;
pub mod meter_gauge;
pub mod pagination;
pub mod pin_code;
pub mod progress;
pub mod radial_gauge;
pub mod radio_group;
pub mod rating;
pub mod segmented;
pub mod select;
pub mod skeleton;
pub mod slider;
pub mod split_divider;
pub mod stepper;
pub mod tag_input;
pub mod text_area;
pub mod text_field;
pub mod time_input;
pub mod toggle;

pub use action_list::{
    ActionItem, ActionList, ActionListOrientation, ButtonBar, MAX_ACTION_LABEL_BYTES,
    MAX_ACTION_LIST_ITEMS,
};
pub use avatar_badge::{AvatarBadge, MAX_AVATAR_NAME_BYTES, MAX_AVATAR_ROLE_BYTES, PresenceStatus};
pub use breadcrumb::{
    BreadcrumbSegment, BreadcrumbTrail, MAX_BREADCRUMB_LABEL_BYTES, MAX_BREADCRUMB_SEGMENTS,
};
pub use calendar::{
    CalendarDate, CalendarGrid, MAX_CALENDAR_LABEL_BYTES, MAX_CALENDAR_YEAR, MIN_CALENDAR_YEAR,
    days_in_month, is_leap_year, weekday_sun0,
};
pub use chips::{ChipGroup, ChipItem, MAX_CHIP_LABEL_BYTES, MAX_CHIPS};
pub use collapsible::{CollapsibleSection, MAX_COLLAPSIBLE_LINES, MAX_COLLAPSIBLE_TEXT_BYTES};
pub use color_swatch::{
    ColorSwatch, ColorSwatchPicker, MAX_COLOR_SWATCHES, MAX_SWATCH_COLUMNS, MAX_SWATCH_LABEL_BYTES,
};
pub use combobox::{Combobox, MAX_COMBOBOX_OPTIONS, MAX_COMBOBOX_QUERY_BYTES};
pub use copyable_chip::{CopyableCodeChip, MAX_COPY_LABEL_BYTES, MAX_COPY_VALUE_BYTES};
pub use dual_range_slider::{
    DualRangeSlider, MAX_DUAL_SLIDER_LABEL_BYTES, MAX_DUAL_SLIDER_UNIT_BYTES, RangeThumb,
};
pub use hotkey_recorder::{HotkeyRecorder, KeyBinding, MAX_HOTKEY_LABEL_BYTES};
pub use kit_atoms::{
    AspectRatioBox, BadgeTone, DirectionScope, FieldLabel, KbdChord, MAX_KIT_ATOM_BYTES,
    SeparatorRule, SpinnerIndicator, StatusBadge, TextDirection, TypeBlock, TypeRole,
};
pub use kit_forms::{
    FormField, InputGroup, MAX_KIT_FORM_BYTES, MAX_NATIVE_SELECT_OPTIONS, NativeSelect,
};
pub use link_button::{
    LinkButton, LinkTargetKind, MAX_LINK_HREF_BYTES, MAX_LINK_LABEL_BYTES, validate_safe_href,
};
pub use meter_gauge::{GaugeZone, MAX_METER_LABEL_BYTES, MAX_METER_UNIT_BYTES, MeterGauge};
pub use pagination::{MAX_PAGINATION_LABEL_BYTES, MAX_PAGINATION_PAGES, PaginationBar};
pub use pin_code::{MAX_PIN_CELLS, MAX_PIN_LABEL_BYTES, MIN_PIN_CELLS, PinCodeInput};
pub use progress::{
    MAX_PROGRESS_BPS, MAX_PROGRESS_LABEL_BYTES, MAX_SPARKLINE_SAMPLES, ProgressMeter,
};
pub use radial_gauge::{
    GaugeMetric, GaugeTone, MAX_GAUGE_METRICS, MAX_GAUGE_TEXT_BYTES, RadialGaugeStrip,
};
pub use radio_group::{
    MAX_RADIO_LABEL_BYTES, MAX_RADIO_OPTIONS, RadioGroup, RadioOption, RadioOrientation,
};
pub use rating::{MAX_RATING_LABEL_BYTES, MAX_RATING_STARS, RatingControl};
pub use segmented::{MAX_SEGMENT_LABEL_BYTES, MAX_SEGMENTS, SegmentItem, SegmentedControl};
pub use select::{MAX_SELECT_LABEL_BYTES, MAX_SELECT_OPTIONS, SelectControl};
pub use skeleton::{
    MAX_SKELETON_LABEL_BYTES, MAX_SKELETON_ROWS, SkeletonPlaceholder, SkeletonVariant,
};
pub use slider::{MAX_SLIDER_LABEL_BYTES, MAX_SLIDER_UNIT_BYTES, RangeSlider, SliderThumb};
pub use split_divider::{
    DEFAULT_SPLITTER_STEP_BP, MAX_SPLITTER_LABEL_BYTES, MAX_SPLITTER_STEP_BP, MIN_SPLITTER_STEP_BP,
    SplitDivider,
};
pub use stepper::{MAX_STEPPER_LABEL_BYTES, MAX_STEPPER_UNIT_BYTES, NumericStepper};
pub use tag_input::{MAX_TAG_BYTES, MAX_TAG_ITEMS, MAX_TAG_LABEL_BYTES, TagInput};
pub use text_area::{
    MAX_TEXT_AREA_LINE_BYTES, MAX_TEXT_AREA_LINES, MAX_TEXT_AREA_TOTAL_BYTES, TextArea,
};
pub use text_field::{
    MAX_TEXT_FIELD_BYTES, MAX_TEXT_FIELD_META_BYTES, TextField, TextFieldValidation,
};
pub use time_input::{MAX_TIME_LABEL_BYTES, TimeFieldSegment, TimeInput, TimeValue};
pub use toggle::{MAX_TOGGLE_LABEL_BYTES, ToggleControl, ToggleKind};
