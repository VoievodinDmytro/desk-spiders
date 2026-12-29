// The settings: the living animal on the left and its settings on the right. What is there, where it lies, what it says and what a press does is here; the window, the buffer of the picture and the letters belong to the system, see Pen.
// a Mac has no window for it yet: what a window would call is waiting
#![cfg_attr(target_os = "macos", allow(dead_code))]
use crate::{
    desk::WHO,
    keep::*,
    lang::{id_of, pick as say, speaks_ukrainian, tr, LANG},
};
use std::sync::{
    atomic::{AtomicBool, AtomicI32, AtomicU64, Ordering::Relaxed},
    Mutex,
};

/// what the system draws with: a buffer of WIDE x TALL times the scale, blue first, the upper row first
pub trait Pen {
    fn px(&mut self) -> &mut [u8];
    /// how long the words are, in places of the buffer; font: a place in FONTS
    fn long(&self, font: usize, s: &str) -> f32;
    fn write(&mut self, x: i32, y: i32, font: usize, c: [u8; 3], s: &str);
}
/// the size and the weight of the four letterings
pub const FONTS: [(f32, i32); 4] = [(14., 400), (16., 400), (16., 700), (24., 700)];
/// the animal as it was drawn last: premultiplied colours, the upper row first
pub struct Seen {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
    pub kind: usize,
}
pub static SEEN: Mutex<Option<Seen>> = Mutex::new(None);
/// counts the pictures that differ from the one before: only they are worth drawing
static FRAME: AtomicI32 = AtomicI32::new(0);
pub fn see(new: Seen) {
    let mut g = SEEN.lock().unwrap();
    if g.as_ref().map_or(true, |o| {
        o.kind != new.kind || o.w != new.w || o.px != new.px
    }) {
        if let Some(old) = g.replace(new) {
            *SPARE.lock().unwrap() = old.px;
        }
        FRAME.fetch_add(1, Relaxed);
    } else {
        *SPARE.lock().unwrap() = new.px;
    }
}
/// the memory of the picture before, to be filled again: a new one every time costs more than the copy into it
pub static SPARE: Mutex<Vec<u8>> = Mutex::new(Vec::new());
/// where the middle of the animal is in its picture, and whose it is
static MIDDLE: Mutex<(usize, f32, f32)> = Mutex::new((9, 0., 0.));
/// how much nearer than on the desktop each kind is shown, so that the whole of it is in the frame
const NEAR: [f32; 8] = [1.3, 1.45, 1.4, 1.15, 2.0, 1.1, 1.2, 1.0];
/// the left upper corner of the frame of the portrait and its size
const FRAMED: [f32; 4] = [22., 52., 484., 398.];
pub static OPEN: AtomicBool = AtomicBool::new(false);
static PAGE: AtomicI32 = AtomicI32::new(0);
static MX: AtomicI32 = AtomicI32::new(-1);
static MY: AtomicI32 = AtomicI32::new(-1);
static DRAG: AtomicI32 = AtomicI32::new(-1);
/// all of it has to be drawn anew
static FULL: AtomicBool = AtomicBool::new(true);
static HOVER: AtomicI32 = AtomicI32::new(-1);
static SHOWN: AtomicI32 = AtomicI32::new(-1);
static STATE: AtomicU64 = AtomicU64::new(0);
static PAINTED: AtomicI32 = AtomicI32::new(0);
static WHOLE: AtomicI32 = AtomicI32::new(0);
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Does {
    Set(u32),
    Slide(usize),
    /** that slider back to what a first start has */
    Back(usize),
    Page(i32),
    /// the numbers of the orders of the menu
    Order(u32),
}
#[derive(Clone, Copy, Default)]
pub struct R {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}
#[derive(Clone, Copy)]
pub struct Spot {
    pub r: R,
    pub does: Does,
}
static SPOTS: Mutex<Vec<Spot>> = Mutex::new(vec![]);
/// size, brightness, visibility
static SLIDE: [&AtomicI32; 4] = [&SIZE, &LIGHT, &CLEAR, &LOUD];
pub const WIDE: i32 = 980;
pub const TALL: i32 = 640;
const NIGHT: [u8; 3] = [13, 13, 15];
const LINE: [u8; 3] = [44, 44, 48];
const DIM: [u8; 3] = [122, 116, 112];
const PLAIN: [u8; 3] = [232, 226, 216];
const FIRE: [u8; 3] = [255, 146, 64];
/// ends of the sliders
const ENDS: [(i32, i32); 4] = [(14, 90), (25, 140), (25, 100), (0, 100)];
/// the size of the little one has ends of its own
fn ends(i: usize, kind: i32) -> (i32, i32) {
    if i == 0 && kind == crate::house::KIND {
        crate::house::SIZES
    } else if i == 0 && kind == crate::pholcus::KIND {
        crate::pholcus::SIZES
    } else {
        ENDS[i]
    }
}
const FACES: &[u8] = include_bytes!("../data/faces.bin");
pub const FACE: (usize, usize) = (96, 80);

/// one picture of the window while it is drawn; places are given for a screen without scaling
pub struct Sheet<'a> {
    pen: &'a mut dyn Pen,
    pub w: i32,
    pub h: i32,
    k: f32,
    at: (i32, i32),
    pub spots: Vec<Spot>,
}
/// the size of the buffer at this scale
pub fn size(k: f32) -> (i32, i32) {
    ((WIDE as f32 * k) as i32, (TALL as f32 * k) as i32)
}
impl<'a> Sheet<'a> {
    pub fn new(pen: &'a mut dyn Pen, k: f32) -> Sheet<'a> {
        let (w, h) = size(k);
        assert!(pen.px().len() >= (w * h * 4) as usize);
        Sheet {
            pen,
            w,
            h,
            k,
            at: (MX.load(Relaxed), MY.load(Relaxed)),
            spots: vec![],
        }
    }
    fn s(&self, v: f32) -> i32 {
        (v * self.k).round() as i32
    }
    fn fill(&mut self, x: f32, y: f32, w: f32, h: f32, c: [u8; 3]) {
        let (l, t) = (self.s(x).max(0), self.s(y).max(0));
        let (r, b) = (
            (self.s(x + w)).max(l + 1).min(self.w),
            (self.s(y + h)).max(t + 1).min(self.h),
        );
        if r > l {
            let w = self.w;
            let px = self.pen.px();
            for y in t..b {
                for p in
                    px[((y * w + l) * 4) as usize..((y * w + r) * 4) as usize].chunks_exact_mut(4)
                {
                    p.copy_from_slice(&[c[2], c[1], c[0], 0]);
                }
            }
        }
    }
    /// premultiplied picture laid over what is there; k: how light
    fn lay(
        &mut self,
        x: i32,
        y: i32,
        w: usize,
        h: usize,
        at: impl Fn(usize, usize) -> [f32; 4],
        k: f32,
    ) {
        let (wide, tall) = (self.w, self.h);
        let px = self.pen.px();
        for j in 0..h as i32 {
            for i in 0..w as i32 {
                let (u, v) = (x + i, y + j);
                if u < 0 || v < 0 || u >= wide || v >= tall {
                    continue;
                }
                let c = at(i as usize, j as usize);
                if c[3] <= 0. {
                    continue;
                }
                let p = &mut px[((v * wide + u) * 4) as usize..][..4];
                for n in 0..3 {
                    p[n] = (c[n] * k + p[n] as f32 * (1. - c[3] * k / 255.)).min(255.) as u8;
                }
            }
        }
    }
    /// the portrait: the same as lay, but four colours at once and what depends on one side only is found once, for it is drawn many times a second
    fn blow(
        &mut self,
        p: &Seen,
        (x0, y0, bw, bh): (i32, i32, i32, i32),
        (cx, cy): (f32, f32),
        z: f32,
        k: f32,
    ) {
        let (wide, tall) = (self.w, self.h);
        let soft = 34. * self.k;
        let px = self.pen.px();
        let q = 1. / z;
        // a place of one side: the point of the picture (none outside it), its share in the next one, how near the edges are
        let side = |x: i32, n: i32, c: f32, len: usize| -> Option<(usize, f32, i32, f32)> {
            let u = c + (x as f32 + 0.5 - n as f32 / 2.) * q;
            if u < 0.5 || u >= len as f32 - 0.5 {
                return None;
            }
            let a = u - 0.5;
            Some((
                a as usize,
                ((a.fract() - 0.5) * z + 0.5).clamp(0., 1.),
                x.min(n - 1 - x),
                u.min(len as f32 - u),
            ))
        };
        let across: Vec<_> = (0..bw).map(|x| side(x, bw, cx, p.w)).collect();
        let four = |o: usize| -> [f32; 4] { std::array::from_fn(|n| p.px[o + n] as f32) };
        for y in 0..bh {
            let v = y0 + y;
            if v < 0 || v >= tall {
                continue;
            }
            let Some((j, b, fy, ev)) = side(y, bh, cy, p.h) else {
                continue;
            };
            for (x, c) in across.iter().enumerate() {
                let &Some((i, a, fx, eu)) = c else { continue };
                let u = x0 + x as i32;
                if u < 0 || u >= wide {
                    continue;
                }
                let o = (j * p.w + i) * 4;
                let (m, n) = (o + 4, o + p.w * 4);
                if p.px[o + 3] | p.px[m + 3] | p.px[n + 3] | p.px[n + 7] == 0 {
                    continue;
                }
                // no hard edge: towards the frame, and towards the end of the picture itself, it melts away
                let d = (fx.min(fy) as f32).min(eu.min(ev) * z);
                let e = (d / soft).min(1.);
                let e = e * e * (3. - 2. * e);
                let (tl, tr, bl, br) = (four(o), four(m), four(n), four(n + 4));
                let col: [f32; 4] = std::array::from_fn(|i| {
                    let top = tl[i] * (1. - a) + tr[i] * a;
                    let low = bl[i] * (1. - a) + br[i] * a;
                    (top * (1. - b) + low * b) * if i < 3 { 1.5 * e } else { e }
                });
                let cover = col[3];
                if cover <= 0. {
                    continue;
                }
                let to = &mut px[((v * wide + u) * 4) as usize..][..3];
                for i in 0..3 {
                    to[i] =
                        (col[i] * k + to[i] as f32 * (1. - cover * k / 255.)).clamp(0., 255.) as u8;
                }
            }
        }
    }
    fn long(&self, font: usize, s: &str) -> f32 {
        self.pen.long(font, s) / self.k
    }
    fn text(&mut self, x: f32, y: f32, font: usize, c: [u8; 3], s: &str) -> f32 {
        let (u, v) = (self.s(x), self.s(y));
        self.pen.write(u, v, font, c, s);
        self.long(font, s)
    }
    fn spot(&mut self, x: f32, y: f32, w: f32, h: f32, does: Does) -> bool {
        let r = R {
            l: self.s(x),
            t: self.s(y),
            r: self.s(x + w),
            b: self.s(y + h),
        };
        self.spots.push(Spot { r, does });
        DRAG.load(Relaxed) < 0
            && self.at.0 >= r.l
            && self.at.0 < r.r
            && self.at.1 >= r.t
            && self.at.1 < r.b
    }
    /// a word to press: burning and underlined when it is on. Gives its length
    fn word(&mut self, x: f32, y: f32, s: &str, on: bool, does: Does) -> f32 {
        let f = if on { 2 } else { 1 };
        let w = self.long(f, s);
        let hot = self.spot(x - 6., y - 5., w + 12., 29., does);
        self.text(
            x,
            y,
            f,
            if on {
                FIRE
            } else if hot {
                [255; 3]
            } else {
                [196, 190, 182]
            },
            s,
        );
        if on {
            self.fill(x, y + 21., w, 2., FIRE);
        } else if hot {
            self.fill(x, y + 21., w, 1., DIM);
        }
        w
    }
    /// words one after another, on the next line when there is no more room. Gives where the next thing may begin
    fn words(&mut self, x: f32, y: f32, all: &[(String, u32)]) -> f32 {
        let (mut u, mut v) = (x, y);
        for (s, id) in all {
            let w = self.long(2, s);
            if u > x && u + w > WIDE as f32 - 28. {
                u = x;
                v += 32.;
            }
            self.word(u, v, s, on(*id), Does::Set(*id));
            u += w + 26.;
        }
        v + 32.
    }
    fn head(&mut self, x: f32, y: f32, s: &str) {
        self.text(x, y, 0, DIM, s);
    }
    /// an arrow running back round: smooth at any scale, so it is counted from its true shape and not put together of squares
    fn back(&mut self, cx: f32, cy: f32, c: [u8; 3]) {
        const R: f32 = 5.6;
        let k = self.k;
        let side = (20. * k).ceil() as usize;
        let (x0, y0) = (self.s(cx - 10.), self.s(cy - 10.));
        let from = (cx * k - x0 as f32, cy * k - y0 as f32);
        let (sin, cos) = 80f32.to_radians().sin_cos();
        let neck = (R * cos, R * sin);
        let (dy, dx) = 192f32.to_radians().sin_cos();
        let ink = |u: f32, v: f32| {
            let turn = v.atan2(u).to_degrees().rem_euclid(360.);
            let ring = (u.hypot(v) - R).abs() < 0.95 && !(82. ..172.).contains(&turn);
            let (p, q) = (u - neck.0, v - neck.1);
            let (along, off) = (p * dx + q * dy, (p * dy - q * dx).abs());
            ring || (along >= -0.3 && along < 6. && off < 4.1 * (1. - along / 6.))
        };
        let at = |x: usize, y: usize| {
            let mut n = 0;
            for j in 0..4 {
                for i in 0..4 {
                    let u = (x as f32 + (i as f32 + 0.5) / 4. - from.0) / k;
                    let v = (from.1 - y as f32 - (j as f32 + 0.5) / 4.) / k;
                    n += ink(u, v) as u32;
                }
            }
            let a = n as f32 / 16.;
            [c[2] as f32 * a, c[1] as f32 * a, c[0] as f32 * a, 255. * a]
        };
        self.lay(x0, y0, side, side, at, 1.);
    }
    /// a line to drag with its name and number; when the number is not that of a first start, a small arrow back stands before it
    fn slider(&mut self, i: usize, y: f32, name: &str) {
        let v = SLIDE[i].load(Relaxed);
        let (a, b) = ends(i, KIND.load(Relaxed));
        let q = ((v - a) as f32 / (b - a) as f32).clamp(0., 1.);
        self.head(552., y, name);
        let hot =
            self.spot(668., y - 8., 236., 32., Does::Slide(i)) || DRAG.load(Relaxed) == i as i32;
        self.fill(676., y + 8., 220., 2., LINE);
        self.fill(676., y + 8., 220. * q, 2., PLAIN);
        let r = if hot { 7. } else { 5. };
        self.fill(676. + 220. * q - r, y + 9. - r, r * 2., r * 2., FIRE);
        let t = v.to_string();
        let w = self.long(0, &t);
        self.text(952. - w, y, 0, PLAIN, &t);
        if v != crate::keep::fresh(i) {
            let hot = self.spot(905., y - 5., 21., 27., Does::Back(i));
            self.back(915., y + 9., if hot { [255; 3] } else { FIRE });
            if hot {
                self.fill(907., y + 21., 16., 1., FIRE);
            }
        }
    }
}
fn short(kind: usize) -> &'static str {
    [
        say("тарантул", "tarantula"),
        say("вдова", "widow"),
        say("на нитці", "thread"),
        say("косарик", "harvestman"),
        say("скакун", "jumper"),
        say("мисливець", "huntsman"),
        say("домовик", "house"),
        say("фолькус", "cellar"),
    ][kind]
}
fn set(names: &[&str], first: u32) -> Vec<(String, u32)> {
    names
        .iter()
        .enumerate()
        .map(|(i, s)| (s.to_string(), first + i as u32))
        .collect()
}

/// the animal itself: the only part that is drawn anew with every picture of it
fn portrait(s: &mut Sheet<'_>) {
    let kind = KIND.load(Relaxed).clamp(0, 7) as usize;
    let hidden = HIDE.load(Relaxed) == 1;
    let [fx, fy, fw, fh] = FRAMED;
    s.fill(fx, fy, fw, fh, NIGHT);
    let g = SEEN.lock().unwrap();
    if let Some(p) = g.as_ref().filter(|p| p.kind == kind) {
        let size = SLIDE[0].load(Relaxed).max(1) as f32;
        let (x0, y0, bw, bh) = (s.s(fx), s.s(fy), s.s(fw), s.s(fh));
        // nearer than on the desktop; a bigger animal is shown bigger, but not so much that the frame cuts it
        let thin = kind as i32 == crate::pholcus::KIND;
        let z = if kind as i32 == crate::house::KIND || thin {
            NEAR[kind] * s.k /* drawn close up already */
        } else {
            NEAR[kind] * (62. / size).sqrt() * s.k
        };
        let (cx, cy) = middle(p, kind, if thin { crate::pholcus::CLOSE } else { size });
        s.blow(
            p,
            (x0, y0, bw, bh),
            (cx, cy),
            z,
            if hidden { 0.25 } else { 1. },
        );
    }
    if hidden {
        let t = say("сховано", "hidden");
        let w = s.long(1, t);
        s.text(264. - w / 2., 244., 1, PLAIN, t);
    }
}
/// has any of eight points a colour brighter than 60: asked at once, for most of the picture is empty or shadow
fn bright(eight: &[u8]) -> bool {
    eight
        .chunks_exact(4)
        .fold(0, |m, c| m.max(c[0]).max(c[1]).max(c[2]))
        > 60
}
/// the middle of the body, without the shadow and the empty room round it. It moves only when the animal has really moved, or the picture would tremble with every step of a leg
fn middle(p: &Seen, kind: usize, size: f32) -> (f32, f32) {
    // the widow on her thread sits in the middle of her picture; what is far above her is the thread
    let reach = if kind == 2 {
        (145. * size / 62.) as usize
    } else {
        p.h
    };
    let (top, end) = ((p.h / 2).saturating_sub(reach), (p.h / 2 + reach).min(p.h));
    let (mut l, mut r, mut t, mut b) = (p.w, 0, p.h, 0);
    for y in top..end {
        for (n, eight) in p.px[y * p.w * 4..(y + 1) * p.w * 4].chunks(32).enumerate() {
            if eight.len() == 32 && !bright(eight) {
                continue;
            }
            for (i, c) in eight.chunks_exact(4).enumerate() {
                if c[0].max(c[1]).max(c[2]) > 60 {
                    let x = n * 8 + i;
                    l = l.min(x);
                    r = r.max(x);
                    t = t.min(y);
                    b = b.max(y);
                }
            }
        }
    }
    let mut m = MIDDLE.lock().unwrap();
    if l > r {
        return (p.w as f32 / 2., p.h as f32 / 2.);
    }
    if std::env::var_os("BOX").is_some() {
        println!("box of {kind}: {} x {}", r - l, b - t);
    }
    let (x, y) = ((l + r + 1) as f32 / 2., (t + b + 1) as f32 / 2.);
    if m.0 != kind || (m.1 - x).abs() > size / 8. || (m.2 - y).abs() > size / 8. {
        *m = (kind, x, y);
    }
    (m.1, m.2)
}

fn paint(s: &mut Sheet<'_>) {
    let kind = KIND.load(Relaxed).clamp(0, 7) as usize;
    let house = kind as i32 == crate::house::KIND;
    // neither of the two has permissions, a cartoon of itself or, the thin one, anything under the letters to choose
    let thin = kind as i32 == crate::pholcus::KIND;
    let real_only = house || thin;
    let hidden = HIDE.load(Relaxed) == 1;
    let living = on(39);
    s.fill(0., 0., WIDE as f32, TALL as f32, NIGHT);
    // the left side: who it is
    let name = tr(WHO[kind]).split(':').next().unwrap().to_string();
    s.text(28., 20., 3, PLAIN, &name);
    let age = crate::mind::AGE.load(Relaxed);
    if living {
        let a = if age < 60 {
            say("живе в тебе недавно", "new here").to_string()
        } else {
            format!(
                "{} {} {}",
                say("живе в тебе", "with you for"),
                age / 60,
                say("год", "h")
            )
        };
        let w = s.long(0, &a);
        s.text(500. - w, 28., 0, DIM, &a);
    }
    portrait(s);
    if living {
        s.head(28., 462., say("довіра", "trust"));
        let t = crate::mind::TRUST.load(Relaxed);
        let full = (t.abs() as f32 / 100. * 30.).round() as i32;
        for i in 0..30 {
            let x = 104. + i as f32 * 11.;
            if i < full {
                s.fill(x, 460., 9., 18., if t < 0 { [190, 50, 44] } else { FIRE });
            } else {
                s.fill(x + 3., 468., 2., 2., LINE);
            }
        }
        let p = format!("{t}%");
        let w = s.long(0, &p);
        s.text(500. - w, 462., 0, PLAIN, &p);
        s.head(28., 490., say("зараз", "now"));
        let want = crate::mind::WANTS[crate::mind::WANT.load(Relaxed).clamp(0, 8) as usize];
        s.text(104., 490., 0, PLAIN, tr(want));
        /* by the trust, for it is about the trust; the settings have a reset of their own */
        let t = say("забути мене", "forget me");
        let w = s.long(0, t);
        let hot = s.spot(494. - w, 484., w + 12., 26., Does::Order(4));
        s.text(500. - w, 490., 0, if hot { [255, 90, 70] } else { DIM }, t);
    } else {
        s.head(28., 462., say("зараз", "now"));
        s.text(
            104.,
            462.,
            0,
            PLAIN,
            say("робить лише одне", "does one thing only"),
        );
        let t = say("хай живе сам", "let it live");
        s.word(104., 486., t, false, Does::Set(39));
    }
    s.fill(526., 28., 1., 474., LINE);
    // the right side: pages
    let x = 552.;
    let page = PAGE.load(Relaxed);
    let mut u = x;
    for (i, n) in [
        say("Характер", "Character"),
        say("Вигляд", "Look"),
        say("Довкола", "Around"),
        say("Танці", "Dances"),
    ]
    .iter()
    .enumerate()
    {
        let w = s.long(3, n);
        let hot = s.spot(u - 8., 14., w + 16., 40., Does::Page(i as i32));
        let on = page == i as i32;
        s.text(
            u,
            20.,
            3,
            if on {
                FIRE
            } else if hot {
                PLAIN
            } else {
                DIM
            },
            n,
        );
        if on {
            s.fill(u, 50., w, 2., FIRE);
        }
        u += w + 21.;
    }
    match page {
        0 => {
            // the house spider is only ever a real one, and nothing is up to permission: it is always afraid
            let y = if real_only {
                64.
            } else {
                s.head(x, 80., say("рухається", "moves"));
                s.words(
                    x,
                    100.,
                    &[
                        (say("як справжній", "like a real one").into(), 15),
                        (say("мультяшний", "like a cartoon").into(), 16),
                    ],
                )
            };
            s.head(x, y + 16., say("вдача", "temper"));
            let y = s.words(
                x,
                y + 36.,
                &set(
                    &[
                        say("свій", "its own"),
                        say("злий", "evil"),
                        say("добрий", "kind"),
                        say("боягуз", "coward"),
                        say("цікавий", "curious"),
                        say("клоун", "clown"),
                        say("сонько", "sleepyhead"),
                    ],
                    110,
                ),
            );
            let real = on(15);
            let mut may = set(
                &[
                    say("скрадатися за мишкою", "stalk the mouse"),
                    say("лякатися", "be frightened"),
                    say("танцювати", "dance"),
                    say("спати", "sleep"),
                ],
                80,
            );
            if real {
                may.remove(2);
            } // a real one does not dance
            let y = if real_only {
                y
            } else {
                s.head(x, y + 16., say("можна", "it may"));
                s.words(x, y + 36., &may)
            };
            // only the widows spin, so only they have this
            if kind == 1 || kind == 2 || house {
                s.head(x, y + 16., say("павутина", "cobweb"));
                let y = s.words(
                    x,
                    y + 36.,
                    &[
                        (say("немає", "none").into(), 143),
                        (say("ледь видна", "barely seen").into(), 140),
                        (say("помітна", "seen").into(), 141),
                        (say("яскрава", "bright").into(), 142),
                    ],
                );
                if !on(143) && !house {
                    s.word(
                        x,
                        y,
                        say("порвати, хай плете заново", "tear it, let her spin another"),
                        false,
                        Does::Order(6),
                    );
                }
            }
        }
        1 => {
            for (i, n) in [
                say("розмір", "size"),
                say("яскравість", "brightness"),
                say("видимість", "visibility"),
            ]
            .iter()
            .enumerate()
            {
                s.slider(i, [82., 145., 178.][i], n);
            }
            s.head(x, 112., say("літери", "letters"));
            let mut u = 668.;
            for (i, n) in [
                say("само", "by itself"),
                say("дрібні", "fine"),
                say("середні", "medium"),
                say("великі", "large"),
            ]
            .iter()
            .enumerate()
            {
                let id = 170 + i as u32;
                u += s.word(u, 112., n, on(id), Does::Set(id)) + 18.;
            }
            s.head(x, 208., say("колір", "colour"));
            let mut name = String::new();
            for (i, k) in crate::beast::SKINS.iter().enumerate() {
                let u = x + i as f32 * 44.;
                let on = on(50 + i as u32);
                let hot = s.spot(u - 6., 226., 42., 40., Does::Set(50 + i as u32));
                let c = if i == 0 { [150, 140, 134] } else { k.color() };
                s.text(u, 232., 3, c, "@#");
                if on {
                    s.fill(u, 260., 28., 2., FIRE);
                } else if hot {
                    s.fill(u, 260., 28., 1., DIM);
                }
                if hot || on && name.is_empty() {
                    name = tr(k.name).to_lowercase();
                }
            }
            s.text(x, 270., 0, PLAIN, &name);
            let y = if thin {
                294.
            } else {
                s.head(x, 308., say("під літерами", "behind the letters"));
                s.words(
                    x,
                    328.,
                    &[
                        (say("само", "by itself").into(), 24),
                        (say("нічого", "nothing").into(), 20),
                        (say("обведення", "outline").into(), 21),
                        (say("темне тіло", "dark body").into(), 22),
                        (say("кольорове тіло", "coloured body").into(), 23),
                    ],
                )
            };
            s.head(x, y + 14., say("ефекти", "effects"));
            s.words(
                x,
                y + 34.,
                &set(
                    &[
                        say("збирання з літер", "comes out of letters"),
                        say("перешкоди з переляку", "glitches of fright"),
                        say("слід на бігу", "trail when it runs"),
                    ],
                    120,
                )[..if real_only { 2 } else { 3 }],
            );
        }
        2 => {
            s.head(x, 80., say("муха", "fly"));
            s.word(
                x,
                100.,
                say("випустити муху", "let out a fly"),
                false,
                Does::Order(5),
            );
            s.words(
                x,
                132.,
                &[(
                    say("прилітають самі", "flies come by themselves").into(),
                    18,
                )],
            );
            s.head(x, 196., say("мишка", "mouse"));
            s.words(
                x,
                216.,
                &[(
                    if living {
                        say("біжить на подвійне клацання", "runs to a double click")
                    } else {
                        say("біжить на клацання", "runs to a click")
                    }
                    .into(),
                    19,
                )],
            );
            s.head(x, 280., say("мова", "language"));
            s.words(
                x,
                300.,
                &[
                    (tr(crate::sys::SYSTEM).into(), id_of(0)),
                    ("Українська".into(), id_of(2)),
                    ("English".into(), id_of(3)),
                ],
            );
            if crate::sys::SOUNDS {
                s.head(x, 374., say("звук", "sound"));
                s.words(
                    x,
                    394.,
                    &[
                        (say("вимкнено", "off").into(), 150),
                        (say("цифровий", "digital").into(), 151),
                        (say("натуральний", "natural").into(), 152),
                    ],
                );
                s.slider(3, 442., say("гучність", "volume"));
            }
        }
        _ if thin => {
            s.head(
                x,
                80.,
                say("хай робить лише одне", "one thing and nothing else"),
            );
            let y = s.words(
                x,
                100.,
                &[
                    (say("вихор", "whirls").into(), 37),
                    (say("тікає", "runs away").into(), 32),
                    (say("спить", "sleeps").into(), 33),
                    (say("гуляє", "walks about").into(), 34),
                ],
            );
            s.head(x, y + 16., say("повернути як було", "back to normal"));
            s.words(
                x,
                y + 36.,
                &[(say("живе сам", "lives by itself").into(), 39)],
            );
        }
        _ if house => {
            s.head(
                x,
                80.,
                say(
                    "танцює потайки, коли не дивляться",
                    "dances when nobody looks",
                ),
            );
            let y = s.words(
                x,
                100.,
                &[
                    (say("барабанить", "drums").into(), 163),
                    (say("тупцює колом", "treads round").into(), 164),
                    (say("гойдається", "sways").into(), 165),
                ],
            );
            s.head(
                x,
                y + 16.,
                say("хай робить лише одне", "one thing and nothing else"),
            );
            let y = s.words(
                x,
                y + 36.,
                &[
                    (say("скрадається", "stalks").into(), 31),
                    (say("тікає", "runs away").into(), 32),
                    (say("спить", "sleeps").into(), 33),
                    (say("гуляє", "walks about").into(), 34),
                ],
            );
            s.head(x, y + 16., say("повернути як було", "back to normal"));
            s.words(
                x,
                y + 36.,
                &[(say("живе сам", "lives by itself").into(), 39)],
            );
        }
        _ => {
            s.head(
                x,
                80.,
                say("хай робить лише одне", "one thing and nothing else"),
            );
            let hung = kind == 2;
            let real = hung && on(15); /* the one on a thread has dances of her own, and a real one only plucks */
            let mut own = set(
                &[
                    say("танець із фігурами", "dance with figures"),
                    say("паличник", "stick bug"),
                    say("крабовий рейв", "crab rave"),
                    say("мікрохвильовка", "microwave"),
                    say("кіт, що киває", "nodding cat"),
                    say("смерть як у кіно", "film death"),
                    say("махає лапкою", "waves"),
                    say("віджимається", "press-ups"),
                    say("трясеться на ногах", "shakes"),
                ],
                100,
            );
            if hung {
                // figures and the microwave of the common ones
                own = vec![own.swap_remove(0), own.swap_remove(3)];
                // the harp needs a cobweb, and there is none on macOS
                let harp = crate::sys::GUESTS;
                if real {
                    own.clear();
                    if harp {
                        own.push((say("смикає нитки", "plucks the silk").into(), 162));
                    }
                } else {
                    own.extend([
                        (say("йо-йо на нитці", "yo-yo on the thread").into(), 160),
                        (say("гойдалка", "swing").into(), 161),
                    ]);
                    if harp && !on(143) {
                        own.push((say("арфа на павутині", "harp on the cobweb").into(), 162));
                    }
                }
            }
            let y = s.words(x, 100., &own);
            let y = if real {
                y
            } else {
                s.words(
                    x,
                    y,
                    &[(say("усі танці поспіль", "all the dances").into(), 38)],
                )
            };
            s.head(x, y + 16., say("або", "or"));
            let y = s.words(
                x,
                y + 36.,
                &[
                    (say("скрадається", "stalks").into(), 31),
                    (say("тікає", "runs away").into(), 32),
                    (say("спить", "sleeps").into(), 33),
                    (say("гуляє", "walks about").into(), 34),
                    (say("лякає", "threatens").into(), 35),
                    (say("танцює й бігає", "dances and runs").into(), 36),
                ],
            );
            s.head(x, y + 16., say("повернути як було", "back to normal"));
            s.words(
                x,
                y + 36.,
                &[(say("живе сам", "lives by itself").into(), 39)],
            );
        }
    }
    // below: all of them, and the orders
    s.fill(28., 522., 924., 1., LINE);
    for i in 0..8usize {
        let u = 22. + i as f32 * 84.;
        let on = kind == i;
        let hot = s.spot(u, 526., 83., 106., Does::Set(40 + i as u32));
        let (fw, fh) = FACE;
        let k = s.k * 0.84;
        let (w, h) = ((fw as f32 * k) as usize, (fh as f32 * k) as usize);
        let (x0, y0) = (s.s(u + 42.) - w as i32 / 2, s.s(531.));
        s.lay(
            x0,
            y0,
            w,
            h,
            |x, y| {
                let (a, b) = (
                    (x as f32 / k).min(fw as f32 - 1.001),
                    (y as f32 / k).min(fh as f32 - 1.001),
                );
                let (p, q) = (a as usize, b as usize);
                let (f, g) = (a.fract(), b.fract());
                let get = |x: usize, y: usize, n: usize| {
                    FACES[((i * fh + y.min(fh - 1)) * fw + x.min(fw - 1)) * 4 + n] as f32
                };
                std::array::from_fn(|n| {
                    (get(p, q, n) * (1. - f) + get(p + 1, q, n) * f) * (1. - g)
                        + (get(p, q + 1, n) * (1. - f) + get(p + 1, q + 1, n) * f) * g
                })
            },
            if on || hot { 1. } else { 0.82 },
        );
        let t = short(i);
        let w = s.long(0, t);
        s.text(
            u + 42. - w / 2.,
            606.,
            0,
            if on {
                FIRE
            } else if hot {
                PLAIN
            } else {
                DIM
            },
            t,
        );
        if on {
            s.fill(u + 42. - w / 2., 625., w, 2., FIRE);
        }
    }
    let kind_ = [
        (
            if hidden {
                say("показати", "show")
            } else {
                say("сховати", "hide")
            },
            2,
            540.,
        ),
        (
            say("скинути налаштування павука", "reset the spider's settings"),
            7,
            570.,
        ),
        (say("вимкнути", "quit"), 3, 600.),
    ];
    for (t, id, y) in kind_ {
        let w = s.long(1, t);
        let hot = s.spot(946. - w, y - 5., w + 12., 27., Does::Order(id));
        s.text(
            952. - w,
            y,
            1,
            if hot {
                if id == 2 {
                    [255; 3]
                } else {
                    [255, 90, 70]
                }
            } else {
                DIM
            },
            t,
        );
    }
}
/// the scale of the window: that of the screen, but all of it must fit
pub fn scale(dots: u32, screen: i32) -> f32 {
    (dots as f32 / 96.)
        .min((screen as f32 - 110.) / TALL as f32)
        .max(0.8)
}
pub fn title() -> &'static str {
    say("Павуки", "Spiders")
}
/// the value of the slider i when the mouse is at x of the window
fn slide(i: usize, x: i32, k: f32) {
    let (a, b) = ends(i, KIND.load(Relaxed));
    let q = ((x as f32 / k - 676.) / 220.).clamp(0., 1.);
    let v = a as f32 + q * (b - a) as f32;
    let small = [crate::house::KIND, crate::pholcus::KIND].contains(&KIND.load(Relaxed));
    let step = if i == 0 && small {
        1.
    } else if i == 0 {
        4.
    } else {
        5.
    };
    let v = if q <= 0. {
        a
    } else if q >= 1. {
        b
    } else {
        (a as f32 + ((v - a as f32) / step).round() * step) as i32
    };
    SLIDE[i].store(v.clamp(a, b), Relaxed);
}
/// what a press asks of the system
#[derive(PartialEq, Debug)]
pub enum Press {
    /// the window is to be drawn anew
    Done,
    Order(u32),
    /// a slider is held: the mouse is to be followed beyond the window
    Held,
}
fn under(spots: &[Spot], x: i32, y: i32) -> Option<usize> {
    spots
        .iter()
        .rposition(|s| x >= s.r.l && x < s.r.r && y >= s.r.t && y < s.r.b)
}
pub fn press(x: i32, y: i32, k: f32) -> Press {
    MX.store(x, Relaxed);
    MY.store(y, Relaxed);
    FULL.store(true, Relaxed);
    let does = {
        let spots = SPOTS.lock().unwrap();
        under(&spots, x, y).map(|i| spots[i].does)
    };
    match does {
        Some(Does::Set(id)) => turn(id),
        Some(Does::Page(p)) => PAGE.store(p, Relaxed),
        Some(Does::Order(o)) => return Press::Order(o),
        Some(Does::Back(i)) => {
            SLIDE[i].store(crate::keep::fresh(i), Relaxed);
            keep();
        }
        Some(Does::Slide(i)) => {
            DRAG.store(i as i32, Relaxed);
            slide(i, x, k);
            return Press::Held;
        }
        None => {}
    }
    Press::Done
}
/// the mouse is let go; true if a slider was held: its value is saved
pub fn release() -> bool {
    let held = DRAG.swap(-1, Relaxed) >= 0;
    if held {
        keep();
        FULL.store(true, Relaxed);
    }
    held
}
/// the mouse is no longer followed
pub fn lose() {
    DRAG.store(-1, Relaxed);
}
/// the mouse moves over the window: is it over something to press, and is the window to be drawn anew
pub fn moved(x: i32, y: i32, k: f32) -> (bool, bool) {
    MX.store(x, Relaxed);
    MY.store(y, Relaxed);
    let d = DRAG.load(Relaxed);
    if d >= 0 {
        slide(d as usize, x, k);
    }
    let over = under(&SPOTS.lock().unwrap(), x, y).map_or(-1, |i| i as i32);
    let anew = HOVER.swap(over, Relaxed) != over || d >= 0;
    if anew {
        FULL.store(true, Relaxed);
    }
    (over >= 0, anew)
}
pub fn left() -> bool {
    MX.store(-1, Relaxed);
    let anew = HOVER.swap(-1, Relaxed) >= 0;
    if anew {
        FULL.store(true, Relaxed);
    }
    anew
}
/// a second click right after the first: on a slider it takes it back to what a first start has, anywhere else it is one more press
pub fn twice(x: i32, y: i32, k: f32) -> Press {
    let does = {
        let spots = SPOTS.lock().unwrap();
        under(&spots, x, y).map(|i| spots[i].does)
    };
    match does {
        Some(Does::Slide(i)) => {
            MX.store(x, Relaxed);
            MY.store(y, Relaxed);
            FULL.store(true, Relaxed);
            SLIDE[i].store(crate::keep::fresh(i), Relaxed);
            keep();
            Press::Done
        }
        _ => press(x, y, k),
    }
}
/// what is written in the window and can change by itself, without a press in it
fn state() -> u64 {
    use std::hash::{Hash, Hasher};
    let mut s = std::collections::hash_map::DefaultHasher::new();
    (
        KIND.load(Relaxed),
        HIDE.load(Relaxed),
        on(39),
        crate::mind::TRUST.load(Relaxed),
        crate::mind::WANT.load(Relaxed),
        crate::mind::AGE.load(Relaxed) / 60,
        LANG.load(Relaxed),
        speaks_ukrainian(),
    )
        .hash(&mut s);
    s.finish()
}
#[derive(PartialEq, Debug)]
pub enum Tick {
    Nothing,
    Whole,
    Portrait,
}
/// asked a dozen times a second: what of the window has changed by itself
pub fn tick() -> Tick {
    let now = state();
    if STATE.swap(now, Relaxed) != now {
        FULL.store(true, Relaxed);
        Tick::Whole
    } else if SHOWN.load(Relaxed) != FRAME.load(Relaxed) {
        Tick::Portrait
    } else {
        Tick::Nothing
    }
}
/// the part of the window that the portrait takes
pub fn frame(k: f32) -> R {
    let [x, y, w, h] = FRAMED;
    R {
        l: (x * k).round() as i32,
        t: (y * k).round() as i32,
        r: ((x + w) * k).round() as i32,
        b: ((y + h) * k).round() as i32,
    }
}
/// all of the window has to be drawn anew
pub fn spoil() {
    FULL.store(true, Relaxed);
}
/// draws into the pen what has changed: all of it, or only the portrait
pub fn draw(pen: &mut dyn Pen, k: f32) {
    SHOWN.store(FRAME.load(Relaxed), Relaxed);
    PAINTED.fetch_add(1, Relaxed);
    let mut s = Sheet::new(pen, k);
    if FULL.swap(false, Relaxed) {
        WHOLE.fetch_add(1, Relaxed);
        paint(&mut s);
        *SPOTS.lock().unwrap() = s.spots;
    } else {
        portrait(&mut s);
    }
}
pub fn opened() {
    OPEN.store(true, Relaxed);
    MX.store(-1, Relaxed);
    HOVER.store(-1, Relaxed);
    FULL.store(true, Relaxed);
}
pub fn closed() {
    OPEN.store(false, Relaxed);
    *SEEN.lock().unwrap() = None;
}
/// for the checks: a page drawn whole, and the places to press on it
pub fn page(pen: &mut dyn Pen, k: f32, page: i32) -> Vec<Spot> {
    PAGE.store(page, Relaxed);
    let mut s = Sheet::new(pen, k);
    paint(&mut s);
    s.spots
}
/// for the checks: the places of that page are the ones a press goes to
pub fn turn_to(page: i32, spots: &[Spot]) {
    PAGE.store(page, Relaxed);
    *SPOTS.lock().unwrap() = spots.to_vec();
}
/// the animal as it was drawn last, cut out for the window; its rows come with the lower one first
pub fn mirror(kind: usize, px: &[u8], w: usize, h: usize, mid: Option<usize>, side: usize) {
    let t = side.min(h);
    let top = mid.map_or((h - t) / 2, |m| m.saturating_sub(t / 2).min(h - t));
    let mut o = std::mem::take(&mut *SPARE.lock().unwrap());
    o.resize(w * t * 4, 0);
    for y in 0..t {
        let from = (h - 1 - (y + top)) * w * 4;
        o[y * w * 4..(y + 1) * w * 4].copy_from_slice(&px[from..from + w * 4]);
    }
    see(Seen {
        w,
        h: t,
        px: o,
        kind,
    });
}
/// for a check with the real window: is it open, how often has it been drawn, does it get the animal
pub fn told() -> String {
    format!(
        "settings open {}, painted {} times ({} of them whole), the animal {:?}",
        OPEN.load(Relaxed),
        PAINTED.load(Relaxed),
        WHOLE.load(Relaxed),
        SEEN.lock()
            .unwrap()
            .as_ref()
            .map(|s| (s.w, s.h, s.px.iter().filter(|v| **v > 60).count()))
    )
}
