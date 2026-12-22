//! Dropdown popup list, option rows, and breathing focus caret for [`Combobox`].

use eayui_core::{
    AccessRole, Accessible, Action, EayTheme, FocusNav, NodeId, Rgba, UiArena, div, text,
    text_medium,
};

use crate::{BORDER_W, Icon, IconKind};

use super::combobox::{Combobox, ComboboxOption, ResolvedComboboxStyle, filter_combobox_options};

const COMBO_CHECK_SALT: u64 = 0x434D_424B_0000_0000;

#[allow(clippy::too_many_arguments)]
pub(super) fn build_dropdown_panel(
    cb: &Combobox<'_>,
    arena: &mut UiArena,
    theme: &EayTheme,
    s: ResolvedComboboxStyle,
    is_focused: bool,
    rtl: bool,
    anim_base: u64,
    has_anim: bool,
) -> NodeId {
    let c = &theme.colors;
    let filtered = filter_combobox_options(&cb.options, cb.query.as_ref());
    let scroll_id = 0x434D_4253_0000_0000 ^ anim_base ^ (cb.on_toggle.unwrap_or(0));
    let mut rows = Vec::with_capacity(filtered.len().min(64) + 6);

    if cb.popup {
        rows.push(build_popup_search_bar(cb, arena, theme, is_focused, rtl));
    }

    if filtered.is_empty() {
        let empty = div()
            .row()
            .w_full()
            .p(theme.space.md)
            .justify_center()
            .child(text(
                arena,
                cb.empty_message.as_ref(),
                c.text_muted,
                theme.type_scale.small,
            ))
            .build(arena);
        rows.push(empty);
    } else {
        let auto_hi = if cb.auto_highlight {
            cb.highlighted.filter(|&i| i < filtered.len()).or(Some(0))
        } else {
            cb.highlighted.filter(|&i| i < filtered.len())
        };
        let has_groups = filtered.iter().any(|(_, o)| o.group.is_some());
        const ROW_H: f32 = 30.0;
        const ROW_GAP: f32 = 2.0;

        // #198: virtualize large ungrouped lists (e.g. 10,000 options) so only visible rows build.
        if !has_groups && filtered.len() > 64 {
            if let Some(hi) = auto_hi {
                crate::virtual_reveal(arena, scroll_id, hi, ROW_H, ROW_GAP, cb.max_height);
            }
            let scroll_y = arena.scroll_offset(scroll_id);
            let win = crate::compute_virtual_window(
                filtered.len(),
                ROW_H,
                ROW_GAP,
                cb.max_height,
                scroll_y,
                3,
            );
            if win.top_spacer_h > 0.0 {
                rows.push(div().h(win.top_spacer_h).shrink_0().build(arena));
            }
            for vis_idx in win.visible_range {
                let (orig_idx, opt) = filtered[vis_idx];
                let is_sel = if cb.multiple {
                    cb.selected_indices.contains(&orig_idx)
                } else {
                    cb.selected == Some(orig_idx)
                };
                let is_hi = auto_hi == Some(vis_idx);
                rows.push(build_option_row(
                    arena, theme, s, opt, orig_idx, is_sel, is_hi, rtl, anim_base, has_anim,
                ));
            }
            if win.bottom_spacer_h > 0.0 {
                rows.push(div().h(win.bottom_spacer_h).shrink_0().build(arena));
            }
        } else {
            let mut last_group: Option<&str> = None;
            for (vis_idx, (orig_idx, opt)) in filtered.into_iter().enumerate() {
                if let Some(grp) = opt.group.as_deref()
                    && last_group != Some(grp)
                {
                    if last_group.is_some() {
                        let rule = div().w_full().h(1.0).bg(c.border).build(arena);
                        rows.push(div().col().w_full().py(3.0).child(rule).build(arena));
                    }
                    let mut grp_hdr = div().row().w_full().px(theme.space.sm).py(3.0);
                    if rtl {
                        grp_hdr = grp_hdr.justify_end();
                    }
                    grp_hdr = grp_hdr.child(text_medium(
                        arena,
                        grp,
                        c.text_muted,
                        theme.type_scale.caption,
                    ));
                    rows.push(grp_hdr.build(arena));
                    last_group = Some(grp);
                }

                let is_sel = if cb.multiple {
                    cb.selected_indices.contains(&orig_idx)
                } else {
                    cb.selected == Some(orig_idx)
                };
                let is_hi = auto_hi == Some(vis_idx);

                rows.push(build_option_row(
                    arena, theme, s, opt, orig_idx, is_sel, is_hi, rtl, anim_base, has_anim,
                ));
            }
        }
    }

    div()
        .col()
        .w(cb.width)
        .max_h(cb.max_height)
        .scroll_y(scroll_id)
        .gap(2.0)
        .p(theme.space.xs)
        .bg(s.bg)
        .border(BORDER_W, c.border_strong)
        .rounded(s.radius)
        .box_shadow(theme.shadow.md)
        .blocks_pointer()
        .focus_nav(FocusNav::Vertical)
        .children(rows)
        .build(arena)
}

fn build_popup_search_bar(
    cb: &Combobox<'_>,
    arena: &mut UiArena,
    theme: &EayTheme,
    is_focused: bool,
    rtl: bool,
) -> NodeId {
    let c = &theme.colors;
    let search_ic = Icon::new(IconKind::Search)
        .size(13.0)
        .color(c.text_muted)
        .build(arena, theme);
    let q_empty = cb.query.is_empty();
    let q_text = text(
        arena,
        if q_empty {
            cb.placeholder.as_ref()
        } else {
            cb.query.as_ref()
        },
        if q_empty { c.text_muted } else { c.text },
        theme.type_scale.small,
    );
    let bound = cb.auto_key.filter(|_| cb.focused && !q_empty);
    if let Some(k) = bound {
        crate::text_input::bind_text(arena, theme, k, q_text);
    }
    let show_caret = cb.focused && is_focused && bound.is_none();
    let mut input_kids = Vec::with_capacity(3);
    if rtl {
        if show_caret {
            input_kids.push(build_breathing_caret(arena, theme));
        }
        input_kids.push(q_text);
        input_kids.push(search_ic);
    } else {
        input_kids.push(search_ic);
        input_kids.push(q_text);
        if show_caret {
            input_kids.push(build_breathing_caret(arena, theme));
        }
    }
    let mut bar = div()
        .row()
        .w_full()
        .items_center()
        .gap(theme.space.xs)
        .px(theme.space.sm)
        .py(6.0)
        .bg(c.surface)
        .border(BORDER_W, c.border)
        .rounded(theme.radius.sm)
        .children(input_kids);
    if rtl {
        bar = bar.justify_end();
    }
    if let Some(act) = cb.on_input_click {
        bar = bar.on_click(Action::from_id(act)).accessible(
            Accessible::new(AccessRole::TextInput, cb.placeholder.as_ref())
                .value(cb.query.as_ref()),
        );
    }
    bar.build(arena)
}

#[allow(clippy::too_many_arguments)]
fn build_option_row(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: ResolvedComboboxStyle,
    opt: &ComboboxOption<'_>,
    orig_idx: usize,
    is_sel: bool,
    is_hi: bool,
    rtl: bool,
    anim_base: u64,
    has_anim: bool,
) -> NodeId {
    let c = &theme.colors;
    let check_t = if has_anim {
        arena.animate_spring(
            COMBO_CHECK_SALT ^ anim_base.wrapping_mul(37) ^ orig_idx as u64,
            if is_sel { 1.0 } else { 0.0 },
        )
    } else if is_sel {
        1.0
    } else {
        0.0
    };
    let clamped_check = check_t.clamp(0.0, 1.0);

    let check_slot = if clamped_check > 0.04 {
        let ic = Icon::new(IconKind::Check)
            .size(13.0)
            .color(c.accent)
            .build(arena, theme);
        div()
            .row()
            .w(16.0)
            .items_center()
            .justify_center()
            .shrink_0()
            .opacity(clamped_check)
            .translate(0.0, (1.0 - clamped_check) * 2.0)
            .child(ic)
            .build(arena)
    } else {
        div().w(16.0).h(14.0).shrink_0().build(arena)
    };

    let lbl_fg = if opt.disabled { c.text_muted } else { c.text };
    let label_node = if opt.description.is_some() {
        let mut stack = vec![text_medium(
            arena,
            opt.label.as_ref(),
            lbl_fg,
            theme.type_scale.small,
        )];
        if let Some(desc) = &opt.description {
            stack.push(text(
                arena,
                desc.as_ref(),
                c.text_muted,
                theme.type_scale.caption,
            ));
        }
        let mut col = div().col().grow(1.0).gap(1.0).children(stack);
        if rtl {
            col = col.items_end();
        }
        col.build(arena)
    } else {
        let mut wrap = div().row().grow(1.0).items_center();
        if rtl {
            wrap = wrap.justify_end();
        }
        wrap.child(text(
            arena,
            opt.label.as_ref(),
            lbl_fg,
            theme.type_scale.small,
        ))
        .build(arena)
    };

    let badge_node = opt.badge.as_ref().map(|b| {
        div()
            .row()
            .px(5.0)
            .py(1.0)
            .bg(c.surface)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.sm)
            .shrink_0()
            .child(text(arena, b.as_ref(), c.text_muted, 10.0))
            .build(arena)
    });

    let mut row_kids = Vec::with_capacity(3);
    if rtl {
        row_kids.push(check_slot);
        if let Some(bd) = badge_node {
            row_kids.push(bd);
        }
        row_kids.push(label_node);
    } else {
        row_kids.push(label_node);
        if let Some(bd) = badge_node {
            row_kids.push(bd);
        }
        row_kids.push(check_slot);
    }

    let bg = if is_hi {
        c.accent.with_alpha(0.14)
    } else if is_sel {
        c.hover.with_alpha(0.75)
    } else {
        s.bg
    };

    let mut row = div()
        .row()
        .w_full()
        .items_center()
        .gap(theme.space.xs)
        .px(theme.space.sm)
        .py(5.0)
        .bg(bg)
        .rounded(theme.radius.sm)
        .children(row_kids);

    if is_hi {
        row = row.border(BORDER_W, c.accent.with_alpha(0.35));
    }

    if !opt.disabled {
        row = row
            .hover_bg(c.hover)
            .on_click(Action::from_id(opt.on_select));
    }
    row.accessible(
        Accessible::new(AccessRole::ListBoxOption, opt.label.as_ref())
            .selected(is_sel)
            .disabled(opt.disabled),
    )
    .build(arena)
}

pub(super) fn build_breathing_caret(arena: &mut UiArena, theme: &EayTheme) -> NodeId {
    arena.wants_continuous_frame = true;
    let pulse = 0.30 + 0.70 * (0.5 + 0.5 * (arena.elapsed_secs * 5.2).sin());
    div()
        .w(1.5)
        .h(13.0)
        .bg(theme.colors.accent)
        .rounded(1.0)
        .opacity(pulse)
        .shrink_0()
        .build(arena)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn build_popup_trigger(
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
    trigger
        .accessible(
            Accessible::new(AccessRole::ComboBox, label_str)
                .expanded(is_open)
                .disabled(cb.disabled),
        )
        .build(arena)
}
