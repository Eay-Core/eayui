//! Source editor, live `Typeset` preview, and status footer builders for [`MarkdownEditor`].

use super::markdown_editor::{MarkdownEditor, MarkdownEditorMode};
use crate::typeset::{Typeset, TypesetConfig};
use crate::{Badge, BadgeTone};
use eayui_core::{CursorStyle, EayTheme, NodeId, UiArena, div, text, text_mono, text_no_wrap};

impl<'a> MarkdownEditor<'a> {
    pub(super) fn build_source_pane(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        value: &str,
        auto_key: Option<u64>,
    ) -> NodeId {
        let c = &theme.colors;
        let font: f32 = 12.0;
        let line_h = (font * 1.42).ceil();

        if let Some(k) = auto_key {
            let is_empty = value.is_empty();
            let display = if is_empty { self.placeholder } else { value };
            // Non-empty: the bound node is transparent; `built_in_lines` paints the text.
            let fg = if is_empty {
                c.text_muted
            } else {
                c.text.with_alpha(0.0)
            };
            let txt = text_mono(arena, display, fg, font);
            arena.nodes[txt].style.min_width = Some(0.0);
            arena.nodes[txt].style.flex_grow = 1.0;
            arena.nodes[txt].style.flex_basis = Some(0.0);
            if !is_empty {
                crate::text_input::bind_text(arena, theme, k, txt);
            }
            let content = if is_empty && arena.focused_auto_field() == Some(k) {
                let caret = div()
                    .w(2.0)
                    .h(font + 2.0)
                    .shrink_0()
                    .bg(c.focus_ring)
                    .rounded(1.0)
                    .build(arena);
                div()
                    .row()
                    .w_full()
                    .min_w(0.0)
                    .items_center()
                    .gap(2.0)
                    .children([caret, txt])
                    .build(arena)
            } else {
                div()
                    .row()
                    .w_full()
                    .min_w(0.0)
                    .items_start()
                    .child(txt)
                    .build(arena)
            };
            let inner = if is_empty {
                div()
                    .col()
                    .w_full()
                    .min_w(0.0)
                    .shrink_0()
                    .px(14.0)
                    .py(12.0)
                    .child(content)
                    .build(arena)
            } else {
                crate::workspace_primitives::code_surface_body(
                    arena,
                    theme,
                    crate::workspace_primitives::CodeSurface {
                        value,
                        key: k,
                        txt,
                        font,
                        language: Some("md"),
                        line_numbers: self.show_line_numbers,
                        py: 12.0,
                        markers: &[],
                    },
                )
            };
            let mut pane = div()
                .col()
                .grow(1.0)
                .basis_0()
                .min_w(0.0)
                .bg(c.canvas)
                .cursor(CursorStyle::Text)
                .on_click(self.on_focus);
            if let Some((src_scroll, _)) = self.scroll_ids {
                pane = pane.h_full().min_h(0.0).clip().scroll_y(src_scroll);
            } else {
                pane = pane.min_h(self.min_height).clip();
            }
            let pane = pane.child(inner).build(arena);
            if self.scroll_ids.is_some() {
                arena.bind_auto_field_scroll(k, pane);
            }
            return pane;
        }

        let caret_alpha = if self.focused {
            if arena.loop_phase(1.05) < 0.58 {
                1.0
            } else {
                0.15
            }
        } else {
            0.0
        };

        let content_nodes: Vec<NodeId> = if value.is_empty() && !self.focused {
            vec![
                div()
                    .row()
                    .w_full()
                    .px(12.0)
                    .py(6.0)
                    .child(text(arena, self.placeholder, c.text_muted, 12.5))
                    .build(arena),
            ]
        } else {
            let raw_lines: Vec<&str> = value
                .split('\n')
                .map(|l| l.strip_suffix('\r').unwrap_or(l))
                .collect();
            let last_idx = raw_lines.len().saturating_sub(1);
            raw_lines
                .iter()
                .enumerate()
                .map(|(idx, line)| {
                    let is_active = idx == last_idx;
                    let spans = crate::highlight_single_line(line, Some("md"));
                    let caret = (is_active && self.focused).then_some(line.chars().count());
                    let tokens = crate::render_code_line_nodes(
                        arena,
                        theme,
                        &spans,
                        font,
                        caret,
                        caret_alpha,
                    );
                    let code = div()
                        .row()
                        .wrap()
                        .grow(1.0)
                        .basis_0()
                        .min_w(0.0)
                        .pl(if self.show_line_numbers { 10.0 } else { 14.0 })
                        .pr(12.0)
                        .items_center()
                        .children(tokens)
                        .build(arena);

                    let mut row_kids = Vec::with_capacity(3);
                    if self.show_line_numbers {
                        let num_col = if is_active && self.focused {
                            c.text
                        } else {
                            c.text_muted
                        };
                        let num_raw = text_mono(arena, format!("{}", idx + 1), num_col, 11.0);
                        let num_lbl = text_no_wrap(arena, num_raw);
                        let num = div()
                            .row()
                            .w(32.0)
                            .h(line_h)
                            .shrink_0()
                            .pr(8.0)
                            .justify_end()
                            .items_center()
                            .child(num_lbl)
                            .build(arena);
                        let sep = div()
                            .w(1.0)
                            .h(line_h)
                            .shrink_0()
                            .bg(c.border.with_alpha(0.55))
                            .build(arena);
                        row_kids.push(num);
                        row_kids.push(sep);
                    }
                    row_kids.push(code);

                    let mut row = div()
                        .row()
                        .w_full()
                        .shrink_0()
                        .items_start()
                        .py(2.0)
                        .children(row_kids);
                    if is_active && self.focused {
                        row = row.bg(c.accent.with_alpha(0.10));
                    }
                    row.build(arena)
                })
                .collect()
        };

        let inner = div()
            .col()
            .w_full()
            .shrink_0()
            .py(10.0)
            .children(content_nodes)
            .build(arena);

        let mut pane = div()
            .col()
            .grow(1.0)
            .basis_0()
            .min_w(0.0)
            .bg(c.canvas)
            .cursor(CursorStyle::Text)
            .on_click(self.on_focus);
        if let Some((src_scroll, _)) = self.scroll_ids {
            pane = pane.h_full().min_h(0.0).clip().scroll_y(src_scroll);
        } else {
            pane = pane.min_h(self.min_height);
        }
        pane.child(inner).build(arena)
    }

    pub(super) fn build_preview_pane(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        value: &str,
        is_document: bool,
    ) -> NodeId {
        let c = &theme.colors;
        let cfg = self.typeset_config.unwrap_or_else(|| {
            if is_document {
                TypesetConfig::docs()
            } else {
                TypesetConfig::compact()
            }
        });
        let pad = if is_document { 22.0 } else { 16.0 };
        let rendered = if value.trim().is_empty() {
            text(arena, "Nothing to preview yet.", c.text_muted, 13.0)
        } else {
            Typeset::markdown(value).config(cfg).build(arena, theme)
        };
        let inner = div()
            .col()
            .w_full()
            .shrink_0()
            .p(pad)
            .child(rendered)
            .build(arena);

        let mut pane = div().col().grow(1.0).basis_0().min_w(0.0).bg(c.surface);
        if let Some((_, prev_scroll)) = self.scroll_ids {
            pane = pane.h_full().min_h(0.0).clip().scroll_y(prev_scroll);
        } else {
            pane = pane.min_h(self.min_height);
        }
        pane.child(inner).build(arena)
    }

    pub(super) fn build_footer(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        value: &str,
    ) -> NodeId {
        let c = &theme.colors;
        let words = value.split_whitespace().count();
        let chars = value.chars().count();
        let read_mins = (words + 199).div_ceil(200).max(1);
        let line_count = value.split('\n').count().max(1);
        let last_col = value
            .split('\n')
            .next_back()
            .map_or(0, |l| l.chars().count())
            + 1;

        let (status_lbl, status_tone) = if self.mode == MarkdownEditorMode::Preview {
            ("PREVIEW", BadgeTone::Neutral)
        } else if self.focused {
            ("INSERT", BadgeTone::Accent)
        } else {
            ("CLICK TO EDIT", BadgeTone::Neutral)
        };

        let mut left_kids = vec![Badge::new(status_lbl).tone(status_tone).build(arena, theme)];
        if self.mode != MarkdownEditorMode::Preview {
            let pos_raw = text_mono(
                arena,
                format!("Ln {line_count}, Col {last_col}"),
                c.text_muted,
                11.0,
            );
            left_kids.push(text_no_wrap(arena, pos_raw));
        }

        let stats = Badge::new(format!(
            "{words} words · {chars} chars · ~{read_mins}m read"
        ))
        .tone(BadgeTone::Neutral)
        .build(arena, theme);

        div()
            .row()
            .wrap()
            .w_full()
            .shrink_0()
            .items_center()
            .justify_between()
            .gap(8.0)
            .px(12.0)
            .py(7.0)
            .bg(c.elevated)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children(left_kids)
                    .build(arena),
                stats,
            ])
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::super::markdown_editor::{MarkdownEditor, MarkdownEditorMode};
    use eayui_core::{AUTO_ACTION, EayTheme, UiArena};

    #[test]
    fn built_in_editor_toolbar_formats_its_own_field() {
        let t = EayTheme::dark();
        let mut arena = UiArena::default();
        let _ = MarkdownEditor::new("hi", MarkdownEditorMode::Write, AUTO_ACTION, 100, 200)
            .build(&mut arena, &t);
        let clicks: Vec<u64> = arena.nodes.iter().filter_map(|n| n.on_click).collect();
        assert!(
            !clicks.iter().any(|a| (200..208).contains(a)),
            "no app insert actions"
        );
        let bold = clicks
            .iter()
            .copied()
            .filter(|a| a >> 48 == 0xA0F5)
            .nth(1)
            .expect("B button");
        assert!(arena.auto_field_wrap_apply(bold));
        let changes = arena.take_auto_field_changes();
        assert_eq!(changes.len(), 1);
        assert_eq!(
            changes[0].1, "hi****",
            "caret sits between the inserted pair"
        );
    }
}
