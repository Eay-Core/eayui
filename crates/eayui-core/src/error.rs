use thiserror::Error;

/// Typed error hierarchy for `eayui-core` startup, layout, and theming.
#[derive(Debug, Error)]
pub enum EayError {
    /// Failed to create or run the `winit` event loop.
    #[error("event loop error: {0}")]
    EventLoop(#[from] winit::error::EventLoopError),

    /// Failed to create the OS window.
    #[error("window creation error: {0}")]
    WindowCreation(#[from] winit::error::OsError),

    /// Failed to create the `wgpu` rendering surface.
    #[error("failed to create wgpu surface: {0}")]
    SurfaceCreation(#[from] wgpu::CreateSurfaceError),

    /// No compatible GPU adapter was found.
    #[error("no suitable GPU adapter found")]
    NoGpuAdapter,

    /// Failed to request a logical `wgpu` device and queue.
    #[error("failed to request GPU device: {0}")]
    DeviceRequest(#[from] wgpu::RequestDeviceError),

    /// The GPU surface reported no supported texture formats or alpha modes.
    #[error("surface has no supported formats or alpha modes")]
    UnsupportedSurface,

    /// `taffy` Flexbox layout solver returned an error.
    #[error("layout engine error: {0}")]
    Layout(#[from] taffy::TaffyError),

    /// `compute_layout` received a root [`crate::NodeId`] outside `arena.nodes`.
    #[error("invalid root node id: {0}")]
    InvalidRootNode(usize),

    /// Hex colour string failed parsing.
    #[error("invalid colour {input:?}: {reason}")]
    InvalidColor {
        /// Original colour string supplied by the caller.
        input: String,
        /// Human-readable parse failure reason.
        reason: &'static str,
    },

    /// Theme token failed validation (negative size, non-finite number, or bad colour).
    #[error("invalid theme token `{token}`: {reason}")]
    InvalidThemeToken {
        /// Name of the offending token.
        token: String,
        /// Validation failure reason.
        reason: String,
    },

    /// TOML theme file failed parsing or referenced an unknown key/preset.
    #[error("invalid theme file: {0}")]
    InvalidThemeFile(String),

    /// A font registered with `FontRegistry::register` could not be used.
    #[error("invalid font family {family:?}: {reason}")]
    InvalidFont {
        /// Family name the app asked to register.
        family: &'static str,
        /// Why the font could not be registered.
        reason: &'static str,
    },

    /// Requested platform feature is not supported on the current target.
    #[error("unsupported on this platform: {0}")]
    Unsupported(&'static str),

    /// Event loop has already exited and can no longer accept commands.
    #[error("event loop has closed")]
    EventLoopClosed,

    /// The GPU reported out of memory while acquiring or rendering a frame (#181).
    #[error("GPU out of memory")]
    GpuOutOfMemory,
}

/// Convenience `Result` alias using [`EayError`].
pub type Result<T> = std::result::Result<T, EayError>;
