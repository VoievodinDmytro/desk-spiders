use crate::{beast::*, keep::*, lang::LANG, math::*, stage::Stage, sys};
use std::{sync::atomic::Ordering::Relaxed, time::Instant};
pub fn seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(7)
}
pub type Place = (i32, i32, i32, i32);
pub fn letters(cw: i32, steps: i32) -> i32 {
    (cw + steps).clamp(4, 8)
}
pub fn wants_notice(terminal: bool, words: usize) -> bool {
    !terminal && words <= 2
}
pub fn too_small(w: i32, h: i32) -> bool {
    w < 64 || h < 64
}
pub fn glow(d: &[u8]) -> [u8; 256] {
    std::array::from_fn(|k| {
        (0.114 * d[k * 4] as f32 + 0.587 * d[k * 4 + 1] as f32 + 0.299 * d[k * 4 + 2] as f32) as u8
    })
}
/// how often a picture is ready and what it costs; the first second and a half does not count
#[derive(Default)]
pub struct Meter {
    frames: i32,
    spent: f64,
    from: f32,
}
#[derive(PartialEq, Debug)]
pub enum Lap {
    Warm,
    Going,
    Done(Cost),
}
#[derive(PartialEq, Debug)]
pub struct Cost {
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
    pub fn frame(&mut self, now: f32, test: f32, cpu: impl FnOnce() -> f64) -> Lap {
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
/// is it time to ask whether something lies over the whole screen: a hidden one does not need to know
fn asks_again(hidden: bool, since: f32) -> bool {
    !hidden && since > 0.7
}
/// it is not on the screen now; a test goes on over a full screen too
fn away(hidden: bool, full: bool, testing: bool) -> bool {
    hidden || full && !testing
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
#[derive(Default)]
struct Wall {
    want: Option<Place>,
    calm: bool,
    me: Vec<bool>,
    seen: Option<f32>,
}
/// how light the screen behind the animal is: squeezed into 16 x 16 points in memory, only the brightness is used and nothing is kept.
/// In a thread of its own, because the system may take a tenth of a second to answer. The animal sees itself there too, so the points it covers are filled from the light around it.
fn watch(wall: &std::sync::Mutex<Wall>, tell: bool) {
    let eye = sys::Eye::new();
    loop {
        let (want, calm, me) = {
            let w = wall.lock().unwrap();
            (w.want, w.calm, w.me.clone())
        };
        if let (Some(at), 256) = (want, me.len()) {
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
pub const WHO: [&str; 5] = [
    "Tarantula",
    "Black widow: runs about",
    "Black widow: hangs on her thread",
    "Harvestman",
    "Jumping spider",
];
pub fn beast(kind: i32, seed: u64) -> Box<dyn Animal> {
    if kind == 2 {
        Box::new(crate::widow::Widow::new(seed))
    } else {
        let mut b = Beast::new(
            match kind {
                1 => widow(),
                3 => harvestman(),
                4 => jumper(),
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
pub fn desk(test: f32, kind: i32, mode: i32) {
    unsafe {
        if test == 0. {
            recall();
        } else if let Some(n) = std::env::var("FX").ok().and_then(|x| x.parse().ok()) {
            NOISE.store(n, Relaxed);
        }
        if kind >= 0 {
            KIND.store(kind, Relaxed);
        }
        if test > 0. {
            MODE.store(mode, Relaxed);
        }
        if test == 0. && !sys::alone() {
            return;
        }
        sys::humble();
        let g = sys::card();
        let tray = sys::Tray::new();
        let mut tongue = LANG.load(Relaxed);
        let mut pet = sys::Pet::new();
        let mut bits: *mut u8 = std::ptr::null_mut();
        let wall = std::sync::Arc::new(std::sync::Mutex::new(Wall::default()));
        let eyes = wall.clone();
        std::thread::spawn(move || watch(&eyes, test > 0.));
        let mut zoo: [Option<(Stage, Box<dyn Animal>)>; 5] = [None, None, None, None, None];
        let (mut now_kind, mut mind, mut soul) = (
            -1,
            crate::mode::Mode::default(),
            crate::mode::Soul::new(seed()),
        );
        let (mut size, mut whole, mut shown, mut full, mut held) = (0, (0, 0), false, false, true);
        let (mut born, mut fled) = (-1, false);
        let (mut looked, mut painted, mut ran, mut drawn) = ([0i32; 6], 0f32, 0f32, 0);
        let mut minds: [Option<Box<crate::mind::Mind>>; 35] = std::array::from_fn(|_| None);
        let mut kept = -25f32;
        let keeps = |m: &[Option<Box<crate::mind::Mind>>; 35]| {
            if test == 0. {
                for (i, m) in m.iter().enumerate() {
                    if let (Some(m), Some(f)) = (m, memory(i)) {
                        let _ = std::fs::write(f, m.text());
                    }
                }
            }
        };
        let mut part = [0f32; 3];
        let begin = Instant::now();
        let (mut last, mut look, mut meter) = (begin, 0f32, Meter::default());
        while QUIT.load(Relaxed) == 0 {
            sys::pump();
            let now = begin.elapsed().as_secs_f32();
            let want = sys::screen();
            let l = LANG.load(Relaxed);
            if l != tongue {
                tongue = l;
                tray.tip();
            }
            let kind = KIND.load(Relaxed);
            if kind != now_kind {
                now_kind = kind;
                size = 0;
            }
            let (s, b) = zoo[kind as usize].get_or_insert_with(|| {
                let b = beast(kind, seed());
                (Stage::new(g.clone(), &*b, 2), b)
            });
            let b: &mut dyn Animal = &mut **b;
            if SIZE.load(Relaxed) != size || want != whole {
                size = SIZE.load(Relaxed);
                whole = want;
                s.size(whole.0, whole.1, if size < 80 { 4 } else { 5 }, size as f32);
                let (w, h) = s.sheet();
                bits = pet.canvas(w, h);
            }
            let hidden = HIDE.load(Relaxed) == 1;
            if asks_again(hidden, now - look) {
                look = now;
                full = sys::busy();
                if shown {
                    pet.lift();
                }
            }
            if away(hidden, full, test > 0.) {
                wall.lock().unwrap().want = None;
                if shown {
                    pet.show(false);
                    shown = false;
                }
                sys::rest(250);
                last = Instant::now();
                continue;
            }
            let (down, since) = sys::pressed();
            let mut click = None;
            if (down || since) && !held && CLICK.load(Relaxed) == 1 {
                let p = sys::mouse();
                click = Some((p.0 as f32, p.1 as f32));
            }
            held = down;
            let dt = last.elapsed().as_secs_f32().min(0.08);
            last = Instant::now();
            if test > 0.
                && MODE.load(Relaxed) == 0
                && (now / 2.5) as i32 != ((now - dt) / 2.5) as i32
            {
                click = Some(if (now / 2.5) as i32 % 2 == 0 {
                    (whole.0 as f32 * 0.25, whole.1 as f32 * 0.6)
                } else {
                    (whole.0 as f32 * 0.7, whole.1 as f32 * 0.4)
                });
            }
            let p = sys::mouse();
            let at = (p.0 as f32, p.1 as f32);
            let click = match MODE.load(Relaxed) {
                0 => soul.step(
                    kind as usize,
                    MAY.load(Relaxed),
                    BENT.load(Relaxed),
                    b,
                    s,
                    at,
                    whole,
                    click,
                    dt,
                ),
                20 => {
                    let who = kind as usize * 7 + OWN.load(Relaxed).clamp(0, 6) as usize;
                    let m = minds[who].get_or_insert_with(|| {
                        let mut m = Box::new(crate::mind::Mind::new(seed()));
                        if let (true, Some(t)) = (
                            test == 0.,
                            memory(who).and_then(|f| std::fs::read_to_string(f).ok()),
                        ) {
                            m.read(&t);
                        }
                        m
                    });
                    if FORGET.swap(0, Relaxed) == 1 {
                        **m = crate::mind::Mind::new(seed());
                        keeps(&minds);
                    }
                    if now - kept > 30. {
                        kept = now;
                        keeps(&minds);
                    }
                    let m = minds[who].as_mut().unwrap();
                    m.real = JERKS.load(Relaxed) == 1;
                    m.step(
                        kind as usize,
                        MAY.load(Relaxed),
                        OWN.load(Relaxed),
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
            s.step(b, dt, click);
            if test > 0. && MODE.load(Relaxed) > 0 && now as i32 != (now - dt) as i32 {
                let d = s
                    .world(at.0, at.1)
                    .map(|m| (m - s.world_of(b)).flat().len())
                    .unwrap_or(-1.);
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
                w.want = watched(BACK.load(Relaxed), s.cell0, s.cw, s.sheet());
                w.calm = b.calm();
                if let Some(l) = w.seen.take() {
                    s.behind(l);
                }
            }
            let flees = match MODE.load(Relaxed) {
                0 => matches!(soul.drive, 2 | 5 | 9),
                20 => crate::mind::WANT.load(Relaxed) == 2,
                _ => false,
            };
            let poked = click.map_or(false, |c| {
                s.world(c.0, c.1)
                    .map_or(false, |p| (p - s.world_of(b)).flat().len() < 1.25)
            });
            b.jerky(JERKS.load(Relaxed) == 1);
            let fx = NOISE.load(Relaxed);
            s.noisy = fx & 4 > 0;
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
            s.bright = LIGHT.load(Relaxed) as f32 / 100.;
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
                20 => crate::mind::WANT.load(Relaxed) == 3,
                _ => false,
            };
            let due = !shown
                || !b.calm()
                || look_ != looked
                || s.torn > 0.
                || s.changing()
                || s.noisy && now - ran < 2.
                || now - painted > if nap { 0.38 } else { 0.21 };
            if due {
                painted = now;
                looked = look_;
                drawn += 1;
                let z0 = Instant::now();
                s.draw(b, BACK.load(Relaxed), (0, 0), None);
                let z1 = z0.elapsed();
                let ready = s.earlier(bits);
                let z2 = z0.elapsed();
                {
                    let px = std::slice::from_raw_parts(bits, (w * h * 4) as usize);
                    let mut me = vec![false; 256];
                    for y in (0..h).step_by(5) {
                        for x in (0..w).step_by(5) {
                            if px[((y * w + x) * 4 + 3) as usize] > 8 {
                                me[((h - 1 - y) * 16 / h * 16 + x * 16 / w) as usize] = true;
                            }
                        }
                    }
                    wall.lock().unwrap().me = me;
                }
                if let Some(at) = ready {
                    pet.put((at.0 * s.cw, at.1 * s.cw * 2), (w, h));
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
                    sys::say(&format!(
                        "draw, read, put on the screen, ms: {:.1?}",
                        part.map(|x| x / (drawn as f32).max(1.))
                    ));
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
            let rest = (if b.calm() && !s.changing() && s.torn <= 0. {
                85.
            } else if s.speed > 3.5 {
                15.
            } else {
                29.
            }) - last.elapsed().as_secs_f32() * 1000.;
            if rest > 0. {
                sys::rest(rest as u32);
            }
        }
        keeps(&minds);
        tray.gone();
    }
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
        for (hidden, since, asks) in [(false, 0.8, true), (false, 0.7, false), (true, 0.8, false)] {
            assert_eq!(asks_again(hidden, since), asks, "{hidden} {since}");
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
