//! What is in each navbar menu.

use crate::blocks::catalog::BlockCategory;
use crate::catalog::{ComponentId, index_of};
use crate::{Msg, Nav, PaletteItem, Route};
use eayui_components::IconKind;

type Entry = (IconKind, &'static str, &'static str, Msg);

/// One link of the navbar and its panel.
pub(super) struct Menu {
    pub label: &'static str,
    pub page: Nav,
    pub title: &'static str,
    pub text: &'static str,
    pub button: &'static str,
    pub entries: &'static [Entry],
    pub chips: (&'static str, Vec<(&'static str, Msg)>),
}

pub(super) const COUNT: usize = 4;

const fn block(cat: BlockCategory) -> Msg {
    Msg::BlockCategory(cat as usize)
}

pub(super) fn menu(i: usize) -> Menu {
    match i {
        0 => Menu {
            label: "Docs",
            page: Nav::Docs,
            title: "Start building",
            text: "Interfaces in pure Rust, drawn on the GPU. One codebase for desktop, web and phones.",
            button: "Read the docs",
            entries: &[
                (
                    IconKind::BookOpen,
                    "Introduction",
                    "How eayui works",
                    Msg::Nav(Nav::Docs),
                ),
                (
                    IconKind::Rocket,
                    "Starter app",
                    "Generate a project to run",
                    Msg::Nav(Nav::Starter),
                ),
                (
                    IconKind::Bot,
                    "Agent skills",
                    "Teach eayui to your coding agent",
                    Msg::Nav(Nav::Skills),
                ),
                (
                    IconKind::Gauge,
                    "Benchmarks",
                    "Frame times under load",
                    Msg::Nav(Nav::Benchmarks),
                ),
                (
                    IconKind::History,
                    "Changelog",
                    "What is new in each release",
                    Msg::Nav(Nav::Changelog),
                ),
                (
                    IconKind::GitHub,
                    "Source code",
                    "Issues, releases and code",
                    Msg::OpenGithub,
                ),
            ],
            chips: ("", Vec::new()),
        },
        1 => Menu {
            label: "Components",
            page: Nav::Components,
            title: "Parts that feel alive",
            text: "Controls that follow the pointer, with a builder and the ui! macro for each.",
            button: "Browse components",
            entries: &[
                (
                    IconKind::LayoutGrid,
                    "All components",
                    "Buttons, inputs, dialogs, tables",
                    Msg::Nav(Nav::Components),
                ),
                (
                    IconKind::ChartColumn,
                    "Charts",
                    "From sparklines to Sankey",
                    Msg::Nav(Nav::Charts),
                ),
                (
                    IconKind::Sparkles,
                    "AI",
                    "Threads, prompts and tools",
                    Msg::Nav(Nav::Ai),
                ),
                (
                    IconKind::Shapes,
                    "Icons",
                    "Rounded lines at any size",
                    Msg::Nav(Nav::Icons),
                ),
            ],
            chips: (
                "Popular",
                [
                    ("Button", ComponentId::Button),
                    ("Text input", ComponentId::TextInput),
                    ("Modal", ComponentId::Modal),
                    ("Data table", ComponentId::DataTable),
                    ("Tabs", ComponentId::Tabs),
                    ("Slider", ComponentId::Slider),
                ]
                .map(|(label, id)| (label, Msg::SelectComponent(index_of(id))))
                .to_vec(),
            ),
        },
        2 => Menu {
            label: "Blocks",
            page: Nav::Blocks,
            title: "Whole screens to copy",
            text: "Each block works. Try it, resize it, then take its code.",
            button: "Browse blocks",
            entries: const {
                &[
                    (
                        IconKind::LogIn,
                        "Authentication",
                        "Sign in, passkeys and codes",
                        block(BlockCategory::Authentication),
                    ),
                    (
                        IconKind::LayoutDashboard,
                        "Dashboard",
                        "Overviews and monitoring",
                        block(BlockCategory::Dashboard),
                    ),
                    (
                        IconKind::PanelLeft,
                        "Sidebar",
                        "Rails, trees and switchers",
                        block(BlockCategory::Sidebar),
                    ),
                    (
                        IconKind::PanelTop,
                        "Navbar",
                        "Links, search and mega menus",
                        block(BlockCategory::Navbar),
                    ),
                    (
                        IconKind::CreditCard,
                        "Pricing",
                        "Plans, sliders and tables",
                        block(BlockCategory::Pricing),
                    ),
                    (
                        IconKind::Clock,
                        "Timeline",
                        "Roadmaps, logs and history",
                        block(BlockCategory::Timeline),
                    ),
                ]
            },
            chips: (
                "More",
                [
                    BlockCategory::Hero,
                    BlockCategory::Forms,
                    BlockCategory::Dialogs,
                    BlockCategory::Chat,
                    BlockCategory::Settings,
                    BlockCategory::Store,
                ]
                .map(|c| (c.label(), block(c)))
                .to_vec(),
            ),
        },
        _ => Menu {
            label: "Design",
            page: Nav::Themes,
            title: "Make it yours",
            text: "Colors, type, motion and glass, all from one theme.",
            button: "Open the theme studio",
            entries: &[
                (
                    IconKind::Palette,
                    "Themes",
                    "Palettes in light and dark",
                    Msg::Nav(Nav::Themes),
                ),
                (
                    IconKind::Zap,
                    "Motion",
                    "Springs, easing and reveals",
                    Msg::Nav(Nav::Motion),
                ),
                (
                    IconKind::Type,
                    "Typeset",
                    "Rhythm for long text",
                    Msg::Nav(Nav::Typeset),
                ),
                (
                    IconKind::Droplet,
                    "Liquid glass",
                    "Tune how it bends light",
                    Msg::ToggleGlassPopover,
                ),
            ],
            chips: (
                "Try a theme",
                ["Ocean", "Forest", "Sunset", "Grape", "Rose", "Graphite"]
                    .into_iter()
                    .zip(25..)
                    .map(|(name, n)| (name, Msg::Palette(PaletteItem::Extra(n))))
                    .collect(),
            ),
        },
    }
}

/// The menu that `route` belongs to.
pub(super) const fn menu_of(route: Route) -> Option<usize> {
    Some(match route {
        Route::Docs | Route::Skills | Route::Changelog | Route::Benchmarks => 0,
        Route::ComponentsIndex
        | Route::ComponentDetail(_)
        | Route::Charts
        | Route::Ai
        | Route::Icons => 1,
        Route::Blocks => 2,
        Route::Themes | Route::Motion | Route::Typeset => 3,
        Route::Home => return None,
    })
}
