//! Overlay and feedback components: [`Modal`], [`Toast`], and [`Tooltip`].

use std::borrow::Cow;

use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div, text};

use crate::{BORDER_W, Button, ButtonVariant, ControlSize, TINT_BANNER, TINT_BANNER_BORDER};

/// Default z-index for [`Modal`] dialog overlays (above `SplitDrawer` and `CommandPalette`).
pub const MODAL_Z_INDEX: i32 = 250;
/// Default z-index for [`Tooltip`] floating hints (above modals).
pub const TOOLTIP_Z_INDEX: i32 = 300;
/// Default [`Modal`] dialog width in logical pixels.
pub const MODAL_DEFAULT_WIDTH: f32 = 460.0;
/// Top offset for the centered [`Modal`] dialog in logical pixels.
const MODAL_TOP_OFFSET: f32 = 120.0;
/// Backdrop scrim opacity behind a [`Modal`].
const MODAL_BACKDROP_ALPHA: f32 = 0.58;

// ---------------------------------------------------------------------------
// Modal
// ---------------------------------------------------------------------------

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

// ---------------------------------------------------------------------------
// Toast
// ---------------------------------------------------------------------------

/// Semantic severity tone for [`Toast`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastTone {
    /// Informational notification using theme accent.
    #[default]
    Info,
    /// Positive / completed action notification.
    Success,
    /// Cautionary notification.
    Warning,
    /// Error / destructive notification.
    Danger,
}

/// Per-instance style overrides for [`Toast`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ToastStyle {
    /// Override background fill colour.
    pub bg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override accent indicator / title colour.
    pub accent: Option<Rgba>,
    /// Override message body text colour.
    pub fg: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override inner padding in logical pixels.
    pub padding: Option<f32>,
}

/// Fully resolved visual properties for [`Toast`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedToastStyle {
    /// Surface background colour.
    pub bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Semantic accent bar & title colour.
    pub accent: Rgba,
    /// Message text colour.
    pub fg: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Inner padding in logical pixels.
    pub padding: f32,
}

/// Pure style-resolution function for [`Toast`].
#[must_use]
pub fn resolve_toast_style(
    theme: &EayTheme,
    tone: ToastTone,
    overrides: ToastStyle,
) -> ResolvedToastStyle {
    let c = &theme.colors;
    let base_accent = match tone {
        ToastTone::Info => c.accent,
        ToastTone::Success => c.success,
        ToastTone::Warning => c.warning,
        ToastTone::Danger => c.danger,
    };
    let accent = overrides.accent.unwrap_or(base_accent);

    ResolvedToastStyle {
        bg: overrides
            .bg
            .unwrap_or_else(|| accent.with_alpha(TINT_BANNER)),
        border: overrides
            .border
            .unwrap_or_else(|| accent.with_alpha(TINT_BANNER_BORDER)),
        accent,
        fg: overrides.fg.unwrap_or(c.text_secondary),
        radius: overrides.radius.unwrap_or(theme.radius.md),
        padding: overrides.padding.unwrap_or(theme.space.md),
    }
}

/// Semantic status notification with title, message, and optional dismiss button.
#[derive(Debug, Clone)]
pub struct Toast<'a> {
    title: Cow<'a, str>,
    message: Cow<'a, str>,
    tone: ToastTone,
    on_dismiss: Option<ActionId>,
    width: Option<f32>,
    style: ToastStyle,
}

impl<'a> Toast<'a> {
    /// Creates a new informational [`Toast`].
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, message: impl Into<Cow<'a, str>>) -> Self {
        Self {
            title: title.into(),
            message: message.into(),
            tone: ToastTone::Info,
            on_dismiss: None,
            width: None,
            style: ToastStyle::default(),
        }
    }

    /// Sets the semantic [`ToastTone`] (`Info`, `Success`, `Warning`, `Danger`).
    #[must_use]
    pub fn tone(mut self, tone: ToastTone) -> Self {
        self.tone = tone;
        self
    }

    /// Attaches an optional dismiss action button.
    #[must_use]
    pub fn on_dismiss(mut self, action: ActionId) -> Self {
        self.on_dismiss = Some(action);
        self
    }

    /// Sets an explicit width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: ToastStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the toast notification into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_toast_style(theme, self.tone, self.style);
        let indicator = div()
            .w(3.0)
            .h(32.0)
            .bg(s.accent)
            .rounded(theme.radius.full)
            .build(arena);

        let title_node = text(arena, self.title, s.accent, theme.type_scale.body);
        let msg_node = text(arena, self.message, s.fg, theme.type_scale.small);
        let copy = div()
            .col()
            .grow(1.0)
            .gap(2.0)
            .children([title_node, msg_node])
            .build(arena);

        let mut row_children = vec![indicator, copy];
        if let Some(dismiss_act) = self.on_dismiss {
            let dismiss_btn = Button::new("Dismiss")
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Sm)
                .on_click(dismiss_act)
                .build(arena, theme);
            row_children.push(dismiss_btn);
        }

        let mut root = div()
            .row()
            .gap(theme.space.sm)
            .p(s.padding)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .children(row_children);

        if let Some(w) = self.width {
            root = root.w(w);
        }

        root.build(arena)
    }
}

// ---------------------------------------------------------------------------
// Tooltip
// ---------------------------------------------------------------------------

/// Placement of a [`Tooltip`] hint box relative to its trigger element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TooltipPlacement {
    /// Positioned above the trigger.
    #[default]
    Top,
    /// Positioned below the trigger.
    Bottom,
    /// Positioned to the left of the trigger.
    Left,
    /// Positioned to the right of the trigger.
    Right,
}

/// Per-instance style overrides for [`Tooltip`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TooltipStyle {
    /// Override tooltip background colour.
    pub bg: Option<Rgba>,
    /// Override tooltip text colour.
    pub fg: Option<Rgba>,
    /// Override tooltip border colour.
    pub border: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
    /// Override horizontal padding in logical pixels.
    pub pad_x: Option<f32>,
    /// Override vertical padding in logical pixels.
    pub pad_y: Option<f32>,
    /// Override text font size in logical pixels.
    pub font_size: Option<f32>,
    /// Override stacking z-index.
    pub z_index: Option<i32>,
}

/// Fully resolved visual properties for [`Tooltip`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedTooltipStyle {
    /// Tooltip background colour.
    pub bg: Rgba,
    /// Tooltip text colour.
    pub fg: Rgba,
    /// Tooltip border colour.
    pub border: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Horizontal padding in logical pixels.
    pub pad_x: f32,
    /// Vertical padding in logical pixels.
    pub pad_y: f32,
    /// Font size in logical pixels.
    pub font_size: f32,
    /// Stacking z-index layer.
    pub z_index: i32,
}

/// Pure style-resolution function for [`Tooltip`].
#[must_use]
pub fn resolve_tooltip_style(theme: &EayTheme, overrides: TooltipStyle) -> ResolvedTooltipStyle {
    let c = &theme.colors;
    ResolvedTooltipStyle {
        bg: overrides.bg.unwrap_or(c.accent),
        fg: overrides.fg.unwrap_or(c.on_accent),
        border: overrides.border.unwrap_or(c.border_strong),
        radius: overrides.radius.unwrap_or(theme.radius.sm),
        pad_x: overrides.pad_x.unwrap_or(theme.space.sm),
        pad_y: overrides.pad_y.unwrap_or(theme.space.xs),
        font_size: overrides.font_size.unwrap_or(theme.type_scale.caption),
        z_index: overrides.z_index.unwrap_or(TOOLTIP_Z_INDEX),
    }
}

/// Z-layered floating hint box anchored near a trigger element.
#[derive(Debug, Clone)]
pub struct Tooltip<'a> {
    content: Cow<'a, str>,
    trigger: NodeId,
    visible: bool,
    placement: TooltipPlacement,
    style: TooltipStyle,
}

impl<'a> Tooltip<'a> {
    /// Creates a new [`Tooltip`] anchoring `content` around `trigger`.
    #[must_use]
    pub fn new(content: impl Into<Cow<'a, str>>, trigger: NodeId) -> Self {
        Self {
            content: content.into(),
            trigger,
            visible: false,
            placement: TooltipPlacement::Top,
            style: TooltipStyle::default(),
        }
    }

    /// Controls whether the floating hint box is currently visible.
    #[must_use]
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// Sets the placement relative to the trigger (`Top`, `Bottom`, `Left`, `Right`).
    #[must_use]
    pub fn placement(mut self, placement: TooltipPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: TooltipStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the trigger + optional z-layered hint box into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        if !self.visible {
            return self.trigger;
        }

        let s = resolve_tooltip_style(theme, self.style);
        let hint_text = text(arena, self.content, s.fg, s.font_size);
        let bubble = div()
            .row()
            .px(s.pad_x)
            .py(s.pad_y)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .shadow_md()
            .z_index(s.z_index)
            .child(hint_text)
            .build(arena);

        match self.placement {
            TooltipPlacement::Top => div()
                .col()
                .gap(theme.space.xs)
                .children([bubble, self.trigger])
                .build(arena),
            TooltipPlacement::Bottom => div()
                .col()
                .gap(theme.space.xs)
                .children([self.trigger, bubble])
                .build(arena),
            TooltipPlacement::Left => div()
                .row()
                .gap(theme.space.xs)
                .children([bubble, self.trigger])
                .build(arena),
            TooltipPlacement::Right => div()
                .row()
                .gap(theme.space.xs)
                .children([self.trigger, bubble])
                .build(arena),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DRAWER_Z_INDEX, PALETTE_Z_INDEX, SELECT_Z_INDEX};

    #[test]
    fn overlay_z_index_layers_should_be_strictly_ordered() {
        const { assert!(DRAWER_Z_INDEX < SELECT_Z_INDEX) };
        const { assert!(SELECT_Z_INDEX < PALETTE_Z_INDEX) };
        const { assert!(PALETTE_Z_INDEX < MODAL_Z_INDEX) };
        const { assert!(MODAL_Z_INDEX < TOOLTIP_Z_INDEX) };
    }

    #[test]
    fn modal_should_set_scrim_dismiss_and_z_index() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();
        let body = text(
            &mut arena,
            "Confirm action?",
            t.colors.text_muted,
            t.type_scale.body,
        );
        let modal = Modal::new("Delete Workspace", 88)
            .description("This cannot be undone.")
            .child(body)
            .build(&mut arena, &t);

        assert!(arena.nodes[modal].style.position_absolute);
        assert_eq!(arena.nodes[modal].style.z_index, MODAL_Z_INDEX);
        let scrim = arena.nodes[modal].children[0];
        assert_eq!(arena.nodes[scrim].on_click, Some(88));
    }

    #[test]
    fn toast_should_resolve_semantic_tones() {
        let t = EayTheme::dark();
        assert_eq!(
            resolve_toast_style(&t, ToastTone::Info, ToastStyle::default()).accent,
            t.colors.accent
        );
        assert_eq!(
            resolve_toast_style(&t, ToastTone::Success, ToastStyle::default()).accent,
            t.colors.success
        );
        assert_eq!(
            resolve_toast_style(&t, ToastTone::Warning, ToastStyle::default()).accent,
            t.colors.warning
        );
        assert_eq!(
            resolve_toast_style(&t, ToastTone::Danger, ToastStyle::default()).accent,
            t.colors.danger
        );
    }

    #[test]
    fn tooltip_should_return_trigger_directly_when_hidden_and_layer_when_visible() {
        let mut arena = UiArena::default();
        let t = EayTheme::dark();
        let trig = Button::new("Hover me").build(&mut arena, &t);

        let hidden = Tooltip::new("Shortcut: Cmd+K", trig)
            .visible(false)
            .build(&mut arena, &t);
        assert_eq!(hidden, trig);

        let shown = Tooltip::new("Shortcut: Cmd+K", trig)
            .visible(true)
            .placement(TooltipPlacement::Top)
            .build(&mut arena, &t);
        assert_ne!(shown, trig);
        let bubble = arena.nodes[shown].children[0];
        assert_eq!(arena.nodes[bubble].style.z_index, TOOLTIP_Z_INDEX);
    }
}
