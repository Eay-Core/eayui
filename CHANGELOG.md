# Changelog

All notable changes to `eayui` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- **Built with eayui**: a Home section in the docs that shows `eay-notch` and `eay-sweep`, with links to their downloads and source.
- **Kinetic components**: `KineticText` (looping per-letter motion), `ScrambleText` (text decoded from random characters), `SpinText` (rotating ring of text) and `SwipeDeck` (cards dragged off to either side), each with a docs page and playground.
- **`DotMatrix`**: a series drawn as columns of small square lamps, for progress strips, levels and floating bands.
- **Docs, 6 AI blocks**: a team of agents where one needs an answer, a model router with a price slider, an agent run you can replay, a voice agent, tool access, and agent memory.
- **Docs, 3 blocks**: a warung counter with a rupiah ticket, a mudik bus board and a loket queue.

## [0.30.0] - 2026-12-28

### Added
- **`cargo eayui dev`**: watches `src/` and `Cargo.toml`, rebuilds, and restarts standalone desktop apps while keeping `dev-state` (#332).
- **`cargo eayui build --wasm` & `cargo eayui serve`**: one-command WebAssembly bundling (`cargo build` + `wasm-bindgen` + optional `wasm-opt`) and local HTTP dev server with watch-rebuild (#333).
- **`cargo eayui doctor` & `--template <minimal|dashboard|chat>`**: offline toolchain readiness check and curated `dashboard` and `chat` starter templates (#334).
- **GPU pixel regression suite**: expanded from 21 to 31 deterministic headless scenes covering `DataTable`, `Chart` (`Bar`, `Line`, `Donut`), `Sparkline`, `CodeEditor`, `Calendar`, `Modal`, `Select` + `Tooltip`, `AppShell` + `Sidebar` (dark & light), and RTL / BiDi Arabic + Latin text (#335).
- **`TextEngine::new_bundled`**: builds a text engine from only the fonts compiled into the crate, so headless pixel tests stay identical across macOS, Linux, and Windows.

### Changed
- **`eayui::ui!` umbrella macro**: apps that depend only on `eayui` (without adding `eayui-core` directly) can now use `ui!` from `eayui::prelude::*`. `NamedTheme`, `ThemeMode`, and `Density` are also re-exported from `eayui::prelude`.
- **`cargo eayui new` and the Interactive Starter Generator**: generated apps now depend only on `eayui`. `--wasm` still opts into slim web features (`default-features = false, features = ["components", "macros", "system-fonts"]`) so the ~11 MB colour emoji font is not bundled by default.

### Fixed
- **Interactive Starter Generator (`/docs`)**: generated `ui!` templates now emit current `children: [...]` and `weight: Bold` syntax, import through `eayui`, and compile cleanly on both desktop and `wasm32`.
- **`/changelog` & `/docs` CLI card**: added `cargo-eayui` to the published crates grid on `/changelog` and a Copy button to the Project CLI card on `/docs`.

## [0.29.0] - 2026-12-27

### Added
- **`cargo eayui new`**: `cargo install cargo-eayui`, then `cargo eayui new my-app` writes a desktop starter that depends on this `eayui` version. `--wasm` also writes `index.html` and the wasm host files (#331).
- **`EayApp::on_paste_files`**: Cmd/Ctrl+V can paste files and pictures, such as a screenshot into a chat message, also while a text field is focused. They arrive as `DroppedFile`, like dropped and picked files. Return `true` to take them; otherwise text is pasted as before. For macOS, Windows, Linux and the web.

### Changed
- **Text that changes every frame** costs much less. A word is shaped once and used again at every size and width, so a count-up, typed text or a card that changes its width no longer shapes everything again. Words that nothing draws are forgotten after 240 to 480 frames.
- **Drawing text that did not change** costs about 30 % less.

### Fixed
- **Tables in `Typeset`** line up. Each row had its own column widths before.
- **A button inside a node with `on_drag`**, such as a `Draggable` card, can be clicked. The press only started a drag before.
- **A finger scrolls the page from a card** that can be dragged. `Draggable`, `ReorderableListView`, the bars of `GanttBoard` and the header of a `DataTable` with movable columns are lifted when the finger rests on them for a moment; before, every swipe on them dragged. A mouse still drags at once. `DivBuilder::drag_after_hold` does the same for your own nodes.
- **A lifted `Draggable`** keeps its width. A card that fills its column shrank to its text before.

## [0.28.0] - 2026-12-26

### Breaking
- **`Accessible`** is `#[non_exhaustive]`, because it has two new fields. Create it with `Accessible::new` and the builder methods (#106).
- **`UiNode::accessible`** and the `BoxStyle` fields `gradient`, `liquid_glass` and `text_edit` hold a `Box`. Code that sets them on a built node wraps the value in `Box::new`; the builder methods are unchanged.

### Performance
- **Building the UI each frame is about 20% faster.** A node takes 1,096 bytes, 1,512 before, because large values that few nodes have are kept outside it.

### Added
- **`Accessible::password`** and **`read_only`** tell a screen reader about both. `TextInput` sets them, and `PasswordInput` sets `password` while the text is hidden (#106).
- **`code_line_accessible`** gives a row of highlighted code one label, so it is read as a line (#106).

### Fixed
- **Screen readers on Windows can open and close a `Select`** and other controls that expand. Such requests were dropped (#106).
- **A read-only `TextInput`** was announced as unavailable, and a password field as a normal one. The hint below a `TextInput` is now its description (#106).
- **A read-only `CodeEditor`** was announced as unavailable too (#106).
- **`AlertBanner`, `Toast` and `Sonner`** are announced with their text, not only their title (#106).
- **Memory grew without a limit while the GPU stood still.** A window now waits when three of its frames are unfinished, and draws its latest state afterwards (#321).
- **Screen readers can read plain text**: paragraphs, headings, badges, table cells and code. Only controls were published before. Text that the label of a control already has is not repeated (#106).
- **The phone drawer of `AppShell`** showed only the header of a `Sidebar`; its items had no height (#124).

### Documentation
- **Frame times with `WindowConfig::low_memory`** are measured, see `docs/BENCHMARKS.md`. Small apps draw as fast with it, frames with tens of thousands of shapes take longer, so it stays off by default (#287).

## [0.27.0] - 2026-12-25

### Breaking
- **wgpu 29** replaces wgpu 27. This matters to apps that use wgpu types next to eayui, for example the errors in `EayError` (#316).

### Added
- **`EayApp::on_close_requested`**: an app can refuse to close a window, for example to ask about unsaved changes, and close it later with `AppHandle::close_window`. It covers the close button and, on macOS, Cmd+Q, the Dock and logging out (#307).
- **`EayApp::on_exit`**: the last call before the app ends, also after Cmd+Q on macOS, which never returns from `run_app` (#307).
- **`TestHarness::request_close`** and **`exited`** simulate both. Windows closed through the harness's `AppHandle` now close, and `close_window(WindowKey::MAIN)` ends the app instead of doing nothing.
- **`EayApp::on_phase_changed`**: the app hears whether it is in use, visible or in the background (`AppPhase`), on every platform. On iOS and Android this is the moment to save, before the system may end the app (#308).
- **`EayApp::on_low_memory`**: iOS or Android is short of memory. eayui empties its own text, glyph and hidden image caches first (#308).
- **`TestHarness::set_phase`** and **`low_memory`** simulate them.
- **`UiArena::redraw_after`**: a view asks for its next frame at a later moment, and the app sleeps until then (#309).
- **`AppHandle::dispatch_after`** and **`dispatch_every`** send a message later or at an interval. The returned `Task` cancels it (#309).
- **`UiArena::now`**: real time since the app started, for countdowns and timeouts. `elapsed_secs` stays the animation clock, which rests while nothing is drawn (#309).
- **`AppHandle::run`** does work in the background and sends its result as a message. A panic arrives too, as `Panicked`, so a loading state can end. The returned `Task` cancels the work: its message never arrives, not even when it was already on its way (#310).
- **`AppHandle::run_async`** does the same for a future, on native and on the web, without a runtime. Cancelling drops the future (#310).
- **`AppHandle::replace`** cancels the older task with the same key, for a search that starts with every letter (#310).
- **`UiArena::on_appear`** and **`on_disappear`** send a message when a part of the view comes and when it leaves, also when its window closes or the app ends. The key of `UiArena::scope` tells parts apart: "load user 7" becomes "load user 8", and a row that only moves stays (#311).
- **`UiArena::forget_on_disappear`** drops the state of a part when it leaves, floats and scroll offsets included, which otherwise stay as long as the app runs (#311).
- **`AppHandle::cancel`** cancels the task last given to `replace` for a key, for work that belongs to a page that was left (#311).
- **An app finds itself as it was at the next start**, if it has an `EayApp::state_id`: what `save_state` returns, the parts of the view that call `UiArena::keep_state` (typed text, toggles, pane sizes, scroll offsets), and the size and position of the main window. It is saved when the app ends or goes to the background, in the right folder of each system or in the browser's `localStorage`. Passwords are never saved, and a broken file is ignored (#312).
- **`TestHarness::saved_state`** and **`restored`** test it (#312).
- **`EayApp::on_window_change`**: the app hears that a window opened, could not open and why, got or lost the focus, has another size or was moved (`WindowChange`), with its `WindowKey`. Moving a window draws nothing (#313).
- **`UiArena::window_focused`**: a view reads whether its window has the focus, for example to dim a title bar (#313).
- **`TestHarness::change_window`** simulates all of these (#313).
- **`UiArena::window`** names the window that is drawn, so `on_frame` can tell a settings window from the main one (#126).
- **`UiArena::thin_scrollbars`** draws scrollbars as a thin line until the pointer is on them (#126).
- `TestHarness::deliver_messages` and `advance` do this work on the thread of the test (#310).

### Changed
- **A window that nobody can see draws no frames.** Minimised, hidden and fully covered windows on macOS went on at 60 frames a second. `view` and `on_frame` rest with them, also in browser tabs in the background; messages and background work go on (#308).
- **Waiting no longer draws 60 frames a second.** The caret of a focused text field, visible toasts, the tooltip delay and `WordRotate` ask only for the frames they need. Toast and tooltip times no longer follow `motion_time_scale` (#309).
- `TestHarness::advance` also moves `UiArena::now`, delivers timed messages and draws the frames of `redraw_after`, each at its time (#309).

### Fixed
- **`AlertDialog`, `Modal` and `ModalDialog`** show their description and content again. It had no height in a dialog that is as high as its content.
- **macOS: a closed window gives its memory back.** Three frame buffers stayed behind each time, 17 MB for a 700 × 560 window on a Retina screen. An app that opened and closed eight windows went from 155 to 56 MB (#316).
- **`Sidebar`** scrolls its menu in a low window instead of cutting it off, and its footer stays in view (#126).
- `AppHandle` is `Send` and `Sync` on the web too, so the same code can move it into background work (#310).
- Two slow clicks in a text field could count as a double click when nothing was drawn in between (#309).

## [0.26.0] - 2026-12-25

### Added
- **DevTools event log**: the new Events switch lists the last clicks, drags and focus changes with their time, message and widget, and marks an action that no handler took. The same list is in `InspectSnapshot::events`.
- **DevTools in a window of its own**: on desktop, the new Window switch moves the tree and properties out of the app. Pointing at a row there still highlights the widget in the app.
- **`VinylRecord`**: a record that picks up speed and runs out, with a tone arm that lifts, swings over and follows the grooves. A tap plays or stops it (`on_toggle`), a hand turns it to look for a place in the song (`on_drag`). Five kinds: classic, picture disc, clear, splatter and CD, bare, on a deck or sliding out of a sleeve.
- **`LyricsView`**: timed lines that move along with a song. The line that is sung stays in the middle and comes alive in one of seven ways (`LyricsMotion`): fill, karaoke sweep, hopping ball, wave, pop, typed, or the whole line at once. A click on a line can start from there.
- **`HardwareFader`**: the sliding control of a mixing desk. It moves from where it is when you take hold of it, holds on to `steps`, and lights its slot up to the cap.
- **`Keycap`**: a key of a mechanical keyboard that goes down under the finger, or with `down` while the real key is held. Any width, icons, two signs and light from below.
- **`VuMeter`**: the level of this moment on a lit dial with a needle that has a weight, or on a ladder of lamps (`VuKind`). With other `marks` it is any gauge.
- **`CassetteTape`**: two reels that turn as fast as the tape on them asks for, solid or clear. A tap plays or stops it.
- **`FlipBoard`**: letters on flaps that fall over when the text changes, for clocks, scores and departures.
- **`BankCard`**: a payment card that tilts to the pointer and turns over in perspective to its security code. Digits that are not given are dots.
- **`UiArena::bind_track`**: `bind_turn` for sliding controls of your own, with the length of the track.
- **Docs, Playground**: every component has settings of its own, 184 sets in all. The code below the stage changes with them and leaves out what you did not touch. Clicks inside the component work and move the settings too.
- **Docs, 32 blocks, among them 8 new categories**: Careers, Comparison, Events, Invoices, Newsletter, Process, Referral and Video. Music has a turntable with running lyrics, a studio desk with four channels and a drum machine. Others are a card payment, a keyboard put together by you, a departure board, a focus timer, a boiler room with needles, a live stream, a week of shifts, a week of habits and a vote.
- **Docs, Tactile**: a section of its own for knobs, switches, records, device mockups and the six components above.

### Changed
- **A node with both `on_drag` and `on_click` can be tapped.** The drag used to swallow the click. A press that stays within 4 px now sends both, and arrow keys still move such a control.
- **The docs are set in Manrope.** Apps still start with Geist, and the theme studio has both.
- **Charts with one series use the first chart colour of the theme**, `theme.colors.chart[0]`, instead of the accent, which is white or black in the default themes. `Chart::color` and `colors` on the other charts still set your own.
- **Round numbers on the value axis**: a chart that peaks at 314 now shows 400, 200 and 0, and `compute_y_ticks` returns those. Bars, lines, grid lines and the hover point use the same scale.
- **A bar gets at most 64 px wide**, so a few categories on a wide chart stay bars.
- **Round charts fill the height they get.** Pie, donut, radar and radial charts stopped growing at about 170 px across. Rows of a horizontal bar chart share the height too, and their names get the room they need.
- **`ChartKind::Radial`**: the two gauges start at 12 o'clock, and `show_legend` works.
- **Smooth lines, violins and ridgelines stay round** on wide charts.
- **Docs, `/charts`**: find a chart by the question it answers, try it in one playground, and copy code that comes with its sample data, as `ui!` or builder.

### Fixed
- **Italic text without an italic font**: it is slanted now, as documented. On the web it was not drawn at all.
- **`DockPanel` on narrow screens**: the text of the centre no longer shows through an open side pane.
- **Docs, the sidebars follow the open page.** The list of components scrolls to the active row and opens its section, also after a search, a link or the arrows. The list of blocks does so for the page of a whole category too.
- **A `HardwareKnob` no longer sways while it is turned.** It kept leaning towards the pointer, which circles around it. It now holds its angle until you let go, and falls into each step without shaking.
- **iOS: animations no longer stop halfway.** A switch, a pressed button or any other spring stood still until the next touch, because UIKit ignores a request for a new frame made while drawing.
- **Bars stand on the zero line** also when the chart prints their values, and the grid lines of line and area charts match the numbers next to them.
- **`show_values` on grouped and stacked bars** prints the values, and `active_index` works on horizontal bars.
- **`ChartFillPattern::Gradient` on bars** is a real gradient instead of five bands, also on horizontal bars. Stripes run the full length of a long bar.
- **Labels on coloured shapes are readable**: black or white, whichever has more contrast, on pies, bars, funnels, streams, mosaics and surveys.
- **Labels no longer collide or get cut off** in slope charts, trees, the mosaic legend and charts with long row names, and close axis ticks show enough decimals to differ.
- **Right-to-left area charts** have a smooth edge, a second pie series is a ring inside a donut, and `GaugeChart::segments(1)` no longer looks full above half.

## [0.25.0] - 2026-12-25

### Breaking
- **Geist replaces Inter as the bundled UI font**, so text is measured slightly differently in every app. It covers the same characters and is 150 KB smaller. To keep Inter, register it and set `FontTokens::ui_family` to it.
- **`BackdropBlurCmd`** has the new fields `glow`, `drops` and `fuse`, and `DrawCmd::BackdropBlur` holds it in a `Box`.
- **wgpu 27** replaces wgpu 24. This matters to apps that use wgpu types next to eayui, for example the errors in `EayError`. The minimal web build grows from 9.2 to 9.9 MB.
- **`DeviceKind` has new variants**, so a `match` on it needs a `_` arm or the new devices.

### Added
- **`HardwareKnob`**: a 3D knob that is turned round its middle. It holds on to each step and snaps to the next, gives a little at its ends, and leans to the pointer. Six shapes (`KnobKind`), four metals or any paint, ticks, lamps or words around it, `sweep`, `endless`, `slide`, `height` and more. Arrow keys turn it too.
- **`HardwareSwitch`**: a 3D switch that leans under the finger before it snaps over, by a click or by pulling its handle. Rocker, lever, push button, slide, wall switch and breaker (`SwitchKind`).
- **`UiArena::bind_turn`** with `TurnSpec` for round controls of your own: a drag carries the position it was turned to, also through steps and past a full turn.
- **An amplifier block** built from both, where the tone knobs bend the curve on the screen.
- **`ui!` takes props that depend on a condition**: `Row(px: 8.0, if on { bg: c.surface, shadow_sm }, child: label)`.
- **`ui!` takes `..nodes` in `children`**, adding every node of a list in place; bare flags on components after a named prop; `let` in the branches of a single-widget `if` or `match`; and `ui!(arena => ..)` without a theme for trees of plain boxes and texts.
- **68 more components work directly in `ui!`**, among them `DecoratedBox`, `ListView`, `Stack`, `Wrap`, `GridView`, `KanbanBoard`, `BottomNavigationBar`, `DateRangePicker` and the parts of `Item`, `Popover`, `Tabs` and `Questionnaire`. They needed a call to `build` before.
- **`UiArena::forget_auto_state(keys)`** puts uncontrolled bools, integers, ratios and text fields back to their initial values.
- **`UiArena::copy_on_action(action, text)`** copies a text when an action runs, for "Copy" buttons without app code.
- **`AutoSet`** gives the setters that take `|i| message` (tabs, rows, days, swatches) an uncontrolled integer of the arena instead of an app message.
- **Controls move with the pointer.** The thumb of `Switch`, `Slider`, `RangeSlider` and `SegmentedControl` lifts and grows while held, stretches as it speeds up, and gives a little past the ends. A switch and a segmented control can now be dragged: they take the side or segment they are let go over. Sideways finger movement on them no longer scrolls the page. Reduced motion keeps every size fixed. The motion comes from `rust-glass`.
- **`DivBuilder::press_effect`**: a pressed surface swells, leans to the pointer and lights up where it is touched. `Button`, `Checkbox`, `RadioGroup`, `Stepper` and `FloatingActionButton` use it.
- **`FloatingTabBar`**: a floating capsule of tabs whose selection can be picked up and dragged. With `.glass(true)` the held selection is a clear blob.
- **Fused glass**: `glass_group` draws the `glass_drop` nodes inside it as one body, so drops run together and split. `FloatingActionButton::glass(true)` uses it for its Speed Dial.
- **`LiquidGlass`** has continuous corners (`smoothing`) and a shadow coloured by the light passing through (`shadow`, `shadow_blur`, `shadow_y`, `shadow_tint`); `floating()` turns both on. New: `BLOB`, `scaled`, `presence` and `darkness`.
- **Glass that follows its background**: `watch_backdrop` and `UiArena::backdrop_darkness` tell how dark the content behind a node is. The glass `SegmentedControl` and `FloatingTabBar` turn light or dark with it, labels included.
- **`UiArena::slide_press` and `slide_release`** for draggable controls of your own, and `DivBuilder::drag_along_parent` for a thumb on a rail.
- **`SystemGlass` works behind any node on Windows 11**, as on macOS: blurred, cut to the rounded shape of the node, and following it while it moves and grows. It stays blurred while the window is not active.
- **24 blocks in 12 new categories** on `/blocks`: articles, contact, dialogs, discussion, error pages, files, forms, gallery, notifications, profile, release notes and store.
- **20 more blocks** for authentication, chat, dashboards, forms and settings, four in each, every one in a sub-category of its own.
- **20 blocks in 10 more categories**: carousel, map, monitoring, music, product cards, reviews, stepper, success, team and todo list.
- **18 blocks in 9 more categories**: account, awards, checkout, CRUD, integration, logos, search, skeleton and Web3.
- **`DeviceMockup` has six more devices**: a phone that folds (`folded`), a monitor, a TV, a square and a round watch (`band` colours the strap), and a handheld console whose keys work (`on_pad`). `DeviceKind::ALL` lists them, so a `match` on `DeviceKind` needs arms for the new ones.
- **`DeviceMockup::screen_width`** lays the content out as wide as on the real device and scales it to the screen. `scale` now goes down to `0.25`.
- **4 more device mockup blocks**: watch faces, an inbox that unfolds, a TV with a remote and a puzzle on a handheld. The three older ones are new too: a studio for all ten devices, one app on every screen, and two phones that share a song.
- **Six painted backdrops for the glass mode of the docs**: Nebula, Planet, Aurora, Ink, Prism and Dunes, next to Grid and Mono.
- **`SegmentedControl` can be used directly in `ui!`**, like the other components.
- **`examples/glass-window`** shows the desktop through its window, clear, through the system's glass, or through a rounded panel of glass.

### Changed
- **The docs overview has a new wall of widgets**: watches, a TV, a ticket, a wallet and more, all live blocks that open their own page. "Shuffle" deals the next ones.
- **`Button` and `FloatingActionButton` grow while pressed** instead of shrinking.
- **`/blocks` opens a gallery** with a live miniature of each block, grouped by category, instead of a single sidebar block.
- **Every block has a sub-category**, shown in the sidebar, on its card and in its breadcrumb. A category page is grouped by them and can be narrowed to one. The sidebar scrolls to the block that is open.
- **The gallery on `/blocks`** shows large cards, small cards or a plain list. Block pages have a folding "On this page" row where the right sidebar has no room.
- **The docs navbar has four links with menus.** Hovering, tapping or focusing one grows the header into a panel of pages, and moving to the next link reshapes it. The links stay down to 768 px; below that the brand moves to the middle and the header grows into a menu sheet with the same pages, theme and glass.
- **Every block and component preview is written with `ui!`** (`eayui-docs`), so its Code tab shows one widget tree instead of chains of builders. They look the same as before.
- **The Code tab is easier to read.** Indents take half the room, and a long line that wraps keeps its indent. Copied code is still indented by four spaces.
- **The code shown for a block or component is the code that draws it.** It is taken from the source when the docs are built, together with its helpers and imports. The hand-written `ui!` and Builder versions, which had drifted apart from the preview, are gone from these tabs. The tab opens with the main function; a button shows its helpers and imports, and the components it is built with link to their pages. The copied code of every block is a whole program: paste it into `src/main.rs` and run it.
- **The glass mode of the docs starts with the Lens preset**, with stronger refraction and dispersion. Settings saved in a browser are kept.
- **`SystemGlass` behind a whole window on Windows 11** is now this blur too, instead of Mica or acrylic, which Windows draws solid in an inactive window. eayui paints `theme.colors.elevated`, or the node's `bg`, see-through over it.

### Fixed
- **Eight buttons in the blocks said "Copied" and copied nothing** (`eayui-docs`); two said so before the first click.
- **The currency chips of the checkout block chose another currency** (`eayui-docs`): EUR gave JPY. The amount chips now do what they say.
- **"Reset" on a block page did nothing for most blocks** (`eayui-docs`), because their state lives in the arena.
- **Turned shapes had stair-stepped edges.** Boxes, borders and images that are rotated, or drawn smaller with `scale`, now have edges as soft as straight ones.
- **A rounded `clip` did not turn with its node**, so a rotated circle or phone screen was cut to a straight rounded box.
- **`TestHarness::click` missed controls inside a scaled or turned node.** It clicked where they would be without the transform.
- **A click on the box of a `Checkbox`** did nothing; only the ring around it worked. A node with only a hover look now passes the click to the clickable node it sits in (#302).
- **`RollingNumber` rolled up from zero about once a second** although its value did not change (#303).
- **Enter in an uncontrolled field** whose submit action is an automatic one did nothing in `TestHarness`; it now runs, as in a real window.
- **A paused `Marquee`** jumped back to its start, and jumped again when it went on. It now stays where it is.
- **Area charts** showed faint vertical stripes, because the strips under the curve covered each other.
- **A side without a border** in `BorderSides` was drawn as a faint line.
- **`clip` inside a scaled box** cut at the unscaled place. It now cuts where the box is painted.
- **Dragging a thumb of an uncontrolled `RangeSlider`** made it jump, because the position was measured along the thumb instead of the rail. A thumb now also stops at the other one.
- **`WindowConfig::transparent(true)` was still opaque on Windows.** Transparent windows now use Direct3D 12 with a DirectComposition surface, so the desktop shows through. Opaque windows are drawn as before. `SetWindowRgn` no longer cuts off what a transparent window shows, so leave the canvas clear there instead.
- **`SystemGlass` on Windows** showed title bar buttons in windows without decorations.

## [0.24.0] - 2026-12-24

### Added
- **Screen readers know where controls are.** Native apps publish the visible position of each control, so touch exploration on phones and the focus box work. Controls that are scrolled away or covered by an open menu have no position. Tried with TalkBack in the Android emulator.
- **`EayApp::on_file_drop_in`** tells which drop area received a file. Name areas with `Dropzone::zone`, or make your own with `UiArena::file_zone`. `TestHarness` can hover and drop files.
- **Long text can be cut in the middle or at the start (#285).** `Text(name, cut: Middle)`, `text_cut` and `TableColumn::cut` keep `meeting-rec…final.mp4` on one line, with the file extension. Emoji and combined characters stay whole. `TextLayout` has a new `cut` field, so add it or `..Default::default()` to struct literals.
- **`BarList`**: ranked rows with a bar for their share, for the largest folders, top pages or spending by category (#288). Rows can have an icon, a second line, a value and a percentage, and can be clicked. `BarList::lazy` with `max_height` builds only the visible rows of a very long list.
- **`Breadcrumb::one_line` and `max_items`** move the middle of a long trail into a menu behind `…` (#284). `one_line` hides only what does not fit and suits a `Navbar`; when the first and last names alone are too long, they end in `…`, or are cut where `cut` says.
- **`SystemGlass`**: the operating system's own glass behind a node, which shows the desktop and other apps (#276). `div().system_glass(..)` gives Liquid Glass on macOS 26 and later, `NSVisualEffectView` on older macOS, and Mica or acrylic behind a whole window on Windows 11. It follows the node while it moves and grows. Elsewhere, and with "Reduce transparency" on, the node is solid. It needs a transparent window.
- **`Island`**: a small pill that grows into a panel and back, for live status, media players and action menus (#277). One spring moves its size and corners and can be interrupted. The open height follows the content up to `max_height` and then scrolls. `IslandAnchor` gives square corners at the edge it belongs to. Escape closes it, and reduced motion switches without the spring.
- **`UiArena::watched_size`** returns the last size of a tracked node, also while it is not built, and draws one more frame when it changes.
- **`UiArena::watched_width`** returns the last width of a tracked node and draws one more frame when it changes, for views that depend on their own width.
- **`VirtualList::shrink_to_fit`** makes `viewport_height` the maximum, so a short list is as tall as its rows and does not scroll (#283).
- **`WindowConfig::low_memory(true)`** saves GPU memory with Vulkan and Direct3D 12 (#287). An idle `examples/minimal` went from 225 to 105 MB of private memory on Windows. It is off by default, because frames that draw very much can take longer; see `docs/BENCHMARKS.md`.
- **Overlay windows (#275).** `WindowConfig::level` keeps a window above others, also above the macOS menu bar. `click_through` lets clicks pass everywhere or only where nothing is drawn, and `AppHandle::set_click_through` changes it later. `taskbar(false)` removes the Dock or taskbar entry, and `all_spaces(true)` shows the window on every Space. The table at `WindowConfig` says what each platform supports.
- **`EayApp::on_monitors`** gives the size, position and scale of each monitor before the first window opens, and on a MacBook where the camera housing is. `AppHandle::refresh_monitors` asks again.
- **Files and text can be dragged out of the window (#273).** `UiArena::drag_out` marks a node as the source, and `EayApp::on_drag_out` tells whether another app took it. A click on the node still works. For macOS, Windows, X11 and Wayland, with a mouse.
- **Clipboard access for apps (#274).** `AppHandle::read_clipboard` and `write_clipboard` handle text, images and files without blocking the window, and `watch_clipboard` sends a message after every change. `ClipboardContent::secret` tells when a password manager marked the content. The table at `read_clipboard` says what the web and phones support. `TestHarness::handle` gives a test an `AppHandle` with a clipboard in memory.
- **`Action::scoped`** gives a message its own id within a list, for rows that send the same message as another control.
- **`Locale::format_bytes`** writes file sizes such as `1.5 MB` with the locale's decimal separator. `format_bytes_in` takes `ByteUnits::Binary` for `MiB`, and `ByteUnits::split` returns the number and the unit apart (#289).

### Changed
- **`UiArena::reduced_transparency` follows the system** on macOS, iOS and Windows too, so frosted and glass surfaces are solid for users who turned transparency off. An app that sets it keeps its own value.
- **One-line text (`max_lines: 1`) can now shrink** in a row, so it is cut instead of pushing its siblings out. This includes rich text, and text with letter spacing is cut at its real width.
- **`Navbar`** keeps its right side at full width and lets the left side shrink.

### Fixed
- **Pasting into a text field** when the clipboard holds no text no longer inserts the text last copied in the app, and on X11 it no longer clears what the app copied.
- **`Select`**: screen readers now see the options of an open menu, with the selected and disabled ones marked.
- **`DataTable` cut long text in the middle (#280).** In rows of fixed height, text now stays on one line and ends in `…`. Resting the pointer on it shows all of it. Other tables still wrap; `TableColumn::wrap(false)` turns that off per column.
- **`Status` with `StatusKind::Online` redrew the window all the time (#281).** It is steady now; `.pulse(true)` brings the animation back. `Building` still pulses, but not under reduced motion. `Skeleton`, `Carousel` autoplay and animated `FlowEditor` edges also hold still then.
- **Native apps ignored the system's reduced motion setting (#282).** `prefers_reduced_motion` now follows it on Windows, macOS, Linux (GNOME and KDE settings), iOS and Android, from the first frame on and again when the window gets focus. An app that sets `arena.reduced_motion` itself keeps its value.
- **`focus_auto_field` did nothing for a field that was not built yet (#286).** The field now takes focus when it appears in that frame or the next one. See `docs/KEYBOARD_NAVIGATION.md` for a dialog that opens with its field focused.
- **Selecting text that was cut with `max_lines`** highlighted the wrong place.
- **Text kept its old size** when only its line limit, wrapping or rich-text spans changed.
- **`WindowConfig::transparent(true)` was still opaque on macOS (#271).** The surface now uses a transparent mode where the platform has one. A canvas colour with zero alpha is clear, whatever its RGB. In the browser the page behind the canvas shows through, and frosted and glass surfaces stay see-through where nothing is behind them. Without `transparent(true)` the canvas is always opaque.
- **File drops had an old position on macOS, and every `Dropzone` lit up at once (#272).** Drops now report where the files landed, and `UiArena::files_hover_pos` follows them while they hover. Only the `Dropzone` under the files highlights.
- **File dialogs lost non-English names on Windows and ignored `directory` and `filter` everywhere (#279).** Native dialogs now use the `rfd` crate. They belong to the window that is in use, and Linux works through the desktop portal without `zenity`.

## [0.23.0] - 2026-12-23

### Added
- **iOS target (#125).** Apps run on iPhone and iPad. Focusing a built-in text field opens the keyboard, with composition for Japanese and other input methods, and the page shrinks to stay above it. Rendering pauses in the background. Copy uses the iOS clipboard. Tested in the simulator, not yet on a device. See `docs/IOS.md` for build steps and limits.
- **Android target (#124).** `run_android_app` starts an app from `android_main`, and `examples/minimal/android` has the Gradle project and a build script. Focusing a built-in text field opens the keyboard, with suggestions, and a physical keyboard works with its shortcuts. The app gives up its surface in the background and restores it later. The clipboard and the system's dark mode work. Tested in the emulator, not on a phone yet. See `docs/ANDROID.md`.
- **`EayApp::on_back`** for the Android Back button and gesture.
- **`UiArena::safe_area`**: space covered by the notch, the home indicator and the soft keyboard. `AppShell` keeps its content out of it. It is zero on desktop and the web.

### Changed
- **`AppShell` body no longer grows past the window**, so a `scroll_y` column in it scrolls without a fixed height.
- **`examples/minimal`** is a library with a small `main.rs`, because Android loads the app as a library. It uses built-in text fields, scrolls, and has a drawer menu on phones.

### Fixed
- **`AppShell::compact_drawer`**: page text no longer shows through the open drawer.

## [0.22.0] - 2026-12-23

### Breaking
- **Toast default surface is solid and tone-aware announcements changed (#220).** `Toast` backgrounds are now opaque `colors.elevated` (was an 8% tint of the tone colour, which let page content show through). Only `Danger` toasts use `AccessRole::Alert` (assertive); other tones use `AccessRole::Status` (polite). Code that matched the default toast as an `Alert` must match `Status` instead.
- **`generate_strong_password()` now draws from the OS / Web CSPRNG and no longer takes a `seed` (#205).** Previously it used a deterministic LCG with fixed character-class positions; apps that generated user credentials with the old seeded function should rotate/regenerate those passwords. Added `PasswordGeneratorConfig`, `generate_password(&PasswordGeneratorConfig)`, and `generate_strong_password_for_tests(seed)` for deterministic tests.
- **`Ctrl/Cmd+K` no longer aliases to `NamedKey::F1` (#174).** Previously `eayui-core` translated `Ctrl/Cmd+K` into `on_key_named(NamedKey::F1, mods)`. Migrate to `EayApp::on_key_char("k", mods)` or `arena.on_shortcut(Shortcut::primary('k'), Msg::OpenPalette)`.
- **Descriptor structs are `#[non_exhaustive]` (#123).** `WindowConfig`, `BoxDecoration`, `BoxShadow`, `BorderSides`, `Outline`, `DecorationImage`, `StrokeStyle`, and `LiquidGlass` can no longer be built with a struct literal outside `eayui-core`. Start from `Default`, a preset such as `LiquidGlass::REGULAR`, or the builder methods, then set fields. Adding fields to these structs is no longer a breaking change.

### Added
- **Screen-reader support in web builds (#190).** Roles, names, values and states are mirrored into a hidden element tree inside the canvas, and assistive technology can focus, activate and type into controls. Nothing to turn on. `scripts/a11y-web-test.mjs` checks it in headless Chrome in CI.
- **Developer tools behind the `devtools` feature (#248, #249, #250).** Off by default; builds without it are unchanged. `F12` or `Cmd/Ctrl+Shift+I` opens an overlay on native and web with a performance badge (frame rate, `view` / layout / emit / GPU times, node and draw counts), Pick (hover a widget to see its margin, padding and content areas, name, `file:line` and size), Outlines (a frame around every node) and Tree (a resizable panel with the searchable node tree and the layout, style and semantics of the selected node). `ui!` tags each node with its widget name and source line; `DivBuilder::debug_label` does it for builder code. `UiArena::inspect_snapshot` and `eayui_core::devtools::InspectSnapshot` give the same data to your own tools.
- **`system-fonts` feature (#104).** Loading the installed fonts on native can now be turned off. It is on by default. A build with `default-features = false` must add it to keep Chinese, Japanese, Korean and emoji text on desktop.
- **App state survives development restarts (#262).** Implement `EayApp::save_state` and `restore_state`, and `cargo xtask dev <package>` rebuilds and restarts the app when a file changes and brings the state back. A failed build leaves the running app alone. With the `dev-state` feature, web apps keep their state across page reloads.
- **Load fonts after the first frame (#188).** `AppHandle::load_font(family, bytes)` registers a font while the app runs and redraws every window; `AppHandle::load_font_from_url` (web) downloads it first. A web build without `color-emoji` can fetch Noto Color Emoji this way instead of embedding 11 MB.
- **Rich-text paragraphs with links and selectable static text (#254, #255, completes #189).** Added `TextSpan` (`color`, `weight`, `bold`, `family`, `size`, `italic`, `underline`, `strikethrough`, `on_click`, and `TextSpan::link`), `rich_text(arena, spans, default_color, default_size)`, and `Rich(spans, ..)` in `ui!`, supporting mixed per-span styles, wrapping, `max_lines` ellipsis across spans, per-span decorations, and pointer hit-testing for clickable links across native, WASM, and `TestHarness`. Added `text_selectable(arena, node, selection_color)` and `Text(.., selectable)` in `ui!` backed by read-only `AutoField` state (drag selection, double-click word selection, `Cmd/Ctrl+A`, `Cmd/Ctrl+C` copy, no edits/IME/blinking caret), plus `TestHarness::clipboard()` and re-exported `ModifiersState`.
- **Italic, underline, strikethrough, and letter spacing for `Text` (#253).** `Text` in `ui!` now accepts `italic`, `underline`, `strikethrough` (bare flags or booleans), and `letter_spacing: px` via `text_style(arena, node, TextLayout)`. Italic uses a registered italic face or falls back to `cosmic-text`'s synthetic 14° slant; underline and strikethrough draw per-line horizontal rects matching the text colour; `letter_spacing` widens both measured layout widths and shaped glyph positions and is included in both measure and shape cache keys. Also split `text/mod.rs` shaping into `text/shaping.rs` to stay well under the 600-line guardrail.
- **Text alignment and `max_lines` ellipsis for `Text` (#189).** `Text(.., align: Center, max_lines: 2)` aligns each line to `Start` (default), `Center`, `End`, or `Justify` within the box (the last line of a justified paragraph stays at its natural width). `Start` and `End` follow the paragraph direction, so Arabic `Start` sits on the right. `max_lines` cuts text at the box width and ends the last visible line with `…`, and the node's height is the cut height. Added `TextAlign`, `TextLayout`, `text_layout(arena, node, align, max_lines)`, `TextEngine::fit_to_lines`, and `TextEngine::shape_text_aligned_into`; `shape_text_styled_into` is unchanged and start-aligned. Italic, decorations, letter spacing, rich paragraphs, and selectable static text are not in this change.
- **Layout shorthands `Expanded`, `Center`, `Padding`, and `Spacer` in `ui!` (#227).** `Expanded(child:, flex:)` grows and shrinks to zero so long `no_wrap` text cannot push its siblings out, and its child fills the box on both axes. `Center(child:)` centres its child in the parent, `Padding(insets, child:)` takes a number or `EdgeInsets` (`EdgeInsets` now implements `From<f32>`), and `Spacer(flex:)` is an empty box that takes the free space. They lower to plain `div()` calls with no layout engine change, and they are recognised only as bare names, so refer to your own type through a path (e.g. `my_ui::Padding(..)`) if it shares one of these names.
- **Headless `TestHarness` and plain-event input processor (#192).** Added `eayui_core::TestHarness` (`click`, `click_at`, `type_text`, `press_key`, `press_shortcut`, `scroll`, `touch_tap`, `touch_drag`, `advance`, `find_by_role`, `find_by_label`, `find_by_role_and_label`, and multi-window `open_window`/`window_dirty`) backed by plain `InputEvent` processing decoupled from `winit` and the GPU. Ships with regression tests for click press/release matching (#172), touch tap/scroll/cancel (#170), `Cmd/Ctrl+K` shortcuts (#174), and multi-window redraws (#180).
- **Keyed scopes for uncontrolled widget state (#187).** `UiArena::scope(key, |a| ...)` gives each toggle, stepper, slider, and text field built inside it an identity from `key`, so its state follows the row through reorder, insert, and delete. Keys outside any scope are unchanged. In `ui!`, `for item in items key item.id { .. }` scopes each row the same way.
- **`eayui-emoji-font` crate.** The colour emoji font moved out of `eayui-core` into its own crate, because it is too large for one crates.io package together with the engine. The `color-emoji` feature works as before, and only web builds that use it download the font.
- **Colour emoji and Arabic font feature flags (#188).** `eayui` and `eayui-core` gained `color-emoji` (WASM builds only, about 11 MB) and `arabic-font` (about 0.5 MB). Both are on by default, so existing apps keep their output. Turning both off drops `eayui-minimal`'s release `.wasm` from 20.2 MB to 9.0 MB. `cargo xtask wasm-size` now fails CI when that build passes 10 MB.
- **Locale, built-in UI strings, Bahasa Indonesia, date/number formatting, and app-wide RTL (#219).** Added `Locale`, `UiStrings`, `DateOrder`, and `UiDirection` on `UiArena::locale` (default `Locale::en()`, plus `Locale::id()` for Bahasa Indonesia). Formats dates and numbers according to the active locale and propagates built-in strings (`Dropzone`, `Form`, `Toast`, `ToastManager`).
- **`Form` and `FormState` with validation and submit handling (#221).** Tracks field values, touched/dirty flags, `has_unsaved_changes()`, `reset()`, synchronous rules (`Required`, `MinLen`, `MaxLen`, `Range`, `Pattern`/`email`, `Custom`), cross-field rules, and async errors (`set_async_error`). Errors show on blur or submit and update live while typing; invalid submit focuses the first errored field; `Form` binds Enter and blocks double-submit while `submitting(true)`.
- **Non-blocking native and web file dialogs connected to `Dropzone` (#223).** Added `AppHandle::open_file_dialog` (`FileDialogRequest` / `FileDialogResult` / `FileFilter`) for open, multi-open, pick folder, and save on macOS/Linux/Windows (background thread) and web (`<input type="file">` / Blob download). Upgraded `Dropzone` with `DropzoneLimits` (shared type/size/count validation for dropped and picked files), keyboard activation (click/Enter/Space), error banner, and `Attachment`-based selected file list (`DropzoneFile`) with progress and remove buttons.
- **`ToastManager` queue with positions, timeouts, and pause (#220).** Owns a queue of toasts for one window: six `ToastPosition`s, `max_visible` (default 3; the rest wait), auto-dismiss via `ToastSpec::duration` (counted only while visible), `ToastSpec::persistent` for loading states, `update(id, spec)` to change a toast in place (for example loading to success), and `dismiss` / `clear`. Timers pause while the pointer is over a toast or keyboard focus is on its dismiss button. `advance(arena, dismiss)` runs from `on_frame`, `view(arena, theme, dismiss)` returns the layer above dialogs (`TOAST_Z_INDEX`), and exits animate out (reduced motion removes them at once). Push from background work through `AppHandle::dispatch`.
- **`DescriptionList` for label and value details (#224).** Read-only pairs via `DescriptionItem::new` / `missing` / `node`, with `columns(1..=4)`, `.span(n)`, `placeholder`, `labels_beside`, `bordered`, and `compact`. Drops to one column when `arena.is_compact()`. Documented in the catalog with a live preview.
- **Text field `max_length`, grapheme counter, clear button, auto-growing `TextArea`, and WCAG 2.2 contrast/target polish (#216, #218).** `TextInput`, `TextArea`, `InputGroupInput`, and `InputGroupTextarea` now support `max_length` (enforced across typing, paste, and IME using Unicode grapheme clusters via `eayui_core::element::grapheme_count`), `show_counter(true)` (live-announced near the limit), and `clearable(true)` / `on_clear` (24×24 px button that clears and returns focus to the field). `TextArea` and `InputGroupTextarea` also support `auto_grow(true)` with `max_rows(n)` before scrolling. Added `ColorTokens::input_border` (≥ 3:1 contrast against `surface` across all dark/light themes and presets) for inputs, checkboxes, and radios; darkened light-theme `danger` to `#B91C1C` (≥ 4.5:1 on `surface`); raised `TimePicker` arrows, unlabeled `Checkbox`, `Combobox` chip remove, and `Rating` stars to ≥ 24×24 px; and updated `Rating` to use filled stars (`Icon::filled`) plus half stars via `Rating::value_f32`.
- **`DataTable` virtualization and row selection, and `TreeView` keyboard and selection model (#213, #217).** `DataTable::indexed(columns, count, make)` builds rows by index, and `DataTable::fixed_height` windows the body so only visible rows (plus overscan) are built; use `DataTable::selected_count` for indexed tables. Rows carry `TableRow::select_actions(toggle, shift_range)`; holding Shift dispatches the range action (`UiArena::bind_shift_alternate`). Screen-reader rows read `Row N: <cells>` with the real row number. Added `DataTable::loading(true)` ("Loading rows…"). `TreeView` gains Right (expand, or enter the first child), Left (collapse, or return to the parent), F2 rename (`TreeNode::on_rename`), typeahead within the nearest focus group, `TreeNode::on_toggle` (chevron has its own action, so the label selects), `TreeNode::checkable` with tri-state `TreeNode::check_state` (`TreeCheckState`), `TreeNode::lazy_branch` with `TreeNode::loading`, and `TreeView::fixed_height` for windowed trees. Not in this change: expandable `DataTable` rows and multi-column sort (follow-up). Shared windowing lives in `virtual_rows`. Keyboard bindings are now `KeyBinding::{Dispatch, Focus}`; `UiArena::focus_key_action` is replaced by `focus_key_binding`.
- **`MultiSelect` parity with `Select` and shared `MenuEntry` across `DropdownMenu`/`ContextMenu`/`Menubar` (#214, #215).** `MultiSelect` now supports `label`, `hint`, `error`, `disabled`, `invalid`, `size`, `style(SelectStyle)`, `on_dismiss`, `searchable(true)`, `on_select_all`, `on_clear`, `max_selected`, `"+N"` chip overflow (`max_visible_chips`), Backspace removal of the last chip, and a neutral default placeholder (`"Select options..."`). `DropdownMenu`, `ContextMenu`, and `Menubar` now share `MenuEntry` (`ContextMenuEntry`) while keeping `MenuItem` backwards-compatible; `DropdownMenu` gains custom triggers (`with_trigger` / `.trigger(NodeId)`), a real chevron default trigger, start/end alignment (`.align(ContextMenuAlign)`), letter typeahead (`UiArena::focus_group_typeahead`), and Right/Left submenu keyboard navigation (`UiArena::bind_focus_key`).
- **Cross-month date ranges, month/year menus, `DateRangePicker` on `Calendar`, and `DateTimePicker` (#212, #222).** `Calendar`, `DatePicker`, and `DateRangePicker` now support `CalendarDate` ranges across months (`selected_date_range` / `date_range`), `two_months(true)` side-by-side view with automatic hover preview, and real Month/Year dropdown lists (`on_select_month`, `on_select_year`, `year_range`). `DateRangePicker` is rebuilt on `Calendar` (migration: prefer `date_range(Option<CalendarDate>, Option<CalendarDate>)` over `range(Option<u32>, Option<u32>)`). Added `DateTimePicker` and `DateTimeValue` (explicit `utc_offset_minutes`, typed input + `parse_date_time`, calendar + scrollable time list with `minute_step`, 12/24h, seconds, min/max bounds, and `range_mode`).
- **Calendar date rules (#212).** `CalendarDate` is the shared Gregorian date type. `Calendar` and `DatePicker` accept `min_date`, `max_date`, `disabled_when(fn(CalendarDate) -> bool)` (days outside the range or matching the rule are blocked from clicks and the Tab stop), `first_day_of_week(Option<FirstDayOfWeek>)` (`Sunday`, `Monday`, `Saturday`; `None` keeps the locale default), `iso_week_numbers(true)` (ISO 8601 week numbers; `iso_week_of` is exported), and `today_date(Option<CalendarDate>)`, which highlights today only while its month is shown. Migration: `today(day)` is unchanged, but it highlights that day number in every month, so prefer `today_date` for a single date.
- **Grapheme-cluster text editing (#178).** Backspace, Delete, arrow keys, click and drag, word selection and `truncate_auto_field` move by whole grapheme clusters in built-in text fields, and `CodeEditorBuffer` does the same, so ZWJ emoji, flags, skin tones and combining accents are never split.
- **Right-to-left caret and selection (#177).** Caret stops put each RTL character's logical start on its right edge, so the caret, clicks and selection highlights match the edited character, including mixed LTR/RTL selections that split into several highlight spans.
- **Cached caret positions (#183).** Caret stops are cached per hard line and per whole text, so an idle focused field does no shaping and editing one line of a long field reshapes only that line (`caret_typing_2k_lines` bench). Undo history is capped at 4 MiB of copied text per field.
- **Screen-reader actions for text fields, sliders and steppers (#185).** Text fields publish Click and SetValue; Focus or Click on a field routes typing to it and reports `on_field_focus`; SetValue replaces the text and reports `on_field_change`; Focus scrolls the control into view; sliders and spin buttons publish Increment / Decrement.
- **Keyboard control of sliders, range sliders and knobs (#191).** They are Tab stops; arrows step, Page Up / Down step by ten, Home / End jump to the limits, direction follows RTL, each range thumb is focused separately, uncontrolled knobs keep their value in the arena, and an open `Combobox` closes on Escape without app key code.
- **App keyboard shortcuts & non-Latin layout support (#174).** Added `Shortcut::primary(...)`, `UiArena::on_shortcut`, and `EayApp::on_key_char` with platform-neutral primary modifier (`Cmd` on macOS, `Ctrl` elsewhere) and physical-key fallback for non-Latin layouts; no character shortcuts (`Ctrl+S`, `Ctrl+F`, etc.) are swallowed.
- **Touch tap, drag, horizontal & vertical scroll, and cancel (#170).** `WindowEvent::Touch` now activates taps within 8 px slop with pressed feedback, follows `on_drag` controls (sliders, `Draggable`), focuses text fields at the tapped caret, scrolls both axes, clears hover on lift, and cancels cleanly on `TouchPhase::Cancelled`.
- **Press/release click matching (#172).** Left-click and right-click context menus now dispatch only when press and release land on the same `ActionId`, so sliding off cancels the click.
- **Masked password field clipboard & word protection (#179).** Masked `TextInput::password(true)` and unrevealed `PasswordInput` fields block copy/cut without deleting text and treat the value as a single word for jumps and double-click.
- **Normalise Windows `\r\n` and lone `\r` line endings (#184).** Built-in text fields normalise initial, controlled, pasted, and replaced text to `\n` without triggering controlled-field reset loops.
- **GPU pixel regression tests (#121).** Added `eayui_core::headless::HeadlessRenderer` (native offscreen `Rgba8Unorm` rendering through the real `GpuContext` WGSL pipelines + RGBA8 readback + `compare_rgba` diffing) and a 20-scene pixel regression suite (`crates/eayui-components/tests/pixel_regression.rs`) covering all SDF modes, gradients, shadows, text, vector paths, images, backdrop blur, liquid glass, icons, and full components in dark and light themes. `cargo xtask pixel-refs` regenerates the reference PNGs; CI installs Mesa lavapipe on Ubuntu and uploads `target/pixel-diffs/` on failure.
- **Web IME composition input (#96).** Added a runner-owned hidden `<textarea>` helper (`app/web_ime.rs`, `wasm32` only, following `docs/ARCHITECTURE.md` §6) that takes focus while an `eayui` text field is focused, positions itself at the caret so the browser's IME candidate window opens there, and routes `compositionstart`/`compositionupdate`/`compositionend`, ordinary `input`, and navigation/edit `keydown` events through the same `handle_ime` / `sync_ime` path as native. Focus returns to `#eayui-canvas` when the text field blurs.
- **Docs counts and version generated from code (#122).** `cargo xtask docs` reads the component catalog, icon set, and workspace version from `eayui-docs` (`stats` module, `doc_stats` binary) and rewrites every marked count in the README, CLAUDE.md, AGENTS.md, skills, and architecture/roadmap docs. It also regenerates the catalog in `docs/COMPONENTS.md` and syncs `package.json` and `landing/index.html` to the workspace version. `cargo xtask docs --check` (run by `cargo xtask check` and CI) fails without writing when anything is stale. The docs portal's component, icon, and version strings now come from the same source. Also fixes the stale `package.json` version (0.9.0) and the 169 vs 170 component count, since the catalog includes Canvas.
- **Accessibility roles for Form Controls (#107).** Expanded `AccessRole` and `Accessible` (`CheckBox`, `Switch`, `RadioButton`, `ComboBox`, `ListBoxOption`, `Slider`, `SpinButton`, `MultilineTextInput`, `Group`, `Label`, `Region`, plus `checked`, `expanded`, `selected`, `invalid`, and numeric range bounds) and `DivBuilder::accessible`. All 43 Form Controls components now emit semantic accessibility metadata, `Button::a11y_label` supports explicit labels for icon-only buttons, and non-clickable accessible nodes (disabled controls, labels, groups) receive stable hashed AccessKit ids.
- **Accessibility tree, native (`Accessible`, `AccessRole`, `UiArena::set_accessible`).** On native desktop, buttons and text fields publish a semantic tree to the OS through AccessKit after each layout. The tree carries role, label, value, and disabled state, and Focus and Click requests from assistive technology reach the same paths as keyboard and pointer input. Identity comes from each control's click action, so it stays stable across frames. Nothing is built unless an assistive technology is listening. Disabled buttons and read-only fields are not published yet, and web has no tree (tracked in #106).
- **Accessibility roles for overlays and navigation (#108).** Added `AccessRole` values for dialogs, alerts, status messages, tooltips, menus, tabs, trees, links, and landmarks, plus `Accessible::modal`, `live`, and `current`. Dialogs, drawers, sheets, and command palettes are announced as modal, and while one is open the content behind it is hidden from assistive technology. Toasts, alert banners, and status indicators are polite live regions. Menus, menubars, tab lists, and trees publish their items as children, and active links, steps, and pages expose their current state. All 38 components in the Overlays & Feedback and Navigation categories emit this metadata. The tree is now hierarchical, so a node's children are its nearest accessible descendants.
- **Accessibility for data display and catalog previews (#109).** Tables publish rows, column headers with sort state (`Accessible::sort`), and cells. Charts publish a text summary of their data (`Accessible::description`). Lists, timelines, progress bars, trees, media players, and the remaining Data & Display, Layout & Views, and Effects components set role and label. The catalog gate test (`catalog_previews_label_every_clickable_node`) fails when any catalog preview has a clickable node without a role and label. Known limits are listed in `docs/ARCHITECTURE.md`.
- **Keyboard navigation audit (#110).** Added roving arrow/`Home`/`End` navigation to `Select`, `Combobox`, `CommandPalette`, `Accordion`, `ToggleGroup`, `InteractiveTabs`, `NavigationMenuList`, and `Calendar`, plus focus trap + `Escape` dismiss on open `Select` and `Escape` dismiss on `SpotlightTour`. Published the per-component key table in `docs/KEYBOARD_NAVIGATION.md` with integration tests in `a11y_keyboard_audit.rs`.
- **CSS Grid layout (#113).** Exposed `GridTrack` (`Px`, `Fr`, `Auto`), `GridPlacement` (`auto`, `line`, `span`, `line_span`), and `DivBuilder` / `ui!` grid properties (`grid_cols`, `grid_columns`, `grid_rows`, `column_gap`, `row_gap`, `col_span`, `row_span`, `grid_column`, `grid_row`, plus the `Grid(...)` shorthand). Reimplemented `BentoGrid` on CSS Grid and updated `examples/dashboard` to use a spanning grid without nested flex wrappers.
- **Canvas paint node (#114).** Added `Canvas` and `CanvasPainter`: a sized, clipped node whose paint callback draws arcs, lines, dashed lines, triangles, filled and stroked rounded rects in local coordinates. Shapes are GPU SDF children, so clipping, inherited opacity, transforms, and z-order follow the normal tree. Usable from `ui!` as `Canvas(w, h, paint: |p| ...)`. New `examples/canvas-gauge` draws a custom gauge.
- **Tiered Canvas showcase in `eayui-docs`.** Added `/docs/components/canvas` with a live Simple → Intermediate → Complex hero preview and 5 progressive examples (progress rings & geometric emblem, inline sparklines with SLA thresholds, custom gauge & rotary knobs, 5-axis radar chart, audio spectrum waveform & directed pipeline node graph) plus `ui!` Macro & Builder snippets.
- **Arbitrary vector paths (#116).** Added `VectorPath`, `PathBuilder` (`move_to`, `line_to`, `quad_to`, `cubic_to`, `arc`, `arc_to`, `close`, `rect`, `circle`), `FillRule` (`NonZero`, `EvenOdd`), `LineCap`, `LineJoin`, `StrokeStyle`, and `CanvasPainter::fill_path` / `fill_path_with` / `stroke_path`. Chose cached CPU rasterisation via `tiny-skia` into `ImageRegistry` (recorded in `docs/ARCHITECTURE.md` §7) for analytic anti-aliasing at every `UiArena::scale_factor`, zero new transitive crates, full native + WebAssembly parity, and exact clipping/opacity/z-order. Added `cargo bench -p eayui-core --bench vector_paths` (~0.08 ms warm / ~8.8 ms cold for 300 mixed paths).
- **SVG display (#115).** Added `decode_svg_rgba8` (via `resvg`) in `eayui-core` and `Image::svg(bytes)` / `ImageSource::Svg` in `eayui-components`. SVGs rasterise at `UiArena::scale_factor`, re-rasterise when the displayed size changes meaningfully (16 px quantization buckets), cache results in `ImageRegistry`, work on native and WebAssembly, and render the standard `Image` error state on invalid SVG data. Added `examples/svg-logo`.
- **Engine benchmarks tracked in CI (#117).** Added `eayui-core` `engine` benchmarks (`view_build`, `layout`, `draw_list` at 1k/10k/100k nodes, plus cold/warm text shaping) and `eayui-components` `virtual_list` scroll benchmark (100k rows), runnable with `cargo xtask bench` / `cargo xtask bench --check`. Added a `Benchmarks` CI job in `.github/workflows/ci.yml` that warns at +30% and fails past the CI limit in `docs/benchmarks-baseline.json`, with baseline numbers recorded in `docs/BENCHMARKS.md`.
- **Retained layout tree (#118).** The Taffy tree now persists across frames on each `UiArena`. Only changed styles, children, and text are pushed, so Taffy's layout cache skips untouched subtrees. Results match a fresh layout frame for frame (`layout_retain_tests.rs`). Static trees lay out about 6–10x faster (10k nodes: 18.6 ms → 2.0 ms); a tree where every style changes each frame is about 2.5x faster.
- **Skip `view()` on animation-only frames (#119).** Added `UiArena::bind_spring_translate_x` / `bind_spring_translate_y` / `bind_spring_opacity`, `reemit_retained_layout`, and `EayApp::allow_animation_only_frames` (opt-out). Frames driven only by animation progress (scroll damping, FLIP layout animations, micro-press, or node-bound springs) skip `EayApp::view` and Taffy solving and re-emit directly from the retained tree, with fingerprint-equivalence tests and an `anim_only_10k` benchmark staying within the 120 Hz (8.33 ms) budget.
- **CI on macOS and Windows (#120).** Expanded `.github/workflows/ci.yml` and `.github/workflows/release.yml` to a 3-OS matrix (`ubuntu-latest`, `macos-latest`, `windows-latest`) running Clippy and workspace tests on all three operating systems while keeping `rustfmt`, `rustdoc`, and `wasm32` checks on Linux.
- **Colour emoji.** Emoji render in colour on native and web. Colour glyphs go into a second RGBA glyph atlas; the text shader samples both atlases and the per-glyph flag picks one, so monochrome text is drawn as before. Emoji shape with the system face on native. WASM bundles Noto Color Emoji (SIL OFL 1.1, about 11 MB) and shapes emoji runs with it, because browsers give the canvas no system fonts; caret placement follows the same runs. The emoji picker gained colour emoji entries after the symbol set, so existing indices are unchanged.
- **System font fallback on native (CJK).** Native builds load the installed system fonts, so Japanese, Chinese, and Korean text falls back to a system face instead of missing-glyph boxes. The option is on by default; the cost is about 15 ms at startup on macOS. WASM builds only have the bundled fonts, so apps register CJK fonts with `FontRegistry`.
- **Native IME composition (`WindowEvent::Ime`).** On native desktop, text fields accept input-method text: Japanese, Chinese, Korean, and dead-key sequences. The OS input method is enabled only while a text field has focus. Composing text is drawn at the caret with an underline and reaches the app only when committed, and cancelling leaves the field unchanged. The candidate window follows the caret. Web composition is tracked separately in #96.
- **Custom fonts (`FontRegistry`, `EayApp::register_fonts`, `FontFamily::Named`).** Apps register font bytes (for example `include_bytes!`) once before the first frame, then select the family with `FontFamily::Named("Family Name")` or `FontTokens::ui_family` to use it for all UI text, measurement, and caret placement. Registration checks that the file provides the given family name and returns `EayError::InvalidFont` otherwise. Families the app did not register fall back to the bundled Inter. Added a Lobster brand-font toggle to `examples/styling`.
- **Multi-window support (`WindowKey`, `AppHandle::open_window`, `AppHandle::close_window`, `EayApp::view_for_window`, `EayApp::on_window_closed`).** Native apps can open additional windows at runtime with independent `WindowConfig` constraints, input, focus, animations, and GPU resources; closing a secondary window drops its GPU resources while closing `WindowKey::MAIN` exits the app. WebAssembly builds remain single-canvas and return `EayError::Unsupported`. Added runnable `examples/multi-window`.
- **OS file drop (`EayApp::on_file_drop`, `DroppedFile`, `UiArena::files_hovering`).** Files dragged from the file manager (native) or the browser (web) reach the app one at a time with the pointer position. `DroppedFile::read_bytes` reads the contents on both targets. The arena's `files_hovering` flag is true while files hover over the window, and `Dropzone` highlights from it. The docs portal's `Dropzone` preview lists the names of dropped files.
- **Window configuration (`WindowConfig`, `WindowIcon`, `EayApp::window`).** Apps can configure initial size, minimum/maximum size, outer position, `resizable`, `decorations`, `transparent`, and an RGBA8 `WindowIcon`. Defaults match the previous `1120 × 740` window; desktop-only options are ignored on WASM. `examples/counter` sets a minimum size and icon.
- **Event-loop wake and background tasks (`AppHandle`, `EayApp::on_start`, `spawn`).** Apps receive a cloneable, `Send + Sync` `AppHandle` once at startup to call `request_redraw()` or `dispatch(msg)` from any thread and wake the idle event loop on native and WASM. `spawn` runs work on an OS thread on native and as a local future on WASM (`spawn_local` is also exported on WASM). Added runnable `examples/async-loader`.

### Changed
- **`TextEdit` has two new public fields (`compose`, `compose_color`)** for drawing IME composition underlines. Code that builds `TextEdit` with a struct literal must set them (`compose: None`).
- **Native clipboard through `arboard`.** Copy, cut, and paste on macOS, Windows, X11, and Wayland no longer spawn `pbcopy`, PowerShell, `wl-copy`, `xclip`, or `xsel` per operation. A clipboard failure falls back to the in-app clipboard without panicking. The web path is unchanged.
- **Breaking: `Pagination::new` takes a `make` closure** instead of a family base id: `Pagination::new(page, total, prev, next, |i| Msg::Page(i))`. Use the new `Pagination::uncontrolled(page, total)` for arena-owned state (the old `AUTO_ACTION` form).

### Fixed
- **Web apps start on WebGL devices with fewer than 8 colour attachments.** The engine asked for the default of 8 although it draws to one target, so the GPU setup failed and the page stayed empty.
- **VoiceOver and NVDA can activate controls with typed messages (#190).** Requests to focus or press a control were dropped on native when its action was a `Message` or built-in state, which is almost every control: such ids were mistaken for nodes without an action. Focusing another control through assistive technology now also leaves the text field that was being edited.
- **Uncontrolled state no longer grows without limit, and reorders keep their state (#187).** Toggles, steppers, sliders, text fields, and motion values that a frame does not build or write for `WIDGET_STATE_IDLE_SECS` (300 s of animation-clock time, which runs only while frames run) are dropped, so keys created per item no longer accumulate. Unsent text and state survive a short absence such as a tab switch. Scroll positions and persisted floats are not swept.
- **Command (⌘) shortcuts work in the web build.** Copy, cut, paste, undo, and select-all now accept Command on wasm32, not only Control. Previously the web build accepted only Control on macOS.
- **Enabled `InputGroup` outlines meet 3:1 contrast.** The enabled border uses `ColorTokens::input_border` instead of `border_strong`, and the disabled border uses `input_border` too.

## [0.21.0] - 2026-12-20

### Added
- **Typed messages (`eayui-core`, `eayui-components`).** A node can carry a value of the app's own type instead of a hand-picked number: write `.on_click(Msg::Save)`, or `on_click: Msg::Save` in `ui!`, and receive it in `EayApp::update`. Every builder method and constructor that took an `ActionId` (`div()`, and all components) now takes `impl Into<Action>`, so a message or a plain id. Drags and drops arrive through `on_drag_msg`, `on_drag_end_msg`, and `on_drop_msg` (`DropEvent` carries the source and target messages). A component that emits `base + index` takes `indexed(Msg::Tab)` and delivers `Msg::Tab(index)`. `UiArena::is_hovered`, `hover_factor`, `dragging`, and `set_modal_dismiss` take a message too. A message type is marked with `impl Message for Msg {}`; one of the wrong type is reported in debug builds when the frame is built. `Action`, `DropEvent`, `Message`, `indexed`, and `message_id` are in the prelude. `ui!` reads `Type::Variant(..)` as a value, so messages with data work inline (`on_click: Msg::Row(7)`). All examples and `eayui-showcase` are written this way. In the docs portal, the navbar, sidebars, table of contents, and command palette use messages; the rest of the portal still uses ids. Design and migration plan: `docs/RFC_STATE_MODEL.md`.

### Changed
- **Breaking: `EayApp` takes a typed `Msg`.** Declare `type Msg: Message` and handle clicks, drags and drops in `update(&mut self, msg: Msg)`. Apps that attach no messages use `type Msg = ();`.
- **Breaking: builder setters take `impl Into<Action>`** (a message or a plain id) and are no longer `const fn`, for example `VideoPlayer::on_toggle_play` and `CodeEditor::on_copy`.
- **Breaking: drag callbacks renamed.** `on_drag_msg` is now `on_drag`, `on_drag_end_msg` is now `on_drag_end`, and `on_drop(DragSession)` is now `on_drop(DropEvent<Msg>)`, which carries typed `source` and `target` messages plus the `session`.

### Removed
- **Breaking: `EayApp::on_action` and the numeric `ActionId` overloads.** A plain numeric id no longer reaches any handler. `Action::from_id` remains for arena-owned and indexed-family ids only.
- **Breaking: the `*_base` setter methods.** Pass a closure instead, for example `.on_select(|i| Msg::Tab(i))` in place of `.on_select_base(indexed(..))`. `indexed(make)` stays for hand-built families.
- **`examples/state-model`**, the prototype behind the state-model RFC. The typed counter pattern lives in `examples/counter`.

## [0.20.0] - 2026-12-19

### Added
- **Six motion-first components (`eayui-components`, 169 documented components).** `TextReveal` (headline that assembles word by word or letter by letter), `RollingNumber` (odometer where only the changed digits roll), `LoadingDots` (typing / thinking indicator in Bounce, Pulse and Fade styles), `Swap` (spring transition between two states of one control), `Magnetic` (content that leans toward the pointer) and `Confetti` (particle burst when a counter changes). Each has a docs page with a live preview, mounts in `ui!`, and respects `reduced_motion`.
- **Easing curves and spring presets (`eayui-core`).** `Easing::{EaseOutQuart, EaseOutQuint, EaseOutExpo, EaseInOutQuart}` plus the `Easing::EMPHASIZED` and `Easing::SMOOTH` presets; `Spring::SMOOTH`, `Spring::STIFF` and `Spring::with_duration(secs, bounce)`. Theme files accept the new easing names.
- **`ProgressBar::animated(key)`.** The fill eases to each new value instead of jumping.
- **`UiArena::reduced_transparency` (`eayui-core`).** Draws every frosted (`backdrop_blur`) and `LiquidGlass` surface as an opaque fill of `theme.colors.elevated` with a hairline edge. On the web it starts from `prefers-reduced-transparency` (`UiArena::prefers_reduced_transparency`).
- **Glass controls (`eayui-components`).** `SegmentedControl::glass(true)` frosts the strip and slides a clear glass thumb that swells while pressed; `Switch::glass(true)` and `Slider::glass(true)` turn the knob into a `LiquidGlass::LENS` while it is held.
- **Glass-mode backdrops (`eayui-docs`).** The Liquid Glass Studio popover has a Backdrop picker with five page backgrounds for glass mode: Aurora (default), Mesh, Horizon, Grid and Mono. The choice is saved and travels in the share URL (`bg=`).
- **Pressed glass lights up.** A `LiquidGlass` surface that is being pressed brightens and its rim sharpens.
- **`UiArena::wants_smooth_frame` and `UiArena::has_pending_motion`.** Let custom timed animations ask for full-rate redraws, and let hosts ask whether anything is still moving.

### Changed
- **Springs are solved exactly.** `Spring::step` uses the closed-form solution of the damped spring, so a spring follows the same path at any frame rate and stays stable on slow frames. Before, the same spring ended up in visibly different places at 30 and 120 fps.
- **Timed entrances run at the full refresh rate.** `Animate`, `AnimateGroup`, `Keyframes`, tab transitions and everything else built on `stagger_progress` were throttled to the ambient ~30 fps on native; they now redraw every refresh while they move.
- **Ambient loops run at ~60 fps on native (was ~30).** Spinners, shimmers and other `loop_phase` loops are twice as smooth. A screen that shows only such a loop now rebuilds about twice as often, so pause loops that are off screen.
- **Frame pacing.** Frame times are smoothed before they reach animations, and the first frame after the app was idle takes one ordinary step instead of up to 50 ms, which removes the jump at the start of hover, scroll and spring motion.
- **Backdrop blur is a real Gaussian at any radius.** The scene behind a frosted or glass surface is scaled down in halving steps and blurred there, with taps one texel apart. The old nine taps were stretched across the whole radius, so at `backdrop_blur(14.0)` on a 2x display they sat 10 to 14 pixels apart and sharp content showed through as repeated copies. Softness per radius is unchanged.
- **Backdrop surfaces share snapshots.** Neighbouring frosted or glass surfaces with the same blur now read one snapshot of the scene and are drawn inside the main pass, so a row of glass controls interrupts the frame once instead of once per control. Glass on glass still sees the glass beneath it. Surfaces outside the viewport or their clip are skipped, and uniform buffers are reused across frames instead of created per surface per frame.
- **App-wide glass mode is uniform (`eayui-docs`).** The navbar droplet toggle now follows one rule: the outermost framed surface of a card is one sheet of glass, and every themed fill inside it (toolbars, code blocks, preview stages, inputs) is a see-through tint of that sheet. Before, a colour heuristic turned some parts of a card to glass and left others opaque: preview stages, code blocks and the component index cards stayed solid next to glass neighbours. Outlined card shells, cards with a soft surface gradient and clickable cards are now included; small buttons on the page stay crisp, and floating menus get a sheet of their own.
- **`SegmentedControl` slides one thumb.** The selection thumb now glides between segments and stretches to each segment's width instead of cross-fading in place.
- **`RadioGroup` animates selection.** The dot springs in and shrinks out, and the ring colour eases.
- **`ProgressBar` indeterminate mode.** The moving segment enters and leaves past the track ends with an eased sweep, so the loop no longer jumps back to the start.

### Fixed
- **Rotated `LiquidGlass`.** Refraction and rim lighting ignored `.rotate(..)`, so a turned surface bent the backdrop along its unrotated edge. Both now follow the rotation, and the light still comes from the top of the screen.
- **`/motion` easing picker (`eayui-docs`).** Easing action ids moved to their own range so a longer `Easing::ALL` cannot overlap the preset ids; a compile-time check guards the ranges.
- **Theme export (`eayui-docs`).** The new easing curves export under their own names instead of falling back to `ease_out`.

## [0.19.0] - 2026-12-19

### Added
- **`QueryBuilder` (`eayui-components`).** Visual multi-condition AND/OR rule group builder with clickable comparison operator cycling (`is`, `is not`, `contains`, `>`, `<`, `in`), per-rule enable toggles, match count badge, `UiMount` support, and live SQL `WHERE` clause preview with copy action.
- **`analytics-01` Block (`eayui-docs`).** Revenue & Query Console block (#21) wiring `QueryBuilder` live to KPI `Sparkline` cards and a reactive `DataTable` with Desktop/Tablet/Mobile viewport reflow.
- **`/skills` AI Agent Skill Hub (`eayui-docs`).** Dedicated page with multi-agent CLI install tabs (All Agents, Claude Code, Cursor, Codex & Gemini, Manual/Git), live 10-file `SKILL.md` + references explorer (Rendered Markdown + Raw line-numbered view), and copyable starter prompts.
- **Interactive Starter App Generator (`/docs`).** Live generator for `Cargo.toml`, `src/main.rs`, `index.html`, and one-line shell scaffold supporting 4 templates, `NamedTheme` recipes, Dark/Light mode, `Density`, `ui!` vs Builder syntax, and optional GPU features.
- **Live GitHub & `crates.io` Stats Sync.** Non-blocking WASM `fetch` with 5-minute `sessionStorage` cache syncing live GitHub stars/forks, latest release tags, and `crates.io` total/90-day downloads in the Navbar and `/changelog`.
- **Breakpoint-Aware Component Previews.** Component docs & Playground Desktop/Tablet (`768px · Md`)/Mobile (`390px · Xs`) switcher now runs previews inside `arena.with_viewport_width(...)` with a live `Breakpoint` badge.
- **`CodeDiff` & `JsonTree` (`eayui-components`).** Two new interactive developer components (161 documented components total), both implementing `UiMount`: `CodeDiff` provides an LCS line diff viewer with Unified/Split mode switching, +/- stat pills, dual line numbers, and copyable unified patch output; `JsonTree` provides a collapsible, syntax-colored JSON AST inspector with bitmask node folding, depth indentation, and formatted JSON copy.
- **`review-01` Block (`eayui-docs`).** PR Code Review & AST Inspector block (#22) pairing a 3-file switcher, live `CodeDiff` (Unified/Split + Copy Patch), and collapsible `JsonTree` check manifest with PR approval workflow and responsive Desktop/Tablet/Mobile layout.
- **Floating Navbar Liquid Glass Studio & Live Rust Exporter.** Clicking the Navbar droplet button opens a floating popover anywhere in the app with App-Wide Liquid Glass toggle, 4 optical presets (`Regular`, `Clear`, `Thick`, `Lens`), 6 live sliders (`Refraction`, `Edge depth`, `Dispersion`, `Blur`, `Rim light`, `Saturation`), live copy-ready `BoxDecoration::new().liquid_glass(...)` Rust code preview, and one-click Share URL copy.
- **App-Wide Seamless Liquid Glass Mode.** Extending Liquid Glass beyond Home/Navbar to every route, sidebar, card, and overlay (`CommandPalette`, `Modal`, `ModalDialog`, `SplitDrawer`, `Sheet`, `AlertDialog`, `AvatarDetailPopup`) with synchronized optical tuning and multi-orb ambient backdrops.
- **Shareable URL State & Upgraded `⌘K` Command Palette.** Encodes and restores theme mode, base, accent, radius, density, Liquid Glass state, preset, and 6-slider tuning via URL hash query params (`#/route?mode=...&glass=1&tune=...`), with `Share Theme URL` actions across `/themes`, the Glass Studio popover, and `⌘K`. Upgraded `CommandPalette` adds instant toggles for Liquid Glass, Glass Studio, Dark/Light mode, all 6 `NamedTheme` recipes, all 3 `Density` levels, CLI quick-copy, featured `/blocks` jumps, `/icons` shortcuts, and all 161 components.
- **3-Column `/blocks` Explorer & Detail Architecture.** Redesigned `/blocks` with a collapsible left category-tree sidebar (`Blocks | 22`, top `Filter blocks` search pill, `All blocks` overview, expandable category counts), dedicated single-block detail views (`#/blocks/<slug>`) featuring breadcrumbs, Prev/Next navigation, `ui! Macro` / `Builder API` switcher, sleek icon viewport/reset/fullscreen preview stage, tabbed `Installation` (`Cargo` / `AI Prompt` / `Manual`), `Overview` with clickable widget links, collapsible `FAQ` accordion, `Related Blocks` cards, and right-hand `"On This Page"` scroll-spy TOC.
- **Top-of-Sidebar Live Search & Full Explorer Parity on `/components` & `/blocks`.** Unified both explorers with a collapsible sidebar (`PanelLeftClose`/`PanelLeftOpen`), interactive `Components (161)` ↔ `Blocks (27)` top switcher dropdown, live search pill, right-aligned category counts, `"All <category> blocks"` category-filtered grid rows, compact mobile search/navigation strip, rounded pill `"On This Page"` TOC highlight, and redesigned `/docs/components/<slug>` pages with circular Prev/Next arrows, `ui! Macro` / `Builder API` syntax bar, unified Preview/Code/Playground stage, 3-tab `Installation` (`Cargo` / `AI Prompt` / `Manual`), collapsible `FAQ` accordion, and `Related Components` cards.
- **Nested `/blocks` Subgroup Tree & 5 `Sidebar -> Variants` Blocks (27 total blocks).** Added collapsible subgroup hierarchy in the `/blocks` explorer sidebar and breadcrumbs (`Sidebar` -> `All sidebar blocks` -> `Variants (5)` + `Icon rails (1)`), plus 5 interactive pure-Rust sidebar variant templates: `Custom Width` (`Narrow 224px` / `Default 256px` / `Wide 304px` / `Roomy 352px` Spanbench Settings Console with live label-truncation summary table), `Floating Variant` (detached rounded card rail with Subtle/Elevated/Liquid Glass modes), `Inset Variant` (flush rail + rounded inset surface card with tunable outer gutter), `Offcanvas` (zero-width Push vs. Overlay Scrim toggle), and `Right Side` (right-docked Bordered/Floating inspector sidebar).
- **45 `Navbar` blocks (`eayui-docs`).** `/blocks` → `Navbar` now has 47 interactive bars in subgroups: Link highlights (spring underline / gliding hover block / segmented thumb / scroll spy), Surface and theme, Cells and splits (priority-plus overflow, contextual selection bar, density toggle), Two rows, Mobile and drawers, Mega menus, plus search, account-scope, page-header, usage-meter, player, app-toolbar, storefront and call-to-action bars. State lives in arena auto-state, so there is no new app state.
- **46 section blocks (`eayui-docs`).** New Hero (12), Footer (10), CTA (8), Pricing (8) and Banner (8) blocks in subgroups. Highlights: a Board/List/Calendar product hero, a hero that switches its phone mockup between iPhone and Android, `AnimatedNumber` stats, a waitlist counter, locale and currency footers, an accordion footer on narrow screens, a countdown sale banner, rotating messages, a seat slider and usage calculator with animated totals, a USD/EUR/IDR currency switcher and a feature matrix. The older blocks in these categories now sit in matching subgroups.
- **`NavLinks` + `NavIndicator` (`eayui-components`).** A link row with a spring-animated sliding indicator: `Underline` / `Highlight` follow the pointer, `Pill` (segmented, with icons and counts) and `Tab` mark the active link. It manages its own selection when links have no `on_click`. Documented as the 163rd component.
- **`NavigationMenu` hover mode.** `.open_on(NavMenuOpen::Hover)` plus `NavigationMenu::hovered(arena, anim_id, count)` open the hovered trigger and keep it open while the pointer is over the bar or its panel.
- **`UiArena::set_auto_int`.** Writes an auto-state integer from render code, matching `set_auto_f32` / `set_auto_ratio`.

### Changed
- **Sub-pixel layout.** Taffy's integer rounding is turned off, so spring-animated sizes and their neighbours no longer hop by 1px. Text is still snapped to device pixels at draw time.

### Fixed
- **Navbar blocks.** Mega menus open on hover (with a Hover / Click switch) as a floating panel that springs in. Priority Plus measures real link widths. Picking from the Priority Plus and Account Scope menus now closes them. The player bar's scrubber advances while playing. Narrow mega-menu bars fold the CTA into an icon.
- **`DeviceMockup` laptop.** The laptop is now a clean front view: the lid sits on a thin aluminium base with a centred thumb scoop. The squashed top-down keyboard and trackpad strip are gone, and the menu bar shows a clock instead of phone signal bars.

## [0.18.0] - 2026-12-17

### Added
- **Breakpoints.** Breakpoint support was added in `eayui-core`:
  - `Breakpoint` covers `Xs` / `Sm` / `Md` / `Lg` / `Xl` at 0, 640, 768, 1024 and 1280 px.
  - `Responsive<T>` holds a separate value for each breakpoint, mobile-first.
  - `UiArena` gains `breakpoint`, `is_compact`, `at_least`, `fit_width` and `with_viewport_width`.
- **Responsive components.**
  - `Modal`, `ModalDialog`, `AlertDialog` and `Sheet` shrink to fit narrow viewports.
  - `Navbar` drops its centre slot on phones.
  - `LayoutGrid::breakpoints(Responsive)` sets the column count per breakpoint.
  - `AppShell::compact_drawer(open, on_dismiss)` turns the sidebar into a slide-over drawer below 768px.
- **`DockPanel` on phones.** Below 768px the left and right panes slide over the centre as drawers, and the top-bar toggles shrink to icons.
- **Themes.**
  - `NamedTheme` adds six curated recipes: Ocean, Forest, Sunset, Grape, Rose and Graphite. Each combines a base, an accent, a radius and a chart palette. Use `EayTheme::named(theme, mode)`.
  - `Density` (Compact / Default / Comfortable) scales spacing through `EayTheme::with_density`, `EayThemeBuilder::density` and `SpaceScale::scaled`.
- **New components** in the `effects` module:
  - `BentoGrid` / `BentoItem`: tiles that span columns, with the column count set per breakpoint.
  - `GlowCard`: a glow that follows the pointer.
  - `BorderBeam`: a beam that orbits the border.
  - `Countdown`: tiles that roll on change, plus `split_duration`.
- **More `effects` components** (docs now cover 155 components):
  - `IconDock` / `DockItem`: a macOS-style launcher. Icons magnify near the pointer, push their neighbours aside and show their label. Also adds `dock_magnification`.
  - `OrbitingCircles`: rings of icons orbiting a centre, with alternate rings counter-rotating. Also adds `orbit_position`.
  - `PulseRings`: an expanding beacon.
  - `WordRotate`: a cycling headline word.
  - `LiquidGlass` material (`div().liquid_glass(LiquidGlass::REGULAR | CLEAR | THICK | LENS)`) and `GlassPanel`: refracting glass with colour dispersion, rim light and dark edge, drawn by a new GPU pass. The optics are ported from rust-glass (MIT/Apache-2.0). `BoxDecoration::liquid_glass` brings it to every component (`.decoration(..)` or `.decorate(arena, ..)`), and the GlassPanel docs page has an interactive playground: presets, shapes, dark glass, 8 optical sliders, and glass that follows the pointer.
  - `IconDock` additions: `DockItem::color` (app-style tile), `.badge(n)` and `.divider()`; `IconDock::glass(LiquidGlass)` renders the bar as liquid glass. Magnified icons now rise out of a fixed-height bar instead of making the bar taller.
  - `AnimatedIcon`: any icon with spin, pulse, bounce, wiggle, beat or fade motion, looping or on hover only.
  - All of them hold still under reduced motion.
- `GlowCard`'s glow is now round on wide cards. It is painted in a square layer centred on the pointer.
- **Tabbed dock panes.** `DockPane::tabs(&[(label, body)])` adds tabs to a pane, with an optional `.active_tab(index, on_tab_base)`. Without it, the panel tracks the active tab itself. `dock-01` shows Terminal / Problems / Output tabs.
- `KanbanCard::id(u64)` gives a card a stable identity for its move animation.
- Escape closes the docs mobile nav menu. Named-theme chips also apply the theme's chart palette.
- **Motion.** `KanbanBoard` cards glide to their new slot when moved (FLIP layout animation).
- **Docs.**
  - New `dock-01` "Dock Workspace Layout" block. The Desktop / Tablet / Mobile switch also triggers component breakpoints.
  - Route changes slide the article in.
  - Named-theme chips in the Theme Studio.
  - Pages for the 4 effect components (151 documented components).

### Changed
- Docs: new `glass-01` block "Liquid Glass Desktop", shown second in Featured and under its own "Liquid Glass" category. It is a fully interactive liquid-glass desktop over a calm dusk wallpaper with mountain ridges:
  - macOS-style widgets: clock, weather that cycles cities on click, music with play/pause, skip and live progress, a calendar, and reminders you can tick off.
  - A dismissible notification.
  - App windows opened from the dock. Settings toggles Wi-Fi and Focus and dims the wallpaper with a brightness slider.
  - A magnifying glass dock with app-coloured tiles, an unread badge and dividers.
  - An "Adjust glass" toggle above the block opens a settings panel. It scales refraction, edge depth, dispersion, blur, rim and saturation for every glass surface, and switches between light and dark glass. Reset restores the defaults.
- Docs: glass mode. Toggle it with the droplet icon in the header or the "Glass" button on Overview. The header becomes liquid glass floating over the page, and content on every page scrolls underneath it. Overview swaps its backdrop for a landscape wallpaper (dusk in dark theme, dawn in light theme), and its release pill and secondary CTA turn into glass. The Icons page body height now accounts for the announcement bar.
- `PatternBackground` (effects): dot, grid or plus pattern with an elliptical edge fade (`.fade`, `.focus`), scroll offset and an optional pointer lens (`.interactive(key)`) that swells and tints nearby marks. Docs page with Dots / Grid / Plus demos.
- Docs: unified viewport-fixed Overview backdrop shared by both Normal and Liquid Glass modes, combining accent-reactive ambient orbs, a live cursor-tracking pointer spotlight, and a scroll-parallax retro ASCII architectural matrix. In Glass mode, all Overview showcase cards and hero controls render as refracting Liquid Glass surfaces gliding over the fixed backdrop.
- Docs: glass mode on Overview leads the showcase with a "Liquid glass" bento card (refraction, edge depth, dispersion, blur, rim light, saturation, Reset). It tunes every glass surface on the page and shares its values with the `glass-01` block. Glass mode and these values are saved in `localStorage` and restored on reload. Overview glass cards use less refraction and dispersion and more blur, so the ASCII backdrop frosts over instead of smearing.
- Docs: inset side panels. The left sidebar and the right "On this page" list float as rounded cards, 12px away from the header and window edges.
- Docs: Overview hero redesign. The hero is left-aligned with a short pitch, and the accent, theme and glass controls sit beside it. The proof bar (with its placeholder metrics) is gone. The showcase cards come straight after the hero, and the big "Write it. See it." card moves below them. The glass wallpaper uses soft rolling dunes instead of angular ridges.
- Docs: new "Effects & Motion" component category (all effects, GlassPanel, AnimatedIcon, Animate, AnimateGroup). Sidebar section headers stay pinned at the top while you scroll through their section.
- **Docs top bar redesigned** in the style of shadcn.io:
  - A dismissible announcement bar sits above the header.
  - The header is frosted glass (translucent plus backdrop blur) with only a bottom hairline.
  - The brand mark is larger and now uses transparent light and dark variants (`assets/brand/eayui-mark-256.png`, `eayui-mark-light-256.png`), so it no longer disappears on the dark bar.
  - The active nav link gets an accent underline.
  - Search is an input-style field ("Search documentation..." with ⌘K).
  - The right side has a GitHub label, the theme toggle and a "Get Started" CTA.
  - Below 900px a hamburger opens a full-width menu.
  - Page bodies size themselves from `DocsApp::chrome_h()` instead of a hard-coded 56px.
- Docs: the mobile layout switch in the docs pages now uses `arena.is_compact()` instead of hand-written 760/800px checks.
- Docs: the page background now has soft accent and info glows instead of a flat canvas fill. The sidebar is semi-transparent so the glow shows through.

### Fixed
- `main` passes `cargo fmt` and `clippy -D warnings` again after the rich-widgets merge.
- `previews/state.rs` is back under the 600 LOC limit.

## [0.17.0] - 2026-12-16

### Added
- **Standalone `eayui-icons` crate:** extracted 1,064+ pure-Rust GPU SDF rounded-line icons across 47 categories into a dedicated `eayui-icons` crate, paired with an upgraded categorized `/icons` docs browser.
- **Two-Tone icons & 2–5 stop GPU Gradients:** added `IconStyle::Duotone` (`Icon::duotone`, `.secondary_color`, `.secondary_opacity`), icon-wide sub-box GPU gradient projection (`.gradient`, `.linear_gradient`), upgraded `eayui_core::Gradient` to 2–5 colour stops (`linear_stops`, `radial_stops`, `conic_stops`) across Linear/Radial/Conic modes, and added an interactive HSV colour picker, 8-way direction compass, and stop editor to `/icons`.
- **`DateRangePicker` & `MarkdownEditor` overhaul:** standalone `DateRangePicker` widget, full inline `Typeset` Markdown rendering (bold, italic, inline code, strikethrough, links, GFM task lists), and built-in text editing engine (`.field_id` + uncontrolled `AUTO_ACTION`) for `MarkdownEditor`.
- **More controlled fields.** `.field_id(id)` now also works on `Combobox` (search query), `TagInput` (draft), `Terminal` (prompt), `PasswordInput`, `PhoneInput`, `CurrencyInput` and `MentionInput`, which now paint the built-in caret and selection. The component's own focus action still runs when the field gains focus. If the app drops focus, for example when a combobox closes after a pick, the field blurs too.
- `EayApp::on_field_focus(field, focused)`, `UiArena::blur_auto_field` and `UiArena::auto_field_home_end`.
- Text fields:
  - Home/End move by visual (wrapped) line.
  - Drag-selecting past the edge of a scrolling field keeps scrolling it.
  - The caret blinks and goes solid again after every move.
- **One editing core for code.** `MarkdownEditor` and `CodeEditor` (new `.field_id(id)`) now share the built-in text engine and one code surface:
  - line numbers and the active-line tint
  - per-token syntax colours drawn on the single bound text node
  - core caret, selection, undo, clipboard, Home/End and autoscroll
- Code editing uses the new `UiArena::set_auto_field_code`: Tab inserts 4 spaces, Shift+Tab outdents and Enter keeps the line's indent.
- In code mode, Tab and Shift+Tab apply to every line of a multi-line selection. In `field_id` mode, `CodeEditor` shows diagnostics as gutter dots and row tints.
- `CommandPalette::field_id`: the search is a built-in field that focuses itself on open. Also `UiArena::focus_auto_field`.
- Escape on a controlled field blurs it and still reaches the app, so the app can close its popup or modal and clean up legacy state.
- `CodeEditorBuffer` still drives `CodeEditor` when no `field_id` is set.
- **`VirtualList`:**
  - Rows sit in fixed slots, so they no longer drift from the window.
  - The window covers both the scroll target and the visual offset, so fast scrolls don't flash blank rows.
  - New options: `.selected(index)`, `.on_row_click_base(base)` (hover feedback, click to select) and `.empty_text(..)`.
  - New `virtual_reveal(..)` keeps a row in view.
- **`SliverAppBar`:**
  - The header now collapses by exactly the scrolled distance while the content scrolls under it. Before, both moved at once and the content appeared to move at double speed.
  - It follows the visual scroll offset, with no extra spring lag.
  - `Floating` hides the toolbar on scroll down and slides it back in on any scroll up.
  - `Stretch` grows the hero on overscroll.
  - The collapsed header gets a soft shadow.
- **`DockPanel`** (moved to its own module):
  - Panes resize by dragging their splitters (column/row resize cursor, accent while dragging), and the sizes persist.
  - Pane and centre content scroll.
  - Panes stay uncontrolled when `on_toggle` is `AUTO_ACTION`.
  - Icon pane toggles and an icon close button.
  - `.status(..)`, `.resizable(..)` and `.id(..)`.
- `UiArena::auto_f32`, `set_auto_f32` and `take_auto_f32`: persisted floats for component state.
- `BoxStyle::text_runs`: per-range glyph colours for a text node, `(end byte, colour)` sorted by end, which drives syntax highlighting.
- `TextEngine::last_glyph_bytes` and `syntax_runs(theme, text, language)`.
- Fully transparent text nodes no longer emit glyphs.

### Changed
- Single-line fields leave ArrowUp/Down to the app (combobox options, terminal history).
- Backspace/Delete in an empty field are passed to the app, so Backspace can remove the last tag.
- Clicking a field that shows formatted text puts the caret at the end.
- Docs: every legacy text input (Field/Label, Combobox, TagInput, Terminal, JSON and Components search, Charts search, date inputs, Spatial authoring inputs) now runs on the built-in engine.
- Docs: the Navbar preview has a sidebar that its hamburger toggles.
- Docs: the Input Group "+" inserts an `@` mention.
- Docs: Code-tab snippets show `.field_id(..)`.

## [0.16.0] - 2026-12-15

### Added
- **Upgraded `JsonViewer`:** zero-config uncontrolled `auto_state` fold/inspect interactivity, line-number gutter, vertical hairline indent guide rails, GPU chevrons, light/dark syntax palette, collapsed inline previews, `all_container_paths()`, `Copy` / `Copy Path` feedback, and search auto-expansion.
- **Full IDE shortcuts for `CodeEditor` & `CodeEditorBuffer`:** selection range + visual line highlighting, `Cmd/Ctrl+A/C/X/V`, multi-level Undo/Redo (`Cmd/Ctrl+Z`, `Cmd/Ctrl+Shift+Z` / `Ctrl+Y`), `Shift+Arrow/Home/End` selection, and `Alt/Ctrl+Left/Right` word navigation.
- **Docs `/blocks` expanded (13 → 18 blocks):** refactored `login-04` and `settings-01` with `PasswordInput`, `PhoneInput`, `QrCode`, and `ColorPicker`; added `ide-01`, `workflow-01`, `studio-01`, `checkout-01`, and `data-ops-01` with full `ui!` and Builder snippets.
- **Docs `/icons` gallery:** new top-nav `Icons` tab showcasing all `IconKind::ALL` GPU SDF icons with live search, `Outline`/`Fill` toggle, size switcher (`16/20/24/32px`), and one-click Rust snippet copy.
- **Animated EAY brand loading splash** in `landing/index.html` with inline SVG hex pulse wave, smooth fade-out, and `prefers-reduced-motion` support.
- **Controlled built-in text fields.** `.field_id(id)` on `TextInput`, `TextArea`, `InputGroupInput`, `InputGroupTextarea` and `InputPrompt` makes the app own the value while the field uses the same editing engine as every other built-in input: caret, selection, newline, undo, clipboard and scrolling. Edits arrive through `EayApp::on_field_change`, and passing a different value (for example clearing it after a send) resets the field. Also exposed as `UiArena::text_field`.
- **Enter follows the field type.** In single-line fields, Enter submits (`EayApp::on_field_submit`) and keeps focus. In multi-line fields, Enter inserts a newline. With `.submit_on_enter(true)`, which `InputPrompt` always uses, Enter submits and Shift+Enter inserts a newline. `InputPrompt` also dispatches `on_send` on Enter.
- **Undo / redo in text fields.** Cmd/Ctrl+Z undoes and Cmd/Ctrl+Shift+Z or Ctrl+Y redoes edits in every uncontrolled text field. A run of typed characters or of deletions undoes as one step, and up to 100 steps are kept per field. App-wired fields get the new `EayApp::on_undo(redo)` hook.
- **More uncontrolled widgets.** These now work without app wiring:
  - `InputGroupInput` and `InputGroupTextarea` (when built without `on_click`)
  - the `InputPrompt` composer line
  - `RadioGroup` and `SegmentedControl` (when every option uses `AUTO_ACTION`)
  - `Rating` (when it has no `on_select_base`)
  - `Select` (when it has no `on_toggle`; picking an option also closes the menu)
- Uncontrolled widgets: built without an action (or with `AUTO_ACTION`), `Switch`, `Checkbox`, `Toggle`, `ToggleGroup`, `Accordion`, `Collapsible`, `Pagination`, `Stepper`, `NumberInput` (+/−), `Slider`, `RangeSlider`, `DropdownMenu`, `SplitButton`, `Menubar`, `MultiSelect`, `Chips`, `TreeView` and `Sidebar` keep their own state in the arena (`UiArena::auto_bool` / `auto_int` / `auto_ratio`, with `auto_toggle_action`, `auto_set_action`, `auto_step_action` and `auto_drag_action`), so they respond without any app wiring. Apps that pass their own actions are unaffected.
- Text selection & caret editing for uncontrolled `TextInput` / `TextArea`: click to place the caret, drag or Shift+click to select, double-click selects a word and triple-click everything, Shift+arrows, Alt/Ctrl word jumps, Cmd line jumps, Home/End, Up/Down, Delete, Cmd+A / C / X / V, and typing replaces the selection. The caret and selection highlight are painted from shaped glyph positions (`TextEngine::caret_stops`, `caret_index_at`, `BoxStyle::text_edit`), so they follow wrapped lines.
- Uncontrolled text fields: `TextInput`, `TextArea`, `PasswordInput`, `PhoneInput`, `CurrencyInput`, `MentionInput` and `InputOtp` built without a click/focus action now work out of the box. The arena keeps their text and focus (`UiArena::auto_field`, `auto_field_action`), and the runner routes clicks, typing, paste, Backspace, Enter and Escape to them before the app sees them. Phone, currency and OTP fields filter to valid characters.
- Icon system: `IconStyle::{Outline, Fill}` (Lucide-style variants), `Icon::filled(kind)`, `IconKind::ALL` / `.slug()`, and a curated ~95-glyph catalog (Home, User, Bell, Heart, Lock, Play, …) still rendered as GPU SDF geometry — not a full Lucide SVG port.
- `UserTile` polish: real chevron (replaces broken `↑↓` text), presence status pill, selection state, elevated bordered surface, larger avatar, and optional `.show_chevron` / `.show_status_label`.
- Drag and drop in the engine: `UiArena::drag` holds a live `DragSession` (source, start and current pointer, source/target bounds, `is_dragging()` past `DRAG_SLOP`), `DivBuilder::drop_target(action)` marks drop areas, `DivBuilder::escape_clip()` lets a subtree paint outside clipped ancestors, and `EayApp::on_drop(drop)` fires on release before `on_drag_end`.
- Reduced motion: `UiArena::reduced_motion` makes tweens, springs, staggers, layout animations and micro-interactions jump to their end value (ambient loops keep running); web runners seed it from `prefers-reduced-motion` (`UiArena::prefers_reduced_motion`), and apps can override it in `view`.
- Scroll reveal: `Animate::on_view(true)` and `AnimateGroup::on_view(true)` hold the entrance until the node scrolls into view, backed by the new `UiArena::in_view(key)` (last frame's tracked bounds vs. viewport and clip).
- Keyframes: `Keyframes` runs opacity / translate / scale / rotate tracks of `(at, value)` stops on one timeline (once or `.repeat(true)`), with `KeyframePreset::{Shake, Heartbeat, Wobble, BounceIn}` and the pure `sample_keyframes` helper; the Motion docs page gains a "Keyframes" section.
- Motion components: `AnimatedNumber` (count-up with prefix/suffix/decimals), `Typewriter` (character reveal that resumes when streamed text grows) and `Marquee` (seamless scrolling strip). All snap or stop under reduced motion; the Motion docs page gains "Scroll Reveal" and "Motion Components" sections.
- Micro-interactions: `DivBuilder::press_scale(s)` and `DivBuilder::hover_lift(px)` ease over `theme.motion.fast_ms`; `Button` (0.97) and `FloatingActionButton` (0.92) press-scale by default.
- Docs Motion page: Micro-interactions and Layout & Reduced Motion sections (shuffle demo, reduce-motion switch that follows the system until toggled).
- Layout (FLIP) animation: `DivBuilder::layout_key(key)` makes a node glide to its new position whenever layout moves it (reorders, insertions, filtering), sprung over `theme.motion.normal_ms`; scrolling alone never triggers it. `UiArena::seed_layout_from` starts a keyed node from any point, and `UiArena::released_drag` exposes the drag released since the last layout.
- Drop settle: `Draggable` slots are layout-keyed (`drag_layout_key(action)`), so on release they glide from the feedback position into the new slot, snap back to the old slot when the drop is rejected or misses, and slide when siblings reorder (`DragPlaceholder::Keep` copy drags skip the glide).
- `Draggable` / `DragTarget` components (Flutter-style): custom `feedback` widget under the pointer, `DragFeedback::{Lift, Tilt, Ghost, Plain}`, `DragPlaceholder::{Ghost, Outline, Hidden, Keep}`, `DragAxis` lock, `DropState::{Idle, Armed, Hover, Reject}` passed to the target builder, `.accepts(pred)`, `DropZoneVariant::{Outline, Fill, Glow, Bare}`, plus `drop_position`, `move_item` and `drop_indicator` for sortable lists.
- `GanttBoard::on_drag_base`: drag a bar to reschedule it or its right edge to resize, snapped to days, with a ghost of the old slot and a day-range badge; decode with `gantt_edit` → `GanttEdit::apply`.
- `FlowEditor` node variants `FlowNodeVariant::{Card, Compact, Stripe, Solid, Outline}` (per node or editor-wide), flexible `FlowEdgeCurve::{Smooth, Soft, Step, Orthogonal, Straight}`, `FlowEdgeAnim::{None, Flow, Dash, Pulse}` (plus per-edge `.curve` / `.anim`), polished elevated cards with kind pills / ports, dashed edges, and direct node dragging via `on_node_drag_base` + `snap_to_grid`, decoded with `flow_node_move`.
- `Pagination` variants via `.variant(PaginationVariant::{Numbered, Ellipsis, Compact, Dots})`, plus `.max_visible(n)` and `.siblings(n)`; `pagination_items(current, total, siblings)` returns the Ellipsis slots (`None` = gap).
- Docs: DataTable "Pagination" section (built-in footer with rows-per-page chips over 23 rows, and an externally sliced table driven by an Ellipsis `Pagination`); one example per Pagination variant.
- Docs: new DragDrop page (kanban board with a blocked-card reject rule, sortable list, palette → canvas where chips become real widgets, feedback/zone variant gallery); draggable Gantt and flow-editor previews; flow-editor variant examples.

### Fixed
- **MarkdownEditor toolbar formats at the caret.** In editors using the built-in editing engine, H2 / B / I / Code / List / Task / Quote / Table now wrap the selection (keeping the inner text selected) or insert at the caret, inside that editor's own field. Each change is undoable. Before, every button appended a snippet to the end of the main demo's text, even from other example editors. New core API: `UiArena::auto_field_wrap_action`.
- **Input & AI prompt text overflow:** added `.min_w(0.0)` and `.clip()` (plus flex-wrapping on multiline text nodes) across `InputPrompt`, `ChatBubble`, `TextInput`, `TextArea`, `InputGroupInput`, `InputGroupTextarea`, `PasswordInput`, `PhoneInput`, and `CurrencyInput` so long unbroken strings never bleed outside borders.
- **Caret after a trailing newline.** After pressing Enter at the end of a text, the caret moves to the new empty line and the text grows by that line. Before, the caret stayed on the previous line or ended up clipped.
- **Docs: Input Group, AI Prompt Input and Home chat fields.** These now use the built-in editing engine through `.field_id`, so caret, newline and selection behave like every other input.
- **Overflowing text fields scroll.** A fixed-height `TextArea` now scrolls when its text overflows (wheel / trackpad). An uncontrolled single-line `TextInput` scrolls sideways instead of clipping. Typing, arrow keys, paste and undo keep the caret in view.
- **Up / Down move by visual line.** In wrapped text, Up / Down move one on-screen line and keep the caret's column, instead of jumping to the start. Cmd+Up / Cmd+Down jump to the start / end of the text.
- **Copy/paste uses the system clipboard everywhere.** On the web, Cmd/Ctrl+V now reads `navigator.clipboard.readText()` (winit blocks the browser `paste` event), so pasting works in every field. Native paste reads the OS clipboard (macOS `pbpaste`, Linux `wl-paste`/`xclip`/`xsel`, Windows PowerShell) instead of only the in-app buffer, and copy/cut now also write to the clipboard on Linux and Windows. If the read fails, paste falls back to the in-app clipboard.
- Space now types into every focused text field: winit reports it as a named key, so the runner forwards it as `" "` text while a field holds text capture.
- Symbols, box drawing and Arabic no longer render as tofu on WASM: the bundled JetBrains Mono subset now covers arrows, `⌘⌥⇧⌫⏎`, box drawing, geometric shapes and dingbats, and Noto Sans Arabic (OFL) is bundled as a fallback.
- `UserTile` keeps its name and subtitle on one line instead of wrapping out of content-sized tiles.

## [0.15.0] - 2026-12-14

### Added
- Theme tokens: `colors.info`, `colors.chart` (5-stop palette used by every chart by default), `shadow.{sm,md,lg}`, `motion.{fast_ms,normal_ms,slow_ms,easing}`, and `font.{ui_family,line_height,heading_weight}`; builder setters, `theme.toml` sections, and `ColorRole::{Info, Chart1..Chart5}`. Component overlays now draw `theme.shadow.*`, titles use `font.heading_weight`, and `BadgeTone::Info` / Info toasts and dialogs use `colors.info`.
- `ColorField` HSV colour picker with `Panel`, `Compact`, `Sliders` and `Popover` variants (SV area, hue/alpha/RGB tracks, HEX/RGB/HSL readout, preset swatches), plus `HsvColor`, `ColorFormat` and the `ColorFieldState` helper.
- `EayApp::on_system_theme(dark)` — fired on window open and on OS/browser colour-scheme change.
- `Animate` / `AnimateGroup` / `AnimatedSwitcher::motion(theme.motion)`.
- Docs Theme Studio: System appearance, custom accent hex, `theme.toml` import, and chips for spacing, type, status colours, shadows, motion, font and chart palette (persisted).

### Changed
- **Breaking:** `ColorTokens` and `EayTheme` gained fields, so code that builds them as struct literals must add them (or start from a preset / the builder). Default pie and donut slices use `theme.colors.chart` instead of the blue palette. `Animate` / `AnimateGroup` / `AnimatedSwitcher` default to the theme's `motion.normal_ms` (300 ms; previously 320 / 280 ms). Slider thumbs use `theme.shadow.sm`; `Terminal` tone colours derive from the theme's status colours (lightened for its dark surface).
- Keyboard a11y: Tab/Shift+Tab focus cycle, Enter/Space activate (Space skipped while text capture), focus ring; `Modal` traps Tab and Esc dismisses.
- `decode_rgba8` + `AvatarImage::from_encoded` / `.texture(ImageId)` for real PNG/JPEG GPU avatars.
- `RangeSlider` dual-thumb min/max control (`on_change_low` / `on_change_high`).
- `draw_list_fingerprint` CPU visual-regression helper for `FrameDrawList`.
- Productivity pack (118 widgets): `RangeSlider`, `NumberInput`/`currency`, `TimePicker`, `Image`, `CircularProgress`, `StatusBar`, `LogViewer`, `DiffViewer`, `SplitButton`, `PropertyInspector`, `CopyButton`, `NotificationCenter`, plus `StatTile::sparkline`.
- Developer contract: pinned `rustfmt.toml` / `clippy.toml`, tighter workspace Clippy lints, and `cargo xtask check` (`--full` adds rustdoc + wasm32).
- Component cookbook (`skills/eayui/references/component-cookbook.md`) and `cargo xtask lint-tokens` for theme-token-first core UI.
- Git hooks: `cargo xtask install-hooks` → `.githooks/pre-commit` runs `cargo xtask pre-commit` (fmt + 600 LOC + tokens).
- Canonical starter: `examples/minimal` (`cargo run -p eayui-minimal`) — AppShell, multi-page form demo, theme toggle.
- Examples suite (`counter`, `styling`, `dashboard`, `financial-dashboard`, `chat`) — `ui!`-first.

## [0.14.0] - 2026-12-13

### Added
- `TextInput`: `.password(bool)` masks glyphs; `.read_only(bool)` shows value without focus/click.
- `BadgeVariant::{Solid, Soft, Outline}` on `Badge` (tone still picks the color role).
- `ProgressBar::indeterminate` slides a short fill segment with `arena.loop_phase`.
- `Select::invalid` (danger border); open menus cap at 240px and scroll.
- Motion system. `eayui-core` adds a `motion` module with `Easing` (7 named curves + CSS `CubicBezier`, `Easing::STANDARD`), `Spring` presets (`DEFAULT`, `GENTLE`, `SNAPPY`, `BOUNCY`, `WOBBLY`), and `Tween`. New `UiArena` methods: `animate_tween` / `animate_tween_from` (CSS-style transitions that retarget from the current value), `animate_spring_with`, `loop_phase`, `stagger_progress`, and `has_active_tweens`. Running tweens redraw at full refresh rate.
- `eayui-components`: `Presence` (spring enter **and** exit, unmounts when hidden), `AnimatedSwitcher` (re-animates when its content key changes), and `AnimateLoop` with `LoopPreset::{Pulse, Spin, Float, Wiggle, Breathe}`. `Animate` and `AnimateGroup` gain `.easing(...)`, plus a new `AnimatePreset::Scale` and `AnimatePreset::ALL`.
- `eayui-docs`: new `/motion` page (navbar + sidebar) with live demos for easing curves, tweens, springs, entrance presets, presence, switcher, and loops.
- Home bento gains a fourth row: Motion Lab, Notifications (animated dismiss + restore), and Pricing (tweened price, `Presence` badge). Existing cards now animate: Controls tabs swap panels and the stiffness slider drives a live spring, surface presets cross-fade, the audio disc spins with an equalizer, orders expand, chat lines slide in, and the chart header, task progress, and proof-bar numbers tween.
- `eayui-components::viz`: 30 new chart builders, all with `.size(w, h)`, `.colors(..)`, `.show_labels(..)` and `ui!` mounting. Cartesian: `ScatterChart`, `ComposedChart`, `HistogramChart`, `EcdfChart`, `WaterfallChart`. Comparison: `LollipopChart`, `DumbbellChart`, `SlopeChart`, `BumpChart`, `DivergingBarChart`, `ErrorBarChart`. Distribution: `BoxPlot`, `ViolinPlot`, `RidgelinePlot`, `BeeswarmChart`. Density: `HeatmapChart`, `HexbinChart`, `DensityChart`, `VectorFieldChart`. Business: `CandlestickChart`, `GanttChart`, `GaugeChart`, `FunnelChart`. Hierarchy: `SunburstChart`, `MarimekkoChart`, `WaffleChart`. Flow: `SankeyChart`, `StreamChart`, `TreeChart`, `NetworkChart`.
- Every `viz` chart now has an entrance animation (wipe, rise, or chart-specific: gauge sweep, sunburst unfold, waffle fill, funnel grow, heatmap fade) and a hover tooltip with a highlight band/ring, via `.id(u64)`, `.animate(bool)`, and `.show_tooltip(bool)` (defaults to `arena.chart_tooltips_enabled`).
- `/charts` opens on a new **Gallery** tab: 43 chart types as preview cards with a category filter, pagination, and a detail view (large chart + builder code).
- Gallery detail pages for Line, Area, Bar, Pie, Ring, Radar, Live line, Gauge, Heatmap, Funnel, Candlestick, and Sankey read as an article: prev/next chart, an on-this-page list that scrolls to each example, a live playground (prop toggles, Replay, legend, click-select), then one section per example with its chart and the matching code, and an API reference table.
- `CalendarHeatmap`: one cell per day, one column per week. The Heatmap article uses it for seven layouts (year, hatched levels, Monday with faded weekends, quarter gaps, linked legend, fixed cell size that pans, loading skeleton). Sideways scroll is a pan because the engine has no horizontal scroll.
- Bar gallery article: Rtl and Sparkline replace the striped/gradient fill examples, so every section is a different layout.
- Line and Area gallery articles drop near-duplicate curve/fill examples; Line adds Wave and Rtl, Area adds overlapping Multiple and Wave.
- Pie, Ring, and Radar gallery articles cull label/marker duplicates; Pie adds a three-slice layout, Ring keeps nested/KPI/interactive, Radar keeps circle/lines/multi.
- Gauge, Funnel, Sankey, and Live line gallery articles drop colour-only examples; Gauge uses empty/full needles, Funnel adds seven stages, Sankey adds a mesh topology, Live adds Wave.

### Fixed
- Pie/Donut `Chart` clicks with `on_select_base` now pick the slice under the pointer by angle; previously the overlapping slice boxes made the last slice win.
- `Separator::horizontal()` no longer grows vertically and turns into a thick block when its column is stretched taller than its content.

### Changed
- `AnimatePreset::Pop` now scales up with `EaseOutBack` overshoot, as its docs always described.
- `UiArena` animation methods moved to `element/arena_motion.rs`; the public API is unchanged.

## [0.13.1] - 2026-12-12

### Added
- `IconKind::Trash` and `IconKind::HardDrive` glyphs.

### Changed
- First crates.io release of `eayui-core`, `eayui-macros` and `eayui-components`: intra-workspace dependencies carry versions, `eayui-docs` and `eayui-showcase` are marked `publish = false`, and each crate ships the workspace README.
- CI fixes (rustfmt, clippy, 600-line guardrail).

## [0.13.0] - 2026-12-12

### Added
- Pro widgets in `eayui-components`, with expanded component docs, examples and previews.

### Changed
- Form fields and tabs components split into modules.
- Faster WASM loading, better error handling and a faster local dev server.
- Native runner caps redraws requested only by `wants_continuous_frame` (spinners, skeleton shimmer) at ~30 fps instead of the display refresh rate, so an idle spinner no longer pins a CPU core. Springs, scroll, and transitions stay vsync-paced; the web build is unchanged.

## [0.12.0] - 2026-12-11

### Added
- `ui!`: `match` blocks and `let` statements in `children: [...]`; `if` / `else` and `match` at the root and in `child:` (one widget per branch); widgets as positional arguments or prop values (`FormField("Email", TextInput(..))`, `header: Button(..)`, `left: [Text(..), Badge(..)]`); `Text(family:, no_wrap)` plus `weight: SemiBold` / `family: Mono` enum shorthands.

### Changed
- `.gitignore` now ignores Claude Code agent worktrees (`.claude/worktrees/`) and `/public/assets/aistudio`.
- All nine `eayui-docs` blocks (dashboard, sidebar, login, chat, settings, kanban, pricing, booking, footer) are now written with `ui!`, with node trees verified identical to the builder versions across every block state.

## [0.11.0] - 2026-12-10

### Added
- **`ui!` declarative widget macro** (new `eayui-macros` crate), re-exported from `eayui-components` behind the default `macros` feature. Supports named props, `child:` / `children: [...]`, `if` / `else` / `for` blocks, raw `NodeId` / builder embedding, and `Column` / `Row` / `Container` / `SizedBox` / `Text` shorthands.
- `UiMount` trait in `eayui-core`, implemented for `NodeId`, `DivBuilder`, and every `eayui-components` builder (except `AvatarDetailPopup`).
- Interactive chart hover tooltips (`chart/hover.rs`), backed by the new `PointerTracker` and `DivBuilder::track_bounds`.
- Rich `ContextMenu` (`ContextMenuItem`, `ContextMenuEntry`, side / align / RTL) with right-click dispatch via `DivBuilder::on_context_menu`.
- `Field`, `FieldLabel`, `FieldDescription`, and `FieldError` form building blocks, plus `LabelDirection`.
- RTL direction support for `Switch`, `Checkbox`, and `Combobox` (`SwitchDirection`, `CheckboxDirection`, `ComboboxDirection`), plus a reworked `Combobox` popup.
- Theme base colour families and modes (`BaseColor`, `ThemeMode`), and a Theme Studio / tokens reference page in `eayui-docs`.
- `text_no_wrap` and `DivBuilder::wrap()` (flex-wrap) layout helpers. Chips, badges, buttons, and breadcrumbs no longer wrap their labels.
- New `eayui-docs` blocks: dashboard, sidebar, workspace kanban, commerce/booking/pricing, footer, login, and settings.
- Release automation workflow (`.github/workflows/release.yml`), `LICENSE`, `CHANGELOG.md`, `CONTRIBUTING.md`, and `CLAUDE.md`.
- Workspace package metadata in `Cargo.toml` (`repository`, `homepage`, `keywords`, `categories`).

### Fixed
- Native desktop colours were washed out compared to the web build: the surface now prefers a non-sRGB format so sRGB theme colours are not encoded twice.
- Restored green CI (`fmt`, `clippy::type_complexity`, broken `ContextMenu` intra-doc link) and split oversized `eayui-docs` files to keep every `.rs` file `<= 600` LOC.

## [0.10.0] - 2026-12-10

### Added
- Reached **83 Pure Rust GPU components** and **28 geometric GPU `Icon` glyphs** (added `Calendar` and `Clock`).
- Expanded `Button` (`ButtonGroup`, `button_link`, `button_variants`, RTL) and modularized button styles.
- Enhanced `DataTable` (drag-and-drop row/column reordering, sticky headers, column visibility, natural sorting, RTL), `Calendar`/`DatePicker` (Gregorian & Persian calendars, natural-language date parsing, presets, time picker), `Skeleton` shapes, `Avatar`, `Tooltip`, `Carousel`, `Drawer`, `ModalDialog`, and `Resizable`.
- Modularized crate layout with Rust file-length guardrail (`<= 600` LOC per `.rs` file via `npm run lint`).
- Updated architecture, GPU pipeline, design system, component catalog, roadmap docs, and `README.md`.

### Fixed
- Resolved native target `GpuContext::scale_factor` visibility and unused import warnings in `eayui-core`.
- Fixed missing closing brace in `eayui-showcase`, test imports across modularized crates, `clippy -D warnings` lints, and `rustdoc -D warnings` broken intra-doc links.

## [0.9.0] - 2026-12-06

### Added
- Hierarchical GPU opacity and translate inheritance in `eayui-core`.
- `Animate` and `AnimateGroup` motion components (72 components total).

### Fixed
- Rust clippy CI compatibility fixes.

## [0.8.0] - 2026-12-06

### Added
- Reached 70 Pure Rust GPU components: `Toggle`, `Drawer`, `Sonner`, `Table`, AI Chat Suite (`ChatBubble`, `ChatMessage`, `ChatMarker`, `InputPrompt`, `Attachment`), action primitives (`Chips`, `Dropzone`, `MultiSelect`, `Status`, `Toolbar`), and `chat-01` / `footer-01` blocks.

## [0.7.0] - 2026-12-06

### Added
- Expanded `Button` variants, icon slots, and loading states.
- Added `Spinner`, `Empty`, `ToggleGroup`, `InputGroup`, `Kbd`, and scrollable documentation examples.

## [0.6.0] - 2026-12-06

### Added
- `TextEngine` shaping cache in `eayui-core`.
- 5-mode WGSL SDF shader powering `Chart` patterns, `Pie`, `Donut`, `Area`/wave fills, `Radar`, `Radial`, and spawn animations.
- Live Theme Customizer in `eayui-docs`.

## [0.5.0] - 2026-12-06

### Added
- `AppShell`, `Navbar`, `UserTile`, `LayoutGrid`, collapsible nested `Sidebar`, and upgraded `DataTable` & `Chart`.

## [0.4.0] - 2026-12-06

### Added
- `Blocks` and `Charts` pages in `eayui-docs` and GitHub Pages WASM deployment workflow.

## [0.3.0] - 2026-12-06

### Added
- Soft SDF drop-shadows, real frame-`dt` spring physics, geometric GPU `Icon`, line charts, clipboard copy, and modularized components.

## [0.2.0] - 2026-12-06

### Added
- Achieved initial shadcn/ui parity with 49 Pure Rust GPU components.

## [0.1.0] - 2026-12-06

### Added
- Initial `eayui` Cargo workspace (`eayui-core`, `eayui-components`, `eayui-docs`, `eayui-showcase`), flat `UiArena`, `taffy` Flexbox solver, WGSL SDF renderer, and first 15 components.

[Unreleased]: https://github.com/Eay-Core/eayui/compare/v0.30.0...HEAD
[0.30.0]: https://github.com/Eay-Core/eayui/compare/v0.29.0...v0.30.0
[0.29.0]: https://github.com/Eay-Core/eayui/compare/v0.28.0...v0.29.0
[0.28.0]: https://github.com/Eay-Core/eayui/compare/v0.27.0...v0.28.0
[0.27.0]: https://github.com/Eay-Core/eayui/compare/v0.26.0...v0.27.0
[0.26.0]: https://github.com/Eay-Core/eayui/compare/v0.25.0...v0.26.0
[0.25.0]: https://github.com/Eay-Core/eayui/compare/v0.24.0...v0.25.0
[0.24.0]: https://github.com/Eay-Core/eayui/compare/v0.23.0...v0.24.0
[0.23.0]: https://github.com/Eay-Core/eayui/compare/v0.22.0...v0.23.0
[0.22.0]: https://github.com/Eay-Core/eayui/compare/v0.21.0...v0.22.0
[0.21.0]: https://github.com/Eay-Core/eayui/compare/v0.20.0...v0.21.0
[0.20.0]: https://github.com/Eay-Core/eayui/compare/v0.19.0...v0.20.0
[0.19.0]: https://github.com/Eay-Core/eayui/compare/v0.18.0...v0.19.0
[0.18.0]: https://github.com/Eay-Core/eayui/compare/v0.17.0...v0.18.0
[0.17.0]: https://github.com/Eay-Core/eayui/compare/v0.16.0...v0.17.0
[0.16.0]: https://github.com/Eay-Core/eayui/compare/v0.15.0...v0.16.0
[0.15.0]: https://github.com/Eay-Core/eayui/compare/v0.14.0...v0.15.0
[0.14.0]: https://github.com/Eay-Core/eayui/compare/v0.13.1...v0.14.0
[0.13.1]: https://github.com/Eay-Core/eayui/compare/v0.13.0...v0.13.1
[0.13.0]: https://github.com/Eay-Core/eayui/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/Eay-Core/eayui/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/Eay-Core/eayui/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/Eay-Core/eayui/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/Eay-Core/eayui/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/Eay-Core/eayui/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/Eay-Core/eayui/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/Eay-Core/eayui/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/Eay-Core/eayui/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/Eay-Core/eayui/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/Eay-Core/eayui/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/Eay-Core/eayui/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/Eay-Core/eayui/releases/tag/v0.1.0
