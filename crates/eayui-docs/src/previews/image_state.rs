//! Interactive state, hero preview, CachedNetwork LRU cache controller, loading/error
//! playground state, and root `ImageLightbox` overlay for `/docs/components/image`.

use super::image_textures::{DEMO_PHOTOS, LQIP_PHOTO_ID, ensure_demo_photos};
use crate::DocsApp;
use eayui_components::{
    Button, ButtonVariant, ControlSize, Image, ImageCachePolicy, ImageCacheStatus, ImageError,
    ImageLightbox, ImageLoadProgress, ImageLoadingPreset, ImagePhase, ImageShape, clamp_zoom, ui,
};
use eayui_core::{ActionId, EayTheme, ImageFit, NodeId, UiArena};

mod parts;
#[allow(unused_imports)]
pub(crate) use parts::*;

/// Switches hero photo (`12_600..12_604`).
pub const ACT_IMG_PHOTO_BASE: ActionId = 12_600;
/// Switches hero `ImageFit` (`12_604..12_607`).
pub const ACT_IMG_FIT_BASE: ActionId = 12_604;
/// Switches hero `ImageShape` (`12_608..12_612`).
pub const ACT_IMG_SHAPE_BASE: ActionId = 12_608;
/// Switches hero `ImagePhase` (`12_612..12_616`).
pub const ACT_IMG_PHASE_BASE: ActionId = 12_612;
/// Toggles caption scrim overlay vs figcaption below.
pub const ACT_IMG_TOGGLE_CAPTION_MODE: ActionId = 12_616;
/// Toggles hairline frame border.
pub const ACT_IMG_TOGGLE_BORDER: ActionId = 12_617;
/// Retries / toggles the live Error example card.
pub const ACT_IMG_RETRY: ActionId = 12_618;
/// Opens `ImageLightbox` at gallery index `0..4` (`12_620..12_624`).
pub const ACT_IMG_LIGHTBOX_OPEN_BASE: ActionId = 12_620;
/// Closes `ImageLightbox`.
pub const ACT_IMG_LIGHTBOX_CLOSE: ActionId = 12_625;
/// Previous image in `ImageLightbox`.
pub const ACT_IMG_LIGHTBOX_PREV: ActionId = 12_626;
/// Next image in `ImageLightbox`.
pub const ACT_IMG_LIGHTBOX_NEXT: ActionId = 12_627;
/// Zooms in inside `ImageLightbox`.
pub const ACT_IMG_LIGHTBOX_ZOOM_IN: ActionId = 12_628;
/// Zooms out inside `ImageLightbox`.
pub const ACT_IMG_LIGHTBOX_ZOOM_OUT: ActionId = 12_629;
/// Resets zoom to 100% inside `ImageLightbox`.
pub const ACT_IMG_LIGHTBOX_ZOOM_RESET: ActionId = 12_630;
/// Toggles `Contain` / `Cover` inside `ImageLightbox`.
pub const ACT_IMG_LIGHTBOX_TOGGLE_FIT: ActionId = 12_631;
/// Switches `ImageCachePolicy` (`12_632..12_636`).
pub const ACT_IMG_CACHE_POLICY_BASE: ActionId = 12_632;
/// Requests / re-fetches active cached network URL (`0..4`: `12_636..12_640`).
pub const ACT_IMG_CACHE_FETCH_BASE: ActionId = 12_636;
/// Evicts the active URL from the simulated LRU cache.
pub const ACT_IMG_CACHE_EVICT: ActionId = 12_640;
/// Clears all cached URLs from the simulated LRU cache.
pub const ACT_IMG_CACHE_CLEAR: ActionId = 12_641;
/// Toggles simulated offline mode in CachedNetwork demo.
pub const ACT_IMG_CACHE_TOGGLE_OFFLINE: ActionId = 12_642;
/// Switches loading progress preset (`25%`, `50%`, `68%`, `92%`: `12_644..12_648`).
pub const ACT_IMG_LOADING_PCT_BASE: ActionId = 12_644;
/// Switches hero loading preset (`12_648..12_652`).
pub const ACT_IMG_LOADING_PRESET_BASE: ActionId = 12_648;
/// Switches simulated `ImageError` kind (`12_652..12_656`).
pub const ACT_IMG_ERROR_KIND_BASE: ActionId = 12_652;
/// Resets error recovery state back to error for testing Retry again.
pub const ACT_IMG_ERROR_RESET: ActionId = 12_656;

/// Interactive state for the `/docs/components/image` preview, examples, cache, and lightbox.
#[derive(Debug, Clone)]
pub struct ImageDemoState {
    /// Active hero photo index (`0..4`).
    pub photo_idx: usize,
    /// Active hero [`ImageFit`].
    pub fit: ImageFit,
    /// Active hero [`ImageShape`].
    pub shape: ImageShape,
    /// Active hero [`ImagePhase`].
    pub phase: ImagePhase,
    /// Active hero loading preset (`0=Skeleton`, `1=Spinner`, `2=CircularProgress`, `3=LQIP`).
    pub loading_preset_idx: usize,
    /// Download progress percentage (`25`, `50`, `68`, `92`) for loading demos.
    pub loading_pct: u8,
    /// Active simulated error kind (`0=HTTP 404`, `1=HTTP 504`, `2=Decode`, `3=Offline`).
    pub error_kind_idx: usize,
    /// Whether the hero caption overlays the image (`true`) or sits below (`false`).
    pub caption_overlay: bool,
    /// Whether the hero hairline border is visible.
    pub bordered: bool,
    /// Whether the live Error + Retry example card has recovered.
    pub retry_recovered: bool,
    /// CachedNetwork demo: active photo index (`0..4`).
    pub cache_photo_idx: usize,
    /// CachedNetwork demo: selected [`ImageCachePolicy`].
    pub cache_policy: ImageCachePolicy,
    /// CachedNetwork demo: which of the 4 CDN URLs are currently cached.
    pub cache_resident: [bool; 4],
    /// CachedNetwork demo: last request status.
    pub cache_last_status: ImageCacheStatus,
    /// CachedNetwork demo: whether offline mode is active.
    pub cache_offline: bool,
    /// CachedNetwork demo: last request error if offline/CacheOnly missed.
    pub cache_last_error: Option<ImageError>,
    /// CachedNetwork demo: cumulative cache hits.
    pub cache_hits: u32,
    /// CachedNetwork demo: cumulative cache misses.
    pub cache_misses: u32,
    /// CachedNetwork demo: cumulative cache evictions.
    pub cache_evictions: u32,
    /// Whether `ImageLightbox` is currently mounted over the viewport.
    pub lightbox_open: bool,
    /// Active gallery index inside `ImageLightbox` (`0..4`).
    pub lightbox_idx: usize,
    /// Active zoom scale inside `ImageLightbox` (`0.5..=2.5`).
    pub lightbox_zoom: f32,
    /// Active [`ImageFit`] inside `ImageLightbox`.
    pub lightbox_fit: ImageFit,
}

impl Default for ImageDemoState {
    fn default() -> Self {
        Self {
            photo_idx: 0,
            fit: ImageFit::Cover,
            shape: ImageShape::Rounded,
            phase: ImagePhase::Ready,
            loading_preset_idx: 2,
            loading_pct: 68,
            error_kind_idx: 1,
            caption_overlay: true,
            bordered: true,
            retry_recovered: false,
            cache_photo_idx: 0,
            cache_policy: ImageCachePolicy::CacheFirst,
            cache_resident: [true, true, false, false],
            cache_last_status: ImageCacheStatus::Hit,
            cache_offline: false,
            cache_last_error: None,
            cache_hits: 3,
            cache_misses: 2,
            cache_evictions: 0,
            lightbox_open: false,
            lightbox_idx: 0,
            lightbox_zoom: 1.0,
            lightbox_fit: ImageFit::Contain,
        }
    }
}

impl ImageDemoState {
    /// Returns the currently selected simulated [`ImageError`].
    #[must_use]
    pub fn active_error(&self) -> ImageError {
        match self.error_kind_idx % 4 {
            0 => ImageError::HttpStatus {
                status: 404,
                message: "Object not found on CDN".into(),
            },
            1 => ImageError::HttpStatus {
                status: 504,
                message: "Upstream gateway timeout".into(),
            },
            2 => ImageError::Decode("Corrupt WebP header bytes".into()),
            _ => ImageError::Network("Device offline · DNS unreachable".into()),
        }
    }

    /// Returns the currently selected hero [`ImageLoadingPreset`].
    #[must_use]
    pub fn active_loading_preset(&self) -> ImageLoadingPreset {
        match self.loading_preset_idx % 4 {
            0 => ImageLoadingPreset::Skeleton,
            1 => ImageLoadingPreset::Spinner,
            2 => ImageLoadingPreset::CircularProgress,
            _ => ImageLoadingPreset::Placeholder(LQIP_PHOTO_ID),
        }
    }
}

/// Builds the interactive hero stage for `/docs/components/image`.
pub fn build_image_preview(arena: &mut UiArena, t: &EayTheme, st: &ImageDemoState) -> NodeId {
    ensure_demo_photos(arena);
    let c = &t.colors;
    let photo = DEMO_PHOTOS[st.photo_idx % DEMO_PHOTOS.len()];

    let (w, h) = match st.shape {
        ImageShape::Circle => (180.0, 180.0),
        ImageShape::Pill => (280.0, 124.0),
        _ => (320.0, 196.0),
    };

    let progress = ImageLoadProgress::new(u64::from(st.loading_pct) * 4_200, Some(420_000));

    let fit_btns: Vec<NodeId> = [
        (ImageFit::Cover, "Cover"),
        (ImageFit::Contain, "Contain"),
        (ImageFit::Fill, "Fill"),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (f, lbl))| {
        ui!(arena, t =>
            Button(
                lbl,
                variant: if st.fit == f { ButtonVariant::Primary } else { ButtonVariant::Outline },
                size: ControlSize::Sm,
                on_click: crate::Msg::Demo(crate::DemoMsg::Img(crate::ImgMsg::Fit(i))),
            )
        )
    })
    .collect();

    let shape_btns: Vec<NodeId> = [
        (ImageShape::Rounded, "Rounded"),
        (ImageShape::Square, "Square"),
        (ImageShape::Circle, "Circle"),
        (ImageShape::Pill, "Pill"),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (sh, lbl))| ui!(arena, t =>
        Button(
            lbl,
            variant: if st.shape == sh { ButtonVariant::Primary } else { ButtonVariant::Outline },
            size: ControlSize::Sm,
            on_click: crate::Msg::Demo(crate::DemoMsg::Img(crate::ImgMsg::Shape(i))),
        )
    ))
    .collect();

    let phase_btns: Vec<NodeId> = [
        (ImagePhase::Ready, "Ready"),
        (ImagePhase::Loading, "Loading"),
        (ImagePhase::Error, "Error"),
        (ImagePhase::Empty, "Empty"),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (ph, lbl))| ui!(arena, t =>
        Button(
            lbl,
            variant: if st.phase == ph { ButtonVariant::Primary } else { ButtonVariant::Outline },
            size: ControlSize::Sm,
            on_click: crate::Msg::Demo(crate::DemoMsg::Img(crate::ImgMsg::Phase(i))),
        )
    ))
    .collect();

    let cap_btn = ui!(arena, t =>
        Button(
            if st.caption_overlay { "Caption: Scrim" } else { "Caption: Below" },
            variant: ButtonVariant::Secondary,
            size: ControlSize::Sm,
            on_click: crate::Msg::Demo(crate::DemoMsg::Img(crate::ImgMsg::ToggleCaptionMode)),
        )
    );
    let border_btn = ui!(arena, t =>
        Button(
            if st.bordered { "Border: On" } else { "Border: Off" },
            variant: ButtonVariant::Ghost,
            size: ControlSize::Sm,
            on_click: crate::Msg::Demo(crate::DemoMsg::Img(crate::ImgMsg::ToggleBorder)),
        )
    );
    let lightbox_btn = ui!(arena, t =>
        Button(
            "Open Lightbox",
            variant: ButtonVariant::Outline,
            size: ControlSize::Sm,
            on_click: crate::Msg::Demo(crate::DemoMsg::Img(crate::ImgMsg::LightboxOpen(
                st.photo_idx % DEMO_PHOTOS.len(),
            ))),
        )
    );

    ui!(arena, t =>
        Column(
            w_full,
            items_center,
            gap: 12.0,
            children: [
                Text(photo.filename, color: c.text_secondary, size: 11.5, weight: Medium),
                Image(
                    photo.id,
                    size: (w, h),
                    fit: st.fit,
                    shape: st.shape,
                    phase: st.phase,
                    loading_preset: st.active_loading_preset(),
                    loading_progress: progress,
                    error: st.active_error(),
                    bordered: st.bordered,
                    alt: "Failed to load texture",
                    badge: photo.badge,
                    caption: format!("{} · {}", photo.title, photo.meta),
                    caption_overlay: st.caption_overlay,
                    zoomable: true,
                    on_click: crate::Msg::Demo(crate::DemoMsg::Img(crate::ImgMsg::LightboxOpen(
                        st.photo_idx % DEMO_PHOTOS.len(),
                    ))),
                    on_retry: crate::Msg::Demo(crate::DemoMsg::Img(crate::demo_msg::ImgMsg::Phase(0))),
                ),
                Row(
                    items_center,
                    justify_center,
                    gap: 8.0,
                    children: [
                        for (i, p) in DEMO_PHOTOS.iter().enumerate() {
                            let active = i == st.photo_idx % DEMO_PHOTOS.len();
                            Row(
                                p: 2.0,
                                rounded: t.radius.md,
                                border: (
                                    if active { 1.5 } else { 1.0 },
                                    if active { c.accent } else { c.border },
                                ),
                                child: Image(
                                    p.id,
                                    size: (58.0, 38.0),
                                    fit: ImageFit::Cover,
                                    bordered: false,
                                    on_click: crate::Msg::Demo(crate::DemoMsg::Img(crate::ImgMsg::Photo(
                                        i,
                                    ))),
                                ),
                            )
                        }
                    ],
                ),
                Row(
                    wrap,
                    items_center,
                    justify_center,
                    gap: 6.0,
                    children: [
                        ..std::iter::once(ui!(arena, t =>
                            Text("Fit", color: c.text_muted, size: 11.0, family: Mono)
                        ))
                            .chain(fit_btns)
                            .chain(std::iter::once(ui!(arena, t =>
                                Text("Shape", color: c.text_muted, size: 11.0, family: Mono)
                            )))
                            .chain(shape_btns),
                    ],
                ),
                Row(
                    wrap,
                    items_center,
                    justify_center,
                    gap: 6.0,
                    children: [
                        ..std::iter::once(ui!(arena, t =>
                            Text("Phase", color: c.text_muted, size: 11.0, family: Mono)
                        )).chain(phase_btns).chain([
                            cap_btn,
                            border_btn,
                            lightbox_btn,
                        ]),
                    ],
                ),
                // Context-sensitive quick switcher when previewing Loading or Error phases
                if st.phase == ImagePhase::Loading {
                    let lp_btns: Vec<NodeId> = ["Skeleton", "Spinner", "Progress Ring", "LQIP"]
                        .into_iter()
                        .enumerate()
                        .map(|(i, lbl)| ui!(arena, t =>
                            Button(
                                lbl,
                                variant: if st.loading_preset_idx == i {
                                    ButtonVariant::Primary
                                } else {
                                    ButtonVariant::Outline
                                },
                                size: ControlSize::Sm,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Img(
                                    crate::ImgMsg::LoadingPreset(i),
                                )),
                            )
                        ))
                        .collect();
                    Row(
                        wrap,
                        items_center,
                        justify_center,
                        gap: 6.0,
                        children: [
                            ..std::iter::once(ui!(arena, t =>
                                Text("Loader", color: c.text_muted, size: 11.0, family: Mono)
                            )).chain(lp_btns),
                        ],
                    )
                } else if st.phase == ImagePhase::Error {
                    let ek_btns: Vec<NodeId> = ["HTTP 404", "HTTP 504", "Decode", "Offline"]
                        .into_iter()
                        .enumerate()
                        .map(|(i, lbl)| ui!(arena, t =>
                            Button(
                                lbl,
                                variant: if st.error_kind_idx == i {
                                    ButtonVariant::Primary
                                } else {
                                    ButtonVariant::Outline
                                },
                                size: ControlSize::Sm,
                                on_click: crate::Msg::Demo(crate::DemoMsg::Img(crate::ImgMsg::ErrorKind(
                                    i,
                                ))),
                            )
                        ))
                        .collect();
                    Row(
                        wrap,
                        items_center,
                        justify_center,
                        gap: 6.0,
                        children: [
                            ..std::iter::once(ui!(arena, t =>
                                Text("Error", color: c.text_muted, size: 11.0, family: Mono)
                            )).chain(ek_btns),
                        ],
                    )
                }
                Text(
                    "Click the hero image to launch GPU ImageLightbox, or scroll down for Network, CachedNetwork, Asset, Memory, File, and Custom Builders.",
                    color: c.text_muted,
                    size: 11.0,
                ),
            ],
        )
    )
}

fn evaluate_cached_request(st: &mut ImageDemoState, idx: usize) {
    let i = idx % 4;
    let url = DEMO_PHOTOS[i].cdn_url;
    let cached = st.cache_resident[i];
    st.cache_last_error = None;
    match st.cache_policy {
        ImageCachePolicy::CacheFirst => {
            if cached {
                st.cache_hits += 1;
                st.cache_last_status = ImageCacheStatus::Hit;
            } else if st.cache_offline {
                st.cache_misses += 1;
                st.cache_last_status = ImageCacheStatus::Miss;
                st.cache_last_error =
                    Some(ImageError::Network("Offline · cannot fetch URL".into()));
            } else {
                st.cache_misses += 1;
                st.cache_resident[i] = true;
                st.cache_last_status = ImageCacheStatus::Miss;
            }
        }
        ImageCachePolicy::NetworkFirst => {
            if st.cache_offline {
                if cached {
                    st.cache_hits += 1;
                    st.cache_last_status = ImageCacheStatus::Stale;
                } else {
                    st.cache_misses += 1;
                    st.cache_last_status = ImageCacheStatus::Miss;
                    st.cache_last_error =
                        Some(ImageError::Network("Offline · no cached fallback".into()));
                }
            } else {
                st.cache_resident[i] = true;
                st.cache_last_status = ImageCacheStatus::Miss;
            }
        }
        ImageCachePolicy::CacheOnly => {
            if cached {
                st.cache_hits += 1;
                st.cache_last_status = ImageCacheStatus::Hit;
            } else {
                st.cache_misses += 1;
                st.cache_last_status = ImageCacheStatus::Miss;
                st.cache_last_error = Some(ImageError::CacheMiss(url.into()));
            }
        }
        ImageCachePolicy::NoStore => {
            if st.cache_offline {
                st.cache_last_status = ImageCacheStatus::Bypass;
                st.cache_last_error = Some(ImageError::Network(
                    "Offline · NoStore bypasses cache".into(),
                ));
            } else {
                st.cache_last_status = ImageCacheStatus::Bypass;
            }
        }
    }
}
