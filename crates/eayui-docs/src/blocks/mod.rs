//! Ready-to-use UI template blocks (`/blocks`) organized as a scalable modular tree:
//! - [`explorer`] — 3-column browser shell (collapsible category/subgroup sidebar, detail stage, TOC)
//! - Category folders (`sidebar/`, `devtools/`, `liquid_glass/`, `dashboard/`, `auth/`,
//!   `workspace/`, `finance_ops/`, `commerce/`, `media_studio/`, `mobile_views/`) each owning
//!   their own catalog entries, renderers, and interactive state.

pub(crate) mod auth;
pub(crate) mod catalog;
pub(crate) mod commerce;
pub(crate) mod dashboard;
pub(crate) mod devtools;
pub(crate) mod everyday;
pub(crate) mod explorer;
pub(crate) mod finance_ops;
mod handlers;
pub(crate) mod liquid_glass;
pub(crate) mod media_studio;
pub(crate) mod mobile_views;
pub(crate) mod navbar;
pub(crate) mod sections;
pub(crate) mod showcase;
pub(crate) mod sidebar;
pub(crate) mod state;
pub(crate) mod timeline;
pub(crate) mod workspace;

pub(crate) use explorer::sidebar as explorer_sidebar;
pub(crate) use liquid_glass::{GLASS_PRESETS, KNOBS, RESET, SLIDER, Tune, tuning_card_body};
pub(crate) use state::BlocksState;

use crate::DocsApp;
use eayui_components::{AnimatePreset, AnimatedSwitcher, SidebarSide, resolve_sidebar_resize, ui};
use eayui_core::{NodeId, UiArena};

/// `AnimatedSwitcher` key for smooth transitions when switching blocks.
const BLOCK_SWITCH_MOTION_ID: u64 = 0x0042_4C4B_5357;
/// Spring key for `/blocks` left sidebar open/collapse factor (`0.0..=1.0`).
const BLOCKS_SIDEBAR_OPEN_KEY: u64 = 0x0042_4C4B_51DB;
/// Drag-to-resize persistence key for `/blocks` left sidebar width.
const BLOCKS_SIDEBAR_RESIZE_KEY: u64 = 0x0042_4C4B_512E;
/// Window width from which `/blocks` has room for the right TOC sidebar.
const TOC_MIN_W: f32 = 1160.0;
/// Spring key for `/blocks` right TOC sidebar open/collapse factor (`0.0..=1.0`).
const BLOCKS_TOC_OPEN_KEY: u64 = 0x0042_4C4B_70C1;

impl DocsApp {
    /// Renders the `/blocks` 3-column explorer (spring-collapsible & drag-resizable left
    /// category sidebar, scrollable block detail or All Blocks grid, and right-hand TOC).
    pub(crate) fn render_blocks_page(&self, arena: &mut UiArena) -> NodeId {
        let vw = arena.viewport_width;
        let show_left = vw >= 820.0 && self.blocks.sidebar_open;
        let show_right = vw >= TOC_MIN_W
            && !self.blocks.fullscreen_preview
            && self.blocks.selected_block.is_some();
        let main_pad = if vw < 960.0 {
            self.theme.space.md
        } else {
            self.theme.space.xl
        };

        let left_rs = resolve_sidebar_resize(
            arena,
            BLOCKS_SIDEBAR_RESIZE_KEY,
            252.0,
            212.0,
            380.0,
            SidebarSide::Left,
            None,
        );
        let left_open_t = arena
            .animate_spring(BLOCKS_SIDEBAR_OPEN_KEY, if show_left { 1.0 } else { 0.0 })
            .clamp(0.0, 1.0);
        let left_w = if left_rs.dragging && show_left {
            left_rs.width
        } else {
            left_rs.width * left_open_t
        };

        let right_open_t = arena
            .animate_spring(BLOCKS_TOC_OPEN_KEY, if show_right { 1.0 } else { 0.0 })
            .clamp(0.0, 1.0);
        let right_w = 220.0 * right_open_t;

        let max_shell = if self.blocks.fullscreen_preview {
            1680.0
        } else {
            1440.0
        };
        let shell_w = vw.min(max_shell);
        let avail_w = (shell_w - left_w - right_w - main_pad * 2.0).max(320.0);

        let content = self.render_blocks_main_content(arena, avail_w);
        let switch_key = self
            .blocks
            .selected_block
            .map_or(999u64, |idx| idx as u64 + 1);

        let body_h = (arena.viewport_height - self.chrome_h()).max(120.0);
        ui!(arena, &self.theme =>
            Row(
                w_full,
                h: body_h,
                min_h: 0.0,
                clip,
                justify_center,
                child: Row(
                    w_full,
                    h_full,
                    min_w: 0.0,
                    min_h: 0.0,
                    max_w: max_shell,
                    grow: 1.0,
                    children: [
                        if left_w > 2.0 {
                            self.render_blocks_sidebar(arena, left_w, left_open_t, left_rs)
                        }
                        Column(
                            grow: 1.0,
                            min_w: 0.0,
                            h_full,
                            min_h: 0.0,
                            clip,
                            p: main_pad,
                            pt: main_pad + self.glass_top(),
                            scroll_y: self.current_main_scroll_id(),
                            children: [
                                if vw < 820.0 {
                                    self.render_blocks_mobile_bar(arena)
                                }
                                AnimatedSwitcher(
                                    BLOCK_SWITCH_MOTION_ID,
                                    switch_key,
                                    content,
                                    preset: AnimatePreset::SlideUp,
                                    distance: 8.0,
                                    motion: self.theme.motion,
                                ),
                            ],
                        ),
                        if right_w > 2.0 {
                            Row(
                                w: right_w,
                                min_w: right_w,
                                max_w: right_w,
                                shrink_0,
                                h_full,
                                min_h: 0.0,
                                clip,
                                opacity: right_open_t,
                                child: self.render_right_sidebar(arena),
                            )
                        }
                    ],
                ),
            )
        )
    }
}

#[cfg(test)]
mod app_tests;
