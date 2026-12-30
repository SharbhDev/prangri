//! Interactive multi-widget theme gallery shared by `pn-gui` and `pn-kit`.

use std::collections::BTreeSet;

use crate::DesktopHost;
use pn_core::theme::PRANGRI_METRICS;
use pn_core::{
    AriaMirrorBuilder, AriaMirrorSnapshot, DisplayOp, OverlayDispatcher, OverlayEntry,
    OverlayLayer, PointerButton, Rect, RenderBand, SafetyModalMeta, SrxDisplayList, WidgetEvent,
    WidgetId, WidgetKey,
};
use pn_sbc::RiskTier;

#[path = "gallery_preset.rs"]
mod preset;
use pn_widgets::{
    ActionItem, ActionListOrientation, ButtonBar, HitMap, PaintContext, PlanChecklistWidget,
    PlanStepItem, PlanStepKind, ProgressMeter, RangeSlider, RenderContext, SafetyCapsuleCard,
    SegmentItem, SegmentedControl, SurfaceMetrics, SurfaceProfile, TextField, ThemeCvdPicker,
    ToggleControl, WidgetAction,
};
pub use preset::{GalleryLayout, GalleryPreset};

/// Default window width for the desktop theme gallery.
pub const GALLERY_DEFAULT_WIDTH: u32 = 960;
/// Default window height for the desktop theme gallery.
pub const GALLERY_DEFAULT_HEIGHT: u32 = 640;

const ID_PRESET_TABS: WidgetId = WidgetId(101);
const ID_CVD_TOGGLE: WidgetId = WidgetId(102);
const ID_ACTION_BAR: WidgetId = WidgetId(103);
const ID_TEXT_FIELD: WidgetId = WidgetId(201);
const ID_SLIDER: WidgetId = WidgetId(202);
const ID_PROGRESS: WidgetId = WidgetId(203);
const ID_MOTION_TOGGLE: WidgetId = WidgetId(204);
const ID_THEME_PICKER: WidgetId = WidgetId(301);
const ID_PLAN_CHECKLIST: WidgetId = WidgetId(302);
const ID_SAFETY_CAPSULE: WidgetId = WidgetId(401);

const FOCUS_ORDER: [WidgetId; 8] = [
    ID_PRESET_TABS,
    ID_CVD_TOGGLE,
    ID_ACTION_BAR,
    ID_TEXT_FIELD,
    ID_SLIDER,
    ID_MOTION_TOGGLE,
    ID_THEME_PICKER,
    ID_PLAN_CHECKLIST,
];

const GALLERY_TAINT_LABEL: &str = "sharbh.gallery.preview";

/// Painted gallery frame ready for submission to `DesktopHost` or `PnWindow`.
#[derive(Clone, Debug)]
pub struct GalleryFrame {
    pub list: SrxDisplayList,
    pub hit_map: HitMap,
    pub overlays: OverlayDispatcher,
    pub aria: AriaMirrorSnapshot,
    pub layout: GalleryLayout,
}

fn rect_contains(rect: Rect, x: i32, y: i32) -> bool {
    let right = rect
        .x
        .saturating_add(i32::try_from(rect.width).unwrap_or(i32::MAX));
    let bottom = rect
        .y
        .saturating_add(i32::try_from(rect.height).unwrap_or(i32::MAX));
    x >= rect.x && x < right && y >= rect.y && y < bottom
}

fn make_preset_tabs(preset: GalleryPreset) -> SegmentedControl {
    SegmentedControl::new(
        ID_PRESET_TABS,
        "Theme Preset",
        vec![
            SegmentItem::new(1, "Dark"),
            SegmentItem::new(2, "Light"),
            SegmentItem::new(3, "CVD Dark"),
            SegmentItem::new(4, "CVD Light"),
        ],
    )
    .with_selected(preset.index())
}

fn make_action_bar() -> ButtonBar {
    ButtonBar::new(
        ID_ACTION_BAR,
        "Gallery Actions",
        vec![
            ActionItem::new(1, "Cycle Theme"),
            ActionItem::new(2, "Safety Seal"),
            ActionItem::new(3, "Reset"),
        ],
        ActionListOrientation::Horizontal,
    )
}

fn make_plan_checklist() -> PlanChecklistWidget {
    PlanChecklistWidget::new(
        ID_PLAN_CHECKLIST.0,
        "Gallery Checklist",
        vec![
            PlanStepItem {
                id: 1,
                kind: PlanStepKind::Read,
                summary: "Design Tokens".to_owned(),
                selected: true,
                risk: RiskTier::Low,
            },
            PlanStepItem {
                id: 2,
                kind: PlanStepKind::Write,
                summary: "Six-Surface Export".to_owned(),
                selected: true,
                risk: RiskTier::Low,
            },
            PlanStepItem {
                id: 3,
                kind: PlanStepKind::Run,
                summary: "Desktop Leaf".to_owned(),
                selected: true,
                risk: RiskTier::Medium,
            },
            PlanStepItem {
                id: 4,
                kind: PlanStepKind::Delete,
                summary: "Safety Seal".to_owned(),
                selected: false,
                risk: RiskTier::High,
            },
        ],
        120,
    )
}

fn make_safety_capsule(cvd_safe: bool, minimized: bool) -> SafetyCapsuleCard {
    let base = SafetyCapsuleCard::new(
        ID_SAFETY_CAPSULE.0,
        "Safety Capsule",
        "Band 2 seal active. Press S to toggle beacon.",
        RiskTier::High,
        cvd_safe,
    );
    let mut card = base
        .with_taint_origin_label(GALLERY_TAINT_LABEL)
        .unwrap_or_else(|_| {
            SafetyCapsuleCard::new(
                ID_SAFETY_CAPSULE.0,
                "Safety Capsule",
                "Band 2 seal active. Press S to toggle beacon.",
                RiskTier::High,
                cvd_safe,
            )
        });
    if minimized {
        let _ = card.toggle_minimize();
    }
    card
}

/// Interactive multi-widget showcase for Prangri themes, controls, composites, and Band 2 seal.
pub struct ThemeGallery {
    preset: GalleryPreset,
    focused: WidgetId,
    safety_minimized: bool,
    safety_locked: bool,
    preset_tabs: SegmentedControl,
    cvd_toggle: ToggleControl,
    action_bar: ButtonBar,
    text_field: TextField,
    slider: RangeSlider,
    progress: ProgressMeter,
    motion_toggle: ToggleControl,
    theme_picker: ThemeCvdPicker,
    plan_checklist: PlanChecklistWidget,
    safety_capsule: SafetyCapsuleCard,
    last_width: u32,
    last_height: u32,
}

impl ThemeGallery {
    /// Creates a new interactive theme gallery initialized to `preset`.
    #[must_use]
    pub fn new(preset: GalleryPreset) -> Self {
        let mut preset_tabs = make_preset_tabs(preset);
        let _ = preset_tabs.handle_event(&WidgetEvent::FocusChanged {
            focused: Some(ID_PRESET_TABS),
        });
        Self {
            preset,
            focused: ID_PRESET_TABS,
            safety_minimized: false,
            safety_locked: false,
            preset_tabs,
            cvd_toggle: ToggleControl::switch(ID_CVD_TOGGLE, "CVD-Safe", preset.cvd_safe()),
            action_bar: make_action_bar(),
            text_field: TextField::new(ID_TEXT_FIELD, "Filter", "Type ASCII...", 64),
            slider: RangeSlider::single(ID_SLIDER, "Fidelity", 0, 100, 5, 75),
            progress: ProgressMeter::new(ID_PROGRESS, "Budget", 7_500).with_status_tag("OK"),
            motion_toggle: ToggleControl::switch(ID_MOTION_TOGGLE, "Reduced Motion", false),
            theme_picker: ThemeCvdPicker::new(
                ID_THEME_PICKER,
                "Palette",
                preset.theme_id(),
                preset.cvd_safe(),
            ),
            plan_checklist: make_plan_checklist(),
            safety_capsule: make_safety_capsule(preset.cvd_safe(), false),
            last_width: GALLERY_DEFAULT_WIDTH,
            last_height: GALLERY_DEFAULT_HEIGHT,
        }
    }

    /// Returns the currently active [`GalleryPreset`].
    #[must_use]
    pub const fn preset(&self) -> GalleryPreset {
        self.preset
    }

    /// Returns the currently focused [`WidgetId`].
    #[must_use]
    pub const fn focused(&self) -> WidgetId {
        self.focused
    }

    /// Returns the current slider fidelity percentage (`0..=100`).
    #[must_use]
    pub const fn slider_value(&self) -> i64 {
        self.slider.high()
    }

    /// Returns the current progress meter value in basis points (`0..=10_000`).
    #[must_use]
    pub const fn progress_bps(&self) -> u16 {
        self.progress.value_bps()
    }

    /// Borrows the current filter [`TextField`] text.
    #[must_use]
    pub fn filter_text(&self) -> &str {
        self.text_field.text()
    }

    /// Reports whether the Band 2 safety capsule is minimized.
    #[must_use]
    pub const fn safety_minimized(&self) -> bool {
        self.safety_capsule.is_minimized()
    }

    /// Reports whether the `Esc`-blocked safety micro-hint is visible.
    #[must_use]
    pub const fn safety_esc_hint_visible(&self) -> bool {
        self.safety_capsule.is_esc_hint_visible()
    }

    /// Returns the number of selected items inside the plan checklist.
    #[must_use]
    pub fn checklist_selected_count(&self) -> usize {
        self.plan_checklist.selected_count()
    }

    /// Switches the active gallery preset and synchronizes theme-bearing widgets.
    pub fn set_preset(&mut self, preset: GalleryPreset) {
        self.preset = preset;
        self.preset_tabs = make_preset_tabs(preset);
        let _ = self.preset_tabs.handle_event(&WidgetEvent::FocusChanged {
            focused: Some(self.focused),
        });
        self.cvd_toggle.set_checked(preset.cvd_safe());
        self.theme_picker.set_theme(preset.theme_id());
        self.theme_picker.set_cvd_safe(preset.cvd_safe());
        self.safety_capsule = make_safety_capsule(preset.cvd_safe(), self.safety_minimized);
    }

    /// Computes a bounded, non-overlapping layout for `(width, height)`.
    #[must_use]
    pub fn layout(width: u32, height: u32) -> GalleryLayout {
        preset::compute_gallery_layout(width, height)
    }

    /// Returns the interactive `(WidgetId, Rect)` hit targets for `PnWindow::register_hit_rect`.
    #[must_use]
    pub fn hit_rects(&self, width: u32, height: u32) -> [(WidgetId, Rect); 8] {
        let layout = Self::layout(width, height);
        [
            (ID_PRESET_TABS, layout.preset_tabs),
            (ID_CVD_TOGGLE, layout.cvd_toggle),
            (ID_ACTION_BAR, layout.action_bar),
            (ID_TEXT_FIELD, layout.text_field),
            (ID_SLIDER, layout.slider),
            (ID_MOTION_TOGGLE, layout.motion_toggle),
            (ID_THEME_PICKER, layout.theme_picker),
            (ID_PLAN_CHECKLIST, layout.plan_checklist),
        ]
    }

    fn set_focus(&mut self, target: WidgetId) -> bool {
        let changed = self.focused != target;
        self.focused = target;
        let ev = WidgetEvent::FocusChanged {
            focused: Some(target),
        };
        let _ = self.preset_tabs.handle_event(&ev);
        let _ = self.cvd_toggle.handle_event(&ev);
        let _ = self.action_bar.handle_event(&ev);
        let _ = self.text_field.handle_event(&ev);
        let _ = self.slider.handle_event(&ev);
        let _ = self.motion_toggle.handle_event(&ev);
        let _ = self.theme_picker.handle_event(&ev);
        changed
    }

    fn cycle_focus(&mut self, backward: bool) -> bool {
        let idx = FOCUS_ORDER
            .iter()
            .position(|&id| id == self.focused)
            .unwrap_or(0);
        let next = if backward {
            (idx + FOCUS_ORDER.len() - 1) % FOCUS_ORDER.len()
        } else {
            (idx + 1) % FOCUS_ORDER.len()
        };
        self.set_focus(FOCUS_ORDER[next])
    }

    fn sync_progress_from_slider(&mut self) {
        let pct = self.slider.high().clamp(0, 100) as u16;
        let bps = pct.saturating_mul(100);
        self.progress.set_value_bps(bps);
    }

    fn toggle_safety(&mut self) -> bool {
        self.safety_minimized = self.safety_capsule.toggle_minimize();
        true
    }

    fn reset_state(&mut self) {
        let preset = GalleryPreset::Dark;
        self.safety_minimized = false;
        self.safety_locked = false;
        self.text_field = TextField::new(ID_TEXT_FIELD, "Filter", "Type ASCII...", 64);
        self.slider = RangeSlider::single(ID_SLIDER, "Fidelity", 0, 100, 5, 75);
        self.progress = ProgressMeter::new(ID_PROGRESS, "Budget", 7_500).with_status_tag("OK");
        self.motion_toggle = ToggleControl::switch(ID_MOTION_TOGGLE, "Reduced Motion", false);
        self.plan_checklist = make_plan_checklist();
        self.set_preset(preset);
        let _ = self.set_focus(ID_PRESET_TABS);
    }

    fn handle_pointer_down(&mut self, x: i32, y: i32) -> bool {
        let layout = Self::layout(self.last_width, self.last_height);
        if rect_contains(layout.preset_tabs, x, y) {
            let _ = self.set_focus(ID_PRESET_TABS);
            let rel_x = x.saturating_sub(layout.preset_tabs.x).max(0) as u32;
            let idx = ((rel_x.saturating_mul(4)) / layout.preset_tabs.width.max(1)).min(3) as usize;
            self.set_preset(GalleryPreset::from_index(idx));
            return true;
        }
        if rect_contains(layout.cvd_toggle, x, y) {
            let _ = self.set_focus(ID_CVD_TOGGLE);
            let _ = self.cvd_toggle.toggle();
            self.set_preset(self.preset.with_cvd_safe(self.cvd_toggle.is_checked()));
            return true;
        }
        if rect_contains(layout.action_bar, x, y) {
            let _ = self.set_focus(ID_ACTION_BAR);
            let metrics = SurfaceMetrics::for_profile(
                SurfaceProfile::Desktop,
                self.theme_picker.selected_theme(),
            );
            if let WidgetAction::Activated { item_index, .. } = self
                .action_bar
                .handle_pointer_down_in(x, y, PointerButton::Primary, layout.action_bar, &metrics)
            {
                return self.run_action(item_index);
            }
            return true;
        }
        if rect_contains(layout.text_field, x, y) {
            return self.set_focus(ID_TEXT_FIELD);
        }
        if rect_contains(layout.slider, x, y) {
            let _ = self.set_focus(ID_SLIDER);
            let rel_x = x.saturating_sub(layout.slider.x).max(0) as i64;
            let w = i64::from(layout.slider.width.max(1));
            let raw = (rel_x.saturating_mul(100) + w / 2) / w;
            let snapped = ((raw + 2) / 5).saturating_mul(5).clamp(0, 100);
            self.slider.set_value(snapped);
            self.sync_progress_from_slider();
            return true;
        }
        if rect_contains(layout.motion_toggle, x, y) {
            let _ = self.set_focus(ID_MOTION_TOGGLE);
            let _ = self.motion_toggle.toggle();
            return true;
        }
        if rect_contains(layout.theme_picker, x, y) {
            return self.set_focus(ID_THEME_PICKER);
        }
        if rect_contains(layout.plan_checklist, x, y) {
            let _ = self.set_focus(ID_PLAN_CHECKLIST);
            let _ = self.plan_checklist.toggle_cursor();
            return true;
        }
        false
    }

    fn run_action(&mut self, item_index: usize) -> bool {
        match item_index {
            0 => {
                self.set_preset(self.preset.next());
                true
            }
            1 => self.toggle_safety(),
            2 => {
                self.reset_state();
                true
            }
            _ => false,
        }
    }

    fn handle_key(&mut self, event: &WidgetEvent) -> bool {
        let WidgetEvent::Key { key, modifiers, .. } = event else {
            return false;
        };
        if *key == WidgetKey::Tab {
            return self.cycle_focus(modifiers.shift);
        }
        if *key == WidgetKey::BackTab {
            return self.cycle_focus(true);
        }
        if *key == WidgetKey::Escape && !self.safety_capsule.is_minimized() {
            let _ = self.safety_capsule.handle_escape_blocked();
            return true;
        }

        if self.focused != ID_TEXT_FIELD && !modifiers.ctrl && !modifiers.alt && !modifiers.meta {
            match key {
                WidgetKey::Char('1') => {
                    self.set_preset(GalleryPreset::Dark);
                    return true;
                }
                WidgetKey::Char('2') => {
                    self.set_preset(GalleryPreset::Light);
                    return true;
                }
                WidgetKey::Char('3') => {
                    self.set_preset(GalleryPreset::CvdDark);
                    return true;
                }
                WidgetKey::Char('4') => {
                    self.set_preset(GalleryPreset::CvdLight);
                    return true;
                }
                WidgetKey::Char('c') | WidgetKey::Char('C') => {
                    self.set_preset(self.preset.with_cvd_safe(!self.preset.cvd_safe()));
                    return true;
                }
                WidgetKey::Char('s') | WidgetKey::Char('S') => {
                    return self.toggle_safety();
                }
                _ => {}
            }
        }

        match self.focused {
            ID_PRESET_TABS => {
                let act = self.preset_tabs.handle_event(event);
                if matches!(act, WidgetAction::Activated { .. } | WidgetAction::Redraw)
                    && let Some(idx) = self.preset_tabs.active_index()
                {
                    let next = GalleryPreset::from_index(idx);
                    if next != self.preset {
                        self.set_preset(next);
                    }
                    return true;
                }
                false
            }
            ID_CVD_TOGGLE => {
                let before = self.cvd_toggle.is_checked();
                let act = self.cvd_toggle.handle_event(event);
                if self.cvd_toggle.is_checked() != before {
                    self.set_preset(self.preset.with_cvd_safe(self.cvd_toggle.is_checked()));
                    return true;
                }
                !matches!(act, WidgetAction::None)
            }
            ID_ACTION_BAR => match self.action_bar.handle_event(event) {
                WidgetAction::Activated { item_index, .. } => self.run_action(item_index),
                WidgetAction::Redraw => true,
                _ => false,
            },
            ID_TEXT_FIELD => !matches!(self.text_field.handle_event(event), WidgetAction::None),
            ID_SLIDER => {
                let before = self.slider.high();
                let act = self.slider.handle_event(event);
                if self.slider.high() != before {
                    self.sync_progress_from_slider();
                    return true;
                }
                !matches!(act, WidgetAction::None)
            }
            ID_MOTION_TOGGLE => {
                !matches!(self.motion_toggle.handle_event(event), WidgetAction::None)
            }
            ID_THEME_PICKER => {
                let before_cvd = self.theme_picker.cvd_safe();
                let act = self.theme_picker.handle_event(event);
                if self.theme_picker.cvd_safe() != before_cvd {
                    let cvd = self.theme_picker.cvd_safe();
                    self.cvd_toggle.set_checked(cvd);
                    self.safety_capsule = make_safety_capsule(cvd, self.safety_minimized);
                    return true;
                }
                !matches!(act, WidgetAction::None)
            }
            ID_PLAN_CHECKLIST => match key {
                WidgetKey::Up => {
                    self.plan_checklist.move_up();
                    true
                }
                WidgetKey::Down => {
                    self.plan_checklist.move_down();
                    true
                }
                WidgetKey::Char(' ') | WidgetKey::Enter => {
                    let _ = self.plan_checklist.toggle_cursor();
                    true
                }
                _ => false,
            },
            _ => false,
        }
    }

    /// Dispatches one normalized widget event and reports whether a redraw is needed.
    pub fn handle_event(&mut self, event: &WidgetEvent) -> bool {
        match event {
            WidgetEvent::FocusChanged { focused: Some(id) } => self.set_focus(*id),
            WidgetEvent::FocusChanged { focused: None } => false,
            WidgetEvent::PointerDown {
                x,
                y,
                button: PointerButton::Primary,
                ..
            } => self.handle_pointer_down(*x, *y),
            WidgetEvent::Key { .. } => self.handle_key(event),
            _ => false,
        }
    }

    /// Paints the complete multi-widget gallery frame with Band 2 safety sealing.
    pub fn paint(&self, width: u32, height: u32) -> Result<GalleryFrame, String> {
        let layout = Self::layout(width, height);
        let tokens = self.preset.tokens();
        let active_theme = self.theme_picker.selected_theme();
        let render = RenderContext::new(
            active_theme,
            SurfaceProfile::Desktop,
            self.preset.cvd_safe(),
            0,
        );
        let mut band2_overlays = OverlayDispatcher::new();
        if !self.safety_capsule.is_minimized() {
            band2_overlays
                .push_safety_modal(
                    OverlayEntry {
                        id: ID_SAFETY_CAPSULE.0,
                        layer: OverlayLayer::SafetyModal,
                        title: "Safety Capsule".to_owned(),
                        bounds: layout.safety_capsule,
                        traps_focus: true,
                    },
                    SafetyModalMeta {
                        summary: "Band 2 seal active. Press S to toggle beacon.".to_owned(),
                        risk_tier_code: RiskTier::High as u8,
                        cvd_safe: self.preset.cvd_safe(),
                    },
                )
                .map_err(|e| format!("safety overlay push failed: {e}"))?;
        }

        let mut list = SrxDisplayList::new();
        let mut glyph_buf = String::new();
        let mut shaped = Vec::new();
        let mut paint_hits = HitMap::new();
        let mut aria = AriaMirrorBuilder::new();
        aria.set_safety_modal_active(band2_overlays.has_active_unminimized_safety_modal());

        {
            let mut ctx = PaintContext::new(
                &mut list,
                &mut glyph_buf,
                &mut shaped,
                &mut paint_hits,
                Some(&mut aria),
                &render,
            );
            ctx.push_chrome_op(DisplayOp::FillRect {
                rect: Rect::new(0, 0, width, height),
                color_argb: tokens.bg_canvas,
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            })
            .map_err(|e| format!("canvas fill failed: {e}"))?;

            for panel in [
                layout.header_panel,
                layout.controls_panel,
                layout.composites_panel,
            ] {
                ctx.push_chrome_op(DisplayOp::FillRect {
                    rect: panel,
                    color_argb: tokens.bg_elevated,
                    radius_px: PRANGRI_METRICS.radius_md_px,
                    border_width_px: PRANGRI_METRICS.border_hairline_px,
                    border_argb: tokens.border_default,
                })
                .map_err(|e| format!("panel fill failed: {e}"))?;
            }

            self.preset_tabs
                .paint(&mut ctx, layout.preset_tabs)
                .map_err(|e| format!("preset tabs paint failed: {e}"))?;
            self.cvd_toggle
                .paint(&mut ctx, layout.cvd_toggle)
                .map_err(|e| format!("cvd toggle paint failed: {e}"))?;
            self.action_bar
                .paint(&mut ctx, layout.action_bar)
                .map_err(|e| format!("action bar paint failed: {e}"))?;
            self.text_field
                .paint(&mut ctx, layout.text_field)
                .map_err(|e| format!("text field paint failed: {e}"))?;
            self.slider
                .paint(&mut ctx, layout.slider)
                .map_err(|e| format!("slider paint failed: {e}"))?;
            self.progress
                .paint(&mut ctx, layout.progress)
                .map_err(|e| format!("progress paint failed: {e}"))?;
            self.motion_toggle
                .paint(&mut ctx, layout.motion_toggle)
                .map_err(|e| format!("motion toggle paint failed: {e}"))?;
            self.theme_picker
                .paint(&mut ctx, layout.theme_picker)
                .map_err(|e| format!("theme picker paint failed: {e}"))?;
            let _ = self
                .plan_checklist
                .paint_with_context(layout.plan_checklist, &mut ctx)
                .map_err(|e| format!("plan checklist paint failed: {e}"))?;

            let token = ctx
                .begin_band2_pass(&band2_overlays)
                .map_err(|e| format!("band 2 token failed: {e}"))?;
            if !self.safety_capsule.is_minimized() {
                let _ = self
                    .safety_capsule
                    .paint_with_context(layout.safety_capsule, &token, &mut ctx)
                    .map_err(|e| format!("safety capsule paint failed: {e}"))?;
            }
            ctx.finalize()
                .map_err(|e| format!("display list finalize failed: {e}"))?;
        }

        let mut hit_map = HitMap::new();
        for (id, rect) in self.hit_rects(width, height) {
            let _ = hit_map.push(id, RenderBand::Chrome, rect);
        }
        if !self.safety_capsule.is_minimized() {
            let _ = hit_map.push(
                ID_SAFETY_CAPSULE,
                RenderBand::Overlay,
                layout.safety_capsule,
            );
        }
        let overlays = if self.safety_locked {
            band2_overlays
        } else {
            OverlayDispatcher::new()
        };
        Ok(GalleryFrame {
            list,
            hit_map,
            overlays,
            aria: aria.finish(),
            layout,
        })
    }

    /// Updates cached dimensions used for pointer hit-testing and paints the frame.
    pub fn paint_for_window(&mut self, width: u32, height: u32) -> Result<GalleryFrame, String> {
        self.last_width = width;
        self.last_height = height;
        self.paint(width, height)
    }

    /// Exercises all four presets through a headless `DesktopHost` and returns distinct digests.
    pub fn smoke_all_presets(initial: GalleryPreset) -> Result<(u64, BTreeSet<u64>), String> {
        let (w, h) = (GALLERY_DEFAULT_WIDTH, GALLERY_DEFAULT_HEIGHT);
        let mut target = vec![0u32; (w as usize) * (h as usize)];
        let damage = [Rect::new(0, 0, w, h)];
        let mut digests = BTreeSet::new();
        let mut active_digest = 0u64;

        for preset in GalleryPreset::ALL {
            let mut gallery = Self::new(preset);
            let frame = gallery.paint_for_window(w, h)?;
            if !frame.list.is_safety_sealed() {
                return Err(format!(
                    "gallery preset {} failed Band 2 seal",
                    preset.slug()
                ));
            }
            let mut host = DesktopHost::new(w, h, preset.tokens().bg_canvas, "pn-gallery")
                .map_err(|e| e.to_string())?;
            let _ = host
                .submit_and_blit(&frame.list, &damage, &mut target)
                .map_err(|e| e.to_string())?;
            let digest = host.frame_fnv1a64();
            if digest == 0 {
                return Err(format!(
                    "gallery preset {} produced zero digest",
                    preset.slug()
                ));
            }
            if preset == initial {
                active_digest = digest;
            }
            digests.insert(digest);
        }

        if digests.len() != GalleryPreset::ALL.len() {
            return Err(format!(
                "expected {} distinct preset digests, got {}",
                GalleryPreset::ALL.len(),
                digests.len()
            ));
        }

        // Confirm interactive event wiring updates theme, slider, progress, text, and safety.
        let mut gallery = Self::new(initial);
        let mods = pn_core::KeyModifiers::none();
        let _ = gallery.handle_event(&WidgetEvent::Key {
            key: WidgetKey::Char('s'),
            modifiers: mods,
            now_ms: 1,
        });
        if !gallery.safety_minimized() {
            return Err("gallery safety capsule did not minimize on 's'".to_owned());
        }
        let _ = gallery.handle_event(&WidgetEvent::FocusChanged {
            focused: Some(ID_SLIDER),
        });
        let _ = gallery.handle_event(&WidgetEvent::Key {
            key: WidgetKey::Right,
            modifiers: mods,
            now_ms: 2,
        });
        if gallery.progress_bps() != 8_000 {
            return Err(format!(
                "gallery slider did not sync progress (expected 8000, got {})",
                gallery.progress_bps()
            ));
        }
        Ok((active_digest, digests))
    }
}

#[cfg(test)]
#[path = "gallery_tests.rs"]
mod tests;
