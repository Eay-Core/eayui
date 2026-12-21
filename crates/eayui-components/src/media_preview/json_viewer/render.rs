//! GPU rendering helpers (toolbar, rows, footer) for [`super::JsonViewer`].

use super::*;
use crate::{Icon, IconKind};
use eayui_core::{AccessRole, Accessible, text_medium};

fn tool_btn(
    arena: &mut UiArena,
    theme: &EayTheme,
    icon: IconKind,
    label: &str,
    tint: Rgba,
    action: ActionId,
) -> NodeId {
    let c = &theme.colors;
    div()
        .row()
        .items_center()
        .gap(4.0)
        .px(7.0)
        .py(3.0)
        .rounded(theme.radius.sm)
        .bg(c.elevated)
        .border(BORDER_W, c.border)
        .hover_bg(c.hover)
        .on_click(Action::from_id(action))
        .accessible(Accessible::new(AccessRole::Button, label))
        .children([
            Icon::new(icon).size(11.0).color(tint).build(arena, theme),
            text_mono(arena, label, tint, 10.0),
        ])
        .build(arena)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_toolbar(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: ResolvedJsonViewerStyle,
    title: &str,
    node_count: usize,
    is_filtered: bool,
    on_expand_all: Option<ActionId>,
    on_collapse_all: Option<ActionId>,
    on_copy: Option<ActionId>,
    copied: bool,
) -> NodeId {
    let c = &theme.colors;
    let icon_badge = div()
        .w(22.0)
        .h(22.0)
        .items_center()
        .justify_center()
        .rounded(theme.radius.sm)
        .bg(c.accent_subtle)
        .child(
            Icon::new(IconKind::Code)
                .size(12.0)
                .color(c.accent)
                .build(arena, theme),
        )
        .build(arena);

    let count_text = if is_filtered {
        format!(
            "{node_count} {}",
            if node_count == 1 { "match" } else { "matches" }
        )
    } else {
        format!(
            "{node_count} {}",
            if node_count == 1 { "node" } else { "nodes" }
        )
    };
    let count_pill = div()
        .px(6.0)
        .py(1.5)
        .rounded(theme.radius.full)
        .bg(if is_filtered {
            c.accent_subtle
        } else {
            c.elevated
        })
        .border(BORDER_W, if is_filtered { c.accent } else { c.border })
        .child(text_mono(
            arena,
            count_text,
            if is_filtered { c.accent } else { c.text_muted },
            9.5,
        ))
        .build(arena);

    let mut tools = Vec::new();
    if let Some(a) = on_expand_all {
        tools.push(tool_btn(
            arena,
            theme,
            IconKind::Plus,
            "Expand",
            c.text_secondary,
            a,
        ));
    }
    if let Some(a) = on_collapse_all {
        tools.push(tool_btn(
            arena,
            theme,
            IconKind::Minus,
            "Collapse",
            c.text_secondary,
            a,
        ));
    }
    if let Some(a) = on_copy {
        let (icon, lbl, tint) = if copied {
            (IconKind::Check, "Copied", c.success)
        } else {
            (IconKind::Copy, "Copy", c.text_secondary)
        };
        tools.push(tool_btn(arena, theme, icon, lbl, tint, a));
    }

    div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .gap(8.0)
        .px(12.0)
        .py(8.0)
        .bg(s.chrome_bg)
        .border_bottom(BORDER_W, s.border)
        .children([
            div()
                .row()
                .items_center()
                .gap(8.0)
                .children([
                    icon_badge,
                    text_medium(arena, title, c.text, 12.0),
                    count_pill,
                ])
                .build(arena),
            div()
                .row()
                .items_center()
                .gap(6.0)
                .children(tools)
                .build(arena),
        ])
        .build(arena)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_row(
    arena: &mut UiArena,
    theme: &EayTheme,
    pal: &JsonSyntaxPalette,
    row: &FlatRow,
    line_num: usize,
    show_line_numbers: bool,
    is_sel: bool,
    click_action: Option<ActionId>,
) -> NodeId {
    let c = &theme.colors;
    let mut parts = Vec::new();

    // Left 2px selection indicator bar (always present so text never shifts).
    parts.push(
        div()
            .w(2.0)
            .h(16.0)
            .rounded(1.0)
            .bg(if is_sel {
                c.accent
            } else {
                Rgba::rgba8(0, 0, 0, 0)
            })
            .build(arena),
    );

    // Optional mono line number gutter.
    if show_line_numbers {
        parts.push(
            div()
                .w(26.0)
                .row()
                .justify_end()
                .pr(6.0)
                .child(text_mono(
                    arena,
                    line_num.to_string(),
                    if is_sel {
                        c.text_secondary
                    } else {
                        c.text_muted
                    },
                    10.0,
                ))
                .build(arena),
        );
    }

    // Vertical hairline indent guide rails (zero Unicode box-drawing chars).
    for _ in 0..row.depth {
        parts.push(
            div()
                .w(16.0)
                .h(20.0)
                .row()
                .items_center()
                .pl(6.0)
                .child(div().w(1.0).h(20.0).bg(c.border).build(arena))
                .build(arena),
        );
    }

    // Crisp GPU disclosure chevron for containers, subtle dot for leaves.
    let disclosure = if row.is_container {
        let kind = if row.is_collapsed {
            IconKind::ChevronRight
        } else {
            IconKind::ChevronDown
        };
        div()
            .w(14.0)
            .h(14.0)
            .items_center()
            .justify_center()
            .child(
                Icon::new(kind)
                    .size(11.0)
                    .color(if is_sel { c.accent } else { c.text_secondary })
                    .build(arena, theme),
            )
            .build(arena)
    } else {
        div()
            .w(14.0)
            .h(14.0)
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(3.5)
                    .h(3.5)
                    .rounded(2.0)
                    .bg(if is_sel { c.accent } else { c.text_muted })
                    .build(arena),
            )
            .build(arena)
    };
    parts.push(disclosure);

    // Key (object property or array index).
    if let Some(ref k) = row.key {
        if row.is_array_item {
            parts.push(
                div()
                    .px(4.0)
                    .py(0.5)
                    .rounded(3.0)
                    .bg(c.elevated)
                    .child(text_mono(arena, format!("[{k}]"), c.text_muted, 10.0))
                    .build(arena),
            );
        } else {
            parts.push(text_mono(arena, format!("\"{k}\":"), pal.key, 11.5));
        }
    }

    // Value or container summary badge + collapsed preview.
    if row.is_container {
        parts.push(
            div()
                .px(5.5)
                .py(1.0)
                .rounded(theme.radius.sm)
                .bg(c.elevated)
                .border(BORDER_W, c.border)
                .child(text_mono(
                    arena,
                    row.summary.as_str(),
                    c.text_secondary,
                    10.0,
                ))
                .build(arena),
        );
        if let Some(ref preview) = row.collapsed_preview {
            parts.push(text_mono(arena, preview.as_str(), c.text_muted, 10.5));
        }
    } else if row.value_kind == "null" {
        parts.push(
            div()
                .px(5.0)
                .py(0.5)
                .rounded(theme.radius.sm)
                .bg(c.elevated)
                .child(text_mono(arena, "null", pal.null, 10.5))
                .build(arena),
        );
    } else {
        parts.push(text_mono(
            arena,
            row.summary.as_str(),
            row.value_color,
            11.5,
        ));
    }

    let row_label = match &row.key {
        Some(k) if row.is_array_item => format!("[{k}] {}", row.summary),
        Some(k) => format!("{k}: {}", row.summary),
        None if !row.summary.is_empty() => row.summary.clone(),
        None => "JSON item".to_string(),
    };
    let mut info = Accessible::new(AccessRole::TreeItem, row_label).selected(is_sel);
    if row.is_container {
        info = info.expanded(!row.is_collapsed);
    }
    let mut line = div()
        .row()
        .w_full()
        .items_center()
        .gap(5.0)
        .pl(6.0)
        .pr(12.0)
        .py(2.0)
        .bg(if is_sel {
            c.accent_subtle
        } else {
            Rgba::rgba8(0, 0, 0, 0)
        })
        .accessible(info)
        .children(parts);
    if let Some(a) = click_action {
        line = line.on_click(Action::from_id(a)).hover_bg(c.hover);
    }
    line.build(arena)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_footer(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: ResolvedJsonViewerStyle,
    selected_path: &str,
    selected_kind: Option<&str>,
    on_copy_path: Option<ActionId>,
    copied_path: bool,
) -> NodeId {
    let c = &theme.colors;
    let mut left = vec![
        div()
            .px(6.0)
            .py(1.5)
            .rounded(theme.radius.sm)
            .bg(c.elevated)
            .border(BORDER_W, c.border)
            .child(text_mono(arena, selected_path, c.text, 10.5))
            .build(arena),
    ];
    if let Some(kind) = selected_kind {
        left.push(
            div()
                .px(5.5)
                .py(1.5)
                .rounded(theme.radius.full)
                .bg(c.accent_subtle)
                .child(text_mono(arena, kind, c.accent, 9.5))
                .build(arena),
        );
    }

    let right = if let Some(a) = on_copy_path {
        let (icon, lbl, tint) = if copied_path {
            (IconKind::Check, "Path Copied", c.success)
        } else {
            (IconKind::Copy, "Copy Path", c.text_secondary)
        };
        tool_btn(arena, theme, icon, lbl, tint, a)
    } else {
        text_mono(
            arena,
            "Click container to fold · row to inspect",
            c.text_muted,
            10.0,
        )
    };

    div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .gap(8.0)
        .px(12.0)
        .py(6.5)
        .bg(s.chrome_bg)
        .border_top(BORDER_W, s.border)
        .children([
            div()
                .row()
                .items_center()
                .gap(6.0)
                .children(left)
                .build(arena),
            right,
        ])
        .build(arena)
}
