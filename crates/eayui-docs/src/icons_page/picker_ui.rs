//! Interactive Solid, Two-Tone, and 2–5 colour Gradient custom picker UI for `/icons`.

use crate::DocsApp;
use eayui_components::{ColorField, ColorFieldStyle, ColorFieldVariant, Icon, IconKind, Slider};
use eayui_core::{CursorStyle, NodeId, Rgba, UiArena, div, text, text_mono, text_no_wrap};

use super::GRADIENT_DIRECTIONS;
use super::paint_state::{DuotoneSlot, IconGradientKind, IconPaintMode, hsv_hex_label};

impl DocsApp {
    /// Renders the Paint Mode tabs (`Solid | Two-Tone | Gradient`), active slot selectors,
    /// live interactive HSV `ColorField`, direction/color-count/opacity controls, and presets.
    pub(super) fn render_icons_paint_section(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let p = &self.icons.paint;

        let mode_tabs = div()
            .row()
            .w_full()
            .gap(4.0)
            .children([
                self.render_seg_btn(
                    arena,
                    "Solid",
                    p.mode == IconPaintMode::Solid,
                    crate::Msg::Page(crate::PageMsg::Icons(
                        crate::page_msg::IconsPageMsg::IconsPaintSolid,
                    )),
                    26.0,
                ),
                self.render_seg_btn(
                    arena,
                    "Two-Tone",
                    p.mode == IconPaintMode::TwoTone,
                    crate::Msg::Page(crate::PageMsg::Icons(
                        crate::page_msg::IconsPageMsg::IconsPaintDuotone,
                    )),
                    26.0,
                ),
                self.render_seg_btn(
                    arena,
                    "Gradient",
                    p.mode == IconPaintMode::Gradient,
                    crate::Msg::Page(crate::PageMsg::Icons(
                        crate::page_msg::IconsPageMsg::IconsPaintGradient,
                    )),
                    26.0,
                ),
            ])
            .build(arena);

        let mut rows = vec![
            div()
                .row()
                .w_full()
                .items_center()
                .justify_between()
                .children([
                    text(arena, "Color", c.text_secondary, 12.0),
                    text_mono(arena, p.summary_label(), c.text_muted, 10.0),
                ])
                .build(arena),
            mode_tabs,
        ];

        match p.mode {
            IconPaintMode::Solid => {}
            IconPaintMode::TwoTone => rows.push(self.render_duotone_slot_bar(arena)),
            IconPaintMode::Gradient => rows.push(self.render_gradient_controls_top(arena)),
        }

        let active_slot_label = match p.mode {
            IconPaintMode::Solid => "Custom colour".to_string(),
            IconPaintMode::TwoTone => match p.duo_slot {
                DuotoneSlot::Primary => "Editing Primary stroke".to_string(),
                DuotoneSlot::Secondary => "Editing Secondary fill".to_string(),
            },
            IconPaintMode::Gradient => format!(
                "Editing Color #{} of {}",
                p.grad_active_stop + 1,
                p.grad_count
            ),
        };
        let picker = ColorField::new(
            p.active_hsv(),
            eayui_core::indexed(|i| {
                crate::Msg::Page(crate::PageMsg::Icons(
                    crate::page_msg::IconsPageMsg::IconsCfBase(i),
                ))
            }),
        )
        .variant(ColorFieldVariant::Compact)
        .format(p.format)
        .alpha(false)
        .width(218.0)
        .label(&active_slot_label)
        .style(ColorFieldStyle {
            bg: Some(c.canvas),
            border: Some(c.border),
            radius: Some(t.radius.md),
        })
        .build(arena, t);
        rows.push(picker);

        match p.mode {
            IconPaintMode::Solid => rows.push(self.render_solid_presets(arena)),
            IconPaintMode::TwoTone => {
                rows.push(self.render_duotone_opacity_slider(arena));
                rows.push(self.render_duotone_presets(arena));
            }
            IconPaintMode::Gradient => {
                rows.push(self.render_gradient_direction_controls(arena));
                rows.push(self.render_gradient_presets(arena));
            }
        }

        div().col().w_full().gap(8.0).children(rows).build(arena)
    }

    fn render_seg_btn(
        &self,
        arena: &mut UiArena,
        label: &str,
        active: bool,
        act: impl Into<eayui_core::Action>,
        h: f32,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let raw = text_mono(
            arena,
            label,
            if active {
                c.on_accent
            } else {
                c.text_secondary
            },
            10.5,
        );
        let lbl = text_no_wrap(arena, raw);
        div()
            .row()
            .grow(1.0)
            .h(h)
            .items_center()
            .justify_center()
            .rounded(t.radius.md)
            .bg(if active { c.accent } else { c.canvas })
            .border(1.0, if active { c.accent } else { c.border })
            .hover_bg(if active { c.accent } else { c.elevated })
            .cursor(CursorStyle::Pointer)
            .on_click(act)
            .child(lbl)
            .build(arena)
    }

    fn render_slot_chip(
        &self,
        arena: &mut UiArena,
        label: &str,
        swatch: Rgba,
        active: bool,
        act: impl Into<eayui_core::Action>,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let dot = div()
            .w(12.0)
            .h(12.0)
            .shrink_0()
            .rounded(t.radius.full)
            .bg(swatch)
            .border(1.0, c.border_strong)
            .build(arena);
        let raw = text_mono(
            arena,
            label,
            if active { c.text } else { c.text_secondary },
            10.0,
        );
        let lbl = text_no_wrap(arena, raw);
        div()
            .row()
            .grow(1.0)
            .min_w(0.0)
            .h(26.0)
            .px(4.0)
            .gap(4.0)
            .items_center()
            .justify_center()
            .rounded(t.radius.md)
            .bg(if active { c.accent_subtle } else { c.canvas })
            .border(
                if active { 1.5 } else { 1.0 },
                if active { c.accent } else { c.border },
            )
            .hover_bg(c.elevated)
            .cursor(CursorStyle::Pointer)
            .on_click(act)
            .children([dot, lbl])
            .build(arena)
    }

    fn render_icon_btn(
        &self,
        arena: &mut UiArena,
        kind: IconKind,
        act: impl Into<eayui_core::Action>,
    ) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        div()
            .w(24.0)
            .h(24.0)
            .shrink_0()
            .items_center()
            .justify_center()
            .rounded(t.radius.md)
            .bg(c.canvas)
            .border(1.0, c.border)
            .hover_bg(c.elevated)
            .cursor(CursorStyle::Pointer)
            .on_click(act)
            .child(
                Icon::new(kind)
                    .size(12.0)
                    .color(c.text_secondary)
                    .build(arena, t),
            )
            .build(arena)
    }

    fn render_duotone_slot_bar(&self, arena: &mut UiArena) -> NodeId {
        let p = &self.icons.paint;
        let p_hex = hsv_hex_label(p.duo_primary);
        let s_hex = hsv_hex_label(p.duo_secondary);
        let primary_chip = self.render_slot_chip(
            arena,
            &p_hex,
            p.duo_primary.to_rgba(),
            p.duo_slot == DuotoneSlot::Primary,
            crate::Msg::Page(crate::PageMsg::Icons(
                crate::page_msg::IconsPageMsg::IconsDuoSlotPrimary,
            )),
        );
        let secondary_chip = self.render_slot_chip(
            arena,
            &s_hex,
            p.duo_secondary.to_rgba(),
            p.duo_slot == DuotoneSlot::Secondary,
            crate::Msg::Page(crate::PageMsg::Icons(
                crate::page_msg::IconsPageMsg::IconsDuoSlotSecondary,
            )),
        );
        let swap_btn = self.render_icon_btn(
            arena,
            IconKind::ArrowLeftRight,
            crate::Msg::Page(crate::PageMsg::Icons(
                crate::page_msg::IconsPageMsg::IconsDuoSwap,
            )),
        );
        div()
            .row()
            .w_full()
            .gap(5.0)
            .items_center()
            .children([primary_chip, secondary_chip, swap_btn])
            .build(arena)
    }

    fn render_gradient_controls_top(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let p = &self.icons.paint;

        // 1. Gradient Type (Linear | Radial | Conic)
        let kind_btns: Vec<NodeId> = IconGradientKind::ALL
            .iter()
            .enumerate()
            .map(|(i, &k)| {
                self.render_seg_btn(
                    arena,
                    k.label(),
                    p.grad_kind == k,
                    crate::Msg::Page(crate::PageMsg::Icons(
                        crate::page_msg::IconsPageMsg::IconsGradKindBase((i as u64) as usize),
                    )),
                    22.0,
                )
            })
            .collect();
        let kind_row = div()
            .row()
            .w_full()
            .gap(4.0)
            .children(kind_btns)
            .build(arena);

        // 2. Live Gradient Preview Bar
        let bar = div()
            .w_full()
            .h(20.0)
            .rounded(t.radius.md)
            .bg_gradient(p.gradient_value())
            .border(1.0, c.border_strong)
            .build(arena);

        // 3. Number of Colors (2 | 3 | 4 | 5) + Reverse button
        let mut count_kids = vec![text(arena, "Colors", c.text_secondary, 11.0)];
        let count_pills: Vec<NodeId> = (2..=5usize)
            .enumerate()
            .map(|(i, n)| {
                let active = p.grad_count == n;
                let raw = text_mono(
                    arena,
                    format!("{n}"),
                    if active {
                        c.on_accent
                    } else {
                        c.text_secondary
                    },
                    10.5,
                );
                let lbl = text_no_wrap(arena, raw);
                div()
                    .w(24.0)
                    .h(24.0)
                    .items_center()
                    .justify_center()
                    .rounded(t.radius.sm)
                    .bg(if active { c.accent } else { c.canvas })
                    .border(1.0, if active { c.accent } else { c.border })
                    .hover_bg(if active { c.accent } else { c.elevated })
                    .cursor(CursorStyle::Pointer)
                    .on_click(crate::Msg::from(
                        crate::page_msg::IconsPageMsg::IconsGradCountBase((i as u64) as usize),
                    ))
                    .child(lbl)
                    .build(arena)
            })
            .collect();
        let rev_btn = self.render_icon_btn(
            arena,
            IconKind::ArrowLeftRight,
            crate::Msg::Page(crate::PageMsg::Icons(
                crate::page_msg::IconsPageMsg::IconsGradReverse,
            )),
        );
        let right_grp = div()
            .row()
            .gap(4.0)
            .items_center()
            .children(count_pills.into_iter().chain(std::iter::once(rev_btn)))
            .build(arena);
        count_kids.push(right_grp);
        let count_row = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children(count_kids)
            .build(arena);

        // 4. Clickable Stop Pills (1..=grad_count) with live colour dots
        let stop_chips: Vec<NodeId> = (0..p.grad_count.clamp(2, 5))
            .map(|i| {
                let lbl = format!("{}", i + 1);
                self.render_slot_chip(
                    arena,
                    &lbl,
                    p.grad_stops[i].to_rgba(),
                    p.grad_active_stop == i,
                    crate::Msg::Page(crate::PageMsg::Icons(
                        crate::page_msg::IconsPageMsg::IconsGradStopBase((i as u64) as usize),
                    )),
                )
            })
            .collect();
        let stops_row = div()
            .row()
            .w_full()
            .gap(4.0)
            .items_center()
            .children(stop_chips)
            .build(arena);

        div()
            .col()
            .w_full()
            .gap(6.0)
            .children([kind_row, bar, count_row, stops_row])
            .build(arena)
    }

    fn render_duotone_opacity_slider(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let p = &self.icons.paint;
        let pct = (p.duo_opacity * 100.0).round() as u32;
        let hdr = div()
            .row()
            .w_full()
            .items_center()
            .justify_between()
            .children([
                text(arena, "Fill opacity", c.text_secondary, 11.5),
                text_mono(arena, format!("{pct}%"), c.text_muted, 11.0),
            ])
            .build(arena);
        let slider = Slider::new(p.duo_opacity, 0.08, 0.80)
            .width(218.0)
            .on_change(crate::Msg::from(
                crate::page_msg::IconsPageMsg::IconsDragOpacity,
            ))
            .build(arena, t);
        div()
            .col()
            .w_full()
            .gap(4.0)
            .children([hdr, slider])
            .build(arena)
    }

    fn render_gradient_direction_controls(&self, arena: &mut UiArena) -> NodeId {
        let t = &self.theme;
        let c = &t.colors;
        let p = &self.icons.paint;

        match p.grad_kind {
            IconGradientKind::Radial => {
                let pct = (p.grad_radius * 100.0).round() as u32;
                let hdr = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .children([
                        text(arena, "Spread radius", c.text_secondary, 11.5),
                        text_mono(arena, format!("{pct}%"), c.text_muted, 11.0),
                    ])
                    .build(arena);
                let slider = Slider::new(p.grad_radius, 0.35, 1.20)
                    .width(218.0)
                    .on_change(crate::Msg::from(
                        crate::page_msg::IconsPageMsg::IconsDragRadius,
                    ))
                    .build(arena, t);
                div()
                    .col()
                    .w_full()
                    .gap(4.0)
                    .children([hdr, slider])
                    .build(arena)
            }
            IconGradientKind::Linear => {
                let hdr = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .children([
                        text(arena, "Direction", c.text_secondary, 11.5),
                        text_mono(
                            arena,
                            format!("{:.0}°", p.grad_angle_deg),
                            c.text_muted,
                            11.0,
                        ),
                    ])
                    .build(arena);

                // 8-way visual compass (2 rows × 4 directional arrow buttons)
                let dir_btn = |arena: &mut UiArena, i: usize, deg: f32, icon_k: IconKind| {
                    let norm = p.grad_angle_deg.rem_euclid(360.0);
                    let diff = (norm - deg).abs();
                    let active = diff < 1.5 || (360.0 - diff) < 1.5;
                    let fg = if active {
                        c.on_accent
                    } else {
                        c.text_secondary
                    };
                    let raw = text_mono(arena, format!("{deg:.0}°"), fg, 9.5);
                    let lbl = text_no_wrap(arena, raw);
                    div()
                        .row()
                        .grow(1.0)
                        .h(24.0)
                        .gap(3.0)
                        .items_center()
                        .justify_center()
                        .rounded(t.radius.sm)
                        .bg(if active { c.accent } else { c.canvas })
                        .border(1.0, if active { c.accent } else { c.border })
                        .hover_bg(if active { c.accent } else { c.elevated })
                        .cursor(CursorStyle::Pointer)
                        .on_click(crate::Msg::from(
                            crate::page_msg::IconsPageMsg::IconsGradDirBase((i as u64) as usize),
                        ))
                        .children([Icon::new(icon_k).size(11.0).color(fg).build(arena, t), lbl])
                        .build(arena)
                };
                let row1: Vec<NodeId> = GRADIENT_DIRECTIONS[..4]
                    .iter()
                    .enumerate()
                    .map(|(i, &(deg, k))| dir_btn(arena, i, deg, k))
                    .collect();
                let row2: Vec<NodeId> = GRADIENT_DIRECTIONS[4..]
                    .iter()
                    .enumerate()
                    .map(|(i, &(deg, k))| dir_btn(arena, i + 4, deg, k))
                    .collect();
                let slider = Slider::new(p.grad_angle_deg, 0.0, 360.0)
                    .width(218.0)
                    .on_change(crate::Msg::from(
                        crate::page_msg::IconsPageMsg::IconsDragAngle,
                    ))
                    .build(arena, t);
                div()
                    .col()
                    .w_full()
                    .gap(5.0)
                    .children([
                        hdr,
                        div().row().w_full().gap(4.0).children(row1).build(arena),
                        div().row().w_full().gap(4.0).children(row2).build(arena),
                        slider,
                    ])
                    .build(arena)
            }
            IconGradientKind::Conic => {
                let hdr = div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .children([
                        text(arena, "Start angle", c.text_secondary, 11.5),
                        text_mono(
                            arena,
                            format!("{:.0}°", p.grad_angle_deg),
                            c.text_muted,
                            11.0,
                        ),
                    ])
                    .build(arena);
                let slider = Slider::new(p.grad_angle_deg, 0.0, 360.0)
                    .width(218.0)
                    .on_change(crate::Msg::from(
                        crate::page_msg::IconsPageMsg::IconsDragAngle,
                    ))
                    .build(arena, t);
                let quads: Vec<NodeId> = [0usize, 2, 4, 6]
                    .into_iter()
                    .map(|idx| {
                        let deg = GRADIENT_DIRECTIONS[idx].0;
                        let norm = p.grad_angle_deg.rem_euclid(360.0);
                        let active = (norm - deg).abs() < 1.5 || (360.0 - (norm - deg).abs()) < 1.5;
                        self.render_seg_btn(
                            arena,
                            &format!("{deg:.0}°"),
                            active,
                            crate::Msg::Page(crate::PageMsg::Icons(
                                crate::page_msg::IconsPageMsg::IconsGradDirBase(
                                    (idx as u64) as usize,
                                ),
                            )),
                            22.0,
                        )
                    })
                    .collect();
                div()
                    .col()
                    .w_full()
                    .gap(5.0)
                    .children([
                        hdr,
                        slider,
                        div().row().w_full().gap(4.0).children(quads).build(arena),
                    ])
                    .build(arena)
            }
        }
    }
}
