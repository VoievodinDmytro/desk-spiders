// The little house spider (Tegenaria / Eratigena): a long brown body with a herringbone of pale spots, long thin banded legs,
// two spinnerets. It sits for long, crosses in a quick even run, and is afraid of the mouse.
use crate::beast::{Animal, Beast, Kind, Leg, Lump, C};
use crate::math::*;
use crate::stage::Stage;
use std::f32::consts::PI;

/// no other animal has this mouth: that is how the shared code knows it, no field in Kind for it
const JAW: f32 = 0.40;
pub fn is(k: &Kind) -> bool {
    k.jaw == JAW
}
/// the width of its letters in pixels: finer than on the others, or nothing is left of the shape
pub const CELL: i32 = 3;
/// pixels in one unit at which it is some 80 pixels across
pub const UNIT: f32 = 13.;
/// its place among the kinds
pub const KIND: i32 = 6;
/// ends of the size slider
pub const SIZES: (i32, i32) = (10, 30);

pub fn house() -> Kind {
    // a negative blue asks the limb shader for dark bands
    const BAND: C = [0.86, 0.64, -0.38];
    const SHIN: C = [0.78, 0.56, -0.32];
    const TIP: C = [0.62, 0.43, 0.24];
    const SHIELD: C = [0.74, 0.52, 0.30];
    const BELLY: C = [0.62, 0.43, 0.25];
    const SILK: C = [0.80, 0.64, 0.44];
    let leg = |x, y, angle, reach, bones| Leg {
        root: V(x, y, -0.08),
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
        speed: 2.0,
        turn: 14.0,
        lift: 0.18,
        pace: 0.10,
        up: 4,
        legs: [
            leg(0.26, 0.20, 27., 3.50, [1.44, 0.34, 1.22, 1.24, 0.43]),
            leg(0.10, 0.26, 66., 2.62, [1.07, 0.27, 0.92, 0.89, 0.32]),
            leg(-0.08, 0.26, 112., 2.40, [0.98, 0.25, 0.84, 0.80, 0.29]),
            leg(-0.22, 0.20, 151., 3.42, [1.40, 0.33, 1.19, 1.19, 0.42]),
        ],
        thick: [0.070, 0.060, 0.046, 0.036, 0.028, 0.022],
        paint: [
            (SHIELD, SHIELD),
            (BAND, BAND),
            (SHIN, SHIN),
            (BAND, BAND),
            (TIP, TIP),
        ],
        fuzz: (3, 0.05),
        body: vec![
            lump(false, V(0.08, 0., 0.08), V(0.58, 0.44, 0.25), SHIELD, 1.),
            lump(true, V(-1.22, 0., 0.14), V(0.94, 0.64, 0.44), BELLY, 14.),
            lump(false, V(-0.42, 0., 0.02), V(0.14, 0.11, 0.09), SHIELD, 1.),
            lump(true, V(-2.22, 0.15, 0.04), V(0.24, 0.075, 0.075), SILK, 1.),
            lump(true, V(-2.22, -0.15, 0.04), V(0.24, 0.075, 0.075), SILK, 1.),
        ],
        beads: vec![],
        coats: vec![],
        feeler: 0.070,
        palps: [SHIELD, SHIELD, TIP, TIP],
        gloss: false,
        stride: 1.0,
        jaw: JAW,
        probe: false,
        leap: false,
        quick: [10., 20.],
    }
}

/// speeds in its own spans a second: an ordinary crossing and a flight (a real one reaches half a metre, some nine spans)
const RUN: f32 = 3.9;
const BOLT: f32 = 8.6;
/// its width over the legs, in units
pub const WIDE: f32 = 6.07;
/// a mouse faster than this, pixels a second, is a sudden one
const SUDDEN: f32 = 600.;
/// natures, as in mind::SELVES; the others differ in nothing here
const EVIL: usize = 1;
const COWARD: usize = 3;
const CURIOUS: usize = 4;
const CLOWN: usize = 5;
const SLEEPY: usize = 6;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Sit,
    Feel,
    Turn,
    Run,
    Pause,
    Flinch,
    Rear,
    Flee,
    Peek,
    Still,
    Back,
    Circle,
    Stalk,
    Dance,
    Sleep,
}

pub struct Life {
    /// picked in the settings: seconds it still sits in the middle, and whether it is on its way from there
    came: f32,
    off: bool,
    pub act: Act,
    left: f32,
    to: (f32, f32),
    dashes: u32,
    /// how many of the next crossings are careful ones, after a fright
    careful: u32,
    was: Option<(f32, f32)>,
    speed: f32,
    nature: usize,
    /// where the fright came from, while a curious one still means to look
    peek: Option<(f32, f32)>,
    span: f32,
    /// "does one thing only": 1 stalks, 2 runs away, 3 sleeps, 4 walks about; 0 lives
    pub only: i32,
    /// where somebody is typing
    pub typing: Option<(f32, f32)>,
    /// the middle of the circle a clown runs
    ring: (f32, f32),
    /// the mouth of its funnel on the screen, when it has one
    pub home: Option<(f32, f32)>,
    /// which of its dances: 1 drumming, 2 treading round, 3 swaying
    pub dance: u8,
    /// seconds the mouse has not moved
    still: f32,
    /// caught at a dance: no threats, only away
    shamed: bool,
    pub dice: Dice,
    /// the first minutes of its life with this person, see below; None before and after
    pub show: Option<Show>,
    /// how much of the funnel is spun, 1 but for the first minutes
    pub silk: f32,
    /// seconds at the spinning, seconds since the last fright, and the funnel it knows
    settled: f32,
    /// what it does at home: 0 nothing, 1 cleans its legs, 2 pulls a thread tight, 3 goes deep into the funnel and back; its step, seconds in it, seconds till the next
    fancy: Dice,
    pub chore: u8,
    last: u8,
    leg: u8,
    busy: f32,
    rest: f32,
    /// the thread it goes to, where that is on the screen, and how hard it pulls
    pub pick: usize,
    pub rim: Option<(f32, f32)>,
    pub tug: f32,
    /** where the thread being spun ends, as the web says */
    pub tip: Option<(f32, f32)>,
    knows: Option<(f32, f32)>,
    /// the moves of an evil one and of a coward: which step, seconds in it, rest before the next, what has gathered up, where it started
    temper: u8,
    tt: f32,
    spent: f32,
    itch: f32,
    from: (f32, f32),
    /// the name of that step for the checks, empty otherwise
    pub doing: &'static str,
}
/// where the show is: which scene, how long in it, how long in all, how long nobody has frightened it
#[derive(Clone, Copy)]
pub struct Show {
    pub step: u8,
    st: f32,
    pub t: f32,
    calm: f32,
    set: Act,
    y: f32,
    rounds: u8,
}

impl Life {
    pub fn new(seed: u64) -> Life {
        let mut dice = Dice(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let left = dice.from(2., 8.);
        Life {
            came: 0.,
            off: false,
            act: Act::Sit,
            left,
            to: (0., 0.),
            dashes: 0,
            careful: 0,
            was: None,
            speed: 0.,
            nature: 0,
            peek: None,
            span: 85.,
            only: 0,
            typing: None,
            ring: (0., 0.),
            home: None,
            dance: 0,
            still: 0.,
            shamed: false,
            dice,
            show: None,
            silk: 1.,
            settled: 9.,
            fancy: Dice(seed.wrapping_mul(0xD1B54A32D192ED03) | 1),
            chore: 0,
            last: 0,
            leg: 0,
            busy: 0.,
            rest: 70.,
            pick: 0,
            rim: None,
            tug: 0.,
            tip: None,
            knows: None,
            temper: 0,
            tt: 0.,
            spent: 0.,
            itch: 0.,
            from: (0., 0.),
            doing: "",
        }
    }
    pub fn nature(&mut self, n: usize) {
        self.nature = n;
    }
    fn go(&mut self, act: Act, left: f32) {
        self.act = act;
        self.left = left;
    }
    fn sit(&mut self, a: f32, b: f32) {
        let k = if self.only == 4 {
            0.1
        } else if self.nature == SLEEPY {
            2.5
        } else if self.nature == CURIOUS {
            0.6
        } else {
            1.
        };
        let wait = self.dice.from(a, b) * k;
        self.go(Act::Sit, wait);
    }
    /// something sudden: a start, then away
    /// picked in the settings: it has just been set down in the middle of the screen
    pub fn arrive(&mut self) {
        (
            self.came,
            self.off,
            self.was,
            self.peek,
            self.temper,
            self.tt,
        ) = (2., false, None, None, 0, 0.);
        self.go(Act::Sit, 2.);
    }
    /// from the middle: true while this moves the body. A mouse near by turns the leaving into a flight
    fn leave_middle(
        &mut self,
        b: &mut dyn Animal,
        s: &Stage,
        whole: (i32, i32),
        at: (f32, f32),
        dist: f32,
        dt: f32,
    ) -> bool {
        if self.came <= 0. && !self.off {
            return false;
        }
        let span = self.span;
        // the hand that has just picked it lies in the middle too: first it lets itself be seen
        let near = self.off && dist < 2.5 * span;
        // its funnel, or the edge where the first minutes go on from
        let home = self.home.unwrap_or((span * 0.55, whole.1 as f32 - span));
        let x = if home.0 < whole.0 as f32 / 2. {
            0.7 * span
        } else {
            whole.0 as f32 - 0.7 * span
        };
        let to = if self.show.is_some() || self.home.is_none() {
            (
                x,
                (whole.1 as f32 * 0.55)
                    .min(whole.1 as f32 - 2. * span)
                    .max(3.5 * span),
            )
        } else {
            home
        };
        let there = self.off && ((to.0 - at.0).hypot(to.1 - at.1) < 0.2 * span || self.left <= 0.);
        // told to do one thing only, it does it from where it sits
        let stays = !self.off && self.only != 0 && self.came <= dt;
        if near || there || stays {
            (self.came, self.off) = (0., false);
            // the first minutes go on past the scene that would set it down at the edge
            if let Some(p) = self.show.as_mut().filter(|p| p.step < 4) {
                (p.step, p.st) = (4, 0.);
            }
            if near {
                self.scare();
            } else if there {
                self.sit(3., 8.);
            } else {
                self.go(Act::Sit, 0.);
            }
            return false;
        }
        if !self.off {
            self.came -= dt;
            if self.came <= 0. {
                self.off = true;
                self.go(Act::Run, 12.);
            }
        }
        let body = s.world_of(b);
        let h = b.face();
        b.tuck(0.);
        b.jig(0);
        if self.off {
            self.to = to;
            if let Some(w) = s.world(to.0, to.1) {
                b.drive(w, RUN, w, 0.04);
            }
        } else {
            self.act = Act::Sit;
            b.drive(body, 0., body + V(h.cos(), h.sin(), 0.), 0.04);
        }
        true
    }
    pub fn scare(&mut self) {
        if !matches!(self.act, Act::Flinch | Act::Rear | Act::Flee) {
            let wait = self.dice.from(0.08, 0.20);
            self.go(Act::Flinch, wait);
        }
    }

    /// for the checks: the sit is over
    pub fn hurry(&mut self) {
        self.left = 0.;
    }
    /// the very first time: it comes in at the edge of the screen, is shy, spins its funnel and, unseen, dances
    pub fn debut(&mut self) {
        self.show = Some(Show {
            step: 0,
            st: 0.,
            t: 0.,
            calm: 9.,
            set: Act::Sit,
            y: 0.,
            rounds: 0,
        });
        self.silk = 0.;
    }

    /// one frame of the show. It only says where to go and what to be; a fright comes first and the scene waits for it to pass
    fn play(
        &mut self,
        b: &mut dyn Animal,
        s: &mut Stage,
        whole: (i32, i32),
        at: (f32, f32),
        dist: f32,
        fast: f32,
        dt: f32,
    ) {
        let Some(mut p) = self.show else {
            b.loose(false);
            return;
        };
        let span = self.span;
        p.t += dt;
        // the funnel's corner tells which edge it comes from
        let home = self.home.unwrap_or((span * 0.55, whole.1 as f32 - span));
        let left = home.0 < whole.0 as f32 / 2.;
        let x = |k: f32| {
            if left {
                k * span
            } else {
                whole.0 as f32 - k * span
            }
        };
        // told to do one thing only: that is done, not the show
        if p.t > 175. || self.only != 0 {
            self.show = None;
            b.loose(false);
            return;
        }
        // the funnel comes first: whatever was torn is spun again before the next scene
        if p.step > 11 && self.silk < 1. && self.home.is_some() {
            self.show = Some(p);
            return;
        }
        let afraid = matches!(
            self.act,
            Act::Flinch | Act::Rear | Act::Flee | Act::Still | Act::Back
        );
        if afraid && self.act != p.set {
            // frightened while it waited for the mouse to stir: that was the stir, it hides
            if p.step == 6 {
                p.step = 8;
                p.st = 0.;
            }
            p.calm = 0.;
            self.show = Some(p);
            return;
        }
        p.calm += dt;
        // after a fright it sits a moment before it goes on
        if p.calm < 2.5 {
            self.show = Some(p);
            return;
        }
        // the funnel is made a frame after the first: the corner is not known before
        if p.step == 0 && self.home.is_none() && p.t < 0.3 {
            self.show = Some(p);
            return;
        }
        if p.step == 0 {
            p.y = (whole.1 as f32 * 0.55)
                .min(whole.1 as f32 - 2. * span)
                .max(3.5 * span);
            if let (Some(w), Some(to)) = (s.world(x(0.46), p.y), s.world(x(3.), p.y)) {
                let d = to - w;
                b.put(w, d.1.atan2(d.0));
                s.jump(b);
            }
            p.step = 1;
            p.st = 0.;
            self.show = Some(p);
            return;
        }
        p.st += dt;
        let near = |q: (f32, f32)| (q.0 - at.0).hypot(q.1 - at.1) < 0.2 * span;
        let (mut act, mut to, mut next) = (Act::Sit, at, false);
        match p.step {
            // it stands at the edge, all of it in sight: half hidden it looked like a fault
            1 => next = true,
            2 => next = p.st > 1.5,
            3 => {
                (act, to) = (Act::Stalk, (x(0.7), p.y));
                next = near(to) || p.st > 7.;
            }
            4 => next = p.st > 2.5,
            // a short run along the edge
            5 => {
                (act, to) = (Act::Run, (x(0.7), p.y - 2.6 * span));
                next = near(to) || p.st > 4.;
            }
            // the first stir of the mouse sends it away along the edge
            6 => {
                if fast > 40. && p.st > 0.7 {
                    next = true;
                } else if p.st > 14. {
                    p.step = 9;
                    next = true;
                }
            }
            7 => {
                act = Act::Flinch;
                next = p.st > 0.18;
            }
            8 => {
                (act, to) = (
                    Act::Flee,
                    (
                        x(0.6),
                        if at.1 > whole.1 as f32 / 2. {
                            1.2 * span
                        } else {
                            whole.1 as f32 - 1.2 * span
                        },
                    ),
                );
                next = near(to) || p.st > 3.;
            }
            9 => next = p.st > 3.,
            10 => {
                (act, to) = (Act::Run, home);
                next = near(to) || p.st > 9.;
            }
            // the funnel: see `spin`
            11 => next = self.silk >= 1.,
            12 => {
                (act, to) = (Act::Run, home);
                next = near(to) || p.st > 6.;
            }
            13 => next = p.st > 12.,
            // out to have a look, felt about, and home again
            14 => {
                let out = inside(
                    (
                        x(5.),
                        home.1
                            + if home.1 < whole.1 as f32 / 2. {
                                2.5
                            } else {
                                -2.5
                            } * span,
                    ),
                    whole,
                    span,
                );
                (act, to) = (Act::Run, out);
                next = near(to) || p.st > 6.;
            }
            15 => {
                act = Act::Feel;
                next = p.st > 3.;
            }
            16 => {
                (act, to) = (Act::Run, home);
                next = near(to) || p.st > 7.;
            }
            // unseen, it dances: only while the mouse is long quiet and not close
            17 => {
                if self.still > 5. && dist > 2.5 * span && self.typing.is_none() {
                    next = true;
                    self.dance = 2;
                } else if p.st > 25. && p.rounds == 0 {
                    p.rounds = 1;
                    p.step = 13;
                    next = true;
                }
            }
            18 => {
                act = Act::Dance;
                next = p.st > 8.;
            }
            19 => next = p.st > 9.,
            // once more to the edge, to look back from there
            20 => {
                (act, to) = (Act::Run, (x(0.6), p.y));
                next = near(to) || p.st > 7.;
            }
            21 => next = true,
            22 => next = p.st > 5.,
            23 => {
                (act, to) = (Act::Run, home);
                next = near(to) || p.st > 7.;
            }
            _ => {
                self.show = None;
                b.loose(false);
                return;
            }
        }
        // no web to be had (switched off): there is nothing to spin
        if p.step == 11 && self.home.is_none() {
            self.silk = 1.;
            next = true;
        }
        self.act = act;
        self.to = to;
        self.left = 9.;
        p.set = act;
        if next {
            p.step += 1;
            p.st = 0.;
        }
        self.show = Some(p);
    }
    /// the quiet things done at home, seldom, and only while nothing stirs. True while it moves the body itself
    fn chores(
        &mut self,
        b: &mut dyn Animal,
        s: &Stage,
        whole: (i32, i32),
        at: (f32, f32),
        dist: f32,
        fast: f32,
        hunting: bool,
        dt: f32,
    ) -> bool {
        let span = self.span;
        let quiet = self.act == Act::Sit
            && !hunting
            && self.show.is_none()
            && self.only == 0
            && self.silk >= 1.
            && self.typing.is_none()
            && fast < 40.
            && (dist > 2.5 * span || fast < 2.);
        if !quiet {
            self.leave_off(b);
            return false;
        }
        let home = self.home.filter(|h| {
            (h.0 - at.0).hypot(h.1 - at.1) < if self.chore > 1 { 4. } else { 0.7 } * span
        });
        if self.chore == 0 {
            self.rest -= dt;
            if self.rest > 0. {
                return false;
            }
            // away from the funnel there are only the legs to see to
            self.chore = if home.is_some() {
                1 + (self.last + (self.fancy.one() * 1.99) as u8) % 3
            } else {
                1
            };
            if home.is_some() {
                self.last = self.chore;
            }
            (self.leg, self.busy, self.pick) = (0, 0., 2 + (self.fancy.one() * 6.99) as usize);
        }
        self.busy += dt;
        self.left = self.left.max(2.);
        if self.chore == 1 {
            let going = b.preen(self.busy <= dt);
            if self.busy > 2. && !going || self.busy > 30. {
                self.leave_off(b);
            }
            return false;
        }
        let Some(h) = home else {
            self.leave_off(b);
            return false;
        };
        // the corner behind the mouth
        let corner = (
            h.0 + if h.0 < whole.0 as f32 / 2. {
                -0.55
            } else {
                0.55
            } * span,
            h.1 + if h.1 < whole.1 as f32 / 2. {
                -0.55
            } else {
                0.55
            } * span,
        );
        let deep = (h.0 + (corner.0 - h.0) * 0.7, h.1 + (corner.1 - h.1) * 0.7);
        let out = (h.0 * 2. - corner.0, h.1 * 2. - corner.1);
        let far = |q: (f32, f32)| (q.0 - at.0).hypot(q.1 - at.1);
        let (to, look, pace) = match (self.chore, self.leg) {
            // out along the thread, a few pulls at it, and home
            (2, 0) => {
                let q = inside(self.rim.unwrap_or(h), whole, span);
                if far(q) < 0.2 * span || self.busy > 6. {
                    (self.leg, self.busy) = (1, 0.);
                }
                (q, q, 0.22)
            }
            (2, 1) => {
                let beat = (self.busy * 1.4).fract();
                self.tug =
                    9. * if beat < 0.6 {
                        beat / 0.6
                    } else {
                        (1. - beat) / 0.4
                    } * (1. - self.busy / 4.5).max(0.3);
                if self.busy > 3.6 {
                    (self.leg, self.busy, self.tug) = (2, 0., 0.);
                }
                (at, self.rim.unwrap_or(out), 0.)
            }
            // down into the funnel, a long sit with the face to the way out, and up again
            (3, 0) => {
                if far(deep) < 0.08 * span || self.busy > 5. {
                    (self.leg, self.busy) = (1, 0.);
                }
                (deep, deep, 0.16)
            }
            (3, 1) => {
                if self.busy > 25. + 4. * self.pick as f32 {
                    (self.leg, self.busy) = (2, 0.);
                }
                (at, out, 0.)
            }
            _ => {
                if far(h) < 0.12 * span || self.busy > 6. {
                    self.leave_off(b);
                    return false;
                }
                (h, out, 0.18)
            }
        };
        b.loose(true);
        let body = s.world_of(b);
        let (to, look) = (
            if pace > 0. {
                s.world(to.0, to.1).unwrap_or(body)
            } else {
                body
            },
            s.world(look.0, look.1).unwrap_or(body),
        );
        b.tuck(0.);
        b.jig(0);
        b.drive(to, pace * RUN * span / s.unit / s.brisk(), look, 0.08);
        true
    }
    /// what only an evil one and only a coward do, so that they are told apart without a word. True while it has the body
    fn temper(
        &mut self,
        b: &mut dyn Animal,
        s: &mut Stage,
        whole: (i32, i32),
        at: (f32, f32),
        dist: f32,
        fast: f32,
        mouse: Option<(f32, f32)>,
        hunting: bool,
        dt: f32,
    ) -> bool {
        let span = self.span;
        self.spent -= dt;
        let free = self.only == 0
            && self.show.is_none()
            && !hunting
            && self.silk >= 1.
            && self.typing.is_none();
        let m = mouse.unwrap_or((at.0 + 9999., at.1));
        // the corner of the funnel behind its mouth, no nearer the edge than its hind legs can be put down; and the way out of it
        let (left, up) = self.home.map_or((false, false), |h| {
            (h.0 < whole.0 as f32 / 2., h.1 < whole.1 as f32 / 2.)
        });
        let back = |h: f32, low: bool, size: f32| {
            if low {
                (h - 0.5 * span).max((0.58 * span).min(h))
            } else {
                (h + 0.5 * span).min((size - 0.58 * span).max(h))
            }
        };
        let deep = self.home.map(|h| {
            (
                back(h.0, left, whole.0 as f32),
                back(h.1, up, whole.1 as f32),
            )
        });
        let door = self
            .home
            .map(|h| {
                (
                    h.0 + if left { 2. } else { -2. } * span,
                    h.1 + if up { 2. } else { -2. } * span,
                )
            })
            .unwrap_or(m);
        if self.temper == 0 {
            if !free {
                self.itch = 0.;
                return false;
            }
            let sits = matches!(self.act, Act::Sit | Act::Pause | Act::Feel);
            if self.nature == EVIL && sits {
                // something stirs near its door: it bears it a second or two
                self.itch = if dist < 4.5 * span {
                    self.itch + dt
                } else {
                    (self.itch - dt).max(0.)
                };
                if self.itch < 1.5 || self.spent > 0. || dist < 1.3 * span || fast > SUDDEN {
                    return false;
                }
                let k = ((dist - 1.2 * span) / dist).min(2.8 * span / dist);
                (self.temper, self.tt, self.itch, self.from) = (1, 0., 0., at);
                self.to = inside(
                    (at.0 + (m.0 - at.0) * k, at.1 + (m.1 - at.1) * k),
                    whole,
                    span,
                );
            } else if self.nature == COWARD
                && !matches!(self.act, Act::Flinch | Act::Rear | Act::Flee)
            {
                // a shadow over its door: anything that moves near is one
                let Some(h) = self.home else { return false };
                if !(fast > 5.
                    && dist < 3.2 * span
                    && (h.0 - at.0).hypot(h.1 - at.1) < 2.5 * span
                    && self.spent <= 0.)
                {
                    return false;
                }
                (self.temper, self.tt) = (11, 0.);
            } else {
                return false;
            }
            self.leave_off(b);
        }
        // a touch, or told to do something else: that goes first
        let ours = match self.temper {
            1 => Act::Stalk,
            2 => Act::Rear,
            3 => Act::Back,
            11 => Act::Flee,
            12 => Act::Still,
            13 => Act::Peek,
            14 => Act::Feel,
            _ => self.act,
        };
        if !free || self.tt > 0. && self.act != ours {
            self.quit(b);
            return false;
        }
        self.tt += dt;
        b.loose(true);
        b.tuck(0.);
        b.jig(0);
        let body = s.world_of(b);
        let pace = span / s.unit / s.brisk();
        let spot = |s: &Stage, q: (f32, f32)| s.world(q.0, q.1).unwrap_or(body);
        let far = |q: (f32, f32)| (q.0 - at.0).hypot(q.1 - at.1);
        let at_it = spot(s, m);
        match self.temper {
            // out it darts
            1 => {
                (self.act, self.doing) = (Act::Stalk, "Sally");
                let to = spot(s, self.to);
                b.drive(to, BOLT * pace, to, 0.08);
                if far(self.to) < 0.15 * span || self.tt > 0.7 || dist < 1.1 * span {
                    (self.temper, self.tt) = (2, 0.);
                    self.act = Act::Rear;
                }
            }
            // and stands at the edge of its reach with the front legs up, facing it
            2 => {
                (self.act, self.doing) = (Act::Rear, "Threat");
                // up, down a little, up again: it moves, or raised legs are lost from above
                b.alert(if (self.tt * 1.8).fract() < 0.7 {
                    1.
                } else {
                    0.25
                });
                b.drive(body, 0., at_it, 0.);
                if self.tt > 2.2 {
                    (self.temper, self.tt) = (3, 0.);
                    self.act = Act::Back;
                }
            }
            // home backwards, its face still to the mouse
            3 => {
                (self.act, self.doing) = (Act::Back, "Retreat");
                b.drive(spot(s, self.from), 0.45 * RUN * pace, at_it, 0.08);
                if far(self.from) < 0.2 * span || self.tt > 2.5 {
                    self.spent = self.dice.from(20., 40.);
                    self.quit(b);
                    self.sit(3., 8.);
                }
            }
            // the coward: gone at once, backside first, into the very corner
            11 => {
                (self.act, self.doing) = (Act::Flee, "Vanish");
                let Some(d) = deep else {
                    self.quit(b);
                    return false;
                };
                b.tuck(0.3);
                b.drive(spot(s, d), BOLT * pace, spot(s, door), 0.06);
                if far(d) < 0.15 * span || self.tt > 1. {
                    (self.temper, self.tt, self.from) = (12, 0., d);
                    self.act = Act::Still;
                    self.left = self.dice.from(8., 14.);
                }
            }
            12 => {
                (self.act, self.doing) = (Act::Still, "Hid");
                b.tuck(0.55);
                b.drive(body, 0., spot(s, door), 0.04);
                if fast > 20. && dist < 3. * span && self.tt < 30. {
                    self.left = self.left.max(self.tt + 6.);
                }
                if self.tt > self.left {
                    (self.temper, self.tt, self.itch) = (13, 0., 0.);
                    self.act = Act::Peek;
                }
            }
            // out again in one unhurried go: small steps with stops between them only twitch
            13 | 14 => {
                let Some(h) = self.home else {
                    self.quit(b);
                    return false;
                };
                if fast > 20. && dist < 3. * span {
                    (self.temper, self.tt) = (11, 0.);
                    self.act = Act::Flee;
                    return true;
                }
                let k = 1.;
                let to = (
                    self.from.0 + (h.0 - self.from.0) * k,
                    self.from.1 + (h.1 - self.from.1) * k,
                );
                let door = spot(s, door);
                if self.temper == 13 {
                    (self.act, self.doing) = (Act::Peek, "Creep");
                    b.drive(spot(s, to), 0.16 * RUN * pace, door, 0.12);
                    if far(to) < 0.05 * span || self.tt > 3. {
                        (self.temper, self.tt) = (14, 0.);
                        self.act = Act::Feel;
                        self.left = self.dice.from(2., 3.5);
                    }
                } else {
                    // two legs out to try the air, then down again
                    (self.act, self.doing) = (Act::Feel, "Peep");
                    b.alert(
                        0.75 * smooth((self.tt * 1.5).min(1.))
                            * smooth(((self.left - self.tt) * 1.5).clamp(0., 1.)),
                    );
                    b.drive(body, 0., door, 0.);
                    if self.tt > self.left {
                        self.itch += 1.;
                        if self.itch >= 1. {
                            self.spent = self.dice.from(40., 90.);
                            self.quit(b);
                            self.sit(10., 30.);
                        } else {
                            (self.temper, self.tt) = (13, 0.);
                            self.act = Act::Peek;
                        }
                    }
                }
            }
            _ => {
                self.quit(b);
                return false;
            }
        }
        true
    }
    fn quit(&mut self, b: &mut dyn Animal) {
        (self.temper, self.tt, self.itch, self.doing) = (0, 0., 0., "");
        b.loose(false);
    }
    fn leave_off(&mut self, b: &mut dyn Animal) {
        if self.chore == 0 {
            return;
        }
        (self.chore, self.tug) = (0, 0.);
        self.rest = self.fancy.from(80., 220.);
        b.loose(false);
    }
    /// a funnel that is not whole: round and round its mouth, and the silk grows only under its feet
    fn spin(&mut self, at: (f32, f32), whole: (i32, i32), hunting: bool, dt: f32) {
        let Some(home) = self.home else { return };
        // another corner: nothing is there yet
        if self
            .knows
            .map_or(false, |k| (k.0 - home.0).hypot(k.1 - home.1) > self.span)
        {
            self.silk = 0.;
        }
        self.knows = Some(home);
        self.settled += dt;
        if matches!(
            self.act,
            Act::Flinch | Act::Rear | Act::Flee | Act::Still | Act::Back
        ) {
            self.settled = 0.;
            return;
        }
        if self.silk >= 1.
            || self.only != 0
            || hunting
            || self.settled < 2.5
            || self.show.map_or(false, |p| p.step < 11)
        {
            return;
        }
        let span = self.span;
        self.left = 9.;
        if (home.0 - at.0).hypot(home.1 - at.1) > 2.2 * span {
            (self.act, self.to) = (Act::Run, home);
            return;
        }
        // it goes where the thread ends, and the thread is paid out only while it is there
        let to = inside(self.tip.unwrap_or(home), whole, span);
        (self.act, self.to) = (Act::Stalk, to);
        if (to.0 - at.0).hypot(to.1 - at.1) < 0.45 * span {
            self.silk = (self.silk + dt / 14.).min(1.);
        }
        if self.silk >= 1. {
            self.sit(3., 8.);
        }
    }
    /// a double click far from it while it walks about
    pub fn call(&mut self, to: (f32, f32), whole: (i32, i32)) {
        self.to = inside(to, whole, self.span);
        self.dashes = 1;
        self.go(Act::Turn, 0.5);
    }

    /// one frame: decides and leads the body; `mouse` is where the pointer is on the screen; while it hunts only the mouse comes first
    pub fn step(
        &mut self,
        b: &mut dyn Animal,
        s: &mut Stage,
        mouse: Option<(f32, f32)>,
        whole: (i32, i32),
        hunting: bool,
        dt: f32,
    ) {
        let at = s.pixel(s.world_of(b));
        let span = WIDE * s.unit;
        self.span = span;
        let (dist, fast) = match mouse {
            Some(m) => {
                let v = self
                    .was
                    .map_or(0., |w| (m.0 - w.0).hypot(m.1 - w.1) / dt.max(1e-3));
                self.speed += (v - self.speed) * ez(dt, 30.);
                ((m.0 - at.0).hypot(m.1 - at.1), self.speed)
            }
            None => (f32::MAX, 0.),
        };
        self.was = mouse;
        self.still = if fast > 5. { 0. } else { self.still + dt };
        self.left -= dt;
        if self.leave_middle(b, s, whole, at, dist, dt) {
            return;
        }
        if self.temper(b, s, whole, at, dist, fast, mouse, hunting, dt) {
            return;
        }
        // it dances only unseen: the mouse far off, or long motionless and not close, and nobody typing
        let asked = self.only >= 24;
        let unseen = self.typing.is_none()
            && (mouse.is_none()
                || dist > 8. * span
                || self.still > if asked { 2. } else { 20. } && dist > 3. * span);
        // caught at it: it stops in the middle of a step, holds, and is gone
        if self.act == Act::Dance && fast > 5. && dist < 8. * span {
            self.shamed = true;
            let wait = self.dice.from(0.1, 0.3);
            self.go(Act::Flinch, wait);
        }
        let calm = matches!(
            self.act,
            Act::Sit
                | Act::Feel
                | Act::Turn
                | Act::Run
                | Act::Pause
                | Act::Circle
                | Act::Stalk
                | Act::Dance
        );
        if fast > SUDDEN && dist < 3. * span {
            self.scare();
        } else if self.only == 2 && dist < 4. * span && calm {
            self.scare();
        } else if calm && self.only != 1 && self.only != 3 && dist < 1.5 * span && fast > 5. {
            let wait = self.dice.from(0.4, 1.0);
            self.go(Act::Still, wait);
        }
        let m = mouse.unwrap_or((at.0 + 1., at.1));
        // typing near by is not something to look at: it holds still, or gets away from the line
        if let Some(c) = self.typing.filter(|_| {
            self.only != 3 && !matches!(self.act, Act::Flinch | Act::Rear | Act::Flee | Act::Back)
        }) {
            let d = (at.0 - c.0).hypot(at.1 - c.1);
            if d < 2. * span {
                let k = 2.2 * span / d.max(1.);
                self.to = inside(
                    (at.0 + (at.0 - c.0) * k, at.1 + (at.1 - c.1) * k),
                    whole,
                    span,
                );
                self.go(Act::Back, 2.);
            } else if d < 3.5 * span {
                self.go(Act::Still, 1.);
            }
        }
        if self.left <= 0. {
            match self.act {
                Act::Flinch if self.nature == EVIL && !self.shamed => {
                    let wait = self.dice.from(0.5, 1.0);
                    self.go(Act::Rear, wait);
                }
                // already in its funnel: it only draws still, unless the mouse is upon it
                Act::Flinch
                    if self.silk > 0.5
                        && self
                            .home
                            .map_or(false, |h| (h.0 - at.0).hypot(h.1 - at.1) < 0.5 * span)
                        && dist > 1.2 * span =>
                {
                    self.shamed = false;
                    self.go(Act::Still, 2.);
                }
                Act::Flinch | Act::Rear => {
                    self.shamed = false;
                    self.to = self.escape(at, m, whole, span);
                    // its funnel is the place to hide, if the way there does not lead past the mouse
                    if let Some(h) = self.home.filter(|h| {
                        self.silk > 0.5
                            && (h.0 - at.0).hypot(h.1 - at.1) > 0.5 * span
                            && clear_way(at, *h, m)
                    }) {
                        self.to = h;
                    }
                    self.peek = if self.nature == CURIOUS {
                        Some(m)
                    } else {
                        None
                    };
                    self.go(Act::Flee, 3.);
                }
                Act::Still if dist < 1.5 * span => {
                    let u = ((at.0 - m.0) / dist.max(1.), (at.1 - m.1) / dist.max(1.));
                    let far = self.dice.from(0.6, 1.1) * span;
                    self.to = inside((at.0 + u.0 * far, at.1 + u.1 * far), whole, span);
                    self.go(Act::Back, 2.);
                }
                _ => {}
            }
        }
        let afraid = matches!(
            self.act,
            Act::Flinch | Act::Rear | Act::Flee | Act::Still | Act::Back
        );
        if hunting && !afraid {
            self.go(Act::Sit, 2.);
            b.tuck(0.);
            return;
        }
        let left_to_go = (self.to.0 - at.0).hypot(self.to.1 - at.1);
        match self.act {
            // asleep: nothing but a sudden mouse gets it up
            Act::Sit if self.left <= 0. && self.only == 3 => self.go(Act::Sleep, 30.),
            Act::Sleep if self.left <= 0. => {
                if self.only == 3 {
                    self.go(Act::Sleep, 30.)
                } else {
                    self.sit(3., 10.)
                }
            }
            // told to dance one dance: it waits for its chance, two seconds and more between
            Act::Sit | Act::Pause | Act::Feel | Act::Turn | Act::Run | Act::Circle
                if asked && self.left <= 0. =>
            {
                if unseen {
                    self.dance = (self.only - 23) as u8;
                    let long = self.dice.from(2.5, 9.);
                    self.go(Act::Dance, long);
                } else {
                    self.go(Act::Sit, 1.);
                }
            }
            Act::Dance if self.left <= 0. => {
                if asked {
                    self.go(Act::Sit, 2.)
                } else {
                    self.sit(3., 12.)
                }
            }
            // stalking: short creeps towards the mouse, never right up to it
            Act::Sit | Act::Pause | Act::Feel | Act::Turn | Act::Run | Act::Circle
                if self.only == 1 && self.left <= 0. =>
            {
                let far = (dist - 2.2 * span).min(1.2 * span);
                if mouse.is_some() && far > 0.2 * span {
                    self.to = inside(
                        (
                            at.0 + (m.0 - at.0) / dist * far,
                            at.1 + (m.1 - at.1) / dist * far,
                        ),
                        whole,
                        span,
                    );
                    self.go(Act::Stalk, 1.5);
                } else {
                    self.go(Act::Sit, 1.);
                }
            }
            Act::Stalk if self.left <= 0. || left_to_go < 6. => {
                let wait = self.dice.from(0.4, 1.2);
                self.go(Act::Pause, wait);
            }
            Act::Circle if self.left <= 0. => self.sit(4., 15.),
            Act::Sit if self.left <= 0. => {
                if let Some(from) = self.peek.take() {
                    let d = (from.0 - at.0).hypot(from.1 - at.1).max(1.);
                    let far = (0.9 * span).min(0.4 * d);
                    self.to = inside(
                        (
                            at.0 + (from.0 - at.0) / d * far,
                            at.1 + (from.1 - at.1) / d * far,
                        ),
                        whole,
                        span,
                    );
                    self.go(Act::Peek, 1.6);
                } else if self.only == 0
                    && unseen
                    && self.dice.one()
                        < match self.nature {
                            CLOWN => 0.5,
                            COWARD => 0.02,
                            SLEEPY => 0.08,
                            _ => 0.2,
                        }
                {
                    self.dance = 1 + (self.dice.one() * 3.).min(2.) as u8;
                    let long = self.dice.from(2.5, 9.);
                    self.go(Act::Dance, long);
                } else if self.only == 0 && self.nature == SLEEPY && self.dice.one() < 0.5 {
                    let long = self.dice.from(30., 80.);
                    self.go(Act::Sleep, long);
                } else if let Some(h) = self.home.filter(|h| {
                    (h.0 - at.0).hypot(h.1 - at.1) > 0.5 * span && self.dice.one() < 0.6
                }) {
                    // back to the mouth of the funnel
                    self.to = h;
                    self.dashes = 1;
                    self.go(Act::Turn, 0.5);
                } else if self.home.is_some() && self.dice.one() < 0.6 {
                    self.sit(5., 40.);
                } else if self.nature == CLOWN && dist > 5. * span && self.dice.one() < 0.5 {
                    // nobody looks: a turn or two round nothing
                    let side = if at.0 < whole.0 as f32 / 2. {
                        0.7
                    } else {
                        -0.7
                    };
                    self.ring = (at.0 + side * span, at.1);
                    self.go(Act::Circle, 2.8);
                } else if self.dice.one() < 0.2 {
                    let wait = self.dice.from(1.0, 2.5);
                    self.go(Act::Feel, wait);
                } else {
                    self.dashes = if self.careful > 0 {
                        1
                    } else {
                        1 + (self.dice.one() * 3.) as u32
                    };
                    self.plan(at, whole);
                }
            }
            Act::Feel if self.left <= 0. => {
                // having felt about, it goes on or thinks better of it
                if self.dice.one() < 0.5 {
                    self.dashes = 1;
                    self.plan(at, whole);
                } else {
                    self.sit(3., 15.);
                }
            }
            Act::Turn if self.left <= 0. || off(b, s, self.to) < 0.25 => self.go(Act::Run, 3.),
            // it thinks better of it on the way
            Act::Run if left_to_go > span && self.careful == 0 && self.dice.one() < 0.2 * dt => {
                let wait = self.dice.from(0.3, 1.0);
                self.dashes = self.dashes.max(2);
                self.go(Act::Pause, wait);
            }
            Act::Run if left_to_go < 8. || self.left <= 0. => {
                self.dashes = self.dashes.saturating_sub(1);
                if self.dashes > 0 {
                    let wait = self.dice.from(0.2, 1.4);
                    self.go(Act::Pause, wait);
                } else {
                    self.careful = self.careful.saturating_sub(1);
                    self.sit(5., 40.);
                }
            }
            Act::Pause if self.left <= 0. => self.plan(at, whole),
            Act::Flee if left_to_go < 8. || self.left <= 0. => {
                self.careful = 2;
                if self.nature == COWARD
                    && self.only == 0
                    && self.show.is_none()
                    && self.silk >= 1.
                    && self
                        .home
                        .map_or(false, |h| (h.0 - at.0).hypot(h.1 - at.1) < 1.2 * span)
                {
                    (self.temper, self.tt) = (11, 0.);
                }
                match self.nature {
                    CURIOUS => self.sit(2., 5.),
                    COWARD => self.sit(40., 80.),
                    EVIL => self.sit(10., 25.),
                    _ => self.sit(15., 40.),
                }
            }
            Act::Peek if self.left <= 0. || left_to_go < 6. => self.sit(2., 6.),
            Act::Still | Act::Back
                if self.left <= 0. || self.act == Act::Back && left_to_go < 6. =>
            {
                self.sit(2., 8.)
            }
            _ => {}
        }
        if !hunting {
            self.play(b, s, whole, at, dist, fast, dt);
        }
        self.spin(at, whole, hunting, dt);
        if self.chores(b, s, whole, at, dist, fast, hunting, dt) {
            return;
        }
        // the stage quickens the time of the small ones, so the speed asked of the body is that much less
        let pace = span / s.unit / s.brisk();
        let body = s.world_of(b);
        let f = b.face();
        let ahead = body + V(f.cos(), f.sin(), 0.) * 3.;
        let to = s.world(self.to.0, self.to.1).unwrap_or(body);
        b.tuck(match self.act {
            Act::Flee => 0.20,
            Act::Flinch => 0.10,
            _ => 0.,
        });
        b.jig(match (self.act, self.dance) {
            (Act::Dance, 1) => 1,
            (Act::Dance, 3) => 2,
            (Act::Dance, 2) => 3,
            (Act::Sleep, _) => 4,
            _ => 0,
        });
        match self.act {
            Act::Sit | Act::Pause | Act::Still => b.drive(body, 0., ahead, 0.04),
            Act::Sleep => b.drive(body, 0., ahead, 0.20),
            Act::Dance => b.drive(body, 0., ahead, 0.10),
            Act::Feel => {
                b.alert(0.45 * (self.left * 7.).sin().abs());
                b.drive(body, 0., ahead, 0.02)
            }
            Act::Turn => b.drive(body, 0., to, 0.04),
            Act::Circle => {
                let (dx, dy) = (at.0 - self.ring.0, at.1 - self.ring.1);
                let a = dy.atan2(dx) + 0.6;
                let next = s
                    .world(
                        self.ring.0 + a.cos() * 0.7 * span,
                        self.ring.1 + a.sin() * 0.7 * span,
                    )
                    .unwrap_or(body);
                b.drive(next, 0.8 * RUN * pace, next, 0.04)
            }
            Act::Stalk => b.drive(to, 0.3 * RUN * pace, to, 0.16),
            Act::Run => b.drive(
                to,
                if self.careful > 0 { 0.4 } else { 1. } * RUN * pace,
                to,
                0.04,
            ),
            Act::Flinch => b.drive(body, 0., ahead, 0.16),
            Act::Rear => {
                b.alert(1.);
                let at_it = s.world(m.0, m.1).unwrap_or(ahead);
                b.drive(body, 0., at_it, 0.)
            }
            // off at once, the first push sideways or backwards if need be; it comes round on the run
            Act::Flee => b.drive(to, BOLT * pace, to, 0.14),
            Act::Peek => b.drive(to, 0.4 * RUN * pace, to, 0.08),
            // backing away it keeps its face where it was
            Act::Back => b.drive(to, (0.3 * RUN * pace).max(2.1), ahead, 0.08),
        };
    }

    /// the next crossing: mostly to the nearest edge of the screen and along it, now and then into a corner
    fn plan(&mut self, at: (f32, f32), whole: (i32, i32)) {
        let (w, h) = (whole.0 as f32, whole.1 as f32);
        let span = self.span;
        let long = self
            .dice
            .from(0.5, if self.careful > 0 { 0.9 } else { 2.0 })
            * RUN
            * span
            * if self.careful > 0 { 0.4 } else { 1. };
        let corner = self.dice.one() < 0.15;
        let mut to = at;
        for _ in 0..12 {
            let side = if self.dice.one() < 0.5 { 1. } else { -1. };
            to = if corner {
                (
                    if at.0 < w / 2. { 0. } else { w },
                    if at.1 < h / 2. { 0. } else { h },
                )
            } else if self.dice.one() < 0.65 {
                let gaps = [at.0, w - at.0, at.1, h - at.1];
                let n = (0..4).min_by(|a, b| gaps[*a].total_cmp(&gaps[*b])).unwrap();
                let lane = self.dice.from(0.45, 0.9) * span;
                if gaps[n] > 1.6 * span {
                    let aslant = side * self.dice.from(0., 0.7) * gaps[n];
                    [
                        (lane, at.1 + aslant),
                        (w - lane, at.1 + aslant),
                        (at.0 + aslant, lane),
                        (at.0 + aslant, h - lane),
                    ][n]
                } else {
                    [
                        (lane, at.1 + side * long),
                        (w - lane, at.1 + side * long),
                        (at.0 + side * long, lane),
                        (at.0 + side * long, h - lane),
                    ][n]
                }
            } else {
                let a = self.dice.from(-PI, PI);
                (at.0 + a.cos() * long, at.1 + a.sin() * long)
            };
            let far = (to.0 - at.0).hypot(to.1 - at.1);
            if far > long {
                to = (
                    at.0 + (to.0 - at.0) * long / far,
                    at.1 + (to.1 - at.1) * long / far,
                );
            }
            to = inside(to, whole, span);
            if (to.0 - at.0).hypot(to.1 - at.1) > span {
                break;
            }
        }
        self.to = to;
        self.go(Act::Turn, 0.5);
    }

    /// away from the mouse, within 25 degrees of straight away, 3 to 6 spans and never less; at an edge or in a corner it looks for another way out
    fn escape(
        &mut self,
        at: (f32, f32),
        mouse: (f32, f32),
        whole: (i32, i32),
        span: f32,
    ) -> (f32, f32) {
        let away = (at.1 - mouse.1).atan2(at.0 - mouse.0);
        let lean = self.dice.from(-25., 25.).to_radians();
        let far = self.dice.from(3.4, 6.) * span;
        let side = if self.dice.one() < 0.5 { 1. } else { -1. };
        let gone = |p: (f32, f32)| (p.0 - mouse.0).hypot(p.1 - mouse.1);
        let long = |p: (f32, f32)| (p.0 - at.0).hypot(p.1 - at.1) >= 3.05 * span;
        let clear = |p: (f32, f32)| gone(p) > gone(at) + 1.5 * span;
        let found = [0f32, 45., -45., 80., -80., 110., -110., 150., -150.]
            .into_iter()
            .find_map(|turn| {
                let a = away + lean + side * turn.to_radians();
                let to = (at.0 + a.cos() * far, at.1 + a.sin() * far);
                (inside(to, whole, span) == to && clear(to)).then_some(to)
            });
        // none of these: the point of the rings round it, pressed to the edges, that is farthest from the mouse
        let to = found.unwrap_or_else(|| {
            (0..72)
                .map(|i| {
                    let a = (i % 24) as f32 * PI / 12.;
                    let r = [3.2, 4.5, 6.][i / 24] * span;
                    inside((at.0 + a.cos() * r, at.1 + a.sin() * r), whole, span)
                })
                .filter(|p| long(*p))
                .max_by(|a, b| gone(*a).total_cmp(&gone(*b)))
                .unwrap_or((whole.0 as f32 / 2., whole.1 as f32 / 2.))
        });
        if self.nature != COWARD {
            return to;
        }
        // the coward goes to the very edge
        let (w, h) = (whole.0 as f32, whole.1 as f32);
        let lane = 0.45 * span;
        [
            (lane, to.1),
            (w - lane, to.1),
            (to.0, lane),
            (to.0, h - lane),
        ]
        .into_iter()
        .filter(|p| long(*p) && clear(*p))
        .min_by(|a, b| {
            (a.0 - to.0)
                .hypot(a.1 - to.1)
                .total_cmp(&(b.0 - to.0).hypot(b.1 - to.1))
        })
        .unwrap_or(to)
    }
}

/// does the way there lead away from the mouse, within some 75 degrees
fn clear_way(from: (f32, f32), to: (f32, f32), mouse: (f32, f32)) -> bool {
    let (d, a) = (
        (to.0 - from.0, to.1 - from.1),
        (from.0 - mouse.0, from.1 - mouse.1),
    );
    d.0 * a.0 + d.1 * a.1 > 0.25 * d.0.hypot(d.1) * a.0.hypot(a.1)
}

/// half a span from the edges of the screen: nearer the shared code does not let a foot be
fn inside(p: (f32, f32), whole: (i32, i32), span: f32) -> (f32, f32) {
    let m = 0.45 * span;
    (
        p.0.clamp(m, whole.0 as f32 - m),
        p.1.clamp(m, whole.1 as f32 - m),
    )
}

/// how far the face is turned from that place
fn off(b: &dyn Animal, s: &Stage, to: (f32, f32)) -> f32 {
    let (Some(to), from) = (s.world(to.0, to.1), s.world_of(b)) else {
        return 0.;
    };
    let d = to - from;
    around(d.1.atan2(d.0) - b.face()).abs()
}

/// a new one on a stage of its own, as the program would show it
pub fn born(
    g: &crate::gl::Gl,
    seed: u64,
    whole: (i32, i32),
    unit: f32,
    light: f32,
    heading: f32,
) -> (Beast, Stage) {
    let mut b = Beast::new(house(), V(0., 0., 0.), heading, seed);
    b.jerky(true);
    let mut s = Stage::new(g.clone(), &b, 2);
    let cell = std::env::var("CW")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(CELL);
    s.size(whole.0, whole.1, cell, unit);
    s.behind(light);
    s.noisy = false; // a trail of letters would hide so small a one
    (b, s)
}

#[test]
fn flees_from_a_corner_without_leaving_the_screen() {
    let whole = (1920, 1080);
    const SPAN: f32 = 85.;
    for seed in 0..400 {
        let mut life = Life::new(seed);
        life.nature((seed % 7) as usize);
        for (at, mouse) in [
            ((50., 50.), (120., 120.)),
            ((1870., 1030.), (1800., 960.)),
            ((960., 40.), (960., 140.)),
            ((900., 500.), (800., 500.)),
        ] {
            let to = life.escape(at, mouse, whole, SPAN);
            assert_eq!(inside(to, whole, SPAN), to);
            let (was, now) = (
                (at.0 - mouse.0).hypot(at.1 - mouse.1),
                (to.0 - mouse.0).hypot(to.1 - mouse.1),
            );
            assert!(now > was + SPAN, "seed {seed}: from {at:?} to {to:?}");
            assert!(
                (to.0 - at.0).hypot(to.1 - at.1) >= 3. * SPAN,
                "seed {seed}: a short flight from {at:?} to {to:?}"
            );
        }
    }
}
