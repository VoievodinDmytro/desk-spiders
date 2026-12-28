// The first minutes after it appears: what it can do best, one thing after another, then the ordinary life goes on.
// Nothing here is new behaviour. It only tells the brain what to want for a while; the person always comes first.
use crate::{beast::Animal, math::*, mind::Mind, stage::Stage};
type P = (f32, f32);
#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    Look,
    Dash,
    Meet,
    Wave,
    Threat,
    Feel,
    Wash,
    Dance,
    Weave,
    Down,
    Stroll,
    Peek,
    Sleep,
    Fly,
    Habit,
}
impl Act {
    fn name(self) -> &'static str {
        [
            "look round",
            "dash",
            "to the mouse",
            "waves",
            "threat",
            "feels",
            "wash",
            "dance",
            "weave",
            "drop",
            "stroll",
            "peek",
            "sleep",
            "fly",
            "habit",
        ][self as usize]
    }
}
/// what the loop knows and the brain does not
pub struct Scene {
    pub kind: usize,
    pub may: i32,
    pub own: i32,
    pub mouse: P,
    pub whole: (i32, i32),
    pub click: Option<P>,
    /** a cobweb is being kept and whether it can catch */
    pub web: bool,
    pub ready: bool,
    /** a fly is about, and the spider is busy with it */
    pub fly: bool,
    pub chase: bool,
    pub flies: bool,
}
#[derive(Default)]
pub struct Cue {
    /** where to go, as a click would send it */
    pub go: Option<P>,
    pub rush: Option<f32>,
    /** let the fly in now */
    pub fly: bool,
    /** nothing else is on: it may spin */
    pub weave: bool,
}
pub struct Debut {
    t: f32,
    long: f32,
    short: bool,
    started: bool,
    pub over: bool,
    act: Option<Act>,
    last: Act,
    at: f32,
    dur: f32,
    rest: f32,
    queue: Vec<Act>,
    step: i32,
    goal: Option<P>,
    seen: P,
    fly_at: f32,
    flown: bool,
    ate: bool,
    real: bool,
    done: [u8; 15],
    dances: u8,
    /** when in the pause it stirs, below zero: it does not */
    stir: f32,
    pub log: Vec<(f32, &'static str)>,
    still: f32,
    spun: bool,
    dice: Dice,
}
impl Debut {
    /// `short`: it was only swapped for another in the settings
    pub fn new(seed: u64, short: bool) -> Debut {
        let mut dice = Dice(seed.wrapping_mul(2685821657736338717) | 1);
        for _ in 0..8 {
            dice.one();
        }
        let fly_at = dice.from(24., 36.);
        Debut {
            t: 0.,
            long: 0.,
            short,
            started: false,
            over: false,
            act: None,
            last: Act::Sleep,
            at: 0.,
            dur: 0.,
            rest: 1.2,
            queue: vec![],
            step: 0,
            goal: None,
            seen: (0., 0.),
            fly_at,
            flown: false,
            ate: false,
            real: false,
            done: [0; 15],
            dances: 0,
            stir: -1.,
            log: vec![],
            still: 0.,
            spun: false,
            dice,
        }
    }
    fn begin(&mut self, m: &Mind, c: &Scene) {
        self.started = true;
        if m.age > 120. {
            self.short = true;
        }
        self.long = if self.short {
            40.
        } else if c.own == 6 {
            70.
        } else {
            self.dice.from(140., 165.)
        };
        let hang = c.kind == 2;
        let shy = c.own == 3 || c.may & 1 == 0;
        let first = if shy { Act::Peek } else { Act::Meet };
        if hang {
            self.fly_at += 20.;
        }
        let mut q = if hang && self.short {
            /* swapped for in the settings: no web to wait for, show her at once */
            vec![Act::Dance, Act::Down, Act::Weave]
        } else if hang {
            vec![Act::Weave] /* anything before it would cost the web the seconds the fly needs; she dances after the meal */
        } else if c.web {
            vec![Act::Look, Act::Weave, Act::Dash, first, Act::Wave]
        } else if self.dice.one() < 0.5 {
            vec![Act::Look, Act::Dash, first, Act::Wave]
        } else {
            vec![Act::Look, first, Act::Wave, Act::Dash]
        };
        if c.own == 6 {
            q = if hang {
                vec![Act::Look, Act::Weave]
            } else {
                vec![Act::Look, first, Act::Wave, Act::Wash]
            };
        }
        q.reverse();
        self.queue = q;
    }
    /// what an idea turns into for this one, if it may still be done: nothing twice running, and each only so many times a show
    fn allow(&mut self, a: Act, c: &Scene) -> Option<Act> {
        let fun = (!self.real || c.own == 5) && c.may & 4 != 0;
        let shy = c.own == 3 || c.may & 1 == 0;
        let a = match a {
            // says hello in its own way: a cartoon waves, a real one rears up, feels about or cleans itself
            Act::Wave => {
                if shy {
                    return None;
                } else if fun && c.own != 1 {
                    Act::Wave
                } else if c.own == 1 {
                    Act::Threat
                } else if c.kind == 3 {
                    Act::Feel
                } else if c.kind == 2 || self.dice.one() < 0.35 {
                    Act::Wash
                } else {
                    Act::Threat
                }
            }
            Act::Dance => {
                if fun {
                    Act::Dance
                } else if c.kind == 3 {
                    Act::Feel
                } else {
                    return None;
                }
            }
            Act::Meet if shy => Act::Peek,
            a => a,
        };
        let most = match a {
            Act::Wash | Act::Threat | Act::Sleep => 1,
            Act::Meet | Act::Wave | Act::Dash | Act::Feel | Act::Peek | Act::Down | Act::Habit => 2,
            Act::Dance => 3,
            Act::Look => 4,
            Act::Stroll => 8,
            _ => 99,
        };
        if a == Act::Weave && self.spun
            || a == self.last && !(a == Act::Weave && c.kind == 2)
            || self.done[a as usize] >= most
        {
            None
        } else {
            Some(a)
        }
    }
    /// the next thing: the plan first, then whatever comes to mind
    fn next(&mut self, c: &Scene) -> Option<Act> {
        if c.kind == 2 {
            if !c.ready && self.queue.is_empty() && c.web {
                return Some(Act::Weave);
            } /* her way to the edge and back is long: until the web can catch she only spins */
            if c.ready && self.queue.is_empty() && self.done[Act::Down as usize] == 0 {
                return Some(Act::Down);
            }
        } else if !self.flown && !self.short && c.flies && !c.fly && self.t >= self.fly_at {
            self.flown = true;
            return Some(Act::Fly);
        }
        if self.ate {
            self.ate = false;
            if let Some(a) = self.allow(Act::Dance, c) {
                return Some(a);
            }
        }
        while let Some(a) = self.queue.pop() {
            if let Some(a) = self.allow(a, c) {
                return Some(a);
            }
        }
        if c.own == 6 && c.may & 8 != 0 && self.t > self.long - 30. {
            return self.allow(Act::Sleep, c);
        }
        let mut pool = match c.kind {
            2 => vec![
                Act::Weave,
                Act::Weave,
                Act::Down,
                Act::Stroll,
                Act::Habit,
                Act::Dance,
                Act::Wash,
                Act::Meet,
            ],
            _ => vec![
                Act::Look,
                Act::Habit,
                Act::Habit,
                Act::Stroll,
                Act::Dance,
                Act::Dance,
                Act::Wash,
                Act::Dash,
                Act::Meet,
            ],
        };
        if c.web && c.kind != 2 {
            pool.extend([Act::Weave, Act::Weave, Act::Weave]);
        }
        let pool: Vec<Act> = pool.into_iter().filter_map(|a| self.allow(a, c)).collect();
        if pool.is_empty() {
            return None;
        }
        let a = pool[(self.dice.one() * pool.len() as f32) as usize % pool.len()];
        if a == Act::Meet {
            self.queue.push(Act::Wave);
        }
        Some(a)
    }
    /// a place on the screen away from the edges, so many bodies from it
    fn place(
        &mut self,
        s: &Stage,
        body: V,
        whole: (i32, i32),
        near: f32,
        far: f32,
        from: Option<P>,
    ) -> P {
        let mut best = (-1e9, (whole.0 as f32 / 2., whole.1 as f32 / 2.));
        for _ in 0..24 {
            let p = (
                self.dice.from(0.14, 0.86) * whole.0 as f32,
                self.dice.from(0.22, 0.80) * whole.1 as f32,
            );
            if let Some(w) = s.world(p.0, p.1) {
                let l = (w - body).flat().len();
                let away = from
                    .and_then(|f| s.world(f.0, f.1))
                    .map_or(0., |f| (w - f).flat().len().min(9.));
                let v = away - (l - l.clamp(near, far)).abs() * 3. + self.dice.from(0., 1.5);
                if v > best.0 {
                    best = (v, p);
                }
            }
        }
        best.1
    }
    /// beside the mouse, never on it
    fn beside(&mut self, s: &Stage, body: V, mouse: P, whole: (i32, i32)) -> Option<P> {
        let me = s.pixel(body);
        let side = if mouse.0 > me.0 { -1. } else { 1. };
        let p = (
            (mouse.0 + side * 2.3 * s.unit).clamp(whole.0 as f32 * 0.07, whole.0 as f32 * 0.93),
            (mouse.1 + 0.3 * s.unit).clamp(whole.1 as f32 * 0.16, whole.1 as f32 * 0.86),
        );
        if (s.world(p.0, p.1)? - body).flat().len() > 1.6 {
            Some(p)
        } else {
            None
        }
    }
    fn end(&mut self, m: &mut Mind) {
        self.act = None;
        self.goal = None;
        self.pause();
        if !m.uneasy() {
            m.free();
        }
        m.hold = 0.;
    }
    pub fn cue(
        &mut self,
        b: &mut dyn Animal,
        s: &mut Stage,
        m: &mut Mind,
        c: &Scene,
        dt: f32,
    ) -> Cue {
        let mut cue = Cue {
            weave: true,
            ..Cue::default()
        };
        if self.over {
            return cue;
        }
        if !self.started {
            self.begin(m, c);
        }
        s.camera();
        self.t += dt;
        self.real = m.real;
        b.neat(); /* the dances of the show are chosen here, each once */
        m.no_dance();
        m.full = m.full.min(7.);
        let body = s.world_of(b);
        let gap = |s: &Stage, p: P| s.world(p.0, p.1).map_or(99., |w| (w - body).flat().len());
        if self.t > self.long {
            if self.act.is_some() {
                self.end(m);
            }
            m.hold = 0.;
            self.over = true;
            return cue;
        }
        // the person comes first: frightened, called or touched, it answers as it always does, and the rest waits
        /* she does not stop her work for a fly that is not yet caught */
        if c.kind == 2 && !self.flown && !self.short && c.flies && !c.fly && self.t >= self.fly_at {
            self.flown = true;
            cue.fly = true;
        }
        if m.uneasy() || c.click.map_or(false, |p| gap(s, p) < 1.6) {
            if self.act.is_some() {
                self.act = None;
                self.goal = None;
            }
            m.hold = 0.;
            self.rest = 4.;
            self.queue.retain(|a| *a != Act::Look);
            return cue;
        }
        if c.chase {
            if self.act.is_some() {
                self.act = None;
                self.goal = None;
                m.hold = 0.;
            }
            self.rest = 1.5;
            self.ate = true;
            return cue;
        }
        if self.act.is_none() {
            // between two things it stands stock still and listens; washing is not interrupted; only the one on her thread goes on spinning
            cue.weave = c.kind == 2;
            if b.washes() || b.habits() {
                return cue;
            } /* the pause counts from when it has really stopped: after a walk it still feels about for a couple of seconds */
            self.rest -= if b.calm() { dt } else { dt * 0.3 };
            if self.rest > 0. {
                m.hold = m.hold.max(0.2);
                if self.stir > 0. && self.rest < self.stir {
                    self.stir = -1.;
                    let a = b.face() + self.dice.from(-0.6, 0.6);
                    let p = s.pixel(body + V(a.cos(), a.sin(), 0.) * 2.);
                    if let Some(w) = s.world(p.0, p.1) {
                        b.turn_to(w);
                    }
                }
                return cue;
            }
            let Some(a) = self.next(c) else {
                self.pause();
                return cue;
            };
            self.act = Some(a);
            self.last = a;
            self.done[a as usize] += 1;
            self.log.push((self.t, a.name()));
            self.at = 0.;
            self.step = 0;
            self.goal = None;
            self.still = 0.;
            cue.weave = true;
        }
        let a = self.act.unwrap();
        let t = self.at;
        self.at += dt;
        let first = self.step == 0;
        if first {
            self.step = 1;
        }
        let hang = c.kind == 2;
        let shy = c.own == 3 || c.may & 1 == 0;
        match a {
            Act::Look => {
                if first {
                    self.dur = if hang { 2.0 } else { 3.8 };
                    m.nudge(0, 4, self.dur);
                    let p = s.pixel(body);
                    let side = if self.dice.one() < 0.5 { -4. } else { 4. };
                    if let Some(w) =
                        s.world(p.0 + side * s.unit, p.1 + self.dice.from(-2., 2.) * s.unit)
                    {
                        b.turn_to(w);
                    }
                }
                if self.step == 1 && t > self.dur * 0.45 {
                    self.step = 2;
                    if let Some(w) = s.world(c.mouse.0, c.mouse.1) {
                        b.turn_to(w);
                    }
                }
            }
            Act::Dash | Act::Stroll => {
                if first {
                    let quick = a == Act::Dash;
                    self.dur = if quick { 4.5 } else { 7. };
                    m.nudge(4, 4, self.dur);
                    let p = self.place(
                        s,
                        body,
                        c.whole,
                        if quick { 6. } else { 3. },
                        if quick { 10. } else { 6. },
                        if shy { Some(c.mouse) } else { None },
                    );
                    self.goal = Some(p);
                    cue.go = Some(p);
                }
                cue.rush = Some(if a == Act::Dash { 3. } else { 1. });
                if t > 1. && self.goal.map_or(true, |p| gap(s, p) < 0.7) {
                    self.dur = self.dur.min(t);
                }
            }

            Act::Meet => {
                if first {
                    self.dur = if hang { 13. } else { 10. };
                    m.nudge(7, 4, self.dur + 1.);
                    self.goal = self.beside(s, body, c.mouse, c.whole);
                    self.seen = c.mouse;
                    cue.go = self.goal;
                }
                if self.step < 3
                    && (c.mouse.0 - self.seen.0).hypot(c.mouse.1 - self.seen.1) > 2.5 * s.unit
                    && t > 2.2 * self.step as f32
                {
                    self.step += 1;
                    self.seen = c.mouse;
                    self.goal = self.beside(s, body, c.mouse, c.whole);
                    cue.go = self.goal;
                }
                /* a real one steals up: from a dash it slides on and ends up under the mouse */
                cue.rush = Some(if m.real { 0.45 } else { 1.0 });
                if t > 0.8
                    && self
                        .goal
                        .map_or(true, |p| gap(s, p) < if hang { 1.6 } else { 0.7 })
                {
                    if let Some(w) = s.world(c.mouse.0, c.mouse.1) {
                        b.turn_to(w);
                    }
                    if self.step < 9 {
                        self.step = 9;
                        self.dur = t + 1.4;
                    }
                }
            }
            Act::Wave => {
                if first {
                    self.dur = 5.;
                    m.nudge(7, 16, self.dur);
                }
            }
            Act::Threat => {
                if first {
                    self.dur = 4.2;
                    m.nudge(0, 4, self.dur);
                    b.caught();
                }
            }
            Act::Feel => {
                if first {
                    self.dur = 5.;
                    m.nudge(0, 4, self.dur);
                    if let Some(w) = s.world(c.mouse.0, c.mouse.1) {
                        b.turn_to(w);
                    }
                }
                if self.step == 1 && t > 1. {
                    self.step = 2;
                    b.feel();
                }
            }
            Act::Wash => {
                if first {
                    self.dur = 14.;
                    m.nudge(0, 4, self.dur);
                    b.wash();
                }
                if t > 3. && !b.washes() {
                    self.dur = self.dur.min(t);
                }
            }
            // never the same dance twice in one show
            Act::Dance => {
                if first {
                    self.dur = self.dice.from(5., 7.);
                    let left: Vec<i32> = (0..4).filter(|i| self.dances >> i & 1 == 0).collect();
                    let i = left
                        .get((self.dice.one() * left.len() as f32) as usize % left.len().max(1))
                        .copied()
                        .unwrap_or(0);
                    self.dances |= 1 << i;
                    m.nudge(6, [10, 11, 12, 14][i as usize], self.dur);
                }
            }
            Act::Weave => {
                cue.weave = true;
                if first {
                    self.dur = if c.kind == 2 {
                        self.dice.from(16., 24.)
                    } else if self.t < 25. {
                        self.dice.from(9., 12.)
                    } else {
                        self.dice.from(8., 16.)
                    };
                    m.nudge(0, 4, self.dur);
                } /* all spun: nothing to wait for */
                self.still = if b.calm() && t > 0.5 {
                    self.still + dt
                } else {
                    0.
                };
                if self.still > 2.5 {
                    self.spun = true;
                }
                if !c.web || self.still > 2.5 {
                    self.dur = self.dur.min(t);
                }
                self.check();
                return cue;
            }
            // she lets herself down on a thread to where she is seen well
            Act::Down => {
                if first {
                    self.dur = 11.;
                    m.nudge(4, 4, self.dur);
                    let p = (
                        self.dice.from(0.36, 0.64) * c.whole.0 as f32,
                        self.dice.from(0.40, 0.55) * c.whole.1 as f32,
                    );
                    self.goal = Some(p);
                    cue.go = Some(p);
                }
                if t > 2. && self.goal.map_or(true, |p| gap(s, p) < 1.2) && self.step == 1 {
                    self.step = 2;
                    self.dur = t + 2.5;
                }
            }
            Act::Peek => {
                if first {
                    self.dur = 6.;
                    m.nudge(0, 4, self.dur);
                    if let Some(w) = s.world(c.mouse.0, c.mouse.1) {
                        b.turn_to(w);
                    }
                }
                if self.step == 1 && t > 2.6 {
                    self.step = 2;
                    let p = self.place(s, body, c.whole, 3., 6., Some(c.mouse));
                    cue.go = Some(p);
                }
                cue.rush = Some(2.4);
            }
            Act::Habit => {
                if first {
                    self.dur = 8.;
                    m.nudge(0, 4, self.dur);
                    b.habit();
                }
                if t > 2. && !b.habits() {
                    self.dur = self.dur.min(t);
                }
            }
            Act::Sleep => {
                if first {
                    self.dur = self.long;
                    m.nudge(3, 3, self.dur);
                }
            }
            Act::Fly => {
                if first {
                    self.dur = 4.;
                    cue.fly = true;
                    m.nudge(0, 4, self.dur);
                }
            }
        }
        cue.weave = false;
        self.check();
        if self.act.is_none() {
            if !m.uneasy() {
                m.free();
            }
            m.hold = 0.;
        }
        cue
    }
    fn check(&mut self) {
        if self.at >= self.dur {
            self.act = None;
            self.goal = None;
            self.pause();
        }
    }
    /// a real one stops dead for long, a cartoon one not so long; short at first, longer later: so it passes into the ordinary life
    fn pause(&mut self) {
        let (a, b) = match (self.real, self.t < 60.) {
            (true, true) => (2.5, 3.8),
            (true, false) => (3.8, 5.0),
            (false, true) => (2.0, 3.2),
            (false, false) => (3.2, 5.0),
        };
        self.rest = self.dice.from(a, b);
        self.stir = if self.dice.one() < 0.4 {
            self.rest * 0.5
        } else {
            -1.
        };
    }
}

// ---- the check without a window: `--debut x` prints numbers, `--debut file.bmp` also takes pictures; SCEN, TL, OLD_ONLY see below ----
struct Run {
    log: Vec<(f32, &'static str)>,
    events: Vec<(f32, &'static str)>,
    boring: (f32, f32),
    moving: f32,
    after: f32,
    shots: Vec<Vec<u8>>,
}
#[derive(Clone, Copy)]
struct Case {
    kind: usize,
    real: bool,
    calm: bool,
    own: i32,
    may: i32,
    age: f32,
    short: bool,
    on: bool,
    scare: bool,
    call: bool,
    secs: f32,
    seed: u64,
}
fn play(
    g: &crate::gl::Gl,
    make: &dyn Fn(i32, u64) -> Box<dyn Animal>,
    k: Case,
    shoot: bool,
) -> Run {
    use crate::{
        fly::{Does, Fly},
        mind::{TRUST, WANT},
        web::Web,
    };
    use std::sync::atomic::Ordering::Relaxed;
    let whole = (1920, 1080);
    let dt = 1. / 30.;
    let mut b = make(k.kind as i32, k.seed);
    b.jerky(k.real);
    let mut s = Stage::new(g.clone(), &*b, 2);
    s.size(1920, 1080, 4, 62.);
    s.behind(0.9);
    s.torn = 1.7;
    let mut m = Mind::new(k.seed * 31 + 7);
    m.real = k.real;
    m.age = k.age;
    let mut debut = Debut::new(k.seed, k.short);
    let mut d = Dice(k.seed * 977 + 5);
    let (mut q, mut to, mut wait) = ((1350f32, 720f32), (1350f32, 720f32), 3f32);
    let mut web = if k.kind == 1 || k.kind == 2 {
        Some(Web::new(
            k.seed,
            whole,
            (d.one() < 0.5, d.one() < 0.5),
            1040.,
            false,
        ))
    } else {
        None
    };
    let (mut fly, mut next, mut chase, mut hunts): (Option<Fly>, f32, bool, bool) =
        (None, 240., false, false);
    let mut r = Run {
        log: vec![],
        events: vec![(0., "appeared")],
        boring: (0., 0.),
        moving: 0.,
        after: 0.,
        shots: vec![],
    };
    let mut dull = 0f32;
    let (mut want0, mut mood0, mut face0, mut held0, mut drop0, mut laid0, mut fast0, mut near0) =
        (0, String::new(), b.face(), false, true, 0, false, false);
    let mut turned = 0f32;
    let mut washed = -99f32;
    let mut meet_t = -1f32;
    let mut wave_t = -1f32;
    let n = (k.secs / dt) as i32;
    for i in 0..n {
        let t = i as f32 * dt;
        let me = s.pixel(s.world_of(&*b));
        let mut click = None;
        wait -= dt;
        if k.calm && wait < 0. {
            wait = d.from(4., 11.);
            to = (d.from(250., 1650.), d.from(200., 900.));
        }
        let step = ((to.0 - q.0) * 0.04, (to.1 - q.1) * 0.04);
        q = (q.0 + step.0, q.1 + step.1);
        if k.scare && t > 20. && t < 22. {
            q = (me.0 + (t * 14.).cos() * 130., me.1 + (t * 14.).sin() * 130.);
            to = (1500., 800.);
        }
        if k.call && (i == (20. / dt) as i32 || i == (20.2 / dt) as i32) {
            q = (380., 830.);
            to = q;
            click = Some(q);
        }
        s.camera();
        m.busy = hunts;
        let mut c = m.step(k.kind, k.may, k.own, &mut *b, &mut s, q, whole, click, dt);
        let cue = if k.on {
            let sc = Scene {
                kind: k.kind,
                may: k.may,
                own: k.own,
                mouse: q,
                whole,
                click,
                web: web.is_some(),
                ready: web.as_ref().map_or(false, |w| w.ready()),
                fly: fly.is_some(),
                chase,
                flies: true,
            };
            debut.cue(&mut *b, &mut s, &mut m, &sc, dt)
        } else {
            Cue {
                weave: true,
                ..Cue::default()
            }
        };
        if fly.is_none() && (cue.fly || t > next) {
            fly = Some(Fly::new(k.seed * 13 + i as u64, whole, false));
            r.events.push((t, "fly"));
        }
        let trap = web
            .as_ref()
            .filter(|w| w.ready())
            .map(|w| (w.heart(), if k.kind == 2 { 2. } else { 0.7 }));
        hunts = false;
        chase = false;
        b.nest(web.as_ref().and_then(|w| w.area(&s)));
        if let Some(w) = web.as_mut() {
            if click.is_some() {
                w.visit();
            } else {
                c = w.home(&*b, &s, c, d.one());
            }
            if cue.weave
                && !fly
                    .as_ref()
                    .map_or(false, |f| matches!(f.does, Does::Stuck | Does::Held))
            {
                s.camera();
                let (busy, go) = w.weave(&mut *b, &s, q, dt);
                if busy {
                    hunts = true;
                    c = go;
                }
            }
        }
        if let Some(f) = &mut fly {
            s.camera();
            let near = s.pixel(s.world_of(&*b));
            f.step(whole, near, s.unit, q, trap, dt);
            if !matches!(WANT.load(Relaxed), 2 | 3 | 8) {
                let (busy, go) = f.hunt(&mut *b, &s, crate::mind::sight(k.kind), k.kind == 4, dt);
                if busy {
                    hunts = true;
                    chase = true;
                    c = go;
                }
            } else {
                let strong = m.startled();
                f.carry(&mut *b, &s, strong, s.speed < 0.3, dt);
            }
            if f.does == Does::Gone {
                if f.eaten >= 1. {
                    b.wash();
                    m.hunger = 0.;
                    m.full = 25.;
                    r.events.push((t, "ate"));
                }
                fly = None;
                next = t + 700.;
            }
        }
        if !chase {
            if cue.go.is_some() {
                c = cue.go;
            }
            if let Some(x) = cue.rush {
                b.rush(x);
            }
        }
        let was = s.world_of(&*b);
        s.step(&mut *b, dt, c);
        let mut grew = false;
        if let Some(w) = web.as_mut() {
            w.step(q, false, dt);
            let l = w.laid();
            if l > laid0 {
                grew = true;
                if laid0 == 0 {
                    r.events.push((t, "began a web"));
                }
            }
            laid0 = l;
        }
        // what a person would notice
        let now = s.world_of(&*b);
        let v = (now - was).flat().len() / dt;
        let dist = s.world(q.0, q.1).map_or(99., |p| (p - now).flat().len());
        let want = WANT.load(Relaxed);
        let mood = b.mood();
        let washes = b.washes();
        let held = fly.as_ref().map_or(false, |f| f.does == Does::Held);
        let _ = TRUST.load(Relaxed);
        let mut before = r.events.len();
        if washes && washed == t {
            before = before.min(r.events.len());
        }
        let mut ev = |x: &'static str| {
            if !r.events.iter().any(|e| e.1 == x && t - e.0 < 10.) {
                r.events.push((t, x))
            }
        };
        let turn = around(b.face() - face0);
        face0 = b.face();
        if v < 0.3 && !b.hangs() {
            turned = turned * (1. - dt) + turn;
            if turned.abs() > 0.7 {
                ev("turned");
                turned = 0.;
            }
        } else {
            turned = 0.;
        }
        if v > 3.5 && !fast0 {
            ev("ran over");
            fast0 = true;
        }
        if v < 0.5 {
            fast0 = false;
        }
        if dist < 2.6 && !near0 && v > 0.4 && want == 7 {
            ev("came to the mouse");
            near0 = true;
            meet_t = t;
        }
        if dist > 4. {
            near0 = false;
        }
        if want == 7 && m.how() == 16 && want0 != 116 {
            ev("waved a leg");
            wave_t = t;
        }
        want0 = if want == 7 && m.how() == 16 {
            116
        } else {
            want
        };
        if mood == "Threat" && mood0 != "Threat" {
            ev("threat pose");
            wave_t = t;
        }
        if washes {
            if t - washed > 4. {
                r.events.push((t, "washes"));
            }
            washed = t;
        }
        if want == 6 && m.how() != 16 {
            if !matches!(r.events.iter().rev().find(|e| e.1 == "dance"), Some(e) if t - e.0 < 12.) {
                r.events.push((t, "dance"));
            }
        }
        if held && !held0 {
            r.events.push((t, "caught a fly"));
        }
        held0 = held;
        if b.hangs() {
            let drop = mood.starts_with("Drop") || mood.starts_with("Hang");
            if drop && !drop0 && t > 2. {
                r.events.push((t, "came down on a thread"));
            }
            drop0 = drop;
        }
        if want == 3 && !matches!(r.events.last(), Some(e) if e.1 == "fell asleep") {
            if !r
                .events
                .iter()
                .any(|e| e.1 == "fell asleep" && t - e.0 < 60.)
            {
                r.events.push((t, "fell asleep"));
            }
        }
        if (want == 2 || want == 8)
            && !r
                .events
                .iter()
                .any(|e| (e.1 == "runs away" || e.1 == "answers the call") && t - e.0 < 8.)
        {
            r.events.push((
                t,
                if want == 2 {
                    "runs away"
                } else {
                    "answers the call"
                },
            ));
        }
        mood0 = mood;
        let busy = !b.calm()
            || v > 0.15
            || grew
            || fly.as_ref().map_or(false, |f| f.moves())
            || r.events.len() > before;
        if t < 150. {
            if busy {
                dull = 0.;
                r.moving += dt;
            } else {
                dull += dt;
                if dull > r.boring.0 {
                    r.boring = (dull, t - dull);
                }
            }
        } else if v > 0.3 {
            r.after += dt;
        }
        if shoot && r.shots.len() < 6 {
            let k_ = r.shots.len();
            let due = match k_ {
                0 => i == 4,
                1 => i == 45,
                2 => i == 90,
                3 => meet_t > 0. && t > meet_t + 1.2,
                4 => wave_t > 0. && t > wave_t + 1.0,
                _ => fly.as_ref().map_or(false, |f| f.does == Does::Held),
            };
            if due {
                r.shots.push(picture(&mut s, &*b, q));
            }
        }
    }
    r.log = debut.log.clone();
    r
}
/// the screen at half size, the animal and an arrow where the mouse is
fn picture(s: &mut Stage, b: &dyn Animal, mouse: P) -> Vec<u8> {
    s.draw(b, 4, (0, 0), None);
    let (a, t) = s.sheet();
    let mut px = vec![0u8; (a * t * 4) as usize];
    px.copy_from_slice(&s.pixels());
    let (x0, y0) = (s.cell0.0 * s.cw, s.cell0.1 * s.cw * 2);
    let mut out = vec![0u8; 960 * 540 * 3];
    for y in 0..540i32 {
        for x in 0..960i32 {
            let mut c = [34f32, 30., 26.];
            let (sx, sy) = (x * 2 - x0, y * 2 - y0);
            if sx >= 0 && sy >= 0 && sx < a - 1 && sy < t - 1 {
                let mut add = [0f32; 4];
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let o = (((t - 1 - sy - dy) * a + sx + dx) * 4) as usize;
                    for j in 0..4 {
                        add[j] += px[o + j] as f32 / 4.;
                    }
                }
                for j in 0..3 {
                    c[j] = add[j] + c[j] * (1. - add[3] / 255.);
                }
            }
            let (u, v) = (x * 2 - mouse.0 as i32, y * 2 - mouse.1 as i32);
            if v >= 0 && v < 34 && u >= 0 && u <= v * 2 / 3 {
                c = [255., 255., 255.];
            }
            if x == 0 || y == 0 {
                c = [120.; 3];
            }
            let z = (((539 - y) * 960 + x) * 3) as usize;
            for j in 0..3 {
                out[z + j] = c[j].min(255.) as u8;
            }
        }
    }
    out
}
pub fn report(g: &crate::gl::Gl, make: impl Fn(i32, u64) -> Box<dyn Animal>, file: &str) {
    let env = |n: &str| std::env::var(n).ok();
    let who = [
        "tarantula",
        "widow",
        "hanging widow",
        "harvestman",
        "jumper",
        "huntsman",
    ];
    let base = Case {
        kind: 0,
        real: false,
        calm: true,
        own: 0,
        may: 15,
        age: 0.,
        short: false,
        on: env("OFF").is_none(),
        scare: false,
        call: false,
        secs: 200.,
        seed: env("SEED").and_then(|x| x.parse().ok()).unwrap_or(5),
    };
    let line = |k: Case, r: &Run| {
        let mut first: Vec<&str> = r.events.iter().filter(|e| e.0 < 60.).map(|e| e.1).collect();
        first.sort();
        first.dedup();
        let mut all: Vec<&str> = r
            .events
            .iter()
            .filter(|e| e.0 < 150.)
            .map(|e| e.1)
            .collect();
        all.sort();
        all.dedup();
        let fly = r.events.iter().find(|e| e.1 == "fly").map_or(-1., |e| e.0);
        let ate = r.events.iter().find(|e| e.1 == "ate").map_or(-1., |e| e.0);
        println!("{} {} {} {}: different in 60 s {}, in 150 s {}; dull up to {:.0} s (from {:.0}); busy {:.0}%; fly {fly:.0}, ate {ate:.0}", if k.on { "NOW" } else { "was" }, who[k.kind], if k.real { "real" } else { "toon" }, if k.calm { "mouse moves" } else { "mouse stands" }, first.len(), all.len(), r.boring.0, r.boring.1, r.moving / k.secs.min(150.) * 100.);
    };
    let tl = |r: &Run| {
        println!(
            "    washes {}, to the mouse {}; planned: {}\n    {}",
            r.events
                .iter()
                .filter(|e| e.0 < 150. && e.1 == "washes")
                .count(),
            r.log.iter().filter(|e| e.1 == "to the mouse").count(),
            r.log
                .iter()
                .map(|e| format!("{:.0} {}", e.0, e.1))
                .collect::<Vec<_>>()
                .join(" · "),
            r.events
                .iter()
                .map(|e| format!("{:.0} {}", e.0, e.1))
                .collect::<Vec<_>>()
                .join(" | ")
        )
    };
    match env("SCEN").as_deref() {
        None => {
            let kinds: Vec<usize> =
                env("KIND").map_or((0..6).collect(), |x| vec![x.parse().unwrap()]);
            for kind in kinds {
                for real in [false, true] {
                    for calm in [false, true] {
                        for on in [false, true] {
                            if !on && !calm {
                                continue;
                            }
                            let k = Case {
                                kind,
                                real,
                                calm,
                                on,
                                ..base
                            };
                            let r = play(g, &make, k, false);
                            line(k, &r);
                            if env("TL").is_some() && on {
                                tl(&r);
                            }
                        }
                    }
                }
            }
        }
        Some("cases") => {
            let kind: usize = env("KIND").and_then(|x| x.parse().ok()).unwrap_or(0);
            for (name, k) in [
                (
                    "a fright at 20 s",
                    Case {
                        scare: true,
                        ..base
                    },
                ),
                ("a double click at 20 s", Case { call: true, ..base }),
                ("coward", Case { own: 3, ..base }),
                ("sleepyhead", Case { own: 6, ..base }),
                ("evil", Case { own: 1, ..base }),
                ("no dancing, no stalking", Case { may: 10, ..base }),
                ("200 minutes lived", Case { age: 200., ..base }),
                (
                    "the kind changed",
                    Case {
                        short: true,
                        ..base
                    },
                ),
            ] {
                let k = Case {
                    kind,
                    secs: 90.,
                    ..k
                };
                let r = play(g, &make, k, false);
                println!("-- {name}");
                line(k, &r);
                tl(&r);
            }
        }
        _ => {}
    }
    if file.ends_with(".bmp") {
        let mut all = vec![];
        for real in [false, true] {
            let r = play(
                g,
                &make,
                Case {
                    real,
                    calm: false,
                    secs: 90.,
                    ..base
                },
                true,
            );
            tl(&r);
            all.push(r.shots);
        }
        let (w, h) = (960 * 4, 540 * 3);
        let mut o = vec![0u8; w * h * 3];
        for (row, shots) in all.iter().enumerate() {
            for (i, p) in shots.iter().enumerate() {
                let (col, line_) = (row * 2 + i % 2, i / 2);
                for y in 0..540 {
                    let z = ((h - (line_ + 1) * 540 + y) * w + col * 960) * 3;
                    o[z..z + 960 * 3].copy_from_slice(&p[y * 960 * 3..(y + 1) * 960 * 3]);
                }
            }
        }
        crate::fly::bmp(file, w, h, &o);
    }
}
