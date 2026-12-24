//! Showcase app blocks: API key settings and onboarding checklist.

use super::{act_toggle, is_on, sc_bar_spring, sc_check_item};
use crate::DocsApp;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, IconKind, Switch, ui,
};
use eayui_core::{NodeId, UiArena};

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
        let revealed = is_on(arena, 54, 1);
        let webhooks_on = is_on(arena, 54, 0);
        let ip_allow = is_on(arena, 54, 2);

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

        let body = ui!(arena, t =>
            Column(
                w_full,
                gap: 14.0,
                p: 20.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    Row(
                        wrap,
                        w_full,
                        justify_between,
                        items_center,
                        gap: 8.0,
                        children: [
                            Column(
                                gap: 2.0,
                                children: [
                                    Text(
                                        "API Keys & Signing Secrets",
                                        color: c.text,
                                        size: 16.0,
                                        weight: SemiBold,
                                    ),
                                    Text(
                                        "Scoped bearer credentials for CI builds and telemetry ingestion.",
                                        color: c.text_muted,
                                        size: 11.5,
                                    ),
                                ],
                            ),
                            Button(
                                if revealed { "Mask Tokens" } else { "Reveal Tokens" },
                                variant: ButtonVariant::Outline,
                                size: ControlSize::Sm,
                                leading_icon: IconKind::KeyRound,
                                on_click: act_toggle(54, 1),
                            ),
                        ],
                    ),
                    Column(
                        w_full,
                        gap: 8.0,
                        children: [
                            for &(name, val, seen) in keys.iter() {
                                Row(
                                    wrap,
                                    w_full,
                                    items_center,
                                    justify_between,
                                    gap: 8.0,
                                    px: 12.0,
                                    py: 10.0,
                                    rounded: t.radius.md,
                                    bg: c.surface,
                                    border: (1.0, c.border),
                                    children: [
                                        Column(
                                            gap: 2.0,
                                            children: [
                                                Text(
                                                    name,
                                                    color: c.text,
                                                    size: 12.5,
                                                    weight: Medium,
                                                ),
                                                Text(
                                                    val,
                                                    color: c.accent,
                                                    size: 11.0,
                                                    family: Mono,
                                                ),
                                            ],
                                        ),
                                        Text(seen, color: c.text_muted, size: 11.0),
                                    ],
                                )
                            }
                        ],
                    ),
                    Switch(
                        "Signed Webhook Delivery (HMAC-SHA256)",
                        webhooks_on,
                        description: "Attach X-Eay-Signature headers to every deployment event.",
                        card: true,
                        full_width: true,
                        on_click: act_toggle(54, 0),
                    ),
                    Switch(
                        "Enforce Static IP Allowlist",
                        ip_allow,
                        description: "Reject API requests outside configured corporate CIDR blocks.",
                        card: true,
                        full_width: true,
                        on_click: act_toggle(54, 2),
                    ),
                ],
            )
        );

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

        let done_count = (0..5u8).filter(|&b| is_on(arena, 55, b)).count();
        let pct = done_count as f32 / STEPS.len() as f32;

        let body = ui!(arena, t =>
            Column(
                w_full,
                gap: 14.0,
                p: 20.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    Row(
                        w_full,
                        justify_between,
                        items_center,
                        children: [
                            Column(
                                gap: 2.0,
                                children: [
                                    Text(
                                        "Workspace Quickstart Checklist",
                                        color: c.text,
                                        size: 16.0,
                                        weight: SemiBold,
                                    ),
                                    Text(
                                        "Click any step to mark progress — live completion updates automatically.",
                                        color: c.text_muted,
                                        size: 11.5,
                                    ),
                                ],
                            ),
                            Badge(
                                format!("{done_count}/{} Complete", STEPS.len()),
                                tone: if done_count == STEPS.len() {
                                    BadgeTone::Success
                                } else {
                                    BadgeTone::Accent
                                },
                            ),
                        ],
                    ),
                    sc_bar_spring(arena, t, 0xA55_0001, 8.0, pct.max(0.04)),
                    Column(
                        w_full,
                        gap: 6.0,
                        children: [
                            for (i, &lbl) in STEPS.iter().enumerate() {
                                let done = is_on(arena, 55, i as u8);
                                sc_check_item(arena, t, lbl, done, act_toggle(55, i as u8))
                            }
                        ],
                    ),
                ],
            )
        );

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
