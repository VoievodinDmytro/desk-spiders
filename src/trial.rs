use crate::{
    desk::{beast, WHO},
    keep::*,
    lang::{LANG, LANGS},
    math::*,
    stage::Stage,
    sys,
};
use std::{sync::atomic::Ordering::Relaxed, time::Instant};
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
    let (w, h) = (1920, 1080);
    let mut b = beast(kind, 77);
    let mut s = Stage::new(g, &*b, if over { 2 } else { 1 });
    s.skin = std::env::var("SKIN")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(0);
    if !over {
        b.rush(0.);
    }
    if over {
        s.size(w, h, 4, 62.);
    } else {
        s.size(w, h, 5, 0.);
    }
    b.jerky(std::env::var("JERKS").is_ok());
    b.dance(std::env::var("DANCE").is_ok());
    b.meme(
        std::env::var("MEME")
            .ok()
            .and_then(|x| x.parse().ok())
            .unwrap_or(0),
    );
    b.sleep(std::env::var("SLEEP").is_ok());
    let n = (secs * 60.) as i32;
    let torn: f32 = std::env::var("TORN")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(0.);
    for i in 0..=n {
        let c = clicks
            .iter()
            .find(|c| (c.0 * 60.) as i32 == i)
            .map(|c| (c.1 * w as f32, c.2 * h as f32));
        s.step(&mut *b, 1. / 60., c);
        if i > n - 60 && (n - i) % 2 == 0 {
            if over {
                s.behind(0.9);
                s.torn = torn;
            }
            s.draw(&*b, BACK.load(Relaxed), (0, 0), None);
        }
    }
    let (a, t) = s.sheet();
    let mut p = vec![0u8; (a * t * 4) as usize];
    s.pixels(p.as_mut_ptr());
    if over {
        for y in 0..t {
            for x in 0..a {
                let q = &mut p[((y * a + x) * 4) as usize..][..4];
                let wall = if x < a / 2 {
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
    let (w, h) = (1920, 1080);
    let mut b = beast(kind, seed);
    let mut s = Stage::new(g, &*b, 2);
    s.skin = skin;
    b.jerky(std::env::var("JERKS").is_ok());
    s.size(w, h, 4, 62.);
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
            let mut p = vec![0u8; (a * t * 4) as usize];
            s.pixels(p.as_mut_ptr());
            for v in [s.cell0.0 * s.cw, s.cell0.1 * s.cw * 2, a, t] {
                out.write_all(&v.to_le_bytes()).unwrap();
            }
            if out.write_all(&p).is_err() {
                return;
            }
        }
    }
}

/// from a dark wall to a light one at 30 frames a second: how much of the body shows, and the biggest step between two frames
pub fn fade() {
    let g = sys::card();
    let mut b = beast(0, 5);
    let mut s = Stage::new(g, &*b, 2);
    s.size(1920, 1080, 4, 62.);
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
    let whole = (1920, 1080);
    for still in [false, true] {
        for kind in if still {
            [0, 1, 3].iter()
        } else {
            [0, 1, 2, 3].iter()
        } {
            let kind = *kind;
            for mode in 0..if kind == 3 { 1 } else { 4 } {
                let mut b = beast(kind, 5);
                let mut s = Stage::new(g.clone(), &*b, 2);
                s.size(whole.0, whole.1, 4, 62.);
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
                        whole,
                        None,
                        1. / 32.,
                    );
                    s.step(&mut *b, 1. / 32., c);
                    if i % 64 == 63 {
                        let d = (s.world(mouse.0, mouse.1).unwrap() - s.world_of(&*b))
                            .flat()
                            .len();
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
    let whole = (1920, 1080);
    for kind in 0..2 {
        let mut b = beast(kind, 5);
        let mut s = Stage::new(g.clone(), &*b, 2);
        s.size(whole.0, whole.1, 4, 62.);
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
            let c = m.step(2, &mut *b, &mut s, mouse, whole, None, 1. / 32.);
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
    let whole = (1920, 1080);
    for kind in [0, 1, 3, 4] {
        let mut line = String::new();
        for mode in 0..18 {
            let mut b = beast(kind, 5);
            let mut s = Stage::new(g.clone(), &*b, 2);
            s.size(whole.0, whole.1, 4, 62.);
            b.jerky(std::env::var("JERKS").is_ok());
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
                    whole,
                    if i == 32 { Some(q) } else { None },
                    1. / 32.,
                );
                s.step(&mut *b, 1. / 32., c);
                last = (s.world(q.0, q.1).unwrap() - s.world_of(&*b)).flat().len();
                best = best.min(last);
            }
            line += &format!(" | {mode}: {best:.1} {last:.1} {}", b.mood());
        }
        println!("{}{line}", WHO[kind as usize]);
    }
}

/// across the screen and back on a call, cartoon and real: the time, the greatest speed, how long it stood, steps a second, how far a standing foot slides
pub fn pace() {
    let g = sys::card();
    for kind in [0, 1, 3, 4] {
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
                            for k in 0..8 {
                                let up = tips[k].2 > 0.13;
                                if up && !air[k] {
                                    ups += 1;
                                }
                                air[k] = up;
                                if !up && was[k].2 < 0.10 && tips[k].2 < 0.10 {
                                    slid =
                                        slid.max((tips[k] - was[k]).flat().len() / dt / v.max(1.));
                                }
                            }
                        }
                        was = tips;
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

/// two lives of forty minutes with a memory: a gentle person calls it and moves slowly, a rough one swings the mouse at it and pokes; then what a step of the brain costs
pub fn brains() {
    let g = sys::card();
    let whole = (1920, 1080);
    let who: Vec<(usize, i32)> = if std::env::var("OWN").is_ok() {
        (1..7)
            .map(|o| (0, o))
            .chain([(1, 1), (3, 3), (3, 5)])
            .collect()
    } else {
        (0..5).map(|k| (k, 0)).collect()
    };
    for (kind, own) in who {
        for rough in [false, true] {
            let mut b = beast(kind as i32, 5);
            let mut s = Stage::new(g.clone(), &*b, 2);
            s.size(whole.0, whole.1, 4, 62.);
            s.behind(0.1);
            let mut m = crate::mind::Mind::new(99);
            m.real = std::env::var("JERKS").is_ok();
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
                let c = m.step(kind, 15, own, &mut *b, &mut s, q, whole, c, dt);
                s.step(&mut *b, dt, c);
                sum[m.want] += dt;
                if i > 25 * 1800 && !away {
                    near += s
                        .world(q.0, q.1)
                        .map_or(0., |p| (p - s.world_of(&*b)).flat().len());
                    n += 1.;
                }
                if i % (25 * 400) == 9999 {
                    line += &format!(" {:.0}%", m.trust * 100.);
                }
            }
            println!("{} {} / {}: trust{line}; used to a fright {:.0}%, frightening places {}, home {:?}, to the mouse at the end {:.1}; {}", WHO[kind], crate::mind::SELVES[own as usize], if rough { "rough" } else { "gentle" }, m.used * 100., m.fear.iter().filter(|x| **x > 0.3).count(), m.home().map(|h| (h % 16, h / 16)), near / n, (0..9).filter(|i| sum[*i] > 0.).map(|i| format!("{} {:.0}%", crate::mind::WANTS[i], sum[i] / 24.)).collect::<Vec<_>>().join(", "));
            let mut x = crate::mind::Mind::new(1);
            x.read(&m.text());
            assert!(
                (x.trust - m.trust).abs() < 0.01 && x.home() == m.home(),
                "memory is not the same after reading"
            );
        }
    }
    let mut b = beast(0, 5);
    let mut s = Stage::new(g.clone(), &*b, 2);
    s.size(whole.0, whole.1, 4, 62.);
    let (mut a, mut z) = (crate::mind::Mind::new(3), crate::mode::Soul::new(3));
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
            whole,
            None,
            0.03,
        );
    }
    let one = t.elapsed().as_nanos() / n;
    let t = Instant::now();
    for i in 0..n {
        z.step(
            0,
            15,
            0,
            &mut *b,
            &mut s,
            (900. + (i % 700) as f32, 500.),
            whole,
            None,
            0.03,
        );
    }
    println!(
        "a step of the brain {one} ns, of the former one {} ns; memory {} bytes",
        t.elapsed().as_nanos() / n,
        a.text().len()
    );
}

/// twelve minutes of a life in a second: somebody works with the mouse, goes away after seven minutes; how much time went on what
pub fn life() {
    let g = sys::card();
    let whole = (1920, 1080);
    let word = [
        "",
        "stalks",
        "flees",
        "sleeps",
        "walks",
        "threatens",
        "dances",
        "shakes",
        "meme",
        "plays dead",
    ];
    for kind in 0..4usize {
        for (bent, may) in if kind == 0 {
            vec![(0, 15), (3, 15), (0, 0)]
        } else {
            vec![(0, 15)]
        } {
            let mut b = beast(kind as i32, 5);
            let mut s = Stage::new(g.clone(), &*b, 2);
            s.size(whole.0, whole.1, 4, 62.);
            let mut m = crate::mode::Soul::new(99 + kind as u64);
            let mut d = Dice(4242);
            let (mut q, mut to, mut wait) = ((900f32, 500f32), (900f32, 500f32), 0f32);
            let mut clicks = 0;
            let (mut sum, mut line, mut old) = ([0f32; 10], String::new(), -1);
            for i in 0..25 * 720 {
                let dt = 1. / 25.;
                let away = i > 25 * 420;
                wait -= dt;
                let mut c = None;
                if !away {
                    if wait < 0. {
                        to = (d.from(80., 1840.), d.from(80., 1000.));
                        wait = d.from(0.8, 9.);
                        if d.one() < 0.7 {
                            c = Some(q);
                            clicks += 1;
                        }
                    }
                    q = (q.0 + (to.0 - q.0) * 0.22, q.1 + (to.1 - q.1) * 0.22);
                }
                let c = m.step(kind, may, bent, &mut *b, &mut s, q, whole, c, dt);
                s.step(&mut *b, dt, c);
                sum[m.drive as usize] += dt;
                if m.drive != old {
                    old = m.drive;
                    if line.len() < 420 {
                        line += &format!(" {}:{}", i / 25, word[old as usize]);
                    }
                }
            }
            println!(
                "{} temper {bent} may {may}: clicks {clicks}, came {}; {}\n  {line}",
                WHO[kind],
                m.came,
                (1..10)
                    .filter(|i| sum[*i] > 0.)
                    .map(|i| format!("{} {:.0}%", word[i], sum[i] / 7.2))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
    }
}

/// all the farewells in words
pub fn sad() {
    for (l, _) in LANGS {
        LANG.store(l, Relaxed);
        println!("-- {l}: {}", crate::mind::status());
        for (kind, own, t, m) in [
            (0, 0, 80, 600),
            (1, 0, 80, 0),
            (0, 0, 30, 0),
            (1, 0, 30, 0),
            (0, 0, 0, 0),
            (0, 0, -60, 0),
            (1, 0, -60, 0),
            (0, 1, -40, 0),
            (1, 1, -40, 0),
        ] {
            crate::mind::TRUST.store(t, Relaxed);
            crate::mind::AGE.store(m, Relaxed);
            println!(
                "[{t}] {}\n",
                crate::mind::farewell(kind == 1, own == 1).replace('\n', " / ")
            );
        }
    }
    LANG.store(0, Relaxed);
}
