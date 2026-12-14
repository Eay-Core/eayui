//! Continuation of `json_viewer.rs` (split to stay under 600 lines).

use super::*;

pub(super) fn flatten_json(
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
                    flatten_json(
                        item,
                        &child_path,
                        Some(i.to_string()),
                        depth + 1,
                        collapsed,
                        theme,
                        out,
                    );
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
                    flatten_json(
                        v,
                        &child_path,
                        Some(k.clone()),
                        depth + 1,
                        collapsed,
                        theme,
                        out,
                    );
                }
            }
        }
    }
}
