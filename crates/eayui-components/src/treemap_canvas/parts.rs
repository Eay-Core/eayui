//! Continuation of `mod.rs` (split to stay under 600 lines).

use super::*;

pub(super) fn resolve_tile_palette(
    theme: &EayTheme,
    tone: TreemapTone,
    custom: Option<Rgba>,
    selected: bool,
) -> TilePalette {
    let base = tone_base_color(theme, tone, custom);
    let dark_mode = theme.colors.canvas.r < 0.5;
    let (a_top, a_bot, a_hover) = if selected {
        if dark_mode {
            (0.34, 0.19, 0.38)
        } else {
            (0.28, 0.16, 0.32)
        }
    } else if dark_mode {
        (0.22, 0.10, 0.28)
    } else {
        (0.18, 0.08, 0.24)
    };
    TilePalette {
        accent: base,
        grad_top: base.with_alpha(a_top),
        grad_bottom: base.with_alpha(a_bot),
        hover_bg: base.with_alpha(a_hover),
        border: if selected {
            base
        } else {
            base.with_alpha(if dark_mode { 0.44 } else { 0.38 })
        },
        badge_bg: base.with_alpha(if dark_mode { 0.24 } else { 0.16 }),
        badge_text: if dark_mode { theme.colors.text } else { base },
        dark_mode,
    }
}
