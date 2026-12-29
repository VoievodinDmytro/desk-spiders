// Linux with X11; on Wayland it runs through XWayland. Every window is moved to where the animal is, takes clicks only on its body and lets the rest through.
mod ffi;
pub mod sound;
mod ui;
use crate::{
    desk::{Place, Room},
    gl::Gl,
    keep::*,
    lang::by_tag,
};
use ffi::*;
use std::{
    cell::Cell,
    ffi::{CStr, CString},
    fs::TryLockError,
    path::PathBuf,
    ptr::null_mut,
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        Mutex, OnceLock,
    },
    time::{Duration, Instant},
};
pub use ui::Ink;

pub use crate::soundout::Player;
pub const GUESTS: bool = true;
pub const SOUNDS: bool = true;
pub const SYSTEM: &str = "As in the system";
#[allow(dead_code)] // the long menu of a Mac alone reads it
pub const BY_ITSELF: &str = "By itself: a dark body behind the letters";

extern "C" {
    fn clock() -> std::ffi::c_long;
    fn nice(more: i32) -> i32;
    fn signal(which: i32, f: extern "C" fn(i32)) -> usize;
}

pub fn say(s: &str) {
    println!("{s}");
}
fn config(xdg: Option<PathBuf>, home: Option<PathBuf>) -> Option<PathBuf> {
    // a relative XDG_CONFIG_HOME is to be ignored, says its rule
    let base = xdg
        .filter(|p| p.is_absolute())
        .or_else(|| Some(home?.join(".config")))?;
    Some(base.join("desk-spiders"))
}
pub fn folder() -> Option<PathBuf> {
    let var = |n| std::env::var_os(n).map(PathBuf::from);
    let d = config(var("XDG_CONFIG_HOME"), var("HOME"))?;
    std::fs::create_dir_all(&d).ok()?;
    Some(d)
}
/// the first of these that says anything, as the C library does
fn spoken(all: [Option<String>; 3]) -> String {
    all.into_iter()
        .flatten()
        .find(|s| !s.is_empty())
        .unwrap_or_default()
}
pub fn tongue() -> i32 {
    static ONCE: OnceLock<i32> = OnceLock::new();
    *ONCE.get_or_init(|| {
        let tag = spoken(["LC_ALL", "LC_MESSAGES", "LANG"].map(|n| std::env::var(n).ok()));
        by_tag(tag.split('.').next().unwrap_or(""))
    })
}
/// processor time of the whole program, in seconds
pub fn cpu() -> f64 {
    unsafe { clock() as f64 / 1e6 }
}
/// bytes of its own memory, for the checks
pub fn held() -> f32 {
    let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    s.lines()
        .find_map(|l| l.strip_prefix("RssAnon:"))
        .and_then(|l| l.split_whitespace().next()?.parse::<f32>().ok())
        .map_or(0., |k| k * 1024.)
}
pub fn humble() {
    unsafe {
        nice(5);
    }
}
pub fn rest(ms: u32) {
    std::thread::sleep(Duration::from_millis(ms as u64));
}

fn call_file() -> Option<PathBuf> {
    Some(folder()?.join("call"))
}
/// there is no tray to call it by, so a second start calls the first one: it comes out of hiding with its settings
pub fn alone() -> bool {
    let Some(f) = folder().and_then(|f| std::fs::File::create(f.join("spiders.lock")).ok()) else {
        return true;
    };
    if matches!(f.try_lock(), Err(TryLockError::WouldBlock)) {
        if let Some(c) = call_file() {
            let _ = std::fs::write(c, "");
        }
        say("It is running already: its settings are opened");
        return false;
    }
    std::mem::forget(f);
    if let Some(c) = call_file() {
        let _ = std::fs::remove_file(c);
    }
    true
}
extern "C" fn stop(_: i32) {
    QUIT.store(1, Relaxed);
}
pub fn run(life: impl FnOnce() + Send + 'static) {
    // Ctrl+C and a polite kill: what it remembers is still saved
    unsafe {
        signal(2, stop);
        signal(15, stop);
    }
    life()
}

fn atom(n: &CStr) -> Id {
    let x = x();
    unsafe { (x.l.XInternAtom)(x.d, n.as_ptr(), 0) }
}
/// a property of 32-bit values, which Xlib gives as longs
fn property(w: Id, name: &CStr) -> Vec<u64> {
    let x = x();
    let (mut kind, mut form, mut n, mut left, mut p) = (0, 0, 0, 0, null_mut());
    unsafe {
        let bad = (x.l.XGetWindowProperty)(
            x.d,
            w,
            atom(name),
            0,
            64,
            0,
            0,
            &mut kind,
            &mut form,
            &mut n,
            &mut left,
            &mut p,
        );
        if bad != 0 || p.is_null() {
            return vec![];
        }
        let all = if form == 32 {
            std::slice::from_raw_parts(p as *const std::ffi::c_ulong, n as usize)
                .iter()
                .map(|v| *v as u64)
                .collect()
        } else {
            vec![]
        };
        (x.l.XFree)(p);
        all
    }
}
pub(super) fn name(w: Id, title: &str) {
    let x = x();
    let c = CString::new(title.replace('\0', "")).unwrap();
    unsafe {
        (x.l.XStoreName)(x.d, w, c.as_ptr());
        // the old name is Latin-1 only; this one takes every language
        (x.l.XChangeProperty)(
            x.d,
            w,
            atom(c"_NET_WM_NAME"),
            atom(c"UTF8_STRING"),
            8,
            0,
            title.as_ptr(),
            title.len() as i32,
        );
    }
}
/// the whole of the X screen: all the monitors and the corners between them
fn desktop() -> (i32, i32) {
    let x = x();
    unsafe {
        (
            (x.l.XDisplayWidth)(x.d, x.screen),
            (x.l.XDisplayHeight)(x.d, x.screen),
        )
    }
}
/// the primary monitor, x y w h: Xinerama lists it first
fn monitor() -> (i32, i32, i32, i32) {
    static ASKED: Mutex<Option<(Instant, (i32, i32, i32, i32))>> = Mutex::new(None);
    static XINERAMA: OnceLock<Option<Xinerama>> = OnceLock::new();
    let mut last = ASKED.lock().unwrap();
    if let Some((t, m)) = *last {
        if t.elapsed() < Duration::from_secs(1) {
            return m;
        }
    }
    let x = x();
    let mut m = (0, 0, desktop().0, desktop().1);
    if let Some(xi) = XINERAMA.get_or_init(|| Xinerama::load().ok()) {
        let mut n = 0;
        unsafe {
            let all = (xi.XineramaQueryScreens)(x.d, &mut n);
            if !all.is_null() {
                if n > 0 {
                    let h = *all;
                    m = (h.x as i32, h.y as i32, h.w as i32, h.h as i32);
                }
                (x.l.XFree)(all as P);
            }
        }
    }
    *last = Some((Instant::now(), m));
    m
}
fn origin() -> (i32, i32) {
    let m = monitor();
    (m.0, m.1)
}
/// the animals live on the primary monitor, and all their places are counted from its corner
pub fn screen() -> (i32, i32) {
    let m = monitor();
    (m.2, m.3)
}
/// place of the mouse and the buttons held
fn pointer() -> ((i32, i32), u32) {
    let x = x();
    let (mut r, mut c, mut a, mut b, mut wa, mut wb, mut mask) = (0, 0, 0, 0, 0, 0, 0);
    unsafe {
        (x.l.XQueryPointer)(
            x.d, x.root, &mut r, &mut c, &mut a, &mut b, &mut wa, &mut wb, &mut mask,
        );
    }
    ((a, b), mask)
}
pub fn mouse() -> (i32, i32) {
    let (p, o) = (pointer().0, origin());
    (p.0 - o.0, p.1 - o.1)
}
static PRESS: AtomicBool = AtomicBool::new(false);
/// the number of XInput among the extensions, if its raw presses are to be had
fn raw_presses() -> i32 {
    static ONE: OnceLock<i32> = OnceLock::new();
    *ONE.get_or_init(|| {
        let x = x();
        let (mut op, mut ev, mut err) = (0, 0, 0);
        let Ok(xi) = Xi::load() else { return 0 };
        unsafe {
            if (x.l.XQueryExtension)(x.d, c"XInputExtension".as_ptr(), &mut op, &mut ev, &mut err)
                == 0
            {
                return 0;
            }
            let (mut major, mut minor) = (2, 2);
            if (xi.XIQueryVersion)(x.d, &mut major, &mut minor) != 0 {
                return 0;
            }
            // XI_RawButtonPress is 15; 1 is all the master devices
            let bits = [0u8, 0x80, 0, 0];
            let mask = EventMask {
                deviceid: 1,
                mask_len: 4,
                mask: bits.as_ptr(),
            };
            (xi.XISelectEvents)(x.d, x.root, &mask, 1);
        }
        op
    })
}
thread_local! { static PETS: std::cell::RefCell<Vec<Id>> = Default::default(); }
pub fn pressed() -> (bool, bool) {
    pump();
    let down = pointer().1 & 1 << 8 != 0;
    (down, PRESS.swap(false, Relaxed))
}
fn called() {
    thread_local!(static ASKED: Cell<Option<Instant>> = const { Cell::new(None) });
    let due = ASKED
        .get()
        .is_none_or(|t| t.elapsed() > Duration::from_millis(700));
    if due {
        ASKED.set(Some(Instant::now()));
        if call_file().is_some_and(|f| std::fs::remove_file(f).is_ok()) {
            HIDE.store(0, Relaxed);
            ui::open();
        }
    }
}
pub fn pump() {
    let x = x();
    let xi = raw_presses();
    let mut e = Event::zero();
    while unsafe { (x.l.XPending)(x.d) } > 0 {
        unsafe { (x.l.XNextEvent)(x.d, &mut e) };
        if e.kind() == GENERIC {
            if xi != 0 && e.int(32) == xi && unsafe { (x.l.XGetEventData)(x.d, &mut e) } != 0 {
                let data = e.long(48) as *const u8;
                // XIRawEvent: evtype at 36, the button at 56
                let (kind, button) =
                    unsafe { (*(data.add(36) as *const i32), *(data.add(56) as *const i32)) };
                if kind == 15 && button == 1 {
                    PRESS.store(true, Relaxed);
                }
                unsafe { (x.l.XFreeEventData)(x.d, &mut e) };
            }
            continue;
        }
        if PETS.with(|p| p.borrow().contains(&e.window())) {
            if e.kind() == BUTTON_PRESS && e.button() == 1 {
                PRESS.store(true, Relaxed);
            }
            if e.kind() == BUTTON_PRESS && e.button() == 3 {
                ui::popup(e.root_at());
            }
            continue;
        }
        ui::event(&mut e);
    }
    called();
    ui::tick();
}

/// the context draws into its own framebuffers only, a tiny pbuffer is all it is made current with
pub fn card() -> Gl {
    let x = x();
    let g = Glx::load().unwrap_or_else(|e| panic!("OpenGL: {e}"));
    unsafe {
        let want = [0x8010, 4, 0x8011, 1, 8, 8, 9, 8, 10, 8, 11, 8, 0];
        let mut n = 0;
        let all = (g.glXChooseFBConfig)(x.d, x.screen, want.as_ptr(), &mut n);
        assert!(
            !all.is_null() && n > 0,
            "OpenGL 3.3 is not here: no framebuffer"
        );
        let config = *all;
        (x.l.XFree)(all as P);
        let p = (g.glXGetProcAddressARB)(c"glXCreateContextAttribsARB".as_ptr());
        assert!(!p.is_null(), "OpenGL 3.3 is not here");
        let make: unsafe extern "C" fn(Dpy, P, P, i32, *const i32) -> P = std::mem::transmute(p);
        // version 3.3, core profile
        let how = [0x2091, 3, 0x2092, 3, 0x9126, 1, 0];
        let context = make(x.d, config, null_mut(), 1, how.as_ptr());
        (x.l.XSync)(x.d, 0);
        assert!(!context.is_null(), "OpenGL 3.3 is not here");
        let small = [0x8041, 16, 0x8040, 16, 0];
        let buffer = (g.glXCreatePbuffer)(x.d, config, small.as_ptr());
        assert!(
            (g.glXMakeContextCurrent)(x.d, buffer, buffer, context) != 0,
            "OpenGL 3.3 is not here"
        );
        Gl::load(|n| (g.glXGetProcAddressARB)(n.as_ptr()) as _)
    }
}

/// a compositor is what makes a window see-through
fn composited() -> bool {
    let x = x();
    let n = CString::new(format!("_NET_WM_CM_S{}", x.screen)).unwrap();
    unsafe { (x.l.XGetSelectionOwner)(x.d, atom(&n)) != 0 }
}
/// asked at the start and then as often as the pet looks after its place
static SEEING: AtomicBool = AtomicBool::new(true);
/// without a compositor a point is either there or not: only the rather solid ones, so that the shadows do not turn black; a ghost stays seen
fn solid(clear: i32) -> u8 {
    (170 * clear.clamp(0, 100) / 100) as u8
}
/// the parts of the picture that are there, as rectangles for the shape of the window: blocks of so many points with anything stronger than `least` in them.
/// `upward`: the lower row comes first in px, the rectangles are counted from the upper one
fn shape_of(px: &[u8], (w, h): (i32, i32), block: i32, least: u8, upward: bool) -> Vec<Rect> {
    let mut all: Vec<Rect> = vec![];
    let mut taken = vec![false; (w / block + 1) as usize];
    for top in (0..h).step_by(block as usize) {
        taken.fill(false);
        for y in top..(top + block).min(h) {
            let row = if upward { h - 1 - y } else { y };
            let line = &px[(row * w * 4) as usize..((row + 1) * w * 4) as usize];
            for (x, p) in line.chunks_exact(4).enumerate() {
                if p[3] > least {
                    taken[x / block as usize] = true;
                }
            }
        }
        let tall = block.min(h - top);
        let mut from = None;
        for (i, t) in taken.iter().chain([&false]).enumerate() {
            match (from, *t) {
                (None, true) => from = Some(i as i32),
                (Some(a), false) => {
                    from = None;
                    all.push(Rect {
                        x: (a * block) as i16,
                        y: top as i16,
                        w: ((i as i32 * block).min(w) - a * block) as u16,
                        h: tall as u16,
                    });
                }
                _ => {}
            }
        }
    }
    all
}
const BOUNDING: i32 = 0;
const INPUT: i32 = 2;
fn shape(w: Id, which: i32, all: &[Rect]) {
    let x = x();
    unsafe {
        (x.shape.XShapeCombineRectangles)(
            x.d,
            w,
            which,
            0,
            0,
            all.as_ptr(),
            all.len() as i32,
            0,
            0,
        );
    }
}
/// a check must not get in the way of the one who works: its windows lie under all the others
static UNDER: AtomicBool = AtomicBool::new(false);
pub fn under() {
    UNDER.store(true, Relaxed);
}
/// a window over everything, on every desktop, unknown to the window manager and to its bars
struct Over {
    w: Id,
    gc: P,
    visual: P,
    depth: i32,
    at: (i32, i32),
    size: (i32, i32),
    shown: Cell<bool>,
    cut: Cell<bool>,
    px: Vec<u8>,
    out: Vec<u8>,
    /// the picture as the server keeps it: the background of the window, so what is drawn before it is shown, or covered, is not lost
    map: Id,
    held: (i32, i32),
}
impl Over {
    fn new(title: &str) -> Over {
        let x = x();
        static TOLD: AtomicBool = AtomicBool::new(false);
        let seeing = composited();
        SEEING.store(seeing, Relaxed);
        if !seeing && !TOLD.swap(true, Relaxed) {
            say("No compositor here: the window is cut to the shape of the spider, without half-transparency");
        }
        unsafe {
            let mut v: VisualInfo = std::mem::zeroed();
            // 32 bits, TrueColor: the fourth byte is how solid the point is
            assert!(
                (x.l.XMatchVisualInfo)(x.d, x.screen, 32, 4, &mut v) != 0,
                "this X server has no 32-bit visual"
            );
            let a = Attributes {
                colormap: (x.l.XCreateColormap)(x.d, x.root, v.visual, 0),
                override_redirect: 1,
                event_mask: 1 << 2,
                ..Default::default()
            };
            // background, border, override redirect, events, colormap
            let w = (x.l.XCreateWindow)(
                x.d,
                x.root,
                0,
                0,
                16,
                16,
                0,
                32,
                1,
                v.visual,
                1 << 1 | 1 << 3 | 1 << 9 | 1 << 11 | 1 << 13,
                &a,
            );
            name(w, title);
            shape(w, INPUT, &[]);
            Over {
                w,
                gc: (x.l.XCreateGC)(x.d, w, 0, null_mut()),
                visual: v.visual,
                depth: 32,
                at: (0, 0),
                size: (16, 16),
                shown: Cell::new(false),
                cut: Cell::new(false),
                px: vec![],
                out: vec![],
                map: 0,
                held: (0, 0),
            }
        }
    }
    fn canvas(&mut self, w: i32, h: i32) {
        self.px = vec![0; (w * h * 4) as usize];
    }
    /// the window to its place and the given part of `out` into it; `least`: how solid a point must be to be in the window where there is no compositor
    fn hand(
        &mut self,
        at: (i32, i32),
        size: (i32, i32),
        part: (usize, usize, usize, usize),
        least: u8,
    ) {
        let x = x();
        let o = origin();
        let at = (at.0 + o.0, at.1 + o.1);
        let moved = at != self.at || size != self.size;
        unsafe {
            if moved {
                (x.l.XMoveResizeWindow)(x.d, self.w, at.0, at.1, size.0 as u32, size.1 as u32);
                (self.at, self.size) = (at, size);
            }
            let seeing = SEEING.load(Relaxed);
            if !seeing {
                // no compositor: only what is solid enough belongs to the window at all
                shape(
                    self.w,
                    BOUNDING,
                    &shape_of(&self.out, size, 1, least, false),
                );
                self.cut.set(true);
            } else if self.cut.replace(false) {
                // one has come: the whole window again, however big it grows
                let all = Rect {
                    x: 0,
                    y: 0,
                    w: 32000,
                    h: 32000,
                };
                shape(self.w, BOUNDING, &[all]);
            }
            let image = (x.l.XCreateImage)(
                x.d,
                self.visual,
                self.depth as u32,
                2,
                0,
                self.out.as_ptr(),
                size.0 as u32,
                size.1 as u32,
                32,
                size.0 * 4,
            );
            if image.is_null() {
                return;
            }
            let fresh = self.held != size;
            if fresh {
                if self.map != 0 {
                    (x.l.XFreePixmap)(x.d, self.map);
                }
                self.map = (x.l.XCreatePixmap)(
                    x.d,
                    self.w,
                    size.0 as u32,
                    size.1 as u32,
                    self.depth as u32,
                );
                self.held = size;
            }
            let (l, t, r, b) = if fresh {
                (0, 0, size.0 as usize, size.1 as usize)
            } else {
                part
            };
            (x.l.XPutImage)(
                x.d,
                self.map,
                self.gc,
                image,
                l as i32,
                t as i32,
                l as i32,
                t as i32,
                (r - l) as u32,
                (b - t) as u32,
            );
            // the window is told anew each time: a changed picture is not promised to be seen otherwise
            (x.l.XSetWindowBackgroundPixmap)(x.d, self.w, self.map);
            if moved || fresh {
                (x.l.XClearWindow)(x.d, self.w);
            } else {
                (x.l.XClearArea)(
                    x.d,
                    self.w,
                    l as i32,
                    t as i32,
                    (r - l) as u32,
                    (b - t) as u32,
                    0,
                );
            }
            (x.l.XFree)(image as P);
            (x.l.XFlush)(x.d);
        }
    }
    fn show(&self, yes: bool) {
        let x = x();
        unsafe {
            if yes {
                (x.l.XMapRaised)(x.d, self.w);
                if UNDER.load(Relaxed) {
                    (x.l.XLowerWindow)(x.d, self.w);
                }
            } else {
                (x.l.XUnmapWindow)(x.d, self.w);
            }
            (x.l.XFlush)(x.d);
        }
        self.shown.set(yes);
    }
    fn raise(&self) {
        let x = x();
        unsafe {
            if !UNDER.load(Relaxed) {
                (x.l.XRaiseWindow)(x.d, self.w);
            }
        }
    }
    /// a window of the window manager lies above. Others that keep over everything do not count, or two pets would push each other for ever
    fn sunk(&self) -> bool {
        if UNDER.load(Relaxed) {
            return false;
        }
        let x = x();
        let (mut root, mut up, mut all, mut n) = (0, 0, null_mut(), 0);
        unsafe {
            if (x.l.XQueryTree)(x.d, x.root, &mut root, &mut up, &mut all, &mut n) == 0
                || all.is_null()
            {
                return false;
            }
            let above = std::slice::from_raw_parts(all, n as usize)
                .iter()
                .rev()
                .take_while(|w| **w != self.w)
                .any(|w| {
                    let mut a = [0u64; 20];
                    if (x.l.XGetWindowAttributes)(x.d, *w, &mut a) == 0 {
                        return false;
                    }
                    // XWindowAttributes: map_state at byte 92, override_redirect at 120
                    let p = a.as_ptr() as *const u8;
                    *(p.add(92) as *const i32) == 2 && *(p.add(120) as *const i32) == 0
                });
            (x.l.XFree)(all as P);
            above
        }
    }
}
/// the rows of the part (counted from the upper one) from a picture whose lower row comes first
fn turn_over(px: &[u8], out: &mut [u8], (w, h): (usize, usize), d: (usize, usize, usize, usize)) {
    for y in d.1..d.3 {
        let (to, from) = (y * w, (h - 1 - y) * w);
        out[(to + d.0) * 4..(to + d.2) * 4]
            .copy_from_slice(&px[(from + d.0) * 4..(from + d.2) * 4]);
    }
}

pub struct Pet {
    o: Over,
    body: Vec<Rect>,
}
impl Pet {
    pub fn new() -> Pet {
        let o = Over::new("Spider over the desktop");
        PETS.with(|p| p.borrow_mut().push(o.w));
        Pet { o, body: vec![] }
    }
    pub fn canvas(&mut self, w: i32, h: i32) {
        self.o.canvas(w, h);
    }
    pub fn px(&mut self) -> &mut [u8] {
        &mut self.o.px
    }
    /// the picture to the screen; only the dirty part of it is new
    pub fn put(
        &mut self,
        at: (i32, i32),
        size: (i32, i32),
        _whole: (i32, i32),
        dirty: Option<(usize, usize, usize, usize)>,
    ) -> bool {
        let s = (size.0 as usize, size.1 as usize);
        let fresh = self.o.out.len() != self.o.px.len();
        if fresh {
            self.o.out = vec![0; self.o.px.len()];
        }
        let d = dirty.filter(|_| !fresh).unwrap_or((0, 0, s.0, s.1));
        turn_over(&self.o.px, &mut self.o.out, s, d);
        // the clicks go to the body and pass by it everywhere else; while the settings are open they pass through it too, or it would be in the way of them
        let body = if crate::panel::OPEN.load(Relaxed) {
            vec![]
        } else {
            shape_of(&self.o.out, size, 6, 40, false)
        };
        if body != self.body {
            shape(self.o.w, INPUT, &body);
            self.body = body;
        }
        self.o.hand(at, size, d, solid(CLEAR.load(Relaxed)));
        true
    }
    pub fn show(&self, yes: bool) {
        self.o.show(yes);
    }
    pub fn raise(&self) {
        self.o.raise();
    }
    pub fn lift(&self) {
        // a compositor may come or go while the animal lives
        SEEING.store(composited(), Relaxed);
        if self.o.sunk() {
            self.o.raise();
        }
    }
    pub fn visible(&self) -> bool {
        self.o.shown.get()
    }
}
/// the window of the fly or of the cobweb: its rows go from the top, and every click passes through
pub struct Guest(Over);
impl Guest {
    pub fn new(title: &str) -> Guest {
        Guest(Over::new(title))
    }
    pub fn canvas(&mut self, w: i32, h: i32) {
        self.0.canvas(w, h);
    }
    pub fn px(&mut self) -> &mut [u8] {
        &mut self.0.px
    }
    /// level: how well the whole of it is seen
    pub fn put(
        &mut self,
        at: (i32, i32),
        size: (i32, i32),
        level: u8,
        dirty: Option<(usize, usize, usize, usize)>,
    ) {
        let o = &mut self.0;
        let fresh = o.out.len() != o.px.len();
        o.out.clear();
        o.out
            .extend(o.px.iter().map(|v| (*v as u32 * level as u32 / 255) as u8));
        let whole = (0, 0, size.0 as usize, size.1 as usize);
        // the silk is faint by itself: nearly all of it has to count
        o.hand(at, size, dirty.filter(|_| !fresh).unwrap_or(whole), 20);
    }
    pub fn show(&self, yes: bool) {
        self.0.show(yes);
    }
    pub fn raise(&self) {
        self.0.raise();
    }
    pub fn visible(&self) -> bool {
        self.0.shown.get()
    }
    pub fn sunk(&self) -> bool {
        self.0.sunk()
    }
}

/// does a window at x y w h take the whole of the monitor
fn covering(w: (i32, i32, i32, i32), m: (i32, i32, i32, i32)) -> bool {
    w.0 <= m.0 && w.1 <= m.1 && w.0 + w.2 >= m.0 + m.2 && w.1 + w.3 >= m.1 + m.3
}
/// a game or a video over the whole screen, as on Windows: the window in front says it is full screen, or it has no frame and covers the monitor
pub fn busy() -> bool {
    let x = x();
    let Some(front) = property(x.root, c"_NET_ACTIVE_WINDOW").first().copied() else {
        return false;
    };
    let front = front as Id;
    if front == 0 || PETS.with(|p| p.borrow().contains(&front)) {
        return false;
    }
    let is = |name: &CStr, value: &CStr| property(front, name).contains(&(atom(value) as u64));
    if is(c"_NET_WM_STATE", c"_NET_WM_STATE_FULLSCREEN") {
        return true;
    }
    if is(c"_NET_WM_WINDOW_TYPE", c"_NET_WM_WINDOW_TYPE_DESKTOP")
        || is(c"_NET_WM_STATE", c"_NET_WM_STATE_MAXIMIZED_VERT")
        || property(front, c"_NET_FRAME_EXTENTS")
            .iter()
            .any(|v| *v > 0)
    {
        return false;
    }
    let mut a = [0u64; 20];
    let (mut at_x, mut at_y, mut child) = (0, 0, 0);
    unsafe {
        if (x.l.XGetWindowAttributes)(x.d, front, &mut a) == 0
            || (x.l.XTranslateCoordinates)(
                x.d, front, x.root, 0, 0, &mut at_x, &mut at_y, &mut child,
            ) == 0
        {
            return false;
        }
    }
    // width and height follow x and y
    let size = unsafe { *(a.as_ptr() as *const [i32; 4]) };
    covering((at_x, at_y, size[2], size[3]), monitor())
}
/// where the bottom bar begins, or the height of the screen
pub fn floor(whole: (i32, i32)) -> i32 {
    match property(x().root, c"_NET_WORKAREA")[..] {
        [_, y, _, h, ..] => ((y + h) as i32 - origin().1).min(whole.1),
        _ => whole.1,
    }
}
/// no watching of typing here: the place of the text cursor is not asked for
pub fn caret(_whole: (i32, i32)) -> Option<(f32, f32)> {
    None
}
pub fn over_settings() -> bool {
    ui::busy()
}

/// there is no icon in a tray: the right button on the spider opens the menu
pub struct Tray;
impl Tray {
    pub fn new() -> Tray {
        Tray
    }
    pub fn tip(&self) {}
    pub fn settings(&self) {
        ui::open();
    }
    pub fn gone(self) {
        ui::gone();
    }
}

/// how many rows of the screen are read for one of the 16 rows of the sample
const DEEP: i32 = 2;
/// Looks at the brightness of the screen behind the animal: 16 thin strips of it, nothing is kept. It has a connection of its own, for it lives in a thread of its own.
/// What the server holds is read: with a compositor that is the finished picture, the animal too (desk.rs fills the points it covers from around it)
pub struct Eye {
    d: Dpy,
}
impl Eye {
    pub fn new() -> Eye {
        let x = x();
        Eye {
            d: unsafe { (x.l.XOpenDisplay)(std::ptr::null()) },
        }
    }
    /// the brightness of 16 x 16 places of this part of a drawable; None where it cannot be read
    fn sample(&self, from: Id, at: Place, all: (i32, i32)) -> Option<[u8; 256]> {
        let x = x();
        let mut got = [0u8; 256];
        let left = at.0.clamp(0, all.0 - 1);
        let wide = (at.0 + at.2).clamp(left + 1, all.0) - left;
        for j in 0..16 {
            // a part outside of the screen takes what is at its edge
            let top = (at.1 + (2 * j + 1) * at.3 / 32).clamp(0, all.1 - DEEP);
            unsafe {
                // all planes, ZPixmap
                let image =
                    (x.l.XGetImage)(self.d, from, left, top, wide as u32, DEEP as u32, !0, 2);
                if image.is_null() {
                    return None;
                }
                let i = &*image;
                let ok = i.bits_per_pixel == 32;
                if ok {
                    for k in 0..16 {
                        let a = (at.0 + k * at.2 / 16 - left).clamp(0, wide - 1);
                        let b = (at.0 + (k + 1) * at.2 / 16 - left).clamp(a + 1, wide);
                        let (mut sum, mut n) = (0, 0);
                        for y in 0..DEEP {
                            let line = i.data.add((y * i.bytes_per_line) as usize);
                            for q in a..b {
                                let p = std::slice::from_raw_parts(line.add(q as usize * 4), 3);
                                sum += luma(p);
                                n += 1;
                            }
                        }
                        got[(j * 16 + k) as usize] = (sum / n) as u8;
                    }
                }
                (x.l.XFree)(i.data as P);
                (x.l.XFree)(image as P);
                if !ok {
                    return None;
                }
            }
        }
        Some(got)
    }
    pub fn look(&mut self, at: Place) -> [u8; 256] {
        let x = x();
        // without a connection, or on an odd screen: taken for light, the letters keep a dark body
        if self.d.is_null() {
            return [230; 256];
        }
        let o = origin();
        let at = (at.0 + o.0, at.1 + o.1, at.2.max(16), at.3.max(16));
        let all = desktop();
        match self.sample(x.root, at, all) {
            Some(got) if got.iter().any(|v| *v > 0) => got,
            // all black may mean that the compositor keeps the picture to itself: then the wallpaper is what is known
            black => wallpaper(self.d, x.root)
                .and_then(|(map, size)| self.sample(map, at, size))
                .or(black)
                .unwrap_or([230; 256]),
        }
    }
}
/// blue first
fn luma(p: &[u8]) -> u32 {
    (114 * p[0] as u32 + 587 * p[1] as u32 + 299 * p[2] as u32) / 1000
}
/// the picture the desktop is painted with, if whoever painted it says
fn wallpaper(d: Dpy, root: Id) -> Option<(Id, (i32, i32))> {
    let x = x();
    unsafe {
        let name = (x.l.XInternAtom)(d, c"_XROOTPMAP_ID".as_ptr(), 0);
        let (mut kind, mut form, mut n, mut left, mut p) = (0, 0, 0, 0, null_mut());
        if (x.l.XGetWindowProperty)(
            d, root, name, 0, 1, 0, 0, &mut kind, &mut form, &mut n, &mut left, &mut p,
        ) != 0
            || p.is_null()
        {
            return None;
        }
        let map = if form == 32 && n == 1 {
            *(p as *const Id)
        } else {
            0
        };
        (x.l.XFree)(p);
        let (mut r, mut a, mut b, mut w, mut h, mut edge, mut depth) = (0, 0, 0, 0, 0, 0, 0);
        if map == 0
            || (x.l.XGetGeometry)(
                d, map, &mut r, &mut a, &mut b, &mut w, &mut h, &mut edge, &mut depth,
            ) == 0
            || w < 16
            || h < 16
        {
            return None;
        }
        Some((map, (w as i32, h as i32)))
    }
}
pub fn answer() {
    say("Enter says nothing here: only a press on Yes does");
}

#[derive(PartialEq, Debug)]
enum Key {
    Quit,
    Letters(i32),
}
fn key(sym: u64) -> Option<Key> {
    match sym {
        0xFF1B | 0x71 => Some(Key::Quit),
        0x2B | 0x3D | 0xFFAB => Some(Key::Letters(1)),
        0x2D | 0xFFAD => Some(Key::Letters(-1)),
        _ => None,
    }
}
/// --window: a window with ground and light; the picture is read back and put there
pub fn window(test: f32) {
    let x = x();
    let (sw, sh) = screen();
    let mut size = (sw * 3 / 4, sh * 3 / 4);
    unsafe {
        let a = Attributes {
            background_pixel: 0,
            // keys, button presses, structure
            event_mask: 1 | 1 << 2 | 1 << 17,
            ..Default::default()
        };
        let visual = (x.l.XDefaultVisual)(x.d, x.screen);
        let depth = (x.l.XDefaultDepth)(x.d, x.screen);
        let w = (x.l.XCreateWindow)(
            x.d,
            x.root,
            sw / 8,
            sh / 8,
            size.0 as u32,
            size.1 as u32,
            0,
            depth,
            1,
            visual,
            1 << 1 | 1 << 11,
            &a,
        );
        name(w, crate::lang::tr("Spider"));
        let mut delete = atom(c"WM_DELETE_WINDOW");
        (x.l.XSetWMProtocols)(x.d, w, &mut delete, 1);
        (x.l.XMapRaised)(x.d, w);
        let gc = (x.l.XCreateGC)(x.d, w, 0, null_mut());
        let mut room = Room::new(card(), test);
        let (mut px, mut out) = (vec![], vec![]);
        let mut e = Event::zero();
        while QUIT.load(Relaxed) == 0 {
            let (mut more, mut click) = (0, None);
            while (x.l.XPending)(x.d) > 0 {
                (x.l.XNextEvent)(x.d, &mut e);
                match e.kind() {
                    KEY_PRESS => match key((x.l.XLookupKeysym)(&mut e, 0) as u64) {
                        Some(Key::Quit) => QUIT.store(1, Relaxed),
                        Some(Key::Letters(n)) => more += n,
                        None => {}
                    },
                    BUTTON_PRESS => click = Some((e.at().0 as f32, e.at().1 as f32)),
                    // XConfigureEvent: width and height at 56 and 60
                    CONFIGURE => size = (e.int(56), e.int(60)),
                    CLIENT if e.long(56) == delete => QUIT.store(1, Relaxed),
                    _ => {}
                }
            }
            let Some(at) = room.step(size, more, || click) else {
                continue;
            };
            room.draw((0, 0), None);
            let s = room.s.sheet();
            px.resize((s.0 * s.1 * 4) as usize, 0);
            out.resize(px.len(), 0);
            if room.s.earlier(&mut px).is_some() {
                let s_ = (s.0 as usize, s.1 as usize);
                turn_over(&px, &mut out, s_, (0, 0, s_.0, s_.1));
                let image = (x.l.XCreateImage)(
                    x.d,
                    visual,
                    depth as u32,
                    2,
                    0,
                    out.as_ptr(),
                    s.0 as u32,
                    s.1 as u32,
                    32,
                    s.0 * 4,
                );
                if !image.is_null() {
                    (x.l.XPutImage)(x.d, w, gc, image, 0, 0, at.0, at.1, s.0 as u32, s.1 as u32);
                    (x.l.XFree)(image as P);
                }
                (x.l.XFlush)(x.d);
            }
            if room.done() {
                break;
            }
            let left = 16. - room.last.elapsed().as_secs_f32() * 1000.;
            if left > 0. {
                rest(left as u32);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn where_the_settings_are_kept() {
        let p = |s: &str| Some(PathBuf::from(s));
        for (xdg, home, is) in [
            (p("/c"), p("/h"), p("/c/desk-spiders")),
            (None, p("/h"), p("/h/.config/desk-spiders")),
            (p("c"), p("/h"), p("/h/.config/desk-spiders")),
            (p(""), None, None),
        ] {
            assert_eq!(config(xdg, home), is);
        }
    }
    #[test]
    fn whose_language() {
        let s = |v: &str| Some(v.to_string());
        assert_eq!(spoken([None, s(""), s("uk_UA.UTF-8")]), "uk_UA.UTF-8");
        assert_eq!(spoken([s("C"), None, s("uk_UA")]), "C");
        assert_eq!(spoken([None, None, None]), "");
    }
    #[test]
    fn the_shape_of_a_picture() {
        // 4 x 2 points, the lower row first: one point lower left, two upper right
        let mut px = vec![0u8; 32];
        for i in [0, 6, 7] {
            px[i * 4 + 3] = 255;
        }
        let r = |x, y, w, h| Rect { x, y, w, h };
        assert_eq!(
            shape_of(&px, (4, 2), 1, 40, true),
            [r(2, 0, 2, 1), r(0, 1, 1, 1)]
        );
        assert_eq!(shape_of(&px, (4, 2), 2, 40, true), [r(0, 0, 4, 2)]);
        assert!(shape_of(&px, (4, 2), 1, 255, true).is_empty());
    }
    #[test]
    fn what_takes_the_whole_monitor() {
        let m = (0, 0, 1280, 800);
        for (w, is) in [
            ((0, 0, 1280, 800), true),
            ((-1, -1, 1282, 802), true),
            ((0, 20, 1280, 780), false),
            ((0, 0, 640, 800), false),
            ((1280, 0, 1280, 800), false),
        ] {
            assert_eq!(covering(w, m), is, "{w:?}");
        }
    }
    #[test]
    fn how_light_a_point_is() {
        assert_eq!(luma(&[255, 255, 255]), 255);
        assert_eq!(luma(&[0, 0, 0]), 0);
        assert_eq!(luma(&[0, 255, 0]), 149);
    }
    #[test]
    fn a_ghost_is_still_seen_without_a_compositor() {
        assert_eq!(solid(100), 170);
        assert_eq!(solid(28), 47);
    }
    #[test]
    fn the_upper_row_comes_first() {
        let px: Vec<u8> = (0..16).collect();
        let mut out = vec![99; 16];
        turn_over(&px, &mut out, (2, 2), (0, 0, 1, 2));
        assert_eq!(
            out,
            [8, 9, 10, 11, 99, 99, 99, 99, 0, 1, 2, 3, 99, 99, 99, 99]
        );
    }
    #[test]
    fn keys() {
        for (sym, k) in [
            (0xFF1B, Some(Key::Quit)),
            (0x71, Some(Key::Quit)),
            (0x2B, Some(Key::Letters(1))),
            (0x2D, Some(Key::Letters(-1))),
            (0x61, None),
        ] {
            assert_eq!(key(sym), k, "{sym:#x}");
        }
    }
}
