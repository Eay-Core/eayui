//! File and image [`Attachment`] component system with composable slots, upload states,
//! GPU title shimmer, vertical/horizontal orientations, full-card [`AttachmentTrigger`],
//! and scrollable snapping [`AttachmentGroup`].

mod group;
mod parts;

pub use group::{AttachmentAction, AttachmentActions, AttachmentGroup, AttachmentTrigger};
pub use parts::{AttachmentContent, AttachmentDescription, AttachmentMedia, AttachmentTitle};

use std::borrow::Cow;

use eayui_core::{
    Action, ActionId, BoxDecoration, EayTheme, ImageId, NodeId, Rgba, UiArena, decorate_node, div,
};

use crate::{BORDER_W, IconKind};

/// Upload lifecycle state of an [`Attachment`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AttachmentState {
    /// Queued or awaiting upload start.
    Idle,
    /// Actively uploading bytes; shimmers the title and shows progress emphasis.
    Uploading,
    /// Post-upload processing (e.g. indexing or thumbnailing); shimmers the title.
    Processing,
    /// Upload or validation failed; switches to destructive styling.
    Error,
    /// Upload complete and ready (default).
    #[default]
    Done,
}

impl AttachmentState {
    /// Returns `true` when the attachment is actively in progress (`Uploading` or `Processing`).
    #[must_use]
    pub const fn is_loading(self) -> bool {
        matches!(self, Self::Uploading | Self::Processing)
    }
}

/// Visual size tier for an [`Attachment`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AttachmentSize {
    /// Comfortable default card size (`default`).
    #[default]
    Default,
    /// Compact attachment card (`sm`).
    Sm,
    /// Extra-compact chip-like attachment (`xs`).
    Xs,
}

/// Layout orientation for an [`Attachment`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AttachmentOrientation {
    /// Media beside content and actions (`horizontal`).
    #[default]
    Horizontal,
    /// Media stacked above content and actions (`vertical`).
    Vertical,
}

/// Visual treatment for [`AttachmentMedia`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AttachmentMediaVariant {
    /// Framed icon container (`icon`).
    #[default]
    Icon,
    /// Clipped rounded image preview (`image`).
    Image,
}

/// Per-instance style overrides for [`Attachment`].
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AttachmentStyle {
    /// Override card background colour.
    pub bg: Option<Rgba>,
    /// Override hover background colour when a trigger is attached.
    pub hover_bg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Resolved layout and colour metrics produced by [`resolve_attachment_style`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedAttachmentStyle {
    /// Resting surface background colour.
    pub bg: Rgba,
    /// Hover background colour when interactive.
    pub hover_bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
    /// Horizontal inner padding.
    pub pad_x: f32,
    /// Vertical inner padding.
    pub pad_y: f32,
    /// Flex gap between media, content, and actions.
    pub gap: f32,
    /// Default square media box dimension in horizontal mode.
    pub media_size: f32,
    /// Default media preview height in vertical mode.
    pub vertical_media_height: f32,
    /// Default vertical card width when not explicitly overridden.
    pub vertical_width: f32,
    /// Title font size in logical pixels.
    pub title_font: f32,
    /// Description font size in logical pixels.
    pub desc_font: f32,
}

/// Pure deterministic style resolver for [`Attachment`].
#[must_use]
pub fn resolve_attachment_style(
    theme: &EayTheme,
    state: AttachmentState,
    size: AttachmentSize,
    orientation: AttachmentOrientation,
    overrides: AttachmentStyle,
) -> ResolvedAttachmentStyle {
    let c = &theme.colors;
    let (
        pad_x,
        pad_y,
        gap,
        media_size,
        vertical_media_height,
        vertical_width,
        title_font,
        desc_font,
    ) = match size {
        AttachmentSize::Default => (10.0, 8.0, 10.0, 36.0, 104.0, 176.0, 13.0, 11.0),
        AttachmentSize::Sm => (8.0, 6.0, 8.0, 30.0, 84.0, 148.0, 12.0, 10.5),
        AttachmentSize::Xs => (6.0, 4.0, 6.0, 22.0, 66.0, 124.0, 11.5, 10.0),
    };
    let (bg, border) = match state {
        AttachmentState::Error => (c.danger.with_alpha(0.08), c.danger.with_alpha(0.55)),
        AttachmentState::Uploading | AttachmentState::Processing => {
            (c.surface, c.accent.with_alpha(0.45))
        }
        AttachmentState::Idle => (c.elevated.with_alpha(0.75), c.border.with_alpha(0.7)),
        AttachmentState::Done => (c.surface, c.border),
    };
    let default_radius = match (size, orientation) {
        (AttachmentSize::Xs, AttachmentOrientation::Horizontal) => theme.radius.sm,
        _ => theme.radius.md,
    };
    ResolvedAttachmentStyle {
        bg: overrides.bg.unwrap_or(bg),
        hover_bg: overrides.hover_bg.unwrap_or(match state {
            AttachmentState::Error => c.danger.with_alpha(0.13),
            _ => c.hover,
        }),
        border: overrides.border.unwrap_or(border),
        radius: overrides.radius.unwrap_or(default_radius),
        pad_x,
        pad_y,
        gap,
        media_size,
        vertical_media_height,
        vertical_width,
        title_font,
        desc_font,
    }
}

/// Displays a file or image attachment with media, metadata, upload state, and actions.
#[derive(Debug, Clone)]
pub struct Attachment<'a> {
    name: Option<Cow<'a, str>>,
    description: Option<Cow<'a, str>>,
    state: AttachmentState,
    size: AttachmentSize,
    orientation: AttachmentOrientation,
    icon: Option<IconKind>,
    image_id: Option<ImageId>,
    media_node: Option<NodeId>,
    content_node: Option<NodeId>,
    actions_node: Option<NodeId>,
    extra_actions: Vec<NodeId>,
    on_remove: Option<ActionId>,
    trigger: Option<AttachmentTrigger<'a>>,
    width: Option<f32>,
    max_width: Option<f32>,
    full_width: bool,
    style: AttachmentStyle,
    decoration: Option<BoxDecoration>,
}

impl<'a> Attachment<'a> {
    /// Creates an [`Attachment`] displaying `name` (shorthand API).
    #[must_use]
    pub fn new(name: impl Into<Cow<'a, str>>) -> Self {
        Self::compose().title(name)
    }

    /// Creates a headless composable [`Attachment`] for assembling explicit slots.
    #[must_use]
    pub fn compose() -> Self {
        Self {
            name: None,
            description: None,
            state: AttachmentState::Done,
            size: AttachmentSize::Default,
            orientation: AttachmentOrientation::Horizontal,
            icon: None,
            image_id: None,
            media_node: None,
            content_node: None,
            actions_node: None,
            extra_actions: Vec::new(),
            on_remove: None,
            trigger: None,
            width: None,
            max_width: None,
            full_width: false,
            style: AttachmentStyle::default(),
            decoration: None,
        }
    }

    /// Sets the primary title / filename.
    #[must_use]
    pub fn title(mut self, title: impl Into<Cow<'a, str>>) -> Self {
        self.name = Some(title.into());
        self
    }

    /// Sets secondary metadata (alias for [`Self::description`]).
    #[must_use]
    pub fn meta(mut self, meta: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(meta.into());
        self
    }

    /// Sets secondary metadata description (`PDF · 2.4 MB`, upload status, or error reason).
    #[must_use]
    pub fn description(mut self, desc: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(desc.into());
        self
    }

    /// Sets the upload lifecycle state (`Idle`, `Uploading`, `Processing`, `Error`, `Done`).
    #[must_use]
    pub fn state(mut self, state: AttachmentState) -> Self {
        self.state = state;
        self
    }

    /// Sets the attachment size (`Default`, `Sm`, `Xs`).
    #[must_use]
    pub fn size(mut self, size: AttachmentSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the layout orientation (`Horizontal` or `Vertical`).
    #[must_use]
    pub fn orientation(mut self, orientation: AttachmentOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets the leading icon when using shorthand media rendering.
    #[must_use]
    pub fn icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets a registered GPU texture [`ImageId`] for image media preview.
    #[must_use]
    pub fn image_id(mut self, id: ImageId) -> Self {
        self.image_id = Some(id);
        self
    }

    /// Attaches a pre-built [`AttachmentMedia`] slot node.
    #[must_use]
    pub fn media(mut self, media: NodeId) -> Self {
        self.media_node = Some(media);
        self
    }

    /// Attaches a pre-built [`AttachmentContent`] slot node.
    #[must_use]
    pub fn content(mut self, content: NodeId) -> Self {
        self.content_node = Some(content);
        self
    }

    /// Attaches a pre-built [`AttachmentActions`] slot node.
    #[must_use]
    pub fn actions(mut self, actions: NodeId) -> Self {
        self.actions_node = Some(actions);
        self
    }

    /// Appends an individual [`AttachmentAction`] node to the actions slot.
    #[must_use]
    pub fn action(mut self, action: NodeId) -> Self {
        self.extra_actions.push(action);
        self
    }

    /// Adds a trailing remove (`X`) action dispatching `action`.
    #[must_use]
    pub fn on_remove(mut self, action: impl Into<Action>) -> Self {
        self.on_remove = Some(action.into().id());
        self
    }

    /// Attaches a full-card [`AttachmentTrigger`].
    #[must_use]
    pub fn trigger(mut self, trigger: AttachmentTrigger<'a>) -> Self {
        self.trigger = Some(trigger);
        self
    }

    /// Shorthand for attaching a full-card click trigger dispatching `action`.
    #[must_use]
    pub fn on_trigger(mut self, action: impl Into<Action>) -> Self {
        let action = action.into().id();
        self.trigger = Some(AttachmentTrigger::new(Action::from_id(action)));
        self
    }

    /// Sets an explicit card width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(80.0));
        self
    }

    /// Sets a maximum card width in logical pixels.
    #[must_use]
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = Some(width.max(80.0));
        self
    }

    /// Stretches the attachment to fill its parent container width.
    #[must_use]
    pub fn full_width(mut self, full: bool) -> Self {
        self.full_width = full;
        self
    }

    /// Applies per-instance colour and radius overrides.
    #[must_use]
    pub fn style(mut self, style: AttachmentStyle) -> Self {
        self.style = style;
        self
    }

    /// Applies a universal GPU [`BoxDecoration`] to the root container.
    #[must_use]
    pub fn decoration(mut self, dec: BoxDecoration) -> Self {
        self.decoration = Some(dec);
        self
    }

    /// Emits the attachment node tree into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s =
            resolve_attachment_style(theme, self.state, self.size, self.orientation, self.style);
        let c = &theme.colors;
        let media = self.build_media(arena, theme, &s);
        let content = self.build_content(arena, theme);
        let actions = self.build_actions(arena, theme);

        let mut root = match self.orientation {
            AttachmentOrientation::Horizontal => {
                let kids: Vec<NodeId> = [media, content, actions].into_iter().flatten().collect();
                let mut row = div()
                    .row()
                    .items_center()
                    .shrink_0()
                    .gap(s.gap)
                    .px(s.pad_x)
                    .py(s.pad_y)
                    .children(kids);
                if self.full_width {
                    row = row.w_full();
                } else if let Some(w) = self.width {
                    row = row.w(w);
                }
                if let Some(mw) = self.max_width {
                    row = row.max_w(mw);
                }
                row
            }
            AttachmentOrientation::Vertical => {
                let footer_kids: Vec<NodeId> = [content, actions].into_iter().flatten().collect();
                let footer = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(6.0)
                    .px(s.pad_x)
                    .py(s.pad_y)
                    .children(footer_kids)
                    .build(arena);
                let mut col_kids = Vec::with_capacity(2);
                if let Some(m) = media {
                    col_kids.push(m);
                }
                col_kids.push(footer);
                let mut col = div().col().shrink_0().clip().children(col_kids);
                if self.full_width {
                    col = col.w_full();
                } else {
                    col = col.w(self.width.unwrap_or(s.vertical_width));
                }
                if let Some(mw) = self.max_width {
                    col = col.max_w(mw);
                }
                col
            }
        };

        root = root
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .clip();
        if let Some(trig) = self.trigger {
            let lbl = trig
                .label()
                .or(self.name.as_deref())
                .filter(|s| !s.is_empty())
                .unwrap_or("Attachment");
            root = root
                .hover_bg(s.hover_bg)
                .on_click(Action::from_id(trig.action()))
                .accessible(eayui_core::Accessible::new(
                    eayui_core::AccessRole::Button,
                    lbl,
                ));
        }

        if self.state.is_loading() {
            let phase = arena.loop_phase(1.4);
            let bar_alpha = 0.45 + 0.45 * (phase * std::f32::consts::TAU).sin().abs();
            let rail = div()
                .w_full()
                .h(2.0)
                .clip()
                .bg(c.accent.with_alpha(0.14))
                .child(
                    div()
                        .w(84.0)
                        .h(2.0)
                        .bg(c.accent.with_alpha(bar_alpha))
                        .translate((phase - 0.25) * 260.0, 0.0)
                        .build(arena),
                )
                .build(arena);
            let inner = root.build(arena);
            let mut wrapped = div()
                .col()
                .shrink_0()
                .rounded(s.radius)
                .clip()
                .children([inner, rail]);
            if self.full_width {
                wrapped = wrapped.w_full();
            } else if let Some(w) = self.width {
                wrapped = wrapped.w(w);
            }
            let id = wrapped.build(arena);
            return match self.decoration {
                Some(dec) => decorate_node(arena, id, dec),
                None => id,
            };
        }

        let id = root.build(arena);
        match self.decoration {
            Some(dec) => decorate_node(arena, id, dec),
            None => id,
        }
    }

    fn build_media(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        s: &ResolvedAttachmentStyle,
    ) -> Option<NodeId> {
        if let Some(node) = self.media_node {
            return Some(node);
        }
        if let Some(img_id) = self.image_id {
            let m = AttachmentMedia::image_id(img_id).state(self.state);
            let m = match self.orientation {
                AttachmentOrientation::Horizontal => m.size(s.media_size),
                AttachmentOrientation::Vertical => m.fill_width(s.vertical_media_height),
            };
            return Some(m.build(arena, theme));
        }
        if self.name.is_some() || self.icon.is_some() {
            let ic = if self.state == AttachmentState::Error {
                IconKind::AlertTriangle
            } else {
                self.icon.unwrap_or(IconKind::File)
            };
            let m = AttachmentMedia::icon(ic).state(self.state);
            let m = match self.orientation {
                AttachmentOrientation::Horizontal => m.size(s.media_size),
                AttachmentOrientation::Vertical => m.fill_width(s.vertical_media_height),
            };
            return Some(m.build(arena, theme));
        }
        None
    }

    fn build_content(&self, arena: &mut UiArena, theme: &EayTheme) -> Option<NodeId> {
        if let Some(node) = self.content_node {
            return Some(node);
        }
        if self.name.is_none() && self.description.is_none() {
            return None;
        }
        let mut ct = AttachmentContent::new();
        if let Some(ref title) = self.name {
            let t_node = AttachmentTitle::new(title.as_ref())
                .size(self.size)
                .state(self.state)
                .build(arena, theme);
            ct = ct.child(t_node);
        }
        if let Some(ref desc) = self.description {
            let d_node = AttachmentDescription::new(desc.as_ref())
                .size(self.size)
                .state(self.state)
                .build(arena, theme);
            ct = ct.child(d_node);
        }
        Some(ct.build(arena, theme))
    }

    fn build_actions(&self, arena: &mut UiArena, theme: &EayTheme) -> Option<NodeId> {
        if let Some(node) = self.actions_node {
            return Some(node);
        }
        let mut nodes = self.extra_actions.clone();
        if let Some(rm) = self.on_remove {
            let btn = AttachmentAction::icon(IconKind::Close, Action::from_id(rm))
                .aria_label("Remove attachment")
                .build(arena, theme);
            nodes.push(btn);
        }
        (!nodes.is_empty()).then(|| AttachmentActions::new(nodes).build(arena, theme))
    }
}
