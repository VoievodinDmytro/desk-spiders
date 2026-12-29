// The part of OpenGL that is used here, taken straight from the driver.
#![allow(non_snake_case)]
use std::ffi::{c_char, c_void, CStr, CString};
#[cfg(windows)]
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
macro_rules! gl { ($($n:ident($($a:ty),*) $(-> $r:ty)?;)*) => {
    #[derive(Clone)]
    pub struct Gl { $(pub $n: unsafe extern "system" fn($($a),*) $(-> $r)?,)* }
    impl Gl { pub fn load(find: impl Fn(&CStr) -> *const c_void) -> Gl { unsafe { let get = |n: &str| { let p = find(&CString::new(n).unwrap()); if p.is_null() { panic!("OpenGL has no {n}"); } p };
        Gl { $($n: std::mem::transmute(get(concat!("gl", stringify!($n)))),)* } } }
        /// the same for a context made anew, where a missing function is not the end of the program
        #[cfg(windows)]
        pub fn try_load(find: impl Fn(&CStr) -> *const c_void) -> Option<Gl> { unsafe { let get = |n: &str| { let p = find(&CString::new(n).unwrap()); (!p.is_null()).then_some(p) };
        Some(Gl { $($n: std::mem::transmute(get(concat!("gl", stringify!($n)))?),)* }) } } } } }
type U = u32;
type I = i32;
type F = f32;
type P = *const c_void;
gl! {
    GenTextures(I, *mut U); BindTexture(U, U); TexImage2D(U, I, I, I, I, I, U, U, P); TexParameteri(U, U, I); ActiveTexture(U); DeleteTextures(I, *const U); PixelStorei(U, I); ReadPixels(I, I, I, I, U, U, *mut c_void);
    GenFramebuffers(I, *mut U); BindFramebuffer(U, U); FramebufferTexture2D(U, U, U, U, I); DeleteFramebuffers(I, *const U); GenRenderbuffers(I, *mut U); BindRenderbuffer(U, U); RenderbufferStorage(U, U, I, I); FramebufferRenderbuffer(U, U, U, U); DeleteRenderbuffers(I, *const U);
    CreateShader(U) -> U; ShaderSource(U, I, *const *const c_char, *const I); CompileShader(U); GetShaderiv(U, U, *mut I); GetShaderInfoLog(U, I, *mut I, *mut c_char); CreateProgram() -> U; AttachShader(U, U); LinkProgram(U); GetProgramiv(U, U, *mut I); GetProgramInfoLog(U, I, *mut I, *mut c_char); UseProgram(U); GetUniformLocation(U, *const c_char) -> I; GetAttribLocation(U, *const c_char) -> I;
    Uniform1i(I, I); Uniform2i(I, I, I); Uniform1f(I, F); Uniform2f(I, F, F); Uniform3f(I, F, F, F); Uniform4f(I, F, F, F, F); Uniform3fv(I, I, *const F); Uniform4fv(I, I, *const F); UniformMatrix3fv(I, I, u8, *const F);
    GenVertexArrays(I, *mut U); BindVertexArray(U); GenBuffers(I, *mut U); BindBuffer(U, U); BufferData(U, isize, P, U); EnableVertexAttribArray(U); VertexAttribPointer(U, I, U, u8, I, P); VertexAttribDivisor(U, U); DrawArrays(U, I, I); MapBuffer(U, U) -> *const u8; UnmapBuffer(U) -> u8; DrawArraysInstanced(U, I, I, I);
    DeleteProgram(U); DeleteShader(U); DeleteBuffers(I, *const U); DeleteVertexArrays(I, *const U); GetError() -> U;
    Viewport(I, I, I, I); Clear(U); ClearColor(F, F, F, F); Enable(U); Disable(U);
}
impl Gl {
    pub fn tex(&self, w: i32, h: i32, inner: i32, form: u32, kind: u32, data: *const u8) -> u32 {
        unsafe {
            let mut t = 0;
            (self.GenTextures)(1, &mut t);
            (self.BindTexture)(0x0DE1, t);
            (self.PixelStorei)(0x0CF5, 1);
            (self.TexImage2D)(0x0DE1, 0, inner, w, h, 0, form, kind, data as _);
            for (k, v) in [
                (0x2801, 0x2600),
                (0x2800, 0x2600),
                (0x2802, 0x812F),
                (0x2803, 0x812F),
            ] {
                (self.TexParameteri)(0x0DE1, k, v);
            }
            t
        }
    }
    pub fn target(&self, t: u32, depth: Option<(i32, i32)>) -> (u32, u32) {
        unsafe {
            let (mut f, mut r) = (0, 0);
            (self.GenFramebuffers)(1, &mut f);
            (self.BindFramebuffer)(0x8D40, f);
            (self.FramebufferTexture2D)(0x8D40, 0x8CE0, 0x0DE1, t, 0);
            if let Some((w, h)) = depth {
                (self.GenRenderbuffers)(1, &mut r);
                (self.BindRenderbuffer)(0x8D41, r);
                (self.RenderbufferStorage)(0x8D41, 0x81A6, w, h);
                (self.FramebufferRenderbuffer)(0x8D40, 0x8D00, 0x8D41, r);
            }
            (f, r)
        }
    }
    pub fn program(&self, name: &str, v: &str, f: &str) -> Prog {
        unsafe {
            let p = (self.CreateProgram)();
            let mut log = vec![0u8; 4000];
            let mut ok = 0;
            for (k, s) in [(0x8B31, v), (0x8B30, f)] {
                let h = (self.CreateShader)(k);
                let c = CString::new(s).unwrap();
                (self.ShaderSource)(h, 1, &c.as_ptr(), std::ptr::null());
                (self.CompileShader)(h);
                (self.GetShaderiv)(h, 0x8B81, &mut ok);
                if ok == 0 {
                    (self.GetShaderInfoLog)(h, 3999, &mut 0, log.as_mut_ptr() as _);
                    fail(name, &log);
                }
                (self.AttachShader)(p, h);
                // only marked: it goes together with the program
                (self.DeleteShader)(h);
            }
            (self.LinkProgram)(p);
            (self.GetProgramiv)(p, 0x8B82, &mut ok);
            if ok == 0 {
                (self.GetProgramInfoLog)(p, 3999, &mut 0, log.as_mut_ptr() as _);
                fail(name, &log);
            }
            Prog(p)
        }
    }
    /// a buffer of instances (or of the corners, step 0): name and count of numbers for every part
    pub fn feed(&self, p: &Prog, buf: u32, parts: &[(&str, i32)], step: u32) {
        unsafe {
            (self.BindBuffer)(0x8892, buf);
            let all: i32 = parts.iter().map(|x| x.1).sum();
            let mut at = 0;
            for (n, k) in parts {
                let c = CString::new(*n).unwrap();
                let l = (self.GetAttribLocation)(p.0, c.as_ptr());
                if l >= 0 {
                    (self.EnableVertexAttribArray)(l as u32);
                    (self.VertexAttribPointer)(
                        l as u32,
                        *k,
                        0x1406,
                        0,
                        all * 4,
                        (at * 4) as usize as _,
                    );
                    (self.VertexAttribDivisor)(l as u32, step);
                }
                at += k;
            }
        }
    }
    pub fn fill<T>(&self, buf: u32, data: &[T], kind: u32) {
        unsafe {
            (self.BindBuffer)(0x8892, buf);
            (self.BufferData)(
                0x8892,
                std::mem::size_of_val(data) as isize,
                data.as_ptr() as _,
                kind,
            );
        }
    }
    /// the driver gives the number of a deleted program to the next one, so what was asked about it goes too
    pub fn drop_program(&self, p: &Prog) {
        unsafe { (self.DeleteProgram)(p.0) }
        KNOWN.with(|m| m.borrow_mut().retain(|k, _| k.0 != p.0));
    }
    /// asked dozens of times in every picture, so the driver is asked only once
    pub fn at(&self, p: &Prog, n: &'static str) -> i32 {
        KNOWN.with(|m| {
            *m.borrow_mut()
                .entry((p.0, n.as_ptr(), n.len()))
                .or_insert_with(|| {
                    let c = CString::new(n).unwrap();
                    unsafe { (self.GetUniformLocation)(p.0, c.as_ptr()) }
                })
        })
    }
}
/// a new context numbers its programs from the start: what was asked of the old ones is forgotten
#[cfg(windows)]
pub fn forget() {
    KNOWN.with(|m| m.borrow_mut().clear());
}
/// set while the context is made anew: a program that cannot be made then is told, not fatal
#[cfg(windows)]
pub static MENDING: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
pub static BROKEN: AtomicBool = AtomicBool::new(false);
fn fail(name: &str, log: &[u8]) {
    #[cfg(windows)]
    if MENDING.load(Relaxed) {
        BROKEN.store(true, Relaxed);
        return;
    }
    panic!("{name}: {}", String::from_utf8_lossy(log));
}
#[derive(Clone, Copy)]
pub struct Prog(pub u32);
type Places = std::collections::HashMap<(u32, *const u8, usize), i32>;
thread_local! { static KNOWN: std::cell::RefCell<Places> = Default::default(); }
