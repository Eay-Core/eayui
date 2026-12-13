use crate::DocsApp;
use crate::previews::{
    ACT_PREVIEW_PRIMARY, ACT_PREVIEW_RADIO_BASE, ACT_PREVIEW_RATING_BASE, ACT_PREVIEW_SECONDARY,
    ACT_PREVIEW_SELECT_DISMISS, ACT_PREVIEW_SELECT_OPT_BASE, ACT_PREVIEW_SELECT_TOGGLE,
    ACT_PREVIEW_SLIDER_OPACITY, ACT_PREVIEW_SLIDER_STEP, ACT_PREVIEW_STEPPER_DEC,
    ACT_PREVIEW_STEPPER_INC, ACT_PREVIEW_SWITCH, ACT_PREVIEW_TABS_BASE,
};
use eayui_components::{
    Badge, BadgeTone, Button, ButtonVariant, Card, ControlSize, ControlState, IconKind, InputOtp,
    RadioGroup, RadioItem, RadioOrientation, Rating, Select, SelectOption, Slider, Stepper, Toggle,
    ToggleGroup, ToggleGroupItem, ToggleVariant,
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
            .on_click(ACT_PREVIEW_PRIMARY)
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
        let sel = self.preview.radio_selected;

        let horiz = RadioGroup::new(
            [
                RadioItem::new("Compact", ACT_PREVIEW_RADIO_BASE),
                RadioItem::new("Comfortable", ACT_PREVIEW_RADIO_BASE + 1),
                RadioItem::new("Spacious", ACT_PREVIEW_RADIO_BASE + 2),
            ],
            Some(sel),
        )
        .orientation(RadioOrientation::Horizontal)
        .size(ControlSize::Sm)
        .build(arena, t);

        let plan = RadioGroup::new(
            [
                RadioItem::new("Starter — $0/mo", ACT_PREVIEW_RADIO_BASE)
                    .description("Up to 3 GPU workspaces and community themes."),
                RadioItem::new("Pro — $19/mo", ACT_PREVIEW_RADIO_BASE + 1)
                    .description("Unlimited WASM builds, custom shaders, and priority support."),
                RadioItem::new("Enterprise — Custom", ACT_PREVIEW_RADIO_BASE + 2)
                    .description("Dedicated cluster runners and audit compliance."),
            ],
            Some(sel),
        )
        .orientation(RadioOrientation::Vertical)
        .build(arena, t);

        let disabled = RadioGroup::new(
            [
                RadioItem::new("Read-only Option A", ACT_PREVIEW_SECONDARY),
                RadioItem::new("Read-only Option B", ACT_PREVIEW_SECONDARY),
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

    pub(super) fn examples_select(&self, arena: &mut UiArena) -> Vec<NodeId> {
        let t = &self.theme;

        let sm = Select::new(
            [
                SelectOption::new("us-east-1", ACT_PREVIEW_SELECT_OPT_BASE).detail("Virginia"),
                SelectOption::new("eu-central-1", ACT_PREVIEW_SELECT_OPT_BASE + 1)
                    .detail("Frankfurt"),
                SelectOption::new("ap-southeast-1", ACT_PREVIEW_SELECT_OPT_BASE + 2)
                    .detail("Singapore"),
            ],
            self.preview.select_selected,
        )
        .label("Deployment Region (Sm)")
        .size(ControlSize::Sm)
        .on_toggle(ACT_PREVIEW_SELECT_TOGGLE)
        .on_dismiss(ACT_PREVIEW_SELECT_DISMISS)
        .build(arena, t);

        let lg = Select::new(
            [
                SelectOption::new("Metal", ACT_PREVIEW_SELECT_OPT_BASE).detail("macOS"),
                SelectOption::new("Vulkan", ACT_PREVIEW_SELECT_OPT_BASE + 1).detail("Linux/Win"),
                SelectOption::new("WebGPU", ACT_PREVIEW_SELECT_OPT_BASE + 2).detail("Browser"),
            ],
            self.preview.select_selected,
        )
        .label("Graphics Backend (Lg)")
        .size(ControlSize::Lg)
        .on_toggle(ACT_PREVIEW_SELECT_TOGGLE)
        .on_dismiss(ACT_PREVIEW_SELECT_DISMISS)
        .build(arena, t);

        let sizes = div()
            .row()
            .items_start()
            .gap(t.space.lg)
            .children([sm, lg])
            .build(arena);

        let placeholder = Select::new(
            [
                SelectOption::new("Inter", ACT_PREVIEW_SELECT_OPT_BASE).detail("Sans"),
                SelectOption::new("JetBrains Mono", ACT_PREVIEW_SELECT_OPT_BASE + 1).detail("Mono"),
            ],
            None,
        )
        .label("Font Family (Empty Placeholder)")
        .placeholder("Select a typeface...")
        .on_toggle(ACT_PREVIEW_SELECT_TOGGLE)
        .build(arena, t);

        let disabled = Select::new(
            [SelectOption::new(
                "Production (Locked)",
                ACT_PREVIEW_SECONDARY,
            )],
            Some(0),
        )
        .label("Environment")
        .disabled(true)
        .build(arena, t);

        let invalid = Select::new(
            [SelectOption::new("us-east-1", ACT_PREVIEW_SELECT_OPT_BASE)],
            None,
        )
        .label("Required Region")
        .placeholder("Pick a region…")
        .invalid(true)
        .on_toggle(ACT_PREVIEW_SELECT_TOGGLE)
        .build(arena, t);

        let scroll_opts = (0..12).map(|i| {
            SelectOption::new(
                format!("region-{i:02}"),
                ACT_PREVIEW_SELECT_OPT_BASE + (i % 3),
            )
        });
        let scrollable = Select::new(scroll_opts, self.preview.select_selected)
            .label("Long Region List (scroll)")
            .open(self.preview.select_open)
            .on_toggle(ACT_PREVIEW_SELECT_TOGGLE)
            .on_dismiss(ACT_PREVIEW_SELECT_DISMISS)
            .build(arena, t);

        let states = div()
            .row()
            .items_start()
            .gap(t.space.lg)
            .children([placeholder, disabled, invalid, scrollable])
            .build(arena);

        vec![
            self.example_frame(
                arena,
                "Control Sizes & Option Details",
                "Small and Large triggers displaying right-aligned metadata details.",
                sizes,
            ),
            self.example_frame(
                arena,
                "Placeholder, Disabled, Invalid & Scroll",
                "Locked / empty triggers, danger invalid border, and a 240px scrollable menu.",
                states,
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
            .on_change(ACT_PREVIEW_SLIDER_STEP)
            .build(arena, t);
        let s_lg = Slider::new(self.preview.slider_opacity * 100.0, 0.0, 100.0)
            .step(5.0)
            .width(320.0)
            .label("Large (Lg) — Glow Intensity")
            .size(ControlSize::Lg)
            .on_change(ACT_PREVIEW_SLIDER_OPACITY)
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
            .on_change(ACT_PREVIEW_SLIDER_STEP)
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
            .on_decrement(ACT_PREVIEW_STEPPER_DEC)
            .on_increment(ACT_PREVIEW_STEPPER_INC)
            .build(arena, t);
        let md = Stepper::new(v, 0, 10)
            .label("Replicas (Md)")
            .size(ControlSize::Md)
            .on_decrement(ACT_PREVIEW_STEPPER_DEC)
            .on_increment(ACT_PREVIEW_STEPPER_INC)
            .build(arena, t);
        let lg = Stepper::new(v, 0, 10)
            .label("Seats (Lg)")
            .size(ControlSize::Lg)
            .on_decrement(ACT_PREVIEW_STEPPER_DEC)
            .on_increment(ACT_PREVIEW_STEPPER_INC)
            .build(arena, t);
        let sizes = div()
            .row()
            .items_end()
            .gap(t.space.lg)
            .children([sm, md, lg])
            .build(arena);

        let at_min = Stepper::new(0, 0, 5)
            .label("At Min Bound (0)")
            .on_decrement(ACT_PREVIEW_SECONDARY)
            .on_increment(ACT_PREVIEW_SECONDARY)
            .build(arena, t);
        let at_max = Stepper::new(5, 0, 5)
            .label("At Max Bound (5)")
            .on_decrement(ACT_PREVIEW_SECONDARY)
            .on_increment(ACT_PREVIEW_SECONDARY)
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
                    .on_click(ACT_PREVIEW_SWITCH)
                    .build(arena, t),
                Toggle::new("Outline", !on)
                    .variant(ToggleVariant::Outline)
                    .on_click(ACT_PREVIEW_SWITCH)
                    .build(arena, t),
                Toggle::new("Pinned", on)
                    .variant(ToggleVariant::Outline)
                    .icon(IconKind::Star)
                    .on_click(ACT_PREVIEW_SWITCH)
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
                    .on_click(ACT_PREVIEW_SWITCH)
                    .build(arena, t),
                Toggle::new("", !on)
                    .variant(ToggleVariant::Outline)
                    .icon(IconKind::Moon)
                    .on_click(ACT_PREVIEW_SWITCH)
                    .build(arena, t),
                Toggle::new("Preview", on)
                    .variant(ToggleVariant::Default)
                    .icon(IconKind::Eye)
                    .on_click(ACT_PREVIEW_SWITCH)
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
            ToggleGroupItem::new("Grid", tab == 0, ACT_PREVIEW_TABS_BASE).icon(IconKind::Grid),
            ToggleGroupItem::new("Menu", tab == 1, ACT_PREVIEW_TABS_BASE + 1).icon(IconKind::Menu),
            ToggleGroupItem::new("Code", tab == 2, ACT_PREVIEW_TABS_BASE + 2)
                .icon(IconKind::Command),
        ])
        .size(ControlSize::Md)
        .build(arena, t);

        let sm_grp = ToggleGroup::new([
            ToggleGroupItem::new("1H", tab == 0, ACT_PREVIEW_TABS_BASE),
            ToggleGroupItem::new("24H", tab == 1, ACT_PREVIEW_TABS_BASE + 1),
            ToggleGroupItem::new("7D", tab == 2, ACT_PREVIEW_TABS_BASE + 2),
        ])
        .size(ControlSize::Sm)
        .build(arena, t);

        let lg_grp = ToggleGroup::new([
            ToggleGroupItem::new("Left", tab == 0, ACT_PREVIEW_TABS_BASE),
            ToggleGroupItem::new("Center", tab == 1, ACT_PREVIEW_TABS_BASE + 1),
            ToggleGroupItem::new("Right", tab == 2, ACT_PREVIEW_TABS_BASE + 2),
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
                    .on_select_base(ACT_PREVIEW_RATING_BASE)
                    .build(arena, t),
                Rating::new(val, 5)
                    .label("Standard (Md)")
                    .size(ControlSize::Md)
                    .on_select_base(ACT_PREVIEW_RATING_BASE)
                    .build(arena, t),
                Rating::new(val, 5)
                    .label("Large (Lg)")
                    .size(ControlSize::Lg)
                    .on_select_base(ACT_PREVIEW_RATING_BASE)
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
