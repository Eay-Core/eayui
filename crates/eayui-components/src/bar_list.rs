//! Ranked rows with a bar for their share of a total (#288).

use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, EayTheme, FocusNav, Locale, Message, NodeId, Outline, Rgba,
    ScrollId, TextCut, UiArena, div, text, text_cut, text_medium, text_no_wrap,
};

use crate::{Icon, IconKind, VirtualList};

/// Width of the bar in its own column. It gives way before the label does.
const BAR_W: f32 = 90.0;
/// Smallest width of the label.
const LABEL_W: f32 = 40.0;
/// Thickness of the bar in its own column.
const BAR_H: f32 = 6.0;
/// Room under each row.
const ROW_GAP: f32 = 4.0;
/// Smallest width of the value, so short values line up between rows.
const VALUE_W: f32 = 64.0;
/// Smallest width of the percentage.
const PERCENT_W: f32 = 44.0;

/// One row of a [`BarList`].
#[derive(Debug, Clone, PartialEq)]
pub struct BarListItem<'a> {
    /// Name of the row. Ends in `…` when it does not fit.
    pub label: Cow<'a, str>,
    /// Size of the row, compared with the other rows. Negative and non-finite sizes count as 0.
    pub amount: f64,
    /// Icon before the label.
    pub icon: Option<IconKind>,
    /// Second line below the label.
    pub detail: Option<Cow<'a, str>>,
    /// Text shown for the amount, e.g. `104 MB`. Without it the row shows no value.
    pub value: Option<Cow<'a, str>>,
}

impl<'a> BarListItem<'a> {
    /// Creates a row with a `label` and its `amount`.
    #[must_use]
    pub fn new(label: impl Into<Cow<'a, str>>, amount: f64) -> Self {
        Self {
            label: label.into(),
            amount,
            icon: None,
            detail: None,
            value: None,
        }
    }

    /// Shows `icon` before the label.
    #[must_use]
    pub fn icon(mut self, icon: IconKind) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Adds a second line below the label.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<Cow<'a, str>>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Shows the amount as `value`, e.g. from [`Locale::format_bytes`].
    #[must_use]
    pub fn value(mut self, value: impl Into<Cow<'a, str>>) -> Self {
        self.value = Some(value.into());
        self
    }

    fn size(&self) -> f64 {
        if self.amount.is_finite() {
            self.amount.max(0.0)
        } else {
            0.0
        }
    }
}

/// Where a [`BarList`] draws its bars.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BarPlacement {
    /// In a column of its own, next to the value.
    #[default]
    Column,
    /// Behind the whole row.
    Behind,
}

/// Per-instance style overrides for [`BarList`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BarListStyle {
    /// Override the bar colour.
    pub bar: Option<Rgba>,
    /// Override the colour behind a bar in its own column.
    pub track: Option<Rgba>,
    /// Override the row height. The default has room for the second line when the first row has one.
    pub row_height: Option<f32>,
}

/// Fully resolved visual properties for [`BarList`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedBarListStyle {
    /// Bar colour.
    pub bar: Rgba,
    /// Colour behind a bar in its own column.
    pub track: Rgba,
    /// Row height in logical pixels.
    pub row_height: f32,
}

/// Pure style-resolution function for [`BarList`].
#[must_use]
pub fn resolve_bar_list_style(
    theme: &EayTheme,
    placement: BarPlacement,
    two_lines: bool,
    overrides: BarListStyle,
) -> ResolvedBarListStyle {
    let c = &theme.colors;
    let bar = match placement {
        BarPlacement::Column => c.accent,
        BarPlacement::Behind => c.accent.with_alpha(0.16),
    };
    ResolvedBarListStyle {
        bar: overrides.bar.unwrap_or(bar),
        track: overrides.track.unwrap_or(c.hover),
        row_height: overrides
            .row_height
            .unwrap_or(if two_lines { 48.0 } else { 36.0 })
            .max(20.0),
    }
}

/// The rows of a [`BarList`]: given at once, or made when they are visible.
enum Rows<'a> {
    Items(Vec<BarListItem<'a>>),
    Lazy(usize, Box<dyn Fn(usize) -> BarListItem<'a> + 'a>),
}

type OnSelect = Box<dyn Fn(u64, usize) -> Action>;

/// Ranked rows, each with a bar for its share: largest folders, top pages, spending by category.
///
/// Rows show in the order they are given. A bar is as long as its row's part of the largest row,
/// or of [`Self::total`].
#[must_use]
pub struct BarList<'a> {
    rows: Rows<'a>,
    largest: f64,
    total: Option<f64>,
    percent: bool,
    placement: BarPlacement,
    scroll: Option<(f32, ScrollId)>,
    on_select: Option<OnSelect>,
    style: BarListStyle,
}

impl<'a> BarList<'a> {
    /// Creates a list from `items`.
    pub fn new(items: impl IntoIterator<Item = BarListItem<'a>>) -> Self {
        let items: Vec<_> = items.into_iter().collect();
        let largest = items.iter().map(BarListItem::size).fold(0.0, f64::max);
        Self::from_rows(Rows::Items(items), largest)
    }

    /// Creates a list of `count` rows that calls `row` only for the visible ones. `largest` is
    /// the largest amount in it. Use it with [`Self::max_height`] for very long lists.
    pub fn lazy(count: usize, largest: f64, row: impl Fn(usize) -> BarListItem<'a> + 'a) -> Self {
        Self::from_rows(Rows::Lazy(count, Box::new(row)), largest)
    }

    fn from_rows(rows: Rows<'a>, largest: f64) -> Self {
        Self {
            rows,
            largest,
            total: None,
            percent: false,
            placement: BarPlacement::default(),
            scroll: None,
            on_select: None,
            style: BarListStyle::default(),
        }
    }

    /// Compares every row with `total` instead of the largest row, e.g. the size of a disk.
    pub fn total(mut self, total: f64) -> Self {
        self.total = Some(total);
        self
    }

    /// Shows each row's percentage of [`Self::total`], or of the sum of all rows without one. A
    /// [`Self::lazy`] list does not know its sum, so it needs a total for this.
    pub fn percent(mut self, percent: bool) -> Self {
        self.percent = percent;
        self
    }

    /// Chooses where the bars are drawn.
    pub fn placement(mut self, placement: BarPlacement) -> Self {
        self.placement = placement;
        self
    }

    /// Scrolls when the rows are taller than `height`, and builds only the visible ones.
    pub fn max_height(mut self, height: f32, scroll_id: ScrollId) -> Self {
        self.scroll = Some((height, scroll_id));
        self
    }

    /// Makes rows clickable. Sends `make(index)`. Tab goes to one row, the arrow keys move to the
    /// others and Enter selects.
    pub fn on_select<M: Message>(mut self, make: impl Fn(usize) -> M + 'static) -> Self {
        self.on_select = Some(Box::new(move |list, index| {
            // Another control may send the same message.
            Action::scoped((list, index), make(index))
        }));
        self
    }

    /// Applies per-instance style overrides.
    pub fn style(mut self, style: BarListStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the list into `arena`.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let (count, percent_of) = match &self.rows {
            Rows::Items(items) => {
                let sum = items.iter().map(BarListItem::size).sum();
                (items.len(), Some(self.total.unwrap_or(sum)))
            }
            Rows::Lazy(count, _) => (*count, self.total),
        };
        let row_at = |index: usize| match &self.rows {
            Rows::Items(items) => Cow::Borrowed(&items[index]),
            Rows::Lazy(_, make) => Cow::Owned(make(index)),
        };
        let key = crate::auto::key(arena, "bar-list");
        let two_lines = count > 0 && row_at(0).detail.is_some();
        let look = RowLook {
            key,
            style: resolve_bar_list_style(theme, self.placement, two_lines, self.style),
            placement: self.placement,
            bar_of: self.total.unwrap_or(self.largest),
            percent_of: percent_of.filter(|_| self.percent),
            on_select: self.on_select,
        };
        let mut built = Vec::new();
        let mut first_visible = 0;
        let list = if let Some((height, scroll_id)) = self.scroll {
            let stride = look.style.row_height + ROW_GAP;
            let above = arena.scroll_offset(scroll_id) - theme.space.sm;
            first_visible = (above / stride).ceil().max(0.0) as usize;
            VirtualList::new(
                count,
                look.style.row_height,
                height,
                scroll_id,
                |arena, theme, index| {
                    let row = look.build(arena, theme, &row_at(index), index);
                    built.push((index, row));
                    row
                },
            )
            .row_gap(ROW_GAP)
            .shrink_to_fit()
            .build(arena, theme)
        } else {
            built = (0..count)
                .map(|index| (index, look.build(arena, theme, &row_at(index), index)))
                .collect();
            let rows = built.iter().map(|(_, row)| *row);
            div()
                .col()
                .w_full()
                .gap(ROW_GAP)
                .children(rows)
                .build(arena)
        };
        if look.on_select.is_some() {
            arena.nodes[list].style.focus_nav = Some(FocusNav::Vertical);
            // Tab stops at one row, not at all of them: the last used one, or the first in view.
            let mut last = arena.auto_int(key, -1, -1, i64::MAX);
            if let Some(focused) = arena.focused_action()
                && let Some((index, _)) = built
                    .iter()
                    .find(|(_, row)| arena.nodes[*row].on_click == Some(focused))
            {
                last = *index as i64;
                arena.set_auto_int(key, last);
            }
            let stop = built
                .iter()
                .find(|(index, _)| *index as i64 == last)
                .or_else(|| built.iter().find(|(index, _)| *index >= first_visible))
                .or(built.first())
                .map(|(_, row)| *row);
            for (_, row) in built {
                arena.nodes[row].style.tab_stop = Some(row) == stop;
            }
        }
        arena.set_accessible(list, Accessible::new(AccessRole::List, ""));
        list
    }
}

/// What every row of one list has in common.
struct RowLook {
    key: u64,
    style: ResolvedBarListStyle,
    placement: BarPlacement,
    bar_of: f64,
    percent_of: Option<f64>,
    on_select: Option<OnSelect>,
}

impl RowLook {
    fn build(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        item: &BarListItem<'_>,
        index: usize,
    ) -> NodeId {
        let c = &theme.colors;
        let part = share(item.size(), self.bar_of);
        let mut children = Vec::with_capacity(7);
        if self.placement == BarPlacement::Behind {
            children.push(self.build_bar(arena, part, theme.radius.sm, true));
        }
        if let Some(icon) = item.icon {
            let icon = Icon::new(icon).size(16.0).color(c.text_secondary);
            children.push(icon.build(arena, theme));
        }
        let label = text_medium(arena, item.label.as_ref(), c.text, theme.type_scale.small);
        let mut lines = vec![text_cut(arena, label, TextCut::End)];
        if let Some(detail) = &item.detail {
            let detail = text(
                arena,
                detail.as_ref(),
                c.text_muted,
                theme.type_scale.caption,
            );
            lines.push(text_cut(arena, detail, TextCut::End));
        }
        let lines = div()
            .col()
            .grow(1.0)
            .basis(0.0)
            .min_w(LABEL_W)
            .children(lines);
        children.push(lines.build(arena));
        if self.placement == BarPlacement::Column {
            children.push(self.build_bar(arena, part, BAR_H / 2.0, false));
        }
        let percent = self
            .percent_of
            .map(|of| percent_label(&arena.locale, share(item.size(), of)));
        let numbers = [
            (item.value.as_deref(), c.text, VALUE_W),
            (percent.as_deref(), c.text_muted, PERCENT_W),
        ];
        for (label, color, min_w) in numbers {
            let Some(label) = label else { continue };
            let label = text(arena, label, color, theme.type_scale.small);
            let label = text_no_wrap(arena, label);
            let cell = div().row().shrink_0().min_w(min_w).justify_end();
            children.push(cell.child(label).build(arena));
        }

        // All in the name, because Linux screen readers do not get a list item's value.
        let name: Vec<&str> = [Some(item.label.as_ref()), item.value.as_deref()]
            .into_iter()
            .chain([percent.as_deref()])
            .flatten()
            .collect();
        let mut info = Accessible::new(AccessRole::ListItem, name.join(", "));
        if let Some(detail) = &item.detail {
            info = info.description(detail.as_ref());
        }
        let mut row = div()
            .row()
            .w_full()
            .h(self.style.row_height)
            .items_center()
            .gap(theme.space.sm)
            .px(theme.space.sm)
            .rounded(theme.radius.sm);
        if let Some(make) = &self.on_select {
            let action = make(self.key, index);
            let chevron = Icon::new(IconKind::ChevronRight)
                .size(12.0)
                .color(c.text_muted);
            children.push(chevron.build(arena, theme));
            if arena.is_keyboard_focus_visible() && arena.focused_action() == Some(action.id()) {
                // Inside the row: the usual ring around it is clipped in a scrolling list.
                row = row.outline(Outline::new(1.5, -1.5, c.focus_ring));
            }
            row = row.hover_bg(c.hover).on_click(action);
        }
        row.accessible(info).children(children).build(arena)
    }

    /// A bar filled for `part` of its width: behind the row, or in a column.
    fn build_bar(&self, arena: &mut UiArena, part: f32, radius: f32, behind: bool) -> NodeId {
        // Two flex parts, so the bar follows the width of the row.
        let fill = div()
            .h_full()
            .grow(part)
            .basis(0.0)
            .rounded(radius)
            .bg(self.style.bar);
        let rest = div().h_full().grow(1.0 - part).basis(0.0);
        let bar = div().row().children([fill.build(arena), rest.build(arena)]);
        if behind {
            bar.absolute().inset_all(0.0).build(arena)
        } else {
            let bar = bar.min_w(0.0).w(BAR_W).h(BAR_H).rounded(radius);
            bar.bg(self.style.track).build(arena)
        }
    }
}

/// `amount` as a part of `of`, from 0 to 1.
fn share(amount: f64, of: f64) -> f32 {
    if of > 0.0 {
        (amount / of).clamp(0.0, 1.0) as f32
    } else {
        0.0
    }
}

/// `7.3%`, or `42%` from 10 on. A part too small to show reads `<0.1%`.
fn percent_label(locale: &Locale, part: f32) -> String {
    let percent = f64::from(part) * 100.0;
    if percent > 0.0 && percent < 0.05 {
        return format!("<{}%", locale.format_number(0.1, 1));
    }
    let decimals = usize::from(percent > 0.0 && percent < 9.95);
    format!("{}%", locale.format_number(percent, decimals))
}

#[cfg(test)]
#[path = "bar_list_tests.rs"]
mod tests;
