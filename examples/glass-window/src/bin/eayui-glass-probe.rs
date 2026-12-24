//! Temporary: does a host backdrop brush with its own clip stay blurred in an inactive window?
#![allow(missing_docs)]

#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() -> windows::core::Result<()> {
    use windows::Foundation::Numerics::{Vector2, Vector3};
    use windows::UI::Color;
    use windows::UI::Composition::Compositor;
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::Graphics::Dwm::{DWMWA_USE_HOSTBACKDROPBRUSH, DwmSetWindowAttribute};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
    use windows::Win32::System::WinRT::{
        CreateDispatcherQueueController, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT,
        DispatcherQueueOptions,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, MSG, RegisterClassW,
        WNDCLASSW, WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
    };
    use windows::core::{Interface, w};

    unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        // SAFETY: passes the message on as it came.
        unsafe { DefWindowProcW(h, m, w, l) }
    }

    // SAFETY: plain Win32 calls on this thread, whose locals outlive them.
    unsafe {
        let _queue = CreateDispatcherQueueController(DispatcherQueueOptions {
            dwSize: size_of::<DispatcherQueueOptions>() as u32,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_STA,
        })?;
        let instance = GetModuleHandleW(None)?.into();
        let class = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: instance,
            lpszClassName: w!("probe"),
            ..Default::default()
        };
        RegisterClassW(&raw const class);
        let hwnd = CreateWindowExW(
            WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOPMOST,
            w!("probe"),
            w!("eayui glass window"),
            WS_POPUP | WS_VISIBLE,
            200,
            200,
            480,
            320,
            None,
            None,
            instance,
            None,
        )?;
        let on = 1i32;
        let set =
            DwmSetWindowAttribute(hwnd, DWMWA_USE_HOSTBACKDROPBRUSH, (&raw const on).cast(), 4);
        eprintln!("brush attribute: {set:?}");
        let compositor = Compositor::new()?;
        let target = compositor
            .cast::<ICompositorDesktopInterop>()?
            .CreateDesktopWindowTarget(hwnd, false)?;
        let root = compositor.CreateContainerVisual()?;
        target.SetRoot(&root)?;
        let glass = compositor.CreateSpriteVisual()?;
        glass.SetSize(Vector2 { X: 400.0, Y: 240.0 })?;
        glass.SetOffset(Vector3 {
            X: 40.0,
            Y: 0.0,
            Z: 0.0,
        })?;
        glass.SetBrush(&compositor.CreateHostBackdropBrush()?)?;
        let clip = compositor.CreateRectangleClip()?;
        clip.SetRight(400.0)?;
        clip.SetBottom(240.0)?;
        let round = Vector2 { X: 40.0, Y: 40.0 };
        clip.SetBottomLeftRadius(round)?;
        clip.SetBottomRightRadius(round)?;
        glass.SetClip(&clip)?;
        root.Children()?.InsertAtTop(&glass)?;
        let content = compositor.CreateSpriteVisual()?;
        content.SetSize(Vector2 { X: 120.0, Y: 60.0 })?;
        content.SetOffset(Vector3 {
            X: 180.0,
            Y: 90.0,
            Z: 0.0,
        })?;
        content.SetBrush(&compositor.CreateColorBrushWithColor(Color {
            A: 255,
            R: 20,
            G: 20,
            B: 24,
        })?)?;
        root.Children()?.InsertAtTop(&content)?;
        let mut msg = MSG::default();
        while GetMessageW(&raw mut msg, None, 0, 0).as_bool() {
            DispatchMessageW(&raw const msg);
        }
    }
    Ok(())
}
