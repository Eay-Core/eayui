//! Layout tree kept across frames (#118).
//!
//! The arena is rebuilt every frame, but most nodes keep the same style, children and
//! text as the frame before. [`RetainedLayout`] keeps one Taffy node per arena index and
//! only pushes what changed. Taffy marks a node dirty when its style or children change,
//! so its own layout cache serves every untouched subtree.

use crate::element::{FontFamily, FontWeight, NodeId, NodeKind, UiArena};
use crate::error::Result;
use crate::layout_style::is_text;
use crate::text::{TextLayout, TextSpan};
use taffy::prelude::{Style, TaffyTree};

/// Text inputs that affect measurement. A change marks the text leaf dirty.
#[derive(Debug, Clone, PartialEq)]
struct TextKey {
    content: String,
    font_size: f32,
    weight: FontWeight,
    family: FontFamily,
    no_wrap: bool,
    layout: TextLayout,
    spans: Option<Vec<TextSpan>>,
}

/// One arena index's Taffy node and the inputs it was last synced with.
#[derive(Debug)]
struct Slot {
    taffy_id: taffy::NodeId,
    children: Vec<NodeId>,
    text: Option<TextKey>,
    measured: bool,
}

/// Taffy tree and per-index bookkeeping that survives between frames.
///
/// Stored on [`UiArena`] and taken out for the duration of a layout pass.
#[derive(Debug)]
pub(crate) struct RetainedLayout {
    pub(crate) taffy: TaffyTree<Option<NodeId>>,
    slots: Vec<Slot>,
    font_epoch: u64,
}

impl Default for RetainedLayout {
    fn default() -> Self {
        Self {
            taffy: new_taffy(),
            slots: Vec::new(),
            font_epoch: u64::MAX,
        }
    }
}

fn new_taffy() -> TaffyTree<Option<NodeId>> {
    let mut taffy = TaffyTree::new();
    // Sub-pixel layout: taffy's integer rounding makes spring-animated sizes and
    // their siblings hop by 1px. Text is snapped to device pixels at draw time
    // and rects are SDF anti-aliased, so nothing loses crispness.
    taffy.disable_rounding();
    taffy
}

impl RetainedLayout {
    /// Brings the Taffy tree in line with `arena` for this frame.
    ///
    /// `font_epoch` changes whenever text measurement changes for every string
    /// (font tokens or registered fonts), which dirties all text leaves.
    /// `style_for` builds the Taffy style for each arena index.
    pub(crate) fn sync(
        &mut self,
        arena: &UiArena,
        font_epoch: u64,
        style_for: impl Fn(NodeId) -> Style,
    ) -> Result<()> {
        let n = arena.nodes.len();
        if self.font_epoch != font_epoch {
            self.font_epoch = font_epoch;
            for slot in self.slots.iter().filter(|s| s.text.is_some()) {
                self.taffy.mark_dirty(slot.taffy_id)?;
            }
        }
        while self.slots.len() < n {
            let taffy_id = self.taffy.new_leaf(Style::default())?;
            self.slots.push(Slot {
                taffy_id,
                children: Vec::new(),
                text: None,
                measured: false,
            });
        }

        for idx in 0..n {
            let node = &arena.nodes[idx];
            let slot = &mut self.slots[idx];
            let style = style_for(idx);
            if self.taffy.style(slot.taffy_id)? != &style {
                self.taffy.set_style(slot.taffy_id, style)?;
            }

            let measured = is_text(node);
            if slot.measured != measured {
                let context = measured.then_some(Some(idx));
                self.taffy.set_node_context(slot.taffy_id, context)?;
                slot.measured = measured;
            }

            match &node.kind {
                NodeKind::Text {
                    content,
                    font_size,
                    weight,
                    family,
                    ..
                } => {
                    let same = slot.text.as_ref().is_some_and(|k| {
                        k.font_size == *font_size
                            && k.weight == *weight
                            && k.family == *family
                            && k.no_wrap == node.style.no_wrap
                            && k.layout == node.style.text_layout
                            && k.spans == node.style.rich_spans
                            && k.content == *content
                    });
                    if !same {
                        slot.text = Some(TextKey {
                            content: content.clone(),
                            font_size: *font_size,
                            weight: *weight,
                            family: *family,
                            no_wrap: node.style.no_wrap,
                            layout: node.style.text_layout,
                            spans: node.style.rich_spans.clone(),
                        });
                        self.taffy.mark_dirty(slot.taffy_id)?;
                    }
                }
                NodeKind::Container => slot.text = None,
            }
        }

        for idx in 0..n {
            if self.slots[idx].children == arena.nodes[idx].children {
                continue;
            }
            let child_ids: Vec<taffy::NodeId> = arena.nodes[idx]
                .children
                .iter()
                .map(|&c| self.slots[c].taffy_id)
                .collect();
            self.taffy
                .set_children(self.slots[idx].taffy_id, &child_ids)?;
            self.slots[idx]
                .children
                .clone_from(&arena.nodes[idx].children);
        }

        while self.slots.len() > n {
            let slot = self.slots.pop().expect("slot count checked above");
            self.taffy.set_children(slot.taffy_id, &[])?;
            self.taffy.remove(slot.taffy_id)?;
        }
        Ok(())
    }

    /// Taffy node for each arena index, in arena order.
    pub(crate) fn node_ids(&self) -> Vec<taffy::NodeId> {
        self.slots.iter().map(|s| s.taffy_id).collect()
    }
}

#[cfg(test)]
#[path = "layout_retain_tests.rs"]
mod tests;
