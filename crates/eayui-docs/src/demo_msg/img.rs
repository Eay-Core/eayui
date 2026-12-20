//! `Img` demo messages for remaining component-page actions.

use crate::previews::*;
use eayui_core::ActionId;

/// Messages for the `Img` component-page demos.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ImgMsg {
    /// Formerly `ACT_IMG_CACHE_CLEAR`.
    CacheClear,
    /// Formerly `ACT_IMG_CACHE_EVICT`.
    CacheEvict,
    /// Formerly `ACT_IMG_CACHE_FETCH_BASE`.
    CacheFetch(usize),
    /// Formerly `ACT_IMG_CACHE_POLICY_BASE`.
    CachePolicy(usize),
    /// Formerly `ACT_IMG_CACHE_TOGGLE_OFFLINE`.
    CacheToggleOffline,
    /// Formerly `ACT_IMG_ERROR_KIND_BASE`.
    ErrorKind(usize),
    /// Formerly `ACT_IMG_ERROR_RESET`.
    ErrorReset,
    /// Formerly `ACT_IMG_FIT_BASE`.
    Fit(usize),
    /// Formerly `ACT_IMG_LIGHTBOX_CLOSE`.
    LightboxClose,
    /// Formerly `ACT_IMG_LIGHTBOX_NEXT`.
    LightboxNext,
    /// Formerly `ACT_IMG_LIGHTBOX_OPEN_BASE`.
    LightboxOpen(usize),
    /// Formerly `ACT_IMG_LIGHTBOX_PREV`.
    LightboxPrev,
    /// Formerly `ACT_IMG_LIGHTBOX_TOGGLE_FIT`.
    LightboxToggleFit,
    /// Formerly `ACT_IMG_LIGHTBOX_ZOOM_IN`.
    LightboxZoomIn,
    /// Formerly `ACT_IMG_LIGHTBOX_ZOOM_OUT`.
    LightboxZoomOut,
    /// Formerly `ACT_IMG_LIGHTBOX_ZOOM_RESET`.
    LightboxZoomReset,
    /// Formerly `ACT_IMG_LOADING_PCT_BASE`.
    LoadingPct(usize),
    /// Formerly `ACT_IMG_LOADING_PRESET_BASE`.
    LoadingPreset(usize),
    /// Formerly `ACT_IMG_PHASE_BASE`.
    Phase(usize),
    /// Formerly `ACT_IMG_PHOTO_BASE`.
    Photo(usize),
    /// Formerly `ACT_IMG_RETRY`.
    Retry,
    /// Formerly `ACT_IMG_SHAPE_BASE`.
    Shape(usize),
    /// Formerly `ACT_IMG_TOGGLE_BORDER`.
    ToggleBorder,
    /// Formerly `ACT_IMG_TOGGLE_CAPTION_MODE`.
    ToggleCaptionMode,
}

impl ImgMsg {
    /// The numeric id this message replaces.
    #[must_use]
    pub fn action_id(self) -> ActionId {
        match self {
            Self::CacheClear => ACT_IMG_CACHE_CLEAR,
            Self::CacheEvict => ACT_IMG_CACHE_EVICT,
            Self::CacheFetch(i) => ACT_IMG_CACHE_FETCH_BASE + i as ActionId,
            Self::CachePolicy(i) => ACT_IMG_CACHE_POLICY_BASE + i as ActionId,
            Self::CacheToggleOffline => ACT_IMG_CACHE_TOGGLE_OFFLINE,
            Self::ErrorKind(i) => ACT_IMG_ERROR_KIND_BASE + i as ActionId,
            Self::ErrorReset => ACT_IMG_ERROR_RESET,
            Self::Fit(i) => ACT_IMG_FIT_BASE + i as ActionId,
            Self::LightboxClose => ACT_IMG_LIGHTBOX_CLOSE,
            Self::LightboxNext => ACT_IMG_LIGHTBOX_NEXT,
            Self::LightboxOpen(i) => ACT_IMG_LIGHTBOX_OPEN_BASE + i as ActionId,
            Self::LightboxPrev => ACT_IMG_LIGHTBOX_PREV,
            Self::LightboxToggleFit => ACT_IMG_LIGHTBOX_TOGGLE_FIT,
            Self::LightboxZoomIn => ACT_IMG_LIGHTBOX_ZOOM_IN,
            Self::LightboxZoomOut => ACT_IMG_LIGHTBOX_ZOOM_OUT,
            Self::LightboxZoomReset => ACT_IMG_LIGHTBOX_ZOOM_RESET,
            Self::LoadingPct(i) => ACT_IMG_LOADING_PCT_BASE + i as ActionId,
            Self::LoadingPreset(i) => ACT_IMG_LOADING_PRESET_BASE + i as ActionId,
            Self::Phase(i) => ACT_IMG_PHASE_BASE + i as ActionId,
            Self::Photo(i) => ACT_IMG_PHOTO_BASE + i as ActionId,
            Self::Retry => ACT_IMG_RETRY,
            Self::Shape(i) => ACT_IMG_SHAPE_BASE + i as ActionId,
            Self::ToggleBorder => ACT_IMG_TOGGLE_BORDER,
            Self::ToggleCaptionMode => ACT_IMG_TOGGLE_CAPTION_MODE,
        }
    }
}
