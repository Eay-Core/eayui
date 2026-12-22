//! Row emission for [`super::TreeView`]: keyboard bindings, checkboxes, loading rows, and the
//! fixed-height window that builds only the rows in view (#217).

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, CursorStyle, EayTheme, NamedKey, NodeId, ScrollId,
    UiArena, div, text_medium, text_semibold,
};

use super::{ResolvedTreeViewStyle, TreeCheckState, TreeNode};
use crate::virtual_rows::{RowWindow, spacer, window_range};
use crate::{BORDER_W, Badge, BadgeTone, Icon, IconKind};

/// Where a row sits in the tree: depth, position among its siblings, and parent action.
#[derive(Debug, Clone, Copy)]
pub(super) struct Place {
    depth: usize,
    position: usize,
    set_size: usize,
    parent: Option<ActionId>,
}

/// One entry of the flattened visible tree used for windowing.
enum Flat<'n, 'a> {
    Node(&'n TreeNode<'a>, Place),
    Loading(usize),
}

/// Emits sibling rows (and expanded subtrees) for `nodes` at `depth`.
pub(super) fn emit_siblings(
    arena: &mut UiArena,
    theme: &EayTheme,
    nodes: &[TreeNode<'_>],
    depth: usize,
    parent: Option<ActionId>,
    s: &ResolvedTreeViewStyle,
    out: &mut Vec<NodeId>,
) {
    for (i, node) in nodes.iter().enumerate() {
        let place = Place {
            depth,
            position: i + 1,
            set_size: nodes.len(),
            parent,
        };
        out.push(build_row(arena, theme, node, place, s, None));
        if node.is_branch()
            && let Some(branch_box) = arena.collapsible_box(
                0x72EE_0000_0000_0000 ^ node.on_click,
                node.expanded,
                |arena| {
                    let mut child_rows = Vec::new();
                    if node.loading {
                        child_rows.push(loading_row(arena, theme, depth + 1, s, None));
                    }
                    emit_siblings(
                        arena,
                        theme,
                        &node.children,
                        depth + 1,
                        Some(node.on_click),
                        s,
                        &mut child_rows,
                    );
                    div()
                        .col()
                        .w_full()
                        .gap(2.0)
                        .children(child_rows)
                        .build(arena)
                },
            )
        {
            out.push(branch_box);
        }
    }
}

/// Emits only the rows inside the scroll window; spacers keep the total height exact.
pub(super) fn emit_windowed(
    arena: &mut UiArena,
    theme: &EayTheme,
    nodes: &[TreeNode<'_>],
    s: &ResolvedTreeViewStyle,
    height: f32,
    scroll_id: ScrollId,
) -> Vec<NodeId> {
    let row_h = windowed_row_height(theme);
    let mut flat = Vec::new();
    flatten(nodes, 0, None, &mut flat);
    let offset = arena.scroll_offset(scroll_id);
    let (start, end) = window_range(
        RowWindow {
            offset,
            viewport: height,
            row_h,
        },
        flat.len(),
    );
    let mut out = Vec::with_capacity(end - start + 2);
    out.push(spacer(arena, start as f32 * row_h));
    for item in &flat[start..end] {
        let id = match *item {
            Flat::Node(node, place) => build_row(arena, theme, node, place, s, Some(row_h)),
            Flat::Loading(depth) => loading_row(arena, theme, depth, s, Some(row_h)),
        };
        out.push(id);
    }
    out.push(spacer(arena, (flat.len() - end) as f32 * row_h));
    out
}

/// Fixed row height used while windowing.
fn windowed_row_height(theme: &EayTheme) -> f32 {
    (theme.type_scale.small * 1.6 + 10.0).ceil().max(24.0)
}

/// Flattens the expanded, visible part of the tree in display order.
fn flatten<'n, 'a>(
    nodes: &'n [TreeNode<'a>],
    depth: usize,
    parent: Option<ActionId>,
    out: &mut Vec<Flat<'n, 'a>>,
) {
    for (i, node) in nodes.iter().enumerate() {
        let place = Place {
            depth,
            position: i + 1,
            set_size: nodes.len(),
            parent,
        };
        out.push(Flat::Node(node, place));
        if node.is_branch() && node.expanded {
            if node.loading {
                out.push(Flat::Loading(depth + 1));
            }
            flatten(&node.children, depth + 1, Some(node.on_click), out);
        }
    }
}

/// Builds one row and binds its arrow / `F2` keys to focus or dispatch other rows.
fn build_row(
    arena: &mut UiArena,
    theme: &EayTheme,
    node: &TreeNode<'_>,
    place: Place,
    s: &ResolvedTreeViewStyle,
    row_h: Option<f32>,
) -> NodeId {
    bind_keys(arena, node, place);
    let c = &theme.colors;
    let is_branch = node.is_branch();
    let fg = if node.selected {
        c.text
    } else {
        c.text_secondary
    };

    let mut parts = Vec::new();
    if place.depth > 0 {
        parts.push(div().w(place.depth as f32 * s.indent).h(1.0).build(arena));
    }
    if let Some(on_check) = node.on_check {
        parts.push(check_box(arena, theme, node, on_check));
    }
    if is_branch {
        let chev_kind = if node.expanded {
            IconKind::ChevronDown
        } else {
            IconKind::ChevronRight
        };
        let chev = Icon::new(chev_kind)
            .size(11.0)
            .color(c.text_muted)
            .build(arena, theme);
        parts.push(match node.on_toggle {
            Some(toggle) => div()
                .cursor(CursorStyle::Pointer)
                .tab_stop(false)
                .on_click(Action::from_id(toggle))
                .accessible(
                    Accessible::new(AccessRole::Button, format!("Toggle {}", node.label))
                        .expanded(node.expanded),
                )
                .child(chev)
                .build(arena),
            None => chev,
        });
    } else {
        parts.push(div().w(11.0).h(11.0).build(arena));
    }

    let icon_kind = node.icon.unwrap_or(if is_branch {
        IconKind::Folder
    } else {
        IconKind::File
    });
    parts.push(
        Icon::new(icon_kind)
            .size(13.0)
            .color(if node.selected {
                c.accent
            } else {
                c.text_muted
            })
            .build(arena, theme),
    );
    let lbl = if node.selected {
        text_semibold(arena, node.label.as_ref(), fg, theme.type_scale.small)
    } else {
        text_medium(arena, node.label.as_ref(), fg, theme.type_scale.small)
    };
    parts.push(div().row().grow(1.0).child(lbl).build(arena));
    if let Some(ref badge) = node.badge {
        parts.push(
            Badge::new(badge.as_ref())
                .tone(BadgeTone::Neutral)
                .build(arena, theme),
        );
    }

    let state = node.check_state();
    let mut description = format!(
        "Level {}, item {} of {}",
        place.depth + 1,
        place.position,
        place.set_size
    );
    if state == TreeCheckState::Indeterminate {
        description.push_str(", partly selected");
    }
    let mut a11y = Accessible::new(AccessRole::TreeItem, node.label.as_ref())
        .selected(node.selected)
        .description(description);
    if is_branch {
        a11y = a11y.expanded(node.expanded);
    }
    if node.on_check.is_some() {
        a11y = a11y.checked(state == TreeCheckState::Checked);
    }
    let mut row = div()
        .row()
        .w_full()
        .items_center()
        .gap(6.0)
        .px(theme.space.sm)
        .py(5.0)
        .rounded(theme.radius.sm)
        .hover_bg(c.hover)
        .on_click(Action::from_id(node.on_click))
        .accessible(a11y)
        .children(parts);
    if let Some(h) = row_h {
        row = row.h(h).clip();
    }
    if node.selected {
        row = row.bg(s.active_bg).border(BORDER_W, c.border);
    }
    row.build(arena)
}

/// Binds the row's keys. `→` expands a collapsed branch or enters its first child; `←`
/// collapses an expanded branch or returns to the parent; `F2` renames.
fn bind_keys(arena: &mut UiArena, node: &TreeNode<'_>, place: Place) {
    let row = node.on_click;
    if let Some(rename) = node.on_rename {
        arena.bind_focus_key(row, NamedKey::F2, rename);
    }
    if node.is_branch() {
        let toggle = node.on_toggle.unwrap_or(node.on_click);
        if node.expanded {
            if let Some(first) = node.children.first() {
                arena.bind_focus_key_focus(row, NamedKey::ArrowRight, first.on_click);
            }
            arena.bind_focus_key(row, NamedKey::ArrowLeft, toggle);
            return;
        }
        arena.bind_focus_key(row, NamedKey::ArrowRight, toggle);
    }
    if let Some(parent) = place.parent {
        arena.bind_focus_key_focus(row, NamedKey::ArrowLeft, parent);
    }
}

/// Checkbox for a checkable node. Branch checkboxes show the aggregate of their children.
fn check_box(
    arena: &mut UiArena,
    theme: &EayTheme,
    node: &TreeNode<'_>,
    on_check: ActionId,
) -> NodeId {
    let c = &theme.colors;
    let state = node.check_state();
    let filled = state != TreeCheckState::Unchecked;
    let mark = match state {
        TreeCheckState::Checked => Some(IconKind::Check),
        TreeCheckState::Indeterminate => Some(IconKind::Minus),
        TreeCheckState::Unchecked => None,
    };
    let mut bx = div()
        .w(14.0)
        .h(14.0)
        .rounded(3.0)
        .border(BORDER_W, if filled { c.accent } else { c.border })
        .items_center()
        .justify_center()
        .cursor(CursorStyle::Pointer)
        .tab_stop(false)
        .on_click(Action::from_id(on_check))
        .accessible(Accessible::new(
            AccessRole::CheckBox,
            format!("Select {}", node.label),
        ));
    if filled {
        bx = bx.bg(c.accent);
    }
    if let Some(kind) = mark {
        let icon = Icon::new(kind)
            .size(10.0)
            .color(c.on_accent)
            .build(arena, theme);
        bx = bx.child(icon);
    }
    bx.build(arena)
}

/// "Loading…" placeholder under a branch whose children are being fetched (#217).
fn loading_row(
    arena: &mut UiArena,
    theme: &EayTheme,
    depth: usize,
    s: &ResolvedTreeViewStyle,
    row_h: Option<f32>,
) -> NodeId {
    let indent = div().w(depth as f32 * s.indent + 17.0).h(1.0).build(arena);
    let label = text_medium(
        arena,
        "Loading…",
        theme.colors.text_muted,
        theme.type_scale.small,
    );
    let parts = [indent, label];
    let mut row = div()
        .row()
        .w_full()
        .items_center()
        .gap(6.0)
        .px(theme.space.sm)
        .py(5.0)
        .accessible(Accessible::new(AccessRole::Group, "Loading children"))
        .children(parts);
    if let Some(h) = row_h {
        row = row.h(h).clip();
    }
    row.build(arena)
}
