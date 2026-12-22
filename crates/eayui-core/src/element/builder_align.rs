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
