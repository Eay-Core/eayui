use crate::DocsApp;
use crate::anchors::{
    ANCHOR_DRAWER_COMPOSITION, ANCHOR_DRAWER_HANDLE, ANCHOR_DRAWER_NESTED, ANCHOR_DRAWER_NON_MODAL,
    ANCHOR_DRAWER_POSITION, ANCHOR_DRAWER_RESPONSIVE, ANCHOR_DRAWER_SNAP,
};
use eayui_components::{Button, ButtonVariant, ControlSize, DrawerSwipeDirection};
use eayui_core::{NodeId, UiArena, div, text, text_mono};

impl DocsApp {
    pub(super) fn examples_drawer(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let p = &self.preview;

        // 1. Composition
        let comp_tree = div()
            .col()
            .w_full()
            .gap(4.0)
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children([
                text_mono(
                    arena,
                    "Drawer::new(title, on_dismiss)",
                    c.text,
                    t.type_scale.caption,
                ),
                text_mono(
                    arena,
                    "  .swipe_direction(DrawerSwipeDirection::Down | Up | Right | Left)",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
                text_mono(
                    arena,
                    "  .show_swipe_handle(bool)",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
                text_mono(
                    arena,
                    "  .modal(bool) / .disable_pointer_dismissal(bool)",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
                text_mono(
                    arena,
                    "  .nested_open(bool)  // parent smoothly recedes",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
                text_mono(
                    arena,
                    "  .snap_points(&[0.35, 0.62, 0.88], active_idx, base_act)",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
                text_mono(
                    arena,
                    "  .build_animated(arena, theme, open, anim_id)",
                    c.accent,
                    t.type_scale.caption,
                ),
            ])
            .build(arena);
        let sec_comp = div()
            .col()
            .w_full()
            .anchor(ANCHOR_DRAWER_COMPOSITION)
            .child(self.example_frame(
                arena,
                "Composition",
                "Drawer renders a smooth GPU spring sheet from any viewport edge with optional scrim, swipe handle, snap points, and nested parent recede.",
                comp_tree,
            ))
            .build(arena);

        // 2. Position (Bottom, Top, Right, Left)
        let dirs = [
            ("Bottom", DrawerSwipeDirection::Down, 0u64),
            ("Top", DrawerSwipeDirection::Up, 1u64),
            ("Right", DrawerSwipeDirection::Right, 2u64),
            ("Left", DrawerSwipeDirection::Left, 3u64),
        ];
        let dir_btns: Vec<NodeId> = dirs
            .into_iter()
            .map(|(lbl, d, off)| {
                Button::new(lbl)
                    .variant(if p.shadcn_drawer_dir == d {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerDir(
                        off as usize,
                    )))
                    .build(arena, t)
            })
            .collect();
        let pos_body = div()
            .row()
            .items_center()
            .gap(t.space.xs)
            .children(dir_btns)
            .build(arena);
        let sec_pos = div()
            .col()
            .w_full()
            .anchor(ANCHOR_DRAWER_POSITION)
            .child(self.example_frame(
                arena,
                "Position",
                "Slide in smoothly from Bottom (Down), Top (Up), Right, or Left via .swipe_direction(...).",
                pos_body,
            ))
            .build(arena);

        // 3. Swipe Handle
        let handle_toggle = Button::new(if p.shadcn_drawer_handle {
            "Handle: Visible"
        } else {
            "Handle: Hidden"
        })
        .variant(ButtonVariant::Secondary)
        .size(ControlSize::Sm)
        .on_click(crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerHandle))
        .build(arena, t);
        let handle_open = Button::new("Open Drawer")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerOpen))
            .build(arena, t);
        let handle_body = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([handle_toggle, handle_open])
            .build(arena);
        let sec_handle = div()
            .col()
            .w_full()
            .anchor(ANCHOR_DRAWER_HANDLE)
            .child(self.example_frame(
                arena,
                "Swipe Handle",
                "Toggle the top drag-pill affordance on top/bottom sheets with .show_swipe_handle(bool).",
                handle_body,
            ))
            .build(arena);

        // 4. Nested Drawers
        let nested_open = Button::new("Launch Nested Drawers")
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(
                crate::PreviewMsg::ShadcnDrawerOpenNestedDemo,
            ))
            .build(arena, t);
        let nested_hint = text(
            arena,
            "Opens a parent drawer with a stacked child drawer; the parent smoothly recedes behind it.",
            c.text_muted,
            t.type_scale.caption,
        );
        let nested_body = div()
            .row()
            .items_center()
            .gap(t.space.md)
            .children([nested_open, nested_hint])
            .build(arena);
        let sec_nested = div()
            .col()
            .w_full()
            .anchor(ANCHOR_DRAWER_NESTED)
            .child(self.example_frame(
                arena,
                "Nested",
                "Pass .nested_open(child_is_open) on the parent Drawer to smoothly recess it whenever a child Drawer stacks above it.",
                nested_body,
            ))
            .build(arena);

        // 5. Non-Modal & Pointer Dismissal Lock
        let modal_btn = Button::new(if p.shadcn_drawer_modal {
            "Mode: Modal"
        } else {
            "Mode: Non-Modal"
        })
        .variant(ButtonVariant::Secondary)
        .size(ControlSize::Sm)
        .on_click(crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerModal))
        .build(arena, t);
        let lock_btn = Button::new(if p.shadcn_drawer_lock_dismiss {
            "Outside Click: Locked"
        } else {
            "Outside Click: Closes"
        })
        .variant(ButtonVariant::Outline)
        .size(ControlSize::Sm)
        .on_click(crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerLock))
        .build(arena, t);
        let non_modal_open = Button::new("Preview")
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerOpen))
            .build(arena, t);
        let non_modal_body = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([modal_btn, lock_btn, non_modal_open])
            .build(arena);
        let sec_non_modal = div()
            .col()
            .w_full()
            .anchor(ANCHOR_DRAWER_NON_MODAL)
            .child(self.example_frame(
                arena,
                "Non Modal",
                "Use .modal(false) to allow interacting with underlying content while the drawer stays open, or .disable_pointer_dismissal(true) to block outside clicks.",
                non_modal_body,
            ))
            .build(arena);

        // 6. Snap Points
        let snap_btn = Button::new(if p.shadcn_drawer_snap_enabled {
            "Snap Points: On (35% / 62% / 88%)"
        } else {
            "Enable Snap Points & Open"
        })
        .variant(if p.shadcn_drawer_snap_enabled {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Outline
        })
        .size(ControlSize::Sm)
        .on_click(crate::Msg::Preview(
            crate::PreviewMsg::ShadcnDrawerSnapToggle,
        ))
        .build(arena, t);
        let snap_body = div().row().items_center().child(snap_btn).build(arena);
        let sec_snap = div()
            .col()
            .w_full()
            .anchor(ANCHOR_DRAWER_SNAP)
            .child(self.example_frame(
                arena,
                "Snap Points",
                "Configure discrete sheet height detents via .snap_points(&[0.35, 0.62, 0.88], active_idx, base_act).",
                snap_body,
            ))
            .build(arena);

        // 7. Responsive Dialog / Drawer
        let is_desktop = !arena.is_compact();
        let resp_action = if is_desktop {
            crate::Msg::Preview(crate::PreviewMsg::DialogPreset(0))
        } else {
            crate::Msg::Preview(crate::PreviewMsg::ShadcnDrawerOpen)
        };
        let resp_btn = Button::new(if is_desktop {
            "Edit Profile (Desktop -> Dialog)"
        } else {
            "Edit Profile (Compact -> Drawer)"
        })
        .variant(ButtonVariant::Outline)
        .size(ControlSize::Sm)
        .on_click(resp_action)
        .build(arena, t);
        let resp_hint = text(
            arena,
            format!(
                "Viewport width: {:.0}px (arena.is_compact(): Drawer below 768px, Dialog above).",
                arena.viewport_width
            ),
            c.text_muted,
            t.type_scale.caption,
        );
        let resp_body = div()
            .row()
            .items_center()
            .gap(t.space.md)
            .children([resp_btn, resp_hint])
            .build(arena);
        let sec_resp = div()
            .col()
            .w_full()
            .anchor(ANCHOR_DRAWER_RESPONSIVE)
            .child(self.example_frame(
                arena,
                "Responsive",
                "Check arena.is_compact() to render a centered ModalDialog on desktop and a bottom Drawer on compact viewports.",
                resp_body,
            ))
            .build(arena);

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
