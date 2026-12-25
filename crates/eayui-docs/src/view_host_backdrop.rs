//! Page backdrop behind the docs views.

use super::*;
use crate::backdrop_art::{ART, picture};
use eayui_components::{PatternBackground, PatternKind};
use eayui_core::{EayTheme, ImageFit, Rgba};

/// Backdrops offered in glass mode, in picker order: the painted ones of
/// [`crate::backdrop_art`], then two quiet ones made of light.
pub(crate) const GLASS_BACKDROPS: [&str; 8] = [
    "Nebula", "Planet", "Aurora", "Ink", "Prism", "Dunes", "Grid", "Mono",
];
/// `localStorage` key holding the chosen glass backdrop index.
pub(crate) const GLASS_BACKDROP_PREF_KEY: &str = "eayui.glass.backdrop.v2";

/// How much of each picture shows, on a dark and on a light page: text sits right on it.
const ART_STRENGTH: [(f32, f32); ART] = [
    (0.78, 0.36),
    (0.82, 0.42),
    (0.75, 0.38),
    (0.42, 0.36),
    (0.44, 0.36),
    (0.48, 0.38),
];

/// One soft light: `(centre, radius, colour, strength)`, all normalised to the window.
type Light = ([f32; 2], f32, Rgba, f32);

/// The lights of the backdrops that are not pictures.
fn glass_lights(kind: usize, theme: &EayTheme) -> Vec<Light> {
    let c = &theme.colors;
    let [blue, _, _, violet, _] = c.chart;
    match kind {
        // Quiet light; the hairline grid does the work.
        6 => vec![
            ([0.15, 0.05], 0.60, blue, 0.36),
            ([0.90, 0.85], 0.60, violet, 0.30),
        ],
        // No hue at all: light and shade only.
        _ => vec![
            ([0.10, 0.0], 0.65, c.text, 0.20),
            ([0.95, 0.95], 0.70, c.text, 0.14),
            ([0.60, 0.40], 0.40, c.text, 0.07),
        ],
    }
}

/// Small preview of backdrop `kind` for the picker.
pub(crate) fn glass_swatch(arena: &mut UiArena, kind: usize, theme: &EayTheme) -> NodeId {
    let c = &theme.colors;
    let tile = div()
        .w_full()
        .h(28.0)
        .rounded(theme.radius.sm)
        .bg(EayTheme::dark().colors.canvas);
    if kind < ART {
        let id = picture(arena, kind, true);
        return tile.bg_image(id, ImageFit::Cover).build(arena);
    }
    let lights = glass_lights(kind, theme);
    let (a, b) = (lights[0].2, lights[1].2);
    tile.bg_linear(120.0, c.canvas.lerp(a, 0.75), c.canvas.lerp(b, 0.35))
        .build(arena)
}

impl DocsApp {
    /// Soft glows so the canvas is not a flat fill; in glass mode, the backdrop
    /// picked in the Liquid Glass Studio.
    pub(super) fn render_backdrop(&self, arena: &mut UiArena) -> NodeId {
        let c = &self.theme.colors;
        let luma = (0.299 * c.canvas.r + 0.587 * c.canvas.g + 0.114 * c.canvas.b).clamp(0.0, 1.0);
        let strength = 1.0 - 0.4 * luma;
        let kind = self.nav.glass_backdrop;
        if self.nav.glass && kind < ART {
            let (dark, light) = ART_STRENGTH[kind];
            let id = picture(arena, kind, false);
            return div()
                .absolute()
                .inset_all(0.0)
                .bg_image(id, ImageFit::Cover)
                .opacity(dark + (light - dark) * luma)
                .build(arena);
        }
        let lights = if self.nav.glass {
            glass_lights(kind, &self.theme)
        } else {
            vec![
                ([0.12, 0.0], 0.55, c.accent, 0.16),
                ([0.92, 0.08], 0.45, c.info, 0.10),
                ([0.55, 1.05], 0.6, c.accent, 0.06),
            ]
        };
        let mut layers: Vec<NodeId> = lights
            .into_iter()
            .map(|(center, radius, color, a)| {
                // Eased falloff, so a light has no visible rim.
                let fade = [1.0, 0.58, 0.22, 0.05, 0.0].map(|k| color.with_alpha(a * strength * k));
                div()
                    .absolute()
                    .inset_all(0.0)
                    .bg_gradient(Gradient::radial_stops(center, radius, &fade))
                    .build(arena)
            })
            .collect();
        if self.nav.glass && kind == 6 {
            let grid = PatternBackground::new(arena.viewport_width, arena.viewport_height)
                .kind(PatternKind::Grid)
                .gap(44.0)
                .size(1.0)
                .color(c.text.with_alpha(0.10))
                .fade(0.35)
                .build(arena, &self.theme);
            layers.push(grid);
        }
        div()
            .absolute()
            .inset_all(0.0)
            .clip()
            .children(layers)
            .build(arena)
    }
}
