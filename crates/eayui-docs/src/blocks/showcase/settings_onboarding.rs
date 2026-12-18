//! Showcase app blocks: API key settings and onboarding checklist.

use super::{act_toggle, sc_bar_spring, sc_check_item, sc_switch_row};
use crate::DocsApp;
use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, ControlSize, IconKind};
use eayui_core::{NodeId, UiArena, div, text, text_medium, text_mono, text_semibold};

impl DocsApp {
    /// #54 `settings-api-keys` — API token management, key rotation & webhook toggles.
    pub(super) fn render_sc_settings_api_keys(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 54, max_w);
        let revealed = self.blocks.sc.is_on(54, 1);
        let webhooks_on = self.blocks.sc.is_on(54, 0);
        let ip_allow = self.blocks.sc.is_on(54, 2);

        let keys = [
            (
                "Production Publish Key",
                if revealed {
                    "eay_live_98f2a4c1d7e0b31a"
                } else {
                    "eay_live_••••••••••••b31a"
                },
                "Used 3m ago",
            ),
            (
                "CI Release Runner",
                if revealed {
                    "eay_ci_44b9e10f82c7a09d"
                } else {
                    "eay_ci_••••••••••••a09d"
                },
                "Used 2h ago",
            ),
        ];

        let key_rows: Vec<NodeId> = keys
            .iter()
            .map(|&(name, val, seen)| {
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(8.0)
                    .px(12.0)
                    .py(10.0)
                    .rounded(t.radius.md)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .children([
                        div()
                            .col()
                            .gap(2.0)
                            .children([
                                text_medium(arena, name, c.text, 12.5),
                                text_mono(arena, val, c.accent, 11.0),
                            ])
                            .build(arena),
                        text(arena, seen, c.text_muted, 11.0),
                    ])
                    .build(arena)
            })
            .collect();

        let body = div()
            .col()
            .w_full()
            .gap(14.0)
            .p(20.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .gap(8.0)
                    .children([
                        div()
                            .col()
                            .gap(2.0)
                            .children([
                                text_semibold(arena, "API Keys & Signing Secrets", c.text, 16.0),
                                text(arena, "Scoped bearer credentials for CI builds and telemetry ingestion.", c.text_muted, 11.5),
                            ])
                            .build(arena),
                        Button::new(if revealed { "Mask Tokens" } else { "Reveal Tokens" })
                            .variant(ButtonVariant::Outline)
                            .size(ControlSize::Sm)
                            .leading_icon(IconKind::KeyRound)
                            .on_click(act_toggle(54, 1))
                            .build(arena, t),
                    ])
                    .build(arena),
                div().col().w_full().gap(8.0).children(key_rows).build(arena),
                sc_switch_row(
                    arena,
                    t,
                    "Signed Webhook Delivery (HMAC-SHA256)",
                    "Attach X-Eay-Signature headers to every deployment event.",
                    webhooks_on,
                    act_toggle(54, 0),
                ),
                sc_switch_row(
                    arena,
                    t,
                    "Enforce Static IP Allowlist",
                    "Reject API requests outside configured corporate CIDR blocks.",
                    ip_allow,
                    act_toggle(54, 2),
                ),
            ])
            .build(arena);

        self.sc_wrap(
            arena,
            54,
            "settings-api-keys",
            "API Keys & Webhook Settings",
            order,
            preview_w,
            max_w,
            body,
        )
    }

    /// #55 `onboarding-checklist` — Interactive setup checklist with live completion progress bar.
    pub(super) fn render_sc_onboarding_checklist(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 55, max_w);

        const STEPS: [&str; 5] = [
            "Add eayui-components to Cargo.toml",
            "Initialize EayTheme dark/light tokens",
            "Mount AppShell with responsive Sidebar",
            "Enable Liquid Glass shader pass on overlays",
            "Compile release WASM bundle with wasm-pack",
        ];

        let done_count = (0..5u8).filter(|&b| self.blocks.sc.is_on(55, b)).count();
        let pct = done_count as f32 / STEPS.len() as f32;

        let items: Vec<NodeId> = STEPS
            .iter()
            .enumerate()
            .map(|(i, &lbl)| {
                sc_check_item(
                    arena,
                    t,
                    lbl,
                    self.blocks.sc.is_on(55, i as u8),
                    act_toggle(55, i as u8),
                )
            })
            .collect();

        let body = div()
            .col()
            .w_full()
            .gap(14.0)
            .p(20.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                div()
                    .row()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .children([
                        div()
                            .col()
                            .gap(2.0)
                            .children([
                                text_semibold(arena, "Workspace Quickstart Checklist", c.text, 16.0),
                                text(arena, "Click any step to mark progress — live completion updates automatically.", c.text_muted, 11.5),
                            ])
                            .build(arena),
                        Badge::new(format!("{done_count}/{} Complete", STEPS.len()))
                            .tone(if done_count == STEPS.len() { BadgeTone::Success } else { BadgeTone::Accent })
                            .build(arena, t),
                    ])
                    .build(arena),
                sc_bar_spring(arena, t, 0xA55_0001, 8.0, pct.max(0.04)),
                div().col().w_full().gap(6.0).children(items).build(arena),
            ])
            .build(arena);

        self.sc_wrap(
            arena,
            55,
            "onboarding-checklist",
            "Workspace Setup Checklist",
            order,
            preview_w,
            max_w,
            body,
        )
    }
}
