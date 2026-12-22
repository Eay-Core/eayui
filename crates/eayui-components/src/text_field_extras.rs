//! Shared clear-button and character-counter helpers for `TextInput`, `TextArea`, and
//! `InputGroup` (#216).

use eayui_core::element::grapheme_count;
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, CursorStyle, EayTheme, NodeId, UiArena, div, text,
    text_mono,
};

use crate::{Icon, IconKind};

/// Shared optional features for `TextInput`, `TextArea`, and `InputGroup` (#216).
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct TextFieldExtras {
    pub(crate) max_length: Option<usize>,
    pub(crate) show_counter: bool,
    pub(crate) clearable: bool,
    pub(crate) on_clear: Option<ActionId>,
}

impl TextFieldExtras {
    /// Applies `max_length` to `auto_key` and returns the clear action to wire when the field is
    /// clearable, non-empty, and editable.
    pub(crate) fn apply_and_clear_action(
        self,
        arena: &mut UiArena,
        auto_key: Option<u64>,
        is_empty: bool,
        locked: bool,
    ) -> Option<ActionId> {
        if let Some(k) = auto_key {
            arena.set_auto_field_max_length(k, self.max_length);
        }
        if locked || is_empty {
            return None;
        }
        if let Some(act) = self.on_clear {
            Some(act)
        } else if self.clearable {
            auto_key.map(|k| arena.auto_field_clear_action(k))
        } else {
            None
        }
    }
}

/// Builds the footer row under a text field combining an optional hint and optional counter.
pub(crate) fn build_footer_row(
    arena: &mut UiArena,
    theme: &EayTheme,
    hint: Option<&str>,
    invalid: bool,
    value: &str,
    extras: TextFieldExtras,
) -> Option<NodeId> {
    if hint.is_none() && !extras.show_counter {
        return None;
    }
    let mut row = div()
        .row()
        .w_full()
        .items_center()
        .justify_between()
        .gap(8.0);
    if let Some(h) = hint {
        let color = if invalid {
            theme.colors.danger
        } else {
            theme.colors.text_muted
        };
        row = row.child(text(arena, h, color, theme.type_scale.caption));
    } else {
        row = row.child(div().grow(1.0).build(arena));
    }
    if extras.show_counter {
        row = row.child(build_char_counter(arena, theme, value, extras.max_length));
    }
    Some(row.build(arena))
}

/// Builds a 24×24 px clear button that dispatches `action` (#216, #218).
pub(crate) fn build_clear_button(
    arena: &mut UiArena,
    theme: &EayTheme,
    action: ActionId,
    label: &str,
) -> NodeId {
    let icon = Icon::new(IconKind::Close)
        .size(12.0)
        .color(theme.colors.text_muted)
        .build(arena, theme);
    div()
        .row()
        .w(24.0)
        .h(24.0)
        .shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme.radius.sm)
        .hover_bg(theme.colors.hover)
        .cursor(CursorStyle::Pointer)
        .on_click(Action::from_id(action))
        .accessible(Accessible::new(AccessRole::Button, label))
        .child(icon)
        .build(arena)
}

/// Builds a grapheme-aware character counter (`"{len}/{max}"` or `"{len}"`), marked as a live
/// region when the length is at least 80% of `max_length` (#216).
pub(crate) fn build_char_counter(
    arena: &mut UiArena,
    theme: &EayTheme,
    value: &str,
    max_length: Option<usize>,
) -> NodeId {
    let len = grapheme_count(value);
    let label = match max_length {
        Some(max) => format!("{len}/{max}"),
        None => len.to_string(),
    };
    let near_limit =
        max_length.is_some_and(|m| m > 0 && len.saturating_mul(5) >= m.saturating_mul(4));
    let at_limit = max_length.is_some_and(|m| len >= m);
    let color = if at_limit {
        theme.colors.danger
    } else if near_limit {
        theme.colors.warning
    } else {
        theme.colors.text_muted
    };
    let txt = text_mono(arena, label.clone(), color, theme.type_scale.caption);
    div()
        .row()
        .shrink_0()
        .accessible(Accessible::new(AccessRole::Status, label).live(near_limit))
        .child(txt)
        .build(arena)
}
