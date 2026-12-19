//! Squarified treemap layout engine and item/tone data model.

use eayui_core::{Action, ActionId, Rect, Rgba};
use std::borrow::Cow;

/// Semantic tone or category palette for a [`TreemapItem`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TreemapTone {
    /// Cool slate-blue neutral surface.
    #[default]
    Neutral,
    /// Primary theme accent highlight.
    Accent,
    /// Healthy / positive / reclaimable space.
    Success,
    /// Caution / large directory / compute hotspot.
    Warning,
    /// Critical / oversized / alert item.
    Danger,
    /// Cyan / sky informational bucket.
    Info,
    /// Violet / purple creative or AI category.
    Violet,
}

/// Input entry for [`super::TreemapCanvas`].
#[derive(Debug, Clone)]
pub struct TreemapItem<'a> {
    /// Display label for the cell (e.g. directory, crate, or ticker name).
    pub label: Cow<'a, str>,
    /// Optional secondary subtitle or category description.
    pub subtitle: Option<Cow<'a, str>>,
    /// Optional pre-formatted value string (e.g. `"1.84 GB"` or `"$420K"`).
    pub value_label: Option<Cow<'a, str>>,
    /// Optional trend/delta badge (e.g. `"+12.4%"` or `"-3.1%"`).
    pub delta: Option<Cow<'a, str>>,
    /// Positive weight determining area proportion (e.g. bytes or revenue).
    pub weight: f64,
    /// Semantic colour tone for the tile gradient and accent stripe.
    pub tone: TreemapTone,
    /// Optional explicit accent colour override.
    pub custom_color: Option<Rgba>,
    /// Optional action dispatched when the cell is clicked.
    pub action_id: Option<ActionId>,
}

impl<'a> TreemapItem<'a> {
    /// Create a new treemap item with a label and positive weight.
    pub fn new(label: impl Into<Cow<'a, str>>, weight: f64) -> Self {
        Self {
            label: label.into(),
            subtitle: None,
            value_label: None,
            delta: None,
            weight: weight.max(0.0),
            tone: TreemapTone::Neutral,
            custom_color: None,
            action_id: None,
        }
    }

    /// Set a secondary subtitle rendered on medium/large cells and in the inspector.
    pub fn subtitle(mut self, subtitle: impl Into<Cow<'a, str>>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Set an explicit formatted value label (e.g. `"418 KB"` or `"1.8 GB"`).
    pub fn value_label(mut self, value: impl Into<Cow<'a, str>>) -> Self {
        self.value_label = Some(value.into());
        self
    }

    /// Set an optional trend/delta string (e.g. `"+8.2%"` or `"-2.4%"`).
    pub fn delta(mut self, delta: impl Into<Cow<'a, str>>) -> Self {
        self.delta = Some(delta.into());
        self
    }

    /// Set the cell's semantic tone.
    pub const fn tone(mut self, tone: TreemapTone) -> Self {
        self.tone = tone;
        self
    }

    /// Override the tile's accent colour directly.
    pub const fn color(mut self, color: Rgba) -> Self {
        self.custom_color = Some(color);
        self
    }

    /// Attach a click action ID to inspect/select this cell.
    pub fn on_click(mut self, action_id: impl Into<Action>) -> Self {
        self.action_id = Some(action_id.into().id());
        self
    }
}

/// Computed rectangle and metadata for a laid-out treemap cell.
#[derive(Debug, Clone, PartialEq)]
pub struct TreemapCell {
    /// Index into the original slice of [`TreemapItem`]s.
    pub item_index: usize,
    /// Computed logical bounds within the canvas.
    pub rect: Rect,
}

/// Squarified treemap layout (Bruls–Huizing–van Wijk) partitioning `bounds` by item weight.
///
/// Sorts items descending by weight and greedily packs strips along the shorter side
/// to minimize cell aspect ratios while preserving proportional areas.
pub fn layout_treemap(items: &[TreemapItem<'_>], bounds: Rect, gap: f32) -> Vec<TreemapCell> {
    if items.is_empty() || bounds.width <= 0.0 || bounds.height <= 0.0 {
        return Vec::new();
    }

    let mut indices: Vec<usize> = (0..items.len())
        .filter(|&i| items[i].weight > 0.0)
        .collect();
    indices.sort_by(|&a, &b| {
        items[b]
            .weight
            .partial_cmp(&items[a].weight)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let total_weight: f64 = indices.iter().map(|&i| items[i].weight).sum();
    if total_weight <= 0.0 {
        return Vec::new();
    }

    let total_area = f64::from(bounds.width) * f64::from(bounds.height);
    let areas: Vec<(usize, f64)> = indices
        .into_iter()
        .map(|i| (i, (items[i].weight / total_weight) * total_area))
        .collect();

    let mut out = Vec::with_capacity(areas.len());
    let g = gap.max(0.0);
    let mut rem = bounds;
    let mut cursor = 0;

    while cursor < areas.len() && rem.width > 0.5 && rem.height > 0.5 {
        let short = f64::from(rem.width.min(rem.height)).max(1.0);
        let mut strip_end = cursor + 1;
        let mut strip_sum = areas[cursor].1;
        let mut best_worst = worst_ratio(&areas[cursor..strip_end], strip_sum, short);

        while strip_end < areas.len() {
            let next_sum = strip_sum + areas[strip_end].1;
            let next_worst = worst_ratio(&areas[cursor..=strip_end], next_sum, short);
            if next_worst <= best_worst {
                strip_sum = next_sum;
                best_worst = next_worst;
                strip_end += 1;
            } else {
                break;
            }
        }

        let horizontal_strip = rem.width >= rem.height;
        let thickness = (strip_sum / short) as f32;
        let mut offset = 0.0_f32;
        let inset = g * 0.5;

        for &(idx, area) in &areas[cursor..strip_end] {
            let len = if thickness > 0.001 {
                (area as f32) / thickness
            } else {
                0.0
            };
            let raw = if horizontal_strip {
                Rect {
                    x: rem.x,
                    y: rem.y + offset,
                    width: thickness.min(rem.width),
                    height: len.min((rem.height - offset).max(0.0)),
                }
            } else {
                Rect {
                    x: rem.x + offset,
                    y: rem.y,
                    width: len.min((rem.width - offset).max(0.0)),
                    height: thickness.min(rem.height),
                }
            };
            out.push(TreemapCell {
                item_index: idx,
                rect: Rect {
                    x: raw.x + inset,
                    y: raw.y + inset,
                    width: (raw.width - g).max(1.0),
                    height: (raw.height - g).max(1.0),
                },
            });
            offset += len;
        }

        if horizontal_strip {
            rem.x += thickness;
            rem.width = (rem.width - thickness).max(0.0);
        } else {
            rem.y += thickness;
            rem.height = (rem.height - thickness).max(0.0);
        }
        cursor = strip_end;
    }

    out
}

fn worst_ratio(strip: &[(usize, f64)], sum: f64, short: f64) -> f64 {
    if strip.is_empty() || sum <= 0.0 || short <= 0.0 {
        return f64::INFINITY;
    }
    let s2 = sum * sum;
    let w2 = short * short;
    let mut worst = 0.0_f64;
    for &(_, a) in strip {
        if a <= 0.0 {
            continue;
        }
        let r = ((w2 * a) / s2).max(s2 / (w2 * a));
        if r > worst {
            worst = r;
        }
    }
    worst
}
