//! Background-task example: loads data off the UI thread with `AppHandle::run` and shows a
//! `Spinner` while waiting. A reload replaces the one before, and a panic ends the loading state.

use eayui_components::{Badge, BadgeTone, Button, ButtonVariant, Card, Spinner, ui};
use eayui_core::{AppHandle, EayApp, EayTheme, Message, NodeId, Result, UiArena, run_app};
use std::time::Duration;

#[derive(Clone, PartialEq, Eq, Hash)]
enum Msg {
    Reload,
    Loaded(Vec<String>),
    Failed(String),
}

impl Message for Msg {}

enum LoadState {
    Loading,
    Ready(Vec<String>),
    Failed(String),
}

struct AsyncLoaderApp {
    theme: EayTheme,
    handle: Option<AppHandle>,
    state: LoadState,
    loads: usize,
}

impl AsyncLoaderApp {
    fn new() -> Self {
        Self {
            theme: EayTheme::dark(),
            handle: None,
            state: LoadState::Loading,
            loads: 0,
        }
    }

    fn start_load(&mut self) {
        let Some(handle) = &self.handle else {
            return;
        };
        self.state = LoadState::Loading;
        self.loads += 1;
        let round = self.loads;
        let work = handle.run(
            move |_| {
                // Simulates a network request or file scan off the UI thread.
                std::thread::sleep(Duration::from_millis(1200));
                assert!(
                    !round.is_multiple_of(4),
                    "Batch #{round} was lost on the way"
                );
                vec![
                    format!("Batch #{round} — Event-loop wake via AppHandle"),
                    format!("Batch #{round} — Zero polling on the UI thread"),
                    format!("Batch #{round} — Typed Msg delivered to EayApp::update"),
                ]
            },
            |result| match result {
                Ok(items) => Msg::Loaded(items),
                Err(panicked) => Msg::Failed(panicked.message),
            },
        );
        handle.replace("load", work);
    }
}

impl EayApp for AsyncLoaderApp {
    type Msg = Msg;

    fn title(&self) -> &str {
        "eayui — Async Loader"
    }

    fn theme(&self) -> &EayTheme {
        &self.theme
    }

    fn on_start(&mut self, handle: AppHandle) {
        self.handle = Some(handle);
        self.start_load();
    }

    fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Reload => self.start_load(),
            Msg::Loaded(items) => self.state = LoadState::Ready(items),
            Msg::Failed(why) => self.state = LoadState::Failed(why),
        }
    }

    fn view(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {
        let (badge, tone) = match self.state {
            LoadState::Loading => ("Loading", BadgeTone::Warning),
            LoadState::Ready(_) => ("Ready", BadgeTone::Success),
            LoadState::Failed(_) => ("Failed", BadgeTone::Danger),
        };
        ui!(arena, theme =>
            Column(
                w_full,
                h_full,
                items_center,
                justify_center,
                p: theme.space.lg,
                bg: theme.colors.canvas,
                children: [
                    Container(
                        w: 460.0,
                        child: Card(
                            "Background Loader",
                            subtitle: "Runs off the UI thread and wakes the loop via AppHandle",
                            children: [
                                Row(
                                    justify_between,
                                    items_center,
                                    children: [
                                        Badge(badge, tone: tone),
                                        Button(
                                            "Reload",
                                            variant: ButtonVariant::Primary,
                                            on_click: Msg::Reload,
                                        ),
                                    ],
                                ),
                                match &self.state {
                                    LoadState::Loading => Row(
                                        gap: theme.space.sm,
                                        items_center,
                                        p: theme.space.md,
                                        children: [
                                            Spinner(size: 20.0),
                                            Text(
                                                "Fetching data on a background thread...",
                                                color: theme.colors.text_muted,
                                                size: theme.type_scale.small,
                                            ),
                                        ],
                                    ),
                                    LoadState::Failed(why) => Text(
                                        why.as_str(),
                                        color: theme.colors.danger,
                                        size: theme.type_scale.small,
                                    ),
                                    LoadState::Ready(items) => Column(
                                        gap: theme.space.xs,
                                        children: [
                                            for item in items {
                                                Text(
                                                    item.as_str(),
                                                    color: theme.colors.text,
                                                    size: theme.type_scale.small,
                                                )
                                            },
                                        ],
                                    ),
                                },
                            ],
                        ),
                    ),
                ],
            )
        )
    }
}

fn main() -> Result<()> {
    run_app(AsyncLoaderApp::new())
}
