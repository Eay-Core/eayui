//! Interactive GPU [`Terminal`] CLI emulator with semantic ANSI-toned log lines,
//! live blinking input caret, quick-command chips, and history navigation.

use std::borrow::Cow;

use eayui_core::{Action, ActionId, EayTheme, NodeId, Rgba, UiArena, div, text_medium, text_mono};

use crate::BORDER_W;

/// Status hue from the theme, lifted toward white so it stays readable on the
/// terminal's always-dark surface (light themes ship darker status colours).
fn term_tone(c: Rgba) -> Rgba {
    eayui_core::theme::contrast::mix(c, Rgba::hex(0xFFFFFF), 0.3).with_alpha(1.0)
}

/// Semantic colour tone for a single [`TerminalLine`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TerminalTone {
    /// Standard terminal foreground output.
    #[default]
    Default,
    /// Echoed shell command prompt line.
    Command,
    /// Positive / build-succeeded output.
    Success,
    /// Cautionary warning output.
    Warning,
    /// Error / non-zero exit output.
    Error,
    /// Informational accent highlight.
    Info,
    /// Dimmed secondary metadata output.
    Muted,
}

/// Single output entry rendered inside [`Terminal`].
#[derive(Debug, Clone)]
pub struct TerminalLine<'a> {
    /// Optional prefix tag (e.g. `"$"` or `"[INFO]"`).
    pub prefix: Option<Cow<'a, str>>,
    /// Line text body.
    pub text: Cow<'a, str>,
    /// Semantic ANSI colour tone.
    pub tone: TerminalTone,
}

impl<'a> TerminalLine<'a> {
    /// Creates a standard output line.
    #[must_use]
    pub fn out(text: impl Into<Cow<'a, str>>) -> Self {
        Self {
            prefix: None,
            text: text.into(),
            tone: TerminalTone::Default,
        }
    }

    /// Creates a `$ command` echoed prompt line.
    #[must_use]
    pub fn command(cmd: impl Into<Cow<'a, str>>) -> Self {
        Self {
            prefix: Some(Cow::Borrowed("$")),
            text: cmd.into(),
            tone: TerminalTone::Command,
        }
    }

    /// Creates a semantic toned output line (`Success`, `Warning`, `Error`, `Info`, `Muted`).
    #[must_use]
    pub fn toned(text: impl Into<Cow<'a, str>>, tone: TerminalTone) -> Self {
        Self {
            prefix: None,
            text: text.into(),
            tone,
        }
    }

    /// Attaches a custom leading badge/prefix.
    #[must_use]
    pub fn prefix(mut self, prefix: impl Into<Cow<'a, str>>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }
}

/// Per-instance style overrides for [`Terminal`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TerminalStyle {
    /// Terminal viewport background colour.
    pub bg: Option<Rgba>,
    /// Title bar chrome background colour.
    pub chrome_bg: Option<Rgba>,
    /// Outer border hairline colour.
    pub border: Option<Rgba>,
    /// Outer corner radius.
    pub radius: Option<f32>,
}

/// Resolved visual tokens for [`Terminal`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedTerminalStyle {
    /// Viewport background.
    pub bg: Rgba,
    /// Chrome header background.
    pub chrome_bg: Rgba,
    /// Outer border colour.
    pub border: Rgba,
    /// Corner radius.
    pub radius: f32,
}

/// Resolves [`Terminal`] visual tokens from `theme` and `overrides`.
#[must_use]
pub fn resolve_terminal_style(theme: &EayTheme, overrides: TerminalStyle) -> ResolvedTerminalStyle {
    let c = &theme.colors;
    ResolvedTerminalStyle {
        bg: overrides.bg.unwrap_or(Rgba::rgba8(10, 11, 14, 255)),
        chrome_bg: overrides.chrome_bg.unwrap_or(c.surface),
        border: overrides.border.unwrap_or(c.border),
        radius: overrides.radius.unwrap_or(theme.radius.lg),
    }
}

/// Approximate rendered height of one output line (text + row gap).
const TERMINAL_LINE_H: f32 = 18.0;

/// Interactive GPU CLI terminal emulator with live prompt, tones, and quick commands.
#[derive(Debug, Clone)]
pub struct Terminal<'a> {
    title: Cow<'a, str>,
    cwd: Cow<'a, str>,
    prompt: Cow<'a, str>,
    lines: Vec<TerminalLine<'a>>,
    input: Cow<'a, str>,
    focused: bool,
    quick_commands: Vec<Cow<'a, str>>,
    max_lines: usize,
    scroll_id: Option<eayui_core::ScrollId>,
    on_focus: Option<ActionId>,
    field_id: Option<u64>,
    on_clear: Option<ActionId>,
    on_copy: Option<ActionId>,
    on_quick_cmd_base: Option<ActionId>,
    style: TerminalStyle,
}

impl<'a> Terminal<'a> {
    /// Creates a new [`Terminal`] with `title` and initial output `lines`.
    #[must_use]
    pub fn new(
        title: impl Into<Cow<'a, str>>,
        lines: impl IntoIterator<Item = TerminalLine<'a>>,
    ) -> Self {
        Self {
            title: title.into(),
            cwd: Cow::Borrowed("~/eayui"),
            prompt: Cow::Borrowed("eayui $"),
            lines: lines.into_iter().collect(),
            input: Cow::Borrowed(""),
            focused: false,
            quick_commands: Vec::new(),
            max_lines: 16,
            scroll_id: None,
            on_focus: None,
            field_id: None,
            on_clear: None,
            on_copy: None,
            on_quick_cmd_base: None,
            style: TerminalStyle::default(),
        }
    }

    /// Renders every history line inside a vertical scroll area `max_lines` lines tall, instead of
    /// truncating. Pass a stable, unique `ScrollId`.
    #[must_use]
    pub fn scroll_y(mut self, id: eayui_core::ScrollId) -> Self {
        self.scroll_id = Some(id);
        self
    }

    /// Sets the working directory pill shown in the title bar.
    #[must_use]
    pub fn cwd(mut self, cwd: impl Into<Cow<'a, str>>) -> Self {
        self.cwd = cwd.into();
        self
    }

    /// Sets the interactive shell prompt prefix (default `"eayui $"`).
    #[must_use]
    pub fn prompt(mut self, prompt: impl Into<Cow<'a, str>>) -> Self {
        self.prompt = prompt.into();
        self
    }

    /// Sets the current editable command draft shown on the prompt line.
    #[must_use]
    pub fn input(mut self, input: impl Into<Cow<'a, str>>) -> Self {
        self.input = input.into();
        self
    }

    /// Marks the prompt as keyboard-focused (blinking GPU caret + `text_capture`).
    #[must_use]
    pub const fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Adds clickable quick-command chips at the bottom of the terminal.
    #[must_use]
    pub fn quick_commands(
        mut self,
        cmds: impl IntoIterator<Item = impl Into<Cow<'a, str>>>,
    ) -> Self {
        self.quick_commands = cmds.into_iter().map(Into::into).collect();
        self
    }

    /// Maximum visible trailing lines (default `16`).
    #[must_use]
    pub fn max_lines(mut self, max: usize) -> Self {
        self.max_lines = max.max(3);
        self
    }

    /// Action fired when clicking the terminal viewport or prompt to focus typing.
    #[must_use]
    pub fn on_focus(mut self, action: impl Into<Action>) -> Self {
        self.on_focus = Some(action.into().id());
        self
    }

    /// Makes the prompt a built-in controlled text field (`UiArena::text_field`):
    /// the arena edits it, reports edits via `EayApp::on_field_change` and Enter via
    /// `EayApp::on_field_submit`. [`on_focus`](Self::on_focus) still runs on focus.
    #[must_use]
    pub const fn field_id(mut self, id: u64) -> Self {
        self.field_id = Some(id);
        self
    }

    /// Action fired when clicking Clear.
    #[must_use]
    pub fn on_clear(mut self, action: impl Into<Action>) -> Self {
        self.on_clear = Some(action.into().id());
        self
    }

    /// Action fired when clicking Copy Log.
    #[must_use]
    pub fn on_copy(mut self, action: impl Into<Action>) -> Self {
        self.on_copy = Some(action.into().id());
        self
    }

    /// Base action ID for clicking quick-command chips (`base + idx`).
    #[must_use]
    pub fn on_quick_cmd<M: eayui_core::Message>(
        mut self,
        make: impl Fn(usize) -> M + 'static,
    ) -> Self {
        self.on_quick_cmd_base = Some(eayui_core::indexed(make));
        self
    }

    /// Applies per-instance visual overrides.
    #[must_use]
    pub const fn style(mut self, style: TerminalStyle) -> Self {
        self.style = style;
        self
    }

    /// Emits the GPU [`Terminal`] node tree into `arena`.
    #[must_use]
    pub fn build(mut self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let auto_key = self.field_id.and_then(|_| {
            crate::text_input::field_text(
                arena,
                self.field_id,
                &mut self.on_focus,
                &mut self.input,
                &mut self.focused,
                [Some(self.prompt.as_ref()), None],
                Some(|ch: char| ch != '\n'),
            )
        });
        let bound = auto_key.filter(|_| self.focused && !self.input.is_empty());
        if self.focused {
            arena.set_text_capture(true);
            arena.wants_continuous_frame = true;
        }
        let s = resolve_terminal_style(theme, self.style);
        let c = &theme.colors;

        // Traffic-light dots + title + cwd + actions
        let dots = div()
            .row()
            .items_center()
            .gap(5.0)
            .children([
                div()
                    .w(8.0)
                    .h(8.0)
                    .rounded(theme.radius.full)
                    .bg(Rgba::rgba8(239, 68, 68, 210))
                    .build(arena),
                div()
                    .w(8.0)
                    .h(8.0)
                    .rounded(theme.radius.full)
                    .bg(Rgba::rgba8(245, 158, 11, 210))
                    .build(arena),
                div()
                    .w(8.0)
                    .h(8.0)
                    .rounded(theme.radius.full)
                    .bg(Rgba::rgba8(16, 185, 129, 210))
                    .build(arena),
            ])
            .build(arena);

        let mut actions = vec![
            div()
                .px(7.0)
                .py(2.0)
                .rounded(theme.radius.sm)
                .bg(c.elevated)
                .border(BORDER_W, c.border)
                .child(text_mono(arena, self.cwd.as_ref(), c.text_muted, 10.0))
                .build(arena),
        ];
        if let Some(act) = self.on_clear {
            actions.push(
                div()
                    .px(7.0)
                    .py(2.0)
                    .rounded(theme.radius.sm)
                    .bg(c.elevated)
                    .border(BORDER_W, c.border)
                    .hover_bg(c.hover)
                    .on_click(Action::from_id(act))
                    .accessible(eayui_core::Accessible::new(
                        eayui_core::AccessRole::Button,
                        "Clear terminal",
                    ))
                    .child(text_mono(arena, "Clear", c.text_secondary, 10.0))
                    .build(arena),
            );
        }
        if let Some(act) = self.on_copy {
            actions.push(
                div()
                    .px(7.0)
                    .py(2.0)
                    .rounded(theme.radius.sm)
                    .bg(c.elevated)
                    .border(BORDER_W, c.border)
                    .hover_bg(c.hover)
                    .on_click(Action::from_id(act))
                    .accessible(eayui_core::Accessible::new(
                        eayui_core::AccessRole::Button,
                        "Copy terminal output",
                    ))
                    .child(text_mono(arena, "Copy", c.text_secondary, 10.0))
                    .build(arena),
            );
        }
        let header = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .px(12.0)
            .py(8.0)
            .bg(s.chrome_bg)
            .border_bottom(BORDER_W, s.border)
            .children([
                div()
                    .row()
                    .items_center()
                    .gap(10.0)
                    .children([dots, text_medium(arena, self.title.as_ref(), c.text, 11.5)])
                    .build(arena),
                div()
                    .row()
                    .items_center()
                    .gap(6.0)
                    .children(actions)
                    .build(arena),
            ])
            .build(arena);

        // Output lines
        let skip = if self.scroll_id.is_some() {
            0
        } else {
            self.lines.len().saturating_sub(self.max_lines)
        };
        let mut out_nodes = Vec::new();
        for line in self.lines.iter().skip(skip) {
            let fg = match line.tone {
                TerminalTone::Default => Rgba::rgba8(228, 228, 234, 240),
                TerminalTone::Command => Rgba::rgba8(250, 250, 252, 255),
                TerminalTone::Success => term_tone(theme.colors.success),
                TerminalTone::Warning => term_tone(theme.colors.warning),
                TerminalTone::Error => term_tone(theme.colors.danger),
                TerminalTone::Info => term_tone(theme.colors.info),
                TerminalTone::Muted => Rgba::rgba8(142, 142, 154, 230),
            };
            let mut parts = Vec::new();
            if let Some(ref pre) = line.prefix {
                parts.push(text_mono(
                    arena,
                    pre.as_ref(),
                    term_tone(theme.colors.success),
                    11.5,
                ));
            }
            parts.push(text_mono(arena, line.text.as_ref(), fg, 11.5));
            out_nodes.push(
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .gap(6.0)
                    .children(parts)
                    .build(arena),
            );
        }

        // Live interactive prompt row
        let caret_alpha = if self.focused {
            if arena.loop_phase(1.0) < 0.56 {
                1.0
            } else {
                0.12
            }
        } else {
            0.35
        };
        let mut prompt_parts = vec![
            text_mono(
                arena,
                self.prompt.as_ref(),
                term_tone(theme.colors.success),
                11.5,
            ),
            text_mono(
                arena,
                if self.input.is_empty() && !self.focused {
                    "Click to type a command (help, status, cargo check, clear)..."
                } else {
                    self.input.as_ref()
                },
                if self.input.is_empty() && !self.focused {
                    Rgba::rgba8(113, 113, 126, 220)
                } else {
                    Rgba::rgba8(250, 250, 252, 255)
                },
                11.5,
            ),
        ];
        if let Some(k) = bound {
            crate::text_input::bind_text(arena, theme, k, prompt_parts[1]);
        } else {
            prompt_parts.push(
                div()
                    .w(7.0)
                    .h(13.0)
                    .rounded(1.0)
                    .bg(Rgba::rgba8(250, 250, 252, (caret_alpha * 255.0) as u8))
                    .build(arena),
            );
        }
        out_nodes.push(
            div()
                .row()
                .w_full()
                .items_center()
                .gap(6.0)
                .pt(4.0)
                .children(prompt_parts)
                .build(arena),
        );

        let mut viewport = div()
            .col()
            .w_full()
            .min_h(176.0)
            .p(12.0)
            .gap(4.0)
            .bg(s.bg)
            .children(out_nodes);
        if let Some(id) = self.scroll_id {
            viewport = viewport
                .max_h(self.max_lines as f32 * TERMINAL_LINE_H + 40.0)
                .scroll_y(id);
        }
        if let Some(act) = self.on_focus {
            viewport =
                viewport
                    .on_click(Action::from_id(act))
                    .accessible(eayui_core::Accessible::new(
                        eayui_core::AccessRole::Region,
                        self.title.as_ref(),
                    ));
        }

        let mut frame_kids = vec![header, viewport.build(arena)];

        if !self.quick_commands.is_empty() {
            let chips: Vec<NodeId> = self
                .quick_commands
                .iter()
                .enumerate()
                .map(|(i, cmd)| {
                    let mut chip = div()
                        .px(8.0)
                        .py(3.0)
                        .rounded(theme.radius.sm)
                        .bg(c.elevated)
                        .border(BORDER_W, c.border)
                        .child(text_mono(arena, cmd.as_ref(), c.text_secondary, 10.0));
                    if let Some(base) = self.on_quick_cmd_base {
                        chip = chip
                            .on_click(Action::from_id(base + i as u64))
                            .accessible(eayui_core::Accessible::new(
                                eayui_core::AccessRole::Button,
                                format!("Run command: {cmd}"),
                            ))
                            .hover_bg(c.hover);
                    }
                    chip.build(arena)
                })
                .collect();
            frame_kids.push(
                div()
                    .row()
                    .wrap()
                    .w_full()
                    .items_center()
                    .gap(6.0)
                    .px(12.0)
                    .py(7.0)
                    .bg(s.chrome_bg)
                    .border_top(BORDER_W, s.border)
                    .children(
                        std::iter::once(text_mono(arena, "Run:", c.text_muted, 10.0)).chain(chips),
                    )
                    .build(arena),
            );
        }

        div()
            .col()
            .w_full()
            .clip()
            .border(BORDER_W, if self.focused { c.focus_ring } else { s.border })
            .rounded(s.radius)
            .children(frame_kids)
            .build(arena)
    }
}
