//! [`Image`] widget: Flutter-style constructors (`new`, `asset`, `memory`, `file`, `network`,
//! `cached_network`, `empty`), `ImageFit`, shapes, aspect ratios, custom loading/error/frame
//! builders, LQIP placeholders, captions, corner badges, overlays, fade-in, and lightbox zoom.

use std::fmt;

use eayui_core::{
    Action, ActionId, BorderRadius, BoxDecoration, DecorationImage, EayTheme, ImageFit, ImageId,
    NodeId, UiArena, decorate_node, div, text,
};

pub use super::image_fallbacks::{
    ImagePhase, ImageShape, ImageStyle, ResolvedImageStyle, resolve_image_style,
};
use super::image_fallbacks::{
    build_caption_scrim, build_corner_pill, build_empty_view, build_error_view, build_loading_view,
    build_zoom_badge, resolve_source_in_arena,
};
use super::image_source::{
    ImageCachePolicy, ImageCacheStatus, ImageError, ImageLoadProgress, ImageLoadingPreset,
    ImageSource,
};
use crate::BORDER_W;

mod parts;

type LoadingBuilderFn =
    Box<dyn FnOnce(&mut UiArena, &EayTheme, Option<ImageLoadProgress>) -> NodeId>;
type ErrorBuilderFn = Box<dyn FnOnce(&mut UiArena, &EayTheme, &ImageError) -> NodeId>;
type FrameBuilderFn = Box<dyn FnOnce(&mut UiArena, &EayTheme, NodeId) -> NodeId>;

/// GPU image frame mirroring Flutter's `Image` / `CachedNetworkImage` ecosystem.
///
/// Supports `Image::new(ImageId)`, `Image::asset(key)`, `Image::memory(bytes)`, `Image::file(path)`,
/// `Image::network(url)`, `Image::cached_network(url)`, and `Image::empty()`, along with
/// `loading_builder`, `loading_widget`, `loading_preset`, `placeholder` (LQIP), `error_builder`,
/// `error_widget`, `frame_builder`, `on_retry`, captions, corner badges, and `ImageLightbox` hooks.
pub struct Image {
    source: ImageSource,
    fit: ImageFit,
    shape: ImageShape,
    width: f32,
    height: f32,
    full_width: bool,
    opacity: f32,
    bordered: bool,
    phase: Option<ImagePhase>,
    alt: String,
    caption: Option<String>,
    caption_overlay: bool,
    badge: Option<String>,
    show_source_badge: bool,
    cache_status: Option<ImageCacheStatus>,
    cache_dims: Option<(u32, u32)>,
    fade_in_id: Option<u64>,
    zoomable: bool,
    on_click: Option<ActionId>,
    on_retry: Option<ActionId>,
    on_load: Option<ActionId>,
    on_error: Option<ActionId>,
    loading_preset: ImageLoadingPreset,
    loading_progress: Option<ImageLoadProgress>,
    placeholder: Option<ImageId>,
    loading_widget: Option<NodeId>,
    loading_builder: Option<LoadingBuilderFn>,
    error: Option<ImageError>,
    error_widget: Option<NodeId>,
    error_builder: Option<ErrorBuilderFn>,
    frame_builder: Option<FrameBuilderFn>,
    overlay: Option<NodeId>,
    style: ImageStyle,
    decoration: Option<BoxDecoration>,
}

impl fmt::Debug for Image {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Image")
            .field("source", &self.source)
            .field("fit", &self.fit)
            .field("shape", &self.shape)
            .field("width", &self.width)
            .field("height", &self.height)
            .field("phase", &self.phase)
            .finish_non_exhaustive()
    }
}

impl Image {
    fn from_source(source: ImageSource) -> Self {
        Self {
            source,
            fit: ImageFit::Cover,
            shape: ImageShape::Rounded,
            width: 160.0,
            height: 120.0,
            full_width: false,
            opacity: 1.0,
            bordered: true,
            phase: None,
            alt: "Image".into(),
            caption: None,
            caption_overlay: false,
            badge: None,
            show_source_badge: false,
            cache_status: None,
            cache_dims: None,
            fade_in_id: None,
            zoomable: false,
            on_click: None,
            on_retry: None,
            on_load: None,
            on_error: None,
            loading_preset: ImageLoadingPreset::Skeleton,
            loading_progress: None,
            placeholder: None,
            loading_widget: None,
            loading_builder: None,
            error: None,
            error_widget: None,
            error_builder: None,
            frame_builder: None,
            overlay: None,
            style: ImageStyle::default(),
            decoration: None,
        }
    }

    /// Creates a frame for a pre-registered GPU texture [`ImageId`].
    #[must_use]
    pub fn new(id: ImageId) -> Self {
        Self::from_source(ImageSource::Texture(id))
    }

    /// Creates an image from a bundled application asset key (mirrors Flutter `Image.asset`).
    #[must_use]
    pub fn asset(key: impl Into<String>) -> Self {
        let key = key.into();
        let alt = key.clone();
        Self {
            alt,
            ..Self::from_source(ImageSource::Asset { key })
        }
    }

    /// Creates an image directly from encoded PNG/JPEG/WebP/GIF bytes in memory (`Image.memory`).
    #[must_use]
    pub fn memory(bytes: impl Into<Vec<u8>>) -> Self {
        Self {
            alt: "In-memory image".into(),
            ..Self::from_source(ImageSource::Memory {
                bytes: bytes.into(),
            })
        }
    }

    /// Creates a crisp vector image from raw SVG document bytes (`Image::svg`).
    ///
    /// Rasterises at the active display scale factor, re-rasterises when the displayed size
    /// changes meaningfully, caches the result in `UiArena::images`, and shows the standard
    /// image error state on invalid SVG data without panicking.
    #[must_use]
    pub fn svg(bytes: impl Into<Vec<u8>>) -> Self {
        Self {
            alt: "SVG image".into(),
            fit: ImageFit::Contain,
            ..Self::from_source(ImageSource::Svg {
                bytes: bytes.into(),
            })
        }
    }

    /// Creates an image from a local filesystem path (`Image.file` — native desktop IO).
    #[must_use]
    pub fn file(path: impl Into<String>) -> Self {
        let path = path.into();
        let alt = path.clone();
        Self {
            alt,
            ..Self::from_source(ImageSource::File { path })
        }
    }

    /// Creates an image from a remote HTTP/HTTPS URL (`Image.network`).
    #[must_use]
    pub fn network(url: impl Into<String>) -> Self {
        let url = url.into();
        let alt = url.clone();
        Self {
            alt,
            ..Self::from_source(ImageSource::Network {
                url,
                cache_policy: ImageCachePolicy::NoStore,
                cache_key: None,
            })
        }
    }

    /// Creates a cached network image with [`ImageCachePolicy::CacheFirst`] (`CachedNetworkImage`).
    #[must_use]
    pub fn cached_network(url: impl Into<String>) -> Self {
        let url = url.into();
        let alt = url.clone();
        Self {
            alt,
            ..Self::from_source(ImageSource::CachedNetwork {
                url,
                cache_key: None,
                max_age_secs: Some(3600),
                cache_policy: ImageCachePolicy::CacheFirst,
            })
        }
    }

    /// Creates an empty media placeholder frame without a texture yet (`ImagePhase::Empty`).
    #[must_use]
    pub fn empty() -> Self {
        Self {
            phase: Some(ImagePhase::Empty),
            alt: "No image selected".into(),
            ..Self::from_source(ImageSource::Empty)
        }
    }

    /// Sets how the texture fills the frame (`Cover`, `Contain`, `Fill`).
    #[must_use]
    pub fn fit(mut self, fit: ImageFit) -> Self {
        self.fit = fit;
        self
    }

    /// Sets the corner geometry preset (`Rounded`, `Square`, `Circle`, `Pill`).
    #[must_use]
    pub fn shape(mut self, shape: ImageShape) -> Self {
        self.shape = shape;
        self
    }

    /// Overrides the corner radius directly in logical pixels.
    #[must_use]
    pub fn radius(mut self, radius: f32) -> Self {
        self.style.radius = Some(radius.max(0.0));
        self
    }

    /// Sets explicit frame dimensions `(width, height)` in logical pixels.
    #[must_use]
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width.max(8.0);
        self.height = height.max(8.0);
        self
    }

    /// Sets the frame width in logical pixels (combine with [`Self::aspect_ratio`]).
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(8.0);
        self
    }

    /// Computes height from current width and `ratio` (`width / height`, e.g. `16.0 / 9.0`).
    #[must_use]
    pub fn aspect_ratio(mut self, ratio: f32) -> Self {
        if ratio.is_finite() && ratio > 0.0 {
            self.height = (self.width / ratio).max(8.0);
        }
        self
    }

    /// Stretches the frame width to fill its parent container (`w_full`).
    #[must_use]
    pub fn full_width(mut self, full: bool) -> Self {
        self.full_width = full;
        self
    }

    /// Sets the texture opacity multiplier (`0.0..=1.0`).
    #[must_use]
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity.clamp(0.0, 1.0);
        self
    }

    /// Toggles the hairline frame border (defaults to `true`).
    #[must_use]
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Explicitly overrides the load phase (`Ready`, `Loading`, `Error`, `Empty`).
    #[must_use]
    pub fn phase(mut self, phase: ImagePhase) -> Self {
        self.phase = Some(phase);
        self
    }

    /// Sets accessible alt text shown in `Error` or `Empty` states.
    #[must_use]
    pub fn alt(mut self, alt: impl Into<String>) -> Self {
        self.alt = alt.into();
        self
    }

    /// Attaches a caption displayed below the frame (or overlaid when [`Self::caption_overlay`] is `true`).
    #[must_use]
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Renders the caption inside a smooth bottom gradient scrim over the image instead of below it.
    #[must_use]
    pub fn caption_overlay(mut self, overlay: bool) -> Self {
        self.caption_overlay = overlay;
        self
    }

    /// Displays a crisp translucent corner badge (e.g. `"4K"`, `"RAW"`, `"Cover"`).
    #[must_use]
    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Displays an automatic top-left provider/cache pill (e.g. `"CACHED NET · CACHE HIT"`).
    #[must_use]
    pub fn show_source_badge(mut self, show: bool) -> Self {
        self.show_source_badge = show;
        self
    }

    /// Overrides the custom cache key for [`Image::network`] / [`Image::cached_network`].
    #[must_use]
    pub fn cache_key(mut self, key: impl Into<String>) -> Self {
        let k = Some(key.into());
        match &mut self.source {
            ImageSource::Network { cache_key, .. }
            | ImageSource::CachedNetwork { cache_key, .. } => *cache_key = k,
            _ => {}
        }
        self
    }

    /// Sets the [`ImageCachePolicy`] for network / cached-network sources.
    #[must_use]
    pub fn cache_policy(mut self, policy: ImageCachePolicy) -> Self {
        match &mut self.source {
            ImageSource::Network { cache_policy, .. }
            | ImageSource::CachedNetwork { cache_policy, .. } => *cache_policy = policy,
            _ => {}
        }
        self
    }

    /// Sets the cache TTL in seconds for [`Image::cached_network`].
    #[must_use]
    pub fn cache_max_age_secs(mut self, secs: u64) -> Self {
        if let ImageSource::CachedNetwork { max_age_secs, .. } = &mut self.source {
            *max_age_secs = Some(secs);
        }
        self
    }

    /// Records the observed [`ImageCacheStatus`] (`Hit`, `Miss`, `Loading`, `Stale`, `Bypass`).
    #[must_use]
    pub fn cache_status(mut self, status: ImageCacheStatus) -> Self {
        self.cache_status = Some(status);
        self
    }

    /// Sets target decoded cache dimensions (`cacheWidth`, `cacheHeight`) for memory budgeting.
    #[must_use]
    pub fn cache_dimensions(mut self, width: u32, height: u32) -> Self {
        self.cache_dims = Some((width.max(1), height.max(1)));
        self
    }

    /// Sets the built-in loading widget preset (`Skeleton`, `Spinner`, `CircularProgress`, `Placeholder`).
    #[must_use]
    pub fn loading_preset(mut self, preset: ImageLoadingPreset) -> Self {
        self.loading_preset = preset;
        self
    }

    /// Supplies incremental download/decode progress (`loaded_bytes`, `total_bytes`).
    #[must_use]
    pub fn loading_progress(mut self, progress: ImageLoadProgress) -> Self {
        self.loading_progress = Some(progress);
        self
    }

    /// Shorthand for [`Self::loading_progress`] from a `0.0..=1.0` completion fraction.
    #[must_use]
    pub fn progress(mut self, fraction: f32) -> Self {
        self.loading_progress = Some(ImageLoadProgress::from_fraction(fraction));
        self
    }

    /// Sets a low-res LQIP placeholder texture displayed while loading (`FadeInImage`).
    #[must_use]
    pub fn placeholder(mut self, id: ImageId) -> Self {
        self.placeholder = Some(id);
        self
    }

    /// Mounts a pre-built custom GPU widget [`NodeId`] while [`ImagePhase::Loading`].
    #[must_use]
    pub fn loading_widget(mut self, node: NodeId) -> Self {
        self.loading_widget = Some(node);
        self
    }

    /// Flutter-style `loadingBuilder` closure invoked only while [`ImagePhase::Loading`].
    #[must_use]
    pub fn loading_builder<F>(mut self, f: F) -> Self
    where
        F: FnOnce(&mut UiArena, &EayTheme, Option<ImageLoadProgress>) -> NodeId + 'static,
    {
        self.loading_builder = Some(Box::new(f));
        self
    }

    /// Attaches a structured [`ImageError`] rendered by the default error card or `error_builder`.
    #[must_use]
    pub fn error(mut self, error: ImageError) -> Self {
        self.error = Some(error);
        self
    }

    /// Mounts a pre-built custom GPU widget [`NodeId`] on [`ImagePhase::Error`] / [`ImagePhase::Empty`].
    #[must_use]
    pub fn error_widget(mut self, node: NodeId) -> Self {
        self.error_widget = Some(node);
        self
    }

    /// Alias for [`Self::error_widget`]: overrides the default `Error` / `Empty` fallback node.
    #[must_use]
    pub fn fallback(mut self, node: NodeId) -> Self {
        self.error_widget = Some(node);
        self
    }

    /// Flutter-style `errorBuilder` closure invoked only on [`ImagePhase::Error`].
    #[must_use]
    pub fn error_builder<F>(mut self, f: F) -> Self
    where
        F: FnOnce(&mut UiArena, &EayTheme, &ImageError) -> NodeId + 'static,
    {
        self.error_builder = Some(Box::new(f));
        self
    }

    /// Flutter-style `frameBuilder` closure wrapping the rendered ready image node.
    #[must_use]
    pub fn frame_builder<F>(mut self, f: F) -> Self
    where
        F: FnOnce(&mut UiArena, &EayTheme, NodeId) -> NodeId + 'static,
    {
        self.frame_builder = Some(Box::new(f));
        self
    }

    /// Smoothly fades the texture in on first mount using `anim_id`.
    #[must_use]
    pub fn fade_in(mut self, anim_id: u64) -> Self {
        self.fade_in_id = Some(anim_id);
        self
    }

    /// Shows a subtle preview/zoom badge when [`Self::on_click`] is wired.
    #[must_use]
    pub fn zoomable(mut self, zoomable: bool) -> Self {
        self.zoomable = zoomable;
        self
    }

    /// Click action (zoom / lightbox). Ignored while loading.
    #[must_use]
    pub fn on_click(mut self, action: impl Into<Action>) -> Self {
        self.on_click = Some(action.into().id());
        self
    }

    /// Renders an interactive Retry button inside the `Error` state dispatching `action`.
    #[must_use]
    pub fn on_retry(mut self, action: impl Into<Action>) -> Self {
        self.on_retry = Some(action.into().id());
        self
    }

    /// Registers an optional load-completed lifecycle action hook.
    #[must_use]
    pub fn on_load(mut self, action: impl Into<Action>) -> Self {
        self.on_load = Some(action.into().id());
        self
    }

    /// Registers an optional load-failed lifecycle action hook.
    #[must_use]
    pub fn on_error(mut self, action: impl Into<Action>) -> Self {
        self.on_error = Some(action.into().id());
        self
    }

    /// Mounts a custom overlay node inside the image frame above the texture.
    #[must_use]
    pub fn overlay(mut self, node: NodeId) -> Self {
        self.overlay = Some(node);
        self
    }

    /// Applies frame overrides.
    #[must_use]
    pub fn style(mut self, style: ImageStyle) -> Self {
        self.style = style;
        self
    }

    /// Applies a universal GPU [`BoxDecoration`] to the outer image frame.
    #[must_use]
    pub fn decoration(mut self, dec: BoxDecoration) -> Self {
        self.decoration = Some(dec);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_style_should_use_surface_and_error_is_not_clickable_while_loading() {
        let t = EayTheme::dark();
        let s = resolve_image_style(&t, ImageStyle::default());
        assert_eq!(s.bg, t.colors.surface);
        let mut arena = UiArena::default();
        let id = Image::new(ImageId(1))
            .phase(ImagePhase::Loading)
            .on_click(Action::from_id(9))
            .build(&mut arena, &t);
        assert_eq!(arena.nodes[id].on_click, None);
    }

    #[test]
    fn image_flutter_constructors_and_builders_should_build_cleanly() {
        let t = EayTheme::dark();
        let mut arena = UiArena::default();
        let net_loading = Image::network("https://cdn.eayui.dev/hero.png")
            .size(200.0, 120.0)
            .progress(0.65)
            .loading_builder(|a, th, p| {
                text(
                    a,
                    p.map(|x| x.label()).unwrap_or_default(),
                    th.colors.text,
                    12.0,
                )
            })
            .build(&mut arena, &t);
        let bad_mem = Image::memory(vec![0, 1, 2, 3])
            .size(160.0, 110.0)
            .error_builder(|a, th, err| text(a, err.code_label(), th.colors.danger, 12.0))
            .build(&mut arena, &t);
        let cached = Image::cached_network("https://cdn.eayui.dev/a.png")
            .cache_key("a-v1")
            .cache_policy(ImageCachePolicy::CacheFirst)
            .cache_status(ImageCacheStatus::Hit)
            .show_source_badge(true)
            .build(&mut arena, &t);
        assert!(!arena.nodes[net_loading].children.is_empty());
        assert!(!arena.nodes[bad_mem].children.is_empty());
        assert!(!arena.nodes[cached].children.is_empty());
    }
}
