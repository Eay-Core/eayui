//! Complete shadcn-compatible ButtonGroup documentation sections for `/docs/components/button-group`.

use crate::DocsApp;
use crate::anchors::{
    ANCHOR_BG_ACCESSIBILITY, ANCHOR_BG_COMPOSITION, ANCHOR_BG_NESTED, ANCHOR_BG_ORIENTATION,
    ANCHOR_BG_SEPARATOR, ANCHOR_BG_SIZE, ANCHOR_BG_SPLIT, ANCHOR_BG_VS_TOGGLE,
};
use crate::catalog::{self, ComponentId};
use eayui_components::{
    Button, ButtonGroup, ButtonGroupOrientation, ButtonGroupSeparator, ButtonGroupText, ButtonSize,
    ButtonVariant, ControlSize, IconKind, Kbd, Label, TextInput, ToggleGroup, ToggleGroupItem,
};
use eayui_core::{NodeId, UiArena, div, text, text_medium, text_mono};

impl DocsApp {
    pub(super) fn bg_section(
        &self,
        arena: &mut UiArena,
        anchor: u64,
        title: &str,
        desc: &str,
        body: NodeId,
    ) -> NodeId {
        let frame = self.example_frame(arena, title, desc, body);
        div()
            .col()
            .w_full()
            .anchor(anchor)
            .child(frame)
            .build(arena)
    }

    pub(super) fn examples_button_group(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        // 1. Composition
        let tree_box = div()
            .col()
            .gap(4.0)
            .p(t.space.md)
            .bg(c.surface)
            .border(1.0, c.border)
            .rounded(t.radius.md)
            .children([
                text_mono(arena, "ButtonGroup", c.text, t.type_scale.small),
                text_mono(
                    arena,
                    "  |-- Button or TextInput",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
                text_mono(
                    arena,
                    "  |-- ButtonGroupSeparator",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
                text_mono(
                    arena,
                    "  `-- ButtonGroupText (text or custom Label node)",
                    c.text_secondary,
                    t.type_scale.caption,
                ),
            ])
            .build(arena);
        let custom_lbl = Label::new("URL").build(arena, t);
        let txt_addon = ButtonGroupText::custom(custom_lbl)
            .size(ControlSize::Sm)
            .build(arena, t);
        let url_in = TextInput::new("github.com/Eay-Core/eayui")
            .placeholder("Type something here...")
            .size(ControlSize::Sm)
            .build(arena, t);
        let url_in_wrap = div().w(190.0).child(url_in).build(arena);
        let text_demo = ButtonGroup::new([txt_addon, url_in_wrap])
            .auto_dividers(false)
            .build(arena, t);
        let comp_body = div()
            .col()
            .items_center()
            .gap(t.space.md)
            .children([tree_box, text_demo])
            .build(arena);
        let sec_comp = self.bg_section(
            arena,
            ANCHOR_BG_COMPOSITION,
            "Composition",
            "Compose ButtonGroup with Buttons, TextInputs, ButtonGroupSeparator, and ButtonGroupText (or custom Label nodes).",
            comp_body,
        );

        // 2. Accessibility
        let tab_row = div()
            .row()
            .items_center()
            .gap(6.0)
            .children([
                text(arena, "Use", c.text_muted, t.type_scale.caption),
                Kbd::new("Tab").build(arena, t),
                text(
                    arena,
                    "to navigate between grouped controls; set .aria_label(\"Button group\") for role=\"group\".",
                    c.text_muted,
                    t.type_scale.caption,
                ),
            ])
            .build(arena);
        let a11y_grp = ButtonGroup::new([
            Button::new("Button 1")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
                .build(arena, t),
            Button::new("Button 2")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, t),
        ])
        .aria_label("Button group")
        .build(arena, t);
        let a11y_body = div()
            .col()
            .items_center()
            .gap(t.space.sm)
            .children([a11y_grp, tab_row])
            .build(arena);
        let sec_a11y = self.bg_section(
            arena,
            ANCHOR_BG_ACCESSIBILITY,
            "Accessibility",
            "Groups related actions semantically with role=\"group\", keyboard Tab traversal, and aria_label.",
            a11y_body,
        );

        // 3. ButtonGroup vs ToggleGroup
        let tg_act = crate::Msg::SelectComponent(catalog::index_of(ComponentId::ToggleGroup));
        let action_grp = ButtonGroup::new([
            Button::new("Cut")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, t),
            Button::new("Copy")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, t),
            Button::new("Paste")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, t),
        ])
        .build(arena, t);
        let state_grp = ToggleGroup::new([
            ToggleGroupItem::new("Day", true, crate::previews::ACT_PREVIEW_SECONDARY),
            ToggleGroupItem::new("Week", false, crate::previews::ACT_PREVIEW_SECONDARY),
            ToggleGroupItem::new("Month", false, crate::previews::ACT_PREVIEW_SECONDARY),
        ])
        .build(arena, t);
        let vs_cols = div()
            .row()
            .items_center()
            .gap(t.space.lg)
            .children([
                div()
                    .col()
                    .items_center()
                    .gap(6.0)
                    .children([
                        text_medium(arena, "ButtonGroup (Actions)", c.text, t.type_scale.caption),
                        action_grp,
                    ])
                    .build(arena),
                div()
                    .col()
                    .items_center()
                    .gap(6.0)
                    .children([
                        text_medium(arena, "ToggleGroup (State)", c.text, t.type_scale.caption),
                        state_grp,
                    ])
                    .build(arena),
            ])
            .build(arena);
        let tg_link = Button::new("Explore ToggleGroup")
            .variant(ButtonVariant::Link)
            .size(ButtonSize::Sm)
            .trailing_icon(IconKind::ArrowRight)
            .on_click(tg_act)
            .build(arena, t);
        let vs_body = div()
            .col()
            .items_center()
            .gap(t.space.sm)
            .children([vs_cols, tg_link])
            .build(arena);
        let sec_vs = self.bg_section(
            arena,
            ANCHOR_BG_VS_TOGGLE,
            "ButtonGroup vs ToggleGroup",
            "Use ButtonGroup for triggers that perform actions; use ToggleGroup when toggling persistent selection state.",
            vs_body,
        );

        // 4. Orientation (Vertical & Horizontal)
        let vert_grp = ButtonGroup::new([
            Button::new("")
                .a11y_label("Increase")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSm)
                .leading_icon(IconKind::Plus)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
                .build(arena, t),
            Button::new("")
                .a11y_label("Decrease")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSm)
                .leading_icon(IconKind::Minus)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, t),
        ])
        .orientation(ButtonGroupOrientation::Vertical)
        .aria_label("Media controls")
        .build(arena, t);
        let horiz_grp = ButtonGroup::new([
            Button::new("")
                .a11y_label("Increase")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSm)
                .leading_icon(IconKind::Plus)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
                .build(arena, t),
            Button::new("")
                .a11y_label("Decrease")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSm)
                .leading_icon(IconKind::Minus)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, t),
        ])
        .orientation(ButtonGroupOrientation::Horizontal)
        .build(arena, t);
        let orient_row = div()
            .row()
            .items_center()
            .gap(t.space.lg)
            .children([vert_grp, horiz_grp])
            .build(arena);
        let sec_orient = self.bg_section(
            arena,
            ANCHOR_BG_ORIENTATION,
            "Orientation",
            "Set .orientation(ButtonGroupOrientation::Vertical) or Horizontal to switch group layout axis.",
            orient_row,
        );

        // 5. Size
        let make_sized = |arena: &mut UiArena, lbl: &str, sz: ButtonSize, ic_sz: ButtonSize| {
            let b1 = Button::new(lbl)
                .variant(ButtonVariant::Ghost)
                .size(sz)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, t);
            let b2 = Button::new("Button")
                .variant(ButtonVariant::Ghost)
                .size(sz)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, t);
            let b3 = Button::new("")
                .a11y_label(format!("Add {lbl}"))
                .variant(ButtonVariant::Ghost)
                .size(ic_sz)
                .leading_icon(IconKind::Plus)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
                .build(arena, t);
            ButtonGroup::new([b1, b2, b3]).build(arena, t)
        };
        let sz_sm = make_sized(arena, "Small", ButtonSize::Sm, ButtonSize::IconSm);
        let sz_md = make_sized(arena, "Default", ButtonSize::Default, ButtonSize::Icon);
        let sz_lg = make_sized(arena, "Large", ButtonSize::Lg, ButtonSize::IconLg);
        let size_col = div()
            .col()
            .items_start()
            .gap(t.space.sm)
            .children([sz_sm, sz_md, sz_lg])
            .build(arena);
        let sec_size = self.bg_section(
            arena,
            ANCHOR_BG_SIZE,
            "Size",
            "Control group density by passing ButtonSize::Sm, Default, or Lg to individual child buttons.",
            size_col,
        );

        // 6. Nested
        let pages_grp = ButtonGroup::new([
            Button::new("1")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, t),
            Button::new("2")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Sm)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
                .build(arena, t),
            Button::new("3")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, t),
            Button::new("4")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, t),
            Button::new("5")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, t),
        ])
        .build(arena, t);
        let arrows_grp = ButtonGroup::new([
            Button::new("")
                .a11y_label("Previous page")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSm)
                .leading_icon(IconKind::ArrowLeft)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, t),
            Button::new("")
                .a11y_label("Next page")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconSm)
                .leading_icon(IconKind::ArrowRight)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
                .build(arena, t),
        ])
        .build(arena, t);
        let nested_grp = ButtonGroup::new([pages_grp, arrows_grp])
            .nested(true)
            .build(arena, t);
        let sec_nested = self.bg_section(
            arena,
            ANCHOR_BG_NESTED,
            "Nested",
            "Nest multiple ButtonGroup containers inside an outer .nested(true) ButtonGroup for spaced toolbars.",
            nested_grp,
        );

        // 7. Separator
        let sep_grp = ButtonGroup::new([
            Button::new("Copy")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Sm)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
                .build(arena, t),
            ButtonGroupSeparator::new().build(arena, t),
            Button::new("Paste")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Sm)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, t),
        ])
        .auto_dividers(false)
        .build(arena, t);
        let sec_sep = self.bg_section(
            arena,
            ANCHOR_BG_SEPARATOR,
            "Separator",
            "Use explicit ButtonGroupSeparator dividers with Secondary or Primary fills for clear visual hierarchy.",
            sep_grp,
        );

        // 8. Split
        let split_grp = ButtonGroup::new([
            Button::new("Button")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::Sm)
                .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
                .build(arena, t),
            ButtonGroupSeparator::new().build(arena, t),
            Button::new("")
                .a11y_label("More options")
                .variant(ButtonVariant::Secondary)
                .size(ButtonSize::IconSm)
                .leading_icon(IconKind::Plus)
                .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                .build(arena, t),
        ])
        .auto_dividers(false)
        .build(arena, t);
        let sec_split = self.bg_section(
            arena,
            ANCHOR_BG_SPLIT,
            "Split",
            "Create a split action button by separating a primary label trigger and icon trigger with ButtonGroupSeparator.",
            split_grp,
        );

        let mut sections = vec![
            sec_comp, sec_a11y, sec_vs, sec_orient, sec_size, sec_nested, sec_sep, sec_split,
        ];
        sections.extend(self.examples_button_group_inputs(arena));
        sections
    }
}
