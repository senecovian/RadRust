use std::cell::Cell;
use std::io;
use std::ptr::{null, null_mut};

use radrust_core::{Bounds, ControlKind, Form};
use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    COLOR_HIGHLIGHT, COLOR_WINDOW, FillRect, FrameRect, GetDC, GetSysColorBrush, InvalidateRect,
    MapWindowPoints, ReleaseDC, SetBkMode, TRANSPARENT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetCapture, ReleaseCapture, SetCapture};
use windows_sys::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::native::{item, wide};

pub const SELECT: u32 = WM_APP + 1;
pub const COMMIT: u32 = WM_APP + 2;
const FIRST_CONTROL: i32 = 1000;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Inspect,
    Edit,
    Place,
    Test,
}

#[derive(Clone, Copy)]
pub enum Edit {
    Place { x: u16, y: u16 },
    ChangeBounds { index: usize, bounds: Bounds },
}

pub struct Canvas {
    handle: HWND,
    state: Box<CanvasState>,
}

struct CanvasState {
    designer: HWND,
    form_width: u16,
    form_height: u16,
    controls: Vec<Bounds>,
    selected: Cell<HWND>,
    mode: Mode,
    drag: Cell<Option<Drag>>,
    pending: Cell<Option<Edit>>,
}

#[derive(Clone, Copy)]
struct Drag {
    index: usize,
    control: HWND,
    start: POINT,
    original: Bounds,
    resize: bool,
}

impl Canvas {
    pub fn new(host: HWND, form: &Form, mode: Mode) -> io::Result<Self> {
        let state = Box::new(CanvasState {
            designer: unsafe { GetParent(host) },
            form_width: form.width,
            form_height: form.height,
            controls: form.controls.iter().map(|control| control.bounds).collect(),
            selected: Cell::new(null_mut()),
            mode,
            drag: Cell::new(None),
            pending: Cell::new(None),
        });
        let template = dialog_template(form, mode == Mode::Test);
        let state_ptr = std::ptr::from_ref(state.as_ref());
        let handle = unsafe {
            CreateDialogIndirectParamW(
                GetModuleHandleW(null()),
                template.as_ptr().cast(),
                host,
                Some(canvas_proc),
                state_ptr as isize,
            )
        };
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        let canvas = Self { handle, state };
        for index in 0..form.controls.len() {
            let control = item(handle, FIRST_CONTROL + index as i32);
            if unsafe { SetWindowSubclass(control, Some(control_proc), index, state_ptr as usize) }
                == 0
            {
                return Err(io::Error::other("could not attach a native canvas control"));
            }
        }
        unsafe {
            let mut frame = RECT::default();
            let mut content = RECT::default();
            GetClientRect(host, &mut frame);
            GetClientRect(handle, &mut content);
            let x = ((frame.right - content.right) / 2).max(1);
            let y = ((frame.bottom - content.bottom) / 2).max(1);
            SetWindowPos(
                handle,
                null_mut(),
                x,
                y,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
        Ok(canvas)
    }

    pub fn handle(&self) -> HWND {
        self.handle
    }

    pub fn select(&self, index: Option<usize>) {
        let next = index.map_or(null_mut(), |index| {
            item(self.handle, FIRST_CONTROL + index as i32)
        });
        let previous = self.state.selected.replace(next);
        if previous != next {
            for control in [previous, next] {
                if !control.is_null() {
                    unsafe { InvalidateRect(control, null(), 1) };
                }
            }
        }
    }

    pub fn take_edit(&self) -> Option<Edit> {
        self.state.pending.take()
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        // The state remains alive until the dialog and all subclasses are destroyed.
        unsafe {
            if GetWindowLongPtrW(self.handle, GWLP_USERDATA)
                == std::ptr::from_ref(self.state.as_ref()) as isize
            {
                DestroyWindow(self.handle);
            }
        }
    }
}

impl CanvasState {
    fn queue(&self, canvas: HWND, edit: Edit) -> bool {
        if self.pending.get().is_some() {
            return false;
        }
        self.pending.set(Some(edit));
        // Rebuilding the preview must happen after the originating control procedure returns.
        if unsafe { PostMessageW(self.designer, COMMIT, 0, canvas as isize) } == 0 {
            self.pending.take();
            return false;
        }
        true
    }

    fn select(&self, canvas: HWND, index: usize) {
        unsafe { SendMessageW(self.designer, SELECT, index, canvas as isize) };
    }

    fn place(&self, canvas: HWND, point: POINT) {
        if let Some((x, y)) = dialog_delta(canvas, point) {
            self.queue(
                canvas,
                Edit::Place {
                    x: x.clamp(0, i32::from(self.form_width)) as u16,
                    y: y.clamp(0, i32::from(self.form_height)) as u16,
                },
            );
        }
    }

    fn drag_bounds(&self, canvas: HWND, drag: Drag, point: POINT) -> Bounds {
        let delta = POINT {
            x: point.x - drag.start.x,
            y: point.y - drag.start.y,
        };
        dialog_delta(canvas, delta).map_or(drag.original, |(x, y)| {
            adjusted_bounds(
                drag.original,
                self.form_width,
                self.form_height,
                x,
                y,
                drag.resize,
            )
        })
    }
}

unsafe extern "system" fn canvas_proc(
    canvas: HWND,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    unsafe {
        match msg {
            WM_INITDIALOG => {
                SetWindowLongPtrW(canvas, GWLP_USERDATA, lparam);
                1
            }
            WM_CTLCOLORDLG | WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
                SetBkMode(wparam as _, TRANSPARENT as i32);
                GetSysColorBrush(COLOR_WINDOW) as isize
            }
            WM_LBUTTONDOWN | WM_SETCURSOR => {
                let state = GetWindowLongPtrW(canvas, GWLP_USERDATA) as *const CanvasState;
                let Some(state) = state.as_ref() else {
                    return 0;
                };
                if msg == WM_SETCURSOR && state.mode == Mode::Place {
                    SetCursor(LoadCursorW(null_mut(), IDC_CROSS));
                    return 1;
                }
                if msg == WM_LBUTTONDOWN {
                    match state.mode {
                        Mode::Place => state.place(canvas, mouse_point(lparam)),
                        Mode::Edit | Mode::Inspect => state.select(canvas, usize::MAX),
                        Mode::Test => return 0,
                    }
                    return 1;
                }
                0
            }
            _ => 0,
        }
    }
}

unsafe extern "system" fn control_proc(
    control: HWND,
    msg: u32,
    wparam: usize,
    lparam: isize,
    index: usize,
    data: usize,
) -> isize {
    // Both subclass and parent dialog are destroyed before Canvas releases this state.
    let state = unsafe { &*(data as *const CanvasState) };
    let canvas = unsafe { GetParent(control) };
    let mode = state.mode;
    match msg {
        WM_LBUTTONDOWN if mode != Mode::Test => {
            let local = mouse_point(lparam);
            let mut point = local;
            unsafe { MapWindowPoints(control, canvas, &mut point, 1) };
            if mode == Mode::Place {
                state.place(canvas, point);
            } else {
                let resize = state.selected.get() == control && in_handle(control, local);
                state.select(canvas, index);
                if mode == Mode::Edit && state.pending.get().is_none() {
                    unsafe { SetCapture(control) };
                    state.drag.set(Some(Drag {
                        index,
                        control,
                        start: point,
                        original: state.controls[index],
                        resize,
                    }));
                }
            }
            return 0;
        }
        WM_MOUSEMOVE | WM_LBUTTONUP if mode == Mode::Edit => {
            if let Some(drag) = state.drag.get().filter(|drag| drag.control == control) {
                let mut point = mouse_point(lparam);
                unsafe { MapWindowPoints(control, canvas, &mut point, 1) };
                let bounds = state.drag_bounds(canvas, drag, point);
                if msg == WM_LBUTTONUP {
                    state.drag.take();
                    if unsafe { GetCapture() } == control {
                        unsafe { ReleaseCapture() };
                    }
                    if bounds == drag.original
                        || !state.queue(
                            canvas,
                            Edit::ChangeBounds {
                                index: drag.index,
                                bounds,
                            },
                        )
                    {
                        position_control(canvas, control, drag.original);
                    }
                } else {
                    position_control(canvas, control, bounds);
                }
                return 0;
            }
        }
        WM_CAPTURECHANGED | WM_CANCELMODE => {
            if let Some(drag) = state.drag.get().filter(|drag| drag.control == control) {
                state.drag.take();
                position_control(canvas, control, drag.original);
                if msg == WM_CANCELMODE && unsafe { GetCapture() } == control {
                    unsafe { ReleaseCapture() };
                }
            }
        }
        WM_PAINT if mode != Mode::Test && state.selected.get() == control => {
            let result = unsafe { DefSubclassProc(control, msg, wparam, lparam) };
            paint_selection(control, mode == Mode::Edit);
            return result;
        }
        WM_SETCURSOR if mode == Mode::Edit || mode == Mode::Place => {
            let mut point = POINT::default();
            unsafe {
                GetCursorPos(&mut point);
                MapWindowPoints(null_mut(), control, &mut point, 1);
                let cursor = if mode == Mode::Place {
                    IDC_CROSS
                } else if state.selected.get() == control && in_handle(control, point) {
                    IDC_SIZENWSE
                } else {
                    IDC_SIZEALL
                };
                SetCursor(LoadCursorW(null_mut(), cursor));
            }
            return 1;
        }
        WM_NCDESTROY => {
            unsafe { RemoveWindowSubclass(control, Some(control_proc), index) };
        }
        _ => {}
    }
    unsafe { DefSubclassProc(control, msg, wparam, lparam) }
}

fn mouse_point(lparam: isize) -> POINT {
    POINT {
        x: i32::from(lparam as i16),
        y: i32::from((lparam >> 16) as i16),
    }
}

fn dialog_delta(canvas: HWND, point: POINT) -> Option<(i32, i32)> {
    let mut units = RECT {
        left: 0,
        top: 0,
        right: 4,
        bottom: 8,
    };
    if unsafe { MapDialogRect(canvas, &mut units) } == 0 || units.right <= 0 || units.bottom <= 0 {
        return None;
    }
    let rounded =
        |pixels: i32, scale, unit| pixels.signum() * ((pixels.abs() * scale + unit / 2) / unit);
    Some((
        rounded(point.x, 4, units.right),
        rounded(point.y, 8, units.bottom),
    ))
}

fn adjusted_bounds(
    original: Bounds,
    form_width: u16,
    form_height: u16,
    dx: i32,
    dy: i32,
    resize: bool,
) -> Bounds {
    let mut bounds = original;
    if resize {
        bounds.width =
            (i32::from(original.width) + dx).clamp(1, i32::from(form_width - original.x)) as u16;
        bounds.height =
            (i32::from(original.height) + dy).clamp(1, i32::from(form_height - original.y)) as u16;
    } else {
        bounds.x =
            (i32::from(original.x) + dx).clamp(0, i32::from(form_width - original.width)) as u16;
        bounds.y =
            (i32::from(original.y) + dy).clamp(0, i32::from(form_height - original.height)) as u16;
    }
    bounds
}

fn position_control(canvas: HWND, control: HWND, bounds: Bounds) {
    let mut rectangle = RECT {
        left: i32::from(bounds.x),
        top: i32::from(bounds.y),
        right: i32::from(bounds.x + bounds.width),
        bottom: i32::from(bounds.y + bounds.height),
    };
    unsafe {
        if MapDialogRect(canvas, &mut rectangle) != 0 {
            SetWindowPos(
                control,
                null_mut(),
                rectangle.left,
                rectangle.top,
                rectangle.right - rectangle.left,
                rectangle.bottom - rectangle.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            InvalidateRect(control, null(), 1);
        }
    }
}

fn handle_rect(rectangle: RECT) -> RECT {
    RECT {
        left: (rectangle.right - 8).max(0),
        top: (rectangle.bottom - 8).max(0),
        ..rectangle
    }
}

fn in_handle(control: HWND, point: POINT) -> bool {
    let mut rectangle = RECT::default();
    unsafe { GetClientRect(control, &mut rectangle) };
    let handle = handle_rect(rectangle);
    (handle.left..handle.right).contains(&point.x) && (handle.top..handle.bottom).contains(&point.y)
}

fn paint_selection(control: HWND, resizable: bool) {
    unsafe {
        let dc = GetDC(control);
        if dc.is_null() {
            return;
        }
        let mut rectangle = RECT::default();
        GetClientRect(control, &mut rectangle);
        let brush = GetSysColorBrush(COLOR_HIGHLIGHT);
        FrameRect(dc, &rectangle, brush);
        if resizable {
            FillRect(dc, &handle_rect(rectangle), brush);
        }
        ReleaseDC(control, dc);
    }
}

fn dialog_template(form: &Form, interactive: bool) -> Vec<u32> {
    const BUTTON: u16 = 0x0080;
    const EDIT: u16 = 0x0081;
    const STATIC: u16 = 0x0082;
    const STATIC_NO_PREFIX: u32 = 0x0080;
    const STATIC_NOTIFY: u32 = 0x0100;

    let mut bytes = Vec::new();
    bytes.extend(
        (WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS | (DS_CONTROL | DS_SETFONT) as u32)
            .to_le_bytes(),
    );
    bytes.extend(WS_EX_CONTROLPARENT.to_le_bytes());
    words(
        &mut bytes,
        [form.controls.len() as u16, 0, 0, form.width, form.height],
    );
    words(&mut bytes, [0, 0, 0, 9]); // Menu, class, caption, point size.
    words(&mut bytes, wide("Segoe UI"));

    let tab_stop = if interactive { WS_TABSTOP } else { 0 };
    for (index, control) in form.controls.iter().enumerate() {
        align(&mut bytes);
        let (class, style) = match control.kind {
            ControlKind::Label => (STATIC, STATIC_NO_PREFIX | STATIC_NOTIFY),
            ControlKind::TextInput => (EDIT, tab_stop | WS_BORDER | ES_AUTOHSCROLL as u32),
            ControlKind::Button => (BUTTON, tab_stop | BS_PUSHBUTTON as u32),
            ControlKind::Checkbox => (BUTTON, tab_stop | BS_AUTOCHECKBOX as u32),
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
                FIRST_CONTROL as u16 + index as u16,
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
