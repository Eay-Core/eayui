use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Avatar, AvatarStatus, Badge, BadgeTone, Button, ButtonVariant,
    Checkbox, CheckboxState, ControlSize, FormField, InputOtp, PasswordInput, PhoneInput, QrCode,
    Separator, Status, StatusKind, TextInput, Toast, ToastTone, ui,
};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    /// Renders `login-04`: Split-screen Authentication & 2FA Suite supporting
    /// Sign In, Create Account, and 6-digit OTP verification with live feedback.
    pub(crate) fn render_block_login_04(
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

        let pw_field = PasswordInput::new(b.auth_pw.as_str())
            .label("Password")
            .revealed(b.auth_show_pw)
            .on_toggle_reveal(crate::Msg::Block(crate::BlockMsg::Explorer(
                crate::block_msg::ExplorerBlockMsg::BlocksAuthShowPw,
            )))
            .on_generate(crate::Msg::Block(crate::BlockMsg::Explorer(
                crate::block_msg::ExplorerBlockMsg::BlocksAuthGenPw,
            )))
            .build(arena, t);
        let phone_field = PhoneInput::new("81234567890", b.auth_phone_country)
            .label("Recovery Phone")
            .on_toggle_dropdown(crate::Msg::Block(crate::BlockMsg::Explorer(
                crate::block_msg::ExplorerBlockMsg::BlocksAuthPhoneCountry,
            )))
            .build(arena, t);
        let qr_2fa = QrCode::new("otpauth://totp/eayui:ada@eay.core?secret=JBSWY3DPEHPK3PXP")
            .size(116.0)
            .rounded_modules(true)
            .label("Authenticator QR")
            .caption("Scan with 1Password / Authy")
            .build(arena, t);

        let mode_body_raw = ui!(arena, t =>
            Column(
                w_full,
                gap: 12.0,
                children: [
                    Text(title, size: t.type_scale.heading, weight: SemiBold),
                    Text(subtitle, color: c.text_muted, size: t.type_scale.small),
                    match mode {
                        1 => {
                            FormField("Full Name", TextInput("Ada Lovelace", placeholder: "Full name"), required: true),
                            FormField("Work Email", TextInput("ada@eay.core", placeholder: "name@company.com"), required: true),
                            phone_field,
                            pw_field,
                        }
                        2 => {
                            Row(
                                wrap,
                                items_center,
                                gap: 14.0,
                                children: [
                                    qr_2fa,
                                    Column(
                                        grow: 1.0,
                                        gap: 8.0,
                                        children: [
                                            FormField(
                                                "Authenticator Code",
                                                InputOtp("482910", 6, separator_after: Some(3), size: ControlSize::Sm),
                                                description: "Enter the 6-digit code from your hardware passkey or TOTP app.",
                                            ),
                                        ],
                                    ),
                                ],
                            )
                        }
                        _ => {
                            FormField("Email", TextInput("ada@eay.core", placeholder: "name@example.com"), required: true),
                            pw_field,
                        }
                    }
                ],
            )
        );
        let mode_body = AnimatedSwitcher::new(0xA074_5001, mode as u64, mode_body_raw)
            .preset(AnimatePreset::SlideUp)
            .distance(8.0)
            .motion(t.motion)
            .build(arena);
        let auth_toast = arena.collapsible_box(0xA074_5002, b.auth_submitted.is_some(), |arena| {
            let msg = b.auth_submitted.unwrap_or("Verified");
            ui!(arena, t => Toast("Authentication", msg, tone: ToastTone::Success))
        });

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
                                    on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksAuthModeBase((i as u64) as usize)),
                                )
                            }
                        ],
                    ),
                    mode_body,
                    Checkbox(
                        remember,
                        label: "Trust this device for 30 days",
                        size: ControlSize::Sm,
                        on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksAuthRemember),
                    ),
                    Button(submit_lbl, variant: ButtonVariant::Primary, full_width: true, on_click: crate::Msg::Block(crate::BlockMsg::Explorer(crate::block_msg::ExplorerBlockMsg::BlocksAuthSubmit))),
                    Separator::horizontal(),
                    Button(
                        "Continue with GitHub",
                        variant: ButtonVariant::Outline,
                        full_width: true,
                        on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksAuthOauth),
                    ),
                    if let Some(tn) = auth_toast { tn }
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
