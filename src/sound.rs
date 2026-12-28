// Sounds of the animals, made by arithmetic: mono f32 clips at 44100 Hz and a small mixer. No files, no system calls.
// Numbers marked "measured" come from recordings or papers, everything else is our own choice.
use crate::math::Dice;
use std::f32::consts::{PI, TAU};
use std::sync::Arc;

pub const RATE: f32 = 44100.;
pub const VOICES: usize = 16;

#[derive(Clone, Copy, PartialEq)]
pub enum Style {
    Natural,
    Digital,
}
pub const STYLES: [(Style, &str); 2] = [(Style::Natural, "natural"), (Style::Digital, "digital")];
#[derive(Clone, Copy)]
pub enum Walker {
    Tarantula,
    Widow,
    Harvestman,
    Jumper,
}
#[derive(Clone, Copy)]
pub enum Dance {
    Figures,
    Shake,
    Stick,
    Crab,
    Microwave,
    Cat,
    Film,
    Wave,
    Press,
    Yoyo,
    Swing,
    Harp,
}
/// in the order of the numbers the animal tells (Animal::dancing)
pub const DANCES: [(Dance, &str); 12] = [
    (Dance::Figures, "dance"),
    (Dance::Shake, "shake"),
    (Dance::Stick, "stick"),
    (Dance::Crab, "crab"),
    (Dance::Microwave, "microwave"),
    (Dance::Cat, "cat"),
    (Dance::Film, "film"),
    (Dance::Wave, "wave"),
    (Dance::Press, "press"),
    (Dance::Yoyo, "yoyo"),
    (Dance::Swing, "swing"),
    (Dance::Harp, "harp"),
];

pub fn dice(seed: u64) -> Dice {
    let mut d = Dice(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    for _ in 0..8 {
        d.one();
    }
    d
}

fn len(s: f32) -> usize {
    (s * RATE) as usize
}
fn level(style: Style) -> f32 {
    match style {
        Style::Natural => 0.8,
        Style::Digital => 0.62,
    }
}

#[derive(Clone, Copy)]
struct Filter {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}
impl Filter {
    fn new(kind: u8, f: f32, q: f32) -> Filter {
        let (s, c) = (TAU * f.min(RATE * 0.45) / RATE).sin_cos();
        let a = s / (2. * q);
        let a0 = 1. + a;
        let (b0, b1, b2) = match kind {
            b'l' => ((1. - c) / 2., 1. - c, (1. - c) / 2.),
            b'h' => ((1. + c) / 2., -1. - c, (1. + c) / 2.),
            _ => (a, 0., -a),
        };
        Filter {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: -2. * c / a0,
            a2: (1. - a) / a0,
            x1: 0.,
            x2: 0.,
            y1: 0.,
            y2: 0.,
        }
    }
    fn run(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }
}
fn filtered(v: &mut [f32], kind: u8, f: f32, q: f32) {
    let mut k = Filter::new(kind, f, q);
    for x in v {
        *x = k.run(*x);
    }
}
fn noise(d: &mut Dice) -> f32 {
    d.one() * 2. - 1.
}
fn square(phase: f32) -> f32 {
    if phase.fract() < 0.5 {
        1.
    } else {
        -1.
    }
}

/// no constant part, no step at either end, the loudest point at `peak`
fn finish(mut v: Vec<f32>, peak: f32) -> Vec<f32> {
    filtered(&mut v, b'h', 40., 0.7);
    let n = v.len();
    let (a, z) = (len(0.0007).min(n / 4), len(0.006).min(n / 3));
    for i in 0..a {
        v[i] *= i as f32 / a as f32;
    }
    for i in 0..z {
        v[n - 1 - i] *= i as f32 / z as f32;
    }
    let top = v.iter().fold(1e-6f32, |m, x| m.max(x.abs()));
    for x in &mut v {
        *x *= peak / top;
    }
    v
}
/// adds `clip` at `at` seconds; a loop takes the tail round to its beginning
fn put(to: &mut [f32], at: f32, gain: f32, clip: &[f32], round: bool) {
    let n = to.len();
    if n == 0 {
        return;
    }
    let from = (at.max(0.) * RATE) as usize;
    for (i, x) in clip.iter().enumerate() {
        let mut o = from + i;
        if o >= n {
            if !round {
                break;
            }
            o %= n;
        }
        to[o] += x * gain;
    }
}

/// a claw on a desk: a dry tick, each one a little different
pub fn step(style: Style, who: Walker, d: &mut Dice) -> Vec<f32> {
    let (long, pitch, weight) = match who {
        Walker::Tarantula => (0.014, 1500., 1.0),
        Walker::Widow => (0.009, 3100., 0.65),
        Walker::Harvestman => (0.0055, 5200., 0.45),
        Walker::Jumper => (0.008, 2500., 0.8),
    };
    let f = pitch * 2f32.powf(d.from(-0.35, 0.35));
    let n = len(long * d.from(0.85, 1.2));
    let mut v = vec![0.; n];
    if style == Style::Digital {
        let f = 220. * 2f32.powf((12. * (f / 220.).log2()).round() / 12.);
        for (i, x) in v.iter_mut().enumerate() {
            let t = i as f32 / RATE;
            *x = square(t * f) * (-t / (long * 0.22)).exp();
        }
    } else {
        /* the material: two resonances whose ratio and sharpness are drawn anew every time */
        let mut a = Filter::new(b'b', f, d.from(3., 8.));
        let mut b = Filter::new(b'b', f * d.from(1.6, 2.9), d.from(4., 10.));
        let mix = d.from(0.25, 0.9);
        let attack = 0.0002;
        for (i, x) in v.iter_mut().enumerate() {
            let t = i as f32 / RATE;
            let hit = noise(d) * (-t / 0.0011).exp() + if i == 2 { 1.5 } else { 0. };
            *x = (a.run(hit) + mix * b.run(hit)) * (t / attack).min(1.) * (-t / (long * 0.3)).exp();
            if let Walker::Tarantula = who {
                *x += 0.09 * (TAU * 230. * t).sin() * (-t / 0.004).exp();
            } // the pad of a heavy foot
        }
    }
    finish(v, 0.085 * weight * level(style) * d.from(0.6, 1.))
}

/// stridulation of a tarantula. Measured: 3-5 kHz in Theraphosa blondi (Marshall et al. 1995 as cited by a 2024 study); pulses of a few ms in Asian species.
pub fn hiss(style: Style, d: &mut Dice) -> Vec<f32> {
    let long = d.from(0.45, 0.8);
    let n = len(long);
    let mut v = vec![0.; n];
    let mut at = 0.;
    while at < long {
        // teeth: the hairs let go one bunch after another
        let tooth = d.from(0.0035, 0.0068);
        let a = d.from(0.5, 1.);
        let from = len(at);
        let m = len(tooth);
        for i in 0..m {
            if from + i < n {
                v[from + i] = a * (PI * i as f32 / m as f32).sin();
            }
        }
        at += tooth + d.from(0.001, 0.006);
    }
    let mut held = 0.;
    for (i, x) in v.iter_mut().enumerate() {
        if style != Style::Digital || i % 5 == 0 {
            held = noise(d);
        }
        let t = i as f32 / long / RATE;
        *x = held * (*x + 0.06) * (t / 0.08).min(1.) * ((1. - t) / 0.35).min(1.);
    }
    match style {
        Style::Natural => {
            filtered(&mut v, b'b', 4000., 1.3);
            filtered(&mut v, b'h', 2600., 0.7);
            filtered(&mut v, b'l', 5600., 0.7);
        }
        Style::Digital => filtered(&mut v, b'h', 1800., 0.7),
    }
    finish(v, 0.17 * level(style))
}

/// one element of a courtship song: a drumming on the floor around `f` Hz
fn element(style: Style, f: f32, long: f32, rough: f32, d: &mut Dice) -> Vec<f32> {
    let n = len(long);
    let mut v = vec![0.; n];
    let mut band = Filter::new(b'b', f * 6., 1.5);
    for (i, x) in v.iter_mut().enumerate() {
        let t = i as f32 / RATE;
        let env = (t / 0.004).min(1.) * ((long - t) / (long * 0.6)).min(1.).max(0.);
        let tone = (TAU * f * t).sin() + 0.35 * (TAU * 2. * f * t).sin();
        *x = env
            * match style {
                /* a laptop speaker loses what lies under 200 Hz, so the measured tone is overdriven and gets a rasp of the floor: both our own */
                Style::Natural => {
                    (3. * tone).tanh() * 0.7
                        + band.run(noise(d)) * rough * 2.5
                        + if i < 90 { noise(d) * 0.5 } else { 0. }
                }
                Style::Digital => {
                    square(t * f * 2.)
                        * if (t * f / 4.).fract() < 0.75 {
                            0.8
                        } else {
                            0.2
                        }
                        + square(t * f * 8.) * rough * 0.4
                }
            };
    }
    v
}

/// a jumping spider dancing before a female: motifs that change and grow.
/// Measured (Maratus volans, Girard et al. 2011): bumps 113 ms 159 Hz at 12/s; rumps 102 ms 128 Hz; swish 210 ms 192 Hz; crunch 92 ms 165 Hz;
/// roll pulses 86 ms 138 Hz at 9.6/s; tail 422 ms 157 Hz; grinds 48 ms 163 Hz at 12.6/s, the pauses shrinking. Buzz of Habronattus: 65 Hz with harmonics.
pub fn courtship(style: Style, d: &mut Dice) -> Vec<f32> {
    let mut v = vec![0.; len(8.)];
    let mut at = 0.05;
    let bumps = element(style, 159., 0.07, 0.3, d);
    let rump = element(style, 128., 0.102, 0.2, d);
    for k in 0..2 {
        // rumble and rumps, from afar
        let g = 0.4 + 0.1 * k as f32;
        let many = 4 + k;
        for _ in 0..many {
            put(&mut v, at, g * d.from(0.7, 1.), &bumps, false);
            at += 1. / 12.1;
        }
        at += 0.07;
        for i in 0..3 {
            put(&mut v, at, g * (1.25 - 0.1 * i as f32), &rump, false);
            at += 0.102 + 0.16;
        }
        at += 0.22;
    }
    let (swish, crunch, roll, tail) = (
        element(style, 192., 0.21, 0.6, d),
        element(style, 165., 0.092, 1.0, d),
        element(style, 138., 0.06, 0.4, d),
        element(style, 157., 0.42, 0.25, d),
    );
    put(&mut v, at, 0.55, &swish, false);
    at += 0.21;
    put(&mut v, at, 0.85, &crunch, false);
    at += 0.11;
    for i in 0..5 {
        put(&mut v, at, 0.6 + 0.04 * i as f32, &roll, false);
        at += 1. / 9.6;
    }
    put(&mut v, at, 0.55, &tail, false);
    at += 0.55;
    let grind = element(style, 163., 0.048, 0.8, d);
    for (j, many) in [3, 5, 8].into_iter().enumerate() {
        for i in 0..many {
            put(
                &mut v,
                at,
                0.62 + 0.1 * j as f32 + 0.015 * i as f32,
                &grind,
                false,
            );
            at += 1. / 12.6;
        }
        at += 0.26 - 0.09 * j as f32;
    }
    let n = len(0.75);
    let mut buzz = vec![0.; n];
    for (i, x) in buzz.iter_mut().enumerate() {
        let t = i as f32 / RATE;
        let s = if style == Style::Digital {
            square(t * 130.) * 0.6 + square(t * 65.) * 0.4
        } else {
            (1..=4)
                .map(|h| (TAU * 65. * h as f32 * t).sin() / (h as f32).sqrt())
                .sum::<f32>()
                * 0.6
        };
        *x = if style == Style::Natural {
            (2.5 * s).tanh()
        } else {
            s
        } * (0.35 + 0.65 * t / 0.75)
            * ((0.75 - t) / 0.08).min(1.);
    }
    put(&mut v, at, 1., &buzz, false);
    at += 0.8;
    v.truncate(len(at));
    finish(v, 0.15 * level(style))
}

/// the purr of a wolf spider on a dry leaf, here for an animal sitting on a pale window ("paper").
/// Measured by us from the authors' recording (Sweger & Uetz, Gladicosa gulosa): bursts of 0.25-0.37 s, about 35 pulses a second, most of it 0.9-3 kHz, a burst every 0.7-1 s.
pub fn purr(style: Style, d: &mut Dice) -> Vec<f32> {
    let mut v = vec![0.; len(3.)];
    let mut at = 0.05;
    for _ in 0..3 {
        let long = d.from(0.25, 0.37);
        let n = len(long);
        let mut b = vec![0.; n];
        let period = 1. / d.from(33., 38.);
        for (i, x) in b.iter_mut().enumerate() {
            let t = i as f32 / RATE;
            let p = (t / period).fract();
            let pulse = if p < 0.65 {
                (PI * p / 0.65).sin().powi(2)
            } else {
                0.
            };
            *x = pulse
                * (PI * t / long).sin().sqrt()
                * if style == Style::Digital {
                    square(t * 880.) * 0.6 + square(t * 1320.) * 0.4
                } else {
                    noise(d)
                };
        }
        match style {
            Style::Natural => {
                filtered(&mut b, b'b', 1750., 1.4);
                filtered(&mut b, b'h', 800., 0.7);
            }
            Style::Digital => filtered(&mut b, b'l', 4000., 0.7),
        }
        put(&mut v, at, d.from(0.85, 1.), &b, false);
        at += d.from(0.7, 1.0);
    }
    v.truncate(len(at));
    finish(v, 0.075 * level(style))
}

/// the end of a fly: a crumpled bit of its hum and a short squeak (invented: a real fly does not squeak)
pub fn squeak(style: Style, d: &mut Dice) -> Vec<f32> {
    let n = len(0.11);
    let mut v = vec![0.; n];
    let mut phase = 0.;
    for (i, x) in v.iter_mut().enumerate() {
        let t = i as f32 / RATE;
        let crumple = if t < 0.03 {
            ((t * 260.).fract() * 2. - 1.) * (1. - t / 0.03) * 0.6
                + noise(d) * 0.3 * (-t / 0.004).exp()
        } else {
            0.
        };
        let u = ((t - 0.025) / 0.075).clamp(0., 1.);
        phase += (1500. + 1400. * (PI * u * 0.8).sin() + 90. * (TAU * 55. * t).sin()) / RATE;
        let s = if style == Style::Digital {
            square(phase) * 0.6
        } else {
            (TAU * phase).sin()
        };
        *x = crumple + s * (PI * u).sin().max(0.).powf(0.7);
    }
    finish(v, 0.17 * level(style))
}

/// a plucked string
fn pluck(style: Style, f: f32, long: f32, d: &mut Dice) -> Vec<f32> {
    let n = len(long);
    let mut v = vec![0.; n];
    if style == Style::Digital {
        for (i, x) in v.iter_mut().enumerate() {
            let t = i as f32 / RATE;
            *x = square(t * f * if t < 0.03 { 2. } else { 1. }) * (-t * 7. / long).exp();
        }
        return v;
    }
    let m = (RATE / f).max(2.) as usize;
    let mut ring: Vec<f32> = (0..m).map(|_| noise(d)).collect();
    let keep = (0.001f32).powf(1. / (f * long));
    for (i, x) in v.iter_mut().enumerate() {
        let k = i % m;
        *x = ring[k];
        ring[k] = keep * (0.5 * ring[k] + 0.5 * ring[(k + 1) % m]);
    }
    v
}

/// a thread of the web is touched
pub fn web(style: Style, d: &mut Dice) -> Vec<f32> {
    let f = d.from(750., 1150.);
    let mut v = pluck(style, f, 0.55, d);
    let second = pluck(style, f * d.from(1.47, 1.53), 0.3, d);
    put(&mut v, 0.035, 0.35, &second, false);
    finish(v, 0.09 * level(style))
}

/// a start of fright: a tiny crackle of a machine (invented)
pub fn startle(style: Style, d: &mut Dice) -> Vec<f32> {
    let mut v = vec![0.; len(0.07)];
    let mut at = 0.;
    while at < 0.06 {
        let long = d.from(0.003, 0.008);
        let f = d.from(900., 5200.);
        let b: Vec<f32> = (0..len(long))
            .map(|i| {
                let t = i as f32 / RATE;
                let w = (PI * t / long).sin().max(0.).sqrt();
                w * match style {
                    Style::Digital => square(t * f),
                    Style::Natural => (3. * (TAU * f * t).sin()).tanh() * 0.7 + noise(d) * 0.3,
                }
            })
            .collect();
        put(&mut v, at, d.from(0.4, 1.), &b, false);
        at += long + d.from(0.001, 0.006);
    }
    filtered(&mut v, b'l', 7000., 0.7);
    finish(v, 0.06 * level(style))
}

/// a paw strikes the floor: the big drum
fn thump(style: Style, high: f32, d: &mut Dice) -> Vec<f32> {
    let mut phase = 0.;
    let v: Vec<f32> = (0..len(0.11))
        .map(|i| {
            let t = i as f32 / RATE;
            phase += (high * 0.5 + high * 0.6 * (-t / 0.018).exp()) / RATE;
            let s = if style == Style::Digital {
                square(phase) * 0.6
            } else {
                (TAU * phase).sin() + 0.3 * (2. * TAU * phase).sin()
            };
            s * (-t / 0.032).exp() * (t / 0.002).min(1.) * ((0.11 - t) / 0.02).min(1.)
                + if style == Style::Natural {
                    noise(d) * 0.35 * (-t / 0.002).exp()
                } else {
                    0.
                }
        })
        .collect();
    v
}
/// a scrape of bristles: the hat
fn scrape(style: Style, long: f32, d: &mut Dice) -> Vec<f32> {
    let mut held = 0.;
    let mut v: Vec<f32> = (0..len(long))
        .map(|i| {
            let t = i as f32 / RATE;
            if style != Style::Digital || i % 6 == 0 {
                held = noise(d);
            }
            held * (0.55 + 0.45 * (TAU * 190. * t).sin())
                * (t / 0.003).min(1.)
                * ((long - t) / long).max(0.).powf(1.5)
        })
        .collect();
    filtered(&mut v, b'b', 4800., 1.2);
    v
}
/// the abdomen hums: the bass
fn hum(style: Style, f: f32, long: f32) -> Vec<f32> {
    let v: Vec<f32> = (0..len(long))
        .map(|i| {
            let t = i as f32 / RATE;
            let s = match style {
                Style::Digital => square(t * f) * 0.5 + square(t * f * 2.) * 0.2,
                _ => {
                    (1..=5)
                        .map(|h| (TAU * f * h as f32 * t).sin() / h as f32)
                        .sum::<f32>()
                        * 0.6
                }
            };
            s * (t / 0.015).min(1.) * ((long - t) / 0.05).min(1.).max(0.)
        })
        .collect();
    v
}
/// a double snap of claws
fn clack(style: Style, d: &mut Dice) -> Vec<f32> {
    let mut v = vec![0.; len(0.06)];
    let a = step(style, Walker::Tarantula, d);
    let b = step(style, Walker::Jumper, d);
    put(&mut v, 0., 10., &a, false);
    put(&mut v, 0.028, 9., &b, false);
    v
}
fn note(base: f32, semitones: i32) -> f32 {
    base * 2f32.powf(semitones as f32 / 12.)
}

/// the bell of the microwave
pub fn ding(style: Style) -> Vec<f32> {
    let v = (0..len(0.9))
        .map(|i| {
            let t = i as f32 / RATE;
            let s = if style == Style::Digital {
                square(t * 2093.) * 0.5
            } else {
                (TAU * 2093. * t).sin() + 0.4 * (TAU * 5274. * t).sin() * (-t * 9.).exp()
            };
            s * (-t * 4.5).exp()
        })
        .collect();
    finish(v, 0.07 * level(style))
}

/// the length of one beat of a dance, seconds, and how many beats its loop has. Taken from the movements in beast.rs
pub fn beat(which: Dance) -> (f32, usize) {
    match which {
        Dance::Figures => (1. / 1.9, 8),    /* beat += dt * 1.9 */
        Dance::Shake => (TAU / 11., 11), /* sway 11 rad/s, bob 15 rad/s: both come round after TAU seconds */
        Dance::Stick => (PI / 6.6, 8),   /* sin(t * 6.6): an end of the sway every half turn */
        Dance::Crab => (1. / 2.08, 8),   /* |sin(t * 2.08 PI)| */
        Dance::Microwave => (TAU / 2.3, 1), /* one turn of the plate */
        Dance::Film => (1., 4),          /* once */
        Dance::Wave => (PI / 9.5, 8),    /* the leg: sin(t * 9.5) */
        Dance::Press => (4. / 3., 8),    /* cos(t * 1.5 PI): at the bottom in the middle of each */
        Dance::Yoyo => (2.5, 4),         /* a drop, the bounce at 0.35 of it, up from 0.65 */
        Dance::Swing => (1.8, 6), /* sin(t * 2 PI / 1.8): grows for three swings, dies in the last two */
        Dance::Harp => (0.5, 8),  /* a claw lets go at 0.6 of every beat */
        Dance::Cat => (0.5, 8),   /* nod sin(t * 2 PI), taps sin(t * 4 PI) */
    }
}

/// a loop that starts together with the movement (mt = 0, beat = 0) and repeats without a seam. The tunes are our own.
pub fn dance(style: Style, which: Dance, d: &mut Dice) -> Vec<f32> {
    let (b, beats) = beat(which);
    let long = b * beats as f32;
    let n = (long * RATE).round() as usize;
    let mut v = vec![0.; n];
    let tune =
        |v: &mut Vec<f32>, base: f32, gain: f32, ring: f32, notes: &[(f32, i32)], d: &mut Dice| {
            for &(at, s) in notes {
                let p = pluck(style, note(base, s), ring, d);
                put(v, at * b, gain, &p, true);
            }
        };
    match which {
        Dance::Figures => {
            // the body is lowest on every beat
            for k in 0..8 {
                let t = thump(style, if k % 2 == 0 { 120. } else { 170. }, d);
                put(
                    &mut v,
                    k as f32 * b,
                    if k % 4 == 0 { 1. } else { 0.75 },
                    &t,
                    true,
                );
                let s = scrape(style, 0.07, d);
                put(&mut v, (k as f32 + 0.5) * b, 0.6, &s, true);
            }
            for (k, s) in [0, 0, -5, -2].into_iter().enumerate() {
                let h = hum(style, note(98., s), b * 0.9);
                put(&mut v, (2 * k) as f32 * b, 0.35, &h, true);
                put(&mut v, (2 * k + 1) as f32 * b, 0.25, &h, true);
            }
            tune(
                &mut v,
                494.,
                0.3,
                0.45,
                &[
                    (0.5, 0),
                    (1.5, 7),
                    (2.0, 10),
                    (3.5, 5),
                    (4.5, 3),
                    (5.5, 12),
                    (6.75, 8),
                    (7.5, 2),
                ],
                d,
            );
        }
        Dance::Shake => {
            // trembles: thumps at the ends of the sway, rattles with the bob
            for k in 0..22 {
                let t = thump(style, if k % 2 == 0 { 140. } else { 185. }, d);
                put(&mut v, (k as f32 + 0.5) * PI / 11., 0.45, &t, true);
            }
            for k in 0..15 {
                for j in 0..3 {
                    let s = scrape(style, 0.028, d);
                    put(
                        &mut v,
                        (k as f32 + 0.25) * TAU / 15. + j as f32 * 0.03,
                        0.55 - 0.1 * j as f32,
                        &s,
                        true,
                    );
                }
            }
            let f = (65. * long).round() / long;
            let h = hum(style, f, long);
            for (i, x) in v.iter_mut().enumerate() {
                let t = i as f32 / RATE;
                *x += 0.22 * h.get(i).copied().unwrap_or(0.) * (11. * t).sin().abs();
            }
            tune(
                &mut v,
                659.,
                0.2,
                0.35,
                &[
                    (1.0, 1),
                    (1.5, 0),
                    (4.0, 6),
                    (4.5, 5),
                    (8.0, -4),
                    (8.5, -5),
                    (9.0, -4),
                ],
                d,
            );
        }
        Dance::Stick => {
            // a slow creak that goes with the sway
            let raw: Vec<f32> = (0..n).map(|_| noise(d)).collect();
            let mut k = Filter::new(b'b', 1500., 5.);
            for pass in 0..2 {
                for i in 0..n {
                    let t = i as f32 / RATE;
                    if i % 64 == 0 {
                        let new = Filter::new(b'b', 1300. + 800. * (6.6 * t).sin(), 5.);
                        k = Filter {
                            x1: k.x1,
                            x2: k.x2,
                            y1: k.y1,
                            y2: k.y2,
                            ..new
                        };
                    }
                    let y = k.run(raw[i]);
                    if pass == 1 {
                        v[i] += 0.55 * y * (6.6 * t).cos().abs();
                    }
                }
            }
            for k in 0..8 {
                let t = thump(style, if k % 2 == 0 { 105. } else { 135. }, d);
                put(&mut v, (k as f32 + 0.5) * b, 0.8, &t, true);
            }
            tune(
                &mut v,
                392.,
                0.35,
                0.9,
                &[(0.0, 0), (2.5, -3), (4.0, 4), (6.5, 2)],
                d,
            );
            for (k, s) in [0, -4].into_iter().enumerate() {
                let h = hum(style, note(82., s), b * 3.);
                put(&mut v, (4 * k) as f32 * b + 0.05, 0.16, &h, true);
            }
        }
        Dance::Crab => {
            // lands on every beat, snaps between, turns round every four
            for k in 0..8 {
                let t = thump(style, 135., d);
                put(&mut v, k as f32 * b, 0.9, &t, true);
                let c = clack(style, d);
                put(&mut v, (k as f32 + 0.5) * b, 0.7, &c, true);
                if k % 4 == 3 {
                    put(&mut v, (k as f32 + 0.75) * b, 0.6, &c, true);
                }
            }
            for (k, s) in [0, 0, 0, 0, -5, -5, -5, -3].into_iter().enumerate() {
                let h = hum(style, note(98., s), b * 0.45);
                put(&mut v, (k as f32 + 0.25) * b, 0.3, &h, true);
            }
            tune(
                &mut v,
                587.,
                0.28,
                0.2,
                &[
                    (0.5, 4),
                    (1.0, 4),
                    (2.25, 9),
                    (3.0, 7),
                    (4.5, -1),
                    (5.0, 2),
                    (6.25, 6),
                    (7.0, 11),
                ],
                d,
            );
        }
        Dance::Microwave => {
            // as in a kitchen: the air of the fan, a mains hum under it, the plate knocks softly twice a turn; no tune. The bell comes when it stops
            let hz = |f: f32| (f * long).round() / long;
            let (a, b2) = (hz(100.), hz(200.));
            let edge = len(0.25);
            let m = v.len();
            let mut air = Vec::with_capacity(m + edge);
            let (mut lo, mut lower) = (0f32, 0f32);
            for _ in 0..m + edge {
                let x = d.one() * 2. - 1.;
                lo += (x - lo) * 0.09;
                lower += (lo - lower) * 0.02;
                air.push(lo - lower);
            }
            for (i, x) in v.iter_mut().enumerate() {
                let t = i as f32 / RATE; /* the seam of the loop: the end of the noise runs into its beginning */
                let n = if i < edge {
                    let k = i as f32 / edge as f32;
                    air[i] * k.sqrt() + air[m + i] * (1. - k).sqrt()
                } else {
                    air[i]
                };
                *x = n * 0.55 + (TAU * a * t).sin() * 0.05 + (TAU * b2 * t).sin() * 0.035;
            }
            for k in 0..2 {
                let q = thump(style, 210., d);
                put(&mut v, (k as f32 + 0.3) * long / 2., 0.10, &q, true);
            }
        }
        Dance::Yoyo => {
            // notes run down as she falls, a soft thud where the silk holds, and up again
            for k in 0..4 {
                let at = k as f32;
                for (j, s) in [12, 9, 5].into_iter().enumerate() {
                    let p = pluck(style, note(330., s), 0.25, d);
                    put(&mut v, (at + 0.05 + 0.1 * j as f32) * b, 0.3, &p, true);
                }
                let t = thump(style, 105., d);
                put(&mut v, (at + 0.35) * b, 0.9, &t, true);
                for (j, s) in [0, 4, 7, 12].into_iter().enumerate() {
                    let p = pluck(style, note(330., s + [0, 2, 0, 5][k]), 0.3, d);
                    put(&mut v, (at + 0.67 + 0.08 * j as f32) * b, 0.35, &p, true);
                }
            }
        }
        Dance::Swing => {
            // a breath of air at each end of the swing, as loud as the swing is wide
            for k in 0..12 {
                let at = 0.25 + 0.5 * k as f32;
                let c = (at / 3.).min(1.) * (1. - ((at - 4.) / 2.).clamp(0., 1.));
                let s = scrape(style, 0.22, d);
                put(&mut v, at * b - 0.1, 0.25 + 0.6 * c, &s, true);
                let p = pluck(style, note(294., if k % 2 == 0 { 0 } else { 7 }), 0.7, d);
                put(&mut v, at * b, 0.08 + 0.3 * c, &p, true);
            }
        }
        Dance::Harp => {
            // every thread has its note
            tune(
                &mut v,
                392.,
                0.4,
                0.8,
                &[
                    (0.6, 0),
                    (1.6, 7),
                    (2.6, 4),
                    (3.6, 9),
                    (4.6, 2),
                    (5.6, 12),
                    (6.6, 4),
                    (7.6, 7),
                ],
                d,
            );
        }
        Dance::Cat => {
            // lazy taps of one paw and a nod once a second
            for k in 0..8 {
                let c = step(style, Walker::Tarantula, d);
                put(&mut v, (k as f32 + 0.5) * b, 8., &c, true);
            }
            for k in 0..4 {
                let t = thump(style, 115., d);
                put(&mut v, k as f32 + 0.25, 0.85, &t, true);
                let s = scrape(style, 0.16, d);
                put(&mut v, k as f32 + 0.75, 0.35, &s, true);
            }
            for (k, s) in [0, -2].into_iter().enumerate() {
                let mut h = hum(style, note(65., s), 0.7);
                for (i, x) in h.iter_mut().enumerate() {
                    *x *= (TAU * 26. * i as f32 / RATE).sin().max(0.);
                }
                put(&mut v, (2 * k) as f32 + 0.25, 0.35, &h, true);
            }
            tune(
                &mut v,
                523.,
                0.3,
                0.7,
                &[(1.5, 7), (3.5, 5), (5.5, 10), (7.5, 0)],
                d,
            );
        }
        Dance::Film => {
            // a fall and an end, once
            for (k, s) in [12, 8, 5, 0, -7].into_iter().enumerate() {
                let p = pluck(style, note(330., s), 0.7, d);
                put(
                    &mut v,
                    0.05 + 0.19 * k as f32 + 0.02 * (k * k) as f32,
                    0.5 - 0.04 * k as f32,
                    &p,
                    false,
                );
            }
            let mut phase = 0.;
            for (i, x) in v.iter_mut().enumerate().take(len(1.7)) {
                let t = i as f32 / RATE;
                phase += 220. * (1. - 0.75 * t / 1.7) / RATE;
                let s = if style == Style::Digital {
                    square(phase) * 0.5
                } else {
                    (TAU * phase).sin()
                        + 0.5 * (2. * TAU * phase).sin()
                        + 0.3 * (3. * TAU * phase).sin()
                };
                *x += 0.3 * s * (t / 0.02).min(1.) * (1. - t / 1.7);
            }
            let t = thump(style, 90., d);
            put(&mut v, 1.75, 1., &t, false);
        }
        Dance::Wave => {
            // light: a small tick at each end of the wave
            for k in 0..8 {
                let c = step(style, Walker::Jumper, d);
                put(
                    &mut v,
                    k as f32 * b,
                    if k % 4 == 0 { 9. } else { 5.5 },
                    &c,
                    true,
                );
            }
            tune(
                &mut v,
                698.,
                0.3,
                0.25,
                &[(1.0, 0), (3.0, 4), (5.0, 2), (6.0, 9), (7.0, 7)],
                d,
            );
        }
        Dance::Press => {
            // counts the pushes: one note higher each time
            for (k, s) in [0, 2, 3, 5, 7, 8, 10, 12].into_iter().enumerate() {
                let t = thump(style, 110., d);
                put(&mut v, (k as f32 + 0.5) * b, 1., &t, true);
                let p = pluck(style, note(392., s), 0.4, d);
                put(&mut v, (k as f32 + 0.5) * b + 0.04, 0.4, &p, true);
                let h = hum(style, 65., b * 0.35);
                put(&mut v, k as f32 * b + 0.1, 0.18, &h, true); // the strain of the way down
            }
        }
    }
    let mean = v.iter().sum::<f32>() / n as f32;
    let top = v.iter().fold(1e-6f32, |m, x| m.max((x - mean).abs()));
    let k = 0.2 * level(style) / top
        * match which {
            Dance::Microwave => 0.22,
            Dance::Harp => 0.6,
            Dance::Swing => 0.8,
            _ => 1.,
        };
    for x in &mut v {
        *x = (*x - mean) * k;
    }
    v
}

/// the hum of a house fly, played as long as it flies. Measured wing beat: 130-180 Hz in free and tethered flight.
pub struct Buzz {
    style: Style,
    table: Vec<f32>,
    phase: f32,
    gain: f32,
    want: f32,
    speed: f32,
    to_speed: f32,
    fall: f32,
    pan: f32,
    to_pan: f32,
    wob: [f32; 2],
    aim: [f32; 2],
    next: u32,
    dice: Dice,
}
impl Buzz {
    pub fn new(style: Style) -> Buzz {
        let many = match style {
            Style::Natural => 14,
            Style::Digital => 9,
        };
        let mut table: Vec<f32> = (0..2048)
            .map(|i| {
                let p = TAU * i as f32 / 2048.;
                (1..=many)
                    .map(|h| {
                        let h = h as f32;
                        if style == Style::Digital {
                            (PI * h * 0.25).sin() * (h * p).cos() / h
                        } else {
                            (h * p + h * h * 0.7).sin() / h.powf(0.8)
                        }
                    })
                    .sum()
            })
            .collect();
        let top = table.iter().fold(0f32, |m, x| m.max(x.abs()));
        for x in &mut table {
            *x /= top;
        }
        Buzz {
            style,
            table,
            phase: 0.,
            gain: 0.,
            want: 0.,
            speed: 0.,
            to_speed: 0.,
            fall: 0.015,
            pan: 0.,
            to_pan: 0.,
            wob: [0.; 2],
            aim: [0.; 2],
            next: 0,
            dice: dice(77),
        }
    }
    /// `speed` and `near` from 0 to 1, `pan` from -1 (left) to 1
    pub fn fly(&mut self, speed: f32, near: f32, pan: f32) {
        self.want = 0.06 /* half of what it was in the samples */ * level(self.style) * (0.55 + 0.45 * speed.clamp(0., 1.)) * (0.45 + 0.55 * near.clamp(0., 1.));
        self.to_speed = speed.clamp(0., 1.);
        self.to_pan = pan;
        self.fall = 0.02;
    }
    pub fn land(&mut self) {
        self.want = 0.;
        self.fall = 0.025;
    }
    /// caught: gone at once, but over a few milliseconds, or it clicks
    pub fn cut(&mut self) {
        self.want = 0.;
        self.fall = 0.002;
    }
    pub fn sounds(&self) -> bool {
        self.want > 0. || self.gain > 1e-4
    }
    fn add(&mut self, out: &mut [f32]) {
        if !self.sounds() {
            self.gain = 0.;
            return;
        }
        let (l, r) = sides(self.pan);
        let up = 1. - (-1. / (0.03 * RATE)).exp();
        let down = 1. - (-1. / (self.fall * RATE)).exp();
        let slow = 1. - (-1. / (0.025 * RATE)).exp();
        let (mut l, mut r) = (l, r);
        for (i, f) in out.chunks_exact_mut(2).enumerate() {
            if self.next == 0 {
                self.next = self.dice.from(0.03, 0.09).mul_add(RATE, 0.) as u32;
                self.aim = [noise(&mut self.dice), noise(&mut self.dice)];
            }
            self.next -= 1;
            for k in 0..2 {
                self.wob[k] += (self.aim[k] - self.wob[k]) * slow;
            }
            self.gain += (self.want - self.gain) * if self.want > self.gain { up } else { down };
            self.speed += (self.to_speed - self.speed) * slow;
            if i % 64 == 0 {
                self.pan += (self.to_pan - self.pan) * 0.2;
                (l, r) = sides(self.pan);
            }
            let mut hz = 165. * (1. + 0.13 * self.speed + 0.035 * self.wob[0]);
            if self.style == Style::Digital {
                hz = (hz / 6.).round() * 6.;
            }
            self.phase = (self.phase + hz / RATE).fract();
            let at = self.phase * 2048.;
            let k = at as usize;
            let s = self.table[k & 2047]
                + (self.table[(k + 1) & 2047] - self.table[k & 2047]) * (at - k as f32);
            let s = s * self.gain * (1. + 0.18 * self.wob[1]);
            f[0] += s * l;
            f[1] += s * r;
        }
    }
}

/// equal power; in the middle each side gets 1
fn sides(pan: f32) -> (f32, f32) {
    let a = (pan.clamp(-1., 1.) + 1.) * PI / 4.;
    (a.cos() * 1.4142, a.sin() * 1.4142)
}

struct Voice {
    clip: Arc<Vec<f32>>,
    at: usize,
    l: f32,
    r: f32,
    round: bool,
    tag: u32,
    fade: f32,
    fall: f32,
    rise: f32,
    wait: usize,
}

/// up to 16 voices and the fly, a soft ceiling and one volume for all
pub struct Mixer {
    voices: Vec<Voice>,
    pub buzz: Buzz,
    volume: f32,
    to_volume: f32,
    held: [[f32; 2]; 2],
}
impl Mixer {
    pub fn new(style: Style, volume: f32) -> Mixer {
        Mixer {
            voices: Vec::with_capacity(VOICES * 2),
            buzz: Buzz::new(style),
            volume,
            to_volume: volume,
            held: [[0.; 2]; 2],
        }
    }
    pub fn volume(&mut self, v: f32) {
        self.to_volume = v.clamp(0., 1.);
    }
    /// `tag` not zero: can be stopped by it later.
    /// `wait` samples later, beginning `from` samples into the clip
    pub fn play_at(
        &mut self,
        clip: Arc<Vec<f32>>,
        gain: f32,
        pan: f32,
        round: bool,
        tag: u32,
        wait: usize,
        from: usize,
    ) {
        if clip.is_empty() {
            return;
        }
        let live = self.voices.iter().filter(|v| v.fall == 0.).count();
        if live >= VOICES {
            // the one with least left gives way, over 3 ms
            if let Some(v) = self
                .voices
                .iter_mut()
                .filter(|v| v.fall == 0.)
                .min_by_key(|v| {
                    if v.round {
                        usize::MAX
                    } else {
                        v.clip.len() - v.at
                    }
                })
            {
                v.fall = 1. / (0.003 * RATE);
            }
        }
        if self.voices.len() >= VOICES * 2 {
            return;
        }
        let (l, r) = sides(pan);
        let at = if round {
            from % clip.len()
        } else {
            from.min(clip.len())
        };
        self.voices.push(Voice {
            wait,
            clip,
            at,
            l: l * gain,
            r: r * gain,
            round,
            tag,
            fade: 1.,
            fall: 0.,
            rise: 0.,
        });
    }
    pub fn stop(&mut self, tag: u32) {
        for v in &mut self.voices {
            if v.tag == tag {
                v.fall = 1. / (0.15 * RATE);
            }
        }
    }
    pub fn busy(&self) -> bool {
        !self.voices.is_empty() || self.buzz.sounds()
    }
    /// stereo, interleaved; `out` is overwritten
    pub fn mix(&mut self, out: &mut [f32]) {
        out.fill(0.);
        for v in &mut self.voices {
            for f in out.chunks_exact_mut(2) {
                if v.wait > 0 {
                    if v.fall > 0. {
                        v.at = v.clip.len();
                        v.round = false;
                        break;
                    }
                    v.wait -= 1;
                    continue;
                }
                if v.at >= v.clip.len() {
                    if !v.round {
                        break;
                    }
                    v.at = 0;
                }
                /* a loop begins in the middle of its own tail: eased in over a millisecond, or it clicks */
                v.rise = (v.rise + 1. / (0.001 * RATE)).min(1.);
                let s = v.clip[v.at] * v.fade * v.rise;
                v.at += 1;
                f[0] += s * v.l;
                f[1] += s * v.r;
                if v.fall > 0. {
                    v.fade -= v.fall;
                    if v.fade <= 0. {
                        v.fade = 0.;
                        v.at = v.clip.len();
                        v.round = false;
                        break;
                    }
                }
            }
        }
        self.voices.retain(|v| v.round || v.at < v.clip.len());
        self.buzz.add(out);
        let glide = 1. - (-1. / (0.02 * RATE)).exp();
        for f in out.chunks_exact_mut(2) {
            self.volume += (self.to_volume - self.volume) * glide;
            for c in 0..2 {
                /* a gentle high pass against any constant part */
                let y = f[c] - self.held[c][0] + 0.997 * self.held[c][1];
                self.held[c] = [f[c], if y.abs() < 1e-9 { 0. } else { y }];
                f[c] = ceiling(y) * self.volume; // the volume last: at nought every sample is nought
            }
        }
    }
}
/// straight up to 0.6, then bends and never passes 0.97
pub fn ceiling(x: f32) -> f32 {
    let a = x.abs();
    if a <= 0.6 {
        x
    } else {
        x.signum() * (0.6 + 0.37 * ((a - 0.6) / 0.37).tanh())
    }
}
