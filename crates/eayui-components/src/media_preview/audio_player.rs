//! Interactive GPU [`AudioPlayer`] with waveform scrubber, transport controls,
//! playback speed, volume/mute, and compact voice-note mode.

use std::borrow::Cow;

use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_mono};

use crate::BORDER_W;

/// Layout variant for [`AudioPlayer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AudioPlayerVariant {
    /// Full studio card with title, artist, waveform scrubber, volume, and speed controls.
    #[default]
    Card,
    /// Compact horizontal bar suited for chat voice notes and inline previews.
    Compact,
}

/// Per-instance style overrides for [`AudioPlayer`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AudioPlayerStyle {
    /// Card surface background colour.
    pub bg: Option<Rgba>,
    /// Card hairline border colour.
    pub border: Option<Rgba>,
    /// Played waveform bar colour.
    pub wave_active: Option<Rgba>,
    /// Unplayed waveform bar colour.
    pub wave_idle: Option<Rgba>,
    /// Outer corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Resolved visual tokens for [`AudioPlayer`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedAudioPlayerStyle {
    /// Card background colour.
    pub bg: Rgba,
    /// Card border colour.
    pub border: Rgba,
    /// Played waveform bar colour.
    pub wave_active: Rgba,
    /// Unplayed waveform bar colour.
    pub wave_idle: Rgba,
    /// Outer corner radius.
    pub radius: f32,
}

/// Resolves [`AudioPlayer`] visual tokens from `theme` and `overrides`.
#[must_use]
pub fn resolve_audio_player_style(
    theme: &EayTheme,
    overrides: AudioPlayerStyle,
) -> ResolvedAudioPlayerStyle {
    let c = &theme.colors;
    ResolvedAudioPlayerStyle {
        bg: overrides.bg.unwrap_or(c.surface),
        border: overrides.border.unwrap_or(c.border),
        wave_active: overrides.wave_active.unwrap_or(c.accent),
        wave_idle: overrides.wave_idle.unwrap_or(c.border_strong),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
    }
}

/// Formats seconds as `mm:ss` (or `h:mm:ss` for durations >= 1 hour).
#[must_use]
pub fn format_media_time(secs: f32) -> String {
    let total = secs.max(0.0).round() as u32;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

/// Default procedural waveform peaks when callers omit custom samples.
const DEFAULT_PEAKS: [f32; 36] = [
    0.22, 0.44, 0.72, 0.56, 0.88, 0.64, 0.35, 0.52, 0.94, 0.81, 0.48, 0.30, 0.62, 0.78, 0.96, 0.70,
    0.42, 0.58, 0.85, 0.66, 0.38, 0.50, 0.76, 0.91, 0.60, 0.32, 0.46, 0.80, 0.74, 0.54, 0.86, 0.62,
    0.40, 0.55, 0.34, 0.24,
];

/// Interactive GPU audio player with waveform visualization and transport controls.
#[derive(Debug, Clone)]
pub struct AudioPlayer<'a> {
    title: Cow<'a, str>,
    artist: Option<Cow<'a, str>>,
    badge: Option<Cow<'a, str>>,
    variant: AudioPlayerVariant,
    playing: bool,
    current_secs: f32,
    duration_secs: f32,
    volume: f32,
    muted: bool,
    speed: f32,
    peaks: Vec<f32>,
    width: Option<f32>,
    on_toggle_play: Option<ActionId>,
    on_seek_drag: Option<ActionId>,
    on_toggle_mute: Option<ActionId>,
    on_volume_drag: Option<ActionId>,
    on_cycle_speed: Option<ActionId>,
    style: AudioPlayerStyle,
}

impl<'a> AudioPlayer<'a> {
    /// Creates a new [`AudioPlayer`] for `title` with `duration_secs`.
    #[must_use]
    pub fn new(title: impl Into<Cow<'a, str>>, duration_secs: f32) -> Self {
        Self {
            title: title.into(),
            artist: None,
            badge: None,
            variant: AudioPlayerVariant::Card,
            playing: false,
            current_secs: 0.0,
            duration_secs: duration_secs.max(1.0),
            volume: 0.8,
            muted: false,
            speed: 1.0,
            peaks: DEFAULT_PEAKS.to_vec(),
            width: None,
            on_toggle_play: None,
            on_seek_drag: None,
            on_toggle_mute: None,
            on_volume_drag: None,
            on_cycle_speed: None,
            style: AudioPlayerStyle::default(),
        }
    }

    /// Sets the subtitle / artist / channel label.
    #[must_use]
    pub fn artist(mut self, artist: impl Into<Cow<'a, str>>) -> Self {
        self.artist = Some(artist.into());
        self
    }

    /// Sets an optional format/bitrate badge (e.g. `"FLAC · 96kHz"` or `"MP3"`).
    #[must_use]
    pub fn badge(mut self, badge: impl Into<Cow<'a, str>>) -> Self {
        self.badge = Some(badge.into());
        self
    }

    /// Selects [`AudioPlayerVariant::Card`] or [`AudioPlayerVariant::Compact`].
    #[must_use]
    pub const fn variant(mut self, variant: AudioPlayerVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets playback state (`true` animates live waveform activity).
    #[must_use]
    pub const fn playing(mut self, playing: bool) -> Self {
        self.playing = playing;
        self
    }

    /// Sets current playback position in seconds.
    #[must_use]
    pub fn current_secs(mut self, secs: f32) -> Self {
        self.current_secs = secs.clamp(0.0, self.duration_secs);
        self
    }

    /// Sets normalized volume (`0.0..=1.0`).
    #[must_use]
    pub fn volume(mut self, volume: f32) -> Self {
        self.volume = volume.clamp(0.0, 1.0);
        self
    }

    /// Marks audio as muted.
    #[must_use]
    pub const fn muted(mut self, muted: bool) -> Self {
        self.muted = muted;
        self
    }

    /// Sets playback speed multiplier (e.g. `0.5`, `1.0`, `1.25`, `1.5`, `2.0`).
    #[must_use]
    pub fn speed(mut self, speed: f32) -> Self {
        self.speed = speed.clamp(0.25, 4.0);
        self
    }

    /// Supplies custom normalized waveform peak amplitudes (`0.0..=1.0`).
    #[must_use]
    pub fn peaks(mut self, peaks: impl IntoIterator<Item = f32>) -> Self {
        let v: Vec<f32> = peaks.into_iter().map(|p| p.clamp(0.08, 1.0)).collect();
        if !v.is_empty() {
            self.peaks = v;
        }
        self
    }

    /// Sets an explicit logical pixel width.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(220.0));
        self
    }

    /// Action fired when the Play / Pause button is clicked.
    #[must_use]
    pub fn on_toggle_play(mut self, action: impl Into<eayui_core::Action>) -> Self {
        self.on_toggle_play = Some(action.into().id());
        self
    }

    /// Drag action (`ratio_x` in `0.0..=1.0`) fired when scrubbing the waveform.
    #[must_use]
    pub fn on_seek_drag(mut self, action: impl Into<eayui_core::Action>) -> Self {
        self.on_seek_drag = Some(action.into().id());
        self
    }

    /// Action fired when the Mute toggle is clicked.
    #[must_use]
    pub fn on_toggle_mute(mut self, action: impl Into<eayui_core::Action>) -> Self {
        self.on_toggle_mute = Some(action.into().id());
        self
    }

    /// Drag action (`ratio_x` in `0.0..=1.0`) fired when adjusting the volume bar.
    #[must_use]
    pub fn on_volume_drag(mut self, action: impl Into<eayui_core::Action>) -> Self {
        self.on_volume_drag = Some(action.into().id());
        self
    }

    /// Action fired when the playback speed pill is clicked.
    #[must_use]
    pub fn on_cycle_speed(mut self, action: impl Into<eayui_core::Action>) -> Self {
        self.on_cycle_speed = Some(action.into().id());
        self
    }

    /// Applies per-instance colour and radius overrides.
    #[must_use]
    pub const fn style(mut self, style: AudioPlayerStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the GPU [`AudioPlayer`] node tree into `arena`.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_audio_player_style(theme, self.style);
        let c = &theme.colors;
        let ratio = (self.current_secs / self.duration_secs).clamp(0.0, 1.0);
        if self.playing {
            arena.wants_continuous_frame = true;
        }
        let phase = arena.elapsed_secs;

        let play_btn = build_play_button(
            arena,
            theme,
            self.playing,
            if self.variant == AudioPlayerVariant::Compact {
                32.0
            } else {
                38.0
            },
            self.on_toggle_play,
        );

        let bar_h = if self.variant == AudioPlayerVariant::Compact {
            24.0
        } else {
            34.0
        };
        let bar_count = if self.variant == AudioPlayerVariant::Compact {
            self.peaks.len().min(28)
        } else {
            self.peaks.len()
        };
        let mut bars = Vec::with_capacity(bar_count);
        for i in 0..bar_count {
            let p = self.peaks[i % self.peaks.len()];
            let pos = (i as f32 + 0.5) / bar_count as f32;
            let live_mod = if self.playing {
                let wave = ((phase * 5.2 + i as f32 * 0.65).sin() * 0.16) + 1.0;
                (p * wave).clamp(0.14, 1.0)
            } else {
                p
            };
            let h = (live_mod * bar_h).max(4.0);
            let col = if pos <= ratio {
                s.wave_active
            } else {
                s.wave_idle
            };
            bars.push(
                div()
                    .grow(1.0)
                    .basis_0()
                    .min_w(2.0)
                    .h(h)
                    .rounded(theme.radius.full)
                    .bg(col)
                    .build(arena),
            );
        }

        let mut waveform = div()
            .row()
            .grow(1.0)
            .basis_0()
            .min_w(80.0)
            .h(bar_h + 4.0)
            .items_center()
            .gap(2.5)
            .children(bars);
        if let Some(act) = self.on_seek_drag {
            waveform = waveform.on_drag(act);
        }
        let waveform = waveform.build(arena);

        let time_str = format!(
            "{} / {}",
            format_media_time(self.current_secs),
            format_media_time(self.duration_secs)
        );
        let speed_lbl = format_speed(self.speed);

        if self.variant == AudioPlayerVariant::Compact {
            let mut spd = div()
                .px(6.0)
                .py(2.0)
                .rounded(theme.radius.sm)
                .bg(c.elevated)
                .border(BORDER_W, c.border)
                .child(text_mono(arena, speed_lbl, c.text_secondary, 10.5));
            if let Some(act) = self.on_cycle_speed {
                spd = spd.on_click(act).hover_bg(c.hover);
            }
            let mut root = div()
                .row()
                .items_center()
                .gap(10.0)
                .px(12.0)
                .py(8.0)
                .bg(s.bg)
                .border(BORDER_W, s.border)
                .rounded(theme.radius.full)
                .children([
                    play_btn,
                    waveform,
                    text_mono(
                        arena,
                        format_media_time(self.current_secs),
                        c.text_muted,
                        11.0,
                    ),
                    spd.build(arena),
                ]);
            if let Some(w) = self.width {
                root = root.w(w);
            } else {
                root = root.w_full();
            }
            return root.build(arena);
        }

        // Card header row
        let mut title_col = vec![text_medium(
            arena,
            self.title.as_ref(),
            c.text,
            theme.type_scale.small,
        )];
        if let Some(ref artist) = self.artist {
            title_col.push(text(
                arena,
                artist.as_ref(),
                c.text_muted,
                theme.type_scale.caption,
            ));
        }
        let mut hdr_kids = vec![
            play_btn,
            div()
                .col()
                .grow(1.0)
                .basis_0()
                .min_w(0.0)
                .gap(2.0)
                .children(title_col)
                .build(arena),
        ];
        if let Some(ref b) = self.badge {
            hdr_kids.push(
                div()
                    .px(7.0)
                    .py(3.0)
                    .rounded(theme.radius.sm)
                    .bg(c.elevated)
                    .border(BORDER_W, c.border)
                    .child(text_mono(arena, b.as_ref(), c.text_secondary, 10.0))
                    .build(arena),
            );
        }
        let header = div()
            .row()
            .w_full()
            .items_center()
            .gap(10.0)
            .children(hdr_kids)
            .build(arena);

        // Footer transport controls (timecode, speed pill, mute + volume slider)
        let mut spd_btn = div()
            .px(7.0)
            .py(3.0)
            .rounded(theme.radius.sm)
            .bg(c.elevated)
            .border(BORDER_W, c.border)
            .child(text_mono(arena, speed_lbl, c.text, 10.5));
        if let Some(act) = self.on_cycle_speed {
            spd_btn = spd_btn.on_click(act).hover_bg(c.hover);
        }
        let vol_ratio = if self.muted { 0.0 } else { self.volume };
        let mut mute_btn = div()
            .px(6.0)
            .py(3.0)
            .rounded(theme.radius.sm)
            .bg(c.elevated)
            .border(BORDER_W, c.border)
            .child(text_mono(
                arena,
                if self.muted { "MUTE" } else { "VOL" },
                if self.muted {
                    c.danger
                } else {
                    c.text_secondary
                },
                10.0,
            ));
        if let Some(act) = self.on_toggle_mute {
            mute_btn = mute_btn.on_click(act).hover_bg(c.hover);
        }
        let vol_fill = div()
            .w((vol_ratio * 64.0).max(if vol_ratio > 0.0 { 4.0 } else { 0.0 }))
            .h(4.0)
            .rounded(theme.radius.full)
            .bg(c.accent)
            .build(arena);
        let mut vol_track = div().row().w(64.0).h(12.0).items_center().child(
            div()
                .row()
                .w(64.0)
                .h(4.0)
                .rounded(theme.radius.full)
                .bg(c.border_strong)
                .child(vol_fill)
                .build(arena),
        );
        if let Some(act) = self.on_volume_drag {
            vol_track = vol_track.on_drag(act);
        }
        let right_ctrls = div()
            .row()
            .items_center()
            .gap(6.0)
            .children([
                spd_btn.build(arena),
                mute_btn.build(arena),
                vol_track.build(arena),
            ])
            .build(arena);
        let footer = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .children([text_mono(arena, time_str, c.text_muted, 11.0), right_ctrls])
            .build(arena);

        let mut root = div()
            .col()
            .gap(10.0)
            .p(14.0)
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .children([header, waveform, footer]);
        if let Some(w) = self.width {
            root = root.w(w);
        } else {
            root = root.w_full();
        }
        root.build(arena)
    }
}

/// Renders a crisp circular GPU Play/Pause transport button.
pub(crate) fn build_play_button(
    arena: &mut UiArena,
    theme: &EayTheme,
    playing: bool,
    size: f32,
    on_click: Option<ActionId>,
) -> NodeId {
    let c = &theme.colors;
    let glyph = if playing {
        div()
            .row()
            .items_center()
            .justify_center()
            .gap(3.0)
            .children([
                div()
                    .w(3.0)
                    .h(11.0)
                    .rounded(1.0)
                    .bg(c.on_accent)
                    .build(arena),
                div()
                    .w(3.0)
                    .h(11.0)
                    .rounded(1.0)
                    .bg(c.on_accent)
                    .build(arena),
            ])
            .build(arena)
    } else {
        // Stepped crisp geometric play triangle using 3 stacked bars
        div()
            .row()
            .items_center()
            .pl(2.0)
            .gap(1.0)
            .children([
                div()
                    .w(2.5)
                    .h(11.0)
                    .rounded(0.8)
                    .bg(c.on_accent)
                    .build(arena),
                div()
                    .w(2.5)
                    .h(7.5)
                    .rounded(0.8)
                    .bg(c.on_accent)
                    .build(arena),
                div()
                    .w(2.5)
                    .h(4.0)
                    .rounded(0.8)
                    .bg(c.on_accent)
                    .build(arena),
            ])
            .build(arena)
    };
    let mut btn = div()
        .row()
        .w(size)
        .h(size)
        .shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme.radius.full)
        .bg(c.accent)
        .hover_bg(c.accent_hover)
        .child(glyph);
    if let Some(act) = on_click {
        btn = btn.on_click(act);
    }
    btn.build(arena)
}

fn format_speed(speed: f32) -> String {
    if (speed - speed.round()).abs() < 0.01 {
        format!("{}x", speed.round() as i32)
    } else {
        format!("{speed:.2}x")
            .trim_end_matches('0')
            .replace(".x", "x")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_media_time_handles_minutes_and_hours() {
        assert_eq!(format_media_time(0.0), "00:00");
        assert_eq!(format_media_time(95.0), "01:35");
        assert_eq!(format_media_time(3661.0), "1:01:01");
    }
}
