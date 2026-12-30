//! Safe `winit` + `softbuffer` + `accesskit_winit` event loop (`0 Hz` tickless idle).

use std::collections::VecDeque;
use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::{Duration, Instant};

use accesskit::{ActionHandler, ActionRequest, ActivationHandler, DeactivationHandler, TreeUpdate};
use accesskit_winit::Adapter;
use pn_core::{
    A11yRole, DisplayOp, KeyModifiers, OverlayDispatcher, PointerButton, Rect, RenderBand,
    SrxDisplayList, WidgetEvent, WidgetKey, scrub_k_inv_12, strip_unsafe_ui_chars,
};
use pn_widgets::HitMap;
use softbuffer::{Context, Surface};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, KeyEvent, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::platform::pump_events::{EventLoopExtPumpEvents, PumpStatus};
use winit::window::{Window, WindowAttributes, WindowId};

use super::{DesktopHost, DesktopHostError};

/// Maximum queued normalized events retained inside [`LiveWindow`].
pub const MAX_WINDOW_EVENTS: usize = 256;

/// Maximum UTF-8 byte length retained for one sanitized window title.
pub const MAX_WINDOW_TITLE_BYTES: usize = 256;

const MAX_RAW_WINDOW_TITLE_BYTES: usize = 4_096;

fn truncate_utf8(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut end = max_bytes;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// Bounds, strips unsafe Unicode, and `K-INV-12` scrubs a desktop window title.
#[must_use]
pub fn sanitize_window_title(raw: &str) -> String {
    let bounded_raw = truncate_utf8(raw, MAX_RAW_WINDOW_TITLE_BYTES);
    let scrubbed_pre = scrub_k_inv_12(bounded_raw);
    let cleaned = strip_unsafe_ui_chars(&scrubbed_pre);
    let scrubbed_post = scrub_k_inv_12(&cleaned);
    let trimmed = truncate_utf8(scrubbed_post.trim(), MAX_WINDOW_TITLE_BYTES);
    if trimmed.is_empty() {
        "Prangri".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn control_flow_for_wait_us(now: Instant, wait_us: u64) -> ControlFlow {
    match now.checked_add(Duration::from_micros(wait_us)) {
        Some(deadline) => ControlFlow::WaitUntil(deadline),
        None => ControlFlow::Wait,
    }
}

/// Maps a `winit` mouse button onto a Prangri [`PointerButton`].
#[must_use]
pub const fn translate_winit_button(button: MouseButton) -> Option<PointerButton> {
    match button {
        MouseButton::Left => Some(PointerButton::Primary),
        MouseButton::Right => Some(PointerButton::Secondary),
        MouseButton::Middle => Some(PointerButton::Middle),
        _ => None,
    }
}

/// Maps a pressed `winit` key event onto a Prangri [`WidgetEvent::Key`].
#[must_use]
pub fn translate_winit_key(
    event: &KeyEvent,
    modifiers: KeyModifiers,
    now_ms: u64,
) -> Option<WidgetEvent> {
    if event.state != ElementState::Pressed {
        return None;
    }
    let key = match &event.logical_key {
        Key::Named(NamedKey::Enter) => WidgetKey::Enter,
        Key::Named(NamedKey::Backspace) => WidgetKey::Backspace,
        Key::Named(NamedKey::Tab) if modifiers.shift => WidgetKey::BackTab,
        Key::Named(NamedKey::Tab) => WidgetKey::Tab,
        Key::Named(NamedKey::Escape) => WidgetKey::Escape,
        Key::Named(NamedKey::ArrowUp) => WidgetKey::Up,
        Key::Named(NamedKey::ArrowDown) => WidgetKey::Down,
        Key::Named(NamedKey::ArrowLeft) => WidgetKey::Left,
        Key::Named(NamedKey::ArrowRight) => WidgetKey::Right,
        Key::Named(NamedKey::Home) => WidgetKey::Home,
        Key::Named(NamedKey::End) => WidgetKey::End,
        Key::Named(NamedKey::PageUp) => WidgetKey::PageUp,
        Key::Named(NamedKey::PageDown) => WidgetKey::PageDown,
        Key::Named(NamedKey::Space) => WidgetKey::Char(' '),
        Key::Character(text) => {
            let mut chars = text.chars();
            let ch = chars.next()?;
            if chars.next().is_some() || !ch.is_ascii() || ch.is_ascii_control() {
                return None;
            }
            WidgetKey::Char(ch)
        }
        _ => return None,
    };
    Some(WidgetEvent::Key {
        key,
        modifiers,
        now_ms,
    })
}

fn clamp_f64_to_i32(value: f64) -> i32 {
    if !value.is_finite() {
        return 0;
    }
    let rounded = value.round();
    if rounded <= f64::from(i32::MIN) {
        i32::MIN
    } else if rounded >= f64::from(i32::MAX) {
        i32::MAX
    } else {
        rounded as i32
    }
}

struct HostActivationHandler {
    title: String,
}

impl ActivationHandler for HostActivationHandler {
    fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
        Some(super::a11y_bridge::build_accesskit_tree(
            &self.title,
            false,
            &[(2, A11yRole::Pane, "Prangri Workspace")],
        ))
    }
}

struct NoopActionHandler;

impl ActionHandler for NoopActionHandler {
    fn do_action(&mut self, _request: ActionRequest) {}
}

struct NoopDeactivationHandler;

impl DeactivationHandler for NoopDeactivationHandler {
    fn deactivate_accessibility(&mut self) {}
}

struct WindowApp {
    host: DesktopHost,
    title: String,
    start: Instant,
    window: Option<Arc<Window>>,
    context: Option<Context<Arc<Window>>>,
    surface: Option<Surface<Arc<Window>, Arc<Window>>>,
    a11y_adapter: Option<Adapter>,
    cursor_pos: (i32, i32),
    hit_map: HitMap,
    overlays: OverlayDispatcher,
    dirty: bool,
    init_err: Option<DesktopHostError>,
}

impl WindowApp {
    fn now_us(&self) -> u64 {
        u64::try_from(self.start.elapsed().as_micros()).unwrap_or(u64::MAX)
    }

    fn now_ms(&self) -> u64 {
        u64::try_from(self.start.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    fn present_frame(&mut self) {
        let Some(window) = self.window.clone() else {
            return;
        };
        let Some(surface) = self.surface.as_mut() else {
            return;
        };
        let size = window.inner_size();
        let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else {
            return;
        };
        if let Err(err) = self.host.resize(size.width, size.height) {
            self.init_err = Some(err);
            return;
        }
        if let Err(err) = surface.resize(w, h) {
            self.init_err = Some(DesktopHostError::Surface(err.to_string()));
            return;
        }
        let mut list = SrxDisplayList::new();
        let _ = list.push(
            RenderBand::Chrome,
            DisplayOp::FillRect {
                rect: Rect::new(0, 0, size.width, size.height),
                color_argb: self.host.clear_argb(),
                radius_px: 0,
                border_width_px: 0,
                border_argb: 0,
            },
        );
        let damage = [Rect::new(0, 0, size.width, size.height)];
        let Ok(mut buffer) = surface.buffer_mut() else {
            self.init_err = Some(DesktopHostError::Surface("buffer_mut failed".to_owned()));
            return;
        };
        if let Err(err) = self.host.submit_and_blit(&list, &damage, &mut buffer) {
            self.init_err = Some(err);
            return;
        }
        if let Err(err) = buffer.present() {
            self.init_err = Some(DesktopHostError::Surface(err.to_string()));
            return;
        }
        self.host.record_present(self.now_us());
        self.dirty = false;
    }
}

impl ApplicationHandler for WindowApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = WindowAttributes::default()
            .with_title(self.title.clone())
            .with_visible(false);
        let window = match event_loop.create_window(attrs) {
            Ok(win) => Arc::new(win),
            Err(err) => {
                self.init_err = Some(DesktopHostError::Window(err.to_string()));
                event_loop.exit();
                return;
            }
        };
        let adapter = Adapter::with_direct_handlers(
            event_loop,
            &window,
            HostActivationHandler {
                title: self.title.clone(),
            },
            NoopActionHandler,
            NoopDeactivationHandler,
        );
        let context = match Context::new(window.clone()) {
            Ok(ctx) => ctx,
            Err(err) => {
                self.init_err = Some(DesktopHostError::Surface(err.to_string()));
                event_loop.exit();
                return;
            }
        };
        let surface = match Surface::new(&context, window.clone()) {
            Ok(surf) => surf,
            Err(err) => {
                self.init_err = Some(DesktopHostError::Surface(err.to_string()));
                event_loop.exit();
                return;
            }
        };
        window.set_visible(true);
        self.window = Some(window);
        self.context = Some(context);
        self.surface = Some(surface);
        self.a11y_adapter = Some(adapter);
        self.dirty = true;
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        if let (Some(window), Some(adapter)) = (self.window.as_ref(), self.a11y_adapter.as_mut()) {
            adapter.process_event(window, &event);
        }
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor_pos = (clamp_f64_to_i32(position.x), clamp_f64_to_i32(position.y));
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button,
                ..
            } => {
                if let Some(btn) = translate_winit_button(button) {
                    let (x, y) = self.cursor_pos;
                    let _ = self.host.route_pointer_click(
                        x,
                        y,
                        btn,
                        self.now_ms(),
                        &self.hit_map,
                        &self.overlays,
                    );
                    self.dirty = true;
                }
            }
            WindowEvent::Resized(_) | WindowEvent::RedrawRequested => {
                self.dirty = true;
                self.present_frame();
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.init_err.is_some() {
            event_loop.exit();
            return;
        }
        let now = self.now_us();
        match self.host.next_wait_deadline_us(now, self.dirty) {
            None => event_loop.set_control_flow(ControlFlow::Wait),
            Some(deadline) => {
                let wait_us = deadline.saturating_sub(now);
                event_loop.set_control_flow(control_flow_for_wait_us(Instant::now(), wait_us));
            }
        }
    }
}

/// Opens a live `winit` + `softbuffer` + `accesskit_winit` window with `0 Hz` idle pacing.
pub fn run_window_loop(host: DesktopHost, title: &str) -> Result<(), DesktopHostError> {
    let event_loop = EventLoop::new().map_err(|err| DesktopHostError::Window(err.to_string()))?;
    let mut app = WindowApp {
        host,
        title: sanitize_window_title(title),
        start: Instant::now(),
        window: None,
        context: None,
        surface: None,
        a11y_adapter: None,
        cursor_pos: (0, 0),
        hit_map: HitMap::new(),
        overlays: OverlayDispatcher::new(),
        dirty: true,
        init_err: None,
    };
    event_loop
        .run_app(&mut app)
        .map_err(|err| DesktopHostError::Window(err.to_string()))?;
    if let Some(err) = app.init_err {
        return Err(err);
    }
    Ok(())
}

struct PumpWindowApp {
    host: DesktopHost,
    title: String,
    initial_size: (u32, u32),
    start: Instant,
    window: Option<Arc<Window>>,
    context: Option<Context<Arc<Window>>>,
    surface: Option<Surface<Arc<Window>, Arc<Window>>>,
    a11y_adapter: Option<Adapter>,
    cursor_pos: (i32, i32),
    modifiers: KeyModifiers,
    hit_map: HitMap,
    overlays: OverlayDispatcher,
    events: VecDeque<WidgetEvent>,
    close_requested: bool,
    init_err: Option<DesktopHostError>,
    last_frame: Option<(SrxDisplayList, Vec<Rect>)>,
}

impl PumpWindowApp {
    fn now_us(&self) -> u64 {
        u64::try_from(self.start.elapsed().as_micros()).unwrap_or(u64::MAX)
    }

    fn now_ms(&self) -> u64 {
        u64::try_from(self.start.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    fn push_event(&mut self, event: WidgetEvent) {
        if self.events.len() >= MAX_WINDOW_EVENTS {
            let _ = self.events.pop_front();
        }
        self.events.push_back(event);
    }

    fn blit_and_present(
        &mut self,
        list: &SrxDisplayList,
        damage: &[Rect],
    ) -> Result<u64, DesktopHostError> {
        let Some(window) = self.window.clone() else {
            return Err(DesktopHostError::Window(
                "window not initialized".to_owned(),
            ));
        };
        let Some(surface) = self.surface.as_mut() else {
            return Err(DesktopHostError::Surface(
                "surface not initialized".to_owned(),
            ));
        };
        let size = window.inner_size();
        let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else {
            return Err(DesktopHostError::Surface(
                "window inner size is zero".to_owned(),
            ));
        };
        self.host.resize(size.width, size.height)?;
        surface
            .resize(w, h)
            .map_err(|err| DesktopHostError::Surface(err.to_string()))?;
        let mut buffer = surface
            .buffer_mut()
            .map_err(|err| DesktopHostError::Surface(err.to_string()))?;
        let _ = self.host.submit_and_blit(list, damage, &mut buffer)?;
        let digest = self.host.frame_fnv1a64();
        buffer
            .present()
            .map_err(|err| DesktopHostError::Surface(err.to_string()))?;
        self.host.record_present(self.now_us());
        Ok(digest)
    }
}

impl ApplicationHandler for PumpWindowApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = WindowAttributes::default()
            .with_title(self.title.clone())
            .with_inner_size(LogicalSize::new(
                f64::from(self.initial_size.0),
                f64::from(self.initial_size.1),
            ))
            .with_visible(false);
        let window = match event_loop.create_window(attrs) {
            Ok(win) => Arc::new(win),
            Err(err) => {
                self.init_err = Some(DesktopHostError::Window(err.to_string()));
                event_loop.exit();
                return;
            }
        };
        let adapter = Adapter::with_direct_handlers(
            event_loop,
            &window,
            HostActivationHandler {
                title: self.title.clone(),
            },
            NoopActionHandler,
            NoopDeactivationHandler,
        );
        let context = match Context::new(window.clone()) {
            Ok(ctx) => ctx,
            Err(err) => {
                self.init_err = Some(DesktopHostError::Surface(err.to_string()));
                event_loop.exit();
                return;
            }
        };
        let surface = match Surface::new(&context, window.clone()) {
            Ok(surf) => surf,
            Err(err) => {
                self.init_err = Some(DesktopHostError::Surface(err.to_string()));
                event_loop.exit();
                return;
            }
        };
        window.set_visible(true);
        self.window = Some(window);
        self.context = Some(context);
        self.surface = Some(surface);
        self.a11y_adapter = Some(adapter);
    }

    fn window_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        if let (Some(window), Some(adapter)) = (self.window.as_ref(), self.a11y_adapter.as_mut()) {
            adapter.process_event(window, &event);
        }
        match event {
            WindowEvent::CloseRequested => self.close_requested = true,
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor_pos = (clamp_f64_to_i32(position.x), clamp_f64_to_i32(position.y));
            }
            WindowEvent::ModifiersChanged(mods) => {
                let state = mods.state();
                self.modifiers = KeyModifiers {
                    shift: state.shift_key(),
                    ctrl: state.control_key(),
                    alt: state.alt_key(),
                    meta: state.super_key(),
                };
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button,
                ..
            } => {
                if let Some(btn) = translate_winit_button(button) {
                    let (x, y) = self.cursor_pos;
                    let dispatch = self.host.route_pointer_click(
                        x,
                        y,
                        btn,
                        self.now_ms(),
                        &self.hit_map,
                        &self.overlays,
                    );
                    if let Some(focus_ev) = dispatch.focus_event {
                        self.push_event(focus_ev);
                    }
                    self.push_event(dispatch.pointer_down);
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let Some(ev) = translate_winit_key(&event, self.modifiers, self.now_ms()) {
                    self.push_event(ev);
                }
            }
            WindowEvent::RedrawRequested => {
                if let Some((list, damage)) = self.last_frame.clone()
                    && let Err(err) = self.blit_and_present(&list, &damage)
                {
                    self.init_err = Some(err);
                }
            }
            _ => {}
        }
    }
}

/// Imperative live desktop window driven by `winit::platform::pump_events` (`ADR-0016`).
pub struct LiveWindow {
    event_loop: EventLoop<()>,
    app: PumpWindowApp,
}

impl LiveWindow {
    /// Opens a live window sized to `width x height` and waits for initial surface creation.
    pub fn open(title: &str, width: u32, height: u32) -> Result<Self, DesktopHostError> {
        let host = DesktopHost::new(width, height, 0xFF12_151C, "pn-window")?;
        let mut event_loop =
            EventLoop::new().map_err(|err| DesktopHostError::Window(err.to_string()))?;
        let mut app = PumpWindowApp {
            host,
            title: sanitize_window_title(title),
            initial_size: (width, height),
            start: Instant::now(),
            window: None,
            context: None,
            surface: None,
            a11y_adapter: None,
            cursor_pos: (0, 0),
            modifiers: KeyModifiers::none(),
            hit_map: HitMap::new(),
            overlays: OverlayDispatcher::new(),
            events: VecDeque::new(),
            close_requested: false,
            init_err: None,
            last_frame: None,
        };
        let _ = event_loop.pump_app_events(Some(Duration::ZERO), &mut app);
        if let Some(err) = app.init_err.take() {
            return Err(err);
        }
        if app.window.is_none() {
            return Err(DesktopHostError::Window(
                "window did not initialize".to_owned(),
            ));
        }
        Ok(Self { event_loop, app })
    }

    /// Pumps pending OS events without blocking and returns the next normalized [`WidgetEvent`].
    pub fn poll(&mut self) -> Option<WidgetEvent> {
        if self.app.events.is_empty() && !self.app.close_requested {
            let status = self
                .event_loop
                .pump_app_events(Some(Duration::ZERO), &mut self.app);
            if matches!(status, PumpStatus::Exit(_)) {
                self.app.close_requested = true;
            }
        }
        self.app.events.pop_front()
    }

    /// Presents `list` into the live window and returns the frame's FNV-1a 64-bit digest.
    pub fn present(
        &mut self,
        list: &SrxDisplayList,
        damage: &[Rect],
        hit_map: HitMap,
        overlays: OverlayDispatcher,
    ) -> Result<u64, DesktopHostError> {
        let digest = self.app.blit_and_present(list, damage)?;
        self.app.hit_map = hit_map;
        self.app.overlays = overlays;
        self.app.last_frame = Some((list.clone(), damage.to_vec()));
        Ok(digest)
    }

    /// Reports whether the user requested window close.
    #[must_use]
    pub const fn close_requested(&self) -> bool {
        self.app.close_requested
    }

    /// Returns the current compositor dimensions `(width, height)` in pixels.
    #[must_use]
    pub fn dimensions(&self) -> (u32, u32) {
        self.app.host.dimensions()
    }
}

#[cfg(feature = "scripted-input")]
impl LiveWindow {
    fn live_window(&self) -> Result<Arc<Window>, DesktopHostError> {
        self.app
            .window
            .clone()
            .ok_or_else(|| DesktopHostError::Window("window not initialized".to_owned()))
    }

    fn pump_briefly(&mut self) {
        for _ in 0..4u32 {
            let status = self
                .event_loop
                .pump_app_events(Some(Duration::from_millis(15)), &mut self.app);
            if matches!(status, PumpStatus::Exit(_)) {
                self.app.close_requested = true;
                return;
            }
        }
    }

    /// Raises the window and posts one real OS primary click at physical window pixel `(x, y)`.
    pub fn inject_os_click(
        &mut self,
        injector: &mut super::inject::OsInputInjector,
        x: i32,
        y: i32,
    ) -> Result<(), DesktopHostError> {
        let window = self.live_window()?;
        window.focus_window();
        let inner = window
            .inner_position()
            .map_err(|err| DesktopHostError::Window(err.to_string()))?;
        let (sx, sy) = super::inject::window_to_screen(
            (inner.x, inner.y),
            window.scale_factor(),
            x,
            y,
            super::inject::ScreenSpace::host(),
        );
        injector.move_to(sx, sy)?;
        self.pump_briefly();
        injector.click_primary()?;
        self.pump_briefly();
        Ok(())
    }

    /// Posts one real OS key press per printable ASCII character to the focused window.
    pub fn inject_os_ascii(
        &mut self,
        injector: &mut super::inject::OsInputInjector,
        text: &str,
    ) -> Result<(), DesktopHostError> {
        let window = self.live_window()?;
        window.focus_window();
        super::inject::ensure_keyboard_focus(&window)?;
        for _ in 0..16u32 {
            if window.has_focus() || self.app.close_requested {
                break;
            }
            self.pump_briefly();
        }
        injector.type_ascii(text)?;
        self.pump_briefly();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn push_bounded_event(events: &mut VecDeque<WidgetEvent>, event: WidgetEvent) {
        while events.len() >= MAX_WINDOW_EVENTS {
            let _ = events.pop_front();
        }
        events.push_back(event);
    }

    #[test]
    fn push_event_enforces_cap_and_drops_oldest() {
        let mut queue = VecDeque::new();
        for i in 0..(MAX_WINDOW_EVENTS + 16) {
            push_bounded_event(
                &mut queue,
                WidgetEvent::PointerDown {
                    x: i as i32,
                    y: 0,
                    button: PointerButton::Primary,
                    now_ms: i as u64,
                },
            );
        }
        assert_eq!(queue.len(), MAX_WINDOW_EVENTS);
        assert_eq!(
            queue.front(),
            Some(&WidgetEvent::PointerDown {
                x: 16,
                y: 0,
                button: PointerButton::Primary,
                now_ms: 16,
            })
        );
    }

    #[test]
    fn control_flow_for_wait_us_handles_overflow_without_panicking() {
        let now = Instant::now();
        assert!(matches!(
            control_flow_for_wait_us(now, 1_000),
            ControlFlow::WaitUntil(_)
        ));
        assert!(matches!(
            control_flow_for_wait_us(now, u64::MAX),
            ControlFlow::Wait | ControlFlow::WaitUntil(_)
        ));
    }
}
