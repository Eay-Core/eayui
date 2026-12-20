//! Gallery detail article: prev/next chart, an on-this-page list, a live
//! playground, then one section per example with its own chart and code.

use super::SWITCH_ID;
use super::about::about;
use super::entries::{CATEGORIES, ENTRIES};
use super::gallery_section_anchor;
use super::props::props;
use super::samples::sample_chart;
use super::variant_render::variant_chart;
use super::variants::{Flag, Opts, flags_for, has_legend, is_viz, variant_code, variants};
use crate::DocsApp;
use eayui_components::{
    AnimatedSwitcher, Button, ButtonVariant, CodeBlock, ControlSize, IconKind, Table,
};
use eayui_core::{ActionId, NodeId, UiArena, div, text, text_medium, text_no_wrap, text_semibold};

const STAGE_H: f32 = 320.0;
const EXAMPLE_H: f32 = 260.0;
/// Slot reserved for the API reference in the on-this-page list.
const API_SLOT: u64 = 15;

/// Entrance key for the live playground. Example sections keep a fixed key.
fn anim_id(entry: usize, variant: usize, replay: u64) -> u64 {
    0x6A11_0000_0000_0000 ^ (replay << 24) ^ ((entry as u64) << 12) ^ (variant as u64)
}

fn hint(g: super::entries::G, variant: usize) -> &'static str {
    match g {
        super::entries::G::Treemap => "Click any cell to highlight it",
        _ if has_legend(g, variant)
            && !matches!(
                g,
                super::entries::G::Pie | super::entries::G::Ring | super::entries::G::Radial
            ) =>
        {
            "Hover for values · click legend items to hide a series"
        }
        super::entries::G::LiveLine => "Redrawn every frame from arena.loop_phase",
        _ if is_viz(g) => "Hover any mark for its values",
        _ => "Hover for values · click a mark to select it",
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

    pub(super) fn gallery_detail(&self, arena: &mut UiArena, i: usize, width: f32) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let e = &ENTRIES[i];
        let prev = self.pager_button(
            arena,
            IconKind::ChevronLeft,
            crate::Msg::Page(crate::PageMsg::Charts(
                crate::page_msg::ChartsPageMsg::ChartsGalleryOpenBase(i.saturating_sub(1)),
            )),
            i > 0,
        );
        let next = self.pager_button(
            arena,
            IconKind::ChevronRight,
            crate::Msg::Page(crate::PageMsg::Charts(
                crate::page_msg::ChartsPageMsg::ChartsGalleryOpenBase(i + 1),
            )),
            i + 1 < ENTRIES.len(),
        );
        let heading = div()
            .col()
            .grow(1.0)
            .basis_0()
            .gap(3.0)
            .children([
                text(
                    arena,
                    format!("CHARTS  /  {}", CATEGORIES[e.cat].to_uppercase()),
                    c.text_muted,
                    t.type_scale.caption,
                ),
                text_semibold(arena, e.name, c.text, 24.0),
                text(arena, e.blurb, c.text_muted, t.type_scale.small),
            ])
            .build(arena);
        let back = Button::new("Back to gallery")
            .variant(ButtonVariant::Outline)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::from(
                crate::page_msg::ChartsPageMsg::ChartsGalleryClose,
            ))
            .build(arena, t);
        let actions = div()
            .row()
            .items_center()
            .shrink_0()
            .gap(6.0)
            .children([prev, next, back])
            .build(arena);
        let header = div()
            .row()
            .wrap()
            .w_full()
            .items_start()
            .justify_between()
            .gap(t.space.sm)
            .anchor(gallery_section_anchor(API_SLOT + 1))
            .children([heading, actions])
            .build(arena);
        let chart_w = (width - 74.0).clamp(240.0, 960.0);
        let mut children = vec![header];
        if variants(e.kind).is_empty() {
            let chart = sample_chart(arena, t, e.kind, chart_w, STAGE_H, true);
            children.push(self.detail_stage(arena, None, chart));
            children.push(CodeBlock::new(e.code).language("rust").build(arena, t));
        } else {
            children.extend(self.variant_article(arena, i, chart_w));
        }
        let card = div()
            .col()
            .w_full()
            .gap(t.space.md)
            .p(18.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children(children)
            .build(arena);
        AnimatedSwitcher::new(SWITCH_ID + 1, i as u64, card).build(arena)
    }

    /// Compact horizontal jump bar, live playground, example sections, then the API table.
    fn variant_article(&self, arena: &mut UiArena, i: usize, chart_w: f32) -> Vec<NodeId> {
        let t = &self.theme;
        let g = ENTRIES[i].kind;
        let vars = variants(g);
        let mut out = vec![self.on_this_page(arena, g)];
        out.extend(self.playground(arena, i, chart_w));
        for (k, v) in vars.iter().enumerate() {
            out.push(self.example_section(arena, i, k, v.name, about(g, k), chart_w));
        }
        out.push(
            div()
                .col()
                .w_full()
                .anchor(gallery_section_anchor(API_SLOT))
                .child(section_title(
                    arena,
                    t,
                    "API reference",
                    "Builder methods used by this chart.",
                ))
                .build(arena),
        );
        out.push(Table::new(["Prop", "Type", "Default", "Description"], props(g)).build(arena, t));
        out
    }

    fn on_this_page(&self, arena: &mut UiArena, g: super::entries::G) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let vars = variants(g);
        let mut links: Vec<NodeId> = vars
            .iter()
            .enumerate()
            .map(|(k, v)| {
                self.toc_row(
                    arena,
                    v.name,
                    crate::Msg::Page(crate::PageMsg::Charts(
                        crate::page_msg::ChartsPageMsg::ChartsGalleryTocBase(
                            (k as ActionId) as usize,
                        ),
                    )),
                )
            })
            .collect();
        links.push(self.toc_row(
            arena,
            "API reference",
            crate::Msg::Page(crate::PageMsg::Charts(
                crate::page_msg::ChartsPageMsg::ChartsGalleryTocBase(
                    (API_SLOT as ActionId) as usize,
                ),
            )),
        ));
        let lbl = text(arena, "ON THIS PAGE", c.text_muted, t.type_scale.caption);
        let lbl = text_no_wrap(arena, lbl);
        let count = text_medium(
            arena,
            format!("{}", links.len()),
            c.text,
            t.type_scale.caption,
        );
        let count = text_no_wrap(arena, count);
        let meta = div()
            .row()
            .items_center()
            .shrink_0()
            .gap(6.0)
            .pr(4.0)
            .children([lbl, count, div().w(1.0).h(12.0).bg(c.border).build(arena)])
            .build(arena);
        let strip = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .gap(4.0)
            .children(std::iter::once(meta).chain(links))
            .build(arena);
        div()
            .col()
            .w_full()
            .gap(10.0)
            .children([strip, div().w_full().h(1.0).bg(c.border).build(arena)])
            .build(arena)
    }

    fn toc_row(
        &self,
        arena: &mut UiArena,
        label: &str,
        action: impl Into<eayui_core::Action>,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let txt = text(arena, label, c.text_muted, t.type_scale.caption);
        let txt = text_no_wrap(arena, txt);
        div()
            .row()
            .items_center()
            .shrink_0()
            .px(8.0)
            .py(4.0)
            .rounded(t.radius.sm)
            .hover_bg(c.hover)
            .on_click(action)
            .child(txt)
            .build(arena)
    }

    fn playground(&self, arena: &mut UiArena, i: usize, chart_w: f32) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let cs = &self.preview.charts;
        let g = ENTRIES[i].kind;
        let vars = variants(g);
        let variant = cs.gallery_variant.min(vars.len() - 1);
        let chips: Vec<NodeId> = vars
            .iter()
            .enumerate()
            .map(|(k, v)| {
                self.gallery_chip(
                    arena,
                    v.name,
                    k == variant,
                    crate::Msg::Page(crate::PageMsg::Charts(
                        crate::page_msg::ChartsPageMsg::ChartsGalleryVariantBase(
                            (k as ActionId) as usize,
                        ),
                    )),
                )
            })
            .collect();
        let mut o = Opts::live(chart_w, STAGE_H, variant, cs.gallery_flags_off);
        o.id = Some(anim_id(i, variant, cs.gallery_replay));
        o.hidden = cs.gallery_hidden;
        o.selected = cs.gallery_selected;
        let chart = variant_chart(arena, t, g, &o);
        let flags = flags_for(g, variant);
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
                self.gallery_chip(
                    arena,
                    f.label(),
                    on,
                    crate::Msg::Page(crate::PageMsg::Charts(
                        crate::page_msg::ChartsPageMsg::ChartsGalleryFlagBase(
                            (f as ActionId) as usize,
                        ),
                    )),
                )
            })
            .collect();
        if has_animate {
            controls.push(
                Button::new("Replay")
                    .variant(ButtonVariant::Outline)
                    .size(ControlSize::Sm)
                    .on_click(crate::Msg::from(
                        crate::page_msg::ChartsPageMsg::ChartsGalleryReplay,
                    ))
                    .build(arena, t),
            );
        }
        let caption = div()
            .col()
            .gap(2.0)
            .children([
                text_medium(arena, vars[variant].name, c.text, t.type_scale.small),
                text(arena, hint(g, variant), c.text_muted, t.type_scale.caption),
            ])
            .build(arena);
        let toolbar = div()
            .row()
            .wrap()
            .w_full()
            .items_center()
            .justify_between()
            .gap(t.space.sm)
            .children([
                caption,
                div()
                    .row()
                    .wrap()
                    .items_center()
                    .gap(6.0)
                    .children(controls)
                    .build(arena),
            ])
            .build(arena);
        vec![
            section_title(
                arena,
                t,
                "Try it",
                "Switch the example, then toggle props. The code below matches the stage.",
            ),
            div()
                .row()
                .wrap()
                .w_full()
                .gap(6.0)
                .children(chips)
                .build(arena),
            self.detail_stage(arena, Some(toolbar), chart),
            CodeBlock::new(variant_code(g, &o))
                .language("rust")
                .build(arena, t),
        ]
    }

    fn example_section(
        &self,
        arena: &mut UiArena,
        i: usize,
        k: usize,
        name: &str,
        blurb: &str,
        chart_w: f32,
    ) -> NodeId {
        let t = &self.theme;
        let g = ENTRIES[i].kind;
        let mut o = Opts::preview(chart_w, EXAMPLE_H, true);
        o.variant = k;
        o.tooltip = true;
        o.legend = has_legend(g, k);
        o.id = Some(anim_id(i, k, 0) ^ 0xE0);
        let chart = variant_chart(arena, t, g, &o);
        div()
            .col()
            .w_full()
            .gap(t.space.sm)
            .anchor(gallery_section_anchor(k as u64))
            .children([
                section_title(arena, t, name, blurb),
                self.detail_stage(arena, None, chart),
                CodeBlock::new(variant_code(g, &o))
                    .language("rust")
                    .build(arena, t),
            ])
            .build(arena)
    }

    fn detail_stage(&self, arena: &mut UiArena, toolbar: Option<NodeId>, chart: NodeId) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let chart = div()
            .col()
            .w_full()
            .items_center()
            .child(chart)
            .build(arena);
        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .p(16.0)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.lg)
            .children(toolbar.into_iter().chain([chart]))
            .build(arena)
    }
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
