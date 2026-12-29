// The cellar spider (Pholcus phalangioides): a small round front with a dark patch, a long pale cylinder behind it, thread-thin
// legs that go out in one long bow, with a dark knee and a pale ring. It hangs head down in a corner for long, walks slowly on long steps, and when troubled
// whirls on its standing feet until it is a blur; only if the trouble goes on does it walk away. It never goes at the mouse.
use crate::beast::{Animal, Ball, Limb, Ways, C};
use crate::math::*;
use crate::stage::Stage;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// its place among the kinds
pub const KIND: i32 = 7;
/// the width of its letters in pixels
pub const CELL: i32 = 3;
/// ends of the size slider, pixels in a unit
pub const SIZES: (i32, i32) = (7, 20);
/// the settings show it apart and close: pixels in a unit there
pub const CLOSE: f32 = 28.;
/// pixels in a unit over the legs, one span
const ACROSS: f32 = 14.5;
/// pixels in one unit: some 140 pixels over the legs, a body of 20
pub const UNIT: f32 = 10.;
/// how wide the canvas is, in units: legs and whirl fit
const SPAN: f32 = 22.;
/// the middle of the body keeps this far from the edges of the screen, in units
const LANE: f32 = 9.;
// no speeds were found in the sources: these are chosen by eye
const WALK: f32 = 4.2;
const FLEE: f32 = 38.;
const STALK: f32 = 9.;
/// what troubles it, and what it can answer with; the odds are those counted on Pholcus ancoralis, a near relative
pub const TOUCH: usize = 0;
pub const WIND: usize = 1;
pub const SHAKE: usize = 2;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Answer {
    Nothing,
    Whirl,
    Run,
    Drop,
    Back,
    Bob,
    Wrap,
}
pub const ANSWERS: [Answer; 7] = [
    Answer::Nothing,
    Answer::Whirl,
    Answer::Run,
    Answer::Drop,
    Answer::Back,
    Answer::Bob,
    Answer::Wrap,
];
/// nothing, whirl, run, drop on a thread, step back and freeze, bob, go and wrap it
const ODDS: [[f32; 7]; 3] = [
    [7., 53., 13., 11., 8., 8., 0.],
    [30., 22., 23., 4., 7., 7., 0.],
    [31., 8., 4., 0., 0., 0., 53.],
];
const SILK: C = [0.50, 0.53, 0.62];
/// whirls a second and the radius of the circle the body goes round, units
pub const WHIRL: f32 = 4.2;
pub const SWING: f32 = 2.1;
/// a mouse faster than this, pixels a second, is a sudden one
const SUDDEN: f32 = 500.;

// the body is told from the legs by the kind of its balls, not by colour: any skin may repaint it
const LEG: C = [0.46, 0.38, 0.29];
const KNEE: C = [0.17, 0.11, 0.07];
/// the knee joints of the legs: as dark as KNEE, a hair apart, so that a skin can tell them from the palps
pub const JOINT: C = [0.17000002, 0.11, 0.07];
const RING: C = [0.58, 0.52, 0.42];
const SHIELD: C = [0.72, 0.60, 0.45];
const PATCH: C = [0.34, 0.23, 0.14];
const BELLY: C = [0.76, 0.68, 0.55];
const BLOT: C = [0.55, 0.46, 0.35];
const TRACE: C = [0.70, 0.63, 0.51];
/// ball kinds the shader knows: the body, and a trace of where it has just been
const BODY: f32 = 15.;
const GONE: f32 = 16.;
/// pixels of thickness at UNIT: thigh, shin, shin, foot bone, toe
const THICK: [f32; 5] = [1.7, 1.5, 1.3, 1.1, 1.0];
/// the one bow of a leg: how far along the straight line from hip to foot, how far off it, how high
const BOW: [(f32, f32, f32); 6] = [
    (0., 0., 0.),
    (0.36, 1., 1.3),
    (0.55, 0.88, 1.05),
    (0.72, 0.62, 0.75),
    (0.87, 0.32, 0.35),
    (1., 0., 0.),
];
/// how much of the height shows as a shift up the screen: the camera leans
const LEAN: f32 = 0.325;

/// front to back: where the foot rests walking and hanging (angle off the nose, degrees; distance), hip, and the bow of the leg
/// (part of its length, to which side)
struct Plan {
    walk: (f32, f32),
    hang: (f32, f32),
    hip: (f32, f32),
    bow: f32,
}
const PLAN: [Plan; 4] = [
    Plan {
        walk: (21., 7.8),
        hang: (19., 7.9),
        hip: (0.34, 0.14),
        bow: 0.10,
    },
    Plan {
        walk: (61., 6.2),
        hang: (62., 6.4),
        hip: (0.20, 0.20),
        bow: 0.10,
    },
    Plan {
        walk: (117., 4.6),
        hang: (111., 4.6),
        hip: (0.02, 0.20),
        bow: -0.055,
    },
    Plan {
        walk: (154., 6.4),
        hang: (155., 6.6),
        hip: (-0.12, 0.14),
        bow: -0.11,
    },
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Hang,
    Fiddle,
    Turn,
    Walk,
    Settle,
    Whirl,
    Flee,
    Bob,
    Back,
    Drop,
    Dangle,
    Climb,
    Hunt,
}

/// a prey in hand: a fly, or only something that shakes the web
#[derive(Clone, Copy, Default)]
pub struct Meal {
    /// 0 waits and listens, 1 goes up to it, 2 throws silk, 3 winds it, 4 bites, 5 winds again, 6 takes it up, 7 carries it home, 8 eats
    pub phase: u8,
    pub t: f32,
    home: V,
    pub at: V,
    pub wrapped: f32,
    pub real: bool,
    called: bool,
}

#[derive(Clone, Copy, Default)]
struct Foot {
    at: V,
    from: V,
    to: V,
    u: f32,
    long: f32,
    up: bool,
}

pub struct Pholcus {
    pub act: Act,
    left: f32,
    /// the middle of the body on the ground and where the nose points
    pub pos: V,
    pub head: f32,
    goal: V,
    rest_head: f32,
    speed: f32,
    /// hanging pose: 0 walking, 1 spread in the web
    pub web: f32,
    feet: [Foot; 8],
    /// whirl: phase, strength 0..1, seconds it still lasts, seconds since it began
    phase: f32,
    pub whirl: f32,
    /// how this whirl goes, another every time: which way round, how wide, how flat and turned the circle, how long the trail
    dir: f32,
    wide: f32,
    squash: f32,
    tilt: f32,
    arc: f32,
    /// how hard it was frightened, 0..1
    power: f32,
    /// a dice for looks only, so that they change nothing in what it does
    fancy: Dice,
    since: f32,
    cool: f32,
    stepping: f32,
    fiddle: usize,
    t: f32,
    tempo: f32,
    was: Option<(f32, f32)>,
    fast: f32,
    /// the corners of the screen in the world
    bounds: (V, V),
    body: V,
    fangs: V,
    limbs: Vec<Limb>,
    balls: Vec<Ball>,
    pub dice: Dice,
    /// its nature (see mind::SELVES) and the one thing it has been told to do, 0 when it lives by itself
    own: usize,
    only: i32,
    pub placed: bool,
    came: bool,
    /// seconds till it moves to another corner by itself
    stay: f32,
    /// how tired each of the places has grown, and which it is in
    wear: [f32; 5],
    spot: usize,
    /// how used it is to the hand, 0..1
    calm_hand: f32,
    /// the fly it was last told of
    prey: V,
    named: bool,
    /// a curious one holds one leg out towards the mouse
    point: V,
    pub pointing: f32,
    asked: bool,
    /// the first minutes, see play(); None before and after
    pub show: Option<Show>,
    /// it still swings on its legs after coming down
    swing: f32,
    /// how long it has held a leg out, or (below zero) rests from it
    held: f32,
    fly_wanted: bool,
    /// the mouse was already near a frame ago; it is on its way to a new place
    was_near: bool,
    /// the hand is in the middle of a quick move; how long ago the last trouble was answered
    gust: bool,
    way: (f32, f32),
    heard: f32,
    /// how much it has been pestered of late
    heat: f32,
    moving_off: bool,
    greeted: bool,
    pub meal: Option<Meal>,
    /// what has been answered last, what is owed to each answer, and the seconds in which a new trouble sends it away
    pub last: usize,
    /// the latest answer, for the checks to read
    pub said: Option<Answer>,
    /// the thread it dropped on and where the drop ends
    anchor: V,
    below: V,
    /// the mouse as felt through the web: how far it has gone and how far it has got, lately, and how long it has been shaking
    path: f32,
    net: (f32, f32),
    shaking: f32,
}
#[derive(Clone, Copy)]
pub struct Show {
    pub step: u8,
    st: f32,
    pub t: f32,
    x: f32,
}

impl Pholcus {
    pub fn new(at: V, head: f32, seed: u64) -> Pholcus {
        let mut dice = Dice(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let left = dice.from(6., 20.);
        let mut p = Pholcus {
            act: Act::Hang,
            left,
            pos: at,
            head,
            goal: at,
            rest_head: head,
            speed: 0.,
            web: 1.,
            feet: [Foot::default(); 8],
            phase: 0.,
            whirl: 0.,
            dir: 1.,
            wide: SWING,
            squash: 0.72,
            tilt: 0.,
            arc: 5.,
            power: 0.,
            fancy: Dice(seed.wrapping_mul(0xD1B54A32D192ED03) | 1),
            since: 0.,
            cool: 0.,
            stepping: 0.,
            fiddle: 0,
            t: 0.,
            tempo: 1.,
            was: None,
            fast: 0.,
            bounds: (V(-96., -56., 0.), V(96., 56., 0.)),
            body: at,
            fangs: at,
            limbs: vec![],
            balls: vec![],
            dice,
            own: 0,
            only: 0,
            placed: false,
            came: false,
            stay: 240.,
            wear: [0.; 5],
            spot: 2,
            calm_hand: 0.,
            prey: at,
            named: false,
            point: at,
            pointing: 0.,
            asked: false,
            show: None,
            swing: 0.,
            held: 0.,
            fly_wanted: false,
            was_near: false,
            gust: false,
            way: (0., 0.),
            heard: 9.,
            heat: 0.,
            moving_off: false,
            greeted: false,
            meal: None,
            last: 7,
            said: None,
            anchor: at,
            below: at,
            path: 0.,
            net: (0., 0.),
            shaking: 0.,
        };
        p.stand();
        p
    }

    /// all eight feet put where they belong under the body
    fn stand(&mut self) {
        for i in 0..8 {
            let h = self.home(i, self.pos, self.head);
            self.feet[i] = Foot {
                at: h,
                from: h,
                to: h,
                u: 1.,
                long: 0.2,
                up: false,
            };
        }
        self.pose();
    }

    fn go(&mut self, act: Act, left: f32) {
        self.act = act;
        self.left = left;
    }

    /// where foot i wants to be with the body there
    fn home(&self, i: usize, pos: V, head: f32) -> V {
        self.home_in(i, pos, head, self.web)
    }
    fn home_in(&self, i: usize, pos: V, head: f32, web: f32) -> V {
        let (k, side) = (i / 2, if i % 2 == 0 { 1. } else { -1. });
        let p = &PLAN[k];
        let a = p.walk.0 + (p.hang.0 - p.walk.0) * web;
        let r = p.walk.1 + (p.hang.1 - p.walk.1) * web;
        // no two legs quite alike, or it looks like a stamp
        let own = (((i * 37 + 11) % 17) as f32 / 17. - 0.5) * 0.8;
        let a = head + side * (a + own * 13.).to_radians();
        V(
            pos.0 + a.cos() * (r + own * 0.5),
            pos.1 + a.sin() * (r + own * 0.5),
            0.,
        )
    }

    /// the place of the body on its circle, `p` radians round it
    fn orbit(&self, p: f32) -> V {
        let r = self.wide * smooth(self.whirl);
        // dying down, the circle closes into a swing to and fro
        let flat = if self.act == Act::Whirl {
            self.squash
        } else {
            self.squash * self.whirl * self.whirl
        };
        let (x, y) = (p.cos() * r, p.sin() * r * flat);
        V(
            x * self.tilt.cos() - y * self.tilt.sin(),
            x * self.tilt.sin() + y * self.tilt.cos(),
            0.,
        )
    }

    /// begin to whirl, or go on
    pub fn scare(&mut self) {
        // the faster the hand, the wider and longer the whirl
        let fright = ((self.fast - 90.) / 700.).clamp(0., 1.);
        self.power = self.power.max(fright);
        match self.act {
            Act::Whirl => self.left = self.left.max(1.),
            _ => {
                // some seconds; an evil one sways longer, one used to the hand shorter
                let long = self.dice.from(1.4, 3.)
                    * (1. + 0.4 * self.power)
                    * if self.own == 1 { 1.4 } else { 1. }
                    * (1. - 0.4 * self.calm_hand);
                self.since = 0.;
                self.go(Act::Whirl, long.clamp(1.2, 5.));
            }
        }
    }

    /// which answer to a trouble of this sort: by the odds, never the same twice running
    pub fn choose(&mut self, stim: usize, allow: &[usize]) -> Answer {
        let mut odds = ODDS[stim];
        // whirling did not help: a trouble that goes on drives it off
        if stim != SHAKE {
            odds[1] /= 1. + 1.3 * self.heat;
            for i in [2, 3] {
                odds[i] *= 1. + 0.5 * self.heat;
            }
        }
        if self.own == 1 {
            odds[6] *= 1.6;
        }
        if self.own == 3 {
            odds[2] *= 1.8;
            odds[3] *= 1.8;
        }
        if self.own == 6 {
            odds[0] *= 2.;
        }
        if !allow.is_empty() {
            for i in 0..7 {
                odds[i] = if allow.contains(&i) {
                    odds[i].max(5.)
                } else {
                    0.
                };
            }
        }
        let sum: f32 = odds.iter().sum();
        let p = odds.map(|v| v / sum);
        // leaving out the last answer would make the common ones rarer than counted: the weights are raised to make up for it
        let mut q = p;
        for _ in 0..40 {
            let got: [f32; 7] = std::array::from_fn(|i| q[i] * (1. - q[i]));
            let all: f32 = got.iter().sum::<f32>().max(1e-6);
            for i in 0..7 {
                if got[i] > 1e-6 {
                    q[i] *= (p[i] * all / got[i]).sqrt();
                }
            }
            let s: f32 = q.iter().sum();
            q = q.map(|v| v / s);
        }
        // an evil one does not mind going at what shakes its web twice running
        let greedy = self.own == 1 && stim == SHAKE;
        if greedy {
            q = p;
        }
        if self.last < 7 && !(greedy && self.last == 6) {
            q[self.last] = 0.;
        }
        let mut x = self.dice.one() * q.iter().sum::<f32>();
        let mut best = 0;
        for i in 0..7 {
            if q[i] > 0. {
                best = i;
                x -= q[i];
                if x <= 0. {
                    break;
                }
            }
        }
        self.last = best;
        self.said = Some(ANSWERS[best]);
        ANSWERS[best]
    }

    /// do what has been chosen; `from` is the mouse on the screen
    pub fn answer(&mut self, a: Answer, s: &Stage, whole: (i32, i32), from: (f32, f32)) {
        let Some(m) = s.world(from.0, from.1) else {
            return;
        };
        let away = (self.pos - m).flat();
        let away = if away.len() > 0.1 {
            away.unit()
        } else {
            V(1., 0., 0.)
        };
        let (lo, hi) = self.bounds;
        let inside = |q: V| {
            V(
                q.0.clamp(lo.0 + LANE, hi.0 - LANE),
                q.1.clamp(lo.1 + LANE, hi.1 - LANE),
                0.,
            )
        };
        self.meal = self.meal.filter(|x| x.real);
        match a {
            Answer::Nothing => self.cool = 2.,
            Answer::Whirl => self.scare(),
            Answer::Run => self.run(s, whole, from),
            Answer::Drop => {
                let below = inside(self.pos - V(0., self.dice.from(15., 27.), 0.));
                // no room under it: then it runs
                if self.pos.1 - below.1 < 8. {
                    self.run(s, whole, from);
                    return;
                }
                (self.anchor, self.below) = (self.pos, below);
                self.go(Act::Drop, 0.4);
            }
            Answer::Back => {
                self.goal = inside(self.pos + away * self.dice.from(8., 13.));
                self.go(Act::Back, 5.);
            }
            Answer::Bob => {
                let long = self.dice.from(2.5, 4.5);
                self.go(Act::Bob, long);
            }
            Answer::Wrap => {
                if self.meal.is_none() {
                    self.meal = Some(Meal {
                        home: self.pos,
                        at: m.flat(),
                        ..Meal::default()
                    });
                    self.go(Act::Hunt, 40.);
                }
            }
        }
    }

    /// off at once, up and along, away from the hand
    fn run(&mut self, s: &Stage, whole: (i32, i32), from: (f32, f32)) {
        self.plan(s, whole, Some(from));
        if self.moving_off {
            self.go(Act::Flee, 20.);
        }
    }

    /// what is done about a prey, frame by frame. `fly` is where it lies, None when it is not to be had. Gives how much of it
    /// is wound, how fast it turns, whether it is in the fangs, and whether it is being eaten
    fn feed(&mut self, fly: Option<V>) -> Option<(f32, f32, bool, bool)> {
        let Some(q) = fly else {
            if self.meal.map_or(false, |m| m.real) {
                self.meal = None;
                if self.act == Act::Hunt {
                    self.go(Act::Hang, 12.);
                }
            }
            return None;
        };
        let q = q.flat();
        let idle = matches!(self.act, Act::Hang | Act::Fiddle | Act::Settle);
        match self.meal {
            Some(mut m) if m.real => {
                if idle {
                    // frightened off it, it comes back to what it had
                    (m.phase, m.t) = (if m.phase >= 6 { 6 } else { 1 }, 0.);
                    self.go(Act::Hunt, 60.);
                }
                if self.act != Act::Hunt {
                    return None;
                }
                if m.phase < 7 {
                    m.at = q;
                }
                m.called = true;
                let spin = if matches!(m.phase, 3 | 5) {
                    4.5
                } else if m.phase == 2 {
                    2.
                } else {
                    0.
                };
                self.meal = Some(m);
                Some((m.wrapped, spin, m.phase == 7 || m.phase == 8, m.phase == 8))
            }
            _ => {
                if !(idle || self.act == Act::Hunt) || (q - self.pos).flat().len() > 17. {
                    return None;
                }
                self.meal = Some(Meal {
                    home: self.pos,
                    at: q,
                    real: true,
                    called: true,
                    ..Meal::default()
                });
                self.go(Act::Hunt, 60.);
                Some((0., 0., false, false))
            }
        }
    }

    /// the body's own part of a hunt; gives the pace and which way to face
    fn stalk(&mut self, dt: f32) -> (f32, Option<f32>) {
        let Some(mut m) = self.meal else {
            self.go(Act::Hang, 12.);
            return (0., None);
        };
        if m.real && !std::mem::take(&mut m.called) {
            self.meal = None;
            self.go(Act::Hang, 12.);
            return (0., None);
        }
        m.t += dt;
        let to = (m.at - self.pos).flat();
        let (d, way) = (to.len(), to.unit());
        let toward = way.1.atan2(way.0);
        // how far off it holds its body: long legs keep it well away from what it winds
        let keep = match m.phase {
            2 => 7.6,
            3 | 5 => 3.8,
            4 => 2.4,
            6 => 1.6,
            _ => 7.8,
        };
        let (mut goal, mut face, mut pace) = (m.at - way * keep, toward, STALK);
        let mut next = None;
        match m.phase {
            0 => {
                (goal, face) = (self.pos, self.head);
                if m.t > if m.real { 0.9 } else { 0.3 } {
                    next = Some(1);
                }
            }
            1 => {
                if (d - keep).abs() < 0.6 || m.t > 8. {
                    next = Some(2);
                }
            }
            // its back to it, and the hind legs throw silk over it
            2 => {
                face = toward + PI;
                pace = 4.;
                m.wrapped = (m.wrapped + dt * 0.13).min(0.4);
                if m.t > 3.2 {
                    next = if m.real { Some(3) } else { None };
                    if !m.real {
                        self.meal = None;
                        self.cool = 2.;
                        self.go(Act::Hang, 12.);
                        return (0., None);
                    }
                }
            }
            3 => {
                pace = 4.;
                m.wrapped = (m.wrapped + dt * 0.17).min(0.85);
                if m.t > 2.8 {
                    next = Some(4);
                }
            }
            4 => {
                pace = 7.;
                if m.t > 1.5 {
                    next = Some(5);
                }
            }
            5 => {
                pace = 4.;
                m.wrapped = (m.wrapped + dt * 0.2).min(1.);
                if m.t > 1.8 {
                    next = Some(6);
                }
            }
            6 => {
                pace = 5.;
                if (d - keep).abs() < 0.4 || m.t > 3. {
                    next = Some(7);
                }
            }
            7 => {
                let home = (m.home - self.pos).flat();
                (goal, pace) = (m.home, WALK * 1.4);
                face = if home.len() > 0.3 {
                    home.1.atan2(home.0)
                } else {
                    self.head
                };
                m.at = self.pos + V(self.head.cos(), self.head.sin(), 0.) * 0.9;
                if home.len() < 0.5 || m.t > 12. {
                    next = Some(8);
                }
            }
            _ => {
                (goal, face) = (self.pos, self.rest_head);
                m.at = self.pos + V(self.head.cos(), self.head.sin(), 0.) * 0.9;
            }
        }
        if let Some(n) = next {
            (m.phase, m.t) = (n, 0.);
        }
        self.meal = Some(m);
        let go = (goal - self.pos).flat();
        let v = if go.len() > 0.25 {
            pace * (go.len() / 1.5).clamp(0.3, 1.)
        } else {
            0.
        };
        let (lo, hi) = self.bounds;
        if v > 0. {
            let p = self.pos + go.unit() * (v * dt).min(go.len());
            self.pos = V(
                p.0.clamp(lo.0 + 3., hi.0 - 3.),
                p.1.clamp(lo.1 + 3., hi.1 - 3.),
                0.,
            );
        }
        (v, Some(face))
    }

    /// for the checks: hanging in peace at this place
    pub fn put_back(&mut self, at: V) {
        (
            self.pos,
            self.goal,
            self.act,
            self.left,
            self.cool,
            self.whirl,
            self.swing,
            self.moving_off,
            self.meal,
            self.head,
            self.rest_head,
        ) = (
            at,
            at,
            Act::Hang,
            30.,
            0.,
            0.,
            0.,
            false,
            None,
            -FRAC_PI_2,
            -FRAC_PI_2,
        );
        (self.path, self.shaking, self.stay) = (0., 0., 900.);
        self.stand();
    }

    /// for the pictures: whirl for this long
    pub fn stay_in_whirl(&mut self, t: f32) {
        self.left = t;
    }

    /// one frame of deciding: `mouse` and `typing` are places on the screen. The body itself moves in step()
    pub fn live(&mut self, s: &Stage, w: &Ways) {
        let (dt, mouse, whole) = (w.dt, w.mouse, w.whole);
        if let (Some(a), Some(b)) = (s.world(0., whole.1 as f32), s.world(whole.0 as f32, 0.)) {
            self.bounds = (a, b);
        }
        (self.own, self.only) = (w.own, w.only);
        if !self.placed {
            // it is found where such a spider is found: in an upper corner or under the edge
            self.placed = true;
            let i = (self.dice.one() * 2.99) as usize;
            if let Some((g, head)) = self.spot_at(s, whole, i) {
                (self.pos, self.goal, self.head, self.rest_head, self.spot) = (g, g, head, head, i);
                self.stand();
            }
            self.stay = self.dice.from(600., 1500.);
        }
        let at = s.pixel(self.pos);
        let span = ACROSS * s.unit;
        let mut d = 1e9f32;
        let keep = (-dt / 0.5).exp();
        (self.path, self.net) = (self.path * keep, (self.net.0 * keep, self.net.1 * keep));
        if let Some(m) = mouse {
            let step = self.was.map_or((0., 0.), |w| (m.0 - w.0, m.1 - w.1));
            let v = step.0.hypot(step.1) / dt.max(1e-3);
            self.fast += (v - self.fast) * ez(dt, 20.);
            // the hand turned back: what follows is a new swing
            if step.0 * self.way.0 + step.1 * self.way.1 < 0. {
                self.gust = false;
            }
            if v > 60. {
                self.way = step;
            }
            if v < 1500. {
                self.path += step.0.hypot(step.1);
                self.net = (self.net.0 + step.0, self.net.1 + step.1);
            }
            d = (m.0 - at.0).hypot(m.1 - at.1);
        }
        self.was = mouse;
        self.cool -= dt;
        self.left -= dt;
        // used to the hand it minds it less
        self.calm_hand = w.trust.max(0.);
        let click = w
            .click
            .map_or(false, |c| (c.0 - at.0).hypot(c.1 - at.1) < 0.45 * span);
        // a touch: the mouse comes onto the body or the legs, or lies on it
        let on = d < 0.42 * span;
        let touch = on && !std::mem::replace(&mut self.was_near, on) && self.fast > 8.;
        self.was_near = on;
        // every swing of the hand is one trouble: it ends when the hand slows down or turns back
        self.heard += dt;
        self.heat *= (-dt / 9.).exp();
        let quick = d < 1.6 * span && self.fast > if self.gust { 0.45 * SUDDEN } else { SUDDEN };
        let swing = !std::mem::replace(&mut self.gust, quick) && quick;
        let touch = touch || on && swing;
        let wind = !on && swing;
        // the web shaken: the mouse jiggles to and fro a little way off
        let jiggle = !on
            && d < 2.2 * span
            && self.path > 50.
            && self.net.0.hypot(self.net.1) < 0.4 * self.path
            && self.fast < 450.;
        self.shaking = if jiggle { self.shaking + dt } else { 0. };
        let shake = self.shaking > 0.45;
        // somebody types beside it: not a leg is moved
        let hush = w
            .typing
            .map_or(false, |t| (t.0 - at.0).hypot(t.1 - at.1) < 1.6 * span);
        for x in &mut self.wear {
            *x = (*x - dt / 900.).max(0.);
        }
        self.asked = false;
        // a new trouble in the middle of an answer throws the dice again; a fly in its silk it leaves only for a touch
        let busy = matches!(
            self.act,
            Act::Whirl | Act::Bob | Act::Back | Act::Turn | Act::Flee | Act::Dangle
        ) || self.act == Act::Hunt && touch;
        let open = matches!(self.act, Act::Hang | Act::Fiddle | Act::Settle | Act::Walk)
            || self.act == Act::Hunt && self.meal.map_or(false, |m| !m.real)
            || busy;
        let felt = if self.came && self.stay > 0. {
            None /* the hand that has just picked it lies beside it */
        } else if click {
            Some(TOUCH)
        } else if w.only == 3 {
            if touch {
                Some(TOUCH)
            } else {
                None
            }
        } else if touch {
            Some(TOUCH)
        } else if shake && self.act != Act::Hunt {
            Some(SHAKE)
        } else if wind {
            Some(WIND)
        } else {
            None
        };
        if let (Some(stim), Some(m)) = (felt, mouse.or(w.click)) {
            if click {
                self.power = 1.;
            }
            // in the first minutes the first one to trouble it is always shown the whirl
            if self.show.is_some() && !self.greeted && stim != SHAKE && w.only == 0 {
                self.greeted = true;
                self.last = 1;
                (self.heard, self.heat) = (-1., 1.);
                self.scare();
            } else if w.only == 7 {
            } else if w.only == 2 {
                if self.act != Act::Flee {
                    self.run(s, whole, m);
                }
            } else if open && self.heard > if click { 0.25 } else { 0.6 } {
                // one used to the hand often lets it be
                let a = if !busy && self.dice.one() < 0.7 * self.calm_hand && stim != SHAKE {
                    Answer::Nothing
                } else {
                    self.choose(stim, &[])
                };
                self.heard = 0.;
                self.heat = (self.heat + 1.).min(4.);
                self.shaking = 0.;
                if self.act == Act::Dangle {
                    self.stand();
                }
                self.answer(a, s, whole, m);
                // let be: what it was doing dies down
                if a == Answer::Nothing && matches!(self.act, Act::Whirl | Act::Bob) {
                    self.left = 0.;
                    self.swing = 1.;
                    let long = self.dice.from(8., 30.);
                    self.go(Act::Hang, long);
                }
            }
        }
        if w.only == 2
            && d < 2.2 * span
            && matches!(self.act, Act::Hang | Act::Fiddle | Act::Settle)
            && self.cool <= 0.
        {
            if let Some(m) = mouse {
                self.run(s, whole, m);
            }
        }
        if w.only == 7 {
            if matches!(self.act, Act::Hang | Act::Fiddle | Act::Settle) {
                self.since = 0.;
                self.go(Act::Whirl, 3.);
            }
            if self.act == Act::Whirl {
                self.left = self.left.max(1.);
            }
        }
        match self.act {
            Act::Hang if !hush && w.only != 3 => {
                self.stay -= dt;
                if w.only == 4 {
                    self.stay = self.stay.min(3.);
                }
                self.wear[self.spot] += dt / 900.;
                if self.stay <= 0. {
                    self.plan(s, whole, None);
                } else if w.own == 5 && self.dice.one() < dt / 60. {
                    // a clown twirls for no reason
                    self.since = 0.;
                    let long = self.dice.from(0.8, 1.6);
                    self.go(Act::Whirl, long);
                } else if self.left <= 0. {
                    self.fiddle = (self.dice.one() * 7.99) as usize;
                    let long = self.dice.from(0.8, 2.2);
                    self.go(Act::Fiddle, long);
                }
            }
            Act::Fiddle if self.left <= 0. || hush => {
                let long = self.dice.from(10., 40.);
                self.go(Act::Hang, long);
            }
            Act::Whirl if self.left <= 0. && w.only != 7 => {
                // the hand is still on it: it has had enough and goes; else it sways ever less and freezes
                match mouse.filter(|_| d < 0.6 * span) {
                    Some(m) => {
                        let a = self.choose(TOUCH, &[2, 3]);
                        self.answer(a, s, whole, m);
                    }
                    None => {
                        (self.cool, self.swing) = (1.2, 1.);
                        let long = self.dice.from(8., 30.);
                        self.go(Act::Hang, long);
                    }
                }
            }
            Act::Bob if self.left <= 0. => {
                self.cool = 1.2;
                let long = self.dice.from(8., 30.);
                self.go(Act::Hang, long);
            }
            Act::Back if (self.goal - self.pos).len() < 0.3 || self.left <= 0. => {
                self.cool = 3.;
                let long = self.dice.from(8., 30.);
                self.go(Act::Hang, long);
            }
            Act::Drop if self.left <= 0. => {
                let long = self.dice.from(2., 4.);
                self.swing = 1.;
                self.go(Act::Dangle, long);
            }
            Act::Dangle if self.left <= 0. => {
                // up its own thread again, or off to one side
                if self.dice.one() < 0.55 {
                    let long = (self.anchor - self.pos).len() / 8.;
                    self.go(Act::Climb, long.max(0.5));
                } else {
                    self.stand();
                    if let Some(m) = mouse {
                        self.run(s, whole, m);
                    } else {
                        self.plan(s, whole, None);
                    }
                }
            }
            Act::Climb if self.left <= 0. => {
                self.pos = self.anchor;
                self.stand();
                self.cool = 2.;
                let long = self.dice.from(8., 30.);
                self.go(Act::Hang, long);
            }
            Act::Turn if self.left <= 0. || around(self.bearing() - self.head).abs() < 0.3 => {
                self.go(Act::Walk, 90.)
            }
            // it stops dead and stays as it came, no turning about
            Act::Walk | Act::Flee if (self.goal - self.pos).len() < 0.25 || self.left <= 0. => {
                self.rest_head = self.head;
                self.go(Act::Settle, 0.6);
            }
            Act::Settle if self.left <= 0. => {
                (self.moving_off, self.came) = (false, false);
                let long = self.dice.from(8., 30.);
                self.stay = self.dice.from(600., 1500.);
                self.go(Act::Hang, long);
            }
            _ => {}
        }
        // a leg put out towards a quiet mouse: the curious one does it, so does one used to the person, and every one in its first minutes
        let meets = w.own == 4 || w.trust > 0.3 || self.show.map_or(false, |p| p.step >= 3);
        let from = if self.show.is_some() {
            0.65
        } else {
            1. - 0.5 * w.trust.max(0.)
        };
        if meets
            && !hush
            && self.act == Act::Hang
            && d > from * span
            && d < 2.6 * span
            && self.fast < 120.
            && self.held >= 0.
        {
            if let Some(p) = mouse.and_then(|m| s.world(m.0, m.1)) {
                self.point = p;
                self.asked = true;
                self.held += dt;
            }
            // the more it trusts the longer it holds it there
            if self.held > 5. + 20. * w.trust.max(0.) {
                self.held = -8.;
            }
        } else {
            self.held = if self.held < 0. {
                (self.held + dt).min(0.)
            } else {
                0.
            };
        }
        self.play(s, whole, mouse, d / span, dt);
    }

    /// the very first time: it comes down from the upper edge, hangs, whirls at the first approach, then meets the hand and takes a fly
    pub fn debut(&mut self) {
        self.show = Some(Show {
            step: 0,
            st: 0.,
            t: 0.,
            x: 0.,
        });
    }
    /// the fly of the show, asked for once
    pub fn call_fly(&mut self) -> bool {
        std::mem::take(&mut self.fly_wanted)
    }

    /// one frame of the show; `d` is how far the mouse is, in spans. What frightens it has already been answered above, the scenes go on when it hangs in peace again
    fn play(&mut self, s: &Stage, whole: (i32, i32), mouse: Option<(f32, f32)>, d: f32, dt: f32) {
        let Some(mut p) = self.show else { return };
        // told to do one thing only: that is done, not the show
        if self.only != 0 {
            self.show = None;
            return;
        }
        // picked in the settings: it walks up from the middle by itself, the show goes on from the place it gets to
        if self.came {
            if p.step < 2 {
                p.step = 2;
                p.st = 0.;
            }
            self.show = Some(p);
            return;
        }
        p.t += dt;
        p.st += dt;
        let (w, h) = (whole.0 as f32, whole.1 as f32);
        let span = ACROSS * s.unit;
        let calm = matches!(self.act, Act::Hang | Act::Fiddle);
        self.stay = self.stay.max(60.);
        match p.step {
            0 => {
                // from under the edge, already in sight: a thing half hidden there looks like a fault
                p.x = self.dice.from(0.62, 0.8) * w;
                if let Some(g) = s.world(p.x, 0.35 * span) {
                    let head = -FRAC_PI_2;
                    (
                        self.pos,
                        self.goal,
                        self.head,
                        self.rest_head,
                        self.spot,
                        self.placed,
                    ) = (g, g, head, head, 2, true);
                    self.web = 0.;
                    self.stand();
                    p.step = 1;
                    p.st = 0.;
                }
            }
            // down it comes
            1 => {
                if let Some(g) = s.world(p.x, h * 0.3) {
                    self.goal = g;
                    if matches!(self.act, Act::Hang | Act::Fiddle | Act::Walk | Act::Settle) {
                        self.act = Act::Walk;
                        self.left = 9.;
                    }
                    if (s.pixel(self.pos).1 - h * 0.3).abs() < 0.15 * span {
                        self.go(Act::Settle, 2.);
                        self.swing = 1.;
                        p.step = 2;
                        p.st = 0.;
                    }
                }
            }
            // the first one to come near is shown the whirl; if nobody comes, on with it
            2 => {
                if mouse.is_some()
                    && d < 1.6
                    && p.st > 3.
                    && matches!(self.act, Act::Hang | Act::Fiddle | Act::Settle | Act::Whirl)
                {
                    self.since = 0.;
                    self.go(Act::Whirl, 5.);
                    p.step = 3;
                    p.st = 0.;
                } else if p.st > 45. {
                    p.step = 3;
                    p.st = 0.;
                }
            }
            // now it hangs and meets a quiet hand (the leg is put out above); towards the end comes a fly
            3 => {
                if calm && p.t > 85. && p.st > 25. {
                    self.fly_wanted = true;
                    p.step = 4;
                    p.st = 0.;
                }
            }
            _ => {
                if p.st > 60. {
                    self.show = None;
                    return;
                }
            }
        }
        self.show = Some(p);
    }

    /// what it is busy with, in the words of mind::WANTS
    pub fn want(&self) -> usize {
        match self.act {
            Act::Whirl
            | Act::Flee
            | Act::Bob
            | Act::Drop
            | Act::Dangle
            | Act::Climb
            | Act::Back => 2,
            Act::Walk | Act::Turn => 4,
            Act::Hunt => 1,
            _ => {
                if self.only == 3 {
                    3
                } else {
                    0
                }
            }
        }
    }

    /// the i-th place to hang: two upper corners, under the upper edge, two lower corners
    fn spot_at(&mut self, s: &Stage, whole: (i32, i32), i: usize) -> Option<(V, f32)> {
        let (p, head) = self.places(s, whole)[i];
        s.world(p.0, p.1).map(|g| (g, head))
    }

    fn places(&mut self, s: &Stage, whole: (i32, i32)) -> [((f32, f32), f32); 5] {
        let (w, h) = (whole.0 as f32, whole.1 as f32);
        let m = LANE * s.unit;
        let along = self.dice.from(0.2, 0.8) * w;
        [
            ((m, m), -0.25 * PI),
            ((w - m, m), -0.75 * PI),
            ((along, m), -FRAC_PI_2),
            ((m, h - m), 0.25 * PI),
            ((w - m, h - m), 0.75 * PI),
        ]
    }

    fn bearing(&self) -> f32 {
        let d = self.goal - self.pos;
        d.1.atan2(d.0)
    }

    /// the next place to hang: always under the upper edge, and no great way along it; from a mouse, to the other side
    fn plan(&mut self, s: &Stage, whole: (i32, i32), from: Option<(f32, f32)>) {
        let w = whole.0 as f32;
        let m = LANE * s.unit;
        let span = ACROSS * s.unit;
        let at = s.pixel(self.pos);
        let way = match from {
            Some(mo) => {
                if at.0 >= mo.0 {
                    1.
                } else {
                    -1.
                }
            }
            None => {
                if self.dice.one() < 0.5 {
                    1.
                } else {
                    -1.
                }
            }
        };
        let far = if self.only == 4 {
            self.dice.from(2., 9.)
        } else if from.is_some() {
            self.dice.from(3.2, 5.5)
        } else {
            self.dice.from(1.5, 4.)
        } * span;
        let mut x = (at.0 + way * far).clamp(m, w - m);
        // a wall is in the way: then the other way it is
        if (x - at.0).abs() < 1.5 * span {
            x = (at.0 - way * far).clamp(m, w - m);
        }
        let (spot, head) = if x <= m + 1. {
            (0, -0.25 * PI)
        } else if x >= w - m - 1. {
            (1, -0.75 * PI)
        } else {
            (2, -FRAC_PI_2)
        };
        if let Some(g) = s.world(x, m) {
            self.spot = spot;
            self.goal = g;
            self.rest_head = head;
            self.moving_off = true;
            self.go(Act::Turn, 1.6);
        }
    }

    /// feet lift one by one when they have been left too far from their places; never two neighbours at once
    fn walk(&mut self, dt: f32, vel: V, turn: f32) {
        let pace = vel.len();
        let going = pace > 0.05 || turn.abs() > 0.05;
        let swing = if pace > 26. {
            0.075
        } else if pace > 12. {
            0.085
        } else if pace > 6. {
            0.13
        } else {
            0.24
        };
        for i in 0..8 {
            let f = &mut self.feet[i];
            if !f.up {
                continue;
            }
            f.u = (f.u + dt / f.long).min(1.);
            let k = smooth(f.u);
            f.at = f.from + (f.to - f.from) * k + V(0., 0., (f.u * PI).sin() * 2.2);
            if f.u >= 1. {
                f.at = f.to;
                f.up = false;
            }
        }
        self.stepping -= dt;
        let (lo, hi) = self.bounds;
        let clamp = |q: V| {
            V(
                q.0.clamp(lo.0 + 0.2, hi.0 - 0.2),
                q.1.clamp(lo.1 + 0.2, hi.1 - 0.2),
                0.,
            )
        };
        let air = self.feet.iter().filter(|f| f.up).count();
        let off: [f32; 8] = std::array::from_fn(|i| {
            (self.home(i, self.pos, self.head) - self.feet[i].at)
                .flat()
                .len()
        });
        if going {
            // the two fours by turns: first of the left, second of the right, third of the left, fourth of the right, then the others
            // at a run the second four lifts while the first comes down, or the body leaves its legs behind
            if self.feet.iter().any(|f| f.up && (pace <= 12. || f.u < 0.7)) {
                return;
            }
            let group = |i: usize| (i / 2 + i % 2) % 2;
            let worst = |g: usize| {
                (0..8)
                    .filter(|i| group(*i) == g)
                    .map(|i| off[i])
                    .fold(0., f32::max)
            };
            let g = if air > 0 {
                let up = (0..8).find(|i| self.feet[*i].up).unwrap();
                1 - group(up)
            } else if worst(0) >= worst(1) {
                0
            } else {
                1
            };
            if (0..8).any(|i| group(i) == g && self.feet[i].up) {
                return;
            }
            if worst(g) < 0.5 {
                return;
            }
            let ahead = swing * 1.5;
            let (future, head) = (self.pos + vel * ahead, self.head + turn * ahead);
            // the last steps of a way come down where the feet will stay: it stops and is still, with nothing left to put right
            let left = (self.goal - self.pos).flat();
            let last = matches!(self.act, Act::Walk | Act::Flee | Act::Back)
                && left.len() < pace * (ahead + swing) + 0.5;
            let (future, head) = if last {
                (self.goal.flat(), self.head)
            } else {
                (future, head)
            };
            for i in (0..8).filter(|i| group(*i) == g) {
                let to = clamp(if last {
                    self.home_in(i, future, head, 1.)
                } else {
                    self.home(i, future, head)
                });
                let f = &mut self.feet[i];
                *f = Foot {
                    at: f.at,
                    from: f.at.flat(),
                    to,
                    u: 0.,
                    long: swing,
                    up: true,
                };
            }
            return;
        }
        // standing: what is badly out of place is put right in one quick step, four legs at the most; the rest stays as it came down
        if air > 0 || self.stepping > 0. {
            return;
        }
        let group = |i: usize| (i / 2 + i % 2) % 2;
        let worst = (0..8).max_by(|a, b| off[*a].total_cmp(&off[*b])).unwrap();
        if off[worst] < 1.5 {
            return;
        }
        for i in (0..8).filter(|i| group(*i) == group(worst) && off[*i] > 0.6) {
            let to = clamp(self.home_in(i, self.pos, self.head, 1.));
            let f = &mut self.feet[i];
            *f = Foot {
                at: f.at,
                from: f.at.flat(),
                to,
                u: 0.,
                long: 0.11,
                up: true,
            };
        }
        self.stepping = 0.02;
    }

    fn pose(&mut self) {
        let e = smooth(self.whirl);
        // the body goes round in an ellipse over the feet that stand
        let sn = self.phase.sin();
        let round = self.orbit(self.phase);
        let side = V(-self.head.sin(), self.head.cos(), 0.);
        // at rest nothing moves at all, so no picture has to be drawn anew
        // in a hunt it rises high on its legs
        let hunt = self.meal.filter(|_| self.act == Act::Hunt);
        let high = hunt.map_or(0., |m| if (2..6).contains(&m.phase) { 1.4 } else { 0. });
        let z = 1.0 - 0.15 * self.web + (self.phase * 2.).sin() * 0.22 * e + high;
        // a bob is a slow wide sway that dies away
        let bob = if self.act == Act::Bob {
            (self.left * TAU * 1.1).sin() * (self.left * 0.5).min(1.) * 1.7
        } else {
            0.
        };
        let body = self.pos
            + round
            + side * (bob + (self.t * 5.).sin() * 0.9 * self.swing * self.swing)
            + V(0., 0., z);
        let head = self.head + sn * 0.35 * e + bob * 0.06;
        self.body = body;
        let (f, l, up) = (
            V(head.cos(), head.sin(), 0.),
            V(-head.sin(), head.cos(), 0.),
            V(0., 0., 1.),
        );
        let at = |x: f32, y: f32, z: f32| body + f * x + l * y + up * z;
        let mut limbs = Vec::with_capacity(60);
        let mut knees = Vec::with_capacity(16);
        let limb = |a: V, b: V, ra: f32, rb: f32, ca: C, cb: C| Limb {
            a,
            ra,
            b,
            rb,
            ca,
            cb,
        };
        let thick: [f32; 5] = std::array::from_fn(|i| THICK[i] / UNIT * 0.5);
        for i in 0..8 {
            let (k, s) = (i / 2, if i % 2 == 0 { 1. } else { -1. });
            let p = &PLAN[k];
            let hip = at(p.hip.0, p.hip.1 * s, -0.02);
            let mut foot = self.feet[i].at;
            if self.act == Act::Fiddle && self.fiddle == i {
                let k = (self.left * 3.).min(1.).max(0.);
                foot = foot
                    + V(
                        (self.t * 9.).sin() * 0.45,
                        (self.t * 6.3).cos() * 0.45,
                        0.8 + 0.35 * (self.t * 11.).sin(),
                    ) * k;
            }
            if let Some(m) = hunt {
                let to = (m.at - self.pos).flat().unit();
                let across = V(-to.1, to.0, 0.);
                // the hind legs draw silk out and throw it at the prey, short of touching it
                if k == 3 && matches!(m.phase, 2 | 4) {
                    let beat = ((m.t * 2.6 + if s > 0. { 0.5 } else { 0. }).fract() * PI).sin();
                    let aim = m.at - to * 1.5 + across * (0.7 * s) + V(0., 0., 1.2);
                    foot = foot + (aim - foot) * (beat * 0.9);
                }
                // winding: it stands wide on the first pair and one hind leg, the second and third pairs hold the bundle from
                // its two sides and work it by turns, and the hind legs by turns draw thread to it from the spinnerets
                if matches!(m.phase, 3 | 5) {
                    let in_ = if m.phase == 3 {
                        smooth(((m.t - 0.45) / 0.35).clamp(0., 1.))
                    } else {
                        smooth((m.t / 0.25).clamp(0., 1.))
                    };
                    let place = match k {
                        0 => m.at + across * (5.6 * s) + to * 2.2,
                        1 | 2 => {
                            // the second of one side goes with the third of the other: one pair holds while the other takes a new grip
                            let beat =
                                (m.t * 2.2 + if (k == 1) == (s > 0.) { 0. } else { 0.5 }).fract();
                            let lift = if beat < 0.45 {
                                (beat / 0.45 * PI).sin()
                            } else {
                                0.
                            };
                            let along = if k == 1 { 0.75 } else { -0.75 };
                            m.at + across * (s * (0.95 + 1.5 * lift))
                                + to * (along * (1. + 0.8 * lift))
                                + V(0., 0., 0.35 + 1.1 * lift)
                        }
                        _ => {
                            let stand = self.pos - to * 3.6 + across * (5.2 * s);
                            let beat = draw(m.t, s);
                            stand
                                + (m.at - to * 0.9 + across * (2.9 * s) - stand) * beat
                                + V(0., 0., 1.4 * beat)
                        }
                    };
                    foot = foot + (place - foot) * in_;
                }
            }
            if i == if self.point.1 > self.pos.1 { 0 } else { 1 } && self.pointing > 0. {
                let to = (self.point - foot).flat();
                foot =
                    foot + (to.unit() * to.len().min(2.5) + V(0., 0., 1.4)) * smooth(self.pointing);
            }
            // The leg is drawn as it is to be seen: a single bow from the hip to the foot, every joint turning the same way, so that
            // no angle of the camera can fold it into a zigzag. The heights are taken back out of the place on the screen.
            let seen = |q: V| V(q.0, q.1 + LEAN * q.2, 0.);
            let (from, to) = (seen(hip), seen(foot));
            let line = to - from;
            // in the whirl the knees give after the body
            let give = 1. + 0.45 * (self.phase * self.dir - 1.3 - i as f32 * 0.4).sin() * e;
            // holding a bundle, the elbows of the second and third pairs go well out to the sides
            let bow = match hunt {
                Some(m) if matches!(m.phase, 3 | 5) && (k == 1 || k == 2) => {
                    if k == 1 {
                        0.24
                    } else {
                        -0.3
                    }
                }
                _ => p.bow,
            };
            let off = V(-line.1, line.0, 0.) * (s * bow * give);
            let j: [V; 6] = std::array::from_fn(|n| {
                let (along, aside, high) = BOW[n];
                if n == 0 {
                    return hip;
                }
                if n == 5 {
                    return foot;
                }
                let q = from + line * along + off * aside;
                let z = high + foot.2 * along;
                V(q.0, q.1 - LEAN * z, z)
            });
            for n in 0..5 {
                let end = thick[(n + 1).min(4)];
                limbs.push(limb(j[n], j[n + 1], thick[n], end, LEG, LEG));
            }
            // the dark knee and the pale ring just past it
            let knee = j[1] + V(0., 0., 0.06);
            let next = j[2] + V(0., 0., 0.06);
            let step = (next - knee).unit();
            knees.push(limb(
                knee - step * 0.10,
                knee + step * 0.12,
                0.115,
                0.115,
                JOINT,
                JOINT,
            ));
            knees.push(limb(
                knee + step * 0.24,
                knee + step * 0.44,
                0.082,
                0.082,
                RING,
                RING,
            ));
        }
        limbs.append(&mut knees);
        for s in [1f32, -1.] {
            let elbow = at(0.64, 0.18 * s, 0.02);
            limbs.push(limb(at(0.40, 0.10 * s, -0.02), elbow, 0.06, 0.06, LEG, LEG));
            limbs.push(limb(
                elbow,
                at(0.78, 0.09 * s, -0.10),
                0.08,
                0.06,
                KNEE,
                KNEE,
            ));
        }
        self.fangs = at(0.66, 0., -0.09);
        // the abdomen lags behind in the whirl and swings wider
        let lag = self.orbit(self.phase - 0.7 * self.dir) - round;
        let tail = head + (self.phase - 0.9 * self.dir).sin() * 0.3 * e;
        let (tf, tl) = (
            V(tail.cos(), tail.sin(), 0.),
            V(-tail.sin(), tail.cos(), 0.),
        );
        let waist = at(-0.13, 0., 0.04);
        let belly = waist - tf * 0.70 + lag * 0.2 + up * 0.20;
        // the thread it hangs by after a drop, and the silk thrown over a prey
        let spinner = belly - tf * 0.66;
        if matches!(self.act, Act::Drop | Act::Dangle | Act::Climb) {
            limbs.push(limb(
                spinner,
                self.anchor + V(0., 0., 1.),
                0.05,
                0.05,
                SILK,
                SILK,
            ));
        }
        if let Some(m) = hunt.filter(|m| (2..6).contains(&m.phase)) {
            // from the spinnerets over the claws of the hind legs to the prey, slack
            if m.phase != 4 {
                let winding = matches!(m.phase, 3 | 5);
                for i in [6, 7] {
                    // while winding, only the leg that is drawing just now has the thread
                    if winding && draw(m.t, if i == 6 { 1. } else { -1. }) < 0.15 {
                        continue;
                    }
                    let claw = limbs[i * 5 + 4].b;
                    limbs.push(limb(spinner, claw, 0.032, 0.032, SILK, SILK));
                    limbs.push(limb(claw, m.at + V(0., 0., 0.3), 0.032, 0.032, SILK, SILK));
                }
            }
            // and round the prey itself ever more turns of it, going round with the bundle
            let turns = (m.wrapped * 9.) as usize;
            let spin = if matches!(m.phase, 3 | 5) {
                m.t * 9.
            } else {
                m.t * 2.
            };
            for n in 0..turns.min(if matches!(m.phase, 3 | 5) { 5 } else { 9 }) {
                let (a, r) = (n as f32 * 2.4 + spin, 0.8 + 0.07 * n as f32);
                let on = |a: f32| m.at + V(a.cos() * r, a.sin() * r * 0.7, 0.35);
                limbs.push(limb(on(a), on(a + 2.2), 0.038, 0.038, SILK, SILK));
            }
        }
        self.limbs = limbs;
        let m: M = [f, l, up];
        let tm: M = [tf, tl, up];
        let ball = |at: V, half: V, m: M, col: C, kind: f32| Ball {
            at,
            half,
            m,
            col,
            kind,
        };
        self.balls = vec![
            ball(at(0.20, 0., 0.04), V(0.34, 0.32, 0.24), m, SHIELD, BODY),
            ball(belly, V(0.68, 0.36, 0.34), tm, BELLY, BODY),
            ball(waist, V(0.14, 0.08, 0.08), m, PATCH, BODY),
            // the dark patch on the shield and two faint blots on the back
            ball(at(0.14, 0., 0.27), V(0.18, 0.11, 0.08), m, PATCH, BODY),
            ball(
                belly + tf * 0.20 + up * 0.28,
                V(0.16, 0.13, 0.07),
                tm,
                BLOT,
                BODY,
            ),
            ball(
                belly - tf * 0.24 + up * 0.27,
                V(0.13, 0.11, 0.07),
                tm,
                BLOT,
                BODY,
            ),
        ];
        // where the body has just been it still shows, faintly: the body only, or it all runs into a tangle
        if e > 0.4 {
            for k in 1..4 {
                let off = self.orbit(self.phase - 0.38 * k as f32 * self.dir)
                    - round
                    - up * (0.25 * k as f32);
                self.balls.push(ball(
                    belly + off,
                    V(0.68, 0.36, 0.2) * (1. - 0.08 * k as f32),
                    tm,
                    TRACE,
                    GONE,
                ));
            }
        }
    }
}

impl Animal for Pholcus {
    fn put(&mut self, at: V, _: f32) {
        let head = -FRAC_PI_2;
        (
            self.pos,
            self.goal,
            self.head,
            self.rest_head,
            self.spot,
            self.placed,
        ) = (at, at, head, head, 2, true);
        (self.meal, self.moving_off, self.web, self.swing, self.whirl) = (None, false, 0., 0., 0.);
        self.go(Act::Hang, 100.);
        (self.stay, self.came) = (2., true);
        self.stand();
    }
    fn step(&mut self, dt: f32, _: Option<V>) {
        // the stage quickens the time of the small ones; this one is slow by nature
        let dt = dt / self.tempo;
        self.t += dt;
        let (old, was) = (self.pos, self.head);
        if matches!(self.act, Act::Drop | Act::Dangle | Act::Climb) {
            // on its thread: the legs hang about it, holding nothing
            let k = (self.left
                / if self.act == Act::Drop {
                    0.4
                } else {
                    ((self.anchor - self.below).len() / 8.).max(0.5)
                })
            .clamp(0., 1.);
            self.pos = match self.act {
                Act::Drop => self.anchor + (self.below - self.anchor) * ((1. - k) * (1. - k)),
                Act::Climb => self.anchor + (self.below - self.anchor) * k,
                _ => self.below,
            };
            self.web = 0.6;
            for i in 0..8 {
                let h = self.home(i, self.pos, self.head);
                let h = self.pos + (h - self.pos) * 0.78;
                self.feet[i] = Foot {
                    at: h,
                    from: h,
                    to: h,
                    u: 1.,
                    long: 0.2,
                    up: true,
                };
            }
            self.swing = (self.swing - dt / 4.).max(0.);
            self.whirl = (self.whirl - dt / 0.2).max(0.);
            self.pose();
            return;
        }
        let (stalk_pace, stalk_face) = if self.act == Act::Hunt {
            self.stalk(dt)
        } else {
            (0., None)
        };
        self.swing = (self.swing - dt / 4.).max(0.);
        self.pointing =
            (self.pointing + if self.asked { dt / 1.2 } else { -dt / 0.4 }).clamp(0., 1.);
        let moving = matches!(self.act, Act::Walk | Act::Flee | Act::Back);
        let top = match self.act {
            Act::Walk => WALK,
            Act::Flee => FLEE,
            Act::Back => WALK * 1.6,
            _ => 0.,
        };
        // stepping back it does not turn round
        let off = if self.act == Act::Back {
            0.
        } else {
            around(self.bearing() - self.head)
        };
        let want = if moving {
            let d = (self.goal - self.pos).len();
            top * (1. - off.abs() / 1.6).clamp(0.15, 1.) * (d / 1.2).clamp(0.2, 1.)
        } else {
            0.
        };
        self.speed += (want - self.speed)
            * ez(
                dt,
                if self.act == Act::Flee {
                    22.
                } else if moving {
                    3.5
                } else {
                    9.
                },
            );
        let aim = match self.act {
            Act::Turn | Act::Walk | Act::Flee => Some(off),
            Act::Settle => Some(around(self.rest_head - self.head)),
            _ => None,
        };
        if let Some(a) = aim.or(stalk_face.map(|f| around(f - self.head))) {
            let most = if self.act == Act::Flee {
                18.
            } else if self.act == Act::Hunt {
                5.
            } else {
                1.4
            };
            self.head += (a * 3.).clamp(-most, most) * dt;
        }
        if moving {
            let d = (self.goal - self.pos).flat();
            let far = d.len();
            self.pos = self.pos + d.unit() * (self.speed * dt).min(far);
        }
        let _ = stalk_pace;
        let settled = matches!(
            self.act,
            Act::Hang | Act::Fiddle | Act::Settle | Act::Whirl | Act::Bob | Act::Hunt
        );
        self.web += ((settled as i32 as f32) - self.web) * ez(dt, if settled { 1.2 } else { 4. });
        // the whirl grows over half a second and dies down over a second; the feet stay where they are
        let on = self.act == Act::Whirl;
        self.since += dt;
        if on && self.whirl <= 0. {
            let f = &mut self.fancy;
            self.dir = if f.one() < 0.5 { -1. } else { 1. };
            (self.squash, self.tilt, self.arc) =
                (f.from(0.68, 0.95), f.from(-0.45, 0.45), f.from(5.2, 6.1));
            self.wide = SWING * f.from(0.95, 1.08) * (1. + 0.3 * self.power);
        }
        if on {
            self.wide += (SWING * (1. + 0.3 * self.power) - self.wide).max(0.) * ez(dt, 3.);
        } else if self.whirl <= 0. {
            self.power = 0.;
        }
        self.whirl = (self.whirl
            + if on {
                dt / 0.35
            } else {
                -dt / if moving { 0.2 } else { 1.1 }
            })
        .clamp(0., 1.);
        if self.whirl > 0. {
            self.phase = (self.phase + self.dir * dt * TAU * WHIRL * (0.3 + 0.7 * self.whirl))
                .rem_euclid(TAU * 100.);
        }
        if !on && (moving || self.whirl <= 0.01) {
            self.walk(
                dt,
                (self.pos - old) * (1. / dt.max(1e-4)),
                around(self.head - was) / dt.max(1e-4),
            );
        } else {
            for f in self.feet.iter_mut().filter(|f| f.up) {
                f.u = (f.u + dt / 0.12).min(1.);
                f.at = f.from + (f.to - f.from) * smooth(f.u);
                if f.u >= 1. {
                    f.up = false;
                }
            }
        }
        self.pose();
    }
    fn place(&self) -> V {
        self.body.flat()
    }
    fn limbs(&self) -> &[Limb] {
        &self.limbs
    }
    fn balls(&self) -> &[Ball] {
        &self.balls
    }
    fn fur(&self) -> Vec<[f32; 11]> {
        vec![]
    }
    fn calm(&self) -> bool {
        (self.act == Act::Hang
            || self.act == Act::Hunt && self.meal.map_or(false, |m| m.phase == 8 && m.t > 1.))
            && self.whirl <= 0.
            && self.pointing <= 0.
            && self.swing <= 0.05
            && self.feet.iter().all(|f| !f.up)
    }
    fn prey(&mut self, at: V) {
        (self.prey, self.named) = (at.flat(), true);
    }
    fn dine(&mut self, fly: Option<V>) -> Option<(f32, f32, bool, bool)> {
        self.feed(fly)
    }
    fn bite(&self) -> f32 {
        0.75
    }
    fn jaws(&self) -> Option<V> {
        Some(self.fangs)
    }
    fn own_ways(&mut self, s: &Stage, w: &Ways) -> usize {
        self.live(s, w);
        self.want()
    }
    fn first_minutes(&mut self) {
        self.debut();
    }
    fn call_fly(&mut self) -> bool {
        Pholcus::call_fly(self)
    }
    fn planted(&self) -> u8 {
        (0..8)
            .filter(|i| !self.feet[*i].up && !(self.act == Act::Fiddle && self.fiddle == *i))
            .fold(0, |a, i| a | 1 << i)
    }
    fn span(&self) -> f32 {
        SPAN
    }
    fn thin(&self) -> bool {
        true
    }
    /// the ring of letters behind the body: its middle, its two half-axes, then where the head of the trail is, which way round, how strong and how long
    fn ring(&self) -> Option<[V; 5]> {
        let strength = smooth((self.whirl / 0.75).clamp(0., 1.));
        if strength <= 0. {
            return None;
        }
        let f = V(self.head.cos(), self.head.sin(), 0.);
        let middle = self.pos - f * 0.83 + V(0., 0., 1.2 - 0.15 * self.web);
        // a little outside the path of the middle of the body: the round of its far end
        let r = self.wide * smooth(self.whirl) * 1.12;
        let flat = if self.act == Act::Whirl {
            self.squash
        } else {
            self.squash * self.whirl * self.whirl
        };
        let (c, s) = (self.tilt.cos(), self.tilt.sin());
        let (a, b) = (V(c, s, 0.) * r, V(-s, c, 0.) * (r * flat.max(0.12)));
        Some([
            middle,
            a,
            b,
            V(self.phase - 0.14 * self.dir, self.dir, strength),
            V(self.arc * (0.5 + 0.5 * self.whirl), self.t, 0.),
        ])
    }
    fn room(&mut self, _: V, _: V) {}
    fn resized(&mut self, k: f32) {
        let by = (self.pos * (k - 1.)).flat();
        self.pos = self.pos + by;
        self.goal = self.goal * k;
        for q in [
            &mut self.body,
            &mut self.fangs,
            &mut self.prey,
            &mut self.point,
            &mut self.anchor,
            &mut self.below,
        ] {
            *q = *q + by;
        }
        if let Some(m) = &mut self.meal {
            (m.at, m.home) = (m.at + by, m.home + by);
        }
        for f in &mut self.feet {
            f.at = f.at + by;
            f.from = f.from + by;
            f.to = f.to + by;
        }
        self.pose();
    }
    fn face(&self) -> f32 {
        self.head
    }
    fn mood(&self) -> String {
        self.show.map_or_else(
            || format!("{:?}", self.act),
            |p| {
                format!(
                    "{:?} {}{}",
                    self.act,
                    p.step,
                    if self.pointing > 0.5 { " leg" } else { "" }
                )
            },
        )
    }
    fn rush(&mut self, _: f32) {}
    fn sleep(&mut self, _: bool) {}
    fn tempo(&mut self, k: f32) {
        self.tempo = k.max(0.1);
    }
}

/// how far the hind leg of side `s` is in drawing its thread, t seconds into the winding
fn draw(t: f32, s: f32) -> f32 {
    let beat = (t * 1.4 + if s > 0. { 0. } else { 0.5 }).fract();
    if beat < 0.5 {
        (beat * 2. * PI).sin()
    } else {
        0.
    }
}

/// a new one on a stage of its own, as the program would show it
pub fn born(
    g: &crate::gl::Gl,
    seed: u64,
    whole: (i32, i32),
    unit: f32,
    light: f32,
    head: f32,
) -> (Pholcus, Stage) {
    let b = Pholcus::new(V(0., 0., 0.), head, seed);
    let mut s = Stage::new(g.clone(), &b, 1);
    let cell = std::env::var("CW")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(CELL);
    s.size(whole.0, whole.1, cell, unit);
    s.behind(light);
    s.camera();
    s.noisy = false; // letters left behind are only for the whirl
    (b, s)
}

#[test]
fn hangs_in_place_until_troubled_and_keeps_its_feet_while_whirling() {
    let mut p = Pholcus::new(V(0., 0., 0.), -FRAC_PI_2, 5);
    let feet: Vec<V> = p.feet.iter().map(|f| f.at).collect();
    p.scare();
    let mut top = 0f32;
    for _ in 0..180 {
        p.step(1. / 60., None);
        top = top.max(p.place().len());
        for i in 0..8 {
            assert_eq!(p.limbs()[i * 5 + 4].b, feet[i]);
        }
    }
    assert!(top > 1. && top < SWING + 0.3, "swing {top}");
}

impl Pholcus {
    /// for the checks: nobody has troubled it for a long time
    pub fn rested(&mut self) {
        self.heat = 0.;
    }
    /// for the checks: walk there now
    pub fn go_to(&mut self, goal: V) {
        self.goal = goal;
        self.act = Act::Walk;
        self.left = 90.;
    }
}
