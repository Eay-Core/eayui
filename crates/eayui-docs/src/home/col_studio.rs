//! Home Bento Row 2 Right: Interactive Daily Focus Checklist with live TextInput.

use crate::{DocsApp, FocusedField};
use eayui_components::{
    Button, ButtonSize, ButtonVariant, Checkbox, CheckboxState, Easing, ProgressBar, TextInput,
};
use eayui_core::{ActionId, NodeId, Rgba, UiArena, div, text_mono, text_semibold};

impl DocsApp {
    /// Row 2 Right: Interactive checklist with progress bar, unboxed category tags, and live input.
    pub(super) fn render_home_focus_tasks_card(
        &self,
        arena: &mut UiArena,
        tint: Rgba,
        bar_w: f32,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let h = &self.home;

        let done = h.tasks.iter().filter(|(_, _, ok)| *ok).count();
        let total = h.tasks.len().max(1);
        let pct = done as f32 / total as f32;

        let hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                text_semibold(arena, "Daily Sprint Checklist", c.text, 14.0),
                text_mono(arena, format!("{done}/{total} done"), c.text_muted, 11.0),
            ])
            .build(arena);

        let pct = arena.animate_tween(0x484F_5441_534B_0000, pct, 0.35, Easing::EaseOut);
        let meter = ProgressBar::new(bar_w.clamp(200.0, 340.0), pct).build(arena, t);

        let mut rows = Vec::with_capacity(h.tasks.len());
        for (i, (label, tag, ok)) in h.tasks.iter().enumerate() {
            let st = if *ok {
                CheckboxState::Checked
            } else {
                CheckboxState::Unchecked
            };
            let cb = Checkbox::new(st)
                .label(label.as_str())
                .on_click(crate::Msg::from(
                    crate::page_msg::HomePageMsg::HomeTaskToggleBase((i as ActionId) as usize),
                ))
                .build(arena, t);
            let cat_txt = text_mono(
                arena,
                *tag,
                if *ok { c.success } else { c.text_muted },
                10.5,
            );
            rows.push(
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(6.0)
                    .py(4.0)
                    .children([cb, cat_txt])
                    .build(arena),
            );
        }
        let list = div().col().w_full().gap(2.0).children(rows).build(arena);

        let focused = self.focused_field == Some(FocusedField::HomeGoalName);
        let input = div()
            .col()
            .grow(1.0)
            .basis_0()
            .min_w(0.0)
            .child(
                TextInput::new(h.goal_name.as_str())
                    .placeholder("Add task and press Enter...")
                    .focused(focused)
                    .field_id(crate::fields_bridge::fid(crate::FocusedField::HomeGoalName))
                    .on_click(crate::Msg::from(
                        crate::page_msg::HomePageMsg::HomeGoalNameFocus,
                    ))
                    .build(arena, t),
            )
            .build(arena);
        let add_btn = Button::new("Add")
            .variant(ButtonVariant::Secondary)
            .size(ButtonSize::Xs)
            .on_click(crate::Msg::from(
                crate::page_msg::HomePageMsg::HomeGoalCreate,
            ))
            .build(arena, t);
        let add_row = div()
            .row()
            .w_full()
            .items_center()
            .gap(6.0)
            .children([input, add_btn])
            .build(arena);

        self.studio_card(arena, tint, false, vec![hdr, meter, list, add_row])
    }
}
