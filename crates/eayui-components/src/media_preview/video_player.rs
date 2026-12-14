//! Interactive GPU [`VideoPlayer`] with 16:9 poster/frame viewport, chapter markers,
//! timeline scrubber, playback speed, CC subtitles overlay, and PiP/fullscreen toggles.

use std::borrow::Cow;

use eayui_core::{
    ActionId, BoxDecoration, DecorationImage, EayTheme, Gradient, ImageFit, ImageId, NodeId, Rgba,
    UiArena, div, text, text_medium, text_mono,
};

use super::audio_player::{build_play_button, format_media_time};
use crate::BORDER_W;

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
    pub const fn on_toggle_play(mut self, action: ActionId) -> Self {
        self.on_toggle_play = Some(action);
        self
    }

    /// Drag action (`ratio_x`) fired when scrubbing the timeline.
    #[must_use]
    pub const fn on_seek_drag(mut self, action: ActionId) -> Self {
        self.on_seek_drag = Some(action);
        self
    }

    /// Action fired when toggling mute.
    #[must_use]
    pub const fn on_toggle_mute(mut self, action: ActionId) -> Self {
        self.on_toggle_mute = Some(action);
        self
    }

    /// Action fired when cycling playback speed.
    #[must_use]
    pub const fn on_cycle_speed(mut self, action: ActionId) -> Self {
        self.on_cycle_speed = Some(action);
        self
    }

    /// Action fired when toggling CC subtitles.
    #[must_use]
    pub const fn on_toggle_captions(mut self, action: ActionId) -> Self {
        self.on_toggle_captions = Some(action);
        self
    }

    /// Action fired when toggling PiP mode.
    #[must_use]
    pub const fn on_toggle_pip(mut self, action: ActionId) -> Self {
        self.on_toggle_pip = Some(action);
        self
    }

    /// Action fired when toggling Fullscreen mode.
    #[must_use]
    pub const fn on_toggle_fullscreen(mut self, action: ActionId) -> Self {
        self.on_toggle_fullscreen = Some(action);
        self
    }

    /// Base action ID for clicking chapter pills (`base + idx`).
    #[must_use]
    pub const fn on_select_chapter_base(mut self, base: ActionId) -> Self {
        self.on_select_chapter_base = Some(base);
        self
    }

    /// Applies per-instance visual overrides.
    #[must_use]
    pub const fn style(mut self, style: VideoPlayerStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the GPU [`VideoPlayer`] node tree into `arena`.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_video_player_style(theme, self.style);
        let c = &theme.colors;
        if self.playing {
            arena.wants_continuous_frame = true;
        }
        let ratio = (self.current_secs / self.duration_secs).clamp(0.0, 1.0);
        let buf_ratio = (self.buffered_secs / self.duration_secs).clamp(ratio, 1.0);
        let active_chapter = self
            .chapters
            .iter()
            .rev()
            .find(|ch| self.current_secs >= ch.start_secs)
            .map(|ch| ch.label.as_ref());

        // Backdrop poster or procedural cinema gradient
        let mut stage_dec = BoxDecoration::new().color(Rgba::rgba8(9, 10, 14, 255));
        if let Some(id) = self.poster {
            stage_dec = stage_dec.image(DecorationImage::new(id, ImageFit::Cover));
        } else {
            stage_dec = stage_dec.gradient(Gradient::linear(
                135.0,
                Rgba::rgba8(18, 22, 34, 255),
                Rgba::rgba8(9, 10, 15, 255),
            ));
        }

        // Top overlay bar: Title + active chapter + resolution pill
        let mut top_left = vec![text_medium(arena, self.title.as_ref(), Rgba::rgba8(250, 250, 250, 245), 12.0)];
        if let Some(ch) = active_chapter {
            top_left.push(text(arena, format!("· {ch}"), Rgba::rgba8(212, 212, 220, 210), 11.0));
        }
        let mut top_kids = vec![div().row().items_center().gap(6.0).children(top_left).build(arena)];
        if let Some(ref res) = self.resolution_badge {
            let live_dot = if self.playing {
                div().w(6.0).h(6.0).rounded(theme.radius.full).bg(c.success).build(arena)
            } else {
                div().w(6.0).h(6.0).rounded(theme.radius.full).bg(Rgba::rgba8(161, 161, 170, 200)).build(arena)
            };
            top_kids.push(
                div()
                    .row()
                    .items_center()
                    .gap(5.0)
                    .px(7.0)
                    .py(3.0)
                    .rounded(theme.radius.sm)
                    .bg(Rgba::rgba8(9, 9, 12, 185))
                    .border(BORDER_W, Rgba::rgba8(255, 255, 255, 36))
                    .children([
                        live_dot,
                        text_mono(arena, res.as_ref(), Rgba::rgba8(244, 244, 248, 235), 10.0),
                    ])
                    .build(arena),
            );
        }
        let top_bar = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(12.0)
            .py(10.0)
            .decoration(BoxDecoration::new().gradient(Gradient::linear(
                180.0,
                Rgba::rgba8(0, 0, 0, 175),
                Rgba::rgba8(0, 0, 0, 0),
            )))
            .children(top_kids)
            .build(arena);

        // Center area: Play CTA when paused, or subtle live scanning bar when playing
        let center_node = if !self.playing {
            let big_play = build_play_button(arena, theme, false, 48.0, self.on_toggle_play);
            div()
                .row()
                .grow(1.0)
                .w_full()
                .items_center()
                .justify_center()
                .child(big_play)
                .build(arena)
        } else {
            let mut center_kids = Vec::new();
            if self.captions_on
                && let Some(ref cap) = self.subtitle_text
            {
                center_kids.push(
                    div()
                        .px(12.0)
                        .py(5.0)
                        .rounded(theme.radius.sm)
                        .bg(Rgba::rgba8(8, 8, 12, 210))
                        .child(text(arena, cap.as_ref(), Rgba::rgba8(250, 250, 250, 250), 12.0))
                        .build(arena),
                );
            }
            let mut area = div()
                .col()
                .grow(1.0)
                .w_full()
                .items_center()
                .justify_end()
                .pb(8.0)
                .children(center_kids);
            if let Some(act) = self.on_toggle_play {
                area = area.on_click(act);
            }
            area.build(arena)
        };

        // Scrubber track with buffer bar + progress fill + chapter ticks
        let track_w = (self.width - 24.0).max(160.0);
        let mut track_layers = vec![
            div()
                .absolute()
                .inset(Some(5.0), None, None, Some(0.0))
                .w(track_w)
                .h(4.0)
                .rounded(theme.radius.full)
                .bg(Rgba::rgba8(255, 255, 255, 52))
                .build(arena),
            div()
                .absolute()
                .inset(Some(5.0), None, None, Some(0.0))
                .w((track_w * buf_ratio).max(2.0))
                .h(4.0)
                .rounded(theme.radius.full)
                .bg(Rgba::rgba8(255, 255, 255, 96))
                .build(arena),
            div()
                .absolute()
                .inset(Some(5.0), None, None, Some(0.0))
                .w((track_w * ratio).max(4.0))
                .h(4.0)
                .rounded(theme.radius.full)
                .bg(s.progress_color)
                .build(arena),
        ];
        for ch in &self.chapters {
            let x = ((ch.start_secs / self.duration_secs).clamp(0.0, 1.0) * track_w) - 1.0;
            if x > 4.0 && x < track_w - 4.0 {
                track_layers.push(
                    div()
                        .absolute()
                        .inset(Some(4.0), None, None, Some(x))
                        .w(2.0)
                        .h(6.0)
                        .bg(Rgba::rgba8(12, 12, 16, 220))
                        .build(arena),
                );
            }
        }
        // Scrubber thumb
        track_layers.push(
            div()
                .absolute()
                .inset(Some(2.0), None, None, Some((track_w * ratio - 5.0).clamp(0.0, track_w - 10.0)))
                .w(10.0)
                .h(10.0)
                .rounded(theme.radius.full)
                .bg(Rgba::rgba8(250, 250, 250, 255))
                .build(arena),
        );
        let mut scrubber = div().w(track_w).h(14.0).children(track_layers);
        if let Some(act) = self.on_seek_drag {
            scrubber = scrubber.on_drag(act);
        }
        let scrubber = scrubber.build(arena);

        // Transport bottom row
        let mini_play = build_play_button(arena, theme, self.playing, 26.0, self.on_toggle_play);
        let timecode = text_mono(
            arena,
            format!(
                "{} / {}",
                format_media_time(self.current_secs),
                format_media_time(self.duration_secs)
            ),
            Rgba::rgba8(236, 236, 242, 235),
            10.5,
        );
        let pill = |arena: &mut UiArena, lbl: String, active: bool, action: Option<ActionId>| {
            let mut p = div()
                .px(6.0)
                .py(2.5)
                .rounded(theme.radius.sm)
                .bg(if active { c.accent } else { Rgba::rgba8(255, 255, 255, 24) })
                .child(text_mono(
                    arena,
                    lbl,
                    if active { c.on_accent } else { Rgba::rgba8(240, 240, 245, 230) },
                    10.0,
                ));
            if let Some(act) = action {
                p = p.on_click(act);
            }
            p.build(arena)
        };
        let speed_lbl = if (self.speed - self.speed.round()).abs() < 0.01 {
            format!("{}x", self.speed.round() as i32)
        } else {
            format!("{:.2}x", self.speed).trim_end_matches('0').replace(".x", "x")
        };
        let vol_lbl = if self.muted {
            "MUTE".to_string()
        } else {
            format!("{}%", (self.volume * 100.0).round() as u32)
        };
        let right_tools = div()
            .row()
            .items_center()
            .gap(5.0)
            .children([
                pill(arena, vol_lbl, self.muted, self.on_toggle_mute),
                pill(arena, speed_lbl, (self.speed - 1.0).abs() > 0.01, self.on_cycle_speed),
                pill(arena, "CC".to_string(), self.captions_on, self.on_toggle_captions),
                pill(arena, "PiP".to_string(), self.pip_active, self.on_toggle_pip),
                pill(
                    arena,
                    if self.fullscreen { "EXIT" } else { "FULL" }.to_string(),
                    self.fullscreen,
                    self.on_toggle_fullscreen,
                ),
            ])
            .build(arena);

        let transport_row = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .children([
                div().row().items_center().gap(8.0).children([mini_play, timecode]).build(arena),
                right_tools,
            ])
            .build(arena);

        let bottom_chrome = div()
            .col()
            .w_full()
            .gap(6.0)
            .px(12.0)
            .pt(14.0)
            .pb(10.0)
            .decoration(BoxDecoration::new().gradient(Gradient::linear(
                180.0,
                Rgba::rgba8(0, 0, 0, 0),
                Rgba::rgba8(0, 0, 0, 215),
            )))
            .children([scrubber, transport_row])
            .build(arena);

        let viewport = div()
            .col()
            .w(self.width)
            .h(self.height)
            .clip()
            .rounded(s.radius)
            .border(BORDER_W, s.border)
            .decoration(stage_dec)
            .children([top_bar, center_node, bottom_chrome])
            .build(arena);

        if self.chapters.is_empty() {
            return viewport;
        }

        // Optional clickable chapter jump strip below the video frame
        let ch_pills: Vec<NodeId> = self
            .chapters
            .iter()
            .enumerate()
            .map(|(i, ch)| {
                let is_cur = active_chapter == Some(ch.label.as_ref());
                let mut item = div()
                    .row()
                    .items_center()
                    .gap(5.0)
                    .px(8.0)
                    .py(4.0)
                    .rounded(theme.radius.sm)
                    .bg(if is_cur { c.elevated } else { c.surface })
                    .border(BORDER_W, if is_cur { c.border_strong } else { c.border })
                    .children([
                        text_mono(arena, format_media_time(ch.start_secs), c.text_muted, 10.0),
                        text(arena, ch.label.as_ref(), if is_cur { c.text } else { c.text_secondary }, 11.0),
                    ]);
                if let Some(base) = self.on_select_chapter_base {
                    item = item.on_click(base + i as u64).hover_bg(c.hover);
                }
                item.build(arena)
            })
            .collect();
        let chapter_bar = div().row().wrap().w(self.width).gap(6.0).children(ch_pills).build(arena);

        div().col().gap(8.0).children([viewport, chapter_bar]).build(arena)
    }
}
