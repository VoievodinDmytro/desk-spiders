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
    /** the dance of the moment, +1 */
    last: i32,
    /** seconds it still stands after a dance: the bell of the microwave must not run into what comes next */
    lull: f32,
    /** the dance chosen by lot, when it ends, how many there were */
    pick: i32,
    until: f32,
    count: u32,
    /** the last one that was really danced, +1: kept over a change of mode, a new round does not begin with it */
    done: i32,
    begun: f32,
}
impl Mode {
    pub fn danced(&self) -> u32 {
        if self.show >= self.until {
            self.count
        } else {
            self.count.saturating_sub(1)
        }
    }
    /// the next dance and its length are drawn by lot, never the same one twice in a row; the film death has its own length
    fn draw(&mut self, from: &[i32]) -> i32 {
        if self.count == 0 || self.show >= self.until || !from.contains(&self.pick) {
            let mut lot = |n: u64| {
                self.luck = (self.luck * 16807 + 11) % 2147483647;
                self.luck / 7 % n
            };
            let was = self.done - 1;
            let mut next = from[lot(from.len() as u64) as usize];
            while from.len() > 1 && next == was {
                next = from[lot(from.len() as u64) as usize];
            }
            /* mostly short, but now and then it gets carried away for up to a minute, most of all as a microwave */
            /* the yo-yo ends after two or three drops, a swing after whole rounds of growing and dying down */
            let long = if next == 10 {
                2.5 * (2 + lot(2)) as f32
            } else if next == 11 {
                10.8 * if lot(100) < 25 { 2 + lot(4) } else { 1 } as f32
            } else if next == 5 {
                10.6
            } else if lot(100) < if next == 3 { 45 } else { 18 } {
                22. + lot(1000) as f32 * 0.040
            } else {
                5. + lot(1000) as f32 * 0.010
            };
            self.until = self.show + long + if self.count > 0 { 2. } else { 0. };
            self.pick = next;
            self.begun = self.until - long;
            self.count += 1;
        }
        /* one drawn just as the round is over is never seen and does not count */
        if self.show > self.begun + 1. {
            self.done = self.pick + 1;
        }
        self.pick
    }
    pub fn rests(&self) -> bool {
        self.lull > 0.
    }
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
                last: self.last,
                done: self.done,
                lull: self.lull,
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
        let own = b.repertoire(); /* the one on a thread has dances of her own */
        let now = match mode {
            6 | 8 if !own.is_empty() => self.draw(own),
            6 => self.draw(&[0, 1, 6, 3, 0, 5, 2, 9, 7, 4]),
            7 => 9,
            8 => self.draw(&[1, 5, 3, 6, 2, 7, 4]),
            9 => 8,
            10..=17 => mode - 10,
            21..=23 => mode - 11,
            _ => -1,
        };
        let now = if own.is_empty() && now >= 10 { 0 } else { now };
        self.lull -= dt;
        if self.last > 0 && self.last != now + 1 {
            self.lull = 2.;
        }
        self.last = now + 1;
        let now = if self.lull > 0. { -1 } else { now };
        b.dance(now == 0);
        b.shake(now == 9);
        b.meme(if (1..9).contains(&now) || now >= 10 {
            now
        } else {
            0
        }); /* 0 figures, 1-7 memes, 9 shaking; the mode 9 is for the living one: it plays dead */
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
                /* the huntsman does not creep: it freezes with its face to the mouse, and once that stands still, covers half the screen in one dash */
                let ambush = b.ambushes();
                b.rush(if ambush { 1. } else { 0.15 });
                if self.wait > 0. || near < 1.9 {
                    return None;
                }
                let pounce = self.still > if ambush { 0.6 } else { 1.2 }
                    && near < if ambush { 14. } else { 4.6 };
                if ambush && !pounce && near < 14. {
                    return None;
                }
                if !pounce && !b.calm() && self.sent.map_or(false, |q| far(q, mouse) < 70.) {
                    return None;
                }
                /* after a mouse that hardly moved the place it wants is a step away: it waits until that is worth a walk, not a hop of its own length every time. The jumper hops, that is its way */
                let side = if s.world(mouse.0, mouse.1)?.0 > s.world_of(b).0 {
                    -1.
                } else {
                    1.
                };
                if !pounce
                    && b.tiny() != 2
                    && s.world(mouse.0 + side * s.unit * 1.45, mouse.1)
                        .map_or(false, |p| (p - s.world_of(b)).flat().len() < 0.6 * b.span())
                {
                    /* a mouse within its reach: it does not merely wait there, it rears at it now and then */
                    if near < 5. && self.wait <= 0. {
                        self.wait = 5.;
                        b.caught();
                    }
                    return None;
                }
                self.leap = pounce;
                self.sent = Some(mouse);
                self.wait = 0.6;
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
                if near < 5. {
                    b.bolt(((5. - near) / 2.4).min(1.));
                }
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
pub const BORN: [[f32; 4]; 8] = [
    [0.70, 0.25, 0.25, 0.35],
    [0.25, 0.90, 0.30, 0.30],
    [0.0, 0.30, 0.35, 0.40],
    [0.05, 0.50, 0.90, 0.20],
    [0.95, 0.20, 0.60, 0.20],
    [0.45, 0.65, 0.20, 0.35],
    [0.0, 1.0, 0.0, 0.2],
    [0.0, 0.6, 0.2, 0.8],
];
