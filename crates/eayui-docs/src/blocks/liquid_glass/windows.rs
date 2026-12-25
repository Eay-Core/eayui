//! App-window bodies for `glass-01` (Finder, Messages, Music, Calendar,
//! Notes, Photos, Settings, Trash).

use super::widgets::{
    BLUETOOTH, BRIGHT, CLEAR, FOCUS, SOFT, VOLUME, WHITE, WIFI, album_art, month_grid, transport,
};
use eayui_components::{ControlSize, Icon, IconKind, Slider, Switch, ui};
use eayui_core::{EayTheme, Gradient, NodeId, Rgba, UiArena, auto_drag_action, auto_toggle_action};

fn row_text(arena: &mut UiArena, theme: &EayTheme, kind: IconKind, s: &str, sub: &str) -> NodeId {
    ui!(arena, theme =>
        Row(
            w_full,
            py: 7.0,
            px: 10.0,
            rounded: 8.0,
            justify_between,
            hover_bg: WHITE.with_alpha(0.07),
            children: [
                Row(
                    items_center,
                    gap: 10.0,
                    children: [
                        Icon(kind, size: 16.0, color: WHITE),
                        Text(s, color: WHITE, size: 13.0),
                    ],
                ),
                Text(sub, color: SOFT, size: 12.0),
            ],
        )
    )
}

fn bubble(arena: &mut UiArena, s: &str, mine: bool) -> NodeId {
    ui!(arena =>
        Row(
            w_full,
            if mine { justify_end } else { justify_start },
            child: Container(
                max_w: 260.0,
                px: 12.0,
                py: 8.0,
                rounded: 16.0,
                bg: if mine { Rgba::hex(0x0A84FF) } else { WHITE.with_alpha(0.16) },
                child: Text(s, color: WHITE, size: 13.0),
            ),
        )
    )
}

fn control_row(
    arena: &mut UiArena,
    theme: &EayTheme,
    kind: IconKind,
    name: &str,
    key: u64,
    init: bool,
) -> NodeId {
    let on = arena.auto_bool(key, init);
    ui!(arena, theme =>
        Row(
            w_full,
            p: 12.0,
            rounded: 16.0,
            items_center,
            justify_between,
            liquid_glass: CLEAR,
            children: [
                Row(
                    items_center,
                    gap: 10.0,
                    children: [
                        Icon(kind, size: 16.0, color: WHITE),
                        Text(name, color: WHITE, size: 13.0, weight: Medium),
                    ],
                ),
                Switch(
                    "",
                    on,
                    size: ControlSize::Sm,
                    on_click: eayui_core::Action::from_id(auto_toggle_action(key)),
                ),
            ],
        )
    )
}

fn slider_row(
    arena: &mut UiArena,
    theme: &EayTheme,
    kind: IconKind,
    name: &str,
    key: u64,
    init: f32,
    w: f32,
) -> NodeId {
    let v = arena.auto_ratio(key, init);
    ui!(arena, theme =>
        Column(
            w_full,
            p: 12.0,
            gap: 8.0,
            rounded: 16.0,
            liquid_glass: CLEAR,
            children: [
                Row(
                    items_center,
                    gap: 8.0,
                    children: [
                        Icon(kind, size: 14.0, color: WHITE),
                        Text(name, color: WHITE, size: 12.5, weight: Medium),
                    ],
                ),
                Slider(
                    v,
                    0.0,
                    1.0,
                    width: w - 24.0,
                    show_value: false,
                    on_change: eayui_core::Action::from_id(auto_drag_action(key)),
                ),
            ],
        )
    )
}

/// Body of app window `app`.
pub(super) fn window_body(arena: &mut UiArena, theme: &EayTheme, app: usize, w: f32) -> NodeId {
    let col = |arena: &mut UiArena, kids: Vec<NodeId>| {
        ui!(arena, theme =>
            Column(w_full, gap: 6.0, children: [..kids])
        )
    };
    match app {
        0 => {
            let rows = [
                ("Projects", "12 items"),
                ("eayui", "Today 09:12"),
                ("Wallpapers", "48 items"),
                ("Invoices", "Yesterday"),
            ]
            .map(|(n, d)| row_text(arena, theme, IconKind::Folder, n, d));
            col(arena, rows.to_vec())
        }
        1 => {
            let kids = vec![
                bubble(
                    arena,
                    "Did you see the new dock? It bends the hills behind it.",
                    false,
                ),
                bubble(arena, "Pure Rust + wgpu. No webview, no CSS.", true),
                bubble(arena, "Ship it. Glass looks unreal.", false),
            ];
            col(arena, kids)
        }
        2 => {
            let art = album_art(arena, theme, w - 32.0);
            let tr = transport(arena, theme, w - 32.0);
            col(arena, vec![art, tr])
        }
        3 => {
            let grid = month_grid(arena, (w - 32.0) / 7.0, 13.0);
            let ev = row_text(arena, theme, IconKind::Star, "Release v0.18", "Today 16:00");
            col(arena, vec![grid, ev])
        }
        4 => {
            let kids = [
                "Glass ideas",
                "- Dock magnifies one icon at a time",
                "- Widgets refract the ridges",
                "- Settings dims the wallpaper",
            ]
            .map(|s| ui!(arena, theme => Text(s, color: WHITE.with_alpha(0.9), size: 13.0)));
            col(arena, kids.to_vec())
        }
        5 => ui!(arena, theme =>
            Row(
                wrap,
                w_full,
                gap: 8.0,
                children: [
                    for &hex in [0x8C6A4F, 0x3E4A61, 0xB98B73, 0x5B4B6B, 0x2F3B3A, 0xA27C5B].iter() {
                        let s = (w - 32.0 - 16.0) / 3.0;
                        Container(
                            w: s,
                            h: s,
                            rounded: 10.0,
                            bg_gradient: Gradient::linear_stops(
                                160.0,
                                &[Rgba::hex(hex), Rgba::hex(hex).with_alpha(0.55)],
                            ),
                        )
                    }
                ],
            )
        ),
        6 => ui!(arena, theme =>
            Column(
                w_full,
                gap: 8.0,
                children: [
                    control_row(arena, theme, IconKind::Wifi, "Wi-Fi", WIFI, true),
                    control_row(arena, theme, IconKind::Bluetooth, "Bluetooth", BLUETOOTH, false),
                    control_row(arena, theme, IconKind::Moon, "Focus", FOCUS, false),
                    slider_row(arena, theme, IconKind::Sun, "Display", BRIGHT, 1.0, w - 32.0),
                    slider_row(arena, theme, IconKind::Volume2, "Sound", VOLUME, 0.6, w - 32.0),
                ],
            )
        ),
        _ => ui!(arena, theme =>
            Row(
                w_full,
                py: 24.0,
                justify_center,
                child: Text("Trash is empty.", color: SOFT, size: 13.0),
            )
        ),
    }
}
