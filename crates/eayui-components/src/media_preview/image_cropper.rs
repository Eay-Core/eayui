//! Interactive GPU [`ImageCropper`] with rule-of-thirds overlay, darkened mask,
//! corner handles, aspect ratio presets (`Free`, `1:1`, `4:3`, `16:9`, `3:2`),
//! zoom, and 90-degree rotation.

use eayui_core::{
    Action, ActionId, BoxDecoration, DecorationImage, EayTheme, ImageFit, ImageId, NodeId, Rgba,
    UiArena, div, text_mono,
};

use crate::BORDER_W;

/// Aspect-ratio preset for [`ImageCropper`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CropAspect {
    /// Freeform crop matching container bounds.
    Free,
    /// `1:1` square avatar/thumbnail crop.
    #[default]
    Square,
    /// `4:3` standard editorial ratio.
    Ratio4x3,
    /// `16:9` widescreen banner ratio.
    Ratio16x9,
    /// `3:2` photography ratio.
    Ratio3x2,
}

impl CropAspect {
    /// All standard aspect presets in toolbar order.
    pub const ALL: [Self; 5] = [
        Self::Free,
        Self::Square,
        Self::Ratio4x3,
        Self::Ratio16x9,
        Self::Ratio3x2,
    ];

    /// Compact toolbar label (`"Free"`, `"1:1"`, `"4:3"`, `"16:9"`, `"3:2"`).
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Free => "Free",
            Self::Square => "1:1",
            Self::Ratio4x3 => "4:3",
            Self::Ratio16x9 => "16:9",
            Self::Ratio3x2 => "3:2",
        }
    }

    /// Numeric width/height ratio (`None` for freeform).
    #[must_use]
    pub const fn ratio(self) -> Option<f32> {
        match self {
            Self::Free => None,
            Self::Square => Some(1.0),
            Self::Ratio4x3 => Some(4.0 / 3.0),
            Self::Ratio16x9 => Some(16.0 / 9.0),
            Self::Ratio3x2 => Some(1.5),
        }
    }
}

/// Normalized crop selection rectangle (`0.0..=1.0` relative to stage bounds).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CropRect {
    /// Left offset (`0.0..=1.0`).
    pub x: f32,
    /// Top offset (`0.0..=1.0`).
    pub y: f32,
    /// Width fraction (`0.0..=1.0`).
    pub w: f32,
    /// Height fraction (`0.0..=1.0`).
    pub h: f32,
}

/// Computes a clamped [`CropRect`] inside a `stage_w × stage_h` canvas for `aspect`, `zoom`,
/// and normalized pan center `(center_x, center_y)`.
#[must_use]
pub fn compute_crop_rect(
    stage_w: f32,
    stage_h: f32,
    aspect: CropAspect,
    zoom: f32,
    center_x: f32,
    center_y: f32,
) -> CropRect {
    let scale = (0.78 / zoom.clamp(1.0, 2.5)).clamp(0.32, 0.86);
    let (cw, ch) = match aspect.ratio() {
        None => (stage_w * scale, stage_h * scale),
        Some(r) => {
            let max_w = stage_w * scale;
            let max_h = stage_h * scale;
            if max_w / max_h > r {
                (max_h * r, max_h)
            } else {
                (max_w, max_w / r)
            }
        }
    };
    let nw = (cw / stage_w).clamp(0.18, 0.94);
    let nh = (ch / stage_h).clamp(0.18, 0.94);
    let x = (center_x.clamp(0.0, 1.0) - nw * 0.5).clamp(0.03, 0.97 - nw);
    let y = (center_y.clamp(0.0, 1.0) - nh * 0.5).clamp(0.03, 0.97 - nh);
    CropRect { x, y, w: nw, h: nh }
}

/// Per-instance style overrides for [`ImageCropper`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ImageCropperStyle {
    /// Outer border colour.
    pub border: Option<Rgba>,
    /// Crop frame bracket colour.
    pub frame_color: Option<Rgba>,
    /// Outer corner radius.
    pub radius: Option<f32>,
}

/// Resolved visual tokens for [`ImageCropper`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedImageCropperStyle {
    /// Outer border colour.
    pub border: Rgba,
    /// Crop frame border colour.
    pub frame_color: Rgba,
    /// Outer corner radius.
    pub radius: f32,
}

/// Resolves [`ImageCropper`] visual tokens from `theme` and `overrides`.
#[must_use]
pub fn resolve_image_cropper_style(
    theme: &EayTheme,
    overrides: ImageCropperStyle,
) -> ResolvedImageCropperStyle {
    let c = &theme.colors;
    ResolvedImageCropperStyle {
        border: overrides.border.unwrap_or(c.border),
        frame_color: overrides
            .frame_color
            .unwrap_or(Rgba::rgba8(250, 250, 252, 245)),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
    }
}

/// Interactive GPU image cropper with rule-of-thirds grid, presets, zoom, and rotation.
#[derive(Debug, Clone)]
pub struct ImageCropper {
    image: ImageId,
    aspect: CropAspect,
    zoom: f32,
    rotation_deg: u16,
    center_x: f32,
    center_y: f32,
    show_grid: bool,
    width: f32,
    height: f32,
    source_px: (u32, u32),
    on_drag: Option<ActionId>,
    on_aspect_base: Option<ActionId>,
    on_zoom_out: Option<ActionId>,
    on_zoom_in: Option<ActionId>,
    on_rotate: Option<ActionId>,
    on_reset: Option<ActionId>,
    on_apply: Option<ActionId>,
    style: ImageCropperStyle,
}

impl ImageCropper {
    /// Creates a new [`ImageCropper`] for GPU texture `image`.
    #[must_use]
    pub const fn new(image: ImageId) -> Self {
        Self {
            image,
            aspect: CropAspect::Square,
            zoom: 1.0,
            rotation_deg: 0,
            center_x: 0.5,
            center_y: 0.5,
            show_grid: true,
            width: 440.0,
            height: 260.0,
            source_px: (1920, 1080),
            on_drag: None,
            on_aspect_base: None,
            on_zoom_out: None,
            on_zoom_in: None,
            on_rotate: None,
            on_reset: None,
            on_apply: None,
            style: ImageCropperStyle {
                border: None,
                frame_color: None,
                radius: None,
            },
        }
    }

    /// Sets the active [`CropAspect`] preset.
    #[must_use]
    pub const fn aspect(mut self, aspect: CropAspect) -> Self {
        self.aspect = aspect;
        self
    }

    /// Sets crop zoom scale (`1.0..=2.5`).
    #[must_use]
    pub fn zoom(mut self, zoom: f32) -> Self {
        self.zoom = zoom.clamp(1.0, 2.5);
        self
    }

    /// Sets rotation readout in 90-degree increments (`0`, `90`, `180`, `270`).
    #[must_use]
    pub const fn rotation_deg(mut self, deg: u16) -> Self {
        self.rotation_deg = deg % 360;
        self
    }

    /// Sets normalized crop focus center `(cx, cy)` in `0.0..=1.0`.
    #[must_use]
    pub fn center(mut self, cx: f32, cy: f32) -> Self {
        self.center_x = cx.clamp(0.0, 1.0);
        self.center_y = cy.clamp(0.0, 1.0);
        self
    }

    /// Toggles the rule-of-thirds guide gridlines.
    #[must_use]
    pub const fn show_grid(mut self, show: bool) -> Self {
        self.show_grid = show;
        self
    }

    /// Sets logical stage dimensions.
    #[must_use]
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width.max(240.0);
        self.height = height.max(160.0);
        self
    }

    /// Sets source image pixel resolution for live output readout.
    #[must_use]
    pub const fn source_px(mut self, w: u32, h: u32) -> Self {
        self.source_px = (w, h);
        self
    }

    /// Drag action (`ratio_x`, `ratio_y`) moving the crop box across the image.
    #[must_use]
    pub fn on_drag(mut self, action: impl Into<Action>) -> Self {
        self.on_drag = Some(action.into().id());
        self
    }

    /// Base action ID for clicking aspect preset buttons (`base + 0..5`).
    #[must_use]
    pub fn on_aspect<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_aspect_base = Some(eayui_core::indexed(make));
        self
    }

    /// Action fired on Zoom Out.
    #[must_use]
    pub fn on_zoom_out(mut self, action: impl Into<Action>) -> Self {
        self.on_zoom_out = Some(action.into().id());
        self
    }

    /// Action fired on Zoom In.
    #[must_use]
    pub fn on_zoom_in(mut self, action: impl Into<Action>) -> Self {
        self.on_zoom_in = Some(action.into().id());
        self
    }

    /// Action fired on Rotate `90°`.
    #[must_use]
    pub fn on_rotate(mut self, action: impl Into<Action>) -> Self {
        self.on_rotate = Some(action.into().id());
        self
    }

    /// Action fired on Reset.
    #[must_use]
    pub fn on_reset(mut self, action: impl Into<Action>) -> Self {
        self.on_reset = Some(action.into().id());
        self
    }

    /// Action fired on Apply Crop.
    #[must_use]
    pub fn on_apply(mut self, action: impl Into<Action>) -> Self {
        self.on_apply = Some(action.into().id());
        self
    }

    /// Applies per-instance visual overrides.
    #[must_use]
    pub const fn style(mut self, style: ImageCropperStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the GPU [`ImageCropper`] node tree into `arena`.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_image_cropper_style(theme, self.style);
        let c = &theme.colors;
        let w = self.width;
        let h = self.height;
        let rect = compute_crop_rect(w, h, self.aspect, self.zoom, self.center_x, self.center_y);
        let cx = (rect.x * w).round();
        let cy = (rect.y * h).round();
        let cw = (rect.w * w).round();
        let ch = (rect.h * h).round();
        let scrim = Rgba::rgba8(6, 7, 10, 165);

        let bg_img = div()
            .absolute()
            .inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .decoration(
                BoxDecoration::new().image(DecorationImage::new(self.image, ImageFit::Cover)),
            )
            .build(arena);

        // 4 darkened outside mask bars surrounding the active crop window
        let mask_top = div()
            .absolute()
            .inset(Some(0.0), Some(0.0), None, Some(0.0))
            .h(cy)
            .bg(scrim)
            .build(arena);
        let mask_bot = div()
            .absolute()
            .inset(Some(cy + ch), Some(0.0), Some(0.0), Some(0.0))
            .bg(scrim)
            .build(arena);
        let mask_left = div()
            .absolute()
            .inset(Some(cy), None, None, Some(0.0))
            .w(cx)
            .h(ch)
            .bg(scrim)
            .build(arena);
        let mask_right = div()
            .absolute()
            .inset(Some(cy), Some(0.0), None, Some(cx + cw))
            .h(ch)
            .bg(scrim)
            .build(arena);

        // Crop box with rule-of-thirds gridlines & thick corner brackets
        let mut box_kids = Vec::new();
        if self.show_grid {
            let gl = Rgba::rgba8(255, 255, 255, 88);
            for frac in [1.0 / 3.0, 2.0 / 3.0] {
                box_kids.push(
                    div()
                        .absolute()
                        .inset(Some(0.0), None, Some(0.0), Some((cw * frac).round()))
                        .w(1.0)
                        .bg(gl)
                        .build(arena),
                );
                box_kids.push(
                    div()
                        .absolute()
                        .inset(Some((ch * frac).round()), Some(0.0), None, Some(0.0))
                        .h(1.0)
                        .bg(gl)
                        .build(arena),
                );
            }
        }
        // Corner handles
        for (top, right, bot, left) in [
            (Some(-1.0), None, None, Some(-1.0)),
            (Some(-1.0), Some(-1.0), None, None),
            (None, None, Some(-1.0), Some(-1.0)),
            (None, Some(-1.0), Some(-1.0), None),
        ] {
            box_kids.push(
                div()
                    .absolute()
                    .inset(top, right, bot, left)
                    .w(12.0)
                    .h(12.0)
                    .border(2.5, s.frame_color)
                    .build(arena),
            );
        }
        let crop_box = div()
            .absolute()
            .inset(Some(cy), None, None, Some(cx))
            .w(cw)
            .h(ch)
            .border(1.5, s.frame_color)
            .children(box_kids)
            .build(arena);

        let mut stage = div()
            .w(w)
            .h(h)
            .clip()
            .children([bg_img, mask_top, mask_bot, mask_left, mask_right, crop_box]);
        if let Some(act) = self.on_drag {
            stage = stage
                .on_drag(Action::from_id(act))
                .accessible(eayui_core::Accessible::new(
                    eayui_core::AccessRole::Region,
                    "Crop area",
                ));
        }

        // Toolbar controls
        let pill = |arena: &mut UiArena,
                    lbl: String,
                    a11y_lbl: &str,
                    active: bool,
                    act: Option<ActionId>| {
            let mut b = div()
                .px(7.0)
                .py(3.0)
                .rounded(theme.radius.sm)
                .bg(if active { c.accent } else { c.elevated })
                .border(BORDER_W, c.border)
                .accessible(
                    eayui_core::Accessible::new(eayui_core::AccessRole::Button, a11y_lbl)
                        .selected(active),
                )
                .child(text_mono(
                    arena,
                    lbl,
                    if active {
                        c.on_accent
                    } else {
                        c.text_secondary
                    },
                    10.0,
                ));
            if let Some(a) = act {
                b = b.on_click(Action::from_id(a)).hover_bg(if active {
                    c.accent_hover
                } else {
                    c.hover
                });
            }
            b.build(arena)
        };

        let aspect_pills: Vec<NodeId> = CropAspect::ALL
            .into_iter()
            .enumerate()
            .map(|(i, a)| {
                pill(
                    arena,
                    a.label().to_string(),
                    a.label(),
                    self.aspect == a,
                    self.on_aspect_base.map(|b| b + i as u64),
                )
            })
            .collect();

        let out_w = (self.source_px.0 as f32 * rect.w).round() as u32;
        let out_h = (self.source_px.1 as f32 * rect.h).round() as u32;
        let right_tools = div()
            .row()
            .items_center()
            .gap(4.0)
            .children([
                pill(arena, "-".to_string(), "Zoom out", false, self.on_zoom_out),
                text_mono(arena, format!("{:.1}x", self.zoom), c.text_muted, 10.0),
                pill(arena, "+".to_string(), "Zoom in", false, self.on_zoom_in),
                pill(
                    arena,
                    format!("{}°", self.rotation_deg),
                    "Rotate 90 degrees",
                    self.rotation_deg != 0,
                    self.on_rotate,
                ),
                pill(
                    arena,
                    "Reset".to_string(),
                    "Reset crop",
                    false,
                    self.on_reset,
                ),
            ])
            .build(arena);

        let controls = div()
            .row()
            .wrap()
            .w(w)
            .items_center()
            .justify_between()
            .gap(6.0)
            .px(10.0)
            .py(8.0)
            .bg(c.surface)
            .border_top(BORDER_W, s.border)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(4.0)
                    .children(aspect_pills)
                    .build(arena),
                right_tools,
            ])
            .build(arena);

        let mut footer_kids = vec![text_mono(
            arena,
            format!(
                "Crop: {out_w} x {out_h} px · {} · Rot {}° (drag to reposition)",
                self.aspect.label(),
                self.rotation_deg
            ),
            c.text_muted,
            10.0,
        )];
        if let Some(act) = self.on_apply {
            footer_kids.push(pill(
                arena,
                "Apply Crop".to_string(),
                "Apply Crop",
                true,
                Some(act),
            ));
        }
        let footer = div()
            .row()
            .w(w)
            .items_center()
            .justify_between()
            .px(10.0)
            .py(6.0)
            .bg(c.surface)
            .border_top(BORDER_W, s.border)
            .children(footer_kids)
            .build(arena);

        div()
            .col()
            .w(w)
            .clip()
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .accessible(eayui_core::Accessible::new(
                eayui_core::AccessRole::Region,
                "Image cropper",
            ))
            .children([stage.build(arena), controls, footer])
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crop_rect_keeps_aspect_and_stays_in_frame() {
        let (w, h) = (400.0, 300.0);
        for aspect in CropAspect::ALL {
            for (cx, cy) in [(0.5, 0.5), (0.0, 0.0), (1.0, 1.0)] {
                let r = compute_crop_rect(w, h, aspect, 1.0, cx, cy);
                assert!(r.x >= 0.03 - 1e-6 && r.y >= 0.03 - 1e-6, "{aspect:?} {r:?}");
                assert!(
                    r.x + r.w <= 0.97 + 1e-6 && r.y + r.h <= 0.97 + 1e-6,
                    "{aspect:?} {r:?}"
                );
                if let Some(ratio) = aspect.ratio() {
                    assert!(
                        ((r.w * w) / (r.h * h) - ratio).abs() < 1e-3,
                        "{aspect:?} {r:?}"
                    );
                }
            }
        }
        let centered = compute_crop_rect(w, h, CropAspect::Free, 1.0, 0.5, 0.5);
        assert!((centered.x + centered.w * 0.5 - 0.5).abs() < 1e-6);
        let zoomed = compute_crop_rect(w, h, CropAspect::Free, 2.5, 0.5, 0.5);
        assert!(zoomed.w < centered.w);
    }
}
