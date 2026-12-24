//! Interactive shadcn Base-Nova documentation page for [`Tabs`]
//! (`ComponentId::Tabs`, route `#/docs/components/tabs`).

use crate::DocsApp;
use crate::anchors::*;
use crate::previews::PreviewState;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, Card, ControlSize, Field, FieldLabel, IconKind,
    LabelDirection, TabsContent, TabsDirection, TabsList, TabsOrientation, TabsRoot, TabsTrigger,
    TabsVariant, TextInput, ui,
};
use eayui_core::{EayTheme, NodeId, UiArena};

/// Builds the Base-Nova Account / Password interactive tabbed Card hero preview.
pub(crate) fn build_tabs_hero_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &PreviewState,
) -> NodeId {
    let ft = &state.ft;
    let tr_acc = ui!(arena, theme =>
        TabsTrigger(
            "Account",
            ft.tabs_hero_idx == 0,
            crate::Msg::Demo(crate::DemoMsg::Ft(crate::demo_msg::FtMsg::TabsHero(0))),
            anim_id: 7001,
        )
    );
    let tr_pw = ui!(arena, theme =>
        TabsTrigger(
            "Password",
            ft.tabs_hero_idx == 1,
            crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::TabsHero(1))),
            anim_id: 7002,
        )
    );

    let panel_card = if ft.tabs_hero_idx == 0 {
        let l1 = ui!(arena, theme =>
            FieldLabel(
                "Name",
                html_for: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(13))),
            )
        );
        let i1 = ui!(arena, theme =>
            TextInput(
                &ft.tabs_account_name,
                focused: ft.focused_slot == Some(13),
                field_id: crate::fields_bridge::fid(crate::FocusedField::FtField(13)),
                on_click: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(13))),
            )
        );

        let l2 = ui!(arena, theme =>
            FieldLabel(
                "Username",
                html_for: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(14))),
            )
        );
        let i2 = ui!(arena, theme =>
            TextInput(
                &ft.tabs_account_user,
                focused: ft.focused_slot == Some(14),
                field_id: crate::fields_bridge::fid(crate::FocusedField::FtField(14)),
                on_click: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(14))),
            )
        );

        ui!(arena, theme =>
            Card(
                "Account",
                description: "Make changes to your account here. Click save when you're done.",
                child: Column(
                    w_full,
                    gap: theme.space.md,
                    children: [
                        Field([l1, i1]),
                        Field([l2, i2]),
                    ],
                ),
                footer: Row(
                    items_center,
                    gap: theme.space.sm,
                    children: [
                        Button(
                            "Save changes",
                            variant: ButtonVariant::Primary,
                            size: ControlSize::Sm,
                            on_click: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::TabsHeroSave)),
                        ),
                        if let Some(msg) = ft.tabs_hero_saved {
                            Badge(msg, tone: BadgeTone::Success)
                        }
                    ],
                ),
            )
        )
    } else {
        let l1 = ui!(arena, theme =>
            FieldLabel(
                "Current password",
                html_for: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(15))),
            )
        );
        let i1 = ui!(arena, theme =>
            TextInput(
                &ft.tabs_pw_current,
                focused: ft.focused_slot == Some(15),
                field_id: crate::fields_bridge::fid(crate::FocusedField::FtField(15)),
                on_click: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(15))),
            )
        );

        let l2 = ui!(arena, theme =>
            FieldLabel(
                "New password",
                html_for: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(16))),
            )
        );
        let i2 = ui!(arena, theme =>
            TextInput(
                &ft.tabs_pw_new,
                placeholder: "Enter new password",
                focused: ft.focused_slot == Some(16),
                field_id: crate::fields_bridge::fid(crate::FocusedField::FtField(16)),
                on_click: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::Focus(16))),
            )
        );

        ui!(arena, theme =>
            Card(
                "Password",
                description: "Change your password here. After saving, you'll be logged out.",
                child: Column(
                    w_full,
                    gap: theme.space.md,
                    children: [
                        Field([l1, i1]),
                        Field([l2, i2]),
                    ],
                ),
                footer: Row(
                    items_center,
                    gap: theme.space.sm,
                    children: [
                        Button(
                            "Save password",
                            variant: ButtonVariant::Primary,
                            size: ControlSize::Sm,
                            on_click: crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::TabsHeroSave)),
                        ),
                        if let Some(msg) = ft.tabs_hero_saved {
                            Badge(msg, tone: BadgeTone::Success)
                        }
                    ],
                ),
            )
        )
    };

    ui!(arena, theme =>
        Column(
            w_full,
            max_w: 440.0,
            child: TabsRoot(
                TabsList([tr_acc, tr_pw]),
                TabsContent(panel_card, anim_id: (7000, ft.tabs_hero_idx)),
            ),
        )
    )
}

impl DocsApp {
    pub(super) fn examples_tabs(&self, arena: &mut UiArena) -> Vec<NodeId> {
        vec![
            self.tabs_sec_composition(arena),
            self.tabs_sec_line(arena),
            self.tabs_sec_vertical(arena),
            self.tabs_sec_disabled(arena),
            self.tabs_sec_icons(arena),
            self.tabs_sec_rtl(arena),
        ]
    }

    fn tabs_sec_composition(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let lines = [
            "TabsRoot (orientation: Horizontal | Vertical, direction: Ltr | Rtl)",
            "├── TabsList (variant: Default | Line)",
            "│   ├── TabsTrigger (label, active, icon, disabled, anim_id)",
            "│   └── TabsTrigger (...)",
            "└── TabsContent (120 FPS GPU spring fade + axis slide via anim_id)",
        ];
        let box_node = ui!(arena, t =>
            Column(
                w_full,
                gap: 4.0,
                p: t.space.md,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.md,
                children: [
                    for line in lines {
                        Text(line, color: c.text, size: t.type_scale.caption)
                    }
                ],
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_TABS_COMPOSITION,
                child: self.example_frame(
                    arena,
                    "Composition",
                    "Compose TabsRoot, TabsList, TabsTrigger, and TabsContent—or use Tabs::new(...) for a quick strip.",
                    box_node,
                ),
            )
        )
    }

    fn tabs_sec_line(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let ft = &self.preview.ft;
        let labels = ["Overview", "Analytics", "Reports"];
        let copies = [
            "View your key metrics, deployment health, and recent activity in real time.",
            "Track GPU frame pacing, shader draw calls, and interaction latency across sessions.",
            "Export monthly usage summaries and audit logs as CSV or JSON.",
        ];
        let triggers: Vec<NodeId> = labels
            .iter()
            .enumerate()
            .map(|(i, lbl)| {
                ui!(arena, t =>
                    TabsTrigger(
                        *lbl,
                        ft.tabs_line_idx == i,
                        crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::TabsLine(i))),
                        variant: TabsVariant::Line,
                        anim_id: 7100 + i as u64,
                    )
                )
            })
            .collect();
        let stage = ui!(arena, t =>
            Column(
                w_full,
                max_w: 460.0,
                child: TabsRoot(
                    TabsList(triggers, variant: TabsVariant::Line, w_full: true),
                    TabsContent(
                        Column(
                            w_full,
                            p: t.space.md,
                            bg: c.surface,
                            border: (1.0, c.border),
                            rounded: t.radius.md,
                            gap: 4.0,
                            children: [
                                Text(
                                    labels[ft.tabs_line_idx],
                                    color: c.text,
                                    size: t.type_scale.small,
                                    weight: Medium,
                                ),
                                Text(
                                    copies[ft.tabs_line_idx],
                                    color: c.text_muted,
                                    size: t.type_scale.caption,
                                ),
                            ],
                        ),
                        anim_id: (7110, ft.tabs_line_idx),
                    ),
                ),
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_TABS_LINE,
                child: self.example_frame(
                    arena,
                    "Line",
                    "Use TabsVariant::Line on TabsList and TabsTrigger for a minimal underline indicator.",
                    stage,
                ),
            )
        )
    }

    fn tabs_sec_vertical(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let ft = &self.preview.ft;
        let items = [
            (
                "Account",
                "Manage profile identity, display handle, and avatar.",
            ),
            (
                "Password",
                "Rotate credentials, hardware keys, and active sessions.",
            ),
            (
                "Notifications",
                "Configure desktop push, mentions, and weekly digest alerts.",
            ),
        ];
        let triggers: Vec<NodeId> = items
            .iter()
            .enumerate()
            .map(|(i, (lbl, _))| {
                ui!(arena, t =>
                    TabsTrigger(
                        *lbl,
                        ft.tabs_vert_idx == i,
                        crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::TabsVert(i))),
                        orientation: TabsOrientation::Vertical,
                        variant: TabsVariant::Line,
                        anim_id: 7200 + i as u64,
                    )
                )
            })
            .collect();
        let (title, desc) = items[ft.tabs_vert_idx];
        let stage = ui!(arena, t =>
            Column(
                w_full,
                max_w: 520.0,
                child: TabsRoot(
                    TabsList(
                        triggers,
                        orientation: TabsOrientation::Vertical,
                        variant: TabsVariant::Line,
                    ),
                    TabsContent(
                        Column(
                            w_full,
                            p: t.space.md,
                            bg: c.surface,
                            border: (1.0, c.border),
                            rounded: t.radius.md,
                            gap: 4.0,
                            children: [
                                Text(
                                    title,
                                    color: c.text,
                                    size: t.type_scale.small,
                                    weight: Medium,
                                ),
                                Text(desc, color: c.text_muted, size: t.type_scale.caption),
                            ],
                        ),
                        orientation: TabsOrientation::Vertical,
                        anim_id: (7210, ft.tabs_vert_idx),
                    ),
                    orientation: TabsOrientation::Vertical,
                ),
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_TABS_VERTICAL,
                child: self.example_frame(
                    arena,
                    "Vertical",
                    "Set TabsOrientation::Vertical on TabsRoot, TabsList, and TabsTrigger for a side-by-side rail.",
                    stage,
                ),
            )
        )
    }

    fn tabs_sec_disabled(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let ft = &self.preview.ft;
        let tr0 = ui!(arena, t =>
            TabsTrigger(
                "Home",
                ft.tabs_dis_idx == 0,
                crate::Msg::Demo(crate::DemoMsg::Ft(crate::demo_msg::FtMsg::TabsDis(0))),
                anim_id: 7300,
            )
        );
        let tr1 = ui!(arena, t =>
            TabsTrigger(
                "Settings",
                ft.tabs_dis_idx == 1,
                crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::TabsDis(1))),
                anim_id: 7301,
            )
        );
        let tr2 = ui!(arena, t =>
            TabsTrigger(
                "Disabled",
                false,
                crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::TabsDis(2))),
                disabled: true,
            )
        );
        let copy = if ft.tabs_dis_idx == 0 {
            "Home dashboard — click Settings to switch; Disabled cannot be activated."
        } else {
            "Settings panel — Disabled tab stays dimmed and suppresses pointer events."
        };
        let stage = ui!(arena, t =>
            Column(
                w_full,
                max_w: 440.0,
                child: TabsRoot(
                    TabsList([tr0, tr1, tr2]),
                    TabsContent(
                        Column(
                            w_full,
                            p: t.space.md,
                            bg: c.surface,
                            border: (1.0, c.border),
                            rounded: t.radius.md,
                            child: Text(copy, color: c.text_muted, size: t.type_scale.caption),
                        ),
                        anim_id: (7310, ft.tabs_dis_idx),
                    ),
                ),
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_TABS_DISABLED,
                child: self.example_frame(
                arena,
                "Disabled",
                "Call .disabled(true) on any TabsTrigger to dim it and prevent pointer activation.",
                stage,
                ),
            )
        )
    }

    fn tabs_sec_icons(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let ft = &self.preview.ft;
        let specs = [
            (
                "Preview",
                IconKind::Eye,
                "Live interactive GPU preview rendered at 120 FPS.",
            ),
            (
                "Code",
                IconKind::File,
                "Zero-runtime Pure Rust builder syntax with full type safety.",
            ),
            (
                "Settings",
                IconKind::Settings,
                "Theme tokens, radius scale, and accessibility preferences.",
            ),
        ];
        let triggers: Vec<NodeId> = specs
            .iter()
            .enumerate()
            .map(|(i, (lbl, icon, _))| {
                ui!(arena, t =>
                    TabsTrigger(
                        *lbl,
                        ft.tabs_icon_idx == i,
                        crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::TabsIcon(i))),
                        icon: *icon,
                        anim_id: 7400 + i as u64,
                    )
                )
            })
            .collect();
        let stage = ui!(arena, t =>
            Column(
                w_full,
                max_w: 440.0,
                child: TabsRoot(
                    TabsList(triggers),
                    TabsContent(
                        Column(
                            w_full,
                            p: t.space.md,
                            bg: c.surface,
                            border: (1.0, c.border),
                            rounded: t.radius.md,
                            child: Text(
                                specs[ft.tabs_icon_idx].2,
                                color: c.text_muted,
                                size: t.type_scale.caption,
                            ),
                        ),
                        anim_id: (7410, ft.tabs_icon_idx),
                    ),
                ),
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_TABS_ICONS,
                child: self.example_frame(
                    arena,
                    "Icons",
                    "Pair TabsTrigger::icon(IconKind) with crisp SDF GPU glyphs that automatically mirror in RTL.",
                    stage,
                ),
            )
        )
    }

    fn tabs_sec_rtl(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let ft = &self.preview.ft;
        let specs = [
            (
                "الحساب",
                "قم بتحديث معلومات حسابك وتفضيلات الملف الشخصي من هنا.",
            ),
            (
                "كلمة المرور",
                "قم بتغيير كلمة المرور الخاصة بك للحفاظ على أمان حسابك.",
            ),
            (
                "الإشعارات",
                "تحكم في تنبيهات البريد الإلكتروني والإشعارات الفورية.",
            ),
        ];
        let triggers: Vec<NodeId> = specs
            .iter()
            .enumerate()
            .map(|(i, (lbl, _))| {
                ui!(arena, t =>
                    TabsTrigger(
                        *lbl,
                        ft.tabs_rtl_idx == i,
                        crate::Msg::Demo(crate::DemoMsg::Ft(crate::FtMsg::TabsRtl(i))),
                        direction: TabsDirection::Rtl,
                        anim_id: 7500 + i as u64,
                    )
                )
            })
            .collect();
        let (title, body) = specs[ft.tabs_rtl_idx];
        let stage = ui!(arena, t =>
            Column(
                w_full,
                max_w: 440.0,
                child: TabsRoot(
                    TabsList(triggers, direction: TabsDirection::Rtl),
                    TabsContent(
                        Column(
                            w_full,
                            items_end,
                            p: t.space.md,
                            bg: c.surface,
                            border: (1.0, c.border),
                            rounded: t.radius.md,
                            gap: 4.0,
                            children: [
                                FieldLabel(title, direction: LabelDirection::Rtl),
                                Text(body, color: c.text_muted, size: t.type_scale.caption),
                            ],
                        ),
                        direction: TabsDirection::Rtl,
                        anim_id: (7510, ft.tabs_rtl_idx),
                    ),
                    direction: TabsDirection::Rtl,
                ),
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_TABS_RTL,
                child: self.example_frame(
                    arena,
                    "RTL",
                    "Right-to-left Arabic Tabs mirroring strip order, alignment, and slide transitions.",
                    stage,
                ),
            )
        )
    }
}
