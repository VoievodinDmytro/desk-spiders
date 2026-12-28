// How the animal treats the mouse. A mode only sends it somewhere, as a click would; how it goes there is its own business.
use crate::{beast::Animal, math::*, stage::Stage};
pub const NAMES: [&str; 9] = [
    "Alive: decides for itself",
    "Hunter: stalks the mouse",
    "Shy: runs from the mouse",
    "Sleeps until touched",
    "Walks about, runs to a click",
    "Threatens, then leaves",
    "Dances, moves to a click",
    "The first dance: shakes on its legs",
    "Meme dances, one after another",
];
/// one of them for ever: the modes 10-17; the last one is the mode 7
pub const DANCES: [&str; 9] = [
    "The dance with figures",
    "Stick bug",
    "Crab rave",
    "Microwave",
    "Nodding cat",
    "Dies as in a film",
    "Waves a leg",
    "Press-ups",
    "Shakes on its legs",
];
#[derive(Default)]
pub struct Mode {
    mode: i32,
    still: f32,
    was: (f32, f32),
    sent: Option<(f32, f32)>,
    wait: f32,
    check: f32,
    luck: u64,
    stand: f32,
    leap: bool,
    scare: f32,
    called: Option<(f32, f32)>,
    show: f32,
}
impl Mode {
    pub fn step(
        &mut self,
        mode: i32,
        b: &mut dyn Animal,
        s: &mut Stage,
        mouse: (f32, f32),
        whole: (i32, i32),
        click: Option<(f32, f32)>,
        dt: f32,
    ) -> Option<(f32, f32)> {
        s.camera();
        let s = &*s;
        if mode != self.mode {
            *self = Mode {
                mode,
                was: mouse,
                luck: std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(5, |d| d.as_micros() as u64 % 2147483647),
                still: 2.,
                ..Mode::default()
            };
        } // chosen just now: begin at once
        let far = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1);
        self.still = if far(mouse, self.was) > 3. {
            0.
        } else {
            self.still + dt
        };
        self.was = mouse;
        self.wait -= dt;
        b.sleep(mode == 3);
        b.stay(false);
        self.show += dt;
        let turn = |s: f32| (self.show / s) as u64 + self.luck % 840;
        let now = match mode {
            6 => [0, 1, 6, 3, 0, 5, 2, 9, 7, 4][(turn(10.) % 10) as usize],
            7 => 9,
            8 => [1, 5, 3, 6, 2, 7, 4][(turn(9.) % 7) as usize],
            9 => 8,
            10..=17 => mode - 10,
            _ => -1,
        };
        b.dance(now == 0);
        b.shake(now == 9);
        b.meme(if (1..9).contains(&now) { now } else { 0 }); /* 0 figures, 1-7 memes, 9 shaking; the mode 9 is for the living one: it plays dead */
        b.rush(1.);
        b.fear(if mode == 2 {
            s.world(mouse.0, mouse.1)
        } else {
            None
        });
        let here = s.world_of(b);
        let gap = |c: (f32, f32)| {
            s.world(c.0, c.1)
                .map(|p| (p - here).flat().len())
                .unwrap_or(99.)
        };
        if let Some(c) = click {
            self.called = Some(c);
            self.scare = 0.;
            self.sent = None;
            return if mode != 3 || gap(c) < 1.25 {
                Some(c)
            } else {
                None
            };
        }
        if self.called.map_or(false, |c| far(c, mouse) > 120.) {
            self.called = None;
        }
        if self.called.is_some() && mode != 1 {
            b.fear(None);
            return None;
        } // you called it yourself: it is not afraid until the mouse moves away
        let near = gap(mouse);
        let mut mode = mode;
        if mode == 5 {
            // first it frightens (a harvestman sways so quickly that it cannot be aimed at), then it goes away
            self.scare -= dt;
            if self.scare <= 0. && near < 3.2 {
                self.scare = 8.;
                b.caught();
            }
            if self.scare <= 0. || self.scare > 4.4 {
                return None;
            }
            mode = 2;
            b.fear(s.world(mouse.0, mouse.1));
        }
        match mode {
            1 => {
                // slowly while the mouse moves; when it stops near by, a leap
                if self.leap {
                    b.rush(3.6);
                    if near < 2.0 || self.still < 0.1 {
                        self.leap = false;
                        if near < 2.0 {
                            self.wait = 5.;
                            b.caught();
                        }
                    }
                    return None;
                }
                b.rush(0.15);
                if self.wait > 0. || near < 1.9 {
                    return None;
                }
                let pounce = self.still > 1.2 && near < 4.6;
                if !pounce && !b.calm() && self.sent.map_or(false, |q| far(q, mouse) < 70.) {
                    return None;
                }
                self.leap = pounce;
                self.sent = Some(mouse);
                self.wait = 0.6;
                let side = if s.world(mouse.0, mouse.1)?.0 > s.world_of(b).0 {
                    -1.
                } else {
                    1.
                };
                Some((mouse.0 + side * s.unit * 1.45, mouse.1))
            }
            2 => {
                // away, and never past the mouse; with no way out it turns and threatens
                self.stand -= dt;
                if self.stand > 0. {
                    return None;
                }
                if near > 6.5 {
                    if self.wait > 0. {
                        b.rush(3.);
                    }
                    return None;
                }
                b.rush(3.);
                let m = s.world(mouse.0, mouse.1)?;
                let past = |p: V| {
                    let way = (p - here).flat();
                    let l = way.dot(way).max(0.01);
                    let k = ((m - here).flat().dot(way) / l).clamp(0., 1.);
                    near - (here + way * k - m).flat().len()
                }; // how much nearer the mouse gets on the way
                self.check -= dt;
                let blocked = self.check <= 0.
                    && self
                        .sent
                        .and_then(|c| s.world(c.0, c.1))
                        .map_or(true, |p| past(p) > 0.35);
                if self.wait > 0. && !blocked {
                    return None;
                }
                let (w, h) = (whole.0 as f32, whole.1 as f32);
                let mut best = (-1e9, (0., 0.), 0.);
                for i in 0..9 {
                    for j in 0..6 {
                        let c = (w * (0.08 + 0.105 * i as f32), h * (0.18 + 0.135 * j as f32));
                        if let Some(p) = s.world(c.0, c.1) {
                            let (l, bad) = ((p - here).flat().len(), past(p));
                            let v = (p - m).flat().len().min(7.)
                                - 9. * bad
                                - if l < 2.5 { 7. } else { 0.2 * l }
                                - if i == 0 || i == 8 { 1. } else { 0. }
                                - if j == 0 || j == 5 { 1. } else { 0. };
                            self.luck = (self.luck * 16807 + 11) % 2147483647;
                            let v = v + self.luck as f32 / 2147483647. * 2.6; /* far enough, not into a corner, never the same way */
                            if v > best.0 {
                                best = (v, c, bad);
                            }
                        }
                    }
                }
                self.check = 0.3;
                self.wait = 1.6;
                if near < 2.6 && best.2 > 0.8 {
                    self.stand = 2.6;
                    self.sent = None;
                    b.caught();
                    return None;
                }
                self.sent = Some(best.1);
                Some(best.1)
            }
            _ => None,
        }
    }
}

/// a living animal: nobody tells it what to do. It has a fright, a joy, a tiredness, and by them it chooses for a while one of the tempers above
pub const MAY: [&str; 4] = ["Stalks the mouse", "Gets frightened", "Dances", "Sleeps"];
/// bold, shy, merry, lazy: tarantula, widow, widow on her thread, harvestman
pub const BORN: [[f32; 4]; 5] = [
    [0.70, 0.25, 0.25, 0.35],
    [0.25, 0.90, 0.30, 0.30],
    [0.0, 0.30, 0.35, 0.40],
    [0.05, 0.50, 0.90, 0.20],
    [0.95, 0.20, 0.60, 0.20],
];
pub struct Soul {
    mode: Mode,
    pub drive: i32,
    left: f32,
    fright: f32,
    joy: f32,
    tired: f32,
    quiet: f32,
    speed: f32,
    was: (f32, f32),
    called: Option<(f32, f32)>,
    party: bool,
    danced: f32,
    last: f32,
    bored: f32,
    pub came: i32,
    dice: Dice,
}
impl Soul {
    pub fn new(seed: u64) -> Soul {
        Soul {
            mode: Mode::default(),
            drive: 4,
            left: 14.,
            fright: 0.,
            joy: 0.,
            tired: 0.,
            quiet: 0.,
            speed: 0.,
            was: (-1., -1.),
            called: None,
            party: false,
            danced: 20.,
            last: 9.,
            bored: 0.,
            came: 0,
            dice: Dice(seed | 1),
        }
    }
    fn turn(&mut self, to: i32, a: f32, b: f32) {
        self.drive = to;
        self.left = self.dice.from(a, b);
    }
    fn dance(&mut self, kind: usize) {
        let x = self.dice.one();
        self.turn(
            if x < 0.55 {
                8
            } else if x < if kind == 3 { 0.75 } else { 0.62 } {
                7
            } else {
                6
            },
            9.,
            18.,
        );
        self.danced = 28.;
        self.party = false;
    }
    /// may: which of the four it is allowed; bent: which one is made stronger
    pub fn step(
        &mut self,
        kind: usize,
        may: i32,
        bent: i32,
        b: &mut dyn Animal,
        s: &mut Stage,
        mouse: (f32, f32),
        whole: (i32, i32),
        click: Option<(f32, f32)>,
        dt: f32,
    ) -> Option<(f32, f32)> {
        s.camera();
        let far = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1);
        let here = s.world_of(b);
        let gap = |c: (f32, f32)| {
            s.world(c.0, c.1)
                .map(|p| (p - here).flat().len())
                .unwrap_or(99.)
        };
        let mut t = BORN[kind];
        if bent > 0 {
            for (i, v) in t.iter_mut().enumerate() {
                *v = if i as i32 == bent - 1 {
                    *v + 0.6
                } else {
                    *v * 0.7
                };
            }
        }
        for (i, v) in t.iter_mut().enumerate() {
            if may >> i & 1 == 0 {
                *v = 0.;
            }
        }
        let [bold, shy, merry, lazy] = t;
        if self.was.0 < 0. {
            self.was = mouse;
        }
        let moved = far(mouse, self.was);
        self.was = mouse;
        self.quiet = if moved > 2. { 0. } else { self.quiet + dt };
        self.speed += (moved / dt.max(1e-3) - self.speed) * ez(dt, 8.);
        let near = gap(mouse);
        if self.called.map_or(false, |c| far(c, mouse) > 120.) {
            self.called = None;
        }
        self.left -= dt;
        self.danced -= dt;
        self.fright = (self.fright - 0.12 * dt).max(0.);
        self.joy *= 1. - (dt / 150.).min(1.);
        self.tired = (self.tired
            + if self.drive == 3 {
                -dt / 60.
            } else {
                dt / 420.
            })
        .clamp(0., 1.);
        if self.called.is_none() {
            if near < 4.5 {
                self.fright += dt * shy * 6. * ((self.speed - 700.) / 1500.).clamp(0., 1.);
            }
            if near < 1.6 {
                self.fright += dt * shy * 0.9;
            }
        }
        // people click all day long: it looks round at one click after a quiet time, and comes for sure only when called twice
        self.last += dt;
        self.bored = (self.bored - dt).max(0.);
        let click = click.filter(|c| {
            let twice = self.last < 0.5;
            self.last = 0.;
            let hear = twice || gap(*c) < 1.25 || self.bored <= 0. && self.dice.one() < 0.4;
            if hear || self.bored > 0. {
                self.bored = self.bored.max(45.);
            }
            hear
        });
        if let Some(c) = click {
            self.came += 1;
            let on = gap(c) < 1.25;
            self.joy = (self.joy + if on { -0.4 } else { 0.3 }).clamp(0., 1.);
            if on {
                self.fright += 0.3;
            }
            self.called = Some(c);
            self.party = !on && self.danced <= 0. && self.dice.one() < merry * (0.4 + self.joy);
            self.turn(4, 12., 16.);
        } else if self.party && self.called.map_or(false, |c| gap(c) < 0.6) {
            self.dance(kind);
        } else if self.fright > 1. && !matches!(self.drive, 2 | 5 | 9) {
            self.fright = 0.5;
            self.party = false;
            if matches!(kind, 1 | 3) && self.dice.one() < 0.35 {
                self.turn(9, 8.4, 9.);
            } else {
                self.turn(if kind == 3 { 5 } else { 2 }, 5., 8.);
            }
        } else if self.drive == 3 && near < 3.5 && self.quiet < 0.3 {
            self.turn(4, 8., 14.);
        }
        // woken
        else if self.left <= 0. {
            // what now?
            let w = [
                1.0,
                if self.quiet < 20. { bold * 0.9 } else { 0. },
                if self.danced <= 0. { merry * 1.7 } else { 0. },
                lazy * if self.quiet > 240. {
                    9.
                } else if self.quiet > 90. {
                    2.5
                } else {
                    1.2 * (self.tired - 0.4).max(0.)
                },
            ];
            let mut x = self.dice.one() * w.iter().sum::<f32>();
            let mut k = 0;
            while k < 3 && x > w[k] {
                x -= w[k];
                k += 1;
            }
            match k {
                1 => self.turn(1, 9., 18.),
                2 => self.dance(kind),
                3 => self.turn(3, 40., 130.),
                _ => self.turn(4, 18., 42.),
            }
        }
        self.mode.step(self.drive, b, s, mouse, whole, click, dt)
    }
}
