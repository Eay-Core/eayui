//! Dropdown popup list, option rows, and breathing focus caret for [`Combobox`].

use eayui_core::Action;
use eayui_core::{EayTheme, NodeId, UiArena, div, text, text_medium};

use crate::{BORDER_W, Icon, IconKind, SELECT_Z_INDEX};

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
    let mut rows = Vec::with_capacity(filtered.len() + 6);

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

    div()
        .col()
        .w(cb.width)
        .gap(2.0)
        .p(theme.space.xs)
        .bg(s.bg)
        .border(BORDER_W, c.border_strong)
        .rounded(s.radius)
        .box_shadow(theme.shadow.md)
        .z_index(SELECT_Z_INDEX + 1)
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
        bar = bar.on_click(Action::from_id(act));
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

    row.build(arena)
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
