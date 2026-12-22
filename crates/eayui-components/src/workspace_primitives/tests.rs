use super::*;
use eayui_core::Action;
use eayui_core::{EayTheme, Rgba, UiArena, text};

#[test]
fn sheet_should_support_all_four_sides_and_scrim_dismissal() {
    let mut arena = UiArena::default();
    let t = EayTheme::dark();
    for side in [
        SheetSide::Left,
        SheetSide::Right,
        SheetSide::Top,
        SheetSide::Bottom,
    ] {
        let child = text(&mut arena, "Body", t.colors.text, 13.0);
        let node = Sheet::new("Inspector", Action::from_id(42))
            .side(side)
            .description("Slide-over panel")
            .child(child)
            .build(&mut arena, &t);
        assert!(arena.nodes[node].style.position_absolute);
        assert_eq!(arena.nodes[node].style.z_index, SHEET_Z_INDEX);
        assert_eq!(
            arena.nodes[arena.nodes[node].children[0]].on_click,
            Some(42)
        );
    }
}

#[test]
fn code_block_tree_view_steps_timeline_rating_color_picker_and_meter_should_build() {
    let mut arena = UiArena::default();
    let t = EayTheme::dark();

    let cb = CodeBlock::new("fn main() {\n    println!(\"eayui\");\n}")
        .filename("main.rs")
        .language("rust")
        .on_copy(Action::from_id(10))
        .build(&mut arena, &t);
    assert_eq!(arena.nodes[cb].children.len(), 3);

    let tv = TreeView::new([TreeNode::branch(
        "crates",
        true,
        Action::from_id(11),
        [TreeNode::leaf("lib.rs", Action::from_id(12))
            .selected(true)
            .badge("rs")],
    )])
    .build(&mut arena, &t);
    assert_eq!(arena.nodes[tv].children.len(), 2);

    let st = Steps::new([
        StepItem::new("Design", StepStatus::Completed).on_click(Action::from_id(20)),
        StepItem::new("Build", StepStatus::Current).on_click(Action::from_id(21)),
        StepItem::new("Deploy", StepStatus::Upcoming).on_click(Action::from_id(22)),
    ])
    .build(&mut arena, &t);
    assert_eq!(arena.nodes[st].children.len(), 5);

    let tl = Timeline::new([
        TimelineItem::new("WASM Published", "2m ago")
            .status(TimelineStatus::Completed)
            .badge("v0.10"),
        TimelineItem::new("Shader Warmup", "1m ago").status(TimelineStatus::Active),
    ])
    .build(&mut arena, &t);
    assert_eq!(arena.nodes[tl].children.len(), 2);

    let rt = Rating::new(4, 5)
        .label("Quality")
        .on_select(TestPick)
        .build(&mut arena, &t);
    assert_eq!(arena.nodes[rt].children.len(), 3);

    let cp = ColorPicker::new(
        [
            ColorSwatch::new("Cobalt", Rgba::hex(0x3B82F6)),
            ColorSwatch::new("Emerald", Rgba::hex(0x10B981)),
        ],
        0,
        TestPick,
    )
    .label("Accent")
    .build(&mut arena, &t);
    assert_eq!(arena.nodes[cp].children.len(), 3);
    assert_eq!(format_rgba_hex(Rgba::hex(0x3B82F6)), "#3B82F6");

    let m_ok = resolve_meter_tone(&t, MeterTone::Auto, 0.45);
    let m_warn = resolve_meter_tone(&t, MeterTone::Auto, 0.78);
    let m_crit = resolve_meter_tone(&t, MeterTone::Auto, 0.95);
    assert_eq!(m_ok, t.colors.success);
    assert_eq!(m_warn, t.colors.warning);
    assert_eq!(m_crit, t.colors.danger);

    let meter = Meter::new("VRAM", 6.4, 8.0)
        .unit("GB")
        .segments(10)
        .build(&mut arena, &t);
    assert_eq!(arena.nodes[meter].children.len(), 2);
}

#[cfg(test)]
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct TestPick(usize);
#[cfg(test)]
impl eayui_core::Message for TestPick {}
