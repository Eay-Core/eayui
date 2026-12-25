//! Collapsible left explorer sidebar for `/blocks` with top pill search filter,
//! "All blocks" overview trigger, and expandable category tree with item counts.

use crate::blocks::catalog::{BLOCKS, BlockCategory, BlockEntry, block_matches_query};
use crate::chrome_sidebar::{PANEL_INSET, floating_panel};
use crate::detail_sections::render_explorer_switcher_menu;
use crate::fields::FIELD_BLOCKS_SEARCH;
use crate::sidebar_scroll::{ACTIVE_ROW, follow_active};
use crate::{DocsApp, SCROLL_BLOCKS_SIDEBAR};
use eayui_components::{
    Icon, IconKind, SidebarResizeState, SidebarSide, build_sidebar_resize_handle, ui,
};
use eayui_core::{
    CursorStyle, EayTheme, NodeId, UiArena, auto_field_action, auto_field_of, text_no_wrap,
};

/// Tracked bounds of the scrolling list.
pub(crate) const BLOCKS_LIST: u64 = 0xB10C_5C80_0000_0000;

/// Shared sleek pill search input built on `arena.text_field(...)` for both
/// `/blocks` and `/components` sidebars.
pub(crate) fn render_sidebar_search_pill(
    arena: &mut UiArena,
    theme: &EayTheme,
    field_id: u64,
    value: &str,
    placeholder: &str,
    clear_action: impl Into<eayui_core::Action>,
) -> NodeId {
    let c = &theme.colors;
    let click_act = auto_field_action(field_id);
    let key = auto_field_of(click_act).unwrap_or(field_id);
    let (_, focused) = arena.text_field(field_id, value, Some(|ch: char| ch != '\n'));
    let txt_node = if value.is_empty() {
        ui!(arena, theme => Text(placeholder, color: c.text_muted, size: 12.0))
    } else {
        let n = ui!(arena, theme => Text(value, color: c.text, size: 12.0));
        arena.bind_auto_field_text(key, n, c.focus_ring, c.accent.with_alpha(0.32));
        n
    };
    let border_c = if focused {
        c.focus_ring
    } else {
        c.border_strong.with_alpha(0.75)
    };
    ui!(arena, theme =>
        Row(
            w_full,
            items_center,
            gap: 7.0,
            px: 11.0,
            py: 7.0,
            rounded: theme.radius.full,
            bg: c.canvas.with_alpha(if theme.is_dark() { 0.82 } else { 0.96 }),
            border: (1.0, border_c),
            cursor: CursorStyle::Text,
            on_click: eayui_core::Action::from_id(click_act),
            children: [
                Icon(
                    IconKind::ListFilter,
                    size: 13.0,
                    color: if focused { c.text } else { c.text_muted },
                ),
                Row(
                    grow: 1.0,
                    min_w: 0.0,
                    items_center,
                    clip,
                    child: text_no_wrap(arena, txt_node),
                ),
                if !value.is_empty() {
                    Row(
                        w: 18.0,
                        h: 18.0,
                        shrink_0,
                        items_center,
                        justify_center,
                        rounded: theme.radius.full,
                        hover_bg: c.hover,
                        cursor: CursorStyle::Pointer,
                        on_click: clear_action,
                        child: Icon(IconKind::Close, size: 11.0, color: c.text_muted),
                    )
                }
            ],
        )
    )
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

        let pinned_top = ui!(arena, t =>
            Column(
                w_full,
                gap: 8.0,
                px: 10.0,
                pt: 10.0,
                pb: 8.0,
                border_sides: eayui_core::BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border),
                children: [
                    Row(
                        w_full,
                        items_center,
                        gap: 6.0,
                        children: [
                            Row(
                                grow: 1.0,
                                min_w: 0.0,
                                items_center,
                                justify_between,
                                px: 10.0,
                                py: 7.0,
                                rounded: t.radius.md,
                                bg: c.elevated.with_alpha(if self.nav.glass { 0.36 } else { 0.65 }),
                                border: (
                                    1.0,
                                    c.border.with_alpha(if self.nav.glass { 0.55 } else { 1.0 }),
                                ),
                                hover_bg: c.hover,
                                cursor: CursorStyle::Pointer,
                                on_click: crate::Msg::from(
                                    crate::block_msg::ExplorerBlockMsg::BlocksToggleSwitcher,
                                ),
                                children: [
                                    Row(
                                        items_center,
                                        gap: 8.0,
                                        children: [
                                            // Top switcher header: [Blocks | 22] + collapse button
                                            Icon(IconKind::LayoutGrid, size: 14.0, color: c.text),
                                            Text(
                                                "Blocks",
                                                color: c.text,
                                                size: 13.0,
                                                weight: SemiBold,
                                                no_wrap,
                                            ),
                                        ],
                                    ),
                                    Row(
                                        items_center,
                                        gap: 6.0,
                                        children: [
                                            Text(
                                                format!("{}", BLOCKS.len()),
                                                color: c.text_muted,
                                                size: 11.0,
                                                family: Mono,
                                                no_wrap,
                                            ),
                                            Icon(
                                                IconKind::ChevronsUpDown,
                                                size: 12.0,
                                                color: c.text_muted,
                                            ),
                                        ],
                                    ),
                                ],
                            ),
                            Row(
                                w: 30.0,
                                h: 30.0,
                                shrink_0,
                                items_center,
                                justify_center,
                                rounded: t.radius.md,
                                border: (1.0, c.border),
                                hover_bg: c.hover,
                                cursor: CursorStyle::Pointer,
                                on_click: crate::Msg::from(
                                    crate::block_msg::ExplorerBlockMsg::BlocksToggleSidebar,
                                ),
                                child: Icon(
                                    IconKind::PanelLeftClose,
                                    size: 14.0,
                                    color: c.text_muted,
                                ),
                            ),
                        ],
                    ),
                    if let Some(menu) = arena.collapsible_box(
                        0xB10C_5017_0001,
                        self.blocks.switcher_open,
                        |arena| render_explorer_switcher_menu(arena, t, false),
                    ) {
                        menu
                    }
                    render_sidebar_search_pill(
                        arena,
                        t,
                        FIELD_BLOCKS_SEARCH,
                        &self.blocks.sidebar_query,
                        "Filter blocks",
                        crate::Msg::Block(crate::BlockMsg::Explorer(
                            crate::block_msg::ExplorerBlockMsg::BlocksClearSearch,
                        )),
                    ),
                ],
            )
        );

        // Scrollable tree list
        let mut items: Vec<NodeId> = Vec::new();

        // "All blocks" overview link
        let all_active =
            self.blocks.selected_block.is_none() && self.blocks.filter_category.is_none();
        let all_lbl = if all_active {
            ui!(arena, t => Text("All blocks", color: c.text, size: 12.5, weight: SemiBold))
        } else {
            ui!(arena, t => Text("All blocks", color: c.text_muted, size: 12.5))
        };
        items.push(ui!(arena, t =>
            Row(
                w_full,
                items_center,
                justify_between,
                px: 10.0,
                py: 6.0,
                rounded: t.radius.sm,
                hover_bg: c.elevated,
                cursor: CursorStyle::Pointer,
                on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksShowAll),
                if all_active { bg: c.elevated, track_bounds: ACTIVE_ROW },
                child: text_no_wrap(arena, all_lbl),
            )
        ));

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
            let cat_lbl = if is_open || has_active_child {
                ui!(arena, t => Text(cat.label(), color: c.text, size: 12.5, weight: SemiBold))
            } else {
                ui!(arena, t =>
                    Text(cat.label(), color: c.text_secondary, size: 12.5, weight: Medium)
                )
            };
            let cat_hdr = ui!(arena, t =>
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    px: 8.0,
                    py: 6.0,
                    rounded: t.radius.sm,
                    hover_bg: c.elevated,
                    cursor: CursorStyle::Pointer,
                    on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksCatToggleBase(
                        (cat_idx as u64) as usize,
                    )),
                    children: [
                        Row(
                            items_center,
                            gap: 6.0,
                            min_w: 0.0,
                            children: [
                                Icon(
                                    if is_open {
                                        IconKind::ChevronDown
                                    } else {
                                        IconKind::ChevronRight
                                    },
                                    size: 12.0,
                                    color: if has_active_child { c.text } else { c.text_muted },
                                ),
                                text_no_wrap(arena, cat_lbl),
                            ],
                        ),
                        Text(
                            format!("{}", cat_blocks.len()),
                            color: c.text_muted,
                            size: 10.5,
                            family: Mono,
                            no_wrap,
                        ),
                    ],
                )
            );
            items.push(cat_hdr);

            if let Some(cat_box) =
                arena.collapsible_box(0xB10C_CA70_0000_0000 + cat_idx as u64, is_open, |arena| {
                    // A short category shows all of its blocks at once.
                    let short = cat_blocks.len() <= 8;
                    ui!(arena, t =>
                        Column(
                            w_full,
                            gap: 1.5,
                            pb: 4.0,
                            children: [
                                if !searching {
                                    let cat_all_active = self.blocks.selected_block.is_none()
                                        && self.blocks.filter_category == Some(cat);
                                    let cat_all_txt =
                                        format!("All {} blocks", cat.label().to_ascii_lowercase());
                                    let cat_all_lbl = if cat_all_active {
                                        ui!(arena, t =>
                                            Text(
                                                cat_all_txt,
                                                color: c.text,
                                                size: 11.5,
                                                weight: Medium,
                                            )
                                        )
                                    } else {
                                        ui!(arena, t =>
                                            Text(cat_all_txt, color: c.text_muted, size: 11.5)
                                        )
                                    };
                                    Row(
                                        w_full,
                                        items_center,
                                        pl: 24.0,
                                        pr: 8.0,
                                        py: 5.0,
                                        rounded: t.radius.sm,
                                        hover_bg: c.elevated,
                                        cursor: CursorStyle::Pointer,
                                        on_click: crate::Msg::from(
                                            crate::block_msg::ExplorerBlockMsg::BlocksShowCatBase(
                                                (cat_idx as u64) as usize,
                                            ),
                                        ),
                                        if cat_all_active {
                                            bg: c.elevated,
                                            track_bounds: ACTIVE_ROW,
                                        },
                                        child: text_no_wrap(arena, cat_all_lbl),
                                    )
                                }
                                for (sub_i, sub_blocks) in cat_blocks
                                    .chunk_by(|a, b| a.subgroup == b.subgroup)
                                    .enumerate()
                                {
                                    let sub_name = sub_blocks[0].subgroup;
                                    let sub_key =
                                        0xB10C_50B0u64 ^ ((cat_idx as u64) << 8) ^ (sub_i as u64);
                                    let sub_active =
                                        self.blocks.selected_block.is_some_and(|sel| {
                                            sub_blocks.iter().any(|b| b.index == sel)
                                        });
                                    let stored_open = arena.auto_bool(sub_key, short || sub_i == 0);
                                    let sub_open = searching || sub_active || stored_open;
                                    let sub_hdr = ui!(arena, t =>
                                        Row(
                                            w_full,
                                            items_center,
                                            justify_between,
                                            pl: 18.0,
                                            pr: 8.0,
                                            py: 5.5,
                                            rounded: t.radius.sm,
                                            hover_bg: c.elevated,
                                            cursor: CursorStyle::Pointer,
                                            on_click: eayui_core::Action::from_id(
                                                eayui_core::auto_toggle_action(sub_key),
                                            ),
                                            children: [
                                                Row(
                                                    items_center,
                                                    gap: 6.0,
                                                    children: [
                                                        Icon(
                                                            if sub_open {
                                                                IconKind::ChevronDown
                                                            } else {
                                                                IconKind::ChevronRight
                                                            },
                                                            size: 11.0,
                                                            color: if sub_active {
                                                                c.text
                                                            } else {
                                                                c.text_muted
                                                            },
                                                        ),
                                                        Text(
                                                            sub_name,
                                                            color: if sub_open || sub_active {
                                                                c.text
                                                            } else {
                                                                c.text_secondary
                                                            },
                                                            size: 12.0,
                                                            weight: Medium,
                                                            no_wrap,
                                                        ),
                                                    ],
                                                ),
                                                Text(
                                                    format!("{}", sub_blocks.len()),
                                                    color: c.text_muted,
                                                    size: 10.5,
                                                    family: Mono,
                                                    no_wrap,
                                                ),
                                            ],
                                        )
                                    );
                                    sub_hdr,
                                    if let Some(sub_box) = arena.collapsible_box(
                                        0xB10C_50B0_0000_0000 ^ sub_key,
                                        sub_open,
                                        |arena| ui!(arena, t =>
                                            Column(
                                                w_full,
                                                gap: 1.5,
                                                children: [
                                                    for b in sub_blocks.iter() {
                                                        self
                                                            .render_sidebar_block_row(arena, b, 34.0)
                                                    }
                                                ],
                                            )
                                        ),
                                    ) {
                                        sub_box
                                    }
                                }
                            ],
                        )
                    )
                })
            {
                items.push(cat_box);
            }
        }

        if !matched_any {
            items.push(ui!(arena, t =>
                Column(
                    w_full,
                    items_center,
                    gap: 8.0,
                    py: 20.0,
                    px: 8.0,
                    children: [
                        Text(
                            format!("No blocks matching \"{}\"", query),
                            color: c.text_muted,
                            size: 12.0,
                        ),
                        Row(
                            px: 10.0,
                            py: 4.0,
                            rounded: t.radius.sm,
                            border: (1.0, c.border),
                            hover_bg: c.hover,
                            cursor: CursorStyle::Pointer,
                            on_click: crate::Msg::from(
                                crate::block_msg::ExplorerBlockMsg::BlocksClearSearch,
                            ),
                            child: Text(
                                "Clear filter",
                                color: c.accent,
                                size: 11.5,
                                weight: Medium,
                                no_wrap,
                            ),
                        ),
                    ],
                )
            ));
        }

        let page = match (self.blocks.selected_block, self.blocks.filter_category) {
            (Some(block), _) => 1000 + block as u32,
            (None, Some(cat)) => 1 + cat.index() as u32,
            (None, None) => 0,
        };
        follow_active(arena, SCROLL_BLOCKS_SIDEBAR, BLOCKS_LIST, page);
        let scroll_list = ui!(arena, t =>
            Column(
                track_bounds: BLOCKS_LIST,
                w_full,
                grow: 1.0,
                min_h: 0.0,
                px: 8.0,
                py: 8.0,
                gap: 2.0,
                scroll_y: SCROLL_BLOCKS_SIDEBAR,
                children: [..items],
            )
        );

        let mut card_kids = vec![pinned_top, scroll_list];
        if open_t > 0.85 {
            card_kids.push(build_sidebar_resize_handle(
                arena,
                t,
                SidebarSide::Left,
                eayui_core::Action::from_id(resize.action),
                resize.dragging,
            ));
        }

        ui!(arena, t =>
            Column(
                w: anim_w,
                min_w: anim_w,
                max_w: anim_w,
                shrink_0,
                h_full,
                min_h: 0.0,
                clip,
                opacity: open_t,
                pl: PANEL_INSET * open_t,
                py: PANEL_INSET,
                pt: PANEL_INSET + self.glass_top(),
                child: floating_panel(arena, t, self.nav.glass)
                    .h_full()
                    .min_h(0.0)
                    .children(card_kids),
            )
        )
    }

    fn render_sidebar_block_row(&self, arena: &mut UiArena, b: &BlockEntry, indent: f32) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let active = self.blocks.selected_block == Some(b.index);
        let lbl = if active {
            ui!(arena, t => Text(b.short_name, color: c.text, size: 12.0, weight: Medium))
        } else {
            ui!(arena, t => Text(b.short_name, color: c.text_muted, size: 12.0))
        };
        ui!(arena, t =>
            Row(
                w_full,
                items_center,
                justify_between,
                pl: indent,
                pr: 8.0,
                py: 5.5,
                rounded: t.radius.sm,
                hover_bg: c.elevated,
                cursor: CursorStyle::Pointer,
                on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksSelectBase(
                    (b.index as u64) as usize,
                )),
                if active {
                    bg: c.elevated,
                    border: (1.0, c.border),
                    track_bounds: ACTIVE_ROW,
                },
                child: text_no_wrap(arena, lbl),
            )
        )
    }
}
