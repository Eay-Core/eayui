use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{ask, asked, flag, key, pick, put, set, toggle};
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Avatar, AvatarStatus, Badge, BadgeTone, Button, ButtonVariant,
    Checkbox, CheckboxState, ControlSize, FormField, InputOtp, PasswordInput, PhoneInput, QrCode,
    Separator, Status, StatusKind, TextInput, Toast, ToastTone, generate_strong_password, ui,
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
        // Another way to sign in starts without the message of the last one.
        if let Some(mode) = asked(arena, 2, 5, 3) {
            put(arena, 2, 0, mode);
            put(arena, 2, 4, 0);
        }
        let password = key(2, 6);
        if asked(arena, 2, 7, 1).is_some() {
            arena.forget_auto_state(password..password + 1);
            arena.auto_field(password, &generate_strong_password(), None);
            put(arena, 2, 2, 1);
        }
        let (password_text, _) = arena.auto_field(password, "Wgpu#120fps!Rust", None);
        let revealed = pick(arena, 2, 2, 2, 0) == 1;
        let country = pick(arena, 2, 3, 5, 0);
        let done = pick(arena, 2, 4, 5, 0);
        let message = match done {
            0 => None,
            2 => Some("Account provisioned — verification email dispatched to ada@eay.core."),
            3 => Some("2FA code 482-910 verified. Hardware session active for 30 days."),
            4 => Some("Connected with GitHub OAuth (@eay-core)."),
            _ => Some("Signed in as ada@eay.core via WebGPU Hardware Session."),
        };
        let preview_w = self.block_preview_width(arena, 2, max_w);
        let split = preview_w >= 720.0;

        let mode = pick(arena, 2, 0, 3, 0);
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
        let remember = if flag(arena, 2, 1, true) {
            CheckboxState::Checked
        } else {
            CheckboxState::Unchecked
        };

        let pw_field = ui!(arena, t =>
            PasswordInput(
                password_text.as_str(),
                label: "Password",
                field_id: password,
                revealed: revealed,
                on_toggle_reveal: set(2, 2, usize::from(!revealed)),
                on_generate: ask(2, 7, 0),
            )
        );

        let mode_body_raw = ui!(arena, t =>
            Column(
                w_full,
                gap: 12.0,
                children: [
                    Text(title, size: t.type_scale.heading, weight: SemiBold),
                    Text(subtitle, color: c.text_muted, size: t.type_scale.small),
                    match mode {
                        1 => {
                            FormField(
                                "Full Name",
                                TextInput("Ada Lovelace", placeholder: "Full name"),
                                required: true,
                            ),
                            FormField(
                                "Work Email",
                                TextInput("ada@eay.core", placeholder: "name@company.com"),
                                required: true,
                            ),
                            PhoneInput(
                                "81234567890",
                                country,
                                label: "Recovery Phone",
                                on_toggle_dropdown: set(2, 3, (country + 1) % 5),
                            ),
                            pw_field,
                        }
                        2 => Row(
                            wrap,
                            items_center,
                            gap: 14.0,
                            children: [
                                QrCode(
                                    "otpauth://totp/eayui:ada@eay.core?secret=JBSWY3DPEHPK3PXP",
                                    size: 116.0,
                                    rounded_modules: true,
                                    label: "Authenticator QR",
                                    caption: "Scan with 1Password / Authy",
                                ),
                                Column(
                                    grow: 1.0,
                                    gap: 8.0,
                                    children: [
                                        FormField(
                                            "Authenticator Code",
                                            InputOtp(
                                                "482910",
                                                6,
                                                separator_after: Some(3),
                                                size: ControlSize::Sm,
                                            ),
                                            description: "Enter the 6-digit code from your hardware passkey or TOTP app.",
                                        ),
                                    ],
                                ),
                            ],
                        ),
                        _ => {
                            FormField(
                                "Email",
                                TextInput("ada@eay.core", placeholder: "name@example.com"),
                                required: true,
                            ),
                            pw_field,
                        }
                    }
                ],
            )
        );
        let auth_toast = arena.collapsible_box(0xA074_5002, message.is_some(), |arena| {
            let msg = message.unwrap_or("Verified");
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
                            for (i, lbl) in ["Sign In", "Create Account", "2FA Verify"]
                                .into_iter()
                                .enumerate()
                            {
                                Button(
                                    lbl,
                                    variant: if mode == i {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Ghost
                                    },
                                    size: ControlSize::Sm,
                                    on_click: ask(2, 5, i),
                                )
                            }
                        ],
                    ),
                    AnimatedSwitcher(
                        0xA074_5001,
                        mode as u64,
                        mode_body_raw,
                        preset: AnimatePreset::SlideUp,
                        distance: 8.0,
                        motion: t.motion,
                    ),
                    Checkbox(
                        remember,
                        label: "Trust this device for 30 days",
                        size: ControlSize::Sm,
                        on_click: toggle(2, 1),
                    ),
                    Button(
                        submit_lbl,
                        variant: ButtonVariant::Primary,
                        full_width: true,
                        on_click: set(2, 4, mode + 1),
                    ),
                    Separator::horizontal(),
                    Button(
                        "Continue with GitHub",
                        variant: ButtonVariant::Outline,
                        full_width: true,
                        on_click: set(2, 4, 4),
                    ),
                    if let Some(tn) = auth_toast {
                        tn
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
                                                Avatar(
                                                    "Sofia Davis",
                                                    size: ControlSize::Sm,
                                                    status: AvatarStatus::Online,
                                                ),
                                                Column(
                                                    gap: 2.0,
                                                    children: [
                                                        Text(
                                                            "Sofia Davis",
                                                            size: t.type_scale.small,
                                                            weight: Medium,
                                                        ),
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
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }
}
