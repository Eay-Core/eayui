//! Playgrounds for components that show data and content.

use super::{Knobs, play};
use crate::Msg;
use crate::catalog::ComponentId as Id;
use eayui_components::*;
use eayui_core::{NodeId, div, text};

pub(super) const TONES: [BadgeTone; 6] = [
    BadgeTone::Accent,
    BadgeTone::Success,
    BadgeTone::Warning,
    BadgeTone::Danger,
    BadgeTone::Info,
    BadgeTone::Neutral,
];
const PEOPLE: [(&str, &str, &str); 5] = [
    ("Ada Moreno", "Design", "Active"),
    ("Ilya Brandt", "Backend", "Away"),
    ("June Park", "Support", "Active"),
    ("Noor Aziz", "Finance", "Invited"),
    ("Tomas Reis", "Mobile", "Active"),
];
const WEEK: [f32; 7] = [12.0, 18.0, 15.0, 24.0, 21.0, 30.0, 27.0];

pub(super) fn draw(k: &mut Knobs, id: Id) -> Option<NodeId> {
    Some(match id {
        Id::Avatar => {
            let name = k.text("name", "Ada Moreno");
            play!(k, Avatar::new(name);
                shape: pick(&[AvatarShape::Circle, AvatarShape::RoundedSquare]),
                custom_size: num(64.0, 24.0, 120.0),
                status: pick(&[
                    AvatarStatus::Online,
                    AvatarStatus::Away,
                    AvatarStatus::Busy,
                    AvatarStatus::Offline,
                ]),
                ring: flag(false),
                disabled: flag(false))
        }
        Id::Badge => {
            let label = k.text("label", "Shipped");
            play!(k, Badge::new(label);
                tone: pick(&TONES),
                variant: pick(&[BadgeVariant::Soft, BadgeVariant::Solid, BadgeVariant::Outline]),
                stretch: flag(false))
        }
        Id::Status => {
            let label = k.text("label", "All systems normal");
            let kind = k.pick(
                "kind",
                &[
                    StatusKind::Online,
                    StatusKind::Building,
                    StatusKind::Degraded,
                    StatusKind::Offline,
                ],
            );
            play!(k, Status::new(label, kind); pulse: flag(true), stretch: flag(false))
        }
        Id::Kbd => {
            let label = k.text("label", "⌘ K");
            play!(k, Kbd::new(label))
        }
        Id::Card => {
            let title = k.text("title", "Storage");
            let body = k.words("You used 42 GB of 100 GB this month.");
            k.note("body: any node");
            play!(k, Card::new(title).child(body);
                subtitle: text("Renews on the first"),
                size: pick(&[CardSize::Default, CardSize::Sm]),
                width: num(340.0, 220.0, 520.0),
                header_border: flag(false))
        }
        Id::Item => item(k),
        Id::UserTile => {
            let name = k.text("name", "June Park");
            play!(k, UserTile::new(name).on_click(Msg::Press);
                subtitle: text("june@example.com"),
                status: pick(&[AvatarStatus::Online, AvatarStatus::Away, AvatarStatus::Busy]),
                show_status_label: flag(false),
                show_chevron: flag(true),
                bordered: flag(true),
                compact: flag(false),
                selected: flag(false))
        }
        Id::Empty => {
            let title = k.text("title", "No messages yet");
            play!(k, Empty::new(title);
                description: text("New messages show up here."),
                icon: pick(&[IconKind::Inbox, IconKind::Search, IconKind::Archive]))
        }
        Id::StatTile => {
            let label = k.text("label", "Signups");
            let value = k.text("value", "1,284");
            let tone = k.pick("tone", &TONES);
            let change = k.text("change", "+12%");
            play!(
                k,
                StatTile::new(label, value)
                    .tag(change, tone)
                    .sparkline([12.0, 18.0, 15.0, 24.0, 21.0, 30.0])
            )
        }
        Id::DescriptionList => play!(k, DescriptionList::new([
                DescriptionItem::new("Plan", "Team"),
                DescriptionItem::new("Seats", "24 of 30"),
                DescriptionItem::new("Renews", "1 March"),
                DescriptionItem::missing("Purchase order"),
            ]);
            columns: int(2, 1, 4),
            placeholder: text("Not set"),
            labels_beside: flag(false),
            bordered: flag(true),
            compact: flag(false)),
        Id::Table => {
            let caption = k.text("caption", "Invoices of this quarter");
            play!(
                k,
                Table::new(
                    ["Invoice", "Due", "Amount"],
                    [
                        ["INV-204", "4 March", "$1,200"],
                        ["INV-205", "11 March", "$840"],
                        ["INV-206", "2 April", "$2,310"],
                    ]
                )
                .caption(caption)
            )
        }
        Id::DataTable => data_table(k),
        Id::VirtualList => virtual_list(k),
        Id::TreeView => {
            let open = k.flag("open", true);
            let selected = k.flag("selected", true);
            let loading = k.flag("loading", false);
            play!(
                k,
                TreeView::new([
                    TreeNode::branch(
                        "src",
                        open,
                        k.toggle("open"),
                        [
                            TreeNode::leaf("main.rs", k.toggle("selected"))
                                .icon(IconKind::FileText)
                                .selected(selected),
                            TreeNode::leaf("theme.rs", Msg::Press)
                                .icon(IconKind::FileText)
                                .badge("M"),
                        ]
                    )
                    .icon(IconKind::Folder),
                    TreeNode::lazy_branch("assets", loading, k.toggle("loading")).loading(loading),
                ])
            )
        }
        Id::Steps => {
            let status = k.pick(
                "status",
                &[
                    StepStatus::Current,
                    StepStatus::Completed,
                    StepStatus::Error,
                    StepStatus::Upcoming,
                ],
            );
            play!(k, Steps::new([
                    StepItem::new("Account", StepStatus::Completed).description("Done"),
                    StepItem::new("Billing", status).description("Add a card"),
                    StepItem::new("Invite", StepStatus::Upcoming).description("Ask your team"),
                ]);
                orientation: pick(&[StepsOrientation::Horizontal, StepsOrientation::Vertical]))
        }
        Id::Timeline => {
            play!(k, Timeline::new([
                    TimelineItem::new("Order placed", "09:12").status(TimelineStatus::Completed),
                    TimelineItem::new("Packed", "11:40")
                        .description("Two boxes")
                        .status(TimelineStatus::Completed),
                    TimelineItem::new("On the way", "14:05").status(TimelineStatus::Active),
                    TimelineItem::new("Delivered", "Tomorrow"),
                ]);
                active_index: int(2, 0, 3),
                orientation: pick(&[TimelineOrientation::Vertical, TimelineOrientation::Horizontal]),
                rail_style: pick(&[
                    TimelineRailStyle::Solid,
                    TimelineRailStyle::Dashed,
                    TimelineRailStyle::Dotted,
                    TimelineRailStyle::Thick,
                    TimelineRailStyle::Gradient,
                ]),
                marker: pick(&[
                    TimelineMarker::Dot,
                    TimelineMarker::Numbered,
                    TimelineMarker::Icon,
                    TimelineMarker::Ring,
                ]),
                compact: flag(false))
        }
        Id::ProgressBar => {
            let width = k.num("width", 320.0, 120.0, 520.0);
            let ratio = k.num("ratio", 0.65, 0.0, 1.0);
            play!(k, ProgressBar::new(width, ratio); indeterminate: flag(false))
        }
        Id::CircularProgress => {
            let value = k.num("value", 0.72, 0.0, 1.0);
            play!(k, CircularProgress::new(value);
                size: num(96.0, 32.0, 180.0),
                show_label: flag(true))
        }
        Id::Meter => {
            let label = k.text("label", "Disk");
            let value = k.num("value", 72.0, 0.0, 100.0);
            play!(k, Meter::new(label, value, 100.0);
                unit: text("GB"),
                tone: pick(&[
                    MeterTone::Auto,
                    MeterTone::Accent,
                    MeterTone::Success,
                    MeterTone::Warning,
                    MeterTone::Danger,
                    MeterTone::Neutral,
                ]),
                segments: int(1, 1, 20),
                width: num(300.0, 160.0, 480.0))
        }
        Id::Skeleton => skeleton(k),
        Id::Spinner => play!(k, Spinner::new(); size: num(32.0, 12.0, 96.0), color: color()),
        Id::DotMatrix => {
            k.note("levels: [0.2, 0.35, 0.3, 0.55, 0.5, 0.8, 0.7, 1.0]");
            let levels = [0.2, 0.35, 0.3, 0.55, 0.5, 0.8, 0.7, 1.0];
            let width = k.num("width", 320.0, 80.0, 520.0);
            let height = k.num("height", 72.0, 8.0, 160.0);
            play!(k, DotMatrix::new(&levels).size(width, height);
                dot: num(2.0, 1.0, 6.0),
                alert_from: num(0.85, 0.0, 1.0),
                color: color(),
                track: flag(true),
                paused: flag(false))
        }
        Id::Sparkline => {
            k.note("week: [12.0, 18.0, 15.0, 24.0, 21.0, 30.0, 27.0]");
            let week = WEEK;
            play!(k, Sparkline::new(&week).size(280.0, 80.0);
                variant: pick(&[
                    SparklineVariant::Line,
                    SparklineVariant::Area,
                    SparklineVariant::Bars,
                ]),
                tone: pick(&[
                    SparklineTone::Accent,
                    SparklineTone::Success,
                    SparklineTone::Warning,
                    SparklineTone::Danger,
                    SparklineTone::Neutral,
                ]),
                stroke_width: num(2.0, 1.0, 6.0),
                label: text("Visits"),
                value_text: text("27k"),
                delta_text: text("+8%"),
                show_baseline: flag(false),
                show_minmax: flag(false),
                show_endpoint: flag(true))
        }
        Id::Chart => chart(k),
        Id::TreemapCanvas => {
            let selected = k.index("selected", 4);
            play!(k, TreemapCanvas::new(&[
                    TreemapItem::new("Search", 48.0).delta("+4%"),
                    TreemapItem::new("Direct", 27.0).delta("+1%"),
                    TreemapItem::new("Social", 16.0).delta("-3%"),
                    TreemapItem::new("Email", 9.0).delta("+2%"),
                ], 440.0, 260.0)
                    .selected(Some(selected));
                title: text("Traffic"),
                subtitle: text("Last 30 days"),
                unit: text("%"),
                pattern: pick(&[
                    TreemapPattern::Hatched,
                    TreemapPattern::CrossHatch,
                    TreemapPattern::Dots,
                    TreemapPattern::Solid,
                ]),
                gap: num(4.0, 0.0, 16.0),
                show_percentages: flag(true),
                show_legend: flag(true),
                show_inspector: flag(false))
        }
        Id::BarList => {
            play!(k, BarList::new([
                    BarListItem::new("/pricing", 4820.0).icon(IconKind::Tag),
                    BarListItem::new("/docs", 3910.0).icon(IconKind::FileText),
                    BarListItem::new("/blog", 1475.0).icon(IconKind::Pencil),
                    BarListItem::new("/jobs", 620.0).icon(IconKind::Users),
                ]);
                placement: pick(&[BarPlacement::Behind, BarPlacement::Column]),
                percent: flag(false),
                total: wide(10825.0, 10825.0, 20000.0))
        }
        Id::ChatMessage => {
            let author = k.text("author", "Ada");
            let content = k.text("content", "The new build is ready to test.");
            let role = k.pick(
                "role",
                &[ChatRole::User, ChatRole::Assistant, ChatRole::System],
            );
            play!(k, ChatMessage::new(author, content, role); timestamp: text("14:02"))
        }
        Id::NotificationCenter => {
            let first_unread = k.flag("first_unread", true);
            let second_unread = k.flag("second_unread", false);
            play!(
                k,
                NotificationCenter::new([
                    Notice::new(
                        "Payment received",
                        "$840 from Northwind",
                        first_unread,
                        k.toggle("first_unread")
                    ),
                    Notice::new(
                        "Build passed",
                        "main is ready to ship",
                        second_unread,
                        k.toggle("second_unread")
                    ),
                ])
            )
        }
        Id::Carousel => carousel(k),
        _ => return None,
    })
}

fn item(k: &mut Knobs) -> NodeId {
    let icon = k.icon("icon");
    let title = k.text("title", "Two step sign in");
    let detail = k.text("detail", "Ask for a code on new devices.");
    let (arena, theme) = (&mut *k.arena, k.theme);
    let media = ItemMedia::icon(icon).build(arena, theme);
    let title = ItemTitle::new(title).build(arena, theme);
    let detail = ItemDescription::new(detail).build(arena, theme);
    let content = ItemContent::new([title, detail]).build(arena);
    let actions = Button::new("Turn on")
        .size(ControlSize::Sm)
        .variant(ButtonVariant::Outline)
        .on_click(Msg::Press)
        .build(arena, theme);
    k.given("media", "ItemMedia::icon(icon).build(arena, theme)");
    k.given("name", "ItemTitle::new(title).build(arena, theme)");
    k.given("about", "ItemDescription::new(detail).build(arena, theme)");
    k.given("content", "ItemContent::new([name, about]).build(arena)");
    k.note("actions: any node, here a small Button");
    play!(k, Item::new()
            .media(media)
            .content(content)
            .actions(actions)
            .on_click(Msg::Press);
        variant: pick(&[ItemVariant::Outline, ItemVariant::Default, ItemVariant::Muted]),
        size: pick(&[ItemSize::Default, ItemSize::Sm, ItemSize::Xs]),
        width: num(420.0, 280.0, 560.0),
        focused: flag(false),
        disabled: flag(false))
}

fn data_table(k: &mut Knobs) -> NodeId {
    let sort = k.pick("sort", &[SortDirection::Asc, SortDirection::Desc]);
    let count: usize = k.int("count", 5, 0, 5);
    let mut people = PEOPLE;
    if sort == SortDirection::Desc {
        people.reverse();
    }
    let rows = people[..count]
        .iter()
        .map(|(name, team, status)| TableRow::new([*name, *team, *status]));
    k.given(
        "rows",
        "people[..count].iter().map(|p| TableRow::new([p.name, p.team, p.status]))",
    );
    play!(k, DataTable::new([
            TableColumn::new("Name").sortable(Msg::Press),
            TableColumn::new("Team").muted(true),
            TableColumn::new("Status").align(ColumnAlign::Right),
        ], rows)
            .sort(0, sort);
        filter_query: text(""),
        empty_message: text("Nobody matches."),
        striped: flag(false),
        compact: flag(false))
}

fn virtual_list(k: &mut Knobs) -> NodeId {
    let total = k.int("total", 5000, 0, 10_000);
    let row_height = k.num("row_height", 32.0, 24.0, 64.0);
    let height = k.num("height", 260.0, 120.0, 420.0);
    let selected = k.int("selected", 2, 0, 20);
    k.note("SCROLL: a ScrollId of your own");
    const SCROLL: eayui_core::ScrollId = 0x504C_0001;
    play!(k, VirtualList::new(total, row_height, height, SCROLL, |arena, theme, row| {
            text(arena, format!("Event {row}"), theme.colors.text, 13.0)
        })
            .selected(Some(selected))
            .on_row_click(Msg::Pick);
        row_gap: num(4.0, 0.0, 16.0),
        empty_text: text("No events yet"))
}

fn skeleton(k: &mut Knobs) -> NodeId {
    let width = k.num("width", 280.0, 60.0, 460.0);
    let height = k.num("height", 96.0, 8.0, 200.0);
    play!(k, Skeleton::block(width, height);
        radius: num(8.0, 0.0, 60.0),
        animate: flag(true),
        phase_offset: num(0.0, 0.0, 6.0))
}

fn chart(k: &mut Knobs) -> NodeId {
    play!(k, Chart::multi_series(["Mon", "Tue", "Wed", "Thu", "Fri"], [
            ChartSeries::new("Web", theme_color(k, 0), [12.0, 18.0, 15.0, 24.0, 21.0]),
            ChartSeries::new("Mobile", theme_color(k, 1), [8.0, 9.0, 14.0, 12.0, 17.0]),
        ])
            .size(460.0, 260.0);
        kind: pick(&[
            ChartKind::Area,
            ChartKind::StackedArea,
            ChartKind::Line,
            ChartKind::GroupedBar,
            ChartKind::StackedBar,
        ]),
        curve: pick(&[ChartCurve::Smooth, ChartCurve::Linear, ChartCurve::Step]),
        pattern: pick(&[
            ChartFillPattern::Solid,
            ChartFillPattern::Gradient,
            ChartFillPattern::Striped,
            ChartFillPattern::Dotted,
        ]),
        dot_style: pick(&[
            ChartDotStyle::None,
            ChartDotStyle::Dot,
            ChartDotStyle::Ring,
        ]),
        title: text("Visits"),
        show_grid: flag(true),
        show_x_axis: flag(true),
        show_y_axis: flag(true),
        show_legend: flag(true),
        show_values: flag(false),
        framed: flag(true))
}

fn theme_color(k: &Knobs, i: usize) -> eayui_core::Rgba {
    k.theme.colors.chart[i]
}

fn carousel(k: &mut Knobs) -> NodeId {
    let active = k.index("active", 4);
    let slides = [0, 1, 2, 3].map(|i| {
        let label = text(
            k.arena,
            format!("Slide {}", i + 1),
            k.theme.colors.text,
            18.0,
        );
        div()
            .w_full()
            .h_full()
            .items_center()
            .justify_center()
            .bg(k.theme.colors.chart[i].with_alpha(0.25))
            .rounded(k.theme.radius.lg)
            .child(label)
            .build(k.arena)
    });
    k.note("slides: any nodes, one for each slide");
    play!(k, Carousel::new(slides, active, k.step("active", -1), k.step("active", 1))
            .size(420.0, 200.0)
            .on_select_dot(k.choose("active"));
        basis: num(0.6, 0.35, 1.0),
        spacing: num(12.0, 0.0, 40.0),
        align: pick(&[CarouselAlign::Start, CarouselAlign::Center, CarouselAlign::End]),
        orientation: pick(&[CarouselOrientation::Horizontal, CarouselOrientation::Vertical]),
        loop_slides: flag(false),
        show_dots: flag(true),
        show_counter: flag(false))
}
