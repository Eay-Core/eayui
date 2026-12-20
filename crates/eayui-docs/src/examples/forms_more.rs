use crate::DocsApp;
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, Card, ControlSize, ControlState, IconKind, InputOtp,
    RadioGroup, RadioItem, RadioOrientation, Rating, Slider, Stepper, Toggle, ToggleGroup,
    ToggleGroupItem, ToggleVariant,
};
use eayui_core::{NodeId, UiArena, div, text, text_medium};

impl DocsApp {
    pub(super) fn examples_input_otp(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;
        let c = &t.colors;

        let six = InputOtp::new("482910", 6)
            .separator_after(Some(3))
            .size(ControlSize::Md)
            .build(arena, t);
        let four = InputOtp::new("9042", 4)
            .separator_after(None)
            .size(ControlSize::Lg)
            .build(arena, t);
        let partial = InputOtp::new("73", 6)
            .separator_after(Some(3))
            .state(ControlState {
                focused: true,
                disabled: false,
            })
            .build(arena, t);
        let disabled = InputOtp::new("128044", 6)
            .separator_after(Some(3))
            .state(ControlState {
                focused: false,
                disabled: true,
            })
            .build(arena, t);

        let verify_btn = Button::new("Verify 2FA Code")
            .variant(ButtonVariant::Primary)
            .size(ControlSize::Sm)
            .on_click(crate::Msg::Preview(crate::PreviewMsg::Primary))
            .build(arena, t);
        let verify_otp = InputOtp::new("619305", 6)
            .separator_after(Some(3))
            .build(arena, t);
        let card = Card::new("Two-Factor Verification")
            .subtitle("Enter the 6-digit code sent to your authenticator app.")
            .children([verify_otp])
            .footer_children([verify_btn])
            .width(340.0)
            .build(arena, t);

        let states = div()
            .col()
            .items_center()
            .gap(t.space.md)
            .children([
                text(
                    arena,
                    "Focused (in progress)",
                    c.text_muted,
                    t.type_scale.caption,
                ),
                partial,
                text(arena, "Disabled", c.text_muted, t.type_scale.caption),
                disabled,
            ])
            .build(arena);

        let sizes = div()
            .col()
            .items_center()
            .gap(t.space.md)
            .children([six, four])
            .build(arena);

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

        let horiz = RadioGroup::new(
            [
                RadioItem::new("Compact", crate::previews::ACT_PREVIEW_SECONDARY),
                RadioItem::new("Comfortable", crate::previews::ACT_PREVIEW_SECONDARY),
                RadioItem::new("Spacious", crate::previews::ACT_PREVIEW_SECONDARY),
            ],
            Some(1),
        )
        .orientation(RadioOrientation::Horizontal)
        .size(ControlSize::Sm)
        .build(arena, t);

        let plan = RadioGroup::new(
            [
                RadioItem::new("Starter — $0/mo", crate::previews::ACT_PREVIEW_SECONDARY)
                    .description("Up to 3 GPU workspaces and community themes."),
                RadioItem::new("Pro — $19/mo", crate::previews::ACT_PREVIEW_SECONDARY)
                    .description("Unlimited WASM builds, custom shaders, and priority support."),
                RadioItem::new(
                    "Enterprise — Custom",
                    crate::previews::ACT_PREVIEW_SECONDARY,
                )
                .description("Dedicated cluster runners and audit compliance."),
            ],
            Some(0),
        )
        .orientation(RadioOrientation::Vertical)
        .build(arena, t);

        let disabled = RadioGroup::new(
            [
                RadioItem::new("Read-only Option A", crate::previews::ACT_PREVIEW_SECONDARY),
                RadioItem::new("Read-only Option B", crate::previews::ACT_PREVIEW_SECONDARY),
            ],
            Some(0),
        )
        .state(ControlState {
            focused: false,
            disabled: true,
        })
        .build(arena, t);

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

        let s_sm = Slider::new(self.preview.slider_value, 0.0, 100.0)
            .step(5.0)
            .width(320.0)
            .label("Compact (Sm) — Audio Gain")
            .size(ControlSize::Sm)
            .on_change(crate::Msg::Preview(crate::PreviewMsg::SliderStep))
            .build(arena, t);
        let s_lg = Slider::new(self.preview.slider_opacity * 100.0, 0.0, 100.0)
            .step(5.0)
            .width(320.0)
            .label("Large (Lg) — Glow Intensity")
            .size(ControlSize::Lg)
            .on_change(crate::Msg::Preview(crate::PreviewMsg::SliderOpacity))
            .build(arena, t);
        let sizes = div()
            .col()
            .gap(t.space.md)
            .children([s_sm, s_lg])
            .build(arena);

        let locked = Slider::new(64.0, 0.0, 100.0)
            .width(320.0)
            .label("Locked Frame Cap (Disabled)")
            .state(ControlState {
                focused: false,
                disabled: true,
            })
            .build(arena, t);

        let badge = Badge::new(format!("{}%", self.preview.slider_value.round() as u32))
            .tone(BadgeTone::Accent)
            .build(arena, t);
        let hdr = div()
            .row()
            .w(320.0)
            .items_center()
            .justify_between()
            .children([
                text_medium(arena, "Exposure", c.text, t.type_scale.small),
                badge,
            ])
            .build(arena);
        let live_s = Slider::new(self.preview.slider_value, 0.0, 100.0)
            .step(5.0)
            .width(320.0)
            .on_change(crate::Msg::Preview(crate::PreviewMsg::SliderStep))
            .build(arena, t);
        let readout = div()
            .col()
            .gap(t.space.xs)
            .children([hdr, live_s])
            .build(arena);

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

        let sm = Stepper::new(v, 0, 10)
            .label("Quantity (Sm)")
            .size(ControlSize::Sm)
            .on_decrement(crate::Msg::Preview(crate::PreviewMsg::StepperDec))
            .on_increment(crate::Msg::Preview(crate::PreviewMsg::StepperInc))
            .build(arena, t);
        let md = Stepper::new(v, 0, 10)
            .label("Replicas (Md)")
            .size(ControlSize::Md)
            .on_decrement(crate::Msg::Preview(crate::PreviewMsg::StepperDec))
            .on_increment(crate::Msg::Preview(crate::PreviewMsg::StepperInc))
            .build(arena, t);
        let lg = Stepper::new(v, 0, 10)
            .label("Seats (Lg)")
            .size(ControlSize::Lg)
            .on_decrement(crate::Msg::Preview(crate::PreviewMsg::StepperDec))
            .on_increment(crate::Msg::Preview(crate::PreviewMsg::StepperInc))
            .build(arena, t);
        let sizes = div()
            .row()
            .items_end()
            .gap(t.space.lg)
            .children([sm, md, lg])
            .build(arena);

        let at_min = Stepper::new(0, 0, 5)
            .label("At Min Bound (0)")
            .on_decrement(crate::previews::ACT_PREVIEW_SECONDARY)
            .on_increment(crate::previews::ACT_PREVIEW_SECONDARY)
            .build(arena, t);
        let at_max = Stepper::new(5, 0, 5)
            .label("At Max Bound (5)")
            .on_decrement(crate::previews::ACT_PREVIEW_SECONDARY)
            .on_increment(crate::previews::ACT_PREVIEW_SECONDARY)
            .build(arena, t);
        let disabled = Stepper::new(4, 0, 10)
            .label("Disabled")
            .state(ControlState {
                focused: false,
                disabled: true,
            })
            .build(arena, t);
        let bounds = div()
            .row()
            .items_end()
            .gap(t.space.lg)
            .children([at_min, at_max, disabled])
            .build(arena);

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

        let variants = div()
            .row()
            .items_center()
            .gap(t.space.md)
            .children([
                Toggle::new("Default", on)
                    .variant(ToggleVariant::Default)
                    .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Toggle::new("Outline", !on)
                    .variant(ToggleVariant::Outline)
                    .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Toggle::new("Pinned", on)
                    .variant(ToggleVariant::Outline)
                    .icon(IconKind::Star)
                    .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
            ])
            .build(arena);

        let icon_only = div()
            .row()
            .items_center()
            .gap(t.space.sm)
            .children([
                Toggle::new("", on)
                    .variant(ToggleVariant::Outline)
                    .icon(IconKind::Sun)
                    .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Toggle::new("", !on)
                    .variant(ToggleVariant::Outline)
                    .icon(IconKind::Moon)
                    .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
                Toggle::new("Preview", on)
                    .variant(ToggleVariant::Default)
                    .icon(IconKind::Eye)
                    .on_click(crate::previews::ACT_PREVIEW_SECONDARY)
                    .build(arena, t),
            ])
            .build(arena);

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

        let view_grp = ToggleGroup::new([
            ToggleGroupItem::new("Grid", tab == 0, crate::previews::ACT_PREVIEW_SECONDARY)
                .icon(IconKind::Grid),
            ToggleGroupItem::new("Menu", tab == 1, crate::previews::ACT_PREVIEW_SECONDARY)
                .icon(IconKind::Menu),
            ToggleGroupItem::new("Code", tab == 2, crate::previews::ACT_PREVIEW_SECONDARY)
                .icon(IconKind::Command),
        ])
        .size(ControlSize::Md)
        .build(arena, t);

        let sm_grp = ToggleGroup::new([
            ToggleGroupItem::new("1H", tab == 0, crate::previews::ACT_PREVIEW_SECONDARY),
            ToggleGroupItem::new("24H", tab == 1, crate::previews::ACT_PREVIEW_SECONDARY),
            ToggleGroupItem::new("7D", tab == 2, crate::previews::ACT_PREVIEW_SECONDARY),
        ])
        .size(ControlSize::Sm)
        .build(arena, t);

        let lg_grp = ToggleGroup::new([
            ToggleGroupItem::new("Left", tab == 0, crate::previews::ACT_PREVIEW_SECONDARY),
            ToggleGroupItem::new("Center", tab == 1, crate::previews::ACT_PREVIEW_SECONDARY),
            ToggleGroupItem::new("Right", tab == 2, crate::previews::ACT_PREVIEW_SECONDARY),
        ])
        .size(ControlSize::Lg)
        .build(arena, t);

        let sizes = div()
            .col()
            .items_center()
            .gap(t.space.md)
            .children([sm_grp, lg_grp])
            .build(arena);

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

        let sizes = div()
            .col()
            .items_start()
            .gap(t.space.md)
            .children([
                Rating::new(val, 5)
                    .label("Compact (Sm)")
                    .size(ControlSize::Sm)
                    .on_select_base(eayui_core::indexed(|i| {
                        crate::Msg::Preview(crate::PreviewMsg::Rating(i))
                    }))
                    .build(arena, t),
                Rating::new(val, 5)
                    .label("Standard (Md)")
                    .size(ControlSize::Md)
                    .on_select_base(eayui_core::indexed(|i| {
                        crate::Msg::Preview(crate::PreviewMsg::Rating(i))
                    }))
                    .build(arena, t),
                Rating::new(val, 5)
                    .label("Large (Lg)")
                    .size(ControlSize::Lg)
                    .on_select_base(eayui_core::indexed(|i| {
                        crate::Msg::Preview(crate::PreviewMsg::Rating(i))
                    }))
                    .build(arena, t),
            ])
            .build(arena);

        let readonly = div()
            .row()
            .items_center()
            .gap(t.space.xl)
            .children([
                Rating::new(5, 5)
                    .label("Verified Review (5/5)")
                    .read_only(true)
                    .build(arena, t),
                Rating::new(3, 5)
                    .label("Average Score (3/5)")
                    .read_only(true)
                    .build(arena, t),
            ])
            .build(arena);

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
