//! `glass-01`: an interactive liquid-glass desktop. Widgets, app windows,
//! notification and a magnifying glass dock sit over a calm dusk wallpaper;
//! dock apps open windows, Settings dims the wallpaper and toggles Focus.

use super::tuning::{Tune, tuning_bar};
use super::widgets::{
    APP_MESSAGES, APP_MUSIC, APP_SETTINGS, BRIGHT, FAINT, FOCUS, GLASS, NOTIF_HIDDEN, OPEN,
    PLAYING, SEEN, SOFT, THICK, WHITE, WIFI, calendar_widget, clock_widget, icon, label,
    music_widget, open_action, reminders_widget, weather_widget,
};
use super::windows::window_body;
use crate::DocsApp;
use crate::blocks::explorer::BlockMeta;
use eayui_components::{DockItem, IconDock, IconKind};
use eayui_core::{
    CursorStyle, EayTheme, FontWeight, Gradient, NodeId, Rgba, UiArena, auto_set_action,
    auto_toggle_action, div, text,
};

/// Dock apps: `(icon, name, tile colour)`; `OPEN` holds index + 1.
const APPS: [(IconKind, &str, u32); 8] = [
    (IconKind::Folder, "Finder", 0x3B82F6),
    (IconKind::MessageCircle, "Messages", 0x34C759),
    (IconKind::Music, "Music", 0xFF375F),
    (IconKind::Calendar, "Calendar", 0xE5484D),
    (IconKind::FileText, "Notes", 0xE0A82E),
    (IconKind::Image, "Photos", 0xA06CD5),
    (IconKind::Settings, "Settings", 0x6B7280),
    (IconKind::Trash2, "Trash", 0x4B5563),
];

/// Calm landscape wallpaper: a dusk sky with stars, or a pale dawn when
/// `light`. A warm low sun and layered ridges give glass soft edges and
/// colour to bend, without looking like a rainbow.
pub(crate) fn dusk_wallpaper(arena: &mut UiArena, w: f32, h: f32, light: bool) -> NodeId {
    let (sky, sun, ridges): ([u32; 4], [u32; 2], [u32; 5]) = if light {
        (
            [0xDCE6F2, 0xE8DCEA, 0xF5DCCB, 0xF0C4A2],
            [0xFFF3DC, 0xF7C995],
            [0xBDB8CE, 0xA9A5BE, 0x9692AE, 0x83809C, 0x726F8A],
        )
    } else {
        (
            [0x0E1424, 0x2A2E4A, 0x6E5470, 0xC98B6B],
            [0xF6C37A, 0xD98A5B],
            [0x3A3550, 0x2C2A3F, 0x24233A, 0x1A1A2C, 0x14141F],
        )
    };
    let sun = div()
        .absolute()
        .inset(Some(h * 0.30), None, None, Some(w * 0.58))
        .w(420.0)
        .h(420.0)
        .bg_gradient(Gradient::radial_stops(
            [0.5, 0.5],
            0.5,
            &[
                Rgba::hex(sun[0]).with_alpha(0.75),
                Rgba::hex(sun[1]).with_alpha(0.25),
                Rgba::hex(sun[1]).with_alpha(0.0),
            ],
        ))
        .build(arena);
    let mut kids = vec![sun];
    // Rolling dunes: huge circles whose tops read as soft horizon arcs.
    // (top as fraction of h, centre x as fraction of w, diameter in widths)
    let layout = [
        (0.50, 0.15, 1.9),
        (0.56, 0.85, 2.1),
        (0.63, 0.35, 2.4),
        (0.71, 0.80, 2.6),
        (0.80, 0.30, 3.0),
    ];
    let haze = Rgba::hex(sky[3]);
    for (i, ((top, cx, size), col)) in layout.into_iter().zip(ridges).enumerate() {
        let d = w * size;
        let col = Rgba::hex(col);
        // Far dunes pick up more horizon haze on their crest.
        let crest = haze.lerp(col, 0.55 + 0.09 * i as f32);
        kids.push(
            div()
                .absolute()
                .inset(Some(h * top), None, None, Some(w * cx - d / 2.0))
                .w(d)
                .h(d)
                .rounded(d / 2.0)
                .bg_gradient(Gradient::linear_stops(180.0, &[crest, col, col]))
                .build(arena),
        );
    }
    div()
        .absolute()
        .inset_all(0.0)
        .clip()
        .bg_gradient(Gradient::linear_stops(180.0, &sky.map(Rgba::hex)))
        .children(kids)
        .build(arena)
}

fn menu_bar(arena: &mut UiArena, theme: &EayTheme, compact: bool) -> NodeId {
    let wifi = arena.auto_bool(WIFI, true);
    let focus = arena.auto_bool(FOCUS, false);
    let mut left = vec![
        icon(arena, theme, IconKind::Sparkles, 14.0),
        label(arena, "eayui", 13.0, FontWeight::Bold),
    ];
    if !compact {
        for m in ["File", "Edit", "View", "Go", "Window", "Help"] {
            left.push(text(arena, m, WHITE.with_alpha(0.85), 12.5));
        }
    }
    let left = div()
        .row()
        .items_center()
        .gap(16.0)
        .children(left)
        .build(arena);
    let mut right = Vec::new();
    let focus_t = arena.animate_spring(0x6C51_B003, if focus { 1.0 } else { 0.0 });
    if focus_t > 0.02 {
        right.push(
            div()
                .row()
                .items_center()
                .gap(4.0)
                .px(8.0)
                .py(2.0)
                .rounded(9.0)
                .bg(WHITE.with_alpha(0.16 * focus_t))
                .opacity(focus_t.clamp(0.0, 1.0))
                .scale(0.86 + 0.14 * focus_t)
                .children([
                    icon(arena, theme, IconKind::Moon, 11.0),
                    text(arena, "Focus", WHITE, 11.5),
                ])
                .build(arena),
        );
    }
    let wifi_icon = eayui_components::Icon::new(IconKind::Wifi)
        .size(14.0)
        .color(if wifi { WHITE } else { FAINT })
        .build(arena, theme);
    right.extend([
        wifi_icon,
        icon(arena, theme, IconKind::BatteryFull, 16.0),
        label(arena, "Thu 17 Dec  9:41", 12.5, FontWeight::Medium),
    ]);
    let right = div()
        .row()
        .items_center()
        .gap(12.0)
        .children(right)
        .build(arena);
    div()
        .row()
        .w_full()
        .h(30.0)
        .px(16.0)
        .items_center()
        .justify_between()
        .liquid_glass(THICK)
        .children([left, right])
        .build(arena)
}

/// The open app window (spring-scaled in), or `None` when nothing is open.
fn app_window(arena: &mut UiArena, theme: &EayTheme, w: f32) -> Option<NodeId> {
    let open = arena.auto_int(OPEN, 0, 0, APPS.len() as i64) as usize;
    if open == APP_MESSAGES as usize + 1 {
        arena.set_auto_f32(SEEN, 1.0);
    }
    for i in 0..APPS.len() {
        let target = if open == i + 1 { 1.0 } else { 0.0 };
        let _ = arena.animate_spring(0x6C51_A000 + i as u64, target);
    }
    let app = open.checked_sub(1)?;
    let p = arena.animate_spring(0x6C51_A000 + app as u64, 1.0);
    let close = auto_set_action(OPEN, 0);
    let dot = |arena: &mut UiArena, hex: u32, act: Option<u64>| {
        let d = div().w(12.0).h(12.0).rounded(6.0).bg(Rgba::hex(hex));
        match act {
            Some(a) => d
                .cursor(CursorStyle::Pointer)
                .on_click(eayui_core::Action::from_id(a)),
            None => d,
        }
        .build(arena)
    };
    let lights = [
        dot(arena, 0xFF5F57, Some(close)),
        dot(arena, 0xFEBC2E, Some(close)),
        dot(arena, 0x28C840, None),
    ];
    let lights = div().row().gap(8.0).children(lights).build(arena);
    let title = label(arena, APPS[app].1, 13.0, FontWeight::SemiBold);
    let spacer = div().w(52.0).build(arena);
    let bar = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .children([lights, title, spacer])
        .build(arena);
    let body = window_body(arena, theme, app, w);
    Some(
        div()
            .col()
            .w(w)
            .p(16.0)
            .gap(14.0)
            .rounded(28.0)
            .scale(0.92 + 0.08 * p)
            .opacity(p.clamp(0.0, 1.0))
            .liquid_glass(GLASS)
            .children([bar, body])
            .build(arena),
    )
}

fn notification(arena: &mut UiArena, theme: &EayTheme) -> Option<NodeId> {
    let visible = !arena.auto_bool(NOTIF_HIDDEN, false) && arena.auto_f32(SEEN, 0.0) <= 0.5;
    let p = arena.animate_spring(0x6C51_B001, if visible { 1.0 } else { 0.0 });
    if p <= 0.02 {
        return None;
    }
    let open = open_action(arena, APP_MESSAGES);
    let badge = div()
        .w(36.0)
        .h(36.0)
        .shrink_0()
        .rounded(10.0)
        .bg(Rgba::hex(0x34C759))
        .row()
        .items_center()
        .justify_center()
        .child(icon(arena, theme, IconKind::MessageCircle, 18.0))
        .build(arena);
    let who = label(arena, "Ayu", 13.0, FontWeight::SemiBold);
    let msg = text(arena, "Did you see the new dock?", SOFT, 12.5);
    let body = div()
        .col()
        .grow(1.0)
        .gap(2.0)
        .cursor(CursorStyle::Pointer)
        .on_click(eayui_core::Action::from_id(open))
        .children([who, msg])
        .build(arena);
    let dismiss = div()
        .w(22.0)
        .h(22.0)
        .rounded(11.0)
        .row()
        .items_center()
        .justify_center()
        .bg(WHITE.with_alpha(0.12))
        .cursor(CursorStyle::Pointer)
        .on_click(eayui_core::Action::from_id(auto_toggle_action(
            NOTIF_HIDDEN,
        )))
        .child(
            eayui_components::Icon::new(IconKind::Minus)
                .size(12.0)
                .color(WHITE)
                .build(arena, theme),
        )
        .build(arena);
    Some(
        div()
            .row()
            .w(300.0)
            .p(12.0)
            .gap(12.0)
            .items_center()
            .rounded(22.0)
            .opacity(p.clamp(0.0, 1.0))
            .translate((1.0 - p) * 28.0, 0.0)
            .scale(0.95 + 0.05 * p)
            .liquid_glass(GLASS)
            .children([badge, body, dismiss])
            .build(arena),
    )
}

fn dock(arena: &mut UiArena, theme: &EayTheme, compact: bool) -> NodeId {
    let open = arena.auto_int(OPEN, 0, 0, APPS.len() as i64) as usize;
    let unread = if arena.auto_f32(SEEN, 0.0) > 0.5 {
        0
    } else {
        3
    };
    let mut items = Vec::new();
    for (i, &(kind, name, hex)) in APPS.iter().enumerate() {
        if compact && matches!(i, 0 | 4 | 5) {
            continue;
        }
        let mut it = DockItem::new(
            kind,
            name,
            eayui_core::Action::from_id(open_action(arena, i as u16)),
        )
        .color(Rgba::hex(hex))
        .active(open == i + 1 || (i == APP_MUSIC as usize && arena.auto_bool(PLAYING, false)));
        if i == APP_MESSAGES as usize {
            it = it.badge(unread);
        }
        if i == APP_SETTINGS as usize || i == APPS.len() - 1 {
            it = it.divider();
        }
        items.push(it);
    }
    let (base, max) = if compact { (38.0, 54.0) } else { (48.0, 76.0) };
    IconDock::new(0x06C5_1D0C, items)
        .sizes(base, max)
        .glass(GLASS)
        .build(arena, theme)
}

impl DocsApp {
    /// Renders `glass-01`: an interactive liquid-glass desktop.
    pub(crate) fn render_block_glass_01(
        &self,
        arena: &mut UiArena,
        max_w: f32,
        stagger_order: usize,
    ) -> NodeId {
        const INDEX: usize = 19;
        let t = &self.theme;
        let preview_w = self.block_preview_width(arena, INDEX, max_w);
        let h = 700.0;

        let tune = Tune::read(arena);
        let scene = arena.with_viewport_width(preview_w, |arena| {
            let first = arena.nodes.len();
            let compact = arena.is_compact();
            let bar = menu_bar(arena, t, compact);
            let s = 160.0;
            let pair = |arena: &mut UiArena, a: NodeId, b: NodeId| {
                div().row().gap(14.0).children([a, b]).build(arena)
            };
            let clock = clock_widget(arena, t, s);
            let weather = weather_widget(arena, t, s);
            let r1 = pair(arena, clock, weather);
            let music = music_widget(arena, t, s * 2.0 + 14.0, s);
            let cal = calendar_widget(arena, s);
            let rem = reminders_widget(arena, t, s);
            let r3 = pair(arena, cal, rem);
            let widgets = div().col().gap(14.0).children([r1, music, r3]).build(arena);
            let win_w = if compact {
                (preview_w - 48.0).min(360.0)
            } else {
                360.0
            };
            let mut stage = vec![widgets];
            let mut right = Vec::new();
            right.extend(notification(arena, t));
            right.extend(app_window(arena, t, win_w));
            if !right.is_empty() {
                stage.push(
                    div()
                        .col()
                        .grow(1.0)
                        .items_end()
                        .gap(14.0)
                        .children(right)
                        .build(arena),
                );
            }
            let body = div()
                .row()
                .wrap()
                .w_full()
                .px(20.0)
                .gap(20.0)
                .items_start()
                .justify_between()
                .children(stage)
                .build(arena);
            let content = div()
                .col()
                .w_full()
                .gap(20.0)
                .children([bar, body])
                .build(arena);
            let dock = dock(arena, t, compact);
            let dock = div()
                .absolute()
                .inset(None, Some(0.0), Some(8.0), Some(0.0))
                .row()
                .justify_center()
                .child(dock)
                .build(arena);
            let wall = dusk_wallpaper(arena, preview_w, h, false);
            let dim_target = (1.0 - arena.auto_ratio(BRIGHT, 1.0)) * 0.65
                + if arena.auto_bool(FOCUS, false) {
                    0.25
                } else {
                    0.0
                };
            let dim = arena
                .animate_spring(0x6C51_B002, dim_target)
                .clamp(0.0, 0.85);
            let shade = div()
                .absolute()
                .inset_all(0.0)
                .bg(Rgba::rgba8(0, 0, 0, (dim * 255.0) as u8))
                .build(arena);
            let scene = div()
                .w_full()
                .h(h)
                .rounded(16.0)
                .clip()
                .children([wall, shade, content, dock])
                .build(arena);
            tune.apply(arena, first..arena.nodes.len(), true);
            scene
        });
        let bar = tuning_bar(arena, t, tune);
        let preview = div()
            .col()
            .w_full()
            .gap(12.0)
            .children([bar, scene])
            .build(arena);

        self.block_frame(
            arena,
            BlockMeta {
                index: INDEX,
                slug: "glass-01",
                title: "Liquid Glass Desktop",
                description: "An interactive liquid-glass desktop. The dock magnifies icon by icon and opens app windows. Play music, flip the weather city, tick reminders, read the notification, and use Settings to toggle Wi-Fi or Focus and dim the wallpaper.",
                code: "",
            },
            stagger_order,
            preview_w,
            max_w,
            preview,
        )
    }
}
