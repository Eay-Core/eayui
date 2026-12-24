//! Settings block (`settings-01`).

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use crate::blocks::navbar::{flag, pick, set, set_each, toggle};
use eayui_components::{
    AnimatePreset, AnimatedSwitcher, Avatar, AvatarStatus, Badge, BadgeTone, Button, ButtonVariant,
    ColorPicker, ColorSwatch, ControlSize, FormField, IconKind, Kbd, PhoneInput, RadioGroup,
    RadioItem, RadioOrientation, Separator, Sidebar, SidebarGroup, SidebarItem, Switch, TextInput,
    ui,
};
use eayui_core::{NodeId, Rgba, UiArena};

impl DocsApp {
    /// Renders `settings-01`: Multi-tab Workspace Settings panel with real navigation
    /// across Profile, GPU & Display, Keyboard Shortcuts, and Notifications.
    pub(crate) fn render_block_settings_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let vsync = flag(arena, 4, 1, true);
        let vim = flag(arena, 4, 3, false);
        let alerts = [
            flag(arena, 4, 7, true),
            flag(arena, 4, 8, true),
            flag(arena, 4, 9, false),
        ];
        let saves = pick(arena, 4, 5, 1000, 0);
        let country = pick(arena, 4, 6, 5, 0);
        let backend = pick(arena, 4, 2, 3, 2);
        let accent = pick(arena, 4, 4, 4, 0);
        let preview_w = self.block_preview_width(arena, 4, max_w);
        let wide = preview_w >= 640.0;

        let tab = pick(arena, 4, 0, 4, 0);
        let side_or_tabs = ui!(arena, t =>
            if wide {
                Sidebar(
                    [SidebarGroup::new(
                        "Workspace Settings",
                        [
                            SidebarItem::new("Profile", tab == 0, set(4, 0, 0))
                                .icon(IconKind::Star),
                            SidebarItem::new("GPU & Display", tab == 1, set(4, 0, 1))
                                .icon(IconKind::Settings),
                            SidebarItem::new("Shortcuts", tab == 2, set(4, 0, 2))
                                .icon(IconKind::Command),
                            SidebarItem::new("Notifications", tab == 3, set(4, 0, 3))
                                .icon(IconKind::Info),
                        ],
                    )],
                    id: 504,
                    width: 196.0,
                    resizable: true,
                    min_width: 172.0,
                    max_width: 280.0,
                )
            } else {
                Row(
                    wrap,
                    w_full,
                    gap: 6.0,
                    children: [
                        for (i, lbl) in ["Profile", "GPU & Display", "Shortcuts", "Notifications"]
                            .into_iter()
                            .enumerate()
                        {
                            Button(
                                lbl,
                                variant: if tab == i {
                                    ButtonVariant::Primary
                                } else {
                                    ButtonVariant::Outline
                                },
                                size: ControlSize::Sm,
                                on_click: set(4, 0, i),
                            )
                        }
                    ],
                )
            }
        );

        let tab_body_raw = ui!(arena, t =>
            Column(
                w_full,
                gap: 12.0,
                children: [
                    match tab {
                        0 => {
                            Text("Profile & Identity", size: t.type_scale.label, weight: SemiBold),
                            Text(
                                "Public handle, avatar presence, and organization metadata.",
                                color: c.text_muted,
                                size: t.type_scale.caption,
                            ),
                            Row(
                                items_center,
                                gap: 12.0,
                                children: [
                                    Avatar(
                                        "Ada Lovelace",
                                        size: ControlSize::Lg,
                                        status: AvatarStatus::Online,
                                    ),
                                    Column(
                                        gap: 2.0,
                                        children: [
                                            Text(
                                                "Ada Lovelace",
                                                size: t.type_scale.small,
                                                weight: Medium,
                                            ),
                                            Text(
                                                "@ada-core • Enterprise Seat",
                                                color: c.text_muted,
                                                size: 11.0,
                                                family: Mono,
                                            ),
                                        ],
                                    ),
                                ],
                            ),
                            FormField("Display Name", TextInput("Ada Lovelace")),
                            FormField("Workspace URL", TextInput("eay.core/meridian")),
                            PhoneInput(
                                "4158890123",
                                country,
                                label: "On-Call Escalation Phone",
                                on_toggle_dropdown: set(4, 6, (country + 1) % 5),
                            ),
                        }
                        1 => {
                            Text(
                                "GPU Renderer & Presentation",
                                size: t.type_scale.label,
                                weight: SemiBold,
                            ),
                            Text(
                                "Control VSync pacing, workspace accent token, and graphics API.",
                                color: c.text_muted,
                                size: t.type_scale.caption,
                            ),
                            Switch(
                                if vsync {
                                    "Hardware VSync (120 Hz ProMotion)"
                                } else {
                                    "Uncapped Low-Latency Present"
                                },
                                vsync,
                                size: ControlSize::Sm,
                                on_click: toggle(4, 1),
                            ),
                            Separator::horizontal(),
                            ColorPicker(
                                [
                                    ColorSwatch::new("Indigo", Rgba::rgba8(99, 102, 241, 255)),
                                    ColorSwatch::new("Emerald", Rgba::rgba8(16, 185, 129, 255)),
                                    ColorSwatch::new("Amber", Rgba::rgba8(245, 158, 11, 255)),
                                    ColorSwatch::new("Rose", Rgba::rgba8(244, 63, 94, 255)),
                                ],
                                accent,
                                set_each(4, 4),
                                label: "Workspace Accent Token",
                            ),
                            Separator::horizontal(),
                            Text(
                                "Graphics Backend",
                                color: c.text_secondary,
                                size: t.type_scale.small,
                                weight: Medium,
                            ),
                            RadioGroup(
                                [
                                    RadioItem::new("Metal (macOS)", set(4, 2, 0)),
                                    RadioItem::new("Vulkan (Linux/Win)", set(4, 2, 1)),
                                    RadioItem::new("WebGPU / WebGL2", set(4, 2, 2)),
                                ],
                                Some(backend),
                                orientation: if wide {
                                    RadioOrientation::Horizontal
                                } else {
                                    RadioOrientation::Vertical
                                },
                                size: ControlSize::Sm,
                            ),
                        }
                        2 => {
                            Text("Keyboard Shortcuts", size: t.type_scale.label, weight: SemiBold),
                            Switch(
                                "Enable Vim navigation bindings (j/k/g)",
                                vim,
                                size: ControlSize::Sm,
                                on_click: toggle(4, 3),
                            ),
                            for (desc, keys) in [
                                ("Open Command Palette", &["Cmd", "K"][..]),
                                ("Toggle Sidebar Rail", &["Cmd", "B"][..]),
                                ("Switch Theme Preset", &["Alt", "T"][..]),
                            ] {
                                Row(
                                    w_full,
                                    items_center,
                                    justify_between,
                                    py: 6.0,
                                    px: 10.0,
                                    bg: c.elevated,
                                    rounded: t.radius.md,
                                    children: [
                                        Text(
                                            desc,
                                            color: c.text_secondary,
                                            size: t.type_scale.small,
                                        ),
                                        Row(
                                            gap: 4.0,
                                            children: [
                                                for k in keys {
                                                    Kbd(*k)
                                                }
                                            ],
                                        ),
                                    ],
                                )
                            }
                        }
                        _ => {
                            Text(
                                "Alerts & Notifications",
                                size: t.type_scale.label,
                                weight: SemiBold,
                            ),
                            for (i, (ttl, desc)) in [
                                (
                                    "Production deployment alerts",
                                    "Instant banner on new WASM/native releases",
                                ),
                                (
                                    "Security & new session logins",
                                    "Notify when a new hardware passkey connects",
                                ),
                                (
                                    "Weekly telemetry digest",
                                    "Automated summary every Monday at 09:00 UTC",
                                ),
                            ]
                            .into_iter()
                            .enumerate() {
                                Switch(
                                    ttl,
                                    alerts[i],
                                    description: desc,
                                    size: ControlSize::Sm,
                                    on_click: toggle(4, 7 + i as u64),
                                )
                            }
                        }
                    }
                ],
            )
        );

        let right_panel = ui!(arena, t =>
            Column(
                grow: 1.0,
                gap: 12.0,
                p: 20.0,
                children: [
                    AnimatedSwitcher(
                        0x5E77_5001,
                        tab as u64,
                        tab_body_raw,
                        preset: AnimatePreset::SlideUp,
                        distance: 8.0,
                        motion: t.motion,
                    ),
                    Separator::horizontal(),
                    Row(
                        wrap,
                        items_center,
                        gap: 10.0,
                        children: [
                            Button(
                                "Save Preferences",
                                variant: ButtonVariant::Primary,
                                size: ControlSize::Sm,
                                on_click: set(4, 5, saves + 1),
                            ),
                            if saves > 0 {
                                Badge(format!("Saved (rev #{})", saves), tone: BadgeTone::Success)
                            }
                        ],
                    ),
                ],
            )
        );

        let preview = ui!(arena, t =>
            if wide {
                Row(
                    w_full,
                    bg: c.surface,
                    border: (1.0, c.border),
                    rounded: t.radius.lg,
                    clip,
                    children: [side_or_tabs, right_panel],
                )
            } else {
                Column(
                    w_full,
                    gap: 12.0,
                    p: 14.0,
                    bg: c.surface,
                    border: (1.0, c.border),
                    rounded: t.radius.lg,
                    children: [side_or_tabs, right_panel],
                )
            }
        );

        self.block_frame(
            arena,
            BlockMeta {
                index: 4,
                slug: "settings-01",
                title: "Multi-Tab Workspace Settings",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }
}
