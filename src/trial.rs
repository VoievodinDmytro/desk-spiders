use crate::panel::{self, Does, Pen, Press};
use crate::{
    beast::Animal,
    desk::{beast, cell, stage_for, told, CLOSE, CLOSE_LIGHT, WHO},
    gl::Gl,
    keep::*,
    lang::{LANG, LANGS},
    math::*,
    stage::Stage,
    sys,
};
use std::{sync::atomic::Ordering::Relaxed, time::Instant};
const WHOLE: (i32, i32) = (1920, 1080);
fn scene(g: &Gl, kind: i32, seed: u64) -> (Box<dyn Animal>, Stage) {
    let b = beast(kind, seed);
    let mut s = Stage::new(g.clone(), &*b, 2);
    s.size(WHOLE.0, WHOLE.1, 4, 62.);
    (b, s)
}
fn has(name: &str) -> bool {
    std::env::var(name).is_ok()
}
fn shares(times: &[f32], names: &[&str], whole: f32) -> String {
    let all = times.iter().zip(names).filter(|x| *x.0 > 0.);
    all.map(|(t, n)| format!("{n} {:.0}%", t / whole))
        .collect::<Vec<_>>()
        .join(", ")
}
/// a picture into a file, no window: over the desktop it lies on a half light, half dark wall
pub fn shot(
    file: &str,
    over: bool,
    kind: i32,
    back: Option<i32>,
    secs: f32,
    clicks: &[(f32, f32, f32)],
) {
    if let Some(b) = back {
        BACK.store(b, Relaxed);
    }
    let g = sys::card();
    let (w, h) = WHOLE;
    let mut b = beast(kind, 77);
    let mut s = Stage::new(g, &*b, if over { 2 } else { 1 });
    s.skin = told("SKIN").unwrap_or(0);
    if over {
        s.size(w, h, cell(kind, small()), small());
    } else {
        b.rush(0.);
        s.size(w, h, 5, 0.);
    }
    b.jerky(has("JERKS"));
    b.dance(has("DANCE"));
    b.meme(told("MEME").unwrap_or(0));
    b.sleep(has("SLEEP"));
    let n = (secs * 60.) as i32;
    let torn = told("TORN").unwrap_or(0.);
    for i in 0..=n {
        let c = clicks
            .iter()
            .find(|c| (c.0 * 60.) as i32 == i)
            .map(|c| (c.1 * w as f32, c.2 * h as f32));
        s.step(&mut *b, 1. / 60., c);
        if i > n - 60 && (n - i) % 2 == 0 {
            if over {
                s.behind(told("BEHIND").unwrap_or(0.9));
                s.torn = torn;
            }
            s.draw(&*b, BACK.load(Relaxed), (0, 0), None);
        }
    }
    let (a, t) = s.sheet();
    let mut p = s.pixels();
    if over {
        let one: Option<String> = told("BEHIND");
        for y in 0..t {
            for x in 0..a {
                let q = &mut p[((y * a + x) * 4) as usize..][..4];
                let wall = if one.as_deref().map_or(x < a / 2, |v| v != "0.0") {
                    [245., 240., 238.]
                } else {
                    [78., 52., 34.]
                };
                for i in 0..3 {
                    q[i] = (q[i] as f32 + wall[i] * (1. - q[3] as f32 / 255.)).min(255.) as u8;
                }
            }
        }
    }
    let mut f = vec![b'B', b'M'];
    f.extend((54 + p.len() as u32).to_le_bytes());
    f.extend([0; 4]);
    f.extend(54u32.to_le_bytes());
    f.extend(40u32.to_le_bytes());
    f.extend(a.to_le_bytes());
    f.extend(t.to_le_bytes());
    f.extend([1, 0, 32, 0]);
    f.extend([0; 24]);
    f.extend(p);
    std::fs::write(file, f).unwrap();
    println!("{} speed {:.1}", b.mood(), s.speed);
}

/// frames for a film into the standard output, 30 a second: x, y, width, height, then the picture from the bottom up; nothing is shown on the screen. Events: c2,.3,.6 a click, m5,2 a meme dance, d5 a dance, p5 paws up, q5 enough
pub fn film(kind: i32, secs: f32, skin: usize, seed: u64, events: &[String]) {
    use std::io::Write;
    let g = sys::card();
    let (w, h) = WHOLE;
    let (mut b, mut s) = scene(&g, kind, seed);
    s.skin = skin;
    b.jerky(has("JERKS"));
    s.behind(0.1);
    let mut e: Vec<(i32, u8, Vec<f32>)> = events
        .iter()
        .map(|x| {
            let v: Vec<f32> = x[1..].split(',').map(|y| y.parse().unwrap()).collect();
            ((v[0] * 60.) as i32, x.as_bytes()[0], v)
        })
        .collect();
    e.sort_by_key(|x| x.0);
    let mut out = std::io::stdout().lock();
    for i in 0..(secs * 60.) as i32 {
        let mut c = None;
        for x in e.iter().filter(|x| x.0 == i) {
            match x.1 {
                b'c' => c = Some((x.2[1] * w as f32, x.2[2] * h as f32)),
                b'm' => b.meme(x.2[1] as i32),
                b'd' => b.dance(true),
                b's' => b.shake(true),
                b't' => s.torn = x.2[1],
                b'l' => s.behind(x.2[1]),
                _ => {
                    b.meme(0);
                    b.dance(false);
                    b.shake(false);
                }
            }
        }
        s.step(&mut *b, 1. / 60., c);
        if i % 2 == 1 {
            s.draw(&*b, 4, (0, 0), None);
            let (a, t) = s.sheet();
            for v in [s.cell0.0 * s.cw, s.cell0.1 * s.cw * 2, a, t] {
                out.write_all(&v.to_le_bytes()).unwrap();
            }
            if out.write_all(&s.pixels()).is_err() {
                return;
            }
        }
    }
}

/// from a dark wall to a light one at 30 frames a second: how much of the body shows, and the biggest step between two frames
pub fn fade() {
    let g = sys::card();
    let (mut b, mut s) = scene(&g, 0, 5);
    s.behind(0.1);
    let (mut was, mut most) = (0f32, 0f32);
    let mut line = String::new();
    for i in 0..120 {
        if i == 5 {
            s.behind(0.9);
        }
        s.step(&mut *b, 1. / 30., None);
        most = most.max((s.day - was).abs());
        was = s.day;
        if i % 10 == 0 {
            line += &format!(" {:.2}", s.day);
        }
    }
    println!("body{line}, biggest step {most:.3}");
}
/// every mode with an invented mouse: it moves for 6 seconds, stands for 10; the distance to it and what the animal does
pub fn trial() {
    let g = sys::card();
    for still in [false, true] {
        for &kind in if still { &[0, 1, 3][..] } else { &[0, 1, 2, 3] } {
            for mode in 0..if kind == 3 { 1 } else { 4 } {
                let (mut b, mut s) = scene(&g, kind, 5);
                let mut m = crate::mode::Mode::default();
                let mut line = String::new();
                for i in 0..32 * 16 {
                    let t = i as f32 / 32.;
                    let q = if kind == 0 && still { 2. } else { t.min(6.) };
                    let mouse = (400. + 170. * q, 540. + 220. * (q * 1.3).sin());
                    let c = m.step(
                        if mode == 0 { 4 } else { mode },
                        &mut *b,
                        &mut s,
                        mouse,
                        WHOLE,
                        None,
                        1. / 32.,
                    );
                    s.step(&mut *b, 1. / 32., c);
                    if i % 64 == 63 {
                        let d = s.gap(&*b, mouse).unwrap();
                        line += &format!(" {:.1}{}", d, b.mood().chars().next().unwrap());
                    }
                }
                println!(
                    "{} / {}:{}",
                    WHO[kind as usize],
                    crate::mode::NAMES[mode as usize],
                    line
                );
            }
        }
    }
}

/// the mouse jumps in front of the shy ones every 2 seconds: how long and how far they still go at it
pub fn scare() {
    let g = sys::card();
    for kind in 0..2 {
        let (mut b, mut s) = scene(&g, kind, 5);
        let mut m = crate::mode::Mode::default();
        let mut mouse = (700f32, 500f32);
        let (mut bad, mut nearest, mut most, mut at, mut line) =
            (0, 99f32, 0f32, 0f32, String::new());
        let mut goals = String::new();
        let mut old = V(0., 0., 0.);
        for i in 0..32 * 24 {
            let here = s.world_of(&*b);
            let go = (here - old).flat() * 32.;
            old = here;
            if i > 0 && i % 64 == 0 && go.len() > 0.4 {
                let p = here + go.unit() * 3.;
                let mut near = (99f32, mouse);
                for x in 0..64 {
                    for y in 0..36 {
                        let c = (x as f32 * 30., y as f32 * 30.);
                        if let Some(q) = s.world(c.0, c.1) {
                            let d = (q - p).flat().len();
                            if d < near.0 {
                                near = (d, c);
                            }
                        }
                    }
                }
                mouse = near.1;
                line += &format!(" {:.1}", at);
                at = 0.;
            }
            let c = m.step(2, &mut *b, &mut s, mouse, WHOLE, None, 1. / 32.);
            if let Some(c) = c {
                goals += &format!(" {:.0},{:.0}", c.0 / 19.2, c.1 / 10.8);
            }
            s.step(&mut *b, 1. / 32., c);
            let to = (s.world(mouse.0, mouse.1).unwrap() - here).flat();
            let d = to.len();
            nearest = nearest.min(d);
            let v = go.dot(to.unit());
            if d < 5. && v > 0.25 {
                bad += 1;
                at += v / 32.;
                most = most.max(at);
            }
        }
        println!("{}: towards the mouse {:.1} s of 24, farthest {most:.1}, nearest {nearest:.1}; every time{line}; ran to (% of the screen){goals}", WHO[kind as usize], bad as f32 / 32.);
    }
}

/// a click with every temper: how near to it the animal comes, and what it does 8 seconds later with the mouse still there
pub fn call() {
    let g = sys::card();
    for kind in [0, 1, 3, 4, 5] {
        let mut line = String::new();
        for mode in 0..18 {
            let (mut b, mut s) = scene(&g, kind, 5);
            b.jerky(has("JERKS"));
            let mut m = crate::mode::Mode::default();
            let q = (560f32, 700f32);
            let mut best = 99f32;
            let mut last = 0.;
            for i in 0..32 * 14 {
                let c = m.step(
                    if mode == 0 { 4 } else { mode },
                    &mut *b,
                    &mut s,
                    q,
                    WHOLE,
                    if i == 32 { Some(q) } else { None },
                    1. / 32.,
                );
                s.step(&mut *b, 1. / 32., c);
                last = s.gap(&*b, q).unwrap();
                best = best.min(last);
            }
            line += &format!(" | {mode}: {best:.1} {last:.1} {}", b.mood());
        }
        println!("{}{line}", WHO[kind as usize]);
    }
}

/// two lives of forty minutes with a memory: a gentle person calls it and moves slowly, a rough one swings the mouse at it and pokes; then what a step of the brain costs
pub fn brains() {
    let g = sys::card();
    let who: Vec<(usize, i32)> = if has("OWN") {
        (1..7)
            .map(|o| (0, o))
            .chain([(1, 1), (3, 3), (3, 5)])
            .collect()
    } else {
        (0..6).map(|k| (k, 0)).collect()
    };
    for (kind, own) in who {
        for rough in [false, true] {
            let (mut b, mut s) = scene(&g, kind as i32, 5);
            s.behind(0.1);
            let mut m = crate::mind::Mind::new(99);
            m.real = has("JERKS");
            b.jerky(m.real);
            let mut d = Dice(4242);
            let (mut q, mut to, mut wait) = ((900f32, 500f32), (900f32, 500f32), 0f32);
            let mut again = 0;
            let (mut sum, mut line, mut near, mut n) = ([0f32; 9], String::new(), 0f32, 0f32);
            for i in 0..25 * 2400 {
                let dt = 1. / 25.;
                let away = i / 25 % 600 > 420;
                wait -= dt;
                let mut c = None;
                let me = s.pixel(s.world_of(&*b));
                if again > 0 {
                    again -= 1;
                    if again == 0 {
                        c = Some(q);
                    }
                }
                if !away && wait < 0. {
                    wait = d.from(2., 9.);
                    let x = d.one();
                    if x < 0.12 {
                        to = if rough {
                            me
                        } else {
                            (d.from(300., 1600.), d.from(250., 850.))
                        };
                        if rough {
                            c = Some(me);
                        }
                    } else {
                        to = (d.from(80., 1840.), d.from(80., 1000.));
                        if x < 0.6 {
                            c = Some(q);
                            if !rough && x < 0.2 {
                                again = 6;
                            }
                        }
                    }
                }
                let k = if rough { 0.30 } else { 0.05 };
                q = (q.0 + (to.0 - q.0) * k, q.1 + (to.1 - q.1) * k);
                let c = m.step(kind, 15, own, &mut *b, &mut s, q, WHOLE, c, dt);
                s.step(&mut *b, dt, c);
                sum[m.want] += dt;
                if i > 25 * 1800 && !away {
                    near += s.gap(&*b, q).unwrap_or(0.);
                    n += 1.;
                }
                if i % (25 * 400) == 9999 {
                    line += &format!(" {:.0}%", m.trust * 100.);
                }
            }
            println!("{} {} / {}: trust{line}; used to a fright {:.0}%, frightening places {}, home {:?}, to the mouse at the end {:.1}; {}", WHO[kind], crate::mind::SELVES[own as usize], if rough { "rough" } else { "gentle" }, m.used * 100., m.fear.iter().filter(|x| **x > 0.3).count(), m.home().map(|h| (h % 16, h / 16)), near / n, shares(&sum, &crate::mind::WANTS, 24.));
            let mut x = crate::mind::Mind::new(1);
            x.read(&m.text());
            assert!(
                (x.trust - m.trust).abs() < 0.01 && x.home() == m.home(),
                "memory is not the same after reading"
            );
        }
    }
    let (mut b, mut s) = scene(&g, 0, 5);
    let mut a = crate::mind::Mind::new(3);
    let n = 300000;
    let t = Instant::now();
    for i in 0..n {
        a.step(
            0,
            15,
            0,
            &mut *b,
            &mut s,
            (900. + (i % 700) as f32, 500.),
            WHOLE,
            None,
            0.03,
        );
    }
    let one = t.elapsed().as_nanos() / n;
    println!(
        "a step of the brain {one} ns; memory {} bytes",
        a.text().len()
    );
}

/// all the farewells in words
pub fn sad() {
    for (l, _) in LANGS {
        LANG.store(l, Relaxed);
        println!("-- {l}: {}", crate::mind::status());
        for (she, evil, t, m) in [
            (false, false, 80, 600),
            (true, false, 80, 0),
            (false, false, 30, 0),
            (true, false, 30, 0),
            (false, false, 0, 0),
            (false, false, -60, 0),
            (true, false, -60, 0),
            (false, true, -40, 0),
            (true, true, -40, 0),
        ] {
            crate::mind::TRUST.store(t, Relaxed);
            crate::mind::AGE.store(m, Relaxed);
            println!(
                "[{t}] {}\n",
                crate::mind::farewell(she, evil).replace('\n', " / ")
            );
        }
    }
    LANG.store(0, Relaxed);
}

/// both widows at their webs
pub fn weaving(file: &str) {
    let g = sys::card();
    let kind = std::env::var("KIND")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(1);
    let mut b = beast(kind, 5);
    b.jerky(has("JERKS"));
    let mut s = Stage::new(g.clone(), &*b, 2);
    s.size(1920, 1080, 4, small());
    if let Some(o) = std::env::var("LIFE").ok().and_then(|x| x.parse().ok()) {
        return crate::web::life(&mut *b, &mut s, o);
    }
    if has("TORN") {
        // the little one has its own funnel, spun by itself
        if kind == crate::house::KIND {
            return crate::housecheck::spinning(&g, file);
        }
        return crate::web::torn(&mut *b, &mut s);
    }
    if has("CALM") {
        return crate::housecheck::calm(&g, file);
    }
    if has("AWAY") {
        return crate::web::away(&mut *b, &mut s, file);
    }
    crate::web::weaving(
        &mut *b,
        &mut s,
        file,
        (has("RIGHT"), has("LOW")),
        crate::desk::WEBS[0] as f32 / 255.,
    );
}

/// how soon a spider that has eaten cleans itself, with every nature, and how long it goes on undisturbed; nobody touches the mouse
pub fn meal() {
    let g = sys::card();
    let whole = (1920, 1080);
    for kind in 0..6 {
        let mut line = String::new();
        for nature in 0..7 {
            let mut b = beast(kind, 5);
            b.jerky(true);
            let mut s = Stage::new(g.clone(), &*b, 2);
            s.size(1920, 1080, 4, 62.);
            let mut m = crate::mind::Mind::new(7 + nature as u64);
            m.real = true;
            let q = crate::web::Web::new(5, whole, (false, false), 1080., true);
            let dt = 1. / 30.;
            let (mut from, mut long, mut ends) = (-1f32, 0f32, false);
            for i in 0..30 * 140 {
                let t = i as f32 * dt - 40.;
                if kind == 2 {
                    b.nest(q.area(&s));
                }
                let mut c = m.step(
                    kind as usize,
                    15,
                    nature,
                    &mut *b,
                    &mut s,
                    (1800., 80.),
                    whole,
                    None,
                    dt,
                );
                if t < 0. && kind == 2 && i == 1 {
                    c = Some((230., 190.));
                }
                if (-7. ..0.).contains(&t) {
                    b.stay(true);
                    c = None;
                }
                if t >= 0. && t < dt {
                    b.wash();
                    m.hunger = 0.;
                    m.full = 25.;
                }
                s.step(&mut *b, dt, c);
                if t > 0. && !ends {
                    if b.washes() {
                        if from < 0. {
                            from = t;
                        }
                        long += dt;
                    } else if from >= 0. && t > from + long + 1.5 {
                        ends = true;
                    }
                }
            }
            line += &if from < 0. {
                "  no".to_string()
            } else {
                format!("  {from:.0}/{long:.0}")
            };
        }
        println!(
            "{}: washes after how many seconds/for how long, by temper:{line}",
            WHO[kind as usize]
        );
    }
}

/// the hunts of every kind, real and cartoon, without a window
pub fn hunt(stats: bool) {
    let g = sys::card();
    for (kind, web) in [
        (0, false),
        (1, false),
        (3, false),
        (4, false),
        (5, false),
        (6, false),
        (7, false),
        (1, true),
        (2, true),
    ] {
        for real in [true, false] {
            let mut b = beast(kind, 5);
            b.jerky(real);
            let trap = if web {
                Some((
                    crate::web::Web::new(
                        5,
                        (1920, 1080),
                        (web && kind == 1 && real, kind == 1 && real),
                        1040.,
                        true,
                    )
                    .heart(),
                    2.,
                ))
            } else {
                None
            };
            let mut s = Stage::new(g.clone(), &*b, 2);
            if kind == crate::house::KIND || kind == crate::pholcus::KIND {
                let unit = if kind == crate::house::KIND {
                    crate::house::UNIT
                } else {
                    crate::pholcus::UNIT
                };
                s.size(1920, 1080, cell(kind, unit), unit);
            } else {
                s.size(1920, 1080, 4, small());
            }
            if web {
                b.nest(
                    crate::web::Web::new(
                        5,
                        (1920, 1080),
                        (kind == 1 && real, kind == 1 && real),
                        1040.,
                        true,
                    )
                    .area(&s),
                );
            }
            if stats {
                crate::fly::measure(
                    &mut *b,
                    &mut s,
                    crate::mind::sight(kind as usize),
                    kind == 4,
                    trap,
                    if web { 24 } else { 48 },
                    &format!(
                        "{}{} {}",
                        WHO[kind as usize],
                        if web { ", with a cobweb" } else { "" },
                        if real { "real" } else { "cartoon" }
                    ),
                );
                continue;
            }
            let (won, missed, long) = crate::fly::hunts(
                &mut *b,
                &mut s,
                crate::mind::sight(kind as usize),
                kind == 4,
                trap,
                if web { 6 } else { 12 },
            );
            println!(
                "{}{} {}: caught {won}, missed {missed}, {long:.0} s on average",
                WHO[kind as usize],
                if web { ", with a cobweb" } else { "" },
                if real { "real" } else { "cartoon" }
            );
        }
    }
}

pub fn debut(file: &str) {
    let g = sys::card();
    crate::debut::report(&g, |k, seed| beast(k, seed), file);
}

/// a call and a fright in the middle of a meal, every kind, with the real mind and the order of the main loop
pub fn frights() {
    let g = sys::card();
    let whole = (1920, 1080);
    let dt = 1. / 60.;
    let mut row = 0;
    for (kind, web) in [
        (0, false),
        (1, false),
        (3, false),
        (4, false),
        (5, false),
        (6, false),
        (7, false),
        (1, true),
        (2, true),
    ] {
        for (case, name) in [
            "a call",
            "a fright",
            "a strong fright",
            "a strong fright, again and again",
        ]
        .iter()
        .enumerate()
        {
            let mut b = beast(kind, 5);
            b.jerky(true);
            let mut s = Stage::new(g.clone(), &*b, 2);
            if kind == crate::house::KIND || kind == crate::pholcus::KIND {
                let unit = if kind == crate::house::KIND {
                    crate::house::UNIT
                } else {
                    crate::pholcus::UNIT
                };
                s.size(1920, 1080, cell(kind, unit), unit);
            } else {
                s.size(1920, 1080, 4, 62.);
            }
            let trap = if web {
                let q = crate::web::Web::new(5, whole, (false, false), 1040., true);
                b.nest(q.area(&s));
                Some((q.heart(), 2.))
            } else {
                None
            };
            let mut m = crate::mind::Mind::new(9);
            m.real = true;
            let mut f = crate::fly::Fly::new(7922, whole, true);
            let (
                mut hunts,
                mut caught,
                mut t,
                mut apart,
                mut away,
                mut dropped,
                mut again,
                mut was,
                mut hunger,
            ) = (
                false,
                -1f32,
                0f32,
                0f32,
                0f32,
                0,
                0,
                crate::fly::Does::Air,
                0f32,
            );
            let mut left = if case == 3 { 6 } else { 1 };
            let mut next = 0f32;
            let mut ate = 0f32;
            let (mut sum, mut seen, mut sheet_done) = (0f32, 0u32, false);
            while f.does != crate::fly::Does::Gone && t < 500. {
                t += dt;
                s.camera();
                let body = s.pixel(s.world_of(&*b));
                let mut click = None;
                if caught >= 0.
                    && t > caught + 2.
                    && left > 0
                    && t > next
                    && (case != 3 || f.does == crate::fly::Does::Held)
                {
                    left -= 1;
                    next = t + 20.;
                    let spot = if case == 0 {
                        (if body.0 < 960. { 1500. } else { 400. }, 600.)
                    } else {
                        body
                    };
                    click = Some(spot);
                    hunger = 0.1;
                } else if hunger > 0. {
                    hunger -= dt;
                    if hunger <= 0. && case != 1 {
                        let spot = if case == 0 {
                            (if body.0 < 960. { 1500. } else { 400. }, 600.)
                        } else {
                            body
                        };
                        click = Some(spot);
                    }
                }
                m.busy = hunts;
                let mut go = m.step(
                    kind as usize,
                    15,
                    0,
                    &mut *b,
                    &mut s,
                    (-999., -999.),
                    whole,
                    click,
                    dt,
                );
                hunts = false;
                let near = s.pixel(s.world_of(&*b));
                s.camera();
                f.step(whole, near, s.unit, (-999., -999.), trap, dt);
                if !matches!(crate::mind::WANT.load(Relaxed), 2 | 3 | 8) {
                    let (busy, to) = f.hunt(
                        &mut *b,
                        &s,
                        crate::mind::sight(kind as usize),
                        kind == 4,
                        dt,
                    );
                    if busy {
                        hunts = true;
                        go = to;
                    }
                } else {
                    if f.does == crate::fly::Does::Held {
                        away += dt;
                    }
                    f.carry(&mut *b, &s, m.startled(), s.speed < 0.3, dt);
                }
                // the picture and the fly as they are on the screen together: both of this very moment
                if f.does == crate::fly::Does::Held && !f.silk && caught >= 0. && t > caught + 1.5 {
                    let g = gap(&f, &*b, &s);
                    apart = apart.max(g);
                    sum += g;
                    seen += 1;
                    // a picture of each in flight with the catch, when asked for
                    if case == 1 && !web && crate::mind::WANT.load(Relaxed) == 2 && !sheet_done {
                        if let Ok(file) = std::env::var("FLYSHEET") {
                            s.behind(0.9);
                            s.draw(&*b, 4, (0, 0), None);
                            portrait(&mut s, &f, &file, row);
                            row += 1;
                            sheet_done = true;
                        }
                    }
                }
                s.step(&mut *b, dt, go);
                if f.does == crate::fly::Does::Held {
                    if caught < 0. {
                        caught = t;
                    }
                }
                if f.does == crate::fly::Does::Dead && was == crate::fly::Does::Held {
                    dropped += 1;
                }
                if f.does == crate::fly::Does::Held && was == crate::fly::Does::Dead {
                    again += 1;
                }
                was = f.does;
                ate = f.eaten.max(ate);
            }
            println!("{}{}, {name}: caught at {caught:.0} s, carried {away:.0} s, dropped {dropped}, picked up {again}, the fly from the fangs: at most {apart:.2} of its length, {:.2} on average, eaten {:.0} %, ends at {t:.0} s ({})", WHO[kind as usize], if web { ", cobweb" } else { "" }, sum / seen.max(1) as f32, 100. * ate.min(1.), if f.does != crate::fly::Does::Gone { "NOT OVER" } else if f.eaten >= 1. { "a meal, it will wash" } else { "faded, no washing" });
        }
    }
}

/// one hunt in eight moments with the fly in the picture, two rows each: tarantula, jumper, cartoon tarantula, cartoon harvestman, both widows at a fly stuck in the web
pub fn strikes(file: &str) {
    let g = sys::card();
    let (tw, th) = (520usize, 420usize);
    let cases = [
        (0, true, false),
        (4, true, false),
        (0, false, false),
        (3, false, false),
        (1, true, true),
        (2, true, true),
    ];
    let (w, h) = (tw * 4, th * 2 * cases.len());
    let mut all = vec![0u8; w * h * 3];
    let whole = (1920, 1080);
    let dt = 1. / 60.;
    for (n, (kind, real, web)) in cases.into_iter().enumerate() {
        let mut moments: Vec<usize> = vec![];
        let mut seed = 1u64;
        let mut mid = (0f32, 0f32);
        let mut pass = 0;
        while pass < 2 {
            let mut b = beast(kind, 5);
            b.jerky(real);
            let mut s = Stage::new(g.clone(), &*b, 2);
            s.size(1920, 1080, 4, 62.);
            let mut q = crate::web::Web::new(5, whole, (false, false), 1040., true);
            let trap = if web {
                b.nest(q.area(&s));
                Some((q.heart(), 2.))
            } else {
                None
            };
            let mut net = vec![0u8; q.w * q.h * 4];
            if web {
                q.draw(&mut net);
            }
            let from = q.at();
            let mut f = crate::fly::Fly::new(seed * 7919 + 3, whole, true);
            let (mut begun, mut got, mut tile) = (0, 0, 0);
            for i in 0..6000usize {
                s.camera();
                let near = s.pixel(s.world_of(&*b));
                f.step(whole, near, s.unit, (-999., -999.), trap, dt);
                let (_, go) = f.hunt(
                    &mut *b,
                    &s,
                    crate::mind::sight(kind as usize),
                    kind == 4,
                    dt,
                );
                s.step(&mut *b, dt, go);
                s.behind(if n % 2 == 0 { 0.9 } else { 0.1 });
                if begun == 0 && (f.striking() || f.does == crate::fly::Does::Stuck) {
                    begun = i;
                }
                if got == 0 && f.does == crate::fly::Does::Held {
                    got = i;
                    let p = if web { f.p } else { s.pixel(s.world_of(&*b)) };
                    mid = (p.0, p.1);
                }
                if pass == 0 {
                    if got > 0 {
                        break;
                    }
                    continue;
                }
                if i + 3 >= moments[tile] {
                    s.draw(&*b, 4, (0, 0), None);
                }
                if i == moments[tile] {
                    let (a, t) = s.sheet();
                    let mut px = vec![0u8; (a * t * 4) as usize];
                    px.copy_from_slice(&s.pixels());
                    let mut bug = vec![0u8; crate::fly::SIZE * crate::fly::SIZE * 4];
                    let at = f.draw(s.unit, &mut bug);
                    let (col, row) = (tile % 4, n * 2 + tile / 4);
                    let bg = if n % 2 == 0 { 236. } else { 30. };
                    for y in 0..th {
                        for x in 0..tw {
                            let (sx, sy) = (
                                mid.0 as i32 - tw as i32 / 2 + x as i32,
                                mid.1 as i32 - th as i32 / 2 + y as i32,
                            );
                            let mut c = [bg; 3];
                            if web {
                                let (nx, ny) = (sx - from.0, sy - from.1);
                                if nx >= 0 && ny >= 0 && nx < q.w as i32 && ny < q.h as i32 {
                                    let o = (ny as usize * q.w + nx as usize) * 4;
                                    for k in 0..3 {
                                        c[k] = net[o + k] as f32
                                            + c[k] * (1. - net[o + 3] as f32 / 255.);
                                    }
                                }
                            }
                            let (lx, ly) = (sx - s.cell0.0 * s.cw, sy - s.cell0.1 * s.cw * 2);
                            if lx >= 0 && ly >= 0 && lx < a && ly < t {
                                let o = (((t - 1 - ly) * a + lx) * 4) as usize;
                                for k in 0..3 {
                                    c[k] = px[o + k] as f32 + c[k] * (1. - px[o + 3] as f32 / 255.);
                                }
                            }
                            let (fx, fy) = (sx - at.0, sy - at.1);
                            let m = crate::fly::SIZE as i32;
                            if fx >= 0 && fy >= 0 && fx < m && fy < m {
                                let o = ((fy * m + fx) * 4) as usize;
                                for k in 0..3 {
                                    c[k] =
                                        bug[o + k] as f32 + c[k] * (1. - bug[o + 3] as f32 / 255.);
                                }
                            }
                            if x < 2 || y < 2 {
                                c = [128.; 3];
                            }
                            let z = ((h - 1 - (y + row * th)) * w + x + col * tw) * 3;
                            for k in 0..3 {
                                all[z + k] = c[k].min(255.) as u8;
                            }
                        }
                    }
                    tile += 1;
                    if tile == moments.len() {
                        break;
                    }
                }
            }
            if pass == 0 {
                if got == 0 || f.misses > 0 || !web && (begun < 200 || got <= begun) {
                    seed += 1;
                    assert!(seed < 60);
                } else {
                    moments = if web {
                        let l = got - begun;
                        vec![
                            begun,
                            begun + l / 3,
                            begun + l * 2 / 3,
                            got - 1,
                            got,
                            got + 30,
                            got + 150,
                            got + 330,
                        ]
                    } else {
                        vec![
                            begun - 110,
                            begun - 36,
                            begun - 2,
                            begun + 3,
                            begun + 6,
                            got,
                            got + 18,
                            got + 140,
                        ]
                    };
                    for k in 1..moments.len() {
                        moments[k] = moments[k].max(moments[k - 1] + 1);
                    }
                    println!(
                        "{} {}: fly {seed}, at {:.2} s, caught {} frames later",
                        WHO[kind as usize],
                        if real { "real" } else { "cartoon" },
                        begun as f32 * dt,
                        got - begun
                    );
                    pass = 1;
                }
            } else {
                pass = 2;
            }
        }
    }
    crate::fly::bmp(file, w, h, &all);
}

/// four kinds one under another, eight moments of cleaning each
pub fn washes(file: &str) {
    let g = sys::card();
    let n = 300usize;
    let (w, h) = (n * 8, n * 5);
    let mut all = vec![0u8; w * h * 3];
    for (row, kind) in [0, 1, 3, 2, 4].iter().enumerate() {
        let mut b = beast(*kind, 12);
        b.jerky(true);
        b.stay(true);
        let mut s = Stage::new(g.clone(), &*b, 2);
        s.size(1920, 1080, 4, 62.);
        s.behind(if row % 2 == 0 { 0.9 } else { 0.1 });
        let q = crate::web::Web::new(5, (1920, 1080), (false, false), 1080., true);
        let free = has("HANG");
        for i in 0..if *kind == 2 { 900 } else { 60 } {
            if !free {
                b.nest(q.area(&s));
            }
            let c = if i == 1 && *kind == 2 {
                Some(if free { (960., 500.) } else { (230., 190.) })
            } else {
                None
            };
            s.step(&mut *b, 1. / 60., c);
        }
        b.wash();
        let mut lost = 0f32;
        for i in 0..600 {
            s.step(&mut *b, 1. / 60., None);
            lost = lost.max(
                b.limbs()
                    .iter()
                    .map(|l| (l.a - l.b).len())
                    .fold(0., f32::max),
            );
            let (first, gap) = if *kind == 4 { (50, 9) } else { (40, 75) };
            if i >= first && (i - first) % gap == 0 && (i - first) / gap < 8 {
                let col = (i - first) / gap;
                let bg = if row % 2 == 0 { 240. } else { 26. };
                s.draw(&*b, 4, (0, 0), None);
                let (a, t) = s.sheet();
                let mut px = vec![0u8; (a * t * 4) as usize];
                px.copy_from_slice(&s.pixels());
                let (x0, y0) = (
                    (a - n as i32) / 2,
                    if b.hangs() {
                        s.pixel(s.world_of(&*b)).1 as i32 - 150
                    } else {
                        (t - n as i32) / 2
                    },
                );
                for y in 0..n {
                    for x in 0..n {
                        let (sx, sy) = (x as i32 + x0, y as i32 + y0);
                        let mut c = [bg; 3];
                        if sx >= 0 && sy >= 0 && sx < a && sy < t {
                            let o = (((t - 1 - sy) * a + sx) * 4) as usize;
                            for k in 0..3 {
                                c[k] = px[o + k] as f32 + bg * (1. - px[o + 3] as f32 / 255.);
                            }
                        }
                        let z = ((h - 1 - (y + row * n)) * w + x + col * n) * 3;
                        for k in 0..3 {
                            all[z + k] = c[k].min(255.) as u8;
                        }
                    }
                }
            }
        }
        println!("{}: the longest joint {lost:.2}", WHO[*kind as usize]);
    }
    crate::fly::bmp(file, w, h, &all);
}

/// the habit of one kind: twelve pictures from its beginning to its end, on a light ground and on a dark one; how far a foot goes in a frame; and what a call or a fright in the middle of it does.
/// CARTOON=1 the cartoon one, NEST=1 in a cobweb, ZOOM: pixels of a picture
pub fn habits(kind: i32, file: &str) {
    let g = sys::card();
    let dt = 1. / 60.;
    let real = std::env::var("CARTOON").is_err();
    let nest = has("NEST");
    let n: usize = std::env::var("ZOOM")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(330);
    let (cols, rows) = (6usize, 4usize);
    let (w, h) = (n * cols, n * rows);
    let mut all = vec![128u8; w * h * 3];
    let ready = || {
        let mut b = beast(kind, 5);
        b.jerky(real);
        b.stay(true);
        let mut s = Stage::new(g.clone(), &*b, 2);
        s.size(1920, 1080, 4, 62.);
        let q = crate::web::Web::new(5, (1920, 1080), (false, false), 1080., true);
        for i in 0..if kind == 2 { 900 } else { 90 } {
            b.neat();
            b.stay(true);
            if nest {
                b.nest(q.area(&s));
            }
            let c = if i == 1 && nest && kind == 2 {
                Some((230., 190.))
            } else {
                None
            };
            s.step(&mut *b, dt, c);
            if i == 2 && kind != 2 {
                let p = b.place();
                b.turn_to(V(p.0, p.1 - 3., 0.));
            }
        }
        b.neat();
        (b, s)
    };
    let feet = |b: &dyn Animal| -> Vec<V> { (0..8).map(|q| b.limbs()[q * 5 + 4].b).collect() };
    // how long it lasts, and how far things go in a frame
    let (mut b, mut s) = ready();
    b.habit();
    let (mut long, mut most, mut slid, mut body) = (0usize, 0f32, 0f32, 0f32);
    let mut old = feet(&*b);
    let mut ball = b.balls()[0].at;
    let start = old.clone();
    for i in 0..900 {
        b.stay(true);
        s.step(&mut *b, dt, None);
        let now = feet(&*b);
        for q in 0..8 {
            let d = (now[q] - old[q]).len();
            most = most.max(d);
            if !b.hangs() && now[q].2 < 0.07 && old[q].2 < 0.07 {
                slid = slid.max((now[q] - old[q]).flat().len());
            }
        }
        body = body.max((b.balls()[0].at - ball).len());
        ball = b.balls()[0].at;
        old = now;
        if b.habits() {
            long = i + 1;
        } else if i > long + 40 || i > 120 && long == 0 {
            break;
        }
    }
    let back = (0..8)
        .map(|q| (old[q] - start[q]).len())
        .fold(0f32, f32::max);
    println!("{} {}: habit {:.1} s; a leg tip per frame up to {most:.2}, a standing foot per frame up to {slid:.2}, the body per frame up to {body:.2}, after it the legs no farther than {back:.2} from their places", WHO[kind as usize], if real { "real" } else { "cartoon" }, long as f32 * dt);
    // a call or a fright in the middle
    for (name, fright) in [("a call", false), ("a fright", true)] {
        let mut worst = (0f32, 0f32, 0f32);
        let mut left = 0f32;
        let mut bare = 0f32;
        for k in 0..8 {
            let (mut b, mut s) = ready();
            if k > 0 {
                b.habit();
            }
            for _ in 0..long * k / 8 {
                b.stay(true);
                s.step(&mut *b, dt, None);
            }
            let mut old = feet(&*b);
            let mut most = 0f32;
            let was = b.habits();
            let mut gone = 99.;
            let near = s.pixel(s.world_of(&*b));
            for i in 0..60 {
                let c = if i == 0 {
                    Some(if fright { near } else { (1500., 250.) })
                } else {
                    None
                };
                s.step(&mut *b, dt, c);
                let now = feet(&*b);
                for q in 0..8 {
                    most = most.max((now[q] - old[q]).len());
                }
                old = now;
                if was && !b.habits() && gone > 9. {
                    gone = (i + 1) as f32 * dt;
                }
            }
            if k == 0 {
                bare = most;
            } else if most > worst.0 {
                worst = (most, k as f32 / 8., 0.);
            }
            if was {
                left = left.max(gone);
            }
        }
        println!("    {name} in the middle of a habit: gives up after {left:.2} s, a leg tip per frame up to {:.2} (at {:.0}% of the habit); the same {name} without a habit {bare:.2}", worst.0, worst.1 * 100.);
    }
    // ten quiet minutes: how often it comes by itself
    {
        let (mut b, mut s) = ready();
        let (mut was, mut at) = (false, vec![]);
        for i in 0..36000 {
            b.stay(true);
            s.step(&mut *b, dt, None);
            let on = b.habits();
            if on && !was {
                at.push(i as f32 * dt);
            }
            was = on;
        }
        let gaps: Vec<f32> = at.windows(2).map(|w| w[1] - w[0]).collect();
        println!(
            "    in 10 minutes of rest by itself {} times, between the starts from {:.0} to {:.0} s",
            at.len(),
            gaps.iter().fold(999f32, |a, x| a.min(*x)),
            gaps.iter().fold(0f32, |a, x| a.max(*x))
        );
    }
    if !file.ends_with(".bmp") {
        return;
    }
    for dark in [false, true] {
        let (mut b, mut s) = ready();
        s.behind(if dark { 0.1 } else { 0.9 });
        let at = s.pixel(s.world_of(&*b));
        b.habit();
        let bg = if dark { 26. } else { 240. };
        let mut k = 0;
        let from: f32 = std::env::var("FROM")
            .ok()
            .and_then(|x| x.parse().ok())
            .unwrap_or(0.);
        let till: f32 = std::env::var("TILL")
            .ok()
            .and_then(|x| x.parse().ok())
            .unwrap_or(long as f32 * dt + 0.2);
        for i in 0..900 {
            b.stay(true);
            s.step(&mut *b, dt, None);
            let t = (i + 1) as f32 * dt;
            if k < 12 && t >= from + (till - from) * k as f32 / 11. {
                s.draw(&*b, 4, (0, 0), None);
                let (a, tl) = s.sheet();
                let mut px = vec![0u8; (a * tl * 4) as usize];
                px.copy_from_slice(&s.pixels());
                let (x0, y0) = (
                    at.0 as i32 - n as i32 / 2 - s.cell0.0 * s.cw,
                    at.1 as i32 - n as i32 / 2 - s.cell0.1 * s.cw * 2
                        + if b.hangs() { 30 } else { 0 },
                );
                let (col, row) = (k % cols, k / cols + if dark { 2 } else { 0 });
                for y in 0..n {
                    for x in 0..n {
                        let (sx, sy) = (x as i32 + x0, y as i32 + y0);
                        let mut c = [bg; 3];
                        if sx >= 0 && sy >= 0 && sx < a && sy < tl {
                            let o = (((tl - 1 - sy) * a + sx) * 4) as usize;
                            for j in 0..3 {
                                c[j] = px[o + j] as f32 + bg * (1. - px[o + 3] as f32 / 255.);
                            }
                        }
                        if x < 2 || y < 2 {
                            c = [128.; 3];
                        }
                        let z = ((h - 1 - (y + row * n)) * w + x + col * n) * 3;
                        for j in 0..3 {
                            all[z + j] = c[j].min(255.) as u8;
                        }
                    }
                }
                k += 1;
            }
        }
    }
    crate::fly::bmp(file, w, h, &all);
}

/// every kind washes: the biggest leap of a foot in one frame
pub fn smooths() {
    let g = sys::card();
    for kind in [0, 1, 3, 4, 5] {
        let mut b = beast(kind, 12);
        let mut s = Stage::new(g.clone(), &*b, 2);
        s.size(1920, 1080, 4, 62.);
        let mut old: Vec<V> = vec![];
        let (mut most, mut said) = (0f32, String::new());
        for i in 0..18000 {
            b.rush(1.);
            b.stay(true);
            s.step(&mut *b, 1. / 60., None);
            if i % 2400 == 0 {
                b.wash();
            }
            let tips: Vec<V> = (0..8).map(|q| b.limbs()[q * 5 + 4].b).collect();
            if i > 60 {
                for q in 0..8 {
                    let d = (tips[q] - old[q]).len();
                    if d > most {
                        most = d;
                        said = format!("foot {q} {}", b.state());
                    }
                }
            }
            old = tips;
        }
        println!(
            "{}: a foot goes at most {most:.2} in a frame while it washes; {said}",
            WHO[kind as usize]
        );
    }
}

/// a standing harvestman for five minutes: how often it feels round itself; twelve pictures of one such time. Then the change from a cartoon walk to a run: the biggest leap of a foot in one frame
pub fn idles(file: &str) {
    let g = sys::card();
    let n = 460usize;
    let (w, h) = (n * 4, n * 3);
    let mut all = vec![0u8; w * h * 3];
    let mut b = beast(3, 12);
    b.stay(true);
    let mut s = Stage::new(g.clone(), &*b, 2);
    s.size(1920, 1080, 4, 62.);
    let (mut k, mut busy, mut times, mut was, mut wait, mut leap) = (0usize, 0, 0, true, 0, 0f32);
    let mut old: Vec<V> = vec![];
    for i in 0..18000 {
        b.rush(1.);
        b.stay(true);
        s.step(&mut *b, 1. / 60., None);
        let tips: Vec<V> = (0..8).map(|q| b.limbs()[q * 5 + 4].b).collect();
        if i > 120 {
            for q in 0..8 {
                let d = (tips[q] - old[q]).len();
                leap = leap.max(d);
            }
        }
        old = tips;
        let c = b.calm();
        if !c {
            busy += 1;
            if was && i > 60 {
                times += 1;
            }
        }
        was = c;
        if !c && i > 200 && k < 12 {
            wait += 1;
            if wait % 14 == 1 {
                let bg = if k % 2 == 0 { 240. } else { 26. };
                s.behind(if k % 2 == 0 { 0.9 } else { 0.1 });
                s.draw(&*b, 4, (0, 0), None);
                let (a, t) = s.sheet();
                let mut px = vec![0u8; (a * t * 4) as usize];
                px.copy_from_slice(&s.pixels());
                let (x0, y0) = ((a - n as i32) / 2, (t - n as i32) / 2);
                for y in 0..n {
                    for x in 0..n {
                        let (sx, sy) = (x as i32 + x0, y as i32 + y0);
                        let mut p = [bg; 3];
                        if sx >= 0 && sy >= 0 && sx < a && sy < t {
                            let o = (((t - 1 - sy) * a + sx) * 4) as usize;
                            for j in 0..3 {
                                p[j] = px[o + j] as f32 + bg * (1. - px[o + 3] as f32 / 255.);
                            }
                        }
                        let z = ((h - 1 - (y + k / 4 * n)) * w + x + k % 4 * n) * 3;
                        for j in 0..3 {
                            all[z + j] = p[j].min(255.) as u8;
                        }
                    }
                }
                k += 1;
            }
        }
    }
    println!("a standing harvestman moves {:.0} % of the time, {times} times in 5 min, a foot goes at most {leap:.2} in a frame", busy as f32 / 180.);
    crate::fly::bmp(file, w, h, &all);
    for kind in [0, 1, 3] {
        let mut b = beast(kind, 12);
        b.stay(true);
        let mut s = Stage::new(g.clone(), &*b, 2);
        s.size(1920, 1080, 4, 62.);
        let mut old: Vec<V> = vec![];
        let mut o = s.world_of(&*b);
        let mut most = [0f32; 3];
        for i in 0..3000 {
            b.rush(2.2);
            let c = if i % 300 == 0 {
                Some(if i % 600 == 0 {
                    (300., 800.)
                } else {
                    (1650., 300.)
                })
            } else {
                None
            };
            s.step(&mut *b, 1. / 60., c);
            let p = s.world_of(&*b);
            let v = (p - o).flat().len() * 60.;
            o = p;
            let tips: Vec<V> = (0..8).map(|q| b.limbs()[q * 5 + 4].b).collect();
            if i > 60 {
                let d = (0..8)
                    .map(|q| (tips[q] - old[q]).len())
                    .fold(0f32, f32::max);
                let z = if v < 3.2 {
                    0
                } else if v < 4.1 {
                    1
                } else {
                    2
                };
                most[z] = most[z].max(d);
            }
            old = tips;
        }
        println!(
            "{}: a foot in one frame at most {:.2} walking, {:.2} at the change, {:.2} running",
            WHO[kind as usize], most[0], most[1], most[2]
        );
    }
}

/// one animal on its way over the screen: twelve pictures, a tenth of a second between them; how high its feeling feet hang when they touch, and the rise of the body
pub fn walks(kind: i32, file: &str) {
    let g = sys::card();
    let n = 460usize;
    let (w, h) = (n * 4, n * 3);
    let mut all = vec![0u8; w * h * 3];
    let mut b = beast(kind, 12);
    let real = has("JERKS");
    b.jerky(real);
    b.stay(true);
    let mut s = Stage::new(g, &*b, 2);
    s.size(1920, 1080, 4, 62.);
    let (mut low, mut taps, mut on) = (9f32, 0, [true; 2]);
    let (mut lo, mut hi) = (9f32, -9f32);
    let mut k = 0;
    let fast = std::env::var("RUSH")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(1.);
    let (mut far, mut top, mut old) = (0f32, 0f32, s.world_of(&*b));
    let quick = fast > 1.5;
    for i in 0..600 {
        b.rush(fast);
        let p = s.world_of(&*b);
        top = top.max((p - old).flat().len() * 60.);
        old = p;
        let c = match i {
            0 => Some((420., 420.)),
            240 => Some((1500., 760.)),
            _ => None,
        };
        s.step(&mut *b, 1. / 60., c);
        if i > 250 && k < 12 {
            far = far.max(
                (0..8)
                    .filter(|q| !(kind == 3 && q / 2 == 1))
                    .map(|q| (b.limbs()[q * 5 + 4].b - p).flat().len())
                    .fold(0., f32::max),
            );
            for q in 0..2 {
                let z = b.limbs()[(2 + q) * 5 + 4].b.2;
                low = low.min(z);
                let t = z < 0.12;
                if t && !on[q] {
                    taps += 1;
                }
                on[q] = t;
            }
            let z = b.balls()[0].at.2;
            lo = lo.min(z);
            hi = hi.max(z);
        }
        if i > if quick { 318 } else { 285 } && i % if quick { 4 } else { 6 } == 0 && k < 12 {
            let bg = if k % 2 == 0 { 240. } else { 26. };
            s.behind(if k % 2 == 0 { 0.9 } else { 0.1 });
            s.draw(&*b, 4, (0, 0), None);
            let (a, t) = s.sheet();
            let mut px = vec![0u8; (a * t * 4) as usize];
            px.copy_from_slice(&s.pixels());
            let (x0, y0) = ((a - n as i32) / 2, (t - n as i32) / 2);
            for y in 0..n {
                for x in 0..n {
                    let (sx, sy) = (x as i32 + x0, y as i32 + y0);
                    let mut p = [bg; 3];
                    if sx >= 0 && sy >= 0 && sx < a && sy < t {
                        let o = (((t - 1 - sy) * a + sx) * 4) as usize;
                        for j in 0..3 {
                            p[j] = px[o + j] as f32 + bg * (1. - px[o + 3] as f32 / 255.);
                        }
                    }
                    let z = ((h - 1 - (y + k / 4 * n)) * w + x + k % 4 * n) * 3;
                    for j in 0..3 {
                        all[z + j] = p[j].min(255.) as u8;
                    }
                }
            }
            k += 1;
        }
    }
    println!("{} {}: lowest feeling foot {low:.2}, touches {taps}, the body rises {:.2}, farthest foot {far:.2}, speed {top:.1}", WHO[kind as usize], if real { "real" } else { "cartoon" }, hi - lo);
    crate::fly::bmp(file, w, h, &all);
}

/// a mouse goes in jerks round a jumper: how quickly it turns to it and how long it stands still between; and a big picture of its face
pub fn looks(file: &str) {
    let g = sys::card();
    let mut b = beast(4, 12);
    b.jerky(true);
    b.stay(true);
    let mut s = Stage::new(g, &*b, 2);
    s.size(1920, 1080, 4, 62.);
    s.behind(0.9);
    let n = 170usize;
    let (w, h) = (n * 4 * 3, n * 3 * 2);
    let _ = h;
    let mut all = vec![0u8; w * n * 3 * 3];
    let h = n * 3;
    let (mut most, mut still, mut turns, mut was, mut moving) = (0f32, 0, 0, 0f32, false);
    let mut errs = vec![];
    for i in 0..1500 {
        let t = i as f32 / 60.;
        let k = (t / 2.).floor();
        let a = -1.57 + 1.25 * (k * 2.4).sin();
        let me = s.pixel(s.world_of(&*b));
        let m = (me.0 + 300. * a.cos(), me.1 - 260. * a.sin());
        if i > 60 {
            b.look(s.world(m.0, m.1));
        }
        s.step(&mut *b, 1. / 60., None);
        let f = b.face();
        let v = (f - was).abs() * 60.;
        was = f;
        if i > 5 {
            most = most.max(v);
            if v < 0.02 {
                still += 1;
            }
            let go = v > 0.6;
            if go && !moving {
                turns += 1;
            }
            moving = go;
        }
        if i % 120 == 100 {
            let q = s.world(m.0, m.1).unwrap() - s.world_of(&*b);
            errs.push(around(q.1.atan2(q.0) - f).abs());
        }
        if i >= 70 && (i - 70) % 57 == 0 {
            let c = (i - 70) / 57;
            if c < 12 {
                s.draw(&*b, 4, (0, 0), None);
                let (a, t) = s.sheet();
                let mut px = vec![0u8; (a * t * 4) as usize];
                px.copy_from_slice(&s.pixels());
                let (x0, y0) = ((a - n as i32) / 2, (t - n as i32) / 2);
                for y in 0..n {
                    for x in 0..n {
                        let (sx, sy) = (x as i32 + x0, y as i32 + y0);
                        let mut p = [240f32; 3];
                        if sx >= 0 && sy >= 0 && sx < a && sy < t {
                            let o = (((t - 1 - sy) * a + sx) * 4) as usize;
                            for k in 0..3 {
                                p[k] = px[o + k] as f32 + 240. * (1. - px[o + 3] as f32 / 255.);
                            }
                        }
                        let z = ((h - 1 - (y + c / 4 * n)) * w + x + c % 4 * n) * 3;
                        for k in 0..3 {
                            all[z + k] = p[k].min(255.) as u8;
                        }
                    }
                }
            }
        }
    }
    println!("fastest turn {:.0} degrees a second, {turns} turns in 25 s, still {:.0} % of the time, off by {:.0} degrees on the average", most.to_degrees(), still as f32 / 15., (errs.iter().sum::<f32>() / errs.len() as f32).to_degrees());
    crate::fly::bmp(file, w, h, &all);
}

/// the hanging widow is called, sent to the edges and frightened at random moments, also half way: the largest step of the body and of a claw in one frame
pub fn rimjumps() {
    let g = sys::card();
    let whole = (1920, 1080);
    let dt = 1. / 60.;
    let (mut body, mut tip, mut scared) = ((0f32, String::new()), [0f32; 8], [0f32; 8]);
    let (mut big, mut frames) = (0, 0);
    for seed in 0..40u64 {
        let mut b = beast(2, seed + 1);
        let mut s = Stage::new(g.clone(), &*b, 2);
        s.size(1920, 1080, 4, 62.);
        let q = crate::web::Web::new(5, whole, (false, false), 1040., true);
        let mut d = Dice(seed * 7919 + 1);
        s.step(&mut *b, dt, None);
        b.nest(q.area(&s));
        let (mut next, mut fear) = (0f32, 0f32);
        let mut old: Option<(V, Vec<V>)> = None;
        let mut what = "start";
        for i in 0..60 * 120 {
            let t = i as f32 * dt;
            let mut click = None;
            b.nest(q.area(&s));
            fear -= dt;
            if t >= next {
                let top = if d.one() < 0.5 { 1.2 } else { 7. };
                next = t + d.from(0.05, top);
                let r = d.one();
                let any = (d.from(60., 1860.), d.from(60., 1000.));
                if r < 0.25 {
                    click = Some(any);
                    what = "called";
                } else if r < 0.40 {
                    click = Some(q.heart());
                    what = "into the web";
                } else if r < 0.75 {
                    let edge = match (d.one() * 4.) as i32 {
                        0 => (any.0, 0.),
                        1 => (1920., any.1),
                        2 => (any.0, 1040.),
                        _ => (0., any.1),
                    };
                    let at = if d.one() < 0.6 { edge } else { any };
                    let (p, f) = (s.world(at.0, at.1).unwrap(), s.world(0., 1040.).unwrap());
                    b.rim(p, f.1);
                    what = "along the edge";
                } else if r < 0.87 {
                    click = Some(s.pixel(s.world_of(&*b)));
                    fear = 0.8;
                    what = "frightened";
                }
            }
            s.step(&mut *b, dt, click);
            let now = (
                b.place(),
                (0..8).map(|k| b.limbs()[k * 5 + 4].b).collect::<Vec<_>>(),
            );
            if let Some((p, tips)) = &old {
                frames += 1;
                let j = (now.0 - *p).len();
                if j > 0.2 {
                    big += 1;
                    if has("JUMPS") && big < 30 {
                        println!("  seed {seed} t {t:.2} {what}: {j:.2} {}", b.mood());
                    }
                }
                if j > body.0 {
                    body = (j, format!("seed {seed} t {t:.2}, {what}, {}", b.mood()));
                }
                for k in 0..8 {
                    let j = (now.1[k] - tips[k]).len();
                    let to = if fear > 0. {
                        &mut scared[k]
                    } else {
                        &mut tip[k]
                    };
                    *to = to.max(j);
                }
            }
            old = Some(now);
        }
    }
    println!("{frames} frames: the body per frame up to {:.2} ({}), frames with a jump above 0.2: {big}\n  leg tips per frame: {tip:.2?}\n  in the first 0.8 s of a fright: {scared:.2?}", body.0, body.1);
}

/// after the run to a called place: how far the body still travels and how soon it stands, whether standing feet slide; with a file: twelve frames of the stop, camera fixed
pub fn stops(file: &str) {
    let g = sys::card();
    let dt = 1. / 60.;
    let kinds: Vec<i32> = std::env::var("KIND")
        .ok()
        .and_then(|x| x.parse().ok())
        .map_or(vec![0, 1, 3, 4, 5], |k| vec![k]);
    for kind in kinds {
        for real in [true, false] {
            if file.len() > 1 && !real {
                continue;
            }
            let mut b = beast(kind, 5);
            b.jerky(real);
            b.stay(true);
            let mut s = Stage::new(g.clone(), &*b, 2);
            s.size(1920, 1080, 4, 62.);
            s.step(&mut *b, dt, None);
            let file = if file == "x" { "" } else { file };
            let (mut far, mut over, mut body, mut long, mut slid, mut jump, mut got) =
                (0f32, 0f32, 0f32, 0f32, 0f32, 0f32, 0);
            let mut fast = 0f32;
            let lap: usize = std::env::var("LAP")
                .ok()
                .and_then(|x| x.parse().ok())
                .unwrap_or(1);
            for (nth, q) in [
                (300f32, 800f32),
                (1650., 300.),
                (300., 600.),
                (1500., 800.),
                (900., 250.),
                (400., 400.),
            ]
            .into_iter()
            .enumerate()
            {
                let goal = s.world(q.0, q.1).unwrap();
                let mut old = s.world_of(&*b);
                let mut tips: Vec<V> = vec![];
                let mut here: Option<(V, V, usize)> = None;
                let mut path = vec![];
                let mut shots: Vec<Vec<u8>> = vec![];
                for i in 0..60 * 30 {
                    b.rush(1.);
                    s.step(&mut *b, dt, if i == 0 { Some(q) } else { None });
                    let p = s.world_of(&*b);
                    let v = (p - old).flat().len() / dt;
                    let way = (p - old).flat();
                    old = p;
                    let now: Vec<V> = (0..8).map(|k| b.limbs()[k * 5 + 4].b).collect();
                    if here.is_none() && i > 5 && b.mood() == "Feel" {
                        here = Some((p - way, way.unit(), i));
                        fast = fast.max(v);
                    }
                    if let Some((_, _, at)) = here {
                        let t = i - at;
                        if v > 0.3 {
                            long = long.max((t + 1) as f32 * dt);
                        }
                        path.push(b.balls()[0].at);
                        if t < 36 && tips.len() == 8 {
                            for k in (0..8).filter(|k| kind != 3 || k / 2 != 1) {
                                let d = (now[k] - tips[k]).flat().len();
                                if now[k].2 < 0.07 && tips[k].2 < 0.07 {
                                    slid = slid.max(d);
                                }
                                jump = jump.max((now[k] - tips[k]).len());
                            }
                        }
                        if t >= 70 {
                            break;
                        }
                    }
                    tips = now;
                    if !file.is_empty() && nth == lap {
                        let shoot = match here {
                            None => (b.mood() == "Walk") && (goal - p).flat().len() < 6.,
                            Some((_, _, at)) => i - at < 8,
                        };
                        if shoot {
                            s.behind(0.9);
                            s.draw(&*b, 4, (0, 0), None);
                            let (a, t) = s.sheet();
                            let mut px = vec![0u8; (a * t * 4) as usize];
                            px.copy_from_slice(&s.pixels());
                            let end = s.pixel(goal);
                            let n = 460i32;
                            let mut pic = vec![240u8; (n * n * 3) as usize];
                            for y in 0..n {
                                for x in 0..n {
                                    let (sx, sy) = (
                                        end.0 as i32 - n / 2 + x - s.cell0.0 * s.cw,
                                        end.1 as i32 - n / 2 + y - s.cell0.1 * s.cw * 2,
                                    );
                                    if sx >= 0 && sy >= 0 && sx < a && sy < t {
                                        let o = (((t - 1 - sy) * a + sx) * 4) as usize;
                                        for j in 0..3 {
                                            pic[(((n - 1 - y) * n + x) * 3) as usize + j] =
                                                (px[o + j] as f32
                                                    + 240. * (1. - px[o + 3] as f32 / 255.))
                                                    .min(255.)
                                                    as u8;
                                        }
                                    }
                                }
                            }
                            shots.push(pic);
                            if here.is_none() && shots.len() > 4 {
                                shots.remove(0);
                            }
                        }
                    }
                }
                if let Some((from, dir, _)) = here {
                    got += 1;
                    let end = s.world_of(&*b);
                    far = far.max((end - from).flat().len());
                    over = over.max((end - goal).flat().dot(dir));
                    let rest = *path.last().unwrap();
                    body = body.max(
                        path.iter()
                            .map(|c| (*c - rest).flat().dot(dir))
                            .fold(0., f32::max),
                    );
                }
                if !file.is_empty() && nth == lap {
                    let n = 460usize;
                    let (w, h) = (n * 4, n * 3);
                    let mut all = vec![128u8; w * h * 3];
                    for (k, pic) in shots.iter().take(12).enumerate() {
                        for y in 0..n - 2 {
                            let from = y * n * 3;
                            let to = ((h - (k / 4 + 1) * n + y) * w + k % 4 * n) * 3;
                            all[to..to + (n - 2) * 3]
                                .copy_from_slice(&pic[from..from + (n - 2) * 3]);
                        }
                    }
                    crate::fly::bmp(file, w, h, &all);
                    break;
                }
            }
            println!("{} {} ({got} times): after the goal the body goes up to {far:.2}, past the goal {over:.2}, recoil {body:.2}, stands after {long:.2} s, a standing foot shifts per frame up to {slid:.2}, a leg tip per frame up to {jump:.2}, speed on arrival {fast:.1}", WHO[kind as usize], if real { "real" } else { "cartoon" });
        }
    }
}

/// across the screen and back on a call, cartoon and real: the time, the greatest speed, how long it stood, steps a second, how far a standing foot slides
pub fn pace() {
    let g = sys::card();
    for kind in [0, 1, 3, 4, 5] {
        for real in [false, true] {
            let mut b = beast(kind, 5);
            b.jerky(real);
            let mut s = Stage::new(g.clone(), &*b, 2);
            s.size(1920, 1080, 4, 62.);
            let dt = 1. / 60.;
            let (mut top, mut stood, mut slid, mut n, mut ups, mut got) =
                (0f32, 0, 0f32, 0, 0, vec![]);
            let mut was: Vec<V> = vec![];
            let mut air = vec![false; 8];
            let mut flew = false; /* in the air in the frame before */
            let mut old = s.world_of(&*b);
            let mut line = String::new();
            for (lap, q) in [(300f32, 800f32), (1650., 300.), (300., 600.)]
                .into_iter()
                .enumerate()
            {
                let to = s.world(q.0, q.1);
                let mut t = 0.;
                for i in 0..60 * 40 {
                    b.rush(1.);
                    s.step(&mut *b, dt, if i == 0 { Some(q) } else { None });
                    t += dt;
                    let p = s.world_of(&*b);
                    let v = (p - old).flat().len() / dt;
                    old = p;
                    if lap > 0 {
                        n += 1;
                        top = top.max(v);
                        if v < 0.05 {
                            stood += 1;
                        }
                        if i % 6 == 0 && lap == 1 && line.len() < 230 {
                            line += &format!(" {v:.0}");
                        }
                        let tips: Vec<V> = (0..8).map(|k| b.limbs()[k * 5 + 4].b).collect();
                        if was.len() == 8 {
                            for k in (0..8).filter(|k| kind != 3 || k / 2 != 1) {
                                let up = tips[k].2 > 0.13;
                                if up && !air[k] {
                                    ups += 1;
                                }
                                air[k] = up;
                                if !up && !flew /* the last frame of a low leap ends under the height that counts as standing, and every foot travels with the body in it */ && was[k].2 < 0.10 && tips[k].2 < 0.10
                                {
                                    slid =
                                        slid.max((tips[k] - was[k]).flat().len() / dt / v.max(1.));
                                }
                            }
                        }
                        was = tips;
                        flew = b.lift() > 0.;
                    }
                    if to.map_or(false, |c| (c - p).flat().len() < 0.6) {
                        got.push(t);
                        break;
                    }
                }
            }
            println!("{} {}: there and back {got:.1?} s, at most {top:.1} bodies a second, stood {:.0}%, steps of every leg a second {:.1}, a foot slides {slid:.2}\n  {line}", WHO[kind as usize], if real { "real" } else { "cartoon" }, stood as f32 / n as f32 * 100., ups as f32 / 8. / (n as f32 * dt));
        }
    }
}

/// frightened in the middle of its habit: how far a tip of a leg goes in a frame in the first third of a second, against the same fright without a habit
fn scared_habit(g: &crate::gl::Gl) {
    let dt = 1. / 60.;
    for kind in std::env::var("RKIND")
        .ok()
        .and_then(|x| x.parse().ok())
        .map_or(vec![0, 1, 3, 4, 5], |k| vec![k])
    {
        for real in [true, false] {
            let (mut most, mut late, mut first) = ([0f32; 2], [0f32; 2], [0f32; 2]);
            let mut pose = [0f32; 2];
            let steps = |b: &dyn Animal| -> Vec<f32> {
                let t = b.state();
                t.split("steps [")
                    .nth(1)
                    .unwrap()
                    .split(']')
                    .next()
                    .unwrap()
                    .split(", ")
                    .map(|x| x.parse().unwrap())
                    .collect()
            };
            for k in 0..24 {
                for (n, habit) in [false, true].into_iter().enumerate() {
                    let mut b = beast(kind, 5);
                    b.jerky(real);
                    let mut s = Stage::new(g.clone(), &*b, 2);
                    s.size(1920, 1080, 4, 62.);
                    for _ in 0..60 {
                        b.neat();
                        b.stay(true);
                        s.step(&mut *b, dt, None);
                    }
                    if habit {
                        b.habit();
                    }
                    for _ in 0..20 + k * 14 {
                        b.rush(1.);
                        b.stay(true);
                        s.step(&mut *b, dt, None);
                    }
                    if habit && !b.habits() {
                        continue;
                    }
                    let p = s.world_of(&*b);
                    let a = b.face();
                    b.fear(Some(p + V(a.cos(), a.sin(), 0.) * 2.));
                    b.stay(false);
                    let away = s.pixel(p - V(a.cos(), a.sin(), 0.) * 6.);
                    let mut old: Vec<V> = (0..8).map(|q| b.limbs()[q * 5 + 4].b).collect();
                    let mut off = -1;
                    let mut up = steps(&*b);
                    for i in 0..20 {
                        b.rush(3.);
                        s.step(&mut *b, dt, if i == 0 { Some(away) } else { None });
                        let now: Vec<V> = (0..8).map(|q| b.limbs()[q * 5 + 4].b).collect();
                        let m = (0..8).map(|q| (now[q] - old[q]).len()).fold(0., f32::max);
                        let next = steps(&*b);
                        for q in 0..8 {
                            if up[q] >= 1. && next[q] >= 1. {
                                pose[n] = pose[n].max((now[q] - old[q]).len());
                            }
                        }
                        up = next;
                        most[n] = most[n].max(m);
                        if i < 6 {
                            first[n] = first[n].max(m);
                        }
                        old = now;
                        if off < 0 && (s.world_of(&*b) - p).flat().len() > 0.2 {
                            off = i;
                        }
                    }
                    late[n] = late[n].max(if off < 0 { 20. } else { off as f32 } * dt);
                }
            }
            println!("{} {}: a fright, a leg tip per frame: without a habit {:.2}, in the middle of one {:.2}; set off after {:.2} and {:.2} s; in the first 0.1 s {:.2} and {:.2}; a standing one (not stepping) {:.2} and {:.2}", WHO[kind as usize], if real { "real" } else { "cartoon" }, most[0], most[1], late[0], late[1], first[0], first[1], pose[0], pose[1]);
        }
    }
}

/// running: calls across the screen at an easy and at a frightened pace, then dashes. In frames of a run (fast, not in a leap): how few feet are on the floor,
/// how often none, how far a standing and a carried foot go in a frame. With a .bmp: twelve frames in a row of a running one (RKIND, RCART=1, RSKIP, ZOOM)
pub fn runs(file: &str) {
    let g = sys::card();
    let dt = 1. / 60.;
    let env = |n: &str, d: f32| {
        std::env::var(n)
            .ok()
            .and_then(|x| x.parse().ok())
            .unwrap_or(d)
    };
    let tips = |b: &dyn Animal| -> Vec<V> { (0..8).map(|q| b.limbs()[q * 5 + 4].b).collect() };
    if file.ends_with(".bmp") {
        let (kind, real) = (env("RKIND", 0.) as i32, env("RCART", 0.) == 0.);
        let (n, cols, mut skip) = (env("ZOOM", 420.) as usize, 4usize, env("RSKIP", 14.) as i32);
        let (w, h) = (n * cols, n * 3);
        let mut all = vec![128u8; w * h * 3];
        let mut b = beast(kind, 5);
        b.jerky(real);
        let mut s = Stage::new(g.clone(), &*b, 2);
        s.size(1920, 1080, 4, 62.);
        let mut old = s.world_of(&*b);
        let mut k = 0;
        for i in 0..2000 {
            b.rush(3.6);
            s.step(
                &mut *b,
                dt,
                if i % 240 == 0 {
                    Some(if i / 240 % 2 == 0 {
                        (1650., 300.)
                    } else {
                        (250., 800.)
                    })
                } else {
                    None
                },
            );
            let p = s.world_of(&*b);
            let v = (p - old).flat().len() / dt;
            old = p;
            if skip > 0 {
                if v > 4. {
                    skip -= 1;
                }
                continue;
            }
            let at = s.pixel(p);
            s.behind(0.9);
            s.draw(&*b, 4, (0, 0), None);
            let (a, tl) = s.sheet();
            let mut px = vec![0u8; (a * tl * 4) as usize];
            px.copy_from_slice(&s.pixels());
            let (x0, y0) = (
                at.0 as i32 - n as i32 / 2 - s.cell0.0 * s.cw,
                at.1 as i32 - n as i32 / 2 - s.cell0.1 * s.cw * 2,
            );
            let (col, row) = (k % cols, k / cols);
            for y in 0..n {
                for x in 0..n {
                    let (sx, sy) = (x as i32 + x0, y as i32 + y0);
                    let mut c = [240.; 3];
                    if sx >= 0 && sy >= 0 && sx < a && sy < tl {
                        let o = (((tl - 1 - sy) * a + sx) * 4) as usize;
                        for j in 0..3 {
                            c[j] = px[o + j] as f32 + 240. * (1. - px[o + 3] as f32 / 255.);
                        }
                    }
                    if x < 2 || y < 2 {
                        c = [128.; 3];
                    }
                    let z = ((h - 1 - (y + row * n)) * w + x + col * n) * 3;
                    for j in 0..3 {
                        all[z + j] = c[j].min(255.) as u8;
                    }
                }
            }
            let now = tips(&*b);
            println!(
                "frame {k}: speed {v:.1}, on the floor {}",
                now.iter()
                    .map(|t| if t.2 < 0.07 { '#' } else { '.' })
                    .collect::<String>()
            );
            k += 1;
            if k == 12 {
                break;
            }
        }
        crate::fly::bmp(file, w, h, &all);
        return;
    }
    if file == "habit" {
        scared_habit(&g);
        return;
    }
    for kind in std::env::var("RKIND")
        .ok()
        .and_then(|x| x.parse().ok())
        .map_or(vec![0, 1, 3, 4, 5], |k| vec![k])
    {
        for real in [true, false]
            .into_iter()
            .filter(|r| std::env::var("RREAL").map_or(true, |x| (x == "1") == *r))
        {
            for unit in [62., 16.] {
                let mut said = String::new();
                for (name, hurry, lunge) in [
                    ("running", 1.0f32, false),
                    ("a fright", 3.6, false),
                    ("a dash", 1.0, true),
                ] {
                    let (mut floor, mut none, mut few, mut n, mut slid, mut air, mut top) =
                        (9, 0, 0, 0, 0f32, 0f32, 0f32);
                    for seed in 0..if lunge { 16u64 } else { 3 } {
                        let mut b = beast(kind, 5 + seed);
                        b.jerky(real);
                        let mut s = Stage::new(g.clone(), &*b, 2);
                        s.size(1920, 1080, 4, unit);
                        for _ in 0..60 {
                            b.stay(lunge);
                            s.step(&mut *b, dt, None);
                        }
                        let mut old = tips(&*b);
                        let mut was = s.world_of(&*b);
                        let mut lift = 0.;
                        if lunge {
                            let a = b.face();
                            let to = was + V(a.cos(), a.sin(), 0.) * (2.5 + 0.2 * seed as f32);
                            b.lunge(to);
                        }
                        for i in 0..if lunge { 40 } else { 960 } {
                            b.rush(hurry);
                            b.stay(lunge);
                            let click = if !lunge && i % 240 == 0 {
                                Some(
                                    [
                                        (1650., 300.),
                                        (250., 800.),
                                        (1500., 850.),
                                        (300., 300.),
                                        (900., 500.),
                                    ][i / 240 % 5],
                                )
                            } else {
                                None
                            };
                            s.step(&mut *b, dt, click);
                            let p = s.world_of(&*b);
                            let v = (p - was).flat().len() / dt;
                            was = p;
                            let now = tips(&*b);
                            let high = b.lift().max(lift);
                            lift = b.lift();
                            if v > if lunge { 3. } else { 2. } && high == 0. && b.mood() != "Threat"
                            {
                                let mut down = 0;
                                for q in 0..8 {
                                    if kind == 3 && q / 2 == 1 {
                                        continue;
                                    }
                                    if now[q].2 < 0.07 {
                                        down += 1;
                                    }
                                    if now[q].2 < 0.07 && old[q].2 < 0.07 {
                                        slid = slid.max((now[q] - old[q]).flat().len());
                                    } else {
                                        air = air.max((now[q] - old[q]).len());
                                    }
                                }
                                n += 1;
                                top = top.max(v);
                                floor = floor.min(down);
                                if down == 0 {
                                    none += 1;
                                }
                                if down < 3 {
                                    few += 1;
                                }
                            }
                            old = now;
                        }
                    }
                    if n > 0 {
                        said += &format!("\n  {name}: {n} frames, up to {top:.1}; on the floor at least {floor}, fewer than three {:.1}%, none {:.1}%, standing {slid:.2}, carried {air:.2}", 100. * few as f32 / n as f32, 100. * none as f32 / n as f32);
                    }
                }
                println!(
                    "{} {} {unit:.0}:{said}",
                    WHO[kind as usize],
                    if real { "real" } else { "cartoon" }
                );
            }
        }
    }
}

/// size for the checks, 62 unless told otherwise
fn small() -> f32 {
    std::env::var("UNIT")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(62.)
}

/// the hunter's manners in numbers, without a window: how soon it turns to the fly, how well it keeps it in front, stops for nothing; and a cursor that rushes about beside it
pub fn hunter(file: &str) {
    let g = sys::card();
    if file.ends_with(".bmp") {
        hunter_film(g, file);
        return;
    }
    let whole = (1920, 1080);
    let dt = 1. / 60.;
    use crate::fly::Does;
    for kind in [0, 1, 3, 4, 5] {
        for real in [true, false] {
            let (
                mut appear,
                mut na,
                mut land,
                mut nl,
                mut ea,
                mut ca,
                mut eg,
                mut cg,
                mut back,
                mut near_,
                mut long,
                mut won,
                mut stops,
                mut foot,
                mut fjump,
            ) = (
                0f32, 0, 0f32, 0, 0f32, 0, 0f32, 0, 0, 0, 0f32, 0, 0, 0f32, 0f32,
            );
            let times = 32u64;
            let mut s = Stage::new(g.clone(), &*beast(kind, 5), 2);
            s.size(1920, 1080, 4, 62.);
            for k in 0..times {
                let mut b = beast(kind, 5);
                b.jerky(real);
                for _ in 0..90 {
                    s.step(&mut *b, dt, None);
                }
                let mut f = crate::fly::Fly::new(k * 7919 + 3, whole, true);
                let (mut since_a, mut since_l, mut seen, mut stood) = (-1f32, -1f32, false, 0f32);
                let mut old: Vec<V> = vec![];
                let mut t = 0.;
                let mut struck = 99;
                while f.does != Does::Gone && f.does != Does::Held && t < 120. {
                    t += dt;
                    s.camera();
                    let near = s.pixel(s.world_of(&*b));
                    let was = f.does;
                    f.step(whole, near, s.unit, (-999., -999.), None, dt);
                    let (_, go) = f.hunt(
                        &mut *b,
                        &s,
                        crate::mind::sight(kind as usize),
                        kind == 4,
                        dt,
                    );
                    let p0 = s.world_of(&*b);
                    let a0 = b.face();
                    s.step(&mut *b, dt, go);
                    let body = s.world_of(&*b);
                    let tips: Vec<V> = (0..8).map(|q| b.limbs()[q * 5 + 4].b).collect();
                    struck = if b.lunging() { 0 } else { struck + 1 };
                    if !old.is_empty() && struck > 30 && kind != 4 {
                        for q in 0..8 {
                            let m = (tips[q] - old[q]).len();
                            foot = foot.max(m);
                        }
                    }
                    old = tips;
                    fjump = fjump.max((body - p0).flat().len());
                    let on = f.p.0 > 0. && f.p.0 < 1920. && f.p.1 > 0. && f.p.1 < 1080.;
                    if !on || f.does == Does::Held {
                        continue;
                    }
                    let Some(q) = s.world(f.p.0, f.p.1) else {
                        continue;
                    };
                    let v = (q - body).flat();
                    let err = around(v.1.atan2(v.0) - b.face()).abs();
                    let d = v.len();
                    if !seen {
                        seen = true;
                        since_a = 0.;
                    }
                    if was == Does::Air && f.does == Does::Sit {
                        since_l = 0.;
                    }
                    for (since, sum, n) in [
                        (&mut since_a, &mut appear, &mut na),
                        (&mut since_l, &mut land, &mut nl),
                    ] {
                        if *since >= 0. {
                            *since += dt;
                            if err < 0.4 || *since > 3. {
                                *sum += *since;
                                *n += 1;
                                *since = -1.;
                            }
                        }
                    }
                    if f.does == Does::Air {
                        ea += err;
                        ca += 1;
                    } else {
                        eg += err;
                        cg += 1;
                    }
                    if d < 8. {
                        near_ += 1;
                        if err > std::f32::consts::PI / 2. {
                            back += 1;
                        }
                    }
                    let range = if kind == 4 { 7.6 } else { 5.6 };
                    let idle = f.does == Does::Sit
                        && !b.lunging()
                        && d > range + 0.15
                        && (body - p0).flat().len() < 0.004
                        && around(b.face() - a0).abs() < 0.004;
                    if idle {
                        let before = stood;
                        stood += dt;
                        if before <= 0.35 && stood > 0.35 {
                            stops += 1;
                        }
                    } else {
                        stood = 0.;
                    }
                }
                if f.does == Does::Held {
                    won += 1;
                    long += f.lived();
                }
            }
            let n = |x: i32| x.max(1) as f32;
            println!("{} {}: turned {:.2} s after it appeared, {:.2} s after it landed; the gaze is off in flight by {:.2}, on the floor by {:.2} rad; its back to it nearby {:.1} %; caught {won}/{times} in {:.1} s; stamping {:.2} a hunt; a foot per frame {foot:.2}, the body {fjump:.2}", WHO[kind as usize], if real { "real" } else { "cartoon" }, appear / n(na), land / n(nl), ea / n(ca), eg / n(cg), 100. * back as f32 / n(near_), long / n(won), stops as f32 / times as f32);
        }
    }
    /* a cursor that rushes back and forth on an arc beside it */
    for kind in [0, 1, 3, 4, 5] {
        for real in [true, false] {
            let (mut first, mut e, mut c, mut away) = (0f32, 0f32, 0, 0);
            let times = 8;
            let mut s = Stage::new(g.clone(), &*beast(kind, 5), 2);
            s.size(1920, 1080, 4, 62.);
            for k in 0..times {
                let mut b = beast(kind, 5);
                b.jerky(real);
                let mut m = crate::mind::Mind::new(31 + k);
                m.real = real;
                let mut got = -1f32;
                let side = k as f32 / times as f32 * std::f32::consts::TAU;
                for i in 0..600 {
                    let t = i as f32 * dt;
                    s.camera();
                    let body = s.world_of(&*b);
                    let a = side + (t * 2.2).sin() * 0.7;
                    let at = if t < 4. {
                        (-999., -999.)
                    } else {
                        s.pixel(V(body.0 + a.cos() * 4.5, body.1 + a.sin() * 4.5, 0.))
                    };
                    let go = m.step(kind as usize, 15, 0, &mut *b, &mut s, at, whole, None, dt);
                    s.step(&mut *b, dt, go);
                    if t >= 4. && t < 8. {
                        s.camera();
                        if let Some(q) = s.world(at.0, at.1) {
                            let v = (q - s.world_of(&*b)).flat();
                            let err = around(v.1.atan2(v.0) - b.face()).abs();
                            if got < 0. && err < 0.45 {
                                got = t - 4.;
                            }
                            if t >= 5. {
                                e += err;
                                c += 1;
                                if err > std::f32::consts::PI / 2. {
                                    away += 1;
                                }
                            }
                        }
                    }
                }
                first += if got < 0. { 4. } else { got };
            }
            println!(
                "{} {}, the mouse: turned in {:.2} s, off by {:.2} rad, its back to it {:.0} %",
                WHO[kind as usize],
                if real { "real" } else { "cartoon" },
                first / times as f32,
                e / c.max(1) as f32,
                100. * away as f32 / c.max(1) as f32
            );
        }
    }
}

/// how the limbs move in three minutes of ordinary life: time standing, moving slowly, moving fast (units of the body a second), how long one movement of a tip lasts,
/// and in which occupations the slow movement happens. With a .bmp: twelve pictures in a row of a washing one (SKIND, SFROM seconds, SSTEP frames, ZOOM).
/// TRACE=file: the place of the tips of the washing part, frame by frame, of the kind SKIND
pub fn snap(file: &str) {
    let g = sys::card();
    let dt = 1. / 60.;
    let whole = (1920, 1080);
    use crate::fly::Does;
    let env = |n: &str, d: f32| {
        std::env::var(n)
            .ok()
            .and_then(|x| x.parse().ok())
            .unwrap_or(d)
    };
    /* under the first a tip seems to stand (5 px a second, less than the breath gives); over the second it is a stroke: a real swing crosses its way in about a tenth of a second */
    const STILL: f32 = 0.08;
    const FAST: f32 = 1.5;
    if file.ends_with(".bmp") {
        let kind = env("SKIND", 0.) as i32;
        let (n, cols) = (env("ZOOM", 400.) as usize, 4usize);
        let (w, h) = (n * cols, n * 3);
        let mut all = vec![128u8; w * h * 3];
        let (from, every) = ((env("SFROM", 2.) * 60.) as usize, env("SSTEP", 4.) as usize);
        let mut b = beast(kind, 12);
        b.jerky(true);
        b.stay(true);
        let mut s = Stage::new(g.clone(), &*b, 2);
        s.size(1920, 1080, 4, 62.);
        for _ in 0..90 {
            b.neat();
            b.stay(true);
            s.step(&mut *b, dt, None);
        }
        s.behind(0.9);
        let at = s.pixel(s.world_of(&*b));
        b.wash();
        let mut k = 0;
        for i in 0..from + 12 * every {
            b.stay(true);
            s.step(&mut *b, dt, None);
            if i >= from && (i - from) % every == 0 {
                s.draw(&*b, 4, (0, 0), None);
                let (a, tl) = s.sheet();
                let px = s.pixels();
                let (x0, y0) = (
                    at.0 as i32 - n as i32 / 2 - s.cell0.0 * s.cw,
                    at.1 as i32 - n as i32 / 2 - s.cell0.1 * s.cw * 2
                        + if b.hangs() { 60 } else { 0 },
                );
                let (col, row) = (k % cols, k / cols);
                for y in 0..n {
                    for x in 0..n {
                        let (sx, sy) = (x as i32 + x0, y as i32 + y0);
                        let mut c = [240f32; 3];
                        if sx >= 0 && sy >= 0 && sx < a && sy < tl {
                            let o = (((tl - 1 - sy) * a + sx) * 4) as usize;
                            for j in 0..3 {
                                c[j] = px[o + j] as f32 + 240. * (1. - px[o + 3] as f32 / 255.);
                            }
                        }
                        if x < 2 || y < 2 {
                            c = [128.; 3];
                        }
                        let z = ((h - 1 - (y + row * n)) * w + x + col * n) * 3;
                        for j in 0..3 {
                            all[z + j] = c[j].min(255.) as u8;
                        }
                    }
                }
                k += 1;
            }
        }
        crate::fly::bmp(file, w, h, &all);
        return;
    }
    let mut trace = String::new();
    let tracing = std::env::var("TRACE").ok();
    for kind in std::env::var("SKIND")
        .ok()
        .and_then(|x| x.parse().ok())
        .map_or(vec![0, 1, 2, 3, 4, 5], |k| vec![k])
    {
        let mut b = beast(kind, 5);
        b.jerky(true);
        let mut s = Stage::new(g.clone(), &*b, 2);
        s.size(1920, 1080, 4, 62.);
        let mut mind = crate::mind::Mind::new(77);
        mind.real = true;
        let q = crate::web::Web::new(5, (1920, 1080), (false, false), 1080., true);
        for i in 0..900 {
            b.neat();
            if kind == 2 {
                b.nest(q.area(&s));
            }
            s.step(
                &mut *b,
                dt,
                if i == 1 && kind == 2 {
                    Some((230., 190.))
                } else {
                    None
                },
            );
        }
        /* eight legs, two palps, the carapace, the abdomen */
        let points = |b: &dyn Animal| -> Vec<V> {
            let l = b.limbs();
            let base = &b.balls()[if b.hangs() { 1 } else { 0 }];
            let tail = &b.balls()[if b.hangs() { 0 } else { 1 }];
            let m = base.m;
            let local = |p: V| {
                let d = p - base.at;
                V(d.dot(m[0]), d.dot(m[1]), d.dot(m[2]))
            };
            let mut r: Vec<V> = (0..8).map(|k| l[k * 5 + 4].b).collect();
            if b.hangs() {
                r.push(local(l[41].b));
                r.push(local(l[44].b));
            } else {
                r.push(local(l[42].b));
                r.push(local(l[47].b));
            }
            r.push(base.at);
            r.push(local(tail.at));
            r
        };
        let mut old = points(&*b);
        let mut fly: Option<crate::fly::Fly> = None;
        let mut flies = 0;
        let mut time = [[0f32; 3]; 3];
        let mut run = [0usize; 10];
        let mut lengths: Vec<f32> = vec![];
        let mut palp_len: Vec<f32> = vec![];
        let mut doing: std::collections::HashMap<String, (f32, f32)> = Default::default();
        let mut top = 0f32;
        let mut each = [0f32; 10];
        /* steps: how far a foot goes over the floor in one stroke, and how fast the body went in the half second round it */
        let mut from: [Option<V>; 8] = [None; 8];
        let mut path = std::collections::VecDeque::from([0f32; 30]);
        let mut steps: Vec<(String, f32, f32)> = vec![];
        let mut slow_time: std::collections::HashMap<String, f32> = Default::default();
        for i in 0..180 * 60 {
            let t = i as f32 * dt;
            let mut go = None;
            let mut busy = false;
            let mut phase = "";
            if t >= 70. && t < 130. {
                if fly.as_ref().map_or(true, |f| f.does == Does::Gone) && flies < 4 {
                    fly = Some(crate::fly::Fly::new(flies * 7919 + 3, whole, true));
                    flies += 1;
                }
            } else if t >= 130. {
                fly = None;
            }
            s.camera();
            let me = s.pixel(s.world_of(&*b));
            if let Some(f) = fly.as_mut() {
                if f.does != Does::Gone {
                    f.step(whole, me, s.unit, (-999., -999.), None, dt);
                    let (on, to) = f.hunt(
                        &mut *b,
                        &s,
                        crate::mind::sight(kind as usize),
                        kind == 4,
                        dt,
                    );
                    busy = on;
                    go = to;
                    phase = if b.lunging() {
                        "strike"
                    } else if f.does == Does::Held {
                        "eating"
                    } else if f.does == Does::Air {
                        "watching one on the wing"
                    } else {
                        "stalking and aiming"
                    };
                }
            }
            if t < 70. || t >= 70. && t < 130. && !busy {
                let near = (t / 9.) as i32 % 3 == 1;
                let mouse = if near {
                    (me.0 + 260. + 90. * (t * 1.7).sin(), me.1 - 120.)
                } else {
                    (-999., -999.)
                };
                if near {
                    b.look(s.world(mouse.0, mouse.1));
                }
                let click = [
                    (12., (1500., 300.)),
                    (30., (400., 760.)),
                    (52., (1300., 800.)),
                ]
                .iter()
                .find(|c| (t - c.0).abs() < 0.008)
                .map(|c| c.1);
                mind.busy = false;
                let c = mind.step(
                    kind as usize,
                    15,
                    0,
                    &mut *b,
                    &mut s,
                    mouse,
                    whole,
                    click,
                    dt,
                );
                if go.is_none() {
                    go = c;
                }
            }
            if t >= 130. {
                b.stay(true);
                b.fear(None);
                b.sleep(false);
                if (t - 130.).abs() < 0.008 {
                    b.wash();
                }
                if (t - 150.).abs() < 0.008 {
                    b.neat();
                    b.habit();
                }
                if t >= 148. && t < 160. {
                    b.neat();
                }
                if (t - 161.).abs() < 0.008 || (t - 171.).abs() < 0.008 {
                    go = Some(me);
                }
                if (t - 176.).abs() < 0.008 {
                    b.wash();
                }
            }
            if kind == 2 {
                b.nest(q.area(&s));
            }
            s.step(&mut *b, dt, go);
            let now = points(&*b);
            let state = b.state();
            let act = state
                .strip_prefix("act ")
                .and_then(|x| x.split(' ').next())
                .and_then(|x| x.parse::<i32>().ok())
                .unwrap_or(-1);
            let label = if busy {
                format!("hunt: {phase}")
            } else if b.washes() || act >= 0 {
                if act < 0 {
                    "washing".into()
                } else if act == 9 {
                    "washing: face with palps".into()
                } else if act == 8 {
                    "washing: hind pair".into()
                } else {
                    "washing: a leg through the mouth".into()
                }
            } else if b.habits() {
                "habit".into()
            } else {
                let m = b.mood();
                let m = m.split(' ').next().unwrap().to_string();
                if m == "Rest" && mind.how() != 4 && t < 130. {
                    format!("mode {}", mind.how())
                } else {
                    m
                }
            };
            for k in 0..12 {
                let v = (now[k] - old[k]).len() / dt;
                let group = if k < 8 {
                    0
                } else if k < 10 {
                    1
                } else {
                    2
                };
                let c = if v < STILL {
                    0
                } else if v < FAST {
                    1
                } else {
                    2
                };
                time[group][c] += 1.;
                if k < 10 {
                    if c == 1 {
                        each[k] += dt;
                    }
                    top = top.max((now[k] - old[k]).len());
                    let e = doing.entry(label.clone()).or_default();
                    e.0 += dt * (c == 1) as i32 as f32;
                    e.1 += dt;
                    if c > 0 {
                        run[k] += 1;
                    } else if run[k] > 0 {
                        if k < 8 {
                            lengths.push(run[k] as f32 * dt);
                        } else {
                            palp_len.push(run[k] as f32 * dt);
                        }
                        run[k] = 0;
                    }
                }
            }
            path.pop_front();
            path.push_back((now[10] - old[10]).flat().len());
            let pace = path.iter().sum::<f32>() * 2.;
            if kind != 2
                && !label.starts_with("washing")
                && label != "habit"
                && label != "Threat"
                && b.lift() == 0.
                && !b.lunging()
            {
                let at = if pace < 0.05 {
                    format!("{label}, on the spot")
                } else {
                    label.clone()
                };
                if pace < 1.5 {
                    *slow_time.entry(at.clone()).or_default() += dt;
                }
                for k in 0..8 {
                    if kind == 3 && k / 2 == 1 {
                        continue;
                    }
                    let moving = (now[k] - old[k]).flat().len() > 0.006
                        && (now[k].2 > 0.07 || old[k].2 > 0.07);
                    if now[k].2 > 0.52 {
                        from[k] = None;
                    } else if moving {
                        from[k].get_or_insert(old[k]);
                    } else if let Some(a) = from[k].take() {
                        let l = (now[k] - a).flat().len();
                        if l > 0.04 && now[k].2 < 0.52 && a.2 < 0.52
                        /* higher is a gesture, not a step */
                        {
                            steps.push((at.clone(), l, pace));
                        }
                    }
                }
            } else {
                from = [None; 8];
            }
            old = now;
            if tracing.is_some() && env("SKIND", 0.) as i32 == kind && t >= 130. && t < 140. {
                let p = points(&*b);
                trace += &format!("{t:.4}");
                for k in 0..10 {
                    trace += &format!(" {} {} {}", p[k].0, p[k].1, p[k].2);
                }
                trace.push('\n');
            }
        }
        if std::env::var("EACH").is_ok() {
            println!("  slow, by legs and palps, s: {each:.1?}");
        }
        if kind != 2 {
            let mut usual: Vec<f32> = steps.iter().filter(|x| x.2 > 1.5).map(|x| x.1).collect();
            usual.sort_by(|a, b| a.total_cmp(b));
            let u = usual.get(usual.len() / 2).copied().unwrap_or(1.);
            let say = |of: Vec<f32>, secs: f32| {
                let mut r: Vec<f32> = of.iter().map(|l| l / u).collect();
                r.sort_by(|a, b| a.total_cmp(b));
                if r.is_empty() {
                    return "—".into();
                }
                format!(
                    "step {:.2}, short (<0.6) {:.0}%, {:.1} steps/s a leg ({} steps in {:.0} s)",
                    r[r.len() / 2],
                    100. * r.iter().filter(|x| **x < 0.6).count() as f32 / r.len() as f32,
                    r.len() as f32 / secs.max(0.1) / if kind == 3 { 6. } else { 8. },
                    r.len(),
                    secs
                )
            };
            for what in ["hunt: watching", "hunt: stalking"] {
                let secs: f32 = slow_time
                    .iter()
                    .filter(|x| x.0.starts_with(what))
                    .map(|x| *x.1)
                    .sum();
                println!(
                    "    TOTAL {what}: {}",
                    say(
                        steps
                            .iter()
                            .filter(|x| x.2 < 1.5 && x.1 > 0. && x.0.starts_with(what))
                            .map(|x| x.1)
                            .collect(),
                        secs
                    )
                );
            }
            let mut names: Vec<_> = slow_time.iter().map(|(n, t)| (n.clone(), *t)).collect();
            names.sort_by(|a, b| b.1.total_cmp(&a.1));
            println!(
                "  with the body < 1.5 units/s (usual step {u:.2}): in all {}",
                say(
                    steps.iter().filter(|x| x.2 < 1.5).map(|x| x.1).collect(),
                    slow_time.values().sum()
                )
            );
            for (n, secs) in names.iter().take(9) {
                println!(
                    "    {n}: {}",
                    say(
                        steps
                            .iter()
                            .filter(|x| x.2 < 1.5 && x.0 == *n)
                            .map(|x| x.1)
                            .collect(),
                        *secs
                    )
                );
            }
        }
        let pct = |x: [f32; 3]| {
            let all = x[0] + x[1] + x[2];
            format!(
                "{:.0}/{:.1}/{:.1}",
                100. * x[0] / all,
                100. * x[1] / all,
                100. * x[2] / all
            )
        };
        let q = |v: &mut Vec<f32>| {
            v.sort_by(|a, b| a.total_cmp(b));
            if v.is_empty() {
                "—".into()
            } else {
                format!(
                    "{:.2}/{:.2} s ({} times)",
                    v[v.len() / 2],
                    v[v.len() * 9 / 10],
                    v.len()
                )
            }
        };
        let mut d: Vec<_> = doing.into_iter().collect();
        d.sort_by(|a, b| b.1 .0.total_cmp(&a.1 .0));
        println!("{}: stands/slow/fast %: legs {}, palps {}, body {}; a movement of a leg median/90% {}; of a palp {}; a tip per frame up to {top:.2}\n  slow by occupation (s, share of its time): {}", WHO[kind as usize], pct(time[0]), pct(time[1]), pct(time[2]), q(&mut lengths), q(&mut palp_len), d.iter().take(8).map(|(n, (slow, all))| format!("{n} {slow:.1} ({:.0}%)", 100. * slow / all)).collect::<Vec<_>>().join("; "));
    }
    if let Some(f) = tracing {
        let _ = std::fs::write(f, trace);
    }
}

/// a turn where it stands, led as the hunt leads it: how far a foot goes in a frame, standing and carried, how long it takes, how few legs are on the floor, legs that cross.
/// With a .bmp: twelve pictures of a turn of 135 degrees. TKIND, TCART=1, TSTEP frames between pictures, TANG degrees, ZOOM
pub fn turns(file: &str) {
    let g = sys::card();
    let dt = 1. / 60.;
    let env = |n: &str, d: f32| {
        std::env::var(n)
            .ok()
            .and_then(|x| x.parse().ok())
            .unwrap_or(d)
    };
    let stage = |kind: i32, unit: f32| {
        let mut s = Stage::new(g.clone(), &*beast(kind, 5), 2);
        s.size(1920, 1080, 4, unit);
        s
    };
    let ready = |s: &mut Stage, kind: i32, real: bool, seed: u64| {
        let mut b = beast(kind, seed);
        b.jerky(real);
        b.stay(true);
        for _ in 0..120 {
            b.neat();
            b.stay(true);
            s.step(&mut *b, dt, None);
        }
        b
    };
    let turn = |b: &mut dyn Animal, s: &mut Stage, gaze: &mut crate::fly::Gaze, a: f32| {
        let body = s.world_of(b);
        let (look, _) = gaze.step(b, body, V(a.cos(), a.sin(), 0.), 0., dt);
        b.drive(body, 0., look, 0.);
        s.step(b, dt, None);
    };
    if file.ends_with(".bmp") {
        let (kind, real) = (env("TKIND", 0.) as i32, env("TCART", 0.) == 0.);
        let every = env("TSTEP", 2.) as usize;
        let (n, cols) = (env("ZOOM", 400.) as usize, 4usize);
        let (w, h) = (n * cols, n * 3);
        let mut all = vec![128u8; w * h * 3];
        let mut s = stage(kind, 62.);
        let mut b = ready(&mut s, kind, real, 5);
        s.behind(0.9);
        let at = s.pixel(s.world_of(&*b));
        let a = b.face() + env("TANG", 135.).to_radians();
        let mut gaze = crate::fly::Gaze::default();
        let mut k = 0;
        for i in 0..12 * every {
            if i % every == 0 {
                s.draw(&*b, 4, (0, 0), None);
                let (a, tl) = s.sheet();
                let mut px = vec![0u8; (a * tl * 4) as usize];
                px.copy_from_slice(&s.pixels());
                let (x0, y0) = (
                    at.0 as i32 - n as i32 / 2 - s.cell0.0 * s.cw,
                    at.1 as i32 - n as i32 / 2 - s.cell0.1 * s.cw * 2,
                );
                let (col, row) = (k % cols, k / cols);
                for y in 0..n {
                    for x in 0..n {
                        let (sx, sy) = (x as i32 + x0, y as i32 + y0);
                        let mut c = [240.; 3];
                        if sx >= 0 && sy >= 0 && sx < a && sy < tl {
                            let o = (((tl - 1 - sy) * a + sx) * 4) as usize;
                            for j in 0..3 {
                                c[j] = px[o + j] as f32 + 240. * (1. - px[o + 3] as f32 / 255.);
                            }
                        }
                        if x < 2 || y < 2 {
                            c = [128.; 3];
                        }
                        let z = ((h - 1 - (y + row * n)) * w + x + col * n) * 3;
                        for j in 0..3 {
                            all[z + j] = c[j].min(255.) as u8;
                        }
                    }
                }
                k += 1;
            }
            turn(&mut *b, &mut s, &mut gaze, a);
        }
        crate::fly::bmp(file, w, h, &all);
        return;
    }
    let cross = |a: V, b: V, c: V, d: V| {
        let z = |p: V, q: V, r: V| (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0);
        z(a, b, c) * z(a, b, d) < 0. && z(c, d, a) * z(c, d, b) < 0.
    };
    for kind in [0, 1, 3, 4, 5] {
        for real in [true, false] {
            for unit in [62., 16.] {
                let mut s = stage(kind, unit);
                let (mut slid, mut air, mut floor, mut crossed, mut full, mut high) =
                    (0f32, 0f32, 9, 0, 0f32, 0);
                let mut times = [[0f32; 2]; 4];
                for (n, deg) in [45f32, 90., 135., 180.].into_iter().enumerate() {
                    for (seed, sign) in [(5u64, 1f32), (5, -1.), (11, 1.), (11, -1.)] {
                        let mut b = ready(&mut s, kind, real, seed);
                        let a = b.face() + sign * deg.to_radians() * 0.999;
                        let mut gaze = crate::fly::Gaze::default();
                        let mut old: Vec<V> = (0..8).map(|q| b.limbs()[q * 5 + 4].b).collect();
                        let (mut near, mut done) = (-1f32, -1f32);
                        for i in 0..90 {
                            turn(&mut *b, &mut s, &mut gaze, a);
                            let now: Vec<V> = (0..8).map(|q| b.limbs()[q * 5 + 4].b).collect();
                            let mut down = 0;
                            let t = (i + 1) as f32 * dt;
                            for q in 0..8 {
                                if kind == 3 && q / 2 == 1 {
                                    continue;
                                }
                                let stands = now[q].2 < 0.07 && old[q].2 < 0.07;
                                if stands {
                                    slid = slid.max((now[q] - old[q]).flat().len());
                                } else {
                                    air = air.max((now[q] - old[q]).len());
                                }
                                if now[q].2 < 0.07 {
                                    down += 1;
                                }
                                high = high.max((now[q].2 * 100.) as i32);
                                let l = &b.limbs()[q * 5..q * 5 + 5];
                                full = full.max((now[q] - l[0].a).flat().len());
                            }
                            floor = floor.min(down);
                            old = now;
                            let mut hit = false;
                            // as it is seen: through the eye of the stage, height and all; every bone of two legs of one side
                            let body = s.world_of(&*b);
                            let seen = |p: V| s.viewed(p, body);
                            for p in 0..8 {
                                for q in (p + 2..8).step_by(2) {
                                    for i in 0..5 {
                                        for j in 0..5 {
                                            let (x, y) =
                                                (&b.limbs()[p * 5 + i], &b.limbs()[q * 5 + j]);
                                            if cross(seen(x.a), seen(x.b), seen(y.a), seen(y.b)) {
                                                hit = true;
                                            }
                                        }
                                    }
                                }
                            }
                            crossed += hit as i32;
                            let off = around(a - b.face()).abs();
                            if near < 0. && off < 0.4 {
                                near = t;
                            }
                            if off > 0.12 {
                                done = -1.;
                            } else if done < 0. {
                                done = t;
                            }
                        }
                        times[n][0] = times[n][0].max(if near < 0. { 9. } else { near });
                        times[n][1] = times[n][1].max(if done < 0. { 9. } else { done });
                    }
                }
                println!("{} {} {unit:.0}: standing per frame {slid:.2}, carried {air:.2}; to 0.4 rad and to the end, s: {}; on the floor at least {floor}, frames with crossed legs {crossed}, a foot from the hip up to {full:.2}", WHO[kind as usize], if real { "real" } else { "cartoon" }, [45, 90, 135, 180].iter().zip(times).map(|(d, t)| format!("{d}° {:.2}/{:.2}", t[0], t[1])).collect::<Vec<_>>().join(", "));
            }
        }
    }
    /* flight from a thing that appears in front of a walking one, from eight sides of its way; and a poke right at it */
    for kind in [0, 1, 3, 4, 5] {
        for real in [true, false] {
            let mut s = stage(kind, 62.);
            let mut said = String::new();
            for (name, poke) in [("flight", false), ("a poke", true)] {
                let (mut slid, mut air, mut floor) = (0f32, 0f32, 9);
                for k in 0..8u64 {
                    let mut b = ready(&mut s, kind, real, 5 + k);
                    let to = s.pixel(
                        s.world_of(&*b)
                            + V((k as f32 * 0.8).cos(), (k as f32 * 0.8).sin(), 0.) * 7.,
                    );
                    b.stay(false);
                    for i in 0..20 + k as usize * 5 {
                        s.step(&mut *b, dt, if i == 0 { Some(to) } else { None });
                    }
                    let mut old: Vec<V> = (0..8).map(|q| b.limbs()[q * 5 + 4].b).collect();
                    for i in 0..150 {
                        let p = s.world_of(&*b);
                        if poke {
                            let near = s.pixel(p);
                            s.step(&mut *b, dt, if i == 0 { Some(near) } else { None });
                        } else {
                            if i == 0 {
                                let a = b.face() + (k as f32 - 3.5) * 0.2;
                                b.fear(Some(p + V(a.cos(), a.sin(), 0.) * 2.5));
                            }
                            if i == 90 {
                                b.fear(None);
                            }
                            s.step(&mut *b, dt, None);
                        }
                        let now: Vec<V> = (0..8).map(|q| b.limbs()[q * 5 + 4].b).collect();
                        let mut down = 0;
                        let rear = b.mood() == "Threat";
                        for q in 0..8 {
                            if kind == 3 && q / 2 == 1 || rear && q < 4 || b.lunging() {
                                continue;
                            }
                            if now[q].2 < 0.07 && old[q].2 < 0.07 {
                                slid = slid.max((now[q] - old[q]).flat().len());
                            } else {
                                air = air.max((now[q] - old[q]).len());
                            }
                            if now[q].2 < 0.07 {
                                down += 1;
                            }
                        }
                        if !b.lunging() && !rear && b.lift() == 0. {
                            floor = floor.min(down);
                        }
                        old = now;
                    }
                }
                said += &format!(
                    " {name}: standing {slid:.2}, carried {air:.2}{};",
                    if floor < 9 {
                        format!(", on the floor at least {floor}")
                    } else {
                        String::new() /* it rears: not counted */
                    }
                );
            }
            println!(
                "{} {}:{said}",
                WHO[kind as usize],
                if real { "real" } else { "cartoon" }
            );
        }
    }
}

/// one hunt in sixteen pictures in a row, fly and spider whole
fn hunter_film(g: crate::gl::Gl, file: &str) {
    use crate::fly::Does;
    let whole = (1920, 1080);
    let dt = 1. / 60.;
    let env = |n: &str, d: u64| {
        std::env::var(n)
            .ok()
            .and_then(|x| x.parse().ok())
            .unwrap_or(d)
    };
    let (kind, real, mut seed) = (
        env("HKIND", 0) as i32,
        env("HCART", 0) == 0,
        env("HSEED", 1),
    );
    let (tw, th) = (720usize, 540usize);
    let (w, h) = (tw * 4, th * 4);
    let mut all = vec![0u8; w * h * 3];
    let (mut from, mut till, mut mid, mut pass) = (0usize, 0usize, (0f32, 0f32), 0);
    let mut tries = 0;
    while pass < 2 {
        let mut b = beast(kind, 5);
        b.jerky(real);
        let mut s = Stage::new(g.clone(), &*b, 2);
        s.size(1920, 1080, 4, 62.);
        for _ in 0..90 {
            s.step(&mut *b, dt, None);
        }
        let mut f = crate::fly::Fly::new(seed * 7919 + 3, whole, true);
        let mut tile = 0;
        let mut landed = 0usize;
        let mut got = 0usize;
        for i in 0..7200usize {
            s.camera();
            let near = s.pixel(s.world_of(&*b));
            let was = f.does;
            f.step(whole, near, s.unit, (-999., -999.), None, dt);
            let (_, go) = f.hunt(
                &mut *b,
                &s,
                crate::mind::sight(kind as usize),
                kind == 4,
                dt,
            );
            s.step(&mut *b, dt, go);
            s.behind(0.9);
            if landed == 0 && was == Does::Air && f.does == Does::Sit {
                let me = s.pixel(s.world_of(&*b));
                if (me.0 - f.p.0).hypot(me.1 - f.p.1) > 6. * s.unit {
                    landed = i;
                    if pass == 0 {
                        mid = ((me.0 + f.p.0) / 2., (me.1 + f.p.1) / 2.);
                        if (me.0 - f.p.0).abs() > 520. || (me.1 - f.p.1).abs() > 360. {
                            landed = 0;
                        }
                    }
                }
            }
            if got == 0 && f.does == Does::Held {
                got = i;
            }
            if pass == 0 {
                if got > 0 {
                    break;
                }
                continue;
            }
            let step = ((till - from) / 15).clamp(18, 30);
            let due = from + tile * step;
            if i + 3 >= due {
                s.draw(&*b, 4, (0, 0), None);
            }
            if i >= due {
                let (a, t) = s.sheet();
                let mut px = vec![0u8; (a * t * 4) as usize];
                px.copy_from_slice(&s.pixels());
                let mut bug = vec![0u8; crate::fly::SIZE * crate::fly::SIZE * 4];
                let at = f.draw(s.unit, &mut bug);
                let (col, row) = (tile % 4, tile / 4);
                let bg = 236.;
                for y in 0..th {
                    for x in 0..tw {
                        let (sx, sy) = (
                            mid.0 as i32 - tw as i32 / 2 + x as i32,
                            mid.1 as i32 - th as i32 / 2 + y as i32,
                        );
                        let mut c = [bg; 3];
                        let (lx, ly) = (sx - s.cell0.0 * s.cw, sy - s.cell0.1 * s.cw * 2);
                        if lx >= 0 && ly >= 0 && lx < a && ly < t {
                            let o = (((t - 1 - ly) * a + lx) * 4) as usize;
                            for k in 0..3 {
                                c[k] = px[o + k] as f32 + c[k] * (1. - px[o + 3] as f32 / 255.);
                            }
                        }
                        let (fx, fy) = (sx - at.0, sy - at.1);
                        let m = crate::fly::SIZE as i32;
                        if f.does != Does::Gone && fx >= 0 && fy >= 0 && fx < m && fy < m {
                            let o = ((fy * m + fx) * 4) as usize;
                            for k in 0..3 {
                                c[k] = bug[o + k] as f32 + c[k] * (1. - bug[o + 3] as f32 / 255.);
                            }
                        }
                        if x < 3 || y < 3 {
                            c = [128.; 3];
                        }
                        let z = ((h - 1 - (y + row * th)) * w + x + col * tw) * 3;
                        for k in 0..3 {
                            all[z + k] = c[k].min(255.) as u8;
                        }
                    }
                }
                tile += 1;
                if tile == 16 {
                    break;
                }
            }
        }
        if pass == 0 {
            if got > 0 && landed > 0 {
                from = landed.saturating_sub(45);
                till = got + 40;
                pass = 1;
                println!(
                    "seed {seed}: a frame every {:.2} s, caught {:.1} s after it landed",
                    ((till - from) / 15).clamp(18, 30) as f32 * dt,
                    (got - landed) as f32 * dt
                );
            } else {
                seed += 1;
                tries += 1;
                assert!(tries < 60);
            }
        } else {
            pass = 2;
        }
    }
    crate::fly::bmp(file, w, h, &all);
}

/// a picture of an animal standing still, over nothing; and where the middle of the one on the thread is
fn still(g: &Gl, kind: i32, unit: f32) -> (Vec<u8>, usize, usize, Option<usize>) {
    let mut b = beast(kind, 12);
    b.jerky(true);
    b.stay(true);
    let mut s = Stage::new(g.clone(), &*b, 2);
    let house = kind == crate::house::KIND;
    let close = house && unit == CLOSE;
    let near_thin = kind == crate::pholcus::KIND && unit == crate::pholcus::CLOSE;
    let cw = match (close || near_thin, house) {
        (true, _) => 4,
        (_, true) => 3,
        _ => cell(kind, unit),
    };
    s.size(1920, 1080, cw, unit);
    if close {
        s.solid = false; // bare letters, as the others are shown
    }
    s.plain = near_thin;
    if house {
        s.bright = CLOSE_LIGHT;
    }
    for i in 0..240 {
        b.stay(true);
        s.step(&mut *b, 1. / 60., None);
        if i > 225 {
            s.behind(if house && !close { 0.9 } else { 0.1 });
            s.draw(&*b, 4, (0, 0), None);
        }
    }
    let (w, h) = s.sheet();
    let p = s.pixels();
    let mid = b.hangs().then(|| s.pixel(s.world_of(&*b)).1 as usize);
    (p, w as usize, h as usize, mid)
}
/// the six small pictures for the settings; written once into data/faces.bin
pub fn faces(file: &str) {
    let g = sys::card();
    let (fw, fh) = panel::FACE;
    let mut all = vec![0u8; fw * fh * 8 * 4];
    for kind in 0..8usize {
        let (p, w, h, mid) = still(&g, kind as i32, if kind == 7 { 20. } else { 62. });
        let get = |x: usize, y: usize, n: usize| p[((h - 1 - y) * w + x) * 4 + n] as f32;
        // only the animal itself, its shadow is grey and dark; then the smallest frame round it
        let body = |x: usize, y: usize| {
            get(x, y, 3) > 0. && get(x, y, 0).max(get(x, y, 1)).max(get(x, y, 2)) > 60.
        };
        let m = mid.unwrap_or(h / 2);
        let (mut l, mut r, mut t, mut e) = (w, 0, h, 0);
        let reach = if kind == 2 { 120 } else { 270 };
        for y in m.saturating_sub(reach)..(m + reach).min(h) {
            for x in 0..w {
                if body(x, y) {
                    l = l.min(x);
                    r = r.max(x);
                    t = t.min(y);
                    e = e.max(y);
                }
            }
        }
        println!("{kind}: {l}..{r} {t}..{e} of {w}x{h}");
        let (inx, iny) = (fw as f32 - 4., fh as f32 - 4.);
        let k = ((r - l) as f32 / inx).max((e - t) as f32 / iny);
        let (cx, cy) = ((l + r) as f32 / 2., (t + e) as f32 / 2.);
        // so small, letters are only grey mist. A solid shape of the same colours is known at a glance: thin legs are made thicker, what is half covered is covered
        for y in 0..fh {
            for x in 0..fw {
                let (u, v) = (
                    cx + (x as f32 + 0.5 - fw as f32 / 2.) * k,
                    cy + (y as f32 + 0.5 - fh as f32 / 2.) * k,
                );
                let mut c = [0f32; 3];
                let mut n = 0.;
                let q = 8;
                for i in 0..q {
                    for j in 0..q {
                        let (a, b) = (
                            (u + ((i as f32 + 0.5) / q as f32 - 0.5) * k * 1.5) as i32,
                            (v + ((j as f32 + 0.5) / q as f32 - 0.5) * k * 1.5) as i32,
                        );
                        if a < 0
                            || b < 0
                            || a as usize >= w
                            || b as usize >= h
                            || !body(a as usize, b as usize)
                        {
                            continue;
                        }
                        n += 1.;
                        for (z, c) in c.iter_mut().enumerate() {
                            *c += get(a as usize, b as usize, z);
                        }
                    }
                }
                let mut cover = ((n / (q * q) as f32 - 0.04) * 3.2).clamp(0., 1.);
                if n > 0. {
                    c = c.map(|c| (c / n * 1.45).min(255.));
                }
                // the one on her thread has the thread
                if kind == 2 && (x as i32 - fw as i32 / 2).abs() <= 1 && y < fh / 3 && cover < 0.5 {
                    cover = 0.75;
                    c = [190.; 3];
                }
                for z in 0..3 {
                    all[((kind * fh + y) * fw + x) * 4 + z] = (c[z] * cover) as u8;
                }
                all[((kind * fh + y) * fw + x) * 4 + 3] = (cover * 255.) as u8;
            }
        }
    }
    std::fs::write(file, all).unwrap();
}
/// the settings with no window: pictures of the pages, then every word is pressed and must have done what it says. SCALE, TONGUE 2|3, UNIT, STATE=hidden|dance
pub fn panels(file: &str, kind: i32) {
    TRIAL.store(true, Relaxed);
    KIND.store(kind, Relaxed);
    sized();
    if let Some(l) = told("TONGUE") {
        LANG.store(l, Relaxed);
    }
    crate::mind::TRUST.store(54, Relaxed);
    crate::mind::AGE.store(200, Relaxed);
    match std::env::var("STATE").as_deref() {
        Ok("hidden") => HIDE.store(1, Relaxed),
        Ok("dance") => MODE.store(12, Relaxed),
        _ => {}
    }
    let house = kind == crate::house::KIND;
    let thin = kind == crate::pholcus::KIND;
    let unit: f32 = told("UNIT").unwrap_or(match (house, thin) {
        (true, _) => crate::house::UNIT,
        (_, true) => crate::pholcus::UNIT,
        _ => 62.,
    });
    SIZE.store(unit as i32, Relaxed);
    let (p, w, h, mid) = still(
        &sys::card(),
        kind,
        match (house, thin) {
            (true, _) => CLOSE,
            (_, true) => crate::pholcus::CLOSE,
            _ => unit,
        },
    );
    panel::mirror(
        kind as usize,
        &p,
        w,
        h,
        mid,
        if house || thin {
            h
        } else {
            (unit * if kind == 5 { 11.8 } else { 8.8 }) as usize
        },
    );
    let k = told("SCALE").unwrap_or(1.);
    let (w, h) = panel::size(k);
    let mut drawn = vec![];
    // the sliders stand away from a first start, so that the arrows back are there
    let kept = [&SIZE, &LIGHT, &CLEAR, &LOUD].map(|a| a.load(Relaxed));
    let off = |i: usize| {
        let f = fresh(i);
        if f + 8 <= [90, 140, 100, 100][i] {
            f + 8
        } else {
            f - 8
        }
    };
    let slides = [&SIZE, &LIGHT, &CLEAR, &LOUD];
    let move_off = || {
        for (i, a) in slides.iter().enumerate() {
            a.store(off(i), Relaxed);
        }
    };
    move_off();
    for page in 0..4 {
        let mut ink = sys::Ink::new(k);
        drawn.push(panel::page(&mut ink, k, page));
        let (w, h) = (w as usize, h as usize);
        let px = ink.px();
        let mut all = vec![0u8; w * h * 3];
        for y in 0..h {
            for x in 0..w {
                all[((h - 1 - y) * w + x) * 3..][..3].copy_from_slice(&px[(y * w + x) * 4..][..3]);
            }
        }
        crate::fly::bmp(&format!("{file}{page}.bmp"), w, h, &all);
    }
    let (mut pressed, mut bad) = (0, vec![]);
    for (page, spots) in drawn.iter().enumerate() {
        KIND.store(kind, Relaxed);
        sized();
        for (i, a) in spots.iter().enumerate() {
            if a.r.r > w || a.r.b > h || a.r.l < 0 {
                bad.push(format!("page {page}: {:?} goes over the edge", a.does));
            }
            for b in &spots[..i] {
                let (u, v) = (
                    a.r.r.min(b.r.r) - a.r.l.max(b.r.l),
                    a.r.b.min(b.r.b) - a.r.t.max(b.r.t),
                );
                if u > 0 && v > 0 {
                    bad.push(format!("page {page}: {:?} lies on {:?}", a.does, b.does));
                }
            }
        }
        if !spots.iter().any(|a| a.does == Does::Order(7)) {
            bad.push(format!("page {page}: no reset"));
        }
        let arrows = spots
            .iter()
            .filter(|a| matches!(a.does, Does::Back(_)))
            .count();
        let want = [0, 3, usize::from(sys::SOUNDS), 0][page];
        if arrows != want {
            bad.push(format!("page {page}: {arrows} arrows"));
        }
        for a in spots {
            let at = ((a.r.l + a.r.r) / 2, (a.r.t + a.r.b) / 2);
            panel::turn_to(page as i32, spots);
            match a.does {
                Does::Set(id) => {
                    let was = on(id);
                    let before = values();
                    panel::press(at.0, at.1, k);
                    pressed += 1;
                    let is = on(id);
                    let turns = matches!(id, 18 | 19 | 80..=83 | 120..=122);
                    let wrong = if turns {
                        is == was
                    } else {
                        !is && !(was && matches!(id, 31..=39 | 100..=108 | 160..=165))
                    };
                    if wrong {
                        bad.push(format!("{id} was {was} and is {is}"));
                    }
                    let moved = values()
                        .iter()
                        .zip(before)
                        .enumerate()
                        // another kind brings its own size with it: the third number of the file
                        .filter(|(i, (a, b))| **a != *b && !(*i == 2 && matches!(id, 40..=47)))
                        .count();
                    if moved > 1 {
                        bad.push(format!("{id} changed {moved} settings"));
                    }
                    if turns {
                        panel::press(at.0, at.1, k);
                    }
                }
                Does::Order(o) => {
                    if panel::press(at.0, at.1, k) != Press::Order(o) {
                        bad.push(format!("order {o} is not given"));
                    }
                    pressed += 1;
                }
                Does::Page(_) => {}
                Does::Back(i) => {
                    move_off();
                    panel::press(at.0, at.1, k);
                    pressed += 1;
                    for (n, a) in slides.iter().enumerate() {
                        let want = if n == i { fresh(n) } else { off(n) };
                        if a.load(Relaxed) != want {
                            bad.push(format!("back {i}: slider {n} is {}", a.load(Relaxed)));
                        }
                    }
                }
                Does::Slide(i) => {
                    let mut got = vec![];
                    for x in [670., 676., 786., 896., 902.] {
                        panel::turn_to(page as i32, spots);
                        panel::press((x * k) as i32, at.1, k);
                        panel::release();
                        got.push(slides[i].load(Relaxed));
                    }
                    println!("slider {i}: {got:?}");
                    move_off();
                    panel::turn_to(page as i32, spots);
                    panel::twice(at.0, at.1, k);
                    pressed += 1;
                    if slides[i].load(Relaxed) != fresh(i) {
                        bad.push(format!("a double click leaves slider {i}"));
                    }
                }
            }
        }
    }
    for (a, v) in slides.iter().zip(kept) {
        a.store(v, Relaxed);
    }
    println!("{pressed} words pressed, wrong: {bad:?}");
}

/// CHECK=1 with --test: what was handed to the system, put together, must be the picture itself
#[derive(Default)]
pub struct Glass {
    seen: Vec<[u8; 4]>,
    wrong: usize,
    handed: u64,
    all: u64,
}
impl Glass {
    /// px: the picture, its lower row first; dirty: the part that was handed over, None for all of it
    pub fn handed(
        &mut self,
        px: &[u8],
        (w, h): (i32, i32),
        dirty: Option<(usize, usize, usize, usize)>,
        taken: bool,
    ) {
        let (w, h) = (w as usize, h as usize);
        if !taken {
            self.wrong += 1;
        }
        if self.seen.len() != w * h {
            self.seen = vec![[0; 4]; w * h];
        }
        let px = px.as_chunks::<4>().0;
        let d = dirty.unwrap_or((0, 0, w, h));
        for y in d.1..d.3 {
            self.seen[y * w + d.0..y * w + d.2]
                .copy_from_slice(&px[(h - 1 - y) * w + d.0..(h - 1 - y) * w + d.2]);
        }
        self.wrong += (0..h)
            .filter(|y| self.seen[y * w..(y + 1) * w] != px[(h - 1 - y) * w..(h - y) * w])
            .count();
        self.handed += ((d.2 - d.0) * (d.3 - d.1)) as u64;
        self.all += (w * h) as u64;
    }
}
impl std::fmt::Display for Glass {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let share = self.handed as f64 / self.all.max(1) as f64 * 100.;
        write!(
            f,
            "check: {} wrong rows, {share:.0}% of the canvas given to the system",
            self.wrong
        )
    }
}

/// bursts of the huntsman at its real pace in numbers: clicks, sweeps of the mouse, the flight of the mode, the hunt
pub fn sprint_bench() {
    {
        let g = sys::card();
        let whole = (1920, 1080);
        let dt = 1. / 60.;
        let k = crate::huntsman::huntsman();
        let want = std::env::var("SEC").unwrap_or_default();
        let sec = |n: &str| want.is_empty() || want == n;
        #[derive(Default)]
        struct Tally {
            bursts: Vec<(f32, f32, f32, f32)>,
            slid: f32,
            far: f32,
            late: i32,
            stops: i32,
            cur: Option<(f32, f32, f32, i32)>,
            was: Vec<(V, f32)>,
            old: V,
            since: i32,
            first: bool,
        }
        let feed = |t: &mut Tally, b: &dyn Animal, k: &crate::beast::Kind| {
            let p = b.probe();
            let body = p.p.flat();
            let v = if t.first {
                (body - t.old).len() * 60.
            } else {
                0.
            };
            t.old = body;
            t.first = true;
            let feet: Vec<(V, f32)> = p.feet.iter().map(|f| (f.0.flat(), f.1)).collect();
            let mut landed = 0;
            if t.was.len() == 8 {
                for i in 0..8 {
                    let up = feet[i].1 < 1.;
                    if !up && t.was[i].1 >= 1. {
                        let d = (feet[i].0 - t.was[i].0).len();
                        t.slid = t.slid.max(d);
                    }
                    if !up && t.was[i].1 < 1. {
                        landed += 1;
                    }
                    let l = &k.legs[i / 2];
                    let hip =
                        body + V(l.root.0, l.root.1 * (1. - 2. * (i % 2) as f32), 0.).turn(p.h);
                    if v > 5. {
                        t.far = t.far.max((feet[i].0 - hip).len() / l.reach);
                    }
                }
            }
            t.since += 1;
            if v > 6. {
                let c = t.cur.get_or_insert((0., 0., 0., 0));
                c.0 = f32::max(c.0, v);
                c.1 += dt;
                c.2 += v * dt;
                c.3 += landed;
            } else if let Some(c) = t.cur.take() {
                if c.1 > 0.04 {
                    t.bursts.push((c.0, c.1, c.2, (c.3 + landed) as f32 / 8.));
                    t.stops += 1;
                    t.since = 0;
                }
            }
            if t.cur.is_none() && t.since > 1 && t.since < 16 && v < 1. && t.was.len() == 8 {
                for i in 0..8 {
                    if feet[i].1 < 1. && t.was[i].1 >= 1. {
                        t.late += 1;
                    }
                }
            }
            t.was = feet;
        };
        let say = |name: &str, t: &Tally, extra: String| {
            let n = t.bursts.len().max(1) as f32;
            let m = |f: &dyn Fn(&(f32, f32, f32, f32)) -> f32| {
                let v: Vec<f32> = t.bursts.iter().map(f).collect();
                let lo = v.iter().cloned().fold(f32::MAX, f32::min);
                let hi = v.iter().cloned().fold(0., f32::max);
                format!(
                    "{:.2}/{:.2}/{:.2}",
                    if v.is_empty() { 0. } else { lo },
                    v.iter().sum::<f32>() / n,
                    hi
                )
            };
            println!("{name}: bursts {}; strides/s {}; lasting {} s; steps a leg {}; a standing foot slid {:.2}; a foot up to {:.2} of its reach from the hip; legs lifted after a halt {:.2} a halt; {extra}", t.bursts.len(), m(&|x| x.0 / 11.), m(&|x| x.1), m(&|x| x.3), t.slid, t.far, t.late as f32 / t.stops.max(1) as f32);
        };
        let fresh = |seed: u64| {
            let mut b = beast(5, seed);
            b.jerky(true);
            let mut s = Stage::new(g.clone(), &*b, 2);
            s.size(1920, 1080, 4, 62.);
            for _ in 0..60 {
                b.stay(true);
                s.step(&mut *b, dt, None);
            }
            (b, s)
        };
        // the living one: a click on it, and the mouse sweeping beside it at so many points a second
        for (name, sweep) in [
            ("click", 0f32),
            ("sweep 1000", 1000.),
            ("sweep 1800", 1800.),
            ("sweep 3500", 3500.),
        ] {
            if !sec("live") {
                continue;
            }
            let mut t = Tally::default();
            let mut fled = 0;
            for n in 0..6u64 {
                let (mut b, mut s) = fresh(5 + n);
                t.was.clear();
                t.first = false;
                t.cur = None;
                let mut m = crate::mind::Mind::new(9 + n);
                m.real = true;
                let c = s.pixel(s.world_of(&*b));
                let mut ran = false;
                for i in 0..60 * 5 {
                    s.camera();
                    let body = s.pixel(s.world_of(&*b));
                    let q = i as f32 * dt * sweep / 150.;
                    let mouse = if sweep > 0. && i < 150 && !ran {
                        (body.0 + 150. * (q % 4. - 2.).abs() - 150., body.1 + 90.)
                    } else {
                        (-999., -999.)
                    };
                    let go = m.step(
                        5,
                        15,
                        0,
                        &mut *b,
                        &mut s,
                        mouse,
                        whole,
                        if sweep == 0. && i == 20 {
                            Some(c)
                        } else {
                            None
                        },
                        dt,
                    );
                    ran |= crate::mind::WANT.load(Relaxed) == 2;
                    s.step(&mut *b, dt, go);
                    feed(&mut t, &*b, &k);
                }
                fled += ran as i32;
            }
            say(name, &t, format!("fled {fled}/6"));
        }
        // the mode in which it runs from the mouse: the mouse stands at this distance
        for near in [6.0f32, 4.6, 3.8, 2.8] {
            if !sec("mode") {
                continue;
            }
            let mut t = Tally::default();
            for n in 0..4u64 {
                let (mut b, mut s) = fresh(5 + n);
                t.was.clear();
                t.first = false;
                t.cur = None;
                let mut m = crate::mode::Mode::default();
                for i in 0..60 * 3 {
                    s.camera();
                    let at = s.world_of(&*b);
                    let mouse = s.pixel(at + V(near * if n % 2 == 0 { 1. } else { -1. }, 0., 0.));
                    let go = m.step(2, &mut *b, &mut s, mouse, whole, None, dt);
                    s.step(&mut *b, dt, if i < 100 { go } else { None });
                    feed(&mut t, &*b, &k);
                }
            }
            say(
                &format!("running-away mode, mouse at {near}"),
                &t,
                String::new(),
            );
        }
        // the hunt
        let mut t = Tally::default();
        let (mut won, mut long, mut through) = (0, 0f32, f32::MAX);
        for n in 0..24u64 {
            if !sec("fly") {
                break;
            }
            let (mut b, mut s) = fresh(5 + n);
            t.was.clear();
            t.first = false;
            t.cur = None;
            let mut f = crate::fly::Fly::new(n * 7919 + 3, whole, true);
            let mut age = 0.;
            while f.does != crate::fly::Does::Gone && age < 120. {
                age += dt;
                s.camera();
                let near = s.pixel(s.world_of(&*b));
                f.step(whole, near, s.unit, (-999., -999.), None, dt);
                let was = f.does;
                let (_, go) = f.hunt(&mut *b, &s, crate::mind::sight(5), false, dt);
                s.step(&mut *b, dt, go);
                feed(&mut t, &*b, &k);
                if !matches!(f.does, crate::fly::Does::Air | crate::fly::Does::Gone) {
                    if let Some(q) = s.world(f.p.0, f.p.1) {
                        if was != crate::fly::Does::Held {
                            through = through.min((q - s.world_of(&*b)).flat().len());
                        }
                    }
                }
                if was != crate::fly::Does::Held && f.does == crate::fly::Does::Held {
                    won += 1;
                    long += age;
                    break;
                }
            }
        }
        if sec("fly") {
            say("fly", &t, format!("caught {won}/24, {:.1} s from its coming to the catch, body nearest to the fly {through:.2}", long / won.max(1) as f32));
        }
    }
}

/// sixteen frames in a row (60 a second) of a fright by a click: the camera goes with the body, the dots stand still on the screen
pub fn sprint_sheet(file: &str) {
    {
        let g = sys::card();
        let dt = 1. / 60.;
        let n = 430usize;
        let (cols, rows) = (4usize, 4usize);
        let (w, h) = (n * cols, n * rows);
        let mut all = vec![128u8; w * h * 3];
        let mut b = beast(5, 7);
        b.jerky(true);
        let mut s = Stage::new(g.clone(), &*b, 2);
        s.size(1920, 1080, 4, 62.);
        for _ in 0..60 {
            b.stay(true);
            s.step(&mut *b, dt, None);
        }
        let mut m = crate::mind::Mind::new(11);
        m.real = true;
        let c = s.pixel(s.world_of(&*b));
        let mut old = s.world_of(&*b);
        let mut k = 0;
        let mut on = false;
        for i in 0..600 {
            s.camera();
            let go = m.step(
                5,
                15,
                0,
                &mut *b,
                &mut s,
                (-999., -999.),
                (1920, 1080),
                if i == 5 { Some(c) } else { None },
                dt,
            );
            s.step(&mut *b, dt, go);
            let p = s.world_of(&*b);
            let v = (p - old).flat().len() / dt;
            old = p;
            if v > 6. {
                on = true;
            }
            if !on && i < 4 {
                continue;
            }
            let at = s.pixel(p);
            s.behind(0.9);
            s.draw(&*b, 4, (0, 0), None);
            let (a, tl) = s.sheet();
            let px = s.pixels();
            let (col, row) = (k % cols, k / cols);
            for y in 0..n {
                for x in 0..n {
                    let (scx, scy) = (
                        at.0 as i32 + (x as i32 - n as i32 / 2) * 2,
                        at.1 as i32 + (y as i32 - n as i32 / 2) * 2,
                    );
                    let (sx, sy) = (scx - s.cell0.0 * s.cw, scy - s.cell0.1 * s.cw * 2);
                    let mut c = [240f32; 3];
                    if sx >= 0 && sy >= 0 && sx < a && sy < tl {
                        let o = (((tl - 1 - sy) * a + sx) * 4) as usize;
                        for j in 0..3 {
                            c[j] = px[o + j] as f32 + 240. * (1. - px[o + 3] as f32 / 255.);
                        }
                    }
                    if scx.rem_euclid(120) < 8 && scy.rem_euclid(120) < 8 {
                        c = [60., 60., 200.];
                    }
                    if x < 2 || y < 2 {
                        c = [128.; 3];
                    }
                    let z = ((h - 1 - (y + row * n)) * w + x + col * n) * 3;
                    for j in 0..3 {
                        all[z + j] = c[j].min(255.) as u8;
                    }
                }
            }
            let pr = b.probe();
            println!(
                "frame {k}: {v:.0} units/s, on the floor {}",
                pr.feet
                    .iter()
                    .map(|f| if f.1 >= 1. { '#' } else { '.' })
                    .collect::<String>()
            );
            k += 1;
            if k == cols * rows {
                break;
            }
        }
        crate::fly::bmp(file, w, h, &all);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_was_handed_over_is_the_picture() {
        let mut g = Glass::default();
        let mut px = [1u8; 2 * 3 * 4];
        g.handed(&px, (2, 3), None, true);
        // the upper row of the window is the last one of the picture
        px[4 * 4] = 2;
        g.handed(&px, (2, 3), Some((0, 0, 1, 1)), true);
        assert_eq!((g.wrong, g.handed, g.all), (0, 7, 12));
        px[0] = 2;
        g.handed(&px, (2, 3), Some((0, 0, 1, 1)), true);
        assert_eq!(g.wrong, 1);
    }
}

/// the kinds in turn, ten rounds, as the menu switches them: one stage for all. The memory must not grow, a picture after
/// coming back must be the first one byte for byte, OpenGL must have nothing to complain of; how long a switch takes
pub fn switches() {
    let g = sys::card();
    let dt = 1. / 60.;
    let errors = |g: &Gl| {
        let mut n = 0;
        while unsafe { (g.GetError)() } != 0 {
            n += 1;
        }
        n
    };
    // thirty frames of the same life on whatever stage it is given
    let live = |s: &mut Stage, b: &mut dyn Animal| {
        s.size(WHOLE.0, WHOLE.1, 4, 62.);
        for _ in 0..30 {
            s.step(b, dt, None);
            s.draw(b, 4, (0, 0), None);
        }
        s.pixels()
    };
    let mut stage = None;
    let mut first: Vec<Vec<u8>> = vec![];
    let (mut wrong, mut bad, mut fresh, mut back) = (0, 0, vec![], vec![]);
    for round in 0..=10 {
        for kind in 0..8 {
            let mut b = beast(kind, 5);
            let from = Instant::now();
            let s = stage_for(&mut stage, &g, kind, &*b);
            let b_: &mut dyn Animal = &mut *b;
            s.size(WHOLE.0, WHOLE.1, 4, 62.);
            s.step(b_, 0., None); // no time passes: the pictures must stay comparable
            let made = from.elapsed().as_secs_f32() * 1000.;
            let mut b = beast(kind, 5);
            s.day = -1.;
            let p = live(s, &mut *b);
            bad += errors(&g);
            if round == 0 {
                first.push(p);
                fresh.push(made);
            } else {
                wrong += (p != first[kind as usize]) as i32;
                back.push(made);
            }
        }
        println!("round {round}: private {:.1} MB", sys::held() / 1048576.);
    }
    // as it was before: a stage for every kind is kept, and a switch is a new size only
    let mut kept: Vec<Stage> = (0..8)
        .map(|k| Stage::new(g.clone(), &*beast(k, 5), 2))
        .collect();
    let mut old = vec![];
    for _ in 0..3 {
        for s in &mut kept {
            let b = beast(0, 5);
            let from = Instant::now();
            s.size(WHOLE.0, WHOLE.1, 4, 62.);
            s.step(&mut *{ b }, dt, None);
            old.push(from.elapsed().as_secs_f32() * 1000.);
        }
    }
    let ms = |v: &mut Vec<f32>| {
        v.sort_by(|a, b| a.total_cmp(b));
        format!("median {:.1}, most {:.1}", v[v.len() / 2], v[v.len() - 1])
    };
    println!("first time, ms: {}", ms(&mut fresh));
    println!("back to a kind, ms: {} (one stage, new fur)", ms(&mut back));
    println!("a kept stage, size only, ms: {}", ms(&mut old));
    println!("pictures not equal to the first: {wrong} of 80, OpenGL errors: {bad}");
    // a stage that is freed for good gives everything back, and what is made after it is not confused by it
    drop(kept);
    drop(stage.take());
    let (mut wrong, mut held) = (0, vec![]);
    for i in 0..30 {
        let kind = i % 8;
        let mut b = beast(kind, 5);
        let mut s = Stage::new(g.clone(), &*b, 2);
        wrong += (live(&mut s, &mut *b) != first[kind as usize]) as i32;
        drop(s);
        if i % 10 == 9 {
            held.push(sys::held() / 1048576.);
        }
    }
    println!("stages made and freed, private MB after 10, 20, 30: {held:.1?}, pictures not equal: {wrong} of 30");
    // one animal goes on living while another kind is chosen and it is chosen again; beside it its twin gets a new stage at that moment
    for kind in 0..8 {
        let (mut a, mut b) = (beast(kind, 7), beast(kind, 7));
        let (mut one, mut two) = (Stage::new(g.clone(), &*a, 2), None);
        let size = |s: &mut Stage| s.size(WHOLE.0, WHOLE.1, 4, 62.);
        size(&mut one);
        size(stage_for(&mut two, &g, kind, &*b));
        let mut differ = vec![];
        for i in 0..240 {
            if i == 120 {
                let other = (kind + 1) % 8;
                size(stage_for(&mut two, &g, other, &*beast(other, 5)));
                size(stage_for(&mut two, &g, kind, &*b));
                one = Stage::new(g.clone(), &*a, 2);
                size(&mut one);
            }
            let s = stage_for(&mut two, &g, kind, &*b);
            one.step(&mut *a, dt, None);
            one.draw(&*a, 4, (0, 0), None);
            s.step(&mut *b, dt, None);
            s.draw(&*b, 4, (0, 0), None);
            if [119, 120, 150, 239].contains(&i) {
                let (x, y) = (one.pixels(), s.pixels());
                differ.push(x.iter().zip(&y).filter(|p| p.0 != p.1).count());
            }
        }
        println!(
            "{}: bytes unlike a new stage, before / at once / 0.5 s / 2 s after: {differ:?}",
            WHO[kind as usize]
        );
    }
    println!("OpenGL errors: {}", errors(&g));
}

/// ten minutes of ordinary life with a mouse that stands, leads, jerks and circles; how much of it a real one patters (see the rule below)
pub fn stutter(_file: &str) {
    let g = sys::card();
    let dt = 1. / 60.;
    let whole = (1920, 1080);
    use crate::fly::Does;
    let unit = small();
    for kind in std::env::var("SKIND")
        .ok()
        .and_then(|x| x.parse().ok())
        .map_or(vec![0, 1, 2, 3, 4, 5], |k: i32| vec![k])
    {
        let mut b = beast(kind, 5);
        b.jerky(true);
        let mut s = Stage::new(g.clone(), &*b, 2);
        s.size(1920, 1080, 4, unit);
        let mut mind = crate::mind::Mind::new(77);
        mind.real = true;
        let mut dice = crate::math::Dice(31);
        let mut q = if kind == 1 || kind == 2 {
            Some(crate::web::Web::new(5, whole, (false, false), 1080., true))
        } else {
            None
        };
        for i in 0..900 {
            b.neat();
            b.nest(q.as_ref().and_then(|q| q.area(&s)));
            s.step(
                &mut *b,
                dt,
                if i == 1 && kind == 2 {
                    Some((230., 190.))
                } else {
                    None
                },
            );
        }
        const N: usize = 600 * 60;
        let mut way = vec![0f32; N];
        let mut yaw = vec![0f32; N];
        let mut turning = vec![false; N];
        let mut label: Vec<String> = Vec::with_capacity(N);
        /* lifts: leg, frame, what commanded it */
        let mut lifts: Vec<(usize, usize, u8)> = vec![];
        let mut lengths: Vec<f32> = vec![];
        let mut old: Vec<V> = (0..8).map(|k| b.limbs()[k * 5 + 4].b).collect();
        let mut at = b.balls()[0].at;
        let mut face = b.face();
        /* a move of a tip: where and when it began, how long the tip has stood since */
        let mut moving: [Option<(V, usize, u8, u8, f32)>; 8] = [None; 8];
        let mut stood = [1f32; 8];
        let mut fly: Option<crate::fly::Fly> = None;
        let mut flies = 0u64;
        let mut mouse = (-999f32, -999f32);
        for i in 0..N {
            let t = i as f32 * dt;
            s.camera();
            let me = s.pixel(s.world_of(&*b));
            let u = unit;
            /* the mouse, by 25 seconds: standing near, led slowly, led at a walk, jerked about, circling close slowly and fast, passing by, away */
            let part = (t / 25.) as usize % 8;
            let in_ = t % 25.;
            if in_ < dt {
                mouse = (me.0 + 4. * u, me.1 - 2. * u);
            }
            match part {
                1 => {
                    mouse = (
                        me.0 + u * (4. - 0.4 * in_.min(12.)) + u * (in_ - 12.).max(0.) * 0.4,
                        me.1 - 2. * u + u * (in_ * 0.9).sin(),
                    );
                }
                2 => {
                    mouse = (
                        me.0 + 5. * u * (in_ * 0.6).cos(),
                        me.1 - 3. * u * (in_ * 0.9).sin(),
                    );
                }
                3 => {
                    if (t / 0.8) as i32 != ((t - dt) / 0.8) as i32 {
                        mouse = (me.0 + u * dice.from(-6., 6.), me.1 + u * dice.from(-4., 4.));
                    }
                }
                4 => {
                    mouse = (
                        me.0 + 4. * u * (in_ * 1.2).cos(),
                        me.1 - 3.2 * u * (in_ * 1.2).sin(),
                    );
                }
                5 => {
                    mouse = (
                        me.0 + 5. * u * (in_ * 3.2).cos(),
                        me.1 - 4. * u * (in_ * 3.2).sin(),
                    );
                }
                6 => {
                    let p = (in_ % 3.) / 0.7;
                    if p < 1. {
                        mouse = (me.0 + u * (-9. + 18. * p), me.1 - 1.5 * u);
                    }
                }
                7 => {
                    mouse = (-999., -999.);
                }
                _ => {}
            }
            /* a jumper follows a moving mouse with its eyes, as in the real loop */
            if kind == 4 && (mouse.0 - me.0).hypot(mouse.1 - me.1) < 900. && part != 0 {
                b.look(s.world(mouse.0, mouse.1));
            }
            /* flies for two spells of each five minutes */
            let spell = t % 300. >= 200. && t % 300. < 270.;
            if spell {
                if fly.as_ref().map_or(true, |f| f.does == Does::Gone) {
                    fly = Some(crate::fly::Fly::new(flies * 7919 + 3, whole, true));
                    flies += 1;
                }
            } else if t % 300. >= 285. {
                fly = None;
            }
            let mut click = [
                (40., (1500., 300.)),
                (90., (60., 1000.)),
                (140., (1880., 60.)),
                (215., (400., 760.)),
                (330., (960., 1060.)),
                (390., (30., 30.)),
                (470., (1300., 800.)),
                (540., (700., 500.)),
            ]
            .iter()
            .find(|c| (t - c.0).abs() < 0.008)
            .map(|c| c.1);
            if let Some(q) = q.as_mut() {
                q.step(
                    mouse,
                    fly.as_ref().map_or(false, |f| f.does == Does::Stuck),
                    dt,
                );
            }
            b.nest(q.as_ref().and_then(|q| q.area(&s)));
            let mut busy = false;
            let mut phase = "";
            let mut go = None;
            /* sleep, washing and a habit, with time to leave them */
            let ev = if (110. ..125.).contains(&t) || (410. ..425.).contains(&t) {
                "sleep"
            } else if (175. ..190.).contains(&t) || (480. ..500.).contains(&t) {
                "own"
            } else {
                ""
            };
            if let Some(q) = q.as_mut() {
                if click.is_some() {
                    q.visit();
                } else {
                    click = q.home(&*b, &s, click, dice.one());
                }
                let (w, to) = q.weave(&mut *b, &s, mouse, dt);
                if w {
                    busy = true;
                    phase = "web";
                    go = to;
                }
            }
            let trap = q
                .as_ref()
                .filter(|q| q.ready())
                .map(|q| (q.heart(), if kind == 2 { 2. } else { 0.7 }));
            if let Some(f) = fly.as_mut() {
                if f.does != Does::Gone {
                    f.step(whole, me, s.unit, mouse, trap, dt);
                    if ev.is_empty() {
                        let (on, to) = f.hunt(
                            &mut *b,
                            &s,
                            crate::mind::sight(kind as usize),
                            kind == 4,
                            dt,
                        );
                        if on {
                            busy = true;
                            go = to;
                            phase = if b.lunging() {
                                "strike"
                            } else if f.does == Does::Held {
                                "eating"
                            } else if f.does == Does::Air {
                                "hunt: fly in the air"
                            } else {
                                "hunt: stalking"
                            };
                        }
                    }
                }
            }
            if ev == "sleep" {
                b.stay(true);
                b.fear(None);
                b.sleep(true);
            } else if ev == "own" {
                b.stay(true);
                b.fear(None);
                b.sleep(false);
                if (t - 175.).abs() < 0.008 || (t - 480.).abs() < 0.008 {
                    b.wash();
                }
                if (t - 184.).abs() < 0.008 || (t - 490.).abs() < 0.008 {
                    b.neat();
                    b.habit();
                }
            } else if !busy {
                mind.busy = false;
                let c = mind.step(
                    kind as usize,
                    15,
                    0,
                    &mut *b,
                    &mut s,
                    mouse,
                    whole,
                    click,
                    dt,
                );
                go = c.or(click);
            }
            s.step(&mut *b, dt, go);
            let (piv, driven, cause) = b.why();
            let p = b.balls()[0].at;
            way[i] = if i > 0 { way[i - 1] } else { 0. } + (p - at).flat().len();
            at = p;
            yaw[i] = if i > 0 { yaw[i - 1] } else { 0. } + around(b.face() - face).abs();
            face = b.face();
            turning[i] = piv;
            let state = b.state();
            let act = state
                .strip_prefix("act ")
                .and_then(|x| x.split(' ').next())
                .and_then(|x| x.parse::<i32>().ok())
                .unwrap_or(-1);
            label.push(if busy {
                phase.to_string()
            } else if !ev.is_empty() {
                if ev == "sleep" {
                    "sleep".into()
                } else if b.washes() || act >= 0 {
                    "washing".into()
                } else {
                    "habit".into()
                }
            } else if b.washes() || act >= 0 {
                "washing".into()
            } else if b.habits() {
                "habit".into()
            } else if driven {
                "watching the mouse".into()
            } else {
                let m = b.mood();
                format!("{} (mind {})", m.split(' ').next().unwrap(), mind.how())
            });
            for k in 0..8 {
                let tip = b.limbs()[k * 5 + 4].b;
                let v = (tip - old[k]).len() / dt;
                if v > 0.25 {
                    if moving[k].is_none() && stood[k] >= 0.03 {
                        moving[k] = Some((old[k], i, cause[k], b.why().2[k], 0.));
                    }
                    stood[k] = 0.;
                } else {
                    stood[k] += dt;
                    if stood[k] >= 0.03 {
                        if let Some((from, start, c, _, _)) = moving[k].take() {
                            /* a step goes from floor to floor: raising a leg, lowering it after a threat and waving it are gestures; the feeling pair of a harvestman only feels */
                            let floor = kind == 2 || from.2 < 0.2 && tip.2 < 0.2;
                            if floor
                                && !(kind == 2
                                    && (label[start.min(label.len() - 1)] == "washing"
                                        || label[start.min(label.len() - 1)] == "habit"))
                                && (tip - from).len() > 0.05
                                && !(kind == 3 && k / 2 == 1)
                            {
                                lifts.push((k, start, c));
                                if start > 30 && (way[i] - way[start - 30]) > 0.75 {
                                    lengths.push((tip - from).flat().len());
                                }
                            }
                        }
                    }
                }
                old[k] = tip;
            }
        }
        lengths.sort_by(|a, b| a.total_cmp(b));
        let usual = lengths
            .get(lengths.len() / 2)
            .copied()
            .unwrap_or(0.45 * 1.5);
        /* one measure for every build, or the figures cannot be set side by side: the usual step as it was when this was written */
        let _ = usual;
        let usual: f32 = if unit < 40. {
            [1.10, 1.37, 3.97, 2.13, 0.87, 1.6]
        } else {
            [1.25, 1.15, 1.98, 1.45, 0.87, 1.6]
        }[kind as usize];
        if std::env::var("PIVOTS").is_ok() {
            let mut h = [0usize; 8];
            let mut i = 0;
            while i < N {
                if turning[i] {
                    let a = i;
                    while i < N && turning[i] {
                        i += 1;
                    }
                    h[((i - a) / 6).min(7)] += 1;
                } else {
                    i += 1;
                }
            }
            println!("  turns by length, in steps of 0.1 s: {h:?}");
        }
        /* turns on the spot: each may take 0.45 s and no sooner than 0.6 s after the one before; its steps are not counted then */
        let mut free = vec![false; N];
        let mut last = -99f32;
        let mut i = 0;
        while i < N {
            if turning[i] {
                let a = i;
                while i < N && turning[i] {
                    i += 1;
                }
                let ok = (i - a) as f32 * dt <= 0.45 && a as f32 * dt - last >= 0.6;
                last = a as f32 * dt;
                if ok {
                    for j in a..(i + 6).min(N) {
                        free[j] = true;
                    }
                }
            } else {
                i += 1;
            }
        }
        /* a harvestman that is wound up by a mouse going round it is meant to spin without a stop */
        let mut spun = [[0f32; 2]; 2];
        for i in 1..N {
            let part = (i / (25 * 60)) % 8;
            if (part == 4 || part == 5) && label[i] == "watching the mouse" {
                spun[part - 4][0] += yaw[i] - yaw[i - 1];
                spun[part - 4][1] += dt;
                if kind == 3 && part == 5 {
                    free[i] = true;
                }
            }
        }
        lifts.sort_by_key(|x| x.1);
        let mut bad = vec![0u8; N];
        let mut who = vec![0u8; N];
        let mut spin = vec![false; N];
        for k in 0..8 {
            let mine: Vec<(usize, u8)> = lifts
                .iter()
                .filter(|x| x.0 == k && !free[x.1])
                .map(|x| (x.1, x.2))
                .collect();
            for n in 2..mine.len() {
                let (a, z) = (mine[n - 2].0, mine[n].0);
                if (z - a) as f32 * dt > 0.7 {
                    continue;
                }
                let from = z.saturating_sub(42);
                let count = mine[..=n].iter().filter(|x| x.0 >= from).count() as f32;
                if way[z] - way[from] < 0.6 * usual * count {
                    for j in a..=z {
                        bad[j] = 1;
                        who[j] = mine[n].1;
                        if yaw[z] - yaw[from] > 0.3 {
                            spin[j] = true;
                        }
                    }
                }
            }
        }
        const WHY: [&str; 10] = [
            "pose",
            "run: first step",
            "run: a leg lagged",
            "run: on the beat",
            "run: evening up",
            "run: a batch (plan)",
            "pivot",
            "slow wave",
            "a limb's stroke (Stroke)",
            "?",
        ];
        let mut by: std::collections::HashMap<String, f32> = Default::default();
        let mut total = 0.;
        let mut turns = 0.;
        let mut parts = [0f32; 8];
        for i in 0..N {
            if bad[i] > 0 {
                total += dt;
                if spin[i] {
                    turns += dt;
                }
                parts[(i / (25 * 60)) % 8] += dt;
                *by.entry(format!(
                    "{} <- {}{}",
                    label[i],
                    WHY[who[i] as usize],
                    if spin[i] { ", in a turn" } else { "" }
                ))
                .or_default() += dt;
            }
        }
        println!(
            "  turning after a circling mouse, rad/s: slow {:.2} ({:.0} s), fast {:.2} ({:.0} s)",
            spun[0][0] / spun[0][1].max(0.1),
            spun[0][1],
            spun[1][0] / spun[1][1].max(0.1),
            spun[1][1]
        );
        let mut by: Vec<_> = by.into_iter().collect();
        by.sort_by(|a, b| b.1.total_cmp(&a.1));
        println!("{} {}: PATTERS {total:.1} s of 600 (turning {turns:.1} of them); usual step {usual:.2}, lifts {}, flies {flies}; by the mouse (stands, slow, walk, jerks, circles slowly, circles fast, passes, none) {parts:.1?}", WHO[kind as usize], unit, lifts.len());
        for (n, v) in by.iter().take(10) {
            if *v >= 0.15 {
                println!("    {v:5.1}  {n}");
            }
        }
    }
}

/// a search for breakage near the edges of the screen: --edge <seeds a..b> <strip.bmp|-> <kind> <out>
pub mod edge {
    use crate::beast::*;
    use crate::math::*;
    use crate::stage::Stage;

    const WHOLE: (i32, i32) = (1920, 1080);
    const SPOTS: [(f32, f32); 8] = [
        (4., 540.),
        (1915., 540.),
        (960., 4.),
        (960., 1075.),
        (4., 4.),
        (1915., 4.),
        (4., 1075.),
        (1915., 1075.),
    ];
    const WHAT: [&str; 11] = [
        "NaN",
        "a bone is stretched",
        "a leg does not reach its foot",
        "a joint under the floor",
        "the middle is off the screen",
        "shakes back and forth",
        "a leap hangs",
        "a dance in a leap",
        "the angle jumps",
        "stands with a leg in the air",
        "pushed out of its room",
    ];

    struct Case {
        what: usize,
        seed: u64,
        from: usize,
        to: usize,
        worst: f32,
        note: String,
        border: f32,
    }

    /// runs one life; `seen` gets every frame
    fn life(
        kind: i32,
        seed: u64,
        frames: usize,
        s: &mut Stage,
        b: &mut dyn Animal,
        mut seen: impl FnMut(usize, &mut Stage, &mut dyn Animal, &str),
    ) {
        let real = std::env::var("JERKS").is_ok();
        b.jerky(real);
        s.size(WHOLE.0, WHOLE.1, 4, 70. * 62. / 80.);
        if let Some(u) = std::env::var("UNIT").ok().and_then(|x| x.parse().ok()) {
            s.size(WHOLE.0, WHOLE.1, 4, u);
        }
        let own = 5;
        let mut m = crate::mind::Mind::new(seed * 7919 + 11);
        m.real = real;
        let mut debut = crate::debut::Debut::new(seed * 31 + 5, false);
        let mut d = Dice(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        for _ in 0..8 {
            d.one();
        }
        let dt = 1. / 60.;
        let mut mouse = (960f32, 540f32);
        let (mut to, mut wait, mut still) = (mouse, 0f32, 0f32);
        let mut fly: Option<crate::fly::Fly> = None;
        let mut next = 30.;
        let mut noticed = mouse;
        let mut flies = 0;
        for i in 0..frames {
            let now = i as f32 * dt;
            let spot = SPOTS[((now / 37.) as usize + seed as usize) % 8];
            wait -= dt;
            let mut click = None;
            if wait <= 0. {
                wait = d.from(0.4, 3.);
                still = if d.one() < 0.35 { d.from(1., 8.) } else { 0. };
                let far = if d.one() < 0.15 { 700. } else { 90. };
                to = (
                    (spot.0 + d.from(-far, far)).clamp(1., 1919.),
                    (spot.1 + d.from(-far, far)).clamp(1., 1079.),
                );
                if d.one() < 0.12 {
                    click = Some(to);
                }
            }
            if still > 0. {
                still -= dt;
            } else {
                mouse = (
                    mouse.0 + (to.0 - mouse.0) * 0.06,
                    mouse.1 + (to.1 - mouse.1) * 0.06,
                );
            }
            let c = crate::debut::Scene {
                kind: kind as usize,
                may: 15,
                own,
                mouse,
                whole: WHOLE,
                click,
                web: false,
                ready: false,
                fly: fly.is_some(),
                chase: false,
                flies: true,
            };
            let cue = debut.cue(b, s, &mut m, &c, dt);
            let mut go = m.step(kind as usize, 15, own, b, s, mouse, WHOLE, click, dt);
            if fly.is_none() && (cue.fly || now > next) {
                flies += 1;
                fly = Some(crate::fly::Fly::new(seed * 1000 + flies, WHOLE, false));
            }
            if kind == 4 {
                let at = fly
                    .as_ref()
                    .filter(|f| {
                        f.does != crate::fly::Does::Gone && f.does != crate::fly::Does::Held
                    })
                    .map(|f| f.p);
                let moved = (mouse.0 - noticed.0).hypot(mouse.1 - noticed.1) > 14.;
                if moved {
                    noticed = mouse;
                }
                if let Some(p) = at.or(if moved { Some(mouse) } else { None }) {
                    let w = s.world(p.0, p.1);
                    b.look(w);
                }
            }
            let mut chase = false;
            let mut gone = false;
            if let Some(f) = &mut fly {
                s.camera();
                let near = s.pixel(s.world_of(b));
                f.step(WHOLE, near, s.unit, mouse, None, dt);
                if !matches!(
                    crate::mind::WANT.load(std::sync::atomic::Ordering::Relaxed),
                    2 | 3 | 8
                ) {
                    let (busy, g) = f.hunt(b, s, crate::mind::sight(kind as usize), kind == 4, dt);
                    if busy {
                        chase = true;
                        go = g;
                    }
                } else {
                    f.carry(b, s, m.startled(), s.speed < 0.3, dt);
                }
                if f.does == crate::fly::Does::Gone {
                    gone = true;
                    if f.eaten >= 1. {
                        b.wash();
                        m.hunger = 0.;
                        m.full = 25.;
                    }
                }
            }
            if gone {
                fly = None;
                next = now + d.from(40., 160.);
            }
            m.busy = chase;
            if !chase {
                if cue.go.is_some() {
                    go = cue.go;
                }
                if let Some(k) = cue.rush {
                    b.rush(k);
                }
            }
            s.step(b, dt, go);
            let doing = format!(
                "{} {}{}",
                b.mood(),
                if chase { "hunt " } else { "" },
                if fly.is_some() { "fly" } else { "" }
            );
            seen(i, s, b, &doing);
        }
    }

    pub fn run(seeds: &str, strip: &str, kind: &str, _o: &str) {
        {
            std::panic::set_hook(Box::new(|e| eprintln!("{e}")));
            let g = crate::sys::card();
            let kind: i32 = kind.parse().unwrap_or(4);
            let (a, z) = seeds
                .split_once("..")
                .map(|(a, z)| (a.parse().unwrap(), z.parse().unwrap()))
                .unwrap_or((0u64, 6));
            let minutes: f32 = std::env::var("MIN")
                .ok()
                .and_then(|x| x.parse().ok())
                .unwrap_or(30.);
            let frames = (minutes * 3600.) as usize;
            let mut all: Vec<Case> = vec![];
            let mut dances = (0, 0);
            for seed in a..z {
                let mut b = crate::desk::beast(kind, seed + 3);
                let mut s = Stage::new(g.clone(), &*b, 2);
                let mut len0: Vec<f32> = vec![];
                let mut was = Probe::default();
                let mut path: std::collections::VecDeque<(V, f32)> = Default::default();
                let (mut jump, mut stands, mut pushed) = (0f32, 0f32, 0f32);
                let mut dancing = false;
                life(kind, seed, frames, &mut s, &mut *b, |i, s, b, doing| {
                    let q = b.probe();
                    let l = b.limbs();
                    let body = s.world_of(b);
                    let at = s.pixel(body);
                    let border = at.0.min(at.1).min(1920. - at.0).min(1080. - at.1);
                    let mut hit = |what: usize, worst: f32, extra: String| {
                        match all.iter_mut().rev().take(40).find(|c| c.what == what && c.seed == seed && i < c.to + 30) { Some(c) => { c.to = i; if worst > c.worst { c.worst = worst; } } None => all.push(Case { what, seed, from: i, to: i, worst, border, note: format!("{doing} hop {:.2} dash {} meme {} act {:.2}, at {:.0},{:.0} {extra}", q.hop, q.dash as i32, q.meme, q.act, at.0, at.1) }) }
                    };
                    let n = 40.min(l.len());
                    if l.iter()
                        .take(n)
                        .any(|x| !(x.a.0 + x.a.1 + x.a.2 + x.b.0 + x.b.1 + x.b.2).is_finite())
                        || !(body.0 + body.1 + q.h).is_finite()
                    {
                        hit(0, 1., String::new());
                    }
                    if i == 30 {
                        len0 = (0..n).map(|k| (l[k].b - l[k].a).len()).collect();
                    }
                    for k in 0..len0.len() {
                        let d = (l[k].b - l[k].a).len() - len0[k];
                        if d > 0.15 * len0[k] + 0.04 {
                            hit(1, d, format!("leg {} link {}", k / 5, k % 5));
                        }
                    }
                    let near = border < 160.;
                    let grounded = q.hop == 0. && !q.dash && q.act < 0.02;
                    if n == 40 {
                        for leg in 0..8 {
                            let tip = l[leg * 5 + 4].b;
                            let (foot, u, held) = q.feet[leg];
                            if grounded && !held && u >= 1. {
                                let miss = (V(tip.0, tip.1, 0.) - V(foot.0, foot.1, 0.)).len();
                                if miss > 0.45 {
                                    hit(2, miss, format!("leg {leg}"));
                                }
                            }
                            let low = (0..5).map(|k| l[leg * 5 + k].b.2).fold(9f32, f32::min);
                            if low < -0.08 && q.act < 0.02 {
                                hit(3, -low, format!("leg {leg}"));
                            }
                            if stands > 0.7 && !held && grounded && tip.2 > 0.25 {
                                hit(9, tip.2, format!("leg {leg} u {u:.2}"));
                            }
                        }
                    }
                    if at.0 < 0. || at.1 < 0. || at.0 > 1920. || at.1 > 1080. {
                        hit(4, -border, String::new());
                    }
                    let moved = (q.p - was.p).len();
                    let turned = around(q.h - was.h).abs();
                    if moved < 0.004 && turned < 0.004 && grounded {
                        stands += 1. / 60.;
                    } else {
                        stands = 0.;
                    }
                    path.push_back((q.p - was.p, around(q.h - was.h)));
                    if path.len() > 36 {
                        path.pop_front();
                    }
                    if path.len() == 36 && near && i > 60 {
                        let (mut back, mut last, mut run, mut swing, mut lh, mut turns) =
                            (0, V(0., 0., 0.), 0f32, 0, 0f32, 0f32);
                        for (d, h) in &path {
                            if d.len() > 0.006 {
                                if d.dot(last) < 0. {
                                    back += 1;
                                }
                                last = *d;
                                run += d.len();
                            }
                            if h.abs() > 0.008 {
                                if h * lh < 0. {
                                    swing += 1;
                                }
                                lh = *h;
                                turns += h.abs();
                            }
                        }
                        if back >= 5 && run > 0.15 {
                            hit(5, run, format!("turns of the way {back}, path {run:.2}"));
                        }
                        if swing >= 5 && turns > 0.4 {
                            hit(
                                5,
                                turns,
                                format!("swings of the angle {swing}, {turns:.2} rad in all"),
                            );
                        }
                    }
                    if q.hop > 0. {
                        jump += 1. / 60.;
                    } else {
                        jump = 0.;
                    }
                    if jump > 0.9 {
                        hit(6, jump, String::new());
                    }
                    let on = q.act > 0.15;
                    if on && !dancing {
                        dances.0 += 1;
                        if near {
                            dances.1 += 1;
                        }
                    }
                    dancing = on;
                    if on && (q.hop > 0. || q.dash) && near {
                        hit(7, q.act, String::new());
                    }
                    if i > 60 && turned > 0.35 {
                        hit(
                            8,
                            turned,
                            format!("by {:.0} deg a frame", turned.to_degrees()),
                        );
                    }
                    let out = q.outside.len();
                    if out > 0.25 {
                        pushed += 1. / 60.;
                    } else {
                        pushed = 0.;
                    }
                    if pushed > 0.5 {
                        hit(10, out, format!("by {out:.2}"));
                    }
                    if let Ok(x) = std::env::var("DUMP") {
                        let v: Vec<f32> = x.split(',').filter_map(|x| x.parse().ok()).collect();
                        let t = i as f32 / 60.;
                        if seed as f32 == v[0] && t >= v[1] && t < v[2] && i % v[3] as usize == 0 {
                            println!("{t:.2} p {:.2},{:.2} h {:.2} v {:.2} out {:.2},{:.2} hop {:.2} px {:.0},{:.0} {doing} {}", q.p.0, q.p.1, q.h, q.v, q.outside.0, q.outside.1, q.hop, at.0, at.1, b.state());
                        }
                    }
                    was = q;
                });
            }
            let name = |c: &Case| {
                format!(
                    "seed {} {:.1} s (lasts {:.2} s), {:.0} px from the edge, strength {:.2}: {}",
                    c.seed,
                    c.from as f32 / 60.,
                    (c.to - c.from + 1) as f32 / 60.,
                    c.border,
                    c.worst,
                    c.note
                )
            };
            println!(
                "kind {kind} {}: dances and poses {}, at the edge {}",
                if std::env::var("JERKS").is_ok() {
                    "real"
                } else {
                    "cartoon"
                },
                dances.0,
                dances.1
            );
            for w in 0..WHAT.len() {
                let v: Vec<&Case> = all.iter().filter(|c| c.what == w).collect();
                if v.is_empty() {
                    continue;
                }
                let near = v.iter().filter(|c| c.border < 160.).count();
                println!("== {}: {} cases, {near} at the edge", WHAT[w], v.len());
                let mut v = v;
                v.sort_by(|a, b| {
                    (b.to - b.from)
                        .cmp(&(a.to - a.from))
                        .then(b.worst.total_cmp(&a.worst))
                });
                for c in v.iter().take(
                    std::env::var("SHOW")
                        .ok()
                        .and_then(|x| x.parse().ok())
                        .unwrap_or(4),
                ) {
                    println!("  {}", name(c));
                }
            }
            if strip != "-" {
                // the frames of one place: PICK = seed,second
                let pick = std::env::var("PICK").unwrap_or_default();
                let v: Vec<f32> = pick.split(',').filter_map(|x| x.parse().ok()).collect();
                if v.len() < 2 {
                    return;
                }
                let (seed, start) = (v[0] as u64, (v[1] * 60.) as usize);
                let step = v.get(2).map_or(5, |x| *x as usize);
                let n = 300usize;
                let (w, h) = (n * 4, n * 3);
                let mut pic = vec![0u8; w * h * 3];
                let mut b = crate::desk::beast(kind, seed + 3);
                let mut s = Stage::new(g.clone(), &*b, 2);
                let mut centre = (0f32, 0f32);
                let mut k = 0;
                life(
                    kind,
                    seed,
                    start + 12 * step,
                    &mut s,
                    &mut *b,
                    |i, s, b, _| {
                        if i < start || (i - start) % step != 0 || k >= 12 {
                            return;
                        }
                        if k == 0 {
                            let p = s.pixel(s.world_of(b));
                            centre = (
                                p.0.clamp(n as f32 / 2. - 40., 1960. - n as f32 / 2.),
                                p.1.clamp(n as f32 / 2. - 40., 1120. - n as f32 / 2.),
                            );
                        }
                        s.behind(0.9);
                        s.draw(b, 4, (0, 0), None);
                        let (a, t) = s.sheet();
                        let px = s.pixels();
                        for y in 0..n {
                            for x in 0..n {
                                let (gx, gy) = (
                                    centre.0 as i32 - n as i32 / 2 + x as i32,
                                    centre.1 as i32 - n as i32 / 2 + y as i32,
                                );
                                let inside = gx >= 0 && gy >= 0 && gx < 1920 && gy < 1080;
                                let bg = if !inside {
                                    90f32
                                } else if gx % 40 == 0 || gy % 40 == 0 {
                                    170.
                                } else {
                                    235.
                                };
                                let mut p = [bg; 3];
                                let (sx, sy) = (
                                    gx - s.cell0.0 * s.cw as i32,
                                    gy - s.cell0.1 * s.cw as i32 * 2,
                                );
                                if inside && sx >= 0 && sy >= 0 && sx < a && sy < t {
                                    let o = (((t - 1 - sy) * a + sx) * 4) as usize;
                                    for j in 0..3 {
                                        p[j] =
                                            px[o + j] as f32 + bg * (1. - px[o + 3] as f32 / 255.);
                                    }
                                }
                                if x < 2 || y < 2 {
                                    p = [0.; 3];
                                }
                                let z = ((h - 1 - (y + k / 4 * n)) * w + x + k % 4 * n) * 3;
                                for j in 0..3 {
                                    pic[z + j] = p[j].min(255.) as u8;
                                }
                            }
                        }
                        k += 1;
                    },
                );
                crate::fly::bmp(strip, w, h, &pic);
            }
        }
    }
}

/// the short film of a hunt: --promo <sound.wav> <seed>. Frames of 1280x720 go to stdout at 60 a second, BGRA over nothing, the upper row
/// first (tools/hunt.py puts them on a drawn desktop); the digital sound of the same events goes to the wav. KIND: 0 the tarantula, 4 the
/// jumper, 5 the huntsman. PROBE=1: no frames, only how the seed goes
pub fn promo(sound: &str, seed: &str) {
    use crate::fly::{Does, Fly};
    use std::io::Write;
    const W: usize = 1280;
    const H: usize = 720;
    let whole = (W as i32, H as i32);
    let dt = 1. / 60.;
    let g = sys::card();
    let seed: u64 = seed.parse().unwrap_or(1);
    let probe = has("PROBE");
    let kind = std::env::var("KIND")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(4);
    let mut b = beast(kind, 5);
    b.jerky(true);
    let mut s = Stage::new(g, &*b, 2);
    s.size(W as i32, H as i32, 4, small());
    s.behind(0.9);
    for _ in 0..60 {
        s.step(&mut *b, dt, None);
    }
    let mut f = Fly::new(seed * 7919 + 3, whole, true);
    let style = crate::sound::Style::Digital;
    let mut ears = crate::audio::Ears::new(style, true);
    let mut mixer = crate::sound::Mixer::new(style, 0.9);
    let (mut cmds, mut track) = (vec![], Vec::<f32>::new());
    let mut out = std::io::stdout().lock();
    let mut frame = vec![0u8; W * H * 4];
    let mut bug = vec![0u8; crate::fly::SIZE * crate::fly::SIZE * 4];
    let (mut caught, mut end) = (0, 60 * 14);
    // how near the edge of the picture the spider has been, how much of the time the fly was on it, how far the spider went before the strike
    let (mut last, mut gone) = (None::<(f32, f32)>, 0.);
    let (mut margin, mut seen, mut lunged) = (i32::MAX, 0, false);
    let mut i = 0;
    while i < end {
        s.camera();
        let near = s.pixel(s.world_of(&*b));
        // the film opens on the spider alone
        let come_yet = i >= 45;
        if come_yet {
            f.step(whole, near, s.unit, (-999., -999.), None, dt);
        }
        let go = if !come_yet {
            None
        } else {
            f.hunt(
                &mut *b,
                &s,
                crate::mind::sight(kind as usize),
                kind == 4,
                dt,
            )
            .1
        };
        s.step(&mut *b, dt, go);
        if probe && !lunged && b.lunging() && caught == 0 {
            lunged = true;
            let me = s.pixel(s.world_of(&*b));
            println!(
                "lunge {i} from {:.1} units after {gone:.1} of going, at {:.1} s",
                (me.0 - f.p.0).hypot(me.1 - f.p.1) / s.unit,
                i as f32 * dt
            );
        }
        if caught == 0 && f.does == Does::Held {
            caught = i;
            let me = s.pixel(s.world_of(&*b));
            if probe {
                println!(
                    "grab {i} {:.0} {:.0}",
                    (me.0 + f.p.0) / 2.,
                    (me.1 + f.p.1) / 2.
                );
            }
            end = i + 100;
        }
        if caught == 0 && come_yet && f.p.0 > 0. && f.p.0 < W as f32 {
            seen += (f.p.1 > 30. && f.p.1 < H as f32 - 30.) as i32;
        }

        let world = crate::audio::World {
            kind,
            b: &*b,
            s: &s,
            fly: Some(&f),
            web: None,
            whole,
            flees: false,
            asleep: false,
        };
        ears.hear(&world, dt, &mut cmds);
        for c in cmds.drain(..) {
            crate::audio::obey(&mut mixer, c);
        }
        let mut part = [0f32; 1470];
        mixer.mix(&mut part);
        track.extend(part.map(|x| x.clamp(-1., 1.)));

        s.draw(&*b, 4, (0, 0), None);
        let (px, (a, t)) = (s.pixels(), s.sheet());
        let at = (s.cell0.0 * s.cw, s.cell0.1 * s.cw * 2);
        // the body and legs, not the faint letters left behind on a jump
        for (n, q) in px.chunks_exact(4).enumerate() {
            if q[3] > 200 {
                let x = at.0 + n as i32 % a;
                let y = at.1 + t - 1 - n as i32 / a;
                margin = margin.min(x).min(y).min(W as i32 - x).min(H as i32 - y);
            }
        }
        let me = s.pixel(s.world_of(&*b));
        if let Some(p) = last.filter(|_| !lunged) {
            gone += (me.0 - p.0).hypot(me.1 - p.1) / s.unit;
        }
        last = Some(me);
        if !probe {
            frame.fill(0);
            let mut put = |px: &[u8], (a, b): (i32, i32), (x0, y0): (i32, i32), flip: bool| {
                for y in 0..b {
                    let sy = y0 + y;
                    if sy < 0 || sy >= H as i32 {
                        continue;
                    }
                    let row = (if flip { b - 1 - y } else { y }) * a;
                    for x in 0..a {
                        let sx = x0 + x;
                        if sx < 0 || sx >= W as i32 {
                            continue;
                        }
                        let o = ((row + x) * 4) as usize;
                        let z = (sy as usize * W + sx as usize) * 4;
                        let keep = 255 - px[o + 3] as u32;
                        for c in 0..4 {
                            frame[z + c] = (px[o + c] as u32 + frame[z + c] as u32 * keep / 255)
                                .min(255) as u8;
                        }
                    }
                }
            };
            put(&px, (a, t), at, true);
            if f.does != Does::Gone {
                bug.fill(0);
                // on the light desktop and next to so big a spider the fly is drawn larger than it is
                let at = f.draw(s.unit * 1.7, &mut bug);
                let side = crate::fly::SIZE as i32;
                put(&bug, (side, side), at, false);
            }
            if out.write_all(&frame).is_err() {
                return;
            }
        }
        i += 1;
    }
    if probe {
        println!(
            "seed {seed}: caught at {:.1} s, missed {}, the film {:.1} s, the fly in sight {:.0}%, from the edge {margin} px",
            caught as f32 * dt,
            f.misses,
            end as f32 * dt,
            seen as f32 * 100. / (caught - 45).max(1) as f32
        );
    } else {
        crate::audio::wav(sound, &track, 2).unwrap();
    }
}

/// for the check: how far the fly's middle is from the drawn fangs, in lengths of the fly, as both are on the screen at one moment
fn gap(f: &crate::fly::Fly, b: &dyn Animal, s: &Stage) -> f32 {
    let Some(j) = b.jaws() else { return 0. };
    let at = s.pixel(s.laid(j));
    (at.0 - f.p.0).hypot(at.1 - f.p.1) / (36.5 * (s.unit / 62.).clamp(0.4, 1.5))
}

/// one row of the sheet: the spider on a light wall with the fly, both of one moment; the file grows row by row
fn portrait(s: &mut Stage, f: &crate::fly::Fly, file: &str, row: usize) {
    let n = 240i32;
    let (a, th) = s.sheet();
    let px = s.pixels();
    let mut fly = vec![0u8; crate::fly::SIZE * crate::fly::SIZE * 4];
    let at = f.draw(s.unit, &mut fly);
    let mut tile: Vec<u8> = (0..n * n).flat_map(|_| [205u8, 208, 212, 255]).collect();
    let (x0, y0) = (f.p.0 as i32 - n / 2, f.p.1 as i32 - n / 2);
    let mut lay = |src: &[u8], w: i32, h: i32, from: (i32, i32), up: bool| {
        for y in 0..n {
            for x in 0..n {
                let (u, v) = (x + x0 - from.0, y + y0 - from.1);
                if u < 0 || v < 0 || u >= w || v >= h {
                    continue;
                }
                let o = (((if up { h - 1 - v } else { v }) * w + u) * 4) as usize;
                let z = ((y * n + x) * 4) as usize;
                for k in 0..3 {
                    tile[z + k] = (src[o + k] as u32
                        + tile[z + k] as u32 * (255 - src[o + 3] as u32) / 255)
                        .min(255) as u8;
                }
            }
        }
    };
    lay(&px, a, th, (s.cell0.0 * s.cw, s.cell0.1 * s.cw * 2), true);
    let side = crate::fly::SIZE as i32;
    lay(&fly, side, side, at, false);
    let mut all = if row == 0 {
        Vec::new()
    } else {
        std::fs::read(file).unwrap_or_default()
    };
    all.extend(tile);
    std::fs::write(file, all).unwrap();
}
