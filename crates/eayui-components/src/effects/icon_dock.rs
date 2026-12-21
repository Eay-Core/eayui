//! `IconDock`: macOS-style launcher dock whose icons magnify near the pointer.

use crate::{Icon, IconKind};
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, CursorStyle, EayTheme, FontWeight, Gradient,
    LiquidGlass, NodeId, Rgba, UiArena, div, text_medium, text_no_wrap, text_weighted,
};

/// Width of a [`DockItem::divider`] line including its margins.
const DIVIDER_W: f32 = 13.0;

/// One launcher entry in an [`IconDock`].
#[derive(Debug, Clone, Copy)]
pub struct DockItem<'a> {
    icon: IconKind,
    label: &'a str,
    action: ActionId,
    active: bool,
    color: Option<Rgba>,
    badge: u32,
    divider: bool,
}

impl<'a> DockItem<'a> {
    /// Creates an entry showing `icon`, labelled `label`, dispatching `action`.
    #[must_use]
    pub fn new(icon: IconKind, label: &'a str, action: impl Into<Action>) -> Self {
        Self {
            icon,
            label,
            action: action.into().id(),
            active: false,
            color: None,
            badge: 0,
            divider: false,
        }
    }

    /// Draws the icon white on an app-style tile filled with `color`.
    #[must_use]
    pub const fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }

    /// Shows a red count badge (hidden at `0`).
    #[must_use]
    pub const fn badge(mut self, count: u32) -> Self {
        self.badge = count;
        self
    }

    /// Draws a thin separator line before this item.
    #[must_use]
    pub const fn divider(mut self) -> Self {
        self.divider = true;
        self
    }

    /// Shows the "running" dot under the icon.
    #[must_use]
    pub const fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}

/// Magnification of an icon whose centre is `dist` px from the pointer:
/// `1.0` under the pointer, falling smoothly to `0.0` at `reach`.
#[must_use]
pub fn dock_magnification(dist: f32, reach: f32) -> f32 {
    let x = (1.0 - dist.abs() / reach.max(1.0)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Frosted launcher bar: icons grow as the pointer approaches (pushing their
/// neighbours aside) and the hovered one shows its label above it.
#[derive(Debug, Clone)]
pub struct IconDock<'a> {
    key: u64,
    items: Vec<DockItem<'a>>,
    base: f32,
    max: f32,
    glass: Option<LiquidGlass>,
}

/// Resting centre x of each item (bar-local), accounting for dividers.
fn rest_centers(items: &[DockItem<'_>], base: f32, gap: f32, pad: f32) -> Vec<f32> {
    let mut x = pad;
    items
        .iter()
        .map(|it| {
            if it.divider {
                x += DIVIDER_W + gap;
            }
            let c = x + base / 2.0;
            x += base + gap;
            c
        })
        .collect()
}

impl<'a> IconDock<'a> {
    /// Creates a dock; `key` must be stable and unique among docks.
    #[must_use]
    pub fn new(key: u64, items: impl IntoIterator<Item = DockItem<'a>>) -> Self {
        Self {
            key,
            items: items.into_iter().collect(),
            base: 40.0,
            max: 64.0,
            glass: None,
        }
    }

    /// Renders the bar as [`LiquidGlass`] instead of a frosted surface.
    #[must_use]
    pub const fn glass(mut self, glass: LiquidGlass) -> Self {
        self.glass = Some(glass);
        self
    }

    /// Resting and fully magnified tile sizes (defaults `40` and `64`).
    #[must_use]
    pub const fn sizes(mut self, base: f32, max: f32) -> Self {
        self.base = base;
        self.max = max;
        self
    }

    /// Emits the dock into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let track = 0x444F_434B_0000_0000 ^ self.key;
        let (gap, pad) = (6.0, 8.0);
        // Hit-test against the resting layout so the target never chases the pointer.
        let pointer_x = arena.pointer_in(track).map(|(x, _, _)| x);
        let centers = rest_centers(&self.items, self.base, gap, pad);
        let on_glass = self.glass.map(|g| g.dark);
        let ink = match on_glass {
            Some(true) => Rgba::rgba8(255, 255, 255, 210),
            Some(false) => Rgba::rgba8(20, 20, 24, 200),
            None => c.accent,
        };
        let mut tiles = Vec::with_capacity(self.items.len() * 2);
        for (i, it) in self.items.iter().enumerate() {
            let rest_center = centers[i];
            if it.divider {
                tiles.push(
                    div()
                        .w(1.0)
                        .h(self.base * 0.8)
                        .mx(6.0)
                        .mb(10.0)
                        .bg(ink.with_alpha(0.3))
                        .build(arena),
                );
            }
            let target = pointer_x.map_or(0.0, |px| {
                dock_magnification(px - rest_center, self.base * 2.6)
            });
            let m = arena.animate_value(track ^ ((i as u64 + 1) << 40), target);
            let size = self.base + (self.max - self.base) * m;
            let glyph_col = match (it.color, it.active) {
                (Some(_), _) => Rgba::rgba8(255, 255, 255, 255),
                (None, true) => c.accent,
                (None, false) => c.text,
            };
            let icon = Icon::new(it.icon)
                .size(size * 0.46)
                .color(glyph_col)
                .build(arena, theme);
            let mut kids = vec![icon];
            if it.badge > 0 {
                let n = text_weighted(
                    arena,
                    it.badge.to_string(),
                    Rgba::rgba8(255, 255, 255, 255),
                    10.5,
                    FontWeight::SemiBold,
                );
                kids.push(
                    div()
                        .absolute()
                        .inset(Some(-5.0), Some(-5.0), None, None)
                        .h(18.0)
                        .min_w(18.0)
                        .px(5.0)
                        .rounded(9.0)
                        .bg(Rgba::hex(0xFF3B30))
                        .row()
                        .items_center()
                        .justify_center()
                        .child(n)
                        .build(arena),
                );
            }
            let mut tile = div()
                .row()
                .w(size)
                .h(size)
                .shrink_0()
                .items_center()
                .justify_center()
                .rounded(size * 0.23)
                .box_shadow(theme.shadow.sm)
                .cursor(CursorStyle::Pointer)
                .on_click(Action::from_id(it.action))
                .accessible(Accessible::new(AccessRole::Button, it.label).current(it.active))
                .children(kids);
            tile = match it.color {
                Some(col) => {
                    tile.bg_gradient(Gradient::linear_stops(180.0, &[col, col.with_alpha(0.78)]))
                }
                None => tile.bg(c.elevated).border(1.0, c.border),
            };
            let tile = tile.build(arena);
            let dot = div()
                .w(4.0)
                .shrink_0()
                .h(4.0)
                .rounded(2.0)
                .bg(if it.active { ink } else { ink.with_alpha(0.0) })
                .build(arena);
            let mut col = Vec::with_capacity(3);
            if m > 0.85 {
                let lbl = text_medium(arena, it.label, c.text, theme.type_scale.caption);
                col.push(
                    div()
                        .shrink_0()
                        .px(8.0)
                        .py(3.0)
                        .bg(c.surface)
                        .border(1.0, c.border)
                        .rounded(theme.radius.sm)
                        .opacity(((m - 0.85) / 0.15).min(1.0))
                        .child(text_no_wrap(arena, lbl))
                        .build(arena),
                );
            }
            col.extend([tile, dot]);
            // Fixed-height slot: a magnified tile overflows upwards out of
            // the bar (macOS-style) instead of growing the bar itself.
            tiles.push(
                div()
                    .col()
                    .h(self.base + 8.0)
                    .shrink_0()
                    .items_center()
                    .justify_end()
                    .gap(4.0)
                    .children(col)
                    .build(arena),
            );
        }
        let bar = div()
            .row()
            .items_end()
            .gap(gap)
            .px(pad)
            .pt(pad)
            .pb(4.0)
            .rounded(theme.radius.lg * 1.4)
            .track_bounds(track)
            .children(tiles);
        let bar = match self.glass {
            Some(g) => bar.liquid_glass(g),
            None => bar
                .bg(c.surface.with_alpha(0.75))
                .backdrop_blur(12.0)
                .border(1.0, c.border),
        }
        .build(arena);
        // Reserve the magnified height so the page does not jump while hovering.
        div()
            .col()
            .h(self.max + 48.0)
            .justify_end()
            .items_center()
            .accessible(Accessible::new(AccessRole::Toolbar, "Dock"))
            .child(bar)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn magnification_should_peak_under_pointer_and_fade_to_zero() {
        assert_eq!(dock_magnification(0.0, 100.0), 1.0);
        assert!(dock_magnification(50.0, 100.0) > 0.4);
        assert_eq!(dock_magnification(-100.0, 100.0), 0.0);
        assert_eq!(dock_magnification(400.0, 100.0), 0.0);
    }

    #[test]
    fn magnified_icon_should_overflow_up_without_growing_the_bar() {
        let bar_and_tile = |magnified: bool| {
            let mut arena = UiArena::default();
            let mut text = eayui_core::text::TextEngine::new();
            if magnified {
                let k = (0x444F_434B_0000_0000_u64 ^ 7) ^ (1 << 40);
                arena.animated_values.insert(k, (1.0, 1.0));
            }
            let root = IconDock::new(
                7,
                [DockItem::new(IconKind::Folder, "a", Action::from_id(1))],
            )
            .sizes(40.0, 64.0)
            .build(&mut arena, &EayTheme::dark());
            eayui_core::layout::compute_layout(&mut arena, root, 400.0, 300.0, &mut text)
                .expect("layout");
            let bar = arena.nodes[root].children[0];
            let slot = arena.nodes[bar].children[0];
            let tile = *arena.nodes[slot]
                .children
                .iter()
                .rev()
                .nth(1)
                .expect("tile");
            (
                arena.nodes[bar].computed_bounds,
                arena.nodes[tile].computed_bounds,
            )
        };
        let (rest_bar, _) = bar_and_tile(false);
        let (big_bar, big_tile) = bar_and_tile(true);
        assert_eq!(rest_bar.height, big_bar.height);
        assert!(big_tile.height > 60.0);
        assert!(big_tile.y < big_bar.y, "tile should rise above the bar");
    }

    #[test]
    fn dividers_should_shift_the_rest_centres_after_them() {
        let items = [
            DockItem::new(IconKind::Folder, "a", Action::from_id(1)),
            DockItem::new(IconKind::Folder, "b", Action::from_id(2)).divider(),
        ];
        let c = rest_centers(&items, 40.0, 6.0, 8.0);
        assert_eq!(c[0], 28.0);
        assert_eq!(c[1], 8.0 + 46.0 + DIVIDER_W + 6.0 + 20.0);
    }
}
