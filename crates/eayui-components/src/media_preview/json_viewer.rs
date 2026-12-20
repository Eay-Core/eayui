//! Pure-Rust recursive JSON parser and interactive collapsible GPU [`JsonViewer`]
//! with syntax-coloured scalar types, search filtering, and JSONPath selection.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use eayui_core::{
    Action, ActionId, EayTheme, NodeId, Rgba, UiArena, auto_toggle_action, div, text, text_mono,
};

use crate::BORDER_W;
use crate::auto;

mod parser;
mod parts;
mod render;

pub use parser::{JsonValue, parse_json};
#[allow(unused_imports)]
pub(crate) use parts::*;
use render::{render_footer, render_row, render_toolbar};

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

/// Rows shown without scrolling; also the scroll viewport height in rows.
const JSON_MAX_ROWS: usize = 48;
/// Approximate rendered height of one tree row.
const JSON_ROW_H: f32 = 24.0;

/// Interactive collapsible GPU JSON tree inspector with JSONPath selection.
///
/// Works out of the box in uncontrolled mode (no action IDs required — clicking
/// containers folds/unfolds them and clicking leaves inspects their JSONPath via
/// `UiArena` auto-state), or in controlled mode when `on_toggle_row`
/// is supplied.
#[derive(Debug, Clone)]
pub struct JsonViewer<'a> {
    raw_json: Cow<'a, str>,
    title: Option<Cow<'a, str>>,
    collapsed_paths: HashSet<String>,
    selected_path: Option<Cow<'a, str>>,
    search_query: Cow<'a, str>,
    show_line_numbers: bool,
    copied: bool,
    copied_path: bool,
    scroll_id: Option<eayui_core::ScrollId>,
    on_toggle_row_base: Option<ActionId>,
    on_expand_all: Option<ActionId>,
    on_collapse_all: Option<ActionId>,
    on_copy: Option<ActionId>,
    on_copy_path: Option<ActionId>,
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
            show_line_numbers: true,
            copied: false,
            copied_path: false,
            scroll_id: None,
            on_toggle_row_base: None,
            on_expand_all: None,
            on_collapse_all: None,
            on_copy: None,
            on_copy_path: None,
            style: JsonViewerStyle::default(),
        }
    }

    /// Renders every visible tree row inside a scroll area 48 rows tall, instead of
    /// truncating at 48 rows. Pass a stable, unique `ScrollId`.
    #[must_use]
    pub fn scroll_y(mut self, id: eayui_core::ScrollId) -> Self {
        self.scroll_id = Some(id);
        self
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

    /// Toggles the monospace line-number gutter (enabled by default).
    #[must_use]
    pub const fn show_line_numbers(mut self, show: bool) -> Self {
        self.show_line_numbers = show;
        self
    }

    /// Displays temporary `"Copied"` check feedback on the toolbar Copy button.
    #[must_use]
    pub const fn copied(mut self, copied: bool) -> Self {
        self.copied = copied;
        self
    }

    /// Displays temporary `"Path Copied"` check feedback on the footer Copy Path button.
    #[must_use]
    pub const fn copied_path(mut self, copied: bool) -> Self {
        self.copied_path = copied;
        self
    }

    /// Base action ID fired when clicking a visible row (`base + row_idx`).
    #[must_use]
    pub fn on_toggle_row<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_toggle_row_base = Some(eayui_core::indexed(make));
        self
    }

    /// Action fired when clicking Expand All.
    #[must_use]
    pub fn on_expand_all(mut self, action: impl Into<Action>) -> Self {
        self.on_expand_all = Some(action.into().id());
        self
    }

    /// Action fired when clicking Collapse All.
    #[must_use]
    pub fn on_collapse_all(mut self, action: impl Into<Action>) -> Self {
        self.on_collapse_all = Some(action.into().id());
        self
    }

    /// Action fired when clicking Copy JSON in the toolbar.
    #[must_use]
    pub fn on_copy(mut self, action: impl Into<Action>) -> Self {
        self.on_copy = Some(action.into().id());
        self
    }

    /// Action fired when clicking Copy Path in the inspector footer.
    #[must_use]
    pub fn on_copy_path(mut self, action: impl Into<Action>) -> Self {
        self.on_copy_path = Some(action.into().id());
        self
    }

    /// Applies per-instance visual overrides.
    #[must_use]
    pub const fn style(mut self, style: JsonViewerStyle) -> Self {
        self.style = style;
        self
    }

    /// Returns all non-root container JSONPath strings (objects & arrays) in the document.
    ///
    /// Useful for implementing a `Collapse All` action without hardcoding key paths.
    #[must_use]
    pub fn all_container_paths(&self) -> Vec<String> {
        let Ok(root) = parse_json(self.raw_json.as_ref()) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        collect_container_paths(&root, "$", &mut out);
        out
    }

    /// Returns the flattened visible JSONPath strings for the current collapsed/search state.
    #[must_use]
    pub fn visible_paths(&self, theme: &EayTheme) -> Vec<(String, bool)> {
        let Ok(root) = parse_json(self.raw_json.as_ref()) else {
            return Vec::new();
        };
        let q = self.search_query.trim().to_ascii_lowercase();
        let mut rows = Vec::new();
        flatten_json(
            &root,
            "$",
            None,
            false,
            0,
            &self.collapsed_paths,
            !q.is_empty(),
            theme,
            &mut rows,
        );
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
        let pal = JsonSyntaxPalette::from_theme(theme);
        let q = self.search_query.trim().to_ascii_lowercase();
        let is_filtered = !q.is_empty();
        let uncontrolled = auto::is_auto(self.on_toggle_row_base);

        let parsed = parse_json(self.raw_json.as_ref());
        let mut node_count = 0usize;
        let mut active_path = self.selected_path.as_deref().unwrap_or("$").to_string();
        let mut active_kind: Option<&'static str> = None;

        let body = match parsed {
            Err(err) => div()
                .row()
                .w_full()
                .p(14.0)
                .child(text_mono(
                    arena,
                    format!("JSON Parse Error: {err}"),
                    c.danger,
                    11.5,
                ))
                .build(arena),
            Ok(root) => {
                let mut effective_collapsed = self.collapsed_paths.clone();
                let mut auto_fold_actions: HashMap<String, ActionId> = HashMap::new();
                let mut auto_sel: Option<(u64, i64)> = None;

                if uncontrolled {
                    let root_k = auto::key(
                        arena,
                        ("json-viewer", self.title.as_deref(), self.raw_json.as_ref()),
                    );
                    let mut containers = Vec::new();
                    collect_container_paths(&root, "$", &mut containers);
                    for path in std::iter::once("$".to_string()).chain(containers) {
                        let init = self.collapsed_paths.contains(&path);
                        let ck = auto::key(arena, ("json-fold", root_k, &path));
                        auto_fold_actions.insert(path.clone(), auto_toggle_action(ck));
                        if arena.auto_bool(ck, init) {
                            effective_collapsed.insert(path);
                        } else {
                            effective_collapsed.remove(&path);
                        }
                    }
                    let mut sel = 0i64;
                    let sel_k = auto::int(
                        arena,
                        &mut sel,
                        0,
                        i64::from(u16::MAX),
                        ("json-sel", root_k),
                    );
                    auto_sel = Some((sel_k, sel));
                }

                let mut rows = Vec::new();
                flatten_json(
                    &root,
                    "$",
                    None,
                    false,
                    0,
                    &effective_collapsed,
                    is_filtered,
                    theme,
                    &mut rows,
                );
                let filtered: Vec<FlatRow> = rows
                    .into_iter()
                    .filter(|r| matches_query(r, &q))
                    .take(if self.scroll_id.is_some() {
                        usize::MAX
                    } else {
                        JSON_MAX_ROWS
                    })
                    .collect();
                node_count = filtered.len();

                if let Some((_, sel)) = auto_sel
                    && sel > 0
                    && let Some(row) = filtered.get((sel - 1) as usize)
                {
                    active_path = row.path.clone();
                    active_kind = Some(row.value_kind);
                } else if let Some(row) = filtered.iter().find(|r| r.path == active_path) {
                    active_kind = Some(row.value_kind);
                }

                let mut line_nodes = Vec::with_capacity(filtered.len());
                for (idx, row) in filtered.iter().enumerate() {
                    let is_sel = active_path == row.path;
                    let click_action = if let Some((sel_k, _)) = auto_sel {
                        if row.is_container {
                            auto_fold_actions.get(&row.path).copied()
                        } else {
                            Some(auto::set(sel_k, idx + 1))
                        }
                    } else {
                        self.on_toggle_row_base.map(|base| base + idx as u64)
                    };
                    line_nodes.push(render_row(
                        arena,
                        theme,
                        &pal,
                        row,
                        idx + 1,
                        self.show_line_numbers,
                        is_sel,
                        click_action,
                    ));
                }
                if line_nodes.is_empty() {
                    line_nodes.push(
                        div()
                            .row()
                            .w_full()
                            .p(16.0)
                            .justify_center()
                            .child(text(
                                arena,
                                "No matching JSON keys or values",
                                c.text_muted,
                                11.5,
                            ))
                            .build(arena),
                    );
                }
                let body = div().col().w_full().py(6.0).children(line_nodes);
                match self.scroll_id {
                    Some(id) => body.max_h(JSON_MAX_ROWS as f32 * JSON_ROW_H).scroll_y(id),
                    None => body,
                }
                .build(arena)
            }
        };

        let toolbar = render_toolbar(
            arena,
            theme,
            s,
            self.title.as_deref().unwrap_or("payload.json"),
            node_count,
            is_filtered,
            self.on_expand_all,
            self.on_collapse_all,
            self.on_copy,
            self.copied,
        );
        let footer = render_footer(
            arena,
            theme,
            s,
            active_path.as_str(),
            active_kind,
            self.on_copy_path,
            self.copied_path,
        );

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
    row.key
        .as_ref()
        .is_some_and(|k| k.to_ascii_lowercase().contains(q))
        || row.summary.to_ascii_lowercase().contains(q)
        || row.path.to_ascii_lowercase().contains(q)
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

    #[test]
    fn all_container_paths_finds_nested_objects_and_arrays() {
        let jv = JsonViewer::new(r#"{"a":{"b":[1,2]},"c":3}"#);
        assert_eq!(jv.all_container_paths(), vec!["$.a", "$.a.b"]);
    }

    #[test]
    fn search_query_expands_collapsed_containers() {
        let jv = JsonViewer::new(r#"{"renderer":{"target_fps":120}}"#)
            .collapsed_paths(["$.renderer".to_string()])
            .search_query("fps");
        let paths = jv.visible_paths(&EayTheme::dark());
        assert_eq!(paths, vec![("$.renderer.target_fps".to_string(), false)]);
    }
}
