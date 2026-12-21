//! Interactive GPU [`ImageCompare`] before/after split-screen comparator.

use std::borrow::Cow;

use eayui_core::{
    Action, ActionId, BoxDecoration, DecorationImage, EayTheme, ImageFit, ImageId, NodeId, Rgba,
    UiArena, div, text_mono,
};

use crate::BORDER_W;

/// Split axis for [`ImageCompare`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImageCompareOrientation {
    /// Left/Right split with vertical divider handle.
    #[default]
    Horizontal,
    /// Top/Bottom split with horizontal divider handle.
    Vertical,
}

/// Per-instance style overrides for [`ImageCompare`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ImageCompareStyle {
    /// Outer frame border colour.
    pub border: Option<Rgba>,
    /// Divider line and drag knob accent colour.
    pub handle_color: Option<Rgba>,
    /// Outer corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Resolved visual tokens for [`ImageCompare`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedImageCompareStyle {
    /// Frame border colour.
    pub border: Rgba,
    /// Divider line & handle colour.
    pub handle_color: Rgba,
    /// Outer corner radius.
    pub radius: f32,
}

/// Resolves [`ImageCompare`] visual tokens from `theme` and `overrides`.
#[must_use]
pub fn resolve_image_compare_style(
    theme: &EayTheme,
    overrides: ImageCompareStyle,
) -> ResolvedImageCompareStyle {
    let c = &theme.colors;
    ResolvedImageCompareStyle {
        border: overrides.border.unwrap_or(c.border),
        handle_color: overrides
            .handle_color
            .unwrap_or(Rgba::rgba8(250, 250, 250, 245)),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
    }
}

/// Draggable GPU before/after image comparator.
#[derive(Debug, Clone)]
pub struct ImageCompare<'a> {
    before: ImageId,
    after: ImageId,
    before_label: Option<Cow<'a, str>>,
    after_label: Option<Cow<'a, str>>,
    split: f32,
    orientation: ImageCompareOrientation,
    width: f32,
    height: f32,
    on_drag: Option<ActionId>,
    style: ImageCompareStyle,
}

impl<'a> ImageCompare<'a> {
    /// Creates a new [`ImageCompare`] comparing `before` and `after` textures.
    #[must_use]
    pub const fn new(before: ImageId, after: ImageId) -> Self {
        Self {
            before,
            after,
            before_label: Some(Cow::Borrowed("BEFORE")),
            after_label: Some(Cow::Borrowed("AFTER")),
            split: 0.5,
            orientation: ImageCompareOrientation::Horizontal,
            width: 440.0,
            height: 248.0,
            on_drag: None,
            style: ImageCompareStyle {
                border: None,
                handle_color: None,
                radius: None,
            },
        }
    }

    /// Sets the normalized split ratio (`0.05..=0.95`).
    #[must_use]
    pub fn split(mut self, split: f32) -> Self {
        self.split = split.clamp(0.05, 0.95);
        self
    }

    /// Sets horizontal (left/right) or vertical (top/bottom) comparison axis.
    #[must_use]
    pub const fn orientation(mut self, orientation: ImageCompareOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets the logical pixel dimensions of the comparator frame.
    #[must_use]
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width.max(160.0);
        self.height = height.max(100.0);
        self
    }

    /// Sets corner badge labels for the before and after layers.
    #[must_use]
    pub fn labels(
        mut self,
        before: impl Into<Cow<'a, str>>,
        after: impl Into<Cow<'a, str>>,
    ) -> Self {
        self.before_label = Some(before.into());
        self.after_label = Some(after.into());
        self
    }

    /// Hides both corner labels.
    #[must_use]
    pub fn hide_labels(mut self) -> Self {
        self.before_label = None;
        self.after_label = None;
        self
    }

    /// Drag action updating split ratio (`ratio_x` for horizontal, `ratio_y` for vertical).
    #[must_use]
    pub fn on_drag(mut self, action: impl Into<Action>) -> Self {
        self.on_drag = Some(action.into().id());
        self
    }

    /// Applies per-instance visual overrides.
    #[must_use]
    pub const fn style(mut self, style: ImageCompareStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the GPU [`ImageCompare`] node tree into `arena`.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_image_compare_style(theme, self.style);
        let w = self.width;
        let h = self.height;

        // Full-frame AFTER layer as base
        let after_layer = div()
            .absolute()
            .inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .decoration(
                BoxDecoration::new().image(DecorationImage::new(self.after, ImageFit::Cover)),
            )
            .build(arena);

        // Clipped BEFORE layer pinned to top-left at full size inside a clipped container
        let before_inner = div()
            .w(w)
            .h(h)
            .shrink_0()
            .decoration(
                BoxDecoration::new().image(DecorationImage::new(self.before, ImageFit::Cover)),
            )
            .build(arena);

        let (before_clip, divider, handle) = match self.orientation {
            ImageCompareOrientation::Horizontal => {
                let cut_x = (w * self.split).round();
                let clip = div()
                    .absolute()
                    .inset(Some(0.0), None, Some(0.0), Some(0.0))
                    .w(cut_x)
                    .h(h)
                    .clip()
                    .child(before_inner)
                    .build(arena);
                let line = div()
                    .absolute()
                    .inset(Some(0.0), None, Some(0.0), Some((cut_x - 1.0).max(0.0)))
                    .w(2.0)
                    .bg(s.handle_color)
                    .build(arena);
                let knob = div()
                    .absolute()
                    .inset(
                        Some((h * 0.5 - 15.0).max(4.0)),
                        None,
                        None,
                        Some((cut_x - 15.0).clamp(2.0, w - 32.0)),
                    )
                    .w(30.0)
                    .h(30.0)
                    .row()
                    .items_center()
                    .justify_center()
                    .rounded(theme.radius.full)
                    .bg(Rgba::rgba8(14, 14, 18, 225))
                    .border(1.5, s.handle_color)
                    .child(text_mono(arena, "<>", s.handle_color, 10.5))
                    .build(arena);
                (clip, line, knob)
            }
            ImageCompareOrientation::Vertical => {
                let cut_y = (h * self.split).round();
                let clip = div()
                    .absolute()
                    .inset(Some(0.0), Some(0.0), None, Some(0.0))
                    .w(w)
                    .h(cut_y)
                    .clip()
                    .child(before_inner)
                    .build(arena);
                let line = div()
                    .absolute()
                    .inset(Some((cut_y - 1.0).max(0.0)), Some(0.0), None, Some(0.0))
                    .h(2.0)
                    .bg(s.handle_color)
                    .build(arena);
                let knob = div()
                    .absolute()
                    .inset(
                        Some((cut_y - 15.0).clamp(2.0, h - 32.0)),
                        None,
                        None,
                        Some((w * 0.5 - 15.0).max(4.0)),
                    )
                    .w(30.0)
                    .h(30.0)
                    .row()
                    .items_center()
                    .justify_center()
                    .rounded(theme.radius.full)
                    .bg(Rgba::rgba8(14, 14, 18, 225))
                    .border(1.5, s.handle_color)
                    .child(text_mono(arena, "^v", s.handle_color, 10.5))
                    .build(arena);
                (clip, line, knob)
            }
        };

        let mut layers = vec![after_layer, before_clip, divider, handle];

        if let Some(ref lbl) = self.before_label {
            layers.push(
                div()
                    .absolute()
                    .inset(Some(10.0), None, None, Some(10.0))
                    .px(7.0)
                    .py(3.0)
                    .rounded(theme.radius.sm)
                    .bg(Rgba::rgba8(9, 9, 12, 195))
                    .border(BORDER_W, Rgba::rgba8(255, 255, 255, 36))
                    .child(text_mono(
                        arena,
                        lbl.as_ref(),
                        Rgba::rgba8(245, 245, 248, 240),
                        10.0,
                    ))
                    .build(arena),
            );
        }
        if let Some(ref lbl) = self.after_label {
            let (top, right, bottom) = match self.orientation {
                ImageCompareOrientation::Horizontal => (Some(10.0), Some(10.0), None),
                ImageCompareOrientation::Vertical => (None, Some(10.0), Some(10.0)),
            };
            layers.push(
                div()
                    .absolute()
                    .inset(top, right, bottom, None)
                    .px(7.0)
                    .py(3.0)
                    .rounded(theme.radius.sm)
                    .bg(Rgba::rgba8(9, 9, 12, 195))
                    .border(BORDER_W, Rgba::rgba8(255, 255, 255, 36))
                    .child(text_mono(
                        arena,
                        lbl.as_ref(),
                        Rgba::rgba8(245, 245, 248, 240),
                        10.0,
                    ))
                    .build(arena),
            );
        }

        let mut frame = div()
            .w(w)
            .h(h)
            .clip()
            .rounded(s.radius)
            .border(BORDER_W, s.border)
            .children(layers);
        if let Some(act) = self.on_drag {
            let cur = match self.orientation {
                ImageCompareOrientation::Horizontal => eayui_core::CursorStyle::ColResize,
                ImageCompareOrientation::Vertical => eayui_core::CursorStyle::RowResize,
            };
            frame = frame
                .on_drag(Action::from_id(act))
                .accessible(
                    eayui_core::Accessible::new(eayui_core::AccessRole::Slider, "Compare images")
                        .numeric_range(self.split as f64, 0.0, 1.0),
                )
                .cursor(cur);
        }
        frame.build(arena)
    }
}
