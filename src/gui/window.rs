//! Runs an egui UI in a winit window, painted by the CPU rasteriser and presented with softbuffer.

use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::{Duration, Instant};

use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::platform::windows::{IconExtWindows, WindowAttributesExtWindows};
use winit::window::{Icon, Theme, Window, WindowId};

use super::raster::Raster;

/// What the window shows. Implemented by the organizer UI.
pub trait Ui {
    fn ui(&mut self, ui: &mut egui::Ui);

    /// Background colour behind everything (0x00RRGGBB).
    fn background(&self) -> u32;

    /// Window theme for the title bar.
    fn theme(&self) -> Theme;

    /// Called when the user closes the window.
    fn on_close(&mut self) {}
}

pub struct Options {
    pub title: String,
    /// Win32 window class, so other processes can find the window.
    pub class: String,
    pub size: (f64, f64),
    pub min_size: (f64, f64),
}

/// Wakes the event loop from other threads (via `egui::Context::request_repaint`).
#[derive(Debug, Clone, Copy)]
struct Wake(Duration);

struct Runner<U: Ui> {
    options: Options,
    ctx: egui::Context,
    ui: U,
    window: Option<Rc<Window>>,
    surface: Option<softbuffer::Surface<Rc<Window>, Rc<Window>>>,
    state: Option<egui_winit::State>,
    raster: Raster,
    repaint_at: Option<Instant>,
    theme: Theme,
}

pub fn run<U: Ui>(options: Options, ctx: egui::Context, ui: U) -> Result<(), String> {
    let event_loop = EventLoop::<Wake>::with_user_event().build().map_err(|e| e.to_string())?;
    {
        let proxy = event_loop.create_proxy();
        ctx.set_request_repaint_callback(move |info| {
            let _ = proxy.send_event(Wake(info.delay));
        });
    }
    let theme = ui.theme();
    let mut runner = Runner { options, ctx, ui, window: None, surface: None, state: None, raster: Raster::default(), repaint_at: None, theme };
    event_loop.run_app(&mut runner).map_err(|e| e.to_string())
}

impl<U: Ui> Runner<U> {
    fn create_window(&mut self, event_loop: &ActiveEventLoop) -> Result<(), String> {
        let mut attrs = Window::default_attributes()
            .with_title(&self.options.title)
            .with_class_name(&self.options.class)
            .with_inner_size(LogicalSize::new(self.options.size.0, self.options.size.1))
            .with_min_inner_size(LogicalSize::new(self.options.min_size.0, self.options.min_size.1))
            .with_theme(Some(self.theme))
            .with_visible(false);
        if let Ok(icon) = Icon::from_resource(1, None) {
            attrs = attrs.with_window_icon(Some(icon.clone())).with_taskbar_icon(Some(icon));
        }
        let window = Rc::new(event_loop.create_window(attrs).map_err(|e| e.to_string())?);
        let context = softbuffer::Context::new(window.clone()).map_err(|e| e.to_string())?;
        let surface = softbuffer::Surface::new(&context, window.clone()).map_err(|e| e.to_string())?;
        let state =
            egui_winit::State::new(self.ctx.clone(), egui::ViewportId::ROOT, &*window, Some(window.scale_factor() as f32), Some(self.theme), Some(8192));
        self.window = Some(window);
        self.surface = Some(surface);
        self.state = Some(state);
        Ok(())
    }

    fn paint(&mut self) {
        let (Some(window), Some(surface), Some(state)) = (self.window.clone(), self.surface.as_mut(), self.state.as_mut()) else {
            return;
        };
        let raw = state.take_egui_input(&window);
        let ui = &mut self.ui;
        let mut output = self.ctx.run_ui(raw, |root| ui.ui(root));
        state.handle_platform_output(&window, output.platform_output);

        let theme = self.ui.theme();
        if theme != self.theme {
            self.theme = theme;
            window.set_theme(Some(theme));
        }

        let size = window.inner_size();
        if let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) {
            let prims = self.ctx.tessellate(output.shapes, output.pixels_per_point);
            self.raster.set_textures(&output.textures_delta);
            if surface.resize(w, h).is_ok()
                && let Ok(mut buffer) = surface.buffer_mut()
            {
                self.raster.paint(&mut buffer, size.width as usize, size.height as usize, &prims, output.pixels_per_point, self.ui.background());
                let _ = buffer.present();
            }
        }
        self.raster.free_textures(&output.textures_delta);
        output.textures_delta.clear();

        let delay = output.viewport_output.get(&egui::ViewportId::ROOT).map_or(Duration::MAX, |v| v.repaint_delay);
        self.schedule(delay);
        if !window.is_visible().unwrap_or(true) {
            window.set_visible(true);
        }
    }

    fn schedule(&mut self, delay: Duration) {
        if delay == Duration::MAX {
            return;
        }
        let at = Instant::now() + delay;
        self.repaint_at = Some(self.repaint_at.map_or(at, |t| t.min(at)));
    }
}

impl<U: Ui> ApplicationHandler<Wake> for Runner<U> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            if let Err(e) = self.create_window(event_loop) {
                crate::win::message_box(&format!("Could not open the window: {e}"), true);
                event_loop.exit();
                return;
            }
            self.paint();
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let (Some(window), Some(state)) = (self.window.clone(), self.state.as_mut()) else { return };
        let response = state.on_window_event(&window, &event);
        match event {
            WindowEvent::CloseRequested => {
                self.ui.on_close();
                event_loop.exit();
                return;
            }
            WindowEvent::RedrawRequested => {
                self.repaint_at = None;
                self.paint();
                return;
            }
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => window.request_redraw(),
            _ => {}
        }
        if response.repaint {
            window.request_redraw();
        }
    }

    fn user_event(&mut self, _event_loop: &ActiveEventLoop, wake: Wake) {
        self.schedule(wake.0);
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        match self.repaint_at {
            Some(at) if at <= Instant::now() => {
                self.repaint_at = None;
                if let Some(w) = &self.window {
                    w.request_redraw();
                }
                event_loop.set_control_flow(ControlFlow::Wait);
            }
            Some(at) => event_loop.set_control_flow(ControlFlow::WaitUntil(at)),
            None => event_loop.set_control_flow(ControlFlow::Wait),
        }
    }
}
