//! DataTable pagination footer.

use super::*;
use eayui_core::Action;

/// Builds the pagination footer bar with selection summary and optional page-size chips.
#[allow(clippy::too_many_arguments)]
pub(crate) fn build_pagination_footer(
    arena: &mut UiArena,
    theme: &EayTheme,
    pg: PaginationConfig,
    has_selection: bool,
    selected_count: usize,
    filtered_total: usize,
    page_start: usize,
    page_end: usize,
    clamped_page: usize,
    total_pages: usize,
) -> NodeId {
    let c = &theme.colors;
    let summary = if has_selection {
        format!("{selected_count} of {filtered_total} row(s) selected.")
    } else if filtered_total == 0 {
        "0 rows".to_string()
    } else {
        format!(
            "Showing {}-{} of {filtered_total} row(s)",
            page_start + 1,
            page_end
        )
    };
    let left_info = text(arena, summary, c.text_muted, theme.type_scale.caption);

    let mut right_items = Vec::new();
    if let Some((sizes, base_act)) = pg.page_sizes {
        right_items.push(text(arena, "Rows:", c.text_muted, theme.type_scale.caption));
        for (idx, &sz) in sizes.iter().enumerate() {
            let active = sz == pg.page_size;
            right_items.push(
                Button::new(sz.to_string())
                    .variant(if active {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Ghost
                    })
                    .size(ControlSize::Sm)
                    .on_click(Action::from_id(base_act + idx as ActionId))
                    .build(arena, theme),
            );
        }
    }
    right_items.push(text_medium(
        arena,
        format!("Page {clamped_page} of {total_pages}"),
        c.text_secondary,
        theme.type_scale.caption,
    ));
    right_items.push(
        Button::new("Previous")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .disabled(clamped_page <= 1)
            .on_click(Action::from_id(pg.on_prev))
            .build(arena, theme),
    );
    right_items.push(
        Button::new("Next")
            .variant(ButtonVariant::Secondary)
            .size(ControlSize::Sm)
            .disabled(clamped_page >= total_pages)
            .on_click(Action::from_id(pg.on_next))
            .build(arena, theme),
    );
    let right_controls = div()
        .row()
        .items_center()
        .gap(theme.space.xs)
        .children(right_items)
        .build(arena);

    div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .gap(theme.space.sm)
        .children([left_info, right_controls])
        .build(arena)
}
