//! The playground of every component page: its own settings, a live result and the code for it.
//!
//! Each component has one function that reads its settings with [`Knobs`] while it builds the
//! component, usually through `play!`. The controls, the picture and the code all come from that
//! one function, so they cannot drift apart.

mod code;
mod data;
mod forms;
mod forms_more;
mod layout;
mod media;
mod motion;
mod overlays;
mod studio;
mod tools;
pub(crate) mod view;

#[cfg(test)]
mod tests;

use crate::catalog::ComponentId;
use crate::playground::PlaygroundState;
use eayui_components::IconKind;
use eayui_core::{
    Action, AutoSet, EayTheme, NodeId, Rgba, UiArena, auto_drag_action, auto_set_action,
    auto_step_action, auto_toggle_action, text,
};
use std::fmt::{Debug, Display};

/// Builds a component from a constructor and a list of settings, and writes down the code for it.
///
/// `play!(k, Badge::new(label); tone: pick(&[..]))` calls `.tone(..)` with the value the reader
/// chose. With `k =>` the component is built without a theme.
macro_rules! play {
    (@build $k:ident, $ctor:expr, [$($theme:ident)?], $($m:ident: $kind:ident($($a:expr),*)),*) => {
        // `match` keeps what the constructor borrows alive until the component is built.
        match $ctor {
            w => {
                $k.start(stringify!($ctor));
                $(let w = {
                    let v = $k.$kind(stringify!($m), $($a),*);
                    $k.chain(stringify!($m));
                    w.$m(v)
                };)*
                w.build($k.arena $(, $k.$theme)?)
            }
        }
    };
    ($k:ident, $ctor:expr $(; $($m:ident: $kind:ident($($a:expr),* $(,)?)),* $(,)?)?) => {
        play!(@build $k, $ctor, [theme], $($($m: $kind($($a),*)),*)?)
    };
    ($k:ident => $ctor:expr $(; $($m:ident: $kind:ident($($a:expr),* $(,)?)),* $(,)?)?) => {
        {
            $k.no_theme();
            play!(@build $k, $ctor, [], $($($m: $kind($($a),*)),*)?)
        }
    };
}
use play;

/// Most settings one component may have.
const SLOTS: u64 = 32;

/// Icons offered wherever a component takes one.
const ICONS: [IconKind; 6] = [
    IconKind::Rocket,
    IconKind::Heart,
    IconKind::Bell,
    IconKind::Star,
    IconKind::Zap,
    IconKind::Cloud,
];

/// How a setting is changed.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Control {
    /// One of these names.
    Pick(Vec<String>, usize),
    /// On or off.
    Flag(bool),
    /// A number: value, smallest, largest, step.
    Number(f32, f32, f32, f32),
    /// Free text.
    Text(String),
}

/// One setting of the component on show.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Knob {
    pub name: &'static str,
    pub key: u64,
    pub control: Control,
    /// The value as Rust code.
    code: String,
    /// Whether the code can leave it out.
    quiet: bool,
}

/// Reads the settings of one component from the arena, and collects them for the panel.
pub(crate) struct Knobs<'a> {
    pub arena: &'a mut UiArena,
    pub theme: &'a EayTheme,
    base: u64,
    /// Where the card of the drag and drop playground was dropped.
    dropped: usize,
    pub list: Vec<Knob>,
    ctor: String,
    chain: Vec<String>,
    notes: Vec<String>,
    /// The call that ends the code.
    build: &'static str,
}

/// What the playground shows for one component.
pub(crate) struct Played {
    pub node: NodeId,
    pub knobs: Vec<Knob>,
    pub code: String,
}

/// `SpaceBlack` as people read it: "Space black".
fn spaced(name: &str) -> String {
    let mut words = String::new();
    for c in name.chars() {
        if c.is_ascii_uppercase() && !words.is_empty() {
            words.push(' ');
            words.push(c.to_ascii_lowercase());
        } else {
            words.push(c);
        }
    }
    words
}

/// The arena key of setting `slot`. A new `round` starts every setting from its default.
pub(crate) fn knob_key(id: ComponentId, round: u16, slot: u64) -> u64 {
    0x5000_0000 | u64::from(round & 0x3FF) << 14 | (id as u64) << 6 | slot
}

/// Builds component `id` with the settings the reader chose.
pub(crate) fn render(
    arena: &mut UiArena,
    theme: &EayTheme,
    id: ComponentId,
    state: &PlaygroundState,
) -> Played {
    let mut k = Knobs {
        arena,
        theme,
        base: knob_key(id, state.round, 0),
        dropped: state.dropped,
        list: Vec::new(),
        ctor: String::new(),
        chain: Vec::new(),
        notes: Vec::new(),
        build: ".build(arena, theme)",
    };
    let node = forms::draw(&mut k, id)
        .or_else(|| forms_more::draw(&mut k, id))
        .or_else(|| data::draw(&mut k, id))
        .or_else(|| layout::draw(&mut k, id))
        .or_else(|| overlays::draw(&mut k, id))
        .or_else(|| media::draw(&mut k, id))
        .or_else(|| studio::draw(&mut k, id))
        .or_else(|| tools::draw(&mut k, id))
        .or_else(|| motion::draw(&mut k, id))
        .expect("every ComponentId has a playground");
    let code = k.code();
    Played {
        node,
        knobs: k.list,
        code,
    }
}

impl Knobs<'_> {
    fn add(&mut self, name: &'static str, control: Control, code: String, quiet: bool) {
        debug_assert!((self.list.len() as u64) < SLOTS, "too many settings");
        self.list.push(Knob {
            name,
            key: self.next_key(),
            control,
            code,
            quiet,
        });
    }

    fn next_key(&self) -> u64 {
        self.base + self.list.len() as u64
    }

    fn picked(&mut self, count: usize) -> usize {
        let last = count.saturating_sub(1) as i64;
        self.arena.auto_int(self.next_key(), 0, 0, last) as usize
    }

    /// One of several values of an enum. The first is the default.
    pub fn pick<T: Copy + Debug>(&mut self, name: &'static str, options: &[T]) -> T {
        let i = self.picked(options.len());
        let labels = options.iter().map(|o| spaced(&format!("{o:?}"))).collect();
        let path = std::any::type_name::<T>();
        let ty = path.rsplit("::").next().unwrap_or(path);
        let code = format!("{ty}::{:?}", options[i]);
        self.add(name, Control::Pick(labels, i), code, false);
        options[i]
    }

    /// One of several values with a name and the code for each. The first is the default.
    pub fn named<T: Copy>(&mut self, name: &'static str, options: &[(&str, &str, T)]) -> T {
        let i = self.picked(options.len());
        let labels = options.iter().map(|o| o.0.to_string()).collect();
        self.add(name, Control::Pick(labels, i), options[i].1.into(), false);
        options[i].2
    }

    pub fn icon(&mut self, name: &'static str) -> IconKind {
        self.pick(name, &ICONS)
    }

    /// One of the theme's colours.
    pub fn color(&mut self, name: &'static str) -> Rgba {
        let c = self.theme.colors;
        self.named(
            name,
            &[
                ("Accent", "theme.colors.accent", c.accent),
                ("Success", "theme.colors.success", c.success),
                ("Warning", "theme.colors.warning", c.warning),
                ("Danger", "theme.colors.danger", c.danger),
                ("Info", "theme.colors.info", c.info),
            ],
        )
    }

    pub fn flag(&mut self, name: &'static str, default: bool) -> bool {
        let on = self.arena.auto_bool(self.next_key(), default);
        self.add(name, Control::Flag(on), on.to_string(), !on && !default);
        on
    }

    fn number(&mut self, name: &'static str, v: f32, min: f32, max: f32, step: f32) -> f32 {
        let ratio = self
            .arena
            .auto_ratio(self.next_key(), (v - min) / (max - min));
        let steps = (ratio * (max - min) / step).round();
        // Dividing by the whole number of steps in 1 keeps 0.1 from showing as 0.100000024.
        let value = if step < 1.0 {
            ((min / step).round() + steps) / (1.0 / step).round()
        } else {
            min + steps * step
        };
        let value = value.min(max);
        let control = Control::Number(value, min, max, step);
        self.add(name, control, format!("{value:?}"), false);
        value
    }

    pub fn num(&mut self, name: &'static str, default: f32, min: f32, max: f32) -> f32 {
        let step = match max - min {
            r if r <= 2.0 => 0.05,
            r if r <= 12.0 => 0.1,
            _ => 1.0,
        };
        self.number(name, default, min, max, step)
    }

    /// Like [`Self::num`], for components that count in `f64`.
    pub fn wide(&mut self, name: &'static str, default: f32, min: f32, max: f32) -> f64 {
        let v = self.num(name, default, min, max);
        // Through the decimal text, so 0.1 does not become 0.10000000149.
        format!("{v}").parse().unwrap_or_else(|_| f64::from(v))
    }

    pub fn int<T>(&mut self, name: &'static str, default: i16, min: i16, max: i16) -> T
    where
        T: TryFrom<i64> + Display,
    {
        let v = self.number(name, default.into(), min.into(), max.into(), 1.0);
        let Ok(value) = T::try_from(v as i64) else {
            unreachable!("`{name}` does not fit its type")
        };
        if let Some(knob) = self.list.last_mut() {
            knob.code = value.to_string();
        }
        value
    }

    pub fn text(&mut self, name: &'static str, default: &str) -> String {
        let (value, _) = self.arena.auto_field(self.next_key(), default, None);
        self.add(
            name,
            Control::Text(value.clone()),
            format!("{value:?}"),
            false,
        );
        value
    }

    /// A line of text to put inside a component.
    pub fn words(&mut self, content: &str) -> NodeId {
        text(self.arena, content, self.theme.colors.text_secondary, 13.0)
    }

    /// A place in a list of `count` things: the selected tab, the open page.
    pub fn index(&mut self, name: &'static str, count: usize) -> usize {
        let i = self.picked(count);
        let labels = (0..count).map(|n| n.to_string()).collect();
        self.add(name, Control::Pick(labels, i), i.to_string(), false);
        i
    }

    fn key_of(&self, name: &str) -> u64 {
        let knob = self.list.iter().find(|k| k.name == name);
        knob.expect("the setting is read before it is used").key
    }

    /// Lets a click inside the component flip setting `name`.
    pub fn toggle(&self, name: &str) -> Action {
        Action::from_id(auto_toggle_action(self.key_of(name)))
    }

    /// Lets a click on part `i` of the component choose option `i` of setting `name`.
    pub fn choose(&self, name: &str) -> impl Fn(usize) -> AutoSet + use<> {
        let key = self.key_of(name);
        move |value| AutoSet { key, value }
    }

    /// Lets a click inside the component choose option `value` of setting `name`.
    pub fn set(&self, name: &str, value: u16) -> Action {
        Action::from_id(auto_set_action(self.key_of(name), value))
    }

    /// Lets a click inside the component move setting `name` by `by` options.
    pub fn step(&self, name: &str, by: i16) -> Action {
        Action::from_id(auto_step_action(self.key_of(name), by))
    }

    /// Lets a drag inside the component move setting `name`.
    pub fn drag(&self, name: &str) -> Action {
        Action::from_id(auto_drag_action(self.key_of(name)))
    }

    /// The constructor, as written in this module.
    pub fn start(&mut self, source: &str) {
        self.ctor = code::fill(source, &self.list);
    }

    /// Adds the last setting to the code as a method call.
    pub fn chain(&mut self, method: &str) {
        let Some(knob) = self.list.last() else { return };
        if !knob.quiet {
            self.chain.push(format!(".{method}({})", knob.code));
        }
    }

    pub fn no_theme(&mut self) {
        self.build = ".build(arena)";
    }

    /// Explains a name in the code that the reader has to bring along.
    pub fn note(&mut self, note: &str) {
        self.notes.push(format!("// {note}\n"));
    }

    /// Shows how a value that the constructor uses is made, with the settings filled in.
    pub fn given(&mut self, name: &str, source: &str) {
        self.notes.push(code::binding(name, source, &self.list));
    }

    fn code(&self) -> String {
        let source = format!("{}{}{}", self.ctor, self.chain.concat(), self.build);
        format!("{}{}", self.notes.concat(), code::layout(&source, 0))
    }
}
