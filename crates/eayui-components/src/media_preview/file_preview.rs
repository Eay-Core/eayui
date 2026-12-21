//! Universal GPU [`FilePreview`] frame that detects file types (`Image`, `Video`,
//! `Audio`, `Csv`, `Json`, `Code`, `Markdown`, `Document`, `Binary`) and renders
//! a unified metadata header, actions bar, and format-specific preview body.

use std::borrow::Cow;

use eayui_core::{
    Action, ActionId, EayTheme, ImageId, NodeId, Rgba, UiArena, div, text, text_medium, text_mono,
};

use super::audio_player::AudioPlayer;
use super::csv_viewer::CsvViewer;
use super::document_viewer::{DocumentPage, DocumentViewer};
use super::json_viewer::JsonViewer;
use super::video_player::VideoPlayer;
use crate::{BORDER_W, CodeBlock, Icon, IconKind, Image, Typeset};

/// Detected or explicitly specified file preview category.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilePreviewKind {
    /// Raster image (`png`, `jpg`, `webp`, `gif`, `svg`).
    Image,
    /// Video media (`mp4`, `webm`, `mov`).
    Video,
    /// Audio track (`mp3`, `wav`, `flac`, `ogg`).
    Audio,
    /// Tabular CSV / TSV dataset.
    Csv,
    /// Structured JSON payload.
    Json,
    /// Source code file (`rs`, `ts`, `py`, `wgsl`, `toml`, etc.).
    Code,
    /// Markdown prose document.
    Markdown,
    /// Multi-page PDF / office document.
    Document,
    /// Unknown binary, archive, or executable fallback.
    Binary,
}

impl FilePreviewKind {
    /// Short uppercase format label for badges.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Image => "IMAGE",
            Self::Video => "VIDEO",
            Self::Audio => "AUDIO",
            Self::Csv => "CSV",
            Self::Json => "JSON",
            Self::Code => "CODE",
            Self::Markdown => "MARKDOWN",
            Self::Document => "PDF",
            Self::Binary => "BINARY",
        }
    }
}

/// Automatically classifies a file into a [`FilePreviewKind`] from filename extension or MIME type.
#[must_use]
pub fn detect_file_preview_kind(filename: &str, mime: Option<&str>) -> FilePreviewKind {
    let ext = filename
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "avif" | "bmp" => return FilePreviewKind::Image,
        "mp4" | "webm" | "mov" | "mkv" => return FilePreviewKind::Video,
        "mp3" | "wav" | "flac" | "ogg" | "m4a" => return FilePreviewKind::Audio,
        "csv" | "tsv" => return FilePreviewKind::Csv,
        "json" | "jsonl" => return FilePreviewKind::Json,
        "md" | "mdx" | "markdown" => return FilePreviewKind::Markdown,
        "pdf" | "docx" => return FilePreviewKind::Document,
        "rs" | "ts" | "tsx" | "js" | "py" | "go" | "wgsl" | "toml" | "yaml" | "yml" | "sql"
        | "sh" => return FilePreviewKind::Code,
        _ => {}
    }
    if let Some(m) = mime {
        let m = m.to_ascii_lowercase();
        if m.starts_with("image/") {
            return FilePreviewKind::Image;
        }
        if m.starts_with("video/") {
            return FilePreviewKind::Video;
        }
        if m.starts_with("audio/") {
            return FilePreviewKind::Audio;
        }
        if m.contains("csv") {
            return FilePreviewKind::Csv;
        }
        if m.contains("json") {
            return FilePreviewKind::Json;
        }
        if m.contains("pdf") {
            return FilePreviewKind::Document;
        }
        if m.starts_with("text/") {
            return FilePreviewKind::Code;
        }
    }
    FilePreviewKind::Binary
}

/// Per-instance style overrides for [`FilePreview`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FilePreviewStyle {
    /// Body background colour.
    pub bg: Option<Rgba>,
    /// Header toolbar background colour.
    pub chrome_bg: Option<Rgba>,
    /// Border hairline colour.
    pub border: Option<Rgba>,
    /// Outer corner radius.
    pub radius: Option<f32>,
}

/// Resolved visual tokens for [`FilePreview`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedFilePreviewStyle {
    /// Body background colour.
    pub bg: Rgba,
    /// Header background colour.
    pub chrome_bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Outer corner radius.
    pub radius: f32,
}

/// Resolves [`FilePreview`] visual tokens from `theme` and `overrides`.
#[must_use]
pub fn resolve_file_preview_style(
    theme: &EayTheme,
    overrides: FilePreviewStyle,
) -> ResolvedFilePreviewStyle {
    let c = &theme.colors;
    ResolvedFilePreviewStyle {
        bg: overrides.bg.unwrap_or(c.canvas),
        chrome_bg: overrides.chrome_bg.unwrap_or(c.surface),
        border: overrides.border.unwrap_or(c.border),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
    }
}

/// Universal GPU file previewer dispatching specialized media and document viewers.
#[derive(Debug, Clone)]
pub struct FilePreview<'a> {
    filename: Cow<'a, str>,
    size_label: Option<Cow<'a, str>>,
    mime_type: Option<Cow<'a, str>>,
    kind: Option<FilePreviewKind>,
    text_content: Option<Cow<'a, str>>,
    image_id: Option<ImageId>,
    media_duration_secs: f32,
    custom_body: Option<NodeId>,
    on_download: Option<ActionId>,
    on_copy: Option<ActionId>,
    on_fullscreen: Option<ActionId>,
    style: FilePreviewStyle,
}

impl<'a> FilePreview<'a> {
    /// Creates a new [`FilePreview`] for `filename`.
    #[must_use]
    pub fn new(filename: impl Into<Cow<'a, str>>) -> Self {
        Self {
            filename: filename.into(),
            size_label: None,
            mime_type: None,
            kind: None,
            text_content: None,
            image_id: None,
            media_duration_secs: 184.0,
            custom_body: None,
            on_download: None,
            on_copy: None,
            on_fullscreen: None,
            style: FilePreviewStyle::default(),
        }
    }

    /// Sets formatted file size text (e.g. `"2.4 MB"`).
    #[must_use]
    pub fn size_label(mut self, size: impl Into<Cow<'a, str>>) -> Self {
        self.size_label = Some(size.into());
        self
    }

    /// Sets the MIME type string (e.g. `"text/csv"`).
    #[must_use]
    pub fn mime_type(mut self, mime: impl Into<Cow<'a, str>>) -> Self {
        self.mime_type = Some(mime.into());
        self
    }

    /// Explicitly overrides automatic [`FilePreviewKind`] detection.
    #[must_use]
    pub const fn kind(mut self, kind: FilePreviewKind) -> Self {
        self.kind = Some(kind);
        self
    }

    /// Supplies text payload for CSV, JSON, Code, Markdown, or Document previews.
    #[must_use]
    pub fn text_content(mut self, content: impl Into<Cow<'a, str>>) -> Self {
        self.text_content = Some(content.into());
        self
    }

    /// Supplies a GPU [`ImageId`] for Image or Video poster previews.
    #[must_use]
    pub const fn image_id(mut self, id: ImageId) -> Self {
        self.image_id = Some(id);
        self
    }

    /// Sets duration in seconds for Audio or Video previews.
    #[must_use]
    pub fn media_duration_secs(mut self, secs: f32) -> Self {
        self.media_duration_secs = secs.max(1.0);
        self
    }

    /// Replaces the auto-dispatched preview body with a custom GPU subtree.
    #[must_use]
    pub const fn custom_body(mut self, node: NodeId) -> Self {
        self.custom_body = Some(node);
        self
    }

    /// Action fired when clicking Download.
    #[must_use]
    pub fn on_download(mut self, action: impl Into<Action>) -> Self {
        self.on_download = Some(action.into().id());
        self
    }

    /// Action fired when clicking Copy.
    #[must_use]
    pub fn on_copy(mut self, action: impl Into<Action>) -> Self {
        self.on_copy = Some(action.into().id());
        self
    }

    /// Action fired when clicking Expand / Fullscreen.
    #[must_use]
    pub fn on_fullscreen(mut self, action: impl Into<Action>) -> Self {
        self.on_fullscreen = Some(action.into().id());
        self
    }

    /// Applies per-instance visual overrides.
    #[must_use]
    pub const fn style(mut self, style: FilePreviewStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the GPU [`FilePreview`] node tree into `arena`.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_file_preview_style(theme, self.style);
        let c = &theme.colors;
        let kind = self.kind.unwrap_or_else(|| {
            detect_file_preview_kind(self.filename.as_ref(), self.mime_type.as_deref())
        });

        let mut meta_parts = Vec::new();
        if let Some(ref sz) = self.size_label {
            meta_parts.push(sz.as_ref().to_string());
        }
        if let Some(ref m) = self.mime_type {
            meta_parts.push(m.as_ref().to_string());
        }
        let meta_line = if meta_parts.is_empty() {
            kind.label().to_string()
        } else {
            meta_parts.join(" · ")
        };

        let mut action_btns = Vec::new();
        let make_btn = |arena: &mut UiArena, lbl: &str, act: ActionId| {
            div()
                .px(8.0)
                .py(3.5)
                .rounded(theme.radius.sm)
                .bg(c.elevated)
                .border(BORDER_W, c.border)
                .hover_bg(c.hover)
                .on_click(Action::from_id(act))
                .accessible(eayui_core::Accessible::new(
                    eayui_core::AccessRole::Button,
                    lbl,
                ))
                .child(text_mono(arena, lbl, c.text, 10.5))
                .build(arena)
        };
        if let Some(act) = self.on_copy {
            action_btns.push(make_btn(arena, "Copy", act));
        }
        if let Some(act) = self.on_fullscreen {
            action_btns.push(make_btn(arena, "Expand", act));
        }
        if let Some(act) = self.on_download {
            action_btns.push(make_btn(arena, "Download", act));
        }

        let header = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(10.0)
            .px(12.0)
            .py(10.0)
            .bg(s.chrome_bg)
            .border_bottom(BORDER_W, s.border)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children([
                        div()
                            .px(7.0)
                            .py(3.0)
                            .rounded(theme.radius.sm)
                            .bg(c.accent_subtle)
                            .child(text_mono(arena, kind.label(), c.text, 9.5))
                            .build(arena),
                        div()
                            .col()
                            .gap(1.0)
                            .children([
                                text_medium(arena, self.filename.as_ref(), c.text, 12.0),
                                text_mono(arena, meta_line, c.text_muted, 10.0),
                            ])
                            .build(arena),
                    ])
                    .build(arena),
                div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .children(action_btns)
                    .build(arena),
            ])
            .build(arena);

        let body_node = if let Some(custom) = self.custom_body {
            custom
        } else {
            let txt = self.text_content.as_deref().unwrap_or("");
            match kind {
                FilePreviewKind::Image => {
                    let img = if let Some(id) = self.image_id {
                        Image::new(id)
                            .size(420.0, 220.0)
                            .badge(self.filename.as_ref())
                            .build(arena, theme)
                    } else {
                        Image::empty()
                            .size(420.0, 220.0)
                            .alt(self.filename.as_ref())
                            .build(arena, theme)
                    };
                    div()
                        .row()
                        .w_full()
                        .p(14.0)
                        .justify_center()
                        .child(img)
                        .build(arena)
                }
                FilePreviewKind::Video => {
                    let mut vp = VideoPlayer::new(self.filename.as_ref(), self.media_duration_secs)
                        .size(440.0, 236.0)
                        .current_secs(self.media_duration_secs * 0.28);
                    if let Some(id) = self.image_id {
                        vp = vp.poster(id);
                    }
                    div()
                        .row()
                        .w_full()
                        .p(14.0)
                        .justify_center()
                        .child(vp.build(arena, theme))
                        .build(arena)
                }
                FilePreviewKind::Audio => {
                    let ap = AudioPlayer::new(self.filename.as_ref(), self.media_duration_secs)
                        .artist(self.mime_type.as_deref().unwrap_or("Audio Stream"))
                        .current_secs(self.media_duration_secs * 0.36)
                        .badge("STEREO")
                        .build(arena, theme);
                    div().col().w_full().p(14.0).child(ap).build(arena)
                }
                FilePreviewKind::Csv => {
                    let csv = CsvViewer::new(txt)
                        .filename(self.filename.as_ref())
                        .max_rows(6)
                        .build(arena, theme);
                    div().col().w_full().p(10.0).child(csv).build(arena)
                }
                FilePreviewKind::Json => {
                    let jv = JsonViewer::new(txt)
                        .title(self.filename.as_ref())
                        .build(arena, theme);
                    div().col().w_full().p(10.0).child(jv).build(arena)
                }
                FilePreviewKind::Markdown => {
                    let md = Typeset::markdown(txt).build(arena, theme);
                    div().col().w_full().p(16.0).child(md).build(arena)
                }
                FilePreviewKind::Code => {
                    let ext = self.filename.rsplit('.').next().unwrap_or("text");
                    let cb = CodeBlock::new(txt).language(ext).build(arena, theme);
                    div().col().w_full().p(10.0).child(cb).build(arena)
                }
                FilePreviewKind::Document => {
                    let page = DocumentPage::new(
                        self.filename.as_ref(),
                        [if txt.is_empty() {
                            "Embedded multi-page PDF document preview ready for zoom and rotation."
                        } else {
                            txt
                        }],
                    );
                    let dv = DocumentViewer::new(self.filename.as_ref(), [page])
                        .show_thumbnails(false)
                        .zoom(0.85)
                        .build(arena, theme);
                    div().col().w_full().p(10.0).child(dv).build(arena)
                }
                FilePreviewKind::Binary => div()
                    .col()
                    .w_full()
                    .py(28.0)
                    .px(16.0)
                    .items_center()
                    .gap(8.0)
                    .children([
                        Icon::new(IconKind::HardDrive)
                            .size(24.0)
                            .color(c.text_muted)
                            .build(arena, theme),
                        text_medium(
                            arena,
                            "Binary archive — inline preview unavailable",
                            c.text,
                            12.5,
                        ),
                        text(
                            arena,
                            "Inspect checksum metadata or use Download to open this file natively.",
                            c.text_muted,
                            11.0,
                        ),
                    ])
                    .build(arena),
            }
        };

        div()
            .col()
            .w_full()
            .clip()
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .children([header, body_node])
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_file_preview_kind_maps_extensions() {
        assert_eq!(
            detect_file_preview_kind("sales.csv", None),
            FilePreviewKind::Csv
        );
        assert_eq!(
            detect_file_preview_kind("config.json", None),
            FilePreviewKind::Json
        );
        assert_eq!(
            detect_file_preview_kind("clip.mp4", None),
            FilePreviewKind::Video
        );
        assert_eq!(
            detect_file_preview_kind("podcast.flac", None),
            FilePreviewKind::Audio
        );
        assert_eq!(
            detect_file_preview_kind("spec.pdf", None),
            FilePreviewKind::Document
        );
        assert_eq!(
            detect_file_preview_kind("bundle.tar.gz", None),
            FilePreviewKind::Binary
        );
    }
}
