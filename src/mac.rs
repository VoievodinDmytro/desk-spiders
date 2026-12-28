use crate::{
    desk::{glow, wants_notice, Place, Room},
    gl::Gl,
    keep::*,
    lang::{by_tag, pick, tr},
    menu::{self, badge, is_setting, sure, tree, Item},
};
use std::{
    ffi::{c_char, c_void, CStr, CString},
    ptr::{addr_of, null, null_mut},
    time::{Duration, Instant},
};
use std::{
    fs::TryLockError,
    io::IsTerminal,
    sync::{
        atomic::{AtomicBool, AtomicI32, AtomicPtr, Ordering::Relaxed},
        mpsc::{channel, Sender},
        Arc, Mutex, OnceLock,
    },
};
pub const SYSTEM: &str = "As in macOS";
type Id = *mut c_void;
type Sel = *const c_void;
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Point {
    x: f64,
    y: f64,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Size {
    w: f64,
    h: f64,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Rect {
    at: Point,
    size: Size,
}
fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect {
        at: Point { x, y },
        size: Size { w, h },
    }
}

#[link(name = "objc")]
extern "C" {
    fn objc_getClass(n: *const c_char) -> Id;
    fn sel_registerName(n: *const c_char) -> Sel;
    fn objc_msgSend();
    #[cfg(target_arch = "x86_64")]
    fn objc_msgSend_stret();
    fn objc_allocateClassPair(from: Id, n: *const c_char, more: usize) -> Id;
    fn objc_registerClassPair(c: Id);
    fn class_addMethod(c: Id, s: Sel, f: *const c_void, kind: *const c_char) -> bool;
    fn objc_autoreleasePoolPush() -> Id;
    fn objc_autoreleasePoolPop(p: Id);
}
#[link(name = "AppKit", kind = "framework")]
extern "C" {
    static NSFontAttributeName: Id;
    static NSForegroundColorAttributeName: Id;
}
#[link(name = "QuartzCore", kind = "framework")]
extern "C" {}
#[link(name = "OpenGL", kind = "framework")]
extern "C" {
    fn CGLChoosePixelFormat(a: *const i32, p: *mut Id, n: *mut i32) -> i32;
    fn CGLCreateContext(p: Id, share: Id, c: *mut Id) -> i32;
    fn CGLSetCurrentContext(c: Id) -> i32;
}
#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    static kCGColorSpaceSRGB: Id;
    static kCGWindowOwnerPID: Id;
    static kCGWindowLayer: Id;
    static kCGWindowBounds: Id;
    fn CGMainDisplayID() -> u32;
    fn CGDisplayBounds(d: u32) -> Rect;
    fn CGWindowListCopyWindowInfo(how: u32, from: u32) -> Id;
    fn CGRectMakeWithDictionaryRepresentation(d: Id, r: *mut Rect) -> bool;
    fn CGEventCreate(s: Id) -> Id;
    fn CGEventGetLocation(e: Id) -> Point;
    fn CGEventSourceButtonState(s: i32, b: u32) -> bool;
    fn CGEventSourceCounterForEventType(s: i32, kind: u32) -> u32;
    fn CGPreflightScreenCaptureAccess() -> bool;
    fn CGRequestScreenCaptureAccess() -> bool;
    fn CGColorSpaceCreateWithName(n: Id) -> Id;
    fn CGColorSpaceCopyPropertyList(s: Id) -> Id;
    fn CGDataProviderCreateWithData(
        own: Id,
        d: *const u8,
        n: usize,
        free: extern "C" fn(Id, *const c_void, usize),
    ) -> Id;
    fn CGImageCreate(
        w: usize,
        h: usize,
        bits: usize,
        all: usize,
        row: usize,
        space: Id,
        info: u32,
        from: Id,
        decode: *const f64,
        soft: bool,
        intent: i32,
    ) -> Id;
    fn CGBitmapContextCreate(
        d: *mut u8,
        w: usize,
        h: usize,
        bits: usize,
        row: usize,
        space: Id,
        info: u32,
    ) -> Id;
    fn CGContextDrawImage(c: Id, r: Rect, i: Id);
}
#[link(name = "IOSurface", kind = "framework")]
extern "C" {
    static kIOSurfaceWidth: Id;
    static kIOSurfaceHeight: Id;
    static kIOSurfaceBytesPerElement: Id;
    static kIOSurfacePixelFormat: Id;
    static kIOSurfaceColorSpace: Id;
    fn IOSurfaceCreate(d: Id) -> Id;
    fn IOSurfaceSetValue(s: Id, k: Id, v: Id);
    fn IOSurfaceLock(s: Id, how: u32, seed: *mut u32) -> i32;
    fn IOSurfaceUnlock(s: Id, how: u32, seed: *mut u32) -> i32;
    fn IOSurfaceGetBaseAddress(s: Id) -> *mut u8;
    fn IOSurfaceGetBytesPerRow(s: Id) -> usize;
    fn IOSurfaceIsInUse(s: Id) -> u8;
}
#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCFPreferencesAnyApplication: Id;
    fn CFPreferencesCopyAppValue(k: Id, app: Id) -> Id;
    fn CFLocaleCopyPreferredLanguages() -> Id;
    fn CFRetain(o: Id) -> Id;
    fn CFRelease(o: Id);
    fn CFArrayGetCount(a: Id) -> isize;
    fn CFArrayGetValueAtIndex(a: Id, i: isize) -> Id;
    fn CFDictionaryGetValue(d: Id, k: Id) -> Id;
    fn CFNumberGetValue(n: Id, kind: isize, to: *mut i32) -> bool;
    fn CFUserNotificationDisplayNotice(
        wait: f64,
        how: usize,
        icon: Id,
        sound: Id,
        words: Id,
        head: Id,
        text: Id,
        button: Id,
    ) -> i32;
}
extern "C" {
    static _dispatch_main_q: c_void;
    fn dispatch_async_f(q: *const c_void, d: Id, f: extern "C" fn(Id));
    static _NSConcreteStackBlock: c_void;
    fn clock() -> usize;
    fn pthread_set_qos_class_self_np(class: u32, less: i32) -> i32;
    fn kqueue() -> i32;
    fn kevent(
        q: i32,
        put: *const Alarm,
        puts: i32,
        got: *mut Alarm,
        gots: i32,
        limit: *const c_void,
    ) -> i32;
    fn dlopen(n: *const c_char, how: i32) -> Id;
    fn dlsym(m: Id, n: *const c_char) -> *const c_void;
}

fn class(n: &CStr) -> Id {
    unsafe { objc_getClass(n.as_ptr()) }
}
fn sel(n: &CStr) -> Sel {
    unsafe { sel_registerName(n.as_ptr()) }
}
macro_rules! send {
    ($o:expr, $s:expr $(, $t:ty: $v:expr)* => $r:ty) => {{ let f: unsafe extern "C" fn(Id, Sel $(, $t)*) -> $r = std::mem::transmute(objc_msgSend as *const ()); f($o, sel($s) $(, $v)*) }};
    ($o:expr, $s:expr $(, $t:ty: $v:expr)*) => { send!($o, $s $(, $t: $v)* => ()) };
}
unsafe fn bounds(view: Id) -> Rect {
    #[cfg(target_arch = "x86_64")]
    {
        let f: unsafe extern "C" fn(*mut Rect, Id, Sel) =
            std::mem::transmute(objc_msgSend_stret as *const ());
        let mut r = Rect::default();
        f(&mut r, view, sel(c"bounds"));
        r
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        send!(view, c"bounds" => Rect)
    }
}
unsafe fn new(n: &CStr) -> Id {
    send!(send!(class(n), c"alloc" => Id), c"init" => Id)
}
unsafe fn text(s: &str) -> Id {
    let c = CString::new(s.replace('\0', "")).unwrap();
    send!(class(c"NSString"), c"stringWithUTF8String:", *const c_char: c.as_ptr() => Id)
}
unsafe fn string(s: Id) -> String {
    if s.is_null() {
        return String::new();
    }
    let c = send!(s, c"UTF8String" => *const c_char);
    if c.is_null() {
        String::new()
    } else {
        CStr::from_ptr(c).to_string_lossy().into_owned()
    }
}
unsafe fn kind(from: &CStr, name: &CStr, can: &[(&CStr, *const c_void, &CStr)]) -> Id {
    let c = objc_allocateClassPair(class(from), name.as_ptr(), 0);
    for (s, f, t) in can {
        class_addMethod(c, sel(s), *f, t.as_ptr());
    }
    objc_registerClassPair(c);
    c
}
unsafe fn each(all: Id) -> impl Iterator<Item = Id> {
    (0..if all.is_null() {
        0
    } else {
        CFArrayGetCount(all)
    })
        .map(move |i| CFArrayGetValueAtIndex(all, i))
}
unsafe fn program() -> Id {
    send!(class(c"NSApplication"), c"sharedApplication" => Id)
}
unsafe fn come_forward() {
    send!(program(), c"activateIgnoringOtherApps:", bool: true);
}
unsafe fn number(item: Id) -> u32 {
    send!(item, c"tag" => isize) as u32
}
unsafe fn srgb() -> Id {
    static ONE: OnceLock<usize> = OnceLock::new();
    *ONE.get_or_init(|| CGColorSpaceCreateWithName(kCGColorSpaceSRGB) as usize) as Id
}
struct Owned(Id);
unsafe impl Send for Owned {}
impl Drop for Owned {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { CFRelease(self.0) }
        }
    }
}
struct Pool(Id);
impl Pool {
    fn new() -> Pool {
        Pool(unsafe { objc_autoreleasePoolPush() })
    }
}
impl Drop for Pool {
    fn drop(&mut self) {
        unsafe { objc_autoreleasePoolPop(self.0) }
    }
}
type Job = Box<dyn FnOnce() + Send>;
fn in_main(f: impl FnOnce() + Send + 'static) {
    extern "C" fn now(p: Id) {
        let _pool = Pool::new();
        unsafe { Box::from_raw(p as *mut Job)() }
    }
    unsafe {
        dispatch_async_f(
            addr_of!(_dispatch_main_q),
            Box::into_raw(Box::new(Box::new(f) as Job)) as Id,
            now,
        )
    }
}

pub fn say(s: &str) {
    println!("{s}");
    if wants_notice(std::io::stdout().is_terminal(), std::env::args().len()) {
        let _pool = Pool::new();
        unsafe {
            CFUserNotificationDisplayNotice(
                0.,
                0,
                null_mut(),
                null_mut(),
                null_mut(),
                text(tr("Spider")),
                text(s),
                null_mut(),
            );
        }
    }
}
const REGULAR: isize = 0;
const ACCESSORY: isize = 1;
pub fn run(life: impl FnOnce() + Send + 'static) {
    begin(ACCESSORY, life)
}
fn begin(policy: isize, life: impl FnOnce() + Send + 'static) {
    unsafe {
        let _pool = Pool::new();
        let app = program();
        send!(app, c"setActivationPolicy:", isize: policy => bool);
        send!(app, c"setDelegate:", Id: hand());
        std::thread::spawn(move || {
            let bad = std::panic::catch_unwind(std::panic::AssertUnwindSafe(life)).is_err();
            std::process::exit(bad as i32)
        });
        send!(app, c"run");
    }
}
pub fn alone() -> bool {
    let Some(f) = folder().and_then(|f| std::fs::File::create(f.join("spiders.lock")).ok()) else {
        return true;
    };
    let first = is_first(&f.try_lock());
    std::mem::forget(f);
    first
}
fn is_first(lock: &Result<(), TryLockError>) -> bool {
    !matches!(lock, Err(TryLockError::WouldBlock))
}
pub fn humble() {
    const UTILITY: u32 = 0x11;
    unsafe {
        pthread_set_qos_class_self_np(UTILITY, 0);
    }
}
pub fn folder() -> Option<std::path::PathBuf> {
    let d = std::path::PathBuf::from(std::env::var_os("HOME")?)
        .join("Library/Application Support/desk-spiders");
    std::fs::create_dir_all(&d).ok()?;
    Some(d)
}
pub fn tongue() -> i32 {
    static ONCE: OnceLock<i32> = OnceLock::new();
    *ONCE.get_or_init(|| unsafe {
        let _pool = Pool::new();
        let all = Owned(CFLocaleCopyPreferredLanguages());
        by_tag(&each(all.0).next().map_or(String::new(), |s| string(s)))
    })
}
pub fn cpu() -> f64 {
    unsafe { clock() as f64 / 1e6 }
}
pub fn screen() -> (i32, i32) {
    let r = unsafe { CGDisplayBounds(CGMainDisplayID()) };
    (r.size.w as i32, r.size.h as i32)
}
pub fn mouse() -> (i32, i32) {
    unsafe {
        let e = Owned(CGEventCreate(null_mut()));
        if e.0.is_null() {
            return (0, 0);
        }
        let p = CGEventGetLocation(e.0);
        (p.x as i32, p.y as i32)
    }
}
pub fn pressed() -> (bool, bool) {
    static WAS: Mutex<Option<u32>> = Mutex::new(None);
    unsafe {
        let n = CGEventSourceCounterForEventType(0, 1);
        let was = WAS.lock().unwrap().replace(n);
        (CGEventSourceButtonState(0, 0), pressed_since(was, n))
    }
}
fn pressed_since(was: Option<u32>, now: u32) -> bool {
    was.is_some_and(|w| w != now)
}
pub fn pump() {}
#[repr(C)]
#[derive(Clone, Copy)]
struct Alarm {
    id: usize,
    filter: i16,
    flags: u16,
    how: u32,
    after: isize,
    own: Id,
}
fn rang(count: i32, flags: u16) -> bool {
    const ERROR: u16 = 0x4000;
    count == 1 && flags & ERROR == 0
}
pub fn rest(ms: u32) {
    const TIMER: i16 = -7;
    const ADD_ONCE: u16 = 0x1 | 0x10;
    const MICROSECONDS: u32 = 0x2;
    const ON_TIME: u32 = 0x20;
    thread_local!(static QUEUE: i32 = unsafe { kqueue() });
    let alarm = Alarm {
        id: 1,
        filter: TIMER,
        flags: ADD_ONCE,
        how: MICROSECONDS | ON_TIME,
        after: ms as isize * 1000,
        own: null_mut(),
    };
    let mut got = alarm;
    let count = QUEUE.with(|q| unsafe { kevent(*q, &alarm, 1, &mut got, 1, null()) });
    if !rang(count, got.flags) {
        std::thread::sleep(Duration::from_millis(ms as u64));
    }
}
pub fn card() -> Gl {
    const PROFILE: i32 = 99;
    const CORE_3_2: i32 = 0x3200;
    const ACCELERATED: i32 = 73;
    const MAY_SWITCH_CARDS: i32 = 101;
    unsafe {
        let (mut p, mut n, mut c) = (null_mut(), 0, null_mut());
        let how = [PROFILE, CORE_3_2, ACCELERATED, MAY_SWITCH_CARDS, 0];
        if CGLChoosePixelFormat(how.as_ptr(), &mut p, &mut n) != 0
            || p.is_null()
            || CGLCreateContext(p, null_mut(), &mut c) != 0
        {
            panic!("OpenGL 3.3 is not here");
        }
        CGLSetCurrentContext(c);
        let all = dlopen(
            c"/System/Library/Frameworks/OpenGL.framework/OpenGL".as_ptr(),
            1,
        );
        Gl::load(|n| dlsym(all, n.as_ptr()))
    }
}

struct Win {
    pid: i32,
    layer: i32,
    at: Place,
}
fn covered(all: &[Win], front: i32, me: i32, screen: (i32, i32), bare: bool) -> bool {
    front != me
        && all.iter().filter(|w| w.pid == front).any(|w| {
            let (x, y, a, b) = w.at;
            let wide = x <= 0 && x + a >= screen.0 && y + b >= screen.1;
            wide && if bare {
                w.layer >= 0 && y < screen.1 / 10
            } else {
                w.layer > 0 && y <= 0
            }
        })
}
const FULL_SCREEN: usize = 1 << 10;
const HIDE_MENU_BAR: usize = 1 << 3;
const AUTO_HIDE_MENU_BAR: usize = 1 << 2;
fn hides_menu_bar(options: usize) -> bool {
    options & (FULL_SCREEN | HIDE_MENU_BAR | AUTO_HIDE_MENU_BAR) != 0
}
pub fn busy() -> bool {
    static FRONT: AtomicI32 = AtomicI32::new(0);
    static BARE: AtomicBool = AtomicBool::new(false);
    const LONGEST_WAIT: Duration = Duration::from_millis(250);
    let (told, answer) = channel();
    in_main(move || unsafe {
        let app = send!(send!(class(c"NSWorkspace"), c"sharedWorkspace" => Id), c"frontmostApplication" => Id);
        FRONT.store(
            if app.is_null() {
                0
            } else {
                send!(app, c"processIdentifier" => i32)
            },
            Relaxed,
        );
        let how = send!(program(), c"currentSystemPresentationOptions" => usize);
        BARE.store(hides_menu_bar(how), Relaxed);
        let _ = told.send(());
    });
    let _ = answer.recv_timeout(LONGEST_WAIT);
    covered(
        &windows(),
        FRONT.load(Relaxed),
        std::process::id() as i32,
        screen(),
        BARE.load(Relaxed),
    )
}
fn windows() -> Vec<Win> {
    unsafe {
        let l = Owned(CGWindowListCopyWindowInfo(1 | 16, 0));
        let num = |d: Id, k: Id| {
            let (n, mut v) = (CFDictionaryGetValue(d, k), 0);
            if !n.is_null() {
                CFNumberGetValue(n, 3, &mut v);
            }
            v
        };
        each(l.0)
            .map(|d| {
                let mut r = Rect::default();
                let b = CFDictionaryGetValue(d, kCGWindowBounds);
                if !b.is_null() {
                    CGRectMakeWithDictionaryRepresentation(b, &mut r);
                }
                Win {
                    pid: num(d, kCGWindowOwnerPID),
                    layer: num(d, kCGWindowLayer),
                    at: (
                        r.at.x as i32,
                        r.at.y as i32,
                        r.size.w as i32,
                        r.size.h as i32,
                    ),
                }
            })
            .collect()
    }
}

struct Slate {
    own: Owned,
    size: (i32, i32),
}
unsafe impl Send for Slate {}
unsafe impl Sync for Slate {}
impl Slate {
    fn new(size: (i32, i32)) -> Option<Slate> {
        const BGRA: i32 = 0x42475241;
        let _pool = Pool::new();
        unsafe {
            let how = Owned(new(c"NSMutableDictionary"));
            for (key, v) in [
                (kIOSurfaceWidth, size.0),
                (kIOSurfaceHeight, size.1),
                (kIOSurfaceBytesPerElement, 4),
                (kIOSurfacePixelFormat, BGRA),
            ] {
                let v = send!(class(c"NSNumber"), c"numberWithInt:", i32: v => Id);
                send!(how.0, c"setObject:forKey:", Id: v, Id: key);
            }
            let own = Owned(IOSurfaceCreate(how.0));
            if own.0.is_null() {
                return None;
            }
            let colours = Owned(CGColorSpaceCopyPropertyList(srgb()));
            IOSurfaceSetValue(own.0, kIOSurfaceColorSpace, colours.0);
            Some(Slate { own, size })
        }
    }
    fn on_screen(&self) -> bool {
        unsafe { IOSurfaceIsInUse(self.own.0) != 0 }
    }
    fn draw(&self, px: &[u8], solid: bool) -> bool {
        let (s, (w, h)) = (self.own.0, self.size);
        unsafe {
            if IOSurfaceLock(s, 0, null_mut()) != 0 {
                return false;
            }
            let row = IOSurfaceGetBytesPerRow(s);
            let to = std::slice::from_raw_parts_mut(IOSurfaceGetBaseAddress(s), row * h as usize);
            upright(px, w, solid, to, row);
            IOSurfaceUnlock(s, 0, null_mut());
        }
        true
    }
}
#[derive(Debug, PartialEq)]
enum Turn {
    Again(usize),
    More,
    InsteadOfOldest,
    InsteadOfAll,
}
fn turn(size: (i32, i32), slates: &[((i32, i32), usize, bool)]) -> Turn {
    const MOST: usize = 4;
    if slates.iter().any(|s| s.0 != size) {
        return Turn::InsteadOfAll;
    }
    match slates
        .iter()
        .position(|&(_, owners, on_screen)| owners == 1 && !on_screen)
    {
        Some(i) => Turn::Again(i),
        None if slates.len() < MOST => Turn::More,
        None => Turn::InsteadOfOldest,
    }
}
#[derive(Default)]
struct Slates(Vec<Arc<Slate>>);
impl Slates {
    fn draw(&mut self, px: &[u8], size: (i32, i32), solid: bool) -> Option<Arc<Slate>> {
        let now: Vec<_> = self
            .0
            .iter()
            .map(|s| (s.size, Arc::strong_count(s), s.on_screen()))
            .collect();
        let slate = match turn(size, &now) {
            Turn::Again(i) => self.0[i].clone(),
            anew => {
                let slate = Arc::new(Slate::new(size)?);
                match anew {
                    Turn::InsteadOfAll => self.0.clear(),
                    Turn::InsteadOfOldest => drop(self.0.remove(0)),
                    _ => {}
                }
                self.0.push(slate.clone());
                slate
            }
        };
        slate.draw(px, solid).then_some(slate)
    }
}
struct Frame {
    slate: Arc<Slate>,
    at: (i32, i32),
    whole: (i32, i32),
    solid: bool,
}
static NEXT: Mutex<Option<Frame>> = Mutex::new(None);
static HUNG: Mutex<Option<Arc<Slate>>> = Mutex::new(None);
static SHEET: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
static WINDOW: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
static SHOWN: AtomicBool = AtomicBool::new(false);
fn upright(px: &[u8], w: i32, solid: bool, to: &mut [u8], row: usize) {
    let n = w as usize * 4;
    for (from, to) in px.chunks_exact(n).rev().zip(to.chunks_exact_mut(row)) {
        to[..n].copy_from_slice(from);
        if solid {
            for p in to[..n].chunks_exact_mut(4) {
                p[3] = 255;
            }
        }
    }
}
fn hang(f: Frame) {
    if NEXT.lock().unwrap().replace(f).is_none() {
        in_main(|| {
            let f = NEXT.lock().unwrap().take();
            if let Some(f) = f {
                unsafe { show(f) }
            }
        })
    }
}
unsafe fn image(px: Vec<u8>, w: i32, h: i32) -> Id {
    extern "C" fn free(own: Id, _: *const c_void, _: usize) {
        drop(unsafe { Box::from_raw(own as *mut Vec<u8>) })
    }
    let own = Box::new(px);
    let (d, n) = (own.as_ptr(), own.len());
    let from = Owned(CGDataProviderCreateWithData(
        Box::into_raw(own) as Id,
        d,
        n,
        free,
    ));
    CGImageCreate(
        w as usize,
        h as usize,
        8,
        32,
        w as usize * 4,
        srgb(),
        BLUE_FIRST | STRAIGHT,
        from.0,
        null(),
        false,
        0,
    )
}
unsafe fn show(f: Frame) {
    let sheet = SHEET.load(Relaxed);
    if sheet.is_null() {
        return;
    }
    let win = WINDOW.load(Relaxed);
    let (w, h) = f.slate.size;
    let resize = stretches(f.solid, f.whole, *FIELD.lock().unwrap());
    let t = class(c"CATransaction");
    send!(t, c"begin");
    send!(t, c"setDisableActions:", bool: true);
    send!(sheet, c"setFrame:", Rect: rect(f.at.0 as f64, (f.whole.1 - f.at.1 - h) as f64, w as f64, h as f64));
    send!(sheet, c"setContents:", Id: f.slate.own.0);
    send!(t, c"commit");
    *HUNG.lock().unwrap() = Some(f.slate);
    if resize {
        send!(win, c"setFrame:display:", Rect: rect(0., 0., f.whole.0 as f64, f.whole.1 as f64), bool: true);
        *FIELD.lock().unwrap() = f.whole;
    }
}
const BLUE_FIRST: u32 = 2 << 12;
const PREMULTIPLIED: u32 = 2;
const STRAIGHT: u32 = 4;
/// must the window be made as big as the screen
fn stretches(solid: bool, whole: (i32, i32), was: (i32, i32)) -> bool {
    !solid && whole != was
}
static FIELD: Mutex<(i32, i32)> = Mutex::new((0, 0));
unsafe fn hanger(r: Rect, style: usize, view: Id) -> Id {
    let win = send!(send!(class(c"NSWindow"), c"alloc" => Id), c"initWithContentRect:styleMask:backing:defer:", Rect: r, usize: style, usize: 2, bool: false => Id);
    send!(win, c"setReleasedWhenClosed:", bool: false);
    let (base, sheet) = (new(c"CALayer"), new(c"CALayer"));
    send!(sheet, c"setMagnificationFilter:", Id: text("nearest"));
    send!(base, c"addSublayer:", Id: sheet);
    send!(view, c"setLayer:", Id: base);
    send!(view, c"setWantsLayer:", bool: true);
    send!(win, c"setContentView:", Id: view);
    SHEET.store(sheet, Relaxed);
    WINDOW.store(win, Relaxed);
    win
}
pub struct Pet {
    px: Vec<u8>,
    slates: Slates,
}
impl Pet {
    pub fn new() -> Pet {
        let (w, h) = screen();
        in_main(move || unsafe {
            pane(w, h);
        });
        Pet {
            px: vec![],
            slates: Slates::default(),
        }
    }
    pub fn canvas(&mut self, w: i32, h: i32) {
        self.px = vec![0; (w * h * 4) as usize];
    }
    pub fn px(&mut self) -> &mut [u8] {
        &mut self.px
    }
    pub fn put(&mut self, at: (i32, i32), size: (i32, i32), whole: (i32, i32)) {
        if let Some(slate) = self.slates.draw(&self.px, size, false) {
            hang(Frame {
                slate,
                at,
                whole,
                solid: false,
            });
        }
    }
    pub fn show(&self, yes: bool) {
        in_main(move || unsafe {
            let win = WINDOW.load(Relaxed);
            if yes {
                send!(win, c"orderFrontRegardless");
            } else {
                send!(win, c"orderOut:", Id: null_mut());
            }
            SHOWN.store(send!(win, c"isVisible" => bool), Relaxed);
        });
    }
    pub fn lift(&self) {}
    pub fn visible(&self) -> bool {
        SHOWN.load(Relaxed)
    }
}
const ABOVE_MENU_BAR: isize = 25;
const ON_EVERY_DESKTOP: usize = 1;
const STATIONARY: usize = 1 << 4;
const NOT_IN_CYCLE: usize = 1 << 6;
unsafe fn pane(w: i32, h: i32) {
    let win = hanger(rect(0., 0., w as f64, h as f64), 0, new(c"NSView"));
    send!(win, c"setOpaque:", bool: false);
    send!(win, c"setBackgroundColor:", Id: send!(class(c"NSColor"), c"clearColor" => Id));
    send!(win, c"setHasShadow:", bool: false);
    send!(win, c"setIgnoresMouseEvents:", bool: true);
    send!(win, c"setLevel:", isize: ABOVE_MENU_BAR);
    send!(win, c"setCollectionBehavior:", usize: ON_EVERY_DESKTOP | STATIONARY | NOT_IN_CYCLE);
    send!(win, c"setCanHide:", bool: false);
    send!(win, c"setAnimationBehavior:", isize: 2);
    send!(win, c"setAccessibilityElement:", bool: false);
}

const TEXT: f64 = 30.;
const TICK: f64 = 14.;
unsafe fn hand() -> Id {
    static ONE: OnceLock<usize> = OnceLock::new();
    *ONE.get_or_init(|| {
    extern "C" fn open(_: Id, _: Sel, menu: Id) { unsafe { send!(menu, c"removeAllItems"); fill(menu, tree()); } }
    extern "C" fn pick(_: Id, _: Sel, item: Id) { unsafe { choose(number(item)) } }
    extern "C" fn quit(_: Id, _: Sel, _: Id) -> usize { const TERMINATE_LATER: usize = 2; QUIT.store(1, Relaxed); TERMINATE_LATER }
    extern "C" fn resized(_: Id, _: Sel, note: Id) { unsafe { measure(send!(note, c"object" => Id)) } }
    extern "C" fn closed(_: Id, _: Sel, _: Id) { QUIT.store(1, Relaxed); }
    send!(kind(c"NSObject", c"SpiderHand", &[(c"menuNeedsUpdate:", open as _, c"v@:@"), (c"pick:", pick as _, c"v@:@"), (c"applicationShouldTerminate:", quit as _, c"Q@:@"), (c"windowWillClose:", closed as _, c"v@:@"), (c"windowDidResize:", resized as _, c"v@:@"), (c"windowDidMiniaturize:", resized as _, c"v@:@"), (c"windowDidDeminiaturize:", resized as _, c"v@:@")]), c"new" => Id) as usize }) as Id
}
fn choose(id: u32) {
    menu::choose(id, ask);
    unsafe {
        if must_ask(id, || CGPreflightScreenCaptureAccess()) {
            CGRequestScreenCaptureAccess();
        }
    }
}
fn must_ask(id: u32, allowed: impl FnOnce() -> bool) -> bool {
    looks_at_screen(id) && !allowed()
}
unsafe fn empty_menu() -> Id {
    let m = new(c"NSMenu");
    send!(m, c"setAutoenablesItems:", bool: false);
    m
}
unsafe fn fill(menu: Id, items: Vec<Item>) {
    let put = |s: &str, id: u32, can: bool, tick: bool| {
        let i = Owned(
            send!(send!(class(c"NSMenuItem"), c"alloc" => Id), c"initWithTitle:action:keyEquivalent:", Id: text(s), Sel: if id > 0 { sel(c"pick:") } else { null() }, Id: text("") => Id),
        );
        send!(i.0, c"setTag:", isize: id as isize);
        send!(i.0, c"setTarget:", Id: hand());
        send!(i.0, c"setEnabled:", bool: can);
        send!(i.0, c"setState:", isize: tick as isize);
        send!(menu, c"addItem:", Id: i.0);
        i.0
    };
    for i in items {
        match i {
            Item::Set(id, s) => {
                let i = put(tr(s), id, true, on(id));
                row(i, tr(s));
            }
            Item::Order(id, s, t) => {
                put(tr(s), id, true, t);
            }
            Item::Head(s) => {
                put(tr(s), 0, false, false);
            }
            Item::Said(s) => {
                put(&s, 0, false, false);
            }
            Item::More(s, inner) => {
                let (i, m) = (put(tr(s), 0, true, false), Owned(empty_menu()));
                fill(m.0, inner);
                send!(i, c"setSubmenu:", Id: m.0);
            }
            Item::Line => {
                send!(menu, c"addItem:", Id: send!(class(c"NSMenuItem"), c"separatorItem" => Id))
            }
        }
    }
}
unsafe fn row(item: Id, s: &str) {
    static ROW: OnceLock<usize> = OnceLock::new();
    let c = *ROW.get_or_init(|| {
        extern "C" fn click(me: Id, _: Sel, _: Id) {
            unsafe {
                let i = send!(me, c"enclosingMenuItem" => Id);
                if i.is_null() {
                    return;
                }
                choose(number(i));
                let mut m = send!(i, c"menu" => Id);
                loop {
                    let up = send!(m, c"supermenu" => Id);
                    if up.is_null() {
                        break;
                    }
                    m = up;
                }
                ticks(m);
            }
        }
        extern "C" fn press(me: Id, _: Sel) -> bool {
            click(me, null(), null_mut());
            true
        }
        extern "C" fn paint(me: Id, _: Sel, _: Rect) {
            unsafe { draw(me) }
        }
        kind(
            c"NSView",
            c"SpiderRow",
            &[
                (c"mouseUp:", click as _, c"v@:@"),
                (c"accessibilityPerformPress", press as _, c"B@:"),
                (
                    c"drawRect:",
                    paint as _,
                    c"v@:{CGRect={CGPoint=dd}{CGSize=dd}}",
                ),
            ],
        ) as usize
    }) as Id;
    static TALL: OnceLock<f64> = OnceLock::new();
    let tall = *TALL.get_or_init(|| { let h = |n| { let m = Owned(empty_menu()); for _ in 0..n { send!(m.0, c"addItemWithTitle:action:keyEquivalent:", Id: text("A"), Sel: null(), Id: text("") => Id); } send!(m.0, c"size" => Size).h }; h(2) - h(1) });
    let wide = send!(text(s), c"sizeWithAttributes:", Id: ink(false) => Size).w;
    let v = Owned(
        send!(send!(c, c"alloc" => Id), c"initWithFrame:", Rect: rect(0., 0., (TEXT + wide + 18.).ceil(), tall) => Id),
    );
    send!(v.0, c"setAutoresizingMask:", usize: 2);
    send!(v.0, c"setAccessibilityElement:", bool: true);
    send!(v.0, c"setAccessibilityRole:", Id: text("AXMenuItem"));
    send!(v.0, c"setAccessibilityLabel:", Id: text(s));
    send!(item, c"setView:", Id: v.0);
}
unsafe fn ink(lit: bool) -> Id {
    let font = send!(class(c"NSFont"), c"menuFontOfSize:", f64: 0. => Id);
    let hue = send!(class(c"NSColor"), if lit { c"selectedMenuItemTextColor" } else { c"labelColor" } => Id);
    let d = send!(class(c"NSMutableDictionary"), c"dictionary" => Id);
    send!(d, c"setObject:forKey:", Id: font, Id: NSFontAttributeName);
    send!(d, c"setObject:forKey:", Id: hue, Id: NSForegroundColorAttributeName);
    d
}
unsafe fn draw(me: Id) {
    let i = send!(me, c"enclosingMenuItem" => Id);
    if i.is_null() {
        return;
    }
    let (b, lit) = (bounds(me).size, send!(i, c"isHighlighted" => bool));
    if lit {
        send!(
            send!(class(c"NSColor"), c"selectedContentBackgroundColor" => Id),
            c"set"
        );
        send!(
            send!(class(c"NSBezierPath"), c"bezierPathWithRoundedRect:xRadius:yRadius:", Rect: rect(5., 0., b.w - 10., b.h), f64: 7., f64: 7. => Id),
            c"fill"
        );
    }
    let a = ink(lit);
    let write = |s: Id, x: f64| {
        let h = send!(s, c"sizeWithAttributes:", Id: a => Size).h;
        send!(s, c"drawAtPoint:withAttributes:", Point: Point { x, y: (b.h - h) / 2. }, Id: a);
    };
    write(send!(i, c"title" => Id), TEXT);
    if on(number(i)) {
        write(text("✓"), TICK);
    }
}
unsafe fn ticks(menu: Id) {
    for k in 0..send!(menu, c"numberOfItems" => isize) {
        let i = send!(menu, c"itemAtIndex:", isize: k => Id);
        let id = number(i);
        let inner = send!(i, c"submenu" => Id);
        if !inner.is_null() {
            ticks(inner);
        } else if is_setting(id) {
            send!(i, c"setState:", isize: on(id) as isize);
            send!(send!(i, c"view" => Id), c"setNeedsDisplay:", bool: true);
        }
    }
}
/// yes or no, and no is under the Enter key
unsafe fn question(words: &str, title: &str) -> Id {
    let a = new(c"NSAlert");
    send!(a, c"setMessageText:", Id: text(title));
    send!(a, c"setInformativeText:", Id: text(words));
    for s in [pick("Ні", "No"), pick("Так", "Yes")] {
        send!(a, c"addButtonWithTitle:", Id: text(s) => Id);
    }
    a
}
fn ask() -> bool {
    sure(|words, title| unsafe {
        let a = Owned(question(words, title));
        come_forward();
        send!(a.0, c"runModal" => isize) == 1001
    })
}
pub fn answer() {
    unsafe {
        let _pool = Pool::new();
        program();
        let a = Owned(question("", ""));
        for b in each(send!(a.0, c"buttons" => Id)) {
            println!(
                "{}: Enter {}",
                string(send!(b, c"title" => Id)),
                string(send!(b, c"keyEquivalent" => Id)) == "\r"
            );
        }
    }
}
pub fn rehearse(sub: usize, items: [u32; 2]) {
    unsafe {
        let _pool = Pool::new();
        program();
        let m = empty_menu();
        send!(hand(), c"menuNeedsUpdate:", Id: m);
        say(&state());
        let inner = send!(send!(m, c"itemAtIndex:", usize: sub => Id), c"submenu" => Id);
        for i in items {
            let it = send!(inner, c"itemAtIndex:", usize: i as usize => Id);
            let tick = || send!(it, c"state" => isize);
            let was = tick();
            send!(send!(it, c"view" => Id), c"mouseUp:", Id: null_mut());
            say(&format!(
                "clicked {}, tick {was} -> {}; {}",
                string(send!(it, c"title" => Id)),
                tick(),
                state()
            ));
        }
    }
}
pub struct Tray;
static BUTTON: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
unsafe fn name(button: Id) {
    let s = text(tr("Spider"));
    send!(button, c"setToolTip:", Id: s);
    send!(send!(button, c"image" => Id), c"setAccessibilityDescription:", Id: s);
}
impl Tray {
    pub fn new() -> Tray {
        in_main(move || unsafe {
            let i = CFRetain(
                send!(send!(class(c"NSStatusBar"), c"systemStatusBar" => Id), c"statusItemWithLength:", f64: -2. => Id),
            );
            let b = send!(i, c"button" => Id);
            let p = Owned(image(badge().to_vec(), 32, 32));
            let pic = Owned(
                send!(send!(class(c"NSImage"), c"alloc" => Id), c"initWithCGImage:size:", Id: p.0, Size: Size { w: 18., h: 18. } => Id),
            );
            send!(b, c"setImage:", Id: pic.0);
            name(b);
            BUTTON.store(b, Relaxed);
            let m = Owned(empty_menu());
            send!(m.0, c"setDelegate:", Id: hand());
            send!(i, c"setMenu:", Id: m.0);
        });
        Tray
    }
    /// the words of the icon in the language of now
    pub fn tip(&self) {
        in_main(|| unsafe { name(BUTTON.load(Relaxed)) })
    }
    pub fn gone(self) {}
}

#[repr(C)]
struct Block {
    isa: *const c_void,
    flags: i32,
    zero: i32,
    call: extern "C" fn(*const Block, Id, Id),
    about: &'static About,
    to: *const Sender<Owned>,
}
#[repr(C)]
struct About {
    zero: usize,
    size: usize,
    copy: extern "C" fn(*mut Block, *const Block),
    dispose: extern "C" fn(*const Block),
}
const HAS_COPY_AND_DISPOSE: i32 = 1 << 25;
fn answer_within(limit: Duration, ask: impl FnOnce(Id)) -> Option<Owned> {
    extern "C" fn got(me: *const Block, what: Id, _bad: Id) {
        unsafe {
            let _ = (*(*me).to).send(Owned(if what.is_null() { what } else { CFRetain(what) }));
        }
    }
    extern "C" fn copy(_: *mut Block, from: *const Block) {
        unsafe { Arc::increment_strong_count((*from).to) }
    }
    extern "C" fn dispose(me: *const Block) {
        unsafe { Arc::decrement_strong_count((*me).to) }
    }
    static ABOUT: About = About {
        zero: 0,
        size: std::mem::size_of::<Block>(),
        copy,
        dispose,
    };
    let (to, from) = channel();
    let to = Arc::new(to);
    let block = Block {
        isa: addr_of!(_NSConcreteStackBlock),
        flags: HAS_COPY_AND_DISPOSE,
        zero: 0,
        call: got,
        about: &ABOUT,
        to: Arc::as_ptr(&to),
    };
    ask(addr_of!(block) as Id);
    from.recv_timeout(limit).ok().filter(|o| !o.0.is_null())
}
const PATIENCE: Duration = Duration::from_secs(2);
/// a display and its size
type Of = (u32, (i32, i32));
pub struct Eye {
    filter: Option<(Of, Owned)>,
    leave: Leave,
}
#[derive(Default)]
struct Leave {
    allowed: bool,
    failed: bool,
    asked: Option<Instant>,
}
impl Leave {
    fn asks(&self, now: Instant) -> bool {
        (!self.allowed || self.failed)
            && self.asked.is_none_or(|t| now - t > Duration::from_secs(10))
    }
    fn answered(allowed: bool, now: Instant) -> Leave {
        Leave {
            allowed,
            failed: false,
            asked: Some(now),
        }
    }
    fn looked(&mut self, got: bool) {
        self.failed = !got;
    }
}
fn on_screen(at: Place, screen: (i32, i32)) -> Option<Place> {
    let (x, y) = (at.0.max(0), at.1.max(0));
    let (a, b) = (
        (at.0 + at.2).min(screen.0) - x,
        (at.1 + at.3).min(screen.1) - y,
    );
    if a > 0 && b > 0 {
        Some((x, y, a, b))
    } else {
        None
    }
}
fn spread(seen: &[u8; 256], part: Place, at: Place) -> [u8; 256] {
    let k = |i: i32, from: i32, all: i32, p: i32, n: i32| {
        (((from as f32 + (i as f32 + 0.5) * all as f32 / 16. - p as f32) * 16. / n as f32).floor()
            as i32)
            .clamp(0, 15)
    };
    std::array::from_fn(|i| {
        let (x, y) = (i as i32 % 16, i as i32 / 16);
        seen[(k(y, at.1, at.3, part.1, part.3) * 16 + k(x, at.0, at.2, part.0, part.2)) as usize]
    })
}
fn seen_or_theme(seen: Option<[u8; 256]>, dark: bool) -> [u8; 256] {
    seen.unwrap_or([if dark { 25 } else { 230 }; 256])
}
fn theme() -> String {
    let _pool = Pool::new();
    unsafe {
        let v = Owned(CFPreferencesCopyAppValue(
            text("AppleInterfaceStyle"),
            kCFPreferencesAnyApplication,
        ));
        string(v.0)
    }
}
fn is_dark(theme: &str) -> bool {
    theme == "Dark"
}
impl Eye {
    pub fn new() -> Eye {
        unsafe {
            dlopen(
                c"/System/Library/Frameworks/ScreenCaptureKit.framework/ScreenCaptureKit".as_ptr(),
                1,
            );
        }
        Eye {
            filter: None,
            leave: Leave::default(),
        }
    }
    pub fn look(&mut self, at: Place) -> [u8; 256] {
        let now = Instant::now();
        if self.leave.asks(now) {
            self.leave = Leave::answered(unsafe { CGPreflightScreenCaptureAccess() }, now);
        }
        let seen = match on_screen(at, screen()) {
            Some(part) if self.leave.allowed => {
                let seen = self.see(at, part);
                self.leave.looked(seen.is_some());
                seen
            }
            _ => None,
        };
        seen_or_theme(seen, is_dark(&theme()))
    }
    fn aim(&mut self, now: Of) -> Option<Id> {
        unsafe {
            if let Some((of, f)) = &self.filter {
                if *of == now {
                    return Some(f.0);
                }
            }
            self.filter = None;
            let all = answer_within(
                PATIENCE,
                |b| send!(class(c"SCShareableContent"), c"getShareableContentWithCompletionHandler:", Id: b),
            )?;
            let list = send!(all.0, c"displays" => Id);
            let d = each(list).find(|d| send!(*d, c"displayID" => u32) == now.0)?;
            let f = send!(send!(class(c"SCContentFilter"), c"alloc" => Id), c"initWithDisplay:excludingWindows:", Id: d, Id: send!(class(c"NSArray"), c"array" => Id) => Id);
            self.filter = Some((now, Owned(f)));
            Some(f)
        }
    }
    fn see(&mut self, at: Place, part: Place) -> Option<[u8; 256]> {
        unsafe {
            let _pool = Pool::new();
            let shots = class(c"SCScreenshotManager");
            if shots.is_null() {
                return None;
            }
            let f = self.aim((CGMainDisplayID(), screen()))?;
            let how = Owned(new(c"SCStreamConfiguration"));
            send!(how.0, c"setWidth:", usize: 16);
            send!(how.0, c"setHeight:", usize: 16);
            send!(how.0, c"setPreservesAspectRatio:", bool: false);
            send!(how.0, c"setShowsCursor:", bool: false);
            send!(how.0, c"setSourceRect:", Rect: rect(part.0 as f64, part.1 as f64, part.2 as f64, part.3 as f64));
            let i = answer_within(
                PATIENCE,
                |b| send!(shots, c"captureImageWithFilter:configuration:completionHandler:", Id: f, Id: how.0, Id: b),
            )?;
            let mut dots = [0u8; 1024];
            let c = Owned(CGBitmapContextCreate(
                dots.as_mut_ptr(),
                16,
                16,
                8,
                64,
                srgb(),
                BLUE_FIRST | PREMULTIPLIED,
            ));
            CGContextDrawImage(c.0, rect(0., 0., 16., 16.), i.0);
            drop(c);
            Some(spread(&glow(&dots), part, at))
        }
    }
}

static KEY: AtomicI32 = AtomicI32::new(0);
static HIT: Mutex<Option<(f32, f32)>> = Mutex::new(None);
#[derive(PartialEq, Debug)]
enum Key {
    Quit,
    Letters(i32),
}
fn key(s: &str) -> Option<Key> {
    match s {
        "\u{1b}" | "q" | "Q" => Some(Key::Quit),
        "+" | "=" => Some(Key::Letters(1)),
        "-" => Some(Key::Letters(-1)),
        _ => None,
    }
}
fn field(in_dock: bool, inside: Size) -> (i32, i32) {
    if in_dock {
        (0, 0)
    } else {
        (inside.w as i32, inside.h as i32)
    }
}
unsafe fn measure(win: Id) {
    let inside = bounds(send!(win, c"contentView" => Id)).size;
    let in_dock = send!(win, c"isMiniaturized" => bool);
    *FIELD.lock().unwrap() = field(in_dock, inside);
}
fn click_at(p: Point, height: i32) -> (f32, f32) {
    (p.x.max(0.) as f32, (height as f64 - p.y).max(0.) as f32)
}
unsafe fn glass(w: i32, h: i32) {
    extern "C" fn down(_: Id, _: Sel, e: Id) {
        unsafe {
            let p = send!(e, c"locationInWindow" => Point);
            *HIT.lock().unwrap() = Some(click_at(p, FIELD.lock().unwrap().1));
        }
    }
    extern "C" fn typed(_: Id, _: Sel, e: Id) {
        match key(&unsafe { string(send!(e, c"charactersIgnoringModifiers" => Id)) }) {
            Some(Key::Quit) => QUIT.store(1, Relaxed),
            Some(Key::Letters(n)) => {
                KEY.fetch_add(n, Relaxed);
            }
            None => {}
        }
    }
    extern "C" fn yes(_: Id, _: Sel) -> bool {
        true
    }
    let view = send!(kind(c"NSView", c"SpiderGlass", &[(c"mouseDown:", down as _, c"v@:@"), (c"keyDown:", typed as _, c"v@:@"), (c"acceptsFirstResponder", yes as _, c"B@:")]), c"new" => Id);
    let win = hanger(rect(0., 0., w as f64, h as f64), 15, view);
    send!(win, c"setTitle:", Id: text(tr("Spider")));
    send!(win, c"setBackgroundColor:", Id: send!(class(c"NSColor"), c"blackColor" => Id));
    send!(win, c"setDelegate:", Id: hand());
    send!(win, c"center");
    send!(win, c"makeFirstResponder:", Id: view => bool);
    send!(win, c"makeKeyAndOrderFront:", Id: null_mut());
    come_forward();
    measure(win);
}
pub fn window(test: f32) {
    begin(REGULAR, move || {
        let (sw, sh) = screen();
        in_main(move || unsafe { glass(sw * 3 / 4, sh * 3 / 4) });
        let mut room = Room::new(card(), test);
        let (mut px, mut slates) = (vec![], Slates::default());
        while QUIT.load(Relaxed) == 0 {
            let whole = *FIELD.lock().unwrap();
            let click = || HIT.lock().unwrap().take();
            let Some(at) = room.step(whole, KEY.swap(0, Relaxed), click) else {
                continue;
            };
            room.draw((0, 0), None);
            let size = room.s.sheet();
            px.resize((size.0 * size.1 * 4) as usize, 0);
            if room.s.earlier(&mut px).is_some() {
                if let Some(slate) = slates.draw(&px, size, true) {
                    hang(Frame {
                        slate,
                        at,
                        whole,
                        solid: true,
                    });
                }
            }
            if room.done() {
                break;
            }
            let left = 16. - room.last.elapsed().as_secs_f32() * 1000.;
            if left > 0. {
                rest(left as u32);
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    const S: (i32, i32) = (1512, 982);
    fn win(pid: i32, layer: i32, at: Place) -> Win {
        Win { pid, layer, at }
    }
    #[test]
    fn it_hides_only_from_a_whole_screen() {
        for (name, w, front, bare, hides) in [
            ("a full screen", win(7, 0, (0, 0, 1512, 982)), 7, true, true),
            (
                "a full screen below the camera",
                win(7, 0, (0, 33, 1512, 949)),
                7,
                true,
                true,
            ),
            (
                "a game over the menu bar",
                win(7, 25, (0, 0, 1512, 982)),
                7,
                false,
                true,
            ),
            (
                "a big window, the menu bar is there",
                win(7, 0, (0, 33, 1512, 949)),
                7,
                false,
                false,
            ),
            (
                "half of a full screen",
                win(7, 0, (0, 0, 756, 982)),
                7,
                true,
                false,
            ),
            (
                "a full screen on another display",
                win(7, 0, (1512, 0, 1920, 1080)),
                7,
                true,
                false,
            ),
            (
                "not the one in front",
                win(8, 0, (0, 0, 1512, 982)),
                7,
                true,
                false,
            ),
            ("our own", win(1, 25, (0, 0, 1512, 982)), 1, false, false),
            (
                "the wallpaper",
                win(7, -5, (0, 0, 1512, 982)),
                7,
                true,
                false,
            ),
        ] {
            assert_eq!(covered(&[w], front, 1, S, bare), hides, "{name}");
        }
    }
    #[test]
    fn the_upper_row_comes_first() {
        let px: Vec<u8> = (0..16).collect();
        for (solid, row, is) in [
            (
                false,
                8,
                vec![8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7],
            ),
            (
                false,
                10,
                vec![
                    8, 9, 10, 11, 12, 13, 14, 15, 99, 99, 0, 1, 2, 3, 4, 5, 6, 7, 99, 99,
                ],
            ),
            (
                true,
                8,
                vec![8, 9, 10, 255, 12, 13, 14, 255, 0, 1, 2, 255, 4, 5, 6, 255],
            ),
        ] {
            let mut to = vec![99; row * 2];
            upright(&px, 2, solid, &mut to, row);
            assert_eq!(to, is, "{solid} {row}");
        }
    }
    #[test]
    fn a_slate_is_drawn_on_again_only_when_nobody_has_it() {
        const OTHER: (i32, i32) = (8, 8);
        for (slates, is) in [
            (vec![], Turn::More),
            (vec![(S, 1, false)], Turn::Again(0)),
            (vec![(S, 2, false)], Turn::More),
            (vec![(S, 1, true)], Turn::More),
            (
                vec![(S, 2, true), (S, 1, true), (S, 1, false)],
                Turn::Again(2),
            ),
            (vec![(S, 1, true); 3], Turn::More),
            (vec![(S, 1, true); 4], Turn::InsteadOfOldest),
            (vec![(OTHER, 1, false)], Turn::InsteadOfAll),
            (vec![(OTHER, 1, true); 4], Turn::InsteadOfAll),
        ] {
            assert_eq!(turn(S, &slates), is, "{slates:?}");
        }
    }
    #[test]
    fn the_leave_is_asked_only_for_looking() {
        for (id, allowed, asks) in [
            (24, false, true),
            (24, true, false),
            (23, false, false),
            (15, false, false),
        ] {
            assert_eq!(must_ask(id, || allowed), asks, "{id} {allowed}");
        }
    }
    #[test]
    fn a_leave_once_given_is_not_asked_about() {
        let begin = Instant::now();
        assert!(Leave::default().asks(begin));
        for (allowed, looks, secs, asks) in [
            (true, &[][..], 99, false),
            (true, &[true], 99, false),
            (true, &[false], 10, false),
            (true, &[false], 11, true),
            (true, &[false, true], 11, false),
            (false, &[], 10, false),
            (false, &[], 11, true),
        ] {
            let mut leave = Leave::answered(allowed, begin);
            for got in looks {
                leave.looked(*got);
            }
            let now = begin + Duration::from_secs(secs);
            assert_eq!(leave.asks(now), asks, "{allowed} {looks:?} {secs}");
        }
    }
    #[test]
    fn a_window_in_the_dock_has_no_place_for_a_picture() {
        let inside = Size { w: 1134.5, h: 736. };
        assert_eq!(field(false, inside), (1134, 736));
        assert_eq!(field(true, inside), (0, 0));
    }
    #[test]
    fn only_what_is_on_the_screen() {
        for (at, part) in [
            ((100, 100, 500, 500), Some((100, 100, 500, 500))),
            ((-100, -50, 500, 500), Some((0, 0, 400, 450))),
            ((1400, 900, 500, 500), Some((1400, 900, 112, 82))),
            ((1512, 0, 10, 10), None),
            ((-10, 0, 10, 10), None),
        ] {
            assert_eq!(on_screen(at, S), part, "{at:?}");
        }
    }
    #[test]
    fn a_part_is_spread_over_the_place() {
        let seen: [u8; 256] = std::array::from_fn(|i| (i % 16) as u8);
        let at = (0, 0, 160, 160);
        assert_eq!(spread(&seen, at, at), seen);
        let half = spread(&seen, (0, 0, 80, 160), (-80, 0, 160, 160));
        assert_eq!(
            half[..16],
            [0, 0, 0, 0, 0, 0, 0, 0, 1, 3, 5, 7, 9, 11, 13, 15]
        );
    }
    #[test]
    fn without_the_leave_it_goes_by_the_theme() {
        assert_eq!(seen_or_theme(Some([90; 256]), true), [90; 256]);
        assert_eq!(seen_or_theme(None, true), [25; 256]);
        assert_eq!(seen_or_theme(None, false), [230; 256]);
    }
    #[test]
    fn only_a_timer_that_was_set_rings() {
        for (count, flags, is) in [
            (1, 0x11, true),
            (1, 0x4011, false),
            (0, 0x11, false),
            (-1, 0x11, false),
        ] {
            assert_eq!(rang(count, flags), is, "{count} {flags:#x}");
        }
    }
    #[test]
    fn a_rest_is_not_shorter_than_asked() {
        for ms in [1, 20] {
            let begin = Instant::now();
            rest(ms);
            assert!(begin.elapsed() >= Duration::from_millis(ms as u64), "{ms}");
        }
    }
    #[test]
    fn a_press_between_two_looks() {
        for (was, now, yes) in [
            (None, 7, false),
            (Some(7), 7, false),
            (Some(7), 8, true),
            (Some(u32::MAX), 0, true),
        ] {
            assert_eq!(pressed_since(was, now), yes, "{was:?} {now}");
        }
    }
    #[test]
    fn the_dark_theme() {
        for (theme, dark) in [("", false), ("Dark", true), ("Light", false)] {
            assert_eq!(is_dark(theme), dark, "{theme}");
        }
    }
    #[test]
    fn only_a_held_lock_means_a_second_one() {
        assert!(is_first(&Ok(())));
        assert!(!is_first(&Err(TryLockError::WouldBlock)));
        assert!(is_first(&Err(TryLockError::Error(
            std::io::ErrorKind::Unsupported.into()
        ))));
    }
    #[test]
    fn what_hides_the_menu_bar() {
        for (options, hides) in [
            (0, false),
            (1 << 10, true),
            (1 << 3, true),
            (1 << 2, true),
            (1 << 1, false),
        ] {
            assert_eq!(hides_menu_bar(options), hides, "{options}");
        }
    }
    #[test]
    fn what_a_frame_asks_of_the_window() {
        assert!(!stretches(true, S, (0, 0)));
        assert!(stretches(false, S, (0, 0)));
        assert!(!stretches(false, S, S));
    }
    #[test]
    fn a_click_is_counted_from_the_top() {
        for (x, y, at) in [
            (10., 90., (10., 10.)),
            (0., 0., (0., 100.)),
            (-3., 120., (0., 0.)),
        ] {
            assert_eq!(click_at(Point { x, y }, 100), at);
        }
    }
    #[test]
    fn a_late_answer_is_not_taken_for_the_next() {
        unsafe {
            extern "C" {
                fn _Block_copy(b: Id) -> Id;
                fn _Block_release(b: Id);
                fn CFGetRetainCount(o: Id) -> isize;
            }
            let reply = |b: Id, what: Id| {
                let b = b as *const Block;
                ((*b).call)(b, what, null_mut());
            };
            let (old, fresh) = (new(c"NSObject"), new(c"NSObject"));
            let soon = Duration::from_millis(5);
            let mut late = null_mut();
            assert!(answer_within(soon, |b| late = _Block_copy(b)).is_none());
            assert!(answer_within(soon, |_| reply(late, old)).is_none());
            let got = answer_within(soon, |b| {
                let b = _Block_copy(b);
                reply(late, old);
                reply(b, fresh);
                _Block_release(b);
            })
            .unwrap();
            assert_eq!(got.0, fresh);
            _Block_release(late);
            assert_eq!(CFGetRetainCount(old), 1);
            drop(got);
            assert_eq!(CFGetRetainCount(fresh), 1);
        }
    }
    #[test]
    fn keys() {
        for (s, k) in [
            ("\u{1b}", Some(Key::Quit)),
            ("q", Some(Key::Quit)),
            ("+", Some(Key::Letters(1))),
            ("=", Some(Key::Letters(1))),
            ("-", Some(Key::Letters(-1))),
            ("a", None),
            ("", None),
        ] {
            assert_eq!(key(s), k, "{s}");
        }
    }
    #[test]
    #[ignore = "needs the leave to record the screen"]
    fn it_sees_the_screen() {
        let mut e = Eye::new();
        let mut see = |at| e.see(at, on_screen(at, screen()).unwrap());
        let l = see((0, 0, S.0, S.1)).expect("the screen was not seen");
        assert!(l.iter().any(|v| *v != l[0]), "all of one light: {}", l[0]);
        assert!(see((-200, 300, 546, 546)).is_some());
    }
}
