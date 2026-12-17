//! [`IconStyle`] and the full 47-category [`IconCategory`] taxonomy.

/// Visual treatment for a geometric [`super::Icon`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IconStyle {
    /// Smooth rounded-cap line strokes (default).
    #[default]
    Outline,
    /// Solid filled shapes with crisp interior cutouts.
    Fill,
    /// Two-tone rendering: soft translucent secondary fill layered beneath crisp primary outlines.
    Duotone,
}

/// Complete 47-category icon taxonomy for sidebar navigation and filtering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IconCategory {
    /// Accessibility and assistive icons.
    Accessibility,
    /// Accounts, profiles, and access control.
    Account,
    /// Artificial intelligence and generative tools.
    Ai,
    /// Animals and wildlife.
    Animals,
    /// Chevrons, arrows, and directional motion.
    Arrows,
    /// Tech, AI, developer, and social brand marks.
    Brands,
    /// Architecture and buildings.
    Buildings,
    /// Data visualization and charts.
    Charts,
    /// Messaging, calls, and communication.
    Communication,
    /// Networks, wireless, and connectivity.
    Connectivity,
    /// Pointers, gestures, and cursors.
    Cursors,
    /// Creative and visual design tools.
    Design,
    /// Coding, git, and software development.
    Development,
    /// Hardware and computing devices.
    Devices,
    /// Learning, schools, and education.
    Education,
    /// Faces and expressive emoji.
    Emoji,
    /// Files, folders, and documents.
    Files,
    /// Money, banking, and finance.
    Finance,
    /// Food, dining, and beverages.
    FoodBeverage,
    /// Games and entertainment controllers.
    Gaming,
    /// Household and home appliances.
    Home,
    /// Programming languages, runtimes, and frameworks.
    Languages,
    /// Grids, panels, and interface layout.
    Layout,
    /// Alphabet letters, casing, and digits.
    LettersDigits,
    /// Shipping, freight, and logistics.
    Logistics,
    /// Email envelopes and inbox workflows.
    Mail,
    /// Mathematical operators and symbols.
    Math,
    /// Healthcare and medical icons.
    Medical,
    /// Audio, video, and multimedia playback.
    Multimedia,
    /// Plants, landscapes, and nature.
    Nature,
    /// Maps, compasses, and navigation.
    Navigation,
    /// Alerts, badges, and notifications.
    Notifications,
    /// People, teams, and user groups.
    People,
    /// Cameras, lenses, and photography.
    Photography,
    /// Laboratory and scientific research.
    Science,
    /// Locks, shields, keys, and security.
    Security,
    /// Geometric shapes and status badges.
    Shapes,
    /// E-commerce, carts, and shopping.
    Shopping,
    /// Social sharing, likes, and reactions.
    Social,
    /// Fitness and sports activities.
    Sports,
    /// Ecology, recycling, and sustainability.
    Sustainability,
    /// Typography and rich text formatting.
    Text,
    /// Clocks, timers, and calendars.
    Time,
    /// Utilities, settings, and craft tools.
    Tools,
    /// Vehicles and transportation.
    Transportation,
    /// Luggage, camping, and travel.
    Travel,
    /// Climate, forecasts, and weather.
    Weather,
}

impl IconCategory {
    /// All 45 Lucide categories in alphabetical display order.
    pub const ALL: &'static [Self] = &[
        Self::Accessibility,
        Self::Account,
        Self::Ai,
        Self::Animals,
        Self::Arrows,
        Self::Brands,
        Self::Buildings,
        Self::Charts,
        Self::Communication,
        Self::Connectivity,
        Self::Cursors,
        Self::Design,
        Self::Development,
        Self::Devices,
        Self::Education,
        Self::Emoji,
        Self::Files,
        Self::Finance,
        Self::FoodBeverage,
        Self::Gaming,
        Self::Home,
        Self::Languages,
        Self::Layout,
        Self::LettersDigits,
        Self::Logistics,
        Self::Mail,
        Self::Math,
        Self::Medical,
        Self::Multimedia,
        Self::Nature,
        Self::Navigation,
        Self::Notifications,
        Self::People,
        Self::Photography,
        Self::Science,
        Self::Security,
        Self::Shapes,
        Self::Shopping,
        Self::Social,
        Self::Sports,
        Self::Sustainability,
        Self::Text,
        Self::Time,
        Self::Tools,
        Self::Transportation,
        Self::Travel,
        Self::Weather,
    ];

    /// Human-readable Lucide category title for sidebar navigation.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Accessibility => "Accessibility",
            Self::Account => "Accounts & access",
            Self::Ai => "AI",
            Self::Animals => "Animals",
            Self::Arrows => "Arrows",
            Self::Brands => "Brands & Tech",
            Self::Buildings => "Buildings",
            Self::Charts => "Charts",
            Self::Communication => "Communication",
            Self::Connectivity => "Connectivity",
            Self::Cursors => "Cursors",
            Self::Design => "Design",
            Self::Development => "Coding & development",
            Self::Devices => "Devices",
            Self::Education => "Education",
            Self::Emoji => "Emoji",
            Self::Files => "File icons",
            Self::Finance => "Finance",
            Self::FoodBeverage => "Food & beverage",
            Self::Gaming => "Gaming",
            Self::Home => "Home",
            Self::Languages => "Languages & Frameworks",
            Self::Layout => "Layout",
            Self::LettersDigits => "Letters & digits",
            Self::Logistics => "Logistics",
            Self::Mail => "Mail",
            Self::Math => "Mathematics",
            Self::Medical => "Medical",
            Self::Multimedia => "Multimedia",
            Self::Nature => "Nature",
            Self::Navigation => "Navigation",
            Self::Notifications => "Notifications",
            Self::People => "People",
            Self::Photography => "Photography",
            Self::Science => "Science",
            Self::Security => "Security",
            Self::Shapes => "Shapes",
            Self::Shopping => "Shopping",
            Self::Social => "Social",
            Self::Sports => "Sports",
            Self::Sustainability => "Sustainability",
            Self::Text => "Text formatting",
            Self::Time => "Time & calendar",
            Self::Tools => "Tools",
            Self::Transportation => "Transportation",
            Self::Travel => "Travel",
            Self::Weather => "Weather",
        }
    }

    /// Stable kebab-case slug matching Lucide's `categories/*.json` filenames.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Accessibility => "accessibility",
            Self::Account => "account",
            Self::Ai => "ai",
            Self::Animals => "animals",
            Self::Arrows => "arrows",
            Self::Brands => "brands",
            Self::Buildings => "buildings",
            Self::Charts => "charts",
            Self::Communication => "communication",
            Self::Connectivity => "connectivity",
            Self::Cursors => "cursors",
            Self::Design => "design",
            Self::Development => "development",
            Self::Devices => "devices",
            Self::Education => "education",
            Self::Emoji => "emoji",
            Self::Files => "files",
            Self::Finance => "finance",
            Self::FoodBeverage => "food-beverage",
            Self::Gaming => "gaming",
            Self::Home => "home",
            Self::Languages => "languages",
            Self::Layout => "layout",
            Self::LettersDigits => "letters-digits",
            Self::Logistics => "logistics",
            Self::Mail => "mail",
            Self::Math => "math",
            Self::Medical => "medical",
            Self::Multimedia => "multimedia",
            Self::Nature => "nature",
            Self::Navigation => "navigation",
            Self::Notifications => "notifications",
            Self::People => "people",
            Self::Photography => "photography",
            Self::Science => "science",
            Self::Security => "security",
            Self::Shapes => "shapes",
            Self::Shopping => "shopping",
            Self::Social => "social",
            Self::Sports => "sports",
            Self::Sustainability => "sustainability",
            Self::Text => "text",
            Self::Time => "time",
            Self::Tools => "tools",
            Self::Transportation => "transportation",
            Self::Travel => "travel",
            Self::Weather => "weather",
        }
    }
}
