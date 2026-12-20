//! Micro-interaction and layout-animation demos for the `/motion` page.

use crate::DocsApp;
use eayui_components::{
    Button, ButtonVariant, ControlSize, FloatingActionButton, IconKind, Switch,
};
use eayui_core::{NodeId, UiArena, div, text, text_semibold};

const ITEMS: [&str; 6] = ["Design", "Build", "Test", "Ship", "Measure", "Learn"];
/// Deterministic permutation of `0..n` for shuffle step `seed`.
fn order(n: usize, seed: u64) -> Vec<usize> {
    let mut v: Vec<usize> = (0..n).collect();
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    for i in (1..n).rev() {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        v.swap(i, (x % (i as u64 + 1)) as usize);
    }
    v
}

impl DocsApp {
    pub(super) fn demo_micro(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let mut buttons = Vec::new();
        for (label, v) in [
            ("Primary", ButtonVariant::Primary),
            ("Secondary", ButtonVariant::Secondary),
            ("Outline", ButtonVariant::Outline),
        ] {
            buttons.push(
                Button::new(label)
                    .variant(v)
                    .size(ControlSize::Md)
                    .on_click(eayui_core::Action::from_id(eayui_core::AUTO_ACTION))
                    .build(arena, t),
            );
        }
        buttons.push(
            FloatingActionButton::new(
                IconKind::Plus,
                eayui_core::Action::from_id(eayui_core::AUTO_ACTION),
            )
            .build(arena, t),
        );
        let mut cards = Vec::new();
        for (title, body, lift, press) in [
            ("Lift", "hover_lift(4)", 4.0, 1.0),
            ("Press", "press_scale(0.95)", 0.0, 0.95),
            ("Both", "lift + press", 4.0, 0.96),
        ]
        .into_iter()
        {
            let title = text_semibold(arena, title, c.text, 13.0);
            let body = text(arena, body, c.text_muted, 11.5);
            cards.push(
                div()
                    .col()
                    .w(150.0)
                    .gap(4.0)
                    .p(14.0)
                    .rounded(t.radius.lg)
                    .bg(c.elevated)
                    .border(1.0, c.border)
                    .box_shadow(t.shadow.sm)
                    .on_click(eayui_core::Action::from_id(eayui_core::AUTO_ACTION))
                    .hover_bg(c.hover)
                    .hover_lift(lift)
                    .press_scale(press)
                    .child(title)
                    .child(body)
                    .build(arena),
            );
        }
        let row = |arena: &mut UiArena, items: Vec<NodeId>| {
            div()
                .row()
                .wrap()
                .items_center()
                .gap(t.space.md)
                .children(items)
                .build(arena)
        };
        let (b, k) = (row(arena, buttons), row(arena, cards));
        div().col().gap(t.space.lg).child(b).child(k).build(arena)
    }

    pub(super) fn demo_layout(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let reduced = arena.reduced_motion;
        let shuffle = Button::new("Shuffle")
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Page(crate::PageMsg::Motion(
                crate::page_msg::MotionPageMsg::MotionShuffle,
            )))
            .build(arena, t);
        let toggle = Switch::new("Reduce motion", reduced)
            .on_click(crate::Msg::Page(crate::PageMsg::Motion(
                crate::page_msg::MotionPageMsg::MotionReduced,
            )))
            .build(arena, t);
        let source = if self.motion.reduced.is_some() {
            "manual"
        } else {
            "follows system"
        };
        let note = text(arena, source, c.text_muted, 11.5);
        let bar = div()
            .row()
            .wrap()
            .items_center()
            .gap(t.space.md)
            .children([shuffle, toggle, note])
            .build(arena);
        let mut chips = Vec::new();
        for (pos, id) in order(ITEMS.len(), self.motion.shuffle)
            .into_iter()
            .enumerate()
        {
            let tone = c.chart[id % c.chart.len()];
            let label = text_semibold(arena, format!("{} · {}", pos + 1, ITEMS[id]), c.text, 12.5);
            chips.push(
                div()
                    .row()
                    .items_center()
                    .gap(8.0)
                    .px(12.0)
                    .py(8.0)
                    .rounded(t.radius.md)
                    .bg(tone.with_alpha(0.14))
                    .border(1.0, tone.with_alpha(0.5))
                    .layout_key(0x4D0F_0000 + id as u64)
                    .child(div().w(8.0).h(8.0).rounded(4.0).bg(tone).build(arena))
                    .child(label)
                    .build(arena),
            );
        }
        let grid = div()
            .row()
            .wrap()
            .gap(t.space.sm)
            .children(chips)
            .build(arena);
        div()
            .col()
            .gap(t.space.md)
            .child(bar)
            .child(grid)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::order;

    #[test]
    fn order_should_be_a_permutation_that_changes_with_seed() {
        let mut a = order(6, 1);
        assert_ne!(a, order(6, 2));
        a.sort_unstable();
        assert_eq!(a, [0, 1, 2, 3, 4, 5]);
    }
}
