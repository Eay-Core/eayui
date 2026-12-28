//! Extra starter templates (`dashboard` and `chat`) for `cargo eayui new --template`.

/// Responsive analytics dashboard starter (`--template dashboard`).
pub(crate) const DASHBOARD_BODY: &str = r#"use eayui::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Msg {
    Chart(ChartKind),
    ToggleTheme,
}

impl Message for Msg {}

struct {app} {
    dark: bool,
    theme: EayTheme,
    chart_kind: ChartKind,
}

impl {app} {
    fn new() -> Self {
        Self {
            dark: true,
            theme: EayTheme::dark(),
            chart_kind: ChartKind::Bar,
        }
    }
}

impl EayApp for {app} {
    type Msg = Msg;

    fn title(&self) -> &str {
        "{app}"
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Chart(kind) => self.chart_kind = kind,
            Msg::ToggleTheme => {
                self.dark = !self.dark;
                self.theme = if self.dark {
                    EayTheme::dark()
                } else {
                    EayTheme::light()
                };
            }
        }
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let points = [
            ChartPoint::new("Mon", 42.0),
            ChartPoint::new("Tue", 68.0),
            ChartPoint::new("Wed", 55.0),
            ChartPoint::new("Thu", 91.0),
            ChartPoint::new("Fri", 78.0),
            ChartPoint::new("Sat", 64.0),
            ChartPoint::new("Sun", 85.0),
        ];

        let chart = Chart::new(points)
            .kind(self.chart_kind)
            .size(620.0, 220.0)
            .title("GPU Frame Throughput")
            .value_suffix("k")
            .show_grid(true)
            .build(arena, theme);

        ui!(arena, theme =>
            Column(
                w_full,
                h_full,
                p: theme.space.lg,
                gap: theme.space.md,
                bg: theme.colors.canvas,
                children: [
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        children: [
                            Column(
                                gap: theme.space.xs,
                                children: [
                                    Text("{app}", size: theme.type_scale.title, weight: Bold),
                                    Text("Pure Rust GPU analytics starter", color: theme.colors.text_muted),
                                ],
                            ),
                            Button(
                                if self.dark { "Light mode" } else { "Dark mode" },
                                variant: ButtonVariant::Outline,
                                on_click: Msg::ToggleTheme,
                            ),
                        ],
                    ),
                    Grid(
                        grid_cols: 3,
                        w_full,
                        gap: theme.space.md,
                        children: [
                            StatTile("Requests / min", "84.2k", tag: ("+12.4%", BadgeTone::Success)),
                            StatTile("P99 Frame", "1.4 ms", tag: ("120 FPS", BadgeTone::Accent)),
                            StatTile("Active Nodes", "1,024", tag: ("4 regions", BadgeTone::Neutral)),
                        ],
                    ),
                    Card(
                        "Throughput",
                        subtitle: "Switch between Bar, Line, and Donut modes",
                        action: Row(
                            gap: theme.space.xs,
                            children: [
                                Button(
                                    "Bar",
                                    variant: if self.chart_kind == ChartKind::Bar { ButtonVariant::Primary } else { ButtonVariant::Ghost },
                                    size: ControlSize::Sm,
                                    on_click: Msg::Chart(ChartKind::Bar),
                                ),
                                Button(
                                    "Line",
                                    variant: if self.chart_kind == ChartKind::Line { ButtonVariant::Primary } else { ButtonVariant::Ghost },
                                    size: ControlSize::Sm,
                                    on_click: Msg::Chart(ChartKind::Line),
                                ),
                                Button(
                                    "Donut",
                                    variant: if self.chart_kind == ChartKind::Donut { ButtonVariant::Primary } else { ButtonVariant::Ghost },
                                    size: ControlSize::Sm,
                                    on_click: Msg::Chart(ChartKind::Donut),
                                ),
                            ],
                        ),
                        children: [chart],
                    ),
                ],
            )
        )
    }
}
"#;

/// AI chat workspace starter (`--template chat`).
pub(crate) const CHAT_BODY: &str = r#"use eayui::prelude::*;

const SCROLL_THREAD: ScrollId = 91;

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Msg {
    Send,
    QuickPrompt(&'static str),
    ClearDraft,
    ToggleTheme,
}

impl Message for Msg {}

struct Entry {
    id: u64,
    author: &'static str,
    role: ChatRole,
    text: String,
    timestamp: &'static str,
}

struct {app} {
    dark: bool,
    theme: EayTheme,
    draft: String,
    next_id: u64,
    messages: Vec<Entry>,
}

impl {app} {
    fn new() -> Self {
        Self {
            dark: true,
            theme: EayTheme::dark(),
            draft: String::new(),
            next_id: 3,
            messages: vec![
                Entry {
                    id: 1,
                    author: "Assistant",
                    role: ChatRole::Assistant,
                    text: "Welcome to {app}! Type to compose a prompt or click a quick prompt below."
                        .into(),
                    timestamp: "Now",
                },
            ],
        }
    }

    fn push_prompt(&mut self, prompt: String) {
        let trimmed = prompt.trim();
        if trimmed.is_empty() {
            return;
        }
        let user_id = self.next_id;
        let reply_id = user_id + 1;
        self.next_id += 2;
        self.messages.push(Entry {
            id: user_id,
            author: "You",
            role: ChatRole::User,
            text: trimmed.to_string(),
            timestamp: "Now",
        });
        self.messages.push(Entry {
            id: reply_id,
            author: "Assistant",
            role: ChatRole::Assistant,
            text: format!("Echo from pure Rust GPU UI: \"{trimmed}\""),
            timestamp: "Now",
        });
    }
}

impl EayApp for {app} {
    type Msg = Msg;

    fn title(&self) -> &str {
        "{app}"
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn on_text_input(&mut self, text: &str) {
        for ch in text.chars() {
            if ch == '\x08' || ch == '\x7f' {
                self.draft.pop();
            } else if ch == '\r' || ch == '\n' {
                let prompt = std::mem::take(&mut self.draft);
                self.push_prompt(prompt);
            } else if !ch.is_control() {
                self.draft.push(ch);
            }
        }
    }

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Send => {
                let prompt = std::mem::take(&mut self.draft);
                self.push_prompt(prompt);
            }
            Msg::QuickPrompt(prompt) => self.push_prompt(prompt.to_string()),
            Msg::ClearDraft => self.draft.clear(),
            Msg::ToggleTheme => {
                self.dark = !self.dark;
                self.theme = if self.dark {
                    EayTheme::dark()
                } else {
                    EayTheme::light()
                };
            }
        }
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let composer = InputPrompt::new(self.draft.as_str(), Msg::Send)
            .placeholder("Type a message and press Enter or Send...")
            .model_badge("eayui-local")
            .build(arena, theme);

        ui!(arena, theme =>
            Column(
                w_full,
                h_full,
                p: theme.space.lg,
                gap: theme.space.md,
                bg: theme.colors.canvas,
                children: [
                    Row(
                        w_full,
                        items_center,
                        justify_between,
                        children: [
                            Row(
                                items_center,
                                gap: theme.space.sm,
                                children: [
                                    Text("{app}", size: theme.type_scale.title, weight: Bold),
                                    Badge("Chat Starter", tone: BadgeTone::Accent),
                                ],
                            ),
                            Row(
                                gap: theme.space.xs,
                                children: [
                                    Button("Clear", variant: ButtonVariant::Ghost, size: ControlSize::Sm, on_click: Msg::ClearDraft),
                                    Button(
                                        if self.dark { "Light" } else { "Dark" },
                                        variant: ButtonVariant::Outline,
                                        size: ControlSize::Sm,
                                        on_click: Msg::ToggleTheme,
                                    ),
                                ],
                            ),
                        ],
                    ),
                    Column(
                        w_full,
                        grow: 1.0,
                        min_h: 0.0,
                        clip,
                        scroll_y: SCROLL_THREAD,
                        gap: theme.space.md,
                        children: [
                            ChatMarker("Today"),
                            for entry in &self.messages {
                                ChatMessage(
                                    entry.author,
                                    entry.text.as_str(),
                                    entry.role,
                                    timestamp: entry.timestamp,
                                    id: entry.id,
                                )
                            }
                        ],
                    ),
                    Row(
                        wrap,
                        gap: theme.space.xs,
                        children: [
                            Button(
                                "Explain GPU instancing",
                                variant: ButtonVariant::Secondary,
                                size: ControlSize::Sm,
                                on_click: Msg::QuickPrompt("Explain GPU instancing in eayui"),
                            ),
                            Button(
                                "Summarize layout rules",
                                variant: ButtonVariant::Secondary,
                                size: ControlSize::Sm,
                                on_click: Msg::QuickPrompt("Summarize Flexbox layout rules"),
                            ),
                        ],
                    ),
                    composer,
                ],
            )
        )
    }
}
"#;
