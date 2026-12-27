//! Semantic `StranglerSeam` host (`SbcHost`), deterministic PPM export, and FNV-1a digest.

use core::fmt;

use crate::abi::{DamageRect, PlaneCaps, RiskTier, SbcFormat, WorkspaceKind};
use crate::blitter::{BlitError, PixelColor};
use crate::color::{C8Palette, pack_rgb565, unpack_rgb565};
use crate::display::{DisplaySurface, HeadlessDisplay};
use crate::grid::Cell;
use crate::input::{
    FocusRing, InputError, KeyEvent, is_disallowed_invisible_or_bidi, sanitize_paste_bytes,
};
use crate::scene::{FrameStats, PaneId, SbcScene};
use crate::theme::{SLOT_FG_PRIMARY, SbcThemeId, argb_to_rgb, build_theme_palette};

fn bound_pane_lines(lines: &[String]) -> Vec<String> {
    lines
        .iter()
        .take(SbcHost::MAX_EDITOR_LINES)
        .map(|line| line.chars().take(SbcHost::MAX_LINE_CHARS).collect())
        .collect()
}

const FNV1A_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV1A_PRIME: u64 = 0x0000_0100_0000_01b3;

/// Errors emitted by [`SbcHost::dispatch`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SbcHostError {
    /// Framebuffer or scene error.
    Blit(BlitError),
    /// Hostile-input validation error.
    Input(InputError),
}

impl From<BlitError> for SbcHostError {
    fn from(err: BlitError) -> Self {
        Self::Blit(err)
    }
}

impl From<InputError> for SbcHostError {
    fn from(err: InputError) -> Self {
        Self::Input(err)
    }
}

impl fmt::Display for SbcHostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Blit(err) => fmt::Display::fmt(err, f),
            Self::Input(err) => fmt::Display::fmt(err, f),
        }
    }
}

impl core::error::Error for SbcHostError {}

/// Backend-neutral semantic state projected into [`SbcHost`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SbcViewModel {
    pub rail: Vec<String>,
    pub editor: Vec<String>,
    pub diff: Vec<String>,
    pub terminal: Vec<String>,
    pub workspace: WorkspaceKind,
    pub risk_tier: RiskTier,
    pub theme: SbcThemeId,
    pub cvd_safe: bool,
    pub focused: PaneId,
}

impl SbcViewModel {
    /// Returns a deterministic four-pane sample workspace for tests and `render-ppm`.
    #[must_use]
    pub fn sample_ide(theme: SbcThemeId, cvd_safe: bool) -> Self {
        Self {
            rail: vec![
                "EXPLORER".to_owned(),
                "crates/pn-sbc/".to_owned(),
                "  src/abi.rs".to_owned(),
                "  src/blitter.rs".to_owned(),
                "  src/color.rs".to_owned(),
                "  src/display.rs".to_owned(),
                "  src/font.rs".to_owned(),
                "  src/grid.rs".to_owned(),
                "  src/input.rs".to_owned(),
                "  src/scene.rs".to_owned(),
                "  src/seam.rs".to_owned(),
                "  src/theme.rs".to_owned(),
            ],
            editor: vec![
                "//! Prangri StranglerSeam sample buffer".to_owned(),
                "pub fn render_frame() -> u32 {".to_owned(),
                "    0 // tickless dormant idle (0 Hz)".to_owned(),
                "}".to_owned(),
            ],
            diff: vec![
                "--- a/src/seam.rs".to_owned(),
                "+++ b/src/seam.rs".to_owned(),
                "@@ -1,2 +1,4 @@".to_owned(),
                "+// G13/G14 verified pure-Rust host".to_owned(),
            ],
            terminal: vec![
                "$ srx-sbc audit-themes".to_owned(),
                "OK states=44 min_fg=16.09 min_capsule=11.59".to_owned(),
                "$ srx-sbc workloads".to_owned(),
                "OK w1_idle=0 w2_repaints=500 w4_frames=1000".to_owned(),
            ],
            workspace: WorkspaceKind::IdeFull,
            risk_tier: RiskTier::Low,
            theme,
            cvd_safe,
            focused: PaneId::Editor,
        }
    }
}

/// Semantic user or runtime intent accepted by [`SbcHost::dispatch`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SbcIntent {
    Key(KeyEvent),
    Paste(Vec<u8>),
    FocusNext,
    FocusPrev,
    FocusPane(PaneId),
    MorphWorkspace(WorkspaceKind),
    SetRiskTier(RiskTier),
    SetTheme(SbcThemeId),
    ToggleCvdSafe,
    Resize { width: u32, height: u32 },
}

/// Tickless `StranglerSeam` host bridging semantic models to [`HeadlessDisplay`].
#[derive(Clone, Debug)]
pub struct SbcHost {
    display: HeadlessDisplay,
    scene: SbcScene,
    palette: C8Palette,
    focus: FocusRing,
    theme: SbcThemeId,
    workspace: WorkspaceKind,
    risk_tier: RiskTier,
    cvd_safe: bool,
    caps: PlaneCaps,
    pending_sync_frames: u8,
    editor_lines: Vec<String>,
    pane_lines: [Vec<String>; 4],
}

impl SbcHost {
    /// Maximum editor lines retained by [`SbcHost`] to bound `512 MiB` SBC heap growth.
    pub const MAX_EDITOR_LINES: usize = 256;

    /// Maximum Unicode scalar characters retained per editor line.
    pub const MAX_LINE_CHARS: usize = 512;

    /// Creates a new double-buffered `StranglerSeam` host primed for two initial sync frames.
    pub fn new(
        width: u32,
        height: u32,
        caps: PlaneCaps,
        theme: SbcThemeId,
        workspace: WorkspaceKind,
        risk_tier: RiskTier,
        cvd_safe: bool,
    ) -> Result<Self, BlitError> {
        let display = HeadlessDisplay::new(width, height, caps)?;
        let palette = build_theme_palette(theme);
        let (fg, bg) = format_fg_bg(display.format(), &palette);
        let scene = SbcScene::new(width, height, workspace, risk_tier, cvd_safe, fg, bg)?;
        let focus = FocusRing::from_scene(&scene);
        Ok(Self {
            display,
            scene,
            palette,
            focus,
            theme,
            workspace,
            risk_tier,
            cvd_safe,
            caps,
            pending_sync_frames: 2,
            editor_lines: Vec::new(),
            pane_lines: [Vec::new(), Vec::new(), Vec::new(), Vec::new()],
        })
    }

    /// Borrows the underlying headless display driver.
    #[must_use]
    pub const fn display(&self) -> &HeadlessDisplay {
        &self.display
    }

    /// Borrows the retained multi-pane scene.
    #[must_use]
    pub const fn scene(&self) -> &SbcScene {
        &self.scene
    }

    /// Borrows the active `C8` hardware palette.
    #[must_use]
    pub const fn palette(&self) -> &C8Palette {
        &self.palette
    }

    /// Borrows the active pane focus ring.
    #[must_use]
    pub const fn focus(&self) -> &FocusRing {
        &self.focus
    }

    /// Returns the active theme identifier.
    #[must_use]
    pub const fn theme(&self) -> SbcThemeId {
        self.theme
    }

    /// Returns the active workspace layout kind.
    #[must_use]
    pub const fn workspace(&self) -> WorkspaceKind {
        self.workspace
    }

    /// Returns the active Safety Capsule risk tier.
    #[must_use]
    pub const fn risk_tier(&self) -> RiskTier {
        self.risk_tier
    }

    /// Reports whether color-vision deficiency (`CVD`) mode is active.
    #[must_use]
    pub const fn cvd_safe(&self) -> bool {
        self.cvd_safe
    }

    /// Returns the count of pending swapchain synchronization frames (`0` means dormant idle).
    #[must_use]
    pub const fn pending_sync_frames(&self) -> u8 {
        self.pending_sync_frames
    }

    /// Applies a semantic [`SbcViewModel`], scheduling two ping-pong sync frames on any change.
    pub fn apply_view_model(&mut self, vm: &SbcViewModel) -> Result<bool, BlitError> {
        let mut changed = false;
        let theme_changed = vm.theme != self.theme;
        let workspace_changed = vm.workspace != self.workspace;
        let risk_changed = vm.risk_tier != self.risk_tier;
        let cvd_changed = vm.cvd_safe != self.cvd_safe;

        let next_palette = if theme_changed {
            build_theme_palette(vm.theme)
        } else {
            self.palette.clone()
        };
        let (fg, bg) = format_fg_bg(self.display.format(), &next_palette);
        let needs_rebuild =
            workspace_changed || (theme_changed && self.display.format() != SbcFormat::C8);
        let rebuilt_scene = if needs_rebuild {
            let spec = self.display.spec();
            Some(SbcScene::new(
                spec.width,
                spec.height,
                vm.workspace,
                vm.risk_tier,
                vm.cvd_safe,
                fg,
                bg,
            )?)
        } else {
            None
        };

        if theme_changed {
            self.theme = vm.theme;
            self.palette = next_palette;
            changed = true;
        }
        if workspace_changed {
            self.workspace = vm.workspace;
            changed = true;
        }
        if risk_changed {
            self.risk_tier = vm.risk_tier;
            changed = true;
        }
        if cvd_changed {
            self.cvd_safe = vm.cvd_safe;
            changed = true;
        }

        if let Some(next_scene) = rebuilt_scene {
            self.scene = next_scene;
            self.focus = FocusRing::from_scene(&self.scene);
        } else if risk_changed || cvd_changed || theme_changed {
            self.scene.set_safety_badge(self.risk_tier, self.cvd_safe);
        }

        self.pane_lines[PaneId::Rail as usize] = bound_pane_lines(&vm.rail);
        self.pane_lines[PaneId::Editor as usize] = bound_pane_lines(&vm.editor);
        self.pane_lines[PaneId::Diff as usize] = bound_pane_lines(&vm.diff);
        self.pane_lines[PaneId::Terminal as usize] = bound_pane_lines(&vm.terminal);
        self.editor_lines
            .clone_from(&self.pane_lines[PaneId::Editor as usize]);

        for pane_id in [PaneId::Rail, PaneId::Editor, PaneId::Diff, PaneId::Terminal] {
            let painted = write_pane_lines(
                &mut self.scene,
                pane_id,
                &self.pane_lines[pane_id as usize],
                fg,
                bg,
            )?;
            if painted {
                changed = true;
            }
        }

        if self.focus.focus(vm.focused) {
            // Focusing does not repaint cells unless other state changed.
        }
        if changed {
            self.pending_sync_frames = 2;
        }
        Ok(changed)
    }

    /// Dispatches one semantic [`SbcIntent`], failing closed on hostile paste payloads or bad sizes.
    pub fn dispatch(&mut self, intent: SbcIntent) -> Result<bool, SbcHostError> {
        match intent {
            SbcIntent::Paste(raw) => {
                let text = sanitize_paste_bytes(&raw)?;
                self.append_editor_text(&text);
                let (fg, bg) = format_fg_bg(self.display.format(), &self.palette);
                self.pane_lines[PaneId::Editor as usize].clone_from(&self.editor_lines);
                let _ =
                    write_pane_lines(&mut self.scene, PaneId::Editor, &self.editor_lines, fg, bg)?;
                self.pending_sync_frames = 2;
                Ok(true)
            }
            SbcIntent::Key(ev) => self.handle_key(ev),
            SbcIntent::FocusNext => Ok(self.focus.next().is_some()),
            SbcIntent::FocusPrev => Ok(self.focus.prev().is_some()),
            SbcIntent::FocusPane(id) => Ok(self.focus.focus(id)),
            SbcIntent::MorphWorkspace(ws) => {
                if ws == self.workspace {
                    return Ok(false);
                }
                let prev_workspace = self.workspace;
                self.workspace = ws;
                if let Err(err) = self.rebuild_scene_preserving_lines() {
                    self.workspace = prev_workspace;
                    return Err(err.into());
                }
                self.pending_sync_frames = 2;
                Ok(true)
            }
            SbcIntent::SetRiskTier(tier) => {
                if tier == self.risk_tier {
                    return Ok(false);
                }
                self.risk_tier = tier;
                self.scene.set_safety_badge(self.risk_tier, self.cvd_safe);
                self.pending_sync_frames = 2;
                Ok(true)
            }
            SbcIntent::SetTheme(theme) => {
                if theme == self.theme {
                    return Ok(false);
                }
                let prev_theme = self.theme;
                let prev_palette = self.palette.clone();
                self.theme = theme;
                self.palette = build_theme_palette(theme);
                if self.display.format() == SbcFormat::C8 {
                    self.scene.set_safety_badge(self.risk_tier, self.cvd_safe);
                } else if let Err(err) = self.rebuild_scene_preserving_lines() {
                    self.theme = prev_theme;
                    self.palette = prev_palette;
                    return Err(err.into());
                }
                self.pending_sync_frames = 2;
                Ok(true)
            }
            SbcIntent::ToggleCvdSafe => {
                self.cvd_safe = !self.cvd_safe;
                self.scene.set_safety_badge(self.risk_tier, self.cvd_safe);
                self.pending_sync_frames = 2;
                Ok(true)
            }
            SbcIntent::Resize { width, height } => {
                let prev_focus = self.focus.active();
                let new_display = HeadlessDisplay::new(width, height, self.caps)?;
                let (fg, bg) = format_fg_bg(new_display.format(), &self.palette);
                let mut new_scene = SbcScene::new(
                    width,
                    height,
                    self.workspace,
                    self.risk_tier,
                    self.cvd_safe,
                    fg,
                    bg,
                )?;
                paint_pane_lines_into(&mut new_scene, &self.pane_lines, fg, bg)?;
                let mut new_focus = FocusRing::from_scene(&new_scene);
                if let Some(id) = prev_focus {
                    let _ = new_focus.focus(id);
                }
                self.display = new_display;
                self.scene = new_scene;
                self.focus = new_focus;
                self.pending_sync_frames = 2;
                Ok(true)
            }
        }
    }

    /// Presents one frame if synchronization is pending; otherwise returns `Ok(None)` at `0 Hz`.
    pub fn render_if_dirty(&mut self) -> Result<Option<(Vec<DamageRect>, FrameStats)>, BlitError> {
        if self.pending_sync_frames == 0 {
            return Ok(None);
        }
        let result = self
            .display
            .render_and_present(&mut self.scene, &self.palette)?;
        self.pending_sync_frames = self.pending_sync_frames.saturating_sub(1);
        Ok(Some(result))
    }

    /// Flushes all pending ping-pong synchronization frames (at most two) until dormant idle.
    pub fn flush_to_idle(&mut self) -> Result<u32, BlitError> {
        let mut count = 0u32;
        while self.render_if_dirty()?.is_some() {
            count = count.saturating_add(1);
        }
        Ok(count)
    }

    /// Encodes the scanned-out front buffer into a deterministic binary `P6` PPM image.
    #[must_use]
    pub fn encode_front_ppm(&self) -> Vec<u8> {
        let spec = self.display.spec();
        let w = spec.width as usize;
        let h = spec.height as usize;
        let stride = spec.stride_bytes as usize;
        let header = format!("P6\n{} {}\n255\n", spec.width, spec.height);
        let mut out = Vec::with_capacity(header.len().saturating_add(w * h * 3));
        out.extend_from_slice(header.as_bytes());

        let front = self.display.framebuffer().front_bytes();
        let format = self.display.format();
        for y in 0..h {
            let row_start = y.saturating_mul(stride);
            for x in 0..w {
                let (r, g, b) = match format {
                    SbcFormat::C8 => {
                        let idx = front.get(row_start + x).copied().unwrap_or(0);
                        let argb = self.palette.get(idx).unwrap_or(0xFF00_0000);
                        argb_to_rgb(argb)
                    }
                    SbcFormat::Rgb565 | SbcFormat::Unknown => {
                        let off = row_start + x * 2;
                        let lo = front.get(off).copied().unwrap_or(0);
                        let hi = front.get(off + 1).copied().unwrap_or(0);
                        unpack_rgb565(u16::from_le_bytes([lo, hi]))
                    }
                };
                out.push(r);
                out.push(g);
                out.push(b);
            }
        }
        out
    }

    /// Computes a deterministic 64-bit FNV-1a digest over [`Self::encode_front_ppm`].
    #[must_use]
    pub fn front_fnv1a64(&self) -> u64 {
        let ppm = self.encode_front_ppm();
        let mut hash = FNV1A_OFFSET_BASIS;
        for byte in ppm {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(FNV1A_PRIME);
        }
        hash
    }

    fn handle_key(&mut self, ev: KeyEvent) -> Result<bool, SbcHostError> {
        match ev {
            KeyEvent::Tab => Ok(self.focus.next().is_some()),
            KeyEvent::BackTab => Ok(self.focus.prev().is_some()),
            KeyEvent::Char(ch) if !ch.is_control() && !is_disallowed_invisible_or_bidi(ch) => {
                if let Some(last) = self.editor_lines.last_mut() {
                    if last.chars().count() >= Self::MAX_LINE_CHARS {
                        return Ok(false);
                    }
                    last.push(ch);
                } else {
                    let mut line = String::new();
                    line.push(ch);
                    self.editor_lines.push(line);
                }
                self.sync_editor_pane()?;
                Ok(true)
            }
            KeyEvent::Enter => {
                if self.editor_lines.len() >= Self::MAX_EDITOR_LINES {
                    return Ok(false);
                }
                self.editor_lines.push(String::new());
                self.sync_editor_pane()?;
                Ok(true)
            }
            KeyEvent::Backspace => {
                let mutated = if let Some(last) = self.editor_lines.last_mut() {
                    if last.pop().is_some() {
                        true
                    } else if self.editor_lines.len() > 1 {
                        let _ = self.editor_lines.pop();
                        true
                    } else {
                        false
                    }
                } else {
                    false
                };
                if mutated {
                    self.sync_editor_pane()?;
                }
                Ok(mutated)
            }
            _ => Ok(false),
        }
    }

    fn append_editor_text(&mut self, sanitized: &str) {
        for (idx, part) in sanitized.split('\n').enumerate() {
            if idx > 0 {
                if self.editor_lines.len() >= Self::MAX_EDITOR_LINES {
                    break;
                }
                self.editor_lines.push(String::new());
            }
            if self.editor_lines.is_empty() {
                self.editor_lines.push(String::new());
            }
            if let Some(last) = self.editor_lines.last_mut() {
                let remaining = Self::MAX_LINE_CHARS.saturating_sub(last.chars().count());
                last.extend(part.chars().take(remaining));
            }
        }
    }

    fn sync_editor_pane(&mut self) -> Result<(), BlitError> {
        let (fg, bg) = format_fg_bg(self.display.format(), &self.palette);
        self.pane_lines[PaneId::Editor as usize].clone_from(&self.editor_lines);
        let _ = write_pane_lines(&mut self.scene, PaneId::Editor, &self.editor_lines, fg, bg)?;
        self.pending_sync_frames = 2;
        Ok(())
    }

    fn rebuild_scene_preserving_lines(&mut self) -> Result<(), BlitError> {
        let spec = self.display.spec();
        let (fg, bg) = format_fg_bg(self.display.format(), &self.palette);
        let prev_focus = self.focus.active();
        self.scene = SbcScene::new(
            spec.width,
            spec.height,
            self.workspace,
            self.risk_tier,
            self.cvd_safe,
            fg,
            bg,
        )?;
        self.focus = FocusRing::from_scene(&self.scene);
        if let Some(id) = prev_focus {
            let _ = self.focus.focus(id);
        }
        self.repaint_all_cached_lines()
    }

    fn repaint_all_cached_lines(&mut self) -> Result<(), BlitError> {
        let (fg, bg) = format_fg_bg(self.display.format(), &self.palette);
        paint_pane_lines_into(&mut self.scene, &self.pane_lines, fg, bg)
    }
}

fn paint_pane_lines_into(
    scene: &mut SbcScene,
    pane_lines: &[Vec<String>; 4],
    fg: PixelColor,
    bg: PixelColor,
) -> Result<(), BlitError> {
    for pane_id in [PaneId::Rail, PaneId::Editor, PaneId::Diff, PaneId::Terminal] {
        let _ = write_pane_lines(scene, pane_id, &pane_lines[pane_id as usize], fg, bg)?;
    }
    Ok(())
}

fn format_fg_bg(format: SbcFormat, palette: &C8Palette) -> (PixelColor, PixelColor) {
    match format {
        SbcFormat::C8 => (PixelColor::Indexed(SLOT_FG_PRIMARY), PixelColor::Indexed(0)),
        SbcFormat::Rgb565 | SbcFormat::Unknown => {
            let fg_argb = palette.get(SLOT_FG_PRIMARY).unwrap_or(0xFFEB_EDF0);
            let bg_argb = palette.get(0).unwrap_or(0xFF10_1418);
            let (fr, fg, fb) = argb_to_rgb(fg_argb);
            let (br, bg, bb) = argb_to_rgb(bg_argb);
            (
                PixelColor::Rgb565(pack_rgb565(fr, fg, fb)),
                PixelColor::Rgb565(pack_rgb565(br, bg, bb)),
            )
        }
    }
}

fn write_pane_lines(
    scene: &mut SbcScene,
    pane_id: PaneId,
    lines: &[String],
    fg: PixelColor,
    bg: PixelColor,
) -> Result<bool, BlitError> {
    let Some(grid) = scene.pane_mut(pane_id) else {
        return Ok(false);
    };
    let rows = grid.rows();
    let cols = grid.cols();
    let mut changed = false;
    for r in 0..rows {
        let text = lines.get(r as usize).map_or("", String::as_str);
        let mut chars = text.chars();
        for c in 0..cols {
            let ch = chars.next().unwrap_or(' ');
            let safe_ch = if ch.is_control() || is_disallowed_invisible_or_bidi(ch) {
                ' '
            } else {
                ch
            };
            if grid.set_cell(c, r, Cell::new(safe_ch, fg, bg))? {
                changed = true;
            }
        }
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handle_key_and_view_model_block_bidi_and_invisible_characters() -> Result<(), SbcHostError> {
        let mut host = SbcHost::new(
            320,
            160,
            PlaneCaps::new(true, true),
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )?;
        assert!(!host.dispatch(SbcIntent::Key(KeyEvent::Char('\u{202E}')))?);
        assert!(!host.dispatch(SbcIntent::Key(KeyEvent::Char('\u{200B}')))?);
        assert!(!host.dispatch(SbcIntent::Key(KeyEvent::Char('\u{E0041}')))?);
        assert!(host.dispatch(SbcIntent::Key(KeyEvent::Char('A')))?);

        let mut vm = SbcViewModel::sample_ide(SbcThemeId::PrangriDark, false);
        vm.editor = vec!["x\u{202E}y".to_owned()];
        host.apply_view_model(&vm)?;
        let editor = host.scene().pane(PaneId::Editor);
        assert_eq!(editor.and_then(|g| g.cell(1, 0)).map(|c| c.ch), Some(' '));
        Ok(())
    }

    #[test]
    fn resize_preserves_focus_and_rejects_invalid_size_atomically() -> Result<(), SbcHostError> {
        let mut host = SbcHost::new(
            1024,
            240,
            PlaneCaps::new(true, true),
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )?;
        assert!(host.dispatch(SbcIntent::FocusPane(PaneId::Terminal))?);
        assert_eq!(host.focus().active(), Some(PaneId::Terminal));
        assert!(host.dispatch(SbcIntent::Key(KeyEvent::Char('Z')))?);

        // Oversized resize (> 1080p cap) must fail closed without mutating host state.
        assert!(
            host.dispatch(SbcIntent::Resize {
                width: 4096,
                height: 2160,
            })
            .is_err()
        );
        assert_eq!(host.display().spec().width, 1024);
        assert_eq!(host.display().spec().height, 240);
        assert_eq!(host.focus().active(), Some(PaneId::Terminal));

        // Valid resize preserves focus and cached editor text.
        assert!(host.dispatch(SbcIntent::Resize {
            width: 1280,
            height: 360,
        })?);
        assert_eq!(host.display().spec().width, 1280);
        assert_eq!(host.focus().active(), Some(PaneId::Terminal));
        assert_eq!(
            host.scene()
                .pane(PaneId::Editor)
                .and_then(|g| g.cell(0, 0))
                .map(|c| c.ch),
            Some('Z')
        );
        Ok(())
    }

    #[test]
    fn editor_input_and_paste_enforce_line_and_char_caps() -> Result<(), SbcHostError> {
        let mut host = SbcHost::new(
            320,
            160,
            PlaneCaps::new(true, true),
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )?;
        let long_line = vec![b'x'; SbcHost::MAX_LINE_CHARS + 64];
        assert!(host.dispatch(SbcIntent::Paste(long_line))?);
        assert_eq!(host.editor_lines.len(), 1);
        assert_eq!(
            host.editor_lines[0].chars().count(),
            SbcHost::MAX_LINE_CHARS
        );
        assert!(!host.dispatch(SbcIntent::Key(KeyEvent::Char('y')))?);

        let mut many_lines = Vec::new();
        for _ in 0..(SbcHost::MAX_EDITOR_LINES + 20) {
            many_lines.extend_from_slice(b"a\n");
        }
        assert!(host.dispatch(SbcIntent::Paste(many_lines))?);
        assert_eq!(host.editor_lines.len(), SbcHost::MAX_EDITOR_LINES);
        assert!(!host.dispatch(SbcIntent::Key(KeyEvent::Enter))?);
        Ok(())
    }

    #[test]
    fn apply_view_model_bounds_lines_and_blocks_line_separators_and_fillers()
    -> Result<(), SbcHostError> {
        let mut host = SbcHost::new(
            320,
            160,
            PlaneCaps::new(true, true),
            SbcThemeId::PrangriDark,
            WorkspaceKind::IdeFull,
            RiskTier::Low,
            false,
        )?;
        for bad in ['\u{2028}', '\u{2029}', '\u{00AD}', '\u{3164}', '\u{FFA0}'] {
            assert!(
                !host.dispatch(SbcIntent::Key(KeyEvent::Char(bad)))?,
                "expected key rejection for U+{:04X}",
                bad as u32
            );
        }

        let long_line = "z".repeat(SbcHost::MAX_LINE_CHARS + 50);
        let mut vm = SbcViewModel::sample_ide(SbcThemeId::PrangriDark, false);
        vm.editor = vec![
            "a\u{2028}\u{2029}\u{00AD}\u{3164}\u{FFA0}b".to_owned(),
            long_line.clone(),
        ];
        vm.rail = (0..(SbcHost::MAX_EDITOR_LINES + 20))
            .map(|_| long_line.clone())
            .collect();
        vm.diff = vm.rail.clone();
        vm.terminal = vm.rail.clone();

        host.apply_view_model(&vm)?;
        assert_eq!(host.editor_lines.len(), 2);
        assert_eq!(
            host.editor_lines[1].chars().count(),
            SbcHost::MAX_LINE_CHARS
        );
        for pane in [PaneId::Rail, PaneId::Diff, PaneId::Terminal] {
            let lines = &host.pane_lines[pane as usize];
            assert_eq!(lines.len(), SbcHost::MAX_EDITOR_LINES);
            assert!(
                lines
                    .iter()
                    .all(|l| l.chars().count() == SbcHost::MAX_LINE_CHARS)
            );
        }
        let editor = host.scene().pane(PaneId::Editor);
        assert_eq!(editor.and_then(|g| g.cell(0, 0)).map(|c| c.ch), Some('a'));
        for col in 1..=5 {
            assert_eq!(
                editor.and_then(|g| g.cell(col, 0)).map(|c| c.ch),
                Some(' '),
                "expected space replacement at col {col}"
            );
        }
        assert_eq!(editor.and_then(|g| g.cell(6, 0)).map(|c| c.ch), Some('b'));
        Ok(())
    }
}
