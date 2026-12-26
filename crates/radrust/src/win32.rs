use std::ffi::c_void;
use std::ptr::null_mut;

pub type Hwnd = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Rect {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}

#[repr(C)]
struct Header {
    size: u32,
    width: i32,
    height: i32,
    planes: u16,
    bits: u16,
    compression: u32,
    image: u32,
    xppm: i32,
    yppm: i32,
    used: u32,
    important: u32,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetWindowRect(h: Hwnd, r: *mut Rect) -> i32;
    fn SetWindowPos(h: Hwnd, after: Hwnd, x: i32, y: i32, w: i32, ht: i32, flags: u32) -> i32;
    fn GetFocus() -> Hwnd;
    fn SetFocus(h: Hwnd) -> Hwnd;
    fn SetActiveWindow(h: Hwnd) -> Hwnd;
    fn SendMessageW(h: Hwnd, msg: u32, w: usize, l: isize) -> isize;
    fn RedrawWindow(h: Hwnd, r: *const Rect, region: Hwnd, flags: u32) -> i32;
    fn PrintWindow(h: Hwnd, dc: Hwnd, flags: u32) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateCompatibleDC(dc: Hwnd) -> Hwnd;
    fn CreateDIBSection(dc: Hwnd, info: *const Header, usage: u32, bits: *mut *mut u8, section: Hwnd, offset: u32) -> Hwnd;
    fn SelectObject(dc: Hwnd, object: Hwnd) -> Hwnd;
    fn DeleteObject(object: Hwnd) -> i32;
    fn DeleteDC(dc: Hwnd) -> i32;
}

#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmGetWindowAttribute(h: Hwnd, attr: u32, out: *mut Rect, size: u32) -> i32;
}

pub fn rect(h: Hwnd) -> Rect {
    let mut r = Rect::default();
    unsafe { GetWindowRect(h, &mut r) };
    r
}

pub fn show_offscreen(h: Hwnd, owner: Hwnd, show: impl FnOnce()) {
    unsafe {
        let focus = GetFocus();
        SetWindowPos(h, null_mut(), -20000, -20000, 0, 0, 0x0001 | 0x0004 | 0x0010);
        show();
        SetActiveWindow(owner);
        SetFocus(focus);
        SendMessageW(h, 0x86, 1, 0);
    }
}

pub fn tab_rect(h: Hwnd, index: usize) -> Option<Rect> {
    let mut r = Rect::default();
    let ok = unsafe { SendMessageW(h, 0x130A, index, &mut r as *mut Rect as isize) };
    (ok != 0).then_some(r)
}

pub fn capture(h: Hwnd) -> Option<(Vec<u8>, i32, i32, Rect)> {
    let full = rect(h);
    let mut seen = Rect::default();
    if unsafe { DwmGetWindowAttribute(h, 9, &mut seen, 16) } != 0 || seen.r <= seen.l {
        seen = full;
    }
    let (fw, fh) = (full.r - full.l, full.b - full.t);
    let (x0, y0) = ((seen.l - full.l).max(0), (seen.t - full.t).max(0));
    let (w, ht) = ((seen.r - seen.l).min(fw - x0), (seen.b - seen.t).min(fh - y0));
    if w <= 0 || ht <= 0 {
        return None;
    }
    unsafe {
        RedrawWindow(h, std::ptr::null(), null_mut(), 0x0001 | 0x0004 | 0x0080 | 0x0100 | 0x0400);
        let dc = CreateCompatibleDC(null_mut());
        let header = Header { size: 40, width: fw, height: -fh, planes: 1, bits: 32, compression: 0, image: 0, xppm: 0, yppm: 0, used: 0, important: 0 };
        let mut bits = null_mut();
        let bitmap = CreateDIBSection(dc, &header, 0, &mut bits, null_mut(), 0);
        if bitmap.is_null() {
            DeleteDC(dc);
            return None;
        }
        let old = SelectObject(dc, bitmap);
        let ok = PrintWindow(h, dc, 2) != 0;
        let src = std::slice::from_raw_parts(bits, (fw * fh * 4) as usize);
        let mut out = Vec::with_capacity((w * ht * 4) as usize);
        for y in y0..y0 + ht {
            for p in src[((y * fw + x0) * 4) as usize..((y * fw + x0 + w) * 4) as usize].chunks_exact(4) {
                out.extend_from_slice(&[p[2], p[1], p[0], 255]);
            }
        }
        SelectObject(dc, old);
        DeleteObject(bitmap);
        DeleteDC(dc);
        ok.then_some((out, w, ht, seen))
    }
}
