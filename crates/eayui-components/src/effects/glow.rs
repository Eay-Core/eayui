//! Pointer-reactive and ambient surface effects: [`GlowCard`] and [`BorderBeam`].

use eayui_core::{EayTheme, Gradient, NodeId, Rgba, UiArena, div};

/// Card whose surface lights up with a soft radial glow that follows the
/// pointer, fading out when the pointer leaves (spotlight / "magic card").
#[derive(Debug, Clone, Copy)]
pub struct GlowCard {
    key: u64,
    child: NodeId,
    color: Option<Rgba>,
    size: f32,
    padding: Option<f32>,
}

impl GlowCard {
    /// Wraps `child`; `key` must be stable and unique among glow cards.
    #[must_use]
    pub const fn new(key: u64, child: NodeId) -> Self {
        Self {
            key,
            child,
            color: None,
            size: 0.6,
            padding: None,
        }
    }

    /// Glow colour (defaults to `theme.colors.accent`).
    #[must_use]
    pub const fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    /// Glow radius as a fraction of the card's longer side (default `0.6`).
    #[must_use]
    pub const fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Inner padding (defaults to `theme.space.lg`).
    #[must_use]
    pub const fn padding(mut self, padding: f32) -> Self {
        self.padding = Some(padding);
        self
    }

    /// Emits the card into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let track = 0x474C_4F57_0000_0000 ^ self.key;
        let (kx, ky) = (track ^ 0x58, track ^ 0x59);
        // Keep the last pointer spot so the glow fades out where it was.
        let hover = arena
            .pointer_in(track)
            .map(|(x, y, r)| (x / r.width.max(1.0), y / r.height.max(1.0)));
        if let Some((x, y)) = hover {
            arena.set_auto_f32(kx, x);
            arena.set_auto_f32(ky, y);
        }
        let center = [arena.auto_f32(kx, 0.5), arena.auto_f32(ky, 0.0)];
        let strength = arena.animate_value(track, if hover.is_some() { 1.0 } else { 0.0 });
        let color = self.color.unwrap_or(c.accent);
        let radius = theme.radius.lg;

        let mut kids = Vec::with_capacity(3);
        if strength > 0.01
            && let Some(r) = arena.tracked_bounds(track)
        {
            // Radial gradients stretch with their box, so paint the glow in a
            // square centred on the pointer to keep it round on wide cards.
            let rad = self.size * r.width.max(r.height);
            let (cx, cy) = (center[0] * r.width, center[1] * r.height);
            kids.push(
                div()
                    .absolute()
                    .inset(Some(cy - rad), None, None, Some(cx - rad))
                    .w(rad * 2.0)
                    .h(rad * 2.0)
                    .bg_gradient(Gradient::radial_stops(
                        [0.5, 0.5],
                        0.5,
                        &[color.with_alpha(0.16 * strength), color.with_alpha(0.0)],
                    ))
                    .build(arena),
            );
        }
        kids.push(
            div()
                .col()
                .w_full()
                .p(self.padding.unwrap_or(theme.space.lg))
                .child(self.child)
                .build(arena),
        );
        let border = c.border.lerp(color, 0.55 * strength);
        div()
            .col()
            .track_bounds(track)
            .bg(c.surface)
            .border(1.0, border)
            .rounded(radius)
            .clip()
            .children(kids)
            .build(arena)
    }
}

/// Container with a bright comet of light orbiting its border (`border beam`).
/// Pauses on a static border when the app requests reduced motion.
#[derive(Debug, Clone, Copy)]
pub struct BorderBeam {
    child: NodeId,
    width: f32,
    period_secs: f32,
    colors: Option<[Rgba; 2]>,
    padding: Option<f32>,
}

impl BorderBeam {
    /// Wraps `child` with a 1.5px animated beam border.
    #[must_use]
    pub const fn new(child: NodeId) -> Self {
        Self {
            child,
            width: 1.5,
            period_secs: 4.0,
            colors: None,
            padding: None,
        }
    }

    /// Border (beam) thickness in logical pixels.
    #[must_use]
    pub const fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Seconds per full orbit (default `4.0`).
    #[must_use]
    pub const fn period_secs(mut self, secs: f32) -> Self {
        self.period_secs = secs;
        self
    }

    /// Tail and head colours of the beam (default `info` -> `accent`).
    #[must_use]
    pub const fn colors(mut self, tail: Rgba, head: Rgba) -> Self {
        self.colors = Some([tail, head]);
        self
    }

    /// Inner padding (defaults to `theme.space.lg`).
    #[must_use]
    pub const fn padding(mut self, padding: f32) -> Self {
        self.padding = Some(padding);
        self
    }

    /// Emits the bordered container into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let radius = theme.radius.lg;
        let [tail, head] = self.colors.unwrap_or([c.info, c.accent]);
        let mut kids = Vec::with_capacity(2);
        if !arena.reduced_motion {
            let deg = arena.loop_phase(self.period_secs) * 360.0;
            let clear = head.with_alpha(0.0);
            kids.push(
                div()
                    .absolute()
                    .inset_all(0.0)
                    .rounded(radius)
                    .bg_gradient(Gradient::conic_stops(
                        deg,
                        &[clear, clear, clear, tail.with_alpha(0.6), head],
                    ))
                    .build(arena),
            );
        }
        kids.push(
            div()
                .col()
                .w_full()
                .grow(1.0)
                .p(self.padding.unwrap_or(theme.space.lg))
                .bg(c.surface)
                .rounded((radius - self.width).max(0.0))
                .child(self.child)
                .build(arena),
        );
        div()
            .col()
            .p(self.width)
            .bg(c.border)
            .rounded(radius)
            .clip()
            .children(kids)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glow_card_should_skip_the_glow_layer_until_hovered() {
        let theme = EayTheme::dark();
        let mut arena = UiArena::default();
        let body = div().build(&mut arena);
        let card = GlowCard::new(1, body).build(&mut arena, &theme);
        assert_eq!(arena.nodes[card].children.len(), 1);
    }

    #[test]
    fn border_beam_should_drop_the_beam_under_reduced_motion() {
        let theme = EayTheme::dark();
        let mut arena = UiArena::default();
        let body = div().build(&mut arena);
        let moving = BorderBeam::new(body).build(&mut arena, &theme);
        assert_eq!(arena.nodes[moving].children.len(), 2);
        arena.reduced_motion = true;
        let body = div().build(&mut arena);
        let still = BorderBeam::new(body).build(&mut arena, &theme);
        assert_eq!(arena.nodes[still].children.len(), 1);
    }
}
