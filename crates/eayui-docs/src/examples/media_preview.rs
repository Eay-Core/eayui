//! "Examples & Variants" sections for the 10 new Media, File Preview, Terminal,
//! QR Code, and Image Cropper documentation pages.

use crate::DocsApp;
use crate::catalog::ComponentId;
use crate::previews::{DEMO_PHOTOS, SAMPLE_CSV_SEMI, ensure_demo_photos, sample_doc_pages};
use eayui_components::{
    AudioPlayer, AudioPlayerStyle, AudioPlayerVariant, CropAspect, CsvViewer, DocumentViewer,
    FilePreview, ImageCompare, ImageCompareOrientation, ImageCropper, JsonViewer, QrCode,
    QrCodeStyle, Terminal, TerminalLine, TerminalTone, VideoPlayer, ui,
};
use eayui_core::{NodeId, Rgba, UiArena};

impl DocsApp {
    pub(super) fn examples_media_preview(
        &self,
        arena: &mut UiArena,
        id: ComponentId,
    ) -> Vec<NodeId> {
        ensure_demo_photos(arena);
        let t = &self.theme;
        let mp = &self.preview.media_preview;

        match id {
            ComponentId::AudioPlayer => {
                let voice_note = ui!(arena, t =>
                    AudioPlayer(
                        "Voice Note",
                        42.0,
                        variant: AudioPlayerVariant::Compact,
                        playing: mp.audio_compact_playing,
                        current_secs: 16.0,
                        speed: mp.audio_speed,
                        width: 340.0,
                        on_toggle_play: crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::AudioCompactPlay)),
                        on_cycle_speed: crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::AudioSpeed)),
                    )
                );
                let custom_wave = ui!(arena, t =>
                    AudioPlayer(
                        "Podcast Ep. 14 — Rust GPU UI",
                        1840.0,
                        artist: "Systems Engineering Weekly",
                        badge: "OPUS · 128kbps",
                        current_secs: 612.0,
                        width: 420.0,
                        style: AudioPlayerStyle {
                            wave_active: Some(Rgba::rgba8(16, 185, 129, 255)),
                            ..Default::default()
                        },
                    )
                );
                vec![
                    self.example_frame(
                        arena,
                        "Compact Voice Note Mode",
                        "Pill-shaped inline player suited for AI chats, comments, and voice memos.",
                        voice_note,
                    ),
                    self.example_frame(
                        arena,
                        "Custom Waveform Accent",
                        "Override played waveform colour via AudioPlayerStyle::wave_active.",
                        custom_wave,
                    ),
                ]
            }
            ComponentId::VideoPlayer => {
                let minimal = ui!(arena, t =>
                    VideoPlayer(
                        "Shader Profiling Clip",
                        95.0,
                        poster: DEMO_PHOTOS[3].id,
                        size: (400.0, 210.0),
                        resolution_badge: "720p",
                        current_secs: 32.0,
                    )
                );
                vec![self.example_frame(
                    arena,
                    "Compact Clip Without Chapters",
                    "Minimal embedded video frame with poster texture, scrub bar, and transport controls.",
                    minimal,
                )]
            }
            ComponentId::ImageCompare => {
                let vert = ui!(arena, t =>
                    ImageCompare(
                        DEMO_PHOTOS[1].id,
                        DEMO_PHOTOS[3].id,
                        size: (380.0, 220.0),
                        orientation: ImageCompareOrientation::Vertical,
                        split: 0.45,
                        labels: ("TOP PASS", "FINAL COMPOSITE"),
                    )
                );
                vec![self.example_frame(
                    arena,
                    "Vertical Split Comparator",
                    "Switch to ImageCompareOrientation::Vertical for top-versus-bottom inspection.",
                    vert,
                )]
            }
            ComponentId::FilePreview => {
                let code_card = ui!(arena, t =>
                    FilePreview(
                        "shader.wgsl",
                        size_label: "4.1 KB",
                        mime_type: "text/wgsl",
                        text_content: "@fragment\nfn fs_main(in: VertexOut) -> @location(0) vec4<f32> {\n    return textureSampleLevel(t_img, s_img, in.uv, 0.0);\n}",
                    )
                );
                vec![self.example_frame(
                    arena,
                    "Source Code Auto-Detection",
                    "Extensions like .rs, .wgsl, .ts, and .toml automatically dispatch to CodeBlock.",
                    code_card,
                )]
            }
            ComponentId::CsvViewer => {
                let semi = ui!(arena, t =>
                    CsvViewer(
                        SAMPLE_CSV_SEMI,
                        filename: "europe_export.csv",
                        show_row_numbers: false,
                    )
                );
                vec![self.example_frame(
                    arena,
                    "Auto Semicolon Detection & Clean Mode",
                    "European semicolon-delimited CSV files are auto-detected without manual configuration.",
                    semi,
                )]
            }
            ComponentId::JsonViewer => {
                let nested_auto = ui!(arena, t =>
                    JsonViewer(
                        r#"{"deployment":{"id":"dpl_9Kx4","status":"ready","regions":["sin1","hnd1","sfo1"]},"limits":{"max_fps":120,"vram_mb":512,"fallback":null}}"#,
                        title: "deploy_config.json",
                        collapsed_paths: ["$.limits".to_string()],
                    )
                );
                let compact = ui!(arena, t =>
                    JsonViewer(
                        r#"{"status":200,"ok":true,"latency_ms":1.4,"region":"asia-east1","error":null}"#,
                        title: "healthcheck.json",
                        show_line_numbers: false,
                    )
                );
                let parse_err = ui!(arena, t =>
                    JsonViewer(r#"{"status": 200, "broken": [1, 2, }"#, title: "malformed.json")
                );
                vec![
                    self.example_frame(
                        arena,
                        "Zero-Config Interactive Tree (Uncontrolled)",
                        "Works out of the box without manual ActionIds — click any container to fold/unfold or any leaf to inspect its JSONPath.",
                        nested_auto,
                    ),
                    self.example_frame(
                        arena,
                        "Compact Flat Payload (No Line Numbers)",
                        "Disable the line-number gutter with show_line_numbers(false) for tight inspector drawers.",
                        compact,
                    ),
                    self.example_frame(
                        arena,
                        "Inline JSON Parse Error",
                        "Malformed payloads surface the exact byte offset without panicking.",
                        parse_err,
                    ),
                ]
            }
            ComponentId::DocumentViewer => {
                let single = ui!(arena, t =>
                    DocumentViewer(
                        "release-notes.pdf",
                        sample_doc_pages(),
                        current_page: 1,
                        show_thumbnails: false,
                        zoom: 0.85,
                    )
                );
                vec![self.example_frame(
                    arena,
                    "Distraction-Free Reading Mode",
                    "Hide the thumbnail rail with show_thumbnails(false) for narrow panes or drawers.",
                    single,
                )]
            }
            ComponentId::Terminal => {
                let build_log = ui!(arena, t =>
                    Terminal(
                        "CI Build Output",
                        [
                            TerminalLine::command("cargo xtask check --full"),
                            TerminalLine::toned(
                                "   Compiling eayui-core v0.14.0",
                                TerminalTone::Muted,
                            ),
                            TerminalLine::toned(
                                "   Compiling eayui-components v0.14.0",
                                TerminalTone::Muted,
                            ),
                            TerminalLine::toned(
                                "PASS: 184 unit tests · 0 clippy warnings · <= 600 LOC",
                                TerminalTone::Success,
                            ),
                        ],
                        cwd: "/ci/runner",
                    )
                );
                vec![self.example_frame(
                    arena,
                    "Read-Only CI Build Log",
                    "Use Terminal without quick commands as a clean colour-coded deployment console.",
                    build_log,
                )]
            }
            ComponentId::QrCode => {
                let row = ui!(arena, t =>
                    Row(
                        wrap,
                        justify_center,
                        gap: 18.0,
                        children: [
                            QrCode(
                                "https://eayui.dev",
                                size: 144.0,
                                label: "Classic Square",
                                caption: "Version 1 · 21x21",
                            ),
                            QrCode(
                                "https://eayui.dev/docs",
                                size: 144.0,
                                rounded_modules: true,
                                label: "Emerald Rounded",
                                caption: "Custom fg tint",
                                style: QrCodeStyle {
                                    fg: Some(Rgba::rgba8(6, 95, 70, 255)),
                                    ..Default::default()
                                },
                            ),
                            QrCode(
                                "otpauth://totp/eayui?secret=KZXW6YTBOI",
                                size: 144.0,
                                label: "Cobalt 2FA",
                                caption: "Version 2 · 25x25",
                                style: QrCodeStyle {
                                    fg: Some(Rgba::rgba8(29, 78, 216, 255)),
                                    ..Default::default()
                                },
                            ),
                        ],
                    )
                );
                vec![self.example_frame(
                    arena,
                    "Module Shapes & Brand Tints",
                    "Every matrix is encoded with real GF(256) Reed-Solomon ECC so phone cameras scan them cleanly.",
                    row,
                )]
            }
            ComponentId::ImageCropper => {
                let avatar_crop = ui!(arena, t =>
                    ImageCropper(
                        DEMO_PHOTOS[3].id,
                        aspect: CropAspect::Square,
                        zoom: 1.3,
                        size: (340.0, 220.0),
                        source_px: (1024, 1024),
                    )
                );
                vec![self.example_frame(
                    arena,
                    "1:1 Square Avatar Crop",
                    "Lock CropAspect::Square with 1.3x zoom for profile photo workflows.",
                    avatar_crop,
                )]
            }
            _ => Vec::new(),
        }
    }
}
