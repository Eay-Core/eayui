use super::*;

#[test]
fn resolve_transfer_list_style_uses_theme_tokens() {
    let theme = EayTheme::dark();
    let s = resolve_transfer_list_style(&theme, TransferListStyle::default());
    assert_eq!(s.pane_bg, theme.colors.surface);
    assert_eq!(s.accent, theme.colors.accent);
    assert_eq!(s.radius, theme.radius.md);
}

#[test]
fn transfer_list_builds_two_panes_and_controls() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let items = [
        TransferItem::new("Read metrics").selected(true),
        TransferItem::new("Deploy builds")
            .in_target(true)
            .meta("admin"),
    ];
    let root = TransferList::new(&items)
        .on_toggle(TestPick)
        .on_move(
            Action::from_id(200),
            Action::from_id(201),
            Action::from_id(202),
            Action::from_id(203),
        )
        .build(&mut arena, &theme);
    assert_eq!(arena.nodes[root].children.len(), 3);
}

#[cfg(test)]
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct TestPick(usize);
#[cfg(test)]
impl eayui_core::Message for TestPick {}
