//! Examples & Variants (Part 2: Checkboxes, Radio, Destructive, Sides, RTL)
//! for `/docs/components/context-menu`.

use crate::DocsApp;
use crate::anchors::*;
use crate::previews::{
    ACT_CTX_TOGGLE_BASE, CTX_SLOT_CHECKBOXES, CTX_SLOT_DESTRUCTIVE, CTX_SLOT_RADIO, CTX_SLOT_RTL,
    CTX_SLOT_SIDES,
};
use eayui_components::{
    Button, ButtonVariant, ContextMenu, ContextMenuAlign, ContextMenuDirection, ContextMenuEntry,
    ContextMenuSide, ControlSize, IconKind, ui,
};
use eayui_core::{NodeId, UiArena};

use super::context_menu::trigger_surface;

impl DocsApp {
    pub(super) fn examples_context_menu_extra(&self, arena: &mut UiArena) -> Vec<NodeId> {
        vec![
            self.ex_ctx_checkboxes(arena),
            self.ex_ctx_radio(arena),
            self.ex_ctx_destructive(arena),
            self.ex_ctx_sides(arena),
            self.ex_ctx_rtl(arena),
        ]
    }

    fn ex_ctx_checkboxes(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let d = &self.preview.ctx_demo;
        let surface = trigger_surface(
            arena,
            t,
            "Right click here",
            "Toggle view preferences with spring-animated checkmarks",
            CTX_SLOT_CHECKBOXES,
            270.0,
        );

        let status = format!(
            "Bookmarks: {}  ·  Full URLs: {}  ·  DevTools: {}",
            if d.checks[0] { "On" } else { "Off" },
            if d.checks[1] { "On" } else { "Off" },
            if d.checks[2] { "On" } else { "Off" },
        );
        let body = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.sm,
                children: [
                    ContextMenu::rich(
                        surface,
                        [
                            ContextMenuEntry::label_inset("Appearance"),
                            ContextMenuEntry::separator(),
                            ContextMenuEntry::checkbox(
                                "Show Bookmarks Bar",
                                d.checks[0],
                                crate::Msg::Demo(crate::DemoMsg::Ctx(
                                    crate::demo_msg::CtxMsg::Check(0),
                                )),
                            )
                            .shortcut("⌘⇧B"),
                            ContextMenuEntry::checkbox(
                                "Show Full URLs",
                                d.checks[1],
                                crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Check(1))),
                            ),
                            ContextMenuEntry::checkbox(
                                "Show Developer Tools",
                                d.checks[2],
                                crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Check(2))),
                            )
                            .shortcut("⌥⌘I"),
                        ],
                    )
                    .open(d.open[CTX_SLOT_CHECKBOXES])
                    .width(248.0)
                    .anim_id(ACT_CTX_TOGGLE_BASE + CTX_SLOT_CHECKBOXES as u64)
                    .on_dismiss(crate::Msg::Demo(crate::DemoMsg::Ctx(
                        crate::CtxMsg::Dismiss(CTX_SLOT_CHECKBOXES),
                    ))),
                    Text(status, color: c.text_muted, size: t.type_scale.caption),
                ],
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CTX_CHECKBOXES,
                child: self.example_frame(
                    arena,
                    "Checkboxes",
                    "Use ContextMenuCheckboxItem for independent persistent toggles.",
                    body,
                ),
            )
        )
    }

    fn ex_ctx_radio(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let d = &self.preview.ctx_demo;
        let names = ["Pedro Duarte", "Colm Tuite", "Elena Vance"];
        let surface = trigger_surface(
            arena,
            t,
            "Right click here",
            "Choose an exclusive active collaborator",
            CTX_SLOT_RADIO,
            260.0,
        );

        let current = format!("Selected: {}", names[d.radio_idx.min(2)]);
        let body = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.sm,
                children: [
                    ContextMenu::rich(
                        surface,
                        [
                            ContextMenuEntry::label_inset("People"),
                            ContextMenuEntry::separator(),
                            ContextMenuEntry::radio(
                                names[0],
                                d.radio_idx == 0,
                                crate::Msg::Demo(crate::DemoMsg::Ctx(
                                    crate::demo_msg::CtxMsg::Radio(0),
                                )),
                            ),
                            ContextMenuEntry::radio(
                                names[1],
                                d.radio_idx == 1,
                                crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Radio(1))),
                            ),
                            ContextMenuEntry::radio(
                                names[2],
                                d.radio_idx == 2,
                                crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Radio(2))),
                            ),
                        ],
                    )
                    .open(d.open[CTX_SLOT_RADIO])
                    .width(224.0)
                    .anim_id(ACT_CTX_TOGGLE_BASE + CTX_SLOT_RADIO as u64)
                    .on_dismiss(crate::Msg::Demo(crate::DemoMsg::Ctx(
                        crate::CtxMsg::Dismiss(CTX_SLOT_RADIO),
                    ))),
                    Text(current, color: c.text_muted, size: t.type_scale.caption),
                ],
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CTX_RADIO,
                child: self.example_frame(
                    arena,
                    "Radio",
                    "Use ContextMenuRadioItem inside ContextMenuRadioGroup for exclusive choices.",
                    body,
                ),
            )
        )
    }

    fn ex_ctx_destructive(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let d = &self.preview.ctx_demo;
        let surface = trigger_surface(
            arena,
            t,
            if d.destructive_deleted {
                "Item moved to trash — right click to edit/restore"
            } else {
                "Right click here"
            },
            "Destructive variant highlights dangerous actions in danger tone",
            CTX_SLOT_DESTRUCTIVE,
            290.0,
        );
        let body = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.sm,
                children: [
                    ContextMenu::rich(
                        surface,
                        [
                            ContextMenuEntry::item_with_icon(
                                "Edit",
                                IconKind::File,
                                crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(18))),
                            )
                            .shortcut("⌘E"),
                            ContextMenuEntry::item_with_icon(
                                "Duplicate",
                                IconKind::Copy,
                                crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(19))),
                            )
                            .shortcut("⌘D"),
                            ContextMenuEntry::separator(),
                            ContextMenuEntry::destructive(
                                "Delete",
                                crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(21))),
                            )
                            .icon(IconKind::Close)
                            .shortcut("⌘⌫"),
                        ],
                    )
                    .open(d.open[CTX_SLOT_DESTRUCTIVE])
                    .width(224.0)
                    .anim_id(ACT_CTX_TOGGLE_BASE + CTX_SLOT_DESTRUCTIVE as u64)
                    .on_dismiss(crate::Msg::Demo(crate::DemoMsg::Ctx(
                        crate::CtxMsg::Dismiss(CTX_SLOT_DESTRUCTIVE),
                    ))),
                    Text(
                        if d.destructive_deleted {
                            "Status: Deleted (pick Edit or Duplicate to restore)"
                        } else {
                            "Status: Active record"
                        },
                        color: if d.destructive_deleted { c.danger } else { c.text_muted },
                        size: t.type_scale.caption,
                    ),
                ],
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CTX_DESTRUCTIVE,
                child: self.example_frame(
                arena,
                "Destructive",
                "Use destructive_style(true) to render a red danger action with danger hover tint.",
                body,
                ),
            )
        )
    }

    fn ex_ctx_sides(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let d = &self.preview.ctx_demo;

        let sides = [
            ("Bottom", ContextMenuSide::Bottom),
            ("Top", ContextMenuSide::Top),
            ("Right", ContextMenuSide::Right),
            ("Left", ContextMenuSide::Left),
            ("InlineEnd", ContextMenuSide::InlineEnd),
        ];

        let aligns = [
            ("Start", ContextMenuAlign::Start),
            ("Center", ContextMenuAlign::Center),
            ("End", ContextMenuAlign::End),
        ];

        let sub_sides = [
            ("Sub: Right", ContextMenuSide::Right),
            ("Sub: Left", ContextMenuSide::Left),
            ("Sub: Bottom", ContextMenuSide::Bottom),
            ("Sub: Top", ContextMenuSide::Top),
        ];

        let surface = trigger_surface(
            arena,
            t,
            "Right click here",
            "Placement updates live with side, align & submenu side",
            CTX_SLOT_SIDES,
            230.0,
        );

        let body = ui!(arena, t =>
            Column(
                w_full,
                items_center,
                gap: t.space.md,
                children: [
                    Row(
                        wrap,
                        items_center,
                        justify_center,
                        gap: t.space.xs,
                        children: [
                            Text(
                                "Side:",
                                color: c.text_muted,
                                size: t.type_scale.caption,
                                weight: Medium,
                            ),
                            for (i, &(lbl, val)) in sides.iter().enumerate() {
                                Button(
                                    lbl,
                                    variant: if d.side == val {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Secondary
                                    },
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Side(
                                        i,
                                    ))),
                                )
                            }
                        ],
                    ),
                    Row(
                        wrap,
                        items_center,
                        justify_center,
                        gap: t.space.xs,
                        children: [
                            Text(
                                "Align:",
                                color: c.text_muted,
                                size: t.type_scale.caption,
                                weight: Medium,
                            ),
                            for (i, &(lbl, val)) in aligns.iter().enumerate() {
                                Button(
                                    lbl,
                                    variant: if d.align == val {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Secondary
                                    },
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Align(
                                        i,
                                    ))),
                                )
                            }
                            for (i, &(lbl, val)) in sub_sides.iter().enumerate() {
                                Button(
                                    lbl,
                                    variant: if d.sub_side == val {
                                        ButtonVariant::Primary
                                    } else {
                                        ButtonVariant::Secondary
                                    },
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Ctx(
                                        crate::CtxMsg::SubSide(i),
                                    )),
                                )
                            }
                        ],
                    ),
                    ContextMenu::rich(
                        surface,
                        [
                            ContextMenuEntry::item(
                                "Back",
                                crate::Msg::Demo(crate::DemoMsg::Ctx(
                                    crate::demo_msg::CtxMsg::Item(0),
                                )),
                            )
                            .shortcut("⌘["),
                            ContextMenuEntry::item(
                                "Reload",
                                crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(2))),
                            )
                            .shortcut("⌘R"),
                            ContextMenuEntry::sub(
                                "More Tools",
                                d.sub_open[CTX_SLOT_SIDES],
                                crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::SubToggle(
                                    CTX_SLOT_SIDES,
                                ))),
                                [
                                    ContextMenuEntry::item(
                                        "Save Page...",
                                        crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(
                                            3,
                                        ))),
                                    ),
                                    ContextMenuEntry::item(
                                        "Developer Tools",
                                        crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(
                                            6,
                                        ))),
                                    ),
                                ],
                            )
                            .sub_side(d.sub_side)
                            .sub_align(d.align),
                        ],
                    )
                    .open(d.open[CTX_SLOT_SIDES])
                    .width(210.0)
                    .side(d.side)
                    .align(d.align)
                    .anim_id(ACT_CTX_TOGGLE_BASE + CTX_SLOT_SIDES as u64)
                    .on_dismiss(crate::Msg::Demo(crate::DemoMsg::Ctx(
                        crate::CtxMsg::Dismiss(CTX_SLOT_SIDES),
                    ))),
                ],
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CTX_SIDES,
                child: self.example_frame(
                    arena,
                    "Sides",
                    "Control menu and submenu placement with side and align props.",
                    body,
                ),
            )
        )
    }

    fn ex_ctx_rtl(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let d = &self.preview.ctx_demo;
        let surface = trigger_surface(
            arena,
            t,
            "انقر بزر الماوس الأيمن هنا",
            "RTL direction + side=\"inline-end\" (opens on logical end)",
            CTX_SLOT_RTL,
            240.0,
        );
        let menu = ContextMenu::rich(
            surface,
            [
                ContextMenuEntry::label("الحساب"),
                ContextMenuEntry::item(
                    "الملف الشخصي",
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(23))),
                )
                .shortcut("⌘P"),
                ContextMenuEntry::item(
                    "الفواتير",
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(23))),
                )
                .shortcut("⌘B"),
                ContextMenuEntry::item(
                    "الفريق",
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(23))),
                ),
                ContextMenuEntry::separator(),
                ContextMenuEntry::sub(
                    "أدوات إضافية",
                    d.sub_open[CTX_SLOT_RTL],
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::SubToggle(CTX_SLOT_RTL))),
                    [
                        ContextMenuEntry::item(
                            "حفظ الصفحة...",
                            crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(23))),
                        ),
                        ContextMenuEntry::item(
                            "أدوات المطور",
                            crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(23))),
                        ),
                    ],
                )
                .sub_side(ContextMenuSide::InlineEnd),
                ContextMenuEntry::separator(),
                ContextMenuEntry::destructive(
                    "حذف",
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(23))),
                ),
            ],
        )
        .open(d.open[CTX_SLOT_RTL])
        .width(224.0)
        .side(ContextMenuSide::InlineEnd)
        .direction(ContextMenuDirection::Rtl)
        .anim_id(ACT_CTX_TOGGLE_BASE + CTX_SLOT_RTL as u64)
        .on_dismiss(crate::Msg::Demo(crate::DemoMsg::Ctx(
            crate::CtxMsg::Dismiss(CTX_SLOT_RTL),
        )))
        .build(arena, t);
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CTX_RTL,
                child: self.example_frame(
                arena,
                "RTL",
                "Right-to-left layout with mirrored chevrons, shortcuts, and side=\"inline-end\".",
                menu,
                ),
            )
        )
    }
}
