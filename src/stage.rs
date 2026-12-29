// Light, letters and the camera: from a skeleton to a picture made of characters.
use crate::{beast::*, gl::*, math::*};
macro_rules! glsl {
    ($n:literal) => {
        include_str!(concat!("../data/", $n, ".glsl"))
    };
}
const TRI: u32 = 4;
const STRIP: u32 = 5;
pub struct Stage {
    g: Gl,
    limb: Prog,
    ball: Prog,
    hair: Prog,
    floor: Prog,
    pick: Prog,
    show: Prog,
    veil: Prog,
    /// the programs belong to another stage and are not deleted with this one
    borrowed: bool,
    va: [u32; 4],
    vb: [u32; 3],
    quad: u32,
    hairs: i32,
    shape: u32,
    font: u32,
    fonts: Vec<Vec<u8>>,
    tex: Vec<u32>,
    fbo: Vec<(u32, u32)>,
    turn: usize,
    old: (i32, i32),
    pub cw: i32,
    cols: i32,
    rows: i32,
    pub unit: f32,
    full: (f32, f32),
    pub cell0: (i32, i32),
    o: V,
    f: V,
    x: V,
    y: V,
    k: f32,
    pos: V,
    tap: V,
    t: f32,
    picture: (u32, u32),
    lit: f32,
    mid: f32,
    /** dark letters on a light wall or light ones on a dark: asked for and now; it turns only past a margin, and by degrees */
    flip: [f32; 2],
    /** how light the wall really is (lit saturates early): asked for, half way there, now */
    wall: [f32; 3],
    pub day: f32,
    hangs: bool,
    gloss: bool,
    post: [u32; 2],
    /// the last pictures could not be read back: the context is in trouble
    #[cfg(windows)]
    pub deaf: u8,
    sent: Option<(i32, i32)>,
    odd: usize,
    here: (V, f32, f32),
    pub bright: f32,
    pub clear: f32,
    pub skin: usize,
    /** a thin one drawn in bare letters like the others: for its close portrait */
    pub plain: bool,
    /** bad signal: 1 when frightened, more when it appears */
    pub torn: f32,
    /** does it leave letters behind when it runs */
    pub noisy: bool,
    aged: f32,
    pub speed: f32,
    worn: usize,
    fur: Vec<[f32; 11]>,
    /** where the picture from earlier() has anything: left, top, right, bottom in places of the window */
    pub ink: (usize, usize, usize, usize),
    reach: f32,
    left: [i32; 2],
    cut: i32,
    pub lean: Option<f32>,
    /** its body is filled with its own colour under the letters */
    pub solid: bool,
    /** how wide the canvas is, in units: all the legs must fit */
    span: f32,
    /// Animal::tiny
    tiny: u8,
}
impl Stage {
    /// part: how much of the fur to grow
    pub fn new(g: Gl, kind: &dyn Animal, part: usize) -> Stage {
        let p = |n, v, f| g.program(n, v, f);
        let full = glsl!("full");
        let programs = [
            p("limb", glsl!("limb_v"), glsl!("limb_f")),
            p("ball", glsl!("ball_v"), glsl!("ball_f")),
            p("hair", glsl!("hair_v"), glsl!("hair_f")),
            p("floor", full, glsl!("floor")),
            p("pick", full, glsl!("pick")),
            p("show", full, glsl!("show")),
            p("veil", full, glsl!("veil")),
        ];
        Stage::with(g, programs, kind, part)
    }
    /// another view of an animal beside the first one. The programs of the card are the same:
    /// to build them takes almost a second, and the screen stood still for it.
    /// It must not outlive the stage they belong to
    pub fn beside(&self, kind: &dyn Animal) -> Stage {
        let programs = [
            self.limb, self.ball, self.hair, self.floor, self.pick, self.show, self.veil,
        ];
        let mut s = Stage::with(self.g.clone(), programs, kind, 2);
        s.borrowed = true;
        s
    }
    fn with(g: Gl, programs: [Prog; 7], kind: &dyn Animal, part: usize) -> Stage {
        let [limb, ball, hair, floor, pick, show, veil] = programs;
        unsafe {
            let (mut va, mut vb, mut quad) = ([0; 4], [0; 3], 0);
            (g.GenVertexArrays)(4, va.as_mut_ptr());
            (g.GenBuffers)(3, vb.as_mut_ptr());
            (g.GenBuffers)(1, &mut quad);
            g.fill(quad, &[0f32, 0., 1., 0., 0., 1., 1., 1.], 0x88E4);
            let fur: Vec<_> = kind.fur().into_iter().step_by(part).collect();
            g.fill(vb[2], &fur, 0x88E4);
            let q = [("q", 2)];
            (g.BindVertexArray)(va[0]);
            g.feed(&limb, quad, &q, 0);
            g.feed(&limb, vb[0], &[("a", 4), ("b", 4), ("ca", 3), ("cb", 3)], 1);
            (g.BindVertexArray)(va[1]);
            g.feed(&ball, quad, &q, 0);
            g.feed(
                &ball,
                vb[1],
                &[
                    ("at", 3),
                    ("size", 3),
                    ("a0", 3),
                    ("a1", 3),
                    ("a2", 3),
                    ("col", 3),
                    ("kind", 1),
                ],
                1,
            );
            (g.BindVertexArray)(va[2]);
            g.feed(&hair, quad, &q, 0);
            g.feed(&hair, vb[2], &[("s0", 4), ("s1", 4), ("hc", 3)], 1);
            let shape = g.tex(
                6,
                95,
                0x8814,
                0x1908,
                0x1406,
                include_bytes!("../data/shape.bin").as_ptr(),
            );
            let fonts = vec![
                include_bytes!("../data/font2.bin").to_vec(),
                include_bytes!("../data/font3.bin").to_vec(),
                include_bytes!("../data/font4.bin").to_vec(),
                include_bytes!("../data/font5.bin").to_vec(),
                include_bytes!("../data/font6.bin").to_vec(),
                include_bytes!("../data/font7.bin").to_vec(),
                include_bytes!("../data/font8.bin").to_vec(),
            ];
            let z = V(0., 0., 0.);
            Stage {
                g,
                limb,
                ball,
                hair,
                floor,
                pick,
                show,
                veil,
                borrowed: false,
                va,
                vb,
                quad,
                hairs: fur.len() as i32,
                shape,
                font: 0,
                fonts,
                tex: vec![],
                fbo: vec![],
                turn: 0,
                old: (0, 0),
                cw: 5,
                cols: 0,
                rows: 0,
                unit: 0.,
                full: (0., 0.),
                cell0: (0, 0),
                o: z,
                f: z,
                x: z,
                y: z,
                k: 1.,
                pos: z,
                tap: V(0., 0., -99.),
                t: 0.,
                picture: (0, 0),
                lit: 0.,
                mid: 0.,
                flip: [-1.; 2],
                wall: [-1.; 3],
                day: -1.,
                lean: None,
                plain: false,
                solid: kind.solid(),
                hangs: kind.hangs(),
                gloss: kind.glossy(),
                post: [0; 2],
                #[cfg(windows)]
                deaf: 0,
                sent: None,
                odd: 0,
                here: (z, 0., 0.),
                bright: 1.,
                clear: 1.,
                skin: 0,
                torn: 0.,
                noisy: true,
                aged: 0.,
                speed: 0.,
                worn: 0,
                fur,
                ink: (0, 0, 0, 0),
                reach: 0.,
                left: [0; 2],
                cut: 0,
                span: kind.span(),
                tiny: kind.tiny(),
            }
        }
    }
    /// the size of the picture in pixels: a letter is twice as high as wide
    pub fn sheet(&self) -> (i32, i32) {
        (self.cols * self.cw, self.rows * self.cw * 2)
    }
    /// w, h: the whole place in pixels. unit > 0: over the desktop, so many pixels in one unit, and only a small canvas round the animal is drawn
    /// the canvas goes to the animal at once: it has been set down elsewhere
    /// the picture is centred on the animal: a scene that only shows one and does not make it live
    /// must ask for this itself, or it shows an empty corner of the screen
    pub fn follow(&mut self, bp: V) {
        if self.unit > 0. {
            let s = self.sub();
            let q = self.k / 34.5;
            let (x, y) = (s.0 / 2. + bp.dot(self.x) * q, s.1 / 2. - bp.dot(self.y) * q);
            self.here = (bp, x, y);
            self.cell0 = (
                (x / 3.).round() as i32 - self.cols / 2,
                if self.hangs {
                    0
                } else {
                    (y / 6.).round() as i32 - self.rows / 2
                },
            );
        }
    }
    pub fn jump(&mut self, b: &dyn Animal) {
        self.pos = b.place();
    }
    pub fn size(&mut self, w: i32, h: i32, cw: i32, unit: f32) {
        unsafe {
            self.cw = cw;
            self.unit = unit;
            self.full = (w as f32, h as f32);
            if unit > 0. {
                self.cols = (unit * self.span / cw as f32).ceil() as i32;
                self.rows = if self.hangs {
                    h / cw / 2 + 1
                } else {
                    (unit * self.span / cw as f32 / 2.).ceil() as i32
                };
            } else {
                self.cols = (w / cw).max(8);
                self.rows = (h / cw / 2).max(6);
            }
            self.free_canvas();
            let g = &self.g;
            self.font = g.tex(
                cw * 95,
                cw * 2,
                0x8229,
                0x1903,
                0x1401,
                self.fonts[(cw - 2) as usize].as_ptr(),
            );
            let (sw, sh) = (self.cols * 3, self.rows * 6);
            let (w, h) = self.sheet();
            let null = std::ptr::null();
            for (a, b, fmt, c, d) in [
                (sw, sh, 0x881A, 0x1908, true),
                (sw, sh, 0x822D, 0x1903, false),
                // only the picture in a window has a floor: over the desktop this one is never touched
                (
                    if unit > 0. { 1 } else { sw },
                    if unit > 0. { 1 } else { sh },
                    0x881A,
                    0x1908,
                    false,
                ),
                (self.cols, self.rows, 0x881A, 0x1908, false),
                (self.cols, self.rows, 0x881A, 0x1908, false),
                (w, h, 0x8058, 0x1908, false),
            ] {
                let t = g.tex(a, b, fmt, c, 0x1406, null);
                self.tex.push(t);
                self.fbo
                    .push(g.target(t, if d { Some((a, b)) } else { None }));
                (g.ClearColor)(0., 0., 0., 0.);
                (g.Clear)(0x4000);
            }
            self.picture = self.fbo[5];
            self.sent = None;
            (self.reach, self.left, self.cut) = (0., [0; 2], 0);
            if self.post[0] == 0 {
                (g.GenBuffers)(2, self.post.as_mut_ptr());
            }
            for p in self.post {
                (g.BindBuffer)(0x88EB, p);
                (g.BufferData)(
                    0x88EB,
                    (self.cols * self.rows * cw * cw * 8) as isize,
                    null as _,
                    0x88E1,
                );
            }
            (g.BindBuffer)(0x88EB, 0);
        }
    }
    /// what size() makes anew
    fn free_canvas(&mut self) {
        let g = &self.g;
        unsafe {
            if self.font != 0 {
                (g.DeleteTextures)(1, &self.font);
                self.font = 0;
            }
            for t in self.tex.drain(..) {
                (g.DeleteTextures)(1, &t);
            }
            for (f, r) in self.fbo.drain(..) {
                (g.DeleteFramebuffers)(1, &f);
                if r != 0 {
                    (g.DeleteRenderbuffers)(1, &r);
                }
            }
        }
    }
    /// for another animal, and the rest as if just made; how light it is behind stays. size() must follow: the canvas of
    /// another kind may be of another width
    pub fn change(&mut self, kind: &dyn Animal, part: usize) {
        self.fur = kind.fur().into_iter().step_by(part).collect();
        self.g.fill(self.vb[2], &self.fur, 0x88E4);
        self.hairs = self.fur.len() as i32;
        self.worn = 0;
        (self.hangs, self.gloss, self.span) = (kind.hangs(), kind.glossy(), kind.span());
        self.tiny = kind.tiny();
        self.solid = kind.solid();
        let z = V(0., 0., 0.);
        (self.pos, self.tap) = (z, V(0., 0., -99.));
        (self.t, self.aged, self.speed, self.torn) = (0., 0., 0., 0.);
        (self.turn, self.odd, self.old, self.cell0) = (0, 0, (0, 0), (0, 0));
        self.here = (z, 0., 0.);
        self.ink = (0, 0, 0, 0);
    }
    fn sub(&self) -> (f32, f32) {
        (
            self.full.0 / self.cw as f32 * 3.,
            self.full.1 / self.cw as f32 * 3.,
        )
    }
    pub fn camera(&mut self) {
        let t = self.t;
        let s = self.sub();
        if self.unit > 0. {
            /* 18 degrees off straight down: the legs stand apart, the body keeps its depth */
            self.o = V(0., -10.655, 32.792);
            if let Some(d) = self.lean {
                let d = d
                    .max(0.5 /* straight down the camera has no up */)
                    .to_radians();
                self.o = V(0., -34.48 * d.sin(), 34.48 * d.cos());
            }
            self.f = (self.o * -1.).unit();
            self.k = self.unit / self.cw as f32 * 3. * 34.5;
        } else {
            let g = V(self.pos.0 * 0.75, self.pos.1 * 0.75, 0.34);
            self.o = g + V(
                -1.5 + 0.30 * (t * 0.13).sin(),
                -6.4,
                4.3 + 0.15 * (t * 0.09).sin(),
            );
            self.f = (g - self.o).unit();
            self.k = (s.1 * 1.62).min(s.0 * 1.1);
        }
        self.x = self.f.cross(V(0., 0., 1.)).unit();
        self.y = self.x.cross(self.f);
    }
    /// a pixel of the whole place -> a point of the ground
    pub fn ground(&self, x: f32, y: f32) -> Option<V> {
        let s = self.sub();
        if self.unit > 0. {
            let p = self.x * ((x - self.full.0 / 2.) / self.unit)
                - self.y * ((y - self.full.1 / 2.) / self.unit);
            let p = p - self.f * (p.2 / self.f.2);
            return Some(V(p.0, p.1, 0.));
        }
        let q = 3. / self.cw as f32;
        let d = self.x * ((x * q - s.0 / 2.) / self.k) - self.y * ((y * q - s.1 / 2.) / self.k)
            + self.f;
        if d.2 > -0.03 {
            None
        } else {
            let p = self.o + d * (-self.o.2 / d.2);
            Some(V(p.0, p.1, 0.))
        }
    }
    /// the small are quicker on their legs, or a tiny one would take minutes to cross the screen
    pub fn brisk(&self) -> f32 {
        if self.unit > 0. {
            (42. / self.unit).max(1.).powf(0.55)
        } else {
            1.
        }
    }
    pub fn step(&mut self, b: &mut dyn Animal, dt: f32, click: Option<(f32, f32)>) {
        self.t += dt;
        self.camera();
        if self.day >= 0. {
            self.mid += (self.lit - self.mid) * ez(dt, 7.);
            self.day += (self.mid - self.day) * ez(dt, 7.);
            self.wall[1] += (self.wall[0] - self.wall[1]) * ez(dt, 7.);
            self.wall[2] += (self.wall[1] - self.wall[2]) * ez(dt, 7.);
            if self.flip[1] >= 0. {
                self.flip[1] += (self.flip[0] - self.flip[1]) * ez(dt, 9.);
            }
        } // twice, so that it also begins softly
        let (u, w) = (self.unit, self.full);
        let mut at = click.and_then(|c| self.world(c.0, c.1));
        if self.hangs {
            b.room(
                V(-w.0 / 2. / u, -w.1 / 2. / u, 0.),
                V(w.0 / 2. / u, w.1 / 2. / u, 0.),
            );
        } else if self.unit > 0. {
            if let (Some(p), Some(q)) = (
                self.ground(w.0 * 0.12, w.1 * 0.85),
                self.ground(w.0 * 0.88, w.1 * 0.2),
            ) {
                b.room(V(p.0, p.1, 0.), V(-p.0, q.1, 0.));
            }
        } else if at.map_or(false, |p| p.len() > 7.) {
            at = None;
        }
        if let Some(p) = at {
            self.tap = V(p.0, p.1, self.t);
        }
        let from = b.place();
        b.tempo(self.brisk());
        b.step(dt * self.brisk(), at);
        let bp = b.place();
        self.aged += dt;
        self.torn = (self.torn - dt * 1.7).max(0.);
        self.speed += ((bp - from).len() / dt.max(1e-3) - self.speed) * ez(dt, 9.);
        self.pos = self.pos + (bp - self.pos) * ez(dt, 1.1);
        self.follow(bp);
    }
    unsafe fn eye(&self, p: &Prog, shade: i32) {
        let g = &self.g;
        (g.UseProgram)(p.0);
        let c = if self.unit > 0. {
            (
                self.here.1 - self.cell0.0 as f32 * 3.,
                self.here.2 - self.cell0.1 as f32 * 6.,
            )
        } else {
            ((self.cols * 3) as f32 / 2., (self.rows * 6) as f32 / 2.)
        };
        let from = if self.unit > 0. {
            self.here.0 - self.f * 34.5
        } else {
            self.o
        }; // over the desktop the eye goes with the animal: it is seen the same way in every corner
        let n = self.f * -1.;
        let (l, back, plane) = if self.hangs {
            (
                (self.x * -0.45 + self.y * 0.62 + n * 0.62).unit(),
                (self.x * 0.8 + self.y * 0.35 + n * 0.05).unit(),
                (n, -1.6),
            )
        } else {
            (
                V(-0.62, 0.30, 0.86).unit(),
                V(0.75, 0.65, 0.35).unit(),
                (V(0., 0., 1.), 0.),
            )
        };
        (g.Uniform4f)(g.at(p, "G"), plane.0 .0, plane.0 .1, plane.0 .2, plane.1);
        (g.Uniform3f)(g.at(p, "Back"), back.0, back.1, back.2);
        (g.Uniform1f)(g.at(p, "gloss"), self.gloss as i32 as f32);
        for (n, v) in [
            ("O", from),
            ("F", self.f),
            ("X", self.x),
            ("Y", self.y),
            ("L", l),
        ] {
            (g.Uniform3f)(g.at(p, n), v.0, v.1, v.2);
        }
        (g.Uniform2f)(g.at(p, "R"), (self.cols * 3) as f32, (self.rows * 6) as f32);
        (g.Uniform2f)(g.at(p, "Ce"), c.0, c.1);
        (g.Uniform1f)(g.at(p, "K"), self.k);
        (g.Uniform1f)(g.at(p, "T"), self.t);
        (g.Uniform1i)(g.at(p, "shade"), shade);
        let k = &SKINS[self.skin];
        for (n, v) in [("Edge", k.edge), ("Sign", k.sign)] {
            (g.Uniform3f)(g.at(p, n), v[0], v[1], v[2]);
        }
    }
    unsafe fn bind(&self, p: &Prog, t: &[(&'static str, u32)]) {
        let g = &self.g;
        for (i, (n, t)) in t.iter().enumerate() {
            (g.ActiveTexture)(0x84C0 + i as u32);
            (g.BindTexture)(0x0DE1, *t);
            (g.Uniform1i)(g.at(p, n), i as i32);
        }
    }
    /// into: 0 = the window itself, else the picture that pixels() reads; back: 0 bare letters, 1 thin edge, 2 dark body
    pub fn draw(
        &mut self,
        b: &dyn Animal,
        back: i32,
        offset: (i32, i32),
        window: Option<(i32, i32)>,
    ) {
        unsafe {
            let under = back; /* what was chosen as "behind the letters": the thin one heeds it in its own way */
            let back = if b.thin() && self.unit > 0. && !self.plain {
                5
            } else {
                back
            };
            let skin = &SKINS[self.skin];
            if self.worn != self.skin {
                self.worn = self.skin;
                let mut f = self.fur.clone();
                for h in &mut f {
                    let c = skin.on([h[8], h[9], h[10]], true);
                    h[8..].copy_from_slice(&c);
                }
                self.g.fill(self.vb[2], &f, 0x88E4);
            }
            let mut limbs: Vec<Limb> = b
                .limbs()
                .iter()
                .map(|l| {
                    let k = if skin.golden(l.ca) {
                        1.3 /* so thin a joint would not show its gold */
                    } else {
                        1.
                    };
                    Limb {
                        ra: l.ra * k,
                        rb: l.rb * k,
                        ca: skin.on(l.ca, false),
                        cb: skin.on(l.cb, false),
                        ..*l
                    }
                })
                .collect();
            let mut balls: Vec<Ball> = b
                .balls()
                .iter()
                .map(|l| Ball {
                    col: if l.kind == 2. || l.kind == 13. || l.kind == 7. || l.kind == 8. {
                        l.col
                    } else {
                        skin.on(l.col, false)
                    },
                    ..*l
                })
                .collect();
            /* under 42 pixels in a unit a heavy spider runs into one dark lump: the drawing alone is opened up, more and more down to 24; the animal itself stays as it was */
            let m = if self.unit > 0. && self.tiny > 0 {
                smooth(((42. - self.unit) / 18.).clamp(0., 1.))
            } else {
                0.
            }; /* legs thinner and set wider, less body, warmer knees and bigger eyes, all by m */
            let (thin, wide, edge, lift, knee, eye, trim, fur) =
                (0.33, 0.36, 1.0, 0.12, 1.0, 0.35, 0.26, 1.0);
            if m > 0. {
                let c = b.balls()[0].at; /* only the knees go wide: the claws stay where they really stand, or planted feet would slide as it walks */
                let out = |p: V, joint: usize| {
                    let k = 1. + wide * m * [1., 1.2, 1.35, 1.0, 0.45, 0.][joint];
                    V(c.0 + (p.0 - c.0) * k, c.1 + (p.1 - c.1) * k, p.2)
                };
                for (i, l) in limbs.iter_mut().enumerate() {
                    if i < 40 {
                        l.a = out(l.a, i % 5);
                        l.b = out(l.b, i % 5 + 1);
                    }
                    l.ra *= 1. - thin * m;
                    l.rb *= 1. - thin * m;
                    if self.tiny == 1 && i < 40 {
                        let j = i % 5;
                        let warm: C = [1.0, 0.55, 0.18];
                        let mix = |a: C, k: f32| -> C {
                            std::array::from_fn(|q| a[q] + (warm[q] - a[q]) * k)
                        };
                        if j == 1 {
                            l.cb = mix(l.cb, knee * m);
                        }
                        if j == 2 {
                            l.ca = mix(l.ca, knee * m);
                            l.cb = mix(l.cb, 0.45 * knee * m);
                        }
                    }
                }
                for l in balls.iter_mut() {
                    if l.kind == 7. {
                        l.half = l.half * (1. + eye * m);
                    } else if l.kind != 2. && l.kind != 13. {
                        l.half = l.half * (1. - trim * m * if l.kind == 9. { 0. } else { 1. });
                    }
                }
            }
            let g = &self.g;
            let (sw, sh) = (self.cols * 3, self.rows * 6);
            let desk = self.unit > 0.;
            g.fill(self.vb[0], &limbs, 0x88E0);
            g.fill(self.vb[1], &balls, 0x88E0);
            (g.Disable)(0x0BE2);
            (g.Viewport)(0, 0, sw, sh);
            (g.ClearColor)(0., 0., 0., 0.);
            for (f, shade) in [(1, 1), (0, 0)] {
                (g.BindFramebuffer)(0x8D40, self.fbo[f].0);
                (g.Clear)(0x4100);
                if shade == 1 {
                    (g.Disable)(0x0B71)
                } else {
                    (g.Enable)(0x0B71)
                }
                self.eye(&self.limb, shade);
                (g.BindVertexArray)(self.va[0]);
                (g.DrawArraysInstanced)(STRIP, 0, 4, b.limbs().len() as i32);
                self.eye(&self.ball, shade);
                (g.Uniform1f)(g.at(&self.ball, "mark"), if back == 5 { 2. } else { 0. });
                (g.BindVertexArray)(self.va[1]);
                (g.DrawArraysInstanced)(STRIP, 0, 4, b.balls().len() as i32);
            }
            self.eye(&self.hair, 0);
            let h = &self.hair;
            (g.Uniform1f)(g.at(h, "bare_"), fur * m);
            let lim =
                |f: fn(&Limb) -> [f32; 4]| -> Vec<f32> { b.limbs().iter().flat_map(f).collect() };
            let n = b.limbs().len() as i32;
            (g.Uniform4fv)(
                g.at(h, "La"),
                n,
                lim(|l| [l.a.0, l.a.1, l.a.2, l.ra]).as_ptr(),
            );
            (g.Uniform4fv)(
                g.at(h, "Lb"),
                n,
                lim(|l| [l.b.0, l.b.1, l.b.2, l.rb]).as_ptr(),
            );
            let c: Vec<C> = limbs.iter().map(|l| l.ca).collect();
            (g.Uniform3fv)(g.at(h, "Lc"), n, c.as_ptr() as _);
            let c: Vec<C> = limbs.iter().map(|l| l.cb).collect();
            (g.Uniform3fv)(g.at(h, "Ld"), n, c.as_ptr() as _);
            let n = b.balls().len() as i32;
            let c: Vec<V> = b.balls().iter().map(|l| l.at).collect();
            (g.Uniform3fv)(g.at(h, "Bp"), n, c.as_ptr() as _);
            let c: Vec<V> = b.balls().iter().map(|l| l.half).collect();
            (g.Uniform3fv)(g.at(h, "Bs"), n, c.as_ptr() as _);
            let c: Vec<M> = b.balls().iter().map(|l| l.m).collect();
            (g.UniformMatrix3fv)(g.at(h, "Bm"), n, 0, c.as_ptr() as _);
            (g.BindVertexArray)(self.va[2]);
            (g.DrawArraysInstanced)(STRIP, 0, 4, self.hairs);
            (g.Disable)(0x0B71);
            (g.BindVertexArray)(self.va[3]);
            let mut tone = self.tex[0];
            if !desk {
                tone = self.tex[2];
                let p = &self.floor;
                (g.BindFramebuffer)(0x8D40, self.fbo[2].0);
                self.eye(p, 0);
                (g.Uniform4f)(g.at(p, "tap"), self.tap.0, self.tap.1, self.tap.2, 0.);
                (g.Uniform2f)(g.at(p, "lamp"), self.pos.0 * 0.8, self.pos.1 * 0.8);
                (g.Uniform1f)(g.at(p, "bare"), 0.);
                self.bind(p, &[("beast", self.tex[0]), ("dark", self.tex[1])]);
                (g.DrawArrays)(TRI, 0, 3);
            }
            let (now, was) = (3 + self.turn, 4 - self.turn);
            let p = &self.pick;
            (g.BindFramebuffer)(0x8D40, self.fbo[now].0);
            (g.Viewport)(0, 0, self.cols, self.rows);
            (g.UseProgram)(p.0);
            (g.Uniform1i)(g.at(p, "count"), 95);
            (g.Uniform1i)(g.at(p, "thin"), 26);
            (g.Uniform2i)(
                g.at(p, "move"),
                self.cell0.0 - self.old.0,
                self.old.1 - self.cell0.1,
            );
            (g.Uniform2i)(g.at(p, "cell0"), self.cell0.0, self.cell0.1);
            (g.Uniform1f)(g.at(p, "fade"), (-self.aged * 2.6).exp());
            // the canvas of one that hangs is as high as the screen: only its sides are a border
            (g.Uniform2f)(g.at(p, "rim"), 1., if self.hangs { 0. } else { 1. });
            (g.Uniform1f)(
                g.at(p, "trail"),
                if desk && self.noisy {
                    ((self.speed - 0.7) / 1.7).clamp(0., 0.8)
                } else {
                    0.
                },
            );
            (g.Uniform1f)(g.at(p, "tick"), (self.t * 30.).floor() % 997.);
            self.old = self.cell0;
            self.aged = 0.;
            self.bind(
                p,
                &[
                    ("tone", tone),
                    ("shape", self.shape),
                    ("before", self.tex[was]),
                ],
            );
            (g.DrawArrays)(TRI, 0, 3);
            let p = if desk { &self.veil } else { &self.show };
            let (w, h) = window.unwrap_or(self.sheet());
            (g.BindFramebuffer)(0x8D40, if window.is_some() { 0 } else { self.picture.0 });
            (g.Viewport)(0, 0, w, h);
            (g.UseProgram)(p.0);
            (g.Uniform2f)(g.at(p, "cell"), self.cw as f32, (self.cw * 2) as f32);
            (g.Uniform2f)(g.at(p, "off"), offset.0 as f32, offset.1 as f32);
            if desk {
                (g.Uniform1f)(g.at(p, "torn"), self.torn.min(1.4));
                (g.Uniform1f)(g.at(p, "tick"), (self.t * 14.).floor() % 611.); /* letters are whole pixels, 3, 4 or 5 wide, and each width shines a little differently: made even here, or the slider of the size would step in brightness too */
                let even = {
                    let d = self.day.clamp(0., 1.);
                    match self.cw {
                        2 => 1.18 - 0.03 * d,
                        3 => 1.09 - 0.12 * d,
                        5 => 1.03 - 0.03 * d,
                        _ => 1.,
                    }
                };
                (g.Uniform1f)(
                    g.at(p, "bright"),
                    self.bright
                        * even
                        * if self.solid {
                            1. + (0.5 - 0.35 * ((self.unit - 13.) / 17.).clamp(0., 1.)/* a big one needs less help on the dark */)
                                * (1. - self.day.clamp(0., 1.))
                        } else {
                            1.
                        },
                );
                (g.Uniform1f)(g.at(p, "clear"), self.clear);
                (g.Uniform1i)(g.at(p, "back"), back);
                (g.Uniform2f)(g.at(p, "open"), edge * m, lift * m);
                /* any kind under 42: see night in veil.glsl */
                let small = if self.unit > 0. {
                    0.3 * smooth(((40. - self.unit) / 22.).clamp(0., 1.))
                } else {
                    0.
                }; /* with letters of its own size it needs only a little of it, and that comes slowly: the slider must not blink */
                (g.Uniform3f)(g.at(p, "night"), small, 0.29, 0.62);
                /* silk gets no ground: a thread would turn into a strip */
                let silk = if self.hangs {
                    SKINS[self.skin].on([0.80, 0.86, 0.95], false)
                } else {
                    [-1.; 3]
                };
                (g.Uniform3f)(g.at(p, "silk"), silk[0], silk[1], silk[2]);
                let ring = b.ring().filter(|_| back == 5);
                if b.thin() {
                    let c = SKINS[self.skin].on([0.50, 0.53, 0.62], false);
                    (g.Uniform3f)(g.at(p, "silk"), c[0], c[1], c[2]);
                }
                (g.Uniform1f)(g.at(p, "rwall"), self.wall[2].max(0.));
                (g.Uniform1i)(g.at(p, "under"), under);
                (g.Uniform1f)(g.at(p, "flip"), self.flip[1].max(0.));
                (g.Uniform2f)(
                    g.at(p, "home"),
                    self.cell0.0 as f32,
                    (self.cell0.1 + self.rows - 1) as f32,
                );
                let mut rt = [0.; 4];
                if let Some([c, a, bb, t, l]) = ring {
                    let px = |q: V| {
                        let d = q - (self.here.0 - self.f * 34.5);
                        let z = d.dot(self.f).max(0.05);
                        let k = self.k / z;
                        let s = (
                            self.here.1 - self.cell0.0 as f32 * 3. + d.dot(self.x) * k,
                            self.here.2 - self.cell0.1 as f32 * 6. - d.dot(self.y) * k,
                        );
                        (
                            s.0 * self.cw as f32 / 3.,
                            (self.rows * self.cw * 2) as f32 - s.1 * self.cw as f32 / 3.,
                        )
                    };
                    let o = px(c);
                    let (u, v) = (px(c + a), px(c + bb));
                    (g.Uniform2f)(g.at(p, "rc"), o.0, o.1);
                    (g.Uniform4f)(g.at(p, "ra"), u.0 - o.0, u.1 - o.1, v.0 - o.0, v.1 - o.1);
                    rt = [t.0, t.1, t.2, l.0];
                    (g.Uniform1f)(g.at(p, "rtick"), (l.1 * 8.).floor() % 509.);
                }
                (g.Uniform4f)(g.at(p, "rt"), rt[0], rt[1], rt[2], rt[3]);
                self.bind(
                    p,
                    &[
                        ("cells", self.tex[now]),
                        ("font", self.font),
                        ("tone", self.tex[0]),
                        ("dark", self.tex[1]),
                    ],
                );
                (g.Uniform1f)(g.at(p, "day"), self.day.max(0.));
            } else {
                self.bind(p, &[("cells", self.tex[now]), ("font", self.font)]);
            }
            (g.DrawArrays)(TRI, 0, 3);
            self.turn = 1 - self.turn;
        }
    }
    /// the picture of the frame before this one and its place in cells: nobody waits for the video card
    /// for the check: takes away the buffers it reads through
    #[cfg(windows)]
    pub fn wipe(&mut self) {
        unsafe {
            (self.g.DeleteBuffers)(2, self.post.as_ptr());
        }
    }
    pub fn earlier(&mut self, to: &mut [u8]) -> Option<(i32, i32)> {
        unsafe {
            let (w, h) = self.sheet();
            /* the one on the thread has a canvas as high as the screen, but under it there is nothing: rows lower than a walking animal's canvas would end are not read. The limit comes up slowly, for the trail */
            let skip = if self.hangs && self.unit > 0. {
                let p = self.here.0;
                let low = self.pixel(V(p.0, p.dot(self.y), 0.)).1 + self.unit * 4.4;
                self.reach = low.max(self.reach - self.unit * 0.02);
                (h - self.reach as i32).clamp(0, h - 1)
            } else {
                0
            };
            let g = &self.g;
            (g.BindFramebuffer)(0x8D40, self.picture.0);
            (g.BindBuffer)(0x88EB, self.post[self.odd]);
            (g.ReadPixels)(0, skip, w, h - skip, 0x80E1, 0x1401, std::ptr::null_mut());
            self.left[self.odd] = skip;
            self.odd = 1 - self.odd;
            let was = self.sent.replace(self.cell0);
            if was.is_some() {
                (g.BindBuffer)(0x88EB, self.post[self.odd]);
                let p = (g.MapBuffer)(0x88EB, 0x88B8);
                #[cfg(windows)]
                {
                    self.deaf = if p.is_null() {
                        self.deaf.saturating_add(1)
                    } else {
                        0
                    };
                }
                if !p.is_null() {
                    let skip = self.left[self.odd];
                    // carry() writes through a pointer: the canvas must be of this very size
                    assert_eq!(to.len(), (w * h * 4) as usize);
                    if skip > self.cut {
                        to[(self.cut * w * 4) as usize..(skip * w * 4) as usize].fill(0);
                    }
                    self.cut = skip;
                    self.ink = carry(
                        p as _,
                        to.as_mut_ptr().cast::<u32>().add((skip * w) as usize),
                        w as usize,
                        (h - skip) as usize,
                    );
                }
                (g.UnmapBuffer)(0x88EB);
            }
            (g.BindBuffer)(0x88EB, 0);
            was
        }
    }
    /// a point of the screen in the animal's own world: the ground, or the plane of the thread
    /// where a point of the one that hangs really shows, and back again at a given depth
    pub fn seen(&self, p: V) -> (f32, f32) {
        (
            self.full.0 / 2. + p.dot(self.x) * self.unit,
            self.full.1 / 2. - p.dot(self.y) * self.unit,
        )
    }
    pub fn under(&self, at: (f32, f32), z: f32) -> V {
        let (a, b) = (
            (at.0 - self.full.0 / 2.) / self.unit - self.x.2 * z,
            (self.full.1 / 2. - at.1) / self.unit - self.y.2 * z,
        );
        let d = self.x.0 * self.y.1 - self.x.1 * self.y.0;
        V(
            (a * self.y.1 - self.x.1 * b) / d,
            (self.x.0 * b - a * self.y.0) / d,
            z,
        )
    }
    pub fn world(&self, x: f32, y: f32) -> Option<V> {
        let (u, w) = (self.unit, self.full);
        if self.hangs {
            Some(V((x - w.0 / 2.) / u, (w.1 / 2. - y) / u, 0.))
        } else {
            self.ground(x, y)
        }
    }
    /// back from the world to the screen
    /// where a point is on the screen, the height counted and the near bigger: for the check of crossed legs
    pub fn viewed(&self, p: V, body: V) -> V {
        let d = p - (body - self.f * 34.5);
        let z = d.dot(self.f);
        V(d.dot(self.x) / z, -d.dot(self.y) / z, 0.)
    }
    pub fn pixel(&self, p: V) -> (f32, f32) {
        let (u, w) = (self.unit, self.full);
        if self.hangs {
            (w.0 / 2. + p.0 * u, w.1 / 2. - p.1 * u)
        } else {
            (w.0 / 2. + p.dot(self.x) * u, w.1 / 2. - p.dot(self.y) * u)
        }
    }
    pub fn changing(&self) -> bool {
        (self.flip[0] - self.flip[1]).abs() > 0.02
            || self.day >= 0. && (self.lit - self.day).abs() > 0.01
    }
    /// a point of the animal's own world as `pixel` takes it: the one that hangs lives in the plane of the thread
    pub fn laid(&self, p: V) -> V {
        if self.hangs {
            V(p.0, p.dot(self.y), 0.)
        } else {
            p
        }
    }
    pub fn world_of(&self, b: &dyn Animal) -> V {
        let p = b.place();
        if self.hangs {
            V(p.0, p.dot(self.y), 0.)
        } else {
            p
        }
    }
    pub fn gap(&self, b: &dyn Animal, at: (f32, f32)) -> Option<f32> {
        self.world(at.0, at.1)
            .map(|p| (p - self.world_of(b)).flat().len())
    }
    /// how light it is behind the animal, 0..1: the body comes out as much as it is light there, with no threshold to jump over
    pub fn behind(&mut self, light: f32) {
        self.lit = smooth(((light - 0.08) / 0.24).clamp(0., 1.));
        self.wall[0] = light;
        if self.flip[1] < 0. {
            self.flip = [if light > 0.46 { 1. } else { 0. }; 2];
        } else if light > 0.52 {
            self.flip[0] = 1.
        } else if light < 0.40 {
            self.flip[0] = 0.
        }
        if self.wall[2] < 0. {
            self.wall = [light; 3];
        }
        if self.day < 0. {
            self.day = self.lit;
            self.mid = self.lit;
        }
    }
    /// the last picture, blue first, from the lower row up, as Windows likes it
    pub fn pixels(&self) -> Vec<u8> {
        let g = &self.g;
        let (w, h) = self.sheet();
        let mut to = vec![0; (w * h * 4) as usize];
        unsafe {
            (g.BindFramebuffer)(0x8D40, self.picture.0);
            (g.ReadPixels)(0, 0, w, h, 0x80E1, 0x1401, to.as_mut_ptr() as _);
        }
        to
    }
}
/// everything on the video card goes with it; the context it was made in must be the current one
impl Drop for Stage {
    fn drop(&mut self) {
        self.free_canvas();
        let g = &self.g;
        unsafe {
            (g.DeleteTextures)(1, &self.shape);
            (g.DeleteBuffers)(3, self.vb.as_ptr());
            (g.DeleteBuffers)(1, &self.quad);
            (g.DeleteBuffers)(2, self.post.as_ptr());
            (g.DeleteVertexArrays)(4, self.va.as_ptr());
        }
        if self.borrowed {
            return;
        }
        for p in [
            &self.limb,
            &self.ball,
            &self.hair,
            &self.floor,
            &self.pick,
            &self.show,
            &self.veil,
        ] {
            g.drop_program(p);
        }
    }
}
/// copies the picture (the lower row first) and tells in the same pass where it has anything, so that it is read only once
unsafe fn carry(
    from: *const u32,
    to: *mut u32,
    w: usize,
    h: usize,
) -> (usize, usize, usize, usize) {
    #[cfg(target_arch = "x86_64")]
    use std::arch::x86_64::*;
    let (mut l, mut r, mut low, mut high) = (w, 0, h, 0);
    // sixteen pixels at once where there is SSE2, the rest one by one
    let whole = if cfg!(target_arch = "x86_64") {
        w / 16 * 16
    } else {
        0
    };
    for y in 0..h {
        let (a, b) = (from.add(y * w), to.add(y * w));
        let (mut first, mut last) = (w, 0);
        #[cfg(target_arch = "x86_64")]
        for x in (0..whole).step_by(16) {
            let p = a.add(x) as *const __m128i;
            let q = b.add(x) as *mut __m128i;
            let v = [
                _mm_loadu_si128(p),
                _mm_loadu_si128(p.add(1)),
                _mm_loadu_si128(p.add(2)),
                _mm_loadu_si128(p.add(3)),
            ];
            _mm_storeu_si128(q, v[0]);
            _mm_storeu_si128(q.add(1), v[1]);
            _mm_storeu_si128(q.add(2), v[2]);
            _mm_storeu_si128(q.add(3), v[3]);
            let any = _mm_or_si128(_mm_or_si128(v[0], v[1]), _mm_or_si128(v[2], v[3]));
            if _mm_movemask_epi8(_mm_cmpeq_epi8(any, _mm_setzero_si128())) != 0xFFFF {
                if first == w {
                    first = x;
                }
                last = x + 16;
            }
        }
        for x in whole..w {
            let v = *a.add(x);
            *b.add(x) = v;
            if v != 0 {
                first = first.min(x);
                last = x + 1;
            }
        }
        if last > 0 {
            l = l.min(first);
            r = r.max(last);
            low = low.min(y);
            high = y;
        }
    }
    if r == 0 {
        (w, h, 0, 0)
    } else {
        (l, h - 1 - high, r, h - low)
    }
}
