use super::chrome::BlockMeta;
use super::state::*;
use crate::DocsApp;
use eayui_components::{
    Avatar, AvatarStatus, Badge, BadgeTone, Button, ButtonVariant, Checkbox, CheckboxState,
    ControlSize, FormField, IconKind, InputOtp, Separator, Status, StatusKind, TextInput, Toast,
    ToastTone,
};
use eayui_core::{NodeId, UiArena, div, text, text_bold, text_medium, text_semibold};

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

        let mode_tabs: Vec<NodeId> = ["Sign In", "Create Account", "2FA Verify"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| {
                Button::new(lbl)
                    .variant(if b.auth_mode == i {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ControlSize::Sm)
                    .on_click(ACT_BLOCKS_AUTH_MODE_BASE + i as u64)
                    .build(arena, t)
            })
            .collect();

        let mode_bar = div()
            .row()
            .wrap()
            .gap(4.0)
            .p(3.0)
            .bg(c.elevated)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children(mode_tabs)
            .build(arena);

        let mut form_fields: Vec<NodeId> = Vec::new();
        match b.auth_mode {
            1 => {
                let name_in = TextInput::new("Ada Lovelace")
                    .placeholder("Full name")
                    .build(arena, t);
                let email_in = TextInput::new("ada@eay.core")
                    .placeholder("name@company.com")
                    .build(arena, t);
                let pw_in = TextInput::new(if b.auth_show_pw {
                    "wgpu-120fps!"
                } else {
                    "••••••••••••"
                })
                .placeholder("Create password")
                .build(arena, t);
                form_fields.push(
                    FormField::new("Full Name", name_in)
                        .required(true)
                        .build(arena, t),
                );
                form_fields.push(
                    FormField::new("Work Email", email_in)
                        .required(true)
                        .build(arena, t),
                );
                form_fields.push(
                    FormField::new("Password", pw_in)
                        .required(true)
                        .build(arena, t),
                );
            }
            2 => {
                let otp = InputOtp::new("482910", 6)
                    .separator_after(Some(3))
                    .size(ControlSize::Sm)
                    .build(arena, t);
                form_fields.push(
                    FormField::new("Authenticator Code", otp)
                        .description(
                            "Enter the 6-digit code from your hardware passkey or TOTP app.",
                        )
                        .build(arena, t),
                );
            }
            _ => {
                let email_in = TextInput::new("ada@eay.core")
                    .placeholder("name@example.com")
                    .build(arena, t);
                let pw_in = TextInput::new(if b.auth_show_pw {
                    "rust-sdf-2026"
                } else {
                    "•••••••••••••"
                })
                .placeholder("Password")
                .build(arena, t);
                let toggle_pw = Button::new(if b.auth_show_pw { "Hide" } else { "Show" })
                    .leading_icon(if b.auth_show_pw {
                        IconKind::EyeOff
                    } else {
                        IconKind::Eye
                    })
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click(ACT_BLOCKS_AUTH_SHOW_PW)
                    .build(arena, t);
                let pw_row = div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(6.0)
                    .children([div().grow(1.0).child(pw_in).build(arena), toggle_pw])
                    .build(arena);
                form_fields.push(
                    FormField::new("Email", email_in)
                        .required(true)
                        .build(arena, t),
                );
                form_fields.push(
                    FormField::new("Password", pw_row)
                        .required(true)
                        .build(arena, t),
                );
            }
        }

        let remember = Checkbox::new(if b.auth_remember {
            CheckboxState::Checked
        } else {
            CheckboxState::Unchecked
        })
        .label("Trust this device for 30 days")
        .size(ControlSize::Sm)
        .on_click(ACT_BLOCKS_AUTH_REMEMBER)
        .build(arena, t);

        let submit_lbl = match b.auth_mode {
            1 => "Create Workspace Account",
            2 => "Verify & Continue",
            _ => "Sign In to Workspace",
        };
        let submit_btn = Button::new(submit_lbl)
            .variant(ButtonVariant::Primary)
            .full_width(true)
            .on_click(ACT_BLOCKS_AUTH_SUBMIT)
            .build(arena, t);

        let oauth_btn = Button::new("Continue with GitHub")
            .variant(ButtonVariant::Outline)
            .full_width(true)
            .on_click(ACT_BLOCKS_AUTH_OAUTH)
            .build(arena, t);

        let mut left_children = vec![
            mode_bar,
            text_semibold(
                arena,
                match b.auth_mode {
                    1 => "Create your EAY account",
                    2 => "Two-factor verification",
                    _ => "Welcome back",
                },
                c.text,
                t.type_scale.heading,
            ),
            text(
                arena,
                match b.auth_mode {
                    1 => "Start shipping native desktop and WASM interfaces in minutes.",
                    2 => "Confirm your hardware token to unlock encrypted workspace settings.",
                    _ => "Sign in to your native GPU workspace with email or OAuth.",
                },
                c.text_muted,
                t.type_scale.small,
            ),
        ];
        left_children.extend(form_fields);
        left_children.push(remember);
        left_children.push(submit_btn);
        left_children.push(Separator::horizontal().build(arena, t));
        left_children.push(oauth_btn);

        if let Some(msg) = b.auth_submitted {
            left_children.push(
                Toast::new("Authentication", msg)
                    .tone(ToastTone::Success)
                    .build(arena, t),
            );
        }

        let left_panel = div()
            .col()
            .grow(1.0)
            .basis_0()
            .gap(12.0)
            .p(24.0)
            .bg(c.surface)
            .children(left_children)
            .build(arena);

        let preview = if split {
            let right_panel = div()
                .col()
                .grow(1.0)
                .basis_0()
                .justify_between()
                .gap(18.0)
                .p(24.0)
                .bg(c.elevated)
                .border(1.0, c.border)
                .children([
                    div()
                        .row()
                        .items_center()
                        .justify_between()
                        .children([
                            Badge::new("eayui Cloud").tone(BadgeTone::Accent).build(arena, t),
                            Status::new("SOC2 Type II", StatusKind::Online).build(arena, t),
                        ])
                        .build(arena),
                    div()
                        .col()
                        .gap(10.0)
                        .children([
                            text_bold(
                                arena,
                                "“Moving our desktop and browser tooling to eayui cut cold-start time by 92% with zero CSS drift.”",
                                c.text,
                                16.0,
                            ),
                            div()
                                .row()
                                .items_center()
                                .gap(10.0)
                                .children([
                                    Avatar::new("Sofia Davis")
                                        .size(ControlSize::Sm)
                                        .status(AvatarStatus::Online)
                                        .build(arena, t),
                                    div()
                                        .col()
                                        .gap(2.0)
                                        .children([
                                            text_medium(arena, "Sofia Davis", c.text, t.type_scale.small),
                                            text(
                                                arena,
                                                "Principal Systems Engineer • Meridian Labs",
                                                c.text_muted,
                                                t.type_scale.caption,
                                            ),
                                        ])
                                        .build(arena),
                                ])
                                .build(arena),
                        ])
                        .build(arena),
                    div()
                        .row()
                        .wrap()
                        .gap(8.0)
                        .children([
                            Badge::new("Passkeys Ready").tone(BadgeTone::Neutral).build(arena, t),
                            Badge::new("Zero JS Auth").tone(BadgeTone::Neutral).build(arena, t),
                            Badge::new("120 FPS SDF").tone(BadgeTone::Neutral).build(arena, t),
                        ])
                        .build(arena),
                ])
                .build(arena);

            div()
                .row()
                .w_full()
                .border(1.0, c.border)
                .rounded(t.radius.lg)
                .clip()
                .children([left_panel, right_panel])
                .build(arena)
        } else {
            div()
                .col()
                .w_full()
                .border(1.0, c.border)
                .rounded(t.radius.lg)
                .clip()
                .child(left_panel)
                .build(arena)
        };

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
