# `eayui-components` Catalog Reference (<!-- gen:components -->188<!-- /gen:components --> Documented Components & 20 Flagship Blocks)

All components live in `eayui_components` (most re-exported at the crate root) and follow the Builder + `*Style` pattern or declarative `ui!(arena, theme => ...)`.

## Icons
- **GPU SDF rounded-line icons (<!-- gen:icons -->1,064<!-- /gen:icons -->):** `Icon::new(IconKind::…)` / `Icon::filled(…)` / `Icon::duotone(…)` with `.size`, `.color`, `.secondary_color(Rgba)`, `.secondary_opacity(f32)`, `.gradient(Gradient)` / `.linear_gradient(angle, start, end)`, `.style(IconStyle::{Outline, Fill, Duotone})`, and optional `.stroke_width(f32)`. Rendered via anti-aliased `GpuShape::Line` rounded-cap segments, `GpuShape::Arc` rounded-cap arcs, Bézier curves, `GpuShape::Triangle`, `GpuShape::RoundedStroke`, and soft rounded SDF boxes across <!-- gen:icon_categories -->47<!-- /gen:icon_categories --> `IconCategory` groups (browse interactively with live Two-Tone & Gradient presets at `/icons`).

## AI Patterns
- **Agent traces:** `ChainOfThought` (summary + spring `collapsible_box`, vertical rail, `.step(ChainStep)`; step `.open` / `.content` / `.badge` / `.status(ChainStepStatus)`)

## Form Controls (35)
- **Buttons & Toggles:** `Button`, `ButtonGroup`, `Toggle`, `ToggleGroup`, `Switch` (`.glass(true)`: the knob becomes a glass lens while held), `Checkbox`, `RadioGroup`, `SegmentedControl` (`.glass(true)`: frosted strip with a clear glass thumb, for controls floating over content)
- **Text & Inputs:** `TextInput` (`.password(bool)`, `.read_only(bool)`), `TextArea`, `InputGroup` (`InputGroupInput`, `InputGroupAddon`, `InputGroupText`, `InputGroupButton`), `InputOtp`, `InputPrompt`, `TagInput`, `MarkdownEditor`, `Label`, `Field` (`FieldSet`, `FieldGroup`, `FieldLabel`, `FieldDescription`, `FieldError`), `FormField`
- **Pickers & Selection:** `Select` (`.invalid(bool)`; open menu max-height 240px + scroll), `Combobox`, `MultiSelect`, `Chips`, `Slider` (`.glass(true)`: the thumb becomes a glass lens while dragged), `RangeSlider`, `Stepper`, `NumberInput` (`::currency`, `format_number` / `parse_number`), `TimePicker` (both also `.disabled` / `.invalid` / `.hint`), `Rating`, `ColorPicker` (swatches), `ColorField` (HSV picker — `ColorFieldVariant::{Panel, Compact, Sliders, Popover}`, hue/alpha tracks, HEX/RGB/HSL readout via `ColorFormat`; reserves `base..base+COLOR_FIELD_ACTIONS`, drive it with `ColorFieldState::handle_drag` / `handle_click`), `Calendar`, `DatePicker`, `DateRangePicker`
- **Actions:** `SplitButton`, `CopyButton`
- **Uploads & Flows:** `Dropzone`, `Questionnaire`
- **Drag files out of the window:** `arena.drag_out(node, Msg::Dragged(id), DragOut::files(paths))` on any built node, and `EayApp::on_drag_out` for the result. Mouse only on macOS, Windows and Linux, so also offer a copy button with `AppHandle::write_clipboard(ClipboardData::Files(paths), ..)`.
- **Rich Controls (`rich_widgets`):** `TransferList` (`TransferItem`, dual-pane shuttle with batch move & select-all), `FilterBar` (`FilterChip`, `FilterPreset`, faceted query pills + result count), `RotaryKnob` (`RotaryKnobSize`, `RotaryKnobTone`, `rotary_value_from_drag`, 270° GPU SDF arc dial), `ShortcutInput` (`format_shortcut_keys`, live keycap hotkey recorder + conflict alerts)
- **3D hardware (`hardware`):** `HardwareKnob::new(value)` (`KnobKind::{Machined, Soft, Skirted, Pointer, Halo, Jog}`, `KnobScale::{Ticks, Lamps, None}`, `.steps(n)` clicks, `.marks([..])`, `.sweep(deg)`, `.endless(true)`, `.slide(true)`, `.height(..)`; `.on_drag(msg)` gets the position `0..=1` as `ratio_x`), `HardwareSwitch::new(label, on)` (`SwitchKind::{Rocker, Lever, Push, Slide, Wall, Breaker}`, `.marks(on, off)`, `.stiffness(0..=1)`, `.lamp(bool)`, `.on_click(msg)`). Both take `.finish(DeviceFinish)`, `.tilt(DeviceTilt)`, `.size(px)` and `.style(HardwareStyle { body, glow, mark, text })`. In the same style: `HardwareFader::new(value)` (`.range`, `.length(px)`, `.steps(n)`, `.marks([..])` from the bottom up, `.on_drag(msg)` gets `ratio_x`), `Keycap::new(label)` (`.width(keys)`, `.second("!")`, `.icon(kind)`, `.lit(true)`, `.down(bool)`, `.on_press(msg)`), `VuMeter::new(level)` with the level of this frame (`VuKind::{Needle, Ladder}`, `.peak(0.78)`, `.marks([..])`), `CassetteTape::new(playing)` (`CassetteKind::{Classic, Clear}`, `.progress(0..1)`, `.title`, `.on_toggle(msg)`, `CassetteStyle`), `FlipBoard::new(text)` whose changed letters fall over (`.places(n)`, `.flip_ms(ms)`, `FlipBoardStyle`), `BankCard::new(last_four, holder)` (`.bank`, `.expires`, `.code`, `.flipped(bool)`, `.on_flip(msg)`, `BankCardStyle { from, to, ink }`)
- **Authoring inputs (`authoring_inputs`; all take `.disabled(bool)`, `.invalid(bool)`, `.hint(text)`):** `PasswordInput` (`analyze_password`, `generate_strong_password`, `.revealed` / `.show_rules` / `.on_generate`), `PhoneInput` (`PHONE_COUNTRIES`, `format_phone_digits`, `is_valid_phone`), `CurrencyInput` (`CURRENCIES`, `format_currency_amount`), `MentionInput` (`MentionCandidate::user` / `::channel`, `active_mention_query`, `extract_mentions`), `EmojiPicker` (`EMOJI_CATALOG`, `filter_emoji_catalog`, `EmojiCategory`, `EmojiTone`), `RichTextEditor` (`RichBlock::new(RichBlockKind, text)`, slash menu, checklists)

## Data Display (25)
- **Surfaces & Metrics:** `Card` (`CardHeader`, `CardContent`, `CardFooter`, `CardAction`), `StatTile` (`.sparkline([...])`), `Badge` (`BadgeVariant::{Solid, Soft, Outline}`), `Avatar` (`AvatarGroup`, `AvatarBadge`, `AvatarImage::from_encoded`), `Image`, `UserTile` (`.status` / `.show_status_label` / `.selected` / `.show_chevron` / `.bordered` / `.compact`), `Item` (`ItemMedia`, `ItemContent`, `ItemTitle`, `ItemDescription`, `ItemActions`)
- **Tables & Lists:** `DataTable`, `Table`, `Timeline`, `Empty`, `Skeleton`, `DescriptionList` (read-only label/value pairs, 1–4 columns, one column when compact, `labels_beside`, `span`, `placeholder`)
- **Effects (`effects`):** `GlowCard::new(key, child)` (pointer-following radial glow, `.color` / `.size`), `BorderBeam::new(child)` (orbiting conic beam border, `.width` / `.period_secs` / `.colors(tail, head)`; static under `arena.reduced_motion`), `Countdown::new(key, remaining_secs)` (rolling day/hour/min/sec tiles, `.show_days` / `.labels` / `.size`; `split_duration`), `IconDock::new(key, [DockItem::new(icon, label, action).active(bool).color(rgba).badge(n).divider()])` (magnifying launcher, `.sizes(base, max)`, `.glass(LiquidGlass)`), `OrbitingCircles::new(center).orbit(radius, period_secs, items)` (`.item_size` / `.show_paths`), `PulseRings::new(core)` (`.size` / `.rings` / `.period_secs` / `.color`), `WordRotate::new(key, words)` (`.interval_secs` / `.size` / `.color`), `GlassPanel::new(child)` (liquid glass, `.material(LiquidGlass::{REGULAR, CLEAR, THICK, LENS})` / `.radius` / `.padding` / `.dark`; any div: `.liquid_glass(LiquidGlass::CLEAR)`, needs a busy backdrop and an empty `bg`), `AnimatedIcon::new(IconKind)` / `::from_icon(icon, size)` (`.motion(IconMotion::{Spin, Pulse, Bounce, Wiggle, Beat, Fade})` / `.period` / `.size`; `.on_hover(key)` animates only while hovered); `PatternBackground::new(w, h)` (`.kind(PatternKind::{Dots, Grid, Plus})` / `.gap` / `.size` / `.fade` / `.focus` / `.offset` for parallax / `.interactive(key)` pointer lens); ambient effects freeze under `arena.reduced_motion`
- **Motion-first effects (`effects`):** `TextReveal::new(key, text)` (staggered headline, `.by(RevealUnit::{Word, Char})` / `.preset` / `.easing` / `.stagger_ms` / `.duration_ms` / `.delay_ms` / `.size` / `.color` / `.weight` / `.centered` / `.on_view`; new key replays), `RollingNumber::new(key, value)` (odometer, only changed digits roll, up when rising and down when falling; `.decimals` / `.grouping` / `.prefix` / `.suffix` / `.size` / `.color` / `.weight` / `.spring` / `.roll_in` / `.digit_width` for fonts wider than Geist), `LoadingDots::new()` (`.motion(DotsMotion::{Bounce, Pulse, Fade})` / `.count` / `.size` / `.gap` / `.color` / `.period_secs` / `.paused`), `Swap::new(key, active, on, off)` (`.motion(SwapMotion::{Rotate, Fade, Scale, Slide})` / `.spring` / `.distance`; put `on_click` on the parent), `Magnetic::new(key, child)` (`.strength` / `.max_offset` / `.spring`; pad the child to widen the pull area), `Confetti::new(key, burst, child)` (fires when `burst` changes; `.count` / `.power` / `.gravity` / `.duration_ms` / `.particle_size` / `.colors`). `Swap` and `Magnetic` build with `.build(arena)`; all six hold still or skip under `arena.reduced_motion` except `LoadingDots`, which behaves like `Spinner`
- **Kinetic components (`effects`):** `KineticText::new(text)` (looping per-letter motion, `.motion(KineticMotion::{Wave, Bounce, Swing, Pulse, Shake})` / `.amplitude` / `.period_secs` / `.lag` / `.highlight` / `.paused` / `.centered`), `ScrambleText::new(key, text)` (decodes from random characters on mount and on text change; `.order(ScrambleOrder::{Forward, Backward, Center, Random})` / `.glyphs` / `.duration_ms` / `.delay_ms` / `.replay(counter)` / `.on_hover` / `.mono` / `.noise`), `SpinText::new(text)` (rotating ring of text, `.child` / `.diameter` / `.period_secs` / `.repeat` / `.arc` / `.reverse` / `.paused`), `SwipeDeck::new(key).children(cards)` (drag the top card off; cycles by itself, or `.index(i).on_left(msg).on_right(msg)`; `.size(w, h)` / `.threshold` / `.tilt` / `.depth` / `.labels(l, r)` / `.controls` / `.spring`). The three text components also take `.size` / `.color` / `.weight`, and all four take `.style(..)` and respect `arena.reduced_motion`
- **Charts & Visuals:** `Chart` (Area, Bar, GroupedBar, StackedBar, Line, Pie, Donut, Radar, Radial), `Sparkline` (`SparklineVariant::{Area, Line, Bars}`, `SparklineTone`, `sparkline_delta`, compact inline KPI trend sparkline), `TreemapCanvas` (squarified layout, `.pattern(TreemapPattern::{Hatched, CrossHatch, Dots, Auto, Solid})`, `.animate(bool)`, `.anim_id(u64)`), `Carousel`, `KanbanBoard` (`KanbanCard::new(..).id(u64)`; cards glide between columns)
- **Viz charts (`eayui_components::viz`):** `ScatterChart`, `ComposedChart`, `HistogramChart`, `EcdfChart`, `WaterfallChart`, `LollipopChart`, `DumbbellChart`, `SlopeChart`, `BumpChart`, `DivergingBarChart`, `ErrorBarChart`, `BoxPlot`, `ViolinPlot`, `RidgelinePlot`, `BeeswarmChart`, `HeatmapChart`, `CalendarHeatmap`, `HexbinChart`, `DensityChart`, `VectorFieldChart`, `CandlestickChart`, `GanttChart`, `GaugeChart`, `FunnelChart`, `SunburstChart`, `MarimekkoChart`, `WaffleChart`, `SankeyChart`, `StreamChart`, `TreeChart`, `NetworkChart`. All follow `X::new(data).size(w, h).colors(..).show_labels(bool).build(arena, theme)`, plus `.id(u64)` (stable entrance key; change it to replay), `.animate(bool)`, and `.show_tooltip(bool)`; live examples in `/charts` → Gallery.
- **Attachments (`ui!`-mountable):** `Attachment::new(name)` (`.meta` / `.description` / `.state(AttachmentState)` / `.size(AttachmentSize)` / `.orientation(AttachmentOrientation)` / `.icon` / `.image_id` / `.on_remove` / `.trigger`), or `Attachment::compose()` + parts `AttachmentMedia::{icon, image, image_id}`, `AttachmentContent`, `AttachmentTitle`, `AttachmentDescription`, `AttachmentActions` / `AttachmentAction::{new, icon}`; horizontal scroller `AttachmentGroup::new(items).on_scroll(prev, next)`
- **Images:** `Image::{new(ImageId), asset, memory, file, network, cached_network, empty}` (`.fit`, `.shape(ImageShape)`, `.aspect_ratio`, `.phase(ImagePhase)` for loading/error fallbacks, `.caption`, `.cache_key` / `.cache_policy(ImageCachePolicy)`), `ImageSource`, `ImageCache::new(max_entries, max_bytes)` (LRU `put_rgba` / `put_encoded` / `evict` / `stats`), `image_id_for_key` / `image_id_for_bytes`; full-screen `ImageLightbox::new(open, image, on_close)` (`.on_navigate`, `.on_zoom_controls`, `clamp_zoom`; Builder-only: `build` returns `Option<NodeId>`)
- **Media & file preview (`media_preview`):** `AudioPlayer::new(title, duration_secs)` (`.peaks` waveform), `VinylRecord::new(playing)` (`VinylKind::{Classic, Picture, Clear, Splatter, CompactDisc}`, `.deck(true)` or `.sleeve(node)`, `.progress(0..1)`, `.cover(node)`, `.on_toggle` for a tap, `.on_drag` for a hand that turns it), `LyricsView::new([(second, words)], at)` (`.motion(LyricsMotion::{Fill, Sweep, Ball, Wave, Pop, Type, Line})`, `.on_line(|k| ..)`; the app owns the clock), `VideoPlayer::new(title, duration_secs)` (`.chapters([VideoChapter])`, `.buffered_secs`), `ImageCompare::new(before, after)` (`.split(f32)`), `ImageCropper` (`compute_crop_rect`, `CropAspect`), `FilePreview::new(filename)` (`detect_file_preview_kind`), `DocumentViewer::new(filename, [DocumentPage])`, `CsvViewer::new(raw)` (`parse_csv`; `.scroll_y(id)` shows all rows instead of truncating at `max_rows`), `JsonViewer::new(raw)` (`parse_json`, `.collapsed_paths`, `.scroll_y(id)`), `QrCode::new(value)` (`encode_qr`), `Terminal::new(title, [TerminalLine::{out, command, toned}])` (`.scroll_y(id)` for full history); `format_media_time`
- **Drag & drop (`drag_drop`):** `Draggable::new(msg, |arena, theme| child)` (`.feedback(build)` for a different widget under the pointer, `.feedback_variant(DragFeedback::{Lift, Tilt, Ghost, Plain})`, `.placeholder(DragPlaceholder::{Ghost, Outline, Hidden, Keep})`, `.axis(DragAxis)`), `DragTarget::new(action, |arena, theme, DropState| child)` (`.accepts(pred)`, `.variant(DropZoneVariant::{Outline, Fill, Glow, Bare})`, `.grow()`), helpers `drop_position`, `move_item`, `drop_indicator`. Handle drops in `EayApp::on_drop(&mut self, drop: DragSession)` (`source`, `target`, `start`/`pos`, bounds, `is_dragging()`); the press starts the drag, so children of a `Draggable` don't get clicks.
- **Spatial & canvas tools (`spatial_tools`):** `FlowEditor::new(&nodes, &edges)` (`FlowNode` + `FlowNodeVariant::{Card, Compact, Stripe, Solid, Outline}`, `FlowEdge::{dashed, curve, anim}`, `.edge_curve(FlowEdgeCurve::{Smooth, Soft, Step, Orthogonal, Straight})`, `.edge_anim(FlowEdgeAnim::{None, Flow, Dash, Pulse})`, `.on_node_drag(Msg::Node)` + `.snap_to_grid` decoded by `flow_node_move`, `hit_test_flow_node`, `.on_canvas_drag`), `GanttBoard::new(title, &tasks)` (`GanttTask`, `GanttZoom`, `.scroll_x_id`, `.on_drag(Msg::Bar)` → drag bars to move / right edge to resize, decode with `gantt_edit` → `GanttEdit::apply`), `Spreadsheet::new(&rows)` (`evaluate_formula`, `parse_cell_ref`, `col_index_to_label`), `SignaturePad::new(&strokes)` (`.on_draw_drag`, `sample_signature_strokes`)
- **Progress, Code & Prose:** `ProgressBar` (`.indeterminate(bool)` via `loop_phase`; `.animated(key)` eases the fill to each new value), `CircularProgress`, `Meter`, `BarList` (ranked rows with share bars; `.percent`, `.total`, `.placement(BarPlacement)`, `.on_select`, `BarList::lazy` + `.max_height` for very long lists), `CodeBlock` (`.language`, `.highlight`, token colours via `highlight_code`), `CodeEditor::new(source)` (`.filename` / `.language` / `.tabs([CodeEditorTab])` / `.diagnostics([CodeDiagnostic::{error, warning}])`; text editing state in `CodeEditorBuffer`; Builder-only), `LogViewer`, `DiffViewer` (`line_diff`), `Kbd`, `ChatBubble` / `ChatMessage`, `Typeset` (Markdown prose; fenced code uses `CodeBlock`)

## Layout & Views (20)
- **Core Layout & Decoration:** `BoxDecoration` (`DecorateNode`, `DecoratedBox`), `Separator`, `AspectRatio`, `Stack`, `Positioned`, `Wrap`, `LayoutGrid` (`.breakpoints(Responsive)`), `BentoGrid` + `BentoItem` (`.span` / `.height`, columns per breakpoint), `AppShell` (`.compact_drawer(open, on_dismiss)`: sidebar becomes a drawer below 768px), `DockPanel` (`DockPane::new(title, open, size, body, on_toggle)`, `.tabs(&[(label, body)])` + optional `.active_tab(i, Msg::DockTab)` for tabbed panes; side panes become drawers below 768px), `Resizable`, `PropertyInspector`
- **Scroll & Virtualized Views:** `ScrollArea`, `VirtualList`, `ListView`, `GridView`, `MasonryGrid`, `PageView`, `ReorderableListView`, `SliverAppBar`, `Dismissible`, `RefreshIndicator`

## Navigation (20)
- **App Chrome:** `Navbar`, `Sidebar`, `Toolbar`, `StatusBar`, `Menubar`, `NavigationMenu` (`.open_on(NavMenuOpen::Hover)` + `NavigationMenu::hovered(arena, anim_id, count)` to resolve the open index before building the panel), `NavLinks::new(id, [NavLink::new(label).icon(..).count(n).on_click(..)])` (`.indicator(NavIndicator::{Underline, Highlight, Pill, Tab})` — Underline/Highlight glide to the hovered link, Pill/Tab mark the active one; `.icons_only(bool)`; uncontrolled when links have no `on_click`), `NavigationRail`, `BottomNavigationBar`, `FloatingTabBar` (takes `BottomNavItem`s; the selection can be dragged; `.glass(true)`), `FloatingActionButton` (`.glass(true)`: Speed Dial actions split off like drops)
- **In-Page Navigation:** `Tabs`, `InteractiveTabs`, `Breadcrumb`, `Pagination` (`.variant(PaginationVariant::{Numbered, Ellipsis, Compact, Dots})`, `.max_visible`, `.siblings`; pair with `DataTable::pagination` for client-side paging or slice rows yourself for server-side), `Steps`, `TreeView`, `Accordion`, `Collapsible`, `ExpansionTile`
- **Launchers:** `IconDock` (`DockItem`, macOS-style magnifying dock)
- **Motion Helpers:** `Animate`, `AnimateGroup` (`.on_view` scroll reveal), `AnimatedNumber`, `Typewriter`, `Marquee`, `Keyframes`, `WordRotate`

## Overlays & Feedback (18)
- **Dialogs & Drawers:** `Modal`, `ModalDialog`, `AlertDialog`, `Drawer`, `SplitDrawer`, `Sheet`, `CommandPalette`
- **Menus & Popovers:** `DropdownMenu`, `ContextMenu`, `Popover`, `HoverCard`, `Tooltip`, `Island::new(pill, panel)` (pill that grows into a panel; `.open`, `.width`, `.max_height`, `.anchor(IslandAnchor)`, `.on_toggle`; put it in an absolute container when it should not push content)
- **Status & Notifications:** `AlertBanner`, `Toast`, `ToastManager` (queue, six positions, timeouts that pause on hover and focus, `update` for loading→success, render above dialogs), `Sonner`, `NotificationCenter`, `Spinner`, `Status`, `SpotlightTour` (`TourStep`, multi-step onboarding coachmark card with progress bar & completion state), `PulseRings` (live / recording beacon)

### Builder-only components & indexed actions
Only `ImageLightbox` and `AvatarDetailPopup` (their `build` returns `Option<NodeId>`) and closure-based helpers like `Presence` lack `UiMount`; call `.build(..)` and pass the `NodeId` into `children: [...]`.
Authoring inputs, media preview and spatial tools are mostly **controlled**: the app owns all state (value, focus, selection, zoom) and passes it in every frame. Indexed controls take a message constructor that receives the item index, so no id range is reserved by hand. The app matches on its own `Msg` in `update`:

```rust
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Msg { EmojiPick(usize) }
impl Message for Msg {}

let picker = EmojiPicker::new(&self.query).on_pick(Msg::EmojiPick).build(arena, theme);
// update: Msg::EmojiPick(i) => self.picked = EMOJI_CATALOG[i],
```

---

## Common Component Recipes

### Card + Action Badge + Footer
```rust
ui!(arena, theme =>
    Card(
        "GPU Pipeline",
        subtitle: "WebGPU + WebGL2 fallback",
        action: Badge("120 FPS", tone: BadgeTone::Success),
        children: [Text("Instanced SDF rendering active.")],
        footer: Button("Details", variant: ButtonVariant::Outline, size: ControlSize::Sm, on_click: ACT_DETAILS),
    )
)
```

### AppShell + Sidebar + Navbar
```rust
ui!(arena, theme =>
    AppShell(
        Sidebar(groups, collapsed: is_collapsed, header: workspace_tile, footer: user_tile),
        Navbar(on_toggle_sidebar: ACT_TOGGLE, left: [Text("Dashboard", weight: SemiBold)], right: [cta]),
        content_node,
    )
)
```

### Animated Modal / Drawer (Builder API)
```rust
if let Some(modal) = Modal::new("Delete Project", ACT_CLOSE)
    .description("This action cannot be undone.")
    .footer_actions([cancel_btn, delete_btn])
    .build_animated(arena, theme, self.modal_open, ANIM_MODAL_ID)
{
    layers.push(modal);
}
```

### 20 Ready-Made Composable Blocks (`eayui-docs` `/blocks`)
`dashboard-01`, `glass-01` (full liquid-glass desktop), `sidebar-07`, `login-04`, `chat-01`, `settings-01`, `kanban-01`, `dock-01` (responsive IDE dock with tabbed bottom pane), `ide-01`, `workflow-01`, `studio-01`, `checkout-01`, `data-ops-01`, `pricing-01`, `booking-01`, `footer-01`, `media-feed-01`, `inbox-01`, `onboarding-01`, `priority-01` — each available in both `ui!` Macro and Builder syntax. The `Navbar` category adds 47 bar variants (`navbar-*`: link highlights, glass/sticky surfaces, priority-plus, two-row, mobile drawers, mega menus, toolbars) built only from `div()` + auto-state (`arena.auto_int` / `auto_set_action`). Hero, Footer, CTA, Pricing and Banner add 46 more section blocks (`hero-*`, `footer-*`, `cta-*`, `pricing-*`, `banner-*`) in the same style. The Desktop / Tablet / Mobile switch renders through `arena.with_viewport_width`, so component breakpoints react too.
