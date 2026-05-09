use std::{
    fmt::{self, Display, Formatter},
    sync::Arc,
};

use wgpu::{
    Backends, CreateSurfaceError, Device, DeviceDescriptor, ExperimentalFeatures, Features,
    Instance, InstanceDescriptor, Limits, Queue, RequestAdapterError, RequestAdapterOptions,
    RequestDeviceError, Surface, SurfaceConfiguration, Trace,
};
use winit::window::Window;

#[derive(Debug)]
pub enum RendererContextError {
    Adapter(RequestAdapterError),
    Device(RequestDeviceError),
    Surface(CreateSurfaceError),
}

impl Display for RendererContextError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Adapter(e) => write!(f, "adapter error: {e}"),
            Self::Device(e) => write!(f, "device error: {e}"),
            Self::Surface(e) => write!(f, "surface error: {e}"),
        }
    }
}

impl From<RequestAdapterError> for RendererContextError {
    fn from(error: RequestAdapterError) -> Self {
        Self::Adapter(error)
    }
}

impl From<RequestDeviceError> for RendererContextError {
    fn from(error: RequestDeviceError) -> Self {
        Self::Device(error)
    }
}

impl From<CreateSurfaceError> for RendererContextError {
    fn from(error: CreateSurfaceError) -> Self {
        Self::Surface(error)
    }
}

pub enum RendererContextRedrawError {}

pub struct RendererContext {
    window: Arc<Window>,
    surface: Surface<'static>,
    device: Device,
    _queue: Queue,
    config: SurfaceConfiguration,
    is_surface_configurated: bool,
}

impl RendererContext {
    pub async fn new(window: Arc<Window>) -> Result<Self, RendererContextError> {
        let instance = Instance::new(InstanceDescriptor {
            backends: Backends::METAL,
            flags: Default::default(),
            memory_budget_thresholds: Default::default(),
            backend_options: Default::default(),
            display: None,
        });

        let surface = instance.create_surface(window.clone())?;

        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                power_preference: Default::default(),
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await?;

        let (device, queue) = adapter
            .request_device(&DeviceDescriptor {
                label: None,
                required_features: Features::empty(),
                experimental_features: ExperimentalFeatures::disabled(),
                required_limits: Limits::defaults(),
                memory_hints: Default::default(),
                trace: Trace::Off,
            })
            .await?;

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(surface_caps.formats[0]);

        let size = window.inner_size();

        let config = SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width,
            height: size.height,
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };

        Ok(Self {
            window,
            surface,
            device,
            _queue: queue,
            config,
            is_surface_configurated: false,
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.device, &self.config);
            self.is_surface_configurated = true;
        }
    }

    pub fn update(&mut self) {}

    pub fn redraw(&mut self) -> Result<(), RendererContextRedrawError> {
        self.window.request_redraw();

        Ok(())
    }
}
