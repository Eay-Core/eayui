//! Unique, semantically matched [`IconKind`] assignments for every sidebar
//! section header, Getting Started link, AI pattern, and documented component.

use crate::catalog::{Category, ComponentId};
use eayui_components::IconKind;

/// Distinct section-header icons for the component categories.
#[must_use]
pub(crate) fn category_icon(cat: Category) -> IconKind {
    match cat {
        Category::FormControls => IconKind::Sliders,
        Category::LayoutViews => IconKind::LayoutDashboard,
        Category::Navigation => IconKind::Compass,
        Category::Overlays => IconKind::Layers,
        Category::DataDisplay => IconKind::BarChart,
        Category::Effects => IconKind::Wand,
        Category::Hardware => IconKind::Shapes,
    }
}

/// Distinct sidebar icons for each of the 21 `/ai` agent-interface patterns.
#[must_use]
pub(crate) fn ai_pattern_icon(idx: usize) -> IconKind {
    match idx {
        0 => IconKind::Brain,             // Chain of Thought
        1 => IconKind::BotMessageSquare,  // Chat
        2 => IconKind::BookmarkCheck,     // Checkpoint
        3 => IconKind::ShieldCheck,       // Confirmation
        4 => IconKind::CpuAi,             // Context
        5 => IconKind::FolderGit,         // File Tree
        6 => IconKind::Quote,             // Inline Citation
        7 => IconKind::MessageCircleMore, // Message
        8 => IconKind::BrainCog,          // Model Selector
        9 => IconKind::ClipboardList,     // Plan
        10 => IconKind::PenSparkles,      // Prompt Input
        11 => IconKind::ListOrdered,      // Queue
        12 => IconKind::Lightbulb,        // Reasoning
        13 => IconKind::Globe,            // Sources
        14 => IconKind::BugPlay,          // Stack Trace
        15 => IconKind::Bot,              // Subagent
        16 => IconKind::Wand2,            // Suggestion
        17 => IconKind::ListChecks,       // Task
        18 => IconKind::FileTerminal,     // Terminal
        19 => IconKind::FlaskConical,     // Test Results
        _ => IconKind::Wrench,            // Tool
    }
}

/// Unique sidebar and directory card icon for every single [`ComponentId`].
#[must_use]
pub(crate) fn component_icon(id: ComponentId) -> IconKind {
    match id {
        // ---- Form Controls (43) ----
        ComponentId::Button => IconKind::MousePointerClick,
        ComponentId::ButtonGroup => IconKind::Group,
        ComponentId::SplitButton => IconKind::Split,
        ComponentId::CopyButton => IconKind::Copy,
        ComponentId::Checkbox => IconKind::CheckSquare,
        ComponentId::RadioGroup => IconKind::CircleDot,
        ComponentId::Switch => IconKind::ToggleRight,
        ComponentId::Toggle => IconKind::ToggleLeft,
        ComponentId::ToggleGroup => IconKind::Settings2,
        ComponentId::SegmentedControl => IconKind::Columns3,
        ComponentId::Slider => IconKind::SlidersVertical,
        ComponentId::RangeSlider => IconKind::ArrowLeftRight,
        ComponentId::Stepper => IconKind::PlusMinus,
        ComponentId::TextInput => IconKind::Pencil,
        ComponentId::TextArea => IconKind::AlignLeft,
        ComponentId::PasswordInput => IconKind::LockKeyhole,
        ComponentId::PhoneInput => IconKind::Phone,
        ComponentId::CurrencyInput => IconKind::CircleDollarSign,
        ComponentId::NumberInput => IconKind::Digits123,
        ComponentId::MentionInput => IconKind::AtSign,
        ComponentId::InputOtp => IconKind::KeyRound,
        ComponentId::InputGroup => IconKind::Link,
        ComponentId::InputPrompt => IconKind::Prompt,
        ComponentId::TagInput => IconKind::Tags,
        ComponentId::Chips => IconKind::Tag,
        ComponentId::Label => IconKind::Bookmark,
        ComponentId::FormField => IconKind::FilePen,
        ComponentId::Select => IconKind::ChevronsUpDown,
        ComponentId::Combobox => IconKind::SearchSparkles,
        ComponentId::MultiSelect => IconKind::CheckCheck,
        ComponentId::Calendar => IconKind::Calendar,
        ComponentId::DatePicker => IconKind::CalendarDays,
        ComponentId::DateRangePicker => IconKind::CalendarCheck,
        ComponentId::TimePicker => IconKind::Clock,
        ComponentId::ColorPicker => IconKind::Pipette,
        ComponentId::Rating => IconKind::Star,
        ComponentId::Dropzone => IconKind::CloudUpload,
        ComponentId::CodeEditor => IconKind::FileCode,
        ComponentId::MarkdownEditor => IconKind::Markdown,
        ComponentId::RichTextEditor => IconKind::Bold,
        ComponentId::SignaturePad => IconKind::PenTool,
        ComponentId::ImageCropper => IconKind::Crop,
        ComponentId::Questionnaire => IconKind::ClipboardPlus,
        ComponentId::TransferList => IconKind::Repeat,
        ComponentId::FilterBar => IconKind::ArrowDownWideNarrow,
        ComponentId::QueryBuilder => IconKind::ListFilter,
        ComponentId::RotaryKnob => IconKind::Radio,
        ComponentId::ShortcutInput => IconKind::ArrowBigUp,

        // ---- Layout & Views (21) ----
        ComponentId::AppShell => IconKind::AppWindow,
        ComponentId::AspectRatio => IconKind::Ratio,
        ComponentId::BoxDecoration => IconKind::PaintBucket,
        ComponentId::Dismissible => IconKind::Trash2,
        ComponentId::DockPanel => IconKind::LayoutPanelLeft,
        ComponentId::DragDrop => IconKind::Grab,
        ComponentId::GridView => IconKind::Grid3x3,
        ComponentId::LayoutGrid => IconKind::LayoutGrid,
        ComponentId::ListView => IconKind::List,
        ComponentId::MasonryGrid => IconKind::LayoutTemplate,
        ComponentId::PageView => IconKind::BookText,
        ComponentId::PropertyInspector => IconKind::Settings,
        ComponentId::RefreshIndicator => IconKind::RefreshCw,
        ComponentId::ReorderableListView => IconKind::GripVertical,
        ComponentId::Resizable => IconKind::MoveHorizontal,
        ComponentId::ScrollArea => IconKind::ArrowUpDown,
        ComponentId::Separator => IconKind::Minus,
        ComponentId::SliverAppBar => IconKind::PanelTop,
        ComponentId::Stack => IconKind::SquareStack,
        ComponentId::VirtualList => IconKind::Rows4,
        ComponentId::Wrap => IconKind::LayoutList,

        // ---- Navigation (20) ----
        ComponentId::Accordion => IconKind::ChevronsDown,
        ComponentId::Animate => IconKind::Sparkle,
        ComponentId::AnimateGroup => IconKind::Sparkles,
        ComponentId::BottomNavigationBar => IconKind::PanelBottom,
        ComponentId::FloatingTabBar => IconKind::Pill,
        ComponentId::Breadcrumb => IconKind::ChevronRight,
        ComponentId::Collapsible => IconKind::PanelTopClose,
        ComponentId::ExpansionTile => IconKind::PanelTopOpen,
        ComponentId::FloatingActionButton => IconKind::CirclePlus,
        ComponentId::InteractiveTabs => IconKind::Columns,
        ComponentId::Menubar => IconKind::Menu,
        ComponentId::Navbar => IconKind::LayoutPanelTop,
        ComponentId::NavigationMenu => IconKind::Signpost,
        ComponentId::NavigationRail => IconKind::PanelLeftOpen,
        ComponentId::Pagination => IconKind::MoreHorizontal,
        ComponentId::Sidebar => IconKind::PanelLeft,
        ComponentId::StatusBar => IconKind::PanelBottomOpen,
        ComponentId::Steps => IconKind::Milestone,
        ComponentId::Tabs => IconKind::Columns4,
        ComponentId::Toolbar => IconKind::Hammer,
        ComponentId::TreeView => IconKind::FolderTree,

        // ---- Overlays & Feedback (19) ----
        ComponentId::AlertBanner => IconKind::AlertTriangle,
        ComponentId::AlertDialog => IconKind::OctagonAlert,
        ComponentId::CommandPalette => IconKind::Command,
        ComponentId::ContextMenu => IconKind::MoreVertical,
        ComponentId::Drawer => IconKind::PanelBottomClose,
        ComponentId::DropdownMenu => IconKind::ChevronDown,
        ComponentId::EmojiPicker => IconKind::SmilePlus,
        ComponentId::HoverCard => IconKind::Eye,
        ComponentId::Modal => IconKind::Maximize,
        ComponentId::ModalDialog => IconKind::SquareSparkles,
        ComponentId::NotificationCenter => IconKind::BellRing,
        ComponentId::Popover => IconKind::MessageSquarePlus,
        ComponentId::Sheet => IconKind::PanelRight,
        ComponentId::Sonner => IconKind::BellPlus,
        ComponentId::Spinner => IconKind::RotateCw,
        ComponentId::SplitDrawer => IconKind::SplitSquareHorizontal,
        ComponentId::Status => IconKind::Activity,
        ComponentId::Toast => IconKind::Bell,
        ComponentId::Tooltip => IconKind::Info,
        ComponentId::SpotlightTour => IconKind::Focus,
        ComponentId::BentoGrid => IconKind::Grid,
        ComponentId::GlowCard => IconKind::Flashlight,
        ComponentId::BorderBeam => IconKind::Rainbow,
        ComponentId::Countdown => IconKind::Hourglass,
        ComponentId::IconDock => IconKind::ZoomIn,
        ComponentId::OrbitingCircles => IconKind::Atom,
        ComponentId::PulseRings => IconKind::RadioTower,
        ComponentId::AnimatedIcon => IconKind::Fan,
        ComponentId::GlassPanel => IconKind::Droplet,
        ComponentId::PatternBackground => IconKind::GripHorizontal,
        ComponentId::WordRotate => IconKind::Shuffle,
        ComponentId::DeviceMockup => IconKind::Smartphone,
        ComponentId::HardwareKnob => IconKind::Volume2,
        ComponentId::HardwareSwitch => IconKind::Plug,
        ComponentId::HardwareFader => IconKind::AudioLines,
        ComponentId::Keycap => IconKind::KeySquare,
        ComponentId::VuMeter => IconKind::Volume1,
        ComponentId::CassetteTape => IconKind::FileAudio,
        ComponentId::FlipBoard => IconKind::AlarmClock,
        ComponentId::BankCard => IconKind::WalletCards,
        ComponentId::TextReveal => IconKind::ALargeSmall,
        ComponentId::RollingNumber => IconKind::Hash,
        ComponentId::LoadingDots => IconKind::MessageSquareMore,
        ComponentId::Swap => IconKind::RotateCcw,
        ComponentId::Magnetic => IconKind::Magnet,
        ComponentId::Confetti => IconKind::PartyPopper,
        ComponentId::KineticText => IconKind::Waves,
        ComponentId::ScrambleText => IconKind::Binary,
        ComponentId::SpinText => IconKind::Aperture,
        ComponentId::SwipeDeck => IconKind::Hand,

        // ---- Data & Display (38) ----
        ComponentId::Attachment => IconKind::Paperclip,
        ComponentId::VinylRecord => IconKind::Music,
        ComponentId::LyricsView => IconKind::Mic,
        ComponentId::AudioPlayer => IconKind::AudioWaveform,
        ComponentId::Avatar => IconKind::UserCircle,
        ComponentId::Badge => IconKind::BadgeCheck,
        ComponentId::Card => IconKind::CreditCard,
        ComponentId::Carousel => IconKind::Images,
        ComponentId::Chart => IconKind::ChartSpline,
        ComponentId::ChatMessage => IconKind::MessageSquareText,
        ComponentId::CircularProgress => IconKind::Disc,
        ComponentId::CodeBlock => IconKind::Code,
        ComponentId::CsvViewer => IconKind::FileSpreadsheet,
        ComponentId::DataTable => IconKind::Database,
        ComponentId::DiffViewer => IconKind::FileDiff,
        ComponentId::DocumentViewer => IconKind::FileText,
        ComponentId::Empty => IconKind::Inbox,
        ComponentId::FilePreview => IconKind::FileScan,
        ComponentId::FlowEditor => IconKind::Workflow,
        ComponentId::GanttBoard => IconKind::ChartBarBig,
        ComponentId::Image => IconKind::Image,
        ComponentId::ImageCompare => IconKind::FlipHorizontal,
        ComponentId::Item => IconKind::Rows,
        ComponentId::JsonViewer => IconKind::FileJson,
        ComponentId::KanbanBoard => IconKind::Kanban,
        ComponentId::Kbd => IconKind::Keyboard,
        ComponentId::LogViewer => IconKind::ScrollText,
        ComponentId::Island => IconKind::Expand,
        ComponentId::BarList => IconKind::ChartBarDecreasing,
        ComponentId::Meter => IconKind::Gauge,
        ComponentId::ProgressBar => IconKind::TrendingUp,
        ComponentId::QrCode => IconKind::QrCode,
        ComponentId::Skeleton => IconKind::Scan,
        ComponentId::DescriptionList => IconKind::ReceiptText,
        ComponentId::Spreadsheet => IconKind::Table,
        ComponentId::StatTile => IconKind::ChartColumnIncreasing,
        ComponentId::Table => IconKind::Grid2x2,
        ComponentId::Terminal => IconKind::Terminal,
        ComponentId::Timeline => IconKind::History,
        ComponentId::TreemapCanvas => IconKind::Layout,
        ComponentId::Typeset => IconKind::Type,
        ComponentId::UserTile => IconKind::IdCard,
        ComponentId::VideoPlayer => IconKind::Video,
        ComponentId::DotMatrix => IconKind::ChartScatter,
        ComponentId::Sparkline => IconKind::LineChart,
        ComponentId::CodeDiff => IconKind::GitPullRequest,
        ComponentId::Canvas => IconKind::Brush,
        ComponentId::JsonTree => IconKind::Braces,
        ComponentId::NavLinks => IconKind::Route,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::PATTERNS;
    use crate::catalog::COMPONENTS;
    use std::collections::HashSet;

    #[test]
    fn every_sidebar_item_has_a_distinct_icon() {
        let mut seen = HashSet::new();

        // Section headers (Getting Started + AI Components + every category)
        let headers = [
            IconKind::Rocket,
            IconKind::BrainCircuit,
            category_icon(Category::FormControls),
            category_icon(Category::LayoutViews),
            category_icon(Category::Navigation),
            category_icon(Category::Overlays),
            category_icon(Category::DataDisplay),
            category_icon(Category::Effects),
            category_icon(Category::Hardware),
        ];
        for icon in headers {
            assert!(seen.insert(icon), "duplicate header icon: {icon:?}");
        }

        // Getting Started links
        let getting_started = [
            IconKind::Home,
            IconKind::BookOpen,
            IconKind::Blocks,
            IconKind::TypeOutline,
            IconKind::Orbit,
            IconKind::Palette,
            IconKind::Zap,
        ];
        for icon in getting_started {
            assert!(
                seen.insert(icon),
                "duplicate getting-started icon: {icon:?}"
            );
        }

        // AI Components patterns
        for i in 0..PATTERNS.len() {
            let icon = ai_pattern_icon(i);
            assert!(
                seen.insert(icon),
                "duplicate AI pattern icon at index {i}: {icon:?}"
            );
        }

        // All documented components
        for doc in COMPONENTS {
            let icon = component_icon(doc.id);
            assert!(
                seen.insert(icon),
                "duplicate component icon for {}: {icon:?}",
                doc.name
            );
        }

        assert_eq!(seen.len(), 9 + 7 + PATTERNS.len() + COMPONENTS.len());
    }
}
