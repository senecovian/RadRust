use std::ffi::OsString;
use std::io;
use std::mem::size_of;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::ptr::{null, null_mut};

use radrust_core::{ControlKind, Form};
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::Dialogs::{
    CommDlgExtendedError, GetOpenFileNameW, GetSaveFileNameW, OFN_EXPLORER, OFN_FILEMUSTEXIST,
    OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows_sys::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub const PREVIEW_SELECT: u32 = WM_APP + 1;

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

pub fn create_preview(host: HWND, form: &Form) -> io::Result<HWND> {
    let template = dialog_template(form);
    let preview = unsafe {
        CreateDialogIndirectParamW(
            GetModuleHandleW(null()),
            template.as_ptr().cast(),
            host,
            Some(preview_proc),
            0,
        )
    };
    if preview.is_null() {
        return Err(io::Error::last_os_error());
    }
    unsafe {
        let designer = GetParent(host);
        for index in 0..form.controls.len() {
            let control = item(preview, 1000 + index as i32);
            if SetWindowSubclass(
                control,
                Some(preview_control_proc),
                index,
                designer as usize,
            ) == 0
            {
                DestroyWindow(preview);
                return Err(io::Error::other("could not attach the preview control"));
            }
        }
        let mut frame = RECT::default();
        let mut content = RECT::default();
        GetClientRect(host, &mut frame);
        GetClientRect(preview, &mut content);
        let x = ((frame.right - content.right) / 2).max(1);
        let y = ((frame.bottom - content.bottom) / 2).max(1);
        SetWindowPos(
            preview,
            null_mut(),
            x,
            y,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
    }
    Ok(preview)
}

unsafe extern "system" fn preview_proc(_: HWND, _: u32, _: usize, _: isize) -> isize {
    // Let Windows handle its controls without invoking application event handlers.
    0
}

unsafe extern "system" fn preview_control_proc(
    control: HWND,
    msg: u32,
    wparam: usize,
    lparam: isize,
    index: usize,
    designer: usize,
) -> isize {
    unsafe {
        if msg == WM_LBUTTONDOWN {
            SendMessageW(
                designer as HWND,
                PREVIEW_SELECT,
                index,
                GetParent(control) as isize,
            );
        } else if msg == WM_NCDESTROY {
            RemoveWindowSubclass(control, Some(preview_control_proc), index);
        }
        DefSubclassProc(control, msg, wparam, lparam)
    }
}

fn dialog_template(form: &Form) -> Vec<u32> {
    const BUTTON: u16 = 0x0080;
    const EDIT: u16 = 0x0081;
    const STATIC: u16 = 0x0082;
    const STATIC_NO_PREFIX: u32 = 0x0080;
    const STATIC_NOTIFY: u32 = 0x0100;

    let mut bytes = Vec::new();
    bytes.extend((WS_CHILD | WS_CLIPSIBLINGS | (DS_CONTROL | DS_SETFONT) as u32).to_le_bytes());
    bytes.extend(WS_EX_CONTROLPARENT.to_le_bytes());
    words(
        &mut bytes,
        [form.controls.len() as u16, 0, 0, form.width, form.height],
    );
    words(&mut bytes, [0, 0, 0, 9]); // Menu, class, caption, point size.
    words(&mut bytes, wide("Segoe UI"));

    for (index, control) in form.controls.iter().enumerate() {
        align(&mut bytes);
        let (class, style) = match control.kind {
            ControlKind::Label => (STATIC, STATIC_NO_PREFIX | STATIC_NOTIFY),
            ControlKind::TextInput => (EDIT, WS_TABSTOP | WS_BORDER | ES_AUTOHSCROLL as u32),
            ControlKind::Button => (BUTTON, WS_TABSTOP | BS_PUSHBUTTON as u32),
            ControlKind::Checkbox => (BUTTON, WS_TABSTOP | BS_AUTOCHECKBOX as u32),
        };
        bytes.extend((WS_CHILD | WS_VISIBLE | style).to_le_bytes());
        bytes.extend(0_u32.to_le_bytes()); // Extended style.
        let bounds = control.bounds;
        words(
            &mut bytes,
            [
                bounds.x,
                bounds.y,
                bounds.width,
                bounds.height,
                1000 + index as u16,
            ],
        );
        words(&mut bytes, [0xffff, class]);
        words(&mut bytes, wide(&control.text));
        words(&mut bytes, [0]); // Creation data size.
    }
    align(&mut bytes);
    // CreateDialogIndirectParamW requires DWORD alignment for the template.
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .copied()
        .map(u32::from_le_bytes)
        .collect()
}

fn words(bytes: &mut Vec<u8>, values: impl IntoIterator<Item = u16>) {
    for value in values {
        bytes.extend(value.to_le_bytes());
    }
}

fn align(bytes: &mut Vec<u8>) {
    bytes.resize((bytes.len() + 3) & !3, 0);
}
