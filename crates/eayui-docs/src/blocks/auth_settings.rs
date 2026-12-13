use super::chrome::BlockMeta;
use super::state::*;
use crate::DocsApp;
use eayui_components::{
    Avatar, AvatarStatus, Badge, BadgeTone, Button, ButtonVariant, Checkbox, CheckboxState,
    ControlSize, FormField, IconKind, InputOtp, Separator, Status, StatusKind, TextInput, Toast,
    ToastTone, ui,
};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    /// Renders `login-04`: Split-screen Authentication & 2FA Suite supporting
    /// Sign In, Create Account, and 6-digit OTP verification with live feedback.
    pub(super) fn render_block_login_04(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let b = &self.blocks;
        let preview_w = self.block_preview_width(arena, 2, max_w);
        let split = preview_w >= 720.0;

        let mode = b.auth_mode;
        let (title, subtitle, submit_lbl) = match mode {
            1 => (
                "Create your EAY account",
                "Start shipping native desktop and WASM interfaces in minutes.",
                "Create Workspace Account",
            ),
            2 => (
                "Two-factor verification",
                "Confirm your hardware token to unlock encrypted workspace settings.",
                "Verify & Continue",
            ),
            _ => (
                "Welcome back",
                "Sign in to your native GPU workspace with email or OAuth.",
                "Sign In to Workspace",
            ),
        };
        let remember = if b.auth_remember {
            CheckboxState::Checked
        } else {
            CheckboxState::Unchecked
        };

        let left_panel = ui!(arena, t =>
            Column(
                grow: 1.0,
                basis_0,
                gap: 12.0,
                p: 24.0,
                bg: c.surface,
                children: [
                    Row(
                        wrap,
                        gap: 4.0,
                        p: 3.0,
                        bg: c.elevated,
                        border: (1.0, c.border),
                        rounded: t.radius.md,
                        children: [
                            for (i, lbl) in ["Sign In", "Create Account", "2FA Verify"].into_iter().enumerate() {
                                Button(
                                    lbl,
                                    variant: if mode == i { ButtonVariant::Primary } else { ButtonVariant::Ghost },
                                    size: ControlSize::Sm,
                                    on_click: ACT_BLOCKS_AUTH_MODE_BASE + i as u64,
                                )
                            }
                        ],
                    ),
                    Text(title, size: t.type_scale.heading, weight: SemiBold),
                    Text(subtitle, color: c.text_muted, size: t.type_scale.small),
                    match mode {
                        1 => {
                            FormField("Full Name", TextInput("Ada Lovelace", placeholder: "Full name"), required: true),
                            FormField("Work Email", TextInput("ada@eay.core", placeholder: "name@company.com"), required: true),
                            FormField(
                                "Password",
                                TextInput(
                                    "wgpu-120fps!",
                                    placeholder: "Create password",
                                    password: !b.auth_show_pw,
                                ),
                                required: true,
                            ),
                        }
                        2 => {
                            FormField(
                                "Authenticator Code",
                                InputOtp("482910", 6, separator_after: Some(3), size: ControlSize::Sm),
                                description: "Enter the 6-digit code from your hardware passkey or TOTP app.",
                            )
                        }
                        _ => {
                            FormField("Email", TextInput("ada@eay.core", placeholder: "name@example.com"), required: true),
                            FormField(
                                "Password",
                                Row(
                                    w_full,
                                    items_center,
                                    gap: 6.0,
                                    children: [
                                        Container(
                                            grow: 1.0,
                                            child: TextInput(
                                                "rust-sdf-2026",
                                                placeholder: "Password",
                                                password: !b.auth_show_pw,
                                            ),
                                        ),
                                        Button(
                                            if b.auth_show_pw { "Hide" } else { "Show" },
                                            leading_icon: if b.auth_show_pw { IconKind::EyeOff } else { IconKind::Eye },
                                            variant: ButtonVariant::Ghost,
                                            size: ControlSize::Sm,
                                            on_click: ACT_BLOCKS_AUTH_SHOW_PW,
                                        ),
                                    ],
                                ),
                                required: true,
                            ),
                        }
                    }
                    Checkbox(
                        remember,
                        label: "Trust this device for 30 days",
                        size: ControlSize::Sm,
                        on_click: ACT_BLOCKS_AUTH_REMEMBER,
                    ),
                    Button(submit_lbl, variant: ButtonVariant::Primary, full_width: true, on_click: ACT_BLOCKS_AUTH_SUBMIT),
                    Separator::horizontal(),
                    Button(
                        "Continue with GitHub",
                        variant: ButtonVariant::Outline,
                        full_width: true,
                        on_click: ACT_BLOCKS_AUTH_OAUTH,
                    ),
                    if let Some(msg) = b.auth_submitted {
                        Toast("Authentication", msg, tone: ToastTone::Success)
                    }
                ],
            )
        );

        let preview = ui!(arena, t =>
            if split {
                Row(
                    w_full,
                    border: (1.0, c.border),
                    rounded: t.radius.lg,
                    clip,
                    children: [
                        left_panel,
                        Column(
                            grow: 1.0,
                            basis_0,
                            justify_between,
                            gap: 18.0,
                            p: 24.0,
                            bg: c.elevated,
                            border: (1.0, c.border),
                            children: [
                                Row(
                                    items_center,
                                    justify_between,
                                    children: [
                                        Badge("eayui Cloud", tone: BadgeTone::Accent),
                                        Status("SOC2 Type II", StatusKind::Online),
                                    ],
                                ),
                                Column(
                                    gap: 10.0,
                                    children: [
                                        Text(
                                            "“Moving our desktop and browser tooling to eayui cut cold-start time by 92% with zero CSS drift.”",
                                            size: 16.0,
                                            weight: Bold,
                                        ),
                                        Row(
                                            items_center,
                                            gap: 10.0,
                                            children: [
                                                Avatar("Sofia Davis", size: ControlSize::Sm, status: AvatarStatus::Online),
                                                Column(
                                                    gap: 2.0,
                                                    children: [
                                                        Text("Sofia Davis", size: t.type_scale.small, weight: Medium),
                                                        Text(
                                                            "Principal Systems Engineer • Meridian Labs",
                                                            color: c.text_muted,
                                                            size: t.type_scale.caption,
                                                        ),
                                                    ],
                                                ),
                                            ],
                                        ),
                                    ],
                                ),
                                Row(
                                    wrap,
                                    gap: 8.0,
                                    children: [
                                        for tag in ["Passkeys Ready", "Zero JS Auth", "120 FPS SDF"] {
                                            Badge(tag, tone: BadgeTone::Neutral)
                                        }
                                    ],
                                ),
                            ],
                        ),
                    ],
                )
            } else {
                Column(
                    w_full,
                    border: (1.0, c.border),
                    rounded: t.radius.lg,
                    clip,
                    child: left_panel,
                )
            }
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 2,
                slug: "login-04",
                title: "Split-Screen Auth & 2FA Suite",
                description: "Interactive Sign In, Sign Up, and 6-digit OTP verification inside a responsive split-card layout with live validation feedback.",
                code: "let auth_split = div().row().w_full().border(1.0, c.border).rounded(t.radius.lg).clip()\n    .children([auth_form_panel, testimonial_panel])\n    .build(arena);",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }
}
