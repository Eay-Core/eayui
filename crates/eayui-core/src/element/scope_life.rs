//! Tells the app when a part of the view appears and disappears (#311).

use super::{ActionId, Message, NodeId, UiArena, message_id};
use std::any::Any;
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

/// The parts of the view that asked for something in the newest frame.
#[derive(Debug, Default)]
pub(crate) struct ScopeLife {
    frame: u64,
    places: usize,
    parts: HashMap<u64, Part>,
    /// The part around the current build position that wants its state dropped.
    pub(crate) forgetful: Option<u64>,
    coming: Vec<(u64, ActionId, Box<dyn Any>)>,
    messages: Vec<Box<dyn Any>>,
}

#[derive(Debug, Default)]
struct Part {
    first_frame: u64,
    frame: Option<u64>,
    /// Build order, so that messages do not follow the order of a hash map.
    place: usize,
    leaving: Vec<(ActionId, Box<dyn Any>)>,
    keys: HashSet<u64>,
    scrolls: HashSet<u64>,
}

impl UiArena {
    /// Sends `msg` to [`crate::EayApp::update`] when the part of the view around this call is
    /// first built. Call it inside [`Self::scope`], in every frame; outside of any scope it means
    /// the window.
    ///
    /// ```
    /// # use eayui_core::{AppHandle, Message, UiArena};
    /// # #[derive(Clone, PartialEq, Eq, Hash)]
    /// # enum Msg { Open(u32), Leave(u32), Loaded(Option<String>) }
    /// # impl Message for Msg {}
    /// # fn load(_: u32) -> String { String::new() }
    /// fn user_page(arena: &mut UiArena, id: u32) {
    ///     arena.scope(("user", id), |arena| {
    ///         arena.on_appear(Msg::Open(id));
    ///         arena.on_disappear(Msg::Leave(id));
    ///         // Build the page.
    ///     });
    /// }
    ///
    /// fn update(handle: &AppHandle, msg: Msg) {
    ///     match msg {
    ///         Msg::Open(id) => {
    ///             let work = handle.run(move |_| load(id), |user| Msg::Loaded(user.ok()));
    ///             handle.replace(("user", id), work);
    ///         }
    ///         Msg::Leave(id) => handle.cancel(("user", id)),
    ///         Msg::Loaded(_) => {}
    ///     }
    /// }
    /// ```
    ///
    /// The key of the scope decides: a page for another user is another part, and a row that moves
    /// within its list stays the same one. When one part replaces another, the messages of the
    /// one that left come first.
    ///
    /// **A part is there as long as `view` builds it**, seen or not: scrolled away, transparent,
    /// or under a dialog. The content of a tab that is not selected leaves if the app does not
    /// build it. Inside `Presence`, a part leaves when its exit animation has ended. A window that
    /// draws no frames keeps its parts, see [`crate::EayApp::on_phase_changed`].
    pub fn on_appear(&mut self, msg: impl Message) {
        let (path, id) = (self.scoped.path, message_id(&msg));
        let is_new = self.part().first_frame == self.scoped.life.frame;
        let coming = &mut self.scoped.life.coming;
        if is_new && !coming.iter().any(|(p, i, _)| (*p, *i) == (path, id)) {
            coming.push((path, id, Box::new(msg)));
        }
    }

    /// Sends `msg` to [`crate::EayApp::update`] when the part of the view around this call is no
    /// longer built, or its window closes, or the app ends. Call it as [`Self::on_appear`]; the
    /// message of the last frame counts.
    pub fn on_disappear(&mut self, msg: impl Message) {
        let id = message_id(&msg);
        let leaving = &mut self.part().leaving;
        if !leaving.iter().any(|(i, _)| *i == id) {
            leaving.push((id, Box::new(msg)));
        }
    }

    /// Drops the state of everything built after this call in the same [`Self::scope`] as soon as
    /// that scope is no longer built: text, toggles, animations, floats and scroll offsets.
    /// Without it, floats and scroll offsets stay as long as the app runs, and the rest for
    /// [`super::WIDGET_STATE_IDLE_SECS`].
    ///
    /// For apps that open many documents. A part that comes back starts from the beginning, so
    /// leave it out where the user expects to find the old scroll position. State whose key is
    /// also used outside the scope is dropped as well.
    pub fn forget_on_disappear(&mut self) {
        self.part();
        self.scoped.life.forgetful = Some(self.scoped.path);
    }

    /// The part at the current build position, marked as built in this frame.
    fn part(&mut self) -> &mut Part {
        let life = &mut self.scoped.life;
        let part = life.parts.entry(self.scoped.path).or_insert_with(|| Part {
            first_frame: life.frame,
            ..Part::default()
        });
        if part.frame != Some(life.frame) {
            part.frame = Some(life.frame);
            part.place = life.places;
            life.places += 1;
            part.leaving.clear();
        }
        part
    }

    /// Notes that `key` belongs to the part around it, if that wants its state dropped or kept.
    pub(crate) fn own_state(&mut self, key: u64) {
        self.keep_key(key);
        if let Some(part) = self.forgetful_part() {
            part.keys.insert(key);
        }
    }

    /// Notes the scroll offsets and measurements of a new node, as [`Self::own_state`].
    pub(crate) fn own_node_state(&mut self, node: NodeId) {
        self.keep_scroll(node);
        if self.scoped.life.forgetful.is_none() {
            return;
        }
        let style = &self.nodes[node].style;
        let scrolls = [style.scroll_id, style.scroll_x_id];
        let keys = [style.measure_key, style.anchor_key];
        if let Some(part) = self.forgetful_part() {
            part.scrolls.extend(scrolls.into_iter().flatten());
            part.keys.extend(keys.into_iter().flatten());
        }
    }

    fn forgetful_part(&mut self) -> Option<&mut Part> {
        let path = self.scoped.life.forgetful?;
        self.scoped.life.parts.get_mut(&path)
    }

    /// Starts a frame. Frames that only animate do not come here, and no part leaves in them.
    pub(crate) fn begin_parts(&mut self) {
        let life = &mut self.scoped.life;
        life.frame += 1;
        life.places = 0;
        life.forgetful = None;
        self.scoped.kept.on = false;
    }

    /// Ends the build of a frame: finds the parts that left and drops what they want dropped.
    pub(crate) fn end_parts(&mut self) {
        self.scoped.kept.on = false;
        let life = &mut self.scoped.life;
        life.forgetful = None;
        let now = Some(life.frame);
        let mut left: Vec<Part> = life
            .parts
            .extract_if(|_, part| part.frame != now)
            .map(|(_, part)| part)
            .collect();
        // What is inside leaves before what is around it.
        left.sort_by_key(|part| Reverse(part.place));
        for part in &mut left {
            let messages = part.leaving.drain(..).map(|(_, msg)| msg);
            life.messages.extend(messages);
        }
        let coming = life.coming.drain(..).map(|(_, _, msg)| msg);
        life.messages.extend(coming);
        for part in left {
            self.forget_part(&part);
        }
    }

    /// The messages of parts that came and left, in order.
    pub(crate) fn take_part_messages(&mut self) -> Vec<Box<dyn Any>> {
        std::mem::take(&mut self.scoped.life.messages)
    }

    /// Lets every part leave, because the window closes, and returns their messages.
    pub(crate) fn close_parts(&mut self) -> Vec<Box<dyn Any>> {
        self.begin_parts();
        self.end_parts();
        self.take_part_messages()
    }

    fn forget_part(&mut self, part: &Part) {
        if !part.keys.is_empty() {
            self.scoped
                .touched
                .retain(|key, _| !part.keys.contains(key));
            self.retain_state(|key| !part.keys.contains(key));
            self.auto_floats.retain(|key, _| !part.keys.contains(key));
            if let Some(key) = self.auto_field_focus.filter(|key| part.keys.contains(key)) {
                self.blur_auto_field(key);
            }
        }
        for id in &part.scrolls {
            self.scroll_offsets.remove(id);
            self.visual_scroll_offsets.remove(id);
            self.scroll_offsets_x.remove(id);
            self.visual_scroll_offsets_x.remove(id);
        }
    }
}
