//! Application showcase blocks #51–#55:
//! - `Ai`:             `ai-prompt-studio` (#51)
//! - `Authentication`: `auth-magic-link` (#52)
//! - `Dashboard`:      `dashboard-monitoring` (#53)
//! - `Settings`:       `settings-api-keys` (#54)
//! - `Onboarding`:     `onboarding-checklist` (#55)

use super::{act_tab, act_toggle, sc_bar_spring, sc_check_item, sc_metric, sc_pill, sc_switch_row};
use crate::DocsApp;
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon,
    IconKind,
};
use eayui_core::{NodeId, UiArena, div, text, text_medium, text_mono, text_semibold};

impl DocsApp {
    /// #51 `ai-prompt-studio` — Model selector, system prompt tuning & live token telemetry.
    pub(super) fn render_sc_ai_prompt_studio(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 51, max_w);
        let model = self.blocks.sc.tab(51) % 3;
        let streaming = self.blocks.sc.is_on(51, 0);
        let ran = self.blocks.sc.is_on(51, 1);

        let models = [
            ("Gemini 2.5 Pro", "128k ctx · 0.62s TTFT", "Generated 42 lines of eayui ui! macro code with 0 clippy warnings."),
            ("Gemini 2.5 Flash", "1M ctx · 0.18s TTFT", "Optimized 6 layout nodes into a single GPU-instanced row pass."),
            ("Local Qwen 32B", "32k ctx · On-Device", "Verified offline WGSL shader uniforms and zero-copy arena borrows."),
        ];
        let (m_name, m_meta, m_out) = models[model];

        let pills: Vec<NodeId> = ["2.5 Pro", "2.5 Flash", "Local 32B"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| sc_pill(arena, t, lbl, model == i, act_tab(51, i)))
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
                            .row()
                            .items_center()
                            .gap(8.0)
                            .children([
                                Icon::new(IconKind::Sparkles).size(16.0).color(c.accent).build(arena, t),
                                text_semibold(arena, m_name, c.text, 15.0),
                                Badge::new(m_meta).tone(BadgeTone::Neutral).build(arena, t),
                            ])
                            .build(arena),
                        div().row().gap(4.0).children(pills).build(arena),
                    ])
                    .build(arena),
                div()
                    .col()
                    .w_full()
                    .gap(6.0)
                    .p(14.0)
                    .rounded(t.radius.md)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .children([
                        text(arena, "Prompt", c.text_muted, 11.0),
                        text_mono(
                            arena,
                            "Build a responsive Liquid Glass sidebar shell using EayTheme tokens and <= 600 LOC.",
                            c.text,
                            11.5,
                        ),
                    ])
                    .build(arena),
                sc_switch_row(
                    arena,
                    t,
                    "Stream Token Output",
                    "Push delta frames straight to the GPU arena as tokens arrive.",
                    streaming,
                    act_toggle(51, 0),
                ),
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .gap(8.0)
                    .children([
                        text_mono(
                            arena,
                            if ran { "Tokens: 318 in / 412 out · Cost: $0.0014" } else { "Ready · Temperature 0.2" },
                            c.text_muted,
                            11.0,
                        ),
                        Button::new(if ran { "Re-run Prompt" } else { "Run Prompt" })
                            .variant(ButtonVariant::Primary)
                            .size(ControlSize::Sm)
                            .leading_icon(IconKind::Send)
                            .on_click(act_toggle(51, 1))
                            .build(arena, t),
                    ])
                    .build(arena),
                {
                    let out = div()
                        .col()
                        .w_full()
                        .gap(4.0)
                        .p(14.0)
                        .rounded(t.radius.md)
                        .bg(c.elevated)
                        .border(1.0, c.border_strong)
                        .children([
                            text_semibold(arena, "Assistant Output", c.accent, 11.5),
                            text(arena, m_out, c.text, 12.5),
                        ])
                        .build(arena);
                    AnimatedSwitcher::new(0xA51_0001, (model * 2 + usize::from(ran)) as u64, out)
                        .preset(AnimatePreset::SlideUp)
                        .distance(8.0)
                        .motion(t.motion)
                        .build(arena)
                },
            ])
            .build(arena);

        self.sc_wrap(arena, 51, "ai-prompt-studio", "AI Prompt & Model Studio", order, preview_w, max_w, body)
    }

    /// #52 `auth-magic-link` — Passwordless magic-link & WebAuthn passkey sign-in card.
    pub(super) fn render_sc_auth_magic_link(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 52, max_w);
        let method = self.blocks.sc.tab(52) % 2;
        let sent = self.blocks.sc.is_on(52, 1);

        let card = div()
            .col()
            .w_full()
            .max_w(420.0)
            .gap(14.0)
            .p(24.0)
            .rounded(t.radius.lg)
            .bg(c.surface)
            .border(1.0, c.border_strong)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children([
                        Icon::new(if method == 0 { IconKind::Mail } else { IconKind::KeyRound })
                            .size(18.0)
                            .color(c.accent)
                            .build(arena, t),
                        text_semibold(arena, "Passwordless Sign In", c.text, 17.0),
                    ])
                    .build(arena),
                div()
                    .row()
                    .gap(6.0)
                    .children([
                        sc_pill(arena, t, "Magic Link", method == 0, act_tab(52, 0)),
                        sc_pill(arena, t, "Hardware Passkey", method == 1, act_tab(52, 1)),
                    ])
                    .build(arena),
                {
                    let method_view = if method == 0 {
                        div()
                            .col()
                            .w_full()
                            .gap(6.0)
                            .children([
                                text(arena, "Work Email", c.text_muted, 11.5),
                                div()
                                    .row()
                                    .w_full()
                                    .px(12.0)
                                    .py(9.0)
                                    .rounded(t.radius.md)
                                    .bg(c.canvas)
                                    .border(1.0, c.border)
                                    .child(text_medium(arena, "tamsin@spanbench.dev", c.text, 12.5))
                                    .build(arena),
                            ])
                            .build(arena)
                    } else {
                        div()
                            .row()
                            .w_full()
                            .items_center()
                            .gap(10.0)
                            .p(12.0)
                            .rounded(t.radius.md)
                            .bg(c.canvas)
                            .border(1.0, c.border)
                            .children([
                                Icon::new(IconKind::ShieldCheck).size(18.0).color(c.accent).build(arena, t),
                                text(arena, "Touch ID / YubiKey ready for origin eayui.dev", c.text_secondary, 12.0),
                            ])
                            .build(arena)
                    };
                    AnimatedSwitcher::new(0xA52_0001, method as u64, method_view)
                        .preset(AnimatePreset::SlideUp)
                        .distance(8.0)
                        .motion(t.motion)
                        .build(arena)
                },
                Button::new(if sent {
                    if method == 0 { "Magic Link Sent — Resend" } else { "Passkey Verified" }
                } else if method == 0 {
                    "Email One-Time Sign-In Link"
                } else {
                    "Authenticate with Passkey"
                })
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Md)
                .full_width(true)
                .on_click(act_toggle(52, 1))
                .build(arena, t),
                {
                    let sent_opt = arena.collapsible_box(0xA52_0002, sent, |arena| {
                        Badge::new("Session token issued · Expires in 15 min")
                            .tone(BadgeTone::Success)
                            .build(arena, t)
                    });
                    let mut col = div().col().gap(6.0);
                    if let Some(n) = sent_opt {
                        col = col.child(n);
                    }
                    col.child(text(arena, "Zero passwords stored. Protected by FIDO2 / WebAuthn.", c.text_muted, 11.0))
                        .build(arena)
                },
            ])
            .build(arena);

        let body = div()
            .col()
            .w_full()
            .items_center()
            .p(24.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .child(card)
            .build(arena);

        self.sc_wrap(arena, 52, "auth-magic-link", "Magic Link & Passkey Auth", order, preview_w, max_w, body)
    }

    /// #53 `dashboard-monitoring` — Multi-region infrastructure latency & incident health monitor.
    pub(super) fn render_sc_dashboard_monitoring(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 53, max_w);
        let region = self.blocks.sc.tab(53) % 3;

        let region_stats = [
            ("us-east-1", "11.4 ms", "99.99%", "42.8k req/s"),
            ("eu-central-1", "14.2 ms", "99.98%", "31.2k req/s"),
            ("ap-southeast-1", "18.9 ms", "99.99%", "28.6k req/s"),
        ];
        let (r_name, p99, uptime, rps) = region_stats[region];

        let pills: Vec<NodeId> = ["US-East", "EU-Central", "AP-Southeast"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| sc_pill(arena, t, lbl, region == i, act_tab(53, i)))
            .collect();

        let services: Vec<NodeId> = [
            ("Edge WASM CDN", "Healthy", "9 ms", BadgeTone::Success),
            ("Auth Token Issuer", "Healthy", "14 ms", BadgeTone::Success),
            ("Telemetry Ingest Queue", "Elevated", "41 ms", BadgeTone::Warning),
        ]
        .iter()
        .map(|&(svc, st, lat, tone)| {
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .px(12.0)
                .py(9.0)
                .rounded(t.radius.md)
                .bg(c.surface)
                .border(1.0, c.border)
                .children([
                    div()
                        .row()
                        .items_center()
                        .gap(8.0)
                        .children([
                            Icon::new(IconKind::Server).size(14.0).color(c.text_secondary).build(arena, t),
                            text_medium(arena, svc, c.text, 12.5),
                        ])
                        .build(arena),
                    div()
                        .row()
                        .items_center()
                        .gap(10.0)
                        .children([
                            text_mono(arena, lat, c.text_muted, 11.0),
                            Badge::new(st).tone(tone).build(arena, t),
                        ])
                        .build(arena),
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
                            .row()
                            .items_center()
                            .gap(8.0)
                            .children([
                                Icon::new(IconKind::Activity).size(16.0).color(c.accent).build(arena, t),
                                text_semibold(arena, &format!("Cluster Health · {r_name}"), c.text, 15.5),
                            ])
                            .build(arena),
                        div().row().gap(4.0).children(pills).build(arena),
                    ])
                    .build(arena),
                {
                    let kpis = div()
                        .row()
                        .wrap()
                        .w_full()
                        .gap(10.0)
                        .children([
                            sc_metric(arena, t, "P99 Latency", p99, "Within 25ms SLO"),
                            sc_metric(arena, t, "30d Uptime", uptime, "0 Sev-1 incidents"),
                            sc_metric(arena, t, "Throughput", rps, "+9.2% peak load"),
                        ])
                        .build(arena);
                    AnimatedSwitcher::new(0xA53_0001, region as u64, kpis)
                        .preset(AnimatePreset::Fade)
                        .motion(t.motion)
                        .build(arena)
                },
                div().col().w_full().gap(6.0).children(services).build(arena),
            ])
            .build(arena);

        self.sc_wrap(arena, 53, "dashboard-monitoring", "Live Infrastructure Monitor", order, preview_w, max_w, body)
    }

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
            ("Production Publish Key", if revealed { "eay_live_98f2a4c1d7e0b31a" } else { "eay_live_••••••••••••b31a" }, "Used 3m ago"),
            ("CI Release Runner", if revealed { "eay_ci_44b9e10f82c7a09d" } else { "eay_ci_••••••••••••a09d" }, "Used 2h ago"),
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

        self.sc_wrap(arena, 54, "settings-api-keys", "API Keys & Webhook Settings", order, preview_w, max_w, body)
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
                sc_check_item(arena, t, lbl, self.blocks.sc.is_on(55, i as u8), act_toggle(55, i as u8))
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
                        Badge::new(&format!("{done_count}/{} Complete", STEPS.len()))
                            .tone(if done_count == STEPS.len() { BadgeTone::Success } else { BadgeTone::Accent })
                            .build(arena, t),
                    ])
                    .build(arena),
                sc_bar_spring(arena, t, 0xA55_0001, 8.0, pct.max(0.04)),
                div().col().w_full().gap(6.0).children(items).build(arena),
            ])
            .build(arena);

        self.sc_wrap(arena, 55, "onboarding-checklist", "Workspace Setup Checklist", order, preview_w, max_w, body)
    }
}
