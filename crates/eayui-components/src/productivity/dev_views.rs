//! [`LogViewer`], [`DiffViewer`], and [`NotificationCenter`].

use std::borrow::Cow;

use eayui_core::{
    AccessRole, Accessible, Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text,
    text_medium, text_mono,
};

use crate::BORDER_W;

/// Severity of a [`LogLine`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    /// Diagnostic detail.
    Debug,
    /// Normal progress.
    Info,
    /// Recoverable problem.
    Warn,
    /// Failure.
    Error,
}

/// One console row.
#[derive(Debug, Clone)]
pub struct LogLine<'a> {
    /// Severity.
    pub level: LogLevel,
    /// Message text.
    pub text: Cow<'a, str>,
}

impl<'a> LogLine<'a> {
    /// Creates a log row.
    #[must_use]
    pub fn new(level: LogLevel, text: impl Into<Cow<'a, str>>) -> Self {
        Self {
            level,
            text: text.into(),
        }
    }
}

/// Style overrides for [`LogViewer`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LogViewerStyle {
    /// Override console background.
    pub bg: Option<Rgba>,
}

/// Resolved [`LogViewer`] colours.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedLogViewerStyle {
    /// Console background.
    pub bg: Rgba,
}

/// Resolves [`LogViewer`] colours.
#[must_use]
pub fn resolve_log_viewer_style(
    theme: &EayTheme,
    overrides: LogViewerStyle,
) -> ResolvedLogViewerStyle {
    ResolvedLogViewerStyle {
        bg: overrides.bg.unwrap_or(theme.colors.canvas),
    }
}

/// Monospace log list with level filter and substring search. Shows the tail (last 80 matches).
#[derive(Debug, Clone)]
pub struct LogViewer<'a> {
    lines: Vec<LogLine<'a>>,
    filter: Option<LogLevel>,
    query: Cow<'a, str>,
    height: f32,
    scroll_id: Option<u64>,
    style: LogViewerStyle,
}

impl<'a> LogViewer<'a> {
    /// Creates a viewer over `lines`.
    #[must_use]
    pub fn new(lines: impl IntoIterator<Item = LogLine<'a>>) -> Self {
        Self {
            lines: lines.into_iter().collect(),
            filter: None,
            query: Cow::Borrowed(""),
            height: 200.0,
            scroll_id: None,
            style: LogViewerStyle::default(),
        }
    }

    /// Keeps only this level when set.
    #[must_use]
    pub fn filter(mut self, level: LogLevel) -> Self {
        self.filter = Some(level);
        self
    }

    /// Case-insensitive substring filter.
    #[must_use]
    pub fn query(mut self, query: impl Into<Cow<'a, str>>) -> Self {
        self.query = query.into();
        self
    }

    /// Viewport height.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(48.0);
        self
    }

    /// Vertical scroll id.
    #[must_use]
    pub fn scroll_id(mut self, id: u64) -> Self {
        self.scroll_id = Some(id);
        self
    }

    /// Applies colour overrides.
    #[must_use]
    pub fn style(mut self, style: LogViewerStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the console.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_log_viewer_style(theme, self.style);
        let q = self.query.to_ascii_lowercase();
        let mut matched: Vec<&LogLine<'_>> = self
            .lines
            .iter()
            .filter(|line| self.filter.is_none_or(|lvl| line.level == lvl))
            .filter(|line| q.is_empty() || line.text.to_ascii_lowercase().contains(&q))
            .collect();
        let skip = matched.len().saturating_sub(80);
        matched.drain(..skip);
        let rows: Vec<NodeId> = matched
            .into_iter()
            .map(|line| {
                let (tag, color) = level_paint(theme, line.level);
                div()
                    .row()
                    .w_full()
                    .gap(theme.space.sm)
                    .child(text_mono(arena, tag, color, theme.type_scale.caption))
                    .child(text_mono(
                        arena,
                        line.text.as_ref(),
                        theme.colors.text,
                        theme.type_scale.caption,
                    ))
                    .build(arena)
            })
            .collect();
        let mut col = div()
            .col()
            .w_full()
            .h(self.height)
            .p(theme.space.sm)
            .gap(2.0)
            .bg(s.bg)
            .border(BORDER_W, theme.colors.border)
            .rounded(theme.radius.md)
            .clip()
            .children(rows);
        if let Some(id) = self.scroll_id {
            col = col.scroll_y(id);
        }
        col.build(arena)
    }
}

fn level_paint(theme: &EayTheme, level: LogLevel) -> (&'static str, Rgba) {
    let c = &theme.colors;
    match level {
        LogLevel::Debug => ("DBG", c.text_muted),
        LogLevel::Info => ("INF", c.text_secondary),
        LogLevel::Warn => ("WRN", c.warning),
        LogLevel::Error => ("ERR", c.danger),
    }
}

/// Kind of a unified-diff row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffKind {
    /// Unchanged line.
    Context,
    /// Added line.
    Add,
    /// Removed line.
    Remove,
}

/// Line-oriented diff (equal index = context, else remove+add). Not Myers.
#[must_use]
pub fn line_diff(before: &str, after: &str) -> Vec<(DiffKind, String)> {
    let a: Vec<&str> = before.lines().collect();
    let b: Vec<&str> = after.lines().collect();
    let mut out = Vec::new();
    for i in 0..a.len().max(b.len()) {
        match (a.get(i), b.get(i)) {
            (Some(x), Some(y)) if x == y => out.push((DiffKind::Context, (*x).to_string())),
            (Some(x), Some(y)) => {
                out.push((DiffKind::Remove, (*x).to_string()));
                out.push((DiffKind::Add, (*y).to_string()));
            }
            (Some(x), None) => out.push((DiffKind::Remove, (*x).to_string())),
            (None, Some(y)) => out.push((DiffKind::Add, (*y).to_string())),
            (None, None) => {}
        }
    }
    out
}

/// Style overrides for [`DiffViewer`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DiffViewerStyle {
    /// Override background.
    pub bg: Option<Rgba>,
}

/// Resolved [`DiffViewer`] colours.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedDiffViewerStyle {
    /// Panel background.
    pub bg: Rgba,
}

/// Resolves [`DiffViewer`] colours.
#[must_use]
pub fn resolve_diff_viewer_style(
    theme: &EayTheme,
    overrides: DiffViewerStyle,
) -> ResolvedDiffViewerStyle {
    ResolvedDiffViewerStyle {
        bg: overrides.bg.unwrap_or(theme.colors.canvas),
    }
}

/// Unified diff list. Pass [`line_diff`] output or your own rows.
#[derive(Debug, Clone)]
pub struct DiffViewer<'a> {
    rows: Vec<(DiffKind, Cow<'a, str>)>,
    style: DiffViewerStyle,
}

impl<'a> DiffViewer<'a> {
    /// Creates a viewer.
    #[must_use]
    pub fn new(rows: impl IntoIterator<Item = (DiffKind, impl Into<Cow<'a, str>>)>) -> Self {
        Self {
            rows: rows.into_iter().map(|(k, t)| (k, t.into())).collect(),
            style: DiffViewerStyle::default(),
        }
    }

    /// Applies colour overrides.
    #[must_use]
    pub fn style(mut self, style: DiffViewerStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the diff.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_diff_viewer_style(theme, self.style);
        let c = &theme.colors;
        let rows: Vec<NodeId> = self
            .rows
            .into_iter()
            .enumerate()
            .map(|(i, (kind, text))| {
                let (mark, bg, fg) = match kind {
                    DiffKind::Context => (" ", c.canvas, c.text),
                    DiffKind::Add => ("+", c.success.with_alpha(0.16), c.success),
                    DiffKind::Remove => ("-", c.danger.with_alpha(0.16), c.danger),
                };
                div()
                    .row()
                    .w_full()
                    .gap(theme.space.sm)
                    .px(theme.space.xs)
                    .bg(bg)
                    .child(text_mono(
                        arena,
                        format!("{:>3} {mark}", i + 1),
                        c.text_muted,
                        theme.type_scale.caption,
                    ))
                    .child(text_mono(arena, text, fg, theme.type_scale.caption))
                    .build(arena)
            })
            .collect();
        div()
            .col()
            .w_full()
            .bg(s.bg)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.md)
            .clip()
            .children(rows)
            .build(arena)
    }
}

/// One inbox row.
#[derive(Debug, Clone)]
pub struct Notice<'a> {
    /// Title.
    pub title: Cow<'a, str>,
    /// Body.
    pub body: Cow<'a, str>,
    /// Unread emphasis.
    pub unread: bool,
    /// Open action.
    pub on_open: ActionId,
}

impl<'a> Notice<'a> {
    /// Creates a notice.
    #[must_use]
    pub fn new(
        title: impl Into<Cow<'a, str>>,
        body: impl Into<Cow<'a, str>>,
        unread: bool,
        on_open: impl Into<Action>,
    ) -> Self {
        Self {
            title: title.into(),
            body: body.into(),
            unread,
            on_open: on_open.into().id(),
        }
    }
}

/// Style overrides for [`NotificationCenter`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct NotificationCenterStyle {
    /// Override panel background.
    pub bg: Option<Rgba>,
}

/// Resolved [`NotificationCenter`] colours.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedNotificationCenterStyle {
    /// Panel background.
    pub bg: Rgba,
}

/// Resolves [`NotificationCenter`] colours.
#[must_use]
pub fn resolve_notification_center_style(
    theme: &EayTheme,
    overrides: NotificationCenterStyle,
) -> ResolvedNotificationCenterStyle {
    ResolvedNotificationCenterStyle {
        bg: overrides.bg.unwrap_or(theme.colors.elevated),
    }
}

/// Inbox popover body (unread/read). Toasts stay ephemeral; this list persists.
#[derive(Debug, Clone)]
pub struct NotificationCenter<'a> {
    items: Vec<Notice<'a>>,
    style: NotificationCenterStyle,
}

impl<'a> NotificationCenter<'a> {
    /// Creates a center over `items`.
    #[must_use]
    pub fn new(items: impl IntoIterator<Item = Notice<'a>>) -> Self {
        Self {
            items: items.into_iter().collect(),
            style: NotificationCenterStyle::default(),
        }
    }

    /// Applies colour overrides.
    #[must_use]
    pub fn style(mut self, style: NotificationCenterStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the list.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let s = resolve_notification_center_style(theme, self.style);
        let c = &theme.colors;
        let rows: Vec<NodeId> = self
            .items
            .into_iter()
            .map(|n| {
                let dot = if n.unread { c.accent } else { c.border };
                let title_label = n.title.to_string();
                div()
                    .row()
                    .w_full()
                    .gap(theme.space.sm)
                    .items_center()
                    .px(theme.space.sm)
                    .py(theme.space.sm)
                    .on_click(Action::from_id(n.on_open))
                    .accessible(Accessible::new(AccessRole::Alert, title_label))
                    .child(
                        div()
                            .w(8.0)
                            .h(8.0)
                            .rounded(theme.radius.full)
                            .bg(dot)
                            .build(arena),
                    )
                    .child(
                        div()
                            .col()
                            .gap(2.0)
                            .child(text_medium(arena, n.title, c.text, theme.type_scale.small))
                            .child(text(arena, n.body, c.text_muted, theme.type_scale.caption))
                            .build(arena),
                    )
                    .build(arena)
            })
            .collect();
        div()
            .col()
            .w(280.0)
            .bg(s.bg)
            .border(BORDER_W, c.border)
            .rounded(theme.radius.md)
            .accessible(Accessible::new(AccessRole::Region, "Notifications"))
            .children(rows)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_diff_should_mark_changes_and_log_filter_drops_other_levels() {
        let rows = line_diff("a\nb", "a\nc");
        assert_eq!(rows[0].0, DiffKind::Context);
        assert_eq!(rows[1].0, DiffKind::Remove);
        assert_eq!(rows[2].0, DiffKind::Add);
        let t = EayTheme::dark();
        assert_eq!(
            resolve_log_viewer_style(&t, LogViewerStyle::default()).bg,
            t.colors.canvas
        );
        let mut arena = UiArena::default();
        let id = LogViewer::new([
            LogLine::new(LogLevel::Info, "ok"),
            LogLine::new(LogLevel::Error, "boom"),
        ])
        .filter(LogLevel::Error)
        .build(&mut arena, &t);
        assert_eq!(arena.nodes[id].children.len(), 1);
    }
}
