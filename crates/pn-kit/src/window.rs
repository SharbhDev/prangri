//! Optional desktop window wrapper (`--features window`) backed by `pn-desktop`.

#![forbid(unsafe_code)]

use std::collections::VecDeque;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use pn_core::theme::PRANGRI_DARK;
use pn_core::{
    KeyModifiers, OverlayDispatcher, PointerButton, Rect, RenderBand, SrxDisplayList, WidgetEvent,
    WidgetId, WidgetKey, is_unsafe_ui_char, strip_unsafe_ui_chars,
};
use pn_desktop::{DesktopHost, HitMap};

use crate::handles::KitError;

/// First-hour local receipt schema identifier (`design/usability.md`).
pub const FIRST_HOUR_RECEIPT_SCHEMA: &str = "pn.first-hour.v1";

/// Maximum queued events retained inside [`PnWindow`].
pub const MAX_WINDOW_EVENTS: usize = 256;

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
    #[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
    {
        0o100000
    }
    #[cfg(all(
        target_os = "linux",
        not(any(target_arch = "aarch64", target_arch = "arm"))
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
    if let Ok(meta) = fs::symlink_metadata(path)
        && (meta.file_type().is_symlink() || meta.file_type().is_dir())
    {
        return Err(KitError::WindowFailed);
    }
    let parent = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    if let Ok(meta) = fs::symlink_metadata(parent)
        && meta.file_type().is_symlink()
    {
        return Err(KitError::WindowFailed);
    }
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or(KitError::WindowFailed)?;
    let seq = RECEIPT_TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp_path = parent.join(format!(".{file_name}.{}.{seq}.tmp", std::process::id()));
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(unix_o_nofollow());
    }
    let mut file = opts.open(&tmp_path).map_err(|_| KitError::WindowFailed)?;
    let write_res = file
        .write_all(contents)
        .and_then(|()| file.sync_all())
        .map_err(|_| KitError::WindowFailed);
    drop(file);
    if write_res.is_err() {
        let _ = fs::remove_file(&tmp_path);
        return write_res;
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
    title: String,
    events: VecDeque<WidgetEvent>,
    hit_map: HitMap,
    overlays: OverlayDispatcher,
    xrgb_buf: Vec<u32>,
    close_requested: bool,
    live_window_presented: bool,
    last_frame_digest: Option<u64>,
    last_input: &'static str,
}

impl PnWindow {
    /// Opens a CPU-backed desktop window state with sanitized title and bounded dimensions.
    pub fn open(title: &str, width: u32, height: u32) -> Result<Self, KitError> {
        let cleaned = strip_unsafe_ui_chars(title);
        let final_title = if cleaned.trim().is_empty() {
            "Prangri".to_owned()
        } else {
            cleaned
        };
        let host = DesktopHost::new(width, height, PRANGRI_DARK.bg_canvas, "pn-kit-window")
            .map_err(|_| KitError::InvalidSurface)?;
        let cap = (width as usize)
            .checked_mul(height as usize)
            .ok_or(KitError::InvalidSurface)?;
        Ok(Self {
            host,
            title: final_title,
            events: VecDeque::new(),
            hit_map: HitMap::new(),
            overlays: OverlayDispatcher::new(),
            xrgb_buf: vec![0u32; cap],
            close_requested: false,
            live_window_presented: false,
            last_frame_digest: None,
            last_input: "none",
        })
    }

    /// Returns the sanitized window title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Returns current `(width, height)` in pixels.
    #[must_use]
    pub fn dimensions(&self) -> (u32, u32) {
        self.host.dimensions()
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
        self.push_event(dispatch.pointer_down);
        self.last_input = "pointer";
    }

    /// Queues a sanitized ASCII key press and returns `false` for non-ASCII or unsafe scalars.
    pub fn push_ascii_key(&mut self, ch: char, modifiers: KeyModifiers, now_ms: u64) -> bool {
        if !ch.is_ascii() || is_unsafe_ui_char(ch) {
            return false;
        }
        self.push_event(WidgetEvent::Key {
            key: WidgetKey::Char(ch),
            modifiers,
            now_ms,
        });
        self.last_input = "ascii";
        true
    }

    /// Pops the next queued [`WidgetEvent`], if any.
    pub fn poll(&mut self) -> Option<WidgetEvent> {
        self.events.pop_front()
    }

    /// Paints one frame through `pn-desktop` and returns its FNV-1a 64-bit frame digest.
    pub fn present(&mut self, list: &SrxDisplayList) -> Result<u64, KitError> {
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

    /// Reports whether close was requested on this window.
    #[must_use]
    pub const fn close_requested(&self) -> bool {
        self.close_requested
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
        let (status, error_class, error_code) =
            if self.live_window_presented && self.last_frame_digest.is_some() {
                ("ok", "null", "null")
            } else {
                (
                    "fail",
                    "\"missing_display\"",
                    "\"PN_HEADLESS_NO_LIVE_WINDOW\"",
                )
            };
        let digest_json = match self.last_frame_digest {
            Some(d) => format!("\"0x{d:016x}\""),
            None => "null".to_owned(),
        };
        let payload = format!(
            "{{\n  \"schema\": \"{FIRST_HOUR_RECEIPT_SCHEMA}\",\n  \"status\": \"{status}\",\n  \"version\": \"{}\",\n  \"os\": \"{}\",\n  \"arch\": \"{}\",\n  \"artifact\": \"pn-kit\",\n  \"surface\": \"desktop\",\n  \"backend\": \"pn-desktop\",\n  \"input\": \"{}\",\n  \"frame_digest\": {digest_json},\n  \"error_class\": {error_class},\n  \"error_code\": {error_code}\n}}\n",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS,
            std::env::consts::ARCH,
            self.last_input,
        );
        write_regular_atomic(path, payload.as_bytes())
    }
}
