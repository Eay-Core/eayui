//! Hero preview and Examples & Variants (Part 1: Composition, Basic, Submenu,
//! Shortcuts, Groups, Icons) for `/docs/components/context-menu`.

use crate::DocsApp;
use crate::anchors::*;
use crate::previews::{
    ACT_CTX_TOGGLE_BASE, CTX_SLOT_BASIC, CTX_SLOT_DEMO, CTX_SLOT_GROUPS, CTX_SLOT_ICONS,
    CTX_SLOT_SHORTCUTS, CTX_SLOT_SUBMENU, PreviewState,
};
use eayui_components::{ContextMenu, ContextMenuEntry, IconKind, ui};
use eayui_core::{AccessRole, Accessible, EayTheme, NodeId, UiArena};

/// Builds a shadcn-style `ContextMenuTrigger` target surface supporting both real right-click
/// (`on_context_menu`) and single click (`on_click`) for trackpad/touch convenience.
pub(super) fn trigger_surface(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: &str,
    hint: &str,
    slot: usize,
    width: f32,
) -> NodeId {
    let c = &theme.colors;
    let toggle_act = crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Toggle(slot)));
    ui!(arena, theme =>
        Column(
            w: width,
            h: 120.0,
            items_center,
            justify_center,
            gap: 4.0,
            bg: c.surface,
            hover_bg: c.hover,
            border: (1.0, c.border_strong),
            rounded: theme.radius.md,
            on_context_menu: toggle_act,
            on_click: toggle_act,
            accessible: Accessible::new(AccessRole::Button, label),
            children: [
                Text(label, color: c.text, size: theme.type_scale.small, weight: Medium),
                Text(hint, color: c.text_muted, size: theme.type_scale.caption),
            ],
        )
    )
}

/// Builds the `/docs/components/context-menu` hero preview (`context-menu-demo`).
pub(crate) fn build_context_menu_hero_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    state: &PreviewState,
) -> NodeId {
    let d = &state.ctx_demo;
    let c = &theme.colors;
    let surface = trigger_surface(
        arena,
        theme,
        "Right click here",
        "Right-click (or click) for menu with submenu, toggles & radios",
        CTX_SLOT_DEMO,
        300.0,
    );
    ui!(arena, theme =>
        Column(
            items_center,
            gap: theme.space.sm,
            children: [
                ContextMenu::rich(
                    surface,
                    [
                        ContextMenuEntry::item(
                            "Back",
                            crate::Msg::Demo(crate::DemoMsg::Ctx(crate::demo_msg::CtxMsg::Item(0))),
                        )
                        .shortcut("⌘["),
                        ContextMenuEntry::item(
                            "Forward",
                            crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(1))),
                        )
                        .shortcut("⌘]")
                        .disabled(true),
                        ContextMenuEntry::item(
                            "Reload",
                            crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(2))),
                        )
                        .shortcut("⌘R"),
                        ContextMenuEntry::sub(
                            "More Tools",
                            d.sub_open[CTX_SLOT_DEMO],
                            crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::SubToggle(
                                CTX_SLOT_DEMO,
                            ))),
                            [
                                ContextMenuEntry::item(
                                    "Save Page...",
                                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(3))),
                                )
                                .shortcut("⌘S"),
                                ContextMenuEntry::item(
                                    "Create Shortcut...",
                                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(4))),
                                ),
                                ContextMenuEntry::item(
                                    "Name Window...",
                                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(5))),
                                ),
                                ContextMenuEntry::separator(),
                                ContextMenuEntry::item(
                                    "Developer Tools",
                                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(6))),
                                ),
                            ],
                        ),
                        ContextMenuEntry::separator(),
                        ContextMenuEntry::checkbox(
                            "Show Bookmarks",
                            d.demo_bookmarks,
                            crate::Msg::Demo(crate::DemoMsg::Ctx(
                                crate::CtxMsg::DemoCheckBookmarks,
                            )),
                        )
                        .shortcut("⌘⇧B"),
                        ContextMenuEntry::checkbox(
                            "Show Full URLs",
                            d.demo_full_urls,
                            crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::DemoCheckUrls)),
                        ),
                        ContextMenuEntry::separator(),
                        ContextMenuEntry::label_inset("People"),
                        ContextMenuEntry::radio(
                            "Pedro Duarte",
                            d.demo_person == 0,
                            crate::Msg::Demo(crate::DemoMsg::Ctx(
                                crate::demo_msg::CtxMsg::DemoRadio(0),
                            )),
                        ),
                        ContextMenuEntry::radio(
                            "Colm Tuite",
                            d.demo_person == 1,
                            crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::DemoRadio(1))),
                        ),
                    ],
                )
                .open(d.open[CTX_SLOT_DEMO])
                .width(248.0)
                .anim_id(ACT_CTX_TOGGLE_BASE + CTX_SLOT_DEMO as u64)
                .on_dismiss(crate::Msg::Demo(crate::DemoMsg::Ctx(
                    crate::CtxMsg::Dismiss(CTX_SLOT_DEMO),
                ))),
                Text(d.last_action.as_str(), color: c.text_muted, size: theme.type_scale.caption),
            ],
        )
    )
}

impl DocsApp {
    /// Builds all Base-Nova `ContextMenu` showcase examples.
    pub(super) fn examples_context_menu(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let mut cards = vec![
            self.ex_ctx_composition(arena),
            self.ex_ctx_basic(arena),
            self.ex_ctx_submenu(arena),
            self.ex_ctx_shortcuts(arena),
            self.ex_ctx_groups(arena),
            self.ex_ctx_icons(arena),
        ];
        cards.extend(self.examples_context_menu_extra(arena));
        cards
    }

    fn ex_ctx_composition(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let tree = concat!(
            "ContextMenu\n",
            "├── ContextMenuTrigger  (on_context_menu + surface)\n",
            "└── ContextMenuContent\n",
            "    ├── ContextMenuGroup\n",
            "    │   ├── ContextMenuLabel\n",
            "    │   ├── ContextMenuItem\n",
            "    │   └── ContextMenuItem\n",
            "    ├── ContextMenuSeparator\n",
            "    ├── ContextMenuGroup\n",
            "    │   ├── ContextMenuLabel\n",
            "    │   ├── ContextMenuCheckboxItem\n",
            "    │   └── ContextMenuCheckboxItem\n",
            "    ├── ContextMenuSeparator\n",
            "    ├── ContextMenuGroup\n",
            "    │   ├── ContextMenuLabel\n",
            "    │   └── ContextMenuRadioGroup\n",
            "    │       ├── ContextMenuRadioItem\n",
            "    │       └── ContextMenuRadioItem\n",
            "    └── ContextMenuSub\n",
            "        ├── ContextMenuSubTrigger\n",
            "        └── ContextMenuSubContent\n",
            "            └── ContextMenuGroup\n",
            "                ├── ContextMenuItem\n",
            "                └── ContextMenuItem",
        );
        let box_node = ui!(arena, t =>
            Column(
                w_full,
                p: t.space.md,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.md,
                child: Text(
                    tree,
                    color: c.text_secondary,
                    size: t.type_scale.caption,
                    family: Mono,
                ),
            )
        );
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CTX_COMPOSITION,
                child: self.example_frame(
                    arena,
                    "Composition",
                    "Compose ContextMenu from trigger, groups, labels, separators, checkboxes, radio groups, and submenus.",
                    box_node,
                ),
            )
        )
    }

    fn ex_ctx_basic(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let d = &self.preview.ctx_demo;
        let surface = trigger_surface(
            arena,
            t,
            "Right click here",
            "Basic context menu with four actions",
            CTX_SLOT_BASIC,
            260.0,
        );
        let menu = ContextMenu::rich(
            surface,
            [
                ContextMenuEntry::item(
                    "Profile",
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(13))),
                ),
                ContextMenuEntry::item(
                    "Billing",
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(14))),
                ),
                ContextMenuEntry::item(
                    "Team",
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(16))),
                ),
                ContextMenuEntry::item(
                    "Subscription",
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(17))),
                ),
            ],
        )
        .open(d.open[CTX_SLOT_BASIC])
        .width(210.0)
        .anim_id(ACT_CTX_TOGGLE_BASE + CTX_SLOT_BASIC as u64)
        .on_dismiss(crate::Msg::Demo(crate::DemoMsg::Ctx(
            crate::CtxMsg::Dismiss(CTX_SLOT_BASIC),
        )))
        .build(arena, t);
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CTX_BASIC,
                child: self.example_frame(
                    arena,
                    "Basic",
                    "A simple context menu with a few actions.",
                    menu,
                ),
            )
        )
    }

    fn ex_ctx_submenu(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let d = &self.preview.ctx_demo;
        let surface = trigger_surface(
            arena,
            t,
            "Right click here",
            "Click More Tools inside the menu to toggle the nested submenu",
            CTX_SLOT_SUBMENU,
            270.0,
        );
        let menu = ContextMenu::rich(
            surface,
            [
                ContextMenuEntry::item(
                    "Copy",
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(7))),
                )
                .shortcut("⌘C"),
                ContextMenuEntry::item(
                    "Cut",
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(8))),
                )
                .shortcut("⌘X"),
                ContextMenuEntry::separator(),
                ContextMenuEntry::sub(
                    "More Tools",
                    d.sub_open[CTX_SLOT_SUBMENU],
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::SubToggle(
                        CTX_SLOT_SUBMENU,
                    ))),
                    [
                        ContextMenuEntry::item(
                            "Save Page...",
                            crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(3))),
                        )
                        .shortcut("⌘S"),
                        ContextMenuEntry::item(
                            "Create Shortcut...",
                            crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(4))),
                        ),
                        ContextMenuEntry::item(
                            "Name Window...",
                            crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(5))),
                        ),
                        ContextMenuEntry::separator(),
                        ContextMenuEntry::item(
                            "Developer Tools",
                            crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(6))),
                        ),
                    ],
                ),
            ],
        )
        .open(d.open[CTX_SLOT_SUBMENU])
        .width(232.0)
        .anim_id(ACT_CTX_TOGGLE_BASE + CTX_SLOT_SUBMENU as u64)
        .on_dismiss(crate::Msg::Demo(crate::DemoMsg::Ctx(
            crate::CtxMsg::Dismiss(CTX_SLOT_SUBMENU),
        )))
        .build(arena, t);
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CTX_SUBMENU,
                child: self.example_frame(
                    arena,
                    "Submenu",
                    "Use ContextMenuSub to nest secondary actions with spring-animated expansion.",
                    menu,
                ),
            )
        )
    }

    fn ex_ctx_shortcuts(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let d = &self.preview.ctx_demo;
        let surface = trigger_surface(
            arena,
            t,
            "Right click here",
            "Actions paired with right-aligned keyboard hints",
            CTX_SLOT_SHORTCUTS,
            260.0,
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
                    "Forward",
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(1))),
                )
                .shortcut("⌘]"),
                ContextMenuEntry::item(
                    "Reload",
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(2))),
                )
                .shortcut("⌘R"),
                ContextMenuEntry::separator(),
                ContextMenuEntry::item(
                    "Save Page...",
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(3))),
                )
                .shortcut("⌘S"),
                ContextMenuEntry::item(
                    "Print",
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(22))),
                )
                .shortcut("⌘P"),
            ],
        )
        .open(d.open[CTX_SLOT_SHORTCUTS])
        .width(228.0)
        .anim_id(ACT_CTX_TOGGLE_BASE + CTX_SLOT_SHORTCUTS as u64)
        .on_dismiss(crate::Msg::Demo(crate::DemoMsg::Ctx(
            crate::CtxMsg::Dismiss(CTX_SLOT_SHORTCUTS),
        )))
        .build(arena, t);
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CTX_SHORTCUTS,
                child: self.example_frame(
                    arena,
                    "Shortcuts",
                    "Add ContextMenuShortcut hints to show keyboard bindings beside each label.",
                    menu,
                ),
            )
        )
    }

    fn ex_ctx_groups(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let d = &self.preview.ctx_demo;
        let surface = trigger_surface(
            arena,
            t,
            "Right click here",
            "Grouped sections with muted headers and hairline separators",
            CTX_SLOT_GROUPS,
            270.0,
        );
        let menu = ContextMenu::rich(
            surface,
            [
                ContextMenuEntry::label("Edit"),
                ContextMenuEntry::item(
                    "Undo",
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(10))),
                )
                .shortcut("⌘Z"),
                ContextMenuEntry::item(
                    "Redo",
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(11))),
                )
                .shortcut("⇧⌘Z"),
                ContextMenuEntry::separator(),
                ContextMenuEntry::label("Clipboard"),
                ContextMenuEntry::item(
                    "Cut",
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(8))),
                )
                .shortcut("⌘X"),
                ContextMenuEntry::item(
                    "Copy",
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(7))),
                )
                .shortcut("⌘C"),
                ContextMenuEntry::item(
                    "Paste",
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(9))),
                )
                .shortcut("⌘V"),
                ContextMenuEntry::separator(),
                ContextMenuEntry::label("Selection"),
                ContextMenuEntry::item(
                    "Select All",
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(12))),
                )
                .shortcut("⌘A"),
            ],
        )
        .open(d.open[CTX_SLOT_GROUPS])
        .width(232.0)
        .anim_id(ACT_CTX_TOGGLE_BASE + CTX_SLOT_GROUPS as u64)
        .on_dismiss(crate::Msg::Demo(crate::DemoMsg::Ctx(
            crate::CtxMsg::Dismiss(CTX_SLOT_GROUPS),
        )))
        .build(arena, t);
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CTX_GROUPS,
                child: self.example_frame(
                    arena,
                    "Groups",
                    "Group related actions under ContextMenuLabel headers separated by dividers.",
                    menu,
                ),
            )
        )
    }

    fn ex_ctx_icons(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let d = &self.preview.ctx_demo;
        let surface = trigger_surface(
            arena,
            t,
            "Right click here",
            "GPU SDF icons paired with labels and shortcuts",
            CTX_SLOT_ICONS,
            270.0,
        );
        let menu = ContextMenu::rich(
            surface,
            [
                ContextMenuEntry::item_with_icon(
                    "Copy",
                    IconKind::Copy,
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(7))),
                )
                .shortcut("⌘C"),
                ContextMenuEntry::item_with_icon(
                    "Duplicate",
                    IconKind::Plus,
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(19))),
                )
                .shortcut("⌘D"),
                ContextMenuEntry::item_with_icon(
                    "Inspect",
                    IconKind::Search,
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(6))),
                ),
                ContextMenuEntry::item_with_icon(
                    "Settings",
                    IconKind::Settings,
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(15))),
                )
                .shortcut("⌘,"),
                ContextMenuEntry::separator(),
                ContextMenuEntry::item_with_icon(
                    "Archive",
                    IconKind::Folder,
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(20))),
                ),
                ContextMenuEntry::destructive(
                    "Delete",
                    crate::Msg::Demo(crate::DemoMsg::Ctx(crate::CtxMsg::Item(21))),
                )
                .icon(IconKind::Close)
                .shortcut("⌘⌫"),
            ],
        )
        .open(d.open[CTX_SLOT_ICONS])
        .width(232.0)
        .anim_id(ACT_CTX_TOGGLE_BASE + CTX_SLOT_ICONS as u64)
        .on_dismiss(crate::Msg::Demo(crate::DemoMsg::Ctx(
            crate::CtxMsg::Dismiss(CTX_SLOT_ICONS),
        )))
        .build(arena, t);
        ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_CTX_ICONS,
                child: self.example_frame(
                    arena,
                    "Icons",
                    "Combine crisp GPU SDF icons with labels for quick scanning.",
                    menu,
                ),
            )
        )
    }
}
