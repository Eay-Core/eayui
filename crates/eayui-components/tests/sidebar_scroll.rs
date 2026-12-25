//! A sidebar with more entries than its window is high (#126).

use eayui_components::{Sidebar, SidebarGroup, SidebarItem};
use eayui_core::{AccessRole, Action, EayApp, EayTheme, NodeId, TestHarness, UiArena, div, text};

struct App(EayTheme);

impl EayApp for App {
    type Msg = ();

    fn theme(&self) -> &EayTheme {
        &self.0
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let items = (1..=30).map(|i| SidebarItem::new("Entry", false, Action::from_id(i)));
        let footer = text(arena, "Footer", theme.colors.text, 14.0);
        let sidebar = Sidebar::new([SidebarGroup::new("Pages", items)])
            .footer(footer)
            .build(arena, theme);
        div().h_full().items_stretch().child(sidebar).build(arena)
    }
}

#[test]
fn a_long_menu_should_scroll_and_leave_the_footer_in_view() {
    let h = TestHarness::new(App(EayTheme::dark()));
    let arena = h.arena();
    let footer = h.find_by_label("Footer").expect("the footer is drawn");
    let bounds = arena.nodes[footer].computed_bounds;
    assert!(
        bounds.y + bounds.height <= arena.viewport_height,
        "{bounds:?}"
    );
    let menu = arena.nodes.iter().find(|n| n.style.scroll_id.is_some());
    let menu = menu.expect("the menu scrolls");
    assert!(menu.max_scroll_y > 100.0);
    let entry = h.find_by_role_and_label(AccessRole::Link, "Entry");
    let entry = h.node_bounds(entry.expect("an entry")).unwrap();
    let right = menu.computed_bounds.x + menu.computed_bounds.width;
    let gap = right - entry.x - entry.width;
    assert!(gap >= 8.0, "the scrollbar is beside the entries: {gap}");
}
