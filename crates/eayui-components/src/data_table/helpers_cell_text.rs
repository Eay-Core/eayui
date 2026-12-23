//! Text of a [`super::super::DataTable`] body cell: wrapped, or on one line with the full text in
//! a tooltip (#280).

use eayui_core::{FontFamily, NodeId, Rgba, TextAlign, UiArena, div, text, text_layout, text_mono};

use super::super::model::TableColumn;
use crate::Tooltip;

/// Hover time before the full text of a cut cell shows.
const FULL_TEXT_DELAY_SECS: f32 = 0.4;

/// Key of a cell that stays on one line, or `None` when its text wraps. A row of fixed height has
/// room for one line only.
pub(in crate::data_table) fn one_line_key(
    col: &TableColumn<'_>,
    row_h: Option<f32>,
    table_id: u64,
    row: usize,
    col_idx: usize,
) -> Option<u64> {
    (row_h.is_some() || !col.wrap).then(|| {
        0x4454_5458_0000_0000
            ^ table_id.wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (row as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9)
            ^ (col_idx as u64).wrapping_mul(0x94D0_49BB_1331_11EB)
    })
}

/// Builds the cell's text, plus the tooltip while the pointer rests on text that was cut.
pub(super) fn build_cell_text(
    arena: &mut UiArena,
    theme: &eayui_core::EayTheme,
    content: &str,
    color: Rgba,
    font_size: f32,
    family: FontFamily,
    one_line: Option<u64>,
    pad_x: f32,
) -> Vec<NodeId> {
    let label = if family == FontFamily::Mono {
        text_mono(arena, content, color, font_size)
    } else {
        text(arena, content, color, font_size)
    };
    let Some(key) = one_line else {
        return vec![label];
    };
    let label = text_layout(arena, label, TextAlign::Start, Some(1));
    // Text that was cut fills the cell, except for the glyph that did not fit.
    let text_w = arena.tracked_bounds(key ^ 1).map_or(0.0, |b| b.width);
    arena.nodes[label].style.track_bounds_key = Some(key ^ 1);
    let hover = arena
        .pointer_in(key)
        .map(|(_, _, cell)| cell.width - pad_x * 2.0)
        .filter(|room| text_w > room - font_size * 1.5);
    let Some(room) = hover else {
        arena.take_auto_f32(key);
        return vec![label];
    };
    let now = arena.elapsed_secs;
    if now - arena.auto_f32(key, now) < FULL_TEXT_DELAY_SECS {
        arena.wants_continuous_frame = true;
        return vec![label];
    }
    let anchor = div().w(room).h(0.0).build(arena);
    let tip = Tooltip::new(content, anchor)
        .visible(true)
        .build(arena, theme);
    let tip = div()
        .absolute()
        .inset(Some(0.0), None, None, Some(pad_x))
        .escape_clip()
        .child(tip)
        .build(arena);
    vec![label, tip]
}
