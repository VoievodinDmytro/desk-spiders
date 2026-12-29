// Windows: a layered window of the size of the animal, the icon near the clock, the ordinary window.
#![allow(non_snake_case, non_camel_case_types, clippy::upper_case_acronyms)]
use crate::{
    desk::{glow, wants_notice, Place, Room},
    gl::Gl,
    keep::*,
    lang::{by_id, tr},
    menu::{brief, choose, doubt, sure, Item},
};
use std::{
    ffi::{c_char, c_void, CStr},
    ptr::{null, null_mut},
    sync::atomic::{AtomicBool, AtomicI32, Ordering::Relaxed},
};
/// there are windows for a fly and for a cobweb
pub const GUESTS: bool = true;
pub const SOUNDS: bool = true;
pub use crate::settings::Ink;
pub use crate::soundout::Player;
pub const SYSTEM: &str = "As in Windows";
pub const BY_ITSELF: &str = "By itself: a dark body on light places";
type H = *mut c_void;
type W = usize;
type L = isize;
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct PT {
    x: i32,
    y: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct RC {
    l: i32,
    t: i32,
    r: i32,
    b: i32,
}
#[repr(C)]
struct WC {
    style: u32,
    f: unsafe extern "system" fn(H, u32, W, L) -> L,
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
struct MSG {
    h: H,
    m: u32,
    w: W,
    l: L,
    t: u32,
    p: PT,
    x: u32,
}
#[repr(C)]
#[derive(Default)]
struct BI {
    size: u32,
    w: i32,
    h: i32,
    planes: u16,
    bits: u16,
    comp: u32,
    img: u32,
    a: i32,
    b: i32,
    c: u32,
    d: u32,
    col: u32,
}
#[repr(C)]
struct NID {
    size: u32,
    h: H,
    id: u32,
    flags: u32,
    msg: u32,
    icon: H,
    tip: [u16; 128],
    rest: [u8; 1024],
}
/// UPDATELAYEREDWINDOWINFO
#[repr(C)]
struct Layered {
    size: u32,
    dst: H,
    at: *const PT,
    sz: *const PT,
    src: H,
    from: *const PT,
    key: u32,
    blend: *const u32,
    flags: u32,
    dirty: *const RC,
}
#[link(name = "user32")]
extern "system" {
    fn SystemParametersInfoW(a: u32, b: u32, r: *mut RC, c: u32) -> i32;
    fn UpdateLayeredWindowIndirect(h: H, i: *const Layered) -> i32;
    fn RegisterClassW(c: *const WC) -> u16;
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
    fn GetMessageW(m: *mut MSG, h: H, a: u32, b: u32) -> i32;
    fn TrackPopupMenu(m: H, f: u32, x: i32, y: i32, r: i32, h: H, rc: *const RC) -> i32;
    fn DestroyMenu(m: H) -> i32;
    fn SetForegroundWindow(h: H) -> i32;
    fn DefWindowProcW(h: H, m: u32, w: W, l: L) -> L;
    fn PeekMessageW(m: *mut MSG, h: H, a: u32, b: u32, r: u32) -> i32;
    fn DispatchMessageW(m: *const MSG) -> L;
    fn TranslateMessage(m: *const MSG) -> i32;
    fn GetDC(h: H) -> H;
    fn ShowWindow(h: H, c: i32) -> i32;
    fn GetSystemMetrics(i: i32) -> i32;
    fn GetAsyncKeyState(k: i32) -> i16;
    fn GetCursorPos(p: *mut PT) -> i32;
    fn GetClientRect(h: H, r: *mut RC) -> i32;
    fn GetWindowRect(h: H, r: *mut RC) -> i32;
    fn SetWindowPos(h: H, a: H, x: i32, y: i32, w: i32, t: i32, f: u32) -> i32;
    fn SetWindowLongW(h: H, i: i32, v: i32) -> i32;
    fn GetWindowLongW(h: H, i: i32) -> i32;
    fn GetWindow(h: H, c: u32) -> H;
    fn GetForegroundWindow() -> H;
    fn GetClassNameW(h: H, s: *mut u16, n: i32) -> i32;
    fn GetWindowThreadProcessId(h: H, p: *mut u32) -> u32;
    fn SetProcessDpiAwarenessContext(c: isize) -> i32;
    fn MsgWaitForMultipleObjects(n: u32, h: *const H, a: i32, ms: u32, k: u32) -> u32;
    fn LoadCursorW(i: H, n: usize) -> H;
    fn DestroyIcon(i: H) -> i32;
    fn LoadImageW(i: H, name: usize, kind: u32, w: i32, h: i32, flags: u32) -> H;
    fn SendMessageW(h: H, m: u32, w: usize, l: isize) -> isize;
    fn GetGUIThreadInfo(thread: u32, i: *mut Typed) -> i32;
    fn ClientToScreen(h: H, p: *mut PT) -> i32;
    fn RegisterWindowMessageW(s: *const u16) -> u32;
    fn FindWindowW(c: *const u16, t: *const u16) -> H;
    fn AllowSetForegroundWindow(p: u32) -> i32;
    fn PostMessageW(h: H, m: u32, w: W, l: L) -> i32;
    fn CreatePopupMenu() -> H;
    fn AppendMenuW(m: H, f: u32, id: usize, s: *const u16) -> i32;
    fn MessageBoxW(h: H, t: *const u16, c: *const u16, f: u32) -> i32;
    fn IsWindowVisible(h: H) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn ChoosePixelFormat(d: H, p: *const u8) -> i32;
    fn SetPixelFormat(d: H, i: i32, p: *const u8) -> i32;
    fn SwapBuffers(d: H) -> i32;
    fn CreateCompatibleDC(d: H) -> H;
    fn CreateDIBSection(d: H, b: *const BI, u: u32, p: *mut *mut u8, s: H, o: u32) -> H;
    fn SelectObject(d: H, o: H) -> H;
    fn DeleteObject(o: H) -> i32;
    fn StretchBlt(
        d: H,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        s: H,
        a: i32,
        b: i32,
        c: i32,
        e: i32,
        r: u32,
    ) -> i32;
    fn SetStretchBltMode(d: H, m: i32) -> i32;
    fn GdiFlush() -> i32;
}
#[link(name = "opengl32")]
extern "system" {
    fn wglCreateContext(d: H) -> H;
    fn wglMakeCurrent(d: H, c: H) -> i32;
    fn wglGetProcAddress(n: *const c_char) -> *const c_void;
}
#[link(name = "kernel32")]
extern "system" {
    fn CreateMutexW(a: H, o: i32, n: *const u16) -> H;
    fn GetLastError() -> u32;
    fn GetCurrentProcess() -> H;
    fn GetCurrentProcessId() -> u32;
    fn SetPriorityClass(p: H, c: u32) -> i32;
    fn GetProcessTimes(p: H, a: *mut u64, b: *mut u64, k: *mut u64, u: *mut u64) -> i32;
    fn AttachConsole(p: u32) -> i32;
    fn LoadLibraryA(n: *const c_char) -> H;
    fn GetProcAddress(m: H, n: *const c_char) -> *const c_void;
    fn GetUserDefaultUILanguage() -> u16;
}
#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(m: u32, d: *const NID) -> i32;
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
pub fn say(s: &str) {
    unsafe {
        AttachConsole(u32::MAX);
    }
    println!("{s}");
    if wants_notice(false, std::env::args().len()) {
        unsafe {
            MessageBoxW(
                null_mut(),
                wide(s).as_ptr(),
                wide(tr("Spider")).as_ptr(),
                0x10,
            );
        }
    }
}
static KEY: AtomicI32 = AtomicI32::new(0);
static HIT: AtomicI32 = AtomicI32::new(-1);
static REBORN: AtomicI32 = AtomicI32::new(0);
unsafe extern "system" fn proc(h: H, m: u32, w: W, l: L) -> L {
    match m {
        0x8001 => {
            let e = (l & 0xFFFF) as u32;
            if e == 0x202 {
                crate::settings::open();
            } else if e == 0x205 {
                menu(h);
            }
            0
        }
        0x10 | 2 => {
            QUIT.store(1, Relaxed);
            0
        }
        0x100 => {
            KEY.store(w as i32, Relaxed);
            0
        }
        0x201 => {
            HIT.store(l as i32, Relaxed);
            0
        }
        0x14 => 1,
        m if m >= 0xC000 && m == REBORN.load(Relaxed) as u32 => {
            icon(h, 0);
            0
        } // the taskbar has been started anew
        _ => DefWindowProcW(h, m, w, l),
    }
}
/// only what is wanted at once; everything else is in the settings window
unsafe fn menu(h: H) {
    let m = CreatePopupMenu();
    for i in brief() {
        match i {
            Item::Order(id, s, _) => AppendMenuW(m, 0, id as usize, wide(tr(s)).as_ptr()),
            _ => AppendMenuW(m, 0x800, 0, null()),
        };
    }
    let mut p = PT::default();
    GetCursorPos(&mut p);
    SetForegroundWindow(h);
    let c = TrackPopupMenu(m, 0x182, p.x, p.y, 0, h, null());
    DestroyMenu(m);
    if c == 1 {
        crate::settings::open();
    } else {
        choose(c as u32, |t| ask(h, t));
    }
}
/// an order of the settings window: the same as in the menu
pub fn order(h: *mut c_void, id: u32) {
    choose(id, |t| ask(h, t));
}
/// yes or no, and no is under the Enter key
fn ask(h: H, text: &str) -> bool {
    sure(text, |text, title| unsafe {
        MessageBoxW(
            h,
            wide(text).as_ptr(),
            wide(title).as_ptr(),
            0x4 | 0x20 | 0x100 | 0x10000 | 0x40000,
        ) == 6
    })
}
pub fn answer() {
    unsafe {
        for b in [7usize, 6] {
            std::thread::spawn(move || {
                for _ in 0..40 {
                    std::thread::sleep(std::time::Duration::from_millis(50));
                    let w = FindWindowW(null(), wide(doubt()).as_ptr());
                    if !w.is_null() {
                        PostMessageW(w, 0x111, b, 0);
                        break;
                    }
                }
            });
            println!(
                "answer {b}: forget {}",
                ask(null_mut(), &crate::menu::parting())
            );
        }
    }
}
/// the icon and its menu live in a thread of their own: while the menu is open the animals go on
unsafe fn tray(name: &'static str) -> H {
    let (a, b) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let h = open(0, 0x80000000, (0, 0, 16, 16), name);
        icon(h, 0);
        a.send(h as usize).unwrap();
        let mut m: MSG = std::mem::zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    });
    b.recv().unwrap() as H
}
/// where the settings would lie beside the program
fn beside() -> Option<std::path::PathBuf> {
    Some(std::env::current_exe().ok()?.parent()?.join("spiders.txt"))
}
/// where they are written: chosen once, see place.rs
pub fn folder() -> Option<std::path::PathBuf> {
    static CHOSEN: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();
    CHOSEN
        .get_or_init(|| {
            let local = std::env::var_os("LOCALAPPDATA").map(Into::into);
            Some(crate::place::choose(&beside()?, local).parent()?.into())
        })
        .clone()
}
/// what is read for a file that is written
pub fn read_from(f: &std::path::Path) -> std::path::PathBuf {
    match beside() {
        Some(b) => crate::place::read_from(f.into(), &b),
        None => f.into(),
    }
}
pub fn tongue() -> i32 {
    by_id(unsafe { GetUserDefaultUILanguage() })
}
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> H;
}
/// the icon that build.rs puts into the exe, in the small size of the system or the big one
unsafe fn app_icon(big: bool) -> H {
    let (x, y) = if big { (11, 12) } else { (49, 50) };
    LoadImageW(
        GetModuleHandleW(null()),
        1,
        1,
        GetSystemMetrics(x),
        GetSystemMetrics(y),
        0x8000,
    )
}
/// for the title bar, the task bar and Alt+Tab
pub(crate) unsafe fn set_icons(h: H) {
    for big in [false, true] {
        SendMessageW(h, 0x80, big as usize, app_icon(big) as isize);
    }
}
/// GUITHREADINFO of Windows
#[repr(C)]
struct Typed {
    size: u32,
    flags: u32,
    windows: [H; 5],
    caret: H,
    rc: [i32; 4],
}
/// where the text cursor of the window in front stands, on the screen; None where a program draws its own (most browsers). Only this place is asked: no keys, nothing of what is written
pub fn caret(whole: (i32, i32)) -> Option<(f32, f32)> {
    unsafe {
        let front = GetForegroundWindow();
        if front.is_null() || crate::settings::covers(front) {
            return None;
        }
        let mut i: Typed = std::mem::zeroed();
        i.size = std::mem::size_of::<Typed>() as u32;
        if GetGUIThreadInfo(GetWindowThreadProcessId(front, null_mut()), &mut i) == 0
            || i.caret.is_null()
        {
            return None;
        }
        let mut p = PT {
            x: i.rc[0],
            y: (i.rc[1] + i.rc[3]) / 2,
        };
        if ClientToScreen(i.caret, &mut p) == 0
            || p.x < 0
            || p.y < 0
            || p.x >= whole.0
            || p.y >= whole.1
        {
            return None;
        }
        Some((p.x as f32, p.y as f32))
    }
}
#[test]
fn thread_info_as_windows_has_it() {
    assert_eq!(std::mem::size_of::<Typed>(), 72);
}
unsafe fn icon(h: H, what: u32) {
    let mut n: NID = std::mem::zeroed();
    n.size = 976;
    n.h = h;
    n.id = 1;
    n.flags = 7;
    n.msg = 0x8001;
    n.icon = app_icon(false);
    for (a, b) in n
        .tip
        .iter_mut()
        .zip(wide(tr("Spider: click for the settings")))
    {
        *a = b;
    }
    Shell_NotifyIconW(what, &n);
    DestroyIcon(n.icon);
}
unsafe fn open(ex: u32, style: u32, r: (i32, i32, i32, i32), title: &str) -> H {
    let c = wide("beasts");
    RegisterClassW(&WC {
        style: 0x20,
        f: proc,
        a: 0,
        b: 0,
        inst: null_mut(),
        icon: null_mut(),
        cur: LoadCursorW(null_mut(), 32512),
        brush: null_mut(),
        menu: null(),
        name: c.as_ptr(),
    });
    CreateWindowExW(
        ex,
        c.as_ptr(),
        wide(title).as_ptr(),
        style,
        r.0,
        r.1,
        r.2,
        r.3,
        null_mut(),
        null_mut(),
        null_mut(),
        null_mut(),
    )
}
unsafe fn find(n: &CStr) -> *const c_void {
    let p = wglGetProcAddress(n.as_ptr());
    if (p as isize) < 4 && (p as isize) > -2 {
        GetProcAddress(LoadLibraryA(c"opengl32.dll".as_ptr()), n.as_ptr())
    } else {
        p
    }
}
unsafe fn dc(h: H) -> (H, Gl) {
    let d = GetDC(h);
    let mut p = [0u8; 40];
    p[0] = 40;
    p[2] = 1;
    p[4] = 0x25;
    p[9] = 24;
    let i = ChoosePixelFormat(d, p.as_ptr());
    SetPixelFormat(d, i, p.as_ptr());
    let c = wglCreateContext(d);
    wglMakeCurrent(d, c);
    (d, Gl::load(|n| find(n)))
}
/// the functions of the current context; None: it lacks some
pub(crate) fn functions() -> Option<Gl> {
    Gl::try_load(|n| unsafe { find(n) })
}
/// a hidden window for a context made anew; nothing that happens to it ends the program
pub(crate) fn bare() -> H {
    unsafe extern "system" fn plain(h: H, m: u32, w: W, l: L) -> L {
        DefWindowProcW(h, m, w, l)
    }
    let c = wide("beasts-card");
    unsafe {
        RegisterClassW(&WC {
            style: 0x20,
            f: plain,
            a: 0,
            b: 0,
            inst: null_mut(),
            icon: null_mut(),
            cur: null_mut(),
            brush: null_mut(),
            menu: null(),
            name: c.as_ptr(),
        });
        CreateWindowExW(
            0,
            c.as_ptr(),
            c.as_ptr(),
            0x80000000,
            0,
            0,
            16,
            16,
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
        )
    }
}
/// for the check: so many pictures are refused
pub static REFUSED: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
pub fn pump() {
    unsafe {
        let mut m: MSG = std::mem::zeroed();
        while PeekMessageW(&mut m, null_mut(), 0, 0, 1) != 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}
/// bytes of its own memory, for the checks
pub fn held() -> f32 {
    #[link(name = "kernel32")]
    extern "system" {
        fn K32GetProcessMemoryInfo(p: H, c: *mut [usize; 10], n: u32) -> i32;
    }
    let mut c = [0usize; 10];
    unsafe {
        K32GetProcessMemoryInfo(
            GetCurrentProcess(),
            &mut c,
            std::mem::size_of_val(&c) as u32,
        );
    }
    c[9] as f32
}
pub fn cpu() -> f64 {
    unsafe {
        let mut t = [0u64; 4];
        let p = t.as_mut_ptr();
        GetProcessTimes(GetCurrentProcess(), p, p.add(1), p.add(2), p.add(3));
        (t[2] + t[3]) as f64 / 1e7
    }
}
/// an ordinary window lies above: Windows sometimes keeps the mark «topmost» and loses the place itself. Other topmost ones do not count, or two pets would push each other for ever
unsafe fn sunk(pet: H) -> bool {
    if GetWindowLongW(pet, -20) & 8 == 0 {
        return true;
    }
    let mut h = GetWindow(pet, 3);
    for _ in 0..400 {
        if h.is_null() {
            break;
        }
        if IsWindowVisible(h) != 0 && GetWindowLongW(h, -20) & 8 == 0 {
            return true;
        }
        h = GetWindow(h, 3);
    }
    false
}
/// a game or a video over the whole screen
pub fn busy() -> bool {
    unsafe {
        let f = GetForegroundWindow();
        if f.is_null() {
            return false;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(f, &mut pid);
        let mut s = [0u16; 64];
        let n = GetClassNameW(f, s.as_mut_ptr(), 64) as usize;
        let c = String::from_utf16_lossy(&s[..n]);
        if pid == GetCurrentProcessId()
            || [
                "Progman",
                "WorkerW",
                "Shell_TrayWnd",
                "Windows.UI.Core.CoreWindow",
                "GLFW30",
                "beasts",
            ]
            .contains(&c.as_str())
            || GetWindowLongW(f, -16) as u32 & 0xC00000 == 0xC00000
        {
            return false;
        }
        let mut r = RC::default();
        GetWindowRect(f, &mut r);
        let (w, h) = screen();
        r.l <= 0 && r.t <= 0 && r.r >= w && r.b >= h
    }
}
#[derive(PartialEq, Debug)]
enum Key {
    Quit,
    Whole,
    Letters(i32),
}
fn key(code: i32) -> Option<Key> {
    match code {
        27 | 81 => Some(Key::Quit),
        122 => Some(Key::Whole),
        107 | 187 => Some(Key::Letters(1)),
        109 | 189 => Some(Key::Letters(-1)),
        _ => None,
    }
}
fn click_at(hit: i32) -> Option<(f32, f32)> {
    (hit >= 0).then_some(((hit & 0xFFFF) as f32, (hit >> 16) as f32))
}
pub fn window(test: f32) {
    unsafe {
        SetProcessDpiAwarenessContext(-4);
        let (sw, sh) = screen();
        let (w, h) = (sw * 3 / 4, sh * 3 / 4);
        let place = ((sw - w) / 2, (sh - h) / 2, w, h);
        let own = open(0, 0x10CF0000, place, tr("Spider"));
        let (dc, g) = dc(own);
        let p = find(c"wglSwapIntervalEXT");
        if !p.is_null() {
            let f: extern "system" fn(i32) -> i32 = std::mem::transmute(p);
            f(1);
        }
        let mut room = Room::new(g, test);
        let mut big = false;
        while QUIT.load(Relaxed) == 0 {
            pump();
            let more = match key(KEY.swap(0, Relaxed)) {
                Some(Key::Quit) => break,
                Some(Key::Whole) => {
                    big = !big;
                    SetWindowLongW(
                        own,
                        -16,
                        if big {
                            0x90000000u32 as i32
                        } else {
                            0x10CF0000
                        },
                    );
                    if big {
                        SetWindowPos(own, null_mut(), 0, 0, sw, sh, 0x20);
                    } else {
                        SetWindowPos(own, null_mut(), place.0, place.1, place.2, place.3, 0x20);
                    }
                    0
                }
                Some(Key::Letters(n)) => n,
                None => 0,
            };
            let mut r = RC::default();
            GetClientRect(own, &mut r);
            let window = (r.r, r.b);
            let Some(at) = room.step(window, more, || click_at(HIT.swap(-1, Relaxed))) else {
                continue;
            };
            room.draw(at, Some(window));
            SwapBuffers(dc);
            if room.done() {
                break;
            }
        }
    }
}
pub fn run(life: impl FnOnce() + Send + 'static) {
    unsafe {
        SetProcessDpiAwarenessContext(-4);
    }
    life()
}
/// the window behind the icon: a second start finds the first one by it
const TRAY: &str = "Spider by the clock";
/// a second start opens the settings of the first one, or it would look as if nothing happened
pub fn alone() -> bool {
    unsafe {
        CreateMutexW(null_mut(), 0, wide("beasts-over-desktop").as_ptr());
        if GetLastError() != 183 {
            return true;
        }
        // the first one may be still on its way
        for _ in 0..30 {
            let h = FindWindowW(wide("beasts").as_ptr(), wide(TRAY).as_ptr());
            if !h.is_null() {
                AllowSetForegroundWindow(u32::MAX);
                PostMessageW(h, 0x8001, 0, 0x202);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        false
    }
}
pub fn humble() {
    unsafe {
        SetPriorityClass(GetCurrentProcess(), 0x4000);
    }
}
pub fn card() -> Gl {
    unsafe { dc(open(0, 0x80000000, (0, 0, 16, 16), "Spider")).1 }
}
pub fn screen() -> (i32, i32) {
    unsafe { (GetSystemMetrics(0), GetSystemMetrics(1)) }
}
pub fn mouse() -> (i32, i32) {
    let mut p = PT::default();
    unsafe {
        GetCursorPos(&mut p);
    }
    (p.x, p.y)
}
pub fn pressed() -> (bool, bool) {
    let key = unsafe { GetAsyncKeyState(1) };
    (key as u16 & 0x8000 != 0, key & 1 != 0)
}
pub fn rest(ms: u32) {
    unsafe {
        MsgWaitForMultipleObjects(0, null(), 0, ms, 0x4FF);
    }
}
pub struct Tray(H);
impl Tray {
    pub fn new() -> Tray {
        unsafe {
            REBORN.store(
                RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) as i32,
                Relaxed,
            );
            Tray(tray(TRAY))
        }
    }
    /// as a click on the icon
    pub fn settings(&self) {
        unsafe {
            PostMessageW(self.0, 0x8001, 0, 0x202);
        }
    }
    /// the words of the icon in the language of now
    pub fn tip(&self) {
        unsafe {
            icon(self.0, 1);
        }
    }
    pub fn gone(self) {
        unsafe {
            icon(self.0, 2);
        }
    }
}
/// a null picture: Windows gave none
pub unsafe fn picture(d: H, w: i32, h: i32) -> (H, *mut u8) {
    if REFUSED.load(Relaxed) > 0 {
        REFUSED.fetch_sub(1, Relaxed);
        return (null_mut(), null_mut());
    }
    let i = BI {
        size: 40,
        w,
        h,
        planes: 1,
        bits: 32,
        ..Default::default()
    };
    let mut bits = null_mut();
    (CreateDIBSection(d, &i, 0, &mut bits, null_mut(), 0), bits)
}
/// a check must not get in the way of the one who works: its windows lie under all the others
static UNDER: AtomicBool = AtomicBool::new(false);
pub fn under() {
    UNDER.store(true, Relaxed);
}
fn top() -> H {
    if UNDER.load(Relaxed) {
        1 as H
    } else {
        -1isize as H
    }
}
/// a window over everything that takes no clicks, and its picture
unsafe fn over(title: &str, screen: H) -> (H, H) {
    let low = UNDER.load(Relaxed);
    let ex = 0x80000 | 0x20 | 8 | 0x80 | 0x08000000;
    let h = open(
        if low { ex & !8 } else { ex },
        0x80000000,
        (0, 0, 16, 16),
        title,
    );
    if low {
        SetWindowPos(h, top(), 0, 0, 0, 0, 0x13);
    }
    (h, CreateCompatibleDC(screen))
}
/// hands the picture to Windows: all of it, or only the dirty part; false if it was not taken
unsafe fn layered(
    (h, screen, mem): (H, H, H),
    at: (i32, i32),
    size: (i32, i32),
    level: u8,
    dirty: Option<(usize, usize, usize, usize)>,
) -> bool {
    let at = PT { x: at.0, y: at.1 };
    let size = PT {
        x: size.0,
        y: size.1,
    };
    let dirty = dirty.map(|d| RC {
        l: d.0 as i32,
        t: d.1 as i32,
        r: d.2 as i32,
        b: d.3 as i32,
    });
    let blend = 0x01000000 | (level as u32) << 16;
    UpdateLayeredWindowIndirect(
        h,
        &Layered {
            size: std::mem::size_of::<Layered>() as u32,
            dst: screen,
            at: &at,
            sz: &size,
            src: mem,
            from: &PT::default(),
            key: 0,
            blend: &blend,
            flags: 2,
            dirty: dirty.as_ref().map_or(null(), |d| d),
        },
    ) != 0
}
/// where the taskbar begins, or the height of the screen
pub fn floor(whole: (i32, i32)) -> i32 {
    let mut r = RC {
        l: 0,
        t: 0,
        r: whole.0,
        b: whole.1,
    };
    unsafe {
        SystemParametersInfoW(0x30, 0, &mut r, 0);
    }
    r.b
}
/// a click there is not a call for the animal
pub fn over_settings() -> bool {
    crate::settings::covers(unsafe { GetForegroundWindow() })
}
/// the checks keep their windows under all the others
pub fn lies_under() -> bool {
    UNDER.load(Relaxed)
}
pub struct Pet {
    h: H,
    screen: H,
    mem: H,
    bmp: H,
    bits: (*mut u8, usize),
    /// the size the picture was made for
    of: (i32, i32),
}
impl Pet {
    pub fn new() -> Pet {
        unsafe {
            let screen = GetDC(null_mut());
            let (h, mem) = over("Spider over the desktop", screen);
            Pet {
                h,
                screen,
                mem,
                bmp: null_mut(),
                bits: (std::ptr::NonNull::dangling().as_ptr(), 0),
                of: (0, 0),
            }
        }
    }
    pub fn canvas(&mut self, w: i32, h: i32) {
        unsafe {
            let (n, bits) = picture(self.screen, w, h);
            if n.is_null() || bits.is_null() {
                // the picture before stays; has() says that this size is not there
                if !n.is_null() {
                    DeleteObject(n);
                }
                return;
            }
            SelectObject(self.mem, n);
            if !self.bmp.is_null() {
                DeleteObject(self.bmp);
            }
            self.bmp = n;
            // a negative height: the rows go from the top
            self.bits = (bits, (w * h.abs() * 4) as usize);
            self.of = (w, h.abs());
        }
    }
    pub fn px(&mut self) -> &mut [u8] {
        unsafe { std::slice::from_raw_parts_mut(self.bits.0, self.bits.1) }
    }
    /// is the picture of this size there
    pub fn has(&self, w: i32, h: i32) -> bool {
        self.of == (w, h.abs())
    }
    /// the picture to the screen; only the dirty part of it is new
    pub fn put(
        &mut self,
        at: (i32, i32),
        size: (i32, i32),
        _whole: (i32, i32),
        dirty: Option<(usize, usize, usize, usize)>,
    ) -> bool {
        unsafe { layered((self.h, self.screen, self.mem), at, size, 255, dirty) }
    }
    /// to the top, whether it has lost its place or not
    pub fn raise(&self) {
        unsafe {
            SetWindowPos(self.h, top(), 0, 0, 0, 0, 0x13);
        }
    }
    pub fn show(&self, yes: bool) {
        unsafe {
            ShowWindow(self.h, if yes { 8 } else { 0 });
            if yes && UNDER.load(Relaxed) {
                SetWindowPos(self.h, top(), 0, 0, 0, 0, 0x13);
            }
        }
    }
    pub fn lift(&self) {
        unsafe {
            if !UNDER.load(Relaxed) && sunk(self.h) {
                self.raise();
            }
        }
    }
    pub fn visible(&self) -> bool {
        unsafe { IsWindowVisible(self.h) != 0 }
    }
}
/// the window of the fly or of the cobweb; its rows go from the top
pub struct Guest(Pet);
impl Guest {
    pub fn new(title: &str) -> Guest {
        unsafe {
            let screen = GetDC(null_mut());
            let (h, mem) = over(title, screen);
            Guest(Pet {
                h,
                screen,
                mem,
                bmp: null_mut(),
                bits: (std::ptr::NonNull::dangling().as_ptr(), 0),
                of: (0, 0),
            })
        }
    }
    pub fn canvas(&mut self, w: i32, h: i32) {
        self.0.canvas(w, -h);
    }
    pub fn px(&mut self) -> &mut [u8] {
        self.0.px()
    }
    pub fn has(&self, w: i32, h: i32) -> bool {
        self.0.has(w, h)
    }
    /// level: how well the whole of it is seen
    pub fn put(
        &mut self,
        at: (i32, i32),
        size: (i32, i32),
        level: u8,
        dirty: Option<(usize, usize, usize, usize)>,
    ) {
        unsafe {
            layered(
                (self.0.h, self.0.screen, self.0.mem),
                at,
                size,
                level,
                dirty,
            );
        }
    }
    pub fn show(&self, yes: bool) {
        self.0.show(yes);
    }
    pub fn raise(&self) {
        self.0.raise();
    }
    pub fn visible(&self) -> bool {
        self.0.visible()
    }
    pub fn sunk(&self) -> bool {
        !UNDER.load(Relaxed) && unsafe { sunk(self.0.h) }
    }
}
pub struct Eye {
    screen: H,
    feel: H,
    dots: *mut u8,
}
impl Eye {
    pub fn new() -> Eye {
        unsafe {
            let screen = GetDC(null_mut());
            let feel = CreateCompatibleDC(screen);
            // the eye reads its picture without asking, so it waits for one
            let (n, dots) = loop {
                let (n, dots) = picture(screen, 16, -16);
                if !dots.is_null() {
                    break (n, dots);
                }
                std::thread::sleep(std::time::Duration::from_secs(2));
            };
            SelectObject(feel, n);
            SetStretchBltMode(feel, 4);
            Eye { screen, feel, dots }
        }
    }
    pub fn look(&mut self, at: Place) -> [u8; 256] {
        unsafe {
            StretchBlt(
                self.feel,
                0,
                0,
                16,
                16,
                self.screen,
                at.0,
                at.1,
                at.2,
                at.3,
                0x00CC0020,
            );
            GdiFlush();
            glow(std::slice::from_raw_parts(self.dots, 1024))
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keys() {
        for (code, k) in [
            (27, Some(Key::Quit)),
            (81, Some(Key::Quit)),
            (122, Some(Key::Whole)),
            (107, Some(Key::Letters(1))),
            (187, Some(Key::Letters(1))),
            (109, Some(Key::Letters(-1))),
            (189, Some(Key::Letters(-1))),
            (0, None),
        ] {
            assert_eq!(key(code), k, "{code}");
        }
    }
    #[test]
    fn where_a_click_is() {
        for (hit, at) in [
            (-1, None),
            (0, Some((0., 0.))),
            (300 << 16 | 1200, Some((1200., 300.))),
        ] {
            assert_eq!(click_at(hit), at, "{hit}");
        }
    }
}
