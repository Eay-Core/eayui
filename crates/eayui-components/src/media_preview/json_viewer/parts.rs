//! Tree flattening and syntax palette helpers for [`super::JsonViewer`].

use super::*;

/// Flattened visible row produced during JSON tree traversal.
pub(super) struct FlatRow {
    pub(super) depth: usize,
    pub(super) path: String,
    pub(super) key: Option<String>,
    pub(super) is_array_item: bool,
    pub(super) value_kind: &'static str,
    pub(super) summary: String,
    pub(super) collapsed_preview: Option<String>,
    pub(super) value_color: Rgba,
    pub(super) is_container: bool,
    pub(super) is_collapsed: bool,
}

/// Theme-aware syntax palette with WCAG-AA contrast in both light and dark modes.
pub(super) struct JsonSyntaxPalette {
    pub(super) key: Rgba,
    pub(super) string: Rgba,
    pub(super) number: Rgba,
    pub(super) bool_true: Rgba,
    pub(super) bool_false: Rgba,
    pub(super) null: Rgba,
}

impl JsonSyntaxPalette {
    pub(super) fn from_theme(theme: &EayTheme) -> Self {
        let c = &theme.colors;
        if theme.is_dark() {
            Self {
                key: Rgba::rgba8(165, 180, 252, 250),
                string: Rgba::rgba8(110, 231, 183, 245),
                number: Rgba::rgba8(125, 211, 252, 250),
                bool_true: c.success,
                bool_false: c.warning,
                null: c.text_muted,
            }
        } else {
            Self {
                key: Rgba::rgba8(67, 56, 202, 255),
                string: Rgba::rgba8(4, 120, 87, 255),
                number: Rgba::rgba8(3, 105, 161, 255),
                bool_true: c.success,
                bool_false: c.warning,
                null: c.text_muted,
            }
        }
    }
}

pub(super) fn collect_container_paths(val: &JsonValue, path: &str, out: &mut Vec<String>) {
    match val {
        JsonValue::Array(items) => {
            if path != "$" {
                out.push(path.to_string());
            }
            for (i, item) in items.iter().enumerate() {
                collect_container_paths(item, &format!("{path}[{i}]"), out);
            }
        }
        JsonValue::Object(entries) => {
            if path != "$" {
                out.push(path.to_string());
            }
            for (k, v) in entries {
                collect_container_paths(v, &format!("{path}.{k}"), out);
            }
        }
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn flatten_json(
    val: &JsonValue,
    path: &str,
    key: Option<String>,
    is_array_item: bool,
    depth: usize,
    collapsed: &HashSet<String>,
    ignore_collapse: bool,
    theme: &EayTheme,
    out: &mut Vec<FlatRow>,
) {
    let pal = JsonSyntaxPalette::from_theme(theme);
    let c = &theme.colors;
    match val {
        JsonValue::Null => out.push(FlatRow {
            depth,
            path: path.to_string(),
            key,
            is_array_item,
            value_kind: "null",
            summary: "null".to_string(),
            collapsed_preview: None,
            value_color: pal.null,
            is_container: false,
            is_collapsed: false,
        }),
        JsonValue::Bool(b) => out.push(FlatRow {
            depth,
            path: path.to_string(),
            key,
            is_array_item,
            value_kind: "boolean",
            summary: b.to_string(),
            collapsed_preview: None,
            value_color: if *b { pal.bool_true } else { pal.bool_false },
            is_container: false,
            is_collapsed: false,
        }),
        JsonValue::Number(n) => out.push(FlatRow {
            depth,
            path: path.to_string(),
            key,
            is_array_item,
            value_kind: "number",
            summary: n.clone(),
            collapsed_preview: None,
            value_color: pal.number,
            is_container: false,
            is_collapsed: false,
        }),
        JsonValue::String(s) => out.push(FlatRow {
            depth,
            path: path.to_string(),
            key,
            is_array_item,
            value_kind: "string",
            summary: format!("\"{s}\""),
            collapsed_preview: None,
            value_color: pal.string,
            is_container: false,
            is_collapsed: false,
        }),
        JsonValue::Array(items) => {
            let is_col = !ignore_collapse && collapsed.contains(path);
            let preview = if is_col && !items.is_empty() {
                Some(array_preview(items))
            } else {
                None
            };
            out.push(FlatRow {
                depth,
                path: path.to_string(),
                key,
                is_array_item,
                value_kind: "array",
                summary: format!(
                    "[{} {}]",
                    items.len(),
                    if items.len() == 1 { "item" } else { "items" }
                ),
                collapsed_preview: preview,
                value_color: c.text_muted,
                is_container: true,
                is_collapsed: is_col,
            });
            if !is_col {
                for (i, item) in items.iter().enumerate() {
                    let child_path = format!("{path}[{i}]");
                    flatten_json(
                        item,
                        &child_path,
                        Some(i.to_string()),
                        true,
                        depth + 1,
                        collapsed,
                        ignore_collapse,
                        theme,
                        out,
                    );
                }
            }
        }
        JsonValue::Object(entries) => {
            let is_col = !ignore_collapse && collapsed.contains(path);
            let preview = if is_col && !entries.is_empty() {
                Some(object_preview(entries))
            } else {
                None
            };
            out.push(FlatRow {
                depth,
                path: path.to_string(),
                key,
                is_array_item,
                value_kind: "object",
                summary: format!(
                    "{{{} {}}}",
                    entries.len(),
                    if entries.len() == 1 { "key" } else { "keys" }
                ),
                collapsed_preview: preview,
                value_color: c.text_muted,
                is_container: true,
                is_collapsed: is_col,
            });
            if !is_col {
                for (k, v) in entries {
                    let child_path = format!("{path}.{k}");
                    flatten_json(
                        v,
                        &child_path,
                        Some(k.clone()),
                        false,
                        depth + 1,
                        collapsed,
                        ignore_collapse,
                        theme,
                        out,
                    );
                }
            }
        }
    }
}

fn object_preview(entries: &[(String, JsonValue)]) -> String {
    let shown: Vec<&str> = entries.iter().take(3).map(|(k, _)| k.as_str()).collect();
    if entries.len() > 3 {
        format!("{{ {}, ... }}", shown.join(", "))
    } else {
        format!("{{ {} }}", shown.join(", "))
    }
}

fn array_preview(items: &[JsonValue]) -> String {
    let mut parts = Vec::new();
    for item in items.iter().take(3) {
        match item {
            JsonValue::String(s) => parts.push(format!("\"{s}\"")),
            JsonValue::Number(n) => parts.push(n.clone()),
            JsonValue::Bool(b) => parts.push(b.to_string()),
            JsonValue::Null => parts.push("null".to_string()),
            JsonValue::Array(_) => parts.push("[...]".to_string()),
            JsonValue::Object(_) => parts.push("{...}".to_string()),
        }
    }
    if items.len() > 3 {
        format!("[ {}, ... ]", parts.join(", "))
    } else {
        format!("[ {} ]", parts.join(", "))
    }
}
