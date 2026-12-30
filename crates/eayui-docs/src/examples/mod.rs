//! Scroll-down "Examples & Variants" sections for `/docs/components/<slug>`,
//! mirroring `v3.shadcn.com` per-component variant showcases in 100% Pure Rust GPU.

mod app_chrome;
pub(crate) mod aspect_ratio;
mod attachment;
mod avatar;
mod avatar_extra;
mod bar_list;
mod basic;
mod button;
mod button_group;
mod button_group_inputs;
mod calendar;
mod calendar_extra;
mod canvas;
mod card;
mod carousel;
mod chart;
mod chart_extra;
pub(crate) mod checkbox;
pub(crate) mod code_editor;
mod combobox;
mod combobox_extra;
pub(crate) mod context_menu;
mod context_menu_extra;
mod data_nav;
mod data_table;
mod date_picker;
mod date_picker_rtl;
mod decoration;
mod description_list;
mod dialog;
mod display_more;
mod drawer;
mod effects;
pub(crate) mod field;
mod field_extra;
mod forms_extra;
mod forms_more;
pub(crate) mod glass_controls;
mod hardware;
mod image;
pub(crate) mod input_group;
mod input_group_extra;
pub(crate) mod island;
pub(crate) mod item;
mod item_extra;
mod kinetic;
pub(crate) mod label;
mod layout_views;
mod media_preview;
mod motion_fx;
mod music;
mod nav_more;
mod nav_more_chrome;
pub(crate) mod navigation_menu;
mod overlays_more;
pub(crate) mod popover;
mod pro_widgets;
mod productivity;
pub(crate) mod questionnaire;
mod questionnaire_a11y;
mod questionnaire_extra;
mod questionnaire_mid;
pub(crate) mod resizable;
mod rich_widgets;
mod scroll_gestures;
pub(crate) mod select;
mod shell_chat;
mod skeleton;
mod spatial_authoring;
mod studio;
pub(crate) mod switch;
pub(crate) mod tabs;
mod tooltip;
mod workspace_more;

use crate::DocsApp;
use crate::catalog::ComponentId;
use eayui_components::{Separator, clean_inline_markdown, ui};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    /// Builds the scrollable "Examples & Variants" showcase section for `id`.
    pub(crate) fn render_component_examples(&self, arena: &mut UiArena, id: ComponentId) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let cards = match id {
            ComponentId::Button => self.examples_button(arena),
            ComponentId::ButtonGroup => self.examples_button_group(arena),
            ComponentId::Badge => self.examples_badge(arena),
            ComponentId::AlertBanner => self.examples_alert(arena),
            ComponentId::AlertDialog => self.examples_alert_dialog(arena),
            ComponentId::Animate => self.examples_animate(arena),
            ComponentId::AnimateGroup => self.examples_animate_group(arena),
            ComponentId::AppShell => self.examples_app_shell(arena),
            ComponentId::AspectRatio => self.examples_aspect_ratio(arena),
            ComponentId::Attachment => self.examples_attachment(arena),
            ComponentId::Avatar => self.examples_avatar(arena),
            ComponentId::Accordion => self.examples_accordion(arena),
            ComponentId::Breadcrumb => self.examples_breadcrumb(arena),
            ComponentId::Calendar => self.examples_calendar(arena),
            ComponentId::Canvas => self.examples_canvas(arena),
            ComponentId::Checkbox => self.examples_checkbox(arena),
            ComponentId::Chips => self.examples_chips(arena),
            ComponentId::ChatMessage => self.examples_chat_message(arena),
            ComponentId::CodeBlock => self.examples_code_block(arena),
            ComponentId::CodeEditor => self.examples_code_editor(arena),
            ComponentId::Collapsible => self.examples_collapsible(arena),
            ComponentId::ColorPicker => self.examples_color_picker(arena),
            ComponentId::Combobox => self.examples_combobox(arena),
            ComponentId::CommandPalette => self.examples_command_palette(arena),
            ComponentId::ContextMenu => self.examples_context_menu(arena),
            ComponentId::TextInput | ComponentId::TextArea => self.examples_inputs(arena),
            ComponentId::Card => self.examples_card(arena),
            ComponentId::Carousel => self.examples_carousel(arena),
            ComponentId::Tabs => self.examples_tabs(arena),
            ComponentId::Chart => self.examples_chart(arena),
            ComponentId::DataTable => self.examples_data_table(arena),
            ComponentId::DatePicker => self.examples_date_picker(arena),
            ComponentId::DropdownMenu => self.examples_dropdown_menu(arena),
            ComponentId::Dropzone => self.examples_dropzone(arena),
            ComponentId::Empty => self.examples_empty(arena),
            ComponentId::Modal | ComponentId::ModalDialog => self.examples_dialog(arena),
            ComponentId::Drawer => self.examples_drawer(arena),
            ComponentId::FormField => self.examples_field(arena),
            ComponentId::HoverCard => self.examples_hover_card(arena),
            ComponentId::InputGroup => self.examples_input_group(arena),
            ComponentId::InputOtp => self.examples_input_otp(arena),
            ComponentId::InputPrompt => self.examples_input_prompt(arena),
            ComponentId::InteractiveTabs => self.examples_interactive_tabs(arena),
            ComponentId::Item => self.examples_item(arena),
            ComponentId::Kbd => self.examples_kbd(arena),
            ComponentId::Label => self.examples_label(arena),
            ComponentId::LayoutGrid => self.examples_layout_grid(arena),
            ComponentId::Menubar => self.examples_menubar(arena),
            ComponentId::BarList => self.examples_bar_list(arena),
            ComponentId::Island => self.examples_island(arena),
            ComponentId::Meter => self.examples_meter(arena),
            ComponentId::MultiSelect => self.examples_multi_select(arena),
            ComponentId::Navbar => self.examples_navbar(arena),
            ComponentId::NavigationMenu => self.examples_navigation_menu(arena),
            ComponentId::Pagination => self.examples_pagination(arena),
            ComponentId::Popover => self.examples_popover(arena),
            ComponentId::ProgressBar => self.examples_progress_bar(arena),
            ComponentId::Questionnaire => self.examples_questionnaire(arena),
            ComponentId::RadioGroup => self.examples_radio_group(arena),
            ComponentId::Rating => self.examples_rating(arena),
            ComponentId::Resizable => self.examples_resizable(arena),
            ComponentId::ScrollArea => self.examples_scroll_area(arena),
            ComponentId::Select => self.examples_select(arena),
            ComponentId::Separator => self.examples_separator(arena),
            ComponentId::Sheet => self.examples_sheet(arena),
            ComponentId::Skeleton => self.examples_skeleton(arena),
            ComponentId::DescriptionList => self.examples_description_list(arena),
            ComponentId::Sidebar => self.examples_sidebar(arena),
            ComponentId::Slider => self.examples_slider(arena),
            ComponentId::Sonner => self.examples_sonner(arena),
            ComponentId::Spinner => self.examples_spinner(arena),
            ComponentId::SplitDrawer => self.examples_split_drawer(arena),
            ComponentId::StatTile => self.examples_stat_tile(arena),
            ComponentId::Status => self.examples_status(arena),
            ComponentId::Stepper => self.examples_stepper(arena),
            ComponentId::Steps => self.examples_steps(arena),
            ComponentId::Switch => self.examples_switch(arena),
            ComponentId::Table => self.examples_table(arena),
            ComponentId::Timeline => self.examples_timeline(arena),
            ComponentId::Toast => self.examples_toast(arena),
            ComponentId::Toggle => self.examples_toggle(arena),
            ComponentId::ToggleGroup => self.examples_toggle_group(arena),
            ComponentId::Toolbar => self.examples_toolbar(arena),
            ComponentId::Tooltip => self.examples_tooltip(arena),
            ComponentId::TreeView => self.examples_tree_view(arena),
            ComponentId::TreemapCanvas => self.examples_treemap(arena),
            ComponentId::Typeset => self.examples_typeset(arena),
            ComponentId::UserTile => self.examples_user_tile(arena),
            ComponentId::VirtualList => self.examples_virtual_list(arena),
            ComponentId::ListView => self.examples_list_view(arena),
            ComponentId::GridView => self.examples_grid_view(arena),
            ComponentId::Wrap => self.examples_wrap(arena),
            ComponentId::Stack => self.examples_stack(arena),
            ComponentId::PageView => self.examples_page_view(arena),
            ComponentId::MasonryGrid => self.examples_masonry_grid(arena),
            ComponentId::ReorderableListView => self.examples_reorderable_list_view(arena),
            ComponentId::SliverAppBar => self.examples_sliver_app_bar(arena),
            ComponentId::Dismissible => self.examples_dismissible(arena),
            ComponentId::RefreshIndicator => self.examples_refresh_indicator(arena),
            ComponentId::ExpansionTile => self.examples_expansion_tile(arena),
            ComponentId::BottomNavigationBar => self.examples_bottom_navigation_bar(arena),
            ComponentId::FloatingTabBar => self.examples_floating_tab_bar(arena),
            ComponentId::FloatingActionButton => self.examples_floating_action_button(arena),
            ComponentId::NavigationRail => self.examples_navigation_rail(arena),
            ComponentId::TagInput => self.examples_tag_input(arena),
            ComponentId::SegmentedControl => self.examples_segmented_control(arena),
            ComponentId::DockPanel => self.examples_dock_panel(arena),
            ComponentId::MarkdownEditor => self.examples_markdown_editor(arena),
            ComponentId::DateRangePicker => self.examples_date_range_picker(arena),
            ComponentId::KanbanBoard => self.examples_kanban_board(arena),
            ComponentId::BoxDecoration => self.examples_box_decoration(arena),
            ComponentId::Image => self.examples_image(arena),
            ComponentId::DragDrop => {
                let (t, d) = (&self.theme, &self.preview.spatial_authoring.drag_drop);
                let list = crate::previews::drag_drop_view::sortable(arena, t, d);
                let canvas = crate::previews::drag_drop_view::palette_canvas(arena, t, d);
                let looks = crate::previews::drag_drop_view::variants(arena, t, d);
                vec![
                    self.example_frame(arena, "Sortable List", "Vertical axis lock, ghost placeholder and an insertion bar from drop_position.", list),
                    self.example_frame(arena, "Palette → Canvas", "Chips become real widgets while dragged (custom feedback); drop to place, drag again to move, or onto the bin to delete.", canvas),
                    self.example_frame(arena, "Feedback & Zone Variants", "Lift, Tilt, Ghost, Plain feedback with Ghost, Outline, Hidden, Keep placeholders onto Outline, Fill, Glow and Bare zones.", looks),
                ]
            }
            ComponentId::RangeSlider
            | ComponentId::NumberInput
            | ComponentId::TimePicker
            | ComponentId::CircularProgress
            | ComponentId::StatusBar
            | ComponentId::LogViewer
            | ComponentId::DiffViewer
            | ComponentId::SplitButton
            | ComponentId::PropertyInspector
            | ComponentId::CopyButton
            | ComponentId::NotificationCenter => self.examples_productivity(arena, id),
            ComponentId::VinylRecord | ComponentId::LyricsView => self.examples_music(arena, id),
            ComponentId::AudioPlayer
            | ComponentId::VideoPlayer
            | ComponentId::ImageCompare
            | ComponentId::FilePreview
            | ComponentId::CsvViewer
            | ComponentId::JsonViewer
            | ComponentId::DocumentViewer
            | ComponentId::Terminal
            | ComponentId::QrCode
            | ComponentId::ImageCropper => self.examples_media_preview(arena, id),
            ComponentId::FlowEditor
            | ComponentId::GanttBoard
            | ComponentId::Spreadsheet
            | ComponentId::SignaturePad
            | ComponentId::RichTextEditor
            | ComponentId::PasswordInput
            | ComponentId::PhoneInput
            | ComponentId::CurrencyInput
            | ComponentId::MentionInput
            | ComponentId::EmojiPicker => self.examples_spatial_authoring(arena, id),
            ComponentId::TransferList
            | ComponentId::FilterBar
            | ComponentId::QueryBuilder
            | ComponentId::CodeDiff
            | ComponentId::JsonTree
            | ComponentId::NavLinks
            | ComponentId::RotaryKnob
            | ComponentId::Sparkline
            | ComponentId::DotMatrix
            | ComponentId::ShortcutInput
            | ComponentId::SpotlightTour => self.examples_rich_widgets(arena, id),
            ComponentId::BentoGrid
            | ComponentId::GlowCard
            | ComponentId::BorderBeam
            | ComponentId::Countdown
            | ComponentId::IconDock
            | ComponentId::OrbitingCircles
            | ComponentId::PulseRings
            | ComponentId::WordRotate
            | ComponentId::AnimatedIcon
            | ComponentId::GlassPanel
            | ComponentId::PatternBackground
            | ComponentId::DeviceMockup => self.examples_effects(arena, id),
            ComponentId::HardwareFader
            | ComponentId::Keycap
            | ComponentId::VuMeter
            | ComponentId::CassetteTape
            | ComponentId::FlipBoard
            | ComponentId::BankCard => self.examples_studio(arena, id),
            ComponentId::HardwareKnob | ComponentId::HardwareSwitch => {
                self.examples_hardware(arena, id)
            }
            ComponentId::TextReveal
            | ComponentId::RollingNumber
            | ComponentId::LoadingDots
            | ComponentId::Swap
            | ComponentId::Magnetic
            | ComponentId::Confetti => self.examples_motion_fx(arena, id),
            ComponentId::KineticText
            | ComponentId::ScrambleText
            | ComponentId::SpinText
            | ComponentId::SwipeDeck => self.examples_kinetic(arena, id),
        };

        ui!(arena, t =>
            Column(
                w_full,
                gap: t.space.md,
                children: [
                    Text(
                        "Examples & Variants",
                        color: c.text,
                        size: t.type_scale.heading,
                        weight: SemiBold,
                    ),
                    Separator::horizontal(),
                    ..cards,
                ],
            )
        )
    }

    pub(super) fn example_frame(
        &self,
        arena: &mut UiArena,
        title: &str,
        desc: &str,
        body: NodeId,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        ui!(arena, t =>
            Column(
                w_full,
                gap: t.space.xs,
                children: [
                    Text(title, color: c.text, size: t.type_scale.small, weight: Medium),
                    Text(clean_inline_markdown(desc), color: c.text_muted, size: t.type_scale.caption),
                    Row(
                        w_full,
                        items_center,
                        justify_center,
                        p: t.space.lg,
                        bg: c.canvas,
                        border: (1.0, c.border),
                        rounded: t.radius.md,
                        child: body,
                    ),
                ],
            )
        )
    }
}
