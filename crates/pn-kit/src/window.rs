//! Optional desktop window wrapper (`--features window`) backed by `pn-desktop`.

#![forbid(unsafe_code)]

use std::collections::VecDeque;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use pn_core::theme::PRANGRI_DARK;
use pn_core::{
    DisplayOp, KeyModifiers, OverlayDispatcher, PointerButton, Rect, RenderBand, SrxDisplayList,
    WidgetEvent, WidgetId, WidgetKey, is_unsafe_ui_char, sanitize_bounded_ui_text,
};
#[cfg(feature = "scripted-input")]
pub use pn_desktop::inject::OsInputInjector;
use pn_desktop::{
    DesktopHost, FirstHourArtifact, FirstHourErrorClass, FirstHourInput, FirstHourReceipt, HitMap,
    LiveWindow,
};
pub use pn_desktop::{FirstHourInputEvent, FirstHourInputSource, MAX_RECEIPT_INPUT_EVENTS};
use pn_sbc::SbcThemeId;
use pn_widgets::{PaintContext, RenderContext, SurfaceProfile, TextField};

use crate::button_bar::ButtonBar;
use crate::handles::KitError;

/// First-hour local receipt schema identifier (`design/usability.md`).
pub const FIRST_HOUR_RECEIPT_SCHEMA: &str = "pn.first-hour.v1";

/// Maximum queued events retained inside [`PnWindow`].
pub const MAX_WINDOW_EVENTS: usize = 256;

/// Maximum UTF-8 byte length retained for one sanitized [`PnWindow`] title.
pub const MAX_WINDOW_TITLE_BYTES: usize = 256;

const FNV1A_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV1A_PRIME: u64 = 0x0000_0100_0000_01b3;

static RECEIPT_TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[cfg(unix)]
const fn unix_o_nofollow() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios"
    ))]
    {
        0x0100
    }
    #[cfg(all(
        target_os = "linux",
        any(
            target_arch = "aarch64",
            target_arch = "arm",
            target_arch = "powerpc",
            target_arch = "powerpc64"
        )
    ))]
    {
        0o100000
    }
    #[cfg(all(
        target_os = "linux",
        not(any(
            target_arch = "aarch64",
            target_arch = "arm",
            target_arch = "powerpc",
            target_arch = "powerpc64"
        ))
    ))]
    {
        0x2_0000
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios",
        target_os = "linux"
    )))]
    {
        0
    }
}

#[cfg(unix)]
const fn unix_o_nonblock() -> i32 {
    #[cfg(miri)]
    {
        0
    }
    #[cfg(all(
        not(miri),
        any(
            target_os = "macos",
            target_os = "freebsd",
            target_os = "openbsd",
            target_os = "netbsd",
            target_os = "ios"
        )
    ))]
    {
        0x0004
    }
    #[cfg(all(
        not(miri),
        target_os = "linux",
        not(any(
            target_arch = "mips",
            target_arch = "mips64",
            target_arch = "sparc",
            target_arch = "sparc64"
        ))
    ))]
    {
        0x0800
    }
    #[cfg(all(
        not(miri),
        target_os = "linux",
        any(target_arch = "mips", target_arch = "mips64")
    ))]
    {
        0x0080
    }
    #[cfg(all(
        not(miri),
        target_os = "linux",
        any(target_arch = "sparc", target_arch = "sparc64")
    ))]
    {
        0x4000
    }
    #[cfg(all(
        not(miri),
        not(any(
            target_os = "macos",
            target_os = "freebsd",
            target_os = "openbsd",
            target_os = "netbsd",
            target_os = "ios",
            target_os = "linux"
        ))
    ))]
    {
        0
    }
}

fn is_symlink_or_reparse(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt as _;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        meta.file_type().is_symlink()
            || (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_symlink()
    }
}

fn reject_symlink_or_nonfile(path: &Path) -> Result<(), KitError> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if is_symlink_or_reparse(&meta) || !meta.file_type().is_file() {
                return Err(KitError::WindowFailed);
            }
            Ok(())
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(KitError::WindowFailed),
    }
}

fn is_system_root_symlink(path: &Path) -> bool {
    #[cfg(target_os = "macos")]
    {
        matches!(path.to_str(), Some("/var" | "/tmp" | "/etc"))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
        false
    }
}

fn reject_symlink_ancestors(dir: &Path) -> Result<(), KitError> {
    for ancestor in dir.ancestors() {
        if ancestor.as_os_str().is_empty()
            || ancestor.parent().is_none()
            || is_system_root_symlink(ancestor)
        {
            continue;
        }
        match fs::symlink_metadata(ancestor) {
            Ok(meta) => {
                if is_symlink_or_reparse(&meta) || !meta.file_type().is_dir() {
                    return Err(KitError::WindowFailed);
                }
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => {}
            Err(_) => return Err(KitError::WindowFailed),
        }
    }
    Ok(())
}

fn fnv1a_xrgb(pixels: &[u32]) -> u64 {
    let mut hash = FNV1A_OFFSET_BASIS;
    for px in pixels {
        for byte in px.to_le_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(FNV1A_PRIME);
        }
    }
    hash
}

fn write_regular_atomic(path: &Path, contents: &[u8]) -> Result<(), KitError> {
    let parent = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    reject_symlink_ancestors(parent)?;
    reject_symlink_or_nonfile(path)?;
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or(KitError::WindowFailed)?;
    let pid = std::process::id();
    let mut opened = None;
    for _ in 0..64u32 {
        let seq = RECEIPT_TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp_path = parent.join(format!(".{file_name}.{pid}.{seq}.tmp"));
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600)
                .custom_flags(unix_o_nofollow() | unix_o_nonblock());
        }
        match opts.open(&tmp_path) {
            Ok(file) => {
                opened = Some((tmp_path, file));
                break;
            }
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(_) => return Err(KitError::WindowFailed),
        }
    }
    let Some((tmp_path, mut file)) = opened else {
        return Err(KitError::WindowFailed);
    };
    let write_res = (|| -> io::Result<()> {
        if !file.metadata()?.file_type().is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "receipt temp file is not regular",
            ));
        }
        file.write_all(contents)?;
        file.sync_all()
    })();
    drop(file);
    if write_res.is_err() {
        let _ = fs::remove_file(&tmp_path);
        return Err(KitError::WindowFailed);
    }
    if reject_symlink_ancestors(parent).is_err() || reject_symlink_or_nonfile(path).is_err() {
        let _ = fs::remove_file(&tmp_path);
        return Err(KitError::WindowFailed);
    }
    if fs::rename(&tmp_path, path).is_err() {
        let _ = fs::remove_file(&tmp_path);
        return Err(KitError::WindowFailed);
    }
    Ok(())
}

/// Safe desktop window wrapper exported under `pn-kit --features window`.
pub struct PnWindow {
    host: DesktopHost,
    live: Option<LiveWindow>,
    title: String,
    events: VecDeque<WidgetEvent>,
    hit_map: HitMap,
    overlays: OverlayDispatcher,
    xrgb_buf: Vec<u32>,
    close_requested: bool,
    live_window_presented: bool,
    last_frame_digest: Option<u64>,
    input_events: Vec<FirstHourInputEvent>,
    input_failure: Option<String>,
}

impl PnWindow {
    fn sanitize_title(title: &str) -> String {
        let bounded = sanitize_bounded_ui_text(title, MAX_WINDOW_TITLE_BYTES);
        if bounded.trim().is_empty() {
            "Prangri".to_owned()
        } else {
            bounded
        }
    }

    /// Opens a CPU-backed headless desktop window state with sanitized title and bounded dimensions.
    pub fn open(title: &str, width: u32, height: u32) -> Result<Self, KitError> {
        let final_title = Self::sanitize_title(title);
        let host = DesktopHost::new(width, height, PRANGRI_DARK.bg_canvas, "pn-kit-window")
            .map_err(|_| KitError::InvalidSurface)?;
        let cap = (width as usize)
            .checked_mul(height as usize)
            .ok_or(KitError::InvalidSurface)?;
        Ok(Self {
            host,
            live: None,
            title: final_title,
            events: VecDeque::new(),
            hit_map: HitMap::new(),
            overlays: OverlayDispatcher::new(),
            xrgb_buf: vec![0u32; cap],
            close_requested: false,
            live_window_presented: false,
            last_frame_digest: None,
            input_events: Vec::new(),
            input_failure: None,
        })
    }

    /// Opens a real OS window backed by `pn_desktop::LiveWindow` (`winit` + `softbuffer`).
    pub fn open_live(title: &str, width: u32, height: u32) -> Result<Self, KitError> {
        let final_title = Self::sanitize_title(title);
        let host = DesktopHost::new(width, height, PRANGRI_DARK.bg_canvas, "pn-kit-window")
            .map_err(|_| KitError::InvalidSurface)?;
        let live =
            LiveWindow::open(&final_title, width, height).map_err(|_| KitError::WindowFailed)?;
        Ok(Self {
            host,
            live: Some(live),
            title: final_title,
            events: VecDeque::new(),
            hit_map: HitMap::new(),
            overlays: OverlayDispatcher::new(),
            xrgb_buf: Vec::new(),
            close_requested: false,
            live_window_presented: false,
            last_frame_digest: None,
            input_events: Vec::new(),
            input_failure: None,
        })
    }

    /// Returns the sanitized window title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Returns current `(width, height)` in pixels, using the live surface when open.
    #[must_use]
    pub fn dimensions(&self) -> (u32, u32) {
        match self.live.as_ref() {
            Some(live) => live.dimensions(),
            None => self.host.dimensions(),
        }
    }

    /// Returns the currently focused widget identifier, if any.
    #[must_use]
    pub const fn focused_widget(&self) -> Option<WidgetId> {
        self.host.focused_widget()
    }

    /// Returns the FNV-1a 64-bit digest of the most recently presented frame.
    #[must_use]
    pub const fn last_frame_digest(&self) -> Option<u64> {
        self.last_frame_digest
    }

    /// Registers a chrome-band hit-test rectangle for pointer click routing.
    pub fn register_hit_rect(&mut self, widget_id: WidgetId, bounds: Rect) -> bool {
        self.hit_map.push(widget_id, RenderBand::Chrome, bounds)
    }

    /// Clears all registered hit-test rectangles.
    pub fn clear_hit_rects(&mut self) {
        self.hit_map.clear();
    }

    fn push_event(&mut self, event: WidgetEvent) {
        if self.events.len() >= MAX_WINDOW_EVENTS {
            let _ = self.events.pop_front();
        }
        self.events.push_back(event);
    }

    /// Hit-tests `(x, y)`, queues `FocusChanged` when focus changes, then queues `PointerDown`.
    pub fn route_pointer_click(&mut self, x: i32, y: i32, button: PointerButton, now_ms: u64) {
        let dispatch =
            self.host
                .route_pointer_click(x, y, button, now_ms, &self.hit_map, &self.overlays);
        if let Some(focus_ev) = dispatch.focus_event {
            self.push_event(focus_ev);
        }
        self.record_input(&dispatch.pointer_down, FirstHourInputSource::Synthetic);
        self.push_event(dispatch.pointer_down);
    }

    fn record_input(&mut self, event: &WidgetEvent, source: FirstHourInputSource) {
        if self.input_events.len() >= MAX_RECEIPT_INPUT_EVENTS {
            return;
        }
        if let Some(recorded) = FirstHourInputEvent::from_widget_event(event, source) {
            self.input_events.push(recorded);
        }
    }

    /// Returns pointer and ASCII input events recorded for the first-hour receipt.
    #[must_use]
    pub fn input_events(&self) -> &[FirstHourInputEvent] {
        &self.input_events
    }

    /// Posts one real OS primary click at physical window pixel `(x, y)` (`scripted-input`).
    #[cfg(feature = "scripted-input")]
    pub fn inject_os_click(
        &mut self,
        injector: &mut pn_desktop::inject::OsInputInjector,
        x: i32,
        y: i32,
    ) -> Result<(), KitError> {
        let live = self.live.as_mut().ok_or(KitError::WindowFailed)?;
        live.inject_os_click(injector, x, y)
            .map_err(|_| KitError::WindowFailed)
    }

    /// Posts one real OS key press per printable ASCII character (`scripted-input`).
    #[cfg(feature = "scripted-input")]
    pub fn inject_os_ascii(
        &mut self,
        injector: &mut pn_desktop::inject::OsInputInjector,
        text: &str,
    ) -> Result<(), KitError> {
        let live = self.live.as_mut().ok_or(KitError::WindowFailed)?;
        live.inject_os_ascii(injector, text)
            .map_err(|_| KitError::WindowFailed)
    }

    /// Marks the session as fail-closed `input_unhandled` with a stable local `code`.
    pub fn record_input_failure(&mut self, code: &str) {
        self.input_failure = Some(code.to_owned());
    }

    fn input_milestone(&self) -> FirstHourInput {
        let mut milestone = FirstHourInput::None;
        for ev in &self.input_events {
            match ev {
                FirstHourInputEvent::Key { .. } => return FirstHourInput::Ascii,
                FirstHourInputEvent::Pointer { .. } => milestone = FirstHourInput::Pointer,
            }
        }
        milestone
    }

    /// Queues a sanitized ASCII key press and returns `false` for non-ASCII or unsafe scalars.
    pub fn push_ascii_key(&mut self, ch: char, modifiers: KeyModifiers, now_ms: u64) -> bool {
        if !ch.is_ascii() || is_unsafe_ui_char(ch) {
            return false;
        }
        let event = WidgetEvent::Key {
            key: WidgetKey::Char(ch),
            modifiers,
            now_ms,
        };
        self.record_input(&event, FirstHourInputSource::Synthetic);
        self.push_event(event);
        true
    }

    /// Pops the next queued [`WidgetEvent`], pumping the live OS window when open.
    pub fn poll(&mut self) -> Option<WidgetEvent> {
        if let Some(live) = self.live.as_mut() {
            if let Some(ev) = live.poll() {
                self.close_requested |= live.close_requested();
                self.record_input(&ev, FirstHourInputSource::Os);
                return Some(ev);
            }
            self.close_requested |= live.close_requested();
        }
        self.events.pop_front()
    }

    /// Paints one frame through `pn-desktop` and returns its FNV-1a 64-bit frame digest.
    pub fn present(&mut self, list: &SrxDisplayList) -> Result<u64, KitError> {
        if let Some(live) = self.live.as_mut() {
            let (w, h) = live.dimensions();
            let damage = [Rect::new(0, 0, w, h)];
            let digest = live
                .present(list, &damage, self.hit_map.clone(), self.overlays.clone())
                .map_err(|_| KitError::WindowFailed)?;
            self.live_window_presented = true;
            self.last_frame_digest = Some(digest);
            return Ok(digest);
        }
        let (w, h) = self.host.dimensions();
        let needed = (w as usize)
            .checked_mul(h as usize)
            .ok_or(KitError::InvalidSurface)?;
        if self.xrgb_buf.len() < needed {
            self.xrgb_buf.resize(needed, 0u32);
        }
        let damage = [Rect::new(0, 0, w, h)];
        self.host
            .submit_and_blit(list, &damage, &mut self.xrgb_buf[..needed])
            .map_err(|_| KitError::WindowFailed)?;
        let digest = fnv1a_xrgb(&self.xrgb_buf[..needed]);
        self.last_frame_digest = Some(digest);
        Ok(digest)
    }

    /// Returns the hello-world `(button_bar, text_field)` rectangles in window pixels.
    #[must_use]
    pub fn hello_layout(&self) -> (Rect, Rect) {
        let (w, _) = self.dimensions();
        let inner_w = w.saturating_sub(48).max(1);
        (
            Rect::new(24, 24, inner_w, 44),
            Rect::new(24, 84, inner_w, 40),
        )
    }

    /// Paints the hello-world [`ButtonBar`] and optional [`TextField`], then presents the frame.
    pub fn present_hello(
        &mut self,
        bar: &ButtonBar,
        field: Option<&TextField>,
    ) -> Result<u64, KitError> {
        let (w, h) = self.dimensions();
        let (bar_rect, field_rect) = self.hello_layout();

        let mut list = SrxDisplayList::new();
        let mut glyph_buf = String::new();
        let mut shaped_runs = Vec::new();
        let mut paint_hits = HitMap::new();
        let render = RenderContext::new(SbcThemeId::PrangriDark, SurfaceProfile::Desktop, true, 0);
        let mut ctx = PaintContext::new(
            &mut list,
            &mut glyph_buf,
            &mut shaped_runs,
            &mut paint_hits,
            None,
            &render,
        );
        ctx.push_chrome_op(DisplayOp::FillRect {
            rect: Rect::new(0, 0, w, h),
            color_argb: PRANGRI_DARK.bg_canvas,
            radius_px: 0,
            border_width_px: 0,
            border_argb: 0,
        })
        .map_err(|_| KitError::WindowFailed)?;
        bar.as_action_list()
            .paint(&mut ctx, bar_rect)
            .map_err(|_| KitError::WindowFailed)?;
        if let Some(tf) = field {
            tf.paint(&mut ctx, field_rect)
                .map_err(|_| KitError::WindowFailed)?;
        }
        ctx.finalize().map_err(|_| KitError::WindowFailed)?;

        self.hit_map.clear();
        let _ = self
            .hit_map
            .push(bar.widget_id(), RenderBand::Chrome, bar_rect);
        if let Some(tf) = field {
            let _ = self
                .hit_map
                .push(tf.widget_id(), RenderBand::Chrome, field_rect);
        }
        self.present(&list)
    }

    /// Reports whether close was requested on this window.
    #[must_use]
    pub fn close_requested(&self) -> bool {
        self.close_requested || self.live.as_ref().is_some_and(LiveWindow::close_requested)
    }

    /// Marks close as requested on this window.
    pub fn request_close(&mut self) {
        self.close_requested = true;
    }

    /// Launches the live `winit` + `softbuffer` + `accesskit_winit` event loop.
    pub fn run_live_loop(self) -> Result<(), KitError> {
        self.host
            .run_window_loop(&self.title)
            .map_err(|_| KitError::WindowFailed)
    }

    /// Writes a local `pn.first-hour.v1` JSON receipt, rejecting symlinks and headless `ok`.
    pub fn write_receipt(&self, path: &Path) -> Result<(), KitError> {
        let version = env!("CARGO_PKG_VERSION");
        let input = self.input_milestone();
        let receipt = match (
            self.live_window_presented,
            self.last_frame_digest,
            &self.input_failure,
        ) {
            (_, digest, Some(code)) => FirstHourReceipt::fail(
                version,
                FirstHourArtifact::PnKit,
                input,
                digest,
                FirstHourErrorClass::InputUnhandled,
                code.as_str(),
            ),
            (true, Some(digest), None) => {
                FirstHourReceipt::live_ok(version, FirstHourArtifact::PnKit, input, digest)
            }
            (_, digest, None) => FirstHourReceipt::fail(
                version,
                FirstHourArtifact::PnKit,
                input,
                digest,
                FirstHourErrorClass::MissingDisplay,
                "PN_HEADLESS_NO_LIVE_WINDOW",
            ),
        }
        .with_input_events(&self.input_events);
        write_regular_atomic(path, receipt.to_json().as_bytes())
    }
}
