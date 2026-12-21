//! Live hero preview builders for the 10 Media, File Preview, Terminal,
//! QR Code, and Image Cropper component documentation pages.

use crate::catalog::ComponentId;
use eayui_components::{
    AudioPlayer, Button, ButtonVariant, ControlSize, CsvViewer, DocumentPage, DocumentViewer,
    FilePreview, FilePreviewKind, Icon, IconKind, ImageCompare, ImageCompareOrientation,
    JsonViewer, Terminal, TerminalLine, VideoChapter, VideoPlayer,
};
use eayui_core::{EayTheme, NodeId, UiArena, div, text_mono};

use super::image_textures::{DEMO_PHOTOS, ensure_demo_photos};
use super::media_preview_state::*;
use super::state::PreviewState;

/// Builds the live interactive hero preview for any of the 10 new media/preview components.
pub fn build_media_preview(
    arena: &mut UiArena,
    theme: &EayTheme,
    id: ComponentId,
    state: &PreviewState,
) -> Option<NodeId> {
    ensure_demo_photos(arena);
    let mp = &state.media_preview;
    let c = &theme.colors;

    let node = match id {
        ComponentId::AudioPlayer => {
            let player = AudioPlayer::new("Midnight Synth (Live Web Audio)", 214.0)
                .artist("eayui Studio · Interactive GPU Waveform")
                .badge(if mp.audio_playing {
                    "PLAYING"
                } else {
                    "FLAC · 96kHz"
                })
                .playing(mp.audio_playing)
                .current_secs(mp.audio_pos)
                .volume(mp.audio_vol)
                .muted(mp.audio_muted)
                .speed(mp.audio_speed)
                .width(460.0)
                .on_toggle_play(crate::Msg::Demo(crate::DemoMsg::Mp(
                    crate::MpMsg::AudioPlay,
                )))
                .on_seek_drag(crate::Msg::Demo(crate::DemoMsg::Mp(
                    crate::MpMsg::AudioSeek,
                )))
                .on_toggle_mute(crate::Msg::Demo(crate::DemoMsg::Mp(
                    crate::MpMsg::AudioMute,
                )))
                .on_volume_drag(crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::AudioVol)))
                .on_cycle_speed(crate::Msg::Demo(crate::DemoMsg::Mp(
                    crate::MpMsg::AudioSpeed,
                )))
                .build(arena, theme);
            div()
                .col()
                .items_center()
                .gap(8.0)
                .children([
                    player,
                    text_mono(
                        arena,
                        "Click Play for live Web Audio synth · Drag waveform to scrub",
                        c.text_muted,
                        10.5,
                    ),
                ])
                .build(arena)
        }
        ComponentId::VideoPlayer => VideoPlayer::new("eayui GPU Pipeline Walkthrough", 240.0)
            .poster(DEMO_PHOTOS[1].id)
            .resolution_badge("4K · 60fps")
            .playing(mp.video_playing)
            .current_secs(mp.video_pos)
            .muted(mp.video_muted)
            .speed(mp.video_speed)
            .captions_on(mp.video_cc)
            .subtitle_text("Zero-DOM instanced SDF shaders keep every frame under 1.2ms.")
            .pip_active(mp.video_pip)
            .fullscreen(mp.video_fs)
            .chapters([
                VideoChapter::new("Intro", 0.0),
                VideoChapter::new("Layout Engine", 58.0),
                VideoChapter::new("WGPU Shaders", 128.0),
                VideoChapter::new("WASM Deploy", 192.0),
            ])
            .on_toggle_play(crate::Msg::Demo(crate::DemoMsg::Mp(
                crate::MpMsg::VideoPlay,
            )))
            .on_seek_drag(crate::Msg::Demo(crate::DemoMsg::Mp(
                crate::MpMsg::VideoSeek,
            )))
            .on_toggle_mute(crate::Msg::Demo(crate::DemoMsg::Mp(
                crate::MpMsg::VideoMute,
            )))
            .on_cycle_speed(crate::Msg::Demo(crate::DemoMsg::Mp(
                crate::MpMsg::VideoSpeed,
            )))
            .on_toggle_captions(crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::VideoCc)))
            .on_toggle_pip(crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::VideoPip)))
            .on_toggle_fullscreen(crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::VideoFs)))
            .on_select_chapter(|i| {
                crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::VideoChapter(i)))
            })
            .build(arena, theme),
        ComponentId::ImageCompare => {
            let cmp = ImageCompare::new(DEMO_PHOTOS[0].id, DEMO_PHOTOS[2].id)
                .size(450.0, 240.0)
                .split(mp.compare_split)
                .orientation(if mp.compare_vertical {
                    ImageCompareOrientation::Vertical
                } else {
                    ImageCompareOrientation::Horizontal
                })
                .labels("DUSK RAW", "EMERALD GRADE")
                .on_drag(crate::Msg::Demo(crate::DemoMsg::Mp(
                    crate::MpMsg::CompareDrag,
                )))
                .build(arena, theme);
            let bar = div()
                .row()
                .wrap()
                .items_center()
                .gap(6.0)
                .children([
                    Button::new(if mp.compare_vertical {
                        "Axis: Vertical"
                    } else {
                        "Axis: Horizontal"
                    })
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::Demo(crate::DemoMsg::Mp(
                        crate::MpMsg::CompareOrient,
                    )))
                    .build(arena, theme),
                    Button::new("25%")
                        .variant(ButtonVariant::Ghost)
                        .size(ControlSize::Sm)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Mp(
                            crate::demo_msg::MpMsg::ComparePreset(0),
                        )))
                        .build(arena, theme),
                    Button::new("50%")
                        .variant(ButtonVariant::Ghost)
                        .size(ControlSize::Sm)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Mp(
                            crate::MpMsg::ComparePreset(1),
                        )))
                        .build(arena, theme),
                    Button::new("78%")
                        .variant(ButtonVariant::Ghost)
                        .size(ControlSize::Sm)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Mp(
                            crate::MpMsg::ComparePreset(2),
                        )))
                        .build(arena, theme),
                    text_mono(
                        arena,
                        format!("Split: {}%", (mp.compare_split * 100.0).round() as u32),
                        c.text_muted,
                        10.5,
                    ),
                ])
                .build(arena);
            div()
                .col()
                .items_center()
                .gap(10.0)
                .children([cmp, bar])
                .build(arena)
        }
        ComponentId::FilePreview => {
            let tabs = [
                "Image", "Video", "Audio", "CSV", "JSON", "Markdown", "PDF", "Binary",
            ];
            let tab_btns: Vec<NodeId> = tabs
                .iter()
                .enumerate()
                .map(|(i, lbl)| {
                    Button::new(*lbl)
                        .variant(if mp.file_tab % 8 == i {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Outline
                        })
                        .size(ControlSize::Sm)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::FileTab(
                            i,
                        ))))
                        .build(arena, theme)
                })
                .collect();
            let kind = mp.active_file_kind();
            let preview = match kind {
                FilePreviewKind::Image => FilePreview::new("alpine_ridge_4k.png")
                    .size_label("3.8 MB")
                    .mime_type("image/png")
                    .image_id(DEMO_PHOTOS[0].id),
                FilePreviewKind::Video => FilePreview::new("release_demo.mp4")
                    .size_label("24.6 MB")
                    .mime_type("video/mp4")
                    .image_id(DEMO_PHOTOS[1].id)
                    .media_duration_secs(192.0),
                FilePreviewKind::Audio => FilePreview::new("voice_memo_04.flac")
                    .size_label("4.2 MB")
                    .mime_type("audio/flac")
                    .media_duration_secs(148.0),
                FilePreviewKind::Csv => FilePreview::new("latency_report.csv")
                    .size_label("18.4 KB")
                    .mime_type("text/csv")
                    .text_content(SAMPLE_CSV_COMMA),
                FilePreviewKind::Json => FilePreview::new("telemetry.json")
                    .size_label("2.1 KB")
                    .mime_type("application/json")
                    .text_content(SAMPLE_JSON),
                FilePreviewKind::Markdown => FilePreview::new("CHANGELOG.md")
                    .size_label("5.9 KB")
                    .mime_type("text/markdown")
                    .text_content("# Release v0.74.0\n\nAdded **10 GPU media & file preview widgets** including `AudioPlayer`, `VideoPlayer`, `CsvViewer`, `JsonViewer`, and `QrCode`."),
                FilePreviewKind::Document => FilePreview::new("architecture_spec.pdf")
                    .size_label("1.4 MB")
                    .mime_type("application/pdf")
                    .text_content("Single-pass instanced SDF renderer built on wgpu, taffy, and cosmic-text for native desktop and WebAssembly."),
                _ => FilePreview::new("eayui-sdk-v0.74.tar.gz")
                    .size_label("12.1 MB")
                    .mime_type("application/gzip"),
            }
            .on_copy(crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::FileCopy)))
            .on_download(crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::FileDownload)))
            .build(arena, theme);
            div()
                .col()
                .w_full()
                .gap(10.0)
                .children([
                    div()
                        .row()
                        .wrap()
                        .justify_center()
                        .gap(6.0)
                        .children(tab_btns)
                        .build(arena),
                    preview,
                    text_mono(arena, mp.file_status, c.text_muted, 10.5),
                ])
                .build(arena)
        }
        ComponentId::CsvViewer => {
            let raw = if mp.csv_use_semicolon {
                SAMPLE_CSV_SEMI
            } else {
                SAMPLE_CSV_COMMA
            };
            let filter_btns: Vec<NodeId> = ["All", "healthy=true", "healthy=false", "region:east"]
                .iter()
                .enumerate()
                .map(|(i, lbl)| {
                    let active = match i {
                        0 => mp.csv_filter.is_empty(),
                        1 => mp.csv_filter == "true",
                        2 => mp.csv_filter == "false",
                        _ => mp.csv_filter == "east",
                    };
                    Button::new(*lbl)
                        .variant(if active {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Outline
                        })
                        .size(ControlSize::Sm)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Mp(
                            crate::MpMsg::CsvFilter(i),
                        )))
                        .build(arena, theme)
                })
                .collect();
            let viewer = CsvViewer::new(raw)
                .filename(if mp.csv_use_semicolon {
                    "services_eu.csv"
                } else {
                    "services_p99.csv"
                })
                .search_query(mp.csv_filter.as_str())
                .sort(mp.csv_sort)
                .selected_row(mp.csv_selected_row)
                .on_sort_col(|i| crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::CsvSort(i))))
                .on_select_row(|i| crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::CsvRow(i))))
                .on_cycle_delimiter(crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::CsvDelim)))
                .on_copy(crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::CsvCopy)))
                .build(arena, theme);
            div()
                .col()
                .w_full()
                .gap(8.0)
                .children([
                    div()
                        .row()
                        .wrap()
                        .items_center()
                        .gap(6.0)
                        .children(filter_btns)
                        .build(arena),
                    viewer,
                ])
                .build(arena)
        }
        ComponentId::JsonViewer => {
            let field = crate::fields_bridge::CustomField::new(
                arena,
                crate::FocusedField::JsonSearch,
                &mp.json_filter,
                mp.json_search_focused,
                eayui_core::Action::from(crate::Msg::Demo(crate::DemoMsg::Mp(
                    crate::MpMsg::JsonSearchFocus,
                ))),
            );
            let query_txt = text_mono(
                arena,
                if mp.json_filter.is_empty() {
                    "Filter keys or values (click & type)..."
                } else {
                    mp.json_filter.as_str()
                },
                if mp.json_filter.is_empty() {
                    c.text_muted
                } else {
                    c.text
                },
                11.0,
            );
            if field.focused && !mp.json_filter.is_empty() {
                field.bind(arena, theme, query_txt);
            }
            let search_left = div()
                .row()
                .items_center()
                .gap(7.0)
                .children([
                    Icon::new(IconKind::Search)
                        .size(12.0)
                        .color(c.text_muted)
                        .build(arena, theme),
                    query_txt,
                ])
                .build(arena);
            let mut search_children = vec![search_left];
            if !mp.json_filter.is_empty() {
                search_children.push(
                    div()
                        .px(4.0)
                        .py(1.0)
                        .rounded(theme.radius.sm)
                        .hover_bg(c.hover)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Mp(
                            crate::MpMsg::JsonSearchClear,
                        )))
                        .accessible(eayui_core::Accessible::new(
                            eayui_core::AccessRole::Button,
                            "Clear JSON filter",
                        ))
                        .child(
                            Icon::new(IconKind::Close)
                                .size(11.0)
                                .color(c.text_muted)
                                .build(arena, theme),
                        )
                        .build(arena),
                );
            }
            let search_box = div()
                .row()
                .grow(1.0)
                .min_w(190.0)
                .items_center()
                .justify_between()
                .gap(7.0)
                .px(10.0)
                .py(6.0)
                .rounded(theme.radius.md)
                .bg(c.surface)
                .border(1.0, if field.focused { c.accent } else { c.border })
                .hover_bg(c.elevated)
                .on_click(eayui_core::Action::from_id(field.click))
                .accessible(
                    eayui_core::Accessible::new(
                        eayui_core::AccessRole::TextInput,
                        "Filter JSON keys or values",
                    )
                    .value(mp.json_filter.clone()),
                )
                .children(search_children)
                .build(arena);

            let filter_btns: Vec<NodeId> = ["All", "gpu", "fps"]
                .iter()
                .enumerate()
                .map(|(i, lbl)| {
                    let active = match i {
                        0 => mp.json_filter.is_empty(),
                        1 => mp.json_filter == "gpu",
                        _ => mp.json_filter == "fps",
                    };
                    Button::new(*lbl)
                        .variant(if active {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Outline
                        })
                        .size(ControlSize::Sm)
                        .on_click(crate::Msg::Demo(crate::DemoMsg::Mp(
                            crate::MpMsg::JsonFilter(i),
                        )))
                        .build(arena, theme)
                })
                .collect();
            let viewer = JsonViewer::new(SAMPLE_JSON)
                .title("runtime_snapshot.json")
                .collapsed_paths(mp.json_collapsed.iter().cloned())
                .selected_path(mp.json_selected_path.as_deref())
                .search_query(mp.json_filter.as_str())
                .copied(mp.json_copied)
                .copied_path(mp.json_path_copied)
                .on_toggle_row(|i| crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::JsonRow(i))))
                .on_expand_all(crate::Msg::Demo(crate::DemoMsg::Mp(
                    crate::MpMsg::JsonExpand,
                )))
                .on_collapse_all(crate::Msg::Demo(crate::DemoMsg::Mp(
                    crate::MpMsg::JsonCollapse,
                )))
                .on_copy(crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::JsonCopy)))
                .on_copy_path(crate::Msg::Demo(crate::DemoMsg::Mp(
                    crate::MpMsg::JsonCopyPath,
                )))
                .build(arena, theme);
            div()
                .col()
                .w_full()
                .gap(8.0)
                .children([
                    div()
                        .row()
                        .w_full()
                        .wrap()
                        .items_center()
                        .gap(6.0)
                        .child(search_box)
                        .children(filter_btns)
                        .build(arena),
                    viewer,
                ])
                .build(arena)
        }
        ComponentId::DocumentViewer => {
            DocumentViewer::new("eayui-spec-v0.74.pdf", sample_doc_pages())
                .current_page(mp.doc_page)
                .zoom(mp.doc_zoom)
                .rotation_deg(mp.doc_rotation)
                .show_thumbnails(mp.doc_thumbs)
                .on_prev_page(crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::DocPrev)))
                .on_next_page(crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::DocNext)))
                .on_select_page(|i| crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::DocPage(i))))
                .on_zoom_out(crate::Msg::Demo(crate::DemoMsg::Mp(
                    crate::MpMsg::DocZoomOut,
                )))
                .on_zoom_in(crate::Msg::Demo(crate::DemoMsg::Mp(
                    crate::MpMsg::DocZoomIn,
                )))
                .on_zoom_reset(crate::Msg::Demo(crate::DemoMsg::Mp(
                    crate::MpMsg::DocZoomReset,
                )))
                .on_rotate(crate::Msg::Demo(crate::DemoMsg::Mp(
                    crate::MpMsg::DocRotate,
                )))
                .on_toggle_thumbs(crate::Msg::Demo(crate::DemoMsg::Mp(
                    crate::MpMsg::DocThumbs,
                )))
                .build(arena, theme)
        }
        ComponentId::Terminal => {
            let lines: Vec<TerminalLine<'_>> =
                mp.term_lines.iter().map(|l| l.as_borrowed()).collect();
            Terminal::new("zsh — eayui workspace", lines)
                .cwd("~/eayui")
                .input(mp.term_input.as_str())
                .field_id(crate::fields_bridge::fid(
                    crate::FocusedField::TerminalInput,
                ))
                .focused(mp.term_focused)
                .quick_commands(TERM_QUICK_CMDS)
                .on_focus(crate::Msg::Demo(crate::DemoMsg::Mp(
                    crate::MpMsg::TermFocus,
                )))
                .on_clear(crate::Msg::Demo(crate::DemoMsg::Mp(
                    crate::MpMsg::TermClear,
                )))
                .on_copy(crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::TermCopy)))
                .on_quick_cmd(|i| crate::Msg::Demo(crate::DemoMsg::Mp(crate::MpMsg::TermQuick(i))))
                .build(arena, theme)
        }
        ComponentId::QrCode => super::media_preview_crop_qr::qr_preview(arena, theme, mp),
        ComponentId::ImageCropper => {
            super::media_preview_crop_qr::cropper_preview(arena, theme, mp)
        }
        _ => return None,
    };

    Some(node)
}

pub(crate) fn sample_doc_pages() -> Vec<DocumentPage<'static>> {
    vec![
        DocumentPage::new(
            "1. GPU Instanced Rendering Architecture",
            [
                "eayui bypasses HTML, CSS, and the browser DOM entirely. Every container, border, gradient, shadow, glyph, and media texture is batched into GPU instanced quads via wgpu.",
                "Layout runs natively in Rust with Taffy Flexbox and Grid, keeping frame budgets predictable across native desktop and WebAssembly targets.",
            ],
        )
        .subtitle("Section 1 · Overview")
        .callout("Key invariant: uniform WGSL control flow with zero per-instance textureSample derivatives."),
        DocumentPage::new(
            "2. Universal BoxDecoration & Media Cache",
            [
                "Every widget accepts BoxDecoration styling for linear/radial gradients, multi-layered box shadows, per-corner radii, and GPU-resident DecorationImage textures.",
                "ImageCache manages an LRU texture budget with CacheFirst, NetworkFirst, CacheOnly, and NoStore policies.",
            ],
        )
        .subtitle("Section 2 · Styling & Media")
        .callout(format!("All {} widgets pull colours, spacing, and typography exclusively from EayTheme.", crate::stats::COMPONENT_COUNT)),
        DocumentPage::new(
            "3. Accessibility & Keyboard Focus-Visible",
            [
                "Pointer clicks update interaction state cleanly without flashing harsh focus outlines, while Tab and Shift+Tab activate crisp 1.5px keyboard focus rings.",
                "Modals and overlays support focus traps, Escape dismissal, and text-capture isolation for editors and terminals.",
            ],
        )
        .subtitle("Section 3 · Interaction"),
    ]
}
