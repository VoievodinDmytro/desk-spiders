// The scenes of the README that the checks of the program cannot give: the program lives by its own rules, only the
// mouse and the text cursor are invented. tools/little.py puts this file into a copy of the sources and builds that.
//
// --scene <name> [kind] [seed] writes frames to the standard output, 30 a second:
// layers, mouse x, mouse y, letters typed (four i32), then for each layer x, y, w, h, upside down (i32) and w*h*4 bytes.
use crate::{
    beast::{Animal, Ways},
    desk::{beast, cell},
    fly::Fly,
    mind::{Mind, Typing},
    pholcus::Answer,
    stage::Stage,
    sys,
    web::Web,
};
use std::io::Write;

const DT: f32 = 1. / 60.;
/// pixels in a unit of every kind at a first start
const UNITS: [f32; 8] = [48., 52., 50., 38., 70., 32., 13., 10.];

struct Layer<'a> {
    at: (i32, i32),
    size: (i32, i32),
    up: bool,
    px: &'a [u8],
}
fn frame(mouse: Option<(f32, f32)>, typed: i32, layers: &[Layer]) -> bool {
    let mut out = std::io::stdout().lock();
    let m = mouse.map_or((-1, -1), |p| (p.0 as i32, p.1 as i32));
    let mut head = vec![layers.len() as i32, m.0, m.1, typed];
    for v in head.drain(..) {
        out.write_all(&v.to_le_bytes()).unwrap();
    }
    for l in layers {
        for v in [l.at.0, l.at.1, l.size.0, l.size.1, l.up as i32] {
            out.write_all(&v.to_le_bytes()).unwrap();
        }
        if out.write_all(l.px).is_err() {
            return false;
        }
    }
    true
}
fn spider<'a>(s: &Stage, px: &'a [u8]) -> Layer<'a> {
    let at = (s.cell0.0 * s.cw, s.cell0.1 * s.cw * 2);
    Layer {
        at,
        size: s.sheet(),
        up: true,
        px,
    }
}
/// from `a` to `b` while the time goes from `from` to `to`
fn glide(t: f32, from: f32, to: f32, a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
    let k = ((t - from) / (to - from)).clamp(0., 1.);
    let k = k * k * (3. - 2. * k);
    (a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k)
}
fn told(mood: &str, t: f32, s: &Stage, b: &dyn Animal) {
    let p = s.pixel(s.world_of(b));
    eprintln!("{t:.0}s {mood} at {:.0} {:.0}", p.0, p.1);
}

pub fn run(name: &str, kind: i32, seed: u64) {
    match name {
        "still" => still(kind, seed),
        "webs" => webs(seed),
        "house" => house(seed),
        "cellar" => cellar(seed),
        "meal" => meal(seed),
        "typing" => typing(kind, seed),
        _ => eprintln!("no such scene: {name}"),
    }
}

/// one animal as it stands, drawn for a light wall or a dark one (the variable BEHIND)
fn still(kind: i32, seed: u64) {
    let g = sys::card();
    let unit = UNITS[kind as usize];
    let mut b = beast(kind, seed);
    b.jerky(true);
    b.stay(true);
    let mut s = Stage::new(g, &*b, 2);
    // room for the whole shadow
    s.widen(1.8);
    s.size(1280, 960, cell(kind, unit), unit);
    let behind: f32 = std::env::var("BEHIND")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(0.1);
    s.behind(behind);
    for i in 0..240 {
        b.stay(true);
        s.step(&mut *b, DT, None);
        if i > 180 {
            s.draw(&*b, 4, (0, 0), None);
        }
    }
    let px = s.pixels();
    frame(None, 0, &[spider(&s, &px)]);
}

/// the cobweb of a widow, the funnel of the house spider and a fly, each by itself
fn webs(seed: u64) {
    let g = sys::card();
    let whole = (1280, 720);
    let mut b = beast(0, seed);
    let mut s = Stage::new(g, &*b, 2);
    s.size(whole.0, whole.1, 4, 48.);
    s.step(&mut *b, DT, None);
    let mut all = vec![];
    let widow = Web::new(seed, whole, (false, false), 720., true);
    let funnel = Web::funnel(
        seed + 3,
        whole,
        (true, true),
        720.,
        crate::house::WIDE * 13.,
    );
    for mut q in [widow, funnel] {
        for _ in 0..30 {
            q.step((-999., -999.), false, DT);
        }
        let mut px = vec![0u8; q.w * q.h * 4];
        q.draw(&mut px);
        all.push((q.at(), (q.w as i32, q.h as i32), px));
    }
    let mut f = Fly::new(seed, whole, true);
    for _ in 0..40 {
        f.step(whole, (-999., -999.), 48., (-999., -999.), None, DT);
    }
    let n = crate::fly::SIZE as i32;
    let mut bug = vec![0u8; (n * n * 4) as usize];
    f.draw(48., &mut bug);
    all.push(((0, 0), (n, n), bug));
    let layers: Vec<Layer> = all
        .iter()
        .map(|(at, size, px)| Layer {
            at: *at,
            size: *size,
            up: false,
            px,
        })
        .collect();
    frame(None, 0, &layers);
}

/// the house spider: sits, walks, drums when nobody is near, then the mouse comes and it flees into its funnel
fn house(seed: u64) {
    let g = sys::card();
    let whole = (320, 180);
    let unit = UNITS[6];
    let (mut b, mut s) = crate::house::born(&g, seed, whole, unit, 0.9, -1.1);
    let mut q = Web::funnel(9, whole, (true, false), 360., crate::house::WIDE * unit);
    for _ in 0..30 {
        q.step((-999., -999.), false, DT);
    }
    let mut web = vec![0u8; q.w * q.h * 4];
    let (at, size) = (q.at(), (q.w as i32, q.h as i32));
    let mut web_ = Some(q);
    let mut m = Mind::new(seed);
    m.real = true;
    m.den = crate::web::den(&web_);
    let mut mouse: Option<(f32, f32)> = None;
    let mut from = (0., 0.);
    for i in 0..60 * 17 {
        let t = i as f32 * DT;
        // a piece of the funnel is missing and it spins it; then walks where it is clicked, along the lower edge; then
        // treads round, unseen; then the mouse comes
        if i == 1 {
            m.rip(0.35);
        }
        m.only = if t < 6.5 {
            0
        } else if t < 9. {
            4
        } else {
            25
        };
        let click = match i {
            396 => Some((45., 145.)),
            450 => Some((185., 145.)),
            _ => None,
        };
        let q = web_.as_mut().unwrap();
        q.step(mouse.unwrap_or((-999., -999.)), false, DT);
        if q.lost > 0. {
            m.rip(std::mem::take(&mut q.lost));
        }
        if (q.grown - m.silk).abs() > 0.006 || m.silk == 1. {
            q.grown = m.silk;
        }
        m.tip = Some(q.tip());
        s.camera();
        let me = s.pixel(s.world_of(&b));
        if (12.5..14.).contains(&t) {
            if mouse.is_none() {
                from = (-15., 60.);
            }
            mouse = Some(glide(t, 12.5, 14., from, (me.0 - 45., me.1 - 8.)));
        }
        if t >= 15. {
            mouse = mouse.map(|p| (p.0 - 2., p.1 + 0.3));
        }
        let c = m.step(
            6,
            15,
            0,
            &mut b,
            &mut s,
            mouse.unwrap_or((5000., 5000.)),
            whole,
            click,
            DT,
        );
        s.step(&mut b, DT, c);
        if i % 60 == 0 {
            told(&format!("{} silk {:.2}", b.mood(), m.silk), t, &s, &b);
        }
        if i % 2 == 1 {
            web.fill(0);
            web_.as_mut().unwrap().draw(&mut web);
            s.draw(&b, 4, (0, 0), None);
            let px = s.pixels();
            let l = Layer {
                at,
                size,
                up: false,
                px: &web,
            };
            if !frame(mouse, 0, &[l, spider(&s, &px)]) {
                return;
            }
        }
    }
}

/// the cellar spider on a dark wall, close up: it is touched three times and answers in three ways. Which answer a
/// touch gets is chance in the program; here the film picks it, so that all three are seen
fn cellar(seed: u64) {
    let g = sys::card();
    let whole = (960, 540);
    let unit = UNITS[7] * 1.3;
    // 25 pictures a second of film: the whirl goes round four times a second, fewer would run its circles together
    let dt = 1. / 50.;
    let (mut b, mut s) =
        crate::pholcus::born(&g, seed, whole, unit, 0.1, -std::f32::consts::FRAC_PI_2);
    s.camera();
    b.placed = true;
    b.put_back(s.world(330., 190.).unwrap());
    let touches = [
        (1.8, Answer::Whirl),
        (7.0, Answer::Run),
        (10.4, Answer::Drop),
    ];
    let (mut next, mut spot) = (0, (0., 0.));
    for i in 0..50 * 15 {
        let t = i as f32 * dt;
        s.camera();
        let me = s.pixel(s.world_of(&b));
        // the hand comes to a leg, touches it and draws back
        let mouse = if next < touches.len() && t > touches[next].0 - 0.9 {
            let at = touches[next].0;
            if t < at - 0.8 {
                spot = (me.0 - 45., me.1 + 25.);
            }
            Some(glide(
                t,
                at - 0.9,
                at,
                (spot.0 - 240., spot.1 + 130.),
                spot,
            ))
        } else if next > 0 && t < touches[next - 1].0 + 1. {
            let at = touches[next - 1].0;
            Some(glide(
                t,
                at + 0.2,
                at + 1.,
                spot,
                (spot.0 - 240., spot.1 + 130.),
            ))
        } else {
            None
        };
        if next < touches.len() && t >= touches[next].0 {
            b.answer(touches[next].1, &s, whole, spot);
            if touches[next].1 == Answer::Whirl {
                b.stay_in_whirl(2.6);
            }
            next += 1;
        }
        b.live(&s, &alone(whole, dt));
        s.step(&mut b, dt, None);
        if i % 25 == 0 {
            told(&b.mood(), t, &s, &b);
        }
        if i % 2 == 1 {
            s.draw(&b, 4, (0, 0), None);
            let px = s.pixels();
            if !frame(mouse, at(&s, &b), &[spider(&s, &px)]) {
                return;
            }
        }
    }
}

/// where the body is, for the camera of little.py: x * 10000 + y
fn at(s: &Stage, b: &dyn Animal) -> i32 {
    let p = s.pixel(s.world_of(b));
    p.0 as i32 * 10000 + p.1 as i32
}

/// nothing but the spider itself: no mouse, no keys
fn alone(whole: (i32, i32), dt: f32) -> Ways {
    Ways {
        trust: 0.,
        mouse: None,
        whole,
        click: None,
        typing: None,
        own: 0,
        only: 0,
        dt,
    }
}

/// a fly has sat down near the cellar spider: the silk, the winding, the bite, the way home
fn meal(seed: u64) {
    let g = sys::card();
    let whole = (800, 540);
    let unit = UNITS[7] * 1.6;
    let dt = 1. / 50.;
    let (mut b, mut s) =
        crate::pholcus::born(&g, seed, whole, unit, 0.1, -std::f32::consts::FRAC_PI_2);
    s.camera();
    b.placed = true;
    b.put_back(s.world(300., 220.).unwrap());
    b.live(&s, &alone(whole, dt));
    s.step(&mut b, dt, None);
    let mut f = Fly::new(seed * 7919 + 3, whole, true);
    (f.p, f.does) = ((455., 350.), crate::fly::Does::Sit);
    let n = crate::fly::SIZE as i32;
    let mut bug = vec![0u8; (n * n * 4) as usize];
    let mut eating = 0.;
    for i in 0..50 * 40 {
        let t = i as f32 * dt;
        s.camera();
        let body = s.pixel(s.world_of(&b));
        f.step(whole, body, unit, (-999., -999.), None, dt);
        b.live(&s, &alone(whole, dt));
        s.step(&mut b, dt, None);
        f.hunt(&mut b, &s, 8.5, false, dt);
        if let Some(m) = b.meal {
            if m.phase == 8 {
                eating += dt;
            }
        }
        if i % 25 == 0 {
            told(&format!("{} {:?}", b.mood(), b.meal.map(|m| m.phase)), t, &s, &b);
        }
        if i % 2 == 1 {
            s.draw(&b, 4, (0, 0), None);
            let px = s.pixels();
            bug.fill(0);
            let corner = f.draw(unit, &mut bug);
            let fly = Layer {
                at: corner,
                size: (n, n),
                up: false,
                px: &bug,
            };
            if !frame(None, at(&s, &b), &[spider(&s, &px), fly]) || eating > 2. {
                return;
            }
        }
    }
}

/// where little.py writes the letters: the first one and the width of each
const LINE: (f32, f32, f32) = (170., 372., 11.);

/// somebody types: the program is told where the text cursor is, as Windows would tell it, and nothing else
fn typing(kind: i32, seed: u64) {
    let g = sys::card();
    let whole = (1280, 720);
    let unit = UNITS[kind as usize];
    let mut b = beast(kind, seed);
    b.jerky(true);
    let mut s = Stage::new(g, &*b, 2);
    s.size(whole.0, whole.1, cell(kind, unit), unit);
    s.behind(0.9);
    let mut m = Mind::new(seed);
    m.real = true;
    let (mut keys, mut seen) = (Typing::default(), None);
    let mut typed = 0;
    for i in 0..60 * 16 {
        let t = i as f32 * DT;
        // a key every eighth of a second or so, with a breath now and then
        if i > 60 && i % 7 == 0 && (i / 140) % 4 != 3 && typed < 78 {
            typed += 1;
        }
        let caret = (typed > 0).then_some((LINE.0 + typed as f32 * LINE.2, LINE.1));
        if i % 15 == 0 {
            seen = keys.see(caret, 0.25);
        }
        m.typing = seen;
        let c = m.step(
            kind as usize,
            15,
            0,
            &mut *b,
            &mut s,
            (5000., 5000.),
            whole,
            None,
            DT,
        );
        s.step(&mut *b, DT, c);
        if i % 60 == 0 {
            told(&b.mood(), t, &s, &*b);
        }
        if i % 2 == 1 {
            s.draw(&*b, 4, (0, 0), None);
            let px = s.pixels();
            if !frame(None, typed, &[spider(&s, &px)]) {
                return;
            }
        }
    }
}
