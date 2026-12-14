//! Continuation of `select.rs` (split to stay under 600 lines).

use super::*;

/// Pure style-resolution function for [`Select`].
#[must_use]
pub fn resolve_select_style(
    theme: &EayTheme,
    size: ControlSize,
    state: ControlState,
    open: bool,
    invalid: bool,
    overrides: SelectStyle,
) -> ResolvedSelectStyle {
    let c = &theme.colors;
    let (default_px, default_py, default_font, min_h) = match size {
        ControlSize::Sm => (10.0, 5.0, theme.type_scale.small, 30.0),
        ControlSize::Md => (12.0, 7.0, theme.type_scale.body, 36.0),
        ControlSize::Lg => (14.0, 9.0, theme.type_scale.label, 42.0),
    };

    let (default_bg, default_hover, default_fg) = if state.disabled {
        (c.surface, None, c.text_muted)
    } else {
        (c.elevated, Some(c.hover), c.text)
    };

    let (default_border, default_border_w) = if invalid {
        (
            c.danger,
            if (state.focused || open) && !state.disabled {
                FOCUS_RING_W
            } else {
                BORDER_W
            },
        )
    } else if (state.focused || open) && !state.disabled {
        (c.focus_ring, FOCUS_RING_W)
    } else {
        (c.border, BORDER_W)
    };

    ResolvedSelectStyle {
        trigger_bg: overrides.trigger_bg.unwrap_or(default_bg),
        hover_bg: overrides.hover_bg.or(default_hover),
        menu_bg: overrides.menu_bg.unwrap_or(c.elevated),
        active_option_bg: overrides.active_option_bg.unwrap_or(c.hover),
        border: overrides.border.unwrap_or(default_border),
        border_width: overrides.border_width.unwrap_or(default_border_w),
        fg: overrides.fg.unwrap_or(default_fg),
        placeholder_fg: overrides.placeholder_fg.unwrap_or(c.text_muted),
        radius: overrides.radius.unwrap_or(theme.radius.md),
        pad_x: overrides.pad_x.unwrap_or(default_px),
        pad_y: overrides.pad_y.unwrap_or(default_py),
        font_size: overrides.font_size.unwrap_or(default_font),
        min_h,
    }
}
