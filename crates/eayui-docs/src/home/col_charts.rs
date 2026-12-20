//! Home Bento Charts: frameless interactive bar chart for the builds card.

use crate::DocsApp;
use eayui_components::{Chart, ChartKind, ChartPoint};
use eayui_core::{NodeId, Rgba, UiArena, div, text_mono, text_semibold};

impl DocsApp {
    /// Frameless interactive WASM shader build bar chart embedded in Row 3 Right.
    pub(super) fn render_home_builds_bars(
        &self,
        arena: &mut UiArena,
        tint: Rgba,
        chart_w: f32,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let h = &self.home;

        let days = [
            ("Mon", 42.0),
            ("Tue", 68.0),
            ("Wed", 55.0),
            ("Thu", 84.0),
            ("Fri", 96.0),
            ("Sat", 61.0),
            ("Sun", 74.0),
        ];
        let (sel_day, sel_val) = days[h.bar_selected % days.len()];
        let hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                text_semibold(arena, "Shader Pipeline Runs", c.text, 14.0),
                text_mono(
                    arena,
                    format!("{sel_day} · {} builds", sel_val as u32),
                    c.text_muted,
                    11.0,
                ),
            ])
            .build(arena);

        let bars = Chart::new(days.into_iter().enumerate().map(|(i, (day, val))| {
            let col = if i == h.bar_selected {
                tint
            } else {
                tint.with_alpha(0.38)
            };
            ChartPoint::new(day, val).color(col)
        }))
        .kind(ChartKind::Bar)
        .framed(false)
        .show_y_axis(false)
        .size(chart_w, 108.0)
        .selected(Some(h.bar_selected))
        .on_select_base(eayui_core::indexed(|i| {
            crate::Msg::Page(crate::PageMsg::Home(
                crate::page_msg::HomePageMsg::HomeBarSelectBase(i),
            ))
        }))
        .id(903)
        .build(arena, t);

        div()
            .col()
            .w_full()
            .gap(6.0)
            .children([hdr, bars])
            .build(arena)
    }
}
