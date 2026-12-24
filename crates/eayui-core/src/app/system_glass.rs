//! Keeps the operating system's materials behind the nodes that ask for one (#276).

use super::window_state::WindowState;
use crate::element::NativeGlass;
#[cfg(target_os = "macos")]
use crate::element::{NodeId, Rect, SystemGlass};
use crate::theme::EayTheme;

#[cfg(target_os = "macos")]
use macos as platform;
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
use other as platform;
#[cfg(target_os = "windows")]
use windows as platform;

pub(super) use platform::GlassState;

impl WindowState {
    /// Finds out what the system can draw in this window. Runs before nodes are painted.
    pub(super) fn update_glass_support(&mut self, theme: &EayTheme) {
        let see_through = self.gpu.as_ref().is_some_and(|gpu| gpu.see_through);
        self.arena.native_glass = if see_through && theme.colors.canvas.a < 1.0 {
            self.glass.support(&self.window)
        } else {
            NativeGlass::None
        };
    }

    /// Moves the materials to where their nodes are in the frame that was just presented.
    /// `true` when they need another frame to get there.
    pub(super) fn sync_glass(&mut self, theme: &EayTheme) -> bool {
        self.glass.sync(&self.window, &self.arena, theme.is_dark())
    }
}

/// Where a node shows its glass, in logical pixels.
#[cfg(target_os = "macos")]
#[derive(Debug, Clone, Copy, PartialEq)]
struct Place {
    rect: Rect,
    radius: f32,
    opacity: f32,
    /// How far the material goes on beyond the top and bottom edge, so that corners which are
    /// square there stay outside.
    beyond: (f32, f32),
}

/// AppKit moves a view before the Metal layer shows the frame that belongs to it, so a material
/// would stick out around a surface that grows. It takes the part that the last frames share.
#[cfg(target_os = "macos")]
const FRAMES: usize = 3;

#[cfg(target_os = "macos")]
#[derive(Debug, Default)]
struct Trail(Vec<Rect>);

#[cfg(target_os = "macos")]
impl Trail {
    /// Adds the newest place and returns the shared one, and whether it is still behind.
    fn push(&mut self, rect: Rect) -> (Rect, bool) {
        self.0.insert(0, rect);
        self.0.truncate(FRAMES);
        let shared = self.0.iter().fold(rect, |all, r| all.intersect(r));
        // A jump shares nothing.
        if shared.width < 1.0 || shared.height < 1.0 {
            self.0.truncate(1);
            return (rect, false);
        }
        (shared, shared != rect)
    }
}

/// All places with native glass in paint order.
#[cfg(target_os = "macos")]
fn places(arena: &crate::UiArena) -> Vec<(SystemGlass, Place)> {
    let ids = arena.paint_order.iter();
    ids.filter_map(|&id| Some((arena.native_glass_of(id)?, place(arena, id)?)))
        .collect()
}

#[cfg(target_os = "macos")]
fn place(arena: &crate::UiArena, id: NodeId) -> Option<Place> {
    let node = &arena.nodes[id];
    let b = node.computed_bounds;
    let transform = node.effective_transform;
    let [x0, y0, x1, y1] =
        crate::renderer::backdrop::transformed_aabb([b.x, b.y, b.width, b.height], transform, 0.0);
    let mut rect = Rect {
        x: x0,
        y: y0,
        width: x1 - x0,
        height: y1 - y0,
    };
    if let Some(clip) = node.clip_rect {
        rect = rect.intersect(&clip);
    }
    if rect.width < 1.0 || rect.height < 1.0 || node.effective_opacity <= 0.001 {
        return None;
    }
    let scale = transform[0].hypot(transform[1]);
    let radii = node.style.radii;
    let top = radii.top_left.max(radii.top_right);
    let bottom = radii.bottom_left.max(radii.bottom_right);
    let radius = (top.max(bottom) * scale).min(rect.width.min(rect.height) / 2.0);
    let square = |edge: f32| if edge < 0.5 { radius } else { 0.0 };
    Some(Place {
        rect,
        radius,
        opacity: node.effective_opacity,
        beyond: (square(top), square(bottom)),
    })
}

#[cfg(target_os = "macos")]
mod macos {
    use super::{Place, Trail, places};
    use crate::element::{NativeGlass, Rect, SystemGlass, UiArena};
    use crate::theme::Rgba;
    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, NSObject};
    use objc2::{class, msg_send, msg_send_id};
    use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
    use winit::window::Window;

    /// One material for each node that asks for one, in paint order.
    #[derive(Default)]
    pub(in crate::app) struct GlassState(Vec<Pane>);

    struct Pane {
        /// Cuts off what `material` has beyond the node.
        frame: Retained<NSObject>,
        material: Retained<NSObject>,
        trail: Trail,
        shown: Option<Look>,
    }

    /// Everything that is set on the views.
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Look {
        place: Place,
        glass: SystemGlass,
        dark: bool,
        /// Moves with the size of the window, because AppKit counts from the bottom.
        rect: (f64, f64, f64, f64),
    }

    fn glass_class() -> Option<&'static AnyClass> {
        AnyClass::get("NSGlassEffectView")
    }

    impl GlassState {
        #[allow(clippy::unused_self)]
        pub(super) fn support(&mut self, _window: &Window) -> NativeGlass {
            NativeGlass::Nodes {
                tints: glass_class().is_some(),
            }
        }

        pub(super) fn sync(&mut self, window: &Window, arena: &UiArena, dark: bool) -> bool {
            let places = places(arena);
            if places.is_empty() && self.0.is_empty() {
                return false;
            }
            let Some(content) = super::super::drag_pointer::ns_view(window) else {
                return false;
            };
            // SAFETY: winit's view is live, and frames are drawn on the main thread.
            let content = unsafe { content.as_ref() };
            self.0.truncate(places.len());
            let mut behind = false;
            // SAFETY: plain setters of `CATransaction`; `commit` follows below.
            unsafe {
                let () = msg_send![class!(CATransaction), begin];
                let () = msg_send![class!(CATransaction), setDisableActions: true];
            }
            for (i, (glass, mut place)) in places.into_iter().enumerate() {
                if i == self.0.len() {
                    let Some(pane) = Pane::new(content) else {
                        break;
                    };
                    self.0.push(pane);
                }
                let pane = &mut self.0[i];
                let (rect, late) = pane.trail.push(place.rect);
                place.rect = rect;
                behind |= late;
                pane.show(content, place, glass, dark);
            }
            // SAFETY: closes the transaction from above.
            unsafe {
                let () = msg_send![class!(CATransaction), commit];
            }
            behind
        }
    }

    impl Pane {
        /// Adds the views just below winit's view.
        fn new(content: &NSObject) -> Option<Self> {
            const BELOW: isize = -1;
            const BEHIND_WINDOW: isize = 0;
            const ALWAYS_ACTIVE: isize = 1;
            // SAFETY: plain AppKit calls with matching types, on the main thread. The theme frame
            // around the content view is a normal view that keeps its subviews in order.
            unsafe {
                let parent: Option<Retained<NSObject>> = msg_send_id![content, superview];
                let frame: Retained<NSObject> = msg_send_id![class!(NSView), new];
                let () = msg_send![&frame, setWantsLayer: true];
                let layer: Option<Retained<NSObject>> = msg_send_id![&frame, layer];
                let () = msg_send![&layer?, setMasksToBounds: true];
                let class = glass_class().unwrap_or(class!(NSVisualEffectView));
                let material: Retained<NSObject> = msg_send_id![class, new];
                if glass_class().is_none() {
                    let () = msg_send![&material, setBlendingMode: BEHIND_WINDOW];
                    let () = msg_send![&material, setState: ALWAYS_ACTIVE];
                    let () = msg_send![&material, setWantsLayer: true];
                }
                let () = msg_send![&frame, addSubview: &*material];
                let () = msg_send![
                    &parent?,
                    addSubview: &*frame,
                    positioned: BELOW,
                    relativeTo: content
                ];
                Some(Self {
                    frame,
                    material,
                    trail: Trail::default(),
                    shown: None,
                })
            }
        }

        fn show(&mut self, content: &NSObject, place: Place, glass: SystemGlass, dark: bool) {
            const POPOVER: isize = 6;
            const UNDER_WINDOW: isize = 21;
            let Rect {
                x,
                y,
                width,
                height,
            } = place.rect;
            let (width, height) = (f64::from(width), f64::from(height));
            let rect = NSRect::new(NSPoint::new(x.into(), y.into()), NSSize::new(width, height));
            // SAFETY: as in `new`. winit's view is flipped, so its positions count from the top.
            unsafe {
                let parent: Option<Retained<NSObject>> = msg_send_id![content, superview];
                let Some(parent) = parent else {
                    return;
                };
                let rect: NSRect = msg_send![content, convertRect: rect, toView: &*parent];
                let look = Look {
                    place,
                    glass,
                    dark,
                    rect: (rect.origin.x, rect.origin.y, width, height),
                };
                let before = self.shown.replace(look);
                if before == Some(look) {
                    return;
                }
                let () = msg_send![&self.frame, setFrame: rect];
                let () = msg_send![&self.frame, setAlphaValue: f64::from(place.opacity)];
                // This view counts from the bottom.
                let (top, bottom) = (f64::from(place.beyond.0), f64::from(place.beyond.1));
                let inner = NSRect::new(
                    NSPoint::new(0.0, -bottom),
                    NSSize::new(width, height + top + bottom),
                );
                let () = msg_send![&self.material, setFrame: inner];
                let radius = f64::from(place.radius);
                let native = glass_class().is_some();
                if native {
                    let () = msg_send![&self.material, setCornerRadius: radius];
                } else {
                    let layer: Option<Retained<NSObject>> = msg_send_id![&self.material, layer];
                    if let Some(layer) = layer {
                        let () = msg_send![&layer, setCornerRadius: radius];
                        let () = msg_send![&layer, setMasksToBounds: true];
                    }
                }
                if before.is_none_or(|b| b.dark != dark) {
                    let name = if dark {
                        "NSAppearanceNameDarkAqua"
                    } else {
                        "NSAppearanceNameAqua"
                    };
                    let name = NSString::from_str(name);
                    let look: Option<Retained<NSObject>> =
                        msg_send_id![class!(NSAppearance), appearanceNamed: &*name];
                    let () = msg_send![&self.material, setAppearance: look.as_deref()];
                }
                if before.is_none_or(|b| b.glass != glass) {
                    if native {
                        let () = msg_send![&self.material, setStyle: isize::from(glass.clear)];
                        let tint = glass.tint.map(ns_color);
                        let () = msg_send![&self.material, setTintColor: tint.as_deref()];
                    } else {
                        let material = if glass.clear { UNDER_WINDOW } else { POPOVER };
                        let () = msg_send![&self.material, setMaterial: material];
                    }
                }
            }
        }
    }

    impl Drop for Pane {
        fn drop(&mut self) {
            // SAFETY: as in `new`.
            unsafe {
                let () = msg_send![&self.frame, removeFromSuperview];
            }
        }
    }

    fn ns_color(c: Rgba) -> Retained<NSObject> {
        // SAFETY: a plain constructor with four `CGFloat`s.
        unsafe {
            msg_send_id![
                class!(NSColor),
                colorWithSRGBRed: f64::from(c.r),
                green: f64::from(c.g),
                blue: f64::from(c.b),
                alpha: f64::from(c.a)
            ]
        }
    }
}

#[cfg(target_os = "windows")]
mod windows {
    use crate::element::{NativeGlass, UiArena};
    use windows_sys::Win32::Graphics::Dwm::{
        DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWINDOWATTRIBUTE,
        DwmExtendFrameIntoClientArea, DwmSetWindowAttribute,
    };
    use windows_sys::Win32::UI::Controls::MARGINS;
    use winit::window::Window;

    // `DWM_SYSTEMBACKDROP_TYPE`
    const NONE: i32 = 1;
    const MICA: i32 = 2;
    const ACRYLIC: i32 = 3;

    /// The material behind the whole window.
    #[derive(Default)]
    pub(in crate::app) struct GlassState {
        supported: Option<bool>,
        shown: Option<(i32, bool)>,
    }

    impl GlassState {
        pub(super) fn support(&mut self, window: &Window) -> NativeGlass {
            // Windows before 11 22H2 does not know the attribute.
            let supported = *self
                .supported
                .get_or_insert_with(|| set(window, DWMWA_SYSTEMBACKDROP_TYPE, NONE));
            if supported {
                NativeGlass::Window
            } else {
                NativeGlass::None
            }
        }

        pub(super) fn sync(&mut self, window: &Window, arena: &UiArena, dark: bool) -> bool {
            let glass = arena
                .paint_order
                .iter()
                .find_map(|&id| arena.native_glass_of(id));
            let kind = match glass {
                None => NONE,
                Some(glass) if glass.clear => ACRYLIC,
                Some(_) => MICA,
            };
            let before = self.shown;
            if before == Some((kind, dark)) || (before.is_none() && kind == NONE) {
                return false;
            }
            self.shown = Some((kind, dark));
            let probe = std::env::var("EAYUI_PROBE").unwrap_or_default();
            if before.is_none()
                && let Some(hwnd) = super::super::drag_pointer::hwnd(window)
            {
                probe::run(hwnd, &probe);
            }
            if probe.contains("accent") {
                return false;
            }
            if before.is_none()
                && !probe.contains("noextend")
                && let Some(hwnd) = super::super::drag_pointer::hwnd(window)
            {
                let all = MARGINS {
                    cxLeftWidth: -1,
                    cxRightWidth: -1,
                    cyTopHeight: -1,
                    cyBottomHeight: -1,
                };
                // SAFETY: the handle belongs to a live window, and `all` outlives the call.
                unsafe { DwmExtendFrameIntoClientArea(hwnd, &raw const all) };
            }
            set(window, DWMWA_USE_IMMERSIVE_DARK_MODE, i32::from(dark));
            set(window, DWMWA_SYSTEMBACKDROP_TYPE, kind);
            false
        }
    }

    // Temporary: compares ways to show acrylic on the CI runner.
    mod probe {
        use windows_sys::Win32::Graphics::Gdi::{CreateRoundRectRgn, SetWindowRgn};
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GWL_STYLE, GetWindowLongW, SetWindowLongW, WS_SYSMENU,
        };

        #[repr(C)]
        struct Accent {
            state: u32,
            flags: u32,
            color: u32,
            animation: u32,
        }
        #[repr(C)]
        struct Data {
            attribute: u32,
            data: *mut Accent,
            size: usize,
        }
        #[link(name = "user32", kind = "raw-dylib")]
        unsafe extern "system" {
            fn SetWindowCompositionAttribute(hwnd: isize, data: *mut Data) -> i32;
        }

        pub(super) fn run(hwnd: isize, probe: &str) {
            // SAFETY: the handle belongs to a live window, and the locals outlive the calls.
            unsafe {
                if probe.contains("nosysmenu") {
                    let style = GetWindowLongW(hwnd, GWL_STYLE);
                    SetWindowLongW(hwnd, GWL_STYLE, style & !(WS_SYSMENU as i32));
                }
                if probe.contains("region") {
                    let done = SetWindowRgn(hwnd, CreateRoundRectRgn(0, 0, 400, 240, 60, 60), 1);
                    eprintln!("region: {done}");
                }
                if probe.contains("accent") {
                    let state = if probe.contains("accent3") { 3 } else { 4 };
                    let mut accent = Accent {
                        state,
                        flags: 0,
                        color: 0x4000_0000,
                        animation: 0,
                    };
                    let mut data = Data {
                        attribute: 19,
                        data: &raw mut accent,
                        size: size_of::<Accent>(),
                    };
                    let done = SetWindowCompositionAttribute(hwnd, &raw mut data);
                    eprintln!("accent {state}: {done}");
                }
            }
        }
    }

    fn set(window: &Window, attribute: DWMWINDOWATTRIBUTE, value: i32) -> bool {
        let Some(hwnd) = super::super::drag_pointer::hwnd(window) else {
            return false;
        };
        // SAFETY: the handle belongs to a live window, and both attributes take four bytes.
        unsafe { DwmSetWindowAttribute(hwnd, attribute as u32, (&raw const value).cast(), 4) >= 0 }
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod other {
    use crate::element::{NativeGlass, UiArena};
    use winit::window::Window;

    /// No material here.
    #[derive(Default)]
    pub(in crate::app) struct GlassState;

    #[allow(clippy::unused_self)]
    impl GlassState {
        pub(super) fn support(&mut self, _window: &Window) -> NativeGlass {
            NativeGlass::None
        }

        pub(super) fn sync(&mut self, _window: &Window, _arena: &UiArena, _dark: bool) -> bool {
            false
        }
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    use crate::element::{BorderRadius, UiArena, div};

    fn rect(x: f32, width: f32) -> Rect {
        Rect {
            x,
            y: 0.0,
            width,
            height: 50.0,
        }
    }

    #[test]
    fn glass_stays_inside_a_surface_that_grows_and_moves() {
        let mut trail = Trail::default();
        assert_eq!(trail.push(rect(0.0, 100.0)), (rect(0.0, 100.0), false));
        assert_eq!(trail.push(rect(0.0, 120.0)), (rect(0.0, 100.0), true));
        assert_eq!(trail.push(rect(10.0, 140.0)), (rect(10.0, 90.0), true));
        assert_eq!(trail.push(rect(10.0, 140.0)), (rect(10.0, 110.0), true));
        assert_eq!(trail.push(rect(10.0, 140.0)), (rect(10.0, 140.0), false));
        let far = rect(500.0, 100.0);
        assert_eq!(trail.push(far), (far, false), "it does not vanish");
        assert_eq!(trail.push(far), (far, false));
    }

    #[test]
    fn square_corners_are_moved_out_of_sight() {
        let mut arena = UiArena::default();
        let node = div()
            .w(200.0)
            .h(100.0)
            .rounded_corners(BorderRadius::bottom(20.0))
            .system_glass(SystemGlass::REGULAR)
            .build(&mut arena);
        let mut engine = crate::text::TextEngine::new();
        crate::layout::compute_layout(&mut arena, node, 200.0, 100.0, &mut engine).expect("layout");
        assert!(places(&arena).is_empty(), "the system has no material");
        arena.native_glass = NativeGlass::Nodes { tints: true };
        let found = places(&arena);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].1.radius, 20.0);
        assert_eq!(found[0].1.beyond, (20.0, 0.0));
    }
}
