//! Pure-Rust RFC-4180 CSV/TSV parser and GPU [`CsvViewer`] table inspector with
//! column type inference, sorting, search filtering, and cell selection.

use std::borrow::Cow;
use std::cmp::Ordering;

use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_mono};

use crate::{BORDER_W, SortDirection};

/// Inferred column scalar type for a [`CsvDocument`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CsvColumnType {
    /// Numeric column (`f64` parseable).
    Number,
    /// Boolean column (`true`/`false`/`yes`/`no`).
    Boolean,
    /// Freeform text column.
    Text,
}

impl CsvColumnType {
    /// Compact pill tag displayed next to each column header.
    #[must_use]
    pub const fn badge(self) -> &'static str {
        match self {
            Self::Number => "NUM",
            Self::Boolean => "BOOL",
            Self::Text => "TXT",
        }
    }
}

/// Parsed tabular CSV/TSV dataset with inferred column types.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CsvDocument {
    /// Header column titles.
    pub headers: Vec<String>,
    /// Data rows (padded or trimmed to match header count).
    pub rows: Vec<Vec<String>>,
    /// Inferred type per column.
    pub column_types: Vec<CsvColumnType>,
    /// Detected or explicitly chosen delimiter character.
    pub delimiter: char,
}

/// Parses `input` into a [`CsvDocument`] using RFC-4180 quoting rules.
///
/// When `delimiter` is `None`, auto-detects among `,`, `;`, and `\t` from the header line.
#[must_use]
pub fn parse_csv(input: &str, delimiter: Option<char>) -> CsvDocument {
    let delim = delimiter.unwrap_or_else(|| detect_csv_delimiter(input));
    let mut records = parse_csv_records(input, delim);
    if records.is_empty() {
        return CsvDocument {
            headers: Vec::new(),
            rows: Vec::new(),
            column_types: Vec::new(),
            delimiter: delim,
        };
    }
    let headers = records.remove(0);
    let col_count = headers.len();
    for row in &mut records {
        row.resize(col_count, String::new());
    }
    let column_types = (0..col_count)
        .map(|col| infer_column_type(&records, col))
        .collect();
    CsvDocument {
        headers,
        rows: records,
        column_types,
        delimiter: delim,
    }
}

fn detect_csv_delimiter(input: &str) -> char {
    let first = input.lines().next().unwrap_or("");
    let commas = first.matches(',').count();
    let semis = first.matches(';').count();
    let tabs = first.matches('\t').count();
    if tabs >= commas && tabs >= semis && tabs > 0 {
        '\t'
    } else if semis > commas {
        ';'
    } else {
        ','
    }
}

fn parse_csv_records(input: &str, delim: char) -> Vec<Vec<String>> {
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut chars = input.chars().peekable();
    let mut in_quotes = false;

    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(ch);
            }
        } else if ch == '"' && field.is_empty() {
            in_quotes = true;
        } else if ch == delim {
            row.push(field.trim().to_string());
            field.clear();
        } else if ch == '\n' {
            row.push(field.trim().to_string());
            field.clear();
            if row.iter().any(|c| !c.is_empty()) {
                records.push(std::mem::take(&mut row));
            } else {
                row.clear();
            }
        } else if ch != '\r' {
            field.push(ch);
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field.trim().to_string());
        if row.iter().any(|c| !c.is_empty()) {
            records.push(row);
        }
    }
    records
}

fn infer_column_type(rows: &[Vec<String>], col: usize) -> CsvColumnType {
    let mut non_empty = 0usize;
    let mut all_num = true;
    let mut all_bool = true;
    for r in rows {
        let cell = r.get(col).map(String::as_str).unwrap_or("").trim();
        if cell.is_empty() {
            continue;
        }
        non_empty += 1;
        let stripped = cell.trim_start_matches(['$', '€', '£']).trim_end_matches('%').replace(',', "");
        if stripped.parse::<f64>().is_err() {
            all_num = false;
        }
        let lower = cell.to_ascii_lowercase();
        if !matches!(lower.as_str(), "true" | "false" | "yes" | "no") {
            all_bool = false;
        }
    }
    if non_empty == 0 {
        CsvColumnType::Text
    } else if all_num {
        CsvColumnType::Number
    } else if all_bool {
        CsvColumnType::Boolean
    } else {
        CsvColumnType::Text
    }
}

/// Active column sort configuration for [`CsvViewer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CsvSort {
    /// Zero-based column index.
    pub column: usize,
    /// Sort direction (`Asc` or `Desc`).
    pub direction: SortDirection,
}

/// Per-instance style overrides for [`CsvViewer`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CsvViewerStyle {
    /// Outer frame background.
    pub bg: Option<Rgba>,
    /// Header & toolbar chrome background.
    pub chrome_bg: Option<Rgba>,
    /// Border hairline colour.
    pub border: Option<Rgba>,
    /// Outer corner radius.
    pub radius: Option<f32>,
}

/// Resolved visual tokens for [`CsvViewer`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedCsvViewerStyle {
    /// Canvas background.
    pub bg: Rgba,
    /// Header chrome background.
    pub chrome_bg: Rgba,
    /// Border hairline colour.
    pub border: Rgba,
    /// Corner radius.
    pub radius: f32,
}

/// Resolves [`CsvViewer`] visual tokens from `theme` and `overrides`.
#[must_use]
pub fn resolve_csv_viewer_style(
    theme: &EayTheme,
    overrides: CsvViewerStyle,
) -> ResolvedCsvViewerStyle {
    let c = &theme.colors;
    ResolvedCsvViewerStyle {
        bg: overrides.bg.unwrap_or(c.canvas),
        chrome_bg: overrides.chrome_bg.unwrap_or(c.surface),
        border: overrides.border.unwrap_or(c.border),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
    }
}

/// Interactive GPU spreadsheet-style CSV/TSV viewer with sort, filter, and cell stats.
#[derive(Debug, Clone)]
pub struct CsvViewer<'a> {
    raw_csv: Cow<'a, str>,
    filename: Option<Cow<'a, str>>,
    delimiter: Option<char>,
    search_query: Cow<'a, str>,
    sort: Option<CsvSort>,
    selected_row: Option<usize>,
    max_rows: usize,
    show_row_numbers: bool,
    on_sort_col_base: Option<ActionId>,
    on_select_row_base: Option<ActionId>,
    on_cycle_delimiter: Option<ActionId>,
    on_copy: Option<ActionId>,
    style: CsvViewerStyle,
}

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
            show_row_numbers: true,
            on_sort_col_base: None,
            on_select_row_base: None,
            on_cycle_delimiter: None,
            on_copy: None,
            style: CsvViewerStyle::default(),
        }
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
    pub const fn on_sort_col_base(mut self, base: ActionId) -> Self {
        self.on_sort_col_base = Some(base);
        self
    }

    /// Base action ID for clicking rows (`base + visible_idx`).
    #[must_use]
    pub const fn on_select_row_base(mut self, base: ActionId) -> Self {
        self.on_select_row_base = Some(base);
        self
    }

    /// Action fired when clicking the delimiter pill.
    #[must_use]
    pub const fn on_cycle_delimiter(mut self, action: ActionId) -> Self {
        self.on_cycle_delimiter = Some(action);
        self
    }

    /// Action fired when clicking the Copy CSV button.
    #[must_use]
    pub const fn on_copy(mut self, action: ActionId) -> Self {
        self.on_copy = Some(action);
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
                    let na = va.trim_start_matches(['$', '€', '£']).trim_end_matches('%').replace(',', "").parse::<f64>().unwrap_or(0.0);
                    let nb = vb.trim_start_matches(['$', '€', '£']).trim_end_matches('%').replace(',', "").parse::<f64>().unwrap_or(0.0);
                    na.partial_cmp(&nb).unwrap_or(Ordering::Equal)
                } else {
                    va.to_ascii_lowercase().cmp(&vb.to_ascii_lowercase())
                };
                if sort.direction == SortDirection::Desc { ord.reverse() } else { ord }
            });
        }

        let delim_label = match doc.delimiter {
            '\t' => "TSV (\\t)",
            ';' => "CSV (;)",
            _ => "CSV (,)",
        };
        let mut delim_pill = div().px(7.0).py(2.5).rounded(theme.radius.sm).bg(c.elevated)
            .border(BORDER_W, c.border).child(text_mono(arena, delim_label, c.text_secondary, 10.0));
        if let Some(act) = self.on_cycle_delimiter {
            delim_pill = delim_pill.on_click(act).hover_bg(c.hover);
        }
        let mut hdr_right = vec![
            text_mono(arena, format!("{} / {} rows · {} cols", indexed.len(), doc.rows.len(), doc.headers.len()), c.text_muted, 10.5),
            delim_pill.build(arena),
        ];
        if let Some(act) = self.on_copy {
            hdr_right.push(
                div().px(7.0).py(2.5).rounded(theme.radius.sm).bg(c.elevated).border(BORDER_W, c.border)
                    .hover_bg(c.hover).on_click(act).child(text_mono(arena, "Copy", c.text, 10.0)).build(arena),
            );
        }
        let toolbar = div().row().w_full().items_center().justify_between().px(12.0).py(8.0)
            .bg(s.chrome_bg).border_bottom(BORDER_W, s.border)
            .children([
                text_medium(arena, self.filename.as_deref().unwrap_or("dataset.csv"), c.text, 12.0),
                div().row().items_center().gap(8.0).children(hdr_right).build(arena),
            ])
            .build(arena);

        // Header row
        let mut hdr_cells = Vec::new();
        if self.show_row_numbers {
            hdr_cells.push(
                div().w(36.0).shrink_0().px(8.0).py(7.0).border_right(BORDER_W, s.border)
                    .child(text_mono(arena, "#", c.text_muted, 10.5)).build(arena),
            );
        }
        for (ci, title) in doc.headers.iter().enumerate() {
            let arrow = match self.sort {
                Some(st) if st.column == ci => if st.direction == SortDirection::Asc { " ^" } else { " v" },
                _ => "",
            };
            let ty = doc.column_types.get(ci).copied().unwrap_or(CsvColumnType::Text);
            let mut cell = div().row().grow(1.0).basis_0().min_w(72.0).items_center().justify_between()
                .gap(4.0).px(8.0).py(7.0).border_right(BORDER_W, s.border.with_alpha(0.55))
                .children([
                    text_medium(arena, format!("{title}{arrow}"), c.text, 11.0),
                    text_mono(arena, ty.badge(), c.text_muted, 9.0),
                ]);
            if let Some(base) = self.on_sort_col_base {
                cell = cell.on_click(base + ci as u64).hover_bg(c.hover);
            }
            hdr_cells.push(cell.build(arena));
        }
        let header_row = div().row().w_full().bg(c.elevated).border_bottom(BORDER_W, s.border).children(hdr_cells).build(arena);

        // Body rows
        let mut body_rows = Vec::new();
        if indexed.is_empty() {
            body_rows.push(
                div().row().w_full().py(22.0).justify_center()
                    .child(text(arena, "No matching CSV rows", c.text_muted, 11.5)).build(arena),
            );
        } else {
            for (vis_idx, (orig_idx, row)) in indexed.iter().take(self.max_rows).enumerate() {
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
                        div().w(36.0).shrink_0().px(8.0).py(6.0).border_right(BORDER_W, s.border.with_alpha(0.6))
                            .child(text_mono(arena, format!("{}", orig_idx + 1), c.text_muted, 10.5)).build(arena),
                    );
                }
                for (ci, val) in row.iter().enumerate() {
                    let ty = doc.column_types.get(ci).copied().unwrap_or(CsvColumnType::Text);
                    let col = match ty {
                        CsvColumnType::Number => Rgba::rgba8(147, 197, 253, 240),
                        CsvColumnType::Boolean => if val.eq_ignore_ascii_case("true") || val.eq_ignore_ascii_case("yes") { c.success } else { c.warning },
                        CsvColumnType::Text => c.text_secondary,
                    };
                    let txt = if ty == CsvColumnType::Number {
                        text_mono(arena, val.as_str(), col, 11.0)
                    } else {
                        text(arena, val.as_str(), col, 11.5)
                    };
                    cells.push(
                        div().row().grow(1.0).basis_0().min_w(72.0).px(8.0).py(6.0)
                            .border_right(BORDER_W, s.border.with_alpha(0.35)).child(txt).build(arena),
                    );
                }
                let mut r_div = div().row().w_full().bg(row_bg).border_bottom(BORDER_W, s.border.with_alpha(0.5)).children(cells);
                if let Some(base) = self.on_select_row_base {
                    r_div = r_div.on_click(base + vis_idx as u64).hover_bg(c.hover);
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
            .children([
                toolbar,
                header_row,
                div().col().w_full().children(body_rows).build(arena),
                footer,
            ])
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_csv_handles_quotes_and_infers_types() {
        let doc = parse_csv("name,score,active\n\"Ada, L.\",98.5,true\nAlan,91.0,false", None);
        assert_eq!(doc.headers, vec!["name", "score", "active"]);
        assert_eq!(doc.rows.len(), 2);
        assert_eq!(doc.rows[0][0], "Ada, L.");
        assert_eq!(
            doc.column_types,
            vec![CsvColumnType::Text, CsvColumnType::Number, CsvColumnType::Boolean]
        );
    }
}
