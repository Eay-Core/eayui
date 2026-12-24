//! The composition tree of a transparent window on Windows 11. A window takes only one below its
//! content, so eayui owns it: blurred panes at the bottom, and what wgpu draws on top.

use super::{Place, Trail};
use crate::app::{drag_pointer, gpu::GpuContext};
use crate::element::NativeGlass;
use std::sync::Arc;
use windows::Foundation::Numerics::{Vector2, Vector3};
use windows::System::DispatcherQueue;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::{
    CompositionStretch, Compositor, RectangleClip, SpriteVisual, VisualCollection,
};
use windows::Win32::Foundation::{HANDLE, HWND};
use windows::Win32::Graphics::DirectComposition::DCompositionCreateSurfaceHandle;
use windows::Win32::Graphics::Dwm::{DWMWA_USE_HOSTBACKDROPBRUSH, DwmSetWindowAttribute};
use windows::Win32::System::WinRT::Composition::{ICompositorDesktopInterop, ICompositorInterop};
use windows::Win32::System::WinRT::{
    CreateDispatcherQueueController, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT, DispatcherQueueOptions,
};
use windows::core::{Interface, Owned, Result};
use winit::window::Window;

pub(super) fn support(gpu: &GpuContext) -> NativeGlass {
    if gpu.composition.is_some() {
        NativeGlass::Blur
    } else {
        NativeGlass::None
    }
}

/// The surface for what wgpu draws in `window`, in a new `tree` where the system can blur. Drop it
/// before the tree.
pub(in crate::app) fn create_surface(
    instance: &wgpu::Instance,
    window: &Arc<Window>,
    backends: wgpu::Backends,
    tree: &mut Option<Composition>,
) -> std::result::Result<wgpu::Surface<'static>, wgpu::CreateSurfaceError> {
    // A window takes one tree at a time.
    drop(tree.take());
    // Only transparent windows ask for Direct3D 12 alone, and only that draws into a tree.
    if backends == wgpu::Backends::DX12 {
        *tree = Composition::new(window);
    }
    let Some(tree) = tree else {
        return instance.create_surface(window.clone());
    };
    let target = wgpu::SurfaceTargetUnsafe::SurfaceHandle(tree.content.0.0);
    // SAFETY: `GpuContext` keeps the tree, and so the handle, for longer than the surface.
    unsafe { instance.create_surface_unsafe(target) }
}

pub(in crate::app) struct Composition {
    /// One for each node with glass, in paint order.
    panes: Vec<Pane>,
    below: VisualCollection,
    compositor: Compositor,
    target: DesktopWindowTarget,
    content: SurfaceHandle,
    /// Outlives everything that is shown in it.
    _window: Arc<Window>,
}

/// Where wgpu's swapchain and the tree meet.
struct SurfaceHandle(Owned<HANDLE>);

// SAFETY: a kernel handle belongs to the process, not to a thread.
unsafe impl Send for SurfaceHandle {}
// SAFETY: as above; it is only read after its creation.
unsafe impl Sync for SurfaceHandle {}

impl Composition {
    /// `None` before Windows 11, which cannot blur behind a part of a window.
    fn new(window: &Arc<Window>) -> Option<Self> {
        let hwnd = HWND(drag_pointer::hwnd(window)? as *mut _);
        let on = 1i32;
        // SAFETY: the window is live, and the attribute takes the four bytes of a BOOL.
        unsafe {
            DwmSetWindowAttribute(hwnd, DWMWA_USE_HOSTBACKDROPBRUSH, (&raw const on).cast(), 4)
        }
        .ok()?;
        Self::build(window.clone(), hwnd)
            .inspect_err(|err| eprintln!("eayui: no system glass in this window: {err}"))
            .ok()
    }

    fn build(window: Arc<Window>, hwnd: HWND) -> Result<Self> {
        const ALL_ACCESS: u32 = 3;
        let full = Vector2 { X: 1.0, Y: 1.0 };
        if DispatcherQueue::GetForCurrentThread().is_err() {
            let options = DispatcherQueueOptions {
                dwSize: size_of::<DispatcherQueueOptions>() as u32,
                threadType: DQTYPE_THREAD_CURRENT,
                apartmentType: DQTAT_COM_STA,
            };
            // The compositor needs a queue. All windows of the thread share it, so it stays.
            // SAFETY: a plain call; winit's loop delivers the messages of the queue.
            std::mem::forget(unsafe { CreateDispatcherQueueController(options) }?);
        }
        let compositor = Compositor::new()?;
        let interop = compositor.cast::<ICompositorDesktopInterop>()?;
        // SAFETY: the window is live and belongs to this thread.
        let target = unsafe { interop.CreateDesktopWindowTarget(hwnd, false) }?;
        let root = compositor.CreateContainerVisual()?;
        root.SetRelativeSizeAdjustment(full)?;
        target.SetRoot(&root)?;
        let panes = compositor.CreateContainerVisual()?;
        root.Children()?.InsertAtTop(&panes)?;

        // SAFETY: nobody else owns the new handle.
        let content = unsafe { Owned::new(DCompositionCreateSurfaceHandle(ALL_ACCESS, None)?) };
        let interop = compositor.cast::<ICompositorInterop>()?;
        // SAFETY: the handle was just created for this.
        let surface = unsafe { interop.CreateCompositionSurfaceForHandle(*content) }?;
        let brush = compositor.CreateSurfaceBrushWithSurface(&surface)?;
        // One to one from the top left corner, also while the window is being resized.
        brush.SetStretch(CompositionStretch::None)?;
        brush.SetHorizontalAlignmentRatio(0.0)?;
        brush.SetVerticalAlignmentRatio(0.0)?;
        let sprite = compositor.CreateSpriteVisual()?;
        sprite.SetRelativeSizeAdjustment(full)?;
        sprite.SetBrush(&brush)?;
        root.Children()?.InsertAtTop(&sprite)?;
        Ok(Self {
            panes: Vec::new(),
            below: panes.Children()?,
            compositor,
            target,
            content: SurfaceHandle(content),
            _window: window,
        })
    }

    /// Moves the panes to `places`. `true` when they need another frame to get there.
    pub(super) fn show(&mut self, places: Vec<Place>, scale: f32) -> Result<bool> {
        while self.panes.len() > places.len() {
            if let Some(pane) = self.panes.pop() {
                self.below.Remove(&pane.sprite)?;
            }
        }
        let mut behind = false;
        for (i, mut place) in places.into_iter().enumerate() {
            if i == self.panes.len() {
                let pane = Pane::new(&self.compositor)?;
                self.below.InsertAtTop(&pane.sprite)?;
                self.panes.push(pane);
            }
            let pane = &mut self.panes[i];
            let (rect, late) = pane.trail.push(place.rect);
            place.rect = rect;
            behind |= late;
            pane.show(place, scale)?;
        }
        Ok(behind)
    }
}

impl Drop for Composition {
    fn drop(&mut self) {
        // The window takes no second target until this one is closed.
        let _ = self.target.Close();
    }
}

struct Pane {
    sprite: SpriteVisual,
    clip: RectangleClip,
    trail: Trail,
    shown: Option<(Place, f32)>,
}

impl Pane {
    fn new(compositor: &Compositor) -> Result<Self> {
        let sprite = compositor.CreateSpriteVisual()?;
        sprite.SetBrush(&compositor.CreateHostBackdropBrush()?)?;
        let clip = compositor.CreateRectangleClip()?;
        sprite.SetClip(&clip)?;
        Ok(Self {
            sprite,
            clip,
            trail: Trail::default(),
            shown: None,
        })
    }

    fn show(&mut self, place: Place, scale: f32) -> Result<()> {
        if self.shown.replace((place, scale)) == Some((place, scale)) {
            return Ok(());
        }
        let (width, height) = (place.rect.width * scale, place.rect.height * scale);
        self.sprite.SetOffset(Vector3 {
            X: place.rect.x * scale,
            Y: place.rect.y * scale,
            Z: 0.0,
        })?;
        self.sprite.SetSize(Vector2 {
            X: width,
            Y: height,
        })?;
        self.sprite.SetOpacity(place.opacity)?;
        self.clip.SetRight(width)?;
        self.clip.SetTop(-place.beyond.0 * scale)?;
        self.clip.SetBottom(height + place.beyond.1 * scale)?;
        let radius = place.radius * scale;
        let radius = Vector2 {
            X: radius,
            Y: radius,
        };
        self.clip.SetTopLeftRadius(radius)?;
        self.clip.SetTopRightRadius(radius)?;
        self.clip.SetBottomLeftRadius(radius)?;
        self.clip.SetBottomRightRadius(radius)
    }
}

#[cfg(test)]
mod tests {
    use crate::app::WindowConfig;
    use crate::app::gpu::GpuContext;
    use std::sync::Arc;
    use winit::event_loop::EventLoop;
    use winit::platform::windows::EventLoopBuilderExtWindows;

    #[test]
    #[ignore = "opens a window; CI runs it on Windows"]
    #[allow(deprecated)]
    fn the_real_window_takes_a_new_tree_after_the_device_was_lost() {
        let event_loop = EventLoop::builder()
            .with_any_thread(true)
            .build()
            .expect("event loop");
        let config = WindowConfig::new().transparent(true);
        let window = event_loop
            .create_window(config.to_winit_attributes("glass"))
            .expect("window");
        let window = Arc::new(window);
        for _ in 0..2 {
            let gpu = GpuContext::new(window.clone(), config.gpu_options(), None).expect("gpu");
            assert!(gpu.see_through && gpu.composition.is_some());
        }
    }
}
