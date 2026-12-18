//! `Timeline` category blocks (`indices 100..=169`, 70 blocks across 9 nested subgroups):
//! - `Rails and connectors` (14)
//! - `Layouts and spines` (8)
//! - `Time lenses` (7)
//! - `Horizontal axes` (6)
//! - `Lanes and plans` (6)
//! - `Nested and interactive lists` (7)
//! - `Media and data` (8)
//! - `Developer logs` (9)
//! - `Trust and operations` (5)

mod catalog;
mod dev_trust;
mod horizontal_lanes;
mod interactive_media;
mod layouts_lenses;
mod rails;
mod snippets;

use crate::DocsApp;
use crate::blocks::catalog::BlockEntry;
use crate::code_syntax::CodeSyntax;
use eayui_core::{NodeId, UiArena};

/// Appends all 70 `Timeline` category entries in canonical subgroup display order.
pub(crate) fn collect_entries(out: &mut Vec<BlockEntry>) {
    out.extend_from_slice(catalog::ENTRIES);
}

/// Looks up a Timeline [`BlockEntry`] by index (`100..=169`).
pub(super) fn find_entry(index: usize) -> &'static BlockEntry {
    catalog::ENTRIES
        .iter()
        .find(|e| e.index == index)
        .unwrap_or(&catalog::ENTRIES[0])
}

/// Returns copyable Rust code snippets for Timeline blocks (`100..=169`).
#[must_use]
pub(crate) fn snippet(index: usize, syntax: CodeSyntax) -> Option<&'static str> {
    snippets::timeline_snippet(index, syntax)
}

impl DocsApp {
    /// Dispatches rendering for `Timeline` category blocks (`100..=169`).
    pub(crate) fn render_timeline_block(
        &self,
        arena: &mut UiArena,
        index: usize,
        max_w: f32,
        order: usize,
    ) -> Option<NodeId> {
        let node = match index {
            100..=113 => rails::render_rail_block(self, arena, index, max_w, order),
            114..=128 => layouts_lenses::render_layout_or_lens(self, arena, index, max_w, order),
            129..=140 => {
                horizontal_lanes::render_horizontal_or_lane(self, arena, index, max_w, order)
            }
            141..=155 => {
                interactive_media::render_interactive_or_media(self, arena, index, max_w, order)
            }
            156..=169 => dev_trust::render_dev_or_trust(self, arena, index, max_w, order),
            _ => return None,
        };
        Some(node)
    }
}
