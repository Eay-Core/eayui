//! `Authentication` category blocks (`login-04`).

pub(crate) mod split_auth;

use crate::DocsApp;
use crate::blocks::catalog::{BlockCategory, BlockEntry, STD_FAQ_RESPONSIVE, STD_FAQ_THEME};
use eayui_core::{NodeId, UiArena};

/// Catalog entries for all `Authentication` showcase blocks.
pub(crate) const ENTRIES: &[BlockEntry] = &[BlockEntry {
    index: 2,
    slug: "login-04",
    short_name: "Split Auth & 2FA",
    title: "Split-Screen Auth & 2FA Suite",
    category: BlockCategory::Authentication,
    subgroup: "Split layouts",
    summary: "Multi-mode Sign In, Sign Up, and 2FA OTP verification screen with PasswordInput generator and PhoneInput.",
    overview: "A full authentication flow supporting Sign In, Account Creation, and 6-digit 2FA verification in a split visual layout. Features a strength-checked PasswordInput with one-click strong password generation, country-code cycling PhoneInput, OAuth buttons, and crisp validation banners.",
    widgets: &["password-input", "phone-input", "input-otp", "checkbox"],
    faqs: &[
        (
            "Can I swap between Sign In, Sign Up, and 2FA without page reload?",
            "Yes. All three states live behind a single enum or usize mode index in your app state, making transitions instantaneous and zero-flicker.",
        ),
        STD_FAQ_THEME,
        STD_FAQ_RESPONSIVE,
    ],
}];

impl DocsApp {
    /// Dispatches rendering for `Authentication` category blocks.
    pub(crate) fn render_auth_block(
        &self,
        arena: &mut UiArena,
        index: usize,
        max_w: f32,
        order: usize,
    ) -> Option<NodeId> {
        match index {
            2 => Some(self.render_block_login_04(arena, max_w, order)),
            _ => None,
        }
    }
}
