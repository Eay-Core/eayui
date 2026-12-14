//! Interactive state, hero preview, CachedNetwork LRU cache controller, loading/error
//! playground state, and root `ImageLightbox` overlay for `/docs/components/image`.

use crate::DocsApp;
use super::image_textures::{DEMO_PHOTOS, LQIP_PHOTO_ID, ensure_demo_photos};
use eayui_components::{
    Button, ButtonVariant, ControlSize, Image, ImageCachePolicy, ImageCacheStatus, ImageError,
    ImageLightbox, ImageLoadProgress, ImageLoadingPreset, ImagePhase, ImageShape, clamp_zoom,
};
use eayui_core::{ActionId, EayTheme, ImageFit, NodeId, UiArena, div, text, text_medium, text_mono};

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
    let hero = Image::new(photo.id)
        .size(w, h)
        .fit(st.fit)
        .shape(st.shape)
        .phase(st.phase)
        .loading_preset(st.active_loading_preset())
        .loading_progress(progress)
        .error(st.active_error())
        .bordered(st.bordered)
        .alt("Failed to load texture")
        .badge(photo.badge)
        .caption(format!("{} · {}", photo.title, photo.meta))
        .caption_overlay(st.caption_overlay)
        .zoomable(true)
        .on_click(ACT_IMG_LIGHTBOX_OPEN_BASE + (st.photo_idx % DEMO_PHOTOS.len()) as u64)
        .on_retry(ACT_IMG_PHASE_BASE)
        .build(arena, t);

    let fit_btns: Vec<NodeId> = [
        (ImageFit::Cover, "Cover"),
        (ImageFit::Contain, "Contain"),
        (ImageFit::Fill, "Fill"),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (f, lbl))| {
        Button::new(lbl)
            .variant(if st.fit == f { ButtonVariant::Primary } else { ButtonVariant::Outline })
            .size(ControlSize::Sm)
            .on_click(ACT_IMG_FIT_BASE + i as u64)
            .build(arena, t)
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
    .map(|(i, (sh, lbl))| {
        Button::new(lbl)
            .variant(if st.shape == sh { ButtonVariant::Primary } else { ButtonVariant::Outline })
            .size(ControlSize::Sm)
            .on_click(ACT_IMG_SHAPE_BASE + i as u64)
            .build(arena, t)
    })
    .collect();

    let phase_btns: Vec<NodeId> = [
        (ImagePhase::Ready, "Ready"),
        (ImagePhase::Loading, "Loading"),
        (ImagePhase::Error, "Error"),
        (ImagePhase::Empty, "Empty"),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (ph, lbl))| {
        Button::new(lbl)
            .variant(if st.phase == ph { ButtonVariant::Primary } else { ButtonVariant::Outline })
            .size(ControlSize::Sm)
            .on_click(ACT_IMG_PHASE_BASE + i as u64)
            .build(arena, t)
    })
    .collect();

    let cap_btn = Button::new(if st.caption_overlay { "Caption: Scrim" } else { "Caption: Below" })
        .variant(ButtonVariant::Secondary)
        .size(ControlSize::Sm)
        .on_click(ACT_IMG_TOGGLE_CAPTION_MODE)
        .build(arena, t);
    let border_btn = Button::new(if st.bordered { "Border: On" } else { "Border: Off" })
        .variant(ButtonVariant::Ghost)
        .size(ControlSize::Sm)
        .on_click(ACT_IMG_TOGGLE_BORDER)
        .build(arena, t);
    let lightbox_btn = Button::new("Open Lightbox")
        .variant(ButtonVariant::Outline)
        .size(ControlSize::Sm)
        .on_click(ACT_IMG_LIGHTBOX_OPEN_BASE + (st.photo_idx % DEMO_PHOTOS.len()) as u64)
        .build(arena, t);

    let thumbs: Vec<NodeId> = DEMO_PHOTOS
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let active = i == st.photo_idx % DEMO_PHOTOS.len();
            let th = Image::new(p.id)
                .size(58.0, 38.0)
                .fit(ImageFit::Cover)
                .bordered(false)
                .on_click(ACT_IMG_PHOTO_BASE + i as u64)
                .build(arena, t);
            div()
                .row()
                .p(2.0)
                .rounded(t.radius.md)
                .border(if active { 1.5 } else { 1.0 }, if active { c.accent } else { c.border })
                .child(th)
                .build(arena)
        })
        .collect();

    let row_fit = div()
        .row()
        .wrap()
        .items_center()
        .justify_center()
        .gap(6.0)
        .children(
            std::iter::once(text_mono(arena, "Fit", c.text_muted, 11.0))
                .chain(fit_btns)
                .chain(std::iter::once(text_mono(arena, "Shape", c.text_muted, 11.0)))
                .chain(shape_btns),
        )
        .build(arena);

    let row_phase = div()
        .row()
        .wrap()
        .items_center()
        .justify_center()
        .gap(6.0)
        .children(
            std::iter::once(text_mono(arena, "Phase", c.text_muted, 11.0))
                .chain(phase_btns)
                .chain([cap_btn, border_btn, lightbox_btn]),
        )
        .build(arena);

    let mut kids = vec![
        text_medium(arena, photo.filename, c.text_secondary, 11.5),
        hero,
        div().row().items_center().justify_center().gap(8.0).children(thumbs).build(arena),
        row_fit,
        row_phase,
    ];

    // Context-sensitive quick switcher when previewing Loading or Error phases
    if st.phase == ImagePhase::Loading {
        let lp_btns: Vec<NodeId> = ["Skeleton", "Spinner", "Progress Ring", "LQIP"]
            .into_iter()
            .enumerate()
            .map(|(i, lbl)| {
                Button::new(lbl)
                    .variant(if st.loading_preset_idx == i { ButtonVariant::Primary } else { ButtonVariant::Outline })
                    .size(ControlSize::Sm)
                    .on_click(ACT_IMG_LOADING_PRESET_BASE + i as u64)
                    .build(arena, t)
            })
            .collect();
        kids.push(
            div()
                .row()
                .wrap()
                .items_center()
                .justify_center()
                .gap(6.0)
                .children(std::iter::once(text_mono(arena, "Loader", c.text_muted, 11.0)).chain(lp_btns))
                .build(arena),
        );
    } else if st.phase == ImagePhase::Error {
        let ek_btns: Vec<NodeId> = ["HTTP 404", "HTTP 504", "Decode", "Offline"]
            .into_iter()
            .enumerate()
            .map(|(i, lbl)| {
                Button::new(lbl)
                    .variant(if st.error_kind_idx == i { ButtonVariant::Primary } else { ButtonVariant::Outline })
                    .size(ControlSize::Sm)
                    .on_click(ACT_IMG_ERROR_KIND_BASE + i as u64)
                    .build(arena, t)
            })
            .collect();
        kids.push(
            div()
                .row()
                .wrap()
                .items_center()
                .justify_center()
                .gap(6.0)
                .children(std::iter::once(text_mono(arena, "Error", c.text_muted, 11.0)).chain(ek_btns))
                .build(arena),
        );
    }

    kids.push(text(
        arena,
        "Click the hero image to launch GPU ImageLightbox, or scroll down for Network, CachedNetwork, Asset, Memory, File, and Custom Builders.",
        c.text_muted,
        11.0,
    ));

    div().col().w_full().items_center().gap(12.0).children(kids).build(arena)
}

impl DocsApp {
    /// Handles interactive actions for `/docs/components/image` and [`ImageLightbox`].
    pub(crate) fn handle_image_action(&mut self, action_id: ActionId) -> bool {
        let st = &mut self.preview.image_demo;
        match action_id {
            id if (ACT_IMG_PHOTO_BASE..ACT_IMG_PHOTO_BASE + 4).contains(&id) => {
                st.photo_idx = (id - ACT_IMG_PHOTO_BASE) as usize;
                st.phase = ImagePhase::Ready;
                true
            }
            id if (ACT_IMG_FIT_BASE..ACT_IMG_FIT_BASE + 3).contains(&id) => {
                st.fit = match id - ACT_IMG_FIT_BASE {
                    0 => ImageFit::Cover,
                    1 => ImageFit::Contain,
                    _ => ImageFit::Fill,
                };
                true
            }
            id if (ACT_IMG_SHAPE_BASE..ACT_IMG_SHAPE_BASE + 4).contains(&id) => {
                st.shape = match id - ACT_IMG_SHAPE_BASE {
                    0 => ImageShape::Rounded,
                    1 => ImageShape::Square,
                    2 => ImageShape::Circle,
                    _ => ImageShape::Pill,
                };
                true
            }
            id if (ACT_IMG_PHASE_BASE..ACT_IMG_PHASE_BASE + 4).contains(&id) => {
                st.phase = match id - ACT_IMG_PHASE_BASE {
                    0 => ImagePhase::Ready,
                    1 => ImagePhase::Loading,
                    2 => ImagePhase::Error,
                    _ => ImagePhase::Empty,
                };
                true
            }
            ACT_IMG_TOGGLE_CAPTION_MODE => { st.caption_overlay = !st.caption_overlay; true }
            ACT_IMG_TOGGLE_BORDER => { st.bordered = !st.bordered; true }
            ACT_IMG_RETRY => { st.retry_recovered = true; true }
            ACT_IMG_ERROR_RESET => { st.retry_recovered = false; true }
            id if (ACT_IMG_LIGHTBOX_OPEN_BASE..ACT_IMG_LIGHTBOX_OPEN_BASE + 4).contains(&id) => {
                st.lightbox_idx = (id - ACT_IMG_LIGHTBOX_OPEN_BASE) as usize;
                st.lightbox_zoom = 1.0;
                st.lightbox_open = true;
                true
            }
            ACT_IMG_LIGHTBOX_CLOSE => { st.lightbox_open = false; true }
            ACT_IMG_LIGHTBOX_PREV => {
                st.lightbox_idx = (st.lightbox_idx + DEMO_PHOTOS.len() - 1) % DEMO_PHOTOS.len();
                st.lightbox_zoom = 1.0;
                true
            }
            ACT_IMG_LIGHTBOX_NEXT => {
                st.lightbox_idx = (st.lightbox_idx + 1) % DEMO_PHOTOS.len();
                st.lightbox_zoom = 1.0;
                true
            }
            ACT_IMG_LIGHTBOX_ZOOM_IN => { st.lightbox_zoom = clamp_zoom(st.lightbox_zoom + 0.25); true }
            ACT_IMG_LIGHTBOX_ZOOM_OUT => { st.lightbox_zoom = clamp_zoom(st.lightbox_zoom - 0.25); true }
            ACT_IMG_LIGHTBOX_ZOOM_RESET => { st.lightbox_zoom = 1.0; true }
            ACT_IMG_LIGHTBOX_TOGGLE_FIT => {
                st.lightbox_fit = match st.lightbox_fit {
                    ImageFit::Contain => ImageFit::Cover,
                    _ => ImageFit::Contain,
                };
                true
            }
            id if (ACT_IMG_CACHE_POLICY_BASE..ACT_IMG_CACHE_POLICY_BASE + 4).contains(&id) => {
                st.cache_policy = match id - ACT_IMG_CACHE_POLICY_BASE {
                    0 => ImageCachePolicy::CacheFirst,
                    1 => ImageCachePolicy::NetworkFirst,
                    2 => ImageCachePolicy::CacheOnly,
                    _ => ImageCachePolicy::NoStore,
                };
                evaluate_cached_request(st, st.cache_photo_idx);
                true
            }
            id if (ACT_IMG_CACHE_FETCH_BASE..ACT_IMG_CACHE_FETCH_BASE + 4).contains(&id) => {
                let idx = (id - ACT_IMG_CACHE_FETCH_BASE) as usize;
                st.cache_photo_idx = idx;
                evaluate_cached_request(st, idx);
                true
            }
            ACT_IMG_CACHE_EVICT => {
                let idx = st.cache_photo_idx % 4;
                if st.cache_resident[idx] {
                    st.cache_resident[idx] = false;
                    st.cache_evictions += 1;
                }
                st.cache_last_status = ImageCacheStatus::Miss;
                st.cache_last_error = if st.cache_policy == ImageCachePolicy::CacheOnly {
                    Some(ImageError::CacheMiss(DEMO_PHOTOS[idx].cdn_url.into()))
                } else {
                    None
                };
                true
            }
            ACT_IMG_CACHE_CLEAR => {
                let evicted = st.cache_resident.iter().filter(|&&v| v).count() as u32;
                st.cache_resident = [false; 4];
                st.cache_evictions += evicted;
                st.cache_last_status = ImageCacheStatus::Miss;
                st.cache_last_error = None;
                true
            }
            ACT_IMG_CACHE_TOGGLE_OFFLINE => {
                st.cache_offline = !st.cache_offline;
                evaluate_cached_request(st, st.cache_photo_idx);
                true
            }
            id if (ACT_IMG_LOADING_PCT_BASE..ACT_IMG_LOADING_PCT_BASE + 4).contains(&id) => {
                st.loading_pct = match id - ACT_IMG_LOADING_PCT_BASE {
                    0 => 25,
                    1 => 50,
                    2 => 68,
                    _ => 92,
                };
                true
            }
            id if (ACT_IMG_LOADING_PRESET_BASE..ACT_IMG_LOADING_PRESET_BASE + 4).contains(&id) => {
                st.loading_preset_idx = (id - ACT_IMG_LOADING_PRESET_BASE) as usize;
                true
            }
            id if (ACT_IMG_ERROR_KIND_BASE..ACT_IMG_ERROR_KIND_BASE + 4).contains(&id) => {
                st.error_kind_idx = (id - ACT_IMG_ERROR_KIND_BASE) as usize;
                st.retry_recovered = false;
                true
            }
            _ => false,
        }
    }

    /// Mounts the root-level [`ImageLightbox`] overlay whenever open.
    pub(crate) fn build_image_lightbox_overlay(&self, arena: &mut UiArena) -> Option<NodeId> {
        let st = &self.preview.image_demo;
        if !st.lightbox_open {
            return None;
        }
        ensure_demo_photos(arena);
        let idx = st.lightbox_idx % DEMO_PHOTOS.len();
        let photo = DEMO_PHOTOS[idx];
        ImageLightbox::new(true, photo.id, ACT_IMG_LIGHTBOX_CLOSE)
            .title(photo.filename)
            .caption(photo.title)
            .meta(photo.meta)
            .index_label(format!("{} / {}", idx + 1, DEMO_PHOTOS.len()))
            .zoom(st.lightbox_zoom)
            .fit(st.lightbox_fit)
            .on_navigate(ACT_IMG_LIGHTBOX_PREV, ACT_IMG_LIGHTBOX_NEXT)
            .on_zoom_controls(
                ACT_IMG_LIGHTBOX_ZOOM_OUT,
                ACT_IMG_LIGHTBOX_ZOOM_RESET,
                ACT_IMG_LIGHTBOX_ZOOM_IN,
            )
            .on_toggle_fit(ACT_IMG_LIGHTBOX_TOGGLE_FIT)
            .build(arena, &self.theme)
    }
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
                st.cache_last_error = Some(ImageError::Network("Offline · cannot fetch URL".into()));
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
                    st.cache_last_error = Some(ImageError::Network("Offline · no cached fallback".into()));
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
                st.cache_last_error = Some(ImageError::Network("Offline · NoStore bypasses cache".into()));
            } else {
                st.cache_last_status = ImageCacheStatus::Bypass;
            }
        }
    }
}
