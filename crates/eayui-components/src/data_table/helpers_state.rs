//! Per-table column-width persistence and row-identity animation helpers (#207).

use eayui_core::{ActionId, EayTheme, Rgba, UiArena};

use super::super::model::{ResolvedDataTableStyle, TableColumn, TableRow};

/// Computes the stable persistence hash for a [`super::super::DataTable`] column width.
pub(in crate::data_table) fn col_width_hash(table_id: u64, col_idx: usize, header: &str) -> u64 {
    let mut h: u64 = 0x4454_4352_9E37_79B9
        ^ table_id.wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (col_idx as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    for b in header.as_bytes() {
        h = h.wrapping_mul(0x100_0000_01B3) ^ u64::from(*b);
    }
    h
}

/// Reads the persisted column width for `(table_id, col_idx, header)` from `arena`, if set.
#[must_use]
pub fn data_table_column_width(
    arena: &UiArena,
    table_id: u64,
    col_idx: usize,
    header: &str,
) -> Option<f32> {
    let h = col_width_hash(table_id, col_idx, header);
    arena.peek_auto_f32(h ^ 0x1111)
}

/// Persists an explicit column width for `(table_id, col_idx, header)` in `arena`.
///
/// Apps can call this to restore saved column widths across sessions.
pub fn set_data_table_column_width(
    arena: &mut UiArena,
    table_id: u64,
    col_idx: usize,
    header: &str,
    width: f32,
) {
    let h = col_width_hash(table_id, col_idx, header);
    arena.set_auto_f32(h ^ 0x1111, width.max(24.0));
}

/// Resolves live/persisted drag-resized column width for resizable columns.
pub(in crate::data_table) fn resolve_col_width(
    arena: &mut UiArena,
    table_id: u64,
    col_idx: usize,
    col: &TableColumn<'_>,
    is_rtl: bool,
) -> (Option<f32>, Option<(ActionId, bool)>) {
    if !col.resizable {
        return (col.width, None);
    }
    let h = col_width_hash(table_id, col_idx, col.header.as_ref());
    let lo = col.min_width.max(48.0);
    let hi = col.max_width.max(lo);
    let base = col.width.unwrap_or(160.0).clamp(lo, hi);
    let w_key = h ^ 0x1111;
    let l_key = h ^ 0x2222;
    let act = 0x4454_C010_0000_0000 ^ (h & 0xFFFF_FFFF);
    let committed = arena.auto_f32(w_key, base).clamp(lo, hi);
    if let Some(drag) = arena.drag.filter(|d| d.source == act) {
        let (dx, _) = drag.delta();
        let live = (committed + if is_rtl { -dx } else { dx }).clamp(lo, hi);
        arena.set_auto_f32(l_key, live);
        return (Some(live), Some((act, true)));
    }
    if let Some(live) = arena.take_auto_f32(l_key) {
        let clamped = live.clamp(lo, hi);
        arena.set_auto_f32(w_key, clamped);
        return (Some(clamped), Some((act, false)));
    }
    (Some(committed), Some((act, false)))
}

/// Computes a stable identity key for a row so selection animations follow the row across
/// sorting, filtering, and pagination rather than its page index.
pub(in crate::data_table) fn row_identity_key(table_id: u64, row: &TableRow<'_>) -> u64 {
    let base = if let Some(id) = row.id {
        id
    } else if let Some(act) = row.on_click {
        act
    } else {
        let mut h: u64 = 0xCBF2_9CE4_8422_2325;
        for cell in &row.cells {
            for b in cell.as_sort_key().as_bytes() {
                h = (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01B3);
            }
            h = (h ^ 0xFF).wrapping_mul(0x100_0000_01B3);
        }
        h
    };
    0x4454_5257_0000_0000 ^ table_id.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ base
}

/// Computes spring-interpolated row background and border for selection & drag feedback.
#[allow(clippy::too_many_arguments)]
pub(in crate::data_table) fn resolve_row_surface(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: ResolvedDataTableStyle,
    row_idx: usize,
    row_key: u64,
    selected: bool,
    striped: bool,
    is_dragging: bool,
) -> (Rgba, Rgba) {
    let c = &theme.colors;
    let base = if striped && row_idx % 2 == 1 {
        s.stripe_bg
    } else {
        s.bg
    };
    if is_dragging {
        return (c.accent.with_alpha(0.16), c.accent);
    }
    let sel_t = arena
        .animate_spring(row_key, if selected { 1.0 } else { 0.0 })
        .clamp(0.0, 1.0);
    let bg = base.lerp(c.accent.with_alpha(0.11), sel_t);
    let border = s.border.lerp(c.accent.with_alpha(0.42), sel_t);
    (bg, border)
}
