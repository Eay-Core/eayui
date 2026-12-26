//! Turns a node into the readable property list of the inspector panel (#250).

use super::{InspectNode, InspectSnapshot};
use crate::element::{BorderStyle, EdgeInsets, Gradient, GridTrack, NodeId, Rect};
use crate::theme::Rgba;

/// One line of the property list.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Property {
    /// Heading of the lines below it.
    Section(&'static str),
    /// Name, value, and the colour to show next to it.
    Value(&'static str, String, Option<Rgba>),
}

fn num(v: f32) -> String {
    // Two decimals at most, without trailing zeros.
    let text = format!("{v:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" { "0" } else { text }.to_string()
}

fn hex(c: Rgba) -> String {
    let [r, g, b, a] = [c.r, c.g, c.b, c.a].map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
    if a == 255 {
        format!("#{r:02x}{g:02x}{b:02x}")
    } else {
        format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
    }
}

/// `all`, or `top right bottom left`.
fn four(v: [f32; 4]) -> String {
    if v.iter().all(|x| *x == v[0]) {
        num(v[0])
    } else {
        v.map(num).join(" ")
    }
}

fn rect(r: Rect) -> String {
    format!(
        "{} × {} @ ({}, {})",
        num(r.width),
        num(r.height),
        num(r.x),
        num(r.y)
    )
}

fn tracks(tracks: &[GridTrack]) -> String {
    let one = |t: &GridTrack| match t {
        GridTrack::Px(v) => format!("{}px", num(*v)),
        GridTrack::Fr(v) => format!("{}fr", num(*v)),
        GridTrack::Auto => "auto".into(),
    };
    tracks.iter().map(one).collect::<Vec<_>>().join(" ")
}

fn gradient(g: &Gradient) -> String {
    let (kind, stops, count) = match g {
        Gradient::Linear {
            angle_deg,
            stops,
            stop_count,
        } => (format!("linear {}°", num(*angle_deg)), stops, stop_count),
        Gradient::Radial {
            stops, stop_count, ..
        } => ("radial".into(), stops, stop_count),
        Gradient::Conic {
            stops, stop_count, ..
        } => ("conic".into(), stops, stop_count),
    };
    let colors: Vec<String> = stops
        .iter()
        .take(usize::from(*count))
        .map(|s| hex(s.color))
        .collect();
    format!("{kind} {}", colors.join(" "))
}

/// Everything set on node `id`; properties left at their default are skipped.
pub(super) fn properties(frame: &InspectSnapshot, id: NodeId) -> Vec<Property> {
    let Some(node) = frame.nodes.get(id) else {
        return Vec::new();
    };
    let mut out = vec![Property::Section("Layout")];
    layout(node, &mut out);
    out.push(Property::Section("Style"));
    style(node, &mut out);
    out.push(Property::Section("Semantics and state"));
    state(frame, node, id, &mut out);
    out
}

fn layout(node: &InspectNode, out: &mut Vec<Property>) {
    let s = &node.style;
    let mut add = |name, value: Option<String>| {
        out.extend(value.map(|v| Property::Value(name, v, None)));
    };
    let set = |on: bool, value: &str| on.then(|| value.to_string());
    let edges = |e: EdgeInsets| [e.top, e.right, e.bottom, e.left];
    let non_zero = |v: [f32; 4]| v.iter().any(|x| *x != 0.0).then(|| four(v));

    add("bounds", Some(rect(node.border_box)));
    add(
        "width",
        s.width.map(num).or_else(|| set(s.width_full, "100%")),
    );
    add(
        "height",
        s.height.map(num).or_else(|| set(s.height_full, "100%")),
    );
    add("min width", s.min_width.map(num));
    add("max width", s.max_width.map(num));
    add("min height", s.min_height.map(num));
    add(
        "max height",
        s.max_height
            .map(num)
            .or(s.max_height_percent.map(|p| format!("{}%", num(p)))),
    );
    if node.text.is_none() {
        let grid = !s.grid_template_columns.is_empty() || !s.grid_template_rows.is_empty();
        add(
            "display",
            Some(if grid {
                "grid".into()
            } else {
                format!("flex {:?}", s.direction).to_lowercase()
            }),
        );
        add("columns", grid.then(|| tracks(&s.grid_template_columns)));
        add(
            "rows",
            (!s.grid_template_rows.is_empty()).then(|| tracks(&s.grid_template_rows)),
        );
        add("wrap", set(s.flex_wrap, "yes"));
        add("gap", (s.gap != 0.0).then(|| num(s.gap)));
        add("column gap", s.grid_column_gap.map(num));
        add("row gap", s.grid_row_gap.map(num));
        add(
            "align items",
            s.align_items.map(|a| format!("{a:?}").to_lowercase()),
        );
        add(
            "justify",
            s.justify_content.map(|j| format!("{j:?}").to_lowercase()),
        );
    }
    add("padding", non_zero(edges(s.padding)));
    add("margin", non_zero(edges(s.margin)));
    add(
        "align self",
        s.align_self.map(|a| format!("{a:?}").to_lowercase()),
    );
    add("grow", (s.flex_grow != 0.0).then(|| num(s.flex_grow)));
    add("shrink", s.flex_shrink.map(num));
    add("basis", s.flex_basis.map(num));
    if s.position_absolute {
        let side = |v: Option<f32>| v.map_or_else(|| "auto".to_string(), num);
        add("absolute", Some(s.inset.map(side).join(" ")));
    }
    add("clips children", set(s.clip, "yes"));
    if s.scroll_id.is_some() || s.scroll_x_id.is_some() {
        let ((x, y), (mx, my)) = (node.scroll, node.max_scroll);
        add(
            "scroll",
            Some(format!(
                "({}, {}) of ({}, {})",
                num(x),
                num(y),
                num(mx),
                num(my)
            )),
        );
    }
    add("clipped to", node.clip_rect.map(rect));
}

fn style(node: &InspectNode, out: &mut Vec<Property>) {
    let s = &node.style;
    let mut add = |name, value: Option<String>, color| {
        out.extend(value.map(|v| Property::Value(name, v, color)));
    };
    add("fill", s.bg.map(hex), s.bg);
    add("hover fill", s.hover_bg.map(hex), s.hover_bg);
    add("gradient", s.gradient.as_deref().map(gradient), None);
    add(
        "image",
        s.bg_image
            .as_ref()
            .map(|i| format!("{:?}", i.fit).to_lowercase()),
        None,
    );
    if s.border_sides.iter().any(|w| *w > 0.0) {
        let pattern = match s.border_style {
            BorderStyle::Solid => "solid",
            BorderStyle::Dashed { .. } => "dashed",
            BorderStyle::Dotted { .. } => "dotted",
        };
        let color = s.border_color.map_or_else(|| "no colour".into(), hex);
        add(
            "border",
            Some(format!("{} {pattern} {color}", four(s.border_sides))),
            s.border_color,
        );
    }
    let r = s.radii;
    let radii = [r.top_left, r.top_right, r.bottom_right, r.bottom_left];
    add(
        "radius",
        radii.iter().any(|v| *v > 0.0).then(|| four(radii)),
        None,
    );
    if let Some(color) = s.shadow_color.filter(|_| s.shadow_blur > 0.0) {
        let text = format!(
            "0 {} blur {} {}",
            num(s.shadow_offset_y),
            num(s.shadow_blur),
            hex(color)
        );
        add("shadow", Some(text), Some(color));
    }
    for shadow in &s.shadows {
        let text = format!(
            "{} {} blur {} spread {} {}{}",
            num(shadow.offset_x),
            num(shadow.offset_y),
            num(shadow.blur),
            num(shadow.spread),
            hex(shadow.color),
            if shadow.inset { " inset" } else { "" },
        );
        add("shadow", Some(text), Some(shadow.color));
    }
    if let Some(o) = &s.outline {
        add(
            "outline",
            Some(format!(
                "{} offset {} {}",
                num(o.width),
                num(o.offset),
                hex(o.color)
            )),
            Some(o.color),
        );
    }
    add(
        "backdrop blur",
        (s.backdrop_blur > 0.0).then(|| num(s.backdrop_blur)),
        None,
    );
    add("glass", s.liquid_glass.as_ref().map(|_| "yes".into()), None);
    add("system glass", s.system_glass.map(|_| "yes".into()), None);
    let opacity = format!("{} (own {})", num(node.opacity), num(s.opacity));
    add("opacity", (node.opacity < 1.0).then_some(opacity), None);
    let moved = s.translate_x != 0.0 || s.translate_y != 0.0;
    add(
        "translate",
        moved.then(|| format!("{} {}", num(s.translate_x), num(s.translate_y))),
        None,
    );
    let [a, b, ..] = node.transform;
    let turned = (a, b) != (1.0, 0.0);
    let transform = format!(
        "scale {} rotate {}°",
        num(a.hypot(b)),
        num(b.atan2(a).to_degrees())
    );
    add("transform", turned.then_some(transform), None);
}

fn state(frame: &InspectSnapshot, node: &InspectNode, id: NodeId, out: &mut Vec<Property>) {
    let mut add = |name, value: Option<String>| {
        out.extend(value.map(|v| Property::Value(name, v, None)));
    };
    add("text", node.text.as_ref().map(|t| format!("{t:?}")));
    add("layer", Some(node.z_index.to_string()));
    let (role, label) = node.access.clone().unzip();
    add("role", role.map(|r| format!("{r:?}")));
    add("label", label.map(|l| format!("{l:?}")));
    let flags = [
        ("clickable", node.interactive),
        ("hovered", frame.hovered == Some(id)),
        ("pressed", frame.active == Some(id)),
        ("focused", frame.focused == Some(id)),
    ];
    let flags: Vec<&str> = flags.iter().filter(|f| f.1).map(|f| f.0).collect();
    add("state", (!flags.is_empty()).then(|| flags.join(", ")));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_colours_are_short() {
        assert_eq!(
            [num(12.0), num(0.5), num(1.0 / 3.0), num(-0.001)],
            ["12", "0.5", "0.33", "0"]
        );
        assert_eq!(hex(Rgba::rgba8(255, 0, 16, 255)), "#ff0010");
        assert_eq!(hex(Rgba::rgba8(255, 0, 16, 128)), "#ff001080");
        assert_eq!(four([4.0; 4]), "4");
        assert_eq!(four([1.0, 2.0, 3.0, 4.5]), "1 2 3 4.5");
    }
}
