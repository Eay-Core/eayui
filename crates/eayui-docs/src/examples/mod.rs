//! Scroll-down "Examples & Variants" sections for `/docs/components/<slug>`,
//! mirroring `v3.shadcn.com` per-component variant showcases in 100% Pure Rust GPU.

pub(crate) mod aspect_ratio;
mod avatar;
mod avatar_extra;
mod basic;
mod button;
mod button_group;
mod button_group_inputs;
mod calendar;
mod calendar_extra;
mod card;
mod carousel;
mod chart;
mod chart_extra;
pub(crate) mod checkbox;
mod combobox;
mod combobox_extra;
pub(crate) mod context_menu;
mod context_menu_extra;
mod data_nav;
mod data_table;
mod date_picker;
mod dialog;
mod drawer;
pub(crate) mod label;
pub(crate) mod resizable;
mod skeleton;
pub(crate) mod switch;
mod tooltip;

use crate::DocsApp;
use crate::catalog::ComponentId;
use eayui_components::Separator;
use eayui_core::{NodeId, UiArena, div, text, text_medium, text_semibold};

impl DocsApp {
    /// Builds the scrollable "Examples & Variants" showcase section for `id`.
    pub(crate) fn render_component_examples(&self, arena: &mut UiArena, id: ComponentId) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;

        let hdr = text_semibold(arena, "Examples & Variants", c.text, t.type_scale.heading);
        let sep = Separator::horizontal().build(arena, t);

        let cards = match id {
            ComponentId::Button => self.examples_button(arena),
            ComponentId::ButtonGroup => self.examples_button_group(arena),
            ComponentId::Badge => self.examples_badge(arena),
            ComponentId::AlertBanner => self.examples_alert(arena),
            ComponentId::AspectRatio => self.examples_aspect_ratio(arena),
            ComponentId::Avatar => self.examples_avatar(arena),
            ComponentId::Calendar => self.examples_calendar(arena),
            ComponentId::Checkbox => self.examples_checkbox(arena),
            ComponentId::Combobox => self.examples_combobox(arena),
            ComponentId::ContextMenu => self.examples_context_menu(arena),
            ComponentId::TextInput | ComponentId::TextArea => self.examples_inputs(arena),
            ComponentId::Card => self.examples_card(arena),
            ComponentId::Carousel => self.examples_carousel(arena),
            ComponentId::Tabs => self.examples_tabs(arena),
            ComponentId::Chart => self.examples_chart(arena),
            ComponentId::DataTable => self.examples_data_table(arena),
            ComponentId::DatePicker => self.examples_date_picker(arena),
            ComponentId::Modal | ComponentId::ModalDialog => self.examples_dialog(arena),
            ComponentId::Drawer => self.examples_drawer(arena),
            ComponentId::Label => self.examples_label(arena),
            ComponentId::Resizable => self.examples_resizable(arena),
            ComponentId::Skeleton => self.examples_skeleton(arena),
            ComponentId::Sidebar => self.examples_sidebar(arena),
            ComponentId::Switch => self.examples_switch(arena),
            ComponentId::Tooltip => self.examples_tooltip(arena),
            _ => self.examples_generic(arena),
        };

        let mut children = Vec::with_capacity(cards.len() + 2);
        children.push(hdr);
        children.push(sep);
        children.extend(cards);

        div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children(children)
            .build(arena)
    }

    pub(super) fn example_frame(
        &self,
        arena: &mut UiArena,
        title: &str,
        desc: &str,
        body: NodeId,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let stage = div()
            .row()
            .w_full()
            .items_center()
            .justify_center()
            .p(t.space.lg)
            .bg(c.canvas)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .child(body)
            .build(arena);

        div()
            .col()
            .w_full()
            .gap(t.space.xs)
            .children([
                text_medium(arena, title, c.text, t.type_scale.small),
                text(arena, desc, c.text_muted, t.type_scale.caption),
                stage,
            ])
            .build(arena)
    }
}
