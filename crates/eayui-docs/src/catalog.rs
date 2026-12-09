//! Metadata and documentation specs for all 83 `eayui-components` builders.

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

/// Identifier for one of the 83 documented `eayui-components` builders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComponentId {
    /// `Accordion` collapsible sections builder.
    Accordion,
    /// `AlertBanner` status banner builder.
    AlertBanner,
    /// `AlertDialog` confirmation overlay builder.
    AlertDialog,
    /// `AspectRatio` fixed-ratio container builder.
    AspectRatio,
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
    /// `InteractiveTabs` multi-variant tab bar with icons, badges, closable tabs, and integrated panels.
    InteractiveTabs,
    /// `ModalDialog` sized, tone-aware modal dialog overlay with scrollable body and split footer.
    ModalDialog,
    /// `Typeset` pure Rust typographic rhythm & streaming-safe Markdown prose renderer.
    Typeset,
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

/// Complete catalog of all 83 `eayui-components` builders.
pub const COMPONENTS: [ComponentDoc; 83] = [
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
            (
                "variant",
                "ButtonVariant",
                "Primary, Secondary, Ghost, Danger",
            ),
            ("size", "ControlSize", "Sm, Md (default), Lg"),
            (
                "focused / disabled",
                "bool",
                "Applies focus_ring or mutes control",
            ),
            ("full_width", "bool", "Expands button to fill parent width"),
            (
                "style",
                "ButtonStyle",
                "Per-instance bg, fg, border, radius overrides",
            ),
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
            (
                "checked",
                "CheckboxState",
                "Unchecked, Checked, or Indeterminate",
            ),
            ("label", "impl Into<Cow<str>>", "Optional trailing label"),
            (
                "size",
                "ControlSize",
                "Sm, Md, Lg box dimensions and typography",
            ),
            (
                "focused / disabled",
                "bool",
                "2px focus_ring or disabled muted state",
            ),
            (
                "style",
                "CheckboxStyle",
                "Override box_bg, indicator_fg, border, radius",
            ),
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
            (
                "items",
                "IntoIterator<Item = RadioItem>",
                "Selectable items with on_select actions",
            ),
            ("selected", "Option<usize>", "Currently selected item index"),
            (
                "orientation",
                "RadioOrientation",
                "Vertical (default) or Horizontal",
            ),
            (
                "size / state",
                "ControlSize / ControlState",
                "Size tier and focus/disabled state",
            ),
            (
                "style",
                "RadioGroupStyle",
                "Override ring_bg, active_border, dot_bg, gap",
            ),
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
            (
                "options",
                "IntoIterator<Item = SelectOption>",
                "Menu rows with label, detail, on_select",
            ),
            (
                "selected",
                "Option<usize>",
                "Selected option index or placeholder",
            ),
            ("open", "bool", "Mounts z-layered dropdown menu & scrim"),
            (
                "on_toggle / on_dismiss",
                "ActionId",
                "Toggle trigger and scrim dismissal actions",
            ),
            (
                "style",
                "SelectStyle",
                "Override trigger_bg, menu_bg, border, radius",
            ),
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
        code_example: "Slider::new(value, 0.0, 100.0)\n    .step(5.0)\n    .label(\"Render Scale\")\n    .on_change(ACT_SLIDER)\n    .build(arena, theme)",
        props: &[
            (
                "value / min / max",
                "f32",
                "Current value and inclusive range bounds",
            ),
            ("step", "Option<f32>", "Optional quantization increment"),
            (
                "label / show_value",
                "Cow<str> / bool",
                "Optional heading and formatted readout",
            ),
            (
                "size / state",
                "ControlSize / ControlState",
                "Track/thumb sizing and focus/disabled state",
            ),
            (
                "style",
                "SliderStyle",
                "Override track_bg, fill_bg, thumb_bg, border",
            ),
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
            (
                "value / min / max",
                "i64",
                "Clamped integer value and bounds",
            ),
            (
                "on_decrement / on_increment",
                "ActionId",
                "Actions disabled automatically at min/max",
            ),
            ("label", "impl Into<Cow<str>>", "Optional leading label"),
            (
                "size / state",
                "ControlSize / ControlState",
                "Button dimensions and focus/disabled state",
            ),
            (
                "style",
                "StepperStyle",
                "Override bg, button_bg, border, radius",
            ),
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
            (
                "size / state",
                "ControlSize / ControlState",
                "Typography tier and focus/disabled state",
            ),
            (
                "style",
                "SwitchStyle",
                "Override track_bg, knob_bg, border, fg",
            ),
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
            (
                "value / placeholder",
                "Cow<str>",
                "Current text or muted placeholder",
            ),
            ("min_rows", "usize", "Minimum visible lines (default 3)"),
            (
                "label / hint",
                "Cow<str>",
                "Optional field label and helper/error hint",
            ),
            (
                "invalid",
                "bool",
                "Applies danger border and error hint tint",
            ),
            (
                "style",
                "TextAreaStyle",
                "Override bg, border, height, padding, radius",
            ),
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
            (
                "value / placeholder",
                "Cow<str>",
                "Current text or muted placeholder",
            ),
            (
                "label / hint",
                "Cow<str>",
                "Optional field label and helper text",
            ),
            ("invalid", "bool", "Applies danger border & tint"),
            (
                "focused / disabled",
                "bool",
                "Renders 2px focus_ring + caret or mutes field",
            ),
            (
                "style",
                "TextInputStyle",
                "Override bg, fg, border, radius, padding",
            ),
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
            (
                "items",
                "IntoIterator<Item = AccordionItem>",
                "Collapsible sections with header & body slot",
            ),
            (
                "expanded",
                "bool",
                "Controls body visibility and chevron glyph",
            ),
            (
                "on_toggle",
                "ActionId",
                "Action dispatched when section header is clicked",
            ),
            (
                "style",
                "AccordionStyle",
                "Override bg, border, header_fg, padding, gap",
            ),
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
            (
                "items",
                "IntoIterator<Item = BreadcrumbItem>",
                "Ordered link or current page segments",
            ),
            (
                "separator",
                "impl Into<Cow<str>>",
                "Separator glyph between segments (default \"/\")",
            ),
            (
                "style",
                "BreadcrumbStyle",
                "Override link_fg, current_fg, separator_fg, gap",
            ),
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
            (
                "horizontal / vertical",
                "SeparatorOrientation",
                "Divider orientation constructor",
            ),
            (
                "thickness",
                "f32",
                "Line thickness in logical px (default 1.0)",
            ),
            ("margin", "f32", "Cross-axis outer margin in logical px"),
            ("length", "Option<f32>", "Optional explicit width or height"),
            (
                "style",
                "SeparatorStyle",
                "Override color, thickness, margin, length",
            ),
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
            (
                "items",
                "IntoIterator<Item = (S, ActionId)>",
                "Ordered (label, action) pairs",
            ),
            ("active_index", "usize", "Index of the currently active tab"),
            ("size", "ControlSize", "Sm, Md, Lg padding & typography"),
            (
                "style",
                "TabsStyle",
                "Override strip_bg, active_bg, active_fg, pad",
            ),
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
            (
                "title / message",
                "Cow<str>",
                "Header line and wrapped body copy",
            ),
            (
                "tone",
                "BadgeTone",
                "Neutral, Accent, Success, Warning, Danger",
            ),
            (
                "style",
                "AlertBannerStyle",
                "Override bg, border, accent, radius, padding",
            ),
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
            (
                "items",
                "&[CommandItem]",
                "Commands with labels, details & shortcuts",
            ),
            (
                "selected_index",
                "usize",
                "Highlighted row index for Up/Down/Enter",
            ),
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
            (
                "title / description",
                "Cow<str>",
                "Dialog heading and optional muted subtitle",
            ),
            ("child / children", "NodeId", "Arbitrary body content nodes"),
            (
                "footer_action",
                "NodeId",
                "Right-aligned footer action buttons",
            ),
            (
                "on_dismiss",
                "ActionId",
                "Dispatched on backdrop scrim or Close button",
            ),
            (
                "style",
                "ModalStyle",
                "Override bg, border, scrim_bg, width, z_index",
            ),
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
            (
                "on_close",
                "ActionId",
                "Dispatched on scrim click or close button",
            ),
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
            (
                "title / message",
                "Cow<str>",
                "Notification title and body message",
            ),
            ("tone", "ToastTone", "Info, Success, Warning, Danger"),
            (
                "on_dismiss",
                "Option<ActionId>",
                "Optional dismiss button action",
            ),
            (
                "style",
                "ToastStyle",
                "Override bg, border, accent, fg, padding",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::Tooltip,
        slug: "tooltip",
        name: "Tooltip",
        category: Category::Overlays,
        summary: "A GPU spring-animated popup that displays information related to an element when hovered or focused, with zero layout shift, 4-side placement, keyboard shortcuts, disabled trigger wrapping, and RTL mirroring.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Tooltip, TooltipContent, TooltipDirection, TooltipPlacement, TooltipProvider, TooltipTrigger};",
        code_example: "let provider = TooltipProvider::new().side_offset(8.0).arrow(true);\nlet trigger = Button::new(\"Hover\")\n    .variant(ButtonVariant::Outline)\n    .on_click(ACT_HOVER_ADD)\n    .build(arena, theme);\n\nTooltip::from_content(\n    TooltipContent::new(\"Add to library\")\n        .shortcut(\"Cmd+L\")\n        .side(TooltipPlacement::Top),\n    trigger,\n)\n.provider(provider)\n.hover_action(ACT_HOVER_ADD)\n.build(arena, theme)",
        props: &[
            (
                "content / from_content",
                "TooltipContent / Cow<str>",
                "Hint label, optional shortcut keycap, side, and directional overrides",
            ),
            (
                "trigger / from_trigger",
                "NodeId / TooltipTrigger",
                "Trigger node wrapped in a hover-sensor span (works on disabled buttons)",
            ),
            (
                "provider",
                "TooltipProvider",
                "Shared defaults for delay_duration, side_offset, arrow, and direction",
            ),
            (
                "hover_action",
                "ActionId",
                "Drives smooth spring open/close via UiArena::is_hovered(act)",
            ),
            (
                "side / placement",
                "TooltipPlacement",
                "Top, Right, Bottom, or Left (mirrors automatically in RTL)",
            ),
            (
                "shortcut",
                "impl Into<Cow<str>>",
                "Displays a high-contrast keycap badge beside the tooltip label",
            ),
            (
                "arrow",
                "bool",
                "Toggles the directional pointer caret between trigger and bubble",
            ),
            (
                "direction",
                "TooltipDirection",
                "Ltr or Rtl (mirrors Left/Right placement and shortcut ordering)",
            ),
            (
                "visible / disabled",
                "bool",
                "Force-pin open for previews or suppress opening when disabled",
            ),
            (
                "style",
                "TooltipStyle",
                "Override bg, fg, border, radius, pad_x, pad_y, font_size, z_index",
            ),
        ],
    },
    // --- Data & Display ---
    ComponentDoc {
        id: ComponentId::Avatar,
        slug: "avatar",
        name: "Avatar",
        category: Category::DataDisplay,
        summary: "An image element with a fallback for representing the user, complete with AvatarBadge, AvatarGroup, AvatarGroupCount, RTL, custom properties, and smooth click-to-view Detail Popup.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Avatar, AvatarBadge, AvatarDetailPopup, AvatarDirection, AvatarFallback, AvatarGroup, AvatarGroupCount, AvatarImage, AvatarShape, AvatarSize};",
        code_example: "Avatar::new(\"shadcn\")\n    .avatar_size(AvatarSize::Default)\n    .image(AvatarImage::new(\"github/shadcn.png\", \"@shadcn\"))\n    .fallback(AvatarFallback::new(\"CN\"))\n    .badge(AvatarBadge::new().bg(Rgba::rgba8(22, 163, 74, 255)))\n    .popup_enabled(true)\n    .on_click(ACT_OPEN_AVATAR_POPUP)\n    .build(arena, theme)",
        props: &[
            (
                "avatar_size",
                "AvatarSize",
                "Sm (24px), Default (32px), or Lg (40px)",
            ),
            (
                "image",
                "AvatarImage",
                "GPU portrait layer with src, alt, loaded flag, and custom tint",
            ),
            (
                "fallback",
                "AvatarFallback",
                "Fallback initials/label with optional custom bg/fg colors",
            ),
            (
                "badge",
                "AvatarBadge",
                "Corner badge with custom color, size, cutout ring, and optional IconKind",
            ),
            (
                "shape / ring",
                "AvatarShape / bool",
                "Circle or RoundedSquare with optional custom outer highlight ring",
            ),
            (
                "direction",
                "AvatarDirection",
                "Ltr (badge bottom-right) or Rtl (badge bottom-left + mirrored group)",
            ),
            (
                "popup_enabled / disabled",
                "bool / bool",
                "Enable or disable smooth click-to-view AvatarDetailPopup or lock interaction",
            ),
            (
                "AvatarGroup / AvatarGroupCount",
                "Builders",
                "Overlapping avatar stack with +N count or IconKind overflow circle",
            ),
            (
                "AvatarDetailPopup",
                "Overlay",
                "Spring-animated floating detail modal showing enlarged preview, bio, and custom props",
            ),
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
            (
                "tone",
                "BadgeTone",
                "Neutral, Accent, Success, Warning, Danger",
            ),
            (
                "style",
                "BadgeStyle",
                "Optional bg, fg, radius, padding overrides",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::Card,
        slug: "card",
        name: "Card",
        category: Category::DataDisplay,
        summary: "Displays a composable card with header, title, description, action, inset or edge-to-edge content, cover media, footer, size/spacing tokens, and RTL support.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Card, CardHeader, CardTitle, CardDescription, CardAction, CardContent, CardFooter, CardSize, CardDirection};",
        code_example: "Card::new(\"Card Title\")\n    .description(\"Card Description\")\n    .action(action_btn)\n    .size(CardSize::Default)\n    .spacing(16.0)\n    .child(body_node)\n    .footer(footer_btn)\n    .build(arena, theme)",
        props: &[
            (
                "new / root",
                "Card<'a>",
                "Create a card with a shorthand header or a headless root for manual CardHeader/CardContent/CardFooter composition",
            ),
            (
                "description / subtitle",
                "impl Into<Cow<str>>",
                "Muted CardDescription text displayed beneath CardTitle",
            ),
            (
                "action",
                "NodeId",
                "CardAction slot pinned to the top-right corner of CardHeader (top-left in RTL)",
            ),
            (
                "size",
                "CardSize (Default | Sm)",
                "Sets default --card-spacing token: 16px (Default) or 12px (Sm)",
            ),
            (
                "spacing",
                "f32",
                "Overrides --card-spacing for section gaps, header/content inset, and footer padding",
            ),
            (
                "media",
                "NodeId",
                "Flush edge-to-edge top cover image/media banner (automatically sets pt-0)",
            ),
            (
                "edge_to_edge",
                "NodeId",
                "Full-bleed content (-mx-(--card-spacing)) flush with borders and footer",
            ),
            (
                "footer / footer_children",
                "NodeId / IntoIterator",
                "Bordered muted CardFooter bar with automatic pb-0 on the root card",
            ),
            (
                "direction",
                "CardDirection (Ltr | Rtl)",
                "Mirrors header title/action ordering, content alignment, and footer buttons for RTL",
            ),
            (
                "CardHeader / CardTitle / CardDescription / CardAction / CardContent / CardFooter",
                "Standalone Builders",
                "Full shadcn/ui sub-part primitives for manual section composition inside Card::root()",
            ),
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
            (
                "columns",
                "IntoIterator<Item = TableColumn>",
                "Typed header, alignment, and optional width",
            ),
            (
                "rows",
                "IntoIterator<Item = TableRow>",
                "Cell strings and optional row click action",
            ),
            (
                "striped",
                "bool",
                "Toggles alternating row fill (default true)",
            ),
            (
                "empty_message",
                "Cow<str>",
                "Fallback message when rows is empty",
            ),
            (
                "style",
                "DataTableStyle",
                "Override header_bg, stripe_bg, hover_bg, border",
            ),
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
            (
                "style",
                "ProgressBarStyle",
                "Optional track, fill, height, radius overrides",
            ),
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
            (
                "block / line / circle",
                "SkeletonShape",
                "Preset placeholder shape constructors",
            ),
            (
                "width / height",
                "f32",
                "Placeholder dimensions in logical pixels",
            ),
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
            (
                "label / value",
                "Cow<str>",
                "Muted metric caption and prominent value",
            ),
            (
                "tag",
                "(Cow<str>, BadgeTone)",
                "Optional status badge beside value",
            ),
            (
                "style",
                "StatTileStyle",
                "Optional surface, border, and padding overrides",
            ),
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
            (
                "items",
                "&[TreemapItem]",
                "Weighted items with label, weight, and tone",
            ),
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
            (
                "total_items",
                "usize",
                "Total virtual row count (e.g. 1_000_000)",
            ),
            ("row_height", "f32", "Fixed logical height per row"),
            ("viewport_height", "f32", "Scrollable container height"),
            ("scroll_id", "ScrollId", "Arena scroll state key"),
        ],
    },
    // --- Extended Form & Date ---
    ComponentDoc {
        id: ComponentId::Calendar,
        slug: "calendar",
        name: "Calendar",
        category: Category::FormControls,
        summary: "Interactive month calendar grid with prev/next month controls and selectable day cells.",
        supports_control_matrix: false,
        import_path: "use eayui_components::Calendar;",
        code_example: "Calendar::new(2026, 6)\n    .selected_day(Some(13))\n    .on_navigate(ACT_PREV, ACT_NEXT)\n    .on_select_day_base(ACT_DAY_BASE)\n    .build(arena, theme)",
        props: &[
            (
                "year / month",
                "i32 / u32",
                "Displayed calendar year and 1..=12 month",
            ),
            ("selected_day", "Option<u32>", "Highlighted selected day"),
            (
                "on_navigate",
                "ActionId, ActionId",
                "Previous and next month actions",
            ),
            (
                "on_select_day_base",
                "ActionId",
                "Dispatches base + (day - 1)",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::Combobox,
        slug: "combobox",
        name: "Combobox",
        category: Category::FormControls,
        summary: "Searchable autocomplete dropdown with live filtering and z-layered option menu.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Combobox, ComboboxOption};",
        code_example: "Combobox::new(options, selected, &query)\n    .open(is_open)\n    .on_toggle(ACT_TOGGLE)\n    .on_dismiss(ACT_DISMISS)\n    .build(arena, theme)",
        props: &[
            (
                "options",
                "IntoIterator<Item = ComboboxOption>",
                "Filterable options",
            ),
            ("selected", "Option<usize>", "Selected option index"),
            ("query", "Cow<str>", "Live filter query string"),
            ("open", "bool", "Controls dropdown visibility"),
        ],
    },
    ComponentDoc {
        id: ComponentId::DatePicker,
        slug: "date-picker",
        name: "DatePicker",
        category: Category::FormControls,
        summary: "Trigger button displaying formatted date paired with a z-layered Calendar popover.",
        supports_control_matrix: false,
        import_path: "use eayui_components::DatePicker;",
        code_example: "DatePicker::new(2026, 6)\n    .selected_day(selected_day)\n    .open(is_open)\n    .on_toggle(ACT_TOGGLE)\n    .build(arena, theme)",
        props: &[
            ("year / month", "i32 / u32", "Calendar month context"),
            (
                "selected_day",
                "Option<u32>",
                "Selected day formatted on trigger",
            ),
            ("open", "bool", "Shows or hides the Calendar popover"),
        ],
    },
    ComponentDoc {
        id: ComponentId::FormField,
        slug: "form-field",
        name: "FormField",
        category: Category::FormControls,
        summary: "Structured form group combining Label, control node, helper description, and error state.",
        supports_control_matrix: false,
        import_path: "use eayui_components::FormField;",
        code_example: "FormField::new(\"Project Name\", input_node)\n    .required(true)\n    .description(\"Displayed across your EAY workspace.\")\n    .build(arena, theme)",
        props: &[
            ("label", "Cow<str>", "Field label"),
            ("control", "NodeId", "Any form control node"),
            (
                "description / error",
                "Cow<str>",
                "Helper copy and validation error",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::InputOtp,
        slug: "input-otp",
        name: "InputOtp",
        category: Category::FormControls,
        summary: "Multi-slot one-time passcode input with active slot focus ring and group separator.",
        supports_control_matrix: true,
        import_path: "use eayui_components::InputOtp;",
        code_example: "InputOtp::new(\"482910\", 6)\n    .separator_after(Some(3))\n    .size(ControlSize::Md)\n    .build(arena, theme)",
        props: &[
            (
                "value / slots",
                "Cow<str> / usize",
                "Current digits and slot count",
            ),
            (
                "separator_after",
                "Option<usize>",
                "Optional `-` divider position",
            ),
            (
                "size / state",
                "ControlSize / ControlState",
                "Slot size and focus/disabled state",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::Label,
        slug: "label",
        name: "Label",
        category: Category::FormControls,
        summary: "Accessible form label with medium Inter typography and optional required indicator.",
        supports_control_matrix: false,
        import_path: "use eayui_components::Label;",
        code_example: "Label::new(\"Email address\")\n    .required(true)\n    .build(arena, theme)",
        props: &[
            ("text", "Cow<str>", "Label text"),
            ("required", "bool", "Appends semantic danger `*`"),
            ("disabled", "bool", "Mutes foreground colour"),
        ],
    },
    // --- Extended Menus & Overlays ---
    ComponentDoc {
        id: ComponentId::AlertDialog,
        slug: "alert-dialog",
        name: "AlertDialog",
        category: Category::Overlays,
        summary: "High-emphasis confirmation dialog requiring an explicit Cancel or destructive Confirm action.",
        supports_control_matrix: false,
        import_path: "use eayui_components::AlertDialog;",
        code_example: "AlertDialog::new(\n    \"Delete workspace?\",\n    \"This action cannot be undone.\",\n    ACT_CANCEL,\n    ACT_CONFIRM,\n)\n.build(arena, theme)",
        props: &[
            (
                "title / description",
                "Cow<str>",
                "Confirmation heading and warning text",
            ),
            ("destructive", "bool", "Styles confirm button as Danger"),
            (
                "on_cancel / on_confirm",
                "ActionId",
                "Cancel and confirm actions",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::ContextMenu,
        slug: "context-menu",
        name: "ContextMenu",
        category: Category::Overlays,
        summary: "Contextual surface paired with a z-layered floating menu of actionable items.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{ContextMenu, MenuItem};",
        code_example: "ContextMenu::new(surface_node, items)\n    .open(is_open)\n    .on_dismiss(ACT_DISMISS)\n    .build(arena, theme)",
        props: &[
            ("surface", "NodeId", "Target surface node"),
            (
                "items",
                "IntoIterator<Item = MenuItem>",
                "Contextual actions & shortcuts",
            ),
            ("open", "bool", "Controls menu visibility"),
        ],
    },
    ComponentDoc {
        id: ComponentId::DropdownMenu,
        slug: "dropdown-menu",
        name: "DropdownMenu",
        category: Category::Overlays,
        summary: "Trigger button with z-layered floating menu of items, shortcuts, and destructive actions.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{DropdownMenu, MenuItem};",
        code_example: "DropdownMenu::new(\"Actions\", items)\n    .open(is_open)\n    .on_toggle(ACT_TOGGLE)\n    .on_dismiss(ACT_DISMISS)\n    .build(arena, theme)",
        props: &[
            ("trigger_label", "Cow<str>", "Button trigger text"),
            (
                "items",
                "IntoIterator<Item = MenuItem>",
                "Menu items with shortcuts",
            ),
            ("open", "bool", "Controls menu visibility"),
        ],
    },
    ComponentDoc {
        id: ComponentId::HoverCard,
        slug: "hover-card",
        name: "HoverCard",
        category: Category::Overlays,
        summary: "Rich preview card floating near a trigger element when hovered or toggled.",
        supports_control_matrix: false,
        import_path: "use eayui_components::HoverCard;",
        code_example: "HoverCard::new(trigger_node, preview_card)\n    .visible(is_visible)\n    .build(arena, theme)",
        props: &[
            (
                "trigger / content",
                "NodeId",
                "Anchor element and floating preview",
            ),
            ("visible", "bool", "Controls floating card visibility"),
            (
                "style",
                "PopoverStyle",
                "Override bg, border, width, radius",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::Menubar,
        slug: "menubar",
        name: "Menubar",
        category: Category::Navigation,
        summary: "Desktop-style horizontal menu bar (File, Edit, View) with active dropdown panels.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Menubar, MenubarMenu, MenuItem};",
        code_example: "Menubar::new(menus, active_menu)\n    .build(arena, theme)",
        props: &[
            (
                "menus",
                "IntoIterator<Item = MenubarMenu>",
                "Top-level menu definitions",
            ),
            (
                "active_menu",
                "Option<usize>",
                "Currently expanded menu index",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::NavigationMenu,
        slug: "navigation-menu",
        name: "NavigationMenu",
        category: Category::Navigation,
        summary: "Top-level horizontal navigation bar with active highlight and optional dropdown panel.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{NavigationMenu, NavMenuItem};",
        code_example: "NavigationMenu::new(items, Some(active))\n    .panel(panel_node)\n    .build(arena, theme)",
        props: &[
            (
                "items",
                "IntoIterator<Item = NavMenuItem>",
                "Top-level navigation links",
            ),
            ("active", "Option<usize>", "Active link index"),
            (
                "panel",
                "Option<NodeId>",
                "Optional floating dropdown content",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::Popover,
        slug: "popover",
        name: "Popover",
        category: Category::Overlays,
        summary: "Z-layered floating content panel anchored to a trigger with scrim dismissal.",
        supports_control_matrix: false,
        import_path: "use eayui_components::Popover;",
        code_example: "Popover::new(trigger_node, content_node)\n    .open(is_open)\n    .on_dismiss(ACT_DISMISS)\n    .build(arena, theme)",
        props: &[
            (
                "trigger / content",
                "NodeId",
                "Trigger element and popover body",
            ),
            ("open", "bool", "Controls popover visibility"),
            ("on_dismiss", "ActionId", "Scrim click dismissal action"),
        ],
    },
    // --- Extended Layout & Navigation ---
    ComponentDoc {
        id: ComponentId::AspectRatio,
        slug: "aspect-ratio",
        name: "AspectRatio",
        category: Category::Navigation,
        summary: "Container enforcing a fixed width/height ratio (such as 16:9 or 4:3) with clipping.",
        supports_control_matrix: false,
        import_path: "use eayui_components::AspectRatio;",
        code_example: "AspectRatio::new(320.0, 16.0 / 9.0, media_node)\n    .build(arena, theme)",
        props: &[
            (
                "width / ratio",
                "f32",
                "Logical width and width/height aspect ratio",
            ),
            ("child", "NodeId", "Centered clipped child content"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Collapsible,
        slug: "collapsible",
        name: "Collapsible",
        category: Category::Navigation,
        summary: "Single expandable/collapsible disclosure container with header trigger and body slot.",
        supports_control_matrix: false,
        import_path: "use eayui_components::Collapsible;",
        code_example: "Collapsible::new(\"@eay-core starred 3 crates\", open, ACT_TOGGLE)\n    .body(content_node)\n    .build(arena, theme)",
        props: &[
            ("title", "Cow<str>", "Header label"),
            ("open", "bool", "Controls body visibility"),
            ("on_toggle", "ActionId", "Toggle button action"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Pagination,
        slug: "pagination",
        name: "Pagination",
        category: Category::Navigation,
        summary: "Page navigation bar with Previous, clamped numbered page buttons, and Next.",
        supports_control_matrix: false,
        import_path: "use eayui_components::Pagination;",
        code_example: "Pagination::new(page, 10, ACT_PREV, ACT_NEXT, ACT_PAGE_BASE)\n    .build(arena, theme)",
        props: &[
            (
                "current / total",
                "usize",
                "1-based active page and total page count",
            ),
            (
                "on_prev / on_next",
                "ActionId",
                "Step backward / forward actions",
            ),
            ("on_page_base", "ActionId", "Dispatches base + (page - 1)"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Resizable,
        slug: "resizable",
        name: "Resizable",
        category: Category::Navigation,
        summary: "Two-pane split container with smoothly animated ratio divider handle.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Resizable, ResizableDirection};",
        code_example: "Resizable::new(420.0, 160.0, ratio, left_node, right_node)\n    .on_step_split(ACT_STEP_SPLIT)\n    .build(arena, theme)",
        props: &[
            (
                "direction",
                "ResizableDirection",
                "Horizontal or Vertical split",
            ),
            ("ratio", "f32", "Primary pane ratio (0.15..=0.85, animated)"),
            (
                "on_step_split",
                "ActionId",
                "Action triggered on handle click",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::ScrollArea,
        slug: "scroll-area",
        name: "ScrollArea",
        category: Category::Navigation,
        summary: "Bordered scrollable viewport with persistent ScrollId offset and scissor clipping.",
        supports_control_matrix: false,
        import_path: "use eayui_components::ScrollArea;",
        code_example: "ScrollArea::new(SCROLL_ID, 180.0)\n    .children(rows)\n    .build(arena, theme)",
        props: &[
            ("scroll_id", "ScrollId", "Persistent arena scroll key"),
            ("height / width", "f32", "Viewport dimensions"),
            (
                "children",
                "IntoIterator<Item = NodeId>",
                "Scrollable inner nodes",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::Sidebar,
        slug: "sidebar",
        name: "Sidebar",
        category: Category::Navigation,
        summary: "Structured application sidebar with header, grouped navigation links, and footer.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Sidebar, SidebarGroup, SidebarItem};",
        code_example: "Sidebar::new(groups)\n    .width(220.0)\n    .header(brand_node)\n    .build(arena, theme)",
        props: &[
            (
                "groups",
                "IntoIterator<Item = SidebarGroup>",
                "Titled link groups",
            ),
            ("width", "f32", "Logical sidebar width"),
            (
                "header / footer",
                "Option<NodeId>",
                "Optional top & bottom slots",
            ),
        ],
    },
    // --- Visuals & Charts ---
    ComponentDoc {
        id: ComponentId::Carousel,
        slug: "carousel",
        name: "Carousel",
        category: Category::DataDisplay,
        summary: "Smooth 120 FPS spring-animated carousel with swipe/drag scrubbing, multi-item basis sizing, custom spacing, vertical orientation, autoplay, RTL, and CarouselApi.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Carousel, CarouselApi, CarouselAlign, CarouselDirection, CarouselItem, CarouselOptions, CarouselOrientation};",
        code_example: "Carousel::new(slides, active_slide, ACT_PREV, ACT_NEXT)\n    .size(340.0, 180.0)\n    .basis(1.0 / 3.0)\n    .spacing(16.0)\n    .loop_slides(true)\n    .on_select_dot(ACT_DOT_BASE)\n    .on_scrub(ACT_SCRUB)\n    .build(arena, theme)",
        props: &[
            (
                "slides / CarouselItem",
                "IntoIterator<Item = NodeId>",
                "Ordered slide nodes laid out along a hardware-clipped spring-animated track",
            ),
            (
                "basis",
                "f32 (0.2..=1.0)",
                "Viewport fraction per slide (1.0 = full, 0.5 = basis-1/2, 1.0/3.0 = basis-1/3)",
            ),
            (
                "spacing",
                "f32",
                "Gap in logical pixels between adjacent slides (mirrors pl-4 / -ml-4)",
            ),
            (
                "orientation",
                "CarouselOrientation (Horizontal | Vertical)",
                "Switches slide track axis and circular navigation chevrons",
            ),
            (
                "options / loop_slides / align",
                "CarouselOptions / bool / CarouselAlign",
                "Loop wrap-around and Start / Center / End snap alignment",
            ),
            (
                "direction",
                "CarouselDirection (Ltr | Rtl)",
                "Mirrors slide order and rotates navigation arrows for RTL scrolling",
            ),
            (
                "autoplay",
                "(delay_secs: f32, paused: bool)",
                "Built-in timed autoplay plugin with live animated progress bar",
            ),
            (
                "on_scrub / on_select_dot",
                "ActionId",
                "Interactive pointer drag scrubbing across the stage and clickable animated dots",
            ),
            (
                "CarouselApi",
                "Stateful Controller",
                "selected_snap(), snap_count(), can_scroll_prev/next(), scroll_prev/next/to(), scrub_ratio()",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::Chart,
        slug: "chart",
        name: "Chart",
        category: Category::DataDisplay,
        summary: "Pure-GPU Bar and Sparkline chart rendered with instanced SDF rectangles.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Chart, ChartKind, ChartPoint};",
        code_example: "Chart::new([\n    ChartPoint::new(\"Jan\", 186.0),\n    ChartPoint::new(\"Feb\", 305.0),\n    ChartPoint::new(\"Mar\", 237.0),\n])\n.title(\"Monthly Active Users\")\n.build(arena, theme)",
        props: &[
            (
                "points",
                "IntoIterator<Item = ChartPoint>",
                "Labeled numeric data points",
            ),
            ("kind", "ChartKind", "Bar (default) or Sparkline"),
            ("size", "(f32, f32)", "Logical plot width and height"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Toggle,
        slug: "toggle",
        name: "Toggle",
        category: Category::FormControls,
        summary: "Two-state pressable toggle button (Default & Outline variants with optional icon).",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Toggle, ToggleVariant};",
        code_example: "Toggle::new(\"Bold\", pressed)\n    .variant(ToggleVariant::Outline)\n    .on_click(ACT_TOGGLE)\n    .build(arena, theme)",
        props: &[
            ("pressed", "bool", "Active pressed state"),
            ("variant", "ToggleVariant", "Default or Outline"),
            ("icon", "IconKind", "Optional leading GPU icon"),
        ],
    },
    ComponentDoc {
        id: ComponentId::ToggleGroup,
        slug: "toggle-group",
        name: "Toggle Group",
        category: Category::FormControls,
        summary: "Segmented toggle button group for 2–7 mutually exclusive or multi-select options.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{ToggleGroup, ToggleGroupItem};",
        code_example: "ToggleGroup::new([\n    ToggleGroupItem::new(\"Day\", true, 1),\n    ToggleGroupItem::new(\"Week\", false, 2),\n    ToggleGroupItem::new(\"Month\", false, 3),\n])\n.build(arena, theme)",
        props: &[
            (
                "items",
                "IntoIterator<Item = ToggleGroupItem>",
                "Toggle options",
            ),
            ("size", "ControlSize", "Sm, Md, or Lg density"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Drawer,
        slug: "drawer",
        name: "Drawer",
        category: Category::Overlays,
        summary: "Bottom-anchored sheet with drag handle pill, description, and action footer.",
        supports_control_matrix: false,
        import_path: "use eayui_components::Drawer;",
        code_example: "Drawer::new(\"Move Goal\", ACT_DISMISS)\n    .description(\"Set your daily activity target.\")\n    .build(arena, theme)",
        props: &[
            ("title", "Into<Cow<str>>", "Drawer heading"),
            ("description", "Into<Cow<str>>", "Optional subtitle"),
            (
                "footer_actions",
                "IntoIterator<Item = NodeId>",
                "Action buttons",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::Sonner,
        slug: "sonner",
        name: "Sonner",
        category: Category::Overlays,
        summary: "Stacked multi-toast notification queue with semantic tone dots and inline action buttons.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Sonner, SonnerItem, ToastTone};",
        code_example: "Sonner::new([\n    SonnerItem::new(\"Release published\")\n        .description(\"eayui v0.8.0 pushed to main\")\n        .tone(ToastTone::Success)\n        .action(\"Undo\", ACT_UNDO),\n])\n.build(arena, theme)",
        props: &[
            (
                "items",
                "IntoIterator<Item = SonnerItem>",
                "Stacked notifications",
            ),
            ("width", "f32", "Queue width in logical pixels"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Table,
        slug: "table",
        name: "Table",
        category: Category::DataDisplay,
        summary: "Lightweight semantic table primitive with header row, hoverable rows, and caption.",
        supports_control_matrix: false,
        import_path: "use eayui_components::Table;",
        code_example: "Table::new(\n    [\"Invoice\", \"Status\", \"Amount\"],\n    [[\"INV-001\", \"Paid\", \"$250.00\"]],\n)\n.caption(\"Recent invoices\")\n.build(arena, theme)",
        props: &[
            ("headers", "IntoIterator", "Column header strings"),
            ("rows", "IntoIterator", "Row cell strings"),
            ("caption", "Into<Cow<str>>", "Optional muted caption"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Spinner,
        slug: "spinner",
        name: "Spinner",
        category: Category::Overlays,
        summary: "Animated 6-dot orbiting GPU loading spinner for buttons, cards, and async views.",
        supports_control_matrix: false,
        import_path: "use eayui_components::Spinner;",
        code_example: "Spinner::new().size(20.0).build(arena, theme)",
        props: &[
            ("size", "f32", "Diameter in logical pixels"),
            ("color", "Rgba", "Optional colour override"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Empty,
        slug: "empty",
        name: "Empty",
        category: Category::DataDisplay,
        summary: "Structured empty-state card with framed icon emblem, description, and CTA buttons.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Empty, IconKind};",
        code_example: "Empty::new(\"No projects yet\")\n    .description(\"Create a project to get started.\")\n    .icon(IconKind::Plus)\n    .build(arena, theme)",
        props: &[
            ("title", "Into<Cow<str>>", "Primary heading"),
            ("description", "Into<Cow<str>>", "Helper subtitle"),
            ("actions", "IntoIterator<Item = NodeId>", "Action buttons"),
        ],
    },
    ComponentDoc {
        id: ComponentId::InputGroup,
        slug: "input-group",
        name: "Input Group",
        category: Category::FormControls,
        summary: "Composable input container pairing leading text/icon addons with trailing buttons or Kbd.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{InputGroup, TextInput, Kbd};",
        code_example: "let input = TextInput::new(\"eayui.dev\").build(arena, theme);\nInputGroup::new(input)\n    .leading_text(\"https://\")\n    .trailing(Kbd::new(\"Enter\").build(arena, theme))\n    .build(arena, theme)",
        props: &[
            ("leading_text", "Into<Cow<str>>", "Prefix text addon"),
            ("leading_icon", "IconKind", "Prefix GPU icon"),
            ("trailing", "NodeId", "Trailing button/Kbd node"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Kbd,
        slug: "kbd",
        name: "Kbd",
        category: Category::DataDisplay,
        summary: "Monospace keyboard shortcut keycap badge for command bars and menus.",
        supports_control_matrix: false,
        import_path: "use eayui_components::Kbd;",
        code_example: "Kbd::new(\"Cmd+K\").build(arena, theme)",
        props: &[("label", "Into<Cow<str>>", "Shortcut key text")],
    },
    ComponentDoc {
        id: ComponentId::Navbar,
        slug: "navbar",
        name: "Navbar",
        category: Category::Navigation,
        summary: "Top application header bar with sidebar collapse toggle, left/center/right slots, and NavbarStyle.",
        supports_control_matrix: false,
        import_path: "use eayui_components::Navbar;",
        code_example: "Navbar::new()\n    .on_toggle_sidebar(ACT_TOGGLE)\n    .left([crumb])\n    .right([cta])\n    .build(arena, theme)",
        props: &[
            ("on_toggle_sidebar", "ActionId", "Leading collapse button"),
            (
                "left / center / right",
                "IntoIterator<Item = NodeId>",
                "Slot contents",
            ),
            ("style", "NavbarStyle", "Per-instance style overrides"),
        ],
    },
    ComponentDoc {
        id: ComponentId::UserTile,
        slug: "user-tile",
        name: "User Tile",
        category: Category::DataDisplay,
        summary: "Sidebar/header user profile tile pairing Avatar, status dot, display name, email, and compact mode.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{UserTile, AvatarStatus};",
        code_example: "UserTile::new(\"shadcn\")\n    .subtitle(\"m@example.com\")\n    .status(AvatarStatus::Online)\n    .build(arena, theme)",
        props: &[
            (
                "name / subtitle",
                "Into<Cow<str>>",
                "Display name & email/role",
            ),
            ("compact", "bool", "Avatar-only mode for collapsed sidebar"),
            ("status", "AvatarStatus", "Presence dot"),
        ],
    },
    ComponentDoc {
        id: ComponentId::LayoutGrid,
        slug: "layout-grid",
        name: "Layout Grid",
        category: Category::Navigation,
        summary: "Equal-width multi-column GPU layout grid with fixed or responsive auto-breakpoint columns.",
        supports_control_matrix: false,
        import_path: "use eayui_components::LayoutGrid;",
        code_example: "LayoutGrid::responsive(viewport_w, 220.0, 3, cards)\n    .gap(theme.space.md)\n    .build(arena, theme)",
        props: &[
            ("columns", "usize", "Fixed or responsive column count"),
            ("gap", "f32", "Uniform row/column gap"),
        ],
    },
    ComponentDoc {
        id: ComponentId::AppShell,
        slug: "app-shell",
        name: "App Shell",
        category: Category::Navigation,
        summary: "Full workspace layout frame combining Sidebar, Navbar, and main content area.",
        supports_control_matrix: false,
        import_path: "use eayui_components::AppShell;",
        code_example: "AppShell::new(sidebar, navbar, content).build(arena, theme)",
        props: &[
            (
                "sidebar / navbar / content",
                "NodeId",
                "Pre-built shell slots",
            ),
            ("content_padding", "f32", "Inner content padding"),
        ],
    },
    ComponentDoc {
        id: ComponentId::ChatMessage,
        slug: "chat-message",
        name: "Chat Message",
        category: Category::DataDisplay,
        summary: "AI & messaging suite: ChatMessage, ChatBubble (with spawn animation), Attachment, and ChatMarker.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{ChatMessage, ChatRole, ChatMarker, Attachment};",
        code_example: "ChatMessage::new(\"Antigravity\", \"Build succeeded!\", ChatRole::Assistant)\n    .timestamp(\"18:05\")\n    .id(1)\n    .build(arena, theme)",
        props: &[
            ("role", "ChatRole", "User, Assistant, or System"),
            (
                "attachments",
                "IntoIterator<Item = NodeId>",
                "Attachment chips",
            ),
            ("id", "u64", "Spawn entrance animation ID"),
        ],
    },
    ComponentDoc {
        id: ComponentId::InputPrompt,
        slug: "input-prompt",
        name: "Input Prompt",
        category: Category::FormControls,
        summary: "AI prompt composer with attachment chips, model badge, attach button, and send action.",
        supports_control_matrix: false,
        import_path: "use eayui_components::InputPrompt;",
        code_example: "InputPrompt::new(\"\", ACT_SEND)\n    .model_badge(\"eayui-gpu\")\n    .on_attach(ACT_ATTACH)\n    .build(arena, theme)",
        props: &[
            ("value / placeholder", "Into<Cow<str>>", "Prompt text"),
            ("model_badge", "Into<Cow<str>>", "Active model label"),
            ("on_send / on_attach", "ActionId", "Composer actions"),
        ],
    },
    ComponentDoc {
        id: ComponentId::ButtonGroup,
        slug: "button-group",
        name: "Button Group",
        category: Category::FormControls,
        summary: "Joined horizontal button strip sharing a unified outer border and hairline dividers.",
        supports_control_matrix: false,
        import_path: "use eayui_components::ButtonGroup;",
        code_example: "ButtonGroup::new([btn_left, btn_mid, btn_right]).build(arena, theme)",
        props: &[(
            "buttons",
            "IntoIterator<Item = NodeId>",
            "Joined button nodes",
        )],
    },
    ComponentDoc {
        id: ComponentId::Chips,
        slug: "chips",
        name: "Chips",
        category: Category::FormControls,
        summary: "Row of selectable and removable filter tag pills.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Chips, ChipItem};",
        code_example: "Chips::new([\n    ChipItem::new(\"Rust\", true).on_remove(ACT_RM),\n    ChipItem::new(\"WGPU\", false),\n])\n.build(arena, theme)",
        props: &[("items", "IntoIterator<Item = ChipItem>", "Chip items")],
    },
    ComponentDoc {
        id: ComponentId::Status,
        slug: "status",
        name: "Status",
        category: Category::Overlays,
        summary: "Live operational health pill with animated pulsing dot (Online, Building, Degraded, Offline).",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Status, StatusKind};",
        code_example: "Status::new(\"All systems operational\", StatusKind::Online).build(arena, theme)",
        props: &[
            ("kind", "StatusKind", "Online, Building, Degraded, Offline"),
            ("pulse", "bool", "Live pulsing dot animation"),
        ],
    },
    ComponentDoc {
        id: ComponentId::MultiSelect,
        slug: "multi-select",
        name: "Multi Select",
        category: Category::FormControls,
        summary: "Multi-choice dropdown displaying selected chips in its trigger with checkmarked options.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{MultiSelect, MultiSelectOption};",
        code_example: "MultiSelect::new([\n    MultiSelectOption::new(\"Metal\", true, 1),\n    MultiSelectOption::new(\"Vulkan\", false, 2),\n], open, ACT_TOGGLE)\n.build(arena, theme)",
        props: &[
            (
                "options",
                "IntoIterator<Item = MultiSelectOption>",
                "Toggleable items",
            ),
            ("open", "bool", "Dropdown open state"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Dropzone,
        slug: "dropzone",
        name: "Dropzone",
        category: Category::FormControls,
        summary: "File upload drop target card with icon emblem, format hint, and browse CTA.",
        supports_control_matrix: false,
        import_path: "use eayui_components::Dropzone;",
        code_example: "Dropzone::new(\"Drop assets or WGSL shaders here\", ACT_BROWSE).build(arena, theme)",
        props: &[
            (
                "title / subtitle",
                "Into<Cow<str>>",
                "Prompt & format hints",
            ),
            ("on_browse", "ActionId", "Click/browse action"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Toolbar,
        slug: "toolbar",
        name: "Toolbar",
        category: Category::Navigation,
        summary: "Elevated horizontal action bar grouping buttons, toggles, separators, and Kbd hints.",
        supports_control_matrix: false,
        import_path: "use eayui_components::Toolbar;",
        code_example: "Toolbar::new([toggle_group, sep, action_btn]).build(arena, theme)",
        props: &[("items", "IntoIterator<Item = NodeId>", "Toolbar controls")],
    },
    ComponentDoc {
        id: ComponentId::Animate,
        slug: "animate",
        name: "Animate",
        category: Category::Navigation,
        summary: "GPU entrance animation wrapper with cubic ease-out opacity & slide presets (Fade, SlideUp, SlideDown, SlideLeft, SlideRight, Pop).",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Animate, AnimatePreset};",
        code_example: "Animate::new(1, card_node)\n    .preset(AnimatePreset::SlideUp)\n    .delay_ms(40)\n    .duration_ms(320)\n    .build(arena)",
        props: &[
            (
                "preset",
                "AnimatePreset",
                "Fade, SlideUp, SlideDown, SlideLeft, SlideRight, Pop",
            ),
            (
                "delay_ms / duration_ms",
                "u32",
                "Entrance delay & duration in ms",
            ),
            ("distance", "f32", "Slide travel distance in px"),
        ],
    },
    ComponentDoc {
        id: ComponentId::AnimateGroup,
        slug: "animate-group",
        name: "Animate Group",
        category: Category::Navigation,
        summary: "Staggered multi-child GPU entrance container that glides children in sequentially at 120 FPS.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{AnimateGroup, AnimatePreset};",
        code_example: "AnimateGroup::new(1, [card1, card2, card3])\n    .preset(AnimatePreset::SlideUp)\n    .stagger_ms(60)\n    .duration_ms(320)\n    .build(arena)",
        props: &[
            ("preset", "AnimatePreset", "Motion preset for all children"),
            ("stagger_ms", "u32", "Delay between consecutive children"),
            (
                "row / gap",
                "f32",
                "Horizontal or vertical staggered layout",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::Sheet,
        slug: "sheet",
        name: "Sheet",
        category: Category::Overlays,
        summary: "Edge-anchored slide-over overlay supporting Left, Right, Top, and Bottom edges with backdrop dismissal.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Sheet, SheetSide};",
        code_example: "Sheet::new(\"Workspace Settings\", ACT_CLOSE_SHEET)\n    .side(SheetSide::Right)\n    .description(\"Configure renderer and theme preferences.\")\n    .child(body_node)\n    .footer_actions([cancel_btn, save_btn])\n    .build(arena, theme)",
        props: &[
            ("side", "SheetSide", "Left, Right (default), Top, or Bottom"),
            ("extent", "f32", "Width (Left/Right) or height (Top/Bottom)"),
            ("on_dismiss", "ActionId", "Dispatched on scrim or close button"),
            ("style", "SheetStyle", "Override bg, border, scrim_bg, extent"),
        ],
    },
    ComponentDoc {
        id: ComponentId::CodeBlock,
        slug: "code-block",
        name: "Code Block",
        category: Category::DataDisplay,
        summary: "Monospace code viewer with filename/language header, line numbers, and copy confirmation state.",
        supports_control_matrix: false,
        import_path: "use eayui_components::CodeBlock;",
        code_example: "CodeBlock::new(\"fn main() {\\n    eayui_docs::run().unwrap();\\n}\")\n    .filename(\"src/main.rs\")\n    .language(\"rust\")\n    .copied(is_copied)\n    .on_copy(ACT_COPY)\n    .build(arena, theme)",
        props: &[
            ("filename / language", "Cow<str>", "Header file label and badge"),
            ("line_numbers", "bool", "Toggle left gutter line numbers"),
            ("copied / on_copy", "bool / ActionId", "Copy button state & action"),
            ("style", "CodeBlockStyle", "Override bg, header_bg, border, radius"),
        ],
    },
    ComponentDoc {
        id: ComponentId::TreeView,
        slug: "tree-view",
        name: "Tree View",
        category: Category::Navigation,
        summary: "Collapsible hierarchical file and outline explorer with depth indentation, chevrons, GPU icons, and badges.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{TreeNode, TreeView};",
        code_example: "TreeView::new([\n    TreeNode::branch(\"crates\", true, ACT_TOGGLE_CRATES, [\n        TreeNode::leaf(\"lib.rs\", ACT_SELECT_LIB).selected(true).badge(\"rs\"),\n    ]),\n])\n.build(arena, theme)",
        props: &[
            ("nodes", "IntoIterator<Item = TreeNode>", "Root tree nodes"),
            ("expanded / selected", "bool", "Per-node expansion and selection"),
            ("icon / badge", "Option<IconKind> / Cow<str>", "Optional custom icon and tag"),
            ("style", "TreeViewStyle", "Override bg, border, active_bg, indent"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Steps,
        slug: "steps",
        name: "Steps",
        category: Category::Navigation,
        summary: "Horizontal or vertical multi-step progress tracker for onboarding wizards and deployment pipelines.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{StepItem, StepStatus, Steps, StepsOrientation};",
        code_example: "Steps::new([\n    StepItem::new(\"Configure\", StepStatus::Completed).on_click(ACT_STEP_0),\n    StepItem::new(\"Compile\", StepStatus::Current).on_click(ACT_STEP_1),\n    StepItem::new(\"Publish\", StepStatus::Upcoming).on_click(ACT_STEP_2),\n])\n.orientation(StepsOrientation::Horizontal)\n.build(arena, theme)",
        props: &[
            ("items", "IntoIterator<Item = StepItem>", "Ordered pipeline stages"),
            ("status", "StepStatus", "Completed, Current, Upcoming, Error"),
            ("orientation", "StepsOrientation", "Horizontal or Vertical"),
            ("style", "StepsStyle", "Override active_bg, active_fg, track_color"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Timeline,
        slug: "timeline",
        name: "Timeline",
        category: Category::DataDisplay,
        summary: "Vertical chronological activity feed with semantic status dots, spine connector, timestamps, and badges.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Timeline, TimelineItem, TimelineStatus};",
        code_example: "Timeline::new([\n    TimelineItem::new(\"WASM build succeeded\", \"Just now\")\n        .status(TimelineStatus::Completed)\n        .badge(\"v0.10\"),\n    TimelineItem::new(\"GPU shader cache warmed\", \"2m ago\")\n        .status(TimelineStatus::Active),\n])\n.build(arena, theme)",
        props: &[
            ("items", "IntoIterator<Item = TimelineItem>", "Chronological events"),
            ("status", "TimelineStatus", "Neutral, Completed, Active, Warning, Danger"),
            ("badge", "Option<Cow<str>>", "Optional status pill beside title"),
            ("style", "TimelineStyle", "Override line_color, gap"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Rating,
        slug: "rating",
        name: "Rating",
        category: Category::FormControls,
        summary: "Interactive GPU star rating control with Sm/Md/Lg sizing, numeric readout, and read-only mode.",
        supports_control_matrix: true,
        import_path: "use eayui_components::{ControlSize, Rating};",
        code_example: "Rating::new(rating, 5)\n    .label(\"Engine Rating\")\n    .size(ControlSize::Md)\n    .on_select_base(ACT_RATING_BASE)\n    .build(arena, theme)",
        props: &[
            ("value / max", "usize", "Filled star count and maximum stars"),
            ("size", "ControlSize", "Sm (14px), Md (18px), Lg (24px)"),
            ("read_only", "bool", "Disables click interaction"),
            ("on_select_base", "ActionId", "Dispatches base + star_index"),
        ],
    },
    ComponentDoc {
        id: ComponentId::ColorPicker,
        slug: "color-picker",
        name: "Color Picker",
        category: Category::FormControls,
        summary: "Curated swatch colour picker with active checkmark ring, live swatch preview, and uppercase #RRGGBB hex readout.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{ColorPicker, ColorSwatch};",
        code_example: "ColorPicker::new(\n    [\n        ColorSwatch::new(\"Cobalt\", Rgba::hex(0x3B82F6)),\n        ColorSwatch::new(\"Emerald\", Rgba::hex(0x10B981)),\n    ],\n    selected,\n    ACT_COLOR_BASE,\n)\n.label(\"Accent Swatch\")\n.build(arena, theme)",
        props: &[
            ("swatches", "IntoIterator<Item = ColorSwatch>", "Selectable named colours"),
            ("selected", "usize", "Currently active swatch index"),
            ("on_select_base", "ActionId", "Dispatches base + swatch_index"),
            ("style", "ColorPickerStyle", "Override bg, border, swatch_size"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Meter,
        slug: "meter",
        name: "Meter",
        category: Category::DataDisplay,
        summary: "Threshold-aware resource usage gauge (CPU, VRAM, Disk) with continuous or segmented tracks and automatic warning/danger coloring.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Meter, MeterTone};",
        code_example: "Meter::new(\"GPU VRAM\", 5.8, 8.0)\n    .unit(\"GB\")\n    .segments(10)\n    .tone(MeterTone::Auto)\n    .build(arena, theme)",
        props: &[
            ("value / max", "f32", "Current measurement and capacity"),
            ("unit", "Option<Cow<str>>", "Optional suffix (e.g. GB, %, ms)"),
            ("segments", "Option<usize>", "Optional discrete cell count (2..=24)"),
            ("tone", "MeterTone", "Auto, Neutral, Accent, Success, Warning, Danger"),
        ],
    },
    ComponentDoc {
        id: ComponentId::InteractiveTabs,
        slug: "interactive-tabs",
        name: "Interactive Tabs",
        category: Category::Navigation,
        summary: "Full-featured tab widget with Underline, Pill, and Enclosed variants, GPU icons, badges, closable tabs, trailing slot, and integrated active panel.",
        supports_control_matrix: true,
        import_path: "use eayui_components::{IconKind, InteractiveTabItem, InteractiveTabs, TabVariant};",
        code_example: "InteractiveTabs::new(\n    [\n        InteractiveTabItem::new(\"Overview\", ACT_TAB_0)\n            .icon(IconKind::Grid)\n            .badge(\"3\")\n            .panel(overview_panel),\n        InteractiveTabItem::new(\"Shaders\", ACT_TAB_1)\n            .icon(IconKind::Sparkles)\n            .on_close(ACT_CLOSE_1)\n            .panel(shaders_panel),\n    ],\n    active_index,\n)\n.variant(TabVariant::Underline)\n.build(arena, theme)",
        props: &[
            ("variant", "TabVariant", "Underline (default), Pill, or Enclosed"),
            ("items", "IntoIterator<Item = InteractiveTabItem>", "Tabs with icon, badge, disabled, on_close, panel"),
            ("size / full_width", "ControlSize / bool", "Sm, Md, Lg sizing and equal-width distribution"),
            ("trailing", "Option<NodeId>", "Optional right-aligned slot (e.g. '+' button)"),
            ("style", "InteractiveTabsStyle", "Override strip_bg, active_bg, indicator_color, panel_bg"),
        ],
    },
    ComponentDoc {
        id: ComponentId::ModalDialog,
        slug: "modal-dialog",
        name: "Modal Dialog",
        category: Category::Overlays,
        summary: "Sized, tone-aware modal dialog overlay with Sm/Md/Lg/Xl widths, header icon emblem & badge, scrollable body slot, split footer, and configurable scrim dismissal.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{DialogSize, DialogTone, IconKind, ModalDialog};",
        code_example: "ModalDialog::new(\"Deploy Release\", ACT_CLOSE_DIALOG)\n    .description(\"Publish Pure Rust WASM bundle to production.\")\n    .size(DialogSize::Md)\n    .tone(DialogTone::Info)\n    .icon(IconKind::Info)\n    .badge(\"v0.11\")\n    .child(body_node)\n    .footer_left(hint_node)\n    .footer_actions([cancel_btn, confirm_btn])\n    .build(arena, theme)",
        props: &[
            ("size", "DialogSize", "Sm (380px), Md (480px), Lg (620px), Xl (760px)"),
            ("tone", "DialogTone", "Neutral, Info, Warning, or Destructive emphasis"),
            ("icon / badge", "Option<IconKind> / Cow<str>", "Header icon emblem and status badge"),
            ("dismiss_on_scrim", "bool", "Controls whether clicking backdrop dismisses dialog"),
            ("scroll_body / footer_left", "ScrollId / NodeId", "Scrollable body height and split footer slot"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Typeset,
        slug: "typeset",
        name: "Typeset",
        category: Category::DataDisplay,
        summary: "Pure Rust typographic rhythm and streaming-safe Markdown prose renderer driven by size, leading, flow, and theme tokens.",
        supports_control_matrix: false,
        import_path: "use eayui_components::{Typeset, TypesetConfig, TypesetPreset};",
        code_example: "Typeset::markdown(\"# Hello\\n\\nStyled prose with **rhythm**.\")\n    .config(\n        TypesetConfig::docs()\n            .with_size(15.0)\n            .with_leading(1.75)\n            .with_flow(1.25),\n    )\n    .build(arena, theme)",
        props: &[
            ("markdown / blocks", "&str / IntoIterator<Item = TypesetBlock>", "Raw Markdown source or structured blocks"),
            ("preset", "TypesetPreset", "Docs, Chat, Reading, Compact, or Large"),
            ("size / leading / flow", "f32", "Base font size (px), line-height multiplier, block rhythm (em)"),
            ("measure", "Option<f32>", "Optional max reading width in logical pixels"),
            ("not_typeset", "NodeId", "Escape hatch embedding untouched eayui widgets inside prose"),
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
    fn catalog_should_cover_all_83_components_with_unique_slugs() {
        assert_eq!(COMPONENTS.len(), 83);
        let mut slugs: Vec<&str> = COMPONENTS.iter().map(|c| c.slug).collect();
        slugs.sort_unstable();
        slugs.dedup();
        assert_eq!(slugs.len(), 83);
    }
}
