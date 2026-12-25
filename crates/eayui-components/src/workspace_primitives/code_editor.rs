//! Interactive GPU [`CodeEditor`] with file tabs, syntax highlighting, hairline gutter,
//! inline blinking caret, line click navigation, diagnostics, and IDE status bar.

use std::borrow::Cow;

use eayui_core::{Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div};

use super::code_editor_chrome::{
    HeaderSpec, build_diag_strip, build_editor_header, build_editor_status_bar,
};
use crate::BORDER_W;

#[cfg(doc)]
use super::CodeEditorBuffer;

#[path = "code_editor_canvas.rs"]
mod canvas;

/// File tab entry displayed along the top bar of a [`CodeEditor`].
#[derive(Debug, Clone)]
pub struct CodeEditorTab<'a> {
    /// Tab filename label (e.g. `"main.rs"`).
    pub label: Cow<'a, str>,
    /// Syntax language hint (e.g. `"rust"`, `"wgsl"`, `"toml"`).
    pub language: Cow<'a, str>,
    /// Whether this tab has unsaved edits (shows a subtle dot indicator).
    pub modified: bool,
    /// Action dispatched when this tab is clicked.
    pub on_select: ActionId,
}

impl<'a> CodeEditorTab<'a> {
    /// Creates a new [`CodeEditorTab`].
    #[must_use]
    pub fn new(
        label: impl Into<Cow<'a, str>>,
        language: impl Into<Cow<'a, str>>,
        on_select: impl Into<Action>,
    ) -> Self {
        Self {
            label: label.into(),
            language: language.into(),
            modified: false,
            on_select: on_select.into().id(),
        }
    }

    /// Marks the tab with an unsaved dot indicator.
    #[must_use]
    pub const fn modified(mut self, modified: bool) -> Self {
        self.modified = modified;
        self
    }
}

/// Inline gutter and status-bar diagnostic attached to a 1-based source line.
#[derive(Debug, Clone)]
pub struct CodeDiagnostic<'a> {
    /// One-based line number where the diagnostic applies.
    pub line: usize,
    /// `true` for error (danger), `false` for warning (warning).
    pub is_error: bool,
    /// Concise diagnostic message displayed when the line is active.
    pub message: Cow<'a, str>,
}

impl<'a> CodeDiagnostic<'a> {
    /// Creates an error diagnostic on 1-based `line`.
    #[must_use]
    pub fn error(line: usize, message: impl Into<Cow<'a, str>>) -> Self {
        Self {
            line,
            is_error: true,
            message: message.into(),
        }
    }

    /// Creates a warning diagnostic on 1-based `line`.
    #[must_use]
    pub fn warning(line: usize, message: impl Into<Cow<'a, str>>) -> Self {
        Self {
            line,
            is_error: false,
            message: message.into(),
        }
    }
}

/// Per-instance style overrides for [`CodeEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CodeEditorStyle {
    /// Override editor canvas background colour.
    pub bg: Option<Rgba>,
    /// Override header/status chrome background colour.
    pub chrome_bg: Option<Rgba>,
    /// Override outer hairline border colour.
    pub border: Option<Rgba>,
    /// Override outer corner radius in logical pixels.
    pub radius: Option<f32>,
}

/// Resolved visual palette for [`CodeEditor`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedCodeEditorStyle {
    /// Editor canvas background colour.
    pub bg: Rgba,
    /// Header and status bar background colour.
    pub chrome_bg: Rgba,
    /// Hairline border colour.
    pub border: Rgba,
    /// Corner radius in logical pixels.
    pub radius: f32,
}

/// Resolves [`CodeEditor`] visual tokens from `theme` and `overrides`.
#[must_use]
pub fn resolve_code_editor_style(
    theme: &EayTheme,
    overrides: CodeEditorStyle,
) -> ResolvedCodeEditorStyle {
    let c = &theme.colors;
    ResolvedCodeEditorStyle {
        bg: overrides.bg.unwrap_or(c.canvas),
        chrome_bg: overrides.chrome_bg.unwrap_or(c.surface),
        border: overrides.border.unwrap_or(c.border_strong),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
    }
}

/// Interactive IDE-grade GPU [`CodeEditor`] with live syntax highlighting, exact monospace
/// indentation, inline blinking caret, clickable lines, file tabs, diagnostics, and status bar.
#[derive(Debug, Clone)]
pub struct CodeEditor<'a> {
    source: &'a str,
    filename: Option<Cow<'a, str>>,
    language: Option<Cow<'a, str>>,
    tabs: Vec<CodeEditorTab<'a>>,
    active_tab: usize,
    cursor_line: usize,
    cursor_col: usize,
    selection: Option<((usize, usize), (usize, usize))>,
    focused: bool,
    modified: bool,
    line_numbers: bool,
    read_only: bool,
    height: f32,
    scroll_id: Option<u64>,
    diagnostics: Vec<CodeDiagnostic<'a>>,
    on_focus: Option<ActionId>,
    on_line_click_base: Option<ActionId>,
    on_copy: Option<ActionId>,
    copied: bool,
    on_toggle_lines: Option<ActionId>,
    on_reset: Option<ActionId>,
    field_id: Option<u64>,
    style: CodeEditorStyle,
}

impl<'a> CodeEditor<'a> {
    /// Creates a new [`CodeEditor`] displaying `source`.
    #[must_use]
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            filename: None,
            language: None,
            tabs: Vec::new(),
            active_tab: 0,
            cursor_line: 0,
            cursor_col: 0,
            selection: None,
            focused: false,
            modified: false,
            line_numbers: true,
            read_only: false,
            height: 260.0,
            scroll_id: None,
            diagnostics: Vec::new(),
            on_focus: None,
            on_line_click_base: None,
            on_copy: None,
            copied: false,
            on_toggle_lines: None,
            on_reset: None,
            field_id: None,
            style: CodeEditorStyle::default(),
        }
    }

    /// Sets the single-file header label when no `tabs` are configured.
    #[must_use]
    pub fn filename(mut self, name: impl Into<Cow<'a, str>>) -> Self {
        self.filename = Some(name.into());
        self
    }

    /// Sets the syntax highlighting language (`"rust"`, `"ts"`, `"wgsl"`, `"toml"`, `"json"`, `"bash"`).
    #[must_use]
    pub fn language(mut self, lang: impl Into<Cow<'a, str>>) -> Self {
        self.language = Some(lang.into());
        self
    }

    /// Configures IDE file tabs along the top header bar.
    #[must_use]
    pub fn tabs(
        mut self,
        tabs: impl IntoIterator<Item = CodeEditorTab<'a>>,
        active_tab: usize,
    ) -> Self {
        self.tabs = tabs.into_iter().collect();
        self.active_tab = active_tab;
        self
    }

    /// Sets the zero-based `(line, col)` cursor position for the active line highlight and caret.
    #[must_use]
    pub const fn cursor(mut self, line: usize, col: usize) -> Self {
        self.cursor_line = line;
        self.cursor_col = col;
        self
    }

    /// Highlights the ordered `((start_line, start_col), (end_line, end_col))` text selection.
    #[must_use]
    pub const fn selection(mut self, range: Option<((usize, usize), (usize, usize))>) -> Self {
        self.selection = range;
        self
    }

    /// Marks the editor as keyboard-focused (displays focus ring, active caret, and `INSERT` status).
    #[must_use]
    pub const fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Displays an unsaved indicator dot next to the single-file filename.
    #[must_use]
    pub const fn modified(mut self, modified: bool) -> Self {
        self.modified = modified;
        self
    }

    /// Shows or hides the left line-number gutter (default `true`).
    #[must_use]
    pub const fn line_numbers(mut self, show: bool) -> Self {
        self.line_numbers = show;
        self
    }

    /// Disables editing indicators and marks the status bar as `READ ONLY`.
    #[must_use]
    pub const fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Sets the logical viewport height of the scrollable code canvas.
    #[must_use]
    pub fn height(mut self, px: f32) -> Self {
        self.height = px.max(100.0);
        self
    }

    /// Attaches a vertical scroll container ID to the code canvas.
    #[must_use]
    pub const fn scroll_id(mut self, id: u64) -> Self {
        self.scroll_id = Some(id);
        self
    }

    /// Attaches inline gutter diagnostics (errors and warnings).
    #[must_use]
    pub fn diagnostics(mut self, items: impl IntoIterator<Item = CodeDiagnostic<'a>>) -> Self {
        self.diagnostics = items.into_iter().collect();
        self
    }

    /// Action dispatched when clicking the editor canvas to focus it.
    #[must_use]
    pub fn on_focus(mut self, action: impl Into<Action>) -> Self {
        self.on_focus = Some(action.into().id());
        self
    }

    /// Base action ID for clicking individual lines (`base + line_idx`).
    #[must_use]
    pub fn on_line_click<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_line_click_base = Some(eayui_core::indexed(make));
        self
    }

    /// Attaches a Copy action button in the top-right toolbar.
    #[must_use]
    pub fn on_copy(mut self, action: impl Into<Action>) -> Self {
        self.on_copy = Some(action.into().id());
        self
    }

    /// Shows `"Copied"` feedback on the Copy button.
    #[must_use]
    pub const fn copied(mut self, copied: bool) -> Self {
        self.copied = copied;
        self
    }

    /// Attaches a `#` button in the toolbar to toggle line numbers.
    #[must_use]
    pub fn on_toggle_lines(mut self, action: impl Into<Action>) -> Self {
        self.on_toggle_lines = Some(action.into().id());
        self
    }

    /// Attaches a Reset action button in the toolbar.
    #[must_use]
    pub fn on_reset(mut self, action: impl Into<Action>) -> Self {
        self.on_reset = Some(action.into().id());
        self
    }

    /// Edits with the built-in text engine (`UiArena::text_field`) instead of an
    /// app-driven [`CodeEditorBuffer`]: caret, selection, undo, clipboard, Tab indent
    /// and auto-indent come from the core, edits arrive via `EayApp::on_field_change`,
    /// and [`on_focus`](Self::on_focus) still runs when it gains focus. The cursor and
    /// selection props are then ignored.
    #[must_use]
    pub const fn field_id(mut self, id: u64) -> Self {
        self.field_id = Some(id);
        self
    }

    /// Applies per-instance colour/radius overrides.
    #[must_use]
    pub const fn style(mut self, style: CodeEditorStyle) -> Self {
        self.style = style;
        self
    }

    /// Builds the GPU [`CodeEditor`] node tree.
    #[must_use]
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let mut source = Cow::Borrowed(self.source);
        let auto_key = if self.read_only {
            None
        } else {
            self.field_id.and_then(|_| {
                crate::text_input::field_text(
                    arena,
                    self.field_id,
                    &mut self.on_focus,
                    &mut source,
                    &mut self.focused,
                    [None, None],
                    Some(|_| true),
                )
            })
        };
        if let Some(key) = auto_key {
            arena.set_auto_field_code(key, true);
            let caret = arena.auto_field_caret(key).unwrap_or(0);
            let before: String = source.chars().take(caret).collect();
            self.cursor_line = before.matches('\n').count();
            self.cursor_col = before.rsplit('\n').next().map_or(0, |l| l.chars().count());
            self.selection = None;
        }
        if self.focused && !self.read_only {
            arena.set_text_capture(true);
        }
        let s = resolve_code_editor_style(theme, self.style);
        let c = &theme.colors;
        let active_lang = self
            .tabs
            .get(self.active_tab)
            .map(|t| t.language.as_ref())
            .or(self.language.as_deref());

        let lines: Vec<&str> = source
            .split('\n')
            .map(|l| l.strip_suffix('\r').unwrap_or(l))
            .collect();
        let line_count = lines.len().max(1);
        let cur_line = self.cursor_line.min(line_count - 1);
        let cur_col = self
            .cursor_col
            .min(lines.get(cur_line).map_or(0, |l| l.chars().count()));

        let header = build_editor_header(
            arena,
            theme,
            &s,
            &HeaderSpec {
                tabs: &self.tabs,
                active_tab: self.active_tab,
                filename: self.filename.as_deref(),
                active_lang,
                modified: self.modified,
                line_numbers: self.line_numbers,
                copied: self.copied,
                on_toggle_lines: self.on_toggle_lines,
                on_reset: self.on_reset,
                on_copy: self.on_copy,
            },
        );

        let canvas_node = match auto_key {
            Some(key) => self.field_canvas(arena, theme, &s, &source, key, active_lang),
            None => self.legacy_canvas(arena, theme, &s, &lines, cur_line, cur_col, active_lang),
        };

        let mut sections = vec![
            header,
            div().w_full().h(BORDER_W).bg(s.border).build(arena),
            canvas_node,
        ];
        let active_diag = self
            .diagnostics
            .iter()
            .find(|d| d.line == cur_line + 1)
            .or_else(|| self.diagnostics.first());
        if let Some(diag) = active_diag {
            sections.push(div().w_full().h(BORDER_W).bg(s.border).build(arena));
            sections.push(build_diag_strip(arena, theme, diag));
        }
        sections.push(div().w_full().h(BORDER_W).bg(s.border).build(arena));
        sections.push(build_editor_status_bar(
            arena,
            theme,
            &s,
            self.read_only,
            self.focused,
            &self.diagnostics,
            active_lang,
            cur_line + 1,
            cur_col + 1,
            line_count,
        ));

        let border_col = if self.focused && !self.read_only {
            c.focus_ring
        } else {
            s.border
        };
        div()
            .col()
            .w_full()
            .bg(s.bg)
            .border(if self.focused { 1.5 } else { BORDER_W }, border_col)
            .rounded(s.radius)
            .clip()
            .accessible(
                eayui_core::Accessible::new(
                    eayui_core::AccessRole::MultilineTextInput,
                    self.filename.as_deref().unwrap_or("Code editor"),
                )
                .value(self.source)
                .read_only(self.read_only),
            )
            .children(sections)
            .build(arena)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_editor_should_render_header_canvas_and_status_bar() {
        let mut arena = UiArena::default();
        let theme = EayTheme::dark();
        let id = CodeEditor::new("fn main() {\n    let x = 1;\n}")
            .filename("main.rs")
            .language("rust")
            .cursor(1, 8)
            .focused(true)
            .diagnostics([CodeDiagnostic::warning(2, "unused variable `x`")])
            .build(&mut arena, &theme);
        assert_eq!(arena.nodes[id].children.len(), 7);
    }

    #[test]
    fn field_mode_edits_with_the_core_engine() {
        let mut arena = UiArena::default();
        let theme = EayTheme::dark();
        let _ = CodeEditor::new("fn a() {")
            .field_id(77)
            .build(&mut arena, &theme);
        let key = eayui_core::auto_field_of(eayui_core::auto_field_action(77)).unwrap();
        arena.auto_field_click(Some(eayui_core::auto_field_action(key)));
        assert!(arena.auto_field_insert("}"));
        assert_eq!(
            arena.take_auto_field_changes(),
            vec![(key, "fn a() {}".into())]
        );
    }
}
