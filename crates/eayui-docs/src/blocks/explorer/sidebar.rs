//! Collapsible left explorer sidebar for `/blocks` with top pill search filter,
//! "All blocks" overview trigger, and expandable category tree with item counts.

use crate::blocks::catalog::{BLOCKS, BlockCategory, BlockEntry, block_matches_query};
use crate::blocks::state::{
    ACT_BLOCKS_CAT_TOGGLE_BASE, ACT_BLOCKS_CLEAR_SEARCH, ACT_BLOCKS_NEXT, ACT_BLOCKS_PREV,
    ACT_BLOCKS_SELECT_BASE, ACT_BLOCKS_SHOW_ALL, ACT_BLOCKS_SHOW_CAT_BASE,
    ACT_BLOCKS_TOGGLE_SIDEBAR, ACT_BLOCKS_TOGGLE_SWITCHER,
};
use crate::chrome_sidebar::{PANEL_INSET, floating_panel};
use crate::detail_sections::render_explorer_switcher_menu;
use crate::fields::FIELD_BLOCKS_SEARCH;
use crate::{DocsApp, SCROLL_BLOCKS_SIDEBAR};
use eayui_components::{
    Icon, IconKind, SidebarResizeState, SidebarSide, build_sidebar_resize_handle,
};
use eayui_core::{
    ActionId, CursorStyle, EayTheme, NodeId, UiArena, auto_field_action, auto_field_of, div, text,
    text_medium, text_mono, text_no_wrap, text_semibold,
};

/// Shared sleek pill search input built on `arena.text_field(...)` for both
/// `/blocks` and `/components` sidebars.
pub(crate) fn render_sidebar_search_pill(
    arena: &mut UiArena,
    theme: &EayTheme,
    field_id: u64,
    value: &str,
    placeholder: &str,
    clear_action: ActionId,
) -> NodeId {
    let c = &theme.colors;
    let click_act = auto_field_action(field_id);
    let key = auto_field_of(click_act).unwrap_or(field_id);
    let (_, focused) = arena.text_field(field_id, value, Some(|ch: char| ch != '\n'));

    let lead_ic = Icon::new(IconKind::ListFilter)
        .size(13.0)
        .color(if focused { c.text } else { c.text_muted })
        .build(arena, theme);
    let txt_node = if value.is_empty() {
        text(arena, placeholder, c.text_muted, 12.0)
    } else {
        let n = text(arena, value, c.text, 12.0);
        arena.bind_auto_field_text(key, n, c.focus_ring, c.accent.with_alpha(0.32));
        n
    };
    let txt_wrap = div().row().grow(1.0).min_w(0.0).items_center().clip()
        .child(text_no_wrap(arena, txt_node)).build(arena);

    let mut kids = vec![lead_ic, txt_wrap];
    if !value.is_empty() {
        let clear_ic = Icon::new(IconKind::Close).size(11.0).color(c.text_muted).build(arena, theme);
        kids.push(
            div().row().w(18.0).h(18.0).shrink_0().items_center().justify_center()
                .rounded(theme.radius.full).hover_bg(c.hover).cursor(CursorStyle::Pointer)
                .on_click(clear_action).child(clear_ic).build(arena),
        );
    }
    let border_c = if focused { c.focus_ring } else { c.border_strong.with_alpha(0.75) };
    div()
        .row().w_full().items_center().gap(7.0).px(11.0).py(7.0).rounded(theme.radius.full)
        .bg(c.canvas.with_alpha(if theme.is_dark() { 0.82 } else { 0.96 }))
        .border(1.0, border_c).cursor(CursorStyle::Text).on_click(click_act)
        .children(kids).build(arena)
}

impl DocsApp {
    /// Renders the collapsible & resizable `/blocks` left explorer sidebar with
    /// spring-animated category/subgroup folds and top search filter.
    pub(crate) fn render_blocks_sidebar(
        &self,
        arena: &mut UiArena,
        anim_w: f32,
        open_t: f32,
        resize: SidebarResizeState,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let query = self.blocks.sidebar_query.trim();
        let searching = !query.is_empty();

        // Top switcher header: [Blocks | 22] + collapse button
        let grid_ic = Icon::new(IconKind::LayoutGrid)
            .size(14.0)
            .color(c.text)
            .build(arena, t);
        let hdr_lbl = text_semibold(arena, "Blocks", c.text, 13.0);
        let cnt_txt = text_mono(arena, format!("{}", BLOCKS.len()), c.text_muted, 11.0);
        let hdr_left = div()
            .row()
            .items_center()
            .gap(8.0)
            .children([grid_ic, text_no_wrap(arena, hdr_lbl)])
            .build(arena);
        let hdr_right = div()
            .row()
            .items_center()
            .gap(6.0)
            .children([
                text_no_wrap(arena, cnt_txt),
                Icon::new(IconKind::ChevronsUpDown)
                    .size(12.0)
                    .color(c.text_muted)
                    .build(arena, t),
            ])
            .build(arena);
        let header_pill = div()
            .row()
            .grow(1.0)
            .min_w(0.0)
            .items_center()
            .justify_between()
            .px(10.0)
            .py(7.0)
            .rounded(t.radius.md)
            .bg(c.elevated.with_alpha(if self.nav.glass { 0.36 } else { 0.65 }))
            .border(1.0, c.border.with_alpha(if self.nav.glass { 0.55 } else { 1.0 }))
            .hover_bg(c.hover)
            .cursor(CursorStyle::Pointer)
            .on_click(ACT_BLOCKS_TOGGLE_SWITCHER)
            .children([hdr_left, hdr_right])
            .build(arena);

        let collapse_btn = div()
            .row()
            .w(30.0)
            .h(30.0)
            .shrink_0()
            .items_center()
            .justify_center()
            .rounded(t.radius.md)
            .border(1.0, c.border)
            .hover_bg(c.hover)
            .cursor(CursorStyle::Pointer)
            .on_click(ACT_BLOCKS_TOGGLE_SIDEBAR)
            .child(
                Icon::new(IconKind::PanelLeftClose)
                    .size(14.0)
                    .color(c.text_muted)
                    .build(arena, t),
            )
            .build(arena);

        let top_row = div()
            .row()
            .w_full()
            .items_center()
            .gap(6.0)
            .children([header_pill, collapse_btn])
            .build(arena);

        let search_pill = render_sidebar_search_pill(
            arena,
            t,
            FIELD_BLOCKS_SEARCH,
            &self.blocks.sidebar_query,
            "Filter blocks",
            ACT_BLOCKS_CLEAR_SEARCH,
        );

        let mut pinned_kids = vec![top_row];
        if let Some(menu) = arena.collapsible_box(0xB10C_5017_0001, self.blocks.switcher_open, |arena| {
            render_explorer_switcher_menu(arena, t, false)
        }) {
            pinned_kids.push(menu);
        }
        pinned_kids.push(search_pill);

        let pinned_top = div()
            .col()
            .w_full()
            .gap(8.0)
            .px(10.0)
            .pt(10.0)
            .pb(8.0)
            .border_sides(eayui_core::BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
            .children(pinned_kids)
            .build(arena);

        // Scrollable tree list
        let mut items: Vec<NodeId> = Vec::new();

        // "All blocks" overview link
        let all_active = self.blocks.selected_block.is_none() && self.blocks.filter_category.is_none();
        let all_lbl = if all_active {
            text_semibold(arena, "All blocks", c.text, 12.5)
        } else {
            text(arena, "All blocks", c.text_muted, 12.5)
        };
        let mut all_row = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(10.0)
            .py(6.0)
            .rounded(t.radius.sm)
            .hover_bg(c.elevated)
            .cursor(CursorStyle::Pointer)
            .on_click(ACT_BLOCKS_SHOW_ALL)
            .child(text_no_wrap(arena, all_lbl));
        if all_active {
            all_row = all_row.bg(c.elevated);
        }
        items.push(all_row.build(arena));

        // Collapsible categories + nested blocks
        let mut matched_any = false;
        for cat in BlockCategory::ALL {
            let cat_blocks: Vec<_> = BLOCKS
                .iter()
                .filter(|b| b.category == cat && block_matches_query(b, query))
                .collect();
            if searching && cat_blocks.is_empty() {
                continue;
            }
            matched_any = true;
            let cat_idx = cat.index();
            let is_open = searching || self.blocks.cats_open[cat_idx];
            let has_active_child = self
                .blocks
                .selected_block
                .is_some_and(|sel| cat_blocks.iter().any(|b| b.index == sel));

            let chev = Icon::new(if is_open {
                IconKind::ChevronDown
            } else {
                IconKind::ChevronRight
            })
            .size(12.0)
            .color(if has_active_child { c.text } else { c.text_muted })
            .build(arena, t);
            let cat_lbl = if is_open || has_active_child {
                text_semibold(arena, cat.label(), c.text, 12.5)
            } else {
                text_medium(arena, cat.label(), c.text_secondary, 12.5)
            };
            let cat_left = div()
                .row()
                .items_center()
                .gap(6.0)
                .min_w(0.0)
                .children([chev, text_no_wrap(arena, cat_lbl)])
                .build(arena);
            let cnt = text_mono(arena, format!("{}", cat_blocks.len()), c.text_muted, 10.5);
            let cat_hdr = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .px(8.0)
                .py(6.0)
                .rounded(t.radius.sm)
                .hover_bg(c.elevated)
                .cursor(CursorStyle::Pointer)
                .on_click(ACT_BLOCKS_CAT_TOGGLE_BASE + cat_idx as u64)
                .children([cat_left, text_no_wrap(arena, cnt)])
                .build(arena);
            items.push(cat_hdr);

            if let Some(cat_box) = arena.collapsible_box(
                0xB10C_CA70_0000_0000 + cat_idx as u64,
                is_open,
                |arena| {
                    let mut child_nodes = Vec::with_capacity(cat_blocks.len() + 1);
                    if !searching {
                        let cat_all_active = self.blocks.selected_block.is_none()
                            && self.blocks.filter_category == Some(cat);
                        let cat_all_txt =
                            format!("All {} blocks", cat.label().to_ascii_lowercase());
                        let cat_all_lbl = if cat_all_active {
                            text_medium(arena, cat_all_txt, c.text, 11.5)
                        } else {
                            text(arena, cat_all_txt, c.text_muted, 11.5)
                        };
                        let mut cat_all_row = div()
                            .row()
                            .w_full()
                            .items_center()
                            .pl(24.0)
                            .pr(8.0)
                            .py(5.0)
                            .rounded(t.radius.sm)
                            .hover_bg(c.elevated)
                            .cursor(CursorStyle::Pointer)
                            .on_click(ACT_BLOCKS_SHOW_CAT_BASE + cat_idx as u64)
                            .child(text_no_wrap(arena, cat_all_lbl));
                        if cat_all_active {
                            cat_all_row = cat_all_row.bg(c.elevated);
                        }
                        child_nodes.push(cat_all_row.build(arena));
                    }
                    let has_subgroups = cat_blocks.iter().any(|b| b.subgroup.is_some());
                    if has_subgroups {
                        let mut group_names: Vec<&'static str> = Vec::new();
                        for b in &cat_blocks {
                            let name = b.subgroup.unwrap_or("Other");
                            if !group_names.contains(&name) {
                                group_names.push(name);
                            }
                        }
                        for (sub_i, &sub_name) in group_names.iter().enumerate() {
                            let sub_blocks: Vec<&BlockEntry> = cat_blocks
                                .iter()
                                .copied()
                                .filter(|b| b.subgroup.unwrap_or("Other") == sub_name)
                                .collect();
                            let sub_key = 0xB10C_50B0u64 ^ ((cat_idx as u64) << 8) ^ (sub_i as u64);
                            let sub_active = self
                                .blocks
                                .selected_block
                                .is_some_and(|sel| sub_blocks.iter().any(|b| b.index == sel));
                            let stored_open = arena.auto_bool(sub_key, sub_i == 0);
                            let sub_open = searching || sub_active || stored_open;
                            let chev = Icon::new(if sub_open {
                                IconKind::ChevronDown
                            } else {
                                IconKind::ChevronRight
                            })
                            .size(11.0)
                            .color(if sub_active { c.text } else { c.text_muted })
                            .build(arena, t);
                            let sub_lbl = text_medium(
                                arena,
                                sub_name,
                                if sub_open || sub_active { c.text } else { c.text_secondary },
                                12.0,
                            );
                            let sub_cnt = text_mono(
                                arena,
                                format!("{}", sub_blocks.len()),
                                c.text_muted,
                                10.5,
                            );
                            let sub_hdr = div()
                                .row()
                                .w_full()
                                .items_center()
                                .justify_between()
                                .pl(18.0)
                                .pr(8.0)
                                .py(5.5)
                                .rounded(t.radius.sm)
                                .hover_bg(c.elevated)
                                .cursor(CursorStyle::Pointer)
                                .on_click(eayui_core::auto_toggle_action(sub_key))
                                .children([
                                    div()
                                        .row()
                                        .items_center()
                                        .gap(6.0)
                                        .children([chev, text_no_wrap(arena, sub_lbl)])
                                        .build(arena),
                                    text_no_wrap(arena, sub_cnt),
                                ])
                                .build(arena);
                            child_nodes.push(sub_hdr);
                            if let Some(sub_box) = arena.collapsible_box(
                                0xB10C_50B0_0000_0000 ^ sub_key,
                                sub_open,
                                |arena| {
                                    let rows: Vec<NodeId> = sub_blocks
                                        .iter()
                                        .map(|b| self.render_sidebar_block_row(arena, b, 34.0))
                                        .collect();
                                    div().col().w_full().gap(1.5).children(rows).build(arena)
                                },
                            ) {
                                child_nodes.push(sub_box);
                            }
                        }
                    } else {
                        for b in cat_blocks {
                            child_nodes.push(self.render_sidebar_block_row(arena, b, 24.0));
                        }
                    }
                    div()
                        .col()
                        .w_full()
                        .gap(1.5)
                        .pb(4.0)
                        .children(child_nodes)
                        .build(arena)
                },
            ) {
                items.push(cat_box);
            }
        }

        if !matched_any {
            let empty_msg = text(
                arena,
                format!("No blocks matching \"{}\"", query),
                c.text_muted,
                12.0,
            );
            let reset_lbl = text_medium(arena, "Clear filter", c.accent, 11.5);
            let reset_btn = div()
                .row()
                .px(10.0)
                .py(4.0)
                .rounded(t.radius.sm)
                .border(1.0, c.border)
                .hover_bg(c.hover)
                .cursor(CursorStyle::Pointer)
                .on_click(ACT_BLOCKS_CLEAR_SEARCH)
                .child(text_no_wrap(arena, reset_lbl))
                .build(arena);
            items.push(
                div()
                    .col()
                    .w_full()
                    .items_center()
                    .gap(8.0)
                    .py(20.0)
                    .px(8.0)
                    .children([empty_msg, reset_btn])
                    .build(arena),
            );
        }

        let scroll_list = div()
            .col()
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .px(8.0)
            .py(8.0)
            .gap(2.0)
            .scroll_y(SCROLL_BLOCKS_SIDEBAR)
            .children(items)
            .build(arena);

        let mut card_kids = vec![pinned_top, scroll_list];
        if open_t > 0.85 {
            card_kids.push(build_sidebar_resize_handle(
                arena,
                t,
                SidebarSide::Left,
                resize.action,
                resize.dragging,
            ));
        }
        let card = floating_panel(arena, t, self.nav.glass)
            .h_full()
            .min_h(0.0)
            .children(card_kids)
            .build(arena);

        div()
            .col()
            .w(anim_w)
            .min_w(anim_w)
            .max_w(anim_w)
            .shrink_0()
            .h_full()
            .min_h(0.0)
            .clip()
            .opacity(open_t)
            .pl(PANEL_INSET * open_t)
            .py(PANEL_INSET)
            .pt(PANEL_INSET + self.glass_top())
            .child(card)
            .build(arena)
    }

    fn render_sidebar_block_row(&self, arena: &mut UiArena, b: &BlockEntry, indent: f32) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let active = self.blocks.selected_block == Some(b.index);
        let lbl = if active {
            text_medium(arena, b.short_name, c.text, 12.0)
        } else {
            text(arena, b.short_name, c.text_muted, 12.0)
        };
        let mut row = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .pl(indent)
            .pr(8.0)
            .py(5.5)
            .rounded(t.radius.sm)
            .hover_bg(c.elevated)
            .cursor(CursorStyle::Pointer)
            .on_click(ACT_BLOCKS_SELECT_BASE + b.index as u64)
            .child(text_no_wrap(arena, lbl));
        if active {
            row = row.bg(c.elevated).border(1.0, c.border);
        }
        row.build(arena)
    }

    /// Handles `/blocks` switcher toggle, subgroup expand/collapse, and "All <category> blocks" filters.
    pub(crate) fn handle_blocks_explorer_extra(&mut self, action_id: ActionId) -> bool {
        match action_id {
            ACT_BLOCKS_TOGGLE_SWITCHER => {
                self.blocks.switcher_open = !self.blocks.switcher_open;
                true
            }
            id if (ACT_BLOCKS_SHOW_CAT_BASE..ACT_BLOCKS_SHOW_CAT_BASE + 64).contains(&id) => {
                let cat_idx = (id - ACT_BLOCKS_SHOW_CAT_BASE) as usize;
                self.blocks.selected_block = None;
                self.blocks.filter_category = BlockCategory::ALL.get(cat_idx).copied();
                self.blocks.fullscreen_preview = false;
                self.blocks.switcher_open = false;
                self.sync_browser_hash();
                true
            }
            _ => false,
        }
    }

    /// Compact search + quick-jump bar rendered above `/blocks` content on narrow viewports (`< 820px`).
    pub(crate) fn render_blocks_mobile_bar(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let search = render_sidebar_search_pill(
            arena, t, FIELD_BLOCKS_SEARCH, &self.blocks.sidebar_query, "Filter blocks",
            ACT_BLOCKS_CLEAR_SEARCH,
        );
        let all_lbl = text_medium(arena, "All blocks", c.text, 12.0);
        let all_btn = div()
            .row().shrink_0().items_center().gap(5.0).px(10.0).py(6.5)
            .rounded(t.radius.full).bg(c.surface).border(1.0, c.border).hover_bg(c.hover)
            .cursor(CursorStyle::Pointer).on_click(ACT_BLOCKS_SHOW_ALL)
            .children([
                Icon::new(IconKind::LayoutGrid).size(12.5).color(c.text_muted).build(arena, t),
                text_no_wrap(arena, all_lbl),
            ]).build(arena);
        let nav_btn = |arena: &mut UiArena, ic: IconKind, act: ActionId| {
            div().row().w(28.0).h(28.0).shrink_0().items_center().justify_center()
                .rounded(t.radius.full).bg(c.surface).border(1.0, c.border).hover_bg(c.hover)
                .cursor(CursorStyle::Pointer).on_click(act)
                .child(Icon::new(ic).size(13.5).color(c.text).build(arena, t)).build(arena)
        };
        div().row().wrap().w_full().items_center().gap(8.0).pb(12.0).children([
            div().row().grow(1.0).min_w(160.0).child(search).build(arena),
            all_btn,
            nav_btn(arena, IconKind::ChevronLeft, ACT_BLOCKS_PREV),
            nav_btn(arena, IconKind::ChevronRight, ACT_BLOCKS_NEXT),
        ]).build(arena)
    }
}
