//! The system's "reduce motion" (#282) and "reduce transparency" (#276) settings on native
//! platforms. The web runner reads its own.

use super::EayApp;
use super::runner::EayWindowRunner;
use super::window_state::WindowState;

/// Whether the user turned animations off in the system settings.
#[cfg(target_os = "macos")]
pub(super) fn prefers_reduced_motion() -> bool {
    use objc2::rc::Retained;
    use objc2::runtime::NSObject;
    use objc2::{class, msg_send, msg_send_id};
    // SAFETY: both selectors exist since macOS 10.12, take no arguments and return the types
    // named here. AppKit is loaded, because winit already opened a window.
    unsafe {
        let workspace: Retained<NSObject> = msg_send_id![class!(NSWorkspace), sharedWorkspace];
        msg_send![&workspace, accessibilityDisplayShouldReduceMotion]
    }
}

#[cfg(target_os = "ios")]
pub(super) fn prefers_reduced_motion() -> bool {
    #[link(name = "UIKit", kind = "framework")]
    unsafe extern "C" {
        safe fn UIAccessibilityIsReduceMotionEnabled() -> objc2::runtime::Bool;
    }
    UIAccessibilityIsReduceMotionEnabled().as_bool()
}

#[cfg(target_os = "android")]
pub(super) fn prefers_reduced_motion() -> bool {
    !super::android::animations_enabled()
}

#[cfg(target_os = "windows")]
pub(super) fn prefers_reduced_motion() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW,
    };
    let mut animations: i32 = 1;
    // SAFETY: this query writes one BOOL to the pointer, which outlives the call.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            (&raw mut animations).cast(),
            0,
        )
    };
    ok != 0 && animations == 0
}

/// Linux has no common setting: KDE keeps its own, other desktops follow GNOME's.
#[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
pub(super) fn prefers_reduced_motion() -> bool {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    if desktop.contains("KDE") {
        let config = std::env::var_os("XDG_CONFIG_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| Some(std::path::Path::new(&std::env::var_os("HOME")?).join(".config")));
        return config
            .and_then(|dir| std::fs::read_to_string(dir.join("kdeglobals")).ok())
            .is_some_and(|text| kde_animations_off(&text));
    }
    std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "enable-animations"])
        .output()
        .is_ok_and(|out| out.stdout.trim_ascii() == b"false")
}

/// Whether the user turned transparent surfaces off in the system settings.
#[cfg(target_os = "macos")]
pub(super) fn prefers_reduced_transparency() -> bool {
    use objc2::rc::Retained;
    use objc2::runtime::NSObject;
    use objc2::{class, msg_send, msg_send_id};
    // SAFETY: as in `prefers_reduced_motion`; this selector exists since macOS 10.10.
    unsafe {
        let workspace: Retained<NSObject> = msg_send_id![class!(NSWorkspace), sharedWorkspace];
        msg_send![&workspace, accessibilityDisplayShouldReduceTransparency]
    }
}

#[cfg(target_os = "ios")]
pub(super) fn prefers_reduced_transparency() -> bool {
    #[link(name = "UIKit", kind = "framework")]
    unsafe extern "C" {
        safe fn UIAccessibilityIsReduceTransparencyEnabled() -> objc2::runtime::Bool;
    }
    UIAccessibilityIsReduceTransparencyEnabled().as_bool()
}

#[cfg(target_os = "windows")]
pub(super) fn prefers_reduced_transparency() -> bool {
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
    use windows_sys::core::w;
    let mut enabled: u32 = 1;
    let mut size = 4;
    // SAFETY: both names are constants, and the value is read into four bytes that outlive the
    // call.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("EnableTransparency"),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&raw mut enabled).cast(),
            &raw mut size,
        )
    };
    status == 0 && enabled == 0
}

/// Android and Linux have no such setting.
#[cfg(not(any(target_vendor = "apple", target_os = "windows")))]
pub(super) fn prefers_reduced_transparency() -> bool {
    false
}

/// KDE stores its animation speed slider as a factor; `0` means "instant".
#[cfg(any(
    test,
    all(unix, not(any(target_vendor = "apple", target_os = "android")))
))]
fn kde_animations_off(kdeglobals: &str) -> bool {
    kdeglobals
        .lines()
        .filter_map(|line| line.trim().strip_prefix("AnimationDurationFactor="))
        .any(|factor| factor.trim().parse::<f32>() == Ok(0.0))
}

impl<A: EayApp> EayWindowRunner<A> {
    /// Reads the settings again. An app that chose its own `reduced_motion` or
    /// `reduced_transparency` keeps it.
    pub(super) fn sync_system_settings(&mut self, win: &mut WindowState) {
        let motion = win.arena.follow_reduced_motion(prefers_reduced_motion());
        let solid = prefers_reduced_transparency();
        if win.arena.follow_reduced_transparency(solid) | motion {
            win.request_redraw();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kde_animations_are_off_only_at_factor_zero() {
        assert!(kde_animations_off("[KDE]\nAnimationDurationFactor=0\n"));
        assert!(!kde_animations_off("[KDE]\nAnimationDurationFactor=0.5\n"));
        assert!(!kde_animations_off("[KDE]\nSingleClick=false\n"));
    }
}
