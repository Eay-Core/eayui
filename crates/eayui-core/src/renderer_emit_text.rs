//! Text-node paint helpers: per-range glyph colours and the editable caret /
//! selection overlay.

use std::borrow::Cow;

use super::{FrameDrawList, RectInstance};
use crate::element::{NodeKind, Rect, UiNode};
use crate::text::{GlyphInstance, TextEngine};
use crate::theme::Rgba;

/// Paints one `Text` node's glyphs: cut to `text_layout.max_lines` with an ellipsis, aligned
/// per `text_layout.align`, recoloured by `text_runs`, and with the caret overlay for editable
/// text.
pub(super) fn emit_text_glyphs(
    text_engine: &mut TextEngine,
    draw_list: &mut FrameDrawList,
    node: &UiNode,
    scale_factor: f32,
) {
    let NodeKind::Text {
        content,
        color,
        font_size,
        weight,
        family,
    } = &node.kind
    else {
        return;
    };
    let bounds = node.computed_bounds;
    let node_opacity = node.effective_opacity;
    let start = draw_list.glyphs.len();
    // Fully transparent text (layout-only shadows) emits no glyphs.
    let invisible = color.a <= 0.0 && node.style.text_runs.is_none();
    let max_width = if node.style.no_wrap {
        None
    } else {
        (bounds.width > 0.0).then_some(bounds.width + 1.0)
    };
    let layout = node.style.text_layout;
    let shown = match (layout.max_lines, max_width) {
        (Some(lines), Some(width)) if !invisible => {
            text_engine.fit_to_lines(content, *font_size, *weight, *family, width, lines)
        }
        _ => Cow::Borrowed(content.as_str()),
    };
    text_engine.shape_text_aligned_into(
        if invisible { "" } else { &shown },
        bounds.x,
        bounds.y,
        max_width,
        *font_size,
        *weight,
        *family,
        scale_factor,
        layout.align,
        color.with_alpha(color.a * node_opacity).to_array(),
        &mut draw_list.glyphs,
    );
    if let Some(runs) = &node.style.text_runs {
        let glyphs = &mut draw_list.glyphs[start..];
        recolor_runs(glyphs, text_engine.last_glyph_bytes(), runs, node_opacity);
    }
    if let Some(edit) = node.style.text_edit {
        let stops = text_engine.caret_stops(content, *font_size, *weight, *family, max_width);
        emit_text_edit(
            draw_list,
            node.clip_rect,
            bounds,
            &stops,
            edit,
            node_opacity,
        );
    }
}

/// Recolours `glyphs` (with source byte offsets `bytes`) from `runs`, sorted
/// `(end byte, colour)` ranges; glyphs past the last run keep their colour.
pub(super) fn recolor_runs(
    glyphs: &mut [GlyphInstance],
    bytes: &[u32],
    runs: &[(u32, Rgba)],
    opacity: f32,
) {
    for (g, &b) in glyphs.iter_mut().zip(bytes) {
        let i = runs.partition_point(|&(end, _)| end <= b);
        if let Some(&(_, c)) = runs.get(i) {
            g.color = c.with_alpha(c.a * opacity).to_array();
        }
    }
}

/// Paints the selection highlight (one rect per visual line) and the caret bar.
pub(super) fn emit_text_edit(
    draw_list: &mut FrameDrawList,
    clip: Option<Rect>,
    bounds: Rect,
    stops: &[crate::text::CaretStop],
    edit: crate::element::TextEdit,
    opacity: f32,
) {
    let solid = |x: f32, y: f32, w: f32, h: f32, color: crate::Rgba| RectInstance {
        rect: [bounds.x + x, bounds.y + y, w, h],
        fill_color: color.with_alpha(color.a * opacity).to_array(),
        border_color: [0.0; 4],
        params: [0.0; 4],
        radii: [1.0; 4],
        border_widths: [0.0; 4],
        transform: crate::element::transform::TRANSFORM_IDENTITY,
        clip_rect: [0.0; 4],
        clip_radii: [0.0; 4],
        grad_color1: [0.0; 4],
        grad_color2: [0.0; 4],
        grad_params: [0.0; 4],
        grad_color3: [0.0; 4],
        grad_color4: [0.0; 4],
    };
    let last = stops.len().saturating_sub(1);
    let (lo, hi) = (
        edit.caret.min(edit.anchor).min(last),
        edit.caret.max(edit.anchor).min(last),
    );
    for (x0, x1, s) in line_spans(stops, lo, hi) {
        draw_list.push_rect(
            clip,
            solid(x0, s.top, x1 - x0, s.height, edit.selection_color),
        );
    }
    if let Some((from, to)) = edit.compose {
        // IME composition: a thin underline at the bottom of each visual line.
        for (x0, x1, s) in line_spans(stops, from.min(last), to.min(last)) {
            draw_list.push_rect(
                clip,
                solid(x0, s.top + s.height - 2.0, x1 - x0, 1.5, edit.compose_color),
            );
        }
    }
    if let Some(c) = stops.get(edit.caret.min(last)) {
        draw_list.push_rect(
            clip,
            solid(
                c.x - 0.75,
                c.top + 1.0,
                1.5,
                c.height - 2.0,
                edit.caret_color,
            ),
        );
    }
}

/// Visual-line spans `(x0, x1, stop)` covering char stops `lo..hi`.
///
/// Each selected character covers the box between its two stops, whichever side is
/// left, so right-to-left text highlights correctly. Boxes on the same visual line
/// that touch merge into one span; a mixed LTR/RTL selection yields one span per
/// visually contiguous piece (#177).
fn line_spans(
    stops: &[crate::text::CaretStop],
    lo: usize,
    hi: usize,
) -> Vec<(f32, f32, crate::text::CaretStop)> {
    // (line index by top, left, right, stop)
    let mut boxes: Vec<(f32, f32, f32, crate::text::CaretStop)> = (lo..hi)
        .filter(|&i| i + 1 < stops.len() && stops[i].top == stops[i + 1].top)
        .map(|i| {
            let (a, b) = (stops[i].x, stops[i + 1].x);
            (stops[i].top, a.min(b), a.max(b), stops[i])
        })
        .collect();
    boxes.sort_by(|p, q| p.0.total_cmp(&q.0).then(p.1.total_cmp(&q.1)));
    let mut spans: Vec<(f32, f32, crate::text::CaretStop)> = Vec::new();
    let mut line = f32::NAN;
    for (top, left, right, stop) in boxes {
        match spans.last_mut() {
            Some((_, x1, _)) if top == line && left <= *x1 + 0.5 => *x1 = x1.max(right),
            _ => {
                spans.push((left, right, stop));
                line = top;
            }
        }
    }
    for (x0, x1, _) in &mut spans {
        *x1 = x1.max(*x0 + 3.0);
    }
    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glyphs_take_the_run_covering_their_byte() {
        let g = GlyphInstance {
            rect: [0.0; 4],
            uv_rect: [0.0; 4],
            color: [9.0; 4],
            transform: [0.0; 4],
            clip_rect: [0.0; 4],
            clip_radii: [0.0; 4],
            color_glyph: 0.0,
        };
        let mut glyphs = [g; 4];
        let (red, blue) = (Rgba::rgba8(255, 0, 0, 255), Rgba::rgba8(0, 0, 255, 255));
        // "fn x" -> "fn" red, " x" blue up to byte 4; byte 9 is past every run.
        recolor_runs(&mut glyphs, &[0, 1, 3, 9], &[(2, red), (4, blue)], 1.0);
        assert_eq!(glyphs[0].color, red.to_array());
        assert_eq!(glyphs[1].color, red.to_array());
        assert_eq!(glyphs[2].color, blue.to_array());
        assert_eq!(
            glyphs[3].color, [9.0; 4],
            "past the last run keeps the node colour"
        );
    }
}
