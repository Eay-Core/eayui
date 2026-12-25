//! What reached the app lately: clicks, drags, drops and focus changes (#251).

use super::frame::now_ms;
use super::overlay::{EDGE, line, panel};
use super::{DebugTag, InspectSnapshot};
use crate::element::{ActionId, NodeId, NodeKind, UiArena};
use crate::theme::EayTheme;
use std::collections::VecDeque;

/// Events kept; older ones are dropped.
const KEPT: usize = 100;

/// What happened in an [`InspectEvent`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum EventKind {
    /// A click, key or screen reader ran a message.
    Message,
    /// A drag moved over a node.
    Drag,
    /// A drag ended.
    DragEnd,
    /// The keyboard focus moved here.
    Focus,
    /// A node was activated, but nothing listens: its message is gone or of another type.
    Ignored,
}

impl EventKind {
    /// Short name for lists.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Message => "message",
            Self::Drag => "drag",
            Self::DragEnd => "drag end",
            Self::Focus => "focus",
            Self::Ignored => "ignored",
        }
    }
}

/// One entry of [`InspectSnapshot::events`](super::InspectSnapshot::events).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct InspectEvent {
    /// Milliseconds since the first frame; the last time when it repeated.
    pub at_ms: f64,
    /// What happened.
    pub kind: EventKind,
    /// Id of the node's action.
    pub action: ActionId,
    /// Label or text of the node, empty when it has none.
    pub label: String,
    /// Widget the node belongs to, when known.
    pub tag: Option<DebugTag>,
    /// How often it happened in a row.
    pub count: u32,
}

/// Recent events of one window.
#[derive(Default)]
pub(crate) struct EventLog {
    entries: VecDeque<InspectEvent>,
    focus: Option<ActionId>,
}

impl EventLog {
    pub(super) fn entries(&self) -> Vec<InspectEvent> {
        self.entries.iter().cloned().collect()
    }
}

impl UiArena {
    /// Notes `kind` for the node that carries `action`.
    pub(crate) fn log_event(&self, kind: EventKind, action: ActionId) {
        let mut log = self.events.borrow_mut();
        if let Some(last) = log.entries.back_mut()
            && (last.kind, last.action) == (kind, action)
        {
            last.count += 1;
            last.at_ms = now_ms();
            return;
        }
        let (label, tag) = self.describe(action);
        if log.entries.len() == KEPT {
            log.entries.pop_front();
        }
        log.entries.push_back(InspectEvent {
            at_ms: now_ms(),
            kind,
            action,
            label,
            tag,
            count: 1,
        });
    }

    /// Notes a focus change since the last frame.
    pub(super) fn log_focus(&self) {
        let focus = self.keyboard_focus_action;
        let before = std::mem::replace(&mut self.events.borrow_mut().focus, focus);
        if let Some(action) = focus.filter(|_| focus != before) {
            self.log_event(EventKind::Focus, action);
        }
    }

    /// Label and widget of the node with `action`, or of the first ones found inside it.
    fn describe(&self, action: ActionId) -> (String, Option<DebugTag>) {
        let has = |a: Option<ActionId>| a == Some(action);
        let node = self
            .nodes
            .iter()
            .position(|n| has(n.on_click) || has(n.on_drag) || has(n.on_context_menu));
        let (mut label, mut tag) = (String::new(), None);
        let mut open: Vec<_> = node.into_iter().collect();
        while let Some(id) = open.pop() {
            let node = &self.nodes[id];
            tag = tag.or(node.debug);
            if label.is_empty() {
                label = match (&node.accessible, &node.kind) {
                    (Some(a), _) if !a.label.is_empty() => a.label.clone(),
                    (_, NodeKind::Text { content, .. }) => content.chars().take(40).collect(),
                    _ => continue_with(&mut open, &node.children),
                };
            }
        }
        (label, tag)
    }
}

/// Queues `children`, first one next, and finds no label yet.
fn continue_with(open: &mut Vec<usize>, children: &[usize]) -> String {
    open.extend(children.iter().rev());
    String::new()
}

/// Lines of the event list.
const EVENT_LINES: usize = 14;

/// The latest events, newest at the bottom, in the bottom left corner.
pub(super) fn event_list(arena: &mut UiArena, frame: &InspectSnapshot, theme: &EayTheme) -> NodeId {
    let c = &theme.colors;
    let skip = frame.events.len().saturating_sub(EVENT_LINES);
    let mut rows = Vec::new();
    for event in &frame.events[skip..] {
        let mut what = format!("{:7.2}s  {:<9}", event.at_ms / 1000.0, event.kind.name());
        if event.count > 1 {
            what.push_str(&format!("x{} ", event.count));
        }
        if let Some(tag) = event.tag {
            what.push_str(tag.name);
        }
        if !event.label.is_empty() {
            what.push_str(&format!(" {:?}", event.label));
        }
        if let Some(tag) = event.tag {
            let file = tag.file.rsplit(['/', '\\']).next().unwrap_or(tag.file);
            what.push_str(&format!("  {file}:{}", tag.line));
        }
        let color = match event.kind {
            EventKind::Message => c.text,
            EventKind::Ignored => c.warning,
            _ => c.text_secondary,
        };
        rows.push(line(arena, &what, color));
    }
    if rows.is_empty() {
        rows.push(line(
            arena,
            "Click something to see its event",
            c.text_muted,
        ));
    }
    panel(theme)
        .inset(None, None, Some(EDGE), Some(EDGE))
        .children(rows)
        .build(arena)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::element::{Action, div, text};
    use crate::theme::Rgba;

    fn seen(arena: &UiArena) -> Vec<(EventKind, String, u32)> {
        let log = arena.events.borrow();
        log.entries
            .iter()
            .map(|e| (e.kind, e.label.clone(), e.count))
            .collect()
    }

    #[test]
    fn events_name_their_widget_and_repeats_are_counted() {
        let mut arena = UiArena::default();
        let label = text(&mut arena, "Save", Rgba::rgba8(0, 0, 0, 255), 12.0);
        div()
            .debug_label("Button")
            .on_click(Action::from_id(7))
            .child(label)
            .build(&mut arena);
        arena.log_event(EventKind::Message, 7);
        arena.log_event(EventKind::Drag, 9);
        arena.log_event(EventKind::Drag, 9);
        assert_eq!(
            seen(&arena),
            [
                (EventKind::Message, "Save".to_string(), 1),
                (EventKind::Drag, String::new(), 2),
            ]
        );
        let log = arena.events.borrow();
        assert_eq!(log.entries[0].tag.map(|t| t.name), Some("Button"));
    }

    #[test]
    fn focus_is_noted_once_and_old_events_are_dropped() {
        let arena = UiArena {
            keyboard_focus_action: Some(3),
            ..Default::default()
        };
        arena.log_focus();
        arena.log_focus();
        assert_eq!(seen(&arena), [(EventKind::Focus, String::new(), 1)]);
        for i in 0..150 {
            arena.log_event(EventKind::Message, i);
        }
        assert_eq!(seen(&arena).len(), KEPT);
    }
}
