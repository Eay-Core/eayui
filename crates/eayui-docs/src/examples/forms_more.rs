use crate::DocsApp;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, Card, ControlSize, ControlState, IconKind, InputOtp,
    RadioGroup, RadioItem, RadioOrientation, Rating, Slider, Stepper, Toggle, ToggleGroup,
    ToggleGroupItem, ToggleVariant, ui,
};
use eayui_core::{NodeId, UiArena};

impl DocsApp {
    pub(super) fn examples_input_otp(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let verify_btn = ui!(arena, t =>
            Button(
                "Verify 2FA Code",
                variant: ButtonVariant::Primary,
                size: ControlSize::Sm,
                on_click: crate::Msg::Preview(crate::PreviewMsg::Primary),
            )
        );
        let verify_otp = ui!(arena, t => InputOtp("619305", 6, separator_after: Some(3)));
        let card = Card::new("Two-Factor Verification")
            .subtitle("Enter the 6-digit code sent to your authenticator app.")
            .children([verify_otp])
            .footer_children([verify_btn])
            .width(340.0)
            .build(arena, t);

        let states = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.md,
                children: [
                    Text("Focused (in progress)", color: c.text_muted, size: t.type_scale.caption),
                    InputOtp(
                        "73",
                        6,
                        separator_after: Some(3),
                        state: ControlState { focused: true, disabled: false, },
                    ),
                    Text("Disabled", color: c.text_muted, size: t.type_scale.caption),
                    InputOtp(
                        "128044",
                        6,
                        separator_after: Some(3),
                        state: ControlState { focused: false, disabled: true, },
                    ),
                ],
            )
        );

        let sizes = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.md,
                children: [
                    InputOtp("482910", 6, separator_after: Some(3), size: ControlSize::Md),
                    InputOtp("9042", 4, separator_after: None, size: ControlSize::Lg),
                ],
            )
        );

        vec![
            self.example_frame(
                arena,
                "6-Digit Grouped & 4-Digit PIN",
                "Optional mid-group separator and ControlSize scaling.",
                sizes,
            ),
            self.example_frame(
                arena,
                "Active Focus & Disabled States",
                "Highlights the active slot caret while locking disabled codes.",
                states,
            ),
            self.example_frame(
                arena,
                "2FA Verification Card",
                "Composed inside a Card with primary confirmation action.",
                card,
            ),
        ]
    }

    pub(super) fn examples_radio_group(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;

        let horiz = ui!(arena, t =>
            RadioGroup(
                [
                    RadioItem::new("Compact", crate::previews::ACT_PREVIEW_SECONDARY),
                    RadioItem::new("Comfortable", crate::previews::ACT_PREVIEW_SECONDARY),
                    RadioItem::new("Spacious", crate::previews::ACT_PREVIEW_SECONDARY),
                ],
                Some(1),
                orientation: RadioOrientation::Horizontal,
                size: ControlSize::Sm,
            )
        );

        let plan = ui!(arena, t =>
            RadioGroup(
                [
                    RadioItem::new("Starter — $0/mo", crate::previews::ACT_PREVIEW_SECONDARY)
                        .description("Up to 3 GPU workspaces and community themes."),
                    RadioItem::new("Pro — $19/mo", crate::previews::ACT_PREVIEW_SECONDARY)
                        .description(
                            "Unlimited WASM builds, custom shaders, and priority support.",
                        ),
                    RadioItem::new(
                        "Enterprise — Custom",
                        crate::previews::ACT_PREVIEW_SECONDARY,
                    )
                    .description("Dedicated cluster runners and audit compliance."),
                ],
                Some(0),
                orientation: RadioOrientation::Vertical,
            )
        );

        let disabled = ui!(arena, t =>
            RadioGroup(
                [
                    RadioItem::new("Read-only Option A", crate::previews::ACT_PREVIEW_SECONDARY),
                    RadioItem::new("Read-only Option B", crate::previews::ACT_PREVIEW_SECONDARY),
                ],
                Some(0),
                state: ControlState { focused: false, disabled: true, },
            )
        );

        vec![
            self.example_frame(
                arena,
                "Horizontal Density Selector",
                "Inline RadioOrientation::Horizontal layout with compact sizing.",
                horiz,
            ),
            self.example_frame(
                arena,
                "Plan Picker with Descriptions",
                "Vertical RadioItems with secondary helper descriptions.",
                plan,
            ),
            self.example_frame(
                arena,
                "Disabled Group",
                "Preserves selection visibility while preventing user changes.",
                disabled,
            ),
        ]
    }

    pub(super) fn examples_slider(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;
        let sizes = ui!(arena, t =>
            Column(
                gap: t.space.md,
                children: [
                    Slider(
                        self.preview.slider_value,
                        0.0,
                        100.0,
                        step: 5.0,
                        width: 320.0,
                        label: "Compact (Sm) — Audio Gain",
                        size: ControlSize::Sm,
                        on_change: crate::Msg::Preview(crate::PreviewMsg::SliderStep),
                    ),
                    Slider(
                        self.preview.slider_opacity * 100.0,
                        0.0,
                        100.0,
                        step: 5.0,
                        width: 320.0,
                        label: "Large (Lg) — Glow Intensity",
                        size: ControlSize::Lg,
                        on_change: crate::Msg::Preview(crate::PreviewMsg::SliderOpacity),
                    ),
                ],
            )
        );

        let locked = ui!(arena, t =>
            Slider(
                64.0,
                0.0,
                100.0,
                width: 320.0,
                label: "Locked Frame Cap (Disabled)",
                state: ControlState { focused: false, disabled: true, },
            )
        );
        let readout = ui!(arena, t =>
            Column(
                gap: t.space.xs,
                children: [
                    Row(
                        w: 320.0,
                        items_center,
                        justify_between,
                        children: [
                            Text(
                                "Exposure",
                                color: c.text,
                                size: t.type_scale.small,
                                weight: Medium,
                            ),
                            Badge(
                                format!("{}%", self.preview.slider_value.round() as u32),
                                tone: BadgeTone::Accent,
                            ),
                        ],
                    ),
                    Slider(
                        self.preview.slider_value,
                        0.0,
                        100.0,
                        step: 5.0,
                        width: 320.0,
                        on_change: crate::Msg::Preview(crate::PreviewMsg::SliderStep),
                    ),
                ],
            )
        );

        vec![
            self.example_frame(
                arena,
                "Sizes (Sm & Lg)",
                "Drag or click tracks at compact and large thumb proportions.",
                sizes,
            ),
            self.example_frame(
                arena,
                "Live Value Badge Readout",
                "Pair Slider with a synchronized Badge header for precision tuning.",
                readout,
            ),
            self.example_frame(
                arena,
                "Disabled Track",
                "Muted fill and non-interactive thumb for locked preferences.",
                locked,
            ),
        ]
    }

    pub(super) fn examples_stepper(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let v = self.preview.stepper_value;
        let sizes = ui!(arena, t =>
            Row(
                items_end,
                gap: t.space.lg,
                children: [
                    Stepper(
                        v,
                        0,
                        10,
                        label: "Quantity (Sm)",
                        size: ControlSize::Sm,
                        on_decrement: crate::Msg::Preview(crate::PreviewMsg::StepperDec),
                        on_increment: crate::Msg::Preview(crate::PreviewMsg::StepperInc),
                    ),
                    Stepper(
                        v,
                        0,
                        10,
                        label: "Replicas (Md)",
                        size: ControlSize::Md,
                        on_decrement: crate::Msg::Preview(crate::PreviewMsg::StepperDec),
                        on_increment: crate::Msg::Preview(crate::PreviewMsg::StepperInc),
                    ),
                    Stepper(
                        v,
                        0,
                        10,
                        label: "Seats (Lg)",
                        size: ControlSize::Lg,
                        on_decrement: crate::Msg::Preview(crate::PreviewMsg::StepperDec),
                        on_increment: crate::Msg::Preview(crate::PreviewMsg::StepperInc),
                    ),
                ],
            )
        );
        let bounds = ui!(arena, t =>
            Row(
                items_end,
                gap: t.space.lg,
                children: [
                    Stepper(
                        0,
                        0,
                        5,
                        label: "At Min Bound (0)",
                        on_decrement: crate::previews::ACT_PREVIEW_SECONDARY,
                        on_increment: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                    Stepper(
                        5,
                        0,
                        5,
                        label: "At Max Bound (5)",
                        on_decrement: crate::previews::ACT_PREVIEW_SECONDARY,
                        on_increment: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                    Stepper(
                        4,
                        0,
                        10,
                        label: "Disabled",
                        state: ControlState { focused: false, disabled: true, },
                    ),
                ],
            )
        );

        vec![
            self.example_frame(
                arena,
                "All Control Sizes",
                "Small, Medium, and Large numeric steppers sharing live state.",
                sizes,
            ),
            self.example_frame(
                arena,
                "Clamped Bounds & Disabled",
                "Automatic boundary clamping at min/max and disabled lock state.",
                bounds,
            ),
        ]
    }

    pub(super) fn examples_toggle(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let on = self.preview.switch_on;

        let variants = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.md,
                children: [
                    Toggle(
                        "Default",
                        on,
                        variant: ToggleVariant::Default,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                    Toggle(
                        "Outline",
                        !on,
                        variant: ToggleVariant::Outline,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                    Toggle(
                        "Pinned",
                        on,
                        variant: ToggleVariant::Outline,
                        icon: IconKind::Star,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                ],
            )
        );

        let icon_only = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.sm,
                children: [
                    Toggle(
                        "",
                        on,
                        variant: ToggleVariant::Outline,
                        icon: IconKind::Sun,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                    Toggle(
                        "",
                        !on,
                        variant: ToggleVariant::Outline,
                        icon: IconKind::Moon,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                    Toggle(
                        "Preview",
                        on,
                        variant: ToggleVariant::Default,
                        icon: IconKind::Eye,
                        on_click: crate::previews::ACT_PREVIEW_SECONDARY,
                    ),
                ],
            )
        );

        vec![
            self.example_frame(
                arena,
                "Default, Outline & Leading Icon",
                "Click any toggle to flip its pressed state with monochrome emphasis.",
                variants,
            ),
            self.example_frame(
                arena,
                "Icon-Only & Toolbar Toggles",
                "Compact icon triggers ideal for editor formatting bars.",
                icon_only,
            ),
        ]
    }

    pub(super) fn examples_toggle_group(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let tab = self.preview.active_tab;

        let view_grp = ui!(arena, t =>
            ToggleGroup(
                [
                    ToggleGroupItem::new("Grid", tab == 0, crate::previews::ACT_PREVIEW_SECONDARY)
                        .icon(IconKind::Grid),
                    ToggleGroupItem::new("Menu", tab == 1, crate::previews::ACT_PREVIEW_SECONDARY)
                        .icon(IconKind::Menu),
                    ToggleGroupItem::new("Code", tab == 2, crate::previews::ACT_PREVIEW_SECONDARY)
                        .icon(IconKind::Command),
                ],
                size: ControlSize::Md,
            )
        );

        let sizes = ui!(arena, t =>
            Column(
                items_center,
                gap: t.space.md,
                children: [
                    ToggleGroup(
                        [
                            ToggleGroupItem::new(
                                "1H",
                                tab == 0,
                                crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                            ToggleGroupItem::new(
                                "24H",
                                tab == 1,
                                crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                            ToggleGroupItem::new(
                                "7D",
                                tab == 2,
                                crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                        ],
                        size: ControlSize::Sm,
                    ),
                    ToggleGroup(
                        [
                            ToggleGroupItem::new(
                                "Left",
                                tab == 0,
                                crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                            ToggleGroupItem::new(
                                "Center",
                                tab == 1,
                                crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                            ToggleGroupItem::new(
                                "Right",
                                tab == 2,
                                crate::previews::ACT_PREVIEW_SECONDARY,
                            ),
                        ],
                        size: ControlSize::Lg,
                    ),
                ],
            )
        );

        vec![
            self.example_frame(
                arena,
                "View Mode Switcher with Icons",
                "Segmented ToggleGroup with SDF icons and active pill state.",
                view_grp,
            ),
            self.example_frame(
                arena,
                "Small & Large Proportions",
                "Consistent joined borders across Sm and Lg control heights.",
                sizes,
            ),
        ]
    }

    pub(super) fn examples_rating(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let val = self.preview.rating_value;

        let sizes = ui!(arena, t =>
            Column(
                items_start,
                gap: t.space.md,
                children: [
                    Rating(
                        val,
                        5,
                        label: "Compact (Sm)",
                        size: ControlSize::Sm,
                        on_select: |i| crate::Msg::Preview(crate::PreviewMsg::Rating(i)),
                    ),
                    Rating(
                        val,
                        5,
                        label: "Standard (Md)",
                        size: ControlSize::Md,
                        on_select: |i| crate::Msg::Preview(crate::PreviewMsg::Rating(i)),
                    ),
                    Rating(
                        val,
                        5,
                        label: "Large (Lg)",
                        size: ControlSize::Lg,
                        on_select: |i| crate::Msg::Preview(crate::PreviewMsg::Rating(i)),
                    ),
                ],
            )
        );

        let readonly = ui!(arena, t =>
            Row(
                items_center,
                gap: t.space.xl,
                children: [
                    Rating(5, 5, label: "Verified Review (5/5)", read_only: true),
                    Rating(3, 5, label: "Average Score (3/5)", read_only: true),
                ],
            )
        );

        vec![
            self.example_frame(
                arena,
                "Interactive Star Sizes",
                "Click any star to update rating across Sm, Md, and Lg scales.",
                sizes,
            ),
            self.example_frame(
                arena,
                "Read-Only Display Summary",
                "Static star displays for product cards and testimonials.",
                readonly,
            ),
        ]
    }
}
