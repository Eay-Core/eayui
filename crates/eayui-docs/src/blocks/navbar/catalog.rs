//! Catalog metadata for the 45 Navbar showcase blocks (`indices 200..=244`).

use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};

const NAV_WIDGETS: &[&str] = &["navbar", "button", "badge", "icon"];
const NAV_FAQS: &[(&str, &str)] = &[
    (
        "Where does the interactive state of these navbars live?",
        "Every navbar keeps its active link, open menu, and toggles in arena auto-state (`arena.auto_int` / `arena.auto_bool` + `auto_set_action` / `auto_toggle_action`), so the blocks are fully clickable without any app-level state struct. Swap those keys for your own router actions when you wire them into a product.",
    ),
    STD_FAQ_THEME,
    STD_FAQ_RESPONSIVE,
];

macro_rules! nb {
    ($idx:expr, $slug:expr, $short:expr, $title:expr, $sub:expr, $sum:expr) => {
        BlockEntry {
            index: $idx,
            slug: $slug,
            short_name: $short,
            title: $title,
            category: BlockCategory::Navbar,
            subgroup: Some($sub),
            summary: $sum,
            overview: $sum,
            widgets: NAV_WIDGETS,
            faqs: NAV_FAQS,
        }
    };
}

/// All 45 Navbar blocks in canonical subgroup display order.
// One `nb!` per entry keeps this table scannable.
#[rustfmt::skip]
pub(super) const ENTRIES: &[BlockEntry] = &[
    // ── Link highlights (9) ─────────────────────────────────────────────────
    nb!(200, "navbar-animated-underline", "Animated Underline", "Animated Underline Navbar", "Link highlights",
        "An underline that springs from the active link to whichever link the pointer is over."),
    nb!(201, "navbar-gradient-border", "Gradient Border", "Gradient Border Navbar", "Link highlights",
        "The active link sits in a gradient-ringed capsule; the whole bar carries a gradient hairline."),
    nb!(202, "navbar-hover-highlight", "Hover Highlight", "Hover Highlight Navbar", "Link highlights",
        "A soft block glides beneath the hovered link and settles back on the active route."),
    nb!(203, "navbar-landing-page", "Landing Page", "Landing Page Navbar", "Link highlights",
        "Marketing header with an announcement chip, centred links, sign-in, and a primary call to action."),
    nb!(204, "navbar-minimal", "Minimal", "Minimal Navbar", "Link highlights",
        "Wordmark, four quiet links and one text action. The active link is marked by weight only."),
    nb!(205, "navbar-pill-links", "Pill Links", "Pill Links Navbar", "Link highlights",
        "Links grouped in a recessed tray; the active route becomes a raised pill."),
    nb!(206, "navbar-scroll-spy", "Scroll Spy", "Scroll Spy Navbar", "Link highlights",
        "Section links track a reading-progress rail; scrub the page to watch the active section follow."),
    nb!(207, "navbar-segmented-control", "Segmented Control", "Segmented Control Navbar", "Link highlights",
        "Icon + label + count segments with a sliding thumb, like a native segmented control."),
    nb!(208, "navbar-tabs-underline", "Tabs Underline", "Tabs Underline Navbar", "Link highlights",
        "Two-tier app header whose lower row is a tab strip with a full-height underline indicator."),
    // ── Surface and theme (5) ───────────────────────────────────────────────
    nb!(209, "navbar-appearance-menu", "Appearance Menu", "Appearance Popover Navbar", "Surface and theme",
        "An Appearance popover offers Light, Dark and System, and previews the choice on the bar itself."),
    nb!(210, "navbar-glassmorphism", "Glassmorphism", "Glassmorphism Navbar", "Surface and theme",
        "A frosted Liquid Glass bar floating over drifting colour blobs."),
    nb!(211, "navbar-sticky-blur", "Sticky Blur", "Sticky Blur Navbar", "Surface and theme",
        "Transparent at the top of the page; frosts, shrinks and gains a border once the page scrolls."),
    nb!(212, "navbar-theme-toggle", "Theme Toggle", "Theme Toggle Navbar", "Surface and theme",
        "A sun / moon switch with a sliding knob that flips the whole header between light and dark."),
    nb!(213, "navbar-transparent-hero", "Transparent Hero", "Transparent Hero Navbar", "Surface and theme",
        "White-on-image navigation laid directly over a full-bleed gradient hero."),
    // ── Cells and splits (6) ────────────────────────────────────────────────
    nb!(214, "navbar-centered-logo", "Centered Logo", "Centered Logo Navbar", "Cells and splits",
        "Links split evenly either side of a centred brand mark."),
    nb!(215, "navbar-density", "Condensed Density", "Density Toggle Navbar", "Cells and splits",
        "Compact / Comfortable toggle that resizes the bar, links and counts live."),
    nb!(216, "navbar-contextual", "Contextual", "Contextual Navbar", "Cells and splits",
        "Switches from navigation to a selection toolbar when items are selected."),
    nb!(217, "navbar-icon-only", "Icon-Only", "Icon-Only Navbar", "Cells and splits",
        "Square icon cells with a hover label and an unread dot."),
    nb!(218, "navbar-priority-plus", "Priority Plus", "Priority Plus Navbar", "Cells and splits",
        "Shows as many links as fit and folds the rest into a More menu that updates with width."),
    nb!(219, "navbar-split-layout", "Split Layout", "Split Layout Navbar", "Cells and splits",
        "Two bordered cells: product navigation on the left, workspace utilities on the right."),
    // ── Two rows (5) ────────────────────────────────────────────────────────
    nb!(220, "navbar-category-chips", "Category Chips", "Category Chips Navbar", "Two rows",
        "Search bar above a row of filter chips with live counts."),
    nb!(221, "navbar-settings-header", "Settings Header", "Settings Header Navbar", "Two rows",
        "Section tabs plus a dirty-state bar with Discard and Save."),
    nb!(222, "navbar-stacked", "Stacked Double Row", "Stacked Double Row Navbar", "Two rows",
        "Utility strip (locale, support, status) stacked over the main navigation."),
    nb!(223, "navbar-promo-banner", "Promo Banner", "Promo Code Banner Navbar", "Two rows",
        "Dismissible promo strip with a copyable code, above a storefront header."),
    nb!(224, "navbar-sub-navigation", "Sub-Navigation", "Sub-Navigation Navbar", "Two rows",
        "Primary sections on top; the second row lists the pages of whichever section is active."),
    // ── Mobile and drawers (4) ──────────────────────────────────────────────
    nb!(225, "navbar-slide-drawer", "Slide-over Drawer", "Slide-over Drawer Navbar", "Mobile and drawers",
        "Hamburger opens a left drawer with a scrim, grouped links and an account footer."),
    nb!(226, "navbar-bottom-sheet", "Bottom Sheet", "Bottom Sheet Navbar", "Mobile and drawers",
        "Menu rises as a bottom sheet with a grab handle, quick actions and a link grid."),
    nb!(227, "navbar-fullscreen-menu", "Full-screen Menu", "Full-screen Menu Navbar", "Mobile and drawers",
        "Large-type full-screen overlay menu with staggered links."),
    nb!(228, "navbar-accordion-drawer", "Accordion Drawer", "Accordion Drawer Navbar", "Mobile and drawers",
        "A drawer whose sections expand in place, for deep navigation on small screens."),
    // ── Mega menus (8) ──────────────────────────────────────────────────────
    nb!(229, "navbar-category-menus", "Category Menus", "Editorial Category Menus Navbar", "Mega menus",
        "Each top-level link opens its own dropdown panel of described destinations."),
    nb!(230, "navbar-master-detail", "Master-Detail", "Master-Detail Dropdown Navbar", "Mega menus",
        "Left list of products; the right pane previews whichever item is hovered."),
    nb!(231, "navbar-trust-panel", "Trust Panel", "Enterprise Trust Navbar", "Mega menus",
        "An enterprise menu with security and compliance proof, plus a talk-to-sales card."),
    nb!(232, "navbar-flyout-panels", "Flyout Panels", "Flyout Panels Navbar", "Mega menus",
        "Compact flyouts: an icon list on one side and a highlighted resource on the other."),
    nb!(233, "navbar-mega-menu", "Mega Menu", "Column Mega Menu Navbar", "Mega menus",
        "Full-width panel with four link columns and a footer strip."),
    nb!(234, "navbar-featured-preview", "Featured Preview", "Featured Preview Navbar", "Mega menus",
        "Links on the left, a large featured article card on the right."),
    nb!(235, "navbar-card-grid", "Card Grid", "Card Grid Navbar", "Mega menus",
        "Menu laid out as a grid of icon cards with titles and one-line descriptions."),
    nb!(236, "navbar-product-suite", "Product Suite", "Product Suite Navbar", "Mega menus",
        "SaaS product menu grouped by job, with a changelog teaser and plan badge."),
    // ── Others (one per subgroup) ───────────────────────────────────────────
    nb!(237, "navbar-search-first", "Search First", "Search-First Navbar", "Search",
        "A wide search field with scope selector and recent queries takes centre stage."),
    nb!(238, "navbar-account-scope", "Account Scope", "Account & Scope Navbar", "Accounts and scopes",
        "Organisation / project breadcrumb switchers with an environment badge."),
    nb!(239, "navbar-page-header", "Page Header", "Page Header Navbar", "Page headers",
        "Breadcrumbs, page title, status and page-level actions in one header."),
    nb!(240, "navbar-usage-meter", "Usage Meter", "Usage Meter Navbar", "Meters and progress",
        "Plan usage meter and step progress inline in the header."),
    nb!(241, "navbar-player", "Player Bar", "Media Player Navbar", "Players and clocks",
        "Now-playing header with transport controls, a scrubber and elapsed time."),
    nb!(242, "navbar-app-toolbar", "App Toolbar", "App Toolbar Navbar", "App toolbars",
        "Editor toolbar: file menu, formatting toggles, zoom and share."),
    nb!(243, "navbar-shop", "Storefront", "Storefront Navbar", "Shops and services",
        "Shop header with delivery location, wishlist and a cart counter you can add to."),
    nb!(244, "navbar-cta", "Call to Action", "Call-to-Action Navbar", "Calls to action",
        "A navbar built around one action: a trial countdown and an upgrade button."),
];
