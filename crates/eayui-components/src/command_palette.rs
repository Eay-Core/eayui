//! Command palette overlay (`Cmd+K` / `Esc`) with live filtering and keyboard selection.

use crate::{BORDER_W, Icon, IconKind};
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, FocusNav, NodeId, ScrollId, UiArena, div,
    text, text_medium, text_mono, text_no_wrap,
};

/// Default z-index for the command palette modal overlay.
pub const PALETTE_Z_INDEX: i32 = 200;
/// Default modal panel width in logical pixels.
pub const PALETTE_WIDTH: f32 = 560.0;
/// Default persistent scroll ID for the command palette results list.
pub const PALETTE_DEFAULT_SCROLL_ID: ScrollId = 0xC0A4_D001_0001;
/// Maximum height of the scrollable results list.
const PALETTE_LIST_MAX_H: f32 = 312.0;
/// Backdrop scrim opacity behind the palette modal.
const BACKDROP_ALPHA: f32 = 0.62;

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
    pub fn new(label: &'a str, action_id: impl Into<Action>) -> Self {
        Self {
            label,
            detail: None,
            shortcut: None,
            action_id: action_id.into().id(),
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
    field_id: Option<u64>,
}

impl<'a> CommandPalette<'a> {
    /// Create a new command palette overlay.
    pub fn new(
        query: &'a str,
        items: &'a [CommandItem<'a>],
        selected_index: usize,
        on_dismiss: impl Into<Action>,
    ) -> Self {
        Self {
            query,
            placeholder: "Type a command or search...",
            items,
            selected_index,
            scroll_id: Some(PALETTE_DEFAULT_SCROLL_ID),
            on_dismiss: on_dismiss.into().id(),
            on_focus_input: None,
            field_id: None,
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
    pub fn on_focus_input(mut self, action_id: impl Into<Action>) -> Self {
        self.on_focus_input = Some(action_id.into().id());
        self
    }

    /// Makes the search a built-in controlled text field (`UiArena::text_field`),
    /// focused while the palette is shown: real caret, selection, undo and clipboard;
    /// edits arrive via `EayApp::on_field_change`, Enter via `EayApp::on_field_submit`.
    /// Escape and ArrowUp / ArrowDown still reach the app. Blur it when closing.
    pub fn field_id(mut self, id: u64) -> Self {
        self.field_id = Some(id);
        self
    }

    /// Build the command palette modal overlay into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let mut bound = None;
        let query = match self.field_id {
            Some(id) => {
                let (shown, _) = arena.text_field(id, self.query, Some(|ch: char| ch != '\n'));
                let key =
                    eayui_core::auto_field_of(eayui_core::auto_field_action(id)).unwrap_or(id);
                arena.focus_auto_field(key);
                bound = Some(key);
                std::borrow::Cow::Owned(shown)
            }
            None => std::borrow::Cow::Borrowed(self.query),
        };
        let filtered = filter_commands(self.items, &query);
        let clamped_selected = if filtered.is_empty() {
            0
        } else {
            self.selected_index.min(filtered.len() - 1)
        };

        // Seamless Raycast/shadcn search header (no thick boxy focus ring inside the modal).
        let search_icon = Icon::new(IconKind::Search)
            .size(15.0)
            .color(c.text_muted)
            .build(arena, theme);
        let caret = div()
            .w(1.5)
            .h(16.0)
            .shrink_0()
            .bg(c.accent)
            .rounded(1.0)
            .build(arena);
        let query_inner = if query.is_empty() {
            let ph = text(arena, self.placeholder, c.text_muted, theme.type_scale.body);
            div()
                .row()
                .items_center()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .children([caret, ph])
                .build(arena)
        } else {
            let q = text(arena, query.as_ref(), c.text, theme.type_scale.body);
            let kids = match bound {
                Some(key) => {
                    crate::text_input::bind_text(arena, theme, key, q);
                    vec![q]
                }
                None => vec![q, caret],
            };
            div()
                .row()
                .items_center()
                .grow(1.0)
                .min_w(0.0)
                .gap(1.0)
                .children(kids)
                .build(arena)
        };
        let esc_txt = text_mono(arena, "Esc", c.text_muted, 11.0);
        let esc_txt = text_no_wrap(arena, esc_txt);
        let esc_cap = div()
            .row()
            .items_center()
            .justify_center()
            .shrink_0()
            .px(6.0)
            .py(2.0)
            .bg(c.elevated)
            .hover_bg(c.hover)
            .border(BORDER_W, c.border)
            .rounded(4.0)
            .on_click(Action::from_id(self.on_dismiss))
            .accessible(Accessible::new(AccessRole::Button, "Close"))
            .child(esc_txt)
            .build(arena);

        let mut search_bar = div()
            .row()
            .w_full()
            .items_center()
            .gap(10.0)
            .px(16.0)
            .py(13.0)
            .children([search_icon, query_inner, esc_cap]);
        if let Some(key) = bound {
            search_bar = search_bar.on_click(Action::from_id(eayui_core::auto_field_action(key)));
        } else if let Some(focus_action) = self.on_focus_input {
            search_bar = search_bar.on_click(Action::from_id(focus_action));
        }
        let search_header = search_bar.build(arena);
        let top_divider = div().w_full().h(BORDER_W).bg(c.border).build(arena);

        // Borderless, optically aligned result rows.
        let mut list_rows = Vec::with_capacity(filtered.len().max(1));
        if filtered.is_empty() {
            let empty_icon = Icon::new(IconKind::Search)
                .size(18.0)
                .color(c.text_muted)
                .build(arena, theme);
            let empty_title = text_medium(
                arena,
                "No matching commands",
                c.text_secondary,
                theme.type_scale.small,
            );
            let empty_sub = text(
                arena,
                "Try a different component name or category.",
                c.text_muted,
                theme.type_scale.caption,
            );
            list_rows.push(
                div()
                    .col()
                    .w_full()
                    .items_center()
                    .justify_center()
                    .gap(6.0)
                    .py(40.0)
                    .children([empty_icon, empty_title, empty_sub])
                    .build(arena),
            );
        } else {
            for (idx, item) in filtered.iter().enumerate() {
                let is_selected = idx == clamped_selected;
                let row_bg = if is_selected {
                    c.elevated
                } else {
                    c.surface.with_alpha(0.0)
                };

                let accent_bar = div()
                    .w(2.5)
                    .h(18.0)
                    .shrink_0()
                    .rounded(theme.radius.full)
                    .bg(if is_selected {
                        c.accent
                    } else {
                        c.accent.with_alpha(0.0)
                    })
                    .build(arena);

                let label_node = if is_selected {
                    text_medium(arena, item.label, c.text, theme.type_scale.body)
                } else {
                    text(arena, item.label, c.text, theme.type_scale.body)
                };
                let mut left_col = div().col().gap(2.0).grow(1.0).min_w(0.0).child(label_node);
                if let Some(detail) = item.detail {
                    left_col =
                        left_col.child(text(arena, detail, c.text_muted, theme.type_scale.caption));
                }

                let mut row_builder = div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(10.0)
                    .px(10.0)
                    .py(8.0)
                    .bg(row_bg)
                    .hover_bg(c.hover.with_alpha(0.7))
                    .rounded(theme.radius.md)
                    .on_click(Action::from_id(item.action_id))
                    .accessible(
                        Accessible::new(AccessRole::MenuItem, item.label).selected(is_selected),
                    )
                    .children([accent_bar, left_col.build(arena)]);

                if let Some(sc) = item.shortcut {
                    let sc_txt = text_medium(
                        arena,
                        sc,
                        if is_selected {
                            c.text_secondary
                        } else {
                            c.text_muted
                        },
                        theme.type_scale.caption,
                    );
                    let sc_txt = text_no_wrap(arena, sc_txt);
                    let sc_pill = div()
                        .row()
                        .items_center()
                        .justify_center()
                        .shrink_0()
                        .px(7.0)
                        .py(2.0)
                        .bg(if is_selected { c.surface } else { c.elevated })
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
            .w_full()
            .gap(2.0)
            .p(6.0)
            .h(PALETTE_LIST_MAX_H)
            .focus_nav(FocusNav::Vertical)
            .children(list_rows);
        if let Some(sid) = self.scroll_id {
            list_builder = list_builder.scroll_y(sid);
        } else {
            list_builder = list_builder.clip();
        }
        let results_list = list_builder.build(arena);
        let bottom_divider = div().w_full().h(BORDER_W).bg(c.border).build(arena);

        let keycap = |arena: &mut UiArena, k: &str, label: &str| {
            let kt = text_mono(arena, k, c.text_secondary, 10.5);
            let kt = text_no_wrap(arena, kt);
            let cap = div()
                .row()
                .items_center()
                .justify_center()
                .shrink_0()
                .px(5.0)
                .py(1.5)
                .bg(c.surface)
                .border(BORDER_W, c.border)
                .rounded(4.0)
                .child(kt)
                .build(arena);
            let lt = text(arena, label, c.text_muted, theme.type_scale.caption);
            let lt = text_no_wrap(arena, lt);
            div()
                .row()
                .items_center()
                .shrink_0()
                .gap(5.0)
                .children([cap, lt])
                .build(arena)
        };

        let hints = div()
            .row()
            .items_center()
            .gap(14.0)
            .children([
                keycap(arena, "Up/Down", "Navigate"),
                keycap(arena, "Enter", "Open"),
                keycap(arena, "Esc", "Close"),
            ])
            .build(arena);
        let count_str = if filtered.len() == 1 {
            "1 result".to_string()
        } else {
            format!("{} results", filtered.len())
        };
        let count_lbl = text_mono(arena, count_str, c.text_muted, 11.0);
        let count_lbl = text_no_wrap(arena, count_lbl);

        let footer_bar = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(14.0)
            .py(9.0)
            .bg(c.elevated.with_alpha(0.5))
            .children([hints, count_lbl])
            .build(arena);

        let modal = div()
            .col()
            .w(PALETTE_WIDTH)
            .bg(c.surface)
            .border(BORDER_W, c.border_strong)
            .rounded(theme.radius.lg)
            .box_shadow(theme.shadow.lg)
            .clip()
            .z_index(PALETTE_Z_INDEX + 1)
            .blocks_pointer()
            .accessible(Accessible::new(AccessRole::Dialog, "Command palette").modal(true))
            .children([
                search_header,
                top_divider,
                results_list,
                bottom_divider,
                footer_bar,
            ])
            .build(arena);
        arena.set_focus_trap(modal);
        arena.set_modal_dismiss(Action::from_id(self.on_dismiss));
        arena.set_text_capture(true);

        // Centered container aligned horizontally and vertically inside the viewport.
        let modal_wrapper = div()
            .row()
            .absolute()
            .inset_all(0.0)
            .w_full()
            .h_full()
            .items_center()
            .justify_center()
            .px(theme.space.xl)
            .py(theme.space.lg)
            .z_index(PALETTE_Z_INDEX + 1)
            .child(modal)
            .build(arena);

        let scrim = div()
            .absolute()
            .inset_all(0.0)
            .w_full()
            .h_full()
            .bg(c.canvas.with_alpha(BACKDROP_ALPHA))
            .z_index(PALETTE_Z_INDEX)
            .blocks_pointer()
            .on_click(Action::from_id(self.on_dismiss))
            .build(arena);

        div()
            .absolute()
            .inset_all(0.0)
            .w_full()
            .h_full()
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
            CommandItem::new("Switch Theme", Action::from_id(1))
                .detail("Cycle Dark, Light, Cobalt"),
            CommandItem::new("Open Drawer", Action::from_id(2)).detail("Inspect Arena state"),
            CommandItem::new("Reset Progress", Action::from_id(3)),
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
        let items = [CommandItem::new("Run Scan", Action::from_id(10))];

        let root =
            CommandPalette::new("", &items, 0, Action::from_id(99)).build(&mut arena, &theme);
        assert!(arena.nodes[root].style.position_absolute);
        assert_eq!(arena.nodes[root].style.z_index, PALETTE_Z_INDEX);

        let scrim = arena.nodes[root].children[0];
        assert_eq!(arena.nodes[scrim].on_click, Some(99));
    }
}
