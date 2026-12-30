//! Rich interactive workspace & data widgets: [`TransferList`], [`FilterBar`],
//! [`QueryBuilder`], [`RotaryKnob`], [`Sparkline`], [`DotMatrix`], [`ShortcutInput`], and [`SpotlightTour`].

mod dot_matrix;
mod filter_bar;
mod json_tree;
mod query_builder;
mod query_builder_model;
mod rotary_knob;
mod shortcut_input;
mod sparkline;
mod spotlight_tour;
mod transfer_list;

pub use dot_matrix::{
    DotMatrix, DotMatrixStyle, ResolvedDotMatrixStyle, dot_band, resolve_dot_matrix_style,
};
pub use filter_bar::{
    FilterBar, FilterBarStyle, FilterChip, FilterPreset, ResolvedFilterBarStyle,
    resolve_filter_bar_style,
};
pub use json_tree::{JsonNode, JsonTree};
pub use query_builder::QueryBuilder;
pub use query_builder_model::{
    ParameterizedQuery, QueryCombinator, QueryOperator, QueryRule, format_query_parameterized,
    format_query_sql,
};
pub use rotary_knob::{
    ResolvedRotaryKnobStyle, RotaryKnob, RotaryKnobSize, RotaryKnobStyle, RotaryKnobTone,
    resolve_rotary_knob_style, rotary_value_from_drag,
};
pub use shortcut_input::{
    ResolvedShortcutInputStyle, ShortcutInput, ShortcutInputStyle, format_shortcut_keys,
    resolve_shortcut_input_style,
};
pub use sparkline::{
    ResolvedSparklineStyle, Sparkline, SparklineStyle, SparklineTone, SparklineVariant,
    resolve_sparkline_style, sparkline_delta,
};
pub use spotlight_tour::{
    ResolvedSpotlightTourStyle, SpotlightTour, SpotlightTourStyle, TourStep,
    resolve_spotlight_tour_style,
};
pub use transfer_list::{
    ResolvedTransferListStyle, TransferItem, TransferList, TransferListStyle,
    resolve_transfer_list_style,
};
