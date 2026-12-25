//! Media players, file & data previewers, interactive terminal, scannable QR code
//! encoder, and image editing primitives (`AudioPlayer`, `VideoPlayer`, `ImageCompare`,
//! `FilePreview`, `CsvViewer`, `JsonViewer`, `DocumentViewer`, `Terminal`, `QrCode`,
//! `ImageCropper`).

mod audio_player;
mod csv_viewer;
mod document_viewer;
mod file_preview;
mod image_compare;
mod image_cropper;
mod json_viewer;
mod lyrics_motion;
mod lyrics_view;
mod qr_code;
mod terminal;
mod video_player;

pub use audio_player::{
    AudioPlayer, AudioPlayerStyle, AudioPlayerVariant, ResolvedAudioPlayerStyle, format_media_time,
    resolve_audio_player_style,
};
pub use csv_viewer::{
    CsvColumnType, CsvDocument, CsvSort, CsvViewer, CsvViewerStyle, ResolvedCsvViewerStyle,
    parse_csv, resolve_csv_viewer_style,
};
pub use document_viewer::{
    DocumentPage, DocumentViewer, DocumentViewerStyle, ResolvedDocumentViewerStyle,
    resolve_document_viewer_style,
};
pub use file_preview::{
    FilePreview, FilePreviewKind, FilePreviewStyle, ResolvedFilePreviewStyle,
    detect_file_preview_kind, resolve_file_preview_style,
};
pub use image_compare::{
    ImageCompare, ImageCompareOrientation, ImageCompareStyle, ResolvedImageCompareStyle,
    resolve_image_compare_style,
};
pub use image_cropper::{
    CropAspect, CropRect, ImageCropper, ImageCropperStyle, ResolvedImageCropperStyle,
    compute_crop_rect, resolve_image_cropper_style,
};
pub use json_viewer::{
    JsonValue, JsonViewer, JsonViewerStyle, ResolvedJsonViewerStyle, parse_json,
    resolve_json_viewer_style,
};
pub use lyrics_motion::LyricsMotion;
pub use lyrics_view::{
    LyricsView, LyricsViewStyle, ResolvedLyricsViewStyle, lyrics_line_at, resolve_lyrics_view_style,
};
pub use qr_code::{
    QrCode, QrCodeStyle, QrMatrix, ResolvedQrCodeStyle, encode_qr, resolve_qr_code_style,
};
pub use terminal::{
    ResolvedTerminalStyle, Terminal, TerminalLine, TerminalStyle, TerminalTone,
    resolve_terminal_style,
};
pub use video_player::{
    ResolvedVideoPlayerStyle, VideoChapter, VideoPlayer, VideoPlayerStyle,
    resolve_video_player_style,
};

#[cfg(test)]
mod scroll_tests;
