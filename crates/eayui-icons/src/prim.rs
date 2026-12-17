//! High-craft GPU SDF rounded-line, arc, Bézier curve, triangle, and rounded-box icon primitives.
//!
//! Supports both normalized `0.0..=1.0` coordinates and exact Lucide `24×24` grid
//! helpers (`l24`, `p24`, `c24`, `r24`, `a24`, `bez24`, etc.) rendered via anti-aliased
//! `GpuShape::Line` capsules, `GpuShape::Arc` rounded-cap arcs, `GpuShape::Triangle`, and SDF boxes.

use std::f32::consts::PI;

use eayui_core::{BorderRadius, DivBuilder, EayTheme, GpuShape, NodeId, Rgba, UiArena, div};

use super::IconStyle;
use super::paint::IconPaint;

/// Drawing context passed into each glyph builder.
pub(crate) struct Ctx<'a> {
    pub arena: &'a mut UiArena,
    pub theme: &'a EayTheme,
    pub s: f32,
    pub stroke: f32,
    pub fg: Rgba,
    pub paint: IconPaint,
    pub style: IconStyle,
    pub duotone_fill_pass: bool,
    pub noop: Option<NodeId>,
}

impl<'a> Ctx<'a> {
    pub(crate) fn new(
        arena: &'a mut UiArena,
        theme: &'a EayTheme,
        s: f32,
        stroke: f32,
        paint: IconPaint,
        style: IconStyle,
        duotone_fill_pass: bool,
    ) -> Self {
        Self {
            arena,
            theme,
            s,
            stroke,
            fg: paint.fg,
            paint,
            style,
            duotone_fill_pass,
            noop: None,
        }
    }

    #[inline]
    fn noop_node(&mut self) -> NodeId {
        if let Some(id) = self.noop {
            return id;
        }
        let id = div().w(0.0).h(0.0).build(self.arena);
        self.noop = Some(id);
        id
    }

    #[inline]
    fn is_cut(&self, col: Rgba) -> bool {
        let c = self.cut();
        (col.r - c.r).abs() < 1e-4
            && (col.g - c.g).abs() < 1e-4
            && (col.b - c.b).abs() < 1e-4
            && (col.a - c.a).abs() < 1e-4
    }

    /// Returns `true` when rendering solid fills (`Fill` mode or the translucent Duotone back pass).
    #[inline]
    pub(crate) fn filled(&self) -> bool {
        self.style == IconStyle::Fill || self.duotone_fill_pass
    }

    /// Surface cutout color for interior markings on filled icons.
    #[inline]
    pub(crate) fn cut(&self) -> Rgba {
        self.theme.colors.surface
    }

    /// Interior detail ink: cutout in Fill, secondary accent (if set) or primary in Outline/Duotone.
    #[inline]
    pub(crate) fn ink(&self) -> Rgba {
        if self.style == IconStyle::Fill {
            self.cut()
        } else {
            self.paint.secondary.unwrap_or(self.fg)
        }
    }

    /// Slightly heavier stroke used for stroke-only glyphs in Fill mode.
    #[inline]
    pub(crate) fn stroke_for_mode(&self) -> f32 {
        if self.style == IconStyle::Fill {
            (self.stroke * 1.24).min(self.s * 0.16)
        } else {
            self.stroke
        }
    }

    /// Soft small corner radius in normalized units.
    #[inline]
    pub(crate) fn r_sm(&self) -> f32 {
        (0.11_f32).max(1.8 / self.s)
    }

    /// Soft medium corner radius in normalized units.
    #[inline]
    pub(crate) fn r_md(&self) -> f32 {
        (0.15_f32).max(2.5 / self.s)
    }

    /// Applies solid or projected icon-wide gradient paint onto a primitive [`DivBuilder`].
    #[allow(clippy::too_many_arguments)]
    fn paint_prim(
        &self,
        b: DivBuilder,
        px_x: f32,
        px_y: f32,
        px_w: f32,
        px_h: f32,
        col: Rgba,
    ) -> DivBuilder {
        let inv = 1.0 / self.s.max(1.0);
        let (bx, by, bw, bh) = (px_x * inv, px_y * inv, px_w * inv, px_h * inv);
        if self.duotone_fill_pass {
            let use_grad = self.paint.gradient.is_some() && self.paint.secondary.is_none();
            let fallback = self.paint.secondary.unwrap_or(self.fg);
            self.paint.apply_paint(
                b,
                bx,
                by,
                bw,
                bh,
                fallback,
                use_grad,
                self.paint.secondary_opacity,
            )
        } else {
            let use_grad = self.paint.gradient.is_some() && self.paint.is_primary_ink(col);
            self.paint
                .apply_paint(b, bx, by, bw, bh, col, use_grad, 1.0)
        }
    }

    // ---- Normalized 0..1 Primitives ----

    pub(crate) fn seg(&mut self, a: (f32, f32), b: (f32, f32)) -> NodeId {
        if self.duotone_fill_pass {
            return self.noop_node();
        }
        let t = self.stroke_for_mode();
        self.line_px(
            (a.0 * self.s, a.1 * self.s),
            (b.0 * self.s, b.1 * self.s),
            t,
            self.fg,
        )
    }

    pub(crate) fn seg_w(&mut self, a: (f32, f32), b: (f32, f32), mult: f32) -> NodeId {
        if self.duotone_fill_pass {
            return self.noop_node();
        }
        let t = (self.stroke * mult).max(1.0);
        self.line_px(
            (a.0 * self.s, a.1 * self.s),
            (b.0 * self.s, b.1 * self.s),
            t,
            self.fg,
        )
    }

    pub(crate) fn seg_col(&mut self, a: (f32, f32), b: (f32, f32), mult: f32, col: Rgba) -> NodeId {
        if self.duotone_fill_pass {
            return self.noop_node();
        }
        let t = (self.stroke * mult).max(1.0);
        self.line_px(
            (a.0 * self.s, a.1 * self.s),
            (b.0 * self.s, b.1 * self.s),
            t,
            col,
        )
    }

    pub(crate) fn detail_seg(&mut self, a: (f32, f32), b: (f32, f32)) -> NodeId {
        if self.duotone_fill_pass {
            return self.noop_node();
        }
        let col = self.ink();
        self.seg_col(a, b, 0.96, col)
    }

    pub(crate) fn poly(&mut self, parts: &mut Vec<NodeId>, pts: &[(f32, f32)], closed: bool) {
        if self.duotone_fill_pass || pts.len() < 2 {
            return;
        }
        for w in pts.windows(2) {
            parts.push(self.seg(w[0], w[1]));
        }
        if closed && pts.len() >= 3 {
            parts.push(self.seg(pts[pts.len() - 1], pts[0]));
        }
    }

    pub(crate) fn poly_col(
        &mut self,
        parts: &mut Vec<NodeId>,
        pts: &[(f32, f32)],
        closed: bool,
        mult: f32,
        col: Rgba,
    ) {
        if self.duotone_fill_pass || pts.len() < 2 {
            return;
        }
        for w in pts.windows(2) {
            parts.push(self.seg_col(w[0], w[1], mult, col));
        }
        if closed && pts.len() >= 3 {
            parts.push(self.seg_col(pts[pts.len() - 1], pts[0], mult, col));
        }
    }

    pub(crate) fn arc(
        &mut self,
        cx: f32,
        cy: f32,
        r: f32,
        start_deg: f32,
        sweep_deg: f32,
    ) -> NodeId {
        if self.duotone_fill_pass {
            return self.noop_node();
        }
        let t = self.stroke_for_mode();
        self.arc_styled(cx, cy, r, start_deg, sweep_deg, t, self.fg)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn arc_styled(
        &mut self,
        cx: f32,
        cy: f32,
        r: f32,
        start_deg: f32,
        sweep_deg: f32,
        thickness: f32,
        color: Rgba,
    ) -> NodeId {
        if self.duotone_fill_pass {
            return self.noop_node();
        }
        let r_px = (r * self.s).max(1.5);
        let half_t = (thickness * 0.5).max(0.5);
        let outer = r_px + half_t;
        let inner = (r_px - half_t).max(0.35);
        let inner_ratio = (inner / outer).clamp(0.06, 0.96);
        let box_r = outer + 0.8;
        let size = box_r * 2.0;
        let (px_x, px_y) = (cx * self.s - box_r, cy * self.s - box_r);
        let b = div()
            .absolute()
            .inset(Some(px_y), None, None, Some(px_x))
            .w(size)
            .h(size)
            .gpu_shape(GpuShape::Arc {
                inner_ratio,
                start_rad: start_deg * (PI / 180.0),
                sweep_rad: sweep_deg.clamp(1.0, 360.0) * (PI / 180.0),
                gap_px: 0.0,
                rounded_caps: true,
            });
        self.paint_prim(b, px_x, px_y, size, size, color)
            .build(self.arena)
    }

    pub(crate) fn wedge(
        &mut self,
        cx: f32,
        cy: f32,
        r: f32,
        start_deg: f32,
        sweep_deg: f32,
        color: Rgba,
    ) -> NodeId {
        if self.duotone_fill_pass && self.is_cut(color) {
            return self.noop_node();
        }
        let r_px = (r * self.s).max(1.5);
        let box_r = r_px + 0.8;
        let size = box_r * 2.0;
        let (px_x, px_y) = (cx * self.s - box_r, cy * self.s - box_r);
        let b = div()
            .absolute()
            .inset(Some(px_y), None, None, Some(px_x))
            .w(size)
            .h(size)
            .gpu_shape(GpuShape::Arc {
                inner_ratio: 0.0,
                start_rad: start_deg * (PI / 180.0),
                sweep_rad: sweep_deg.clamp(1.0, 360.0) * (PI / 180.0),
                gap_px: 0.0,
                rounded_caps: false,
            });
        self.paint_prim(b, px_x, px_y, size, size, color)
            .build(self.arena)
    }

    pub(crate) fn tri(&mut self, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32)) -> NodeId {
        self.tri_col(p0, p1, p2, self.fg)
    }

    pub(crate) fn tri_col(
        &mut self,
        p0: (f32, f32),
        p1: (f32, f32),
        p2: (f32, f32),
        color: Rgba,
    ) -> NodeId {
        if self.duotone_fill_pass && self.is_cut(color) {
            return self.noop_node();
        }
        let s = self.s;
        let (ax, ay, bx, by, cx, cy) = (p0.0 * s, p0.1 * s, p1.0 * s, p1.1 * s, p2.0 * s, p2.1 * s);
        let pad = 1.5;
        let min_x = ax.min(bx).min(cx) - pad;
        let min_y = ay.min(by).min(cy) - pad;
        let w = (ax.max(bx).max(cx) + pad - min_x).max(3.0);
        let h = (ay.max(by).max(cy) + pad - min_y).max(3.0);
        let b = div()
            .absolute()
            .inset(Some(min_y), None, None, Some(min_x))
            .w(w)
            .h(h)
            .gpu_shape(GpuShape::Triangle {
                p0: [(ax - min_x) / w, (ay - min_y) / h],
                p1: [(bx - min_x) / w, (by - min_y) / h],
                p2: [(cx - min_x) / w, (cy - min_y) / h],
            });
        self.paint_prim(b, min_x, min_y, w, h, color)
            .build(self.arena)
    }

    pub(crate) fn dot(&mut self, cx: f32, cy: f32, r: f32) -> NodeId {
        self.dot_col(cx, cy, r, self.fg)
    }

    pub(crate) fn detail_dot(&mut self, cx: f32, cy: f32, r: f32) -> NodeId {
        if self.duotone_fill_pass {
            return self.noop_node();
        }
        let col = self.ink();
        self.dot_col(cx, cy, r, col)
    }

    pub(crate) fn dot_col(&mut self, cx: f32, cy: f32, r: f32, color: Rgba) -> NodeId {
        if self.duotone_fill_pass && self.is_cut(color) {
            return self.noop_node();
        }
        let d = (r * 2.0 * self.s).max(1.5);
        let half = d * 0.5;
        let (px_x, px_y) = (cx * self.s - half, cy * self.s - half);
        let b = div()
            .absolute()
            .inset(Some(px_y), None, None, Some(px_x))
            .w(d)
            .h(d)
            .rounded(half);
        self.paint_prim(b, px_x, px_y, d, d, color)
            .build(self.arena)
    }

    pub(crate) fn circle(&mut self, cx: f32, cy: f32, r: f32) -> NodeId {
        if self.duotone_fill_pass {
            self.dot(cx, cy, r)
        } else if self.style == IconStyle::Fill {
            let ext = r + (self.stroke * 0.45 / self.s);
            self.dot(cx, cy, ext)
        } else {
            self.arc_styled(cx, cy, r, 0.0, 360.0, self.stroke, self.fg)
        }
    }

    pub(crate) fn ring(&mut self, cx: f32, cy: f32, r: f32) -> NodeId {
        if self.duotone_fill_pass {
            return self.noop_node();
        }
        self.arc_styled(cx, cy, r, 0.0, 360.0, self.stroke, self.fg)
    }

    fn emit_rbox(&mut self, x: f32, y: f32, w: f32, h: f32, br: BorderRadius) -> NodeId {
        let s = self.s;
        let (px_x, px_y, px_w, px_h) = (x * s, y * s, (w * s).max(1.5), (h * s).max(1.5));
        let b = div()
            .absolute()
            .inset(Some(px_y), None, None, Some(px_x))
            .w(px_w)
            .h(px_h)
            .rounded_corners(br);
        if self.filled() {
            self.paint_prim(b, px_x, px_y, px_w, px_h, self.fg)
                .build(self.arena)
        } else if self.paint.gradient.is_some() {
            let b = b.gpu_shape(GpuShape::RoundedStroke {
                stroke: self.stroke,
            });
            self.paint_prim(b, px_x, px_y, px_w, px_h, self.fg)
                .build(self.arena)
        } else {
            b.border(self.stroke, self.fg).build(self.arena)
        }
    }

    pub(crate) fn rbox(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32) -> NodeId {
        let s = self.s;
        let radius = (r * s).min(w * s * 0.5).min(h * s * 0.5);
        self.emit_rbox(x, y, w, h, BorderRadius::all(radius))
    }

    pub(crate) fn rbox_corners(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radii: [f32; 4],
    ) -> NodeId {
        let s = self.s;
        let max_r = (w * s * 0.5).min(h * s * 0.5);
        let br = BorderRadius::only(
            (radii[0] * s).min(max_r),
            (radii[1] * s).min(max_r),
            (radii[2] * s).min(max_r),
            (radii[3] * s).min(max_r),
        );
        self.emit_rbox(x, y, w, h, br)
    }

    pub(crate) fn rect_fill(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        color: Rgba,
    ) -> NodeId {
        if self.duotone_fill_pass && self.is_cut(color) {
            return self.noop_node();
        }
        let s = self.s;
        let (px_x, px_y, px_w, px_h) = (x * s, y * s, (w * s).max(1.0), (h * s).max(1.0));
        let radius = (r * s).min(w * s * 0.5).min(h * s * 0.5);
        let b = div()
            .absolute()
            .inset(Some(px_y), None, None, Some(px_x))
            .w(px_w)
            .h(px_h)
            .rounded(radius);
        self.paint_prim(b, px_x, px_y, px_w, px_h, color)
            .build(self.arena)
    }

    pub(crate) fn rbox_opaque(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32) -> NodeId {
        if self.duotone_fill_pass {
            return self.noop_node();
        }
        let s = self.s;
        let (px_x, px_y, px_w, px_h) = (x * s, y * s, (w * s).max(1.5), (h * s).max(1.5));
        let radius = (r * s).min(w * s * 0.5).min(h * s * 0.5);
        let base = div()
            .absolute()
            .inset(Some(px_y), None, None, Some(px_x))
            .w(px_w)
            .h(px_h)
            .rounded(radius);
        if self.style == IconStyle::Fill {
            self.paint_prim(base, px_x, px_y, px_w, px_h, self.fg)
                .border(self.stroke * 0.6, self.cut())
                .build(self.arena)
        } else {
            let bg = if self.style == IconStyle::Duotone {
                self.paint.opaque_duotone_bg(self.cut())
            } else {
                self.cut()
            };
            if self.paint.gradient.is_some() {
                let stroke_child = self
                    .paint_prim(
                        div()
                            .absolute()
                            .inset(Some(0.0), None, None, Some(0.0))
                            .w(px_w)
                            .h(px_h)
                            .rounded(radius)
                            .gpu_shape(GpuShape::RoundedStroke {
                                stroke: self.stroke,
                            }),
                        px_x,
                        px_y,
                        px_w,
                        px_h,
                        self.fg,
                    )
                    .build(self.arena);
                base.bg(bg).child(stroke_child).build(self.arena)
            } else {
                base.bg(bg).border(self.stroke, self.fg).build(self.arena)
            }
        }
    }

    fn line_px(&mut self, a: (f32, f32), b: (f32, f32), thickness: f32, color: Rgba) -> NodeId {
        let pad = thickness + 1.5;
        let min_x = a.0.min(b.0) - pad;
        let min_y = a.1.min(b.1) - pad;
        let qw = (a.0.max(b.0) + pad - min_x).max(3.0);
        let qh = (a.1.max(b.1) + pad - min_y).max(3.0);
        let node = div()
            .absolute()
            .inset(Some(min_y), None, None, Some(min_x))
            .w(qw)
            .h(qh)
            .gpu_shape(GpuShape::Line {
                p0: [(a.0 - min_x) / qw, (a.1 - min_y) / qh],
                p1: [(b.0 - min_x) / qw, (b.1 - min_y) / qh],
                thickness,
                dash: 0.0,
            });
        self.paint_prim(node, min_x, min_y, qw, qh, color)
            .build(self.arena)
    }
}

#[path = "prim_helpers.rs"]
mod prim_helpers;
pub(crate) use prim_helpers::*;
