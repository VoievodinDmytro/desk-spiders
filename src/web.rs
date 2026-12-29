// The cobweb of the widow in an upper corner of the screen. She walks every thread herself and the silk runs out behind her; a fly in it makes it tremble, a quick mouse tears it, and she comes to mend it.
use crate::beast::Animal;
use crate::math::*;
use crate::stage::Stage;
type P = (f32, f32);
const FONT: &[u8] = include_bytes!("../data/font4.bin");
/// laid: seconds since she fastened it, below zero = not there; cut: seconds since it was torn; straight: how it hung when she let it go
struct Thread {
    line: Vec<P>,
    laid: f32,
    cut: f32,
    straight: (P, P),
    /** 1 whole, 0 breaks; it comes back by itself */
    hold: f32,
    /** seconds until the next blow counts, so that one sweep is one blow */
    numb: f32,
}
pub struct Web {
    /** how near the mouse has to pass to catch a thread */
    reach: f32,
    /** how much of the little one's patch is there yet */
    pub grown: f32,
    /** the thread the little one is pulling at, and how far */
    pub pull: (usize, f32),
    /** of the sheet, torn since it was last asked */
    pub lost: f32,
    /** the little one's: a dense patch with a funnel, nobody spins or tears it */
    pub patch: bool,
    pub w: usize,
    pub h: usize,
    pub right: bool,
    /** in a corner at the bottom */
    pub low: bool,
    /** the height where the taskbar begins */
    pub floor: f32,
    /** too little is left: she goes to another corner */
    pub leaves: bool,
    threads: Vec<Thread>,
    t: f32,
    pub shake: f32,
    was: P,
    wide: f32,
    /** the thread at work, does she lay it from its end, is she already on it */
    work: Option<(usize, bool, bool)>,
    hand: P,
    drawn: P,
    sent: f32,
    stuck: (P, f32),
    left: i32,
    rest: f32,
    called: bool,
    old: Vec<f32>,
    /** the strings of the harp, two for each claw */
    strings: Vec<Str>,
    pub again: bool,
    /** she shakes the silk: from where on it, how far in pixels, how long ago */
    quake: (P, f32, f32),
    /** the torn thread she is at work on */
    hole: Option<usize>,
    trip: f32,
    out: f32,
    next: f32,
    stroll: f32,
}
/// a place on a thread that a claw plays: how far it is drawn, and how it still rings after it was let go
struct Str {
    thread: usize,
    along: f32,
    at: P,
    n: P,
    pull: f32,
    amp: f32,
    since: f32,
    off: f32,
}
/// a thread drawn aside at one place; both its ends stay where they are fastened
fn bent(line: &[P], g: f32, off: P) -> Vec<P> {
    let mut at = vec![0.];
    for s in line.windows(2) {
        at.push(at[at.len() - 1] + far(s[0], s[1]));
    }
    let all = at[at.len() - 1];
    let (lo, hi) = ((g - 70.).max(0.), (g + 70.).min(all));
    let mut marks = at.clone();
    marks.extend([lo, g, hi]);
    marks.sort_by(|a, b| a.total_cmp(b));
    marks
        .iter()
        .map(|&m| {
            let k = at
                .windows(2)
                .position(|w| m <= w[1])
                .unwrap_or(line.len() - 2);
            let q = (m - at[k]) / (at[k + 1] - at[k]).max(1e-3);
            let (a, b) = (line[k], line[k + 1]);
            let w = if m <= lo || m >= hi {
                0.
            } else if m < g {
                (m - lo) / (g - lo)
            } else {
                (hi - m) / (hi - g)
            };
            (
                a.0 + (b.0 - a.0) * q + off.0 * w,
                a.1 + (b.1 - a.1) * q + off.1 * w,
            )
        })
        .collect()
}
fn far(a: P, b: P) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}
fn off(p: P, a: P, b: P) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let k = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy).max(1e-3)).clamp(0., 1.);
    far(p, (a.0 + dx * k, a.1 + dy * k))
}
impl Web {
    /// `old`: it was spun long ago, all threads are there at once
    pub fn new(
        seed: u64,
        whole: (i32, i32),
        (right, low): (bool, bool),
        floor: f32,
        old: bool,
    ) -> Web {
        let mut d = Dice(seed | 1);
        let (w, h) = (
            (whole.0 as f32 * 0.25 / 4.) as usize * 4,
            (whole.1 as f32 * 0.40 / 8.) as usize * 8,
        );
        let (fw, fh) = (w as f32 - 8., h as f32 - 8.);
        let mut threads: Vec<Thread> = vec![];
        let new = |line: Vec<P>| Thread {
            straight: (line[0], line[line.len() - 1]),
            line,
            laid: if old { 9. } else { -1. },
            cut: -1.,
            hold: 1.,
            numb: 0.,
        };
        // from the upper edge to the side one, sagging to the corner; then threads across; then a few that go anywhere, for the widow is not a tidy weaver
        let n = 9;
        for i in 0..n {
            let u = 0.20 + 0.80 * (i as f32 / (n - 1) as f32).powf(0.9);
            let (a, b) = (
                ((u + d.from(-0.03, 0.02)).min(1.) * fw, 0.),
                (0., (u + d.from(-0.03, 0.02)).min(1.) * fh),
            );
            let c = (fw * u * d.from(0.36, 0.46), fh * u * d.from(0.36, 0.46));
            let line = (0..=12)
                .map(|k| {
                    let q = k as f32 / 12.;
                    let (x, y, z) = ((1. - q) * (1. - q), 2. * q * (1. - q), q * q);
                    (a.0 * x + c.0 * y + b.0 * z, a.1 * x + c.1 * y + b.1 * z)
                })
                .collect();
            threads.push(new(line));
        }
        for r in 0..7 {
            let q = (r as f32 + d.from(0.3, 0.9)) / 7.5;
            let mut line = vec![(0., 0.)];
            for i in 0..n {
                let l = &threads[i].line;
                let at = (q + d.from(-0.03, 0.03)).clamp(0., 1.) * 12.;
                let k = (at as usize).min(11);
                let f = at - k as f32;
                line.push((
                    l[k].0 + (l[k + 1].0 - l[k].0) * f,
                    l[k].1 + (l[k + 1].1 - l[k].1) * f,
                ));
            }
            threads.push(new(line));
        }
        for _ in 0..11 {
            let mut end = || {
                let l = &threads[d.0 as usize % n].line;
                d.one();
                let k = (d.one() * 12.) as usize;
                l[k]
            };
            let (a, b) = (end(), end());
            if far(a, b) > 40. && far(a, b) < 260. {
                let m = ((a.0 + b.0) / 2., (a.1 + b.1) / 2. + 7.);
                threads.push(new(vec![a, m, b]));
            }
        }
        Web {
            reach: 5.,
            grown: 1.,
            pull: (0, 0.),
            lost: 0.,
            patch: false,
            w,
            h,
            right,
            low,
            floor,
            leaves: false,
            threads,
            t: 0.,
            shake: 0.,
            was: (-1., -1.),
            wide: whole.0 as f32,
            work: None,
            hand: (0., 0.),
            drawn: (-9., -9.),
            sent: 0.,
            stuck: ((0., 0.), 0.),
            left: 12,
            rest: 0.,
            called: false,
            old: vec![0.; w * h],
            strings: vec![],
            again: true,
            quake: ((0., 0.), 0., 0.),
            hole: None,
            trip: 0.,
            out: 0.,
            next: 90.,
            stroll: 6.,
        }
    }
    /// the little house spider's: a sheet in the very corner, thickening into the mouth of a funnel; `span` is its width over the legs
    pub fn funnel(
        seed: u64,
        whole: (i32, i32),
        corner: (bool, bool),
        floor: f32,
        span: f32,
    ) -> Web {
        let mut q = Web::new(seed, whole, corner, floor, true);
        let mut d = Dice(seed.wrapping_mul(7919) | 1);
        let side = |k: f32, step: usize| (span * k) as usize / step * step;
        let (w, h) = (side(2.4, 4), side(2.1, 8));
        let (fw, fh) = (w as f32 - 6., h as f32 - 6.);
        let m = 0.55 * span;
        let thread = |line: Vec<P>| Thread {
            straight: (line[0], line[line.len() - 1]),
            line,
            laid: 9.,
            cut: -1.,
            hold: 1.,
            numb: 0.,
        };
        let mut threads = vec![];
        // a few threads out of the mouth, to the two walls and into the open
        let n = 11;
        for i in 0..n {
            let u = i as f32 / (n - 1) as f32;
            let a = -2.6 + 5.2 * u;
            let out = (0.62 + a * 0.62 + d.from(-0.08, 0.08)).clamp(-0.9, 2.5);
            let end = if i < 2 {
                (fw * d.from(0.6, 1.), 0.)
            } else if i >= n - 2 {
                (0., fh * d.from(0.6, 1.))
            } else {
                let r = span * d.from(0.9, 1.55);
                (m + out.cos() * r, m + out.sin() * r)
            };
            let end = (end.0.clamp(0., fw), end.1.clamp(0., fh));
            let from = (m + (end.0 - m) * 0.18, m + (end.1 - m) * 0.18);
            let sag = d.from(0., 7.);
            threads.push(thread(
                (0..=12)
                    .map(|k| {
                        let z = k as f32 / 12.;
                        let bow = sag * (z * std::f32::consts::PI).sin();
                        (
                            from.0 + (end.0 - from.0) * z + bow * 0.7,
                            from.1 + (end.1 - from.1) * z + bow * 0.7,
                        )
                    })
                    .collect(),
            ));
        }
        // a few across, only near the mouth: the edges stay sparse
        for r in 1..=3 {
            let q = [0.08, 0.22, 0.45][r - 1];
            let line: Vec<P> = (0..n)
                .map(|i| {
                    let l = &threads[i].line;
                    let at = ((q + d.from(-0.04, 0.04)).clamp(0., 1.) * 12.).round() as usize;
                    l[at.min(12)]
                })
                .collect();
            threads.push(thread(line));
        }
        // the funnel: rings that draw together towards the corner
        for r in 0..7 {
            let k = r as f32 / 6.;
            let (c, rad) = (m - span * 0.24 * (1. - k), span * (0.05 + 0.23 * k));
            threads.push(thread(
                (0..=14)
                    .map(|i| {
                        let a = i as f32 / 14. * std::f32::consts::TAU;
                        let z = rad * d.from(0.9, 1.1);
                        (c + a.cos() * z, c + a.sin() * z)
                    })
                    .collect(),
            ));
        }
        q.patch = true;
        // its threads are too fine to aim at: a hand that passes near by takes them along
        q.reach = (w as f32 * 0.2).max(24.);
        q.threads = threads;
        (q.w, q.h, q.old) = (w, h, vec![0.; w * h]);
        q
    }
    /// the small web is too fine for letters: they would fall apart into blots on a dark wall. Hair lines, fainter away from the corner, and the dark of the funnel's throat
    fn draw_patch(&self, out: &mut [u8]) -> (usize, usize, usize, usize) {
        let (w, h) = (self.w, self.h);
        let m = w as f32 * 0.55 / 2.4;
        let mut mask = vec![0f32; w * h];
        let spun = self.threads.len() as f32 * self.grown;
        for (n, t) in self.threads.iter().take(spun.ceil() as usize).enumerate() {
            // the last one is only as long as it has been paid out
            let laid = (spun - n as f32).min(1.) * (t.line.len() - 1) as f32;
            // a thread that is pulled at bows towards the mouth of the funnel
            let tug = if n == self.pull.0 { self.pull.1 } else { 0. };
            let bowed = |i: usize| {
                let p = t.line[i];
                let k = tug * (i as f32 / (t.line.len() - 1) as f32 * std::f32::consts::PI).sin();
                let d = far(p, (m, m)).max(1.);
                (p.0 + (m - p.0) / d * k, p.1 + (m - p.1) / d * k)
            };
            for i in 0..t.line.len() - 1 {
                if i as f32 >= laid {
                    break;
                }
                let part = (laid - i as f32).min(1.);
                let s = [bowed(i), bowed(i + 1)];
                let (a, b) = (
                    s[0],
                    (
                        s[0].0 + (s[1].0 - s[0].0) * part,
                        s[0].1 + (s[1].1 - s[0].1) * part,
                    ),
                );
                let (x0, x1) = (
                    (a.0.min(b.0) - 1.).max(0.) as usize,
                    ((a.0.max(b.0) + 2.).max(0.) as usize).min(w),
                );
                let (y0, y1) = (
                    (a.1.min(b.1) - 1.).max(0.) as usize,
                    ((a.1.max(b.1) + 2.).max(0.) as usize).min(h),
                );
                for y in y0..y1 {
                    for x in x0..x1 {
                        let v = (1.1 - off((x as f32 + 0.5, y as f32 + 0.5), a, b)).clamp(0., 1.);
                        mask[y * w + x] = mask[y * w + x].max(v);
                    }
                }
            }
        }
        for y in 0..h {
            for x in 0..w {
                let p = (x as f32 + 0.5, y as f32 + 0.5);
                let fade = (1.15 - far(p, (m, m)) / (w as f32 * 0.8)).clamp(0.25, 1.);
                let silk = mask[y * w + x] * fade * 0.8;
                // the throat: a soft dark spot between the mouth and the corner
                let dark = (1. - far(p, (m * 0.62, m * 0.62)) / (m * 0.62)).clamp(0., 1.)
                    * 0.65
                    * ((self.grown - 0.5) * 2.).clamp(0., 1.);
                // on a light wall pale silk is all but lost: a little dark under it, of the colour of a dark wall, where it cannot be seen
                let beside = if x > 0 && y > 0 {
                    mask[(y - 1) * w + x - 1]
                } else {
                    0.
                };
                let under = mask[y * w + x].max(beside * 0.55) * fade * (1. - silk);
                let line = silk + under;
                let alpha = line + dark * (1. - line);
                let o = ((if self.low { h - 1 - y } else { y }) * w
                    + if self.right { w - 1 - x } else { x })
                    * 4;
                for (q, col) in [178f32, 158., 146.].into_iter().enumerate() {
                    out[o + q] = (col * silk + [36f32, 32., 32.][q] * under) as u8;
                }
                out[o + 3] = (alpha * 255.) as u8;
            }
        }
        (0, 0, w, h)
    }
    /// where the little one sits: at the mouth of its funnel
    pub fn mouth(&self) -> P {
        let m = self.w as f32 * 0.55 / 2.4;
        self.flat((m, m))
    }
    fn flat(&self, p: P) -> P {
        (
            if self.right { self.wide - p.0 } else { p.0 },
            if self.low { self.floor - p.1 } else { p.1 },
        )
    }
    /// the left upper corner of its window
    pub fn at(&self) -> (i32, i32) {
        (
            if self.right {
                self.wide as i32 - self.w as i32
            } else {
                0
            },
            if self.low {
                self.floor as i32 - self.h as i32
            } else {
                0
            },
        )
    }
    /// where a fly gets stuck: the middle of the outer threads
    pub fn heart(&self) -> P {
        let l = &self.threads[8].line;
        let p = l[6];
        self.flat((p.0 - 8., p.1 - 6.))
    }
    /// two corners of the web in the world of the one that hangs
    pub fn area(&self, s: &Stage) -> Option<(V, V)> {
        if self.leaves || self.threads[..9].iter().filter(|t| t.laid >= 0.).count() < 7 {
            return None;
        }
        let (x, y) = self.at();
        let (a, b) = (
            s.world(x as f32, (y + self.h as i32) as f32)?,
            s.world((x + self.w as i32) as f32, y as f32)?,
        );
        Some((a, b))
    }
    /// some place in the web to sit, and whether a point is in it
    pub fn seat(&self, lot: f32) -> P {
        let l = &self.threads[(3. + lot * 5.) as usize].line;
        self.flat(l[3 + (lot * 37.) as usize % 7])
    }
    /// her home is the web: there she changes her seat now and then, and once in some minutes she lets herself down on a thread for a while
    pub fn home(&mut self, b: &dyn Animal, s: &Stage, click: Option<P>, lot: f32) -> Option<P> {
        let c = click?;
        if !b.hangs() || self.out > 0. {
            return Some(c);
        }
        if !self.ready() || b.away() {
            return None;
        }
        let me = s.pixel(s.world_of(b));
        if self.stroll > 0. || !self.holds(me, s.unit * 2.) {
            return None;
        }
        self.stroll = 9. + lot * 16.;
        if self.next < 0. && lot < 0.35 && self.ready() && !self.holds(c, 0.) {
            self.visit();
            return Some(c);
        }
        let to = self.seat(lot);
        if far(to, me) > s.unit * 1.6 {
            Some(to)
        } else {
            None
        }
    }
    /// she is called away: the web waits
    pub fn visit(&mut self) {
        self.out = 40.;
        self.next = 200.;
        self.work = None;
    }
    pub fn laid(&self) -> usize {
        self.threads.iter().filter(|t| t.laid >= 0.).count()
    }
    pub fn holds(&self, p: P, more: f32) -> bool {
        let q = self.flat(p);
        q.0 < self.w as f32 + more && q.1 < self.h as f32 + more
    }
    pub fn ready(&self) -> bool {
        self.threads[7].laid > 1.
            && self.threads[8].laid > 1.
            && self.threads.iter().filter(|t| t.laid > 0.).count() > 13
    }
    /// she fastens a thread at the nearer end, goes to the other one with the silk behind her, and so on; after a dozen she rests. Returns: busy, where to go
    pub fn weave(&mut self, b: &mut dyn Animal, s: &Stage, mouse: P, dt: f32) -> (bool, Option<P>) {
        // flight and a call come first; sleep only when the web is whole
        let want = crate::mind::WANT.load(std::sync::atomic::Ordering::Relaxed);
        if matches!(want, 2 | 8) || want == 3 && self.threads.iter().all(|t| t.laid >= 0.) {
            return (false, None);
        }
        self.called = true;
        self.rest -= dt;
        if b.hangs() && self.out > 0. {
            self.trip = 0.;
            return (false, None);
        }
        let body = s.pixel(s.world_of(b));
        if far(body, mouse) < 190. && far(self.was, mouse) / dt.max(1e-3) > 700. {
            self.rest = self.rest.max(2.5);
        }
        let out = b.hangs() && !self.holds(body, s.unit * 2.);
        if self.rest > 0. || self.threads.iter().all(|t| t.laid >= 0. || t.cut >= 0.) {
            if !out {
                self.work = None;
                self.trip = 0.;
                return (false, None);
            }
        }
        if out && b.away() {
            return (false, None);
        }
        if out && self.threads.iter().all(|t| t.laid >= 0. || t.cut >= 0.) {
            self.work = None;
            b.sleep(false);
            b.dance(false);
            b.shake(false);
            b.meme(0);
            b.stay(true);
            b.rush(2.2);
            self.trip -= dt;
            if self.trip <= 0. {
                self.trip = 12.;
                return (true, Some(self.heart()));
            }
            return (true, None);
        }
        self.trip = 0.;
        let me = self.flat(body);
        let tail = {
            let f = b.face();
            let k = s.world_of(b) - V(f.cos(), f.sin(), 0.) * if b.hangs() { 1.22 } else { 0.95 };
            self.flat(s.pixel(k))
        };
        let reach = s.unit * 1.32;
        if self.work.is_none() {
            let Some(i) = self.threads.iter().position(|t| t.laid < 0. && t.cut < 0.) else {
                return (false, None);
            };
            if self.left <= 0 {
                self.left = 12;
                self.rest = 5. + (self.t * 7.7) % 6.;
                return (false, None);
            }
            let l = &self.threads[i].line;
            let back = far(me, l[l.len() - 1]) < far(me, l[0]);
            self.work = Some((i, back, false));
            self.sent = -1.;
        }
        b.fear(None);
        b.sleep(false);
        b.dance(false);
        b.shake(false);
        b.meme(0);
        b.stay(true);
        b.rush(2.2);
        let (i, back, on) = self.work.unwrap();
        let l = &self.threads[i].line;
        let (from, to) = if back {
            (l[l.len() - 1], l[0])
        } else {
            (l[0], l[l.len() - 1])
        };
        let goal = if on { to } else { from }; /* the runner keeps its whole body on the screen and only its legs reach the edge; the eye looks from below, so the upper edge needs more */
        let goal = if b.hangs() {
            goal
        } else {
            (
                goal.0.max(s.unit * 2.3),
                goal.1.max(s.unit * if self.low { 1.8 } else { 2.7 }),
            )
        };
        let px = self.flat(goal);
        self.hand = tail;
        if far(me, self.stuck.0) > 5. {
            self.stuck = (me, 0.);
        } else {
            self.stuck.1 += dt;
        }
        let mut go = None;
        if self.sent < 0. {
            self.sent = 0.;
            self.stuck = (me, 0.);
            if far(me, goal) > reach || b.hangs() && i < 9 {
                if b.hangs() && (i < 9 || self.area(s).is_none()) {
                    if let (Some(g), Some(f)) = (s.world(px.0, px.1), s.world(0., self.floor)) {
                        b.rim(g, f.1);
                    }
                } else {
                    go = Some(px);
                }
            }
        }
        self.sent += dt;
        if far(me, goal) < reach.min(if on { reach } else { s.unit * 0.9 })
            && (far(me, goal) < s.unit * 0.5 || self.stuck.1 > 0.12)
            || self.stuck.1 > 0.9 && far(me, goal) < s.unit * 3.
            || self.sent > if b.hangs() { 40. } else { 14. }
        {
            self.sent = -1.;
            if !on {
                self.work = Some((i, back, true));
            } else {
                let t = &mut self.threads[i];
                t.laid = 0.;
                t.straight = if back { (tail, from) } else { (from, tail) };
                self.work = None;
                self.left -= 1;
            }
        }
        if self.stuck.1 > 2.5 {
            self.sent = -1.;
        }
        (true, go)
    }
    /// the one that plays the harp takes the threads nearest to its front claws; they are drawn aside with them and ring when let go
    pub fn harp(&mut self, b: &mut dyn Animal, s: &Stage, dt: f32) {
        {
            let l = &self.threads[5].line;
            let p = self.flat(l[l.len() / 2]);
            if let Some(w) = s.world(p.0, p.1) {
                b.harp_seat(w);
            }
        }
        let Some((rest, pulls)) = b.harp() else {
            if !self.strings.is_empty() {
                self.strings.clear();
                self.again = true;
            }
            return;
        };
        if self.strings.is_empty() {
            let body = self.flat(s.pixel(s.world_of(b)));
            let mut got: Vec<Str> = vec![];
            for i in 0..2 {
                let p = self.flat(s.seen(rest[i]));
                let mut near: Vec<(f32, Str)> = vec![];
                // any thread that is fastened
                for (t, th) in self
                    .threads
                    .iter()
                    .enumerate()
                    .filter(|(_, th)| th.laid >= 0.8)
                {
                    let all: f32 = th.line.windows(2).map(|s| far(s[0], s[1])).sum();
                    let mut gone = 0f32;
                    let mut best: Option<(f32, Str)> = None;
                    for seg in th.line.windows(2) {
                        let (a, c) = (seg[0], seg[1]);
                        let l = far(a, c);
                        if l < 0.1 {
                            continue;
                        }
                        let (dx, dy) = ((c.0 - a.0) / l, (c.1 - a.1) / l);
                        let q = ((p.0 - a.0) * dx + (p.1 - a.1) * dy).clamp(
                            (14. - gone).max(0.).min(l),
                            (all - 14. - gone).min(l).max(0.),
                        );
                        let at = (a.0 + dx * q, a.1 + dy * q);
                        let d = far(p, at);
                        let side = if -dy * (body.0 - at.0) + dx * (body.1 - at.1) < 0. {
                            -1.
                        } else {
                            1.
                        };
                        if best.as_ref().map_or(true, |b| d < b.0) {
                            best = Some((
                                d,
                                Str {
                                    thread: t,
                                    along: gone + q,
                                    at,
                                    n: (-dy * side, dx * side),
                                    pull: 0.,
                                    amp: 0.,
                                    since: 0.,
                                    off: 0.,
                                },
                            ));
                        }
                        gone += l;
                    }
                    if let Some(x) = best {
                        if x.0 < s.unit {
                            near.push(x);
                        }
                    }
                }
                near.sort_by(|a, b| a.0.total_cmp(&b.0));
                near.retain(|x| got.iter().all(|g| g.thread != x.1.thread));
                let mut mine = near.into_iter().map(|x| x.1);
                let Some(first) = mine.next() else { return };
                let second = mine.next().unwrap_or(Str { ..first });
                got.push(first);
                got.push(second);
            }
            self.strings = got;
        }
        let mut silk = [[(V(0., 0., 0.), V(0., 0., 0.)); 2]; 2];
        for (k, x) in self.strings.iter_mut().enumerate() {
            let (i, j) = (k / 2, k % 2);
            let was = x.off;
            let pull = if pulls[i].1 == j {
                pulls[i].0 * s.unit
            } else {
                0.
            };
            if pull > 0. {
                x.pull = pull;
                x.off = pull;
                x.amp = 0.;
            } else {
                if x.pull > 0. {
                    x.amp = x.pull * 0.45;
                    x.since = 0.;
                    x.pull = 0.;
                } else {
                    x.since += dt;
                }
                let a = x.amp * (-3.5 * x.since).exp();
                x.off = if a < 0.3 {
                    0.
                } else {
                    -a * (x.since * 10. * std::f32::consts::TAU).cos()
                };
            }
            if (x.off - was).abs() > 0.2 || x.off == 0. && was != 0. {
                self.again = true;
            }
        }
        for k in 0..4 {
            let x = &self.strings[k];
            let (at, n) = (x.at, x.n);
            let z = rest[k / 2].2;
            silk[k / 2][k % 2] = (
                s.under(self.flat(at), z),
                V(
                    if self.right { -n.0 } else { n.0 },
                    if self.low { n.1 } else { -n.1 },
                    0.,
                ),
            );
        }
        b.strung(silk);
    }
    /// she shakes the silk, or looks for a thread to mend
    pub fn quiver(&mut self, b: &mut dyn Animal, s: &Stage, dt: f32) {
        let (from, amp, age) = self.quake;
        let (drive, level) = (b.tremor() * 0.26 * s.unit, amp * (-2.8 * (age + dt)).exp());
        if drive > level && drive > 0.6 {
            self.quake = (self.flat(s.pixel(s.world_of(b))), drive.min(11.), 0.);
        } else if level > 0.6 {
            self.quake = (from, amp, age + dt);
        } else if amp > 0. {
            self.quake.1 = 0.;
            self.again = true;
        }
        if let Some((front, z)) = b.mend_from() {
            // a torn thread within reach comes first, else the nearest whole one
            let p = self.flat(s.seen(front));
            let mut best: Option<(f32, P, usize)> = None;
            for (i, t) in self.threads.iter().enumerate() {
                for seg in t.line.windows(2) {
                    let (a, c) = (seg[0], seg[1]);
                    let (dx, dy) = (c.0 - a.0, c.1 - a.1);
                    let q = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy).max(1e-3))
                        .clamp(0., 1.);
                    let at = (a.0 + dx * q, a.1 + dy * q);
                    let d = far(p, at) - if t.laid < 0. { 2.0 * s.unit } else { 0. };
                    if best.map_or(true, |x| d < x.0) {
                        best = Some((d, at, i));
                    }
                }
            }
            if let Some((_, at, i)) = best {
                if far(p, at) < 2.5 * s.unit {
                    b.mend_to(s.under(self.flat(at), z));
                    self.hole = if self.threads[i].laid < 0. {
                        Some(i)
                    } else {
                        None
                    };
                }
            }
        }
        if b.mended() {
            if let Some(i) = self.hole.take() {
                let t = &mut self.threads[i];
                if t.laid < 0. {
                    (t.laid, t.cut, t.hold) = (0., -1., 1.);
                    self.again = true;
                }
            }
        }
    }
    /// tells whether it has to be drawn again
    pub fn step(&mut self, mouse: P, struggle: bool, dt: f32) -> bool {
        self.out -= dt;
        self.next -= dt;
        self.stroll -= dt;
        self.t += dt;
        if !self.called {
            self.work = None;
        }
        self.called = false;
        self.shake +=
            (if struggle { 1. } else { 0. } - self.shake) * ez(dt, if struggle { 9. } else { 1.6 });
        if self.shake < 0.02 {
            self.shake = 0.;
        }
        let (a, b) = (self.flat(self.was), self.flat(mouse));
        let first = self.was.0 < 0.;
        self.was = mouse;
        let mut hit = false;
        let had = self.threads.iter().filter(|t| t.laid >= 0.).count();
        // of the little one's sheet only what is spun can be caught
        let spun = if self.patch {
            (self.threads.len() as f32 * self.grown).ceil() as usize
        } else {
            usize::MAX
        };
        let mut news = std::mem::take(&mut self.again);
        let swift = far(a, b) / dt.max(1e-3);
        let (reach, least) = (self.reach, if self.patch { 1300. } else { 1500. });
        let n_ = if self.patch {
            (far(a, b) / (reach * 0.7)).ceil().clamp(8., 200.) as i32
        } else {
            8
        };
        let edge = if self.patch { reach } else { 0. };
        if !first
            && swift > least
            && b.0.min(a.0) < self.w as f32 + edge
            && b.1.min(a.1) < self.h as f32 + edge
        {
            for (n, t) in self.threads.iter_mut().enumerate() {
                if t.laid < 0. || n >= spun {
                    continue;
                }
                if (0..=n_).any(|k| {
                    let q = k as f32 / n_ as f32;
                    let p = (a.0 + (b.0 - a.0) * q, a.1 + (b.1 - a.1) * q);
                    t.line.windows(2).any(|s| off(p, s[0], s[1]) < reach)
                }) {
                    self.shake = self.shake.max(0.8); /* silk is tough: one sweep only stretches it, three or so in a row break it, two at full swing */
                    if t.numb <= 0. {
                        t.hold -= if self.patch {
                            0.4
                        } else {
                            (swift / 12000.).clamp(0.22, 0.5)
                        };
                        t.numb = 0.15;
                    }
                    if t.hold <= 0. {
                        t.laid = -1.;
                        t.cut = 0.;
                        t.hold = 1.;
                        hit = true;
                    }
                }
            }
            if hit && self.patch {
                self.mend(spun);
            }
            if hit && !self.patch {
                self.rest = self.rest.max(3.);
                let left = self.threads.iter().filter(|t| t.laid >= 0.).count();
                if had > 5 && left < 6 {
                    self.tear();
                }
            }
        }
        for t in &mut self.threads {
            t.numb -= dt;
            t.hold = (t.hold + dt * 0.08).min(1.);
            if t.cut >= 0. {
                t.cut += dt;
                if t.cut > 0.6 {
                    t.cut = -1.;
                }
                news = true;
            }
            if t.laid >= 0. && t.laid < 9. {
                news |= t.laid < 0.8;
                t.laid += dt;
            }
        }
        let hand = if self.work.map_or(false, |w| w.2) {
            self.hand
        } else {
            (-9., -9.)
        };
        if far(hand, self.drawn) > 1.5 {
            self.drawn = hand;
            news = true;
        }
        hit || news || self.shake > 0. || self.quake.1 > 0.
    }
    /// a place on the screen far out on one of the threads
    pub fn strand(&self, n: usize) -> P {
        let line = &self.threads[n % self.threads.len()].line;
        self.flat(line[(line.len() - 1) * 3 / 5])
    }
    /// where on the screen the thread that is being spun ends just now
    pub fn tip(&self) -> P {
        let k = self.threads.len() as f32 * self.grown.min(0.9999);
        let line = &self.threads[(k as usize).min(self.threads.len() - 1)].line;
        let at = k.fract() * (line.len() - 1) as f32;
        let (i, f) = ((at as usize).min(line.len() - 2), at.fract());
        self.flat((
            line[i].0 + (line[i + 1].0 - line[i].0) * f,
            line[i].1 + (line[i + 1].1 - line[i].1) * f,
        ))
    }
    /// the torn threads of the sheet go to the back of the line: they are the next to be spun again, and nothing else is lost
    fn mend(&mut self, spun: usize) {
        let all = self.threads.len();
        let (mut kept, mut gone) = (Vec::with_capacity(all), vec![]);
        for (n, mut t) in std::mem::take(&mut self.threads).into_iter().enumerate() {
            if t.laid < 0. {
                (t.laid, t.cut, t.hold) = (9., -1., 1.);
                if n < spun {
                    gone.push(t);
                    continue;
                }
            }
            kept.push(t);
        }
        let loss = (gone.len() as f32 / all as f32).min(self.grown);
        let at = spun.min(all).saturating_sub(gone.len());
        kept.splice(at..at, gone);
        self.threads = kept;
        self.grown -= loss;
        self.lost += loss;
        self.again = true;
    }
    pub fn tear(&mut self) {
        if self.patch {
            self.lost += self.grown;
            self.grown = 0.;
            self.again = true;
            return;
        }
        for t in &mut self.threads {
            if t.laid >= 0. {
                t.laid = -1.;
                t.cut = 0.;
            }
        }
        self.work = None;
        self.left = 12;
        self.rest = 1.2;
        self.leaves = true;
    }
    /// all has fallen down, time to begin anew elsewhere
    pub fn over(&self) -> bool {
        self.leaves && self.threads.iter().all(|t| t.cut < 0.)
    }
    /// gives the rectangle of the picture that has changed: left, top, right, bottom
    pub fn draw(&mut self, out: &mut [u8]) -> (usize, usize, usize, usize) {
        if self.patch {
            return self.draw_patch(out);
        }
        thread_local! { static SPARE: std::cell::Cell<Vec<f32>> = Default::default(); }
        let (w, h) = (self.w, self.h);
        let mut mask = SPARE.take();
        mask.clear();
        mask.resize(w * h, 0.);
        let mut new = (w, h, 0, 0);
        let c = {
            let p = self.threads[8].line[6];
            p
        };
        for (i, t) in self.threads.iter().enumerate() {
            let live = self.work.filter(|w| w.0 == i && w.2);
            if t.laid < 0. && t.cut < 0. && live.is_none() {
                continue;
            }
            // silk hangs straight behind her; when she fastens it, it falls into its place
            let line: Vec<P> = if let Some((_, back, _)) = live {
                vec![
                    if back {
                        t.line[t.line.len() - 1]
                    } else {
                        t.line[0]
                    },
                    self.drawn,
                ]
            } else if t.laid >= 0. && t.laid < 0.8 {
                let q = t.laid / 0.8;
                let q = 1. - (1. - q).powi(3) * (q * 9.).cos();
                let n = (t.line.len() - 1) as f32;
                let (a, b) = t.straight;
                t.line
                    .iter()
                    .enumerate()
                    .map(|(k, p)| {
                        let u = k as f32 / n;
                        let z = (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u);
                        (z.0 + (p.0 - z.0) * q, z.1 + (p.1 - z.1) * q)
                    })
                    .collect()
            } else {
                t.line.clone()
            };
            let plain = line.clone();
            let line = self
                .strings
                .iter()
                .filter(|x| x.thread == i && x.off != 0.)
                .fold(line, |l, x| {
                    bent(&l, x.along, (x.n.0 * x.off, x.n.1 * x.off))
                });
            let sway = |p: P| {
                let k = self.shake * 3.2 * (-far(p, c) / 190.).exp();
                let s = (self.t * 47. + p.0 * 0.05 + i as f32).sin() * k;
                (p.0 + s, p.1 + s * 0.8)
            }; // a wave runs out from under her; what is tied to the edges of the screen stands still
            let line = if self.quake.1 > 0. {
                let (from, amp, age) = self.quake;
                let level = amp * (-2.8 * age).exp();
                let mut fine = vec![line[0]];
                for s in line.windows(2) {
                    let n = (far(s[0], s[1]) / 7.).ceil().max(1.) as usize;
                    for k in 1..=n {
                        let q = k as f32 / n as f32;
                        fine.push((
                            s[0].0 + (s[1].0 - s[0].0) * q,
                            s[0].1 + (s[1].1 - s[0].1) * q,
                        ));
                    }
                }
                fine.iter()
                    .map(|&p| {
                        let d = far(p, from).max(1.);
                        let (rx, ry) = ((p.0 - from.0) / d, (p.1 - from.1) / d);
                        let k = level
                            * (-d / 170.).exp()
                            * (p.0.min(p.1) / 70.).clamp(0., 1.)
                            * (d / 25.).min(1.)
                            * (self.t * 32. - d * 0.065).sin();
                        (
                            p.0 + (0.5 * rx - 0.85 * ry) * k,
                            p.1 + (0.5 * ry + 0.85 * rx) * k,
                        )
                    })
                    .collect()
            } else {
                line
            };
            let all: f32 = line.windows(2).map(|s| far(s[0], s[1])).sum();
            let half = if t.cut >= 0. {
                all * 0.5 * (1. - t.cut / 0.6).max(0.).powi(2)
            } else {
                all
            };
            let glow = if i < 9 {
                0.95
            } else if i < 16 {
                0.85
            } else {
                0.6
            };
            let mut gone = 0.;
            for s in line.windows(2) {
                let l = far(s[0], s[1]);
                if l < 0.1 {
                    continue;
                }
                let (g0, g1) = (gone, gone + l);
                gone = g1;
                for (u, v) in [(g0, g1.min(half)), (g0.max(all - half), g1)] {
                    if v <= u || half >= all && u > g0 {
                        continue;
                    }
                    let at = |g: f32| {
                        let q = (g - g0) / l;
                        sway((
                            s[0].0 + (s[1].0 - s[0].0) * q,
                            s[0].1 + (s[1].1 - s[0].1) * q,
                        ))
                    };
                    let (a, b) = (at(u), at(v));
                    let (x0, x1, y0, y1) = (
                        (a.0.min(b.0) - 1.5).max(0.) as usize,
                        ((a.0.max(b.0) + 2.5).max(0.) as usize).min(w),
                        (a.1.min(b.1) - 1.5).max(0.) as usize,
                        ((a.1.max(b.1) + 2.5).max(0.) as usize).min(h),
                    );
                    for y in y0..y1 {
                        for x in x0..x1 {
                            let d = off((x as f32 + 0.5, y as f32 + 0.5), a, b);
                            let v = (1.25 - d).clamp(0., 1.) * glow;
                            let m = &mut mask[y * w + x];
                            if v > *m {
                                *m = v;
                            }
                        }
                    }
                }
            }
            // glue: small drops on the outer threads; a drawn string carries its own along
            if t.laid > 0.8 && i < 9 && i > 3 && !self.patch {
                let mut gone = 0f32;
                let total: f32 = plain.windows(2).map(|s| far(s[0], s[1])).sum();
                for s in plain.windows(2) {
                    let g = gone;
                    gone += far(s[0], s[1]);
                    if (i * 7 + (s[0].0 as usize)) % 3 != 0 {
                        continue;
                    }
                    let mut p = s[0];
                    for x in self.strings.iter().filter(|x| x.thread == i) {
                        let (lo, hi) = ((x.along - 70.).max(0.), (x.along + 70.).min(total));
                        let k = if g <= lo || g >= hi {
                            0.
                        } else if g < x.along {
                            (g - lo) / (x.along - lo)
                        } else {
                            (hi - g) / (hi - x.along)
                        };
                        p = (p.0 + x.n.0 * x.off * k, p.1 + x.n.1 * x.off * k);
                    }
                    let a = sway(p);
                    for (x, y) in [(0, 0), (1, 0), (0, 1), (1, 1), (0, 2)] {
                        let (px, py) = (a.0 as usize + x, a.1 as usize + y);
                        if px < w && py < h {
                            mask[py * w + px] = 1.6;
                        }
                    }
                }
            }
        }
        for cy in 0..h / 8 {
            for cx in 0..w / 4 {
                if (0..8).all(|r| {
                    let y = cy * 8 + r;
                    let o = (if self.low { h - 1 - y } else { y }) * w
                        + if self.right { w - 4 - cx * 4 } else { cx * 4 };
                    mask[o..o + 4] == self.old[o..o + 4]
                }) {
                    continue;
                }
                new = (
                    new.0.min(cx * 4),
                    new.1.min(cy * 8),
                    new.2.max(cx * 4 + 4),
                    new.3.max(cy * 8 + 8),
                );
                for r in 0..8 {
                    let o = ((cy * 8 + r) * w + cx * 4) * 4;
                    out[o..o + 16].fill(0);
                }
                let mut m = [0f32; 32];
                let mut sum = 0.;
                let mut top = 0f32;
                for i in 0..32 {
                    let x = cx * 4 + i % 4;
                    let x = if self.right { w - 1 - x } else { x };
                    let y = cy * 8 + i / 4;
                    let y = if self.low { h - 1 - y } else { y };
                    let v = mask[y * w + x];
                    m[i] = v;
                    sum += v;
                    top = top.max(v);
                }
                if sum < 1.1 {
                    continue;
                }
                let mut best = (0f32, 0usize, 0f32);
                for g in 1..95 {
                    let f = &FONT[g * 32..g * 32 + 32];
                    let (mut d, mut p) = (0f32, 0f32);
                    for i in 0..32 {
                        let q = f[i] as f32 / 255.;
                        d += q * m[i];
                        p += q * q;
                    }
                    if p > 0. && d * d / p > best.0 {
                        best = (d * d / p, g, d / p);
                    }
                }
                // silver with a thin film of colour, as silk has in the light
                let ph = (cx as f32 * 0.21 + cy as f32 * 0.43 + self.t * 0.0).sin();
                let col = if top > 1.2 {
                    [255., 250., 235.]
                } else {
                    [196. + 34. * ph, 206., 226. - 22. * ph]
                };
                let k = (best.2 * 1.25).clamp(0.35, 1.);
                let fade = 1.
                    - 0.45
                        * ((cx * 4) as f32 / w as f32).max((cy * 8) as f32 / h as f32)
                        * if self.right { 0. } else { 1. };
                let f = &FONT[best.1 * 32..best.1 * 32 + 32];
                for i in 0..32 {
                    let g = f[i] as f32 / 255. * k * fade.max(0.6) * 0.92;
                    let under = (m[i] * 0.30).min(0.34);
                    let a = g + under * (1. - g);
                    let o = ((cy * 8 + i / 4) * w + cx * 4 + i % 4) * 4;
                    for q in 0..3 {
                        out[o + q] = (col[2 - q] * g).min(255. * a) as u8;
                    }
                    out[o + 3] = (a * 255.) as u8;
                }
            }
        }
        SPARE.set(std::mem::replace(&mut self.old, mask));
        new
    }
}
/// which web the chosen kind has: none, `Some(true)` the little one's patch, `Some(false)` a widow's cobweb. `living`: in the real program, not a check;
/// `harp`: the one on a thread plays it; `off`: switched off in the settings
pub fn wanted(kind: i32, living: bool, harp: bool, off: bool) -> Option<bool> {
    let little = kind == crate::house::KIND;
    if off {
        None
    } else if little {
        Some(true)
    } else if (living || kind == 2 && harp) && (kind == 1 || kind == 2) {
        Some(false)
    } else {
        None
    }
}
/// takes away a web that is of the wrong sort, or a patch spun for another size; `span`: the little one's width over the legs
pub fn drop_wrong(web: &mut Option<Web>, patch: bool, span: f32) {
    if web.as_ref().map_or(false, |q| {
        q.patch != patch || patch && q.w != (span * 2.4) as usize / 4 * 4
    }) {
        *web = None;
    }
}
/// where the little one's home is, if the web at hand is its own
pub fn den(web: &Option<Web>) -> Option<P> {
    web.as_ref().filter(|q| q.patch).map(|q| q.mouth())
}
#[test]
fn every_kind_gets_its_own_web() {
    let (whole, span) = ((1920, 1080), 79.);
    let mut web: Option<Web> = None;
    // one pass of the program's loop: the kind chosen now, is the web switched off, the corner drawn by lot
    let frame = |web: &mut Option<Web>, kind: i32, off: bool, c: i32, span: f32| match wanted(
        kind, true, false, off,
    ) {
        Some(patch) => {
            drop_wrong(web, patch, span);
            let corner = (c & 1 == 1, c & 2 == 2);
            if web.is_none() {
                *web = Some(if patch {
                    Web::funnel(7, whole, corner, 1040., span)
                } else {
                    Web::new(7, whole, corner, 1040., false)
                });
            }
        }
        None => *web = None,
    };
    for (kind, patch) in [
        (1, Some(false)),
        (6, Some(true)),
        (2, Some(false)),
        (6, Some(true)),
        (0, None),
        (6, Some(true)),
        (1, Some(false)),
        (3, None),
        (4, None),
        (5, None),
        (6, Some(true)),
    ] {
        frame(&mut web, kind, false, 1, span);
        assert_eq!(web.as_ref().map(|q| q.patch), patch, "kind {kind}");
        assert_eq!(den(&web).is_some(), patch == Some(true), "kind {kind}");
    }
    // switched off and on again
    frame(&mut web, 6, true, 1, span);
    assert!(web.is_none() && den(&web).is_none());
    frame(&mut web, 6, false, 1, span);
    assert!(den(&web).is_some());
    // every corner: the mouth is where the little one can sit, near its own corner
    for c in 0..4 {
        web = None;
        frame(&mut web, 6, false, c, span);
        let (x, y) = den(&web).unwrap();
        let corner = ((c & 1) as f32 * 1920., if c & 2 == 2 { 1040. } else { 0. });
        assert!(
            (x - corner.0).abs() >= 0.45 * span
                && (x - corner.0).abs() < 0.7 * span
                && (y - corner.1).abs() >= 0.45 * span
                && (y - corner.1).abs() < 0.7 * span,
            "corner {c}: {x} {y}"
        );
    }
    // another size of the slider: spun again
    let was = web.as_ref().unwrap().w;
    frame(&mut web, 6, false, 0, 130.);
    assert!(web.as_ref().unwrap().w > was);
}
/// how much the mouse moves near every corner (left, right, lower left, lower right): a widow lives where nobody disturbs her
#[derive(Default)]
pub struct Quiet {
    stir: [f32; 4],
    was: Option<P>,
}
impl Quiet {
    pub fn step(&mut self, m: P, whole: (i32, i32), dt: f32) {
        let go = self.was.map_or(0., |w| far(w, m).min(300.));
        self.was = Some(m);
        for (i, s) in self.stir.iter_mut().enumerate() {
            let c = (
                (i & 1) as f32 * whole.0 as f32,
                (i >> 1) as f32 * whole.1 as f32,
            );
            *s = (*s + go * (-far(m, c) / (whole.1 as f32 * 0.45)).exp()) * (-dt / 900.).exp();
        }
    }
    /// the quietest of the first n corners but not the one she has just left; corners much alike are drawn by lot
    pub fn choose(&self, n: usize, last: i32, lot: f32) -> i32 {
        let ok: Vec<usize> = (0..n).filter(|i| *i as i32 != last).collect();
        let least = ok.iter().map(|i| self.stir[*i]).fold(f32::MAX, f32::min);
        let ok: Vec<usize> = ok
            .into_iter()
            .filter(|i| self.stir[*i] <= least * 1.3 + 150.)
            .collect();
        ok[((lot * ok.len() as f32) as usize).min(ok.len() - 1)] as i32
    }
}
#[test]
fn she_takes_the_quiet_corner() {
    let mut q = Quiet::default();
    for i in 0..600 {
        let m = ((i * 37 % 500) as f32, (i * 23 % 300) as f32);
        q.step(m, (1920, 1080), 0.016);
    }
    for l in 0..10 {
        let lot = l as f32 / 10.;
        assert_eq!(q.choose(2, -1, lot), 1);
        assert!(q.choose(4, 3, lot) != 0 && q.choose(4, 3, lot) != 3);
        assert_eq!(q.choose(2, 1, lot), 0);
    }
}
/// ten minutes of her life with an invented mouse: how often she changes between the web and the thread, and why
pub fn life(b: &mut dyn Animal, s: &mut Stage, own: i32) {
    let whole = (1920, 1080);
    let mut q = Web::new(5, whole, (false, std::env::var("LOW").is_ok()), 1040., true);
    let mut m = crate::mind::Mind::new(9);
    let mut d = Dice(77);
    let dt = 1. / 30.;
    let mut was = String::new();
    let (mut n, mut hung) = (0, 0f32);
    let mut why = String::new();
    let mut held = false;
    let mut hist: Vec<String> = vec![];
    for i in 0..18000 {
        let t = i as f32 * dt;
        let on = (t / 20.) as i32 % 3 == 0;
        let k = if on { t } else { (t / 20.).floor() * 20. };
        let at = (
            960. + 700. * (k * 0.5).sin(),
            560. + 330. * (k * 0.83).cos(),
        );
        s.camera();
        m.busy = held;
        let click = m.step(2, 15, own, b, s, at, whole, None, dt);
        b.nest(q.area(s));
        let mut c = q.home(b, s, click, d.one());
        if click.is_some() {
            why = format!(
                "mind {:?} -> {:?}",
                click.map(|p| (p.0 as i32, p.1 as i32)),
                c.map(|p| (p.0 as i32, p.1 as i32))
            );
        }
        let (busy, go) = q.weave(b, s, at, dt);
        held = busy;
        if busy {
            c = go;
            if go.is_some() {
                why = format!("web {:?}", go.map(|p| (p.0 as i32, p.1 as i32)));
            }
        }
        s.step(b, dt, c);
        q.step(at, false, dt);
        let z = b.mood();
        let z = format!(
            "{}{}",
            z.split(' ').next().unwrap(),
            if z.contains("climbs true") { " up" } else { "" }
        );
        if !z.starts_with("Web") {
            hung += dt;
        }
        if z != was {
            if z.starts_with("Web") != was.starts_with("Web") {
                n += 1;
            }
            hist.push(format!("{t:.0}s {was} -> {z}; {why}"));
            was = z;
        }
    }
    println!(
        "nature {own}: {n} changes in 10 min, {:.0} % of the time on the thread",
        hung / 6.
    );
    if std::env::var("LONG").is_ok() {
        for h in hist.iter().take(45) {
            println!("{h}");
        }
    }
}
/// the web is torn at odd moments while she spins (whole or with the mouse), and she must go on: jumps, lost bodies, long legs and idling are told
pub fn torn(b: &mut dyn Animal, s: &mut Stage) {
    let mut shots: Vec<Vec<u8>> = vec![];
    let n0 = |w: &Option<Web>| {
        w.as_ref().map_or(-1, |q| {
            q.threads.iter().filter(|t| t.laid >= 0.).count() as i32
        })
    };
    let whole = (1920, 1080);
    let mut d = Dice(
        std::env::var("SEED")
            .ok()
            .and_then(|x| x.parse().ok())
            .unwrap_or(4242),
    );
    let mut m = crate::mind::Mind::new(9);
    let dt = 1. / 30.;
    let mut busy_ = false;
    let mut web: Option<Web> = None;
    let mut corner = -1;
    let mut next = 9f32;
    let mut swing = 0f32;
    let mut old = V(0., 0., 0.);
    let mut idle = 0f32;
    let (mut tears, mut bad, mut spun) = (0, 0, 0);
    let mut last = 0;
    let (mut most, mut seen_, mut cut_) = ((0f32, 0f32), 0, 0);
    let mut note = String::new();
    let mut tale: Vec<String> = vec![];
    for i in 0..36000 {
        let t = i as f32 * dt;
        let mut at = (960., 700.);
        if web.is_none() {
            let c = (corner + 1 + (d.one() * 3.) as i32) % 4;
            corner = c;
            web = Some(Web::new(
                i as u64 + 1,
                whole,
                (c & 1 == 1, c & 2 == 2),
                1040.,
                false,
            ));
            last = 0;
            tale.push(format!("{t:.1} web in corner {c}"));
        }
        let q = web.as_mut().unwrap();
        if t > next {
            next = t + d.from(2., 45.);
            tears += 1;
            idle = 0.;
            if d.one() < 0.6 {
                q.tear();
                tale.push(format!("{t:.1} torn whole, {}", b.mood()));
            } else {
                swing = d.from(0.5, 4.);
                tale.push(format!("{t:.1} mouse, {}", b.mood()));
            }
        }
        if swing > 0. {
            swing -= dt;
            let me = s.pixel(s.world_of(b));
            let c = if (swing * 1.3) as i32 % 2 == 0 {
                me
            } else {
                q.seat(0.5)
            };
            at = (c.0 + 260. * (t * 17.).sin(), c.1 + 120. * (t * 11.).cos());
        }
        s.camera();
        m.real = true;
        m.busy = busy_;
        let click = m.step(
            if b.hangs() { 2 } else { 1 },
            15,
            0,
            b,
            s,
            at,
            whole,
            None,
            dt,
        );
        b.nest(q.area(s));
        let mut c = q.home(b, s, click, d.one());
        let (busy, go) = q.weave(b, s, at, dt);
        busy_ = busy;
        if busy {
            c = go;
        }
        s.step(b, dt, c);
        q.step(at, false, dt);
        let n = q.threads.iter().filter(|t| t.laid >= 0.).count();
        if n > last {
            spun += n - last;
        }
        let need = n < q.threads.len();
        if n != last {
            idle = 0.;
        }
        last = n;
        if q.over() {
            web = None;
            b.nest(None);
        }
        if let Some(f) = std::env::var("FROM")
            .ok()
            .and_then(|x| x.parse::<f32>().ok())
        {
            if t >= f && shots.len() < 18 && i % 9 == 0 {
                let bg = 240.;
                s.behind(0.9);
                s.draw(b, 4, (0, 0), None);
                let (a, h) = s.sheet();
                let mut im = vec![0u8; (a * h * 4) as usize];
                im.copy_from_slice(&s.pixels());
                let (ox, oy) = (s.cell0.0 * s.cw, s.cell0.1 * s.cw * 2);
                let p = s.pixel(s.world_of(b));
                let (x0, y0) = (
                    (p.0 as i32 - 170).clamp(0, 1580),
                    (p.1 as i32 - 170).clamp(0, 740),
                );
                let mut o3 = vec![0u8; 340 * 340 * 3];
                for y in 0..340i32 {
                    for x in 0..340i32 {
                        let (sx, sy) = (x + x0 - ox, y + y0 - oy);
                        let mut c = [bg; 3];
                        if sx >= 0 && sy >= 0 && sx < a && sy < h {
                            let o = (((h - 1 - sy) * a + sx) * 4) as usize;
                            for k in 0..3 {
                                c[k] = im[o + k] as f32 + bg * (1. - im[o + 3] as f32 / 255.);
                            }
                        }
                        for k in 0..3 {
                            o3[((y * 340 + x) * 3) as usize + k] = c[k].min(255.) as u8;
                        }
                    }
                }
                println!(
                    "{t:.2} {} web {} at {:.0} {:.0}",
                    b.mood(),
                    n0(&web),
                    p.0,
                    p.1
                );
                shots.push(o3);
                if shots.len() == 18 {
                    let (w, h) = (340 * 6, 340 * 3);
                    let mut all = vec![0u8; w * h * 3];
                    for (n, q) in shots.iter().enumerate() {
                        for y in 0..340 {
                            for x in 0..340 * 3 {
                                all[(h - 1 - (y + n / 6 * 340)) * w * 3 + n % 6 * 1020 + x] =
                                    q[y * 1020 + x];
                            }
                        }
                    }
                    crate::fly::bmp(&std::env::var("PIC").unwrap(), w, h, &all);
                    return;
                }
            }
        }
        let p = b.place();
        let px = s.pixel(s.world_of(b));
        let long = b
            .limbs()
            .iter()
            .filter(|l| l.ra > 0.0121)
            .map(|l| (l.a - l.b).len())
            .fold(0f32, |a, x| if x > 6. { a } else { a.max(x) });
        let far_leg = b
            .limbs()
            .iter()
            .filter(|l| l.ra > 0.0121)
            .map(|l| (l.b - p).len())
            .fold(0f32, f32::max);
        let mut wrong = String::new();
        if !(p.len() < 1e4) || !(far_leg < 1e4) {
            wrong = "NaN".into();
        } else if i > 5 && (p - old).len() > 0.6 {
            wrong = format!("jump {:.1}", (p - old).len());
        } else if long > 1.5 {
            wrong = format!("joint {long:.1}");
        } else if far_leg > 3.6 {
            wrong = format!("leg {far_leg:.1}");
        } else if px.0 < -90. || px.0 > 2010. || px.1 < -140. || px.1 > 1200. {
            wrong = format!("off the screen {:.0} {:.0}", px.0, px.1);
        }
        most = (most.0.max(long), most.1.max(far_leg));
        if !b.hangs() && i > 300 {
            seen_ += 1;
            if outside(b, s) > 1.5 {
                cut_ += 1;
            }
        }
        old = p;
        if need {
            idle += dt;
        } else {
            idle = 0.;
        }
        if idle > 45. {
            wrong = "no thread for 45 s".into();
            idle = 0.;
        }
        let key = wrong.split(' ').next().unwrap_or("").to_string();
        if !wrong.is_empty() && key != note {
            bad += 1;
            if bad <= 6 {
                println!(
                    "{t:.1} s {wrong}, {} at {:.0} {:.0}; before: {}",
                    b.mood(),
                    px.0,
                    px.1,
                    tale.iter()
                        .rev()
                        .take(4)
                        .rev()
                        .cloned()
                        .collect::<Vec<_>>()
                        .join(" | ")
                );
            }
        }
        note = key;
        if note == "NaN" {
            break;
        }
    }
    println!("{} tears, {spun} threads spun, {bad} faults; longest joint {:.2}, farthest foot {:.2}, body over the edge {:.1} % of the time", tears, most.0, most.1, cut_ as f32 * 100. / seen_.max(1) as f32);
}
/// how many pixels the farthest part of the body (not the legs) is beyond the screen
fn outside(b: &dyn Animal, s: &Stage) -> f32 {
    let o = s.pixel(V(0., 0., 0.));
    let mut most = 0f32;
    for l in b.balls() {
        let (mut x, mut y) = (0f32, 0f32);
        for (a, h) in [(l.m[0], l.half.0), (l.m[1], l.half.1), (l.m[2], l.half.2)] {
            let d = s.pixel(a * h);
            x += (d.0 - o.0).powi(2);
            y += (d.1 - o.1).powi(2);
        }
        let p = s.pixel(l.at);
        let (x, y) = (x.sqrt(), y.sqrt());
        most = most
            .max(x - p.0)
            .max(p.0 + x - 1920.)
            .max(y - p.1)
            .max(p.1 + y - 1080.);
    }
    most
}
/// she sits in a low web and is called away to the other side: twelve pictures of the way
pub fn away(b: &mut dyn Animal, s: &mut Stage, file: &str) {
    let right = std::env::var("RIGHT").is_ok();
    let q = Web::new(5, (1920, 1080), (right, true), 1040., true);
    let mut was = String::new();
    let (cw, ch) = (420usize, 420usize);
    let (w, h) = (cw * 6, ch * 2);
    let mut all = vec![0u8; w * h * 3];
    let (mut n, mut since, mut most) = (0, 0f32, 0f32);
    let mut old = V(0., 0., 0.);
    let dt = 1. / 60.;
    for i in 0..2400 {
        s.camera();
        b.stay(true);
        b.rush(1.6);
        b.nest(q.area(s));
        if std::env::var("DANCE").is_ok() {
            b.dance(i > 800);
        }
        let c = match i {
            0 => Some(q.heart()),
            900 if std::env::var("DANCE").is_err() => {
                Some((if right { 700. } else { 1300. }, 500.))
            }
            _ => None,
        };
        s.step(b, dt, c);
        let m = b.mood();
        let m = format!(
            "{} {}",
            m.split(' ').next().unwrap(),
            m.contains("climbs true")
        );
        let p = s.pixel(s.world_of(b));
        let at = b.place();
        if i > 10 {
            let d = (at - old).len();
            if d > most + 0.05 {
                most = d;
                println!(
                    "the longest step so far {d:.2} at {:.1} s, {m}",
                    i as f32 * dt
                );
            }
        }
        old = at;
        if m != was {
            println!("{:.1} s: {m} at {:.0} {:.0}", i as f32 * dt, p.0, p.1);
            was = m;
            since = 0.;
        }
        since += dt;
        if i > 900
            && n < 12
            && (i - 900)
                % (if std::env::var("DANCE").is_ok() {
                    11
                } else {
                    38
                })
                == 10
        {
            let bg = if n % 2 == 0 { 26. } else { 240. };
            s.behind(if n % 2 == 0 { 0.1 } else { 0.9 });
            s.draw(b, 4, (0, 0), None);
            let (a, t) = s.sheet();
            let mut px = vec![0u8; (a * t * 4) as usize];
            px.copy_from_slice(&s.pixels());
            let (ox, oy) = (s.cell0.0 * s.cw, s.cell0.1 * s.cw * 2);
            let (x0, y0) = (
                (p.0 as i32 - 210).clamp(0, 1920 - 420),
                (p.1 as i32 - 210).clamp(0, 1080 - 420),
            );
            for y in 0..ch {
                for x in 0..cw {
                    let (sx, sy) = (x as i32 + x0 - ox, y as i32 + y0 - oy);
                    let mut c = [bg; 3];
                    if sx >= 0 && sy >= 0 && sx < a && sy < t {
                        let o = (((t - 1 - sy) * a + sx) * 4) as usize;
                        for k in 0..3 {
                            c[k] = px[o + k] as f32 + bg * (1. - px[o + 3] as f32 / 255.);
                        }
                    }
                    let z = ((h - 1 - (y + n / 6 * ch)) * w + x + n % 6 * cw) * 3;
                    for k in 0..3 {
                        all[z + k] = c[k].min(255.) as u8;
                    }
                }
            }
            n += 1;
        }
    }
    let _ = since;
    crate::fly::bmp(file, w, h, &all);
}
/// the whole work without a window: she and her silk, twelve pictures in one, and how long it took
pub fn weaving(
    b: &mut dyn Animal,
    s: &mut Stage,
    file: &str,
    (right, low): (bool, bool),
    alpha: f32,
) {
    let whole = (1920i32, 1080i32);
    let mut q = Web::new(11, whole, (right, low), 1040., false);
    let (cw, ch) = (600usize, 470usize);
    let (w, h) = (cw * 4, ch * 3);
    let mut all = vec![0u8; w * h * 3];
    let mut px = vec![0u8; q.w * q.h * 4];
    let mut n = 0;
    let dt = 1. / 60.;
    let (mut cost, mut draws) = (0f32, 0);
    let marks = [
        200, 420, 480, 540, 600, 660, 720, 780, 900, 1200, 2200, 4500,
    ];
    for i in 0..18000 {
        s.camera();
        b.nest(q.area(s));
        let (_, go) = q.weave(b, s, (-999., -999.), dt);
        s.step(b, dt, go);
        if q.step((-999., -999.), false, dt) {
            let z = std::time::Instant::now();
            q.draw(&mut px);
            cost += z.elapsed().as_secs_f32();
            draws += 1;
        }
        if n < 12 && i == marks[n] {
            let bg = if n % 2 == 0 { 26. } else { 240. };
            s.behind(if n % 2 == 0 { 0.1 } else { 0.9 });
            s.draw(b, 4, (0, 0), None);
            let (a, t) = (s.sheet().0 as usize, s.sheet().1 as usize);
            let mut p = vec![0u8; a * t * 4];
            p.copy_from_slice(&s.pixels());
            let (ox, oy) = (s.cell0.0 * s.cw, s.cell0.1 * s.cw * 2);
            let shift = if right { whole.0 - cw as i32 } else { 0 };
            let (left, up) = q.at();
            let down = if low { whole.1 - ch as i32 } else { 0 };
            for y in 0..ch {
                for x in 0..cw {
                    let mut c = [bg; 3];
                    let xx = x as i32 + shift;
                    let mut over = |src: &[u8], k: f32| {
                        let al = src[3] as f32 / 255. * k;
                        for z in 0..3 {
                            c[z] = src[z] as f32 * k + c[z] * (1. - al);
                        }
                    };
                    let yy = y as i32 + down;
                    let (wx, wy) = (xx - left, yy - up);
                    if wx >= 0 && wy >= 0 && (wx as usize) < q.w && (wy as usize) < q.h {
                        let o = (wy as usize * q.w + wx as usize) * 4;
                        over(&px[o..o + 4], alpha);
                    }
                    let (sx, sy) = (xx - ox, yy - oy);
                    if sx >= 0 && sy >= 0 && (sx as usize) < a && (sy as usize) < t {
                        let o = ((t - 1 - sy as usize) * a + sx as usize) * 4;
                        over(&p[o..o + 4], 1.);
                    }
                    let z = ((h - 1 - (y + n / 4 * ch)) * w + x + n % 4 * cw) * 3;
                    for k in 0..3 {
                        all[z + k] = c[k].clamp(0., 255.) as u8;
                    }
                }
            }
            n += 1;
        }
        if i % 1200 == 0
            || q.threads.iter().all(|t| t.laid > 0.) && q.threads.iter().any(|t| t.laid < 0.02)
        {
            println!(
                "{:.0} s: {} of {} threads, {:.1} ms a drawing, {} drawings",
                i as f32 * dt,
                q.threads.iter().filter(|t| t.laid > 0.).count(),
                q.threads.len(),
                cost / draws.max(1) as f32 * 1000.,
                draws
            );
            if q.threads.iter().all(|t| t.laid > 0.) && n >= 12 {
                break;
            }
        }
    }
    crate::fly::bmp(file, w, h, &all);
}
#[cfg(test)]
mod tests {
    use super::*;
    /// sweeps across the web at so many pixels a second, half a second apart, until the first thread and until the whole web is gone
    fn sweeps(speed: f32) -> (i32, i32) {
        let mut q = Web::new(5, (1920, 1080), (false, false), 1040., true);
        let whole = q.threads.iter().filter(|t| t.laid >= 0.).count();
        let dt = 1. / 60.;
        let mut first = 0;
        q.step((900., 60.), false, dt);
        for n in 1..60 {
            let mut x = 900f32;
            while x > 0. {
                x -= speed * dt;
                q.step((x.max(0.), 60. + (900. - x) * 0.2), false, dt);
            }
            q.was = (0., 900.);
            for _ in 0..20 {
                q.step((0., 900.), false, dt);
            }
            q.was = (900., 60.);
            let left = q.threads.iter().filter(|t| t.laid >= 0.).count();
            if first == 0 && left < whole {
                first = n;
            }
            if left == 0 {
                return (first, n);
            }
        }
        (first, 60)
    }
    #[test]
    fn a_web_takes_several_sweeps() {
        let (slow, quick, wild) = (sweeps(1200.), sweeps(3000.), sweeps(9000.));
        println!("slow {slow:?} quick {quick:?} wild {wild:?}");
        assert_eq!(slow.0, 0);
        assert!(quick.0 >= 3 && quick.0 <= 7, "{quick:?}");
        assert!(wild.0 >= 2 && wild.0 <= 4, "{wild:?}");
    }
    /// how many sweeps to and fro over the little one's sheet leave less than a third of it; every sweep goes a little elsewhere, as a hand does
    fn little(span: f32, speed: f32, reach: Option<f32>) -> i32 {
        let mut q = Web::funnel(5, (1920, 1080), (false, false), 1040., span);
        if let Some(r) = reach {
            q.reach = r;
        }
        let (w, h, dt) = (q.w as f32, q.h as f32, 1. / 60.);
        let mut d = Dice(77);
        for n in 1..60 {
            let (y0, y1) = (h * d.from(0.1, 0.8), h * d.from(0.1, 0.8));
            let mut x = w * 1.3;
            q.was = (x, y0);
            while x > 0. {
                x = (x - speed * dt).max(0.);
                q.step((x, y1 + (y0 - y1) * x / w / 1.3), false, dt);
            }
            for _ in 0..12 {
                q.step((0., y1), false, dt);
            }
            if q.grown < 0.34 {
                return n;
            }
        }
        60
    }
    #[test]
    fn the_small_web_is_easy_to_catch() {
        let mut all = vec![];
        for span in [60., 85., 200.] {
            for speed in [1000., 1600., 3000., 9000.] {
                let (was, now) = (little(span, speed, Some(5.)), little(span, speed, None));
                println!("span {span} speed {speed}: {was} -> {now}");
                all.push((speed, now));
            }
        }
        for (speed, now) in all {
            if speed < 1100. {
                assert_eq!(now, 60)
            } else {
                assert!((3..=7).contains(&now), "{speed} {now}");
            }
        }
    }
}
