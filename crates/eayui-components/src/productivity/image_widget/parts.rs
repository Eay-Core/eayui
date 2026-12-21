//! Continuation of `image_widget.rs` (split to stay under 600 lines).

use super::*;

impl Image {
    /// Emits the image frame (and optional outer `<figcaption>`) into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let s = resolve_image_style(theme, self.style);
        let radius = match self.shape {
            ImageShape::Square => 0.0,
            ImageShape::Circle => theme.radius.full,
            ImageShape::Pill => (self.width.min(self.height) * 0.5).max(8.0),
            ImageShape::Rounded => s.radius,
        };

        let (resolved_id, auto_phase, auto_error) =
            resolve_source_in_arena(arena, &self.source, self.width, self.height);
        let phase = self.phase.unwrap_or(auto_phase);
        let err = self
            .error
            .or(auto_error)
            .unwrap_or_else(|| ImageError::Custom(self.alt.clone()));

        let effective_opacity = match self.fade_in_id {
            Some(anim_id) if phase == ImagePhase::Ready => {
                self.opacity * arena.animate_from(0x494D_4700_0000_0000 ^ anim_id, 0.0, 1.0)
            }
            _ => self.opacity,
        };

        let mut layers = Vec::new();
        match phase {
            ImagePhase::Loading => {
                if let Some(builder) = self.loading_builder {
                    layers.push(builder(arena, theme, self.loading_progress));
                } else if let Some(w) = self.loading_widget {
                    layers.push(w);
                } else {
                    layers.push(build_loading_view(
                        arena,
                        theme,
                        self.width,
                        self.height,
                        radius,
                        self.full_width,
                        self.fit,
                        self.loading_preset,
                        self.placeholder,
                        self.loading_progress,
                    ));
                }
            }
            ImagePhase::Error => {
                if let Some(builder) = self.error_builder {
                    layers.push(builder(arena, theme, &err));
                } else if let Some(w) = self.error_widget {
                    layers.push(w);
                } else {
                    layers.push(build_error_view(
                        arena,
                        theme,
                        &self.alt,
                        &err,
                        self.height,
                        self.on_retry,
                    ));
                }
            }
            ImagePhase::Empty => {
                layers.push(
                    self.error_widget
                        .unwrap_or_else(|| build_empty_view(arena, theme, &self.alt, self.height)),
                );
            }
            ImagePhase::Ready => {
                if let Some(id) = resolved_id {
                    let mut tex = div().h(self.height).decoration(
                        BoxDecoration::new()
                            .image(
                                DecorationImage::new(id, self.fit).with_opacity(effective_opacity),
                            )
                            .border_radius(BorderRadius::all(radius)),
                    );
                    tex = if self.full_width {
                        tex.w_full()
                    } else {
                        tex.w(self.width)
                    };
                    let tex_node = tex.build(arena);
                    layers.push(match self.frame_builder {
                        Some(fb) => fb(arena, theme, tex_node),
                        None => tex_node,
                    });
                } else {
                    layers.push(build_empty_view(arena, theme, &self.alt, self.height));
                }
                if let Some(ref b) = self.badge {
                    layers.push(build_corner_pill(arena, theme, b.as_str(), true));
                }
                if self.show_source_badge {
                    let tag = match self.cache_status {
                        Some(st) => format!("{} · {}", self.source.kind_tag(), st.label()),
                        None => self.source.kind_tag().to_string(),
                    };
                    layers.push(build_corner_pill(arena, theme, &tag, false));
                } else if self.zoomable && self.on_click.is_some() {
                    layers.push(build_zoom_badge(arena, theme));
                }
                if self.caption_overlay
                    && let Some(ref cap) = self.caption
                {
                    layers.push(build_caption_scrim(arena, theme, cap.as_str()));
                }
                if let Some(ov) = self.overlay {
                    layers.push(ov);
                }
            }
        }

        let mut frame = div()
            .row()
            .h(self.height)
            .items_center()
            .justify_center()
            .bg(if phase == ImagePhase::Error {
                c.danger.with_alpha(0.06)
            } else {
                s.bg
            })
            .rounded(radius)
            .clip()
            .children(layers);
        frame = if self.full_width {
            frame.w_full()
        } else {
            frame.w(self.width)
        };
        if self.bordered {
            frame = frame.border(
                BORDER_W,
                if phase == ImagePhase::Error {
                    c.danger.with_alpha(0.45)
                } else {
                    s.border
                },
            );
        }
        if phase != ImagePhase::Loading
            && let Some(act) = self.on_click
        {
            let lbl = if self.alt.is_empty() {
                "Image"
            } else {
                self.alt.as_ref()
            };
            frame = frame
                .on_click(Action::from_id(act))
                .accessible(eayui_core::Accessible::new(
                    eayui_core::AccessRole::Image,
                    lbl,
                ));
        }

        let frame_id = frame.build(arena);
        let styled_frame = match self.decoration {
            Some(dec) => decorate_node(arena, frame_id, dec),
            None => frame_id,
        };

        if !self.caption_overlay
            && let Some(cap) = self.caption
        {
            let cap_node = text(arena, cap, c.text_muted, theme.type_scale.caption);
            let mut wrap = div()
                .col()
                .gap(6.0)
                .items_start()
                .children([styled_frame, cap_node]);
            wrap = if self.full_width {
                wrap.w_full()
            } else {
                wrap.w(self.width)
            };
            return wrap.build(arena);
        }

        styled_frame
    }
}
