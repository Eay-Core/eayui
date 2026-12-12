use super::snippets::block_snippet;
use super::state::{ACT_BLOCKS_CODE_BASE, ACT_BLOCKS_COPY_BASE, ACT_BLOCKS_VIEWPORT_BASE};
use crate::DocsApp;
use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, ControlSize, IconKind};
use eayui_core::{NodeId, UiArena, div, text, text_medium, text_no_wrap, text_semibold};

/// Metadata describing a single showcase block rendered inside [`DocsApp::block_frame`].
#[derive(Debug, Clone, Copy)]
pub(super) struct BlockMeta {
    pub index: usize,
    pub slug: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    #[allow(dead_code)]
    pub code: &'static str,
}

impl DocsApp {
    /// Computes the spring-animated inner preview width for block `index` given `max_w`.
    pub(super) fn block_preview_width(&self, arena: &mut UiArena, index: usize, max_w: f32) -> f32 {
        let mode = self.blocks.viewport_mode[index % 13];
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

    /// Wraps `preview_node` inside a proper shadcn-style Block Frame with:
    /// - Slug badge, title, and concise description
    /// - `Preview | Code` segmented toggle
    /// - `Desktop | Tablet | Mobile` spring-animated responsive viewport switcher
    /// - One-click `Copy Rust` action + staggered entrance reveal
    pub(super) fn block_frame(
        &self,
        arena: &mut UiArena,
        meta: BlockMeta,
        stagger_order: usize,
        preview_w: f32,
        max_w: f32,
        preview_node: NodeId,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let idx = meta.index;
        let is_code = self.blocks.show_code[idx];
        let vp_mode = self.blocks.viewport_mode[idx];
        let is_copied = self.blocks.copied_block == Some(idx);

        // Smooth stagger entrance keyed by active category + block index
        let stagger_key =
            0x424C_4B53_0000_0000 ^ ((self.blocks.active_category as u64) << 8) ^ (idx as u64);
        let reveal = arena.animate_stagger(stagger_key, stagger_order as f32 * 0.055, 0.34);
        let reveal_y = (1.0 - reveal) * 14.0;

        // Top-left metadata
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
        let header_left = div()
            .col()
            .gap(3.0)
            .children([
                title_row,
                text(arena, meta.description, c.text_muted, t.type_scale.caption),
            ])
            .build(arena);

        // Preview / Code toggle pill
        let make_seg = |arena: &mut UiArena, label: &str, active: bool, act: u64| -> NodeId {
            let lbl = text_medium(
                arena,
                label,
                if active { c.text } else { c.text_muted },
                11.5,
            );
            let lbl = text_no_wrap(arena, lbl);
            div()
                .row()
                .items_center()
                .shrink_0()
                .px(10.0)
                .py(4.0)
                .rounded(t.radius.sm)
                .bg(if active { c.surface } else { c.elevated })
                .border(
                    if active { 1.0 } else { 0.0 },
                    if active { c.border_strong } else { c.elevated },
                )
                .hover_bg(c.hover)
                .on_click(act)
                .child(lbl)
                .build(arena)
        };

        let mode_seg = div()
            .row()
            .items_center()
            .shrink_0()
            .gap(2.0)
            .p(2.0)
            .bg(c.elevated)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children([
                make_seg(
                    arena,
                    "Preview",
                    !is_code,
                    ACT_BLOCKS_CODE_BASE + idx as u64,
                ),
                make_seg(arena, "Code", is_code, ACT_BLOCKS_CODE_BASE + idx as u64),
            ])
            .build(arena);

        // Desktop / Tablet / Mobile viewport switcher
        let vp_labels = ["Desktop", "Tablet", "Mobile"];
        let vp_btns: Vec<NodeId> = vp_labels
            .iter()
            .enumerate()
            .map(|(m, &lbl)| {
                let active = !is_code && vp_mode == m as u8;
                make_seg(
                    arena,
                    lbl,
                    active,
                    ACT_BLOCKS_VIEWPORT_BASE + (idx * 3 + m) as u64,
                )
            })
            .collect();
        let vp_seg = div()
            .row()
            .items_center()
            .shrink_0()
            .gap(2.0)
            .p(2.0)
            .bg(c.elevated)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children(vp_btns)
            .build(arena);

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
            .on_click(ACT_BLOCKS_COPY_BASE + idx as u64)
            .build(arena, t);

        let syntax_seg = self.render_syntax_switcher(arena);

        let toolbar_right = div()
            .row()
            .wrap()
            .items_center()
            .gap(8.0)
            .children([mode_seg, vp_seg, syntax_seg, copy_btn])
            .build(arena);

        let top_bar = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(t.space.sm)
            .px(16.0)
            .py(12.0)
            .bg(c.elevated.with_alpha(0.55))
            .border(1.0, c.border.with_alpha(0.65))
            .children([header_left, toolbar_right])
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
                ACT_BLOCKS_COPY_BASE + idx as u64,
                is_copied,
            );
            div()
                .col()
                .w_full()
                .p(16.0)
                .child(code_card)
                .build(arena)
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
