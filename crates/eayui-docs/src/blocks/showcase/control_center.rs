//! Liquid Glass showcase block: `glass-control-center` (#58).

use super::{act_tab, act_toggle, is_on, sc_pill, tab};
use crate::DocsApp;
use crate::blocks::liquid_glass::desktop::dusk_wallpaper;
use eayui_components::{Icon, IconKind, LiquidGlass, ui};
use eayui_core::{CursorStyle, NodeId, Rgba, UiArena};

impl DocsApp {
    /// #58 `glass-control-center` — Real refracting Liquid Glass Control Center over dusk backdrop.
    pub(super) fn render_sc_glass_control_center(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        order: usize,
    ) -> NodeId {
        let t = &self.theme;
        let preview_w = self.block_preview_width(arena, 58, max_w);
        let light = tab(arena, 58) % 2 == 1;
        let glass = LiquidGlass::REGULAR.dark(!light);
        let fg = if light {
            Rgba::hex(0x11131A)
        } else {
            Rgba::hex(0xF8FAFC)
        };
        let fg_sub = if light {
            Rgba::hex(0x11131A).with_alpha(0.68)
        } else {
            Rgba::hex(0xF8FAFC).with_alpha(0.72)
        };

        const TILES: [(&str, &str, IconKind, u8); 4] = [
            ("Wi-Fi", "Studio 6E", IconKind::Globe, 0),
            ("Bluetooth", "AirPods Max", IconKind::Activity, 1),
            ("Focus Mode", "Deep Work", IconKind::ShieldCheck, 2),
            ("AirDrop", "Contacts", IconKind::Send, 3),
        ];

        let body = ui!(arena, t =>
            Column(
                w_full,
                min_h: 260.0,
                clip,
                rounded: t.radius.lg,
                border: (1.0, t.colors.border),
                children: [
                    dusk_wallpaper(arena, preview_w.max(600.0), 340.0, light),
                    Column(
                        w_full,
                        gap: 12.0,
                        p: 20.0,
                        z_index: 10,
                        children: [
                            Row(
                                wrap,
                                w_full,
                                gap: 10.0,
                                children: [
                                    for &(name, sub, icon, bit) in &TILES {
                                        let on = is_on(arena, 58, bit);
                                        let on_t = arena.animate_spring(
                                            0xA58_0000 + bit as u64,
                                            if on { 1.0 } else { 0.0 },
                                        );
                                        Row(
                                            grow: 1.0,
                                            basis: 0.0,
                                            min_w: 140.0,
                                            items_center,
                                            gap: 10.0,
                                            p: 14.0,
                                            rounded: 20.0,
                                            liquid_glass: glass,
                                            scale: 0.985 + 0.015 * on_t,
                                            cursor: CursorStyle::Pointer,
                                            on_click: act_toggle(58, bit),
                                            children: [
                                                Row(
                                                    w: 34.0,
                                                    h: 34.0,
                                                    shrink_0,
                                                    items_center,
                                                    justify_center,
                                                    rounded: t.radius.full,
                                                    bg: fg
                                                        .with_alpha(0.14)
                                                        .lerp(t.colors.accent, on_t),
                                                    child: Icon(
                                                        icon,
                                                        size: 15.0,
                                                        color: fg.lerp(Rgba::hex(0xFFFFFF), on_t),
                                                    ),
                                                ),
                                                Column(
                                                    gap: 2.0,
                                                    children: [
                                                        Text(
                                                            name,
                                                            color: fg,
                                                            size: 12.5,
                                                            weight: SemiBold,
                                                        ),
                                                        Text(
                                                            if on { sub } else { "Off" },
                                                            color: fg_sub,
                                                            size: 10.5,
                                                        ),
                                                    ],
                                                ),
                                            ],
                                        )
                                    }
                                ],
                            ),
                            Row(
                                w_full,
                                items_center,
                                justify_between,
                                gap: 12.0,
                                p: 16.0,
                                rounded: 22.0,
                                liquid_glass: glass,
                                children: [
                                    Column(
                                        gap: 3.0,
                                        children: [
                                            Text(
                                                "Midnight Shaders (120Hz Mix)",
                                                color: fg,
                                                size: 13.5,
                                                weight: SemiBold,
                                            ),
                                            Text(
                                                "Spatial Audio · Multi-Pass Refraction Active",
                                                color: fg_sub,
                                                size: 11.0,
                                            ),
                                        ],
                                    ),
                                    Row(
                                        gap: 6.0,
                                        children: [
                                            sc_pill(arena, t, "Dusk", !light, act_tab(58, 0)),
                                            sc_pill(arena, t, "Dawn", light, act_tab(58, 1)),
                                        ],
                                    ),
                                ],
                            ),
                        ],
                    ),
                ],
            )
        );

        self.sc_wrap(
            arena,
            58,
            "glass-control-center",
            "Liquid Glass Control Center",
            order,
            preview_w,
            max_w,
            body,
        )
    }
}
