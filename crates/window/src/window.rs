mod error;

pub use self::error::Error;

use std::{cell::RefCell, rc::Rc, sync::Arc};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop, OwnedDisplayHandle},
    window::{Window as WinitWindow, WindowId},
};

use renderer::{RenderOutcome, Renderer};
use scene::{Color, Pixels, Size};
use view::Render;

/// Opens a native window and runs the window event loop.
///
/// # Errors
///
/// Returns an error when the window options are invalid, or when the event loop, native window, or
/// renderer cannot be created or driven.
pub fn run(options: WindowOptions, root: impl Render) -> Result<(), Error> {
    if options.width == 0 || options.height == 0 {
        return Err(Error::InvalidWindowSize {
            width: options.width,
            height: options.height,
        });
    }

    let event_loop = EventLoop::new().map_err(Error::EventLoop)?;
    event_loop.set_control_flow(ControlFlow::Wait);

    let display_handle = event_loop.owned_display_handle();
    let error = Rc::new(RefCell::new(None));
    let mut application = Application::new(options, root, display_handle, Rc::clone(&error));
    let result = event_loop.run_app(&mut application);

    if let Some(error) = error.borrow_mut().take() {
        return Err(error);
    }

    result.map_err(Error::EventLoop)
}

#[derive(Debug, Clone, PartialEq)]
pub struct WindowOptions {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub background: Color,
}

impl Default for WindowOptions {
    fn default() -> Self {
        Self {
            title: String::new(),
            width: 800,
            height: 600,
            background: Color::default(),
        }
    }
}

#[derive(Debug)]
struct Application<R> {
    options: WindowOptions,
    root: R,
    display_handle: OwnedDisplayHandle,
    window: Option<Arc<WinitWindow>>,
    renderer: Option<Renderer>,
    window_visible: bool,
    error: Rc<RefCell<Option<Error>>>,
}

impl<R: Render> Application<R> {
    fn new(
        options: WindowOptions,
        root: R,
        display_handle: OwnedDisplayHandle,
        error: Rc<RefCell<Option<Error>>>,
    ) -> Self {
        Self {
            options,
            root,
            display_handle,
            window: None,
            renderer: None,
            window_visible: false,
            error,
        }
    }

    fn resume(&mut self, event_loop: &ActiveEventLoop) {
        let window = match self.window.as_ref() {
            Some(window) => Arc::clone(window),
            None => match self.create_window(event_loop) {
                Ok(window) => window,
                Err(error) => {
                    self.fail(event_loop, error);
                    return;
                }
            },
        };

        if self.renderer.is_none() {
            match futures::executor::block_on(Renderer::new(
                self.display_handle.clone(),
                Arc::clone(&window),
                self.options.background,
            )) {
                Ok(renderer) => {
                    self.renderer = Some(renderer);
                }
                Err(error) => {
                    self.fail(event_loop, Error::CreateRenderer(error));
                    return;
                }
            }
        }

        if !self.window_visible {
            window.set_visible(true);
            self.window_visible = true;
        }

        self.redraw(event_loop);
    }

    fn create_window(&mut self, event_loop: &ActiveEventLoop) -> Result<Arc<WinitWindow>, Error> {
        let attributes = WinitWindow::default_attributes()
            .with_title(self.options.title.clone())
            .with_inner_size(LogicalSize::new(
                f64::from(self.options.width),
                f64::from(self.options.height),
            ))
            .with_visible(false);
        let window = Arc::new(
            event_loop
                .create_window(attributes)
                .map_err(Error::CreateWindow)?,
        );

        self.window = Some(Arc::clone(&window));

        Ok(window)
    }

    fn redraw(&mut self, event_loop: &ActiveEventLoop) {
        let Some(window) = self.window.as_ref() else {
            return;
        };
        let window = Arc::clone(window);

        if self.renderer.is_none() {
            return;
        }

        let scene = match view::draw(
            &mut self.root,
            viewport_size(&window),
            scale_factor(&window),
        ) {
            Ok(scene) => scene,
            Err(error) => {
                self.fail(event_loop, Error::DrawView(error));
                return;
            }
        };
        let Some(renderer) = self.renderer.as_mut() else {
            return;
        };

        match renderer.render(&scene) {
            Ok(RenderOutcome::Presented) => {
                if !self.window_visible {
                    window.set_visible(true);
                    self.window_visible = true;
                }
            }
            Ok(RenderOutcome::NeedsRedraw) => {
                window.request_redraw();
            }
            Ok(RenderOutcome::Skipped) => {
                if !self.window_visible {
                    window.request_redraw();
                }
            }
            Err(error) => self.fail(event_loop, Error::RenderFrame(error)),
        }
    }

    fn fail(&mut self, event_loop: &ActiveEventLoop, error: Error) {
        let mut stored_error = self.error.borrow_mut();
        if stored_error.is_none() {
            *stored_error = Some(error);
        }

        event_loop.exit();
    }
}

impl<R: Render> ApplicationHandler for Application<R> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.resume(event_loop);
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        self.renderer = None;
        self.window_visible = false;
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(window) = self.window.as_ref() else {
            return;
        };
        let window = Arc::clone(window);

        if window.id() != window_id {
            return;
        }

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => self.redraw(event_loop),
            WindowEvent::Resized(size) => {
                if let Some(renderer) = self.renderer.as_mut() {
                    renderer.resize(size);
                }

                window.request_redraw();
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                if let Some(renderer) = self.renderer.as_mut() {
                    renderer.resize(window.inner_size());
                }

                window.request_redraw();
            }
            WindowEvent::Occluded(false) => window.request_redraw(),
            _ => {}
        }
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "Display scale factors are small values well within f32 precision"
)]
fn scale_factor(window: &WinitWindow) -> f32 {
    window.scale_factor() as f32
}

fn viewport_size(window: &WinitWindow) -> Size<Pixels> {
    let size = window.inner_size().to_logical::<f32>(window.scale_factor());

    Size {
        width: Pixels(size.width),
        height: Pixels(size.height),
    }
}
