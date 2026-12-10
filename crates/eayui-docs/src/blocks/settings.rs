//! Settings block (`settings-01`).

use super::chrome::BlockMeta;
use super::state::*;
use crate::DocsApp;
use eayui_components::{
    Avatar, AvatarStatus, Badge, BadgeTone, Button, ButtonVariant, ControlSize, FormField,
    IconKind, Kbd, RadioGroup, RadioItem, RadioOrientation, Separator, Sidebar, SidebarGroup,
    SidebarItem, Switch, TextInput,
};
use eayui_core::{NodeId, UiArena, div, text, text_medium, text_mono, text_semibold};

impl DocsApp {
    /// Renders `settings-01`: Multi-tab Workspace Settings panel with real navigation
    /// across Profile, GPU & Display, Keyboard Shortcuts, and Notifications.
    pub(super) fn render_block_settings_01(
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

        let tab_names = ["Profile", "GPU & Display", "Shortcuts", "Notifications"];
        let side_or_tabs = if wide {
            Sidebar::new([SidebarGroup::new(
                "Workspace Settings",
                [
                    SidebarItem::new("Profile", b.settings_tab == 0, ACT_BLOCKS_SET_TAB_BASE)
                        .icon(IconKind::Star),
                    SidebarItem::new(
                        "GPU & Display",
                        b.settings_tab == 1,
                        ACT_BLOCKS_SET_TAB_BASE + 1,
                    )
                    .icon(IconKind::Settings),
                    SidebarItem::new(
                        "Shortcuts",
                        b.settings_tab == 2,
                        ACT_BLOCKS_SET_TAB_BASE + 2,
                    )
                    .icon(IconKind::Command),
                    SidebarItem::new(
                        "Notifications",
                        b.settings_tab == 3,
                        ACT_BLOCKS_SET_TAB_BASE + 3,
                    )
                    .icon(IconKind::Info),
                ],
            )])
            .id(504)
            .width(196.0)
            .build(arena, t)
        } else {
            let pills: Vec<NodeId> = tab_names
                .iter()
                .enumerate()
                .map(|(i, &lbl)| {
                    Button::new(lbl)
                        .variant(if b.settings_tab == i {
                            ButtonVariant::Primary
                        } else {
                            ButtonVariant::Outline
                        })
                        .size(ControlSize::Sm)
                        .on_click(ACT_BLOCKS_SET_TAB_BASE + i as u64)
                        .build(arena, t)
                })
                .collect();
            div()
                .row()
                .wrap()
                .w_full()
                .gap(6.0)
                .children(pills)
                .build(arena)
        };

        let mut panel_items: Vec<NodeId> = Vec::new();
        match b.settings_tab {
            0 => {
                panel_items.push(text_semibold(
                    arena,
                    "Profile & Identity",
                    c.text,
                    t.type_scale.label,
                ));
                panel_items.push(text(
                    arena,
                    "Public handle, avatar presence, and organization metadata.",
                    c.text_muted,
                    t.type_scale.caption,
                ));
                let prof_hdr = div()
                    .row()
                    .items_center()
                    .gap(12.0)
                    .children([
                        Avatar::new("Ada Lovelace")
                            .size(ControlSize::Lg)
                            .status(AvatarStatus::Online)
                            .build(arena, t),
                        div()
                            .col()
                            .gap(2.0)
                            .children([
                                text_medium(arena, "Ada Lovelace", c.text, t.type_scale.small),
                                text_mono(arena, "@ada-core • Enterprise Seat", c.text_muted, 11.0),
                            ])
                            .build(arena),
                    ])
                    .build(arena);
                panel_items.push(prof_hdr);
                panel_items.push(
                    FormField::new(
                        "Display Name",
                        TextInput::new("Ada Lovelace").build(arena, t),
                    )
                    .build(arena, t),
                );
                panel_items.push(
                    FormField::new(
                        "Workspace URL",
                        TextInput::new("eay.core/meridian").build(arena, t),
                    )
                    .build(arena, t),
                );
            }
            1 => {
                panel_items.push(text_semibold(
                    arena,
                    "GPU Renderer & Presentation",
                    c.text,
                    t.type_scale.label,
                ));
                panel_items.push(text(
                    arena,
                    "Control VSync pacing and preferred native/web graphics API.",
                    c.text_muted,
                    t.type_scale.caption,
                ));
                panel_items.push(
                    Switch::new(
                        if b.settings_vsync {
                            "Hardware VSync (120 Hz ProMotion)"
                        } else {
                            "Uncapped Low-Latency Present"
                        },
                        b.settings_vsync,
                    )
                    .size(ControlSize::Sm)
                    .on_click(ACT_BLOCKS_SET_VSYNC)
                    .build(arena, t),
                );
                panel_items.push(Separator::horizontal().build(arena, t));
                panel_items.push(text_medium(
                    arena,
                    "Graphics Backend",
                    c.text_secondary,
                    t.type_scale.small,
                ));
                panel_items.push(
                    RadioGroup::new(
                        [
                            RadioItem::new("Metal (macOS)", ACT_BLOCKS_SET_BACKEND_BASE),
                            RadioItem::new("Vulkan (Linux/Win)", ACT_BLOCKS_SET_BACKEND_BASE + 1),
                            RadioItem::new("WebGPU / WebGL2", ACT_BLOCKS_SET_BACKEND_BASE + 2),
                        ],
                        Some(b.settings_backend),
                    )
                    .orientation(if wide {
                        RadioOrientation::Horizontal
                    } else {
                        RadioOrientation::Vertical
                    })
                    .size(ControlSize::Sm)
                    .build(arena, t),
                );
            }
            2 => {
                panel_items.push(text_semibold(
                    arena,
                    "Keyboard Shortcuts",
                    c.text,
                    t.type_scale.label,
                ));
                panel_items.push(
                    Switch::new(
                        "Enable Vim navigation bindings (j/k/g)",
                        b.settings_vim_mode,
                    )
                    .size(ControlSize::Sm)
                    .on_click(ACT_BLOCKS_SET_VIM)
                    .build(arena, t),
                );
                for (desc, keys) in [
                    ("Open Command Palette", &["Cmd", "K"][..]),
                    ("Toggle Sidebar Rail", &["Cmd", "B"][..]),
                    ("Switch Theme Preset", &["Alt", "T"][..]),
                ] {
                    let kbds: Vec<NodeId> =
                        keys.iter().map(|k| Kbd::new(*k).build(arena, t)).collect();
                    panel_items.push(
                        div()
                            .row()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .py(6.0)
                            .px(10.0)
                            .bg(c.elevated)
                            .rounded(t.radius.md)
                            .children([
                                text(arena, desc, c.text_secondary, t.type_scale.small),
                                div().row().gap(4.0).children(kbds).build(arena),
                            ])
                            .build(arena),
                    );
                }
            }
            _ => {
                panel_items.push(text_semibold(
                    arena,
                    "Alerts & Notifications",
                    c.text,
                    t.type_scale.label,
                ));
                let alert_rows = [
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
                ];
                for (i, (ttl, desc)) in alert_rows.iter().enumerate() {
                    panel_items.push(
                        Switch::new(*ttl, b.settings_alerts[i])
                            .description(*desc)
                            .size(ControlSize::Sm)
                            .on_click(ACT_BLOCKS_SET_ALERT_BASE + i as u64)
                            .build(arena, t),
                    );
                }
            }
        }

        panel_items.push(Separator::horizontal().build(arena, t));
        let mut footer_row = vec![
            Button::new("Save Preferences")
                .variant(ButtonVariant::Primary)
                .size(ControlSize::Sm)
                .on_click(ACT_BLOCKS_SET_SAVE)
                .build(arena, t),
        ];
        if b.settings_saved_count > 0 {
            footer_row.push(
                Badge::new(format!("Saved (rev #{})", b.settings_saved_count))
                    .tone(BadgeTone::Success)
                    .build(arena, t),
            );
        }
        panel_items.push(
            div()
                .row()
                .wrap()
                .items_center()
                .gap(10.0)
                .children(footer_row)
                .build(arena),
        );

        let right_panel = div()
            .col()
            .grow(1.0)
            .gap(12.0)
            .p(20.0)
            .children(panel_items)
            .build(arena);

        let preview = if wide {
            div()
                .row()
                .w_full()
                .bg(c.surface)
                .border(1.0, c.border)
                .rounded(t.radius.lg)
                .clip()
                .children([side_or_tabs, right_panel])
                .build(arena)
        } else {
            div()
                .col()
                .w_full()
                .gap(12.0)
                .p(14.0)
                .bg(c.surface)
                .border(1.0, c.border)
                .rounded(t.radius.lg)
                .children([side_or_tabs, right_panel])
                .build(arena)
        };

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
