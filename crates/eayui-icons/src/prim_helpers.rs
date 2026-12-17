//! Concise `24×24` drawing shorthand helpers for icon glyph modules.

use super::Ctx;
use eayui_core::NodeId;

impl Ctx<'_> {
    /// Rounded-cap line segment in Lucide `24×24` coordinates.
    #[inline]
    pub(crate) fn l24(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) -> NodeId {
        self.seg((x0 / 24.0, y0 / 24.0), (x1 / 24.0, y1 / 24.0))
    }

    /// Interior detail line in `24×24` coordinates (cutout in Fill, accent in Duotone).
    #[inline]
    pub(crate) fn dl24(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) -> NodeId {
        self.detail_seg((x0 / 24.0, y0 / 24.0), (x1 / 24.0, y1 / 24.0))
    }

    /// Connected rounded-join polyline in `24×24` coordinates.
    pub(crate) fn p24(&mut self, parts: &mut Vec<NodeId>, pts: &[(f32, f32)], closed: bool) {
        if self.duotone_fill_pass || pts.len() < 2 {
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

    /// Interior detail polyline in `24×24` coordinates (cutout in Fill, accent in Duotone).
    pub(crate) fn dp24(&mut self, parts: &mut Vec<NodeId>, pts: &[(f32, f32)], closed: bool) {
        if self.duotone_fill_pass || pts.len() < 2 {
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

    /// Smooth quadratic Bézier curve in `24×24` coordinates.
    pub(crate) fn bez24(
        &mut self,
        parts: &mut Vec<NodeId>,
        p0: (f32, f32),
        c: (f32, f32),
        p1: (f32, f32),
        steps: usize,
    ) {
        if self.duotone_fill_pass {
            return;
        }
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

    /// Circle in `24×24` coordinates (ring in Outline, disc in Fill, tinted + ring in Duotone).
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

    /// Interior detail dot in `24×24` coordinates.
    #[inline]
    pub(crate) fn dd24(&mut self, cx: f32, cy: f32, r: f32) -> NodeId {
        self.detail_dot(cx / 24.0, cy / 24.0, r / 24.0)
    }

    /// Rounded rectangle in `24×24` coordinates.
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
    pub(crate) fn a24(
        &mut self,
        cx: f32,
        cy: f32,
        r: f32,
        start_deg: f32,
        sweep_deg: f32,
    ) -> NodeId {
        self.arc(cx / 24.0, cy / 24.0, r / 24.0, start_deg, sweep_deg)
    }

    /// Filled triangle in `24×24` coordinates.
    #[inline]
    pub(crate) fn tri24(&mut self, a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> NodeId {
        self.tri(
            (a.0 / 24.0, a.1 / 24.0),
            (b.0 / 24.0, b.1 / 24.0),
            (c.0 / 24.0, c.1 / 24.0),
        )
    }

    /// Filled convex polygon fan in `24×24` coordinates (emits in Fill and Duotone back pass).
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
pub(crate) fn r24(ctx: &mut Ctx<'_>, v: &mut Vec<NodeId>, x: f32, y: f32, w: f32, h: f32, rx: f32) {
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
