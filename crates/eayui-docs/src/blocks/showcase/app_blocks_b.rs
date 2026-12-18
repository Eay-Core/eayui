//! Application showcase blocks #56–#60:
//! - `Calendar`:    `calendar-agenda` (#56)
//! - `Chat`:        `chat-support` (#57)
//! - `LiquidGlass`: `glass-control-center` (#58)
//! - `EmptyState`:  `empty-project` (#59), `empty-search` (#60)

use super::{act_tab, act_toggle, sc_pill};
use crate::DocsApp;
use crate::blocks::liquid_glass::desktop::dusk_wallpaper;
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Badge, BadgeTone, Button, ButtonVariant, ControlSize, Icon,
    IconKind, LiquidGlass,
};
use eayui_core::{
    CursorStyle, NodeId, Rgba, UiArena, div, text, text_medium, text_mono, text_semibold,
};

impl DocsApp {
    /// #56 `calendar-agenda` — Interactive weekly day-strip agenda with RSVP status toggles.
    pub(super) fn render_sc_calendar_agenda(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 56, max_w);
        let day = self.blocks.sc.tab(56) % 5;

        const DAYS: [(&str, &str); 5] = [
            ("Mon 14", "3 events"),
            ("Tue 15", "2 events"),
            ("Wed 16", "4 events"),
            ("Thu 17", "2 events"),
            ("Fri 18", "3 events"),
        ];

        let day_buttons: Vec<NodeId> = DAYS
            .iter()
            .enumerate()
            .map(|(i, &(label, count))| {
                let active = day == i;
                let act_t = arena.animate_spring(0xA56_0000 + i as u64, if active { 1.0 } else { 0.0 });
                div()
                    .col()
                    .grow(1.0)
                    .basis(0.0)
                    .min_w(90.0)
                    .items_center()
                    .gap(3.0)
                    .py(9.0)
                    .px(8.0)
                    .rounded(t.radius.md)
                    .bg(c.surface.lerp(c.accent, act_t))
                    .border(1.0, c.border.lerp(c.accent, act_t))
                    .hover_bg(if active { c.accent } else { c.hover })
                    .cursor(CursorStyle::Pointer)
                    .on_click(act_tab(56, i))
                    .children([
                        text_semibold(arena, label, if active { c.canvas } else { c.text }, 12.0),
                        text(arena, count, if active { c.canvas } else { c.text_muted }, 10.5),
                    ])
                    .build(arena)
            })
            .collect();

        let events: [(&str, &str, &str, u8); 3] = match day {
            0 => [
                ("09:30 – 10:15", "WGSL Glass Shader Sync", "Core Graphics · Room A", 0),
                ("13:00 – 13:45", "Design Token Review", "Tamsin + Mina · Meet", 1),
                ("16:00 – 16:30", "v0.18 Release Triage", "Platform Engineering", 2),
            ],
            1 => [
                ("10:00 – 11:00", "WASM Bundle Size Audit", "Perf Working Group", 0),
                ("14:30 – 15:15", "Sidebar Icon Rail Walkthrough", "Docs & Blocks Team", 1),
                ("17:00 – 17:30", "Community Office Hours", "Discord Stage", 2),
            ],
            _ => [
                ("09:00 – 09:45", "Layout Engine Profiling", "Taffy Integration", 0),
                ("11:30 – 12:15", "Customer Feedback Synthesis", "Enterprise Accounts", 1),
                ("15:00 – 16:00", "Sprint Demo & Show-and-Tell", "All Hands", 2),
            ],
        };

        let event_rows: Vec<NodeId> = events
            .iter()
            .map(|&(time, title, loc, bit)| {
                let attending = self.blocks.sc.is_on(56, bit);
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(10.0)
                    .px(14.0)
                    .py(11.0)
                    .rounded(t.radius.md)
                    .bg(c.surface)
                    .border(1.0, c.border)
                    .children([
                        div()
                            .row()
                            .items_center()
                            .gap(12.0)
                            .children([
                                text_mono(arena, time, c.accent, 11.0),
                                div()
                                    .col()
                                    .gap(2.0)
                                    .children([
                                        text_semibold(arena, title, c.text, 13.0),
                                        text(arena, loc, c.text_muted, 11.0),
                                    ])
                                    .build(arena),
                            ])
                            .build(arena),
                        Button::new(if attending { "Attending" } else { "RSVP Yes" })
                            .variant(if attending { ButtonVariant::Primary } else { ButtonVariant::Outline })
                            .size(ControlSize::Sm)
                            .on_click(act_toggle(56, bit))
                            .build(arena, t),
                    ])
                    .build(arena)
            })
            .collect();

        let body = div()
            .col()
            .w_full()
            .gap(14.0)
            .p(20.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                div()
                    .row()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .children([
                        text_semibold(arena, "December 2026 · Team Schedule", c.text, 16.0),
                        Badge::new("UTC+7").tone(BadgeTone::Neutral).build(arena, t),
                    ])
                    .build(arena),
                div().row().wrap().w_full().gap(8.0).children(day_buttons).build(arena),
                {
                    let rows = div().col().w_full().gap(8.0).children(event_rows).build(arena);
                    AnimatedSwitcher::new(0xA56_0100, day as u64, rows)
                        .preset(AnimatePreset::SlideUp)
                        .distance(8.0)
                        .motion(t.motion)
                        .build(arena)
                },
            ])
            .build(arena);

        self.sc_wrap(arena, 56, "calendar-agenda", "Weekly Agenda Schedule", order, preview_w, max_w, body)
    }

    /// #57 `chat-support` — Split customer support inbox with conversation selector & quick resolve.
    pub(super) fn render_sc_chat_support(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 57, max_w);
        let thread = self.blocks.sc.tab(57) % 3;
        let resolved = self.blocks.sc.is_on(57, thread as u8);

        const THREADS: [(&str, &str, &str, &str); 3] = [
            (
                "Nadia Kusuma",
                "WebGPU fallback on Safari 18",
                "Hi team — does eayui fall back cleanly when WebGPU is disabled?",
                "Yes! eayui detects adapter support at boot and falls back to WebGL2 with identical Taffy layout.",
            ),
            (
                "Daniel Park",
                "Custom EayTheme accent tokens",
                "Can we load brand hex tokens dynamically from our org settings API?",
                "Construct an EayTheme with your ColorTokens overrides and swap self.theme on the next frame.",
            ),
            (
                "Sora Sato",
                "Liquid Glass blur budget on M1",
                "What is the GPU cost of 6 concurrent LiquidGlass panels at 120Hz?",
                "Around 0.35 ms total on Apple Silicon thanks to shared backdrop capture and instanced SDF edges.",
            ),
        ];

        let list: Vec<NodeId> = THREADS
            .iter()
            .enumerate()
            .map(|(i, &(sender, subj, _, _))| {
                let active = thread == i;
                let done = self.blocks.sc.is_on(57, i as u8);
                div()
                    .col()
                    .w_full()
                    .gap(3.0)
                    .px(11.0)
                    .py(9.5)
                    .rounded(t.radius.md)
                    .bg(if active { c.elevated } else { c.surface })
                    .border(1.0, if active { c.accent } else { c.border })
                    .hover_bg(c.hover)
                    .cursor(CursorStyle::Pointer)
                    .on_click(act_tab(57, i))
                    .children([
                        div()
                            .row()
                            .w_full()
                            .justify_between()
                            .items_center()
                            .children([
                                text_semibold(arena, sender, c.text, 12.5),
                                Badge::new(if done { "Resolved" } else { "Open" })
                                    .tone(if done { BadgeTone::Success } else { BadgeTone::Accent })
                                    .build(arena, t),
                            ])
                            .build(arena),
                        text(arena, subj, c.text_muted, 11.0),
                    ])
                    .build(arena)
            })
            .collect();

        let (sender, subj, question, reply) = THREADS[thread];
        let pane = div()
            .col()
            .grow(1.4)
            .basis(0.0)
            .min_w(260.0)
            .gap(12.0)
            .p(16.0)
            .rounded(t.radius.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .children([
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .gap(8.0)
                    .children([
                        div()
                            .col()
                            .gap(2.0)
                            .children([
                                text_semibold(arena, subj, c.text, 14.5),
                                text(arena, &format!("From {sender} · Priority SLA"), c.text_muted, 11.0),
                            ])
                            .build(arena),
                        Button::new(if resolved { "Reopen Ticket" } else { "Mark Resolved" })
                            .variant(if resolved { ButtonVariant::Outline } else { ButtonVariant::Primary })
                            .size(ControlSize::Sm)
                            .on_click(act_toggle(57, thread as u8))
                            .build(arena, t),
                    ])
                    .build(arena),
                div()
                    .col()
                    .gap(4.0)
                    .p(12.0)
                    .rounded(t.radius.md)
                    .bg(c.canvas)
                    .border(1.0, c.border)
                    .children([
                        text_medium(arena, sender, c.text_secondary, 11.0),
                        text(arena, question, c.text, 12.5),
                    ])
                    .build(arena),
                div()
                    .col()
                    .gap(4.0)
                    .p(12.0)
                    .rounded(t.radius.md)
                    .bg(c.elevated)
                    .border(1.0, c.border_strong)
                    .children([
                        text_medium(arena, "Support Engineer · Suggested Reply", c.accent, 11.0),
                        text(arena, reply, c.text, 12.5),
                    ])
                    .build(arena),
            ])
            .build(arena);

        let body = div()
            .row()
            .wrap()
            .w_full()
            .gap(12.0)
            .p(18.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                div()
                    .col()
                    .grow(1.0)
                    .basis(0.0)
                    .min_w(210.0)
                    .gap(8.0)
                    .children(list)
                    .build(arena),
                AnimatedSwitcher::new(0xA57_0100, thread as u64, pane)
                    .preset(AnimatePreset::SlideUp)
                    .distance(8.0)
                    .motion(t.motion)
                    .build(arena),
            ])
            .build(arena);

        self.sc_wrap(arena, 57, "chat-support", "Support Inbox Split", order, preview_w, max_w, body)
    }

    /// #58 `glass-control-center` — Real refracting Liquid Glass Control Center over dusk backdrop.
    pub(super) fn render_sc_glass_control_center(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let preview_w = self.block_preview_width(arena, 58, max_w);
        let light = self.blocks.sc.tab(58) % 2 == 1;
        let glass = LiquidGlass::REGULAR.dark(!light);
        let fg = if light { Rgba::hex(0x11131A) } else { Rgba::hex(0xF8FAFC) };
        let fg_sub = if light {
            Rgba::hex(0x11131A).with_alpha(0.68)
        } else {
            Rgba::hex(0xF8FAFC).with_alpha(0.72)
        };

        let wallpaper = dusk_wallpaper(arena, preview_w.max(600.0), 340.0, light);

        const TILES: [(&str, &str, IconKind, u8); 4] = [
            ("Wi-Fi", "Studio 6E", IconKind::Globe, 0),
            ("Bluetooth", "AirPods Max", IconKind::Activity, 1),
            ("Focus Mode", "Deep Work", IconKind::ShieldCheck, 2),
            ("AirDrop", "Contacts", IconKind::Send, 3),
        ];

        let tiles: Vec<NodeId> = TILES
            .iter()
            .map(|&(name, sub, icon, bit)| {
                let on = self.blocks.sc.is_on(58, bit);
                let on_t = arena.animate_spring(0xA58_0000 + bit as u64, if on { 1.0 } else { 0.0 });
                div()
                    .row()
                    .grow(1.0)
                    .basis(0.0)
                    .min_w(140.0)
                    .items_center()
                    .gap(10.0)
                    .p(14.0)
                    .rounded(20.0)
                    .liquid_glass(glass)
                    .scale(0.985 + 0.015 * on_t)
                    .cursor(CursorStyle::Pointer)
                    .on_click(act_toggle(58, bit))
                    .children([
                        div()
                            .row()
                            .w(34.0)
                            .h(34.0)
                            .shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded(t.radius.full)
                            .bg(fg.with_alpha(0.14).lerp(t.colors.accent, on_t))
                            .child(
                                Icon::new(icon)
                                    .size(15.0)
                                    .color(fg.lerp(Rgba::hex(0xFFFFFF), on_t))
                                    .build(arena, t),
                            )
                            .build(arena),
                        div()
                            .col()
                            .gap(2.0)
                            .children([
                                text_semibold(arena, name, fg, 12.5),
                                text(arena, if on { sub } else { "Off" }, fg_sub, 10.5),
                            ])
                            .build(arena),
                    ])
                    .build(arena)
            })
            .collect();

        let now_playing = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(12.0)
            .p(16.0)
            .rounded(22.0)
            .liquid_glass(glass)
            .children([
                div()
                    .col()
                    .gap(3.0)
                    .children([
                        text_semibold(arena, "Midnight Shaders (120Hz Mix)", fg, 13.5),
                        text(arena, "Spatial Audio · Multi-Pass Refraction Active", fg_sub, 11.0),
                    ])
                    .build(arena),
                div()
                    .row()
                    .gap(6.0)
                    .children([
                        sc_pill(arena, t, "Dusk", !light, act_tab(58, 0)),
                        sc_pill(arena, t, "Dawn", light, act_tab(58, 1)),
                    ])
                    .build(arena),
            ])
            .build(arena);

        let overlay = div()
            .col()
            .w_full()
            .gap(12.0)
            .p(20.0)
            .z_index(10)
            .children([
                div().row().wrap().w_full().gap(10.0).children(tiles).build(arena),
                now_playing,
            ])
            .build(arena);

        let body = div()
            .col()
            .w_full()
            .min_h(260.0)
            .clip()
            .rounded(t.radius.lg)
            .border(1.0, t.colors.border)
            .children([wallpaper, overlay])
            .build(arena);

        self.sc_wrap(arena, 58, "glass-control-center", "Liquid Glass Control Center", order, preview_w, max_w, body)
    }

    /// #59 `empty-project` — Starter empty state with template presets & instant create action.
    pub(super) fn render_sc_empty_project(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 59, max_w);
        let template = self.blocks.sc.tab(59) % 3;
        let created = self.blocks.sc.is_on(59, 1);

        let pills: Vec<NodeId> = ["SaaS Dashboard", "Desktop IDE", "Liquid Glass App"]
            .iter()
            .enumerate()
            .map(|(i, &lbl)| sc_pill(arena, t, lbl, template == i, act_tab(59, i)))
            .collect();

        let body = div()
            .col()
            .w_full()
            .items_center()
            .gap(14.0)
            .p(32.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                div()
                    .row()
                    .w(48.0)
                    .h(48.0)
                    .items_center()
                    .justify_center()
                    .rounded(t.radius.lg)
                    .bg(c.elevated)
                    .border(1.0, c.border_strong)
                    .child(Icon::new(IconKind::FolderOpen).size(22.0).color(c.accent).build(arena, t))
                    .build(arena),
                text_semibold(arena, "No workspaces yet", c.text, 18.0),
                text(
                    arena,
                    "Pick a starter blueprint below to scaffold your first pure-Rust eayui project.",
                    c.text_muted,
                    12.5,
                ),
                div().row().wrap().gap(6.0).children(pills).build(arena),
                div()
                    .row()
                    .gap(8.0)
                    .children([
                        Button::new(if created { "Workspace Created!" } else { "Create Workspace" })
                            .variant(ButtonVariant::Primary)
                            .size(ControlSize::Sm)
                            .leading_icon(IconKind::Rocket)
                            .on_click(act_toggle(59, 1))
                            .build(arena, t),
                        Button::new("Import Repository")
                            .variant(ButtonVariant::Outline)
                            .size(ControlSize::Sm)
                            .on_click(act_tab(59, (template + 1) % 3))
                            .build(arena, t),
                    ])
                    .build(arena),
            ])
            .build(arena);

        self.sc_wrap(arena, 59, "empty-project", "Empty Workspace Starter", order, preview_w, max_w, body)
    }

    /// #60 `empty-search` — Zero-results search recovery card with one-click filter reset.
    pub(super) fn render_sc_empty_search(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let preview_w = self.block_preview_width(arena, 60, max_w);
        let reset = self.blocks.sc.is_on(60, 1);

        let body = div()
            .col()
            .w_full()
            .items_center()
            .gap(12.0)
            .p(30.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([
                Icon::new(IconKind::Search).size(24.0).color(c.text_muted).build(arena, t),
                text_semibold(
                    arena,
                    if reset { "Showing all 63 blocks again" } else { "No blocks match \"quantum-grid\"" },
                    c.text,
                    17.0,
                ),
                text(
                    arena,
                    if reset {
                        "Your search filter was cleared. Pick any category or try a suggested tag."
                    } else {
                        "Try broadening your query, clearing active category filters, or jumping to a popular tag."
                    },
                    c.text_muted,
                    12.5,
                ),
                div()
                    .row()
                    .wrap()
                    .gap(6.0)
                    .children([
                        sc_pill(arena, t, "sidebar", self.blocks.sc.tab(60) == 0, act_tab(60, 0)),
                        sc_pill(arena, t, "liquid-glass", self.blocks.sc.tab(60) == 1, act_tab(60, 1)),
                        sc_pill(arena, t, "dashboard", self.blocks.sc.tab(60) == 2, act_tab(60, 2)),
                    ])
                    .build(arena),
                Button::new(if reset { "Restore Sample Query" } else { "Reset All Filters" })
                    .variant(if reset { ButtonVariant::Outline } else { ButtonVariant::Primary })
                    .size(ControlSize::Sm)
                    .on_click(act_toggle(60, 1))
                    .build(arena, t),
            ])
            .build(arena);

        self.sc_wrap(arena, 60, "empty-search", "No Search Results State", order, preview_w, max_w, body)
    }
}
