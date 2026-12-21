use std::borrow::Cow;

use eayui_core::{Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text_medium};

use super::tooltip::ChartTooltipEntry;
use super::types::ChartSeries;
#[cfg(doc)]
use super::{Chart, ChartTooltip};

/// Returns the default 5-stop light-mode chart palette (`--chart-1` .. `--chart-5`).
/// Prefer `theme.colors.chart`, which follows the active theme.
#[must_use]
pub fn chart_light_palette() -> [Rgba; 5] {
    eayui_core::theme::CHART_LIGHT
}

/// Returns the default 5-stop dark-mode chart palette (`--chart-1` .. `--chart-5`).
/// Prefer `theme.colors.chart`, which follows the active theme.
#[must_use]
pub fn chart_dark_palette() -> [Rgba; 5] {
    eayui_core::theme::CHART_DARK
}

/// Single decoupled key definition inside a [`ChartConfig`], holding a human-readable
/// label and light/dark colour tokens independent of raw chart data.
#[derive(Debug, Clone)]
pub struct ChartConfigEntry<'a> {
    /// Data key referenced by series, tooltips, or legends (e.g. `"desktop"`, `"chrome"`).
    pub key: Cow<'a, str>,
    /// Human-readable display label (e.g. `"Desktop"`, `"Chrome"`).
    pub label: Cow<'a, str>,
    /// Primary (light-mode or fixed) swatch colour.
    pub color: Rgba,
    /// Optional dark-mode override colour (mirrors `theme: { light, dark }`).
    pub dark_color: Option<Rgba>,
}

impl<'a> ChartConfigEntry<'a> {
    /// Creates a new [`ChartConfigEntry`] with a fixed colour across light and dark modes.
    #[must_use]
    pub fn new(key: impl Into<Cow<'a, str>>, label: impl Into<Cow<'a, str>>, color: Rgba) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            color,
            dark_color: None,
        }
    }

    /// Defines separate `light` and `dark` colours for this entry.
    #[must_use]
    pub fn theme(mut self, light: Rgba, dark: Rgba) -> Self {
        self.color = light;
        self.dark_color = Some(dark);
        self
    }

    /// Resolves the active colour for the given [`EayTheme`] polarity.
    #[must_use]
    pub fn resolve_color(&self, theme: &EayTheme) -> Rgba {
        let bg = theme.colors.canvas;
        let is_dark = (0.299 * bg.r + 0.587 * bg.g + 0.114 * bg.b) < 0.5;
        if is_dark {
            self.dark_color.unwrap_or(self.color)
        } else {
            self.color
        }
    }
}

/// Decoupled chart configuration mapping data keys to labels and theme-aware colours.
///
/// Mirrors shadcn's `ChartConfig`: share one configuration object across multiple
/// [`Chart`], [`ChartTooltip`], and [`ChartLegend`] instances without duplicating
/// labels or colour tokens inside data rows.
#[derive(Debug, Clone, Default)]
pub struct ChartConfig<'a> {
    entries: Vec<ChartConfigEntry<'a>>,
}

impl<'a> ChartConfig<'a> {
    /// Creates a [`ChartConfig`] from an iterator of [`ChartConfigEntry`] definitions.
    #[must_use]
    pub fn new(entries: impl IntoIterator<Item = ChartConfigEntry<'a>>) -> Self {
        Self {
            entries: entries.into_iter().collect(),
        }
    }

    /// Returns all entries in declaration order.
    #[must_use]
    pub fn entries(&self) -> &[ChartConfigEntry<'a>] {
        &self.entries
    }

    /// Looks up a config entry by its data `key`.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&ChartConfigEntry<'a>> {
        self.entries.iter().find(|e| e.key.as_ref() == key)
    }

    /// Resolves the display label for `key`, falling back to `key` if absent.
    #[must_use]
    pub fn label_for<'b>(&'b self, key: &'b str) -> &'b str {
        self.get(key).map_or(key, |e| e.label.as_ref())
    }

    /// Resolves the theme-aware colour for `key`, falling back to `fallback`.
    #[must_use]
    pub fn color_for(&self, key: &str, theme: &EayTheme, fallback: Rgba) -> Rgba {
        self.get(key).map_or(fallback, |e| e.resolve_color(theme))
    }

    /// Builds a [`ChartSeries`] for `key` using the label and colour resolved from this config.
    #[must_use]
    pub fn series(
        &self,
        key: &str,
        theme: &EayTheme,
        values: impl IntoIterator<Item = f32>,
    ) -> ChartSeries<'a> {
        if let Some(entry) = self.get(key) {
            ChartSeries::new(entry.label.clone(), entry.resolve_color(theme), values)
        } else {
            ChartSeries::new(Cow::Owned(key.to_owned()), theme.colors.accent, values)
        }
    }

    /// Builds a [`ChartTooltipEntry`] for `key` using the label and colour resolved from this config.
    #[must_use]
    pub fn tooltip_entry(
        &self,
        key: &str,
        value: impl Into<Cow<'a, str>>,
        theme: &EayTheme,
    ) -> ChartTooltipEntry<'a> {
        if let Some(entry) = self.get(key) {
            ChartTooltipEntry::new(entry.label.clone(), value, entry.resolve_color(theme))
        } else {
            ChartTooltipEntry::new(Cow::Owned(key.to_owned()), value, theme.colors.accent)
        }
    }
}

/// Single swatch item rendered inside a standalone [`ChartLegend`].
#[derive(Debug, Clone)]
pub struct ChartLegendItem<'a> {
    /// Display label beside the swatch.
    pub label: Cow<'a, str>,
    /// Swatch colour.
    pub color: Rgba,
    /// When `true`, renders muted to indicate a hidden series.
    pub hidden: bool,
    /// Optional click action ID to toggle series visibility.
    pub on_toggle: Option<ActionId>,
}

impl<'a> ChartLegendItem<'a> {
    /// Creates a visible [`ChartLegendItem`].
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, color: Rgba) -> Self {
        Self {
            label: label.into(),
            color,
            hidden: false,
            on_toggle: None,
        }
    }

    /// Marks this legend item as hidden/muted.
    #[must_use]
    pub fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }

    /// Attaches a click action ID to toggle the associated series.
    #[must_use]
    pub fn on_toggle(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle = Some(action.into().id());
        self
    }
}

/// Standalone composable [`ChartLegend`] mirroring shadcn's `<ChartLegend />`
/// and `<ChartLegendContent />`, supporting custom `nameKey` labels and toggles.
#[derive(Debug, Clone)]
pub struct ChartLegend<'a> {
    items: Vec<ChartLegendItem<'a>>,
    centered: bool,
}

impl<'a> ChartLegend<'a> {
    /// Creates a [`ChartLegend`] from explicit [`ChartLegendItem`]s.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = ChartLegendItem<'a>>) -> Self {
        Self {
            items: items.into_iter().collect(),
            centered: true,
        }
    }

    /// Creates a [`ChartLegend`] directly from a [`ChartConfig`] and active `theme`.
    #[must_use]
    pub fn from_config(config: &ChartConfig<'a>, theme: &EayTheme) -> Self {
        let items = config
            .entries()
            .iter()
            .map(|e| ChartLegendItem::new(e.label.clone(), e.resolve_color(theme)))
            .collect();
        Self {
            items,
            centered: true,
        }
    }

    /// Aligns legend items centered (`true`, default) or start-aligned (`false`).
    #[must_use]
    pub fn centered(mut self, centered: bool) -> Self {
        self.centered = centered;
        self
    }

    /// Emits the legend row into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let nodes: Vec<NodeId> = self
            .items
            .iter()
            .map(|item| {
                let swatch_col = if item.hidden {
                    c.border_strong
                } else {
                    item.color
                };
                let txt_col = if item.hidden {
                    c.text_muted
                } else {
                    c.text_secondary
                };
                let swatch = div()
                    .w(8.0)
                    .h(8.0)
                    .bg(swatch_col)
                    .rounded(2.0)
                    .shrink_0()
                    .build(arena);
                let lbl = text_medium(arena, item.label.as_ref(), txt_col, 11.5);
                let mut pill = div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .px(6.0)
                    .py(3.0)
                    .rounded(theme.radius.sm)
                    .hover_bg(c.hover)
                    .children([swatch, lbl]);
                if let Some(act) = item.on_toggle {
                    pill = pill.on_click(Action::from_id(act)).accessible(
                        eayui_core::Accessible::new(
                            eayui_core::AccessRole::Button,
                            format!("Toggle series {}", item.label),
                        )
                        .checked(!item.hidden),
                    );
                }
                pill.build(arena)
            })
            .collect();

        let mut row = div()
            .row()
            .w_full()
            .items_center()
            .gap(10.0)
            .children(nodes);
        if self.centered {
            row = row.justify_center();
        }
        row.build(arena)
    }
}
