use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, Rgba, ScrollId, UiArena, div, text,
    text_weighted,
};

use crate::{BORDER_W, Button, ButtonVariant, ControlSize, DRAWER_Z_INDEX, Icon, IconKind};

/// Edge from which a [`Drawer`] enters and along which it can be dismissed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DrawerSwipeDirection {
    /// Bottom sheet that slides up from the bottom edge (default).
    #[default]
    Down,
    /// Top sheet that slides down from the top edge.
    Up,
    /// Right side sheet that slides in from the right edge.
    Right,
    /// Left side sheet that slides in from the left edge.
    Left,
}

/// Interactive Base UI / shadcn [`Drawer`] supporting all four edges (`Down`, `Up`, `Right`, `Left`),
/// optional swipe handle pill, modal/non-modal backdrops, pointer-dismissal locking,
/// nested parent-recede animation, snap points, scrollable body, and GPU spring motion.
#[derive(Debug, Clone)]
pub struct Drawer<'a> {
    title: Cow<'a, str>,
    description: Option<Cow<'a, str>>,
    children: Vec<NodeId>,
    footer: Vec<NodeId>,
    on_dismiss: ActionId,
    max_width: f32,
    side_width: f32,
    swipe_direction: DrawerSwipeDirection,
    show_swipe_handle: bool,
    modal: bool,
    disable_pointer_dismissal: bool,
    nested_open: bool,
    snap_points: Option<(&'static [f32], usize, ActionId)>,
    scroll_body: Option<(ScrollId, f32)>,
    z_index: i32,
}

impl<'a> Drawer<'a> {
    /// Creates a new bottom [`Drawer`] with `title` and `on_dismiss` action.
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, on_dismiss: impl Into<Action>) -> Self {
        Self {
            title: title.into(),
            description: None,
            children: Vec::new(),
            footer: Vec::new(),
            on_dismiss: on_dismiss.into().id(),
            max_width: 540.0,
            side_width: 400.0,
            swipe_direction: DrawerSwipeDirection::Down,
            show_swipe_handle: true,
            modal: true,
            disable_pointer_dismissal: false,
            nested_open: false,
            snap_points: None,
            scroll_body: None,
            z_index: DRAWER_Z_INDEX + 120,
        }
    }

    /// Sets an optional description below the title.
    #[must_use]
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Appends a child node to the drawer body.
    #[must_use]
    pub fn child(mut self, child: NodeId) -> Self {
        self.children.push(child);
        self
    }

    /// Appends multiple child nodes to the drawer body.
    #[must_use]
    pub fn children(mut self, nodes: impl IntoIterator<Item = NodeId>) -> Self {
        self.children.extend(nodes);
        self
    }

    /// Appends footer action buttons (e.g. Submit / Cancel).
    #[must_use]
    pub fn footer_actions(mut self, actions: impl IntoIterator<Item = NodeId>) -> Self {
        self.footer.extend(actions);
        self
    }

    /// Sets maximum width of top/bottom centered sheets in logical pixels.
    #[must_use]
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = width.max(280.0);
        self
    }

    /// Sets panel width for left/right edge drawers in logical pixels.
    #[must_use]
    pub fn side_width(mut self, width: f32) -> Self {
        self.side_width = width.max(260.0);
        self
    }

    /// Sets the anchor edge and swipe direction (`Down`, `Up`, `Right`, `Left`).
    #[must_use]
    pub fn swipe_direction(mut self, dir: DrawerSwipeDirection) -> Self {
        self.swipe_direction = dir;
        self
    }

    /// Shows or hides the visual drag handle pill (default `true`).
    #[must_use]
    pub fn show_swipe_handle(mut self, show: bool) -> Self {
        self.show_swipe_handle = show;
        self
    }

    /// Controls whether the drawer renders a dimmed modal backdrop scrim (default `true`).
    #[must_use]
    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    /// Disables dismissing the drawer when clicking outside on the backdrop scrim (default `false`).
    #[must_use]
    pub fn disable_pointer_dismissal(mut self, disable: bool) -> Self {
        self.disable_pointer_dismissal = disable;
        self
    }

    /// Marks that a nested child drawer is currently open above this drawer so the parent recedes smoothly.
    #[must_use]
    pub fn nested_open(mut self, nested: bool) -> Self {
        self.nested_open = nested;
        self
    }

    /// Configures selectable height snap points (e.g. `&[0.35, 0.62, 0.88]`) for bottom/top sheets.
    #[must_use]
    pub fn snap_points(
        mut self,
        points: &'static [f32],
        active_index: usize,
        base_action: ActionId,
    ) -> Self {
        self.snap_points = Some((points, active_index, base_action));
        self
    }

    /// Wraps body children in a scrollable container with fixed height.
    #[must_use]
    pub fn scroll_body(mut self, scroll_id: ScrollId, height: f32) -> Self {
        self.scroll_body = Some((scroll_id, height.max(80.0)));
        self
    }

    /// Overrides the overlay z-index (useful when stacking a nested child drawer above a parent).
    #[must_use]
    pub fn z_index(mut self, z: i32) -> Self {
        self.z_index = z;
        self
    }

    fn build_panel_contents(self, arena: &mut UiArena, theme: &EayTheme) -> Vec<NodeId> {
        let c = &theme.colors;
        let mut sheet_children = Vec::new();

        if self.show_swipe_handle
            && matches!(
                self.swipe_direction,
                DrawerSwipeDirection::Down | DrawerSwipeDirection::Up
            )
        {
            let handle = div()
                .w(44.0)
                .h(4.0)
                .bg(c.border_strong)
                .rounded(theme.radius.full)
                .build(arena);
            let handle_row = div()
                .row()
                .w_full()
                .py(2.0)
                .justify_center()
                .child(handle)
                .build(arena);
            sheet_children.push(handle_row);
        }

        if let Some((points, active_idx, base_act)) = self.snap_points {
            let mut chips = Vec::with_capacity(points.len());
            for (idx, &frac) in points.iter().enumerate() {
                let pct = (frac * 100.0).round() as i32;
                let active = idx == active_idx;
                chips.push(
                    Button::new(format!("{pct}%"))
                        .variant(if active {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .size(ControlSize::Sm)
                        .on_click(Action::from_id(base_act + idx as ActionId))
                        .build(arena, theme),
                );
            }
            let snap_bar = div()
                .row()
                .w_full()
                .items_center()
                .justify_center()
                .gap(theme.space.xs)
                .children(chips)
                .build(arena);
            sheet_children.push(snap_bar);
        }

        let close_btn = div()
            .row()
            .shrink_0()
            .items_center()
            .justify_center()
            .p(6.0)
            .rounded(theme.radius.sm)
            .hover_bg(c.hover)
            .on_click(Action::from_id(self.on_dismiss))
            .accessible(Accessible::new(AccessRole::Button, "Close"))
            .child(
                Icon::new(IconKind::Close)
                    .size(13.0)
                    .color(c.text_muted)
                    .build(arena, theme),
            )
            .build(arena);
        let hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(theme.space.sm)
            .children([
                text_weighted(
                    arena,
                    self.title,
                    c.text,
                    theme.type_scale.heading,
                    theme.font.heading_weight,
                ),
                close_btn,
            ])
            .build(arena);
        sheet_children.push(hdr);

        if let Some(desc) = self.description {
            sheet_children.push(text(arena, desc, c.text_muted, theme.type_scale.small));
        }

        if let Some((sid, max_h)) = self.scroll_body {
            let body = div()
                .col()
                .w_full()
                .h(max_h)
                .min_h(0.0)
                .gap(theme.space.sm)
                .scroll_y(sid)
                .children(self.children)
                .build(arena);
            sheet_children.push(body);
        } else {
            sheet_children.extend(self.children);
        }

        if !self.footer.is_empty() {
            sheet_children.push(
                div()
                    .row()
                    .w_full()
                    .justify_end()
                    .gap(theme.space.sm)
                    .children(self.footer)
                    .build(arena),
            );
        }
        sheet_children
    }

    /// Emits an inline preview drawer card inside a regular layout container.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let title_label = self.title.to_string();
        let max_w = self.max_width;
        let z = self.z_index;
        let sheet_children = self.build_panel_contents(arena, theme);
        let sheet = div()
            .col()
            .w_full()
            .max_w(max_w)
            .gap(theme.space.sm)
            .p(theme.space.lg)
            .bg(c.surface)
            .border(BORDER_W, c.border_strong)
            .rounded(theme.radius.lg)
            .box_shadow(theme.shadow.lg)
            .z_index(z)
            .accessible(Accessible::new(AccessRole::Dialog, title_label))
            .children(sheet_children)
            .build(arena);

        div()
            .col()
            .w_full()
            .items_center()
            .justify_end()
            .p(theme.space.md)
            .bg(Rgba::rgba8(0, 0, 0, 110))
            .rounded(theme.radius.lg)
            .child(sheet)
            .build(arena)
    }

    /// Emits a viewport-anchored spring-animated [`Drawer`] overlay that smoothly slides in AND out.
    pub fn build_animated(
        self,
        arena: &mut UiArena,
        theme: &EayTheme,
        open: bool,
        anim_id: u64,
    ) -> Option<NodeId> {
        let target = if open { 1.0 } else { 0.0 };
        let progress = arena.animate_spring(anim_id, target);
        if !open && progress <= 0.01 {
            return None;
        }
        let recede_key = anim_id.wrapping_add(0x9E37_79B9);
        let recede = arena.animate_spring(recede_key, if self.nested_open { 1.0 } else { 0.0 });
        let t = progress.clamp(0.0, 1.0);
        let slide_frac = (1.0 - progress).max(0.0);

        let c = &theme.colors;
        let dir = self.swipe_direction;
        let z = self.z_index;
        let is_modal = self.modal;
        let lock_dismiss = self.disable_pointer_dismissal;
        let on_dismiss = self.on_dismiss;
        let max_w = self.max_width;
        let side_w = self.side_width;
        let snap_h = self.snap_points.map(|(pts, idx, _)| {
            let frac = pts.get(idx).copied().unwrap_or(0.5).clamp(0.25, 0.92);
            let target_h = (arena.viewport_height.max(540.0) * frac).clamp(220.0, 680.0);
            arena.animate_spring(anim_id.wrapping_add(0x5A4A_0001), target_h)
        });

        let title_label = self.title.to_string();
        let sheet_children = self.build_panel_contents(arena, theme);
        let sheet_bg = if recede > 0.02 { c.surface } else { c.elevated };
        let mut sheet_b = div()
            .col()
            .gap(theme.space.sm)
            .p(theme.space.lg)
            .bg(sheet_bg)
            .border(BORDER_W, c.border_strong)
            .rounded(theme.radius.lg)
            .box_shadow(theme.shadow.lg)
            .opacity((0.35 + 0.65 * t).clamp(0.0, 1.0))
            .z_index(z + 2)
            .accessible(Accessible::new(AccessRole::Dialog, title_label).modal(open && is_modal))
            .children(sheet_children);
        if open {
            sheet_b = sheet_b.blocks_pointer();
        }

        let anchored_panel = match dir {
            DrawerSwipeDirection::Down => {
                let travel = 360.0 * slide_frac;
                let lift = recede * 22.0;
                if let Some(h) = snap_h {
                    sheet_b = sheet_b.h(h);
                }
                let sheet = sheet_b.w_full().max_w(max_w - recede * 28.0).build(arena);
                div()
                    .row()
                    .absolute()
                    .inset(None, Some(0.0), Some(-travel + lift + 12.0), Some(0.0))
                    .px(theme.space.lg)
                    .z_index(z + 2)
                    .child(div().grow(1.0).build(arena))
                    .child(sheet)
                    .child(div().grow(1.0).build(arena))
                    .build(arena)
            }
            DrawerSwipeDirection::Up => {
                let travel = 360.0 * slide_frac;
                let push = recede * 22.0;
                if let Some(h) = snap_h {
                    sheet_b = sheet_b.h(h);
                }
                let sheet = sheet_b.w_full().max_w(max_w - recede * 28.0).build(arena);
                div()
                    .row()
                    .absolute()
                    .inset(Some(-travel + push + 12.0), Some(0.0), None, Some(0.0))
                    .px(theme.space.lg)
                    .z_index(z + 2)
                    .child(div().grow(1.0).build(arena))
                    .child(sheet)
                    .child(div().grow(1.0).build(arena))
                    .build(arena)
            }
            DrawerSwipeDirection::Right => {
                let travel = (side_w + 32.0) * slide_frac;
                let shift = recede * 26.0;
                sheet_b
                    .absolute()
                    .w(side_w)
                    .inset(
                        Some(12.0 + recede * 10.0),
                        Some(-travel + shift + 12.0),
                        Some(12.0 + recede * 10.0),
                        None,
                    )
                    .build(arena)
            }
            DrawerSwipeDirection::Left => {
                let travel = (side_w + 32.0) * slide_frac;
                let shift = recede * 26.0;
                sheet_b
                    .absolute()
                    .w(side_w)
                    .inset(
                        Some(12.0 + recede * 10.0),
                        None,
                        Some(12.0 + recede * 10.0),
                        Some(-travel + shift + 12.0),
                    )
                    .build(arena)
            }
        };

        if !is_modal {
            return Some(anchored_panel);
        }
        if open {
            arena.set_focus_trap(anchored_panel);
            arena.set_modal_dismiss(Action::from_id(on_dismiss));
        }

        let mut scrim = div()
            .absolute()
            .inset_all(0.0)
            .w_full()
            .h_full()
            .bg(c.canvas.with_alpha(0.56 * t))
            .z_index(z);
        if open {
            scrim = scrim.blocks_pointer();
            if !lock_dismiss {
                scrim = scrim
                    .tab_stop(false)
                    .accessible(Accessible::new(AccessRole::Button, "Dismiss drawer"))
                    .on_click(Action::from_id(on_dismiss));
            }
        }

        Some(
            div()
                .absolute()
                .inset_all(0.0)
                .w_full()
                .h_full()
                .z_index(z)
                .children([scrim.build(arena), anchored_panel])
                .build(arena),
        )
    }
}
