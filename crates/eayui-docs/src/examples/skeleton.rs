use crate::DocsApp;
use crate::anchors::{
    ANCHOR_SKELETON_AVATAR, ANCHOR_SKELETON_CARD, ANCHOR_SKELETON_FORM, ANCHOR_SKELETON_RTL,
    ANCHOR_SKELETON_TABLE, ANCHOR_SKELETON_TEXT,
};
use eayui_components::{Card, Separator, Skeleton};
use eayui_core::{NodeId, UiArena, div, text_medium};

impl DocsApp {
    pub(super) fn examples_skeleton(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        // 1. Avatar
        let avatar_demo = div()
            .row()
            .items_center()
            .gap(t.space.md)
            .children([
                Skeleton::circle(44.0).build(arena, t),
                div()
                    .col()
                    .gap(t.space.xs)
                    .children([
                        Skeleton::line(220.0)
                            .height(14.0)
                            .phase_offset(0.3)
                            .build(arena, t),
                        Skeleton::line(160.0)
                            .height(12.0)
                            .phase_offset(0.6)
                            .build(arena, t),
                    ])
                    .build(arena),
            ])
            .build(arena);
        let sec_avatar = div()
            .col()
            .w_full()
            .anchor(ANCHOR_SKELETON_AVATAR)
            .child(self.example_frame(
                arena,
                "Avatar",
                "Circular avatar placeholder paired with staggered two-line identity metadata.",
                avatar_demo,
            ))
            .build(arena);

        // 2. Card
        let card_body = div()
            .col()
            .w_full()
            .gap(t.space.md)
            .children([
                div()
                    .col()
                    .w_full()
                    .gap(t.space.xs)
                    .children([
                        Skeleton::line(170.0)
                            .height(15.0)
                            .phase_offset(0.2)
                            .build(arena, t),
                        Skeleton::line(115.0)
                            .height(12.0)
                            .phase_offset(0.4)
                            .build(arena, t),
                    ])
                    .build(arena),
                Skeleton::block(300.0, 148.0)
                    .full_width()
                    .phase_offset(0.6)
                    .build(arena, t),
                div()
                    .row()
                    .w_full()
                    .justify_between()
                    .items_center()
                    .children([
                        Skeleton::line(96.0)
                            .height(12.0)
                            .phase_offset(0.8)
                            .build(arena, t),
                        Skeleton::new(76.0, 26.0)
                            .pill()
                            .phase_offset(1.0)
                            .build(arena, t),
                    ])
                    .build(arena),
            ])
            .build(arena);
        let card_demo = Card::root().width(340.0).child(card_body).build(arena, t);
        let sec_card = div()
            .col()
            .w_full()
            .anchor(ANCHOR_SKELETON_CARD)
            .child(self.example_frame(
                arena,
                "Card",
                "Structured media card placeholder with title, 16:9 cover block, and pill footer CTA.",
                card_demo,
            ))
            .build(arena);

        // 3. Text
        let text_demo = div()
            .col()
            .w(360.0)
            .gap(t.space.sm)
            .children([
                Skeleton::line(360.0)
                    .full_width()
                    .height(13.0)
                    .phase_offset(0.0)
                    .build(arena, t),
                Skeleton::line(360.0)
                    .full_width()
                    .height(13.0)
                    .phase_offset(0.25)
                    .build(arena, t),
                Skeleton::line(260.0)
                    .height(13.0)
                    .phase_offset(0.5)
                    .build(arena, t),
            ])
            .build(arena);
        let sec_text = div()
            .col()
            .w_full()
            .anchor(ANCHOR_SKELETON_TEXT)
            .child(self.example_frame(
                arena,
                "Text",
                "Multi-line prose block using full_width() lines and a shorter trailing line.",
                text_demo,
            ))
            .build(arena);

        // 4. Form
        let form_field = |arena: &mut UiArena, label_w: f32, field_h: f32, phase: f32| {
            div()
                .col()
                .w_full()
                .gap(6.0)
                .children([
                    Skeleton::line(label_w)
                        .height(12.0)
                        .phase_offset(phase)
                        .build(arena, t),
                    Skeleton::block(320.0, field_h)
                        .full_width()
                        .phase_offset(phase + 0.2)
                        .build(arena, t),
                ])
                .build(arena)
        };
        let form_demo = div()
            .col()
            .w(340.0)
            .gap(t.space.md)
            .children([
                form_field(arena, 84.0, 34.0, 0.0),
                form_field(arena, 108.0, 34.0, 0.35),
                form_field(arena, 72.0, 64.0, 0.7),
                Skeleton::new(96.0, 32.0).phase_offset(1.0).build(arena, t),
            ])
            .build(arena);
        let sec_form = div()
            .col()
            .w_full()
            .anchor(ANCHOR_SKELETON_FORM)
            .child(self.example_frame(
                arena,
                "Form",
                "Form layout placeholder with label, input, textarea, and submit button skeletons.",
                form_demo,
            ))
            .build(arena);

        // 5. Table
        let mut table_rows = Vec::with_capacity(5);
        let header = div()
            .row()
            .w_full()
            .items_center()
            .gap(t.space.md)
            .px(t.space.md)
            .py(t.space.sm)
            .bg(c.elevated)
            .children([
                Skeleton::line(88.0)
                    .height(11.0)
                    .animate(false)
                    .build(arena, t),
                Skeleton::line(130.0)
                    .height(11.0)
                    .animate(false)
                    .build(arena, t),
                div().grow(1.0).build(arena),
                Skeleton::line(58.0)
                    .height(11.0)
                    .animate(false)
                    .build(arena, t),
            ])
            .build(arena);
        table_rows.push(header);
        for row_idx in 0..4 {
            let phase = row_idx as f32 * 0.35;
            let row_node = div()
                .row()
                .w_full()
                .items_center()
                .gap(t.space.md)
                .px(t.space.md)
                .py(t.space.sm)
                .children([
                    Skeleton::line(92.0 - (row_idx % 2) as f32 * 14.0)
                        .height(13.0)
                        .phase_offset(phase)
                        .build(arena, t),
                    Skeleton::line(146.0 - (row_idx % 3) as f32 * 18.0)
                        .height(13.0)
                        .phase_offset(phase + 0.15)
                        .build(arena, t),
                    div().grow(1.0).build(arena),
                    Skeleton::new(62.0, 20.0)
                        .pill()
                        .phase_offset(phase + 0.3)
                        .build(arena, t),
                ])
                .build(arena);
            table_rows.push(Separator::horizontal().build(arena, t));
            table_rows.push(row_node);
        }
        let table_demo = div()
            .col()
            .w(420.0)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .clip()
            .children(table_rows)
            .build(arena);
        let sec_table = div()
            .col()
            .w_full()
            .anchor(ANCHOR_SKELETON_TABLE)
            .child(self.example_frame(
                arena,
                "Table",
                "Framed tabular skeleton with static header bar and staggered pill-aligned rows.",
                table_demo,
            ))
            .build(arena);

        // 6. RTL
        let rtl_card = div()
            .col()
            .w(340.0)
            .gap(t.space.md)
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children([
                div()
                    .row()
                    .w_full()
                    .justify_end()
                    .child(text_medium(
                        arena,
                        "dir=\"rtl\"  •  Right-to-Left Layout",
                        c.text_muted,
                        t.type_scale.caption,
                    ))
                    .build(arena),
                div()
                    .row()
                    .w_full()
                    .items_center()
                    .justify_end()
                    .gap(t.space.md)
                    .children([
                        div()
                            .col()
                            .items_end()
                            .gap(t.space.xs)
                            .children([
                                Skeleton::line(200.0)
                                    .height(14.0)
                                    .phase_offset(0.2)
                                    .build(arena, t),
                                Skeleton::line(136.0)
                                    .height(12.0)
                                    .phase_offset(0.5)
                                    .build(arena, t),
                            ])
                            .build(arena),
                        Skeleton::circle(44.0).build(arena, t),
                    ])
                    .build(arena),
                div()
                    .col()
                    .w_full()
                    .items_end()
                    .gap(t.space.xs)
                    .children([
                        Skeleton::line(300.0)
                            .full_width()
                            .height(12.0)
                            .phase_offset(0.7)
                            .build(arena, t),
                        Skeleton::line(210.0)
                            .height(12.0)
                            .phase_offset(0.95)
                            .build(arena, t),
                    ])
                    .build(arena),
            ])
            .build(arena);
        let sec_rtl = div()
            .col()
            .w_full()
            .anchor(ANCHOR_SKELETON_RTL)
            .child(self.example_frame(
                arena,
                "RTL",
                "Mirrored right-to-left skeleton layout placing circular avatars and trailing lines on the right.",
                rtl_card,
            ))
            .build(arena);

        vec![sec_avatar, sec_card, sec_text, sec_form, sec_table, sec_rtl]
    }
}
