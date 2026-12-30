//! Preset definitions and responsive rectangle layout for [`crate::ThemeGallery`].

use pn_core::Rect;
use pn_core::theme::{PRANGRI_DARK, PRANGRI_LIGHT, ThemeTokens};
use pn_sbc::SbcThemeId;

/// Named gallery theme and color-vision-deficiency preset.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GalleryPreset {
    #[default]
    Dark,
    Light,
    CvdDark,
    CvdLight,
}

impl GalleryPreset {
    /// All gallery presets in stable display order.
    pub const ALL: [Self; 4] = [Self::Dark, Self::Light, Self::CvdDark, Self::CvdLight];

    /// Parses a preset slug (`dark`, `light`, `cvd-dark`, `cvd-light`), ignoring ASCII case.
    #[must_use]
    pub fn parse_slug(raw: &str) -> Option<Self> {
        if raw.eq_ignore_ascii_case("dark") {
            Some(Self::Dark)
        } else if raw.eq_ignore_ascii_case("light") {
            Some(Self::Light)
        } else if raw.eq_ignore_ascii_case("cvd-dark") {
            Some(Self::CvdDark)
        } else if raw.eq_ignore_ascii_case("cvd-light") {
            Some(Self::CvdLight)
        } else {
            None
        }
    }

    /// Returns the canonical kebab-case preset slug.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::CvdDark => "cvd-dark",
            Self::CvdLight => "cvd-light",
        }
    }

    /// Returns the paired [`SbcThemeId`] polarity.
    #[must_use]
    pub const fn theme_id(self) -> SbcThemeId {
        match self {
            Self::Dark | Self::CvdDark => SbcThemeId::PrangriDark,
            Self::Light | Self::CvdLight => SbcThemeId::PrangriLight,
        }
    }

    /// Reports whether CVD-safe rendering is enabled for this preset.
    #[must_use]
    pub const fn cvd_safe(self) -> bool {
        matches!(self, Self::CvdDark | Self::CvdLight)
    }

    /// Returns the runtime [`ThemeTokens`] matching this preset polarity.
    #[must_use]
    pub const fn tokens(self) -> &'static ThemeTokens {
        match self {
            Self::Dark | Self::CvdDark => &PRANGRI_DARK,
            Self::Light | Self::CvdLight => &PRANGRI_LIGHT,
        }
    }

    /// Returns the zero-based tab index for this preset.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Dark => 0,
            Self::Light => 1,
            Self::CvdDark => 2,
            Self::CvdLight => 3,
        }
    }

    /// Maps a tab index back onto a [`GalleryPreset`].
    #[must_use]
    pub const fn from_index(idx: usize) -> Self {
        match idx % Self::ALL.len() {
            0 => Self::Dark,
            1 => Self::Light,
            2 => Self::CvdDark,
            _ => Self::CvdLight,
        }
    }

    /// Advances to the next preset in display order.
    #[must_use]
    pub const fn next(self) -> Self {
        Self::from_index(self.index() + 1)
    }

    /// Switches CVD-safe mode while keeping dark or light polarity unchanged.
    #[must_use]
    pub const fn with_cvd_safe(self, cvd_safe: bool) -> Self {
        match (self.theme_id(), cvd_safe) {
            (SbcThemeId::PrangriLight, false) => Self::Light,
            (SbcThemeId::PrangriLight, true) => Self::CvdLight,
            (_, false) => Self::Dark,
            (_, true) => Self::CvdDark,
        }
    }
}

/// Non-overlapping responsive rectangle layout for [`crate::ThemeGallery`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GalleryLayout {
    pub header_panel: Rect,
    pub preset_tabs: Rect,
    pub cvd_toggle: Rect,
    pub action_bar: Rect,
    pub controls_panel: Rect,
    pub text_field: Rect,
    pub slider: Rect,
    pub progress: Rect,
    pub motion_toggle: Rect,
    pub composites_panel: Rect,
    pub theme_picker: Rect,
    pub plan_checklist: Rect,
    pub safety_capsule: Rect,
}

/// Computes a bounded, non-overlapping gallery layout for `(width, height)`.
#[must_use]
pub fn compute_gallery_layout(width: u32, height: u32) -> GalleryLayout {
    let pad = if width >= 760 { 16u32 } else { 10u32 };
    let gap = if width >= 760 { 12u32 } else { 8u32 };
    let w = width.max(1);
    let h = height.max(1);
    let inner_w = w.saturating_sub(pad.saturating_mul(2)).max(1);
    let px = i32::try_from(pad).unwrap_or(16);

    let header_h =
        if h >= 520 { 96 } else { 78 }.min(h.saturating_sub(pad.saturating_mul(2)).max(1));
    let header_panel = Rect::new(px, px, inner_w, header_h);
    let header_inner_x = px.saturating_add(12);
    let header_inner_w = inner_w.saturating_sub(24).max(1);
    let tabs_w = (header_inner_w.saturating_mul(62) / 100).max(1);
    let cvd_x =
        header_inner_x.saturating_add(i32::try_from(tabs_w.saturating_add(12)).unwrap_or(12));
    let cvd_w = header_inner_w
        .saturating_sub(tabs_w.saturating_add(12))
        .max(1);
    let row_h = if header_h >= 90 { 30 } else { 24 };
    let preset_tabs = Rect::new(header_inner_x, px.saturating_add(10), tabs_w, row_h);
    let cvd_toggle = Rect::new(cvd_x, px.saturating_add(10), cvd_w, row_h);
    let action_y = px.saturating_add(i32::try_from(row_h.saturating_add(18)).unwrap_or(48));
    let action_bar = Rect::new(header_inner_x, action_y, header_inner_w, row_h);

    let safety_h = if h >= 520 { 112 } else { 86 };
    let body_top = pad.saturating_add(header_h).saturating_add(gap);
    let body_h = h
        .saturating_sub(body_top)
        .saturating_sub(safety_h)
        .saturating_sub(gap.saturating_add(pad))
        .max(120.min(h.saturating_sub(body_top).max(1)));
    let safety_y = body_top.saturating_add(body_h).saturating_add(gap);
    let actual_safety_h = h.saturating_sub(safety_y.saturating_add(pad)).max(24);
    let safety_capsule = Rect::new(
        px,
        i32::try_from(safety_y).unwrap_or(0),
        inner_w,
        actual_safety_h,
    );

    let col_gap = gap;
    let left_w = inner_w.saturating_sub(col_gap) / 2;
    let right_w = inner_w
        .saturating_sub(left_w.saturating_add(col_gap))
        .max(1);
    let body_y = i32::try_from(body_top).unwrap_or(0);
    let controls_panel = Rect::new(px, body_y, left_w.max(1), body_h);
    let right_x = px.saturating_add(i32::try_from(left_w.saturating_add(col_gap)).unwrap_or(0));
    let composites_panel = Rect::new(right_x, body_y, right_w, body_h);

    let ctrl_x = px.saturating_add(12);
    let ctrl_w = left_w.saturating_sub(24).max(1);
    let ctrl_slot = (body_h.saturating_sub(20) / 4).max(20);
    let ctrl_h = ctrl_slot.saturating_sub(8).clamp(18, 44);
    let text_field = Rect::new(ctrl_x, body_y.saturating_add(12), ctrl_w, ctrl_h);
    let slider = Rect::new(
        ctrl_x,
        body_y.saturating_add(12 + i32::try_from(ctrl_slot).unwrap_or(24)),
        ctrl_w,
        ctrl_h,
    );
    let progress = Rect::new(
        ctrl_x,
        body_y.saturating_add(12 + i32::try_from(ctrl_slot.saturating_mul(2)).unwrap_or(48)),
        ctrl_w,
        ctrl_h,
    );
    let motion_toggle = Rect::new(
        ctrl_x,
        body_y.saturating_add(12 + i32::try_from(ctrl_slot.saturating_mul(3)).unwrap_or(72)),
        ctrl_w,
        ctrl_h,
    );

    let comp_x = right_x.saturating_add(12);
    let comp_w = right_w.saturating_sub(24).max(1);
    let picker_h = (body_h.saturating_mul(38) / 100).clamp(48, 128);
    let theme_picker = Rect::new(comp_x, body_y.saturating_add(12), comp_w, picker_h);
    let list_y = body_y.saturating_add(i32::try_from(picker_h.saturating_add(22)).unwrap_or(70));
    let list_h = body_h.saturating_sub(picker_h.saturating_add(34)).max(28);
    let plan_checklist = Rect::new(comp_x, list_y, comp_w, list_h);

    GalleryLayout {
        header_panel,
        preset_tabs,
        cvd_toggle,
        action_bar,
        controls_panel,
        text_field,
        slider,
        progress,
        motion_toggle,
        composites_panel,
        theme_picker,
        plan_checklist,
        safety_capsule,
    }
}
