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
/// walking and leaving, units a second
const WALK: f32 = 4.2;
const FLEE: f32 = 20.;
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
    Reach,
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
    /// how long the trouble has gone on
    pub trouble: f32,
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
    /// seconds till it moves to another corner by itself
    stay: f32,
    /// how tired each of the places has grown, and which it is in
    wear: [f32; 5],
    spot: usize,
    /// how used it is to the hand, 0..1
    calm_hand: f32,
    /// a sleepy one answers late: how long the mouse has been at it
    lasted: f32,
    /// the fly it reaches for, whether it was named this frame, and how far the front legs have got there 0..1
    prey: V,
    named: bool,
    reach: f32,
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
    moving_off: bool,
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
            trouble: 0.,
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
            stay: 240.,
            wear: [0.; 5],
            spot: 2,
            lasted: 0.,
            calm_hand: 0.,
            prey: at,
            named: false,
            reach: 0.,
            point: at,
            pointing: 0.,
            asked: false,
            show: None,
            swing: 0.,
            held: 0.,
            fly_wanted: false,
            was_near: false,
            moving_off: false,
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
        let (k, side) = (i / 2, if i % 2 == 0 { 1. } else { -1. });
        let p = &PLAN[k];
        let a = p.walk.0 + (p.hang.0 - p.walk.0) * self.web;
        let r = p.walk.1 + (p.hang.1 - p.walk.1) * self.web;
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

    /// something frightening: begin to whirl, or go on
    pub fn scare(&mut self) {
        // the faster the hand and the longer it goes on, the wider and longer the whirl
        let fright = ((self.fast - 90.) / 700. + self.trouble * 0.15).clamp(0., 1.);
        self.power = self.power.max(fright);
        match self.act {
            Act::Whirl => self.left = self.left.max(1.2),
            Act::Flee => {}
            // it has already made up its mind to go
            Act::Turn if self.moving_off => {}
            _ if self.cool > 0. => {}
            _ => {
                // an evil one sways longer
                let long = self.dice.from(2., 3.5)
                    * (0.85 + 0.5 * self.power)
                    * if self.own == 1 { 1.6 } else { 1. }
                    * (1. - 0.4 * self.calm_hand);
                self.wear[self.spot] += 0.5;
                // frightened again and again it does not stay to be frightened once more
                self.trouble += 0.35;
                self.since = 0.;
                self.go(Act::Whirl, long);
            }
        }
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
        let (mut near, mut sudden, mut d) = (false, false, 1e9f32);
        if let Some(m) = mouse {
            let v = self
                .was
                .map_or(0., |w| (m.0 - w.0).hypot(m.1 - w.1) / dt.max(1e-3));
            self.fast += (v - self.fast) * ez(dt, 20.);
            d = (m.0 - at.0).hypot(m.1 - at.1);
            // asleep it feels only a near touch; told to run away it sees the mouse from far off
            near = d < span
                * match (w.only, w.own) {
                    (3, _) => 0.35,
                    (2, _) => 2.2,
                    (_, 1) => 1.25,
                    _ => 1.,
                }
                * if w.only == 0 {
                    1. - 0.5 * w.trust.max(0.)
                } else {
                    1.
                };
            sudden = w.only != 3 && self.fast > SUDDEN && d < 2.2 * span;
        }
        self.was = mouse;
        self.cool -= dt;
        self.left -= dt;
        // what hangs does not mind a thing that rests near it: it is the coming and the stirring there that trouble it, or a touch
        // close is nearer than the reach of its legs and a little more: what passes farther off is only looked at
        let close = near && (w.only == 2 || d < 0.75 * span);
        let entered = close && !std::mem::replace(&mut self.was_near, close);
        self.was_near = close;
        let on_it = d < 0.3 * span;
        let mut alarm = sudden && d < 1.6 * span
            || entered && self.fast > 15.
            || close && (self.fast > 90. || on_it)
            || near && w.only == 2;
        if w.own == 6 {
            self.lasted = if alarm { self.lasted + dt } else { 0. };
            alarm = self.lasted > 0.6;
        }
        // used to the hand it sways shorter
        self.calm_hand = w.trust.max(0.);
        let click = w
            .click
            .map_or(false, |c| (c.0 - at.0).hypot(c.1 - at.1) < 0.35 * span);
        // trouble adds up over one visit after another and is slow to be forgotten
        // a hand that stays by it while it whirls is trouble too, however quiet
        self.trouble = if alarm || self.act == Act::Whirl && d < 0.8 * span {
            self.trouble + dt
        } else {
            (self.trouble - 0.03 * dt).max(0.)
        };
        if click {
            (self.cool, self.power) = (0., 1.);
        }
        if alarm || click {
            self.scare();
        }
        // somebody types beside it: not a leg is moved
        let hush = w
            .typing
            .map_or(false, |t| (t.0 - at.0).hypot(t.1 - at.1) < 1.6 * span);
        for x in &mut self.wear {
            *x = (*x - dt / 900.).max(0.);
        }
        self.asked = false;
        // how long it bears it before it goes: a coward leaves early, an evil one holds its ground
        let bears = match (w.only, w.own) {
            (2, _) => 0.2,
            (_, 3) => 0.4,
            (_, 1) => 3.,
            _ => 1.,
        } * (1. + 4. * w.trust.max(0.));
        // a touch is more than it will bear: it whirls first and then goes
        if click && w.only != 7 && w.only != 3 {
            self.trouble = self.trouble.max(bears + 0.1);
        }
        if w.only == 7 {
            if matches!(self.act, Act::Hang | Act::Fiddle | Act::Settle) {
                self.since = 0.;
                self.go(Act::Whirl, 2.);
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
            // the trouble has gone on through a long whirl: only now it walks away
            Act::Whirl
                if self.trouble > bears
                    && self.since > if w.own == 3 { 0.5 } else { 1.0 }
                    && w.only != 7
                    && mouse.is_some()
                    && !self.moving_off =>
            {
                self.plan(s, whole, mouse)
            }
            Act::Whirl if self.left <= 0. => {
                // once it has swayed, the same hand is let be for a while
                self.cool = if w.own == 3 { 1.5 } else { 3. };
                // frightened on the way, it goes on to where it was going
                if self.moving_off {
                    self.go(Act::Turn, 1.6);
                } else {
                    let long = self.dice.from(8., 30.);
                    self.go(Act::Hang, long);
                }
            }
            Act::Turn if self.left <= 0. || around(self.bearing() - self.head).abs() < 0.3 => {
                let act = if self.trouble > 0. {
                    Act::Flee
                } else {
                    Act::Walk
                };
                self.go(act, 90.);
            }
            Act::Walk | Act::Flee if (self.goal - self.pos).len() < 0.25 || self.left <= 0. => {
                self.go(Act::Settle, 4.)
            }
            Act::Settle if self.left <= 0. => {
                self.trouble = 0.;
                self.moving_off = false;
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
            Act::Whirl | Act::Flee => 2,
            Act::Walk | Act::Turn => 4,
            Act::Reach => 1,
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
        let quick = self.act == Act::Flee;
        let going = vel.len() > 0.05 || turn.abs() > 0.05;
        let swing = if quick { 0.12 } else { 0.34 };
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
        let mut air = self.feet.iter().filter(|f| f.up).count();
        // how far ahead of its place a foot is put down
        let ahead = swing + if quick { 0.07 } else { 0.22 };
        let future = self.pos + vel * ahead;
        let head = self.head + turn * ahead;
        let need = if !going {
            0.55
        } else if quick {
            0.80
        } else {
            1.7
        };
        let mut wish: Vec<(f32, usize)> = (0..8)
            .map(|i| {
                let now = (self.home(i, self.pos, self.head) - self.feet[i].at)
                    .flat()
                    .len();
                (now, i)
            })
            .filter(|(d, i)| !self.feet[*i].up && *d > need)
            .collect();
        wish.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (d, i) in wish {
            let others = [
                i ^ 1,
                (i + 2).min(8 + (i % 2) - 2),
                i.saturating_sub(2).max(i % 2),
            ];
            let held = others.iter().any(|j| *j != i && self.feet[*j].up);
            if (held && d < if quick { 1.6 } else { 2.8 }) || air >= if going { 4 } else { 1 } {
                continue;
            }
            // standing still it shifts its feet one by one, with a pause
            if !going && self.stepping > 0. {
                break;
            }
            let mut to = self.home(
                i,
                if going { future } else { self.pos },
                if going { head } else { self.head },
            );
            let (lo, hi) = self.bounds;
            to = V(
                to.0.clamp(lo.0 + 0.2, hi.0 - 0.2),
                to.1.clamp(lo.1 + 0.2, hi.1 - 0.2),
                0.,
            );
            let f = &mut self.feet[i];
            *f = Foot {
                at: f.at,
                from: f.at.flat(),
                to,
                u: 0.,
                long: if going { swing } else { 0.45 },
                up: true,
            };
            air += 1;
            self.stepping = 0.12;
        }
    }

    fn pose(&mut self) {
        let e = smooth(self.whirl);
        // the body goes round in an ellipse over the feet that stand
        let sn = self.phase.sin();
        let round = self.orbit(self.phase);
        let going = (self.speed / WALK).min(1.);
        let sway = (self.t * TAU * 0.8).sin() * going;
        let side = V(-self.head.sin(), self.head.cos(), 0.);
        // at rest nothing moves at all, so no picture has to be drawn anew
        let z = 1.0 - 0.15 * self.web
            + (self.t * TAU * 1.6).sin() * 0.07 * going
            + (self.phase * 2.).sin() * 0.22 * e;
        let body = self.pos
            + round
            + side * (sway * 0.08 + (self.t * 2.6).sin() * 0.3 * self.swing)
            + V(0., 0., z);
        let head = self.head + sn * 0.35 * e;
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
            if i < 2 && self.reach > 0. {
                foot = foot + (self.prey + V(0., 0.35 * s, 0.) - foot) * smooth(self.reach);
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
            let off = V(-line.1, line.0, 0.) * (s * p.bow * give);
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
        self.limbs = limbs;
        // the abdomen lags behind in the whirl and swings wider
        let lag = self.orbit(self.phase - 0.7 * self.dir) - round;
        let tail = head + (self.phase - 0.9 * self.dir).sin() * 0.3 * e;
        let (tf, tl) = (
            V(tail.cos(), tail.sin(), 0.),
            V(-tail.sin(), tail.cos(), 0.),
        );
        let waist = at(-0.13, 0., 0.04);
        let belly = waist - tf * 0.70 + lag * 0.2 + up * 0.20;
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
    fn step(&mut self, dt: f32, _: Option<V>) {
        // the stage quickens the time of the small ones; this one is slow by nature
        let dt = dt / self.tempo;
        self.t += dt;
        let (old, was) = (self.pos, self.head);
        // the fly: it draws itself nearer, slowly, until the long front legs get there
        let wanted = std::mem::take(&mut self.named);
        if wanted && matches!(self.act, Act::Hang | Act::Fiddle | Act::Settle) {
            self.act = Act::Reach;
        }
        if !wanted && self.act == Act::Reach {
            self.go(Act::Hang, 12.);
        }
        let gap = (self.prey - self.pos).flat();
        let there = self.act == Act::Reach && gap.len() < 9.5;
        if self.act == Act::Reach {
            if gap.len() > 8.5 {
                self.pos = self.pos + gap.unit() * (0.8 * dt);
            }
            self.head += (around(gap.1.atan2(gap.0) - self.head) * 1.5).clamp(-0.8, 0.8) * dt;
        }
        self.reach = (self.reach + if there { dt / 1.4 } else { -dt / 0.5 }).clamp(0., 1.);
        self.swing = (self.swing - dt / 7.).max(0.);
        self.pointing =
            (self.pointing + if self.asked { dt / 1.2 } else { -dt / 0.4 }).clamp(0., 1.);
        let moving = matches!(self.act, Act::Walk | Act::Flee);
        let top = match self.act {
            Act::Walk => WALK,
            Act::Flee => FLEE,
            _ => 0.,
        };
        let off = around(self.bearing() - self.head);
        let want = if moving {
            let d = (self.goal - self.pos).len();
            top * (1. - off.abs() / 1.6).clamp(0.15, 1.) * (d / 1.2).clamp(0.2, 1.)
        } else {
            0.
        };
        self.speed += (want - self.speed) * ez(dt, if moving { 3.5 } else { 9. });
        let aim = match self.act {
            Act::Turn | Act::Walk | Act::Flee => Some(off),
            Act::Settle => Some(around(self.rest_head - self.head)),
            _ => None,
        };
        if let Some(a) = aim {
            let most = if self.act == Act::Flee || self.act == Act::Turn && self.trouble > 0. {
                6.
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
        let settled = matches!(
            self.act,
            Act::Hang | Act::Fiddle | Act::Settle | Act::Whirl | Act::Reach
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
                -dt / if moving { 0.3 } else { 1.1 }
            })
        .clamp(0., 1.);
        if self.whirl > 0. {
            self.phase = (self.phase + self.dir * dt * TAU * WHIRL * (0.3 + 0.7 * self.whirl))
                .rem_euclid(TAU * 100.);
        }
        if !on && self.whirl <= 0.01 {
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
        self.act == Act::Hang
            && self.whirl <= 0.
            && self.pointing <= 0.
            && self.reach <= 0.
            && self.swing <= 0.
            && self.feet.iter().all(|f| !f.up)
    }
    fn prey(&mut self, at: V) {
        (self.prey, self.named) = (at.flat(), true);
    }
    fn lunging(&self) -> bool {
        self.reach >= 0.99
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
        ] {
            *q = *q + by;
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
    /// for the checks: walk there now
    pub fn go_to(&mut self, goal: V) {
        self.goal = goal;
        self.act = Act::Walk;
        self.left = 90.;
    }
}
