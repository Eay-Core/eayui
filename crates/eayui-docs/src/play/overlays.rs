//! Playgrounds for messages, dialogs, menus and navigation.

use super::{Knobs, play};
use crate::Msg;
use crate::catalog::ComponentId as Id;
use eayui_components::*;
use eayui_core::{NodeId, Rgba, div};

const CLEAR: Rgba = Rgba::rgba8(0, 0, 0, 0);
const TOASTS: [ToastTone; 4] = [
    ToastTone::Success,
    ToastTone::Info,
    ToastTone::Warning,
    ToastTone::Danger,
];

pub(super) fn draw(k: &mut Knobs, id: Id) -> Option<NodeId> {
    Some(match id {
        Id::AlertBanner => {
            let title = k.text("title", "Maintenance tonight");
            let message = k.text("message", "The API pauses at 23:00 for ten minutes.");
            play!(k, AlertBanner::new(title, message); tone: pick(&super::data::TONES))
        }
        Id::Toast => {
            let title = k.text("title", "Saved");
            let message = k.text("message", "Everyone sees the new version.");
            play!(k, Toast::new(title, message)
                    .action("Undo", Msg::Press)
                    .on_dismiss(Msg::Press);
                tone: pick(&TOASTS),
                width: num(340.0, 240.0, 480.0))
        }
        Id::Sonner => {
            let tone = k.pick("tone", &TOASTS);
            play!(k, Sonner::new([
                    SonnerItem::new("Invite sent").description("To june@example.com").tone(tone),
                    SonnerItem::new("Copied").tone(ToastTone::Info),
                    SonnerItem::new("Import finished").action("Open", Msg::Press),
                ]);
                stacked: flag(true),
                width: num(340.0, 240.0, 480.0))
        }
        Id::AlertDialog => {
            let title = k.text("title", "Delete this project?");
            let description = k.text("description", "Its files are gone for good.");
            let cancel = k.text("cancel", "Keep it");
            let confirm = k.text("confirm", "Delete");
            let dialog = play!(k, AlertDialog::new(title, description, Msg::Press, Msg::Press)
                    .labels(cancel, confirm);
                destructive: flag(true));
            stage(k, dialog, 320.0)
        }
        Id::Modal => {
            let title = k.text("title", "Rename file");
            let body = k.words("Letters, numbers and dashes.");
            k.note("body: any node");
            let dialog = play!(k, Modal::new(title, Msg::Press).child(body);
                description: text("The link stays the same."),
                width: num(380.0, 260.0, 480.0),
                show_close_button: flag(true));
            stage(k, dialog, 320.0)
        }
        Id::ModalDialog => {
            let title = k.text("title", "Publish changes");
            let body = k.words("Three pages have edits.");
            k.note("body: any node");
            let dialog = play!(k, ModalDialog::new(title, Msg::Press).child(body);
                description: text("Visitors see them at once."),
                badge: text("Draft"),
                icon: icon(),
                tone: pick(&[
                    DialogTone::Neutral,
                    DialogTone::Info,
                    DialogTone::Warning,
                    DialogTone::Destructive,
                ]),
                size: pick(&[DialogSize::Sm, DialogSize::Md, DialogSize::Lg]),
                show_close_button: flag(true));
            stage(k, dialog, 380.0)
        }
        Id::Drawer => {
            let title = k.text("title", "Filters");
            let body = k.words("Price, colour and size.");
            k.note("body: any node");
            let open = k.flag("open", true);
            let description = k.text("description", "Narrow the list down.");
            let side = k.pick(
                "swipe_direction",
                &[
                    DrawerSwipeDirection::Down,
                    DrawerSwipeDirection::Up,
                    DrawerSwipeDirection::Right,
                    DrawerSwipeDirection::Left,
                ],
            );
            let width = k.num("side_width", 280.0, 260.0, 380.0);
            let handle = k.flag("show_swipe_handle", true);
            k.start(
                "Drawer::new(title, k.toggle(\"open\")).child(body).description(description).swipe_direction(swipe_direction).side_width(side_width).show_swipe_handle(show_swipe_handle)",
            );
            k.given("open", "open");
            k.build = ".build_animated(arena, theme, open, DRAWER)";
            // Not modal, or it would hold the keyboard focus of the whole page.
            let drawer = Drawer::new(title, k.toggle("open"))
                .child(body)
                .description(description)
                .swipe_direction(side)
                .side_width(width)
                .show_swipe_handle(handle)
                .modal(false)
                .build_animated(k.arena, k.theme, open, 0x504C_0002)
                .unwrap_or_else(|| div().build(k.arena));
            stage(k, drawer, 360.0)
        }
        Id::Sheet => {
            let title = k.text("title", "Your cart");
            let body = k.words("Two items, $84.");
            k.note("body: any node");
            let sheet = play!(k, Sheet::new(title, Msg::Press).child(body);
                description: text("Free delivery from $50."),
                side: pick(&[
                    SheetSide::Right,
                    SheetSide::Left,
                    SheetSide::Top,
                    SheetSide::Bottom,
                ]),
                extent: num(240.0, 160.0, 340.0));
            stage(k, sheet, 360.0)
        }
        Id::SplitDrawer => {
            let body = k.words("Opened this morning.");
            k.note("body: any node");
            play!(k, SplitDrawer::new("Ticket 482", Msg::Press).child(body);
                subtitle: named(&[
                    ("Customer", "\"Northwind\"", "Northwind"),
                    ("Owner", "\"June Park\"", "June Park"),
                ]),
                side: pick(&[DrawerSide::Right, DrawerSide::Left]),
                width: num(300.0, 220.0, 440.0))
        }
        Id::Tooltip => {
            let content = k.text("content", "Send now");
            let trigger = button(k, "Hover me");
            play!(k, Tooltip::new(content, trigger);
                visible: flag(true),
                placement: pick(&[
                    TooltipPlacement::Top,
                    TooltipPlacement::Bottom,
                    TooltipPlacement::Left,
                    TooltipPlacement::Right,
                ]),
                side_offset: num(8.0, 0.0, 32.0),
                shortcut: text("⌘ ↵"),
                arrow: flag(true))
        }
        Id::Popover => {
            let open = k.flag("open", true);
            let trigger = Button::new("Share")
                .on_click(k.toggle("open"))
                .build(k.arena, k.theme);
            let content = k.words("Anyone with the link can view.");
            k.note("trigger, content: any nodes");
            let popover = play!(k, Popover::new(trigger, content).open(open);
                side: pick(&[
                    PopoverSide::Bottom,
                    PopoverSide::Top,
                    PopoverSide::Left,
                    PopoverSide::Right,
                ]),
                align: pick(&[PopoverAlign::Center, PopoverAlign::Start, PopoverAlign::End]),
                side_offset: num(8.0, 0.0, 32.0),
                width: num(220.0, 160.0, 320.0));
            room(k, popover, 240.0)
        }
        Id::HoverCard => {
            let trigger = button(k, "@june");
            let content = k.words("Support lead, joined in 2021.");
            k.note("trigger, content: any nodes");
            let card = play!(k, HoverCard::new(trigger, content); visible: flag(true));
            room(k, card, 200.0)
        }
        Id::ContextMenu => {
            let surface = button(k, "Right click here");
            k.note("surface: the node that is right clicked");
            let menu = play!(k, ContextMenu::new(surface, menu_items());
            open: flag(true),
            width: num(200.0, 160.0, 320.0),
            side: pick(&[
                ContextMenuSide::Bottom,
                ContextMenuSide::Top,
                ContextMenuSide::Right,
                ContextMenuSide::Left,
            ]),
            align: pick(&[
                ContextMenuAlign::Start,
                ContextMenuAlign::Center,
                ContextMenuAlign::End,
            ]));
            room(k, menu, 300.0)
        }
        Id::DropdownMenu => {
            let label = k.text("label", "Actions");
            let open = k.flag("open", true);
            let menu = play!(k, DropdownMenu::new(label, menu_items())
                .open(open)
                .on_toggle(k.toggle("open"));
            width: num(200.0, 160.0, 320.0),
            align: pick(&[
                ContextMenuAlign::Start,
                ContextMenuAlign::End,
            ]));
            room(k, menu, 260.0)
        }
        Id::Menubar => {
            let active = k.named(
                "active",
                &[
                    ("File", "Some(0)", Some(0)),
                    ("Edit", "Some(1)", Some(1)),
                    ("Closed", "None", None),
                ],
            );
            let menu = play!(
                k,
                Menubar::new(
                    [
                        MenubarMenu::new("File", k.set("active", 0), menu_items()),
                        MenubarMenu::new("Edit", k.set("active", 1), menu_items()),
                    ],
                    active
                )
            );
            room(k, menu, 260.0)
        }
        Id::NavigationMenu => {
            let active = k.named(
                "active",
                &[
                    ("Products", "Some(0)", Some(0)),
                    ("Pricing", "Some(1)", Some(1)),
                    ("Closed", "None", None),
                ],
            );
            let panel = k.words("Everything in one place.");
            k.note("panel: any node");
            let menu = play!(k, NavigationMenu::new([
                    NavMenuItem::new("Products", k.set("active", 0)).dropdown(true),
                    NavMenuItem::new("Pricing", k.set("active", 1)).dropdown(true),
                    NavMenuItem::new("Blog", k.set("active", 2)),
                ], active)
                    .panel(panel);
                panel_width: num(300.0, 200.0, 440.0));
            room(k, menu, 220.0)
        }
        Id::CommandPalette => {
            let query = k.text("query", "");
            let selected = k.index("selected", 3);
            let palette = play!(k, CommandPalette::new(&query, &[
                CommandItem::new("New invoice", Msg::Press).shortcut("⌘ N"),
                CommandItem::new("Search customers", Msg::Press).detail("People"),
                CommandItem::new("Change theme", Msg::Press).detail("Settings"),
            ], selected, Msg::Press);
            placeholder: named(&[
                ("Search", "\"Search\"", "Search"),
                ("Type a command", "\"Type a command\"", "Type a command"),
            ]));
            stage(k, palette, 380.0)
        }
        Id::Island => {
            let open = k.flag("open", true);
            let compact = k.words("Timer 04:32");
            let expanded = k.words("Pasta is done in four minutes and a half.");
            k.note("compact, expanded: any nodes");
            play!(k, Island::new(compact, expanded).open(open).on_toggle(k.toggle("open"));
                width: num(320.0, 200.0, 460.0),
                max_height: num(200.0, 80.0, 320.0),
                anchor: pick(&[IslandAnchor::Top, IslandAnchor::Center, IslandAnchor::Bottom]))
        }
        Id::SpotlightTour => {
            let current = k.index("current", 3);
            play!(k, SpotlightTour::new(&[
                    TourStep::new("Your inbox", "New requests land here.").icon(IconKind::Inbox),
                    TourStep::new("Assign work", "Pick a teammate.").icon(IconKind::Users),
                    TourStep::new("Ship it", "Close the request.").icon(IconKind::Rocket),
                ])
                    .current(current)
                    .on_nav(k.step("current", -1), k.step("current", 1), Msg::Press)
                    .on_step(k.choose("current"));
                width: num(360.0, 280.0, 480.0),
                show_progress_bar: flag(true),
                completed: flag(false))
        }
        Id::Breadcrumb => play!(k, Breadcrumb::new([
                BreadcrumbItem::link("Home", Msg::Press),
                BreadcrumbItem::link("Projects", Msg::Press),
                BreadcrumbItem::link("Atlas", Msg::Press),
                BreadcrumbItem::current("Settings"),
            ]);
            separator: text("/"),
            max_items: int(4, 2, 4)),
        Id::Pagination => {
            let current = k.index("current", 12);
            play!(k, Pagination::new(
                    current + 1,
                    12,
                    k.step("current", -1),
                    k.step("current", 1),
                    k.choose("current"),
                );
                variant: pick(&[
                    PaginationVariant::Ellipsis,
                    PaginationVariant::Numbered,
                    PaginationVariant::Compact,
                    PaginationVariant::Dots,
                ]),
                max_visible: int(5, 3, 9),
                siblings: int(1, 0, 3))
        }
        Id::Tabs => {
            let active = k.index("active", 3);
            play!(k, Tabs::new([
                    ("Overview", k.set("active", 0)),
                    ("Members", k.set("active", 1)),
                    ("Billing", k.set("active", 2)),
                ], active);
                variant: pick(&[TabsVariant::Default, TabsVariant::Line]),
                orientation: pick(&[TabsOrientation::Horizontal, TabsOrientation::Vertical]),
                size: pick(&super::forms::SIZES))
        }
        Id::InteractiveTabs => {
            let active = k.index("active", 3);
            play!(k, InteractiveTabs::new([
                    InteractiveTabItem::new("Inbox", k.set("active", 0))
                        .icon(IconKind::Inbox)
                        .badge("4"),
                    InteractiveTabItem::new("Sent", k.set("active", 1)).icon(IconKind::Send),
                    InteractiveTabItem::new("Archive", k.set("active", 2)).icon(IconKind::Archive),
                ], active);
                variant: pick(&[TabVariant::Underline, TabVariant::Pill, TabVariant::Enclosed]),
                size: pick(&super::forms::SIZES),
                full_width: flag(false),
                animated: flag(true))
        }
        Id::NavLinks => {
            let active = k.index("active", 3);
            play!(k, NavLinks::new(1, [
                    NavLink::new("Home").icon(IconKind::Home).on_click(k.set("active", 0)),
                    NavLink::new("Mail").icon(IconKind::Mail).count(3).on_click(k.set("active", 1)),
                    NavLink::new("Map").icon(IconKind::Map).on_click(k.set("active", 2)),
                ])
                    .active(Some(active));
                indicator: pick(&[
                    NavIndicator::Underline,
                    NavIndicator::Highlight,
                    NavIndicator::Pill,
                    NavIndicator::Tab,
                ]),
                icons_only: flag(false))
        }
        Id::Sidebar => {
            let active = k.index("active", 3);
            let reports_open = k.flag("reports_open", true);
            let bar = play!(k, Sidebar::new([SidebarGroup::new("Workspace", [
                    SidebarItem::new("Inbox", active == 0, k.set("active", 0))
                        .icon(IconKind::Inbox)
                        .badge("12"),
                    SidebarItem::new("Projects", active == 1, k.set("active", 1))
                        .icon(IconKind::Folder),
                    SidebarItem::new("Reports", active == 2, k.toggle("reports_open"))
                        .icon(IconKind::Activity)
                        .expanded(reports_open)
                        .children([SidebarSubItem::new("Weekly", false, Msg::Press)]),
                ])]);
                width: num(230.0, 160.0, 320.0),
                collapsed: flag(false));
            div().row().h(300.0).child(bar).build(k.arena)
        }
        Id::Navbar => {
            let brand = k.words("Northwind");
            let search = Kbd::new("⌘ K").build(k.arena, k.theme);
            let account = Avatar::new("June Park").build(k.arena, k.theme);
            k.note("brand, search, account: any nodes");
            play!(k, Navbar::new().left([brand]).center(search).right([account]);
            height: num(56.0, 40.0, 96.0),
            bg: named(&[
                ("Surface", "theme.colors.surface", k.theme.colors.surface),
                ("Elevated", "theme.colors.elevated", k.theme.colors.elevated),
                ("Clear", "Rgba::rgba8(0, 0, 0, 0)", CLEAR),
            ]))
        }
        Id::BottomNavigationBar => {
            let active = k.index("active", 3);
            play!(k, BottomNavigationBar::new([
                    BottomNavItem::new("Home", IconKind::Home, k.set("active", 0)),
                    BottomNavItem::new("Search", IconKind::Search, k.set("active", 1)),
                    BottomNavItem::new("Mail", IconKind::Mail, k.set("active", 2)).badge("3"),
                ], active);
                style: pick(&[
                    BottomNavStyle::Fixed,
                    BottomNavStyle::Shifting,
                    BottomNavStyle::FloatingPill,
                ]),
                width: num(360.0, 260.0, 520.0),
                show_labels: flag(true))
        }
        Id::FloatingTabBar => {
            let active = k.index("active", 3);
            play!(k, FloatingTabBar::new([
                    BottomNavItem::new("Home", IconKind::Home, k.set("active", 0)),
                    BottomNavItem::new("Search", IconKind::Search, k.set("active", 1)),
                    BottomNavItem::new("Mail", IconKind::Mail, k.set("active", 2)).badge("3"),
                ], active);
                glass: flag(true))
        }
        Id::NavigationRail => {
            let selected = k.index("selected", 3);
            play!(k, NavigationRail::new([
                    NavRailDestination::new("Home", IconKind::Home, k.set("selected", 0)),
                    NavRailDestination::new("Files", IconKind::Folder, k.set("selected", 1)),
                    NavRailDestination::new("Mail", IconKind::Mail, k.set("selected", 2)).badge("3"),
                ], selected);
                extended: flag(false),
                height: num(280.0, 200.0, 420.0))
        }
        Id::StatusBar => {
            let branch = k.text("branch", "main");
            let problems = k.text("problems", "0 problems");
            let place = k.text("place", "Ln 12, Col 8");
            play!(
                k,
                StatusBar::new()
                    .item(branch, Some(Msg::Press))
                    .item(problems, None::<Msg>)
                    .trailing(place, None::<Msg>)
            )
        }
        _ => return None,
    })
}

fn button(k: &mut Knobs, label: &str) -> NodeId {
    Button::new(label)
        .variant(ButtonVariant::Outline)
        .on_click(Msg::Press)
        .build(k.arena, k.theme)
}

fn menu_items<'a>() -> [MenuItem<'a>; 3] {
    [
        MenuItem::new("Rename", Msg::Press).shortcut("⌘ R"),
        MenuItem::new("Duplicate", Msg::Press).shortcut("⌘ D"),
        MenuItem::new("Delete", Msg::Press).destructive(true),
    ]
}

/// A small window for overlays that cover the whole app.
fn stage(k: &mut Knobs, overlay: NodeId, height: f32) -> NodeId {
    div()
        .w_full()
        .min_w(300.0)
        .h(height)
        .clip()
        .rounded(k.theme.radius.lg)
        .child(overlay)
        .build(k.arena)
}

/// Space around a trigger for the panel it opens.
fn room(k: &mut Knobs, node: NodeId, height: f32) -> NodeId {
    div()
        .col()
        .w_full()
        .h(height)
        .items_center()
        .child(node)
        .build(k.arena)
}
