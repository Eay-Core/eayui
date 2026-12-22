//! Integration tests for #211: Calendar 2D grid keyboard navigation (`FocusNav::Grid(7)`),
//! single Tab stop on the day grid, week Home/End, PageUp/PageDown (+ Shift), and edge paging.

use eayui_components::Calendar;
use eayui_core::{Action, EayTheme, FocusGroupStep, Message, NamedKey, UiArena};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum CalMsg {
    PrevMonth,
    NextMonth,
    PrevYear,
    NextYear,
    Day(usize),
}
impl Message for CalMsg {}

#[test]
fn calendar_grid_uses_single_tab_stop_and_moves_by_day_week_month_and_year() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();

    // March 2026: 31 days, March 1 is Sunday (start_wd = 0).
    // Also test April 2026: 30 days, April 1 is Wednesday (start_wd = 3) for leading_offset Home/End.
    let root = Calendar::new(2026, 4)
        .selected_day(Some(10))
        .today(Some(2))
        .on_navigate(CalMsg::PrevMonth, CalMsg::NextMonth)
        .caption_dropdowns(CalMsg::PrevYear, CalMsg::NextYear)
        .on_select_day(CalMsg::Day)
        .build(&mut arena, &theme);
    arena.root_node = Some(root);
    arena.rebuild_focus_order();

    let day_base = eayui_core::indexed(CalMsg::Day);
    let day_act = |d: u32| day_base + u64::from(d - 1);
    let day_10_act = day_act(10);
    let day_1_act = day_act(1);
    let day_30_act = day_act(30);
    let prev_month_act = Action::from(CalMsg::PrevMonth).id();
    let next_month_act = Action::from(CalMsg::NextMonth).id();
    let prev_year_act = Action::from(CalMsg::PrevYear).id();
    let next_year_act = Action::from(CalMsg::NextYear).id();

    // Only day 10 is in focus_order among the 30 days.
    let day_stops: Vec<_> = arena
        .focus_order
        .iter()
        .filter_map(|&id| arena.nodes[id].on_click)
        .filter(|&a| (1..=30).any(|d| day_act(d) == a))
        .collect();
    assert_eq!(
        day_stops,
        vec![day_10_act],
        "day grid must contribute a single Tab stop on selected_day"
    );

    // Focus day 10 (April 10, 2026: slot = 3 + 9 = 12, row 1 col 5 = Friday).
    arena.set_keyboard_focus_action(Some(day_10_act));
    arena.set_keyboard_focus_visible(true);

    // Right -> day 11, Left -> day 10.
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowRight),
        FocusGroupStep::Moved(day_act(11))
    );
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowLeft),
        FocusGroupStep::Moved(day_10_act)
    );

    // Down -> day 17 (+7 days), Up -> day 10 (-7 days).
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowDown),
        FocusGroupStep::Moved(day_act(17))
    );
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowUp),
        FocusGroupStep::Moved(day_10_act)
    );

    // Home -> start of week 1 (slot 7 -> day 5); End -> end of week 1 (slot 13 -> day 11).
    assert_eq!(
        arena.focus_group_key(NamedKey::Home),
        FocusGroupStep::Moved(day_act(5))
    );
    assert_eq!(
        arena.focus_group_key(NamedKey::End),
        FocusGroupStep::Moved(day_act(11))
    );

    // PageUp / PageDown -> PrevMonth / NextMonth; Shift+PageUp / Shift+PageDown -> PrevYear / NextYear.
    assert_eq!(
        arena.focus_group_key_mod(NamedKey::PageUp, false),
        FocusGroupStep::MovedAndActivate(prev_month_act)
    );
    assert_eq!(
        arena.focus_group_key_mod(NamedKey::PageDown, false),
        FocusGroupStep::MovedAndActivate(next_month_act)
    );
    assert_eq!(
        arena.focus_group_key_mod(NamedKey::PageUp, true),
        FocusGroupStep::MovedAndActivate(prev_year_act)
    );
    assert_eq!(
        arena.focus_group_key_mod(NamedKey::PageDown, true),
        FocusGroupStep::MovedAndActivate(next_year_act)
    );

    // Moving past day 30 opens next month; moving before day 1 opens previous month.
    arena.set_keyboard_focus_action(Some(day_30_act));
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowRight),
        FocusGroupStep::MovedAndActivate(next_month_act)
    );
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowDown),
        FocusGroupStep::MovedAndActivate(next_month_act)
    );
    arena.set_keyboard_focus_action(Some(day_1_act));
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowLeft),
        FocusGroupStep::MovedAndActivate(prev_month_act)
    );
    assert_eq!(
        arena.focus_group_key(NamedKey::ArrowUp),
        FocusGroupStep::MovedAndActivate(prev_month_act)
    );
}

#[test]
fn calendar_tab_stop_falls_back_to_today_when_no_day_is_selected() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();

    let root = Calendar::new(2026, 4)
        .today(Some(15))
        .on_select_day(CalMsg::Day)
        .build(&mut arena, &theme);
    arena.root_node = Some(root);
    arena.rebuild_focus_order();

    let today_act = eayui_core::indexed(CalMsg::Day) + 14;
    let stops: Vec<_> = arena
        .focus_order
        .iter()
        .filter_map(|&id| arena.nodes[id].on_click)
        .collect();
    assert_eq!(stops, vec![today_act]);
}
