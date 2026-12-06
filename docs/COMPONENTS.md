# `eayui` — Component Catalog (49 Components + GPU `Icon`)

All components in `eayui-components` follow the **Pure Rust GPU builder + `*Style` override** pattern:
construct with `Component::new(...)`, configure variants/sizes/states/theme overrides, and emit into the UI arena via `.build(arena, theme) -> NodeId`.

## Primitives & Actions
| Component | Style Override | Description |
| :--- | :--- | :--- |
| `Button` | `ButtonStyle` | Interactive button (`Primary`, `Secondary`, `Ghost`, `Danger`), `ControlSize` (`Sm`, `Md`, `Lg`), tactile press feedback, `ControlState`. |
| `Badge` | `BadgeStyle` | Compact status pill (`Neutral`, `Accent`, `Success`, `Warning`, `Danger`). |
| `Icon` | — | Pure GPU geometric SDF vector icons (`Search`, `Check`, `ChevronRight`, `ChevronDown`, `X`, `Plus`, `Minus`, `Sun`, `Moon`, `Copy`, `Command`, `Sparkles`, `Menu`, `ArrowRight`). |
| `Label` | `LabelStyle` | Semantic form field label with required indicator and muted hint support. |
| `Separator` | `SeparatorStyle` | Horizontal or vertical hairline divider. |
| `Skeleton` | `SkeletonStyle` | Live continuous-frame animated shimmer placeholder (`w_full`, custom radius/size). |
| `Avatar` | `AvatarStyle` | Circular user avatar with initials fallback and size presets. |
| `AspectRatio` | `AspectRatioStyle` | Ratio-locked container frame (e.g. `16/9`, `4/3`, `1/1`). |

## Forms & Inputs
| Component | Style Override | Description |
| :--- | :--- | :--- |
| `TextInput` | `TextInputStyle` | Focusable single-line input field with label, hint, invalid state, and 2px focus ring. |
| `Textarea` | `TextareaStyle` | Multi-line text input with label, placeholder, and validation state. |
| `InputOtp` | `InputOtpStyle` | Segmented one-time-passcode verification input with active slot highlight. |
| `Checkbox` | `CheckboxStyle` | Interactive boolean checkbox with indeterminate/checked states. |
| `RadioGroup` | `RadioGroupStyle` | Mutually exclusive radio option group. |
| `Switch` | `SwitchStyle` | Animated boolean toggle switch with `ControlSize` and `ControlState`. |
| `Slider` | `SliderStyle` | Interactive range slider with value track, thumb, and min/max clamping. |
| `Select` | `SelectStyle` | Dropdown single-choice selector with trigger and option menu. |
| `Combobox` | `ComboboxStyle` | Filterable searchable select combobox. |
| `Calendar` | `CalendarStyle` | Interactive month grid calendar with day selection and navigation. |
| `DatePicker` | `DatePickerStyle` | Trigger + popover `Calendar` date picker. |
| `FormField` | `FormFieldStyle` | Structured form wrapper pairing `Label`, control node, description, and error message. |

## Feedback & Overlays
| Component | Style Override | Description |
| :--- | :--- | :--- |
| `AlertBanner` | `AlertBannerStyle` | Contextual callout banner (`Neutral`, `Accent`, `Success`, `Warning`, `Danger`). |
| `Dialog` | `DialogStyle` | Centered modal dialog with backdrop scrim, soft SDF drop-shadow, and action footer. |
| `AlertDialog` | `AlertDialogStyle` | Confirmation modal dialog for destructive or critical actions. |
| `Sheet` | `SheetStyle` | Edge-anchored slide-over panel (`Left`, `Right`, `Top`, `Bottom`). |
| `SplitDrawer` | — | Slide-over overlay inspection drawer with backdrop scrim and z-layer hit-testing. |
| `Drawer` | `DrawerStyle` | Bottom/side interactive drawer with drag handle indicator. |
| `Popover` | `PopoverStyle` | Anchored floating content popover with elevated border and shadow. |
| `HoverCard` | `HoverCardStyle` | Rich preview card revealed on hover/focus. |
| `Tooltip` | `TooltipStyle` | Compact contextual floating hint pill. |
| `Toast` | `ToastStyle` | Ephemeral notification banner with tone variants and dismiss action. |
| `Sonner` | `SonnerStyle` | Stacked toast notification viewport with action button support. |
| `ProgressBar` | `ProgressBarStyle` | Determinate horizontal progress bar (`0.0..=1.0`). |

## Navigation & Menus
| Component | Style Override | Description |
| :--- | :--- | :--- |
| `Tabs` | `TabsStyle` | Horizontal segmented tab strip with `ControlSize` and active indicator. |
| `Breadcrumb` | `BreadcrumbStyle` | Hierarchical trail navigation with separators and current-page emphasis. |
| `Pagination` | `PaginationStyle` | Multi-page navigation bar with previous/next and active page buttons. |
| `DropdownMenu` | `DropdownMenuStyle` | Click-triggered action menu with keyboard shortcut hints. |
| `ContextMenu` | `ContextMenuStyle` | Secondary-click contextual action menu. |
| `Menubar` | `MenubarStyle` | Desktop-style horizontal application menu bar. |
| `NavigationMenu` | `NavigationMenuStyle` | Top-level horizontal navigation bar with active link states. |
| `Sidebar` | `SidebarStyle` | Collapsible vertical workspace navigation rail with grouped sections. |
| `CommandPalette` | — | Centered `Cmd+K` floating command modal with live case-insensitive filtering. |

## Layout & Disclosure
| Component | Style Override | Description |
| :--- | :--- | :--- |
| `Card` | `CardStyle` | Bordered surface container with title, optional subtitle, shadow, and children. |
| `Accordion` | `AccordionStyle` | Expandable/collapsible stacked disclosure sections. |
| `Collapsible` | `CollapsibleStyle` | Single toggleable disclosure container. |
| `Resizable` | `ResizableStyle` | Two-pane split layout with interactive divider handle. |
| `ScrollArea` | `ScrollAreaStyle` | Smooth damped-scroll container viewport with styled scrollbar track. |
| `Carousel` | `CarouselStyle` | Multi-slide horizontal showcase with previous/next controls and dot indicators. |

## Data Display & Visualization
| Component | Style Override | Description |
| :--- | :--- | :--- |
| `StatTile` | `StatTileStyle` | Telemetry KPI card displaying label, metric value, and optional `Badge`. |
| `Table` | `TableStyle` | Structured data table with column headers and row striping. |
| `DataTable` | `DataTableStyle` | Interactive data table with search/filter, sortable columns, and row selection. |
| `VirtualList` | — | Viewport-windowed scrollable list supporting 1,000,000+ rows in constant arena nodes. |
| `Chart` | `ChartStyle` | Pure GPU data visualization supporting `ChartKind::Bar`, `ChartKind::Line`, and `ChartKind::Sparkline`. |
| `TreemapCanvas` | — | GPU-instanced slice-and-dice treemap visualizer with hover and click selection. |
