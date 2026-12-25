//! Page of one chart: a playground with its code, the other examples, then the API table.

use super::about::about;
use super::entries::{ENTRIES, G, GOALS};
use super::props::props;
use super::variant_render::variant_chart;
use super::variants::{
    Flag, Opts, flags_for, full_code, has_legend, is_viz, snippet_size, variants,
};
use super::{PLAYGROUND, SWITCH_ID};
use crate::DocsApp;
use crate::Msg;
use crate::page_msg::ChartsPageMsg;
use crate::source::Listing;
use eayui_components::{AnimatedSwitcher, Button, ButtonVariant, ControlSize, IconKind, Table};
use eayui_core::{NodeId, UiArena, div, text, text_bold, text_medium, text_no_wrap, text_semibold};

const STAGE_H: f32 = 320.0;
const EXAMPLE_H: f32 = 200.0;

/// Entrance key for the live playground. The other examples keep a fixed key.
fn anim_id(entry: usize, variant: usize, replay: u64) -> u64 {
    0x6A11_0000_0000_0000 ^ (replay << 24) ^ ((entry as u64) << 12) ^ (variant as u64)
}

fn hint(g: G, variant: usize) -> &'static str {
    match g {
        G::Treemap => "Click any cell to highlight it",
        _ if has_legend(g, variant) && !matches!(g, G::Pie | G::Ring | G::Radial) => {
            "Hover for values, click the legend to hide a series"
        }
        G::LiveLine => "Redrawn every frame",
        _ if is_viz(g) => "Hover any mark for its value",
        _ => "Hover for values, click a mark to select it",
    }
}

impl DocsApp {
    /// Filter-style pill used by the gallery toolbar and detail controls.
    pub(super) fn gallery_chip(
        &self,
        arena: &mut UiArena,
        label: &str,
        active: bool,
        action: impl Into<eayui_core::Action>,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let lbl = text_medium(
            arena,
            label,
            if active { c.text } else { c.text_muted },
            t.type_scale.caption,
        );
        let lbl = text_no_wrap(arena, lbl);
        div()
            .row()
            .items_center()
            .shrink_0()
            .px(10.0)
            .py(5.0)
            .rounded(t.radius.md)
            .bg(if active { c.elevated } else { c.canvas })
            .border(1.0, if active { c.border_strong } else { c.border })
            .hover_bg(c.hover)
            .on_click(action)
            .child(lbl)
            .build(arena)
    }

    /// Options of the playground, from the switches on the page.
    fn playground_opts(&self, i: usize, w: f32, h: f32) -> Opts {
        let cs = &self.preview.charts;
        let variant = cs.gallery_variant.min(variants(ENTRIES[i].kind).len() - 1);
        let mut o = Opts::live(w, h, variant, cs.gallery_flags_off);
        o.id = Some(anim_id(i, variant, cs.gallery_replay));
        o.hidden = cs.gallery_hidden;
        o.selected = cs.gallery_selected;
        o
    }

    /// Code of the open chart: example `slot`, or what the playground shows for [`PLAYGROUND`].
    pub(crate) fn gallery_code(&self, slot: usize) -> String {
        let Some(i) = self.preview.charts.gallery_open else {
            return String::new();
        };
        let g = ENTRIES[i].kind;
        let (w, h) = snippet_size(g);
        let o = if slot == PLAYGROUND {
            self.playground_opts(i, w, h)
        } else {
            example_opts(i, slot, w, h)
        };
        full_code(g, &o, self.code_syntax)
    }

    pub(super) fn gallery_detail(&self, arena: &mut UiArena, i: usize, width: f32) -> NodeId {
        let t = &self.theme;
        let g = ENTRIES[i].kind;
        let mut children = vec![
            self.detail_header(arena, i, width),
            self.playground(arena, i, width),
            self.code_panel(arena),
        ];
        if variants(g).len() > 1 {
            children.push(self.other_examples(arena, i, width));
        }
        let api = section_title(arena, t, "API", "The methods this chart uses.");
        let table = Table::new(["Prop", "Type", "Default", "Description"], props(g));
        let table = table.build(arena, t);
        children.push(
            div()
                .col()
                .w_full()
                .gap(t.space.md)
                .children([api, table])
                .build(arena),
        );
        let page = div()
            .col()
            .w_full()
            .gap(t.space.lg)
            .children(children)
            .build(arena);
        AnimatedSwitcher::new(SWITCH_ID + 1, i as u64, page).build(arena)
    }

    fn detail_header(&self, arena: &mut UiArena, i: usize, width: f32) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let e = &ENTRIES[i];
        let back = Button::new("All charts")
            .leading_icon(IconKind::ArrowLeft)
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(Msg::from(ChartsPageMsg::ChartsGalleryClose))
            .build(arena, t);
        let mut nav = Vec::new();
        for (to, icon) in [
            (i.checked_sub(1), IconKind::ChevronLeft),
            (
                Some(i + 1).filter(|&n| n < ENTRIES.len()),
                IconKind::ChevronRight,
            ),
        ] {
            let Some(to) = to else { continue };
            let open = Msg::from(ChartsPageMsg::ChartsGalleryOpenBase(to));
            nav.push(if width < 640.0 {
                self.pager_button(arena, icon, open, true)
            } else {
                let button = Button::new(ENTRIES[to].name);
                let button = if to < i {
                    button.leading_icon(icon)
                } else {
                    button.trailing_icon(icon)
                };
                button
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(open)
                    .build(arena, t)
            });
        }
        let nav = div()
            .row()
            .items_center()
            .gap(6.0)
            .children(nav)
            .build(arena);
        let bar = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([back, nav])
            .build(arena);
        let words = div()
            .col()
            .gap(4.0)
            .children([
                text(
                    arena,
                    GOALS[e.goal].name,
                    c.text_muted,
                    t.type_scale.caption,
                ),
                text_bold(arena, e.name, c.text, 30.0),
                text(arena, e.blurb, c.text_muted, t.type_scale.body),
            ])
            .build(arena);
        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children([bar, words])
            .build(arena)
    }

    fn playground(&self, arena: &mut UiArena, i: usize, width: f32) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let g = ENTRIES[i].kind;
        let (w, h) = match g {
            G::Sparkline => snippet_size(g),
            _ => (width - 34.0, STAGE_H),
        };
        let o = self.playground_opts(i, w, h);
        let vars = variants(g);
        let chips: Vec<NodeId> = vars
            .iter()
            .enumerate()
            .map(|(k, v)| {
                let pick = Msg::from(ChartsPageMsg::ChartsGalleryVariantBase(k));
                self.gallery_chip(arena, v.name, k == o.variant, pick)
            })
            .collect();
        let chips = div()
            .row()
            .wrap()
            .w_full()
            .gap(6.0)
            .children(chips)
            .build(arena);

        let flags = flags_for(g, o.variant);
        let has_animate = flags.contains(&Flag::Animate);
        let mut controls: Vec<NodeId> = flags
            .into_iter()
            .map(|f| {
                let on = match f {
                    Flag::Grid => o.grid,
                    Flag::Labels => o.labels,
                    Flag::Tooltip => o.tooltip,
                    Flag::Legend => o.legend,
                    Flag::Animate => o.animate,
                };
                let flip = Msg::from(ChartsPageMsg::ChartsGalleryFlagBase(f as usize));
                self.gallery_chip(arena, f.label(), on, flip)
            })
            .collect();
        if has_animate {
            controls.push(
                Button::new("Replay")
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(Msg::from(ChartsPageMsg::ChartsGalleryReplay))
                    .build(arena, t),
            );
        }
        let controls = div()
            .row()
            .wrap()
            .items_center()
            .gap(6.0)
            .children(controls)
            .build(arena);
        let caption = div()
            .col()
            .gap(2.0)
            .children([
                text_medium(arena, about(g, o.variant), c.text, t.type_scale.small),
                text(
                    arena,
                    hint(g, o.variant),
                    c.text_muted,
                    t.type_scale.caption,
                ),
            ])
            .build(arena);
        let toolbar = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(t.space.sm)
            .children([caption, controls])
            .build(arena);
        let chart = variant_chart(arena, t, g, &o);
        // Every example keeps the same height, so switching does not move the page.
        let chart = div()
            .col()
            .w_full()
            .min_h(if g == G::Sparkline {
                h + 60.0
            } else {
                STAGE_H + 60.0
            })
            .items_center()
            .justify_center()
            .child(chart)
            .build(arena);
        let stage = div()
            .col()
            .w_full()
            .gap(t.space.md)
            .p(16.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([toolbar, chart])
            .build(arena);
        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children([chips, stage])
            .build(arena)
    }

    /// The code of the playground. It changes with every switch above it.
    fn code_panel(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let title = section_title(
            arena,
            t,
            "Code",
            "Matches the chart above. Paste it into your view, the sample data is included.",
        );
        let title = div().grow(1.0).basis_0().min_w(220.0).child(title);
        let title = title.build(arena);
        let switcher = self.render_syntax_switcher(arena);
        let head = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(t.space.sm)
            .children([title, switcher])
            .build(arena);
        let code = Listing {
            full: self.gallery_code(PLAYGROUND),
            ..Listing::default()
        };
        let card = self.render_source_card(
            arena,
            SWITCH_ID,
            "chart.rs",
            &code,
            Msg::from(ChartsPageMsg::ChartsGalleryCopyBase(PLAYGROUND)),
            self.preview.charts.gallery_copied == Some(PLAYGROUND),
        );
        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children([head, card])
            .build(arena)
    }

    /// Every example that is not in the playground right now.
    fn other_examples(&self, arena: &mut UiArena, i: usize, width: f32) -> NodeId {
        let t = &self.theme;
        let g = ENTRIES[i].kind;
        let current = self
            .preview
            .charts
            .gallery_variant
            .min(variants(g).len() - 1);
        let cols: usize = if width >= 760.0 { 2 } else { 1 };
        let cell_w = (width - t.space.md * (cols - 1) as f32) / cols as f32;
        let cards = (0..variants(g).len())
            .filter(|&k| k != current)
            .map(|k| self.example_card(arena, i, k, cell_w))
            .collect();
        let title = section_title(
            arena,
            t,
            "More examples",
            "Open one to change it, or copy its code.",
        );
        let grid = self.even_rows(arena, cards, cols, 17.0);
        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children([title, grid])
            .build(arena)
    }

    fn example_card(&self, arena: &mut UiArena, i: usize, k: usize, cell_w: f32) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let g = ENTRIES[i].kind;
        let h = match g {
            G::Sparkline => snippet_size(g).1,
            _ => EXAMPLE_H,
        };
        let chart = variant_chart(arena, t, g, &example_opts(i, k, cell_w - 34.0, h));
        let stage = div()
            .col()
            .w_full()
            .grow(1.0)
            .items_center()
            .justify_center()
            .child(chart)
            .build(arena);
        let words = div()
            .col()
            .grow(1.0)
            .basis_0()
            .gap(2.0)
            .children([
                text_medium(arena, variants(g)[k].name, c.text, t.type_scale.small),
                text(arena, about(g, k), c.text_muted, t.type_scale.caption),
            ])
            .build(arena);
        let copied = self.preview.charts.gallery_copied == Some(k);
        let copy = Button::new(if copied { "Copied" } else { "Copy" })
            .leading_icon(if copied {
                IconKind::Check
            } else {
                IconKind::Copy
            })
            .variant(ButtonVariant::Ghost)
            .size(ControlSize::Sm)
            .on_click(Msg::from(ChartsPageMsg::ChartsGalleryCopyBase(k)))
            .build(arena, t);
        let open = Button::new("Open")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(Msg::from(ChartsPageMsg::ChartsGalleryTryBase(k)))
            .build(arena, t);
        let foot = div()
            .row()
            .w_full()
            .items_center()
            .gap(6.0)
            .children([words, copy, open])
            .build(arena);
        div()
            .col()
            .grow(1.0)
            .basis_0()
            .gap(t.space.md)
            .p(16.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children([stage, foot])
            .build(arena)
    }
}

fn example_opts(i: usize, k: usize, w: f32, h: f32) -> Opts {
    let mut o = Opts::preview(w, h, true);
    o.variant = k;
    o.tooltip = true;
    o.legend = has_legend(ENTRIES[i].kind, k);
    o.id = Some(anim_id(i, k, 0) ^ 0xE0);
    o
}

fn section_title(arena: &mut UiArena, t: &eayui_core::EayTheme, title: &str, sub: &str) -> NodeId {
    let c = &t.colors;
    div()
        .col()
        .w_full()
        .gap(2.0)
        .children([
            text_semibold(arena, title, c.text, 18.0),
            text(arena, sub, c.text_muted, t.type_scale.small),
        ])
        .build(arena)
}
