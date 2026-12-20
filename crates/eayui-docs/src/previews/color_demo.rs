//! State + handlers for the `ColorField` demos on the Color Picker page.

use crate::DocsApp;
use eayui_components::{
    COLOR_FIELD_ACTIONS, ColorField, ColorFieldState, ColorFieldVariant, ColorFormat,
};
use eayui_core::{ActionId, NodeId, Rgba, UiArena};

/// First action of the four demo fields (each reserves `COLOR_FIELD_ACTIONS` ids).
pub(crate) const ACT_COLOR_FIELD_BASE: ActionId = 15_000;
const FIELDS: usize = 4;

/// Preset swatches shown under the Panel / Sliders / Popover demos.
pub(crate) const COLOR_DEMO_SWATCHES: [Rgba; 8] = [
    Rgba::hex(0x09090B),
    Rgba::hex(0x3B82F6),
    Rgba::hex(0x8B5CF6),
    Rgba::hex(0x10B981),
    Rgba::hex(0xF43F5E),
    Rgba::hex(0xF59E0B),
    Rgba::hex(0x06B6D4),
    Rgba::hex(0xFAFAFA),
];

/// Swatch `ColorPicker` selection plus one [`ColorFieldState`] per `ColorField` demo.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ColorDemo {
    pub(crate) selected: usize,
    pub(crate) fields: [ColorFieldState; FIELDS],
}

impl Default for ColorDemo {
    fn default() -> Self {
        let mut sliders = ColorFieldState::new(Rgba::hex(0xF43F5E));
        sliders.format = ColorFormat::Rgb;
        Self {
            selected: 1,
            fields: [
                ColorFieldState::new(Rgba::hex(0x3B82F6)),
                ColorFieldState::new(Rgba::hex(0x10B981)),
                sliders,
                ColorFieldState::new(Rgba::hex(0x8B5CF6)),
            ],
        }
    }
}

const fn field_base(i: usize) -> ActionId {
    ACT_COLOR_FIELD_BASE + i as ActionId * COLOR_FIELD_ACTIONS
}

fn field_of(id: ActionId) -> Option<usize> {
    let off = id.checked_sub(ACT_COLOR_FIELD_BASE)?;
    let i = (off / COLOR_FIELD_ACTIONS) as usize;
    (i < FIELDS).then_some(i)
}

impl DocsApp {
    /// Routes `ColorField` demo drags.
    pub(crate) fn handle_color_field_drag(&mut self, id: ActionId, rx: f32, ry: f32) -> bool {
        let Some(i) = field_of(id) else { return false };
        self.preview.color.fields[i].handle_drag(
            field_base(i),
            eayui_core::Action::from_id(id),
            rx,
            ry,
        )
    }

    /// Routes `ColorField` demo clicks (popover toggle, format cycle, swatches).
    pub(crate) fn handle_color_field_click(&mut self, id: ActionId) -> bool {
        let Some(i) = field_of(id) else { return false };
        self.preview.color.fields[i].handle_click(
            field_base(i),
            eayui_core::Action::from_id(id),
            &COLOR_DEMO_SWATCHES,
        )
    }

    /// Builds demo field `i` with `variant`.
    pub(crate) fn color_field_demo(
        &self,
        arena: &mut UiArena,
        i: usize,
        variant: ColorFieldVariant,
    ) -> NodeId {
        let st = self.preview.color.fields[i];
        let base = move |off: usize| {
            crate::Msg::Demo(crate::DemoMsg::Color(crate::demo_msg::ColorMsg::Field(
                i * COLOR_FIELD_ACTIONS as usize + off,
            )))
        };
        let mut field = ColorField::new(st.color, base)
            .variant(variant)
            .format(st.format)
            .open(st.open);
        if variant != ColorFieldVariant::Compact {
            field = field.swatches(COLOR_DEMO_SWATCHES);
        }
        if variant == ColorFieldVariant::Popover {
            field = field.label("Brand");
        }
        field.build(arena, &self.theme)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_ranges_should_not_overlap() {
        assert_eq!(field_of(field_base(0)), Some(0));
        assert_eq!(field_of(field_base(3) + COLOR_FIELD_ACTIONS - 1), Some(3));
        assert_eq!(field_of(field_base(4)), None);
        assert_eq!(field_of(ACT_COLOR_FIELD_BASE - 1), None);
    }
}
