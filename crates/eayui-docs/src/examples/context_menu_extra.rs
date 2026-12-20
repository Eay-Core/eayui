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
    ContextMenuSide, ControlSize, IconKind,
};
use eayui_core::{NodeId, UiArena, div, text, text_medium};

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
        let menu = ContextMenu::rich(
            surface,
            [
                ContextMenuEntry::label_inset("Appearance"),
                ContextMenuEntry::separator(),
                ContextMenuEntry::checkbox(
                    "Show Bookmarks Bar",
                    d.checks[0],
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::demo_msg::CtxMsg::Check(0))),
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
        )))
        .build(arena, t);

        let status = format!(
            "Bookmarks: {}  ·  Full URLs: {}  ·  DevTools: {}",
            if d.checks[0] { "On" } else { "Off" },
            if d.checks[1] { "On" } else { "Off" },
            if d.checks[2] { "On" } else { "Off" },
        );
        let body = div()
            .col()
            .items_center()
            .gap(t.space.sm)
            .children([
                menu,
                text(arena, status, c.text_muted, t.type_scale.caption),
            ])
            .build(arena);
        let card = self.example_frame(
            arena,
            "Checkboxes",
            "Use ContextMenuCheckboxItem for independent persistent toggles.",
            body,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_CTX_CHECKBOXES)
            .child(card)
            .build(arena)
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
        let menu = ContextMenu::rich(
            surface,
            [
                ContextMenuEntry::label_inset("People"),
                ContextMenuEntry::separator(),
                ContextMenuEntry::radio(
                    names[0],
                    d.radio_idx == 0,
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::demo_msg::CtxMsg::Radio(0))),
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
        )))
        .build(arena, t);

        let current = format!("Selected: {}", names[d.radio_idx.min(2)]);
        let body = div()
            .col()
            .items_center()
            .gap(t.space.sm)
            .children([
                menu,
                text(arena, current, c.text_muted, t.type_scale.caption),
            ])
            .build(arena);
        let card = self.example_frame(
            arena,
            "Radio",
            "Use ContextMenuRadioItem inside ContextMenuRadioGroup for exclusive choices.",
            body,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_CTX_RADIO)
            .child(card)
            .build(arena)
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
        let menu = ContextMenu::rich(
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
        )))
        .build(arena, t);

        let note = text(
            arena,
            if d.destructive_deleted {
                "Status: Deleted (pick Edit or Duplicate to restore)"
            } else {
                "Status: Active record"
            },
            if d.destructive_deleted {
                c.danger
            } else {
                c.text_muted
            },
            t.type_scale.caption,
        );
        let body = div()
            .col()
            .items_center()
            .gap(t.space.sm)
            .children([menu, note])
            .build(arena);
        let card = self.example_frame(
            arena,
            "Destructive",
            "Use destructive_style(true) to render a red danger action with danger hover tint.",
            body,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_CTX_DESTRUCTIVE)
            .child(card)
            .build(arena)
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
        let side_btns: Vec<NodeId> = sides
            .iter()
            .enumerate()
            .map(|(i, &(lbl, val))| {
                Button::new(lbl)
                    .variant(if d.side == val {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    })
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Side(
                        i,
                    ))))
                    .build(arena, t)
            })
            .collect();

        let aligns = [
            ("Start", ContextMenuAlign::Start),
            ("Center", ContextMenuAlign::Center),
            ("End", ContextMenuAlign::End),
        ];
        let align_btns: Vec<NodeId> = aligns
            .iter()
            .enumerate()
            .map(|(i, &(lbl, val))| {
                Button::new(lbl)
                    .variant(if d.align == val {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    })
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Align(
                        i,
                    ))))
                    .build(arena, t)
            })
            .collect();

        let sub_sides = [
            ("Sub: Right", ContextMenuSide::Right),
            ("Sub: Left", ContextMenuSide::Left),
            ("Sub: Bottom", ContextMenuSide::Bottom),
            ("Sub: Top", ContextMenuSide::Top),
        ];
        let sub_btns: Vec<NodeId> = sub_sides
            .iter()
            .enumerate()
            .map(|(i, &(lbl, val))| {
                Button::new(lbl)
                    .variant(if d.sub_side == val {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Secondary
                    })
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Demo(crate::DemoMsg::Ctx(
                        crate::CtxMsg::SubSide(i),
                    )))
                    .build(arena, t)
            })
            .collect();

        let ctrl_row_1 = div()
            .row()
            .wrap()
            .items_center()
            .justify_center()
            .gap(t.space.xs)
            .child(text_medium(
                arena,
                "Side:",
                c.text_muted,
                t.type_scale.caption,
            ))
            .children(side_btns)
            .build(arena);
        let ctrl_row_2 = div()
            .row()
            .wrap()
            .items_center()
            .justify_center()
            .gap(t.space.xs)
            .child(text_medium(
                arena,
                "Align:",
                c.text_muted,
                t.type_scale.caption,
            ))
            .children(align_btns)
            .children(sub_btns)
            .build(arena);

        let surface = trigger_surface(
            arena,
            t,
            "Right click here",
            "Placement updates live with side, align & submenu side",
            CTX_SLOT_SIDES,
            230.0,
        );
        let menu = ContextMenu::rich(
            surface,
            [
                ContextMenuEntry::item(
                    "Back",
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::demo_msg::CtxMsg::Item(0))),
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
                            crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(3))),
                        ),
                        ContextMenuEntry::item(
                            "Developer Tools",
                            crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(6))),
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
        )))
        .build(arena, t);

        let body = div()
            .col()
            .w_full()
            .items_center()
            .gap(t.space.md)
            .children([ctrl_row_1, ctrl_row_2, menu])
            .build(arena);
        let card = self.example_frame(
            arena,
            "Sides",
            "Control menu and submenu placement with side and align props.",
            body,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_CTX_SIDES)
            .child(card)
            .build(arena)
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

        let card = self.example_frame(
            arena,
            "RTL",
            "Right-to-left layout with mirrored chevrons, shortcuts, and side=\"inline-end\".",
            menu,
        );
        div()
            .col()
            .w_full()
            .anchor(ANCHOR_CTX_RTL)
            .child(card)
            .build(arena)
    }
}
