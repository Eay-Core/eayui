//! Materials that the operating system draws behind a transparent window (#276).

use super::{DivBuilder, NodeId, Rect, UiArena};
use crate::theme::Rgba;

/// A material of the operating system behind a node, set with [`DivBuilder::system_glass`]. It
/// shows the desktop and other apps, blurred.
///
/// Use [`crate::LiquidGlass`] instead for glass over content of the same window: that one works
/// everywhere, but it cannot see what is behind the window.
///
/// | | Material |
/// |---|---|
/// | macOS 26 and later | Liquid Glass |
/// | Older macOS | `NSVisualEffectView` |
/// | Windows 11 22H2 and later | Mica (regular) or acrylic (clear), only for a node that covers the whole window |
/// | Others | A solid colour |
///
/// On Windows the material is a solid colour while the window is not active, and always in a
/// window that was cut to a shape with `SetWindowRgn`.
///
/// It needs [`WindowConfig::transparent`](crate::WindowConfig::transparent), a theme whose
/// `canvas` colour is not opaque, and nothing painted between the node and the canvas. Where one
/// of these is missing, or the user has turned transparency off in the system settings, the node
/// gets a solid colour: its own `bg`, or else `theme.colors.elevated`.
///
/// Light and dark follow the theme. All rounded corners of one node get its largest radius.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SystemGlass {
    /// Lets more of the background through.
    pub clear: bool,
    /// Colour mixed into the material, as strong as its alpha.
    pub tint: Option<Rgba>,
}

impl SystemGlass {
    /// The standard material, on which text is easy to read.
    pub const REGULAR: Self = Self {
        clear: false,
        tint: None,
    };
    /// A more transparent material, for small surfaces with bold content.
    pub const CLEAR: Self = Self {
        clear: true,
        tint: None,
    };

    /// Mixes `tint` into the material, as strong as its alpha.
    #[must_use]
    pub const fn tint(mut self, tint: Rgba) -> Self {
        self.tint = Some(tint);
        self
    }
}

/// What the operating system can draw for [`SystemGlass`] in a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum NativeGlass {
    /// Nothing, so nodes get a solid colour.
    #[default]
    None,
    /// A material behind any node.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    Nodes {
        /// Whether the system mixes in the tint itself.
        tints: bool,
    },
    /// One material behind the whole window.
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    Window,
}

impl DivBuilder {
    /// Puts a material of the operating system behind this container, in place of its `bg`.
    /// See [`SystemGlass`] for what it needs.
    pub fn system_glass(mut self, glass: SystemGlass) -> Self {
        self.style.system_glass = Some(glass);
        self
    }
}

impl UiArena {
    /// The glass of `id` when the operating system draws it.
    pub(crate) fn native_glass_of(&self, id: NodeId) -> Option<SystemGlass> {
        let node = &self.nodes[id];
        let glass = node.style.system_glass?;
        let drawn = match self.native_glass {
            NativeGlass::None => false,
            NativeGlass::Nodes { .. } => true,
            NativeGlass::Window => {
                let Rect {
                    x,
                    y,
                    width,
                    height,
                } = node.computed_bounds;
                x <= 0.5
                    && y <= 0.5
                    && x + width >= self.viewport_width - 0.5
                    && y + height >= self.viewport_height - 0.5
            }
        };
        (drawn && !self.reduced_transparency).then_some(glass)
    }

    /// What eayui paints for a node with system glass: the solid stand-in, or only the tint
    /// where the system does not mix it in.
    pub(crate) fn system_glass_fill(
        &self,
        id: NodeId,
        glass: SystemGlass,
        bg: Option<Rgba>,
    ) -> Option<Rgba> {
        if self.native_glass_of(id).is_some() {
            let tints = self.native_glass == NativeGlass::Nodes { tints: true };
            return glass.tint.filter(|_| !tints);
        }
        let solid = bg.unwrap_or(self.solid_surface).with_alpha(1.0);
        Some(match glass.tint {
            Some(tint) => solid.lerp(tint.with_alpha(1.0), tint.a.clamp(0.0, 1.0)),
            None => solid,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::div;

    fn arena(glass: SystemGlass, bg: Option<Rgba>) -> (UiArena, NodeId) {
        let mut arena = UiArena::default();
        let mut node = div().system_glass(glass);
        node.style.bg = bg;
        let id = node.build(&mut arena);
        arena.nodes[id].computed_bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: 200.0,
            height: 100.0,
        };
        (arena.viewport_width, arena.viewport_height) = (200.0, 100.0);
        (arena, id)
    }

    #[test]
    fn it_is_solid_without_a_material_and_with_reduced_transparency() {
        let red = Rgba::rgba8(255, 0, 0, 255);
        let glass = SystemGlass::CLEAR;
        let (mut a, id) = arena(glass, None);
        assert_eq!(a.system_glass_fill(id, glass, None), Some(a.solid_surface));
        let faint = Some(red.with_alpha(0.3));
        assert_eq!(a.system_glass_fill(id, glass, faint), Some(red), "opaque");

        a.native_glass = NativeGlass::Nodes { tints: true };
        assert_eq!(a.native_glass_of(id), Some(glass));
        assert_eq!(a.system_glass_fill(id, glass, faint), None);
        a.reduced_transparency = true;
        assert_eq!(a.native_glass_of(id), None);
        assert_eq!(a.system_glass_fill(id, glass, None), Some(a.solid_surface));
    }

    #[test]
    fn eayui_paints_the_tint_where_the_system_does_not() {
        let tint = Rgba::rgba8(0, 0, 255, 128);
        let glass = SystemGlass::REGULAR.tint(tint);
        let (mut a, id) = arena(glass, None);
        a.native_glass = NativeGlass::Nodes { tints: false };
        assert_eq!(a.system_glass_fill(id, glass, None), Some(tint));
        a.native_glass = NativeGlass::Nodes { tints: true };
        assert_eq!(a.system_glass_fill(id, glass, None), None);
        a.native_glass = NativeGlass::None;
        let solid = a.system_glass_fill(id, glass, None).expect("solid");
        assert!(solid.a == 1.0 && solid.b > a.solid_surface.b);
    }

    #[test]
    fn a_window_material_needs_a_node_that_covers_the_window() {
        let (mut a, id) = arena(SystemGlass::REGULAR, None);
        a.native_glass = NativeGlass::Window;
        assert!(a.native_glass_of(id).is_some());
        a.nodes[id].computed_bounds.width = 150.0;
        assert_eq!(a.native_glass_of(id), None);
    }
}
