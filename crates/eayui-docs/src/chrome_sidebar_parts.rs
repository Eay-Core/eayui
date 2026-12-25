//! Sidebar section header and link rows.

use eayui_components::{Icon, IconKind};
use eayui_core::{
    Action, CursorStyle, EayTheme, NodeId, UiArena, div, text, text_medium, text_mono,
    text_no_wrap, text_semibold,
};

/// Section header row with leading chevron/icon and right-aligned item count.
pub(crate) fn section_header(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: &str,
    icon: IconKind,
    open: bool,
    count: usize,
    action: impl Into<Action>,
) -> NodeId {
    let c = &theme.colors;
    let chev = Icon::new(if open {
        IconKind::ChevronDown
    } else {
        IconKind::ChevronRight
    })
    .size(11.5)
    .color(c.text_muted)
    .build(arena, theme);
    let glyph = Icon::new(icon)
        .size(12.5)
        .color(c.text_muted)
        .build(arena, theme);
    let title = text_semibold(arena, label, c.text, theme.type_scale.small);
    let left = div()
        .row()
        .items_center()
        .gap(6.0)
        .min_w(0.0)
        .children([chev, glyph, text_no_wrap(arena, title)])
        .build(arena);
    let cnt = text_mono(arena, format!("{count}"), c.text_muted, 10.5);
    div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .gap(6.0)
        .px(theme.space.sm)
        .py(6.0)
        .rounded(theme.radius.sm)
        .hover_bg(c.elevated)
        .cursor(CursorStyle::Pointer)
        .on_click(action)
        .children([left, text_no_wrap(arena, cnt)])
        .build(arena)
}

/// Sidebar nav link with leading icon and an accent rail when active.
pub(crate) fn sidebar_link(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: &str,
    icon: IconKind,
    active: bool,
    action: impl Into<Action>,
) -> NodeId {
    let c = &theme.colors;
    let icon_color = if active { c.accent } else { c.text_muted };
    let glyph = Icon::new(icon)
        .size(13.0)
        .color(icon_color)
        .build(arena, theme);
    let lbl = if active {
        text_medium(arena, label, c.text, theme.type_scale.small)
    } else {
        text(arena, label, c.text_muted, theme.type_scale.small)
    };
    let rail = div()
        .w(2.0)
        .h(14.0)
        .rounded(1.0)
        .bg(if active { c.accent } else { c.canvas })
        .build(arena);
    let mut row = div()
        .row()
        .w_full()
        .items_center()
        .gap(8.0)
        .px(theme.space.sm)
        .py(5.0)
        .rounded(theme.radius.sm)
        .hover_bg(c.elevated)
        .on_click(action)
        .children([rail, glyph, lbl]);
    if active {
        row = row
            .bg(c.elevated)
            .track_bounds(crate::sidebar_scroll::ACTIVE_ROW);
    }
    row.build(arena)
}
