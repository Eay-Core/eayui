//! Text-node paint helpers: per-range glyph colours and the editable caret /
//! selection overlay.

use super::{FrameDrawList, RectInstance};
use crate::element::Rect;
use crate::text::GlyphInstance;
use crate::theme::Rgba;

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
        transform: [0.0, 0.0, 1.0, 0.0],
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

/// Visual-line spans `(x0, x1, stop)` covering char stops `lo..hi`, one per line.
fn line_spans(
    stops: &[crate::text::CaretStop],
    lo: usize,
    hi: usize,
) -> Vec<(f32, f32, crate::text::CaretStop)> {
    let mut spans = Vec::new();
    let mut i = lo;
    while i < hi {
        // Extend over stops on the same visual line.
        let line_top = stops[i].top;
        let mut j = i;
        while j < hi && stops[j + 1].top == line_top {
            j += 1;
        }
        let x0 = stops[i].x;
        spans.push((x0, stops[j].x.max(x0 + 3.0), stops[i]));
        i = j + 1;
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
