use winit::{error::EventLoopError, event_loop::EventLoop};

use crate::app::renderer_context::RendererContext;

pub struct App {
    pub(super) renderer_ctx: Option<RendererContext>,
}

impl App {
    pub fn new() -> Self {
        Self { renderer_ctx: None }
    }

    pub fn run(&mut self) -> Result<(), EventLoopError> {
        let event_loop = EventLoop::new().unwrap();

        event_loop.run_app(self)?;

        Ok(())
    }
}
