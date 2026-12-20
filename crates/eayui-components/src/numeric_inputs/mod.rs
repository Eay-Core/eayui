//! Numeric and multi-line form controls: [`Slider`], [`RangeSlider`], [`Stepper`], and [`TextArea`].

mod range_slider;
mod slider;
mod stepper;
mod text_area;

pub use range_slider::{
    RangeSlider, range_high_from_ratio, range_low_from_ratio, range_targets_high,
};
pub use slider::{
    ResolvedSliderStyle, Slider, SliderStyle, normalize_slider_ratio, resolve_slider_style,
    slider_value_from_ratio, step_slider_value,
};
pub use stepper::{
    ResolvedStepperStyle, Stepper, StepperStyle, clamp_stepper_value, resolve_stepper_style,
};
pub use text_area::{
    ResolvedTextAreaStyle, TextArea, TextAreaStyle, compute_text_area_height,
    resolve_text_area_style,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ControlSize, ControlState, FOCUS_RING_W};
    use eayui_core::{EayTheme, UiArena};

    #[test]
    fn slider_helpers_should_normalize_and_snap_to_step() {
        assert!((normalize_slider_ratio(50.0, 0.0, 100.0) - 0.5).abs() < 1e-6);
        assert_eq!(normalize_slider_ratio(-10.0, 0.0, 100.0), 0.0);
        assert_eq!(normalize_slider_ratio(150.0, 0.0, 100.0), 1.0);
        assert_eq!(step_slider_value(23.0, 0.0, 100.0, Some(10.0)), 20.0);
        assert_eq!(step_slider_value(27.0, 0.0, 100.0, Some(10.0)), 30.0);
    }

    #[test]
    fn slider_style_should_apply_focus_ring_and_mute_when_disabled() {
        let t = EayTheme::dark();
        let focused = resolve_slider_style(
            &t,
            ControlSize::Md,
            ControlState {
                focused: true,
                disabled: false,
            },
            SliderStyle::default(),
        );
        assert_eq!(focused.thumb_border, t.colors.focus_ring);
        assert_eq!(focused.thumb_border_width, FOCUS_RING_W);

        let disabled = resolve_slider_style(
            &t,
            ControlSize::Sm,
            ControlState {
                focused: false,
                disabled: true,
            },
            SliderStyle::default(),
        );
        assert_eq!(disabled.fg, t.colors.text_muted);
    }

    #[test]
    fn stepper_should_clamp_and_disable_bounds_actions() {
        assert_eq!(clamp_stepper_value(-5, 0, 10), 0);
        assert_eq!(clamp_stepper_value(25, 0, 10), 10);

        let mut arena = UiArena::default();
        let t = EayTheme::dark();
        let at_min = Stepper::new(0, 0, 5)
            .on_decrement(eayui_core::Action::from_id(1))
            .on_increment(eayui_core::Action::from_id(2))
            .build(&mut arena, &t);
        let dec_btn = arena.nodes[at_min].children[0];
        let inc_btn = arena.nodes[at_min].children[2];
        assert_eq!(arena.nodes[dec_btn].on_click, None);
        assert_eq!(arena.nodes[inc_btn].on_click, Some(2));
    }

    #[test]
    fn text_area_should_scale_height_by_min_rows_and_flag_invalid_border() {
        let t = EayTheme::dark();
        let s3 = resolve_text_area_style(
            &t,
            ControlSize::Md,
            ControlState::default(),
            true,
            false,
            3,
            TextAreaStyle::default(),
        );
        let s6 = resolve_text_area_style(
            &t,
            ControlSize::Md,
            ControlState::default(),
            false,
            false,
            6,
            TextAreaStyle::default(),
        );
        assert_eq!(s3.border, t.colors.danger);
        assert!(s6.height > s3.height);
    }
}
