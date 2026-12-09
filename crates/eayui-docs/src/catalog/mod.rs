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
mod data_display;
mod extended;
mod form;
mod nav_overlays;
mod visuals_a;
mod visuals_b;

const fn build_components() -> [ComponentDoc; 83] {
    let groups: [&[ComponentDoc]; 6] = [
        form::DOCS,
        nav_overlays::DOCS,
        data_display::DOCS,
        extended::DOCS,
        visuals_a::DOCS,
        visuals_b::DOCS,
    ];
    let mut out = [form::DOCS[0]; 83];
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
    assert!(dst == 83, "COMPONENTS count mismatch");
    out
}

/// Complete ordered catalog of all 83 documented `eayui-components`.
pub const COMPONENTS: [ComponentDoc; 83] = build_components();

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
