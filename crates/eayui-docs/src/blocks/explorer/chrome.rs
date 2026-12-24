use crate::DocsApp;
use crate::source::block_code;
use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind, ui};
use eayui_core::{CursorStyle, NodeId, UiArena};

/// Metadata describing a single showcase block rendered inside [`DocsApp::block_frame`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct BlockMeta {
    pub index: usize,
    pub slug: &'static str,
    pub title: &'static str,
}

impl DocsApp {
    /// Computes the spring-animated inner preview width for block `index` given `max_w`.
    pub(crate) fn block_preview_width(&self, arena: &mut UiArena, index: usize, max_w: f32) -> f32 {
        if self.blocks.miniature.get() {
            return max_w;
        }
        let mode = self.blocks.viewport_mode_for(index);
        let target = match mode {
            1 => max_w.min(760.0),
            2 => max_w.min(410.0),
            _ => max_w,
        }
        .max(300.0);
        let key = 0x424C_4B57_0000_0000 ^ (index as u64);
        arena
            .animate_spring(key, target)
            .clamp(300.0, max_w.max(300.0))
    }

    /// Convenience wrapper computing the responsive preview width and rendering `body`
    /// inside [`Self::block_frame`].
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn block_card(
        &self,
        arena: &mut UiArena,
        index: usize,
        slug: &'static str,
        title: &'static str,
        body: NodeId,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        let preview_w = self.block_preview_width(arena, index, max_w);
        let meta = BlockMeta { index, slug, title };
        self.block_frame(arena, meta, stagger_order, preview_w, max_w, body)
    }

    /// Wraps `preview_node` inside a sleek Block Stage Frame with:
    /// - `Preview | Code` pill toggle on the left
    /// - Icon-only `Desktop | Tablet | Mobile` + `Reset` + `Expand` + `Copy` controls on the right
    /// - Spring-animated responsive viewport stage and syntax-highlighted code pane
    pub(crate) fn block_frame(
        &self,
        arena: &mut UiArena,
        meta: BlockMeta,
        stagger_order: usize,
        preview_w: f32,
        max_w: f32,
        preview_node: NodeId,
    ) -> NodeId {
        if self.blocks.miniature.get() {
            return preview_node;
        }
        let t = &self.theme;
        let c = &t.colors;
        let idx = meta.index;
        let is_code = self.blocks.is_showing_code(idx);
        let vp_mode = self.blocks.viewport_mode_for(idx);
        let is_copied = self.blocks.copied_block == Some(idx);
        let in_detail = self.blocks.selected_block == Some(idx);

        // Smooth entrance reveal
        let stagger_key = 0x424C_4B53_0000_0000
            ^ ((self.blocks.selected_block.unwrap_or(99) as u64) << 8)
            ^ (idx as u64);
        let reveal = arena.animate_stagger(stagger_key, stagger_order as f32 * 0.04, 0.28);
        let reveal_y = (1.0 - reveal) * 10.0;

        let make_seg =
            |arena: &mut UiArena, label: &str, active: bool, act: crate::Msg| -> NodeId {
                ui!(arena, t =>
                    Row(
                        items_center,
                        shrink_0,
                        px: 12.0,
                        py: 5.0,
                        rounded: t.radius.full,
                        bg: if active { c.elevated } else { c.canvas.with_alpha(0.0) },
                        border: (
                            if active { 1.0 } else { 0.0 },
                            if active {
                                c.border_strong
                            } else {
                                c.canvas.with_alpha(0.0)
                            },
                        ),
                        hover_bg: c.hover,
                        cursor: CursorStyle::Pointer,
                        on_click: act,
                        child: Text(
                            label,
                            color: if active { c.text } else { c.text_muted },
                            size: 12.0,
                            weight: Medium,
                            no_wrap,
                        ),
                    )
                )
            };

        let mode_seg = ui!(arena, t =>
            Row(
                items_center,
                shrink_0,
                gap: 4.0,
                children: [
                    make_seg(
                        arena,
                        "Preview",
                        !is_code,
                        crate::Msg::Block(crate::BlockMsg::Explorer(
                            crate::block_msg::ExplorerBlockMsg::BlocksCodeBase(
                                (idx as u64) as usize,
                            ),
                        )),
                    ),
                    make_seg(
                        arena,
                        "Code",
                        is_code,
                        crate::Msg::Block(crate::BlockMsg::Explorer(
                            crate::block_msg::ExplorerBlockMsg::BlocksCodeBase(
                                (idx as u64) as usize,
                            ),
                        )),
                    ),
                ],
            )
        );

        let icon_btn =
            |arena: &mut UiArena, kind: IconKind, active: bool, act: crate::Msg| -> NodeId {
                ui!(arena, t =>
                    Row(
                        w: 28.0,
                        h: 28.0,
                        shrink_0,
                        items_center,
                        justify_center,
                        rounded: t.radius.sm,
                        bg: if active { c.elevated } else { c.canvas.with_alpha(0.0) },
                        border: (
                            if active { 1.0 } else { 0.0 },
                            if active {
                                c.border_strong
                            } else {
                                c.canvas.with_alpha(0.0)
                            },
                        ),
                        hover_bg: c.hover,
                        cursor: CursorStyle::Pointer,
                        on_click: act,
                        child: Icon(
                            kind,
                            size: 14.0,
                            color: if active { c.text } else { c.text_muted },
                        ),
                    )
                )
            };

        let vp_labels = ["Desktop", "Tablet", "Mobile"];
        let vp_icons = [IconKind::Monitor, IconKind::Layout, IconKind::Smartphone];

        let copy_lbl = if is_copied {
            "Copied!".to_string()
        } else {
            "Copy code".to_string()
        };

        ui!(arena, t =>
            Column(
                w_full,
                bg: c.surface,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                opacity: reveal,
                translate: (0.0, reveal_y),
                children: [
                    Row(
                        wrap,
                        w_full,
                        items_center,
                        justify_between,
                        gap: t.space.sm,
                        px: 14.0,
                        py: 10.0,
                        bg: c.elevated.with_alpha(0.42),
                        border_sides: eayui_core::BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border),
                        children: [
                            if in_detail {
                                mode_seg
                            } else {
                                Row(
                                    wrap,
                                    items_center,
                                    gap: 12.0,
                                    children: [
                                        Row(
                                            wrap,
                                            items_center,
                                            gap: 8.0,
                                            children: [
                                                Badge(meta.slug, tone: BadgeTone::Accent),
                                                Text(
                                                    meta.title,
                                                    color: c.text,
                                                    size: t.type_scale.small,
                                                    weight: SemiBold,
                                                ),
                                            ],
                                        ),
                                        mode_seg,
                                    ],
                                )
                            }
                            Row(
                                wrap,
                                items_center,
                                gap: 4.0,
                                children: [
                                    for (m, &ic) in vp_icons.iter().enumerate() {
                                        icon_btn(
                                            arena,
                                            ic,
                                            !is_code && vp_mode == m as u8,
                                            crate::Msg::Block(crate::BlockMsg::Explorer(
                                                crate::block_msg::ExplorerBlockMsg::BlocksViewportBase(idx * 3 + m),
                                            )),
                                        )
                                    }
                                    Row(
                                        items_center,
                                        shrink_0,
                                        gap: 2.0,
                                        p: 2.0,
                                        rounded: t.radius.sm,
                                        bg: c.canvas.with_alpha(0.55),
                                        border: (1.0, c.border),
                                        children: [
                                            // Motion inspection segmented control: 2× Fast | 1× | 0.25× Slow-Mo | Off
                                            for &(label, m) in [
                                                ("2×", 3u8),
                                                ("1×", 0u8),
                                                ("0.25×", 1u8),
                                                ("Off", 2u8),
                                            ]
                                            .iter() {
                                                let active = self.blocks.motion_mode == m;
                                                let accent_hi = active && m != 0;
                                                Row(
                                                    items_center,
                                                    shrink_0,
                                                    px: 7.0,
                                                    py: 4.0,
                                                    rounded: t.radius.sm,
                                                    bg: if accent_hi {
                                                        c.accent.with_alpha(0.16)
                                                    } else if active {
                                                        c.elevated
                                                    } else {
                                                        c.canvas.with_alpha(0.0)
                                                    },
                                                    hover_bg: c.hover,
                                                    cursor: CursorStyle::Pointer,
                                                    on_click: crate::Msg::from(
                                                        crate::block_msg::ExplorerBlockMsg::BlocksMotionModeBase(
                                                            (m as u64) as usize,
                                                        ),
                                                    ),
                                                    child: Text(
                                                        label,
                                                        color: if accent_hi {
                                                            c.accent
                                                        } else if active {
                                                            c.text
                                                        } else {
                                                            c.text_muted
                                                        },
                                                        size: 11.0,
                                                        weight: Medium,
                                                        no_wrap,
                                                    ),
                                                )
                                            }
                                        ],
                                    ),
                                    if in_detail {
                                        icon_btn(
                                        arena,
                                        IconKind::RotateCcw,
                                        false,
                                        crate::Msg::Block(crate::BlockMsg::Explorer(
                                        crate::block_msg::ExplorerBlockMsg::BlocksResetPreview,
                                        )),
                                        ),
                                        icon_btn(
                                            arena,
                                            if self.blocks.fullscreen_preview {
                                                IconKind::Minimize2
                                            } else {
                                                IconKind::Maximize2
                                            },
                                            self.blocks.fullscreen_preview,
                                            crate::Msg::Block(crate::BlockMsg::Explorer(
                                                crate::block_msg::ExplorerBlockMsg::BlocksToggleFullscreen,
                                            )),
                                        ),
                                        Button(
                                            "Playground",
                                            leading_icon: IconKind::Sparkles,
                                            variant: ButtonVariant::Ghost,
                                            size: ControlSize::Sm,
                                            on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksOpenPlayground),
                                        ),
                                    }
                                    // The code card has its own.
                                    if !is_code {
                                        Button(
                                            copy_lbl,
                                            leading_icon: if is_copied {
                                                IconKind::Check
                                            } else {
                                                IconKind::Copy
                                            },
                                            variant: if is_copied {
                                                ButtonVariant::Primary
                                            } else {
                                                ButtonVariant::Outline
                                            },
                                            size: ControlSize::Sm,
                                            on_click: crate::Msg::from(
                                                crate::block_msg::ExplorerBlockMsg::BlocksCopyBase(
                                                    (idx as u64) as usize,
                                                ),
                                            ),
                                        )
                                    }
                                ],
                            ),
                        ],
                    ),
                    // Stage body: the preview at its width, or the code that draws it.
                    if is_code {
                        let filename = format!("blocks/{}.rs", meta.slug.replace('-', "_"));
                        Column(
                            w_full,
                            p: 16.0,
                            child: self.render_source_card(
                                arena,
                                idx as u64,
                                &filename,
                                block_code(idx),
                                crate::Msg::Block(crate::BlockMsg::Explorer(
                                    crate::block_msg::ExplorerBlockMsg::BlocksCopyBase(
                                        (idx as u64) as usize,
                                    ),
                                )),
                                is_copied,
                            ),
                        )
                    } else {
                        let is_constrained = vp_mode > 0 && preview_w < max_w - 6.0;
                        Column(
                            w_full,
                            items_center,
                            gap: 10.0,
                            p: 16.0,
                            bg: c.canvas.with_alpha(0.65),
                            children: [
                                if is_constrained {
                                    let width_lbl = format!(
                                        "{} Viewport — {}px",
                                        vp_labels[vp_mode as usize],
                                        preview_w.round() as i32
                                    );
                                    Badge(width_lbl, tone: BadgeTone::Neutral)
                                }
                                Column(
                                    w: preview_w,
                                    rounded: t.radius.lg,
                                    if is_constrained {
                                        p: 12.0,
                                        bg: c.canvas,
                                        border: (1.0, c.border_strong),
                                        shadow_md,
                                    },
                                    child: preview_node,
                                ),
                            ],
                        )
                    }
                ],
            )
        )
    }
}
