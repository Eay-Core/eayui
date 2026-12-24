//! The source side of Wayland's drag and drop.
//!
//! Only the client that has the mouse may start a drag, and only with the number of the press.
//! winit keeps that number to itself, so this listens to the mouse on winit's own connection,
//! with a queue of its own.

use super::preview::Picture;
use crate::element::{DragOut, DragOutcome};
use std::fs::File;
use std::io::Write;
use std::os::fd::AsFd;
use wayland_client::backend::{Backend, ObjectId};
use wayland_client::globals::{GlobalList, GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_data_device::{self, WlDataDevice};
use wayland_client::protocol::wl_data_device_manager::{DndAction, WlDataDeviceManager};
use wayland_client::protocol::wl_data_offer::WlDataOffer;
use wayland_client::protocol::wl_data_source::{self, WlDataSource};
use wayland_client::protocol::wl_pointer::{self, ButtonState, WlPointer};
use wayland_client::protocol::wl_seat::{self, Capability, WlSeat};
use wayland_client::protocol::wl_shm::{Format, WlShm};
use wayland_client::protocol::{
    wl_buffer::WlBuffer, wl_compositor::WlCompositor, wl_registry::WlRegistry,
    wl_shm_pool::WlShmPool, wl_surface::WlSurface,
};
use wayland_client::{
    Connection, Dispatch, EventQueue, Proxy, QueueHandle, WEnum, delegate_noop, event_created_child,
};
use winit::raw_window_handle::{
    HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle,
};
use winit::window::Window;

/// `BTN_LEFT`
const LEFT: u32 = 0x110;
/// Distance of the label from the pointer.
const OFFSET: i32 = 12;

/// Listens for mouse presses and starts drags with them.
pub(in crate::app) struct Link {
    connection: Connection,
    queue: EventQueue<State>,
    state: State,
    manager: WlDataDeviceManager,
    compositor: WlCompositor,
    shm: WlShm,
    seat: WlSeat,
    drag: Option<Drag>,
}

/// What lives as long as one drag.
struct Drag {
    device: WlDataDevice,
    source: WlDataSource,
    icon: Option<(WlSurface, WlBuffer)>,
}

impl Drop for Drag {
    fn drop(&mut self) {
        self.source.destroy();
        self.device.release();
        if let Some((surface, buffer)) = &self.icon {
            surface.destroy();
            buffer.destroy();
        }
    }
}

#[derive(Default)]
struct State {
    pointer: Option<WlPointer>,
    /// Number of the press that is held.
    press: Option<u32>,
    formats: Vec<(&'static str, Vec<u8>)>,
    outcome: Option<DragOutcome>,
    /// What the desktop offers this window: the clipboard, and the drag itself while it is over
    /// the window it came from. Unused, but destroying the latter at once would end the drag.
    offers: Vec<WlDataOffer>,
}

impl State {
    fn forget_offers(&mut self) {
        for offer in self.offers.drain(..) {
            offer.destroy();
        }
    }
}

impl Link {
    /// `None` where this is not Wayland or the desktop cannot do it.
    pub(in crate::app) fn open(window: &Window) -> Option<Self> {
        let RawDisplayHandle::Wayland(display) = window.display_handle().ok()?.as_raw() else {
            return None;
        };
        // SAFETY: winit's display is live. The runner drops this link before the event loop.
        let backend = unsafe { Backend::from_foreign_display(display.display.as_ptr().cast()) };
        let connection = Connection::from_backend(backend);
        let (globals, queue): (GlobalList, EventQueue<State>) =
            registry_queue_init(&connection).ok()?;
        let handle = queue.handle();
        // Version 3 is the first that tells when a drag ends.
        let manager = globals.bind(&handle, 3..=3, ()).ok()?;
        let compositor = globals.bind(&handle, 3..=4, ()).ok()?;
        let shm = globals.bind(&handle, 1..=1, ()).ok()?;
        let seat = globals.bind(&handle, 1..=5, ()).ok()?;
        connection.flush().ok()?;
        Some(Self {
            connection,
            queue,
            state: State::default(),
            manager,
            compositor,
            shm,
            seat,
            drag: None,
        })
    }

    pub(in crate::app) fn dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// Handles what arrived. Returns how the drag ended when it did.
    pub(in crate::app) fn poll(&mut self) -> Option<DragOutcome> {
        if self.queue.dispatch_pending(&mut self.state).is_err() && self.drag.is_some() {
            self.state.outcome = Some(DragOutcome::Cancelled);
        }
        let outcome = self.state.outcome.take()?;
        self.drag.take()?;
        self.state.forget_offers();
        self.state.formats.clear();
        let _ = self.connection.flush();
        Some(outcome)
    }

    pub(in crate::app) fn start(
        &mut self,
        window: &Window,
        content: DragOut,
        picture: &Picture,
        scale: f32,
    ) -> bool {
        // winit has read the press already, so its number waits in this queue.
        let _ = self.queue.dispatch_pending(&mut self.state);
        self.state.outcome = None;
        let (Some(press), Some(origin)) = (self.state.press.take(), self.surface(window)) else {
            return false;
        };
        let handle = self.queue.handle();
        self.state.formats = super::formats(&content);
        let source = self.manager.create_data_source(&handle, ());
        for (name, _) in &self.state.formats {
            source.offer((*name).into());
        }
        source.set_actions(DndAction::Copy);
        let device = self.manager.get_data_device(&self.seat, &handle, ());
        let icon = self.icon(picture, &handle);
        let surface = icon.as_ref().map(|(surface, _)| surface);
        device.start_drag(Some(&source), &origin, surface, press);
        if let Some((surface, buffer)) = &icon {
            // The surface becomes the drag's icon above; a buffer before that is an error.
            surface.set_buffer_scale((scale.round() as i32).max(1));
            surface.attach(Some(buffer), OFFSET, OFFSET);
            surface.damage(0, 0, i32::MAX, i32::MAX);
            surface.commit();
        }
        self.drag = Some(Drag {
            device,
            source,
            icon,
        });
        self.connection.flush().is_ok()
    }

    /// winit's surface of a window.
    fn surface(&self, window: &Window) -> Option<WlSurface> {
        let RawWindowHandle::Wayland(handle) = window.window_handle().ok()?.as_raw() else {
            return None;
        };
        // SAFETY: the window is live, and so is its surface.
        let id = unsafe {
            ObjectId::from_ptr(WlSurface::interface(), handle.surface.as_ptr().cast()).ok()?
        };
        WlSurface::from_id(&self.connection, id).ok()
    }

    /// The label under the pointer. A drag works without it.
    fn icon(
        &self,
        picture: &Picture,
        handle: &QueueHandle<State>,
    ) -> Option<(WlSurface, WlBuffer)> {
        let file = shared_file(&picture.bgra).ok()?;
        let (width, height) = (i32::from(picture.width), i32::from(picture.height));
        let size = i32::try_from(picture.bgra.len()).ok()?;
        let pool = self.shm.create_pool(file.as_fd(), size, handle, ());
        // Both sides are little-endian here, where this format is blue, green, red, alpha.
        let format = Format::Argb8888;
        let buffer = pool.create_buffer(0, width, height, width * 4, format, handle, ());
        pool.destroy();
        Some((self.compositor.create_surface(handle, ()), buffer))
    }
}

/// A file without a name that the desktop can map.
fn shared_file(data: &[u8]) -> std::io::Result<File> {
    let folder = std::env::var_os("XDG_RUNTIME_DIR").ok_or(std::io::ErrorKind::NotFound)?;
    let path = std::path::Path::new(&folder).join(format!("eayui-drag-{}", std::process::id()));
    let mut file = File::options()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&path)?;
    std::fs::remove_file(&path)?;
    file.write_all(data)?;
    Ok(file)
}

impl Dispatch<WlSeat, ()> for State {
    fn event(
        state: &mut Self,
        seat: &WlSeat,
        event: wl_seat::Event,
        (): &(),
        _: &Connection,
        handle: &QueueHandle<Self>,
    ) {
        if let wl_seat::Event::Capabilities {
            capabilities: WEnum::Value(can),
        } = event
        {
            let mouse = can.contains(Capability::Pointer);
            if !mouse && let Some(pointer) = state.pointer.take() {
                state.press = None;
                if pointer.version() >= 3 {
                    pointer.release();
                }
            } else if mouse && state.pointer.is_none() {
                state.pointer = Some(seat.get_pointer(handle, ()));
            }
        }
    }
}

impl Dispatch<WlPointer, ()> for State {
    fn event(
        state: &mut Self,
        _: &WlPointer,
        event: wl_pointer::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_pointer::Event::Button {
            serial,
            button: LEFT,
            state: button,
            ..
        } = event
        {
            state.press = (button == WEnum::Value(ButtonState::Pressed)).then_some(serial);
        }
    }
}

impl Dispatch<WlDataSource, ()> for State {
    fn event(
        state: &mut Self,
        _: &WlDataSource,
        event: wl_data_source::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            wl_data_source::Event::Send { mime_type, fd } => {
                let known = state.formats.iter().find(|(name, _)| *name == mime_type);
                if let Some((_, data)) = known {
                    let data = data.clone();
                    // The other app may read slowly.
                    std::thread::spawn(move || {
                        let _ = File::from(fd).write_all(&data);
                    });
                }
            }
            wl_data_source::Event::DndFinished => state.outcome = Some(DragOutcome::Dropped),
            // Sway also sends this right after a drop that worked.
            wl_data_source::Event::Cancelled => {
                state.outcome.get_or_insert(DragOutcome::Cancelled);
            }
            _ => {}
        }
    }
}

impl Dispatch<WlDataDevice, ()> for State {
    fn event(
        state: &mut Self,
        _: &WlDataDevice,
        event: wl_data_device::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            wl_data_device::Event::DataOffer { id } => state.offers.push(id),
            wl_data_device::Event::Leave => state.forget_offers(),
            _ => {}
        }
    }

    event_created_child!(State, WlDataDevice, [
        wl_data_device::EVT_DATA_OFFER_OPCODE => (WlDataOffer, ()),
    ]);
}

impl Dispatch<WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: <WlRegistry as Proxy>::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

delegate_noop!(State: ignore WlDataOffer);
delegate_noop!(State: ignore WlSurface);
delegate_noop!(State: ignore WlBuffer);
delegate_noop!(State: ignore WlShm);
delegate_noop!(State: WlShmPool);
delegate_noop!(State: WlCompositor);
delegate_noop!(State: WlDataDeviceManager);

#[cfg(test)]
#[path = "wayland_tests.rs"]
mod tests;
