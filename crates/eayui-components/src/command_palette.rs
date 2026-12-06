//! Command palette overlay (`Cmd+K` / `Esc`) with live filtering and keyboard selection.

use crate::{BORDER_W, TextInput};
use eayui_core::{ActionId, EayTheme, NodeId, ScrollId, UiArena, div, text};

/// Default z-index for the command palette modal overlay.
pub const PALETTE_Z_INDEX: i32 = 200;
/// Default modal panel width in logical pixels.
pub const PALETTE_WIDTH: f32 = 540.0;
/// Top offset of the centered modal in logical pixels.
const PALETTE_TOP_OFFSET: f32 = 96.0;
/// Maximum height of the scrollable results list.
const PALETTE_LIST_MAX_H: f32 = 280.0;
/// Backdrop scrim opacity behind the palette modal.
const BACKDROP_ALPHA: f32 = 0.55;

/// A single actionable entry in [`CommandPalette`].
#[derive(Debug, Clone, Copy)]
pub struct CommandItem<'a> {
    /// Display title of the command.
    pub label: &'a str,
    /// Optional category or description shown on the right/subtitle.
    pub detail: Option<&'a str>,
    /// Optional keyboard shortcut hint (e.g. `"F2"`).
    pub shortcut: Option<&'a str>,
    /// Action dispatched when the item is clicked or confirmed via `Enter`.
    pub action_id: ActionId,
}

impl<'a> CommandItem<'a> {
    /// Construct a new command item with a label and action ID.
    pub const fn new(label: &'a str, action_id: ActionId) -> Self {
        Self {
            label,
            detail: None,
            shortcut: None,
            action_id,
        }
    }

    /// Attach a secondary detail string.
    pub const fn detail(mut self, detail: &'a str) -> Self {
        self.detail = Some(detail);
        self
    }

    /// Attach a keyboard shortcut badge.
    pub const fn shortcut(mut self, shortcut: &'a str) -> Self {
        self.shortcut = Some(shortcut);
        self
    }
}

/// Filter `items` by case-insensitive substring match on `label` or `detail`.
pub fn filter_commands<'a>(items: &'a [CommandItem<'a>], query: &str) -> Vec<CommandItem<'a>> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return items.to_vec();
    }
    let needle = trimmed.to_ascii_lowercase();
    items
        .iter()
        .copied()
        .filter(|item| {
            item.label.to_ascii_lowercase().contains(&needle)
                || item
                    .detail
                    .is_some_and(|d| d.to_ascii_lowercase().contains(&needle))
        })
        .collect()
}

/// Modal command launcher overlay (`Cmd+K` / `Ctrl+K` to open, `Esc` to dismiss).
pub struct CommandPalette<'a> {
    query: &'a str,
    placeholder: &'a str,
    items: &'a [CommandItem<'a>],
    selected_index: usize,
    scroll_id: Option<ScrollId>,
    on_dismiss: ActionId,
    on_focus_input: Option<ActionId>,
}

impl<'a> CommandPalette<'a> {
    /// Create a new command palette overlay.
    pub fn new(
        query: &'a str,
        items: &'a [CommandItem<'a>],
        selected_index: usize,
        on_dismiss: ActionId,
    ) -> Self {
        Self {
            query,
            placeholder: "Type a command or search...",
            items,
            selected_index,
            scroll_id: None,
            on_dismiss,
            on_focus_input: None,
        }
    }

    /// Override the search input placeholder.
    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = placeholder;
        self
    }

    /// Enable vertical scrolling for the filtered results list.
    pub fn scroll_y(mut self, scroll_id: ScrollId) -> Self {
        self.scroll_id = Some(scroll_id);
        self
    }

    /// Optional action dispatched when clicking the search input.
    pub fn on_focus_input(mut self, action_id: ActionId) -> Self {
        self.on_focus_input = Some(action_id);
        self
    }

    /// Build the command palette modal overlay into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let filtered = filter_commands(self.items, self.query);
        let clamped_selected = if filtered.is_empty() {
            0
        } else {
            self.selected_index.min(filtered.len() - 1)
        };

        let mut input_builder = TextInput::new(self.query)
            .placeholder(self.placeholder)
            .focused(true);
        if let Some(focus_action) = self.on_focus_input {
            input_builder = input_builder.on_click(focus_action);
        }
        let search_input = input_builder.build(arena, theme);

        let mut list_rows = Vec::with_capacity(filtered.len().max(1));
        if filtered.is_empty() {
            let empty_msg = text(
                arena,
                "No matching commands",
                c.text_muted,
                theme.type_scale.small,
            );
            list_rows.push(
                div()
                    .p(theme.space.md)
                    .child(empty_msg)
                    .build(arena),
            );
        } else {
            for (idx, item) in filtered.iter().enumerate() {
                let is_selected = idx == clamped_selected;
                let row_bg = if is_selected { c.hover } else { c.elevated };
                let border_col = if is_selected {
                    c.focus_ring
                } else {
                    c.border
                };

                let label_node = text(arena, item.label, c.text, theme.type_scale.body);
                let mut left_col = div().col().gap(2.0).grow(1.0).child(label_node);
                if let Some(detail) = item.detail {
                    left_col =
                        left_col.child(text(arena, detail, c.text_muted, theme.type_scale.caption));
                }

                let mut row_builder = div()
                    .row()
                    .gap(theme.space.sm)
                    .px(theme.space.md)
                    .py(theme.space.sm)
                    .bg(row_bg)
                    .hover_bg(c.hover)
                    .border(BORDER_W, border_col)
                    .rounded(theme.radius.sm)
                    .on_click(item.action_id)
                    .child(left_col.build(arena));

                if let Some(sc) = item.shortcut {
                    let sc_txt = text(arena, sc, c.text_secondary, theme.type_scale.caption);
                    let sc_pill = div()
                        .px(theme.space.xs)
                        .py(2.0)
                        .bg(c.surface)
                        .border(BORDER_W, c.border)
                        .rounded(theme.radius.sm)
                        .child(sc_txt)
                        .build(arena);
                    row_builder = row_builder.child(sc_pill);
                }

                list_rows.push(row_builder.build(arena));
            }
        }

        let mut list_builder = div()
            .col()
            .gap(theme.space.xs)
            .h(PALETTE_LIST_MAX_H)
            .children(list_rows);
        if let Some(sid) = self.scroll_id {
            list_builder = list_builder.scroll_y(sid);
        } else {
            list_builder = list_builder.clip();
        }
        let results_list = list_builder.build(arena);

        let hint_bar = text(
            arena,
            "Up/Down to navigate • Enter to run • Esc to close",
            c.text_muted,
            theme.type_scale.caption,
        );

        let modal = div()
            .col()
            .gap(theme.space.md)
            .p(theme.space.lg)
            .w(PALETTE_WIDTH)
            .bg(c.elevated)
            .border(BORDER_W, c.border_strong)
            .rounded(theme.radius.lg)
            .z_index(PALETTE_Z_INDEX + 1)
            .children([search_input, results_list, hint_bar])
            .build(arena);

        // Centered horizontal container positioned near the top of the viewport.
        let modal_wrapper = div()
            .row()
            .absolute()
            .inset(Some(PALETTE_TOP_OFFSET), Some(0.0), None, Some(0.0))
            .px(theme.space.xl)
            .z_index(PALETTE_Z_INDEX + 1)
            .child(div().grow(1.0).build(arena))
            .child(modal)
            .child(div().grow(1.0).build(arena))
            .build(arena);

        let scrim = div()
            .absolute()
            .inset_all(0.0)
            .bg(c.canvas.with_alpha(BACKDROP_ALPHA))
            .z_index(PALETTE_Z_INDEX)
            .on_click(self.on_dismiss)
            .build(arena);

        div()
            .absolute()
            .inset_all(0.0)
            .z_index(PALETTE_Z_INDEX)
            .children([scrim, modal_wrapper])
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_commands_should_match_label_and_detail_case_insensitively() {
        let items = [
            CommandItem::new("Switch Theme", 1).detail("Cycle Dark, Light, Cobalt"),
            CommandItem::new("Open Drawer", 2).detail("Inspect Arena state"),
            CommandItem::new("Reset Progress", 3),
        ];

        let by_label = filter_commands(&items, "drawer");
        assert_eq!(by_label.len(), 1);
        assert_eq!(by_label[0].action_id, 2);

        let by_detail = filter_commands(&items, "cobalt");
        assert_eq!(by_detail.len(), 1);
        assert_eq!(by_detail[0].action_id, 1);

        let all = filter_commands(&items, "   ");
        assert_eq!(all.len(), 3);
    }

    #[test]
    fn command_palette_should_set_overlay_z_index_and_scrim_dismiss() {
        let mut arena = UiArena::default();
        let theme = EayTheme::default();
        let items = [CommandItem::new("Run Scan", 10)];

        let root = CommandPalette::new("", &items, 0, 99).build(&mut arena, &theme);
        assert!(arena.nodes[root].style.position_absolute);
        assert_eq!(arena.nodes[root].style.z_index, PALETTE_Z_INDEX);

        let scrim = arena.nodes[root].children[0];
        assert_eq!(arena.nodes[scrim].on_click, Some(99));
    }
}
