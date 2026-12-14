//! Pure-Rust recursive JSON parser and interactive collapsible GPU [`JsonViewer`]
//! with syntax-coloured scalar types, search filtering, and JSONPath selection.

use std::borrow::Cow;
use std::collections::HashSet;

use eayui_core::{ActionId, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium, text_mono};

use crate::BORDER_W;

/// Parsed JSON value tree produced by [`parse_json`].
#[derive(Debug, Clone, PartialEq)]
pub enum JsonValue {
    /// JSON `null`.
    Null,
    /// JSON boolean.
    Bool(bool),
    /// JSON numeric literal (stored as raw string for lossless formatting).
    Number(String),
    /// JSON string.
    String(String),
    /// Ordered JSON array.
    Array(Vec<JsonValue>),
    /// Ordered key-value JSON object preserving source key order.
    Object(Vec<(String, JsonValue)>),
}

/// Parses RFC-8259 JSON text into a [`JsonValue`] tree.
pub fn parse_json(input: &str) -> Result<JsonValue, String> {
    let mut p = JsonParser { bytes: input.as_bytes(), pos: 0 };
    p.skip_ws();
    let val = p.parse_value()?;
    p.skip_ws();
    if p.pos < p.bytes.len() {
        return Err(format!("Unexpected trailing token at byte {}", p.pos));
    }
    Ok(val)
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonParser<'a> {
    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn parse_value(&mut self) -> Result<JsonValue, String> {
        self.skip_ws();
        match self.peek() {
            Some(b'{') => self.parse_object(),
            Some(b'[') => self.parse_array(),
            Some(b'"') => self.parse_string().map(JsonValue::String),
            Some(b't') => self.expect_lit(b"true").map(|()| JsonValue::Bool(true)),
            Some(b'f') => self.expect_lit(b"false").map(|()| JsonValue::Bool(false)),
            Some(b'n') => self.expect_lit(b"null").map(|()| JsonValue::Null),
            Some(b'-' | b'0'..=b'9') => self.parse_number().map(JsonValue::Number),
            _ => Err(format!("Unexpected JSON token at byte {}", self.pos)),
        }
    }

    fn expect_lit(&mut self, lit: &[u8]) -> Result<(), String> {
        if self.bytes.get(self.pos..self.pos + lit.len()) == Some(lit) {
            self.pos += lit.len();
            Ok(())
        } else {
            Err(format!("Invalid literal at byte {}", self.pos))
        }
    }

    fn parse_string(&mut self) -> Result<String, String> {
        if self.peek() != Some(b'"') {
            return Err("Expected '\"'".to_string());
        }
        self.pos += 1;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            self.pos += 1;
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    let esc = self.bytes.get(self.pos).copied().ok_or("EOF in escape")?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        _ => out.push(esc as char),
                    }
                }
                _ => out.push(b as char),
            }
        }
        Err("Unterminated string".to_string())
    }

    fn parse_number(&mut self) -> Result<String, String> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        while let Some(b) = self.peek() {
            if matches!(b, b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-') {
                self.pos += 1;
            } else {
                break;
            }
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|e| e.to_string())?
            .to_string();
        if s.is_empty() || s == "-" {
            return Err("Invalid number".to_string());
        }
        Ok(s)
    }

    fn parse_array(&mut self) -> Result<JsonValue, String> {
        self.pos += 1;
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(JsonValue::Array(items));
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(JsonValue::Array(items));
                }
                _ => return Err(format!("Expected ',' or ']' at byte {}", self.pos)),
            }
        }
    }

    fn parse_object(&mut self) -> Result<JsonValue, String> {
        self.pos += 1;
        let mut entries = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(JsonValue::Object(entries));
        }
        loop {
            self.skip_ws();
            let key = self.parse_string()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(format!("Expected ':' at byte {}", self.pos));
            }
            self.pos += 1;
            let val = self.parse_value()?;
            entries.push((key, val));
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(JsonValue::Object(entries));
                }
                _ => return Err(format!("Expected ',' or '}}' at byte {}", self.pos)),
            }
        }
    }
}

/// Per-instance style overrides for [`JsonViewer`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct JsonViewerStyle {
    /// Body background colour.
    pub bg: Option<Rgba>,
    /// Toolbar background colour.
    pub chrome_bg: Option<Rgba>,
    /// Border hairline colour.
    pub border: Option<Rgba>,
    /// Outer corner radius.
    pub radius: Option<f32>,
}

/// Resolved visual tokens for [`JsonViewer`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedJsonViewerStyle {
    /// Body background colour.
    pub bg: Rgba,
    /// Toolbar background colour.
    pub chrome_bg: Rgba,
    /// Border colour.
    pub border: Rgba,
    /// Outer corner radius.
    pub radius: f32,
}

/// Resolves [`JsonViewer`] visual tokens from `theme` and `overrides`.
#[must_use]
pub fn resolve_json_viewer_style(
    theme: &EayTheme,
    overrides: JsonViewerStyle,
) -> ResolvedJsonViewerStyle {
    let c = &theme.colors;
    ResolvedJsonViewerStyle {
        bg: overrides.bg.unwrap_or(c.canvas),
        chrome_bg: overrides.chrome_bg.unwrap_or(c.surface),
        border: overrides.border.unwrap_or(c.border),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
    }
}

/// Flattened visible row produced during JSON tree traversal.
struct FlatRow {
    depth: usize,
    path: String,
    key: Option<String>,
    summary: String,
    value_color: Rgba,
    is_container: bool,
    is_collapsed: bool,
}

/// Interactive collapsible GPU JSON tree inspector with JSONPath selection.
#[derive(Debug, Clone)]
pub struct JsonViewer<'a> {
    raw_json: Cow<'a, str>,
    title: Option<Cow<'a, str>>,
    collapsed_paths: HashSet<String>,
    selected_path: Option<Cow<'a, str>>,
    search_query: Cow<'a, str>,
    on_toggle_row_base: Option<ActionId>,
    on_expand_all: Option<ActionId>,
    on_collapse_all: Option<ActionId>,
    on_copy: Option<ActionId>,
    style: JsonViewerStyle,
}

impl<'a> JsonViewer<'a> {
    /// Creates a new [`JsonViewer`] for raw JSON text.
    #[must_use]
    pub fn new(raw_json: impl Into<Cow<'a, str>>) -> Self {
        Self {
            raw_json: raw_json.into(),
            title: None,
            collapsed_paths: HashSet::new(),
            selected_path: None,
            search_query: Cow::Borrowed(""),
            on_toggle_row_base: None,
            on_expand_all: None,
            on_collapse_all: None,
            on_copy: None,
            style: JsonViewerStyle::default(),
        }
    }

    /// Sets the header title (e.g. `"response.json"`).
    #[must_use]
    pub fn title(mut self, title: impl Into<Cow<'a, str>>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Supplies JSONPath keys (e.g. `"$.metrics"`) that are currently collapsed.
    #[must_use]
    pub fn collapsed_paths(mut self, paths: impl IntoIterator<Item = String>) -> Self {
        self.collapsed_paths = paths.into_iter().collect();
        self
    }

    /// Highlights the active JSONPath row.
    #[must_use]
    pub fn selected_path(mut self, path: Option<impl Into<Cow<'a, str>>>) -> Self {
        self.selected_path = path.map(Into::into);
        self
    }

    /// Filters visible nodes by case-insensitive substring match on key or value.
    #[must_use]
    pub fn search_query(mut self, query: impl Into<Cow<'a, str>>) -> Self {
        self.search_query = query.into();
        self
    }

    /// Base action ID fired when clicking a visible row (`base + row_idx`).
    #[must_use]
    pub const fn on_toggle_row_base(mut self, base: ActionId) -> Self {
        self.on_toggle_row_base = Some(base);
        self
    }

    /// Action fired when clicking Expand All.
    #[must_use]
    pub const fn on_expand_all(mut self, action: ActionId) -> Self {
        self.on_expand_all = Some(action);
        self
    }

    /// Action fired when clicking Collapse All.
    #[must_use]
    pub const fn on_collapse_all(mut self, action: ActionId) -> Self {
        self.on_collapse_all = Some(action);
        self
    }

    /// Action fired when clicking Copy JSON / Copy Path.
    #[must_use]
    pub const fn on_copy(mut self, action: ActionId) -> Self {
        self.on_copy = Some(action);
        self
    }

    /// Applies per-instance visual overrides.
    #[must_use]
    pub const fn style(mut self, style: JsonViewerStyle) -> Self {
        self.style = style;
        self
    }

    /// Returns the flattened visible JSONPath strings for the current collapsed/search state.
    #[must_use]
    pub fn visible_paths(&self, theme: &EayTheme) -> Vec<(String, bool)> {
        let Ok(root) = parse_json(self.raw_json.as_ref()) else {
            return Vec::new();
        };
        let mut rows = Vec::new();
        flatten_json(&root, "$", None, 0, &self.collapsed_paths, theme, &mut rows);
        let q = self.search_query.trim().to_ascii_lowercase();
        rows.into_iter()
            .filter(|r| matches_query(r, &q))
            .map(|r| (r.path, r.is_container))
            .collect()
    }

    /// Emits the GPU [`JsonViewer`] node tree into `arena`.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_json_viewer_style(theme, self.style);
        let c = &theme.colors;

        let tool_btn = |arena: &mut UiArena, lbl: &str, act: Option<ActionId>| {
            let mut b = div()
                .px(7.0)
                .py(2.5)
                .rounded(theme.radius.sm)
                .bg(c.elevated)
                .border(BORDER_W, c.border)
                .child(text_mono(arena, lbl, c.text_secondary, 10.0));
            if let Some(a) = act {
                b = b.on_click(a).hover_bg(c.hover);
            }
            b.build(arena)
        };
        let mut tools = Vec::new();
        if self.on_expand_all.is_some() {
            tools.push(tool_btn(arena, "Expand", self.on_expand_all));
        }
        if self.on_collapse_all.is_some() {
            tools.push(tool_btn(arena, "Collapse", self.on_collapse_all));
        }
        if self.on_copy.is_some() {
            tools.push(tool_btn(arena, "Copy", self.on_copy));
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
                text_medium(arena, self.title.as_deref().unwrap_or("payload.json"), c.text, 12.0),
                div().row().items_center().gap(6.0).children(tools).build(arena),
            ])
            .build(arena);

        let body = match parse_json(self.raw_json.as_ref()) {
            Err(err) => div()
                .row()
                .w_full()
                .p(14.0)
                .child(text_mono(arena, format!("JSON Parse Error: {err}"), c.danger, 11.5))
                .build(arena),
            Ok(root) => {
                let mut rows = Vec::new();
                flatten_json(&root, "$", None, 0, &self.collapsed_paths, theme, &mut rows);
                let q = self.search_query.trim().to_ascii_lowercase();
                let filtered: Vec<FlatRow> =
                    rows.into_iter().filter(|r| matches_query(r, &q)).take(48).collect();
                let mut line_nodes = Vec::with_capacity(filtered.len());
                for (idx, row) in filtered.iter().enumerate() {
                    let is_sel = self.selected_path.as_deref() == Some(row.path.as_str());
                    let indent = 10.0 + (row.depth as f32) * 16.0;
                    let mut parts = Vec::new();
                    let glyph = if row.is_container {
                        if row.is_collapsed { ">" } else { "v" }
                    } else {
                        "·"
                    };
                    parts.push(text_mono(arena, glyph, c.text_muted, 10.5));
                    if let Some(ref k) = row.key {
                        parts.push(text_mono(
                            arena,
                            format!("\"{k}\":"),
                            Rgba::rgba8(165, 180, 252, 245),
                            11.5,
                        ));
                    }
                    parts.push(text_mono(arena, row.summary.as_str(), row.value_color, 11.5));

                    let mut line = div()
                        .row()
                        .w_full()
                        .items_center()
                        .gap(6.0)
                        .pl(indent)
                        .pr(12.0)
                        .py(3.5)
                        .bg(if is_sel { c.accent_subtle } else { Rgba::rgba8(0, 0, 0, 0) })
                        .children(parts);
                    if let Some(base) = self.on_toggle_row_base {
                        line = line.on_click(base + idx as u64).hover_bg(c.hover);
                    }
                    line_nodes.push(line.build(arena));
                }
                if line_nodes.is_empty() {
                    line_nodes.push(
                        div()
                            .row()
                            .w_full()
                            .p(16.0)
                            .justify_center()
                            .child(text(arena, "No matching JSON keys or values", c.text_muted, 11.5))
                            .build(arena),
                    );
                }
                div().col().w_full().py(6.0).children(line_nodes).build(arena)
            }
        };

        let path_lbl = self.selected_path.as_deref().unwrap_or("$");
        let footer = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(12.0)
            .py(6.0)
            .bg(s.chrome_bg)
            .border_top(BORDER_W, s.border)
            .children([
                text_mono(arena, format!("Path: {path_lbl}"), c.text_secondary, 10.5),
                text_mono(arena, "Click container to toggle", c.text_muted, 10.0),
            ])
            .build(arena);

        div()
            .col()
            .w_full()
            .clip()
            .bg(s.bg)
            .border(BORDER_W, s.border)
            .rounded(s.radius)
            .children([toolbar, body, footer])
            .build(arena)
    }
}

fn matches_query(row: &FlatRow, q: &str) -> bool {
    if q.is_empty() {
        return true;
    }
    row.key.as_ref().is_some_and(|k| k.to_ascii_lowercase().contains(q))
        || row.summary.to_ascii_lowercase().contains(q)
        || row.path.to_ascii_lowercase().contains(q)
}

fn flatten_json(
    val: &JsonValue,
    path: &str,
    key: Option<String>,
    depth: usize,
    collapsed: &HashSet<String>,
    theme: &EayTheme,
    out: &mut Vec<FlatRow>,
) {
    let c = &theme.colors;
    match val {
        JsonValue::Null => out.push(FlatRow {
            depth,
            path: path.to_string(),
            key,
            summary: "null".to_string(),
            value_color: c.text_muted,
            is_container: false,
            is_collapsed: false,
        }),
        JsonValue::Bool(b) => out.push(FlatRow {
            depth,
            path: path.to_string(),
            key,
            summary: b.to_string(),
            value_color: if *b { c.success } else { c.warning },
            is_container: false,
            is_collapsed: false,
        }),
        JsonValue::Number(n) => out.push(FlatRow {
            depth,
            path: path.to_string(),
            key,
            summary: n.clone(),
            value_color: Rgba::rgba8(147, 197, 253, 245),
            is_container: false,
            is_collapsed: false,
        }),
        JsonValue::String(s) => out.push(FlatRow {
            depth,
            path: path.to_string(),
            key,
            summary: format!("\"{s}\""),
            value_color: Rgba::rgba8(134, 239, 172, 240),
            is_container: false,
            is_collapsed: false,
        }),
        JsonValue::Array(items) => {
            let is_col = collapsed.contains(path);
            out.push(FlatRow {
                depth,
                path: path.to_string(),
                key,
                summary: format!("[{} items]", items.len()),
                value_color: c.text_muted,
                is_container: true,
                is_collapsed: is_col,
            });
            if !is_col {
                for (i, item) in items.iter().enumerate() {
                    let child_path = format!("{path}[{i}]");
                    flatten_json(item, &child_path, Some(i.to_string()), depth + 1, collapsed, theme, out);
                }
            }
        }
        JsonValue::Object(entries) => {
            let is_col = collapsed.contains(path);
            out.push(FlatRow {
                depth,
                path: path.to_string(),
                key,
                summary: format!("{{{} keys}}", entries.len()),
                value_color: c.text_muted,
                is_container: true,
                is_collapsed: is_col,
            });
            if !is_col {
                for (k, v) in entries {
                    let child_path = format!("{path}.{k}");
                    flatten_json(v, &child_path, Some(k.clone()), depth + 1, collapsed, theme, out);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_json_decodes_nested_object() {
        let v = parse_json(r#"{"ok":true,"count":42,"tags":["gpu","rust"],"meta":null}"#)
            .expect("valid json");
        assert!(matches!(v, JsonValue::Object(ref e) if e.len() == 4));
    }
}
