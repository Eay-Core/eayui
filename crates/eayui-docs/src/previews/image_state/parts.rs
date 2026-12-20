//! Continuation of `image_state.rs` (split to stay under 600 lines).

use super::*;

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
            ACT_IMG_TOGGLE_CAPTION_MODE => {
                st.caption_overlay = !st.caption_overlay;
                true
            }
            ACT_IMG_TOGGLE_BORDER => {
                st.bordered = !st.bordered;
                true
            }
            ACT_IMG_RETRY => {
                st.retry_recovered = true;
                true
            }
            ACT_IMG_ERROR_RESET => {
                st.retry_recovered = false;
                true
            }
            id if (ACT_IMG_LIGHTBOX_OPEN_BASE..ACT_IMG_LIGHTBOX_OPEN_BASE + 4).contains(&id) => {
                st.lightbox_idx = (id - ACT_IMG_LIGHTBOX_OPEN_BASE) as usize;
                st.lightbox_zoom = 1.0;
                st.lightbox_open = true;
                true
            }
            ACT_IMG_LIGHTBOX_CLOSE => {
                st.lightbox_open = false;
                true
            }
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
            ACT_IMG_LIGHTBOX_ZOOM_IN => {
                st.lightbox_zoom = clamp_zoom(st.lightbox_zoom + 0.25);
                true
            }
            ACT_IMG_LIGHTBOX_ZOOM_OUT => {
                st.lightbox_zoom = clamp_zoom(st.lightbox_zoom - 0.25);
                true
            }
            ACT_IMG_LIGHTBOX_ZOOM_RESET => {
                st.lightbox_zoom = 1.0;
                true
            }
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
        ImageLightbox::new(
            true,
            photo.id,
            crate::Msg::Demo(crate::DemoMsg::Img(crate::ImgMsg::LightboxClose)),
        )
        .title(photo.filename)
        .caption(photo.title)
        .meta(photo.meta)
        .index_label(format!("{} / {}", idx + 1, DEMO_PHOTOS.len()))
        .zoom(st.lightbox_zoom)
        .fit(st.lightbox_fit)
        .on_navigate(
            crate::Msg::Demo(crate::DemoMsg::Img(crate::ImgMsg::LightboxPrev)),
            crate::Msg::Demo(crate::DemoMsg::Img(crate::ImgMsg::LightboxNext)),
        )
        .on_zoom_controls(
            crate::Msg::Demo(crate::DemoMsg::Img(crate::ImgMsg::LightboxZoomOut)),
            crate::Msg::Demo(crate::DemoMsg::Img(crate::ImgMsg::LightboxZoomReset)),
            crate::Msg::Demo(crate::DemoMsg::Img(crate::ImgMsg::LightboxZoomIn)),
        )
        .on_toggle_fit(crate::Msg::Demo(crate::DemoMsg::Img(
            crate::ImgMsg::LightboxToggleFit,
        )))
        .build(arena, &self.theme)
    }
}
