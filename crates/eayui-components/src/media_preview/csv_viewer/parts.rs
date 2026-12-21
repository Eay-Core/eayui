//! Continuation of `csv_viewer.rs` (split to stay under 600 lines).

use super::*;
use eayui_core::{AccessRole, AccessSort, Accessible, Action};

impl<'a> CsvViewer<'a> {
    /// Creates a new [`CsvViewer`] from raw CSV/TSV text.
    #[must_use]
    pub fn new(raw_csv: impl Into<Cow<'a, str>>) -> Self {
        Self {
            raw_csv: raw_csv.into(),
            filename: None,
            delimiter: None,
            search_query: Cow::Borrowed(""),
            sort: None,
            selected_row: None,
            max_rows: 14,
            scroll_id: None,
            show_row_numbers: true,
            on_sort_col_base: None,
            on_select_row_base: None,
            on_cycle_delimiter: None,
            on_copy: None,
            style: CsvViewerStyle::default(),
        }
    }

    /// Renders every matching row inside a vertical scroll area `max_rows` rows tall, instead of
    /// truncating. Pass a stable, unique `ScrollId`.
    #[must_use]
    pub fn scroll_y(mut self, id: eayui_core::ScrollId) -> Self {
        self.scroll_id = Some(id);
        self
    }

    /// Sets the filename shown in the top toolbar (e.g. `"metrics_q4.csv"`).
    #[must_use]
    pub fn filename(mut self, name: impl Into<Cow<'a, str>>) -> Self {
        self.filename = Some(name.into());
        self
    }

    /// Forces a specific delimiter instead of auto-detection.
    #[must_use]
    pub const fn delimiter(mut self, delim: Option<char>) -> Self {
        self.delimiter = delim;
        self
    }

    /// Filters visible rows by case-insensitive substring match across all cells.
    #[must_use]
    pub fn search_query(mut self, q: impl Into<Cow<'a, str>>) -> Self {
        self.search_query = q.into();
        self
    }

    /// Applies column sorting.
    #[must_use]
    pub const fn sort(mut self, sort: Option<CsvSort>) -> Self {
        self.sort = sort;
        self
    }

    /// Highlights the selected data row index.
    #[must_use]
    pub const fn selected_row(mut self, row: Option<usize>) -> Self {
        self.selected_row = row;
        self
    }

    /// Limits rendered visible rows (default `14`).
    #[must_use]
    pub fn max_rows(mut self, max: usize) -> Self {
        self.max_rows = max.max(1);
        self
    }

    /// Toggles the leading `#` row-index gutter column.
    #[must_use]
    pub const fn show_row_numbers(mut self, show: bool) -> Self {
        self.show_row_numbers = show;
        self
    }

    /// Base action ID for clicking column headers to sort (`base + col_idx`).
    #[must_use]
    pub fn on_sort_col<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_sort_col_base = Some(eayui_core::indexed(make));
        self
    }

    /// Base action ID for clicking rows (`base + visible_idx`).
    #[must_use]
    pub fn on_select_row<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_select_row_base = Some(eayui_core::indexed(make));
        self
    }

    /// Action fired when clicking the delimiter pill.
    #[must_use]
    pub fn on_cycle_delimiter(mut self, action: impl Into<eayui_core::Action>) -> Self {
        self.on_cycle_delimiter = Some(action.into().id());
        self
    }

    /// Action fired when clicking the Copy CSV button.
    #[must_use]
    pub fn on_copy(mut self, action: impl Into<eayui_core::Action>) -> Self {
        self.on_copy = Some(action.into().id());
        self
    }

    /// Applies per-instance visual overrides.
    #[must_use]
    pub const fn style(mut self, style: CsvViewerStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the GPU [`CsvViewer`] node tree into `arena`.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_csv_viewer_style(theme, self.style);
        let c = &theme.colors;
        let doc = parse_csv(self.raw_csv.as_ref(), self.delimiter);
        let q = self.search_query.trim().to_ascii_lowercase();

        let mut indexed: Vec<(usize, &Vec<String>)> = doc
            .rows
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                q.is_empty() || r.iter().any(|cell| cell.to_ascii_lowercase().contains(&q))
            })
            .collect();

        if let Some(sort) = self.sort
            && sort.column < doc.headers.len()
        {
            let col = sort.column;
            let is_num = doc.column_types.get(col) == Some(&CsvColumnType::Number);
            indexed.sort_by(|(_, a), (_, b)| {
                let va = a.get(col).map(String::as_str).unwrap_or("");
                let vb = b.get(col).map(String::as_str).unwrap_or("");
                let ord = if is_num {
                    let na = va
                        .trim_start_matches(['$', '€', '£'])
                        .trim_end_matches('%')
                        .replace(',', "")
                        .parse::<f64>()
                        .unwrap_or(0.0);
                    let nb = vb
                        .trim_start_matches(['$', '€', '£'])
                        .trim_end_matches('%')
                        .replace(',', "")
                        .parse::<f64>()
                        .unwrap_or(0.0);
                    na.partial_cmp(&nb).unwrap_or(Ordering::Equal)
                } else {
                    va.to_ascii_lowercase().cmp(&vb.to_ascii_lowercase())
                };
                if sort.direction == SortDirection::Desc {
                    ord.reverse()
                } else {
                    ord
                }
            });
        }

        let delim_label = match doc.delimiter {
            '\t' => "TSV (\\t)",
            ';' => "CSV (;)",
            _ => "CSV (,)",
        };
        let mut delim_pill = div()
            .px(7.0)
            .py(2.5)
            .rounded(theme.radius.sm)
            .bg(c.elevated)
            .border(BORDER_W, c.border)
            .child(text_mono(arena, delim_label, c.text_secondary, 10.0));
        if let Some(act) = self.on_cycle_delimiter {
            delim_pill = delim_pill
                .on_click(Action::from_id(act))
                .hover_bg(c.hover)
                .accessible(Accessible::new(
                    AccessRole::Button,
                    format!("Cycle delimiter ({delim_label})"),
                ));
        }
        let mut hdr_right = vec![
            text_mono(
                arena,
                format!(
                    "{} / {} rows · {} cols",
                    indexed.len(),
                    doc.rows.len(),
                    doc.headers.len()
                ),
                c.text_muted,
                10.5,
            ),
            delim_pill.build(arena),
        ];
        if let Some(act) = self.on_copy {
            hdr_right.push(
                div()
                    .px(7.0)
                    .py(2.5)
                    .rounded(theme.radius.sm)
                    .bg(c.elevated)
                    .border(BORDER_W, c.border)
                    .hover_bg(c.hover)
                    .on_click(Action::from_id(act))
                    .accessible(Accessible::new(AccessRole::Button, "Copy CSV"))
                    .child(text_mono(arena, "Copy", c.text, 10.0))
                    .build(arena),
            );
        }
        let toolbar = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(12.0)
            .py(8.0)
            .bg(s.chrome_bg)
            .border_bottom(BORDER_W, s.border)
            .children([
                text_medium(
                    arena,
                    self.filename.as_deref().unwrap_or("dataset.csv"),
                    c.text,
                    12.0,
                ),
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .children(hdr_right)
                    .build(arena),
            ])
            .build(arena);

        // Header row
        let mut hdr_cells = Vec::new();
        if self.show_row_numbers {
            hdr_cells.push(
                div()
                    .w(36.0)
                    .shrink_0()
                    .px(8.0)
                    .py(7.0)
                    .border_right(BORDER_W, s.border)
                    .child(text_mono(arena, "#", c.text_muted, 10.5))
                    .build(arena),
            );
        }
        for (ci, title) in doc.headers.iter().enumerate() {
            let arrow = match self.sort {
                Some(st) if st.column == ci => {
                    if st.direction == SortDirection::Asc {
                        " ^"
                    } else {
                        " v"
                    }
                }
                _ => "",
            };
            let ty = doc
                .column_types
                .get(ci)
                .copied()
                .unwrap_or(CsvColumnType::Text);
            let mut hdr_info = Accessible::new(
                AccessRole::ColumnHeader,
                if title.is_empty() {
                    format!("Column {}", ci + 1)
                } else {
                    title.clone()
                },
            );
            if let Some(st) = self.sort
                && st.column == ci
            {
                hdr_info = hdr_info.sort(if st.direction == SortDirection::Asc {
                    AccessSort::Ascending
                } else {
                    AccessSort::Descending
                });
            }
            let mut cell = div()
                .row()
                .grow(1.0)
                .basis_0()
                .min_w(72.0)
                .items_center()
                .justify_between()
                .gap(4.0)
                .px(8.0)
                .py(7.0)
                .border_right(BORDER_W, s.border.with_alpha(0.55))
                .accessible(hdr_info)
                .children([
                    text_medium(arena, format!("{title}{arrow}"), c.text, 11.0),
                    text_mono(arena, ty.badge(), c.text_muted, 9.0),
                ]);
            if let Some(base) = self.on_sort_col_base {
                cell = cell
                    .on_click(Action::from_id(base + ci as u64))
                    .hover_bg(c.hover);
            }
            hdr_cells.push(cell.build(arena));
        }
        let header_row = div()
            .row()
            .w_full()
            .bg(c.elevated)
            .border_bottom(BORDER_W, s.border)
            .children(hdr_cells)
            .build(arena);

        // Body rows
        let mut body_rows = Vec::new();
        if indexed.is_empty() {
            body_rows.push(
                div()
                    .row()
                    .w_full()
                    .py(22.0)
                    .justify_center()
                    .child(text(arena, "No matching CSV rows", c.text_muted, 11.5))
                    .build(arena),
            );
        } else {
            for (vis_idx, (orig_idx, row)) in indexed
                .iter()
                .take(if self.scroll_id.is_some() {
                    usize::MAX
                } else {
                    self.max_rows
                })
                .enumerate()
            {
                let row_bg = if self.selected_row == Some(vis_idx) {
                    c.accent_subtle
                } else if vis_idx % 2 == 1 {
                    s.chrome_bg.with_alpha(0.45)
                } else {
                    s.bg
                };
                let mut cells = Vec::new();
                if self.show_row_numbers {
                    cells.push(
                        div()
                            .w(36.0)
                            .shrink_0()
                            .px(8.0)
                            .py(6.0)
                            .border_right(BORDER_W, s.border.with_alpha(0.6))
                            .child(text_mono(
                                arena,
                                format!("{}", orig_idx + 1),
                                c.text_muted,
                                10.5,
                            ))
                            .build(arena),
                    );
                }
                for (ci, val) in row.iter().enumerate() {
                    let ty = doc
                        .column_types
                        .get(ci)
                        .copied()
                        .unwrap_or(CsvColumnType::Text);
                    let col = match ty {
                        CsvColumnType::Number => Rgba::rgba8(147, 197, 253, 240),
                        CsvColumnType::Boolean => {
                            if val.eq_ignore_ascii_case("true") || val.eq_ignore_ascii_case("yes") {
                                c.success
                            } else {
                                c.warning
                            }
                        }
                        CsvColumnType::Text => c.text_secondary,
                    };
                    let txt = if ty == CsvColumnType::Number {
                        text_mono(arena, val.as_str(), col, 11.0)
                    } else {
                        text(arena, val.as_str(), col, 11.5)
                    };
                    cells.push(
                        div()
                            .row()
                            .grow(1.0)
                            .basis_0()
                            .min_w(72.0)
                            .px(8.0)
                            .py(6.0)
                            .border_right(BORDER_W, s.border.with_alpha(0.35))
                            .child(txt)
                            .build(arena),
                    );
                }
                let mut r_div = div()
                    .row()
                    .w_full()
                    .bg(row_bg)
                    .border_bottom(BORDER_W, s.border.with_alpha(0.5))
                    .accessible(
                        Accessible::new(AccessRole::Row, format!("Row {}", orig_idx + 1))
                            .selected(self.selected_row == Some(vis_idx)),
                    )
                    .children(cells);
                if let Some(base) = self.on_select_row_base {
                    r_div = r_div
                        .on_click(Action::from_id(base + vis_idx as u64))
                        .hover_bg(c.hover);
                }
                body_rows.push(r_div.build(arena));
            }
        }

        // Selected-row inspector footer
        let footer_text = if let Some(sel) = self.selected_row.and_then(|i| indexed.get(i)) {
            let preview: Vec<String> = doc
                .headers
                .iter()
                .zip(sel.1.iter())
                .take(4)
                .map(|(h, v)| format!("{h}: {v}"))
                .collect();
            format!("Row #{}  ·  {}", sel.0 + 1, preview.join("  |  "))
        } else {
            "Click any column header to sort or click a row to inspect values".to_string()
        };
        let footer = div()
            .row()
            .w_full()
            .px(12.0)
            .py(6.0)
            .bg(s.chrome_bg)
            .child(text_mono(arena, footer_text, c.text_muted, 10.5))
            .build(arena);

        div()
            .col()
            .w_full()
            .clip()
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .accessible(Accessible::new(
                AccessRole::Table,
                self.filename.as_deref().unwrap_or("dataset.csv"),
            ))
            .children([
                toolbar,
                header_row,
                {
                    let body = div().col().w_full().children(body_rows);
                    match self.scroll_id {
                        Some(id) => body.max_h(self.max_rows as f32 * CSV_ROW_H).scroll_y(id),
                        None => body,
                    }
                    .build(arena)
                },
                footer,
            ])
            .build(arena)
    }
}
