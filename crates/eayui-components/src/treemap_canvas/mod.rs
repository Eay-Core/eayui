//! GPU-instanced squarified treemap canvas with hatched surface textures and staggered entrance animations.

mod chrome;
mod layout;
mod pattern;

pub use layout::{TreemapCell, TreemapItem, TreemapTone, layout_treemap};
pub use pattern::TreemapPattern;

use crate::BORDER_W;
use eayui_core::{
    Action, ActionId, BoxShadow, CursorStyle, EayTheme, NodeId, Rect, Rgba, UiArena, div, text,
    text_medium, text_mono, text_semibold,
};
use std::borrow::Cow;

mod parts;
#[allow(unused_imports)]
pub(crate) use parts::*;

/// Default spacing between treemap tiles in logical pixels.
const DEFAULT_CELL_GAP: f32 = 4.0;
/// Default inner padding around the treemap tile grid.
const DEFAULT_PADDING: f32 = 6.0;

struct TilePalette {
    accent: Rgba,
    grad_top: Rgba,
    grad_bottom: Rgba,
    hover_bg: Rgba,
    border: Rgba,
    badge_bg: Rgba,
    badge_text: Rgba,
    dark_mode: bool,
}

pub(super) fn tone_base_color(theme: &EayTheme, tone: TreemapTone, custom: Option<Rgba>) -> Rgba {
    if let Some(col) = custom {
        return col;
    }
    let c = &theme.colors;
    match tone {
        TreemapTone::Neutral => Rgba::hex(0x64748B),
        TreemapTone::Accent => c.accent,
        TreemapTone::Success => c.success,
        TreemapTone::Warning => c.warning,
        TreemapTone::Danger => c.danger,
        TreemapTone::Info => c.info,
        TreemapTone::Violet => Rgba::hex(0x8B5CF6),
    }
}

pub(super) fn format_weight(weight: f64, unit: Option<&str>) -> String {
    let num = if weight >= 1_000_000.0 {
        format!("{:.1}M", weight / 1_000_000.0)
    } else if weight >= 10_000.0 {
        format!("{:.1}K", weight / 1_000.0)
    } else if (weight - weight.round()).abs() < 0.05 {
        format!("{:.0}", weight.round())
    } else {
        format!("{:.1}", weight)
    };
    match unit {
        Some(u) if !u.is_empty() => format!("{num} {u}"),
        _ => num,
    }
}

/// Interactive GPU squarified treemap canvas with directional gradients,
/// hatched/cross-hatched/dotted surface patterns, staggered entrance animation,
/// adaptive typography, share bars, legend, and live inspector.
pub struct TreemapCanvas<'a> {
    items: &'a [TreemapItem<'a>],
    width: f32,
    height: f32,
    selected_index: Option<usize>,
    title: Option<Cow<'a, str>>,
    subtitle: Option<Cow<'a, str>>,
    unit: Option<Cow<'a, str>>,
    pattern: TreemapPattern,
    animate: bool,
    animation_key: u64,
    gap: f32,
    padding: f32,
    show_percentages: bool,
    show_legend: bool,
    show_inspector: bool,
    on_pattern_base: Option<ActionId>,
    on_replay: Option<ActionId>,
}

impl<'a> TreemapCanvas<'a> {
    /// Create a new treemap canvas of explicit logical dimensions `(width, height)`.
    pub fn new(items: &'a [TreemapItem<'a>], width: f32, height: f32) -> Self {
        let default_key = ((width.to_bits() as u64) << 32)
            ^ (height.to_bits() as u64)
            ^ (items.len() as u64).wrapping_mul(0x517C_C1B7_2722_0A95);
        Self {
            items,
            width: width.max(1.0),
            height: height.max(1.0),
            selected_index: None,
            title: None,
            subtitle: None,
            unit: None,
            pattern: TreemapPattern::Hatched,
            animate: true,
            animation_key: default_key,
            gap: DEFAULT_CELL_GAP,
            padding: DEFAULT_PADDING,
            show_percentages: true,
            show_legend: false,
            show_inspector: false,
            on_pattern_base: None,
            on_replay: None,
        }
    }

    /// Highlight the cell at `selected_index` with a glowing accent border and inspector focus.
    pub const fn selected(mut self, index: Option<usize>) -> Self {
        self.selected_index = index;
        self
    }

    /// Add an optional header title above the treemap canvas.
    pub fn title(mut self, title: impl Into<Cow<'a, str>>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Add an optional header subtitle shown beneath the title.
    pub fn subtitle(mut self, subtitle: impl Into<Cow<'a, str>>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Set a display unit suffix (e.g. `"KB"`, `"MB"`, `"ms"`) for auto-formatted weights.
    pub fn unit(mut self, unit: impl Into<Cow<'a, str>>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// Choose the GPU surface pattern (`Hatched`, `CrossHatch`, `Dots`, `Auto`, or `Solid`).
    pub const fn pattern(mut self, pattern: TreemapPattern) -> Self {
        self.pattern = pattern;
        self
    }

    /// Enable or disable staggered GPU entrance animations (default `true`).
    pub const fn animate(mut self, animate: bool) -> Self {
        self.animate = animate;
        self
    }

    /// Set an explicit animation key; bumping this value replays the entrance cascade.
    pub const fn animation_key(mut self, key: u64) -> Self {
        self.animation_key = key;
        self
    }

    /// Customize the gap between adjacent tiles in logical pixels.
    pub const fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Customize the inner canvas padding around the tile grid.
    pub const fn padding(mut self, padding: f32) -> Self {
        self.padding = padding;
        self
    }

    /// Show or hide automatic share percentages inside tiles (default `true`).
    pub const fn show_percentages(mut self, show: bool) -> Self {
        self.show_percentages = show;
        self
    }

    /// Show or hide the compact colour-keyed legend bar below the canvas.
    pub const fn show_legend(mut self, show: bool) -> Self {
        self.show_legend = show;
        self
    }

    /// Show or hide the built-in selected-cell inspector strip at the bottom.
    pub const fn show_inspector(mut self, show: bool) -> Self {
        self.show_inspector = show;
        self
    }

    /// Attach base [`ActionId`] for pattern switcher chips in the header (`base + 0..5`).
    pub fn on_pattern<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_pattern_base = Some(eayui_core::indexed(make));
        self
    }

    /// Attach an [`ActionId`] for a `Replay` button in the header to re-trigger the entrance wave.
    pub fn on_replay(mut self, action: impl Into<Action>) -> Self {
        self.on_replay = Some(action.into().id());
        self
    }

    /// Build the treemap canvas into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let total_weight: f64 = self.items.iter().map(|i| i.weight.max(0.0)).sum();
        let pad = self
            .padding
            .clamp(0.0, (self.width.min(self.height) * 0.25).max(0.0));
        let inner_bounds = Rect {
            x: pad,
            y: pad,
            width: (self.width - pad * 2.0).max(1.0),
            height: (self.height - pad * 2.0).max(1.0),
        };
        let cells = layout_treemap(self.items, inner_bounds, self.gap);
        let mut cell_nodes = Vec::with_capacity(cells.len());

        for (order_idx, cell) in cells.into_iter().enumerate() {
            let item = &self.items[cell.item_index];
            let is_selected = self.selected_index == Some(cell.item_index);
            let share = if total_weight > 0.0 {
                (item.weight / total_weight) * 100.0
            } else {
                0.0
            };
            cell_nodes.push(self.build_cell(
                arena,
                theme,
                item,
                order_idx,
                &cell.rect,
                share,
                is_selected,
            ));
        }

        let has_chrome = self.title.is_some()
            || self.show_legend
            || self.show_inspector
            || self.on_pattern_base.is_some()
            || self.on_replay.is_some();
        let canvas = div()
            .w(self.width)
            .h(self.height)
            .bg(c.canvas)
            .border(if has_chrome { 0.0 } else { BORDER_W }, c.border)
            .rounded(if has_chrome { 0.0 } else { theme.radius.md })
            .clip()
            .children(cell_nodes)
            .build(arena);

        if !has_chrome {
            return canvas;
        }

        let mut sections = Vec::with_capacity(4);
        if self.title.is_some() || self.on_pattern_base.is_some() || self.on_replay.is_some() {
            let title = self.title.as_deref().unwrap_or("Treemap");
            sections.push(self.build_header(arena, theme, title, total_weight));
        }
        sections.push(canvas);
        if self.show_legend {
            sections.push(self.build_legend(arena, theme, total_weight));
        }
        if self.show_inspector {
            sections.push(self.build_inspector(arena, theme, total_weight));
        }

        div()
            .col()
            .w(self.width)
            .clip()
            .rounded(theme.radius.lg)
            .bg(c.surface)
            .border(BORDER_W, c.border)
            .children(sections)
            .build(arena)
    }

    #[allow(clippy::too_many_arguments)]
    fn build_cell(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        item: &TreemapItem<'_>,
        order_idx: usize,
        rect: &Rect,
        share: f64,
        is_selected: bool,
    ) -> NodeId {
        let c = &theme.colors;
        let pal = resolve_tile_palette(theme, item.tone, item.custom_color, is_selected);
        let (w, h) = (rect.width, rect.height);

        // Staggered GPU entrance curve: scale pop + upward glide + fade-in
        let enter_t = if self.animate {
            let tile_key = self
                .animation_key
                .wrapping_add((order_idx as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
            arena.animate_stagger(tile_key, order_idx as f32 * 0.055, 0.44)
        } else {
            1.0
        };

        let mut tile = div()
            .col()
            .absolute()
            .inset(Some(rect.y), None, None, Some(rect.x))
            .w(w)
            .h(h)
            .bg_linear(145.0, pal.grad_top, pal.grad_bottom)
            .hover_bg(pal.hover_bg)
            .border(if is_selected { 1.75 } else { BORDER_W }, pal.border)
            .rounded(theme.radius.sm + 2.0)
            .shadow_inset(0.0, 1.0, 0.0, 0.0, Rgba::rgba8(255, 255, 255, 20))
            .clip();

        if self.animate && enter_t < 0.999 {
            tile = tile
                .scale(0.84 + 0.16 * enter_t)
                .translate(0.0, (1.0 - enter_t) * 12.0)
                .opacity(enter_t.clamp(0.0, 1.0));
        }

        if is_selected {
            tile = tile.box_shadow(BoxShadow::new(
                0.0,
                3.0,
                10.0,
                -1.0,
                pal.accent.with_alpha(0.32),
            ));
        }
        if let Some(action) = item.action_id {
            tile = tile
                .on_click(Action::from_id(action))
                .accessible(
                    eayui_core::Accessible::new(
                        eayui_core::AccessRole::Button,
                        item.label.as_ref(),
                    )
                    .selected(is_selected),
                )
                .cursor(CursorStyle::Pointer);
        }

        // Background GPU pattern layer (diagonal hatch / cross-hatch / dot matrix)
        let eff_pattern = self.pattern.resolve_for_tile(item.tone, order_idx);
        let pattern_nodes = pattern::emit_pattern_overlay(
            arena,
            eff_pattern,
            w,
            h,
            pal.accent,
            is_selected,
            pal.dark_mode,
            enter_t * enter_t,
        );
        if !pattern_nodes.is_empty() {
            tile = tile.children(pattern_nodes);
        }

        // Top luminous accent stripe
        if h >= 32.0 && w >= 42.0 {
            let stripe = div()
                .w_full()
                .h(if is_selected { 3.0 } else { 2.0 })
                .bg(pal.accent.with_alpha(if is_selected { 0.95 } else { 0.78 }))
                .build(arena);
            tile = tile.child(stripe);
        }

        let val_str = item
            .value_label
            .as_deref()
            .map(String::from)
            .unwrap_or_else(|| format_weight(item.weight, self.unit.as_deref()));
        let pct_str = format!("{share:.1}%");

        if w >= 132.0 && h >= 76.0 {
            let dot = div()
                .w(7.0)
                .h(7.0)
                .rounded(theme.radius.full)
                .bg(pal.accent)
                .build(arena);
            let title_row = div()
                .row()
                .items_center()
                .gap(6.0)
                .child(dot)
                .child(text_semibold(arena, item.label.as_ref(), c.text, 12.0))
                .build(arena);
            let mut top_row = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(6.0)
                .child(title_row);
            if self.show_percentages {
                let pct_chip = div()
                    .px(5.0)
                    .py(1.5)
                    .rounded(theme.radius.sm)
                    .bg(pal.badge_bg)
                    .child(text_mono(arena, pct_str, pal.badge_text, 10.0))
                    .build(arena);
                top_row = top_row.child(pct_chip);
            }

            let mut upper = div().col().w_full().gap(3.0).child(top_row.build(arena));
            if let Some(ref sub) = item.subtitle
                && h >= 92.0
            {
                upper = upper.child(text(arena, sub.as_ref(), c.text_muted, 10.5));
            }

            let mut footer_meta = div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(6.0)
                .child(text_mono(arena, val_str, c.text, 11.0));
            if let Some(ref delta) = item.delta {
                let d_col = if delta.starts_with('-') {
                    c.danger
                } else {
                    c.success
                };
                footer_meta = footer_meta.child(
                    div()
                        .px(5.0)
                        .py(1.0)
                        .rounded(theme.radius.sm)
                        .bg(d_col.with_alpha(0.18))
                        .child(text_mono(arena, delta.as_ref(), d_col, 9.5))
                        .build(arena),
                );
            }

            let bar_w = ((w - 20.0) * (share as f32 / 100.0).clamp(0.06, 1.0) * enter_t).max(6.0);
            let bar = div()
                .w_full()
                .h(3.0)
                .rounded(theme.radius.full)
                .bg(c.border.with_alpha(0.40))
                .clip()
                .child(
                    div()
                        .w(bar_w)
                        .h(3.0)
                        .rounded(theme.radius.full)
                        .bg(pal.accent)
                        .build(arena),
                )
                .build(arena);

            let body = div()
                .col()
                .w_full()
                .grow(1.0)
                .justify_between()
                .px(9.0)
                .py(7.0)
                .gap(4.0)
                .child(upper.build(arena))
                .child(
                    div()
                        .col()
                        .w_full()
                        .gap(4.0)
                        .child(footer_meta.build(arena))
                        .child(bar)
                        .build(arena),
                )
                .build(arena);
            tile = tile.child(body);
        } else if w >= 78.0 && h >= 44.0 {
            let dot = div()
                .w(6.0)
                .h(6.0)
                .rounded(theme.radius.full)
                .bg(pal.accent)
                .build(arena);
            let title_row = div()
                .row()
                .items_center()
                .gap(5.0)
                .child(dot)
                .child(text_semibold(arena, item.label.as_ref(), c.text, 11.0))
                .build(arena);
            let sub_txt = if self.show_percentages {
                if item.value_label.is_some() || self.unit.is_some() {
                    format!("{val_str} · {share:.0}%")
                } else {
                    pct_str
                }
            } else {
                val_str
            };
            let body = div()
                .col()
                .w_full()
                .grow(1.0)
                .justify_between()
                .px(7.0)
                .py(5.0)
                .gap(2.0)
                .child(title_row)
                .child(text_mono(arena, sub_txt, c.text_muted, 10.0))
                .build(arena);
            tile = tile.child(body);
        } else if w >= 44.0 && h >= 22.0 {
            let body = div()
                .row()
                .w_full()
                .items_center()
                .px(5.0)
                .py(3.0)
                .gap(4.0)
                .child(text_medium(arena, item.label.as_ref(), c.text, 10.0))
                .build(arena);
            tile = tile.child(body);
        }

        tile.build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_treemap_should_stay_within_bounds_and_preserve_total_area() {
        let items = [
            TreemapItem::new("target", 60.0),
            TreemapItem::new("node_modules", 30.0),
            TreemapItem::new(".git", 10.0),
        ];
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: 400.0,
            height: 200.0,
        };

        let cells = layout_treemap(&items, bounds, 0.0);
        assert_eq!(cells.len(), 3);

        let total_area: f32 = cells.iter().map(|c| c.rect.width * c.rect.height).sum();
        assert!((total_area - 80_000.0).abs() < 1.0);
        for cell in &cells {
            assert!(cell.rect.x >= -0.01);
            assert!(cell.rect.y >= -0.01);
            assert!(cell.rect.x + cell.rect.width <= bounds.width + 0.01);
            assert!(cell.rect.y + cell.rect.height <= bounds.height + 0.01);
        }
    }

    #[test]
    fn treemap_canvas_should_attach_click_actions_to_cells() {
        let mut arena = UiArena::default();
        let theme = EayTheme::default();
        let items = [
            TreemapItem::new("src", 70.0)
                .tone(TreemapTone::Accent)
                .on_click(Action::from_id(501)),
            TreemapItem::new("assets", 30.0)
                .tone(TreemapTone::Warning)
                .on_click(Action::from_id(502)),
        ];

        let root = TreemapCanvas::new(&items, 320.0, 160.0)
            .selected(Some(0))
            .animate(false)
            .build(&mut arena, &theme);

        assert_eq!(arena.nodes[root].children.len(), 2);
        let first_cell = arena.nodes[root].children[0];
        assert_eq!(arena.nodes[first_cell].on_click, Some(501));
    }
}
