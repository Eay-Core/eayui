//! `Text` `align:` and `max_lines:` props (#189): alignment of each line in its box, the
//! ellipsis that cuts text past the line limit, and the height that the cut text takes.

use eayui_components::ui;
use eayui_core::layout::compute_layout;
use eayui_core::renderer::{FrameDrawList, collect_instances};
use eayui_core::text::TextEngine;
use eayui_core::{EayTheme, FontFamily, FontWeight, NodeId, UiArena};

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
