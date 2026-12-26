use super::{
    BorderRadius, BorderSides, BoxDecoration, BoxShadow, DecorationImage, DivBuilder, EdgeInsets,
    Gradient, ImageFit, ImageId, Outline,
};
use crate::theme::Rgba;

impl DivBuilder {
    /// Sets explicit per-side inner padding via [`EdgeInsets`].
    pub fn padding(mut self, insets: EdgeInsets) -> Self {
        self.style.padding = insets;
        self.style.padding_x = insets.left.max(insets.right);
        self.style.padding_y = insets.top.max(insets.bottom);
        self
    }

    /// Sets top inner padding in logical pixels (`padding-top`).
    pub fn pt(mut self, top: f32) -> Self {
        self.style.padding.top = top;
        self.style.padding_y = self.style.padding.top.max(self.style.padding.bottom);
        self
    }

    /// Sets right inner padding in logical pixels (`padding-right`).
    pub fn pr(mut self, right: f32) -> Self {
        self.style.padding.right = right;
        self.style.padding_x = self.style.padding.left.max(self.style.padding.right);
        self
    }

    /// Sets bottom inner padding in logical pixels (`padding-bottom`).
    pub fn pb(mut self, bottom: f32) -> Self {
        self.style.padding.bottom = bottom;
        self.style.padding_y = self.style.padding.top.max(self.style.padding.bottom);
        self
    }

    /// Sets left inner padding in logical pixels (`padding-left`).
    pub fn pl(mut self, left: f32) -> Self {
        self.style.padding.left = left;
        self.style.padding_x = self.style.padding.left.max(self.style.padding.right);
        self
    }

    /// Sets explicit per-side outer margin via [`EdgeInsets`].
    pub fn margin(mut self, insets: EdgeInsets) -> Self {
        self.style.margin = insets;
        self
    }

    /// Sets uniform outer margin on all four sides in logical pixels.
    pub fn m(mut self, margin: f32) -> Self {
        self.style.margin = EdgeInsets::all(margin);
        self
    }

    /// Sets horizontal outer margin (`margin-left` and `margin-right`).
    pub fn mx(mut self, margin_x: f32) -> Self {
        self.style.margin.left = margin_x;
        self.style.margin.right = margin_x;
        self
    }

    /// Sets vertical outer margin (`margin-top` and `margin-bottom`).
    pub fn my(mut self, margin_y: f32) -> Self {
        self.style.margin.top = margin_y;
        self.style.margin.bottom = margin_y;
        self
    }

    /// Sets top outer margin (`margin-top`).
    pub fn mt(mut self, top: f32) -> Self {
        self.style.margin.top = top;
        self
    }

    /// Sets right outer margin (`margin-right`).
    pub fn mr(mut self, right: f32) -> Self {
        self.style.margin.right = right;
        self
    }

    /// Sets bottom outer margin (`margin-bottom`).
    pub fn mb(mut self, bottom: f32) -> Self {
        self.style.margin.bottom = bottom;
        self
    }

    /// Sets left outer margin (`margin-left`).
    pub fn ml(mut self, left: f32) -> Self {
        self.style.margin.left = left;
        self
    }

    /// Sets independent per-corner border radii via [`BorderRadius`].
    pub fn rounded_corners(mut self, radii: BorderRadius) -> Self {
        self.style.radii = radii;
        self.style.radius = radii
            .top_left
            .max(radii.top_right)
            .max(radii.bottom_right)
            .max(radii.bottom_left);
        self
    }

    /// Rounds only the top corners (`top_left` and `top_right`).
    pub fn rounded_t(self, radius: f32) -> Self {
        self.rounded_corners(BorderRadius::top(radius))
    }

    /// Rounds only the bottom corners (`bottom_right` and `bottom_left`).
    pub fn rounded_b(self, radius: f32) -> Self {
        self.rounded_corners(BorderRadius::bottom(radius))
    }

    /// Rounds only the left corners (`top_left` and `bottom_left`).
    pub fn rounded_l(self, radius: f32) -> Self {
        self.rounded_corners(BorderRadius::left(radius))
    }

    /// Rounds only the right corners (`top_right` and `bottom_right`).
    pub fn rounded_r(self, radius: f32) -> Self {
        self.rounded_corners(BorderRadius::right(radius))
    }

    /// Sets the top-left corner radius in logical pixels.
    pub fn rounded_tl(mut self, radius: f32) -> Self {
        self.style.radii.top_left = radius;
        self.style.radius = self.style.radius.max(radius);
        self
    }

    /// Sets the top-right corner radius in logical pixels.
    pub fn rounded_tr(mut self, radius: f32) -> Self {
        self.style.radii.top_right = radius;
        self.style.radius = self.style.radius.max(radius);
        self
    }

    /// Sets the bottom-right corner radius in logical pixels.
    pub fn rounded_br(mut self, radius: f32) -> Self {
        self.style.radii.bottom_right = radius;
        self.style.radius = self.style.radius.max(radius);
        self
    }

    /// Sets the bottom-left corner radius in logical pixels.
    pub fn rounded_bl(mut self, radius: f32) -> Self {
        self.style.radii.bottom_left = radius;
        self.style.radius = self.style.radius.max(radius);
        self
    }

    /// Applies full per-side border widths, colour, and stroke pattern via [`BorderSides`].
    pub fn border_sides(mut self, sides: BorderSides) -> Self {
        self.style.border_sides = sides.widths_array();
        self.style.border_width = sides.top.max(sides.right).max(sides.bottom).max(sides.left);
        self.style.border_color = Some(sides.color);
        self.style.border_style = sides.style;
        self
    }

    /// Sets the top border width and colour (`border-top`).
    pub fn border_top(mut self, width: f32, color: Rgba) -> Self {
        self.style.border_sides[0] = width.max(0.0);
        self.style.border_width = self.style.border_width.max(width);
        self.style.border_color = Some(color);
        self
    }

    /// Sets the right border width and colour (`border-right`).
    pub fn border_right(mut self, width: f32, color: Rgba) -> Self {
        self.style.border_sides[1] = width.max(0.0);
        self.style.border_width = self.style.border_width.max(width);
        self.style.border_color = Some(color);
        self
    }

    /// Sets the bottom border width and colour (`border-bottom`).
    pub fn border_bottom(mut self, width: f32, color: Rgba) -> Self {
        self.style.border_sides[2] = width.max(0.0);
        self.style.border_width = self.style.border_width.max(width);
        self.style.border_color = Some(color);
        self
    }

    /// Sets the left border width and colour (`border-left`).
    pub fn border_left(mut self, width: f32, color: Rgba) -> Self {
        self.style.border_sides[3] = width.max(0.0);
        self.style.border_width = self.style.border_width.max(width);
        self.style.border_color = Some(color);
        self
    }

    /// Sets a uniform dashed border around the container.
    pub fn border_dashed(self, width: f32, color: Rgba, dash: f32, gap: f32) -> Self {
        self.border_sides(BorderSides::dashed(width, color, dash, gap))
    }

    /// Sets a uniform dotted border around the container.
    pub fn border_dotted(self, width: f32, color: Rgba, dot: f32, gap: f32) -> Self {
        self.border_sides(BorderSides::dotted(width, color, dot, gap))
    }

    /// Draws an outer focus ring (`outline`) directly adjacent to the container edge.
    pub fn ring(mut self, width: f32, color: Rgba) -> Self {
        self.style.outline = Some(Outline::new(width.max(0.0), 0.0, color));
        self
    }

    /// Draws an outer focus ring separated from the container edge by `offset` logical pixels.
    pub fn ring_offset(mut self, width: f32, offset: f32, color: Rgba) -> Self {
        self.style.outline = Some(Outline::new(width.max(0.0), offset.max(0.0), color));
        self
    }

    /// Sets an explicit [`Outline`] ring outside the container.
    pub fn outline(mut self, outline: Outline) -> Self {
        self.style.outline = Some(outline);
        self
    }

    /// Sets a GPU linear, radial, or conic [`Gradient`] background fill.
    pub fn bg_gradient(mut self, gradient: Gradient) -> Self {
        self.style.gradient = Some(Box::new(gradient));
        self
    }

    /// Sets a 2-stop linear gradient background at CSS `angle_deg` (`90` = left-to-right, `135` = diagonal).
    pub fn bg_linear(self, angle_deg: f32, start: Rgba, end: Rgba) -> Self {
        self.bg_gradient(Gradient::linear(angle_deg, start, end))
    }

    /// Sets a 3-stop linear gradient background at CSS `angle_deg`.
    pub fn bg_linear_3(self, angle_deg: f32, start: Rgba, mid: Rgba, end: Rgba) -> Self {
        self.bg_gradient(Gradient::linear_3(angle_deg, start, mid, end))
    }

    /// Sets a centered 2-stop radial gradient background.
    pub fn bg_radial(self, inner: Rgba, outer: Rgba) -> Self {
        self.bg_gradient(Gradient::radial(inner, outer))
    }

    /// Sets a centered 2-stop conic / sweep gradient background starting at `start_deg`.
    pub fn bg_conic(self, start_deg: f32, start: Rgba, end: Rgba) -> Self {
        self.bg_gradient(Gradient::conic(start_deg, start, end))
    }

    /// Appends a [`BoxShadow`] (outer or inset) to this container's shadow stack.
    pub fn box_shadow(mut self, shadow: BoxShadow) -> Self {
        self.style.shadows.push(shadow);
        self
    }

    /// Appends multiple layered [`BoxShadow`]s (like Flutter `boxShadow: [...]`).
    pub fn box_shadows(mut self, shadows: impl IntoIterator<Item = BoxShadow>) -> Self {
        self.style.shadows.extend(shadows);
        self
    }

    /// Appends an inner (inset) shadow rendered inside the container's bounds.
    pub fn shadow_inset(
        self,
        offset_x: f32,
        offset_y: f32,
        blur: f32,
        spread: f32,
        color: Rgba,
    ) -> Self {
        self.box_shadow(BoxShadow::inset(offset_x, offset_y, blur, spread, color))
    }

    /// Adds a subtle tight contact shadow suited for inputs, buttons, and cards.
    pub fn shadow_sm(self) -> Self {
        self.box_shadow(BoxShadow::new(0.0, 1.0, 3.0, 0.0, Rgba::rgba8(0, 0, 0, 70)))
            .box_shadow(BoxShadow::new(
                0.0,
                2.0,
                6.0,
                -1.0,
                Rgba::rgba8(0, 0, 0, 48),
            ))
    }

    /// Adds a realistic 2-layer ambient + key elevation shadow.
    pub fn shadow_layered(self) -> Self {
        self.box_shadow(BoxShadow::new(
            0.0,
            2.0,
            6.0,
            -1.0,
            Rgba::rgba8(0, 0, 0, 95),
        ))
        .box_shadow(BoxShadow::new(
            0.0,
            14.0,
            32.0,
            -4.0,
            Rgba::rgba8(0, 0, 0, 145),
        ))
    }

    /// Sets uniform 2D visual scale around the container's center (`1.0` = identity).
    pub fn scale(mut self, scale: f32) -> Self {
        self.style.scale = scale.max(0.01);
        self
    }

    /// Sets clockwise 2D visual rotation in degrees around the container's center.
    pub fn rotate(mut self, degrees: f32) -> Self {
        self.style.rotate_deg = degrees;
        self
    }

    /// Enables frosted-glass GPU backdrop blur behind this container (`backdrop-filter: blur(radius)`).
    pub fn backdrop_blur(mut self, radius: f32) -> Self {
        self.style.backdrop_blur = radius.max(0.0);
        self
    }

    /// Sets a GPU background texture image with the given [`ImageFit`] mode.
    pub fn bg_image(mut self, id: ImageId, fit: ImageFit) -> Self {
        self.style.bg_image = Some(DecorationImage::new(id, fit));
        self
    }

    /// Sets a configured [`DecorationImage`] background texture.
    pub fn decoration_image(mut self, image: DecorationImage) -> Self {
        self.style.bg_image = Some(image);
        self
    }

    /// Applies a Flutter-style [`BoxDecoration`] bundle to this container.
    pub fn decoration(mut self, deco: BoxDecoration) -> Self {
        if let Some(color) = deco.color {
            self = self.bg(color);
        }
        if let Some(grad) = deco.gradient {
            self = self.bg_gradient(grad);
        }
        if let Some(img) = deco.image {
            self = self.decoration_image(img);
        }
        if let Some(border) = deco.border {
            self = self.border_sides(border);
        }
        if let Some(radii) = deco.border_radius {
            self = self.rounded_corners(radii);
        }
        if !deco.shadows.is_empty() {
            self = self.box_shadows(deco.shadows);
        }
        if let Some(outline) = deco.outline {
            self = self.outline(outline);
        }
        if let Some(blur) = deco.backdrop_blur {
            self = self.backdrop_blur(blur);
        }
        if let Some(glass) = deco.liquid_glass {
            let keep = deco.color.is_some() || deco.gradient.is_some();
            super::liquid_glass::apply_glass(&mut self.style, glass, keep);
        }
        self
    }

    /// Sets the maximum height as a percentage (`0.0..=100.0`) of the parent.
    pub fn max_h_percent(mut self, pct: f32) -> Self {
        self.style.max_height_percent = Some(pct);
        self
    }
}
