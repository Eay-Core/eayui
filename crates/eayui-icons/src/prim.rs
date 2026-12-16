//! High-craft GPU SDF rounded-line, arc, Bézier curve, triangle, and rounded-box icon primitives.
//!
//! Supports both normalized `0.0..=1.0` coordinates and exact Lucide `24×24` grid
//! helpers (`l24`, `p24`, `c24`, `r24`, `a24`, `bez24`, etc.) rendered via anti-aliased
//! `GpuShape::Line` capsules, `GpuShape::Arc` rounded-cap arcs, `GpuShape::Triangle`, and SDF boxes.

use std::f32::consts::PI;

use eayui_core::{BorderRadius, EayTheme, GpuShape, NodeId, Rgba, UiArena, div};

use super::IconStyle;

/// Drawing context passed into each glyph builder.
pub(crate) struct Ctx<'a> {
    pub arena: &'a mut UiArena,
    pub theme: &'a EayTheme,
    pub s: f32,
    pub stroke: f32,
    pub fg: Rgba,
    pub style: IconStyle,
}

impl Ctx<'_> {
    /// Returns `true` when rendering in [`IconStyle::Fill`] mode.
    #[inline]
    pub(crate) fn filled(&self) -> bool {
        self.style == IconStyle::Fill
    }

    /// Surface cutout color for interior markings on filled icons.
    #[inline]
    pub(crate) fn cut(&self) -> Rgba {
        self.theme.colors.surface
    }

    /// Interior detail ink: cuts out in Fill mode, foreground in Outline mode.
    #[inline]
    pub(crate) fn ink(&self) -> Rgba {
        if self.filled() { self.cut() } else { self.fg }
    }

    /// Slightly heavier stroke used for stroke-only glyphs in Fill mode.
    #[inline]
    pub(crate) fn stroke_for_mode(&self) -> f32 {
        if self.filled() {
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

    // ---- 24×24 Lucide Grid Shorthands ----

    /// Rounded-cap line segment in Lucide `24×24` coordinates.
    #[inline]
    pub(crate) fn l24(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) -> NodeId {
        self.seg((x0 / 24.0, y0 / 24.0), (x1 / 24.0, y1 / 24.0))
    }

    /// Interior detail line in `24×24` coordinates (cutout in Fill mode).
    #[inline]
    pub(crate) fn dl24(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) -> NodeId {
        self.detail_seg((x0 / 24.0, y0 / 24.0), (x1 / 24.0, y1 / 24.0))
    }

    /// Connected rounded-join polyline in `24×24` coordinates.
    pub(crate) fn p24(&mut self, parts: &mut Vec<NodeId>, pts: &[(f32, f32)], closed: bool) {
        if pts.len() < 2 {
            return;
        }
        for w in pts.windows(2) {
            parts.push(self.l24(w[0].0, w[0].1, w[1].0, w[1].1));
        }
        if closed && pts.len() >= 3 {
            let last = pts[pts.len() - 1];
            parts.push(self.l24(last.0, last.1, pts[0].0, pts[0].1));
        }
    }

    /// Interior detail polyline in `24×24` coordinates (cutout in Fill mode).
    pub(crate) fn dp24(&mut self, parts: &mut Vec<NodeId>, pts: &[(f32, f32)], closed: bool) {
        if pts.len() < 2 {
            return;
        }
        let col = self.ink();
        for w in pts.windows(2) {
            parts.push(self.seg_col(
                (w[0].0 / 24.0, w[0].1 / 24.0),
                (w[1].0 / 24.0, w[1].1 / 24.0),
                0.96,
                col,
            ));
        }
        if closed && pts.len() >= 3 {
            let last = pts[pts.len() - 1];
            parts.push(self.seg_col(
                (last.0 / 24.0, last.1 / 24.0),
                (pts[0].0 / 24.0, pts[0].1 / 24.0),
                0.96,
                col,
            ));
        }
    }

    /// Smooth quadratic Bézier curve in `24×24` coordinates tessellated into rounded-cap SDF segments.
    pub(crate) fn bez24(
        &mut self,
        parts: &mut Vec<NodeId>,
        p0: (f32, f32),
        c: (f32, f32),
        p1: (f32, f32),
        steps: usize,
    ) {
        let n = steps.max(2);
        let mut prev = p0;
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            let x = u * u * p0.0 + 2.0 * u * t * c.0 + t * t * p1.0;
            let y = u * u * p0.1 + 2.0 * u * t * c.1 + t * t * p1.1;
            parts.push(self.l24(prev.0, prev.1, x, y));
            prev = (x, y);
        }
    }

    /// Circle in `24×24` coordinates (ring in Outline, solid disc in Fill).
    #[inline]
    pub(crate) fn c24(&mut self, cx: f32, cy: f32, r: f32) -> NodeId {
        self.circle(cx / 24.0, cy / 24.0, r / 24.0)
    }

    /// Always-stroked ring in `24×24` coordinates.
    #[inline]
    pub(crate) fn ring24(&mut self, cx: f32, cy: f32, r: f32) -> NodeId {
        self.ring(cx / 24.0, cy / 24.0, r / 24.0)
    }

    /// Solid dot in `24×24` coordinates.
    #[inline]
    pub(crate) fn d24(&mut self, cx: f32, cy: f32, r: f32) -> NodeId {
        self.dot(cx / 24.0, cy / 24.0, r / 24.0)
    }

    /// Interior detail dot in `24×24` coordinates (cutout in Fill mode).
    #[inline]
    pub(crate) fn dd24(&mut self, cx: f32, cy: f32, r: f32) -> NodeId {
        self.detail_dot(cx / 24.0, cy / 24.0, r / 24.0)
    }

    /// Rounded rectangle in `24×24` coordinates (stroked in Outline, filled in Fill).
    #[inline]
    pub(crate) fn r24(&mut self, x: f32, y: f32, w: f32, h: f32, rx: f32) -> NodeId {
        self.rbox(x / 24.0, y / 24.0, w / 24.0, h / 24.0, rx / 24.0)
    }

    /// Opaque overlapping rounded rectangle in `24×24` coordinates.
    #[inline]
    pub(crate) fn ro24(&mut self, x: f32, y: f32, w: f32, h: f32, rx: f32) -> NodeId {
        self.rbox_opaque(x / 24.0, y / 24.0, w / 24.0, h / 24.0, rx / 24.0)
    }

    /// Per-corner rounded rectangle in `24×24` coordinates.
    #[inline]
    pub(crate) fn rc24(&mut self, x: f32, y: f32, w: f32, h: f32, r: [f32; 4]) -> NodeId {
        self.rbox_corners(
            x / 24.0,
            y / 24.0,
            w / 24.0,
            h / 24.0,
            [r[0] / 24.0, r[1] / 24.0, r[2] / 24.0, r[3] / 24.0],
        )
    }

    /// Rounded-cap circular arc in `24×24` coordinates (degrees, clockwise).
    #[inline]
    pub(crate) fn a24(&mut self, cx: f32, cy: f32, r: f32, start_deg: f32, sweep_deg: f32) -> NodeId {
        self.arc(cx / 24.0, cy / 24.0, r / 24.0, start_deg, sweep_deg)
    }

    /// Filled triangle in `24×24` coordinates.
    #[inline]
    pub(crate) fn tri24(&mut self, a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> NodeId {
        self.tri((a.0 / 24.0, a.1 / 24.0), (b.0 / 24.0, b.1 / 24.0), (c.0 / 24.0, c.1 / 24.0))
    }

    /// Filled convex polygon fan in `24×24` coordinates (only emits in Fill mode).
    pub(crate) fn fill_poly24(&mut self, parts: &mut Vec<NodeId>, pts: &[(f32, f32)]) {
        if !self.filled() || pts.len() < 3 {
            return;
        }
        let n = pts.len() as f32;
        let cx = pts.iter().map(|p| p.0).sum::<f32>() / n;
        let cy = pts.iter().map(|p| p.1).sum::<f32>() / n;
        for i in 0..pts.len() {
            parts.push(self.tri24((cx, cy), pts[i], pts[(i + 1) % pts.len()]));
        }
    }

    // ---- Normalized 0..1 Primitives ----

    /// Anti-aliased SDF rounded-cap line segment in normalized `0..1` coordinates.
    pub(crate) fn seg(&mut self, a: (f32, f32), b: (f32, f32)) -> NodeId {
        let t = self.stroke_for_mode();
        self.line_px((a.0 * self.s, a.1 * self.s), (b.0 * self.s, b.1 * self.s), t, self.fg)
    }

    /// Rounded-cap line segment with explicit stroke thickness multiplier.
    pub(crate) fn seg_w(&mut self, a: (f32, f32), b: (f32, f32), mult: f32) -> NodeId {
        let t = (self.stroke * mult).max(1.0);
        self.line_px((a.0 * self.s, a.1 * self.s), (b.0 * self.s, b.1 * self.s), t, self.fg)
    }

    /// Rounded-cap line segment with explicit color (for interior details / cutouts).
    pub(crate) fn seg_col(&mut self, a: (f32, f32), b: (f32, f32), mult: f32, col: Rgba) -> NodeId {
        let t = (self.stroke * mult).max(1.0);
        self.line_px((a.0 * self.s, a.1 * self.s), (b.0 * self.s, b.1 * self.s), t, col)
    }

    /// Interior detail line (foreground in Outline, surface cutout in Fill).
    pub(crate) fn detail_seg(&mut self, a: (f32, f32), b: (f32, f32)) -> NodeId {
        let col = self.ink();
        self.seg_col(a, b, 0.96, col)
    }

    /// Connected polyline of rounded-cap SDF segments (naturally rounded joins).
    pub(crate) fn poly(&mut self, parts: &mut Vec<NodeId>, pts: &[(f32, f32)], closed: bool) {
        if pts.len() < 2 {
            return;
        }
        for w in pts.windows(2) {
            parts.push(self.seg(w[0], w[1]));
        }
        if closed && pts.len() >= 3 {
            parts.push(self.seg(pts[pts.len() - 1], pts[0]));
        }
    }

    /// Connected polyline drawn with a custom color and stroke multiplier.
    pub(crate) fn poly_col(
        &mut self,
        parts: &mut Vec<NodeId>,
        pts: &[(f32, f32)],
        closed: bool,
        mult: f32,
        col: Rgba,
    ) {
        if pts.len() < 2 {
            return;
        }
        for w in pts.windows(2) {
            parts.push(self.seg_col(w[0], w[1], mult, col));
        }
        if closed && pts.len() >= 3 {
            parts.push(self.seg_col(pts[pts.len() - 1], pts[0], mult, col));
        }
    }

    /// Anti-aliased SDF rounded-cap circular arc in normalized `0..1` coordinates.
    pub(crate) fn arc(&mut self, cx: f32, cy: f32, r: f32, start_deg: f32, sweep_deg: f32) -> NodeId {
        let t = self.stroke_for_mode();
        self.arc_styled(cx, cy, r, start_deg, sweep_deg, t, self.fg)
    }

    /// Circular arc with explicit stroke thickness and color.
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
        let r_px = (r * self.s).max(1.5);
        let half_t = (thickness * 0.5).max(0.5);
        let outer = r_px + half_t;
        let inner = (r_px - half_t).max(0.35);
        let inner_ratio = (inner / outer).clamp(0.06, 0.96);
        let box_r = outer + 0.8;
        let size = box_r * 2.0;
        div()
            .absolute()
            .inset(Some(cy * self.s - box_r), None, None, Some(cx * self.s - box_r))
            .w(size)
            .h(size)
            .bg(color)
            .gpu_shape(GpuShape::Arc {
                inner_ratio,
                start_rad: start_deg * (PI / 180.0),
                sweep_rad: sweep_deg.clamp(1.0, 360.0) * (PI / 180.0),
                gap_px: 0.0,
                rounded_caps: true,
            })
            .build(self.arena)
    }

    /// Solid filled pie wedge / sector (`0..1` coordinates, degrees).
    pub(crate) fn wedge(
        &mut self,
        cx: f32,
        cy: f32,
        r: f32,
        start_deg: f32,
        sweep_deg: f32,
        color: Rgba,
    ) -> NodeId {
        let r_px = (r * self.s).max(1.5);
        let box_r = r_px + 0.8;
        let size = box_r * 2.0;
        div()
            .absolute()
            .inset(Some(cy * self.s - box_r), None, None, Some(cx * self.s - box_r))
            .w(size)
            .h(size)
            .bg(color)
            .gpu_shape(GpuShape::Arc {
                inner_ratio: 0.0,
                start_rad: start_deg * (PI / 180.0),
                sweep_rad: sweep_deg.clamp(1.0, 360.0) * (PI / 180.0),
                gap_px: 0.0,
                rounded_caps: false,
            })
            .build(self.arena)
    }

    /// Solid filled anti-aliased triangle in normalized `0..1` coordinates.
    pub(crate) fn tri(&mut self, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32)) -> NodeId {
        self.tri_col(p0, p1, p2, self.fg)
    }

    /// Filled anti-aliased triangle with custom color.
    pub(crate) fn tri_col(&mut self, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), color: Rgba) -> NodeId {
        let s = self.s;
        let (ax, ay, bx, by, cx, cy) = (p0.0 * s, p0.1 * s, p1.0 * s, p1.1 * s, p2.0 * s, p2.1 * s);
        let pad = 1.5;
        let min_x = ax.min(bx).min(cx) - pad;
        let min_y = ay.min(by).min(cy) - pad;
        let w = (ax.max(bx).max(cx) + pad - min_x).max(3.0);
        let h = (ay.max(by).max(cy) + pad - min_y).max(3.0);
        div()
            .absolute()
            .inset(Some(min_y), None, None, Some(min_x))
            .w(w)
            .h(h)
            .bg(color)
            .gpu_shape(GpuShape::Triangle {
                p0: [(ax - min_x) / w, (ay - min_y) / h],
                p1: [(bx - min_x) / w, (by - min_y) / h],
                p2: [(cx - min_x) / w, (cy - min_y) / h],
            })
            .build(self.arena)
    }

    /// Solid circular dot centered at `(cx, cy)` with radius `r` (normalized `0..1`).
    pub(crate) fn dot(&mut self, cx: f32, cy: f32, r: f32) -> NodeId {
        self.dot_col(cx, cy, r, self.fg)
    }

    /// Interior detail dot (foreground in Outline, surface cutout in Fill).
    pub(crate) fn detail_dot(&mut self, cx: f32, cy: f32, r: f32) -> NodeId {
        let col = self.ink();
        self.dot_col(cx, cy, r, col)
    }

    /// Circular dot with explicit color.
    pub(crate) fn dot_col(&mut self, cx: f32, cy: f32, r: f32, color: Rgba) -> NodeId {
        let d = (r * 2.0 * self.s).max(1.5);
        let half = d * 0.5;
        div()
            .absolute()
            .inset(Some(cy * self.s - half), None, None, Some(cx * self.s - half))
            .w(d)
            .h(d)
            .bg(color)
            .rounded(half)
            .build(self.arena)
    }

    /// Circle centered at `(cx, cy)` with radius `r` (ring in Outline, disc in Fill).
    pub(crate) fn circle(&mut self, cx: f32, cy: f32, r: f32) -> NodeId {
        if self.filled() {
            let ext = r + (self.stroke * 0.45 / self.s);
            self.dot(cx, cy, ext)
        } else {
            self.arc_styled(cx, cy, r, 0.0, 360.0, self.stroke, self.fg)
        }
    }

    /// Always-stroked circular ring centered at `(cx, cy)` with radius `r`.
    pub(crate) fn ring(&mut self, cx: f32, cy: f32, r: f32) -> NodeId {
        self.arc_styled(cx, cy, r, 0.0, 360.0, self.stroke, self.fg)
    }

    /// Rounded rectangle (`0..1` coordinates): stroked in Outline, solid in Fill.
    pub(crate) fn rbox(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32) -> NodeId {
        let s = self.s;
        let radius = (r * s).min(w * s * 0.5).min(h * s * 0.5);
        let mut b = div()
            .absolute()
            .inset(Some(y * s), None, None, Some(x * s))
            .w((w * s).max(1.5))
            .h((h * s).max(1.5))
            .rounded(radius);
        b = if self.filled() { b.bg(self.fg) } else { b.border(self.stroke, self.fg) };
        b.build(self.arena)
    }

    /// Rounded rectangle with per-corner radii `[tl, tr, br, bl]` in normalized `0..1`.
    pub(crate) fn rbox_corners(&mut self, x: f32, y: f32, w: f32, h: f32, radii: [f32; 4]) -> NodeId {
        let s = self.s;
        let max_r = (w * s * 0.5).min(h * s * 0.5);
        let br = BorderRadius::only(
            (radii[0] * s).min(max_r),
            (radii[1] * s).min(max_r),
            (radii[2] * s).min(max_r),
            (radii[3] * s).min(max_r),
        );
        let mut b = div()
            .absolute()
            .inset(Some(y * s), None, None, Some(x * s))
            .w((w * s).max(1.5))
            .h((h * s).max(1.5))
            .rounded_corners(br);
        b = if self.filled() { b.bg(self.fg) } else { b.border(self.stroke, self.fg) };
        b.build(self.arena)
    }

    /// Always-filled rounded rectangle with custom color.
    pub(crate) fn rect_fill(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, color: Rgba) -> NodeId {
        let s = self.s;
        let radius = (r * s).min(w * s * 0.5).min(h * s * 0.5);
        div()
            .absolute()
            .inset(Some(y * s), None, None, Some(x * s))
            .w((w * s).max(1.0))
            .h((h * s).max(1.0))
            .bg(color)
            .rounded(radius)
            .build(self.arena)
    }

    /// Opaque overlapping rounded rectangle (surface fill in Outline, cutout rim in Fill).
    pub(crate) fn rbox_opaque(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32) -> NodeId {
        let s = self.s;
        let radius = (r * s).min(w * s * 0.5).min(h * s * 0.5);
        let mut b = div()
            .absolute()
            .inset(Some(y * s), None, None, Some(x * s))
            .w((w * s).max(1.5))
            .h((h * s).max(1.5))
            .rounded(radius);
        b = if self.filled() {
            b.bg(self.fg).border(self.stroke * 0.6, self.cut())
        } else {
            b.bg(self.cut()).border(self.stroke, self.fg)
        };
        b.build(self.arena)
    }

    fn line_px(&mut self, a: (f32, f32), b: (f32, f32), thickness: f32, color: Rgba) -> NodeId {
        let pad = thickness + 1.5;
        let min_x = a.0.min(b.0) - pad;
        let min_y = a.1.min(b.1) - pad;
        let qw = (a.0.max(b.0) + pad - min_x).max(3.0);
        let qh = (a.1.max(b.1) + pad - min_y).max(3.0);
        div()
            .absolute()
            .inset(Some(min_y), None, None, Some(min_x))
            .w(qw)
            .h(qh)
            .bg(color)
            .gpu_shape(GpuShape::Line {
                p0: [(a.0 - min_x) / qw, (a.1 - min_y) / qh],
                p1: [(b.0 - min_x) / qw, (b.1 - min_y) / qh],
                thickness,
                dash: 0.0,
            })
            .build(self.arena)
    }
}

/// Concise `24×24` line segment shorthand pushing into `v`.
#[inline]
pub(crate) fn l24(ctx: &mut Ctx<'_>, v: &mut Vec<NodeId>, x0: f32, y0: f32, x1: f32, y1: f32) {
    v.push(ctx.l24(x0, y0, x1, y1));
}

/// Concise `24×24` polyline shorthand pushing into `v`.
#[inline]
pub(crate) fn p24(ctx: &mut Ctx<'_>, v: &mut Vec<NodeId>, pts: &[(f32, f32)]) {
    ctx.p24(v, pts, false);
}

/// Concise `24×24` quadratic Bézier curve shorthand pushing into `v`.
#[inline]
pub(crate) fn bez24(
    ctx: &mut Ctx<'_>,
    v: &mut Vec<NodeId>,
    p0: (f32, f32),
    c: (f32, f32),
    p1: (f32, f32),
) {
    ctx.bez24(v, p0, c, p1, 6);
}

/// Concise `24×24` circle shorthand pushing into `v`.
#[inline]
pub(crate) fn c24(ctx: &mut Ctx<'_>, v: &mut Vec<NodeId>, cx: f32, cy: f32, r: f32) {
    v.push(ctx.c24(cx, cy, r));
}

/// Concise `24×24` rounded-rect shorthand pushing into `v`.
#[inline]
pub(crate) fn r24(
    ctx: &mut Ctx<'_>,
    v: &mut Vec<NodeId>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    rx: f32,
) {
    v.push(ctx.r24(x, y, w, h, rx));
}

/// Concise `24×24` pill/rounded-rect shorthand pushing into `v`.
#[inline]
pub(crate) fn rc24(
    ctx: &mut Ctx<'_>,
    v: &mut Vec<NodeId>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    rx: f32,
) {
    v.push(ctx.r24(x, y, w, h, rx));
}

/// Concise `24×24` radian arc shorthand pushing into `v`.
#[inline]
pub(crate) fn a24(
    ctx: &mut Ctx<'_>,
    v: &mut Vec<NodeId>,
    cx: f32,
    cy: f32,
    r: f32,
    start_rad: f32,
    end_rad: f32,
) {
    let sweep = (end_rad - start_rad).to_degrees().clamp(1.0, 360.0);
    v.push(ctx.a24(cx, cy, r, start_rad.to_degrees(), sweep));
}

/// Concise `24×24` foreground dot shorthand pushing into `v`.
#[inline]
pub(crate) fn d24(ctx: &mut Ctx<'_>, v: &mut Vec<NodeId>, cx: f32, cy: f32) {
    v.push(ctx.d24(cx, cy, 1.05));
}

/// Concise `24×24` detail dot shorthand (cutout in Fill mode) pushing into `v`.
#[inline]
pub(crate) fn dd24(ctx: &mut Ctx<'_>, v: &mut Vec<NodeId>, cx: f32, cy: f32) {
    v.push(ctx.dd24(cx, cy, 1.05));
}

/// Concise `24×24` triangle shorthand pushing into `v`.
#[inline]
pub(crate) fn tri24(
    ctx: &mut Ctx<'_>,
    v: &mut Vec<NodeId>,
    a: (f32, f32),
    b: (f32, f32),
    c: (f32, f32),
) {
    v.push(ctx.tri24(a, b, c));
}

