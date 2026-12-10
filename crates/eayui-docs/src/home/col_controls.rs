//! Column 1 of the Home bento showcase: Controls Playground, Workspace Menus, and Savings Targets.

use super::card_shell;
use super::state::{
    ACT_HOME_CTRL_BADGE_BASE, ACT_HOME_CTRL_BTN_BASE, ACT_HOME_CTRL_MSG_FOCUS,
    ACT_HOME_CTRL_NAME_FOCUS, ACT_HOME_CTRL_SPINNER_TOGGLE, ACT_HOME_NAV_ACCT_BASE,
    ACT_HOME_NAV_PLAN_BASE, ACT_HOME_SAVINGS_REAL_DEC, ACT_HOME_SAVINGS_REAL_INC,
    ACT_HOME_SAVINGS_RET_DEC, ACT_HOME_SAVINGS_RET_INC,
};
use crate::previews::{ACT_PREVIEW_MDIALOG_OPEN, ACT_PREVIEW_OPEN_ALERT_DIALOG};
use crate::{DocsApp, FocusedField};
use eayui_components::{
    Button, ButtonSize, ButtonVariant, ControlSize, Icon, IconKind, Separator, Spinner, TextInput,
};
use eayui_core::{
    ActionId, NodeId, UiArena, div, text, text_bold, text_medium, text_mono, text_semibold,
};

impl DocsApp {
    /// Builds Column 1 cards: quick controls, compact nav menus, and spring savings progress.
    pub(super) fn render_home_col_controls(&self, arena: &mut UiArena) -> Vec<NodeId> {
        vec![
            self.render_card_controls_playground(arena),
            self.render_card_nav_menus(arena),
            self.render_card_savings_targets(arena),
        ]
    }

    fn render_card_controls_playground(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let btn_specs = [
            ("Button", ButtonVariant::Primary, Some(IconKind::ArrowRight)),
            ("Secondary", ButtonVariant::Secondary, None),
            ("Outline", ButtonVariant::Outline, None),
        ];
        let mut btn_nodes = Vec::with_capacity(3);
        for (idx, (label, var, icon)) in btn_specs.into_iter().enumerate() {
            let act = ACT_HOME_CTRL_BTN_BASE + idx as ActionId;
            let active = self.home.ctrl_active_btn == idx;
            let mut b = Button::new(label)
                .variant(if active && idx == 0 {
                    ButtonVariant::Primary
                } else {
                    var
                })
                .size(ButtonSize::Xs)
                .on_click(act);
            if let Some(ic) = icon {
                b = b.trailing_icon(ic);
            }
            let hover = arena.hover_factor(act);
            let node = b.build(arena, t);
            btn_nodes.push(div().translate(0.0, -1.5 * hover).child(node).build(arena));
        }
        let btn_row = div()
            .row()
            .w_full()
            .items_center()
            .gap(6.0)
            .children(btn_nodes)
            .build(arena);

        let name_focused = self.focused_field == Some(FocusedField::HomeCtrlName);
        let name_field = TextInput::new(&self.home.ctrl_name)
            .placeholder("Name")
            .size(ControlSize::Sm)
            .focused(name_focused)
            .on_click(ACT_HOME_CTRL_NAME_FOCUS)
            .build(arena, t);
        let search_ic = Icon::new(IconKind::Search)
            .size(13.0)
            .color(c.text_muted)
            .build(arena, t);
        let name_row = div()
            .row()
            .w_full()
            .items_center()
            .gap(6.0)
            .children([name_field, search_ic])
            .build(arena);

        let msg_focused = self.focused_field == Some(FocusedField::HomeCtrlMsg);
        let msg_text = if self.home.ctrl_message.is_empty() {
            "Message..."
        } else {
            self.home.ctrl_message.as_str()
        };
        let msg_color = if self.home.ctrl_message.is_empty() {
            c.text_muted
        } else {
            c.text
        };
        let msg_border = if msg_focused { c.focus_ring } else { c.border };
        let msg_box = div()
            .col()
            .w_full()
            .h(56.0)
            .px(t.space.sm)
            .py(t.space.xs)
            .bg(c.elevated)
            .hover_bg(c.hover)
            .border(if msg_focused { 1.5 } else { 1.0 }, msg_border)
            .rounded(t.radius.md)
            .on_click(ACT_HOME_CTRL_MSG_FOCUS)
            .child(text(arena, msg_text, msg_color, t.type_scale.small))
            .build(arena);

        let mode_labels = ["Default", "Secondary", "Outline"];
        let mut mode_items = Vec::with_capacity(4);
        for (i, lbl) in mode_labels.into_iter().enumerate() {
            let act = ACT_HOME_CTRL_BADGE_BASE + i as ActionId;
            let active = self.home.ctrl_active_badge == i;
            let item = Button::new(lbl)
                .variant(if active {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Outline
                })
                .size(ButtonSize::Xs)
                .rounded_full(true)
                .on_click(act)
                .build(arena, t);
            mode_items.push(item);
        }
        let spin_icon: NodeId = if self.home.ctrl_spinning {
            Spinner::new()
                .size(14.0)
                .color(c.text_secondary)
                .build(arena, t)
        } else {
            Icon::new(IconKind::Clock)
                .size(13.0)
                .color(c.text_muted)
                .build(arena, t)
        };
        let spin_btn = div()
            .row()
            .items_center()
            .justify_center()
            .w(24.0)
            .h(24.0)
            .rounded(t.radius.full)
            .bg(c.elevated)
            .hover_bg(c.hover)
            .border(1.0, c.border)
            .on_click(ACT_HOME_CTRL_SPINNER_TOGGLE)
            .child(spin_icon)
            .build(arena);
        mode_items.push(spin_btn);
        let mode_row = div()
            .row()
            .w_full()
            .items_center()
            .gap(6.0)
            .children(mode_items)
            .build(arena);

        let alert_btn = Button::new("Alert Dialog")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Xs)
            .on_click(ACT_PREVIEW_OPEN_ALERT_DIALOG)
            .build(arena, t);
        let modal_btn = Button::new("Modal Dialog")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Xs)
            .on_click(ACT_PREVIEW_MDIALOG_OPEN)
            .build(arena, t);
        let clicks_note = text_mono(
            arena,
            if self.home.ctrl_clicks > 0 {
                format!("{} taps", self.home.ctrl_clicks)
            } else {
                "Live".to_string()
            },
            c.text_muted,
            t.type_scale.caption,
        );
        let footer_row = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(6.0)
            .children([alert_btn, modal_btn, clicks_note])
            .build(arena);

        card_shell(
            arena,
            t,
            vec![btn_row, name_row, msg_box, mode_row, footer_row],
        )
    }

    fn render_card_nav_menus(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let build_menu = |arena: &mut UiArena,
                          heading: &str,
                          items: &[(&str, IconKind)],
                          active_idx: usize,
                          base_act: ActionId|
         -> NodeId {
            let mut rows = Vec::with_capacity(items.len() + 1);
            rows.push(text_medium(
                arena,
                heading,
                c.text_muted,
                t.type_scale.caption,
            ));
            for (i, &(label, kind)) in items.iter().enumerate() {
                let act = base_act + i as ActionId;
                let selected = i == active_idx;
                let hover = arena.hover_factor(act);
                let slide_x =
                    arena.animate_spring(0x484D_4E55_0000 ^ act, if selected { 3.0 } else { 0.0 });
                let ic = Icon::new(kind)
                    .size(12.0)
                    .color(if selected { c.text } else { c.text_muted })
                    .build(arena, t);
                let lbl = if selected {
                    text_medium(arena, label, c.text, t.type_scale.small)
                } else {
                    text(arena, label, c.text_secondary, t.type_scale.small)
                };
                let mut row = div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(7.0)
                    .px(8.0)
                    .py(5.0)
                    .rounded(t.radius.sm)
                    .hover_bg(c.hover)
                    .translate(slide_x + hover * 1.5, 0.0)
                    .on_click(act)
                    .children([ic, lbl]);
                if selected {
                    row = row.bg(c.elevated);
                }
                rows.push(row.build(arena));
            }
            div()
                .col()
                .grow(1.0)
                .basis_0()
                .gap(3.0)
                .p(t.space.md)
                .bg(c.surface)
                .border(1.0, c.border)
                .rounded(t.radius.lg)
                .children(rows)
                .build(arena)
        };

        let left_menu = build_menu(
            arena,
            "Planning",
            &[
                ("Documents", IconKind::File),
                ("Budget", IconKind::Grid),
                ("Reports", IconKind::Folder),
                ("Goals", IconKind::Star),
                ("Calendar", IconKind::Calendar),
            ],
            self.home.plan_selected,
            ACT_HOME_NAV_PLAN_BASE,
        );
        let right_menu = build_menu(
            arena,
            "Account",
            &[
                ("Profile", IconKind::Eye),
                ("Billing", IconKind::Check),
                ("Alerts", IconKind::Info),
                ("Security", IconKind::Settings),
                ("Theme", IconKind::Sparkles),
            ],
            self.home.acct_selected,
            ACT_HOME_NAV_ACCT_BASE,
        );

        div()
            .row()
            .w_full()
            .gap(t.space.sm)
            .children([left_menu, right_menu])
            .build(arena)
    }

    fn render_card_savings_targets(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let hdr = text_semibold(arena, "Savings Targets", c.text, t.type_scale.label);
        let sub = text(
            arena,
            "Active milestones for 2026 across your portfolio.",
            c.text_muted,
            t.type_scale.caption,
        );

        let build_target = |arena: &mut UiArena,
                            key: u64,
                            kicker: &str,
                            goal_total: f32,
                            saved: f32,
                            dec_act: ActionId,
                            inc_act: ActionId|
         -> NodeId {
            let target_ratio = (saved / goal_total).clamp(0.0, 1.0);
            let anim_ratio = arena.animate_spring(key, target_ratio).clamp(0.0, 1.0);
            let anim_saved = anim_ratio * goal_total;
            let pct = (anim_ratio * 100.0).round() as u32;

            let dec = Button::new("-")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Xs)
                .on_click(dec_act)
                .build(arena, t);
            let inc = Button::new("+")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Xs)
                .on_click(inc_act)
                .build(arena, t);
            let top_row = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .children([
                    text_medium(arena, kicker, c.text_muted, t.type_scale.caption),
                    div().row().gap(2.0).children([dec, inc]).build(arena),
                ])
                .build(arena);

            let amount = text_bold(arena, format_usd_whole(goal_total), c.text, 20.0);

            let fill_w = (anim_ratio * 184.0).clamp(6.0, 184.0);
            let fill = div()
                .w(fill_w)
                .h(6.0)
                .bg(c.accent)
                .rounded(t.radius.full)
                .build(arena);
            let bar = div()
                .row()
                .w_full()
                .h(6.0)
                .bg(c.elevated)
                .rounded(t.radius.full)
                .clip()
                .child(fill)
                .build(arena);

            let meta_row = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .children([
                    text_mono(
                        arena,
                        format!("{pct}% achieved"),
                        c.text_muted,
                        t.type_scale.caption,
                    ),
                    text_mono(
                        arena,
                        format_usd_whole(anim_saved),
                        c.text_secondary,
                        t.type_scale.caption,
                    ),
                ])
                .build(arena);

            div()
                .col()
                .w_full()
                .gap(6.0)
                .children([top_row, amount, bar, meta_row])
                .build(arena)
        };

        let ret = build_target(
            arena,
            0x484F_4D45_5301,
            "Retirement",
            420_000.0,
            self.home.retirement_saved,
            ACT_HOME_SAVINGS_RET_DEC,
            ACT_HOME_SAVINGS_RET_INC,
        );
        let sep = Separator::horizontal().build(arena, t);
        let real = build_target(
            arena,
            0x484F_4D45_5302,
            "Real Estate",
            85_000.0,
            self.home.real_estate_saved,
            ACT_HOME_SAVINGS_REAL_DEC,
            ACT_HOME_SAVINGS_REAL_INC,
        );

        card_shell(arena, t, vec![hdr, sub, ret, sep, real])
    }
}

/// Formats a whole USD value with comma grouping (e.g. `$420,000`).
pub(super) fn format_usd_whole(val: f32) -> String {
    let n = val.round().max(0.0) as u64;
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + 4);
    out.push('$');
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}
