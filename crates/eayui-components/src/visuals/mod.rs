//! Visual and data-chart components: [`Carousel`] and [`Chart`].

mod carousel;
mod carousel_types;
#[cfg(test)]
mod tests;

pub use carousel::Carousel;
pub use carousel_types::{
    CarouselAlign, CarouselApi, CarouselDirection, CarouselItem, CarouselNavButton,
    CarouselOptions, CarouselOrientation, step_slide_index, wrap_slide_index,
};
pub use crate::chart::{
    Chart, ChartConfig, ChartConfigEntry, ChartCurve, ChartDirection, ChartDotStyle,
    ChartFillPattern, ChartKind, ChartLegend, ChartLegendItem, ChartPieLabelMode, ChartPoint,
    ChartRadarGrid, ChartRadialMode, ChartSeries, ChartStyle, ChartTooltip, ChartTooltipEntry,
    ChartTooltipIndicator, ResolvedChartStyle, chart_blue_palette, chart_dark_palette,
    chart_light_palette, compute_y_ticks, format_chart_value, gpu_trending_up_icon,
    interpolate_wave_samples, normalize_chart_heights, resolve_chart_style,
};
