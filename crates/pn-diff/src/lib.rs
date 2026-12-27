//! Pure-Rust Prangri visual-regression comparator, binary `P6` PPM decoder,
//! heatmap renderer, and `44`-state theme swatch sheet generator (`VER-SURF-66`).

#![forbid(unsafe_code)]

pub mod pixeldiff;
pub mod ppm;
pub mod swatch;

pub use pixeldiff::{
    DiffError, PixelDiffConfig, PixelDiffReport, diff_surfaces, diff_surfaces_with_bg,
    render_diff_heatmap,
};
pub use ppm::{PpmError, decode_ppm};
pub use swatch::{
    SWATCH_SHEET_HEIGHT, SWATCH_SHEET_WIDTH, SwatchSheetSummary, audit_all_swatch_sheets,
    render_theme_swatch_sheet,
};
