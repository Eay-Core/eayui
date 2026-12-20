//! Continuation of `image.rs` (split to stay under 600 lines).

use super::*;

impl DocsApp {
    pub(crate) fn examples_image(&self, arena: &mut UiArena) -> Vec<NodeId> {
        ensure_demo_photos(arena);
        let t = &self.theme;
        let c = &t.colors;
        let st = &self.preview.image_demo;

        // 1. Flutter-style Image Sources (network, cached_network, asset, memory, file, empty)
        let src_net = Image::network(DEMO_NET_URL)
            .size(164.0, 108.0)
            .show_source_badge(true)
            .caption("Image::network(url)")
            .build(arena, t);
        let src_cached = Image::cached_network(DEMO_CACHED_URL)
            .size(164.0, 108.0)
            .cache_status(ImageCacheStatus::Hit)
            .show_source_badge(true)
            .caption("Image::cached_network(url)")
            .build(arena, t);
        let src_asset = Image::asset(DEMO_ASSET_KEY)
            .size(164.0, 108.0)
            .show_source_badge(true)
            .caption("Image::asset(key)")
            .build(arena, t);
        let src_memory = Image::memory(demo_memory_png_bytes().to_vec())
            .size(164.0, 108.0)
            .show_source_badge(true)
            .caption("Image::memory(&png_bytes)")
            .build(arena, t);
        let src_file = Image::file("/Users/dev/photos/cover.png")
            .size(164.0, 108.0)
            .caption("Image::file(path) · Desktop IO")
            .build(arena, t);
        let src_empty = Image::empty()
            .size(164.0, 108.0)
            .alt("No image yet")
            .caption("Image::empty()")
            .build(arena, t);
        let sources_body = div()
            .row()
            .wrap()
            .justify_center()
            .gap(12.0)
            .children([
                src_net, src_cached, src_asset, src_memory, src_file, src_empty,
            ])
            .build(arena);
        let ex_sources = self.anchored_img_example(
            arena,
            ANCHOR_IMAGE_SOURCES,
            "Image Sources (Network, CachedNetwork, Asset, Memory, File, Empty)",
            "Flutter-style constructors backed by ImageRegistry: Image::memory decodes real PNG/JPEG/WebP bytes via decode_rgba8, while Image::file reads local disk on desktop and fails cleanly in WASM.",
            sources_body,
        );

        // 2. Cached Network Image & Live LRU Cache Inspector
        let c_idx = st.cache_photo_idx % DEMO_PHOTOS.len();
        let c_photo = DEMO_PHOTOS[c_idx];
        let cache_phase = if st.cache_last_error.is_some()
            || (!st.cache_resident[c_idx] && st.cache_policy == ImageCachePolicy::CacheOnly)
        {
            ImagePhase::Error
        } else {
            ImagePhase::Ready
        };
        let mut cached_builder = Image::new(c_photo.id)
            .size(230.0, 146.0)
            .fit(ImageFit::Cover)
            .phase(cache_phase)
            .badge(st.cache_last_status.label())
            .caption(format!(
                "{} · {}",
                c_photo.filename,
                st.cache_policy.label()
            ))
            .caption_overlay(true)
            .on_retry(crate::Msg::Demo(crate::DemoMsg::Img(
                crate::ImgMsg::CacheFetch(c_idx),
            )));
        if let Some(ref err) = st.cache_last_error {
            cached_builder = cached_builder.error(err.clone());
        }
        let cached_frame = cached_builder.build(arena, t);

        let policy_btns: Vec<NodeId> = [
            ImageCachePolicy::CacheFirst,
            ImageCachePolicy::NetworkFirst,
            ImageCachePolicy::CacheOnly,
            ImageCachePolicy::NoStore,
        ]
        .into_iter()
        .enumerate()
        .map(|(i, pol)| {
            Button::new(pol.label())
                .variant(if st.cache_policy == pol {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Outline
                })
                .size(ControlSize::Sm)
                .on_click(crate::Msg::Demo(crate::DemoMsg::Img(
                    crate::ImgMsg::CachePolicy(i),
                )))
                .build(arena, t)
        })
        .collect();
        let url_btns: Vec<NodeId> = DEMO_PHOTOS
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let cached = st.cache_resident[i];
                let lbl = if cached {
                    format!("{} *", p.badge)
                } else {
                    p.badge.to_string()
                };
                Button::new(lbl)
                    .variant(if c_idx == i {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Demo(crate::DemoMsg::Img(
                        crate::ImgMsg::CacheFetch(i),
                    )))
                    .build(arena, t)
            })
            .collect();
        let cache_ops = div()
            .row()
            .wrap()
            .gap(6.0)
            .children([
                Button::new("Re-request URL")
                    .variant(ButtonVariant::Primary)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Demo(crate::DemoMsg::Img(
                        crate::ImgMsg::CacheFetch(c_idx),
                    )))
                    .build(arena, t),
                Button::new("Evict Current")
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Demo(crate::DemoMsg::Img(
                        crate::ImgMsg::CacheEvict,
                    )))
                    .build(arena, t),
                Button::new("Clear Cache")
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Demo(crate::DemoMsg::Img(
                        crate::ImgMsg::CacheClear,
                    )))
                    .build(arena, t),
                Button::new(if st.cache_offline {
                    "Mode: Offline"
                } else {
                    "Mode: Online"
                })
                .variant(if st.cache_offline {
                    ButtonVariant::Danger
                } else {
                    ButtonVariant::Secondary
                })
                .size(ControlSize::Sm)
                .on_click(crate::Msg::Demo(crate::DemoMsg::Img(
                    crate::ImgMsg::CacheToggleOffline,
                )))
                .build(arena, t),
            ])
            .build(arena);

        let resident_count = st.cache_resident.iter().filter(|&&v| v).count();
        let total_req = st.cache_hits + st.cache_misses;
        let hit_pct = (st.cache_hits * 100).checked_div(total_req).unwrap_or(0);
        let status_tone = match st.cache_last_status {
            ImageCacheStatus::Hit => BadgeTone::Success,
            ImageCacheStatus::Stale => BadgeTone::Warning,
            ImageCacheStatus::Miss => BadgeTone::Accent,
            _ => BadgeTone::Neutral,
        };
        let stats_box = div()
            .col()
            .gap(6.0)
            .p(10.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children([
                        Badge::new(st.cache_last_status.label()).tone(status_tone).build(arena, t),
                        text_mono(arena, c_photo.cdn_url, c.text_muted, 10.5),
                    ])
                    .build(arena),
                text_mono(
                    arena,
                    format!(
                        "Cached: {resident_count}/4 (* = in LRU)  ·  Hits: {}  ·  Misses: {}  ·  Evictions: {}  ·  Hit Rate: {hit_pct}%",
                        st.cache_hits, st.cache_misses, st.cache_evictions
                    ),
                    c.text_secondary,
                    10.5,
                ),
            ])
            .build(arena);

        let cache_controls = div()
            .col()
            .gap(8.0)
            .children([
                div()
                    .row()
                    .wrap()
                    .items_center()
                    .gap(6.0)
                    .children(
                        std::iter::once(text_mono(arena, "Policy", c.text_muted, 10.5))
                            .chain(policy_btns),
                    )
                    .build(arena),
                div()
                    .row()
                    .wrap()
                    .items_center()
                    .gap(6.0)
                    .children(
                        std::iter::once(text_mono(arena, "URL", c.text_muted, 10.5))
                            .chain(url_btns),
                    )
                    .build(arena),
                cache_ops,
                stats_box,
            ])
            .build(arena);

        let cache_body = div()
            .row()
            .wrap()
            .items_center()
            .justify_center()
            .gap(16.0)
            .children([cached_frame, cache_controls])
            .build(arena);
        let ex_cache = self.anchored_img_example(
            arena,
            ANCHOR_IMAGE_CACHE,
            "Cached Network Image & LRU Cache Control",
            "Test CacheFirst, NetworkFirst, CacheOnly, and NoStore policies, evict entries, or toggle Offline mode to observe cache hits, stale fallback, and CacheMiss errors.",
            cache_body,
        );

        // 3. Custom Loading Widgets & loading_builder
        let prog = ImageLoadProgress::new(u64::from(st.loading_pct) * 4_200, Some(420_000));
        let l_skel = Image::new(DEMO_PHOTOS[0].id)
            .size(148.0, 114.0)
            .phase(ImagePhase::Loading)
            .loading_preset(ImageLoadingPreset::Skeleton)
            .caption("Skeleton Shimmer")
            .build(arena, t);
        let l_spin = Image::new(DEMO_PHOTOS[0].id)
            .size(148.0, 114.0)
            .phase(ImagePhase::Loading)
            .loading_preset(ImageLoadingPreset::Spinner)
            .loading_progress(prog)
            .caption("Spinner + %")
            .build(arena, t);
        let l_ring = Image::new(DEMO_PHOTOS[0].id)
            .size(148.0, 114.0)
            .phase(ImagePhase::Loading)
            .loading_preset(ImageLoadingPreset::CircularProgress)
            .loading_progress(prog)
            .caption("CircularProgress")
            .build(arena, t);
        let l_lqip = Image::new(DEMO_PHOTOS[0].id)
            .size(148.0, 114.0)
            .phase(ImagePhase::Loading)
            .placeholder(LQIP_PHOTO_ID)
            .loading_progress(prog)
            .caption("LQIP Placeholder")
            .build(arena, t);
        let l_custom = Image::network(DEMO_NET_URL)
            .size(172.0, 114.0)
            .phase(ImagePhase::Loading)
            .loading_progress(prog)
            .loading_builder(|a, th, progress| {
                let frac = progress.and_then(|p| p.fraction()).unwrap_or(0.0);
                let kb = progress.map(|p| p.loaded_bytes / 1024).unwrap_or(0);
                div()
                    .col()
                    .w_full()
                    .h_full()
                    .p(12.0)
                    .gap(7.0)
                    .items_center()
                    .justify_center()
                    .bg(th.colors.elevated)
                    .children([
                        div()
                            .row()
                            .items_center()
                            .gap(6.0)
                            .children([
                                Spinner::new().size(13.0).build(a, th),
                                text_medium(a, "Downloading...", th.colors.text, 11.0),
                            ])
                            .build(a),
                        ProgressBar::new(140.0, frac).build(a, th),
                        text_mono(a, format!("{kb} KB / 410 KB"), th.colors.text_muted, 10.0),
                    ])
                    .build(a)
            })
            .caption("Custom loading_builder")
            .build(arena, t);

        let pct_btns: Vec<NodeId> = [25u8, 50, 68, 92]
            .into_iter()
            .enumerate()
            .map(|(i, p)| {
                Button::new(format!("{p}%"))
                    .variant(if st.loading_pct == p {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Demo(crate::DemoMsg::Img(
                        crate::ImgMsg::LoadingPct(i),
                    )))
                    .build(arena, t)
            })
            .collect();
        let loading_cards = div()
            .row()
            .wrap()
            .justify_center()
            .gap(12.0)
            .children([l_skel, l_spin, l_ring, l_lqip, l_custom])
            .build(arena);
        let pct_bar = div()
            .row()
            .items_center()
            .gap(6.0)
            .children(
                std::iter::once(text_mono(arena, "Progress", c.text_muted, 11.0)).chain(pct_btns),
            )
            .build(arena);
        let loading_body = div()
            .col()
            .items_center()
            .gap(12.0)
            .children([loading_cards, pct_bar])
            .build(arena);
        let ex_loading = self.anchored_img_example(
            arena,
            ANCHOR_IMAGE_LOADING,
            "Loading Handlers & Custom loading_builder",
            "Use built-in Skeleton, Spinner, CircularProgress, LQIP placeholder(id), or supply any custom GPU widget via loading_widget / loading_builder(|arena, theme, progress| ...).",
            loading_body,
        );

        // 4. Error Handlers, error_builder & Live Retry
        let active_err = st.active_error();
        let err_default = Image::new(DEMO_PHOTOS[2].id)
            .size(196.0, 128.0)
            .phase(if st.retry_recovered {
                ImagePhase::Ready
            } else {
                ImagePhase::Error
            })
            .error(active_err.clone())
            .on_retry(crate::Msg::Demo(crate::DemoMsg::Img(crate::ImgMsg::Retry)))
            .caption(if st.retry_recovered {
                "Recovered via Retry!"
            } else {
                "Default ImageError + Retry"
            })
            .build(arena, t);

        let err_builder = Image::network("https://cdn.eayui.dev/broken.webp")
            .size(214.0, 128.0)
            .phase(if st.retry_recovered {
                ImagePhase::Ready
            } else {
                ImagePhase::Error
            })
            .error(active_err)
            .error_builder(|a, th, err| {
                div()
                    .col()
                    .w_full()
                    .h_full()
                    .p(10.0)
                    .gap(6.0)
                    .items_center()
                    .justify_center()
                    .bg(th.colors.elevated)
                    .children([
                        Badge::new(err.code_label())
                            .tone(BadgeTone::Danger)
                            .build(a, th),
                        text(a, err.summary(), th.colors.text_secondary, 10.5),
                        Button::new("Retry Fetch")
                            .variant(ButtonVariant::Primary)
                            .size(ControlSize::Sm)
                            .on_click(crate::Msg::Demo(crate::DemoMsg::Img(crate::ImgMsg::Retry)))
                            .build(a, th),
                    ])
                    .build(a)
            })
            .caption("Custom error_builder(|a, t, err|)")
            .build(arena, t);

        let custom_err_node = div()
            .col()
            .w_full()
            .h_full()
            .items_center()
            .justify_center()
            .gap(4.0)
            .bg(c.surface)
            .children([
                Icon::new(IconKind::Sparkles)
                    .size(16.0)
                    .color(c.accent)
                    .build(arena, t),
                text_medium(arena, "Fallback Artwork", c.text_secondary, 11.0),
            ])
            .build(arena);
        let err_widget = Image::new(DEMO_PHOTOS[0].id)
            .size(176.0, 128.0)
            .phase(ImagePhase::Error)
            .error_widget(custom_err_node)
            .caption("Custom .error_widget(node)")
            .build(arena, t);

        let err_btns: Vec<NodeId> = ["HTTP 404", "HTTP 504", "Decode", "Offline"]
            .into_iter()
            .enumerate()
            .map(|(i, lbl)| {
                Button::new(lbl)
                    .variant(if st.error_kind_idx == i {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    })
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Demo(crate::DemoMsg::Img(
                        crate::ImgMsg::ErrorKind(i),
                    )))
                    .build(arena, t)
            })
            .collect();
        let reset_err_btn = Button::new("Trigger Error Again")
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Demo(crate::DemoMsg::Img(
                crate::ImgMsg::ErrorReset,
            )))
            .build(arena, t);
        let err_row = div()
            .row()
            .wrap()
            .justify_center()
            .gap(14.0)
            .children([err_default, err_builder, err_widget])
            .build(arena);
        let err_toolbar = div()
            .row()
            .wrap()
            .items_center()
            .gap(6.0)
            .children(
                std::iter::once(text_mono(arena, "Simulate", c.text_muted, 11.0))
                    .chain(err_btns)
                    .chain(std::iter::once(reset_err_btn)),
            )
            .build(arena);
        let errors_body = div()
            .col()
            .items_center()
            .gap(12.0)
            .children([err_row, err_toolbar])
            .build(arena);
        let ex_errors = self.anchored_img_example(
            arena,
            ANCHOR_IMAGE_ERRORS,
            "Error Handlers, error_builder & Retry Recovery",
            "Structured ImageError diagnostics (HttpStatus, Network, Decode, AssetNotFound, CacheMiss) with built-in Retry CTA or full custom error_builder closures.",
            errors_body,
        );

        let [ex_fit, ex_overlays, ex_gallery] = self.examples_image_layout(arena);

        vec![
            ex_sources,
            ex_cache,
            ex_loading,
            ex_errors,
            ex_fit,
            ex_overlays,
            ex_gallery,
        ]
    }

    pub(crate) fn anchored_img_example(
        &self,
        arena: &mut UiArena,
        anchor: u64,
        title: &str,
        desc: &str,
        body: NodeId,
    ) -> NodeId {
        let card = self.example_frame(arena, title, desc, body);
        div().col().w_full().anchor(anchor).child(card).build(arena)
    }
}
