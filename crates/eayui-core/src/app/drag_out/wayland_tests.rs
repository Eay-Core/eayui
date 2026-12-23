//! A real drag on a desktop without a screen. CI runs it in Sway.

use super::*;
use std::io::Read;
use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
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

/// The app that takes the files, which here shares the window they come from.
#[derive(Default)]
struct Taker {
    accepts: bool,
    offer: Option<WlDataOffer>,
    reader: Option<JoinHandle<String>>,
}

impl Dispatch<WlDataDevice, ()> for Taker {
    fn event(
        taker: &mut Self,
        _: &WlDataDevice,
        event: wl_data_device::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            wl_data_device::Event::Enter {
                serial,
                id: Some(offer),
                ..
            } => {
                if taker.accepts {
                    offer.accept(serial, Some(FILES.into()));
                    offer.set_actions(DndAction::Copy, DndAction::Copy);
                }
                taker.offer = Some(offer);
            }
            wl_data_device::Event::Drop => {
                let offer = taker.offer.as_ref().expect("a drop follows an offer");
                let (mut ours, theirs) = UnixStream::pair().unwrap();
                offer.receive(FILES.into(), theirs.as_fd());
                offer.finish();
                drop(theirs);
                taker.reader = Some(std::thread::spawn(move || {
                    let mut files = String::new();
                    ours.read_to_string(&mut files).unwrap();
                    files
                }));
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

delegate_noop!(Taker: ignore WlDataOffer);
delegate_noop!(Taker: ignore WlSeat);
delegate_noop!(Taker: WlDataDeviceManager);
delegate_noop!(Taker: ZwlrVirtualPointerManagerV1);
delegate_noop!(Taker: ZwlrVirtualPointerV1);

struct Desk {
    link: Link,
    queue: EventQueue<Taker>,
    taker: Taker,
    mouse: ZwlrVirtualPointerV1,
}

impl Desk {
    fn open(window: &Window) -> Self {
        let link = Link::open(window).expect("a Wayland desktop with drag and drop");
        let (globals, queue) = registry_queue_init::<Taker>(&link.connection).unwrap();
        let handle = queue.handle();
        let seat: WlSeat = globals.bind(&handle, 1..=1, ()).unwrap();
        let manager: WlDataDeviceManager = globals.bind(&handle, 3..=3, ()).unwrap();
        manager.get_data_device(&seat, &handle, ());
        let mice: ZwlrVirtualPointerManagerV1 = globals.bind(&handle, 1..=1, ()).unwrap();
        let mouse = mice.create_virtual_pointer(Some(&seat), &handle, ());
        Self {
            link,
            queue,
            taker: Taker::default(),
            mouse,
        }
    }

    fn point(&self, percent: u32) {
        self.mouse.motion_absolute(0, percent, percent, 100, 100);
        self.mouse.frame();
    }

    fn button(&self, state: ButtonState) {
        self.mouse.button(0, LEFT, state);
        self.mouse.frame();
    }
}

#[derive(Default)]
struct Test {
    window: Option<Arc<Window>>,
    desk: Option<Desk>,
    step: usize,
    next: Option<Instant>,
    ended: Vec<DragOutcome>,
    received: String,
}

fn picture() -> Picture {
    Picture {
        width: 64,
        height: 64,
        bgra: vec![255; 64 * 64 * 4],
    }
}

impl Test {
    /// One movement of the hand. The first drag is refused, the second one taken.
    fn act(&mut self) {
        let (window, desk) = (self.window.as_ref().unwrap(), self.desk.as_mut().unwrap());
        match self.step {
            0 | 5 => desk.point(50),
            1 | 6 => desk.button(ButtonState::Pressed),
            2 | 7 => {
                desk.taker.accepts = self.step == 7;
                let files = DragOut::files(["/tmp/a b.txt"]);
                assert!(desk.link.start(window, files, &picture(), 1.0));
            }
            3 | 8 => desk.point(52),
            4 | 9 => desk.button(ButtonState::Released),
            _ => {}
        }
        self.step += 1;
    }
}

impl ApplicationHandler for Test {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window = event_loop.create_window(Window::default_attributes());
        let window = Arc::new(window.unwrap());
        self.desk = Some(Desk::open(&window));
        window.request_redraw();
        self.window = Some(window);
    }

    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        if matches!(event, WindowEvent::RedrawRequested) && self.next.is_none() {
            // Something to see, or the desktop does not show the window.
            let link = &self.desk.as_ref().unwrap().link;
            let surface = link.surface(self.window.as_ref().unwrap()).unwrap();
            let (unused, buffer) = link.icon(&picture(), &link.queue.handle()).unwrap();
            unused.destroy();
            surface.attach(Some(&buffer), 0, 0);
            surface.damage(0, 0, i32::MAX, i32::MAX);
            surface.commit();
            self.next = Some(Instant::now() + Duration::from_secs(1));
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let desk = self.desk.as_mut().unwrap();
        desk.queue.dispatch_pending(&mut desk.taker).unwrap();
        desk.link.connection.flush().unwrap();
        if let Some(outcome) = desk.link.poll() {
            self.ended.push(outcome);
        }
        if let Some(reader) = desk.taker.reader.take_if(|reader| reader.is_finished()) {
            self.received = reader.join().unwrap();
        }
        if self.next.is_some_and(|next| Instant::now() > next) {
            self.act();
            self.next = Some(Instant::now() + Duration::from_millis(300));
        }
        if self.step > 14 {
            event_loop.exit();
        }
        let soon = Instant::now() + Duration::from_millis(10);
        event_loop.set_control_flow(ControlFlow::WaitUntil(soon));
    }

    fn exiting(&mut self, _: &ActiveEventLoop) {
        self.desk = None;
    }
}

#[test]
#[ignore = "needs a Wayland desktop with virtual pointers"]
fn a_wayland_desktop_drops_the_files() {
    let event_loop = EventLoop::builder().with_any_thread(true).build().unwrap();
    let mut test = Test::default();
    event_loop.run_app(&mut test).unwrap();
    assert_eq!(test.ended, [DragOutcome::Cancelled, DragOutcome::Dropped]);
    assert_eq!(test.received, "file:///tmp/a%20b.txt\r\n");
}
