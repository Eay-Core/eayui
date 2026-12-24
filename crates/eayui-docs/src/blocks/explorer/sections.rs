//! Lower sections (`Installation`, `Overview`, `FAQ`, `Related`) and `All blocks`
//! overview directory for the `/blocks` explorer.

use super::overview_grid::{Flow, View};
use crate::blocks::catalog::{BLOCKS, BlockEntry, block_order_pos, find_block_by_index};
use crate::catalog::COMPONENTS;
use crate::source::block_code;
use crate::{ANCHOR_BLK_FAQ, ANCHOR_BLK_INSTALL, ANCHOR_BLK_OVERVIEW, ANCHOR_BLK_RELATED, DocsApp};
use eayui_components::{Button, ButtonVariant, ControlSize, Icon, IconKind, Separator, ui};
use eayui_core::{CursorStyle, NodeId, UiArena};

/// Returns the clipboard payload for the active Installation card tab (`0=Cargo, 1=Prompt, 2=Manual`).
#[must_use]
pub(crate) fn install_copy_payload(block_idx: usize, tab: usize) -> String {
    let entry = find_block_by_index(block_idx).unwrap_or(&BLOCKS[0]);
    match tab {
        0 => format!(
            "cargo add eayui\n# Then import eayui_components::prelude::* and mount `{}`",
            entry.slug
        ),
        1 => format!(
            "Using the eayui Agent Skill (npx skills add eay-core/eayui --skill eayui), build a `{}` ({}) screen using {} with EayTheme tokens and responsive breakpoints.",
            entry.title,
            entry.slug,
            entry.widgets.join(", ")
        ),
        _ => block_code(block_idx).full.clone(),
    }
}

impl DocsApp {
    pub(super) fn render_block_install_section(
        &self,
        arena: &mut UiArena,
        entry: &BlockEntry,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let tab = self.blocks.install_tab % 3;
        let copied = self.blocks.install_copied;

        let tab_labels = ["Cargo", "AI Prompt", "Manual"];

        ui!(arena, t =>
            Column(
                w_full,
                gap: 12.0,
                anchor: ANCHOR_BLK_INSTALL,
                children: [
                    Text("Installation", color: c.text, size: 20.0, weight: Bold),
                    Column(
                        w_full,
                        rounded: t.radius.lg,
                        bg: c.surface,
                        border: (1.0, c.border),
                        clip,
                        children: [
                            Row(
                                wrap,
                                w_full,
                                items_center,
                                justify_between,
                                gap: 8.0,
                                px: 14.0,
                                py: 10.0,
                                border_sides: eayui_core::BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border),
                                children: [
                                    Row(
                                        items_center,
                                        gap: 4.0,
                                        children: [
                                            for (i, &lbl) in tab_labels.iter().enumerate() {
                                                let active = tab == i;
                                                Row(
                                                    items_center,
                                                    px: 11.0,
                                                    py: 5.0,
                                                    rounded: t.radius.sm,
                                                    bg: if active {
                                                        c.elevated
                                                    } else {
                                                        c.canvas.with_alpha(0.0)
                                                    },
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
                                                    on_click: crate::Msg::from(
                                                        crate::block_msg::ExplorerBlockMsg::BlocksInstallTabBase(
                                                            (i as u64) as usize,
                                                        ),
                                                    ),
                                                    child: Text(
                                                        lbl,
                                                        color: if active { c.text } else { c.text_muted },
                                                        size: 12.0,
                                                        weight: Medium,
                                                        no_wrap,
                                                    ),
                                                )
                                            }
                                        ],
                                    ),
                                    Text(
                                        "Pure Rust · Skill Ready",
                                        color: c.text_muted,
                                        size: 11.0,
                                        family: Mono,
                                        no_wrap,
                                    ),
                                ],
                            ),
                            match tab {
                                0 => Row(
                                    wrap,
                                    w_full,
                                    items_center,
                                    justify_between,
                                    gap: 12.0,
                                    p: 16.0,
                                    children: [
                                        Row(
                                            items_center,
                                            gap: 10.0,
                                            children: [
                                                Icon(
                                                    IconKind::Terminal,
                                                    size: 16.0,
                                                    color: c.accent,
                                                ),
                                                Column(
                                                    gap: 3.0,
                                                    children: [
                                                        Text(
                                                            "cargo add eayui",
                                                            color: c.text,
                                                            size: 13.0,
                                                            family: Mono,
                                                        ),
                                                        Text(
                                                            format!("use eayui_components::prelude::*; // mount {}", entry.slug),
                                                            color: c.text_muted,
                                                            size: 11.5,
                                                            family: Mono,
                                                        ),
                                                    ],
                                                ),
                                            ],
                                        ),
                                        Button(
                                            if copied { "Copied!" } else { "Copy Command" },
                                            leading_icon: if copied {
                                                IconKind::Check
                                            } else {
                                                IconKind::Copy
                                            },
                                            variant: if copied {
                                                ButtonVariant::Primary
                                            } else {
                                                ButtonVariant::Secondary
                                            },
                                            size: ControlSize::Sm,
                                            on_click: crate::Msg::from(
                                            crate::block_msg::ExplorerBlockMsg::BlocksInstallCopy,
                                            ),
                                        ),
                                    ],
                                ),
                                1 => {
                                    let desc = format!(
                                        "Install the official eayui Agent Skill so Claude Code, Cursor, or Codex builds {} directly from one prompt.",
                                        entry.slug
                                    );
                                    Row(
                                        wrap,
                                        w_full,
                                        items_center,
                                        justify_between,
                                        gap: 14.0,
                                        p: 16.0,
                                        children: [
                                            Row(
                                                grow: 1.0,
                                                min_w: 220.0,
                                                items_center,
                                                gap: 12.0,
                                                children: [
                                                    Row(
                                                        w: 34.0,
                                                        h: 34.0,
                                                        shrink_0,
                                                        items_center,
                                                        justify_center,
                                                        rounded: t.radius.full,
                                                        bg: c.elevated,
                                                        border: (1.0, c.border),
                                                        child: Icon(
                                                            IconKind::Sparkles,
                                                            size: 16.0,
                                                            color: c.accent,
                                                        ),
                                                    ),
                                                    Column(
                                                        grow: 1.0,
                                                        min_w: 200.0,
                                                        gap: 3.0,
                                                        children: [
                                                            Text(
                                                                "Make your AI an eayui expert",
                                                                color: c.text,
                                                                size: 14.0,
                                                                weight: SemiBold,
                                                            ),
                                                            Text(
                                                                desc,
                                                                color: c.text_muted,
                                                                size: 12.5,
                                                            ),
                                                        ],
                                                    ),
                                                ],
                                            ),
                                            Row(
                                                wrap,
                                                items_center,
                                                gap: 8.0,
                                                children: [
                                                    Button(
                                                        if copied {
                                                            "Prompt Copied!"
                                                        } else {
                                                            "Copy Prompt"
                                                        },
                                                        leading_icon: if copied {
                                                            IconKind::Check
                                                        } else {
                                                            IconKind::Copy
                                                        },
                                                        variant: ButtonVariant::Primary,
                                                        size: ControlSize::Sm,
                                                        on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksInstallCopy),
                                                    ),
                                                    Button(
                                                        "Open /skills",
                                                        variant: ButtonVariant::Outline,
                                                        size: ControlSize::Sm,
                                                        on_click: crate::Msg::Nav(crate::Nav::Skills),
                                                    ),
                                                ],
                                            ),
                                        ],
                                    )
                                }
                                _ => {
                                    let filename =
                                        format!("src/blocks/{}.rs", entry.slug.replace('-', "_"));
                                    Column(
                                        w_full,
                                        p: 12.0,
                                        child: self.render_source_card(
                                        arena,
                                        0x1000 + entry.index as u64,
                                        &filename,
                                        block_code(entry.index),
                                        crate::Msg::Block(crate::BlockMsg::Explorer(
                                        crate::block_msg::ExplorerBlockMsg::BlocksInstallCopy,
                                        )),
                                        copied,
                                        ),
                                    )
                                }
                            }
                        ],
                    ),
                ],
            )
        )
    }

    pub(super) fn render_block_overview_section(
        &self,
        arena: &mut UiArena,
        entry: &BlockEntry,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        ui!(arena, t =>
            Column(
                w_full,
                gap: 12.0,
                anchor: ANCHOR_BLK_OVERVIEW,
                children: [
                    Text("Overview", color: c.text, size: 20.0, weight: Bold),
                    Container(
                        max_w: 760.0,
                        child: Text(entry.overview, color: c.text_secondary, size: 14.0),
                    ),
                    Row(
                        wrap,
                        w_full,
                        items_center,
                        gap: 6.0,
                        children: [
                            Text(
                                "Built with:",
                                color: c.text_muted,
                                size: 12.0,
                                weight: Medium,
                                no_wrap,
                            ),
                            for &slug in entry.widgets {
                                let found =
                                    COMPONENTS.iter().enumerate().find(|(_, d)| d.slug == slug);
                                Row(
                                    items_center,
                                    px: 9.0,
                                    py: 4.0,
                                    rounded: t.radius.full,
                                    bg: c.surface,
                                    border: (1.0, c.border),
                                    hover_bg: c.hover,
                                    if let Some((comp_idx, _)) = found {
                                        cursor: CursorStyle::Pointer,
                                        on_click: crate::Msg::SelectComponent(comp_idx as u64 as usize),
                                    },
                                    child: Text(
                                        slug,
                                        color: c.text,
                                        size: 11.5,
                                        family: Mono,
                                        no_wrap,
                                    ),
                                )
                            }
                        ],
                    ),
                ],
            )
        )
    }

    pub(super) fn render_block_faq_section(
        &self,
        arena: &mut UiArena,
        entry: &BlockEntry,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        ui!(arena, t =>
            Column(
                w_full,
                gap: 4.0,
                anchor: ANCHOR_BLK_FAQ,
                children: [
                    Text("FAQ", color: c.text, size: 20.0, weight: Bold),
                    Separator::horizontal(),
                    Column(
                        w_full,
                        children: [
                            for (i, &(q, a)) in entry.faqs.iter().take(4).enumerate() {
                                let open = (self.blocks.faq_open & (1u8 << i)) != 0;
                                let q_row = ui!(arena, t =>
                                    Row(
                                        w_full,
                                        items_center,
                                        justify_between,
                                        gap: 12.0,
                                        py: 14.0,
                                        px: 4.0,
                                        rounded: t.radius.sm,
                                        hover_bg: c.elevated.with_alpha(0.55),
                                        cursor: CursorStyle::Pointer,
                                        on_click: crate::Msg::from(
                                            crate::block_msg::ExplorerBlockMsg::BlocksFaqBase(
                                                (i as u64) as usize,
                                            ),
                                        ),
                                        children: [
                                            Container(
                                                grow: 1.0,
                                                min_w: 0.0,
                                                child: Text(
                                                    q,
                                                    color: c.text,
                                                    size: 14.5,
                                                    weight: SemiBold,
                                                ),
                                            ),
                                            Icon(
                                                if open { IconKind::Minus } else { IconKind::Plus },
                                                size: 15.0,
                                                color: c.text_muted,
                                            ),
                                        ],
                                    )
                                );
                                q_row,
                                if open {
                                    Container(
                                        w_full,
                                        max_w: 760.0,
                                        px: 4.0,
                                        pb: 14.0,
                                        child: Text(a, color: c.text_muted, size: 13.5),
                                    )
                                }
                                Separator::horizontal(),
                            }
                        ],
                    ),
                ],
            )
        )
    }

    pub(super) fn render_block_related_section(
        &self,
        arena: &mut UiArena,
        entry: &BlockEntry,
        avail_w: f32,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let mut related: Vec<&BlockEntry> = BLOCKS
            .iter()
            .filter(|b| b.index != entry.index && b.category == entry.category)
            .take(2)
            .collect();
        let pos = block_order_pos(entry.index);
        for offset in 1..BLOCKS.len() {
            if related.len() >= 2 {
                break;
            }
            let cand = &BLOCKS[(pos + offset) % BLOCKS.len()];
            if cand.index != entry.index && !related.iter().any(|r| r.index == cand.index) {
                related.push(cand);
            }
        }

        let grid = {
            let mut flow = Flow {
                view: View::Large,
                y: 1e6,
                salt: 0,
            };
            self.render_block_cards(arena, &related, avail_w, &mut flow)
        };

        ui!(arena, t =>
            Column(
                w_full,
                gap: 12.0,
                anchor: ANCHOR_BLK_RELATED,
                children: [
                    Text("Related Blocks", color: c.text, size: 20.0, weight: Bold),
                    grid,
                ],
            )
        )
    }
}
