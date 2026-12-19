//! Complete starter app written primarily with `ui!`.
//!
//! ```bash
//! cargo run -p eayui-minimal
//! ```

mod pages;

use eayui_components::{
    AppShell, Badge, BadgeTone, Button, ButtonVariant, ControlSize, IconKind, Navbar, Sidebar,
    SidebarGroup, SidebarItem, UserTile, ui,
};
use eayui_core::{EayApp, EayTheme, Message, NodeId, Result, UiArena, run_app};
use winit::keyboard::{ModifiersState, NamedKey};

/// Everything that can happen in this app.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(crate) enum Msg {
    Nav(Page),
    ToggleTheme,
    Focus(FocusField),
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
    pub(crate) focus: FocusField,
    pub(crate) show_password: bool,
    pub(crate) notifs: bool,
    pub(crate) region: Option<usize>,
    pub(crate) select_open: bool,
    pub(crate) progress: f32,
    pub(crate) saved_flash: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum FocusField {
    None,
    Email,
    Password,
}

impl DemoApp {
    fn new() -> Self {
        Self {
            page: Page::Dashboard,
            dark: true,
            theme: EayTheme::dark(),
            email: "ada@eay.core".into(),
            password: "wgpu-120fps!".into(),
            focus: FocusField::None,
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
            Msg::Nav(page) => self.page = page,
            Msg::ToggleTheme => {
                self.dark = !self.dark;
                self.apply_theme();
            }
            Msg::Focus(field) => self.focus = field,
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

    fn on_text_input(&mut self, text: &str) {
        match self.focus {
            FocusField::Email => self.email.push_str(text),
            FocusField::Password => self.password.push_str(text),
            FocusField::None => {}
        }
    }

    fn on_key_named(&mut self, key: NamedKey, _modifiers: ModifiersState) {
        if key == NamedKey::Escape {
            self.focus = FocusField::None;
            self.select_open = false;
            return;
        }
        if key != NamedKey::Backspace {
            return;
        }
        match self.focus {
            FocusField::Email => {
                self.email.pop();
            }
            FocusField::Password => {
                self.password.pop();
            }
            FocusField::None => {}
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
                Navbar(
                    left: [Text(title, weight: SemiBold)],
                    right: [
                        Badge("local", tone: BadgeTone::Accent),
                        Button(
                            if self.dark { "Light" } else { "Dark" },
                            variant: ButtonVariant::Ghost,
                            size: ControlSize::Sm,
                            on_click: Msg::ToggleTheme,
                        ),
                    ],
                ),
                body,
            )
        )
    }
}

fn main() -> Result<()> {
    run_app(DemoApp::new())
}
