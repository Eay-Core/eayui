//! Metadata and documentation specs for all 13 `eayui-components` builders.

/// Category grouping for the left sidebar and `/docs/components` index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    /// Controls (`Button`, `Switch`, `Tabs`).
    Controls,
    /// Form inputs (`TextInput`).
    Inputs,
    /// Display & feedback (`Badge`, `Card`, `StatTile`, `ProgressBar`, `AlertBanner`).
    Display,
    /// Navigation & overlays (`SplitDrawer`, `CommandPalette`).
    Overlays,
    /// High-throughput data & layout (`VirtualList`, `TreemapCanvas`).
    DataLayout,
}

impl Category {
    /// All categories in display order.
    pub const ALL: [Category; 5] = [
        Category::Controls,
        Category::Inputs,
        Category::Display,
        Category::Overlays,
        Category::DataLayout,
    ];

    /// Display heading for this category.
    pub const fn label(self) -> &'static str {
        match self {
            Category::Controls => "Controls",
            Category::Inputs => "Inputs",
            Category::Display => "Display & Feedback",
            Category::Overlays => "Menus & Overlays",
            Category::DataLayout => "Data & Layout",
        }
    }

    /// Scroll anchor ID for the right-hand "On This Page" sidebar.
    pub const fn action_id(self) -> u32 {
        match self {
            Category::Controls => 200,
            Category::Inputs => 201,
            Category::Display => 202,
            Category::Overlays => 203,
            Category::DataLayout => 204,
        }
    }
}

/// Identifier for one of the 13 documented `eayui-components` builders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComponentId {
    /// `Button` builder.
    Button,
    /// `Switch` toggle builder.
    Switch,
    /// `Tabs` segmented navigation builder.
    Tabs,
    /// `TextInput` field builder.
    TextInput,
    /// `Badge` pill builder.
    Badge,
    /// `Card` surface container builder.
    Card,
    /// `StatTile` metric tile builder.
    StatTile,
    /// `ProgressBar` linear bar builder.
    ProgressBar,
    /// `AlertBanner` status banner builder.
    AlertBanner,
    /// `SplitDrawer` slide-over panel builder.
    SplitDrawer,
    /// `CommandPalette` modal overlay builder.
    CommandPalette,
    /// `VirtualList` windowed list builder.
    VirtualList,
    /// `TreemapCanvas` GPU treemap builder.
    TreemapCanvas,
}

/// Static specification for a component documentation page.
#[derive(Debug, Clone, Copy)]
pub struct ComponentDoc {
    /// Unique component enum id.
    pub id: ComponentId,
    /// URL slug used in `#/docs/components/<slug>`.
    pub slug: &'static str,
    /// Human-readable component title.
    pub name: &'static str,
    /// Category for sidebar and `/docs/components` grouping.
    pub category: Category,
    /// Concise summary shown on index cards and page header.
    pub summary: &'static str,
    /// Whether the live preview supports `ControlSize` & `ControlState` toggles.
    pub supports_control_matrix: bool,
    /// Rust Builder API snippet.
    pub code_example: &'static str,
    /// Key builder methods & style fields.
    pub props: &'static [(&'static str, &'static str, &'static str)],
}

/// Complete catalog of all 13 `eayui-components` builders.
pub const COMPONENTS: [ComponentDoc; 13] = [
    ComponentDoc {
        id: ComponentId::Button,
        slug: "button",
        name: "Button",
        category: Category::Controls,
        summary: "Interactive button with Primary, Secondary, Ghost, and Danger variants across Sm/Md/Lg sizes.",
        supports_control_matrix: true,
        code_example: "Button::new(\"Deploy\", ACT_DEPLOY)\n    .variant(ButtonVariant::Primary)\n    .size(ControlSize::Md)\n    .state(ControlState::default())\n    .build(arena, theme)",
        props: &[
            (
                "variant",
                "ButtonVariant",
                "Primary, Secondary, Ghost, Danger",
            ),
            ("size", "ControlSize", "Sm, Md (default), Lg"),
            ("state", "ControlState", "hovered, focused, disabled"),
            ("full_width", "bool", "Expands button to fill parent width"),
            (
                "style",
                "ButtonStyle",
                "Per-instance bg, fg, border, radius overrides",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::Switch,
        slug: "switch",
        name: "Switch",
        category: Category::Controls,
        summary: "Pill-shaped boolean toggle with sliding knob, focus ring, and optional label.",
        supports_control_matrix: true,
        code_example: "Switch::new(enabled, ACT_TOGGLE)\n    .label(\"Auto-hash\")\n    .size(ControlSize::Md)\n    .build(arena, theme)",
        props: &[
            ("checked", "bool", "Current boolean toggle state"),
            ("on_toggle", "ActionId", "Action dispatched on click"),
            ("label", "&str", "Optional trailing label"),
            ("size", "ControlSize", "Sm, Md, Lg spacing & type tier"),
            ("state", "ControlState", "focused / disabled visual states"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Tabs,
        slug: "tabs",
        name: "Tabs",
        category: Category::Controls,
        summary: "Segmented tab bar with active accent pill and per-tab action IDs.",
        supports_control_matrix: true,
        code_example: "Tabs::new(&[\"Overview\", \"Tokens\", \"Code\"], active, ACT_TAB)\n    .size(ControlSize::Md)\n    .build(arena, theme)",
        props: &[
            ("labels", "&[&str]", "Ordered slice of tab labels"),
            ("active", "usize", "Index of the currently active tab"),
            (
                "base_action",
                "ActionId",
                "Dispatches base_action + tab_index",
            ),
            ("size", "ControlSize", "Sm, Md, Lg padding & typography"),
        ],
    },
    ComponentDoc {
        id: ComponentId::TextInput,
        slug: "text-input",
        name: "TextInput",
        category: Category::Inputs,
        summary: "Single-line text field with hairline border, 2px focus ring, caret, and invalid state.",
        supports_control_matrix: true,
        code_example: "TextInput::new(&value, \"Filter crate...\", ACT_INPUT)\n    .label(\"Crate filter\")\n    .size(ControlSize::Md)\n    .invalid(has_error)\n    .build(arena, theme)",
        props: &[
            ("value", "&str", "Current text value"),
            ("placeholder", "&str", "Muted placeholder when empty"),
            (
                "label / hint",
                "&str",
                "Optional field label and helper text",
            ),
            ("invalid", "bool", "Applies danger border & tint"),
            (
                "state",
                "ControlState",
                "focused renders 2px focus_ring + caret",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::Badge,
        slug: "badge",
        name: "Badge",
        category: Category::Display,
        summary: "Compact status pill with Neutral, Accent, Success, Warning, and Danger tones.",
        supports_control_matrix: false,
        code_example: "Badge::new(\"v0.1.0\", BadgeTone::Accent)\n    .build(arena, theme)",
        props: &[
            ("label", "&str", "Pill text content"),
            (
                "tone",
                "BadgeTone",
                "Neutral, Accent, Success, Warning, Danger",
            ),
            ("style", "BadgeStyle", "Optional bg, fg, radius overrides"),
        ],
    },
    ComponentDoc {
        id: ComponentId::Card,
        slug: "card",
        name: "Card",
        category: Category::Display,
        summary: "Elevated surface container with hairline border and theme-scaled padding.",
        supports_control_matrix: false,
        code_example: "Card::new()\n    .children(&[header, body])\n    .build(arena, theme)",
        props: &[
            ("children", "&[NodeId]", "Child nodes laid out in a column"),
            (
                "style",
                "CardStyle",
                "Optional bg, border, radius, padding overrides",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::StatTile,
        slug: "stat-tile",
        name: "StatTile",
        category: Category::Display,
        summary: "KPI metric tile pairing a muted label with a large tabular value.",
        supports_control_matrix: false,
        code_example: "StatTile::new(\"Frame Time\", \"0.4 ms\")\n    .build(arena, theme)",
        props: &[
            ("label", "&str", "Muted metric caption"),
            ("value", "&str", "Prominent metric value"),
            (
                "style",
                "StatTileStyle",
                "Optional surface, border, and text overrides",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::ProgressBar,
        slug: "progress-bar",
        name: "ProgressBar",
        category: Category::Display,
        summary: "Linear progress indicator clamped to 0.0..=1.0 with minimum visible fill.",
        supports_control_matrix: false,
        code_example: "ProgressBar::new(0.68)\n    .build(arena, theme)",
        props: &[
            ("fraction", "f32", "Normalized completion ratio (0.0..=1.0)"),
            (
                "style",
                "ProgressBarStyle",
                "Optional track, fill, height, radius overrides",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::AlertBanner,
        slug: "alert-banner",
        name: "AlertBanner",
        category: Category::Display,
        summary: "Full-width status banner with tinted wash, border, and wrapped message text.",
        supports_control_matrix: false,
        code_example: "AlertBanner::new(\"All 110 workspace tests passed.\", BadgeTone::Success)\n    .build(arena, theme)",
        props: &[
            (
                "message",
                "&str",
                "Banner body text (auto-wraps via cosmic-text)",
            ),
            ("tone", "BadgeTone", "Semantic tint & outline colour"),
            (
                "style",
                "AlertBannerStyle",
                "Optional bg, fg, border overrides",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::SplitDrawer,
        slug: "split-drawer",
        name: "SplitDrawer",
        category: Category::Overlays,
        summary: "Z-layered slide-over inspector panel with dismissal scrim and close action.",
        supports_control_matrix: false,
        code_example: "SplitDrawer::new(\"Inspector\", ACT_CLOSE_DRAWER)\n    .side(DrawerSide::Right)\n    .width(340.0)\n    .body(content_node)\n    .build(arena, theme)",
        props: &[
            ("title", "&str", "Drawer header title"),
            ("side", "DrawerSide", "Left or Right edge anchor"),
            ("width", "f32", "Logical drawer width (default 340px)"),
            (
                "on_close",
                "ActionId",
                "Dispatched on scrim click or close button",
            ),
        ],
    },
    ComponentDoc {
        id: ComponentId::CommandPalette,
        slug: "command-palette",
        name: "CommandPalette",
        category: Category::Overlays,
        summary: "Keyboard-first Cmd+K modal overlay with live case-insensitive command filtering.",
        supports_control_matrix: false,
        code_example: "CommandPalette::new(&query, &items, selected, ACT_CLOSE, ACT_RUN)\n    .build(arena, theme)",
        props: &[
            ("query", "&str", "Live filter query string"),
            (
                "items",
                "&[CommandItem]",
                "Slice of commands with labels, details & shortcuts",
            ),
            (
                "selected",
                "usize",
                "Highlighted row index for Up/Down/Enter",
            ),
            ("on_dismiss", "ActionId", "Dispatched on scrim click or Esc"),
        ],
    },
    ComponentDoc {
        id: ComponentId::VirtualList,
        slug: "virtual-list",
        name: "VirtualList",
        category: Category::DataLayout,
        summary: "Viewport-windowed list rendering 1,000,000+ rows at 120 FPS with constant arena nodes.",
        supports_control_matrix: false,
        code_example: "VirtualList::new(1_000_000, 28.0, 220.0, scroll_id, |arena, idx| {\n    row_builder(arena, idx)\n}).build(arena, theme)",
        props: &[
            (
                "total_items",
                "usize",
                "Total virtual row count (e.g. 1_000_000)",
            ),
            ("row_height", "f32", "Fixed logical height per row"),
            ("viewport_height", "f32", "Scrollable container height"),
            ("scroll_id", "ScrollId", "Arena scroll state key"),
        ],
    },
    ComponentDoc {
        id: ComponentId::TreemapCanvas,
        slug: "treemap-canvas",
        name: "TreemapCanvas",
        category: Category::DataLayout,
        summary: "Instanced slice-and-dice treemap visualizer with hover inspection and click selection.",
        supports_control_matrix: false,
        code_example: "TreemapCanvas::new(&items, 420.0, 180.0, ACT_BASE)\n    .selected(selected_idx)\n    .build(arena, theme)",
        props: &[
            (
                "items",
                "&[TreemapItem]",
                "Weighted items with label, weight, and tone",
            ),
            ("width / height", "f32", "Logical canvas dimensions"),
            (
                "base_action",
                "ActionId",
                "Dispatches base_action + item_index",
            ),
            ("selected", "Option<usize>", "Highlights the selected cell"),
        ],
    },
];

/// Looks up a component spec by its [`ComponentId`].
pub fn find_by_id(id: ComponentId) -> &'static ComponentDoc {
    COMPONENTS
        .iter()
        .find(|c| c.id == id)
        .unwrap_or(&COMPONENTS[0])
}

/// Looks up a component spec by URL slug (e.g. `"button"` or `"text-input"`).
pub fn find_by_slug(slug: &str) -> Option<&'static ComponentDoc> {
    COMPONENTS.iter().find(|c| c.slug == slug)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_should_cover_all_13_components_with_unique_slugs() {
        assert_eq!(COMPONENTS.len(), 13);
        let mut slugs: Vec<&str> = COMPONENTS.iter().map(|c| c.slug).collect();
        slugs.sort_unstable();
        slugs.dedup();
        assert_eq!(slugs.len(), 13);
    }
}
