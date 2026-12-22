//! Integration tests for #212 (part 2: cross-month ranges, two-month view, hover preview,
//! real month/year dropdown lists, `DateRangePicker` built on `Calendar`) and #222 (`DateTimePicker`).

use eayui_components::{
    Calendar, CalendarDate, DatePicker, DateRangePicker, DateTimePicker, DateTimeValue,
    format_calendar_date_range, parse_date_time, time_slots,
};
use eayui_core::element::NodeKind;
use eayui_core::{AccessRole, EayTheme, Message, UiArena};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Msg {
    Prev,
    Next,
    Day(usize),
    Day2(usize),
    Month(usize),
    Year(usize),
    Time(usize),
}
impl Message for Msg {}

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

#[test]
fn cross_month_range_highlights_edges_and_span_across_months() {
    let theme = EayTheme::dark();
    let range = Some((
        CalendarDate::new(2026, 3, 28),
        CalendarDate::new(2026, 4, 3),
    ));

    // March 2026: day 28 is selected edge.
    let mut arena_mar = UiArena::default();
    let root = Calendar::new(2026, 3)
        .selected_date_range(range)
        .on_select_day(Msg::Day)
        .build(&mut arena_mar, &theme);
    arena_mar.root_node = Some(root);
    let selected_mar: Vec<_> = arena_mar
        .nodes
        .iter()
        .filter_map(|n| n.accessible.as_ref())
        .filter(|a| a.selected == Some(true))
        .map(|a| a.label.clone())
        .collect();
    assert_eq!(selected_mar, vec!["Saturday, March 28, 2026"]);

    // April 2026: day 3 is selected edge.
    let mut arena_apr = UiArena::default();
    let root2 = Calendar::new(2026, 4)
        .selected_date_range(range)
        .on_select_day(Msg::Day)
        .build(&mut arena_apr, &theme);
    arena_apr.root_node = Some(root2);
    let selected_apr: Vec<_> = arena_apr
        .nodes
        .iter()
        .filter_map(|n| n.accessible.as_ref())
        .filter(|a| a.selected == Some(true))
        .map(|a| a.label.clone())
        .collect();
    assert_eq!(selected_apr, vec!["Friday, April 3, 2026"]);
}

#[test]
fn two_month_date_range_picker_renders_both_months_and_formats_cross_month_summary() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let start = CalendarDate::new(2026, 3, 28);
    let end = CalendarDate::new(2026, 4, 3);
    let root = DateRangePicker::new(2026, 3, Msg::Day, Msg::Prev, Msg::Next)
        .date_range(Some(start), Some(end))
        .two_months(true)
        .on_second_month_day(Msg::Day2)
        .min_date(Some(CalendarDate::new(2026, 3, 10)))
        .build(&mut arena, &theme);
    arena.root_node = Some(root);

    let all_text = texts(&arena);
    assert!(all_text.iter().any(|t| t == "March 2026"));
    assert!(all_text.iter().any(|t| t == "April 2026"));
    assert!(
        all_text
            .iter()
            .any(|t| t == &format_calendar_date_range(Some(start), Some(end)))
    );
}

#[test]
fn calendar_month_and_year_pills_open_real_lists() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();

    // First build: menus closed, find the Month and Year ComboBox toggle actions.
    let _ = Calendar::new(2026, 4)
        .year_range(2024, 2028)
        .on_select_month(Msg::Month)
        .on_select_year(Msg::Year)
        .build(&mut arena, &theme);

    let month_toggle = arena
        .nodes
        .iter()
        .find(|n| {
            n.accessible
                .as_ref()
                .is_some_and(|a| a.label.starts_with("Month:"))
        })
        .and_then(|n| n.on_click)
        .expect("month pill has toggle action");
    let year_toggle = arena
        .nodes
        .iter()
        .find(|n| {
            n.accessible
                .as_ref()
                .is_some_and(|a| a.label.starts_with("Year:"))
        })
        .and_then(|n| n.on_click)
        .expect("year pill has toggle action");

    // Toggle both menus open in arena auto-state.
    arena.auto_state_action(month_toggle);
    arena.auto_state_action(year_toggle);
    arena.clear();

    let _ = Calendar::new(2026, 4)
        .year_range(2024, 2028)
        .on_select_month(Msg::Month)
        .on_select_year(Msg::Year)
        .build(&mut arena, &theme);

    let all_text = texts(&arena);
    assert!(all_text.iter().any(|t| t == "January"));
    assert!(all_text.iter().any(|t| t == "December"));
    assert!(all_text.iter().any(|t| t == "2024"));
    assert!(all_text.iter().any(|t| t == "2028"));
}

#[test]
fn date_picker_two_months_hover_preview_runs_cleanly() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let root = DatePicker::new(2026, 3)
        .open(true)
        .two_months(true)
        .range_start(Some(CalendarDate::new(2026, 3, 28)))
        .hover_date(Some(CalendarDate::new(2026, 4, 3)))
        .on_select_day(Msg::Day)
        .on_second_month_day(Msg::Day2)
        .build(&mut arena, &theme);
    arena.root_node = Some(root);
    let all_text = texts(&arena);
    assert!(all_text.iter().any(|t| t == "March 2026"));
    assert!(all_text.iter().any(|t| t == "April 2026"));
}

#[test]
fn date_time_value_formats_and_parses_12h_24h_seconds_and_timezone() {
    let dt = DateTimeValue::new(CalendarDate::new(2026, 4, 15), 14, 30)
        .with_second(45)
        .with_utc_offset_minutes(420);
    assert_eq!(dt.format(true, true), "2026-04-15 14:30:45 +07:00");
    assert_eq!(dt.format(false, false), "2026-04-15 02:30 PM +07:00");

    assert_eq!(parse_date_time("2026-04-15 14:30:45 +07:00", 0), Some(dt));
    assert_eq!(
        parse_date_time("2026-04-15 02:30 PM", 0),
        Some(DateTimeValue::new(CalendarDate::new(2026, 4, 15), 14, 30))
    );
    assert_eq!(time_slots(30).len(), 48);
    assert_eq!(time_slots(15).len(), 96);
}

#[test]
fn date_time_picker_opens_calendar_and_time_list_with_bounds_and_range_mode() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    let d = CalendarDate::new(2026, 4, 15);
    let val = DateTimeValue::new(d, 10, 0).with_utc_offset_minutes(0);
    let min = DateTimeValue::new(d, 9, 0);
    let max = DateTimeValue::new(d, 17, 0);

    let root = DateTimePicker::new(2026, 4)
        .value(Some(val))
        .min_datetime(Some(min))
        .max_datetime(Some(max))
        .minute_step(60)
        .use_24h(true)
        .open(true)
        .on_select_day(Msg::Day)
        .on_select_time(Msg::Time)
        .build(&mut arena, &theme);
    arena.root_node = Some(root);

    let all_text = texts(&arena);
    assert!(all_text.iter().any(|t| t == "April 2026"));
    assert!(all_text.iter().any(|t| t == "09:00"));
    assert!(all_text.iter().any(|t| t == "17:00"));

    // 08:00 is before min_datetime -> disabled; 10:00 is selected.
    let slot_08 = arena
        .nodes
        .iter()
        .filter_map(|n| n.accessible.as_ref())
        .find(|a| a.role == AccessRole::MenuItem && a.label == "08:00")
        .expect("08:00 slot present");
    assert!(slot_08.disabled);

    let slot_10 = arena
        .nodes
        .iter()
        .filter_map(|n| n.accessible.as_ref())
        .find(|a| a.role == AccessRole::MenuItem && a.label == "10:00")
        .expect("10:00 slot present");
    assert!(!slot_10.disabled);
    assert_eq!(slot_10.selected, Some(true));

    // Range mode formats both ends.
    let mut arena2 = UiArena::default();
    let end = DateTimeValue::new(CalendarDate::new(2026, 4, 16), 15, 30);
    let _ = DateTimePicker::new(2026, 4)
        .range_mode(true)
        .value_range(Some((val, end)))
        .build(&mut arena2, &theme);
    let t2 = texts(&arena2);
    assert!(
        t2.iter()
            .any(|t| t.contains("2026-04-15 10:00 Z") && t.contains("2026-04-16 15:30 Z"))
    );
}
