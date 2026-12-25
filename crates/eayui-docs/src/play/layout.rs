//! Playgrounds for layout, lists and containers.

use super::{Knobs, play};
use crate::Msg;
use crate::catalog::ComponentId as Id;
use eayui_components::*;
use eayui_core::{
    BorderRadius, BorderSides, BoxDecoration, BoxShadow, Canvas, DecoratedBox, EdgeInsets,
    Gradient, NodeId, Rgba, ScrollId, div, text_medium,
};

/// Scroll place of the lists here. Only one playground is on screen at a time.
const SCROLL: ScrollId = 0x504C_0002;

pub(super) fn draw(k: &mut Knobs, id: Id) -> Option<NodeId> {
    Some(match id {
        Id::Accordion => {
            let first = k.flag("first", true);
            let second = k.flag("second", false);
            let one = k.words("Yes. Your data stays yours and you can export it.");
            let two = k.words("Two days, at most.");
            k.note("one, two: any nodes");
            play!(
                k,
                Accordion::new([
                    AccordionItem::new("Can I leave at any time?", first, k.toggle("first"))
                        .body(one),
                    AccordionItem::new("How fast is support?", second, k.toggle("second"))
                        .body(two),
                ])
            )
        }
        Id::Collapsible => {
            let title = k.text("title", "Release notes");
            let open = k.flag("open", true);
            let body = k.words("Faster start and a new icon set.");
            k.note("body: any node");
            play!(
                k,
                Collapsible::new(title, open, k.toggle("open")).body(body)
            )
        }
        Id::ExpansionTile => {
            let title = k.text("title", "Shipping");
            let expanded = k.flag("expanded", true);
            let tone = k.pick("tone", &super::data::TONES);
            let body = k.words("Leaves our warehouse on Monday.");
            k.note("body: any node");
            play!(k, ExpansionTile::new(1, title, expanded, k.toggle("expanded"), body)
                    .badge("2", tone);
                subtitle: text("Two parcels"),
                leading_icon: pick(&[IconKind::Package, IconKind::Truck, IconKind::MapPin]),
                width: num(380.0, 260.0, 520.0),
                bordered: flag(true))
        }
        Id::Separator => {
            let vertical = k.flag("vertical", false);
            if vertical {
                play!(k, Separator::vertical();
                    length: num(120.0, 20.0, 240.0),
                    thickness: num(1.0, 1.0, 8.0),
                    margin: num(8.0, 0.0, 40.0))
            } else {
                play!(k, Separator::horizontal();
                    length: num(320.0, 40.0, 480.0),
                    thickness: num(1.0, 1.0, 8.0),
                    margin: num(8.0, 0.0, 40.0))
            }
        }
        Id::AspectRatio => {
            let width = k.num("width", 340.0, 120.0, 480.0);
            let ratio = k.named(
                "ratio",
                &[
                    ("16:9", "16.0 / 9.0", 16.0 / 9.0),
                    ("4:3", "4.0 / 3.0", 4.0 / 3.0),
                    ("1:1", "1.0", 1.0),
                    ("3:4", "3.0 / 4.0", 0.75),
                ],
            );
            let child = k.words("Any content");
            k.note("child: any node");
            play!(k, AspectRatio::new(width, ratio, child);
                radius: num(12.0, 0.0, 40.0),
                bg: named(&[
                    ("Elevated", "theme.colors.elevated", k.theme.colors.elevated),
                    ("Accent", "theme.colors.accent_subtle", k.theme.colors.accent_subtle),
                ]),
                bordered: flag(true))
        }
        Id::ListView => {
            let count = k.int("count", 5, 1, 12);
            let rows = tiles(k, count, 320.0, |_| 40.0);
            play!(k, ListView::new(rows).scroll_id(SCROLL);
                axis: pick(&[ListAxis::Vertical, ListAxis::Horizontal]),
                gap: num(8.0, 0.0, 32.0),
                padding: num(12.0, 0.0, 40.0),
                width: num(360.0, 220.0, 520.0),
                height: num(260.0, 120.0, 420.0),
                reverse: flag(false),
                with_separators: flag(false),
                bordered: flag(true))
        }
        Id::GridView => {
            let count = k.int("count", 9, 1, 20);
            let columns = k.int("columns", 3, 1, 6);
            let tiles = tiles(k, count, 0.0, |_| 64.0);
            play!(k, GridView::count(columns, tiles).scroll_id(SCROLL);
                main_axis_spacing: num(10.0, 0.0, 32.0),
                cross_axis_spacing: num(10.0, 0.0, 32.0),
                padding: num(12.0, 0.0, 40.0),
                width: num(420.0, 220.0, 560.0),
                height: num(270.0, 120.0, 420.0),
                bordered: flag(true))
        }
        Id::MasonryGrid => {
            let count = k.int("count", 9, 1, 18);
            let columns = k.int("columns", 3, 1, 5);
            let height = |i: usize| 50.0 + (i * 37 % 80) as f32;
            let tiles = tiles(k, count, 0.0, height);
            let items = tiles
                .into_iter()
                .enumerate()
                .map(|(i, node)| MasonryItem::new(node, height(i)));
            k.note("items: MasonryItem::new(node, estimated_height), ..");
            play!(k, MasonryGrid::new(columns, items).scroll_id(SCROLL);
                spacing: num(10.0, 0.0, 32.0),
                padding: num(12.0, 0.0, 40.0),
                width: num(420.0, 220.0, 560.0),
                height: num(300.0, 160.0, 440.0),
                bordered: flag(true))
        }
        Id::LayoutGrid => {
            let count = k.int("count", 6, 1, 12);
            let columns = k.int("columns", 3, 1, 6);
            let tiles = tiles(k, count, 0.0, |_| 64.0);
            play!(k, LayoutGrid::new(columns, tiles); gap: num(12.0, 0.0, 40.0))
        }
        Id::BentoGrid => {
            let wide = k.int("wide", 2, 1, 3);
            let height = k.num("height", 110.0, 60.0, 200.0);
            let tiles = tiles(k, 5, 0.0, |_| height);
            k.note("tiles: five nodes");
            play!(k, BentoGrid::new(3)
                    .item(BentoItem::new(tiles[0]).span(wide).height(height))
                    .item(BentoItem::new(tiles[1]).height(height))
                    .item(BentoItem::new(tiles[2]).height(height))
                    .item(BentoItem::new(tiles[3]).span(wide).height(height));
                gap: num(12.0, 0.0, 40.0))
        }
        Id::Wrap => {
            let labels = [
                "Rust", "Metal", "Vulkan", "WebGPU", "Android", "iOS", "Linux",
            ];
            let count: usize = k.int("count", 7, 1, 7);
            let chips = labels[..count]
                .iter()
                .map(|label| Badge::new(*label).build(k.arena, k.theme))
                .collect::<Vec<_>>();
            k.given(
                "chips",
                "labels[..count].iter().map(|label| Badge::new(*label).build(arena, theme))",
            );
            play!(k, Wrap::new(chips);
            spacing: num(8.0, 0.0, 32.0),
            width: num(260.0, 120.0, 480.0),
            padding: num(8.0, 0.0, 32.0),
            alignment: pick(&[
                WrapAlignment::Start,
                WrapAlignment::Center,
                WrapAlignment::End,
                WrapAlignment::SpaceBetween,
            ]))
        }
        Id::Stack => {
            let place = k.pick(
                "place",
                &[
                    StackAlignment::TopRight,
                    StackAlignment::TopLeft,
                    StackAlignment::BottomLeft,
                    StackAlignment::BottomRight,
                    StackAlignment::Center,
                ],
            );
            let inset = k.num("inset", 10.0, 0.0, 40.0);
            let base = tiles(k, 1, 320.0, |_| 180.0)[0];
            let badge = Badge::new("Live")
                .tone(BadgeTone::Danger)
                .build(k.arena, k.theme);
            k.note("base, badge: any nodes");
            play!(k, Stack::new(base).layer(Positioned::align(badge, place, inset));
                width: num(320.0, 200.0, 460.0),
                height: num(180.0, 100.0, 300.0),
                rounded: num(12.0, 0.0, 60.0),
                clip: flag(true))
        }
        Id::PageView => {
            let current = k.index("current", 3);
            let pages = tiles(k, 3, 0.0, |_| 180.0);
            play!(k, PageView::new(pages, current, k.step("current", -1), k.step("current", 1))
                    .size(400.0, 200.0)
                    .on_select_page(k.choose("current"));
                axis: pick(&[PageAxis::Horizontal, PageAxis::Vertical]),
                viewport_fraction: num(1.0, 0.5, 1.0),
                show_controls: flag(true),
                show_dots: flag(true))
        }
        Id::ReorderableListView => {
            let lifted = k.flag("lifted", false);
            let rows = tiles(k, 4, 0.0, |_| 40.0);
            let items = rows.into_iter().zip(0..).map(|(node, id)| {
                ReorderableItem::new(id, node).with_step_actions(Msg::Press, Msg::Press)
            });
            k.note("items: ReorderableItem::new(id, node), ..");
            play!(k, ReorderableListView::new(items).dragging_index(lifted.then_some(1));
                gap: num(8.0, 0.0, 28.0),
                padding: num(8.0, 0.0, 32.0),
                width: num(360.0, 220.0, 520.0),
                show_handles: flag(true),
                show_step_buttons: flag(true),
                bordered: flag(true))
        }
        Id::SliverAppBar => {
            let title = k.text("title", "Trips");
            let rows = tiles(k, 8, 0.0, |_| 44.0);
            play!(k, SliverAppBar::new(title, SCROLL, rows);
                subtitle: text("Eight places this year"),
                mode: pick(&[
                    SliverAppBarMode::Pinned,
                    SliverAppBarMode::Floating,
                    SliverAppBarMode::Stretch,
                ]),
                expanded_height: num(140.0, 90.0, 220.0),
                collapsed_height: num(52.0, 40.0, 80.0),
                viewport_height: num(320.0, 220.0, 440.0),
                width: num(380.0, 260.0, 520.0),
                accent_banner: flag(true))
        }
        Id::Dismissible => {
            let child = tiles(k, 1, 0.0, |_| 52.0)[0];
            let tone = k.pick(
                "tone",
                &[BadgeTone::Danger, BadgeTone::Warning, BadgeTone::Info],
            );
            k.note("child: any node");
            play!(k, Dismissible::new(1, child)
                    .start_background(DismissAction::new("Archive", IconKind::Archive, BadgeTone::Success))
                    .end_background(DismissAction::new("Delete", IconKind::Trash, tone));
                offset: num(-0.4, -1.0, 1.0),
                direction: pick(&[
                    DismissDirection::Horizontal,
                    DismissDirection::StartToEnd,
                    DismissDirection::EndToStart,
                ]),
                threshold: num(0.35, 0.1, 0.9),
                width: num(380.0, 260.0, 520.0),
                height: num(56.0, 40.0, 90.0))
        }
        Id::RefreshIndicator => {
            let state = k.pick(
                "state",
                &[
                    RefreshState::Refreshing,
                    RefreshState::Pulling(0.6),
                    RefreshState::Done,
                    RefreshState::Idle,
                ],
            );
            let child = k.words("Your list goes here");
            k.note("child: the list that is pulled down");
            play!(k, RefreshIndicator::new(1, state, child);
                label: text("Checking for new mail"),
                width: num(360.0, 220.0, 520.0),
                height: num(200.0, 120.0, 320.0),
                bordered: flag(true))
        }
        Id::Resizable => {
            let ratio = k.num("ratio", 0.4, 0.15, 0.85);
            let first = k.words("Files");
            let second = k.words("Editor");
            k.note("first, second: any nodes");
            play!(k, Resizable::new(440.0, 220.0, ratio, first, second);
                direction: pick(&[ResizableDirection::Horizontal, ResizableDirection::Vertical]),
                with_handle: flag(true),
                bordered: flag(true),
                padded: flag(true),
                radius: num(12.0, 0.0, 32.0))
        }
        Id::ScrollArea => {
            let height = k.num("height", 200.0, 100.0, 360.0);
            let count = k.int("count", 12, 1, 30);
            let rows = tiles(k, count, 0.0, |_| 34.0);
            play!(k, ScrollArea::new(SCROLL, height).children(rows);
            width: num(320.0, 180.0, 520.0),
            bg: named(&[
                ("Surface", "theme.colors.surface", k.theme.colors.surface),
                ("Elevated", "theme.colors.elevated", k.theme.colors.elevated),
            ]))
        }
        Id::AppShell => app_shell(k),
        Id::DockPanel => dock_panel(k),
        Id::Toolbar => {
            let variant = k.pick(
                "variant",
                &[
                    ButtonVariant::Ghost,
                    ButtonVariant::Outline,
                    ButtonVariant::Secondary,
                ],
            );
            let labels = k.flag("labels", true);
            let icons = [
                IconKind::Bold,
                IconKind::Italic,
                IconKind::Underline,
                IconKind::Link,
            ];
            let buttons = icons.map(|icon| {
                let label = if labels {
                    format!("{icon:?}")
                } else {
                    String::new()
                };
                Button::new(label)
                    .a11y_label(format!("{icon:?}"))
                    .leading_icon(icon)
                    .size(ControlSize::Sm)
                    .variant(variant)
                    .on_click(Msg::Press)
                    .build(k.arena, k.theme)
            });
            k.given("label", if labels { "\"Bold\"" } else { "\"\"" });
            k.given(
                "bold",
                "Button::new(label).leading_icon(IconKind::Bold).size(ControlSize::Sm).variant(variant).build(arena, theme)",
            );
            k.note("buttons: bold and the others made like it");
            play!(k, Toolbar::new(buttons))
        }
        Id::PropertyInspector => {
            let on = k.flag("visible", true);
            let opacity = k.num("opacity", 0.8, 0.0, 1.0);
            let toggle = k.toggle("visible");
            let drag = k.drag("opacity");
            let visible = Switch::new("", on).on_click(toggle).build(k.arena, k.theme);
            let slider = Slider::new(opacity, 0.0, 1.0)
                .width(140.0)
                .on_change(drag)
                .build(k.arena, k.theme);
            k.given(
                "switch",
                "Switch::new(\"\", visible).on_click(Msg::Toggle).build(arena, theme)",
            );
            k.given(
                "slider",
                "Slider::new(opacity, 0.0, 1.0).on_change(Msg::Drag).build(arena, theme)",
            );
            let switch = visible;
            play!(k, PropertyInspector::new().row("Visible", switch).row("Opacity", slider);
                width: num(340.0, 240.0, 480.0))
        }
        Id::Canvas => canvas(k),
        Id::BoxDecoration => decoration(k),
        _ => return None,
    })
}

/// Plain numbered boxes to fill a layout with. A `width` of 0 fills the space.
fn tiles(k: &mut Knobs, count: usize, width: f32, height: impl Fn(usize) -> f32) -> Vec<NodeId> {
    k.note("tiles, rows, pages: your own nodes");
    if k.list.iter().any(|knob| knob.name == "count") {
        k.given("nodes", "(0..count).map(|i| row(arena, theme, i))");
    }
    let c = k.theme.colors;
    (0..count)
        .map(|i| {
            let label = text_medium(k.arena, format!("{}", i + 1), c.text, 13.0);
            let tile = div()
                .h(height(i))
                .shrink_0()
                .items_center()
                .justify_center()
                .bg(c.chart[i % 5].with_alpha(0.22))
                .rounded(k.theme.radius.md)
                .child(label);
            let tile = if width > 0.0 {
                tile.w(width)
            } else {
                tile.w_full()
            };
            tile.build(k.arena)
        })
        .collect()
}

fn app_shell(k: &mut Knobs) -> NodeId {
    let sidebar_width = k.num("sidebar_width", 130.0, 80.0, 220.0);
    let c = k.theme.colors;
    let mut pane = |label: &str, bg: Rgba| {
        let label = text_medium(k.arena, label, c.text_secondary, 13.0);
        div().p(14.0).bg(bg).child(label)
    };
    let sidebar = pane("Sidebar", c.surface).w(sidebar_width).h_full();
    let navbar = pane("Navbar", c.elevated).w_full();
    let content = pane("Content", c.canvas).w_full();
    let sidebar = sidebar.build(k.arena);
    let navbar = navbar.build(k.arena);
    let content = content.build(k.arena);
    k.given(
        "sidebar",
        "Sidebar::new(groups).width(sidebar_width).build(arena, theme)",
    );
    k.note("navbar, content: any nodes, often a Navbar and your page");
    let shell = play!(k, AppShell::new(sidebar, navbar, content);
        content_padding: num(16.0, 0.0, 48.0));
    div()
        .w(460.0)
        .h(260.0)
        .clip()
        .rounded(k.theme.radius.lg)
        .border(1.0, c.border)
        .child(shell)
        .build(k.arena)
}

fn dock_panel(k: &mut Knobs) -> NodeId {
    let left = k.flag("left", true);
    let bottom = k.flag("bottom", true);
    let files = k.words("main.rs");
    let editor = k.words("fn main() {}");
    let output = k.words("Finished in 0.4 s");
    k.note("files, editor, output: any nodes");
    play!(k, DockPanel::new("Studio", "main.rs", editor)
            .left_pane(DockPane::new("Files", left, 130.0, files, k.toggle("left")))
            .bottom_pane(DockPane::new("Output", bottom, 80.0, output, k.toggle("bottom")));
        height: num(320.0, 240.0, 460.0),
        resizable: flag(true))
}

fn canvas(k: &mut Knobs) -> NodeId {
    let sides: usize = k.int("sides", 6, 3, 12);
    let radius = k.num("radius", 80.0, 20.0, 110.0);
    let thickness = k.num("thickness", 3.0, 1.0, 12.0);
    let turn = k.num("turn", 0.0, 0.0, 6.0);
    let color = k.color("color");
    k.note("polar(center, radius, angle) gives the point on a circle");
    let polar = crate::previews::canvas_preview::polar;
    play!(k => Canvas::new(240.0, 240.0).paint(|p| {
        let corner = |i: usize| {
            let angle = turn + i as f32 * std::f32::consts::TAU / sides as f32;
            polar((120.0, 120.0), radius, angle)
        };
        for i in 0..sides {
            p.line(corner(i), corner(i + 1), thickness, color);
        }
    }))
}

fn decoration(k: &mut Knobs) -> NodeId {
    let child = k.words("Any node");
    let radius = k.num("radius", 16.0, 0.0, 60.0);
    let border = k.num("border", 1.0, 0.0, 8.0);
    let from = k.color("from");
    let to = k.named(
        "to",
        &[
            ("Info", "theme.colors.info", k.theme.colors.info),
            ("Danger", "theme.colors.danger", k.theme.colors.danger),
            ("Surface", "theme.colors.surface", k.theme.colors.surface),
        ],
    );
    let angle = k.num("angle", 135.0, 0.0, 360.0);
    let blur = k.num("blur", 24.0, 0.0, 60.0);
    let turn = k.num("turn", 0.0, -20.0, 20.0);
    let shadow = BoxShadow::new(0.0, 8.0, blur, 0.0, Rgba::rgba8(0, 0, 0, 90));
    k.given(
        "shadow",
        "BoxShadow::new(0.0, 8.0, blur, 0.0, Rgba::rgba8(0, 0, 0, 90))",
    );
    play!(k => DecoratedBox::new(child, BoxDecoration::new()
        .gradient(Gradient::linear(angle, from, to))
        .border_radius(BorderRadius::all(radius))
        .border(BorderSides::all(border, k.theme.colors.border_strong))
        .shadow(shadow))
        .rotate(turn)
        .padding(EdgeInsets::all(48.0)))
}
