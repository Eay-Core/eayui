//! Long `Breadcrumb` trails collapse into a menu instead of wrapping (#284).

use eayui_components::{Breadcrumb, BreadcrumbItem, Button, Navbar};
use eayui_core::{AccessRole, EayApp, EayTheme, Message, NodeId, TestHarness, UiArena, div};

const NAMES: [&str; 8] = [
    "Home", "Projects", "Company", "Archive", "Reports", "Year", "Quarter", "Final",
];

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct Go(usize);
impl Message for Go {}

struct App {
    theme: EayTheme,
    trail: Vec<String>,
    width: f32,
    max_items: Option<usize>,
    went: Option<usize>,
}

impl EayApp for App {
    type Msg = Go;

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn update(&mut self, Go(idx): Go) {
        self.went = Some(idx);
        self.trail.truncate(idx + 1);
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let last = self.trail.len() - 1;
        let items = self.trail.iter().enumerate().map(|(i, name)| {
            if i == last {
                BreadcrumbItem::current(name.as_str())
            } else {
                BreadcrumbItem::link(name.as_str(), Go(i))
            }
        });
        let mut trail = Breadcrumb::new(items);
        trail = match self.max_items {
            Some(n) => trail.max_items(n),
            None => trail.one_line(),
        };
        let trail = trail.build(arena, theme);
        let save = Button::new("Save").build(arena, theme);
        let bar = Navbar::new()
            .left([trail])
            .right([save])
            .build(arena, theme);
        div().col().w(self.width).child(bar).build(arena)
    }
}

fn harness(names: &[&str], width: f32, max_items: Option<usize>) -> TestHarness<App> {
    let app = App {
        theme: EayTheme::dark(),
        trail: names.iter().map(ToString::to_string).collect(),
        width,
        max_items,
        went: None,
    };
    let mut h = TestHarness::with_size(app, 1200.0, 600.0);
    settle(&mut h);
    h
}

/// Renders until nothing asks for another frame.
fn settle(h: &mut TestHarness<App>) {
    for _ in 0..20 {
        h.advance(0.05);
        if !h.arena().wants_continuous_frame {
            return;
        }
    }
    panic!("the trail never settles");
}

fn links(h: &TestHarness<App>) -> Vec<String> {
    let label = |id: NodeId| h.arena().accessible(id).expect("link").label.to_string();
    h.find_by_role(AccessRole::Link)
        .into_iter()
        .map(label)
        .collect()
}

/// Every segment is inside the room next to the button, and one line high.
fn assert_fits(h: &TestHarness<App>) {
    let save = h
        .find_by_role_and_label(AccessRole::Button, "Save")
        .expect("button");
    let save = h.node_bounds(save).expect("bounds");
    assert!(save.x + save.width <= h.app().width + 0.5, "{save:?}");
    for id in h.find_by_role(AccessRole::Link) {
        let b = h.node_bounds(id).expect("bounds");
        assert!(b.x + b.width <= save.x + 0.5, "{b:?} runs into {save:?}");
        assert!(b.height < 32.0, "one line: {b:?}");
    }
}

#[test]
fn one_line_hides_only_the_segments_that_do_not_fit() {
    let mut h = harness(&NAMES, 1100.0, None);
    assert_eq!(links(&h), NAMES);

    let mut shown = NAMES.len();
    for width in [560.0, 420.0, 300.0, 200.0] {
        h.app_mut().width = width;
        settle(&mut h);
        let now = links(&h);
        assert!(now.len() < shown, "{width}: {now:?}");
        assert_eq!(
            (now[0].as_str(), now.last().unwrap().as_str()),
            ("Home", "Final")
        );
        assert_eq!(
            now[1..],
            NAMES[NAMES.len() + 1 - now.len()..],
            "the last ones stay"
        );
        assert_fits(&h);
        shown = now.len();
        if shown == 2 {
            break;
        }
    }

    h.app_mut().width = 1100.0;
    settle(&mut h);
    assert_eq!(links(&h), NAMES, "they come back when there is room");
}

#[test]
fn a_very_long_name_is_cut_to_the_room_there_is() {
    let long = "a-folder-name-that-is-much-longer-than-the-window-is-wide-2026";
    for names in [&["Home", "Projects", long][..], &[long][..]] {
        let h = harness(names, 320.0, None);
        assert_fits(&h);
        assert_eq!(
            links(&h).last().unwrap(),
            long,
            "screen readers get all of it"
        );
    }
}

#[test]
fn hidden_segments_are_in_a_menu_that_closes_after_a_choice() {
    let mut h = harness(&NAMES, 1100.0, Some(3));
    assert_eq!(links(&h), ["Home", "Quarter", "Final"]);
    assert!(h.find_by_label("Archive").is_none());

    assert!(h.click("Show hidden items"));
    h.advance(1.0);
    let entry = h.find_by_role_and_label(AccessRole::MenuItem, "Archive");
    assert!(entry.is_some(), "screen readers reach the hidden items");
    assert!(h.click("Archive"));
    h.advance(1.0);
    assert_eq!(h.app().went, Some(3));
    assert_eq!(links(&h), ["Home", "Company", "Archive"]);
    assert!(
        h.find_by_role(AccessRole::MenuItem).is_empty(),
        "menu is closed"
    );
}
