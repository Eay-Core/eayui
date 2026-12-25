//! Catalog documentation entries for the 10 Media, File Preview, Terminal,
//! QR Code, and Image Editing components.

use super::{Category, ComponentDoc, ComponentId};

pub(super) const DOCS: &[ComponentDoc] = &[
    ComponentDoc {
        id: ComponentId::AudioPlayer,
        slug: "audio-player",
        name: "AudioPlayer",
        category: Category::DataDisplay,
        summary: "Interactive GPU audio player with draggable waveform scrubber, play/pause, speed, volume, and compact voice-note mode.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{AudioPlayer, AudioPlayerVariant};",
        code_example: "AudioPlayer::new(\"Midnight Synth.flac\", 214.0)\n    .artist(\"eayui Studio\")\n    .badge(\"FLAC · 96kHz\")\n    .playing(state.playing)\n    .current_secs(state.pos)\n    .speed(state.speed)\n    .on_toggle_play(ACT_PLAY)\n    .on_seek_drag(ACT_SEEK)\n    .build(arena, &theme);",
        props: &[
            (
                "new(title, duration)",
                "&str, f32",
                "Track title and total length in seconds",
            ),
            (
                "variant(v)",
                "AudioPlayerVariant",
                "Full Card or Compact voice-note pill",
            ),
            (
                "playing / current_secs",
                "bool, f32",
                "Playback state and current position",
            ),
            (
                "peaks(iter)",
                "IntoIterator<Item = f32>",
                "Custom normalized waveform bar peaks",
            ),
            (
                "on_seek_drag / on_volume_drag",
                "ActionId",
                "Interactive waveform & volume scrubbing",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::LyricsView,
        slug: "lyrics-view",
        name: "LyricsView",
        category: Category::DataDisplay,
        summary: "The words of a song, moving along with it: the line that is sung stands in the middle and comes alive in one of seven ways, such as karaoke, a hopping ball or a wave; the others glide after it one by one.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{LyricsMotion, LyricsView, LyricsViewStyle};",
        code_example: r#"LyricsView::new(
    [
        (0.0, "Leave the kettle on for me"),
        (5.0, "I am one more hill away"),
        (10.0, ""), // a pause
        (14.0, "All the windows on the sea"),
    ],
    at,
)
.height(280.0)
.motion(LyricsMotion::Sweep)
// Go on from the line that was clicked.
.on_line(Msg::Line)
.build(arena, theme)"#,
        props: &[
            (
                "new(lines, at)",
                "[(f32, &str)], f32",
                "The second each line starts with its words, and the time of the song now. The app owns the clock.",
            ),
            ("height", "f32", "How high the window on the words is."),
            ("text_size", "f32", "Size of the words."),
            (
                "motion",
                "LyricsMotion",
                "How words come alive: Fill (default), Sweep, Ball, Wave, Pop, Type or Line. Reduced motion always shows Line.",
            ),
            (
                "on_line",
                "Fn(usize) -> Action",
                "Makes the lines clickable; gets the number of the line.",
            ),
            (
                "style",
                "LyricsViewStyle",
                "Colours of sung words and of words to come.",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::VideoPlayer,
        slug: "video-player",
        name: "VideoPlayer",
        category: Category::DataDisplay,
        summary: "16:9 GPU video player with poster backdrop, chaptered scrubber, CC subtitles overlay, speed, PiP, and fullscreen toggles.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{VideoPlayer, VideoChapter};",
        code_example: "VideoPlayer::new(\"GPU Pipeline Walkthrough\", 240.0)\n    .poster(poster_id)\n    .current_secs(68.0)\n    .captions_on(true)\n    .subtitle_text(\"Zero-copy instanced rendering at 120 FPS.\")\n    .chapters([VideoChapter::new(\"Intro\", 0.0), VideoChapter::new(\"Shaders\", 75.0)])\n    .on_toggle_play(ACT_PLAY)\n    .on_seek_drag(ACT_SCRUB)\n    .build(arena, &theme);",
        props: &[
            (
                "poster(id)",
                "ImageId",
                "GPU texture rendered as video frame/poster",
            ),
            (
                "chapters(iter)",
                "VideoChapter",
                "Timeline chapter markers + jump pills",
            ),
            (
                "captions_on / subtitle_text",
                "bool, &str",
                "Floating closed-caption overlay",
            ),
            (
                "speed / muted / pip_active",
                "f32, bool",
                "Playback rate, audio mute, PiP & fullscreen",
            ),
            (
                "on_seek_drag",
                "ActionId",
                "Draggable timeline scrub with buffered range",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::ImageCompare,
        slug: "image-compare",
        name: "ImageCompare",
        category: Category::DataDisplay,
        summary: "Interactive before/after split-screen GPU image comparator supporting horizontal and vertical drag handles.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{ImageCompare, ImageCompareOrientation};",
        code_example: "ImageCompare::new(before_id, after_id)\n    .size(440.0, 248.0)\n    .split(state.split)\n    .labels(\"RAW\", \"GRADED\")\n    .on_drag(ACT_SPLIT_DRAG)\n    .build(arena, &theme);",
        props: &[
            (
                "new(before, after)",
                "ImageId, ImageId",
                "Before and after GPU texture handles",
            ),
            (
                "split(ratio)",
                "f32",
                "Divider position clamped to 0.05..=0.95",
            ),
            (
                "orientation(o)",
                "ImageCompareOrientation",
                "Horizontal (left/right) or Vertical (top/bottom)",
            ),
            (
                "labels(a, b)",
                "&str, &str",
                "Corner badges for both layers",
            ),
            (
                "on_drag(act)",
                "ActionId",
                "Updates split ratio while dragging",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::FilePreview,
        slug: "file-preview",
        name: "FilePreview",
        category: Category::DataDisplay,
        summary: "Universal GPU file previewer that auto-detects Image, Video, Audio, CSV, JSON, Markdown, Code, PDF, and Binary files.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{FilePreview, FilePreviewKind, detect_file_preview_kind};",
        code_example: "FilePreview::new(\"metrics_q4.csv\")\n    .size_label(\"18.4 KB\")\n    .mime_type(\"text/csv\")\n    .text_content(csv_data)\n    .on_copy(ACT_COPY)\n    .on_download(ACT_DOWNLOAD)\n    .build(arena, &theme);",
        props: &[
            (
                "new(filename)",
                "&str",
                "Filename used for header & automatic format detection",
            ),
            (
                "kind(k)",
                "FilePreviewKind",
                "Explicitly override auto-detected file type",
            ),
            (
                "text_content / image_id",
                "&str / ImageId",
                "Format payload routed to matching viewer",
            ),
            (
                "custom_body(node)",
                "NodeId",
                "Inject any custom GPU preview subtree",
            ),
            (
                "on_copy / on_download / on_fullscreen",
                "ActionId",
                "Header toolbar actions",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::CsvViewer,
        slug: "csv-viewer",
        name: "CsvViewer",
        category: Category::DataDisplay,
        summary: "Pure-Rust RFC-4180 CSV/TSV spreadsheet viewer with auto-delimiter detection, column type badges, sorting, search, and row inspector.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{CsvViewer, CsvSort, parse_csv};",
        code_example: "CsvViewer::new(csv_source)\n    .filename(\"benchmarks.csv\")\n    .sort(state.sort)\n    .selected_row(state.selected)\n    .on_sort_col(|i| Msg::Sort(i))\n    .on_select_row(|i| Msg::Row(i))\n    .build(arena, &theme);",
        props: &[
            (
                "new(raw_csv)",
                "&str",
                "Raw CSV/TSV text parsed via RFC-4180",
            ),
            (
                "delimiter(opt)",
                "Option<char>",
                "Auto-detect or force ',', ';', or '\\t'",
            ),
            (
                "sort(opt)",
                "Option<CsvSort>",
                "Numeric/lexical Asc or Desc column sort",
            ),
            (
                "search_query(q)",
                "&str",
                "Live case-insensitive substring row filter",
            ),
            (
                "on_sort_col / on_select_row",
                "ActionId",
                "Header sort & row selection actions",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::JsonViewer,
        slug: "json-viewer",
        name: "JsonViewer",
        category: Category::DataDisplay,
        summary: "Pure-Rust recursive JSON inspector with collapsible tree nodes, syntax-coloured scalar types, search filter, and JSONPath readout.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{JsonViewer, parse_json};",
        code_example: "JsonViewer::new(payload_json)\n    .title(\"deploy_response.json\")\n    .collapsed_paths(state.collapsed.iter().cloned())\n    .selected_path(state.selected.as_deref())\n    .on_toggle_row(|i| Msg::Row(i))\n    .on_expand_all(ACT_EXPAND)\n    .on_collapse_all(ACT_COLLAPSE)\n    .build(arena, &theme);",
        props: &[
            ("new(raw_json)", "&str", "Raw RFC-8259 JSON string"),
            (
                "collapsed_paths(iter)",
                "IntoIterator<Item = String>",
                "JSONPath keys currently collapsed",
            ),
            (
                "selected_path(opt)",
                "Option<&str>",
                "Highlighted JSONPath shown in footer",
            ),
            ("search_query(q)", "&str", "Filters keys, values, and paths"),
            (
                "visible_paths(theme)",
                "Vec<(String, bool)>",
                "Maps visible row indices back to JSONPath",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::DocumentViewer,
        slug: "document-viewer",
        name: "DocumentViewer",
        category: Category::DataDisplay,
        summary: "PDF-style multi-page GPU document reader with page thumbnail sidebar, prev/next navigation, zoom scaling, and 90-degree rotation.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{DocumentViewer, DocumentPage};",
        code_example: "DocumentViewer::new(\"eayui-architecture.pdf\", pages)\n    .current_page(state.page)\n    .zoom(state.zoom)\n    .rotation_deg(state.rotation)\n    .show_thumbnails(state.thumbs)\n    .on_prev_page(ACT_PREV)\n    .on_next_page(ACT_NEXT)\n    .on_rotate(ACT_ROTATE)\n    .build(arena, &theme);",
        props: &[
            (
                "new(filename, pages)",
                "&str, IntoIterator<DocumentPage>",
                "Document title and structured page sheets",
            ),
            ("current_page(idx)", "usize", "Zero-based active page index"),
            ("zoom(scale)", "f32", "Zoom multiplier clamped to 0.5..=2.0"),
            (
                "rotation_deg(deg)",
                "u16",
                "0 / 90 / 180 / 270 degree orientation",
            ),
            (
                "show_thumbnails(bool)",
                "bool",
                "Toggles the left page thumbnail rail",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::Terminal,
        slug: "terminal",
        name: "Terminal",
        category: Category::DataDisplay,
        summary: "Interactive GPU CLI terminal emulator with semantic ANSI-toned log lines, blinking prompt caret, text capture, and quick-command chips.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Terminal, TerminalLine, TerminalTone};",
        code_example: "Terminal::new(\"zsh — eayui\", lines)\n    .cwd(\"~/eayui\")\n    .input(&state.draft)\n    .field_id(FIELD_TERM) // edits -> on_field_change, Enter -> on_field_submit\n    .focused(state.focused)\n    .quick_commands([\"help\", \"status\", \"cargo check\", \"clear\"])\n    .on_focus(ACT_FOCUS)\n    .on_clear(ACT_CLEAR)\n    .build(arena, &theme);",
        props: &[
            (
                "new(title, lines)",
                "&str, IntoIterator<TerminalLine>",
                "Window title and ANSI-toned output buffer",
            ),
            (
                "input / focused",
                "&str, bool",
                "Live editable command line with blinking caret",
            ),
            (
                "quick_commands(iter)",
                "IntoIterator<&str>",
                "Clickable shortcut chips below the viewport",
            ),
            (
                "cwd / prompt",
                "&str",
                "Working directory badge and prompt prefix",
            ),
            (
                "on_focus / on_clear / on_copy",
                "ActionId",
                "Focus capture and toolbar controls",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::QrCode,
        slug: "qr-code",
        name: "QrCode",
        category: Category::DataDisplay,
        summary: "Pure-Rust ISO/IEC 18004 QR Code encoder (Versions 1–4, GF(256) Reed-Solomon) rendering scannable GPU matrices.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{QrCode, encode_qr};",
        code_example: "QrCode::new(\"https://github.com/Eay-Core/eayui\")\n    .size(180.0)\n    .label(\"Scan with Phone\")\n    .caption(\"ISO/IEC 18004 · ECC-L\")\n    .on_copy(ACT_COPY)\n    .build(arena, &theme);",
        props: &[
            (
                "new(value)",
                "&str",
                "Payload encoded into a real scannable QR matrix",
            ),
            (
                "size(px)",
                "f32",
                "Square logical size clamped to 96..=320px",
            ),
            (
                "rounded_modules(bool)",
                "bool",
                "Toggle crisp squares vs softly rounded dots",
            ),
            (
                "label / caption",
                "&str",
                "Optional title and metadata caption",
            ),
            (
                "style(QrCodeStyle)",
                "QrCodeStyle",
                "Custom quiet-zone bg and module fg colours",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::ImageCropper,
        slug: "image-cropper",
        name: "ImageCropper",
        category: Category::FormControls,
        summary: "Interactive GPU image cropper with rule-of-thirds overlay, darkened mask, draggable crop window, aspect presets, zoom, and rotation.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{ImageCropper, CropAspect, compute_crop_rect};",
        code_example: "ImageCropper::new(photo_id)\n    .aspect(state.aspect)\n    .zoom(state.zoom)\n    .rotation_deg(state.rot)\n    .center(state.cx, state.cy)\n    .on_drag(ACT_PAN)\n    .on_aspect(|i| Msg::Aspect(i))\n    .on_apply(ACT_APPLY)\n    .build(arena, &theme);",
        props: &[
            (
                "aspect(a)",
                "CropAspect",
                "Free, 1:1 Square, 4:3, 16:9, or 3:2 preset",
            ),
            (
                "zoom / rotation_deg",
                "f32, u16",
                "Crop zoom (1.0x–2.5x) and 90° rotation",
            ),
            (
                "center(cx, cy)",
                "f32, f32",
                "Normalized crop focus center updated by drag",
            ),
            (
                "show_grid(bool)",
                "bool",
                "Toggles rule-of-thirds composition guides",
            ),
            (
                "on_drag / on_apply",
                "ActionId",
                "Interactive repositioning and apply callback",
            ),
        ],
    },
];
