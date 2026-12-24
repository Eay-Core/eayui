//! All-blocks overview grid and its cards.

use super::miniature::near_view;
use crate::DocsApp;
use crate::blocks::catalog::BlockCategory;
use crate::blocks::catalog::{BLOCKS, BlockEntry, block_matches_query};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, SegmentOption,
    SegmentedControl, SegmentedSize, Separator,
};
use eayui_core::{
    AccessRole, Accessible, Action, CursorStyle, NodeId, UiArena, auto_set_action, div, text,
    text_bold, text_medium, text_mono, text_no_wrap, text_semibold,
};

/// Blocks of one category on the full gallery page.
const PER_CATEGORY: usize = 4;
const CARD_PAD: f32 = 8.0;
const ROW_ANCHOR: u64 = 0x4D49_4E52_0000_0000;
const VIEW_KEY: u64 = 0x424C_5649_4557;
const SUBGROUP_KEY: u64 = 0x424C_5355_4200;

/// How the gallery shows blocks.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum View {
    Large,
    Small,
    List,
}

impl View {
    const ALL: [(Self, &'static str, IconKind); 3] = [
        (Self::Large, "Large", IconKind::Grid),
        (Self::Small, "Small", IconKind::Grid3x3),
        (Self::List, "List", IconKind::List),
    ];
}

/// Where the next cards go.
pub(super) struct Flow {
    pub view: View,
    /// Expected place of the next row on the page.
    pub y: f32,
    /// Tells the rows of one filter from those of another.
    pub salt: u64,
}

impl DocsApp {
    pub(super) fn render_all_blocks_overview(&self, arena: &mut UiArena, avail_w: f32) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let query = self.blocks.sidebar_query.trim();
        let active_cat = self.blocks.filter_category;
        let mut matching: Vec<&BlockEntry> = BLOCKS
            .iter()
            .filter(|b| {
                active_cat.is_none_or(|cat| b.category == cat) && block_matches_query(b, query)
            })
            .collect();
        let view = View::ALL[arena.auto_int(VIEW_KEY, 0, 0, 2) as usize].0;
        let mut salt = view as u64;
        let mut chips = None;
        if let Some(cat) = active_cat {
            let (row, subgroup) = self.render_subgroup_chips(arena, cat, &matching);
            chips = row;
            if let Some((i, name)) = subgroup {
                matching.retain(|b| b.subgroup == name);
                salt |= (i as u64 + 1) << 2;
            }
            salt |= (cat.index() as u64 + 1) << 8;
        }

        let mut header_left = Vec::new();
        if !self.blocks.sidebar_open && arena.viewport_width >= 820.0 {
            header_left.push(
                div()
                    .row()
                    .w(28.0)
                    .h(28.0)
                    .shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(t.radius.sm)
                    .border(1.0, c.border)
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(crate::Msg::from(
                        crate::block_msg::ExplorerBlockMsg::BlocksToggleSidebar,
                    ))
                    .child(
                        Icon::new(IconKind::PanelLeftOpen)
                            .size(14.0)
                            .color(c.text_muted)
                            .build(arena, t),
                    )
                    .build(arena),
            );
        }
        let heading_str = active_cat.map_or_else(
            || "All Blocks".to_string(),
            |cat| format!("{} Blocks", cat.label()),
        );
        header_left.push(text_bold(arena, heading_str, c.text, 30.0));
        header_left.push(
            Badge::new(format!("{} templates", matching.len()))
                .tone(BadgeTone::Accent)
                .build(arena, t),
        );
        if active_cat.is_some() {
            header_left.push(
                Button::new(format!("Show all {}", BLOCKS.len()))
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(
                        crate::block_msg::ExplorerBlockMsg::BlocksShowAll,
                    ))
                    .build(arena, t),
            );
        }

        let title = div()
            .row()
            .wrap()
            .items_center()
            .gap(10.0)
            .children(header_left)
            .build(arena);
        let views = View::ALL.iter().enumerate().map(|(i, (_, label, icon))| {
            let set = Action::from_id(auto_set_action(VIEW_KEY, i as u16));
            SegmentOption::new(label, set).icon(*icon)
        });
        let views = SegmentedControl::new(views, view as usize)
            .size(SegmentedSize::Sm)
            .build(arena, t);
        let title_row = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(10.0)
            .children([title, views])
            .build(arena);
        let subtitle = text(
            arena,
            "Screens and sections to copy into your app. Each one works: open it to try it, resize it and take its code.",
            c.text_muted,
            14.0,
        );

        let mut sections = vec![title_row, subtitle];
        sections.extend(chips);
        sections.push(Separator::horizontal().build(arena, t));
        if matching.is_empty() {
            sections.push(
                div()
                    .col()
                    .w_full()
                    .items_center()
                    .gap(10.0)
                    .py(36.0)
                    .rounded(t.radius.lg)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .children([
                        text_semibold(
                            arena,
                            format!("No blocks found for \"{}\"", query),
                            c.text,
                            15.0,
                        ),
                        Button::new("Clear filter")
                            .variant(ButtonVariant::Outline)
                            .size(ControlSize::Sm)
                            .on_click(crate::Msg::from(
                                crate::block_msg::ExplorerBlockMsg::BlocksClearSearch,
                            ))
                            .build(arena, t),
                    ])
                    .build(arena),
            );
        } else {
            // The full gallery shows the start of each category, a category shows all of its
            // blocks by subgroup. Subgroups of one block each, and search results, share a grid.
            let mut flow = Flow {
                view,
                y: 140.0,
                salt,
            };
            let same_group = |a: &&BlockEntry, b: &&BlockEntry| a.subgroup == b.subgroup;
            if active_cat.is_none() && query.is_empty() {
                for group in matching.chunk_by(|a, b| a.category == b.category) {
                    let shown = match view {
                        View::List => group,
                        _ => &group[..group.len().min(PER_CATEGORY)],
                    };
                    let hidden = shown.len() < group.len();
                    sections.push(self.render_category_heading(arena, group, hidden));
                    flow.y += 60.0;
                    sections.push(self.render_block_cards(arena, shown, avail_w, &mut flow));
                }
            } else if active_cat.is_some() && matching.windows(2).any(|w| same_group(&w[0], &w[1]))
            {
                for group in matching.chunk_by(same_group) {
                    sections.push(self.render_group_heading(
                        arena,
                        group[0].subgroup,
                        group.len(),
                        None,
                    ));
                    flow.y += 60.0;
                    sections.push(self.render_block_cards(arena, group, avail_w, &mut flow));
                }
            } else {
                sections.push(self.render_block_cards(arena, &matching, avail_w, &mut flow));
            }
        }

        div()
            .col()
            .w_full()
            .gap(16.0)
            .pb(48.0)
            .children(sections)
            .build(arena)
    }

    /// A category heading, with a way to see all of its blocks when some are `hidden`.
    fn render_category_heading(
        &self,
        arena: &mut UiArena,
        group: &[&BlockEntry],
        hidden: bool,
    ) -> NodeId {
        let category = group[0].category;
        let all = hidden.then(|| {
            Button::new(format!("See all {}", group.len()))
                .variant(ButtonVariant::Ghost)
                .size(ControlSize::Sm)
                .trailing_icon(IconKind::ArrowRight)
                .on_click(crate::Msg::from(
                    crate::block_msg::ExplorerBlockMsg::BlocksShowCatBase(category.index()),
                ))
                .build(arena, &self.theme)
        });
        self.render_group_heading(arena, category.label(), group.len(), all)
    }

    /// Name of a group of blocks, how many there are, and an optional control at the end.
    fn render_group_heading(
        &self,
        arena: &mut UiArena,
        name: &str,
        count: usize,
        end: Option<NodeId>,
    ) -> NodeId {
        let c = &self.theme.colors;
        let name = text_semibold(arena, name, c.text, 18.0);
        let count = text_mono(arena, count.to_string(), c.text_muted, 12.0);
        let label = div()
            .row()
            .items_center()
            .gap(8.0)
            .children([name, count])
            .build(arena);
        div()
            .row()
            .w_full()
            .h(32.0)
            .mt(12.0)
            .items_center()
            .justify_between()
            .child(label)
            .children(end)
            .build(arena)
    }

    /// Chips that narrow category `cat` to one subgroup, and the chosen one.
    fn render_subgroup_chips(
        &self,
        arena: &mut UiArena,
        cat: BlockCategory,
        blocks: &[&BlockEntry],
    ) -> (Option<NodeId>, Option<(usize, &'static str)>) {
        let (t, c) = (&self.theme, &self.theme.colors);
        let groups: Vec<_> = blocks
            .chunk_by(|a, b| a.subgroup == b.subgroup)
            .map(|g| (g[0].subgroup, g.len()))
            .collect();
        if groups.len() < 2 {
            return (None, None);
        }
        let key = SUBGROUP_KEY + cat.index() as u64;
        let active = arena.auto_int(key, 0, 0, groups.len() as i64) as usize;
        let all = std::iter::once(("All", blocks.len()));
        let chips: Vec<NodeId> = all
            .chain(groups.iter().copied())
            .enumerate()
            .map(|(i, (name, count))| {
                let on = i == active;
                let color = if on { c.text } else { c.text_secondary };
                let label = text_medium(arena, name, color, 12.0);
                let count = text_mono(arena, count.to_string(), c.text_muted, 11.0);
                let access = Accessible::new(AccessRole::Button, name).selected(on);
                div()
                    .row()
                    .shrink_0()
                    .items_center()
                    .gap(6.0)
                    .px(12.0)
                    .py(6.0)
                    .rounded(t.radius.full)
                    .bg(if on { c.elevated } else { c.surface })
                    .border(1.0, if on { c.border_strong } else { c.border })
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(Action::from_id(auto_set_action(key, i as u16)))
                    .accessible(access)
                    .children([text_no_wrap(arena, label), count])
                    .build(arena)
            })
            .collect();
        let row = div()
            .row()
            .wrap()
            .w_full()
            .gap(8.0)
            .children(chips)
            .build(arena);
        let chosen = active.checked_sub(1).map(|i| (i, groups[i].0));
        (Some(row), chosen)
    }

    /// Blocks as rows of cards, or as a list.
    pub(super) fn render_block_cards(
        &self,
        arena: &mut UiArena,
        blocks: &[&BlockEntry],
        avail_w: f32,
        flow: &mut Flow,
    ) -> NodeId {
        const GAP: f32 = 16.0;
        let small = match flow.view {
            View::List => return self.render_block_list(arena, blocks),
            view => view == View::Small,
        };
        let cols = match (avail_w >= 620.0, small) {
            (false, false) => 1,
            (true, false) => 2,
            (_, true) => (avail_w / 260.0).clamp(2.0, 4.0) as usize,
        };
        let card_w = (avail_w - GAP * (cols as f32 - 1.0)) / cols as f32;
        let size = (card_w - CARD_PAD * 2.0, (card_w * 0.56).round());
        let row_h = size.1 + if small { 64.0 } else { 86.0 };
        let mut rows = Vec::new();
        for chunk in blocks.chunks(cols) {
            let anchor = ROW_ANCHOR ^ (flow.salt << 16) ^ chunk[0].index as u64;
            let live = near_view(arena, anchor, flow.y, row_h);
            flow.y += row_h + GAP;
            let mut kids: Vec<NodeId> = chunk
                .iter()
                .map(|b| self.render_block_overview_card(arena, b, size, live, small))
                .collect();
            while kids.len() < cols {
                kids.push(div().grow(1.0).basis(0.0).min_w(0.0).build(arena));
            }
            rows.push(
                div()
                    .row()
                    .w_full()
                    .gap(GAP)
                    .anchor(anchor)
                    .children(kids)
                    .build(arena),
            );
        }
        div().col().w_full().gap(GAP).children(rows).build(arena)
    }

    fn render_block_overview_card(
        &self,
        arena: &mut UiArena,
        b: &BlockEntry,
        size: (f32, f32),
        live: bool,
        small: bool,
    ) -> NodeId {
        let c = &self.theme.colors;
        let picture = self.render_block_miniature(arena, b, size, live);
        let subgroup = text(arena, b.subgroup, c.text_muted, 11.5);
        let words = if small {
            [text_medium(arena, b.short_name, c.text, 13.0), subgroup]
        } else {
            let title = text_semibold(arena, b.title, c.text, 14.0);
            let title = div().grow(1.0).min_w(0.0).child(title).build(arena);
            let head = div()
                .row()
                .w_full()
                .items_center()
                .gap(10.0)
                .children([title, text_no_wrap(arena, subgroup)])
                .build(arena);
            [head, text(arena, b.summary, c.text_muted, 12.5)]
        };
        let words = div()
            .col()
            .w_full()
            .gap(4.0)
            .px(4.0)
            .pb(4.0)
            .children(words)
            .build(arena);
        div()
            .col()
            .grow(1.0)
            .basis(0.0)
            .min_w(0.0)
            .gap(10.0)
            .p(CARD_PAD)
            .rounded(self.theme.radius.lg)
            .bg(c.surface)
            .border(1.0, c.border)
            .hover_bg(c.elevated)
            .hover_lift(2.0)
            .cursor(CursorStyle::Pointer)
            .on_click(crate::Msg::from(
                crate::block_msg::ExplorerBlockMsg::BlocksSelectBase(b.index),
            ))
            .accessible(Accessible::new(AccessRole::Button, b.title))
            .children([picture, words])
            .build(arena)
    }

    /// One line per block, without pictures.
    fn render_block_list(&self, arena: &mut UiArena, blocks: &[&BlockEntry]) -> NodeId {
        let (t, c) = (&self.theme, &self.theme.colors);
        let mut rows = Vec::new();
        for b in blocks {
            if !rows.is_empty() {
                rows.push(Separator::horizontal().build(arena, t));
            }
            let title = text_medium(arena, b.title, c.text, 13.5);
            let subgroup = text(arena, b.subgroup, c.text_muted, 12.0);
            let title = div().grow(1.0).min_w(0.0).child(title).build(arena);
            let arrow = Icon::new(IconKind::ChevronRight)
                .size(14.0)
                .color(c.text_muted)
                .build(arena, t);
            rows.push(
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(10.0)
                    .px(14.0)
                    .py(11.0)
                    .hover_bg(c.elevated)
                    .cursor(CursorStyle::Pointer)
                    .on_click(crate::Msg::from(
                        crate::block_msg::ExplorerBlockMsg::BlocksSelectBase(b.index),
                    ))
                    .accessible(Accessible::new(AccessRole::Button, b.title))
                    .children([title, text_no_wrap(arena, subgroup), arrow])
                    .build(arena),
            );
        }
        div()
            .col()
            .w_full()
            .rounded(t.radius.lg)
            .clip()
            .bg(c.surface)
            .border(1.0, c.border)
            .children(rows)
            .build(arena)
    }
}
