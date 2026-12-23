use std::borrow::Cow;

use eayui_core::{
    AUTO_ACTION, AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, Rgba, TextCut,
    UiArena, auto_toggle_action, div, text, text_cut, text_medium, text_no_wrap,
};

use crate::{DropdownMenu, Icon, IconKind, MenuItem};

/// Horizontal padding of a segment, on each side.
const SEGMENT_PAD: f32 = 6.0;
/// Size of the `…` icon.
const MORE_ICON: f32 = 13.0;

/// A single navigation segment in a [`Breadcrumb`] trail.
#[derive(Debug, Clone)]
pub struct BreadcrumbItem<'a> {
    /// Segment label.
    pub label: Cow<'a, str>,
    /// Optional click action ID (typically `None` for the current/final segment).
    pub on_click: Option<ActionId>,
}

impl<'a> BreadcrumbItem<'a> {
    /// Creates a non-interactive (current page) [`BreadcrumbItem`].
    #[must_use]
    pub fn current(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
            on_click: None,
        }
    }

    /// Creates a clickable ancestor [`BreadcrumbItem`].
    #[must_use]
    pub fn link(label: impl Into<Cow<'a, str>>, on_click: impl Into<Action>) -> Self {
        let on_click = on_click.into().id();
        Self {
            label: label.into(),
            on_click: Some(on_click),
        }
    }
}

/// Per-instance style overrides for [`Breadcrumb`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BreadcrumbStyle {
    /// Override clickable link text colour.
    pub link_fg: Option<Rgba>,
    /// Override current/last segment text colour.
    pub current_fg: Option<Rgba>,
    /// Override separator glyph colour.
    pub separator_fg: Option<Rgba>,
    /// Override hover background colour for clickable segments.
    pub hover_bg: Option<Rgba>,
    /// Override label font size in logical pixels.
    pub font_size: Option<f32>,
    /// Override horizontal gap between items and separators.
    pub gap: Option<f32>,
}

/// Fully resolved visual properties for [`Breadcrumb`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedBreadcrumbStyle {
    /// Clickable ancestor link text colour.
    pub link_fg: Rgba,
    /// Current/final segment text colour.
    pub current_fg: Rgba,
    /// Separator text colour.
    pub separator_fg: Rgba,
    /// Hover background colour for clickable segments.
    pub hover_bg: Rgba,
    /// Font size in logical pixels.
    pub font_size: f32,
    /// Gap between segments and separators.
    pub gap: f32,
}

/// Pure style-resolution function for [`Breadcrumb`].
#[must_use]
pub fn resolve_breadcrumb_style(
    theme: &EayTheme,
    overrides: BreadcrumbStyle,
) -> ResolvedBreadcrumbStyle {
    let c = &theme.colors;
    ResolvedBreadcrumbStyle {
        link_fg: overrides.link_fg.unwrap_or(c.text_muted),
        current_fg: overrides.current_fg.unwrap_or(c.text),
        separator_fg: overrides.separator_fg.unwrap_or(c.border_strong),
        hover_bg: overrides.hover_bg.unwrap_or(c.hover),
        font_size: overrides.font_size.unwrap_or(theme.type_scale.small),
        gap: overrides.gap.unwrap_or(theme.space.xs),
    }
}

/// Horizontal navigation trail with clickable segments and customizable separator.
#[derive(Debug, Clone)]
pub struct Breadcrumb<'a> {
    items: Vec<BreadcrumbItem<'a>>,
    separator: Cow<'a, str>,
    style: BreadcrumbStyle,
    max_items: Option<usize>,
    one_line: bool,
    cut: TextCut,
}

/// How a one-line trail fits its room.
struct Fit {
    /// Segments after the first one that move into the menu.
    hidden: usize,
    /// Whether the names left must be cut as well.
    cut_names: bool,
    /// Whether the first name stays whole even then.
    whole_first: bool,
}

impl<'a> Breadcrumb<'a> {
    /// Creates a new [`Breadcrumb`] trail from `items`.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = BreadcrumbItem<'a>>) -> Self {
        Self {
            items: items.into_iter().collect(),
            separator: Cow::Borrowed("/"),
            style: BreadcrumbStyle::default(),
            max_items: None,
            one_line: false,
            cut: TextCut::End,
        }
    }

    /// Sets the separator string placed between segments (default `"/"`).
    #[must_use]
    pub fn separator(mut self, separator: impl Into<Cow<'a, str>>) -> Self {
        self.separator = separator.into();
        self
    }

    /// Applies per-instance style overrides.
    #[must_use]
    pub fn style(mut self, style: BreadcrumbStyle) -> Self {
        self.style = style;
        self
    }

    /// Shows at most `max_items` segments: the first and the last ones. The others move into a
    /// menu behind `…`. At least 2.
    #[must_use]
    pub fn max_items(mut self, max_items: usize) -> Self {
        self.max_items = Some(max_items.max(2));
        self
    }

    /// Keeps the trail on one line, e.g. in a [`crate::Navbar`]. Segments that do not fit move
    /// into a menu behind `…`, starting after the first one. When the first and the last alone
    /// are too long, their names are cut, see [`Self::cut`].
    ///
    /// A column or row around it that grows needs `min_w(0.0)`, or it becomes as wide as the
    /// whole trail and nothing is ever hidden. [`crate::AppShell`] does that.
    #[must_use]
    pub fn one_line(mut self) -> Self {
        self.one_line = true;
        self
    }

    /// Where a name is cut that does not fit in a [`Self::one_line`] trail (default
    /// [`TextCut::End`]). `Middle` keeps the extension of a file name.
    #[must_use]
    pub fn cut(mut self, cut: TextCut) -> Self {
        self.cut = cut;
        self
    }

    /// Emits the breadcrumb trail into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_breadcrumb_style(theme, self.style);
        let count = self.items.len();
        let always_hidden = count.saturating_sub(self.max_items.unwrap_or(count));
        let key = self
            .one_line
            .then(|| 0x4243_0000_0000_0000 | crate::auto::key(arena, "breadcrumb"));
        let Fit {
            hidden,
            cut_names,
            whole_first,
        } = match key {
            Some(key) => self.fit(arena, key, &s, always_hidden),
            None => Fit {
                hidden: always_hidden,
                cut_names: false,
                whole_first: true,
            },
        };

        let mut nodes = Vec::with_capacity(count.saturating_mul(2));
        for (idx, item) in self.items.iter().enumerate() {
            if (1..=hidden).contains(&idx) {
                if idx > 1 {
                    continue;
                }
                nodes.push(self.build_more(arena, theme, &s, hidden));
            } else {
                nodes.push(build_segment(
                    arena,
                    theme,
                    &s,
                    item,
                    idx + 1 == count,
                    (cut_names && !(whole_first && idx == 0)).then_some(self.cut),
                ));
            }
            if idx + 1 < count {
                nodes.push(self.build_separator(arena, theme, &s));
            }
        }

        let label = Accessible::new(AccessRole::Navigation, "Breadcrumb");
        let row = div().row().items_center().gap(s.gap).children(nodes);
        let Some(key) = key else {
            return row.wrap().accessible(label).build(arena);
        };
        // Out of the flow, so the room for the trail never depends on what it shows.
        let row = row.absolute().inset_all(0.0).build(arena);
        // Built last, so a search for a name finds the visible one first.
        let ruler = self.build_ruler(arena, theme, &s, key);
        div()
            .col()
            .min_w(0.0)
            .track_bounds(key)
            .accessible(label)
            .children([ruler, row])
            .build(arena)
    }

    /// Hides as few segments as possible so the rest fits the width of the last layout.
    fn fit(
        &self,
        arena: &mut UiArena,
        key: u64,
        s: &ResolvedBreadcrumbStyle,
        always_hidden: usize,
    ) -> Fit {
        let count = self.items.len();
        let most = count.saturating_sub(2);
        let mut width_of = |part: usize| arena.watched_width(part_key(key, part));
        let room = width_of(0);
        let separator = width_of(1).unwrap_or(0.0);
        let widths: Vec<_> = (0..count).map(|i| width_of(i + 2)).collect();
        let Some(room) = room else {
            // Nothing is measured on the first frame, so take the smallest form.
            return Fit {
                hidden: most,
                cut_names: true,
                whole_first: false,
            };
        };
        let step = separator + s.gap * 2.0;
        let needed = |hidden: usize| -> f32 {
            let shown = (0..count).filter(|i| !(1..=hidden).contains(i));
            let names: f32 = shown.map(|i| widths[i].unwrap_or(0.0) + step).sum();
            let more = MORE_ICON + SEGMENT_PAD * 2.0 + step;
            names - step + if hidden > 0 { more } else { 0.0 }
        };
        if let Some(hidden) = (always_hidden..=most).find(|&h| needed(h) <= room + 0.5) {
            return Fit {
                hidden,
                cut_names: false,
                whole_first: true,
            };
        }
        // `…` can be wider than the names it stands for, which is no reason to hide them.
        let hidden = if needed(most) < needed(always_hidden) {
            most
        } else {
            always_hidden
        };
        let shown = (0..count).filter(|i| !(1..=hidden).contains(i));
        let names: f32 = shown.map(|i| widths[i].unwrap_or(0.0)).sum();
        let room_for_names = room - (needed(hidden) - names);
        let first = widths.first().copied().flatten().unwrap_or(0.0);
        Fit {
            hidden,
            cut_names: true,
            whole_first: count > 1 && first <= room_for_names * 0.5,
        }
    }

    /// An invisible row with every segment at its full width. It gives the trail its natural
    /// size and measures the segments that are hidden.
    fn build_ruler(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        s: &ResolvedBreadcrumbStyle,
        key: u64,
    ) -> NodeId {
        let count = self.items.len();
        let clear = s.link_fg.with_alpha(0.0);
        let mut nodes = Vec::with_capacity(count.saturating_mul(2));
        for (idx, item) in self.items.iter().enumerate() {
            let label = build_label(arena, item, clear, s.font_size, idx + 1 == count);
            let label = text_no_wrap(arena, label);
            nodes.push(
                div()
                    .shrink_0()
                    .px(SEGMENT_PAD)
                    .py(3.0)
                    .track_bounds(part_key(key, idx + 2))
                    .child(label)
                    .build(arena),
            );
            if idx + 1 < count {
                let separator = self.build_separator(arena, theme, s);
                let mut holder = div().shrink_0().child(separator);
                if idx == 0 {
                    holder = holder.track_bounds(part_key(key, 1));
                }
                nodes.push(holder.build(arena));
            }
        }
        div()
            .row()
            .items_center()
            .clip()
            .opacity(0.0)
            .gap(s.gap)
            .children(nodes)
            .build(arena)
    }

    /// The `…` button with the menu of the `hidden` segments after the first one.
    fn build_more(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        s: &ResolvedBreadcrumbStyle,
        hidden: usize,
    ) -> NodeId {
        // The names are part of the key, so the menu is closed again on another page.
        let names: Vec<&str> = self.items.iter().map(|i| i.label.as_ref()).collect();
        let key = crate::auto::key(arena, ("breadcrumb-more", names));
        let open = arena.auto_bool(key, false);
        let toggle = Action::from_id(auto_toggle_action(key));
        let icon = Icon::new(IconKind::MoreHorizontal)
            .size(MORE_ICON)
            .color(s.link_fg)
            .build(arena, theme);
        let trigger = div()
            .row()
            .items_center()
            .shrink_0()
            .px(SEGMENT_PAD)
            .py(3.0)
            .hover_bg(s.hover_bg)
            .rounded(theme.radius.sm)
            .on_click(toggle)
            .accessible(Accessible::new(AccessRole::Button, "Show hidden items"))
            .child(icon)
            .build(arena);
        if open {
            // The app's action may leave the trail as it is, or lead back to it later.
            for action in self.items[1..=hidden].iter().filter_map(|i| i.on_click) {
                arena.close_on_action(key, action);
            }
        }
        let entries = self.items[1..=hidden].iter().map(|item| {
            let action = Action::from_id(item.on_click.unwrap_or(AUTO_ACTION));
            MenuItem::new(item.label.clone(), action).disabled(item.on_click.is_none())
        });
        let menu = DropdownMenu::with_trigger(trigger, "Hidden items", entries)
            .open(open)
            .on_toggle(toggle)
            .on_dismiss(toggle)
            .build(arena, theme);
        div().shrink_0().child(menu).build(arena)
    }

    fn build_separator(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        s: &ResolvedBreadcrumbStyle,
    ) -> NodeId {
        if self.separator.as_ref() == "/" {
            Icon::new(IconKind::ChevronRight)
                .size(11.0)
                .color(s.separator_fg)
                .build(arena, theme)
        } else {
            let label = text(arena, self.separator.as_ref(), s.separator_fg, s.font_size);
            text_no_wrap(arena, label)
        }
    }
}

/// Key of a measured part of the trail: 0 is the trail itself, 1 a separator, then the segments.
fn part_key(key: u64, part: usize) -> u64 {
    key ^ ((part as u64) << 32)
}

fn build_label(
    arena: &mut UiArena,
    item: &BreadcrumbItem<'_>,
    color: Rgba,
    font_size: f32,
    is_last: bool,
) -> NodeId {
    if is_last {
        text_medium(arena, item.label.as_ref(), color, font_size)
    } else {
        text(arena, item.label.as_ref(), color, font_size)
    }
}

fn build_segment(
    arena: &mut UiArena,
    theme: &EayTheme,
    s: &ResolvedBreadcrumbStyle,
    item: &BreadcrumbItem<'_>,
    is_last: bool,
    cut: Option<TextCut>,
) -> NodeId {
    let color = if is_last { s.current_fg } else { s.link_fg };
    let label = build_label(arena, item, color, s.font_size, is_last);
    let label = if let Some(cut) = cut {
        text_cut(arena, label, cut)
    } else {
        text_no_wrap(arena, label)
    };
    let mut segment = div()
        .row()
        .items_center()
        .px(SEGMENT_PAD)
        .py(3.0)
        .accessible(Accessible::new(AccessRole::Link, item.label.as_ref()).current(is_last))
        .child(label);
    segment = if cut.is_some() {
        segment.min_w(0.0)
    } else {
        segment.shrink_0()
    };
    if let Some(action) = item.on_click {
        segment = segment
            .hover_bg(s.hover_bg)
            .rounded(theme.radius.sm)
            .on_click(Action::from_id(action));
    }
    segment.build(arena)
}
