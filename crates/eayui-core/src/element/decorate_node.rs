use super::{
    BorderRadius, BorderSides, BoxDecoration, BoxShadow, BoxStyle, DecorationImage, EdgeInsets,
    Gradient, NodeId, Outline, UiArena, UiMount, div,
};
use crate::theme::{EayTheme, Rgba};

/// Applies every configured field of `deco` directly onto `style`.
pub(crate) fn apply_decoration_to_style(style: &mut BoxStyle, deco: BoxDecoration) {
    if let Some(color) = deco.color {
        style.bg = Some(color);
    }
    if let Some(grad) = deco.gradient {
        style.gradient = Some(Box::new(grad));
    }
    if let Some(img) = deco.image {
        style.bg_image = Some(img);
    }
    if let Some(border) = deco.border {
        style.border_sides = border.widths_array();
        style.border_width = border
            .top
            .max(border.right)
            .max(border.bottom)
            .max(border.left);
        style.border_color = Some(border.color);
        style.border_style = border.style;
    }
    if let Some(radii) = deco.border_radius {
        style.radii = radii;
        style.radius = radii
            .top_left
            .max(radii.top_right)
            .max(radii.bottom_right)
            .max(radii.bottom_left);
    }
    if !deco.shadows.is_empty() {
        style.shadows.extend(deco.shadows);
    }
    if let Some(outline) = deco.outline {
        style.outline = Some(outline);
    }
    if let Some(blur) = deco.backdrop_blur {
        style.backdrop_blur = blur.max(0.0);
    }
    if let Some(glass) = deco.liquid_glass {
        let keep = deco.color.is_some() || deco.gradient.is_some();
        super::liquid_glass::apply_glass(style, glass, keep);
    }
}

/// Applies `deco` directly onto the root [`UiNode`](super::UiNode) of any built widget `node`.
pub fn decorate_node(arena: &mut UiArena, node: NodeId, deco: BoxDecoration) -> NodeId {
    if let Some(n) = arena.nodes.get_mut(node) {
        apply_decoration_to_style(&mut n.style, deco);
    }
    node
}

/// Universal chaining extension allowing any built widget [`NodeId`] to receive
/// full [`BoxDecoration`], gradients, layered/inset shadows, borders, rings,
/// backdrop blur, spacing, clipping, and 2D transforms in one line.
pub trait DecorateNode: Sized {
    /// Applies a [`BoxDecoration`] directly to this node's surface style.
    fn decorate(self, arena: &mut UiArena, deco: BoxDecoration) -> NodeId;

    /// Applies a GPU linear, radial, or conic [`Gradient`] fill to this node.
    fn with_gradient(self, arena: &mut UiArena, gradient: Gradient) -> NodeId;

    /// Appends a single outer or inset [`BoxShadow`] to this node.
    fn with_shadow(self, arena: &mut UiArena, shadow: BoxShadow) -> NodeId;

    /// Appends multiple layered [`BoxShadow`]s to this node.
    fn with_shadows(
        self,
        arena: &mut UiArena,
        shadows: impl IntoIterator<Item = BoxShadow>,
    ) -> NodeId;

    /// Applies per-side solid, dashed, or dotted [`BorderSides`] to this node.
    fn with_border_sides(self, arena: &mut UiArena, sides: BorderSides) -> NodeId;

    /// Applies independent per-corner [`BorderRadius`] to this node.
    fn with_rounded_corners(self, arena: &mut UiArena, radii: BorderRadius) -> NodeId;

    /// Adds an outer focus ring (`outline`) around this node without shifting layout.
    fn with_ring(self, arena: &mut UiArena, width: f32, offset: f32, color: Rgba) -> NodeId;

    /// Enables frosted-glass GPU backdrop blur behind this node.
    fn with_backdrop_blur(self, arena: &mut UiArena, radius: f32) -> NodeId;

    /// Puts a material of the operating system behind this node, see [`crate::SystemGlass`].
    fn with_system_glass(self, arena: &mut UiArena, glass: crate::SystemGlass) -> NodeId;

    /// Applies a GPU [`DecorationImage`] texture background to this node.
    fn with_bg_image(self, arena: &mut UiArena, image: DecorationImage) -> NodeId;

    /// Overrides per-side inner padding via [`EdgeInsets`].
    fn with_padding(self, arena: &mut UiArena, insets: EdgeInsets) -> NodeId;

    /// Sets per-side outer margin via [`EdgeInsets`].
    fn with_margin(self, arena: &mut UiArena, insets: EdgeInsets) -> NodeId;

    /// Applies uniform 2D visual scale around this node's center.
    fn with_scale(self, arena: &mut UiArena, scale: f32) -> NodeId;

    /// Applies clockwise 2D visual rotation in degrees around this node's center.
    fn with_rotate(self, arena: &mut UiArena, degrees: f32) -> NodeId;

    /// Applies both uniform 2D scale and clockwise rotation in degrees.
    fn with_transform(self, arena: &mut UiArena, scale: f32, degrees: f32) -> NodeId;

    /// Overrides multiplicative opacity (`0.0..=1.0`) on this node.
    fn with_opacity(self, arena: &mut UiArena, opacity: f32) -> NodeId;

    /// Enables clipping (including `ClipRRect` when rounded) on this node.
    fn with_clip(self, arena: &mut UiArena) -> NodeId;
}

impl DecorateNode for NodeId {
    fn decorate(self, arena: &mut UiArena, deco: BoxDecoration) -> NodeId {
        decorate_node(arena, self, deco)
    }

    fn with_gradient(self, arena: &mut UiArena, gradient: Gradient) -> NodeId {
        if let Some(n) = arena.nodes.get_mut(self) {
            n.style.gradient = Some(Box::new(gradient));
        }
        self
    }

    fn with_shadow(self, arena: &mut UiArena, shadow: BoxShadow) -> NodeId {
        if let Some(n) = arena.nodes.get_mut(self) {
            n.style.shadows.push(shadow);
        }
        self
    }

    fn with_shadows(
        self,
        arena: &mut UiArena,
        shadows: impl IntoIterator<Item = BoxShadow>,
    ) -> NodeId {
        if let Some(n) = arena.nodes.get_mut(self) {
            n.style.shadows.extend(shadows);
        }
        self
    }

    fn with_border_sides(self, arena: &mut UiArena, sides: BorderSides) -> NodeId {
        self.decorate(arena, BoxDecoration::new().border(sides))
    }

    fn with_rounded_corners(self, arena: &mut UiArena, radii: BorderRadius) -> NodeId {
        self.decorate(arena, BoxDecoration::new().border_radius(radii))
    }

    fn with_ring(self, arena: &mut UiArena, width: f32, offset: f32, color: Rgba) -> NodeId {
        if let Some(n) = arena.nodes.get_mut(self) {
            n.style.outline = Some(Outline::new(width.max(0.0), offset.max(0.0), color));
        }
        self
    }

    fn with_backdrop_blur(self, arena: &mut UiArena, radius: f32) -> NodeId {
        if let Some(n) = arena.nodes.get_mut(self) {
            n.style.backdrop_blur = radius.max(0.0);
        }
        self
    }

    fn with_bg_image(self, arena: &mut UiArena, image: DecorationImage) -> NodeId {
        if let Some(n) = arena.nodes.get_mut(self) {
            n.style.bg_image = Some(image);
        }
        self
    }

    fn with_system_glass(self, arena: &mut UiArena, glass: crate::SystemGlass) -> NodeId {
        if let Some(n) = arena.nodes.get_mut(self) {
            n.style.system_glass = Some(glass);
        }
        self
    }

    fn with_padding(self, arena: &mut UiArena, insets: EdgeInsets) -> NodeId {
        if let Some(n) = arena.nodes.get_mut(self) {
            n.style.padding = insets;
            n.style.padding_x = insets.left.max(insets.right);
            n.style.padding_y = insets.top.max(insets.bottom);
        }
        self
    }

    fn with_margin(self, arena: &mut UiArena, insets: EdgeInsets) -> NodeId {
        if let Some(n) = arena.nodes.get_mut(self) {
            n.style.margin = insets;
        }
        self
    }

    fn with_scale(self, arena: &mut UiArena, scale: f32) -> NodeId {
        if let Some(n) = arena.nodes.get_mut(self) {
            n.style.scale = scale.max(0.01);
        }
        self
    }

    fn with_rotate(self, arena: &mut UiArena, degrees: f32) -> NodeId {
        if let Some(n) = arena.nodes.get_mut(self) {
            n.style.rotate_deg = degrees;
        }
        self
    }

    fn with_transform(self, arena: &mut UiArena, scale: f32, degrees: f32) -> NodeId {
        if let Some(n) = arena.nodes.get_mut(self) {
            n.style.scale = scale.max(0.01);
            n.style.rotate_deg = degrees;
        }
        self
    }

    fn with_opacity(self, arena: &mut UiArena, opacity: f32) -> NodeId {
        if let Some(n) = arena.nodes.get_mut(self) {
            n.style.opacity = opacity.clamp(0.0, 1.0);
        }
        self
    }

    fn with_clip(self, arena: &mut UiArena) -> NodeId {
        if let Some(n) = arena.nodes.get_mut(self) {
            n.style.clip = true;
        }
        self
    }
}

/// Flutter-inspired `DecoratedBox` wrapper container that paints a [`BoxDecoration`]
/// around any child [`NodeId`] with optional padding, margin, sizing, clipping, and transform.
pub struct DecoratedBox {
    child: NodeId,
    decoration: BoxDecoration,
    padding: EdgeInsets,
    margin: EdgeInsets,
    width: Option<f32>,
    height: Option<f32>,
    clip: bool,
    scale: f32,
    rotate_deg: f32,
}

impl DecoratedBox {
    /// Creates a [`DecoratedBox`] wrapping `child` with `decoration`.
    #[must_use]
    pub fn new(child: NodeId, decoration: BoxDecoration) -> Self {
        Self {
            child,
            decoration,
            padding: EdgeInsets::ZERO,
            margin: EdgeInsets::ZERO,
            width: None,
            height: None,
            clip: false,
            scale: 1.0,
            rotate_deg: 0.0,
        }
    }

    /// Sets inner padding around the child.
    #[must_use]
    pub fn padding(mut self, insets: EdgeInsets) -> Self {
        self.padding = insets;
        self
    }

    /// Sets outer margin around the decorated box.
    #[must_use]
    pub fn margin(mut self, insets: EdgeInsets) -> Self {
        self.margin = insets;
        self
    }

    /// Sets an explicit fixed width in logical pixels.
    #[must_use]
    pub fn width(mut self, w: f32) -> Self {
        self.width = Some(w);
        self
    }

    /// Sets an explicit fixed height in logical pixels.
    #[must_use]
    pub fn height(mut self, h: f32) -> Self {
        self.height = Some(h);
        self
    }

    /// Enables rounded clipping (`ClipRRect`) of the child to the decoration's border radius.
    #[must_use]
    pub fn clip(mut self) -> Self {
        self.clip = true;
        self
    }

    /// Sets uniform 2D scale around the box center.
    #[must_use]
    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale.max(0.01);
        self
    }

    /// Sets clockwise 2D rotation in degrees around the box center.
    #[must_use]
    pub fn rotate(mut self, degrees: f32) -> Self {
        self.rotate_deg = degrees;
        self
    }

    /// Builds the decorated wrapper node inside `arena`.
    pub fn build(self, arena: &mut UiArena) -> NodeId {
        let mut b = div()
            .col()
            .padding(self.padding)
            .margin(self.margin)
            .decoration(self.decoration)
            .scale(self.scale)
            .rotate(self.rotate_deg)
            .child(self.child);
        if let Some(w) = self.width {
            b = b.w(w);
        }
        if let Some(h) = self.height {
            b = b.h(h);
        }
        if self.clip {
            b = b.clip();
        }
        b.build(arena)
    }
}

impl UiMount for DecoratedBox {
    fn mount(self, arena: &mut UiArena, _theme: &EayTheme) -> NodeId {
        self.build(arena)
    }
}
