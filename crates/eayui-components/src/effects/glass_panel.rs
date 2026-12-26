//! [`GlassPanel`]: a container rendered as refracting [`LiquidGlass`].

use eayui_core::{EayTheme, LiquidGlass, NodeId, UiArena, div};

/// A rounded container drawn as liquid glass: it bends, colour-splits and
/// rim-lights whatever was painted behind it. Needs a busy backdrop (image,
/// gradient, content) to look like anything.
#[derive(Debug, Clone, Copy)]
pub struct GlassPanel {
    child: NodeId,
    material: LiquidGlass,
    radius: f32,
    padding: f32,
    dark: Option<bool>,
}

impl GlassPanel {
    /// Wraps `child` in [`LiquidGlass::REGULAR`] glass.
    #[must_use]
    pub const fn new(child: NodeId) -> Self {
        Self {
            child,
            material: LiquidGlass::REGULAR,
            radius: 24.0,
            padding: 20.0,
            dark: None,
        }
    }

    /// Sets the glass material (start from a [`LiquidGlass`] preset).
    #[must_use]
    pub const fn material(mut self, material: LiquidGlass) -> Self {
        self.material = material;
        self
    }

    /// Corner radius (default `24`; use half the height for a capsule).
    #[must_use]
    pub const fn radius(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// Inner padding (default `20`).
    #[must_use]
    pub const fn padding(mut self, padding: f32) -> Self {
        self.padding = padding;
        self
    }

    /// Forces light or dark glass (default follows the theme canvas).
    #[must_use]
    pub const fn dark(mut self, dark: bool) -> Self {
        self.dark = Some(dark);
        self
    }

    /// Builds the panel into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = theme.colors.canvas;
        let dark = self
            .dark
            .unwrap_or(0.299 * c.r + 0.587 * c.g + 0.114 * c.b < 0.5);
        div()
            .liquid_glass(self.material.dark(dark))
            .rounded(self.radius)
            .p(self.padding)
            .child(self.child)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_theme_should_pick_dark_glass() {
        let mut arena = UiArena::default();
        let child = div().build(&mut arena);
        let id = GlassPanel::new(child).build(&mut arena, &EayTheme::dark());
        let glass = arena.nodes[id]
            .style
            .liquid_glass
            .as_deref()
            .expect("glass set");
        assert!(glass.dark);
        let id = GlassPanel::new(child).build(&mut arena, &EayTheme::light());
        assert!(!arena.nodes[id].style.liquid_glass.as_deref().unwrap().dark);
    }
}
