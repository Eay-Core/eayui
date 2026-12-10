# `eayui` — Component Catalog (83 Components + 28 GPU `Icon` Glyphs)

All components in `eayui-components` follow the **Pure Rust GPU builder + `*Style` override** pattern:
construct with `Component::new(...)`, configure variants/sizes/states/theme overrides, and emit into the UI arena via `.build(arena, theme) -> NodeId`.

---

## Primitives, Actions & Motion
| Component | Style Override | Description |
| :--- | :--- | :--- |
| `Button` | `ButtonStyle` | Interactive button (`Primary`, `Secondary`, `Outline`, `Ghost`, `Destructive`, `Link`), `ButtonSize` (including icon square sizes), leading/trailing icons, loading spinner state, `button_link`, `button_variants`, and RTL support. |
| `ButtonGroup` | `ButtonGroupStyle` | Grouped horizontal/vertical button bar supporting nested groups, `ButtonGroupSeparator`, `ButtonGroupText`, and RTL. |
| `Badge` | `BadgeStyle` | Compact status pill (`Neutral`, `Accent`, `Success`, `Warning`, `Danger`). |
| `Icon` | — | 28 pure GPU geometric SDF vector icons (`ChevronDown`, `ChevronUp`, `ChevronRight`, `ChevronLeft`, `ArrowRight`, `ArrowLeft`, `Check`, `Close`, `Plus`, `Minus`, `Search`, `Copy`, `Menu`, `Grid`, `Sun`, `Moon`, `Command`, `Sparkles`, `Folder`, `File`, `Star`, `Eye`, `EyeOff`, `Settings`, `Info`, `AlertTriangle`, `Calendar`, `Clock`). |
| `Label` | `LabelStyle` | Semantic form field label with required indicator and muted hint support. |
| `Separator` | `SeparatorStyle` | Horizontal or vertical hairline divider. |
| `Skeleton` | `SkeletonStyle` | Live continuous-frame animated shimmer placeholder (`SkeletonShape::Rect`, `Circle`, `Text`, `w_full`, custom radius/size). |
| `Spinner` | — | Animated GPU loading indicator for buttons, cards, and async panels. |
| `Kbd` | — | Styled keyboard shortcut keycap pill (`⌘K`, `Esc`, `⇧⏎`). |
| `Status` | — | Compact live indicator dot + status label (`Online`, `Busy`, `Offline`, `Maintenance`, etc.). |
| `Chips` | — | Selectable/removable tag chip collection (`ChipItem`). |
| `Toolbar` | — | Horizontal action toolbar container with grouped controls and separators. |
| `Empty` | — | Structured empty-state placeholder with icon emblem, title, description, and CTA slot. |
| `Avatar` | `AvatarStyle` | Composable avatar (`AvatarImage`, `AvatarFallback`, `AvatarBadge`, `AvatarStatus`, `AvatarGroup`, `AvatarGroupCount`, `AvatarDetailPopup`) with shapes, sizes, portrait tinting, and RTL. |
| `AspectRatio` | `AspectRatioStyle` | Ratio-locked container frame (e.g. `16/9`, `4/3`, `1/1`). |
| `Typeset` | `TypesetStyle` | Markdown prose & rich-text renderer (`parse_markdown`, `TypesetConfig`, `TypesetPreset`) with `not_typeset` escape hatch for embedded custom nodes. |
| `Animate` / `AnimateGroup` | — | GPU opacity & translate entrance/stagger animation wrappers (`AnimatePreset`) with frame-accurate motion inheritance. |

---

## Forms & Inputs
| Component | Style Override | Description |
| :--- | :--- | :--- |
| `TextInput` | `TextInputStyle` | Focusable single-line input field with label, hint, caret, invalid state, and 2px focus ring. |
| `TextArea` | `TextAreaStyle` | Multi-line text input with `min_rows` height scaling, label, placeholder, and validation state. |
| `InputGroup` | — | Composite input wrapper pairing leading/trailing addons, icons, or buttons with a text field. |
| `InputOtp` | `InputOtpStyle` | Segmented one-time-passcode verification input with active slot highlight. |
| `Checkbox` | `CheckboxStyle` | Interactive tri-state checkbox (`Unchecked`, `Checked`, `Indeterminate`). |
| `RadioGroup` | `RadioGroupStyle` | Mutually exclusive radio option group (vertical or horizontal). |
| `Switch` | `SwitchStyle` | Animated boolean toggle switch with `ControlSize` and `ControlState`. |
| `Toggle` / `ToggleGroup` | `ToggleStyle` | Single or grouped pressed-state toggle buttons (`Default`, `Outline`). |
| `Slider` | `SliderStyle` | Interactive range slider with value track, thumb, step snapping, and min/max clamping. |
| `Stepper` | `StepperStyle` | Numeric increment/decrement stepper control with bounds clamping and disabled end states. |
| `Select` | `SelectStyle` | Dropdown single-choice selector with trigger and z-layered option menu. |
| `MultiSelect` | — | Multi-choice dropdown selector with active chip tags (`MultiSelectOption`). |
| `Combobox` | `ComboboxStyle` | Filterable searchable select combobox. |
| `Calendar` | `CalendarStyle` | Interactive calendar supporting Gregorian & Persian (`CalendarSystem`) calendars, week numbers, single/range selection, multi-month views, and RTL. |
| `DatePicker` | `DatePickerStyle` | Trigger + popover `Calendar` date picker with `DatePreset` shortcuts, natural-language date parsing (`parse_natural_date`), and time input. |
| `Dropzone` | — | Interactive file-drop area with dashed border, icon emblem, and hover/active states. |
| `FormField` | `FormFieldStyle` | Structured form wrapper pairing `Label`, control node, description, and error message. |

---

## Feedback & Overlays
| Component | Style Override | Description |
| :--- | :--- | :--- |
| `AlertBanner` | `AlertBannerStyle` | Contextual callout banner (`Neutral`, `Accent`, `Success`, `Warning`, `Danger`). |
| `Modal` | `ModalStyle` | Centered modal dialog with backdrop scrim, soft SDF drop-shadow, and action footer. |
| `ModalDialog` | `ModalDialogStyle` | Sized (`Sm`/`Md`/`Lg`/`Xl`), tone-aware modal dialog with header icon emblem, badge, scrollable body, split footer, RTL, and configurable scrim dismissal. |
| `AlertDialog` | `AlertDialogStyle` | Confirmation modal dialog for destructive or critical actions. |
| `Sheet` | `SheetStyle` | Edge-anchored slide-over panel (`Left`, `Right`, `Top`, `Bottom`) with scrim dismissal. |
| `SplitDrawer` | — | Slide-over overlay inspection drawer with backdrop scrim and z-layer hit-testing. |
| `Drawer` | `DrawerStyle` | Interactive drawer with `DrawerSwipeDirection`, drag handle, modal/non-modal mode, outside-dismiss lock, and RTL. |
| `Popover` | `PopoverStyle` | Anchored floating content popover with elevated border and shadow. |
| `HoverCard` | `HoverCardStyle` | Rich preview card revealed on hover/focus. |
| `Tooltip` | `TooltipStyle` | Spring-animated contextual floating hint (`TooltipProvider`, `TooltipTrigger`, `TooltipContent`, `TooltipPlacement`, `TooltipDirection`). |
| `Toast` | `ToastStyle` | Ephemeral notification banner with semantic `ToastTone` variants and dismiss action. |
| `Sonner` | — | Stacked toast notification viewport (`SonnerItem`) with action button support. |
| `ProgressBar` | `ProgressBarStyle` | Determinate horizontal progress bar (`0.0..=1.0`). |

---

## Navigation, Menus & App Shell
| Component | Style Override | Description |
| :--- | :--- | :--- |
| `AppShell` | — | Full application chrome composing `Navbar`, `Sidebar`, and scrollable content regions. |
| `Navbar` | `NavbarStyle` | Top-level application header bar with brand slot, navigation links, and trailing actions. |
| `Sidebar` | `SidebarStyle` | Collapsible vertical workspace navigation rail with grouped sections, nested sub-items, and icon-only collapsed mode. |
| `UserTile` | `UserTileStyle` | Compact profile/account tile pairing `Avatar`, name/role metadata, and status/action slot. |
| `LayoutGrid` | — | Responsive multi-column grid helper (`compute_grid_columns`). |
| `Tabs` | `TabsStyle` | Horizontal segmented tab strip with `ControlSize` and active indicator. |
| `InteractiveTabs` | `InteractiveTabsStyle` | Full-featured tab bar (`Underline`, `Pill`, `Enclosed`) with GPU icons, badges, closable tabs, disabled state, trailing slot, and integrated active panel. |
| `Breadcrumb` | `BreadcrumbStyle` | Hierarchical trail navigation with separators and current-page emphasis. |
| `Pagination` | `PaginationStyle` | Multi-page navigation bar with previous/next and clamped page window. |
| `DropdownMenu` | — | Click-triggered action menu with keyboard shortcut hints. |
| `ContextMenu` | — | Secondary-click contextual action menu. |
| `Menubar` | — | Desktop-style horizontal application menu bar. |
| `NavigationMenu` | — | Top-level horizontal navigation bar with active link states. |
| `CommandPalette` | — | Centered `Cmd+K` floating command modal with live case-insensitive filtering (`filter_commands`). |

---

## Layout & Disclosure
| Component | Style Override | Description |
| :--- | :--- | :--- |
| `Card` | `CardStyle` | Composable bordered surface container (`CardHeader`, `CardTitle`, `CardDescription`, `CardAction`, `CardContent`, `CardFooter`, `CardSize`, `--card-spacing`, cover media, edge-to-edge slots, RTL). |
| `Accordion` | `AccordionStyle` | Expandable/collapsible stacked disclosure sections. |
| `Collapsible` | — | Single toggleable disclosure container. |
| `Resizable` | — | Two-pane split layout (`ResizableDirection`) with thin or grip interactive drag divider (`compute_split_sizes`). |
| `ScrollArea` | — | Smooth damped-scroll container viewport with styled scrollbar track. |
| `Carousel` | — | Multi-slide horizontal or vertical showcase (`CarouselItem`, `CarouselApi`, `CarouselOptions`, `CarouselAlign`, multi-item basis, loop/clamp, RTL). |

---

## Data Display & Visualization
| Component | Style Override | Description |
| :--- | :--- | :--- |
| `StatTile` | `StatTileStyle` | Telemetry KPI card displaying label, metric value, and optional `Badge`. |
| `Table` | — | Structured data table with column headers and row striping. |
| `DataTable` | `DataTableStyle` | Interactive data table with search/filter, natural numeric/currency sorting, pagination, row selection, sticky headers, column visibility/reordering, drag-and-drop row/column reordering, and RTL. |
| `VirtualList` | — | Viewport-windowed scrollable list supporting 1,000,000+ rows in constant arena nodes. |
| `Chart` | `ChartStyle` | Pure GPU data visualization supporting `Bar` (grouped/stacked/horizontal/patterned), `Line`, `Area`, `Pie`, `Donut`, `Radar`, `Radial`, and `Sparkline`, with `ChartConfig`, `ChartTooltip`, `ChartLegend`, curves, spawn animations, and RTL. |
| `TreemapCanvas` | — | GPU-instanced slice-and-dice treemap visualizer with hover and click selection. |

---

## AI Chat Suite
| Component | Style Override | Description |
| :--- | :--- | :--- |
| `ChatBubble` / `ChatMessage` | — | Role-aware (`User`, `Assistant`, `System`) conversation message bubbles with metadata and markdown/content slots. |
| `ChatMarker` | — | Inline conversation divider/timestamp marker. |
| `InputPrompt` | — | Multi-line AI prompt composer with send/stop controls and attachment bar. |
| `Attachment` | — | File/image attachment chip with type metadata and remove action. |

---

## Workspace, Developer & Productivity
| Component | Style Override | Description |
| :--- | :--- | :--- |
| `CodeBlock` | `CodeBlockStyle` | Monospace code viewer with filename/language header, line numbers, and copy confirmation state. |
| `TreeView` | `TreeViewStyle` | Collapsible hierarchical workspace/file tree explorer with depth indentation, chevrons, icons, and badges. |
| `Steps` | `StepsStyle` | Horizontal or vertical multi-step wizard/pipeline progress tracker with clickable stage navigation. |
| `Timeline` | `TimelineStyle` | Vertical chronological activity and deployment feed with semantic dots, spine connector, and badges. |
| `Rating` | `RatingStyle` | Interactive GPU star rating control (`1..=max`) with `ControlSize` and read-only support. |
| `ColorPicker` | `ColorPickerStyle` | Curated colour swatch grid with active focus ring, preview tile, and uppercase `#RRGGBB` readout. |
| `Meter` | `MeterStyle` | Threshold-aware resource usage gauge (continuous or segmented) with automatic warning/danger coloring. |
