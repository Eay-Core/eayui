//! Home Bento Row 4: Motion Lab, Notification stack (animated dismiss), and
//! Pricing (tweened price + presence badge + keyed switcher).

use crate::DocsApp;
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, Button, ButtonSize, ButtonVariant, Easing,
    Icon, IconKind, Presence, Spring,
};
use eayui_core::{
    ActionId, NodeId, Rgba, UiArena, div, text, text_bold, text_medium, text_mono, text_semibold,
};

const KEY: u64 = 0x484F_4D4F_0000_0000;
const LAB_TRACK_W: f32 = 168.0;
const LAB_DOT: f32 = 12.0;

impl DocsApp {
    pub(super) fn home_card_header(
        &self,
        arena: &mut UiArena,
        title: &str,
        right: NodeId,
    ) -> NodeId {
        let title = text_semibold(arena, title, self.theme.colors.text, 14.0);
        div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .children([title, right])
            .build(arena)
    }

    /// Row 4 Left: continuously replaying easing & spring tracks, linking to `/motion`.
    pub(super) fn render_home_motion_lab_card(&self, arena: &mut UiArena, tint: Rgba) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let open = Button::new("Open docs")
            .leading_icon(IconKind::ArrowRight)
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Xs)
            .on_click(crate::Msg::Nav(crate::Nav::Motion))
            .build(arena, t);
        let hdr = self.home_card_header(arena, "Motion Lab", open);

        // Ping-pong: travel for 70% of each half-cycle, then hold at the end.
        let phase = arena.loop_phase(2.8);
        let forward = phase < 0.5;
        let local = ((phase % 0.5) * 2.0 / 0.7).min(1.0);
        let spring_x =
            arena.animate_spring_with(KEY ^ 1, if forward { 1.0 } else { 0.0 }, Spring::BOUNCY);
        let rows = [
            ("EaseOut", Some(Easing::EaseOut)),
            ("EaseOutBack", Some(Easing::EaseOutBack)),
            ("EaseOutBounce", Some(Easing::EaseOutBounce)),
            ("Spring::BOUNCY", None),
        ];
        let mut nodes = vec![hdr];
        for (label, easing) in rows {
            let v = match easing {
                Some(e) if forward => e.apply(local),
                Some(e) => 1.0 - e.apply(local),
                None => spring_x,
            };
            let lbl = text_mono(arena, label, c.text_muted, 10.5);
            let lbl = div().w(104.0).shrink_0().child(lbl).build(arena);
            let rail = div()
                .absolute()
                .inset(Some(LAB_DOT * 0.5 - 1.0), None, None, Some(0.0))
                .w(LAB_TRACK_W)
                .h(2.0)
                .rounded(1.0)
                .bg(c.border)
                .build(arena);
            let dot = div()
                .absolute()
                .inset(Some(0.0), None, None, Some(v * (LAB_TRACK_W - LAB_DOT)))
                .w(LAB_DOT)
                .h(LAB_DOT)
                .rounded(LAB_DOT * 0.5)
                .bg(tint)
                .build(arena);
            let track = div()
                .w(LAB_TRACK_W)
                .h(LAB_DOT)
                .shrink_0()
                .children([rail, dot])
                .build(arena);
            nodes.push(
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(10.0)
                    .py(3.0)
                    .children([lbl, track])
                    .build(arena),
            );
        }
        nodes.push(text(
            arena,
            "Easing curves, springs, presence and loops — evaluated per frame on the GPU arena.",
            c.text_muted,
            11.5,
        ));
        self.studio_card(arena, tint, false, nodes)
    }

    /// Row 4 Center: notification stack whose rows slide out and collapse on dismiss.
    pub(super) fn render_home_notifications_card(&self, arena: &mut UiArena, tint: Rgba) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let h = &self.home;
        let unread = h.notif_visible.iter().filter(|v| **v).count();
        let restore = Button::new("Restore")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Xs)
            .on_click(crate::Msg::from(
                crate::page_msg::HomePageMsg::HomeNotifRestore,
            ))
            .build(arena, t);
        let count = text_mono(arena, format!("{unread} new"), c.text_muted, 11.0);
        let right = div()
            .row()
            .items_center()
            .gap(6.0)
            .children([count, restore])
            .build(arena);
        let hdr = self.home_card_header(arena, "Notifications", right);

        let items = [
            (
                IconKind::Check,
                c.success,
                "Build #2041 passed",
                "WASM bundle · 10.6 MB · 2m ago",
            ),
            (
                IconKind::AlertTriangle,
                c.warning,
                "Frame budget spike",
                "14.2 ms on Safari · 6m ago",
            ),
            (
                IconKind::Sparkles,
                tint,
                "Motion API shipped",
                "Tweens, springs & presence · 12m ago",
            ),
        ];
        let mut nodes = vec![hdr];
        for (i, (kind, col, title, meta)) in items.into_iter().enumerate() {
            let key = KEY ^ 0x100 ^ i as u64;
            let visible = h.notif_visible[i];
            let row = arena.collapsible_box(key, visible, |a| {
                let p = a.animate_spring(key, if visible { 1.0 } else { 0.0 });
                let icon = Icon::new(kind).size(13.0).color(col).build(a, t);
                let badge = div()
                    .row()
                    .w(28.0)
                    .h(28.0)
                    .shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(t.radius.full)
                    .bg(col.with_alpha(0.14))
                    .child(icon)
                    .build(a);
                let copy = div()
                    .col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(1.0)
                    .children([
                        text_medium(a, title, c.text, 12.5),
                        text(a, meta, c.text_muted, 11.0),
                    ])
                    .build(a);
                let close_icon = Icon::new(IconKind::Close)
                    .size(11.0)
                    .color(c.text_muted)
                    .build(a, t);
                let close = div()
                    .row()
                    .w(24.0)
                    .h(24.0)
                    .shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(t.radius.sm)
                    .hover_bg(c.hover)
                    .on_click(crate::Msg::from(
                        crate::page_msg::HomePageMsg::HomeNotifDismissBase(
                            (i as ActionId) as usize,
                        ),
                    ))
                    .child(close_icon)
                    .build(a);
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(10.0)
                    .px(8.0)
                    .py(8.0)
                    .rounded(t.radius.md)
                    .border(1.0, c.border)
                    .bg(c.canvas.with_alpha(0.55))
                    .translate((1.0 - p) * 36.0, 0.0)
                    .children([badge, copy, close])
                    .build(a)
            });
            if let Some(row) = row {
                nodes.push(div().col().w_full().pb(6.0).child(row).build(arena));
            }
        }
        if let Some(empty) = Presence::new(KEY ^ 0x1FF, unread == 0)
            .preset(AnimatePreset::Scale)
            .w_full(true)
            .build(arena, |a| {
                let check = Icon::new(IconKind::Check)
                    .size(16.0)
                    .color(c.success)
                    .build(a, t);
                div()
                    .col()
                    .w_full()
                    .items_center()
                    .gap(6.0)
                    .py(18.0)
                    .children([check, text(a, "You're all caught up", c.text_muted, 12.0)])
                    .build(a)
            })
        {
            nodes.push(empty);
        }
        self.studio_card(arena, tint, false, nodes)
    }

    /// Row 4 Right: billing toggle with a tweened price counter and presence badge.
    pub(super) fn render_home_pricing_card(&self, arena: &mut UiArena, tint: Rgba) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let yearly = self.home.billing_yearly;
        let segs: Vec<NodeId> = ["Monthly", "Yearly"]
            .into_iter()
            .enumerate()
            .map(|(i, lbl)| {
                Button::new(lbl)
                    .variant(if yearly == (i == 1) {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ButtonSize::Xs)
                    .on_click(crate::Msg::from(
                        crate::page_msg::HomePageMsg::HomeBillingBase((i as ActionId) as usize),
                    ))
                    .build(arena, t)
            })
            .collect();
        let seg = div()
            .row()
            .items_center()
            .gap(2.0)
            .p(2.0)
            .bg(c.canvas.with_alpha(0.65))
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children(segs)
            .build(arena);
        let hdr = self.home_card_header(arena, "Pro Studio", seg);

        let price = arena.animate_tween(
            KEY ^ 0x200,
            if yearly { 19.0 } else { 24.0 },
            0.45,
            Easing::EaseInOut,
        );
        let amount = text_bold(arena, format!("${:.0}", price), c.text, 32.0);
        let per = text(arena, "/ seat / mo", c.text_muted, 12.0);
        let mut price_row = vec![amount, per];
        if let Some(save) = Presence::new(KEY ^ 0x201, yearly)
            .preset(AnimatePreset::Pop)
            .spring(Spring::BOUNCY)
            .build(arena, |a| {
                Badge::new("Save 20%").tone(BadgeTone::Success).build(a, t)
            })
        {
            price_row.push(save);
        }
        let price_row = div()
            .row()
            .w_full()
            .items_center()
            .gap(8.0)
            .children(price_row)
            .build(arena);
        let billed = text(
            arena,
            if yearly {
                "Billed $228 yearly · 2 months free"
            } else {
                "Billed monthly · cancel anytime"
            },
            c.text_secondary,
            12.0,
        );
        let billed = AnimatedSwitcher::new(KEY ^ 0x202, u64::from(yearly), billed)
            .preset(AnimatePreset::SlideUp)
            .distance(8.0)
            .duration_ms(240)
            .build(arena);

        let features = [
            &format!("All {} GPU components", crate::catalog::COMPONENTS.len()),
            "Motion, charts & 13 blocks",
            "Native + WebAssembly builds",
            "Priority shader support",
        ];
        let mut list = Vec::with_capacity(features.len());
        for f in features {
            let check = Icon::new(IconKind::Check)
                .size(12.0)
                .color(tint)
                .build(arena, t);
            list.push(
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children([check, text(arena, f, c.text, 12.0)])
                    .build(arena),
            );
        }
        let list = div().col().w_full().gap(7.0).children(list).build(arena);
        let cta = Button::new("Start 14-day trial")
            .variant(ButtonVariant::Primary)
            .size(ButtonSize::Sm)
            .build(arena, t);
        self.studio_card(arena, tint, false, vec![hdr, price_row, billed, list, cta])
    }
}
