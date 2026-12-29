// The settings window on Windows: the window, the buffer of the picture and the letters, by GDI. What is drawn and what a press does is in panel.rs.
#![allow(non_snake_case, clippy::upper_case_acronyms)]
use crate::panel::{self, Pen, Press, Tick, FONTS, R};
use std::{
    cell::RefCell,
    ffi::{c_void, CStr},
    ptr::{null, null_mut},
    sync::atomic::{AtomicIsize, AtomicU32, Ordering::Relaxed},
};
type H = *mut c_void;
#[repr(C)]
struct Class {
    style: u32,
    f: unsafe extern "system" fn(H, u32, usize, isize) -> isize,
    a: i32,
    b: i32,
    inst: H,
    icon: H,
    cur: H,
    brush: H,
    menu: *const u16,
    name: *const u16,
}
#[repr(C)]
struct Paint {
    dc: H,
    erase: i32,
    r: [i32; 4],
    rest: [u8; 40],
}
#[repr(C)]
struct Track {
    size: u32,
    flags: u32,
    h: H,
    time: u32,
}
#[link(name = "user32")]
extern "system" {
    fn RegisterClassW(c: *const Class) -> u16;
    fn CreateWindowExW(
        ex: u32,
        c: *const u16,
        t: *const u16,
        s: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        p: H,
        m: H,
        i: H,
        l: H,
    ) -> H;
    fn DefWindowProcW(h: H, m: u32, w: usize, l: isize) -> isize;
    fn LoadCursorW(i: H, n: usize) -> H;
    fn SetCursor(c: H) -> H;
    fn BeginPaint(h: H, p: *mut Paint) -> H;
    fn EndPaint(h: H, p: *const Paint) -> i32;
    fn InvalidateRect(h: H, r: *const [i32; 4], e: i32) -> i32;
    fn SetTimer(h: H, id: usize, ms: u32, f: H) -> usize;
    fn KillTimer(h: H, id: usize) -> i32;
    fn ShowWindow(h: H, c: i32) -> i32;
    fn SetWindowPos(h: H, a: H, x: i32, y: i32, w: i32, t: i32, f: u32) -> i32;
    fn SetForegroundWindow(h: H) -> i32;
    fn SetCapture(h: H) -> H;
    fn ReleaseCapture() -> i32;
    fn TrackMouseEvent(t: *mut Track) -> i32;
    fn GetSystemMetrics(i: i32) -> i32;
    fn GetDpiForSystem() -> u32;
    fn AdjustWindowRectExForDpi(r: *mut [i32; 4], s: u32, m: i32, ex: u32, d: u32) -> i32;
    fn IsIconic(h: H) -> i32;
    fn SendMessageW(h: H, m: u32, w: usize, l: isize) -> isize;
    fn DestroyWindow(h: H) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(d: H) -> H;
    fn DeleteDC(d: H) -> i32;
    fn SelectObject(d: H, o: H) -> H;
    fn DeleteObject(o: H) -> i32;
    fn BitBlt(d: H, x: i32, y: i32, w: i32, h: i32, s: H, a: i32, b: i32, r: u32) -> i32;
    fn GdiFlush() -> i32;
    fn CreateFontW(
        h: i32,
        w: i32,
        e: i32,
        o: i32,
        weight: i32,
        i: u32,
        u: u32,
        s: u32,
        c: u32,
        p: u32,
        k: u32,
        q: u32,
        f: u32,
        n: *const u16,
    ) -> H;
    fn TextOutW(d: H, x: i32, y: i32, s: *const u16, n: i32) -> i32;
    fn SetTextColor(d: H, c: u32) -> u32;
    fn SetBkMode(d: H, m: i32) -> i32;
    fn GetTextExtentPoint32W(d: H, s: *const u16, n: i32, o: *mut [i32; 2]) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(n: *const u16) -> H;
    fn GetProcAddress(m: H, n: *const i8) -> *const c_void;
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
/// a dark title; taken at run time, for the tools that build this may have no dwmapi to link with
unsafe fn dark_title(h: H) {
    const NAME: &CStr = c"DwmSetWindowAttribute";
    let m = LoadLibraryW(wide("dwmapi.dll").as_ptr());
    if m.is_null() {
        return;
    }
    let f = GetProcAddress(m, NAME.as_ptr());
    if !f.is_null() {
        let f: extern "system" fn(H, u32, *const i32, u32) -> i32 = std::mem::transmute(f);
        f(h, 20, &1, 4);
    }
}
/// the buffer of one picture of the window and the letters for it
pub struct Ink {
    dc: H,
    bmp: H,
    px: *mut u8,
    len: usize,
    fonts: [H; 4],
}
impl Ink {
    pub fn new(k: f32) -> Ink {
        Ink::try_new(k).expect("no picture for the settings")
    }
    /// None: Windows gave no picture, the next tick asks again
    fn try_new(k: f32) -> Option<Ink> {
        unsafe {
            let (w, h) = panel::size(k);
            let dc = CreateCompatibleDC(null_mut());
            let (bmp, px) = crate::win::picture(dc, w, -h);
            if px.is_null() {
                DeleteDC(dc);
                return None;
            }
            SelectObject(dc, bmp);
            SetBkMode(dc, 1);
            let face = wide("Consolas");
            let fonts = FONTS.map(|(size, bold)| {
                let tall = -(size * k).round() as i32;
                CreateFontW(tall, 0, 0, 0, bold, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr())
            });
            Some(Ink {
                dc,
                bmp,
                px,
                len: (w * h * 4) as usize,
                fonts,
            })
        }
    }
}
impl Pen for Ink {
    fn px(&mut self) -> &mut [u8] {
        unsafe {
            // the letters must be there before the points are touched
            GdiFlush();
            std::slice::from_raw_parts_mut(self.px, self.len)
        }
    }
    fn long(&self, font: usize, s: &str) -> f32 {
        let t = wide(s);
        let mut o = [0; 2];
        unsafe {
            SelectObject(self.dc, self.fonts[font]);
            GetTextExtentPoint32W(self.dc, t.as_ptr(), t.len() as i32 - 1, &mut o);
        }
        o[0] as f32
    }
    fn write(&mut self, x: i32, y: i32, font: usize, c: [u8; 3], s: &str) {
        let t = wide(s);
        unsafe {
            SelectObject(self.dc, self.fonts[font]);
            SetTextColor(
                self.dc,
                c[0] as u32 | (c[1] as u32) << 8 | (c[2] as u32) << 16,
            );
            TextOutW(self.dc, x, y, t.as_ptr(), t.len() as i32 - 1);
        }
    }
}
impl Drop for Ink {
    fn drop(&mut self) {
        unsafe {
            DeleteDC(self.dc);
            DeleteObject(self.bmp);
            for f in self.fonts {
                DeleteObject(f);
            }
        }
    }
}
static WINDOW: AtomicIsize = AtomicIsize::new(0);
// the buffer lives as long as the window
thread_local! { static CANVAS: RefCell<Option<Ink>> = const { RefCell::new(None) }; }
/// the scale of the open window, kept from its opening: the buffer and the window are of that size, whatever becomes of the screen
static SCALE: AtomicU32 = AtomicU32::new(0);
fn scale() -> f32 {
    f32::from_bits(SCALE.load(Relaxed))
}
unsafe fn again(h: H) {
    InvalidateRect(h, null(), 0);
}
unsafe fn show(h: H) {
    let mut p: Paint = std::mem::zeroed();
    let dc = BeginPaint(h, &mut p);
    CANVAS.with(|c| {
        let mut c = c.borrow_mut();
        let k = scale();
        if c.is_none() {
            panel::spoil();
            *c = Ink::try_new(k);
        }
        // no picture from Windows: the next tick asks again
        let Some(ink) = c.as_mut() else { return };
        panel::draw(ink, k);
        GdiFlush();
        let [l, t, r, b] = p.r;
        BitBlt(dc, l, t, r - l, b - t, ink.dc, l, t, 0x00CC0020);
    });
    EndPaint(h, &p);
}
unsafe extern "system" fn proc(h: H, m: u32, w: usize, l: isize) -> isize {
    let (x, y) = ((l & 0xFFFF) as i16 as i32, (l >> 16 & 0xFFFF) as i16 as i32);
    match m {
        0xF => {
            show(h);
            0
        }
        0x14 => 1,
        0x113 => {
            if IsIconic(h) == 0 {
                match panel::tick() {
                    Tick::Whole => again(h),
                    Tick::Portrait => {
                        let R { l, t, r, b } = panel::frame(scale());
                        InvalidateRect(h, &[l, t, r, b], 0);
                    }
                    Tick::Nothing => {}
                }
            }
            0
        }
        0x200 => {
            let mut t = Track {
                size: std::mem::size_of::<Track>() as u32,
                flags: 2,
                h,
                time: 0,
            };
            TrackMouseEvent(&mut t);
            let (over, anew) = panel::moved(x, y, scale());
            SetCursor(LoadCursorW(null_mut(), if over { 32649 } else { 32512 }));
            if anew {
                again(h);
            }
            0
        }
        0x2A3 => {
            if panel::left() {
                again(h);
            }
            0
        }
        0x201 | 0x203 => {
            let got = if m == 0x203 {
                panel::twice(x, y, scale())
            } else {
                panel::press(x, y, scale())
            };
            match got {
                Press::Held => {
                    SetCapture(h);
                }
                Press::Order(o) => crate::win::order(h, o),
                Press::Done => {}
            }
            again(h);
            0
        }
        0x202 => {
            if panel::release() {
                ReleaseCapture();
                again(h);
            }
            0
        }
        0x215 => {
            panel::lose();
            0
        }
        0x100 if w == 27 => {
            SendMessageW(h, 0x10, 0, 0);
            0
        }
        0x5 => {
            panel::OPEN.store(w != 1, Relaxed);
            0
        }
        0x10 => {
            KillTimer(h, 1);
            WINDOW.store(0, Relaxed);
            DestroyWindow(h);
            CANVAS.with(|c| c.borrow_mut().take());
            panel::closed();
            0
        }
        _ => DefWindowProcW(h, m, w, l),
    }
}
/// is it the window in front
pub fn covers(front: H) -> bool {
    let h = WINDOW.load(Relaxed);
    h != 0 && h == front as isize
}
/// opens the window or brings it to the front; call it in the thread that listens to messages
pub unsafe fn open() {
    let h = WINDOW.load(Relaxed) as H;
    if !h.is_null() {
        if IsIconic(h) != 0 {
            ShowWindow(h, 9);
        }
        SetForegroundWindow(h);
        return;
    }
    let k = panel::scale(GetDpiForSystem(), GetSystemMetrics(1));
    SCALE.store(k.to_bits(), Relaxed);
    let c = wide("spider-settings");
    RegisterClassW(&Class {
        style: 8, /* tells of double clicks */
        f: proc,
        a: 0,
        b: 0,
        inst: null_mut(),
        icon: null_mut(),
        cur: null_mut(),
        brush: null_mut(),
        menu: null(),
        name: c.as_ptr(),
    });
    let style = 0x00CA0000u32;
    let (wi, ta) = panel::size(scale());
    let mut r = [0, 0, wi, ta];
    AdjustWindowRectExForDpi(&mut r, style, 0, 0, GetDpiForSystem());
    let (w, t) = (r[2] - r[0], r[3] - r[1]);
    let h = CreateWindowExW(
        0,
        c.as_ptr(),
        wide(panel::title()).as_ptr(),
        style,
        (GetSystemMetrics(0) - w) / 2,
        ((GetSystemMetrics(1) - t) / 2 - 16).max(0),
        w,
        t,
        null_mut(),
        null_mut(),
        null_mut(),
        null_mut(),
    );
    if h.is_null() {
        return;
    }
    dark_title(h);
    crate::win::set_icons(h);
    WINDOW.store(h as isize, Relaxed);
    panel::opened();
    SetTimer(h, 1, 90, null_mut());
    if crate::win::lies_under() {
        // a check: shown without being brought to the front, and put under all the others
        ShowWindow(h, 8);
        SetWindowPos(h, 1 as H, 0, 0, 0, 0, 0x13);
    } else {
        ShowWindow(h, 5);
        SetForegroundWindow(h);
    }
}
