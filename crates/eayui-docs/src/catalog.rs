//! Metadata and documentation specs for all 28 `eayui-components` builders.

/// Category grouping for the left sidebar and `/docs/components` index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    /// Interactive form inputs and controls.
    FormControls,
    /// Navigation, structure, and disclosure components.
    Navigation,
    /// Overlays, dialogs, and status feedback.
    Overlays,
    /// Data presentation, metrics, and loading placeholders.
    DataDisplay,
}

impl Category {
    /// All categories in display order.
    pub const ALL: [Category; 4] = [
        Category::FormControls,
        Category::Navigation,
        Category::Overlays,
        Category::DataDisplay,
    ];

    /// Display heading for this category.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Category::FormControls => "Form Controls",
            Category::Navigation => "Navigation & Layout",
            Category::Overlays => "Overlays & Feedback",
            Category::DataDisplay => "Data & Display",
        }
    }

    /// Scroll anchor ID for the right-hand "On This Page" sidebar.
    #[must_use]
    pub const fn action_id(self) -> u32 {
        match self {
            Category::FormControls => 200,
            Category::Navigation => 201,
            Category::Overlays => 202,
            Category::DataDisplay => 203,
        }
    }
}

/// Identifier for one of the 28 documented `eayui-components` builders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComponentId {
    /// `Accordion` collapsible sections builder.
    Accordion,
    /// `AlertBanner` status banner builder.
    AlertBanner,
    /// `Avatar` initials badge builder.
    Avatar,
    /// `Badge` pill builder.
    Badge,
    /// `Breadcrumb` navigation trail builder.
    Breadcrumb,
    /// `Button` builder.
    Button,
    /// `Card` surface container builder.
    Card,
    /// `Checkbox` tri-state toggle builder.
    Checkbox,
    /// `CommandPalette` modal overlay builder.
    CommandPalette,
    /// `DataTable` structured table builder.
    DataTable,
    /// `Modal` centered dialog overlay builder.
    Modal,
    /// `ProgressBar` linear bar builder.
    ProgressBar,
    /// `RadioGroup` single-select radio group builder.
    RadioGroup,
    /// `Select` dropdown menu builder.
    Select,
    /// `Separator` hairline divider builder.
    Separator,
    /// `Skeleton` loading placeholder builder.
    Skeleton,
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

/// Complete catalog of all 28 `eayui-components` builders (alphabetical within categories).
pub const COMPONENTS: [ComponentDoc; 28] = [
    // --- Form Controls ---
    ComponentDoc {
        id: ComponentId::Button,
        slug: "button",
        name: "Button",
        category: Category::FormControls,
        summary: "Interactive button with Primary, Secondary, Ghost, and Danger variants across Sm/Md/Lg sizes.",
        supports_control_matrix: true,
        import_path: "use eayui_components::{Button, ButtonVariant, ControlSize};",
        code_example: "Button::new(\"Deploy\")\n    .variant(ButtonVariant::Primary)\n    .size(ControlSize::Md)\n    .on_click(ACT_DEPLOY)\n    .build(arena, theme)",
        props: &[
            ("variant", "ButtonVariant", "Primary, Secondary, Ghost, Danger"),
            ("size", "ControlSize", "Sm, Md (default), Lg"),
            ("focused / disabled", "bool", "Applies focus_ring or mutes control"),
            ("full_width", "bool", "Expands button to fill parent width"),
            ("style", "ButtonStyle", "Per-instance bg, fg, border, radius overrides"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Checkbox,
        slug: "checkbox",
        name: "Checkbox",
        category: Category::FormControls,
        summary: "Tri-state checkbox (Unchecked, Checked, Indeterminate) with optional label and focus ring.",
        supports_control_matrix: true,
        import_path: "use eayui_components::{Checkbox, CheckboxState, ControlSize};",
        code_example: "Checkbox::new(CheckboxState::Checked)\n    .label(\"Enable GPU validation\")\n    .size(ControlSize::Md)\n    .on_click(ACT_CHECKBOX)\n    .build(arena, theme)",
        props: &[
            ("checked", "CheckboxState", "Unchecked, Checked, or Indeterminate"),
            ("label", "impl Into<Cow<str>>", "Optional trailing label"),
            ("size", "ControlSize", "Sm, Md, Lg box dimensions and typography"),
            ("focused / disabled", "bool", "2px focus_ring or disabled muted state"),
            ("style", "CheckboxStyle", "Override box_bg, indicator_fg, border, radius"),
        ],
    },
    ComponentDoc {
        id: ComponentId::RadioGroup,
        slug: "radio-group",
        name: "RadioGroup",
        category: Category::FormControls,
        summary: "Vertical or horizontal single-select radio items with active ring/dot indicator.",
        supports_control_matrix: true,
        import_path: "use eayui_components::{RadioGroup, RadioItem, RadioOrientation};",
        code_example: "RadioGroup::new(\n    [\n        RadioItem::new(\"Metal\", ACT_OPT_0),\n        RadioItem::new(\"Vulkan\", ACT_OPT_1),\n    ],\n    Some(selected),\n)\n.orientation(RadioOrientation::Vertical)\n.build(arena, theme)",
        props: &[
            ("items", "IntoIterator<Item = RadioItem>", "Selectable items with on_select actions"),
            ("selected", "Option<usize>", "Currently selected item index"),
            ("orientation", "RadioOrientation", "Vertical (default) or Horizontal"),
            ("size / state", "ControlSize / ControlState", "Size tier and focus/disabled state"),
            ("style", "RadioGroupStyle", "Override ring_bg, active_border, dot_bg, gap"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Select,
        slug: "select",
        name: "Select",
        category: Category::FormControls,
        summary: "Trigger button with placeholder/selected value and z-layered dropdown option menu.",
        supports_control_matrix: true,
        import_path: "use eayui_components::{Select, SelectOption};",
        code_example: "Select::new(\n    [\n        SelectOption::new(\"Dark\", ACT_SEL_0),\n        SelectOption::new(\"Light\", ACT_SEL_1),\n    ],\n    selected,\n)\n.open(is_open)\n.on_toggle(ACT_TOGGLE)\n.on_dismiss(ACT_DISMISS)\n.build(arena, theme)",
        props: &[
            ("options", "IntoIterator<Item = SelectOption>", "Menu rows with label, detail, on_select"),
            ("selected", "Option<usize>", "Selected option index or placeholder"),
            ("open", "bool", "Mounts z-layered dropdown menu & scrim"),
            ("on_toggle / on_dismiss", "ActionId", "Toggle trigger and scrim dismissal actions"),
            ("style", "SelectStyle", "Override trigger_bg, menu_bg, border, radius"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Slider,
        slug: "slider",
        name: "Slider",
        category: Category::FormControls,
        summary: "Continuous or stepped range slider with accent fill, pill thumb, and value readout.",
        supports_control_matrix: true,
        import_path: "use eayui_components::{Slider, ControlSize};",
        code_example: "Slider::new(value, 0.0, 100.0)\n    .step(5.0)\n    .label(\"Render Scale\")\n    .on_click(ACT_SLIDER)\n    .build(arena, theme)",
        props: &[
            ("value / min / max", "f32", "Current value and inclusive range bounds"),
            ("step", "Option<f32>", "Optional quantization increment"),
            ("label / show_value", "Cow<str> / bool", "Optional heading and formatted readout"),
            ("size / state", "ControlSize / ControlState", "Track/thumb sizing and focus/disabled state"),
            ("style", "SliderStyle", "Override track_bg, fill_bg, thumb_bg, border"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Stepper,
        slug: "stepper",
        name: "Stepper",
        category: Category::FormControls,
        summary: "Numeric - / + stepper with min/max clamping and automatic disabled bounds.",
        supports_control_matrix: true,
        import_path: "use eayui_components::Stepper;",
        code_example: "Stepper::new(count, 0, 10)\n    .label(\"Worker Threads\")\n    .on_decrement(ACT_DEC)\n    .on_increment(ACT_INC)\n    .build(arena, theme)",
        props: &[
            ("value / min / max", "i64", "Clamped integer value and bounds"),
            ("on_decrement / on_increment", "ActionId", "Actions disabled automatically at min/max"),
            ("label", "impl Into<Cow<str>>", "Optional leading label"),
            ("size / state", "ControlSize / ControlState", "Button dimensions and focus/disabled state"),
            ("style", "StepperStyle", "Override bg, button_bg, border, radius"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Switch,
        slug: "switch",
        name: "Switch",
        category: Category::FormControls,
        summary: "Pill-shaped boolean toggle with sliding knob, focus ring, and label.",
        supports_control_matrix: true,
        import_path: "use eayui_components::{Switch, ControlSize};",
        code_example: "Switch::new(\"GPU vsync\", enabled)\n    .size(ControlSize::Md)\n    .on_click(ACT_TOGGLE)\n    .build(arena, theme)",
        props: &[
            ("label", "impl Into<Cow<str>>", "Trailing switch label"),
            ("enabled", "bool", "Current boolean toggle state"),
            ("on_click", "ActionId", "Action dispatched on click"),
            ("size / state", "ControlSize / ControlState", "Typography tier and focus/disabled state"),
            ("style", "SwitchStyle", "Override track_bg, knob_bg, border, fg"),
        ],
    },
    ComponentDoc {
        id: ComponentId::TextArea,
        slug: "text-area",
        name: "TextArea",
        category: Category::FormControls,
        summary: "Multi-line text input container with configurable min_rows, caret, focus ring, and invalid state.",
        supports_control_matrix: true,
        import_path: "use eayui_components::TextArea;",
        code_example: "TextArea::new(&notes)\n    .label(\"Release Notes\")\n    .placeholder(\"Describe your changes...\")\n    .min_rows(4)\n    .invalid(has_error)\n    .on_click(ACT_FOCUS_AREA)\n    .build(arena, theme)",
        props: &[
            ("value / placeholder", "Cow<str>", "Current text or muted placeholder"),
            ("min_rows", "usize", "Minimum visible lines (default 3)"),
            ("label / hint", "Cow<str>", "Optional field label and helper/error hint"),
            ("invalid", "bool", "Applies danger border and error hint tint"),
            ("style", "TextAreaStyle", "Override bg, border, height, padding, radius"),
        ],
    },
    ComponentDoc {
        id: ComponentId::TextInput,
        slug: "text-input",
        name: "TextInput",
        category: Category::FormControls,
        summary: "Single-line text field with hairline border, 2px focus ring, caret, and invalid state.",
        supports_control_matrix: true,
        import_path: "use eayui_components::TextInput;",
        code_example: "TextInput::new(&value)\n    .placeholder(\"Filter crate...\")\n    .label(\"Workspace Crate\")\n    .invalid(has_error)\n    .on_click(ACT_INPUT)\n    .build(arena, theme)",
        props: &[
            ("value / placeholder", "Cow<str>", "Current text or muted placeholder"),
            ("label / hint", "Cow<str>", "Optional field label and helper text"),
            ("invalid", "bool", "Applies danger border & tint"),
            ("focused / disabled", "bool", "Renders 2px focus_ring + caret or mutes field"),
            ("style", "TextInputStyle", "Override bg, fg, border, radius, padding"),
        ],
    },
    // --- Navigation & Layout ---
    ComponentDoc {
        id: ComponentId::Accordion,
        slug: "accordion",
        name: "Accordion",
        category: Category::Navigation,
        summary: "Collapsible sections with header trigger, chevron indicator, and expanded body slot.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Accordion, AccordionItem};",
        code_example: "Accordion::new([\n    AccordionItem::new(\"GPU Pipeline\", open_0, ACT_ACC_0).body(body_0),\n    AccordionItem::new(\"Theming\", open_1, ACT_ACC_1).body(body_1),\n])\n.build(arena, theme)",
        props: &[
            ("items", "IntoIterator<Item = AccordionItem>", "Collapsible sections with header & body slot"),
            ("expanded", "bool", "Controls body visibility and chevron glyph"),
            ("on_toggle", "ActionId", "Action dispatched when section header is clicked"),
            ("style", "AccordionStyle", "Override bg, border, header_fg, padding, gap"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Breadcrumb,
        slug: "breadcrumb",
        name: "Breadcrumb",
        category: Category::Navigation,
        summary: "Horizontal navigation trail with clickable ancestor segments and customizable separator.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Breadcrumb, BreadcrumbItem};",
        code_example: "Breadcrumb::new([\n    BreadcrumbItem::link(\"Docs\", ACT_DOCS),\n    BreadcrumbItem::link(\"Components\", ACT_COMPONENTS),\n    BreadcrumbItem::current(\"Button\"),\n])\n.separator(\"/\")\n.build(arena, theme)",
        props: &[
            ("items", "IntoIterator<Item = BreadcrumbItem>", "Ordered link or current page segments"),
            ("separator", "impl Into<Cow<str>>", "Separator glyph between segments (default \"/\")"),
            ("style", "BreadcrumbStyle", "Override link_fg, current_fg, separator_fg, gap"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Separator,
        slug: "separator",
        name: "Separator",
        category: Category::Navigation,
        summary: "Horizontal or vertical hairline divider using theme.colors.border with configurable thickness.",
        supports_control_matrix: false,
        import_path: "use eayui_components::Separator;",
        code_example: "Separator::horizontal()\n    .thickness(1.0)\n    .margin(8.0)\n    .build(arena, theme)",
        props: &[
            ("horizontal / vertical", "SeparatorOrientation", "Divider orientation constructor"),
            ("thickness", "f32", "Line thickness in logical px (default 1.0)"),
            ("margin", "f32", "Cross-axis outer margin in logical px"),
            ("length", "Option<f32>", "Optional explicit width or height"),
            ("style", "SeparatorStyle", "Override color, thickness, margin, length"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Tabs,
        slug: "tabs",
        name: "Tabs",
        category: Category::Navigation,
        summary: "Segmented tab bar with active pill highlight and per-tab action IDs.",
        supports_control_matrix: true,
        import_path: "use eayui_components::Tabs;",
        code_example: "Tabs::new(\n    [(\"Preview\", ACT_TAB_0), (\"Code\", ACT_TAB_1)],\n    active_index,\n)\n.size(ControlSize::Md)\n.build(arena, theme)",
        props: &[
            ("items", "IntoIterator<Item = (S, ActionId)>", "Ordered (label, action) pairs"),
            ("active_index", "usize", "Index of the currently active tab"),
            ("size", "ControlSize", "Sm, Md, Lg padding & typography"),
            ("style", "TabsStyle", "Override strip_bg, active_bg, active_fg, pad"),
        ],
    },
    // --- Overlays & Feedback ---
    ComponentDoc {
        id: ComponentId::AlertBanner,
        slug: "alert-banner",
        name: "AlertBanner",
        category: Category::Overlays,
        summary: "Full-width status banner with tinted wash, border, and wrapped message text.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{AlertBanner, BadgeTone};",
        code_example: "AlertBanner::new(\"Build Healthy\", \"All workspace checks passed.\")\n    .tone(BadgeTone::Success)\n    .build(arena, theme)",
        props: &[
            ("title / message", "Cow<str>", "Header line and wrapped body copy"),
            ("tone", "BadgeTone", "Neutral, Accent, Success, Warning, Danger"),
            ("style", "AlertBannerStyle", "Override bg, border, accent, radius, padding"),
        ],
    },
    ComponentDoc {
        id: ComponentId::CommandPalette,
        slug: "command-palette",
        name: "CommandPalette",
        category: Category::Overlays,
        summary: "Keyboard-first Cmd+K modal overlay with live case-insensitive command filtering.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{CommandPalette, CommandItem};",
        code_example: "CommandPalette::new(&query, &items, selected, ACT_CLOSE)\n    .build(arena, theme)",
        props: &[
            ("query", "&str", "Live filter query string"),
            ("items", "&[CommandItem]", "Commands with labels, details & shortcuts"),
            ("selected_index", "usize", "Highlighted row index for Up/Down/Enter"),
            ("on_dismiss", "ActionId", "Dispatched on scrim click or Esc"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Modal,
        slug: "modal",
        name: "Modal",
        category: Category::Overlays,
        summary: "Centered dialog overlay with backdrop scrim, title, body slot, footer actions, and Esc dismissal.",
        supports_control_matrix: false,
        import_path: "use eayui_components::Modal;",
        code_example: "Modal::new(\"Confirm Deploy\", ACT_CLOSE_MODAL)\n    .description(\"Release v0.2.0 to production?\")\n    .child(body_node)\n    .footer_action(cancel_btn)\n    .footer_action(confirm_btn)\n    .build(arena, theme)",
        props: &[
            ("title / description", "Cow<str>", "Dialog heading and optional muted subtitle"),
            ("child / children", "NodeId", "Arbitrary body content nodes"),
            ("footer_action", "NodeId", "Right-aligned footer action buttons"),
            ("on_dismiss", "ActionId", "Dispatched on backdrop scrim or Close button"),
            ("style", "ModalStyle", "Override bg, border, scrim_bg, width, z_index"),
        ],
    },
    ComponentDoc {
        id: ComponentId::SplitDrawer,
        slug: "split-drawer",
        name: "SplitDrawer",
        category: Category::Overlays,
        summary: "Z-layered slide-over inspector panel with dismissal scrim and close action.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{SplitDrawer, DrawerSide};",
        code_example: "SplitDrawer::new(\"Inspector\", ACT_CLOSE_DRAWER)\n    .side(DrawerSide::Right)\n    .width(340.0)\n    .child(content_node)\n    .build(arena, theme)",
        props: &[
            ("title", "&str", "Drawer header title"),
            ("side", "DrawerSide", "Left or Right edge anchor"),
            ("width", "f32", "Logical drawer width (default 380px)"),
            ("on_close", "ActionId", "Dispatched on scrim click or close button"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Toast,
        slug: "toast",
        name: "Toast",
        category: Category::Overlays,
        summary: "Semantic status notification (Info, Success, Warning, Danger) with optional dismiss action.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Toast, ToastTone};",
        code_example: "Toast::new(\"Saved\", \"Theme tokens written to monochrome.toml\")\n    .tone(ToastTone::Success)\n    .on_dismiss(ACT_DISMISS_TOAST)\n    .build(arena, theme)",
        props: &[
            ("title / message", "Cow<str>", "Notification title and body message"),
            ("tone", "ToastTone", "Info, Success, Warning, Danger"),
            ("on_dismiss", "Option<ActionId>", "Optional dismiss button action"),
            ("style", "ToastStyle", "Override bg, border, accent, fg, padding"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Tooltip,
        slug: "tooltip",
        name: "Tooltip",
        category: Category::Overlays,
        summary: "Z-layered floating hint box anchored near a trigger element (Top, Bottom, Left, Right).",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Tooltip, TooltipPlacement};",
        code_example: "Tooltip::new(\"Press Cmd+K to search\", trigger_node)\n    .visible(is_visible)\n    .placement(TooltipPlacement::Top)\n    .build(arena, theme)",
        props: &[
            ("content", "impl Into<Cow<str>>", "Hint text rendered inside the bubble"),
            ("trigger", "NodeId", "Anchored trigger element"),
            ("visible", "bool", "Controls whether the floating bubble is mounted"),
            ("placement", "TooltipPlacement", "Top, Bottom, Left, or Right"),
            ("style", "TooltipStyle", "Override bg, fg, border, radius, z_index"),
        ],
    },
    // --- Data & Display ---
    ComponentDoc {
        id: ComponentId::Avatar,
        slug: "avatar",
        name: "Avatar",
        category: Category::DataDisplay,
        summary: "Circular or rounded-square initials badge with size variants and optional semantic status dot.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Avatar, AvatarShape, AvatarStatus};",
        code_example: "Avatar::new(\"Ada Lovelace\")\n    .size(ControlSize::Md)\n    .shape(AvatarShape::Circle)\n    .status(AvatarStatus::Online)\n    .build(arena, theme)",
        props: &[
            ("name", "impl Into<Cow<str>>", "Source name parsed into 1-2 uppercase initials"),
            ("size", "ControlSize", "Sm (28px), Md (36px), Lg (48px)"),
            ("shape", "AvatarShape", "Circle or RoundedSquare"),
            ("status", "Option<AvatarStatus>", "Online, Away, Busy, or Offline indicator dot"),
            ("style", "AvatarStyle", "Override bg, fg, border, radius, size"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Badge,
        slug: "badge",
        name: "Badge",
        category: Category::DataDisplay,
        summary: "Compact status pill with Neutral, Accent, Success, Warning, and Danger tones.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Badge, BadgeTone};",
        code_example: "Badge::new(\"v0.1.0\")\n    .tone(BadgeTone::Accent)\n    .build(arena, theme)",
        props: &[
            ("label", "impl Into<Cow<str>>", "Pill text content"),
            ("tone", "BadgeTone", "Neutral, Accent, Success, Warning, Danger"),
            ("style", "BadgeStyle", "Optional bg, fg, radius, padding overrides"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Card,
        slug: "card",
        name: "Card",
        category: Category::DataDisplay,
        summary: "Elevated surface container with title, optional subtitle, hairline border, and theme padding.",
        supports_control_matrix: false,
        import_path: "use eayui_components::Card;",
        code_example: "Card::new(\"Surface Card\")\n    .subtitle(\"Monochrome zinc container\")\n    .children([body_node])\n    .build(arena, theme)",
        props: &[
            ("title / subtitle", "Cow<str>", "Header title and optional muted subtitle"),
            ("child / children", "NodeId", "Child nodes laid out in a column"),
            ("style", "CardStyle", "Optional bg, border, radius, padding overrides"),
        ],
    },
    ComponentDoc {
        id: ComponentId::DataTable,
        slug: "data-table",
        name: "DataTable",
        category: Category::DataDisplay,
        summary: "Structured table with typed column definitions (align, width), striped rows, and empty state.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{DataTable, TableColumn, TableRow, ColumnAlign};",
        code_example: "DataTable::new(\n    [\n        TableColumn::new(\"Crate\").width(140.0),\n        TableColumn::new(\"Backend\"),\n        TableColumn::new(\"FPS\").align(ColumnAlign::Right),\n    ],\n    [TableRow::new([\"eayui-core\", \"wgpu\", \"120\"])],\n)\n.build(arena, theme)",
        props: &[
            ("columns", "IntoIterator<Item = TableColumn>", "Typed header, alignment, and optional width"),
            ("rows", "IntoIterator<Item = TableRow>", "Cell strings and optional row click action"),
            ("striped", "bool", "Toggles alternating row fill (default true)"),
            ("empty_message", "Cow<str>", "Fallback message when rows is empty"),
            ("style", "DataTableStyle", "Override header_bg, stripe_bg, hover_bg, border"),
        ],
    },
    ComponentDoc {
        id: ComponentId::ProgressBar,
        slug: "progress-bar",
        name: "ProgressBar",
        category: Category::DataDisplay,
        summary: "Linear progress indicator clamped to 0.0..=1.0 with minimum visible fill.",
        supports_control_matrix: false,
        import_path: "use eayui_components::ProgressBar;",
        code_example: "ProgressBar::new(320.0, 0.68)\n    .build(arena, theme)",
        props: &[
            ("width", "f32", "Track width in logical pixels"),
            ("ratio", "f32", "Normalized completion ratio (0.0..=1.0)"),
            ("style", "ProgressBarStyle", "Optional track, fill, height, radius overrides"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Skeleton,
        slug: "skeleton",
        name: "Skeleton",
        category: Category::DataDisplay,
        summary: "Loading placeholder block, line, or circle with theme.colors.elevated fill.",
        supports_control_matrix: false,
        import_path: "use eayui_components::Skeleton;",
        code_example: "let avatar = Skeleton::circle(40.0).build(arena, theme);\nlet line = Skeleton::line(220.0).build(arena, theme);",
        props: &[
            ("block / line / circle", "SkeletonShape", "Preset placeholder shape constructors"),
            ("width / height", "f32", "Placeholder dimensions in logical pixels"),
            ("radius", "f32", "Optional corner radius override"),
            ("style", "SkeletonStyle", "Override bg, border, radius"),
        ],
    },
    ComponentDoc {
        id: ComponentId::StatTile,
        slug: "stat-tile",
        name: "StatTile",
        category: Category::DataDisplay,
        summary: "KPI metric tile pairing a muted label with a large value and optional status badge.",
        supports_control_matrix: false,
        import_path: "use eayui_components::StatTile;",
        code_example: "StatTile::new(\"Frame Time\", \"0.4 ms\")\n    .tag(\"120 FPS\", BadgeTone::Success)\n    .build(arena, theme)",
        props: &[
            ("label / value", "Cow<str>", "Muted metric caption and prominent value"),
            ("tag", "(Cow<str>, BadgeTone)", "Optional status badge beside value"),
            ("style", "StatTileStyle", "Optional surface, border, and padding overrides"),
        ],
    },
    ComponentDoc {
        id: ComponentId::TreemapCanvas,
        slug: "treemap-canvas",
        name: "TreemapCanvas",
        category: Category::DataDisplay,
        summary: "Instanced slice-and-dice treemap visualizer with hover inspection and click selection.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{TreemapCanvas, TreemapItem, TreemapTone};",
        code_example: "TreemapCanvas::new(&items, 420.0, 180.0)\n    .selected(selected_idx)\n    .build(arena, theme)",
        props: &[
            ("items", "&[TreemapItem]", "Weighted items with label, weight, and tone"),
            ("width / height", "f32", "Logical canvas dimensions"),
            ("selected", "Option<usize>", "Highlights the selected cell"),
        ],
    },
    ComponentDoc {
        id: ComponentId::VirtualList,
        slug: "virtual-list",
        name: "VirtualList",
        category: Category::DataDisplay,
        summary: "Viewport-windowed list rendering 1,000,000+ rows at 120 FPS with constant arena nodes.",
        supports_control_matrix: false,
        import_path: "use eayui_components::VirtualList;",
        code_example: "VirtualList::new(1_000_000, 28.0, 220.0, scroll_id, |a, t, idx| {\n    row_builder(a, t, idx)\n}).build(arena, theme)",
        props: &[
            ("total_items", "usize", "Total virtual row count (e.g. 1_000_000)"),
            ("row_height", "f32", "Fixed logical height per row"),
            ("viewport_height", "f32", "Scrollable container height"),
            ("scroll_id", "ScrollId", "Arena scroll state key"),
        ],
    },
];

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
    fn catalog_should_cover_all_28_components_with_unique_slugs() {
        assert_eq!(COMPONENTS.len(), 28);
        let mut slugs: Vec<&str> = COMPONENTS.iter().map(|c| c.slug).collect();
        slugs.sort_unstable();
        slugs.dedup();
        assert_eq!(slugs.len(), 28);
    }
}
