//! Themed building blocks for eayui apps.
//!
//! Every colour, spacing and font size here comes from [`eayui_core::EayTheme`] roles.
//! Fixed component geometry (switch track, progress bar thickness) lives in
//! named constants below so it is never an anonymous literal.

#![deny(missing_docs)]

pub mod action_primitives;
pub mod ai;
pub mod animate;
pub mod app_chrome;
pub mod app_shell;
pub mod attachment;
pub mod authoring_inputs;
mod auto;
pub mod bar_list;
pub mod button;
pub mod button_group;
pub mod chart;
pub mod chat;
pub mod color_field;
pub mod command_palette;
pub mod controls;
pub mod data_display;
pub mod data_table;
pub mod device_mockup;
pub mod display;
pub mod drag_drop;
pub mod effects;
mod field_state;
pub mod form_controls;
pub mod form_state;
pub mod forms_extended;
pub mod hardware;
pub use eayui_icons as icons;
/// Smooth rounded-corner GPU SDF icons (`eayui-icons`).
pub use glass_lens::lens_pose;
mod glass_lens;
pub mod input_group;
pub mod island;
pub mod item;
pub mod keyframes;
pub mod layout_nav;
pub mod layout_views;
pub mod media_preview;
pub mod menus_overlays;
pub mod motion;
pub mod motion_text;
mod mount;
pub mod navigation;
pub mod numeric_inputs;
pub mod overlays;
pub mod pro_widgets;
pub mod productivity;
pub mod questionnaire;
pub mod resizable;
pub mod rich_widgets;
pub mod shadcn_complete;
pub mod shadcn_extras;
pub mod sidebar;
pub mod sidebar_resize;
pub mod spatial_tools;
pub mod split_drawer;
pub mod switch;
pub mod tabs;
mod text_field_extras;
pub mod text_input;
mod thumb;
pub mod treemap_canvas;
pub mod typeset;
pub mod virtual_list;
mod virtual_rows;
pub mod visuals;
pub mod viz;
pub mod widgets;
pub mod workspace_primitives;

pub use action_primitives::{
    ChipItem, Chips, Dropzone, DropzoneFile, DropzoneLimits, MultiSelect, MultiSelectOption,
    Status, StatusKind, Toolbar,
};
pub use ai::{
    ChainOfThought, ChainOfThoughtStyle, ChainStep, ChainStepStatus, ResolvedChainOfThoughtStyle,
    resolve_chain_of_thought_style,
};
pub use animate::{
    Animate, AnimateGroup, AnimatePreset, compute_animate_offset, compute_animate_scale,
};
pub use app_chrome::{
    BottomNavItem, BottomNavStyle, BottomNavigationBar, ExpansionTile, FabDialItem, FabSize,
    FabTone, FloatingActionButton, FloatingTabBar, NavRailDestination, NavigationRail,
    TabBarMetrics, TagInput, add_unique_tag, resolve_tab_bar_metrics,
};
pub use app_shell::{
    AppShell, LayoutGrid, Navbar, NavbarStyle, ResolvedNavbarStyle, ResolvedUserTileStyle,
    UserTile, UserTileStyle, compute_grid_columns, resolve_navbar_style, resolve_user_tile_style,
};
pub use attachment::{
    Attachment, AttachmentAction, AttachmentActions, AttachmentContent, AttachmentDescription,
    AttachmentGroup, AttachmentMedia, AttachmentMediaVariant, AttachmentOrientation,
    AttachmentSize, AttachmentState, AttachmentStyle, AttachmentTitle, AttachmentTrigger,
    ResolvedAttachmentStyle, resolve_attachment_style,
};
pub use authoring_inputs::{
    CURRENCIES, CurrencyInput, CurrencyInputStyle, CurrencySpec, EMOJI_CATALOG, EmojiCategory,
    EmojiItem, EmojiPicker, EmojiPickerStyle, EmojiTone, MentionCandidate, MentionInput,
    MentionInputStyle, MentionKind, PHONE_COUNTRIES, PasswordAnalysis, PasswordGeneratorConfig,
    PasswordInput, PasswordInputStyle, PasswordStrength, PhoneCountry, PhoneInput, PhoneInputStyle,
    ResolvedCurrencyInputStyle, ResolvedEmojiPickerStyle, ResolvedMentionInputStyle,
    ResolvedPasswordInputStyle, ResolvedPhoneInputStyle, ResolvedRichTextEditorStyle, RichBlock,
    RichBlockKind, RichTextEditor, RichTextEditorStyle, active_mention_query, analyze_password,
    extract_mentions, filter_emoji_catalog, format_currency_amount, format_phone_digits,
    generate_password, generate_strong_password, generate_strong_password_for_tests,
    is_valid_phone, resolve_currency_input_style, resolve_emoji_picker_style,
    resolve_mention_input_style, resolve_password_input_style, resolve_phone_input_style,
    resolve_rich_text_editor_style,
};
pub use bar_list::{
    BarList, BarListItem, BarListStyle, BarPlacement, ResolvedBarListStyle, resolve_bar_list_style,
};
pub use button::{
    Button, ButtonDirection, ButtonIconPosition, ButtonSize, ButtonStyle, ButtonVariant,
    ControlSize, ControlState, FOCUS_RING_W, ResolvedButtonStyle, button_link, button_variants,
    resolve_button_style,
};
pub use button_group::{
    ButtonGroup, ButtonGroupDirection, ButtonGroupOrientation, ButtonGroupSeparator,
    ButtonGroupStyle, ButtonGroupText,
};
pub use chat::{ChatBubble, ChatMarker, ChatMessage, ChatRole, InputPrompt};
pub use color_field::{
    COLOR_FIELD_ACTIONS, COLOR_FIELD_ALPHA, COLOR_FIELD_BLUE, COLOR_FIELD_FORMAT,
    COLOR_FIELD_GREEN, COLOR_FIELD_HUE, COLOR_FIELD_RED, COLOR_FIELD_SV, COLOR_FIELD_SWATCH,
    COLOR_FIELD_TOGGLE, ColorField, ColorFieldState, ColorFieldStyle, ColorFieldVariant,
    ColorFormat, HsvColor, ResolvedColorFieldStyle, resolve_color_field_style,
};
pub use command_palette::{
    CommandItem, CommandPalette, PALETTE_WIDTH, PALETTE_Z_INDEX, filter_commands,
};
pub use controls::{
    ResolvedSwitchStyle, ResolvedTabsStyle, Switch, SwitchDirection, SwitchStyle, Tabs,
    TabsContent, TabsDirection, TabsList, TabsOrientation, TabsRoot, TabsStyle, TabsTrigger,
    TabsVariant, resolve_switch_style, resolve_switch_style_ex, resolve_tabs_style,
};
pub use data_display::{
    AVATAR_POPUP_Z_INDEX, Avatar, AvatarBadge, AvatarDetailPopup, AvatarDirection, AvatarFallback,
    AvatarGroup, AvatarGroupCount, AvatarImage, AvatarShape, AvatarSize, AvatarStatus, AvatarStyle,
    ColumnAlign, DESCRIPTION_MAX_COLUMNS, DataTable, DataTableStyle, DescriptionItem,
    DescriptionList, DescriptionListStyle, DescriptionValue, ResolvedAvatarStyle,
    ResolvedDataTableStyle, ResolvedDescriptionListStyle, ResolvedSkeletonStyle, Skeleton,
    SkeletonShape, SkeletonStyle, SortDirection, TableCell, TableColumn, TableDirection, TableRow,
    avatar_initials, compare_cell_values, data_table_column_width, paginate_slice,
    resolve_avatar_style, resolve_column_widths, resolve_data_table_style,
    resolve_description_list_style, resolve_skeleton_style, set_data_table_column_width,
    sort_table_rows,
};
pub use device_mockup::{DeviceFinish, DeviceKind, DeviceMockup, DeviceTilt};
pub use display::{
    AlertBanner, AlertBannerStyle, Badge, BadgeStyle, BadgeVariant, Card, CardAction, CardContent,
    CardDescription, CardDirection, CardFooter, CardHeader, CardSize, CardStyle, CardTitle,
    ProgressBar, ProgressBarStyle, ResolvedAlertBannerStyle, ResolvedBadgeStyle, ResolvedCardStyle,
    ResolvedProgressBarStyle, ResolvedStatTileStyle, StatTile, StatTileStyle, indeterminate_offset,
    resolve_alert_banner_style, resolve_badge_style, resolve_card_style,
    resolve_progress_bar_style, resolve_stat_tile_style,
};
pub use drag_drop::{
    DRAG_FEEDBACK_Z_INDEX, DragAxis, DragDropStyle, DragFeedback, DragPlaceholder, DragTarget,
    Draggable, DropPosition, DropState, DropZoneVariant, ResolvedDragDropStyle, drop_indicator,
    drop_position, move_item, resolve_drag_drop_style,
};
pub use eayui_core::{
    BorderRadius, BorderSides, BorderStyle, BoxDecoration, BoxShadow, Canvas, CanvasPainter,
    CursorStyle, DecorateNode, DecoratedBox, DecorationImage, Easing, EdgeInsets, FillRule,
    Gradient, GradientStop, ImageData, ImageFit, ImageId, ImageRegistry, LineCap, LineJoin,
    LiquidGlass, Outline, PathBuilder, Spring, StrokeStyle, SystemGlass, VectorPath, decorate_node,
};
#[cfg(feature = "macros")]
#[doc(hidden)]
pub use eayui_macros::__ui_in;
#[cfg(feature = "macros")]
pub use eayui_macros::ui;
pub use effects::{
    AnimatedIcon, BentoGrid, BentoItem, BorderBeam, Confetti, ConfettiParticle, Countdown,
    DockItem, DotsMotion, GlassPanel, GlowCard, IconDock, IconMotion, IconTrigger, KineticMotion,
    KineticPose, KineticText, KineticTextStyle, LoadingDots, Magnetic, OrbitingCircles,
    PatternBackground, PatternKind, PulseRings, ResolvedKineticTextStyle,
    ResolvedScrambleTextStyle, ResolvedSpinTextStyle, ResolvedSwipeDeckStyle, RevealUnit,
    RollingNumber, ScrambleOrder, ScrambleText, ScrambleTextStyle, SpinText, SpinTextStyle, Swap,
    SwapMotion, SwipeDeck, SwipeDeckStyle, SwipeSide, TextReveal, WordRotate, confetti_particle,
    digit_slot_ratio, dock_magnification, dot_level, icon_motion_at, kinetic_pose, magnetic_offset,
    orbit_position, pattern_lens, pattern_mask, resolve_kinetic_text_style,
    resolve_scramble_text_style, resolve_spin_text_style, resolve_swipe_deck_style, reveal_units,
    rolling_digit, rolling_step, scramble_settled, spin_angles, split_duration, swap_pose,
    swipe_side,
};
pub use form_controls::{
    Checkbox, CheckboxDirection, CheckboxState, CheckboxStyle, RadioGroup, RadioGroupStyle,
    RadioItem, RadioOrientation, ResolvedCheckboxStyle, ResolvedRadioGroupStyle,
    ResolvedSeparatorStyle, Separator, SeparatorOrientation, SeparatorStyle,
    resolve_checkbox_style, resolve_checkbox_style_ex, resolve_radio_group_style,
    resolve_separator_style,
};
pub use form_state::{CrossFieldRule, FieldState, Form, FormRule, FormState};
pub use forms_extended::{
    Calendar, CalendarDate, CalendarDirection, CalendarStyle, CalendarSystem, Combobox,
    ComboboxDirection, ComboboxOption, ComboboxStyle, DatePicker, DatePreset, DateTimePicker,
    DateTimeValue, Field, FieldContent, FieldDescription, FieldError, FieldGroup, FieldLabel,
    FieldLegend, FieldLegendVariant, FieldOrientation, FieldSeparator, FieldSet, FieldTitle,
    FirstDayOfWeek, FormField, FormFieldStyle, InputOtp, InputOtpStyle, Label, LabelDirection,
    LabelStyle, ResolvedCalendarStyle, ResolvedComboboxStyle, ResolvedFormFieldStyle,
    ResolvedInputOtpStyle, ResolvedLabelStyle, add_days, days_in_month, filter_combobox_options,
    format_calendar_date_range, format_clock, format_date, format_date_short, format_iso_date,
    gregorian_to_jalali, is_persian_leap_year, iso_week_of, jalali_to_gregorian, month_name,
    month_short, next_month, otp_slot_chars, parse_date_time, parse_natural_date,
    persian_days_in_month, persian_month_name, persian_week_of_year, persian_weekday_of_day,
    prev_month, resolve_calendar_style, resolve_combobox_style, resolve_form_field_style,
    resolve_input_otp_style, resolve_label_style, resolve_label_style_ex, time_slots, week_of_year,
    weekday_of_day,
};
pub use hardware::{
    BankCard, BankCardStyle, CassetteKind, CassetteStyle, CassetteTape, FlipBoard, FlipBoardStyle,
    HardwareFader, HardwareKnob, HardwareStyle, HardwareSwitch, Keycap, KnobKind, KnobScale,
    ResolvedBankCardStyle, ResolvedCassetteStyle, ResolvedFlipBoardStyle, ResolvedHardwareStyle,
    ResolvedVinylStyle, SwitchKind, VinylKind, VinylRecord, VinylStyle, VuKind, VuMeter,
    resolve_bank_card_style, resolve_cassette_style, resolve_flip_board_style,
    resolve_hardware_style, resolve_vinyl_style,
};
pub use icons::{Icon, IconCategory, IconKind, IconStyle};
pub use input_group::{
    InputGroup, InputGroupAddon, InputGroupAlign, InputGroupButton, InputGroupButtonSize,
    InputGroupDirection, InputGroupInput, InputGroupStyle, InputGroupText, InputGroupTextarea,
    ResolvedInputGroupStyle, resolve_input_group_style,
};
pub use island::{Island, IslandAnchor, IslandStyle, ResolvedIslandStyle, resolve_island_style};
pub use item::{
    Item, ItemActions, ItemContent, ItemDescription, ItemDirection, ItemFooter, ItemGroup,
    ItemHeader, ItemMedia, ItemMediaVariant, ItemSeparator, ItemSize, ItemStyle, ItemTitle,
    ItemVariant, ResolvedItemStyle, resolve_item_style,
};
pub use keyframes::{KeyframePreset, KeyframeTrack, Keyframes, sample_keyframes};
pub use layout_nav::{
    AspectRatio, Collapsible, Pagination, PaginationVariant, RESIZABLE_HANDLE_GRIP,
    RESIZABLE_HANDLE_THIN, Resizable, ResizableDirection, ResolvedSidebarStyle,
    SIDEBAR_COLLAPSED_WIDTH, SIDEBAR_MAX_WIDTH, SIDEBAR_MIN_WIDTH, SIDEBAR_WIDTH, ScrollArea,
    Sidebar, SidebarGroup, SidebarItem, SidebarResizeState, SidebarSide, SidebarStyle,
    SidebarSubItem, build_sidebar_resize_divider, build_sidebar_resize_handle,
    compute_aspect_height, compute_split_sizes, pagination_items, pagination_window,
    resolve_sidebar_resize, resolve_sidebar_style,
};
pub use layout_views::{
    DismissAction, DismissDirection, Dismissible, GridDelegate, GridView, ListAxis, ListView,
    ListViewBuilder, MasonryGrid, MasonryItem, PageAxis, PageView, Positioned, RefreshIndicator,
    RefreshState, ReorderableItem, ReorderableListView, SliverAppBar, SliverAppBarMode, Stack,
    StackAlignment, Wrap, WrapAlignment, WrapCrossAlignment, clamp_page_index,
    compute_grid_column_count, compute_pull_progress, compute_sliver_progress,
    distribute_masonry_columns, evaluate_dismiss_swipe, reorder_slice, step_page_index,
    target_index_from_ratio,
};
pub use media_preview::{
    AudioPlayer, AudioPlayerStyle, AudioPlayerVariant, CropAspect, CropRect, CsvColumnType,
    CsvDocument, CsvSort, CsvViewer, CsvViewerStyle, DocumentPage, DocumentViewer,
    DocumentViewerStyle, FilePreview, FilePreviewKind, FilePreviewStyle, ImageCompare,
    ImageCompareOrientation, ImageCompareStyle, ImageCropper, ImageCropperStyle, JsonValue,
    JsonViewer, JsonViewerStyle, LyricsMotion, LyricsView, LyricsViewStyle, QrCode, QrCodeStyle,
    QrMatrix, ResolvedAudioPlayerStyle, ResolvedCsvViewerStyle, ResolvedDocumentViewerStyle,
    ResolvedFilePreviewStyle, ResolvedImageCompareStyle, ResolvedImageCropperStyle,
    ResolvedJsonViewerStyle, ResolvedLyricsViewStyle, ResolvedQrCodeStyle, ResolvedTerminalStyle,
    ResolvedVideoPlayerStyle, Terminal, TerminalLine, TerminalStyle, TerminalTone, VideoChapter,
    VideoPlayer, VideoPlayerStyle, compute_crop_rect, detect_file_preview_kind, encode_qr,
    format_media_time, lyrics_line_at, parse_csv, parse_json, resolve_audio_player_style,
    resolve_csv_viewer_style, resolve_document_viewer_style, resolve_file_preview_style,
    resolve_image_compare_style, resolve_image_cropper_style, resolve_json_viewer_style,
    resolve_lyrics_view_style, resolve_qr_code_style, resolve_terminal_style,
    resolve_video_player_style,
};
pub use menus_overlays::{
    AlertDialog, AlertDialogStyle, ContextMenu, ContextMenuAlign, ContextMenuDirection,
    ContextMenuEntry, ContextMenuItem, ContextMenuSide, DropdownMenu, HoverCard, MenuEntry,
    MenuItem, Menubar, MenubarMenu, NavIndicator, NavLink, NavLinks, NavMenuItem, NavMenuOpen,
    NavigationMenu, NavigationMenuContent, NavigationMenuDirection, NavigationMenuItem,
    NavigationMenuLink, NavigationMenuList, NavigationMenuStyle, NavigationMenuTrigger,
    POPOVER_Z_INDEX, Popover, PopoverAlign, PopoverContent, PopoverDescription, PopoverDirection,
    PopoverHeader, PopoverSide, PopoverStyle, PopoverTitle, PopoverTrigger,
    ResolvedAlertDialogStyle, ResolvedPopoverStyle, navigation_menu_trigger_style,
    resolve_alert_dialog_style, resolve_popover_style,
};
pub use motion::{AnimateLoop, AnimatedSwitcher, LoopPreset, Presence};
pub use motion_text::{AnimatedNumber, Marquee, Typewriter};
pub use navigation::{
    Accordion, AccordionItem, AccordionStyle, Breadcrumb, BreadcrumbItem, BreadcrumbStyle,
    ResolvedAccordionStyle, ResolvedBreadcrumbStyle, ResolvedSelectStyle, SELECT_Z_INDEX, Select,
    SelectOption, SelectStyle, accordion_chevron, resolve_accordion_style,
    resolve_breadcrumb_style, resolve_select_label, resolve_select_style,
};
pub use numeric_inputs::{
    RangeSlider, ResolvedSliderStyle, ResolvedStepperStyle, ResolvedTextAreaStyle, Slider,
    SliderStyle, Stepper, StepperStyle, TextArea, TextAreaStyle, clamp_stepper_value,
    compute_text_area_height, normalize_slider_ratio, range_high_from_ratio, range_low_from_ratio,
    range_targets_high, resolve_slider_style, resolve_stepper_style, resolve_text_area_style,
    slider_value_from_ratio, step_slider_value,
};
pub use overlays::{
    MODAL_DEFAULT_WIDTH, MODAL_Z_INDEX, Modal, ModalStyle, ResolvedModalStyle, ResolvedToastStyle,
    ResolvedTooltipStyle, TOAST_DEFAULT_DURATION_SECS, TOAST_DEFAULT_VISIBLE, TOAST_WIDTH,
    TOAST_Z_INDEX, TOOLTIP_Z_INDEX, Toast, ToastId, ToastManager, ToastPosition, ToastSpec,
    ToastStyle, ToastTone, Tooltip, TooltipContent, TooltipDirection, TooltipPlacement,
    TooltipProvider, TooltipStyle, TooltipTrigger, resolve_modal_style, resolve_toast_style,
    resolve_tooltip_style,
};
pub use pro_widgets::{
    DateRangePicker, DateRangePreset, DockPane, DockPanel, DockRegion, KanbanBoard, KanbanCard,
    KanbanColumn, KanbanPriority, MarkdownEditor, MarkdownEditorMode, MarkdownEditorVariant,
    SegmentOption, SegmentedControl, SegmentedSize, format_date_range, segmented_thumb,
};
pub use productivity::{
    CircularProgress, CircularProgressStyle, CopyButton, CopyButtonStyle, DiffKind, DiffViewer,
    DiffViewerStyle, IMAGE_LIGHTBOX_MAX_ZOOM, IMAGE_LIGHTBOX_MIN_ZOOM, IMAGE_LIGHTBOX_Z_INDEX,
    Image, ImageCache, ImageCachePolicy, ImageCacheStats, ImageCacheStatus, ImageError,
    ImageLightbox, ImageLoadProgress, ImageLoadingPreset, ImagePhase, ImageShape, ImageSource,
    ImageStyle, LogLevel, LogLine, LogViewer, LogViewerStyle, Notice, NotificationCenter,
    NotificationCenterStyle, NumberInput, NumberInputStyle, NumberSeparators, PropertyInspector,
    PropertyInspectorStyle, ResolvedCircularProgressStyle, ResolvedCopyButtonStyle,
    ResolvedDiffViewerStyle, ResolvedImageStyle, ResolvedLogViewerStyle,
    ResolvedNotificationCenterStyle, ResolvedNumberInputStyle, ResolvedPropertyInspectorStyle,
    ResolvedSplitButtonStyle, ResolvedStatusBarStyle, ResolvedTimePickerStyle, SplitButton,
    SplitButtonStyle, SplitItem, StatusBar, StatusBarStyle, TimePicker, TimePickerStyle,
    clamp_number, clamp_zoom, format_number, format_number_with, format_time, image_id_for_bytes,
    image_id_for_key, line_diff, parse_number, parse_number_with, parse_time,
    resolve_circular_progress_style, resolve_copy_button_style, resolve_diff_viewer_style,
    resolve_image_style, resolve_log_viewer_style, resolve_notification_center_style,
    resolve_number_input_style, resolve_property_inspector_style, resolve_split_button_style,
    resolve_status_bar_style, resolve_time_picker_style, snap_minute, step_clock,
};
pub use questionnaire::{
    Questionnaire, QuestionnaireActions, QuestionnaireChoice, QuestionnaireChoiceSpec,
    QuestionnaireChoices, QuestionnaireDescription, QuestionnaireError, QuestionnaireInput,
    QuestionnaireItem, QuestionnaireNext, QuestionnairePrevious, QuestionnaireProgress,
    QuestionnaireShortcutKind, QuestionnaireSkip, QuestionnaireState, QuestionnaireStep,
    QuestionnaireStepKind, QuestionnaireStyle, QuestionnaireSubmit, QuestionnaireTitle,
    ResolvedQuestionnaireStyle, resolve_questionnaire_style,
};
pub use rich_widgets::{
    DotMatrix, DotMatrixStyle, FilterBar, FilterBarStyle, FilterChip, FilterPreset, JsonNode,
    JsonTree, ParameterizedQuery, QueryBuilder, QueryCombinator, QueryOperator, QueryRule,
    ResolvedDotMatrixStyle, ResolvedFilterBarStyle, ResolvedRotaryKnobStyle,
    ResolvedShortcutInputStyle, ResolvedSparklineStyle, ResolvedSpotlightTourStyle,
    ResolvedTransferListStyle, RotaryKnob, RotaryKnobSize, RotaryKnobStyle, RotaryKnobTone,
    ShortcutInput, ShortcutInputStyle, Sparkline, SparklineStyle, SparklineTone, SparklineVariant,
    SpotlightTour, SpotlightTourStyle, TourStep, TransferItem, TransferList, TransferListStyle,
    dot_band, format_query_parameterized, format_query_sql, format_shortcut_keys,
    resolve_dot_matrix_style, resolve_filter_bar_style, resolve_rotary_knob_style,
    resolve_shortcut_input_style, resolve_sparkline_style, resolve_spotlight_tour_style,
    resolve_transfer_list_style, rotary_value_from_drag, sparkline_delta,
};
pub use shadcn_complete::{
    Drawer, DrawerSwipeDirection, Sonner, SonnerItem, Table, Toggle, ToggleStyle, ToggleVariant,
};
pub use shadcn_extras::{Empty, Kbd, Spinner, ToggleGroup, ToggleGroupItem};
pub use spatial_tools::{
    FLOW_GRID_STEP, FlowEdge, FlowEdgeAnim, FlowEdgeCurve, FlowEditor, FlowEditorStyle, FlowNode,
    FlowNodeMove, FlowNodeTone, FlowNodeVariant, GANTT_RESIZE_OFFSET, GanttBoard, GanttBoardStyle,
    GanttDragKind, GanttEdit, GanttTask, GanttTaskTone, GanttZoom, ResolvedFlowEditorStyle,
    ResolvedGanttBoardStyle, ResolvedSignaturePadStyle, ResolvedSpreadsheetStyle, SignaturePad,
    SignaturePadStyle, SignatureStroke, Spreadsheet, SpreadsheetStyle, col_index_to_label,
    evaluate_formula, flow_node_move, gantt_edit, hit_test_flow_node, parse_cell_ref,
    resolve_flow_editor_style, resolve_gantt_board_style, resolve_signature_pad_style,
    resolve_spreadsheet_style, sample_signature_strokes,
};
pub use split_drawer::{DRAWER_DEFAULT_WIDTH, DRAWER_Z_INDEX, DrawerSide, SplitDrawer};
pub use text_input::{ResolvedTextInputStyle, TextInput, TextInputStyle, resolve_text_input_style};
pub use treemap_canvas::{
    TreemapCanvas, TreemapCell, TreemapItem, TreemapPattern, TreemapTone, layout_treemap,
};
pub use typeset::{
    ResolvedTypesetStyle, Typeset, TypesetBlock, TypesetConfig, TypesetPreset, TypesetStyle,
    clean_inline_markdown, parse_markdown, resolve_typeset_style,
};
pub use virtual_list::{
    DEFAULT_OVERSCAN, VirtualList, VirtualWindow, compute_virtual_window, virtual_reveal,
};
pub use visuals::{
    Carousel, CarouselAlign, CarouselApi, CarouselDirection, CarouselItem, CarouselNavButton,
    CarouselOptions, CarouselOrientation, Chart, ChartConfig, ChartConfigEntry, ChartCurve,
    ChartDirection, ChartDotStyle, ChartFillPattern, ChartKind, ChartLegend, ChartLegendItem,
    ChartPieLabelMode, ChartPoint, ChartRadarGrid, ChartRadialMode, ChartSeries, ChartStyle,
    ChartTooltip, ChartTooltipEntry, ChartTooltipIndicator, ResolvedChartStyle, chart_blue_palette,
    chart_dark_palette, chart_light_palette, compute_y_ticks, format_chart_value,
    gpu_trending_up_icon, interpolate_wave_samples, normalize_chart_heights, resolve_chart_style,
    step_slide_index, wrap_slide_index,
};
pub use viz::{
    BeeswarmChart, BoxPlot, BumpChart, CalendarHeatmap, CandlestickChart, ComposedChart,
    DensityChart, DivergingBarChart, DumbbellChart, EcdfChart, ErrorBarChart, FunnelChart,
    GanttChart, GaugeChart, HeatmapChart, HexbinChart, HistogramChart, LollipopChart,
    MarimekkoChart, NetworkChart, RidgelinePlot, SankeyChart, ScatterChart, SlopeChart,
    StreamChart, SunburstChart, TreeChart, VectorFieldChart, ViolinPlot, WaffleChart,
    WaterfallChart, Weekday,
};
pub use widgets::{
    DialogDirection, DialogSize, DialogTone, InteractiveTabItem, InteractiveTabs,
    InteractiveTabsStyle, MODAL_DIALOG_Z_INDEX, ModalDialog, ModalDialogStyle,
    ResolvedInteractiveTabsStyle, ResolvedModalDialogStyle, TabVariant, clamp_active_tab,
    resolve_interactive_tabs_style, resolve_modal_dialog_style,
};
pub use workspace_primitives::{
    CodeBlock, CodeBlockStyle, CodeDiagnostic, CodeDiff, CodeDiffKind, CodeDiffLine, CodeDiffMode,
    CodeEditor, CodeEditorBuffer, CodeEditorStyle, CodeEditorTab, CodeSpan, CodeTokenKind,
    ColorPicker, ColorPickerStyle, ColorSwatch, Meter, MeterStyle, MeterTone, Rating, RatingStyle,
    ResolvedCodeBlockStyle, ResolvedCodeEditorStyle, ResolvedColorPickerStyle, ResolvedMeterStyle,
    ResolvedRatingStyle, ResolvedSheetStyle, ResolvedStepsStyle, ResolvedTimelineStyle,
    ResolvedTreeViewStyle, SHEET_DEFAULT_HEIGHT, SHEET_DEFAULT_WIDTH, SHEET_Z_INDEX, Sheet,
    SheetSide, SheetStyle, StepItem, StepStatus, Steps, StepsOrientation, StepsStyle, Timeline,
    TimelineItem, TimelineMarker, TimelineOrientation, TimelineRailStyle, TimelineStatus,
    TimelineStyle, TreeCheckState, TreeNode, TreeView, TreeViewStyle, code_line_accessible,
    compute_line_diff, format_rgba_hex, format_unified_patch, highlight_code,
    highlight_single_line, render_code_line_nodes, resolve_code_block_style,
    resolve_code_editor_style, resolve_color_picker_style, resolve_meter_style, resolve_meter_tone,
    resolve_rating_style, resolve_sheet_style, resolve_steps_style, resolve_timeline_style,
    resolve_tree_view_style, syntax_runs, syntax_token_color,
};

/// Height of the progress bar track and fill.
const PROGRESS_HEIGHT: f32 = 6.0;
/// Minimum visible fill so a 0% bar still shows where the track starts.
const PROGRESS_MIN_FILL: f32 = 4.0;
/// Switch track width.
const SWITCH_TRACK_W: f32 = 36.0;
/// Switch track height.
const SWITCH_TRACK_H: f32 = 20.0;
/// Switch knob diameter.
const SWITCH_KNOB: f32 = 14.0;
/// Gap between the knob and the track edge. Borders are drawn, not laid out,
/// so this is measured from the outer edge of the track.
const SWITCH_INSET: f32 = 3.0;
/// Knob offset when on (one px short of `TRACK_W - KNOB - INSET`).
#[cfg(test)]
const SWITCH_ON_OFFSET: f32 = 18.0;
/// Hairline border width shared by all bordered components.
const BORDER_W: f32 = 1.0;
/// Opacity of status-colour washes behind badges.
const TINT_BADGE: f32 = 0.15;
/// Opacity of status-colour washes behind banners.
const TINT_BANNER: f32 = 0.08;
/// Opacity of status-coloured outlines on banners.
const TINT_BANNER_BORDER: f32 = 0.35;

/// Semantic tone for badges and banners.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeTone {
    /// No emphasis.
    Neutral,
    /// Uses the theme accent.
    Accent,
    /// Positive status.
    Success,
    /// Cautionary status.
    Warning,
    /// Error or destructive status.
    Danger,
    /// Informational status (uses the theme `info` colour).
    Info,
}

#[cfg(test)]
mod message_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use eayui_core::EayTheme;

    #[test]
    fn primary_button_should_draw_label_in_on_accent() {
        let t = EayTheme::default();
        assert_eq!(
            resolve_button_style(
                &t,
                ButtonVariant::Primary,
                ControlSize::Md,
                ControlState::default(),
                ButtonStyle::default(),
            )
            .fg,
            t.colors.on_accent
        );
    }

    #[test]
    fn primary_button_should_fill_with_accent() {
        let t = EayTheme::default();
        assert_eq!(
            resolve_button_style(
                &t,
                ButtonVariant::Primary,
                ControlSize::Md,
                ControlState::default(),
                ButtonStyle::default(),
            )
            .bg,
            Some(t.colors.accent)
        );
    }

    #[test]
    fn ghost_button_should_have_no_resting_fill() {
        let t = EayTheme::default();
        assert_eq!(
            resolve_button_style(
                &t,
                ButtonVariant::Ghost,
                ControlSize::Md,
                ControlState::default(),
                ButtonStyle::default(),
            )
            .bg,
            None
        );
    }

    #[test]
    fn switch_knob_should_stay_inside_track_when_on() {
        const { assert!(SWITCH_ON_OFFSET + SWITCH_KNOB <= SWITCH_TRACK_W - SWITCH_INSET) };
    }
}
