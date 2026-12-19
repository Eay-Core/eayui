# `eayui` — Component Catalog (169 Documented Components)

This table mirrors the docs portal catalog in `crates/eayui-docs/src/catalog/` (`COMPONENTS`, asserted at 169 entries), grouped by the same six categories as the `/components` sidebar. When a component page is added there, add its row here.

All components in `eayui-components` follow the **Builder + `*Style` override** pattern: construct with `Component::new(...)`, configure variants, sizes, states, and style overrides, then emit into the arena with `.build(arena, theme) -> NodeId`. Almost all of them also implement `UiMount`, so they mount directly inside `ui!(arena, theme => ...)`.

Related references:

- Usage notes, builder method highlights, and recipes: [`skills/eayui/references/components.md`](../skills/eayui/references/components.md)
- Icons: `eayui-icons` ships 1,064 rounded-line GPU SDF icons across 47 categories (`Icon::new(IconKind::…)`); browse them at `/icons` in the docs portal.
- Charts beyond `Chart` and `Sparkline`: the `eayui_components::viz` module (scatter, histogram, heatmap, sankey, candlestick, and more) is documented in the `/charts` gallery, not as individual catalog entries.
- Blocks: full-screen templates across 30 categories live in the `/blocks` explorer of `eayui-docs`.

| Category | Components |
| :--- | ---: |
| Form Controls | 48 |
| Layout & Views | 21 |
| Navigation | 19 |
| Overlays & Feedback | 20 |
| Data & Display | 41 |
| Effects & Motion | 20 |
| **Total** | **169** |

---

## Form Controls (48)

| Component | Description |
| :--- | :--- |
| `Button` | Displays a button or a component that looks like a button with 6 variants, 8 sizes, icons, spinner, RTL mirroring, and semantic link styling. |
| `ButtonGroup` | A container that groups related buttons, inputs, separators, and text addons together with consistent styling. |
| `Calendar` | A calendar component supporting single dates, ranges, Month/Year dropdowns, Persian/Jalali mode, booked dates, custom cell sizes, week numbers, timezones, and RTL. |
| `Checkbox` | A control that allows the user to toggle between checked, unchecked, and indeterminate states with smooth GPU spring animations, descriptions, invalid state, card mode, and RTL. |
| `Chips` | Row of selectable and removable filter tag pills. |
| `CodeEditor` | Interactive GPU code editor with file tabs, live syntax highlighting, inline blinking caret, auto-indent, diagnostics, and IDE status bar. |
| `ColorPicker` | HSV ColorField (Panel, Compact, Sliders, Popover) with hue/alpha tracks and HEX/RGB/HSL readout, plus the swatch ColorPicker. |
| `Combobox` | Autocomplete input with a spring-animated list of suggestions, multi-select chips, groups, custom items, clear button, auto-highlight, popup mode, input-group addons, and RTL. |
| `CopyButton` | Copy button that shows a check while `copied` is set. |
| `CurrencyInput` | Multi-currency numeric input (USD, IDR, EUR, JPY, GBP, SGD) with automatic thousands separators and quick amount adjustment chips. |
| `DatePicker` | A date picker component composed of Popover and Calendar with ranges, presets, dropdown captions, natural-language parsing, and RTL support. |
| `DateRangePicker` | Dual-end calendar date range picker with quick presets, highlighted span band, day counter, and clear control. |
| `Dropzone` | File upload drop target card with icon emblem, format hint, and browse CTA. |
| `Field` | Combine labels, controls, descriptions, choice cards, fieldsets, separators, and multi-error validation into accessible form fields. |
| `FilterBar` | Structured faceted query bar with toggleable `field op value` filter chips, dismiss controls, live match count, and saved view presets. |
| `ImageCropper` | Interactive GPU image cropper with rule-of-thirds overlay, darkened mask, draggable crop window, aspect presets, zoom, and rotation. |
| `InputGroup` | Add icons, text labels, buttons, keycaps, spinners, dropdowns, and block toolbars to inputs and textareas. |
| `InputOtp` | Multi-slot one-time passcode input with active slot focus ring and group separator. |
| `InputPrompt` | AI prompt composer with attachment chips, model badge, attach button, and send action. |
| `Label` | Renders an accessible label associated with controls — supporting html_for click forwarding, Field/FieldLabel composition, states, icons, and RTL. |
| `MarkdownEditor` | Pure Rust Markdown editor & preview widget with Write/Split/Preview modes, preview_only & editor_only presets, chrome variants, rich inline Typeset rendering, and live word/read-time stats. |
| `MentionInput` | Smart message composer detecting `@user` and `#channel` tokens with a live GPU autocomplete popup and extracted token pills. |
| `MultiSelect` | Multi-choice dropdown displaying selected chips in its trigger with checkmarked options. |
| `NumberInput` | Numeric field with prefix/suffix, grouping, and step buttons. `NumberInput::currency` is the $ preset. |
| `PasswordInput` | Security-first password field with visibility toggle, live 4-segment strength & bit-entropy meter, rule checklist, and strong generator. |
| `PhoneInput` | International phone input with country dial code selector (+62, +1, +65, +44, +81, +49, +61), auto-masking, and E.164 validation. |
| `QueryBuilder` | Visual multi-condition AND/OR rule group builder with clickable operator cycling, per-rule enable toggles, match counters, and a live SQL WHERE preview. |
| `Questionnaire` | A multi-step questionnaire with single-choice, multiple-choice, freeform answers, skippable steps, keyboard shortcuts, validation, and smooth GPU step transitions. |
| `RadioGroup` | Vertical or horizontal single-select radio items with active ring/dot indicator. |
| `RangeSlider` | Dual-thumb min/max slider. |
| `Rating` | Interactive GPU star rating control with Sm/Md/Lg sizing, numeric readout, and read-only mode. |
| `RichTextEditor` | Block-based GPU WYSIWYG editor with H1/H2/Body/Quote/List/Checklist/Code toolbar, live block editing, and `/` slash menu. |
| `RotaryKnob` | Pure-GPU SDF circular rotary dial with 270° rounded-cap arc sweep, radial tick marks, orbiting indicator dot, and smooth drag scrubbing. |
| `SegmentedControl` | iOS / Linear-style sliding segmented switch with optional GPU icons, badges, Sm/Md/Lg sizing, and full-width mode. |
| `Select` | Trigger button with placeholder/selected value and z-layered dropdown option menu. |
| `ShortcutInput` | Interactive keyboard shortcut and hotkey binder rendering keycap badges, live key-capture recording state, conflict alerts, and reset/clear controls. |
| `SignaturePad` | GPU freehand vector ink drawing & signature capture pad with crosshair cursor, colour swatches, stroke widths, and undo. |
| `Slider` | Continuous or stepped range slider with accent fill, pill thumb, and value readout. |
| `SplitButton` | Primary action plus a chevron menu. |
| `Stepper` | Numeric - / + stepper with min/max clamping and automatic disabled bounds. |
| `Switch` | A control that allows the user to toggle between checked and not checked — with spring knob & color transitions, sizes, descriptions, Choice Cards, invalid/disabled states, and RTL. |
| `TagInput` | Multi-tag chip input with live keyboard entry, Backspace deletion, focus ring, max counter, and quick-add suggestions. |
| `TextArea` | Multi-line text input container with configurable min_rows, caret, focus ring, and invalid state. |
| `TextInput` | Single-line text field with hairline border, 2px focus ring, caret, and invalid state. |
| `TimePicker` | Hour/minute stepper with optional 12-hour AM/PM. |
| `Toggle` | Two-state pressable toggle button (Default & Outline variants with optional icon). |
| `ToggleGroup` | Segmented toggle button group for 2–7 mutually exclusive or multi-select options. |
| `TransferList` | Dual-pane shuttle picker for moving permissions, features, or records between Available and Assigned columns with batch actions. |

---

## Layout & Views (21)

| Component | Description |
| :--- | :--- |
| `AppShell` | Full workspace layout frame combining Sidebar, Navbar, and main content area. |
| `AspectRatio` | Displays content within a desired aspect ratio (16:9, 1:1, 9:16, 4:3) with crisp rounded clipping. |
| `BoxDecoration` | Full CSS & Flutter-grade GPU decoration usable on div() and every widget via .decoration(), universal DecorateNode chaining on any NodeId, and Flutter-style DecoratedBox wrappers. |
| `Dismissible` | Swipe-to-archive or swipe-to-delete row with bidirectional semantic reveal rails and spring snap-back. |
| `DockPanel` | Multi-pane dockable IDE & workspace container with collapsible Left explorer, Right inspector, and Bottom console panes. |
| `DragDrop` | Flutter-style Draggable sources and DragTarget drop areas: floating feedback that can become a different widget, slot placeholders, accept/reject zones, sortable lists and kanban moves. |
| `GridView` | 2D scrollable grid supporting fixed-column (GridView::count) and responsive max-tile-width (GridView::extent) layouts. |
| `LayoutGrid` | Equal-width multi-column GPU layout grid with fixed or responsive auto-breakpoint columns. |
| `ListView` | Flutter-inspired scrollable list with standard, separated, reverse, and virtualized builder modes. |
| `MasonryGrid` | Staggered Pinterest-style multi-column layout that balances variable-height cards into shortest columns. |
| `PageView` | Snap-paging horizontal or vertical viewport with 120 FPS GPU spring transitions, peek fraction, and dot indicators. |
| `PropertyInspector` | Label/control rows for inspectors and settings. |
| `RefreshIndicator` | Pull-to-refresh spring tray with live pull progress meter, animated GPU spinner, and completion badge. |
| `ReorderableListView` | Drag-to-reorder list with 6-dot tactile grip handles, GPU spring lift elevation, and step up/down controls. |
| `Resizable` | Accessible resizable panel groups with live pointer drag, optional 6-dot GPU grip handles, nested splits, vertical orientation, and RTL mirroring. |
| `ScrollArea` | Bordered scrollable viewport with persistent ScrollId offset and scissor clipping. |
| `Separator` | Horizontal or vertical hairline divider using theme.colors.border with configurable thickness. |
| `SliverAppBar` | Scroll-driven collapsing sticky header (Pinned, Floating, Stretch) with smooth GPU spring interpolation. |
| `Stack` | Z-layered overlay container pairing a base child with corner-anchored or inset Positioned layers. |
| `VirtualList` | Viewport-windowed list rendering 1,000,000+ rows at 120 FPS with constant arena nodes. |
| `Wrap` | Multi-line auto-wrapping flow layout for tags, filter chips, and variable-width inline pills. |

---

## Navigation (19)

| Component | Description |
| :--- | :--- |
| `Accordion` | Collapsible sections with header trigger, chevron indicator, and expanded body slot. |
| `BottomNavigationBar` | Mobile & compact app bottom tab bar with Fixed, Shifting, and FloatingPill styles plus unread badges. |
| `Breadcrumb` | Horizontal navigation trail with clickable ancestor segments and customizable separator. |
| `Collapsible` | Single expandable/collapsible disclosure container with header trigger and body slot. |
| `ExpansionTile` | Expandable list tile with leading icon, subtitle, status badge, rotating chevron, and spring-animated body. |
| `FloatingActionButton` | Primary floating action button (Small, Regular, Large, Extended) with spring-animated Speed Dial menu. |
| `InteractiveTabs` | Full-featured tab widget with Underline, Pill, and Enclosed variants, GPU icons, badges, closable tabs, trailing slot, and integrated active panel. |
| `Menubar` | Desktop-style horizontal menu bar (File, Edit, View) with active dropdown panels. |
| `Navbar` | Top application header bar with sidebar collapse toggle, left/center/right slots, and NavbarStyle. |
| `NavigationMenu` | Smooth GPU spring-animated horizontal navigation menu with dropdown viewport reveal, chevron triggers, links, and RTL mirroring. |
| `NavigationRail` | Adaptive vertical side rail transitioning smoothly via GPU spring between compact 72px and extended 184px modes. |
| `NavLinks` | Navigation link row with a spring-animated sliding indicator: hover-following underline or highlight, segmented pill, or tab underline. Works uncontrolled out of the box. |
| `Pagination` | Page navigation bar with Previous, clamped numbered page buttons, and Next. |
| `Sidebar` | Spring-animated application sidebar with collapsible icon rail, nested groups, and drag-to-resize edge handle. |
| `StatusBar` | Thin footer bar for branch, FPS, and status actions. |
| `Steps` | Horizontal or vertical multi-step progress tracker for onboarding wizards and deployment pipelines. |
| `Tabs` | Smooth 120 FPS GPU-animated tabbed interface supporting pill and underline variants, vertical rails, icons, disabled triggers, and RTL. |
| `Toolbar` | Elevated horizontal action bar grouping buttons, toggles, separators, and Kbd hints. |
| `TreeView` | Collapsible hierarchical file and outline explorer with depth indentation, chevrons, GPU icons, and badges. |

---

## Overlays & Feedback (20)

| Component | Description |
| :--- | :--- |
| `AlertBanner` | Full-width status banner with tinted wash, border, and wrapped message text. |
| `AlertDialog` | High-emphasis confirmation dialog requiring an explicit Cancel or destructive Confirm action. |
| `CommandPalette` | Keyboard-first Cmd+K modal overlay with live case-insensitive command filtering. |
| `ContextMenu` | Displays a spring-animated menu of actions triggered by a right click — supporting groups, icons, shortcuts, checkboxes, radios, submenus, sides, and RTL. |
| `Drawer` | Edge-anchored drawer with GPU spring slide animations, swipe directions, snap points, non-modal mode, and nested stacking. |
| `DropdownMenu` | Trigger button with z-layered floating menu of items, shortcuts, and destructive actions. |
| `EmojiPicker` | Categorized, searchable GPU symbol & reaction picker with recent strip, colour tone swatches, and shortcode preview. |
| `HoverCard` | Rich preview card floating near a trigger element when hovered or toggled. |
| `Modal` | Spring-animated centered dialog overlay with backdrop scrim, title, optional close icon, body slot, footer actions, and Esc dismissal. |
| `ModalDialog` | Spring-animated modal dialog overlay with Sm/Md/Lg/Xl widths, semantic tones, custom/optional close button, scrollable body, sticky footer, and RTL mirroring. |
| `NotificationCenter` | Persistent unread/read inbox beside ephemeral toasts. |
| `Popover` | Smooth GPU spring-animated floating content panel anchored to a trigger with Start/Center/End alignment, side placement, and RTL mirroring. |
| `Sheet` | Edge-anchored slide-over overlay supporting Left, Right, Top, and Bottom edges with backdrop dismissal. |
| `Sonner` | Stacked multi-toast notification queue with semantic tone dots and inline action buttons. |
| `Spinner` | Animated 6-dot orbiting GPU loading spinner for buttons, cards, and async views. |
| `SplitDrawer` | Z-layered slide-over inspector panel with dismissal scrim and close action. |
| `SpotlightTour` | Multi-step interactive onboarding walkthrough and coachmark card with linear progress bar, target anchor tag, clickable dots, and completion summary. |
| `Status` | Live operational health pill with animated pulsing dot (Online, Building, Degraded, Offline). |
| `Toast` | Semantic status notification (Info, Success, Warning, Danger) with optional dismiss action. |
| `Tooltip` | A GPU spring-animated popup that displays information related to an element when hovered or focused, with zero layout shift, 4-side placement, keyboard shortcuts, disabled trigger wrapping, and RTL mirroring. |

---

## Data & Display (41)

| Component | Description |
| :--- | :--- |
| `Attachment` | Displays a file or image attachment with media, metadata, upload state, title shimmer, full-card trigger, actions, and scrollable snapping AttachmentGroup. |
| `AudioPlayer` | Interactive GPU audio player with draggable waveform scrubber, play/pause, speed, volume, and compact voice-note mode. |
| `Avatar` | An image element with a fallback for representing the user, complete with AvatarBadge, AvatarGroup, AvatarGroupCount, RTL, custom properties, and smooth click-to-view Detail Popup. |
| `Badge` | Compact status pill with Neutral, Accent, Success, Warning, and Danger tones. |
| `Card` | Displays a composable card with header, title, description, action, inset or edge-to-edge content, cover media, footer, size/spacing tokens, and RTL support. |
| `Carousel` | Smooth 120 FPS spring-animated carousel with swipe/drag scrubbing, multi-item basis sizing, custom spacing, vertical orientation, autoplay, RTL, and CarouselApi. |
| `Chart` | Composable Pure-GPU SDF chart engine covering Area, Bar, NegativeBar, HorizontalBar, Line, Pie/Donut, Radar, Radial gauges, ChartConfig, ChartTooltip, ChartLegend, and RTL. |
| `ChatMessage` | AI & messaging suite: ChatMessage, ChatBubble (with spawn animation), Attachment, and ChatMarker. |
| `CircularProgress` | Determinate progress ring with a percent label. |
| `CodeBlock` | Monospace code viewer with filename/language header, line numbers, and copy confirmation state. |
| `CodeDiff` | Structured LCS source-code diff viewer with Unified and Side-by-Side Split modes, line-number gutters, added/removed stats, and unified patch export. |
| `CsvViewer` | Pure-Rust RFC-4180 CSV/TSV spreadsheet viewer with auto-delimiter detection, column type badges, sorting, search, and row inspector. |
| `DataTable` | Powerful pure-Rust datagrid with drag-and-drop row & column reordering, sorting, filtering, pagination & page sizes, Columns visibility dropdown, sticky headers, row actions, indeterminate selection, and RTL. |
| `DiffViewer` | Unified diff rows. `line_diff` builds a simple line comparison. |
| `DocumentViewer` | PDF-style multi-page GPU document reader with page thumbnail sidebar, prev/next navigation, zoom scaling, and 90-degree rotation. |
| `Empty` | Structured empty-state card with framed icon emblem, description, and CTA buttons. |
| `FilePreview` | Universal GPU file previewer that auto-detects Image, Video, Audio, CSV, JSON, Markdown, Code, PDF, and Binary files. |
| `FlowEditor` | GPU node-graph & AI pipeline canvas with polished cards, flexible bezier / orthogonal edges, edge motion (flow · dash · pulse), and zoom controls. |
| `GanttBoard` | Interactive GPU project timeline & resource schedule planner with horizontal scroll, progress bars, milestones, and Today marker. |
| `Image` | Flutter-inspired GPU image widget: Image::network, Image::cached_network, Image::asset, Image::memory, Image::file, LRU ImageCache, custom loading_builder/error_builder/frame_builder, LQIP placeholders, captions, and ImageLightbox. |
| `ImageCompare` | Interactive before/after split-screen GPU image comparator supporting horizontal and vertical drag handles. |
| `Item` | A versatile flex container for displaying content with media, title, description, header, footer, and actions. |
| `JsonTree` | Collapsible typed JSON inspector with semantic value highlighting, u64 bitmask node folding, Expand/Collapse All toolbar controls, and pretty JSON export. |
| `JsonViewer` | Pure-Rust recursive JSON inspector with collapsible tree nodes, syntax-coloured scalar types, search filter, and JSONPath readout. |
| `KanbanBoard` | Reusable multi-column GPU Kanban board with WIP limit warnings, priority badges, progress bars, and card transitions. |
| `Kbd` | Monospace keyboard shortcut keycap badge for command bars and menus. |
| `LogViewer` | Monospace log tail with level filter and search. |
| `Meter` | Threshold-aware resource usage gauge (CPU, VRAM, Disk) with continuous or segmented tracks and automatic warning/danger coloring. |
| `ProgressBar` | Linear progress indicator clamped to 0.0..=1.0 with minimum visible fill. |
| `QrCode` | Pure-Rust ISO/IEC 18004 QR Code encoder (Versions 1–4, GF(256) Reed-Solomon) rendering scannable GPU matrices. |
| `Skeleton` | Use to show an animated GPU pulse placeholder while content is loading, with circle, line, pill, full-width, phase-staggered, and RTL presets. |
| `Sparkline` | Ultra-compact inline GPU trend chart (`Area`, `Line`, and `Bars`) with gradient trapezoids, dashed average baseline, peak/trough dots, and delta badge. |
| `Spreadsheet` | Editable GPU spreadsheet grid with formula bar (fx), live typing, and pure-Rust formula evaluation (=SUM, =AVG, =MIN, =MAX, =COUNT). |
| `StatTile` | KPI metric tile pairing a muted label with a large value and optional status badge. |
| `Table` | Lightweight semantic table primitive supporting both plain text and rich TableCell::node structured object rows (avatars, badges, progress bars). |
| `Terminal` | Interactive GPU CLI terminal emulator with semantic ANSI-toned log lines, blinking prompt caret, text capture, and quick-command chips. |
| `Timeline` | Vertical chronological activity feed with semantic status dots, spine connector, timestamps, and badges. |
| `TreemapCanvas` | GPU squarified treemap with hatched/cross/dot patterns, staggered entrance animation, legend, and live inspector. |
| `Typeset` | Pure Rust typographic rhythm and streaming-safe Markdown prose renderer driven by size, leading, flow, and theme tokens. |
| `UserTile` | Elevated account tile with Avatar, presence pill, menu chevron, selection, and compact avatar-only mode. |
| `VideoPlayer` | 16:9 GPU video player with poster backdrop, chaptered scrubber, CC subtitles overlay, speed, PiP, and fullscreen toggles. |

---

## Effects & Motion (20)

| Component | Description |
| :--- | :--- |
| `Animate` | GPU entrance animation wrapper with cubic ease-out opacity & slide presets (Fade, SlideUp, SlideDown, SlideLeft, SlideRight, Pop). |
| `AnimatedIcon` | Any of the 1,064 icons with a spin, pulse, bounce, wiggle, heartbeat or fade motion, looping or only on hover. |
| `AnimateGroup` | Staggered multi-child GPU entrance container that glides children in sequentially at 120 FPS. |
| `BentoGrid` | Responsive bento-box tile grid: tiles span several columns, and the column count follows the viewport breakpoint down to one column on phones. |
| `BorderBeam` | A bright comet of light orbits the container border on a GPU conic gradient. Freezes to a static border under reduced motion. |
| `Confetti` | Wraps any element and throws a burst of paper from its centre whenever a counter changes. Takes no layout space and no pointer events; silent under reduced motion. |
| `Countdown` | Launch or sale countdown in day / hour / minute / second tiles; each number rolls up when it changes. |
| `DeviceMockup` | Sculpted 3D hardware frames for iPhone, Android, Tablet, and Laptop with extruded metallic depth, physical buttons, camera cutouts, specular glass reflection, and spring-damped 3D pointer parallax. |
| `GlassPanel` | Liquid glass container that bends, colour-splits and rim-lights the content behind it (optics ported from rust-glass). Any div can use it via `.liquid_glass(..)`, and any component via `.decoration(BoxDecoration::new().liquid_glass(..))`. Try the playground below. |
| `GlowCard` | Spotlight card: a soft radial glow follows the pointer across the surface and the border warms up, fading out when the pointer leaves. |
| `IconDock` | macOS-style launcher dock: icons magnify as the pointer approaches, push their neighbours aside and show their label; running apps get a dot. |
| `LoadingDots` | Row of dots that take turns moving: the typing / thinking indicator for waits too short or too vague for a progress bar. |
| `Magnetic` | Wrapper whose content leans a few pixels toward the pointer and springs back on leave. The hover area stays put, so the content never runs away. |
| `OrbitingCircles` | A centre element with rings of icons or avatars orbiting around it; alternate rings spin in opposite directions. |
| `PatternBackground` | Dot, grid or plus pattern that fades towards its edges and swells under the pointer. Put it behind a hero or section. |
| `PulseRings` | Beacon with staggered rings that expand and fade from a coloured core, for live, recording or call-to-action states. |
| `RollingNumber` | Odometer counter: only the digits that changed roll, up when the value rises and down when it falls. Fixed-width slots keep the number from jittering sideways. |
| `Swap` | Two states of one control trade places with a spring: sun and moon, play and pause, menu and close, copy and copied. |
| `TextReveal` | Headline that assembles itself: each word or letter fades and slides into place a beat after the one before it. Plays once per key, or when scrolled into view. |
| `WordRotate` | Hero headline word that cycles through a list, sliding each new word up into place. |
