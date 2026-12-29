// The video card may be taken away: a driver that starts anew, sleep, another card. The picture would stand still for
// good, so the context is watched and, when it is dead, made again, not oftener than every few seconds. Windows only.
use crate::{
    beast::Animal,
    gl::{self, Gl},
    stage::Stage,
};
use std::{ffi::c_void, ptr::null_mut, sync::atomic::Ordering::Relaxed};
type H = *mut c_void;
#[link(name = "opengl32")]
extern "system" {
    fn wglCreateContext(d: H) -> H;
    fn wglMakeCurrent(d: H, c: H) -> i32;
    fn wglGetCurrentContext() -> H;
    fn wglGetCurrentDC() -> H;
    fn wglDeleteContext(c: H) -> i32;
    fn glScissor(x: i32, y: i32, w: i32, h: i32);
}
#[link(name = "user32")]
extern "system" {
    fn GetDC(h: H) -> H;
    fn DestroyWindow(h: H) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn ChoosePixelFormat(d: H, p: *const u8) -> i32;
    fn SetPixelFormat(d: H, i: i32, p: *const u8) -> i32;
}
/// seconds between two tries to make it anew
const AGAIN: f32 = 3.;
/// seconds between two questions to the card
const ASK: f32 = 2.;
fn context(h: H) -> Option<(H, H)> {
    unsafe {
        let d = GetDC(h);
        if d.is_null() {
            return None;
        }
        let mut p = [0u8; 40];
        p[0] = 40;
        p[2] = 1;
        p[4] = 0x25;
        p[9] = 24;
        let i = ChoosePixelFormat(d, p.as_ptr());
        SetPixelFormat(d, i, p.as_ptr());
        let c = wglCreateContext(d);
        if c.is_null() {
            return None;
        }
        if wglMakeCurrent(d, c) == 0 {
            wglDeleteContext(c);
            return None;
        }
        Some((d, c))
    }
}
pub struct Card {
    /// the window made for a new context; the first one belongs to the caller
    own: H,
    dc: H,
    ctx: H,
    pub lost: bool,
    next: f32,
    looked: f32,
    /// a point to draw and read back, and which of two colours it had last
    probe: u32,
    red: bool,
    /// for the check: so many tries fail
    pub refuse: u32,
}
impl Card {
    /// watches the context that is current now
    pub fn watch() -> Card {
        Card {
            own: null_mut(),
            dc: unsafe { wglGetCurrentDC() },
            ctx: unsafe { wglGetCurrentContext() },
            lost: false,
            next: 0.,
            looked: 0.,
            probe: 0,
            red: false,
            refuse: 0,
        }
    }
    /// asked before anything is drawn; Some: what is wrong, and the card is lost from now on
    pub fn sick(&mut self, g: &Gl, now: f32, stage: Option<&Stage>) -> Option<&'static str> {
        if self.lost {
            return None;
        }
        let why = unsafe {
            if wglGetCurrentContext() != self.ctx && wglMakeCurrent(self.dc, self.ctx) == 0 {
                Some("the context cannot be made current")
            } else if stage.is_some_and(|s| s.deaf > 2) {
                // one frame lost is no reason to build everything anew
                Some("the picture cannot be read back")
            } else if now - self.looked < ASK {
                None
            } else {
                self.looked = now;
                // out of memory, or the context says itself that it is lost; other errors are not a reason to start anew
                let bad = (0..8)
                    .map(|_| (g.GetError)())
                    .take_while(|e| *e != 0)
                    .any(|e| e == 0x0505 || e == 0x0507);
                if bad {
                    Some("OpenGL says the context is lost")
                } else if !self.answers(g) {
                    Some("the card does not draw")
                } else {
                    None
                }
            }
        };
        self.lost = why.is_some();
        why
    }
    /// one point is painted and read back, in another colour every time: a card that only keeps silent is found out too
    fn answers(&mut self, g: &Gl) -> bool {
        unsafe {
            if self.probe == 0 {
                let t = g.tex(1, 1, 0x8058, 0x1908, 0x1401, std::ptr::null());
                self.probe = g.target(t, None).0;
            }
            self.red = !self.red;
            let want: [u8; 4] = if self.red {
                [255, 0, 0, 255]
            } else {
                [0, 255, 0, 255]
            };
            let mut got = [0u8; 4];
            (g.BindFramebuffer)(0x8D40, self.probe);
            (g.ClearColor)(want[0] as f32 / 255., want[1] as f32 / 255., 0., 1.);
            (g.Clear)(0x4000);
            (g.ReadPixels)(0, 0, 1, 1, 0x1908, 0x1401, got.as_mut_ptr() as _);
            // the stage counts on an empty colour
            (g.ClearColor)(0., 0., 0., 0.);
            got == want
        }
    }
    /// is it time to try again
    pub fn due(&self, now: f32) -> bool {
        self.lost && now >= self.next
    }
    /// a new context and a new stage on it for this animal; None: not yet. Stages of the old one must be gone already
    pub fn mend(&mut self, g: &mut Gl, now: f32, b: &dyn Animal) -> Option<Stage> {
        self.next = now + AGAIN;
        unsafe {
            wglMakeCurrent(null_mut(), null_mut());
            if !self.ctx.is_null() {
                wglDeleteContext(self.ctx);
                self.ctx = null_mut();
            }
            if !self.own.is_null() {
                DestroyWindow(self.own);
                self.own = null_mut();
            }
            if self.refuse > 0 {
                self.refuse -= 1;
                return None;
            }
            let h = crate::win::bare();
            if h.is_null() {
                return None;
            }
            self.own = h;
            (self.dc, self.ctx) = context(h)?;
        }
        *g = crate::win::functions()?;
        gl::forget();
        // while it is being made a failure is not the end of the program
        gl::MENDING.store(true, Relaxed);
        gl::BROKEN.store(false, Relaxed);
        let s = Stage::new(g.clone(), b, 2);
        gl::MENDING.store(false, Relaxed);
        if gl::BROKEN.load(Relaxed) {
            return None;
        }
        (self.lost, self.looked, self.probe) = (false, now, 0);
        Some(s)
    }
    /// for the check: breaks it as a reset would, inside this program only
    pub fn sabotage(&mut self, g: &Gl, how: &str, stage: &mut Stage) {
        match how {
            "context" => unsafe {
                wglMakeCurrent(null_mut(), null_mut());
                wglDeleteContext(self.ctx);
            },
            "buffers" => stage.wipe(),
            // every call is taken and nothing is painted: the picture stands still
            "silent" => unsafe {
                (g.Enable)(0x0C11);
                glScissor(0, 0, 0, 0);
            },
            _ => {}
        }
    }
}
