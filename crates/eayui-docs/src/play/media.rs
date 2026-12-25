//! Playgrounds for pictures, sound, files and code.

use super::{Knobs, play};
use crate::Msg;
use crate::catalog::ComponentId as Id;
use crate::previews::music_view::{SONG, SONG_LINES, song_time};
use crate::previews::{DEMO_PHOTOS, ensure_demo_photos};
use eayui_components::*;
use eayui_core::{ImageFit, ImageId, NodeId, Rgba, ScrollId, div, text_semibold};

const SCROLL: ScrollId = 0x504C_0003;
const CODE: &str = "fn main() {\n    let name = \"eayui\";\n    // Say hello\n    println!(\"Hello, {name}!\");\n}";
const CODE_AFTER: &str =
    "fn main() {\n    let name = \"world\";\n    println!(\"Hello, {name}!\");\n}";
const JSON: &str = r#"{"name":"Atlas","open":true,"tags":["gpu","ui"],"size":{"w":640,"h":480}}"#;
const CSV: &str = "city,people,coast\nLisbon,545000,true\nMadrid,3300000,false\nPorto,232000,true";
const MARKDOWN: &str = "## Release day\n\nThe build is **ready**. Before you ship:\n\n- Run the tests\n- Write the notes\n\n> Small steps, often.";

pub(super) fn draw(k: &mut Knobs, id: Id) -> Option<NodeId> {
    Some(match id {
        Id::Image => {
            let photo = photo(k);
            play!(k, Image::new(photo).size(380.0, 240.0);
                fit: pick(&[ImageFit::Cover, ImageFit::Contain, ImageFit::Fill]),
                shape: pick(&[
                    ImageShape::Rounded,
                    ImageShape::Square,
                    ImageShape::Circle,
                    ImageShape::Pill,
                ]),
                phase: pick(&[
                    ImagePhase::Ready,
                    ImagePhase::Loading,
                    ImagePhase::Error,
                    ImagePhase::Empty,
                ]),
                loading_preset: pick(&[
                    ImageLoadingPreset::Skeleton,
                    ImageLoadingPreset::Spinner,
                    ImageLoadingPreset::CircularProgress,
                ]),
                opacity: num(1.0, 0.1, 1.0),
                caption: text("Ridge at dusk"),
                badge: text("4K"),
                caption_overlay: flag(false),
                bordered: flag(false))
        }
        Id::ImageCompare => {
            photos(k);
            let (before, after) = (DEMO_PHOTOS[0].id, DEMO_PHOTOS[2].id);
            let split = k.num("split", 0.5, 0.0, 1.0);
            let left = k.text("left", "Before");
            let right = k.text("right", "After");
            play!(k, ImageCompare::new(before, after)
                .size(420.0, 250.0)
                .labels(left, right)
                .split(split)
                .on_drag(k.drag("split"));
            orientation: pick(&[
                ImageCompareOrientation::Horizontal,
                ImageCompareOrientation::Vertical,
            ]))
        }
        Id::ImageCropper => {
            let photo = photo(k);
            let aspect = k.pick(
                "aspect",
                &[
                    CropAspect::Square,
                    CropAspect::Free,
                    CropAspect::Ratio4x3,
                    CropAspect::Ratio16x9,
                    CropAspect::Ratio3x2,
                ],
            );
            play!(k, ImageCropper::new(photo).size(420.0, 280.0).aspect(aspect);
                zoom: num(1.0, 1.0, 3.0),
                rotation_deg: named(&[
                    ("0°", "0", 0),
                    ("90°", "90", 90),
                    ("180°", "180", 180),
                    ("270°", "270", 270),
                ]),
                show_grid: flag(true))
        }
        Id::AudioPlayer => {
            let playing = k.flag("playing", false);
            let muted = k.flag("muted", false);
            play!(k, AudioPlayer::new("Night Drive", 214.0)
                    .playing(playing)
                    .on_toggle_play(k.toggle("playing"))
                    .muted(muted)
                    .on_toggle_mute(k.toggle("muted"));
                variant: pick(&[AudioPlayerVariant::Card, AudioPlayerVariant::Compact]),
                artist: text("June Park"),
                badge: text("Demo"),
                current_secs: num(64.0, 0.0, 214.0),
                volume: num(0.7, 0.0, 1.0),
                speed: num(1.0, 0.5, 2.0),
                width: num(400.0, 280.0, 520.0))
        }
        Id::VinylRecord => {
            let playing = k.flag("playing", true);
            let progress = k.num("progress", 0.2, 0.0, 1.0);
            let kind = k.pick(
                "kind",
                &[
                    VinylKind::Classic,
                    VinylKind::Picture,
                    VinylKind::Clear,
                    VinylKind::Splatter,
                    VinylKind::CompactDisc,
                ],
            );
            let size = k.num("size", 250.0, 120.0, 320.0);
            let side = size * kind.cover_share();
            let photo = photo(k);
            let cover = Image::new(photo)
                .size(side, side)
                .shape(ImageShape::Square)
                .bordered(false)
                .build(k.arena, k.theme);
            k.note("cover: a square picture, `size * kind.cover_share()` wide");
            play!(k, VinylRecord::new(playing)
                    .kind(kind)
                    .size(size)
                    .cover(cover)
                    .progress(progress)
                    .on_toggle(k.toggle("playing"))
                    .on_drag(k.drag("progress"));
                deck: flag(true),
            rpm: num(33.0, 10.0, 78.0),
            arm: flag(true),
            finish: pick(&[
                DeviceFinish::Silver,
                DeviceFinish::SpaceBlack,
                DeviceFinish::Titanium,
                DeviceFinish::DesertGold,
            ]))
        }
        Id::LyricsView => {
            let start = k.num("at", 0.0, 0.0, 32.0);
            // It goes on from there, to see the words move.
            let at = (start + song_time(k.arena)) % SONG;
            k.note("at: the time of the song, from your player");
            play!(k, LyricsView::new(SONG_LINES, at);
            height: num(280.0, 120.0, 360.0),
            text_size: num(24.0, 12.0, 36.0),
            motion: pick(&[
                LyricsMotion::Fill,
                LyricsMotion::Sweep,
                LyricsMotion::Ball,
                LyricsMotion::Wave,
                LyricsMotion::Pop,
                LyricsMotion::Type,
                LyricsMotion::Line,
            ]))
        }
        Id::VideoPlayer => {
            let photo = photo(k);
            let playing = k.flag("playing", false);
            let captions = k.flag("captions", true);
            play!(k, VideoPlayer::new("Trail run", 95.0)
                    .poster(photo)
                    .size(440.0, 250.0)
                    .playing(playing)
                    .on_toggle_play(k.toggle("playing"))
                    .captions_on(captions)
                    .on_toggle_captions(k.toggle("captions"));
                current_secs: num(32.0, 0.0, 95.0),
                buffered_secs: num(60.0, 0.0, 95.0),
                volume: num(0.8, 0.0, 1.0),
                speed: num(1.0, 0.5, 2.0),
                resolution_badge: text("4K"),
                subtitle_text: text("Watch your step here."),
                muted: flag(false))
        }
        Id::FilePreview => {
            let photo = photo(k);
            let filename = k.text("filename", "notes.md");
            play!(k, FilePreview::new(filename)
                    .image_id(photo)
                    .text_content("# Notes\nCall the printer.")
                    .media_duration_secs(42.0);
                kind: pick(&[
                    FilePreviewKind::Markdown,
                    FilePreviewKind::Image,
                    FilePreviewKind::Code,
                    FilePreviewKind::Audio,
                    FilePreviewKind::Video,
                ]),
                size_label: text("12 KB"),
                mime_type: text("text/markdown"))
        }
        Id::CsvViewer => {
            let column = k.index("sort_by", 3);
            let direction = k.pick("direction", &[SortDirection::Asc, SortDirection::Desc]);
            let sort = CsvSort { column, direction };
            k.given("sort", "CsvSort { column: sort_by, direction: direction }");
            k.note("CSV: the file as text");
            play!(k, CsvViewer::new(CSV)
                    .sort(Some(sort))
                    .on_sort_col(k.choose("sort_by"));
                filename: text("cities.csv"),
                search_query: text(""),
                max_rows: int(3, 1, 3),
                show_row_numbers: flag(true))
        }
        Id::JsonViewer => {
            k.note("JSON: the file as text");
            play!(k, JsonViewer::new(JSON);
                title: text("project.json"),
                search_query: text(""),
                show_line_numbers: flag(true))
        }
        Id::JsonTree => {
            let open = k.flag("expanded", true);
            let mask = if open { u64::MAX } else { 1 };
            let root = JsonNode::object([
                ("name", JsonNode::Str("Atlas".into())),
                ("open", JsonNode::Bool(true)),
                (
                    "sizes",
                    JsonNode::Array(vec![JsonNode::Num(640.0), JsonNode::Num(480.0)]),
                ),
            ]);
            k.given("mask", if open { "u64::MAX" } else { "1" });
            k.note("root: a JsonNode; mask: one bit for each row that is open");
            play!(k, JsonTree::new(&root).expanded_mask(mask);
            title: named(&[
                ("project.json", "\"project.json\"", "project.json"),
                ("response", "\"response\"", "response"),
            ]))
        }
        Id::DocumentViewer => {
            let page = k.index("page", 2);
            play!(k, DocumentViewer::new("handbook.pdf", [
                    DocumentPage::new("Welcome", ["Start with the tour.", "Then invite your team."]),
                    DocumentPage::new("Time off", ["Ask two weeks ahead."]).callout("New this year"),
                ])
                    .current_page(page)
                    .on_prev_page(k.step("page", -1))
                    .on_next_page(k.step("page", 1))
                    .on_select_page(k.choose("page"));
                zoom: num(1.0, 0.5, 1.6),
                rotation_deg: named(&[("0°", "0", 0), ("90°", "90", 90), ("180°", "180", 180)]),
                show_thumbnails: flag(true))
        }
        Id::Terminal => {
            let title = k.text("title", "atlas");
            play!(k, Terminal::new(title, [
                    TerminalLine::command("cargo test"),
                    TerminalLine::out("Compiling atlas v0.4.0"),
                    TerminalLine::toned("unused import: std::fmt", TerminalTone::Warning),
                    TerminalLine::out("running 214 tests"),
                    TerminalLine::toned("test result: ok", TerminalTone::Success),
                ]);
                cwd: text("~/atlas"),
                prompt: text("$"),
                input: text("cargo run"),
                max_lines: int(20, 1, 20),
                focused: flag(true))
        }
        Id::QrCode => {
            let value = k.text("value", "https://example.com/menu");
            play!(k, QrCode::new(value);
                size: num(200.0, 100.0, 320.0),
                rounded_modules: flag(true),
                label: text("Our menu"),
                caption: text("Point your camera here"))
        }
        Id::Attachment => {
            let name = k.text("name", "contract.pdf");
            play!(k, Attachment::new(name).on_remove(Msg::Press);
                meta: text("PDF, 2.4 MB"),
                state: pick(&[
                    AttachmentState::Done,
                    AttachmentState::Uploading,
                    AttachmentState::Processing,
                    AttachmentState::Error,
                    AttachmentState::Idle,
                ]),
                size: pick(&[AttachmentSize::Default, AttachmentSize::Sm, AttachmentSize::Xs]),
                orientation: pick(&[
                    AttachmentOrientation::Horizontal,
                    AttachmentOrientation::Vertical,
                ]),
                icon: pick(&[IconKind::FileText, IconKind::Image, IconKind::Music]),
                width: num(300.0, 160.0, 460.0))
        }
        Id::DeviceMockup => device(k),
        Id::CodeBlock => {
            k.note("CODE: the source to show");
            let marked_line = k.int("marked_line", 2, 1, 5);
            play!(k, CodeBlock::new(CODE).highlighted_lines([marked_line]).on_copy(Msg::Press);
                filename: text("main.rs"),
                language: named(&[
                    ("Rust", "\"rust\"", "rust"),
                    ("Plain", "\"text\"", "text"),
                ]),
                line_numbers: flag(true),
                highlight: flag(true),
                copied: flag(false))
        }
        Id::CodeEditor => {
            let line = k.int("line", 2, 1, 5);
            let column = k.int("column", 8, 1, 20);
            k.note("CODE: the source to edit");
            play!(k, CodeEditor::new(CODE).language("rust").cursor(line, column);
                filename: text("main.rs"),
                height: num(220.0, 120.0, 360.0),
                line_numbers: flag(true),
                focused: flag(true),
                modified: flag(true),
                read_only: flag(false))
        }
        Id::CodeDiff => {
            let mode = k.pick("mode", &[CodeDiffMode::Unified, CodeDiffMode::Split]);
            k.note("BEFORE, AFTER: both versions of the source");
            let (before, after) = (CODE, CODE_AFTER);
            play!(k, CodeDiff::new(before, after)
                    .mode(mode)
                    .on_mode_actions(k.set("mode", 0), k.set("mode", 1));
                file_path: named(&[
                    ("src/main.rs", "\"src/main.rs\"", "src/main.rs"),
                    ("main.rs", "\"main.rs\"", "main.rs"),
                ]),
                show_line_numbers: flag(true))
        }
        Id::DiffViewer => {
            let old = k.text("old", "timeout = 30");
            let new = k.text("new", "timeout = 60");
            play!(
                k,
                DiffViewer::new([
                    (DiffKind::Context, "[server]".to_string()),
                    (DiffKind::Remove, old),
                    (DiffKind::Add, new),
                    (DiffKind::Context, "retries = 3".to_string()),
                ])
            )
        }
        Id::LogViewer => {
            play!(k, LogViewer::new([
                    LogLine::new(LogLevel::Debug, "cache warmed in 12 ms"),
                    LogLine::new(LogLevel::Info, "listening on 8080"),
                    LogLine::new(LogLevel::Warn, "slow query, 840 ms"),
                    LogLine::new(LogLevel::Error, "payment service timed out"),
                ]);
                filter: pick(&[LogLevel::Debug, LogLevel::Info, LogLevel::Warn, LogLevel::Error]),
                query: text(""),
                height: num(180.0, 80.0, 320.0))
        }
        Id::Typeset => {
            k.note("MARKDOWN: the text to show");
            play!(k, Typeset::markdown(MARKDOWN);
                size: num(14.0, 11.0, 24.0),
                leading: num(1.6, 1.1, 2.4),
                flow: num(1.0, 0.0, 3.0))
        }
        Id::MarkdownEditor => {
            let mode = k.pick(
                "mode",
                &[
                    MarkdownEditorMode::Split,
                    MarkdownEditorMode::Write,
                    MarkdownEditorMode::Preview,
                ],
            );
            k.note("MARKDOWN: the text to edit");
            play!(k, MarkdownEditor::new(MARKDOWN, mode, Msg::Press, Msg::Pick, Msg::Pick)
                    .scroll_ids(SCROLL, SCROLL + 1);
                variant: pick(&[
                    MarkdownEditorVariant::Default,
                    MarkdownEditorVariant::Minimal,
                    MarkdownEditorVariant::Borderless,
                    MarkdownEditorVariant::Document,
                ]),
                height: num(280.0, 200.0, 460.0),
                show_toolbar: flag(true),
                show_footer: flag(true),
                show_line_numbers: flag(false))
        }
        _ => return None,
    })
}

fn photos(k: &mut Knobs) {
    ensure_demo_photos(k.arena);
    k.note("photo, before, after: ids of images you loaded");
}

fn photo(k: &mut Knobs) -> ImageId {
    photos(k);
    DEMO_PHOTOS[0].id
}

fn device(k: &mut Knobs) -> NodeId {
    let label = text_semibold(k.arena, "09:41", Rgba::rgba8(255, 255, 255, 255), 20.0);
    let screen = div()
        .w_full()
        .h_full()
        .items_center()
        .justify_center()
        .bg(k.theme.colors.accent.with_alpha(0.6))
        .child(label)
        .build(k.arena);
    let kind = k.pick(
        "kind",
        &[
            DeviceKind::Iphone,
            DeviceKind::Android,
            DeviceKind::Tablet,
            DeviceKind::Laptop,
            DeviceKind::Foldable,
            DeviceKind::Monitor,
            DeviceKind::Tv,
            DeviceKind::Watch,
            DeviceKind::RoundWatch,
            DeviceKind::Handheld,
        ],
    );
    k.note("screen: any node");
    play!(k, DeviceMockup::new(kind, screen).screen_bg(Rgba::rgba8(10, 12, 20, 255));
        finish: pick(&[
            DeviceFinish::Titanium,
            DeviceFinish::SpaceBlack,
            DeviceFinish::Silver,
            DeviceFinish::DesertGold,
        ]),
        tilt: pick(&[
            DeviceTilt::Flat,
            DeviceTilt::AngleLeft,
            DeviceTilt::AngleRight,
            DeviceTilt::Interactive3d,
        ]),
        scale: num(0.7, 0.3, 1.0),
        landscape: flag(false),
        folded: flag(false),
        show_status_bar: flag(false),
        show_reflection: flag(true))
}
