//! State of the arena that outlives the app (#312).

use super::auto_field::AutoField;
use super::{NodeId, UiArena};
use std::collections::{HashMap, HashSet};

/// What [`UiArena::keep_state`] covers, and what the last run left.
#[derive(Debug, Default)]
pub(crate) struct KeptState {
    /// Whether what is built now is kept.
    pub(crate) on: bool,
    keys: HashSet<u64>,
    scrolls: HashSet<u64>,
    /// Lines of the last run whose widget was not built yet, by `(is a scroll offset, key)`. They
    /// are saved again, so that a page that nobody opens keeps its state.
    // shortcut: lines of widgets that no longer exist stay too, add an age when files grow.
    waiting: HashMap<(bool, u64), Vec<(String, String)>>,
}

impl UiArena {
    /// Keeps the state of everything built after this call in the same [`Self::scope`] until the
    /// app runs again: text the user typed, toggles, numbers, pane sizes and scroll offsets. The
    /// app has to have a [`crate::EayApp::state_id`]. Call it in every frame.
    ///
    /// ```
    /// # use eayui_core::UiArena;
    /// # fn draft(_: &mut UiArena) {}
    /// # fn view(arena: &mut UiArena) {
    /// arena.scope("new message", |arena| {
    ///     arena.keep_state();
    ///     draft(arena);
    /// });
    /// # }
    /// ```
    ///
    /// A text field reports its text with [`crate::EayApp::on_field_change`] when it comes back.
    /// Never kept: password fields, fields whose text the app owns ([`Self::text_field`]), and
    /// windows other than the main one.
    ///
    /// State finds its widget by the scope and the build order inside it. Give each part a scope
    /// of its own, so that an update of the app that moves widgets around elsewhere does not mix
    /// them up. Leave out menus and dialogs that should not be open at the next start.
    pub fn keep_state(&mut self) {
        self.scoped.kept.on = true;
    }

    /// Notes that `key` is in use, and brings back what the last run left for it.
    pub(crate) fn keep_key(&mut self, key: u64) {
        if self.scoped.kept.on {
            self.scoped.kept.keys.insert(key);
        }
        for (kind, value) in self.take_waiting(false, key) {
            self.restore_value(&kind, key, &value);
        }
    }

    /// [`Self::keep_key`] for the scroll offsets of a new node.
    pub(crate) fn keep_scroll(&mut self, node: NodeId) {
        let style = &self.nodes[node].style;
        for id in [style.scroll_id, style.scroll_x_id].into_iter().flatten() {
            if self.scoped.kept.on {
                self.scoped.kept.scrolls.insert(id);
            }
            for (kind, value) in self.take_waiting(true, id) {
                self.restore_value(&kind, id, &value);
                // What was built before this node still used the start of the content.
                self.redraw_after(std::time::Duration::ZERO);
            }
        }
    }

    fn take_waiting(&mut self, scroll: bool, key: u64) -> Vec<(String, String)> {
        let kept = &mut self.scoped.kept;
        if kept.waiting.is_empty() {
            return Vec::new();
        }
        let lines = kept.waiting.remove(&(scroll, key)).unwrap_or_default();
        if !lines.is_empty() {
            // Kept once more, also if the part does not ask for it in this frame.
            let set = if scroll {
                &mut kept.scrolls
            } else {
                &mut kept.keys
            };
            set.insert(key);
        }
        lines
    }

    fn restore_value(&mut self, kind: &str, key: u64, value: &str) {
        let number = || value.parse::<f32>().ok().filter(|n| n.is_finite());
        match kind {
            "bool" => {
                if let Ok(on) = value.parse() {
                    self.auto_bools.insert(key, on);
                }
            }
            "int" => {
                if let Ok(n) = value.parse() {
                    self.auto_ints.insert(key, (n, i64::MIN, i64::MAX));
                }
            }
            "ratio" => {
                if let Some(n) = number() {
                    self.auto_ratios.insert(key, n.clamp(0.0, 1.0));
                }
            }
            "float" => {
                if let Some(n) = number() {
                    self.auto_floats.insert(key, n);
                }
            }
            "text" => {
                self.auto_fields
                    .insert(key, AutoField::restored(&unescape(value)));
            }
            "scroll" => {
                if let Some(n) = number() {
                    self.scroll_offsets.insert(key, n.max(0.0));
                    self.visual_scroll_offsets.insert(key, n.max(0.0));
                }
            }
            "scroll-x" => {
                if let Some(n) = number() {
                    self.scroll_offsets_x.insert(key, n.max(0.0));
                    self.visual_scroll_offsets_x.insert(key, n.max(0.0));
                }
            }
            _ => {}
        }
    }

    /// The kept state, one `kind key value` in each line.
    pub(crate) fn kept_lines(&self) -> String {
        let kept = &self.scoped.kept;
        let mut lines = Vec::new();
        for key in &kept.keys {
            let mut line = |kind: &str, value: Option<String>| {
                lines.extend(value.map(|value| format!("{kind} {key} {value}\n")));
            };
            line("bool", self.auto_bools.get(key).map(bool::to_string));
            line("int", self.auto_ints.get(key).map(|n| n.0.to_string()));
            line("ratio", self.auto_ratios.get(key).map(f32::to_string));
            line("float", self.auto_floats.get(key).map(f32::to_string));
            let text = self.auto_fields.get(key).and_then(AutoField::text_to_keep);
            line("text", text.map(escape));
        }
        for id in &kept.scrolls {
            let offsets = [
                ("scroll", self.scroll_offsets.get(id)),
                ("scroll-x", self.scroll_offsets_x.get(id)),
            ];
            for (kind, offset) in offsets {
                lines.extend(offset.map(|at| format!("{kind} {id} {at}\n")));
            }
        }
        for ((_, key), waiting) in &kept.waiting {
            for (kind, value) in waiting {
                lines.push(format!("{kind} {key} {value}\n"));
            }
        }
        // The same state gives the same text, so that it is not written again.
        lines.sort_unstable();
        lines.concat()
    }

    /// Hands out these lines of [`Self::kept_lines`] as their widgets are built. Lines that make
    /// no sense are left out.
    pub(crate) fn restore_lines(&mut self, lines: &str) {
        for line in lines.lines() {
            let mut parts = line.splitn(3, ' ');
            let (Some(kind), Some(Ok(key)), Some(value)) =
                (parts.next(), parts.next().map(str::parse), parts.next())
            else {
                continue;
            };
            self.scoped
                .kept
                .waiting
                .entry((kind.starts_with("scroll"), key))
                .or_default()
                .push((kind.into(), value.into()));
        }
    }
}

impl AutoField {
    /// A field that continues with the text of the last run, which the app has not heard yet.
    fn restored(text: &str) -> Self {
        let mut field = Self::new(text, None);
        field.changed = true;
        field
    }

    /// The text, if the user typed it and it is no password.
    fn text_to_keep(&self) -> Option<&str> {
        let own = !self.secret && !self.read_only && self.synced.is_none();
        own.then_some(self.buf.text.as_str())
    }
}

fn escape(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

fn unescape(line: &str) -> String {
    let mut chars = line.chars();
    let mut text = String::with_capacity(line.len());
    while let Some(c) = chars.next() {
        text.extend(match c {
            '\\' => match chars.next() {
                Some('n') => Some('\n'),
                Some('r') => Some('\r'),
                other => other,
            },
            c => Some(c),
        });
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_should_come_back_as_it_was() {
        for text in ["", "a\\nb", "two\nlines\\", "\r\n", "emoji 🎉 \\\\"] {
            assert!(!escape(text).contains(['\n', '\r']));
            assert_eq!(unescape(&escape(text)), text);
        }
    }
}
