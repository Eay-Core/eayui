//! Continuation of `image.rs` (split to stay under 600 lines).

use super::*;
use eayui_components::ui;

impl DocsApp {
    pub(crate) fn examples_image(&self, arena: &mut UiArena) -> Vec<NodeId> {
        ensure_demo_photos(arena);
        let t = &self.theme;
        let c = &t.colors;
        let st = &self.preview.image_demo;
        let sources_body = ui!(arena, t =>
            Row(
                wrap,
                justify_center,
                gap: 12.0,
                children: [
                    // 1. Flutter-style Image Sources (network, cached_network, asset, memory, file, empty)
                    Image::network(DEMO_NET_URL)
                        .size(164.0, 108.0)
                        .show_source_badge(true)
                        .caption("Image::network(url)"),
                    Image::cached_network(DEMO_CACHED_URL)
                        .size(164.0, 108.0)
                        .cache_status(ImageCacheStatus::Hit)
                        .show_source_badge(true)
                        .caption("Image::cached_network(url)"),
                    Image::asset(DEMO_ASSET_KEY)
                        .size(164.0, 108.0)
                        .show_source_badge(true)
                        .caption("Image::asset(key)"),
                    Image::memory(demo_memory_png_bytes().to_vec())
                        .size(164.0, 108.0)
                        .show_source_badge(true)
                        .caption("Image::memory(&png_bytes)"),
                    Image::file("/Users/dev/photos/cover.png")
                        .size(164.0, 108.0)
                        .caption("Image::file(path) · Desktop IO"),
                    Image::empty().size(164.0, 108.0).alt("No image yet").caption("Image::empty()"),
                ],
            )
        );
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

        let policy_btns: Vec<NodeId> = [
            ImageCachePolicy::CacheFirst,
            ImageCachePolicy::NetworkFirst,
            ImageCachePolicy::CacheOnly,
            ImageCachePolicy::NoStore,
        ]
        .into_iter()
        .enumerate()
        .map(|(i, pol)| {
            ui!(arena, t =>
                Button(
                    pol.label(),
                    variant: if st.cache_policy == pol {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    },
                    size: ControlSize::Sm,
                    on_click: crate::Msg::Demo(crate::DemoMsg::Img(crate::ImgMsg::CachePolicy(i))),
                )
            )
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
                ui!(arena, t =>
                    Button(
                        lbl,
                        variant: if c_idx == i {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        },
                        size: ControlSize::Sm,
                        on_click: crate::Msg::Demo(crate::DemoMsg::Img(crate::ImgMsg::CacheFetch(i))),
                    )
                )
            })
            .collect();

        let resident_count = st.cache_resident.iter().filter(|&&v| v).count();
        let total_req = st.cache_hits + st.cache_misses;
        let hit_pct = (st.cache_hits * 100).checked_div(total_req).unwrap_or(0);
        let status_tone = match st.cache_last_status {
            ImageCacheStatus::Hit => BadgeTone::Success,
            ImageCacheStatus::Stale => BadgeTone::Warning,
            ImageCacheStatus::Miss => BadgeTone::Accent,
            _ => BadgeTone::Neutral,
        };

        let cache_body = ui!(arena, t =>
            Row(
                wrap,
                items_center,
                justify_center,
                gap: 16.0,
                children: [
                    cached_builder,
                    Column(
                        gap: 8.0,
                        children: [
                            Row(
                                wrap,
                                items_center,
                                gap: 6.0,
                                children: [
                                    ..std::iter::once(ui!(arena, t =>
                                        Text(
                                            "Policy",
                                            color: c.text_muted,
                                            size: 10.5,
                                            family: Mono,
                                        )
                                    )).chain(policy_btns),
                                ],
                            ),
                            Row(
                                wrap,
                                items_center,
                                gap: 6.0,
                                children: [
                                    ..std::iter::once(ui!(arena, t =>
                                        Text("URL", color: c.text_muted, size: 10.5, family: Mono)
                                    )).chain(url_btns),
                                ],
                            ),
                            Row(
                                wrap,
                                gap: 6.0,
                                children: [
                                    Button(
                                        "Re-request URL",
                                        variant: ButtonVariant::Primary,
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Demo(crate::DemoMsg::Img(
                                            crate::ImgMsg::CacheFetch(c_idx),
                                        )),
                                    ),
                                    Button(
                                        "Evict Current",
                                        variant: ButtonVariant::Outline,
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Demo(crate::DemoMsg::Img(
                                            crate::ImgMsg::CacheEvict,
                                        )),
                                    ),
                                    Button(
                                        "Clear Cache",
                                        variant: ButtonVariant::Outline,
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Demo(crate::DemoMsg::Img(
                                            crate::ImgMsg::CacheClear,
                                        )),
                                    ),
                                    Button(
                                        if st.cache_offline {
                                            "Mode: Offline"
                                        } else {
                                            "Mode: Online"
                                        },
                                        variant: if st.cache_offline {
                                            ButtonVariant::Danger
                                        } else {
                                            ButtonVariant::Secondary
                                        },
                                        size: ControlSize::Sm,
                                        on_click: crate::Msg::Demo(crate::DemoMsg::Img(
                                            crate::ImgMsg::CacheToggleOffline,
                                        )),
                                    ),
                                ],
                            ),
                            Column(
                                gap: 6.0,
                                p: 10.0,
                                bg: c.surface,
                                border: (1.0, c.border),
                                rounded: t.radius.md,
                                children: [
                                    Row(
                                        items_center,
                                        gap: 8.0,
                                        children: [
                                            Badge(st.cache_last_status.label(), tone: status_tone),
                                            Text(
                                                c_photo.cdn_url,
                                                color: c.text_muted,
                                                size: 10.5,
                                                family: Mono,
                                            ),
                                        ],
                                    ),
                                    Text(
                                        format!(
                                            "Cached: {resident_count}/4 (* = in LRU)  ·  Hits: {}  ·  Misses: {}  ·  Evictions: {}  ·  Hit Rate: {hit_pct}%",
                                            st.cache_hits, st.cache_misses, st.cache_evictions
                                        ),
                                        color: c.text_secondary,
                                        size: 10.5,
                                        family: Mono,
                                    ),
                                ],
                            ),
                        ],
                    ),
                ],
            )
        );
        let ex_cache = self.anchored_img_example(
            arena,
            ANCHOR_IMAGE_CACHE,
            "Cached Network Image & LRU Cache Control",
            "Test CacheFirst, NetworkFirst, CacheOnly, and NoStore policies, evict entries, or toggle Offline mode to observe cache hits, stale fallback, and CacheMiss errors.",
            cache_body,
        );

        // 3. Custom Loading Widgets & loading_builder
        let prog = ImageLoadProgress::new(u64::from(st.loading_pct) * 4_200, Some(420_000));

        let pct_btns: Vec<NodeId> = [25u8, 50, 68, 92]
            .into_iter()
            .enumerate()
            .map(|(i, p)| ui!(arena, t =>
                Button(
                    format!("{p}%"),
                    variant: if st.loading_pct == p {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Outline
                    },
                    size: ControlSize::Sm,
                    on_click: crate::Msg::Demo(crate::DemoMsg::Img(crate::ImgMsg::LoadingPct(i))),
                )
            ))
            .collect();
        let loading_body = ui!(arena, t =>
            Column(
                items_center,
                gap: 12.0,
                children: [
                    Row(
                        wrap,
                        justify_center,
                        gap: 12.0,
                        children: [
                            Image(
                                DEMO_PHOTOS[0].id,
                                size: (148.0, 114.0),
                                phase: ImagePhase::Loading,
                                loading_preset: ImageLoadingPreset::Skeleton,
                                caption: "Skeleton Shimmer",
                            ),
                            Image(
                                DEMO_PHOTOS[0].id,
                                size: (148.0, 114.0),
                                phase: ImagePhase::Loading,
                                loading_preset: ImageLoadingPreset::Spinner,
                                loading_progress: prog,
                                caption: "Spinner + %",
                            ),
                            Image(
                                DEMO_PHOTOS[0].id,
                                size: (148.0, 114.0),
                                phase: ImagePhase::Loading,
                                loading_preset: ImageLoadingPreset::CircularProgress,
                                loading_progress: prog,
                                caption: "CircularProgress",
                            ),
                            Image(
                                DEMO_PHOTOS[0].id,
                                size: (148.0, 114.0),
                                phase: ImagePhase::Loading,
                                placeholder: LQIP_PHOTO_ID,
                                loading_progress: prog,
                                caption: "LQIP Placeholder",
                            ),
                            Image::network(DEMO_NET_URL)
                                .size(172.0, 114.0)
                                .phase(ImagePhase::Loading)
                                .loading_progress(prog)
                                .loading_builder(|arena, th, progress| {
                                    let frac = progress.and_then(|p| p.fraction()).unwrap_or(0.0);
                                    let kb = progress.map(|p| p.loaded_bytes / 1024).unwrap_or(0);
                                    ui!(arena, th =>
                                        Column(
                                            w_full,
                                            h_full,
                                            p: 12.0,
                                            gap: 7.0,
                                            items_center,
                                            justify_center,
                                            bg: th.colors.elevated,
                                            children: [
                                                Row(
                                                    items_center,
                                                    gap: 6.0,
                                                    children: [
                                                        Spinner::new().size(13.0).build(arena, th),
                                                        Text(
                                                            "Downloading...",
                                                            color: th.colors.text,
                                                            size: 11.0,
                                                            weight: Medium,
                                                        ),
                                                    ],
                                                ),
                                                ProgressBar::new(140.0, frac).build(arena, th),
                                                Text(
                                                    format!("{kb} KB / 410 KB"),
                                                    color: th.colors.text_muted,
                                                    size: 10.0,
                                                    family: Mono,
                                                ),
                                            ],
                                        )
                                    )
                                })
                                .caption("Custom loading_builder"),
                        ],
                    ),
                    Row(
                        items_center,
                        gap: 6.0,
                        children: [
                            ..std::iter::once(ui!(arena, t =>
                                Text("Progress", color: c.text_muted, size: 11.0, family: Mono)
                            )).chain(pct_btns),
                        ],
                    ),
                ],
            )
        );
        let ex_loading = self.anchored_img_example(
            arena,
            ANCHOR_IMAGE_LOADING,
            "Loading Handlers & Custom loading_builder",
            "Use built-in Skeleton, Spinner, CircularProgress, LQIP placeholder(id), or supply any custom GPU widget via loading_widget / loading_builder(|arena, theme, progress| ...).",
            loading_body,
        );

        // 4. Error Handlers, error_builder & Live Retry
        let active_err = st.active_error();

        let err_btns: Vec<NodeId> = ["HTTP 404", "HTTP 504", "Decode", "Offline"]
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
                    on_click: crate::Msg::Demo(crate::DemoMsg::Img(crate::ImgMsg::ErrorKind(i))),
                )
            ))
            .collect();
        let reset_err_btn = ui!(arena, t =>
            Button(
                "Trigger Error Again",
                variant: ButtonVariant::Ghost,
                size: ControlSize::Sm,
                on_click: crate::Msg::Demo(crate::DemoMsg::Img(crate::ImgMsg::ErrorReset)),
            )
        );
        let errors_body = ui!(arena, t =>
            Column(
                items_center,
                gap: 12.0,
                children: [
                    Row(
                        wrap,
                        justify_center,
                        gap: 14.0,
                        children: [
                            Image(
                                DEMO_PHOTOS[2].id,
                                size: (196.0, 128.0),
                                phase: if st.retry_recovered {
                                    ImagePhase::Ready
                                } else {
                                    ImagePhase::Error
                                },
                                error: active_err.clone(),
                                on_retry: crate::Msg::Demo(crate::DemoMsg::Img(crate::ImgMsg::Retry)),
                                caption: if st.retry_recovered {
                                    "Recovered via Retry!"
                                } else {
                                    "Default ImageError + Retry"
                                },
                            ),
                            Image::network("https://cdn.eayui.dev/broken.webp")
                                .size(214.0, 128.0)
                                .phase(if st.retry_recovered {
                                    ImagePhase::Ready
                                } else {
                                    ImagePhase::Error
                                })
                                .error(active_err)
                                .error_builder(|arena, th, err| ui!(arena, th =>
                                    Column(
                                        w_full,
                                        h_full,
                                        p: 10.0,
                                        gap: 6.0,
                                        items_center,
                                        justify_center,
                                        bg: th.colors.elevated,
                                        children: [
                                            Badge::new(err.code_label())
                                                .tone(BadgeTone::Danger)
                                                .build(arena, th),
                                            Text(
                                                err.summary(),
                                                color: th.colors.text_secondary,
                                                size: 10.5,
                                            ),
                                            Button::new("Retry Fetch")
                                                .variant(ButtonVariant::Primary)
                                                .size(ControlSize::Sm)
                                                .on_click(crate::Msg::Demo(crate::DemoMsg::Img(
                                                    crate::ImgMsg::Retry,
                                                )))
                                                .build(arena, th),
                                        ],
                                    )
                                ))
                                .caption("Custom error_builder(|a, t, err|)"),
                            Image(
                                DEMO_PHOTOS[0].id,
                                size: (176.0, 128.0),
                                phase: ImagePhase::Error,
                                error_widget: Column(
                                    w_full,
                                    h_full,
                                    items_center,
                                    justify_center,
                                    gap: 4.0,
                                    bg: c.surface,
                                    children: [
                                        Icon(IconKind::Sparkles, size: 16.0, color: c.accent),
                                        Text(
                                            "Fallback Artwork",
                                            color: c.text_secondary,
                                            size: 11.0,
                                            weight: Medium,
                                        ),
                                    ],
                                ),
                                caption: "Custom .error_widget(node)",
                            ),
                        ],
                    ),
                    Row(
                        wrap,
                        items_center,
                        gap: 6.0,
                        children: [
                            ..std::iter::once(ui!(arena, t =>
                                Text("Simulate", color: c.text_muted, size: 11.0, family: Mono)
                            ))
                                .chain(err_btns)
                                .chain(std::iter::once(reset_err_btn)),
                        ],
                    ),
                ],
            )
        );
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
        ui!(arena =>
            Column(
                w_full,
                anchor: anchor,
                child: self.example_frame(arena, title, desc, body),
            )
        )
    }
}
