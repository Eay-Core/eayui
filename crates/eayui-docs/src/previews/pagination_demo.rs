//! Pagination variants and paginated DataTable examples.

use crate::DocsApp;
use eayui_components::{
    ColumnAlign, DataTable, Pagination, PaginationVariant, TableCell, TableColumn, TableRow, ui,
};
use eayui_core::{ActionId, EayTheme, NodeId, UiArena};

const BASE: ActionId = 15_500;
/// Prev/next of variant `v`: `BASE + 2v` / `BASE + 2v + 1`.
const fn var_step(v: usize) -> ActionId {
    BASE + 2 * v as ActionId
}
/// Page `n` of variant `v`: `var_page(v) + n - 1` (up to 32 pages).
const fn var_page(v: usize) -> ActionId {
    BASE + 20 + 32 * v as ActionId
}
const TABLE_PREV: ActionId = BASE + 150;
const TABLE_NEXT: ActionId = BASE + 151;
const TABLE_SIZE_BASE: ActionId = BASE + 152;
const EXT_PREV: ActionId = BASE + 160;
const EXT_NEXT: ActionId = BASE + 161;
const EXT_PAGE_BASE: ActionId = BASE + 170;
const END: ActionId = BASE + 200;
const _: () = assert!(END < 16_000, "pagination demo must stay below 16_000");

/// Page counts for the Numbered, Ellipsis, Compact and Dots demos.
const VARIANT_TOTALS: [usize; 4] = [10, 20, 12, 6];
const SIZES: [usize; 3] = [5, 10, 20];
const EXT_PAGE_SIZE: usize = 4;
const INVOICES: usize = 23;

/// Interactive state for the Pagination and DataTable pagination demos.
pub(crate) struct PaginationDemo {
    /// Hero preview page (1..=10).
    pub current: usize,
    /// Current page per variant demo.
    pub variants: [usize; 4],
    /// Built-in footer table page and page size.
    pub table_page: usize,
    pub table_size: usize,
    /// Externally paginated table page.
    pub ext_page: usize,
}

impl Default for PaginationDemo {
    fn default() -> Self {
        Self {
            current: 2,
            variants: [3, 9, 4, 2],
            table_page: 1,
            table_size: SIZES[0],
            ext_page: 1,
        }
    }
}

fn pages(rows: usize, size: usize) -> usize {
    rows.div_ceil(size.max(1)).max(1)
}

fn step(page: &mut usize, total: usize, delta: isize) {
    *page = page.saturating_add_signed(delta).clamp(1, total);
}

impl PaginationDemo {
    /// Applies `id`; returns `false` when it belongs to another demo.
    pub(crate) fn handle(&mut self, id: ActionId) -> bool {
        if !(BASE..END).contains(&id) {
            return false;
        }
        for (v, &total) in VARIANT_TOTALS.iter().enumerate() {
            if id == var_step(v) {
                step(&mut self.variants[v], total, -1);
            } else if id == var_step(v) + 1 {
                step(&mut self.variants[v], total, 1);
            } else if (var_page(v)..var_page(v) + total as ActionId).contains(&id) {
                self.variants[v] = (id - var_page(v)) as usize + 1;
            }
        }
        let table_total = pages(INVOICES, self.table_size);
        let ext_total = pages(INVOICES, EXT_PAGE_SIZE);
        match id {
            TABLE_PREV => step(&mut self.table_page, table_total, -1),
            TABLE_NEXT => step(&mut self.table_page, table_total, 1),
            EXT_PREV => step(&mut self.ext_page, ext_total, -1),
            EXT_NEXT => step(&mut self.ext_page, ext_total, 1),
            _ if (TABLE_SIZE_BASE..TABLE_SIZE_BASE + 3).contains(&id) => {
                self.table_size = SIZES[(id - TABLE_SIZE_BASE) as usize];
                self.table_page = 1;
            }
            _ if (EXT_PAGE_BASE..EXT_PAGE_BASE + ext_total as ActionId).contains(&id) => {
                self.ext_page = (id - EXT_PAGE_BASE) as usize + 1;
            }
            _ => {}
        }
        true
    }
}

impl DocsApp {
    /// Routes pagination demo actions.
    pub(crate) fn handle_pagination_demo(&mut self, id: ActionId) -> bool {
        self.preview.pagination.handle(id)
    }
}

fn invoice(i: usize) -> TableRow<'static> {
    const NAMES: [&str; 6] = [
        "ken99",
        "abe45",
        "monserrat",
        "silas22",
        "carmella",
        "devon88",
    ];
    let status = match i % 4 {
        0 => "Pending",
        3 => "Failed",
        _ => "Paid",
    };
    TableRow::new([
        TableCell::text(format!("INV-{:03}", i + 1)),
        TableCell::text(status),
        TableCell::text(format!("{}@example.com", NAMES[i % NAMES.len()])),
        TableCell::text(format!("${}.00", 120 + (i * 137) % 880)),
    ])
}

fn columns() -> [TableColumn<'static>; 4] {
    [
        TableColumn::new("Invoice").width(90.0),
        TableColumn::new("Status")
            .width(90.0)
            .align(ColumnAlign::Center),
        TableColumn::new("Customer"),
        TableColumn::new("Amount")
            .width(92.0)
            .align(ColumnAlign::Right),
    ]
}

const fn pg_msg(id: ActionId) -> crate::Msg {
    crate::Msg::Demo(crate::DemoMsg::Pg(crate::demo_msg::PgMsg::PaginationDemo(
        (id - BASE) as usize,
    )))
}

fn pg_indexed(base: ActionId) -> impl Fn(usize) -> crate::Msg + 'static {
    let off = (base - BASE) as usize;
    move |i| {
        crate::Msg::Demo(crate::DemoMsg::Pg(crate::demo_msg::PgMsg::PaginationDemo(
            off + i,
        )))
    }
}

/// Built-in `.pagination()` footer with rows-per-page chips.
pub(crate) fn footer_table(arena: &mut UiArena, theme: &EayTheme, d: &PaginationDemo) -> NodeId {
    ui!(arena, theme =>
        DataTable(
            columns(),
            (0..INVOICES).map(invoice),
            compact: true,
            pagination: (d.table_page, d.table_size, pg_msg(TABLE_PREV), pg_msg(TABLE_NEXT)),
            page_sizes: (&SIZES, pg_indexed(TABLE_SIZE_BASE)),
        )
    )
}

/// Table fed one slice at a time and driven by an external Ellipsis `Pagination`.
pub(crate) fn external_table(arena: &mut UiArena, theme: &EayTheme, d: &PaginationDemo) -> NodeId {
    let total = pages(INVOICES, EXT_PAGE_SIZE);
    let page = d.ext_page.clamp(1, total);
    let start = (page - 1) * EXT_PAGE_SIZE;
    let end = (start + EXT_PAGE_SIZE).min(INVOICES);
    ui!(arena, theme =>
        Column(
            w_full,
            gap: 10.0,
            children: [
                DataTable(columns(), (start..end).map(invoice), compact: true),
                Row(
                    w_full,
                    items_center,
                    justify_between,
                    wrap,
                    gap: 8.0,
                    children: [
                        Text(
                            format!("Showing {}–{end} of {INVOICES} invoices", start + 1),
                            color: theme.colors.text_muted,
                            size: theme.type_scale.caption,
                        ),
                        Pagination(
                            page,
                            total,
                            pg_msg(EXT_PREV),
                            pg_msg(EXT_NEXT),
                            pg_indexed(EXT_PAGE_BASE),
                            variant: PaginationVariant::Ellipsis,
                        ),
                    ],
                ),
            ],
        )
    )
}

/// One `(title, description, node)` frame per [`PaginationVariant`].
pub(crate) fn variant_frames(
    arena: &mut UiArena,
    theme: &EayTheme,
    d: &PaginationDemo,
) -> Vec<(&'static str, &'static str, NodeId)> {
    let info = [
        (
            PaginationVariant::Numbered,
            "Numbered",
            "Previous, a sliding window of max_visible pages, Next.",
        ),
        (
            PaginationVariant::Ellipsis,
            "Ellipsis",
            "First and last page always visible with … gaps; siblings(n) widens the middle.",
        ),
        (
            PaginationVariant::Compact,
            "Compact",
            "Arrow buttons around a \"Page X of Y\" label for tight toolbars.",
        ),
        (
            PaginationVariant::Dots,
            "Dots",
            "One dot per page for carousels and onboarding steps.",
        ),
    ];
    info.into_iter()
        .enumerate()
        .map(|(v, (variant, title, desc))| {
            let total = VARIANT_TOTALS[v];
            let body = ui!(arena, theme =>
                Column(
                    items_center,
                    gap: theme.space.sm,
                    children: [
                        Pagination(
                            d.variants[v],
                            total,
                            pg_msg(var_step(v)),
                            pg_msg(var_step(v) + 1),
                            pg_indexed(var_page(v)),
                            variant: variant,
                        ),
                        Text(
                            format!("Page {} of {total}", d.variants[v]),
                            color: theme.colors.text_muted,
                            size: theme.type_scale.caption,
                        ),
                    ],
                )
            );
            (title, desc, body)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handle_should_step_jump_and_clamp() {
        let mut d = PaginationDemo::default();
        assert!(d.handle(var_page(1) + 19));
        assert_eq!(d.variants[1], 20);
        d.handle(var_step(1) + 1);
        assert_eq!(d.variants[1], 20);
        d.handle(TABLE_SIZE_BASE + 2);
        assert_eq!((d.table_size, d.table_page), (20, 1));
        d.handle(TABLE_NEXT);
        d.handle(TABLE_NEXT);
        assert_eq!(d.table_page, 2);
        d.handle(EXT_PAGE_BASE + 5);
        assert_eq!(d.ext_page, 6);
        assert!(!d.handle(BASE - 1));
    }
}
