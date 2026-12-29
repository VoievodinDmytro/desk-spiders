// A fly: food for the spider. It flies as real ones do, in straight lines with sudden turns, sits down, walks a little and rubs its legs.
use crate::{beast::Animal, math::*, stage::Stage};
use std::f32::consts::{PI, TAU};
type P = (f32, f32);
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Does {
    Air,
    Sit,
    Walk,
    Rub,
    /** in the cobweb */
    Stuck,
    Held,
    /** let fall in a fright: lies where it fell */
    Dead,
    Gone,
}
pub struct Fly {
    pub p: P,
    pub does: Does,
    /** let out by the hand: the spider remembers who feeds it */
    pub gift: bool,
    pub eaten: f32,
    /** how far from the spider it sits down, in units */
    keep: f32,
    /** the distance of this leap of a jumper */
    reach: f32,
    h: f32,
    aim: f32,
    z: f32,
    t: f32,
    left: f32,
    turn: f32,
    sits: f32,
    age: f32,
    dice: Dice,
    sent: Option<P>,
    leap: f32,
    wary: bool,
    rest: f32,
    take: f32,
    lost: f32,
    /** the widow winds it in silk */
    pub silk: bool,
    /** how much of it is wound before it is eaten */
    pub wrap: f32,
    /** drawn this much larger: beside the long thin legs it would be a speck */
    large: f32,
    /** the spider sits in a corner: the fly may come down nearer the edges than otherwise */
    edge: bool,
    pub misses: i32,
    hunted: bool,
    pause: f32,
    run: f32,
    /** the spider is at it now; how long it has lain without the spider, how far it has faded, the fright has been weighed */
    fed: bool,
    lone: f32,
    fade: f32,
    weighed: bool,
    /** it has come to the fangs and is in them: from now on it goes where they go */
    gripped: bool,
    gaze: Gaze,
    /** what it did a frame ago, the moment the spider stands for it, the dash after a miss, the walk with the catch */
    was: Does,
    flick: f32,
    after: f32,
    proud: f32,
}
/// the window of the fly in points; the letters are 4 x 8
pub const SIZE: usize = 112;
const FONT: &[u8] = include_bytes!("../data/font4.bin");
/// one point of a sign: they lie in the file side by side in one long strip
fn sign(g: usize, i: usize) -> u8 {
    FONT[i / 4 * 380 + g * 4 + i % 4]
}
fn far(a: P, b: P) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}
/// how a hunter looks at something: it lets a moment pass, turns there in one snap, stands like a stone and snaps again when the thing has moved off far enough
#[derive(Default)]
pub struct Gaze {
    pub lazy: bool,
    /** watching one on the wing */
    calm: bool,
    at: f32,
    set: bool,
    wait: f32,
    hold: f32,
}
impl Gaze {
    /// `to` is the way to the thing; `delay` is the time it takes to notice. Gives the point to face, and whether the turn is still going on
    pub fn step(&mut self, b: &mut dyn Animal, body: V, to: V, delay: f32, dt: f32) -> (V, bool) {
        let real = b.jerks();
        let a = to.1.atan2(to.0);
        if !self.set {
            *self = Gaze {
                calm: self.calm,
                lazy: self.lazy,
                at: b.face(),
                set: true,
                wait: delay,
                hold: 0.,
            };
        }
        let noticing = self.wait > 0.;
        self.wait -= dt;
        self.hold -= dt;
        if self.wait <= 0.
            && (noticing
                || self.hold <= 0.
                    && around(a - self.at).abs()
                        > if self.lazy {
                            0.7
                        } else if !real {
                            0.17
                        } else if self.calm {
                            0.40
                        } else {
                            0.24
                        })
        {
            self.at = a;
            self.hold = if self.lazy {
                3. /* long legs: one turn, not a shuffle after every move of the thing */
            } else if !real {
                0.07
            } else if self.calm {
                0.45 /* a look, and it stands: not a patter after every wriggle of a fly */
            } else {
                0.11
            };
        }
        let left = around(self.at - b.face()).abs();
        b.swift(if real { 11. } else { 9. });
        (
            body + V(self.at.cos(), self.at.sin(), 0.) * 3.,
            self.wait > 0. || left > 0.35,
        )
    }
    pub fn drop(&mut self) {
        self.set = false;
    }
}
impl Fly {
    pub fn new(seed: u64, whole: (i32, i32), gift: bool) -> Fly {
        let mut dice = Dice(seed | 1);
        let take = dice.from(0.7, 2.6);
        let dice_lost = dice.one();
        let left = dice.one() < 0.5;
        let y = dice.from(0.15, 0.6) * whole.1 as f32;
        let h = if left { 0.2 } else { PI - 0.2 };
        Fly {
            keep: 6.5,
            reach: 0.,
            p: (if left { -30. } else { whole.0 as f32 + 30. }, y),
            does: Does::Air,
            gift,
            eaten: 0.,
            h,
            aim: h,
            z: 60.,
            t: 0.,
            left: dice.from(3., 6.),
            turn: 0.5,
            sits: 0.,
            age: 0.,
            dice,
            sent: None,
            leap: 0.,
            wary: false,
            rest: 0.,
            take,
            lost: dice_lost,
            silk: false,
            wrap: 0.,
            large: 1.,
            edge: false,
            misses: 0,
            hunted: false,
            pause: 0.,
            run: 0.,
            fed: false,
            lone: 0.,
            fade: 0.,
            weighed: false,
            gripped: false,
            gaze: Gaze::default(),
            was: Does::Air,
            flick: 0.,
            after: 0.,
            proud: 0.,
        }
    }
    /// it blunders towards the spider: for the first minutes, where the fly must not be missed
    pub fn drawn_in(&mut self) {
        (self.edge, self.lost, self.keep) = (true, 0., 7.5);
    }
    pub fn striking(&self) -> bool {
        self.leap > 0.
    }
    pub fn lived(&self) -> f32 {
        self.age
    }
    pub fn moves(&self) -> bool {
        self.wrap > 0. && self.wrap < 1.
            || !(matches!(self.does, Does::Sit | Does::Gone)
                || self.does == Does::Dead && self.fade == 0.)
    }
    fn up(&mut self, from: P) {
        self.does = Does::Air;
        self.reach = 0.;
        self.aim = (self.p.1 - from.1).atan2(self.p.0 - from.0) + self.dice.from(-0.7, 0.7);
        self.h = self.aim;
        self.left = self.dice.from(1.2, 3.0);
        self.turn = self.dice.from(0.15, 0.4);
        self.leap = 0.;
        self.sent = None;
    }
    fn skirt(&mut self, near: P, ring: f32) {
        let c = (self.p.0 - near.0, self.p.1 - self.z * 0.5 - near.1);
        let r = c.0.hypot(c.1);
        if r < ring {
            let out = c.1.atan2(c.0);
            let d = around(self.aim - out);
            let most = PI * 0.5 * (r / ring).min(1.);
            if d.abs() > most {
                self.aim = out + most * d.signum();
            }
        }
    }
    /// one moment of its own life; `near` is where the spider is, so that it lands within its sight
    pub fn step(
        &mut self,
        whole: (i32, i32),
        near: P,
        unit: f32,
        mouse: P,
        trap: Option<(P, f32)>,
        dt: f32,
    ) {
        self.gripped &= self.does == Does::Held;
        let trap = trap
            .filter(|c| self.lost < c.1 && self.age < 100.)
            .map(|c| c.0); /* a place where it gets stuck and how likely that is */
        self.t += dt;
        self.age += dt; /* nobody hunts it and somebody is about to tread on it */
        if !std::mem::take(&mut self.hunted)
            && matches!(self.does, Does::Sit | Does::Walk | Does::Rub)
            && far(near, self.p) < unit * 1.9
        {
            self.up(near);
        }
        let (w, h) = (whole.0 as f32, whole.1 as f32);
        let leaving = self.age > 100.;
        match self.does {
            Does::Air if trap.is_some() && self.left <= 0. => {
                let c = trap.unwrap();
                self.turn -= dt;
                if self.turn <= 0. {
                    self.turn = self.dice.from(0.1, 0.25);
                    self.aim = (c.1 - self.p.1).atan2(c.0 - self.p.0) + self.dice.from(-0.3, 0.3);
                }
                let d = far(self.p, c);
                if d < 90. {
                    self.aim = (c.1 - self.p.1).atan2(c.0 - self.p.0);
                }
                self.skirt(near, (unit * 4.2).min(far(c, near) - unit));
                let q = around(self.aim - self.h);
                self.h += q.clamp(-24. * dt, 24. * dt);
                let v = 520. * (unit / 62.).max(0.6);
                let go = (v * dt).min(d);
                self.p = (self.p.0 + self.h.cos() * go, self.p.1 + self.h.sin() * go);
                self.z += (if d < 200. { 0. } else { 55. } - self.z) * ez(dt, 9.);
                if d < 26. {
                    self.does = Does::Stuck;
                    self.z = 0.;
                    self.p = c;
                    self.sits = 45.;
                }
            }
            Does::Stuck => {
                self.sits -= dt;
                self.h += (self.t * 39.).sin() * 5. * dt * (0.4 + (self.t * 1.7).sin().max(0.));
                if self.sits <= 0. {
                    self.lost = 9.;
                    self.up((self.p.0, self.p.1 - 9.));
                }
            }
            Does::Air => {
                self.left -= dt;
                self.turn -= dt;
                let landing = self.left <= 0. && !leaving;
                if self.turn <= 0. {
                    self.turn = self.dice.from(0.12, 0.45);
                    let c = if leaving {
                        (if self.p.0 < w / 2. { -900. } else { w + 900. }, self.p.1)
                    } else if self.left < 0.9
                        || self.edge && self.lost < 0.6
                        || self.p.0 < 60.
                        || self.p.1 < 60.
                        || self.p.0 > w - 60.
                        || self.p.1 > h - 90.
                    {
                        let a = self.dice.from(0., TAU);
                        let r = self.dice.from(self.keep + 1.5, self.keep + 6.5) * unit;
                        (
                            (near.0 + a.cos() * r).clamp(
                                w * if self.edge { 0.03 } else { 0.12 },
                                w * if self.edge { 0.97 } else { 0.88 },
                            ),
                            (near.1 + a.sin() * r * 0.7)
                                .clamp(h * if self.edge { 0.04 } else { 0.15 }, h * 0.82),
                        )
                    } else {
                        (self.dice.from(0.1, 0.9) * w, self.dice.from(0.1, 0.8) * h)
                    };
                    self.aim = (c.1 - self.p.1).atan2(c.0 - self.p.0) + self.dice.from(-0.35, 0.35);
                }
                // never over the spider: it is drawn above it and would seem to sit on its back, so it goes round
                self.skirt(near, unit * 4.2);
                let d = around(self.aim - self.h);
                self.h += d.clamp(-24. * dt, 24. * dt);
                let v = if landing { 150. } else { 620. } * (unit / 62.).max(0.6);
                self.p = (
                    self.p.0 + self.h.cos() * v * dt,
                    self.p.1 + self.h.sin() * v * dt,
                );
                let to = if landing {
                    0.
                } else {
                    55. + 14. * (self.t * 3.1).sin()
                };
                self.z += (to - self.z) * ez(dt, if landing { 9. } else { 5. });
                let inside = self.p.0 > w * if self.edge { 0.02 } else { 0.06 }
                    && self.p.0 < w * if self.edge { 0.98 } else { 0.94 }
                    && self.p.1 > h * if self.edge { 0.03 } else { 0.08 }
                    && self.p.1 < h * 0.88;
                if landing && self.z < 3. && inside && far(self.p, near) > unit * self.keep {
                    self.z = 0.;
                    self.does = Does::Sit;
                    self.sits = self.dice.from(8., 18.);
                    self.left = self.dice.from(0.4, 1.4);
                } else if landing && (!inside || self.z < 3.) {
                    self.left = 0.5;
                    self.turn = 0.;
                }
                if leaving && (self.p.0 < -60. || self.p.0 > w + 60.) {
                    self.does = Does::Gone;
                }
            }
            Does::Sit | Does::Walk | Does::Rub => {
                self.sits -= dt;
                self.left -= dt;
                if self.does == Does::Walk {
                    let v = 95. * unit / 62.;
                    self.h += around(self.aim - self.h) * ez(dt, 14.);
                    self.p = (
                        (self.p.0 + self.h.cos() * v * dt).clamp(w * 0.04, w * 0.96),
                        (self.p.1 + self.h.sin() * v * dt).clamp(h * 0.06, h * 0.92),
                    );
                }
                if self.left <= 0. {
                    let x = self.dice.one();
                    if self.does != Does::Sit {
                        self.does = Does::Sit;
                        self.left = self.dice.from(0.4, 2.4);
                    } else if x < 0.45 {
                        self.does = Does::Rub;
                        self.left = self.dice.from(0.9, 2.2);
                    } else {
                        self.does = Does::Walk;
                        self.aim = self.h + self.dice.from(-1.6, 1.6);
                        self.left = self.dice.from(0.2, 0.7);
                    }
                }
                if self.wrap == 0. && (self.sits <= 0. || far(mouse, self.p) < 42.) {
                    let from = if far(mouse, self.p) < 42. {
                        mouse
                    } else {
                        near
                    };
                    self.up(from);
                }
            }
            /* eaten only while the spider is at it; one left alone for long fades out, and that is no meal */
            Does::Held => {
                if std::mem::take(&mut self.fed) {
                    self.eaten += dt / 7.;
                    self.lone = 0.;
                    if self.eaten >= 1. {
                        self.does = Does::Gone;
                    }
                } else {
                    self.lone += dt;
                    if self.silk && self.lone > 180. {
                        self.fade += dt / 3.;
                        if self.fade >= 1. {
                            self.does = Does::Gone;
                        }
                    }
                }
            }
            Does::Dead => {
                self.lone += dt;
                if self.lone > 45. {
                    self.fade += dt / 3.;
                    if self.fade >= 1. {
                        self.does = Does::Gone;
                    }
                }
            }
            Does::Gone => {}
        }
    }
    /// it has the fly but its mind is elsewhere: called, frightened or doing something else. The fly goes along in the jaws; silk stays where it was hung.
    /// `strong`: a fright in which the fly may be let fall
    pub fn carry(&mut self, b: &mut dyn Animal, s: &Stage, strong: bool, still: bool, dt: f32) {
        if self.does != Does::Held {
            return;
        }
        if !strong {
            self.weighed = false;
        }
        if self.silk {
            return;
        }
        if strong && !std::mem::replace(&mut self.weighed, true) && self.dice.one() < 0.7 {
            self.does = Does::Dead;
            self.lone = 0.;
            self.z = 0.;
            return;
        }
        self.hold(b, s, 10., dt);
        if still && !strong {
            self.fed = true;
        }
        let _ = dt;
    }
    /// the cellar spider waits, goes up to a fly that shakes its web, winds it from far off with its hind legs, bites, and carries
    /// it home to eat at length: what it does is its own affair (see Pholcus::feed), here the fly only goes along
    fn reel(&mut self, b: &mut dyn Animal, s: &Stage, dt: f32) -> bool {
        // the bundle grows with the spider, or at the larger sizes its legs would be working at a speck
        (self.keep, self.edge, self.large) = (7.5, true, 1.6 * (s.unit / 10.).clamp(1., 2.));
        let Some(q) = s.world(self.p.0, self.p.1) else {
            return false;
        };
        if !matches!(
            self.does,
            Does::Sit | Does::Walk | Does::Rub | Does::Held | Does::Dead
        ) {
            b.dine(None);
            return false;
        }
        let Some((wrap, spin, grip, eat)) = b.dine(Some(q)) else {
            return false;
        };
        (self.hunted, self.sits) = (true, 99.);
        if self.does == Does::Walk || self.does == Does::Rub {
            self.does = Does::Sit;
            self.left = 0.6;
        }
        self.wrap = self.wrap.max(wrap);
        self.silk |= self.wrap > 0.;
        self.h += spin * dt;
        if grip {
            self.does = Does::Held;
            self.lone = 0.;
            self.hold(b, s, 8., dt);
        }
        if eat {
            self.eaten += dt / 30.;
            self.lone = 0.;
            if self.eaten >= 1. {
                self.does = Does::Gone;
            }
        }
        true
    }
    /// towards a fly that waits: led straight there, or sent as with a call where it cannot be led
    fn back(&mut self, b: &mut dyn Animal, s: &Stage, stand: V, q: V) -> (bool, Option<P>) {
        if b.drive(stand, 3., q, 0.) {
            return (true, None);
        }
        if self.sent.map_or(true, |c| far(c, self.p) > 45.) || b.calm() {
            self.sent = Some(self.p);
            let at = s.world_of(b);
            return (
                true,
                Some(s.pixel(if (stand - V(at.0, at.1, 0.)).len() > 1.3 {
                    stand
                } else {
                    q
                })),
            );
        }
        (true, None)
    }
    /// the fly in the fangs: it is drawn in from where it was caught, and once there it is one with them, however fast they go
    fn hold(&mut self, b: &dyn Animal, s: &Stage, rate: f32, dt: f32) {
        let to = self.mouth(b, s);
        self.gripped |= far(self.p, to) < s.unit * 0.35;
        let k = if self.gripped { 1. } else { ez(dt, rate) };
        self.p = (
            self.p.0 + (to.0 - self.p.0) * k,
            self.p.1 + (to.1 - self.p.1) * k,
        );
        (self.z, self.h) = (0., -b.face());
    }
    /// where the middle of a fly held in the jaws is on the screen: just ahead of the fangs as they are drawn
    fn mouth(&self, b: &dyn Animal, s: &Stage) -> P {
        let at = s.world_of(b);
        let f = b.face();
        let Some(j) = b.jaws() else {
            return s.pixel(
                V(at.0, at.1, 0.)
                    + V(f.cos(), f.sin(), 0.) * b.bite()
                    + V(0., 0., 0.28 + b.lift() * 0.93),
            );
        };
        let j = s.laid(j);
        let (a, c) = (s.pixel(j), s.pixel(j + s.laid(V(f.cos(), f.sin(), 0.))));
        // a third of the fly: its front is between the fangs, the rest shows
        let k = 10. * (s.unit / 62.).clamp(0.4, 1.5) / far(a, c).max(1e-3);
        (a.0 + (c.0 - a.0) * k, a.1 + (c.1 - a.1) * k)
    }
    /// the hunt: turns to the fly, steals up in short runs and freezes when it stirs, stops at the length of a strike, crouches and strikes;
    /// never steps on the prey. Tells whether the spider is busy with it and where it is to be sent
    pub fn hunt(
        &mut self,
        b: &mut dyn Animal,
        s: &Stage,
        sight: f32,
        jumps: bool,
        dt: f32,
    ) -> (bool, Option<P>) {
        if b.thin() {
            return (self.reel(b, s, dt), None);
        }
        self.hunted = true;
        let sight = sight.max(8.5) * 3.; /* once it is on the screen it is seen */
        let stirred = self.does != self.was && self.does == Does::Walk;
        self.was = self.does;
        let at = s.world_of(b);
        let body = V(at.0, at.1, 0.);
        let jaws = b.bite();
        let f = b.face();
        let ahead = V(f.cos(), f.sin(), 0.);
        let height = V(0., 0., 0.28);
        if self.does == Does::Held {
            let mouth = body + ahead * jaws + height;
            b.stay(true);
            if !self.silk {
                self.hold(b, s, 14., dt);
            } else if let Some(q) = s.world(self.p.0, self.p.1) {
                // the bundle stayed where it was: back to it first
                let t = q - body;
                let d = t.len();
                let way = if d > 1e-3 { t * (1. / d) } else { ahead };
                let off = around(way.1.atan2(way.0) - f).abs();
                if (d - jaws).abs() > 0.4 || off > 0.6 {
                    b.fear(None);
                    b.sleep(false);
                    b.dance(false);
                    b.shake(false);
                    b.meme(0);
                    b.rush(1.);
                    return self.back(b, s, q - way * jaws, q);
                }
            }
            /* a short triumph: a couple of lengths away with it, then down over it */
            self.z = 0.;
            self.fed = true;
            // an ambusher eats where it struck
            if !self.silk && self.proud > 0. && !b.ambushes() {
                self.proud -= dt;
                let way = ahead.turn(if self.turn > 0.25 { 0.6 } else { -0.6 });
                if self.proud > 0.9 {
                    b.drive(body + way * 1.5, 2.6, body + way * 4., 0.02);
                    b.alert(0.35);
                } else {
                    b.drive(body, 0., body + ahead * 3., 0.22);
                }
            } else {
                b.drive(body, 0., body + ahead * 3., 0.05);
            }
            b.prey(if self.silk {
                s.world(self.p.0, self.p.1).unwrap_or(mouth)
            } else {
                mouth
            });
            return (true, None);
        }
        let Some(q) = s.world(self.p.0, self.p.1) else {
            return (false, None);
        };
        let to = q - body;
        let d = to.len();
        let way = if d > 1e-3 { to * (1. / d) } else { ahead };
        let off = around(way.1.atan2(way.0) - f).abs();
        let stand = q - way * jaws;
        let real = b.jerks();
        if self.does == Does::Stuck {
            b.fear(None);
            b.sleep(false);
            b.dance(false);
            b.shake(false);
            b.meme(0);
            b.stay(true);
            b.rush(2.4);
            if (d - jaws).abs() < 0.22 && off < 0.3 {
                self.does = Does::Held;
                self.silk = true;
                return (true, None);
            }
            return self.back(b, s, stand, q);
        }
        // the one it let fall: once it has come to itself, it goes back and takes it up again
        if self.does == Does::Dead {
            if b.hangs() || self.lone < 4. || self.fade > 0. {
                return (false, None);
            }
            self.lone = 4.;
            b.fear(None);
            b.sleep(false);
            b.dance(false);
            b.shake(false);
            b.meme(0);
            b.stay(true);
            b.rush(1.);
            if (d - jaws).abs() < 0.25 && off < 0.3 {
                self.does = Does::Held;
                return (true, None);
            }
            b.drive(
                if off > 0.5 && d > jaws { body } else { stand },
                if real { 2.6 } else { 1.6 },
                q,
                0.,
            );
            return (true, None);
        }
        if b.hangs() || self.does == Does::Gone || d > sight && !b.ambushes() {
            self.sent = None;
            self.leap = 0.;
            self.gaze.drop();
            return (false, None);
        }
        b.fear(None);
        b.sleep(false);
        b.dance(false);
        b.shake(false);
        b.meme(0);
        b.stay(true);
        b.rush(0.15);
        let ground = self.does != Does::Air;
        if self.leap > 0. {
            self.leap -= dt;
            b.drive(body, 0., if ground { q } else { body + ahead * 3. }, 0.);
            if ground && d < jaws + 1.6 {
                b.prey(q + height);
            }
            if self.does == Does::Walk {
                self.does = Does::Sit;
                self.left = 0.4;
            } /* startled, it stops dead */
            if ground
                && !(b.grabs() && b.lunging())
                && d * off.cos() < jaws + 0.18
                && d * off.sin() < 0.45
            {
                self.does = Does::Held;
                self.proud = 1.6;
                self.h = -f;
                self.leap = 0.;
                b.halt();
                return (true, None);
            }
            if self.wary && ground && d < jaws + 1.1 {
                self.misses += 1;
                self.up(s.pixel(body));
                self.wary = false;
            }
            if !b.lunging() {
                self.leap = 0.;
                self.rest = 0.35;
                self.after = 0.3;
                self.gaze.drop();
            }
            return (true, None);
        }
        self.rest -= dt;
        let real_ = real; /* a jumper leaps 2.5 to 5 of its own lengths, mostly 3 to 4; the others have each their own distance */
        if jumps && self.reach == 0. {
            let far = if self.dice.one() < 0.7 {
                self.dice.from(6.9, 9.2)
            } else {
                self.dice.from(5.8, 11.5)
            };
            self.reach = far + jaws;
            self.keep = 7.5; /* the fly sits down far enough to be leapt at */
        }
        let range = if jumps { self.reach } else { b.strike() };
        if b.ambushes() {
            self.keep = 7.5;
        } /* far enough for a run to be seen */
        /* where the fly will be in a moment, for a snap at one on the wing */
        let lead = if ground {
            q
        } else {
            s.world(
                self.p.0 + self.h.cos() * s.unit,
                self.p.1 + self.h.sin() * s.unit,
            )
            .unwrap_or(q)
        };
        let delay = if self.gaze.set {
            0.
        } else {
            self.dice.from(0.13, 0.22)
        };
        self.gaze.calm = !ground;
        let (look, turning) = self.gaze.step(b, body, lead - body, delay, dt);
        if !ground {
            self.take = -1.;
            self.sent = None;
            if b.ambushes() {
                b.drive(body, 0., body + ahead * 3., 0.04);
                b.alert(0.8);
                return (true, None);
            }
            // it does not run after one that flew off: it freezes; after a miss the others rush a little
            if self.after > 0. {
                self.after -= dt;
                if d > 3. {
                    b.drive(body + way * 1.6, if real_ { 6. } else { 4. }, q, 0.08);
                    return (true, None);
                }
            }
            b.patient();
            b.drive(body, 0., look, 0.);
            b.alert(1.);
            return (true, None);
        }
        self.after = 0.;
        /* a huntsman sees it wherever it sat down, turns and freezes. From far off it first gets closer in one or two quick dashes (take below -2.5, `run` is how near to
        stop) with a freeze after each; from 14 units it crouches and runs the whole way low in one go that ends in the grab (take -2) */
        if b.ambushes() && d >= jaws + 0.45 {
            self.pause -= dt;
            if self.take < -2.5 {
                if d > self.run + 0.5 {
                    b.drive(q - way * (self.run - 0.5), 21., q, 0.08);
                } else {
                    self.take = -1.;
                    self.pause = self.dice.from(0.3, 0.8);
                    b.drive(body, 0., q, 0.04);
                }
                return (true, None);
            }
            if self.take < -1.5 {
                if d > jaws + 3. && !real {
                    b.drive(stand, 21., q, 0.20);
                } else {
                    self.take = -1.;
                    self.leap = 1.5;
                    self.wary = false;
                    b.lunge(stand);
                }
                return (true, None);
            }
            if off >= 0.3 || self.rest > 0. || self.pause > 0. {
                self.take = -1.;
                b.drive(
                    body,
                    0.,
                    if self.pause > 0. {
                        body + ahead * 3.
                    } else {
                        look
                    },
                    0.04,
                );
                b.alert(1.);
                return (true, None);
            }
            if d > 14. {
                self.run = if d > 22. {
                    (d + 12.) / 2.
                } else {
                    self.dice.from(10., 13.)
                };
                self.take = -3.;
                return (true, None);
            }
            if self.take < 0. {
                self.take = self.dice.from(0.2, 0.3);
            }
            self.take -= dt;
            b.drive(body, 0., q, 0.22);
            b.alert(1.);
            if self.take <= 0. {
                self.take = -2.;
            }
            return (true, None);
        }
        // the fly has come right up to it: back to the length of the jaws, and seize it
        if d < jaws + 0.45 {
            b.drive(stand, 4.5, q, 0.08);
            if d > jaws - 0.15 && off < 0.35 && self.rest <= 0. {
                self.does = Does::Held;
                self.proud = 1.6;
                self.h = -f;
            }
            return (true, None);
        }
        if turning {
            self.take = -1.;
            b.drive(body, 0., look, 0.);
            b.alert(1.);
            return (true, None);
        } // has noticed, turns to it in one go
        if stirred {
            self.flick = 0.2;
        }
        self.flick -= dt;
        if self.flick > 0. {
            self.take = -1.;
            b.drive(body, 0., look, 0.12);
            b.alert(0.5);
            return (true, None);
        } // it stirs: not a hair moves, for a moment
        if d > range + 0.05 {
            self.take = -1.;
            /* it comes round towards the back of the fly, as far as that does not take it over the fly */
            let tail = s
                .world(self.p.0 + self.h.cos() * 20., self.p.1 + self.h.sin() * 20.)
                .map_or(way, |p| (p - q).unit());
            let bend = around(tail.1.atan2(tail.0) - way.1.atan2(way.0)).clamp(-0.6, 0.6)
                * ((d - range) / 2.).min(1.);
            let goal = q - way.turn(bend) * (range - if b.grabs() { 0.25 } else { 0. });
            if b.grabs() {
                self.pause = 0.;
                b.drive(goal, if real_ { 3.6 } else { 3. }, q, 0.08);
                b.alert(0.3);
            }
            // walks up to it briskly
            else if d > range + 2.2 {
                self.pause -= dt;
                if self.pause <= -self.run {
                    self.pause = self.dice.from(0.10, 0.18);
                    self.run = self.dice.from(0.35, 0.7);
                }
                if self.pause > 0. {
                    b.drive(body, 0., look, 0.04);
                    b.alert(0.8);
                } else {
                    b.drive(goal, if real_ { 5. } else { 3.2 }, q, 0.02);
                    b.alert(0.3);
                }
            } else {
                self.pause = 0.;
                b.drive(
                    goal,
                    if self.does == Does::Walk {
                        0.7
                    } else if real_ {
                        1.5
                    } else {
                        1.2
                    },
                    q,
                    0.17,
                );
            } // close now: low and careful, without a stop
            return (true, None);
        }
        if off >= 0.1 || self.rest > 0. || self.does == Does::Walk {
            self.take = -1.;
            b.drive(body, 0., if off > 0.2 { look } else { q }, 0.14);
            return (true, None);
        }
        if self.take < 0. {
            self.take = if b.grabs() {
                self.dice.from(0.08, 0.16)
            } else if real {
                self.dice.from(0.3, 0.42)
            } else {
                self.dice.from(0.38, 0.5)
            };
        }
        self.take = (self.take - dt).max(0.);
        b.drive(body, 0., q, 0.12);
        b.coil(if real { 1. } else { 1.35 }); // gathers itself and takes aim
        if self.take <= 0. {
            self.take = -1.;
            self.leap = 1.5;
            self.wary = self.dice.one()
                < if b.strike() < 6. && !b.grabs() {
                    0.10 /* a short quick pounce is seldom dodged */
                } else {
                    0.16
                };
            b.lunge(stand);
        }
        (true, None)
    }
    /// the picture made of letters, blue-green-red-alpha, and the corner of the window on the screen
    pub fn draw(&self, unit: f32, out: &mut [u8]) -> (i32, i32) {
        let n = SIZE as f32;
        let corner = (
            ((self.p.0 - n / 2.) / 4.).floor() * 4.,
            ((self.p.1 - self.z - n * 0.40) / 8.).floor() * 8.,
        );
        let c = (self.p.0 - corner.0, self.p.1 - self.z - corner.1);
        let k = 1.35 * (unit / 62.).clamp(0.4, 1.5) * self.large;
        let (sn, cs) = self.h.sin_cos();
        let air = self.does == Does::Air || self.does == Does::Stuck && (self.t * 1.7).sin() > 0.2;
        let wound = if self.silk {
            (self.eaten * 3.).max(self.wrap).min(1.)
        } else {
            0.
        };
        let dead = self.does == Does::Dead;
        let t = self.t;
        // the fly is drawn dozens of times a second, so what is surely outside is passed by before any root is taken; the turns of the wings are found once
        let oval = |x: f32, y: f32, at: P, half: P, (s, c): P| {
            let (u, v) = (x - at.0, y - at.1);
            let (a, b) = ((u * c + v * s) / half.0, (v * c - u * s) / half.1);
            if a.abs() > 1.001 || b.abs() > 1.001 {
                2.
            } else {
                a.hypot(b)
            }
        };
        let flat: P = (0f32, 1.);
        let seg = |x: f32, y: f32, a: P, b: P| {
            if x < a.0.min(b.0) - 0.8
                || x > a.0.max(b.0) + 0.8
                || y < a.1.min(b.1) - 0.8
                || y > a.1.max(b.1) + 0.8
            {
                return 1.;
            }
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let k = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
            (x - a.0 - dx * k).hypot(y - a.1 - dy * k)
        };
        let beat = if (t * 60.) as i32 % 2 == 0 {
            0.5
        } else {
            -0.35
        };
        let mut legs = vec![];
        for i in 0..3 {
            for sd in [-1f32, 1.] {
                let go = if matches!(self.does, Does::Walk | Does::Stuck) {
                    (t * 34. + i as f32 * PI + if sd > 0. { PI } else { 0. }).sin() * 2.2
                } else {
                    0.
                };
                let x = 5. - 3.4 * i as f32;
                if i == 0 && self.does == Does::Rub {
                    let r = (t * 26.).sin() * sd;
                    legs.push(((6., 2. * sd), (13.5, 3.4 * sd)));
                    legs.push(((13.5, 3.4 * sd), (17. + 1.4 * r, 0.7 * sd)));
                } else if self.does == Does::Held || dead || air {
                    legs.push(((x, 3. * sd), (x - 3., 6.5 * sd)));
                } else {
                    let q = [6., 0., -7.][i];
                    legs.push(((x, 3. * sd), (x + q * 0.5 + go, 9. * sd)));
                    legs.push(((x + q * 0.5 + go, 9. * sd), (x + q + go, 12.5 * sd)));
                }
            }
        }
        let (still, open) = (
            [-1f32, 1.].map(|sd| (-0.20 * sd).sin_cos()),
            [-1f32, 1.].map(|sd| (beat * sd * 0.8).sin_cos()),
        );
        // colour and thickness of one point; the light falls from above
        let point = |px: f32, py: f32| -> ([f32; 3], f32) {
            let (u, v) = ((px - c.0) / k, (py - c.1) / k / 0.86);
            let (x, y) = (u * cs + v * sn, v * cs - u * sn);
            let lit = |q: f32| 0.62 + 0.55 * (1. - q * q).max(0.).sqrt() - 0.12 * v / 8.;
            for sd in [-1f32, 1.] {
                if oval(x, y, (11.2, 2.9 * sd), (2.5, 2.1), flat) < 1. {
                    return ([255., 74., 46.], 1.);
                }
            }
            let q = oval(x, y, (9.6, 0.), (3., 4.), flat);
            if q < 1. {
                let l = lit(q);
                return ([150. * l, 140. * l, 150. * l], 1.);
            }
            if !air {
                for (i, sd) in [-1f32, 1.].into_iter().enumerate() {
                    let q = oval(x, y, (-6., 5. * sd), (10.5, 3.7), still[i]);
                    if q < 1. {
                        let vein = (x * 1.3 + y * sd).sin() * 0.1;
                        return ([176., 196., 214.], if q > 0.8 { 0.85 } else { 0.45 + vein });
                    }
                }
            }
            let q = oval(x, y, (3.2, 0.), (5.6, 4.7), flat);
            if q < 1. {
                let l = lit(q)
                    * if (y.abs() * 1.3) as i32 % 2 == 0 {
                        1.
                    } else {
                        0.72
                    };
                return ([168. * l, 170. * l, 186. * l], 1.);
            }
            let q = oval(x, y, (-7., 0.), (8., 5.6), flat);
            if q < 1. {
                let l = lit(q) * if (x + 20.) % 3.4 < 0.8 { 0.6 } else { 1. };
                return ([66. * l, 205. * l, 160. * l], 1.);
            }
            if air {
                for (i, sd) in [-1f32, 1.].into_iter().enumerate() {
                    let q = oval(x, y, (1. - 3. * beat, 11. * sd), (4., 9.), open[i]);
                    if q < 1. {
                        return ([190., 205., 220.], 0.42);
                    }
                }
            }
            if legs.iter().any(|(a, b)| seg(x, y, *a, *b) < 0.75) {
                return ([128., 120., 118.], 0.9);
            }
            ([0.; 3], 0.)
        };
        out.fill(0);
        let gone = if self.silk {
            (self.eaten * 1.6 - 0.6).max(0.)
        } else {
            self.eaten
        }
        .max(self.fade);
        for cy in 0..SIZE / 8 {
            for cx in 0..SIZE / 4 {
                let (mut mask, mut col, mut sum) = ([0f32; 32], [0f32; 3], 0f32);
                for y in 0..8 {
                    for x in 0..4 {
                        let (q, a) = {
                            let (px, py) = ((cx * 4 + x) as f32 + 0.5, (cy * 8 + y) as f32 + 0.5);
                            let (u, v) = ((px - c.0) / k, (py - c.1) / k / 0.86);
                            let along = u * cs + v * sn;
                            let over = v * cs - u * sn;
                            let e = oval(along, over, (1., 0.), (13.5, 7.), flat);
                            if wound > 0. && self.large > 1. && e < 1. {
                                // the cellar spider's bundle goes white before one's eyes; the turns of thread go round with it, and a grey rim holds it on a light wall
                                let turn = if (along * 0.75 + over * 0.45).sin() > 0.55 {
                                    0.6
                                } else {
                                    1.
                                };
                                let (c, a) = point(px, py);
                                let white = ((wound - 0.35) * 1.6).clamp(0.05, 0.97) * turn;
                                let to = if e > 0.78 {
                                    [128., 134., 156.]
                                } else {
                                    [236., 240., 252.]
                                };
                                (
                                    [0, 1, 2].map(|i| c[i] + (to[i] - c[i]) * white),
                                    a.max(white * 0.95),
                                )
                            } else if wound > 0. && e < 1. && along < -13. + 28. * wound {
                                let band = ((along * 0.9 + over * 0.5).sin() * 0.5 + 0.5) * 70.;
                                ([170. + band, 172. + band, 186. + band * 0.9], 0.95)
                            } else if wound >= 1. {
                                ([0.; 3], 0.)
                            } else {
                                point(px, py)
                            }
                        }; /* silk in bands */
                        mask[y * 4 + x] = a;
                        sum += a;
                        for i in 0..3 {
                            col[i] += q[i] * a;
                        }
                    }
                }
                let mut dark = [0f32; 32];
                if air || self.z > 1. {
                    let up = self.z.min(60.);
                    for y in 0..8 {
                        for x in 0..4 {
                            let q = ((cx * 4 + x) as f32 - c.0) / 13.;
                            let r = ((cy * 8 + y) as f32 - c.1 - up) / 6.;
                            let l = q.hypot(r);
                            if l < 1. {
                                dark[y * 4 + x] = 0.30 * (1. - l);
                            }
                        }
                    }
                }
                let luck = {
                    let mut q = (cx * 374761393 + cy * 668265263) as u32;
                    q = (q ^ (q >> 13)).wrapping_mul(1274126177);
                    ((q ^ (q >> 16)) % 997) as usize
                };
                if sum > 1.2 && luck as f32 / 997. >= gone {
                    let col = col.map(|v| v / sum);
                    let mut best = (f32::MAX, 0);
                    for g in 1..95 {
                        let mut e = 0f32;
                        for eight in 0..4 {
                            for i in eight * 8..eight * 8 + 8 {
                                e += (mask[i] - sign(g, i) as f32 / 255.).powi(2);
                            }
                            if e >= best.0 {
                                break;
                            } /* it can only grow */
                        }
                        if e < best.0 {
                            best = (e, g);
                        }
                    }
                    // between the characters a fly is nearly black; the cellar spider's bundle pales there too, or it would never look white
                    let pale = if self.large > 1. {
                        ((wound - 0.35) * 1.6).clamp(0., 0.95)
                    } else {
                        0.
                    };
                    for i in 0..32 {
                        let g = sign(best.1, i) as f32 / 255.;
                        let under = (mask[i] * (0.72 + 0.24 * pale)).max(dark[i]);
                        let a = g + under * (1. - g);
                        let o = (cy * 8 + i / 4) * SIZE * 4 + (cx * 4 + i % 4) * 4;
                        for q in 0..3 {
                            let base = mask[i]
                                * (0.72 + 0.24 * pale)
                                * (12. + (col[2 - q] * 0.82 - 12.) * pale);
                            out[o + q] =
                                (col[2 - q] * 1.12 * g + base * (1. - g)).min(255. * a) as u8;
                        }
                        out[o + 3] = (a * 255.) as u8;
                    }
                } else {
                    for i in 0..32 {
                        if dark[i] > 0. {
                            out[(cy * 8 + i / 4) * SIZE * 4 + (cx * 4 + i % 4) * 4 + 3] =
                                (dark[i] * 255.) as u8;
                        }
                    }
                }
            }
        }
        (corner.0 as i32, corner.1 as i32)
    }
}
/// many hunts without a window: how often the fly is caught, how long it takes
pub fn hunts(
    b: &mut dyn Animal,
    s: &mut Stage,
    sight: f32,
    jumps: bool,
    trap: Option<(P, f32)>,
    times: u64,
) -> (i32, i32, f32) {
    let (mut won, mut missed, mut long) = (0, 0, 0f32);
    let whole = (1920, 1080);
    let dt = 1. / 60.;
    for n in 0..times {
        let mut f = Fly::new(n * 7919 + 3, whole, true);
        while f.does != Does::Gone {
            s.camera();
            let near = s.pixel(s.world_of(b));
            f.step(whole, near, s.unit, (-999., -999.), trap, dt);
            let was = f.does;
            let (_, go) = f.hunt(b, s, sight, jumps, dt);
            if was != Does::Held && f.does == Does::Held {
                won += 1;
                long += f.age;
            }
            s.step(b, dt, go);
        }
        missed += f.misses;
    }
    (won, missed, long / won.max(1) as f32)
}
/// numbers of many hunts: fly under the body before the catch, the strike, where the fly is at the catch, jumps within one frame
pub fn measure(
    b: &mut dyn Animal,
    s: &mut Stage,
    sight: f32,
    jumps: bool,
    trap: Option<(P, f32)>,
    times: u64,
    name: &str,
) {
    let (mut over, mut air) = (0, 0);
    let (mut under, mut ground, mut n, mut strikes, mut won, mut missed, mut long) =
        (0, 0, 0, 0, 0, 0, 0f32);
    let whole = (1920, 1080);
    let dt = 1. / 60.;
    let (mut from, mut dur, mut speed, mut fwd, mut side, mut wide, mut fj, mut bj, mut top) =
        (0f32, 0f32, 0f32, 0f32, 0f32, 0f32, 0f32, 0f32, 0f32);
    for k in 0..times {
        let mut f = Fly::new(k * 7919 + 3, whole, true);
        let (mut at, mut start, mut way) = (None::<P>, -1f32, 0f32);
        while f.does != Does::Gone && f.age < 400. {
            s.camera();
            let near = s.pixel(s.world_of(b));
            let p0 = f.p;
            let d0 = f.does;
            f.step(whole, near, s.unit, (-999., -999.), trap, dt);
            let was = f.does;
            let body = s.world_of(b);
            let before = f.striking();
            let (_, go) = f.hunt(b, s, sight, jumps, dt);
            let q = s.world(f.p.0, f.p.1).map_or(V(99., 99., 0.), |q| q);
            let d = (q - body).flat().len();
            if !matches!(f.does, Does::Held | Does::Gone | Does::Air) {
                ground += 1;
                if d < 0.9 {
                    under += 1;
                }
            }
            if f.does == Does::Air {
                air += 1;
                let c = far((f.p.0, f.p.1 - f.z), s.pixel(body));
                if c < s.unit * 2.4 {
                    over += 1;
                }
            }
            if !before && f.striking() {
                strikes += 1;
                from += d;
                start = 0.;
                way = 0.;
            }
            if was != Does::Held && f.does == Does::Held {
                won += 1;
                long += f.age;
                let a = b.face();
                let v = (q - body).flat();
                fwd += v.0 * a.cos() + v.1 * a.sin();
                let z = v.1 * a.cos() - v.0 * a.sin();
                side += z.abs();
                wide = wide.max(z.abs());
                if start >= 0. {
                    dur += start;
                    speed += way / start.max(dt);
                    n += 1;
                }
                start = -1.;
            }
            s.step(b, dt, go);
            let moved = (s.world_of(b) - body).flat().len();
            if f.age > 1. {
                bj = bj.max(moved);
            }
            if start >= 0. {
                start += dt;
                way += moved;
                top = top.max(moved / dt);
                if !f.striking() {
                    start = -1.;
                }
            }
            if !matches!(f.does, Does::Air | Does::Gone) && !matches!(d0, Does::Air) {
                if let Some(a) = at {
                    let _ = a;
                }
                fj = fj.max(far(p0, f.p) / s.unit);
            }
            at = Some(f.p);
        }
        missed += f.misses;
    }
    let w = won.max(1) as f32;
    let m = n.max(1) as f32;
    println!("{name}: flying over the spider {:.1} %; caught {won}/{times}, missed {missed} ({:.0} % of {strikes} strikes), a hunt {:.0} s; under the body {:.1} % ({:.2} s a hunt); strikes from {:.2}, lasting {:.2} s, speed {:.1} (peak {top:.1}); the fly when caught ahead {:.2}, aside {:.2} (max {wide:.2}); jump per frame: fly {fj:.2}, body {bj:.2}", 100. * over as f32 / air.max(1) as f32, 100. * missed as f32 / strikes.max(1) as f32, long / w, 100. * under as f32 / ground.max(1) as f32, under as f32 * dt / times as f32, from / strikes.max(1) as f32, dur / m, speed / m, fwd / w, side / w);
}
/// the fly in its poses side by side, on dark and on light
pub fn sheet(file: &str) {
    let poses = [
        Does::Air,
        Does::Sit,
        Does::Rub,
        Does::Walk,
        Does::Held,
        Does::Stuck,
        Does::Held,
    ];
    let (w, h) = (SIZE * poses.len(), SIZE * 2);
    let mut all = vec![0u8; w * h * 3];
    for (i, d) in poses.iter().enumerate() {
        let mut f = Fly::new(5, (1920, 1080), true);
        f.p = (400., 400.);
        f.does = *d;
        f.h = [-0.5, 0.4, 2.6, 0., -1.2, 0.8, 0.8][i];
        f.silk = i == 6;
        f.z = if i == 0 { 40. } else { 0. };
        f.t = 0.31;
        f.eaten = if i == 4 {
            0.45
        } else if i == 6 {
            0.36
        } else {
            0.
        };
        let mut px = vec![0u8; SIZE * SIZE * 4];
        f.draw(62., &mut px);
        for row in 0..2 {
            let bg = [28., 244.][row];
            for y in 0..SIZE {
                for x in 0..SIZE {
                    let o = (y * SIZE + x) * 4;
                    let a = px[o + 3] as f32 / 255.;
                    let q = ((h - 1 - (y + row * SIZE)) * w + x + i * SIZE) * 3;
                    for c in 0..3 {
                        all[q + c] = (px[o + c] as f32 + bg * (1. - a)).min(255.) as u8;
                    }
                }
            }
        }
    }
    bmp(file, w, h, &all);
}
pub fn bmp(file: &str, w: usize, h: usize, all: &[u8]) {
    let row = (w * 3 + 3) / 4 * 4;
    let mut o = vec![b'B', b'M'];
    o.extend(((54 + row * h) as u32).to_le_bytes());
    o.extend([0; 4]);
    o.extend(54u32.to_le_bytes());
    o.extend(40u32.to_le_bytes());
    o.extend((w as i32).to_le_bytes());
    o.extend((h as i32).to_le_bytes());
    o.extend(1u16.to_le_bytes());
    o.extend(24u16.to_le_bytes());
    o.extend([0; 24]);
    for y in 0..h {
        o.extend(&all[y * w * 3..(y + 1) * w * 3]);
        o.resize(o.len() + row - w * 3, 0);
    }
    let _ = std::fs::write(file, o);
}
