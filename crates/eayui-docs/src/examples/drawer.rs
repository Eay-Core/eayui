use crate::DocsApp;
use crate::anchors::{
    ANCHOR_DRAWER_COMPOSITION, ANCHOR_DRAWER_HANDLE, ANCHOR_DRAWER_NESTED, ANCHOR_DRAWER_NON_MODAL,
    ANCHOR_DRAWER_POSITION, ANCHOR_DRAWER_RESPONSIVE, ANCHOR_DRAWER_SNAP,
};
use eayui_components::{Button, ButtonVariant, ControlSize, DrawerSwipeDirection, ui};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    pub(super) fn examples_drawer(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let p = &self.preview;

        // 1. Composition
        let comp_tree = ui!(arena, t =>
            Column(
                w_full,
                gap: 4.0,
                p: t.space.md,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.md,
                children: [
                    Text(
                        "Drawer::new(title, on_dismiss)",
                        color: c.text,
                        size: t.type_scale.caption,
                        family: Mono,
                    ),
                    Text(
                        "  .swipe_direction(DrawerSwipeDirection::Down | Up | Right | Left)",
                        color: c.text_secondary,
                        size: t.type_scale.caption,
                        family: Mono,
                    ),
                    Text(
                        "  .show_swipe_handle(bool)",
                        color: c.text_secondary,
                        size: t.type_scale.caption,
                        family: Mono,
                    ),
                    Text(
                        "  .modal(bool) / .disable_pointer_dismissal(bool)",
                        color: c.text_secondary,
                        size: t.type_scale.caption,
                        family: Mono,
                    ),
                    Text(
                        "  .nested_open(bool)  // parent smoothly recedes",
                        color: c.text_secondary,
                        size: t.type_scale.caption,
                        family: Mono,
                    ),
                    Text(
                        "  .snap_points(&[0.35, 0.62, 0.88], active_idx, base_act)",
                        color: c.text_secondary,
                        size: t.type_scale.caption,
                        family: Mono,
                    ),
                    Text(
                        "  .build_animated(arena, theme, open, anim_id)",
                        color: c.accent,
                        size: t.type_scale.caption,
                        family: Mono,
                    ),
                ],
            )
        );
        let sec_comp = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DRAWER_COMPOSITION,
                child: self.example_frame(
                    arena,
                    "Composition",
                    "Drawer renders a smooth GPU spring sheet from any viewport edge with optional scrim, swipe handle, snap points, and nested parent recede.",
                    comp_tree,
                ),
            )
        );

        // 2. Position (Bottom, Top, Right, Left)
        let dirs = [
            ("Bottom", DrawerSwipeDirection::Down, 0u64),
            ("Top", DrawerSwipeDirection::Up, 1u64),
            ("Right", DrawerSwipeDirection::Right, 2u64),
            ("Left", DrawerSwipeDirection::Left, 3u64),
        ];
        let pos_body = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.xs,
                children: [
                    for (lbl, d, off) in dirs.into_iter() {
                        Button(
                            lbl,
                            variant: if p.shadcn_drawer_dir == d {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Outline
                            },
                            size: ControlSize::Sm,
                            on_click: crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerDir(
                                off as usize,
                            )),
                        )
                    }
                ],
            )
        );
        let sec_pos = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DRAWER_POSITION,
                child: self.example_frame(
                    arena,
                    "Position",
                    "Slide in smoothly from Bottom (Down), Top (Up), Right, or Left via .swipe_direction(...).",
                    pos_body,
                ),
            )
        );
        let handle_body = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.sm,
                children: [
                    // 3. Swipe Handle
                    Button(
                        if p.shadcn_drawer_handle { "Handle: Visible" } else { "Handle: Hidden" },
                        variant: ButtonVariant::Secondary,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerHandle),
                    ),
                    Button(
                        "Open Drawer",
                        variant: ButtonVariant::Outline,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerOpen),
                    ),
                ],
            )
        );
        let sec_handle = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DRAWER_HANDLE,
                child: self.example_frame(
                    arena,
                    "Swipe Handle",
                    "Toggle the top drag-pill affordance on top/bottom sheets with .show_swipe_handle(bool).",
                    handle_body,
                ),
            )
        );
        let nested_body = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.md,
                children: [
                    // 4. Nested Drawers
                    Button(
                        "Launch Nested Drawers",
                        variant: ButtonVariant::Primary,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerOpenNestedDemo),
                    ),
                    Text(
                        "Opens a parent drawer with a stacked child drawer; the parent smoothly recedes behind it.",
                        color: c.text_muted,
                        size: t.type_scale.caption,
                    ),
                ],
            )
        );
        let sec_nested = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DRAWER_NESTED,
                child: self.example_frame(
                    arena,
                    "Nested",
                    "Pass .nested_open(child_is_open) on the parent Drawer to smoothly recess it whenever a child Drawer stacks above it.",
                    nested_body,
                ),
            )
        );
        let non_modal_body = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.sm,
                children: [
                    // 5. Non-Modal & Pointer Dismissal Lock
                    Button(
                        if p.shadcn_drawer_modal { "Mode: Modal" } else { "Mode: Non-Modal" },
                        variant: ButtonVariant::Secondary,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerModal),
                    ),
                    Button(
                        if p.shadcn_drawer_lock_dismiss {
                            "Outside Click: Locked"
                        } else {
                            "Outside Click: Closes"
                        },
                        variant: ButtonVariant::Outline,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerLock),
                    ),
                    Button(
                        "Preview",
                        variant: ButtonVariant::Primary,
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerOpen),
                    ),
                ],
            )
        );
        let sec_non_modal = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DRAWER_NON_MODAL,
                child: self.example_frame(
                    arena,
                    "Non Modal",
                    "Use .modal(false) to allow interacting with underlying content while the drawer stays open, or .disable_pointer_dismissal(true) to block outside clicks.",
                    non_modal_body,
                ),
            )
        );

        // 6. Snap Points
        let snap_btn = ui!(arena, t =>
            Button(
                if p.shadcn_drawer_snap_enabled {
                    "Snap Points: On (35% / 62% / 88%)"
                } else {
                    "Enable Snap Points & Open"
                },
                variant: if p.shadcn_drawer_snap_enabled {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Outline
                },
                size: ControlSize::Sm,
                on_click: crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerSnapToggle),
            )
        );
        let snap_body = ui!(arena, t => Row(items_center, child: snap_btn));
        let sec_snap = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DRAWER_SNAP,
                child: self.example_frame(
                    arena,
                    "Snap Points",
                    "Configure discrete sheet height detents via .snap_points(&[0.35, 0.62, 0.88], active_idx, base_act).",
                    snap_body,
                ),
            )
        );

        // 7. Responsive Dialog / Drawer
        let is_desktop = !arena.is_compact();
        let resp_action = if is_desktop {
            crate::Msg::Preview(crate::PreviewMsg::DialogPreset(0))
        } else {
            crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerOpen)
        };
        let resp_body = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.md,
                children: [
                    Button(
                        if is_desktop {
                            "Edit Profile (Desktop -> Dialog)"
                        } else {
                            "Edit Profile (Compact -> Drawer)"
                        },
                        variant: ButtonVariant::Outline,
                        size: ControlSize::Sm,
                        on_click: resp_action,
                    ),
                    Text(
                        format!(
                            "Viewport width: {:.0}px (arena.is_compact(): Drawer below 768px, Dialog above).",
                            arena.viewport_width
                        ),
                        color: c.text_muted,
                        size: t.type_scale.caption,
                    ),
                ],
            )
        );
        let sec_resp = ui!(arena, t =>
            Column(
                w_full,
                anchor: ANCHOR_DRAWER_RESPONSIVE,
                child: self.example_frame(
                arena,
                "Responsive",
                "Check arena.is_compact() to render a centered ModalDialog on desktop and a bottom Drawer on compact viewports.",
                resp_body,
                ),
            )
        );

        vec![
            sec_comp,
            sec_pos,
            sec_handle,
            sec_nested,
            sec_non_modal,
            sec_snap,
            sec_resp,
        ]
    }
}
