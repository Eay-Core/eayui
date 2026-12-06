//! Themed building blocks for eayui apps.
//!
//! Every colour, spacing and font size here comes from [`EayTheme`] roles.
//! Fixed component geometry (switch track, progress bar thickness) lives in
//! named constants below so it is never an anonymous literal.

use eayui_core::{ActionId, EayTheme, NodeId, UiArena, div, text};

/// Height of the progress bar track and fill.
const PROGRESS_HEIGHT: f32 = 6.0;
/// Minimum visible fill so a 0% bar still shows where the track starts.
const PROGRESS_MIN_FILL: f32 = 4.0;
/// Switch track width.
const SWITCH_TRACK_W: f32 = 36.0;
/// Switch track height.
const SWITCH_TRACK_H: f32 = 20.0;
/// Switch knob diameter.
const SWITCH_KNOB: f32 = 14.0;
/// Gap between the knob and the track edge. Borders are drawn, not laid out,
/// so this is measured from the outer edge of the track.
const SWITCH_INSET: f32 = 3.0;
/// Knob offset when on. Kept at its original value (one px short of a
/// symmetric `TRACK_W - KNOB - INSET`) to keep pixel parity.
const SWITCH_ON_OFFSET: f32 = 18.0;
/// Default width of a text input until inputs get a builder (EAYU-17).
const TEXT_INPUT_DEFAULT_W: f32 = 320.0;
/// Hairline border width shared by all bordered components.
const BORDER_W: f32 = 1.0;
/// Opacity of status-colour washes behind badges.
const TINT_BADGE: f32 = 0.15;
/// Opacity of status-colour washes behind banners.
const TINT_BANNER: f32 = 0.08;
/// Opacity of status-coloured outlines on banners.
const TINT_BANNER_BORDER: f32 = 0.35;

/// Geometry that predates the token scale and sits off the 4px grid.
///
/// Kept so the token migration renders pixel-identical. Each value moves
/// onto the scale when its component gets a style struct (EAYU-13/16/17).
mod legacy {
    /// Button horizontal padding.
    pub const BUTTON_PAD_X: f32 = 14.0;
    /// Button vertical padding.
    pub const BUTTON_PAD_Y: f32 = 9.0;
    /// Gap between a card's header and its children.
    pub const CARD_GAP: f32 = 14.0;
    /// Card inner padding.
    pub const CARD_PAD: f32 = 18.0;
    /// Gap between a stat value and its badge, and between switch and label.
    pub const INLINE_GAP: f32 = 10.0;
    /// Text input vertical padding.
    pub const INPUT_PAD_Y: f32 = 10.0;
    /// Tab horizontal padding.
    pub const TAB_PAD_X: f32 = 14.0;
    /// Gap between tabs.
    pub const TAB_GAP: f32 = 6.0;
    /// Alert banner inner padding.
    pub const BANNER_PAD: f32 = 14.0;
}

/// Visual weight of a [`button`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    /// Solid accent fill; the main action on a screen.
    Primary,
    /// Elevated fill with a hairline border.
    Secondary,
    /// No fill until hovered.
    Ghost,
    /// Destructive action, tinted with `danger`.
    Danger,
}

/// Resolved colours for one button variant.
#[derive(Debug, Clone, Copy, PartialEq)]
struct ButtonColors {
    bg: Option<eayui_core::Rgba>,
    hover: Option<eayui_core::Rgba>,
    fg: eayui_core::Rgba,
    border: Option<eayui_core::Rgba>,
}

fn button_colors(theme: &EayTheme, variant: ButtonVariant) -> ButtonColors {
    let c = &theme.colors;
    match variant {
        ButtonVariant::Primary => ButtonColors {
            bg: Some(c.accent),
            hover: Some(c.accent_hover),
            fg: c.on_accent,
            border: None,
        },
        ButtonVariant::Secondary => ButtonColors {
            bg: Some(c.elevated),
            hover: Some(c.hover),
            fg: c.text,
            border: Some(c.border),
        },
        ButtonVariant::Ghost => ButtonColors {
            bg: None,
            hover: Some(c.elevated),
            fg: c.text_secondary,
            border: None,
        },
        ButtonVariant::Danger => ButtonColors {
            bg: Some(c.danger.with_alpha(0.18)),
            hover: Some(c.danger.with_alpha(0.28)),
            fg: c.danger,
            border: Some(c.danger.with_alpha(0.4)),
        },
    }
}

/// A clickable button that dispatches `on_click` when pressed.
pub fn button(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: &str,
    variant: ButtonVariant,
    on_click: ActionId,
) -> NodeId {
    let colors = button_colors(theme, variant);

    let label_node = text(arena, label, colors.fg, theme.type_scale.body);
    let mut builder = div()
        .row()
        .px(legacy::BUTTON_PAD_X)
        .py(legacy::BUTTON_PAD_Y)
        .rounded(theme.radius.sm)
        .on_click(on_click)
        .child(label_node);

    if let Some(bg) = colors.bg {
        builder = builder.bg(bg);
    }
    if let Some(hover) = colors.hover {
        builder = builder.hover_bg(hover);
    }
    if let Some(border) = colors.border {
        builder = builder.border(BORDER_W, border);
    }

    builder.build(arena)
}

/// Semantic tone for badges and banners.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeTone {
    /// No emphasis.
    Neutral,
    /// Uses the theme accent.
    Accent,
    /// Deprecated hue-named alias for [`BadgeTone::Accent`].
    #[deprecated(note = "use `BadgeTone::Accent`")]
    Cyan,
    /// Positive status.
    Success,
    /// Cautionary status.
    Warning,
    /// Error or destructive status.
    Danger,
}

impl BadgeTone {
    /// Collapses legacy aliases so matches only handle canonical tones.
    #[expect(deprecated, reason = "mapping the legacy alias to its replacement")]
    fn canonical(self) -> Self {
        match self {
            BadgeTone::Cyan => BadgeTone::Accent,
            other => other,
        }
    }
}

/// `(background, foreground)` for a badge of the given tone.
fn badge_colors(theme: &EayTheme, tone: BadgeTone) -> (eayui_core::Rgba, eayui_core::Rgba) {
    let c = &theme.colors;
    #[expect(deprecated, reason = "`canonical()` already removed the alias")]
    match tone.canonical() {
        BadgeTone::Neutral => (c.elevated, c.text_secondary),
        BadgeTone::Accent | BadgeTone::Cyan => (c.accent_subtle, c.accent),
        BadgeTone::Success => (c.success.with_alpha(TINT_BADGE), c.success),
        BadgeTone::Warning => (c.warning.with_alpha(TINT_BADGE), c.warning),
        BadgeTone::Danger => (c.danger.with_alpha(TINT_BADGE), c.danger),
    }
}

/// A small non-interactive status label.
pub fn badge(arena: &mut UiArena, theme: &EayTheme, label: &str, tone: BadgeTone) -> NodeId {
    let (bg, fg) = badge_colors(theme, tone);

    let txt = text(arena, label, fg, theme.type_scale.caption);
    div()
        .row()
        .px(theme.space.sm)
        .py(theme.space.xs)
        .bg(bg)
        .rounded(theme.radius.sm)
        .child(txt)
        .build(arena)
}

/// A bordered surface with a title, optional subtitle and arbitrary children.
pub fn card(
    arena: &mut UiArena,
    theme: &EayTheme,
    title: &str,
    subtitle: Option<&str>,
    children: Vec<NodeId>,
) -> NodeId {
    let c = &theme.colors;
    let mut header_children = vec![text(arena, title, c.text, theme.type_scale.label)];
    if let Some(sub) = subtitle {
        header_children.push(text(arena, sub, c.text_muted, theme.type_scale.small));
    }

    let header = div()
        .col()
        .gap(theme.space.xs)
        .children(header_children)
        .build(arena);

    div()
        .col()
        .gap(legacy::CARD_GAP)
        .p(legacy::CARD_PAD)
        .bg(c.surface)
        .border(BORDER_W, c.border)
        .rounded(theme.radius.md)
        .child(header)
        .children(children)
        .build(arena)
}

/// A labelled figure, optionally followed by a badge.
pub fn stat_tile(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: &str,
    value: &str,
    tag: Option<(&str, BadgeTone)>,
) -> NodeId {
    let c = &theme.colors;
    let lbl = text(arena, label, c.text_muted, theme.type_scale.caption);
    let val = text(arena, value, c.text, theme.type_scale.title);

    let mut row_items = vec![val];
    if let Some((tag_text, tone)) = tag {
        row_items.push(badge(arena, theme, tag_text, tone));
    }

    let value_row = div()
        .row()
        .gap(legacy::INLINE_GAP)
        .children(row_items)
        .build(arena);

    div()
        .col()
        .gap(theme.space.sm)
        .p(theme.space.lg)
        .grow(1.0)
        .bg(c.surface)
        .border(BORDER_W, c.border)
        .rounded(theme.radius.md)
        .child(lbl)
        .child(value_row)
        .build(arena)
}

/// Width of the filled part of a progress bar. `ratio` is clamped to `0..=1`.
fn progress_fill_width(width: f32, ratio: f32) -> f32 {
    (width * ratio.clamp(0.0, 1.0)).max(PROGRESS_MIN_FILL)
}

/// A horizontal bar showing `ratio` (0.0–1.0) of `width` filled.
pub fn progress_bar(arena: &mut UiArena, theme: &EayTheme, width: f32, ratio: f32) -> NodeId {
    let fill = div()
        .h(PROGRESS_HEIGHT)
        .w(progress_fill_width(width, ratio))
        .bg(theme.colors.accent)
        .rounded(theme.radius.sm)
        .build(arena);

    div()
        .row()
        .w(width)
        .h(PROGRESS_HEIGHT)
        .bg(theme.colors.elevated)
        .rounded(theme.radius.sm)
        .child(fill)
        .build(arena)
}

/// Left padding that places the knob at the start (off) or end (on) of the track.
fn switch_knob_offset(enabled: bool) -> f32 {
    if enabled {
        SWITCH_ON_OFFSET
    } else {
        SWITCH_INSET
    }
}

/// A labelled on/off switch that dispatches `on_click` when toggled.
pub fn switch_toggle(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: &str,
    enabled: bool,
    on_click: ActionId,
) -> NodeId {
    let c = &theme.colors;
    let (track_bg, knob_bg) = if enabled {
        (c.accent, c.on_accent)
    } else {
        (c.elevated, c.text_muted)
    };

    let knob = div()
        .w(SWITCH_KNOB)
        .h(SWITCH_KNOB)
        .bg(knob_bg)
        .rounded(theme.radius.full)
        .build(arena);

    let track = div()
        .row()
        .w(SWITCH_TRACK_W)
        .h(SWITCH_TRACK_H)
        .px(switch_knob_offset(enabled))
        .py(SWITCH_INSET)
        .bg(track_bg)
        .border(BORDER_W, c.border)
        .rounded(theme.radius.full)
        .child(knob)
        .build(arena);

    let txt = text(arena, label, c.text, theme.type_scale.body);

    div()
        .row()
        .gap(legacy::INLINE_GAP)
        .py(theme.space.xs)
        .on_click(on_click)
        .child(track)
        .child(txt)
        .build(arena)
}

/// A single-line text field. Shows `placeholder` in muted text when empty.
pub fn text_input(
    arena: &mut UiArena,
    theme: &EayTheme,
    value: &str,
    placeholder: &str,
    focused: bool,
    on_click: ActionId,
) -> NodeId {
    let c = &theme.colors;
    let (display_str, txt_color) = if value.is_empty() {
        (placeholder, c.text_muted)
    } else {
        (value, c.text)
    };

    let border_col = if focused { c.focus_ring } else { c.border };

    let txt_node = text(arena, display_str, txt_color, theme.type_scale.body);

    div()
        .row()
        .w(TEXT_INPUT_DEFAULT_W)
        .px(theme.space.md)
        .py(legacy::INPUT_PAD_Y)
        .bg(c.elevated)
        .hover_bg(c.hover)
        .border(BORDER_W, border_col)
        .rounded(theme.radius.md)
        .on_click(on_click)
        .child(txt_node)
        .build(arena)
}

/// A segmented tab strip. `items` pairs each label with the action it fires.
pub fn tabs(
    arena: &mut UiArena,
    theme: &EayTheme,
    items: &[(&str, ActionId)],
    active_index: usize,
) -> NodeId {
    let c = &theme.colors;
    let mut tab_nodes = Vec::with_capacity(items.len());

    for (idx, &(label, action_id)) in items.iter().enumerate() {
        let (fg, bg) = if idx == active_index {
            (c.text, c.elevated)
        } else {
            (c.text_muted, c.surface)
        };

        let lbl = text(arena, label, fg, theme.type_scale.body);
        let tab = div()
            .row()
            .px(legacy::TAB_PAD_X)
            .py(theme.space.sm)
            .bg(bg)
            .hover_bg(c.hover)
            .rounded(theme.radius.sm)
            .on_click(action_id)
            .child(lbl)
            .build(arena);
        tab_nodes.push(tab);
    }

    div()
        .row()
        .gap(legacy::TAB_GAP)
        .p(theme.space.xs)
        .bg(c.surface)
        .border(BORDER_W, c.border)
        .rounded(theme.radius.md)
        .children(tab_nodes)
        .build(arena)
}

/// Emphasis colour for a banner of the given tone.
fn banner_color(theme: &EayTheme, tone: BadgeTone) -> eayui_core::Rgba {
    let c = &theme.colors;
    #[expect(deprecated, reason = "`canonical()` already removed the alias")]
    match tone.canonical() {
        BadgeTone::Accent | BadgeTone::Cyan | BadgeTone::Neutral => c.accent,
        BadgeTone::Success => c.success,
        BadgeTone::Warning => c.warning,
        BadgeTone::Danger => c.danger,
    }
}

/// A tinted full-width message with a title line and body text.
pub fn alert_banner(
    arena: &mut UiArena,
    theme: &EayTheme,
    title: &str,
    message: &str,
    tone: BadgeTone,
) -> NodeId {
    let accent = banner_color(theme, tone);

    let t_node = text(arena, title, accent, theme.type_scale.body);
    let m_node = text(
        arena,
        message,
        theme.colors.text_secondary,
        theme.type_scale.small,
    );

    div()
        .col()
        .gap(theme.space.xs)
        .p(legacy::BANNER_PAD)
        .bg(accent.with_alpha(TINT_BANNER))
        .border(BORDER_W, accent.with_alpha(TINT_BANNER_BORDER))
        .rounded(theme.radius.md)
        .child(t_node)
        .child(m_node)
        .build(arena)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primary_button_should_draw_label_in_on_accent() {
        let t = EayTheme::default();
        assert_eq!(
            button_colors(&t, ButtonVariant::Primary).fg,
            t.colors.on_accent
        );
    }

    #[test]
    fn primary_button_should_fill_with_accent() {
        let t = EayTheme::default();
        assert_eq!(
            button_colors(&t, ButtonVariant::Primary).bg,
            Some(t.colors.accent)
        );
    }

    #[test]
    fn ghost_button_should_have_no_resting_fill() {
        let t = EayTheme::default();
        assert_eq!(button_colors(&t, ButtonVariant::Ghost).bg, None);
    }

    #[test]
    #[expect(deprecated, reason = "verifying the legacy alias still renders")]
    fn cyan_badge_should_render_like_accent_badge() {
        let t = EayTheme::default();
        assert_eq!(
            badge_colors(&t, BadgeTone::Cyan),
            badge_colors(&t, BadgeTone::Accent)
        );
    }

    #[test]
    fn neutral_banner_should_use_accent() {
        let t = EayTheme::default();
        assert_eq!(banner_color(&t, BadgeTone::Neutral), t.colors.accent);
    }

    #[test]
    fn progress_fill_should_clamp_ratio_above_one() {
        assert_eq!(progress_fill_width(200.0, 1.5), 200.0);
    }

    #[test]
    fn progress_fill_should_keep_minimum_when_empty() {
        assert_eq!(progress_fill_width(200.0, 0.0), PROGRESS_MIN_FILL);
    }

    #[test]
    fn switch_knob_should_sit_at_inset_when_off() {
        assert_eq!(switch_knob_offset(false), SWITCH_INSET);
    }

    #[test]
    fn switch_knob_should_stay_inside_track_when_on() {
        assert!(switch_knob_offset(true) + SWITCH_KNOB <= SWITCH_TRACK_W - SWITCH_INSET);
    }
}
