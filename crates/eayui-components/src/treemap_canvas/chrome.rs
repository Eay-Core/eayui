//! Header toolbar, colour-keyed legend strip, and live inspector bar for [`super::TreemapCanvas`].

use super::{TreemapCanvas, TreemapPattern, format_weight, tone_base_color};
use crate::BORDER_W;
use eayui_core::Action;
use eayui_core::{
    ActionId, CursorStyle, EayTheme, NodeId, UiArena, div, text, text_medium, text_mono,
    text_semibold,
};

impl<'a> TreemapCanvas<'a> {
    pub(super) fn build_header(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        title: &str,
        total: f64,
    ) -> NodeId {
        let c = &theme.colors;
        let mut left = div()
            .col()
            .gap(2.0)
            .child(text_semibold(arena, title, c.text, 13.0));
        if let Some(ref sub) = self.subtitle {
            left = left.child(text(arena, sub.as_ref(), c.text_muted, 11.0));
        }

        let mut controls = Vec::new();
        if let Some(base) = self.on_pattern_base {
            for (idx, pat) in TreemapPattern::ALL.iter().enumerate() {
                let active = self.pattern == *pat;
                controls.push(
                    div()
                        .px(7.0)
                        .py(3.0)
                        .rounded(theme.radius.sm)
                        .bg(if active { c.accent } else { c.canvas })
                        .hover_bg(if active { c.accent } else { c.hover })
                        .border(BORDER_W, if active { c.accent } else { c.border })
                        .on_click(Action::from_id(base + idx as ActionId))
                        .accessible(
                            eayui_core::Accessible::new(
                                eayui_core::AccessRole::Button,
                                format!("Pattern: {}", pat.label()),
                            )
                            .selected(active),
                        )
                        .cursor(CursorStyle::Pointer)
                        .child(text_medium(
                            arena,
                            pat.label(),
                            if active { c.on_accent } else { c.text_muted },
                            10.0,
                        ))
                        .build(arena),
                );
            }
        }
        if let Some(replay_act) = self.on_replay {
            controls.push(
                div()
                    .px(8.0)
                    .py(3.0)
                    .rounded(theme.radius.sm)
                    .bg(c.accent.with_alpha(0.14))
                    .hover_bg(c.accent.with_alpha(0.24))
                    .border(BORDER_W, c.accent.with_alpha(0.45))
                    .on_click(Action::from_id(replay_act))
                    .accessible(eayui_core::Accessible::new(
                        eayui_core::AccessRole::Button,
                        "Replay treemap animation",
                    ))
                    .cursor(CursorStyle::Pointer)
                    .child(text_mono(arena, "Replay", c.accent, 10.0))
                    .build(arena),
            );
        }
        if controls.is_empty() {
            let total_txt = format!("Total: {}", format_weight(total, self.unit.as_deref()));
            controls.push(
                div()
                    .px(7.0)
                    .py(3.0)
                    .rounded(theme.radius.sm)
                    .bg(c.canvas)
                    .border(BORDER_W, c.border)
                    .child(text_mono(arena, total_txt, c.text, 10.5))
                    .build(arena),
            );
            controls.push(
                div()
                    .px(7.0)
                    .py(3.0)
                    .rounded(theme.radius.sm)
                    .bg(c.hover)
                    .child(text_mono(
                        arena,
                        format!("{} items", self.items.len()),
                        c.text_muted,
                        10.5,
                    ))
                    .build(arena),
            );
        }

        div()
            .row()
            .w_full()
            .wrap()
            .items_center()
            .justify_between()
            .gap(8.0)
            .px(12.0)
            .py(9.0)
            .bg(c.surface)
            .border_bottom(BORDER_W, c.border)
            .child(left.build(arena))
            .child(
                div()
                    .row()
                    .wrap()
                    .items_center()
                    .gap(5.0)
                    .children(controls)
                    .build(arena),
            )
            .build(arena)
    }

    pub(super) fn build_legend(&self, arena: &mut UiArena, theme: &EayTheme, total: f64) -> NodeId {
        let c = &theme.colors;
        let mut chips = Vec::with_capacity(self.items.len());
        for (idx, item) in self.items.iter().enumerate() {
            let sel = self.selected_index == Some(idx);
            let col = tone_base_color(theme, item.tone, item.custom_color);
            let pct = if total > 0.0 {
                (item.weight / total) * 100.0
            } else {
                0.0
            };
            let mut chip = div()
                .row()
                .items_center()
                .gap(5.0)
                .px(7.0)
                .py(3.0)
                .rounded(theme.radius.sm)
                .bg(if sel { col.with_alpha(0.18) } else { c.canvas })
                .hover_bg(c.hover)
                .border(BORDER_W, if sel { col } else { c.border })
                .child(
                    div()
                        .w(7.0)
                        .h(7.0)
                        .rounded(theme.radius.full)
                        .bg(col)
                        .build(arena),
                )
                .child(text_medium(
                    arena,
                    item.label.as_ref(),
                    if sel { c.text } else { c.text_muted },
                    10.5,
                ))
                .child(text_mono(arena, format!("{pct:.0}%"), col, 10.0));
            if let Some(action) = item.action_id {
                chip = chip
                    .on_click(Action::from_id(action))
                    .accessible(
                        eayui_core::Accessible::new(
                            eayui_core::AccessRole::Button,
                            format!("{} ({pct:.0}%)", item.label),
                        )
                        .selected(sel),
                    )
                    .cursor(CursorStyle::Pointer);
            }
            chips.push(chip.build(arena));
        }

        div()
            .row()
            .w_full()
            .wrap()
            .items_center()
            .gap(6.0)
            .px(12.0)
            .py(8.0)
            .bg(c.surface)
            .border_top(BORDER_W, c.border)
            .children(chips)
            .build(arena)
    }

    pub(super) fn build_inspector(
        &self,
        arena: &mut UiArena,
        theme: &EayTheme,
        total: f64,
    ) -> NodeId {
        let c = &theme.colors;
        let content = if let Some(idx) = self.selected_index
            && let Some(item) = self.items.get(idx)
        {
            let col = tone_base_color(theme, item.tone, item.custom_color);
            let share = if total > 0.0 {
                (item.weight / total) * 100.0
            } else {
                0.0
            };
            let val_str = item
                .value_label
                .as_deref()
                .map(String::from)
                .unwrap_or_else(|| format_weight(item.weight, self.unit.as_deref()));

            let mut left = div()
                .row()
                .items_center()
                .gap(8.0)
                .child(
                    div()
                        .w(9.0)
                        .h(9.0)
                        .rounded(theme.radius.full)
                        .bg(col)
                        .build(arena),
                )
                .child(text_semibold(arena, item.label.as_ref(), c.text, 11.5));
            if let Some(ref sub) = item.subtitle {
                left = left.child(text(arena, format!("· {sub}"), c.text_muted, 11.0));
            }

            let mut right = div()
                .row()
                .items_center()
                .gap(8.0)
                .child(text_mono(arena, val_str, c.text, 11.0))
                .child(
                    div()
                        .px(6.0)
                        .py(2.0)
                        .rounded(theme.radius.sm)
                        .bg(col.with_alpha(0.18))
                        .child(text_mono(arena, format!("{share:.1}%"), col, 10.5))
                        .build(arena),
                );
            if let Some(ref delta) = item.delta {
                let d_col = if delta.starts_with('-') {
                    c.danger
                } else {
                    c.success
                };
                right = right.child(
                    div()
                        .px(6.0)
                        .py(2.0)
                        .rounded(theme.radius.sm)
                        .bg(d_col.with_alpha(0.16))
                        .child(text_mono(arena, delta.as_ref(), d_col, 10.0))
                        .build(arena),
                );
            }

            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(8.0)
                .child(left.build(arena))
                .child(right.build(arena))
                .build(arena)
        } else {
            text(
                arena,
                "Click any treemap tile to inspect weight, share, and trend.",
                c.text_muted,
                11.0,
            )
        };

        div()
            .row()
            .w_full()
            .items_center()
            .px(12.0)
            .py(8.0)
            .bg(c.canvas)
            .border_top(BORDER_W, c.border)
            .child(content)
            .build(arena)
    }
}
