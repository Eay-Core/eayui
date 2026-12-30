//! Metadata and documentation specs for all 158 `eayui-components` builders.

/// Category grouping for the left sidebar and `/docs/components` index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    /// Interactive form inputs and controls.
    FormControls,
    /// Flutter-inspired layout containers, grids, stacks, and scrollable views.
    LayoutViews,
    /// Navigation, menus, tabs, and disclosure components.
    Navigation,
    /// Overlays, dialogs, and status feedback.
    Overlays,
    /// Data presentation, metrics, and loading placeholders.
    DataDisplay,
    /// Visual effects, glass, and motion helpers.
    Effects,
    /// Knobs, switches, records and devices drawn like the real thing.
    Hardware,
}

impl Category {
    /// All categories in display order.
    pub const ALL: [Category; 7] = [
        Category::FormControls,
        Category::LayoutViews,
        Category::Navigation,
        Category::Overlays,
        Category::DataDisplay,
        Category::Effects,
        Category::Hardware,
    ];

    /// Display heading for this category.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Category::FormControls => "Form Controls",
            Category::LayoutViews => "Layout & Views",
            Category::Navigation => "Navigation",
            Category::Overlays => "Overlays & Feedback",
            Category::DataDisplay => "Data & Display",
            Category::Effects => "Effects & Motion",
            Category::Hardware => "Tactile",
        }
    }

    /// Scroll anchor ID for the right-hand "On This Page" sidebar.
    #[must_use]
    pub const fn action_id(self) -> u32 {
        match self {
            Category::FormControls => 200,
            Category::LayoutViews => 201,
            Category::Navigation => 202,
            Category::Overlays => 203,
            Category::DataDisplay => 204,
            Category::Effects => 205,
            Category::Hardware => 206,
        }
    }
}

/// Identifier for one of the 169 documented `eayui-components` builders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ComponentId {
    /// `Accordion` collapsible sections builder.
    Accordion,
    /// `AlertBanner` status banner builder.
    AlertBanner,
    /// `AlertDialog` confirmation overlay builder.
    AlertDialog,
    /// `AspectRatio` fixed-ratio container builder.
    AspectRatio,
    /// `Attachment` file or image attachment card with states, sizes, orientation, trigger, and group.
    Attachment,
    /// `Avatar` initials badge builder.
    Avatar,
    /// `Badge` pill builder.
    Badge,
    /// `Breadcrumb` navigation trail builder.
    Breadcrumb,
    /// `Button` builder.
    Button,
    /// `Calendar` month grid builder.
    Calendar,
    /// `Canvas` custom GPU SDF paint node.
    Canvas,
    /// `Card` surface container builder.
    Card,
    /// `Carousel` slide viewer builder.
    Carousel,
    /// `Chart` GPU bar & sparkline builder.
    Chart,
    /// `Checkbox` tri-state toggle builder.
    Checkbox,
    /// `Collapsible` disclosure panel builder.
    Collapsible,
    /// `Combobox` searchable dropdown builder.
    Combobox,
    /// `CommandPalette` modal overlay builder.
    CommandPalette,
    /// `ContextMenu` contextual popup builder.
    ContextMenu,
    /// `DataTable` structured table builder.
    DataTable,
    /// `DatePicker` calendar popover builder.
    DatePicker,
    /// `DropdownMenu` floating menu builder.
    DropdownMenu,
    /// `FormField` labeled field wrapper builder.
    FormField,
    /// `HoverCard` floating preview card builder.
    HoverCard,
    /// `InputOtp` multi-slot passcode builder.
    InputOtp,
    /// `Label` form label builder.
    Label,
    /// `Menubar` horizontal app menu bar builder.
    Menubar,
    /// `Modal` centered dialog overlay builder.
    Modal,
    /// `NavigationMenu` top-level nav menu builder.
    NavigationMenu,
    /// `Pagination` page navigation bar builder.
    Pagination,
    /// `Popover` floating content panel builder.
    Popover,
    /// `ProgressBar` linear bar builder.
    ProgressBar,
    /// `Questionnaire` multi-step single/multi/freeform questionnaire builder.
    Questionnaire,
    /// `RadioGroup` single-select radio group builder.
    RadioGroup,
    /// `Resizable` split-pane container builder.
    Resizable,
    /// `ScrollArea` scrollable viewport builder.
    ScrollArea,
    /// `Select` dropdown menu builder.
    Select,
    /// `Separator` hairline divider builder.
    Separator,
    /// `Sidebar` grouped navigation sidebar builder.
    Sidebar,
    /// `Skeleton` loading placeholder builder.
    Skeleton,
    /// `DescriptionList` read-only label and value pairs.
    DescriptionList,
    /// `Slider` range slider builder.
    Slider,
    /// `SplitDrawer` slide-over panel builder.
    SplitDrawer,
    /// `StatTile` metric tile builder.
    StatTile,
    /// `Stepper` numeric `-` / `+` stepper builder.
    Stepper,
    /// `Switch` toggle builder.
    Switch,
    /// `Tabs` segmented navigation builder.
    Tabs,
    /// `TextArea` multi-line text field builder.
    TextArea,
    /// `TextInput` single-line text field builder.
    TextInput,
    /// `Toast` semantic notification builder.
    Toast,
    /// `Tooltip` floating hint builder.
    Tooltip,
    /// `TreemapCanvas` GPU treemap builder.
    TreemapCanvas,
    /// `VirtualList` windowed list builder.
    VirtualList,
    /// `Toggle` single two-state pressable button.
    Toggle,
    /// `ToggleGroup` segmented multi-option toggle control.
    ToggleGroup,
    /// `Drawer` bottom sheet overlay with drag handle.
    Drawer,
    /// `Sonner` stacked multi-toast notification queue.
    Sonner,
    /// `Table` lightweight semantic table primitive.
    Table,
    /// `Spinner` animated GPU loading indicator.
    Spinner,
    /// `Empty` structured empty-state placeholder card.
    Empty,
    /// `InputGroup` input wrapper with leading/trailing addons.
    InputGroup,
    /// `Item` versatile media + title + description + actions row container.
    Item,
    /// `Kbd` keyboard shortcut keycap pill.
    Kbd,
    /// `Navbar` top application navigation bar.
    Navbar,
    /// `UserTile` sidebar/header profile tile.
    UserTile,
    /// `LayoutGrid` responsive multi-column GPU layout grid.
    LayoutGrid,
    /// `AppShell` full workspace frame (Sidebar + Navbar + Content).
    AppShell,
    /// `ChatMessage` AI & messaging conversation primitives.
    ChatMessage,
    /// `InputPrompt` AI prompt composer with attachments & send button.
    InputPrompt,
    /// `ButtonGroup` joined horizontal button strip.
    ButtonGroup,
    /// `Chips` selectable & removable filter tag pills.
    Chips,
    /// `Status` live pulsing operational health badge.
    Status,
    /// `MultiSelect` multi-choice dropdown with selected chips.
    MultiSelect,
    /// `Dropzone` file upload drop target card.
    Dropzone,
    /// `Toolbar` grouped horizontal action bar.
    Toolbar,
    /// `Animate` single-child GPU entrance animation wrapper.
    Animate,
    /// `AnimateGroup` staggered multi-child GPU entrance container.
    AnimateGroup,
    /// `Sheet` 4-edge slide-over panel overlay (`Left`, `Right`, `Top`, `Bottom`).
    Sheet,
    /// `CodeBlock` monospace code viewer with header, line numbers, and copy action.
    CodeBlock,
    /// `CodeEditor` interactive GPU code editor with file tabs, syntax highlighting, and caret.
    CodeEditor,
    /// `TreeView` collapsible hierarchical workspace/file tree explorer.
    TreeView,
    /// `Steps` horizontal or vertical multi-step wizard progress indicator.
    Steps,
    /// `Timeline` vertical chronological activity and deployment feed.
    Timeline,
    /// `Rating` interactive GPU star rating input.
    Rating,
    /// `ColorPicker` swatch-based colour picker with live hex readout.
    ColorPicker,
    /// `Meter` threshold-aware resource usage gauge (continuous or segmented).
    Meter,
    /// `BarList` ranked rows with a bar for their share.
    BarList,
    /// `Island` pill that grows into a panel and back.
    Island,
    /// `InteractiveTabs` multi-variant tab bar with icons, badges, closable tabs, and integrated panels.
    InteractiveTabs,
    /// `ModalDialog` sized, tone-aware modal dialog overlay with scrollable body and split footer.
    ModalDialog,
    /// `Typeset` pure Rust typographic rhythm & streaming-safe Markdown prose renderer.
    Typeset,
    /// `ListView` Flutter-inspired standard, separated, and virtualized scrollable list.
    ListView,
    /// `GridView` Flutter-inspired fixed-count and max-extent 2D scrollable grid.
    GridView,
    /// `Wrap` multi-line auto-wrapping flow layout container.
    Wrap,
    /// `Stack` z-layered container with Positioned overlay layers.
    Stack,
    /// `PageView` horizontal or vertical snap-paging viewport with spring motion.
    PageView,
    /// `MasonryGrid` staggered height-balanced Pinterest-style multi-column grid.
    MasonryGrid,
    /// `ReorderableListView` drag-to-reorder list with tactile handles and GPU spring lift.
    ReorderableListView,
    /// `SliverAppBar` scroll-driven collapsing sticky header paired with a scrollable viewport.
    SliverAppBar,
    /// `Dismissible` swipe-to-archive or swipe-to-delete row with semantic reveal rails.
    Dismissible,
    /// `RefreshIndicator` pull-to-refresh spring tray with progress bar and animated spinner.
    RefreshIndicator,
    /// `ExpansionTile` collapsible list tile with leading icon, badge, and spring body.
    ExpansionTile,
    /// `BottomNavigationBar` docked or floating-pill bottom tab bar with badges.
    BottomNavigationBar,
    /// `FloatingTabBar` floating capsule of tabs with a selection that can be dragged.
    FloatingTabBar,
    /// `FloatingActionButton` circular/extended primary action button with Speed Dial menu.
    FloatingActionButton,
    /// `NavigationRail` adaptive compact-to-extended vertical side rail.
    NavigationRail,
    /// `TagInput` interactive multi-tag chip input with live typing and quick-add suggestions.
    TagInput,
    /// `SegmentedControl` iOS/Linear-style sliding segmented control with icons and badges.
    SegmentedControl,
    /// `DockPanel` multi-pane dockable IDE/workspace frame with collapsible panes.
    DockPanel,
    /// `MarkdownEditor` split live Markdown editor powered by `Typeset` GPU rendering.
    MarkdownEditor,
    /// `DateRangePicker` dual-end calendar date range picker with quick presets.
    DateRangePicker,
    /// `KanbanBoard` reusable multi-column GPU Kanban board with WIP limits and priorities.
    KanbanBoard,
    /// `BoxDecoration` full CSS & Flutter-grade GPU container decoration showcase.
    BoxDecoration,
    /// Dual-thumb `RangeSlider`.
    RangeSlider,
    /// Numeric field with prefix, grouping, and step buttons.
    NumberInput,
    /// Hour/minute `TimePicker`.
    TimePicker,
    /// GPU `Image` frame with loading and error states.
    Image,
    /// Determinate `CircularProgress` ring.
    CircularProgress,
    /// Thin `StatusBar` footer.
    StatusBar,
    /// Filterable `LogViewer`.
    LogViewer,
    /// Unified `DiffViewer`.
    DiffViewer,
    /// Primary action plus menu `SplitButton`.
    SplitButton,
    /// Label/control `PropertyInspector`.
    PropertyInspector,
    /// `CopyButton` that flips to a check.
    CopyButton,
    /// Persistent `NotificationCenter` inbox.
    NotificationCenter,
    /// Interactive GPU `AudioPlayer` with waveform scrubber.
    AudioPlayer,
    /// Spinning `VinylRecord` under a tone arm.
    VinylRecord,
    /// `LyricsView`: words that move along with a song.
    LyricsView,
    /// 16:9 GPU `VideoPlayer` with chapters and closed captions.
    VideoPlayer,
    /// Interactive before/after `ImageCompare` split comparator.
    ImageCompare,
    /// Universal multi-format `FilePreview` frame.
    FilePreview,
    /// Pure-Rust RFC-4180 `CsvViewer` spreadsheet inspector.
    CsvViewer,
    /// Collapsible pure-Rust `JsonViewer` tree inspector.
    JsonViewer,
    /// PDF-style multi-page `DocumentViewer`.
    DocumentViewer,
    /// Interactive GPU CLI `Terminal` emulator.
    Terminal,
    /// Pure-Rust scannable GPU `QrCode` matrix generator.
    QrCode,
    /// Interactive GPU `ImageCropper` with aspect presets.
    ImageCropper,
    /// GPU node-graph & workflow pipeline `FlowEditor`.
    FlowEditor,
    /// Interactive GPU project timeline `GanttBoard`.
    GanttBoard,
    /// Flutter-style `Draggable` / `DragTarget` drag and drop.
    DragDrop,
    /// Editable GPU `Spreadsheet` with pure-Rust formula engine.
    Spreadsheet,
    /// GPU freehand vector ink `SignaturePad`.
    SignaturePad,
    /// Block-based WYSIWYG `RichTextEditor` with slash menu.
    RichTextEditor,
    /// Security-first `PasswordInput` with strength & entropy meter.
    PasswordInput,
    /// International `PhoneInput` with country code dropdown & mask.
    PhoneInput,
    /// Multi-currency `CurrencyInput` with thousands grouping & quick chips.
    CurrencyInput,
    /// Live `@user` / `#channel` autocomplete `MentionInput` composer.
    MentionInput,
    /// Categorized searchable GPU `EmojiPicker` with tone presets.
    EmojiPicker,
    /// Dual-pane `TransferList` shuttle picker.
    TransferList,
    /// Structured faceted `FilterBar` with saved presets.
    FilterBar,
    /// Visual multi-condition AND/OR `QueryBuilder` with live SQL preview.
    QueryBuilder,
    /// Structured Unified/Split `CodeDiff` viewer with line gutters and patch export.
    CodeDiff,
    /// Collapsible typed `JsonTree` inspector with bitmask folding and JSON export.
    JsonTree,
    /// `NavLinks` link row with a spring-animated sliding indicator.
    NavLinks,
    /// Pure-GPU SDF circular `RotaryKnob` dial control.
    RotaryKnob,
    /// Compact inline GPU `Sparkline` trend chart.
    Sparkline,
    /// `DotMatrix` columns of small lamps.
    DotMatrix,
    /// Interactive keyboard `ShortcutInput` hotkey recorder.
    ShortcutInput,
    /// Multi-step interactive `SpotlightTour` onboarding card.
    SpotlightTour,
    /// Responsive `BentoGrid` with multi-column tiles.
    BentoGrid,
    /// Pointer-following spotlight `GlowCard`.
    GlowCard,
    /// Animated orbiting `BorderBeam` border.
    BorderBeam,
    /// Rolling-digit `Countdown` tiles.
    Countdown,
    /// macOS-style magnifying `IconDock`.
    IconDock,
    /// Animated `OrbitingCircles` decoration.
    OrbitingCircles,
    /// Expanding `PulseRings` beacon.
    PulseRings,
    /// Cycling `WordRotate` headline word.
    WordRotate,
    /// Looping / hover `AnimatedIcon`.
    AnimatedIcon,
    /// Refracting `GlassPanel` (liquid glass).
    GlassPanel,
    /// Dot / grid / plus `PatternBackground`.
    PatternBackground,
    /// Sculpted 3D hardware mockup (`iPhone`, `Android`, `Tablet`, `Laptop`).
    DeviceMockup,
    /// 3D knob that clicks through its steps.
    HardwareKnob,
    /// 3D rocker, lever, push, slide, wall or breaker switch.
    HardwareSwitch,
    /// `HardwareFader` of a mixing desk.
    HardwareFader,
    /// `Keycap` of a mechanical keyboard.
    Keycap,
    /// `VuMeter` with a needle or a ladder of lamps.
    VuMeter,
    /// `CassetteTape` with two turning reels.
    CassetteTape,
    /// `FlipBoard` of falling letters.
    FlipBoard,
    /// `BankCard` that tilts and turns over.
    BankCard,
    /// Word-by-word / letter-by-letter `TextReveal` headline.
    TextReveal,
    /// Odometer-style `RollingNumber` counter.
    RollingNumber,
    /// Typing / thinking `LoadingDots` indicator.
    LoadingDots,
    /// Two-state `Swap` transition (sun / moon, play / pause).
    Swap,
    /// Pointer-attracted `Magnetic` wrapper.
    Magnetic,
    /// Particle-burst `Confetti` celebration.
    Confetti,
    /// Looping per-letter `KineticText`.
    KineticText,
    /// Decoding `ScrambleText`.
    ScrambleText,
    /// Rotating ring of `SpinText`.
    SpinText,
    /// Draggable `SwipeDeck` of cards.
    SwipeDeck,
}

/// Static specification for a component documentation page.
#[derive(Debug, Clone, Copy)]
pub struct ComponentDoc {
    /// Unique component enum id.
    pub id: ComponentId,
    /// URL slug used in `#/docs/components/<slug>`.
    pub slug: &'static str,
    /// Human-readable component title.
    pub name: &'static str,
    /// Category for sidebar and `/docs/components` grouping.
    pub category: Category,
    /// Concise summary shown on index cards and page header.
    pub summary: &'static str,
    /// Whether the live preview supports `ControlSize` & `ControlState` toggles.
    pub supports_control_matrix: bool,
    /// Import line shown in the Usage section.
    pub import_path: &'static str,
    /// Rust Builder API snippet.
    pub code_example: &'static str,
    /// Key builder methods & style fields.
    pub props: &'static [(&'static str, &'static str, &'static str)],
}

mod data_display;
mod decoration;
mod effects;
mod extended;
mod form;
mod hardware;
mod kinetic;
mod layout_views;
mod media_preview;
mod menus_layout;
mod motion_fx;
mod nav_overlays;
mod pro_widgets;
mod productivity;
mod questionnaire;
mod rich_widgets;
mod shell_surfaces;
mod spatial_authoring;
mod workspace_widgets;

const fn build_components() -> [ComponentDoc; 189] {
    let groups: [&[ComponentDoc]; 19] = [
        form::DOCS,
        nav_overlays::DOCS,
        data_display::DOCS,
        extended::DOCS,
        menus_layout::DOCS,
        shell_surfaces::DOCS,
        workspace_widgets::DOCS,
        questionnaire::DOCS,
        layout_views::DOCS,
        pro_widgets::DOCS,
        decoration::DOCS,
        productivity::DOCS,
        media_preview::DOCS,
        spatial_authoring::DOCS,
        rich_widgets::DOCS,
        effects::DOCS,
        motion_fx::DOCS,
        kinetic::DOCS,
        hardware::DOCS,
    ];
    let mut out = [form::DOCS[0]; 189];
    let mut dst = 0;
    let mut g = 0;
    while g < groups.len() {
        let mut i = 0;
        while i < groups[g].len() {
            out[dst] = groups[g][i];
            dst += 1;
            i += 1;
        }
        g += 1;
    }
    assert!(dst == 189, "COMPONENTS count mismatch");
    out
}

/// Complete ordered catalog of all 189 documented `eayui` builders.
// Const keeps `COMPONENTS.len()` usable in const contexts; it is built once at compile time.
#[allow(clippy::large_const_arrays)]
pub const COMPONENTS: [ComponentDoc; 189] = build_components();

/// Looks up a component spec by its [`ComponentId`].
#[must_use]
pub fn find_by_id(id: ComponentId) -> &'static ComponentDoc {
    COMPONENTS
        .iter()
        .find(|c| c.id == id)
        .unwrap_or(&COMPONENTS[0])
}

/// Looks up a component's index in [`COMPONENTS`] by its [`ComponentId`].
#[must_use]
pub fn index_of(id: ComponentId) -> usize {
    COMPONENTS.iter().position(|c| c.id == id).unwrap_or(0)
}

/// Looks up a component spec by URL slug (e.g. `"button"` or `"data-table"`).
#[must_use]
pub fn find_by_slug(slug: &str) -> Option<&'static ComponentDoc> {
    COMPONENTS.iter().find(|c| c.slug == slug)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_should_cover_all_188_components_with_unique_slugs() {
        assert_eq!(COMPONENTS.len(), 189);
        let mut slugs: Vec<&str> = COMPONENTS.iter().map(|c| c.slug).collect();
        slugs.sort_unstable();
        slugs.dedup();
        assert_eq!(slugs.len(), 189);
    }
}
