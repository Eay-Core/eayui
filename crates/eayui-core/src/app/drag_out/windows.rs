//! The shell's own drag and drop, which also draws the file icons and their number.

use super::super::drag_pointer::hwnd;
use crate::element::{DragOut, DragOutcome};
use std::os::windows::ffi::OsStrExt;
use windows::Win32::Foundation::{BOOL, HGLOBAL, HWND};
use windows::Win32::System::Com::{
    DVASPECT_CONTENT, FORMATETC, IBindCtx, IDataObject, STGMEDIUM, STGMEDIUM_0, TYMED_HGLOBAL,
};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
use windows::Win32::System::Ole::{
    CF_UNICODETEXT, CLIPBOARD_FORMAT, DROPEFFECT_COPY, DROPEFFECT_NONE, IDropSource,
};
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{
    BHID_DataObject, ILFree, SHCreateDataObject, SHCreateShellItemArrayFromIDLists, SHDoDragDrop,
    SHParseDisplayName,
};
use windows::core::PCWSTR;
use winit::window::Window;

/// Runs the drag and returns when it is over. The window does not redraw until then.
pub(super) fn start(window: &Window, content: &DragOut, done: impl FnOnce(DragOutcome)) -> bool {
    let (Some(hwnd), Ok(data)) = (hwnd(window), data_object(content)) else {
        return false;
    };
    let hwnd = HWND(hwnd as *mut _);
    // SAFETY: the window is live, and winit has set up OLE on this thread.
    let effect = unsafe { SHDoDragDrop(hwnd, &data, None::<&IDropSource>, DROPEFFECT_COPY) };
    done(match effect {
        Ok(effect) if effect != DROPEFFECT_NONE => DragOutcome::Dropped,
        _ => DragOutcome::Cancelled,
    });
    true
}

/// Shell names of files, freed at the end.
struct Names(Vec<*const ITEMIDLIST>);

impl Drop for Names {
    fn drop(&mut self) {
        for &name in &self.0 {
            // SAFETY: `SHParseDisplayName` made it, and nothing else owns it.
            unsafe { ILFree(Some(name)) };
        }
    }
}

/// The shell's data object for the files. It offers every format that Explorer does.
fn data_object(content: &DragOut) -> windows::core::Result<IDataObject> {
    let mut names = Names(Vec::new());
    for file in &content.files {
        let wide: Vec<u16> = file.as_os_str().encode_wide().chain([0]).collect();
        let mut name = std::ptr::null_mut();
        // SAFETY: `wide` ends with a zero and `name` is written only on success.
        unsafe { SHParseDisplayName(PCWSTR(wide.as_ptr()), None, &raw mut name, 0, None)? };
        names.0.push(name);
    }
    // SAFETY: the names are live, and both objects copy what they need.
    let data: IDataObject = unsafe {
        if names.0.is_empty() {
            SHCreateDataObject(None, None, None::<&IDataObject>)?
        } else {
            // `SHCreateDataObject` would leave out the list of paths that most apps read.
            let items = SHCreateShellItemArrayFromIDLists(&names.0)?;
            items.BindToHandler(None::<&IBindCtx>, &BHID_DataObject)?
        }
    };
    if let Some(text) = &content.text {
        set_text(&data, text)?;
    }
    Ok(data)
}

fn format(kind: CLIPBOARD_FORMAT) -> FORMATETC {
    FORMATETC {
        cfFormat: kind.0,
        ptd: std::ptr::null_mut(),
        dwAspect: DVASPECT_CONTENT.0,
        lindex: -1,
        tymed: TYMED_HGLOBAL.0 as u32,
    }
}

fn set_text(data: &IDataObject, text: &str) -> windows::core::Result<()> {
    let wide: Vec<u16> = text.encode_utf16().chain([0]).collect();
    // SAFETY: the block is as large as `wide`, and the data object frees it (`true`).
    unsafe {
        let memory: HGLOBAL = GlobalAlloc(GMEM_MOVEABLE, wide.len() * 2)?;
        let target = GlobalLock(memory).cast::<u16>();
        if target.is_null() {
            return Err(windows::core::Error::from_win32());
        }
        target.copy_from_nonoverlapping(wide.as_ptr(), wide.len());
        // Reports an error when nothing holds the lock any more, which is what we want.
        let _ = GlobalUnlock(memory);
        let medium = STGMEDIUM {
            tymed: TYMED_HGLOBAL.0 as u32,
            u: STGMEDIUM_0 { hGlobal: memory },
            pUnkForRelease: std::mem::ManuallyDrop::new(None),
        };
        data.SetData(&format(CF_UNICODETEXT), &medium, BOOL(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Ole::{CF_HDROP, OleInitialize, ReleaseStgMedium};
    use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};

    #[test]
    fn other_apps_find_every_file_and_the_text() {
        let folder = std::env::temp_dir().join(format!("eayui-drag-{}", std::process::id()));
        std::fs::create_dir_all(folder.join("deep")).unwrap();
        let files = [folder.join("a b.txt"), folder.join("deep").join("é.png")];
        for file in &files {
            std::fs::write(file, "x").unwrap();
        }
        // SAFETY: OLE stays set up for this test's thread, and the shell's data is read as
        // documented for each format.
        let (count, name, text) = unsafe {
            OleInitialize(None).unwrap();
            let data = data_object(&DragOut::files(&files).text("héllo")).unwrap();
            let mut medium = data.GetData(&format(CF_HDROP)).unwrap();
            let drop = HDROP(medium.u.hGlobal.0);
            let count = DragQueryFileW(drop, u32::MAX, None);
            let mut name = [0; 1024];
            let length = DragQueryFileW(drop, 1, Some(&mut name)) as usize;
            ReleaseStgMedium(&raw mut medium);

            let mut medium = data.GetData(&format(CF_UNICODETEXT)).unwrap();
            let text = PCWSTR(GlobalLock(medium.u.hGlobal).cast())
                .to_string()
                .unwrap();
            let _ = GlobalUnlock(medium.u.hGlobal);
            ReleaseStgMedium(&raw mut medium);
            (count, String::from_utf16_lossy(&name[..length]), text)
        };
        std::fs::remove_dir_all(&folder).unwrap();
        assert_eq!(count, 2);
        assert!(name.ends_with("é.png"), "{name}");
        assert_eq!(text, "héllo");
        assert!(data_object(&DragOut::files([folder.join("gone")])).is_err());
        assert!(data_object(&DragOut::default().text("only text")).is_ok());
    }
}
