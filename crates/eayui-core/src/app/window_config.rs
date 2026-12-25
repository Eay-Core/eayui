#[cfg(not(target_arch = "wasm32"))]
use winit::dpi::{LogicalPosition, LogicalSize};
#[cfg(not(target_arch = "wasm32"))]
use winit::window::{Icon, Window, WindowAttributes};

/// Default logical window width in pixels.
pub const DEFAULT_WINDOW_WIDTH: f64 = 1120.0;
/// Default logical window height in pixels.
pub const DEFAULT_WINDOW_HEIGHT: f64 = 740.0;

/// Uncompressed RGBA8 window icon (row-major, 4 bytes per pixel).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowIcon {
    rgba: Vec<u8>,
    width: u32,
    height: u32,
}

impl WindowIcon {
    /// Creates an icon from raw RGBA8 bytes.
    ///
    /// Returns `None` if `width` or `height` is zero, or if `rgba.len()` does
    /// not equal `width * height * 4`.
    #[must_use]
    pub fn from_rgba(rgba: Vec<u8>, width: u32, height: u32) -> Option<Self> {
        let expected = (width as usize)
            .checked_mul(height as usize)?
            .checked_mul(4)?;
        if width == 0 || height == 0 || rgba.len() != expected {
            return None;
        }
        Some(Self {
            rgba,
            width,
            height,
        })
    }

    /// Raw RGBA8 pixel buffer.
    #[must_use]
    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }

    /// Icon width in pixels.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Icon height in pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }
}

/// How high a window sits above the windows of other apps.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum WindowLevel {
    /// Ordered like any other window.
    #[default]
    Normal,
    /// Stays above normal windows.
    AlwaysOnTop,
    /// Also above the macOS menu bar, for a window around the camera housing. The same as
    /// `AlwaysOnTop` on other platforms.
    AboveMenuBar,
}

/// Which clicks go to the window behind this one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ClickThrough {
    /// The window takes every click.
    #[default]
    Off,
    /// Every click goes through.
    On,
    /// Clicks go through where nothing is drawn. Controls and file drop areas keep theirs.
    ///
    /// Needs [`WindowConfig::transparent`] and a theme whose `canvas` colour has zero alpha;
    /// otherwise the canvas counts as drawn. Text, images and vector shapes count with their
    /// whole box; shadows around a box and text that runs out of its box do not count.
    ///
    /// This follows the mouse pointer. While the pointer rests on an empty part of the window, a
    /// tap on a touch screen goes to the window behind, also on a control.
    ///
    /// The app wakes up to 60 times a second while the pointer is over the window, and 10 times
    /// while it is elsewhere, without drawing.
    WhereEmpty,
}

/// Initial window configuration returned by [`super::EayApp::window`].
///
/// On native desktop, every field is applied when the window is created. On
/// WebAssembly, desktop-only options (size constraints, decorations, position,
/// transparency, icon) are ignored.
///
/// The options for overlay windows depend on the platform and are ignored elsewhere, also on
/// phones:
///
/// | | macOS | Windows | X11 | Wayland |
/// |---|---|---|---|---|
/// | `level` | yes | yes | yes | no |
/// | `click_through`: `On` | yes | yes | yes | yes |
/// | `click_through`: `WhereEmpty` | yes | yes, with Direct3D 12 | yes, with a compositor | no |
/// | `taskbar(false)` | whole app, by the main window | yes | yes | no |
/// | `all_spaces` | yes | no | no | no |
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct WindowConfig {
    /// Optional title override; falls back to [`super::EayApp::title`] when `None`.
    pub title: Option<String>,
    /// Initial logical width in pixels (default `1120.0`).
    pub width: f64,
    /// Initial logical height in pixels (default `740.0`).
    pub height: f64,
    /// Minimum logical `(width, height)` in pixels.
    pub min_size: Option<(f64, f64)>,
    /// Maximum logical `(width, height)` in pixels.
    pub max_size: Option<(f64, f64)>,
    /// Initial logical `(x, y)` outer position in pixels.
    pub position: Option<(f64, f64)>,
    /// Whether the user can resize the window (default `true`).
    pub resizable: bool,
    /// Whether the OS title bar and borders are shown (default `true`).
    pub decorations: bool,
    /// Whether the desktop shows through where the canvas colour is transparent (default
    /// `false`). The window stays opaque where the platform has no transparent surface.
    ///
    /// On Windows this draws with Direct3D 12, and `SetWindowRgn` does not cut off what a
    /// transparent window shows. Leave the canvas clear there instead.
    pub transparent: bool,
    /// Whether GPU memory is reserved in small blocks instead of large ones (default `false`).
    ///
    /// Saves memory with Vulkan and Direct3D 12: a small app went from 225 to 105 MB on Windows.
    /// Frames with more than around ten thousand shapes or twenty thousand characters can take
    /// longer, about twice as long with 50,000 shapes. Measure an app that
    /// draws that much. Set it for every window. Metal, OpenGL and browsers ignore it.
    pub low_memory: bool,
    /// Whether the window stays above others (default [`WindowLevel::Normal`]).
    pub level: WindowLevel,
    /// Which clicks go to the window behind (default [`ClickThrough::Off`]).
    /// [`AppHandle::set_click_through`](super::AppHandle::set_click_through) changes it later.
    pub click_through: ClickThrough,
    /// Whether the taskbar shows the window (default `true`). On macOS, `false` for the main
    /// window removes the app's Dock icon and menu bar; set `LSUIElement` in the bundle as well,
    /// so that the icon does not show for a moment at launch.
    pub taskbar: bool,
    /// Whether the window appears on every Space and next to full-screen apps on macOS (default
    /// `false`).
    pub all_spaces: bool,
    /// Optional OS window/taskbar icon.
    pub icon: Option<WindowIcon>,
}

/// What a `GpuContext` is made with, kept to make it again after the device was lost.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct GpuOptions {
    pub(super) transparent: bool,
    low_memory: bool,
}

impl GpuOptions {
    pub(super) fn memory_hints(self) -> wgpu::MemoryHints {
        if self.low_memory {
            wgpu::MemoryHints::MemoryUsage
        } else {
            wgpu::MemoryHints::Performance
        }
    }

    /// A Direct3D 12 surface has alpha only as a DirectComposition visual. Opaque windows keep
    /// the plain swapchain.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn backend_options(self) -> wgpu::BackendOptions {
        let mut options = wgpu::BackendOptions::default();
        if self.transparent {
            options.dx12.presentation_system = wgpu::wgt::Dx12SwapchainKind::DxgiFromVisual;
        }
        options
    }
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: None,
            width: DEFAULT_WINDOW_WIDTH,
            height: DEFAULT_WINDOW_HEIGHT,
            min_size: None,
            max_size: None,
            position: None,
            resizable: true,
            decorations: true,
            transparent: false,
            low_memory: false,
            level: WindowLevel::Normal,
            click_through: ClickThrough::Off,
            taskbar: true,
            all_spaces: false,
            icon: None,
        }
    }
}

impl WindowConfig {
    /// Creates a [`WindowConfig`] with the default window dimensions and flags.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Overrides the window title (otherwise [`super::EayApp::title`] is used).
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the initial logical window size in pixels.
    #[must_use]
    pub const fn size(mut self, width: f64, height: f64) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    /// Sets the minimum logical window size in pixels.
    #[must_use]
    pub const fn min_size(mut self, width: f64, height: f64) -> Self {
        self.min_size = Some((width, height));
        self
    }

    /// Sets the maximum logical window size in pixels.
    #[must_use]
    pub const fn max_size(mut self, width: f64, height: f64) -> Self {
        self.max_size = Some((width, height));
        self
    }

    /// Sets the initial logical outer window position in pixels.
    #[must_use]
    pub const fn position(mut self, x: f64, y: f64) -> Self {
        self.position = Some((x, y));
        self
    }

    /// Sets whether the window can be resized by the user.
    #[must_use]
    pub const fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// Sets whether OS window decorations (title bar and frame) are shown.
    #[must_use]
    pub const fn decorations(mut self, decorations: bool) -> Self {
        self.decorations = decorations;
        self
    }

    /// Sets whether the window background may be transparent.
    #[must_use]
    pub const fn transparent(mut self, transparent: bool) -> Self {
        self.transparent = transparent;
        self
    }

    /// Sets whether to save GPU memory at the cost of slower heavy frames, see the field of the
    /// same name.
    #[must_use]
    pub const fn low_memory(mut self, low_memory: bool) -> Self {
        self.low_memory = low_memory;
        self
    }

    /// Sets whether the window stays above others.
    #[must_use]
    pub const fn level(mut self, level: WindowLevel) -> Self {
        self.level = level;
        self
    }

    /// Sets which clicks go to the window behind.
    #[must_use]
    pub const fn click_through(mut self, click_through: ClickThrough) -> Self {
        self.click_through = click_through;
        self
    }

    /// Sets whether the Dock or taskbar shows an entry, see the field of the same name.
    #[must_use]
    pub const fn taskbar(mut self, taskbar: bool) -> Self {
        self.taskbar = taskbar;
        self
    }

    /// Sets whether the window appears on every Space and next to full-screen apps on macOS.
    #[must_use]
    pub const fn all_spaces(mut self, all_spaces: bool) -> Self {
        self.all_spaces = all_spaces;
        self
    }

    /// The settings that the GPU context of the window needs.
    pub(super) const fn gpu_options(&self) -> GpuOptions {
        GpuOptions {
            transparent: self.transparent,
            low_memory: self.low_memory,
        }
    }

    /// Sets the OS window icon.
    #[must_use]
    pub fn icon(mut self, icon: WindowIcon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Converts this configuration into `winit` [`WindowAttributes`] on native targets.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub(super) fn to_winit_attributes(&self, fallback_title: &str) -> WindowAttributes {
        let title = self.title.as_deref().unwrap_or(fallback_title);
        let mut attrs = Window::default_attributes()
            .with_title(title)
            .with_resizable(self.resizable)
            .with_decorations(self.decorations)
            .with_transparent(self.transparent);
        if self.level != WindowLevel::Normal {
            attrs = attrs.with_window_level(winit::window::WindowLevel::AlwaysOnTop);
        }
        #[cfg(target_os = "windows")]
        {
            use winit::platform::windows::WindowAttributesExtWindows;
            // Nothing but the GPU draws in a transparent window. Otherwise GDI paints an old title
            // bar into it as soon as the app sets a window region.
            attrs = attrs
                .with_skip_taskbar(!self.taskbar)
                .with_no_redirection_bitmap(self.transparent);
        }
        // A phone window always fills the screen; winit would create one of this size.
        if !cfg!(target_os = "ios") {
            attrs = attrs.with_inner_size(LogicalSize::new(self.width, self.height));
        }
        if let Some((w, h)) = self.min_size {
            attrs = attrs.with_min_inner_size(LogicalSize::new(w, h));
        }
        if let Some((w, h)) = self.max_size {
            attrs = attrs.with_max_inner_size(LogicalSize::new(w, h));
        }
        if let Some((x, y)) = self.position {
            attrs = attrs.with_position(LogicalPosition::new(x, y));
        }
        if let Some(icon) = &self.icon
            && let Ok(winit_icon) = Icon::from_rgba(icon.rgba.clone(), icon.width, icon.height)
        {
            attrs = attrs.with_window_icon(Some(winit_icon));
        }
        attrs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_existing_window() {
        let cfg = WindowConfig::default();
        assert_eq!(cfg.title, None);
        assert_eq!(cfg.width, 1120.0);
        assert_eq!(cfg.height, 740.0);
        assert_eq!(cfg.min_size, None);
        assert_eq!(cfg.max_size, None);
        assert_eq!(cfg.position, None);
        assert!(cfg.resizable);
        assert!(cfg.decorations);
        assert!(!cfg.transparent);
        let hints = cfg.gpu_options().memory_hints();
        assert!(matches!(hints, wgpu::MemoryHints::Performance));
        assert_eq!(cfg.level, WindowLevel::Normal);
        assert_eq!(cfg.click_through, ClickThrough::Off);
        assert!(cfg.taskbar && !cfg.all_spaces);
        assert_eq!(cfg.icon, None);
    }

    #[test]
    fn builder_sets_all_fields() {
        let icon = WindowIcon::from_rgba(vec![255; 16], 2, 2).expect("valid 2x2 icon");
        let cfg = WindowConfig::new()
            .title("Settings")
            .size(640.0, 480.0)
            .min_size(400.0, 300.0)
            .max_size(1200.0, 900.0)
            .position(100.0, 80.0)
            .resizable(false)
            .decorations(false)
            .transparent(true)
            .low_memory(true)
            .level(WindowLevel::AlwaysOnTop)
            .click_through(ClickThrough::WhereEmpty)
            .taskbar(false)
            .all_spaces(true)
            .icon(icon.clone());
        assert_eq!(cfg.title.as_deref(), Some("Settings"));
        assert_eq!((cfg.width, cfg.height), (640.0, 480.0));
        assert_eq!(cfg.min_size, Some((400.0, 300.0)));
        assert_eq!(cfg.max_size, Some((1200.0, 900.0)));
        assert_eq!(cfg.position, Some((100.0, 80.0)));
        assert!(!cfg.resizable);
        assert!(!cfg.decorations);
        assert!(cfg.transparent && cfg.gpu_options().transparent);
        let hints = cfg.gpu_options().memory_hints();
        assert!(matches!(hints, wgpu::MemoryHints::MemoryUsage));
        assert_eq!(cfg.level, WindowLevel::AlwaysOnTop);
        assert_eq!(cfg.click_through, ClickThrough::WhereEmpty);
        assert!(!cfg.taskbar && cfg.all_spaces);
        let level = cfg.to_winit_attributes("").window_level;
        assert_eq!(level, winit::window::WindowLevel::AlwaysOnTop);
        assert_eq!(cfg.icon, Some(icon));
    }

    #[test]
    fn window_icon_rejects_invalid_dimensions() {
        assert!(WindowIcon::from_rgba(vec![], 0, 1).is_none());
        assert!(WindowIcon::from_rgba(vec![0; 12], 2, 2).is_none());
        assert!(WindowIcon::from_rgba(vec![0; 16], 2, 2).is_some());
    }
}
