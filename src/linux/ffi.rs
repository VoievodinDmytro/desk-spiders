// Xlib and friends, taken at run time: the program links with libc alone and says which library is missing.
#![allow(non_snake_case, clippy::too_many_arguments)]
use std::{
    ffi::{c_char, c_int, c_long, c_uint, c_ulong, c_void, CStr},
    sync::OnceLock,
};
pub type Dpy = *mut c_void;
pub type Id = c_ulong;
pub type P = *mut c_void;

#[link(name = "dl")]
extern "C" {
    fn dlopen(n: *const c_char, how: c_int) -> P;
    fn dlsym(m: P, n: *const c_char) -> P;
}
pub fn symbol(m: P, name: &str) -> Option<P> {
    let p = unsafe { dlsym(m, name.as_ptr() as _) };
    (!p.is_null()).then_some(p)
}
pub fn library(name: &CStr) -> Option<P> {
    const NOW: c_int = 2;
    let m = unsafe { dlopen(name.as_ptr(), NOW) };
    (!m.is_null()).then_some(m)
}

macro_rules! from {
    ($t:ident, $file:literal, $($n:ident($($a:ty),*) $(-> $r:ty)?;)*) => {
        pub struct $t { $(pub $n: unsafe extern "C" fn($($a),*) $(-> $r)?,)* }
        impl $t {
            pub fn load() -> Result<$t, String> {
                let file = concat!($file, "\0");
                let m = library(CStr::from_bytes_with_nul(file.as_bytes()).unwrap())
                    .ok_or_else(|| format!("the library {} is not here", $file))?;
                unsafe {
                    Ok($t { $($n: {
                        let p = dlsym(m, concat!(stringify!($n), "\0").as_ptr() as _);
                        if p.is_null() { return Err(format!("{} has no {}", $file, stringify!($n))); }
                        std::mem::transmute::<P, unsafe extern "C" fn($($a),*) $(-> $r)?>(p)
                    },)* })
                }
            }
        }
    };
}

#[repr(C)]
#[derive(Default)]
pub struct Attributes {
    pub background_pixmap: Id,
    pub background_pixel: c_ulong,
    pub border_pixmap: Id,
    pub border_pixel: c_ulong,
    pub bit_gravity: c_int,
    pub win_gravity: c_int,
    pub backing_store: c_int,
    pub backing_planes: c_ulong,
    pub backing_pixel: c_ulong,
    pub save_under: c_int,
    pub event_mask: c_long,
    pub do_not_propagate_mask: c_long,
    pub override_redirect: c_int,
    pub colormap: Id,
    pub cursor: Id,
}
#[repr(C)]
pub struct VisualInfo {
    pub visual: P,
    pub visualid: c_ulong,
    pub screen: c_int,
    pub depth: c_int,
    pub class: c_int,
    pub masks: [c_ulong; 3],
    pub colormap_size: c_int,
    pub bits_per_rgb: c_int,
}
/// the head of XImage: only what is read here
#[repr(C)]
pub struct Image {
    pub width: c_int,
    pub height: c_int,
    pub xoffset: c_int,
    pub format: c_int,
    pub data: *mut u8,
    pub byte_order: c_int,
    pub bitmap_unit: c_int,
    pub bitmap_bit_order: c_int,
    pub bitmap_pad: c_int,
    pub depth: c_int,
    pub bytes_per_line: c_int,
    pub bits_per_pixel: c_int,
}
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rect {
    pub x: i16,
    pub y: i16,
    pub w: u16,
    pub h: u16,
}
/// XEvent is a union of 24 longs
#[repr(C, align(8))]
pub struct Event(pub [u8; 192]);
impl Event {
    pub fn zero() -> Event {
        Event([0; 192])
    }
    pub fn int(&self, at: usize) -> i32 {
        i32::from_ne_bytes(self.0[at..at + 4].try_into().unwrap())
    }
    pub fn long(&self, at: usize) -> c_ulong {
        c_ulong::from_ne_bytes(
            self.0[at..at + std::mem::size_of::<c_ulong>()]
                .try_into()
                .unwrap(),
        )
    }
    pub fn kind(&self) -> i32 {
        self.int(0)
    }
    // the places of the fields of the events used here, on 64 bits
    pub fn window(&self) -> Id {
        self.long(32)
    }
    pub fn at(&self) -> (i32, i32) {
        (self.int(64), self.int(68))
    }
    pub fn root_at(&self) -> (i32, i32) {
        (self.int(72), self.int(76))
    }
    pub fn button(&self) -> u32 {
        self.int(84) as u32
    }
}
pub const KEY_PRESS: i32 = 2;
pub const BUTTON_PRESS: i32 = 4;
pub const BUTTON_RELEASE: i32 = 5;
pub const MOTION: i32 = 6;
pub const ENTER: i32 = 7;
pub const LEAVE: i32 = 8;
pub const EXPOSE: i32 = 12;
pub const UNMAP: i32 = 18;
pub const MAP: i32 = 19;
pub const CONFIGURE: i32 = 22;
pub const CLIENT: i32 = 33;
pub const GENERIC: i32 = 35;

from!(Xlib, "libX11.so.6",
    XInitThreads() -> c_int;
    XOpenDisplay(*const c_char) -> Dpy;
    XGrabKeyboard(Dpy, Id, c_int, c_int, c_int, c_ulong) -> c_int;
    XUngrabKeyboard(Dpy, c_ulong) -> c_int;
    XDefaultScreen(Dpy) -> c_int;
    XDefaultRootWindow(Dpy) -> Id;
    XDefaultVisual(Dpy, c_int) -> P;
    XDefaultDepth(Dpy, c_int) -> c_int;
    XDisplayWidth(Dpy, c_int) -> c_int;
    XDisplayHeight(Dpy, c_int) -> c_int;
    XMatchVisualInfo(Dpy, c_int, c_int, c_int, *mut VisualInfo) -> c_int;
    XCreateColormap(Dpy, Id, P, c_int) -> Id;
    XCreateWindow(Dpy, Id, c_int, c_int, c_uint, c_uint, c_uint, c_int, c_uint, P, c_ulong, *const Attributes) -> Id;
    XDestroyWindow(Dpy, Id) -> c_int;
    XStoreName(Dpy, Id, *const c_char) -> c_int;
    XChangeProperty(Dpy, Id, Id, Id, c_int, c_int, *const u8, c_int) -> c_int;
    XMapRaised(Dpy, Id) -> c_int;
    XUnmapWindow(Dpy, Id) -> c_int;
    XRaiseWindow(Dpy, Id) -> c_int;
    XLowerWindow(Dpy, Id) -> c_int;
    XMoveResizeWindow(Dpy, Id, c_int, c_int, c_uint, c_uint) -> c_int;
    XCreateGC(Dpy, Id, c_ulong, P) -> P;
    XFreeGC(Dpy, P) -> c_int;
    XSetForeground(Dpy, P, c_ulong) -> c_int;
    XFillRectangle(Dpy, Id, P, c_int, c_int, c_uint, c_uint) -> c_int;
    XCreateImage(Dpy, P, c_uint, c_int, c_int, *const u8, c_uint, c_uint, c_int, c_int) -> *mut Image;
    XPutImage(Dpy, Id, P, *mut Image, c_int, c_int, c_int, c_int, c_uint, c_uint) -> c_int;
    XGetImage(Dpy, Id, c_int, c_int, c_uint, c_uint, c_ulong, c_int) -> *mut Image;
    XCreatePixmap(Dpy, Id, c_uint, c_uint, c_uint) -> Id;
    XFreePixmap(Dpy, Id) -> c_int;
    XSetWindowBackgroundPixmap(Dpy, Id, Id) -> c_int;
    XClearWindow(Dpy, Id) -> c_int;
    XClearArea(Dpy, Id, c_int, c_int, c_uint, c_uint, c_int) -> c_int;
    XFree(P) -> c_int;
    XFlush(Dpy) -> c_int;
    XSync(Dpy, c_int) -> c_int;
    XPending(Dpy) -> c_int;
    XNextEvent(Dpy, *mut Event) -> c_int;
    XQueryPointer(Dpy, Id, *mut Id, *mut Id, *mut c_int, *mut c_int, *mut c_int, *mut c_int, *mut c_uint) -> c_int;
    XQueryExtension(Dpy, *const c_char, *mut c_int, *mut c_int, *mut c_int) -> c_int;
    XGetEventData(Dpy, *mut Event) -> c_int;
    XFreeEventData(Dpy, *mut Event);
    XInternAtom(Dpy, *const c_char, c_int) -> Id;
    XGetSelectionOwner(Dpy, Id) -> Id;
    XGetWindowProperty(Dpy, Id, Id, c_long, c_long, c_int, Id, *mut Id, *mut c_int, *mut c_ulong, *mut c_ulong, *mut P) -> c_int;
    XQueryTree(Dpy, Id, *mut Id, *mut Id, *mut *mut Id, *mut c_uint) -> c_int;
    XGetWindowAttributes(Dpy, Id, *mut [u64; 20]) -> c_int;
    XTranslateCoordinates(Dpy, Id, Id, c_int, c_int, *mut c_int, *mut c_int, *mut Id) -> c_int;
    XGetGeometry(Dpy, Id, *mut Id, *mut c_int, *mut c_int, *mut c_uint, *mut c_uint, *mut c_uint, *mut c_uint) -> c_int;
    XSetWMProtocols(Dpy, Id, *mut Id, c_int) -> c_int;
    XSetWMNormalHints(Dpy, Id, *mut [i64; 16]);
    XGrabPointer(Dpy, Id, c_int, c_uint, c_int, c_int, Id, Id, c_ulong) -> c_int;
    XUngrabPointer(Dpy, c_ulong) -> c_int;
    XLookupKeysym(*mut Event, c_int) -> c_ulong;
    XCreateFontCursor(Dpy, c_uint) -> Id;
    XDefineCursor(Dpy, Id, Id) -> c_int;
    XGetDefault(Dpy, *const c_char, *const c_char) -> *const c_char;
    XSetErrorHandler(extern "C" fn(Dpy, P) -> c_int) -> P;
);
from!(Xext, "libXext.so.6",
    XShapeQueryExtension(Dpy, *mut c_int, *mut c_int) -> c_int;
    XShapeCombineRectangles(Dpy, Id, c_int, c_int, c_int, *const Rect, c_int, c_int, c_int);
);
/// XineramaScreenInfo
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Head {
    pub number: c_int,
    pub x: i16,
    pub y: i16,
    pub w: i16,
    pub h: i16,
}
from!(Xinerama, "libXinerama.so.1",
    XineramaQueryScreens(Dpy, *mut c_int) -> *mut Head;
);
#[repr(C)]
pub struct EventMask {
    pub deviceid: c_int,
    pub mask_len: c_int,
    pub mask: *const u8,
}
from!(Xi, "libXi.so.6",
    XIQueryVersion(Dpy, *mut c_int, *mut c_int) -> c_int;
    XISelectEvents(Dpy, Id, *const EventMask, c_int) -> c_int;
);
#[repr(C)]
pub struct Font {
    pub ascent: c_int,
    pub descent: c_int,
}
#[repr(C)]
pub struct Colour {
    pub pixel: c_ulong,
    pub rgba: [u16; 4],
}
#[repr(C)]
#[derive(Default)]
pub struct Extents {
    pub width: u16,
    pub height: u16,
    pub x: i16,
    pub y: i16,
    pub x_off: i16,
    pub y_off: i16,
}
from!(Xft, "libXft.so.2",
    XftFontOpenName(Dpy, c_int, *const c_char) -> *mut Font;
    XftFontClose(Dpy, *mut Font);
    XftTextExtentsUtf8(Dpy, *mut Font, *const u8, c_int, *mut Extents);
    XftDrawCreate(Dpy, Id, P, Id) -> P;
    XftDrawDestroy(P);
    XftDrawStringUtf8(P, *const Colour, *mut Font, c_int, c_int, *const u8, c_int);
);
from!(Glx, "libGL.so.1",
    glXChooseFBConfig(Dpy, c_int, *const c_int, *mut c_int) -> *mut P;
    glXCreatePbuffer(Dpy, P, *const c_int) -> Id;
    glXMakeContextCurrent(Dpy, Id, Id, P) -> c_int;
    glXGetProcAddressARB(*const c_char) -> P;
);

/// the connection and what is always needed with it; used from the main thread only
pub struct X {
    pub l: Xlib,
    pub shape: Xext,
    pub d: Dpy,
    pub screen: c_int,
    pub root: Id,
}
unsafe impl Send for X {}
unsafe impl Sync for X {}
/// a window that is gone while it is asked about must not end the program
extern "C" fn ignore(_: Dpy, _: P) -> c_int {
    0
}
fn connect() -> Result<X, String> {
    let l = Xlib::load()?;
    let shape = Xext::load()?;
    unsafe {
        // the eye looks from a thread of its own, with a connection of its own
        (l.XInitThreads)();
        let d = (l.XOpenDisplay)(std::ptr::null());
        if d.is_null() {
            return Err("no X display: set DISPLAY (on Wayland, XWayland is needed)".into());
        }
        (l.XSetErrorHandler)(ignore);
        let (mut a, mut b) = (0, 0);
        if (shape.XShapeQueryExtension)(d, &mut a, &mut b) == 0 {
            return Err("this X server has no SHAPE extension".into());
        }
        let screen = (l.XDefaultScreen)(d);
        let root = (l.XDefaultRootWindow)(d);
        Ok(X {
            l,
            shape,
            d,
            screen,
            root,
        })
    }
}
pub fn x() -> &'static X {
    static ONE: OnceLock<X> = OnceLock::new();
    ONE.get_or_init(|| {
        connect().unwrap_or_else(|e| {
            eprintln!("desk-spiders: {e}");
            std::process::exit(1)
        })
    })
}
