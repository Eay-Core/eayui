//! Interactive GPU [`VideoPlayer`] with 16:9 poster/frame viewport, chapter markers,
//! timeline scrubber, playback speed, CC subtitles overlay, and PiP/fullscreen toggles.

use std::borrow::Cow;

use eayui_core::{
    Action, ActionId, BoxDecoration, DecorationImage, EayTheme, Gradient, ImageFit, ImageId,
    NodeId, Rgba, UiArena, div, text, text_medium, text_mono,
};

use super::audio_player::{build_play_button, format_media_time};
use crate::BORDER_W;

mod parts;

/// Chapter marker rendered along the [`VideoPlayer`] timeline scrubber.
#[derive(Debug, Clone)]
pub struct VideoChapter<'a> {
    /// Human-readable chapter title.
    pub label: Cow<'a, str>,
    /// Start timestamp in seconds.
    pub start_secs: f32,
}

impl<'a> VideoChapter<'a> {
    /// Creates a new [`VideoChapter`] starting at `start_secs`.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, start_secs: f32) -> Self {
        Self {
            label: label.into(),
            start_secs: start_secs.max(0.0),
        }
    }
}

/// Per-instance style overrides for [`VideoPlayer`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct VideoPlayerStyle {
    /// Outer border colour.
    pub border: Option<Rgba>,
    /// Active timeline fill colour.
    pub progress_color: Option<Rgba>,
    /// Outer corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Resolved visual tokens for [`VideoPlayer`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedVideoPlayerStyle {
    /// Outer border colour.
    pub border: Rgba,
    /// Active timeline fill colour.
    pub progress_color: Rgba,
    /// Outer corner radius.
    pub radius: f32,
}

/// Resolves [`VideoPlayer`] visual tokens from `theme` and `overrides`.
#[must_use]
pub fn resolve_video_player_style(
    theme: &EayTheme,
    overrides: VideoPlayerStyle,
) -> ResolvedVideoPlayerStyle {
    let c = &theme.colors;
    ResolvedVideoPlayerStyle {
        border: overrides.border.unwrap_or(c.border),
        progress_color: overrides.progress_color.unwrap_or(c.accent),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
    }
}

/// Interactive GPU video player with chaptered timeline, CC overlay, and transport chrome.
#[derive(Debug, Clone)]
pub struct VideoPlayer<'a> {
    title: Cow<'a, str>,
    poster: Option<ImageId>,
    resolution_badge: Option<Cow<'a, str>>,
    subtitle_text: Option<Cow<'a, str>>,
    playing: bool,
    current_secs: f32,
    buffered_secs: f32,
    duration_secs: f32,
    volume: f32,
    muted: bool,
    speed: f32,
    captions_on: bool,
    pip_active: bool,
    fullscreen: bool,
    chapters: Vec<VideoChapter<'a>>,
    width: f32,
    height: f32,
    on_toggle_play: Option<ActionId>,
    on_seek_drag: Option<ActionId>,
    on_toggle_mute: Option<ActionId>,
    on_cycle_speed: Option<ActionId>,
    on_toggle_captions: Option<ActionId>,
    on_toggle_pip: Option<ActionId>,
    on_toggle_fullscreen: Option<ActionId>,
    on_select_chapter_base: Option<ActionId>,
    style: VideoPlayerStyle,
}

impl<'a> VideoPlayer<'a> {
    /// Creates a new [`VideoPlayer`] with `title` and `duration_secs` (default 480x270 16:9).
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, duration_secs: f32) -> Self {
        let dur = duration_secs.max(1.0);
        Self {
            title: title.into(),
            poster: None,
            resolution_badge: Some(Cow::Borrowed("1080p60")),
            subtitle_text: None,
            playing: false,
            current_secs: 0.0,
            buffered_secs: (dur * 0.45).min(dur),
            duration_secs: dur,
            volume: 0.85,
            muted: false,
            speed: 1.0,
            captions_on: false,
            pip_active: false,
            fullscreen: false,
            chapters: Vec::new(),
            width: 480.0,
            height: 270.0,
            on_toggle_play: None,
            on_seek_drag: None,
            on_toggle_mute: None,
            on_cycle_speed: None,
            on_toggle_captions: None,
            on_toggle_pip: None,
            on_toggle_fullscreen: None,
            on_select_chapter_base: None,
            style: VideoPlayerStyle::default(),
        }
    }

    /// Sets the GPU texture [`ImageId`] rendered as poster/frame backdrop.
    #[must_use]
    pub const fn poster(mut self, id: ImageId) -> Self {
        self.poster = Some(id);
        self
    }

    /// Sets the resolution/codec badge shown in the top-right corner (e.g. `"4K HDR"`).
    #[must_use]
    pub fn resolution_badge(mut self, badge: impl Into<Cow<'a, str>>) -> Self {
        self.resolution_badge = Some(badge.into());
        self
    }

    /// Sets active closed-caption text displayed when [`Self::captions_on`] is `true`.
    #[must_use]
    pub fn subtitle_text(mut self, text: impl Into<Cow<'a, str>>) -> Self {
        self.subtitle_text = Some(text.into());
        self
    }

    /// Sets viewport dimensions in logical pixels.
    #[must_use]
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width.max(260.0);
        self.height = height.max(150.0);
        self
    }

    /// Sets playback state.
    #[must_use]
    pub const fn playing(mut self, playing: bool) -> Self {
        self.playing = playing;
        self
    }

    /// Sets current timestamp in seconds.
    #[must_use]
    pub fn current_secs(mut self, secs: f32) -> Self {
        self.current_secs = secs.clamp(0.0, self.duration_secs);
        self
    }

    /// Sets buffered timestamp in seconds.
    #[must_use]
    pub fn buffered_secs(mut self, secs: f32) -> Self {
        self.buffered_secs = secs.clamp(self.current_secs, self.duration_secs);
        self
    }

    /// Sets normalized volume (`0.0..=1.0`).
    #[must_use]
    pub fn volume(mut self, volume: f32) -> Self {
        self.volume = volume.clamp(0.0, 1.0);
        self
    }

    /// Sets muted state.
    #[must_use]
    pub const fn muted(mut self, muted: bool) -> Self {
        self.muted = muted;
        self
    }

    /// Sets playback speed multiplier.
    #[must_use]
    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed.clamp(0.25, 4.0);
        self
    }

    /// Toggles closed captions overlay visibility.
    #[must_use]
    pub const fn captions_on(mut self, on: bool) -> Self {
        self.captions_on = on;
        self
    }

    /// Sets Picture-in-Picture active indicator.
    #[must_use]
    pub const fn pip_active(mut self, active: bool) -> Self {
        self.pip_active = active;
        self
    }

    /// Sets Fullscreen active indicator.
    #[must_use]
    pub const fn fullscreen(mut self, fs: bool) -> Self {
        self.fullscreen = fs;
        self
    }

    /// Attaches chapter markers along the timeline.
    #[must_use]
    pub fn chapters(mut self, chapters: impl IntoIterator<Item = VideoChapter<'a>>) -> Self {
        self.chapters = chapters.into_iter().collect();
        self
    }

    /// Action fired when toggling Play/Pause.
    #[must_use]
    pub fn on_toggle_play(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle_play = Some(action.into().id());
        self
    }

    /// Drag action (`ratio_x`) fired when scrubbing the timeline.
    #[must_use]
    pub fn on_seek_drag(mut self, action: impl Into<Action>) -> Self {
        self.on_seek_drag = Some(action.into().id());
        self
    }

    /// Action fired when toggling mute.
    #[must_use]
    pub fn on_toggle_mute(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle_mute = Some(action.into().id());
        self
    }

    /// Action fired when cycling playback speed.
    #[must_use]
    pub fn on_cycle_speed(mut self, action: impl Into<Action>) -> Self {
        self.on_cycle_speed = Some(action.into().id());
        self
    }

    /// Action fired when toggling CC subtitles.
    #[must_use]
    pub fn on_toggle_captions(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle_captions = Some(action.into().id());
        self
    }

    /// Action fired when toggling PiP mode.
    #[must_use]
    pub fn on_toggle_pip(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle_pip = Some(action.into().id());
        self
    }

    /// Action fired when toggling Fullscreen mode.
    #[must_use]
    pub fn on_toggle_fullscreen(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle_fullscreen = Some(action.into().id());
        self
    }

    /// Base action ID for clicking chapter pills (`base + idx`).
    #[must_use]
    pub fn on_select_chapter<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_select_chapter_base = Some(eayui_core::indexed(make));
        self
    }

    /// Applies per-instance visual overrides.
    #[must_use]
    pub const fn style(mut self, style: VideoPlayerStyle) -> Self {
        self.style = style;
        self
    }
}
