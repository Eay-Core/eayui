//! Per-item cross-axis self-alignment setters for [`DivBuilder`] (#208).

use super::{Align, DivBuilder};

impl DivBuilder {
    /// Centers children along the cross axis (`align-items: center`).
    pub fn items_center(mut self) -> Self {
        self.style.align_items = Some(Align::Center);
        self
    }

    /// Aligns children to the start of the cross axis (`align-items: flex-start`).
    pub fn items_start(mut self) -> Self {
        self.style.align_items = Some(Align::Start);
        self
    }

    /// Aligns children to the end of the cross axis (`align-items: flex-end`).
    pub fn items_end(mut self) -> Self {
        self.style.align_items = Some(Align::End);
        self
    }

    /// Stretches children along the cross axis (`align-items: stretch`).
    pub fn items_stretch(mut self) -> Self {
        self.style.align_items = Some(Align::Stretch);
        self
    }

    /// Overrides the parent's cross-axis alignment for this node (`align-self`).
    pub fn align_self(mut self, align: Align) -> Self {
        self.style.align_self = Some(align);
        self
    }

    /// Aligns this node to the start of the parent's cross axis (`align-self: flex-start`).
    pub fn self_start(mut self) -> Self {
        self.style.align_self = Some(Align::Start);
        self
    }

    /// Centers this node along the parent's cross axis (`align-self: center`).
    pub fn self_center(mut self) -> Self {
        self.style.align_self = Some(Align::Center);
        self
    }

    /// Aligns this node to the end of the parent's cross axis (`align-self: flex-end`).
    pub fn self_end(mut self) -> Self {
        self.style.align_self = Some(Align::End);
        self
    }

    /// Stretches this node along the parent's cross axis (`align-self: stretch`).
    pub fn self_stretch(mut self) -> Self {
        self.style.align_self = Some(Align::Stretch);
        self
    }

    /// Opts this node out of implicit stretch inside a `Column` whose `align_items` is unset,
    /// while still allowing explicit `items_stretch()` or `Row` vertical alignment.
    pub fn no_implicit_stretch(mut self) -> Self {
        self.style.no_implicit_stretch = true;
        self
    }
}

/// Sets the horizontal `align` and optional `max_lines` limit of a text leaf node and returns
/// its [`crate::NodeId`]. Alignment needs a box width, so it has no effect on a shrink-to-fit node.
pub fn text_layout(
    arena: &mut super::UiArena,
    node: super::NodeId,
    align: crate::text::TextAlign,
    max_lines: Option<u32>,
) -> super::NodeId {
    if let Some(n) = arena.nodes.get_mut(node) {
        n.style.text_layout.align = align;
        n.style.text_layout.max_lines = max_lines;
    }
    node
}

/// Keeps a text leaf node on one line and chooses which part gives way to `…` when it does not
/// fit, e.g. [`crate::text::TextCut::Middle`] for file names. Returns its [`crate::NodeId`].
///
/// Screen readers and copying still get the full text. A node with `no_wrap` is never cut.
pub fn text_cut(
    arena: &mut super::UiArena,
    node: super::NodeId,
    cut: crate::text::TextCut,
) -> super::NodeId {
    if let Some(n) = arena.nodes.get_mut(node) {
        n.style.text_layout.cut = cut;
        n.style.text_layout.max_lines = Some(1);
    }
    node
}

/// Sets the full [`crate::text::TextLayout`] (`align`, `max_lines`, `italic`, `underline`,
/// `strikethrough`, `letter_spacing`) on a text leaf node and returns its [`crate::NodeId`].
pub fn text_style(
    arena: &mut super::UiArena,
    node: super::NodeId,
    layout: crate::text::TextLayout,
) -> super::NodeId {
    if let Some(n) = arena.nodes.get_mut(node) {
        n.style.text_layout = layout;
    }
    node
}

/// Makes a static text leaf node selectable with mouse drag, double-click word selection,
/// `Cmd/Ctrl+A`, and `Cmd/Ctrl+C` copy, without allowing edits or showing a caret (#255).
pub fn text_selectable(
    arena: &mut super::UiArena,
    node: super::NodeId,
    selection_color: crate::theme::Rgba,
) -> super::NodeId {
    let content = match arena.nodes.get(node).map(|n| &n.kind) {
        Some(super::NodeKind::Text { content, .. }) => content.clone(),
        _ => return node,
    };
    arena.bind_selectable_text(node, &content, selection_color);
    node
}

/// Allocates a rich-text paragraph node with mixed per-span styles and optional clickable links
/// (#254). Each span inherits `default_color` and `default_size` unless overridden.
pub fn rich_text(
    arena: &mut super::UiArena,
    spans: impl IntoIterator<Item = crate::text::TextSpan>,
    default_color: crate::theme::Rgba,
    default_size: f32,
) -> super::NodeId {
    let spans: Vec<crate::text::TextSpan> = spans.into_iter().collect();
    let content: String = spans.iter().map(|s| s.text.as_str()).collect();
    let has_links = spans.iter().any(|s| s.on_click.is_some());
    let id = super::text(arena, content, default_color, default_size);
    if let Some(n) = arena.nodes.get_mut(id) {
        if has_links {
            n.style.cursor = Some(super::CursorStyle::Pointer);
        }
        n.style.rich_spans = Some(spans);
    }
    id
}
