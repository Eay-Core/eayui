//! Column 4 of the Home bento showcase: QR Mobile Connect, Live Chat, and Payments Quick Actions.

use super::card_shell;
use super::state::{
    ACT_HOME_CHAT_INPUT_FOCUS, ACT_HOME_CHAT_PROMPT_BASE, ACT_HOME_CHAT_RESET, ACT_HOME_CHAT_SEND,
    ACT_HOME_PAYMENT_TILE_BASE, ACT_HOME_QR_REFRESH, ACT_HOME_QR_SCAN_TOGGLE, QUICK_CHAT_PROMPTS,
};
use crate::{DocsApp, FocusedField};
use eayui_components::{Button, ButtonSize, ButtonVariant, Icon, IconKind, Separator, Spinner};
use eayui_core::{
    ActionId, NodeId, Rgba, UiArena, div, text, text_medium, text_mono, text_semibold,
};

const PAYMENT_TILES: [(&str, &str, &str); 3] = [
    (
        "Change transfer limit",
        "Adjust daily wire and instant limits.",
        "Daily cap: $25,000 · Instant: $5,000",
    ),
    (
        "Scheduled transfers",
        "Automate recurring payouts and sweeps.",
        "Next sweep runs May 15 at 09:00 UTC",
    ),
    (
        "Recurring card payments",
        "Manage active virtual card mandates.",
        "3 active cards · Zero declined charges",
    ),
];

impl DocsApp {
    /// Builds Column 4 cards: GPU QR Mobile Connect, Live Interactive Chat, and Payments.
    pub(super) fn render_home_col_comms(&self, arena: &mut UiArena) -> Vec<NodeId> {
        vec![
            self.render_card_qr_connect(arena),
            self.render_card_live_chat(arena),
            self.render_card_payments(arena),
        ]
    }

    fn render_card_qr_connect(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let qr_visual = self.build_qr_matrix(arena);
        let qr_wrap = div()
            .row()
            .w_full()
            .justify_center()
            .child(qr_visual)
            .build(arena);

        let title = text_semibold(
            arena,
            match self.home.qr_state {
                1 => "Scanning mobile device...",
                2 => "Mobile device connected",
                _ => "Scan to connect mobile",
            },
            c.text,
            t.type_scale.body,
        );
        let desc = text(
            arena,
            match self.home.qr_state {
                1 => "Verifying encrypted session handshake.",
                2 => "Paired with Ledger iOS · Biometric lock enabled.",
                _ => "Click the QR code to simulate live camera pairing.",
            },
            c.text_muted,
            t.type_scale.caption,
        );

        let scan_btn = Button::new(match self.home.qr_state {
            0 => "Simulate Scan",
            1 => "Complete Pair",
            _ => "Disconnect",
        })
        .variant(if self.home.qr_state == 2 {
            ButtonVariant::Secondary
        } else {
            ButtonVariant::Outline
        })
        .size(ButtonSize::Xs)
        .on_click(ACT_HOME_QR_SCAN_TOGGLE)
        .build(arena, t);
        let refresh_btn = Button::new("New Code")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Xs)
            .on_click(ACT_HOME_QR_REFRESH)
            .build(arena, t);
        let btn_row = div()
            .row()
            .w_full()
            .justify_center()
            .gap(6.0)
            .children([scan_btn, refresh_btn])
            .build(arena);

        let text_col = div()
            .col()
            .w_full()
            .items_center()
            .gap(4.0)
            .children([title, desc])
            .build(arena);
        card_shell(arena, t, vec![qr_wrap, text_col, btn_row])
    }

    fn build_qr_matrix(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let grid_n = 13usize;
        let cell = 8.0_f32;
        let pad = 10.0_f32;
        let total = grid_n as f32 * cell + pad * 2.0;

        let dark_ink = Rgba::hex(0x09090B);
        let white_card = Rgba::hex(0xFAFAFA);

        let mut cells = Vec::with_capacity(grid_n * grid_n + 2);
        for row in 0..grid_n {
            for col in 0..grid_n {
                if qr_cell_filled(row, col, grid_n, self.home.qr_seed) {
                    cells.push(
                        div()
                            .absolute()
                            .inset(
                                Some(pad + row as f32 * cell),
                                None,
                                None,
                                Some(pad + col as f32 * cell),
                            )
                            .w(cell - 0.5)
                            .h(cell - 0.5)
                            .bg(dark_ink)
                            .rounded(1.0)
                            .build(arena),
                    );
                }
            }
        }

        if self.home.qr_state == 1 {
            arena.wants_continuous_frame = true;
            let wave = (arena.elapsed_secs * 2.2).sin() * 0.5 + 0.5;
            let sweep_y = pad + wave * (total - pad * 2.0 - 3.0);
            cells.push(
                div()
                    .absolute()
                    .inset(Some(sweep_y), None, None, Some(pad - 4.0))
                    .w(total - pad * 2.0 + 8.0)
                    .h(3.0)
                    .bg(c.success)
                    .rounded(2.0)
                    .build(arena),
            );
        } else if self.home.qr_state == 2 {
            let check = Icon::new(IconKind::Check)
                .size(22.0)
                .color(Rgba::hex(0xFAFAFA))
                .build(arena, t);
            let badge = div()
                .absolute()
                .inset(
                    Some((total - 40.0) * 0.5),
                    None,
                    None,
                    Some((total - 40.0) * 0.5),
                )
                .row()
                .w(40.0)
                .h(40.0)
                .items_center()
                .justify_center()
                .bg(c.success)
                .rounded(t.radius.full)
                .shadow_md()
                .child(check)
                .build(arena);
            cells.push(badge);
        }

        let hover = arena.hover_factor(ACT_HOME_QR_SCAN_TOGGLE);
        div()
            .w(total)
            .h(total)
            .bg(white_card)
            .rounded(t.radius.md)
            .border(1.5, c.border_strong.lerp(c.accent, hover * 0.45))
            .translate(0.0, -2.0 * hover)
            .on_click(ACT_HOME_QR_SCAN_TOGGLE)
            .children(cells)
            .build(arena)
    }

    fn render_card_live_chat(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let reset_btn = Button::new("Reset")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Xs)
            .on_click(ACT_HOME_CHAT_RESET)
            .build(arena, t);
        let hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                div()
                    .col()
                    .gap(2.0)
                    .children([
                        text_semibold(arena, "New Chat", c.text, t.type_scale.label),
                        text(
                            arena,
                            "How can I help you today?",
                            c.text_muted,
                            t.type_scale.caption,
                        ),
                    ])
                    .build(arena),
                reset_btn,
            ])
            .build(arena);

        let body = if self.home.chat_messages.is_empty() {
            let spinner = Spinner::new()
                .size(20.0)
                .color(c.text_secondary)
                .build(arena, t);
            let greet = text_semibold(arena, "Morning, builder!", c.text, t.type_scale.body);
            let hint = text(
                arena,
                "Pick a prompt or type below to test live GPU chat.",
                c.text_muted,
                t.type_scale.caption,
            );
            let prompt_btns: Vec<NodeId> = QUICK_CHAT_PROMPTS
                .iter()
                .enumerate()
                .map(|(i, &p)| {
                    Button::new(p)
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Xs)
                        .full_width(true)
                        .on_click(ACT_HOME_CHAT_PROMPT_BASE + i as ActionId)
                        .build(arena, t)
                })
                .collect();
            div()
                .col()
                .w_full()
                .items_center()
                .gap(8.0)
                .py(10.0)
                .children([
                    spinner,
                    greet,
                    hint,
                    div()
                        .col()
                        .w_full()
                        .gap(5.0)
                        .children(prompt_btns)
                        .build(arena),
                ])
                .build(arena)
        } else {
            let mut bubbles = Vec::with_capacity(self.home.chat_messages.len());
            for (idx, (is_user, msg)) in self.home.chat_messages.iter().enumerate() {
                let p = arena.animate_stagger(0x484F_4348_0000 ^ idx as u64, 0.0, 0.22);
                let dy = (1.0 - p) * 10.0;
                let bubble = div()
                    .px(10.0)
                    .py(7.0)
                    .max_w(205.0)
                    .bg(if *is_user { c.accent } else { c.elevated })
                    .rounded(t.radius.md)
                    .child(text(
                        arena,
                        msg.as_str(),
                        if *is_user { c.on_accent } else { c.text },
                        t.type_scale.caption,
                    ))
                    .build(arena);
                let mut row = div()
                    .row()
                    .w_full()
                    .opacity(p)
                    .translate(0.0, dy)
                    .child(bubble);
                row = if *is_user {
                    row.justify_end()
                } else {
                    row.justify_start()
                };
                bubbles.push(row.build(arena));
            }
            div()
                .col()
                .w_full()
                .gap(6.0)
                .py(4.0)
                .children(bubbles)
                .build(arena)
        };

        let focused = self.focused_field == Some(FocusedField::HomeChatInput);
        let draft_txt = if self.home.chat_input.is_empty() {
            "Type a message..."
        } else {
            self.home.chat_input.as_str()
        };
        let input_box = div()
            .row()
            .grow(1.0)
            .items_center()
            .px(10.0)
            .py(7.0)
            .bg(c.elevated)
            .hover_bg(c.hover)
            .border(
                if focused { 1.5 } else { 1.0 },
                if focused { c.focus_ring } else { c.border },
            )
            .rounded(t.radius.md)
            .on_click(ACT_HOME_CHAT_INPUT_FOCUS)
            .child(text(
                arena,
                draft_txt,
                if self.home.chat_input.is_empty() {
                    c.text_muted
                } else {
                    c.text
                },
                t.type_scale.caption,
            ))
            .build(arena);
        let send_btn = Button::new("")
            .leading_icon(IconKind::ArrowRight)
            .variant(ButtonVariant::Primary)
            .size(ButtonSize::IconSm)
            .rounded_full(true)
            .on_click(ACT_HOME_CHAT_SEND)
            .build(arena, t);
        let composer = div()
            .row()
            .w_full()
            .items_center()
            .gap(6.0)
            .children([input_box, send_btn])
            .build(arena);

        let sep = Separator::horizontal().build(arena, t);
        card_shell(arena, t, vec![hdr, sep, body, composer])
    }

    fn render_card_payments(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let crumb = div()
            .row()
            .w_full()
            .items_center()
            .gap(6.0)
            .children([
                text(arena, "Home", c.text_muted, t.type_scale.caption),
                text(arena, ">", c.text_muted, t.type_scale.caption),
                text(arena, "...", c.text_muted, t.type_scale.caption),
                text(arena, ">", c.text_muted, t.type_scale.caption),
                text_medium(arena, "Payments", c.text, t.type_scale.caption),
            ])
            .build(arena);

        let mut rows = vec![crumb];
        for (idx, &(title, desc, detail)) in PAYMENT_TILES.iter().enumerate() {
            let act = ACT_HOME_PAYMENT_TILE_BASE + idx as ActionId;
            let open = self.home.payment_expanded == Some(idx);
            let hover = arena.hover_factor(act);
            let ic = Icon::new(match idx {
                0 => IconKind::Settings,
                1 => IconKind::Calendar,
                _ => IconKind::Clock,
            })
            .size(13.0)
            .color(if open { c.text } else { c.text_muted })
            .build(arena, t);
            let chev = Icon::new(if open {
                IconKind::ChevronDown
            } else {
                IconKind::ChevronRight
            })
            .size(11.0)
            .color(c.text_muted)
            .build(arena, t);

            let top = div()
                .row()
                .w_full()
                .items_center()
                .gap(8.0)
                .children([
                    ic,
                    div()
                        .col()
                        .grow(1.0)
                        .gap(2.0)
                        .children([
                            text_medium(arena, title, c.text, t.type_scale.small),
                            text(arena, desc, c.text_muted, t.type_scale.caption),
                        ])
                        .build(arena),
                    chev,
                ])
                .build(arena);

            let mut tile_children = vec![top];
            if let Some(extra) =
                arena.collapsible_box(0x484F_5059_0000 ^ idx as u64, open, |arena| {
                    div()
                        .col()
                        .w_full()
                        .py(4.0)
                        .child(text_mono(
                            arena,
                            detail,
                            c.text_secondary,
                            t.type_scale.caption,
                        ))
                        .build(arena)
                })
            {
                tile_children.push(extra);
            }

            let tile = div()
                .col()
                .w_full()
                .gap(4.0)
                .px(10.0)
                .py(9.0)
                .bg(if open { c.elevated } else { c.surface })
                .hover_bg(c.hover)
                .border(1.0, if open { c.border_strong } else { c.border })
                .rounded(t.radius.md)
                .translate(0.0, -1.5 * hover)
                .on_click(act)
                .children(tile_children)
                .build(arena);
            rows.push(tile);
        }

        card_shell(arena, t, rows)
    }
}

/// Deterministic QR-like finder + data pattern for crisp GPU SDF rendering.
fn qr_cell_filled(r: usize, c: usize, n: usize, seed: u32) -> bool {
    let in_finder = |rr: usize, cc: usize, r0: usize, c0: usize| -> Option<bool> {
        if rr >= r0 && rr < r0 + 5 && cc >= c0 && cc < c0 + 5 {
            let dr = rr - r0;
            let dc = cc - c0;
            let border = dr == 0 || dr == 4 || dc == 0 || dc == 4;
            let center = dr == 2 && dc == 2;
            Some(border || center)
        } else {
            None
        }
    };
    if let Some(v) = in_finder(r, c, 0, 0)
        .or_else(|| in_finder(r, c, 0, n - 5))
        .or_else(|| in_finder(r, c, n - 5, 0))
    {
        return v;
    }
    let quiet = (r == 5 && c <= 5)
        || (c == 5 && r <= 5)
        || (r == 5 && c >= n - 6)
        || (c == n - 6 && r <= 5)
        || (r == n - 6 && c <= 5)
        || (c == 5 && r >= n - 6);
    if quiet {
        return false;
    }
    let mut h = seed ^ ((r as u32).wrapping_mul(374761393)) ^ ((c as u32).wrapping_mul(668265263));
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    (h ^ (h >> 16)) & 1 == 1
}
