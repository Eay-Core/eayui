//! Text-node paint helpers: per-range glyph colours and the editable caret /
//! selection overlay.

use std::borrow::Cow;

use super::{FrameDrawList, RectInstance};
use crate::element::{NodeKind, Rect, UiNode};
use crate::text::{FitSpec, GlyphInstance, TextEngine};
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
    let layout = node.style.text_layout;
    // Text with a line limit is cut even in a box squeezed to nothing.
    let limited = bounds.width > 0.0 || layout.max_lines.is_some();
    let max_width = (!node.style.no_wrap && limited).then_some(bounds.width + 1.0);
    if let Some(spans) = &node.style.rich_spans {
        if invisible {
            return;
        }
        let shown: Cow<'_, [crate::text::TextSpan]> = match (layout.max_lines, max_width) {
            (Some(lines), Some(width)) => {
                Cow::Owned(text_engine.fit_rich_to_lines(spans, *font_size, width, lines, layout))
            }
            _ => Cow::Borrowed(spans.as_slice()),
        };
        let glyph_spans = text_engine.shape_rich_text_into(
            &shown,
            bounds.x,
            bounds.y,
            max_width,
            *font_size,
            *color,
            scale_factor,
            layout,
            node_opacity,
            &mut draw_list.glyphs,
        );
        emit_rich_decorations(
            text_engine,
            draw_list,
            node,
            &shown,
            &glyph_spans,
            start,
            *font_size,
            *color,
            scale_factor,
        );
        return;
    }
    let shown = match max_width {
        Some(width) if !invisible => {
            let spec = FitSpec {
                size: *font_size,
                weight: *weight,
                family: *family,
                width,
                layout,
            };
            text_engine.fit_text(content, spec)
        }
        _ => Cow::Borrowed(content.as_str()),
    };
    text_engine.shape_text_with_layout_into(
        if invisible { "" } else { &shown },
        bounds.x,
        bounds.y,
        max_width,
        *font_size,
        *weight,
        *family,
        scale_factor,
        layout,
        color.with_alpha(color.a * node_opacity).to_array(),
        &mut draw_list.glyphs,
    );
    if (layout.underline || layout.strikethrough) && !invisible {
        let line_height = text_engine.line_height_for(*font_size);
        let glyphs = &draw_list.glyphs[start..];
        let spans = decoration_line_spans(glyphs, scale_factor, bounds.y, line_height);
        let thickness = (*font_size / 14.0).clamp(1.0, 2.5);
        let fill = color.with_alpha(color.a * node_opacity).to_array();
        let (clip_rect, clip_radii) = match node.rounded_clip {
            Some((r, radii)) => ([r.x, r.y, r.width, r.height], radii.to_array()),
            None => ([0.0; 4], [0.0; 4]),
        };
        for (x0, x1, line_top) in spans {
            let w = (x1 - x0).max(0.0);
            if w <= 0.0 {
                continue;
            }
            if layout.underline {
                let y = line_top + *font_size * 1.12;
                draw_list.push_rect(
                    node.clip_rect,
                    decoration_rect(
                        [x0, y, w, thickness],
                        fill,
                        node.effective_transform,
                        clip_rect,
                        clip_radii,
                    ),
                );
            }
            if layout.strikethrough {
                let y = line_top + *font_size * 0.62;
                draw_list.push_rect(
                    node.clip_rect,
                    decoration_rect(
                        [x0, y, w, thickness],
                        fill,
                        node.effective_transform,
                        clip_rect,
                        clip_radii,
                    ),
                );
            }
        }
    }
    if let Some(runs) = &node.style.text_runs {
        let glyphs = &mut draw_list.glyphs[start..];
        recolor_runs(glyphs, text_engine.last_glyph_bytes(), runs, node_opacity);
    }
    if let Some(edit) = node.style.text_edit {
        let stops = text_engine.node_caret_stops(node);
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

/// Emits per-span underline and strikethrough bars for a rich-text node.
#[allow(clippy::too_many_arguments)]
fn emit_rich_decorations(
    text_engine: &TextEngine,
    draw_list: &mut FrameDrawList,
    node: &UiNode,
    spans: &[crate::text::TextSpan],
    glyph_spans: &[usize],
    glyph_start: usize,
    default_size: f32,
    default_color: Rgba,
    scale_factor: f32,
) {
    let layout = node.style.text_layout;
    let any_dec = layout.underline
        || layout.strikethrough
        || spans.iter().any(|s| s.underline || s.strikethrough);
    if !any_dec {
        return;
    }
    let bounds = node.computed_bounds;
    let node_opacity = node.effective_opacity;
    let line_height = text_engine.line_height_for(default_size);
    let (clip_rect, clip_radii) = match node.rounded_clip {
        Some((r, radii)) => ([r.x, r.y, r.width, r.height], radii.to_array()),
        None => ([0.0; 4], [0.0; 4]),
    };
    for (span_idx, span) in spans.iter().enumerate() {
        let do_u = layout.underline || span.underline;
        let do_s = layout.strikethrough || span.strikethrough;
        if !do_u && !do_s {
            continue;
        }
        let span_glyphs: Vec<GlyphInstance> = draw_list.glyphs[glyph_start..]
            .iter()
            .zip(glyph_spans.iter())
            .filter_map(|(g, &idx)| (idx == span_idx).then_some(*g))
            .collect();
        if span_glyphs.is_empty() {
            continue;
        }
        let font_size = span.size.unwrap_or(default_size);
        let thickness = (font_size / 14.0).clamp(1.0, 2.5);
        let c = span.color.unwrap_or(default_color);
        let fill = c.with_alpha(c.a * node_opacity).to_array();
        for (x0, x1, line_top) in
            decoration_line_spans(&span_glyphs, scale_factor, bounds.y, line_height)
        {
            let w = (x1 - x0).max(0.0);
            if w <= 0.0 {
                continue;
            }
            if do_u {
                draw_list.push_rect(
                    node.clip_rect,
                    decoration_rect(
                        [x0, line_top + font_size * 1.12, w, thickness],
                        fill,
                        node.effective_transform,
                        clip_rect,
                        clip_radii,
                    ),
                );
            }
            if do_s {
                draw_list.push_rect(
                    node.clip_rect,
                    decoration_rect(
                        [x0, line_top + font_size * 0.62, w, thickness],
                        fill,
                        node.effective_transform,
                        clip_rect,
                        clip_radii,
                    ),
                );
            }
        }
    }
}

/// Groups shaped glyphs into visual lines and returns `(x0, x1, line_top)` in logical pixels.
fn decoration_line_spans(
    glyphs: &[GlyphInstance],
    scale_factor: f32,
    origin_y: f32,
    line_height: f32,
) -> Vec<(f32, f32, f32)> {
    let inv_scale = 1.0 / scale_factor.max(0.1);
    let lh = line_height.max(1.0);
    let mut by_line: Vec<(usize, f32, f32)> = Vec::new();
    for g in glyphs {
        let gx0 = g.rect[0] * inv_scale;
        let gx1 = (g.rect[0] + g.rect[2]) * inv_scale;
        let gy = g.rect[1] * inv_scale;
        let line_idx = ((gy - origin_y).max(0.0) / lh).floor() as usize;
        if let Some(entry) = by_line.iter_mut().find(|(idx, _, _)| *idx == line_idx) {
            entry.1 = entry.1.min(gx0);
            entry.2 = entry.2.max(gx1);
        } else {
            by_line.push((line_idx, gx0, gx1));
        }
    }
    by_line.sort_by_key(|(idx, _, _)| *idx);
    by_line
        .into_iter()
        .map(|(idx, x0, x1)| (x0, x1, origin_y + idx as f32 * lh))
        .collect()
}

/// Builds a solid horizontal decoration bar (underline or strikethrough).
fn decoration_rect(
    rect: [f32; 4],
    fill_color: [f32; 4],
    transform: [f32; 4],
    clip_rect: [f32; 4],
    clip_radii: [f32; 4],
) -> RectInstance {
    RectInstance {
        rect,
        fill_color,
        border_color: [0.0; 4],
        params: [0.0; 4],
        radii: [0.0; 4],
        border_widths: [0.0; 4],
        transform,
        clip_rect,
        clip_radii,
        grad_color1: [0.0; 4],
        grad_color2: [0.0; 4],
        grad_params: [0.0; 4],
        grad_color3: [0.0; 4],
        grad_color4: [0.0; 4],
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
    if edit.caret_color.a > 0.0
        && let Some(c) = stops.get(edit.caret.min(last))
    {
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
