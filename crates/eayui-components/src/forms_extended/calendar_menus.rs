//! Real Month and Year dropdown lists for [`super::Calendar`] (#212).
//!
//! When `on_select_month` or `on_select_year` is wired on a [`Calendar`], the caption pills
//! open z-layered scrollable lists of all 12 months or the configured year range.

use super::{Calendar, CalendarSystem};
use crate::forms_extended::date_math::{month_name, month_short, persian_month_name};
use crate::{BORDER_W, Icon, IconKind, SELECT_Z_INDEX};
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, UiArena, auto_toggle_action, div,
    text_medium,
};

impl Calendar {
    /// Builds caption pills that open real Month (12-item) and Year dropdown lists when
    /// `on_select_month` / `on_select_year` are wired.
    pub(super) fn build_menu_caption(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let month_node = self.build_month_menu(arena, theme);
        let year_node = self.build_year_menu(arena, theme);
        div()
            .row()
            .items_center()
            .gap(6.0)
            .children([month_node, year_node])
            .build(arena)
    }

    fn build_month_menu(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let full_m = match self.system {
            CalendarSystem::Gregorian => month_name(self.month),
            CalendarSystem::Persian => persian_month_name(self.month),
        };
        let short_m = match self.system {
            CalendarSystem::Gregorian => month_short(self.month),
            CalendarSystem::Persian => &full_m[..full_m.len().min(4)],
        };

        let Some(base) = self.rules.on_select_month_base else {
            return div()
                .row()
                .items_center()
                .px(8.0)
                .h(26.0)
                .bg(c.elevated)
                .border(BORDER_W, c.border)
                .rounded(theme.radius.sm)
                .child(text_medium(
                    arena,
                    short_m,
                    c.text,
                    theme.type_scale.caption,
                ))
                .build(arena);
        };

        let open_key = crate::auto::key(arena, ("cal_month_menu", base));
        let is_open = arena.auto_bool(open_key, false);
        let toggle_act = auto_toggle_action(open_key);

        let trigger = div()
            .row()
            .items_center()
            .gap(4.0)
            .px(8.0)
            .h(26.0)
            .bg(c.elevated)
            .hover_bg(c.hover)
            .border(BORDER_W, if is_open { c.accent } else { c.border })
            .rounded(theme.radius.sm)
            .on_click(Action::from_id(toggle_act))
            .accessible(
                Accessible::new(AccessRole::ComboBox, format!("Month: {full_m}")).expanded(is_open),
            )
            .children([
                text_medium(arena, short_m, c.text, theme.type_scale.caption),
                Icon::new(if is_open {
                    IconKind::ChevronUp
                } else {
                    IconKind::ChevronDown
                })
                .size(10.0)
                .color(c.text_muted)
                .build(arena, theme),
            ])
            .build(arena);

        let pop_opt = if is_open {
            let items: Vec<NodeId> = (1u32..=12)
                .map(|m| {
                    let lbl = match self.system {
                        CalendarSystem::Gregorian => month_name(m),
                        CalendarSystem::Persian => persian_month_name(m),
                    };
                    menu_option(arena, theme, lbl, m == self.month, base + u64::from(m - 1))
                })
                .collect();
            Some(
                div()
                    .col()
                    .w(128.0)
                    .max_h(216.0)
                    .scroll_y(open_key)
                    .gap(2.0)
                    .p(4.0)
                    .bg(c.surface)
                    .border(BORDER_W, c.border_strong)
                    .rounded(theme.radius.md)
                    .box_shadow(theme.shadow.md)
                    .blocks_pointer()
                    .accessible(Accessible::new(AccessRole::List, "Months"))
                    .children(items)
                    .build(arena),
            )
        } else {
            None
        };

        let anchor_key = crate::overlays::overlay_anchor_key(0x4341_4C4D_0000_0000, base);
        crate::overlays::wrap_anchored_overlay(
            arena,
            trigger,
            pop_opt,
            crate::overlays::AnchoredOverlay {
                anchor_key,
                placement: crate::overlays::AnchorPlacement::BottomStart,
                est_panel_size: (128.0, 216.0),
                gap: theme.space.xs,
                fallback_trigger_h: 26.0,
                z_index: SELECT_Z_INDEX + 10,
                on_dismiss: is_open.then_some(toggle_act),
            },
        )
    }

    fn build_year_menu(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let year_str = self.year.to_string();

        let Some(base) = self.rules.on_select_year_base else {
            return div()
                .row()
                .items_center()
                .px(8.0)
                .h(26.0)
                .bg(c.elevated)
                .border(BORDER_W, c.border)
                .rounded(theme.radius.sm)
                .child(text_medium(
                    arena,
                    year_str,
                    c.text,
                    theme.type_scale.caption,
                ))
                .build(arena);
        };

        let open_key = crate::auto::key(arena, ("cal_year_menu", base));
        let is_open = arena.auto_bool(open_key, false);
        let toggle_act = auto_toggle_action(open_key);

        let trigger = div()
            .row()
            .items_center()
            .gap(4.0)
            .px(8.0)
            .h(26.0)
            .bg(c.elevated)
            .hover_bg(c.hover)
            .border(BORDER_W, if is_open { c.accent } else { c.border })
            .rounded(theme.radius.sm)
            .on_click(Action::from_id(toggle_act))
            .accessible(
                Accessible::new(AccessRole::ComboBox, format!("Year: {year_str}"))
                    .expanded(is_open),
            )
            .children([
                text_medium(arena, year_str, c.text, theme.type_scale.caption),
                Icon::new(if is_open {
                    IconKind::ChevronUp
                } else {
                    IconKind::ChevronDown
                })
                .size(10.0)
                .color(c.text_muted)
                .build(arena, theme),
            ])
            .build(arena);

        let pop_opt = if is_open {
            let (start_y, end_y) = self.effective_year_range();
            let items: Vec<NodeId> = (start_y..=end_y)
                .enumerate()
                .map(|(idx, y)| {
                    menu_option(
                        arena,
                        theme,
                        &y.to_string(),
                        y == self.year,
                        base + idx as u64,
                    )
                })
                .collect();
            Some(
                div()
                    .col()
                    .w(88.0)
                    .max_h(216.0)
                    .scroll_y(open_key)
                    .gap(2.0)
                    .p(4.0)
                    .bg(c.surface)
                    .border(BORDER_W, c.border_strong)
                    .rounded(theme.radius.md)
                    .box_shadow(theme.shadow.md)
                    .blocks_pointer()
                    .accessible(Accessible::new(AccessRole::List, "Years"))
                    .children(items)
                    .build(arena),
            )
        } else {
            None
        };

        let anchor_key = crate::overlays::overlay_anchor_key(0x4341_4C59_0000_0000, base);
        crate::overlays::wrap_anchored_overlay(
            arena,
            trigger,
            pop_opt,
            crate::overlays::AnchoredOverlay {
                anchor_key,
                placement: crate::overlays::AnchorPlacement::BottomStart,
                est_panel_size: (88.0, 216.0),
                gap: theme.space.xs,
                fallback_trigger_h: 26.0,
                z_index: SELECT_Z_INDEX + 10,
                on_dismiss: is_open.then_some(toggle_act),
            },
        )
    }
}

fn menu_option(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: &str,
    selected: bool,
    action: ActionId,
) -> NodeId {
    let c = &theme.colors;
    div()
        .row()
        .w_full()
        .h(26.0)
        .px(8.0)
        .items_center()
        .bg(if selected {
            c.accent.with_alpha(0.16)
        } else {
            c.surface
        })
        .hover_bg(c.hover)
        .rounded(theme.radius.sm)
        .on_click(Action::from_id(action))
        .accessible(Accessible::new(AccessRole::MenuItem, label).selected(selected))
        .child(text_medium(
            arena,
            label,
            if selected { c.accent } else { c.text },
            theme.type_scale.caption,
        ))
        .build(arena)
}
