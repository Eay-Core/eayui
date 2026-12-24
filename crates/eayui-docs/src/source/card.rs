//! The card that shows a source: it scrolls on its own, builds only the lines on screen and
//! wraps long ones, so nothing is cut off on a phone.

use crate::DocsApp;
use eayui_components::{
    Button, ButtonVariant, CodeSpan, ControlSize, IconKind, VirtualList, highlight_single_line,
    render_code_line_nodes,
};
use eayui_core::{Action, NodeId, UiArena, div, text_medium, text_mono, text_no_wrap};

const BOUNDS: u64 = 0x50BC_0000;
const GUTTER: f32 = 44.0;

/// A stretch of a source line that fits the card: `(line, first column, last column)`.
type Row = (usize, usize, usize);

impl DocsApp {
    /// `code` in a scrolling card. `page` tells the scroll positions of different pages apart.
    pub(crate) fn render_source_card(
        &self,
        arena: &mut UiArena,
        page: u64,
        title: &str,
        code: &str,
        copy: impl Into<Action>,
        copied: bool,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let font = t.type_scale.small;
        let key = BOUNDS + page;
        let w = arena.tracked_bounds(key).map_or(640.0, |b| b.width);
        // The character width the highlighter lays out with.
        let cols = ((w - GUTTER - 28.0) / (font * 0.60).max(5.0)).max(20.0) as usize;
        let lines: Vec<&str> = code.lines().collect();
        let rows = wrap(&lines, cols);

        let (label, icon, variant) = if copied {
            ("Copied!", IconKind::Check, ButtonVariant::Primary)
        } else {
            ("Copy code", IconKind::Copy, ButtonVariant::Outline)
        };
        let copy = Button::new(label)
            .leading_icon(icon)
            .variant(variant)
            .size(ControlSize::Sm)
            .on_click(copy)
            .build(arena, t);
        let title = format!("{title}  ·  {} lines", lines.len());
        let title = text_medium(arena, title, c.text_muted, t.type_scale.caption);
        let header = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(t.space.sm)
            .children([title, copy])
            .build(arena);

        let height = (arena.viewport_height * 0.68).clamp(240.0, 620.0);
        let row_h = (font * 1.38).ceil() + 2.0;
        let list = VirtualList::new(rows.len(), row_h, height, key, |arena, t, i| {
            let (line, from, to) = rows[i];
            // Only the first row of a line carries its number.
            let number = if from == 0 {
                (line + 1).to_string()
            } else {
                String::new()
            };
            let number = text_mono(arena, number, t.colors.text_muted, t.type_scale.caption);
            let number = text_no_wrap(arena, number);
            let number = div()
                .row()
                .w(GUTTER - 12.0)
                .shrink_0()
                .justify_end()
                .child(number)
                .build(arena);
            let spans = cut(highlight_single_line(lines[line], Some("rust")), from, to);
            let code = render_code_line_nodes(arena, t, &spans, font, None, 0.0);
            let code = div().row().items_center().children(code).build(arena);
            div()
                .row()
                .w_full()
                .items_center()
                .gap(12.0)
                .children([number, code])
                .build(arena)
        })
        .row_gap(0.0)
        .shrink_to_fit()
        .build(arena, t);
        div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .track_bounds(key)
            .children([header, list])
            .build(arena)
    }
}

fn wrap(lines: &[&str], cols: usize) -> Vec<Row> {
    let mut rows = Vec::with_capacity(lines.len());
    for (n, line) in lines.iter().enumerate() {
        let len = line.chars().count();
        let mut from = 0;
        while len - from > cols {
            // After the last space that fits, unless that leaves most of the row empty.
            let part = line.chars().skip(from).take(cols).enumerate();
            let space = part
                .filter(|(_, c)| *c == ' ')
                .last()
                .map_or(0, |(i, _)| i + 1);
            let to = from + if space > cols / 2 { space } else { cols };
            rows.push((n, from, to));
            from = to;
        }
        rows.push((n, from, len));
    }
    rows
}

/// The characters `from..to` of a highlighted line.
fn cut(spans: Vec<CodeSpan>, from: usize, to: usize) -> Vec<CodeSpan> {
    let mut at = 0;
    let mut out = Vec::with_capacity(spans.len());
    for mut span in spans {
        let len = span.text.chars().count();
        let (a, b) = (from.max(at), to.min(at + len));
        if a < b {
            if b - a < len {
                span.text = span.text.chars().skip(a - at).take(b - a).collect();
            }
            out.push(span);
        }
        at += len;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wrapped_line_keeps_every_character() {
        let line = "let title = text(arena, \"a long — line\", c.text); // and a note";
        let rows = wrap(&[line, "", "}"], 20);
        assert_eq!(rows.iter().filter(|r| r.1 == 0).count(), 3);
        let shown: String = rows
            .iter()
            .filter(|r| r.0 == 0)
            .flat_map(|r| cut(highlight_single_line(line, Some("rust")), r.1, r.2))
            .map(|s| s.text)
            .collect();
        assert_eq!(shown, line);
    }
}
