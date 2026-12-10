//! Column 3 of the Home bento showcase: Set a New Milestone, Payout Threshold, and Account Access.

use super::card_shell;
use super::col_controls::format_usd_whole;
use super::state::{
    ACT_HOME_ACCT_DANGER_TOGGLE, ACT_HOME_ACCT_PW_TOGGLE, ACT_HOME_ACCT_UPDATE,
    ACT_HOME_GOAL_AMT_CYCLE, ACT_HOME_GOAL_CANCEL, ACT_HOME_GOAL_CREATE, ACT_HOME_GOAL_DATE_CYCLE,
    ACT_HOME_GOAL_NAME_FOCUS, ACT_HOME_PAYOUT_CURR_OPT_BASE, ACT_HOME_PAYOUT_CURR_TOGGLE,
    ACT_HOME_PAYOUT_NOTES_FOCUS, ACT_HOME_PAYOUT_SAVE, ACT_HOME_PAYOUT_SLIDER, GOAL_AMOUNTS,
    GOAL_DATES, PAYOUT_CURRENCIES,
};
use crate::{DocsApp, FocusedField};
use eayui_components::{
    Button, ButtonSize, ButtonVariant, ControlSize, Icon, IconKind, Separator, Slider, TextInput,
};
use eayui_core::{
    ActionId, NodeId, UiArena, div, text, text_bold, text_medium, text_mono, text_semibold,
};

impl DocsApp {
    /// Builds Column 3 cards: Milestone form, Payout Threshold slider/select, and Account Access.
    pub(super) fn render_home_col_forms(&self, arena: &mut UiArena) -> Vec<NodeId> {
        vec![
            self.render_card_milestone(arena),
            self.render_card_payout_threshold(arena),
            self.render_card_account_access(arena),
        ]
    }

    fn render_card_milestone(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let hdr = text_semibold(arena, "Set a new milestone", c.text, t.type_scale.label);
        let sub = text(
            arena,
            "Define your financial target and pace your savings.",
            c.text_muted,
            t.type_scale.caption,
        );

        let name_focused = self.focused_field == Some(FocusedField::HomeGoalName);
        let goal_input = TextInput::new(&self.home.goal_name)
            .label("Goal Name")
            .placeholder("e.g. New Car, Downpayment")
            .size(ControlSize::Sm)
            .focused(name_focused)
            .on_click(ACT_HOME_GOAL_NAME_FOCUS)
            .build(arena, t);

        let amt_label = GOAL_AMOUNTS[self.home.goal_amount_idx].0;
        let date_label = GOAL_DATES[self.home.goal_date_idx];

        let pill_field = |arena: &mut UiArena, lbl: &str, val: &str, act: ActionId| -> NodeId {
            let box_node = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .px(10.0)
                .py(7.0)
                .bg(c.elevated)
                .hover_bg(c.hover)
                .border(1.0, c.border)
                .rounded(t.radius.md)
                .on_click(act)
                .children([
                    text_mono(arena, val, c.text, t.type_scale.small),
                    Icon::new(IconKind::ChevronDown)
                        .size(11.0)
                        .color(c.text_muted)
                        .build(arena, t),
                ])
                .build(arena);
            div()
                .col()
                .grow(1.0)
                .basis_0()
                .gap(4.0)
                .children([
                    text(arena, lbl, c.text_secondary, t.type_scale.caption),
                    box_node,
                ])
                .build(arena)
        };

        let meta_row = div()
            .row()
            .w_full()
            .gap(8.0)
            .children([
                pill_field(arena, "Target Amount", amt_label, ACT_HOME_GOAL_AMT_CYCLE),
                pill_field(arena, "Target Date", date_label, ACT_HOME_GOAL_DATE_CYCLE),
            ])
            .build(arena);

        let create_btn = Button::new("Create Goal")
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .full_width(true)
            .on_click(ACT_HOME_GOAL_CREATE)
            .build(arena, t);
        let cancel_btn = Button::new("Cancel")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .full_width(true)
            .on_click(ACT_HOME_GOAL_CANCEL)
            .build(arena, t);

        let mut children = vec![hdr, sub, goal_input, meta_row, create_btn, cancel_btn];
        let has_msg = self.home.goal_created_msg.is_some();
        if let Some(banner) = arena.collapsible_box(0x484F_474F_0001, has_msg, |arena| {
            let msg = self
                .home
                .goal_created_msg
                .as_deref()
                .unwrap_or("Milestone saved.");
            let ic = Icon::new(IconKind::Check)
                .size(12.0)
                .color(c.success)
                .build(arena, t);
            div()
                .row()
                .w_full()
                .items_center()
                .gap(6.0)
                .px(10.0)
                .py(7.0)
                .bg(c.elevated)
                .border(1.0, c.border_strong)
                .rounded(t.radius.md)
                .children([ic, text_medium(arena, msg, c.text, t.type_scale.caption)])
                .build(arena)
        }) {
            children.push(banner);
        }

        card_shell(arena, t, children)
    }

    fn render_card_payout_threshold(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let hdr = text_semibold(arena, "Payout Threshold", c.text, t.type_scale.label);
        let sub = text(
            arena,
            "Minimum balance required before automatic payout.",
            c.text_muted,
            t.type_scale.caption,
        );

        let (curr_label, curr_sym) = PAYOUT_CURRENCIES[self.home.payout_curr_idx];
        let curr_trigger = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(10.0)
            .py(7.0)
            .bg(c.elevated)
            .hover_bg(c.hover)
            .border(
                1.0,
                if self.home.payout_curr_open {
                    c.focus_ring
                } else {
                    c.border
                },
            )
            .rounded(t.radius.md)
            .on_click(ACT_HOME_PAYOUT_CURR_TOGGLE)
            .children([
                text(arena, curr_label, c.text, t.type_scale.small),
                Icon::new(if self.home.payout_curr_open {
                    IconKind::ChevronUp
                } else {
                    IconKind::ChevronDown
                })
                .size(12.0)
                .color(c.text_muted)
                .build(arena, t),
            ])
            .build(arena);

        let mut curr_block_children = vec![
            text(
                arena,
                "Preferred Currency",
                c.text_secondary,
                t.type_scale.caption,
            ),
            curr_trigger,
        ];
        if let Some(opts) =
            arena.collapsible_box(0x484F_5043_0001, self.home.payout_curr_open, |arena| {
                let rows: Vec<NodeId> = PAYOUT_CURRENCIES
                    .iter()
                    .enumerate()
                    .map(|(idx, &(lbl, _))| {
                        let active = idx == self.home.payout_curr_idx;
                        div()
                            .row()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .px(10.0)
                            .py(6.0)
                            .bg(if active { c.hover } else { c.elevated })
                            .hover_bg(c.hover)
                            .rounded(t.radius.sm)
                            .on_click(ACT_HOME_PAYOUT_CURR_OPT_BASE + idx as ActionId)
                            .children([
                                text(arena, lbl, c.text, t.type_scale.caption),
                                text(
                                    arena,
                                    if active { "Selected" } else { "" },
                                    c.text_muted,
                                    t.type_scale.caption,
                                ),
                            ])
                            .build(arena)
                    })
                    .collect();
                div()
                    .col()
                    .w_full()
                    .gap(2.0)
                    .p(4.0)
                    .bg(c.elevated)
                    .border(1.0, c.border_strong)
                    .rounded(t.radius.md)
                    .children(rows)
                    .build(arena)
            })
        {
            curr_block_children.push(opts);
        }
        let curr_block = div()
            .col()
            .w_full()
            .gap(4.0)
            .children(curr_block_children)
            .build(arena);

        let anim_val = arena
            .animate_spring(0x484F_5054_0001, self.home.payout_threshold)
            .clamp(50.0, 10_000.0);
        let formatted = if curr_sym == "$" {
            format!("{}.00", format_usd_whole(anim_val))
        } else {
            format!("{curr_sym}{:.0}", anim_val)
        };
        let slider_hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                text(
                    arena,
                    "Minimum Payout",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
                text_bold(arena, formatted, c.text, 16.0),
            ])
            .build(arena);
        let slider = Slider::new(self.home.payout_threshold, 50.0, 10_000.0)
            .step(50.0)
            .width(204.0)
            .show_value(false)
            .size(ControlSize::Sm)
            .on_change(ACT_HOME_PAYOUT_SLIDER)
            .build(arena, t);
        let slider_bounds = div()
            .row()
            .w_full()
            .justify_between()
            .children([
                text_mono(arena, "$50 min", c.text_muted, t.type_scale.caption),
                text_mono(arena, "$10,000 max", c.text_muted, t.type_scale.caption),
            ])
            .build(arena);

        let notes_focused = self.focused_field == Some(FocusedField::HomePayoutNotes);
        let notes = TextInput::new(&self.home.payout_notes)
            .label("Notes")
            .placeholder("Add payout instructions...")
            .size(ControlSize::Sm)
            .focused(notes_focused)
            .on_click(ACT_HOME_PAYOUT_NOTES_FOCUS)
            .build(arena, t);

        let save_btn = Button::new(if self.home.payout_saved {
            "Threshold Saved"
        } else {
            "Save Threshold"
        })
        .variant(if self.home.payout_saved {
            ButtonVariant::Secondary
        } else {
            ButtonVariant::Primary
        })
        .size(ControlSize::Sm)
        .full_width(true)
        .on_click(ACT_HOME_PAYOUT_SAVE)
        .build(arena, t);

        card_shell(
            arena,
            t,
            vec![
                hdr,
                sub,
                curr_block,
                slider_hdr,
                slider,
                slider_bounds,
                notes,
                save_btn,
            ],
        )
    }

    fn render_card_account_access(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let hdr = text_semibold(arena, "Account Access", c.text, t.type_scale.label);
        let sub = text(
            arena,
            "Update credentials or re-authenticate.",
            c.text_muted,
            t.type_scale.caption,
        );

        let email_box = div()
            .col()
            .w_full()
            .gap(4.0)
            .children([
                text(
                    arena,
                    "Email Address",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
                div()
                    .row()
                    .w_full()
                    .px(10.0)
                    .py(7.0)
                    .bg(c.elevated)
                    .border(1.0, c.border)
                    .rounded(t.radius.md)
                    .child(text_mono(
                        arena,
                        "artist@studio.inc",
                        c.text,
                        t.type_scale.caption,
                    ))
                    .build(arena),
            ])
            .build(arena);

        let pw_display = if self.home.acct_pw_visible {
            "eayui-gpu-2026!"
        } else {
            "**************"
        };
        let eye_ic = Icon::new(if self.home.acct_pw_visible {
            IconKind::EyeOff
        } else {
            IconKind::Eye
        })
        .size(13.0)
        .color(c.text_muted)
        .build(arena, t);
        let pw_box = div()
            .col()
            .w_full()
            .gap(4.0)
            .children([
                text(
                    arena,
                    "Current Password",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .px(10.0)
                    .py(7.0)
                    .bg(c.elevated)
                    .hover_bg(c.hover)
                    .border(1.0, c.border)
                    .rounded(t.radius.md)
                    .on_click(ACT_HOME_ACCT_PW_TOGGLE)
                    .children([
                        text_mono(arena, pw_display, c.text, t.type_scale.caption),
                        eye_ic,
                    ])
                    .build(arena),
            ])
            .build(arena);

        let update_btn = Button::new(if self.home.acct_security_updated {
            "Security Verified"
        } else {
            "Update Security"
        })
        .variant(if self.home.acct_security_updated {
            ButtonVariant::Secondary
        } else {
            ButtonVariant::Primary
        })
        .size(ControlSize::Sm)
        .full_width(true)
        .on_click(ACT_HOME_ACCT_UPDATE)
        .build(arena, t);

        let danger_hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(10.0)
            .py(7.0)
            .bg(c.elevated)
            .hover_bg(c.hover)
            .border(1.0, c.danger.with_alpha(0.35))
            .rounded(t.radius.md)
            .on_click(ACT_HOME_ACCT_DANGER_TOGGLE)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .children([
                        Icon::new(IconKind::AlertTriangle)
                            .size(12.0)
                            .color(c.danger)
                            .build(arena, t),
                        text_medium(arena, "Danger Zone", c.danger, t.type_scale.caption),
                    ])
                    .build(arena),
                Icon::new(if self.home.acct_danger_open {
                    IconKind::ChevronDown
                } else {
                    IconKind::ChevronRight
                })
                .size(11.0)
                .color(c.text_muted)
                .build(arena, t),
            ])
            .build(arena);

        let mut children = vec![
            hdr,
            sub,
            email_box,
            pw_box,
            update_btn,
            Separator::horizontal().build(arena, t),
            danger_hdr,
        ];
        if let Some(danger_body) =
            arena.collapsible_box(0x484F_445A_0001, self.home.acct_danger_open, |arena| {
                let archive_btn = Button::new("Archive Workspace")
                    .variant(ButtonVariant::Danger)
                    .size(ButtonSize::Xs)
                    .full_width(true)
                    .on_click(ACT_HOME_ACCT_DANGER_TOGGLE)
                    .build(arena, t);
                div()
                    .col()
                    .w_full()
                    .gap(6.0)
                    .py(4.0)
                    .children([
                        text(
                            arena,
                            "Archiving revokes active sessions and pauses payouts.",
                            c.text_muted,
                            t.type_scale.caption,
                        ),
                        archive_btn,
                    ])
                    .build(arena)
            })
        {
            children.push(danger_body);
        }

        card_shell(arena, t, children)
    }
}
