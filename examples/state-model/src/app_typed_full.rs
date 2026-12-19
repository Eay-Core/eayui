//! Option 2 under load: the cases the small demo does not cover.
//!
//! - messages written inline in `ui!`, including one that carries data
//!   (`Set(n)` replaces the `base + index` pattern);
//! - a slider, whose event carries a pointer ratio next to the message;
//! - drag and drop between the two cards;
//! - a confirmation dialog built at the root, outside both cards.

use crate::engine_typed::ErasedMessages;
use eayui_components::{Button, ButtonVariant, Card, Modal, Slider, ui};
use eayui_core::{
    ActionId, CursorStyle, DragSession, EayApp, EayTheme, NodeId, UiArena, div, text,
};

const MAX: i32 = 100;
const MOVE_AMOUNT: i32 = 5;
const DIALOG_ANIM: u64 = 0x5354_4D44;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Fruit {
    Apples,
    Oranges,
}

// ---- the reusable widget ---------------------------------------------------

#[derive(Clone, PartialEq, Eq, Hash)]
pub enum CounterMsg {
    Inc,
    Dec,
    /// A message can carry data; no `base + index` arithmetic is needed.
    Set(i32),
}

fn counter_view(
    arena: &mut UiArena,
    t: &EayTheme,
    title: &str,
    count: i32,
    send: impl Fn(CounterMsg) -> ActionId,
) -> NodeId {
    ui!(arena, t =>
        Card(
            title,
            subtitle: "Same widget, used twice",
            width: 340.0,
            children: [
                Text(format!("{count}"), size: 42.0, weight: Bold, color: t.colors.text),
                Row(
                    gap: t.space.sm,
                    items_center,
                    children: [
                        Button("+1", variant: ButtonVariant::Primary, on_click: send(CounterMsg::Inc)),
                        Button("-1", variant: ButtonVariant::Secondary, on_click: send(CounterMsg::Dec)),
                        for n in [10, 50] {
                            Button(
                                format!("Set {n}"),
                                variant: ButtonVariant::Outline,
                                on_click: send(CounterMsg::Set(n)),
                            )
                        },
                    ],
                ),
            ],
        )
    )
}

fn counter_update(count: &mut i32, msg: CounterMsg) {
    *count = match msg {
        CounterMsg::Inc => *count + 1,
        CounterMsg::Dec => *count - 1,
        CounterMsg::Set(n) => n,
    }
    .clamp(0, MAX);
}

// ---- the app ---------------------------------------------------------------

#[derive(Clone, PartialEq, Eq, Hash)]
pub enum Msg {
    Counter(Fruit, CounterMsg),
    /// Slider for one counter; the pointer ratio arrives with the event.
    Slide(Fruit),
    /// The drag handle of one card.
    Grab(Fruit),
    /// One card as a place to drop onto.
    DropOn(Fruit),
    AskReset,
    CloseDialog,
    ConfirmReset,
}

pub struct App {
    theme: EayTheme,
    /// Type-erased, as the arena would hold it.
    pub messages: ErasedMessages,
    pub apples: i32,
    pub oranges: i32,
    pub dialog_open: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            theme: EayTheme::dark(),
            messages: ErasedMessages::for_app::<Msg>(),
            apples: 20,
            oranges: 0,
            dialog_open: false,
        }
    }

    fn count_mut(&mut self, fruit: Fruit) -> &mut i32 {
        match fruit {
            Fruit::Apples => &mut self.apples,
            Fruit::Oranges => &mut self.oranges,
        }
    }

    fn column(&self, arena: &mut UiArena, t: &EayTheme, fruit: Fruit, title: &str) -> NodeId {
        let m = &self.messages;
        let count = match fruit {
            Fruit::Apples => self.apples,
            Fruit::Oranges => self.oranges,
        };
        let card = counter_view(arena, t, title, count, |c| m.send(Msg::Counter(fruit, c)));
        let slider = Slider::new(count as f32, 0.0, MAX as f32)
            .width(340.0)
            .on_change(m.send(Msg::Slide(fruit)))
            .build(arena, t);
        let label = text(
            arena,
            format!("Drag onto the other card to move {MOVE_AMOUNT}"),
            t.colors.text_secondary,
            t.type_scale.caption,
        );
        let handle = div()
            .p(t.space.sm)
            .rounded(t.radius.md)
            .bg(t.colors.elevated)
            .cursor(CursorStyle::Pointer)
            .on_drag(m.send(Msg::Grab(fruit)))
            .child(label)
            .build(arena);
        div()
            .col()
            .gap(t.space.md)
            .drop_target(m.send(Msg::DropOn(fruit)))
            .children([card, slider, handle])
            .build(arena)
    }
}

impl EayApp for App {
    fn title(&self) -> &str {
        "State model: typed (full)"
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn on_action(&mut self, id: ActionId) {
        match self.messages.get::<Msg>(id) {
            Some(Msg::Counter(fruit, m)) => counter_update(self.count_mut(fruit), m),
            Some(Msg::AskReset) => self.dialog_open = true,
            Some(Msg::CloseDialog) => self.dialog_open = false,
            Some(Msg::ConfirmReset) => {
                self.apples = 0;
                self.oranges = 0;
                self.dialog_open = false;
            }
            // These only mean something as drag events.
            Some(Msg::Slide(_) | Msg::Grab(_) | Msg::DropOn(_)) | None => {}
        }
    }

    fn on_drag(&mut self, id: ActionId, ratio_x: f32, _ratio_y: f32) {
        if let Some(Msg::Slide(fruit)) = self.messages.get::<Msg>(id) {
            *self.count_mut(fruit) = (ratio_x * MAX as f32).round() as i32;
        }
    }

    fn on_drop(&mut self, drop: DragSession) {
        let source = self.messages.get::<Msg>(drop.source);
        let target = drop.target.and_then(|id| self.messages.get::<Msg>(id));
        if let (Some(Msg::Grab(from)), Some(Msg::DropOn(to))) = (source, target)
            && from != to
            && drop.is_dragging()
        {
            let moved = MOVE_AMOUNT.min(*self.count_mut(from));
            *self.count_mut(from) -= moved;
            *self.count_mut(to) = (*self.count_mut(to) + moved).min(MAX);
        }
    }

    fn view(&self, arena: &mut UiArena, t: &EayTheme) -> NodeId {
        let m = &self.messages;
        debug_assert!(m.wrong_types().is_empty(), "{:?}", m.wrong_types());
        let left = self.column(arena, t, Fruit::Apples, "Apples");
        let right = self.column(arena, t, Fruit::Oranges, "Oranges");
        let total = self.apples + self.oranges;
        let page = ui!(arena, t =>
            Column(
                w_full,
                h_full,
                items_center,
                justify_center,
                gap: t.space.lg,
                p: t.space.xl,
                bg: t.colors.canvas,
                children: [
                    Text("Option 2: typed messages", size: t.type_scale.title, weight: Bold, color: t.colors.text),
                    Row(gap: t.space.lg, children: [left, right]),
                    Row(
                        gap: t.space.md,
                        items_center,
                        children: [
                            Text(format!("Total: {total}"), size: t.type_scale.body, color: t.colors.text_muted),
                            Button("Reset both…", variant: ButtonVariant::Ghost, on_click: m.send(Msg::AskReset)),
                        ],
                    ),
                ],
            )
        );

        // The dialog is built at the root, outside both cards. Its messages
        // need no path back to anything: each one says what it means.
        let cancel = Button::new("Cancel")
            .variant(ButtonVariant::Secondary)
            .on_click(m.send(Msg::CloseDialog))
            .build(arena, t);
        let confirm = Button::new("Reset")
            .variant(ButtonVariant::Primary)
            .on_click(m.send(Msg::ConfirmReset))
            .build(arena, t);
        let dialog = Modal::new("Reset both counters?", m.send(Msg::CloseDialog))
            .description("Apples and Oranges go back to zero.")
            .footer_actions([cancel, confirm])
            .build_animated(arena, t, self.dialog_open, DIALOG_ANIM);

        div()
            .w_full()
            .h_full()
            .child(page)
            .children(dialog)
            .build(arena)
    }
}
