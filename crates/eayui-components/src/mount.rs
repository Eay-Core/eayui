//! [`UiMount`] impls so every component builder can be used inside `ui!(...)`.

use eayui_core::{EayTheme, NodeId, UiArena, UiMount};

use crate::*;

/// Forwards [`UiMount::mount`] to each builder's inherent `build`.
macro_rules! impl_ui_mount {
    (themed: $($ty:ty),* $(,)?) => {$(
        impl UiMount for $ty {
            fn mount(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
                self.build(arena, theme)
            }
        }
    )*};
    (plain: $($ty:ty),* $(,)?) => {$(
        impl UiMount for $ty {
            fn mount(self, arena: &mut UiArena, _theme: &EayTheme) -> NodeId {
                self.build(arena)
            }
        }
    )*};
}

impl_ui_mount!(plain: Animate, AnimateGroup, AnimateLoop, AnimatedSwitcher, AvatarGroup, Keyframes);

impl_ui_mount!(plain: Magnetic, Swap);

impl_ui_mount!(themed: FloatingTabBar);

impl_ui_mount!(themed: Confetti, LoadingDots, RollingNumber, TextReveal);

impl_ui_mount!(themed: KineticText, ScrambleText, SpinText, SwipeDeck);

impl_ui_mount!(themed:
    Accordion<'_>, AlertBanner<'_>, AlertDialog<'_>, AppShell, AspectRatio, Attachment<'_>,
    AttachmentAction<'_>, AttachmentActions, AttachmentContent, AttachmentDescription<'_>,
    AttachmentGroup, AttachmentMedia, AttachmentTitle<'_>,
    Avatar<'_>, AvatarGroupCount<'_>, Badge<'_>, BarList<'_>, Breadcrumb<'_>, Button<'_>, ButtonGroup<'_>,
    ButtonGroupSeparator, ButtonGroupText<'_>, Calendar, Card<'_>, CardAction, CardContent,
    CardDescription<'_>, CardFooter, CardHeader<'_>, CardTitle<'_>, Carousel, CarouselItem,
    CarouselNavButton, ChainOfThought<'_>, Chart<'_>, ChartLegend<'_>, ChartTooltip<'_>, ChatBubble<'_>,
    ChatMarker<'_>, ChatMessage<'_>, Checkbox<'_>, Chips<'_>, CodeBlock<'_>, Collapsible<'_>,
    CircularProgress, ColorField<'_>, ColorPicker<'_>, Combobox<'_>, CommandPalette<'_>, ContextMenu<'_>,
    CopyButton<'_>, DataTable<'_>, DiffViewer<'_>, Image,
    DatePicker<'_>, DragTarget<'_>, Draggable<'_>, Drawer<'_>, DropdownMenu<'_>, Dropzone<'_>, Empty<'_>, Field, FieldDescription<'_>, FieldError<'_>, FieldLabel<'_>, FormField<'_>,
    HoverCard, InputGroup<'_>, InputOtp<'_>, InputPrompt<'_>, InteractiveTabs<'_>, Island<'_>,
    Kbd<'_>, Label<'_>, LayoutGrid, LogViewer<'_>, Menubar<'_>, Meter<'_>, Modal<'_>, ModalDialog<'_>,
    NotificationCenter<'_>, NumberInput<'_>,
    MultiSelect<'_>, Navbar, NavLinks<'_>, NavigationMenu<'_>, Pagination, Popover,     ProgressBar, PropertyInspector<'_>,
    RadioGroup<'_>, Rating<'_>, Resizable, ScrollArea, SegmentedControl<'_>, Select<'_>, Separator, Sheet<'_>,
    Sidebar<'_>, Skeleton, Slider<'_>, RangeSlider<'_>, Sonner<'_>, SplitButton<'_>, SplitDrawer<'_>,
    Spinner, StatTile<'_>, StatusBar<'_>, TimePicker,
    Status<'_>, Stepper<'_>, Steps<'_>, Switch<'_>, Table<'_>, Tabs<'_>, TextArea<'_>,
    TextInput<'_>, Timeline<'_>, Toast<'_>, Toggle<'_>, ToggleGroup<'_>, Toolbar, Tooltip<'_>,
    TreeView<'_>, TreemapCanvas<'_>, Typeset, UserTile<'_>,
);

impl_ui_mount!(themed: DescriptionList<'_>, Form<'_>);
impl_ui_mount!(themed: AnimatedNumber, Marquee<'_>, Typewriter);

impl_ui_mount!(themed: AnimatedIcon, BentoGrid, GlassPanel, BorderBeam, Countdown, DeviceMockup, GlowCard, BankCard<'_>, CassetteTape<'_>, FlipBoard<'_>, HardwareFader<'_>, HardwareKnob<'_>, HardwareSwitch<'_>, Keycap<'_>, VuMeter<'_>, IconDock<'_>, OrbitingCircles, PatternBackground, PulseRings, VinylRecord<'_>, WordRotate<'_>);

impl_ui_mount!(themed:
    AudioPlayer<'_>, CodeEditor<'_>, CsvViewer<'_>, CurrencyInput<'_>, DocumentViewer<'_>,
    EmojiPicker<'_>, FilePreview<'_>, FlowEditor<'_>, GanttBoard<'_>, ImageCompare<'_>,
    ImageCropper, JsonViewer<'_>, LyricsView<'_>, MentionInput<'_>, PasswordInput<'_>, PhoneInput<'_>,
    QrCode<'_>, RichTextEditor<'_>, SignaturePad<'_>, Spreadsheet<'_>, Terminal<'_>,
    VideoPlayer<'_>,
);

impl_ui_mount!(themed:
    CodeDiff<'_>, FilterBar<'_>, JsonTree<'_>, QueryBuilder<'_>, RotaryKnob<'_>, ShortcutInput<'_>,
    DotMatrix<'_>, Sparkline<'_>, SpotlightTour<'_>, TransferList<'_>,
);

impl_ui_mount!(themed:
    BeeswarmChart<'_>, BoxPlot<'_>, BumpChart<'_>, CandlestickChart<'_>, ComposedChart<'_>,
    DensityChart, DivergingBarChart<'_>, DumbbellChart<'_>, EcdfChart, ErrorBarChart<'_>,
    CalendarHeatmap, FunnelChart<'_>, GanttChart<'_>, GaugeChart<'_>, HeatmapChart<'_>, HexbinChart,
    HistogramChart, LollipopChart<'_>, MarimekkoChart<'_>, NetworkChart<'_>, RidgelinePlot<'_>,
    SankeyChart<'_>, ScatterChart, SlopeChart<'_>, StreamChart<'_>, SunburstChart<'_>,
    TreeChart<'_>, VectorFieldChart, ViolinPlot<'_>, WaffleChart<'_>, WaterfallChart<'_>,
);

impl_ui_mount!(plain:
    ItemActions, ItemContent, ItemFooter, ItemHeader, NavigationMenuContent, PopoverContent,
    PopoverHeader, QuestionnaireChoices, TabsContent,
);

impl_ui_mount!(themed:
    BottomNavigationBar, DateRangePicker<'_>, DateTimePicker<'_>, Dismissible, DockPanel<'_>,
    ExpansionTile, FieldContent, FieldGroup, FieldLegend<'_>, FieldSeparator<'_>, FieldSet,
    FieldTitle<'_>, FloatingActionButton, GridView, InputGroupButton<'_>, InputGroupInput<'_>,
    InputGroupText<'_>, InputGroupTextarea<'_>, Item, ItemDescription<'_>, ItemGroup, ItemMedia,
    ItemSeparator, ItemTitle<'_>, KanbanBoard<'_>, ListView, MarkdownEditor<'_>, MasonryGrid,
    NavigationMenuLink<'_>, NavigationMenuList, NavigationMenuTrigger<'_>, NavigationRail,
    PageView, PopoverDescription<'_>, PopoverTitle<'_>, Questionnaire, QuestionnaireActions,
    QuestionnaireChoice<'_>, QuestionnaireDescription<'_>, QuestionnaireError<'_>,
    QuestionnaireInput<'_>, QuestionnaireItem, QuestionnaireNext<'_>, QuestionnairePrevious<'_>,
    QuestionnaireProgress, QuestionnaireSkip<'_>, QuestionnaireSubmit<'_>, QuestionnaireTitle<'_>,
    RefreshIndicator, ReorderableListView, SliverAppBar, Stack, TabsList, TabsRoot,
    TabsTrigger<'_>, TagInput<'_>, Wrap,
);

impl<F> UiMount for VirtualList<F>
where
    F: FnMut(&mut UiArena, &EayTheme, usize) -> NodeId,
{
    fn mount(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        self.build(arena, theme)
    }
}

impl<F> UiMount for ListViewBuilder<F>
where
    F: FnMut(&mut UiArena, &EayTheme, usize) -> NodeId,
{
    fn mount(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        self.build(arena, theme)
    }
}
