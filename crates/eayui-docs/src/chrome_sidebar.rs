//! Left documentation sidebar with section icons and active rails.

use crate::catalog::{COMPONENTS, Category, ComponentId};
use crate::{
    ACT_NAV_BENCHMARKS, ACT_NAV_COMPONENTS, ACT_NAV_DOCS, ACT_NAV_HOME, ACT_NAV_MOTION,
    ACT_NAV_THEMES, ACT_NAV_TYPESET, ACT_SELECT_COMPONENT_BASE, ACT_SIDEBAR_SECTION_BASE, DocsApp,
    Route, SCROLL_SIDEBAR,
};
use eayui_components::{Icon, IconKind};
use eayui_core::{ActionId, EayTheme, NodeId, UiArena, div, text, text_medium, text_semibold};

impl DocsApp {
    /// Renders the left documentation sidebar with iconed category groups.
    pub(crate) fn render_left_sidebar(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let mut nodes = Vec::new();

        let gs_open = self.sidebar_sections_open[0];
        nodes.push(section_header(
            arena,
            t,
            "Getting Started",
            IconKind::Sparkles,
            gs_open,
            ACT_SIDEBAR_SECTION_BASE,
        ));
        if let Some(gs_box) = arena.collapsible_box(0xD0C5_5EC0_0000_0000, gs_open, |arena| {
            let items = [
                sidebar_link(
                    arena,
                    t,
                    "Overview",
                    IconKind::Grid,
                    self.route == Route::Home,
                    ACT_NAV_HOME,
                ),
                sidebar_link(
                    arena,
                    t,
                    "Introduction",
                    IconKind::File,
                    self.route == Route::Docs,
                    ACT_NAV_DOCS,
                ),
                sidebar_link(
                    arena,
                    t,
                    &format!("All Components ({})", COMPONENTS.len()),
                    IconKind::Menu,
                    self.route == Route::ComponentsIndex,
                    ACT_NAV_COMPONENTS,
                ),
                sidebar_link(
                    arena,
                    t,
                    "Typeset",
                    IconKind::File,
                    self.route == Route::Typeset,
                    ACT_NAV_TYPESET,
                ),
                sidebar_link(
                    arena,
                    t,
                    "Motion & Transitions",
                    IconKind::Sparkles,
                    self.route == Route::Motion,
                    ACT_NAV_MOTION,
                ),
                sidebar_link(
                    arena,
                    t,
                    "Theming",
                    IconKind::Settings,
                    self.route == Route::Themes,
                    ACT_NAV_THEMES,
                ),
                sidebar_link(
                    arena,
                    t,
                    "Benchmarks",
                    IconKind::HardDrive,
                    self.route == Route::Benchmarks,
                    ACT_NAV_BENCHMARKS,
                ),
            ];
            div().col().w_full().gap(2.0).children(items).build(arena)
        }) {
            nodes.push(gs_box);
        }

        let ai_sec_idx = Category::ALL.len() + 1;
        let ai_open = self.sidebar_sections_open[ai_sec_idx] || self.route == Route::Ai;
        nodes.push(section_header(
            arena,
            t,
            "AI Components",
            IconKind::Sparkles,
            ai_open,
            ACT_SIDEBAR_SECTION_BASE + ai_sec_idx as u64,
        ));
        if let Some(ai_box) = arena.collapsible_box(
            0xD0C5_5EC0_0000_0000 + ai_sec_idx as u64,
            ai_open,
            |arena| self.render_ai_sidebar_links(arena),
        ) {
            nodes.push(ai_box);
        }

        for (cat_idx, cat) in Category::ALL.into_iter().enumerate() {
            let sec_idx = cat_idx + 1;
            let is_open = self.sidebar_sections_open[sec_idx];
            nodes.push(section_header(
                arena,
                t,
                cat.label(),
                category_icon(cat),
                is_open,
                ACT_SIDEBAR_SECTION_BASE + sec_idx as u64,
            ));

            if let Some(cat_box) =
                arena.collapsible_box(0xD0C5_5EC0_0000_0000 + sec_idx as u64, is_open, |arena| {
                    let mut cat_items = Vec::new();
                    for (idx, doc) in COMPONENTS.iter().enumerate() {
                        if doc.category == cat {
                            let is_active = self.route == Route::ComponentDetail(doc.id);
                            cat_items.push(sidebar_link(
                                arena,
                                t,
                                doc.name,
                                component_icon(doc.id),
                                is_active,
                                ACT_SELECT_COMPONENT_BASE + idx as u64,
                            ));
                        }
                    }
                    div()
                        .col()
                        .w_full()
                        .gap(2.0)
                        .children(cat_items)
                        .build(arena)
                })
            {
                nodes.push(cat_box);
            }
        }

        div()
            .col()
            .w(236.0)
            .min_w(236.0)
            .max_w(236.0)
            .shrink_0()
            .h_full()
            .min_h(0.0)
            .px(12.0)
            .py(t.space.lg)
            .gap(2.0)
            .bg(c.canvas)
            .scroll_y(SCROLL_SIDEBAR)
            .children(nodes)
            .build(arena)
    }
}

/// Section header row with leading icon + chevron toggle.
fn section_header(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: &str,
    icon: IconKind,
    open: bool,
    action: ActionId,
) -> NodeId {
    let c = &theme.colors;
    let glyph = Icon::new(icon)
        .size(13.0)
        .color(c.text_muted)
        .build(arena, theme);
    let title = text_semibold(arena, label, c.text, theme.type_scale.small);
    let left = div()
        .row()
        .items_center()
        .gap(8.0)
        .children([glyph, title])
        .build(arena);
    let chev = Icon::new(if open {
        IconKind::ChevronDown
    } else {
        IconKind::ChevronRight
    })
    .size(12.0)
    .color(c.text_muted)
    .build(arena, theme);
    div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .gap(6.0)
        .px(theme.space.sm)
        .py(6.0)
        .rounded(theme.radius.sm)
        .hover_bg(c.elevated)
        .on_click(action)
        .children([left, chev])
        .build(arena)
}

/// Sidebar nav link with leading icon and an accent rail when active.
pub(crate) fn sidebar_link(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: &str,
    icon: IconKind,
    active: bool,
    action: ActionId,
) -> NodeId {
    let c = &theme.colors;
    let icon_color = if active { c.accent } else { c.text_muted };
    let glyph = Icon::new(icon)
        .size(13.0)
        .color(icon_color)
        .build(arena, theme);
    let lbl = if active {
        text_medium(arena, label, c.text, theme.type_scale.small)
    } else {
        text(arena, label, c.text_muted, theme.type_scale.small)
    };
    let rail = div()
        .w(2.0)
        .h(14.0)
        .rounded(1.0)
        .bg(if active { c.accent } else { c.canvas })
        .build(arena);
    let mut row = div()
        .row()
        .w_full()
        .items_center()
        .gap(8.0)
        .px(theme.space.sm)
        .py(5.0)
        .rounded(theme.radius.sm)
        .hover_bg(c.elevated)
        .on_click(action)
        .children([rail, glyph, lbl]);
    if active {
        row = row.bg(c.elevated);
    }
    row.build(arena)
}

fn category_icon(cat: Category) -> IconKind {
    match cat {
        Category::FormControls => IconKind::Settings,
        Category::LayoutViews => IconKind::Grid,
        Category::Navigation => IconKind::Menu,
        Category::Overlays => IconKind::Sparkles,
        Category::DataDisplay => IconKind::HardDrive,
    }
}

fn component_icon(id: ComponentId) -> IconKind {
    match id {
        ComponentId::Button
        | ComponentId::Toggle
        | ComponentId::ToggleGroup
        | ComponentId::Checkbox
        | ComponentId::Switch
        | ComponentId::CopyButton
        | ComponentId::RadioGroup
        | ComponentId::SplitButton => IconKind::Check,
        ComponentId::TextInput
        | ComponentId::TextArea
        | ComponentId::InputOtp
        | ComponentId::InputGroup
        | ComponentId::Label
        | ComponentId::FormField
        | ComponentId::CodeBlock
        | ComponentId::CodeEditor
        | ComponentId::Typeset
        | ComponentId::MarkdownEditor
        | ComponentId::RichTextEditor
        | ComponentId::TagInput
        | ComponentId::PasswordInput
        | ComponentId::PhoneInput
        | ComponentId::CurrencyInput
        | ComponentId::MentionInput
        | ComponentId::NumberInput
        | ComponentId::LogViewer
        | ComponentId::DiffViewer
        | ComponentId::Terminal => IconKind::File,
        ComponentId::Calendar | ComponentId::DatePicker | ComponentId::DateRangePicker => {
            IconKind::Calendar
        }
        ComponentId::CommandPalette
        | ComponentId::Combobox
        | ComponentId::MultiSelect
        | ComponentId::Select => IconKind::Search,
        ComponentId::Modal
        | ComponentId::ModalDialog
        | ComponentId::AlertDialog
        | ComponentId::Sheet
        | ComponentId::Drawer
        | ComponentId::SplitDrawer
        | ComponentId::Popover
        | ComponentId::HoverCard
        | ComponentId::Tooltip
        | ComponentId::ContextMenu
        | ComponentId::DropdownMenu => IconKind::Eye,
        ComponentId::Chart
        | ComponentId::Meter
        | ComponentId::ProgressBar
        | ComponentId::CircularProgress
        | ComponentId::StatTile
        | ComponentId::TreemapCanvas
        | ComponentId::DataTable
        | ComponentId::Table
        | ComponentId::Spreadsheet
        | ComponentId::CsvViewer
        | ComponentId::GanttBoard => IconKind::HardDrive,
        ComponentId::Avatar
        | ComponentId::Badge
        | ComponentId::Card
        | ComponentId::Rating
        | ComponentId::UserTile
        | ComponentId::EmojiPicker => IconKind::Star,
        ComponentId::Sidebar
        | ComponentId::Navbar
        | ComponentId::Breadcrumb
        | ComponentId::Tabs
        | ComponentId::InteractiveTabs
        | ComponentId::Menubar
        | ComponentId::NavigationMenu
        | ComponentId::NavigationRail
        | ComponentId::BottomNavigationBar
        | ComponentId::Pagination
        | ComponentId::AppShell
        | ComponentId::DockPanel
        | ComponentId::Toolbar
        | ComponentId::SliverAppBar
        | ComponentId::SegmentedControl => IconKind::Menu,
        ComponentId::TreeView
        | ComponentId::Dropzone
        | ComponentId::Attachment
        | ComponentId::FilePreview
        | ComponentId::DocumentViewer
        | ComponentId::JsonViewer => IconKind::Folder,
        ComponentId::TimePicker
        | ComponentId::Spinner
        | ComponentId::Timeline
        | ComponentId::Steps
        | ComponentId::RefreshIndicator => IconKind::Clock,
        ComponentId::AlertBanner
        | ComponentId::Toast
        | ComponentId::Sonner
        | ComponentId::Status
        | ComponentId::NotificationCenter
        | ComponentId::StatusBar => IconKind::Info,
        ComponentId::ColorPicker | ComponentId::PropertyInspector => IconKind::Settings,
        ComponentId::Dismissible | ComponentId::Empty => IconKind::Trash,
        ComponentId::Slider | ComponentId::RangeSlider | ComponentId::Stepper => IconKind::Minus,
        ComponentId::FloatingActionButton | ComponentId::ButtonGroup => IconKind::Plus,
        ComponentId::Animate | ComponentId::AnimateGroup => IconKind::Sparkles,
        ComponentId::Image
        | ComponentId::Carousel
        | ComponentId::ImageCompare
        | ComponentId::ImageCropper
        | ComponentId::VideoPlayer
        | ComponentId::AudioPlayer
        | ComponentId::QrCode
        | ComponentId::SignaturePad => IconKind::Eye,
        ComponentId::Kbd => IconKind::Command,
        _ => COMPONENTS
            .iter()
            .find(|d| d.id == id)
            .map(|d| category_icon(d.category))
            .unwrap_or(IconKind::ArrowRight),
    }
}
