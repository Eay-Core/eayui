use super::*;
use crate::Button;

#[test]
fn action_primitives_should_build_cleanly() {
    let mut arena = UiArena::default();
    let t = EayTheme::dark();

    let b1 = Button::new("Left").build(&mut arena, &t);
    let b2 = Button::new("Right").build(&mut arena, &t);
    let bg = ButtonGroup::new([b1, b2]).build(&mut arena, &t);
    assert_eq!(arena.nodes[bg].children.len(), 3);

    let chips = Chips::new([
        ChipItem::new("Rust", true)
            .on_click(Action::from_id(1))
            .on_remove(Action::from_id(2)),
        ChipItem::new("WGPU", false).on_click(Action::from_id(3)),
    ])
    .build(&mut arena, &t);
    assert_eq!(arena.nodes[chips].children.len(), 2);

    let st = Status::new("All systems operational", StatusKind::Online).build(&mut arena, &t);
    assert!(!arena.wants_continuous_frame, "Online is a resting state");
    assert_eq!(arena.nodes[st].children.len(), 2);

    let tb = Toolbar::new([st]).build(&mut arena, &t);
    assert_eq!(arena.nodes[tb].children.len(), 1);

    let ms = MultiSelect::new(
        [
            MultiSelectOption::new("Metal", true, Action::from_id(4)),
            MultiSelectOption::new("Vulkan", false, Action::from_id(5)),
        ],
        true,
        Action::from_id(6),
    )
    .build(&mut arena, &t);
    assert_eq!(arena.nodes[ms].children.len(), 3);

    let dz = Dropzone::new("Drop assets here", Action::from_id(7)).build(&mut arena, &t);
    assert_eq!(arena.nodes[dz].children.len(), 4);
}

#[test]
fn dropzone_highlights_while_files_hover() {
    let t = EayTheme::dark();
    let mut idle = UiArena::default();
    let idle_dz = Dropzone::new("Drop here", Action::from_id(7)).build(&mut idle, &t);

    let mut hovering = UiArena::default();
    hovering.files_hovering = true;
    let hover_dz = Dropzone::new("Drop here", Action::from_id(7)).build(&mut hovering, &t);

    assert_ne!(
        idle.nodes[idle_dz].style.bg,
        hovering.nodes[hover_dz].style.bg
    );
}

#[test]
fn building_status_should_pulse_unless_motion_is_reduced() {
    let mut arena = UiArena::default();
    let t = EayTheme::dark();
    Status::new("Building", StatusKind::Building).build(&mut arena, &t);
    assert!(arena.wants_continuous_frame);
    arena.clear();
    arena.reduced_motion = true;
    Status::new("Building", StatusKind::Building).build(&mut arena, &t);
    crate::Skeleton::new(80.0, 12.0).build(&mut arena, &t);
    assert!(!arena.wants_continuous_frame);
}
