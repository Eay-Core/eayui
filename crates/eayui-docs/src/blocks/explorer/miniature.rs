//! Live miniatures of blocks for the gallery cards of `/blocks`.

use crate::blocks::catalog::BlockEntry;
use crate::{DocsApp, SCROLL_MAIN};
use eayui_core::{NodeId, UiArena, div};

/// How far outside the window a card still draws its block.
const MARGIN: f32 = 240.0;
const MEASURE_KEY: u64 = 0x4D49_4E49_0000_0000;

/// Whether a part of the page `height` tall is in view or close to it. `guess` is its place
/// until the first layout has recorded `anchor`.
pub(super) fn near_view(arena: &UiArena, anchor: u64, guess: f32, height: f32) -> bool {
    let y = arena
        .anchor_positions
        .get(&anchor)
        .copied()
        .unwrap_or(guess);
    let top = arena.visual_scroll_offset(SCROLL_MAIN + 102);
    y + height > top - MARGIN && y < top + arena.viewport_height + MARGIN
}

impl DocsApp {
    /// Block `b` itself, scaled down to `w` by `h` and only to look at. An empty stage of the
    /// same size when not `live`.
    pub(super) fn render_block_miniature(
        &self,
        arena: &mut UiArena,
        b: &BlockEntry,
        (w, h): (f32, f32),
        live: bool,
    ) -> NodeId {
        let t = &self.theme;
        let frame = div()
            .w_full()
            .h(h)
            .shrink_0()
            .rounded(t.radius.md)
            .clip()
            .bg(t.colors.canvas)
            .border(1.0, t.colors.border);
        if !live {
            return frame.build(arena);
        }
        const PAD: f32 = 20.0;
        let stage_w = (w * 1.8).clamp(660.0, 980.0);
        let scale = w / stage_w;
        let stage_h = h / scale;

        // A still picture: nothing here should animate or keep the page redrawing.
        let motion = std::mem::replace(&mut arena.reduced_motion, true);
        let redraw = arena.wants_continuous_frame;
        self.blocks.miniature.set(true);
        let block = self.render_block_by_index(arena, b.index, stage_w - PAD * 2.0, 0);
        self.blocks.miniature.set(false);
        arena.wants_continuous_frame = redraw;
        arena.reduced_motion = motion;
        make_inert(arena, block);

        // A short block sits in the middle, a long one shows its top.
        let key = MEASURE_KEY ^ b.index as u64;
        let tall = arena.measured_heights.get(&key).copied().unwrap_or(stage_h);
        let measured = div().col().w_full().shrink_0().measure_height(key);
        let measured = measured.child(block).build(arena);
        let stage = div()
            .absolute()
            .inset(Some(0.0), None, None, Some(0.0))
            .col()
            .w(stage_w)
            .h(stage_h)
            .px(PAD)
            .pt(((stage_h - tall) * 0.5).max(PAD))
            // The stage scales around its middle, so move that to where it belongs.
            .translate((w - stage_w) * 0.5, (h - stage_h) * 0.5)
            .scale(scale)
            .child(measured)
            .build(arena);
        frame.child(stage).build(arena)
    }
}

/// Takes everything out of a subtree that reacts to people or is shared with the real block.
fn make_inert(arena: &mut UiArena, root: NodeId) {
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        let node = &mut arena.nodes[id];
        stack.extend(&node.children);
        node.on_click = None;
        node.on_context_menu = None;
        node.on_drag = None;
        node.accessible = None;
        let s = &mut node.style;
        s.hover_bg = None;
        s.hover_lift = 0.0;
        s.cursor = None;
        s.blocks_pointer = false;
        s.press_effect = None;
        s.drop_target = None;
        s.focus_nav = None;
        s.tab_stop = false;
        s.scroll_id = None;
        s.scroll_x_id = None;
        s.layout_key = None;
        s.measure_key = None;
        s.anchor_key = None;
        s.track_bounds_key = None;
        s.escape_clip = false;
        s.z_index = s.z_index.clamp(-1, 1);
    }
}

#[cfg(test)]
mod tests {
    use crate::blocks::catalog::BLOCKS;
    use crate::{DocsApp, Route};
    use eayui_core::{AccessRole, TestHarness};

    #[test]
    fn the_gallery_draws_only_blocks_in_view_and_a_click_opens_one() {
        let mut app = DocsApp::new(Route::Blocks);
        app.apply_url_state("#/blocks");
        assert_eq!(app.blocks.selected_block, None);
        let mut h = TestHarness::with_size(app, 1440.0, 900.0);
        h.advance(0.5);
        h.render();
        let nodes = h.arena().nodes.len();
        assert!((800..9000).contains(&nodes), "{nodes} nodes");
        let first = BLOCKS[0];
        // The block inside the card has no controls of its own.
        let buttons = h.arena().nodes.iter().filter_map(|n| n.accessible.as_ref());
        let cards = buttons.filter(|a| a.role == AccessRole::Button && a.label == first.title);
        assert_eq!(cards.count(), 1);
        assert!(h.click(first.title));
        assert_eq!(h.app().blocks.selected_block, Some(first.index));
    }

    #[test]
    fn a_narrow_block_page_folds_its_sections_into_a_menu_that_jumps() {
        let mut app = DocsApp::new(Route::Blocks);
        app.apply_url_state("#/blocks/settings-01");
        let mut h = TestHarness::with_size(app, 1000.0, 800.0);
        h.advance(1.0);
        assert!(!h.click("Related"));
        assert!(h.click("On this page"));
        h.advance(1.0);
        assert!(h.click("Related"));
        h.advance(2.0);
        let main = h.app().current_main_scroll_id();
        assert!(h.arena().scroll_offset(main) > 400.0);
    }

    #[test]
    fn every_block_page_opens_at_its_top() {
        let mut app = DocsApp::new(Route::Blocks);
        app.apply_url_state("#/blocks/settings-01");
        let first = app.current_main_scroll_id();
        app.apply_url_state("#/blocks/chat-channels");
        assert_ne!(app.current_main_scroll_id(), first);
        app.apply_url_state("#/blocks");
        assert_eq!(app.current_main_scroll_id(), crate::SCROLL_MAIN + 102);
    }

    #[test]
    fn a_category_narrows_to_a_subgroup_and_can_be_a_list() {
        let mut app = DocsApp::new(Route::Blocks);
        app.apply_url_state("#/blocks");
        app.blocks.filter_category = Some(crate::blocks::catalog::BlockCategory::Banner);
        let mut h = TestHarness::with_size(app, 1440.0, 900.0);
        h.advance(0.5);
        assert!(h.click("System notices"));
        h.advance(0.5);
        assert!(h.click("List"));
        h.advance(0.5);
        let labels = h.arena().nodes.iter().filter_map(|n| n.accessible.as_ref());
        let labels: Vec<_> = labels.map(|a| a.label.to_string()).collect();
        let banners = BLOCKS.iter().filter(|b| b.slug.starts_with("banner-"));
        for b in banners {
            let shown = labels.iter().any(|l| l == b.title);
            assert_eq!(shown, b.subgroup == "System notices", "{}", b.slug);
        }
    }
}
