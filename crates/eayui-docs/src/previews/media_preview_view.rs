//! Live hero preview builders for the 10 Media, File Preview, Terminal,
//! QR Code, and Image Cropper component documentation pages.

use crate::catalog::ComponentId;
use eayui_components::{
    AudioPlayer, Badge, BadgeTone, Button, ButtonVariant, ControlSize, CsvViewer, DocumentPage,
    DocumentViewer, FilePreview, FilePreviewKind, Icon, IconKind, ImageCompare,
    ImageCompareOrientation, ImageCropper, JsonViewer, QrCode, Terminal, TerminalLine,
    VideoChapter, VideoPlayer,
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
                .on_toggle_play(ACT_MP_AUDIO_PLAY)
                .on_seek_drag(ACT_MP_AUDIO_SEEK)
                .on_toggle_mute(ACT_MP_AUDIO_MUTE)
                .on_volume_drag(ACT_MP_AUDIO_VOL)
                .on_cycle_speed(ACT_MP_AUDIO_SPEED)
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
            .on_toggle_play(ACT_MP_VIDEO_PLAY)
            .on_seek_drag(ACT_MP_VIDEO_SEEK)
            .on_toggle_mute(ACT_MP_VIDEO_MUTE)
            .on_cycle_speed(ACT_MP_VIDEO_SPEED)
            .on_toggle_captions(ACT_MP_VIDEO_CC)
            .on_toggle_pip(ACT_MP_VIDEO_PIP)
            .on_toggle_fullscreen(ACT_MP_VIDEO_FS)
            .on_select_chapter_base(ACT_MP_VIDEO_CHAPTER_BASE)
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
                .on_drag(ACT_MP_COMPARE_DRAG)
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
                    .on_click(ACT_MP_COMPARE_ORIENT)
                    .build(arena, theme),
                    Button::new("25%")
                        .variant(ButtonVariant::Ghost)
                        .size(ControlSize::Sm)
                        .on_click(ACT_MP_COMPARE_PRESET_BASE)
                        .build(arena, theme),
                    Button::new("50%")
                        .variant(ButtonVariant::Ghost)
                        .size(ControlSize::Sm)
                        .on_click(ACT_MP_COMPARE_PRESET_BASE + 1)
                        .build(arena, theme),
                    Button::new("78%")
                        .variant(ButtonVariant::Ghost)
                        .size(ControlSize::Sm)
                        .on_click(ACT_MP_COMPARE_PRESET_BASE + 2)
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
                        .on_click(ACT_MP_FILE_TAB_BASE + i as u64)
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
            .on_copy(ACT_MP_FILE_COPY)
            .on_download(ACT_MP_FILE_DOWNLOAD)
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
                        .on_click(ACT_MP_CSV_FILTER_BASE + i as u64)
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
                .on_sort_col_base(ACT_MP_CSV_SORT_BASE)
                .on_select_row_base(ACT_MP_CSV_ROW_BASE)
                .on_cycle_delimiter(ACT_MP_CSV_DELIM)
                .on_copy(ACT_MP_CSV_COPY)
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
                eayui_core::Action::from(ACT_MP_JSON_SEARCH_FOCUS),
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
                        .on_click(ACT_MP_JSON_SEARCH_CLEAR)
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
                .on_click(field.click)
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
                        .on_click(ACT_MP_JSON_FILTER_BASE + i as u64)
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
                .on_toggle_row_base(ACT_MP_JSON_ROW_BASE)
                .on_expand_all(ACT_MP_JSON_EXPAND)
                .on_collapse_all(ACT_MP_JSON_COLLAPSE)
                .on_copy(ACT_MP_JSON_COPY)
                .on_copy_path(ACT_MP_JSON_COPY_PATH)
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
                .on_prev_page(ACT_MP_DOC_PREV)
                .on_next_page(ACT_MP_DOC_NEXT)
                .on_select_page_base(ACT_MP_DOC_PAGE_BASE)
                .on_zoom_out(ACT_MP_DOC_ZOOM_OUT)
                .on_zoom_in(ACT_MP_DOC_ZOOM_IN)
                .on_zoom_reset(ACT_MP_DOC_ZOOM_RESET)
                .on_rotate(ACT_MP_DOC_ROTATE)
                .on_toggle_thumbs(ACT_MP_DOC_THUMBS)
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
                .on_focus(ACT_MP_TERM_FOCUS)
                .on_clear(ACT_MP_TERM_CLEAR)
                .on_copy(ACT_MP_TERM_COPY)
                .on_quick_cmd_base(ACT_MP_TERM_QUICK_BASE)
                .build(arena, theme)
        }
        ComponentId::QrCode => {
            let (lbl, payload) = QR_PRESETS[mp.qr_preset % QR_PRESETS.len()];
            let preset_btns: Vec<NodeId> = QR_PRESETS
                .iter()
                .enumerate()
                .map(|(i, (name, _))| {
                    Button::new(*name)
                        .variant(if mp.qr_preset % QR_PRESETS.len() == i {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Outline
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_MP_QR_PRESET_BASE + i as u64)
                        .build(arena, theme)
                })
                .collect();
            let qr = QrCode::new(payload)
                .size(188.0)
                .rounded_modules(mp.qr_rounded)
                .label(lbl)
                .caption(payload)
                .on_copy(ACT_MP_QR_COPY)
                .build(arena, theme);
            let mut ctrl = preset_btns;
            ctrl.push(
                Button::new(if mp.qr_rounded {
                    "Modules: Rounded"
                } else {
                    "Modules: Square"
                })
                .variant(ButtonVariant::Secondary)
                .size(ControlSize::Sm)
                .on_click(ACT_MP_QR_ROUNDED)
                .build(arena, theme),
            );
            let mut kids = vec![
                div()
                    .row()
                    .wrap()
                    .justify_center()
                    .gap(6.0)
                    .children(ctrl)
                    .build(arena),
                qr,
            ];
            if mp.qr_copied {
                kids.push(
                    Badge::new("Payload copied to clipboard")
                        .tone(BadgeTone::Success)
                        .build(arena, theme),
                );
            }
            div()
                .col()
                .items_center()
                .gap(10.0)
                .children(kids)
                .build(arena)
        }
        ComponentId::ImageCropper => {
            let cropper = ImageCropper::new(DEMO_PHOTOS[0].id)
                .aspect(mp.crop_aspect)
                .zoom(mp.crop_zoom)
                .rotation_deg(mp.crop_rot)
                .center(mp.crop_cx, mp.crop_cy)
                .show_grid(mp.crop_grid)
                .on_drag(ACT_MP_CROP_DRAG)
                .on_aspect_base(ACT_MP_CROP_ASPECT_BASE)
                .on_zoom_out(ACT_MP_CROP_ZOOM_OUT)
                .on_zoom_in(ACT_MP_CROP_ZOOM_IN)
                .on_rotate(ACT_MP_CROP_ROTATE)
                .on_reset(ACT_MP_CROP_RESET)
                .on_apply(ACT_MP_CROP_APPLY)
                .build(arena, theme);
            let mut kids = vec![cropper];
            if mp.crop_applied {
                kids.push(
                    Badge::new(format!(
                        "Crop saved · {} · {:.1}x · {}°",
                        mp.crop_aspect.label(),
                        mp.crop_zoom,
                        mp.crop_rot
                    ))
                    .tone(BadgeTone::Success)
                    .build(arena, theme),
                );
            }
            div()
                .col()
                .items_center()
                .gap(8.0)
                .children(kids)
                .build(arena)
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
        .callout("All 141 widgets pull colours, spacing, and typography exclusively from EayTheme."),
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
