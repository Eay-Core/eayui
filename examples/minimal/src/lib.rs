//! Complete starter app written primarily with `ui!`.
//!
//! ```bash
//! cargo run -p eayui-minimal
//! ```
//!
//! The app is a library, because Android loads it as one. Desktop, web and iOS start `main.rs`.

mod pages;

use eayui_components::{
    AppShell, Badge, BadgeTone, Button, ButtonVariant, ControlSize, IconKind, Navbar, Sidebar,
    SidebarGroup, SidebarItem, UserTile, ui,
};
use eayui_core::{EayApp, EayTheme, Message, NodeId, UiArena};
use winit::keyboard::{ModifiersState, NamedKey};

/// Everything that can happen in this app.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(crate) enum Msg {
    Nav(Page),
    ToggleTheme,
    /// Open or close the sidebar drawer on phones.
    Menu(bool),
    ToggleNotifs,
    ToggleShowPassword,
    ToggleSelect,
    DismissSelect,
    /// Pick the region at this index in the select.
    Region(usize),
    BumpProgress,
    Save,
}

impl Message for Msg {}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Page {
    Dashboard,
    Account,
    Feedback,
}

pub(crate) struct DemoApp {
    pub(crate) page: Page,
    pub(crate) dark: bool,
    theme: EayTheme,
    pub(crate) email: String,
    pub(crate) password: String,
    menu_open: bool,
    pub(crate) show_password: bool,
    pub(crate) notifs: bool,
    pub(crate) region: Option<usize>,
    pub(crate) select_open: bool,
    pub(crate) progress: f32,
    pub(crate) saved_flash: bool,
}

/// Ids of the text fields: the engine edits them and reports changes to `on_field_change`.
pub(crate) const EMAIL_FIELD: u64 = 1;
pub(crate) const PASSWORD_FIELD: u64 = 2;
/// Scroll position of the page body.
const PAGE_SCROLL: u64 = 1;

impl DemoApp {
    fn new() -> Self {
        Self {
            page: Page::Dashboard,
            dark: true,
            theme: EayTheme::dark(),
            email: "ada@eay.core".into(),
            password: "wgpu-120fps!".into(),
            menu_open: false,
            show_password: false,
            notifs: true,
            region: Some(0),
            select_open: false,
            progress: 0.42,
            saved_flash: false,
        }
    }

    fn apply_theme(&mut self) {
        self.theme = if self.dark {
            EayTheme::dark()
        } else {
            EayTheme::light()
        };
    }
}

impl EayApp for DemoApp {
    type Msg = Msg;

    fn title(&self) -> &str {
        "eayui demo"
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn update(&mut self, msg: Msg) {
        self.saved_flash = false;
        match msg {
            Msg::Nav(page) => {
                self.page = page;
                self.menu_open = false;
            }
            Msg::ToggleTheme => {
                self.dark = !self.dark;
                self.apply_theme();
            }
            Msg::Menu(open) => self.menu_open = open,
            Msg::ToggleNotifs => self.notifs = !self.notifs,
            Msg::ToggleShowPassword => self.show_password = !self.show_password,
            Msg::ToggleSelect => self.select_open = !self.select_open,
            Msg::DismissSelect => self.select_open = false,
            Msg::Region(index) => {
                self.region = Some(index);
                self.select_open = false;
            }
            Msg::BumpProgress => {
                self.progress = (self.progress + 0.12).clamp(0.0, 1.0);
            }
            Msg::Save => self.saved_flash = true,
        }
    }

    fn on_field_change(&mut self, field: u64, text: &str) {
        match field {
            EMAIL_FIELD => self.email = text.into(),
            PASSWORD_FIELD => self.password = text.into(),
            _ => {}
        }
    }

    fn on_back(&mut self) -> bool {
        let used = self.select_open || self.page != Page::Dashboard;
        if self.select_open {
            self.select_open = false;
        } else {
            self.page = Page::Dashboard;
        }
        used
    }

    fn on_key_named(&mut self, key: NamedKey, _modifiers: ModifiersState) {
        if key == NamedKey::Escape {
            self.select_open = false;
        }
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let t = theme;
        let title = match self.page {
            Page::Dashboard => "Dashboard",
            Page::Account => "Account",
            Page::Feedback => "Feedback",
        };
        let body = match self.page {
            Page::Dashboard => pages::dashboard(self, arena, theme),
            Page::Account => pages::account(self, arena, theme),
            Page::Feedback => pages::feedback(self, arena, theme),
        };

        let mut navbar = Navbar::new()
            .left([ui!(arena, t => Text(title, weight: SemiBold))])
            .right([
                ui!(arena, t => Badge("local", tone: BadgeTone::Accent)),
                ui!(arena, t =>
                    Button(
                        if self.dark { "Light" } else { "Dark" },
                        variant: ButtonVariant::Ghost,
                        size: ControlSize::Sm,
                        on_click: Msg::ToggleTheme,
                    )
                ),
            ]);
        // On phones the sidebar is a drawer, so the bar needs a button to open it.
        if arena.is_compact() {
            navbar = navbar.on_toggle_sidebar(Msg::Menu(true));
        }
        let navbar = navbar.build(arena, t);

        ui!(arena, t =>
            AppShell(
                Sidebar(
                    [
                        SidebarGroup::new(
                            "App",
                            [
                                SidebarItem::new("Dashboard", self.page == Page::Dashboard, Msg::Nav(Page::Dashboard))
                                    .icon(IconKind::Grid),
                                SidebarItem::new("Account", self.page == Page::Account, Msg::Nav(Page::Account))
                                    .icon(IconKind::Settings),
                                SidebarItem::new("Feedback", self.page == Page::Feedback, Msg::Nav(Page::Feedback))
                                    .icon(IconKind::Star),
                            ],
                        ),
                    ],
                    width: 200.0,
                    header: UserTile("EAY Corp", subtitle: "eayui starter"),
                ),
                navbar,
                Column(w_full, grow: 1.0, min_h: 0.0, clip, scroll_y: PAGE_SCROLL, children: [body]),
                compact_drawer: (self.menu_open, Msg::Menu(false)),
            )
        )
    }
}

/// Runs the app in a desktop window, a browser or on iOS.
pub fn run() -> eayui_core::Result<()> {
    eayui_core::run_app(DemoApp::new())
}

/// Where Android starts the app.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(android: winit::platform::android::activity::AndroidApp) {
    eayui_core::run_android_app(android, DemoApp::new())
}
