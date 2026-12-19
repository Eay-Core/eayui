use crate::DocsApp;
use eayui_components::{
    Avatar, AvatarStatus, Badge, BadgeTone, Button, ButtonVariant, Card, ControlSize, DropdownMenu,
    HoverCard, IconKind, Kbd, MenuItem, Separator, SheetSide, Sonner, SonnerItem, Toast, ToastTone,
};
use eayui_core::{NodeId, UiArena, div, text, text_medium, text_semibold};

impl DocsApp {
    pub(super) fn examples_alert_dialog(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let destruct_btn = Button::new("Delete Workspace")
            .variant(ButtonVariant::Danger)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::OpenAlertDialog))
            .build(arena, t);
        let cancel_static = Button::new("Cancel")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
            .build(arena, t);
        let confirm_static = Button::new("Continue")
            .variant(ButtonVariant::Danger)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::OpenAlertDialog))
            .build(arena, t);

        let preview_card = Card::new("Are you absolutely sure?")
            .description("This action cannot be undone. This will permanently delete your workspace and remove all build artifacts.")
            .footer_children([cancel_static, confirm_static])
            .width(420.0)
            .build(arena, t);

        let trigger_row = div()
            .row()
            .items_center()
            .gap(t.space.md)
            .children([
                destruct_btn,
                text(
                    arena,
                    "Launches the live GPU modal AlertDialog overlay with backdrop scrim.",
                    c.text_muted,
                    t.type_scale.small,
                ),
            ])
            .build(arena);

        vec![
            self.example_frame(
                arena,
                "Destructive Confirmation Trigger",
                "Click to open the real modal AlertDialog overlay over the viewport.",
                trigger_row,
            ),
            self.example_frame(
                arena,
                "Inline Anatomy Preview",
                "Standard two-action footer pairing Outline Cancel with Danger Continue.",
                preview_card,
            ),
        ]
    }

    pub(super) fn examples_command_palette(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let open_btn = Button::new("Launch Command Palette")
            .variant(ButtonVariant::Primary)
            .leading_icon(IconKind::Command)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::OpenPalette))
            .build(arena, t);
        let kbd_row = div()
            .row()
            .items_center()
            .gap(t.space.xs)
            .children([
                Kbd::new("Cmd").build(arena, t),
                Kbd::new("K").build(arena, t),
                text(arena, "or", c.text_muted, t.type_scale.caption),
                Kbd::new("F1").build(arena, t),
            ])
            .build(arena);
        let trigger = div()
            .row()
            .items_center()
            .gap(t.space.md)
            .children([open_btn, kbd_row])
            .build(arena);

        let make_row = |arena: &mut UiArena, label: &str, shortcut: &str, active: bool| {
            let bg = if active { c.elevated } else { c.surface };
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .px(t.space.sm)
                .py(6.0)
                .bg(bg)
                .rounded(t.radius.sm)
                .children([
                    text(arena, label, c.text, t.type_scale.small),
                    Kbd::new(shortcut).build(arena, t),
                ])
                .build(arena)
        };
        let r1 = make_row(arena, "Switch to Button Docs", "Enter", true);
        let r2 = make_row(arena, "Toggle Dark / Light Theme", "Cmd+D", false);
        let r3 = make_row(arena, "Open Charts Library", "Cmd+G", false);
        let mock_list = div()
            .col()
            .w(380.0)
            .p(t.space.sm)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .gap(4.0)
            .children([
                text_medium(arena, "Suggestions", c.text_muted, t.type_scale.caption),
                r1,
                r2,
                r3,
            ])
            .build(arena);

        vec![
            self.example_frame(
                arena,
                "Global Keyboard Trigger",
                "Opens the live fuzzy-search palette indexing all 85 components.",
                trigger,
            ),
            self.example_frame(
                arena,
                "Grouped Command Rows & Shortcuts",
                "Highlights the active selection row with aligned Kbd hints.",
                mock_list,
            ),
        ]
    }

    pub(super) fn examples_dropdown_menu(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;

        let account = DropdownMenu::new(
            "My Account ▾",
            [
                MenuItem::new(
                    "Profile",
                    crate::Msg::Preview(crate::PreviewMsg::DropdownToggle),
                )
                .shortcut("Shift+Cmd+P"),
                MenuItem::new(
                    "Billing",
                    crate::Msg::Preview(crate::PreviewMsg::DropdownToggle),
                )
                .shortcut("Cmd+B"),
                MenuItem::new(
                    "Team Settings",
                    crate::Msg::Preview(crate::PreviewMsg::DropdownToggle),
                )
                .shortcut("Cmd+S"),
                MenuItem::new(
                    "Log out",
                    crate::Msg::Preview(crate::PreviewMsg::DropdownToggle),
                )
                .destructive(true),
            ],
        )
        .open(self.preview.dropdown_open)
        .on_toggle(crate::Msg::Preview(crate::PreviewMsg::DropdownToggle))
        .on_dismiss(crate::Msg::Preview(crate::PreviewMsg::DropdownToggle))
        .build(arena, t);

        let actions = DropdownMenu::new(
            "Actions ▾",
            [
                MenuItem::new("Duplicate", crate::previews::ACT_PREVIEW_SECONDARY)
                    .shortcut("Cmd+D"),
                MenuItem::new("Archive", crate::previews::ACT_PREVIEW_SECONDARY),
                MenuItem::new("Delete Permanently", crate::previews::ACT_PREVIEW_SECONDARY)
                    .destructive(true),
            ],
        )
        .open(true)
        .on_toggle(crate::previews::ACT_PREVIEW_SECONDARY)
        .build(arena, t);

        vec![
            self.example_frame(
                arena,
                "Interactive Account Dropdown",
                "Click the trigger to open/dismiss with keyboard shortcuts and destructive item.",
                account,
            ),
            self.example_frame(
                arena,
                "Open Action Menu with Destructive Row",
                "Persistent open preview showing danger-tinted final action styling.",
                actions,
            ),
        ]
    }

    pub(super) fn examples_hover_card(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let trig = Button::new("@eayui")
            .variant(ButtonVariant::Link)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::HovercardToggle))
            .build(arena, t);
        let av = Avatar::new("Eay UI")
            .size(ControlSize::Md)
            .status(AvatarStatus::Online)
            .build(arena, t);
        let info = div()
            .col()
            .gap(4.0)
            .children([
                text_semibold(arena, "@eayui", c.text, t.type_scale.small),
                text(
                    arena,
                    "Pure Rust GPU UI library · wgpu + taffy + cosmic-text.",
                    c.text_muted,
                    t.type_scale.caption,
                ),
                text(
                    arena,
                    "Joined December 2024 · 85 components",
                    c.text_muted,
                    t.type_scale.caption,
                ),
            ])
            .build(arena);
        let profile_card = div()
            .row()
            .items_start()
            .gap(t.space.sm)
            .children([av, info])
            .build(arena);
        let hc_profile = HoverCard::new(trig, profile_card)
            .visible(self.preview.hover_card_open)
            .build(arena, t);

        let trig2 = Button::new("v0.10.0-wasm")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::HovercardToggle))
            .build(arena, t);
        let rel_body = div()
            .col()
            .gap(6.0)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(t.space.xs)
                    .children([
                        text_semibold(arena, "Release v0.10.0", c.text, t.type_scale.small),
                        Badge::new("Latest")
                            .tone(BadgeTone::Success)
                            .build(arena, t),
                    ])
                    .build(arena),
                text(
                    arena,
                    "Zero-copy GPU glyph atlas with 120 FPS spring transitions.",
                    c.text_muted,
                    t.type_scale.caption,
                ),
            ])
            .build(arena);
        let hc_release = HoverCard::new(trig2, rel_body)
            .visible(true)
            .build(arena, t);

        vec![
            self.example_frame(
                arena,
                "Interactive Profile HoverCard",
                "Click @eayui to toggle the floating profile preview card.",
                hc_profile,
            ),
            self.example_frame(
                arena,
                "Release Tag Summary Card",
                "Displays structured version badges and release notes on demand.",
                hc_release,
            ),
        ]
    }

    pub(super) fn examples_sheet(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;

        let edge_btns: Vec<NodeId> = [
            ("Open Right", SheetSide::Right, 0u64),
            ("Open Left", SheetSide::Left, 1u64),
            ("Open Top", SheetSide::Top, 2u64),
            ("Open Bottom", SheetSide::Bottom, 3u64),
        ]
        .into_iter()
        .map(|(lbl, side, idx)| {
            Button::new(lbl)
                .variant(if self.preview.sheet_side == side {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Outline
                })
                .size(ControlSize::Sm)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::SheetSide(
                    idx as usize,
                )))
                .build(arena, t)
        })
        .collect();
        let launch = Button::new("Launch Sheet")
            .variant(ButtonVariant::Primary)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::OpenSheet))
            .build(arena, t);
        let controls = div()
            .col()
            .items_center()
            .gap(t.space.md)
            .children([
                div().row().gap(t.space.xs).children(edge_btns).build(arena),
                launch,
            ])
            .build(arena);

        vec![self.example_frame(
            arena,
            "Four-Edge Sheet Launchers",
            "Choose Right, Left, Top, or Bottom placement and open the live Sheet overlay.",
            controls,
        )]
    }

    pub(super) fn examples_split_drawer(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let launch_btn = Button::new("Open Inspector SplitDrawer")
            .variant(ButtonVariant::Primary)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::OpenDrawer))
            .build(arena, t);
        let note = text(
            arena,
            "Slides over the right edge without unmounting underlying canvas state.",
            c.text_muted,
            t.type_scale.small,
        );
        let launch_row = div()
            .row()
            .items_center()
            .gap(t.space.md)
            .children([launch_btn, note])
            .build(arena);

        let inspector_card = div()
            .col()
            .w(340.0)
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .gap(t.space.sm)
            .children([
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .children([
                        text_semibold(arena, "Node Inspector", c.text, t.type_scale.body),
                        Badge::new("380px").tone(BadgeTone::Neutral).build(arena, t),
                    ])
                    .build(arena),
                Separator::horizontal().build(arena, t),
                text(
                    arena,
                    "Ideal for property panels, deployment diffs, and slide-over detail forms.",
                    c.text_muted,
                    t.type_scale.small,
                ),
            ])
            .build(arena);

        vec![
            self.example_frame(
                arena,
                "Live Slide-Over Trigger",
                "Click to reveal the right-docked SplitDrawer with scrim dismissal.",
                launch_row,
            ),
            self.example_frame(
                arena,
                "Inspector Panel Layout",
                "Fixed-width right drawer chrome with header, divider, and scrolling body.",
                inspector_card,
            ),
        ]
    }

    pub(super) fn examples_toast(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;

        let tones = div()
            .col()
            .w(420.0)
            .gap(t.space.sm)
            .children([
                Toast::new("Saved Changes", "Workspace theme tokens synced.")
                    .tone(ToastTone::Success)
                    .build(arena, t),
                Toast::new("Update Available", "eayui v0.10.0 is ready to install.")
                    .tone(ToastTone::Info)
                    .build(arena, t),
                Toast::new(
                    "Slow Shader Warmup",
                    "WebGL2 fallback took 14ms on cold boot.",
                )
                .tone(ToastTone::Warning)
                .build(arena, t),
                Toast::new("Connection Lost", "Retrying telemetry stream in 5s...")
                    .tone(ToastTone::Danger)
                    .build(arena, t),
            ])
            .build(arena);

        let dismissible = if self.preview.toast_visible {
            Toast::new(
                "Deployment Complete",
                "Click the close icon to dismiss this live toast.",
            )
            .tone(ToastTone::Success)
            .on_dismiss(crate::Msg::Preview(crate::PreviewMsg::ToastToggle))
            .build(arena, t)
        } else {
            Button::new("Show Dismissible Toast Again")
                .variant(ButtonVariant::Secondary)
                .size(ControlSize::Sm)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::ToastToggle))
                .build(arena, t)
        };

        vec![
            self.example_frame(
                arena,
                "All Semantic Toast Tones",
                "Success, Info, Warning, and Danger notifications derived from theme tokens.",
                tones,
            ),
            self.example_frame(
                arena,
                "Interactive Dismissible Toast",
                "Attach an on_dismiss action to let users close transient alerts.",
                dismissible,
            ),
        ]
    }

    pub(super) fn examples_sonner(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;

        let stacked = Sonner::new([
            SonnerItem::new("Event has been created")
                .description("Sunday, December 03, 2026 at 9:00 AM")
                .tone(ToastTone::Info)
                .action("Undo", crate::Msg::Preview(crate::PreviewMsg::Primary))
                .on_dismiss(crate::Msg::Preview(crate::PreviewMsg::SonnerDismiss(0))),
            SonnerItem::new("WASM Bundle Verified")
                .description("Zero warnings across 85 components.")
                .tone(ToastTone::Success)
                .on_dismiss(crate::Msg::Preview(crate::PreviewMsg::SonnerDismiss(1))),
        ])
        .width(380.0)
        .build(arena, t);

        let warn_stack = Sonner::new([
            SonnerItem::new("Rate Limit Approaching")
                .description("92% of monthly API quota consumed.")
                .tone(ToastTone::Warning)
                .action("Upgrade", crate::previews::ACT_PREVIEW_SECONDARY),
            SonnerItem::new("Build Failed")
                .description("Missing shader binding at group(0) binding(2).")
                .tone(ToastTone::Danger)
                .action("Retry", crate::Msg::Preview(crate::PreviewMsg::SonnerReset)),
        ])
        .width(380.0)
        .build(arena, t);

        vec![
            self.example_frame(
                arena,
                "Actionable Sonner Stack",
                "Stacked notifications with inline Undo actions and close controls.",
                stacked,
            ),
            self.example_frame(
                arena,
                "Warning & Danger Escalations",
                "High-priority stacked alerts with inline recovery buttons.",
                warn_stack,
            ),
        ]
    }
}
