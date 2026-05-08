use winit::window::Window;

pub struct RendererContext {
    _window: Box<Window>,
}

impl RendererContext {
    pub fn new(window: Box<Window>) -> Self {
        Self { _window: window }
    }

    pub fn resize(&mut self, _width: u32, _height: u32) {}
}
