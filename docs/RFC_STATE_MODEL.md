# RFC: Composable State Model

> Status: **Accepted** (2026-12-19). Plan item **S1** in [`FOUNDATION_PLAN.md`](FOUNDATION_PLAN.md), issue [#111](https://github.com/Eay-Core/eayui/issues/111).
> Decision: **typed messages**. The numeric action-id API is replaced, not kept alongside.

## 1. Problem

Every click, drag, and drop reaches one app-level handler as a number:

```rust
fn on_action(&mut self, action_id: ActionId); // ActionId = u64
```

Apps and components keep those numbers apart by hand. A component that emits several events takes a base and emits `base + index` (`on_select_base`, `on_tone_base`, …), and the app subtracts the base again.

- Nothing checks that two ranges do not overlap. The `/motion` page shipped with overlapping easing and preset ids (fixed in `0.20.0`).
- A stateful widget used twice needs two hand-picked ranges.
- A number cannot carry data, so "row 7 selected" is encoded as arithmetic.
- The compiler cannot tell a valid id from a mistyped one.

Size of the current surface: 146 `on_*` builder methods and 34 `*_base` methods in `eayui-components`; 1,416 `ACT_*` constants (472 of them `*_BASE`) across 254 files in `eayui-docs`; 12 `on_action` implementations.

## 2. Constraint that was lifted

`FOUNDATION_PLAN.md` required the current `ActionId` API to keep working. The maintainer lifted that on 2026-12-19: the crate has no outside users yet, so the goal is the best design before 1.0, and the numeric API is removed at the end of the migration. Section 7 still keeps it working *during* the migration so the work can land in reviewable steps.

One thing does not change: **a node still needs a stable number.** Hover, press, keyboard focus, drag sessions, and spring animations are keyed by `ActionId` across frames while the arena is rebuilt. Every candidate below keeps `ActionId` as the node's identity; they differ in what the app sees.

## 3. Candidates

All three were built in [`examples/state-model`](../examples/state-model) on top of the unchanged engine. The same counter widget is placed on a page twice ("Apples", "Oranges") and the page shows their sum. One shared test clicks through all of them.

```bash
cargo run -p eayui-state-model -- today      # current API
cargo run -p eayui-state-model -- scoped     # candidate 1
cargo run -p eayui-state-model -- typed      # candidate 2
cargo run -p eayui-state-model -- component  # candidate 3
cargo run -p eayui-state-model -- full       # candidate 2 with slider, drag and drop, dialog
```

### Today

```rust
match id {
    APPLES_BASE..=103 => apply(&mut self.apples, id - APPLES_BASE),
    ORANGES_BASE..=203 => apply(&mut self.oranges, id - ORANGES_BASE),
    _ => {}
}
```

### Candidate 1: scoped action namespaces

A `Scope` names a place in the UI. Ids inside it are local; the scope makes them globally unique and recognises its own.

```rust
// widget
match scope.local(action) {
    Some(INC) => counter.inc(),
    Some(DEC) => counter.dec(),
    _ => return false,
}
// app
counter_update(&mut self.apples, root.child("apples"), id)
    || counter_update(&mut self.oranges, root.child("oranges"), id);
```

- **For:** smallest change (50 lines engine-side). Ranges between widgets can no longer collide.
- **Against:** inside a scope the ids are still numbers, so a wrong or missing case still compiles. A local id is 16 bits and carries no data. An overlay built outside its owner's subtree needs the owner's scope passed to it by hand.
- **Coexistence with the numeric API:** natural; a scoped id is an ordinary `ActionId` in a reserved tag range.

### Candidate 2: typed messages

A node carries a value of the app's message type. The node's `ActionId` is the hash of that value, so identity is stable across frames without anyone choosing a number.

```rust
// widget
#[derive(Clone, PartialEq, Eq, Hash)]
enum CounterMsg { Inc, Dec, ToggleBig, Reset }

fn counter_update(counter: &mut Counter, msg: CounterMsg) {
    match msg {                       // a missing case is a compile error
        CounterMsg::Inc => counter.inc(),
        CounterMsg::Dec => counter.dec(),
        CounterMsg::ToggleBig => counter.toggle_big(),
        CounterMsg::Reset => counter.reset(),
    }
}
// app
#[derive(Clone, PartialEq, Eq, Hash)]
enum Msg { Apples(CounterMsg), Oranges(CounterMsg) }

match msg {
    Msg::Apples(m) => counter_update(&mut self.apples, m),
    Msg::Oranges(m) => counter_update(&mut self.oranges, m),
}
```

- **For:** no numbers to keep apart. Exhaustive `match`. Messages carry data (`Set(50)`, `SelectRow(7)`), which removes the `base + index` pattern. A message says what it means wherever the node is built, so overlays need nothing extra. The app keeps owning its state.
- **Against:** each widget declares a message enum. Messages must be `Clone + Eq + Hash`, so they cannot hold an `f32` directly. Every app and component signature changes.
- **Coexistence with the numeric API:** message ids live in a reserved tag range, so numeric ids and messages can be mixed while code is migrated.

### Candidate 3: component trait

A `Component` bundles state, view, and update. A store owns each instance by key and routes clicks to it.

```rust
impl Component for CounterWidget {
    type Msg = CounterMsg;
    fn view(&self, cx: &mut Cx<'_, CounterMsg>) -> NodeId { /* … */ }
    fn update(&mut self, msg: CounterMsg) { /* … */ }
}
// app
let left = c.mount(arena, t, APPLES, || CounterWidget::new("Apples"));
let total = self.count(APPLES) + self.count(ORANGES); // asks the store for each value
```

- **For:** the app writes no click handling for the widget.
- **Against:** the largest engine change (120 lines in the prototype, built on candidate 2, using `Any` and interior mutability, and it does not support nesting yet). State moves out of the app, so the parent must ask the store to read it; summing two counters needed a helper. It introduces a second way to write a component next to the Builder pattern used by all <!-- gen:components -->178<!-- /gen:components --> existing ones.
- **Coexistence with the numeric API:** as candidate 2, which it is built on.

## 4. Decision

**Candidate 2, typed messages.**

- Candidate 1 removes collisions between widgets but leaves numbers inside them, which is where the `/motion` bug was.
- Candidate 3 costs the most, takes state away from the app, and splits the component model in two. It can be added later on top of candidate 2 if it is wanted; choosing 2 does not close that door.
- Candidate 2 gives compiler-checked events, data-carrying messages, and no id bookkeeping, for an engine-side cost close to candidate 1.

## 5. Design

### Engine

```rust
/// Anything that can be attached to a node as an event.
pub trait Message: Clone + Eq + Hash + 'static {}

#[derive(Clone, PartialEq, Eq, Hash)]
enum Msg { Save, SelectRow(usize) }
impl Message for Msg {}   // explicit marker, one line per message type

pub trait EayApp {
    /// The one message type this app receives.
    type Msg: Message;
    /// Replaces `on_action`.
    fn update(&mut self, msg: Self::Msg);
    fn on_drag(&mut self, _msg: Self::Msg, _ratio_x: f32, _ratio_y: f32) {}
    fn on_drag_end(&mut self, _msg: Self::Msg) {}
    fn on_drop(&mut self, _drop: DropEvent<Self::Msg>) {}
    // view, theme, text and key callbacks are unchanged
}
```

While the numeric callbacks still existed (steps 1 to 5), the message versions of the three drag callbacks were named `on_drag_msg`, `on_drag_end_msg`, and `on_drop_msg`. Step 6 removed the numeric ones and renamed these to the names above.

- `Message` is an explicit marker rather than implemented for every `Clone + Eq + Hash` type. Builders take `impl Into<Action>`, where an `Action` is a message or a plain `ActionId`; a blanket implementation would make `u64` a message and the two could not be told apart. It can become a blanket implementation in step 6, when plain ids are gone.
- `Action` is a `Copy` wrapper around the node's `ActionId`. The id of a message is `[16-bit tag][48-bit hash of (TypeId, msg)]`.
- Converting a message into an `Action` sets the message aside in a per-thread staging table and returns its id. Builders therefore keep storing a plain id and need no arena, which is what lets all <!-- gen:components -->178<!-- /gen:components --> components accept messages without changing how they use the id internally.
- After `view`, the runner moves the staged messages into the arena's per-frame table (`ActionId -> message`, type-erased). Both are emptied when the next frame starts. The arena and the component builders get **no type parameter**.
- The runner looks an incoming id up in the table and calls `update`. Ids in the auto-state tag ranges are applied by the arena first, exactly as today.
- An id with no entry is ignored: a click can only come from a node built in the current frame.
- Messages adopted by one arena are unaffected by another arena on the same thread starting its frame (needed for multiple windows).

### Builders and `ui!`

Event setters take a message instead of a number and register it in `build`:

```rust
Button::new("Save").on_click(Msg::Save).build(arena, theme);

ui!(arena, t => Button("Save", on_click: Msg::Save))
```

`ui!` needs no grammar change; `on_click:` already takes any expression.

A component that takes a base and emits `base + index` is given a family of messages with `indexed`:

```rust
// before: .on_select_base(ACT_TAB_BASE)        -> emits ACT_TAB_BASE + index
// after:  .on_select_base(indexed(Msg::Tab))   -> delivers Msg::Tab(index)
```

`indexed(make)` returns a base id in its own tag range (`[16-bit tag][28-bit family][20-bit index]`); the arena maps `base + i` back to `make(i)`. Families are told apart by `make(0)`. The component's own arithmetic is untouched. Step 6 dropped the `_base` names and takes the function directly where the component supports it.

### Reusable stateful widgets

A widget declares its own message type and is given a function that wraps it in the caller's type. This is the only composition mechanism.

```rust
counter_view(arena, t, "Apples", count, |m| Msg::Counter(Fruit::Apples, m));
```

### Events that carry more than the message

The message identifies the node; extra data arrives as arguments, so messages never need an `f32`.

```rust
fn on_drag(&mut self, msg: Msg, ratio_x: f32, _ratio_y: f32) {
    if let Msg::Slide(fruit) = msg {
        *self.count_mut(fruit) = (ratio_x * MAX as f32).round() as i32;
    }
}
```

### Drag and drop

`DropEvent<Msg>` carries the source and target as messages, plus the geometry `DragSession` has today.

```rust
if let (Msg::Grab(from), Some(Msg::DropOn(to))) = (drop.source, drop.target) { /* move */ }
```

### Arena-owned auto-state

Unchanged. `auto_bool`, `auto_int`, `auto_ratio`, and uncontrolled text fields keep their reserved id ranges and never reach the app. A component built without a message keeps its own state as it does today; the `AUTO_ACTION` placeholder becomes "no message given".

### Hover, focus, and press

Still keyed by `ActionId`. Queries take a message: `arena.is_hovered(&Msg::Save)`. Two nodes carrying the same message share hover and focus state, as two nodes with the same id do today; give them different messages to tell them apart.

### The one check that moves to runtime

Because the table is type-erased, sending a child message without wrapping it (`CounterMsg::Inc` where `Msg::Counter(.., CounterMsg::Inc)` was meant) compiles. The arena knows the app's message type, so it reports the mismatch with both type names **when the frame has been built**, on the first frame the node appears, not when it is clicked. Debug builds panic; release builds drop the event.

The alternative is a `UiArena<M>` type parameter, which makes this a compile error but adds a type parameter to every builder, to `UiMount`, and to all <!-- gen:components -->178<!-- /gen:components --> components. Rejected for now: the cost is paid everywhere and the mistake it prevents surfaces on first render anyway. It can be revisited if the runtime check proves too weak.

## 6. What the prototype showed

Verified by tests in `examples/state-model` (removed in step 6; see git history):

- Messages written inline in `ui!`, including one carrying data inside a `for` loop.
- A `Slider` drag reaching the right counter with its ratio.
- Drag and drop between the two cards, including the no-ops (click without travel, drop on nothing, drop on itself).
- A confirmation `Modal` built at the root, outside both cards.
- Ids are unique per button and identical on the next frame.
- The type-erased table reports an unwrapped child message at build time.

Cost of registering 10,000 messages in one frame, release build, Apple Silicon laptop: about 0.6 ms with a typed table and 0.9 ms type-erased in the prototype, and about 2 ms measured on the engine after step 1 (SipHash, one allocation per message, and freeing the previous frame's table). That is roughly 0.2 µs per clickable node. Using the ids directly as table keys without rehashing was tried and made no measurable difference; reusing allocations across frames is the remaining reduction if a very large screen needs it.

Not verified:

- Steps 1 to 3 are built: the runner delivers messages; `div()` builders, `ui!`, and every component setter and constructor that took an `ActionId` take a message or a plain id; base actions take `indexed(..)`. Covered by unit tests in `eayui-core` (`element/message.rs`, `app/deliver.rs`) and `eayui-components` (`message_tests.rs`). The component conversion was mechanical and is verified by the compiler and the existing suite; only a sample of components is tested with messages.
- Two component parameters are not converted and still take ids, for which `arena.message(msg)` gives one: the `Option<ActionId>` arguments (`StatusBar::item` / `trailing`, `KanbanCard::move_actions`) and the `Fn(ActionId) -> bool` predicate of `DropTarget::accepts`. Tuple arguments (`Tabs::new`, `TagInput::suggestions`) accept messages.
- `ui!` reads `Type::Variant(..)` as a value, not a widget, so messages with data can be written inline (`on_click: Msg::Row(7)`). Found while converting the examples, which is also where `Msg::Preset(i)` first failed to compile.
- Behaviour was tested by calling the app callbacks; the window was launched but not clicked through.
- Keyboard focus order, focus traps, and context menus with message ids.
- A hash collision between two different messages is detected in debug builds (the typed table asserts); the resolution strategy is not designed. At 48 bits it is improbable, not impossible.
- Text-field events (`on_field_change(field: u64, ..)`) still use numeric field ids. They are out of scope here and should get the same treatment in a follow-up.

## 7. Migration

Each step lands separately and passes `cargo xtask check --full`. The numeric API keeps working until the last step, so unmigrated code runs unchanged in between.

| Step | Scope |
| :--- | :--- |
| 1 | **Done.** `eayui-core`: `Message`, the arena table, `EayApp::Msg` / `update`, `DropEvent`, runner dispatch. `on_action` stays as the fallback for ids with no message. Every existing app declares `type Msg = ();`. |
| 2 | **Done.** `eayui-core` builders (`on_click`, `on_drag`, `drop_target`, `on_context_menu`) take `impl Into<Action>`, so a message or a plain id; `ui!` needed no change. `Button` converted as the pattern for step 3. |
| 3 | **Done.** `eayui-components`: 298 `ActionId` parameters across 120 files take `impl Into<Action>`; the `*_base` methods accept `indexed(..)` unchanged. `is_hovered`, `hover_factor`, `dragging`, and `set_modal_dismiss` on the arena take a message too. |
| 4 | **Done.** `examples/*` (counter, styling, chat, minimal, dashboard, financial-dashboard) and `eayui-showcase`: each app has its own `Msg`, `update` replaces `on_action`, and every `ACT_*` constant is gone. |
| 5 | Done in steps 5 and 6. The portal's remaining `ACT_*` constants are internal routing keys: every node carries a typed message, and `Msg::action_id()` maps it back for the portal's own handlers. **5a done:** the portal has its `Msg` (`crates/eayui-docs/src/msg.rs`); navbar, sidebars, table of contents, code copy, and the command palette put messages on their nodes. Their old numeric ids still work and run the same code. The other areas (1,212 `ACT_*` constants) still use ids. |
| 6 | **Done.** Removed `on_action`, the numeric overloads, and the `*_base` methods; renamed the drag callbacks to `on_drag`, `on_drag_end`, and `on_drop(DropEvent<Msg>)`; deleted `examples/state-model`; updated the docs, the agent skill, the portal snippets, and the starter template. Released as `0.21.0` with a breaking-change note. |

`examples/state-model` was the reference for the intended app-side code until step 6 deleted it. The typed counter pattern now lives in `examples/counter`.
