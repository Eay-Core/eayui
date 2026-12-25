//! Chart gallery: a landing page that helps to find a chart, and one page per chart with a
//! playground, its code, every example and the API.

mod about;
mod detail;
mod entries;
mod landing;
mod props;
mod props_more;
mod render_compare;
mod render_density;
mod render_dist;
mod render_flow;
mod samples;
mod variant_render;
mod variants;
mod variants_more;

use crate::DocsApp;
use eayui_components::{Icon, IconKind};
use eayui_core::{NodeId, UiArena, div, text, text_semibold};
use entries::{ENTRIES, filtered};

const PAGE_SIZE: usize = 12;
const SWITCH_ID: u64 = 0xC4A7_6A11;

/// Top of a chart's page.
pub(crate) const TOP_ANCHOR: u64 = 0xC4A7_2000;
/// Top of the list of charts.
pub(crate) const LIST_ANCHOR: u64 = 0xC4A7_2001;
/// Copy slot of the playground; the ones below it are the examples.
pub(crate) const PLAYGROUND: usize = 15;

/// Number of gallery pages for `filter` + `query` (always at least one).
pub(crate) fn gallery_page_count(filter: usize, query: &str) -> usize {
    filtered(filter, query).len().div_ceil(PAGE_SIZE).max(1)
}

impl DocsApp {
    /// Gallery tab body laid out for an available `width`.
    pub(super) fn charts_tab_gallery(&self, arena: &mut UiArena, width: f32) -> NodeId {
        match self.preview.charts.gallery_open {
            Some(i) if i < ENTRIES.len() => self.gallery_detail(arena, i, width),
            _ => self.charts_landing(arena, width),
        }
    }

    fn gallery_pager(&self, arena: &mut UiArena, page: usize, pages: usize) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let prev = self.pager_button(
            arena,
            IconKind::ChevronLeft,
            crate::Msg::Page(crate::PageMsg::Charts(
                crate::page_msg::ChartsPageMsg::ChartsGalleryPrev,
            )),
            page > 0,
        );
        let next = self.pager_button(
            arena,
            IconKind::ChevronRight,
            crate::Msg::Page(crate::PageMsg::Charts(
                crate::page_msg::ChartsPageMsg::ChartsGalleryNext,
            )),
            page + 1 < pages,
        );
        let label = div()
            .row()
            .items_center()
            .gap(4.0)
            .children([
                text(arena, "Page", c.text_muted, t.type_scale.small),
                text_semibold(arena, format!("{}", page + 1), c.text, t.type_scale.small),
                text(
                    arena,
                    format!("of {pages}"),
                    c.text_muted,
                    t.type_scale.small,
                ),
            ])
            .build(arena);
        div()
            .row()
            .w_full()
            .items_center()
            .justify_center()
            .gap(t.space.md)
            .children([prev, label, next])
            .build(arena)
    }

    fn pager_button(
        &self,
        arena: &mut UiArena,
        icon: IconKind,
        action: impl Into<eayui_core::Action>,
        enabled: bool,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let glyph = Icon::new(icon)
            .size(14.0)
            .color(if enabled {
                c.text
            } else {
                c.text_muted.with_alpha(0.5)
            })
            .build(arena, t);
        let b = div()
            .w(32.0)
            .h(32.0)
            .items_center()
            .justify_center()
            .rounded(t.radius.md)
            .border(1.0, c.border)
            .bg(c.surface)
            .child(glyph);
        if enabled {
            b.hover_bg(c.hover).on_click(action).build(arena)
        } else {
            b.build(arena)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::entries::GOALS;
    use super::*;
    use crate::code_syntax::CodeSyntax;
    use eayui_core::EayTheme;

    #[test]
    fn every_entry_should_render_as_thumbnail_and_detail() {
        let mut arena = UiArena::default();
        let theme = EayTheme::dark();
        for e in &ENTRIES {
            for (w, h, labels) in [(200.0, 80.0, false), (900.0, 320.0, true)] {
                let o = variants::Opts::preview(w, h, labels);
                variant_render::variant_chart(&mut arena, &theme, e.kind, &o);
            }
        }
    }

    #[test]
    fn every_variant_should_render_with_matching_code_and_props() {
        let mut arena = UiArena::default();
        let theme = EayTheme::dark();
        let detailed: Vec<_> = ENTRIES
            .iter()
            .filter(|e| !variants::variants(e.kind).is_empty())
            .collect();
        assert_eq!(detailed.len(), ENTRIES.len());
        for e in detailed {
            let vars = variants::variants(e.kind);
            assert!(vars.len() <= 15, "slot 15 is the playground");
            assert!(!props::props(e.kind).is_empty(), "{:?}", e.kind);
            for k in 0..vars.len() {
                assert!(!about::about(e.kind, k).is_empty(), "{:?} {k}", e.kind);
            }
            for k in 0..vars.len() {
                let has_animate = variants::flags_for(e.kind, k).contains(&variants::Flag::Animate);
                for off in [0, 0b1_1111] {
                    let mut o = variants::Opts::live(700.0, 320.0, k, off);
                    o.id = Some(k as u64);
                    o.hidden = 1;
                    o.selected = Some(1);
                    variant_render::variant_chart(&mut arena, &theme, e.kind, &o);
                    let code = variants::variant_code(e.kind, &o);
                    assert!(code.ends_with(".build(arena, theme)"), "{code}");
                    assert_eq!(
                        code.contains("animate(false)"),
                        off != 0 && has_animate,
                        "{code}"
                    );
                    for syntax in [CodeSyntax::UiMacro, CodeSyntax::Builder] {
                        let full = variants::full_code(e.kind, &o, syntax);
                        assert!(full.starts_with("use eayui_components::*;"), "{full}");
                    }
                }
            }
        }
    }

    /// Dev audit: writes a crate that uses every snippet, to compile them all:
    /// `SNIPPETS=/some/dir cargo test -p eayui-docs --lib dump_chart_snippets -- --ignored`.
    #[test]
    #[ignore = "dev audit, writes a file"]
    fn dump_chart_snippets() {
        let dir = std::env::var("SNIPPETS").expect("SNIPPETS is the folder to write to");
        let mut out = String::from(
            "#![allow(dead_code, non_snake_case)]\n\
             use eayui_core::{EayTheme, Message, NodeId, UiArena};\n\
             #[derive(Debug, Clone, PartialEq, Eq, Hash)]\nenum Msg { Pick(usize) }\n\
             impl Message for Msg {}\nstruct App { selected: usize }\nimpl App {\n",
        );
        for e in &ENTRIES {
            for k in 0..variants::variants(e.kind).len() {
                for (s, syntax) in [CodeSyntax::UiMacro, CodeSyntax::Builder]
                    .into_iter()
                    .enumerate()
                {
                    let mut o = variants::Opts::live(700.0, 320.0, k, 0);
                    // The second form also covers the switches and the clicks.
                    if s == 1 {
                        (o.hidden, o.selected) = (1, Some(1));
                        o = variants::Opts {
                            grid: false,
                            labels: false,
                            legend: false,
                            ..o
                        };
                    }
                    let code = variants::full_code(e.kind, &o, syntax);
                    out += &format!(
                        "fn s_{:?}_{k}_{s}(&self, arena: &mut UiArena, theme: &EayTheme) -> NodeId {{\n{code}\n}}\n",
                        e.kind
                    );
                }
            }
        }
        std::fs::write(format!("{dir}/lib.rs"), out + "}\n").unwrap();
    }

    #[test]
    fn filters_should_partition_entries_and_fit_open_actions() {
        let per_cat: usize = (1..=GOALS.len()).map(|f| filtered(f, "").len()).sum();
        assert_eq!(per_cat, ENTRIES.len());
        assert!(ENTRIES.len() <= 64);
        assert_eq!(gallery_page_count(0, ""), ENTRIES.len().div_ceil(PAGE_SIZE));
        assert!(filtered(0, "heatmap").len() < ENTRIES.len());
        assert!(!filtered(0, "heatmap").is_empty());
        let kinds: std::collections::HashSet<_> = ENTRIES.iter().map(|e| e.kind).collect();
        assert_eq!(kinds.len(), ENTRIES.len());
    }
}
