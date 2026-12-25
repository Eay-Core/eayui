//! Complete shadcn-compatible ButtonGroup documentation sections for `/docs/components/button-group`.

use crate::DocsApp;
use crate::anchors::{
    ANCHOR_BG_ACCESSIBILITY, ANCHOR_BG_COMPOSITION, ANCHOR_BG_NESTED, ANCHOR_BG_ORIENTATION,
    ANCHOR_BG_SEPARATOR, ANCHOR_BG_SIZE, ANCHOR_BG_SPLIT, ANCHOR_BG_VS_TOGGLE,
};
use crate::catalog::{self, ComponentId};
use eayui_components::{
    Button, ButtonGroup, ButtonGroupOrientation, ButtonGroupSeparator, ButtonGroupText, ButtonSize,
    ButtonVariant, ControlSize, IconKind, Kbd, Label, TextInput, ToggleGroup, ToggleGroupItem, ui,
};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    pub(super) fn bg_section(
        &self,
        arena: &mut UiArena,
        anchor: u64,
        title: &str,
        desc: &str,
        body: NodeId,
    ) -> NodeId {
        ui!(arena =>
            Column(
                w_full,
                anchor: anchor,
                child: self.example_frame(arena, title, desc, body),
            )
        )
    }

    pub(super) fn examples_button_group(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let custom_lbl = ui!(arena, t => Label("URL"));
        let txt_addon = ButtonGroupText::custom(custom_lbl)
            .size(ControlSize::Sm)
            .build(arena, t);
        let url_in_wrap = ui!(arena, t =>
            Container(
                w: 190.0,
                child: TextInput(
                    "github.com/Eay-Core/eayui",
                    placeholder: "Type something here...",
                    size: ControlSize::Sm,
                ),
            )
        );
        let comp_body = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.md,
                children: [
                    // 1. Composition
                    Column(
                        gap: 4.0,
                        p: t.space.md,
                        bg: c.surface,
                        border: (1.0, c.border),
                        rounded: t.radius.md,
                        children: [
                            Text(
                                "ButtonGroup",
                                color: c.text,
                                size: t.type_scale.small,
                                family: Mono,
                            ),
                            Text(
                                "  |-- Button or TextInput",
                                color: c.text_secondary,
                                size: t.type_scale.caption,
                                family: Mono,
                            ),
                            Text(
                                "  |-- ButtonGroupSeparator",
                                color: c.text_secondary,
                                size: t.type_scale.caption,
                                family: Mono,
                            ),
                            Text(
                                "  `-- ButtonGroupText (text or custom Label node)",
                                color: c.text_secondary,
                                size: t.type_scale.caption,
                                family: Mono,
                            ),
                        ],
                    ),
                    ButtonGroup([txt_addon, url_in_wrap], auto_dividers: false),
                ],
            )
        );
        let sec_comp = self.bg_section(
            arena,
            ANCHOR_BG_COMPOSITION,
            "Composition",
            "Compose ButtonGroup with Buttons, TextInputs, ButtonGroupSeparator, and ButtonGroupText (or custom Label nodes).",
            comp_body,
        );
        let a11y_body = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.sm,
                children: [
                    ButtonGroup(
                        [
                            Button(
                                "Button 1",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                            ),
                            Button(
                                "Button 2",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                        ],
                        aria_label: "Button group",
                    ),
                    // 2. Accessibility
                    Row(
                        items_center,
                        gap: 6.0,
                        children: [
                            Text("Use", color: c.text_muted, size: t.type_scale.caption),
                            Kbd("Tab"),
                            Text(
                                "to navigate between grouped controls; set .aria_label(\"Button group\") for role=\"group\".",
                                color: c.text_muted,
                                size: t.type_scale.caption,
                            ),
                        ],
                    ),
                ],
            )
        );
        let sec_a11y = self.bg_section(
            arena,
            ANCHOR_BG_ACCESSIBILITY,
            "Accessibility",
            "Groups related actions semantically with role=\"group\", keyboard Tab traversal, and aria_label.",
            a11y_body,
        );

        // 3. ButtonGroup vs ToggleGroup
        let tg_act = crate::Msg::SelectComponent(catalog::index_of(ComponentId::ToggleGroup));
        let vs_body = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.sm,
                children: [
                    Row(
                        items_center,
                        gap: t.space.lg,
                        children: [
                            Column(
                                items_center,
                                gap: 6.0,
                                children: [
                                    Text(
                                        "ButtonGroup (Actions)",
                                        color: c.text,
                                        size: t.type_scale.caption,
                                        weight: Medium,
                                    ),
                                    ButtonGroup(
                                        [
                                            Button(
                                                "Cut",
                                                variant: ButtonVariant::Ghost,
                                                size: ButtonSize::Sm,
                                                on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                                            ),
                                            Button(
                                                "Copy",
                                                variant: ButtonVariant::Ghost,
                                                size: ButtonSize::Sm,
                                                on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                                            ),
                                            Button(
                                                "Paste",
                                                variant: ButtonVariant::Ghost,
                                                size: ButtonSize::Sm,
                                                on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                                            ),
                                        ],
                                    ),
                                ],
                            ),
                            Column(
                                items_center,
                                gap: 6.0,
                                children: [
                                    Text(
                                        "ToggleGroup (State)",
                                        color: c.text,
                                        size: t.type_scale.caption,
                                        weight: Medium,
                                    ),
                                    ToggleGroup(
                                        [
                                            ToggleGroupItem::new(
                                                "Day",
                                                true,
                                                crate::previews::ACT_PREVIEW_SECONDARY,
                                            ),
                                            ToggleGroupItem::new(
                                                "Week",
                                                false,
                                                crate::previews::ACT_PREVIEW_SECONDARY,
                                            ),
                                            ToggleGroupItem::new(
                                                "Month",
                                                false,
                                                crate::previews::ACT_PREVIEW_SECONDARY,
                                            ),
                                        ],
                                    ),
                                ],
                            ),
                        ],
                    ),
                    Button(
                        "Explore ToggleGroup",
                        variant: ButtonVariant::Link,
                        size: ButtonSize::Sm,
                        trailing_icon: IconKind::ArrowRight,
                        on_click: tg_act,
                    ),
                ],
            )
        );
        let sec_vs = self.bg_section(
            arena,
            ANCHOR_BG_VS_TOGGLE,
            "ButtonGroup vs ToggleGroup",
            "Use ButtonGroup for triggers that perform actions; use ToggleGroup when toggling persistent selection state.",
            vs_body,
        );
        let orient_row = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.lg,
                children: [
                    // 4. Orientation (Vertical & Horizontal)
                    ButtonGroup(
                        [
                            Button(
                                "",
                                a11y_label: "Increase",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::IconSm,
                                leading_icon: IconKind::Plus,
                                on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                            ),
                            Button(
                                "",
                                a11y_label: "Decrease",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::IconSm,
                                leading_icon: IconKind::Minus,
                                on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                        ],
                        orientation: ButtonGroupOrientation::Vertical,
                        aria_label: "Media controls",
                    ),
                    ButtonGroup(
                        [
                            Button(
                                "",
                                a11y_label: "Increase",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::IconSm,
                                leading_icon: IconKind::Plus,
                                on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                            ),
                            Button(
                                "",
                                a11y_label: "Decrease",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::IconSm,
                                leading_icon: IconKind::Minus,
                                on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                        ],
                        orientation: ButtonGroupOrientation::Horizontal,
                    ),
                ],
            )
        );
        let sec_orient = self.bg_section(
            arena,
            ANCHOR_BG_ORIENTATION,
            "Orientation",
            "Set .orientation(ButtonGroupOrientation::Vertical) or Horizontal to switch group layout axis.",
            orient_row,
        );

        // 5. Size
        let make_sized = |arena: &mut UiArena, lbl: &str, sz: ButtonSize, ic_sz: ButtonSize| {
            let b1 = ui!(arena, t =>
                Button(
                    lbl,
                    variant: ButtonVariant::Ghost,
                    size: sz,
                    on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                )
            );
            let b2 = ui!(arena, t =>
                Button(
                    "Button",
                    variant: ButtonVariant::Ghost,
                    size: sz,
                    on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                )
            );
            let b3 = ui!(arena, t =>
                Button(
                    "",
                    a11y_label: format!("Add {lbl}"),
                    variant: ButtonVariant::Ghost,
                    size: ic_sz,
                    leading_icon: IconKind::Plus,
                    on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                )
            );
            ui!(arena, t => ButtonGroup([b1, b2, b3]))
        };
        let size_col = ui!(arena, t =>
            Column(
                items_start,
                gap: t.space.sm,
                children: [
                    make_sized(arena, "Small", ButtonSize::Sm, ButtonSize::IconSm),
                    make_sized(arena, "Default", ButtonSize::Default, ButtonSize::Icon),
                    make_sized(arena, "Large", ButtonSize::Lg, ButtonSize::IconLg),
                ],
            )
        );
        let sec_size = self.bg_section(
            arena,
            ANCHOR_BG_SIZE,
            "Size",
            "Control group density by passing ButtonSize::Sm, Default, or Lg to individual child buttons.",
            size_col,
        );

        // 6. Nested
        let pages_grp = ui!(arena, t =>
            ButtonGroup(
                [
                    Button(
                        "1",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                    Button(
                        "2",
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Sm,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                    ),
                    Button(
                        "3",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                    Button(
                        "4",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                    Button(
                        "5",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                ],
            )
        );
        let arrows_grp = ui!(arena, t =>
            ButtonGroup(
                [
                    Button(
                        "",
                        a11y_label: "Previous page",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        leading_icon: IconKind::ArrowLeft,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                    Button(
                        "",
                        a11y_label: "Next page",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        leading_icon: IconKind::ArrowRight,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                    ),
                ],
            )
        );
        let nested_grp = ui!(arena, t => ButtonGroup([pages_grp, arrows_grp], nested: true));
        let sec_nested = self.bg_section(
            arena,
            ANCHOR_BG_NESTED,
            "Nested",
            "Nest multiple ButtonGroup containers inside an outer .nested(true) ButtonGroup for spaced toolbars.",
            nested_grp,
        );

        // 7. Separator
        let sep_grp = ui!(arena, t =>
            ButtonGroup(
                [
                    Button(
                        "Copy",
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Sm,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                    ),
                    ButtonGroupSeparator(),
                    Button(
                        "Paste",
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Sm,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                ],
                auto_dividers: false,
            )
        );
        let sec_sep = self.bg_section(
            arena,
            ANCHOR_BG_SEPARATOR,
            "Separator",
            "Use explicit ButtonGroupSeparator dividers with Secondary or Primary fills for clear visual hierarchy.",
            sep_grp,
        );

        // 8. Split
        let split_grp = ui!(arena, t =>
            ButtonGroup(
                [
                    Button(
                        "Button",
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Sm,
                        on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
                    ),
                    ButtonGroupSeparator(),
                    Button(
                        "",
                        a11y_label: "More options",
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::IconSm,
                        leading_icon: IconKind::Plus,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                ],
                auto_dividers: false,
            )
        );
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
