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
    Chart, ChartFillPattern, ChartKind, ChartPoint, ChartSeries, ChartStyle, ResolvedChartStyle,
    compute_y_ticks, format_chart_value, interpolate_wave_samples, normalize_chart_heights,
    resolve_chart_style,
};
