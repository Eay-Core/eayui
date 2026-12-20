//! `Mp` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Mp` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MpMsg {
    /// Formerly `ACT_MP_AUDIO_COMPACT_PLAY`.
    AudioCompactPlay,
    /// Formerly `ACT_MP_AUDIO_MUTE`.
    AudioMute,
    /// Formerly `ACT_MP_AUDIO_PLAY`.
    AudioPlay,
    /// Formerly `ACT_MP_AUDIO_SEEK`.
    AudioSeek,
    /// Formerly `ACT_MP_AUDIO_SPEED`.
    AudioSpeed,
    /// Formerly `ACT_MP_AUDIO_VOL`.
    AudioVol,
    /// Formerly `ACT_MP_COMPARE_DRAG`.
    CompareDrag,
    /// Formerly `ACT_MP_COMPARE_ORIENT`.
    CompareOrient,
    /// Formerly `ACT_MP_COMPARE_PRESET_BASE`.
    ComparePreset(usize),
    /// Formerly `ACT_MP_CROP_APPLY`.
    CropApply,
    /// Formerly `ACT_MP_CROP_ASPECT_BASE`.
    CropAspect(usize),
    /// Formerly `ACT_MP_CROP_DRAG`.
    CropDrag,
    /// Formerly `ACT_MP_CROP_GRID`.
    CropGrid,
    /// Formerly `ACT_MP_CROP_RESET`.
    CropReset,
    /// Formerly `ACT_MP_CROP_ROTATE`.
    CropRotate,
    /// Formerly `ACT_MP_CROP_ZOOM_IN`.
    CropZoomIn,
    /// Formerly `ACT_MP_CROP_ZOOM_OUT`.
    CropZoomOut,
    /// Formerly `ACT_MP_CSV_COPY`.
    CsvCopy,
    /// Formerly `ACT_MP_CSV_DELIM`.
    CsvDelim,
    /// Formerly `ACT_MP_CSV_FILTER_BASE`.
    CsvFilter(usize),
    /// Formerly `ACT_MP_CSV_ROW_BASE`.
    CsvRow(usize),
    /// Formerly `ACT_MP_CSV_SORT_BASE`.
    CsvSort(usize),
    /// Formerly `ACT_MP_DOC_NEXT`.
    DocNext,
    /// Formerly `ACT_MP_DOC_PAGE_BASE`.
    DocPage(usize),
    /// Formerly `ACT_MP_DOC_PREV`.
    DocPrev,
    /// Formerly `ACT_MP_DOC_ROTATE`.
    DocRotate,
    /// Formerly `ACT_MP_DOC_THUMBS`.
    DocThumbs,
    /// Formerly `ACT_MP_DOC_ZOOM_IN`.
    DocZoomIn,
    /// Formerly `ACT_MP_DOC_ZOOM_OUT`.
    DocZoomOut,
    /// Formerly `ACT_MP_DOC_ZOOM_RESET`.
    DocZoomReset,
    /// Formerly `ACT_MP_FILE_COPY`.
    FileCopy,
    /// Formerly `ACT_MP_FILE_DOWNLOAD`.
    FileDownload,
    /// Formerly `ACT_MP_FILE_TAB_BASE`.
    FileTab(usize),
    /// Formerly `ACT_MP_JSON_COLLAPSE`.
    JsonCollapse,
    /// Formerly `ACT_MP_JSON_COPY`.
    JsonCopy,
    /// Formerly `ACT_MP_JSON_COPY_PATH`.
    JsonCopyPath,
    /// Formerly `ACT_MP_JSON_EXPAND`.
    JsonExpand,
    /// Formerly `ACT_MP_JSON_FILTER_BASE`.
    JsonFilter(usize),
    /// Formerly `ACT_MP_JSON_ROW_BASE`.
    JsonRow(usize),
    /// Formerly `ACT_MP_JSON_SEARCH_CLEAR`.
    JsonSearchClear,
    /// Formerly `ACT_MP_JSON_SEARCH_FOCUS`.
    JsonSearchFocus,
    /// Formerly `ACT_MP_QR_COPY`.
    QrCopy,
    /// Formerly `ACT_MP_QR_PRESET_BASE`.
    QrPreset(usize),
    /// Formerly `ACT_MP_QR_ROUNDED`.
    QrRounded,
    /// Formerly `ACT_MP_TERM_CLEAR`.
    TermClear,
    /// Formerly `ACT_MP_TERM_COPY`.
    TermCopy,
    /// Formerly `ACT_MP_TERM_FOCUS`.
    TermFocus,
    /// Formerly `ACT_MP_TERM_QUICK_BASE`.
    TermQuick(usize),
    /// Formerly `ACT_MP_VIDEO_CC`.
    VideoCc,
    /// Formerly `ACT_MP_VIDEO_CHAPTER_BASE`.
    VideoChapter(usize),
    /// Formerly `ACT_MP_VIDEO_FS`.
    VideoFs,
    /// Formerly `ACT_MP_VIDEO_MUTE`.
    VideoMute,
    /// Formerly `ACT_MP_VIDEO_PIP`.
    VideoPip,
    /// Formerly `ACT_MP_VIDEO_PLAY`.
    VideoPlay,
    /// Formerly `ACT_MP_VIDEO_SEEK`.
    VideoSeek,
    /// Formerly `ACT_MP_VIDEO_SPEED`.
    VideoSpeed,
}

impl MpMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::AudioCompactPlay => ACT_MP_AUDIO_COMPACT_PLAY,
            Self::AudioMute => ACT_MP_AUDIO_MUTE,
            Self::AudioPlay => ACT_MP_AUDIO_PLAY,
            Self::AudioSeek => ACT_MP_AUDIO_SEEK,
            Self::AudioSpeed => ACT_MP_AUDIO_SPEED,
            Self::AudioVol => ACT_MP_AUDIO_VOL,
            Self::CompareDrag => ACT_MP_COMPARE_DRAG,
            Self::CompareOrient => ACT_MP_COMPARE_ORIENT,
            Self::ComparePreset(i) => ACT_MP_COMPARE_PRESET_BASE + i as ActionId,
            Self::CropApply => ACT_MP_CROP_APPLY,
            Self::CropAspect(i) => ACT_MP_CROP_ASPECT_BASE + i as ActionId,
            Self::CropDrag => ACT_MP_CROP_DRAG,
            Self::CropGrid => ACT_MP_CROP_GRID,
            Self::CropReset => ACT_MP_CROP_RESET,
            Self::CropRotate => ACT_MP_CROP_ROTATE,
            Self::CropZoomIn => ACT_MP_CROP_ZOOM_IN,
            Self::CropZoomOut => ACT_MP_CROP_ZOOM_OUT,
            Self::CsvCopy => ACT_MP_CSV_COPY,
            Self::CsvDelim => ACT_MP_CSV_DELIM,
            Self::CsvFilter(i) => ACT_MP_CSV_FILTER_BASE + i as ActionId,
            Self::CsvRow(i) => ACT_MP_CSV_ROW_BASE + i as ActionId,
            Self::CsvSort(i) => ACT_MP_CSV_SORT_BASE + i as ActionId,
            Self::DocNext => ACT_MP_DOC_NEXT,
            Self::DocPage(i) => ACT_MP_DOC_PAGE_BASE + i as ActionId,
            Self::DocPrev => ACT_MP_DOC_PREV,
            Self::DocRotate => ACT_MP_DOC_ROTATE,
            Self::DocThumbs => ACT_MP_DOC_THUMBS,
            Self::DocZoomIn => ACT_MP_DOC_ZOOM_IN,
            Self::DocZoomOut => ACT_MP_DOC_ZOOM_OUT,
            Self::DocZoomReset => ACT_MP_DOC_ZOOM_RESET,
            Self::FileCopy => ACT_MP_FILE_COPY,
            Self::FileDownload => ACT_MP_FILE_DOWNLOAD,
            Self::FileTab(i) => ACT_MP_FILE_TAB_BASE + i as ActionId,
            Self::JsonCollapse => ACT_MP_JSON_COLLAPSE,
            Self::JsonCopy => ACT_MP_JSON_COPY,
            Self::JsonCopyPath => ACT_MP_JSON_COPY_PATH,
            Self::JsonExpand => ACT_MP_JSON_EXPAND,
            Self::JsonFilter(i) => ACT_MP_JSON_FILTER_BASE + i as ActionId,
            Self::JsonRow(i) => ACT_MP_JSON_ROW_BASE + i as ActionId,
            Self::JsonSearchClear => ACT_MP_JSON_SEARCH_CLEAR,
            Self::JsonSearchFocus => ACT_MP_JSON_SEARCH_FOCUS,
            Self::QrCopy => ACT_MP_QR_COPY,
            Self::QrPreset(i) => ACT_MP_QR_PRESET_BASE + i as ActionId,
            Self::QrRounded => ACT_MP_QR_ROUNDED,
            Self::TermClear => ACT_MP_TERM_CLEAR,
            Self::TermCopy => ACT_MP_TERM_COPY,
            Self::TermFocus => ACT_MP_TERM_FOCUS,
            Self::TermQuick(i) => ACT_MP_TERM_QUICK_BASE + i as ActionId,
            Self::VideoCc => ACT_MP_VIDEO_CC,
            Self::VideoChapter(i) => ACT_MP_VIDEO_CHAPTER_BASE + i as ActionId,
            Self::VideoFs => ACT_MP_VIDEO_FS,
            Self::VideoMute => ACT_MP_VIDEO_MUTE,
            Self::VideoPip => ACT_MP_VIDEO_PIP,
            Self::VideoPlay => ACT_MP_VIDEO_PLAY,
            Self::VideoSeek => ACT_MP_VIDEO_SEEK,
            Self::VideoSpeed => ACT_MP_VIDEO_SPEED,
        }
    }
}
