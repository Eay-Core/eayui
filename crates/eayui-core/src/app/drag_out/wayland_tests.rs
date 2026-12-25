//! A real drag from one app to another, on a desktop without a screen. CI runs it in Sway.

use super::*;
use std::io::Read;
use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use wayland_protocols::xdg::shell::client::{
    xdg_surface::{self, XdgSurface},
    xdg_toplevel::XdgToplevel,
    xdg_wm_base::{self, XdgWmBase},
};
use wayland_protocols_wlr::virtual_pointer::v1::client::{
    zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1,
    zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1,
};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::platform::wayland::EventLoopBuilderExtWayland;
use winit::window::WindowId;

const FILES: &str = "text/uri-list";
/// Width and height of what the windows show, in pixels: enough to fill half of Sway's 1280x720
/// screen, because it leaves a smaller picture in the corner.
const SIZE: u16 = 800;

fn picture() -> Picture {
    Picture {
        width: SIZE,
        height: SIZE,
        bgra: vec![255; usize::from(SIZE).pow(2) * 4],
    }
}

/// The other app, with a connection of its own.
struct Taker {
    surface: WlSurface,
    buffer: WlBuffer,
    accepts: Arc<AtomicBool>,
    offer: Option<WlDataOffer>,
    files: Option<String>,
}

/// Shows a window, refuses drops until `accepts`, and returns the files that are dropped.
fn take_files(accepts: Arc<AtomicBool>) -> String {
    let connection = Connection::connect_to_env().unwrap();
    let (globals, mut queue) = registry_queue_init::<Taker>(&connection).unwrap();
    let handle = queue.handle();
    let compositor: WlCompositor = globals.bind(&handle, 4..=4, ()).unwrap();
    let shm: WlShm = globals.bind(&handle, 1..=1, ()).unwrap();
    let seat: WlSeat = globals.bind(&handle, 1..=1, ()).unwrap();
    let manager: WlDataDeviceManager = globals.bind(&handle, 3..=3, ()).unwrap();
    let shell: XdgWmBase = globals.bind(&handle, 1..=1, ()).unwrap();
    manager.get_data_device(&seat, &handle, ());

    let picture = picture();
    let (side, bytes) = (i32::from(SIZE), i32::try_from(picture.bgra.len()).unwrap());
    let file = shared_file(&picture.bgra).unwrap();
    let pool = shm.create_pool(file.as_fd(), bytes, &handle, ());
    let format = Format::Argb8888;
    let buffer = pool.create_buffer(0, side, side, side * 4, format, &handle, ());
    let surface = compositor.create_surface(&handle, ());
    let window = shell.get_xdg_surface(&surface, &handle, ());
    window.get_toplevel(&handle, ());
    surface.commit();
    let mut taker = Taker {
        surface,
        buffer,
        accepts,
        offer: None,
        files: None,
    };
    loop {
        queue.blocking_dispatch(&mut taker).unwrap();
        if let Some(files) = taker.files.take() {
            // Sway drops what it has not read when an app leaves, and then the drag is cancelled.
            queue.roundtrip(&mut taker).unwrap();
            return files;
        }
    }
}

impl Dispatch<WlDataDevice, ()> for Taker {
    fn event(
        taker: &mut Self,
        _: &WlDataDevice,
        event: wl_data_device::Event,
        (): &(),
        connection: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            wl_data_device::Event::Enter {
                serial,
                id: Some(offer),
                ..
            } => {
                if taker.accepts.load(Ordering::Relaxed) {
                    offer.accept(serial, Some(FILES.into()));
                    offer.set_actions(DndAction::Copy, DndAction::Copy);
                }
                taker.offer = Some(offer);
            }
            wl_data_device::Event::Drop => {
                let offer = taker.offer.take().expect("a drop follows an offer");
                let (mut ours, theirs) = UnixStream::pair().unwrap();
                offer.receive(FILES.into(), theirs.as_fd());
                connection.flush().unwrap();
                drop(theirs);
                let mut files = String::new();
                ours.read_to_string(&mut files).unwrap();
                offer.finish();
                offer.destroy();
                taker.files = Some(files);
            }
            wl_data_device::Event::Leave => {
                if let Some(offer) = taker.offer.take() {
                    offer.destroy();
                }
            }
            _ => {}
        }
    }

    event_created_child!(Taker, WlDataDevice, [
        wl_data_device::EVT_DATA_OFFER_OPCODE => (WlDataOffer, ()),
    ]);
}

impl Dispatch<XdgSurface, ()> for Taker {
    fn event(
        taker: &mut Self,
        window: &XdgSurface,
        event: xdg_surface::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let xdg_surface::Event::Configure { serial } = event {
            window.ack_configure(serial);
            show(&taker.surface, &taker.buffer);
        }
    }
}

impl Dispatch<XdgWmBase, ()> for Taker {
    fn event(
        _: &mut Self,
        shell: &XdgWmBase,
        event: xdg_wm_base::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let xdg_wm_base::Event::Ping { serial } = event {
            shell.pong(serial);
        }
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for Taker {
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

delegate_noop!(Taker: ignore XdgToplevel);
delegate_noop!(Taker: ignore WlDataOffer);
delegate_noop!(Taker: ignore WlSurface);
delegate_noop!(Taker: ignore WlBuffer);
delegate_noop!(Taker: ignore WlShm);
delegate_noop!(Taker: ignore WlSeat);
delegate_noop!(Taker: WlShmPool);
delegate_noop!(Taker: WlCompositor);
delegate_noop!(Taker: WlDataDeviceManager);
delegate_noop!(State: ZwlrVirtualPointerManagerV1);
delegate_noop!(State: ZwlrVirtualPointerV1);

/// A window without content stays hidden.
fn show(surface: &WlSurface, buffer: &WlBuffer) {
    surface.attach(Some(buffer), 0, 0);
    surface.damage(0, 0, i32::MAX, i32::MAX);
    surface.commit();
}

/// The hand on the mouse.
struct Mouse(ZwlrVirtualPointerV1);

impl Mouse {
    fn new(link: &Link) -> Self {
        let (globals, _) = registry_queue_init::<State>(&link.connection).unwrap();
        let handle = link.queue.handle();
        let mice: ZwlrVirtualPointerManagerV1 = globals.bind(&handle, 1..=1, ()).unwrap();
        Self(mice.create_virtual_pointer(Some(&link.seat), &handle, ()))
    }

    /// `x` in percent of the screen, halfway down.
    fn point(&self, x: u32) {
        self.0.motion_absolute(0, x, 50, 100, 100);
        self.0.frame();
    }

    fn button(&self, state: ButtonState) {
        self.0.button(0, LEFT, state);
        self.0.frame();
    }
}

#[derive(Default)]
struct Test {
    window: Option<Window>,
    link: Option<(Link, Mouse)>,
    accepts: Arc<AtomicBool>,
    taker: Option<JoinHandle<String>>,
    step: usize,
    next: Option<Instant>,
    ended: Vec<DragOutcome>,
}

impl Test {
    /// One movement of the hand. The first drag is refused, the second one taken.
    fn act(&mut self) {
        let (link, mouse) = self.link.as_mut().unwrap();
        match self.step {
            // Sway puts the new window to the right of this one.
            0 => {
                let accepts = self.accepts.clone();
                self.taker = Some(std::thread::spawn(move || take_files(accepts)));
            }
            3 | 9 => mouse.point(25),
            4 | 10 => mouse.button(ButtonState::Pressed),
            5 | 11 => {
                self.accepts.store(self.step == 11, Ordering::Relaxed);
                let files = DragOut::files(["/tmp/a b.txt"]);
                let window = self.window.as_ref().unwrap();
                assert!(link.start(window, files, &picture(), 1.0));
            }
            6 | 12 => mouse.point(75),
            7 | 13 => mouse.point(76),
            8 | 14 => mouse.button(ButtonState::Released),
            _ => {}
        }
        self.step += 1;
    }
}

impl ApplicationHandler for Test {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window = event_loop.create_window(Window::default_attributes());
        let window = window.unwrap();
        let link = Link::open(&window).expect("a Wayland desktop with drag and drop");
        let mouse = Mouse::new(&link);
        self.link = Some((link, mouse));
        window.request_redraw();
        self.window = Some(window);
    }

    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        if matches!(event, WindowEvent::RedrawRequested) && self.next.is_none() {
            let (link, _) = self.link.as_ref().unwrap();
            let surface = link.surface(self.window.as_ref().unwrap()).unwrap();
            let (unused, buffer) = link.icon(&picture(), &link.queue.handle()).unwrap();
            unused.destroy();
            show(&surface, &buffer);
            self.next = Some(Instant::now());
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let (link, _) = self.link.as_mut().unwrap();
        self.ended.extend(link.poll());
        if self.next.is_some_and(|next| Instant::now() > next) {
            self.act();
            self.next = Some(Instant::now() + Duration::from_millis(300));
        }
        if self.step > 18 {
            event_loop.exit();
        }
        let soon = Instant::now() + Duration::from_millis(10);
        event_loop.set_control_flow(ControlFlow::WaitUntil(soon));
    }

    fn exiting(&mut self, _: &ActiveEventLoop) {
        self.link = None;
    }
}

#[test]
#[ignore = "needs a Wayland desktop with virtual pointers"]
fn a_wayland_desktop_drops_the_files() {
    let event_loop = EventLoop::builder().with_any_thread(true).build().unwrap();
    let mut test = Test::default();
    event_loop.run_app(&mut test).unwrap();
    assert_eq!(test.ended, [DragOutcome::Cancelled, DragOutcome::Dropped]);
    let files = test.taker.unwrap().join().unwrap();
    assert_eq!(files, "file:///tmp/a%20b.txt\r\n");
}
