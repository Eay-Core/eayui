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
use eayui_core::{ActionId, EayApp, EayTheme, NodeId, Result, UiArena, run_app};
use winit::keyboard::{ModifiersState, NamedKey};

pub(crate) const ACT_NAV_DASH: ActionId = 1;
pub(crate) const ACT_NAV_ACCOUNT: ActionId = 2;
pub(crate) const ACT_NAV_FEEDBACK: ActionId = 3;
pub(crate) const ACT_TOGGLE_THEME: ActionId = 10;
pub(crate) const ACT_FOCUS_EMAIL: ActionId = 20;
pub(crate) const ACT_FOCUS_PASSWORD: ActionId = 21;
pub(crate) const ACT_TOGGLE_NOTIFS: ActionId = 30;
pub(crate) const ACT_TOGGLE_SHOW_PW: ActionId = 31;
pub(crate) const ACT_SELECT_TOGGLE: ActionId = 40;
pub(crate) const ACT_SELECT_DISMISS: ActionId = 41;
pub(crate) const ACT_SELECT_OPT_BASE: ActionId = 42;
pub(crate) const ACT_BUMP_PROGRESS: ActionId = 50;
pub(crate) const ACT_SAVE: ActionId = 60;

#[derive(Clone, Copy, PartialEq, Eq)]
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

#[derive(Clone, Copy, PartialEq, Eq)]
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
    type Msg = ();

    fn title(&self) -> &str {
        "eayui demo"
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn on_action(&mut self, action_id: ActionId) {
        self.saved_flash = false;
        match action_id {
            ACT_NAV_DASH => self.page = Page::Dashboard,
            ACT_NAV_ACCOUNT => self.page = Page::Account,
            ACT_NAV_FEEDBACK => self.page = Page::Feedback,
            ACT_TOGGLE_THEME => {
                self.dark = !self.dark;
                self.apply_theme();
            }
            ACT_FOCUS_EMAIL => self.focus = FocusField::Email,
            ACT_FOCUS_PASSWORD => self.focus = FocusField::Password,
            ACT_TOGGLE_NOTIFS => self.notifs = !self.notifs,
            ACT_TOGGLE_SHOW_PW => self.show_password = !self.show_password,
            ACT_SELECT_TOGGLE => self.select_open = !self.select_open,
            ACT_SELECT_DISMISS => self.select_open = false,
            id if (ACT_SELECT_OPT_BASE..ACT_SELECT_OPT_BASE + 8).contains(&id) => {
                self.region = Some((id - ACT_SELECT_OPT_BASE) as usize);
                self.select_open = false;
            }
            ACT_BUMP_PROGRESS => {
                self.progress = (self.progress + 0.12).clamp(0.0, 1.0);
            }
            ACT_SAVE => self.saved_flash = true,
            _ => {}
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
                                SidebarItem::new("Dashboard", self.page == Page::Dashboard, ACT_NAV_DASH)
                                    .icon(IconKind::Grid),
                                SidebarItem::new("Account", self.page == Page::Account, ACT_NAV_ACCOUNT)
                                    .icon(IconKind::Settings),
                                SidebarItem::new("Feedback", self.page == Page::Feedback, ACT_NAV_FEEDBACK)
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
                            on_click: ACT_TOGGLE_THEME,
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
