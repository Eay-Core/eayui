//! Application showcase blocks #51–#55:
//! - `Ai`:             `ai-prompt-studio` (#51)
//! - `Authentication`: `auth-magic-link` (#52)
//! - `Dashboard`:      `dashboard-monitoring` (#53)
//! - `Settings`:       `settings-api-keys` (#54)
//! - `Onboarding`:     `onboarding-checklist` (#55)

use super::{act_tab, act_toggle, is_on, sc_metric, sc_pill, tab};
use crate::DocsApp;
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon,
    IconKind, Switch, ui,
};
use eayui_core::{NodeId, UiArena};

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
        let model = tab(arena, 51) % 3;
        let streaming = is_on(arena, 51, 0);
        let ran = is_on(arena, 51, 1);

        let models = [
            (
                "Gemini 2.5 Pro",
                "128k ctx · 0.62s TTFT",
                "Generated 42 lines of eayui ui! macro code with 0 clippy warnings.",
            ),
            (
                "Gemini 2.5 Flash",
                "1M ctx · 0.18s TTFT",
                "Optimized 6 layout nodes into a single GPU-instanced row pass.",
            ),
            (
                "Local Qwen 32B",
                "32k ctx · On-Device",
                "Verified offline WGSL shader uniforms and zero-copy arena borrows.",
            ),
        ];
        let (m_name, m_meta, m_out) = models[model];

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
                            Row(
                                items_center,
                                gap: 8.0,
                                children: [
                                    Icon(IconKind::Sparkles, size: 16.0, color: c.accent),
                                    Text(m_name, color: c.text, size: 15.0, weight: SemiBold),
                                    Badge(m_meta, tone: BadgeTone::Neutral),
                                ],
                            ),
                            Row(
                                gap: 4.0,
                                children: [
                                    for (i, &lbl) in ["2.5 Pro", "2.5 Flash", "Local 32B"].iter().enumerate() {
                                        sc_pill(arena, t, lbl, model == i, act_tab(51, i))
                                    }
                                ],
                            ),
                        ],
                    ),
                    Column(
                        w_full,
                        gap: 6.0,
                        p: 14.0,
                        rounded: t.radius.md,
                        bg: c.surface,
                        border: (1.0, c.border),
                        children: [
                            Text("Prompt", color: c.text_muted, size: 11.0),
                            Text(
                                "Build a responsive Liquid Glass sidebar shell using EayTheme tokens and <= 600 LOC.",
                                color: c.text,
                                size: 11.5,
                                family: Mono,
                            ),
                        ],
                    ),
                    Switch(
                        "Stream Token Output",
                        streaming,
                        description: "Push delta frames straight to the GPU arena as tokens arrive.",
                        card: true,
                        full_width: true,
                        on_click: act_toggle(51, 0),
                    ),
                    Row(
                        wrap,
                        w_full,
                        justify_between,
                        items_center,
                        gap: 8.0,
                        children: [
                            Text(
                                if ran {
                                    "Tokens: 318 in / 412 out · Cost: $0.0014"
                                } else {
                                    "Ready · Temperature 0.2"
                                },
                                color: c.text_muted,
                                size: 11.0,
                                family: Mono,
                            ),
                            Button(
                                if ran { "Re-run Prompt" } else { "Run Prompt" },
                                variant: ButtonVariant::Primary,
                                size: ControlSize::Sm,
                                leading_icon: IconKind::Send,
                                on_click: act_toggle(51, 1),
                            ),
                        ],
                    ),
                    {
                        {
                            let out = ui!(arena, t =>
                                Column(
                                    w_full,
                                    gap: 4.0,
                                    p: 14.0,
                                    rounded: t.radius.md,
                                    bg: c.elevated,
                                    border: (1.0, c.border_strong),
                                    children: [
                                        Text(
                                            "Assistant Output",
                                            color: c.accent,
                                            size: 11.5,
                                            weight: SemiBold,
                                        ),
                                        Text(m_out, color: c.text, size: 12.5),
                                    ],
                                )
                            );
                            ui!(arena, t =>
                                AnimatedSwitcher(
                                    0xA51_0001,
                                    (model * 2 + usize::from(ran)) as u64,
                                    out,
                                    preset: AnimatePreset::SlideUp,
                                    distance: 8.0,
                                    motion: t.motion,
                                )
                            )
                        }
                    },
                ],
            )
        );

        self.sc_wrap(
            arena,
            51,
            "ai-prompt-studio",
            "AI Prompt & Model Studio",
            order,
            preview_w,
            max_w,
            body,
        )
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
        let method = tab(arena, 52) % 2;
        let sent = is_on(arena, 52, 1);

        let body = ui!(arena, t =>
            Column(
                w_full,
                items_center,
                p: 24.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                child: Column(
                    w_full,
                    max_w: 420.0,
                    gap: 14.0,
                    p: 24.0,
                    rounded: t.radius.lg,
                    bg: c.surface,
                    border: (1.0, c.border_strong),
                    children: [
                        Row(
                            items_center,
                            gap: 8.0,
                            children: [
                                Icon(
                                    if method == 0 { IconKind::Mail } else { IconKind::KeyRound },
                                    size: 18.0,
                                    color: c.accent,
                                ),
                                Text(
                                    "Passwordless Sign In",
                                    color: c.text,
                                    size: 17.0,
                                    weight: SemiBold,
                                ),
                            ],
                        ),
                        Row(
                            gap: 6.0,
                            children: [
                                sc_pill(arena, t, "Magic Link", method == 0, act_tab(52, 0)),
                                sc_pill(arena, t, "Hardware Passkey", method == 1, act_tab(52, 1)),
                            ],
                        ),
                        {
                            {
                                let method_view = if method == 0 {
                                    ui!(arena, t =>
                                        Column(
                                            w_full,
                                            gap: 6.0,
                                            children: [
                                                Text("Work Email", color: c.text_muted, size: 11.5),
                                                Row(
                                                    w_full,
                                                    px: 12.0,
                                                    py: 9.0,
                                                    rounded: t.radius.md,
                                                    bg: c.canvas,
                                                    border: (1.0, c.border),
                                                    child: Text(
                                                        "tamsin@spanbench.dev",
                                                        color: c.text,
                                                        size: 12.5,
                                                        weight: Medium,
                                                    ),
                                                ),
                                            ],
                                        )
                                    )
                                } else {
                                    ui!(arena, t =>
                                        Row(
                                            w_full,
                                            items_center,
                                            gap: 10.0,
                                            p: 12.0,
                                            rounded: t.radius.md,
                                            bg: c.canvas,
                                            border: (1.0, c.border),
                                            children: [
                                                Icon(
                                                    IconKind::ShieldCheck,
                                                    size: 18.0,
                                                    color: c.accent,
                                                ),
                                                Text(
                                                    "Touch ID / YubiKey ready for origin eayui.dev",
                                                    color: c.text_secondary,
                                                    size: 12.0,
                                                ),
                                            ],
                                        )
                                    )
                                };
                                ui!(arena, t =>
                                    AnimatedSwitcher(
                                        0xA52_0001,
                                        method as u64,
                                        method_view,
                                        preset: AnimatePreset::SlideUp,
                                        distance: 8.0,
                                        motion: t.motion,
                                    )
                                )
                            }
                        },
                        Button(
                            if sent {
                                if method == 0 {
                                    "Magic Link Sent — Resend"
                                } else {
                                    "Passkey Verified"
                                }
                            } else if method == 0 {
                                "Email One-Time Sign-In Link"
                            } else {
                                "Authenticate with Passkey"
                            },
                            variant: ButtonVariant::Primary,
                            size: ControlSize::Md,
                            full_width: true,
                            on_click: act_toggle(52, 1),
                        ),
                        {
                            {
                                let sent_opt =
                                    arena.collapsible_box(0xA52_0002, sent, |arena| ui!(arena, t =>
                                        Badge(
                                            "Session token issued · Expires in 15 min",
                                            tone: BadgeTone::Success,
                                        )
                                    ));
                                ui!(arena, t =>
                                    Column(
                                        gap: 6.0,
                                        children: [
                                            if let Some(n) = sent_opt {
                                                n
                                            }
                                            Text(
                                                "Zero passwords stored. Protected by FIDO2 / WebAuthn.",
                                                color: c.text_muted,
                                                size: 11.0,
                                            ),
                                        ],
                                    )
                                )
                            }
                        },
                    ],
                ),
            )
        );

        self.sc_wrap(
            arena,
            52,
            "auth-magic-link",
            "Magic Link & Passkey Auth",
            order,
            preview_w,
            max_w,
            body,
        )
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
        let region = tab(arena, 53) % 3;

        let region_stats = [
            ("us-east-1", "11.4 ms", "99.99%", "42.8k req/s"),
            ("eu-central-1", "14.2 ms", "99.98%", "31.2k req/s"),
            ("ap-southeast-1", "18.9 ms", "99.99%", "28.6k req/s"),
        ];
        let (r_name, p99, uptime, rps) = region_stats[region];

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
                            Row(
                                items_center,
                                gap: 8.0,
                                children: [
                                    Icon(IconKind::Activity, size: 16.0, color: c.accent),
                                    Text(
                                        format!("Cluster Health · {r_name}"),
                                        color: c.text,
                                        size: 15.5,
                                        weight: SemiBold,
                                    ),
                                ],
                            ),
                            Row(
                                gap: 4.0,
                                children: [
                                    for (i, &lbl) in ["US-East", "EU-Central", "AP-Southeast"].iter().enumerate() {
                                        sc_pill(arena, t, lbl, region == i, act_tab(53, i))
                                    }
                                ],
                            ),
                        ],
                    ),
                    {
                        {
                            let kpis = ui!(arena, t =>
                                Row(
                                    wrap,
                                    w_full,
                                    gap: 10.0,
                                    children: [
                                        sc_metric(arena, t, "P99 Latency", p99, "Within 25ms SLO"),
                                        sc_metric(
                                            arena,
                                            t,
                                            "30d Uptime",
                                            uptime,
                                            "0 Sev-1 incidents",
                                        ),
                                        sc_metric(arena, t, "Throughput", rps, "+9.2% peak load"),
                                    ],
                                )
                            );
                            ui!(arena, t =>
                                AnimatedSwitcher(
                                    0xA53_0001,
                                    region as u64,
                                    kpis,
                                    preset: AnimatePreset::Fade,
                                    motion: t.motion,
                                )
                            )
                        }
                    },
                    Column(
                        w_full,
                        gap: 6.0,
                        children: [
                            for &(svc, st, lat, tone) in [
                                ("Edge WASM CDN", "Healthy", "9 ms", BadgeTone::Success),
                                ("Auth Token Issuer", "Healthy", "14 ms", BadgeTone::Success),
                                (
                                    "Telemetry Ingest Queue",
                                    "Elevated",
                                    "41 ms",
                                    BadgeTone::Warning,
                                ),
                            ]
                            .iter() {
                                Row(
                                    w_full,
                                    items_center,
                                    justify_between,
                                    px: 12.0,
                                    py: 9.0,
                                    rounded: t.radius.md,
                                    bg: c.surface,
                                    border: (1.0, c.border),
                                    children: [
                                        Row(
                                            items_center,
                                            gap: 8.0,
                                            children: [
                                                Icon(
                                                    IconKind::Server,
                                                    size: 14.0,
                                                    color: c.text_secondary,
                                                ),
                                                Text(
                                                    svc,
                                                    color: c.text,
                                                    size: 12.5,
                                                    weight: Medium,
                                                ),
                                            ],
                                        ),
                                        Row(
                                            items_center,
                                            gap: 10.0,
                                            children: [
                                                Text(
                                                    lat,
                                                    color: c.text_muted,
                                                    size: 11.0,
                                                    family: Mono,
                                                ),
                                                Badge(st, tone: tone),
                                            ],
                                        ),
                                    ],
                                )
                            }
                        ],
                    ),
                ],
            )
        );

        self.sc_wrap(
            arena,
            53,
            "dashboard-monitoring",
            "Live Infrastructure Monitor",
            order,
            preview_w,
            max_w,
            body,
        )
    }
}
