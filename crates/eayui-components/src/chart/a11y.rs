//! Accessibility for [`Chart`]: publishes the chart as an image with a text summary of its data.

use super::Chart;
use eayui_core::{AccessRole, Accessible, EayTheme, NodeId, UiArena};

/// Number of data points spelled out in a chart's text summary before it is abridged.
const MAX_SUMMARY_POINTS: usize = 12;

impl<'a> Chart<'a> {
    /// Emits the chart into `arena` and publishes it as an image whose description
    /// summarises the plotted values, so assistive technology can read the data.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let label = self.title.as_deref().unwrap_or("Chart").to_owned();
        let info = Accessible::new(AccessRole::Image, label).description(self.text_summary());
        let node = self.build_chart(arena, theme);
        arena.set_accessible(node, info);
        node
    }

    /// Plain-text description of the chart data (series names for multi-series charts,
    /// otherwise the first values with their labels).
    fn text_summary(&self) -> String {
        if !self.series.is_empty() {
            let names: Vec<&str> = self.series.iter().map(|s| s.name.as_ref()).collect();
            return format!(
                "{} series across {} categories: {}.",
                names.len(),
                self.categories.len(),
                names.join(", ")
            );
        }
        let unit = self.value_suffix.as_ref();
        let total = self.points.len();
        if total == 0 {
            return "No data.".to_owned();
        }
        let mut parts: Vec<String> = self
            .points
            .iter()
            .take(MAX_SUMMARY_POINTS)
            .map(|p| format!("{} {}{unit}", p.label, p.value))
            .collect();
        if total > MAX_SUMMARY_POINTS {
            parts.push(format!("and {} more", total - MAX_SUMMARY_POINTS));
        }
        format!("{total} values: {}.", parts.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chart::{ChartPoint, ChartSeries};
    use eayui_core::AccessRole;

    #[test]
    fn single_series_summary_lists_labelled_values() {
        let mut arena = UiArena::default();
        let theme = EayTheme::dark();
        let node = Chart::new([ChartPoint::new("Jan", 10.0), ChartPoint::new("Feb", 30.0)])
            .title("Revenue")
            .value_suffix("k")
            .build(&mut arena, &theme);
        let info = arena.accessible(node).expect("chart accessible");
        assert_eq!(info.role, AccessRole::Image);
        assert_eq!(info.label, "Revenue");
        assert_eq!(
            info.description.as_deref(),
            Some("2 values: Jan 10k, Feb 30k.")
        );
    }

    #[test]
    fn long_series_is_abridged_and_multi_series_names_series() {
        let mut arena = UiArena::default();
        let theme = EayTheme::dark();
        let points: Vec<ChartPoint> = (0..14)
            .map(|i| ChartPoint::new(format!("P{i}"), i as f32))
            .collect();
        let node = Chart::new(points).build(&mut arena, &theme);
        let summary = arena.accessible(node).and_then(|i| i.description.clone());
        assert!(summary.unwrap().ends_with("and 2 more."));

        let multi = Chart::multi_series(
            ["Q1", "Q2"],
            [ChartSeries::new(
                "Desktop",
                theme.colors.accent,
                vec![1.0, 2.0],
            )],
        )
        .build(&mut arena, &theme);
        let info = arena.accessible(multi).expect("multi chart accessible");
        assert_eq!(
            info.description.as_deref(),
            Some("1 series across 2 categories: Desktop.")
        );
    }
}
