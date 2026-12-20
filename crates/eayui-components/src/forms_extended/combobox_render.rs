//! Smooth GPU spring-animated rendering for [`Combobox`] triggers and chips.

use eayui_core::Action;
use eayui_core::{EayTheme, NodeId, Rgba, UiArena, div, text, text_medium};

use crate::{BORDER_W, FOCUS_RING_W, Icon, IconKind, SELECT_Z_INDEX};

use super::combobox::{Combobox, ComboboxDirection, resolve_combobox_style};
use super::combobox_popup::{build_breathing_caret, build_dropdown_panel};

const COMBO_MENU_SALT: u64 = 0x434D_424F_0000_0000;
const COMBO_BORDER_SALT: u64 = 0x434D_4242_0000_0000;
const COMBO_CHIP_SALT: u64 = 0x434D_4243_0000_0000;
const COMBO_CLEAR_SALT: u64 = 0x434D_4258_0000_0000;

pub(super) fn render_combobox(cb: Combobox<'_>, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
    let is_open = cb.open && !cb.disabled;
    let is_focused = (cb.focused || is_open) && !cb.disabled;
    let is_invalid = cb.invalid || cb.error.is_some();
    let rtl = cb.direction == ComboboxDirection::Rtl;

    let s = resolve_combobox_style(theme, is_focused, cb.style);
    let c = &theme.colors;

    let anim_base = cb
        .anim_id
        .or(cb.on_toggle)
        .or(cb.on_input_click)
        .unwrap_or(0);
    let has_anim = cb.anim_id.is_some() || cb.on_toggle.is_some() || cb.on_input_click.is_some();

    let border_t = if has_anim {
        arena.animate_value(
            COMBO_BORDER_SALT ^ anim_base,
            if is_focused { 1.0 } else { 0.0 },
        )
    } else if is_focused {
        1.0
    } else {
        0.0
    };

    let trigger_border = if cb.disabled {
        c.border
    } else if is_invalid {
        c.danger
    } else {
        c.border.lerp(c.focus_ring, border_t.clamp(0.0, 1.0))
    };
    let trigger_border_w = if (is_focused || is_invalid) && !cb.disabled {
        if is_focused { FOCUS_RING_W } else { BORDER_W }
    } else {
        BORDER_W
    };
    let trigger_bg = if cb.disabled { c.surface } else { s.bg };

    let trigger_node = if cb.popup {
        build_popup_trigger(
            &cb,
            arena,
            theme,
            trigger_bg,
            trigger_border,
            trigger_border_w,
            s.radius,
            is_open,
            rtl,
        )
    } else {
        build_inline_trigger(
            &cb,
            arena,
            theme,
            trigger_bg,
            trigger_border,
            trigger_border_w,
            s.radius,
            is_open,
            is_focused,
            rtl,
            anim_base,
            has_anim,
        )
    };

    let mut children = vec![trigger_node];

    if is_open && let Some(dismiss) = cb.on_dismiss {
        children.push(
            div()
                .absolute()
                .inset_all(0.0)
                .z_index(SELECT_Z_INDEX)
                .on_click(Action::from_id(dismiss))
                .build(arena),
        );
    }

    if has_anim {
        let menu_key = COMBO_MENU_SALT ^ anim_base;
        if let Some(animated_menu) = arena.collapsible_box(menu_key, is_open, |arena| {
            build_dropdown_panel(&cb, arena, theme, s, is_focused, rtl, anim_base, has_anim)
        }) {
            let wrapped = div()
                .col()
                .w(cb.width)
                .z_index(SELECT_Z_INDEX + 1)
                .child(animated_menu)
                .build(arena);
            children.push(wrapped);
        }
    } else if is_open {
        let panel =
            build_dropdown_panel(&cb, arena, theme, s, is_focused, rtl, anim_base, has_anim);
        children.push(panel);
    }

    if let Some(err) = cb.error {
        let mut err_row = div().row().w(cb.width).py(1.0);
        if rtl {
            err_row = err_row.justify_end();
        }
        err_row = err_row.child(text(arena, err, c.danger, theme.type_scale.caption));
        children.push(err_row.build(arena));
    }

    div()
        .col()
        .w(cb.width)
        .gap(theme.space.xs)
        .children(children)
        .build(arena)
}

#[allow(clippy::too_many_arguments)]
fn build_popup_trigger(
    cb: &Combobox<'_>,
    arena: &mut UiArena,
    theme: &EayTheme,
    bg: Rgba,
    border: Rgba,
    border_w: f32,
    radius: f32,
    is_open: bool,
    rtl: bool,
) -> NodeId {
    let c = &theme.colors;
    let label_str = cb
        .selected
        .and_then(|i| cb.options.get(i))
        .map(|o| o.label.as_ref())
        .or(cb.trigger_label.as_deref())
        .unwrap_or(cb.placeholder.as_ref());
    let fg = if cb.disabled {
        c.text_muted
    } else if cb.selected.is_some() || cb.trigger_label.is_some() {
        c.text
    } else {
        c.text_muted
    };
    let chevron = Icon::new(if is_open {
        IconKind::ChevronUp
    } else {
        IconKind::ChevronDown
    })
    .size(13.0)
    .color(c.text_muted)
    .build(arena, theme);
    let lbl = text_medium(arena, label_str, fg, theme.type_scale.small);
    let kids = if rtl { [chevron, lbl] } else { [lbl, chevron] };

    let mut trigger = div()
        .row()
        .w(cb.width)
        .items_center()
        .justify_between()
        .px(theme.space.md)
        .py(theme.space.sm)
        .bg(bg)
        .border(border_w, border)
        .rounded(radius)
        .children(kids);
    if !cb.disabled {
        trigger = trigger.hover_bg(c.hover);
        if let Some(act) = cb.on_toggle.or(cb.on_input_click) {
            trigger = trigger.on_click(Action::from_id(act));
        }
    }
    trigger.build(arena)
}

#[allow(clippy::too_many_arguments)]
fn build_inline_trigger(
    cb: &Combobox<'_>,
    arena: &mut UiArena,
    theme: &EayTheme,
    bg: Rgba,
    border: Rgba,
    border_w: f32,
    radius: f32,
    is_open: bool,
    is_focused: bool,
    rtl: bool,
    anim_base: u64,
    has_anim: bool,
) -> NodeId {
    let c = &theme.colors;

    let addon_node = if let Some(icon_kind) = cb.leading_icon {
        let ic = Icon::new(icon_kind)
            .size(14.0)
            .color(if cb.disabled {
                c.text_muted.with_alpha(0.6)
            } else {
                c.text_muted
            })
            .build(arena, theme);
        Some(
            div()
                .row()
                .items_center()
                .px(2.0)
                .shrink_0()
                .child(ic)
                .build(arena),
        )
    } else {
        cb.leading_addon.as_ref().map(|addon_text| {
            div()
                .row()
                .items_center()
                .px(6.0)
                .py(2.0)
                .bg(c.surface)
                .border(BORDER_W, c.border)
                .rounded(theme.radius.sm)
                .shrink_0()
                .child(text(
                    arena,
                    addon_text.as_ref(),
                    c.text_muted,
                    theme.type_scale.caption,
                ))
                .build(arena)
        })
    };

    let main_content = if cb.multiple {
        build_chips_area(cb, arena, theme, is_focused, rtl, anim_base, has_anim)
    } else {
        build_single_input_area(cb, arena, theme, is_focused, rtl)
    };

    let has_value = if cb.multiple {
        !cb.selected_indices.is_empty() || !cb.query.is_empty()
    } else {
        cb.selected.is_some() || !cb.query.is_empty()
    };
    let clear_t = if has_anim {
        arena.animate_value(
            COMBO_CLEAR_SALT ^ anim_base,
            if cb.show_clear && has_value && !cb.disabled {
                1.0
            } else {
                0.0
            },
        )
    } else if cb.show_clear && has_value && !cb.disabled {
        1.0
    } else {
        0.0
    };
    let clear_node = if cb.show_clear && clear_t > 0.04 {
        let x_icon = Icon::new(IconKind::Close)
            .size(12.0)
            .color(c.text_muted)
            .build(arena, theme);
        let mut btn = div()
            .row()
            .items_center()
            .justify_center()
            .w(18.0)
            .h(18.0)
            .rounded(theme.radius.sm)
            .hover_bg(c.hover)
            .opacity(clear_t.clamp(0.0, 1.0))
            .shrink_0()
            .child(x_icon);
        if let Some(act) = cb.on_clear {
            btn = btn.on_click(Action::from_id(act));
        }
        Some(btn.build(arena))
    } else {
        None
    };

    let chevron_icon = Icon::new(if is_open {
        IconKind::ChevronUp
    } else {
        IconKind::ChevronDown
    })
    .size(13.0)
    .color(if cb.disabled {
        c.text_muted.with_alpha(0.55)
    } else {
        c.text_muted
    })
    .build(arena, theme);
    let mut chevron_btn = div()
        .row()
        .items_center()
        .justify_center()
        .w(20.0)
        .h(20.0)
        .rounded(theme.radius.sm)
        .shrink_0()
        .child(chevron_icon);
    if !cb.disabled {
        chevron_btn = chevron_btn.hover_bg(c.hover);
        if let Some(act) = cb.on_toggle {
            chevron_btn = chevron_btn.on_click(Action::from_id(act));
        }
    }
    let chevron_node = chevron_btn.build(arena);

    let mut trailing_controls = Vec::with_capacity(2);
    if rtl {
        trailing_controls.push(chevron_node);
        if let Some(cl) = clear_node {
            trailing_controls.push(cl);
        }
    } else {
        if let Some(cl) = clear_node {
            trailing_controls.push(cl);
        }
        trailing_controls.push(chevron_node);
    }
    let trailing_group = div()
        .row()
        .items_center()
        .gap(2.0)
        .shrink_0()
        .children(trailing_controls)
        .build(arena);

    let mut row_kids = Vec::with_capacity(3);
    if rtl {
        row_kids.push(trailing_group);
        row_kids.push(main_content);
        if let Some(ad) = addon_node {
            row_kids.push(ad);
        }
    } else {
        if let Some(ad) = addon_node {
            row_kids.push(ad);
        }
        row_kids.push(main_content);
        row_kids.push(trailing_group);
    }

    let mut trigger = div()
        .row()
        .w(cb.width)
        .items_center()
        .justify_between()
        .gap(theme.space.xs)
        .px(theme.space.sm)
        .py(6.0)
        .bg(bg)
        .border(border_w, border)
        .rounded(radius)
        .children(row_kids);
    if !cb.disabled {
        trigger = trigger.hover_bg(c.hover.with_alpha(0.35));
        if let Some(act) = cb.on_input_click.or(cb.on_toggle) {
            trigger = trigger.on_click(Action::from_id(act));
        }
    }
    trigger.build(arena)
}

fn build_single_input_area(
    cb: &Combobox<'_>,
    arena: &mut UiArena,
    theme: &EayTheme,
    is_focused: bool,
    rtl: bool,
) -> NodeId {
    let c = &theme.colors;
    let showing_query = cb.focused && !cb.query.is_empty();
    let selected_label = cb
        .selected
        .and_then(|i| cb.options.get(i))
        .map(|o| o.label.as_ref());

    let (display_str, is_placeholder) = if showing_query || !cb.query.is_empty() {
        (cb.query.as_ref(), false)
    } else if let Some(lbl) = selected_label {
        (lbl, false)
    } else {
        (cb.placeholder.as_ref(), true)
    };

    let fg = if cb.disabled || is_placeholder {
        c.text_muted
    } else {
        c.text
    };
    let txt = text(arena, display_str, fg, theme.type_scale.small);
    let bound = cb.auto_key.filter(|_| cb.focused && !cb.query.is_empty());
    if let Some(k) = bound {
        crate::text_input::bind_text(arena, theme, k, txt);
    }
    let mut kids = Vec::with_capacity(2);
    if cb.focused && is_focused && !cb.disabled && bound.is_none() {
        let caret = build_breathing_caret(arena, theme);
        if rtl {
            kids.push(caret);
            kids.push(txt);
        } else {
            kids.push(txt);
            kids.push(caret);
        }
    } else {
        kids.push(txt);
    }

    let mut row = div().row().grow(1.0).items_center().gap(2.0).children(kids);
    if rtl {
        row = row.justify_end();
    }
    row.build(arena)
}

fn build_chips_area(
    cb: &Combobox<'_>,
    arena: &mut UiArena,
    theme: &EayTheme,
    is_focused: bool,
    rtl: bool,
    anim_base: u64,
    has_anim: bool,
) -> NodeId {
    let c = &theme.colors;
    let inner_budget = (cb.width - 56.0).max(96.0);
    let mut lines: Vec<Vec<NodeId>> = vec![Vec::new()];
    let mut line_w: f32 = 0.0;

    for &idx in &cb.selected_indices {
        let Some(opt) = cb.options.get(idx) else {
            continue;
        };
        let chip_est_w = (opt.label.chars().count() as f32 * 6.8 + 34.0).min(inner_budget);
        if line_w > 0.0 && line_w + chip_est_w > inner_budget {
            lines.push(Vec::new());
            line_w = 0.0;
        }
        line_w += chip_est_w + 4.0;

        let spawn_t = if has_anim {
            arena.animate_from(
                COMBO_CHIP_SALT ^ anim_base.wrapping_mul(31) ^ idx as u64,
                0.0,
                1.0,
            )
        } else {
            1.0
        };
        let clamped = spawn_t.clamp(0.0, 1.0);
        let lbl = text_medium(arena, opt.label.as_ref(), c.text, theme.type_scale.caption);
        let mut chip_kids = vec![lbl];
        if !cb.disabled {
            let x_ic = Icon::new(IconKind::Close)
                .size(10.0)
                .color(c.text_muted)
                .build(arena, theme);
            let mut x_btn = div()
                .row()
                .items_center()
                .justify_center()
                .w(14.0)
                .h(14.0)
                .rounded(theme.radius.sm)
                .hover_bg(c.hover)
                .child(x_ic);
            if let Some(base) = cb.on_remove_chip_base {
                x_btn = x_btn.on_click(Action::from_id(base + idx as u64));
            }
            if rtl {
                chip_kids.insert(0, x_btn.build(arena));
            } else {
                chip_kids.push(x_btn.build(arena));
            }
        }
        let chip = div()
            .row()
            .items_center()
            .gap(4.0)
            .px(6.0)
            .py(2.0)
            .bg(c.surface)
            .border(BORDER_W, c.border_strong)
            .rounded(theme.radius.sm)
            .opacity(clamped)
            .translate((1.0 - clamped) * if rtl { 5.0 } else { -5.0 }, 0.0)
            .shrink_0()
            .children(chip_kids)
            .build(arena);
        if let Some(last) = lines.last_mut() {
            last.push(chip);
        }
    }

    let show_prompt = cb.selected_indices.is_empty() || !cb.query.is_empty() || cb.focused;
    if show_prompt {
        let prompt_str = if !cb.query.is_empty() {
            cb.query.as_ref()
        } else if cb.selected_indices.is_empty() {
            cb.placeholder.as_ref()
        } else {
            ""
        };
        let fg = if cb.query.is_empty() {
            c.text_muted
        } else {
            c.text
        };
        let mut prompt_kids = Vec::with_capacity(2);
        let bound = cb.auto_key.filter(|_| cb.focused && !cb.query.is_empty());
        if !prompt_str.is_empty() {
            let t = text(arena, prompt_str, fg, theme.type_scale.small);
            if let Some(k) = bound {
                crate::text_input::bind_text(arena, theme, k, t);
            }
            prompt_kids.push(t);
        }
        if cb.focused && is_focused && !cb.disabled && bound.is_none() {
            prompt_kids.push(build_breathing_caret(arena, theme));
        }
        if !prompt_kids.is_empty() {
            let prompt_est = (prompt_str.chars().count() as f32 * 6.5 + 14.0).min(inner_budget);
            if line_w > 0.0 && line_w + prompt_est > inner_budget {
                lines.push(Vec::new());
            }
            let prompt_row = div()
                .row()
                .items_center()
                .gap(2.0)
                .children(prompt_kids)
                .build(arena);
            if let Some(last) = lines.last_mut() {
                last.push(prompt_row);
            }
        }
    }

    let row_nodes: Vec<NodeId> = lines
        .into_iter()
        .filter(|l| !l.is_empty())
        .map(|mut items| {
            if rtl {
                items.reverse();
            }
            let mut row = div().row().w_full().items_center().gap(4.0).children(items);
            if rtl {
                row = row.justify_end();
            }
            row.build(arena)
        })
        .collect();

    div()
        .col()
        .grow(1.0)
        .gap(4.0)
        .children(row_nodes)
        .build(arena)
}
