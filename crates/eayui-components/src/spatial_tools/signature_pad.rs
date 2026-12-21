use crate::BORDER_W;
use eayui_core::{
    Action, ActionId, CursorStyle, EayTheme, GpuShape, NodeId, Rgba, UiArena, div, text,
    text_medium, text_mono,
};

/// A single freehand ink stroke composed of normalized `(0.0..=1.0)` points.
#[derive(Debug, Clone)]
pub struct SignatureStroke {
    /// Ordered normalized `(x, y)` stroke vertices inside the pad bounds.
    pub points: Vec<(f32, f32)>,
    /// Index into the ink colour palette (`0 = text/ink, 1 = blue, 2 = emerald, 3 = crimson`).
    pub color_idx: usize,
    /// Stroke thickness in logical pixels.
    pub width: f32,
}

/// Visual overrides for [`SignaturePad`].
#[derive(Debug, Clone, Copy, Default)]
pub struct SignaturePadStyle {
    /// Canvas background override.
    pub canvas_bg: Option<Rgba>,
    /// Border colour override.
    pub border: Option<Rgba>,
    /// Corner radius override.
    pub radius: Option<f32>,
}

/// Resolved visual tokens for [`SignaturePad`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedSignaturePadStyle {
    /// Canvas background.
    pub canvas_bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Corner radius.
    pub radius: f32,
}

/// Resolves theme tokens for [`SignaturePad`].
#[must_use]
pub fn resolve_signature_pad_style(
    theme: &EayTheme,
    style: SignaturePadStyle,
) -> ResolvedSignaturePadStyle {
    ResolvedSignaturePadStyle {
        canvas_bg: style.canvas_bg.unwrap_or(theme.colors.canvas),
        border: style.border.unwrap_or(theme.colors.border),
        radius: style.radius.unwrap_or(theme.radius.lg),
    }
}

/// Generates a crisp sample vector signature for demo / preview initialization.
#[must_use]
pub fn sample_signature_strokes() -> Vec<SignatureStroke> {
    vec![
        SignatureStroke {
            color_idx: 0,
            width: 2.6,
            points: vec![
                (0.14, 0.64),
                (0.18, 0.36),
                (0.22, 0.28),
                (0.24, 0.54),
                (0.27, 0.62),
                (0.32, 0.44),
                (0.36, 0.42),
                (0.38, 0.58),
                (0.43, 0.56),
                (0.48, 0.34),
                (0.51, 0.58),
                (0.56, 0.48),
                (0.62, 0.56),
                (0.68, 0.46),
                (0.75, 0.52),
                (0.82, 0.48),
            ],
        },
        SignatureStroke {
            color_idx: 1,
            width: 2.0,
            points: vec![(0.20, 0.72), (0.42, 0.69), (0.64, 0.68), (0.84, 0.70)],
        },
    ]
}

/// Interactive GPU freehand vector drawing and signature capture pad.
pub struct SignaturePad<'a> {
    strokes: &'a [SignatureStroke],
    width: f32,
    height: f32,
    active_color: usize,
    active_width: f32,
    on_draw_drag: Option<ActionId>,
    on_color_base: Option<ActionId>,
    on_width_base: Option<ActionId>,
    on_undo: Option<ActionId>,
    on_clear: Option<ActionId>,
    on_sample: Option<ActionId>,
    style: SignaturePadStyle,
}

impl<'a> SignaturePad<'a> {
    /// Creates a new [`SignaturePad`] rendering `strokes`.
    pub fn new(strokes: &'a [SignatureStroke]) -> Self {
        Self {
            strokes,
            width: 560.0,
            height: 210.0,
            active_color: 0,
            active_width: 2.5,
            on_draw_drag: None,
            on_color_base: None,
            on_width_base: None,
            on_undo: None,
            on_clear: None,
            on_sample: None,
            style: SignaturePadStyle::default(),
        }
    }

    /// Sets pad dimensions in logical pixels.
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width.max(260.0);
        self.height = height.max(140.0);
        self
    }

    /// Sets the active ink colour swatch index (`0..4`).
    pub fn active_color(mut self, idx: usize) -> Self {
        self.active_color = idx.min(3);
        self
    }

    /// Sets the active stroke width in logical pixels.
    pub fn active_width(mut self, width: f32) -> Self {
        self.active_width = width.clamp(1.2, 6.0);
        self
    }

    /// Attaches the drag [`ActionId`] fired while drawing on the canvas.
    pub fn on_draw_drag(mut self, action: impl Into<Action>) -> Self {
        self.on_draw_drag = Some(action.into().id());
        self
    }

    /// Attaches base [`ActionId`] for ink colour swatches (`base + 0..4`).
    pub fn on_color<M: eayui_core::Message>(mut self, make: impl Fn(usize) -> M + 'static) -> Self {
        self.on_color_base = Some(eayui_core::indexed(make));
        self
    }

    /// Attaches base [`ActionId`] for stroke width presets (`base + 0..3`).
    pub fn on_width<M: eayui_core::Message>(mut self, make: impl Fn(usize) -> M + 'static) -> Self {
        self.on_width_base = Some(eayui_core::indexed(make));
        self
    }

    /// Attaches undo, clear, and sample actions.
    pub fn on_actions(
        mut self,
        undo: impl Into<Action>,
        clear: impl Into<Action>,
        sample: impl Into<Action>,
    ) -> Self {
        self.on_undo = Some(undo.into().id());
        self.on_clear = Some(clear.into().id());
        self.on_sample = Some(sample.into().id());
        self
    }

    /// Applies style overrides.
    pub fn style(mut self, style: SignaturePadStyle) -> Self {
        self.style = style;
        self
    }

    /// Builds the signature pad widget into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let s = resolve_signature_pad_style(theme, self.style);
        let palette = [
            c.text,
            Rgba::rgba8(59, 130, 246, 255),
            Rgba::rgba8(16, 185, 129, 255),
            Rgba::rgba8(239, 68, 68, 255),
        ];

        // Toolbar
        let palette_names = ["Ink", "Blue", "Emerald", "Crimson"];
        let mut swatches = Vec::new();
        for (idx, col) in palette.iter().enumerate() {
            let sel = idx == self.active_color;
            let mut dot = div()
                .w(18.0)
                .h(18.0)
                .rounded(theme.radius.full)
                .bg(*col)
                .border(
                    if sel { 2.0 } else { BORDER_W },
                    if sel { c.accent } else { c.border },
                )
                .accessible(
                    eayui_core::Accessible::new(
                        eayui_core::AccessRole::Button,
                        format!("{} ink", palette_names[idx]),
                    )
                    .selected(sel),
                );
            if let Some(base) = self.on_color_base {
                dot = dot.on_click(Action::from_id(base + idx as ActionId));
            }
            swatches.push(dot.build(arena));
        }

        let mut width_btns = Vec::new();
        for (idx, (lbl, wv)) in [("Fine", 1.8_f32), ("Med", 2.8), ("Bold", 4.4)]
            .iter()
            .enumerate()
        {
            let sel = (self.active_width - *wv).abs() < 0.5;
            let mut b = div()
                .px(7.0)
                .py(3.0)
                .rounded(theme.radius.sm)
                .bg(if sel {
                    c.accent.with_alpha(0.16)
                } else {
                    c.canvas
                })
                .hover_bg(c.hover)
                .border(BORDER_W, if sel { c.accent } else { c.border })
                .accessible(
                    eayui_core::Accessible::new(
                        eayui_core::AccessRole::Button,
                        format!("{lbl} stroke"),
                    )
                    .selected(sel),
                )
                .child(text_medium(
                    arena,
                    *lbl,
                    if sel { c.accent } else { c.text_muted },
                    10.5,
                ));
            if let Some(base) = self.on_width_base {
                b = b.on_click(Action::from_id(base + idx as ActionId));
            }
            width_btns.push(b.build(arena));
        }

        let mk_btn = |arena: &mut UiArena, label: &str, act: Option<ActionId>| {
            let mut b = div()
                .px(8.0)
                .py(4.0)
                .rounded(theme.radius.sm)
                .bg(c.canvas)
                .hover_bg(c.hover)
                .border(BORDER_W, c.border)
                .accessible(eayui_core::Accessible::new(
                    eayui_core::AccessRole::Button,
                    label,
                ))
                .child(text_medium(arena, label, c.text, 10.5));
            if let Some(a) = act {
                b = b.on_click(Action::from_id(a));
            }
            b.build(arena)
        };
        let mut right_acts = Vec::new();
        if self.on_sample.is_some() {
            right_acts.push(mk_btn(arena, "Sample", self.on_sample));
        }
        if self.on_undo.is_some() {
            right_acts.push(mk_btn(arena, "Undo", self.on_undo));
        }
        if self.on_clear.is_some() {
            right_acts.push(mk_btn(arena, "Clear", self.on_clear));
        }

        let toolbar = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(12.0)
            .py(8.0)
            .bg(c.surface)
            .border(BORDER_W, s.border)
            .child(
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children(swatches)
                    .child(div().w(1.0).h(14.0).bg(c.border).build(arena))
                    .children(width_btns)
                    .build(arena),
            )
            .child(
                div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .children(right_acts)
                    .build(arena),
            )
            .build(arena);

        // Drawing canvas
        let mut layers = Vec::new();
        let baseline_y = (self.height * 0.78).round();
        layers.push(
            div()
                .absolute()
                .inset(Some(baseline_y), Some(24.0), None, Some(24.0))
                .h(2.0)
                .bg(c.border.with_alpha(0.65))
                .gpu_shape(GpuShape::Line {
                    p0: [0.0, 0.5],
                    p1: [1.0, 0.5],
                    thickness: 1.0,
                    dash: 6.0,
                })
                .build(arena),
        );
        layers.push(
            div()
                .absolute()
                .inset(Some(baseline_y + 6.0), None, None, Some(24.0))
                .child(text_mono(arena, "X", c.text_muted.with_alpha(0.6), 11.0))
                .build(arena),
        );

        let mut total_pts = 0usize;
        if self.strokes.is_empty() {
            layers.push(
                div()
                    .absolute()
                    .inset(Some(self.height * 0.38), Some(0.0), None, Some(0.0))
                    .row()
                    .justify_center()
                    .child(text(
                        arena,
                        "Click & drag to sign with GPU vector ink",
                        c.text_muted.with_alpha(0.75),
                        12.5,
                    ))
                    .build(arena),
            );
        } else {
            for stroke in self.strokes {
                total_pts += stroke.points.len();
                let col = palette[stroke.color_idx % palette.len()];
                if stroke.points.len() == 1 {
                    let (nx, ny) = stroke.points[0];
                    let px = nx * self.width;
                    let py = ny * self.height;
                    let r = stroke.width.max(2.0);
                    layers.push(
                        div()
                            .absolute()
                            .inset(Some(py - r * 0.5), None, None, Some(px - r * 0.5))
                            .w(r)
                            .h(r)
                            .rounded(theme.radius.full)
                            .bg(col)
                            .build(arena),
                    );
                }
                for pair in stroke.points.windows(2) {
                    let ax = pair[0].0 * self.width;
                    let ay = pair[0].1 * self.height;
                    let bx = pair[1].0 * self.width;
                    let by = pair[1].1 * self.height;
                    let pad = stroke.width + 2.0;
                    let min_x = ax.min(bx) - pad;
                    let min_y = ay.min(by) - pad;
                    let w = (ax.max(bx) + pad - min_x).max(4.0);
                    let h = (ay.max(by) + pad - min_y).max(4.0);
                    layers.push(
                        div()
                            .absolute()
                            .inset(Some(min_y), None, None, Some(min_x))
                            .w(w)
                            .h(h)
                            .bg(col)
                            .gpu_shape(GpuShape::Line {
                                p0: [(ax - min_x) / w, (ay - min_y) / h],
                                p1: [(bx - min_x) / w, (by - min_y) / h],
                                thickness: stroke.width,
                                dash: 0.0,
                            })
                            .build(arena),
                    );
                }
            }
        }

        let mut canvas = div()
            .w(self.width)
            .h(self.height)
            .clip()
            .bg(s.canvas_bg)
            .cursor(CursorStyle::Crosshair)
            .children(layers);
        if let Some(drag) = self.on_draw_drag {
            canvas = canvas
                .on_drag(Action::from_id(drag))
                .accessible(eayui_core::Accessible::new(
                    eayui_core::AccessRole::Region,
                    "Signature canvas",
                ));
        }

        let footer = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(12.0)
            .py(6.0)
            .bg(c.surface)
            .border(BORDER_W, s.border)
            .child(text_mono(
                arena,
                format!(
                    "{} strokes · {} vector points",
                    self.strokes.len(),
                    total_pts
                ),
                c.text_muted,
                10.5,
            ))
            .child(text_mono(
                arena,
                if self.strokes.is_empty() {
                    "Unsigned"
                } else {
                    "Signed ✓"
                },
                if self.strokes.is_empty() {
                    c.text_muted
                } else {
                    c.success
                },
                10.5,
            ))
            .build(arena);

        div()
            .col()
            .w(self.width)
            .clip()
            .rounded(s.radius)
            .border(BORDER_W, s.border)
            .bg(s.canvas_bg)
            .child(toolbar)
            .child(canvas.build(arena))
            .child(footer)
            .accessible(eayui_core::Accessible::new(
                eayui_core::AccessRole::Region,
                "Signature pad",
            ))
            .build(arena)
    }
}
