//! [`IconKind`] catalog (1,064 GPU SDF icons across 47 categories).

use super::IconCategory;

macro_rules! define_icons {
    ($( $variant:ident => ($slug:literal, $cat:ident, $doc:literal) ),* $(,)?) => {
        /// Built-in rounded-line Lucide-inspired icon glyphs rendered natively on the GPU.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum IconKind {
            $(
                #[doc = $doc]
                $variant,
            )*
        }

        impl IconKind {
            /// Every built-in glyph in catalog order.
            pub const ALL: &'static [Self] = &[ $( Self::$variant ),* ];

            /// Stable kebab-case slug (e.g. `"arrow-right"`) for docs and search.
            #[must_use]
            pub const fn slug(self) -> &'static str {
                match self {
                    $( Self::$variant => $slug, )*
                }
            }

            /// Logical [`IconCategory`] for sidebar navigation and filtering.
            #[must_use]
            pub const fn category(self) -> IconCategory {
                match self {
                    $( Self::$variant => IconCategory::$cat, )*
                }
            }
        }
    };
}

#[rustfmt::skip]
define_icons! {
    // ---- Accessibility (17) ----
    Accessibility => ("accessibility", Accessibility, "Universal accessibility person."), Ear => ("ear", Accessibility, "Hearing accessibility ear."),
    EarOff => ("ear-off", Accessibility, "Muted hearing accessibility ear."), Eye => ("eye", Accessibility, "Eye visible."),
    EyeOff => ("eye-off", Accessibility, "Eye hidden."), EyeClosed => ("eye-closed", Accessibility, "Closed eye with lashes."),
    Contrast => ("contrast", Accessibility, "High contrast circle."), Glasses => ("glasses", Accessibility, "Eyeglasses frame."),
    ClosedCaption => ("closed-caption", Accessibility, "Closed captions box."), Speech => ("speech", Accessibility, "Voice speech waves."),
    PersonStanding => ("person-standing", Accessibility, "Standing human figure."), LifeBuoy => ("life-buoy", Accessibility, "Assistance life buoy."),
    MoonStar => ("moon-star", Accessibility, "Night mode moon and star."), ScanEye => ("scan-eye", Accessibility, "Optical eye scanner."),
    SunDim => ("sun-dim", Accessibility, "Dimmed brightness sun."), ZoomIn => ("zoom-in", Accessibility, "Zoom in magnifier."),
    ZoomOut => ("zoom-out", Accessibility, "Zoom out magnifier."),

    // ---- Accounts & access (23) ----
    User => ("user", Account, "Single user account."), UserPlus => ("user-plus", Account, "Add user account."),
    UserMinus => ("user-minus", Account, "Remove user account."), UserCheck => ("user-check", Account, "Verified user account."),
    UserX => ("user-x", Account, "Blocked user account."), UserCog => ("user-cog", Account, "Account settings."),
    UserCircle => ("user-circle", Account, "Circular user profile."), UserPen => ("user-pen", Account, "Edit user profile."),
    UserSearch => ("user-search", Account, "Search user account."), UserLock => ("user-lock", Account, "Locked user account."),
    IdCard => ("id-card", Account, "Identity badge card."), BookUser => ("book-user", Account, "User directory book."),
    LogIn => ("log-in", Account, "Sign in arrow."), LogOut => ("log-out", Account, "Sign out arrow."),
    BadgeCheck => ("badge-check", Account, "Verified badge."), BadgeInfo => ("badge-info", Account, "Info seal badge."),
    BadgeAlert => ("badge-alert", Account, "Alert seal badge."), BadgeHelp => ("badge-help", Account, "Help seal badge."),
    Cookie => ("cookie", Account, "Browser privacy cookie."), Settings2 => ("settings-2", Account, "Dual slider settings."),
    BookmarkPlus => ("bookmark-plus", Account, "Add bookmark."), BookmarkMinus => ("bookmark-minus", Account, "Remove bookmark."),
    AtSign => ("at-sign", Account, "At-sign handle."),

    // ---- AI (22) ----
    Bot => ("bot", Ai, "AI assistant bot."), BotCheck => ("bot-check", Ai, "Verified AI bot."),
    BotMessageSquare => ("bot-message-square", Ai, "Conversational AI chat bot."), BotMinus => ("bot-minus", Ai, "Remove AI bot."),
    BotOff => ("bot-off", Ai, "Disabled AI bot."), BotPlus => ("bot-plus", Ai, "Add AI bot."),
    BotX => ("bot-x", Ai, "Error or blocked AI bot."), Brain => ("brain", Ai, "Neural AI brain."),
    BrainCircuit => ("brain-circuit", Ai, "Neural circuit AI processor."), BrainCog => ("brain-cog", Ai, "AI brain configuration."),
    BrainOff => ("brain-off", Ai, "Disabled AI intelligence."), CpuAi => ("cpu-ai", Ai, "AI hardware accelerator chip."),
    FileSparkles => ("file-sparkles", Ai, "AI-generated document."), ImageSparkles => ("image-sparkles", Ai, "AI-generated image."),
    PenSparkles => ("pen-sparkles", Ai, "AI assisted writing pen."), SearchSparkles => ("search-sparkles", Ai, "AI semantic search."),
    Sparkle => ("sparkle", Ai, "Single four-point star sparkle."), Sparkles => ("sparkles", Ai, "AI sparkles."),
    SquareSparkles => ("square-sparkles", Ai, "AI generation canvas."), Prompt => ("prompt", Ai, "AI text prompt input."),
    Wand => ("wand", Ai, "Magic wand."), Wand2 => ("wand-2", Ai, "Magic sparkles wand."),

    // ---- Animals (14) ----
    PawPrint => ("paw-print", Animals, "Animal paw print."), Bird => ("bird", Animals, "Flying bird."),
    Cat => ("cat", Animals, "Cat face."), Dog => ("dog", Animals, "Dog face."),
    Bone => ("bone", Animals, "Dog bone."), Egg => ("egg", Animals, "Smooth egg."),
    Feather => ("feather", Animals, "Bird feather."), Fish => ("fish", Animals, "Swimming fish."),
    FishOff => ("fish-off", Animals, "No fish icon."), Bug => ("bug", Animals, "Insect or software bug."),
    BugOff => ("bug-off", Animals, "No bugs icon."), BugPlay => ("bug-play", Animals, "Debug play icon."),
    Snail => ("snail", Animals, "Garden snail."), Turtle => ("turtle", Animals, "Slow turtle."),

    // ---- Arrows (60) ----
    ChevronDown => ("chevron-down", Arrows, "Downward chevron."), ChevronUp => ("chevron-up", Arrows, "Upward chevron."),
    ChevronRight => ("chevron-right", Arrows, "Rightward chevron."), ChevronLeft => ("chevron-left", Arrows, "Leftward chevron."),
    ChevronsLeft => ("chevrons-left", Arrows, "Double leftward chevrons."), ChevronsRight => ("chevrons-right", Arrows, "Double rightward chevrons."),
    ChevronsUp => ("chevrons-up", Arrows, "Double upward chevrons."), ChevronsDown => ("chevrons-down", Arrows, "Double downward chevrons."),
    ChevronsUpDown => ("chevrons-up-down", Arrows, "Vertical select chevrons."), ArrowRight => ("arrow-right", Arrows, "Rightward arrow."),
    ArrowLeft => ("arrow-left", Arrows, "Leftward arrow."), ArrowUp => ("arrow-up", Arrows, "Upward arrow."),
    ArrowDown => ("arrow-down", Arrows, "Downward arrow."), ArrowUpRight => ("arrow-up-right", Arrows, "Diagonal up-right arrow."),
    ArrowDownLeft => ("arrow-down-left", Arrows, "Diagonal down-left arrow."), ArrowUpLeft => ("arrow-up-left", Arrows, "Diagonal up-left arrow."),
    ArrowDownRight => ("arrow-down-right", Arrows, "Diagonal down-right arrow."), ArrowUpDown => ("arrow-up-down", Arrows, "Bidirectional vertical sort arrows."),
    ArrowLeftRight => ("arrow-left-right", Arrows, "Bidirectional horizontal swap arrows."), ArrowBigUp => ("arrow-big-up", Arrows, "Chunky upward block arrow."),
    ArrowBigDown => ("arrow-big-down", Arrows, "Chunky downward block arrow."), ArrowBigLeft => ("arrow-big-left", Arrows, "Chunky leftward block arrow."),
    ArrowBigRight => ("arrow-big-right", Arrows, "Chunky rightward block arrow."), ArrowDownToLine => ("arrow-down-to-line", Arrows, "Down arrow to line."),
    ArrowUpToLine => ("arrow-up-to-line", Arrows, "Up arrow to line."), ArrowLeftToLine => ("arrow-left-to-line", Arrows, "Left arrow to line."),
    ArrowRightToLine => ("arrow-right-to-line", Arrows, "Right arrow to line."), ArrowDownFromLine => ("arrow-down-from-line", Arrows, "Down arrow from line."),
    ArrowUpFromLine => ("arrow-up-from-line", Arrows, "Up arrow from line."), ArrowDownWideNarrow => ("arrow-down-wide-narrow", Arrows, "Sort descending bars."),
    ArrowUpNarrowWide => ("arrow-up-narrow-wide", Arrows, "Sort ascending bars."), CornerDownLeft => ("corner-down-left", Arrows, "Return corner down-left arrow."),
    CornerUpLeft => ("corner-up-left", Arrows, "Reply corner up-left arrow."), CornerDownRight => ("corner-down-right", Arrows, "Corner down-right arrow."),
    CornerUpRight => ("corner-up-right", Arrows, "Forward corner up-right arrow."), ExternalLink => ("external-link", Arrows, "External-link arrow leaving a rounded box."),
    Undo => ("undo", Arrows, "Undo curved arrow."), Redo => ("redo", Arrows, "Redo curved arrow."),
    RotateCw => ("rotate-cw", Arrows, "Rotate clockwise arc arrow."), RotateCcw => ("rotate-ccw", Arrows, "Rotate counter-clockwise arc arrow."),
    RefreshCw => ("refresh-cw", Arrows, "Refresh circular arrows."), Repeat => ("repeat", Arrows, "Repeat loop arrows."),
    Shuffle => ("shuffle", Arrows, "Shuffle crossing arrows."), Move => ("move", Arrows, "Four-way move arrows."),
    MoveHorizontal => ("move-horizontal", Arrows, "Horizontal resize arrows."), MoveVertical => ("move-vertical", Arrows, "Vertical resize arrows."),
    Expand => ("expand", Arrows, "Four-corner expand arrows."), Shrink => ("shrink", Arrows, "Four-corner shrink arrows."),
    CircleArrowRight => ("circle-arrow-right", Arrows, "Circle with right arrow."), CircleArrowUp => ("circle-arrow-up", Arrows, "Circle with up arrow."),
    CircleArrowDown => ("circle-arrow-down", Arrows, "Circle with down arrow."), CircleArrowLeft => ("circle-arrow-left", Arrows, "Circle with left arrow."),
    SquareArrowUp => ("square-arrow-up", Arrows, "Square with up arrow."), SquareArrowDown => ("square-arrow-down", Arrows, "Square with down arrow."),
    SquareArrowLeft => ("square-arrow-left", Arrows, "Square with left arrow."), SquareArrowRight => ("square-arrow-right", Arrows, "Square with right arrow."),
    SquareArrowOutUpRight => ("square-arrow-out-up-right", Arrows, "Square with outward diagonal arrow."), Maximize2 => ("maximize-2", Arrows, "Expand diagonal arrows."),
    Minimize2 => ("minimize-2", Arrows, "Collapse diagonal arrows."), Split => ("split", Arrows, "Split branching paths."),

    // ---- Brands & Tech (37) ----
    GitHub => ("github", Brands, "GitHub octocat mark."), GitLab => ("gitlab", Brands, "GitLab fox mark."),
    Google => ("google", Brands, "Google G emblem."), OpenAi => ("openai", Brands, "OpenAI ChatGPT blossom."),
    Claude => ("claude", Brands, "Claude AI sunburst."), Gemini => ("gemini", Brands, "Gemini AI star."),
    Anthropic => ("anthropic", Brands, "Anthropic monogram."), HuggingFace => ("huggingface", Brands, "Hugging Face emblem."),
    Perplexity => ("perplexity", Brands, "Perplexity AI prism."), DeepSeek => ("deepseek", Brands, "DeepSeek whale mark."),
    Copilot => ("copilot", Brands, "GitHub Copilot visor."), Apple => ("apple", Brands, "Apple brand mark."),
    Microsoft => ("microsoft", Brands, "Microsoft four-pane window."), Meta => ("meta", Brands, "Meta infinity ribbon."),
    Amazon => ("amazon", Brands, "Amazon smile mark."), Nvidia => ("nvidia", Brands, "NVIDIA spiral eye."),
    Docker => ("docker", Brands, "Docker container whale."), Kubernetes => ("kubernetes", Brands, "Kubernetes helm wheel."),
    Vercel => ("vercel", Brands, "Vercel triangle mark."), Cloudflare => ("cloudflare", Brands, "Cloudflare cloud rays."),
    Firebase => ("firebase", Brands, "Firebase geometric flame."), Supabase => ("supabase", Brands, "Supabase bolt mark."),
    Stripe => ("stripe", Brands, "Stripe S emblem."), Figma => ("figma", Brands, "Figma geometric mark."),
    Linear => ("linear", Brands, "Linear diagonal sphere."), Notion => ("notion", Brands, "Notion cube monogram."),
    VsCode => ("vscode", Brands, "Visual Studio Code ribbon."), XBrand => ("x-twitter", Brands, "X social emblem."),
    Discord => ("discord", Brands, "Discord Clyde emblem."), Slack => ("slack", Brands, "Slack four-petal hash."),
    YouTube => ("youtube", Brands, "YouTube play badge."), LinkedIn => ("linkedin", Brands, "LinkedIn in badge."),
    Instagram => ("instagram", Brands, "Instagram camera badge."), Spotify => ("spotify", Brands, "Spotify audio waves."),
    Telegram => ("telegram", Brands, "Telegram paper plane."), WhatsApp => ("whatsapp", Brands, "WhatsApp chat emblem."),
    Reddit => ("reddit", Brands, "Reddit Snoo mark."),

    // ---- Buildings (16) ----
    Building => ("building", Buildings, "Office tower building."), Building2 => ("building-2", Buildings, "Multi-wing skyscraper building."),
    Factory => ("factory", Buildings, "Industrial factory plant."), Castle => ("castle", Buildings, "Fortress castle towers."),
    Church => ("church", Buildings, "Church chapel steeple."), Hospital => ("hospital", Buildings, "Medical hospital building."),
    Hotel => ("hotel", Buildings, "Hotel accommodation building."), Warehouse => ("warehouse", Buildings, "Logistics warehouse shutter."),
    HousePlus => ("house-plus", Buildings, "House with plus sign."), HouseWifi => ("house-wifi", Buildings, "Smart home with Wi-Fi."),
    HousePlug => ("house-plug", Buildings, "House electrical power."), BrickWall => ("brick-wall", Buildings, "Masonry brick wall."),
    Fence => ("fence", Buildings, "Picket garden fence."), Landmark => ("landmark", Buildings, "Bank building columns."),
    Store => ("store", Buildings, "Storefront awning."), School => ("school", Buildings, "School campus building."),

    // ---- Charts (21) ----
    Activity => ("activity", Charts, "Activity pulse waveform."), BarChart => ("bar-chart", Charts, "Bar chart."),
    PieChart => ("pie-chart", Charts, "Pie chart."), LineChart => ("line-chart", Charts, "Line chart."),
    ChartArea => ("chart-area", Charts, "Filled area chart."), ChartBar => ("chart-bar", Charts, "Horizontal bar chart."),
    ChartBarBig => ("chart-bar-big", Charts, "Wide horizontal bar chart."), ChartBarDecreasing => ("chart-bar-decreasing", Charts, "Decreasing horizontal bars."),
    ChartBarIncreasing => ("chart-bar-increasing", Charts, "Increasing horizontal bars."), ChartColumn => ("chart-column", Charts, "Vertical column chart."),
    ChartColumnBig => ("chart-column-big", Charts, "Wide vertical column chart."), ChartColumnDecreasing => ("chart-column-decreasing", Charts, "Decreasing column chart."),
    ChartColumnIncreasing => ("chart-column-increasing", Charts, "Increasing column chart."), ChartCandlestick => ("chart-candlestick", Charts, "Financial candlestick chart."),
    ChartScatter => ("chart-scatter", Charts, "Scatter plot chart."), ChartSpline => ("chart-spline", Charts, "Smooth spline curve chart."),
    ChartNetwork => ("chart-network", Charts, "Connected network graph."), TrendingUp => ("trending-up", Charts, "Trending up line."),
    TrendingDown => ("trending-down", Charts, "Trending down line."), TrendingUpDown => ("trending-up-down", Charts, "Split up and down trend."),
    Gauge => ("gauge", Charts, "Performance gauge dial."),

    // ---- Communication (28) ----
    MessageSquare => ("message-square", Communication, "Square message bubble."), MessageSquareText => ("message-square-text", Communication, "Square chat with text."),
    MessageSquareMore => ("message-square-more", Communication, "Square chat typing dots."), MessageSquarePlus => ("message-square-plus", Communication, "New square chat message."),
    MessageSquareCode => ("message-square-code", Communication, "Square code snippet chat."), MessageCircle => ("message-circle", Communication, "Round chat bubble."),
    MessageCircleMore => ("message-circle-more", Communication, "Round chat typing dots."), MessageCirclePlus => ("message-circle-plus", Communication, "New round chat bubble."),
    MessageCircleHeart => ("message-circle-heart", Communication, "Round chat with heart."), MessageCircleCheck => ("message-circle-check", Communication, "Round chat verified."),
    MessageCircleCode => ("message-circle-code", Communication, "Round chat code snippet."), MessageCircleOff => ("message-circle-off", Communication, "Muted round chat bubble."),
    Phone => ("phone", Communication, "Phone handset."), PhoneCall => ("phone-call", Communication, "Active ringing phone call."),
    PhoneIncoming => ("phone-incoming", Communication, "Incoming phone call."), PhoneOutgoing => ("phone-outgoing", Communication, "Outgoing phone call."),
    PhoneMissed => ("phone-missed", Communication, "Missed phone call."), PhoneForwarded => ("phone-forwarded", Communication, "Forwarded phone call."),
    PhoneOff => ("phone-off", Communication, "Muted or declined call."), AudioLines => ("audio-lines", Communication, "Voice equalizer bars."),
    AudioWaveform => ("audio-waveform", Communication, "Continuous audio waveform."), Headset => ("headset", Communication, "Support boom headset."),
    Antenna => ("antenna", Communication, "Broadcast roof antenna."), Cctv => ("cctv", Communication, "Security CCTV camera."),
    Megaphone => ("megaphone", Communication, "Announcement megaphone."), MegaphoneOff => ("megaphone-off", Communication, "Muted announcement megaphone."),
    Voicemail => ("voicemail", Communication, "Voicemail tape spools."), Newspaper => ("newspaper", Communication, "News article digest."),

    // ---- Connectivity (12) ----
    Wifi => ("wifi", Connectivity, "Wi-Fi signal arcs."), WifiOff => ("wifi-off", Connectivity, "Wi-Fi disabled."),
    Bluetooth => ("bluetooth", Connectivity, "Bluetooth wireless."), Radio => ("radio", Connectivity, "Radio broadcast waves."),
    Cast => ("cast", Connectivity, "Screen cast wireless."), Cloud => ("cloud", Connectivity, "Cloud sync."),
    CloudUpload => ("cloud-upload", Connectivity, "Cloud upload arrow."), CloudDownload => ("cloud-download", Connectivity, "Cloud download arrow."),
    CloudOff => ("cloud-off", Connectivity, "Cloud offline slash."), Network => ("network", Connectivity, "Hierarchical network nodes."),
    Link => ("link", Connectivity, "Hyperlink chain."), Signal => ("signal", Connectivity, "Cellular signal bars."),

    // ---- Cursors (12) ----
    MousePointer => ("mouse-pointer", Cursors, "Classic arrow cursor."), Pointer => ("pointer", Cursors, "Pointing hand cursor."),
    Hand => ("hand", Cursors, "Open grab hand cursor."), Crosshair => ("crosshair", Cursors, "Precision targeting crosshair."),
    MousePointer2 => ("mouse-pointer-2", Cursors, "Sleek arrow cursor."), MousePointerClick => ("mouse-pointer-click", Cursors, "Click burst pointer."), Grab => ("grab", Cursors, "Closed grab hand."),
    MoveDiagonal => ("move-diagonal", Cursors, "Diagonal resize cursor."), Scan => ("scan", Cursors, "Corner scan frame."), Focus => ("focus", Cursors, "Focus target frame."),
    Lasso => ("lasso", Cursors, "Freehand lasso selector."), PointerOff => ("pointer-off", Cursors, "Disabled pointer cursor."),

    // ---- Design (12) ----
    Palette => ("palette", Design, "Artist color palette."), Brush => ("brush", Design, "Paint brush."),
    PaintBucket => ("paint-bucket", Design, "Fill paint bucket."), Pipette => ("pipette", Design, "Eyedropper color picker."),
    PenTool => ("pen-tool", Design, "Vector bezier pen nib."), Eraser => ("eraser", Design, "Canvas eraser."),
    Ruler => ("ruler", Design, "Measurement ruler."), Crop => ("crop", Design, "Image crop frame."),
    Layers => ("layers", Design, "Stacked layers."), Scissors => ("scissors", Design, "Scissors cut."),
    Pencil => ("pencil", Design, "Pencil edit."), Spline => ("spline", Design, "Vector spline curve."),

    // ---- Coding & development (22) ----
    Command => ("command", Development, "Command key mark."), Terminal => ("terminal", Development, "Command terminal prompt."),
    Code => ("code", Development, "Code angle brackets."), Braces => ("braces", Development, "Curly braces {}."),
    Brackets => ("brackets", Development, "Square brackets []."), Binary => ("binary", Development, "Binary 10 digits."),
    Regex => ("regex", Development, "Regular expression pattern."), Variable => ("variable", Development, "Code variable x."),
    Database => ("database", Development, "Database cylinder."), Server => ("server", Development, "Server rack."),
    Container => ("container", Development, "Container workload."), Webhook => ("webhook", Development, "Webhook event cycle."),
    Workflow => ("workflow", Development, "Connected workflow nodes."), Blocks => ("blocks", Development, "Modular building blocks."),
    Puzzle => ("puzzle", Development, "Plugin jigsaw piece."), GitBranch => ("git-branch", Development, "Git branch."),
    GitCommit => ("git-commit", Development, "Git commit node."), GitPullRequest => ("git-pull-request", Development, "Git pull request."),
    GitMerge => ("git-merge", Development, "Git merge."), QrCode => ("qr-code", Development, "QR code matrix."),
    Rocket => ("rocket", Development, "Rocket deployment launch."),

    // ---- Devices (48) ----
    Monitor => ("monitor", Devices, "Desktop monitor."), MonitorCheck => ("monitor-check", Devices, "Verified desktop monitor."),
    MonitorPlay => ("monitor-play", Devices, "Monitor media playback."), MonitorOff => ("monitor-off", Devices, "Monitor display off."),
    MonitorSmartphone => ("monitor-smartphone", Devices, "Responsive multi-device display."), Laptop => ("laptop", Devices, "Laptop computer."),
    Smartphone => ("smartphone", Devices, "Smartphone device."), SmartphoneCharging => ("smartphone-charging", Devices, "Charging smartphone."),
    Keyboard => ("keyboard", Devices, "Mechanical keyboard."), Mouse => ("mouse", Devices, "Computer mouse."),
    Printer => ("printer", Devices, "Desktop printer."), Watch => ("watch", Devices, "Smartwatch wearable."),
    Usb => ("usb", Devices, "USB connector."), Plug => ("plug", Devices, "Power plug."),
    Unplug => ("unplug", Devices, "Disconnected power plug."), EthernetPort => ("ethernet-port", Devices, "RJ45 ethernet jack."),
    HdmiPort => ("hdmi-port", Devices, "HDMI video port."), Cpu => ("cpu", Devices, "CPU processor chip."),
    Microchip => ("microchip", Devices, "Integrated microchip."), MemoryStick => ("memory-stick", Devices, "RAM memory stick."),
    CircuitBoard => ("circuit-board", Devices, "Printed circuit board."), HardDrive => ("hard-drive", Devices, "Hard drive storage."),
    HardDriveDownload => ("hard-drive-download", Devices, "Download to hard drive."), HardDriveUpload => ("hard-drive-upload", Devices, "Upload from hard drive."),
    ServerCog => ("server-cog", Devices, "Server settings gear."), ServerOff => ("server-off", Devices, "Offline server rack."),
    Battery => ("battery", Devices, "Battery charge."), BatteryCharging => ("battery-charging", Devices, "Charging battery bolt."),
    BatteryFull => ("battery-full", Devices, "Full three-bar battery."), BatteryMedium => ("battery-medium", Devices, "Medium two-bar battery."),
    BatteryLow => ("battery-low", Devices, "Low single-bar battery."), BatteryWarning => ("battery-warning", Devices, "Battery warning alert."),
    BluetoothConnected => ("bluetooth-connected", Devices, "Connected Bluetooth."), BluetoothOff => ("bluetooth-off", Devices, "Disabled Bluetooth."),
    BluetoothSearching => ("bluetooth-searching", Devices, "Scanning Bluetooth."), Router => ("router", Devices, "Wi-Fi router box."),
    SatelliteDish => ("satellite-dish", Devices, "Satellite receiver dish."), RadioTower => ("radio-tower", Devices, "Cellular broadcast tower."),
    Nfc => ("nfc", Devices, "Near-field contactless waves."), Webcam => ("webcam", Devices, "Desktop webcam lens."),
    Projector => ("projector", Devices, "Video projector unit."), Flashlight => ("flashlight", Devices, "Handheld torch flashlight."),
    Gamepad => ("gamepad", Devices, "Classic game controller."), Joystick => ("joystick", Devices, "Arcade control joystick."),
    Power => ("power", Devices, "Power button."), PowerOff => ("power-off", Devices, "Power off slash."),
    Tv => ("tv", Devices, "Television display."), Speaker => ("speaker", Devices, "Audio speaker."),

    // ---- Education (12) ----
    GraduationCap => ("graduation-cap", Education, "Academic graduation cap."), BookOpen => ("book-open", Education, "Open book documentation."),
    Notebook => ("notebook", Education, "Bound spiral notebook."), Award => ("award", Education, "Academic award ribbon."),
    BookMarked => ("book-marked", Education, "Bookmarked textbook."), Library => ("library", Education, "Library bookshelves."), Presentation => ("presentation", Education, "Presentation easel board."),
    Chalkboard => ("chalkboard", Education, "Classroom chalkboard."), PencilRuler => ("pencil-ruler", Education, "Drafting pencil and ruler."), Lightbulb => ("lightbulb", Education, "Idea lightbulb."),
    Certificate => ("certificate", Education, "Diploma certificate."), BookText => ("book-text", Education, "Study handbook."),

    // ---- Emoji (12) ----
    Smile => ("smile", Emoji, "Smiling face."), Frown => ("frown", Emoji, "Frowning face."), Meh => ("meh", Emoji, "Neutral face."),
    Laugh => ("laugh", Emoji, "Laughing face."), Angry => ("angry", Emoji, "Angry face."), Annoyed => ("annoyed", Emoji, "Annoyed face."),
    SmilePlus => ("smile-plus", Emoji, "Add emoji reaction."), Wink => ("wink", Emoji, "Winking face."), HeartEyes => ("heart-eyes", Emoji, "Heart-eyes face."),
    Surprised => ("surprised", Emoji, "Surprised face."), PartyPopper => ("party-popper", Emoji, "Celebration party popper."), Ghost => ("ghost", Emoji, "Playful ghost."),

    // ---- File icons (76) ----
    Folder => ("folder", Files, "Folder."), FolderOpen => ("folder-open", Files, "Open folder."), FolderPlus => ("folder-plus", Files, "Folder with plus."), FolderMinus => ("folder-minus", Files, "Folder with minus."),
    FolderCheck => ("folder-check", Files, "Folder with check."), FolderSearch => ("folder-search", Files, "Folder with search magnifier."), FolderArchive => ("folder-archive", Files, "Archived folder."), FolderClock => ("folder-clock", Files, "Recent folder history."),
    FolderCode => ("folder-code", Files, "Source code folder."), FolderCog => ("folder-cog", Files, "Folder settings."), FolderDot => ("folder-dot", Files, "Active folder with dot."), FolderDown => ("folder-down", Files, "Download folder."),
    FolderUp => ("folder-up", Files, "Upload folder."), FolderGit => ("folder-git", Files, "Git repository folder."), FolderHeart => ("folder-heart", Files, "Favorite folder."), FolderKey => ("folder-key", Files, "Encrypted key folder."),
    FolderLock => ("folder-lock", Files, "Locked private folder."), FolderRoot => ("folder-root", Files, "Root network folder."), FolderSync => ("folder-sync", Files, "Synced cloud folder."), FolderTree => ("folder-tree", Files, "Nested folder hierarchy."),
    FolderX => ("folder-x", Files, "Delete or reject folder."), Files => ("files", Files, "Multiple stacked files."), File => ("file", Files, "File document."), FileText => ("file-text", Files, "Text document with lines."),
    FileCode => ("file-code", Files, "Code document."), FilePlus => ("file-plus", Files, "New file with plus."), FileMinus => ("file-minus", Files, "Remove file with minus."), FileCheck => ("file-check", Files, "Verified file with check."),
    FileX => ("file-x", Files, "Rejected file with X."), FileSearch => ("file-search", Files, "Search inside file."), FileArchive => ("file-archive", Files, "Compressed archive file."), FileAudio => ("file-audio", Files, "Audio file."),
    FileVideo => ("file-video", Files, "Video file."), FileImage => ("file-image", Files, "Image file."), FileSpreadsheet => ("file-spreadsheet", Files, "Spreadsheet grid file."), FileJson => ("file-json", Files, "JSON data file."),
    FileBadge => ("file-badge", Files, "Certified badge file."), FileBox => ("file-box", Files, "3D package model file."), FileChartColumn => ("file-chart-column", Files, "Column chart report file."), FileChartLine => ("file-chart-line", Files, "Line chart report file."),
    FileChartPie => ("file-chart-pie", Files, "Pie chart report file."), FileClock => ("file-clock", Files, "Scheduled or history file."), FileCog => ("file-cog", Files, "Configuration file."), FileDiff => ("file-diff", Files, "File diff changes."),
    FileDigit => ("file-digit", Files, "Binary numeric file."), FileDown => ("file-down", Files, "Download document file."), FileUp => ("file-up", Files, "Upload document file."), FileWarning => ("file-warning", Files, "Warning alert file."),
    FileHeart => ("file-heart", Files, "Favorite document file."), FileKey => ("file-key", Files, "Key certificate file."), FileLock => ("file-lock", Files, "Locked encrypted file."), FileMusic => ("file-music", Files, "Music score file."),
    FilePen => ("file-pen", Files, "Editable draft file."), FilePlay => ("file-play", Files, "Playable media file."), FileQuestion => ("file-question", Files, "Unknown file type."), FileScan => ("file-scan", Files, "OCR scanned document."),
    FileTerminal => ("file-terminal", Files, "Executable script file."), FileUser => ("file-user", Files, "Resume or profile file."), ImageDown => ("image-down", Files, "Download image file."), ImageUp => ("image-up", Files, "Upload image file."),
    ImagePlus => ("image-plus", Files, "Add new image."), ImageOff => ("image-off", Files, "Missing or broken image."), Images => ("images", Files, "Photo gallery stack."), Download => ("download", Files, "Download arrow into tray."),
    Upload => ("upload", Files, "Upload arrow from tray."), Archive => ("archive", Files, "Archive box."), ArchiveRestore => ("archive-restore", Files, "Restore from archive box."), ArchiveX => ("archive-x", Files, "Delete archive box."),
    Save => ("save", Files, "Save disk."), SaveAll => ("save-all", Files, "Save all open files."), SaveOff => ("save-off", Files, "Unsaved or disabled save."), Copy => ("copy", Files, "Copy overlapping rounded sheets."),
    Clipboard => ("clipboard", Files, "Clipboard document."), Paperclip => ("paperclip", Files, "Paperclip attachment."), Trash => ("trash", Files, "Trash bin."), Trash2 => ("trash-2", Files, "Ribbed trash bin."),

    // ---- Finance (42) ----
    CreditCard => ("credit-card", Finance, "Credit payment card."), Wallet => ("wallet", Finance, "Digital wallet."), Coins => ("coins", Finance, "Stacked coins."), Banknote => ("banknote", Finance, "Paper currency bill."),
    PiggyBank => ("piggy-bank", Finance, "Savings piggy bank."), Receipt => ("receipt", Finance, "Printed receipt."), DollarSign => ("dollar-sign", Finance, "Dollar currency symbol."), BadgeDollarSign => ("badge-dollar-sign", Finance, "Price badge."),
    Briefcase => ("briefcase", Finance, "Business briefcase."), Scale => ("scale", Finance, "Balance scale."), Vault => ("vault", Finance, "Bank safe vault."), BadgeEuro => ("badge-euro", Finance, "Euro currency badge."),
    Bitcoin => ("bitcoin", Finance, "Bitcoin cryptocurrency symbol."), Euro => ("euro", Finance, "Euro currency symbol."), PoundSterling => ("pound-sterling", Finance, "British pound sterling."), IndianRupee => ("indian-rupee", Finance, "Indian rupee symbol."),
    JapaneseYen => ("japanese-yen", Finance, "Japanese yen symbol."), RussianRuble => ("russian-ruble", Finance, "Russian ruble symbol."), SwissFranc => ("swiss-franc", Finance, "Swiss franc symbol."), TurkishLira => ("turkish-lira", Finance, "Turkish lira symbol."),
    PhilippinePeso => ("philippine-peso", Finance, "Philippine peso symbol."), BadgeCent => ("badge-cent", Finance, "Cent seal badge."), BadgeIndianRupee => ("badge-indian-rupee", Finance, "Indian rupee seal badge."), BadgeJapaneseYen => ("badge-japanese-yen", Finance, "Japanese yen seal badge."),
    BadgePoundSterling => ("badge-pound-sterling", Finance, "Pound sterling seal badge."), BadgeRussianRuble => ("badge-russian-ruble", Finance, "Russian ruble seal badge."), CircleDollarSign => ("circle-dollar-sign", Finance, "Dollar coin circle."), CircleEuro => ("circle-euro", Finance, "Euro coin circle."),
    CirclePoundSterling => ("circle-pound-sterling", Finance, "Pound coin circle."), BanknoteArrowDown => ("banknote-arrow-down", Finance, "Incoming banknote deposit."), BanknoteArrowUp => ("banknote-arrow-up", Finance, "Outgoing banknote transfer."), BanknoteX => ("banknote-x", Finance, "Declined banknote."),
    CreditCardCheck => ("credit-card-check", Finance, "Approved payment card."), CreditCardPlus => ("credit-card-plus", Finance, "Add payment card."), CreditCardX => ("credit-card-x", Finance, "Declined payment card."), Atm => ("atm", Finance, "Automated teller machine."),
    NfcPay => ("nfc-pay", Finance, "Contactless NFC payment."), ReceiptDollar => ("receipt-dollar", Finance, "Dollar itemized receipt."), ReceiptEuro => ("receipt-euro", Finance, "Euro itemized receipt."), ReceiptPound => ("receipt-pound", Finance, "Pound itemized receipt."),
    WalletCards => ("wallet-cards", Finance, "Cardholder digital wallet."), WalletMinimal => ("wallet-minimal", Finance, "Minimal clasp wallet."),

    // ---- Food & beverage (42) ----
    Coffee => ("coffee", FoodBeverage, "Hot coffee mug."), Utensils => ("utensils", FoodBeverage, "Fork and knife dining."), Pizza => ("pizza", FoodBeverage, "Pizza slice."), Cake => ("cake", FoodBeverage, "Birthday cake."),
    Wine => ("wine", FoodBeverage, "Wine glass."), Beer => ("beer", FoodBeverage, "Beer mug."), CupSoda => ("cup-soda", FoodBeverage, "Soda cup with straw."), AppleFruit => ("apple-fruit", FoodBeverage, "Fresh apple fruit."),
    Cherry => ("cherry", FoodBeverage, "Twin cherries."), IceCream => ("ice-cream", FoodBeverage, "Ice cream cone."), Croissant => ("croissant", FoodBeverage, "Flaky croissant pastry."), Soup => ("soup", FoodBeverage, "Steaming soup bowl."),
    ChefHat => ("chef-hat", FoodBeverage, "Chef toque hat."), GlassWater => ("glass-water", FoodBeverage, "Glass of water."), Banana => ("banana", FoodBeverage, "Ripe banana fruit."), Carrot => ("carrot", FoodBeverage, "Fresh garden carrot."),
    Citrus => ("citrus", FoodBeverage, "Sliced citrus wedge."), Grape => ("grape", FoodBeverage, "Bunch of grapes."), Wheat => ("wheat", FoodBeverage, "Wheat grain stalk."), WheatOff => ("wheat-off", FoodBeverage, "Gluten-free wheat off."),
    Candy => ("candy", FoodBeverage, "Wrapped sweet candy."), CandyCane => ("candy-cane", FoodBeverage, "Striped candy cane."), Lollipop => ("lollipop", FoodBeverage, "Swirl lollipop treat."), Donut => ("donut", FoodBeverage, "Glazed ring donut."),
    Cupcake => ("cupcake", FoodBeverage, "Frosted cupcake."), Popcorn => ("popcorn", FoodBeverage, "Cinema popcorn tub."), Popsicle => ("popsicle", FoodBeverage, "Frozen popsicle bar."), Hamburger => ("hamburger", FoodBeverage, "Classic burger."),
    Sandwich => ("sandwich", FoodBeverage, "Triangular club sandwich."), Salad => ("salad", FoodBeverage, "Fresh garden salad bowl."), Cheese => ("cheese", FoodBeverage, "Swiss cheese wedge."), EggFried => ("egg-fried", FoodBeverage, "Sunny-side fried egg."),
    Drumstick => ("drumstick", FoodBeverage, "Roasted chicken drumstick."), Ham => ("ham", FoodBeverage, "Sliced ham leg."), Shrimp => ("shrimp", FoodBeverage, "Curled seafood shrimp."), Martini => ("martini", FoodBeverage, "Cocktail martini glass."),
    Milk => ("milk", FoodBeverage, "Milk bottle carton."), MilkOff => ("milk-off", FoodBeverage, "Dairy-free milk off."), WineOff => ("wine-off", FoodBeverage, "Alcohol-free wine off."), CookingPot => ("cooking-pot", FoodBeverage, "Covered cooking pot."),
    Microwave => ("microwave", FoodBeverage, "Kitchen microwave oven."), UtensilsCrossed => ("utensils-crossed", FoodBeverage, "Crossed dining utensils."),

    // ---- Gaming (42) ----
    Gamepad2 => ("gamepad-2", Gaming, "Game controller."), Trophy => ("trophy", Gaming, "Championship trophy cup."), Crown => ("crown", Gaming, "Royal crown VIP."), Gem => ("gem", Gaming, "Faceted diamond gem."),
    Dice1 => ("dice-1", Gaming, "Single pip die."), Dice2 => ("dice-2", Gaming, "Two pip die."), Dice3 => ("dice-3", Gaming, "Three pip die."), Dice4 => ("dice-4", Gaming, "Four pip die."),
    Dice5 => ("dice-5", Gaming, "Five pip die."), Dice6 => ("dice-6", Gaming, "Six pip die."), Dices => ("dices", Gaming, "Pair of gaming dice."), Sword => ("sword", Gaming, "RPG hero sword."),
    ShieldHalf => ("shield-half", Gaming, "Half-crest armor shield."), Skull => ("skull", Gaming, "Game over skull."), Spade => ("spade", Gaming, "Playing card spade."), Club => ("club", Gaming, "Playing card club."),
    DiamondCard => ("diamond-card", Gaming, "Playing card diamond."), PlayingCard => ("playing-card", Gaming, "Tabletop playing card."), ChessKing => ("chess-king", Gaming, "Chess king piece."), ChessQueen => ("chess-queen", Gaming, "Chess queen piece."),
    ChessRook => ("chess-rook", Gaming, "Chess rook castle piece."), ChessBishop => ("chess-bishop", Gaming, "Chess bishop piece."), ChessKnight => ("chess-knight", Gaming, "Chess knight piece."), ChessPawn => ("chess-pawn", Gaming, "Chess pawn piece."),
    Tally1 => ("tally-1", Gaming, "Single score tally mark."), Tally2 => ("tally-2", Gaming, "Two score tally marks."), Tally3 => ("tally-3", Gaming, "Three score tally marks."), Tally4 => ("tally-4", Gaming, "Four score tally marks."),
    Tally5 => ("tally-5", Gaming, "Five score tally group."), Bomb => ("bomb", Gaming, "Explosive arcade bomb."), BowArrow => ("bow-arrow", Gaming, "Archery bow and arrow."), Podium => ("podium", Gaming, "Winners podium steps."),
    Scroll => ("scroll", Gaming, "Quest parchment scroll."), ScrollText => ("scroll-text", Gaming, "Quest lore scroll."), ShieldPlus => ("shield-plus", Gaming, "Buffed armor shield."), ShieldMinus => ("shield-minus", Gaming, "Debuffed armor shield."),
    ShieldQuestion => ("shield-question", Gaming, "Unknown status shield."), ShieldX => ("shield-x", Gaming, "Broken armor shield."), TicTacToe => ("tic-tac-toe", Gaming, "Tic-tac-toe board."), VenetianMask => ("venetian-mask", Gaming, "Masquerade gaming mask."),
    Tombstone => ("tombstone", Gaming, "Respawn tombstone."), StarPlus => ("star-plus", Gaming, "Bonus star score."),

    // ---- Home (38) ----
    Home => ("home", Home, "Home house."), Lamp => ("lamp", Home, "Table lamp."), Sofa => ("sofa", Home, "Living room sofa."), Bed => ("bed", Home, "Single bedroom bed."),
    Bath => ("bath", Home, "Bathtub and shower."), DoorOpen => ("door-open", Home, "Open front door."), DoorClosed => ("door-closed", Home, "Closed door."), Armchair => ("armchair", Home, "Lounge armchair."),
    Fan => ("fan", Home, "Cooling home fan."), Refrigerator => ("refrigerator", Home, "Kitchen refrigerator."), WashingMachine => ("washing-machine", Home, "Laundry washing machine."), Blinds => ("blinds", Home, "Window venetian blinds."),
    BedSingle => ("bed-single", Home, "Single twin bed."), RockingChair => ("rocking-chair", Home, "Porch rocking chair."), Wardrobe => ("wardrobe", Home, "Bedroom closet wardrobe."), Mirror => ("mirror", Home, "Standing vanity mirror."),
    DoorLocked => ("door-locked", Home, "Smart locked door."), HouseHeart => ("house-heart", Home, "Warm home heart."), LampCeiling => ("lamp-ceiling", Home, "Hanging ceiling pendant lamp."), LampDesk => ("lamp-desk", Home, "Articulated desk lamp."),
    LampFloor => ("lamp-floor", Home, "Standing floor lamp."), LampWallDown => ("lamp-wall-down", Home, "Downward wall sconce."), LampWallUp => ("lamp-wall-up", Home, "Upward wall sconce."), LightbulbOff => ("lightbulb-off", Home, "Switched-off lightbulb."),
    AirVent => ("air-vent", Home, "HVAC air conditioner vent."), Blender => ("blender", Home, "Kitchen countertop blender."), Heater => ("heater", Home, "Radiator space heater."), ShowerHead => ("shower-head", Home, "Bathroom shower head."),
    Toilet => ("toilet", Home, "Bathroom toilet fixture."), TowelRack => ("towel-rack", Home, "Hanging bath towel rack."), SoapDispenser => ("soap-dispenser", Home, "Liquid soap pump."), FireExtinguisher => ("fire-extinguisher", Home, "Home fire extinguisher."),
    Broom => ("broom", Home, "Sweeping house broom."), PaintRoller => ("paint-roller", Home, "Wall paint roller."), BrushCleaning => ("brush-cleaning", Home, "Scrubbing cleaning brush."), Toothbrush => ("toothbrush", Home, "Bathroom toothbrush."),
    PoolLadder => ("pool-ladder", Home, "Swimming pool ladder."), HouseShield => ("house-shield", Home, "Protected smart home."),

    // ---- Languages & Frameworks (60) ----
    Rust => ("rust", Languages, "Rust language gear."), Python => ("python", Languages, "Python twin serpents."), TypeScript => ("typescript", Languages, "TypeScript TS badge."), JavaScript => ("javascript", Languages, "JavaScript JS badge."),
    GoLang => ("go", Languages, "Go language monogram."), CLang => ("c-lang", Languages, "C language hexagon."), Cpp => ("cpp", Languages, "C++ language hexagon."), CSharp => ("csharp", Languages, "C# language hexagon."),
    Java => ("java", Languages, "Java steaming cup."), Kotlin => ("kotlin", Languages, "Kotlin K-ribbon mark."), Swift => ("swift", Languages, "Swift swooping bird."), Dart => ("dart", Languages, "Dart folded prism."),
    Php => ("php", Languages, "PHP oval monogram."), Ruby => ("ruby", Languages, "Ruby faceted gemstone."), Zig => ("zig", Languages, "Zig lightning Z mark."), Elixir => ("elixir", Languages, "Elixir crystal droplet."),
    Scala => ("scala", Languages, "Scala stacked ribbons."), Haskell => ("haskell", Languages, "Haskell lambda bind mark."), Lua => ("lua", Languages, "Lua orbiting moon."), Rlang => ("r-lang", Languages, "R statistical language."),
    Julia => ("julia", Languages, "Julia three-circle triad."), Perl => ("perl", Languages, "Perl onion emblem."), Html5 => ("html5", Languages, "HTML5 shield mark."), Css3 => ("css3", Languages, "CSS3 shield mark."),
    Sql => ("sql", Languages, "SQL database query."), GraphQl => ("graphql", Languages, "GraphQL hexagonal lattice."), WebAssembly => ("wasm", Languages, "WebAssembly WA badge."), Bash => ("bash", Languages, "Bash shell hexagon."),
    Solidity => ("solidity", Languages, "Solidity crystal diamond."), Markdown => ("markdown", Languages, "Markdown M-arrow badge."), ReactBrand => ("react", Languages, "React orbital atom."), VueBrand => ("vue", Languages, "Vue nested chevrons."),
    NextJs => ("nextjs", Languages, "Next.js circle monogram."), Tailwind => ("tailwind", Languages, "Tailwind CSS wave."), Angular => ("angular", Languages, "Angular shield mark."), Svelte => ("svelte", Languages, "Svelte curved S ribbon."),
    Nuxt => ("nuxt", Languages, "Nuxt twin peaks mark."), Astro => ("astro", Languages, "Astro rocket mark."), Remix => ("remix", Languages, "Remix R monogram."), SolidJs => ("solidjs", Languages, "SolidJS layered ribbons."),
    Vite => ("vite", Languages, "Vite lightning V mark."), Flutter => ("flutter", Languages, "Flutter folded chevrons."), NodeJs => ("nodejs", Languages, "Node.js hexagon mark."), Deno => ("deno", Languages, "Deno dinosaur emblem."),
    Bun => ("bun", Languages, "Bun runtime bao mark."), Django => ("django", Languages, "Django dj badge."), FastApi => ("fastapi", Languages, "FastAPI lightning circle."), Flask => ("flask", Languages, "Flask stylized horn."),
    Spring => ("spring", Languages, "Spring leaf circle."), Laravel => ("laravel", Languages, "Laravel isometric cubes."), Rails => ("rails", Languages, "Ruby on Rails track."), DotNet => ("dotnet", Languages, ".NET framework badge."),
    Express => ("express", Languages, "Express.js ex emblem."), NestJs => ("nestjs", Languages, "NestJS crest mark."), Electron => ("electron", Languages, "Electron orbital atom."), Tauri => ("tauri", Languages, "Tauri twin crescent orbits."),
    Prisma => ("prisma", Languages, "Prisma 3D prism mark."), Postgres => ("postgresql", Languages, "PostgreSQL elephant mark."), MongoDb => ("mongodb", Languages, "MongoDB centered leaf."), Redis => ("redis", Languages, "Redis stacked layers."),

    // ---- Layout (55) ----
    Menu => ("menu", Layout, "Hamburger menu."), Grid => ("grid", Layout, "2x2 rounded grid."), Layout => ("layout", Layout, "Dashboard layout."), LayoutGrid => ("layout-grid", Layout, "Asymmetric bento grid."),
    LayoutList => ("layout-list", Layout, "Thumbnail list layout."), PanelLeft => ("panel-left", Layout, "Left sidebar panel."), PanelRight => ("panel-right", Layout, "Right sidebar panel."), PanelTop => ("panel-top", Layout, "Top header panel."),
    PanelBottom => ("panel-bottom", Layout, "Bottom dock panel."), SidebarOpen => ("sidebar-open", Layout, "Open sidebar panel."), SidebarClose => ("sidebar-close", Layout, "Close sidebar panel."), AppWindow => ("app-window", Layout, "Desktop application window."),
    Columns => ("columns", Layout, "Two vertical columns."), Rows => ("rows", Layout, "Two horizontal rows."), Table => ("table", Layout, "Data table grid."), Kanban => ("kanban", Layout, "Kanban board columns."),
    SquareStack => ("square-stack", Layout, "Stacked rounded cards."), GripVertical => ("grip-vertical", Layout, "Vertical drag handle dots."), GripHorizontal => ("grip-horizontal", Layout, "Horizontal drag handle dots."), MoreHorizontal => ("more-horizontal", Layout, "More horizontal dots."),
    MoreVertical => ("more-vertical", Layout, "More vertical dots."), Maximize => ("maximize", Layout, "Maximize viewfinder corners."), Minimize => ("minimize", Layout, "Minimize bar."), AlignStartHorizontal => ("align-start-horizontal", Layout, "Align top edge horizontal."),
    AlignCenterHorizontal => ("align-center-horizontal", Layout, "Align center horizontal axis."), AlignEndHorizontal => ("align-end-horizontal", Layout, "Align bottom edge horizontal."), AlignStartVertical => ("align-start-vertical", Layout, "Align left edge vertical."), AlignCenterVertical => ("align-center-vertical", Layout, "Align center vertical axis."),
    AlignEndVertical => ("align-end-vertical", Layout, "Align right edge vertical."), ArrowDownAZ => ("arrow-down-a-z", Layout, "Sort alphabetically A to Z."), ArrowUpAZ => ("arrow-up-a-z", Layout, "Sort reverse alphabetically Z to A."), ArrowDown01 => ("arrow-down-0-1", Layout, "Sort numerically ascending."),
    ArrowUp01 => ("arrow-up-0-1", Layout, "Sort numerically descending."), Columns3 => ("columns-3", Layout, "Three-column grid layout."), Columns4 => ("columns-4", Layout, "Four-column grid layout."), Rows3 => ("rows-3", Layout, "Three-row stack layout."),
    Rows4 => ("rows-4", Layout, "Four-row stack layout."), Grid2x2 => ("grid-2x2", Layout, "Uniform 2x2 grid."), Grid3x3 => ("grid-3x3", Layout, "Uniform 3x3 matrix grid."), Grid3x3Off => ("grid-3x3-off", Layout, "Hidden grid lines."),
    LayoutDashboard => ("layout-dashboard", Layout, "Multi-card dashboard layout."), LayoutTemplate => ("layout-template", Layout, "Header and two-pane template."), LayoutPanelLeft => ("layout-panel-left", Layout, "Sidebar plus stacked panels."), LayoutPanelTop => ("layout-panel-top", Layout, "Header plus split panels."),
    PanelLeftClose => ("panel-left-close", Layout, "Collapse left panel."), PanelLeftOpen => ("panel-left-open", Layout, "Expand left panel."), PanelRightClose => ("panel-right-close", Layout, "Collapse right panel."), PanelRightOpen => ("panel-right-open", Layout, "Expand right panel."),
    PanelTopClose => ("panel-top-close", Layout, "Collapse top panel."), PanelTopOpen => ("panel-top-open", Layout, "Expand top panel."), PanelBottomClose => ("panel-bottom-close", Layout, "Collapse bottom panel."), PanelBottomOpen => ("panel-bottom-open", Layout, "Expand bottom panel."),
    ToggleLeft => ("toggle-left", Layout, "Toggle switch off."), ToggleRight => ("toggle-right", Layout, "Toggle switch on."), SplitSquareHorizontal => ("split-square-horizontal", Layout, "Split horizontal viewports."),

    // ---- Letters & digits (52) ----
    ALargeSmall => ("a-large-small", LettersDigits, "Font size Aa glyph."), CaseSensitive => ("case-sensitive", LettersDigits, "Case-sensitive Aa match."), WholeWord => ("whole-word", LettersDigits, "Whole word match bracket."), TypeOutline => ("type-outline", LettersDigits, "Outlined serif letter T."),
    SpellCheck => ("spell-check", LettersDigits, "Spellcheck A with checkmark."), CaseUpper => ("case-upper", LettersDigits, "Uppercase AB letters."), CaseLower => ("case-lower", LettersDigits, "Lowercase ab letters."), Subscript => ("subscript", LettersDigits, "Subscript x2 notation."),
    Superscript => ("superscript", LettersDigits, "Superscript x2 notation."), LanguagesGlobe => ("languages-globe", LettersDigits, "Translation script glyph."), ListFilter => ("list-filter", LettersDigits, "Alphabetical list filter."), Ampersand => ("ampersand", LettersDigits, "Ampersand (&) symbol."),
    LetterA => ("letter-a", LettersDigits, "Capital letter A."), LetterB => ("letter-b", LettersDigits, "Capital letter B."), LetterC => ("letter-c", LettersDigits, "Capital letter C."), LetterD => ("letter-d", LettersDigits, "Capital letter D."),
    LetterE => ("letter-e", LettersDigits, "Capital letter E."), LetterF => ("letter-f", LettersDigits, "Capital letter F."), LetterG => ("letter-g", LettersDigits, "Capital letter G."), LetterH => ("letter-h", LettersDigits, "Capital letter H."),
    LetterI => ("letter-i", LettersDigits, "Capital letter I."), LetterJ => ("letter-j", LettersDigits, "Capital letter J."), LetterK => ("letter-k", LettersDigits, "Capital letter K."), LetterL => ("letter-l", LettersDigits, "Capital letter L."),
    LetterM => ("letter-m", LettersDigits, "Capital letter M."), LetterN => ("letter-n", LettersDigits, "Capital letter N."), LetterO => ("letter-o", LettersDigits, "Capital letter O."), LetterP => ("letter-p", LettersDigits, "Capital letter P."),
    LetterQ => ("letter-q", LettersDigits, "Capital letter Q."), LetterR => ("letter-r", LettersDigits, "Capital letter R."), LetterS => ("letter-s", LettersDigits, "Capital letter S."), LetterT => ("letter-t", LettersDigits, "Capital letter T."),
    LetterU => ("letter-u", LettersDigits, "Capital letter U."), LetterV => ("letter-v", LettersDigits, "Capital letter V."), LetterW => ("letter-w", LettersDigits, "Capital letter W."), LetterX => ("letter-x", LettersDigits, "Capital letter X."),
    LetterY => ("letter-y", LettersDigits, "Capital letter Y."), LetterZ => ("letter-z", LettersDigits, "Capital letter Z."), Heading3 => ("heading-3", LettersDigits, "Heading level 3."), Heading4 => ("heading-4", LettersDigits, "Heading level 4."),
    Heading5 => ("heading-5", LettersDigits, "Heading level 5."), Heading6 => ("heading-6", LettersDigits, "Heading level 6."), Lambda => ("lambda", LettersDigits, "Greek lambda symbol."), Omega => ("omega", LettersDigits, "Greek omega symbol."),
    Phi => ("phi", LettersDigits, "Greek phi symbol."), Abc => ("abc", LettersDigits, "ABC alphabet badge."), Digits123 => ("digits-123", LettersDigits, "123 numeric digits."), ExclamationMark => ("exclamation-mark", LettersDigits, "Exclamation mark glyph."),
    FunctionF => ("function-f", LettersDigits, "Mathematical function f box."), CircleA => ("circle-a", LettersDigits, "Circled letter A."), CircleB => ("circle-b", LettersDigits, "Circled letter B."), CircleC => ("circle-c", LettersDigits, "Circled letter C."),

    // ---- Logistics (12) ----
    Package => ("package", Logistics, "Shipping package box."), Truck => ("truck", Logistics, "Delivery shipping truck."),
    Barcode => ("barcode", Logistics, "Product barcode stripes."), ScanLine => ("scan-line", Logistics, "Scanner viewfinder with laser line."),
    PackageOpen => ("package-open", Logistics, "Opened shipping parcel."), PackageCheck => ("package-check", Logistics, "Delivered verified parcel."), PackagePlus => ("package-plus", Logistics, "Add shipment parcel."),
    PackageX => ("package-x", Logistics, "Cancelled shipment parcel."), Boxes => ("boxes", Logistics, "Stacked inventory boxes."), Forklift => ("forklift", Logistics, "Warehouse forklift."),
    ContainerShip => ("container-ship", Logistics, "Cargo container vessel."), ClipboardList => ("clipboard-list", Logistics, "Shipping manifest clipboard."),

    // ---- Mail (12) ----
    Mail => ("mail", Mail, "Mail envelope."), MailOpen => ("mail-open", Mail, "Opened mail envelope."),
    MailPlus => ("mail-plus", Mail, "Compose new mail."), MailCheck => ("mail-check", Mail, "Verified mail."),
    Inbox => ("inbox", Mail, "Inbox tray."), Send => ("send", Mail, "Send paper plane."),
    MailMinus => ("mail-minus", Mail, "Remove mail envelope."), MailX => ("mail-x", Mail, "Rejected mail envelope."), MailSearch => ("mail-search", Mail, "Search inbox mail."),
    MailWarning => ("mail-warning", Mail, "Mail delivery warning."), ReplyAll => ("reply-all", Mail, "Reply all recipients."), SendHorizontal => ("send-horizontal", Mail, "Horizontal send arrow."),

    // ---- Mathematics (12) ----
    Plus => ("plus", Math, "Plus (+)."), Minus => ("minus", Math, "Minus (-)."),
    Percent => ("percent", Math, "Percent symbol."), Divide => ("divide", Math, "Division operator."),
    Equal => ("equal", Math, "Equals sign."), Sigma => ("sigma", Math, "Summation sigma."),
    Calculator => ("calculator", Math, "Pocket calculator."), Multiply => ("multiply", Math, "Multiplication cross."), Pi => ("pi", Math, "Pi mathematical constant."),
    Infinity => ("infinity", Math, "Infinity loop symbol."), Radical => ("radical", Math, "Square root radical."), PlusMinus => ("plus-minus", Math, "Plus-minus operator."),

    // ---- Medical (12) ----
    HeartPulse => ("heart-pulse", Medical, "Health heartbeat monitor."), Pill => ("pill", Medical, "Medicine capsule pill."),
    Stethoscope => ("stethoscope", Medical, "Medical stethoscope."), Cross => ("cross", Medical, "Medical first-aid cross."),
    Syringe => ("syringe", Medical, "Medical vaccine syringe."), Bandage => ("bandage", Medical, "Adhesive wound bandage."), Dna => ("dna", Medical, "DNA double helix."),
    BriefcaseMedical => ("briefcase-medical", Medical, "First-aid medical kit."), Tablets => ("tablets", Medical, "Scored medicine tablets."), Ambulance => ("ambulance", Medical, "Emergency ambulance."),
    ClipboardPlus => ("clipboard-plus", Medical, "Patient medical chart."), HeartCrack => ("heart-crack", Medical, "Broken heart health."),

    // ---- Multimedia (23) ----
    Play => ("play", Multimedia, "Play triangle."), Pause => ("pause", Multimedia, "Pause bars."),
    Stop => ("stop", Multimedia, "Stop rounded square."), SkipBack => ("skip-back", Multimedia, "Previous track."),
    SkipForward => ("skip-forward", Multimedia, "Next track."), FastForward => ("fast-forward", Multimedia, "Fast forward double arrows."),
    Rewind => ("rewind", Multimedia, "Rewind double arrows."), CirclePlay => ("circle-play", Multimedia, "Circle with play triangle."),
    CirclePause => ("circle-pause", Multimedia, "Circle with pause bars."), CircleStop => ("circle-stop", Multimedia, "Circle with stop square."),
    Video => ("video", Multimedia, "Video camcorder."), VideoOff => ("video-off", Multimedia, "Video disabled."),
    Film => ("film", Multimedia, "Film strip reel."), Clapperboard => ("clapperboard", Multimedia, "Cinema clapperboard."),
    Mic => ("mic", Multimedia, "Microphone."), MicOff => ("mic-off", Multimedia, "Muted microphone."),
    Headphones => ("headphones", Multimedia, "Over-ear headphones."), Volume2 => ("volume-2", Multimedia, "Volume high waves."),
    Volume1 => ("volume-1", Multimedia, "Volume low wave."), VolumeX => ("volume-x", Multimedia, "Volume muted."),
    Music => ("music", Multimedia, "Music eighth notes."), Podcast => ("podcast", Multimedia, "Podcast microphone waves."),
    Disc => ("disc", Multimedia, "Vinyl or optical disc."),

    // ---- Nature (12) ----
    Leaf => ("leaf", Nature, "Nature leaf."), TreePine => ("tree-pine", Nature, "Evergreen pine tree."),
    Flame => ("flame", Nature, "Flame fire."), Droplet => ("droplet", Nature, "Water droplet."),
    MountainSnow => ("mountain-snow", Nature, "Snow-capped mountain."), Sunrise => ("sunrise", Nature, "Morning sunrise."), Sunset => ("sunset", Nature, "Evening sunset."),
    Flower2 => ("flower-2", Nature, "Blooming stem flower."), Clover => ("clover", Nature, "Four-leaf clover."), Shrub => ("shrub", Nature, "Garden bush shrub."),
    CloudFog => ("cloud-fog", Nature, "Misty fog cloud."), Cactus => ("cactus", Nature, "Desert saguaro cactus."),

    // ---- Navigation (12) ----
    Compass => ("compass", Navigation, "Navigation compass."), Map => ("map", Navigation, "Folded paper map."),
    MapPin => ("map-pin", Navigation, "Map location pin."), Navigation => ("navigation", Navigation, "GPS navigation pointer."),
    Route => ("route", Navigation, "Point-to-point route."), Milestone => ("milestone", Navigation, "Directional signpost milestone."),
    Globe => ("globe", Navigation, "Globe with meridians."), Pin => ("pin", Navigation, "Push pin marker."), Flag => ("flag", Navigation, "Flag marker."),
    MapPinOff => ("map-pin-off", Navigation, "Disabled location pin."), Navigation2 => ("navigation-2", Navigation, "Northbound arrow cursor."), Signpost => ("signpost", Navigation, "Two-way trail signpost."),

    // ---- Notifications (12) ----
    Bell => ("bell", Notifications, "Notification bell."), BellOff => ("bell-off", Notifications, "Muted notification bell."),
    BellRing => ("bell-ring", Notifications, "Ringing alert bell."), Info => ("info", Notifications, "Information circle."),
    AlertTriangle => ("alert-triangle", Notifications, "Warning triangle."), OctagonAlert => ("octagon-alert", Notifications, "Octagon warning sign."),
    CircleAlert => ("circle-alert", Notifications, "Circle with exclamation alert."), CircleHelp => ("circle-help", Notifications, "Circle with question mark."),
    Check => ("check", Notifications, "Checkmark."), CheckCheck => ("check-check", Notifications, "Double checkmark read receipt."),
    Close => ("close", Notifications, "Close (X)."), BellPlus => ("bell-plus", Notifications, "Add notification alert."),

    // ---- People (12) ----
    Users => ("users", People, "Multiple users group."), Contact => ("contact", People, "Contact card profile."), UsersRound => ("users-round", People, "Rounded team group."),
    UserRound => ("user-round", People, "Rounded single person."), UserRoundPlus => ("user-round-plus", People, "Invite new member."), UserRoundCheck => ("user-round-check", People, "Verified team member."),
    Baby => ("baby", People, "Baby face."), Handshake => ("handshake", People, "Partnership handshake."), HeartHandshake => ("heart-handshake", People, "Community care handshake."),
    ContactRound => ("contact-round", People, "Rounded address card."), UserStar => ("user-star", People, "VIP featured member."), Group => ("group", People, "Grouped selection frame."),

    // ---- Photography (12) ----
    Image => ("image", Photography, "Picture frame."), Camera => ("camera", Photography, "Photo camera."),
    CameraOff => ("camera-off", Photography, "Camera disabled."), Aperture => ("aperture", Photography, "Camera lens aperture."),
    FocusLens => ("focus-lens", Photography, "Camera focus reticle."), ZapOff => ("zap-off", Photography, "Camera flash off."), SunMoon => ("sun-moon", Photography, "Exposure day-night contrast."),
    Ratio => ("ratio", Photography, "Aspect ratio frame."), FlipHorizontal => ("flip-horizontal", Photography, "Flip photo horizontally."), FlipVertical => ("flip-vertical", Photography, "Flip photo vertically."),
    SwitchCamera => ("switch-camera", Photography, "Flip front-back camera."), ImagePlay => ("image-play", Photography, "Live motion photo."),

    // ---- Science (12) ----
    TestTube => ("test-tube", Science, "Lab test tube."), FlaskConical => ("flask-conical", Science, "Conical lab flask."),
    Microscope => ("microscope", Science, "Research microscope."), Magnet => ("magnet", Science, "U-shaped magnet."),
    Atom => ("atom", Science, "Atomic orbital model."), FlaskRound => ("flask-round", Science, "Round-bottom boiling flask."), Beaker => ("beaker", Science, "Graduated chemistry beaker."),
    Orbit => ("orbit", Science, "Planetary orbital path."), Telescope => ("telescope", Science, "Astronomy telescope."), Radiation => ("radiation", Science, "Radiation trefoil hazard."),
    Biohazard => ("biohazard", Science, "Biological hazard symbol."), Satellite => ("satellite", Science, "Orbital research satellite."),

    // ---- Security (12) ----
    Lock => ("lock", Security, "Padlock closed."), Unlock => ("unlock", Security, "Padlock open."),
    Shield => ("shield", Security, "Security shield."), ShieldCheck => ("shield-check", Security, "Verified shield."),
    ShieldAlert => ("shield-alert", Security, "Alert security shield."), ShieldOff => ("shield-off", Security, "Disabled shield."),
    Key => ("key", Security, "Access key."), KeyRound => ("key-round", Security, "Round bow key."),
    Fingerprint => ("fingerprint", Security, "Biometric fingerprint."), Ban => ("ban", Security, "Prohibited slash circle."),
    KeySquare => ("key-square", Security, "Square bow security key."), LockKeyhole => ("lock-keyhole", Security, "Padlock with keyhole."),

    // ---- Shapes (12) ----
    Shapes => ("shapes", Shapes, "Geometric triangle circle square."), CircleCheck => ("circle-check", Shapes, "Circle with checkmark."),
    CircleX => ("circle-x", Shapes, "Circle with X."), CirclePlus => ("circle-plus", Shapes, "Circle with plus."),
    CircleMinus => ("circle-minus", Shapes, "Circle with minus."), CircleDot => ("circle-dot", Shapes, "Circle with center dot."),
    PlusSquare => ("plus-square", Shapes, "Rounded square with plus."), MinusSquare => ("minus-square", Shapes, "Rounded square with minus."),
    XSquare => ("x-square", Shapes, "Rounded square with X."), CheckSquare => ("check-square", Shapes, "Rounded square with check."),
    Star => ("star", Shapes, "Five-point star."), Heart => ("heart", Shapes, "Heart shape."),

    // ---- Shopping (12) ----
    ShoppingCart => ("shopping-cart", Shopping, "Shopping cart."), ShoppingBag => ("shopping-bag", Shopping, "Shopping tote bag."),
    BadgePercent => ("badge-percent", Shopping, "Discount badge."), Tag => ("tag", Shopping, "Price tag label."),
    Ticket => ("ticket", Shopping, "Voucher or event ticket."), Gift => ("gift", Shopping, "Wrapped gift box."),
    ShoppingBasket => ("shopping-basket", Shopping, "Market shopping basket."), Tags => ("tags", Shopping, "Multiple price tags."), PercentCircle => ("percent-circle", Shopping, "Percentage sale circle."),
    ReceiptText => ("receipt-text", Shopping, "Itemized store receipt."), HandCoins => ("hand-coins", Shopping, "Cash payment hand."), PackageSearch => ("package-search", Shopping, "Track order package."),

    // ---- Social (12) ----
    Share => ("share", Social, "Share network nodes."), ThumbsUp => ("thumbs-up", Social, "Thumbs up like."),
    ThumbsDown => ("thumbs-down", Social, "Thumbs down dislike."), Bookmark => ("bookmark", Social, "Bookmark ribbon."), BookmarkCheck => ("bookmark-check", Social, "Saved bookmark with check."),
    Share2 => ("share-2", Social, "Connected share nodes."), HeartOff => ("heart-off", Social, "Unliked slashed heart."), StarHalf => ("star-half", Social, "Half-filled rating star."),
    StarOff => ("star-off", Social, "Unstarred slashed star."), MessageSquareHeart => ("message-square-heart", Social, "Heart reaction comment."), Forward => ("forward", Social, "Forward message arrow."),
    Reply => ("reply", Social, "Reply message arrow."),

    // ---- Sports (12) ----
    Dumbbell => ("dumbbell", Sports, "Fitness dumbbell weights."), Medal => ("medal", Sports, "Athletic podium medal."), Volleyball => ("volleyball", Sports, "Sports volleyball."),
    Footprints => ("footprints", Sports, "Running trail footprints."), Basketball => ("basketball", Sports, "Basketball seams."), SoccerBall => ("soccer-ball", Sports, "Soccer football."),
    TennisBall => ("tennis-ball", Sports, "Tennis ball."), Target => ("target", Sports, "Archery bullseye target."), Swords => ("swords", Sports, "Crossed fencing swords."),
    FlagCheckered => ("flag-checkered", Sports, "Racing finish flag."), TimerReset => ("timer-reset", Sports, "Lap stopwatch reset."), Whistle => ("whistle", Sports, "Referee coach whistle."),

    // ---- Sustainability (12) ----
    Recycle => ("recycle", Sustainability, "Recycling loop arrows."), Sprout => ("sprout", Sustainability, "Growing green sprout."), SunMedium => ("sun-medium", Sustainability, "Clean solar energy sun."),
    WindTurbine => ("wind-turbine", Sustainability, "Renewable wind turbine."), SolarPanel => ("solar-panel", Sustainability, "Photovoltaic solar panel."), LeafyGreen => ("leafy-green", Sustainability, "Organic green leaf."),
    Flower => ("flower", Sustainability, "Wildflower blossom."), Trees => ("trees", Sustainability, "Reforestation trees."), Earth => ("earth", Sustainability, "Planet earth biosphere."),
    BatteryEco => ("battery-eco", Sustainability, "Clean green energy battery."), Waves => ("waves", Sustainability, "Ocean tidal waves."), Vegan => ("vegan", Sustainability, "Plant-based vegan leaf."),

    // ---- Text formatting (15) ----
    Hash => ("hash", Text, "Hash number sign."), Bold => ("bold", Text, "Bold formatting."),
    Italic => ("italic", Text, "Italic formatting."), Underline => ("underline", Text, "Underline formatting."),
    Strikethrough => ("strikethrough", Text, "Strikethrough formatting."), Type => ("type", Text, "Typography letter T."),
    Heading1 => ("heading-1", Text, "Heading level 1."), Heading2 => ("heading-2", Text, "Heading level 2."),
    AlignLeft => ("align-left", Text, "Align text left."), AlignCenter => ("align-center", Text, "Align text center."),
    AlignRight => ("align-right", Text, "Align text right."), List => ("list", Text, "Bulleted list."),
    ListOrdered => ("list-ordered", Text, "Numbered list."), ListChecks => ("list-checks", Text, "Checklist items."),
    Quote => ("quote", Text, "Blockquote marks."),

    // ---- Time & calendar (12) ----
    Calendar => ("calendar", Time, "Calendar date."), Clock => ("clock", Time, "Analog clock."),
    AlarmClock => ("alarm-clock", Time, "Alarm clock with bells."), Timer => ("timer", Time, "Stopwatch timer."),
    Hourglass => ("hourglass", Time, "Sand hourglass."), History => ("history", Time, "History clock with arrow."),
    CalendarDays => ("calendar-days", Time, "Monthly calendar days."), CalendarCheck => ("calendar-check", Time, "Confirmed schedule date."), CalendarPlus => ("calendar-plus", Time, "Add calendar event."),
    CalendarClock => ("calendar-clock", Time, "Scheduled appointment."), CalendarX => ("calendar-x", Time, "Cancelled event date."), ClockAlert => ("clock-alert", Time, "Deadline clock alert."),

    // ---- Tools (12) ----
    Settings => ("settings", Tools, "Settings gear."), Sliders => ("sliders", Tools, "Horizontal sliders."),
    SlidersVertical => ("sliders-vertical", Tools, "Vertical mixer sliders."), Wrench => ("wrench", Tools, "Maintenance wrench."),
    Hammer => ("hammer", Tools, "Builder hammer tool."), Search => ("search", Tools, "Search magnifier."), Filter => ("filter", Tools, "Filter funnel."),
    Screwdriver => ("screwdriver", Tools, "Flathead screwdriver."), Axe => ("axe", Tools, "Woodcutting axe."), Pickaxe => ("pickaxe", Tools, "Mining pickaxe."),
    Drill => ("drill", Tools, "Cordless power drill."), Nut => ("nut", Tools, "Hexagonal fastener nut."),

    // ---- Transportation (12) ----
    Plane => ("plane", Transportation, "Airplane flight."), Car => ("car", Transportation, "Passenger car."),
    Bike => ("bike", Transportation, "Bicycle."), Ship => ("ship", Transportation, "Cargo or cruise ship."), Anchor => ("anchor", Transportation, "Nautical anchor."),
    Train => ("train", Transportation, "Commuter rail train."), Bus => ("bus", Transportation, "City transit bus."), TramFront => ("tram-front", Transportation, "Electric streetcar tram."),
    Sailboat => ("sailboat", Transportation, "Wind sailboat."), Fuel => ("fuel", Transportation, "Fuel station pump."), TrafficCone => ("traffic-cone", Transportation, "Roadway traffic cone."),
    PlaneTakeoff => ("plane-takeoff", Transportation, "Departing flight takeoff."),

    // ---- Travel (12) ----
    Luggage => ("luggage", Travel, "Rolling travel luggage."), Tent => ("tent", Travel, "Camping tent."), TicketCheck => ("ticket-check", Travel, "Confirmed boarding pass."),
    Backpack => ("backpack", Travel, "Hiking travel backpack."), Suitcase => ("suitcase", Travel, "Carry-on suitcase."), Passport => ("passport", Travel, "International passport."),
    Palmtree => ("palmtree", Travel, "Tropical island palm tree."), Mountain => ("mountain", Travel, "Scenic mountain peak."), Binoculars => ("binoculars", Travel, "Sightseeing binoculars."),
    TicketsPlane => ("tickets-plane", Travel, "Airline boarding ticket."), MapPinned => ("map-pinned", Travel, "Pinned travel destination."), BedDouble => ("bed-double", Travel, "Hotel double bed."),

    // ---- Weather (12) ----
    Sun => ("sun", Weather, "Sun daylight."), Moon => ("moon", Weather, "Crescent moon night."),
    Zap => ("zap", Weather, "Lightning bolt."), CloudRain => ("cloud-rain", Weather, "Rain cloud."),
    CloudSnow => ("cloud-snow", Weather, "Snow cloud."), CloudLightning => ("cloud-lightning", Weather, "Thunderstorm cloud."),
    CloudSun => ("cloud-sun", Weather, "Partly sunny cloud."), Wind => ("wind", Weather, "Wind gusts."),
    Snowflake => ("snowflake", Weather, "Winter snowflake."), Thermometer => ("thermometer", Weather, "Temperature thermometer."),
    Umbrella => ("umbrella", Weather, "Rain umbrella."), Rainbow => ("rainbow", Weather, "Arcing sky rainbow."),
}
