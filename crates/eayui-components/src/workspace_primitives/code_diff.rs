//! Structured source-code diff viewer with unified and side-by-side split views.

use eayui_core::{
    Action, ActionId, BoxDecoration, EayTheme, NodeId, UiArena, div, text, text_medium, text_mono,
    text_no_wrap, text_semibold,
};
use eayui_icons::{Icon, IconKind};

/// Layout mode for [`CodeDiff`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CodeDiffMode {
    /// Interleaved single-column unified diff (`+` / `-` lines).
    #[default]
    Unified,
    /// Two-column side-by-side split diff (before on left, after on right).
    Split,
}

/// Change classification for a single line in [`CodeDiffLine`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeDiffKind {
    /// Line is unchanged in both versions.
    Context,
    /// Line exists only in the new version.
    Added,
    /// Line exists only in the old version.
    Removed,
}

/// A single diffed line with optional old/new 1-based line numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodeDiffLine {
    /// Whether this line is context, added, or removed.
    pub kind: CodeDiffKind,
    /// 1-based line number in the before snippet, if present.
    pub old_line: Option<usize>,
    /// 1-based line number in the after snippet, if present.
    pub new_line: Option<usize>,
    /// Raw line contents.
    pub content: String,
}

/// Computes an LCS line-by-line diff between `before` and `after`.
#[must_use]
pub fn compute_line_diff(before: &str, after: &str) -> Vec<CodeDiffLine> {
    let a: Vec<&str> = before.lines().collect();
    let b: Vec<&str> = after.lines().collect();
    let (m, n) = (a.len(), b.len());
    let mut dp = vec![vec![0usize; n + 1]; m + 1];
    for i in (0..m).rev() {
        for j in (0..n).rev() {
            dp[i][j] = if a[i] == b[j] {
                dp[i + 1][j + 1] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }
    let mut out = Vec::with_capacity(m + n);
    let (mut i, mut j) = (0usize, 0usize);
    while i < m || j < n {
        if i < m && j < n && a[i] == b[j] {
            out.push(CodeDiffLine {
                kind: CodeDiffKind::Context,
                old_line: Some(i + 1),
                new_line: Some(j + 1),
                content: a[i].to_owned(),
            });
            i += 1;
            j += 1;
        } else if i < m && (j == n || dp[i + 1][j] >= dp[i][j + 1]) {
            // Ties remove first, like git (`-old` before `+new`).
            out.push(CodeDiffLine {
                kind: CodeDiffKind::Removed,
                old_line: Some(i + 1),
                new_line: None,
                content: a[i].to_owned(),
            });
            i += 1;
        } else {
            out.push(CodeDiffLine {
                kind: CodeDiffKind::Added,
                old_line: None,
                new_line: Some(j + 1),
                content: b[j].to_owned(),
            });
            j += 1;
        }
    }
    out
}

/// Formats a git-compatible unified patch string for `file_path`.
#[must_use]
pub fn format_unified_patch(file_path: &str, before: &str, after: &str) -> String {
    let lines = compute_line_diff(before, after);
    let mut out = format!("--- a/{file_path}\n+++ b/{file_path}\n");
    out.push_str(&format!(
        "@@ -1,{} +1,{} @@\n",
        before.lines().count(),
        after.lines().count()
    ));
    for line in &lines {
        let prefix = match line.kind {
            CodeDiffKind::Context => ' ',
            CodeDiffKind::Added => '+',
            CodeDiffKind::Removed => '-',
        };
        out.push(prefix);
        out.push_str(&line.content);
        out.push('\n');
    }
    out
}

/// Interactive source-code diff viewer with Unified/Split modes, line gutters, and copyable patch header.
pub struct CodeDiff<'a> {
    file_path: &'a str,
    before: &'a str,
    after: &'a str,
    mode: CodeDiffMode,
    show_line_numbers: bool,
    on_mode_unified: Option<ActionId>,
    on_mode_split: Option<ActionId>,
    on_copy_patch: Option<ActionId>,
    copied: bool,
    decoration: Option<BoxDecoration>,
}

impl<'a> CodeDiff<'a> {
    /// Creates a new [`CodeDiff`] comparing `before` and `after` source snippets.
    #[must_use]
    pub fn new(before: &'a str, after: &'a str) -> Self {
        Self {
            file_path: "src/lib.rs",
            before,
            after,
            mode: CodeDiffMode::Unified,
            show_line_numbers: true,
            on_mode_unified: None,
            on_mode_split: None,
            on_copy_patch: None,
            copied: false,
            decoration: None,
        }
    }

    /// Sets the file path shown in the diff header.
    #[must_use]
    pub fn file_path(mut self, path: &'a str) -> Self {
        self.file_path = path;
        self
    }

    /// Selects [`CodeDiffMode::Unified`] or [`CodeDiffMode::Split`].
    #[must_use]
    pub fn mode(mut self, mode: CodeDiffMode) -> Self {
        self.mode = mode;
        self
    }

    /// Toggles line-number gutters on or off.
    #[must_use]
    pub fn show_line_numbers(mut self, show: bool) -> Self {
        self.show_line_numbers = show;
        self
    }

    /// Wires click actions for switching between Unified and Split views.
    #[must_use]
    pub fn on_mode_actions(mut self, unified: impl Into<Action>, split: impl Into<Action>) -> Self {
        self.on_mode_unified = Some(unified.into().id());
        self.on_mode_split = Some(split.into().id());
        self
    }

    /// Wires an action to copy the unified `.diff` patch.
    #[must_use]
    pub fn on_copy_patch(mut self, action: impl Into<Action>, copied: bool) -> Self {
        self.on_copy_patch = Some(action.into().id());
        self.copied = copied;
        self
    }

    /// Applies an optional [`BoxDecoration`] to the outer card.
    #[must_use]
    pub fn decoration(mut self, decoration: BoxDecoration) -> Self {
        self.decoration = Some(decoration);
        self
    }

    /// Mounts the diff viewer into `arena` using `theme` tokens.
    pub fn build(self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let c = &theme.colors;
        let lines = compute_line_diff(self.before, self.after);
        let added = lines
            .iter()
            .filter(|l| l.kind == CodeDiffKind::Added)
            .count();
        let removed = lines
            .iter()
            .filter(|l| l.kind == CodeDiffKind::Removed)
            .count();

        let header = self.build_header(arena, theme, added, removed);
        let body = match self.mode {
            CodeDiffMode::Unified => self.build_unified(arena, theme, &lines),
            CodeDiffMode::Split => self.build_split(arena, theme, &lines),
        };

        let mut card = div()
            .col()
            .w_full()
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(theme.radius.lg)
            .clip()
            .children([header, body]);
        if let Some(dec) = self.decoration {
            card = card.decoration(dec);
        }
        card.build(arena)
    }

    fn build_header(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        added: usize,
        removed: usize,
    ) -> NodeId {
        let c = &theme.colors;
        let file_ic = Icon::new(IconKind::FileCode)
            .size(13.0)
            .color(c.text_muted)
            .build(arena, theme);
        let path_lbl = text_mono(arena, self.file_path, c.text, 12.0);
        let add_txt = text_mono(arena, format!("+{added}"), c.success, 11.0);
        let add_badge = div()
            .row()
            .px(6.0)
            .py(1.5)
            .rounded(4.0)
            .bg(c.success.with_alpha(0.14))
            .child(text_no_wrap(arena, add_txt))
            .build(arena);
        let del_txt = text_mono(arena, format!("-{removed}"), c.danger, 11.0);
        let del_badge = div()
            .row()
            .px(6.0)
            .py(1.5)
            .rounded(4.0)
            .bg(c.danger.with_alpha(0.14))
            .child(text_no_wrap(arena, del_txt))
            .build(arena);

        let left = div()
            .row()
            .items_center()
            .gap(7.0)
            .min_w(0.0)
            .grow(1.0)
            .children([file_ic, text_no_wrap(arena, path_lbl), add_badge, del_badge])
            .build(arena);

        let mut right_kids = Vec::new();
        if let (Some(u_act), Some(s_act)) = (self.on_mode_unified, self.on_mode_split) {
            let u_btn = mode_tab(
                arena,
                theme,
                "Unified",
                self.mode == CodeDiffMode::Unified,
                u_act,
            );
            let s_btn = mode_tab(
                arena,
                theme,
                "Split",
                self.mode == CodeDiffMode::Split,
                s_act,
            );
            right_kids.push(
                div()
                    .row()
                    .items_center()
                    .gap(2.0)
                    .p(2.0)
                    .bg(c.canvas)
                    .border(1.0, c.border)
                    .rounded(theme.radius.sm)
                    .children([u_btn, s_btn])
                    .build(arena),
            );
        }
        if let Some(copy_act) = self.on_copy_patch {
            let ic = Icon::new(if self.copied {
                IconKind::Check
            } else {
                IconKind::Copy
            })
            .size(12.0)
            .color(if self.copied {
                c.success
            } else {
                c.text_secondary
            })
            .build(arena, theme);
            let lbl = text_medium(
                arena,
                if self.copied { "Copied" } else { "Copy patch" },
                if self.copied {
                    c.success
                } else {
                    c.text_secondary
                },
                11.0,
            );
            right_kids.push(
                div()
                    .row()
                    .items_center()
                    .gap(5.0)
                    .px(8.0)
                    .py(4.0)
                    .bg(c.elevated)
                    .hover_bg(c.hover)
                    .border(1.0, c.border)
                    .rounded(theme.radius.sm)
                    .on_click(Action::from_id(copy_act))
                    .accessible(eayui_core::Accessible::new(
                        eayui_core::AccessRole::Button,
                        if self.copied {
                            "Copied diff"
                        } else {
                            "Copy diff"
                        },
                    ))
                    .children([ic, text_no_wrap(arena, lbl)])
                    .build(arena),
            );
        }

        let right = div()
            .row()
            .items_center()
            .gap(6.0)
            .shrink_0()
            .children(right_kids)
            .build(arena);

        div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .gap(8.0)
            .px(12.0)
            .py(8.0)
            .bg(c.elevated)
            .border_sides(eayui_core::BorderSides::only(0.0, 0.0, 1.0, 0.0, c.border))
            .children([left, right])
            .build(arena)
    }

    fn build_unified(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        lines: &[CodeDiffLine],
    ) -> NodeId {
        let c = &theme.colors;
        let rows: Vec<NodeId> = lines
            .iter()
            .map(|line| {
                let (bg, marker, fg) = match line.kind {
                    CodeDiffKind::Context => (c.surface.with_alpha(0.0), " ", c.text_secondary),
                    CodeDiffKind::Added => (c.success.with_alpha(0.11), "+", c.success),
                    CodeDiffKind::Removed => (c.danger.with_alpha(0.11), "-", c.danger),
                };
                let mut kids = Vec::new();
                if self.show_line_numbers {
                    let old_s = line.old_line.map_or_else(String::new, |n| n.to_string());
                    let new_s = line.new_line.map_or_else(String::new, |n| n.to_string());
                    kids.push(gutter_cell(arena, &old_s, c.text_muted));
                    kids.push(gutter_cell(arena, &new_s, c.text_muted));
                }
                let m_txt = text_mono(arena, marker, fg, 11.5);
                kids.push(
                    div()
                        .row()
                        .w(16.0)
                        .shrink_0()
                        .justify_center()
                        .child(text_no_wrap(arena, m_txt))
                        .build(arena),
                );
                let code_color = match line.kind {
                    CodeDiffKind::Context => c.text_secondary,
                    CodeDiffKind::Added | CodeDiffKind::Removed => c.text,
                };
                kids.push(
                    div()
                        .row()
                        .grow(1.0)
                        .min_w(0.0)
                        .clip()
                        .child(text_mono(arena, &line.content, code_color, 11.5))
                        .build(arena),
                );
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(4.0)
                    .px(8.0)
                    .py(3.0)
                    .bg(bg)
                    .children(kids)
                    .build(arena)
            })
            .collect();
        div().col().w_full().py(4.0).children(rows).build(arena)
    }

    fn build_split(&self, arena: &mut UiArena, theme: &EayTheme, lines: &[CodeDiffLine]) -> NodeId {
        let c = &theme.colors;
        let pairs = pair_split_rows(lines);
        let rows: Vec<NodeId> = pairs
            .into_iter()
            .map(|(left_l, right_l)| {
                let l_cell = split_cell(arena, theme, left_l, self.show_line_numbers, true);
                let r_cell = split_cell(arena, theme, right_l, self.show_line_numbers, false);
                let sep = div().w(1.0).h_full().bg(c.border).shrink_0().build(arena);
                div()
                    .row()
                    .w_full()
                    .items_stretch()
                    .children([l_cell, sep, r_cell])
                    .build(arena)
            })
            .collect();
        div().col().w_full().py(4.0).children(rows).build(arena)
    }
}

fn mode_tab(
    arena: &mut UiArena,
    theme: &EayTheme,
    label: &str,
    active: bool,
    act: ActionId,
) -> NodeId {
    let c = &theme.colors;
    let lbl = if active {
        text_semibold(arena, label, c.text, 11.0)
    } else {
        text(arena, label, c.text_muted, 11.0)
    };
    div()
        .row()
        .px(7.0)
        .py(3.0)
        .rounded(3.0)
        .bg(if active {
            c.elevated
        } else {
            c.canvas.with_alpha(0.0)
        })
        .hover_bg(c.hover)
        .on_click(Action::from_id(act))
        .accessible(
            eayui_core::Accessible::new(eayui_core::AccessRole::Button, label).selected(active),
        )
        .child(text_no_wrap(arena, lbl))
        .build(arena)
}

fn gutter_cell(arena: &mut UiArena, num: &str, color: eayui_core::Rgba) -> NodeId {
    let n_txt = text_mono(arena, num, color, 10.5);
    div()
        .row()
        .w(24.0)
        .shrink_0()
        .justify_end()
        .pr(4.0)
        .child(text_no_wrap(arena, n_txt))
        .build(arena)
}

fn pair_split_rows(lines: &[CodeDiffLine]) -> Vec<(Option<&CodeDiffLine>, Option<&CodeDiffLine>)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        match lines[i].kind {
            CodeDiffKind::Context => {
                out.push((Some(&lines[i]), Some(&lines[i])));
                i += 1;
            }
            CodeDiffKind::Removed => {
                let mut rems = Vec::new();
                while i < lines.len() && lines[i].kind == CodeDiffKind::Removed {
                    rems.push(&lines[i]);
                    i += 1;
                }
                let mut adds = Vec::new();
                while i < lines.len() && lines[i].kind == CodeDiffKind::Added {
                    adds.push(&lines[i]);
                    i += 1;
                }
                let count = rems.len().max(adds.len());
                for k in 0..count {
                    out.push((rems.get(k).copied(), adds.get(k).copied()));
                }
            }
            CodeDiffKind::Added => {
                out.push((None, Some(&lines[i])));
                i += 1;
            }
        }
    }
    out
}

fn split_cell(
    arena: &mut UiArena,
    theme: &EayTheme,
    line: Option<&CodeDiffLine>,
    show_nums: bool,
    is_left: bool,
) -> NodeId {
    let c = &theme.colors;
    let Some(l) = line else {
        return div()
            .row()
            .grow(1.0)
            .basis(0.0)
            .min_w(0.0)
            .py(3.0)
            .bg(c.canvas.with_alpha(0.35))
            .build(arena);
    };
    let (bg, marker, fg) = match l.kind {
        CodeDiffKind::Context => (c.surface.with_alpha(0.0), " ", c.text_muted),
        CodeDiffKind::Removed => (c.danger.with_alpha(0.11), "-", c.danger),
        CodeDiffKind::Added => (c.success.with_alpha(0.11), "+", c.success),
    };
    let mut kids = Vec::new();
    if show_nums {
        let num = if is_left { l.old_line } else { l.new_line };
        let s = num.map_or_else(String::new, |n| n.to_string());
        kids.push(gutter_cell(arena, &s, c.text_muted));
    }
    let m_txt = text_mono(arena, marker, fg, 11.0);
    kids.push(
        div()
            .row()
            .w(14.0)
            .shrink_0()
            .justify_center()
            .child(text_no_wrap(arena, m_txt))
            .build(arena),
    );
    let code_fg = if l.kind == CodeDiffKind::Context {
        c.text_secondary
    } else {
        c.text
    };
    kids.push(
        div()
            .row()
            .grow(1.0)
            .min_w(0.0)
            .clip()
            .child(text_mono(arena, &l.content, code_fg, 11.0))
            .build(arena),
    );
    div()
        .row()
        .grow(1.0)
        .basis(0.0)
        .min_w(0.0)
        .items_center()
        .gap(3.0)
        .px(6.0)
        .py(3.0)
        .bg(bg)
        .children(kids)
        .build(arena)
}

#[cfg(test)]
#[path = "code_diff_tests.rs"]
mod tests;
