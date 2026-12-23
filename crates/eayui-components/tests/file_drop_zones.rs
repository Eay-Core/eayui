//! Files dragged over a window with two drop areas (#272).

use eayui_components::Dropzone;
use eayui_core::{
    AccessRole, DroppedFile, EayApp, EayTheme, Message, NodeId, TestHarness, UiArena, div,
};

const IMAGES: u64 = 1;
const SOUNDS: u64 = 2;

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Msg {
    Browse(u64),
}
impl Message for Msg {}

#[derive(Default)]
struct App {
    theme: EayTheme,
    covered: bool,
    /// Puts the areas in the other order while files hover.
    swaps_on_hover: bool,
    received: Vec<(Option<u64>, String, (f32, f32))>,
}

impl EayApp for App {
    type Msg = Msg;

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn on_file_drop_in(&mut self, zone: Option<u64>, file: DroppedFile, pos: (f32, f32)) {
        self.received.push((zone, file.name().to_string(), pos));
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let mut children = [(IMAGES, "Images"), (SOUNDS, "Sounds")]
            .map(|(zone, title)| {
                Dropzone::new(title, Msg::Browse(zone))
                    .zone(zone)
                    .build(arena, theme)
            })
            .to_vec();
        if self.swaps_on_hover && arena.files_hovering {
            children.reverse();
        }
        if self.covered {
            let cover = div()
                .absolute()
                .inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0));
            children.push(cover.z_index(100).blocks_pointer().build(arena));
        }
        div()
            .col()
            .w(400.0)
            .h(700.0)
            .gap(40.0)
            .children(children)
            .build(arena)
    }
}

/// Centre of a drop area, and whether it is highlighted.
fn zone(h: &TestHarness<App>, title: &str) -> ((f32, f32), bool) {
    let id = h
        .find_by_role_and_label(AccessRole::Button, title)
        .expect("drop area");
    let b = h.node_bounds(id).expect("bounds");
    let normal = h.app().theme.colors.surface;
    (
        (b.x + b.width / 2.0, b.y + b.height / 2.0),
        h.arena().nodes[id].style.bg != Some(normal),
    )
}

#[test]
fn only_the_area_under_the_files_highlights_and_receives_them() {
    let mut h = TestHarness::new(App::default());
    let ((x, y), _) = zone(&h, "Sounds");
    h.hover_files(x, y);
    assert_eq!(h.arena().files_hover_pos, Some((x, y)));
    assert!(zone(&h, "Sounds").1);
    assert!(!zone(&h, "Images").1);

    let ((ix, iy), _) = zone(&h, "Images");
    h.hover_files(ix, iy);
    assert!(zone(&h, "Images").1);
    assert!(!zone(&h, "Sounds").1);

    h.drop_file(DroppedFile::from_bytes_raw("a.png", vec![]), ix, iy);
    h.drop_file(DroppedFile::from_bytes_raw("b.txt", vec![]), 900.0, 600.0);
    assert_eq!(
        h.app().received,
        [
            (Some(IMAGES), "a.png".to_string(), (ix, iy)),
            (None, "b.txt".to_string(), (900.0, 600.0)),
        ]
    );
    assert!(!h.arena().files_hovering && !zone(&h, "Images").1);
}

#[test]
fn an_overlay_hides_the_areas_below_it() {
    let mut h = TestHarness::new(App {
        covered: true,
        ..App::default()
    });
    let ((x, y), _) = zone(&h, "Images");
    h.hover_files(x, y);
    assert!(!zone(&h, "Images").1);
    h.leave_files();
    assert!(!h.arena().files_hovering);
}

#[test]
fn the_highlight_follows_a_layout_change_under_still_files() {
    let mut h = TestHarness::new(App {
        swaps_on_hover: true,
        ..App::default()
    });
    let ((x, y), _) = zone(&h, "Images");
    h.hover_files(x, y);
    assert!(zone(&h, "Sounds").1 && !zone(&h, "Images").1);
    h.drop_file(DroppedFile::from_bytes_raw("a.wav", vec![]), x, y);
    assert_eq!(h.app().received[0].0, Some(SOUNDS));
}
