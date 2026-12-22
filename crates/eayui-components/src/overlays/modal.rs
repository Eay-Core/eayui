use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, BoxDecoration, EayTheme, NodeId, Rgba, UiArena, div,
    text, text_weighted,
};

#[cfg(doc)]
use crate::Button;
use crate::{BORDER_W, Icon, IconKind};

/// Default z-index for [`Modal`] dialog overlays (above `SplitDrawer` and `CommandPalette`).
pub const MODAL_Z_INDEX: i32 = 250;
/// Default [`Modal`] dialog width in logical pixels.
pub const MODAL_DEFAULT_WIDTH: f32 = 460.0;
/// Backdrop scrim opacity behind a [`Modal`].
const MODAL_BACKDROP_ALPHA: f32 = 0.58;

/// Per-instance style overrides for [`Modal`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ModalStyle {
    /// Override dialog surface background colour.
    pub bg: Option<Rgba>,
    /// Override dialog border colour.
    pub border: Option<Rgba>,
    /// Override backdrop scrim colour.
    pub scrim_bg: Option<Rgba>,
    /// Override dialog corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override inner padding in logical pixels.
    pub padding: Option<f32>,
    /// Override dialog width in logical pixels.
    pub width: Option<f32>,
    /// Override base z-index layer.
    pub z_index: Option<i32>,
}

/// Fully resolved visual properties for [`Modal`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedModalStyle {
    /// Dialog surface background colour.
    pub bg: Rgba,
    /// Dialog border colour.
    pub border: Rgba,
    /// Backdrop scrim fill colour.
    pub scrim_bg: Rgba,
    /// Dialog corner radius in logical pixels.
    pub radius: f32,
    /// Inner padding in logical pixels.
    pub padding: f32,
    /// Dialog width in logical pixels.
    pub width: f32,
    /// Base z-index for the scrim (dialog renders at `z_index + 1`).
    pub z_index: i32,
}

/// Pure style-resolution function for [`Modal`].
#[must_use]
pub fn resolve_modal_style(theme: &EayTheme, overrides: ModalStyle) -> ResolvedModalStyle {
    let c = &theme.colors;
    ResolvedModalStyle {
        bg: overrides.bg.unwrap_or(c.elevated),
        border: overrides.border.unwrap_or(c.border_strong),
        scrim_bg: overrides
            .scrim_bg
            .unwrap_or_else(|| c.canvas.with_alpha(MODAL_BACKDROP_ALPHA)),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
        padding: overrides.padding.unwrap_or(theme.space.lg),
        width: overrides.width.unwrap_or(MODAL_DEFAULT_WIDTH).max(240.0),
        z_index: overrides.z_index.unwrap_or(MODAL_Z_INDEX),
    }
}

/// Centered dialog overlay with backdrop scrim, title, body slot, footer actions, and spring motion.
#[derive(Debug, Clone)]
pub struct Modal<'a> {
    title: Cow<'a, str>,
    description: Option<Cow<'a, str>>,
    body: Vec<NodeId>,
    footer: Vec<NodeId>,
    show_close_button: bool,
    on_dismiss: ActionId,
    animated: bool,
    anim_id: Option<u64>,
    style: ModalStyle,
    decoration: Option<BoxDecoration>,
}

impl<'a> Modal<'a> {
    /// Creates a new [`Modal`] with a title and dismissal [`ActionId`] (used on scrim and close button).
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, on_dismiss: impl Into<Action>) -> Self {
        Self {
            title: title.into(),
            description: None,
            body: Vec::new(),
            footer: Vec::new(),
            show_close_button: true,
            on_dismiss: on_dismiss.into().id(),
            animated: true,
            anim_id: None,
            style: ModalStyle::default(),
            decoration: None,
        }
    }

    /// Sets an optional muted description below the modal title.
    #[must_use]
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Toggles the top-right close (`×`) button in the modal header (default `true`).
    #[must_use]
    pub fn show_close_button(mut self, show: bool) -> Self {
        self.show_close_button = show;
        self
    }

    /// Appends a single child node into the modal body slot.
    #[must_use]
    pub fn child(mut self, node: NodeId) -> Self {
        self.body.push(node);
        self
    }

    /// Appends multiple child nodes into the modal body slot.
    #[must_use]
    pub fn children(mut self, nodes: impl IntoIterator<Item = NodeId>) -> Self {
        self.body.extend(nodes);
        self
    }

    /// Appends a footer action node (e.g. a [`Button`]) into the modal footer row.
    #[must_use]
    pub fn footer_action(mut self, node: NodeId) -> Self {
        self.footer.push(node);
        self
    }

    /// Appends multiple footer action nodes.
    #[must_use]
    pub fn footer_actions(mut self, nodes: impl IntoIterator<Item = NodeId>) -> Self {
        self.footer.extend(nodes);
        self
    }

    /// Overrides the modal dialog width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.style.width = Some(width);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: ModalStyle) -> Self {
        self.style = style;
        self
    }

    /// Applies a CSS/Flutter-style [`BoxDecoration`] to the inner dialog panel (e.g., frosted
    /// glass backdrop blur, gradient surface, layered shadows, or accent borders).
    #[must_use]
    pub fn decoration(mut self, decoration: BoxDecoration) -> Self {
        self.decoration = Some(decoration);
        self
    }

    /// Enables or disables GPU spring zoom/fade entrance when built directly (default `true`).
    #[must_use]
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    /// Sets an explicit animation key for spring entrance transitions.
    #[must_use]
    pub fn anim_id(mut self, anim_id: u64) -> Self {
        self.anim_id = Some(anim_id);
        self
    }

    /// Emits the modal overlay tree into `arena` with smooth GPU spring entrance.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let progress = if self.animated {
            let key = 0x4D4F_444C_0000_0000 ^ self.anim_id.unwrap_or(self.on_dismiss);
            arena.animate_spring_from(key, 0.0, 1.0).clamp(0.0, 1.05)
        } else {
            1.0
        };
        self.build_with_progress(arena, theme, progress, true)
    }

    /// Emits a spring-animated modal overlay that smoothly enters AND exits (`None` once settled closed).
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
        Some(self.build_with_progress(arena, theme, progress.clamp(0.0, 1.05), open))
    }

    fn build_with_progress(
        self,
        arena: &mut UiArena,
        theme: &EayTheme,
        progress: f32,
        interactive: bool,
    ) -> NodeId {
        let title_label = self.title.to_string();
        let s = resolve_modal_style(theme, self.style);
        let c = &theme.colors;
        let t = progress.clamp(0.0, 1.0);
        let lift_y = (1.0 - progress) * 18.0;

        let title_node = text_weighted(
            arena,
            self.title,
            c.text,
            theme.type_scale.heading,
            theme.font.heading_weight,
        );
        let mut header_row_items = vec![title_node, div().grow(1.0).build(arena)];
        if self.show_close_button {
            let close_btn = div()
                .row()
                .items_center()
                .justify_center()
                .shrink_0()
                .w(28.0)
                .h(28.0)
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
            header_row_items.push(close_btn);
        }
        let header_top = div()
            .row()
            .w_full()
            .items_center()
            .gap(theme.space.sm)
            .children(header_row_items)
            .build(arena);

        let mut header_items = vec![header_top];
        if let Some(desc) = self.description {
            header_items.push(text(arena, desc, c.text_muted, theme.type_scale.small));
        }
        let header = div()
            .col()
            .w_full()
            .shrink_0()
            .gap(theme.space.xs)
            .children(header_items)
            .build(arena);

        let body_scroll_id = self.on_dismiss ^ 0x4D4F_4441_4C5F_5343;
        let mut dialog_children = vec![header];
        if !self.body.is_empty() {
            let body_col = div()
                .col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll_y(body_scroll_id)
                .gap(theme.space.sm)
                .children(self.body)
                .build(arena);
            dialog_children.push(body_col);
        }
        if !self.footer.is_empty() {
            let footer_sep = div()
                .w_full()
                .h(BORDER_W)
                .shrink_0()
                .bg(c.border)
                .build(arena);
            let mut footer_items = vec![div().grow(1.0).build(arena)];
            footer_items.extend(self.footer);
            let footer_row = div()
                .row()
                .w_full()
                .shrink_0()
                .items_center()
                .gap(theme.space.sm)
                .children(footer_items)
                .build(arena);
            dialog_children.push(footer_sep);
            dialog_children.push(footer_row);
        }

        let scale = 0.94 + 0.06 * progress;
        let mut dialog_builder = div()
            .col()
            .gap(theme.space.md)
            .p(s.padding)
            .w(arena.fit_width(s.width, 16.0))
            .max_h_percent(100.0)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .box_shadow(theme.shadow.lg)
            .opacity(t)
            .scale(scale)
            .translate(0.0, lift_y)
            .accessible(Accessible::new(AccessRole::Dialog, title_label).modal(interactive))
            .children(dialog_children);
        if interactive {
            dialog_builder = dialog_builder.blocks_pointer();
        }
        if let Some(deco) = self.decoration {
            dialog_builder = dialog_builder.decoration(deco);
        }
        let dialog = dialog_builder.build(arena);
        if interactive {
            // Trap Tab inside the panel (not the dismiss scrim); Esc → on_dismiss.
            arena.set_focus_trap(dialog);
            arena.set_modal_dismiss(Action::from_id(self.on_dismiss));
        }

        let centered = div()
            .row()
            .absolute()
            .inset_all(0.0)
            .w_full()
            .h_full()
            .items_center()
            .justify_center()
            .px(theme.space.xl)
            .py(theme.space.lg)
            .z_index(1)
            .child(dialog)
            .build(arena);

        let mut scrim = div()
            .absolute()
            .inset_all(0.0)
            .w_full()
            .h_full()
            .bg(s.scrim_bg.with_alpha(s.scrim_bg.a * t));
        if interactive {
            scrim = scrim
                .blocks_pointer()
                .tab_stop(false)
                .accessible(Accessible::new(AccessRole::Button, "Dismiss dialog"))
                .on_click(Action::from_id(self.on_dismiss));
        }

        div()
            .absolute()
            .inset_all(0.0)
            .w_full()
            .h_full()
            .z_index(s.z_index)
            .children([scrim.build(arena), centered])
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DataTable, TableColumn, TableRow};
    use eayui_core::layout::compute_layout;
    use eayui_core::text::TextEngine;

    #[test]
    fn data_table_sticky_header_inside_modal_stays_above_modal_in_paint_order() {
        let mut arena = UiArena::default();
        let theme = EayTheme::default();
        let mut text_engine = TextEngine::new();

        let cols = [TableColumn::new("Name"), TableColumn::new("Role")];
        let rows = [TableRow::new(["Alice", "Admin"])];
        let table = DataTable::new(cols, rows)
            .sticky_header(180.0, 10)
            .build(&mut arena, &theme);

        let modal = Modal::new("Members", Action::from_id(500))
            .child(table)
            .build(&mut arena, &theme);
        let root = div().w(800.0).h(600.0).child(modal).build(&mut arena);

        compute_layout(&mut arena, root, 800.0, 600.0, &mut text_engine).expect("layout");

        let modal_z = arena.nodes[modal].effective_z;
        let modal_pos = arena
            .paint_order
            .iter()
            .position(|&id| id == modal)
            .expect("modal in paint_order");
        let table_pos = arena
            .paint_order
            .iter()
            .position(|&id| id == table)
            .expect("table in paint_order");
        assert!(
            arena.nodes[table].effective_z > modal_z,
            "table effective_z ({}) must exceed modal_z ({modal_z})",
            arena.nodes[table].effective_z
        );
        assert!(table_pos > modal_pos, "table must paint after modal");
        // Verify every descendant of the table (including sticky header) stays above the modal.
        let mut stack = vec![table];
        while let Some(id) = stack.pop() {
            assert!(
                arena.nodes[id].effective_z > modal_z,
                "descendant {id} effective_z ({}) must exceed modal_z ({modal_z})",
                arena.nodes[id].effective_z
            );
            let pos = arena
                .paint_order
                .iter()
                .position(|&n| n == id)
                .expect("descendant in paint_order");
            assert!(pos > modal_pos, "descendant {id} must paint after modal");
            stack.extend_from_slice(&arena.nodes[id].children);
        }
    }

    #[test]
    fn modal_with_tall_body_keeps_close_and_footer_inside_viewport_and_scrolls() {
        let mut arena = UiArena::default();
        let theme = EayTheme::default();
        let mut text_engine = TextEngine::new();

        let tall_body = div().w_full().h(1200.0).shrink_0().build(&mut arena);
        let save_btn = div()
            .w(80.0)
            .h(32.0)
            .on_click(Action::from_id(777))
            .build(&mut arena);
        let modal = Modal::new("Long Form", Action::from_id(501))
            .child(tall_body)
            .footer_action(save_btn)
            .build(&mut arena, &theme);
        let root = div().w(800.0).h(600.0).child(modal).build(&mut arena);

        compute_layout(&mut arena, root, 800.0, 600.0, &mut text_engine).expect("layout");

        let save_b = arena.nodes[save_btn].computed_bounds;
        assert!(
            save_b.y >= 0.0 && save_b.y + save_b.height <= 600.0,
            "Save button must stay inside 600px viewport, got {:?}",
            save_b
        );
        // Close button carries on_dismiss (501) inside the dialog header.
        let close_b = arena
            .nodes
            .iter()
            .find(|n| {
                n.on_click == Some(501)
                    && n.computed_bounds.width < 100.0
                    && n.computed_bounds.height < 100.0
            })
            .expect("close button")
            .computed_bounds;
        assert!(
            close_b.y >= 0.0 && close_b.y + close_b.height <= 600.0,
            "Close button must stay inside 600px viewport, got {:?}",
            close_b
        );
        // Body scroll container must have positive max_scroll_y.
        assert!(
            arena
                .nodes
                .iter()
                .any(|n| n.style.scroll_id.is_some() && n.max_scroll_y > 500.0),
            "tall modal body must scroll"
        );
    }
}
