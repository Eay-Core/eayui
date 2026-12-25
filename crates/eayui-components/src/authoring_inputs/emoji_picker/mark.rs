//! Draws a catalog item as a GPU icon or shape when the bundled fonts lack its glyph;
//! everything else (including colour emoji) is drawn as text.
//!
//! Geist / JetBrains Mono ship subset, so symbols like ★ ♥ → ◆ render as
//! missing-glyph boxes on WASM (desktop hides this via system font fallback).

use super::EmojiItem;
use crate::{Icon, IconKind};
use eayui_core::{EayTheme, GpuShape, NodeId, Rgba, UiArena, div, text_semibold};

fn icon(arena: &mut UiArena, theme: &EayTheme, kind: IconKind, col: Rgba, s: f32) -> NodeId {
    Icon::new(kind).size(s).color(col).build(arena, theme)
}

fn dot(arena: &mut UiArena, d: f32, col: Rgba, filled: bool, at: Option<(f32, f32)>) -> NodeId {
    let mut b = div().w(d).h(d).rounded(d);
    b = if filled {
        b.bg(col)
    } else {
        b.border(d * 0.16, col)
    };
    if let Some((x, y)) = at {
        b = b.absolute().inset(Some(y), None, None, Some(x));
    }
    b.build(arena)
}

fn bar(arena: &mut UiArena, (x, y, w, h): (f32, f32, f32, f32), col: Rgba) -> NodeId {
    div()
        .absolute()
        .inset(Some(y), None, None, Some(x))
        .w(w)
        .h(h)
        .bg(col)
        .build(arena)
}

/// Renders `item` at roughly `size` px in `col`.
pub(crate) fn emoji_mark(
    arena: &mut UiArena,
    theme: &EayTheme,
    item: &EmojiItem,
    col: Rgba,
    size: f32,
) -> NodeId {
    let s = size;
    let boxed = |arena: &mut UiArena, children: Vec<NodeId>| {
        div().w(s).h(s).children(children).build(arena)
    };
    match item.shortcode {
        ":star:" | ":fav:" => icon(arena, theme, IconKind::Star, col, s),
        ":spark:" => icon(arena, theme, IconKind::Sparkles, col, s),
        ":sun:" => icon(arena, theme, IconKind::Sun, col, s),
        ":check:" => icon(arena, theme, IconKind::Check, col, s),
        ":cross:" => icon(arena, theme, IconKind::Close, col, s),
        ":cmd:" => icon(arena, theme, IconKind::Command, col, s),
        ":right:" => icon(arena, theme, IconKind::ArrowRight, col, s),
        ":left:" => icon(arena, theme, IconKind::ArrowLeft, col, s),
        ":ext:" => {
            let a = icon(arena, theme, IconKind::ArrowRight, col, s);
            div().rotate(-45.0).child(a).build(arena)
        }
        ":swap:" => {
            let l = icon(arena, theme, IconKind::ChevronLeft, col, s * 0.7);
            let r = icon(arena, theme, IconKind::ChevronRight, col, s * 0.7);
            div().row().items_center().child(l).child(r).build(arena)
        }
        ":dot:" => dot(arena, s * 0.7, col, true, None),
        ":ring:" => dot(arena, s * 0.7, col, false, None),
        ":sq:" => div()
            .w(s * 0.62)
            .h(s * 0.62)
            .rounded(2.0)
            .bg(col)
            .build(arena),
        ":diamond:" | ":prism:" => {
            let d = div().w(s * 0.55).h(s * 0.55).rotate(45.0);
            let d = if item.shortcode == ":diamond:" {
                d.bg(col)
            } else {
                d.border(s * 0.11, col)
            };
            d.build(arena)
        }
        ":tri:" => div()
            .w(s * 0.8)
            .h(s * 0.7)
            .bg(col)
            .gpu_shape(GpuShape::Triangle {
                p0: [0.5, 0.0],
                p1: [1.0, 1.0],
                p2: [0.0, 1.0],
            })
            .build(arena),
        ":heart:" => {
            let lobe = s * 0.5;
            let a = dot(arena, lobe, col, true, Some((s * 0.04, s * 0.1)));
            let b = dot(arena, lobe, col, true, Some((s * 0.46, s * 0.1)));
            let tip = div()
                .absolute()
                .inset(Some(s * 0.27), None, None, Some(s * 0.23))
                .w(s * 0.54)
                .h(s * 0.54)
                .rotate(45.0)
                .bg(col)
                .build(arena);
            boxed(arena, vec![a, b, tip])
        }
        ":music:" => {
            let head = dot(arena, s * 0.42, col, true, Some((s * 0.1, s * 0.55)));
            let stem = bar(arena, (s * 0.42, s * 0.08, s * 0.11, s * 0.7), col);
            let flag = bar(arena, (s * 0.42, s * 0.08, s * 0.38, s * 0.13), col);
            boxed(arena, vec![head, stem, flag])
        }
        ":inf:" => {
            let d = s * 0.5;
            let a = dot(arena, d, col, false, Some((s * 0.02, s * 0.25)));
            let b = dot(arena, d, col, false, Some((s * 0.42, s * 0.25)));
            boxed(arena, vec![a, b])
        }
        ":approx:" => {
            // Two tildes in short rows so they stack tightly like ≈.
            let row = |arena: &mut UiArena| {
                let t = text_semibold(arena, "~", col, s * 0.8);
                div()
                    .h(s * 0.32)
                    .row()
                    .justify_center()
                    .items_center()
                    .child(t)
                    .build(arena)
            };
            let (a, b) = (row(arena), row(arena));
            div()
                .col()
                .h(s)
                .justify_center()
                .child(a)
                .child(b)
                .build(arena)
        }
        _ => text_semibold(arena, item.glyph, col, s),
    }
}
