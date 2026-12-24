//! Media & Creative Studio block (`studio-01`).

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{flag, pick, set, toggle};
use crate::previews::{DEMO_PHOTOS, ensure_demo_photos};
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, AudioPlayer, Badge, BadgeTone, Button, ButtonVariant,
    ControlSize, CropAspect, IconKind, ImageCompare, ImageCropper, Status, StatusKind,
    VideoChapter, VideoPlayer, ui,
};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    /// Renders `studio-01`: Media & Post-Production Studio combining `VideoPlayer`,
    /// `AudioPlayer`, `ImageCompare`, and `ImageCropper`.
    pub(crate) fn render_block_studio_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        ensure_demo_photos(arena);
        let t = &self.theme;
        let c = &t.colors;
        let playing = flag(arena, 15, 0, false);
        let split = pick(arena, 15, 1, 3, 1);
        let shape = pick(arena, 15, 2, 3, 0);
        let preview_w = self.block_preview_width(arena, 15, max_w);
        let wide = preview_w >= 760.0;

        let half_w = if wide {
            ((preview_w - 40.0) * 0.5).clamp(280.0, 560.0)
        } else {
            (preview_w - 28.0).clamp(280.0, 560.0)
        };

        let smooth_sec = arena.animate_spring(0xB15_0002, if playing { 64.0 } else { 42.0 });

        let smooth_split = arena
            .animate_spring(0xB15_0001, [0.25, 0.5, 0.75][split])
            .clamp(0.05, 0.95);

        let aspect = match shape % 3 {
            1 => CropAspect::Square,
            2 => CropAspect::Ratio4x3,
            _ => CropAspect::Ratio16x9,
        };

        let left_col = ui!(arena, t =>
            Column(
                grow: 1.0,
                basis_0,
                gap: 12.0,
                children: [
                    VideoPlayer(
                        "eayui Launch Film — Master Cut",
                        184.0,
                        poster: DEMO_PHOTOS[0].id,
                        size: (half_w, 200.0),
                        playing: playing,
                        current_secs: smooth_sec,
                        resolution_badge: "4K · 60fps",
                        chapters: [
                            VideoChapter::new("Intro", 0.0),
                            VideoChapter::new("GPU SDF", 48.0),
                            VideoChapter::new("WASM Parity", 112.0),
                        ],
                        on_toggle_play: toggle(15, 0),
                    ),
                    AudioPlayer(
                        "Master Narration Stem (48kHz)",
                        184.0,
                        artist: "Studio Mix · -14 LUFS",
                        badge: "WAV · 24-bit",
                        playing: playing,
                        current_secs: smooth_sec,
                        width: half_w,
                        on_toggle_play: toggle(15, 0),
                    ),
                ],
            )
        );
        let right_col = ui!(arena, t =>
            Column(
                grow: 1.0,
                basis_0,
                gap: 12.0,
                children: [
                    ImageCompare(
                        DEMO_PHOTOS[1].id,
                        DEMO_PHOTOS[2].id,
                        size: (half_w, 178.0),
                        split: smooth_split,
                        labels: ("RAW LOG", "LUT GRADE"),
                    ),
                    AnimatedSwitcher(
                        0xB15_0003,
                        (shape % 3) as u64,
                        ImageCropper(
                            DEMO_PHOTOS[3].id,
                            aspect: aspect,
                            zoom: 1.18,
                            size: (half_w, 178.0),
                            source_px: (1920, 1080),
                        ),
                        preset: AnimatePreset::Fade,
                        motion: t.motion,
                    ),
                ],
            )
        );

        let preview = ui!(arena, t =>
            Column(
                w_full,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                clip,
                children: [
                    Row(
                        w_full,
                        wrap,
                        items_center,
                        justify_between,
                        gap: 8.0,
                        px: 14.0,
                        py: 10.0,
                        bg: c.elevated,
                        border_bottom: (1.0, c.border),
                        children: [
                            Row(
                                wrap,
                                items_center,
                                gap: 6.0,
                                children: [
                                    Badge("Post-Production", tone: BadgeTone::Accent),
                                    Button(
                                        if playing { "Pause Master" } else { "Play Master" },
                                        leading_icon: if playing {
                                            IconKind::Pause
                                        } else {
                                            IconKind::Play
                                        },
                                        variant: ButtonVariant::Primary,
                                        size: ControlSize::Sm,
                                        on_click: toggle(15, 0),
                                    ),
                                    for (i, lbl) in ["Split 25%", "Split 50%", "Split 75%"]
                                        .into_iter()
                                        .enumerate()
                                    {
                                        Button(
                                            lbl,
                                            variant: ButtonVariant::Outline,
                                            size: ControlSize::Sm,
                                            on_click: set(15, 1, i),
                                        )
                                    }
                                ],
                            ),
                            Row(
                                wrap,
                                items_center,
                                gap: 6.0,
                                children: [
                                    for (i, lbl) in ["16:9", "1:1", "4:3"].into_iter().enumerate() {
                                        Button(
                                            lbl,
                                            variant: if shape % 3 == i {
                                                ButtonVariant::Primary
                                            } else {
                                                ButtonVariant::Ghost
                                            },
                                            size: ControlSize::Sm,
                                            on_click: set(15, 2, i),
                                        )
                                    }
                                    Status("GPU Render", StatusKind::Online),
                                ],
                            ),
                        ],
                    ),
                    if wide {
                        Row(w_full, gap: 12.0, p: 14.0, children: [left_col, right_col])
                    } else {
                        Column(w_full, gap: 12.0, p: 14.0, children: [left_col, right_col])
                    }
                ],
            )
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 15,
                slug: "studio-01",
                title: "Media & Post-Production Studio",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }
}
