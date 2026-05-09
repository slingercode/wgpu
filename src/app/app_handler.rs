use std::sync::Arc;

use winit::{
    application::ApplicationHandler,
    event::{KeyEvent, WindowEvent},
    event_loop::ActiveEventLoop,
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowId},
};

use crate::app::{App, renderer_context::RendererContext};

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let default_attributes = Window::default_attributes();
        let window = Arc::new(event_loop.create_window(default_attributes).unwrap());

        let future_renderer_ctx = RendererContext::new(window);

        self.renderer_ctx = Some(pollster::block_on(future_renderer_ctx).unwrap());
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        let renderer_ctx = match &mut self.renderer_ctx {
            Some(ctx) => ctx,
            None => {
                event_loop.exit();
                return;
            }
        };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => renderer_ctx.resize(size.width, size.height),
            WindowEvent::RedrawRequested => {
                renderer_ctx.update();

                match renderer_ctx.redraw() {
                    Ok(_) => {}
                    Err(_) => event_loop.exit(),
                }
            }
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(code),
                        state: key_state,
                        ..
                    },
                ..
            } => match (code, key_state.is_pressed()) {
                (KeyCode::Escape, true) => event_loop.exit(),
                _ => {}
            },
            _ => {}
        }
    }
}
