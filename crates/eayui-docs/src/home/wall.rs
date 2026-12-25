//! The wall of widgets on the Home page. Every Shuffle deals the next hand of [`DECK`].

use crate::DocsApp;
use crate::blocks::catalog::find_block_by_index;
use eayui_components::{Icon, IconKind, ui};
use eayui_core::{AccessRole, Accessible, CursorStyle, NodeId, Rgba, UiArena};

/// What one card of the wall draws.
#[derive(Clone, Copy)]
enum Card {
    /// The block with this index, live, with a link to its page.
    Block(usize),
    /// A card made for this page, from the accent tint and the column width.
    Own(fn(&DocsApp, &mut UiArena, Rgba, f32) -> NodeId),
}
use Card::{Block, Own};

/// All cards, in dealing order. The short ones come last in each hand of twelve, so the columns
/// end at about the same height.
const DECK: [Card; 30] = [
    Block(382),
    Block(344),
    Own(|a, arena, tint, _| a.render_home_object_orders_card(arena, tint)),
    Block(360),
    Block(341),
    Block(386),
    Block(315),
    Block(384),
    Own(|a, arena, tint, _| a.render_home_chat_card(arena, tint)),
    Block(352),
    Block(385),
    Own(|a, arena, tint, w| a.render_home_audio_card(arena, tint, w)),
    // ──
    Block(346),
    Own(|a, arena, tint, _| a.render_home_agent_card(arena, tint)),
    Block(383),
    Block(345),
    Block(349),
    Block(380),
    Own(|a, arena, tint, w| a.render_home_sheet_card(arena, tint, w)),
    Block(350),
    Block(362),
    Block(313),
    Own(|a, arena, tint, w| a.render_home_builds_guide_card(arena, tint, w - 44.0)),
    Own(|a, arena, tint, _| a.render_home_notifications_card(arena, tint)),
    // ──
    Block(366),
    Block(351),
    Block(369),
    Block(312),
    Own(|a, arena, tint, w| a.render_home_focus_tasks_card(arena, tint, w - 44.0)),
    Own(|a, arena, tint, _| a.render_home_pricing_card(arena, tint)),
];

/// Places in [`DECK`] of the cards on the wall after `shuffles`, for a wall of `cols` columns.
fn hand(shuffles: u64, cols: usize) -> impl Iterator<Item = usize> {
    let n = [6, 8, 10, 12][cols.clamp(1, 4) - 1];
    let first = shuffles as usize % DECK.len() * n;
    (first..first + n).map(|i| i % DECK.len())
}

impl DocsApp {
    /// The cards on the wall now, each with its place in the deck.
    pub(super) fn render_home_wall(
        &self,
        arena: &mut UiArena,
        cols: usize,
        col_w: f32,
        tint: Rgba,
    ) -> Vec<(usize, NodeId)> {
        hand(self.home.anim_generation, cols)
            .map(|slot| {
                let node = match DECK[slot] {
                    Own(draw) => draw(self, arena, tint, col_w),
                    Block(index) => self.render_home_block_card(arena, index, tint, col_w),
                };
                (slot, node)
            })
            .collect()
    }

    /// Block `index` in the shell of the other cards, over a line that opens its page.
    fn render_home_block_card(
        &self,
        arena: &mut UiArena,
        index: usize,
        tint: Rgba,
        col_w: f32,
    ) -> NodeId {
        let (t, c) = (&self.theme, &self.theme.colors);
        self.blocks.miniature.set(true);
        let block = self.render_block_by_index(arena, index, col_w, 0);
        self.blocks.miniature.set(false);
        // The card brings the surface, so the block's own frame would only double it.
        let frame = &mut arena.nodes[block].style;
        frame.bg = None;
        frame.border_width = 0.0;
        frame.border_color = None;

        let title = find_block_by_index(index).map_or("", |b| b.title);
        let card = ui!(arena, t =>
            Column(
                w_full,
                min_w: 0.0,
                clip,
                children: [
                    block,
                    Row(
                        w_full,
                        items_center,
                        gap: 8.0,
                        px: 16.0,
                        py: 10.0,
                        hover_bg: c.hover,
                        cursor: CursorStyle::Pointer,
                        on_click: crate::Msg::from(
                            crate::block_msg::ExplorerBlockMsg::BlocksSelectBase(index),
                        ),
                        accessible: Accessible::new(AccessRole::Link, format!("Open {title}")),
                        children: [
                            Container(
                                grow: 1.0,
                                basis: 0.0,
                                min_w: 0.0,
                                child: Text(title, color: c.text_muted, size: 12.0),
                            ),
                            Icon(IconKind::ArrowUpRight, size: 13.0, color: c.text_muted),
                        ],
                    ),
                ],
            )
        );
        self.studio_surface(arena, tint, false, card)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Route;
    use eayui_core::TestHarness;

    #[test]
    fn shuffling_deals_every_card_and_never_one_twice_on_a_wall() {
        for cols in 1..=4 {
            let mut seen = std::collections::HashSet::new();
            for shuffles in 0..DECK.len() as u64 {
                let wall: Vec<_> = hand(shuffles, cols).collect();
                let unique: std::collections::HashSet<_> = wall.iter().copied().collect();
                assert_eq!(unique.len(), wall.len());
                seen.extend(unique);
            }
            assert_eq!(seen.len(), DECK.len());
            assert!(hand(u64::MAX, cols).all(|slot| slot < DECK.len()));
        }
    }

    #[test]
    fn shuffle_changes_the_wall_and_a_card_opens_its_block() {
        let mut h = TestHarness::with_size(DocsApp::new(Route::Home), 1440.0, 3000.0);
        h.advance(1.0);
        let second = find_block_by_index(346).unwrap();
        assert!(!h.click(&format!("Open {}", second.title)));
        assert!(h.click("Shuffle"));
        h.advance(1.0);
        assert!(h.click(&format!("Open {}", second.title)));
        assert_eq!(h.app().blocks.selected_block, Some(346));
        assert_eq!(h.app().route, Route::Blocks);
    }
}
