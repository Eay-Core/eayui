use crate::DocsApp;
use eayui_components::{
    Button, ButtonVariant, Icon, IconKind, Island, IslandAnchor, ProgressBar, ui,
};
use eayui_core::{Action, EayTheme, NodeId, UiArena, auto_toggle_action};

const KEY_PREVIEW: u64 = 0x1517_0001;
const KEY_STATUS: u64 = 0x1517_0002;
const KEY_QUEUE: u64 = 0x1517_0003;
const KEY_MORE: u64 = 0x1517_0004;

/// A build status that opens into its details. The live preview starts open.
pub(crate) fn status_island(arena: &mut UiArena, t: &EayTheme, preview: bool) -> NodeId {
    let key = if preview { KEY_PREVIEW } else { KEY_STATUS };
    let open = arena.auto_bool(key, preview);
    let c = &t.colors;

    let icon = Icon::new(IconKind::Hammer).size(14.0).color(c.accent);
    let detail = "182 of 284 crates, about a minute left";

    ui!(arena, t =>
        Island(
            Row(
                items_center,
                gap: t.space.sm,
                px: t.space.lg,
                py: t.space.sm,
                children: [
                    icon,
                    Text("Building 64%", color: c.text, size: t.type_scale.small, weight: Medium),
                ],
            ),
            Column(
                gap: t.space.md,
                p: t.space.lg,
                children: [
                    Text(
                        "Building release",
                        color: c.text,
                        size: t.type_scale.body,
                        weight: Medium,
                    ),
                    Text(detail, color: c.text_muted, size: t.type_scale.small),
                    ProgressBar(288.0, 0.64),
                    Button(
                        "Hide",
                        variant: ButtonVariant::Secondary,
                        on_click: Action::from_id(auto_toggle_action(key)),
                    ),
                ],
            ),
            id: key,
            open: open,
            width: 320.0,
            label: "Build status",
            on_toggle: Action::from_id(auto_toggle_action(key)),
        )
    )
}

impl DocsApp {
    pub(super) fn examples_island(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let status = status_island(arena, t, false);
        let status = stage(arena, status, false);
        let queue = self.queue_island(arena);
        let queue = stage(arena, queue, true);
        vec![
            self.example_frame(
                arena,
                "Compact Status",
                "Click the pill for details. Click it again while it moves and it turns back without a jump.",
                status,
            ),
            self.example_frame(
                arena,
                "Height That Changes While Open",
                "The surface follows its content up to 220 pixels and then scrolls. It belongs to the bottom edge here.",
                queue,
            ),
        ]
    }

    fn queue_island(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let open = arena.auto_bool(KEY_QUEUE, true);
        let more = arena.auto_bool(KEY_MORE, false);

        let names = [
            "holiday.mp4",
            "invoices.zip",
            "font-pack.tar",
            "podcast-12.mp3",
            "map-tiles.bin",
            "backup.sql",
            "slides.pdf",
        ];
        let shown = if more { names.len() } else { 2 };
        let mut rows: Vec<NodeId> = names[..shown]
            .iter()
            .map(|name| {
                ui!(arena, t =>
                    Container(
                        py: t.space.xs,
                        child: Text(*name, color: c.text, size: t.type_scale.small),
                    )
                )
            })
            .collect();
        let label = if more { "Show less" } else { "Show finished" };
        let button = ui!(arena, t =>
            Button(
                label,
                variant: ButtonVariant::Secondary,
                on_click: Action::from_id(auto_toggle_action(KEY_MORE)),
            )
        );
        rows.insert(0, button);

        ui!(arena, t =>
            Island(
                Container(
                    px: t.space.lg,
                    py: t.space.sm,
                    child: Text(
                        "2 downloads",
                        color: c.text,
                        size: t.type_scale.small,
                        weight: Medium,
                    ),
                ),
                Column(gap: t.space.xs, p: t.space.lg, children: [..rows]),
                id: KEY_QUEUE,
                open: open,
                width: 280.0,
                max_height: 220.0,
                anchor: IslandAnchor::Bottom,
                label: "Downloads",
                on_toggle: Action::from_id(auto_toggle_action(KEY_QUEUE)),
            )
        )
    }
}

/// Room of a fixed size with the island at one edge, so the page does not move with it.
fn stage(arena: &mut UiArena, island: NodeId, bottom: bool) -> NodeId {
    ui!(arena =>
        Row(
            w_full,
            h: 240.0,
            justify_center,
            if bottom { items_end } else { items_start },
            child: island,
        )
    )
}
