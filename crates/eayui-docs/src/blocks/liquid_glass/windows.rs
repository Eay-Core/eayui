//! App-window bodies for `glass-01` (Finder, Messages, Music, Calendar,
//! Notes, Photos, Settings, Trash).

use super::widgets::{
    BLUETOOTH, BRIGHT, CLEAR, FOCUS, SOFT, VOLUME, WHITE, WIFI, album_art, icon, label, month_grid,
    transport,
};
use eayui_components::{ControlSize, IconKind, Slider, Switch};
use eayui_core::{
    EayTheme, FontWeight, Gradient, NodeId, Rgba, UiArena, auto_drag_action, auto_toggle_action,
    div, text,
};

fn row_text(arena: &mut UiArena, theme: &EayTheme, kind: IconKind, s: &str, sub: &str) -> NodeId {
    let g = icon(arena, theme, kind, 16.0);
    let t = text(arena, s, WHITE, 13.0);
    let d = text(arena, sub, SOFT, 12.0);
    let l = div()
        .row()
        .items_center()
        .gap(10.0)
        .children([g, t])
        .build(arena);
    div()
        .row()
        .w_full()
        .py(7.0)
        .px(10.0)
        .rounded(8.0)
        .justify_between()
        .hover_bg(WHITE.with_alpha(0.07))
        .children([l, d])
        .build(arena)
}

fn bubble(arena: &mut UiArena, s: &str, mine: bool) -> NodeId {
    let t = text(arena, s, WHITE, 13.0);
    let b = div()
        .max_w(260.0)
        .px(12.0)
        .py(8.0)
        .rounded(16.0)
        .bg(if mine {
            Rgba::hex(0x0A84FF)
        } else {
            WHITE.with_alpha(0.16)
        })
        .child(t)
        .build(arena);
    let row = div().row().w_full();
    if mine {
        row.justify_end()
    } else {
        row.justify_start()
    }
    .child(b)
    .build(arena)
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
    let g = icon(arena, theme, kind, 16.0);
    let t = label(arena, name, 13.0, FontWeight::Medium);
    let l = div()
        .row()
        .items_center()
        .gap(10.0)
        .children([g, t])
        .build(arena);
    let sw = Switch::new("", on)
        .size(ControlSize::Sm)
        .on_click(eayui_core::Action::from_id(auto_toggle_action(key)))
        .build(arena, theme);
    div()
        .row()
        .w_full()
        .p(12.0)
        .rounded(16.0)
        .items_center()
        .justify_between()
        .liquid_glass(CLEAR)
        .children([l, sw])
        .build(arena)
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
    let head = div()
        .row()
        .items_center()
        .gap(8.0)
        .children([
            icon(arena, theme, kind, 14.0),
            label(arena, name, 12.5, FontWeight::Medium),
        ])
        .build(arena);
    let s = Slider::new(v, 0.0, 1.0)
        .width(w - 24.0)
        .show_value(false)
        .on_change(eayui_core::Action::from_id(auto_drag_action(key)))
        .build(arena, theme);
    div()
        .col()
        .w_full()
        .p(12.0)
        .gap(8.0)
        .rounded(16.0)
        .liquid_glass(CLEAR)
        .children([head, s])
        .build(arena)
}

/// Body of app window `app`.
pub(super) fn window_body(arena: &mut UiArena, theme: &EayTheme, app: usize, w: f32) -> NodeId {
    let col = |arena: &mut UiArena, kids: Vec<NodeId>| {
        div().col().w_full().gap(6.0).children(kids).build(arena)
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
            .map(|s| text(arena, s, WHITE.with_alpha(0.9), 13.0));
            col(arena, kids.to_vec())
        }
        5 => {
            let tiles: Vec<NodeId> = [0x8C6A4F, 0x3E4A61, 0xB98B73, 0x5B4B6B, 0x2F3B3A, 0xA27C5B]
                .iter()
                .map(|&hex| {
                    let s = (w - 32.0 - 16.0) / 3.0;
                    div()
                        .w(s)
                        .h(s)
                        .rounded(10.0)
                        .bg_gradient(Gradient::linear_stops(
                            160.0,
                            &[Rgba::hex(hex), Rgba::hex(hex).with_alpha(0.55)],
                        ))
                        .build(arena)
                })
                .collect();
            div()
                .row()
                .wrap()
                .w_full()
                .gap(8.0)
                .children(tiles)
                .build(arena)
        }
        6 => {
            let kids = vec![
                control_row(arena, theme, IconKind::Wifi, "Wi-Fi", WIFI, true),
                control_row(
                    arena,
                    theme,
                    IconKind::Bluetooth,
                    "Bluetooth",
                    BLUETOOTH,
                    false,
                ),
                control_row(arena, theme, IconKind::Moon, "Focus", FOCUS, false),
                slider_row(
                    arena,
                    theme,
                    IconKind::Sun,
                    "Display",
                    BRIGHT,
                    1.0,
                    w - 32.0,
                ),
                slider_row(
                    arena,
                    theme,
                    IconKind::Volume2,
                    "Sound",
                    VOLUME,
                    0.6,
                    w - 32.0,
                ),
            ];
            div().col().w_full().gap(8.0).children(kids).build(arena)
        }
        _ => {
            let t = text(arena, "Trash is empty.", SOFT, 13.0);
            div()
                .row()
                .w_full()
                .py(24.0)
                .justify_center()
                .child(t)
                .build(arena)
        }
    }
}
