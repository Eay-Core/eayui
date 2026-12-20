//! Reusable stateful service table mounted multiple times with mapped messages.
//!
//! No numeric action-id ranges are reserved anywhere: each parent wraps
//! [`TableMsg`] in its own variant (for example `Msg::Primary(TableMsg)` and
//! `Msg::Canary(TableMsg)`).

use eayui_components::{
    Badge, BadgeTone, Card, ColumnAlign, DataTable, SortDirection, TableColumn, TableRow,
    TextInput, ui,
};
use eayui_core::{EayTheme, Message, NodeId, UiArena};

/// Available rows-per-page options for [`ServiceTable`].
pub const PAGE_SIZES: [usize; 2] = [3, 6];

/// One row of service telemetry displayed in [`ServiceTable`].
pub type ServiceRow = [&'static str; 4];

/// Events produced by a [`ServiceTable`] instance.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TableMsg {
    /// User clicked the filter input to focus it.
    FocusFilter,
    /// User clicked a sortable column header.
    Sort(usize),
    /// Previous page button.
    PagePrev,
    /// Next page button.
    PageNext,
    /// User selected one of [`PAGE_SIZES`] by index.
    PageSize(usize),
}

/// Self-contained sort, filter, and pagination state for one table.
pub struct ServiceTable {
    filter: String,
    focused: bool,
    sort_col: usize,
    sort_dir: SortDirection,
    page: usize,
    page_size: usize,
}

impl ServiceTable {
    /// Creates a table with default ascending sort on column 0 and page size 3.
    pub fn new() -> Self {
        Self {
            filter: String::new(),
            focused: false,
            sort_col: 0,
            sort_dir: SortDirection::Asc,
            page: 1,
            page_size: PAGE_SIZES[0],
        }
    }

    /// Whether this table's filter input currently holds keyboard focus.
    pub fn is_focused(&self) -> bool {
        self.focused
    }

    /// Clears keyboard focus on this table's filter input.
    pub fn blur(&mut self) {
        self.focused = false;
    }

    /// Applies one [`TableMsg`] to this table's state.
    pub fn update(&mut self, msg: TableMsg, total_rows: usize) {
        match msg {
            TableMsg::FocusFilter => self.focused = true,
            TableMsg::Sort(col) => {
                if self.sort_col == col {
                    self.sort_dir = match self.sort_dir {
                        SortDirection::Asc => SortDirection::Desc,
                        SortDirection::Desc => SortDirection::Asc,
                    };
                } else {
                    self.sort_col = col;
                    self.sort_dir = SortDirection::Asc;
                }
            }
            TableMsg::PagePrev => self.page = self.page.saturating_sub(1).max(1),
            TableMsg::PageNext => {
                let total_pages = total_rows.max(1).div_ceil(self.page_size.max(1));
                self.page = (self.page + 1).min(total_pages);
            }
            TableMsg::PageSize(idx) => {
                if let Some(&size) = PAGE_SIZES.get(idx) {
                    self.page_size = size;
                    self.page = 1;
                }
            }
        }
    }

    /// Appends typed text to the filter query when focused.
    pub fn push_filter(&mut self, text: &str) {
        if self.focused {
            self.filter.push_str(text);
            self.page = 1;
        }
    }

    /// Deletes the last character from the filter query when focused.
    pub fn pop_filter(&mut self) {
        if self.focused {
            self.filter.pop();
            self.page = 1;
        }
    }

    /// Renders this table inside a [`Card`], wrapping every emitted [`TableMsg`]
    /// through `map` into the parent app's message type `M`.
    pub fn view<M: Message>(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        title: &str,
        subtitle: &str,
        rows: &[ServiceRow],
        map: impl Fn(TableMsg) -> M + Copy + 'static,
    ) -> NodeId {
        let t = theme;
        let columns = [
            TableColumn::new("Service").sortable(map(TableMsg::Sort(0))),
            TableColumn::new("Region").sortable(map(TableMsg::Sort(1))),
            TableColumn::new("Latency")
                .align(ColumnAlign::Right)
                .sortable(map(TableMsg::Sort(2))),
            TableColumn::new("Status").sortable(map(TableMsg::Sort(3))),
        ];
        let table_rows: Vec<TableRow<'static>> = rows.iter().map(|r| TableRow::new(*r)).collect();

        let toolbar = ui!(arena, t =>
            Row(
                w_full,
                justify_between,
                items_center,
                gap: t.space.md,
                children: [
                    TextInput(
                        self.filter.as_str(),
                        placeholder: "Filter services or regions...",
                        focused: self.focused,
                        on_click: map(TableMsg::FocusFilter),
                    ),
                    Badge(
                        format!("Page {} · {} / page", self.page, self.page_size),
                        tone: BadgeTone::Neutral,
                    ),
                ],
            )
        );

        let table = DataTable::new(columns, table_rows)
            .toolbar(toolbar)
            .filter_query(self.filter.as_str())
            .sort(self.sort_col, self.sort_dir)
            .pagination(
                self.page,
                self.page_size,
                map(TableMsg::PagePrev),
                map(TableMsg::PageNext),
            )
            .page_sizes(&PAGE_SIZES, move |i| map(TableMsg::PageSize(i)))
            .build(arena, t);

        ui!(arena, t =>
            Card(
                title,
                subtitle: subtitle,
                children: [table],
            )
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eayui_core::div;

    #[derive(Clone, PartialEq, Eq, Hash, Debug)]
    enum AppMsg {
        Primary(TableMsg),
        Canary(TableMsg),
    }
    impl Message for AppMsg {}

    const SAMPLE: [ServiceRow; 4] = [
        ["svc-a", "ap-southeast-1", "4.1 ms", "Healthy"],
        ["svc-b", "us-east-1", "6.8 ms", "Healthy"],
        ["svc-c", "eu-central-1", "11.2 ms", "Healthy"],
        ["svc-d", "us-west-2", "18.5 ms", "Degraded"],
    ];

    #[test]
    fn two_tables_emit_distinct_mapped_messages_with_independent_state() {
        let theme = EayTheme::dark();
        let mut arena = UiArena::default();
        arena.clear();

        let mut primary = ServiceTable::new();
        let canary = ServiceTable::new();

        let p_node = primary.view(
            &mut arena,
            &theme,
            "Primary",
            "Cluster A",
            &SAMPLE,
            AppMsg::Primary,
        );
        let c_node = canary.view(
            &mut arena,
            &theme,
            "Canary",
            "Cluster B",
            &SAMPLE,
            AppMsg::Canary,
        );
        let _ = div().col().children([p_node, c_node]).build(&mut arena);

        let msgs: Vec<AppMsg> = arena
            .nodes
            .iter()
            .filter_map(|n| n.on_click)
            .filter_map(|id| arena.message_for::<AppMsg>(id))
            .collect();

        // Both instances emit their own mapped messages for sort, filter, next page, and page sizes.
        for expected in [
            TableMsg::FocusFilter,
            TableMsg::Sort(0),
            TableMsg::Sort(2),
            TableMsg::PageNext,
            TableMsg::PageSize(0),
            TableMsg::PageSize(1),
        ] {
            assert!(
                msgs.contains(&AppMsg::Primary(expected)),
                "missing Primary({expected:?})"
            );
            assert!(
                msgs.contains(&AppMsg::Canary(expected)),
                "missing Canary({expected:?})"
            );
        }

        // Mutating primary state leaves canary untouched, and enables Primary(PagePrev) on page 2.
        primary.update(TableMsg::Sort(2), SAMPLE.len());
        primary.update(TableMsg::PageNext, SAMPLE.len());
        primary.update(TableMsg::FocusFilter, SAMPLE.len());
        primary.push_filter("us-");

        assert_eq!(primary.sort_col, 2);
        assert_eq!(primary.filter, "us-");
        assert_eq!(canary.sort_col, 0);
        assert_eq!(canary.page, 1);
        assert!(canary.filter.is_empty());

        // On a second frame with primary on page 2, Primary(PagePrev) is active while Canary stays on page 1.
        primary.pop_filter();
        primary.pop_filter();
        primary.pop_filter();
        primary.update(TableMsg::PageNext, SAMPLE.len());
        arena.clear();
        let _ = primary.view(
            &mut arena,
            &theme,
            "Primary",
            "Cluster A",
            &SAMPLE,
            AppMsg::Primary,
        );
        let _ = canary.view(
            &mut arena,
            &theme,
            "Canary",
            "Cluster B",
            &SAMPLE,
            AppMsg::Canary,
        );
        let msgs2: Vec<AppMsg> = arena
            .nodes
            .iter()
            .filter_map(|n| n.on_click)
            .filter_map(|id| arena.message_for::<AppMsg>(id))
            .collect();
        assert!(msgs2.contains(&AppMsg::Primary(TableMsg::PagePrev)));
        assert!(!msgs2.contains(&AppMsg::Canary(TableMsg::PagePrev)));
    }
}
