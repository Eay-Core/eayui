use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text,
    text_semibold,
};

use crate::{BORDER_W, Icon, IconKind};

/// Default z-index for [`Sheet`] overlays (above sidebars, below modals).
pub const SHEET_Z_INDEX: i32 = 220;
/// Default backdrop scrim opacity behind a [`Sheet`].
const SHEET_BACKDROP_ALPHA: f32 = 0.52;
/// Default side-sheet width in logical pixels.
pub const SHEET_DEFAULT_WIDTH: f32 = 380.0;
/// Default top/bottom sheet height in logical pixels.
pub const SHEET_DEFAULT_HEIGHT: f32 = 280.0;

/// Viewport edge from which a [`Sheet`] anchors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SheetSide {
    /// Anchored to the right edge of the viewport (default).
    #[default]
    Right,
    /// Anchored to the left edge of the viewport.
    Left,
    /// Anchored to the top edge of the viewport.
    Top,
    /// Anchored to the bottom edge of the viewport.
    Bottom,
}

/// Per-instance style overrides for [`Sheet`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SheetStyle {
    /// Override sheet panel background colour.
    pub bg: Option<Rgba>,
    /// Override sheet panel border colour.
    pub border: Option<Rgba>,
    /// Override backdrop scrim colour.
    pub scrim_bg: Option<Rgba>,
    /// Override inner padding in logical pixels.
    pub padding: Option<f32>,
    /// Override panel thickness (width for Left/Right, height for Top/Bottom).
    pub extent: Option<f32>,
    /// Override base z-index layer.
    pub z_index: Option<i32>,
}

/// Fully resolved visual properties for [`Sheet`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedSheetStyle {
    /// Panel surface background colour.
    pub bg: Rgba,
    /// Panel hairline border colour.
    pub border: Rgba,
    /// Backdrop scrim colour.
    pub scrim_bg: Rgba,
    /// Inner padding in logical pixels.
    pub padding: f32,
    /// Panel width (Left/Right) or height (Top/Bottom).
    pub extent: f32,
    /// Base z-index for the backdrop scrim (`panel` uses `z_index + 1`).
    pub z_index: i32,
}

/// Pure style-resolution function for [`Sheet`].
#[must_use]
pub fn resolve_sheet_style(
    theme: &EayTheme,
    side: SheetSide,
    overrides: SheetStyle,
) -> ResolvedSheetStyle {
    let c = &theme.colors;
    let default_extent = match side {
        SheetSide::Left | SheetSide::Right => SHEET_DEFAULT_WIDTH,
        SheetSide::Top | SheetSide::Bottom => SHEET_DEFAULT_HEIGHT,
    };
    ResolvedSheetStyle {
        bg: overrides.bg.unwrap_or(c.elevated),
        border: overrides.border.unwrap_or(c.border_strong),
        scrim_bg: overrides
            .scrim_bg
            .unwrap_or_else(|| c.canvas.with_alpha(SHEET_BACKDROP_ALPHA)),
        padding: overrides.padding.unwrap_or(theme.space.lg),
        extent: overrides.extent.unwrap_or(default_extent).max(200.0),
        z_index: overrides.z_index.unwrap_or(SHEET_Z_INDEX),
    }
}

/// Edge-anchored slide-over [`Sheet`] panel supporting all four viewport sides
/// (`Left`, `Right`, `Top`, `Bottom`), backdrop dismissal, body content, and footer actions.
#[derive(Debug, Clone)]
pub struct Sheet<'a> {
    title: Cow<'a, str>,
    description: Option<Cow<'a, str>>,
    side: SheetSide,
    body: Vec<NodeId>,
    footer: Vec<NodeId>,
    on_dismiss: ActionId,
    animated: bool,
    anim_id: Option<u64>,
    style: SheetStyle,
}

impl<'a> Sheet<'a> {
    /// Creates a new right-anchored [`Sheet`] with `title` and `on_dismiss` action.
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, on_dismiss: impl Into<Action>) -> Self {
        Self {
            title: title.into(),
            description: None,
            side: SheetSide::Right,
            body: Vec::new(),
            footer: Vec::new(),
            on_dismiss: on_dismiss.into().id(),
            animated: true,
            anim_id: None,
            style: SheetStyle::default(),
        }
    }

    /// Sets the anchor edge (`Left`, `Right`, `Top`, or `Bottom`).
    #[must_use]
    pub fn side(mut self, side: SheetSide) -> Self {
        self.side = side;
        self
    }

    /// Sets an optional muted description under the title.
    #[must_use]
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Appends a child node to the sheet body.
    #[must_use]
    pub fn child(mut self, node: NodeId) -> Self {
        self.body.push(node);
        self
    }

    /// Appends multiple child nodes to the sheet body.
    #[must_use]
    pub fn children(mut self, nodes: impl IntoIterator<Item = NodeId>) -> Self {
        self.body.extend(nodes);
        self
    }

    /// Appends footer action buttons (e.g. Cancel / Save).
    #[must_use]
    pub fn footer_actions(mut self, actions: impl IntoIterator<Item = NodeId>) -> Self {
        self.footer.extend(actions);
        self
    }

    /// Overrides the panel width (for `Left`/`Right`) or height (for `Top`/`Bottom`).
    #[must_use]
    pub fn extent(mut self, extent: f32) -> Self {
        self.style.extent = Some(extent);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: SheetStyle) -> Self {
        self.style = style;
        self
    }

    /// Enables or disables GPU spring slide-in when built directly (default `true`).
    #[must_use]
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }

    /// Sets an explicit animation key for spring slide-in transitions.
    #[must_use]
    pub fn anim_id(mut self, anim_id: u64) -> Self {
        self.anim_id = Some(anim_id);
        self
    }

    /// Emits the full-viewport scrim and edge-anchored sheet panel into `arena` with smooth spring slide-in.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let progress = if self.animated {
            let key = 0x5348_4554_0000_0000 ^ self.anim_id.unwrap_or(self.on_dismiss);
            arena.animate_spring_from(key, 0.0, 1.0).clamp(0.0, 1.02)
        } else {
            1.0
        };
        self.build_with_progress(arena, theme, progress, true)
    }

    /// Emits a spring-animated [`Sheet`] overlay that smoothly slides in and out from its anchor edge.
    pub fn build_animated(
        self,
        arena: &mut UiArena,
        theme: &EayTheme,
        open: bool,
        anim_id: u64,
    ) -> Option<NodeId> {
        let progress = arena.animate_spring(
            0x5348_4554_0000_0000 ^ anim_id,
            if open { 1.0 } else { 0.0 },
        );
        if !open && progress <= 0.01 {
            return None;
        }
        Some(self.build_with_progress(arena, theme, progress.clamp(0.0, 1.02), open))
    }

    fn build_with_progress(
        self,
        arena: &mut UiArena,
        theme: &EayTheme,
        progress: f32,
        interactive: bool,
    ) -> NodeId {
        let title_label = self.title.to_string();
        let s = resolve_sheet_style(theme, self.side, self.style);
        let c = &theme.colors;
        let t = progress.clamp(0.0, 1.0);
        let rem = (1.0 - progress).max(0.0);
        let extent_w = arena.fit_width(s.extent, 24.0);
        let (dx, dy) = match self.side {
            SheetSide::Right => (extent_w * rem, 0.0),
            SheetSide::Left => (-extent_w * rem, 0.0),
            SheetSide::Top => (0.0, -s.extent * rem),
            SheetSide::Bottom => (0.0, s.extent * rem),
        };

        let mut title_parts = vec![text_semibold(
            arena,
            self.title,
            c.text,
            theme.type_scale.heading,
        )];
        if let Some(desc) = self.description {
            title_parts.push(text(arena, desc, c.text_muted, theme.type_scale.small));
        }
        let title_col = div()
            .col()
            .grow(1.0)
            .gap(theme.space.xs)
            .children(title_parts)
            .build(arena);

        let close_icon = Icon::new(IconKind::Close)
            .size(14.0)
            .color(c.text_muted)
            .build(arena, theme);
        let close_btn = div()
            .row()
            .items_center()
            .justify_center()
            .p(6.0)
            .rounded(theme.radius.sm)
            .hover_bg(c.hover)
            .on_click(Action::from_id(self.on_dismiss))
            .accessible(Accessible::new(AccessRole::Button, "Close"))
            .child(close_icon)
            .build(arena);

        let header = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(theme.space.sm)
            .children([title_col, close_btn])
            .build(arena);

        let body = div()
            .col()
            .w_full()
            .grow(1.0)
            .gap(theme.space.sm)
            .children(self.body)
            .build(arena);

        let mut panel_children = vec![header, body];
        if !self.footer.is_empty() {
            panel_children.push(
                div()
                    .row()
                    .w_full()
                    .justify_end()
                    .gap(theme.space.sm)
                    .children(self.footer)
                    .build(arena),
            );
        }

        let mut panel = div()
            .col()
            .gap(theme.space.md)
            .p(s.padding)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .box_shadow(theme.shadow.lg)
            .opacity((0.35 + 0.65 * t).clamp(0.0, 1.0))
            .scale(0.985 + 0.015 * t)
            .translate(dx, dy)
            .absolute()
            .z_index(s.z_index + 1);

        panel = match self.side {
            SheetSide::Right => panel
                .w(extent_w)
                .inset(Some(0.0), Some(0.0), Some(0.0), None),
            SheetSide::Left => panel
                .w(extent_w)
                .inset(Some(0.0), None, Some(0.0), Some(0.0)),
            SheetSide::Top => panel
                .h(s.extent)
                .inset(Some(0.0), Some(0.0), None, Some(0.0)),
            SheetSide::Bottom => panel
                .h(s.extent)
                .inset(None, Some(0.0), Some(0.0), Some(0.0)),
        };
        if interactive {
            panel = panel.blocks_pointer();
        }
        let panel_node = panel
            .accessible(Accessible::new(AccessRole::Dialog, title_label).modal(interactive))
            .children(panel_children)
            .build(arena);
        if interactive {
            arena.set_focus_trap(panel_node);
            arena.set_modal_dismiss(Action::from_id(self.on_dismiss));
        }

        let mut scrim = div()
            .absolute()
            .inset_all(0.0)
            .w_full()
            .h_full()
            .bg(s.scrim_bg.with_alpha(s.scrim_bg.a * t))
            .z_index(s.z_index);
        if interactive {
            scrim = scrim
                .blocks_pointer()
                .tab_stop(false)
                .on_click(Action::from_id(self.on_dismiss));
        }

        div()
            .absolute()
            .inset_all(0.0)
            .w_full()
            .h_full()
            .z_index(s.z_index)
            .children([scrim.build(arena), panel_node])
            .build(arena)
    }
}
