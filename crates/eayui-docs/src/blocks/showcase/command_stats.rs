//! Command Menu showcase blocks: `command-launcher` (#45) and `command-search` (#46).

use super::{act_tab, act_toggle, is_on, sc_pill, tab};
use crate::DocsApp;
use eayui_components::{AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, Icon, IconKind, ui};
use eayui_core::{CursorStyle, NodeId, UiArena};

impl DocsApp {
    /// #45 `command-launcher` — Keyboard-first command palette with category tabs & pin actions.
    pub(super) fn render_sc_command_launcher(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 45, max_w);
        let group = tab(arena, 45) % 3;

        const ITEMS: [(&str, &str, &str, usize, IconKind); 6] = [
            ("Create New Project", "Workspace", "⌘N", 1, IconKind::Rocket),
            (
                "Switch Color Theme",
                "Appearance",
                "⌘T",
                1,
                IconKind::Sparkles,
            ),
            (
                "Toggle Liquid Glass",
                "Appearance",
                "⌘G",
                1,
                IconKind::Layers,
            ),
            ("Inspect Layout Tree", "DevTools", "⌘⇧I", 2, IconKind::Code),
            ("Run Cargo Check", "DevTools", "⌘⇧B", 2, IconKind::Terminal),
            (
                "Open Billing Portal",
                "Account",
                "⌘,",
                1,
                IconKind::CreditCard,
            ),
        ];

        let body = ui!(arena, t =>
            Column(
                w_full,
                gap: 12.0,
                p: 20.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        gap: 10.0,
                        px: 12.0,
                        py: 10.0,
                        rounded: t.radius.md,
                        bg: c.surface,
                        border: (1.0, c.border_strong),
                        children: [
                            Row(
                                items_center,
                                gap: 8.0,
                                children: [
                                    Icon(IconKind::Command, size: 15.0, color: c.accent),
                                    Text(
                                        "Type a command or click to pin...",
                                        color: c.text_muted,
                                        size: 12.5,
                                    ),
                                ],
                            ),
                            Row(
                                gap: 4.0,
                                children: [
                                    for (i, &lbl) in ["All", "Actions", "DevTools"].iter().enumerate() {
                                        sc_pill(arena, t, lbl, group == i, act_tab(45, i))
                                    }
                                ],
                            ),
                        ],
                    ),
                    AnimatedSwitcher(
                        0x5C45_5001,
                        group as u64,
                        Column(
                            w_full,
                            gap: 6.0,
                            children: [
                                for (idx, &(title, cat, kbd, _, icon)) in ITEMS
                                    .iter()
                                    .enumerate()
                                    .filter(|(_, item)| group == 0 || item.3 == group)
                                {
                                    let pinned = is_on(arena, 45, idx as u8);
                                    Row(
                                        w_full,
                                        items_center,
                                        justify_between,
                                        gap: 10.0,
                                        px: 12.0,
                                        py: 8.5,
                                        rounded: t.radius.md,
                                        bg: if pinned { c.elevated } else { c.surface },
                                        border: (1.0, if pinned { c.border_strong } else { c.border }),
                                        hover_bg: c.hover,
                                        cursor: CursorStyle::Pointer,
                                        on_click: act_toggle(45, idx as u8),
                                        children: [
                                            Row(
                                                items_center,
                                                gap: 10.0,
                                                children: [
                                                    Icon(
                                                        icon,
                                                        size: 14.0,
                                                        color: if pinned {
                                                            c.accent
                                                        } else {
                                                            c.text_secondary
                                                        },
                                                    ),
                                                    Text(
                                                        title,
                                                        color: c.text,
                                                        size: 12.5,
                                                        weight: Medium,
                                                    ),
                                                    Text(cat, color: c.text_muted, size: 11.0),
                                                ],
                                            ),
                                            Row(
                                                items_center,
                                                gap: 6.0,
                                                children: [
                                                    if pinned {
                                                        Badge("Pinned", tone: BadgeTone::Accent)
                                                    } else {
                                                        Container(w: 0.0, h: 0.0)
                                                    }
                                                    Row(
                                                        px: 6.0,
                                                        py: 2.0,
                                                        rounded: t.radius.sm,
                                                        bg: c.canvas,
                                                        border: (1.0, c.border),
                                                        child: Text(
                                                            kbd,
                                                            color: c.text_muted,
                                                            size: 10.5,
                                                            family: Mono,
                                                            no_wrap,
                                                        ),
                                                    ),
                                                ],
                                            ),
                                        ],
                                    )
                                }
                            ],
                        ),
                        preset: AnimatePreset::Fade,
                        distance: 6.0,
                        motion: t.motion,
                    ),
                ],
            )
        );

        self.sc_wrap(
            arena,
            45,
            "command-launcher",
            "Command Menu Launcher",
            order,
            preview_w,
            max_w,
            body,
        )
    }

    /// #46 `command-search` — Scoped global workspace search with instant result preview.
    pub(super) fn render_sc_command_search(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 46, max_w);
        let scope = tab(arena, 46) % 3;
        let selected = if is_on(arena, 46, 1) { 1 } else { 0 };

        const RESULTS: [(&str, &str, &str, usize); 4] = [
            (
                "crates/eayui-core/src/renderer.rs",
                "GPU Instanced Quad Pipeline",
                "428 LOC · Modified 2m ago",
                0,
            ),
            (
                "crates/eayui-docs/src/blocks/catalog.rs",
                "28-Category Blocks Registry",
                "266 LOC · Modified 6m ago",
                0,
            ),
            (
                "docs/liquid-glass-guide.md",
                "Optical Refraction & Rim Tuning",
                "Docs · Updated today",
                1,
            ),
            (
                "PR #418 — Fix Offcanvas Z-Index",
                "Merged by eka · +24 -4",
                "Pull Request · #418",
                2,
            ),
        ];

        let filtered: Vec<&(&str, &str, &str, usize)> = RESULTS
            .iter()
            .filter(|r| scope == 0 && r.3 == 0 || scope > 0 && r.3 == scope)
            .collect();
        let active_item = filtered
            .get(selected.min(filtered.len().saturating_sub(1)))
            .copied()
            .unwrap_or(&RESULTS[0]);

        let body = ui!(arena, t =>
            Column(
                w_full,
                gap: 14.0,
                p: 20.0,
                bg: c.canvas,
                border: (1.0, c.border),
                rounded: t.radius.lg,
                children: [
                    Row(
                        wrap,
                        w_full,
                        items_center,
                        justify_between,
                        gap: 8.0,
                        children: [
                            Row(
                                items_center,
                                gap: 8.0,
                                children: [
                                    Icon(IconKind::Search, size: 15.0, color: c.text_muted),
                                    Text(
                                        "Search workspace",
                                        color: c.text,
                                        size: 14.0,
                                        weight: SemiBold,
                                    ),
                                ],
                            ),
                            Row(
                                gap: 4.0,
                                children: [
                                    for (i, &lbl) in ["Code", "Docs", "Issues"].iter().enumerate() {
                                        sc_pill(arena, t, lbl, scope == i, act_tab(46, i))
                                    }
                                ],
                            ),
                        ],
                    ),
                    Row(
                        wrap,
                        w_full,
                        gap: 12.0,
                        children: [
                            Column(
                                grow: 1.0,
                                basis: 0.0,
                                min_w: 220.0,
                                gap: 8.0,
                                children: [
                                    for (i, item) in filtered.iter().enumerate() {
                                        let is_sel =
                                            i == selected.min(filtered.len().saturating_sub(1));
                                        Column(
                                            w_full,
                                            gap: 3.0,
                                            px: 12.0,
                                            py: 10.0,
                                            rounded: t.radius.md,
                                            bg: if is_sel { c.elevated } else { c.surface },
                                            border: (1.0, if is_sel { c.accent } else { c.border }),
                                            hover_bg: c.hover,
                                            cursor: CursorStyle::Pointer,
                                            on_click: act_toggle(46, 1),
                                            children: [
                                                Text(
                                                    item.1,
                                                    color: c.text,
                                                    size: 12.5,
                                                    weight: Medium,
                                                ),
                                                Text(
                                                    item.0,
                                                    color: c.text_muted,
                                                    size: 10.5,
                                                    family: Mono,
                                                ),
                                            ],
                                        )
                                    }
                                ],
                            ),
                            Column(
                                grow: 1.1,
                                basis: 0.0,
                                min_w: 220.0,
                                child: AnimatedSwitcher(
                                    0x5C46_5001,
                                    ((scope as u64) << 4) | (selected as u64),
                                    Column(
                                        w_full,
                                        gap: 10.0,
                                        p: 16.0,
                                        rounded: t.radius.md,
                                        bg: c.surface,
                                        border: (1.0, c.border),
                                        children: [
                                            Badge("Instant Preview", tone: BadgeTone::Accent),
                                            Text(
                                                active_item.1,
                                                color: c.text,
                                                size: 15.0,
                                                weight: SemiBold,
                                            ),
                                            Text(
                                                active_item.0,
                                                color: c.accent,
                                                size: 11.0,
                                                family: Mono,
                                            ),
                                            Text(active_item.2, color: c.text_muted, size: 11.5),
                                            Container(
                                                p: 10.0,
                                                rounded: t.radius.sm,
                                                bg: c.canvas,
                                                border: (1.0, c.border),
                                                child: Text(
                                                    "pub fn render_frame(&mut self, arena: &UiArena) -> Result<()>",
                                                    color: c.text_secondary,
                                                    size: 10.5,
                                                    family: Mono,
                                                ),
                                            ),
                                        ],
                                    ),
                                    preset: AnimatePreset::SlideUp,
                                    distance: 6.0,
                                    motion: t.motion,
                                ),
                            ),
                        ],
                    ),
                ],
            )
        );

        self.sc_wrap(
            arena,
            46,
            "command-search",
            "Global Workspace Search",
            order,
            preview_w,
            max_w,
            body,
        )
    }
}
