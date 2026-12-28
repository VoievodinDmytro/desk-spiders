// The animals: skeleton, gait and temper. Every kind is a table of its own; nothing here knows about the screen.
use crate::math::*;
use std::f32::consts::{FRAC_PI_2, PI};
pub type C = [f32; 3];
const COAL: C = [0.34, 0.30, 0.42];
const SOOT: C = [0.22, 0.20, 0.30];
const EMBER: C = [1.0, 0.42, 0.13];
const SAND: C = [0.95, 0.72, 0.45];

pub struct Leg {
    pub root: V,
    pub angle: f32,
    pub reach: f32,
    pub bones: [f32; 5],
}
/// tail: hangs on the lagging part; kind: 0 shell, 1 velvet, 2 eye
pub struct Lump {
    pub tail: bool,
    pub at: V,
    pub half: V,
    pub col: C,
    pub kind: f32,
}
pub struct Coat {
    pub lump: usize,
    pub count: usize,
    pub long: f32,
    pub col: C,
}
pub struct Kind {
    pub high: f32,
    pub speed: f32,
    pub turn: f32,
    pub lift: f32,
    pub pace: f32,
    pub up: usize,
    pub legs: [Leg; 4],
    pub thick: [f32; 6],
    pub paint: [(C, C); 5],
    pub fuzz: (usize, f32),
    pub body: Vec<Lump>,
    pub beads: Vec<[f32; 4]>,
    pub coats: Vec<Coat>,
    pub feeler: f32,
    pub palps: [C; 4],
    pub gloss: bool,
    /// how long the steps are, how big the mouth is
    pub stride: f32,
    pub jaw: f32,
    /// a harvestman: the second legs feel the way and carry nothing; frightened, it does not rear but sways
    pub probe: bool,
    /// a jumper: looks round in jerks, sits down and flies
    pub leap: bool,
    /// how fast a real one creeps and dashes, in its own units a second
    pub quick: [f32; 2],
}
pub trait Animal {
    fn step(&mut self, dt: f32, touch: Option<V>);
    fn place(&self) -> V;
    fn limbs(&self) -> &[Limb];
    fn balls(&self) -> &[Ball];
    fn fur(&self) -> Vec<[f32; 11]>;
    /// nothing moves but the breath
    fn calm(&self) -> bool;
    /// corners of the place it may walk to
    fn room(&mut self, a: V, b: V);
    /// lives on a thread in front of the screen, not on the ground
    fn hangs(&self) -> bool {
        false
    }
    /// lacquer instead of velvet
    fn glossy(&self) -> bool {
        self.hangs()
    }
    fn mood(&self) -> String;
    /// how much of a hurry it is in: 1 is its own pace
    fn rush(&mut self, k: f32);
    fn sleep(&mut self, yes: bool);
    /// something frightening is there: never forward at it, first a jump back
    fn fear(&mut self, _: Option<V>) {}
    fn dance(&mut self, _: bool) {}
    /// dashes and stops like a real one, or strolls
    fn jerky(&mut self, _: bool) {}
    /// where the head looks; and whether it waits to be told where to go
    fn face(&self) -> f32 {
        -FRAC_PI_2
    }
    fn stay(&mut self, _: bool) {}
    /// 1 the stick insect that sways, 2 the crab with its claws up, 3 the rat that turns and turns, 4 the cat that nods, 5 dies as in a film, 6 waves a leg, 7 press-ups, 8 plays dead as real ones do; 0 none
    fn meme(&mut self, _: i32) {}
    /// the first dance: the feet stand, the body shakes on them
    fn shake(&mut self, _: bool) {}
    /// the prey is under it
    fn caught(&mut self) {}
}
pub fn tarantula() -> Kind {
    let leg = |x, y, angle, reach, bones| Leg {
        root: V(x, y, -0.05),
        angle,
        reach,
        bones,
    };
    let lump = |tail, at, half, col, kind| Lump {
        tail,
        at,
        half,
        col,
        kind,
    };
    Kind {
        high: 0.50,
        speed: 0.95,
        turn: 1.1,
        lift: 0.34,
        pace: 0.36,
        up: 3,
        legs: [
            leg(0.40, 0.26, 33., 2.25, [0.92, 0.42, 0.72, 0.62, 0.34]),
            leg(0.18, 0.34, 68., 1.95, [0.84, 0.40, 0.62, 0.56, 0.32]),
            leg(-0.06, 0.34, 107., 1.90, [0.78, 0.38, 0.60, 0.58, 0.32]),
            leg(-0.26, 0.26, 146., 2.35, [0.95, 0.42, 0.76, 0.74, 0.34]),
        ],
        thick: [0.150, 0.158, 0.150, 0.118, 0.098, 0.070],
        paint: [
            (SOOT, COAL),
            (EMBER, EMBER),
            (COAL, SAND),
            (SOOT, SAND),
            (SOOT, SOOT),
        ],
        fuzz: (46, 0.17),
        body: vec![
            lump(
                false,
                V(0.08, 0., 0.06),
                V(0.60, 0.47, 0.25),
                [0.52, 0.42, 0.40],
                0.,
            ),
            lump(true, V(-1.24, 0., 0.18), V(0.86, 0.66, 0.60), COAL, 1.),
            lump(false, V(-0.42, 0., 0.02), V(0.20, 0.15, 0.14), SOOT, 1.),
            lump(false, V(0.60, 0.13, -0.04), V(0.27, 0.135, 0.20), COAL, 1.),
            lump(false, V(0.60, -0.13, -0.04), V(0.27, 0.135, 0.20), COAL, 1.),
            lump(false, V(0.46, 0., 0.285), V(0.105, 0.115, 0.070), SOOT, 0.),
            lump(true, V(-2.02, 0.12, 0.12), V(0.20, 0.05, 0.05), SOOT, 1.),
            lump(true, V(-2.02, -0.12, 0.12), V(0.20, 0.05, 0.05), SOOT, 1.),
        ],
        beads: vec![
            [0.560, 0.046, 0.330, 0.044],
            [0.515, 0.120, 0.300, 0.040],
            [0.455, 0.072, 0.355, 0.030],
            [0.420, 0.125, 0.320, 0.032],
        ],
        coats: vec![
            Coat {
                lump: 1,
                count: 900,
                long: 0.26,
                col: [1.0, 0.46, 0.20],
            },
            Coat {
                lump: 0,
                count: 170,
                long: 0.07,
                col: SAND,
            },
            Coat {
                lump: 3,
                count: 90,
                long: 0.15,
                col: EMBER,
            },
            Coat {
                lump: 4,
                count: 90,
                long: 0.15,
                col: EMBER,
            },
        ],
        feeler: 0.098,
        palps: [COAL, EMBER, COAL, SAND],
        gloss: false,
        stride: 1.,
        jaw: 1.,
        probe: false,
        leap: false,
        quick: [2.2, 11.5],
    }
}
/// the black widow off her thread: thin lacquered legs with high knees, a small front and a heavy round abdomen
pub fn widow() -> Kind {
    const INK: C = [0.50, 0.50, 0.78];
    const DEEP: C = [0.34, 0.33, 0.56];
    let leg = |x, y, angle, reach, bones| Leg {
        root: V(x, y, -0.03),
        angle,
        reach,
        bones,
    };
    let lump = |tail, at, half, col, kind| Lump {
        tail,
        at,
        half,
        col,
        kind,
    };
    Kind {
        high: 0.62,
        speed: 1.15,
        turn: 1.6,
        lift: 0.30,
        pace: 0.27,
        up: 3,
        legs: [
            leg(0.36, 0.17, 30., 2.30, [1.10, 0.26, 0.90, 0.86, 0.26]),
            leg(0.22, 0.23, 66., 1.75, [0.84, 0.22, 0.66, 0.64, 0.22]),
            leg(0.05, 0.23, 108., 1.40, [0.64, 0.18, 0.52, 0.50, 0.20]),
            leg(-0.10, 0.17, 149., 2.30, [1.08, 0.26, 0.86, 0.90, 0.26]),
        ],
        thick: [0.088, 0.076, 0.070, 0.056, 0.044, 0.024],
        paint: [
            (INK, INK),
            (DEEP, DEEP),
            (INK, INK),
            (DEEP, INK),
            (INK, INK),
        ],
        fuzz: (5, 0.07),
        body: vec![
            lump(false, V(0.14, 0., 0.02), V(0.40, 0.30, 0.20), INK, 4.),
            lump(false, V(-0.26, 0., 0.05), V(0.13, 0.10, 0.10), DEEP, 4.),
            lump(true, V(-0.92, 0., 0.26), V(0.70, 0.64, 0.64), INK, 3.),
            lump(true, V(-1.56, 0., 0.08), V(0.12, 0.09, 0.09), DEEP, 4.),
        ],
        beads: vec![
            [0.50, 0.045, 0.110, 0.026],
            [0.48, 0.130, 0.090, 0.026],
            [0.44, 0.050, 0.165, 0.026],
            [0.42, 0.140, 0.140, 0.026],
        ],
        coats: vec![],
        feeler: 0.042,
        palps: [DEEP, DEEP, INK, INK],
        gloss: true,
        stride: 1.,
        jaw: 1.,
        probe: false,
        leap: false,
        quick: [2.0, 7.5],
    }
}
/// the harvestman: no spider at all. One small body without a waist, two eyes on a hump, and legs like hairs with the knees high above it
pub fn harvestman() -> Kind {
    const BARK: C = [0.62, 0.47, 0.36];
    const PALE: C = [0.98, 0.86, 0.66];
    const DARK: C = [0.42, 0.32, 0.28];
    let leg = |x, y, angle, reach, bones| Leg {
        root: V(x, y, -0.02),
        angle,
        reach,
        bones,
    };
    let lump = |at, half, col, kind| Lump {
        tail: false,
        at,
        half,
        col,
        kind,
    };
    Kind {
        high: 0.80,
        speed: 1.35,
        turn: 1.7,
        lift: 0.42,
        pace: 0.34,
        up: 2,
        legs: [
            leg(0.27, 0.20, 36., 2.70, [1.60, 0.24, 1.50, 0.70, 0.55]),
            leg(0.10, 0.27, 63., 3.40, [2.00, 0.26, 1.90, 0.90, 0.80]),
            leg(-0.08, 0.27, 104., 2.55, [1.50, 0.24, 1.42, 0.66, 0.52]),
            leg(-0.24, 0.20, 146., 3.05, [1.85, 0.25, 1.72, 0.80, 0.62]),
        ],
        thick: [0.050, 0.040, 0.038, 0.030, 0.022, 0.012],
        paint: [
            (DARK, BARK),
            (PALE, PALE),
            (BARK, PALE),
            (DARK, PALE),
            (BARK, BARK),
        ],
        fuzz: (0, 0.05),
        body: vec![
            lump(V(-0.08, 0., 0.05), V(0.62, 0.45, 0.35), BARK, 5.),
            lump(V(0.17, 0., 0.38), V(0.095, 0.090, 0.090), DARK, 0.),
        ],
        beads: vec![[0.185, 0.070, 0.405, 0.050]],
        coats: vec![],
        feeler: 0.036,
        palps: [BARK, BARK, PALE, PALE],
        gloss: false,
        stride: 2.1,
        jaw: 0.60,
        probe: true,
        leap: false,
        quick: [5.0, 9.0],
    }
}

/// the jumping spider: a box of a head with two huge eyes in front, short strong legs, a red back and green jaws
pub fn jumper() -> Kind {
    const FELT: C = [0.30, 0.27, 0.28];
    const MILK: C = [0.96, 0.94, 0.90];
    const COAT: C = [0.15, 0.13, 0.15];
    const JADE: C = [0.16, 0.50, 0.34];
    const PITCH: C = [0.14, 0.13, 0.14];
    let leg = |x, y, angle, reach, bones| Leg {
        root: V(x, y, -0.10),
        angle,
        reach,
        bones,
    };
    let lump = |tail, at, half, col, kind| Lump {
        tail,
        at,
        half,
        col,
        kind,
    };
    Kind {
        high: 0.50,
        speed: 1.5,
        turn: 6.5,
        lift: 0.20,
        pace: 0.13,
        up: 4,
        legs: [
            leg(0.32, 0.38, 38., 1.42, [0.62, 0.26, 0.44, 0.38, 0.20]),
            leg(0.14, 0.42, 72., 1.20, [0.48, 0.22, 0.34, 0.32, 0.18]),
            leg(-0.08, 0.40, 110., 1.24, [0.50, 0.22, 0.36, 0.34, 0.18]),
            leg(-0.26, 0.28, 143., 1.42, [0.60, 0.25, 0.44, 0.42, 0.20]),
        ],
        thick: [0.098, 0.108, 0.094, 0.072, 0.058, 0.046],
        paint: [
            (PITCH, PITCH),
            (PITCH, PITCH),
            (MILK, PITCH),
            (PITCH, PITCH),
            (MILK, PITCH),
        ],
        fuzz: (20, 0.10),
        body: vec![
            lump(false, V(0.08, 0., 0.10), V(0.58, 0.56, 0.42), COAT, 9.),
            lump(true, V(-0.96, 0., 0.10), V(0.64, 0.50, 0.43), COAT, 6.),
            lump(false, V(-0.42, 0., 0.02), V(0.16, 0.14, 0.13), SOOT, 1.),
            lump(false, V(0.60, 0.150, -0.24), V(0.14, 0.120, 0.21), JADE, 8.),
            lump(
                false,
                V(0.60, -0.150, -0.24),
                V(0.14, 0.120, 0.21),
                JADE,
                8.,
            ),
            lump(
                false,
                V(0.44, 0., 0.08),
                V(0.21, 0.55, 0.36),
                [0.74, 0.68, 0.62],
                1.,
            ),
        ],
        beads: vec![
            [0.600, 0.235, 0.140, 0.205],
            [0.490, 0.525, 0.190, 0.120],
            [0.160, 0.500, 0.340, 0.045],
            [-0.12, 0.450, 0.370, 0.075],
        ],
        coats: vec![
            Coat {
                lump: 1,
                count: 260,
                long: 0.12,
                col: FELT,
            },
            Coat {
                lump: 0,
                count: 260,
                long: 0.10,
                col: FELT,
            },
            Coat {
                lump: 5,
                count: 50,
                long: 0.09,
                col: MILK,
            },
        ],
        feeler: 0.074,
        palps: [COAT, MILK, COAT, MILK],
        gloss: false,
        stride: 0.7,
        jaw: 0.66,
        probe: false,
        leap: true,
        quick: [4.5, 9.0],
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood {
    Rest,
    Notice,
    Walk,
    Feel,
    Threat,
}
#[derive(Clone, Copy)]
struct Foot {
    at: V,
    old: V,
    new: V,
    u: f32,
    pace: f32,
}
/// one limb: ends with radii, two colours
#[derive(Clone, Copy, Default)]
#[repr(C)]
pub struct Limb {
    pub a: V,
    pub ra: f32,
    pub b: V,
    pub rb: f32,
    pub ca: C,
    pub cb: C,
}
#[derive(Clone, Copy, Default)]
#[repr(C)]
pub struct Ball {
    pub at: V,
    pub half: V,
    pub m: M,
    pub col: C,
    pub kind: f32,
}
pub struct Beast {
    pub k: Kind,
    pub p: V,
    pub h: f32,
    pub mood: Mood,
    pub hurry: f32,
    asleep: bool,
    stays: bool,
    afraid: Option<V>,
    room: [V; 2],
    v: f32,
    w: f32,
    t: f32,
    rear: f32,
    low: f32,
    bend: f32,
    sway: f32,
    reach: f32,
    dances: bool,
    shakes: bool,
    meme: i32,
    m: f32,
    mt: f32,
    go: [f32; 5],
    over: f32,
    film: bool,
    dance: f32,
    beat: f32,
    arms: [f32; 8],
    lag: f32,
    clock: f32,
    wait: f32,
    goal: V,
    face: f32,
    feet: [Foot; 8],
    dice: Dice,
    /** 0 on the ground, to 1 sitting down, to 2 in the air */
    hop: f32,
    from: V,
    to: V,
    rest: f32,
    sky: f32,
    glance: f32,
    run: bool,
    fast: bool,
    jerks: bool,
    /** the running gait: four legs down, four in the air */
    gait: f32,
    into: f32,
    /** the body swings on its planted legs after a jerk: how far and how fast */
    rock: [f32; 2],
    limbs: Vec<Limb>,
    balls: Vec<Ball>,
}
impl Animal for Beast {
    fn step(&mut self, dt: f32, touch: Option<V>) {
        self.go_on(dt, touch)
    }
    fn place(&self) -> V {
        V(self.p.0, self.p.1, 0.4)
    }
    fn limbs(&self) -> &[Limb] {
        &self.limbs
    }
    fn balls(&self) -> &[Ball] {
        &self.balls
    }
    fn fur(&self) -> Vec<[f32; 11]> {
        fur(&self.k)
    }
    fn calm(&self) -> bool {
        self.still()
    }
    fn glossy(&self) -> bool {
        self.k.gloss
    }
    fn room(&mut self, a: V, b: V) {
        self.room = [a, b];
    }
    fn mood(&self) -> String {
        format!("{:?}", self.mood)
    }
    fn rush(&mut self, k: f32) {
        self.hurry = k;
    }
    fn sleep(&mut self, yes: bool) {
        self.asleep = yes;
    }
    fn jerky(&mut self, yes: bool) {
        self.jerks = yes;
    }
    fn face(&self) -> f32 {
        self.h
    }
    fn stay(&mut self, yes: bool) {
        self.stays = yes;
    }
    fn fear(&mut self, at: Option<V>) {
        self.afraid = at;
    }
    fn caught(&mut self) {
        self.go(Mood::Threat);
    }
    fn meme(&mut self, n: i32) {
        if n > 0 && self.meme == 0 {
            self.go(Mood::Rest);
        }
        if n != self.meme {
            self.mt = 0.;
        }
        self.meme = n;
    }
    fn shake(&mut self, on: bool) {
        if on && !self.shakes {
            self.go(Mood::Rest);
        }
        self.shakes = on;
    }
    fn dance(&mut self, on: bool) {
        if on && !self.dances {
            self.go(Mood::Rest);
        }
        self.dances = on;
    }
}
/// the fit of a dying one: comes at once, fades, comes again weaker
fn fit(t: f32) -> f32 {
    let p = |from: f32, k: f32| {
        if t < from {
            0.
        } else {
            k * (-(t - from) * 3.2).exp()
        }
    };
    (p(4.2, 1.) + p(5.0, 0.55) + p(7.55, 0.35)).min(1.)
}
fn side(i: usize) -> f32 {
    1. - 2. * (i % 2) as f32
}
impl Beast {
    pub fn new(k: Kind, p: V, h: f32, seed: u64) -> Beast {
        let f = Foot {
            at: V(0., 0., 0.),
            old: V(0., 0., 0.),
            new: V(0., 0., 0.),
            u: 1.,
            pace: 0.3,
        };
        let mut s = Beast {
            k,
            p,
            h,
            mood: Mood::Rest,
            hurry: 0.,
            asleep: false,
            stays: false,
            afraid: None,
            room: [V(-2.4, -1.3, 0.), V(2.4, 1.6, 0.)],
            v: 0.,
            w: 0.,
            t: 0.,
            rear: 0.,
            low: 0.,
            bend: 0.,
            sway: 0.,
            reach: 0.,
            dances: false,
            shakes: false,
            meme: 0,
            m: 0.,
            mt: 0.,
            go: [0.; 5],
            over: 0.,
            film: true,
            dance: 0.,
            beat: 0.,
            arms: [0.; 8],
            lag: h,
            clock: 0.,
            wait: 11.,
            goal: p,
            face: h,
            feet: [f; 8],
            dice: Dice(seed | 1),
            hop: 0.,
            from: p,
            to: p,
            rest: 0.,
            sky: 0.,
            glance: 1.,
            run: false,
            fast: false,
            jerks: false,
            gait: 0.,
            into: 0.,
            rock: [0.; 2],
            limbs: vec![],
            balls: vec![],
        };
        s.land();
        s.pose();
        s
    }
    pub fn land(&mut self) {
        for i in 0..8 {
            let j = V(self.dice.from(-0.08, 0.08), self.dice.from(-0.08, 0.08), 0.);
            self.feet[i].at = self.home(i, 0.) + j;
            self.feet[i].u = 1.;
        }
    }
    /// where a foot likes to stand if the body goes on like this for a while
    fn home(&self, i: usize, later: f32) -> V {
        let l = &self.k.legs[i / 2];
        let a = l.angle.to_radians() * side(i);
        self.p
            + V(self.v * later, 0., 0.).turn(self.h + self.w * later / 2.)
            + V(a.cos() * l.reach, a.sin() * l.reach, 0.).turn(self.h + self.w * later)
    }
    fn go(&mut self, m: Mood) {
        self.mood = m;
        self.clock = 0.;
    }
    fn still(&self) -> bool {
        self.rock == [0.; 2]
            && self.mood == Mood::Rest
            && self.v < 0.03
            && self.w.abs() < 0.03
            && self.rear < 0.02
            && self.sway < 0.02
            && self.dance < 0.02
            && self.m < 0.02
            && self.over < 0.01
            && self.reach < 0.02
            && self.hop == 0.
            && self.low.abs() < 0.03 + 0.4 * self.asleep as i32 as f32
            && self.feet.iter().all(|f| f.u >= 1.)
    }
    fn go_on(&mut self, dt: f32, touch: Option<V>) {
        self.t += dt;
        self.clock += dt;
        let (mut goal, mut face, mut low, mut rear) = (None, None, 0., 0.);
        if let Some(t) = touch {
            if (t - self.p).flat().len() < 1.25 {
                self.go(Mood::Threat);
            } else {
                self.goal = t;
                let m = if matches!(self.mood, Mood::Rest | Mood::Feel) {
                    Mood::Notice
                } else {
                    Mood::Walk
                };
                self.go(m);
            }
        }
        match self.mood {
            Mood::Rest => {
                if self.k.leap && !self.asleep {
                    self.glance -= dt;
                    if self.glance < 0. {
                        self.glance = self.dice.from(0.7, 4.5);
                        self.face = -FRAC_PI_2 + self.dice.from(-0.85, 0.85) * self.dice.one();
                    }
                }
                face = Some(self.face);
                if self.asleep {
                    low = 0.32 * self.k.high;
                }
                if self.clock > self.wait && !self.asleep && !self.stays {
                    let r = self.room;
                    self.goal = V(
                        self.dice.from(r[0].0, r[1].0),
                        self.dice.from(r[0].1, r[1].1),
                        0.,
                    );
                    self.wait = self.dice.from(9., 18.);
                    self.go(Mood::Walk);
                }
            }
            Mood::Notice => {
                low = 0.14;
                if self.clock > if self.jerks { 0.13 } else { 0.55 } {
                    self.go(Mood::Walk);
                }
            }
            Mood::Walk => {
                goal = Some(self.goal);
                if (self.goal - self.p).flat().len() < 0.30 {
                    self.go(Mood::Feel);
                }
            }
            Mood::Feel => {
                low = 0.05;
                if self.clock > 2.4 {
                    self.face = -FRAC_PI_2 + self.dice.from(-0.75, 0.75);
                    self.go(Mood::Rest);
                }
            }
            Mood::Threat => {
                if self.k.probe {
                    face = Some(self.h);
                } else {
                    rear = 1.;
                    face = Some(-FRAC_PI_2 - 0.15);
                }
                if self.clock > 3.4 {
                    self.face = -FRAC_PI_2 + self.dice.from(-0.5, 0.5);
                    self.go(Mood::Rest);
                }
            }
        }
        if self.dances && self.mood == Mood::Feel {
            self.go(Mood::Rest);
        }
        let on = self.dances && self.mood == Mood::Rest;
        self.dance += (on as i32 as f32 - self.dance) * ez(dt, 3.);
        self.beat = if on || self.dance > 0.02 {
            self.beat + dt * 1.9
        } else {
            0.
        };
        let figure = (self.beat / 8.) as i32 % 4;
        let slide = if (self.beat / 4.) as i32 % 2 == 0 {
            1.
        } else {
            -1.
        }; // 114 beats a minute, a figure lasts eight of them
        if on {
            self.clock = 0.;
            goal = None;
            face = Some(-FRAC_PI_2 + 0.35 * (self.beat * PI / 4.).sin());
        }
        if self.meme > 0 && self.mood == Mood::Feel {
            self.go(Mood::Rest);
        }
        let fun = if self.mood == Mood::Rest {
            self.meme
        } else {
            0
        };
        self.m += ((fun > 0) as i32 as f32 - self.m) * ez(dt, 5.);
        self.mt += dt;
        if fun == 5 && self.mt > 10.8 {
            self.mt = 0.;
        }
        let (t, long) = (self.mt, if self.k.probe { 1.0 } else { 0.55 });
        let hop = (t * 2.08 * PI).sin().abs();
        let aim = match fun {
            // side, up, forward, roll, nod
            1 => {
                let s = (t * 6.6).sin();
                let s = s * (1.25 - 0.25 * s * s);
                [
                    0.86 * long * s,
                    -0.10 * long * (1. - s * s) - 0.10,
                    0.06 * (t * 13.2).sin(),
                    -0.26 * s,
                    0.,
                ]
            }
            2 => [
                0.,
                -0.16 + 0.26 * hop,
                0.,
                0.10 * (t * 2.08 * PI).sin(),
                -0.12,
            ],
            3 => [0., 0.10, 0., 0., 0.],
            4 => {
                let n = (t * 2.0 * PI).sin().max(0.).powf(0.7);
                [
                    0.10 * (t * PI).sin(),
                    -0.13 * n,
                    0.10 * n,
                    0.16 * (t * PI).sin(),
                    0.42 * n,
                ]
            }
            5 => {
                let q = fit(t);
                [
                    0.05 * q * (t * 31.).sin(),
                    0.10 * q * (t * 26.).sin().abs(),
                    0.,
                    0.16 * q * (t * 29.).sin(),
                    0.10 * q * (t * 23.).sin(),
                ]
            }
            8 => [0., 0., 0., 0.07 * (t * 2.3).sin(), 0.05 * (t * 1.7).sin()],
            6 => [
                0.10 * (t * 4.4).sin(),
                0.08,
                0.,
                0.10 * (t * 4.4).sin(),
                -0.10,
            ],
            7 => {
                let s = 0.5 - 0.5 * (t * 1.5 * PI).cos();
                [0., 0.10 - 0.62 * s, 0.05 * s, 0., 0.06]
            }
            _ => [0.; 5],
        };
        for (g, a) in self.go.iter_mut().zip(aim) {
            *g += (a - *g) * ez(dt, 18.);
            if a == 0. && g.abs() < 1e-3 {
                *g = 0.;
            }
        }
        if fun > 0 {
            self.clock = 0.;
            goal = None;
            face = if fun == 3 { None } else { Some(-FRAC_PI_2) };
        }
        if fun == 3 {
            let a = 2.3 * dt * self.m;
            self.h += a;
            self.lag += a;
            self.face = self.h;
            let p = self.p;
            for f in &mut self.feet {
                for v in [&mut f.at, &mut f.old, &mut f.new] {
                    *v = p + (*v - p).turn(a);
                }
            }
        } // all of it at once, as on a plate, with a stone face
        let lie = matches!(fun, 5 | 8) && t < 8.6;
        if lie {
            self.film = fun == 5;
        }
        self.over = if lie {
            (self.over + dt / 0.42).min(1.)
        } else {
            (self.over - dt / 0.36).max(0.)
        };
        if fun == 2 {
            let to = if (t * 2.08 / 4.) as i32 % 2 == 0 {
                1.
            } else {
                -1.
            };
            self.p = self.p + V(0., to * self.m * 0.62 * self.k.speed * dt, 0.).turn(self.h);
        }
        for i in 0..8 {
            let (k, s, wave) = (i / 2, side(i), (self.beat * PI).sin());
            let up = if fun == 2 && k == 0 {
                0.80 + 0.20 * hop
            } else if fun == 4 && i == 0 {
                0.16 * (t * 4. * PI).sin().max(0.)
            } else if fun == 6 && i == 0 {
                1.
            } else if !on {
                0.
            } else {
                match (figure, k) {
                    (0, 0) => (wave * s * 1.6).clamp(0., 1.),
                    (1, 0) => 0.62,
                    (2, 0) => 1.,
                    (2, 1) if !self.k.probe => 0.45,
                    (3, 0) if s == slide => 1.,
                    _ => 0.,
                }
            };
            self.arms[i] += (up - self.arms[i]) * ez(dt, 11.);
            if self.arms[i] < 0.004 {
                self.arms[i] = 0.;
            }
        }
        if self.shakes && self.mood == Mood::Feel {
            self.go(Mood::Rest);
        }
        let still = self.shakes && self.mood == Mood::Rest;
        if still {
            self.clock = 0.;
        }
        let shaken = (still || self.k.probe && self.mood == Mood::Threat) as i32 as f32;
        self.sway += (shaken - self.sway) * ez(dt, if shaken > 0. { 9. } else { 2.4 });
        let feel = (self.k.probe && self.mood != Mood::Rest) as i32 as f32;
        self.reach += (feel - self.reach) * ez(dt, 3.);
        self.low += (low - self.low) * ez(dt, 7.);
        self.rear += (rear - self.rear) * ez(dt, if rear > self.rear { 7. } else { 2.2 });
        let (mut want, mut turn) = (0f32, 0f32);
        if let Some(g) = goal {
            let d = (g - self.p).flat();
            turn = around(d.1.atan2(d.0) - self.h);
            let l = d.len();
            want = (self.k.speed * (1. + self.hurry * (l * 0.3).min(1.8))).min(l * 1.6)
                * turn.cos().max(0.).powi(2)
                * (0.80 + 0.20 * (self.t * 2.3).sin());
        } else if let Some(f) = face {
            turn = around(f - self.h);
            if turn.abs() < 0.06 {
                turn = 0.;
            }
        }
        if on && figure == 1 {
            turn = if (self.beat / 32.) as i32 % 2 == 0 {
                0.70
            } else {
                -0.70
            };
        }
        if on && figure == 3 {
            let q = self.dance * 0.55 * self.k.speed * (self.beat * PI).sin().abs() * slide;
            self.p = self.p + V(0., q * dt, 0.).turn(self.h);
        }
        let mut brake = 4.;
        if let (Some(a), Mood::Walk | Mood::Notice) = (self.afraid, self.mood) {
            let d = (a - self.p).flat();
            let ahead = d.unit().dot(V(self.h.cos(), self.h.sin(), 0.));
            if d.len() < 5.5 && ahead > -0.1 {
                want = -1.5 * self.k.speed * (0.25 + ahead.max(0.));
                brake = 16.;
            }
        }
        // the true pace, by measurements: a tarantula runs 20-50 cm a second and hurries by more steps, not by longer ones. They stand like a stone, creep or dash, and stand again
        if self.jerks && self.hop == 0. && matches!(self.mood, Mood::Walk) {
            let (long, hurried) = (self.k.probe, self.hurry > 1.2);
            self.rest -= dt;
            let left = goal.map_or(0., |g| (g - self.p).flat().len());
            let aimed = turn.abs() < 0.12;
            if self.k.leap && self.rest <= 0. && !self.run && !aimed {
                self.rest = 0.03;
            }
            // first it turns its face there
            else if self.k.leap
                && self.rest <= 0.
                && !self.run
                && left > 3.4
                && self.dice.one() < if hurried { 0.85 } else { 0.55 }
            {
                let far = (left - 0.05).min(self.dice.from(5.0, 11.0));
                self.from = self.p;
                self.to = self.p + (goal.unwrap() - self.p).flat().unit() * far;
                self.hop = 0.001;
                self.rest = 0.1;
            } else if self.rest <= 0. {
                self.run = !self.run;
                if self.run {
                    self.fast = hurried
                        || self.hurry > 0.5
                            && self.dice.one()
                                < if (self.goal - self.p).flat().len() > 5. {
                                    0.75
                                } else {
                                    0.35
                                };
                }
                self.rest = match (self.run, long) {
                    (true, true) => self.dice.from(0.7, 2.4),
                    (true, _) if self.k.leap => self.dice.from(0.10, 0.38),
                    (_, false) if self.k.leap => {
                        if hurried {
                            self.dice.from(0.04, 0.16)
                        } else {
                            self.dice.from(0.08, 0.70)
                        }
                    }
                    (true, _) => {
                        if self.fast {
                            self.dice.from(0.22, 0.60)
                        } else {
                            self.dice.from(0.5, 2.0)
                        }
                    }
                    (_, true) => self.dice.from(0.10, 0.6),
                    _ => {
                        if hurried {
                            self.dice.from(0.05, 0.28)
                        } else {
                            self.dice.from(0.25, 1.7)
                        }
                    }
                };
            }
            if want >= 0. {
                if let Some(g) = goal {
                    let l = (g - self.p).flat().len();
                    want = if self.run {
                        self.k.quick[self.fast as usize].min(l * 8.) * turn.cos().max(0.).powi(2)
                    } else {
                        0.
                    };
                    brake = if self.run { 16. } else { 34. };
                }
            }
            if !self.run && !self.k.leap {
                turn = 0.;
            }
        } else if !self.k.leap {
            self.run = false;
            self.rest = 0.;
        }
        if self.k.leap {
            self.rest -= dt;
            if self.hop == 0. && self.jerks {
            } else if self.hop == 0. {
                if let (Some(g), Mood::Walk) = (goal, self.mood) {
                    let d = (g - self.p).flat();
                    let l = d.len();
                    if l > 0.9 && turn.abs() < 0.10 {
                        want = 0.;
                        if self.rest <= 0. {
                            let far = (l - 0.05).min(self.dice.from(3.2, 6.5));
                            self.from = self.p;
                            self.to = self.p + d.unit() * far;
                            self.hop = 0.001;
                        }
                    } else if l > 0.9 {
                        want = 0.;
                    }
                }
            } else if self.hop < 1. {
                want = 0.;
                turn = 0.;
                self.low += (0.24 - self.low) * ez(dt, 22.);
                self.hop += dt / if self.jerks { 0.13 } else { 0.20 };
                if self.hop >= 1. {
                    self.hop = 1.;
                    self.from = self.p;
                }
            } else {
                want = 0.;
                turn = 0.;
                self.v = 0.;
                self.w = 0.;
                let far = (self.to - self.from).len();
                self.hop += dt
                    / if self.jerks {
                        0.07 + far / 34.
                    } else {
                        0.14 + far / 17.
                    };
                let u = (self.hop - 1.).min(1.);
                self.p = self.from + (self.to - self.from) * u;
                self.sky = 4. * (0.20 + if self.jerks { 0.13 } else { 0.20 } * far) * u * (1. - u);
                self.low += (-0.04 - self.low) * ez(dt, 20.);
                let ahead = V(self.h.cos(), self.h.sin(), 0.);
                for i in 0..8 {
                    let reach = if i < 4 { 0.30 } else { -0.34 } * (1. - u * u);
                    let at = self.home(i, 0.) + ahead * reach;
                    let f = &mut self.feet[i];
                    f.at = at;
                    f.old = at;
                    f.new = at;
                    f.u = 1.;
                }
                if u >= 1. {
                    self.run = false;
                    self.hop = 0.;
                    self.sky = 0.;
                    self.low = 0.17;
                    self.rest = if self.hurry > 1.2 {
                        self.dice.from(0.02, 0.10)
                    } else {
                        self.dice.from(0.12, 0.75)
                    };
                }
            }
        }
        let quick = self.jerks && !self.k.leap && self.mood != Mood::Rest;
        let before = self.v;
        self.v += (want - self.v) * ez(dt, brake);
        if self.jerks && self.hop == 0. {
            let [x, u] = &mut self.rock;
            *u += (before - self.v) * 0.24 - (484. * *x + 14. * *u) * dt;
            *x = (*x + *u * dt).clamp(-0.17, 0.17);
            if x.abs() < 0.002 && u.abs() < 0.03 {
                *x = 0.;
                *u = 0.;
            }
        } else {
            self.rock = [0.; 2];
        }
        self.w += ({
            let most = if quick {
                9.
            } else {
                self.k.turn * (1. + 0.35 * (self.hurry - 1.).max(0.))
            };
            (turn * if self.k.leap || quick { 9. } else { 2.2 }).clamp(-most, most)
        } - self.w)
            * ez(dt, if self.k.leap || quick { 22. } else { 4. });
        self.h += self.w * dt;
        self.p = self.p + V(self.v * dt, 0., 0.).turn(self.h);
        self.lag += around(self.h - self.lag) * ez(dt, 3.2);
        let rush = self.v.abs() + self.w.abs() * 1.5;
        let pace = (0.42 * self.k.pace).max(if rush > 0.1 {
            self.k.pace.min(0.30 * self.k.stride / rush)
        } else {
            self.k.pace
        }) * if self.jerks && !self.k.leap { 0.55 } else { 1. }; // a real leg is thrown quickly and then stands
        let race = self.jerks && self.hop == 0. && self.v.abs() > 2.6;
        self.into = if race {
            (self.into + dt / 0.13).min(1.)
        } else {
            0.
        };
        if race {
            // the stride stays, the legs only move more often
            let half = 0.36 * self.k.legs.iter().map(|l| l.reach).fold(9., f32::min);
            const DOWN: f32 = 0.58;
            self.gait += dt * self.v.abs() * DOWN / (2. * half);
            let ahead = V(self.h.cos(), self.h.sin(), 0.) * self.v.signum();
            for i in 0..8 {
                let (k, s) = (i / 2, i % 2);
                if self.k.probe && k == 1 {
                    continue;
                }
                let k = if self.k.probe && k > 1 { k - 1 } else { k };
                let own = 0.05 * (3 - k.min(3)) as f32
                    + [0.00, 0.03, -0.02, 0.02, 0.03, -0.01, -0.03, 0.01][i]; /* the hind legs begin, the wave runs forward, no two legs keep time exactly */
                let p = (self.gait + 0.5 * ((k + s) % 2) as f32 + own).fract();
                let (off, u) = if p < DOWN {
                    (1. - 2. * p / DOWN, 1.)
                } else {
                    let q = (p - DOWN) / (1. - DOWN);
                    (2. * (1. - (1. - q).powf(2.2)) - 1., q.max(0.02))
                };
                let to = self.home(i, 0.) + ahead * (half * off);
                let k = self.into;
                let f = &mut self.feet[i];
                let to = if k < 1. {
                    f.at + (to - f.at) * (dt / 0.13 / (1. - k + dt / 0.13)).min(1.)
                } else {
                    to
                };
                let u = if k < 1. {
                    (0.12 + 0.86 * k).min(0.98)
                } else {
                    u
                };
                f.at = to;
                f.old = to;
                f.new = to;
                f.u = u;
                f.pace = 0.09;
            }
        }
        if !race {
            for f in &mut self.feet {
                if f.u < 1. {
                    f.u = (f.u + dt / f.pace).min(1.);
                    let q = if self.jerks {
                        1. - (1. - f.u).powf(2.4)
                    } else {
                        smooth(f.u)
                    };
                    f.at = f.old + (f.new - f.old) * q;
                }
            }
        }
        // a foot goes up only while its neighbours and the one opposite stand: the wave runs by itself
        let mut order: Vec<(f32, usize)> = (if self.rear > 0.25 { 4 } else { 0 }..8)
            .filter(|i| !(self.k.probe && i / 2 == 1) && self.arms[*i] < 0.25)
            .map(|i| ((self.feet[i].at - self.home(i, 0.)).len(), i))
            .collect();
        order.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (miss, i) in order {
            if self.hop >= 1. || race {
                break;
            }
            let air = |j: usize| self.feet[j].u < 0.82;
            let near = (i >= 2 && air(i - 2)) || (i < 6 && air(i + 2)) || air(i ^ 1);
            if self.feet[i].u >= 1.
                && miss > self.k.stride * if rush > 0.12 { 0.24 } else { 0.30 }
                && !near
                && self.feet.iter().filter(|f| f.u < 1.).count() < self.k.up
            {
                let new = self.home(i, pace * 1.6)
                    + V(self.dice.from(-0.05, 0.05), self.dice.from(-0.05, 0.05), 0.);
                let f = &mut self.feet[i];
                f.old = f.at;
                f.new = new;
                f.u = 0.;
                f.pace = pace;
            }
        }
        let up: f32 = (0..8)
            .map(|i| {
                if self.feet[i].u < 1. {
                    (PI * self.feet[i].u).sin() * side(i)
                } else {
                    0.
                }
            })
            .sum();
        for i in 0..8 {
            if self.arms[i] > 0.6 {
                self.feet[i].at = self.home(i, 0.);
                self.feet[i].u = 1.;
            }
        }
        self.bend +=
            (up * 0.035 + 0.13 * self.dance * (self.beat * PI).sin() - self.bend) * ez(dt, 6.);
        self.pose();
    }
    fn chain(&self, i: usize, o: V, m: &M) -> [V; 6] {
        let (k, sd, f) = (i / 2, side(i), &self.feet[i]);
        let l = &self.k.legs[k];
        let [a, b, c, d, e] = l.bones;
        let root = o + out(m, V(l.root.0, l.root.1 * sd, l.root.2));
        let mut z = if f.u < 1. {
            self.k.lift * (PI * f.u).sin()
        } else {
            0.
        };
        let mut tip = V(f.at.0, f.at.1, 0.05 + z + self.sky * 0.93);
        if self.k.probe && k == 1 {
            let (q, w) = (self.reach, self.t * 2.1 + sd * 0.8);
            z = q * (0.10 + 0.34 * (w * 1.7).sin().max(0.));
            let a = (l.angle.to_radians() + q * (0.30 * w.sin() - 0.20)) * sd;
            tip = self.p
                + V(a.cos(), a.sin(), 0.).turn(self.h) * (l.reach * (1. - 0.06 * q * w.cos()))
                + V(0., 0., 0.05 + z);
        }
        if self.mood == Mood::Feel && k == 0 {
            tip.2 += 0.16
                * (self.t * 7. + sd).sin().max(0.)
                * smooth((self.clock * 2.).min(1.))
                * smooth((2.4 - self.clock).clamp(0., 1.));
        }
        let r = (self.rear * [1., 0.55, 0., 0.][k]).max(self.arms[i]);
        let kf = k as f32;
        let big = if self.k.probe { 1.25 } else { 1. };
        let w = self.dance * (self.beat * PI).sin();
        let claw = if self.meme == 2 {
            self.m * 0.45 * (self.mt * 2.08 * PI).sin() * sd
        } else if self.meme == 6 {
            -0.62 * self.m * (self.mt * 9.5).sin()
        } else {
            0.
        };
        if r > 0.01 {
            let c = if self.meme == 2 {
                self.m * if self.k.probe { 1. } else { 0.45 }
            } else {
                0.
            };
            let air = o + V(
                (1.15 - 0.55 * kf) * big - 1.35 * c,
                (1.45 + 0.55 * kf) * sd * big + 0.42 * w - claw + 0.10 * sd * c,
                (1.95 - 0.75 * kf + 0.07 * (self.t * 5. + sd).sin()) * big
                    + 0.22 * w * sd
                    + 1.25 * c,
            )
            .turn(self.h);
            tip = tip + (air - tip) * smooth(r);
        }
        let dead = smooth(self.over);
        if dead > 0. {
            let up = o + out(
                m,
                if self.film {
                    self.thrown(i)
                } else {
                    self.curled(i)
                },
            );
            tip = tip + (up - tip) * dead;
        } // legs in the air, folded over the belly
        let flat = (tip - root).flat().unit();
        let toe = (flat * (1. - 0.55 * r - if self.film { 0. } else { 1.75 * dead })
            + V(
                0.,
                0.,
                -if self.k.probe { 0.62 } else { 0.18 } * (1. - r) - 1.6 * z * (1. - dead)
                    + 1.1 * r
                    - 0.2 * dead,
            ))
        .unit();
        let g = tip - toe * e - root;
        let (la, lb) = (a + b * 0.92, c + d);
        let len = g.len().min((la + lb) * 0.975);
        let x = (la * la - lb * lb + len * len) / (2. * len);
        let y = (la * la - x * x).max(0.).sqrt();
        let g = g.unit();
        let n = (V(0., 0., 1.) - g * g.2 + V(1e-6, 1e-6, 1e-6)).unit();
        let n = if dead > 0. && self.film {
            let limp =
                V(-g.1, g.0, 0.).unit() * sd * [0.55, 0.55, -0.55, -0.55][k] + V(0., 0., 0.62);
            let limp = (limp - g * limp.dot(g)).unit();
            (n + (limp - n) * dead).unit()
        } else {
            n
        };
        let knee = root + g * x + n * y;
        let ankle = root + g * len;
        let (up, dn) = ((knee - root).unit(), (ankle - knee).unit());
        [
            root,
            root + up * a + n * 0.05,
            knee,
            knee + dn * c + (n + flat * 0.6).unit() * 0.075,
            ankle,
            ankle + toe * e,
        ]
    }
    /// the death from a film: flat on its back, the legs thrown out like a star; one leg jerks, a fit takes all of them, one rises slowly, trembles and drops
    fn thrown(&self, i: usize) -> V {
        let (sd, l, t) = (side(i), &self.k.legs[i / 2], self.mt);
        let full: f32 = l.bones.iter().sum();
        let q = (full * 0.90).min(l.reach * 1.34);
        let floor = self
            .k
            .body
            .iter()
            .map(|u| u.at.2 + u.half.2)
            .fold(0., f32::max)
            * 0.94
            - 0.05;
        let jerk = |rate: f32, shift: f32| {
            let p = (t * rate + shift).fract();
            (-p * 5.5).exp() * (0.6 + 0.4 * (p * 44.).cos())
        };
        let up = |from: f32, till: f32| {
            smooth(((t - from) * 0.9).clamp(0., 1.)) * smooth(((till - t) * 6.).clamp(0., 1.))
        };
        let mut far = [1.00, 0.93, 1.00, 0.86, 0.90, 1.00, 0.96, 1.00][i];
        let mut a =
            l.angle.to_radians() * sd + [0.05, 0.02, -0.06, 0.10, 0.12, -0.04, -0.06, 0.08][i];
        let mut z = floor;
        let j = if i == 3 {
            jerk(0.85, 0.55) * smooth(((4.0 - t) * 3.).clamp(0., 1.))
        } else if i == 6 {
            0.7 * jerk(0.5, 0.1)
        } else {
            0.
        };
        far -= 0.30 * j;
        z -= q * 0.42 * j;
        let s = fit(t) * (0.5 + 0.5 * (t * 34. + i as f32 * 2.3).sin());
        far -= 0.35 * s;
        z -= q * 0.34 * s;
        a += 0.16 * s * sd;
        if i == 0 {
            let r = up(5.7, 7.5);
            far -= 0.72 * r;
            z -= q * r * (0.86 + 0.035 * (t * 38.).sin());
        }
        V(a.cos() * q * far, a.sin() * q * far, z)
    }
    /// where the tip of a leg is when the animal lies on its back, seen from the body: first one leg twitches, then all of them run as in a dream, then another one twitches
    fn curled(&self, i: usize) -> V {
        let (k, sd, l, t) = ((i / 2) as f32, side(i), &self.k.legs[i / 2], self.mt);
        let q = l.reach;
        let jerk = |rate: f32, shift: f32| {
            let p = (t * rate + shift).fract();
            (-p * 5.).exp() * (0.55 + 0.45 * (p * 46.).cos())
        };
        let run = smooth(((t - 3.6) * 2.).clamp(0., 1.)) * smooth(((6.3 - t) * 2.).clamp(0., 1.));
        let one = if i == 3 && t < 3.6 {
            jerk(0.95, 0.1)
        } else if i == 4 && t > 6.3 {
            jerk(1.3, 0.2)
        } else {
            0.10 * jerk(0.4, 0.13 * i as f32)
        };
        let far =
            one + run * (0.5 + 0.5 * (t * 12. + k * 1.7 + if sd > 0. { 0. } else { PI }).sin());
        let a = (l.angle.to_radians() + 0.30 * run * (t * 12. + k * 1.7).cos()) * sd;
        let r = q * (0.50 + 0.36 * far);
        V(
            a.cos() * r,
            a.sin() * r,
            -q * (0.34 + 0.05 * (t * 1.3 + k).sin() - 0.10 * far),
        )
    }
    /// the skeleton of this moment as limbs and balls
    fn pose(&mut self) {
        let (s, c) = self.h.sin_cos();
        let pitch = |p: f32| -> M {
            [
                V(p.cos(), 0., p.sin()),
                V(0., 1., 0.),
                V(-p.sin(), 0., p.cos()),
            ]
        };
        let a: M = [V(c, s, 0.), V(-s, c, 0.), V(0., 0., 1.)];
        let dead = smooth(self.over);
        let r = self.bend + self.go[3] + dead * PI;
        let roll: M = [
            V(1., 0., 0.),
            V(0., r.cos(), r.sin()),
            V(0., -r.sin(), r.cos()),
        ];
        let ra = mul(&roll, &a);
        let m = mul(
            &mul(
                &roll,
                &pitch(
                    0.10 + if self.k.leap {
                        0.58 * (1. - dead) * (1. - 0.5 * self.rear)
                            + if self.hop >= 1. {
                                0.45 * (1.5 - self.hop)
                            } else {
                                0.
                            }
                    } else {
                        0.
                    } - self.go[4]
                        - 1.3 * self.rock[0]
                        + 0.62 * self.rear
                        - self.low * 0.4,
                ),
            ),
            &a,
        );
        let d = around(self.lag - self.h) * 0.8 + self.dance * 0.30 * (self.beat * PI + 0.6).sin();
        let yaw: M = [
            V(d.cos(), d.sin(), 0.),
            V(-d.sin(), d.cos(), 0.),
            V(0., 0., 1.),
        ];
        let t = mul(&mul(&pitch(-0.05 - 0.30 * self.rear), &yaw), &ra);
        let mut o = V(
            self.p.0,
            self.p.1,
            self.k.high - self.low
                + if self.jerks {
                    -0.35 * self.rock[0].abs()
                } else {
                    0.012 * (self.t * 1.6).sin()
                }
                + 0.20 * self.rear
                + self.sky,
        );
        if self.rock[0] != 0. {
            o = o + V(self.rock[0], 0., 0.).turn(self.h);
        }
        if self.go.iter().any(|x| *x != 0.) {
            let q = self.go;
            o = o + V(q[2], q[0], 0.).turn(self.h) + V(0., 0., q[1] * self.k.high);
        }
        if self.dance > 0. {
            let (q, w) = (self.dance, self.beat * PI);
            let deep = if (self.beat / 8.) as i32 % 4 == 2 {
                1.5
            } else {
                1.
            };
            o = o
                + V(0.05 * (w * 2.).sin(), 0.17 * w.sin(), 0.).turn(self.h) * q
                + V(
                    0.,
                    0.,
                    q * self.k.high * (0.06 - 0.24 * deep * (w.cos() * w.cos())),
                );
        }
        if dead > 0. {
            let back = self
                .k
                .body
                .iter()
                .map(|u| u.at.2 + u.half.2)
                .fold(0., f32::max);
            o.2 += (back * 0.94 - o.2) * dead + 0.55 * (PI * self.over).sin();
        }
        if self.k.probe || self.sway > 0. {
            let s = self.sway * if self.k.probe { 1. } else { 0.55 };
            let go = if self.k.probe {
                (self.v.abs() / self.k.speed).min(1.)
            } else {
                0.
            };
            o = o + V(
                0.20 * s * (self.t * 11.).sin(),
                0.13 * s * (self.t * 11.).cos(),
                0.17 * s * (self.t * 15.).sin() + 0.075 * go * (self.t * 8.).sin(),
            );
        } // on such legs the body rocks as if on springs
        let mut l = std::mem::take(&mut self.limbs);
        let mut bs = std::mem::take(&mut self.balls);
        l.clear();
        bs.clear();
        for i in 0..8 {
            let j = self.chain(i, o, &m);
            for q in 0..5 {
                l.push(Limb {
                    a: j[q],
                    ra: self.k.thick[q],
                    b: j[q + 1],
                    rb: self.k.thick[q + 1],
                    ca: self.k.paint[q].0,
                    cb: self.k.paint[q].1,
                });
            }
        }
        for q in [1f32, -1.] {
            let b = (self.t * 2.7 + q * 1.3).sin();
            let (w, r) = (self.k.feeler, self.rear);
            let jaw = self.k.jaw;
            let p = [
                V(0.52, q * 0.26, -0.02),
                V(0.82, q * 0.42, 0.20),
                V(1.08, q * 0.38, 0.12 + 0.05 * b + 0.3 * r),
                V(1.26, q * 0.30, -0.16 + 0.09 * b + 0.6 * r),
            ]
            .map(|v| o + out(&m, v * jaw));
            for i in 0..3 {
                let f = i as f32;
                l.push(Limb {
                    a: p[i],
                    ra: w * (1. + 0.10 * f),
                    b: p[i + 1],
                    rb: w * (1.1 + 0.10 * f - if i == 2 { 0.35 } else { 0. }),
                    ca: self.k.palps[i],
                    cb: self.k.palps[if i == 2 { 3 } else { i }],
                });
            }
            let g = [
                V(0.74, q * 0.13, -0.16),
                V(0.80, q * 0.13, -0.32 - 0.06 * r),
                V(0.68 + 0.22 * r, q * 0.10, -0.44 - 0.12 * r),
            ]
            .map(|v| o + out(&m, v * jaw));
            for i in 0..2 {
                let f = i as f32;
                l.push(Limb {
                    a: g[i],
                    ra: (0.05 - 0.02 * f) * jaw,
                    b: g[i + 1],
                    rb: (0.032 - 0.026 * f) * jaw,
                    ca: [0.9, 0.35, 0.25],
                    cb: [0.9, 0.35, 0.25],
                });
            }
        }
        let br = 1. + 0.012 * (self.t * 1.6).sin();
        for u in &self.k.body {
            let f = if u.tail { &t } else { &m };
            bs.push(Ball {
                at: o + out(f, u.at),
                half: u.half * if u.tail { br } else { 1. },
                m: *f,
                col: u.col,
                kind: u.kind,
            });
        }
        for e in &self.k.beads {
            for q in [1f32, -1.] {
                bs.push(Ball {
                    at: o + out(&m, V(e[0], e[1] * q, e[2])),
                    half: V(e[3], e[3], e[3]),
                    m,
                    col: if self.k.leap {
                        [0.5, 0.5, 0.5]
                    } else {
                        [0.5, 0.5, 0.6]
                    },
                    kind: if self.k.leap && e[3] > 0.08 { 7. } else { 2. },
                });
            }
        }
        self.limbs = l;
        self.balls = bs;
    }
}
/// a hair knows its bone and its place on it; the video card grows it. s0: bone, place; s1: length, lean, light, on a ball?
pub fn fur(k: &Kind) -> Vec<[f32; 11]> {
    let mut d = Dice(0x9E3779B97F4A7C15);
    let mut r = vec![];
    for i in 0..50 {
        let bare = [43, 44, 48, 49].contains(&i);
        let n = if bare {
            0
        } else if i >= 40 {
            k.fuzz.0 / 2
        } else {
            k.fuzz.0
        };
        for _ in 0..n {
            r.push([
                i as f32,
                d.one(),
                d.one() * 6.2831853,
                0.,
                k.fuzz.1 * d.from(0.45, 1.35),
                d.from(0.45, 1.1),
                d.from(0.35, 1.),
                0.,
                0.,
                0.,
                0.,
            ]);
        }
    }
    for c in &k.coats {
        for _ in 0..c.count {
            let v = d.ball();
            r.push([
                c.lump as f32,
                v.0,
                v.1,
                v.2,
                c.long * d.from(0.4, 1.5),
                0.,
                d.from(0.30, 1.),
                1.,
                c.col[0],
                c.col[1],
                c.col[2],
            ]);
        }
    }
    r
}

/// a set of colours for any animal: the coat, the bright marks, the long hair, the edge of the shield, the sign on the belly. Light and dark stay its own
pub struct Skin {
    pub name: &'static str,
    base: C,
    mark: C,
    hair: C,
    pub edge: C,
    pub sign: C,
}
pub const SKINS: [Skin; 9] = [
    Skin {
        name: "Its own, as the species has",
        base: [0.; 3],
        mark: [0.; 3],
        hair: [0.; 3],
        edge: [1.0, 0.70, 0.44],
        sign: [1.0, 0.13, 0.07],
    },
    Skin {
        name: "Cobalt blue",
        base: [0.20, 0.40, 1.0],
        mark: [0.50, 0.76, 1.0],
        hair: [0.42, 0.44, 0.66],
        edge: [0.62, 0.80, 1.0],
        sign: [1.0, 0.13, 0.07],
    },
    Skin {
        name: "Greenbottle: turquoise with a fiery belly",
        base: [0.12, 0.56, 1.0],
        mark: [0.20, 1.0, 0.80],
        hair: [1.0, 0.44, 0.10],
        edge: [0.30, 1.0, 0.72],
        sign: [1.0, 0.45, 0.05],
    },
    Skin {
        name: "Antilles pink",
        base: [0.72, 0.34, 0.62],
        mark: [1.0, 0.46, 0.70],
        hair: [1.0, 0.15, 0.24],
        edge: [0.38, 1.0, 0.62],
        sign: [0.38, 1.0, 0.62],
    },
    Skin {
        name: "Golden knees",
        base: [0.62, 0.50, 0.44],
        mark: [1.0, 0.76, 0.14],
        hair: [0.70, 0.52, 0.34],
        edge: [1.0, 0.84, 0.40],
        sign: [1.0, 0.76, 0.14],
    },
    Skin {
        name: "Bone",
        base: [1.0, 0.94, 0.84],
        mark: [1.0, 0.97, 0.90],
        hair: [0.92, 0.86, 0.76],
        edge: [1.0, 0.97, 0.90],
        sign: [1.0, 0.13, 0.07],
    },
    Skin {
        name: "Blood",
        base: [1.0, 0.10, 0.08],
        mark: [1.0, 0.42, 0.30],
        hair: [0.95, 0.08, 0.06],
        edge: [1.0, 0.50, 0.36],
        sign: [1.0, 0.86, 0.80],
    },
    Skin {
        name: "Phosphor",
        base: [0.12, 1.0, 0.34],
        mark: [0.66, 1.0, 0.70],
        hair: [0.12, 0.92, 0.32],
        edge: [0.66, 1.0, 0.70],
        sign: [0.90, 1.0, 0.90],
    },
    Skin {
        name: "Ice",
        base: [0.46, 0.72, 1.0],
        mark: [0.88, 0.97, 1.0],
        hair: [0.62, 0.84, 1.0],
        edge: [0.90, 0.98, 1.0],
        sign: [0.30, 0.45, 1.0],
    },
];
impl Skin {
    pub fn on(&self, c: C, hair: bool) -> C {
        if self.base == [0.; 3] {
            return c;
        }
        let top = c[0].max(c[1]).max(c[2]);
        let warm = c[0] > c[2] * 1.45 && c[0] > 0.8;
        let k = if warm {
            1.
        } else {
            0.30 + 0.80 * top.min(0.875)
        };
        (if hair {
            self.hair
        } else if warm {
            self.mark
        } else {
            self.base
        })
        .map(|v| (v * k).min(1.))
    }
}
