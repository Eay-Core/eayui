use crate::DocsApp;
use crate::blocks::snippets::block_snippet;
use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon, IconKind};
use eayui_core::{CursorStyle, NodeId, UiArena, div, text_medium, text_no_wrap, text_semibold};

/// Metadata describing a single showcase block rendered inside [`DocsApp::block_frame`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct BlockMeta {
    pub index: usize,
    pub slug: &'static str,
    pub title: &'static str,
    #[allow(dead_code)]
    pub description: &'static str,
    #[allow(dead_code)]
    pub code: &'static str,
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
        description: &'static str,
        body: NodeId,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        let preview_w = self.block_preview_width(arena, index, max_w);
        let meta = BlockMeta {
            index,
            slug,
            title,
            description,
            code: "",
        };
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
                let lbl = text_medium(
                    arena,
                    label,
                    if active { c.text } else { c.text_muted },
                    12.0,
                );
                let lbl = text_no_wrap(arena, lbl);
                div()
                    .row()
                    .items_center()
                    .shrink_0()
                    .px(12.0)
                    .py(5.0)
                    .rounded(t.radius.full)
                    .bg(if active {
                        c.elevated
                    } else {
                        c.canvas.with_alpha(0.0)
                    })
                    .border(
                        if active { 1.0 } else { 0.0 },
                        if active {
                            c.border_strong
                        } else {
                            c.canvas.with_alpha(0.0)
                        },
                    )
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(act)
                    .child(lbl)
                    .build(arena)
            };

        let mode_seg = div()
            .row()
            .items_center()
            .shrink_0()
            .gap(4.0)
            .children([
                make_seg(
                    arena,
                    "Preview",
                    !is_code,
                    crate::Msg::Block(crate::BlockMsg::Explorer(
                        crate::block_msg::ExplorerBlockMsg::BlocksCodeBase((idx as u64) as usize),
                    )),
                ),
                make_seg(
                    arena,
                    "Code",
                    is_code,
                    crate::Msg::Block(crate::BlockMsg::Explorer(
                        crate::block_msg::ExplorerBlockMsg::BlocksCodeBase((idx as u64) as usize),
                    )),
                ),
            ])
            .build(arena);

        let icon_btn =
            |arena: &mut UiArena, kind: IconKind, active: bool, act: crate::Msg| -> NodeId {
                let ic = Icon::new(kind)
                    .size(14.0)
                    .color(if active { c.text } else { c.text_muted })
                    .build(arena, t);
                div()
                    .row()
                    .w(28.0)
                    .h(28.0)
                    .shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(t.radius.sm)
                    .bg(if active {
                        c.elevated
                    } else {
                        c.canvas.with_alpha(0.0)
                    })
                    .border(
                        if active { 1.0 } else { 0.0 },
                        if active {
                            c.border_strong
                        } else {
                            c.canvas.with_alpha(0.0)
                        },
                    )
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(act)
                    .child(ic)
                    .build(arena)
            };

        let vp_labels = ["Desktop", "Tablet", "Mobile"];
        let vp_icons = [IconKind::Monitor, IconKind::Layout, IconKind::Smartphone];
        let mut right_controls: Vec<NodeId> = vp_icons
            .iter()
            .enumerate()
            .map(|(m, &ic)| {
                icon_btn(
                    arena,
                    ic,
                    !is_code && vp_mode == m as u8,
                    crate::Msg::Block(crate::BlockMsg::Explorer(
                        crate::block_msg::ExplorerBlockMsg::BlocksViewportBase(idx * 3 + m),
                    )),
                )
            })
            .collect();

        // Motion inspection segmented control: 2× Fast | 1× | 0.25× Slow-Mo | Off
        let motion_pills: Vec<NodeId> = [("2×", 3u8), ("1×", 0u8), ("0.25×", 1u8), ("Off", 2u8)]
            .iter()
            .map(|&(label, m)| {
                let active = self.blocks.motion_mode == m;
                let accent_hi = active && m != 0;
                let lbl = text_medium(
                    arena,
                    label,
                    if accent_hi {
                        c.accent
                    } else if active {
                        c.text
                    } else {
                        c.text_muted
                    },
                    11.0,
                );
                div()
                    .row()
                    .items_center()
                    .shrink_0()
                    .px(7.0)
                    .py(4.0)
                    .rounded(t.radius.sm)
                    .bg(if accent_hi {
                        c.accent.with_alpha(0.16)
                    } else if active {
                        c.elevated
                    } else {
                        c.canvas.with_alpha(0.0)
                    })
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(crate::Msg::from(
                        crate::block_msg::ExplorerBlockMsg::BlocksMotionModeBase(
                            (m as u64) as usize,
                        ),
                    ))
                    .child(text_no_wrap(arena, lbl))
                    .build(arena)
            })
            .collect();
        right_controls.push(
            div()
                .row()
                .items_center()
                .shrink_0()
                .gap(2.0)
                .p(2.0)
                .rounded(t.radius.sm)
                .bg(c.canvas.with_alpha(0.55))
                .border(1.0, c.border)
                .children(motion_pills)
                .build(arena),
        );

        if in_detail {
            right_controls.push(icon_btn(
                arena,
                IconKind::RotateCcw,
                false,
                crate::Msg::Block(crate::BlockMsg::Explorer(
                    crate::block_msg::ExplorerBlockMsg::BlocksResetPreview,
                )),
            ));
            right_controls.push(icon_btn(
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
            ));
            right_controls.push(
                Button::new("Playground")
                    .leading_icon(IconKind::Sparkles)
                    .variant(ButtonVariant::Ghost)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(
                        crate::block_msg::ExplorerBlockMsg::BlocksOpenPlayground,
                    ))
                    .build(arena, t),
            );
        }

        let copy_lbl = if is_copied {
            "Copied!".to_string()
        } else {
            format!("Copy {}", self.code_syntax.short_label())
        };
        let copy_btn = Button::new(copy_lbl)
            .leading_icon(if is_copied {
                IconKind::Check
            } else {
                IconKind::Copy
            })
            .variant(if is_copied {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Outline
            })
            .size(ControlSize::Sm)
            .on_click(crate::Msg::from(
                crate::block_msg::ExplorerBlockMsg::BlocksCopyBase((idx as u64) as usize),
            ))
            .build(arena, t);
        right_controls.push(copy_btn);

        let toolbar_right = div()
            .row()
            .wrap()
            .items_center()
            .gap(4.0)
            .children(right_controls)
            .build(arena);

        let left_slot = if in_detail {
            mode_seg
        } else {
            let slug_badge = Badge::new(meta.slug)
                .tone(BadgeTone::Accent)
                .build(arena, t);
            let title_row = div()
                .row()
                .wrap()
                .items_center()
                .gap(8.0)
                .children([
                    slug_badge,
                    text_semibold(arena, meta.title, c.text, t.type_scale.small),
                ])
                .build(arena);
            div()
                .row()
                .wrap()
                .items_center()
                .gap(12.0)
                .children([title_row, mode_seg])
                .build(arena)
        };

        let top_bar = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(t.space.sm)
            .px(14.0)
            .py(10.0)
            .bg(c.elevated.with_alpha(0.42))
            .border_sides(eayui_core::BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
            .children([left_slot, toolbar_right])
            .build(arena);

        // Stage body: either responsive spring-width preview canvas or clean dual-syntax Rust code card
        let stage_content = if is_code {
            let active_code = block_snippet(idx, self.code_syntax);
            let filename = format!("blocks/{}.rs", meta.slug.replace('-', "_"));
            let code_card = self.render_syntax_code_block(
                arena,
                &filename,
                active_code,
                true,
                crate::Msg::Block(crate::BlockMsg::Explorer(
                    crate::block_msg::ExplorerBlockMsg::BlocksCopyBase((idx as u64) as usize),
                )),
                is_copied,
            );
            div().col().w_full().p(16.0).child(code_card).build(arena)
        } else {
            let is_constrained = vp_mode > 0 && preview_w < max_w - 6.0;
            let mut inner_wrap = div()
                .col()
                .w(preview_w)
                .rounded(t.radius.lg)
                .child(preview_node);
            if is_constrained {
                inner_wrap = inner_wrap
                    .p(12.0)
                    .bg(c.canvas)
                    .border(1.0, c.border_strong)
                    .shadow_md();
            }
            let inner = inner_wrap.build(arena);

            let mut stage_children = Vec::new();
            if is_constrained {
                let width_lbl = format!(
                    "{} Viewport — {}px",
                    vp_labels[vp_mode as usize],
                    preview_w.round() as i32
                );
                stage_children.push(
                    Badge::new(width_lbl)
                        .tone(BadgeTone::Neutral)
                        .build(arena, t),
                );
            }
            stage_children.push(inner);

            div()
                .col()
                .w_full()
                .items_center()
                .gap(10.0)
                .p(16.0)
                .bg(c.canvas.with_alpha(0.65))
                .children(stage_children)
                .build(arena)
        };

        div()
            .col()
            .w_full()
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .opacity(reveal)
            .translate(0.0, reveal_y)
            .children([top_bar, stage_content])
            .build(arena)
    }
}
