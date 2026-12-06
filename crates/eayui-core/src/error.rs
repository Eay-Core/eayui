use thiserror::Error;

#[derive(Debug, Error)]
pub enum EayError {
    #[error("event loop error: {0}")]
    EventLoop(#[from] winit::error::EventLoopError),

    #[error("window creation error: {0}")]
    WindowCreation(#[from] winit::error::OsError),

    #[error("failed to create wgpu surface: {0}")]
    SurfaceCreation(#[from] wgpu::CreateSurfaceError),

    #[error("no suitable GPU adapter found")]
    NoGpuAdapter,

    #[error("failed to request GPU device: {0}")]
    DeviceRequest(#[from] wgpu::RequestDeviceError),

    #[error("surface has no supported formats or alpha modes")]
    UnsupportedSurface,

    #[error("layout engine error: {0}")]
    Layout(#[from] taffy::TaffyError),

    #[error("invalid root node id: {0}")]
    InvalidRootNode(usize),

    #[error("invalid colour {input:?}: {reason}")]
    InvalidColor { input: String, reason: &'static str },

    #[error("invalid theme token `{token}`: {reason}")]
    InvalidThemeToken { token: String, reason: String },
}

pub type Result<T> = std::result::Result<T, EayError>;
