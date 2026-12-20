//! Shared `disabled` / `invalid` / `hint` form state for composite inputs that build
//! their own field chrome (`PasswordInput`, `PhoneInput`, `NumberInput`, ...).

use eayui_core::{CursorStyle, EayTheme, NodeId, Rgba, UiArena, div, text};

/// Opacity applied to a disabled field subtree.
const DISABLED_OPACITY: f32 = 0.5;

/// Form-field state shared by composite inputs.
#[derive(Debug, Clone, Default)]
pub(crate) struct FieldState {
    pub disabled: bool,
    pub invalid: bool,
    pub hint: Option<String>,
}

impl FieldState {
    /// Border colour for the field box: `danger` when invalid, else `accent` when focused.
    pub fn border(&self, theme: &EayTheme, focused: bool, base: Rgba) -> Rgba {
        if self.invalid {
            theme.colors.danger
        } else if focused && !self.disabled {
            theme.colors.accent
        } else {
            base
        }
    }

    /// Applies the disabled treatment to `root` and appends the hint line, if any.
    pub fn finish(self, arena: &mut UiArena, theme: &EayTheme, root: NodeId) -> NodeId {
        if self.disabled {
            disable_subtree(arena, root);
        }
        let Some(hint) = self.hint else {
            return root;
        };
        let color = if self.invalid {
            theme.colors.danger
        } else {
            theme.colors.text_muted
        };
        let hint = text(arena, hint, color, theme.type_scale.caption);
        div()
            .col()
            .gap(theme.space.xs)
            .children([root, hint])
            .build(arena)
    }
}

/// Strips every interaction from `root`'s subtree so it can't be clicked, dragged,
/// hovered, or reached with Tab, and dims it.
fn disable_subtree(arena: &mut UiArena, root: NodeId) {
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        let node = &mut arena.nodes[id];
        node.on_click = None;
        node.on_drag = None;
        node.on_context_menu = None;
        node.style.hover_bg = None;
        if node.style.cursor.is_some() {
            node.style.cursor = Some(CursorStyle::NotAllowed);
        }
        stack.extend(node.children.iter().copied());
    }
    let root = &mut arena.nodes[root];
    root.style.opacity *= DISABLED_OPACITY;
    root.style.cursor = Some(CursorStyle::NotAllowed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_field_drops_all_actions_and_wraps_hint() {
        let theme = EayTheme::dark();
        let mut arena = UiArena::default();
        let btn = div()
            .on_click(eayui_core::Action::from_id(7))
            .hover_bg(theme.colors.hover)
            .build(&mut arena);
        let root = div()
            .on_drag(eayui_core::Action::from_id(8))
            .child(btn)
            .build(&mut arena);
        let state = FieldState {
            disabled: true,
            invalid: true,
            hint: Some("Required".into()),
        };
        assert_eq!(
            state.border(&theme, true, theme.colors.border),
            theme.colors.danger
        );
        let out = state.finish(&mut arena, &theme, root);
        assert_ne!(out, root);
        assert!(arena.nodes[btn].on_click.is_none() && arena.nodes[btn].style.hover_bg.is_none());
        assert!(arena.nodes[root].on_drag.is_none());
        assert!(arena.nodes[root].style.opacity < 1.0);
    }
}
