//! Parts shared by all four variants: the counter's data and how it is drawn.
//! Only the wiring between clicks and state differs between variants.

use eayui_components::{Button, ButtonVariant, Card, ui};
use eayui_core::{ActionId, EayTheme, NodeId, UiArena};

/// State of one counter.
#[derive(Default)]
pub struct Counter {
    pub count: i32,
    pub big: bool,
}

impl Counter {
    fn step(&self) -> i32 {
        if self.big { 10 } else { 1 }
    }
    pub fn inc(&mut self) {
        self.count += self.step();
    }
    pub fn dec(&mut self) {
        self.count -= self.step();
    }
    pub fn toggle_big(&mut self) {
        self.big = !self.big;
    }
    pub fn reset(&mut self) {
        self.count = 0;
    }
}

/// The click ids of the four buttons in one counter card.
pub struct CounterIds {
    pub inc: ActionId,
    pub dec: ActionId,
    pub big: ActionId,
    pub reset: ActionId,
}

/// Draws one counter card.
pub fn counter_card(
    arena: &mut UiArena,
    t: &EayTheme,
    title: &str,
    counter: &Counter,
    ids: &CounterIds,
) -> NodeId {
    let step = counter.step();
    ui!(arena, t =>
        Card(
            title,
            subtitle: "Same widget, used twice",
            width: 320.0,
            children: [
                Text(format!("{}", counter.count), size: 42.0, weight: Bold, color: t.colors.text),
                Row(
                    gap: t.space.sm,
                    items_center,
                    children: [
                        Button(format!("+{step}"), variant: ButtonVariant::Primary, on_click: ids.inc),
                        Button(format!("-{step}"), variant: ButtonVariant::Secondary, on_click: ids.dec),
                        Button(
                            if counter.big { "Step 10" } else { "Step 1" },
                            variant: ButtonVariant::Outline,
                            on_click: ids.big,
                        ),
                        Button("Reset", variant: ButtonVariant::Ghost, on_click: ids.reset),
                    ],
                ),
            ],
        )
    )
}

/// Draws the page: heading, the two cards, and their sum.
pub fn page(
    arena: &mut UiArena,
    t: &EayTheme,
    heading: &str,
    left: NodeId,
    right: NodeId,
    total: i32,
) -> NodeId {
    ui!(arena, t =>
        Column(
            w_full,
            h_full,
            items_center,
            justify_center,
            gap: t.space.lg,
            p: t.space.xl,
            bg: t.colors.canvas,
            children: [
                Text(heading, size: t.type_scale.title, weight: Bold, color: t.colors.text),
                Row(gap: t.space.lg, children: [left, right]),
                Text(format!("Total: {total}"), size: t.type_scale.body, color: t.colors.text_muted),
            ],
        )
    )
}
