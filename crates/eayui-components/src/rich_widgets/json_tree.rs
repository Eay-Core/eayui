//! Collapsible JSON tree inspector with typed value colouring, bitmask folding, and JSON export.

use eayui_core::{
    Action, ActionId, BoxDecoration, EayTheme, NodeId, UiArena, div, text_medium, text_mono,
    text_no_wrap,
};
use eayui_icons::{Icon, IconKind};

/// Typed node in a [`JsonTree`] hierarchy.
#[derive(Debug, Clone, PartialEq)]
pub enum JsonNode {
    /// JSON object with ordered `(key, value)` entries.
    Object(Vec<(String, JsonNode)>),
    /// JSON array of ordered child items.
    Array(Vec<JsonNode>),
    /// String primitive.
    Str(String),
    /// Floating-point or integer numeric primitive.
    Num(f64),
    /// Boolean primitive.
    Bool(bool),
    /// Null primitive.
    Null,
}

impl JsonNode {
    /// Convenience constructor for an object node.
    #[must_use]
    pub fn object(entries: impl IntoIterator<Item = (impl Into<String>, JsonNode)>) -> Self {
        Self::Object(entries.into_iter().map(|(k, v)| (k.into(), v)).collect())
    }

    /// Convenience constructor for an array node.
    #[must_use]
    pub fn array(items: impl IntoIterator<Item = JsonNode>) -> Self {
        Self::Array(items.into_iter().collect())
    }

    /// Convenience constructor for a string node.
    #[must_use]
    pub fn str(value: impl Into<String>) -> Self {
        Self::Str(value.into())
    }

    /// Serializes this node to pretty-printed JSON with 2-space indentation.
    #[must_use]
    pub fn to_pretty_json(&self) -> String {
        let mut out = String::new();
        self.write_pretty(&mut out, 0);
        out
    }

    fn write_pretty(&self, out: &mut String, depth: usize) {
        let pad = "  ".repeat(depth);
        let child_pad = "  ".repeat(depth + 1);
        match self {
            Self::Null => out.push_str("null"),
            Self::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Self::Num(n) => {
                if n.fract() == 0.0 && n.abs() < 1e15 {
                    out.push_str(&format!("{}", *n as i64));
                } else {
                    out.push_str(&format!("{n}"));
                }
            }
            Self::Str(s) => {
                out.push('"');
                for ch in s.chars() {
                    match ch {
                        '"' => out.push_str("\\\""),
                        '\\' => out.push_str("\\\\"),
                        '\n' => out.push_str("\\n"),
                        _ => out.push(ch),
                    }
                }
                out.push('"');
            }
            Self::Array(items) => {
                if items.is_empty() {
                    out.push_str("[]");
                    return;
                }
                out.push_str("[\n");
                for (i, item) in items.iter().enumerate() {
                    out.push_str(&child_pad);
                    item.write_pretty(out, depth + 1);
                    if i + 1 < items.len() {
                        out.push(',');
                    }
                    out.push('\n');
                }
                out.push_str(&pad);
                out.push(']');
            }
            Self::Object(entries) => {
                if entries.is_empty() {
                    out.push_str("{}");
                    return;
                }
                out.push_str("{\n");
                for (i, (k, v)) in entries.iter().enumerate() {
                    out.push_str(&child_pad);
                    Self::Str(k.clone()).write_pretty(out, depth + 1);
                    out.push_str(": ");
                    v.write_pretty(out, depth + 1);
                    if i + 1 < entries.len() {
                        out.push(',');
                    }
                    out.push('\n');
                }
                out.push_str(&pad);
                out.push('}');
            }
        }
    }
}

/// Interactive collapsible JSON tree widget driven by a `u64` expanded-node bitmask.
pub struct JsonTree<'a> {
    title: &'a str,
    root: &'a JsonNode,
    expanded_mask: u64,
    toggle_base: Option<ActionId>,
    on_expand_all: Option<ActionId>,
    on_collapse_all: Option<ActionId>,
    on_copy_json: Option<ActionId>,
    copied: bool,
    decoration: Option<BoxDecoration>,
}

impl<'a> JsonTree<'a> {
    /// Creates a new [`JsonTree`] inspecting `root`.
    #[must_use]
    pub fn new(root: &'a JsonNode) -> Self {
        Self {
            title: "payload.json",
            root,
            expanded_mask: u64::MAX,
            toggle_base: None,
            on_expand_all: None,
            on_collapse_all: None,
            on_copy_json: None,
            copied: false,
            decoration: None,
        }
    }

    /// Sets the header title displayed in the toolbar.
    #[must_use]
    pub fn title(mut self, title: &'a str) -> Self {
        self.title = title;
        self
    }

    /// Supplies the `u64` bitmask controlling which container indices are expanded.
    #[must_use]
    pub fn expanded_mask(mut self, mask: u64) -> Self {
        self.expanded_mask = mask;
        self
    }

    /// Sets the base [`ActionId`] emitted as `base + container_index` when toggling a container.
    #[must_use]
    pub fn on_toggle<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.toggle_base = Some(eayui_core::indexed(make));
        self
    }

    /// Wires optional Expand All and Collapse All toolbar actions.
    #[must_use]
    pub fn on_expand_collapse(
        mut self,
        expand_all: impl Into<Action>,
        collapse_all: impl Into<Action>,
    ) -> Self {
        self.on_expand_all = Some(expand_all.into().id());
        self.on_collapse_all = Some(collapse_all.into().id());
        self
    }

    /// Wires an optional Copy JSON action button.
    #[must_use]
    pub fn on_copy_json(mut self, action: impl Into<Action>, copied: bool) -> Self {
        self.on_copy_json = Some(action.into().id());
        self.copied = copied;
        self
    }

    /// Applies an optional [`BoxDecoration`] to the outer card.
    #[must_use]
    pub fn decoration(mut self, decoration: BoxDecoration) -> Self {
        self.decoration = Some(decoration);
        self
    }

    /// Mounts the JSON tree into `arena` using `theme` tokens.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let header = self.build_header(arena, theme);
        let mut rows = Vec::new();
        let mut container_idx = 0usize;
        self.emit_node(
            arena,
            theme,
            None,
            self.root,
            0,
            &mut container_idx,
            &mut rows,
        );

        let body = div()
            .col()
            .w_full()
            .gap(1.0)
            .p(10.0)
            .children(rows)
            .build(arena);

        let mut card = div()
            .col()
            .w_full()
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(theme.radius.lg)
            .clip()
            .children([header, body]);
        if let Some(dec) = self.decoration {
            card = card.decoration(dec);
        }
        card.build(arena)
    }

    fn build_header(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let ic = Icon::new(IconKind::Braces)
            .size(13.0)
            .color(c.accent)
            .build(arena, theme);
        let title = text_mono(arena, self.title, c.text, 12.0);
        let left = div()
            .row()
            .items_center()
            .gap(7.0)
            .grow(1.0)
            .min_w(0.0)
            .children([ic, text_no_wrap(arena, title)])
            .build(arena);

        let mut btns = Vec::new();
        if let Some(act) = self.on_expand_all {
            btns.push(mini_btn(arena, theme, "Expand", act, false));
        }
        if let Some(act) = self.on_collapse_all {
            btns.push(mini_btn(arena, theme, "Collapse", act, false));
        }
        if let Some(act) = self.on_copy_json {
            btns.push(mini_btn(
                arena,
                theme,
                if self.copied { "Copied" } else { "Copy JSON" },
                act,
                self.copied,
            ));
        }
        let right = div()
            .row()
            .items_center()
            .gap(5.0)
            .shrink_0()
            .children(btns)
            .build(arena);
        div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .px(12.0)
            .py(8.0)
            .bg(c.elevated)
            .border_sides(eayui_core::BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
            .children([left, right])
            .build(arena)
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_node(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        key: Option<&str>,
        node: &JsonNode,
        depth: usize,
        container_idx: &mut usize,
        out: &mut Vec<NodeId>,
    ) {
        let c = &theme.colors;
        let indent = (depth as f32) * 16.0;
        match node {
            JsonNode::Object(entries) => {
                let idx = *container_idx;
                *container_idx += 1;
                let expanded = idx >= 64 || (self.expanded_mask & (1u64 << idx)) != 0;
                let summary = format!(
                    "{{ {} {} }}",
                    entries.len(),
                    if entries.len() == 1 { "key" } else { "keys" }
                );
                out.push(self.container_row(arena, theme, indent, key, expanded, &summary, idx));
                if expanded {
                    for (k, v) in entries {
                        self.emit_node(arena, theme, Some(k), v, depth + 1, container_idx, out);
                    }
                }
            }
            JsonNode::Array(items) => {
                let idx = *container_idx;
                *container_idx += 1;
                let expanded = idx >= 64 || (self.expanded_mask & (1u64 << idx)) != 0;
                let summary = format!(
                    "[ {} {} ]",
                    items.len(),
                    if items.len() == 1 { "item" } else { "items" }
                );
                out.push(self.container_row(arena, theme, indent, key, expanded, &summary, idx));
                if expanded {
                    for (i, item) in items.iter().enumerate() {
                        let k = format!("[{i}]");
                        self.emit_node(arena, theme, Some(&k), item, depth + 1, container_idx, out);
                    }
                }
            }
            _ => {
                let mut kids = Vec::new();
                kids.push(div().w(14.0).shrink_0().build(arena));
                if let Some(k) = key {
                    let k_lbl = text_mono(arena, format!("{k}:"), c.text, 11.5);
                    kids.push(text_no_wrap(arena, k_lbl));
                }
                let (val_str, val_color) = match node {
                    JsonNode::Str(s) => (format!("\"{s}\""), c.success),
                    JsonNode::Num(n) => {
                        let s = if n.fract() == 0.0 && n.abs() < 1e15 {
                            format!("{}", *n as i64)
                        } else {
                            format!("{n}")
                        };
                        (s, c.info)
                    }
                    JsonNode::Bool(b) => (b.to_string(), c.warning),
                    JsonNode::Null => ("null".to_owned(), c.text_muted),
                    JsonNode::Object(_) | JsonNode::Array(_) => unreachable!(),
                };
                kids.push(text_mono(arena, val_str, val_color, 11.5));
                out.push(
                    div()
                        .row()
                        .w_full()
                        .items_center()
                        .gap(6.0)
                        .pl(indent + 4.0)
                        .py(2.5)
                        .rounded(4.0)
                        .children(kids)
                        .build(arena),
                );
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn container_row(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        indent: f32,
        key: Option<&str>,
        expanded: bool,
        summary: &str,
        idx: usize,
    ) -> NodeId {
        let c = &theme.colors;
        let chev = Icon::new(if expanded {
            IconKind::ChevronDown
        } else {
            IconKind::ChevronRight
        })
        .size(12.0)
        .color(c.text_muted)
        .build(arena, theme);
        let mut kids = vec![chev];
        if let Some(k) = key {
            let k_lbl = text_mono(arena, format!("{k}:"), c.accent, 11.5);
            kids.push(text_no_wrap(arena, k_lbl));
        }
        let sum_lbl = text_mono(arena, summary, c.text_muted, 11.0);
        kids.push(text_no_wrap(arena, sum_lbl));

        let row_lbl = match key {
            Some(k) if !k.is_empty() => format!("{k}: {summary}"),
            _ if !summary.is_empty() => summary.to_string(),
            _ => "JSON node".to_string(),
        };
        let mut row = div()
            .row()
            .w_full()
            .items_center()
            .gap(6.0)
            .pl(indent + 4.0)
            .py(3.0)
            .rounded(4.0)
            .hover_bg(c.hover)
            .accessible(
                eayui_core::Accessible::new(eayui_core::AccessRole::TreeItem, row_lbl)
                    .expanded(expanded),
            )
            .children(kids);
        if let Some(base) = self.toggle_base
            && idx < 64
        {
            row = row.on_click(Action::from_id(base + idx as u64));
        }
        row.build(arena)
    }
}

fn mini_btn(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: &str,
    act: ActionId,
    highlight: bool,
) -> NodeId {
    let c = &theme.colors;
    let lbl = text_medium(
        arena,
        label,
        if highlight {
            c.success
        } else {
            c.text_secondary
        },
        11.0,
    );
    div()
        .row()
        .items_center()
        .px(7.0)
        .py(3.5)
        .bg(c.surface)
        .hover_bg(c.hover)
        .border(1.0, c.border)
        .rounded(theme.radius.sm)
        .on_click(Action::from_id(act))
        .accessible(eayui_core::Accessible::new(
            eayui_core::AccessRole::Button,
            label,
        ))
        .child(text_no_wrap(arena, lbl))
        .build(arena)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_pretty_json_formats_nested_values() {
        let node = JsonNode::object([
            ("name", JsonNode::str("eayui")),
            ("version", JsonNode::Num(18.0)),
            ("glass", JsonNode::Bool(true)),
            (
                "tags",
                JsonNode::array([JsonNode::str("wgpu"), JsonNode::Null]),
            ),
        ]);
        let json = node.to_pretty_json();
        assert!(json.contains("\"name\": \"eayui\""));
        assert!(json.contains("\"version\": 18"));
        assert!(json.contains("\"glass\": true"));
        assert!(json.contains("null"));
    }
}
