//! Home masonry cards for the newest components: authoring inputs, agent trace,
//! QR share, waveform audio player, and a live formula spreadsheet.

use crate::DocsApp;
use eayui_components::{
    Attachment, AttachmentState, AudioPlayer, Badge, BadgeTone, Button, ButtonSize, ButtonVariant,
    ChainOfThought, ChainStep, ChainStepStatus, ChatMarker, ChatMessage, ChatRole, CurrencyInput,
    IconKind, InputPrompt, PasswordInput, PhoneInput, QrCode, Spreadsheet,
};
use eayui_core::{NodeId, Rgba, UiArena, div};

const KEY: u64 = 0x484F_4E45_5700_0000;
const TRACK_SECS: f32 = 214.0;
const AGENT_STEPS: [&str; 4] = [
    "Read crates/eayui-components/src/lib.rs",
    "Planned 3 edits across 2 files",
    "cargo test -p eayui-components (174 passed)",
    "Opened PR #128 · ready for review",
];

impl DocsApp {
    pub(super) fn render_home_signup_card(&self, arena: &mut UiArena, tint: Rgba) -> NodeId {
        let t = &self.theme;
        let hdr = self.new_card_header(arena, "Secure sign-up", "inputs");
        let pw = PasswordInput::new("Rust#GPU-2026")
            .label("Password")
            .show_rules(true)
            .build(arena, t);
        let phone = PhoneInput::new("8123", 0)
            .label("Phone")
            .invalid(true)
            .build(arena, t);
        let money = CurrencyInput::new("1250000", 1)
            .label("Monthly budget")
            .build(arena, t);
        self.studio_card(arena, tint, true, vec![hdr, pw, phone, money])
    }

    pub(super) fn render_home_agent_card(&self, arena: &mut UiArena, tint: Rgba) -> NodeId {
        let t = &self.theme;
        let hdr = self.new_card_header(arena, "Agent trace", "ai");
        // Steps tick forward on a loop so the trace always looks alive.
        let done = (arena.loop_phase(9.0) * (AGENT_STEPS.len() + 1) as f32) as usize;
        let mut trace = ChainOfThought::new(if done >= AGENT_STEPS.len() {
            "Shipped the fix in 4 steps"
        } else {
            "Working on issue #127…"
        })
        .id(KEY ^ 1)
        .open(true);
        // Every step is always listed (pending ones dimmed) so the card height never changes.
        for (i, step) in AGENT_STEPS.iter().enumerate() {
            let status = match i.cmp(&done) {
                std::cmp::Ordering::Less => ChainStepStatus::Done,
                std::cmp::Ordering::Equal => ChainStepStatus::Running,
                std::cmp::Ordering::Greater => ChainStepStatus::Pending,
            };
            trace = trace.step(ChainStep::new(*step).status(status));
        }
        let trace = trace.build(arena, t);
        let files = [
            Attachment::new("spec.pdf")
                .meta("2.4 MB")
                .icon(IconKind::File),
            Attachment::new("build.log")
                .meta("Uploading…")
                .icon(IconKind::File)
                .state(AttachmentState::Uploading),
        ]
        .map(|a| a.build(arena, t));
        let files = div().row().w_full().gap(8.0).children(files).build(arena);
        self.studio_card(arena, tint, false, vec![hdr, trace, files])
    }

    pub(super) fn render_home_chat_card(&self, arena: &mut UiArena, tint: Rgba) -> NodeId {
        let t = &self.theme;
        let open = Button::new("AI components")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Xs)
            .on_click(crate::Msg::Nav(crate::Nav::Ai))
            .build(arena, t);
        let hdr = self.home_card_header(arena, "AI assistant", open);
        let marker = ChatMarker::new("Today").build(arena, t);
        let ask = ChatMessage::new(
            "You",
            "Why does my list stutter when I scroll?",
            ChatRole::User,
        )
        .timestamp("09:41")
        .build(arena, t);
        let reply = ChatMessage::new(
            "eay agent",
            "You rebuild 10k rows every frame. Swap it for VirtualList so only visible rows are built.",
            ChatRole::Assistant,
        )
        .timestamp("09:41")
        .build(arena, t);
        let prompt = InputPrompt::new("", crate::Msg::Nav(crate::Nav::Ai))
            .placeholder("Ask about your UI…")
            .model_badge("eay-agent")
            .build(arena, t);
        self.studio_card(arena, tint, false, vec![hdr, marker, ask, reply, prompt])
    }

    pub(super) fn render_home_qr_card(
        &self,
        arena: &mut UiArena,
        tint: Rgba,
        col_w: f32,
    ) -> NodeId {
        let t = &self.theme;
        let hdr = self.new_card_header(arena, "Share", "media");
        let qr = QrCode::new("https://eay-core.github.io/eayui/")
            .size((col_w - 120.0).clamp(120.0, 168.0))
            .rounded_modules(true)
            .label("eayui docs")
            .caption("Scan to open on your phone")
            .build(arena, t);
        let center = div().col().w_full().items_center().child(qr).build(arena);
        self.studio_card(arena, tint, false, vec![hdr, center])
    }

    pub(super) fn render_home_audio_card(
        &self,
        arena: &mut UiArena,
        tint: Rgba,
        col_w: f32,
    ) -> NodeId {
        let t = &self.theme;
        let hdr = self.new_card_header(arena, "Now playing", "media");
        let pos = arena.loop_phase(TRACK_SECS) * TRACK_SECS;
        let peaks = (0..56).map(|i| {
            let x = i as f32 * 0.37;
            (0.35 + 0.4 * x.sin().abs() + 0.25 * (x * 2.3).cos().abs()).min(1.0)
        });
        let player = AudioPlayer::new("Frame Budget (Live Mix)", TRACK_SECS)
            .artist("The Shaders")
            .badge("FLAC")
            .playing(true)
            .current_secs(pos)
            .peaks(peaks)
            .width(col_w - 40.0)
            .build(arena, t);
        self.studio_card(arena, tint, false, vec![hdr, player])
    }

    pub(super) fn render_home_sheet_card(
        &self,
        arena: &mut UiArena,
        tint: Rgba,
        col_w: f32,
    ) -> NodeId {
        let t = &self.theme;
        let hdr = self.new_card_header(arena, "Formula grid", "spatial");
        let rows: Vec<Vec<String>> = [
            ["Region", "Q1", "Q2", "Total"],
            ["APAC", "1200", "1640", "=SUM(B2:C2)"],
            ["EMEA", "980", "1310", "=SUM(B3:C3)"],
            ["AMER", "1530", "1720", "=SUM(B4:C4)"],
            ["Avg", "=AVG(B2:B4)", "=AVG(C2:C4)", "=SUM(D2:D4)"],
        ]
        .iter()
        .map(|r| r.iter().map(|s| (*s).to_string()).collect())
        .collect();
        let sheet = Spreadsheet::new(&rows)
            .active_cell(4, 3)
            .col_width(((col_w - 90.0) / 4.0).max(56.0))
            .scroll_x_id(KEY ^ 2)
            .build(arena, t);
        self.studio_card(arena, tint, false, vec![hdr, sheet])
    }
}

impl DocsApp {
    /// Card header with a small neutral category tag on the right.
    fn new_card_header(&self, arena: &mut UiArena, title: &str, tag: &str) -> NodeId {
        let tag = Badge::new(tag)
            .tone(BadgeTone::Neutral)
            .build(arena, &self.theme);
        self.home_card_header(arena, title, tag)
    }
}
