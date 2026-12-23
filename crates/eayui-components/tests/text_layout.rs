//! `Text` `align:` and `max_lines:` props (#189): alignment of each line in its box, the
//! ellipsis that cuts text past the line limit, and the height that the cut text takes.

use eayui_components::ui;
use eayui_core::layout::compute_layout;
use eayui_core::renderer::{FrameDrawList, collect_instances};
use eayui_core::text::{TextEngine, TextSpan};
use eayui_core::{EayTheme, FontFamily, FontWeight, NodeId, UiArena, div, rich_text, text};

const LONG: &str = "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu";

/// Lays out `root` in a `width x height` viewport and returns the emitted glyph rects.
fn glyph_rects(arena: &mut UiArena, root: NodeId, width: f32, height: f32) -> Vec<[f32; 4]> {
    let mut text = TextEngine::new();
    compute_layout(arena, root, width, height, &mut text).unwrap();
    let mut list = FrameDrawList::default();
    collect_instances(arena, root, arena.scale_factor, &mut text, &mut list);
    list.glyphs.iter().map(|g| g.rect).collect()
}

/// Glyphs on the top-most line. Glyph boxes differ in height, so a line is every glyph whose
/// top sits within half a line of the highest one (lines are about 18 px apart here).
fn first_line(rects: &[[f32; 4]]) -> Vec<[f32; 4]> {
    let top = rects.iter().map(|r| r[1]).fold(f32::INFINITY, f32::min);
    rects.iter().copied().filter(|r| r[1] < top + 9.0).collect()
}

/// Horizontal centre of the glyphs on the top-most line.
fn first_line_centre(rects: &[[f32; 4]]) -> f32 {
    let line = first_line(rects);
    let left = line.iter().map(|r| r[0]).fold(f32::INFINITY, f32::min);
    let right = line
        .iter()
        .map(|r| r[0] + r[2])
        .fold(f32::NEG_INFINITY, f32::max);
    (left + right) / 2.0
}

#[test]
fn center_puts_a_short_line_in_the_middle_of_its_box() {
    let theme = EayTheme::default();
    let mut arena = UiArena::default();
    let root = ui!(&mut arena, &theme =>
        Column(w: 200.0, children: [Text("Hi", align: Center)])
    );
    let rects = glyph_rects(&mut arena, root, 200.0, 100.0);
    let centre = first_line_centre(&rects);
    assert!(
        (centre - 100.0).abs() < 2.0,
        "centred line sits at x={centre}"
    );
}

#[test]
fn start_and_end_pin_a_short_line_to_its_edges() {
    let theme = EayTheme::default();

    let mut arena = UiArena::default();
    let start = ui!(&mut arena, &theme => Column(w: 200.0, children: [Text("Hi")]));
    let start_rects = glyph_rects(&mut arena, start, 200.0, 100.0);
    assert!(
        first_line_centre(&start_rects) < 20.0,
        "start sits on the left"
    );

    let mut arena = UiArena::default();
    let end = ui!(&mut arena, &theme => Column(w: 200.0, children: [Text("Hi", align: End)]));
    let end_rects = glyph_rects(&mut arena, end, 200.0, 100.0);
    assert!(
        first_line_centre(&end_rects) > 180.0,
        "end sits on the right"
    );
}

#[test]
fn start_follows_the_direction_of_arabic_text() {
    let theme = EayTheme::default();
    let mut arena = UiArena::default();
    let root = ui!(&mut arena, &theme => Column(w: 200.0, children: [Text("مرحبا")]));
    let rects = glyph_rects(&mut arena, root, 200.0, 100.0);
    assert!(
        first_line_centre(&rects) > 100.0,
        "Arabic start alignment sits on the right"
    );
}

/// Right edge of every visual line, top to bottom. Lines are about 18 px apart here, so a new
/// line starts when a glyph top sits more than 9 px below the current line's top.
fn line_rights(rects: &[[f32; 4]]) -> Vec<f32> {
    let mut sorted: Vec<[f32; 4]> = rects.to_vec();
    sorted.sort_by(|a, b| a[1].total_cmp(&b[1]));
    let mut lines: Vec<(f32, f32)> = Vec::new();
    for r in sorted {
        match lines.last_mut() {
            Some((top, right)) if r[1] <= *top + 9.0 => *right = right.max(r[0] + r[2]),
            _ => lines.push((r[1], r[0] + r[2])),
        }
    }
    lines.into_iter().map(|(_, right)| right).collect()
}

#[test]
fn justify_stretches_every_wrapped_line_except_the_last() {
    let theme = EayTheme::default();
    let mut arena = UiArena::default();
    let root = ui!(&mut arena, &theme =>
        Column(w: 150.0, children: [Text(LONG, align: Justify)])
    );
    let rects = glyph_rects(&mut arena, root, 150.0, 300.0);
    let rights = line_rights(&rects);
    assert!(rights.len() >= 3, "wraps onto several lines: {rights:?}");
    let (last, wrapped) = rights.split_last().unwrap();
    for (i, right) in wrapped.iter().enumerate() {
        assert!(*right > 147.0, "line {i} reaches the box edge: {rights:?}");
    }
    assert!(
        *last < 147.0,
        "the last line stays at its natural width: {rights:?}"
    );
}

#[test]
fn max_lines_cuts_the_paint_and_the_height_to_the_limit() {
    let theme = EayTheme::default();

    let mut arena = UiArena::default();
    let full = ui!(&mut arena, &theme => Column(w: 120.0, children: [Text(LONG)]));
    let full_glyphs = glyph_rects(&mut arena, full, 120.0, 400.0).len();
    let full_height = arena.nodes[arena.nodes[full].children[0]]
        .computed_bounds
        .height;

    let mut arena = UiArena::default();
    let limited = ui!(&mut arena, &theme =>
        Column(w: 120.0, children: [Text(LONG, max_lines: 2)])
    );
    let limited_glyphs = glyph_rects(&mut arena, limited, 120.0, 400.0).len();
    let text_node = arena.nodes[limited].children[0];
    let limited_height = arena.nodes[text_node].computed_bounds.height;

    let (_, line) = TextEngine::new().measure_text_styled(
        "A",
        theme.type_scale.body,
        FontWeight::Regular,
        FontFamily::Sans,
        None,
    );
    assert!(
        limited_height < full_height,
        "limited text is shorter: {limited_height} vs {full_height}"
    );
    assert!(
        (limited_height - 2.0 * line).abs() < 1.0,
        "limited text takes two lines: {limited_height}, line {line}"
    );
    assert!(
        limited_glyphs < full_glyphs,
        "cut text paints fewer glyphs: {limited_glyphs} vs {full_glyphs}"
    );
}

#[test]
fn shaping_with_an_ellipsis_ends_the_last_line_with_dots() {
    let mut engine = TextEngine::new();
    let cut = engine.fit_to_lines(LONG, 14.0, FontWeight::Regular, FontFamily::Sans, 120.0, 2);
    assert!(cut.ends_with('…'), "{cut:?}");
}

/// Lays out `root` and returns the full `FrameDrawList`.
fn draw_list(arena: &mut UiArena, root: NodeId, width: f32, height: f32) -> FrameDrawList {
    let mut text = TextEngine::new();
    compute_layout(arena, root, width, height, &mut text).unwrap();
    let mut list = FrameDrawList::default();
    collect_instances(arena, root, arena.scale_factor, &mut text, &mut list);
    list
}

#[test]
fn italic_shapes_glyphs_via_ui_macro() {
    let theme = EayTheme::default();
    let mut arena = UiArena::default();
    let root = ui!(&mut arena, &theme =>
        Column(w: 200.0, children: [Text("Hello", italic)])
    );
    let list = draw_list(&mut arena, root, 200.0, 100.0);
    assert_eq!(list.glyphs.len(), 5, "italic text emits all 5 glyphs");
    let text_node = arena.nodes[root].children[0];
    assert!(arena.nodes[text_node].style.text_layout.italic);
}

#[test]
fn underline_and_strikethrough_emit_decoration_rects_per_line() {
    let theme = EayTheme::default();

    let mut arena = UiArena::default();
    let plain = ui!(&mut arena, &theme =>
        Column(w: 200.0, children: [Text("Decorated")])
    );
    let plain_rects = draw_list(&mut arena, plain, 200.0, 100.0).rects.len();

    let mut arena = UiArena::default();
    let decorated = ui!(&mut arena, &theme =>
        Column(w: 200.0, children: [Text("Decorated", underline, strikethrough)])
    );
    let dec_list = draw_list(&mut arena, decorated, 200.0, 100.0);
    assert_eq!(
        dec_list.rects.len(),
        plain_rects + 2,
        "one underline rect + one strikethrough rect"
    );
    let underline_y = dec_list.rects[plain_rects].rect[1];
    let strike_y = dec_list.rects[plain_rects + 1].rect[1];
    assert!(
        underline_y > strike_y,
        "underline ({underline_y}) sits below strikethrough ({strike_y})"
    );

    // Multi-line wrapped text emits one underline per visual line.
    let mut arena = UiArena::default();
    let wrapped = ui!(&mut arena, &theme =>
        Column(w: 120.0, children: [Text(LONG, underline, max_lines: 2)])
    );
    let wrapped_list = draw_list(&mut arena, wrapped, 120.0, 200.0);
    assert_eq!(
        wrapped_list.rects.len(),
        plain_rects + 2,
        "2-line wrapped text emits 2 underline rects"
    );
}

#[test]
fn letter_spacing_widens_measured_width_and_glyph_positions() {
    let theme = EayTheme::default();

    let mut arena = UiArena::default();
    let normal = ui!(&mut arena, &theme =>
        Row(children: [Text("ABCDE", no_wrap)])
    );
    let normal_list = draw_list(&mut arena, normal, 400.0, 100.0);
    let normal_w = arena.nodes[arena.nodes[normal].children[0]]
        .computed_bounds
        .width;

    let mut arena = UiArena::default();
    let spaced = ui!(&mut arena, &theme =>
        Row(children: [Text("ABCDE", no_wrap, letter_spacing: 5.0)])
    );
    let spaced_list = draw_list(&mut arena, spaced, 400.0, 100.0);
    let spaced_w = arena.nodes[arena.nodes[spaced].children[0]]
        .computed_bounds
        .width;

    // 5 glyphs -> 4 gaps * 5.0 px = +20.0 px.
    assert!(
        (spaced_w - normal_w - 20.0).abs() <= 1.0,
        "measured width increases by ~20px: normal={normal_w}, spaced={spaced_w}"
    );
    let normal_last_x = normal_list.glyphs.last().unwrap().rect[0];
    let spaced_last_x = spaced_list.glyphs.last().unwrap().rect[0];
    assert!(
        (spaced_last_x - normal_last_x - 20.0).abs() <= 1.0,
        "last glyph shifts by ~20px: normal={normal_last_x}, spaced={spaced_last_x}"
    );
}

#[test]
fn cut_middle_stays_on_one_line_and_follows_the_box_width() {
    let theme = EayTheme::default();
    let name = "meeting-recording-2026-12-23-final.mp4";
    let mut arena = UiArena::default();
    let mut glyphs = |width: f32| {
        arena.clear();
        let root = ui!(&mut arena, &theme =>
            Column(w: width, children: [Text(name, cut: Middle)])
        );
        let rects = glyph_rects(&mut arena, root, 800.0, 400.0);
        let node = arena.nodes[root].children[0];
        assert!(arena.nodes[node].computed_bounds.height < 30.0, "one line");
        assert!(
            rects.iter().all(|r| r[0] + r[2] <= width + 2.0),
            "in the box"
        );
        rects.len()
    };
    let (narrow, wide, full) = (glyphs(100.0), glyphs(200.0), glyphs(600.0));
    assert!(narrow < wide && wide < full, "{narrow} {wide} {full}");
    assert_eq!(full, name.len());
}

#[test]
fn one_line_text_in_a_nested_column_is_cut_and_short_text_keeps_its_width() {
    let long = "a very long name that does not fit in the row at all";
    let mut arena = UiArena::default();
    let color = EayTheme::dark().colors.text;
    let one_line = |arena: &mut UiArena, node: NodeId| {
        arena.nodes[node].style.text_layout.max_lines = Some(1);
        node
    };
    let plain = text(&mut arena, long, color, 14.0);
    let rich = rich_text(&mut arena, vec![TextSpan::new(long)], color, 14.0);
    let short = text(&mut arena, "1", color, 14.0);
    let mut rows = Vec::new();
    for leaf in [plain, rich, short] {
        let leaf = one_line(&mut arena, leaf);
        let column = div().col().child(leaf).build(&mut arena);
        let button = div().shrink_0().w(80.0).h(20.0).build(&mut arena);
        let row = div().row().w(200.0).children([column, button]);
        rows.push((row.build(&mut arena), column, button));
    }
    let root = div().col().children(rows.iter().map(|r| r.0));
    let root = root.build(&mut arena);
    compute_layout(&mut arena, root, 800.0, 600.0, &mut TextEngine::new()).expect("layout");
    let bounds = |id: NodeId| arena.nodes[id].computed_bounds;
    for (_, column, button) in &rows[..2] {
        assert_eq!(bounds(*column).width, 120.0);
        assert_eq!(bounds(*button).x, 120.0);
    }
    assert!(bounds(rows[2].1).width < 10.0, "{:?}", bounds(rows[2].1));
}
