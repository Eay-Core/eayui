//! Concise `24×24` drawing shorthand helpers for icon glyph modules.

use super::Ctx;
use eayui_core::NodeId;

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
