use crate::{
    beast::*,
    debut::{Cue, Debut, Scene},
    fly::{Does, Fly},
    gl::Gl,
    keep::*,
    lang::LANG,
    math::*,
    mind::{Mind, SELVES},
    stage::Stage,
    sys,
    web::{Quiet, Web},
};
use std::{sync::atomic::Ordering::Relaxed, time::Instant};
pub fn seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(7)
}
pub fn told<T: std::str::FromStr>(name: &str) -> Option<T> {
    std::env::var(name).ok()?.parse().ok()
}
pub type Place = (i32, i32, i32, i32);
fn letters(cw: i32, steps: i32) -> i32 {
    (cw + steps).clamp(4, 8)
}
pub fn wants_notice(terminal: bool, words: usize) -> bool {
    !terminal && words <= 2
}
fn too_small(w: i32, h: i32) -> bool {
    w < 64 || h < 64
}
/// how well the web is seen
pub const WEBS: [i32; 3] = [95, 165, 255];
/// the part of the picture to hand over again: what is drawn now and what was drawn before, and never nothing
fn changed(
    was: (usize, usize, usize, usize),
    new: (usize, usize, usize, usize),
) -> (usize, usize, usize, usize) {
    let d = (
        was.0.min(new.0),
        was.1.min(new.1),
        was.2.max(new.2),
        was.3.max(new.3),
    );
    if d.2 > d.0 && d.3 > d.1 {
        d
    } else {
        (0, 0, 1, 1)
    }
}
/// few letters: a small one would be lost on the dark
fn shine(light: i32, unit: f32) -> f32 {
    light as f32 / 100. * (1. + 0.5 * (1. - unit / 42.).max(0.))
}
/// how long the loop may sleep, ms
fn pause(flying: bool, calm: bool, speed: f32, turned: bool, real: bool) -> f32 {
    if flying {
        15.
    } else if calm {
        85.
    } else if speed > if real { 0.2 } else { 3.5 } || turned {
        // a turn is stepped at sixty a second: at thirty it would take twice as long
        15.
    } else {
        29.
    }
}
#[cfg(any(windows, test))]
pub fn glow(d: &[u8]) -> [u8; 256] {
    std::array::from_fn(|k| {
        (0.114 * d[k * 4] as f32 + 0.587 * d[k * 4 + 1] as f32 + 0.299 * d[k * 4 + 2] as f32) as u8
    })
}
/// how often a picture is ready and what it costs; the first second and a half does not count
#[derive(Default)]
struct Meter {
    frames: i32,
    spent: f64,
    from: f32,
}
#[derive(PartialEq, Debug)]
enum Lap {
    Warm,
    Going,
    Done(Cost),
}
#[derive(PartialEq, Debug)]
struct Cost {
    fps: f32,
    core: f64,
    secs: f32,
}
impl std::fmt::Display for Cost {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:.0} fps, {:.1}% of a core", self.fps, self.core)
    }
}
impl Meter {
    fn frame(&mut self, now: f32, test: f32, cpu: impl FnOnce() -> f64) -> Lap {
        if test <= 0. {
            return Lap::Going;
        }
        self.frames += 1;
        if now < 1.5 {
            *self = Meter {
                frames: 0,
                spent: cpu(),
                from: now,
            };
            Lap::Warm
        } else if now > test {
            let secs = now - self.from;
            Lap::Done(Cost {
                fps: self.frames as f32 / secs,
                core: (cpu() - self.spent) / secs as f64 * 100.,
                secs,
            })
        } else {
            Lap::Going
        }
    }
}
fn step_time(since: f32) -> f32 {
    since.min(0.05)
}
fn centred(window: (i32, i32), sheet: (i32, i32)) -> (i32, i32) {
    ((window.0 - sheet.0) / 2, (window.1 - sheet.1) / 2)
}
pub struct Room {
    pub s: Stage,
    b: Beast,
    cw: i32,
    size: (i32, i32, i32),
    begin: Instant,
    pub last: Instant,
    meter: Meter,
    test: f32,
}
impl Room {
    pub fn new(g: Gl, test: f32) -> Room {
        let b = Beast::new(tarantula(), V(0., 0., 0.), -1.1, seed());
        let begin = Instant::now();
        Room {
            s: Stage::new(g, &b, 1),
            b,
            cw: 5,
            size: (0, 0, 0),
            begin,
            last: begin,
            meter: Meter::default(),
            test,
        }
    }
    pub fn step(
        &mut self,
        (w, h): (i32, i32),
        more: i32,
        click: impl FnOnce() -> Option<(f32, f32)>,
    ) -> Option<(i32, i32)> {
        self.cw = letters(self.cw, more);
        if too_small(w, h) {
            sys::rest(100);
            self.last = Instant::now();
            return None;
        }
        if (w, h, self.cw) != self.size {
            self.size = (w, h, self.cw);
            self.s.size(w, h, self.cw, 0.);
        }
        let dt = step_time(self.last.elapsed().as_secs_f32());
        self.last = Instant::now();
        self.s.step(&mut self.b, dt, click());
        Some(centred((w, h), self.s.sheet()))
    }
    pub fn draw(&mut self, at: (i32, i32), window: Option<(i32, i32)>) {
        self.s.draw(&self.b, 1, at, window);
    }
    pub fn done(&mut self) -> bool {
        let now = self.begin.elapsed().as_secs_f32();
        let Lap::Done(cost) = self.meter.frame(now, self.test, sys::cpu) else {
            return false;
        };
        sys::say(&format!("window {}x{}: {cost}", self.size.0, self.size.1));
        true
    }
}
/// is it time to ask whether something lies over the whole screen: a hidden one does not need to know
fn asks_again(hidden: bool, now: f32, last: Option<f32>) -> bool {
    !hidden && last.is_none_or(|t| now - t > 0.7)
}
/// it is not on the screen now; a test goes on over a full screen too
fn away(hidden: bool, full: bool, testing: bool) -> bool {
    hidden || full && !testing
}
/// a kind picked in the settings begins anew: whatever pose and goal it was left with is gone. The cellar spider is only
/// carried over: its first minutes are inside it
fn newcomer(kind: i32, zoo: &mut [Option<Box<dyn Animal>>; 8], units: &mut [f32; 8]) {
    if kind != crate::pholcus::KIND {
        zoo[kind as usize] = None;
        units[kind as usize] = 0.;
    }
}
/// sets it down in the middle of the screen; the stage has its size already
fn appear(b: &mut dyn Animal, s: &mut Stage, whole: (i32, i32)) {
    s.camera();
    if let Some(at) = s.world(whole.0 as f32 / 2., whole.1 as f32 / 2.) {
        b.put(at, b.face());
        s.jump(b);
    }
}
/// the part of the screen to look at, in pixels: only when the body decides for itself; cell0 is the first letter of the picture
fn watched(back: i32, cell0: (i32, i32), cw: i32, sheet: (i32, i32)) -> Option<Place> {
    (back == ITSELF).then_some((cell0.0 * cw, cell0.1 * cw * 2, sheet.0, sheet.1))
}
/// points covered by the animal (and their neighbours, it may have moved) take the light of the free ones next to them
fn around_me(raw: &[u8; 256], me: &[bool]) -> [u8; 256] {
    let near = |i: usize| {
        let (x, y) = (i as i32 % 16, i as i32 / 16);
        (0..9).filter_map(move |k| {
            let (a, b) = (x + k % 3 - 1, y + k / 3 - 1);
            if (0..16).contains(&a) && (0..16).contains(&b) {
                Some((b * 16 + a) as usize)
            } else {
                None
            }
        })
    };
    let mut v: Vec<Option<f32>> = (0..256)
        .map(|i| {
            if near(i).any(|j| me[j]) {
                None
            } else {
                Some(raw[i] as f32)
            }
        })
        .collect();
    if v.iter().all(|x| x.is_none()) {
        return *raw;
    }
    while v.iter().any(|x| x.is_none()) {
        v = (0..256)
            .map(|i| {
                v[i].or_else(|| {
                    let q: Vec<f32> = near(i).filter_map(|j| v[j]).collect();
                    if q.is_empty() {
                        None
                    } else {
                        Some(q.iter().sum::<f32>() / q.len() as f32)
                    }
                })
            })
            .collect();
    }
    let mut l = [0; 256];
    for i in 0..256 {
        l[i] = v[i].unwrap() as u8;
    }
    l
}
fn poked(gap: Option<f32>) -> bool {
    gap.is_some_and(|d| d < 1.25)
}
fn covers(px: &[u8], (w, h): (i32, i32)) -> [bool; 256] {
    let mut me = [false; 256];
    for y in (0..h).step_by(5) {
        for x in (0..w).step_by(5) {
            if px[((y * w + x) * 4 + 3) as usize] > 8 {
                me[((h - 1 - y) * 16 / h * 16 + x * 16 / w) as usize] = true;
            }
        }
    }
    me
}
#[derive(Default)]
struct Wall {
    want: Option<Place>,
    calm: bool,
    me: Option<[bool; 256]>,
    seen: Option<f32>,
}
/// how light the screen behind the animal is: squeezed into 16 x 16 points in memory, only the brightness is used and nothing is kept.
/// In a thread of its own, because the system may take a tenth of a second to answer. The animal sees itself there too, so the points it covers are filled from the light around it.
fn watch(wall: &std::sync::Mutex<Wall>, tell: bool) {
    let mut eye = sys::Eye::new();
    loop {
        let (want, calm, me) = {
            let w = wall.lock().unwrap();
            (w.want, w.calm, w.me)
        };
        if let (Some(at), Some(me)) = (want, me) {
            if let Some(light) = light(&eye.look(at), &me) {
                if tell {
                    sys::say(&format!("light behind {light:.2}"));
                }
                wall.lock().unwrap().seen = Some(light);
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(if calm {
            1200
        } else {
            350
        }));
    }
}
fn light(raw: &[u8; 256], me: &[bool]) -> Option<f32> {
    let l = around_me(raw, me);
    let (sum, n) = (0..256)
        .filter(|i| me[*i])
        .fold((0f32, 0f32), |a, i| (a.0 + l[i] as f32, a.1 + 1.));
    if n > 0. {
        Some(sum / n / 255.)
    } else {
        None
    }
}
/// how wide a letter is: a small spider is made of smaller ones, or its legs and eyes are lost
pub fn cell(kind: i32, unit: f32) -> i32 {
    if let Some(c) = std::env::var("CW").ok().and_then(|x| x.parse::<i32>().ok()) {
        return c.clamp(2, 8);
    }
    let big = if unit < 80. { 4 } else { 5 };
    match crate::keep::LETTERS.load(Relaxed) {
        1 => 2,
        2 => 3,
        3 => big,
        _ if kind == crate::house::KIND => crate::house::CELL,
        _ if kind == crate::pholcus::KIND => crate::pholcus::CELL,
        _ => {
            if unit < 48. {
                3
            } else {
                big
            }
        }
    }
}
pub const WHO: [&str; 8] = [
    "Tarantula",
    "Black widow: runs about",
    "Black widow: hangs on her thread",
    "Harvestman",
    "Jumping spider",
    "Huntsman",
    "House spider",
    "Cellar spider",
];
pub fn beast(kind: i32, seed: u64) -> Box<dyn Animal> {
    if kind == 2 {
        Box::new(crate::widow::Widow::new(seed))
    } else if kind == crate::pholcus::KIND {
        Box::new(crate::pholcus::Pholcus::new(V(0., 0., 0.), -1.57, seed))
    } else {
        let mut b = Beast::new(
            match kind {
                1 => widow(),
                3 => harvestman(),
                4 => jumper(),
                5 => crate::huntsman::huntsman(),
                6 => crate::house::house(),
                _ => tarantula(),
            },
            V(0., 0., 0.),
            -1.1,
            seed,
        );
        b.hurry = 1.;
        Box::new(b)
    }
}
type Minds = [[Option<Box<Mind>>; SELVES.len()]; WHO.len()];
fn to_keep(minds: &Minds, testing: bool) -> Vec<(usize, usize, String)> {
    let mut all = vec![];
    if testing {
        return all;
    }
    for (kind, own_ones) in minds.iter().enumerate() {
        for (own, m) in own_ones.iter().enumerate() {
            all.extend(m.as_ref().map(|m| (kind, own, m.text())));
        }
    }
    all
}
/// pixels in a unit of the house spider in the settings, and how lit it is there
pub const CLOSE: f32 = 40.;
pub const CLOSE_LIGHT: f32 = 0.72;
/// its picture for the settings is drawn apart: the one on the screen is too small to show what it is made of
fn close_up(near: &mut Option<Stage>, main: &Stage, b: &dyn Animal, skin: usize) {
    let s = near.get_or_insert_with(|| {
        let mut s = main.beside(b);
        s.size(1920, 1080, 4, CLOSE);
        s.behind(0.1);
        s.noisy = false;
        s.solid = false;
        s.bright = CLOSE_LIGHT;
        s
    });
    s.skin = skin;
    s.camera();
    s.follow(b.place());
    s.draw(b, 4, (0, 0), None);
    let (w, h) = s.sheet();
    let (w, h) = (w as usize, h as usize);
    crate::panel::mirror(crate::house::KIND as usize, &s.pixels(), w, h, None, h);
}
/// the thin one likewise: in the settings it is shown big and in bare letters
fn close_thin(near: &mut Option<Stage>, main: &Stage, b: &dyn Animal, skin: usize) {
    let s = near.get_or_insert_with(|| {
        let mut s = main.beside(b);
        s.size(1920, 1080, 4, crate::pholcus::CLOSE);
        s.behind(0.1);
        s.noisy = false;
        s.plain = true;
        s
    });
    s.skin = skin;
    s.camera();
    s.follow(b.place());
    s.draw(b, 4, (0, 0), None);
    let (w, h) = s.sheet();
    let (w, h) = (w as usize, h as usize);
    crate::panel::mirror(crate::pholcus::KIND as usize, &s.pixels(), w, h, None, h);
}
/// how many times an animal's own world has to grow for it to stay at its point of the screen.
/// Asked of the size this kind itself was last shown in: by the size of the one before it,
/// it was thrown off the screen
fn rescale(last: &mut f32, now: f32) -> Option<f32> {
    let was = std::mem::replace(last, now);
    (was > 0. && now > 0. && was != now).then(|| was / now)
}
#[test]
fn another_kind_does_not_move_it() {
    let mut units = [0f32; 2];
    assert_eq!(rescale(&mut units[0], 10.), None);
    assert_eq!(rescale(&mut units[1], 30.), None);
    assert_eq!(rescale(&mut units[0], 10.), None);
    assert_eq!(rescale(&mut units[0], 20.), Some(0.5));
}
/// one stage for whoever is on the screen: the programs and the letters stay, the fur is that of the new kind
pub fn stage_for<'a>(
    stage: &'a mut Option<(i32, Stage)>,
    g: &Gl,
    kind: i32,
    b: &dyn Animal,
) -> &'a mut Stage {
    let (was, s) = stage.get_or_insert_with(|| (kind, Stage::new(g.clone(), b, 2)));
    if *was != kind {
        *was = kind;
        s.change(b, 2);
    }
    s
}
pub fn desk(test: f32, kind: i32, mode: i32) {
    if test == 0. {
        recall();
    } else if let Some(n) = told("FX") {
        NOISE.store(n, Relaxed);
    }
    if test > 0. {
        // a check writes no settings and gets in nobody's way
        TRIAL.store(true, Relaxed);
        if std::env::var("OVER").is_err() {
            sys::under();
        }
        if std::env::var("FLY").is_ok() {
            GIFT.store(1, Relaxed);
        }
    }
    if kind >= 0 {
        KIND.store(kind, Relaxed);
    }
    sized();
    // after the kind is known: the size asked for by a check is its size
    if let Some(n) = told("UNIT").filter(|_| test > 0.) {
        SIZE.store(n, Relaxed);
    }
    if test > 0. {
        MODE.store(mode, Relaxed);
    }
    if test == 0. && !sys::alone() {
        return;
    }
    sys::humble();
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut g = sys::card();
    // a context that the system takes away is made again
    #[cfg(windows)]
    let (mut card, mut broken) = (crate::card::Card::watch(), false);
    let tray = sys::Tray::new();
    let mut tongue = LANG.load(Relaxed);
    let mut pet = sys::Pet::new();
    // the windows of the fly and of the cobweb
    let mut bug = sys::Guest::new("Fly");
    bug.canvas(crate::fly::SIZE as i32, crate::fly::SIZE as i32);
    let mut net = sys::Guest::new("Cobweb");
    let mut web: Option<Web> = None;
    let mut fly: Option<Fly> = None;
    let (mut hunts, mut chase, mut next, mut still) = (false, false, 240f32, false);
    let mut dice = Dice(seed() | 1);
    let mut debut = Debut::new(seed(), false);
    let mut quiet = Quiet::default();
    let (mut corner, mut woven, mut weave_due, mut seen) = (-1, 0f32, false, 0);
    let mut noticed = (-99f32, -99f32);
    let mut faced = 0f32;
    let (mut ink, mut whole_at, mut masked) = ((0, 0, 0, 0), -9f32, -9f32);
    let mut shown_at = 0f32;
    // PANEL=1 with --test: the settings window is opened too, and what it got is told at the end
    let mut panel_due = test > 0. && std::env::var("PANEL").is_ok();
    let mut glass = std::env::var("CHECK")
        .ok()
        .filter(|_| test > 0.)
        .map(|_| crate::trial::Glass::default());
    let wall = std::sync::Arc::new(std::sync::Mutex::new(Wall::default()));
    let eyes = wall.clone();
    std::thread::spawn(move || watch(&eyes, test > 0.));
    let mut zoo: [Option<Box<dyn Animal>>; 8] = Default::default();
    // only the one on the screen has a place on the video card
    let mut stage: Option<(i32, Stage)> = None;
    // the size every kind was last shown in
    let mut units = [0f32; 8];
    let (mut now_kind, mut mind) = (-1, crate::mode::Mode::default());
    let (mut size, mut whole, mut shown, mut full, mut held) = (0, (0, 0), false, false, true);
    let (mut near, mut thin_near): (Option<Stage>, Option<Stage>) = (None, None);
    let (mut born, mut fled) = (-1, false);
    let (mut chosen, mut came) = (false, false);
    let (mut looked, mut painted, mut ran, mut drawn) = ([0i32; 6], 0f32, 0f32, 0);
    let mut minds = Minds::default();
    let mut kept = -25f32;
    // the nature of each kind whose first minutes are shown: one show for a kind in a run
    let mut played: [Option<usize>; 8] = [None; 8];
    let keeps = |minds: &Minds| {
        for (kind, own, text) in to_keep(minds, test > 0.) {
            if let Some(f) = memory(kind, own) {
                crate::keep::write(&f, &text);
            }
        }
    };
    let mut part = [0f32; 3];
    let mut sound = crate::audio::Sound::default();
    let begin = Instant::now();
    let (mut last, mut look, mut meter) = (begin, None, Meter::default());
    let (mut keys, mut asked_at, mut typing) = (crate::mind::Typing::default(), 0f32, None);
    while QUIT.load(Relaxed) == 0 {
        sys::pump();
        let now = begin.elapsed().as_secs_f32();
        let want = sys::screen();
        let l = LANG.load(Relaxed);
        if l != tongue {
            tongue = l;
            tray.tip();
        }
        if panel_due && now > 1. {
            panel_due = false;
            tray.settings();
        }
        sized();
        let kind = KIND.load(Relaxed);
        if kind != now_kind {
            if now_kind >= 0 {
                debut = Debut::new(seed(), true);
                mind = crate::mode::Mode::default();
                chosen = true;
                newcomer(kind, &mut zoo, &mut units);
            }
            now_kind = kind;
            size = 0;
        }
        let b = zoo[kind as usize].get_or_insert_with(|| beast(kind, seed()));
        let b: &mut dyn Animal = &mut **b;
        #[cfg(windows)]
        {
            // a check: breaks the card at LOSE_AT seconds (LOSE=context, buffers or silent), refuses MEND_FAILS new
            // ones and DIB_FAILS pictures
            if test > 0. && !broken && now > told("LOSE_AT").unwrap_or(3) as f32 {
                broken = true;
                let how = std::env::var("LOSE").unwrap_or_default();
                if let Some((_, s)) = &mut stage {
                    card.sabotage(&g, &how, s);
                }
                card.refuse = told("MEND_FAILS").unwrap_or(0) as u32;
                let pictures = told("DIB_FAILS").unwrap_or(0);
                sys::REFUSED.store(pictures, Relaxed);
                if pictures > 0 {
                    size = 0;
                }
                if !how.is_empty() {
                    sys::say(&format!("{now:.1}s broken on purpose: {how}"));
                }
            }
            if let Some(why) = card.sick(&g, now, stage.as_ref().map(|x| &x.1)) {
                if test > 0. {
                    sys::say(&format!("{now:.1}s the card is lost: {why}"));
                }
            }
            if card.lost {
                // what stands still on the screen is taken off it
                if shown {
                    pet.show(false);
                    bug.show(false);
                    net.show(false);
                    web = None;
                    fly = None;
                    hunts = false;
                    shown = false;
                }
                stage = None;
                (near, thin_near) = (None, None);
                sound.hush();
                if card.due(now) {
                    let new = card.mend(&mut g, now, b);
                    if test > 0. {
                        let how = if new.is_some() { "made" } else { "not yet" };
                        sys::say(&format!("{now:.1}s a new context: {how}"));
                    }
                    if let Some(s) = new {
                        stage = Some((kind, s));
                        size = 0;
                    }
                }
                if card.lost {
                    if test > 0. && now > test {
                        sys::say("the card did not come back");
                        break;
                    }
                    sys::rest(250);
                    last = Instant::now();
                    continue;
                }
            }
        }
        let s = stage_for(&mut stage, &g, kind, b);
        // a cobweb hangs in the corners of the screen it was spun on
        if want != whole && web.take().is_some() {
            net.show(false);
        }
        if SIZE.load(Relaxed) != size || want != whole || cell(kind, size as f32) != s.cw {
            size = SIZE.load(Relaxed);
            // it stays where it is seen, it does not drift to or from the middle
            if let Some(k) = rescale(&mut units[kind as usize], size as f32) {
                b.resized(k);
            }
            whole = want;
            s.size(whole.0, whole.1, cell(kind, size as f32), size as f32);
            s.jump(b);
            if std::mem::take(&mut chosen) {
                appear(b, s, whole);
                came = true;
            }
            let (w, h) = s.sheet();
            pet.canvas(w, h);
            (whole_at, masked) = (-9., -9.);
            // no picture from Windows: this one is left out, and it is asked again a little later
            #[cfg(windows)]
            if !pet.has(w, h) {
                size = 0;
                if test > 0. {
                    sys::say(&format!("{now:.1}s no picture {w}x{h}, again later"));
                    if now > test {
                        break;
                    }
                }
                sys::rest(500);
                last = Instant::now();
                continue;
            }
        }
        let hidden = HIDE.load(Relaxed) == 1;
        if asks_again(hidden, now, look) {
            look = Some(now);
            full = sys::busy();
            // only when it has lost its place: two pets that both push to the top would never stop
            if web.is_some() && net.sunk() {
                net.raise();
                pet.raise();
            }
            if shown {
                pet.lift();
            }
        }
        if away(hidden, full, test > 0.) {
            wall.lock().unwrap().want = None;
            if shown {
                pet.show(false);
                bug.show(false);
                net.show(false);
                web = None;
                fly = None;
                hunts = false;
                shown = false;
            }
            sound.hush();
            sys::rest(250);
            last = Instant::now();
            continue;
        }
        let (down, since) = sys::pressed();
        let p = sys::mouse();
        let at = (p.0 as f32, p.1 as f32);
        let mut click = None;
        if (down || since) && !held && CLICK.load(Relaxed) == 1 && !sys::over_settings() {
            click = Some(at);
        }
        held = down;
        let dt = last.elapsed().as_secs_f32().min(0.08);
        last = Instant::now();
        if test > 0. && MODE.load(Relaxed) == 0 && (now / 2.5) as i32 != ((now - dt) / 2.5) as i32 {
            click = Some(if (now / 2.5) as i32 % 2 == 0 {
                (whole.0 as f32 * 0.25, whole.1 as f32 * 0.6)
            } else {
                (whole.0 as f32 * 0.7, whole.1 as f32 * 0.4)
            });
        }
        let asked = click.is_some();
        if now - asked_at >= 0.25 {
            let caret = if MODE.load(Relaxed) == ALIVE && test == 0. {
                sys::caret(whole)
            } else {
                None
            };
            typing = keys.see(caret, now - asked_at);
            asked_at = now;
        }
        let click = match MODE.load(Relaxed) {
            // the little one is afraid in every mode
            mode if mode == ALIVE || kind == crate::house::KIND || kind == crate::pholcus::KIND => {
                let (who, own) = (kind as usize, OWN.load(Relaxed) as usize);
                let m = minds[who][own].get_or_insert_with(|| {
                    let mut m = Box::new(Mind::new(seed()));
                    // how far the funnel was spun is not kept: a living one begins it anew
                    m.unspun = mode == ALIVE;
                    if let (true, Some(t)) = (
                        test == 0.,
                        memory(who, own).and_then(|f| crate::keep::text(&f)),
                    ) {
                        m.read(&t);
                    }
                    m
                });
                if FORGET.swap(0, Relaxed) == 1 {
                    **m = Mind::new(seed());
                    keeps(&minds);
                }
                if now - kept > 30. {
                    kept = now;
                    keeps(&minds);
                }
                let m = minds[who][own].as_mut().unwrap();
                if came {
                    m.arrive();
                }
                m.real = JERKS.load(Relaxed) == 1;
                m.busy = hunts;
                m.only = if mode == ALIVE { 0 } else { mode };
                m.typing = typing;
                m.den = crate::web::den(&web);
                m.tip = web.as_ref().filter(|q| q.patch).map(|q| q.tip());
                m.rim = web.as_ref().filter(|q| q.patch).map(|q| q.strand(m.pick));
                // another nature is another mind, but the show has been seen; HANG asks a test run for none of it
                m.show = !(test > 0. && std::env::var("HANG").is_ok())
                    && mode == ALIVE
                    && *played[who].get_or_insert(own) == own;
                m.nested = b.hangs()
                    || web.as_ref().filter(|q| !q.patch).is_some_and(|q| {
                        let (heart, me) = (q.heart(), s.pixel(s.world_of(b)));
                        (heart.0 - me.0).hypot(heart.1 - me.1) < 260.
                    });
                m.step(
                    who,
                    MAY.load(Relaxed),
                    own as i32,
                    b,
                    s,
                    at,
                    whole,
                    click,
                    dt,
                )
            }
            m => mind.step(m, b, s, at, whole, click, dt),
        };
        came = false;
        let living = MODE.load(Relaxed) == ALIVE;
        let own = OWN.load(Relaxed).clamp(0, 6);
        let mut click = click;
        // the first minutes it shows itself, see debut.rs
        let cue = match &mut minds[kind as usize][own as usize] {
            Some(m) if living && kind != crate::house::KIND && kind != crate::pholcus::KIND => {
                let scene = Scene {
                    kind: kind as usize,
                    may: MAY.load(Relaxed),
                    own,
                    mouse: at,
                    whole,
                    click: asked.then_some(at),
                    web: web.is_some(),
                    ready: web.as_ref().is_some_and(|q| q.ready()),
                    fly: fly.is_some(),
                    chase,
                    flies: FLIES.load(Relaxed) == 1,
                };
                debut.cue(b, s, m, &scene, dt)
            }
            _ => Cue {
                weave: true,
                ..Default::default()
            },
        };
        // the fly: comes by itself now and then, or from the menu; in its first minutes the little one asks for it
        let asked_fly = b.call_fly() && FLIES.load(Relaxed) == 1;
        if fly.is_none() && sys::GUESTS {
            let gift = GIFT.swap(0, Relaxed) == 1;
            if gift
                || cue.fly
                || asked_fly
                || test == 0. && FLIES.load(Relaxed) == 1 && living && now > next
            {
                let mut f = Fly::new(seed(), whole, gift);
                if asked_fly {
                    f.drawn_in();
                }
                fly = Some(f);
                still = false;
            }
        }
        // the widow has a cobweb in the corner that is safer for her; it is spun again when she comes back
        let wanted = crate::web::wanted(
            kind,
            living,
            MODE.load(Relaxed) == 23,
            NOISE.load(Relaxed) & 8 != 0,
        );
        if let Some(patch) = wanted.filter(|_| sys::GUESTS) {
            // a web of another sort goes when the kind changes
            let span = s.unit * crate::house::WIDE;
            crate::web::drop_wrong(&mut web, patch, span);
            /* the harp needs a cobweb: in its own mode one is there at once */
            let q = web.get_or_insert_with(|| {
                let r = sys::floor(whole);
                let floor = if r > whole.1 / 2 && r <= whole.1 {
                    r
                } else {
                    whole.1
                };
                // one spun again for another size stays where it was
                if !(patch && corner >= 0) {
                    corner = quiet.choose(4, corner, dice.one());
                }
                let side = (corner & 1 == 1, corner & 2 == 2);
                let q = if patch {
                    Web::funnel(seed(), whole, side, floor as f32, span)
                } else {
                    let old = !living || std::env::var("OLD").is_ok();
                    Web::new(seed(), whole, side, floor as f32, old)
                };
                net.canvas(q.w as i32, q.h as i32);
                q
            });
            let level = WEBS[(NOISE.load(Relaxed) >> 4).clamp(0, 2) as usize];
            let fresh = level != seen;
            if fresh {
                seen = level;
                q.again = true;
            }
            let caught = fly.as_ref().is_some_and(|f| f.does == Does::Stuck);
            if TEAR.swap(0, Relaxed) == 1 {
                q.tear();
            }
            if q.step(at, caught, dt) {
                weave_due = true;
            }
            // the little one's funnel is there as far as it has been spun, and the mouse tears it
            if q.lost > 0. {
                let lost = std::mem::take(&mut q.lost);
                if let Some(m) = &mut minds[kind as usize][own as usize] {
                    m.rip(lost);
                }
                weave_due = true;
            }
            // the little one pulls at a thread of it
            if let Some(m) = &minds[kind as usize][own as usize] {
                if m.tug != q.pull.1 {
                    q.pull = (m.pick % 9, m.tug);
                    weave_due = true;
                }
            }
            if q.patch {
                let grown = minds[kind as usize][own as usize]
                    .as_ref()
                    .map_or(1., |m| m.silk);
                if (grown - q.grown).abs() > 0.006 || grown == 1. && q.grown != 1. {
                    q.grown = grown;
                    weave_due = true;
                }
            }
            #[cfg(windows)]
            let fits = net.has(q.w as i32, q.h as i32);
            #[cfg(not(windows))]
            let fits = true;
            if fits && weave_due && now - woven > 0.03 {
                weave_due = false;
                woven = now;
                let d = q.draw(net.px());
                let all = fresh || !net.visible();
                if all || d.2 > d.0 {
                    net.put(
                        q.at(),
                        (q.w as i32, q.h as i32),
                        level as u8,
                        (!all).then_some(d),
                    );
                }
                if !net.visible() {
                    net.show(true);
                    net.raise();
                    pet.raise();
                }
            }
            // no picture for it: it is spun again a little later
            if q.over() || !fits {
                web = None;
                net.show(false);
            }
        } else if web.is_some() {
            web = None;
            net.show(false);
        }
        let trap = web
            .as_ref()
            .filter(|q| !q.patch && q.ready())
            .map(|q| (q.heart(), if kind == 2 { 2. } else { 0.7 }));
        if kind == 4 {
            let fly_at = fly
                .as_ref()
                .filter(|f| f.does != Does::Gone && f.does != Does::Held)
                .map(|f| f.p);
            let moved = (at.0 - noticed.0).hypot(at.1 - noticed.1) > 14.;
            if moved {
                noticed = at;
            }
            if let Some(p) = fly_at.or(moved.then_some(at)) {
                let w = s.world(p.0, p.1);
                b.look(w);
            }
        }
        quiet.step(at, whole, dt);
        hunts = false;
        chase = false;
        b.nest(web.as_ref().filter(|q| !q.patch).and_then(|q| q.area(s)));
        if let Some(q) = web.as_mut().filter(|q| !q.patch) {
            q.harp(&mut *b, s, dt);
            q.quiver(&mut *b, s, dt);
        }
        if let Some(q) = web.as_mut().filter(|q| !q.patch) {
            if asked {
                q.visit();
            } else {
                click = q.home(b, s, click, dice.one());
            }
        }
        if let Some(q) = web.as_mut().filter(|q| !q.patch) {
            if cue.weave
                && !fly
                    .as_ref()
                    .is_some_and(|f| matches!(f.does, Does::Stuck | Does::Held))
            {
                s.camera();
                let (busy, go) = q.weave(b, s, at, dt);
                if busy {
                    hunts = true;
                    click = go;
                }
            }
        }
        // a spider that is not frightened, asleep or called goes for the fly
        if let Some(f) = &mut fly {
            s.camera();
            let near = s.pixel(s.world_of(b));
            f.step(whole, near, s.unit, at, trap, dt);
            if living && !matches!(crate::mind::WANT.load(Relaxed), 2 | 3 | 8) {
                let (busy, go) = f.hunt(b, s, crate::mind::sight(kind as usize), kind == 4, dt);
                if busy {
                    hunts = true;
                    chase = true;
                    click = go;
                }
            } else {
                let strong = living
                    && minds[kind as usize][own as usize]
                        .as_ref()
                        .is_some_and(|m| m.startled());
                f.carry(b, s, strong, s.speed < 0.3, dt);
            }
            if f.moves() || !still {
                still = !f.moves();
                let n = crate::fly::SIZE as i32;
                #[cfg(windows)]
                if !bug.has(n, n) {
                    bug.canvas(n, n);
                }
                #[cfg(windows)]
                let fits = bug.has(n, n);
                #[cfg(not(windows))]
                let fits = true;
                if fits {
                    let c = f.draw(s.unit, bug.px());
                    bug.put(c, (n, n), 255, None);
                    if !bug.visible() {
                        bug.show(true);
                        bug.raise();
                    }
                }
            }
            if f.does == Does::Gone {
                if f.eaten >= 1. {
                    b.wash();
                    if let Some(m) = &mut minds[kind as usize][own as usize] {
                        m.hunger = 0.;
                        m.full = 25.;
                        if f.gift {
                            m.trust += 0.05 * (1. - m.trust);
                        }
                    }
                }
                bug.show(false);
                fly = None;
                next = now + dice.from(420., 1100.);
            }
        }
        if !chase {
            if cue.go.is_some() {
                click = cue.go;
            }
            if let Some(k) = cue.rush {
                b.rush(k);
            }
        }
        s.step(b, dt, click);
        if test > 0. && MODE.load(Relaxed) > 0 && now as i32 != (now - dt) as i32 {
            let d = s.gap(b, at).unwrap_or(-1.);
            sys::say(&format!(
                "{:.0}s mouse {},{} distance {d:.1} {}",
                now,
                p.0,
                p.1,
                b.mood()
            ));
        }
        {
            let mut w = wall.lock().unwrap();
            // the cellar spider chooses its letters by the wall, whatever is behind the letters of the others
            let looks = if b.thin() { ITSELF } else { BACK.load(Relaxed) };
            w.want = watched(looks, s.cell0, s.cw, s.sheet());
            w.calm = b.calm();
            if let Some(l) = w.seen.take() {
                s.behind(l);
            }
        }
        let flees = match MODE.load(Relaxed) {
            ALIVE => crate::mind::WANT.load(Relaxed) == 2,
            _ => false,
        };
        let poked = poked(click.and_then(|c| s.gap(b, c)));
        let house = kind == crate::house::KIND;
        let thin = b.thin();
        b.jerky(house || JERKS.load(Relaxed) == 1);
        let fx = NOISE.load(Relaxed);
        s.noisy = fx & 4 > 0 && !house && !thin;
        if born != kind || !shown {
            born = kind;
            if fx & 1 > 0 {
                s.torn = 1.7;
            }
        } else if fx & 2 > 0 && (flees && !fled || poked) {
            s.torn = s.torn.max(1.);
        }
        fled = flees;
        s.skin = SKIN.load(Relaxed) as usize;
        // the two small ones are lit up by the stage, on the dark only
        s.bright = shine(
            LIGHT.load(Relaxed),
            if house || thin { 62. } else { s.unit },
        );
        s.clear = CLEAR.load(Relaxed) as f32 / 100.;
        let (w, h) = s.sheet();
        // while it sits, only the breath moves: a few pictures a second are enough for that, and the video card may sleep. It thinks and listens as often as before, so it wakes at once
        let look_ = [
            s.skin as i32,
            LIGHT.load(Relaxed),
            CLEAR.load(Relaxed),
            BACK.load(Relaxed),
            size,
            kind,
        ];
        if s.speed > 0.5 {
            ran = now;
        }
        let nap = match MODE.load(Relaxed) {
            3 => true,
            ALIVE => crate::mind::WANT.load(Relaxed) == 3,
            _ => false,
        };
        // the checks are always silent
        if house || thin {
            sound.hush();
        } else if test == 0. {
            sound.frame(
                SOUND.load(Relaxed),
                LOUD.load(Relaxed),
                crate::audio::World {
                    kind,
                    b: &*b,
                    s,
                    fly: fly.as_ref(),
                    web: web.as_ref().map(|q| q.laid()),
                    whole,
                    flees,
                    asleep: nap,
                },
            );
        }
        let due = !shown
            || !b.calm()
            || look_ != looked
            || s.torn > 0.
            || s.changing()
            || s.noisy && now - ran < 2.
            || now - painted
                > if thin && b.calm() {
                    2. // at rest not a point of it moves
                } else if nap {
                    0.38
                } else {
                    0.21
                };
        if due {
            painted = now;
            looked = look_;
            drawn += 1;
            let z0 = Instant::now();
            s.draw(b, BACK.load(Relaxed), (0, 0), None);
            let z1 = z0.elapsed();
            let ready = s.earlier(pet.px());
            let z2 = z0.elapsed();
            if crate::panel::OPEN.load(Relaxed) && now - shown_at > 0.08 {
                shown_at = now;
                let mid = (kind == 2).then(|| s.pixel(s.world_of(b)).1.max(0.) as usize);
                let side = (size as f32 * b.span()) as usize;
                if house {
                    close_up(&mut near, s, b, s.skin);
                } else if thin {
                    close_thin(&mut thin_near, s, b, s.skin);
                } else {
                    crate::panel::mirror(
                        kind as usize,
                        pet.px(),
                        w as usize,
                        h as usize,
                        mid,
                        side,
                    );
                }
            }
            // the eyes look three times a second
            if (BACK.load(Relaxed) == ITSELF || b.thin()) && now - masked > 0.25 {
                masked = now;
                let me = covers(pet.px(), (w, h));
                wall.lock().unwrap().me = Some(me);
            }
            if let Some(at) = ready {
                // the system is given only what has changed; all of it at first and once a second, in case something was lost
                let new = s.ink;
                let all = !shown || now - whole_at > 1.;
                let d = changed(ink, new);
                ink = new;
                if all {
                    whole_at = now;
                }
                let place = (at.0 * s.cw, at.1 * s.cw * 2);
                let taken = pet.put(place, (w, h), whole, (!all).then_some(d));
                if !taken {
                    whole_at = -9.;
                }
                if let Some(g) = &mut glass {
                    g.handed(pet.px(), (w, h), (!all).then_some(d), taken);
                }
                if !shown {
                    pet.show(true);
                    shown = true;
                }
            }
            if test > 0. {
                let z3 = z0.elapsed();
                for (a, t) in part.iter_mut().zip([z1, z2 - z1, z3 - z2]) {
                    *a += t.as_secs_f32() * 1000.;
                }
            }
        }
        match meter.frame(now, test, sys::cpu) {
            Lap::Going => {}
            Lap::Warm => {
                drawn = 0;
                part = [0.; 3];
            }
            Lap::Done(cost) => {
                // the check of a broken card: is there a picture after it
                #[cfg(windows)]
                if ["LOSE", "DIB_FAILS"]
                    .iter()
                    .any(|n| std::env::var_os(n).is_some())
                {
                    let lit = pet.px().chunks_exact(4).filter(|p| p[3] > 0).count();
                    sys::say(&format!("at the end: {lit} points in the picture"));
                }
                sys::say(&format!(
                    "draw, read, put on the screen, ms: {:.1?}",
                    part.map(|x| x / (drawn as f32).max(1.))
                ));
                if std::env::var("PANEL").is_ok() {
                    sys::say(&crate::panel::told());
                }
                if let Some(g) = &glass {
                    sys::say(&g.to_string());
                }
                sys::say(&format!(
                    "desk {}x{}: {:.0} fps, drawn {:.0}, {:.1}% of a core, visible {}",
                    w,
                    h,
                    cost.fps,
                    drawn as f32 / cost.secs,
                    cost.core,
                    pet.visible()
                ));
                break;
            }
        }
        let turned = !b.hangs() && (b.face() - faced).abs() > 0.01;
        faced = b.face();
        let rest = pause(
            fly.as_ref().is_some_and(|f| f.moves()),
            b.calm() && !s.changing() && s.torn <= 0.,
            s.speed,
            turned,
            JERKS.load(Relaxed) == 1,
        ) - last.elapsed().as_secs_f32() * 1000.;
        if rest > 0. {
            sys::rest(rest as u32);
        }
    }
    sound.end();
    keeps(&minds);
    tray.gone();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn brightness_of_a_point() {
        let mut d = [0u8; 1024];
        d[4..8].copy_from_slice(&[255; 4]);
        d[8] = 255;
        d[13] = 255;
        d[18] = 255;
        let l = glow(&d);
        assert_eq!(l[..5], [0, 255, 29, 149, 76]);
    }
    #[test]
    fn the_animal_does_not_count_its_own_light() {
        let mut raw = [200u8; 256];
        let mut me = vec![false; 256];
        for y in 6..10 {
            for x in 6..10 {
                raw[y * 16 + x] = 10;
                me[y * 16 + x] = true;
            }
        }
        assert!((light(&raw, &me).unwrap() - 200. / 255.).abs() < 0.01);
    }
    #[test]
    fn what_the_animal_covers() {
        let size = (160, 320);
        for (x, y, alpha, point) in [
            (0, 0, 255, Some(240)),
            (155, 315, 255, Some(15)),
            (80, 315, 9, Some(8)),
            (80, 315, 8, None),
        ] {
            let mut px = vec![0u8; 160 * 320 * 4];
            px[(y * 160 + x) * 4 + 3] = alpha;
            let me = covers(&px, size);
            assert_eq!(me.iter().position(|p| *p), point, "{x} {y} {alpha}");
            assert_eq!(me.iter().filter(|p| **p).count(), point.iter().count());
        }
    }
    #[test]
    fn what_is_handed_over_again() {
        assert_eq!(changed((1, 2, 5, 6), (3, 1, 9, 4)), (1, 1, 9, 6));
        assert_eq!(changed((8, 8, 0, 0), (8, 8, 0, 0)), (0, 0, 1, 1));
    }
    #[test]
    fn a_small_one_shines_brighter() {
        assert_eq!(
            (shine(100, 62.), shine(100, 42.), shine(100, 21.)),
            (1., 1., 1.25)
        );
    }
    #[test]
    fn how_long_it_sleeps() {
        for (flying, calm, speed, turned, real, ms) in [
            (true, true, 0., false, true, 15.),
            (false, true, 9., true, true, 85.),
            (false, false, 0.3, false, true, 15.),
            (false, false, 0.3, false, false, 29.),
            (false, false, 0., true, false, 15.),
            (false, false, 3.6, false, false, 15.),
        ] {
            assert_eq!(pause(flying, calm, speed, turned, real), ms, "{speed}");
        }
    }
    #[test]
    fn a_poke_is_a_click_beside_it() {
        for (gap, is) in [
            (None, false),
            (Some(0.), true),
            (Some(1.24), true),
            (Some(1.25), false),
        ] {
            assert_eq!(poked(gap), is, "{gap:?}");
        }
    }
    #[test]
    fn a_test_leaves_no_memories() {
        let mut minds = Minds::default();
        assert_eq!(to_keep(&minds, false), []);
        let m = Box::new(Mind::new(1));
        let text = m.text();
        minds[3][5] = Some(m);
        assert_eq!(to_keep(&minds, false), [(3, 5, text)]);
        assert_eq!(to_keep(&minds, true), []);
    }
    #[test]
    fn the_picture_of_the_window() {
        assert_eq!(centred((1000, 700), (990, 690)), (5, 5));
        assert_eq!(centred((1000, 700), (1000, 701)), (0, 0));
        assert_eq!((step_time(0.016), step_time(3.)), (0.016, 0.05));
    }
    #[test]
    fn letters_have_a_smallest_and_a_biggest_size() {
        for (cw, steps, now) in [
            (5, 0, 5),
            (5, 1, 6),
            (5, -1, 4),
            (4, -1, 4),
            (8, 1, 8),
            (5, 9, 8),
        ] {
            assert_eq!(letters(cw, steps), now, "{cw} {steps}");
        }
    }
    #[test]
    fn a_window_too_small_to_draw() {
        for (w, h, small) in [(63, 500, true), (500, 63, true), (64, 64, false)] {
            assert_eq!(too_small(w, h), small, "{w} {h}");
        }
    }
    #[test]
    fn a_notice_only_when_nobody_reads() {
        for (terminal, words, wants) in [
            (false, 1, true),
            (false, 2, true),
            (false, 3, false),
            (true, 1, false),
        ] {
            assert_eq!(wants_notice(terminal, words), wants, "{terminal} {words}");
        }
    }
    #[test]
    fn the_first_second_and_a_half_does_not_count() {
        let mut m = Meter::default();
        assert_eq!(m.frame(1., 3., || 5.), Lap::Warm);
        for k in 0..9 {
            assert_eq!(m.frame(2., 3., || 9.), Lap::Going, "{k}");
        }
        let Lap::Done(cost) = m.frame(3.5, 3., || 6.) else {
            panic!("not done")
        };
        assert_eq!(
            cost,
            Cost {
                fps: 4.,
                core: 40.,
                secs: 2.5
            }
        );
        assert_eq!(cost.to_string(), "4 fps, 40.0% of a core");
    }
    #[test]
    fn without_a_test_nothing_is_measured() {
        assert_eq!(
            Meter::default().frame(1., 0., || unreachable!()),
            Lap::Going
        );
    }
    #[test]
    fn a_hidden_one_does_not_ask_about_the_screen() {
        for (hidden, now, last, asks) in [
            (false, 0., None, true),
            (true, 0., None, false),
            (false, 0.8, Some(0.), true),
            (false, 0.7, Some(0.), false),
            (true, 0.8, Some(0.), false),
        ] {
            assert_eq!(
                asks_again(hidden, now, last),
                asks,
                "{hidden} {now} {last:?}"
            );
        }
    }
    #[test]
    fn where_it_looks() {
        for (back, place) in [(ITSELF, Some((50, -20, 550, 560))), (2, None), (0, None)] {
            assert_eq!(watched(back, (10, -2), 5, (550, 560)), place, "{back}");
        }
    }
    #[test]
    fn when_it_is_away() {
        for (hidden, full, testing, is) in [
            (false, false, false, false),
            (true, false, false, true),
            (false, true, false, true),
            (false, true, true, false),
            (true, false, true, true),
        ] {
            assert_eq!(away(hidden, full, testing), is, "{hidden} {full} {testing}");
        }
    }
    #[test]
    fn no_points_no_light() {
        assert_eq!(light(&[9; 256], &vec![false; 256]), None);
    }
}
