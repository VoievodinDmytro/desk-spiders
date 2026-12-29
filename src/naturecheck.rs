// Checks of how the natures of the two little ones can be told apart: `--nature stats x`.
use crate::math::*;
use crate::stage::Stage;
use std::collections::BTreeMap;

const DT: f32 = 1. / 60.;
const WHOLE: (i32, i32) = (1920, 1080);
static EDGE: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(i32::MAX);

pub struct Scene {
    pub b: Box<dyn crate::beast::Animal>,
    pub s: Stage,
    pub m: crate::mind::Mind,
    web: Option<crate::web::Web>,
    kind: i32,
}

impl Scene {
    pub fn new(g: &crate::gl::Gl, kind: i32, seed: u64, unit: f32, real: bool) -> Scene {
        let mut b = crate::desk::beast(kind, 5 + seed);
        b.jerky(kind == crate::house::KIND || real);
        let cell = if kind == crate::house::KIND {
            crate::house::CELL
        } else {
            crate::pholcus::CELL
        };
        let mut s = Stage::new(g.clone(), &*b, 2);
        s.size(WHOLE.0, WHOLE.1, cell, unit);
        let mut m = crate::mind::Mind::new(77 + seed);
        m.real = real;
        let web = (kind == crate::house::KIND).then(|| {
            crate::web::Web::funnel(
                9 + seed,
                WHOLE,
                (true, true),
                1040.,
                unit * crate::house::WIDE,
            )
        });
        Scene { b, s, m, web, kind }
    }
    pub fn at(&mut self) -> (f32, f32) {
        self.s.camera();
        self.s.pixel(self.s.world_of(&*self.b))
    }
    pub fn mouth(&self) -> Option<(f32, f32)> {
        crate::web::den(&self.web)
    }
    pub fn frame(&mut self, own: i32, mouse: (f32, f32), click: Option<(f32, f32)>) {
        self.s.camera();
        self.m.den = self.mouth();
        let click = self.m.step(
            self.kind as usize,
            15,
            own,
            &mut *self.b,
            &mut self.s,
            mouse,
            WHOLE,
            click,
            DT,
        );
        self.s.step(&mut *self.b, DT, click);
        // how near the edge of the screen its body comes in the moves of its nature, pixels; below zero it is beyond
        if [
            "Sally", "Threat", "Retreat", "Vanish", "Hid", "Creep", "Peep",
        ]
        .contains(&self.word().as_str())
        {
            self.s.camera();
            for u in self.b.balls() {
                let (p, r) = (self.s.pixel(u.at), u.half.0 * self.s.unit);
                EDGE.fetch_min(
                    (p.0.min(WHOLE.0 as f32 - p.0)
                        .min(p.1)
                        .min(WHOLE.1 as f32 - p.1)
                        - r) as i32,
                    std::sync::atomic::Ordering::Relaxed,
                );
            }
        }
    }
    /// what it is at, in one word
    pub fn word(&self) -> String {
        if self.kind == crate::house::KIND {
            self.m.scene().unwrap_or_default()
        } else {
            self.b.mood().split(' ').next().unwrap_or("").to_string()
        }
    }
}

fn row(seen: &BTreeMap<String, u32>) -> String {
    let all: u32 = seen.values().sum();
    let mut v: Vec<(&String, &u32)> = seen.iter().collect();
    v.sort_by(|a, b| b.1.cmp(a.1));
    v.iter()
        .map(|(w, n)| format!("{w} {:.1}", **n as f32 * 100. / all.max(1) as f32))
        .collect::<Vec<_>>()
        .join(", ")
}

/// an hour at a desk: the mouse glides about, often past the spider, is left alone for ten minutes of every thirty
fn hour(g: &crate::gl::Gl, kind: i32, own: i32, real: bool) {
    let unit = if kind == crate::house::KIND {
        crate::house::UNIT
    } else {
        crate::pholcus::UNIT
    };
    let mut c = Scene::new(g, kind, 3, unit, real);
    let mut d = Dice(31);
    let mut mouse = (1400f32, 500f32);
    let (mut from, mut to, mut glide, mut rest) = (mouse, mouse, 1f32, 2f32);
    let mut seen = BTreeMap::new();
    for i in 0..216000 {
        let t = i as f32 * DT;
        let me = c.at();
        let mut click = None;
        if t % 1800. < 1200. {
            if glide < 1. {
                glide += DT / 0.35;
                let e = glide.min(1.);
                mouse = (from.0 + (to.0 - from.0) * e, from.1 + (to.1 - from.1) * e);
            } else {
                rest -= DT;
                if rest <= 0. {
                    from = mouse;
                    to = if d.one() < 0.3 {
                        (me.0 + d.from(-300., 300.), me.1 + d.from(-220., 220.))
                    } else {
                        (mouse.0 + d.from(-350., 350.), mouse.1 + d.from(-250., 250.))
                    };
                    to = (to.0.clamp(20., 1900.), to.1.clamp(20., 1060.));
                    glide = 0.;
                    rest = d.from(0.3, 12.);
                }
            }
            if d.one() < DT / 200. {
                let p = (me.0 + d.from(-90., 90.), me.1 + d.from(-70., 70.));
                click = Some(p);
                mouse = p;
                from = p;
                to = p;
            }
        }
        c.frame(own, mouse, click);
        *seen.entry(c.word()).or_insert(0) += 1;
    }
    println!(
        "  an hour, nature {own}, {}: {}",
        if real { "real" } else { "cartoon" },
        row(&seen)
    );
}

/// what it answers to: 0 a slow approach, 1 a fast one, 2 a mouse that stands near for ten minutes, 3 a click
fn answers(g: &crate::gl::Gl, kind: i32, own: i32, what: usize) {
    let unit = if kind == crate::house::KIND {
        crate::house::UNIT
    } else {
        crate::pholcus::UNIT
    };
    let (trials, long) = if what == 2 { (5, 7200) } else { (20, 720) };
    let mut seen = BTreeMap::new();
    let (mut starts, mut last) = (BTreeMap::new(), String::new());
    for n in 0..trials {
        let mut c = Scene::new(g, kind, n, unit, true);
        for _ in 0..600 {
            c.frame(own, (-4000., -4000.), None);
        }
        let me = c.at();
        let side = if me.0 < 960. { 1. } else { -1. };
        let down = if me.1 < 540. { 1. } else { -1. };
        let mut near = (me.0 + side * 130., me.1 + down * 60.);
        let mut mouse = (me.0 + side * 600., me.1 + down * 250.);
        for i in 0..long {
            // the hand comes after it now and then, or one flight ends the whole test
            if what == 2 && i % 1800 == 1799 {
                let q = c.at();
                near = (q.0 + if q.0 < 960. { 200. } else { -200. }, q.1);
            }
            let speed = if what == 1 { 2500. } else { 90. };
            let d = (near.0 - mouse.0).hypot(near.1 - mouse.1);
            let k = (speed * DT / d.max(1e-3)).min(1.);
            mouse = (
                mouse.0 + (near.0 - mouse.0) * k,
                mouse.1 + (near.1 - mouse.1) * k,
            );
            // it stands there, but a hand is never quite still
            if what == 2 && i % 600 > 560 {
                mouse.0 += ((i % 40) as f32 - 19.5).signum() * 0.7;
            }
            let click = (what == 3 && i == 30).then(|| c.at());
            c.frame(own, click.unwrap_or(mouse), click);
            let w = c.word();
            if w != last {
                *starts.entry(w.clone()).or_insert(0u32) += 1;
                last = w.clone();
            }
            *seen.entry(w).or_insert(0) += 1;
        }
    }
    let n = [
        "slow approach",
        "fast approach",
        "stands near for 10 minutes",
        "click",
    ][what];
    println!("  {n}, nature {own}: {}", row(&seen));
    if what == 2 {
        println!(
            "    times in 10 minutes: {}",
            starts
                .iter()
                .map(|(w, n)| format!("{w} {:.1}", *n as f32 / 5.))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
}

pub fn run(mode: &str, file: &str) {
    let g = crate::sys::card();
    match mode {
        "stats" => {
            for kind in [crate::house::KIND, crate::pholcus::KIND] {
                if !file.contains('x') && !file.contains(&kind.to_string()) {
                    continue;
                }
                println!(
                    "{}",
                    if kind == crate::house::KIND {
                        "house spider"
                    } else {
                        "cellar spider"
                    }
                );
                for own in [0, 1, 3] {
                    for real in [true, false] {
                        hour(&g, kind, own, real);
                    }
                }
                for what in 0..4 {
                    for own in [0, 1, 3] {
                        answers(&g, kind, own, what);
                    }
                }
                if kind == crate::house::KIND {
                    println!(
                        "  body nearest the edge in the moves of a nature: {} px",
                        EDGE.load(std::sync::atomic::Ordering::Relaxed)
                    );
                }
            }
        }
        _ => film(&g, file),
    }
}

/// the mouse of a move: `t` seconds, `a` the mouth of the funnel or the spider, `p` its span in pixels
fn hand(what: usize, t: f32, a: (f32, f32), p: f32) -> (f32, f32) {
    let from = |dx: f32, dy: f32| (a.0 + dx * p, a.1 + dy * p);
    match what {
        // evil: a hand that rests near
        0 => from(-2.8, -1.4),
        // the coward at home: a hand comes slowly, waits, goes away
        1 | 2 => {
            if t < 4. {
                let k = (t / 2.5).min(1.);
                from(-6. + 3.4 * k, -3. + 1.7 * k)
            } else {
                (-4000., -4000.)
            }
        }
        3 => from(0.3, 1.9),
        // a hand stirs right at it for a moment, then keeps off
        _ => {
            if t < 1.2 {
                from(0.3 * (t * 9.).sin(), 0.45)
            } else {
                from(0.2, 2.6)
            }
        }
    }
}

/// eight pictures of each new move, at two sizes, on a light and on a dark wall: file_<move>_<unit>_<light>.raw
fn film(g: &crate::gl::Gl, file: &str) {
    const MOVES: [(&str, i32, i32, &[&str], u32); 3] = [
        ("sally", 6, 1, &["Sally", "Threat", "Retreat"], 0),
        ("vanish", 6, 3, &["Vanish", "Hid"], 1),
        ("peep", 6, 3, &["Creep", "Peep"], 2),
    ];
    for (name, kind, own, words, what) in MOVES {
        let little = kind == crate::house::KIND;
        for unit in if little { [20f32, 10.] } else { [20., 10.] } {
            for light in [true, false] {
                let (mut shots, mut at_) = (Vec::<usize>::new(), (0f32, 0f32));
                let mut all = vec![];
                let side = (unit * if little { 24. } else { 34. }) as usize;
                for pass in 0..2 {
                    let mut c = Scene::new(g, kind, 3, unit, true);
                    c.s.behind(if light { 0.9 } else { 0. });
                    c.b.jerky(true);
                    c.frame(own, (-4000., -4000.), None);
                    let p = unit * if little { crate::house::WIDE } else { 14.5 };
                    let anchor = if little {
                        let h = c.mouth().unwrap();
                        if let Some(w) = c.s.world(h.0, h.1) {
                            c.b.put(w, 2.4);
                            c.s.jump(&mut *c.b);
                        }
                        h
                    } else {
                        for _ in 0..300 {
                            c.frame(own, (-4000., -4000.), None);
                        }
                        c.at()
                    };
                    let (mut began, mut ended, mut n, mut sum) = (None, 0, 0, (0f32, 0f32));
                    for i in 0..3600 {
                        let mouse = hand(what as usize, i as f32 * DT, anchor, p);
                        c.frame(own, mouse, None);
                        if pass == 0 {
                            let w = c.word();
                            let is = words.contains(&w.as_str()) && (what != 2 || i > 0);
                            if is {
                                if began.is_none() {
                                    began = Some(i);
                                }
                                ended = i;
                                let q = c.at();
                                sum = (sum.0 + q.0, sum.1 + q.1);
                                n += 1;
                            } else if began.is_some() && i > ended + 20 {
                                break;
                            }
                        } else if shots.contains(&i) {
                            let mut pic = wall(light);
                            if let Some(q) = c.web.as_mut() {
                                let mut web = vec![0u8; q.w * q.h * 4];
                                q.draw(&mut web);
                                let (x0, y0) = q.at();
                                let level = crate::desk::WEBS[1] as u32;
                                for y in 0..q.h {
                                    for x in 0..q.w {
                                        let (sx, sy) = (x0 + x as i32, y0 + y as i32);
                                        if sx < 0 || sy < 0 || sx >= WHOLE.0 || sy >= WHOLE.1 {
                                            continue;
                                        }
                                        let (o, z) =
                                            ((y * q.w + x) * 4, (sy * WHOLE.0 + sx) as usize * 4);
                                        for k in 0..3 {
                                            pic[z + k] = (web[o + k] as u32 * level / 255
                                                + pic[z + k] as u32
                                                    * (255 - web[o + 3] as u32 * level / 255)
                                                    / 255)
                                                .min(255)
                                                as u8;
                                        }
                                    }
                                }
                            }
                            put(&*c.b, &mut c.s, &mut pic);
                            // the hand, as a small red mark
                            for dy in 0..9 {
                                for dx in 0..(9 - dy) {
                                    let (x, y) = (mouse.0 as i32 + dx / 2, mouse.1 as i32 + dy);
                                    if x >= 0 && y >= 0 && x < WHOLE.0 && y < WHOLE.1 {
                                        let z = (y * WHOLE.0 + x) as usize * 4;
                                        pic[z..z + 4].copy_from_slice(&[40, 40, 220, 255]);
                                    }
                                }
                            }
                            let x0 = (at_.0 as usize)
                                .saturating_sub(side / 2)
                                .min(WHOLE.0 as usize - side);
                            let y0 = (at_.1 as usize)
                                .saturating_sub(side / 2)
                                .min(WHOLE.1 as usize - side);
                            for y in 0..side {
                                all.extend_from_slice(
                                    &pic[((y0 + y) * WHOLE.0 as usize + x0) * 4..][..side * 4],
                                );
                            }
                        }
                    }
                    if pass == 0 {
                        let Some(b0) = began else {
                            println!("{name} {unit}: never");
                            break;
                        };
                        at_ = (sum.0 / n as f32, sum.1 / n as f32);
                        // the jerks are quick: every few frames, not over the whole of it
                        shots = (0..8)
                            .map(|k| match name {
                                "vanish" => b0 + k * 5,
                                "shake" => b0 + 30 + k * 3,
                                _ => b0 + 4 + (ended - b0).saturating_sub(6) * k / 7,
                            })
                            .collect();
                        println!(
                            "{name} {unit} {}: {:.1} s",
                            if light { "light" } else { "dark" },
                            (ended - b0) as f32 * DT
                        );
                    }
                }
                std::fs::write(format!("{file}_{name}_{unit}_{}.raw", light as u8), all).unwrap();
            }
        }
    }
}

fn wall(light: bool) -> Vec<u8> {
    (0..WHOLE.0 * WHOLE.1)
        .flat_map(|_| {
            if light {
                [238, 240, 245, 255]
            } else {
                [34, 30, 30, 255]
            }
        })
        .collect()
}

fn put(b: &dyn crate::beast::Animal, s: &mut Stage, to: &mut [u8]) {
    s.draw(b, 4, (0, 0), None);
    let (a, t) = s.sheet();
    let (a, t) = (a as usize, t as usize);
    let px = s.pixels();
    let (x0, y0) = (s.cell0.0 * s.cw, s.cell0.1 * s.cw * 2);
    for y in 0..t {
        for x in 0..a {
            let (sx, sy) = (x0 + x as i32, y0 + y as i32);
            if sx < 0 || sy < 0 || sx >= WHOLE.0 || sy >= WHOLE.1 {
                continue;
            }
            let (o, z) = (((t - 1 - y) * a + x) * 4, (sy * WHOLE.0 + sx) as usize * 4);
            for k in 0..3 {
                to[z + k] = (px[o + k] as u32 + to[z + k] as u32 * (255 - px[o + 3] as u32) / 255)
                    .min(255) as u8;
            }
        }
    }
}
