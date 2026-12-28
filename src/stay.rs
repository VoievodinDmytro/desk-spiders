// The menu near the clock stays open: a click on a setting changes it and its tick at once. It lives in a thread of its own, so the animals go on moving.
use std::{
    ffi::c_void,
    ptr::{null, null_mut},
    sync::atomic::{AtomicI32, AtomicIsize, Ordering::Relaxed},
};
type H = *mut c_void;
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct P {
    x: i32,
    y: i32,
}
#[repr(C)]
struct M {
    h: H,
    m: u32,
    w: usize,
    l: isize,
    t: u32,
    p: P,
}
#[link(name = "user32")]
extern "system" {
    fn SetWindowsHookExW(
        k: i32,
        f: unsafe extern "system" fn(i32, usize, isize) -> isize,
        i: H,
        t: u32,
    ) -> H;
    fn UnhookWindowsHookEx(h: H) -> i32;
    fn CallNextHookEx(h: H, c: i32, w: usize, l: isize) -> isize;
    fn WindowFromPoint(p: P) -> H;
    fn SendMessageW(h: H, m: u32, w: usize, l: isize) -> isize;
    fn PostMessageW(h: H, m: u32, w: usize, l: isize) -> i32;
    fn GetMenuItemCount(m: H) -> i32;
    fn GetSubMenu(m: H, i: i32) -> H;
    fn GetMenuItemID(m: H, i: i32) -> u32;
    fn CheckMenuItem(m: H, i: u32, f: u32) -> u32;
    fn MenuItemFromPoint(h: H, m: H, p: P) -> i32;
    fn InvalidateRect(h: H, r: *const c_void, e: i32) -> i32;
    fn FindWindowExW(p: H, a: H, c: *const u16, t: *const u16) -> H;
    fn GetWindowThreadProcessId(h: H, p: *mut u32) -> u32;
    fn GetMenuItemRect(h: H, m: H, i: u32, r: *mut [i32; 4]) -> i32;
    fn TrackPopupMenu(m: H, f: u32, x: i32, y: i32, r: i32, h: H, rc: *const c_void) -> i32;
    fn DestroyMenu(m: H) -> i32;
    fn SetForegroundWindow(h: H) -> i32;
    fn GetCursorPos(p: *mut P) -> i32;
    fn GetMessageW(m: *mut M, h: H, a: u32, b: u32) -> i32;
    fn TranslateMessage(m: *const M) -> i32;
    fn DispatchMessageW(m: *const M) -> isize;
}
#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentThreadId() -> u32;
}
use crate::{
    keep::{act, on},
    menu::is_setting,
};
static ROOT: AtomicIsize = AtomicIsize::new(0);
static TRY: [AtomicI32; 2] = [AtomicI32::new(-1), AtomicI32::new(-1)];
/// the open windows of menus of this thread
unsafe fn open() -> Vec<H> {
    let c = [35u16, 51, 50, 55, 54, 56, 0];
    let me = GetWindowThreadProcessId(DO_WINDOW.load(Relaxed) as H, null_mut());
    let mut v = vec![];
    let mut h = null_mut();
    loop {
        h = FindWindowExW(null_mut(), h, c.as_ptr(), null());
        if h.is_null() {
            return v;
        }
        if GetWindowThreadProcessId(h, null_mut()) == me {
            v.push(h);
        }
    }
}
static DO_WINDOW: AtomicIsize = AtomicIsize::new(0);
unsafe fn ticks(m: H) {
    for i in 0..GetMenuItemCount(m) {
        let s = GetSubMenu(m, i);
        if !s.is_null() {
            ticks(s);
        } else {
            let id = GetMenuItemID(m, i);
            if is_setting(id) {
                CheckMenuItem(m, i as u32, 0x400 | if on(id) { 8 } else { 0 });
            }
        }
    }
}
unsafe extern "system" fn seen(code: i32, w: usize, l: isize) -> isize {
    let m = &*(l as *const M);
    if code == 2 && m.m == 0x202 {
        let mut p = m.p;
        if TRY[0].load(Relaxed) >= 0 {
            p = P {
                x: TRY[0].load(Relaxed),
                y: TRY[1].load(Relaxed),
            };
        }
        for h in open() {
            let menu = SendMessageW(h, 0x1E1, 0, 0) as H;
            let i = MenuItemFromPoint(null_mut(), menu, p);
            if i < 0 || TRY[0].load(Relaxed) < 0 && WindowFromPoint(p) != h {
                continue;
            }
            let id = GetMenuItemID(menu, i);
            if id == u32::MAX || !is_setting(id) {
                continue;
            }
            act(id);
            ticks(ROOT.load(Relaxed) as H);
            for q in open() {
                InvalidateRect(q, null(), 0);
            }
            return 1;
        }
    }
    CallNextHookEx(null_mut(), code, w, l)
}
/// shows the menu at the mouse; settings are done inside, the answer is an order or 0
pub unsafe fn show(h: H, menu: H) -> i32 {
    ROOT.store(menu as isize, Relaxed);
    DO_WINDOW.store(h as isize, Relaxed);
    ticks(menu);
    let hook = SetWindowsHookExW(-1, seen, null_mut(), GetCurrentThreadId());
    let mut p = P::default();
    GetCursorPos(&mut p);
    SetForegroundWindow(h);
    let c = TrackPopupMenu(menu, 0x182, p.x, p.y, 0, h, null());
    UnhookWindowsHookEx(hook);
    DestroyMenu(menu);
    if is_setting(c as u32) {
        act(c as u32);
        0
    } else {
        c
    } // by the keyboard a setting comes out here
}
pub unsafe fn listen() {
    let mut m: M = std::mem::zeroed();
    while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
        TranslateMessage(&m);
        DispatchMessageW(&m);
    }
}
/// with no mouse: opens the menu, goes into the submenu number `sub`, clicks two of its settings; tells whether it is still open after each
pub unsafe fn rehearse(h: H, sub: usize, items: [u32; 2], tell: &dyn Fn(String)) {
    let nap = |ms| std::thread::sleep(std::time::Duration::from_millis(ms));
    PostMessageW(h, 0x8001, 0, 0x205);
    nap(500);
    let root = ROOT.load(Relaxed) as H;
    for i in 0..=sub {
        if GetSubMenu(root, i as i32).is_null() && GetMenuItemID(root, i as i32) == 0 {
            continue;
        } /* a line between the items */
        PostMessageW(h, 0x100, 0x28, 0);
        nap(60);
    }
    PostMessageW(h, 0x100, 0x27, 0);
    nap(500);
    tell(format!("menus open: {}", open().len()));
    for i in items {
        if let Some(w) = open().into_iter().find(|w| {
            SendMessageW(*w, 0x1E1, 0, 0) as H == GetSubMenu(ROOT.load(Relaxed) as H, sub as i32)
        }) {
            let menu = SendMessageW(w, 0x1E1, 0, 0) as H;
            let mut r = [0; 4];
            GetMenuItemRect(null_mut(), menu, i, &mut r);
            TRY[0].store((r[0] + r[2]) / 2, Relaxed);
            TRY[1].store((r[1] + r[3]) / 2, Relaxed);
            PostMessageW(h, 0x202, 0, 0);
            nap(400);
        }
        tell(format!("clicked {i}, menus open: {}", open().len()));
    }
    TRY[0].store(-1, Relaxed);
    for _ in 0..3 {
        PostMessageW(h, 0x100, 0x1B, 0);
        nap(80);
    }
    PostMessageW(h, 0x1F, 0, 0);
    nap(200);
    tell(format!("closed, menus open: {}", open().len()));
}
