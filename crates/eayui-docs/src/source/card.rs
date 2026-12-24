//! The card that shows a source: it scrolls on its own, builds only the lines on screen and
//! wraps long ones, so nothing is cut off on a phone.

use super::Listing;
use crate::DocsApp;
use crate::catalog::COMPONENTS;
use eayui_components::{
    Button, ButtonVariant, CodeSpan, ControlSize, IconKind, VirtualList, highlight_single_line,
    render_code_line_nodes,
};
use eayui_core::{
    Action, CursorStyle, NodeId, UiArena, auto_toggle_action, div, text_medium, text_mono,
    text_no_wrap,
};

const BOUNDS: u64 = 0x50BC_0000;
const GUTTER: f32 = 44.0;
/// Fewer lines than this are not worth hiding.
const WORTH_HIDING: usize = 15;

/// A stretch of a source line that fits the card: `(line, first column, last column)`.
type Row = (usize, usize, usize);

impl DocsApp {
    /// The main part of `code` in a scrolling card, with a button for the rest. `page` tells the scroll positions of different pages apart.
    pub(crate) fn render_source_card(
        &self,
        arena: &mut UiArena,
        page: u64,
        title: &str,
        code: &Listing,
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
        let total = code.full.lines().count();
        let hidden = total.saturating_sub(code.main.lines().count());
        let folds = !code.main.is_empty() && hidden >= WORTH_HIDING;
        let more = key | 1 << 40;
        let short = folds && !arena.auto_bool(more, false);
        let shown = if short { &code.main } else { &code.full };
        let lines: Vec<&str> = shown.lines().collect();
        let rows = wrap(&lines, cols);

        let (label, icon, variant) = if copied {
            ("Copied!", IconKind::Check, ButtonVariant::Primary)
        } else {
            let label = if short { "Copy full code" } else { "Copy code" };
            (label, IconKind::Copy, ButtonVariant::Outline)
        };
        let copy = Button::new(label)
            .leading_icon(icon)
            .variant(variant)
            .size(ControlSize::Sm)
            .on_click(copy)
            .build(arena, t);
        let title = if short {
            format!("{title}  ·  main part, {} of {total} lines", lines.len())
        } else {
            format!("{title}  ·  {total} lines")
        };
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
        let place = key | u64::from(short) << 41;
        let list = VirtualList::new(rows.len(), row_h, height, place, |arena, t, i| {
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
        let mut kids = vec![header];
        if !code.parts.is_empty() {
            kids.push(self.component_links(arena, &code.parts));
        }
        kids.push(list);
        if folds {
            let (label, icon) = if short {
                ("Show helpers and imports", IconKind::ChevronDown)
            } else {
                ("Show the main part only", IconKind::ChevronUp)
            };
            let button = Button::new(label)
                .leading_icon(icon)
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Sm)
                .on_click(Action::from_id(auto_toggle_action(more)))
                .build(arena, t);
            let row = div().row().w_full().justify_center().child(button);
            kids.push(row.build(arena));
        }
        div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .track_bounds(key)
            .children(kids)
            .build(arena)
    }

    /// Links to the pages of the components at `parts` in [`COMPONENTS`].
    fn component_links(&self, arena: &mut UiArena, parts: &[usize]) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let label = text_medium(arena, "Built with", c.text_muted, t.type_scale.caption);
        let mut kids = vec![text_no_wrap(arena, label)];
        for &i in parts {
            let name = COMPONENTS[i].name;
            let name = text_mono(arena, name, c.text, t.type_scale.caption);
            let name = text_no_wrap(arena, name);
            kids.push(
                div()
                    .px(9.0)
                    .py(4.0)
                    .rounded(t.radius.full)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(crate::Msg::SelectComponent(i))
                    .child(name)
                    .build(arena),
            );
        }
        div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .gap(6.0)
            .children(kids)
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
