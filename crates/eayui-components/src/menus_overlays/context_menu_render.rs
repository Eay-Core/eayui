//! Smooth GPU spring-animated rendering for [`ContextMenu`] panels, indicators, and submenus.

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, FocusNav, NodeId, UiArena, div, text,
    text_medium,
};

use crate::{BORDER_W, Icon, IconKind, SELECT_Z_INDEX};

use super::context_menu::{
    ContextMenu, ContextMenuAlign, ContextMenuDirection, ContextMenuEntry, ContextMenuItem,
    ContextMenuSide,
};

const CTX_MENU_SALT: u64 = 0x4354_584D_0000_0000;
const CTX_SUB_SALT: u64 = 0x4354_5853_0000_0000;
const CTX_IND_SALT: u64 = 0x4354_5849_0000_0000;

pub(super) fn render_context_menu(
    cm: ContextMenu<'_>,
    arena: &mut UiArena,
    theme: &EayTheme,
) -> NodeId {
    let has_anim = cm.anim_id.is_some() || cm.on_dismiss.is_some();
    let anim_base = cm.anim_id.or(cm.on_dismiss).unwrap_or(0);
    let dir = cm.direction;

    let physical_side = cm.side.resolve(dir);
    let pop = if has_anim {
        arena.animate_spring(CTX_MENU_SALT ^ anim_base, if cm.open { 1.0 } else { 0.0 })
    } else if cm.open {
        1.0
    } else {
        0.0
    };

    let anchor_key =
        crate::overlays::overlay_anchor_key(0x4354_5841_0000_0000, anim_base ^ (cm.surface as u64));
    if !cm.open && pop <= 0.02 {
        return div()
            .col()
            .track_bounds(anchor_key)
            .child(cm.surface)
            .build(arena);
    }

    let t = pop.clamp(0.0, 1.0);
    let rem = 1.0 - t;
    let (dx, dy) = match physical_side {
        ContextMenuSide::Top => (0.0, 6.0 * rem),
        ContextMenuSide::Left => (6.0 * rem, 0.0),
        ContextMenuSide::Right => (-6.0 * rem, 0.0),
        _ => (0.0, -6.0 * rem),
    };

    let entry_count = cm.entries.len();
    let raw_panel = build_context_panel(
        arena,
        theme,
        &cm.entries,
        "Context menu",
        cm.width,
        SELECT_Z_INDEX + 1,
        dir,
        anim_base,
        has_anim,
    );
    let panel = div()
        .col()
        .opacity(t)
        .scale(0.94 + 0.06 * t)
        .translate(dx, dy)
        .blocks_pointer()
        .child(raw_panel)
        .build(arena);

    if cm.open {
        arena.set_focus_trap(panel);
        if let Some(dismiss) = cm.on_dismiss {
            arena.set_modal_dismiss(Action::from_id(dismiss));
        }
    }

    use crate::overlays::AnchorPlacement as AP;
    let placement = if let Some((px, py)) = arena.context_menu_anchor {
        AP::AtPoint(px, py)
    } else if let Some(act) = arena.focused_action()
        && let Some(n) = arena
            .nodes
            .iter()
            .find(|n| n.on_click == Some(act) || n.on_context_menu == Some(act))
    {
        AP::AtPoint(
            n.computed_bounds.x,
            n.computed_bounds.y + n.computed_bounds.height + 4.0,
        )
    } else {
        match (physical_side, cm.align) {
            (ContextMenuSide::Top, ContextMenuAlign::End) => AP::TopEnd,
            (ContextMenuSide::Top, ContextMenuAlign::Center) => AP::TopCenter,
            (ContextMenuSide::Top, _) => AP::TopStart,
            (ContextMenuSide::Left, _) => AP::LeftCenter,
            (ContextMenuSide::Right, _) => AP::RightCenter,
            (_, ContextMenuAlign::End) => AP::BottomEnd,
            (_, ContextMenuAlign::Center) => AP::BottomCenter,
            _ => AP::BottomStart,
        }
    };

    let est_h = ((entry_count as f32) * 30.0 + 16.0).min(280.0);
    crate::overlays::wrap_anchored_overlay(
        arena,
        cm.surface,
        Some(panel),
        crate::overlays::AnchoredOverlay {
            anchor_key,
            placement,
            est_panel_size: (cm.width, est_h),
            gap: theme.space.xs,
            fallback_trigger_h: 36.0,
            z_index: SELECT_Z_INDEX,
            on_dismiss: if cm.open { cm.on_dismiss } else { None },
        },
    )
}

#[allow(clippy::too_many_arguments)]
fn build_context_panel(
    arena: &mut UiArena,
    theme: &EayTheme,
    entries: &[ContextMenuEntry<'_>],
    menu_label: &str,
    width: f32,
    z_index: i32,
    dir: ContextMenuDirection,
    anim_base: u64,
    has_anim: bool,
) -> NodeId {
    let c = &theme.colors;
    let rtl = dir == ContextMenuDirection::Rtl;
    let has_gutter = entries.iter().any(|e| {
        matches!(
            e,
            ContextMenuEntry::Checkbox { .. } | ContextMenuEntry::Radio { .. }
        )
    });
    let mut rows = Vec::with_capacity(entries.len());

    for (idx, entry) in entries.iter().enumerate() {
        match entry {
            ContextMenuEntry::Separator => {
                let rule = div().w_full().h(1.0).bg(c.border).build(arena);
                rows.push(div().col().w_full().py(3.0).child(rule).build(arena));
            }
            ContextMenuEntry::Label { text: lbl, inset } => {
                let mut row_kids = Vec::with_capacity(2);
                if *inset || has_gutter {
                    row_kids.push(div().w(16.0).h(12.0).shrink_0().build(arena));
                }
                row_kids.push(text_medium(
                    arena,
                    lbl.as_ref(),
                    c.text_muted,
                    theme.type_scale.caption,
                ));
                if rtl {
                    row_kids.reverse();
                }
                let mut hdr = div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(6.0)
                    .px(theme.space.sm)
                    .py(4.0)
                    .children(row_kids);
                if rtl {
                    hdr = hdr.justify_end();
                }
                rows.push(hdr.build(arena));
            }
            ContextMenuEntry::Item(it) => {
                rows.push(build_item_row(arena, theme, it, has_gutter, rtl));
            }
            ContextMenuEntry::Checkbox {
                label,
                checked,
                shortcut,
                disabled,
                on_click,
            } => {
                rows.push(build_toggle_row(
                    arena,
                    theme,
                    label.as_ref(),
                    *checked,
                    false,
                    shortcut.as_deref(),
                    *disabled,
                    *on_click,
                    rtl,
                    anim_base.wrapping_mul(31) ^ idx as u64,
                    has_anim,
                ));
            }
            ContextMenuEntry::Radio {
                label,
                selected,
                shortcut,
                disabled,
                on_click,
            } => {
                rows.push(build_toggle_row(
                    arena,
                    theme,
                    label.as_ref(),
                    *selected,
                    true,
                    shortcut.as_deref(),
                    *disabled,
                    *on_click,
                    rtl,
                    anim_base.wrapping_mul(37) ^ idx as u64,
                    has_anim,
                ));
            }
            ContextMenuEntry::Sub {
                label,
                icon,
                open,
                disabled,
                on_toggle,
                side,
                align,
                items,
            } => {
                rows.push(build_sub_row(
                    arena,
                    theme,
                    label.as_ref(),
                    *icon,
                    *open && !*disabled,
                    *disabled,
                    *on_toggle,
                    *side,
                    *align,
                    items,
                    width,
                    z_index + 2,
                    dir,
                    has_gutter,
                    anim_base.wrapping_mul(41) ^ idx as u64,
                    has_anim,
                ));
            }
        }
    }

    div()
        .col()
        .w(width)
        .gap(2.0)
        .p(4.0)
        .bg(c.elevated)
        .border(BORDER_W, c.border_strong)
        .rounded(theme.radius.md)
        .box_shadow(theme.shadow.md)
        .z_index(z_index)
        .focus_nav(FocusNav::Vertical)
        .accessible(Accessible::new(AccessRole::Menu, menu_label))
        .children(rows)
        .build(arena)
}

fn build_item_row(
    arena: &mut UiArena,
    theme: &EayTheme,
    it: &ContextMenuItem<'_>,
    has_gutter: bool,
    rtl: bool,
) -> NodeId {
    let c = &theme.colors;
    let fg = if it.disabled {
        c.text_muted.with_alpha(0.55)
    } else if it.destructive {
        c.danger
    } else {
        c.text
    };

    let mut kids = Vec::with_capacity(4);
    if let Some(icon_kind) = it.icon {
        let icon_color = if it.disabled {
            c.text_muted.with_alpha(0.55)
        } else if it.destructive {
            c.danger
        } else {
            c.text_muted
        };
        let ic = Icon::new(icon_kind)
            .size(13.0)
            .color(icon_color)
            .build(arena, theme);
        kids.push(
            div()
                .row()
                .w(16.0)
                .items_center()
                .justify_center()
                .shrink_0()
                .child(ic)
                .build(arena),
        );
    } else if it.inset || has_gutter {
        kids.push(div().w(16.0).h(12.0).shrink_0().build(arena));
    }

    kids.push(text(arena, it.label.as_ref(), fg, theme.type_scale.small));

    if let Some(sc) = &it.shortcut {
        kids.push(div().grow(1.0).build(arena));
        let sc_color = if it.destructive && !it.disabled {
            c.danger.with_alpha(0.75)
        } else {
            c.text_muted
        };
        kids.push(text(arena, sc.as_ref(), sc_color, theme.type_scale.caption));
    } else if rtl {
        kids.insert(0, div().grow(1.0).build(arena));
    }

    if rtl {
        kids.reverse();
    }

    let mut row = div()
        .row()
        .w_full()
        .items_center()
        .gap(6.0)
        .px(theme.space.sm)
        .py(5.0)
        .rounded(theme.radius.sm)
        .accessible(Accessible::new(AccessRole::MenuItem, it.label.as_ref()).disabled(it.disabled))
        .children(kids);
    if !it.disabled {
        let hover = if it.destructive {
            c.danger.with_alpha(0.14)
        } else {
            c.hover
        };
        row = row.hover_bg(hover).on_click(Action::from_id(it.on_click));
    }
    row.build(arena)
}

#[allow(clippy::too_many_arguments)]
fn build_toggle_row(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: &str,
    active: bool,
    is_radio: bool,
    shortcut: Option<&str>,
    disabled: bool,
    on_click: ActionId,
    rtl: bool,
    anim_key: u64,
    has_anim: bool,
) -> NodeId {
    let c = &theme.colors;
    let t = if has_anim {
        arena
            .animate_spring(CTX_IND_SALT ^ anim_key, if active { 1.0 } else { 0.0 })
            .clamp(0.0, 1.0)
    } else if active {
        1.0
    } else {
        0.0
    };

    let indicator = if t > 0.04 {
        let glyph = if is_radio {
            div()
                .w(6.0)
                .h(6.0)
                .rounded(999.0)
                .bg(c.accent)
                .opacity(t)
                .build(arena)
        } else {
            let ic = Icon::new(IconKind::Check)
                .size(12.0)
                .color(c.accent)
                .build(arena, theme);
            div()
                .row()
                .items_center()
                .justify_center()
                .opacity(t)
                .translate(0.0, (1.0 - t) * 2.0)
                .child(ic)
                .build(arena)
        };
        div()
            .row()
            .w(16.0)
            .h(14.0)
            .items_center()
            .justify_center()
            .shrink_0()
            .child(glyph)
            .build(arena)
    } else {
        div().w(16.0).h(14.0).shrink_0().build(arena)
    };

    let fg = if disabled {
        c.text_muted.with_alpha(0.55)
    } else {
        c.text
    };
    let mut kids = vec![indicator, text(arena, label, fg, theme.type_scale.small)];
    if let Some(sc) = shortcut {
        kids.push(div().grow(1.0).build(arena));
        kids.push(text(arena, sc, c.text_muted, theme.type_scale.caption));
    } else if rtl {
        kids.insert(0, div().grow(1.0).build(arena));
    }
    if rtl {
        kids.reverse();
    }

    let acc = if is_radio {
        Accessible::new(AccessRole::MenuItem, label)
            .selected(active)
            .disabled(disabled)
    } else {
        Accessible::new(AccessRole::MenuItem, label)
            .checked(active)
            .disabled(disabled)
    };
    let mut row = div()
        .row()
        .w_full()
        .items_center()
        .gap(6.0)
        .px(theme.space.sm)
        .py(5.0)
        .rounded(theme.radius.sm)
        .accessible(acc)
        .children(kids);
    if !disabled {
        row = row.hover_bg(c.hover).on_click(Action::from_id(on_click));
    }
    row.build(arena)
}

#[allow(clippy::too_many_arguments)]
fn build_sub_row(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: &str,
    icon: Option<IconKind>,
    open: bool,
    disabled: bool,
    on_toggle: ActionId,
    side: ContextMenuSide,
    align: ContextMenuAlign,
    items: &[ContextMenuEntry<'_>],
    width: f32,
    z_index: i32,
    dir: ContextMenuDirection,
    has_gutter: bool,
    anim_key: u64,
    has_anim: bool,
) -> NodeId {
    let c = &theme.colors;
    let rtl = dir == ContextMenuDirection::Rtl;
    let fg = if disabled {
        c.text_muted.with_alpha(0.55)
    } else {
        c.text
    };

    let mut kids = Vec::with_capacity(4);
    if let Some(ic_kind) = icon {
        let ic = Icon::new(ic_kind)
            .size(13.0)
            .color(c.text_muted)
            .build(arena, theme);
        kids.push(
            div()
                .row()
                .w(16.0)
                .items_center()
                .justify_center()
                .shrink_0()
                .child(ic)
                .build(arena),
        );
    } else if has_gutter {
        kids.push(div().w(16.0).h(12.0).shrink_0().build(arena));
    }
    kids.push(text(arena, label, fg, theme.type_scale.small));
    kids.push(div().grow(1.0).build(arena));
    let chev_kind = if rtl {
        IconKind::ChevronLeft
    } else {
        IconKind::ChevronRight
    };
    let chev = Icon::new(chev_kind)
        .size(12.0)
        .color(c.text_muted)
        .build(arena, theme);
    kids.push(chev);
    if rtl {
        kids.reverse();
    }

    let mut trigger = div()
        .row()
        .w_full()
        .items_center()
        .gap(6.0)
        .px(theme.space.sm)
        .py(5.0)
        .rounded(theme.radius.sm)
        .accessible(
            Accessible::new(AccessRole::MenuItem, label)
                .expanded(open)
                .disabled(disabled),
        )
        .children(kids);
    if open {
        trigger = trigger.bg(c.hover.with_alpha(0.8));
    }
    if !disabled {
        trigger = trigger
            .hover_bg(c.hover)
            .on_click(Action::from_id(on_toggle));
    }
    let trigger_node = trigger.build(arena);

    let sub_w = (width - 16.0).max(176.0);
    let sub_panel = if has_anim {
        arena.collapsible_box(CTX_SUB_SALT ^ anim_key, open, |arena| {
            build_context_panel(
                arena, theme, items, label, sub_w, z_index, dir, anim_key, has_anim,
            )
        })
    } else if open {
        Some(build_context_panel(
            arena, theme, items, label, sub_w, z_index, dir, anim_key, has_anim,
        ))
    } else {
        None
    };

    let Some(sub_node) = sub_panel else {
        return trigger_node;
    };

    let physical = side.resolve(dir);
    let indented = match physical {
        ContextMenuSide::Top => div()
            .col()
            .w_full()
            .gap(4.0)
            .children([sub_node, trigger_node]),
        ContextMenuSide::Left => div()
            .row()
            .w_full()
            .gap(4.0)
            .children([sub_node, trigger_node]),
        ContextMenuSide::Right => div()
            .row()
            .w_full()
            .gap(4.0)
            .children([trigger_node, sub_node]),
        _ => div()
            .col()
            .w_full()
            .gap(4.0)
            .children([trigger_node, sub_node]),
    };

    let aligned = match align {
        ContextMenuAlign::Start => indented.items_start(),
        ContextMenuAlign::Center => indented.items_center(),
        ContextMenuAlign::End => indented.items_end(),
    };
    aligned.build(arena)
}
