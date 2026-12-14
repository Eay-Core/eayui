//! Media, content, title, and description sub-parts for [`super::Attachment`].

use std::borrow::Cow;

use eayui_core::{
    BoxDecoration, DecorationImage, EayTheme, ImageFit, ImageId, NodeId, Rgba, UiArena,
    decorate_node, div, text, text_medium, text_no_wrap,
};

use crate::{BORDER_W, Icon, IconKind};

use super::{AttachmentMediaVariant, AttachmentSize, AttachmentState};

/// Media slot for an icon or image preview inside an [`super::Attachment`].
#[derive(Debug, Clone)]
pub struct AttachmentMedia {
    variant: AttachmentMediaVariant,
    icon: Option<IconKind>,
    image_id: Option<ImageId>,
    child: Option<NodeId>,
    width: f32,
    height: f32,
    fill_width: bool,
    tint: Option<Rgba>,
    state: AttachmentState,
    decoration: Option<BoxDecoration>,
}

impl AttachmentMedia {
    /// Creates an icon media slot (`AttachmentMediaVariant::Icon`).
    #[must_use]
    pub fn icon(icon: IconKind) -> Self {
        Self {
            variant: AttachmentMediaVariant::Icon,
            icon: Some(icon),
            image_id: None,
            child: None,
            width: 36.0,
            height: 36.0,
            fill_width: false,
            tint: None,
            state: AttachmentState::Done,
            decoration: None,
        }
    }

    /// Creates an image preview slot wrapping an arbitrary GPU `NodeId`.
    #[must_use]
    pub fn image(child: NodeId) -> Self {
        Self {
            variant: AttachmentMediaVariant::Image,
            icon: None,
            image_id: None,
            child: Some(child),
            width: 36.0,
            height: 36.0,
            fill_width: false,
            tint: None,
            state: AttachmentState::Done,
            decoration: None,
        }
    }

    /// Creates an image preview slot backed by a registered GPU texture [`ImageId`].
    #[must_use]
    pub fn image_id(id: ImageId) -> Self {
        Self {
            variant: AttachmentMediaVariant::Image,
            icon: None,
            image_id: Some(id),
            child: None,
            width: 36.0,
            height: 36.0,
            fill_width: false,
            tint: None,
            state: AttachmentState::Done,
            decoration: None,
        }
    }

    /// Overrides the media variant (`Icon` or `Image`).
    #[must_use]
    pub fn variant(mut self, variant: AttachmentMediaVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets a square box dimension in logical pixels.
    #[must_use]
    pub fn size(mut self, size: f32) -> Self {
        let s = size.max(18.0);
        self.width = s;
        self.height = s;
        self.fill_width = false;
        self
    }

    /// Sets explicit `(width, height)` dimensions in logical pixels.
    #[must_use]
    pub fn dimensions(mut self, width: f32, height: f32) -> Self {
        self.width = width.max(18.0);
        self.height = height.max(18.0);
        self.fill_width = false;
        self
    }

    /// Stretches the media frame to the full card width with fixed `height`.
    #[must_use]
    pub fn fill_width(mut self, height: f32) -> Self {
        self.height = height.max(40.0);
        self.fill_width = true;
        self
    }

    /// Overrides the icon tint or fallback surface colour.
    #[must_use]
    pub fn tint(mut self, tint: Rgba) -> Self {
        self.tint = Some(tint);
        self
    }

    /// Propagates the attachment upload state for destructive error tinting.
    #[must_use]
    pub fn state(mut self, state: AttachmentState) -> Self {
        self.state = state;
        self
    }

    /// Applies a custom GPU [`BoxDecoration`] to the media container.
    #[must_use]
    pub fn decoration(mut self, dec: BoxDecoration) -> Self {
        self.decoration = Some(dec);
        self
    }

    /// Emits the media node into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let is_err = self.state == AttachmentState::Error;
        let radius = if self.fill_width {
            0.0
        } else {
            theme.radius.sm
        };

        let mut frame = div()
            .row()
            .h(self.height)
            .shrink_0()
            .items_center()
            .justify_center()
            .rounded(radius)
            .clip();
        frame = if self.fill_width {
            frame.w_full()
        } else {
            frame.w(self.width)
        };

        match self.variant {
            AttachmentMediaVariant::Icon => {
                let bg = if is_err {
                    c.danger.with_alpha(0.14)
                } else {
                    self.tint.map_or(c.elevated, |t| t.with_alpha(0.12))
                };
                let fg = if is_err {
                    c.danger
                } else {
                    self.tint.unwrap_or(c.text_secondary)
                };
                let ic_size = (self.height * 0.46).clamp(12.0, 22.0);
                let inner = if let Some(ic) = self.icon {
                    Icon::new(ic).size(ic_size).color(fg).build(arena, theme)
                } else if let Some(ch) = self.child {
                    ch
                } else {
                    Icon::new(IconKind::File)
                        .size(ic_size)
                        .color(fg)
                        .build(arena, theme)
                };
                frame = frame.bg(bg).child(inner);
                if !self.fill_width {
                    frame = frame.border(
                        BORDER_W,
                        if is_err {
                            c.danger.with_alpha(0.35)
                        } else {
                            c.border.with_alpha(0.75)
                        },
                    );
                }
            }
            AttachmentMediaVariant::Image => {
                frame = frame.bg(self.tint.unwrap_or(c.elevated));
                if !self.fill_width {
                    frame = frame.border(BORDER_W, c.border);
                }
                if let Some(img_id) = self.image_id {
                    let dec =
                        BoxDecoration::new().image(DecorationImage::new(img_id, ImageFit::Cover));
                    let node = frame.build(arena);
                    let styled = decorate_node(arena, node, dec);
                    return match self.decoration {
                        Some(extra) => decorate_node(arena, styled, extra),
                        None => styled,
                    };
                }
                if let Some(ch) = self.child {
                    frame = frame.child(ch);
                }
            }
        }

        let id = frame.build(arena);
        match self.decoration {
            Some(dec) => decorate_node(arena, id, dec),
            None => id,
        }
    }
}

/// Vertical slot wrapping [`AttachmentTitle`] and [`AttachmentDescription`].
#[derive(Debug, Clone, Default)]
pub struct AttachmentContent {
    children: Vec<NodeId>,
    gap: f32,
}

impl AttachmentContent {
    /// Creates an empty [`AttachmentContent`] container.
    #[must_use]
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            gap: 2.0,
        }
    }

    /// Appends a single child node.
    #[must_use]
    pub fn child(mut self, node: NodeId) -> Self {
        self.children.push(node);
        self
    }

    /// Appends multiple child nodes.
    #[must_use]
    pub fn children(mut self, nodes: impl IntoIterator<Item = NodeId>) -> Self {
        self.children.extend(nodes);
        self
    }

    /// Sets vertical gap between title and description.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    /// Emits the content slot into `arena`.
    pub fn build(self, arena: &mut UiArena, _theme: &EayTheme) -> NodeId {
        div()
            .col()
            .grow(1.0)
            .min_w(0.0)
            .gap(self.gap)
            .clip()
            .children(self.children)
            .build(arena)
    }
}

/// Attachment filename / title with built-in GPU shimmer while uploading or processing.
#[derive(Debug, Clone)]
pub struct AttachmentTitle<'a> {
    label: Cow<'a, str>,
    size: AttachmentSize,
    state: AttachmentState,
    shimmer: Option<bool>,
    color: Option<Rgba>,
}

impl<'a> AttachmentTitle<'a> {
    /// Creates an [`AttachmentTitle`] displaying `label`.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
            size: AttachmentSize::Default,
            state: AttachmentState::Done,
            shimmer: None,
            color: None,
        }
    }

    /// Matches typography to the parent [`AttachmentSize`].
    #[must_use]
    pub fn size(mut self, size: AttachmentSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the upload state (`Uploading` / `Processing` shimmer automatically).
    #[must_use]
    pub fn state(mut self, state: AttachmentState) -> Self {
        self.state = state;
        self
    }

    /// Explicitly enables or disables the animated GPU title shimmer.
    #[must_use]
    pub fn shimmer(mut self, shimmer: bool) -> Self {
        self.shimmer = Some(shimmer);
        self
    }

    /// Overrides the resting title colour.
    #[must_use]
    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    /// Emits the title node into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let font = match self.size {
            AttachmentSize::Default => 13.0,
            AttachmentSize::Sm => 12.0,
            AttachmentSize::Xs => 11.5,
        };
        let should_shimmer = self.shimmer.unwrap_or(self.state.is_loading());
        let base_col = self.color.unwrap_or(match self.state {
            AttachmentState::Error => c.danger,
            AttachmentState::Idle => c.text_secondary,
            _ => c.text,
        });
        let fg = if should_shimmer {
            let phase = arena.loop_phase(1.4);
            let wave = 0.5 + 0.5 * (phase * std::f32::consts::TAU).sin();
            let hi = c.accent;
            let lo = c.text_muted;
            Rgba {
                r: lo.r + (hi.r - lo.r) * (0.35 + 0.65 * wave),
                g: lo.g + (hi.g - lo.g) * (0.35 + 0.65 * wave),
                b: lo.b + (hi.b - lo.b) * (0.35 + 0.65 * wave),
                a: 0.55 + 0.45 * wave,
            }
        } else {
            base_col
        };
        let raw = text_medium(arena, self.label, fg, font);
        text_no_wrap(arena, raw)
    }
}

/// Secondary metadata caption inside [`AttachmentContent`].
#[derive(Debug, Clone)]
pub struct AttachmentDescription<'a> {
    label: Cow<'a, str>,
    size: AttachmentSize,
    state: AttachmentState,
    color: Option<Rgba>,
}

impl<'a> AttachmentDescription<'a> {
    /// Creates an [`AttachmentDescription`] displaying `label`.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
            size: AttachmentSize::Default,
            state: AttachmentState::Done,
            color: None,
        }
    }

    /// Matches typography to the parent [`AttachmentSize`].
    #[must_use]
    pub fn size(mut self, size: AttachmentSize) -> Self {
        self.size = size;
        self
    }

    /// Propagates upload state (`Error` switches to destructive tint).
    #[must_use]
    pub fn state(mut self, state: AttachmentState) -> Self {
        self.state = state;
        self
    }

    /// Overrides the description colour.
    #[must_use]
    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    /// Emits the description node into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let font = match self.size {
            AttachmentSize::Default => 11.0,
            AttachmentSize::Sm => 10.5,
            AttachmentSize::Xs => 10.0,
        };
        let fg = self.color.unwrap_or(match self.state {
            AttachmentState::Error => c.danger,
            AttachmentState::Uploading | AttachmentState::Processing => c.text_secondary,
            _ => c.text_muted,
        });
        let raw = text(arena, self.label, fg, font);
        text_no_wrap(arena, raw)
    }
}
