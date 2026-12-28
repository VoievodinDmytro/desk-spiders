// What is heard of the animals. Looks at them once a frame from outside and tells the sound thread what to play.
// Off by default; while it is off there is no thread, no device and no clip. The device itself is of the system (sys::Player).
// Also the check `--sound folder`.
use crate::beast::Animal;
use crate::fly::{Does, Fly};
use crate::math::Dice;
use crate::sound::*;
use crate::stage::Stage;
use crate::sys::Player;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{mpsc, Arc};
use std::time::Instant;

type Clip = Arc<Vec<f32>>;
const DANCING: u32 = 1;
const VOICE: u32 = 2;
const STEPS_A_SECOND: usize = 12;

/// one look at what goes on
pub struct World<'a> {
    pub kind: i32,
    pub b: &'a dyn Animal,
    pub s: &'a Stage,
    pub fly: Option<&'a Fly>,
    /** threads of the web that are up */
    pub web: Option<usize>,
    pub whole: (i32, i32),
    pub flees: bool,
    pub asleep: bool,
}

struct Bank {
    steps: Vec<Clip>,
    crackle: Clip,
    squeak: Clip,
    hiss: Clip,
    song: Clip,
    purr: Clip,
    web: [Clip; 3],
    ding: Clip,
}

pub struct Ears {
    style: Style,
    bank: Bank,
    dice: Dice,
    clock: f32,
    kind: i32,
    planted: u8,
    last_step: usize,
    /** when the last steps sound */
    taps: std::collections::VecDeque<f32>,
    dances: [Option<Clip>; 12],
    making: Option<(usize, mpsc::Receiver<Clip>)>,
    /** the dance that sounds: which, its phase and the clock when it began */
    dance: Option<(usize, f32, f32, bool)>,
    at_once: bool,
    fly_at: Option<((f32, f32), Does)>,
    striking: bool,
    scared: bool,
    threat: bool,
    singing: bool,
    web: Option<usize>,
    calm: f32,
    /** not before: crackle, hiss, web, purr */
    next: [f32; 4],
}
impl Ears {
    /// `at_once`: dance loops are made on the spot (for the check), else on a thread of their own
    pub fn new(style: Style, at_once: bool) -> Ears {
        let mut d = dice(5);
        let bank = Bank {
            steps: vec![],
            crackle: Arc::new(startle(style, &mut d)),
            squeak: Arc::new(squeak(style, &mut d)),
            hiss: Arc::new(hiss(style, &mut d)),
            song: Arc::new(courtship(style, &mut d)),
            purr: Arc::new(purr(style, &mut d)),
            web: std::array::from_fn(|_| Arc::new(web(style, &mut d))),
            ding: Arc::new(ding(style)),
        };
        Ears {
            style,
            bank,
            dice: dice(8),
            clock: 0.,
            kind: -1,
            planted: 255,
            last_step: 0,
            taps: Default::default(),
            dances: Default::default(),
            making: None,
            dance: None,
            at_once,
            fly_at: None,
            striking: false,
            scared: false,
            threat: false,
            singing: false,
            web: None,
            calm: 0.,
            next: [0.; 4],
        }
    }
    fn walker(&mut self, kind: i32) {
        let who = match kind {
            1 | 2 => Walker::Widow,
            3 => Walker::Harvestman,
            4 => Walker::Jumper,
            // the huntsman is light and quick: it sounds like the widow
            5 => Walker::Widow,
            _ => Walker::Tarantula,
        };
        self.bank.steps = (0..12)
            .map(|_| Arc::new(step(self.style, who, &mut self.dice)))
            .collect();
    }
    fn dance_clip(&mut self, i: usize) -> Option<Clip> {
        if let Some((j, from)) = &self.making {
            match from.try_recv() {
                Ok(c) => {
                    self.dances[*j] = Some(c);
                    self.making = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => self.making = None,
                Err(_) => {}
            }
        }
        if self.dances[i].is_none() && self.at_once {
            self.dances[i] = Some(Arc::new(dance(
                self.style,
                DANCES[i].0,
                &mut dice(20 + i as u64),
            )));
        }
        if self.dances[i].is_none() && self.making.is_none() {
            let (to, from) = mpsc::channel();
            let style = self.style;
            self.making = Some((i, from));
            let _ = std::thread::Builder::new()
                .name("beat".into())
                .spawn(move || {
                    let _ = to.send(Arc::new(dance(
                        style,
                        DANCES[i].0,
                        &mut dice(20 + i as u64),
                    )));
                });
        }
        self.dances[i].clone()
    }
    /// hidden, or somebody watches a film: everything that lasts is let go
    pub fn hush(&mut self, out: &mut Vec<Cmd>) {
        out.extend([Cmd::Stop(DANCING), Cmd::Stop(VOICE), Cmd::Caught]);
        self.dance = None;
        self.singing = false;
        self.fly_at = None;
        self.kind = -1;
        self.web = None;
        self.calm = 0.;
    }
    pub fn hear(&mut self, w: &World, dt: f32, out: &mut Vec<Cmd>) {
        self.clock += dt;
        let clock = self.clock;
        if w.kind != self.kind {
            if self.kind >= 0 {
                self.hush(out);
            }
            self.walker(w.kind);
            self.kind = w.kind;
            self.planted = w.b.planted();
            self.threat = w.b.threat();
        }
        let pan = |x: f32| ((x / w.whole.0.max(1) as f32) * 2. - 1.).clamp(-1., 1.) * 0.8;
        let here = pan(w.s.pixel(w.s.world_of(w.b)).0);
        let play = |out: &mut Vec<Cmd>, clip: &Clip, gain: f32, pan: f32, tag: u32| {
            out.push(Cmd::Play {
                clip: clip.clone(),
                gain,
                pan,
                round: false,
                tag,
                wait: 0,
                from: 0,
            })
        };

        // ---- the dance: a loop that goes with the movement
        let dancing = w.b.dancing();
        let song = w.kind == 4
            && (dancing.map_or(false, |d| d.0 == 0) || dancing.is_none() && w.b.habits());
        let beat_of = dancing.filter(|_| !song);
        if let Some((was, ..)) = self.dance {
            if beat_of.map(|d| d.0) != Some(was) {
                out.push(Cmd::Stop(DANCING));
                if was == 4 {
                    play(out, &self.bank.ding, 1., here, 0);
                } // the microwave has stopped
                self.dance = None;
            }
        }
        if let Some((i, phase)) = beat_of {
            let once = matches!(DANCES[i].0, Dance::Film);
            let off = self.dance.map_or(false, |(_, p, c, _)| {
                !once && (phase - p - (clock - c)).abs() > 0.2
            });
            if self.dance.is_none() || off || self.dance.map_or(false, |d| !d.3) {
                if let Some(clip) = self.dance_clip(i) {
                    if off {
                        out.push(Cmd::Stop(DANCING));
                    }
                    /* what is sent now is heard some 80 ms later */
                    let from = ((phase + 0.08) * RATE) as usize;
                    if !once || phase < 0.6 {
                        out.push(Cmd::Play {
                            clip,
                            gain: 1.,
                            pan: here,
                            round: !once,
                            tag: DANCING,
                            wait: 0,
                            from: if once { 0 } else { from },
                        });
                    }
                    self.dance = Some((i, phase, clock, true));
                } else if self.dance.is_none() {
                    self.dance = Some((i, phase, clock, false));
                }
            }
        }
        if song && !self.singing {
            play(out, &self.bank.song, 1., here, VOICE);
        } else if !song && self.singing {
            out.push(Cmd::Stop(VOICE));
        }
        self.singing = song;

        // ---- feet: only true touches of the floor, never more than twelve a second
        let planted = w.b.planted();
        let down = planted & !self.planted;
        self.planted = planted;
        if dancing.is_none() {
            let mut n = 0;
            for _ in 0..down.count_ones() {
                let wait = n as f32 * 0.019 + self.dice.from(0., 0.012);
                let at = clock + wait;
                if self.taps.back().map_or(false, |t| at - t < 0.022)
                    || self.taps.len() >= STEPS_A_SECOND
                        && at - self.taps[self.taps.len() - STEPS_A_SECOND] < 1.
                {
                    continue;
                }
                self.taps.push_back(at);
                if self.taps.len() > STEPS_A_SECOND {
                    self.taps.pop_front();
                }
                let mut i = (self.dice.one() * 12.) as usize % 12;
                if i == self.last_step {
                    i = (i + 1) % 12;
                }
                self.last_step = i;
                n += 1;
                out.push(Cmd::Play {
                    clip: self.bank.steps[i].clone(),
                    gain: self.dice.from(0.7, 1.),
                    pan: here,
                    round: false,
                    tag: 0,
                    wait: (wait * RATE) as usize,
                    from: 0,
                });
            }
        }

        // ---- the fly
        let fly = w.fly.filter(|f| f.does != Does::Gone);
        match fly {
            Some(f) => {
                let was = self.fly_at;
                let flew = was.map_or(false, |x| x.1 == Does::Air);
                if f.does == Does::Air {
                    let speed = was.map_or(0., |x| {
                        (f.p.0 - x.0 .0).hypot(f.p.1 - x.0 .1) / dt.max(0.008) / 600.
                    });
                    let near = 1.
                        - (f.p.0 - w.whole.0 as f32 / 2.).hypot(f.p.1 - w.whole.1 as f32 / 2.)
                            / (w.whole.0 as f32 * 0.57).max(1.);
                    out.push(Cmd::Fly {
                        speed: speed.min(1.),
                        near: near.max(0.),
                        pan: pan(f.p.0),
                    });
                } else if f.does == Does::Held {
                    if was.map_or(false, |x| x.1 != Does::Held) {
                        out.push(Cmd::Caught);
                        play(out, &self.bank.squeak, 1., pan(f.p.0), 0);
                    }
                } else if flew {
                    out.push(Cmd::Land);
                }
                if f.does == Does::Stuck && clock >= self.next[2] {
                    let i = (self.dice.one() * 3.) as usize % 3;
                    play(
                        out,
                        &self.bank.web[i],
                        self.dice.from(0.5, 1.),
                        pan(f.p.0),
                        0,
                    );
                    self.next[2] = clock + self.dice.from(0.6, 1.4);
                }
                self.fly_at = Some((f.p, f.does));
            }
            None => {
                if self.fly_at.take().is_some() {
                    out.push(Cmd::Caught);
                }
            }
        }

        // ---- a strike, a fright, a threat
        let striking = w.b.lunging() || w.fly.map_or(false, |f| f.striking());
        let scared = w.flees || w.b.afraid() && w.s.speed > 2.;
        if (striking && !self.striking || scared && !self.scared) && clock >= self.next[0] {
            play(
                out,
                &self.bank.crackle,
                if striking { 0.8 } else { 1. },
                here,
                0,
            );
            self.next[0] = clock + if striking { 0.6 } else { 2. };
        }
        self.striking = striking;
        self.scared = scared;
        let threat = w.b.threat();
        if w.kind == 0 && threat && !self.threat && dancing.is_none() && clock >= self.next[1] {
            play(out, &self.bank.hiss, 1., here, VOICE);
            self.next[1] = clock + 3.;
        }
        self.threat = threat;

        // ---- a thread of the web gives way
        if let (Some(had), Some(has)) = (self.web, w.web) {
            if has < had && clock >= self.next[2] {
                let i = (self.dice.one() * 3.) as usize % 3;
                play(out, &self.bank.web[i], 1., here, 0);
                self.next[2] = clock + 0.35;
            }
        }
        self.web = w.web;

        // ---- a widow that rests on something pale purrs, seldom
        self.calm = if matches!(w.kind, 1 | 2)
            && !w.asleep
            && fly.is_none()
            && dancing.is_none()
            && w.b.calm()
            && w.s.day > 0.7
        {
            self.calm + dt
        } else {
            0.
        };
        if self.calm > 8. && clock >= self.next[3] {
            play(out, &self.bank.purr, 1., here, VOICE);
            self.next[3] = clock + self.dice.from(80., 160.);
        }
    }
}

/// what the program holds: nothing at all while the sound is off
#[derive(Default)]
pub struct Sound {
    on: Option<(Style, Box<Ears>)>,
    player: Option<Player>,
    volume: i32,
    last: Option<Instant>,
    out: Vec<Cmd>,
}
impl Sound {
    /// `setting`: 0 off, 1 digital, 2 natural; `volume` 0..100
    pub fn frame(&mut self, setting: i32, volume: i32, world: World) {
        if !crate::sys::SOUNDS {
            return;
        }
        let want = match setting {
            1 => Some(Style::Digital),
            2 => Some(Style::Natural),
            _ => None,
        }
        .filter(|_| volume > 0);
        if want != self.on.as_ref().map(|x| x.0) {
            self.player = None; // fades out and ends by itself
            self.on = want.map(|s| (s, Box::new(Ears::new(s, false))));
            self.last = None;
        }
        let Some((style, ears)) = &mut self.on else {
            return;
        };
        let dt = self
            .last
            .map_or(0.016, |t| t.elapsed().as_secs_f32().min(1.));
        self.last = Some(Instant::now());
        ears.hear(&world, dt, &mut self.out);
        if self.player.is_some() && volume != self.volume {
            self.volume = volume;
            if let Some(p) = &self.player {
                p.send(Cmd::Volume(volume as f32 / 100.));
            }
        }
        if self.out.is_empty() {
            return;
        }
        let style = *style;
        let p = self
            .player
            .get_or_insert_with(|| Player::new(style, volume as f32 / 100.));
        self.volume = volume;
        for c in self.out.drain(..) {
            p.send(c);
        }
    }
    pub fn hush(&mut self) {
        let Some((_, ears)) = &mut self.on else {
            return;
        };
        ears.hush(&mut self.out);
        self.last = None;
        for c in self.out.drain(..) {
            if let Some(p) = &self.player {
                p.send(c);
            }
        }
    }
    pub fn end(&mut self) {
        self.on = None;
        if let Some(p) = self.player.take() {
            p.end();
        }
    }
}

pub enum Cmd {
    Play {
        clip: Arc<Vec<f32>>,
        gain: f32,
        pan: f32,
        round: bool,
        tag: u32,
        wait: usize,
        from: usize,
    },
    Stop(u32),
    Fly {
        speed: f32,
        near: f32,
        pan: f32,
    },
    Land,
    Caught,
    Volume(f32),
}
#[derive(Default)]
pub struct Counts {
    pub opened: AtomicU32,
    pub closed: AtomicU32,
    pub failed: AtomicU32,
    pub blocks: AtomicU32,
    pub loud: AtomicU32,
}

/// what a command does to the mixer
pub fn obey(mixer: &mut Mixer, c: Cmd) {
    match c {
        Cmd::Play {
            clip,
            gain,
            pan,
            round,
            tag,
            wait,
            from,
        } => mixer.play_at(clip, gain, pan, round, tag, wait, from),
        Cmd::Stop(tag) => mixer.stop(tag),
        Cmd::Fly { speed, near, pan } => mixer.buzz.fly(speed, near, pan),
        Cmd::Land => mixer.buzz.land(),
        Cmd::Caught => mixer.buzz.cut(),
        Cmd::Volume(v) => mixer.volume(v),
    }
}

// ---- files and numbers for the check ----

pub fn wav(path: &str, v: &[f32], channels: u16) -> std::io::Result<()> {
    let bytes = v.len() as u32 * 2;
    let mut o = Vec::with_capacity(44 + bytes as usize);
    o.extend(b"RIFF");
    o.extend((36 + bytes).to_le_bytes());
    o.extend(b"WAVEfmt ");
    o.extend(16u32.to_le_bytes());
    o.extend(1u16.to_le_bytes());
    o.extend(channels.to_le_bytes());
    o.extend((RATE as u32).to_le_bytes());
    o.extend((RATE as u32 * 2 * channels as u32).to_le_bytes());
    o.extend((2 * channels).to_le_bytes());
    o.extend(16u16.to_le_bytes());
    o.extend(b"data");
    o.extend(bytes.to_le_bytes());
    for x in v {
        o.extend(((x.clamp(-1., 1.) * 32767.).round() as i16).to_le_bytes());
    }
    std::fs::write(path, o)
}

/// power-weighted mean frequency
fn centroid(v: &[f32]) -> f32 {
    let n = v.len().next_power_of_two();
    let mut re: Vec<f64> = (0..n)
        .map(|i| v.get(i).copied().unwrap_or(0.) as f64)
        .collect();
    let mut im = vec![0f64; n];
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
        }
    }
    let mut size = 2;
    while size <= n {
        let a = -std::f64::consts::TAU / size as f64;
        for k in 0..size / 2 {
            let (s, c) = (a * k as f64).sin_cos();
            let mut i = k;
            while i < n {
                let q = i + size / 2;
                let (x, y) = (re[q] * c - im[q] * s, re[q] * s + im[q] * c);
                re[q] = re[i] - x;
                im[q] = im[i] - y;
                re[i] += x;
                im[i] += y;
                i += size;
            }
        }
        size *= 2;
    }
    let (mut top, mut all) = (0f64, 0f64);
    for i in 1..n / 2 {
        let f = i as f64 * RATE as f64 / n as f64;
        if f < 20. {
            continue;
        }
        let p = re[i] * re[i] + im[i] * im[i];
        top += f * p;
        all += p;
    }
    (top / all.max(1e-30)) as f32
}
pub fn db(x: f32) -> f32 {
    20. * x.max(1e-9).log10()
}
pub fn numbers(name: &str, v: &[f32], channels: usize) {
    let mono: Vec<f32> = v
        .chunks(channels)
        .map(|f| f.iter().sum::<f32>() / channels as f32)
        .collect();
    let peak = v.iter().fold(0f32, |m, x| m.max(x.abs()));
    let rms = (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt();
    let dc = mono.iter().sum::<f32>() / mono.len() as f32;
    let ends = mono
        .first()
        .copied()
        .unwrap_or(0.)
        .abs()
        .max(mono.last().copied().unwrap_or(0.).abs());
    let over = v.iter().filter(|x| x.abs() >= 0.999).count();
    println!("{name:28} {:5.2} s  peak {:6.1} dB  rms {:6.1} dB  centroid {:6.0} Hz  dc {dc:8.5}  ends {ends:.4}  clipped {over}", mono.len() as f32 / RATE, db(peak), db(rms), centroid(&mono));
}

// ---- the check: real simulations heard by the same ears, into wav files; then the device with the volume at nought. No window is shown, nothing is heard

use crate::beast::{harvestman, jumper, tarantula, Beast};
use crate::math::V;
use std::time::Duration;

const BLOCK: usize = 735 * 2; // one frame at sixty a second, stereo
const WHOLE: (i32, i32) = (1920, 1080);
const DT: f32 = 1. / 60.;

struct Tape {
    ears: Ears,
    mixer: Mixer,
    out: Vec<f32>,
    cmds: Vec<Cmd>,
    taps: Vec<f32>,
    busy: f64,
    counts: [u32; 6],
}
impl Tape {
    /// one frame: what is seen, what is heard of it
    fn frame(&mut self, w: Option<World>) {
        let now = self.out.len() as f32 / 2. / RATE;
        if let Some(w) = w {
            self.ears.hear(&w, DT, &mut self.cmds);
        }
        for c in self.cmds.drain(..) {
            if let Cmd::Play {
                clip, tag, wait, ..
            } = &c
            {
                let b = &self.ears.bank;
                let k = if b.steps.iter().any(|x| Arc::ptr_eq(x, clip)) {
                    self.taps.push(now + *wait as f32 / RATE);
                    0
                } else if *tag == DANCING {
                    1
                } else if Arc::ptr_eq(clip, &b.crackle) {
                    2
                } else if Arc::ptr_eq(clip, &b.squeak) {
                    3
                } else if b.web.iter().any(|x| Arc::ptr_eq(x, clip)) {
                    4
                } else {
                    5
                };
                self.counts[k] += 1;
            }
            obey(&mut self.mixer, c);
        }
        let at = self.out.len();
        self.out.resize(at + BLOCK, 0.);
        let t = Instant::now();
        self.mixer.mix(&mut self.out[at..]);
        self.busy += t.elapsed().as_secs_f64();
    }
    fn part(&mut self, name: &str, from: usize, was: [u32; 6]) {
        let v = &self.out[from..];
        let c: Vec<u32> = (0..6).map(|i| self.counts[i] - was[i]).collect();
        let peak = v.iter().fold(0f32, |m, x| m.max(x.abs()));
        println!("  {name:22} {:5.1}-{:5.1} s  peak {:6.1} dB  steps {:3} loops {} crackles {} catches {} web {} other {}", from as f32 / 2. / RATE, self.out.len() as f32 / 2. / RATE, db(peak), c[0], c[1], c[2], c[3], c[4], c[5]);
    }
    /// a part of the tape as a file of its own, with its numbers
    fn piece(&mut self, file: &str, from: usize, to: usize) {
        let v = &self.out[from..to];
        if let Err(e) = wav(file, v, 2) {
            println!("{e}");
        }
        let peak = v.iter().fold(0f32, |m, x| m.max(x.abs()));
        let rms = (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt();
        let jump = (2..v.len()).fold(0f32, |m, i| m.max((v[i] - v[i - 2]).abs()));
        println!(
            "      peak {:6.1} dB, mean {:6.1} dB, largest jump {jump:.4}",
            db(peak),
            db(rms)
        );
    }
    /// a dance that sounded from `from` to `to`: its loudness, the seam of its loop, and the quiet after it
    fn told(&mut self, file: &str, i: usize, from: usize, to: usize) {
        self.piece(file, from, to);
        if let Some(c) = &self.ears.dances[i] {
            let peak = c.iter().fold(0f32, |m, x| m.max(x.abs()));
            let rms = (c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32).sqrt();
            let inner = (1..c.len()).fold(0f32, |m, k| m.max((c[k] - c[k - 1]).abs()));
            println!(
                "      the loop itself: peak {:6.1} dB, mean {:6.1} dB; seam {:.4}, inside at most {inner:.4}",
                db(peak),
                db(rms),
                (c[0] - c[c.len() - 1]).abs()
            );
        }
        let after = &self.out[to..];
        let loud = after
            .iter()
            .rposition(|x| x.abs() > 0.001)
            .map_or(0, |k| k + 1);
        println!(
            "      after it: heard for {:.2} s more, then quiet for {:.2} s",
            loud as f32 / 2. / RATE,
            (after.len() - loud) as f32 / 2. / RATE
        );
    }
    fn rest(&mut self) {
        self.ears.hush(&mut self.cmds);
        for _ in 0..60 {
            self.frame(None);
        }
    }
}

fn animal(kind: i32, seed: u64) -> Box<dyn Animal> {
    if kind == 2 {
        return Box::new(crate::widow::Widow::new(seed));
    }
    let mut b = Beast::new(
        match kind {
            3 => harvestman(),
            4 => jumper(),
            5 => crate::huntsman::huntsman(),
            _ => tarantula(),
        },
        V(0., 0., 0.),
        -1.1,
        seed,
    );
    b.hurry = 1.;
    Box::new(b)
}
fn scene_of(g: &crate::gl::Gl, b: &dyn Animal) -> Stage {
    let mut s = Stage::new(g.clone(), b, 2);
    s.size(WHOLE.0, WHOLE.1, 4, 62.);
    s
}

fn simulate(style: Style, name: &str, dir: &str, g: &crate::gl::Gl) -> Tape {
    let mut t = Tape {
        ears: Ears::new(style, true),
        mixer: Mixer::new(style, 1.),
        out: vec![],
        cmds: vec![],
        taps: vec![],
        busy: 0.,
        counts: [0; 6],
    };
    macro_rules! world {
        ($kind:expr, $b:ident, $s:ident, $fly:expr, $web:expr, $flees:expr) => {
            Some(World {
                kind: $kind,
                b: &*$b,
                s: &$s,
                fly: $fly,
                web: $web,
                whole: WHOLE,
                flees: $flees,
                asleep: false,
            })
        };
    }
    // a hunt: steps, the fly, the strike, the catch
    {
        let (from, was) = (t.out.len(), t.counts);
        let mut b = animal(0, 2);
        b.jerky(true);
        let mut s = scene_of(g, &*b);
        let mut f = Fly::new(2 * 7919 + 3, WHOLE, true);
        let mut after = 0;
        for _ in 0..60 * 25 {
            s.camera();
            let near = s.pixel(s.world_of(&*b));
            f.step(WHOLE, near, s.unit, (-999., -999.), None, DT);
            let (_, go) = f.hunt(&mut *b, &s, crate::mind::sight(0), false, DT);
            s.step(&mut *b, DT, go);
            t.frame(world!(0, b, s, Some(&f), None, false));
            if f.does == Does::Held {
                after += 1;
                if after > 180 {
                    break;
                }
            }
        }
        t.part("hunt", from, was);
        t.rest();
    }
    // frightened away by the mouse, and the mode that threatens first
    for (mode, name) in [(2, "flees the mouse"), (5, "threatens")] {
        let (from, was) = (t.out.len(), t.counts);
        let mut b = animal(0, 5);
        b.jerky(true);
        b.stay(false);
        let mut s = scene_of(g, &*b);
        let mut m = crate::mode::Mode::default();
        for i in 0..60 * 7 {
            let me = s.pixel(s.world_of(&*b));
            let k = 1. - (i as f32 / 120.).min(1.);
            let mouse = (me.0 + 60. + 500. * k, me.1 + 20.);
            let click = m.step(mode, &mut *b, &mut s, mouse, WHOLE, None, DT);
            s.step(&mut *b, DT, click);
            t.frame(world!(0, b, s, None, None, mode == 2 && i > 90 && i < 240));
        }
        t.part(name, from, was);
        t.rest();
    }
    // every dance, then broken off
    for (n, name) in [
        "figures",
        "shakes",
        "stick bug",
        "crab",
        "microwave",
        "nodding cat",
        "film death",
        "waves",
        "press-ups",
    ]
    .into_iter()
    .enumerate()
    {
        let (from, was) = (t.out.len(), t.counts);
        let kind = if n == 2 { 3 } else { 0 };
        let mut b = animal(kind, 7);
        b.jerky(false);
        b.stay(true);
        let mut s = scene_of(g, &*b);
        for _ in 0..90 {
            s.step(&mut *b, DT, None);
            t.frame(world!(kind, b, s, None, None, false));
        }
        let long = if n == 8 { 12 } else { 7 };
        let (beat_long, _) = beat(DANCES[n].0);
        let span = if n == 5 { 1. } else { beat_long };
        let mut low = [(0f32, 0u32); 20];
        let mut began = None;
        for i in 0..60 * (long + 2) {
            let on = i < 60 * long;
            match n {
                0 => b.dance(on),
                1 => b.shake(on),
                _ => b.meme(if on { n as i32 - 1 } else { 0 }),
            }
            s.step(&mut *b, DT, None);
            if let Some((_, phase)) = b.dancing() {
                began.get_or_insert(i as f32 / 60.);
                if phase > 1. {
                    let k = ((phase / span).fract() * 20.) as usize % 20;
                    low[k].0 += b.balls()[0].at.2;
                    low[k].1 += 1;
                }
            }
            t.frame(world!(kind, b, s, None, None, false));
        }
        let lowest = (0..20)
            .filter(|k| low[*k].1 > 0)
            .min_by(|a, b| {
                (low[*a].0 / low[*a].1 as f32).total_cmp(&(low[*b].0 / low[*b].1 as f32))
            })
            .unwrap_or(0);
        t.part(name, from, was);
        println!(
            "      the dance begins at {:.2} s; the body is lowest {:.2} s into each {span:.3} s",
            began.unwrap_or(-1.),
            (lowest as f32 + 0.5) / 20. * span
        );
        t.rest();
    }
    // the dances one after another, as the program itself changes them: how long it stands between two
    {
        let (from, was) = (t.out.len(), t.counts);
        let mut b = animal(0, 7);
        b.jerky(false);
        let mut s = scene_of(g, &*b);
        let mut m = crate::mode::Mode::default();
        let (mut idle, mut gaps, mut seen) = (0, vec![], false);
        let (mut on, mut long) = (0, vec![]);
        for _ in 0..60 * 200 {
            let c = m.step(8, &mut *b, &mut s, (-999., -999.), WHOLE, None, DT);
            s.step(&mut *b, DT, c);
            t.frame(world!(0, b, s, None, None, false));
            if let Some(d) = b.dancing() {
                if on == 0 {
                    long.push(format!("{} ", DANCES[d.0].1));
                }
                on += 1;
                if seen && idle > 0 {
                    gaps.push(format!("{:.1}", idle as f32 / 60.));
                }
                idle = 0;
                seen = true;
            } else {
                if on > 0 {
                    let x = long.pop().unwrap();
                    long.push(format!("{x}{:.1}", on as f32 / 60.));
                    on = 0;
                }
                idle += 1;
            }
        }
        t.part("dances in a row", from, was);
        println!(
            "      stands between them, s: {}; how long each: {}",
            gaps.join(" "),
            long.join(", ")
        );
        t.rest();
    }
    // the jumper's song
    {
        let (from, was) = (t.out.len(), t.counts);
        let mut b = animal(4, 12);
        b.jerky(true);
        b.stay(true);
        let mut s = scene_of(g, &*b);
        b.habit();
        for _ in 0..60 * 8 {
            s.step(&mut *b, DT, None);
            t.frame(world!(4, b, s, None, None, false));
        }
        t.part("jumper signals", from, was);
        t.rest();
    }
    // the harvestman walks, the widow walks on her web, the web is torn, she rests on something pale
    {
        let (from, was) = (t.out.len(), t.counts);
        let mut b = animal(3, 4);
        b.jerky(true);
        let mut s = scene_of(g, &*b);
        for i in 0..60 * 5 {
            s.step(
                &mut *b,
                DT,
                (i % 150 == 5).then_some(if i < 150 { (400., 500.) } else { (1500., 700.) }),
            );
            t.frame(world!(3, b, s, None, None, false));
        }
        t.part("harvestman walks", from, was);
        t.rest();
    }
    {
        let (from, was) = (t.out.len(), t.counts);
        let mut b = animal(2, 4);
        b.jerky(true);
        let mut s = scene_of(g, &*b);
        let mut q = crate::web::Web::new(5, WHOLE, (false, false), 1040., true);
        for i in 0..60 * 30 {
            if i == 240 {
                q.tear();
            }
            q.step((-999., -999.), false, DT);
            s.behind(0.9);
            s.step(&mut *b, DT, (i == 20).then_some((900., 400.)));
            t.frame(world!(2, b, s, None, Some(q.laid()), false));
        }
        t.part("widow, torn web, purr", from, was);
        t.rest();
    }
    // the dances of the one on a thread: the meme that asks for each, and its place among the dances
    for (meme, i) in [(10, 9), (11, 10), (3, 4), (12, 11)] {
        let (from, was) = (t.out.len(), t.counts);
        let mut b = animal(2, 4);
        b.jerky(false);
        b.stay(true);
        let mut s = scene_of(g, &*b);
        for _ in 0..60 * 8 {
            s.step(&mut *b, DT, None);
            t.frame(world!(2, b, s, None, None, false));
        }
        let (mut first, mut last) = (None, 0);
        for n in 0..60 * 13 {
            b.meme(if n < 60 * 9 { meme } else { 0 });
            s.step(&mut *b, DT, None);
            let at = t.out.len();
            t.frame(world!(2, b, s, None, None, false));
            if b.dancing().map_or(false, |d| d.0 == i) {
                first.get_or_insert(at);
                last = t.out.len();
            }
        }
        let which = format!("thread_{}", DANCES[i].1);
        t.part(&which, from, was);
        match first {
            Some(first) => t.told(&format!("{dir}/{name}_{which}.wav"), i, first, last),
            None => println!("      NOT DANCED"),
        }
        t.rest();
    }
    // all of hers one after another, as the program changes them
    {
        let (from, was) = (t.out.len(), t.counts);
        let mut b = animal(2, 4);
        b.jerky(false);
        let mut s = scene_of(g, &*b);
        let mut m = crate::mode::Mode::default();
        let (mut now, mut ended, mut gaps) = (None, None, vec![]);
        for n in 0..60 * 150 {
            let c = m.step(8, &mut *b, &mut s, (-999., -999.), WHOLE, None, DT);
            s.step(&mut *b, DT, c);
            t.frame(world!(2, b, s, None, None, false));
            let d = b.dancing().map(|d| d.0);
            if d != now {
                if now.is_some() {
                    ended = Some(n);
                }
                if let (Some(d), Some(e)) = (d, ended) {
                    gaps.push(format!("{} after {:.1}", DANCES[d].1, (n - e) as f32 / 60.));
                }
                now = d;
            }
        }
        t.part("thread, in a row", from, was);
        println!("      stands before each, s: {}", gaps.join(", "));
        t.rest();
    }
    // the huntsman: a hunt with the strike and the meal, a dash beyond the edge, turns on the spot
    for scene in ["hunt", "hides", "turns"] {
        let (from, was) = (t.out.len(), t.counts);
        let mut b = animal(5, 2);
        b.jerky(true);
        b.stay(scene != "hunt");
        let mut s = scene_of(g, &*b);
        let (mut touches, mut down, taps) = (0, b.planted(), t.taps.len());
        let mut f = Fly::new(2 * 7919 + 3, WHOLE, true);
        let mut lurk = None;
        let mut gaze = crate::fly::Gaze::default();
        let (mut dice, mut after, mut way) = (dice(3), 0, 0.);
        for _ in 0..120 {
            s.step(&mut *b, DT, None);
            t.frame(world!(5, b, s, None, None, false));
            down = b.planted();
        }
        for n in 0..60 * 40 {
            let mut fly = None;
            let mut go = None;
            if scene == "hunt" {
                s.camera();
                let near = s.pixel(s.world_of(&*b));
                f.step(WHOLE, near, s.unit, (-999., -999.), None, DT);
                go = f.hunt(&mut *b, &s, crate::mind::sight(5), false, DT).1;
                fly = Some(&f);
                after += (f.does == Does::Held) as i32;
            } else if scene == "hides" {
                let l = lurk.get_or_insert_with(|| {
                    crate::huntsman::Lurk::new(s.pixel(s.world_of(&*b)), WHOLE, 3.)
                });
                if l.done(&mut *b, &s, false, &mut dice, DT) {
                    after = 999;
                } else {
                    l.act(&mut *b, &s);
                }
            } else {
                if n % 150 == 0 {
                    way = b.face() + 3.14;
                }
                let body = s.world_of(&*b);
                let (look, _) = gaze.step(&mut *b, body, V(way.cos(), way.sin(), 0.), 0., DT);
                b.drive(body, 0., look, 0.);
            }
            s.step(&mut *b, DT, go);
            let flees = scene == "hides" && n < 60;
            t.frame(world!(5, b, s, fly, None, flees));
            let p = b.planted();
            touches += (p & !down).count_ones();
            down = p;
            if after > 180 || scene == "turns" && n >= 60 * 10 {
                break;
            }
        }
        let which = format!("huntsman_{scene}");
        t.part(&which, from, was);
        println!(
            "      touches of its feet {touches}, steps heard {}",
            t.taps.len() - taps
        );
        t.piece(&format!("{dir}/{name}_{which}.wav"), from, t.out.len());
        t.rest();
    }
    t
}

fn device() {
    // the device with the volume at nought: every sample sent out is nought
    let clip = Arc::new(dance(Style::Natural, Dance::Figures, &mut dice(9)));
    let p = Player::new(Style::Natural, 0.);
    let c = p.seen.clone();
    let play = |p: &Player, round: bool| {
        p.send(Cmd::Play {
            clip: clip.clone(),
            gain: 1.,
            pan: 0.,
            round,
            tag: DANCING,
            wait: 0,
            from: 0,
        })
    };
    play(&p, true);
    std::thread::sleep(Duration::from_secs(2));
    p.send(Cmd::Stop(DANCING));
    std::thread::sleep(Duration::from_millis(2500));
    println!(
        "device: after quiet opened {}, closed {}, failed {}",
        c.opened.load(Relaxed),
        c.closed.load(Relaxed),
        c.failed.load(Relaxed)
    );
    play(&p, true);
    std::thread::sleep(Duration::from_millis(500));
    let t = Instant::now();
    drop(p);
    std::thread::sleep(Duration::from_millis(600)); // as at a change of style
    println!(
        "dropped while playing: closed {} of {} (within {:.1} s)",
        c.closed.load(Relaxed),
        c.opened.load(Relaxed),
        t.elapsed().as_secs_f32()
    );
    let p = Player::new(Style::Digital, 0.);
    let c2 = p.seen.clone();
    play(&p, false);
    std::thread::sleep(Duration::from_millis(400));
    let t = Instant::now();
    p.end();
    println!(
        "end while playing: waited {:.2} s, closed {} of {}; samples other than nought {}",
        t.elapsed().as_secs_f32(),
        c2.closed.load(Relaxed),
        c2.opened.load(Relaxed),
        c.loud.load(Relaxed) + c2.loud.load(Relaxed)
    );
    let t = Instant::now();
    std::hint::black_box(Ears::new(Style::Natural, false));
    println!(
        "turning the sound on: clips made in {:.1} ms",
        t.elapsed().as_secs_f64() * 1000.
    );
    let mut off = Sound::default();
    let t = Instant::now();
    off.hush();
    off.end();
    println!(
        "off: no thread, no device, {:?}; a Sound that is off holds {} bytes",
        t.elapsed(),
        std::mem::size_of::<Sound>()
    );
}

pub fn check(dir: &str) {
    std::panic::set_hook(Box::new(|e| eprintln!("{e}"))); // no message box
    if dir.is_empty() {
        println!("--sound folder");
        return;
    }
    let _ = std::fs::create_dir_all(dir);
    let g = crate::sys::card();
    for (style, name) in STYLES {
        println!("{name}:");
        let t = simulate(style, name, dir, &g);
        if let Err(e) = wav(&format!("{dir}/live_{name}.wav"), &t.out, 2) {
            println!("{e}");
        }
        numbers(&format!("live_{name}"), &t.out, 2);
        let seconds = t.out.len() as f32 / 2. / RATE;
        let jump = (0..2)
            .map(|c| {
                t.out
                    .iter()
                    .skip(c)
                    .step_by(2)
                    .zip(t.out.iter().skip(c + 2).step_by(2))
                    .fold(0f32, |m, (a, b)| m.max((b - a).abs()))
            })
            .fold(0f32, f32::max);
        let most = t
            .taps
            .iter()
            .map(|a| t.taps.iter().filter(|b| **b >= *a && **b < *a + 1.).count())
            .max()
            .unwrap_or(0);
        println!("  steps in all {}, most within any one second {most}; largest jump between two samples {jump:.4}; mixing {:.3} % of one core", t.taps.len(), t.busy / seconds as f64 * 100.);
    }
    // QUIET=1: files only, the sound device is not even opened
    if std::env::var("QUIET").is_err() {
        device();
    }
}
