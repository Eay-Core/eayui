//! Sliding thumbs and the press effect, driven with real pointer and touch events: what a
//! drag selects, that a held thumb grows, and that everything comes back to rest.

use eayui_components::{
    BottomNavItem, Button, Checkbox, FabDialItem, FloatingActionButton, FloatingTabBar, IconKind,
    RangeSlider, SegmentOption, SegmentedControl, Slider, Switch,
};
use eayui_core::{
    AUTO_ACTION, AccessRole, Action, EayApp, EayTheme, InputEvent, Message, NodeId, PointerButton,
    Rect, TestHarness, TouchPhaseKind, UiArena, div,
};

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Msg {
    Wifi,
    Tab(usize),
    Save,
}
impl Message for Msg {}

struct App {
    theme: EayTheme,
    wifi: bool,
    toggles: usize,
    tab: usize,
    saved: usize,
}

impl EayApp for App {
    type Msg = Msg;
    fn theme(&self) -> &EayTheme {
        &self.theme
    }
    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Wifi => (self.wifi, self.toggles) = (!self.wifi, self.toggles + 1),
            Msg::Tab(i) => self.tab = i,
            Msg::Save => self.saved += 1,
        }
    }
    fn view(&self, arena: &mut UiArena, t: &EayTheme) -> NodeId {
        let tabs = ["Day", "Week", "Month"];
        let rows = [
            Switch::new("Wi-Fi", self.wifi)
                .on_click(Msg::Wifi)
                .build(arena, t),
            SegmentedControl::new(
                tabs.iter()
                    .enumerate()
                    .map(|(i, l)| SegmentOption::new(l, Msg::Tab(i))),
                self.tab,
            )
            .build(arena, t),
            Button::new("Save").on_click(Msg::Save).build(arena, t),
            Slider::new(50.0, 0.0, 100.0)
                .show_value(false)
                .build(arena, t),
            RangeSlider::new(20.0, 80.0, 0.0, 100.0)
                .show_value(false)
                .build(arena, t),
            Checkbox::from_bool(false).label("Agree").build(arena, t),
            FloatingTabBar::new(
                ["Home", "Search", "You"]
                    .map(|l| BottomNavItem::new(l, IconKind::Home, Action::from_id(AUTO_ACTION))),
                0,
            )
            .glass(true)
            .build(arena, t),
            FloatingActionButton::new(IconKind::Plus, Msg::Save)
                .glass(true)
                .speed_dial(
                    self.saved % 2 == 1,
                    [FabDialItem::new("Photo", IconKind::Image, Msg::Wifi)],
                )
                .build(arena, t),
        ];
        // Room below, so a finger has something to scroll.
        let tail = div().h(900.0).w(10.0).shrink_0().build(arena);
        div()
            .col()
            .items_start()
            .gap(24.0)
            .p(40.0)
            .w_full()
            .h_full()
            .scroll_y(5)
            .children(rows)
            .child(tail)
            .build(arena)
    }
}

fn harness() -> TestHarness<App> {
    let mut h = TestHarness::with_size(
        App {
            theme: EayTheme::dark(),
            wifi: false,
            toggles: 0,
            tab: 0,
            saved: 0,
        },
        600.0,
        800.0,
    );
    h.render();
    h.render();
    h
}

fn node(h: &TestHarness<App>, role: AccessRole, label: &str) -> NodeId {
    h.find_by_role_and_label(role, label)
        .unwrap_or_else(|| panic!("no {label}"))
}

fn at(h: &TestHarness<App>, role: AccessRole, label: &str) -> Rect {
    h.node_bounds(node(h, role, label)).unwrap()
}

fn center(b: Rect) -> (f32, f32) {
    (b.x + b.width * 0.5, b.y + b.height * 0.5)
}

fn press(h: &mut TestHarness<App>, (x, y): (f32, f32)) {
    h.send(InputEvent::PointerMove { x, y });
    h.send(InputEvent::PointerDown {
        button: PointerButton::Left,
    });
    h.advance(0.3);
}

fn drag_to(h: &mut TestHarness<App>, (x, y): (f32, f32)) {
    h.send(InputEvent::PointerMove { x, y });
    h.advance(0.3);
}

fn touch(h: &mut TestHarness<App>, phase: TouchPhaseKind, (x, y): (f32, f32)) {
    h.send(InputEvent::Touch { id: 1, phase, x, y });
    h.render();
}

fn release(h: &mut TestHarness<App>) {
    h.send(InputEvent::PointerUp {
        button: PointerButton::Left,
    });
    for _ in 0..60 {
        h.advance(0.05);
    }
}

/// Knob of the switch: the only child of its track.
fn knob(h: &TestHarness<App>) -> Rect {
    let row = node(h, AccessRole::Switch, "Wi-Fi");
    let track = h.arena().nodes[row].children[0];
    let knob = h.arena().nodes[track].children[0];
    h.node_bounds(knob).unwrap()
}

#[test]
fn a_held_switch_grows_and_a_tap_still_toggles_it() {
    let mut h = harness();
    let rest = knob(&h);
    let p = center(rest);
    press(&mut h, p);
    assert!(knob(&h).width > rest.width * 1.15, "{:?}", knob(&h));
    release(&mut h);
    assert!(h.app().wifi);
    let on = knob(&h);
    assert_eq!((on.width, on.height), (rest.width, rest.height));
    assert!(on.x > rest.x + 8.0);
    assert!(!h.arena().has_pending_motion());
}

#[test]
fn a_dragged_switch_takes_the_side_it_is_let_go_on() {
    let mut h = harness();
    let p = center(knob(&h));
    // Across and back again: nothing changes, although the release is over the switch.
    press(&mut h, p);
    drag_to(&mut h, (p.0 + 30.0, p.1));
    drag_to(&mut h, (p.0 + 5.0, p.1));
    release(&mut h);
    assert_eq!((h.app().wifi, h.app().toggles), (false, 0));
    // Far past its end and off the control: on, once.
    press(&mut h, p);
    drag_to(&mut h, (p.0 + 300.0, p.1 + 60.0));
    release(&mut h);
    assert_eq!((h.app().wifi, h.app().toggles), (true, 1));
}

#[test]
fn a_press_that_leaves_a_button_is_still_cancelled() {
    let mut h = harness();
    let b = at(&h, AccessRole::Button, "Save");
    press(&mut h, center(b));
    let held = at(&h, AccessRole::Button, "Save");
    assert!(held.width > b.width + 3.0 && held.height > b.height + 3.0);
    drag_to(&mut h, (b.x + 400.0, b.y));
    let pulled = at(&h, AccessRole::Button, "Save");
    assert!(
        center(pulled).0 > center(b).0 + 2.0,
        "it leans to the pointer"
    );
    release(&mut h);
    assert_eq!(h.app().saved, 0);
    assert_eq!(at(&h, AccessRole::Button, "Save"), b);
    let (x, y) = center(b);
    h.click_at(x, y);
    assert_eq!(h.app().saved, 1);
}

#[test]
fn dragging_a_segment_selects_the_one_under_the_pointer() {
    let mut h = harness();
    let (day, month) = (
        center(at(&h, AccessRole::Button, "Day")),
        center(at(&h, AccessRole::Button, "Month")),
    );
    press(&mut h, day);
    drag_to(&mut h, month);
    assert_eq!(h.app().tab, 0, "selection waits for the release");
    release(&mut h);
    assert_eq!(h.app().tab, 2);
    press(&mut h, month);
    drag_to(&mut h, (day.0 - 200.0, day.1 + 80.0));
    release(&mut h);
    assert_eq!(h.app().tab, 0);
}

#[test]
fn a_finger_slides_a_switch_sideways_but_scrolls_the_page_down() {
    let mut h = harness();
    let p = center(knob(&h));
    touch(&mut h, TouchPhaseKind::Started, p);
    touch(&mut h, TouchPhaseKind::Moved, (p.0 + 12.0, p.1 + 1.0));
    touch(&mut h, TouchPhaseKind::Moved, (p.0 + 25.0, p.1 + 40.0));
    touch(&mut h, TouchPhaseKind::Ended, (p.0 + 25.0, p.1 + 40.0));
    assert_eq!((h.app().wifi, h.app().toggles), (true, 1));

    let p = center(knob(&h));
    touch(&mut h, TouchPhaseKind::Started, p);
    touch(&mut h, TouchPhaseKind::Moved, (p.0 + 1.0, p.1 - 40.0));
    touch(&mut h, TouchPhaseKind::Ended, (p.0 + 1.0, p.1 - 40.0));
    assert_eq!(h.app().toggles, 1);
    assert!(h.arena().scroll_offsets.get(&5).is_some_and(|y| *y > 10.0));
}

#[test]
fn a_slider_thumb_grows_while_dragged_and_gives_past_the_end() {
    let mut h = harness();
    let rail = at(&h, AccessRole::Slider, "Slider");
    let thumb = |h: &TestHarness<App>| {
        let rail = node(h, AccessRole::Slider, "Slider");
        h.node_bounds(h.arena().nodes[rail].children[1]).unwrap()
    };
    let rest = thumb(&h);
    press(&mut h, center(rail));
    assert!(thumb(&h).width > rest.width * 1.2);
    drag_to(&mut h, (rail.x + rail.width + 80.0, rail.y + 5.0));
    let past = center(thumb(&h)).0;
    release(&mut h);
    let end = center(thumb(&h)).0;
    assert!(past > end + 2.0 && past < end + 14.0, "{past} vs {end}");
    assert_eq!(thumb(&h).width, rest.width);
}

#[test]
fn grabbing_a_range_thumb_moves_that_thumb_along_the_rail() {
    let mut h = harness();
    let rail = at(&h, AccessRole::Slider, "Range slider");
    let (lo, hi) = (
        at(&h, AccessRole::Slider, "Minimum"),
        at(&h, AccessRole::Slider, "Maximum"),
    );
    press(&mut h, center(lo));
    assert!((center(at(&h, AccessRole::Slider, "Minimum")).0 - center(lo).0).abs() < 8.0);
    drag_to(&mut h, (rail.x + rail.width * 0.5, rail.y + 8.0));
    release(&mut h);
    let moved = center(at(&h, AccessRole::Slider, "Minimum")).0;
    assert!(
        (moved - (rail.x + rail.width * 0.5)).abs() < 8.0,
        "{moved} in {rail:?}"
    );
    assert_eq!(at(&h, AccessRole::Slider, "Maximum"), hi);
}

#[test]
fn the_box_of_a_checkbox_swells_when_its_row_is_pressed() {
    let mut h = harness();
    let row = node(&h, AccessRole::CheckBox, "Agree");
    let size = |h: &TestHarness<App>| h.node_bounds(h.arena().nodes[row].children[0]).unwrap();
    let rest = size(&h);
    let b = at(&h, AccessRole::CheckBox, "Agree");
    press(&mut h, (b.x + b.width - 3.0, b.y + b.height * 0.5));
    assert!(size(&h).width > rest.width + 1.0);
}

#[test]
fn a_click_or_tap_in_the_middle_of_a_checkbox_toggles_it() {
    let mut h = harness();
    let state = |h: &TestHarness<App>| {
        let row = node(h, AccessRole::CheckBox, "Agree");
        h.arena().nodes[row].accessible.as_ref().unwrap().checked
    };
    let row = node(&h, AccessRole::CheckBox, "Agree");
    let middle = center(h.node_bounds(h.arena().nodes[row].children[0]).unwrap());
    let off = state(&h);
    press(&mut h, middle);
    release(&mut h);
    let on = state(&h);
    assert_ne!(off, on);
    touch(&mut h, TouchPhaseKind::Started, middle);
    touch(&mut h, TouchPhaseKind::Ended, middle);
    assert_eq!(state(&h), off);
}

#[test]
fn reduced_motion_keeps_every_control_at_its_size() {
    let theme = EayTheme::dark();
    let mut arena = UiArena::default();
    arena.reduced_motion = true;
    let mut width = |held: bool| {
        arena.clear();
        arena.active_action = held.then_some(3);
        let id = Switch::new("", false)
            .on_click(Action::from_id(3))
            .build(&mut arena, &theme);
        let track = arena.nodes[id].children[0];
        arena.step_animations(0.05);
        arena.nodes[arena.nodes[track].children[0]].style.width
    };
    assert_eq!(width(false), width(true));
}

#[test]
fn a_dragged_tab_selection_lifts_and_lands_on_the_tab_below_it() {
    let mut h = harness();
    let tab = |h: &TestHarness<App>, l: &str| center(at(h, AccessRole::Tab, l));
    let selected = |h: &TestHarness<App>, l: &str| {
        let id = node(h, AccessRole::Tab, l);
        h.arena().nodes[id].accessible.as_ref().unwrap().selected
    };
    let lens = |h: &TestHarness<App>| {
        let blob =
            |n: &&eayui_core::UiNode| n.style.liquid_glass.as_ref().is_some_and(|g| g.blur == 0.0);
        h.arena().nodes.iter().find(blob).map(|n| n.computed_bounds)
    };
    assert_eq!(selected(&h, "Home"), Some(true));
    assert!(lens(&h).is_none());
    let (home, you) = (tab(&h, "Home"), tab(&h, "You"));
    press(&mut h, home);
    drag_to(&mut h, you);
    assert!(lens(&h).is_some_and(|b| b.height > 70.0 && (center(b).0 - you.0).abs() < 6.0));
    release(&mut h);
    assert_eq!(selected(&h, "You"), Some(true));
    assert!(lens(&h).is_none());
    assert!(!h.arena().has_pending_motion());
}

#[test]
fn a_glass_speed_dial_splits_into_drops_and_runs_back() {
    let mut h = harness();
    let drops = |h: &TestHarness<App>| {
        let nodes = &h.arena().nodes;
        let drops = nodes.iter().filter(|n| n.style.glass_drop.is_some());
        let fuse = nodes.iter().find_map(|n| n.style.glass_fuse).unwrap();
        (drops.count(), fuse)
    };
    assert_eq!(drops(&h), (1, 0.0));
    let open = |h: &mut TestHarness<App>| {
        let p = center(at(h, AccessRole::Button, "Floating action"));
        h.click_at(p.0, p.1);
        h.advance(0.05);
        h.advance(0.05);
    };
    open(&mut h);
    let (count, fuse) = drops(&h);
    assert!(count == 2 && fuse > 10.0, "still one body: {fuse}");
    (0..60).for_each(|_| h.advance(0.05));
    assert_eq!(drops(&h), (2, 0.0));
    let p = center(at(&h, AccessRole::Button, "Photo"));
    h.click_at(p.0, p.1);
    assert_eq!(h.app().toggles, 1);
    open(&mut h);
    (0..60).for_each(|_| h.advance(0.05));
    assert_eq!(drops(&h), (1, 0.0));
}
