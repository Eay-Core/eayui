use eayui_core::{div, text, ActionId, EayTheme, NodeId, UiArena};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

pub fn button(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: &str,
    variant: ButtonVariant,
    on_click: ActionId,
) -> NodeId {
    let (bg, hover, fg, border) = match variant {
        ButtonVariant::Primary => (
            Some(theme.accent_cyan),
            Some(theme.accent_cyan_hover),
            theme.bg_canvas,
            None,
        ),
        ButtonVariant::Secondary => (
            Some(theme.bg_elevated),
            Some(theme.bg_hover),
            theme.text_primary,
            Some(theme.border_hairline),
        ),
        ButtonVariant::Ghost => (None, Some(theme.bg_elevated), theme.text_secondary, None),
        ButtonVariant::Danger => (
            Some(theme.status_danger.with_alpha(0.18)),
            Some(theme.status_danger.with_alpha(0.28)),
            theme.status_danger,
            Some(theme.status_danger.with_alpha(0.4)),
        ),
    };

    let label_node = text(arena, label, fg, 13.0);
    let mut builder = div()
        .row()
        .px(14.0)
        .py(9.0)
        .rounded(theme.radius_sm)
        .on_click(on_click)
        .child(label_node);

    if let Some(bg_col) = bg {
        builder = builder.bg(bg_col);
    }
    if let Some(hov_col) = hover {
        builder = builder.hover_bg(hov_col);
    }
    if let Some(border_col) = border {
        builder = builder.border(1.0, border_col);
    }

    builder.build(arena)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeTone {
    Neutral,
    Cyan,
    Success,
    Warning,
    Danger,
}

pub fn badge(arena: &mut UiArena, theme: &EayTheme, label: &str, tone: BadgeTone) -> NodeId {
    let (bg, fg) = match tone {
        BadgeTone::Neutral => (theme.bg_elevated, theme.text_secondary),
        BadgeTone::Cyan => (theme.accent_cyan_dim, theme.accent_cyan),
        BadgeTone::Success => (theme.status_success.with_alpha(0.15), theme.status_success),
        BadgeTone::Warning => (theme.status_warning.with_alpha(0.15), theme.status_warning),
        BadgeTone::Danger => (theme.status_danger.with_alpha(0.15), theme.status_danger),
    };

    let txt = text(arena, label, fg, 11.0);
    div()
        .row()
        .px(8.0)
        .py(4.0)
        .bg(bg)
        .rounded(theme.radius_sm)
        .child(txt)
        .build(arena)
}

pub fn card(
    arena: &mut UiArena,
    theme: &EayTheme,
    title: &str,
    subtitle: Option<&str>,
    children: Vec<NodeId>,
) -> NodeId {
    let mut header_children = vec![text(arena, title, theme.text_primary, 15.0)];
    if let Some(sub) = subtitle {
        header_children.push(text(arena, sub, theme.text_muted, 12.0));
    }

    let header = div()
        .col()
        .gap(4.0)
        .children(header_children)
        .build(arena);

    div()
        .col()
        .gap(14.0)
        .p(18.0)
        .bg(theme.bg_surface)
        .border(1.0, theme.border_hairline)
        .rounded(theme.radius_md)
        .child(header)
        .children(children)
        .build(arena)
}

pub fn stat_tile(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: &str,
    value: &str,
    tag: Option<(&str, BadgeTone)>,
) -> NodeId {
    let lbl = text(arena, label, theme.text_muted, 11.0);
    let val = text(arena, value, theme.text_primary, 22.0);

    let mut row_items = vec![val];
    if let Some((tag_text, tone)) = tag {
        row_items.push(badge(arena, theme, tag_text, tone));
    }

    let value_row = div().row().gap(10.0).children(row_items).build(arena);

    div()
        .col()
        .gap(8.0)
        .p(16.0)
        .grow(1.0)
        .bg(theme.bg_surface)
        .border(1.0, theme.border_hairline)
        .rounded(theme.radius_md)
        .child(lbl)
        .child(value_row)
        .build(arena)
}

pub fn progress_bar(arena: &mut UiArena, theme: &EayTheme, width: f32, ratio: f32) -> NodeId {
    let clamped = ratio.clamp(0.0, 1.0);
    let fill_width = (width * clamped).max(4.0);

    let fill = div()
        .h(6.0)
        .w(fill_width)
        .bg(theme.accent_cyan)
        .rounded(theme.radius_sm)
        .build(arena);

    div()
        .row()
        .w(width)
        .h(6.0)
        .bg(theme.bg_elevated)
        .rounded(theme.radius_sm)
        .child(fill)
        .build(arena)
}

pub fn switch_toggle(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: &str,
    enabled: bool,
    on_click: ActionId,
) -> NodeId {
    let track_bg = if enabled {
        theme.accent_cyan
    } else {
        theme.bg_elevated
    };
    let knob_bg = if enabled {
        theme.bg_canvas
    } else {
        theme.text_muted
    };

    let knob = div()
        .w(14.0)
        .h(14.0)
        .bg(knob_bg)
        .rounded(7.0)
        .build(arena);

    let track = div()
        .row()
        .w(36.0)
        .h(20.0)
        .px(if enabled { 18.0 } else { 3.0 })
        .py(3.0)
        .bg(track_bg)
        .border(1.0, theme.border_hairline)
        .rounded(10.0)
        .child(knob)
        .build(arena);

    let txt = text(arena, label, theme.text_primary, 13.0);

    div()
        .row()
        .gap(10.0)
        .py(4.0)
        .on_click(on_click)
        .child(track)
        .child(txt)
        .build(arena)
}

pub fn text_input(
    arena: &mut UiArena,
    theme: &EayTheme,
    value: &str,
    placeholder: &str,
    focused: bool,
    on_click: ActionId,
) -> NodeId {
    let (display_str, txt_color) = if value.is_empty() {
        (placeholder, theme.text_muted)
    } else {
        (value, theme.text_primary)
    };

    let border_col = if focused {
        theme.accent_cyan
    } else {
        theme.border_hairline
    };

    let txt_node = text(arena, display_str, txt_color, 13.0);

    div()
        .row()
        .w(320.0)
        .px(12.0)
        .py(10.0)
        .bg(theme.bg_elevated)
        .hover_bg(theme.bg_hover)
        .border(1.0, border_col)
        .rounded(theme.radius_md)
        .on_click(on_click)
        .child(txt_node)
        .build(arena)
}

pub fn tabs(
    arena: &mut UiArena,
    theme: &EayTheme,
    items: &[(&str, ActionId)],
    active_index: usize,
) -> NodeId {
    let mut tab_nodes = Vec::with_capacity(items.len());

    for (idx, (label, action_id)) in items.iter().enumerate() {
        let is_active = idx == active_index;
        let fg = if is_active {
            theme.text_primary
        } else {
            theme.text_muted
        };
        let bg = if is_active {
            theme.bg_elevated
        } else {
            theme.bg_surface
        };

        let lbl = text(arena, *label, fg, 13.0);
        let tab = div()
            .row()
            .px(14.0)
            .py(8.0)
            .bg(bg)
            .hover_bg(theme.bg_hover)
            .rounded(theme.radius_sm)
            .on_click(*action_id)
            .child(lbl)
            .build(arena);
        tab_nodes.push(tab);
    }

    div()
        .row()
        .gap(6.0)
        .p(4.0)
        .bg(theme.bg_surface)
        .border(1.0, theme.border_hairline)
        .rounded(theme.radius_md)
        .children(tab_nodes)
        .build(arena)
}

pub fn alert_banner(
    arena: &mut UiArena,
    theme: &EayTheme,
    title: &str,
    message: &str,
    tone: BadgeTone,
) -> NodeId {
    let accent = match tone {
        BadgeTone::Cyan | BadgeTone::Neutral => theme.accent_cyan,
        BadgeTone::Success => theme.status_success,
        BadgeTone::Warning => theme.status_warning,
        BadgeTone::Danger => theme.status_danger,
    };

    let t_node = text(arena, title, accent, 13.0);
    let m_node = text(arena, message, theme.text_secondary, 12.0);

    div()
        .col()
        .gap(4.0)
        .p(14.0)
        .bg(accent.with_alpha(0.08))
        .border(1.0, accent.with_alpha(0.35))
        .rounded(theme.radius_md)
        .child(t_node)
        .child(m_node)
        .build(arena)
}
