use super::{
    app_chrome_state::AppChromeDemoState, attachment_state::AttachmentDemoState,
    calendar_state::CalendarDemoState, charts_state::ChartsShowcaseState,
    code_editor_state::CodeEditorDemoState, context_menu_state::ContextMenuDemoState,
    forms_demo_state::FormsDemoState, ft_state::FtDemoState, image_state::ImageDemoState,
    input_group_item_state::InputGroupItemDemoState, layout_views_state::LayoutViewsDemoState,
    media_preview_state::MediaPreviewDemoState, pro_widgets_state::ProWidgetsDemoState,
    productivity_state::ProductivityDemoState, qpn_state::QpnDemoState,
    rich_widgets_state::RichWidgetsDemoState, scroll_gestures_state::ScrollGesturesDemoState,
    spatial_authoring_state::SpatialAuthoringState,
};
use eayui_components::{
    AvatarShape, AvatarSize, CheckboxState, ControlSize, ControlState, DialogSize, DialogTone,
    DrawerSwipeDirection, SheetSide, SortDirection, TabVariant, TooltipPlacement, TreemapPattern,
    TypesetPreset,
};
use eayui_core::ActionId;
/// Interactive state shared by component live previews.
pub struct PreviewState {
    /// Selected `ControlSize` / `ControlState` for interactive matrix previews.
    pub size: ControlSize,
    /// Active interactive matrix control state.
    pub control_state: ControlState,
    /// Whether `TextInput` / `TextArea` invalid state is active.
    pub input_invalid: bool,
    /// Toggle value for the `Switch` preview.
    pub switch_on: bool,
    /// Active tab index for the `Tabs` preview.
    pub active_tab: usize,
    /// Current string in the `TextInput` preview.
    pub input_value: String,
    /// Current string in the `TextArea` preview.
    pub textarea_value: String,
    /// Click counter for the `Button` preview.
    pub button_clicks: u32,
    /// Selected treemap cell index, surface pattern, and replay animation epoch.
    pub treemap_selected: Option<usize>,
    /// Active `TreemapPattern` mode (`Hatched`, `CrossHatch`, `Dots`, `Auto`, `Solid`).
    pub treemap_pattern: TreemapPattern,
    /// Monotonic counter bumped to replay the treemap entrance cascade.
    pub treemap_epoch: u64,
    /// Whether the `SplitDrawer` demo is open.
    pub drawer_open: bool,
    /// Tri-state value for the `Checkbox` preview.
    pub checkbox_state: CheckboxState,
    /// Selected index for the `RadioGroup` preview.
    pub radio_selected: usize,
    /// Current numeric value for the `Slider` preview.
    pub slider_value: f32,
    /// Current opacity value (`0.0..=1.0`) for the second `Slider` preview.
    pub slider_opacity: f32,
    /// Current integer value for the `Stepper` preview.
    pub stepper_value: i64,
    /// Whether the `Select` dropdown menu is open.
    pub select_open: bool,
    /// Selected option index for the `Select` preview.
    pub select_selected: Option<usize>,
    /// Currently open `Select` example slot (`0..=6`), if any.
    pub select_ex_open: Option<u8>,
    /// Whether the "Align Item With Trigger" Select example overlays its trigger.
    pub select_ex_align: bool,
    /// Independent selected option indices for the 7 `Select` page examples.
    pub select_ex_values: [Option<usize>; 7],
    /// Expanded flags for the 3 `Accordion` preview sections.
    pub accordion_open: [bool; 3],
    /// Whether the `Modal` demo is open.
    pub modal_open: bool,
    /// Whether the dismissible `Toast` preview is visible.
    pub toast_visible: bool,
    /// Whether the `Tooltip` preview bubble is visible.
    pub tooltip_visible: bool,
    /// Active placement side for the interactive `Tooltip` preview.
    pub tooltip_side: TooltipPlacement,
    /// Whether the directional caret arrow is rendered on the `Tooltip` preview.
    pub tooltip_arrow: bool,
    /// Whether the main `Tooltip` preview stays pinned open (otherwise hover-only).
    pub tooltip_pinned: bool,
    /// Selected flags for the 8 rows in the interactive `DataTable` preview.
    pub table_selected: [bool; 8],
    /// Whether automatic column sorting is active (`false` when manually reordering rows).
    pub table_sort_enabled: bool,
    /// Active sort logical column ID (`0..4`) for the `DataTable` preview.
    pub table_sort_col: usize,
    /// Active sort direction for the `DataTable` preview.
    pub table_sort_dir: SortDirection,
    /// Active status filter index (`0=All`, `1=Success`, `2=Pending`, `3=Failed`).
    pub table_filter_idx: usize,
    /// Active 1-based page for the `DataTable` preview.
    pub table_page: usize,
    /// Active page size (`4`, `6`, or `8`) for the `DataTable` preview.
    pub table_page_size: usize,
    /// Compact density toggle for the `DataTable` preview.
    pub table_compact: bool,
    /// Visual ordering of the 4 logical columns in the `DataTable` preview.
    pub table_col_order: [usize; 4],
    /// Visibility flags for the 4 logical columns in the `DataTable` preview.
    pub table_col_visible: [bool; 4],
    /// Visual ordering of the 8 dataset rows in the `DataTable` preview.
    pub table_row_order: [usize; 8],
    /// Viewport scroll mode (`0 = Paged`, `1 = Sticky Header`, `2 = Fixed Scroll`).
    pub table_sticky_mode: usize,
    /// Currently inspected row ID when the user clicks `•••` on a row.
    pub table_active_action_row: Option<usize>,
    /// Status message shown after triggering a row action inside the inspector bar.
    pub table_last_action_msg: String,
    /// Whether the `DataTable` Columns visibility checklist dropdown is open.
    pub table_cols_menu_open: bool,
    /// Logical row ID currently being dragged vertically in `DataTable`.
    pub table_drag_row: Option<usize>,
    /// Visual row index highlighted during vertical row drag in `DataTable`.
    pub table_drag_row_visual: Option<usize>,
    /// Logical column ID currently being dragged horizontally in `DataTable`.
    pub table_drag_col: Option<usize>,
    /// Visual column index highlighted during horizontal column drag in `DataTable`.
    pub table_drag_col_visual: Option<usize>,
    /// Initial normalized pointer X when a column header drag began (for click-to-sort detection).
    pub table_drag_col_start_rx: f32,
    /// Whether the pointer moved far enough during a header drag to reorder rather than sort.
    pub table_drag_col_moved: bool,
    /// Whether the animated shadcn `Dialog` showcase overlay is open.
    pub dialog_demo_open: bool,
    /// Active shadcn `Dialog` demo preset (`0=Profile`, `1=Custom Close`, `2=No Close`, `3=Sticky Footer`, `4=Scrollable`, `5=RTL`).
    pub dialog_demo_preset: usize,
    /// Whether the animated Base UI `Drawer` showcase overlay is open.
    pub shadcn_drawer_open: bool,
    /// Active swipe/anchor edge for the Base UI `Drawer` showcase.
    pub shadcn_drawer_dir: DrawerSwipeDirection,
    /// Whether the swipe handle pill is shown on the Base UI `Drawer` showcase.
    pub shadcn_drawer_handle: bool,
    /// Whether the Base UI `Drawer` showcase renders a modal scrim.
    pub shadcn_drawer_modal: bool,
    /// Whether clicking outside the scrim is locked on the Base UI `Drawer` showcase.
    pub shadcn_drawer_lock_dismiss: bool,
    /// Whether the stacked nested child `Drawer` is open above the parent drawer.
    pub shadcn_drawer_nested_open: bool,
    /// Whether height snap points (`35%`, `62%`, `88%`) are active on the Base UI `Drawer`.
    pub shadcn_drawer_snap_enabled: bool,
    /// Active snap point index (`0..3`) on the Base UI `Drawer`.
    pub shadcn_drawer_snap_idx: usize,
    /// Interactive daily calorie Move Goal inside the Base UI `Drawer` demo.
    pub shadcn_drawer_goal: i32,
    /// Displayed year for `Calendar` / `DatePicker`.
    pub calendar_year: i32,
    /// Displayed month (`1..=12`) for `Calendar` / `DatePicker`.
    pub calendar_month: u32,
    /// Selected day (`1..=31`) for `Calendar` / `DatePicker`.
    pub calendar_day: Option<u32>,
    /// Whether `DatePicker` popover is open.
    pub date_picker_open: bool,
    /// Basic Date Picker example popover open flag.
    pub dp_basic_open: bool,
    /// Basic Date Picker example `(year, month, selected_day)`.
    pub dp_basic_year: i32,
    /// Basic Date Picker example displayed month (`1..=12`).
    pub dp_basic_month: u32,
    /// Basic Date Picker example selected day.
    pub dp_basic_day: Option<u32>,
    /// Range Picker example popover open flag.
    pub dp_range_open: bool,
    /// Range Picker example displayed year.
    pub dp_range_year: i32,
    /// Range Picker example displayed month (`1..=12`).
    pub dp_range_month: u32,
    /// Range Picker example `(start_day, end_day)` inclusive range.
    pub dp_range: Option<(u32, u32)>,
    /// Whether the next click in Range Picker starts a fresh range vs completes the end date.
    pub dp_range_selecting_end: bool,
    /// Date of Birth example popover open flag.
    pub dp_dob_open: bool,
    /// Date of Birth example displayed year.
    pub dp_dob_year: i32,
    /// Date of Birth example displayed month (`1..=12`).
    pub dp_dob_month: u32,
    /// Date of Birth example selected day.
    pub dp_dob_day: Option<u32>,
    /// Input Date Picker example popover open flag.
    pub dp_input_open: bool,
    /// Input Date Picker example displayed year.
    pub dp_input_year: i32,
    /// Input Date Picker example displayed month (`1..=12`).
    pub dp_input_month: u32,
    /// Input Date Picker example selected day.
    pub dp_input_day: Option<u32>,
    /// Live text string inside the Input Date Picker field.
    pub dp_input_text: String,
    /// Time Picker example calendar popover open flag.
    pub dp_time_open: bool,
    /// Time Picker example displayed year.
    pub dp_time_year: i32,
    /// Time Picker example displayed month (`1..=12`).
    pub dp_time_month: u32,
    /// Time Picker example selected day.
    pub dp_time_day: Option<u32>,
    /// Time Picker example minutes from midnight (`0..1440`, e.g. `630 = 10:30`).
    pub dp_time_minutes: u32,
    /// Live editable time string (`HH:MM:SS`) in the Time Picker example.
    pub dp_time_text: String,
    /// Natural Language Picker example calendar popover open flag.
    pub dp_nat_open: bool,
    /// Natural Language Picker example displayed year.
    pub dp_nat_year: i32,
    /// Natural Language Picker example displayed month (`1..=12`).
    pub dp_nat_month: u32,
    /// Natural Language Picker example selected day.
    pub dp_nat_day: Option<u32>,
    /// Live natural-language query string (e.g. `"In 2 days"`).
    pub dp_nat_text: String,
    /// RTL Date Picker example popover open flag.
    pub dp_rtl_open: bool,
    /// RTL Date Picker example displayed year.
    pub dp_rtl_year: i32,
    /// RTL Date Picker example displayed month (`1..=12`).
    pub dp_rtl_month: u32,
    /// RTL Date Picker example selected day.
    pub dp_rtl_day: Option<u32>,
    /// Active ratio preset index for the `AspectRatio` live preview (`0=16:9, 1=1:1, 2=9:16, 3=4:3`).
    pub ar_ratio_idx: usize,
    /// Interactive state for all 11 `Calendar` showcase examples.
    pub cal_demo: CalendarDemoState,
    /// Interactive state for the `/charts` gallery and `/docs/components/chart` page.
    pub charts: ChartsShowcaseState,
    /// Interactive state for `/docs/components/checkbox` and `/docs/components/combobox`.
    pub forms_demo: FormsDemoState,
    /// Interactive state for `/docs/components/context-menu`.
    pub ctx_demo: ContextMenuDemoState,
    /// Interactive state for `/docs/components/input-group` and `/docs/components/item`.
    pub ig_item: InputGroupItemDemoState,
    /// Interactive state for `/docs/components/popover`, `navigation-menu`, and `questionnaire`.
    pub qpn: QpnDemoState,
    /// Interactive state for `/docs/components/form-field` (`Field`) and `/docs/components/tabs`.
    pub ft: FtDemoState,
    /// Interactive state for Layout & Views (`ListView`, `GridView`, `Wrap`, `Stack`, `PageView`, `MasonryGrid`).
    pub layout_views: LayoutViewsDemoState,
    /// Interactive state for Flutter scroll & gesture primitives (`ReorderableListView`, `SliverAppBar`, `Dismissible`, `RefreshIndicator`).
    pub scroll_gestures: ScrollGesturesDemoState,
    /// Interactive state for `ExpansionTile`, `BottomNavigationBar`, `FloatingActionButton`, `NavigationRail`, and `TagInput`.
    pub app_chrome: AppChromeDemoState,
    /// Whether `Combobox` menu is open.
    pub combobox_open: bool,
    /// Selected index for `Combobox`.
    pub combobox_selected: Option<usize>,
    /// Whether `AlertDialog` overlay is open.
    pub alert_dialog_open: bool,
    /// Whether `DropdownMenu` is open.
    pub dropdown_open: bool,
    /// Whether `ContextMenu` is open.
    pub context_open: bool,
    /// Whether `Popover` is open.
    pub popover_open: bool,
    /// Whether `HoverCard` is visible.
    pub hover_card_open: bool,
    /// Active menu index for `Menubar`.
    pub menubar_active: Option<usize>,
    /// Active item index for `NavigationMenu`.
    pub nav_menu_active: usize,
    /// Whether `Collapsible` is expanded.
    pub collapsible_open: bool,
    /// Active 1-based page for `Pagination`.
    pub(crate) pagination: super::pagination_demo::PaginationDemo,
    /// Current primary horizontal split ratio for `Resizable`.
    pub resizable_ratio: f32,
    /// Nested vertical split ratio (`Two` / `Three`) for the main `Resizable` demo.
    pub resizable_nested_ratio: f32,
    /// Vertical split ratio (`Header` / `Content`) for the Vertical `Resizable` example.
    pub resizable_vert_ratio: f32,
    /// Horizontal split ratio (`Sidebar` / `Content`) for the Handle `Resizable` example.
    pub resizable_handle_ratio: f32,
    /// RTL-mirrored split ratio (`Sidebar` / `Content`) for the RTL `Resizable` example.
    pub resizable_rtl_ratio: f32,
    /// Active drag action ID when a `Resizable` handle is currently being dragged.
    pub resizable_dragging: Option<ActionId>,
    /// Active slide index for main `Carousel` preview.
    pub carousel_slide: usize,
    /// Whether main `Carousel` loops seamlessly at the ends.
    pub carousel_loop: bool,
    /// Active snap index for `Carousel` Sizes (`basis-1/3`) demo.
    pub carousel_size_slide: usize,
    /// Active snap index for `Carousel` Spacing demo.
    pub carousel_space_slide: usize,
    /// Active snap index for `Carousel` Vertical Orientation demo.
    pub carousel_vert_slide: usize,
    /// Active snap index for `Carousel` API & Events demo.
    pub carousel_api_slide: usize,
    /// Active base slide index for `Carousel` Autoplay plugin demo.
    pub carousel_auto_slide: usize,
    /// Whether the `Carousel` Autoplay plugin demo is paused.
    pub carousel_auto_paused: bool,
    /// Active snap index for `Carousel` RTL demo.
    pub carousel_rtl_slide: usize,
    /// Active chart mode index (`0=Bar`, `1=GroupedBar`, `2=Area`, `3=Sparkline`, `4=HorizontalBar`).
    pub chart_kind_idx: usize,
    /// Selected category index for interactive `Chart` readout.
    pub chart_selected: Option<usize>,
    /// Hidden flags for multi-series `Chart` legend toggles (`[Desktop, Mobile]`).
    pub chart_series_hidden: [bool; 2],
    /// Selected bar index for the HorizontalBar chart on `/charts`.
    pub chart_horiz_selected: Option<usize>,
    /// Whether the demo `Sidebar` is collapsed to icon-rail mode.
    pub sidebar_collapsed: bool,
    /// Whether the nested `Playground` item in `Sidebar` is expanded.
    pub sidebar_playground_open: bool,
    /// Active nested child index inside `Sidebar` (`0=History`, `1=Starred`, `2=Settings`).
    pub sidebar_active_sub: usize,
    /// Active fill pattern index for `Chart` (`0=Solid`, `1=Striped`, `2=Dotted`, `3=Gradient`).
    pub chart_pattern_idx: usize,
    /// Selected slice index for Pie/Donut charts.
    pub chart_pie_selected: Option<usize>,
    /// Generation counter incremented on "Replay" to re-trigger `Animate` / `AnimateGroup`.
    pub animate_replay_gen: u64,
    /// Selected `AnimatePreset` index (`0=Fade`, `1=SlideUp`, `2=SlideDown`, `3=SlideLeft`, `4=SlideRight`, `5=Pop`).
    pub animate_preset_idx: usize,
    /// Whether the `Sheet` overlay preview is open.
    pub sheet_open: bool,
    /// Active `SheetSide` for the `Sheet` preview.
    pub sheet_side: SheetSide,
    /// Whether the `CodeBlock` preview copy button shows `"Copied"`.
    pub code_block_copied: bool,
    /// Expanded flags for the 2 root folders in `TreeView` preview (`crates`, `docs`).
    pub tree_expanded: [bool; 2],
    /// Selected item index inside `TreeView` preview.
    pub tree_selected: usize,
    /// Active 0-based step index inside `Steps` preview.
    pub steps_current: usize,
    /// Whether `Steps` preview renders vertically.
    pub steps_vertical: bool,
    /// Current star value (`1..=5`) for `Rating` preview.
    pub rating_value: usize,
    /// `ColorPicker` swatch selection + `ColorField` demo states.
    pub(crate) color: super::color_demo::ColorDemo,
    /// Current fill percentage (`0.0..=100.0`) for `Meter` preview.
    pub meter_value: f32,
    /// Whether `Meter` preview uses segmented cells.
    pub meter_segmented: bool,
    /// Active flags for the 4 interactive `Chips` preview items.
    pub chips_active: [bool; 4],
    /// Selected flags for the 4 interactive `MultiSelect` preview options.
    pub multiselect_selected: [bool; 4],
    /// Names of files dropped onto the window (newest last), listed by the `Dropzone` preview.
    pub dropped_files: Vec<String>,
    /// Dismissed flags for the 2 `Sonner` preview notifications.
    pub sonner_dismissed: [bool; 2],
    /// Active tab index in `InteractiveTabs` preview.
    pub itabs_active: usize,
    /// Selected visual variant for `InteractiveTabs` preview.
    pub itabs_variant: TabVariant,
    /// Open/visible flags for the 3 closable tabs in `InteractiveTabs` preview.
    pub itabs_open: [bool; 3],
    /// Whether the `ModalDialog` live overlay preview is open.
    pub mdialog_open: bool,
    /// Active `DialogSize` for `ModalDialog` preview.
    pub mdialog_size: DialogSize,
    /// Active `DialogTone` for `ModalDialog` preview.
    pub mdialog_tone: DialogTone,
    /// Whether clicking the scrim dismisses `ModalDialog` preview.
    pub mdialog_dismiss_scrim: bool,
    /// Active [`TypesetPreset`] in the `Typeset` component preview.
    pub typeset_preview_preset: TypesetPreset,
    /// Whether the smooth spring-animated `AvatarDetailPopup` is open.
    pub avatar_popup_open: bool,
    /// Active user profile index (`0..4`) inspected in `AvatarDetailPopup`.
    pub avatar_popup_user: usize,
    /// Enables/disables clicking avatars to open `AvatarDetailPopup`.
    pub avatar_popup_enabled: bool,
    /// Enables/disables interaction on the customizable `Avatar` preview.
    pub avatar_disabled: bool,
    /// Toggles `AvatarImage` (`true`) vs `AvatarFallback` initials (`false`).
    pub avatar_show_image: bool,
    /// Active shadcn/ui [`AvatarSize`] (`Sm`, `Default`, `Lg`).
    pub avatar_size: AvatarSize,
    /// Active [`AvatarShape`] (`Circle` or `RoundedSquare`).
    pub avatar_shape: AvatarShape,
    /// Active custom badge preset (`0=None`, `1=Green`, `2=Amber`, `3=Plus Icon`).
    pub avatar_badge_mode: usize,
    /// Whether the custom outer highlight ring is enabled.
    pub avatar_ring_enabled: bool,
    /// Custom tint index (`0=Auto`, `1=Emerald`, `2=Sky`, `3=Violet`, `4=Rose`).
    pub avatar_tint_idx: usize,
    /// Whether the `Avatar` Dropdown demo menu is open.
    pub avatar_dropdown_open: bool,
    /// Last selected action from the `Avatar` Dropdown demo menu.
    pub avatar_dropdown_selected: &'static str,
    /// Interactive state for the 5 Pro productivity & workspace components.
    pub pro: ProWidgetsDemoState,
    /// Whether the `MarkdownEditor` source pane owns keyboard focus.
    pub md_editor_focused: bool,
    /// Live values for the productivity-pack pages.
    pub pack: ProductivityDemoState,
    /// Interactive state for the `Attachment` documentation page.
    pub attachment: AttachmentDemoState,
    /// Interactive state for the `Image` documentation page and `ImageLightbox`.
    pub image_demo: ImageDemoState,
    /// Interactive state for the `CodeEditor` documentation page.
    pub code_editor: CodeEditorDemoState,
    /// Interactive state for the 10 Media, File Preview, Terminal, QR, and Cropper pages.
    pub(crate) media_preview: MediaPreviewDemoState,
    /// Interactive state for the 10 Spatial Tools & Authoring Inputs pages.
    pub(crate) spatial_authoring: SpatialAuthoringState,
    /// Interactive state for the 6 Rich Workspace & Data components.
    pub(crate) rich_widgets: RichWidgetsDemoState,
}

impl Default for PreviewState {
    fn default() -> Self {
        Self {
            size: ControlSize::Md,
            control_state: ControlState::default(),
            input_invalid: false,
            switch_on: true,
            active_tab: 0,
            input_value: "eayui-core".to_string(),
            textarea_value: "Pure Rust GPU UI engine powered by wgpu, taffy, and cosmic-text."
                .into(),
            button_clicks: 0,
            treemap_selected: Some(0),
            treemap_pattern: TreemapPattern::Hatched,
            treemap_epoch: 1,
            drawer_open: false,
            checkbox_state: CheckboxState::Checked,
            radio_selected: 0,
            slider_value: 65.0,
            slider_opacity: 0.75,
            stepper_value: 4,
            select_open: false,
            select_selected: Some(0),
            select_ex_open: None,
            select_ex_align: true,
            select_ex_values: [Some(0), Some(0), Some(1), Some(0), Some(1), None, Some(1)],
            accordion_open: [true, false, false],
            modal_open: false,
            toast_visible: true,
            tooltip_visible: true,
            tooltip_side: TooltipPlacement::Top,
            tooltip_arrow: true,
            tooltip_pinned: false,
            table_selected: [true, false, true, false, false, false, false, false],
            table_sort_enabled: false,
            table_sort_col: 0,
            table_sort_dir: SortDirection::Asc,
            table_filter_idx: 0,
            table_page: 1,
            table_page_size: 4,
            table_compact: false,
            table_col_order: [0, 1, 2, 3],
            table_col_visible: [true, true, true, true],
            table_row_order: [0, 1, 2, 3, 4, 5, 6, 7],
            table_sticky_mode: 0,
            table_active_action_row: None,
            table_last_action_msg: String::new(),
            table_cols_menu_open: false,
            table_drag_row: None,
            table_drag_row_visual: None,
            table_drag_col: None,
            table_drag_col_visual: None,
            table_drag_col_start_rx: 0.0,
            table_drag_col_moved: false,
            dialog_demo_open: false,
            dialog_demo_preset: 0,
            shadcn_drawer_open: false,
            shadcn_drawer_dir: DrawerSwipeDirection::Down,
            shadcn_drawer_handle: true,
            shadcn_drawer_modal: true,
            shadcn_drawer_lock_dismiss: false,
            shadcn_drawer_nested_open: false,
            shadcn_drawer_snap_enabled: false,
            shadcn_drawer_snap_idx: 1,
            shadcn_drawer_goal: 350,
            calendar_year: 2026,
            calendar_month: 6,
            calendar_day: Some(13),
            date_picker_open: false,
            dp_basic_open: false,
            dp_basic_year: 2026,
            dp_basic_month: 6,
            dp_basic_day: None,
            dp_range_open: false,
            dp_range_year: 2026,
            dp_range_month: 6,
            dp_range: Some((10, 18)),
            dp_range_selecting_end: false,
            dp_dob_open: false,
            dp_dob_year: 1998,
            dp_dob_month: 5,
            dp_dob_day: Some(15),
            dp_input_open: false,
            dp_input_year: 2026,
            dp_input_month: 6,
            dp_input_day: Some(13),
            dp_input_text: "June 13, 2026".to_string(),
            dp_time_open: false,
            dp_time_year: 2026,
            dp_time_month: 6,
            dp_time_day: Some(13),
            dp_time_minutes: 10 * 60 + 30,
            dp_time_text: "10:30:00".to_string(),
            dp_nat_open: false,
            dp_nat_year: 2026,
            dp_nat_month: 6,
            dp_nat_day: Some(15),
            dp_nat_text: "In 2 days".to_string(),
            dp_rtl_open: false,
            dp_rtl_year: 2026,
            dp_rtl_month: 6,
            dp_rtl_day: Some(13),
            ar_ratio_idx: 0,
            cal_demo: CalendarDemoState::default(),
            charts: ChartsShowcaseState::default(),
            forms_demo: FormsDemoState::default(),
            combobox_open: false,
            combobox_selected: Some(0),
            alert_dialog_open: false,
            dropdown_open: false,
            context_open: false,
            popover_open: false,
            hover_card_open: true,
            menubar_active: Some(0),
            nav_menu_active: 0,
            collapsible_open: true,
            pagination: Default::default(),
            resizable_ratio: 0.50,
            resizable_nested_ratio: 0.25,
            resizable_vert_ratio: 0.35,
            resizable_handle_ratio: 0.35,
            resizable_rtl_ratio: 0.35,
            resizable_dragging: None,
            carousel_slide: 0,
            carousel_loop: true,
            carousel_size_slide: 0,
            carousel_space_slide: 0,
            carousel_vert_slide: 0,
            carousel_api_slide: 0,
            carousel_auto_slide: 0,
            carousel_auto_paused: false,
            carousel_rtl_slide: 0,
            chart_kind_idx: 0,
            chart_selected: Some(5),
            chart_series_hidden: [false, false],
            chart_horiz_selected: Some(0),
            sidebar_collapsed: false,
            sidebar_playground_open: true,
            sidebar_active_sub: 0,
            chart_pattern_idx: 1,
            chart_pie_selected: Some(0),
            animate_replay_gen: 1,
            animate_preset_idx: 1,
            sheet_open: false,
            sheet_side: SheetSide::Right,
            code_block_copied: false,
            tree_expanded: [true, true],
            tree_selected: 1,
            steps_current: 1,
            steps_vertical: false,
            rating_value: 4,
            color: super::color_demo::ColorDemo::default(),
            meter_value: 74.0,
            meter_segmented: true,
            chips_active: [true, true, false, false],
            multiselect_selected: [true, true, false, false],
            dropped_files: Vec::new(),
            sonner_dismissed: [false, false],
            itabs_active: 0,
            itabs_variant: TabVariant::Underline,
            itabs_open: [true, true, true],
            mdialog_open: false,
            mdialog_size: DialogSize::Md,
            mdialog_tone: DialogTone::Info,
            mdialog_dismiss_scrim: true,
            typeset_preview_preset: TypesetPreset::Docs,
            avatar_popup_open: false,
            avatar_popup_user: 0,
            avatar_popup_enabled: true,
            avatar_disabled: false,
            avatar_show_image: true,
            avatar_size: AvatarSize::Default,
            avatar_shape: AvatarShape::Circle,
            avatar_badge_mode: 1,
            avatar_ring_enabled: false,
            avatar_tint_idx: 0,
            avatar_dropdown_open: false,
            avatar_dropdown_selected: "None",
            ctx_demo: ContextMenuDemoState::default(),
            ig_item: InputGroupItemDemoState::default(),
            qpn: QpnDemoState::default(),
            ft: FtDemoState::default(),
            layout_views: LayoutViewsDemoState::default(),
            scroll_gestures: ScrollGesturesDemoState::default(),
            app_chrome: AppChromeDemoState::default(),
            pro: ProWidgetsDemoState::default(),
            md_editor_focused: false,
            pack: ProductivityDemoState::default(),
            attachment: AttachmentDemoState::default(),
            image_demo: ImageDemoState::default(),
            code_editor: CodeEditorDemoState::default(),
            media_preview: MediaPreviewDemoState::default(),
            spatial_authoring: SpatialAuthoringState::default(),
            rich_widgets: RichWidgetsDemoState::default(),
        }
    }
}
