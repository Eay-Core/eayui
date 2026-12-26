//! The wall of widgets on the Home page. Every Shuffle deals the next hand of [`DECK`].

use crate::DocsApp;
use crate::blocks::catalog::find_block_by_index;
use eayui_components::{Gradient, Icon, IconKind, ui};
use eayui_core::{AccessRole, Accessible, CursorStyle, NodeId, Rgba, UiArena, div};

/// What one card of the wall draws.
#[derive(Clone, Copy)]
enum Card {
    /// The block with this index, live, with a link to its page.
    Block(usize),
    /// A card made for this page, from the accent tint and the column width.
    Own(fn(&DocsApp, &mut UiArena, Rgba, f32) -> NodeId),
}
use Card::{Block, Own};

/// All cards, in dealing order.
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
    Block(405),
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

/// Stops of the fade into the page, from clear to solid.
const FADE: [f32; 5] = [0.0, 0.2, 0.55, 0.86, 1.0];
/// Tracks the content of the page, to know how much is left below the window.
pub(super) const PAGE_KEY: u64 = 0xEA_0A4E;

/// Deals cards of these heights into `cols` columns that end at about the same height.
/// The first card of each column stays, so the top of the wall keeps its order.
fn deal(heights: &[f32], cols: usize) -> Vec<Vec<usize>> {
    // One start can get stuck with uneven columns; the best of these rarely does.
    let deals = (0..40).map(|start| deal_from(heights, cols, start));
    let best = deals.min_by(|(_, a), (_, b)| a.total_cmp(b));
    best.map_or_else(Vec::new, |(columns, _)| columns)
}

/// One way to deal the cards, and how far apart the ends of its columns are.
fn deal_from(heights: &[f32], cols: usize, start: usize) -> (Vec<Vec<usize>>, f32) {
    let mut columns: Vec<Vec<usize>> = vec![Vec::new(); cols];
    let mut ends = vec![0.0_f32; cols];
    let mut order: Vec<usize> = (0..heights.len()).collect();
    if let Some(rest) = order.get_mut(cols..) {
        rest.sort_by(|&a, &b| heights[b].total_cmp(&heights[a]));
        let by = start % rest.len().max(1);
        rest.rotate_left(by);
        if start > rest.len() {
            rest[by / 2..].reverse();
        }
    }
    for i in order {
        let shortest = (0..cols).min_by(|&a, &b| ends[a].total_cmp(&ends[b]));
        let col = if i < cols { i } else { shortest.unwrap_or(0) };
        columns[col].push(i);
        ends[col] += heights[i];
    }
    // Swap or move cards between two columns while that brings their ends closer.
    for _ in 0..64 {
        let mut best = (1.0, 0, 0, 0, 0, 0.0);
        for (a, b) in (0..cols * cols).map(|p| (p / cols, p % cols)) {
            for i in 1..columns[a].len() {
                for j in 1..=columns[b].len() {
                    let back = columns[b].get(j).map_or(0.0, |&card| heights[card]);
                    let moved = heights[columns[a][i]] - back;
                    let gain = moved * (ends[a] - ends[b] - moved);
                    if moved > 0.0 && gain > best.0 {
                        best = (gain, a, b, i, j, moved);
                    }
                }
            }
        }
        let (_, a, b, i, j, moved) = best;
        if moved == 0.0 {
            break;
        }
        let card = columns[a].swap_remove(i);
        if j < columns[b].len() {
            let back = columns[b].swap_remove(j);
            columns[a].push(back);
        }
        columns[b].push(card);
        ends[a] -= moved;
        ends[b] += moved;
    }
    for column in &mut columns {
        column.sort_unstable();
    }
    let apart = ends.iter().copied().fold(0.0, f32::max)
        - ends.iter().copied().fold(f32::INFINITY, f32::min);
    (columns, apart)
}

/// Places in [`DECK`] of the cards on the wall after `shuffles`, for a wall of `cols` columns.
fn hand(shuffles: u64, cols: usize) -> impl Iterator<Item = usize> {
    let n = [6, 10, 13, 16][cols.clamp(1, 4) - 1];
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

    /// The cards in columns that all end on one line: what is left over goes between the cards.
    pub(super) fn render_home_columns(
        &self,
        arena: &mut UiArena,
        keys: &[u64],
        cards: &[NodeId],
        cols: usize,
        col_w: f32,
        gap: f32,
    ) -> NodeId {
        // Heights of the last frame, if the cards had this width in it.
        let measured: Vec<Option<f32>> = keys
            .iter()
            .map(|&key| {
                let r = arena.tracked_bounds(key)?;
                ((r.width - col_w).abs() < 1.0).then_some(r.height + gap)
            })
            .collect();
        let made_for = (keys.to_vec(), cols, col_w as i32);
        let mut kept = self.home.wall.borrow_mut();
        let columns = match kept.as_ref() {
            Some((key, columns)) if *key == made_for => columns.clone(),
            _ => {
                let heights: Vec<f32> = measured.iter().map(|h| h.unwrap_or(400.0)).collect();
                let columns = deal(&heights, cols);
                if measured.iter().all(Option::is_some) {
                    *kept = Some((made_for, columns.clone()));
                }
                columns
            }
        };
        let columns: Vec<NodeId> = columns
            .into_iter()
            .map(|column| {
                let cards: Vec<NodeId> = column
                    .into_iter()
                    // A width in pixels: a percentage makes rows that wrap count as taller than they are.
                    .map(|i| {
                        let card = div().w(col_w).shrink_0().track_bounds(keys[i]);
                        card.child(cards[i]).build(arena)
                    })
                    .collect();
                let column = div().col().w(col_w).justify_between().gap(gap);
                column.children(cards).build(arena)
            })
            .collect();
        let row = div().row().w_full().items_stretch().gap(gap);
        row.children(columns).build(arena)
    }

    /// A fade over the bottom of the window, as long as there is more page to scroll to.
    pub(super) fn home_scroll_fade(&self, arena: &mut UiArena, body_h: f32) -> Option<NodeId> {
        let h = (body_h * 0.24).clamp(90.0, 200.0);
        let left = arena
            .tracked_bounds(PAGE_KEY)
            .map_or(h, |page| page.y + page.height - arena.viewport_height);
        let strength = (left / h).clamp(0.0, 1.0);
        let stops = FADE.map(|a| self.theme.colors.canvas.with_alpha(a * strength));
        (strength > 0.0).then(|| {
            div()
                .absolute()
                .inset(None, Some(0.0), Some(0.0), Some(0.0))
                .h(h)
                // Over the page, whose scroll view is on layer 2.
                .z_index(4)
                .bg_gradient(Gradient::linear_stops(180.0, &stops))
                .build(arena)
        })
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
    fn all_columns_end_on_one_line_without_wide_gaps() {
        for (w, shuffles) in [(760.0, 3), (1100.0, 30), (1440.0, 15)] {
            let mut h = TestHarness::with_size(DocsApp::new(Route::Home), w, 900.0);
            for shuffle in 0..shuffles {
                h.app_mut().home.anim_generation = shuffle;
                for _ in 0..4 {
                    h.advance(1.0);
                }
                let mut columns = std::collections::BTreeMap::<i32, Vec<(f32, f32)>>::new();
                let cols = h.app().home.wall.borrow().as_ref().unwrap().0.1;
                for slot in hand(shuffle, cols) {
                    let r = h.arena().tracked_bounds(0xEA_0A50 + slot as u64).unwrap();
                    let column = columns.entry(r.x as i32).or_default();
                    column.push((r.y, r.y + r.height));
                }
                let mut ends = Vec::new();
                let mut widest = 0.0_f32;
                for cards in columns.values_mut() {
                    cards.sort_by(|a, b| a.0.total_cmp(&b.0));
                    widest = cards
                        .windows(2)
                        .map(|p| p[1].0 - p[0].1)
                        .fold(widest, f32::max);
                    ends.push(cards.last().unwrap().1);
                }
                assert!(
                    ends.iter().all(|end| (end - ends[0]).abs() < 1.0),
                    "{ends:?}"
                );
                assert!(widest < 32.0, "{w} #{shuffle}: {widest}");
            }
        }
    }

    #[test]
    fn the_fade_over_the_window_goes_away_at_the_end_of_the_page() {
        let mut h = TestHarness::with_size(DocsApp::new(Route::Home), 1440.0, 900.0);
        h.advance(1.0);
        h.advance(1.0);
        let faded = |h: &TestHarness<DocsApp>| {
            h.arena().nodes.iter().any(|n| {
                n.style.z_index == 4 && n.style.gradient.is_some() && n.computed_bounds.y > 600.0
            })
        };
        assert!(faded(&h));
        h.arena_mut().set_scroll_offset(crate::SCROLL_HOME, 1.0e6);
        for _ in 0..4 {
            h.advance(1.0);
        }
        assert!(!faded(&h));
    }

    #[test]
    fn shuffle_changes_the_wall_and_a_card_opens_its_block() {
        let mut h = TestHarness::with_size(DocsApp::new(Route::Home), 1440.0, 3000.0);
        h.advance(1.0);
        let second = find_block_by_index(362).unwrap();
        assert!(!h.click(&format!("Open {}", second.title)));
        assert!(h.click("Shuffle"));
        h.advance(1.0);
        assert!(h.click(&format!("Open {}", second.title)));
        assert_eq!(h.app().blocks.selected_block, Some(362));
        assert_eq!(h.app().route, Route::Blocks);
    }
}
