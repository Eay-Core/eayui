use super::*;
use crate::ToastTone;
use eayui_core::Action;
use eayui_core::{EayTheme, UiArena};

#[test]
fn toggle_drawer_sonner_and_table_should_build_cleanly() {
    let mut arena = UiArena::default();
    let t = EayTheme::dark();

    let tg = Toggle::new("Bold", true)
        .variant(ToggleVariant::Outline)
        .on_click(Action::from_id(1))
        .build(&mut arena, &t);
    assert_eq!(arena.nodes[tg].on_click, Some(1));

    let dr = Drawer::new("Move Goal", Action::from_id(2))
        .description("Set your daily activity target.")
        .build(&mut arena, &t);
    assert!(!arena.nodes[dr].children.is_empty());

    let sn = Sonner::new([SonnerItem::new("Event created")
        .description("Sunday, December 06 at 5:00 PM")
        .tone(ToastTone::Success)
        .action("Undo", Action::from_id(3))
        .on_dismiss(Action::from_id(4))])
    .build(&mut arena, &t);
    assert_eq!(arena.nodes[sn].children.len(), 1);

    let tbl = Table::new(["Invoice", "Amount"], [["INV-01", "$250.00"]])
        .caption("Recent invoices")
        .build(&mut arena, &t);
    assert_eq!(arena.nodes[tbl].children.len(), 2);
}
