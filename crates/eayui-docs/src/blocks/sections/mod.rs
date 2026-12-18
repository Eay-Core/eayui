//! Marketing section block families, one file per category:
//! - [`hero`] (`250..=261`), [`footer`] (`262..=271`), [`cta`] (`272..=279`),
//!   [`pricing`] (`280..=287`), [`banner`] (`288..=295`).
//!
//! Each file owns its `ENTRIES`, `render` and `snippet`; interactivity uses arena
//! auto-state (see [`crate::blocks::navbar`] kit: `key`, `pick`, `set`, `stage`, ...).

mod banner;
mod cta;
mod footer;
mod hero;
mod pricing;

use crate::DocsApp;
use crate::blocks::catalog::BlockEntry;
use crate::code_syntax::CodeSyntax;
use eayui_core::{NodeId, UiArena};

const FAMILIES: [&[BlockEntry]; 5] = [
    hero::ENTRIES,
    footer::ENTRIES,
    cta::ENTRIES,
    pricing::ENTRIES,
    banner::ENTRIES,
];

/// Appends every section entry.
pub(crate) fn collect_entries(out: &mut Vec<BlockEntry>) {
    for f in FAMILIES {
        out.extend_from_slice(f);
    }
}

/// Copyable snippet for section block `index`.
#[must_use]
pub(crate) fn snippet(index: usize, syntax: CodeSyntax) -> Option<&'static str> {
    hero::snippet(index, syntax)
        .or_else(|| footer::snippet(index, syntax))
        .or_else(|| cta::snippet(index, syntax))
        .or_else(|| pricing::snippet(index, syntax))
        .or_else(|| banner::snippet(index, syntax))
}

impl DocsApp {
    /// Dispatches rendering for section blocks (`250..=295`).
    pub(crate) fn render_sections_block(
        &self,
        arena: &mut UiArena,
        index: usize,
        max_w: f32,
        order: usize,
    ) -> Option<NodeId> {
        if !(250..=295).contains(&index) {
            return None;
        }
        let e = FAMILIES
            .iter()
            .flat_map(|f| f.iter())
            .find(|e| e.index == index)?;
        let w = self.block_preview_width(arena, index, max_w);
        let body = hero::render(self, arena, index, w)
            .or_else(|| footer::render(self, arena, index, w))
            .or_else(|| cta::render(self, arena, index, w))
            .or_else(|| pricing::render(self, arena, index, w))
            .or_else(|| banner::render(self, arena, index, w))?;
        Some(self.block_card(arena, index, e.slug, e.title, e.summary, body, max_w, order))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_section_block_renders_at_desktop_and_mobile_width() {
        let app = DocsApp::default();
        let mut n = 0;
        for max_w in [1100.0, 360.0] {
            for e in FAMILIES.iter().flat_map(|f| f.iter()) {
                let mut arena = UiArena::default();
                assert!(
                    app.render_sections_block(&mut arena, e.index, max_w, 0)
                        .is_some(),
                    "{}",
                    e.slug
                );
                n += 1;
            }
        }
        assert_eq!(n, 2 * 46);
    }
}
