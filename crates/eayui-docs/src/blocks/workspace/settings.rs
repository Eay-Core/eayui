//! Settings block (`settings-01`).

use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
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
        let b = &self.blocks;
        let preview_w = self.block_preview_width(arena, 4, max_w);
        let wide = preview_w >= 640.0;

        let tab = b.settings_tab;
        let profile_phone = PhoneInput::new("4158890123", b.auth_phone_country)
            .label("On-Call Escalation Phone")
            .on_toggle_dropdown(crate::Msg::Block(crate::BlockMsg::Explorer(
                crate::block_msg::ExplorerBlockMsg::BlocksAuthPhoneCountry,
            )))
            .build(arena, t);
        let accent_picker = ColorPicker::new(
            [
                ColorSwatch::new("Indigo", Rgba::rgba8(99, 102, 241, 255)),
                ColorSwatch::new("Emerald", Rgba::rgba8(16, 185, 129, 255)),
                ColorSwatch::new("Amber", Rgba::rgba8(245, 158, 11, 255)),
                ColorSwatch::new("Rose", Rgba::rgba8(244, 63, 94, 255)),
            ],
            b.settings_accent_idx,
            eayui_core::indexed(|i| {
                crate::Msg::Block(crate::BlockMsg::Explorer(
                    crate::block_msg::ExplorerBlockMsg::BlocksSetAccentBase(i),
                ))
            }),
        )
        .label("Workspace Accent Token")
        .build(arena, t);
        let side_or_tabs = ui!(arena, t =>
            if wide {
                Sidebar(
                    [SidebarGroup::new(
                        "Workspace Settings",
                        [
                            SidebarItem::new("Profile", tab == 0, crate::Msg::Block(crate::BlockMsg::Explorer(crate::block_msg::ExplorerBlockMsg::BlocksSetTabBase(0)))).icon(IconKind::Star),
                            SidebarItem::new("GPU & Display", tab == 1, crate::Msg::Block(crate::BlockMsg::Explorer(crate::block_msg::ExplorerBlockMsg::BlocksSetTabBase(1))))
                                .icon(IconKind::Settings),
                            SidebarItem::new("Shortcuts", tab == 2, crate::Msg::Block(crate::BlockMsg::Explorer(crate::block_msg::ExplorerBlockMsg::BlocksSetTabBase(2)))).icon(IconKind::Command),
                            SidebarItem::new("Notifications", tab == 3, crate::Msg::Block(crate::BlockMsg::Explorer(crate::block_msg::ExplorerBlockMsg::BlocksSetTabBase(3)))).icon(IconKind::Info),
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
                        for (i, lbl) in ["Profile", "GPU & Display", "Shortcuts", "Notifications"].into_iter().enumerate() {
                            Button(
                                lbl,
                                variant: if tab == i { ButtonVariant::Primary } else { ButtonVariant::Outline },
                                size: ControlSize::Sm,
                                on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksSetTabBase((i as u64) as usize)),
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
                                    Avatar("Ada Lovelace", size: ControlSize::Lg, status: AvatarStatus::Online),
                                    Column(
                                        gap: 2.0,
                                        children: [
                                            Text("Ada Lovelace", size: t.type_scale.small, weight: Medium),
                                            Text("@ada-core • Enterprise Seat", color: c.text_muted, size: 11.0, family: Mono),
                                        ],
                                    ),
                                ],
                            ),
                            FormField("Display Name", TextInput("Ada Lovelace")),
                            FormField("Workspace URL", TextInput("eay.core/meridian")),
                            profile_phone,
                        }
                        1 => {
                            Text("GPU Renderer & Presentation", size: t.type_scale.label, weight: SemiBold),
                            Text(
                                "Control VSync pacing, workspace accent token, and graphics API.",
                                color: c.text_muted,
                                size: t.type_scale.caption,
                            ),
                            Switch(
                                if b.settings_vsync {
                                    "Hardware VSync (120 Hz ProMotion)"
                                } else {
                                    "Uncapped Low-Latency Present"
                                },
                                b.settings_vsync,
                                size: ControlSize::Sm,
                                on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksSetVsync),
                            ),
                            Separator::horizontal(),
                            accent_picker,
                            Separator::horizontal(),
                            Text("Graphics Backend", color: c.text_secondary, size: t.type_scale.small, weight: Medium),
                            RadioGroup(
                                [
                                    RadioItem::new("Metal (macOS)", crate::Msg::Block(crate::BlockMsg::Explorer(crate::block_msg::ExplorerBlockMsg::BlocksSetBackendBase(0)))),
                                    RadioItem::new("Vulkan (Linux/Win)", crate::Msg::Block(crate::BlockMsg::Explorer(crate::block_msg::ExplorerBlockMsg::BlocksSetBackendBase(1)))),
                                    RadioItem::new("WebGPU / WebGL2", crate::Msg::Block(crate::BlockMsg::Explorer(crate::block_msg::ExplorerBlockMsg::BlocksSetBackendBase(2)))),
                                ],
                                Some(b.settings_backend),
                                orientation: if wide { RadioOrientation::Horizontal } else { RadioOrientation::Vertical },
                                size: ControlSize::Sm,
                            ),
                        }
                        2 => {
                            Text("Keyboard Shortcuts", size: t.type_scale.label, weight: SemiBold),
                            Switch(
                                "Enable Vim navigation bindings (j/k/g)",
                                b.settings_vim_mode,
                                size: ControlSize::Sm,
                                on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksSetVim),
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
                                        Text(desc, color: c.text_secondary, size: t.type_scale.small),
                                        Row(gap: 4.0, children: [for k in keys { Kbd(*k) }]),
                                    ],
                                )
                            }
                        }
                        _ => {
                            Text("Alerts & Notifications", size: t.type_scale.label, weight: SemiBold),
                            for (i, (ttl, desc)) in [
                                ("Production deployment alerts", "Instant banner on new WASM/native releases"),
                                ("Security & new session logins", "Notify when a new hardware passkey connects"),
                                ("Weekly telemetry digest", "Automated summary every Monday at 09:00 UTC"),
                            ]
                            .into_iter()
                            .enumerate()
                            {
                                Switch(
                                    ttl,
                                    b.settings_alerts[i],
                                    description: desc,
                                    size: ControlSize::Sm,
                                    on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksSetAlertBase((i as u64) as usize)),
                                )
                            }
                        }
                    }
                ],
            )
        );
        let tab_body = AnimatedSwitcher::new(0x5E77_5001, tab as u64, tab_body_raw)
            .preset(AnimatePreset::SlideUp)
            .distance(8.0)
            .motion(t.motion)
            .build(arena);

        let right_panel = ui!(arena, t =>
            Column(
                grow: 1.0,
                gap: 12.0,
                p: 20.0,
                children: [
                    tab_body,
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
                                on_click: crate::Msg::from(crate::block_msg::ExplorerBlockMsg::BlocksSetSave),
                            ),
                            if b.settings_saved_count > 0 {
                                Badge(format!("Saved (rev #{})", b.settings_saved_count), tone: BadgeTone::Success)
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
                description: "Real 4-panel settings layout switching live between Profile, GPU Renderer, Shortcuts, and Notifications.",
                code: "div().row().w_full().bg(c.surface).border(1.0, c.border).rounded(t.radius.lg)\n    .children([settings_sidebar, active_settings_panel])\n    .build(arena)",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }
}
