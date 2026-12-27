//! Safe `winit` + `softbuffer` + `accesskit_winit` event loop (`0 Hz` tickless idle).

use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::{Duration, Instant};

use accesskit::{ActionHandler, ActionRequest, ActivationHandler, DeactivationHandler, TreeUpdate};
use accesskit_winit::Adapter;
use pn_core::{A11yRole, DisplayOp, Rect, RenderBand, SrxDisplayList};
use softbuffer::{Context, Surface};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowAttributes, WindowId};

use super::{DesktopHost, DesktopHostError};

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
    dirty: bool,
    init_err: Option<DesktopHostError>,
}

impl WindowApp {
    fn now_us(&self) -> u64 {
        u64::try_from(self.start.elapsed().as_micros()).unwrap_or(u64::MAX)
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
                color_argb: 0xFF12_151C,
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
                event_loop.set_control_flow(ControlFlow::WaitUntil(
                    Instant::now() + Duration::from_micros(wait_us),
                ));
            }
        }
    }
}

/// Opens a live `winit` + `softbuffer` + `accesskit_winit` window with `0 Hz` idle pacing.
pub fn run_window_loop(host: DesktopHost, title: &str) -> Result<(), DesktopHostError> {
    let event_loop = EventLoop::new().map_err(|err| DesktopHostError::Window(err.to_string()))?;
    let mut app = WindowApp {
        host,
        title: title.to_owned(),
        start: Instant::now(),
        window: None,
        context: None,
        surface: None,
        a11y_adapter: None,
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
