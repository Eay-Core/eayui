//! Pure-Rust RFC-4180 CSV/TSV parser and GPU [`CsvViewer`] table inspector with
//! column type inference, sorting, search filtering, and cell selection.

use std::borrow::Cow;
use std::cmp::Ordering;

use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_mono};

use crate::{BORDER_W, SortDirection};

mod parts;
#[allow(unused_imports)]
pub(crate) use parts::*;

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
        let stripped = cell
            .trim_start_matches(['$', '€', '£'])
            .trim_end_matches('%')
            .replace(',', "");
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

/// Approximate rendered height of one body row (6px padding top/bottom + text + border).
const CSV_ROW_H: f32 = 27.0;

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
    scroll_id: Option<eayui_core::ScrollId>,
    show_row_numbers: bool,
    on_sort_col_base: Option<ActionId>,
    on_select_row_base: Option<ActionId>,
    on_cycle_delimiter: Option<ActionId>,
    on_copy: Option<ActionId>,
    style: CsvViewerStyle,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_csv_handles_quotes_and_infers_types() {
        let doc = parse_csv(
            "name,score,active\n\"Ada, L.\",98.5,true\nAlan,91.0,false",
            None,
        );
        assert_eq!(doc.headers, vec!["name", "score", "active"]);
        assert_eq!(doc.rows.len(), 2);
        assert_eq!(doc.rows[0][0], "Ada, L.");
        assert_eq!(
            doc.column_types,
            vec![
                CsvColumnType::Text,
                CsvColumnType::Number,
                CsvColumnType::Boolean
            ]
        );
    }
}
