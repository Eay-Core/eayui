use crate::DocsApp;
use eayui_components::{Button, ButtonVariant, Icon, IconKind, Island, IslandAnchor, ProgressBar};
use eayui_core::{Action, EayTheme, NodeId, UiArena, auto_toggle_action, div, text, text_medium};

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
    let icon = icon.build(arena, t);
    let title = text_medium(arena, "Building 64%", c.text, t.type_scale.small);
    let pill = div()
        .row()
        .items_center()
        .gap(t.space.sm)
        .px(t.space.lg)
        .py(t.space.sm)
        .children([icon, title])
        .build(arena);

    let title = text_medium(arena, "Building release", c.text, t.type_scale.body);
    let detail = "182 of 284 crates, about a minute left";
    let detail = text(arena, detail, c.text_muted, t.type_scale.small);
    let bar = ProgressBar::new(288.0, 0.64).build(arena, t);
    let close = Button::new("Hide")
        .variant(ButtonVariant::Secondary)
        .on_click(Action::from_id(auto_toggle_action(key)))
        .build(arena, t);
    let panel = div()
        .col()
        .gap(t.space.md)
        .p(t.space.lg)
        .children([title, detail, bar, close])
        .build(arena);

    Island::new(pill, panel)
        .id(key)
        .open(open)
        .width(320.0)
        .label("Build status")
        .on_toggle(Action::from_id(auto_toggle_action(key)))
        .build(arena, t)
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

        let pill = text_medium(arena, "2 downloads", c.text, t.type_scale.small);
        let pill = div().px(t.space.lg).py(t.space.sm).child(pill).build(arena);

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
                let name = text(arena, *name, c.text, t.type_scale.small);
                div().py(t.space.xs).child(name).build(arena)
            })
            .collect();
        let label = if more { "Show less" } else { "Show finished" };
        let button = Button::new(label)
            .variant(ButtonVariant::Secondary)
            .on_click(Action::from_id(auto_toggle_action(KEY_MORE)))
            .build(arena, t);
        rows.insert(0, button);
        let panel = div()
            .col()
            .gap(t.space.xs)
            .p(t.space.lg)
            .children(rows)
            .build(arena);

        Island::new(pill, panel)
            .id(KEY_QUEUE)
            .open(open)
            .width(280.0)
            .max_height(220.0)
            .anchor(IslandAnchor::Bottom)
            .label("Downloads")
            .on_toggle(Action::from_id(auto_toggle_action(KEY_QUEUE)))
            .build(arena, t)
    }
}

/// Room of a fixed size with the island at one edge, so the page does not move with it.
fn stage(arena: &mut UiArena, island: NodeId, bottom: bool) -> NodeId {
    let stage = div().row().w_full().h(240.0).justify_center();
    let stage = if bottom {
        stage.items_end()
    } else {
        stage.items_start()
    };
    stage.child(island).build(arena)
}
