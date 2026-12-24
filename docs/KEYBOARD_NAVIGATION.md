# Keyboard Navigation Audit (`eayui`)

Every interactive component in the `eayui` catalog can be operated without a pointer.

## Global Keyboard Contract (`eayui-core`)

Implemented in `crates/eayui-core/src/element/arena_focus.rs` and `crates/eayui-core/src/app/runner_input.rs`:

- **`Tab` / `Shift+Tab`:** Cycles through clickable nodes with `tab_stop == true` in document DFS pre-order (or within `focus_trap_root` when a modal overlay is open). Always sets `keyboard_focus_visible = true`, scrolls the target into view, and draws the theme-coloured focus ring (`apply_keyboard_focus_ring`).
- **`Enter` / `Space`:** Activates the focused control's `on_click` action when `keyboard_focus_visible` is true. While a text field owns `text_capture`, `Space` types a space character instead of activating a button.
- **`Escape`:** Dispatches `modal_dismiss_action` when an overlay registers `arena.set_modal_dismiss(...)`.
- **`Arrow*` / `Home` / `End` / `PageUp` / `PageDown`:** Handled by `arena.focus_group_key_mod(...)` whenever an ancestor container sets `.focus_nav(FocusNav::Horizontal | Vertical | Both | Grid(cols))`. Groups with `.focus_nav_activate(true)` (tabs, radio groups) automatically activate the newly focused item. `FocusNav::Grid(cols)` moves 1 column on `Left`/`Right`, `cols` items on `Up`/`Down`, jumps to row start/end on `Home`/`End`, and fires optional boundary/page actions (`FocusGridSpec`) on edge overflow or `PageUp`/`PageDown` (`+ Shift` for major page).

## Per-Component Key Table

All rows below are verified by `crates/eayui-components/tests/a11y_keyboard_audit.rs` and `crates/eayui-core/src/element/arena_focus_tests.rs`.

| Component | `Tab` / `Shift+Tab` | `Enter` / `Space` | `Arrows` | `Home` / `End` | `Escape` | Focus Trap |
| --- | --- | --- | --- | --- | --- | --- |
| **Form Controls** (`Button`, `Checkbox`, `Switch`, `Toggle`, `TextInput`, `TextArea`, `PasswordInput`, `NumberInput`, `CurrencyInput`, `PhoneInput`, `PinInput`, `Slider`, `RangeSlider`, `Stepper`, `Rating`, `ColorField`, `DatePicker`, `TimePicker`, `TagInput`, `ShortcutInput`, `FileDropzone`, `Link`) | Focuses control; shows focus ring | Activates / toggles (`Space` types in text fields) | Caret movement in text fields | Start / end of line in text fields | — | No |
| `Tabs` (`TabsList` + `TabsTrigger`), `InteractiveTabs` | Enters tab list | Activates focused tab | `ArrowLeft` / `ArrowRight` (or `Up`/`Down` when vertical), auto-activates | First / last tab | — | No |
| `RadioGroup` | Enters group | Selects focused option | `ArrowUp` / `ArrowDown` (or `Left`/`Right` when horizontal), auto-activates | First / last option | — | No |
| `ToggleGroup` | Enters group | Toggles focused item | `ArrowLeft` / `ArrowRight` | First / last item | — | No |
| `SegmentedSplit` | Enters group | Activates segment | `ArrowLeft` / `ArrowRight` | First / last segment | — | No |
| `Menubar` | Enters bar | Opens / toggles menu | `ArrowLeft` / `ArrowRight` | First / last menu | Closes open menu | No |
| `NavigationMenuList` | Enters nav bar | Activates trigger / link | `ArrowLeft` / `ArrowRight` | First / last item | — | No |
| `Accordion` | Enters accordion | Expands / collapses section | `ArrowUp` / `ArrowDown` | First / last header | — | No |
| `TreeView` | Enters tree | Selects / toggles node | `ArrowUp` / `ArrowDown` | First / last visible node | — | No |
| `DataTable` | Enters table | Activates row / sorts header | `ArrowUp` / `ArrowDown` | First / last row | — | No |
| `BarList` with `on_select` | One stop: the last used row, or the first in view | Selects row | `ArrowUp` / `ArrowDown` | First / last built row (a scrolling list builds only the rows near the view) | — | No |
| `TransferList` | Enters list | Toggles item selection | `ArrowUp` / `ArrowDown` | First / last item | — | No |
| `Select` (open) | Cycles inside menu | Selects option | `ArrowUp` / `ArrowDown` | First / last option | Dismisses menu | Yes |
| `Combobox` (open) | Cycles input & options | Selects option | `ArrowUp` / `ArrowDown` | First / last option | — (app-controlled) | No |
| `Calendar` | Single Tab stop on day grid (selected day or today); header buttons separate | Selects day | `Left`/`Right` ±1 day, `Up`/`Down` ±1 week; `PageUp`/`PageDown` month (`+ Shift` year); past edge opens prev/next month | Start / end of week | — | No |
| `DropdownMenu` (open) | Cycles inside menu | Activates item | `ArrowUp` / `ArrowDown` | First / last item | Dismisses menu | Yes |
| `ContextMenu` (open) | Cycles inside menu | Activates item | `ArrowUp` / `ArrowDown` | First / last item | Dismisses menu | Yes |
| `CommandPalette` | Cycles inside palette | Runs command | `ArrowUp` / `ArrowDown` | First / last command | Dismisses palette | Yes |
| `Modal`, `ModalDialog`, `AlertDialog` | Cycles inside dialog | Activates focused button | — | — | Dismisses / cancels | Yes |
| `Drawer` (modal), `Sheet`, `SplitDrawer` | Cycles inside panel | Activates focused control | — | — | Dismisses panel | Yes |
| `Popover` (open) | Cycles inside popover | Activates focused control | — | — | Dismisses popover | Yes |
| `Island` | One stop for the surface, then the open content | Opens or closes it | — | — | Closes it while open | No |
| `ImageLightbox` (open) | Cycles inside lightbox | Activates focused control | — | — | Closes lightbox | Yes |
| `SpotlightTour` | Cycles tour controls | Activates Next / Back / Skip | — | — | Skips tour (when `on_nav` wired) | No |

## Focus Visibility Guarantee

Whenever focus moves via `focus_next`, `focus_prev`, or `focus_group_key`, `arena.is_keyboard_focus_visible()` is set to `true` and `arena.apply_keyboard_focus_ring(color)` applies a visible `Outline` on the focused node (unless the node already defines an explicit `Outline`). Pointer clicks call `set_pointer_focus_action`, which suppresses the keyboard focus ring until the next keyboard navigation key (matching `:focus-visible`).

## Focusing a Field When a Dialog Opens

`arena.focus_auto_field(id)` also works for a field that does not exist yet. Set a flag in `update` when the dialog opens, and use it once in `on_frame`, which runs before `view`:

```rust
fn update(&mut self, msg: Msg) {
    if msg == Msg::OpenSearch {
        self.search_open = true;
        self.focus_search = true;
    }
}

fn on_frame(&mut self, arena: &mut UiArena, _theme: &EayTheme) {
    if std::mem::take(&mut self.focus_search) {
        arena.focus_auto_field(SEARCH_FIELD); // the `field_id` of the `TextInput`
    }
}
```

If the field does not appear, the request is dropped, so it cannot take focus later.

## Application Keyboard Shortcuts

Apps can handle character shortcuts in two ways (#174):

1. **Typed shortcuts per frame** via `arena.on_shortcut(Shortcut::primary('s'), Msg::Save)`. `Shortcut::primary(key)` matches `Cmd+<key>` on macOS and `Ctrl+<key>` on Windows, Linux, and WebAssembly; chain `.shift()` or `.alt()` for extra modifiers.
2. **Fallback callback** via `EayApp::on_key_char(&mut self, key: &str, modifiers: ModifiersState)` for any character shortcut not consumed by a focused text field or `on_shortcut`.

Built-in text-field shortcuts (`A`, `C`, `X`, `V`, `Z`, `Y` with the platform primary modifier) keep priority while a text field is focused. Physical key fallback ensures shortcuts work on Cyrillic, Greek, and other non-Latin layouts.

## Known Limits

- **TreeView `ArrowLeft` / `ArrowRight`:** Expand/collapse on horizontal arrows is not yet wired; `Enter` / `Space` toggles the focused branch.

## Sliders, Range Sliders and Knobs

`Slider`, `RangeSlider`, `RotaryKnob` and `HardwareKnob` are Tab stops. While one is focused:

| Key | Effect |
| :--- | :--- |
| `ArrowRight` / `ArrowUp` | One step up (`ArrowLeft` in RTL) |
| `ArrowLeft` / `ArrowDown` | One step down (`ArrowRight` in RTL) |
| `PageUp` / `PageDown` | Ten steps up / down |
| `Home` / `End` | Minimum / maximum |

Each `RangeSlider` thumb is focused separately. The step is the component's `step` (1% of the range when none is set). Works with app-owned `on_change` / `on_drag` actions and with built-in state.

## Right-to-Left Text

In right-to-left text the caret starts at the right edge and moves left as characters are added. `ArrowLeft` and `ArrowRight` move by logical character order: `ArrowRight` advances to the next character, which sits further left in an RTL run.

## Combobox Escape

An open `Combobox` registers its `on_dismiss` action (or `on_toggle` when no dismiss action is set) as the Escape action, so Escape closes the popup without app key handling.
- **TreeView `ArrowLeft` / `ArrowRight`:** Expand/collapse on horizontal arrows is not yet wired; `Enter` / `Space` toggles the focused branch.

## Dragging Files Out

A node marked with `UiArena::drag_out` can only be dragged with a mouse. Give the user another way to get the same files out: a button or a shortcut that copies them, so they can be pasted in the file manager or a chat.

```rust
arena.on_shortcut(Shortcut::primary('c'), Msg::Copy);
// in `update`:
handle.write_clipboard(ClipboardData::Files(paths), Msg::Copied);
```
