//! Integration tests for #212: shared `CalendarDate`, minimum/maximum dates, the disabled-day
//! rule, first day of week, ISO week numbers, and month-aware today (`today_date`).

use eayui_components::{
    Calendar, CalendarDate, DatePicker, FirstDayOfWeek, iso_week_of, weekday_of_day,
};
use eayui_core::element::NodeKind;
use eayui_core::{EayTheme, Message, UiArena};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum CalMsg {
    Day(usize),
}
impl Message for CalMsg {}

/// Day numbers whose cell is clickable (has an `on_click` bound to the day action base).
fn clickable_days(arena: &UiArena, base: u64) -> Vec<u32> {
    let mut days: Vec<u32> = arena
        .nodes
        .iter()
        .filter_map(|n| n.on_click)
        .filter(|&a| a >= base && a - base < 31)
        .map(|a| (a - base) as u32 + 1)
        .collect();
    days.sort_unstable();
    days
}

/// Text labels in node creation order.
fn texts(arena: &UiArena) -> Vec<String> {
    arena
        .nodes
        .iter()
        .filter_map(|n| match &n.kind {
            NodeKind::Text { content, .. } => Some(content.clone()),
            _ => None,
        })
        .collect()
}

/// Count of day cells flagged as the current day for assistive technology.
fn current_flags(arena: &UiArena) -> usize {
    arena
        .nodes
        .iter()
        .filter(|n| n.accessible.as_ref().is_some_and(|a| a.current))
        .count()
}

fn build_calendar(cal: Calendar) -> UiArena {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let root = cal.build(&mut arena, &theme);
    arena.root_node = Some(root);
    arena
}

fn day_base() -> u64 {
    eayui_core::indexed(CalMsg::Day)
}

#[test]
fn min_and_max_date_disable_days_outside_the_range() {
    // April 2026: 30 days, selectable window is the 5th through the 20th.
    let arena = build_calendar(
        Calendar::new(2026, 4)
            .min_date(Some(CalendarDate::new(2026, 4, 5)))
            .max_date(Some(CalendarDate::new(2026, 4, 20)))
            .on_select_day(CalMsg::Day),
    );
    assert_eq!(
        clickable_days(&arena, day_base()),
        (5..=20).collect::<Vec<u32>>()
    );
}

#[test]
fn disabled_when_rule_blocks_matching_days() {
    fn weekend(d: CalendarDate) -> bool {
        matches!(weekday_of_day(d.year, d.month, d.day), 0 | 6)
    }
    // April 2026 starts on Wednesday, so Saturday the 4th and Sunday the 5th are weekends.
    let arena = build_calendar(
        Calendar::new(2026, 4)
            .disabled_when(weekend)
            .on_select_day(CalMsg::Day),
    );
    let days = clickable_days(&arena, day_base());
    assert!(!days.contains(&4), "Saturday must be disabled");
    assert!(!days.contains(&5), "Sunday must be disabled");
    assert!(days.contains(&6), "Monday must stay selectable");
    assert_eq!(days.len(), 30 - 8, "eight weekend days in April 2026");
}

#[test]
fn date_picker_forwards_min_date_to_its_calendar() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let root = DatePicker::new(2026, 4)
        .open(true)
        .min_date(Some(CalendarDate::new(2026, 4, 10)))
        .on_select_day(CalMsg::Day)
        .build(&mut arena, &theme);
    arena.root_node = Some(root);
    assert_eq!(
        clickable_days(&arena, day_base()),
        (10..=30).collect::<Vec<u32>>()
    );
}

#[test]
fn first_day_of_week_rotates_weekday_labels() {
    let default = texts(&build_calendar(Calendar::new(2026, 4)));
    let monday = texts(&build_calendar(
        Calendar::new(2026, 4).first_day_of_week(Some(FirstDayOfWeek::Monday)),
    ));
    let sun_first = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];
    let mon_first = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];
    assert!(
        default.windows(7).any(|w| w == sun_first),
        "default grid starts on Sunday"
    );
    assert!(
        monday.windows(7).any(|w| w == mon_first),
        "Monday-first grid rotates labels"
    );
}

#[test]
fn iso_week_of_follows_iso_8601() {
    // 2025-01-01 is a Wednesday in ISO week 1 of 2025.
    assert_eq!(iso_week_of(2025, 1, 1), 1);
    // 2024-12-30 is a Monday that begins ISO week 1 of 2025.
    assert_eq!(iso_week_of(2024, 12, 30), 1);
    // 2021-01-03 is a Sunday that still belongs to ISO week 53 of 2020.
    assert_eq!(iso_week_of(2021, 1, 3), 53);
    // 2026 has 53 ISO weeks because it starts on a Thursday.
    assert_eq!(iso_week_of(2026, 12, 31), 53);
}

#[test]
fn iso_week_numbers_change_the_week_column() {
    // 2027-01-01 is a Friday: ISO week 53 of 2026, but the US rule says week 1.
    let us = texts(&build_calendar(
        Calendar::new(2027, 1).show_week_numbers(true),
    ));
    let iso = texts(&build_calendar(
        Calendar::new(2027, 1)
            .show_week_numbers(true)
            .iso_week_numbers(true),
    ));
    assert!(iso.iter().any(|t| t == "53"), "ISO first row shows week 53");
    assert!(
        !us.iter().any(|t| t == "53"),
        "US rule does not show week 53"
    );
}

#[test]
fn today_date_highlights_only_its_own_month() {
    let today = Some(CalendarDate::new(2026, 3, 15));
    let april = build_calendar(
        Calendar::new(2026, 4)
            .today_date(today)
            .on_select_day(CalMsg::Day),
    );
    let march = build_calendar(
        Calendar::new(2026, 3)
            .today_date(today)
            .on_select_day(CalMsg::Day),
    );
    assert_eq!(
        current_flags(&april),
        0,
        "April must not highlight March 15"
    );
    assert_eq!(
        current_flags(&march),
        1,
        "March highlights exactly the 15th"
    );
}
