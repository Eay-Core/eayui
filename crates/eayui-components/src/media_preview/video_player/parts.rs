//! Continuation of `video_player.rs` (split to stay under 600 lines).

use super::*;
use eayui_core::{AccessRole, Accessible};

impl<'a> VideoPlayer<'a> {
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
        let mut top_left = vec![text_medium(
            arena,
            self.title.as_ref(),
            Rgba::rgba8(250, 250, 250, 245),
            12.0,
        )];
        if let Some(ch) = active_chapter {
            top_left.push(text(
                arena,
                format!("· {ch}"),
                Rgba::rgba8(212, 212, 220, 210),
                11.0,
            ));
        }
        let mut top_kids = vec![
            div()
                .row()
                .items_center()
                .gap(6.0)
                .children(top_left)
                .build(arena),
        ];
        if let Some(ref res) = self.resolution_badge {
            let live_dot = if self.playing {
                div()
                    .w(6.0)
                    .h(6.0)
                    .rounded(theme.radius.full)
                    .bg(c.success)
                    .build(arena)
            } else {
                div()
                    .w(6.0)
                    .h(6.0)
                    .rounded(theme.radius.full)
                    .bg(Rgba::rgba8(161, 161, 170, 200))
                    .build(arena)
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
                        .child(text(
                            arena,
                            cap.as_ref(),
                            Rgba::rgba8(250, 250, 250, 250),
                            12.0,
                        ))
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
                area = area
                    .on_click(Action::from_id(act))
                    .accessible(Accessible::new(AccessRole::Button, "Pause video"));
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
                .inset(
                    Some(2.0),
                    None,
                    None,
                    Some((track_w * ratio - 5.0).clamp(0.0, track_w - 10.0)),
                )
                .w(10.0)
                .h(10.0)
                .rounded(theme.radius.full)
                .bg(Rgba::rgba8(250, 250, 250, 255))
                .build(arena),
        );
        let mut scrubber = div().w(track_w).h(14.0).children(track_layers);
        if let Some(act) = self.on_seek_drag {
            scrubber = scrubber.on_drag(Action::from_id(act)).accessible(
                Accessible::new(AccessRole::Slider, "Seek video").numeric_range(
                    self.current_secs as f64,
                    0.0,
                    self.duration_secs as f64,
                ),
            );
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
        let pill = |arena: &mut UiArena,
                    lbl: String,
                    a11y: String,
                    active: bool,
                    action: Option<ActionId>| {
            let mut p = div()
                .px(6.0)
                .py(2.5)
                .rounded(theme.radius.sm)
                .bg(if active {
                    c.accent
                } else {
                    Rgba::rgba8(255, 255, 255, 24)
                })
                .child(text_mono(
                    arena,
                    lbl,
                    if active {
                        c.on_accent
                    } else {
                        Rgba::rgba8(240, 240, 245, 230)
                    },
                    10.0,
                ));
            if let Some(act) = action {
                p = p
                    .on_click(Action::from_id(act))
                    .accessible(Accessible::new(AccessRole::Button, a11y));
            }
            p.build(arena)
        };
        let speed_lbl = if (self.speed - self.speed.round()).abs() < 0.01 {
            format!("{}x", self.speed.round() as i32)
        } else {
            format!("{:.2}x", self.speed)
                .trim_end_matches('0')
                .replace(".x", "x")
        };
        let vol_lbl = if self.muted {
            "MUTE".to_string()
        } else {
            format!("{}%", (self.volume * 100.0).round() as u32)
        };
        let speed_a11y = format!("Playback speed {speed_lbl}");
        let right_tools = div()
            .row()
            .items_center()
            .gap(5.0)
            .children([
                pill(
                    arena,
                    vol_lbl,
                    if self.muted { "Unmute" } else { "Mute" }.to_string(),
                    self.muted,
                    self.on_toggle_mute,
                ),
                pill(
                    arena,
                    speed_lbl,
                    speed_a11y,
                    (self.speed - 1.0).abs() > 0.01,
                    self.on_cycle_speed,
                ),
                pill(
                    arena,
                    "CC".to_string(),
                    "Toggle captions".to_string(),
                    self.captions_on,
                    self.on_toggle_captions,
                ),
                pill(
                    arena,
                    "PiP".to_string(),
                    "Toggle picture-in-picture".to_string(),
                    self.pip_active,
                    self.on_toggle_pip,
                ),
                pill(
                    arena,
                    if self.fullscreen { "EXIT" } else { "FULL" }.to_string(),
                    if self.fullscreen {
                        "Exit fullscreen"
                    } else {
                        "Enter fullscreen"
                    }
                    .to_string(),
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
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children([mini_play, timecode])
                    .build(arena),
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
                        text(
                            arena,
                            ch.label.as_ref(),
                            if is_cur { c.text } else { c.text_secondary },
                            11.0,
                        ),
                    ]);
                if let Some(base) = self.on_select_chapter_base {
                    item = item
                        .on_click(Action::from_id(base + i as u64))
                        .hover_bg(c.hover)
                        .accessible(
                            Accessible::new(AccessRole::Button, format!("Chapter: {}", ch.label))
                                .current(is_cur),
                        );
                }
                item.build(arena)
            })
            .collect();
        let chapter_bar = div()
            .row()
            .wrap()
            .w(self.width)
            .gap(6.0)
            .children(ch_pills)
            .build(arena);

        div()
            .col()
            .gap(8.0)
            .children([viewport, chapter_bar])
            .build(arena)
    }
}
