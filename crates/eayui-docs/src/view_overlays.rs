use crate::DocsApp;
use crate::previews::*;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, DRAWER_Z_INDEX, DialogDirection,
    DialogSize, DialogTone, Drawer, DrawerSwipeDirection, IconKind, Kbd, ModalDialog,
    Questionnaire, QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoices,
    QuestionnaireDescription, QuestionnaireItem, QuestionnaireNext, QuestionnairePrevious,
    QuestionnaireProgress, QuestionnaireSubmit, QuestionnaireTitle,
};
use eayui_core::{NodeId, UiArena, div, text, text_medium, text_mono, text_semibold};

const ANIM_DIALOG_DEMO: u64 = 0xD1A1_0600_0001;
const ANIM_SHADCN_DRAWER: u64 = 0xD2A0_0000_0001;
const ANIM_SHADCN_DRAWER_NESTED: u64 = 0xD2A0_0000_0002;
const ANIM_Q_DIALOG: u64 = 0x5144_4C47_0001;
const SNAP_POINTS: &[f32] = &[0.35, 0.62, 0.88];

impl DocsApp {
    /// Appends spring-animated shadcn `Dialog` and Base UI `Drawer` overlays into `root_children`.
    pub(crate) fn render_animated_overlays(
        &self,
        arena: &mut UiArena,
        root_children: &mut Vec<NodeId>,
    ) {
        let c = &self.theme.colors;
        let p = &self.preview;

        // 1. Animated shadcn Dialog Showcase (6 presets with spring open & close)
        let dlg_opt = match p.dialog_demo_preset {
            1 => {
                // Custom Close Button (Share Link)
                let link_box = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .px(10.0)
                    .py(8.0)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .rounded(self.theme.radius.sm)
                    .child(text_mono(
                        arena,
                        "https://github.com/Eay-Core/eayui",
                        c.text,
                        self.theme.type_scale.caption,
                    ))
                    .build(arena);
                let custom_x = Button::new("Dismiss")
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::DialogClose))
                    .build(arena, &self.theme);
                let close_btn = Button::new("Close")
                    .variant(ButtonVariant::Secondary)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::DialogClose))
                    .build(arena, &self.theme);
                ModalDialog::new(
                    "Share link",
                    crate::Msg::Preview(crate::PreviewMsg::DialogClose),
                )
                .description("Anyone who has this link will be able to view this document.")
                .size(DialogSize::Sm)
                .custom_close(custom_x)
                .child(link_box)
                .footer_actions([close_btn])
                .build_animated(
                    arena,
                    &self.theme,
                    p.dialog_demo_open,
                    ANIM_DIALOG_DEMO,
                )
            }
            2 => {
                // No Close Button (explicit footer acknowledgement)
                let note = text(
                    arena,
                    "The top-right close button is hidden via .show_close_button(false). Users complete or cancel through explicit footer actions.",
                    c.text_secondary,
                    self.theme.type_scale.small,
                );
                let ack = Button::new("Got it")
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::DialogClose))
                    .build(arena, &self.theme);
                ModalDialog::new(
                    "No Close Button",
                    crate::Msg::Preview(crate::PreviewMsg::DialogClose),
                )
                .description("This dialog does not show a close button in the top-right corner.")
                .size(DialogSize::Sm)
                .show_close_button(false)
                .child(note)
                .footer_actions([ack])
                .build_animated(
                    arena,
                    &self.theme,
                    p.dialog_demo_open,
                    ANIM_DIALOG_DEMO,
                )
            }
            3 => {
                // Sticky Footer with scrollable terms
                let paragraphs = (1..=8)
                    .map(|idx| {
                        text(
                            arena,
                            format!(
                                "{idx}. Section {idx}: Pure Rust GPU layout guarantees deterministic 120 FPS rendering, crisp scissor clipping, and zero DOM reflows across desktop and WebAssembly."
                            ),
                            c.text_secondary,
                            self.theme.type_scale.small,
                        )
                    })
                    .collect::<Vec<_>>();
                let close_btn = Button::new("Close")
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::DialogClose))
                    .build(arena, &self.theme);
                let accept_btn = Button::new("Accept Terms")
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::DialogClose))
                    .build(arena, &self.theme);
                ModalDialog::new(
                    "Sticky Footer",
                    crate::Msg::Preview(crate::PreviewMsg::DialogClose),
                )
                .description("Header and footer stay pinned while the body scrolls cleanly.")
                .size(DialogSize::Md)
                .scroll_body(SCROLL_PREVIEW_DIALOG_BODY, 210.0)
                .children(paragraphs)
                .footer_actions([close_btn, accept_btn])
                .build_animated(
                    arena,
                    &self.theme,
                    p.dialog_demo_open,
                    ANIM_DIALOG_DEMO,
                )
            }
            4 => {
                // Scrollable Content
                let paragraphs = (1..=10)
                    .map(|idx| {
                        text(
                            arena,
                            format!(
                                "Article {idx}: Instanced SDF primitives batch rounded rectangles, hairline borders, and smooth spring animations into a single GPU draw pass."
                            ),
                            c.text_secondary,
                            self.theme.type_scale.small,
                        )
                    })
                    .collect::<Vec<_>>();
                ModalDialog::new(
                    "Scrollable Content",
                    crate::Msg::Preview(crate::PreviewMsg::DialogClose),
                )
                .description("Long-form dialog content inside a clipped vertical scroll viewport.")
                .size(DialogSize::Md)
                .scroll_body(SCROLL_PREVIEW_DIALOG_BODY, 240.0)
                .children(paragraphs)
                .build_animated(
                    arena,
                    &self.theme,
                    p.dialog_demo_open,
                    ANIM_DIALOG_DEMO,
                )
            }
            5 => {
                // RTL Direction (mirrored layout with clean Latin labels, zero missing glyphs)
                let field_a =
                    self.dialog_field_row(arena, "Display Name (RTL)", "Pedro Duarte", true);
                let field_b = self.dialog_field_row(arena, "Handle (RTL)", "@peduarte", true);
                let cancel = Button::new("Cancel")
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::DialogClose))
                    .build(arena, &self.theme);
                let save = Button::new("Save Changes")
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::DialogClose))
                    .build(arena, &self.theme);
                ModalDialog::new(
                    "Edit Profile  [dir=\"rtl\"]",
                    crate::Msg::Preview(crate::PreviewMsg::DialogClose),
                )
                .description(
                    "Close button, header title, fields, and footer actions mirror automatically.",
                )
                .badge("RTL")
                .icon(IconKind::Grid)
                .direction(DialogDirection::Rtl)
                .size(DialogSize::Md)
                .children([field_a, field_b])
                .footer_actions([cancel, save])
                .build_animated(
                    arena,
                    &self.theme,
                    p.dialog_demo_open,
                    ANIM_DIALOG_DEMO,
                )
            }
            _ => {
                // Default 0: Edit Profile
                let field_name = self.dialog_field_row(arena, "Name", "Pedro Duarte", false);
                let field_user = self.dialog_field_row(arena, "Username", "@peduarte", false);
                let kbd_hint = div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .children([
                        Kbd::new("Esc").build(arena, &self.theme),
                        text(
                            arena,
                            "to close",
                            c.text_muted,
                            self.theme.type_scale.caption,
                        ),
                    ])
                    .build(arena);
                let cancel = Button::new("Cancel")
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::DialogClose))
                    .build(arena, &self.theme);
                let save = Button::new("Save changes")
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::DialogClose))
                    .build(arena, &self.theme);
                ModalDialog::new(
                    "Edit profile",
                    crate::Msg::Preview(crate::PreviewMsg::DialogClose),
                )
                .description("Make changes to your profile here. Click save when you're done.")
                .size(DialogSize::Sm)
                .tone(DialogTone::Neutral)
                .children([field_name, field_user])
                .footer_left(kbd_hint)
                .footer_actions([cancel, save])
                .build_animated(
                    arena,
                    &self.theme,
                    p.dialog_demo_open,
                    ANIM_DIALOG_DEMO,
                )
            }
        };
        if let Some(node) = dlg_opt {
            root_children.push(node);
        }

        // 2. Animated Base UI Drawer Showcase (Parent + optional Nested Child Drawer)
        let dir_label = match p.shadcn_drawer_dir {
            DrawerSwipeDirection::Down => "Bottom (Down)",
            DrawerSwipeDirection::Up => "Top (Up)",
            DrawerSwipeDirection::Right => "Right",
            DrawerSwipeDirection::Left => "Left",
        };
        let meta_row = div()
            .row()
            .items_center()
            .gap(6.0)
            .children([
                Badge::new(dir_label)
                    .tone(BadgeTone::Accent)
                    .build(arena, &self.theme),
                Badge::new(if p.shadcn_drawer_modal {
                    "Modal"
                } else {
                    "Non-Modal"
                })
                .tone(BadgeTone::Neutral)
                .build(arena, &self.theme),
                Badge::new(if p.shadcn_drawer_lock_dismiss {
                    "Outside Locked"
                } else {
                    "Click Outside Closes"
                })
                .tone(if p.shadcn_drawer_lock_dismiss {
                    BadgeTone::Warning
                } else {
                    BadgeTone::Neutral
                })
                .build(arena, &self.theme),
            ])
            .build(arena);

        let goal_dec = Button::new("-")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerGoalDec))
            .build(arena, &self.theme);
        let goal_inc = Button::new("+")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerGoalInc))
            .build(arena, &self.theme);
        let goal_center = div()
            .col()
            .items_center()
            .gap(2.0)
            .children([
                text_semibold(arena, format!("{}", p.shadcn_drawer_goal), c.text, 28.0),
                text(
                    arena,
                    "CALORIES / DAY",
                    c.text_muted,
                    self.theme.type_scale.caption,
                ),
            ])
            .build(arena);
        let goal_row = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(theme_px(self))
            .py(8.0)
            .children([goal_dec, goal_center, goal_inc])
            .build(arena);

        // Mini GPU bar chart visualizing weekly move activity
        let bars_data = [42.0_f32, 64.0, 50.0, 76.0, 62.0, 84.0, 58.0, 70.0];
        let goal_scale = (p.shadcn_drawer_goal as f32 / 350.0).clamp(0.55, 1.35);
        let bar_nodes = bars_data
            .iter()
            .map(|&h| {
                div()
                    .grow(1.0)
                    .h((h * goal_scale).clamp(18.0, 96.0))
                    .bg(c.accent.with_alpha(0.85))
                    .rounded(3.0)
                    .build(arena)
            })
            .collect::<Vec<_>>();
        let chart_box = div()
            .row()
            .w_full()
            .h(102.0)
            .items_end()
            .gap(6.0)
            .p(8.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(self.theme.radius.md)
            .children(bar_nodes)
            .build(arena);

        let nested_btn = Button::new("Open Nested Drawer")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(
                crate::PreviewMsg::ShadcnDrawerNestedOpen,
            ))
            .build(arena, &self.theme);
        let cancel_drawer = Button::new("Cancel")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerClose))
            .build(arena, &self.theme);
        let submit_drawer = Button::new("Submit")
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerClose))
            .build(arena, &self.theme);

        let mut drawer_b = Drawer::new(
            "Move Goal",
            crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerClose),
        )
        .description("Set your daily activity goal with smooth GPU spring physics.")
        .swipe_direction(p.shadcn_drawer_dir)
        .show_swipe_handle(p.shadcn_drawer_handle)
        .modal(p.shadcn_drawer_modal)
        .disable_pointer_dismissal(p.shadcn_drawer_lock_dismiss)
        .nested_open(p.shadcn_drawer_nested_open)
        .children([meta_row, goal_row, chart_box])
        .footer_actions([nested_btn, cancel_drawer, submit_drawer]);
        if p.shadcn_drawer_snap_enabled {
            drawer_b = drawer_b.snap_points(
                SNAP_POINTS,
                p.shadcn_drawer_snap_idx,
                eayui_core::indexed(|i| {
                    crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerSnap(i))
                }),
            );
        }
        if let Some(drawer_node) =
            drawer_b.build_animated(arena, &self.theme, p.shadcn_drawer_open, ANIM_SHADCN_DRAWER)
        {
            root_children.push(drawer_node);
        }

        // 3. Stacked Nested Child Drawer (parent recedes behind it!)
        let nested_info = text(
            arena,
            "Notice how the parent Move Goal drawer smoothly receded into the background with spring physics. Dismiss this child drawer to bring the parent back forward.",
            c.text_secondary,
            self.theme.type_scale.small,
        );
        let nested_close = Button::new("Back to Parent")
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(
                crate::PreviewMsg::ShadcnDrawerNestedClose,
            ))
            .build(arena, &self.theme);
        if let Some(nested_node) = Drawer::new(
            "Nested Activity Breakdown",
            crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerNestedClose),
        )
        .description("Stacked child drawer with independent spring enter/exit motion.")
        .swipe_direction(p.shadcn_drawer_dir)
        .show_swipe_handle(true)
        .max_width(460.0)
        .side_width(350.0)
        .z_index(DRAWER_Z_INDEX + 145)
        .child(nested_info)
        .footer_actions([nested_close])
        .build_animated(
            arena,
            &self.theme,
            p.shadcn_drawer_nested_open,
            ANIM_SHADCN_DRAWER_NESTED,
        ) {
            root_children.push(nested_node);
        }

        // 4. Interactive Questionnaire inside a spring-animated Dialog
        let qd = &p.qpn.q_dialog;
        let qd_body = if qd.submitted {
            let done_msg = text(
                arena,
                "Onboarding survey completed! Thank you for sharing your setup preferences.",
                c.text_secondary,
                self.theme.type_scale.small,
            );
            let reset_btn = Button::new("Start Over")
                .variant(ButtonVariant::Outline)
                .size(ControlSize::Sm)
                .on_click(crate::Msg::from(crate::page_msg::MiscPageMsg::QDlgReset))
                .build(arena, &self.theme);
            let close_btn = Button::new("Done")
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Sm)
                .on_click(crate::Msg::from(crate::page_msg::MiscPageMsg::QDlgClose))
                .build(arena, &self.theme);
            div()
                .col()
                .w_full()
                .gap(12.0)
                .children([
                    Badge::new("Submitted")
                        .tone(BadgeTone::Success)
                        .build(arena, &self.theme),
                    done_msg,
                    div()
                        .row()
                        .gap(8.0)
                        .children([reset_btn, close_btn])
                        .build(arena),
                ])
                .build(arena)
        } else {
            let (q_title, q_desc, opts): (&str, &str, &[&str]) = match qd.step {
                0 => (
                    "What brings you here today?",
                    "We tailor your starter templates based on your primary goal.",
                    &[
                        "Build a desktop app",
                        "Ship a WASM web app",
                        "Explore UI primitives",
                    ],
                ),
                1 => (
                    "Preferred theme base?",
                    "You can switch palettes live at any time.",
                    &["Neutral monochrome", "Slate cool gray", "Stone warm gray"],
                ),
                _ => (
                    "Release cadence?",
                    "Choose how often you want update notifications.",
                    &["Weekly digest", "Major releases only", "No notifications"],
                ),
            };
            let choices: Vec<NodeId> = opts
                .iter()
                .enumerate()
                .map(|(i, label)| {
                    QuestionnaireChoice::new(
                        *label,
                        qd.single_answers[qd.step] == Some(i),
                        crate::Msg::Page(crate::PageMsg::Misc(
                            crate::page_msg::MiscPageMsg::QDlgChoiceBase((i as u64) as usize),
                        )),
                    )
                    .build(arena, &self.theme)
                })
                .collect();
            let prog = QuestionnaireProgress::new(qd.step, 3)
                .anim_id(ANIM_Q_DIALOG)
                .build(arena, &self.theme);
            let item = QuestionnaireItem::new([
                QuestionnaireTitle::new(q_title).build(arena, &self.theme),
                QuestionnaireDescription::new(q_desc).build(arena, &self.theme),
                QuestionnaireChoices::new(choices).build(arena),
            ])
            .anim_id(ANIM_Q_DIALOG, qd.step, qd.direction)
            .build(arena, &self.theme);
            let prev = QuestionnairePrevious::new(crate::Msg::Page(crate::PageMsg::Misc(
                crate::page_msg::MiscPageMsg::QDlgPrev,
            )))
            .disabled(qd.is_first_enabled())
            .build(arena, &self.theme);
            let trail = if qd.is_last_enabled() {
                QuestionnaireSubmit::new(crate::Msg::Page(crate::PageMsg::Misc(
                    crate::page_msg::MiscPageMsg::QDlgNext,
                )))
                .build(arena, &self.theme)
            } else {
                QuestionnaireNext::new(crate::Msg::Page(crate::PageMsg::Misc(
                    crate::page_msg::MiscPageMsg::QDlgNext,
                )))
                .build(arena, &self.theme)
            };
            let acts = QuestionnaireActions::new([prev], [trail]).build(arena, &self.theme);
            Questionnaire::new([prog, item, acts]).build(arena, &self.theme)
        };
        if let Some(q_dlg) = ModalDialog::new(
            "Quick Setup Survey",
            crate::Msg::Page(crate::PageMsg::Misc(
                crate::page_msg::MiscPageMsg::QDlgClose,
            )),
        )
        .description("Complete a 3-step questionnaire inside a smooth spring-animated Dialog.")
        .size(DialogSize::Md)
        .child(qd_body)
        .build_animated(arena, &self.theme, p.qpn.q_dialog_open, ANIM_Q_DIALOG)
        {
            root_children.push(q_dlg);
        }

        // 5. Fullscreen `/blocks` Preview Lightbox Modal
        if let Some(blk_modal) = self.render_blocks_fullscreen_modal(arena) {
            root_children.push(blk_modal);
        }
    }

    fn dialog_field_row(
        &self,
        arena: &mut UiArena,
        label: &str,
        value: &str,
        is_rtl: bool,
    ) -> NodeId {
        let c = &self.theme.colors;
        let lbl = text_medium(
            arena,
            label,
            c.text_secondary,
            self.theme.type_scale.caption,
        );
        let val_box = div()
            .row()
            .w_full()
            .px(10.0)
            .py(7.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(self.theme.radius.sm)
            .justify_start()
            .child(text(arena, value, c.text, self.theme.type_scale.small))
            .build(arena);
        let mut col = div().col().w_full().gap(4.0);
        if is_rtl {
            col = col.items_end();
        }
        col.children([lbl, val_box]).build(arena)
    }
}

fn theme_px(app: &DocsApp) -> f32 {
    app.theme.space.md
}
