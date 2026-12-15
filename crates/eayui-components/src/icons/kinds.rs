//! [`IconKind`] catalog and [`IconStyle`] (Outline / Fill) variants.

/// Visual treatment for a geometric [`super::Icon`].
///
/// Mirrors the Lucide-style outline vs solid split. Every [`IconKind`] renders in both styles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IconStyle {
    /// Stroked / hollow shapes (default — Lucide “regular”).
    #[default]
    Outline,
    /// Solid filled shapes (Lucide “solid” / filled).
    Fill,
}

/// Standard icon glyphs rendered natively via GPU SDF geometry.
///
/// Curated Lucide-inspired set (not a 1:1 port of every Lucide SVG). Prefer
/// [`Icon::style`](super::Icon::style) for Outline vs Fill rather than duplicate kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IconKind {
    // —— Chevrons & arrows ——
    /// Downward chevron.
    ChevronDown,
    /// Upward chevron.
    ChevronUp,
    /// Rightward chevron.
    ChevronRight,
    /// Leftward chevron.
    ChevronLeft,
    /// Rightward arrow.
    ArrowRight,
    /// Leftward arrow.
    ArrowLeft,
    /// Upward arrow.
    ArrowUp,
    /// Downward arrow.
    ArrowDown,
    /// External-link arrow leaving a box.
    ExternalLink,
    /// Corner-up-right share/reply arrow.
    Share,
    // —— Marks ——
    /// Checkmark.
    Check,
    /// Close (`X`).
    Close,
    /// Plus (`+`).
    Plus,
    /// Minus (`-`).
    Minus,
    /// Circle with check.
    CircleCheck,
    /// Circle with X.
    CircleX,
    /// Circle with question mark.
    CircleHelp,
    /// Ban / prohibited slash-circle.
    Ban,
    // —— Edit & clipboard ——
    /// Search magnifier.
    Search,
    /// Copy overlapping rects.
    Copy,
    /// Pencil / edit.
    Pencil,
    /// Save floppy.
    Save,
    /// Clipboard.
    Clipboard,
    /// Scissors cut.
    Scissors,
    /// Paperclip attachment.
    Paperclip,
    /// Filter funnel.
    Filter,
    // —— Layout & chrome ——
    /// Hamburger menu.
    Menu,
    /// 2×2 grid.
    Grid,
    /// Layout dashboard.
    Layout,
    /// Sidebar panel.
    PanelLeft,
    /// More ··· horizontal.
    MoreHorizontal,
    /// More ⋮ vertical.
    MoreVertical,
    /// Home house.
    Home,
    /// Maximize corners.
    Maximize,
    /// Minimize line.
    Minimize,
    // —— Theme & system ——
    /// Sun.
    Sun,
    /// Moon.
    Moon,
    /// Command (`⌘`) loops.
    Command,
    /// Sparkles.
    Sparkles,
    /// Zap / lightning.
    Zap,
    /// Power.
    Power,
    /// Wifi.
    Wifi,
    /// Battery.
    Battery,
    /// CPU chip.
    Cpu,
    /// Terminal prompt.
    Terminal,
    /// Code brackets.
    Code,
    /// Database cylinder.
    Database,
    /// Server stack.
    Server,
    // —— Files ——
    /// Folder.
    Folder,
    /// File / document.
    File,
    /// Image / picture.
    Image,
    /// Download arrow into tray.
    Download,
    /// Upload arrow from tray.
    Upload,
    /// Package / box.
    Package,
    /// Archive box.
    Archive,
    /// Trash.
    Trash,
    /// Hard drive.
    HardDrive,
    // —— People & social ——
    /// Single user.
    User,
    /// Multiple users.
    Users,
    /// Mail envelope.
    Mail,
    /// Bell notification.
    Bell,
    /// Heart.
    Heart,
    /// Star.
    Star,
    /// Thumbs up.
    ThumbsUp,
    /// Message bubble.
    MessageSquare,
    /// Send paper plane.
    Send,
    /// Phone handset.
    Phone,
    /// Globe.
    Globe,
    /// Map pin.
    MapPin,
    /// Link chain.
    Link,
    /// Bookmark ribbon.
    Bookmark,
    /// Tag label.
    Tag,
    /// Flag.
    Flag,
    // —— Visibility & security ——
    /// Eye open.
    Eye,
    /// Eye with slash.
    EyeOff,
    /// Lock closed.
    Lock,
    /// Lock open.
    Unlock,
    /// Shield.
    Shield,
    /// Key.
    Key,
    /// Settings gear.
    Settings,
    /// Sliders.
    Sliders,
    /// Info.
    Info,
    /// Warning triangle.
    AlertTriangle,
    /// Calendar.
    Calendar,
    /// Clock.
    Clock,
    /// History / clockwise arrow.
    History,
    /// Refresh arrows.
    RefreshCw,
    /// GitHub mark.
    GitHub,
    /// Git branch.
    GitBranch,
    // —— Media ——
    /// Play triangle.
    Play,
    /// Pause bars.
    Pause,
    /// Camera.
    Camera,
    /// Mic.
    Mic,
    /// Volume speaker.
    Volume2,
    /// Music note.
    Music,
    /// Activity pulse.
    Activity,
    /// Chart bar.
    BarChart,
    /// Trending up.
    TrendingUp,
}

impl IconKind {
    /// Every built-in glyph (for galleries / docs).
    pub const ALL: &'static [Self] = &[
        Self::ChevronDown,
        Self::ChevronUp,
        Self::ChevronRight,
        Self::ChevronLeft,
        Self::ArrowRight,
        Self::ArrowLeft,
        Self::ArrowUp,
        Self::ArrowDown,
        Self::ExternalLink,
        Self::Share,
        Self::Check,
        Self::Close,
        Self::Plus,
        Self::Minus,
        Self::CircleCheck,
        Self::CircleX,
        Self::CircleHelp,
        Self::Ban,
        Self::Search,
        Self::Copy,
        Self::Pencil,
        Self::Save,
        Self::Clipboard,
        Self::Scissors,
        Self::Paperclip,
        Self::Filter,
        Self::Menu,
        Self::Grid,
        Self::Layout,
        Self::PanelLeft,
        Self::MoreHorizontal,
        Self::MoreVertical,
        Self::Home,
        Self::Maximize,
        Self::Minimize,
        Self::Sun,
        Self::Moon,
        Self::Command,
        Self::Sparkles,
        Self::Zap,
        Self::Power,
        Self::Wifi,
        Self::Battery,
        Self::Cpu,
        Self::Terminal,
        Self::Code,
        Self::Database,
        Self::Server,
        Self::Folder,
        Self::File,
        Self::Image,
        Self::Download,
        Self::Upload,
        Self::Package,
        Self::Archive,
        Self::Trash,
        Self::HardDrive,
        Self::User,
        Self::Users,
        Self::Mail,
        Self::Bell,
        Self::Heart,
        Self::Star,
        Self::ThumbsUp,
        Self::MessageSquare,
        Self::Send,
        Self::Phone,
        Self::Globe,
        Self::MapPin,
        Self::Link,
        Self::Bookmark,
        Self::Tag,
        Self::Flag,
        Self::Eye,
        Self::EyeOff,
        Self::Lock,
        Self::Unlock,
        Self::Shield,
        Self::Key,
        Self::Settings,
        Self::Sliders,
        Self::Info,
        Self::AlertTriangle,
        Self::Calendar,
        Self::Clock,
        Self::History,
        Self::RefreshCw,
        Self::GitHub,
        Self::GitBranch,
        Self::Play,
        Self::Pause,
        Self::Camera,
        Self::Mic,
        Self::Volume2,
        Self::Music,
        Self::Activity,
        Self::BarChart,
        Self::TrendingUp,
    ];

    /// Stable slug (`"arrow-right"`) for docs / search.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::ChevronDown => "chevron-down",
            Self::ChevronUp => "chevron-up",
            Self::ChevronRight => "chevron-right",
            Self::ChevronLeft => "chevron-left",
            Self::ArrowRight => "arrow-right",
            Self::ArrowLeft => "arrow-left",
            Self::ArrowUp => "arrow-up",
            Self::ArrowDown => "arrow-down",
            Self::ExternalLink => "external-link",
            Self::Share => "share",
            Self::Check => "check",
            Self::Close => "close",
            Self::Plus => "plus",
            Self::Minus => "minus",
            Self::CircleCheck => "circle-check",
            Self::CircleX => "circle-x",
            Self::CircleHelp => "circle-help",
            Self::Ban => "ban",
            Self::Search => "search",
            Self::Copy => "copy",
            Self::Pencil => "pencil",
            Self::Save => "save",
            Self::Clipboard => "clipboard",
            Self::Scissors => "scissors",
            Self::Paperclip => "paperclip",
            Self::Filter => "filter",
            Self::Menu => "menu",
            Self::Grid => "grid",
            Self::Layout => "layout",
            Self::PanelLeft => "panel-left",
            Self::MoreHorizontal => "more-horizontal",
            Self::MoreVertical => "more-vertical",
            Self::Home => "home",
            Self::Maximize => "maximize",
            Self::Minimize => "minimize",
            Self::Sun => "sun",
            Self::Moon => "moon",
            Self::Command => "command",
            Self::Sparkles => "sparkles",
            Self::Zap => "zap",
            Self::Power => "power",
            Self::Wifi => "wifi",
            Self::Battery => "battery",
            Self::Cpu => "cpu",
            Self::Terminal => "terminal",
            Self::Code => "code",
            Self::Database => "database",
            Self::Server => "server",
            Self::Folder => "folder",
            Self::File => "file",
            Self::Image => "image",
            Self::Download => "download",
            Self::Upload => "upload",
            Self::Package => "package",
            Self::Archive => "archive",
            Self::Trash => "trash",
            Self::HardDrive => "hard-drive",
            Self::User => "user",
            Self::Users => "users",
            Self::Mail => "mail",
            Self::Bell => "bell",
            Self::Heart => "heart",
            Self::Star => "star",
            Self::ThumbsUp => "thumbs-up",
            Self::MessageSquare => "message-square",
            Self::Send => "send",
            Self::Phone => "phone",
            Self::Globe => "globe",
            Self::MapPin => "map-pin",
            Self::Link => "link",
            Self::Bookmark => "bookmark",
            Self::Tag => "tag",
            Self::Flag => "flag",
            Self::Eye => "eye",
            Self::EyeOff => "eye-off",
            Self::Lock => "lock",
            Self::Unlock => "unlock",
            Self::Shield => "shield",
            Self::Key => "key",
            Self::Settings => "settings",
            Self::Sliders => "sliders",
            Self::Info => "info",
            Self::AlertTriangle => "alert-triangle",
            Self::Calendar => "calendar",
            Self::Clock => "clock",
            Self::History => "history",
            Self::RefreshCw => "refresh-cw",
            Self::GitHub => "github",
            Self::GitBranch => "git-branch",
            Self::Play => "play",
            Self::Pause => "pause",
            Self::Camera => "camera",
            Self::Mic => "mic",
            Self::Volume2 => "volume-2",
            Self::Music => "music",
            Self::Activity => "activity",
            Self::BarChart => "bar-chart",
            Self::TrendingUp => "trending-up",
        }
    }
}
