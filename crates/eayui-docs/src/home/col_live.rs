//! Home Bento Row 2 Center (Rich Object Orders + Studio Crew) and
//! Row 3 Right (WASM Shader Builds Bar Chart + Live eayui Guide).

use super::state::QUICK_CHAT_PROMPTS;
use crate::DocsApp;
use eayui_components::{
    Animate, AnimateLoop, AnimatePreset, Avatar, AvatarGroup, Button, ButtonSize, ButtonVariant,
    ControlSize, Icon, IconKind, LoopPreset, Separator, TextInput,
};
use eayui_core::{
    ActionId, NodeId, Rgba, UiArena, div, text, text_medium, text_mono, text_semibold,
};

impl DocsApp {
    /// Row 2 Center: Rich object rows (Avatar + Name + Plan + Tabular Price + Status)
    /// with zero inner card boxing and a clean overlapping AvatarGroup crew footer.
    pub(super) fn render_home_object_orders_card(&self, arena: &mut UiArena, tint: Rgba) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let h = &self.home;

        let hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                text_semibold(arena, "Recent Orders", c.text, 14.0),
                text_mono(arena, "TableCell::node", c.text_muted, 11.0),
            ])
            .build(arena);

        let items = [
            (
                "Nadia Kusuma",
                "Pro Studio · Visa ••42",
                "$316.00",
                "Paid",
                c.success,
                "INV-2041 · Dec 12, 09:14 · 4 seats",
            ),
            (
                "Clara Lindqvist",
                "Enterprise · SEPA",
                "$837.00",
                "Pending",
                c.warning,
                "INV-2040 · awaiting bank transfer",
            ),
            (
                "Kenji Sato",
                "Team GPU · Amex ••09",
                "$242.00",
                "Paid",
                c.success,
                "INV-2039 · Dec 11, 17:52 · 2 seats",
            ),
        ];
        let mut rows = Vec::with_capacity(items.len() * 2);
        for (i, (name, meta, amt, st, st_col, detail)) in items.into_iter().enumerate() {
            if i > 0 {
                rows.push(Separator::horizontal().build(arena, t));
            }
            let active = h.order_active == Some(i);
            let key = 0x484F_4F52_0000_0000 ^ i as u64;
            let turn = arena.animate_spring(key ^ 0x10, if active { 1.0 } else { 0.0 });
            let chevron = Icon::new(IconKind::ChevronRight)
                .size(11.0)
                .color(c.text_muted)
                .build(arena, t);
            let chevron = div().rotate(turn * 90.0).child(chevron).build(arena);
            let av = Avatar::new(name).size(ControlSize::Sm).build(arena, t);
            let mut row = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(8.0)
                .px(8.0)
                .py(7.0)
                .rounded(t.radius.sm)
                .hover_bg(c.hover)
                .on_click(crate::Msg::from(
                    crate::page_msg::HomePageMsg::HomeOrderViewBase((i as ActionId) as usize),
                ))
                .children([
                    div()
                        .row()
                        .items_center()
                        .gap(9.0)
                        .min_w(0.0)
                        .children([
                            av,
                            div()
                                .col()
                                .min_w(0.0)
                                .clip()
                                .children([
                                    text_medium(arena, name, c.text, 12.5),
                                    text(arena, meta, c.text_muted, 10.5),
                                ])
                                .build(arena),
                        ])
                        .build(arena),
                    div()
                        .row()
                        .items_center()
                        .shrink_0()
                        .gap(8.0)
                        .children([
                            div()
                                .col()
                                .items_end()
                                .gap(1.0)
                                .children([
                                    text_mono(arena, amt, c.text, 12.0),
                                    text_mono(arena, st, st_col, 10.5),
                                ])
                                .build(arena),
                            chevron,
                        ])
                        .build(arena),
                ]);
            if active {
                row = row.bg(c.hover.with_alpha(0.65));
            }
            rows.push(row.build(arena));
            if let Some(d) = arena.collapsible_box(key, active, |a| {
                let receipt = Button::new("Receipt")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Xs)
                    .build(a, t);
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(8.0)
                    .pl(49.0)
                    .pr(8.0)
                    .py(6.0)
                    .children([text_mono(a, detail, c.text_muted, 10.5), receipt])
                    .build(a)
            }) {
                rows.push(d);
            }
        }
        let rows_col = div().col().w_full().gap(2.0).children(rows).build(arena);

        // Compact overlapping Studio Crew footer row
        let av1 = Avatar::new("Nadia Kusuma")
            .size(ControlSize::Sm)
            .build(arena, t);
        let av2 = Avatar::new("Raka Pratama")
            .size(ControlSize::Sm)
            .build(arena, t);
        let av3 = Avatar::new("Clara Lindqvist")
            .size(ControlSize::Sm)
            .build(arena, t);
        let group = AvatarGroup::new([av1, av2, av3])
            .item_size(24.0)
            .overlap(7.0)
            .build(arena);
        let pinged = h.team_pinged.is_some();
        let group = AnimateLoop::new(group)
            .preset(LoopPreset::Pulse)
            .period_ms(1200)
            .paused(!pinged)
            .build(arena);
        let ping_btn = Button::new(if pinged { "Pinged" } else { "Ping Crew" })
            .variant(if pinged {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Ghost
            })
            .size(ButtonSize::Xs)
            .on_click(crate::Msg::from(
                crate::page_msg::HomePageMsg::HomeTeamPingBase(0),
            ))
            .build(arena, t);
        let sep = Separator::horizontal().build(arena, t);
        let crew_row = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children([group, text(arena, "3 online", c.text_muted, 11.0)])
                    .build(arena),
                ping_btn,
            ])
            .build(arena);

        self.studio_card(arena, tint, false, vec![hdr, rows_col, sep, crew_row])
    }

    /// Row 3 Right: Interactive WASM Shader Builds Bar Chart + Quick eayui Guide Scratchpad.
    pub(super) fn render_home_builds_guide_card(
        &self,
        arena: &mut UiArena,
        tint: Rgba,
        chart_w: f32,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let h = &self.home;

        let bars = self.render_home_builds_bars(arena, tint, chart_w);
        let sep = Separator::horizontal().build(arena, t);

        let guide_hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                text_semibold(arena, "Quick eayui Reference", c.text, 13.5),
                Button::new("Clear")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::from(
                        crate::page_msg::HomePageMsg::HomeChatReset,
                    ))
                    .build(arena, t),
            ])
            .build(arena);

        let chips: Vec<NodeId> = QUICK_CHAT_PROMPTS
            .iter()
            .enumerate()
            .map(|(i, lbl)| {
                Button::new(*lbl)
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::from(
                        crate::page_msg::HomePageMsg::HomeChatPromptBase((i as ActionId) as usize),
                    ))
                    .build(arena, t)
            })
            .collect();
        let chip_row = div().row().wrap().gap(5.0).children(chips).build(arena);

        let feed = if h.chat_messages.is_empty() {
            text(
                arena,
                "Select a topic or type a question about ui!, BoxDecoration, or rich tables.",
                c.text_muted,
                11.5,
            )
        } else {
            let first_seq = h.chat_seq - h.chat_messages.len() as u64;
            let mut lines = Vec::with_capacity(h.chat_messages.len());
            for (i, (is_user, body)) in h.chat_messages.iter().enumerate() {
                let prefix = if *is_user { "You · " } else { "eayui · " };
                let line = div()
                    .row()
                    .w_full()
                    .py(3.0)
                    .child(text(
                        arena,
                        format!("{prefix}{body}"),
                        if *is_user { c.text } else { c.text_secondary },
                        11.5,
                    ))
                    .build(arena);
                let seq = first_seq + i as u64;
                lines.push(
                    Animate::new(0x484F_4348_0000_0000 ^ seq, line)
                        .preset(AnimatePreset::SlideUp)
                        .delay_ms(if *is_user { 0 } else { 140 })
                        .duration_ms(260)
                        .distance(6.0)
                        .w_full(true)
                        .build(arena),
                );
            }
            div().col().w_full().gap(2.0).children(lines).build(arena)
        };

        let input = div()
            .col()
            .grow(1.0)
            .basis_0()
            .min_w(0.0)
            .child(
                TextInput::new(h.chat_input.as_str())
                    .placeholder("Ask about ui!, shaders, DataTable...")
                    .field_id(crate::fields::FIELD_HOME_CHAT)
                    .build(arena, t),
            )
            .build(arena);
        let send_btn = Button::new("Send")
            .variant(ButtonVariant::Primary)
            .size(ButtonSize::Xs)
            .on_click(crate::Msg::from(crate::page_msg::HomePageMsg::HomeChatSend))
            .build(arena, t);
        let input_row = div()
            .row()
            .w_full()
            .items_center()
            .gap(6.0)
            .children([input, send_btn])
            .build(arena);

        self.studio_card(
            arena,
            tint,
            false,
            vec![bars, sep, guide_hdr, chip_row, feed, input_row],
        )
    }
}
