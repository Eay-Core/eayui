use crate::DocsApp;
use eayui_components::{BarList, BarListItem, BarPlacement, ui};
use eayui_core::{NodeId, ScrollId, UiArena};

const SCROLL_EX_BAR_LIST: ScrollId = 9104;

impl DocsApp {
    pub(super) fn examples_bar_list(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;

        let pages = [
            ("/docs/getting-started", 4_812),
            ("/components/data-table", 2_934),
            ("/blocks", 1_120),
            ("/changelog", 316),
        ]
        .map(|(path, views)| {
            BarListItem::new(path, f64::from(views)).value(arena.locale.format_int(views.into()))
        });
        let pages = ui!(arena, t =>
            Column(
                w: 420.0,
                child: BarList(pages, placement: BarPlacement::Behind),
            )
        );

        let locale = arena.locale.clone();
        let count = 200_000;
        let files = ui!(arena, t =>
            Column(
                w: 420.0,
                child: BarList::lazy(count, count as f64, |i| {
                    let kilobytes = (count - i) as u64;
                    BarListItem::new(format!("recording-{i:06}.wav"), kilobytes as f64)
                        .value(locale.format_bytes(kilobytes * 1_000))
                })
                .max_height(220.0, SCROLL_EX_BAR_LIST),
            )
        );

        vec![
            self.example_frame(
                arena,
                "Bars Behind the Rows",
                "Top pages, with each bar relative to the most viewed page.",
                pages,
            ),
            self.example_frame(
                arena,
                "200,000 Rows",
                "BarList::lazy makes only the rows that are visible.",
                files,
            ),
        ]
    }
}
