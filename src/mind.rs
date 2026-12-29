// A brain of plain rules, with no network in it: narrow senses, a memory of places, habits towards the person, and wants that argue with each other.
// It knows only what it has noticed. Everything it learns is a few hundred numbers in a text file.
use crate::{
    beast::Animal,
    math::*,
    mode::{Mode, BORN},
    stage::Stage,
};
use std::sync::atomic::{AtomicI32, Ordering::Relaxed};
const W: usize = 16;
const H: usize = 9;
const N: usize = W * H;
pub static TRUST: AtomicI32 = AtomicI32::new(0);
pub static WANT: AtomicI32 = AtomicI32::new(0);
/** minutes lived together */
pub static AGE: AtomicI32 = AtomicI32::new(0);
pub const WANTS: [&str; 9] = [
    "sits and listens",
    "hunts",
    "flees",
    "sleeps",
    "explores a new place",
    "goes home",
    "dances",
    "comes to you",
    "answers your call",
];
/// how the species feels the world: how far it sees, how wide (radians to each side), how well it feels trembling, how it likes to sit at home, to wander, the dark
struct Sense {
    sight: f32,
    wide: f32,
    feel: f32,
    sit: f32,
    roam: f32,
    dark: f32,
}
/// how far it notices a fly
pub fn sight(kind: usize) -> f32 {
    SENSE[kind].sight * 3.
}
const SENSE: [Sense; 8] = [
    Sense {
        sight: 3.2,
        wide: 1.7,
        feel: 1.0,
        sit: 0.30,
        roam: 0.55,
        dark: 0.4,
    },
    Sense {
        sight: 3.6,
        wide: 1.9,
        feel: 0.8,
        sit: 0.18,
        roam: 0.8,
        dark: 1.0,
    },
    Sense {
        sight: 4.0,
        wide: 3.2,
        feel: 1.0,
        sit: 0.35,
        roam: 0.45,
        dark: 0.6,
    },
    Sense {
        sight: 1.8,
        wide: 3.2,
        feel: 0.7,
        sit: 0.0,
        roam: 1.5,
        dark: 0.3,
    },
    Sense {
        sight: 5.5,
        wide: 2.9,
        feel: 0.6,
        sit: 0.05,
        roam: 1.7,
        dark: 0.0,
    },
    Sense {
        sight: 5.0,
        wide: 3.0,
        feel: 1.2,
        sit: 0.20,
        roam: 0.9,
        dark: 0.8,
    },
    Sense {
        sight: 3.0,
        wide: 2.0,
        feel: 1.0,
        sit: 0.5,
        roam: 0.6,
        dark: 0.3,
    },
    Sense {
        sight: 2.0,
        wide: 3.2,
        feel: 1.0,
        sit: 0.8,
        roam: 0.2,
        dark: 0.2,
    },
];
/// what it was born like. The wants are pushed, nothing is ordered; the memory goes on working, so even an evil one can be tamed
pub const SELVES: [&str; 7] = [
    "Its own, as the species has",
    "Evil",
    "Kind",
    "Coward",
    "Curious",
    "Clown",
    "Sleepyhead",
];
/// bold, shy, merry, lazy instead of those of the species; how fast it gets hungry and how hungry it always is; how it takes good and bad; where its trust is drawn; how long it fears a place; how it likes to wander, to sit; how willingly it comes to look at you; how often it plays the fool
struct Own {
    t: Option<[f32; 4]>,
    eat: f32,
    least: f32,
    good: f32,
    bad: f32,
    base: f32,
    fears: f32,
    roam: f32,
    sit: f32,
    greet: f32,
    fool: f32,
}
const OWN: [Own; 7] = [
    Own {
        t: None,
        eat: 1.,
        least: 0.,
        good: 1.,
        bad: 1.,
        base: 0.,
        fears: 1.,
        roam: 1.,
        sit: 0.,
        greet: 0.,
        fool: 170.,
    },
    Own {
        t: Some([1.7, 0.30, 0.05, 0.15]),
        eat: 6.,
        least: 0.45,
        good: 0.35,
        bad: 1.4,
        base: -0.5,
        fears: 0.3,
        roam: 1.2,
        sit: -0.1,
        greet: -0.4,
        fool: 90.,
    },
    Own {
        t: Some([0.10, 0.20, 0.45, 0.30]),
        eat: 0.5,
        least: 0.,
        good: 3.,
        bad: 0.4,
        base: 0.5,
        fears: 0.5,
        roam: 1.,
        sit: 0.,
        greet: 0.35,
        fool: 120.,
    },
    Own {
        t: Some([0.0, 1.70, 0.08, 0.30]),
        eat: 0.7,
        least: 0.,
        good: 0.6,
        bad: 1.5,
        base: -0.15,
        fears: 2.2,
        roam: 0.30,
        sit: 0.25,
        greet: -0.3,
        fool: 90.,
    },
    Own {
        t: Some([0.35, 0.25, 0.20, 0.10]),
        eat: 1.,
        least: 0.,
        good: 1.3,
        bad: 0.7,
        base: 0.1,
        fears: 0.5,
        roam: 3.2,
        sit: -0.25,
        greet: 0.75,
        fool: 170.,
    },
    Own {
        t: Some([0.25, 0.25, 1.50, 0.15]),
        eat: 1.,
        least: 0.,
        good: 1.5,
        bad: 0.7,
        base: 0.2,
        fears: 0.7,
        roam: 1.,
        sit: -0.1,
        greet: 0.2,
        fool: 28.,
    },
    Own {
        t: Some([0.05, 0.25, 0.08, 1.70]),
        eat: 0.4,
        least: 0.,
        good: 1.,
        bad: 0.8,
        base: 0.1,
        fears: 1.,
        roam: 0.25,
        sit: 0.2,
        greet: -0.1,
        fool: 90.,
    },
];
/// what is asked before it forgets everything: the more it is used to you, the harder it is to say yes
pub fn farewell(she: bool, evil: bool) -> String {
    let (t, h) = (TRUST.load(Relaxed), AGE.load(Relaxed) / 60);
    if crate::lang::speaks_ukrainian() {
        let (he, a) = if she {
            ("Вона", "а")
        } else {
            ("Він", "")
        };
        let s = if evil && t < 20 {
            format!(
                "{he} {} на весь світ, але до тебе вже {}.\nПросто не показує.",
                if she { "зла" } else { "злий" },
                if she {
                    "почала звикати"
                } else {
                    "почав звикати"
                }
            )
        } else if t >= 55 {
            format!("{he} впізнає тебе й сам{a} приходить, коли ти поруч.\nПісля цього ти станеш для {} чужим.", if she { "неї" } else { "нього" })
        } else if t >= 20 {
            format!(
                "{he} щойно {} тебе боятися.\nІ цього теж не згадає.",
                if she {
                    "перестала"
                } else {
                    "перестав"
                }
            )
        } else if t < -25 {
            format!(
                "{he} тебе боїться, і {} є чого.\nАле раптом ви ще потоваришуєте?",
                if she { "їй" } else { "йому" }
            )
        } else {
            format!("{he} ще придивляється до тебе й запам'ятовує кожен куток.\nДім, тихі місця, ти: усе зникне.")
        };
        format!(
            "{s}{}\n\nНалаштування не зміняться. Хай забуде тебе?",
            if h > 0 {
                format!("\n\nПрожито разом: {h} год.")
            } else {
                String::new()
            }
        )
    } else {
        let s = if evil && t < 20 {
            "It is angry with the whole world, but it was getting used to you.\nIt just does not show it."
        } else if t >= 55 {
            "It knows you and comes by itself when you are near.\nAfter this you will be a stranger."
        } else if t >= 20 {
            "It has only just stopped being afraid of you.\nIt will not remember that either."
        } else if t < -25 {
            "It is afraid of you, and it has its reasons.\nBut what if you could still be friends?"
        } else {
            "It is still looking closely at you and learning every corner.\nIts home, the quiet places, you: all will be gone."
        };
        format!(
            "{s}{}\n\nThe settings stay as they are. Let it forget you?",
            if h > 0 {
                format!("\n\nLived together: {h} h.")
            } else {
                String::new()
            }
        )
    }
}
/// for the menu: what it thinks of you and what it wants now
pub fn status() -> String {
    let t = TRUST.load(Relaxed);
    let w = WANTS[WANT.load(Relaxed) as usize];
    let how = crate::lang::pick;
    format!(
        "{} {t}% ({}), {}",
        how("Довіра до тебе:", "Trusts you:"),
        if t < -25 {
            how("дикий", "wild")
        } else if t < 20 {
            how("придивляється", "looks closely")
        } else if t < 55 {
            how("звик", "is used to you")
        } else {
            how("ручний", "tame")
        },
        crate::lang::tr(w)
    )
}
pub struct Mind {
    /** just picked in the settings */
    picked: bool,
    /** the real program, not a check: the first minutes may be shown */
    pub show: bool,
    /** they have been begun */
    shown: bool,
    /** how much of the little one's funnel is spun */
    pub silk: f32,
    /** the mouth of the little one's funnel */
    pub den: Option<(f32, f32)>,
    /** the end of the thread it is spinning */
    pub tip: Option<(f32, f32)>,
    /** its funnel is not there yet: set by the program, the checks find it whole */
    pub unspun: bool,
    /** the thread it goes to mend: which, where, how hard it pulls */
    pub rim: Option<(f32, f32)>,
    pub pick: usize,
    pub tug: f32,
    /** the one thing it has been told to do, see house::Life */
    pub only: i32,
    lurk: Option<crate::huntsman::Lurk>,
    /** the house spider lives by its own rules */
    house: Option<crate::house::Life>,
    /// what stays: fear and comfort of places, trust from -1 to 1, how used it is to a mouse that rushes about
    pub fear: [f32; N],
    pub cosy: [f32; N],
    pub trust: f32,
    pub used: f32,
    pub hunger: f32,
    pub age: f32,
    /** lives like a real one: no dances, no waving, more sitting */
    pub real: bool,
    /** a fly is near and it hunts: nothing else matters */
    pub busy: bool,
    /** seconds it still sits after a meal */
    pub full: f32,
    /** seconds the first show decides for it, see debut.rs */
    pub hold: f32,
    eye: f32,
    stare: f32,
    bored: f32,
    gaze: crate::fly::Gaze,
    hard: f32,
    alarm: f32,
    curious: f32,
    tired: f32,
    quiet: f32,
    still: f32,
    speed: f32,
    was: (f32, f32),
    seen: (f32, f32),
    pub sure: f32,
    last: f32,
    since: f32,
    met: f32,
    danced: f32,
    fresh: bool,
    think: f32,
    again: f32,
    reached: f32,
    mode: Mode,
    how: i32,
    /** where somebody is typing, on the screen */
    pub typing: Option<(f32, f32)>,
    /** sits in its cobweb or hangs: it only turns there */
    pub nested: bool,
    /** seconds it has been watching the typing, 0: not; what it does about it: 1 looks, 2 comes nearer, 3 backs off, 4 steps off the line */
    peek: f32,
    react: u8,
    ended: f32,
    rest: f32,
    caret: (f32, f32),
    walk: Option<(V, f32)>,
    goal: Option<(f32, f32)>,
    pub want: usize,
    pub came: i32,
    dice: Dice,
}
/// Typing is told by the text cursor alone: it has moved several times within the last two seconds. Asked a few times a second
#[derive(Default)]
pub struct Typing {
    was: Option<(f32, f32)>,
    t: f32,
    moves: [f32; 3],
}
impl Typing {
    pub fn see(&mut self, caret: Option<(f32, f32)>, dt: f32) -> Option<(f32, f32)> {
        self.t += dt;
        match (caret, self.was) {
            (Some(a), Some(b)) if a != b => self.moves = [self.moves[1], self.moves[2], self.t],
            (None, _) => self.moves = [0.; 3],
            _ => {}
        }
        self.was = caret;
        caret.filter(|_| self.moves[0] > 0. && self.t - self.moves[0] <= 2.)
    }
}
impl Mind {
    /// Somebody types: it notices, stands still, turns and watches from afar; maybe comes a little nearer, a coward backs off, a sleepy one does not care. Never on the line, and
    /// off it if it stands there. Hunting, fright, sleep, a call and a dance come first. None: typing is none of its business now
    fn watch_typing(
        &mut self,
        kind: usize,
        me_: usize,
        b: &mut dyn Animal,
        s: &mut Stage,
        whole: (i32, i32),
        dt: f32,
    ) -> Option<Option<(f32, f32)>> {
        self.rest -= dt;
        let free = matches!(self.want, 0 | 4 | 5)
            && self.alarm < 0.4
            && self.hold <= 0.
            && !self.busy
            && !b.washes();
        if let Some(at) = self.typing {
            self.caret = at;
            self.ended = 0.;
        } else {
            self.ended += dt;
        }
        if !free
            || self.peek > if self.react == 4 { 7. } else { 12. }
            || self.peek > 0. && self.ended > 3.
        {
            if self.peek > 0. {
                self.peek = 0.;
                self.gaze.drop();
            }
            return None;
        }
        let at = self.caret;
        let body = s.world_of(b);
        let c = s.world(at.0, at.1)?;
        let d = (body - c).flat().len(); /* it covers the line: by what is seen on the screen, not by the floor */
        let on_it = {
            let me = s.pixel(body);
            (me.0 - at.0).abs() < 3.5 * s.unit
                && (me.1 - at.1).abs() < 2.5 * s.unit
                && !self.nested
                && self.typing.is_some()
        };
        if self.peek == 0. {
            if self.typing.is_none() || !on_it && self.rest > 0. {
                return None;
            }
            let x = self.dice.one();
            self.react = if on_it {
                4 /* only steps off: that is not one of its rare looks */
            } else if me_ == 6 {
                0
            } else if self.nested {
                1
            } else if me_ == 3 {
                3
            } else if me_ == 4 || me_ == 0 && kind == 4 {
                2
            } else if me_ == 1 {
                1
            } else if kind == 0 {
                if x < 0.75 {
                    0
                } else {
                    1
                }
            } else if x < 0.35 {
                2
            } else {
                1
            };
            if !on_it {
                self.rest = self.dice.from(60., 120.);
            }
            self.walk = None;
            if self.react == 0 {
                return None;
            }
        } else if on_it && self.react < 3 {
            self.react = 4;
            self.walk = None;
            self.peek = 0.6;
        }
        self.peek += dt;
        b.stay(true);
        if self.peek < 0.6 {
            b.drive(
                body,
                0.,
                body + V(b.face().cos(), b.face().sin(), 0.) * 3.,
                0.04,
            );
            b.alert(0.8);
            return Some(None);
        }
        // one walk in an episode: off the line or away (3), or nearer (2) after it has watched for a while
        let far = if self.react == 2 {
            6.5
        } else if me_ == 3 && self.react == 3 {
            11.
        } else {
            7.
        };
        if self.walk.is_none()
            && (self.react >= 3 && d < far - 0.5 || self.react == 2 && self.peek > 2. && d > 8.5)
        {
            if let Some(go) = Self::aside(s, at, s.pixel(body), far, whole) {
                self.walk = Some((s.world(go.0, go.1)?, self.peek));
                return Some(Some(go));
            }
        }
        if let Some((to, since)) = self.walk {
            if (to - body).flat().len() > 0.8 && self.peek - since < 5. {
                return Some(None);
            }
        }
        let (look, _) = {
            self.gaze.lazy = kind == 3;
            self.gaze.step(b, body, c - body, 0.06, dt)
        };
        b.drive(body, 0., look, 0.);
        b.alert(0.7);
        Some(None)
    }
    /// a place `far` from the text cursor on the side where it already is, and well above or below the line, so that what is being written stays seen
    fn aside(
        s: &Stage,
        at: (f32, f32),
        me: (f32, f32),
        far: f32,
        whole: (i32, i32),
    ) -> Option<(f32, f32)> {
        let c = s.world(at.0, at.1)?;
        let (x, y) = (me.0 - at.0, me.1 - at.1);
        let l = x.hypot(y).max(1.);
        let (x, y) = (x / l, y / l);
        let (w, h) = (whole.0 as f32, whole.1 as f32);
        for (x, y) in [(x, y), (x, -y), (-x, y), (-x, -y)] {
            let y = if y.abs() < 0.75 {
                0.75f32.copysign(y)
            } else {
                y
            };
            let x = x.signum() * (1. - y * y).max(0.).sqrt();
            let q = (
                (at.0 + x * far * s.unit).clamp(w * 0.08, w * 0.92),
                (at.1 + y * far * s.unit).clamp(h * 0.12, h * 0.85),
            );
            if s.world(q.0, q.1)
                .map_or(false, |p| (p - c).flat().len() > 5.5)
            {
                return Some(q);
            }
        }
        None
    }
}
impl Mind {
    pub fn new(seed: u64) -> Mind {
        Mind {
            hard: 0.,
            picked: false,
            show: false,
            shown: false,
            silk: 1.,
            den: None,
            tip: None,
            unspun: false,
            rim: None,
            pick: 0,
            tug: 0.,
            only: 0,
            lurk: None,
            house: None,
            fear: [0.; N],
            cosy: [0.; N],
            trust: 0.,
            used: 0.,
            hunger: 0.3,
            age: 0.,
            real: false,
            busy: false,
            full: 0.,
            hold: 0.,
            eye: 0.,
            stare: 0.,
            bored: 0.,
            gaze: Default::default(),
            alarm: 0.,
            curious: 0.4,
            tired: 0.,
            quiet: 0.,
            still: 0.,
            speed: 0.,
            was: (-1., -1.),
            seen: (0., 0.),
            sure: 0.,
            last: 9.,
            since: 0.,
            met: 60.,
            danced: 12.,
            fresh: true,
            think: 0.,
            again: 0.,
            reached: 0.,
            mode: Mode::default(),
            how: 4,
            typing: None,
            nested: false,
            peek: 0.,
            react: 0,
            ended: 0.,
            rest: 0.,
            caret: (0., 0.),
            walk: None,
            goal: None,
            want: 0,
            came: 0,
            dice: Dice(seed | 1),
        }
    }
    pub fn text(&self) -> String {
        [self.trust, self.used, self.hunger]
            .iter()
            .chain(&self.fear)
            .chain(&self.cosy)
            .chain([&self.age])
            .map(|x| format!("{x:.3}"))
            .collect::<Vec<_>>()
            .join(" ")
    }
    pub fn read(&mut self, s: &str) {
        let v: Vec<f32> = s
            .split_whitespace()
            .filter_map(|x| x.parse().ok())
            .filter(|x: &f32| x.is_finite())
            .collect();
        if v.len() < 3 + 2 * N {
            return;
        }
        self.age = v.get(3 + 2 * N).copied().unwrap_or(0.).max(0.);
        self.fresh = false;
        self.trust = v[0].clamp(-1., 1.);
        self.used = v[1].clamp(0., 1.);
        self.hunger = v[2].clamp(0., 1.);
        for i in 0..N {
            self.fear[i] = v[3 + i].clamp(0., 2.);
            self.cosy[i] = v[3 + N + i].max(0.);
        }
    }
    fn cell(p: (f32, f32), whole: (i32, i32)) -> usize {
        let f = |v: f32, w: i32, n: usize| {
            ((v / w as f32 * n as f32) as i32).clamp(0, n as i32 - 1) as usize
        };
        f(p.1, whole.1, H) * W + f(p.0, whole.0, W)
    }
    fn middle(&mut self, i: usize, whole: (i32, i32)) -> (f32, f32) {
        let (a, b) = (self.dice.from(0.25, 0.75), self.dice.from(0.25, 0.75));
        (
            ((i % W) as f32 + a) / W as f32 * whole.0 as f32,
            ((i / W) as f32 + b) / H as f32 * whole.1 as f32,
        )
    }
    /// something bad happened here: the place and a little of the places round it
    fn mark(&mut self, i: usize, much: f32) {
        for j in 0..N {
            let d = ((i % W) as f32 - (j % W) as f32).hypot((i / W) as f32 - (j / W) as f32);
            if d < 1.8 {
                self.fear[j] = (self.fear[j] + much * (-d * d / 1.6).exp()).min(2.);
            }
        }
    }
    /// home: where it has been sitting in peace, and nobody frightened it
    pub fn home(&self) -> Option<usize> {
        let v = |i: usize| self.cosy[i] - 90. * self.fear[i];
        let i = (0..N).max_by(|a, b| v(*a).total_cmp(&v(*b)))?;
        if v(i) > 20. {
            Some(i)
        } else {
            None
        }
    }
    /// so frightened just now that it may let fall what it carries
    pub fn startled(&self) -> bool {
        self.want == 2 && (self.alarm > 1.35 || self.how == 9)
    }
    pub fn nudge(&mut self, want: usize, how: i32, hold: f32) {
        self.wants(want, how, None);
        self.hold = hold;
        self.think = 1.;
        if want == 6 {
            self.danced = 60.;
        }
        if want == 7 {
            self.met = 0.;
        }
        if want == 3 {
            self.tired = self.tired.max(0.8);
        }
    }
    /// nothing is wanted any more: let it choose for itself
    pub fn free(&mut self) {
        self.wants(0, 4, None);
        self.think = 0.;
    }
    /// picked in the settings: what it was after before is forgotten
    pub fn arrive(&mut self) {
        self.free();
        self.picked = true;
    }
    /// frightened or called: not the time to show anything
    pub fn uneasy(&self) -> bool {
        self.alarm > 0.4 || matches!(self.want, 2 | 8)
    }
    pub fn how(&self) -> i32 {
        self.how
    }
    pub fn no_dance(&mut self) {
        self.danced = self.danced.max(8.);
    }
    fn wants(&mut self, want: usize, how: i32, goal: Option<(f32, f32)>) {
        self.want = want;
        self.how = how;
        self.goal = goal;
        self.since = 0.;
        self.again = 0.;
        self.reached = 0.;
    }
    /// the little one: afraid of the mouse whatever its nature and however used to you; only trust and age are remembered
    fn at_home(
        &mut self,
        own: usize,
        b: &mut dyn Animal,
        s: &mut Stage,
        mouse: (f32, f32),
        whole: (i32, i32),
        click: Option<(f32, f32)>,
        dt: f32,
    ) {
        let seed = (self.dice.one() * 1e9) as u64;
        let unspun = self.unspun;
        let l = self.house.get_or_insert_with(|| {
            let mut l = crate::house::Life::new(seed);
            if unspun {
                l.silk = 0.;
            }
            l
        });
        l.nature(own);
        l.only = self.only;
        l.typing = self.typing;
        l.home = self.den;
        l.tip = self.tip;
        l.rim = self.rim;
        // only one that has never lived here before
        if self.show && !std::mem::replace(&mut self.shown, true) && self.age < 3. {
            l.debut();
        }
        if std::mem::take(&mut self.picked) {
            l.arrive();
        }
        if self.fresh {
            self.fresh = false;
            self.trust = OWN[own].base;
        }
        let me = s.pixel(s.world_of(b));
        if let Some(c) = click {
            if (c.0 - me.0).hypot(c.1 - me.1) < 2.5 * s.unit {
                l.scare();
            } else if self.only == 4 {
                l.call(c, whole);
            }
        }
        let hunting = self.busy;
        if !hunting {
            b.fear(None);
            b.sleep(false);
            b.dance(false);
            b.shake(false);
            b.meme(0);
            b.stay(true);
        }
        // while it cleans itself nothing but the mouse moves it
        let busy_washing = b.washes() && (mouse.0 - me.0).hypot(mouse.1 - me.1) > 20. * s.unit;
        l.step(b, s, Some(mouse), whole, hunting || busy_washing, dt);
        self.silk = l.silk;
        (self.pick, self.tug) = (l.pick, l.tug);
        use crate::house::Act;
        self.want = match l.act {
            Act::Flinch | Act::Flee | Act::Rear | Act::Still | Act::Back => 2,
            _ if hunting => 1,
            Act::Stalk => 1,
            Act::Dance => 6,
            Act::Sleep => 3,
            Act::Run | Act::Turn | Act::Peek | Act::Circle => 4,
            _ => 0,
        };
        self.hunger = (self.hunger + dt / 600.).min(1.);
        self.age += dt / 60.;
        AGE.store(self.age as i32, Relaxed);
        TRUST.store((self.trust * 100.) as i32, Relaxed);
        WANT.store(self.want as i32, Relaxed);
    }
    /// trust grows by a quiet mouse beside it and falls by every fright, at the same pace as for the big ones
    fn trusting(
        &mut self,
        own: usize,
        b: &dyn Animal,
        s: &Stage,
        mouse: (f32, f32),
        was: usize,
        dt: f32,
    ) {
        let me = s.pixel(s.world_of(b));
        let speed = if self.was.0 < 0. {
            0.
        } else {
            (mouse.0 - self.was.0).hypot(mouse.1 - self.was.1) / dt.max(1e-3)
        };
        self.was = mouse;
        self.speed += (speed - self.speed) * ez(dt, 8.);
        if self.want != 2
            && self.speed < 220.
            && (mouse.0 - me.0).hypot(mouse.1 - me.1) < 36. * s.unit
        {
            self.trust += dt * 0.0008 * OWN[own].good * (1. - self.trust);
        }
        // a coward whirls even at a quiet hand, but holds that much less against it: or it could never get used to one
        if self.want == 2 && was != 2 {
            let quiet = own == 3 && self.speed < 220.;
            self.trust -= 0.016 * OWN[own].bad * (1. + self.trust) * if quiet { 0.1 } else { 1. };
        }
        self.trust = (self.trust + (OWN[own].base - self.trust) * dt / 14400.).clamp(-1., 1.);
    }
    /// the cellar spider: its mind is its own (pholcus.rs); only trust and age are kept here
    fn by_itself(
        &mut self,
        own: usize,
        b: &mut dyn Animal,
        s: &Stage,
        mouse: (f32, f32),
        whole: (i32, i32),
        click: Option<(f32, f32)>,
        dt: f32,
    ) {
        if self.fresh {
            self.fresh = false;
            self.trust = OWN[own].base;
        }
        if self.show && !std::mem::replace(&mut self.shown, true) && self.age < 3. {
            b.first_minutes();
        }
        let was = self.want;
        self.want = b.own_ways(
            s,
            &crate::beast::Ways {
                trust: self.trust,
                mouse: Some(mouse),
                whole,
                click,
                typing: self.typing,
                own,
                only: self.only,
                dt,
            },
        );
        self.trusting(own, b, s, mouse, was, dt);
        self.hunger = (self.hunger + dt / 600.).min(1.);
        self.age += dt / 60.;
        AGE.store(self.age as i32, Relaxed);
        TRUST.store((self.trust * 100.) as i32, Relaxed);
        WANT.store(self.want as i32, Relaxed);
    }
    pub fn step(
        &mut self,
        kind: usize,
        may: i32,
        own: i32,
        b: &mut dyn Animal,
        s: &mut Stage,
        mouse: (f32, f32),
        whole: (i32, i32),
        click: Option<(f32, f32)>,
        dt: f32,
    ) -> Option<(f32, f32)> {
        s.camera();
        if b.hangs() {
            let at = s.pixel(s.world_of(b));
            b.nature_of(
                own,
                Some(((mouse.0 - at.0) / s.unit, (at.1 - mouse.1) / s.unit)),
            );
        }
        if b.thin() {
            self.by_itself(own.clamp(0, 6) as usize, b, s, mouse, whole, click, dt);
            return None;
        }
        if kind == crate::house::KIND as usize {
            self.at_home(own.clamp(0, 6) as usize, b, s, mouse, whole, click, dt);
            return None;
        }
        let far = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1);
        let body = s.world_of(b);
        let gap =
            |s: &Stage, c: (f32, f32)| s.world(c.0, c.1).map_or(99., |p| (p - body).flat().len());
        let me = s.pixel(body);
        let here = Self::cell(me, whole);
        let k = &SENSE[kind];
        let me_ = own.clamp(0, 6) as usize;
        let own = &OWN[me_];
        if self.fresh {
            self.fresh = false;
            self.trust = own.base;
        }
        let mut t = own.t.unwrap_or(BORN[kind]);
        for (i, v) in t.iter_mut().enumerate() {
            if may >> i & 1 == 0 {
                *v = 0.;
            }
        }
        if self.real && me_ != 5 && !b.hangs()
        /* on her thread a real one has one of them: she plucks her web */
        {
            t[2] = 0.;
        }
        let [bold, shy, merry, lazy] = t;
        // the senses: it sees only what moves, before it and near; it feels quick things and knocks from any side
        if self.was.0 < 0. {
            self.was = mouse;
        }
        let moved = far(mouse, self.was);
        self.was = mouse;
        self.speed += (moved / dt.max(1e-3) - self.speed) * ez(dt, 8.);
        if moved > 2. {
            self.quiet = 0.;
            self.still = 0.;
        } else {
            self.quiet += dt;
            self.still += dt;
        }
        let d = gap(s, mouse) / s.brisk(); /* a small one feels as far on the screen, or it would notice the mouse only when touched */
        let way = s.world(mouse.0, mouse.1).map_or(0., |p| {
            let q = p - body;
            around(q.1.atan2(q.0) - b.face()).abs()
        });
        let sees = self.speed > 40. && d < k.sight * 2.2 && way < k.wide;
        let feels = self.speed > 500. && d < 4.2 * k.feel || d < 1.3;
        if sees || feels {
            if self.sure <= 0. && self.alarm < 0.4 {
                b.notice();
            }
            self.seen = mouse;
            self.sure = 1.;
        } else {
            self.sure = (self.sure - dt / 6.).max(0.);
        }
        // what it learns from that
        let calm = 1. - self.used * 0.75;
        let kind_hand = 1. - 0.6 * self.trust;
        if feels && self.speed > 700. && self.want != 8 && shy > 0. {
            self.alarm += dt
                * (0.5 + shy)
                * 3.4
                * calm
                * kind_hand
                * ((self.speed - 600.) / 1500.).clamp(0., 1.);
            self.used += dt * 0.10 * (1. - self.used);
            self.hard = self.hard.max(((self.speed - 900.) / 2000.).clamp(0., 1.));
        }
        if d < 3.2 && self.speed < 220. && self.alarm < 0.4 {
            self.trust = self.trust + dt * 0.0008 * own.good * (1. - self.trust);
        }
        self.trust = (self.trust + (own.base - self.trust) * dt / 14400.).clamp(-1., 1.);
        self.used = (self.used - dt / 3600.).max(0.);
        self.alarm = (self.alarm - dt * 0.10).max(0.);
        self.hunger = (self.hunger + dt / 600. * own.eat).clamp(own.least, 1.);
        self.curious = (self.curious + dt / 70. * k.roam * own.roam).min(1.);
        self.met += dt;
        self.danced -= dt;
        self.since += dt;
        self.last += dt;
        self.tired = (self.tired
            + if self.want == 3 {
                -dt / if me_ == 6 { 200. } else { 70. }
            } else {
                dt / if me_ == 6 { 110. } else { 500. }
            })
        .clamp(0., 1.);
        if b.calm() && self.alarm < 0.2 {
            self.cosy[here] += dt * (1. - 0.7 * k.dark * s.day.clamp(0., 1.));
        }
        if self.think <= 0. {
            for x in &mut self.fear {
                *x *= 1. - 1. / (900. * own.fears);
            }
            for x in &mut self.cosy {
                *x *= 1. - 1. / 5400.;
            }
        }
        if let Some(c) = click {
            let g = gap(s, c);
            let twice = self.last < 0.5;
            self.last = 0.;
            if g < 1.25 {
                // touched: a wild one takes it badly, a tame one lets it pass
                self.trust -= 0.016 * own.bad * (1. + self.trust);
                self.used *= 0.9;
                if shy > 0. {
                    self.alarm += 1.1 - 0.9 * self.trust.max(0.);
                    self.hard = 1. - 0.6 * self.trust.max(0.);
                }
                self.seen = c;
                self.sure = 1.;
                if self.alarm > 1. && me_ != 1 {
                    self.mark(here, 0.3);
                    self.wants(2, 2, None);
                    return Some(c);
                }
            } else if twice {
                self.came += 1;
                let stop = ((0.35 - self.trust) * 2.4).clamp(0., 2.4);
                let f = (1. - stop / g).max(0.);
                self.wants(
                    8,
                    4,
                    Some((me.0 + (c.0 - me.0) * f, me.1 + (c.1 - me.1) * f)),
                );
                self.sure = 1.;
                self.seen = c;
            } else if g < 9. * k.feel {
                self.seen = c;
                self.sure = self.sure.max(0.5);
                self.curious = (self.curious + 0.05).min(1.);
            }
        }
        if self.alarm < 0.3 {
            self.hard = 0.;
        }
        /* one fright is one flight: without a ceiling two seconds of swinging the mouse kept it running for most of a minute, and each new run cost trust again */
        self.alarm = self.alarm.min(if me_ == 3 { 2.3 } else { 1.6 });
        if self.alarm > 1. && me_ == 1 {
            // an evil one does not run: it rears up, and then comes for you
            self.trust -= 0.014 * (1. + self.trust);
            self.alarm = 0.2;
            self.hunger = 1.;
            self.wants(1, 1, None);
            if d < 5. {
                b.caught();
            }
            return None;
        }
        if self.alarm > 1. && self.want != 2 {
            self.trust -= 0.010 * own.bad * (1. + self.trust);
            self.mark(here, 0.35);
            let x = self.dice.one();
            let how = if kind == 3 {
                if x < 0.35 {
                    9
                } else {
                    5
                }
            } else if kind == 1 && x < if self.real { 0.65 } else { 0.3 } {
                9
            } else {
                2
            };
            self.wants(2, how, None);
        }
        if kind == 5 && (self.want == 2 || self.lurk.is_some()) {
            let stirred = self.speed > 150. && d < 9.;
            let first = self.lurk.is_none();
            let l = self.lurk.get_or_insert_with(|| {
                crate::huntsman::Lurk::new(s.pixel(s.world_of(b)), whole, self.dice.from(3., 8.))
            });
            l.hard = l.hard.max(self.hard);
            self.hard = 0.;
            if first || !l.done(b, s, stirred, &mut self.dice, dt) {
                l.act(b, s);
                WANT.store(2, Relaxed);
                return None;
            }
            self.lurk = None;
            self.alarm = 0.;
            self.wants(0, 4, None);
        }
        // is it done with what it wanted?
        let g = self.goal.map(|c| gap(s, c));
        if g.map_or(false, |g| g < 0.7) {
            self.reached += dt;
        }
        let done = match self.want {
            0 => self.since > if kind == 5 { 10. } else { 5. },
            1 => self.sure <= 0. || self.since > 25.,
            2 => self.since > 6. && self.alarm < 0.75 || self.since > 14.,
            3 => self.tired < 0.05 || self.sure > 0.9 && self.alarm > 0.3,
            6 => self.mode.danced() >= if self.how == 8 { 1 } else { 2 } || self.since > 90.,
            7 => self.reached > 4.5 || self.since > 16.,
            8 => self.reached > 5. || self.since > 18.,
            _ => self.reached > 3. || self.since > 16.,
        };
        if self.want == 1 && d < 2. && self.sure > 0. && b.mood() == "Threat" {
            self.hunger = 0.;
            self.wants(0, 4, None);
        }
        if self.want == 4 && self.reached > 2.9 {
            self.curious = 0.;
        }
        if self.want == 8 && self.reached > 4.9 {
            self.trust += 0.022 * own.good * (1. - self.trust);
        }
        if self.want == 7 && self.reached > 0.6 && self.how == 4 && self.real {
            self.met = 0.;
        } else if self.want == 7 && self.reached > 0.6 && self.how == 4 {
            self.how = 16;
            self.met = 0.;
        } // it says hello with a leg
        if self.want == 8
            && self.reached > 1.2
            && self.how == 4
            && self.danced <= 0.
            && self.dice.one() < dt * merry * (0.5 + self.trust.max(0.))
        {
            self.wants(6, 8, None);
            self.danced = own.fool;
        }
        self.think -= dt;
        let prey = self.busy && !matches!(self.want, 2 | 8);
        if prey {
            self.want = 1;
            self.how = 4;
            self.goal = None;
            self.since = 0.;
            self.think = 0.3;
        }
        self.full = (self.full - dt).max(0.);
        self.hold = (self.hold - dt).max(0.);
        let sits = !prey
            && (self.full > 0. || b.washes() || b.habits())
            && self.alarm < 0.5
            && !matches!(self.want, 2 | 8);
        if sits {
            self.want = 0;
            self.how = 4;
            self.goal = None;
            self.since = 0.;
            self.think = 0.5;
        }
        if !prey
            && !sits
            && (self.hold <= 0. || matches!(self.want, 2 | 8))
            && (self.think <= 0. || done)
        {
            self.think = 1.;
            let home = self.home();
            let at_home = home.map_or(false, |h| {
                (h % W).abs_diff(here % W) <= 1 && (h / W).abs_diff(here / W) <= 1
            });
            let q = gap(s, self.seen);
            let mut v = [
                0.30 + if self.real { 0.22 * (1.6 - k.roam) } else { 0. }
                    + if at_home { k.sit + own.sit } else { 0. }
                    + 0.2 * self.tired,
                if self.sure > 0. && q < if kind == 5 { 14. } else { 6. } {
                    bold * self.hunger * (1.6 - 0.7 * self.trust.max(0.))
                } else {
                    0.
                },
                0.,
                lazy * (self.tired * self.tired * 2.2 + if self.quiet > 90. { 1.6 } else { 0. }),
                self.curious * 0.8,
                if home.is_some() && !at_home {
                    0.25 + 0.5 * self.alarm
                        + 0.35 * self.tired
                        + 0.6 * self.fear[here]
                        + 0.3 * k.sit
                } else {
                    0.
                },
                if self.danced <= 0. {
                    merry * (2.0 + 0.9 * self.trust)
                        + if self.real && b.hangs() && merry > 0.2 {
                            0.4 /* or the sitting of a real one always outweighs it */
                        } else {
                            0.
                        }
                } else {
                    0.
                },
                if self.trust + own.greet > 0.25
                    && self.sure > 0.05
                    && self.still > 1.2
                    && self.met > if me_ == 4 { 20. } else { 60. }
                    && q > 2.
                    && q < 9.
                {
                    0.45 + 0.5 * (self.trust + own.greet).min(1.)
                } else {
                    0.
                },
                0.,
            ];
            for x in v.iter_mut() {
                if *x > 0. {
                    *x += self.dice.from(-0.08, 0.08);
                }
            }
            if !done {
                v[self.want] = v[self.want].max(0.)
                    + if matches!(self.want, 2 | 6 | 7 | 8) {
                        9.
                    } else {
                        0.35
                    };
            }
            let next = (0..9).max_by(|a, b| v[*a].total_cmp(&v[*b])).unwrap();
            if done || next != self.want {
                let (how, goal) = match next {
                    1 => (1, None),
                    3 => (3, None),
                    6 => {
                        self.danced = own.fool + 14. + if self.real && b.hangs() { own.fool } else { 0. } /* plucking is all she has: not too often */;
                        (if self.dice.one() < 0.6 { 8 } else { 6 }, None)
                    }
                    4 => {
                        let most = self.cosy.iter().fold(20f32, |a, x| a.max(*x));
                        let mut best = (-9f32, here);
                        for _ in 0..14 {
                            let i = (self.dice.one() * N as f32) as usize % N;
                            if i % W == 0 || i % W == W - 1 || i / W == 0 || i / W == H - 1 {
                                continue;
                            }
                            let u =
                                self.dice.from(0., 0.6) - self.cosy[i] / most - 2.2 * self.fear[i];
                            if u > best.0 {
                                best = (u, i);
                            }
                        }
                        (4, Some(self.middle(best.1, whole)))
                    }
                    5 => {
                        let h = home.unwrap_or(here);
                        (4, Some(self.middle(h, whole)))
                    }
                    7 => {
                        let m = self.seen;
                        (
                            4,
                            Some((m.0 + if m.0 > me.0 { -1.7 } else { 1.7 } * s.unit, m.1)),
                        )
                    }
                    _ => (4, None),
                };
                self.wants(next, how, goal);
            }
        }
        self.age += dt / 60.;
        AGE.store(self.age as i32, Relaxed);
        TRUST.store((self.trust * 100.) as i32, Relaxed);
        WANT.store(self.want as i32, Relaxed);
        if prey {
            return None;
        }
        if sits {
            b.fear(None);
            b.sleep(false);
            b.dance(false);
            b.shake(false);
            b.meme(0);
            b.stay(true);
            return None;
        } /* something rushes about near by: it turns there and follows it with its face, and in the end gets used to it and looks away */
        self.bored -= dt;
        let quick = self.speed > if kind == 5 { 90. } else { 150. }
            && d < if kind == 5 { 10. } else { 7. }
            && self.bored <= 0.;
        self.eye = if quick {
            (self.eye.max(0.) + dt).min(1.2)
        } else {
            self.eye - dt * if self.eye > 0.2 { 1. } else { 3. }
        };
        if self.eye > 0.2
            && self.alarm < 0.4
            && matches!(self.want, 0 | 1 | 4 | 5)
            && self.hold <= 0.
            && click.is_none()
            && !b.hangs()
        {
            if let Some(p) = s.world(mouse.0, mouse.1) {
                let body = s.world_of(b);
                self.stare += dt;
                if self.stare > 7. {
                    self.bored = 15.;
                    self.eye = 0.;
                    self.stare = 0.
                }
                let (look, _) = {
                    self.gaze.lazy = kind == 3;
                    self.gaze.step(b, body, p - body, 0.06, dt)
                };
                b.stay(true);
                b.drive(body, 0., look, 0.);
                b.alert(0.8);
                return None;
            }
        } else {
            self.gaze.drop();
            if self.eye <= 0. {
                self.stare = (self.stare - dt * 0.5).max(0.);
            }
        }
        if click.is_some() {
            self.peek = 0.;
        } else if let Some(go) = self.watch_typing(kind, me_, b, s, whole, dt) {
            return go;
        }
        let c = self.mode.step(
            self.how,
            b,
            s,
            if self.sure > 0. {
                self.seen
            } else {
                (-9999., -9999.)
            },
            whole,
            None,
            dt,
        );
        if kind == 5 && self.want == 8 && self.reached <= 0. {
            b.rush(3.); /* called, it comes at a run */
        }
        b.stay(true);
        if c.is_some() {
            return c;
        }
        self.again -= dt;
        if let (Some(p), true) = (
            self.goal,
            self.again <= 0. && self.how == 4 && (!self.mode.rests() || self.want == 8),
        ) {
            self.again = 1.5;
            if self.reached == 0. && gap(s, p) > 1.3 {
                return Some(p);
            }
        }
        None
    }
}
#[test]
fn typing_is_a_caret_that_keeps_moving() {
    let mut k = Typing::default();
    let at = |x: f32| Some((x, 10.));
    assert!(
        k.see(at(1.), 0.25).is_none()
            && k.see(at(2.), 0.25).is_none()
            && k.see(at(3.), 0.25).is_none(),
        "two moves are not typing yet"
    );
    assert_eq!(k.see(at(4.), 0.25), at(4.));
    for _ in 0..5 {
        assert_eq!(k.see(at(4.), 0.25), at(4.));
    }
    for _ in 0..3 {
        k.see(at(4.), 0.25);
    }
    assert!(k.see(at(4.), 0.25).is_none(), "a caret that stands");
    for x in 5..9 {
        k.see(at(x as f32), 0.25);
    }
    assert!(
        k.see(None, 0.25).is_none() && k.see(at(9.), 0.25).is_none(),
        "a program with no caret wipes it"
    );
}
impl Mind {
    /// for the checks: what the little one is at, and in which scene of its first minutes
    /// for the checks: what it is doing at home
    pub fn chore(&self) -> u8 {
        self.house.as_ref().map_or(0, |l| l.chore)
    }
    /// so much of its funnel has been torn off
    pub fn rip(&mut self, loss: f32) {
        if let Some(l) = &mut self.house {
            l.silk = (l.silk - loss).max(0.);
            self.silk = l.silk;
        }
    }
    pub fn scene(&self) -> Option<String> {
        self.house.as_ref().map(|l| {
            l.show.map_or_else(
                || {
                    if l.doing.is_empty() {
                        format!("{:?}", l.act)
                    } else {
                        l.doing.to_string()
                    }
                },
                |p| format!("{:?} {}", l.act, p.step),
            )
        })
    }
}
