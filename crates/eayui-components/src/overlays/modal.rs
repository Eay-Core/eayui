use std::borrow::Cow;

use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div, text};

use crate::{BORDER_W, Button, ButtonVariant, ControlSize};

/// Default z-index for [`Modal`] dialog overlays (above `SplitDrawer` and `CommandPalette`).
pub const MODAL_Z_INDEX: i32 = 250;
/// Default [`Modal`] dialog width in logical pixels.
pub const MODAL_DEFAULT_WIDTH: f32 = 460.0;
/// Top offset for the centered [`Modal`] dialog in logical pixels.
const MODAL_TOP_OFFSET: f32 = 120.0;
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

/// Centered dialog overlay with backdrop scrim, title, body slot, footer actions, and dismissal.
#[derive(Debug, Clone)]
pub struct Modal<'a> {
    title: Cow<'a, str>,
    description: Option<Cow<'a, str>>,
    body: Vec<NodeId>,
    footer: Vec<NodeId>,
    on_dismiss: ActionId,
    style: ModalStyle,
}

impl<'a> Modal<'a> {
    /// Creates a new [`Modal`] with a title and dismissal [`ActionId`] (used on scrim and close button).
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, on_dismiss: ActionId) -> Self {
        Self {
            title: title.into(),
            description: None,
            body: Vec::new(),
            footer: Vec::new(),
            on_dismiss,
            style: ModalStyle::default(),
        }
    }

    /// Sets an optional muted description below the modal title.
    #[must_use]
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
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

    /// Emits the modal overlay tree into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_modal_style(theme, self.style);
        let c = &theme.colors;

        let title_node = text(arena, self.title, c.text, theme.type_scale.heading);
        let close_btn = Button::new("Close")
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .on_click(self.on_dismiss)
            .build(arena, theme);
        let header_top = div()
            .row()
            .children([title_node, div().grow(1.0).build(arena), close_btn])
            .build(arena);

        let mut header_items = vec![header_top];
        if let Some(desc) = self.description {
            header_items.push(text(arena, desc, c.text_muted, theme.type_scale.small));
        }
        let header = div()
            .col()
            .gap(theme.space.xs)
            .children(header_items)
            .build(arena);

        let mut dialog_children = vec![header];
        if !self.body.is_empty() {
            let body_col = div()
                .col()
                .gap(theme.space.sm)
                .children(self.body)
                .build(arena);
            dialog_children.push(body_col);
        }
        if !self.footer.is_empty() {
            let mut footer_items = vec![div().grow(1.0).build(arena)];
            footer_items.extend(self.footer);
            let footer_row = div()
                .row()
                .gap(theme.space.sm)
                .children(footer_items)
                .build(arena);
            dialog_children.push(footer_row);
        }

        let dialog = div()
            .col()
            .gap(theme.space.md)
            .p(s.padding)
            .w(s.width)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .shadow_lg()
            .z_index(s.z_index + 1)
            .children(dialog_children)
            .build(arena);

        let centered = div()
            .row()
            .absolute()
            .inset(Some(MODAL_TOP_OFFSET), Some(0.0), None, Some(0.0))
            .px(theme.space.xl)
            .z_index(s.z_index + 1)
            .child(div().grow(1.0).build(arena))
            .child(dialog)
            .child(div().grow(1.0).build(arena))
            .build(arena);

        let scrim = div()
            .absolute()
            .inset_all(0.0)
            .bg(s.scrim_bg)
            .z_index(s.z_index)
            .on_click(self.on_dismiss)
            .build(arena);

        div()
            .absolute()
            .inset_all(0.0)
            .z_index(s.z_index)
            .children([scrim, centered])
            .build(arena)
    }
}

