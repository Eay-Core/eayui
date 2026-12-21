//! Frame styling types, source resolution, chrome overlays, and default loading/error/empty
//! renderers for [`crate::Image`]: Skeleton shimmer, Spinner, CircularProgress ring, LQIP
//! placeholder, and structured [`ImageError`] cards with Retry CTA.

use eayui_core::Action;
use eayui_core::{
    ActionId, BorderRadius, BoxDecoration, DecorationImage, EayTheme, Gradient, ImageFit, ImageId,
    NodeId, Rgba, UiArena, decode_rgba8, decode_svg_rgba8, div, text, text_medium, text_mono,
    text_no_wrap,
};

use super::image_source::image_id_for_svg;
use crate::{
    BORDER_W, Button, ButtonVariant, CircularProgress, ControlSize, Icon, IconKind, ImageError,
    ImageLoadProgress, ImageLoadingPreset, ImageSource, Skeleton, Spinner,
};

/// Load state for [`crate::Image`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImagePhase {
    /// Texture is ready to paint.
    #[default]
    Ready,
    /// Show the loading state (`Skeleton`, `Spinner`, `CircularProgress`, `Placeholder`, or custom widget/builder).
    Loading,
    /// Show the error state (`error_builder`, `error_widget`/`fallback`, or structured error card + Retry).
    Error,
    /// No image source assigned yet; renders a subdued empty media placeholder.
    Empty,
}

/// Corner geometry preset for [`crate::Image`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImageShape {
    /// Theme-rounded corners (`theme.radius.md`, default).
    #[default]
    Rounded,
    /// Sharp 90-degree corners (`0.0`).
    Square,
    /// Full circular crop (`radius.full`).
    Circle,
    /// Pill-rounded ends (`min(w, h) * 0.5`).
    Pill,
}

/// Style overrides for [`crate::Image`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ImageStyle {
    /// Override placeholder background.
    pub bg: Option<Rgba>,
    /// Override frame border colour.
    pub border: Option<Rgba>,
    /// Override corner radius.
    pub radius: Option<f32>,
}

/// Resolved frame metrics for [`crate::Image`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedImageStyle {
    /// Placeholder background.
    pub bg: Rgba,
    /// Frame border colour.
    pub border: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
}

/// Resolves [`crate::Image`] frame metrics.
#[must_use]
pub fn resolve_image_style(theme: &EayTheme, overrides: ImageStyle) -> ResolvedImageStyle {
    ResolvedImageStyle {
        bg: overrides.bg.unwrap_or(theme.colors.surface),
        border: overrides.border.unwrap_or(theme.colors.border),
        radius: overrides.radius.unwrap_or(theme.radius.md),
    }
}

/// Quantizes a physical SVG target dimension into 16-pixel buckets (`16..=4096`)
/// so minor jitter hits cache while meaningful size or scale-factor changes re-rasterise.
#[inline]
fn quantize_svg_dim(px: f32) -> u32 {
    let steps = (px.max(1.0) / 16.0).ceil() as u32;
    (steps.max(1) * 16).clamp(16, 4096)
}

/// Resolves an [`ImageSource`] against `arena.images`, lazily decoding `Memory`, `Svg`, and native `File` bytes.
pub(super) fn resolve_source_in_arena(
    arena: &mut UiArena,
    source: &ImageSource,
    display_w: f32,
    display_h: f32,
) -> (Option<ImageId>, ImagePhase, Option<ImageError>) {
    match source {
        ImageSource::Texture(id) => (Some(*id), ImagePhase::Ready, None),
        ImageSource::Empty => (None, ImagePhase::Empty, None),
        ImageSource::Asset { key } => {
            let id = source.resolved_id().expect("asset id");
            if arena.images.contains(id) {
                (Some(id), ImagePhase::Ready, None)
            } else {
                (
                    Some(id),
                    ImagePhase::Error,
                    Some(ImageError::AssetNotFound(key.clone())),
                )
            }
        }
        ImageSource::Svg { bytes } => {
            let scale = arena.scale_factor.clamp(0.5, 4.0);
            let qw = quantize_svg_dim(display_w * scale);
            let qh = quantize_svg_dim(display_h * scale);
            let id = image_id_for_svg(bytes, qw, qh);
            if arena.images.contains(id) {
                return (Some(id), ImagePhase::Ready, None);
            }
            match decode_svg_rgba8(bytes, qw, qh) {
                Ok((w, h, px)) => {
                    arena.images.insert(id, w, h, px);
                    (Some(id), ImagePhase::Ready, None)
                }
                Err(err) => (
                    Some(id),
                    ImagePhase::Error,
                    Some(ImageError::Decode(err.to_string())),
                ),
            }
        }
        ImageSource::Memory { bytes } => {
            let id = source.resolved_id().expect("memory id");
            if arena.images.contains(id) {
                return (Some(id), ImagePhase::Ready, None);
            }
            match decode_rgba8(bytes) {
                Ok((w, h, px)) => {
                    arena.images.insert(id, w, h, px);
                    (Some(id), ImagePhase::Ready, None)
                }
                Err(e) => (
                    Some(id),
                    ImagePhase::Error,
                    Some(ImageError::Decode(e.to_string())),
                ),
            }
        }
        ImageSource::File { path } => {
            let id = source.resolved_id().expect("file id");
            if arena.images.contains(id) {
                return (Some(id), ImagePhase::Ready, None);
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                match std::fs::read(path) {
                    Ok(bytes) => match decode_rgba8(&bytes) {
                        Ok((w, h, px)) => {
                            arena.images.insert(id, w, h, px);
                            (Some(id), ImagePhase::Ready, None)
                        }
                        Err(e) => (
                            Some(id),
                            ImagePhase::Error,
                            Some(ImageError::Decode(e.to_string())),
                        ),
                    },
                    Err(_) => (
                        Some(id),
                        ImagePhase::Error,
                        Some(ImageError::FileNotFound(path.clone())),
                    ),
                }
            }
            #[cfg(target_arch = "wasm32")]
            {
                (
                    Some(id),
                    ImagePhase::Error,
                    Some(ImageError::FileNotFound(path.clone())),
                )
            }
        }
        ImageSource::Network { .. } | ImageSource::CachedNetwork { .. } => {
            let id = source.resolved_id().expect("network id");
            if arena.images.contains(id) {
                (Some(id), ImagePhase::Ready, None)
            } else {
                (Some(id), ImagePhase::Loading, None)
            }
        }
    }
}

/// Renders a crisp translucent corner pill badge (top-right or top-left).
pub(super) fn build_corner_pill(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: &str,
    right: bool,
) -> NodeId {
    let b_raw = text_mono(arena, label, Rgba::rgba8(255, 255, 255, 240), 9.5);
    let b_lbl = text_no_wrap(arena, b_raw);
    let b = div().absolute();
    let positioned = if right {
        b.inset(Some(8.0), Some(8.0), None, None)
    } else {
        b.inset(Some(8.0), None, None, Some(8.0))
    };
    positioned
        .row()
        .px(6.0)
        .py(2.0)
        .bg(Rgba::rgba8(9, 9, 11, 175))
        .border(BORDER_W, Rgba::rgba8(255, 255, 255, 45))
        .rounded(theme.radius.sm)
        .child(b_lbl)
        .build(arena)
}

/// Renders the subtle top-left preview/zoom affordance badge.
pub(super) fn build_zoom_badge(arena: &mut UiArena, theme: &EayTheme) -> NodeId {
    let ic = Icon::new(IconKind::Eye)
        .size(11.5)
        .color(Rgba::rgba8(255, 255, 255, 235))
        .build(arena, theme);
    div()
        .absolute()
        .inset(Some(8.0), None, None, Some(8.0))
        .row()
        .w(24.0)
        .h(24.0)
        .items_center()
        .justify_center()
        .bg(Rgba::rgba8(9, 9, 11, 150))
        .border(BORDER_W, Rgba::rgba8(255, 255, 255, 45))
        .rounded(theme.radius.full)
        .child(ic)
        .build(arena)
}

/// Renders the bottom gradient scrim caption overlay.
pub(super) fn build_caption_scrim(arena: &mut UiArena, theme: &EayTheme, caption: &str) -> NodeId {
    let cap_txt = text_medium(
        arena,
        caption,
        Rgba::rgba8(255, 255, 255, 245),
        theme.type_scale.caption,
    );
    div()
        .absolute()
        .inset(None, Some(0.0), Some(0.0), Some(0.0))
        .row()
        .w_full()
        .px(10.0)
        .pt(18.0)
        .pb(8.0)
        .bg_gradient(Gradient::linear(
            180.0,
            Rgba::rgba8(9, 9, 11, 0),
            Rgba::rgba8(9, 9, 11, 195),
        ))
        .child(cap_txt)
        .build(arena)
}

/// Renders the built-in loading state according to `preset` and optional `progress`.
#[allow(clippy::too_many_arguments)]
pub(super) fn build_loading_view(
    arena: &mut UiArena,
    theme: &EayTheme,
    width: f32,
    height: f32,
    radius: f32,
    full_width: bool,
    fit: ImageFit,
    preset: ImageLoadingPreset,
    placeholder: Option<ImageId>,
    progress: Option<ImageLoadProgress>,
) -> NodeId {
    let c = &theme.colors;
    let effective_preset = match (preset, placeholder) {
        (ImageLoadingPreset::Skeleton, Some(pid)) => ImageLoadingPreset::Placeholder(pid),
        (p, _) => p,
    };

    match effective_preset {
        ImageLoadingPreset::Skeleton => Skeleton::new(width, height)
            .radius(radius)
            .build(arena, theme),
        ImageLoadingPreset::Spinner => {
            let mut kids = vec![Spinner::new().size(20.0).build(arena, theme)];
            if let Some(p) = progress {
                let lbl = text_mono(arena, p.label(), c.text_muted, 10.5);
                kids.push(text_no_wrap(arena, lbl));
            }
            div()
                .col()
                .w_full()
                .h_full()
                .gap(6.0)
                .items_center()
                .justify_center()
                .children(kids)
                .build(arena)
        }
        ImageLoadingPreset::CircularProgress => {
            let frac = progress.and_then(|p| p.fraction()).unwrap_or(0.0);
            let ring_sz = if height < 96.0 { 36.0 } else { 48.0 };
            let mut kids = vec![
                CircularProgress::new(frac)
                    .size(ring_sz)
                    .build(arena, theme),
            ];
            if height >= 100.0 {
                let sub = progress
                    .map(|p| {
                        if let Some(tot) = p.total_bytes {
                            format!("{} / {} KB", p.loaded_bytes / 1024, (tot / 1024).max(1))
                        } else {
                            p.label()
                        }
                    })
                    .unwrap_or_else(|| "Loading...".into());
                let sub_raw = text_mono(arena, sub, c.text_muted, 10.0);
                kids.push(text_no_wrap(arena, sub_raw));
            }
            div()
                .col()
                .w_full()
                .h_full()
                .gap(6.0)
                .items_center()
                .justify_center()
                .children(kids)
                .build(arena)
        }
        ImageLoadingPreset::Placeholder(pid) => {
            let mut bg_tex = div().h(height).decoration(
                BoxDecoration::new()
                    .image(DecorationImage::new(pid, fit).with_opacity(0.55))
                    .border_radius(BorderRadius::all(radius)),
            );
            bg_tex = if full_width {
                bg_tex.w_full()
            } else {
                bg_tex.w(width)
            };

            let pill_txt = progress
                .map(|p| p.label())
                .unwrap_or_else(|| "Loading".into());
            let pill_lbl = text_mono(arena, pill_txt, Rgba::rgba8(248, 250, 252, 240), 10.0);
            let badge = div()
                .row()
                .items_center()
                .gap(6.0)
                .px(8.0)
                .py(4.0)
                .bg(Rgba::rgba8(9, 9, 11, 185))
                .border(BORDER_W, Rgba::rgba8(255, 255, 255, 42))
                .rounded(theme.radius.full)
                .children([
                    Spinner::new().size(12.0).build(arena, theme),
                    text_no_wrap(arena, pill_lbl),
                ])
                .build(arena);

            let overlay = div()
                .absolute()
                .inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .row()
                .items_center()
                .justify_center()
                .child(badge)
                .build(arena);

            div()
                .row()
                .w_full()
                .h_full()
                .items_center()
                .justify_center()
                .children([bg_tex.build(arena), overlay])
                .build(arena)
        }
    }
}

/// Renders the structured default error fallback with [`ImageError`] code, summary, and Retry CTA.
pub(super) fn build_error_view(
    arena: &mut UiArena,
    theme: &EayTheme,
    alt: &str,
    error: &ImageError,
    height: f32,
    on_retry: Option<ActionId>,
) -> NodeId {
    let c = &theme.colors;
    let compact = height < 98.0;
    let mut kids = Vec::with_capacity(4);

    if compact {
        kids.push(
            Icon::new(IconKind::AlertTriangle)
                .size(14.0)
                .color(c.danger)
                .build(arena, theme),
        );
        kids.push(text(
            arena,
            error.summary(),
            c.text_secondary,
            theme.type_scale.caption,
        ));
    } else {
        let code_raw = text_mono(arena, error.code_label(), c.danger, 9.5);
        let code_pill = div()
            .row()
            .items_center()
            .gap(4.0)
            .px(6.0)
            .py(2.0)
            .bg(c.danger.with_alpha(0.14))
            .border(BORDER_W, c.danger.with_alpha(0.35))
            .rounded(theme.radius.sm)
            .children([
                Icon::new(IconKind::AlertTriangle)
                    .size(11.0)
                    .color(c.danger)
                    .build(arena, theme),
                text_no_wrap(arena, code_raw),
            ])
            .build(arena);
        kids.push(code_pill);
        let msg = error.summary();
        kids.push(text_medium(
            arena,
            if msg.is_empty() { alt.to_string() } else { msg },
            c.text_secondary,
            11.0,
        ));
        if let Some(retry_act) = on_retry {
            kids.push(
                Button::new("Retry")
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(Action::from_id(retry_act))
                    .build(arena, theme),
            );
        }
    }

    div()
        .col()
        .w_full()
        .h_full()
        .p(8.0)
        .gap(5.0)
        .items_center()
        .justify_center()
        .children(kids)
        .build(arena)
}

/// Renders the subdued empty placeholder when no source is assigned.
pub(super) fn build_empty_view(
    arena: &mut UiArena,
    theme: &EayTheme,
    alt: &str,
    height: f32,
) -> NodeId {
    let c = &theme.colors;
    let compact = height < 80.0;
    div()
        .col()
        .w_full()
        .h_full()
        .p(8.0)
        .gap(5.0)
        .items_center()
        .justify_center()
        .children([
            Icon::new(IconKind::Grid)
                .size(if compact { 14.0 } else { 18.0 })
                .color(c.text_muted)
                .build(arena, theme),
            text(arena, alt, c.text_muted, theme.type_scale.caption),
        ])
        .build(arena)
}
