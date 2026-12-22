use crate::{BORDER_W, Icon, IconKind};
use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, UiArena, div, text, text_medium,
    text_no_wrap, text_semibold,
};

// ---------------------------------------------------------------------------
// NavigationRail
// ---------------------------------------------------------------------------

/// Single destination inside an adaptive [`NavigationRail`].
#[derive(Debug, Clone)]
pub struct NavRailDestination {
    /// Destination label shown below icon (compact) or beside icon (extended).
    pub label: String,
    /// Geometric icon glyph.
    pub icon: IconKind,
    /// Action dispatched when selected.
    pub action: ActionId,
    /// Optional compact unread badge string (e.g. `"5"`).
    pub badge: Option<String>,
}

impl NavRailDestination {
    /// Creates a new [`NavRailDestination`].
    #[must_use]
    pub fn new(label: impl Into<String>, icon: IconKind, action: impl Into<Action>) -> Self {
        Self {
            label: label.into(),
            icon,
            action: action.into().id(),
            badge: None,
        }
    }

    /// Attaches an optional badge string to this destination.
    #[must_use]
    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }
}

/// Flutter-inspired vertical side navigation rail supporting compact icon-rail
/// and extended desktop modes with leading FAB/brand and trailing footer slots.
pub struct NavigationRail {
    destinations: Vec<NavRailDestination>,
    selected: usize,
    extended: bool,
    leading: Option<NodeId>,
    trailing: Option<NodeId>,
    height: Option<f32>,
    anim_id: u64,
}

impl NavigationRail {
    /// Creates a [`NavigationRail`] over `destinations` with active index `selected`.
    #[must_use]
    pub fn new(
        destinations: impl IntoIterator<Item = NavRailDestination>,
        selected: usize,
    ) -> Self {
        Self {
            destinations: destinations.into_iter().collect(),
            selected,
            extended: false,
            leading: None,
            trailing: None,
            height: None,
            anim_id: 0x4E52_4149_0001,
        }
    }

    /// Toggles extended label-beside-icon desktop mode (default `false` compact rail).
    #[must_use]
    pub fn extended(mut self, extended: bool) -> Self {
        self.extended = extended;
        self
    }

    /// Places a leading widget (such as a compact FAB or collapse button) at the top.
    #[must_use]
    pub fn leading(mut self, node: NodeId) -> Self {
        self.leading = Some(node);
        self
    }

    /// Places a trailing widget (such as settings or user avatar) at the bottom.
    #[must_use]
    pub fn trailing(mut self, node: NodeId) -> Self {
        self.trailing = Some(node);
        self
    }

    /// Sets an explicit rail height in logical pixels.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(120.0));
        self
    }

    /// Sets a unique spring animation key for smooth width interpolation.
    #[must_use]
    pub fn id(mut self, anim_id: u64) -> Self {
        self.anim_id = anim_id;
        self
    }

    /// Builds the adaptive [`NavigationRail`] into `arena`.
    #[must_use]
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let target_w = if self.extended { 184.0 } else { 72.0 };
        let w = arena
            .animate_spring(self.anim_id, target_w)
            .clamp(68.0, 196.0);
        let is_wide = w > 120.0;

        let count = self.destinations.len();
        let active = if count == 0 {
            0
        } else {
            self.selected.min(count - 1)
        };

        let mut dest_nodes = Vec::with_capacity(count);
        for (idx, dest) in self.destinations.into_iter().enumerate() {
            let is_active = idx == active;
            let fg = if is_active { c.accent } else { c.text_muted };
            let ic = Icon::new(dest.icon)
                .size(15.0)
                .color(fg)
                .build(arena, theme);

            let badge_node = dest.badge.map(|b| {
                let raw = text(
                    arena,
                    b,
                    if is_active { c.on_accent } else { c.text_muted },
                    10.0,
                );
                let b_txt = text_no_wrap(arena, raw);
                div()
                    .px(5.0)
                    .py(1.0)
                    .rounded(theme.radius.full)
                    .bg(if is_active { c.accent } else { c.elevated })
                    .border(BORDER_W, if is_active { c.accent } else { c.border })
                    .child(b_txt)
                    .build(arena)
            });

            let item = if is_wide {
                let lbl = if is_active {
                    text_semibold(arena, &dest.label, c.text, theme.type_scale.small)
                } else {
                    text_medium(arena, &dest.label, c.text_muted, theme.type_scale.small)
                };
                let left = div()
                    .row()
                    .items_center()
                    .gap(10.0)
                    .children([ic, text_no_wrap(arena, lbl)])
                    .build(arena);
                let mut row_kids = vec![left];
                if let Some(b) = badge_node {
                    row_kids.push(b);
                }
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .px(10.0)
                    .py(8.0)
                    .rounded(theme.radius.md)
                    .bg(if is_active {
                        c.accent.with_alpha(0.14)
                    } else {
                        c.surface
                    })
                    .hover_bg(c.hover)
                    .on_click(Action::from_id(dest.action))
                    .accessible(Accessible::new(AccessRole::Link, &dest.label).current(is_active))
                    .children(row_kids)
                    .build(arena)
            } else {
                let pill = div()
                    .row()
                    .w(44.0)
                    .h(28.0)
                    .items_center()
                    .justify_center()
                    .rounded(theme.radius.full)
                    .bg(if is_active {
                        c.accent.with_alpha(0.16)
                    } else {
                        c.surface
                    })
                    .child(ic)
                    .build(arena);
                let raw_lbl = if is_active {
                    text_semibold(arena, &dest.label, c.text, 10.5)
                } else {
                    text(arena, &dest.label, c.text_muted, 10.5)
                };
                let lbl = text_no_wrap(arena, raw_lbl);
                div()
                    .col()
                    .w_full()
                    .items_center()
                    .gap(3.0)
                    .py(4.0)
                    .rounded(theme.radius.md)
                    .hover_bg(c.hover)
                    .on_click(Action::from_id(dest.action))
                    .accessible(Accessible::new(AccessRole::Link, &dest.label).current(is_active))
                    .children([pill, lbl])
                    .build(arena)
            };
            dest_nodes.push(item);
        }

        let mut rail_kids = Vec::new();
        if let Some(lead) = self.leading {
            rail_kids.push(
                div()
                    .row()
                    .w_full()
                    .justify_center()
                    .py(4.0)
                    .child(lead)
                    .build(arena),
            );
        }
        rail_kids.push(
            div()
                .col()
                .w_full()
                .grow(1.0)
                .gap(4.0)
                .children(dest_nodes)
                .build(arena),
        );
        if let Some(trail) = self.trailing {
            rail_kids.push(
                div()
                    .row()
                    .w_full()
                    .justify_center()
                    .py(4.0)
                    .child(trail)
                    .build(arena),
            );
        }

        let mut rail = div()
            .col()
            .w(w)
            .shrink_0()
            .p(8.0)
            .gap(8.0)
            .clip()
            .bg(c.surface)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.lg);
        if let Some(h) = self.height {
            rail = rail.h(h);
        }
        rail.accessible(Accessible::new(AccessRole::Navigation, "Navigation rail"))
            .children(rail_kids)
            .build(arena)
    }
}

// ---------------------------------------------------------------------------
// TagInput (Interactive Multi-Tag Chip Field)
// ---------------------------------------------------------------------------

/// Trims and inserts `candidate` into `tags` if non-empty, unique (case-insensitive),
/// and below `max_tags`. Returns `true` if inserted.
pub fn add_unique_tag(tags: &mut Vec<String>, candidate: &str, max_tags: usize) -> bool {
    let trimmed = candidate.trim();
    if trimmed.is_empty() || tags.len() >= max_tags {
        return false;
    }
    if tags.iter().any(|t| t.eq_ignore_ascii_case(trimmed)) {
        return false;
    }
    tags.push(trimmed.to_string());
    true
}

/// Interactive multi-tag chip input field with removable tag pills, live keyboard
/// typing draft, visible theme focus ring, and optional quick-add suggestions.
pub struct TagInput<'a> {
    tags: &'a [String],
    draft: &'a str,
    placeholder: &'a str,
    focused: bool,
    max_tags: usize,
    on_focus: ActionId,
    on_remove_base: ActionId,
    suggestions: Vec<(&'a str, ActionId)>,
    width: Option<f32>,
    field_id: Option<u64>,
}

impl<'a> TagInput<'a> {
    /// Creates a [`TagInput`] bound to `tags`, live `draft`, focus click, and remove message constructor.
    #[must_use]
    pub fn new<M: eayui_core::Message>(
        tags: &'a [String],
        draft: &'a str,
        on_focus: impl Into<Action>,
        on_remove: impl Fn(usize) -> M + 'static,
    ) -> Self {
        Self {
            tags,
            draft,
            placeholder: "Type tag and press Enter...",
            focused: false,
            max_tags: 8,
            on_focus: on_focus.into().id(),
            on_remove_base: eayui_core::indexed(on_remove),
            suggestions: Vec::new(),
            width: None,
            field_id: None,
        }
    }

    /// Makes the draft a built-in controlled text field (`UiArena::text_field`):
    /// the arena edits it, reports edits via `EayApp::on_field_change` and Enter via
    /// `EayApp::on_field_submit`. The focus action still runs when it gains focus.
    #[must_use]
    pub const fn field_id(mut self, id: u64) -> Self {
        self.field_id = Some(id);
        self
    }

    /// Sets placeholder hint shown when `draft` is empty.
    #[must_use]
    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = placeholder;
        self
    }

    /// Highlights the input border with `theme.colors.focus_ring` and renders a live caret.
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Sets maximum allowed tags displayed in the footer counter.
    #[must_use]
    pub fn max_tags(mut self, max_tags: usize) -> Self {
        self.max_tags = max_tags.max(1);
        self
    }

    /// Appends clickable quick-add suggestion pills below the input box.
    #[must_use]
    pub fn suggestions<A: Into<Action>>(
        mut self,
        items: impl IntoIterator<Item = (&'a str, A)>,
    ) -> Self {
        self.suggestions = items
            .into_iter()
            .map(|(label, action)| (label, action.into().id()))
            .collect();
        self
    }

    /// Sets an explicit field width in logical pixels.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(180.0));
        self
    }

    /// Builds the [`TagInput`] field into `arena`.
    #[must_use]
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let mut pills = Vec::with_capacity(self.tags.len() + 1);
        let mut draft = std::borrow::Cow::Borrowed(self.draft);
        let mut on_focus = Some(self.on_focus);
        let auto_key = self.field_id.and_then(|_| {
            crate::text_input::field_text(
                arena,
                self.field_id,
                &mut on_focus,
                &mut draft,
                &mut self.focused,
                [Some(self.placeholder), None],
                Some(|ch: char| ch != '\n'),
            )
        });
        let on_focus = on_focus.unwrap_or(self.on_focus);
        let draft = draft.as_ref();

        for (idx, tag) in self.tags.iter().enumerate() {
            let raw_tag = text_medium(arena, tag, c.text, theme.type_scale.caption);
            let lbl = text_no_wrap(arena, raw_tag);
            let close = Icon::new(IconKind::Close)
                .size(10.0)
                .color(c.text_muted)
                .build(arena, theme);
            let rm_btn = div()
                .row()
                .items_center()
                .justify_center()
                .w(16.0)
                .h(16.0)
                .rounded(theme.radius.full)
                .hover_bg(c.hover)
                .on_click(Action::from_id(self.on_remove_base + idx as ActionId))
                .accessible(Accessible::new(AccessRole::Button, format!("Remove {tag}")))
                .child(close)
                .build(arena);
            pills.push(
                div()
                    .row()
                    .items_center()
                    .gap(5.0)
                    .px(8.0)
                    .py(3.0)
                    .rounded(theme.radius.full)
                    .bg(c.elevated)
                    .border(BORDER_W, c.border_strong)
                    .children([lbl, rm_btn])
                    .build(arena),
            );
        }

        let bound = auto_key.filter(|_| self.focused && !draft.is_empty());
        let input_text = if let Some(k) = bound {
            let t = text(arena, draft, c.text, theme.type_scale.small);
            crate::text_input::bind_text(arena, theme, k, t);
            t
        } else if draft.is_empty() {
            if self.focused {
                text(arena, "|", c.accent, theme.type_scale.small)
            } else {
                text(
                    arena,
                    self.placeholder,
                    c.text_muted,
                    theme.type_scale.small,
                )
            }
        } else if self.focused {
            text(arena, format!("{draft}|"), c.text, theme.type_scale.small)
        } else {
            text(arena, draft, c.text, theme.type_scale.small)
        };
        pills.push(
            div()
                .row()
                .items_center()
                .px(4.0)
                .py(3.0)
                .child(input_text)
                .build(arena),
        );

        let field_box = div()
            .row()
            .wrap()
            .w_full()
            .min_h(42.0)
            .items_center()
            .gap(6.0)
            .px(10.0)
            .py(6.0)
            .bg(c.surface)
            .border(
                if self.focused { 1.5 } else { BORDER_W },
                if self.focused { c.focus_ring } else { c.border },
            )
            .rounded(theme.radius.md)
            .on_click(Action::from_id(on_focus))
            .accessible(
                Accessible::new(
                    AccessRole::TextInput,
                    if self.placeholder.is_empty() {
                        "Add tag"
                    } else {
                        self.placeholder
                    },
                )
                .value(draft),
            )
            .children(pills)
            .build(arena);

        let mut parts = vec![field_box];

        let meta = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                text(
                    arena,
                    "Press Enter to add · Backspace removes last",
                    c.text_muted,
                    11.0,
                ),
                text(
                    arena,
                    format!("{} / {}", self.tags.len(), self.max_tags),
                    c.text_muted,
                    11.0,
                ),
            ])
            .build(arena);
        parts.push(meta);

        if !self.suggestions.is_empty() {
            let mut sug_nodes = Vec::with_capacity(self.suggestions.len() + 1);
            sug_nodes.push(text(arena, "Quick add:", c.text_muted, 11.0));
            for (lbl, act) in self.suggestions {
                let already = self.tags.iter().any(|t| t.eq_ignore_ascii_case(lbl));
                if !already {
                    let plus_ic = Icon::new(IconKind::Plus)
                        .size(9.0)
                        .color(c.text_muted)
                        .build(arena, theme);
                    let raw_sug = text(arena, lbl, c.text_secondary, 11.0);
                    let sug_lbl = text_no_wrap(arena, raw_sug);
                    sug_nodes.push(
                        div()
                            .row()
                            .items_center()
                            .gap(4.0)
                            .px(8.0)
                            .py(3.0)
                            .rounded(theme.radius.full)
                            .bg(c.canvas)
                            .border(BORDER_W, c.border)
                            .hover_bg(c.hover)
                            .on_click(Action::from_id(act))
                            .accessible(Accessible::new(AccessRole::Button, format!("Add {lbl}")))
                            .children([plus_ic, sug_lbl])
                            .build(arena),
                    );
                }
            }
            parts.push(
                div()
                    .row()
                    .wrap()
                    .items_center()
                    .gap(6.0)
                    .children(sug_nodes)
                    .build(arena),
            );
        }

        let mut root = div().col().gap(6.0);
        if let Some(w) = self.width {
            root = root.w(w);
        } else {
            root = root.w_full();
        }
        root.accessible(eayui_core::Accessible::new(
            eayui_core::AccessRole::Group,
            "Tag input",
        ))
        .children(parts)
        .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_unique_tag_deduplicates_and_enforces_limit() {
        let mut tags = vec!["rust".to_string()];
        assert!(!add_unique_tag(&mut tags, "RUST", 3));
        assert!(!add_unique_tag(&mut tags, "   ", 3));
        assert!(add_unique_tag(&mut tags, "wgpu", 3));
        assert!(add_unique_tag(&mut tags, "wasm", 3));
        assert!(!add_unique_tag(&mut tags, "extra", 3));
        assert_eq!(tags, vec!["rust", "wgpu", "wasm"]);
    }
}
