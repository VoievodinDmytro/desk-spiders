// macOS: a clear window as big as the screen with the animal in it, the icon in the menu bar, the ordinary window.
// AppKit lives in the main thread, the animal in one of its own: it hands its pictures over and never waits. A point of the screen is one pixel of the letters, so on a Retina screen they stay as big as on any other.
use crate::{beast::*, desk::{glow, seed, Place}, gl::Gl, keep::*, lang::{pick, tr}, math::*, menu::{badge, order, sure, tree, Item}, stage::Stage};
use std::{cell::Cell, ffi::{c_char, c_void, CStr, CString}, ptr::{addr_of, null, null_mut}, time::{Duration, Instant}};
use std::sync::{atomic::{AtomicBool, AtomicI32, AtomicPtr, AtomicU32, Ordering::Relaxed}, Condvar, Mutex, OnceLock};
type Id = *mut c_void; type Sel = *const c_void;
#[repr(C)] #[derive(Clone, Copy, Default)] struct Point { x: f64, y: f64 }
#[repr(C)] #[derive(Clone, Copy, Default)] struct Size { w: f64, h: f64 }
#[repr(C)] #[derive(Clone, Copy, Default)] struct Rect { at: Point, size: Size }
fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect { Rect { at: Point { x, y }, size: Size { w, h } } }

#[link(name = "objc")] extern "C" {
    fn objc_getClass(n: *const c_char) -> Id; fn sel_registerName(n: *const c_char) -> Sel; fn objc_msgSend(); #[cfg(target_arch = "x86_64")] fn objc_msgSend_stret();
    fn objc_allocateClassPair(from: Id, n: *const c_char, more: usize) -> Id; fn objc_registerClassPair(c: Id); fn class_addMethod(c: Id, s: Sel, f: *const c_void, kind: *const c_char) -> bool;
    fn objc_autoreleasePoolPush() -> Id; fn objc_autoreleasePoolPop(p: Id);
}
#[link(name = "AppKit", kind = "framework")] extern "C" { static NSFontAttributeName: Id; static NSForegroundColorAttributeName: Id; }
#[link(name = "QuartzCore", kind = "framework")] extern "C" {}
#[link(name = "OpenGL", kind = "framework")] extern "C" { fn CGLChoosePixelFormat(a: *const i32, p: *mut Id, n: *mut i32) -> i32; fn CGLCreateContext(p: Id, share: Id, c: *mut Id) -> i32; fn CGLSetCurrentContext(c: Id) -> i32; }
#[link(name = "CoreGraphics", kind = "framework")] extern "C" {
    static kCGColorSpaceSRGB: Id; static kCGWindowOwnerPID: Id; static kCGWindowLayer: Id; static kCGWindowBounds: Id;
    fn CGMainDisplayID() -> u32; fn CGDisplayBounds(d: u32) -> Rect; fn CGWindowListCopyWindowInfo(how: u32, from: u32) -> Id; fn CGRectMakeWithDictionaryRepresentation(d: Id, r: *mut Rect) -> bool;
    fn CGEventCreate(s: Id) -> Id; fn CGEventGetLocation(e: Id) -> Point; fn CGEventSourceButtonState(s: i32, b: u32) -> bool; fn CGEventSourceCounterForEventType(s: i32, kind: u32) -> u32;
    fn CGPreflightScreenCaptureAccess() -> bool; fn CGRequestScreenCaptureAccess() -> bool;
    fn CGColorSpaceCreateWithName(n: Id) -> Id; fn CGDataProviderCreateWithData(own: Id, d: *const u8, n: usize, free: extern "C" fn(Id, *const c_void, usize)) -> Id;
    fn CGImageCreate(w: usize, h: usize, bits: usize, all: usize, row: usize, space: Id, info: u32, from: Id, decode: *const f64, soft: bool, intent: i32) -> Id;
    fn CGBitmapContextCreate(d: *mut u8, w: usize, h: usize, bits: usize, row: usize, space: Id, info: u32) -> Id; fn CGContextDrawImage(c: Id, r: Rect, i: Id);
}
#[link(name = "CoreFoundation", kind = "framework")] extern "C" {
    static kCFPreferencesAnyApplication: Id; fn CFPreferencesCopyAppValue(k: Id, app: Id) -> Id; fn CFLocaleCopyPreferredLanguages() -> Id;
    fn CFRetain(o: Id) -> Id; fn CFRelease(o: Id); fn CFArrayGetCount(a: Id) -> isize; fn CFArrayGetValueAtIndex(a: Id, i: isize) -> Id; fn CFDictionaryGetValue(d: Id, k: Id) -> Id; fn CFNumberGetValue(n: Id, kind: isize, to: *mut i32) -> bool;
    fn CFUserNotificationDisplayNotice(wait: f64, how: usize, icon: Id, sound: Id, words: Id, head: Id, text: Id, button: Id) -> i32;
}
extern "C" {
    static _dispatch_main_q: c_void; fn dispatch_async_f(q: *const c_void, d: Id, f: extern "C" fn(Id)); static _NSConcreteGlobalBlock: c_void;
    fn clock() -> usize; fn getpid() -> i32; fn pthread_set_qos_class_self_np(class: u32, less: i32) -> i32; fn dlopen(n: *const c_char, how: i32) -> Id;
}

// ---- a word with Objective-C
fn class(n: &CStr) -> Id { unsafe { objc_getClass(n.as_ptr()) } }
fn sel(n: &CStr) -> Sel { unsafe { sel_registerName(n.as_ptr()) } }
/// send!(whom, c"what:", type: value, ... => type of the answer)
macro_rules! send {
    ($o:expr, $s:expr $(, $t:ty: $v:expr)* => $r:ty) => {{ let f: unsafe extern "C" fn(Id, Sel $(, $t)*) -> $r = std::mem::transmute(objc_msgSend as *const ()); f($o, sel($s) $(, $v)*) }};
    ($o:expr, $s:expr $(, $t:ty: $v:expr)*) => { send!($o, $s $(, $t: $v)* => ()) };
}
/// how big a view is; an Intel Mac returns such things in a way of its own
unsafe fn bounds(view: Id) -> Rect {
    #[cfg(target_arch = "x86_64")] { let f: unsafe extern "C" fn(*mut Rect, Id, Sel) = std::mem::transmute(objc_msgSend_stret as *const ()); let mut r = Rect::default(); f(&mut r, view, sel(c"bounds")); r }
    #[cfg(not(target_arch = "x86_64"))] { send!(view, c"bounds" => Rect) }
}
unsafe fn new(n: &CStr) -> Id { send!(send!(class(n), c"alloc" => Id), c"init" => Id) }
unsafe fn text(s: &str) -> Id { let c = CString::new(s.replace('\0', "")).unwrap(); send!(class(c"NSString"), c"stringWithUTF8String:", *const c_char: c.as_ptr() => Id) }
unsafe fn string(s: Id) -> String { if s.is_null() { return String::new(); } let c = send!(s, c"UTF8String" => *const c_char); if c.is_null() { String::new() } else { CStr::from_ptr(c).to_string_lossy().into_owned() } }
/// a class of our own: its parent, its name, what it can do
unsafe fn kind(from: &CStr, name: &CStr, can: &[(&CStr, *const c_void, &CStr)]) -> Id { let c = objc_allocateClassPair(class(from), name.as_ptr(), 0); for (s, f, t) in can { class_addMethod(c, sel(s), *f, t.as_ptr()); } objc_registerClassPair(c); c }
/// what the system lends us inside is given back at the end
struct Pool(Id);
impl Pool { fn new() -> Pool { Pool(unsafe { objc_autoreleasePoolPush() }) } }
impl Drop for Pool { fn drop(&mut self) { unsafe { objc_autoreleasePoolPop(self.0) } } }
type Job = Box<dyn FnOnce() + Send>;
/// later, in the main thread; also while a menu is open
fn in_main(f: impl FnOnce() + Send + 'static) {
    extern "C" fn now(p: Id) { let _pool = Pool::new(); unsafe { Box::from_raw(p as *mut Job)() } }
    unsafe { dispatch_async_f(addr_of!(_dispatch_main_q), Box::into_raw(Box::new(Box::new(f) as Job)) as Id, now) }
}

// ---- the program
/// into the terminal; if there is none, a note on the screen
pub fn say(s: &str) { println!("{s}"); if !std::io::IsTerminal::is_terminal(&std::io::stdout()) && std::env::args().len() <= 2 { let _pool = Pool::new(); unsafe { CFUserNotificationDisplayNotice(0., 0, null_mut(), null_mut(), null_mut(), text(tr("Паук")), text(s), null_mut()); } } }
/// the life goes in a thread of its own; when it is over, so is the program
pub fn run(life: impl FnOnce() + Send + 'static) { begin(1, life) }
/// plain: 0 a program with a window and a place in the Dock, 1 only an icon in the menu bar
fn begin(plain: isize, life: impl FnOnce() + Send + 'static) { unsafe {
    let _pool = Pool::new(); let app = send!(class(c"NSApplication"), c"sharedApplication" => Id); send!(app, c"setActivationPolicy:", isize: plain => bool); send!(app, c"setDelegate:", Id: hand());
    std::thread::spawn(move || { let bad = std::panic::catch_unwind(std::panic::AssertUnwindSafe(life)).is_err(); std::process::exit(bad as i32) }); send!(app, c"run");
} }
/// is it the only one: the first holds the file for as long as it lives
pub fn alone() -> bool { let Some(f) = file().and_then(|f| std::fs::File::create(f.with_file_name("spiders.lock")).ok()) else { return true }; let free = !matches!(f.try_lock(), Err(std::fs::TryLockError::WouldBlock)); std::mem::forget(f); free }
/// work goes before the animals
pub fn humble() { unsafe { pthread_set_qos_class_self_np(0x11, 0); } }
/// a program must not write into itself here, so the settings lie where the settings of programs lie
pub fn file() -> Option<std::path::PathBuf> { let d = std::path::PathBuf::from(std::env::var_os("HOME")?).join("Library/Application Support/desk-spiders"); std::fs::create_dir_all(&d).ok()?; Some(d.join("spiders.txt")) }
/// the first of the languages chosen in the system, like uk-UA
pub fn tongue() -> String { let _pool = Pool::new(); unsafe { let all = CFLocaleCopyPreferredLanguages(); if all.is_null() { return String::new(); } let s = if CFArrayGetCount(all) > 0 { string(CFArrayGetValueAtIndex(all, 0)) } else { String::new() }; CFRelease(all); s } }
pub fn cpu() -> f64 { unsafe { clock() as f64 / 1e6 } }
pub fn screen() -> (i32, i32) { let r = unsafe { CGDisplayBounds(CGMainDisplayID()) }; (r.size.w as i32, r.size.h as i32) }
pub fn mouse() -> (i32, i32) { unsafe { let e = CGEventCreate(null_mut()); if e.is_null() { return (0, 0); } let p = CGEventGetLocation(e); CFRelease(e); (p.x as i32, p.y as i32) } }
/// the left button: is it down, has it been pressed since it was asked last
pub fn pressed() -> (bool, bool) { static WAS: AtomicU32 = AtomicU32::new(u32::MAX); unsafe { let n = CGEventSourceCounterForEventType(0, 1); let was = WAS.swap(n, Relaxed); (CGEventSourceButtonState(0, 0), was != u32::MAX && was != n) } }
pub fn pump() {} // the main thread does it
pub fn rest(ms: u32) { std::thread::sleep(Duration::from_millis(ms as u64)); }
/// the video card without a window
pub fn card() -> Gl { unsafe {
    let (mut p, mut n, mut c) = (null_mut(), 0, null_mut()); let how = [99, 0x3200, 73, 101, 0]; // the core profile, a real card, and it may be the economical one
    if CGLChoosePixelFormat(how.as_ptr(), &mut p, &mut n) != 0 || p.is_null() || CGLCreateContext(p, null_mut(), &mut c) != 0 { panic!("OpenGL 3.3 is not here"); } CGLSetCurrentContext(c); Gl::load() } }

// ---- does a game or a video take the whole screen
struct Win { pid: i32, layer: i32, at: Place }
/// front: the program in front, bare: it has hidden the menu bar. Below the camera of a laptop there is a black strip, so a whole window may begin a little lower
fn covered(all: &[Win], front: i32, me: i32, screen: (i32, i32), bare: bool) -> bool {
    front != me && all.iter().filter(|w| w.pid == front).any(|w| { let (x, y, a, b) = w.at; let wide = x <= 0 && x + a >= screen.0 && y + b >= screen.1; wide && if bare { w.layer >= 0 && y < screen.1 / 10 } else { w.layer > 0 && y <= 0 } })
}
/// the answer of the main thread comes a little later, for the next question
pub fn busy() -> bool {
    static FRONT: AtomicI32 = AtomicI32::new(0); static BARE: AtomicBool = AtomicBool::new(false);
    in_main(|| unsafe { let app = send!(send!(class(c"NSWorkspace"), c"sharedWorkspace" => Id), c"frontmostApplication" => Id); FRONT.store(if app.is_null() { 0 } else { send!(app, c"processIdentifier" => i32) }, Relaxed);
        let how = send!(send!(class(c"NSApplication"), c"sharedApplication" => Id), c"currentSystemPresentationOptions" => usize); BARE.store(how & (1 << 10 | 1 << 3 | 1 << 2) != 0, Relaxed); }); // a full screen, the menu bar hidden, hiding by itself
    covered(&windows(), FRONT.load(Relaxed), unsafe { getpid() }, screen(), BARE.load(Relaxed))
}
fn windows() -> Vec<Win> { unsafe {
    let l = CGWindowListCopyWindowInfo(1 | 16, 0); if l.is_null() { return vec![]; } let num = |d: Id, k: Id| { let (n, mut v) = (CFDictionaryGetValue(d, k), 0); if !n.is_null() { CFNumberGetValue(n, 3, &mut v); } v };
    let all = (0..CFArrayGetCount(l)).map(|i| { let d = CFArrayGetValueAtIndex(l, i); let mut r = Rect::default(); let b = CFDictionaryGetValue(d, kCGWindowBounds); if !b.is_null() { CGRectMakeWithDictionaryRepresentation(b, &mut r); }
        Win { pid: num(d, kCGWindowOwnerPID), layer: num(d, kCGWindowLayer), at: (r.at.x as i32, r.at.y as i32, r.size.w as i32, r.size.h as i32) } }).collect(); CFRelease(l); all } }

// ---- the picture on the screen
/// whole: the place it lies in; solid: nothing shows through it
struct Frame { px: Vec<u8>, at: (i32, i32), size: (i32, i32), whole: (i32, i32), solid: bool }
static NEXT: Mutex<Option<Frame>> = Mutex::new(None); static SHEET: AtomicPtr<c_void> = AtomicPtr::new(null_mut()); static WINDOW: AtomicPtr<c_void> = AtomicPtr::new(null_mut()); static SHOWN: AtomicBool = AtomicBool::new(false);
/// OpenGL gives the rows from the lower one up, a picture here begins from the upper one
fn upright(px: &[u8], w: i32) -> Vec<u8> { let mut v = Vec::with_capacity(px.len()); for r in px.chunks_exact(w as usize * 4).rev() { v.extend_from_slice(r); } v }
/// the last picture is shown; one that nobody has had the time to show is thrown away
fn hang(f: Frame) { if NEXT.lock().unwrap().replace(f).is_none() { in_main(|| { let f = NEXT.lock().unwrap().take(); if let Some(f) = f { unsafe { show(f) } } }) } }
/// info: 2 the light is already multiplied by the alpha, 4 it is not, 6 there is no alpha
unsafe fn image(px: Vec<u8>, w: i32, h: i32, info: u32) -> Id {
    extern "C" fn free(own: Id, _: *const c_void, _: usize) { drop(unsafe { Box::from_raw(own as *mut Vec<u8>) }) }
    static SPACE: OnceLock<usize> = OnceLock::new(); let space = *SPACE.get_or_init(|| CGColorSpaceCreateWithName(kCGColorSpaceSRGB) as usize) as Id;
    let own = Box::new(px); let (d, n) = (own.as_ptr(), own.len()); let from = CGDataProviderCreateWithData(Box::into_raw(own) as Id, d, n, free);
    let i = CGImageCreate(w as usize, h as usize, 8, 32, w as usize * 4, space, 2 << 12 | info, from, null(), false, 0); CFRelease(from); i }
/// the place and the picture change in one step, or the letters would tremble
unsafe fn show(f: Frame) {
    let sheet = SHEET.load(Relaxed); if sheet.is_null() { return; } let (w, h) = f.size; let i = image(f.px, w, h, if f.solid { 6 } else { 2 }); let t = class(c"CATransaction"); send!(t, c"begin"); send!(t, c"setDisableActions:", bool: true);
    send!(sheet, c"setFrame:", Rect: rect(f.at.0 as f64, (f.whole.1 - f.at.1 - h) as f64, w as f64, h as f64)); send!(sheet, c"setContents:", Id: i); send!(t, c"commit"); CFRelease(i);
    let win = WINDOW.load(Relaxed); if f.solid { measure(win); } else if FIELD.swap(f.whole.0 << 16 | f.whole.1, Relaxed) != f.whole.0 << 16 | f.whole.1 { send!(win, c"setFrame:display:", Rect: rect(0., 0., f.whole.0 as f64, f.whole.1 as f64), bool: true); }
}
static FIELD: AtomicI32 = AtomicI32::new(0);
/// a window with one sheet in it, on which the pictures are hung
unsafe fn hanger(r: Rect, style: usize, view: Id) -> Id {
    let win = send!(send!(class(c"NSWindow"), c"alloc" => Id), c"initWithContentRect:styleMask:backing:defer:", Rect: r, usize: style, usize: 2, bool: false => Id); send!(win, c"setReleasedWhenClosed:", bool: false);
    let (base, sheet) = (new(c"CALayer"), new(c"CALayer")); send!(sheet, c"setMagnificationFilter:", Id: text("nearest")); send!(base, c"addSublayer:", Id: sheet); send!(view, c"setLayer:", Id: base); send!(view, c"setWantsLayer:", bool: true); send!(win, c"setContentView:", Id: view);
    SHEET.store(sheet, Relaxed); WINDOW.store(win, Relaxed); win }
/// the window of the animal: over all the others and on every desktop, and the clicks go through it
pub struct Pet { px: Vec<u8> }
impl Pet {
    pub fn new() -> Pet { let (w, h) = screen(); in_main(move || unsafe { pane(w, h); }); Pet { px: vec![] } }
    /// a new place for the picture: from the lower row up, blue first
    pub fn canvas(&mut self, w: i32, h: i32) -> *mut u8 { self.px = vec![0; (w * h * 4) as usize]; self.px.as_mut_ptr() }
    /// the picture of the canvas onto the screen
    pub fn put(&mut self, at: (i32, i32), size: (i32, i32)) { hang(Frame { px: upright(&self.px, size.0), at, size, whole: screen(), solid: false }); }
    pub fn show(&self, yes: bool) { in_main(move || unsafe { let win = WINDOW.load(Relaxed); if yes { send!(win, c"orderFrontRegardless"); } else { send!(win, c"orderOut:", Id: null_mut()); } SHOWN.store(send!(win, c"isVisible" => bool), Relaxed); }); }
    pub fn lift(&self) {} // a window keeps its level here
    pub fn visible(&self) -> bool { SHOWN.load(Relaxed) }
}
unsafe fn pane(w: i32, h: i32) -> Id {
    let win = hanger(rect(0., 0., w as f64, h as f64), 0, new(c"NSView")); send!(win, c"setOpaque:", bool: false); send!(win, c"setBackgroundColor:", Id: send!(class(c"NSColor"), c"clearColor" => Id)); send!(win, c"setHasShadow:", bool: false); send!(win, c"setIgnoresMouseEvents:", bool: true);
    send!(win, c"setLevel:", isize: 25); send!(win, c"setCollectionBehavior:", usize: 1 | 1 << 4 | 1 << 6); send!(win, c"setCanHide:", bool: false); send!(win, c"setAnimationBehavior:", isize: 2); send!(win, c"setAccessibilityElement:", bool: false); win }

// ---- the menu
const FIRST: u32 = 10; const TEXT: f64 = 30.; const TICK: f64 = 14.;
/// the one that AppKit calls: the menu is about to open, an item is chosen, the program is asked to go, the window is closed
unsafe fn hand() -> Id { static ONE: OnceLock<usize> = OnceLock::new(); *ONE.get_or_init(|| {
    extern "C" fn open(_: Id, _: Sel, menu: Id) { unsafe { send!(menu, c"removeAllItems"); fill(menu, tree()); } }
    extern "C" fn pick(_: Id, _: Sel, item: Id) { unsafe { choose(send!(item, c"tag" => isize) as u32) } }
    extern "C" fn quit(_: Id, _: Sel, _: Id) -> usize { QUIT.store(1, Relaxed); 2 } // later: the memory is written first
    extern "C" fn closed(_: Id, _: Sel, _: Id) { QUIT.store(1, Relaxed); }
    send!(kind(c"NSObject", c"SpiderHand", &[(c"menuNeedsUpdate:", open as _, c"v@:@"), (c"pick:", pick as _, c"v@:@"), (c"applicationShouldTerminate:", quit as _, c"Q@:@"), (c"windowWillClose:", closed as _, c"v@:@")]), c"new" => Id) as usize }) as Id }
fn choose(id: u32) { if id < FIRST { order(id as i32, || ask()); return; } act(id); unsafe { if must_ask(id, CGPreflightScreenCaptureAccess()) { CGRequestScreenCaptureAccess(); } } }
/// the system is asked for the leave to see the screen only when you choose that the body looks at it by itself, never at the start
fn must_ask(id: u32, allowed: bool) -> bool { id == 24 && !allowed }
unsafe fn menu() -> Id { let m = new(c"NSMenu"); send!(m, c"setAutoenablesItems:", bool: false); m }
unsafe fn fill(menu: Id, items: Vec<Item>) {
    let put = |s: &str, id: u32, can: bool, tick: bool| { let i = send!(send!(class(c"NSMenuItem"), c"alloc" => Id), c"initWithTitle:action:keyEquivalent:", Id: text(s), Sel: if can && id > 0 { sel(c"pick:") } else { null() }, Id: text("") => Id);
        send!(i, c"setTag:", isize: id as isize); send!(i, c"setTarget:", Id: hand()); send!(i, c"setEnabled:", bool: can); send!(i, c"setState:", isize: tick as isize); send!(menu, c"addItem:", Id: i); CFRelease(i); i };
    for i in items { match i {
        Item::Set(id, s) => { let i = put(tr(s), id, true, on(id)); row(i, tr(s)); } Item::Order(id, s, t) => { put(tr(s), id, true, t); } Item::Head(s) => { put(tr(s), 0, false, false); } Item::Said(s) => { put(&s, 0, false, false); }
        Item::More(s, inner) => { let (i, m) = (put(tr(s), 0, true, false), self::menu()); fill(m, inner); send!(i, c"setSubmenu:", Id: m); CFRelease(m); }
        Item::Line => send!(menu, c"addItem:", Id: send!(class(c"NSMenuItem"), c"separatorItem" => Id)) } } }
/// an ordinary item closes the menu, so a setting is a row that we draw ourselves: a click changes it and its tick, and the menu stays. By the keyboard it comes out through pick:, as an ordinary one
unsafe fn row(item: Id, s: &str) {
    static ROW: OnceLock<usize> = OnceLock::new(); let c = *ROW.get_or_init(|| {
        extern "C" fn click(me: Id, _: Sel, _: Id) { unsafe { let i = send!(me, c"enclosingMenuItem" => Id); if i.is_null() { return; } choose(send!(i, c"tag" => isize) as u32); let mut m = send!(i, c"menu" => Id); loop { let up = send!(m, c"supermenu" => Id); if up.is_null() { break; } m = up; } ticks(m); } }
        extern "C" fn press(me: Id, _: Sel) -> bool { click(me, null(), null_mut()); true }
        extern "C" fn paint(me: Id, _: Sel, _: Rect) { unsafe { draw(me) } }
        kind(c"NSView", c"SpiderRow", &[(c"mouseUp:", click as _, c"v@:@"), (c"accessibilityPerformPress", press as _, c"B@:"), (c"drawRect:", paint as _, c"v@:{CGRect={CGPoint=dd}{CGSize=dd}}")]) as usize }) as Id;
    static TALL: OnceLock<f64> = OnceLock::new(); let tall = *TALL.get_or_init(|| { let h = |n| { let m = menu(); for _ in 0..n { send!(m, c"addItemWithTitle:action:keyEquivalent:", Id: text("A"), Sel: null(), Id: text("") => Id); } let h = send!(m, c"size" => Size).h; CFRelease(m); h }; h(2) - h(1) }); // as tall as an ordinary one in this system
    let wide = send!(text(s), c"sizeWithAttributes:", Id: ink(false) => Size).w; let v = send!(send!(c, c"alloc" => Id), c"initWithFrame:", Rect: rect(0., 0., (TEXT + wide + 18.).ceil(), tall) => Id); send!(v, c"setAutoresizingMask:", usize: 2);
    send!(v, c"setAccessibilityElement:", bool: true); send!(v, c"setAccessibilityRole:", Id: text("AXMenuItem")); send!(v, c"setAccessibilityLabel:", Id: text(s)); send!(item, c"setView:", Id: v); CFRelease(v); }
/// the letters of a menu
unsafe fn ink(lit: bool) -> Id { let font = send!(class(c"NSFont"), c"menuFontOfSize:", f64: 0. => Id); let hue = send!(class(c"NSColor"), if lit { c"selectedMenuItemTextColor" } else { c"labelColor" } => Id);
    let d = send!(class(c"NSMutableDictionary"), c"dictionary" => Id); send!(d, c"setObject:forKey:", Id: font, Id: NSFontAttributeName); send!(d, c"setObject:forKey:", Id: hue, Id: NSForegroundColorAttributeName); d }
unsafe fn draw(me: Id) {
    let i = send!(me, c"enclosingMenuItem" => Id); if i.is_null() { return; } let (b, lit) = (bounds(me).size, send!(i, c"isHighlighted" => bool));
    if lit { send!(send!(class(c"NSColor"), c"selectedContentBackgroundColor" => Id), c"set"); send!(send!(class(c"NSBezierPath"), c"bezierPathWithRoundedRect:xRadius:yRadius:", Rect: rect(5., 0., b.w - 10., b.h), f64: 7., f64: 7. => Id), c"fill"); }
    let a = ink(lit); let write = |s: Id, x: f64| { let h = send!(s, c"sizeWithAttributes:", Id: a => Size).h; send!(s, c"drawAtPoint:withAttributes:", Point: Point { x, y: (b.h - h) / 2. }, Id: a); };
    write(send!(i, c"title" => Id), TEXT); if on(send!(i, c"tag" => isize) as u32) { write(text("✓"), TICK); } }
/// every tick anew, in the open menus too
unsafe fn ticks(menu: Id) { for k in 0..send!(menu, c"numberOfItems" => isize) { let i = send!(menu, c"itemAtIndex:", isize: k => Id); let id = send!(i, c"tag" => isize) as u32; let inner = send!(i, c"submenu" => Id); if !inner.is_null() { ticks(inner); } else if id >= FIRST { send!(i, c"setState:", isize: on(id) as isize); send!(send!(i, c"view" => Id), c"setNeedsDisplay:", bool: true); } } }
/// yes or no, and no is under the Enter key
unsafe fn question(words: &str, title: &str) -> Id { let a = new(c"NSAlert"); send!(a, c"setMessageText:", Id: text(title)); send!(a, c"setInformativeText:", Id: text(words)); for s in [pick("Нет", "Ні", "No"), pick("Да", "Так", "Yes")] { send!(a, c"addButtonWithTitle:", Id: text(s) => Id); } a }
fn ask() -> bool { sure(|words, title| unsafe { let a = question(words, title); send!(send!(class(c"NSApplication"), c"sharedApplication" => Id), c"activateIgnoringOtherApps:", bool: true); let yes = send!(a, c"runModal" => isize) == 1001; CFRelease(a); yes }) }
/// the question is made but not shown: which button is under the Enter key
pub fn answer() { unsafe { let _pool = Pool::new(); send!(class(c"NSApplication"), c"sharedApplication" => Id); let all = send!(question("", ""), c"buttons" => Id); for k in 0..CFArrayGetCount(all) { let b = CFArrayGetValueAtIndex(all, k); println!("{}: Enter {}", string(send!(b, c"title" => Id)), string(send!(b, c"keyEquivalent" => Id)) == "\r"); } } }
/// with no mouse and nothing on the screen: a click on a row must change the setting and the tick
pub fn rehearse(sub: usize, items: [u32; 2], watched: fn() -> String) { unsafe {
    let _pool = Pool::new(); send!(class(c"NSApplication"), c"sharedApplication" => Id); let m = menu(); send!(hand(), c"menuNeedsUpdate:", Id: m); say(&watched()); let inner = send!(send!(m, c"itemAtIndex:", usize: sub => Id), c"submenu" => Id);
    for i in items { let it = send!(inner, c"itemAtIndex:", usize: i as usize => Id); let tick = || send!(it, c"state" => isize); let was = tick(); send!(send!(it, c"view" => Id), c"mouseUp:", Id: null_mut()); say(&format!("clicked {}, tick {was} -> {}; {}", string(send!(it, c"title" => Id)), tick(), watched())); } } }
/// the icon in the menu bar
pub struct Tray;
impl Tray {
    pub fn new(name: &'static str) -> Tray { in_main(move || unsafe {
        let i = CFRetain(send!(send!(class(c"NSStatusBar"), c"systemStatusBar" => Id), c"statusItemWithLength:", f64: -2. => Id)); let b = send!(i, c"button" => Id); let p = image(badge().to_vec(), 32, 32, 4);
        let pic = send!(send!(class(c"NSImage"), c"alloc" => Id), c"initWithCGImage:size:", Id: p, Size: Size { w: 18., h: 18. } => Id); send!(pic, c"setAccessibilityDescription:", Id: text(tr(name))); send!(b, c"setImage:", Id: pic); send!(b, c"setToolTip:", Id: text(tr(name))); CFRelease(pic); CFRelease(p);
        let m = menu(); send!(m, c"setDelegate:", Id: hand()); send!(i, c"setMenu:", Id: m); CFRelease(m); }); Tray }
    pub fn gone(self) {} // it goes with the program
}

// ---- how light it is behind the animal
/// looks at a place of the screen: 16 x 16 points of brightness, from the upper row down. Without the leave to see the screen it goes by the theme of the system
pub struct Eye { block: *const Block, filter: Cell<Id>, of: Cell<(u32, i32, i32)> }
#[repr(C)] struct Block { isa: *const c_void, flags: i32, zero: i32, call: extern "C" fn(Id, Id, Id), about: *const [usize; 2] }
static ANSWER: Mutex<Option<usize>> = Mutex::new(None); static BELL: Condvar = Condvar::new();
/// the part of the place that is on the screen
fn on_screen(at: Place, screen: (i32, i32)) -> Option<Place> { let (x, y) = (at.0.max(0), at.1.max(0)); let (a, b) = ((at.0 + at.2).min(screen.0) - x, (at.1 + at.3).min(screen.1) - y); if a > 0 && b > 0 { Some((x, y, a, b)) } else { None } }
/// 16 x 16 points of a part laid out over the whole place; past the edge of the screen it is as light as at the edge
fn spread(seen: &[u8; 256], part: Place, at: Place) -> [u8; 256] { let k = |i: i32, from: i32, all: i32, p: i32, n: i32| (((from as f32 + (i as f32 + 0.5) * all as f32 / 16. - p as f32) * 16. / n as f32).floor() as i32).clamp(0, 15); std::array::from_fn(|i| { let (x, y) = (i as i32 % 16, i as i32 / 16); seen[(k(y, at.1, at.3, part.1, part.3) * 16 + k(x, at.0, at.2, part.0, part.2)) as usize] }) }
fn by_theme(dark: bool) -> u8 { if dark { 25 } else { 230 } }
fn dark() -> bool { let _pool = Pool::new(); unsafe { let v = CFPreferencesCopyAppValue(text("AppleInterfaceStyle"), kCFPreferencesAnyApplication); if v.is_null() { return false; } let d = string(v) == "Dark"; CFRelease(v); d } }
impl Eye {
    pub fn new() -> Eye {
        extern "C" fn got(_: Id, what: Id, _bad: Id) { let mut a = ANSWER.lock().unwrap(); *a = Some(if what.is_null() { 0 } else { unsafe { CFRetain(what) as usize } }); BELL.notify_all(); }
        unsafe { dlopen(c"/System/Library/Frameworks/ScreenCaptureKit.framework/ScreenCaptureKit".as_ptr(), 1); } // there is none in the old systems, and the program must start there too
        let about = Box::leak(Box::new([0, std::mem::size_of::<Block>()])); Eye { block: Box::leak(Box::new(Block { isa: addr_of!(_NSConcreteGlobalBlock), flags: 1 << 28, zero: 0, call: got, about })), filter: Cell::new(null_mut()), of: Cell::new((0, 0, 0)) } }
    pub fn look(&self, at: Place) -> Option<[u8; 256]> { let seen = if unsafe { CGPreflightScreenCaptureAccess() } { self.see(at) } else { None }; Some(seen.unwrap_or_else(|| [by_theme(dark()); 256])) }
    /// asks and waits for the answer, which comes in another thread
    fn wait(&self, ask: impl FnOnce(Id)) -> Option<Id> { if let Some(late) = ANSWER.lock().unwrap().take() { if late != 0 { unsafe { CFRelease(late as Id) } } } ask(self.block as Id); let a = ANSWER.lock().unwrap(); let (mut a, _) = BELL.wait_timeout_while(a, Duration::from_secs(2), |a| a.is_none()).unwrap(); a.take().filter(|p| *p != 0).map(|p| p as Id) }
    fn see(&self, at: Place) -> Option<[u8; 256]> { unsafe {
        let _pool = Pool::new(); let shots = class(c"SCScreenshotManager"); if shots.is_null() { return None; } let whole = screen(); let part = on_screen(at, whole)?; let id = CGMainDisplayID();
        if self.of.get() != (id, whole.0, whole.1) || self.filter.get().is_null() { // the screen is found once, till it changes
            let all = self.wait(|b| send!(class(c"SCShareableContent"), c"getShareableContentWithCompletionHandler:", Id: b))?; let list = send!(all, c"displays" => Id); let d = (0..CFArrayGetCount(list)).map(|i| CFArrayGetValueAtIndex(list, i)).find(|d| send!(*d, c"displayID" => u32) == id);
            if !self.filter.get().is_null() { CFRelease(self.filter.replace(null_mut())); } if let Some(d) = d { self.filter.set(send!(send!(class(c"SCContentFilter"), c"alloc" => Id), c"initWithDisplay:excludingWindows:", Id: d, Id: send!(class(c"NSArray"), c"array" => Id) => Id)); self.of.set((id, whole.0, whole.1)); } CFRelease(all); d?; }
        let how = new(c"SCStreamConfiguration"); send!(how, c"setWidth:", usize: 16); send!(how, c"setHeight:", usize: 16); send!(how, c"setPreservesAspectRatio:", bool: false); send!(how, c"setShowsCursor:", bool: false); send!(how, c"setSourceRect:", Rect: rect(part.0 as f64, part.1 as f64, part.2 as f64, part.3 as f64));
        let i = self.wait(|b| send!(shots, c"captureImageWithFilter:configuration:completionHandler:", Id: self.filter.get(), Id: how, Id: b)); CFRelease(how); let i = i?;
        let mut dots = [0u8; 1024]; let space = CGColorSpaceCreateWithName(kCGColorSpaceSRGB); let c = CGBitmapContextCreate(dots.as_mut_ptr(), 16, 16, 8, 64, space, 2 << 12 | 2); CGContextDrawImage(c, rect(0., 0., 16., 16.), i); for o in [c, space, i] { CFRelease(o); }
        Some(spread(&glow(&dots), part, at)) } }
}

// ---- the ordinary window
static KEY: AtomicI32 = AtomicI32::new(0); static HIT: AtomicI32 = AtomicI32::new(-1);
#[derive(PartialEq, Debug)] enum Key { Quit, More, Less }
fn key(s: &str) -> Option<Key> { match s { "\u{1b}" | "q" | "Q" => Some(Key::Quit), "+" | "=" => Some(Key::More), "-" => Some(Key::Less), _ => None } }
unsafe fn measure(win: Id) { let b = bounds(send!(win, c"contentView" => Id)).size; FIELD.store((b.w as i32) << 16 | b.h as i32, Relaxed); }
unsafe fn glass(w: i32, h: i32) {
    extern "C" fn down(_: Id, _: Sel, e: Id) { unsafe { let p = send!(e, c"locationInWindow" => Point); let h = FIELD.load(Relaxed) & 0xFFFF; HIT.store((h - p.y as i32).max(0) << 16 | (p.x as i32).max(0), Relaxed); } }
    extern "C" fn typed(_: Id, _: Sel, e: Id) { match key(&unsafe { string(send!(e, c"charactersIgnoringModifiers" => Id)) }) { Some(Key::Quit) => QUIT.store(1, Relaxed), Some(Key::More) => { KEY.fetch_add(1, Relaxed); } Some(Key::Less) => { KEY.fetch_sub(1, Relaxed); } None => {} } }
    extern "C" fn yes(_: Id, _: Sel) -> bool { true }
    let view = send!(kind(c"NSView", c"SpiderGlass", &[(c"mouseDown:", down as _, c"v@:@"), (c"keyDown:", typed as _, c"v@:@"), (c"acceptsFirstResponder", yes as _, c"B@:")]), c"new" => Id);
    let win = hanger(rect(0., 0., w as f64, h as f64), 15, view); send!(win, c"setTitle:", Id: text(tr("Паук"))); send!(win, c"setBackgroundColor:", Id: send!(class(c"NSColor"), c"blackColor" => Id)); send!(win, c"setDelegate:", Id: hand()); send!(win, c"center");
    send!(win, c"makeFirstResponder:", Id: view => bool); send!(win, c"makeKeyAndOrderFront:", Id: null_mut()); send!(send!(class(c"NSApplication"), c"sharedApplication" => Id), c"activateIgnoringOtherApps:", bool: true); measure(win);
}
/// Esc or Q closes it, + and - change the letters
pub fn window(test: f32) { begin(0, move || {
    let (sw, sh) = screen(); in_main(move || unsafe { glass(sw * 3 / 4, sh * 3 / 4) }); let mut b = Beast::new(tarantula(), V(0., 0., 0.), -1.1, seed()); let mut s = Stage::new(card(), &b, 1); let (mut size, mut cw, mut px) = ((0, 0, 0), 5, vec![]);
    let begin = Instant::now(); let (mut last, mut frames, mut spent, mut from) = (begin, 0, 0., 0f32);
    while QUIT.load(Relaxed) == 0 {
        cw = (cw + KEY.swap(0, Relaxed)).clamp(4, 8); let f = FIELD.load(Relaxed); let (w, h) = (f >> 16, f & 0xFFFF); if w < 64 || h < 64 { rest(100); last = Instant::now(); continue; }
        if (w, h, cw) != size { size = (w, h, cw); s.size(w, h, cw, 0.); px = vec![0; (s.cols * cw * s.rows * cw * 2 * 4) as usize]; } let (a, t) = (s.cols * cw, s.rows * cw * 2);
        let hit = HIT.swap(-1, Relaxed); let click = if hit >= 0 { Some(((hit & 0xFFFF) as f32, (hit >> 16) as f32)) } else { None }; let dt = last.elapsed().as_secs_f32().min(0.05); last = Instant::now();
        s.step(&mut b, dt, click); s.draw(&b, 1, (0, 0), None); s.pixels(px.as_mut_ptr()); hang(Frame { px: upright(&px, a), at: ((w - a) / 2, (h - t) / 2), size: (a, t), whole: (w, h), solid: true });
        let now = begin.elapsed().as_secs_f32(); frames += 1; if test > 0. { if now < 1.5 { frames = 0; spent = cpu(); from = now; } else if now > test { say(&format!("window {w}x{h}: {:.0} fps, {:.1}% of a core", frames as f32 / (now - from), (cpu() - spent) / (now - from) as f64 * 100.)); break; } }
        let left = 16. - last.elapsed().as_secs_f32() * 1000.; if left > 0. { rest(left as u32); }
    } }) }

#[cfg(test)] mod tests { use super::*;
    const S: (i32, i32) = (1512, 982);
    fn win(pid: i32, layer: i32, at: Place) -> Win { Win { pid, layer, at } }
    #[test] fn it_hides_only_from_a_whole_screen() {
        for (name, w, front, bare, hides) in [
            ("a full screen", win(7, 0, (0, 0, 1512, 982)), 7, true, true), ("a full screen below the camera", win(7, 0, (0, 33, 1512, 949)), 7, true, true), ("a game over the menu bar", win(7, 25, (0, 0, 1512, 982)), 7, false, true),
            ("a big window, the menu bar is there", win(7, 0, (0, 33, 1512, 949)), 7, false, false), ("half of a full screen", win(7, 0, (0, 0, 756, 982)), 7, true, false), ("a full screen on another display", win(7, 0, (1512, 0, 1920, 1080)), 7, true, false),
            ("not the one in front", win(8, 0, (0, 0, 1512, 982)), 7, true, false), ("our own", win(1, 25, (0, 0, 1512, 982)), 1, false, false), ("the wallpaper", win(7, -5, (0, 0, 1512, 982)), 7, true, false)] { assert_eq!(covered(&[w], front, 1, S, bare), hides, "{name}"); } }
    #[test] fn the_upper_row_comes_first() { let px: Vec<u8> = (0..24).collect(); assert_eq!(upright(&px, 2), [16, 17, 18, 19, 20, 21, 22, 23, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7]); }
    #[test] fn the_leave_is_asked_only_for_looking() { for (id, allowed, asks) in [(24, false, true), (24, true, false), (23, false, false), (15, false, false)] { assert_eq!(must_ask(id, allowed), asks, "{id} {allowed}"); } }
    #[test] fn only_what_is_on_the_screen() { for (at, part) in [((100, 100, 500, 500), Some((100, 100, 500, 500))), ((-100, -50, 500, 500), Some((0, 0, 400, 450))), ((1400, 900, 500, 500), Some((1400, 900, 112, 82))), ((1512, 0, 10, 10), None), ((-10, 0, 10, 10), None)] { assert_eq!(on_screen(at, S), part, "{at:?}"); } }
    #[test] fn a_part_is_spread_over_the_place() { let seen: [u8; 256] = std::array::from_fn(|i| (i % 16) as u8); let at = (0, 0, 160, 160); assert_eq!(spread(&seen, at, at), seen);
        let half = spread(&seen, (0, 0, 80, 160), (-80, 0, 160, 160)); assert_eq!(half[..16], [0, 0, 0, 0, 0, 0, 0, 0, 1, 3, 5, 7, 9, 11, 13, 15]); }
    #[test] fn without_the_leave_it_goes_by_the_theme() { assert!(by_theme(false) > 200 && by_theme(true) < 40); }
    #[test] fn keys() { for (s, k) in [("\u{1b}", Some(Key::Quit)), ("q", Some(Key::Quit)), ("+", Some(Key::More)), ("=", Some(Key::More)), ("-", Some(Key::Less)), ("a", None), ("", None)] { assert_eq!(key(s), k, "{s}"); } }
    /// cargo test -- --ignored: needs the leave to record the screen
    #[test] #[ignore] fn it_sees_the_screen() { let e = Eye::new(); let l = e.see((0, 0, S.0, S.1)).expect("the screen was not seen"); assert!(l.iter().any(|v| *v != l[0]), "all of one light: {}", l[0]); assert!(e.see((-200, 300, 546, 546)).is_some()); }
}
