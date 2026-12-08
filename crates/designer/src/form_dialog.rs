use std::cell::RefCell;
use std::io;
use std::ptr::null;

use radrust_core::Form;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::EM_SETLIMITTEXT;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::ids::*;
use crate::native::{message, number, set_text, text, wide};

pub fn edit_form(parent: HWND, form: Form, creating: bool) -> io::Result<Option<Form>> {
    let data = RefCell::new(FormDialog { form, creating });
    let result = unsafe {
        DialogBoxParamW(
            GetModuleHandleW(null()),
            IDD_FORM as usize as *const u16,
            parent,
            Some(form_proc),
            std::ptr::from_ref(&data) as isize,
        )
    };
    match result as i32 {
        IDOK => Ok(Some(data.into_inner().form)),
        -1 => Err(io::Error::last_os_error()),
        _ => Ok(None),
    }
}

struct FormDialog {
    form: Form,
    creating: bool,
}

unsafe extern "system" fn form_proc(dialog: HWND, msg: u32, wparam: usize, lparam: isize) -> isize {
    if msg == WM_CLOSE || (msg == WM_COMMAND && wparam as u16 as i32 == IDCANCEL) {
        unsafe { EndDialog(dialog, IDCANCEL as isize) };
        return 1;
    }
    if msg == WM_INITDIALOG {
        unsafe { SetWindowLongPtrW(dialog, GWLP_USERDATA, lparam) };
    } else if msg != WM_COMMAND || wparam as u16 as i32 != IDOK {
        return 0;
    }

    // DialogBoxParamW returns after the dialog is destroyed, so the data outlives its callbacks.
    let pointer = unsafe { GetWindowLongPtrW(dialog, GWLP_USERDATA) } as *const RefCell<FormDialog>;
    let Some(data) = (unsafe { pointer.as_ref() }) else {
        return 0;
    };
    let Ok(mut data) = data.try_borrow_mut() else {
        return 0;
    };
    if msg == WM_INITDIALOG {
        if data.creating {
            unsafe { SetWindowTextW(dialog, wide("New form").as_ptr()) };
        }
        for (id, limit) in [
            (IDC_EDIT_FORM_TITLE, 200),
            (IDC_EDIT_FORM_WIDTH, 4),
            (IDC_EDIT_FORM_HEIGHT, 4),
        ] {
            message(dialog, id, EM_SETLIMITTEXT, limit, 0);
        }
        set_text(dialog, IDC_EDIT_FORM_TITLE, &data.form.title);
        set_text(dialog, IDC_EDIT_FORM_WIDTH, &data.form.width.to_string());
        set_text(dialog, IDC_EDIT_FORM_HEIGHT, &data.form.height.to_string());
    } else {
        match read_settings(dialog, &data.form) {
            Ok(form) => {
                data.form = form;
                unsafe { EndDialog(dialog, IDOK as isize) };
            }
            Err(error) => set_text(dialog, IDC_EDIT_FORM_STATUS, &error),
        }
    }
    1
}

fn read_settings(dialog: HWND, original: &Form) -> Result<Form, String> {
    let mut form = original.clone();
    form.title = text(dialog, IDC_EDIT_FORM_TITLE);
    form.width = number(dialog, IDC_EDIT_FORM_WIDTH, "Width")?;
    form.height = number(dialog, IDC_EDIT_FORM_HEIGHT, "Height")?;
    form.validate().map_err(|error| error.to_string())?;
    Ok(form)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr::null_mut;

    #[test]
    fn form_settings_resource_reads_title_and_validates_dimensions() {
        let form = Form {
            id: "settings".into(),
            title: "Settings".into(),
            width: 250,
            height: 150,
            controls: Vec::new(),
        };
        let state = RefCell::new(FormDialog {
            form: form.clone(),
            creating: true,
        });
        let dialog = unsafe {
            CreateDialogParamW(
                GetModuleHandleW(null()),
                IDD_FORM as usize as *const u16,
                null_mut(),
                Some(form_proc),
                std::ptr::from_ref(&state) as isize,
            )
        };
        assert!(!dialog.is_null());
        assert_eq!(text(dialog, IDC_EDIT_FORM_TITLE), "Settings");
        set_text(dialog, IDC_EDIT_FORM_TITLE, "Advanced settings");
        set_text(dialog, IDC_EDIT_FORM_WIDTH, "10");
        assert!(read_settings(dialog, &form).is_err());
        set_text(dialog, IDC_EDIT_FORM_WIDTH, "275");
        let edited = read_settings(dialog, &form).unwrap();
        assert_eq!(
            (edited.id.as_str(), edited.title.as_str(), edited.width),
            ("settings", "Advanced settings", 275)
        );
        unsafe { DestroyWindow(dialog) };
    }
}
