//! Materials that the operating system draws behind a transparent window (#276).

use super::{DivBuilder, NodeId, UiArena};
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
/// | Windows 11 | Blur, under a see-through layer of the node's `bg` or `theme.colors.elevated` |
/// | Others | A solid colour |
///
/// It has the shape of the node, follows it, and stays the same while the window is not active.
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
    /// Only a blur behind any node. eayui paints the colour that keeps text easy to read.
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    Blur,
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
        let glass = self.nodes[id].style.system_glass?;
        (self.native_glass != NativeGlass::None && !self.reduced_transparency).then_some(glass)
    }

    /// What eayui paints for a node with system glass: the solid stand-in, the see-through layer
    /// over a blur, or only the tint where the system does not mix it in.
    pub(crate) fn system_glass_fill(
        &self,
        id: NodeId,
        glass: SystemGlass,
        bg: Option<Rgba>,
    ) -> Option<Rgba> {
        let native = self
            .native_glass_of(id)
            .map_or(NativeGlass::None, |_| self.native_glass);
        let alpha = match native {
            NativeGlass::Nodes { tints } => return glass.tint.filter(|_| !tints),
            NativeGlass::Blur if glass.clear => 0.35,
            NativeGlass::Blur => 0.7,
            NativeGlass::None => 1.0,
        };
        let layer = bg.unwrap_or(self.solid_surface).with_alpha(alpha);
        Some(match glass.tint {
            Some(tint) => layer.lerp(tint.with_alpha(1.0), tint.a.clamp(0.0, 1.0)),
            None => layer,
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
    fn a_blur_gets_a_see_through_layer() {
        let (mut a, id) = arena(SystemGlass::REGULAR, None);
        a.native_glass = NativeGlass::Blur;
        let alpha = |glass| a.system_glass_fill(id, glass, None).expect("layer").a;
        let (regular, clear) = (alpha(SystemGlass::REGULAR), alpha(SystemGlass::CLEAR));
        assert!(0.0 < clear && clear < regular && regular < 1.0);
        let tint = Rgba::rgba8(0, 0, 255, 128);
        assert!(alpha(SystemGlass::CLEAR.tint(tint)) > clear);
    }
}
