//! Structured faceted [`FilterBar`] with active filter pills, presets, and result counts.

use std::borrow::Cow;

use eayui_core::{
    Action, ActionId, CursorStyle, EayTheme, NodeId, Rgba, UiArena, div, text, text_medium,
    text_semibold,
};
use eayui_icons::{Icon, IconKind};

/// Active or toggleable structured filter pill inside [`FilterBar`].
#[derive(Debug, Clone)]
pub struct FilterChip<'a> {
    /// Facet / column name (e.g. `"status"`, `"region"`).
    pub field: Cow<'a, str>,
    /// Comparison operator (e.g. `"is"`, `"!="`, `">="`).
    pub operator: Cow<'a, str>,
    /// Facet value (e.g. `"active"`, `"us-east"`).
    pub value: Cow<'a, str>,
    /// Whether the filter is currently enabled.
    pub active: bool,
}

impl<'a> FilterChip<'a> {
    /// Creates an active structured filter chip (`field operator value`).
    #[must_use]
    pub fn new(
        field: impl Into<Cow<'a, str>>,
        operator: impl Into<Cow<'a, str>>,
        value: impl Into<Cow<'a, str>>,
    ) -> Self {
        Self {
            field: field.into(),
            operator: operator.into(),
            value: value.into(),
            active: true,
        }
    }

    /// Sets whether this filter is enabled.
    #[must_use]
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}

/// Quick saved-view filter preset pill shown below the active filter bar.
#[derive(Debug, Clone)]
pub struct FilterPreset<'a> {
    /// Preset label (e.g. `"Production Errors"`).
    pub label: Cow<'a, str>,
    /// Whether this preset is currently selected.
    pub active: bool,
}

impl<'a> FilterPreset<'a> {
    /// Creates a new filter preset.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, active: bool) -> Self {
        Self {
            label: label.into(),
            active,
        }
    }
}

/// Optional style overrides for [`FilterBar`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FilterBarStyle {
    /// Override outer container background.
    pub bg: Option<Rgba>,
    /// Override active chip background tint.
    pub chip_bg: Option<Rgba>,
    /// Override border colour.
    pub border: Option<Rgba>,
    /// Override corner radius.
    pub radius: Option<f32>,
}

/// Resolved colours and geometry for [`FilterBar`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedFilterBarStyle {
    /// Container background.
    pub bg: Rgba,
    /// Active chip fill.
    pub chip_bg: Rgba,
    /// Inactive chip fill.
    pub inactive_chip_bg: Rgba,
    /// Container & pill hairline border.
    pub border: Rgba,
    /// Active accent colour.
    pub accent: Rgba,
    /// Primary text colour.
    pub text: Rgba,
    /// Secondary muted text colour.
    pub text_muted: Rgba,
    /// Subtle operator text colour.
    pub text_subtle: Rgba,
    /// Corner radius.
    pub radius: f32,
}

/// Pure style resolution for [`FilterBar`] using [`EayTheme`] tokens.
#[must_use]
pub fn resolve_filter_bar_style(
    theme: &EayTheme,
    overrides: FilterBarStyle,
) -> ResolvedFilterBarStyle {
    ResolvedFilterBarStyle {
        bg: overrides.bg.unwrap_or(theme.colors.surface),
        chip_bg: overrides
            .chip_bg
            .unwrap_or(theme.colors.accent.with_alpha(0.14)),
        inactive_chip_bg: theme.colors.elevated,
        border: overrides.border.unwrap_or(theme.colors.border),
        accent: theme.colors.accent,
        text: theme.colors.text,
        text_muted: theme.colors.text_muted,
        text_subtle: theme.colors.text_muted.with_alpha(0.72),
        radius: overrides.radius.unwrap_or(theme.radius.md),
    }
}

/// Composable faceted query bar with structured filter pills, quick presets, and clear-all controls.
pub struct FilterBar<'a> {
    chips: &'a [FilterChip<'a>],
    presets: &'a [FilterPreset<'a>],
    result_count: Option<usize>,
    show_add_button: bool,
    add_label: Cow<'a, str>,
    width: Option<f32>,
    on_toggle_base: Option<ActionId>,
    on_remove_base: Option<ActionId>,
    on_preset_base: Option<ActionId>,
    on_add: Option<ActionId>,
    on_clear_all: Option<ActionId>,
    style: FilterBarStyle,
}

impl<'a> FilterBar<'a> {
    /// Creates a [`FilterBar`] showing `chips`.
    #[must_use]
    pub fn new(chips: &'a [FilterChip<'a>]) -> Self {
        Self {
            chips,
            presets: &[],
            result_count: None,
            show_add_button: true,
            add_label: Cow::Borrowed("Add filter"),
            width: None,
            on_toggle_base: None,
            on_remove_base: None,
            on_preset_base: None,
            on_add: None,
            on_clear_all: None,
            style: FilterBarStyle::default(),
        }
    }

    /// Attaches quick saved-view preset pills rendered below the main bar.
    #[must_use]
    pub fn presets(mut self, presets: &'a [FilterPreset<'a>]) -> Self {
        self.presets = presets;
        self
    }

    /// Displays a live result count readout on the trailing edge.
    #[must_use]
    pub fn result_count(mut self, count: usize) -> Self {
        self.result_count = Some(count);
        self
    }

    /// Controls visibility of the `+ Add filter` button.
    #[must_use]
    pub fn show_add_button(mut self, show: bool) -> Self {
        self.show_add_button = show;
        self
    }

    /// Overrides the label on the add-filter trigger.
    #[must_use]
    pub fn add_label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.add_label = label.into();
        self
    }

    /// Constrains the bar to a fixed logical width.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(260.0));
        self
    }

    /// Dispatches `base + idx` when chip `idx` is clicked to toggle active state.
    #[must_use]
    pub fn on_toggle<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_toggle_base = Some(eayui_core::indexed(make));
        self
    }

    /// Dispatches `base + idx` when the dismiss `×` button on chip `idx` is clicked.
    #[must_use]
    pub fn on_remove<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_remove_base = Some(eayui_core::indexed(make));
        self
    }

    /// Dispatches `base + idx` when preset `idx` is clicked.
    #[must_use]
    pub fn on_preset<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_preset_base = Some(eayui_core::indexed(make));
        self
    }

    /// Action dispatched by the `+ Add filter` button.
    #[must_use]
    pub fn on_add(mut self, action: impl Into<Action>) -> Self {
        self.on_add = Some(action.into().id());
        self
    }

    /// Action dispatched by the `Clear all` button.
    #[must_use]
    pub fn on_clear_all(mut self, action: impl Into<Action>) -> Self {
        self.on_clear_all = Some(action.into().id());
        self
    }

    /// Applies style overrides.
    #[must_use]
    pub fn style(mut self, style: FilterBarStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the filter bar into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_filter_bar_style(theme, self.style);
        let mut left_items = vec![
            Icon::new(IconKind::ArrowDownWideNarrow)
                .size(14.0)
                .color(s.text_muted)
                .build(arena, theme),
        ];

        for (idx, chip) in self.chips.iter().enumerate() {
            left_items.push(self.build_chip(arena, theme, &s, idx, chip));
        }

        if self.chips.is_empty() {
            left_items.push(text(
                arena,
                "No active filters — showing all records",
                s.text_muted,
                theme.type_scale.caption,
            ));
        }

        if self.show_add_button {
            let plus = Icon::new(IconKind::Plus)
                .size(12.0)
                .color(s.text_muted)
                .build(arena, theme);
            let mut add = div()
                .row()
                .items_center()
                .gap(4.0)
                .px(theme.space.xs + 2.0)
                .py(4.0)
                .rounded(theme.radius.sm)
                .bg(s.inactive_chip_bg)
                .border(1.0, s.border)
                .hover_bg(s.chip_bg)
                .cursor(CursorStyle::Pointer)
                .children([
                    plus,
                    text_medium(
                        arena,
                        self.add_label.as_ref(),
                        s.text,
                        theme.type_scale.caption,
                    ),
                ]);
            if let Some(act) = self.on_add {
                add = add.on_click(Action::from_id(act));
            }
            add = add.accessible(eayui_core::Accessible::new(
                eayui_core::AccessRole::Button,
                self.add_label.as_ref(),
            ));
            left_items.push(add.build(arena));
        }

        let left_wrap = div()
            .row()
            .grow(1.0)
            .wrap()
            .items_center()
            .gap(theme.space.xs)
            .children(left_items)
            .build(arena);

        let mut right_items = Vec::new();
        if let Some(count) = self.result_count {
            let label = if count == 1 {
                "1 match".to_string()
            } else {
                format!("{count} matches")
            };
            right_items.push(text_medium(
                arena,
                label,
                s.text_muted,
                theme.type_scale.caption,
            ));
        }
        if !self.chips.is_empty() {
            let mut clear = div()
                .row()
                .px(theme.space.xs)
                .py(3.0)
                .rounded(theme.radius.sm)
                .hover_bg(s.inactive_chip_bg)
                .cursor(CursorStyle::Pointer)
                .child(text_medium(
                    arena,
                    "Clear all",
                    s.text_muted,
                    theme.type_scale.caption,
                ));
            if let Some(act) = self.on_clear_all {
                clear = clear.on_click(Action::from_id(act));
            }
            clear = clear.accessible(eayui_core::Accessible::new(
                eayui_core::AccessRole::Button,
                "Clear all",
            ));
            right_items.push(clear.build(arena));
        }

        let mut top_children = vec![left_wrap];
        if !right_items.is_empty() {
            top_children.push(
                div()
                    .row()
                    .items_center()
                    .gap(theme.space.xs)
                    .children(right_items)
                    .build(arena),
            );
        }

        let bar = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(theme.space.sm)
            .px(theme.space.sm)
            .py(theme.space.xs + 2.0)
            .bg(s.bg)
            .border(1.0, s.border)
            .rounded(s.radius)
            .children(top_children)
            .build(arena);

        let mut stack = vec![bar];
        if !self.presets.is_empty() {
            let mut preset_nodes = vec![text(
                arena,
                "Presets:",
                s.text_subtle,
                theme.type_scale.caption,
            )];
            for (idx, preset) in self.presets.iter().enumerate() {
                let mut pill = div()
                    .row()
                    .px(theme.space.xs + 2.0)
                    .py(3.0)
                    .rounded(theme.radius.full)
                    .bg(if preset.active {
                        s.chip_bg
                    } else {
                        s.inactive_chip_bg
                    })
                    .border(
                        1.0,
                        if preset.active {
                            s.accent.with_alpha(0.5)
                        } else {
                            s.border
                        },
                    )
                    .hover_bg(s.chip_bg)
                    .cursor(CursorStyle::Pointer)
                    .child(text_medium(
                        arena,
                        preset.label.as_ref(),
                        if preset.active {
                            s.accent
                        } else {
                            s.text_muted
                        },
                        theme.type_scale.caption,
                    ));
                if let Some(base) = self.on_preset_base {
                    pill = pill.on_click(Action::from_id(base + idx as ActionId));
                }
                pill = pill.accessible(
                    eayui_core::Accessible::new(
                        eayui_core::AccessRole::Button,
                        preset.label.as_ref(),
                    )
                    .selected(preset.active),
                );
                preset_nodes.push(pill.build(arena));
            }
            stack.push(
                div()
                    .row()
                    .w_full()
                    .wrap()
                    .items_center()
                    .gap(theme.space.xs)
                    .children(preset_nodes)
                    .build(arena),
            );
        }

        let mut root = div().col().gap(theme.space.xs).children(stack);
        if let Some(w) = self.width {
            root = root.w(w);
        } else {
            root = root.w_full();
        }
        root.accessible(eayui_core::Accessible::new(
            eayui_core::AccessRole::Group,
            "Filter bar",
        ))
        .build(arena)
    }

    fn build_chip(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        s: &ResolvedFilterBarStyle,
        idx: usize,
        chip: &FilterChip<'a>,
    ) -> NodeId {
        let mut body = div()
            .row()
            .items_center()
            .gap(4.0)
            .cursor(CursorStyle::Pointer)
            .children([
                text(
                    arena,
                    chip.field.as_ref(),
                    s.text_muted,
                    theme.type_scale.caption,
                ),
                text(
                    arena,
                    chip.operator.as_ref(),
                    s.text_subtle,
                    theme.type_scale.caption,
                ),
                text_semibold(
                    arena,
                    chip.value.as_ref(),
                    if chip.active { s.text } else { s.text_muted },
                    theme.type_scale.caption,
                ),
            ]);
        let chip_desc = format!("{} {} {}", chip.field, chip.operator, chip.value);
        if let Some(base) = self.on_toggle_base {
            body = body.on_click(Action::from_id(base + idx as ActionId));
        }
        body = body.accessible(
            eayui_core::Accessible::new(eayui_core::AccessRole::Button, chip_desc.clone())
                .selected(chip.active),
        );

        let mut kids = vec![body.build(arena)];
        if let Some(base) = self.on_remove_base {
            kids.push(
                div()
                    .row()
                    .items_center()
                    .justify_center()
                    .px(3.0)
                    .rounded(theme.radius.sm)
                    .hover_bg(s.bg)
                    .cursor(CursorStyle::Pointer)
                    .on_click(Action::from_id(base + idx as ActionId))
                    .accessible(eayui_core::Accessible::new(
                        eayui_core::AccessRole::Button,
                        format!("Remove filter {chip_desc}"),
                    ))
                    .child(text_medium(
                        arena,
                        "×",
                        s.text_muted,
                        theme.type_scale.caption,
                    ))
                    .build(arena),
            );
        }

        let mut pill = div()
            .row()
            .items_center()
            .gap(4.0)
            .px(theme.space.xs + 2.0)
            .py(4.0)
            .rounded(theme.radius.sm)
            .bg(if chip.active {
                s.chip_bg
            } else {
                s.inactive_chip_bg
            })
            .border(
                1.0,
                if chip.active {
                    s.accent.with_alpha(0.45)
                } else {
                    s.border
                },
            )
            .children(kids);
        if !chip.active {
            pill = pill.opacity(0.6);
        }
        pill.build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_filter_bar_style_uses_theme_tokens() {
        let theme = EayTheme::dark();
        let s = resolve_filter_bar_style(&theme, FilterBarStyle::default());
        assert_eq!(s.bg, theme.colors.surface);
        assert_eq!(s.accent, theme.colors.accent);
    }

    #[test]
    fn filter_bar_builds_with_chips_and_presets() {
        let theme = EayTheme::dark();
        let mut arena = UiArena::default();
        let chips = [FilterChip::new("status", "is", "healthy")];
        let presets = [FilterPreset::new("Prod Only", true)];
        let root = FilterBar::new(&chips)
            .presets(&presets)
            .result_count(42)
            .on_toggle(TestPick)
            .on_remove(TestPick)
            .on_preset(TestPick)
            .build(&mut arena, &theme);
        assert_eq!(arena.nodes[root].children.len(), 2);
    }
}

#[cfg(test)]
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct TestPick(usize);
#[cfg(test)]
impl eayui_core::Message for TestPick {}
