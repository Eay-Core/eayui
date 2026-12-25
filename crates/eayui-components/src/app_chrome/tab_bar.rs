//! [`FloatingTabBar`]: a floating capsule of tabs whose selection can be picked up and
//! dragged. Proportions and motion follow `rust-glass` (MIT/Apache-2.0,
//! <https://github.com/MasterKPG/rust-glass>).

use super::BottomNavItem;
use crate::glass_lens::OnGlass;
use crate::thumb::{Flex, SlideRow, Thumb, tuned};
use crate::{BORDER_W, Icon};
use eayui_core::{
    AccessRole, Accessible, Action, EayTheme, FocusNav, LiquidGlass, NodeId, Rgba, UiArena, div,
    rubber_band, text_no_wrap, text_semibold,
};

/// Space between the bar's outline and the selection.
const PAD: f32 = 4.0;
/// Free space kept beside the bar in a narrow window.
const MARGIN: f32 = 16.0;

/// Sizes of a [`FloatingTabBar`] in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TabBarMetrics {
    /// Distance between the centres of neighbouring tabs.
    pub pitch: f32,
    /// Selection at rest.
    pub pill: (f32, f32),
    /// Selection while it is held.
    pub lifted: (f32, f32),
    /// Whole bar.
    pub bar: (f32, f32),
}

/// Sizes of a bar with `tabs` tabs: tabs move closer when the window (`viewport_w`) is too
/// narrow for their usual distance.
#[must_use]
pub fn resolve_tab_bar_metrics(tabs: usize, viewport_w: f32) -> TabBarMetrics {
    let n = tabs.max(1) as f32;
    // The selection is a little wider than the distance between tabs.
    let room = (viewport_w - 2.0 * (MARGIN + PAD) - 9.0) / n;
    let pitch = if viewport_w > 0.0 {
        room.clamp(44.0, 77.0)
    } else {
        77.0
    };
    let pill = (pitch + 9.0, 54.0);
    TabBarMetrics {
        pitch,
        pill,
        lifted: (pitch * 1.45, 77.0),
        bar: (pitch * (n - 1.0) + pill.0 + 2.0 * PAD, pill.1 + 2.0 * PAD),
    }
}

/// Floating capsule tab bar for the bottom of a screen. Tap a tab, or hold the selection and
/// drag it: it lifts, follows the pointer and selects the tab it is let go over.
///
/// With [`Self::glass`] the bar is [`LiquidGlass`] and the held selection a clear blob that
/// bends the labels beneath it.
pub struct FloatingTabBar {
    items: Vec<BottomNavItem>,
    active: usize,
    glass: bool,
}

impl FloatingTabBar {
    /// Creates a [`FloatingTabBar`] over `items` with tab `active` selected. Items whose action
    /// is [`eayui_core::AUTO_ACTION`] make it uncontrolled.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = BottomNavItem>, active: usize) -> Self {
        Self {
            items: items.into_iter().collect(),
            active,
            glass: false,
        }
    }

    /// Draws the bar as [`LiquidGlass`] that turns light or dark with the content behind it.
    /// Meant for bars that float over content. Falls back to the solid look under
    /// [`UiArena::reduced_transparency`].
    #[must_use]
    pub const fn glass(mut self, glass: bool) -> Self {
        self.glass = glass;
        self
    }

    /// Builds the [`FloatingTabBar`] into `arena`.
    #[must_use]
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let labels: Vec<String> = self.items.iter().map(|i| i.label.clone()).collect();
        let mut active = Some(self.active);
        crate::auto::pick(
            arena,
            self.items.iter_mut().map(|i| &mut i.action).collect(),
            &mut active,
            ("tab-bar", &labels),
        );
        let last = self.items.len().saturating_sub(1);
        let active = active.unwrap_or(self.active).min(last);
        let actions: Vec<_> = self.items.iter().map(|i| i.action).collect();
        let key = 0x7AB5_0000_0000_0000 ^ crate::auto::key(arena, ("tab-bar-thumb", &labels));
        let m = resolve_tab_bar_metrics(self.items.len(), arena.viewport_width);
        let glass = self.glass && !arena.reduced_transparency;

        let first = PAD + (m.pill.0 - m.pitch) * 0.5;
        let spans: Vec<(f32, f32)> = (0..self.items.len())
            .map(|i| (first + m.pitch * i as f32, m.pitch))
            .collect();
        let slide = SlideRow::read(arena, &spans, &actions, active);
        let follow = if slide.dragged {
            tuned(0.12, 0.94)
        } else {
            tuned(0.30, 0.90)
        };
        let pose = Thumb {
            key,
            unit: m.pitch,
            rest: m.pill,
            lifted: if glass {
                m.lifted
            } else {
                (m.pill.0 + 8.0, m.pill.1 + 4.0)
            },
            flex: Flex::Blob,
            hop: true,
        }
        .step(
            arena,
            slide.target + rubber_band(slide.past, 10.0) / m.pitch,
            follow,
            slide.held.is_some(),
        );
        let on_glass = OnGlass::new(arena, theme, key, glass);
        let accent = c.accent.lerp(on_glass.text, 0.15 * on_glass.darkness);

        // The bar answers the tab that was pressed last, until that has settled.
        let last_key = key ^ 1;
        let pressed = slide
            .held
            .map_or_else(|| Thumb::now(arena, last_key, active as f32), |i| i as f32);
        arena
            .spring_values
            .insert(last_key, (pressed, 0.0, pressed));
        arena.animate_spring(last_key, pressed);
        let pressed = actions.get(pressed as usize).copied();

        let (w, h) = pose.size;
        let selection = || {
            div()
                .absolute()
                .inset(
                    Some((m.bar.1 - h) * 0.5),
                    None,
                    None,
                    Some(first + m.pitch * (pose.pos + 0.5) - w * 0.5),
                )
                .w(w)
                .h(h)
                .rounded(h * 0.5)
        };
        let mut children = Vec::with_capacity(self.items.len() + 2);
        let shade = if glass {
            let rest = on_glass.shade.a * (1.0 - pose.lift * 1.5).max(0.0);
            on_glass.shade.with_alpha(rest)
        } else {
            c.accent.with_alpha(0.14)
        };
        children.push(selection().bg(shade).build(arena));

        for (i, item) in self.items.into_iter().enumerate() {
            // Under the selection a label takes its colour and grows with it.
            let near = (1.0 - (pose.pos - i as f32).abs() / 0.6).clamp(0.0, 1.0);
            let fg = on_glass.text.lerp(accent, near);
            let mut icon = vec![
                Icon::new(item.icon)
                    .size(22.0)
                    .color(fg)
                    .build(arena, theme),
            ];
            if let Some(badge) = &item.badge {
                icon.push(badge_node(arena, theme, badge));
            }
            let icon = div().children(icon).build(arena);
            let label = text_semibold(arena, &item.label, fg, 10.5);
            let label = text_no_wrap(arena, label);
            let grow = if arena.reduced_motion { 0.0 } else { 0.18 };
            let content = div()
                .col()
                .items_center()
                .gap(3.0)
                .scale(1.0 + grow * near * pose.lift.min(1.0))
                .children([icon, label])
                .build(arena);
            children.push(
                div()
                    .absolute()
                    .inset(Some(0.0), None, None, Some(spans[i].0))
                    .w(m.pitch)
                    .h(m.bar.1)
                    .col()
                    .items_center()
                    .justify_center()
                    .rounded(theme.radius.full)
                    .on_click(Action::from_id(item.action))
                    .accessible(Accessible::new(AccessRole::Tab, &item.label).selected(i == active))
                    .child(content)
                    .build(arena),
            );
        }
        if glass && pose.lift > 0.01 {
            let blob = LiquidGlass::BLOB.darkness(on_glass.darkness);
            children.push(
                selection()
                    .liquid_glass(blob.presence(pose.lift))
                    .build(arena),
            );
        }

        let mut bar = div()
            .w(m.bar.0)
            .h(m.bar.1)
            .shrink_0()
            .rounded(m.bar.1 * 0.5)
            .focus_nav(FocusNav::Horizontal)
            .focus_nav_activate(true)
            .accessible(Accessible::new(AccessRole::TabList, "Tab bar"))
            .children(children);
        if let Some(action) = pressed {
            bar = bar.press_effect(Action::from_id(action));
        }
        bar = if glass {
            bar.watch_backdrop(key)
                .liquid_glass(LiquidGlass::REGULAR.floating().darkness(on_glass.darkness))
        } else {
            bar.bg(c.elevated)
                .border(BORDER_W, c.border)
                .box_shadow(theme.shadow.lg)
        };
        bar.build(arena)
    }
}

/// Unread badge on the corner of an icon.
fn badge_node(arena: &mut UiArena, theme: &EayTheme, badge: &str) -> NodeId {
    let fg: Rgba = theme.colors.on_accent;
    let label = text_semibold(arena, badge, fg, 9.5);
    let label = text_no_wrap(arena, label);
    div()
        .absolute()
        .inset(Some(-5.0), None, None, Some(13.0))
        .px(5.0)
        .py(1.0)
        .rounded(theme.radius.full)
        .bg(theme.colors.danger)
        .child(label)
        .build(arena)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::IconKind;

    #[test]
    fn tabs_should_move_closer_in_a_narrow_window() {
        let wide = resolve_tab_bar_metrics(4, 1200.0);
        assert_eq!((wide.pitch, wide.bar), (77.0, (325.0, 62.0)));
        let phone = resolve_tab_bar_metrics(5, 360.0);
        assert!(phone.pitch < 77.0 && phone.bar.0 <= 360.0 - 2.0 * MARGIN + 0.01);
        assert_eq!(resolve_tab_bar_metrics(3, 0.0).pitch, 77.0);
    }

    #[test]
    fn a_bar_should_name_its_tabs_and_stay_solid_without_transparency() {
        let theme = EayTheme::light();
        let mut arena = UiArena::default();
        arena.reduced_transparency = true;
        let items = [("Home", 1), ("Search", 2)].map(|(label, id)| {
            BottomNavItem::new(label, IconKind::Home, Action::from_id(id)).badge("3")
        });
        let bar = FloatingTabBar::new(items, 1)
            .glass(true)
            .build(&mut arena, &theme);
        assert!(arena.nodes[bar].style.liquid_glass.is_none());
        let tabs: Vec<_> = arena
            .nodes
            .iter()
            .filter_map(|n| n.accessible.as_ref())
            .filter(|a| a.role == AccessRole::Tab)
            .map(|a| (a.label.clone(), a.selected))
            .collect();
        assert_eq!(tabs.len(), 2);
        assert_eq!(tabs[1], ("Search".to_string(), Some(true)));
        // An empty bar must not panic either.
        let _ = FloatingTabBar::new([], 0).build(&mut arena, &theme);
    }
}
