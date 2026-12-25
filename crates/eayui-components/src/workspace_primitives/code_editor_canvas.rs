//! Code canvases of [`CodeEditor`]: the built-in text field surface and the
//! legacy app-driven per-line renderer.

use super::super::code_highlight::{highlight_single_line, render_code_line_nodes};
use super::super::code_surface::{CodeSurface, code_surface_body};
use super::{CodeEditor, ResolvedCodeEditorStyle};
use crate::BORDER_W;
use eayui_core::Action;
use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div, text_mono, text_no_wrap};

impl CodeEditor<'_> {
    /// Built-in mode: one bound, syntax-coloured text node over the shared surface.
    pub(super) fn field_canvas(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        s: &ResolvedCodeEditorStyle,
        source: &str,
        key: u64,
        lang: Option<&str>,
    ) -> NodeId {
        let c = &theme.colors;
        let font = theme.type_scale.small;
        let txt = text_mono(arena, source, c.text, font);
        crate::text_input::bind_text(arena, theme, key, txt);
        let st = &mut arena.nodes[txt].style;
        (st.min_width, st.flex_grow, st.flex_basis) = (Some(0.0), 1.0, Some(0.0));
        let markers: Vec<(usize, eayui_core::Rgba)> = self
            .diagnostics
            .iter()
            .map(|d| (d.line, if d.is_error { c.danger } else { c.warning }))
            .collect();
        let surface = CodeSurface {
            markers: &markers,
            value: source,
            key,
            txt,
            font,
            language: lang,
            line_numbers: self.line_numbers,
            py: 6.0,
        };
        let body = code_surface_body(arena, theme, surface);
        let mut canvas = div()
            .col()
            .w_full()
            .h(self.height)
            .bg(s.bg)
            .clip()
            .cursor(eayui_core::CursorStyle::Text)
            .on_click(Action::from_id(eayui_core::auto_field_action(key)))
            .accessible(
                eayui_core::Accessible::new(
                    eayui_core::AccessRole::MultilineTextInput,
                    self.filename.as_deref().unwrap_or("Code editor"),
                )
                .value(source)
                .read_only(self.read_only),
            )
            .child(body);
        if let Some(sid) = self.scroll_id {
            canvas = canvas.scroll_y(sid);
        }
        let node = canvas.build(arena);
        if self.scroll_id.is_some() {
            arena.bind_auto_field_scroll(key, node);
        }
        node
    }

    /// Legacy mode: per-line token rows driven by the app's cursor / selection.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn legacy_canvas(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        s: &ResolvedCodeEditorStyle,
        lines: &[&str],
        cur_line: usize,
        cur_col: usize,
        active_lang: Option<&str>,
    ) -> NodeId {
        let c = &theme.colors;
        let line_count = lines.len().max(1);
        let font = theme.type_scale.small;
        let line_h = (font * 1.38).ceil();
        let digits = ((line_count as f32).log10().floor() as usize + 1).max(2);
        let gutter_w = (digits as f32) * 8.0 + 22.0;
        let caret_alpha = if self.focused && !self.read_only {
            if arena.loop_phase(1.05) < 0.58 {
                1.0
            } else {
                0.15
            }
        } else {
            0.0
        };

        let mut row_nodes = Vec::with_capacity(line_count);
        for (idx, line_str) in lines.iter().enumerate() {
            let line_no = idx + 1;
            let is_active = idx == cur_line;
            let diag = self.diagnostics.iter().find(|d| d.line == line_no);
            let spans = highlight_single_line(line_str, active_lang);
            let caret = (is_active && self.focused && !self.read_only).then_some(cur_col);
            let tokens = render_code_line_nodes(arena, theme, &spans, font, caret, caret_alpha);

            let bar_col = if let Some(d) = diag {
                if d.is_error { c.danger } else { c.warning }
            } else if is_active && self.focused {
                c.accent
            } else if is_active {
                c.border_strong
            } else {
                Rgba::rgba8(0, 0, 0, 0)
            };
            let mut parts = vec![div().w(2.0).h(line_h).shrink_0().bg(bar_col).build(arena)];

            if self.line_numbers {
                let mut gutter_kids = Vec::new();
                if let Some(d) = diag {
                    gutter_kids.push(
                        div()
                            .w(6.0)
                            .h(6.0)
                            .shrink_0()
                            .rounded(theme.radius.full)
                            .bg(if d.is_error { c.danger } else { c.warning })
                            .build(arena),
                    );
                }
                let num_col = if is_active { c.text } else { c.text_muted };
                let num_raw = text_mono(
                    arena,
                    format!("{line_no}"),
                    num_col,
                    theme.type_scale.caption,
                );
                gutter_kids.push(text_no_wrap(arena, num_raw));
                parts.push(
                    div()
                        .row()
                        .w(gutter_w)
                        .shrink_0()
                        .pr(8.0)
                        .pl(4.0)
                        .gap(4.0)
                        .justify_end()
                        .items_center()
                        .children(gutter_kids)
                        .build(arena),
                );
                parts.push(
                    div()
                        .w(BORDER_W)
                        .h(line_h)
                        .shrink_0()
                        .bg(s.border.with_alpha(0.55))
                        .build(arena),
                );
            }

            parts.push(
                div()
                    .row()
                    .grow(1.0)
                    .basis_0()
                    .min_w(0.0)
                    .pl(10.0)
                    .pr(12.0)
                    .items_center()
                    .clip()
                    .children(tokens)
                    .build(arena),
            );

            let mut row = div()
                .row()
                .w_full()
                .items_center()
                .py(1.5)
                .hover_bg(c.hover.with_alpha(0.32))
                .children(parts);
            let is_selected = self
                .selection
                .is_some_and(|((sl, _), (el, _))| idx >= sl && idx <= el);
            if is_selected {
                row = row.bg(c.accent.with_alpha(if self.focused { 0.24 } else { 0.14 }));
            } else if let Some(d) = diag {
                let tint = if d.is_error { c.danger } else { c.warning };
                row = row.bg(tint.with_alpha(if is_active { 0.14 } else { 0.08 }));
            } else if is_active {
                row = row.bg(if self.focused {
                    c.accent.with_alpha(0.09)
                } else {
                    c.hover.with_alpha(0.45)
                });
            }
            if let Some(base) = self.on_line_click_base {
                row = row
                    .on_click(Action::from_id(base + idx as ActionId))
                    .accessible(eayui_core::Accessible::new(
                        eayui_core::AccessRole::Button,
                        format!("Line {line_no}"),
                    ));
            } else if let Some(focus_act) = self.on_focus {
                row = row.on_click(Action::from_id(focus_act)).accessible(
                    eayui_core::Accessible::new(
                        eayui_core::AccessRole::Button,
                        format!("Line {line_no}"),
                    ),
                );
            }
            row_nodes.push(row.build(arena));
        }

        let mut canvas = div()
            .col()
            .w_full()
            .h(self.height)
            .py(6.0)
            .bg(s.bg)
            .clip()
            .children(row_nodes);
        if let Some(sid) = self.scroll_id {
            canvas = canvas.scroll_y(sid);
        }
        if let Some(focus_act) = self.on_focus {
            canvas = canvas.on_click(Action::from_id(focus_act)).accessible(
                eayui_core::Accessible::new(
                    eayui_core::AccessRole::MultilineTextInput,
                    self.filename.as_deref().unwrap_or("Code editor"),
                )
                .read_only(self.read_only),
            );
        }
        canvas.build(arena)
    }
}
