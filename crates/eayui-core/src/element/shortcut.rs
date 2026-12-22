//! Typed keyboard shortcuts and platform-neutral primary modifier helpers (#174).

use super::{Action, ActionId, Message, UiArena};
use winit::keyboard::{KeyCode, ModifiersState, PhysicalKey};

/// Declarative keyboard shortcut descriptor for [`UiArena::on_shortcut`].
///
/// Use [`Shortcut::primary`] for platform-neutral shortcuts (`Cmd` on macOS,
/// `Ctrl` on Windows, Linux, and WebAssembly).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Shortcut {
    /// Lowercase ASCII key character (e.g. `'s'`, `'f'`, `'k'`).
    pub key: char,
    /// Platform-neutral primary modifier (`Cmd` on macOS, `Ctrl` elsewhere).
    pub primary: bool,
    /// Whether `Shift` must be held.
    pub shift: bool,
    /// Whether `Alt` / `Option` must be held.
    pub alt: bool,
}

impl Shortcut {
    /// Creates a shortcut bound to the platform-neutral primary modifier + `key`
    /// (`Cmd+<key>` on macOS, `Ctrl+<key>` on Windows/Linux/web).
    #[must_use]
    pub const fn primary(key: char) -> Self {
        Self {
            key: key.to_ascii_lowercase(),
            primary: true,
            shift: false,
            alt: false,
        }
    }

    /// Requires `Shift` to be held alongside the shortcut.
    #[must_use]
    pub const fn shift(mut self) -> Self {
        self.shift = true;
        self
    }

    /// Requires `Alt` / `Option` to be held alongside the shortcut.
    #[must_use]
    pub const fn alt(mut self) -> Self {
        self.alt = true;
        self
    }

    /// Returns `true` when `(key, mods)` matches this shortcut.
    #[must_use]
    pub fn matches(self, key: char, mods: ModifiersState) -> bool {
        if key.to_ascii_lowercase() != self.key {
            return false;
        }
        if self.primary && !is_primary_modifier(mods) {
            return false;
        }
        mods.shift_key() == self.shift && mods.alt_key() == self.alt
    }
}

/// Returns `true` when the platform's primary shortcut modifier is held
/// (`Cmd` without `Ctrl` on macOS; `Ctrl` without `Cmd` on other native OSes;
/// either `Cmd` or `Ctrl` exclusively on WebAssembly so macOS and Windows/Linux
/// browsers both work).
#[must_use]
pub fn is_primary_modifier(mods: ModifiersState) -> bool {
    #[cfg(target_os = "macos")]
    {
        mods.super_key() && !mods.control_key()
    }
    #[cfg(target_arch = "wasm32")]
    {
        mods.super_key() ^ mods.control_key()
    }
    #[cfg(all(not(target_os = "macos"), not(target_arch = "wasm32")))]
    {
        mods.control_key() && !mods.super_key()
    }
}

/// Resolves a shortcut's lowercase ASCII key from the logical character, falling back
/// to the physical key code so shortcuts work on Cyrillic, Greek, and other non-Latin
/// keyboard layouts (#174).
#[must_use]
pub fn shortcut_ascii_key(logical: &str, physical: PhysicalKey) -> Option<char> {
    let mut chars = logical.chars();
    if let (Some(ch), None) = (chars.next(), chars.next())
        && ch.is_ascii_alphanumeric()
    {
        return Some(ch.to_ascii_lowercase());
    }
    let PhysicalKey::Code(code) = physical else {
        return None;
    };
    let ch = match code {
        KeyCode::KeyA => 'a',
        KeyCode::KeyB => 'b',
        KeyCode::KeyC => 'c',
        KeyCode::KeyD => 'd',
        KeyCode::KeyE => 'e',
        KeyCode::KeyF => 'f',
        KeyCode::KeyG => 'g',
        KeyCode::KeyH => 'h',
        KeyCode::KeyI => 'i',
        KeyCode::KeyJ => 'j',
        KeyCode::KeyK => 'k',
        KeyCode::KeyL => 'l',
        KeyCode::KeyM => 'm',
        KeyCode::KeyN => 'n',
        KeyCode::KeyO => 'o',
        KeyCode::KeyP => 'p',
        KeyCode::KeyQ => 'q',
        KeyCode::KeyR => 'r',
        KeyCode::KeyS => 's',
        KeyCode::KeyT => 't',
        KeyCode::KeyU => 'u',
        KeyCode::KeyV => 'v',
        KeyCode::KeyW => 'w',
        KeyCode::KeyX => 'x',
        KeyCode::KeyY => 'y',
        KeyCode::KeyZ => 'z',
        KeyCode::Digit0 => '0',
        KeyCode::Digit1 => '1',
        KeyCode::Digit2 => '2',
        KeyCode::Digit3 => '3',
        KeyCode::Digit4 => '4',
        KeyCode::Digit5 => '5',
        KeyCode::Digit6 => '6',
        KeyCode::Digit7 => '7',
        KeyCode::Digit8 => '8',
        KeyCode::Digit9 => '9',
        _ => return None,
    };
    Some(ch)
}

impl UiArena {
    /// Registers a typed message to be dispatched when `shortcut` is pressed this frame (#174).
    ///
    /// Built-in text-field shortcuts (`A`/`C`/`X`/`V`/`Z`/`Y`) still take priority while
    /// a text field is focused.
    pub fn on_shortcut<M: Message>(&mut self, shortcut: Shortcut, msg: M) {
        let action = Action::from(msg);
        self.shortcuts.push((shortcut, action.id()));
    }

    /// Finds the first registered shortcut matching `(key, mods)`.
    #[must_use]
    pub(crate) fn match_shortcut(&self, key: char, mods: ModifiersState) -> Option<ActionId> {
        self.shortcuts
            .iter()
            .find(|(s, _)| s.matches(key, mods))
            .map(|(_, id)| *id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn physical_key_fallback_supports_non_latin_layouts() {
        // Cyrillic 'с' on KeyC still resolves to 'c' for Ctrl/Cmd+C.
        assert_eq!(
            shortcut_ascii_key("с", PhysicalKey::Code(KeyCode::KeyC)),
            Some('c')
        );
        // Greek 'ς' on KeyW resolves to 'w'.
        assert_eq!(
            shortcut_ascii_key("ς", PhysicalKey::Code(KeyCode::KeyW)),
            Some('w')
        );
        // ASCII logical character takes precedence.
        assert_eq!(
            shortcut_ascii_key("S", PhysicalKey::Code(KeyCode::KeyS)),
            Some('s')
        );
    }

    #[test]
    fn shortcut_matches_primary_and_shift() {
        let save = Shortcut::primary('s');
        let save_as = Shortcut::primary('s').shift();
        #[cfg(target_os = "macos")]
        let primary = ModifiersState::SUPER;
        #[cfg(not(target_os = "macos"))]
        let primary = ModifiersState::CONTROL;

        assert!(save.matches('s', primary));
        assert!(!save.matches('s', primary | ModifiersState::SHIFT));
        assert!(save_as.matches('s', primary | ModifiersState::SHIFT));
    }
}
