use std::ffi::OsString;
use std::mem::size_of;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::Controls::Dialogs::{
    CommDlgExtendedError, GetOpenFileNameW, GetSaveFileNameW, OFN_EXPLORER, OFN_FILEMUSTEXIST,
    OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

pub fn item(dialog: HWND, id: i32) -> HWND {
    unsafe { GetDlgItem(dialog, id) }
}

pub fn message(dialog: HWND, id: i32, msg: u32, wparam: usize, lparam: isize) -> isize {
    unsafe { SendMessageW(item(dialog, id), msg, wparam, lparam) }
}

pub fn set_text(dialog: HWND, id: i32, text: &str) {
    unsafe { SetDlgItemTextW(dialog, id, wide(text).as_ptr()) };
}

pub fn text(dialog: HWND, id: i32) -> String {
    let control = item(dialog, id);
    let mut buffer = vec![0; unsafe { GetWindowTextLengthW(control) } as usize + 1];
    let count = unsafe { GetWindowTextW(control, buffer.as_mut_ptr(), buffer.len() as i32) };
    String::from_utf16_lossy(&buffer[..count as usize])
}

pub fn number(dialog: HWND, id: i32, name: &str) -> Result<u16, String> {
    text(dialog, id)
        .parse()
        .map_err(|_| format!("Enter a whole number for {name}."))
}

pub fn enable(dialog: HWND, id: i32, enabled: bool) {
    unsafe { EnableWindow(item(dialog, id), enabled.into()) };
}

pub fn show(dialog: HWND, id: i32, visible: bool) {
    unsafe { ShowWindow(item(dialog, id), if visible { SW_SHOW } else { SW_HIDE }) };
}

pub fn push_string(dialog: HWND, id: i32, msg: u32, text: &str) {
    message(dialog, id, msg, 0, wide(text).as_ptr() as isize);
}

pub enum FileChoice {
    CreateProject,
    OpenProject,
    OpenProposal,
}

pub fn choose_file(dialog: HWND, choice: FileChoice) -> Result<Option<PathBuf>, String> {
    let mut buffer = vec![0_u16; 32768];
    let filter = match choice {
        FileChoice::OpenProposal => "RadRust proposals (*.json)\0*.json\0All files\0*.*\0",
        _ => "RadRust projects (*.radform.json)\0*.radform.json\0All files\0*.*\0",
    };
    let filter = wide(filter);
    let title = wide(match choice {
        FileChoice::CreateProject => "Create RadRust project",
        FileChoice::OpenProject => "Open RadRust project",
        FileChoice::OpenProposal => "Open agent proposal",
    });
    let create = matches!(choice, FileChoice::CreateProject);
    let mut options = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: dialog,
        lpstrFilter: filter.as_ptr(),
        nFilterIndex: 1,
        lpstrFile: buffer.as_mut_ptr(),
        nMaxFile: buffer.len() as u32,
        lpstrTitle: title.as_ptr(),
        Flags: OFN_EXPLORER | OFN_NOCHANGEDIR | OFN_PATHMUSTEXIST,
        ..Default::default()
    };
    let success = unsafe {
        if create {
            GetSaveFileNameW(&mut options)
        } else {
            options.Flags |= OFN_FILEMUSTEXIST;
            GetOpenFileNameW(&mut options)
        }
    };
    if success == 0 {
        let error = unsafe { CommDlgExtendedError() };
        return if error == 0 {
            Ok(None)
        } else {
            Err(format!("File dialog error {error}"))
        };
    }
    let end = buffer
        .iter()
        .position(|&value| value == 0)
        .unwrap_or(buffer.len());
    let mut path = PathBuf::from(OsString::from_wide(&buffer[..end]));
    if create && path.extension().is_none() {
        path.set_extension("radform.json");
    }
    Ok(Some(path))
}
