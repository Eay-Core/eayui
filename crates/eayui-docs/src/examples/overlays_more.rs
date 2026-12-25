use crate::DocsApp;
use eayui_components::{
    Avatar, AvatarStatus, Badge, BadgeTone, Button, ButtonVariant, Card, ControlSize, DropdownMenu,
    HoverCard, IconKind, Kbd, MenuItem, Separator, SheetSide, Sonner, SonnerItem, Toast, ToastTone,
    ui,
};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    pub(super) fn examples_alert_dialog(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let cancel_static = ui!(arena, t =>
            Button(
                "Cancel",
                variant: ButtonVariant::Outline,
                size: ControlSize::Sm,
                on_click: crate::previews::ACT_PREVIEW_SECONDARY,
            )
        );
        let confirm_static = ui!(arena, t =>
            Button(
                "Continue",
                variant: ButtonVariant::Danger,
                size: ControlSize::Sm,
                on_click: crate::Msg::Preview(crate::PreviewMsg::OpenAlertDialog),
            )
        );

        let preview_card = ui!(arena, t =>
            Card(
                "Are you absolutely sure?",
                description: "This action cannot be undone. This will permanently delete your workspace and remove all build artifacts.",
                footer_children: [cancel_static, confirm_static],
                width: 420.0,
            )
        );

        let trigger_row = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.md,
                children: [
                    Button(
                        "Delete Workspace",
                        variant: ButtonVariant::Danger,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::OpenAlertDialog),
                    ),
                    Text(
                        "Launches the live GPU modal AlertDialog overlay with backdrop scrim.",
                        color: c.text_muted,
                        size: t.type_scale.small,
                    ),
                ],
            )
        );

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
        let trigger = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.md,
                children: [
                    Button(
                        "Launch Command Palette",
                        variant: ButtonVariant::Primary,
                        leading_icon: IconKind::Command,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::OpenPalette),
                    ),
                    Row(
                        items_center,
                        gap: t.space.xs,
                        children: [
                            Kbd("Cmd"),
                            Kbd("K"),
                            Text("or", color: c.text_muted, size: t.type_scale.caption),
                            Kbd("F1"),
                        ],
                    ),
                ],
            )
        );

        let make_row = |arena: &mut UiArena, label: &str, shortcut: &str, active: bool| {
            let bg = if active { c.elevated } else { c.surface };
            ui!(arena, t =>
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    px: t.space.sm,
                    py: 6.0,
                    bg: bg,
                    rounded: t.radius.sm,
                    children: [
                        Text(label, color: c.text, size: t.type_scale.small),
                        Kbd(shortcut),
                    ],
                )
            )
        };
        let mock_list = ui!(arena, t =>
            Column(
                w: 380.0,
                p: t.space.sm,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.md,
                gap: 4.0,
                children: [
                    Text(
                        "Suggestions",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                        weight: Medium,
                    ),
                    make_row(arena, "Switch to Button Docs", "Enter", true),
                    make_row(arena, "Toggle Dark / Light Theme", "Cmd+D", false),
                    make_row(arena, "Open Charts Library", "Cmd+G", false),
                ],
            )
        );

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

        let account = ui!(arena, t =>
            DropdownMenu(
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
                open: self.preview.dropdown_open,
                on_toggle: crate::Msg::Preview(crate::PreviewMsg::DropdownToggle),
                on_dismiss: crate::Msg::Preview(crate::PreviewMsg::DropdownToggle),
            )
        );

        let actions = ui!(arena, t =>
            DropdownMenu(
                "Actions ▾",
                [
                    MenuItem::new("Duplicate", crate::previews::ACT_PREVIEW_SECONDARY)
                        .shortcut("Cmd+D"),
                    MenuItem::new("Archive", crate::previews::ACT_PREVIEW_SECONDARY),
                    MenuItem::new("Delete Permanently", crate::previews::ACT_PREVIEW_SECONDARY)
                        .destructive(true),
                ],
                open: true,
                on_toggle: crate::previews::ACT_PREVIEW_SECONDARY,
            )
        );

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
        let hc_profile = ui!(arena, t =>
            HoverCard(
                Button(
                    "@eayui",
                    variant: ButtonVariant::Link,
                    on_click: crate::Msg::Preview(crate::PreviewMsg::HovercardToggle),
                ),
                Row(
                    items_start,
                    gap: t.space.sm,
                    children: [
                        Avatar("Eay UI", size: ControlSize::Md, status: AvatarStatus::Online),
                        Column(
                            gap: 4.0,
                            children: [
                                Text(
                                    "@eayui",
                                    color: c.text,
                                    size: t.type_scale.small,
                                    weight: SemiBold,
                                ),
                                Text(
                                    "Pure Rust GPU UI library · wgpu + taffy + cosmic-text.",
                                    color: c.text_muted,
                                    size: t.type_scale.caption,
                                ),
                                Text(
                                    "Joined December 2024 · 85 components",
                                    color: c.text_muted,
                                    size: t.type_scale.caption,
                                ),
                            ],
                        ),
                    ],
                ),
                visible: self.preview.hover_card_open,
            )
        );
        let hc_release = ui!(arena, t =>
            HoverCard(
                Button(
                    "v0.10.0-wasm",
                    variant: ButtonVariant::Outline,
                    size: ControlSize::Sm,
                    on_click: crate::Msg::Preview(crate::PreviewMsg::HovercardToggle),
                ),
                Column(
                    gap: 6.0,
                    children: [
                        Row(
                            items_center,
                            gap: t.space.xs,
                            children: [
                                Text(
                                    "Release v0.10.0",
                                    color: c.text,
                                    size: t.type_scale.small,
                                    weight: SemiBold,
                                ),
                                Badge("Latest", tone: BadgeTone::Success),
                            ],
                        ),
                        Text(
                            "Zero-copy GPU glyph atlas with 120 FPS spring transitions.",
                            color: c.text_muted,
                            size: t.type_scale.caption,
                        ),
                    ],
                ),
                visible: true,
            )
        );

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
        let controls = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.md,
                children: [
                    Row(
                        gap: t.space.xs,
                        children: [
                            for (lbl, side, idx) in [
                                ("Open Right", SheetSide::Right, 0u64),
                                ("Open Left", SheetSide::Left, 1u64),
                                ("Open Top", SheetSide::Top, 2u64),
                                ("Open Bottom", SheetSide::Bottom, 3u64),
                            ]
                            .into_iter() {
                                Button(
                                    lbl,
                                    variant: if self.preview.sheet_side == side {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Outline
                                    },
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Preview(crate::PreviewMsg::SheetSide(
                                        idx as usize,
                                    )),
                                )
                            }
                        ],
                    ),
                    Button(
                        "Launch Sheet",
                        variant: ButtonVariant::Primary,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::OpenSheet),
                    ),
                ],
            )
        );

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
        let launch_row = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.md,
                children: [
                    Button(
                        "Open Inspector SplitDrawer",
                        variant: ButtonVariant::Primary,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::OpenDrawer),
                    ),
                    Text(
                        "Slides over the right edge without unmounting underlying canvas state.",
                        color: c.text_muted,
                        size: t.type_scale.small,
                    ),
                ],
            )
        );

        let inspector_card = ui!(arena, t =>
            Column(
                w: 340.0,
                p: t.space.md,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.md,
                gap: t.space.sm,
                children: [
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        children: [
                            Text(
                                "Node Inspector",
                                color: c.text,
                                size: t.type_scale.body,
                                weight: SemiBold,
                            ),
                            Badge("380px", tone: BadgeTone::Neutral),
                        ],
                    ),
                    Separator::horizontal(),
                    Text(
                        "Ideal for property panels, deployment diffs, and slide-over detail forms.",
                        color: c.text_muted,
                        size: t.type_scale.small,
                    ),
                ],
            )
        );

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

        let tones = ui!(arena, t =>
            Column(
                w: 420.0,
                gap: t.space.sm,
                children: [
                    Toast(
                        "Saved Changes",
                        "Workspace theme tokens synced.",
                        tone: ToastTone::Success,
                    ),
                    Toast(
                        "Update Available",
                        "eayui v0.10.0 is ready to install.",
                        tone: ToastTone::Info,
                    ),
                    Toast(
                        "Slow Shader Warmup",
                        "WebGL2 fallback took 14ms on cold boot.",
                        tone: ToastTone::Warning,
                    ),
                    Toast(
                        "Connection Lost",
                        "Retrying telemetry stream in 5s...",
                        tone: ToastTone::Danger,
                    ),
                ],
            )
        );

        let dismissible = if self.preview.toast_visible {
            ui!(arena, t =>
                Toast(
                    "Deployment Complete",
                    "Click the close icon to dismiss this live toast.",
                    tone: ToastTone::Success,
                    on_dismiss: crate::Msg::Preview(crate::PreviewMsg::ToastToggle),
                )
            )
        } else {
            ui!(arena, t =>
                Button(
                    "Show Dismissible Toast Again",
                    variant: ButtonVariant::Secondary,
                    size: ControlSize::Sm,
                    on_click: crate::Msg::Preview(crate::PreviewMsg::ToastToggle),
                )
            )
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

        let stacked = ui!(arena, t =>
            Sonner(
                [
                    SonnerItem::new("Event has been created")
                        .description("Sunday, December 03, 2026 at 9:00 AM")
                        .tone(ToastTone::Info)
                        .action("Undo", crate::Msg::Preview(crate::PreviewMsg::Primary))
                        .on_dismiss(crate::Msg::Preview(crate::PreviewMsg::SonnerDismiss(0))),
                    SonnerItem::new("WASM Bundle Verified")
                        .description("Zero warnings across 85 components.")
                        .tone(ToastTone::Success)
                        .on_dismiss(crate::Msg::Preview(crate::PreviewMsg::SonnerDismiss(1))),
                ],
                width: 380.0,
            )
        );

        let warn_stack = ui!(arena, t =>
            Sonner(
                [
                    SonnerItem::new("Rate Limit Approaching")
                        .description("92% of monthly API quota consumed.")
                        .tone(ToastTone::Warning)
                        .action("Upgrade", crate::previews::ACT_PREVIEW_SECONDARY),
                    SonnerItem::new("Build Failed")
                        .description("Missing shader binding at group(0) binding(2).")
                        .tone(ToastTone::Danger)
                        .action("Retry", crate::Msg::Preview(crate::PreviewMsg::SonnerReset)),
                ],
                width: 380.0,
            )
        );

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
