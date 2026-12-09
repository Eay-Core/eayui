use eayui_components::{
    AvatarShape, AvatarSize, CheckboxState, ControlSize, ControlState, DialogSize, DialogTone,
    SheetSide, SortDirection, TabVariant, TooltipPlacement, TypesetPreset,
};

/// Interactive state shared by component live previews.
pub struct PreviewState {
    /// Selected `ControlSize` for interactive matrix previews.
    pub size: ControlSize,
    /// Selected `ControlState` for interactive matrix previews.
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
    /// Selected treemap cell index.
    pub treemap_selected: Option<usize>,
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
    /// Active sort column index for the `DataTable` preview.
    pub table_sort_col: usize,
    /// Active sort direction for the `DataTable` preview.
    pub table_sort_dir: SortDirection,
    /// Active status filter index (`0=All`, `1=Paid`, `2=Pending`, `3=Failed`).
    pub table_filter_idx: usize,
    /// Active 1-based page for the `DataTable` preview.
    pub table_page: usize,
    /// Compact density toggle for the `DataTable` preview.
    pub table_compact: bool,
    /// Displayed month (`1..=12`) for `Calendar` / `DatePicker`.
    pub calendar_month: u32,
    /// Selected day (`1..=31`) for `Calendar` / `DatePicker`.
    pub calendar_day: Option<u32>,
    /// Whether `DatePicker` popover is open.
    pub date_picker_open: bool,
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
    pub current_page: usize,
    /// Current split ratio for `Resizable`.
    pub resizable_ratio: f32,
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
    /// Active swatch index (`0..6`) for `ColorPicker` preview.
    pub color_picker_selected: usize,
    /// Current fill percentage (`0.0..=100.0`) for `Meter` preview.
    pub meter_value: f32,
    /// Whether `Meter` preview uses segmented cells.
    pub meter_segmented: bool,
    /// Active flags for the 4 interactive `Chips` preview items.
    pub chips_active: [bool; 4],
    /// Selected flags for the 4 interactive `MultiSelect` preview options.
    pub multiselect_selected: [bool; 4],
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
                .to_string(),
            button_clicks: 0,
            treemap_selected: Some(0),
            drawer_open: false,
            checkbox_state: CheckboxState::Checked,
            radio_selected: 0,
            slider_value: 65.0,
            slider_opacity: 0.75,
            stepper_value: 4,
            select_open: false,
            select_selected: Some(0),
            accordion_open: [true, false, false],
            modal_open: false,
            toast_visible: true,
            tooltip_visible: true,
            tooltip_side: TooltipPlacement::Top,
            tooltip_arrow: true,
            tooltip_pinned: false,
            table_selected: [true, false, true, false, false, false, false, false],
            table_sort_col: 0,
            table_sort_dir: SortDirection::Asc,
            table_filter_idx: 0,
            table_page: 1,
            table_compact: false,
            calendar_month: 6,
            calendar_day: Some(13),
            date_picker_open: false,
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
            current_page: 2,
            resizable_ratio: 0.45,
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
            color_picker_selected: 1,
            meter_value: 74.0,
            meter_segmented: true,
            chips_active: [true, true, false, false],
            multiselect_selected: [true, true, false, false],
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
        }
    }
}

