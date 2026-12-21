//! A slide-over split drawer overlay with backdrop dimming and a scrollable body.

use crate::{BORDER_W, Button, ButtonVariant, ControlSize};
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, ScrollId, UiArena, div, text,
};

/// Default z-index for the drawer overlay layer.
pub const DRAWER_Z_INDEX: i32 = 100;
/// Default drawer panel width in logical pixels.
pub const DRAWER_DEFAULT_WIDTH: f32 = 380.0;
/// Backdrop scrim opacity behind the drawer panel.
const BACKDROP_ALPHA: f32 = 0.45;

/// Side from which [`split_drawer`] enters the viewport.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawerSide {
    /// Anchored to the right edge of the viewport.
    Right,
    /// Anchored to the left edge of the viewport.
    Left,
}

/// Configuration for [`split_drawer`].
pub struct SplitDrawer<'a> {
    title: &'a str,
    subtitle: Option<&'a str>,
    side: DrawerSide,
    width: f32,
    scroll_id: Option<ScrollId>,
    on_close: ActionId,
    content: Vec<NodeId>,
}

impl<'a> SplitDrawer<'a> {
    /// Create a new right-anchored drawer with a title and close action.
    pub fn new(title: &'a str, on_close: impl Into<Action>) -> Self {
        Self {
            title,
            subtitle: None,
            side: DrawerSide::Right,
            width: DRAWER_DEFAULT_WIDTH,
            scroll_id: None,
            on_close: on_close.into().id(),
            content: Vec::new(),
        }
    }

    /// Optional subtitle shown beneath the drawer title.
    pub fn subtitle(mut self, subtitle: &'a str) -> Self {
        self.subtitle = Some(subtitle);
        self
    }

    /// Anchor the drawer to the left or right edge of the viewport.
    pub fn side(mut self, side: DrawerSide) -> Self {
        self.side = side;
        self
    }

    /// Set the panel width in logical pixels.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Enable vertical scrolling for the drawer body using the given [`ScrollId`].
    pub fn scroll_y(mut self, scroll_id: ScrollId) -> Self {
        self.scroll_id = Some(scroll_id);
        self
    }

    /// Append a child node to the drawer body.
    pub fn child(mut self, node: NodeId) -> Self {
        self.content.push(node);
        self
    }

    /// Append multiple child nodes to the drawer body.
    pub fn children(mut self, nodes: impl IntoIterator<Item = NodeId>) -> Self {
        self.content.extend(nodes);
        self
    }

    /// Build the overlay node (backdrop scrim + anchored drawer panel) at full open progress.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        self.build_with_progress(arena, theme, 1.0, true)
    }

    /// Build a spring-animated split drawer overlay that smoothly slides in and out.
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
        let c = &theme.colors;
        let t = progress.clamp(0.0, 1.0);
        let travel = (self.width + 24.0) * (1.0 - progress).max(0.0);

        let title_node = text(arena, self.title, c.text, theme.type_scale.title);
        let mut title_col_items = vec![title_node];
        if let Some(sub) = self.subtitle {
            title_col_items.push(text(arena, sub, c.text_muted, theme.type_scale.small));
        }

        let title_col = div()
            .col()
            .gap(theme.space.xs)
            .grow(1.0)
            .children(title_col_items)
            .build(arena);

        let close_btn = Button::new("Close")
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .on_click(Action::from_id(self.on_close))
            .build(arena, theme);

        let header = div()
            .row()
            .gap(theme.space.sm)
            .py(theme.space.xs)
            .children([title_col, close_btn])
            .build(arena);

        let mut body_builder = div()
            .col()
            .gap(theme.space.sm)
            .grow(1.0)
            .children(self.content);
        if let Some(sid) = self.scroll_id {
            body_builder = body_builder.scroll_y(sid);
        }
        let body = body_builder.build(arena);

        let mut panel_builder = div()
            .col()
            .gap(theme.space.md)
            .p(theme.space.lg)
            .w(self.width)
            .bg(c.elevated)
            .border(BORDER_W, c.border_strong)
            .absolute()
            .z_index(DRAWER_Z_INDEX + 1);

        panel_builder = match self.side {
            DrawerSide::Right => panel_builder.inset(Some(0.0), Some(-travel), Some(0.0), None),
            DrawerSide::Left => panel_builder.inset(Some(0.0), None, Some(0.0), Some(-travel)),
        };

        if interactive {
            panel_builder = panel_builder.blocks_pointer();
        }
        let panel = panel_builder
            .accessible(Accessible::new(AccessRole::Dialog, self.title).modal(interactive))
            .children([header, body])
            .build(arena);
        if interactive {
            arena.set_focus_trap(panel);
            arena.set_modal_dismiss(Action::from_id(self.on_close));
        }

        // Full-viewport scrim that dismisses the drawer when clicked outside the panel.
        let mut scrim = div()
            .absolute()
            .inset_all(0.0)
            .w_full()
            .h_full()
            .bg(c.canvas.with_alpha(BACKDROP_ALPHA * t))
            .z_index(DRAWER_Z_INDEX);
        if interactive {
            scrim = scrim
                .blocks_pointer()
                .on_click(Action::from_id(self.on_close));
        }

        div()
            .absolute()
            .inset_all(0.0)
            .w_full()
            .h_full()
            .z_index(DRAWER_Z_INDEX)
            .children([scrim.build(arena), panel])
            .build(arena)
    }
}

/// Convenience constructor for a right-anchored [`SplitDrawer`].
pub fn split_drawer(
    arena: &mut UiArena,
    theme: &EayTheme,
    title: &str,
    on_close: impl Into<Action>,
    content: impl IntoIterator<Item = NodeId>,
) -> NodeId {
    let on_close = on_close.into().id();
    SplitDrawer::new(title, Action::from_id(on_close))
        .children(content)
        .build(arena, theme)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_drawer_should_set_overlay_z_index_and_close_action() {
        let mut arena = UiArena::default();
        let theme = EayTheme::default();
        let body_text = text(&mut arena, "Inspector details", theme.colors.text, 13.0);

        let drawer = SplitDrawer::new("Details", Action::from_id(77))
            .subtitle("Read-only preview")
            .child(body_text)
            .build(&mut arena, &theme);

        assert!(arena.nodes[drawer].style.position_absolute);
        assert_eq!(arena.nodes[drawer].style.z_index, DRAWER_Z_INDEX);
        assert_eq!(arena.nodes[drawer].children.len(), 2);

        let scrim = arena.nodes[drawer].children[0];
        assert_eq!(arena.nodes[scrim].on_click, Some(77));
    }
}
