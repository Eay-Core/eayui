//! Full-viewport Lightbox Modal overlay for inspecting any `/blocks` template at
//! full screen with Reset State, Open in Playground, Prev/Next stepping, and `Esc` close.

use crate::blocks::catalog::{BLOCKS, find_block_by_index};
use crate::blocks::state::SCROLL_BLK_FULLSCREEN;
use crate::{DocsApp, Route};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, Kbd, ui,
};
use eayui_core::{BorderSides, CursorStyle, NodeId, UiArena};

impl DocsApp {
    /// Renders the full-viewport block preview lightbox modal when `blocks.fullscreen_preview` is active.
    pub(crate) fn render_blocks_fullscreen_modal(&self, arena: &mut UiArena) -> Option<NodeId> {
        if self.route != Route::Blocks || !self.blocks.fullscreen_preview {
            return None;
        }
        let idx = self.blocks.selected_block?;
        let entry = find_block_by_index(idx).unwrap_or(&BLOCKS[0]);
        let t = &self.theme;
        let c = &t.colors;

        let inset = if arena.viewport_width < 680.0 {
            10.0
        } else {
            24.0
        };
        let modal_w = (arena.viewport_width - inset * 2.0).max(320.0);
        let modal_h = (arena.viewport_height - inset * 2.0).max(320.0);
        let stage_max_w = (modal_w - 48.0).max(300.0);

        let nav_btn = |arena: &mut UiArena, ic: IconKind, act: crate::Msg| -> NodeId {
            ui!(arena, t =>
                Row(
                    w: 28.0,
                    h: 28.0,
                    shrink_0,
                    items_center,
                    justify_center,
                    rounded: t.radius.sm,
                    bg: c.elevated,
                    border: (1.0, c.border),
                    hover_bg: c.hover,
                    cursor: CursorStyle::Pointer,
                    on_click: act,
                    child: Icon(ic, size: 14.0, color: c.text),
                )
            )
        };

        Some(ui!(arena, t =>
            Container(
                absolute,
                inset_all: 0.0,
                z_index: 80,
                children: [
                    Container(
                        absolute,
                        inset_all: 0.0,
                        z_index: 80,
                        bg: c.canvas.with_alpha(0.76),
                        on_click: crate::Msg::from(
                            crate::block_msg::ExplorerBlockMsg::BlocksToggleFullscreen,
                        ),
                    ),
                    Column(
                        absolute,
                        inset: (Some(inset), Some(inset), Some(inset), Some(inset)),
                        z_index: 90,
                        w: modal_w,
                        h: modal_h,
                        bg: c.surface,
                        border: (1.0, c.border_strong),
                        rounded: t.radius.lg,
                        shadow_lg,
                        clip,
                        children: [
                            Row(
                                wrap,
                                w_full,
                                items_center,
                                justify_between,
                                gap: 10.0,
                                px: 16.0,
                                py: 11.0,
                                bg: c.elevated,
                                border_sides: BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border),
                                children: [
                                    Row(
                                        wrap,
                                        items_center,
                                        gap: 8.0,
                                        children: [
                                            Badge(entry.slug, tone: BadgeTone::Accent),
                                            Text(
                                                entry.title,
                                                color: c.text,
                                                size: 14.5,
                                                weight: SemiBold,
                                                no_wrap,
                                            ),
                                            Text(
                                                entry.category.label(),
                                                color: c.text_muted,
                                                size: 11.5,
                                                no_wrap,
                                            ),
                                        ],
                                    ),
                                    Row(
                                        wrap,
                                        items_center,
                                        gap: 6.0,
                                        children: [
                                            nav_btn(
                                                arena,
                                                IconKind::ChevronLeft,
                                                crate::Msg::Block(crate::BlockMsg::Explorer(
                                                    crate::block_msg::ExplorerBlockMsg::BlocksPrev,
                                                )),
                                            ),
                                            nav_btn(
                                                arena,
                                                IconKind::ChevronRight,
                                                crate::Msg::Block(crate::BlockMsg::Explorer(
                                                    crate::block_msg::ExplorerBlockMsg::BlocksNext,
                                                )),
                                            ),
                                            Button(
                                                "Reset State",
                                                leading_icon: IconKind::RotateCcw,
                                                variant: ButtonVariant::Outline,
                                                size: ControlSize::Sm,
                                                on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksResetPreview),
                                            ),
                                            Button(
                                                "Open in Playground",
                                                leading_icon: IconKind::Sparkles,
                                                variant: ButtonVariant::Secondary,
                                                size: ControlSize::Sm,
                                                on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksOpenPlayground),
                                            ),
                                            Kbd("Esc"),
                                            nav_btn(
                                                arena,
                                                IconKind::Close,
                                                crate::Msg::Block(crate::BlockMsg::Explorer(
                                                    crate::block_msg::ExplorerBlockMsg::BlocksToggleFullscreen,
                                                )),
                                            ),
                                        ],
                                    ),
                                ],
                            ),
                            Column(
                                w_full,
                                grow: 1.0,
                                min_h: 0.0,
                                scroll_y: SCROLL_BLK_FULLSCREEN,
                                p: 20.0,
                                bg: c.canvas,
                                child: self.render_block_by_index(arena, idx, stage_max_w, 0),
                            ),
                        ],
                    ),
                ],
            )
        ))
    }
}
