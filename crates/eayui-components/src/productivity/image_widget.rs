//! [`Image`] widget: fit, loading skeleton, and error fallback over a GPU texture.

use eayui_core::{
    ActionId, BorderRadius, BoxDecoration, DecorationImage, EayTheme, ImageFit, ImageId, NodeId,
    Rgba, UiArena, div, text,
};

use crate::Skeleton;

/// Load state for [`Image`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImagePhase {
    /// Texture is ready to paint.
    #[default]
    Ready,
    /// Show a [`Skeleton`] placeholder.
    Loading,
    /// Show the alt / error caption.
    Error,
}

/// Style overrides for [`Image`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ImageStyle {
    /// Override placeholder background.
    pub bg: Option<Rgba>,
    /// Override corner radius.
    pub radius: Option<f32>,
}

/// Resolved frame metrics for [`Image`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedImageStyle {
    /// Placeholder background.
    pub bg: Rgba,
    /// Corner radius.
    pub radius: f32,
}

/// Resolves [`Image`] frame metrics.
#[must_use]
pub fn resolve_image_style(theme: &EayTheme, overrides: ImageStyle) -> ResolvedImageStyle {
    ResolvedImageStyle {
        bg: overrides.bg.unwrap_or(theme.colors.surface),
        radius: overrides.radius.unwrap_or(theme.radius.md),
    }
}

/// GPU image frame with fit, loading, and error states.
///
/// Register pixels with [`eayui_core::decode_rgba8`] / [`eayui_core::ImageRegistry`] first.
/// `on_click` is the optional zoom / lightbox hook (the app opens the overlay).
#[derive(Debug, Clone)]
pub struct Image {
    id: Option<ImageId>,
    fit: ImageFit,
    width: f32,
    height: f32,
    phase: ImagePhase,
    alt: String,
    on_click: Option<ActionId>,
    style: ImageStyle,
}

impl Image {
    /// Creates a frame for a registered texture.
    #[must_use]
    pub fn new(id: ImageId) -> Self {
        Self {
            id: Some(id),
            fit: ImageFit::Cover,
            width: 160.0,
            height: 120.0,
            phase: ImagePhase::Ready,
            alt: "Image".into(),
            on_click: None,
            style: ImageStyle::default(),
        }
    }

    /// How the texture fills the frame.
    #[must_use]
    pub fn fit(mut self, fit: ImageFit) -> Self {
        self.fit = fit;
        self
    }

    /// Frame size in logical pixels.
    #[must_use]
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width.max(8.0);
        self.height = height.max(8.0);
        self
    }

    /// Loading skeleton or error fallback.
    #[must_use]
    pub fn phase(mut self, phase: ImagePhase) -> Self {
        self.phase = phase;
        self
    }

    /// Accessible caption shown in the error state.
    #[must_use]
    pub fn alt(mut self, alt: impl Into<String>) -> Self {
        self.alt = alt.into();
        self
    }

    /// Click action (zoom / lightbox). Ignored while loading.
    #[must_use]
    pub fn on_click(mut self, action: ActionId) -> Self {
        self.on_click = Some(action);
        self
    }

    /// Applies frame overrides.
    #[must_use]
    pub fn style(mut self, style: ImageStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the frame.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_image_style(theme, self.style);
        let alt = text(
            arena,
            self.alt,
            theme.colors.text_muted,
            theme.type_scale.caption,
        );
        let child = match self.phase {
            ImagePhase::Loading => Skeleton::new(self.width, self.height).build(arena, theme),
            ImagePhase::Error => alt,
            ImagePhase::Ready => {
                if let Some(id) = self.id {
                    div()
                        .w(self.width)
                        .h(self.height)
                        .decoration(
                            BoxDecoration::new()
                                .image(DecorationImage::new(id, self.fit))
                                .border_radius(BorderRadius::all(s.radius)),
                        )
                        .build(arena)
                } else {
                    alt
                }
            }
        };
        let mut frame = div()
            .row()
            .w(self.width)
            .h(self.height)
            .items_center()
            .justify_center()
            .bg(s.bg)
            .rounded(s.radius)
            .clip()
            .child(child);
        if self.phase != ImagePhase::Loading
            && let Some(act) = self.on_click
        {
            frame = frame.on_click(act);
        }
        frame.build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eayui_core::ImageId;

    #[test]
    fn image_style_should_use_surface_and_error_is_not_clickable_while_loading() {
        let t = EayTheme::dark();
        let s = resolve_image_style(&t, ImageStyle::default());
        assert_eq!(s.bg, t.colors.surface);
        let mut arena = UiArena::default();
        let id = Image::new(ImageId(1))
            .phase(ImagePhase::Loading)
            .on_click(9)
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[id].on_click, None);
    }
}
