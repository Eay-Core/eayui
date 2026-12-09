use std::borrow::Cow;

use eayui_core::{EayTheme, NodeId, UiArena, div, text, text_medium};

use crate::BORDER_W;


/// Lightweight semantic [`Table`] primitive with optional caption, headers, and rows.
#[derive(Debug, Clone)]
pub struct Table<'a> {
    headers: Vec<Cow<'a, str>>,
    rows: Vec<Vec<Cow<'a, str>>>,
    caption: Option<Cow<'a, str>>,
}

impl<'a> Table<'a> {
    /// Creates a lightweight [`Table`] with column `headers` and string `rows`.
    #[must_use]
    pub fn new<H, R, C>(
        headers: impl IntoIterator<Item = H>,
        rows: impl IntoIterator<Item = R>,
    ) -> Self
    where
        H: Into<Cow<'a, str>>,
        R: IntoIterator<Item = C>,
        C: Into<Cow<'a, str>>,
    {
        Self {
            headers: headers.into_iter().map(Into::into).collect(),
            rows: rows
                .into_iter()
                .map(|r| r.into_iter().map(Into::into).collect())
                .collect(),
            caption: None,
        }
    }

    /// Sets an optional muted caption beneath the table.
    #[must_use]
    pub fn caption(mut self, caption: impl Into<Cow<'a, str>>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Emits the lightweight table into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let hdr_cells: Vec<NodeId> = self
            .headers
            .iter()
            .map(|h| {
                div()
                    .col()
                    .items_start()
                    .grow(1.0)
                    .basis_0()
                    .min_w(0.0)
                    .px(theme.space.md)
                    .py(theme.space.sm)
                    .child(text_medium(
                        arena,
                        h.as_ref(),
                        c.text_muted,
                        theme.type_scale.caption,
                    ))
                    .build(arena)
            })
            .collect();
        let hdr_row = div()
            .row()
            .w_full()
            .items_center()
            .bg(c.elevated)
            .border(BORDER_W, c.border)
            .children(hdr_cells)
            .build(arena);

        let mut table_rows = vec![hdr_row];
        for r in self.rows {
            let cells: Vec<NodeId> = (0..self.headers.len())
                .map(|i| {
                    let s = r.get(i).map(Cow::as_ref).unwrap_or("");
                    div()
                        .col()
                        .items_start()
                        .grow(1.0)
                        .basis_0()
                        .min_w(0.0)
                        .px(theme.space.md)
                        .py(theme.space.sm)
                        .child(text(arena, s, c.text, theme.type_scale.small))
                        .build(arena)
                })
                .collect();
            table_rows.push(
                div()
                    .row()
                    .w_full()
                    .items_start()
                    .bg(c.surface)
                    .hover_bg(c.hover)
                    .border(BORDER_W, c.border)
                    .children(cells)
                    .build(arena),
            );
        }

        let box_node = div()
            .col()
            .w_full()
            .border(BORDER_W, c.border)
            .rounded(theme.radius.md)
            .clip()
            .children(table_rows)
            .build(arena);

        if let Some(cap) = self.caption {
            let cap_node = text(arena, cap, c.text_muted, theme.type_scale.caption);
            div()
                .col()
                .w_full()
                .items_center()
                .gap(theme.space.xs)
                .children([box_node, cap_node])
                .build(arena)
        } else {
            box_node
        }
    }
}

