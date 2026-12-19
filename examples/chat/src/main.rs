//! Pure Rust GPU AI chat workspace showcasing `ChatMessage`, `ChatMarker`,
//! `Attachment`, `InputPrompt`, and `Typeset` Markdown prose rendering.
//!
//! ```bash
//! cargo run -p eayui-chat
//! ```

use eayui_components::{
    AppShell, Attachment, Badge, BadgeTone, Button, ButtonVariant, Card, ChatMarker, ChatMessage,
    ChatRole, ControlSize, IconKind, InputPrompt, Navbar, Sidebar, SidebarGroup, SidebarItem,
    Typeset, UserTile, ui,
};
use eayui_core::{EayApp, EayTheme, NodeId, Result, ScrollId, UiArena, run_app};
use winit::keyboard::{ModifiersState, NamedKey};

const SCROLL_THREAD: ScrollId = 91;
/// Everything that can happen in this app.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Msg {
    /// Open the conversation at this index.
    Thread(usize),
    ToggleTheme,
    Send,
    ToggleAttachment,
    RemoveAttachment,
}

// This app has its own `Message` (a chat message), so the trait is named in full.
impl eayui_core::Message for Msg {}

struct Message {
    id: u64,
    author: &'static str,
    role: ChatRole,
    text: String,
    timestamp: &'static str,
}

struct ChatApp {
    thread: usize,
    dark: bool,
    theme: EayTheme,
    draft: String,
    attached: bool,
    next_id: u64,
    messages: Vec<Message>,
}

impl ChatApp {
    fn new() -> Self {
        Self {
            thread: 0,
            dark: true,
            theme: EayTheme::dark(),
            draft: String::new(),
            attached: true,
            next_id: 10,
            messages: vec![
                Message {
                    id: 1,
                    author: "Ada",
                    role: ChatRole::User,
                    text: "Can we render gradients, shadows, and rounded rects in one draw pass?"
                        .into(),
                    timestamp: "09:30",
                },
                Message {
                    id: 2,
                    author: "eayui AI",
                    role: ChatRole::Assistant,
                    text: "Yes! eayui batches all SDF shapes into instanced GPU buffers and interleaves glyph passes by z-layer — 120 FPS with 0% idle CPU."
                        .into(),
                    timestamp: "09:30",
                },
            ],
        }
    }

    fn send_draft(&mut self) {
        let trimmed = self.draft.trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        let user_id = self.next_id;
        self.next_id += 1;
        self.messages.push(Message {
            id: user_id,
            author: "Ada",
            role: ChatRole::User,
            text: trimmed.clone(),
            timestamp: "now",
        });
        let reply_id = self.next_id;
        self.next_id += 1;
        self.messages.push(Message {
            id: reply_id,
            author: "eayui AI",
            role: ChatRole::Assistant,
            text: format!(
                "Received \"{trimmed}\". Everything here is rendered natively on the GPU via `eayui-core` + `eayui-components`."
            ),
            timestamp: "now",
        });
        self.draft.clear();
        self.attached = false;
    }
}

impl EayApp for ChatApp {
    type Msg = Msg;

    fn title(&self) -> &str {
        "eayui — AI Chat Workspace"
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Thread(index) => self.thread = index,
            Msg::ToggleTheme => {
                self.dark = !self.dark;
                self.theme = if self.dark {
                    EayTheme::dark()
                } else {
                    EayTheme::light()
                };
            }
            Msg::Send => self.send_draft(),
            Msg::ToggleAttachment => self.attached = !self.attached,
            Msg::RemoveAttachment => self.attached = false,
        }
    }

    fn on_text_input(&mut self, text: &str) {
        self.draft.push_str(text);
    }

    fn on_key_named(&mut self, key: NamedKey, _modifiers: ModifiersState) {
        match key {
            NamedKey::Backspace => {
                self.draft.pop();
            }
            NamedKey::Enter => self.send_draft(),
            NamedKey::Escape => self.draft.clear(),
            _ => {}
        }
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let t = theme;

        let notes = Typeset::markdown(
            "### Release v0.14.0 Highlights\n\n- **106+ GPU widgets** with `ui!` macro DSL.\n- Universal `BoxDecoration` gradients, shadows, and blur.\n- Zero webview — runs identically on native desktop and WASM.",
        )
        .build(arena, t);

        // InputPrompt attachments stay Builder (chip NodeIds).
        let mut prompt = InputPrompt::new(self.draft.as_str(), Msg::Send)
            .placeholder("Type anywhere and press Enter to send...")
            .model_badge("eayui-local")
            .on_attach(Msg::ToggleAttachment);
        if self.attached {
            let chip = Attachment::new("shader.wgsl")
                .meta("14 KB")
                .on_remove(Msg::RemoveAttachment)
                .build(arena, t);
            prompt = prompt.attachments([chip]);
        }
        let composer = prompt.build(arena, t);

        let body = ui!(arena, t =>
            Column(
                w_full,
                h_full,
                gap: t.space.md,
                children: [
                    Column(
                        w_full,
                        grow: 1.0,
                        min_h: 0.0,
                        clip,
                        scroll_y: SCROLL_THREAD,
                        gap: t.space.md,
                        children: [
                            ChatMarker("Today"),
                            if self.thread == 1 {
                                Card(
                                    "Pinned Context",
                                    subtitle: "Rendered natively with Typeset Markdown",
                                    children: [notes],
                                )
                            } else {
                                for msg in &self.messages {
                                    ChatMessage(
                                        msg.author,
                                        msg.text.as_str(),
                                        msg.role,
                                        timestamp: msg.timestamp,
                                        id: msg.id,
                                    )
                                }
                            }
                        ],
                    ),
                    composer,
                ],
            )
        );

        ui!(arena, t =>
            AppShell(
                Sidebar(
                    [
                        SidebarGroup::new(
                            "Threads",
                            [
                                SidebarItem::new("WGSL Shaders", self.thread == 0, Msg::Thread(0))
                                    .icon(IconKind::Sparkles),
                                SidebarItem::new("Release Notes", self.thread == 1, Msg::Thread(1))
                                    .icon(IconKind::File),
                            ],
                        ),
                    ],
                    width: 200.0,
                    header: UserTile("Ada Lovelace", subtitle: "Workspace AI"),
                ),
                Navbar(
                    left: [Text(if self.thread == 0 { "WGSL Shaders" } else { "Release Notes" }, weight: SemiBold)],
                    right: [
                        Badge("Interactive", tone: BadgeTone::Accent),
                        Button(
                            if self.dark { "Light" } else { "Dark" },
                            variant: ButtonVariant::Ghost,
                            size: ControlSize::Sm,
                            on_click: Msg::ToggleTheme,
                        ),
                    ],
                ),
                body,
            )
        )
    }
}

fn main() -> Result<()> {
    run_app(ChatApp::new())
}
