// The black widow. She lives on a thread that comes down from the upper edge of the screen, head down, the red hourglass towards you.
// Everything happens in the plane of the screen: x to the right, y up, z towards the viewer; basis() puts it into the world of the camera.
use crate::{beast::*, math::*};
use std::f32::consts::PI;
const INK: C = [0.50, 0.50, 0.78];
const DEEP: C = [0.34, 0.33, 0.56];
const SILK: C = [0.80, 0.86, 0.95];
const RED: C = [1.0, 0.16, 0.09];
struct Leg {
    root: V,
    bones: [f32; 5],
    hang: V,
    line: f32,
}
const LEGS: [Leg; 4] = [
    Leg {
        root: V(0.50, 0.17, -0.03),
        bones: [0.84, 0.21, 0.66, 0.66, 0.22],
        hang: V(1.80, 0.66, 0.05),
        line: 1.45,
    },
    Leg {
        root: V(0.38, 0.24, -0.03),
        bones: [0.64, 0.18, 0.47, 0.50, 0.20],
        hang: V(1.02, 1.28, -0.10),
        line: 0.85,
    },
    Leg {
        root: V(0.22, 0.25, -0.03),
        bones: [0.45, 0.14, 0.33, 0.35, 0.16],
        hang: V(0.02, 1.10, -0.20),
        line: 0.10,
    },
    Leg {
        root: V(0.08, 0.18, -0.03),
        bones: [0.80, 0.21, 0.58, 0.64, 0.20],
        hang: V(-1.62, 0.62, -0.10),
        line: -1.15,
    },
];
const THICK: [f32; 6] = [0.082, 0.070, 0.066, 0.052, 0.040, 0.020];
#[derive(Clone, Copy, PartialEq, Debug)]
enum Do {
    Hang,
    Climb,
    Cross,
    Drop,
    Dead,
    /** walks or sits in her cobweb, belly towards you */
    Web,
    /** along the edges of the screen, round the corners too */
    Rim,
}
/// where the claws like to be when she walks: ahead, aside
const HOME: [(f32, f32); 4] = [(1.62, 0.78), (0.92, 1.22), (-0.02, 1.08), (-1.40, 0.82)];
/// what an evil or a timid one does on her thread that the others do not
#[derive(Clone, Copy, PartialEq, Debug)]
enum Own {
    No,
    /** evil: jerks the thread and swings hard */
    Shake,
    /** evil: darts down at it and springs back */
    Lunge,
    /** timid: up the thread into a knot, then lets the legs out one by one */
    Knot,
    /** timid: comes down a little at a time */
    Steps,
    /** timid: mends her thread */
    Mend,
}
impl Own {
    fn long(self) -> f32 {
        match self {
            Own::No => 0.,
            Own::Shake => 2.4,
            Own::Lunge => 1.5,
            Own::Knot => 9.6,
            Own::Steps => 9.0,
            Own::Mend => 7.0,
        }
    }
}
pub struct Widow {
    own: i32,
    near: Option<(f32, f32)>,
    act: Own,
    at: f32,
    pause: f32,
    turns: u32,
    luck: Dice,
    ex: f32,
    esw: f32,
    at_side: f32,
    /** how much of the mended place shows */
    patch: f32,
    /** how hard she shakes the silk just now */
    tremble: f32,
    /** mending in the web: her front and the depth of the claws, the place on a thread, how deep in the work, is it done */
    front: Option<(V, f32)>,
    spot_at: Option<V>,
    work: f32,
    done: bool,
    /** how far the dart has carried her, and how long it is */
    shift: V,
    reach: f32,
    /** where on the thread it is */
    knot: (V, V),
    /** the dances: figures asked, the one asked by its number (-1 none), the one danced, its seconds, the turn about the thread, no dancing for a while, the swing and the drop it adds, how the legs trail */
    silk: [[(V, V); 2]; 2],
    tied: bool,
    /** turned to the corner of the web, where the threads are thick */
    aimed: bool,
    seat: Option<V>,
    figs: bool,
    req: i32,
    kd: usize,
    tm: f32,
    spin: f32,
    hush: f32,
    dsw: f32,
    deep: f32,
    trail: (f32, f32),
    strokes: [crate::beast::Stroke<5>; 8],
    quirk: Habit,
    jerks: bool,
    /* the hunt: place and where to look in this frame, the prey between the front legs */
    led: Option<(V, V)>,
    held: Option<V>,
    at_prey: V,
    grab: f32,
    does: Do,
    clock: f32,
    t: f32,
    wait: f32,
    x: f32,
    len: f32,
    want: f32,
    goal: V,
    room: V,
    swing: f32,
    sv: f32,
    pull: f32,
    side: f32,
    flip: f32,
    curl: f32,
    dir: f32,
    feet: [V; 8],
    grip: [f32; 8],
    body: V,
    haste: f32,
    asleep: bool,
    stays: bool,
    fangs: V,
    dice: Dice,
    limbs: Vec<Limb>,
    balls: Vec<Ball>,
    fresh: bool,
    dances: bool,
    dance: f32,
    beat: f32,
    nest: Option<(V, V)>,
    web: f32,
    head: f32,
    v: f32,
    hold: [V; 8],
    from: [V; 8],
    prog: [f32; 8],
    /** from the web to the nearest edge; then up and down on a thread to `then`; or into the web to `later` */
    onto: bool,
    climbs: bool,
    then: Option<V>,
    later: Option<V>,
    /** seconds till the next cleaning and since this one began, below zero = none */
    clean: f32,
    scrub: f32,
    /** has eaten: cleans herself as soon as she sits still */
    soiled: bool,
    /** plays dead in the web */
    limp: f32,
    /** how much of the old thread she has wound up */
    reel: f32,
    /** 1 = the pose on an edge; her place on the way round the screen, where to, the turn of the edge, which way she looks, how long she sits */
    wall: f32,
    ep: f32,
    aim: f32,
    th: f32,
    phi: f32,
    sat: f32,
    floor: f32,
    /** what is left of a jump between two poses */
    slip: V,
    slips: bool,
    /** where each claw was from the body */
    claws: [V; 8],
    was_leg: [[V; 6]; 8],
}
fn sd(i: usize) -> f32 {
    1. - 2. * (i % 2) as f32
}
fn mix(a: V, b: V, k: f32) -> V {
    a + (b - a) * k
}
/// the camera of the desktop looks from (0, -17, 30) to the middle
fn basis() -> M {
    let n = V(0., -17., 30.).unit();
    let x = V(1., 0., 0.);
    [x, n.cross(x), n]
}
fn near(from: f32, to: f32, most: f32) -> f32 {
    from + (to - from).clamp(-most, most)
}
impl Widow {
    pub fn new(seed: u64) -> Widow {
        let z = V(0., 0., 0.);
        Widow {
            own: 0,
            near: None,
            act: Own::No,
            at: 0.,
            pause: 6.,
            turns: 0,
            luck: Dice(seed.wrapping_mul(7919) | 1),
            ex: 0.,
            esw: 0.,
            at_side: 1.,
            patch: 0.,
            tremble: 0.,
            front: None,
            spot_at: None,
            work: 0.,
            done: false,
            shift: V(0., 0., 0.),
            reach: 0.,
            knot: (V(0., 0., 0.), V(0., 0., 0.)),
            silk: [[(V(0., 0., 0.), V(0., 0., 0.)); 2]; 2],
            tied: false,
            aimed: false,
            seat: None,
            figs: false,
            req: -1,
            kd: 0,
            tm: 0.,
            spin: 0.,
            hush: 0.,
            dsw: 0.,
            deep: 0.,
            trail: (0., 0.),
            quirk: Habit::new(seed.wrapping_mul(2654435761) >> 7),
            strokes: [crate::beast::Stroke::new(); 8],
            jerks: false,
            does: Do::Drop,
            clock: 0.,
            t: 0.,
            wait: 16.,
            x: 3.5,
            len: 0.4,
            want: 5.2,
            goal: z,
            room: V(12., 8., 0.),
            swing: 0.,
            sv: 0.,
            pull: 0.,
            side: 0.,
            flip: 0.,
            curl: 0.,
            dir: 1.,
            feet: [z; 8],
            grip: [0.; 8],
            body: z,
            haste: 1.,
            asleep: false,
            stays: false,
            fangs: V(0., 0., 0.),
            dice: Dice(seed | 1),
            limbs: vec![],
            balls: vec![],
            fresh: true,
            dances: false,
            dance: 0.,
            beat: 0.,
            nest: None,
            web: 0.,
            head: -PI / 2.,
            v: 0.,
            hold: [z; 8],
            from: [z; 8],
            prog: [1.; 8],
            onto: false,
            climbs: false,
            then: None,
            later: None,
            clean: 20.,
            scrub: -1.,
            soiled: false,
            limp: 0.,
            reel: 0.,
            wall: 0.,
            ep: 0.,
            aim: 0.,
            th: 0.,
            phi: 0.,
            sat: 0.,
            floor: -99.,
            slip: z,
            slips: false,
            led: None,
            held: None,
            at_prey: z,
            grab: 0.,
            claws: [z; 8],
            was_leg: [[z; 6]; 8],
        }
    }
    fn go(&mut self, d: Do) {
        self.does = d;
        self.clock = 0.;
    }
    /// begins, goes on with or drops what is her nature's own; gives what it adds: length of thread, swing, legs folded and moved, head up, shake of the silk
    fn nature(&mut self, dt: f32, busy: bool) -> ([f32; 8], [V; 8], f32, f32) {
        let (mut tuck, mut adj, mut flip, mut wave) = ([0f32; 8], [V(0., 0., 0.); 8], 0f32, 0f32);
        let web = self.does == Do::Web && !self.onto && self.v < 0.05 && self.web >= 1. /* most of her hour is in her web */;
        let free = !busy
            && (web || self.does == Do::Hang && self.side < 0.05)
            && !self.dances
            && self.dance < 0.02
            && self.limp <= 0.
            && self.grab == 0.
            && !self.asleep
            && self.scrub < 0.;
        if !free {
            self.act = Own::No;
            self.pause = self.pause.max(2.);
        } else if matches!(self.own, 1 | 3) {
            self.pause -= dt;
            let near = self.near.map_or(false, |(x, y)| x.hypot(y) < 6.);
            if self.act == Own::No
                && self.clock > 1.
                && self.quirk.still()
                && (self.pause <= 0. || near && self.pause <= if self.own == 1 { 7. } else { 4. })
            {
                self.turns += 1;
                self.at = 0.;
                let x = self.luck.one();
                self.act = if self.own == 1 {
                    if near {
                        if self.turns % 2 == 0 {
                            Own::Shake
                        } else {
                            Own::Lunge
                        }
                    } else if x < 0.30 {
                        Own::Shake
                    } else if x < 0.55 {
                        Own::Lunge
                    } else {
                        self.quirk.ask();
                        Own::No
                    }
                } else if near {
                    Own::Knot
                } else if x < 0.45 {
                    if web {
                        Own::Mend /* in the web she has no thread to come down on */
                    } else {
                        Own::Steps
                    }
                } else if x < 0.90 {
                    Own::Mend
                } else {
                    Own::Knot
                };
                self.at_side =
                    self.near
                        .map_or(if self.luck.one() < 0.5 { 1. } else { -1. }, |(x, _)| {
                            if x < 0. {
                                -1.
                            } else {
                                1.
                            }
                        });
                self.pause = self.act.long()
                    + if self.own == 1 {
                        self.luck.from(8., 16.)
                    } else {
                        self.luck.from(9., 18.)
                    };
            }
        }
        let (mut ex, mut esw) = (0f32, 0f32);
        self.tremble = 0.;
        self.work = 0.;
        if self.act != Own::No {
            self.at += dt;
            let t = self.at;
            self.clock = self.clock.min(if web { 99. } else { 5. });
            // in the web she turns on the mouse before she does anything to it
            if web && self.own == 1 && !(self.act == Own::Lunge && t > 0.34) {
                if let Some((x, y)) = self.near.filter(|n| n.0.hypot(n.1) < 9.) {
                    let turn = around(y.atan2(x) - self.head);
                    self.head += turn.clamp(-5. * dt, 5. * dt);
                }
            }
            let up = |most: f32| most.min((self.len - 1.5).max(0.));
            let ramp = |from: f32, long: f32| smooth(((t - from) / long).clamp(0., 1.));
            match self.act {
                Own::Shake => {
                    let env = ramp(0., 0.15)
                        * (1. - ramp(2.0, 0.4))
                        * (1. - 0.9 * ramp(0.95, 0.1) * (1. - ramp(1.3, 0.1)));
                    esw = 0.20 * env * (t * 15.).sin();
                    ex = 0.30 * env * (t * 15.).cos().abs();
                    wave = env * (t * 37.).sin();
                    if web {
                        esw *= 2.2;
                        ex *= 1.7;
                        self.tremble = env;
                    }
                    let high = ramp(0., 0.2) * (1. - ramp(2.0, 0.4));
                    if web {
                        for i in 4..8 {
                            adj[i] = V(if i < 6 { -0.10 } else { -0.35 }, 0.55 * sd(i), 0.) * high
                                + V(0., 0., 0.30 * (high * PI).sin());
                        }
                    }
                    for i in 0..4 {
                        let k = if i < 2 { 1. } else { 0.5 };
                        adj[i] = V(0.20, 0.85 * sd(i), 0.55) * (high * k) /* spread wide: she shows what she has */ + V(0.30 * env * (t * 30. + i as f32 * 2.).sin(), 0., 0.) * k;
                    }
                }
                Own::Lunge => {
                    let gather = ramp(0., 0.3) * (1. - ramp(0.34, 0.08));
                    let out = ramp(0.34, 0.11) * (1. - ramp(0.80, 0.65));
                    ex = -up(0.6) * gather + 2.0 * out;
                    esw = self.at_side * 0.30 * out;
                    if web {
                        ex = -up(0.9) * gather;
                        esw = 0.;
                        if t > 0.36 && t < 0.56 {
                            self.tremble = 1.;
                        } else if t > 1.0 && t < 1.2 {
                            self.tremble = 0.45;
                        }
                    }
                    for i in 0..8 {
                        if i < 4 {
                            tuck[i] = 0.45 * gather;
                            adj[i] = V(0.65, if i < 2 { 0.55 } else { 0.65 } * sd(i), 0.25) * out;
                        } else if i != 6 {
                            adj[i] = V(-0.35, 0.10 * sd(i), 0.) * out;
                        }
                    }
                    if web {
                        adj = [V(0., 0., 0.); 8];
                        for i in 0..4 {
                            adj[i] = if i < 2 {
                                V(0.45, 1.05 * sd(i), 0.75)
                            } else {
                                V(0.15, 0.45 * sd(i), 0.)
                            } * out;
                        }
                    }
                }
                Own::Knot => {
                    let high = up(1.9);
                    let back = (ramp(6.6, 0.4) + ramp(7.6, 0.4) + ramp(8.6, 0.4)) / 3.;
                    ex = -high * ramp(0., 0.45) * (1. - back);
                    esw = 0.006 * (t * 47.).sin() * ramp(0.3, 0.2) * (1. - ramp(2.4, 0.4));
                    for (k, i) in [0usize, 1, 2, 3, 4, 5, 7].into_iter().enumerate() {
                        let from = 2.8 + 0.50 * k as f32;
                        tuck[i] = ramp(0., 0.25) * (1. - ramp(from, 0.40));
                        adj[i] = V(0.60, 0.40 * sd(i), 0.20) * /* feels about before it stays out */ (((t - from) / 0.55).clamp(0., 1.) * PI).sin();
                    }
                    tuck[6] = 0.5 * ramp(0., 0.25) * (1. - ramp(6.0, 0.4));
                }
                Own::Steps => {
                    let high = up(2.2);
                    flip = if t < 1.6 { 1. } else { 0. };
                    if t < 1.6 {
                        self.pull += dt * 7.;
                    }
                    let down: f32 = (0..4)
                        .map(|k| ramp(2.8 + 1.5 * k as f32, 0.35))
                        .sum::<f32>()
                        / 4.;
                    ex = -high * ramp(0.3, 1.3) * (1. - down);
                    for k in 0..4 {
                        let u = (t - (2.0 + 1.5 * k as f32)) / 0.8;
                        if u > 0. && u < 1. {
                            let i = k % 2;
                            adj[i] = V(0.95, 0.10 * sd(i), 0.20) * (u * PI).sin();
                        }
                    }
                }
                Own::Mend => {
                    let high = up(1.1);
                    flip = if t < 5.4 { 1. } else { 0. };
                    if t > 0.5 && t < 2.0 {
                        self.pull += dt * 3.5;
                    }
                    ex = -high * ramp(0.5, 1.5) * (1. - ramp(5.6, 1.2));
                    let work = ramp(2.0, 0.3) * (1. - ramp(5.0, 0.4));
                    wave = 0.12 * work * (t * 9.).sin();
                    self.work = work;
                    self.patch = ramp(2.0, 2.8);
                    for i in 0..2 {
                        let a = t * 9. + i as f32 * PI;
                        adj[i] = V(0.28 * a.sin(), 0.20 * a.cos() * sd(i), 0.) * work;
                        if web {
                            adj[i] = V(
                                -0.15 + 0.30 * a.sin(),
                                (-0.55 + 0.20 * a.cos()) * sd(i),
                                0.15,
                            ) * work; /* in the web both claws meet at the torn place */
                        }
                    }
                    for i in [4usize, 5, 7] {
                        adj[i] = V(0.16 * (t * 4.5 + i as f32).sin(), 0., 0.) * work;
                    }
                }
                Own::No => {}
            }
            if t >= self.act.long() {
                if self.act == Own::Mend && web {
                    self.done = true;
                }
                self.act = Own::No;
            }
        }
        if self.act != Own::Mend {
            self.patch = (self.patch - dt * 0.35).max(0.);
            self.spot_at = None;
            self.front = None;
        }
        {}
        let k = ez(dt, if self.act == Own::Lunge { 40. } else { 18. });
        self.ex += (ex - self.ex) * k;
        self.esw += (esw - self.esw) * k;
        if self.act == Own::No && self.ex.abs() < 0.003 && self.esw.abs() < 0.002 {
            self.ex = 0.;
            self.esw = 0.;
        }
        (tuck, adj, flip, wave)
    }
    fn send(&mut self, g: V) {
        self.goal = g;
        self.want = (self.room.1 - g.1).clamp(2.6, self.room.1 * 2. - 2.2);
        let go = if (g.0 - self.x).abs() < 0.7 {
            Do::Drop
        } else {
            Do::Climb
        };
        self.go(go);
    }
    fn inside(&self, g: V, more: f32) -> bool {
        self.nest.map_or(false, |(a, b)| {
            g.0 > a.0 - more && g.0 < b.0 + more && g.1 > a.1 - more && g.1 < b.1 + more
        })
    }
    /// from the thread onto the web and back: the body stays where it is
    fn enter(&mut self, g: V) {
        if self.does != Do::Web {
            let a = self.frame()[0];
            self.head = a.1.atan2(a.0);
            self.v = 0.;
            self.hold = self.feet;
            self.from = self.feet;
            self.prog = [1.; 8];
        }
        self.goal = g;
        self.climbs = false;
        self.onto = false;
        self.later = None;
        self.go(Do::Web);
    }
    /// the way of the body round the screen, clockwise from the left upper corner: half the width, top, bottom
    fn round(&self) -> (f32, f32, f32) {
        let r = self.room;
        (r.0 - 0.74, r.1 - 0.74, self.floor.max(-r.1) + 0.74)
    }
    /// a place on that way: the point, into the screen, the turn of the edge
    fn spot(&self, p: f32) -> (V, V, f32) {
        let (x, t, b) = self.round();
        let (w, h) = (2. * x, t - b);
        let p = p.rem_euclid(2. * (w + h));
        if p < w {
            (V(p - x, t, 0.), V(0., -1., 0.), 0.)
        } else if p < w + h {
            (V(x, t - (p - w), 0.), V(-1., 0., 0.), -PI / 2.)
        } else if p < 2. * w + h {
            (V(x - (p - w - h), b, 0.), V(0., 1., 0.), -PI)
        } else {
            (V(-x, b + p - 2. * w - h, 0.), V(1., 0., 0.), PI / 2.)
        }
    }
    fn param(&self, v: V) -> f32 {
        let (x, t, b) = self.round();
        let (w, h) = (2. * x, t - b);
        let (q, y) = (v.0.clamp(-x, x), v.1.clamp(b, t));
        let d = [t - v.1, x - v.0, v.1 - b, v.0 + x];
        let i = (0..4).fold(0, |k, i| if d[i] < d[k] { i } else { k });
        match i {
            0 => q + x,
            1 => w + t - y,
            2 => w + h + x - q,
            _ => 2. * w + h + y - b,
        }
    }
    fn way(&self, from: f32, to: f32) -> f32 {
        let (x, t, b) = self.round();
        let all = 2. * (2. * x + t - b);
        let d = (to - from).rem_euclid(all);
        if d > all / 2. {
            d - all
        } else {
            d
        }
    }
    /// takes hold of the edge where she is; `at_once`: from the web, else she comes up on her thread and nothing of the hanging pose may change in one frame
    fn hold_on(&mut self, at_once: bool) {
        self.ep = self.param(if at_once {
            self.body
        } else {
            V(self.x, self.room.1 + 99., 0.)
        });
        self.th = self.spot(self.ep).2;
        self.phi = if self.way(self.ep, self.aim) >= 0. {
            0.
        } else {
            PI
        };
        self.onto = false;
        self.wall = 1.;
        if at_once {
            self.slip = self.body;
            self.slips = true;
            self.side = 1.;
            self.flip = 0.;
            self.swing = 0.;
            self.sv = 0.;
            self.len = 0.95;
            self.x = self.body.0;
        }
        self.go(Do::Rim);
    }
    /// along the edges to the place nearest to the point
    fn along(&mut self, g: V) {
        self.aim = self.param(g);
        match self.does {
            Do::Rim => {}
            Do::Web => {
                if !self.onto {
                    let b = self.param(self.body);
                    self.goal = self.spot(b).0;
                    self.onto = true;
                    self.go(Do::Web);
                }
            }
            Do::Cross => {
                self.hold_on(false);
            }
            Do::Climb => {
                self.onto = true;
            }
            _ => {
                self.onto = true;
                self.go(Do::Climb);
            }
        }
    }
    /// she can only hang from the upper edge: along the edges up there, and down on a thread
    fn up(&mut self, then: Option<V>) {
        let r = self.room;
        let g = then.unwrap_or(V(
            (self.body.0 - self.body.0.signum() * 3.5).clamp(-r.0 + 2., r.0 - 2.),
            r.1 - 4.5,
            0.,
        ));
        if then.is_some() || !self.climbs {
            self.then = Some(g);
            self.climbs = true;
            self.later = None;
            self.along(V(g.0, r.1 + 99., 0.));
        }
    }
    /// how she lies: ahead, left, up (the back)
    fn frame(&self) -> M {
        let (fig, sw) = (
            if self.kd == 0 { self.dance } else { 0. },
            self.swing + self.dsw + self.esw,
        );
        let spin = fig * 0.95 * (self.beat * PI / 2.).sin()
            + 0.38 * (self.t * 0.43).sin() * (1. - self.side)
            + sw * 1.2;
        let down = V(sw.sin(), -sw.cos(), 0.);
        let f = smooth(self.flip) * PI + fig * 0.30 * (self.beat * PI).sin();
        let hang = down * f.cos() + V(down.1, -down.0, 0.) * -f.sin();
        let away = (V(0., 0., -1.) + V(-down.1, down.0, 0.) * spin.sin()).unit();
        let k = smooth(self.side);
        let w = smooth(self.wall);
        let (sn, cs) = self.th.sin_cos();
        let a = (mix(
            hang,
            mix(
                V(self.dir, 0.06, 0.),
                V(cs, sn, 0.) * self.phi.cos() + V(0., 0., self.phi.sin()),
                w,
            ),
            k,
        ))
        .unit();
        let u = mix(
            away,
            mix(
                V(0., -0.80, -0.62),
                V(sn, -cs, 0.) * 0.80 + V(0., 0., -0.62),
                w,
            ),
            k,
        );
        let u = (u - a * u.dot(a)).unit();
        let k = smooth(self.web);
        let a = mix(
            a,
            {
                let h = self.head + fig * 0.42 * (self.beat * PI / 2.).sin();
                V(h.cos(), h.sin(), 0.)
            },
            k,
        )
        .unit();
        let u = mix(u, V(0., 0., -1.), k);
        let u = (u - a * u.dot(a)).unit();
        let turn = self.spin * (1. - k); /* the plate of the microwave: all of her round the line of the thread */
        let (sn, cs) = turn.sin_cos();
        let round = |v: V| v * cs + down.cross(v) * sn + down * (down.dot(v) * (1. - cs));
        let (a, u) = if turn != 0. {
            (round(a), round(u))
        } else {
            (a, u)
        };
        [a, u.cross(a), u]
    }
    fn chain(root: V, tip: V, l: [f32; 5], pole: V) -> [V; 6] {
        let toe = (tip - root).unit();
        let g = tip - toe * l[4] - root;
        let (a, b) = (l[0] + l[1] * 0.94, l[2] + l[3]);
        let d = g.len().clamp((a - b).abs() + 0.05, (a + b) * 0.985);
        let x = (a * a - b * b + d * d) / (2. * d);
        let y = (a * a - x * x).max(0.).sqrt();
        let g = g.unit();
        let n = (pole - g * g.dot(pole)).unit();
        let knee = root + g * x + n * y;
        let ankle = root + g * d;
        let (up, dn) = ((knee - root).unit(), (ankle - knee).unit());
        [
            root,
            root + up * l[0] + n * 0.03,
            knee,
            knee + dn * l[2] + n * 0.045,
            ankle,
            ankle + toe * l[4],
        ]
    }
}
impl Animal for Widow {
    fn rush(&mut self, k: f32) {
        self.haste = 0.75 + 0.25 * k;
    }
    fn sleep(&mut self, yes: bool) {
        self.asleep = yes;
    }
    fn stay(&mut self, yes: bool) {
        self.stays = yes;
    }
    fn dance(&mut self, on: bool) {
        self.figs = on;
        self.dances = on;
        self.req = -1;
    }
    fn shake(&mut self, on: bool) {
        self.figs |= on;
        self.dances |= on;
    }
    fn meme(&mut self, n: i32) {
        self.req = match n {
            3 => 4,
            10 => 9,
            11 => 10,
            12 => 11,
            _ => -1,
        };
        self.dances = self.figs || n > 0;
    }
    /// what she can dance where she is now, as numbers of memes: 3 microwave, 10 yo-yo, 11 swing, 12 harp; a real one only plucks her silk
    fn repertoire(&self) -> &'static [i32] {
        /* the harp is played on a cobweb, and macOS has none yet */
        if !crate::sys::GUESTS {
            if self.jerks {
                &[]
            } else {
                &[0, 3, 10, 11]
            }
        } else if self.jerks {
            &[12]
        } else if self.does == Do::Web && !self.onto {
            &[0, 12]
        } else {
            &[0, 3, 10, 11]
        }
    }
    /* only on the threads of her web can she be led; elsewhere the hunt sends her as with a call */
    fn drive(&mut self, to: V, _: f32, look: V, _: f32) -> bool {
        let ok = self.does == Do::Web && !self.onto && self.limp <= 0.;
        if ok {
            self.led = Some((to, look));
        }
        ok
    }
    fn prey(&mut self, at: V) {
        self.held = Some(at);
    }
    fn step(&mut self, dt: f32, touch: Option<V>) {
        let led = self.led.take();
        if let Some((to, look)) = led {
            if self.does == Do::Web {
                self.goal = V(to.0, to.1, self.body.2);
                if (self.goal - self.body).flat().len() <= 0.08 {
                    let d = look - self.body;
                    let turn = around(d.1.atan2(d.0) - self.head);
                    self.head += turn.clamp(-5. * dt, 5. * dt);
                }
            }
        }
        match self.held.take() {
            Some(at) => {
                self.at_prey = at;
                self.grab += (1. - self.grab) * ez(dt, 12.);
            }
            None => {
                self.grab -= self.grab * ez(dt, 6.);
                if self.grab < 0.01 {
                    self.grab = 0.;
                }
            }
        }
        let quick = self.haste;
        self.t += dt;
        self.clock += dt;
        let mut was = self.x;
        let there = self.does == Do::Web && !self.onto && self.v < 0.3 && self.limp <= 0.;
        let asked = if self.jerks {
            11
        } else if self.req >= 0 {
            self.req as usize
        } else {
            0
        };
        if led.is_some()
            || self.grab > 0.
            || self.limp > 0.
            || touch.is_some()
            || matches!(self.does, Do::Dead)
        {
            self.hush = 2.5;
        }
        self.hush -= dt;
        if asked != self.kd && self.dance < 0.02 && self.dances {
            self.kd = asked;
            self.beat = 0.;
        }
        let fits = match self.kd {
            0 => self.does == Do::Hang || there,
            11 => there || self.does == Do::Hang,
            _ => self.does == Do::Hang,
        };
        let on = self.dances && asked == self.kd && fits && self.hush <= 0.;
        self.dance += (on as i32 as f32 - self.dance)
            * ez(
                dt,
                if on {
                    3.
                } else if self.hush > 0. {
                    9.
                } else {
                    4.
                },
            );
        if self.dance < 0.02 {
            self.tm = 0.;
            self.tied = false;
        } else {
            self.tm += dt;
        }
        // the harp is played on the cobweb: if there is one, she goes there
        if self.dances
            && asked == 11
            && !self.jerks
            && self.does != Do::Web
            && self.does != Do::Dead
            && !self.onto
            && self.later.is_none()
        {
            if let Some((a, b)) = self.nest {
                let g = self
                    .seat
                    .unwrap_or(V((a.0 + b.0) / 2., (a.1 + b.1) / 2., 0.));
                self.climbs = false;
                self.later = Some(g);
                self.along(g);
            }
        }
        /* in the web but with no thread under her claws: she moves in among them */
        if self.dances
            && asked == 11
            && self.does == Do::Web
            && !self.onto
            && !self.tied
            && self.hush <= 0.
        {
            if let Some(g) = self.seat {
                if (g - self.body).flat().len() > 0.8 {
                    self.goal = V(g.0, g.1, self.body.2);
                }
            }
        }
        self.aimed = false;
        if asked == 11 && self.kd == 11 && self.does == Do::Web && !self.onto && self.hush <= 0. {
            if let (Some((a, b)), Some(g)) = (self.nest, self.seat) {
                if (g - self.body).flat().len() <= 0.8 {
                    let near = |p: f32, q: f32, at: f32| {
                        if (p - at).abs() < (q - at).abs() {
                            p
                        } else {
                            q
                        }
                    };
                    let d = V(near(a.0, b.0, g.0), near(a.1, b.1, g.1), 0.) - self.body;
                    let turn = around(d.1.atan2(d.0) - self.head);
                    self.head += turn.clamp(-2.5 * dt, 2.5 * dt);
                    self.aimed =
                        turn.abs() < 0.05 && self.v < 0.05 && self.prog.iter().all(|p| *p >= 1.);
                }
            }
        }
        // yo-yo, swing and turning, all from the seconds of the dance
        let e = smooth(self.dance.clamp(0., 1.));
        let (deep, dsw) = match self.kd {
            9 => {
                let u = (self.tm / 2.5).fract();
                let d = if u < 0.35 {
                    (u / 0.35) * (u / 0.35)
                } else if u < 0.65 {
                    let q = (u - 0.35) / 0.3;
                    1. + 0.16 * (q * PI * 3.).sin() * (1. - q)
                } else {
                    1. - smooth((u - 0.65) / 0.35)
                };
                (
                    e * d * (2. * self.room.1 - self.len - 2.4).clamp(0., 4.5),
                    0.,
                )
            }
            10 => {
                let p = 1.8;
                let c = self.tm % (6. * p);
                let env = smooth((c / (3. * p)).min(1.))
                    * (1. - smooth(((c - 4. * p) / (2. * p)).clamp(0., 1.)));
                let most = ((self.room.0 - self.x.abs() - 1.2) / self.len.max(1.))
                    .clamp(0.1, 0.65)
                    .asin();
                (0., e * most * env * (self.tm * 2. * PI / p).sin())
            }
            _ => (0., 0.),
        };
        let fade = ez(dt, 10.);
        let (deep, dsw) = if self.kd == 9 || self.kd == 10 {
            if on {
                (deep, dsw)
            } else {
                (self.deep * (1. - fade * 0.25), self.dsw * (1. - fade * 0.5))
            }
        } else {
            (self.deep * (1. - fade), self.dsw * (1. - fade))
        };
        let want = (
            (-(deep - self.deep) / dt.max(1e-3) * 0.09).clamp(-0.45, 0.45),
            ((dsw - self.dsw) / dt.max(1e-3) * 0.28).clamp(-0.45, 0.45),
        );
        self.trail = (
            self.trail.0 + (want.0 - self.trail.0) * ez(dt, 9.),
            self.trail.1 + (want.1 - self.trail.1) * ez(dt, 9.),
        );
        self.deep = deep;
        self.dsw = dsw;
        if self.kd == 4 && on {
            self.spin = (self.spin + 2.3 * dt * (self.tm * 1.5).min(1.)) % (2. * PI);
        } else if self.spin != 0. {
            self.spin -= around(self.spin) * ez(dt, 5.);
            if around(self.spin).abs() < 0.01 {
                self.spin = 0.;
            }
        }
        let fig = if self.kd == 0 { self.dance } else { 0. };
        if self.dances {
            self.beat += dt * 1.9;
            self.clock = self.clock.min(if self.does == Do::Hang { 5. } else { 99. });
        }
        if let Some(g) = touch {
            if (g - self.body).flat().len() < 1.15 {
                if matches!(self.does, Do::Web | Do::Rim) {
                    self.limp = 3.4;
                    if self.does == Do::Web && !self.onto {
                        self.goal = self.body;
                    }
                } else if self.does != Do::Dead {
                    self.want = (self.len + 2.4).min(self.room.1 * 2. - 1.6);
                    self.go(Do::Dead);
                }
            } else if self.does != Do::Dead {
                if self.inside(g, 0.7) {
                    if self.inside(self.body, 2.3) {
                        self.enter(g);
                    } else {
                        self.climbs = false;
                        self.later = Some(g);
                        self.along(g);
                    }
                } else if matches!(self.does, Do::Web | Do::Rim) {
                    self.up(Some(g));
                } else {
                    self.onto = false;
                    self.later = None;
                    self.send(g);
                }
            }
        }
        let (mut side, mut flip, mut curl) = (0., 0., 0.);
        let (tuck, adj, head_up, wave) =
            self.nature(dt, led.is_some() || touch.is_some() || self.held.is_some());
        match self.does {
            Do::Hang if !self.dances && self.clock > 0.15 && self.inside(self.body, 0.7) => {
                let p = self.body;
                self.enter(p);
            }
            Do::Hang => {
                if self.clock > self.wait && !self.asleep && !self.stays {
                    self.wait = self.dice.from(14., 30.);
                    let r = self.room;
                    let g = if self.dice.one() < 0.5 {
                        V(self.x, self.dice.from(-r.1 * 0.7, r.1 * 0.6), 0.)
                    } else {
                        V(
                            self.dice.from(-r.0 * 0.8, r.0 * 0.8),
                            self.dice.from(-r.1 * 0.6, r.1 * 0.6),
                            0.,
                        )
                    };
                    self.send(g);
                }
            }
            Do::Climb => {
                flip = 1.;
                if self.flip > 0.6 {
                    self.pull += dt * 7.5 * quick;
                    self.len -= dt * quick * (2.1 + 1.5 * self.pull.sin());
                }
                if self.len < 1.5 {
                    if self.onto {
                        self.hold_on(false);
                    } else {
                        self.go(Do::Cross);
                    }
                }
            }
            Do::Cross => {
                side = 1.;
                self.dir = (self.goal.0 - self.x).signum();
                if self.side > 0.55 {
                    self.x = near(self.x, self.goal.0, dt * 2.7 * quick);
                }
                self.len = near(self.len, 0.95, dt * 2.);
                if (self.goal.0 - self.x).abs() < 0.05 {
                    self.go(Do::Drop);
                    self.sv += self.dir * 0.35;
                }
            }
            Do::Drop => {
                let d = self.want - self.len;
                self.len += d
                    .clamp(-1.8, (0.5 + self.clock * 5.).min(4.2 * quick))
                    .clamp(-d.abs() * 3., d.abs() * 3.)
                    * dt;
                if d < -0.3 {
                    flip = 1.;
                    self.pull += dt * 7.;
                }
                if d.abs() < 0.06 {
                    self.sv += 0.10;
                    self.go(Do::Hang);
                }
            }
            Do::Web => {
                let d = (self.goal - self.body).flat();
                let l = d.len();
                let mut want = 0.;
                if self.limp > 0. {
                    self.limp -= dt;
                    curl = 1.;
                    if self.limp <= 0. {
                        self.hold = self.feet;
                        self.from = self.feet;
                    }
                } else if l > if led.is_some() { 0.08 } else { 0.25 } {
                    let turn = around(d.1.atan2(d.0) - self.head);
                    self.head += turn.clamp(-6. * dt, 6. * dt);
                    want = (2.7 * quick).min(l * 5.)
                        * turn.cos().max(0.).powi(2)
                        * (0.85 + 0.15 * (self.t * 5.).sin());
                }
                self.v += (want - self.v) * ez(dt, 12.);
                if l <= 0.25 && self.v < 0.05 {
                    self.v = 0.;
                }
                if self.onto {
                    if l <= 0.3 {
                        self.hold_on(true);
                        side = 1.;
                    }
                } else if self.nest.is_none() {
                    let b = self.body;
                    self.climbs = false;
                    self.along(b);
                }
            }
            Do::Rim => {
                side = 1.;
                self.wall = 1.;
                self.len = near(self.len, 0.95, dt * 2.);
                if self.dances
                    && !self.climbs
                    && !(asked == 11 && !self.jerks && self.nest.is_some())
                {
                    self.up(None);
                }
                let d = self.way(self.ep, self.aim);
                if self.limp > 0. {
                    self.limp -= dt;
                    curl = 1.;
                } else if d.abs() > 0.05 {
                    self.sat = 0.;
                    let look = if d > 0. { 0. } else { PI };
                    self.phi = near(self.phi, look, dt * 9.);
                    let go = (self.phi.cos() * d.signum()).max(0.);
                    self.ep += d.signum()
                        * (dt * 2.7 * quick * go * (0.85 + 0.15 * (self.t * 5.).sin()))
                            .min(d.abs());
                } else {
                    self.sat += dt;
                    if self.climbs {
                        if self.side > 0.995
                        /* the thread starts from a new place: the body must be all on the edge by then */
                        {
                            self.climbs = false;
                            let g = self.then.take().unwrap_or(self.body);
                            let top = self.room.1;
                            self.x = self.body.0;
                            was = self.x;
                            self.goal = g;
                            self.want = (top - g.1).clamp(2.6, top * 2. - 2.2);
                            self.dir = self.phi.cos().signum();
                            self.go(Do::Drop);
                        }
                    } else if let Some(g) = self.later {
                        if self.inside(self.body, 2.3) {
                            self.enter(g);
                        }
                    }
                }
                let turn = around(self.spot(self.ep).2 - self.th);
                self.th += turn.clamp(-dt * 8., dt * 8.);
            }
            Do::Dead => {
                curl = 1.;
                self.len += ((self.want - self.len) * ez(dt, 5.5)).clamp(-11. * dt, 11. * dt);
                if self.clock > 3.6 {
                    curl = 0.;
                }
                if self.clock > 4.6 {
                    self.want = (self.len - 2.4).max(2.6);
                    self.go(Do::Drop);
                }
            }
        }
        flip = f32::max(flip, head_up);
        self.side += (side - self.side) * ez(dt, 5.);
        self.flip += (flip - self.flip) * ez(dt, 4.);
        self.curl += (curl - self.curl) * ez(dt, if curl > self.curl { 16. } else { 3.5 });
        let sits = self.does == Do::Web;
        let edge = self.does == Do::Rim || self.does == Do::Cross;
        if self.does != Do::Rim && self.side < 0.05 || self.does == Do::Cross {
            self.wall = 0.;
        }
        if edge && self.web > 0. {
            self.web = (self.web - dt * 3.).max(0.);
            if self.web == 0. {
                self.head = -PI / 2.;
            }
        } else if !sits {
            let turn = around(-PI / 2. - self.head);
            self.head += turn.clamp(-7. * dt, 7. * dt);
            if turn.abs() < 0.6 {
                self.web = (self.web - dt * 2.5).max(0.);
            }
        } else {
            self.web = (self.web + dt * 3.).min(1.);
        }
        self.reel = if sits || self.does == Do::Rim {
            (self.reel + dt * 0.7).min(1.)
        } else {
            (self.reel - dt * 4.).max(0.)
        };
        let w = (9. / self.len.max(0.8)).sqrt().min(2.4);
        self.sv +=
            (-w * w * self.swing - 0.55 * self.sv - (self.x - was) / dt.max(1e-3) * 0.05) * dt;
        self.swing += self.sv * dt;
        self.swing = self.swing.clamp(-0.5, 0.5);
        let top = self.room.1;
        if on && self.kd == 0 {
            self.sv +=
                dt * 0.55 * (self.t * w).sin().signum() * (0.22 - self.swing.abs()).max(0.) * 4.;
        }
        let long = self.len + fig * 0.32 * (self.beat * PI).sin().abs() + self.deep + self.ex;
        let hang = V(
            self.x + (self.swing + self.dsw + self.esw).sin() * long,
            top - (self.swing + self.dsw + self.esw).cos() * long,
            0.,
        );
        let line = top - 0.12;
        self.body = if sits {
            self.body + V(self.head.cos(), self.head.sin(), 0.) * (self.v * dt)
        } else {
            mix(
                hang,
                mix(
                    V(self.x, line - 0.62, 0.),
                    self.spot(self.ep).0,
                    smooth(self.wall),
                ),
                smooth(self.side),
            )
        };
        if self.slip.len() > 0. && !sits {
            if self.slips {
                self.slips = false;
                self.slip = self.slip - self.body;
            } else {
                self.slip = self.slip * (1. - ez(dt, 6.));
            }
            if self.slip.len() < 0.004 {
                self.slip = V(0., 0., 0.);
            }
            self.body = self.body + self.slip;
        }
        let m = self.frame();
        let o = self.body
            + V(self.head.cos(), self.head.sin(), 0.)
                * (self.web * fig * 0.20 * (self.beat * PI).sin());
        let k = smooth(self.side);
        let c = self.curl;
        let climb = smooth(self.flip) * (1. - k);
        let mut l = std::mem::take(&mut self.limbs);
        let mut bs = std::mem::take(&mut self.balls);
        l.clear();
        bs.clear();
        let b = basis();
        let put = |v: V| out(&b, v);
        // filled in below, once the body has found its place
        if sits {
            let on = V(self.head.cos(), self.head.sin(), 0.);
            let left = V(-on.1, on.0, 0.);
            let busy =
                [0, 1].map(|n| (0..8).any(|i| self.prog[i] < 1. && (i / 2 + i % 2) % 2 == n));
            for i in 0..8 {
                let h = HOME[i / 2];
                let home = o + on * (h.0 + self.v * 0.13) + left * (-h.1 * sd(i)) + V(0., 0., 0.30);
                if self.prog[i] >= 1. {
                    let off = (home - self.hold[i]).len();
                    if off > if self.v > 0.05 { 0.48 } else { 0.22 }
                        && !busy[1 - (i / 2 + i % 2) % 2]
                    {
                        self.from[i] = self.hold[i];
                        self.prog[i] = 0.;
                    }
                }
                if self.prog[i] < 1. {
                    self.prog[i] = (self.prog[i] + dt / (0.17 / quick.max(1.))).min(1.);
                    self.hold[i] = mix(self.from[i], home, smooth(self.prog[i]));
                }
            }
        }
        // in the web or on her thread she cleans herself: the front legs one after another through the mouth, claw last
        let rests = if sits {
            !self.onto && self.v == 0. && self.web >= 1.
        } else {
            self.does == Do::Hang
                && self.clock > 1.5
                && self.side < 0.01
                && self.flip < 0.01
                && self.dance < 0.02
        };
        let calm = rests && self.limp <= 0. && !self.dances && !self.asleep;
        if !calm {
            self.scrub = -1.;
            self.clean = if self.soiled { 1.2 } else { self.clean.max(5.) };
        } else if self.scrub < 0. {
            if self.quirk.still() {
                self.clean -= dt;
            }
            if self.clean < 0. {
                self.scrub = 0.;
                self.soiled = false;
                self.clean = self.dice.from(50., 120.);
            }
        } else {
            self.scrub += dt;
            if self.scrub > 4. * 3.2 {
                self.scrub = -1.;
            }
        }
        // her habit: she plucks, to learn who is on the silk. On her thread the hind legs give it sharp tugs and she bounces; in the web the front claws pull the threads in
        let still = calm
            && self.act == Own::No
            && self.scrub < 0.
            && led.is_none()
            && self.held.is_none()
            && self.grab == 0.
            && self.dance < 0.02
            && touch.is_none()
            && (sits || self.swing.abs() < 0.12);
        self.quirk.step(dt, still, true, 5.2, &mut self.dice);
        if self.quirk.busy() {
            self.clock = self.clock.min(if self.does == Do::Hang { 5. } else { 99. });
        }
        let (qt, qk, real) = (self.quirk.time(), self.quirk.k, self.jerks);
        let big = if real { 1. } else { 1.3 };
        // three goes, the last one double; after each she spreads wide and does not move at all
        let tug = curve(
            qt,
            real,
            &[
                (0.55, 0.),
                (0.66, 1.),
                (0.92, 0.),
                (1.95, 0.),
                (2.06, 1.),
                (2.32, 0.),
                (3.50, 0.),
                (3.61, 0.85),
                (3.80, 0.),
                (3.92, 1.),
                (4.20, 0.),
            ],
        ) * qk
            * big;
        let wide = curve(qt, real, &[(0., 0.), (0.45, 1.), (4.5, 1.), (5.1, 0.)]) * qk;
        let shiver = [0.66f32, 2.06, 3.92]
            .iter()
            .map(|from| {
                let u = qt - from;
                if u > 0. {
                    (-u * 3.2).exp() * (u * 34.).sin()
                } else {
                    0.
                }
            })
            .sum::<f32>()
            * qk
            * big;
        let soft = if real { 0.45 } else { 1. };
        let harp = if self.kd == 11 { e } else { 0. };
        let twitch = if harp > 0. && !sits && self.tm > 0.3 {
            let u = (self.tm - 0.3) % 0.5;
            harp * soft * 0.7 * (-u * 7.).exp() * (u * 34.).sin()
        } else {
            0.
        };
        let shiver = shiver + twitch + wave;
        // the harp: a front claw takes the string by its tip, draws it for six tenths of a beat and lets go; the claws take turns and now and then both pull
        let (beat, part) = ((self.tm / 0.5) as usize, (self.tm / 0.5).fract());
        let tied = self.tied && harp > 0.;
        let drawn = |i: usize| -> f32 {
            if !(beat % 2 == i || i == 0 && beat % 8 == 7) {
                0.
            } else if part < 0.6 {
                smooth(part / 0.6)
            } else {
                (-(part - 0.6) * 22.).exp()
            }
        };
        let silk = self.silk;
        let play = |i: usize| -> (V, V) {
            let (a, b) = (
                silk[i][(beat / 4 + i) % 2],
                silk[i][((beat + 1) / 4 + i) % 2],
            );
            let q = smooth((part / 0.35).min(1.));
            (mix(a.0, b.0, q), mix(a.1, b.1, q))
        };
        let hard = if real { 0.125 } else { 0.25 };
        let jump = if sits {
            /* her own ways in the web: the body moves over the claws, which hold the silk */
            V(self.head.cos(), self.head.sin(), 0.)
                * (self.ex * if self.ex > 0. { 0.65 } else { 0.35 })
                + V(-self.head.sin(), self.head.cos(), 0.) * (self.esw * 2.6)
        } else {
            V(0., 0.40 * tug + 0.05 * shiver, 0.)
        };
        // in the web a lunge is a dart over the silk: the claws run with the body, in two sets, and come back to where they held
        let at = self.at;
        let part = |from: f32, long: f32| smooth(((at - from) / long).clamp(0., 1.));
        let gone = |late: f32| part(0.34 + late, 0.11) * (1. - part(0.95 + late, 0.28));
        let dart = if sits && self.act == Own::Lunge {
            let mut span = 0f32;
            for a in self.hold {
                for b in self.hold {
                    span = span.max((a - b).len());
                }
            }
            if at < 0.34 || self.reach == 0. {
                self.reach = self.near.map_or(0.62 * span, |(x, y)| {
                    x.hypot(y).clamp(0.52 * span, 0.68 * span)
                });
            }
            let far = self.reach;
            let go = V(self.head.cos(), self.head.sin(), 0.) * far;
            // the corner is close: her nose must not leave the screen
            let room = |at: f32, way: f32, half: f32| {
                if way.abs() < 0.01 {
                    1.
                } else {
                    ((half - at * way.signum() - 3.6) / way.abs()).clamp(0., 1.)
                }
            };
            go * room(self.body.0, go.0, self.room.0)
                .min(room(self.body.1, go.1, self.room.1))
                .max(0.45)
        } else {
            V(0., 0., 0.)
        };
        let jump = jump + dart * gone(0.02); /* the picture goes half way before the dart and waits there: moved with her it would leave ghosts, left behind it would cut her legs */
        self.shift = dart * (0.5 * part(0., 0.32) * (1. - part(1.2, 0.3)));
        if sits && qk > 0. {
            self.tremble = self.tremble.max(0.45 * tug.max(shiver.abs()).min(1.));
        }
        self.front = if sits && self.act == Own::Mend {
            Some((
                self.body + V(self.head.cos(), self.head.sin(), 0.) * 1.5,
                self.hold[0].2,
            ))
        } else {
            None
        };
        let web = smooth(self.web);
        for i in 0..8 {
            let (g, s) = (&LEGS[i / 2], sd(i));
            let q = (i / 2) as f32;
            let slow = if real {
                V(0., 0., 0.)
            } else {
                V(
                    0.06 * (self.t * 0.9 + q * 1.7 + s).sin(),
                    0.05 * (self.t * 0.7 + q * 2.3 - s).cos(),
                    0.,
                )
            };
            let mut free = V(g.hang.0, g.hang.1 * s, g.hang.2) + slow;
            if fig > 0. {
                let a =
                    (self.beat * PI + if (i / 2 + i % 2) % 2 == 0 { 0. } else { PI }).sin() * fig;
                free = V(
                    free.0 + 0.30 * a,
                    free.1 * (1. + 0.30 * a),
                    free.2 + 0.25 * a,
                );
            }
            if i != 6 {
                /* the legs come behind the body */
                let far = [1., 0.8, 0.5, 0.9][i / 2];
                free = free + V(self.trail.0 * far, self.trail.1 * far, 0.);
            }
            if i == 6 {
                free = V(-1.95, 0.02, 0.);
            } // one hind claw always keeps the thread
            if climb > 0.01 && i < 4 {
                let reach = (self.pull + if (i / 2 + i % 2) % 2 == 0 { 0. } else { PI }).sin();
                free = mix(free, V(1.55 + 0.45 * reach - 0.45 * q, 0.03 * s, 0.), climb);
            }
            free = free + adj[i];
            let free = mix(
                o + out(&m, free),
                o + out(&m, V(0.42 - 0.10 * q, 0.10 * s, -0.36)),
                c.max(tuck[i]),
            );
            let look = self.phi.cos();
            let up = self.wall > 0.5;
            let (home, go) = if up {
                (self.ep + g.line * look, look)
            } else {
                (self.x + g.line * self.dir, self.dir)
            };
            let far_ = if up {
                self.way(home, self.grip[i]).abs()
            } else {
                (self.grip[i] - home).abs()
            };
            if far_ > 0.34 {
                self.grip[i] = home + go * 0.30;
            }
            let on = if up {
                let (p, n, _) = self.spot(self.grip[i]);
                p - n * 0.62 + V(0., 0., 0.05 * s * look)
            } else {
                V(self.grip[i], line, 0.05 * s)
            };
            let want = mix(free, on, k);
            let far = (want - self.feet[i]).len();
            let e = if self.fresh { 1. } else { ez(dt, 13. + 6. * c) };
            self.feet[i] = if (sits || self.does == Do::Rim) && self.limp > 0. {
                mix(
                    self.feet[i],
                    o + out(&m, V(0.42 - 0.10 * q, 0.10 * s, -0.36)),
                    ez(dt, 14.),
                )
            } else if sits {
                let wave = if i < 2 {
                    fig * (0.5 + 0.5 * (self.beat * PI + if i == 0 { 0. } else { PI }).sin())
                } else {
                    0.
                };
                {
                    let t = self.hold[i] - V(0., 0., 0.28 * (self.prog[i] * PI).sin())
                        + (m[0] * 0.35 + m[1] * (0.55 * s) + V(0., 0., 0.35)) * wave;
                    if i < 2 && tied {
                        let (at, n) = play(i);
                        mix(t, V(at.0, at.1, t.2), harp) + n * (drawn(i) * hard * harp)
                    } else {
                        t
                    }
                }
            } else {
                mix(self.feet[i], want, e)
            };
            let mut tip = self.feet[i];
            if qk > 0. {
                if sits {
                    if i < 4 {
                        let w = if i < 2 { 1. } else { 0.55 };
                        tip = tip
                            + (m[0] * (0.30 * wide - 0.75 * tug)
                                + m[1] * (s * (0.12 * wide - 0.10 * tug))
                                + V(0., 0., 0.20 * tug + 0.12 * (1. - wide) * wide))
                                * w;
                    }
                } else if i < 6 {
                    let q = (i / 2) as f32;
                    tip = tip + out(&m, V(0.20 - 0.16 * q, 0.34 * s, 0.10)) * wide
                        - out(&m, V(0.45 - 0.35 * q, 0.34 * s, 0.)) * tug
                        + jump * 0.5;
                } else {
                    tip = tip + jump * 1.6 + out(&m, V(0.30, 0., 0.)) * tug;
                }
            }
            if k > 0.5 && !sits {
                let h = (far * 0.5).min(0.22);
                tip = tip
                    + if up {
                        V(self.th.sin(), -self.th.cos(), 0.) * h
                    } else {
                        V(0., -h, 0.)
                    };
            }
            if self.scrub >= 0. && i < 4 {
                let at = self.scrub / 3.2 - i as f32;
                if at > 0. && at < 1. {
                    let w = smooth((at * 7.).min(1.)) * smooth(((1. - at) * 7.).min(1.));
                    let u = ((at - 0.14) / 0.72).clamp(0., 1.) * 8.;
                    let u = (u.floor() + smooth(u.fract())) / 8.;
                    let way = (m[0] * 0.55 - m[1] * (0.80 * s) - m[2] * 0.15).unit();
                    tip = mix(
                        tip,
                        o + out(&m, V(0.84, 0., -0.14)) + way * (1.0 * (1. - u).max(0.)),
                        w,
                    ) + V(0., 0., 0.35 * (w * PI).sin());
                }
            }
            if sits && (tuck[i] > 0. || adj[i].len() > 0.) {
                tip = mix(
                    tip,
                    o + jump + out(&m, V(0.42 - 0.10 * q, 0.10 * s, -0.36)),
                    tuck[i],
                ) + out(&m, adj[i]);
            }
            if sits && self.act == Own::Lunge {
                let o_i = gone(0.045 * ((i / 2 + i % 2) % 2) as f32);
                tip = tip
                    + dart * ([1.0, 0.85, 0.68, 0.55][i / 2] * o_i * (1. - tuck[i]))
                    + V(0., 0., 0.4 * (o_i * PI).sin());
            }
            // both front claws meet on the thread she mends
            if i < 2 && self.work > 0. {
                if let Some(at) = self.spot_at.filter(|_| sits) {
                    let a = self.at * 9. + i as f32 * PI;
                    let there = at
                        + m[0] * (0.22 * a.sin())
                        + m[1] * (s * (0.10 + 0.08 * a.cos()))
                        + V(0., 0., 0.08 + 0.10 * a.cos().max(0.));
                    tip = mix(tip, there, self.work);
                }
            }
            if self.grab > 0. && i < 2 {
                let q = V(self.at_prey.0, self.at_prey.1, 0.30)
                    + V(-self.head.sin(), self.head.cos(), 0.) * (0.22 * s);
                tip = mix(tip, q, smooth(self.grab));
            }
            let pole = mix(
                m[1] * s + m[0] * [0.25, 0.1, -0.1, -0.35][i / 2] - m[2] * 0.15,
                m[0] * [0.9, 0.5, -0.4, -0.9][i / 2]
                    + if up {
                        V(self.th.sin(), -self.th.cos(), 0.) * 0.25 + m[1] * (0.75 * s)
                    } else {
                        V(0., -0.25, 0.75 * s)
                    },
                k,
            );
            let pole = mix(
                pole,
                m[1] * (0.75 * s) + m[2] * 0.55 + m[0] * [0.35, 0.15, -0.1, -0.35][i / 2],
                web,
            );
            let root = o + jump + out(&m, V(g.root.0, g.root.1 * s, g.root.2));
            let mut j = Widow::chain(root, tip, g.bones, pole);
            /* a new hold, a corner, the turn of the whole animal: the claw swings there, it is never just there */
            let (moved, most) = ((j[5] - self.body) - self.claws[i], 18. * dt);
            if !self.fresh && moved.len() > most {
                let k = most / moved.len();
                for n in 1..6 {
                    j[n] = mix(self.body + self.was_leg[i][n], j[n], k);
                }
            }
            self.claws[i] = j[5] - self.body;
            for n in 1..6 {
                self.was_leg[i][n] = j[n] - self.body;
            }

            /* a real one: what she does with a leg by herself goes in strokes, see beast.rs */
            if real {
                let local = |v: V| {
                    let d = v - o;
                    V(d.dot(m[0]), d.dot(m[1]), d.dot(m[2]))
                };
                let held = self.dance < 0.02
                    && self.limp <= 0.
                    && (self.does == Do::Hang && self.side < 0.05
                        || self.scrub >= 0. && i < 4
                        || qk > 0.);
                let was = [1, 2, 3, 4, 5].map(|n| local(j[n]));
                if let Some(now) = self.strokes[i].run(was, 4, dt, 0.16, held) {
                    for n in 0..5 {
                        j[n + 1] = o + out(&m, now[n]);
                    }
                }
            }
            for n in 0..5 {
                l.push(Limb {
                    a: put(j[n]),
                    ra: THICK[n],
                    b: put(j[n + 1]),
                    rb: THICK[n + 1],
                    ca: if n % 2 == 0 { INK } else { DEEP },
                    cb: if n == 1 { DEEP } else { INK },
                });
            }
        }
        for s in [1f32, -1.] {
            let w = if real {
                let n = (self.t * 2.3 + s * 0.37).floor();
                if ((n * 12.9898 + s * 78.233).sin() * 43758.55).abs().fract() < 0.55 {
                    0.
                } else {
                    0.07 * s
                }
            } else {
                0.05 * (self.t * 2.2 + s).sin()
            };
            let p = [
                V(0.60, 0.12 * s, -0.04),
                V(0.80, 0.24 * s, -0.10),
                V(0.98, 0.17 * s + w, -0.12),
            ]
            .map(|v| put(o + out(&m, v)));
            for n in 0..2 {
                l.push(Limb {
                    a: p[n],
                    ra: 0.042,
                    b: p[n + 1],
                    rb: 0.034,
                    ca: DEEP,
                    cb: INK,
                });
            }
            let f =
                [V(0.64, 0.055 * s, -0.10), V(0.76, 0.03 * s, -0.17)].map(|v| put(o + out(&m, v)));
            l.push(Limb {
                a: f[0],
                ra: 0.05,
                b: f[1],
                rb: 0.02,
                ca: DEEP,
                cb: RED,
            });
        }
        let o = o + jump;
        self.fangs = put(o + out(&m, V(0.78, 0., -0.08)));
        let tail = o + out(&m, V(-1.22, 0., 0.02));
        let head = o + out(&m, V(1.2, 0., 0.));
        let from = mix(V(self.x, top + 0.4, 0.), tail, smooth(self.reel));
        if k < 0.97 && self.reel < 1. {
            let end = mix(tail, head, smooth(self.flip));
            let twist = if self.kd == 4 {
                smooth(self.dance.clamp(0., 1.))
            } else {
                0.
            };
            if twist > 0.02 {
                let on = |n: i32| {
                    let u = n as f32 / 24.;
                    let a = u * 9. * PI + self.spin;
                    mix(from, end, u) + V(a.sin(), 0., a.cos()) * (0.09 * twist * (u * PI).sin())
                };
                for n in 0..24 {
                    l.push(Limb {
                        a: put(on(n)),
                        ra: 0.012,
                        b: put(on(n + 1)),
                        rb: 0.012,
                        ca: SILK,
                        cb: SILK,
                    });
                }
            } else if shiver.abs() < 0.02 {
                l.push(Limb {
                    a: put(from),
                    ra: 0.012,
                    b: put(end),
                    rb: 0.012,
                    ca: SILK,
                    cb: SILK,
                });
            } else {
                /* a wave runs along the plucked thread */
                let on = |n: i32| {
                    let u = n as f32 / 12.;
                    mix(from, end, u) + V(0.26 * shiver * (u * PI * 3.).sin(), 0., 0.)
                };
                for n in 0..12 {
                    l.push(Limb {
                        a: put(on(n)),
                        ra: 0.016,
                        b: put(on(n + 1)),
                        rb: 0.016,
                        ca: SILK,
                        cb: SILK,
                    });
                }
            }
        }
        if self.patch > 0.01 && k < 0.97 && self.reel < 1. {
            /* new silk wound crosswise round the old place; in the web there is no thread to carry it */
            if self.act == Own::Mend && self.at < 2.3 {
                self.knot = (o + out(&m, V(1.30, 0., 0.)), m[0]);
            }
            let (from, way) = self.knot;
            let across = V(way.1, -way.0, 0.).unit();
            let on = |n: i32| {
                let u = n as f32 / 20.;
                from + way * (1.0 * u)
                    + across * (0.17 * (u * PI).sin() * if n % 2 == 0 { 1. } else { -1. })
            };
            let shown = (self.patch * 20.) as i32;
            for n in 0..shown {
                l.push(Limb {
                    a: put(on(n)),
                    ra: 0.014,
                    b: put(on(n + 1)),
                    rb: 0.014,
                    ca: SILK,
                    cb: SILK,
                });
            }
        }
        if k > 0.03 {
            if self.wall < 0.05 {
                l.push(Limb {
                    a: put(V(self.x - 6., line, 0.)),
                    ra: 0.012,
                    b: put(V(self.x + 6., line, 0.)),
                    rb: 0.012,
                    ca: SILK,
                    cb: SILK,
                });
            }
        }
        let f = [put(m[0]), put(m[1]), put(m[2])];
        let br = 1. + 0.012 * (self.t * 1.9).sin();
        let mut add = |at: V, half: V, col: C, kind: f32| {
            bs.push(Ball {
                at: put(o + out(&m, at)),
                half,
                m: f,
                col,
                kind,
            })
        };
        add(
            V(-0.58, self.trail.1 * 0.3, 0.10),
            V(0.68, 0.63, 0.62) * br,
            INK,
            3.,
        );
        add(V(0.30, 0., 0.), V(0.38, 0.29, 0.19), INK, 4.);
        add(V(0.02, 0., 0.02), V(0.12, 0.09, 0.09), DEEP, 4.);
        add(V(-1.20, 0., 0.), V(0.12, 0.09, 0.09), DEEP, 4.);
        for (x, y, z) in [
            (0.62, 0.045, 0.10),
            (0.60, 0.13, 0.08),
            (0.56, 0.05, 0.145),
            (0.54, 0.14, 0.12),
        ] {
            for s in [1f32, -1.] {
                add(V(x, y * s, z), V(0.024, 0.024, 0.024), [0.6, 0.6, 0.7], 2.);
            }
        }
        self.limbs = l;
        self.balls = bs;
        self.fresh = false;
    }
    fn resized(&mut self, k: f32) {
        let by = V(self.body.0 * (k - 1.), self.body.1 * (k - 1.), 0.);
        self.body = self.body + by;
        (self.x, self.len, self.want, self.ep, self.aim) = (
            self.x * k,
            self.len * k,
            self.want * k,
            self.ep * k,
            self.aim * k,
        );
        self.goal = V(self.goal.0 * k, self.goal.1 * k, self.goal.2);
        self.room = self.room * k;
        for q in [&mut self.then, &mut self.later, &mut self.seat] {
            *q = q.map(|g| V(g.0 * k, g.1 * k, g.2));
        }
        for i in 0..8 {
            self.feet[i] = self.feet[i] + by;
            self.hold[i] = self.hold[i] + by;
            self.from[i] = self.from[i] + by;
        }
    }
    fn place(&self) -> V {
        out(&basis(), self.body + self.shift) /* the picture follows her, or the dart is cut at its edge */
    }
    fn planted(&self) -> u8 {
        (0..8).fold(0, |m, i| m | ((self.prog[i] >= 1.) as u8) << i)
    }
    fn dancing(&self) -> Option<(usize, f32)> {
        (self.dances && self.dance > 0.3).then(|| {
            (
                self.kd,
                if self.kd == 0 {
                    self.beat / 1.9
                } else {
                    self.tm
                },
            )
        })
    }
    fn limbs(&self) -> &[Limb] {
        &self.limbs
    }
    fn balls(&self) -> &[Ball] {
        &self.balls
    }
    fn hangs(&self) -> bool {
        true
    }
    fn jaws(&self) -> Option<V> {
        Some(self.fangs)
    }
    fn nest(&mut self, n: Option<(V, V)>) {
        self.nest = n;
    }
    fn put(&mut self, at: V, _: f32) {
        self.x = at.0;
        self.body.0 = at.0;
        self.goal.0 = at.0;
    }
    fn harp(&self) -> Option<([V; 2], [(f32, usize); 2])> {
        if self.kd != 11
            || self.dance < 0.02
            || self.does != Do::Web
            || self.onto
            || !self.tied && !self.aimed
        {
            return None;
        }
        let (beat, part) = ((self.tm / 0.5) as usize, (self.tm / 0.5).fract());
        let hard = if self.jerks { 0.125 } else { 0.25 } * smooth(self.dance.clamp(0., 1.));
        Some((
            [self.hold[0], self.hold[1]],
            [0, 1].map(|i| {
                (
                    if (beat % 2 == i || i == 0 && beat % 8 == 7) && part < 0.6 {
                        smooth(part / 0.6) * hard
                    } else {
                        0.
                    },
                    ((beat + 1) / 4 + i) % 2,
                )
            }),
        ))
    }
    fn harp_seat(&mut self, at: V) {
        self.seat = Some(at);
    }
    fn strung(&mut self, silk: [[(V, V); 2]; 2]) {
        self.silk = silk;
        self.tied = true;
    }
    fn wash(&mut self) {
        self.soiled = true;
        self.clean = 0.6;
    }
    fn neat(&mut self) {
        if !self.soiled && self.scrub < 0. {
            self.clean = self.clean.max(20.);
        }
        self.quirk.later();
    }
    fn habit(&mut self) {
        self.quirk.ask();
    }
    fn habits(&self) -> bool {
        self.quirk.busy()
    }
    fn notice(&mut self) {
        self.quirk.notice();
    }
    fn jerky(&mut self, yes: bool) {
        self.jerks = yes;
    }
    fn washes(&self) -> bool {
        self.scrub >= 0.
    }
    fn away(&self) -> bool {
        self.climbs || self.dances && self.does != Do::Web
    }
    fn rim(&mut self, g: V, floor: f32) {
        if floor != self.floor {
            let at = (self.does == Do::Rim).then(|| self.spot(self.ep).0);
            self.floor = floor;
            if let Some(p) = at {
                self.ep = self.param(p);
                self.slip = self.body;
                self.slips = true;
            }
        }
        if self.does != Do::Dead {
            self.climbs = false;
            self.later = None;
            self.along(g);
        }
    }
    fn face(&self) -> f32 {
        if self.web > 0.5 {
            self.head
        } else if self.does == Do::Rim {
            self.th + self.phi
        } else {
            -PI / 2.
        }
    }
    fn room(&mut self, _: V, b: V) {
        self.room = b;
    }
    fn tremor(&mut self) -> f32 {
        self.tremble
    }
    fn mend_from(&mut self) -> Option<(V, f32)> {
        self.front
    }
    fn mend_to(&mut self, at: V) {
        self.spot_at = Some(at);
    }
    fn mended(&mut self) -> bool {
        std::mem::take(&mut self.done)
    }
    fn nature_of(&mut self, own: i32, near: Option<(f32, f32)>) {
        self.own = own;
        self.near = near;
    }
    fn calm(&self) -> bool {
        if !self.quirk.still() || self.act != Own::No {
            return false;
        }
        if self.does == Do::Rim {
            return self.sat > 0.8
                && self.limp <= 0.
                && self.dance < 0.02
                && self.side > 0.99
                && !self.climbs;
        }
        if self.does == Do::Web {
            return self.v == 0.
                && self.web >= 1.
                && self.limp <= 0.
                && self.scrub < 0.
                && self.reel >= 1.
                && self.dance < 0.02
                && self.clock > 0.3
                && self.prog.iter().all(|p| *p >= 1.);
        }
        self.does == Do::Hang
            && self.scrub < 0.
            && self.dance < 0.02
            && self.swing.abs() < 0.006
            && self.sv.abs() < 0.01
            && self.side < 0.01
            && self.flip < 0.01
            && self.clock > 2.
    }
    fn fur(&self) -> Vec<[f32; 11]> {
        let mut d = Dice(77);
        let mut r = vec![];
        for i in 0..40 {
            if i % 5 < 4 {
                for _ in 0..5 {
                    r.push([
                        i as f32,
                        d.one(),
                        d.one() * 6.283,
                        0.,
                        d.from(0.04, 0.09),
                        0.9,
                        d.from(0.3, 0.7),
                        0.,
                        0.,
                        0.,
                        0.,
                    ]);
                }
            }
        }
        r
    }
    fn mood(&self) -> String {
        if self.act != Own::No {
            return format!("{:?} of her own", self.act);
        }
        if self.does == Do::Web {
            return format!(
                "Web climbs {} at {:.1} {:.1}",
                self.climbs, self.body.0, self.body.1
            );
        }
        format!("{:?} side {:.2} len {:.1}", self.does, self.side, self.len)
    }
}
