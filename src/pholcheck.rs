// Pictures and numbers of the cellar spider: --phol look|film|numbers <file>
use crate::beast::Animal;
use crate::math::*;
use crate::pholcus::{born, Act, Pholcus, UNIT};
use crate::stage::Stage;
use std::f32::consts::{FRAC_PI_2, PI};

const DT: f32 = 1. / 60.;

/// the canvas of the stage put over an opaque picture, upper row first
fn put(b: &dyn Animal, s: &mut Stage, to: &mut [u8], (w, h): (usize, usize)) {
    s.draw(b, 4, (0, 0), None);
    let (a, t) = s.sheet();
    let (a, t) = (a as usize, t as usize);
    let px = s.pixels();
    let (x0, y0) = (s.cell0.0 * s.cw, s.cell0.1 * s.cw * 2);
    for y in 0..t {
        for x in 0..a {
            let (sx, sy) = (x0 + x as i32, y0 + y as i32);
            if sx < 0 || sy < 0 || sx >= w as i32 || sy >= h as i32 {
                continue;
            }
            let o = ((t - 1 - y) * a + x) * 4;
            let z = (sy as usize * w + sx as usize) * 4;
            for c in 0..3 {
                to[z + c] = (px[o + c] as u32 + to[z + c] as u32 * (255 - px[o + 3] as u32) / 255)
                    .min(255) as u8;
            }
        }
    }
}

fn wall(light: bool, (w, h): (usize, usize)) -> Vec<u8> {
    (0..w * h)
        .flat_map(|_| {
            if light {
                [238, 240, 245, 255]
            } else {
                [34, 30, 30, 255]
            }
        })
        .collect()
}

/// one frame of life on its stage
fn frame(b: &mut Pholcus, s: &mut Stage, mouse: Option<(f32, f32)>, whole: (i32, i32)) {
    s.camera();
    b.live(
        s,
        &crate::beast::Ways {
            mouse,
            whole,
            click: None,
            typing: None,
            trust: 0.,
            own: std::env::var("OWN")
                .ok()
                .and_then(|x| x.parse().ok())
                .unwrap_or(0),
            only: 0,
            dt: DT,
        },
    );
    s.step(b, DT, None);
}

/// cells of 180: columns hanging, walking, whirling; rows light CW2, dark CW2, light CW3, dark CW3
fn look(g: &crate::gl::Gl, file: &str) {
    let c = 200usize;
    let (w, h) = (c * 3, c * 4);
    let whole = (1920, 1080);
    let mut all = vec![0u8; w * h * 4];
    for row in 0..4 {
        let (light, cell) = (row % 2 == 0, if row < 2 { 2 } else { 3 });
        for col in 0..3 {
            let (mut b, mut s) = born(g, 3, whole, UNIT, if light { 0.9 } else { 0. }, -FRAC_PI_2);
            s.size(whole.0, whole.1, cell, UNIT);
            // hanging under the upper edge, so that the silk has where to go
            b.pos = s.world(960., 70.).unwrap();
            let mut b2 = Pholcus::new(b.pos, -FRAC_PI_2, 3);
            std::mem::swap(&mut b, &mut b2);
            for _ in 0..200 {
                frame(&mut b, &mut s, None, whole);
            }
            if col == 1 {
                b.act = Act::Walk;
                b.go_to(s.world(1300., 400.).unwrap());
                for _ in 0..150 {
                    frame(&mut b, &mut s, None, whole);
                }
            }
            if col == 2 {
                b.scare();
                for _ in 0..90 {
                    frame(&mut b, &mut s, None, whole);
                    s.draw(&b, 4, (0, 0), None);
                }
            }
            let at = s.pixel(s.world_of(&b));
            let mut pic = wall(light, (1920, 1080));
            put(&b, &mut s, &mut pic, (1920, 1080));
            let (x0, y0) = (
                (at.0 as usize).saturating_sub(c / 2).min(1920 - c),
                (at.1 as usize).saturating_sub(c / 2).min(1080 - c),
            );
            for y in 0..c {
                let z = ((row * c + y) * w + col * c) * 4;
                all[z..z + c * 4].copy_from_slice(&pic[((y0 + y) * 1920 + x0) * 4..][..c * 4]);
            }
        }
    }
    std::fs::write(file, all).unwrap();
}

/// cells of 220, 6 in a row: two rows of walking (every 10th frame), then 12 frames of the whirl one after another at 60 a second
fn film(g: &crate::gl::Gl, file: &str) {
    let c = 220usize;
    let (w, h) = (c * 6, c * 4);
    let whole = (1920, 1080);
    let mut all = vec![0u8; w * h * 4];
    let (mut b, mut s) = born(g, 3, whole, UNIT, 0.9, -0.4);
    let mut cell = 0;
    let mut shot = |b: &Pholcus, s: &mut Stage, origin: (f32, f32), cell: &mut usize| {
        let mut pic = wall(true, (1920, 1080));
        put(b, s, &mut pic, (1920, 1080));
        let (x0, y0) = (
            (origin.0 as usize).saturating_sub(c / 2).min(1920 - c),
            (origin.1 as usize).saturating_sub(c / 2).min(1080 - c),
        );
        for y in 0..c {
            let z = ((*cell / 6 * c + y) * w + *cell % 6 * c) * 4;
            all[z..z + c * 4].copy_from_slice(&pic[((y0 + y) * 1920 + x0) * 4..][..c * 4]);
        }
        *cell += 1;
    };
    frame(&mut b, &mut s, None, whole);
    b.act = Act::Walk;
    b.go_to(s.world(1600., 700.).unwrap());
    for _ in 0..150 {
        frame(&mut b, &mut s, None, whole);
    }
    for i in 0..120 {
        frame(&mut b, &mut s, None, whole);
        if i % 10 == 0 {
            let p = s.pixel(s.world_of(&b));
            shot(&b, &mut s, p, &mut cell);
        }
    }
    b.act = Act::Hang;
    for _ in 0..240 {
        frame(&mut b, &mut s, None, whole);
    }
    let origin = s.pixel(s.world_of(&b));
    b.scare();
    for i in 0..72 {
        frame(&mut b, &mut s, None, whole);
        if i >= 60 {
            shot(&b, &mut s, origin, &mut cell);
        }
    }
    std::fs::write(file, all).unwrap();
}

/// the whirl, close up: rows of 4 — twelve frames at full speed 1/30 s apart, four of the start, four of the dying down;
/// the left half on a light wall, the right on a dark one. UNIT=20 for the large size
fn whirl_sheet(g: &crate::gl::Gl, file: &str) {
    let unit: f32 = std::env::var("UNIT")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(10.);
    let c = (unit * 17.) as usize;
    let (w, h) = (c * 8, c * 5);
    let whole = (1920, 1080);
    let mut all = vec![0u8; w * h * 4];
    for side in 0..2 {
        let light = side == 0;
        let (mut b, mut s) = born(g, 3, whole, unit, if light { 0.9 } else { 0.1 }, -0.4);
        for _ in 0..200 {
            frame(&mut b, &mut s, None, whole);
        }
        let origin = s.pixel(s.world_of(&b));
        let mut cell;
        let mut shot = |b: &Pholcus, s: &mut Stage, cell: &mut usize| {
            let mut pic = wall(light, (1920, 1080));
            put(b, s, &mut pic, (1920, 1080));
            let (x0, y0) = (
                (origin.0 as usize).saturating_sub(c / 2).min(1920 - c),
                (origin.1 as usize).saturating_sub(c / 2).min(1080 - c),
            );
            let row = [0, 1, 2, 3, 4][*cell / 4];
            for y in 0..c {
                let z = ((row * c + y) * w + (side * 4 + *cell % 4) * c) * 4;
                all[z..z + c * 4].copy_from_slice(&pic[((y0 + y) * 1920 + x0) * 4..][..c * 4]);
                all[z..z + 4].copy_from_slice(&[128, 128, 128, 255]);
            }
            *cell += 1;
        };
        b.scare();
        b.stay_in_whirl(3.);
        // the start: every 6th frame of the first 0.4 s; full speed: every 2nd; the end: every 0.27 s
        let mut ramp = Vec::new();
        for i in 0..600 {
            frame(&mut b, &mut s, None, whole);
            let ended = b.act != Act::Whirl;
            if i % 7 == 2 && i < 30 {
                ramp.push(1);
                cell = 12 + ramp.len() - 1;
                shot(&b, &mut s, &mut cell);
            }
            if i >= 60 && i < 84 && i % 2 == 0 {
                cell = (i - 60) / 2;
                shot(&b, &mut s, &mut cell);
            }
            if ended {
                break;
            }
        }
        for i in 0..64 {
            frame(&mut b, &mut s, None, whole);
            if i % 16 == 6 {
                cell = 16 + i / 16;
                shot(&b, &mut s, &mut cell);
            }
        }
    }
    std::fs::write(file, all).unwrap();
}

/// a hundred troubles of each sort, one after another, and what was answered
fn stimuli(g: &crate::gl::Gl) {
    use crate::pholcus::{Answer, ANSWERS};
    let whole = (1920, 1080);
    let span = 145.;
    for own in [0, 1, 3] {
        for (stim, name) in ["touch", "wind", "shake"].iter().enumerate() {
            let (mut b, mut s) = born(g, 7 + own as u64, whole, UNIT, 0.5, -FRAC_PI_2);
            let step = |b: &mut Pholcus, s: &mut Stage, mouse: Option<(f32, f32)>| {
                s.camera();
                b.live(
                    s,
                    &crate::beast::Ways {
                        trust: 0.,
                        mouse,
                        whole,
                        click: None,
                        typing: None,
                        own,
                        only: 0,
                        dt: DT,
                    },
                );
                s.step(b, DT, None);
            };
            step(&mut b, &mut s, None);
            let (mut count, mut twice, mut none) = ([0; 7], 0, 0);
            let mut last = None::<Answer>;
            for _ in 0..100 {
                if let Some(q) = s.world(900., 330.) {
                    b.put_back(q);
                }
                b.rested();
                for _ in 0..90 {
                    step(&mut b, &mut s, None);
                }
                let at = s.pixel(b.pos);
                b.said = None;
                for i in 0..150 {
                    let t = i as f32 * DT;
                    let m = match stim {
                        0 => (at.0 + (200. - 160. * t).max(0.2 * span), at.1 + 8.),
                        1 => (at.0 - 420. + 1500. * t, at.1 + 0.75 * span),
                        _ => (
                            at.0 + 0.9 * span + 16. * (t * 31.).sin(),
                            at.1 + 30. + 6. * (t * 23.).sin(),
                        ),
                    };
                    step(
                        &mut b,
                        &mut s,
                        if stim == 1 && t > 0.6 { None } else { Some(m) },
                    );
                    if b.said.is_some() {
                        break;
                    }
                }
                match b.said {
                    Some(a) => {
                        count[ANSWERS.iter().position(|x| *x == a).unwrap()] += 1;
                        if last == Some(a) {
                            twice += 1;
                        }
                        last = Some(a);
                    }
                    None => none += 1,
                }
            }
            println!("nature {own} {name}: nothing {} whirl {} run {} drop {} back {} bob {} wrap {} | not felt {none}, same twice running {twice}", count[0], count[1], count[2], count[3], count[4], count[5], count[6]);
        }
    }
}

/// ten flies, one after another: how long each part of the meal takes
fn meals(g: &crate::gl::Gl) {
    let whole = (1920, 1080);
    for n in 0..10u64 {
        let (mut b, mut s) = born(g, 3 + n, whole, UNIT, 0.5, -FRAC_PI_2);
        frame(&mut b, &mut s, None, whole);
        let at = s.pixel(b.pos);
        let mut f = crate::fly::Fly::new(n * 7919 + 3, whole, true);
        let way = 0.3 + n as f32 * 0.27;
        (f.p, f.does) = (
            (
                at.0 + way.cos() * (90. + 5. * n as f32),
                at.1 + way.sin() * 110.,
            ),
            crate::fly::Does::Sit,
        );
        let (mut began, mut far, mut near) = ([-1f32; 9], 0f32, 1e9f32);
        let (mut t, mut held) = (0., -1.);
        while f.does != crate::fly::Does::Gone && t < 90. {
            t += DT;
            s.camera();
            let body = s.pixel(s.world_of(&b));
            f.step(whole, body, s.unit, (-999., -999.), None, DT);
            frame(&mut b, &mut s, None, whole);
            f.hunt(&mut b, &s, 8.5, false, DT);
            if f.does == crate::fly::Does::Held && held < 0. {
                held = t;
            }
            if let Some(m) = b.meal {
                if began[m.phase as usize] < 0. {
                    began[m.phase as usize] = t;
                }
                let d = (f.p.0 - body.0).hypot(f.p.1 - body.1);
                if m.phase == 2 && m.t > 1.5 {
                    far = d;
                }
                if m.phase == 4 {
                    near = near.min(d);
                }
            }
        }
        let at = |i: usize| began[i];
        println!("fly {n}: go at {:.1} s, silk at {:.1} (from {far:.0} px), winding {:.1}, bite {:.1} (to {near:.0} px), winding {:.1}, takes it {held:.1}, carries {:.1} s, eats from {:.1}, done {t:.1}, wound {:.2}, eaten {:.2}", at(1), at(2), at(3), at(4), at(5), at(8) - at(7), at(8), f.wrap, f.eaten);
    }
}

/// sheets of what it does: rows of eight — whirl and the sway after it, the drop on a thread, the run, silk thrown, the bundle turned,
/// the bundle carried; the left half light, the right dark. UNIT=20 for the large size
fn acts(g: &crate::gl::Gl, file: &str) {
    use crate::pholcus::Answer;
    let unit: f32 = std::env::var("UNIT")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(10.);
    let c = (unit * 19.) as usize;
    let (w, h) = (c * 16, c * 6);
    let whole = (1920, 1080);
    let mut all = vec![0u8; w * h * 4];
    for side in 0..2 {
        let light = side == 0;
        for row in 0..6 {
            let (mut b, mut s) = born(g, 3, whole, unit, if light { 0.9 } else { 0.1 }, -FRAC_PI_2);
            frame(&mut b, &mut s, None, whole);
            b.placed = true;
            b.put_back(s.world(900., 25. * unit).unwrap());
            for _ in 0..120 {
                frame(&mut b, &mut s, None, whole);
            }
            let at = s.pixel(b.pos);
            let mouse = (at.0 - 120., at.1 - 20.);
            let mut fly = None;
            match row {
                0 => b.answer(Answer::Whirl, &s, whole, mouse),
                1 => b.answer(Answer::Drop, &s, whole, mouse),
                2 => b.answer(Answer::Run, &s, whole, mouse),
                _ => {
                    let mut f = crate::fly::Fly::new(3, whole, true);
                    (f.p, f.does) = ((at.0 + 10. * unit, at.1 + 5. * unit), crate::fly::Does::Sit);
                    fly = Some(f);
                }
            }
            if row == 0 {
                b.stay_in_whirl(3.);
            }
            // the moments, in seconds from the beginning, or for the meal the part of it and the seconds into that part
            let times: [f32; 8] = match row {
                0 => [0.2, 1.0, 2.9, 3.3, 3.6, 3.9, 4.4, 5.2],
                1 => [0.05, 0.12, 0.2, 0.3, 0.5, 0.9, 1.6, 2.4],
                2 => [0.03, 0.1, 0.17, 0.24, 0.31, 0.45, 0.6, 0.9],
                _ => [0.; 8],
            };
            let parts: [(u8, f32); 8] = match row {
                3 => [
                    (1, 0.2),
                    (2, 0.2),
                    (2, 0.55),
                    (2, 0.9),
                    (2, 1.3),
                    (2, 1.8),
                    (2, 2.4),
                    (2, 3.0),
                ],
                4 => [
                    (3, 0.9),
                    (3, 1.05),
                    (3, 1.2),
                    (3, 1.35),
                    (3, 1.5),
                    (3, 1.65),
                    (3, 2.5),
                    (5, 1.2),
                ],
                _ => [
                    (5, 0.8),
                    (6, 0.3),
                    (7, 0.2),
                    (7, 0.6),
                    (7, 1.0),
                    (7, 1.5),
                    (8, 1.0),
                    (8, 8.0),
                ],
            };
            let (mut t, mut k) = (0f32, 0);
            while k < 8 && t < 60. {
                t += DT;
                frame(&mut b, &mut s, None, whole);
                if let Some(f) = &mut fly {
                    let body = s.pixel(s.world_of(&b));
                    f.step(whole, body, unit, (-999., -999.), None, DT);
                    f.hunt(&mut b, &s, 8.5, false, DT);
                }
                let now = if row < 3 {
                    t >= times[k]
                } else {
                    b.meal.map_or(false, |m| {
                        m.phase > parts[k].0 || m.phase == parts[k].0 && m.t >= parts[k].1
                    })
                };
                if !now {
                    continue;
                }
                let mut pic = wall(light, (1920, 1080));
                put(&b, &mut s, &mut pic, (1920, 1080));
                if let Some(f) = &fly {
                    let n = crate::fly::SIZE;
                    let mut px = vec![0u8; n * n * 4];
                    let from = f.draw(unit, &mut px);
                    for y in 0..n {
                        for x in 0..n {
                            let (sx, sy) = (from.0 + x as i32, from.1 + y as i32);
                            if sx < 0 || sy < 0 || sx >= 1920 || sy >= 1080 {
                                continue;
                            }
                            let (o, z) = ((y * n + x) * 4, (sy as usize * 1920 + sx as usize) * 4);
                            for q in 0..3 {
                                pic[z + q] = (px[o + q] as u32
                                    + pic[z + q] as u32 * (255 - px[o + 3] as u32) / 255)
                                    .min(255) as u8;
                            }
                        }
                    }
                }
                // the run and the drop are seen from where they began
                let mid = if row == 2 {
                    (at.0 + 5. * unit * k as f32 / 2., at.1)
                } else if row == 1 {
                    (at.0, at.1 + 8. * unit)
                } else {
                    at
                };
                let mid = if row == 1 || row == 2 {
                    let p = s.pixel(b.place());
                    (p.0, p.1)
                } else if let (true, Some(f)) = (row > 2, &fly) {
                    let p = s.pixel(b.place());
                    let _ = mid;
                    ((p.0 + f.p.0) / 2., (p.1 + f.p.1) / 2.)
                } else {
                    let _ = mid;
                    at
                };
                let (x0, y0) = (
                    (mid.0.max(0.) as usize).saturating_sub(c / 2).min(1920 - c),
                    (mid.1.max(0.) as usize).saturating_sub(c / 2).min(1080 - c),
                );
                for y in 0..c {
                    let z = ((row * c + y) * w + (side * 8 + k) * c) * 4;
                    all[z..z + c * 4].copy_from_slice(&pic[((y0 + y) * 1920 + x0) * 4..][..c * 4]);
                    all[z..z + 4].copy_from_slice(&[128, 128, 128, 255]);
                }
                k += 1;
            }
        }
    }
    std::fs::write(file, all).unwrap();
}

/// do the two pieces cross, seen from above
fn cross(a: V, b: V, c: V, d: V) -> bool {
    let side = |p: V, q: V, r: V| (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0);
    side(a, b, c) * side(a, b, d) < 0. && side(c, d, a) * side(c, d, b) < 0.
}

/// twenty minutes of its life, the mouse rushing at it or creeping up now and then, and the cost
fn numbers(g: &crate::gl::Gl) {
    let whole = (1920, 1080);
    let (mut b, mut s) = born(g, 3, whole, UNIT, 0.9, -1.1);
    let (mut was, mut down): (Vec<V>, u8) = (vec![], 0);
    let (mut slid, mut worst, mut n) = (0f64, 0f32, 0u64);
    let (mut walk, mut feet, mut least) = (0u64, 0u64, 8u32);
    let mut crossed = [0u64; 3];
    let mut total = [0u64; 3];
    let (mut outside, mut tipsout, mut top) = (0, 0, 0f32);
    let mut acts = std::collections::BTreeMap::new();
    let (mut whirls, mut flights, mut long) = (0, 0, Vec::<f32>::new());
    let (mut last, mut began) = (Act::Hang, 0);
    let mut mouse = (-900f32, -900f32);
    let mut prev = None::<(f32, f32)>;
    let (mut amp, mut turns, mut secs, mut angle) = (0f32, 0f32, 0f32, None::<f32>);
    let (mut turn, mut zigzag, mut close, mut narrow) = (0f32, 0u64, 0u64, 360f32);
    let (mut spans, mut bodies) = (vec![], vec![]);
    let mut who = std::collections::BTreeMap::new();
    let (mut closed, mut near_frames) = (f32::MAX, 0);
    for i in 0..60 * 1200 {
        s.camera();
        let at = s.pixel(s.world_of(&b));
        let k = i % 2400;
        // every 40 s the mouse comes: a rush and away, or it stays beside it for eight seconds
        let stays = (i / 2400) % 2 == 1;
        if k == 1200 {
            let a = b.dice.from(-PI, PI);
            mouse = (at.0 + a.cos() * 400., at.1 + a.sin() * 400.);
        }
        if (1200..1215).contains(&k) {
            mouse = (
                mouse.0 + (at.0 - mouse.0) * 0.18,
                mouse.1 + (at.1 - mouse.1) * 0.18,
            );
        }
        if k == if stays { 1700 } else { 1230 } {
            mouse = (-900., -900.);
        }
        frame(
            &mut b,
            &mut s,
            if mouse.0 > -800. { Some(mouse) } else { None },
            whole,
        );
        if mouse.0 > -800. {
            let d = (at.0 - mouse.0).hypot(at.1 - mouse.1);
            closed = closed.min(d);
            near_frames += (d < 40.) as u64;
        }
        *acts.entry(format!("{:?}", b.act)).or_insert(0u64) += 1;
        if b.act != last {
            if b.act == Act::Whirl {
                whirls += 1;
                began = i;
            }
            if last == Act::Whirl {
                long.push((i - began) as f32 * DT);
            }
            if b.act == Act::Flee {
                flights += 1;
            }
            last = b.act;
        }
        let p = s.pixel(s.world_of(&b));
        if b.act == Act::Whirl && b.whirl >= 1. {
            // centre of the circle: where it hangs
            let c = s.pixel(b.pos);
            let (dx, dy) = (p.0 - c.0, p.1 - c.1);
            amp = amp.max(dx.hypot(dy));
            let a = dy.atan2(dx);
            if let Some(o) = angle {
                turns += around(a - o).abs();
                secs += DT;
            }
            angle = Some(a);
        } else {
            angle = None;
            if let Some(q) = prev {
                if b.act != Act::Whirl && b.whirl <= 0. {
                    top = top.max((p.0 - q.0).hypot(p.1 - q.1) * 60.);
                }
            }
        }
        prev = Some(p);
        if p.0 < 0. || p.1 < 0. || p.0 > 1920. || p.1 > 1080. {
            outside += 1;
        }
        let tips: Vec<V> = (0..8).map(|i| b.limbs()[i * 5 + 4].b).collect();
        if tips.iter().any(|t| {
            let q = s.pixel(*t);
            q.0 < 0. || q.1 < 0. || q.0 > 1920. || q.1 > 1080.
        }) {
            tipsout += 1;
        }
        let now = b.planted();
        if !was.is_empty() {
            for i in 0..8 {
                if now & down & 1 << i != 0 {
                    let d = (tips[i] - was[i]).len() * UNIT;
                    slid += d as f64;
                    worst = worst.max(d);
                    n += 1;
                }
            }
        }
        (was, down) = (tips, now);
        if matches!(b.act, Act::Walk | Act::Flee) {
            walk += 1;
            feet += now.count_ones() as u64;
            least = least.min(now.count_ones());
        }
        // thighs, knees and shins of different legs, seen as on the screen
        let seen: Vec<(V, V)> = b.limbs()[..40]
            .iter()
            .map(|l| {
                let (a, z) = (s.pixel(l.a), s.pixel(l.b));
                (V(a.0, a.1, 0.), V(z.0, z.1, 0.))
            })
            .collect();
        let hit = (0..8).any(|i| {
            (i + 1..8).any(|j| {
                (0..5).any(|p| {
                    (0..5).any(|q| {
                        cross(
                            seen[i * 5 + p].0,
                            seen[i * 5 + p].1,
                            seen[j * 5 + q].0,
                            seen[j * 5 + q].1,
                        )
                    })
                })
            })
        });
        // the shape of each leg as it is seen: how sharp its sharpest joint, and do two joints turn opposite ways
        let px = |v: V| {
            let q = s.pixel(v);
            V(q.0, q.1, 0.)
        };
        let mut z = false;
        for i in 0..8 {
            let l = &b.limbs()[i * 5..i * 5 + 5];
            let p: Vec<V> = l.iter().map(|x| px(x.a)).chain([px(l[4].b)]).collect();
            let (mut pos, mut neg) = (false, false);
            for n in 0..4 {
                let (u, v) = (p[n + 1] - p[n], p[n + 2] - p[n + 1]);
                let a = around(v.1.atan2(v.0) - u.1.atan2(u.0)).to_degrees();
                turn = turn.max(a.abs());
                pos |= a > 3.;
                neg |= a < -3.;
            }
            z |= pos && neg;
        }
        zigzag += z as u64;
        // neighbours on one side, seen from the middle of the body: their knees and their feet
        let mid = px(b.balls()[2].at);
        let way = |v: V| {
            let d = px(v) - mid;
            d.1.atan2(d.0)
        };
        let mut tight = false;
        for i in 0..6 {
            for (a, c) in [
                (b.limbs()[i * 5 + 1].a, b.limbs()[(i + 2) * 5 + 1].a),
                (b.limbs()[i * 5 + 4].b, b.limbs()[(i + 2) * 5 + 4].b),
            ] {
                let d = around(way(a) - way(c)).abs().to_degrees();
                narrow = narrow.min(d);
                tight |= d < 12.;
                if d < 12. {
                    *who.entry((i, i + 2, (b.limbs()[i * 5 + 1].a == a) as u8))
                        .or_insert(0u32) += 1;
                }
            }
        }
        close += tight as u64;
        if i % 30 == 0 {
            let feet: Vec<V> = (0..8).map(|i| px(b.limbs()[i * 5 + 4].b)).collect();
            spans.push(
                feet.iter()
                    .flat_map(|a| feet.iter().map(move |c| (*a - *c).len()))
                    .fold(0., f32::max),
            );
            let (a, c) = (b.balls()[0], b.balls()[1]);
            bodies.push((px(a.at + a.m[0] * a.half.0) - px(c.at - c.m[0] * c.half.0)).len());
        }
        let group = if b.whirl > 0. {
            1
        } else if matches!(b.act, Act::Walk | Act::Flee | Act::Turn) {
            2
        } else {
            0
        };
        crossed[group] += hit as u64;
        total[group] += 1;
    }
    spans.sort_by(|a, b| a.total_cmp(b));
    bodies.sort_by(|a, b| a.total_cmp(b));
    let all = (60 * 1200) as f32;
    println!("legs as seen: sharpest joint {turn:.0} degrees; frames with a zigzag {:.2} %; frames with two neighbours closer than 12 degrees {:.2} % (narrowest {narrow:.0})", zigzag as f32 * 100. / all, close as f32 * 100. / all);
    println!("span over the feet, px: median {:.0} (from {:.0} to {:.0}); body {:.0} px; thickness of a leg 1.7 (thigh) to 1.0 (toe) px", spans[spans.len() / 2], spans[0], spans[spans.len() - 1], bodies[bodies.len() / 2]);
    if std::env::var("WHO").is_ok() {
        println!("close (leg, leg, knee?): {who:?}");
    }
    println!(
        "20 min, seconds in each state: {:?}",
        acts.iter()
            .map(|(k, v)| (k.clone(), *v / 60))
            .collect::<Vec<_>>()
    );
    println!(
        "standing feet slide: mean {:.4} px a frame, worst {worst:.2} px",
        slid / n.max(1) as f64
    );
    println!(
        "walking ({:.0} s): feet down mean {:.1}, least {least}; fastest {top:.0} px/s",
        walk as f32 * DT,
        feet as f32 / walk.max(1) as f32
    );
    for (name, k) in [("hanging", 0), ("whirling", 1), ("walking", 2)] {
        println!(
            "frames with crossing legs, {name}: {:.1} %",
            crossed[k] as f32 * 100. / total[k].max(1) as f32
        );
    }
    println!("whirls {whirls}, flights {flights}; whirl {:.1} turns a second, radius up to {amp:.0} px; lengths s {:?}", turns / (2. * PI) / secs.max(1e-3), long.iter().map(|x: &f32| (x * 10.).round() / 10.).collect::<Vec<_>>());
    println!("mouse: nearest {closed:.0} px, frames under 40 px {near_frames}");
    println!("frames off the screen: body {outside}, a foot {tipsout}");
    for (name, mode) in [("hanging", 0), ("walking", 1), ("whirling", 2)] {
        let (mut b, mut s) = born(g, 3, whole, UNIT, 0.9, -1.1);
        let frames = 600;
        frame(&mut b, &mut s, None, whole);
        if mode == 1 {
            b.act = Act::Walk;
            b.go_to(s.world(1800., 900.).unwrap());
        }
        let (start, clock) = (crate::sys::cpu(), std::time::Instant::now());
        for i in 0..frames {
            if mode == 2 {
                b.scare();
            }
            frame(&mut b, &mut s, None, whole);
            s.draw(&b, 4, (0, 0), None);
            std::hint::black_box(s.pixels());
            std::thread::sleep(std::time::Duration::from_secs_f32(
                ((i + 1) as f32 * DT - clock.elapsed().as_secs_f32()).max(0.),
            ));
        }
        println!(
            "load {name}, drawn every frame: {:.1} % of one core",
            (crate::sys::cpu() - start) / clock.elapsed().as_secs_f64() * 100.
        );
    }
}

pub fn check(mode: &str, file: &str) {
    let g = crate::sys::card();
    match mode {
        "look" => look(&g, file),
        "film" => film(&g, file),
        "life" => life(&g),
        "colors" => colors(&g, file),
        "knees" => knees(&g, file),
        "rest" => rest(&g),
        "modes" => modes(&g),
        "torn" => torn(&g, file),
        "trust" => trusts(&g),
        "first" => first(&g, file),
        "sheet" => whirl_sheet(&g, file),
        "stim" => stimuli(&g),
        "meals" => meals(&g),
        "acts" => acts(&g, file),
        _ => numbers(&g),
    }
}

/// ten minutes of each nature with a mouse that comes by in the same way for all of them
fn life(g: &crate::gl::Gl) {
    let whole = (1920, 1080);
    let span = 145.;
    for own in 0..7usize {
        let (mut b, mut s) = born(g, 11 + own as u64, whole, UNIT, 0.5, -FRAC_PI_2);
        let mut base = (960f32, 540f32);
        let (mut calm, mut whirl, mut point, mut off) = (0, 0, 0, 0);
        let (mut whirls, mut flights, mut moves, mut began, mut typed) = (0, 0, 0, -1f32, 0);
        let (mut late, mut last) = (Vec::new(), Act::Hang);
        for i in 0..36000 {
            let t = i as f32 * DT;
            s.camera();
            let sec = t % 60.;
            let minute = (t / 60.) as usize;
            if (sec - 19.).abs() < DT / 2. || (sec - 39.).abs() < DT / 2. {
                base = s.pixel(b.pos);
            }
            // towards the middle of the screen from wherever it hangs
            let way = {
                let d = (960. - base.0, 540. - base.1);
                let l = d.0.hypot(d.1).max(1.);
                (d.0 / l, d.1 / l)
            };
            let put = |k: f32| (base.0 + way.0 * k * span, base.1 + way.1 * k * span);
            let mouse = match minute {
                // a long stay right beside it
                4 if sec >= 20. && sec < 35. => put(0.5),
                // a quiet mouse not too near
                7 | 8 => put(1.5),
                6 => (960., 900.),
                _ if sec >= 20. && sec < 22. => put(0.8),
                _ if sec >= 40. && sec < 41. => {
                    let k = (sec - 40.) - 0.5;
                    (put(1.5).0 - way.1 * k * 900., put(1.5).1 + way.0 * k * 900.)
                }
                _ => (960., 900.),
            };
            if minute != 4 && minute != 7 && minute != 8 && (sec - 20.).abs() < DT / 2. {
                began = t;
            }
            let typing = if minute == 6 {
                Some(s.pixel(b.pos))
            } else {
                None
            };
            b.live(
                &s,
                &crate::beast::Ways {
                    trust: 0.,
                    mouse: Some(mouse),
                    whole,
                    click: None,
                    typing,
                    own,
                    only: 0,
                    dt: DT,
                },
            );
            s.step(&mut b, DT, None);
            if b.act != last {
                match b.act {
                    Act::Whirl => {
                        whirls += 1;
                        if began >= 0. && t - began < 3. {
                            late.push(t - began);
                            began = -1.;
                        }
                    }
                    Act::Flee => flights += 1,
                    Act::Walk => moves += 1,
                    Act::Fiddle if minute == 6 => typed += 1,
                    _ => {}
                }
                last = b.act;
            }
            calm += b.calm() as i32;
            whirl += (b.act == Act::Whirl) as i32;
            point += (b.pointing > 0.5) as i32;
            let p = s.pixel(b.place());
            off += (p.0 < 0. || p.1 < 0. || p.0 > 1920. || p.1 > 1080.) as i32;
        }
        println!("{}: calm {:.0} %, whirls {whirls} for {:.0} s, answers a mouse after {:.2} s, flights {flights}, walks by itself {moves}, leg to the mouse {:.0} s, fiddles while typed beside {typed}, off the screen {off}",
            crate::mind::SELVES[own], calm as f32 / 360., whirl as f32 * DT, late.iter().sum::<f32>() / late.len().max(1) as f32, point as f32 * DT);
    }
    // nobody about for an hour: how often it changes its corner
    let (mut b, mut s) = born(g, 29, whole, UNIT, 0.5, -FRAC_PI_2);
    let (mut last, mut at, mut calm) = (Act::Hang, Vec::new(), 0);
    let mut spots = Vec::new();
    for i in 0..216000 {
        s.camera();
        b.live(
            &s,
            &crate::beast::Ways {
                trust: 0.,
                mouse: None,
                whole,
                click: None,
                typing: None,
                own: 0,
                only: 0,
                dt: DT,
            },
        );
        s.step(&mut b, DT, None);
        if b.act == Act::Walk && last != Act::Walk {
            at.push(i as f32 * DT);
        }
        if b.act == Act::Hang && last == Act::Settle {
            let p = s.pixel(b.pos);
            spots.push(format!("{:.0},{:.0}", p.0, p.1));
        }
        last = b.act;
        calm += b.calm() as i32;
    }
    let gaps: Vec<f32> = at.windows(2).map(|w| w[1] - w[0]).collect();
    println!(
        "an hour alone: calm {:.1} %, moves {}, between them {:.0}..{:.0} s, places {}",
        calm as f32 / 2160.,
        at.len(),
        gaps.iter().cloned().fold(1e9, f32::min),
        gaps.iter().cloned().fold(0., f32::max),
        spots.join(" ")
    );
}

/// all the colours of the settings, on a light and on a dark wall
fn colors(g: &crate::gl::Gl, file: &str) {
    let c = 200usize;
    let (w, h) = (c * 9, c * 2);
    let whole = (1920, 1080);
    let mut all = vec![0u8; w * h * 4];
    for skin in 0..9 {
        for row in 0..2 {
            let (mut b, mut s) = born(
                g,
                3,
                whole,
                UNIT,
                if row == 0 { 0.9 } else { 0. },
                -FRAC_PI_2,
            );
            s.skin = skin;
            b.placed = true;
            for _ in 0..60 {
                frame(&mut b, &mut s, None, whole);
            }
            let mut cellp = wall(row == 0, (c, c));
            let p = s.pixel(b.place());
            let (a, t) = s.sheet();
            let (a, t) = (a as usize, t as usize);
            s.draw(&b, 4, (0, 0), None);
            let px = s.pixels();
            let (x0, y0) = (
                p.0 as i32 - (s.cell0.0 * s.cw) as i32 - c as i32 / 2,
                p.1 as i32 - (s.cell0.1 * s.cw * 2) as i32 - c as i32 / 2,
            );
            for y in 0..c {
                for x in 0..c {
                    let (sx, sy) = (x as i32 + x0, y as i32 + y0);
                    if sx < 0 || sy < 0 || sx >= a as i32 || sy >= t as i32 {
                        continue;
                    }
                    let o = ((t as i32 - 1 - sy) as usize * a + sx as usize) * 4;
                    let z = (y * c + x) * 4;
                    for k in 0..3 {
                        cellp[z + k] = (px[o + k] as u32
                            + cellp[z + k] as u32 * (255 - px[o + 3] as u32) / 255)
                            .min(255) as u8;
                    }
                }
            }
            for y in 0..c {
                let o = ((row * c + y) * w + skin * c) * 4;
                all[o..o + c * 4].copy_from_slice(&cellp[y * c * 4..(y + 1) * c * 4]);
            }
        }
    }
    std::fs::write(file, all).unwrap();
}

/// a minute of sitting still, drawn by the rule of the program, against the house spider
fn rest(g: &crate::gl::Gl) {
    for kind in [
        crate::house::KIND,
        crate::pholcus::KIND,
        crate::house::KIND,
        crate::pholcus::KIND,
    ] {
        let mut b = crate::desk::beast(kind, 5);
        let mut s = Stage::new(g.clone(), &*b, 2);
        let unit = if kind == crate::house::KIND {
            crate::house::UNIT
        } else {
            UNIT
        };
        s.size(1920, 1080, crate::desk::cell(kind, unit), unit);
        s.noisy = false;
        let mut m = crate::mind::Mind::new(9);
        m.real = true;
        let (w, h) = s.sheet();
        let mut px = vec![0u8; (w * h * 4) as usize];
        let (mut painted, mut drawn, mut calm) = (-9f32, 0, 0);
        let mut spent = 0.;
        for i in 0..4200 {
            let t = i as f32 * DT;
            let from = std::time::Instant::now();
            m.step(
                kind as usize,
                15,
                0,
                &mut *b,
                &mut s,
                (-999., -999.),
                (1920, 1080),
                None,
                DT,
            );
            s.step(&mut *b, DT, None);
            if !b.calm() || t - painted > if b.thin() && b.calm() { 2. } else { 0.21 } {
                painted = t;
                s.draw(&*b, 4, (0, 0), None);
                s.earlier(&mut px);
                if i >= 600 {
                    drawn += 1;
                }
            }
            if i >= 600 {
                spent += from.elapsed().as_secs_f32();
                calm += b.calm() as i32;
            }
        }
        println!(
            "{}: canvas {} x {}, calm {:.0} %, pictures a second {:.1}, work {:.2} % of a core",
            crate::desk::WHO[kind as usize],
            s.sheet().0,
            s.sheet().1,
            calm as f32 / 36.,
            drawn as f32 / 60.,
            spent / 60. * 100.
        );
    }
}

/// two minutes of each thing it can be told to do, with a mouse that comes near now and then
fn modes(g: &crate::gl::Gl) {
    let whole = (1920, 1080);
    for only in [2, 3, 4, 7] {
        let (mut b, mut s) = born(g, 5, whole, UNIT, 0.5, -FRAC_PI_2);
        let (mut whirl, mut go, mut still, mut moves, mut last) = (0, 0, 0, 0, Act::Hang);
        for i in 0..7200 {
            s.camera();
            let at = s.pixel(b.pos);
            let near = (i / 60) % 30 >= 25;
            let mouse = if near {
                (at.0 + 100., at.1 + 80.)
            } else {
                (960., 900.)
            };
            b.live(
                &s,
                &crate::beast::Ways {
                    trust: 0.,
                    mouse: Some(mouse),
                    whole,
                    click: None,
                    typing: None,
                    own: 0,
                    only,
                    dt: DT,
                },
            );
            s.step(&mut b, DT, None);
            if matches!(b.act, Act::Walk | Act::Flee) && !matches!(last, Act::Walk | Act::Flee) {
                moves += 1;
            }
            last = b.act;
            whirl += (b.act == Act::Whirl) as i32;
            go += matches!(b.act, Act::Walk | Act::Flee | Act::Turn) as i32;
            still += b.calm() as i32;
        }
        println!(
            "told {only}: whirls {:.0} %, goes {:.0} %, sits still {:.0} %, sets off {moves} times",
            whirl as f32 / 72.,
            go as f32 / 72.,
            still as f32 / 72.
        );
    }
}

/// the first three minutes of the two small ones, second by second: a quiet mouse, a restless one, none at all; and a sheet of pictures
fn first(g: &crate::gl::Gl, file: &str) {
    let whole = (1920, 1080);
    let (cw_, ch) = (320usize, 260usize);
    let columns = 7usize;
    let mut sheet = vec![40u8; cw_ * columns * ch * 4 * 4];
    let mut row = 0;
    for kind in [crate::house::KIND, crate::pholcus::KIND] {
        for (what, name) in ["a quiet mouse", "a restless mouse", "no mouse"]
            .iter()
            .enumerate()
        {
            let mut b = crate::desk::beast(kind, 5);
            b.jerky(true);
            let house = kind == crate::house::KIND;
            let unit = if house { crate::house::UNIT } else { UNIT };
            let mut s = Stage::new(g.clone(), &*b, 2);
            s.size(whole.0, whole.1, crate::desk::cell(kind, unit), unit);
            s.behind(0.8);
            let span = if house {
                crate::house::WIDE * unit
            } else {
                14.5 * unit
            };
            let mut web = if house {
                Some(crate::web::Web::funnel(
                    7,
                    whole,
                    (false, true),
                    1040.,
                    s.unit * crate::house::WIDE,
                ))
            } else {
                None
            };
            if let Some(q) = web.as_mut() {
                q.grown = 0.;
            }
            let mut m = crate::mind::Mind::new(9);
            m.real = true;
            m.show = true;
            let mut fly: Option<crate::fly::Fly> = None;
            let (mut last, mut lines) = (String::new(), Vec::new());
            let mut shots: Vec<usize> = Vec::new();
            let mut taken = 0;
            let mut due = 90usize;
            let mut rest_at = (960f32, 540f32);
            for i in 0..10800usize {
                let t = i as f32 * DT;
                s.camera();
                let me = s.pixel(s.world_of(&*b));
                if (i % 600) == 0 {
                    rest_at = (me.0.clamp(100., 1820.), me.1.clamp(100., 980.));
                }
                let toward = if rest_at.0 < 960. { 1. } else { -1. };
                let mouse = match what {
                    0 => Some(if t > 45. && t < 85. {
                        (rest_at.0 + toward * 1.3 * span, rest_at.1 + 0.3 * span)
                    } else {
                        (960., 500.)
                    }),
                    1 => Some({
                        let k = t % 13.;
                        if k < 0.7 {
                            (
                                rest_at.0 + toward * (1.0 + k) * span,
                                rest_at.1 + (k - 0.35) * 500.,
                            )
                        } else {
                            (960., 500.)
                        }
                    }),
                    _ => None,
                };
                m.den = crate::web::den(&web);
                let gone = (-4000., -4000.);
                m.step(
                    kind as usize,
                    15,
                    0,
                    &mut *b,
                    &mut s,
                    mouse.unwrap_or(gone),
                    whole,
                    None,
                    DT,
                );
                if let Some(q) = web.as_mut() {
                    q.grown = m.silk;
                }
                if b.call_fly() && fly.is_none() {
                    let mut f = crate::fly::Fly::new(31, whole, false);
                    f.drawn_in();
                    fly = Some(f);
                    lines.push(format!("{}:fly", t as i32));
                }
                if let Some(f) = fly.as_mut() {
                    s.camera();
                    let near = s.pixel(s.world_of(&*b));
                    f.step(whole, near, s.unit, mouse.unwrap_or(gone), None, DT);
                    if !matches!(
                        crate::mind::WANT.load(std::sync::atomic::Ordering::Relaxed),
                        2 | 3 | 8
                    ) {
                        f.hunt(&mut *b, &s, 9., false, DT);
                    } else {
                        f.carry(&mut *b, &s, false, false, DT);
                    }
                    if f.does == crate::fly::Does::Gone {
                        lines.push(format!(
                            "{}:fly {}",
                            t as i32,
                            if f.eaten >= 1. { "eaten" } else { "gone" }
                        ));
                        fly = None;
                    }
                }
                s.step(&mut *b, DT, None);
                if i % 60 == 30 {
                    let now = m.scene().unwrap_or_else(|| b.mood());
                    let p = s.pixel(b.place());
                    let off = p.0 < 0. || p.0 > 1920. || p.1 < 0. || p.1 > 1080.;
                    let now = format!("{now}{}", if off { " (off screen)" } else { "" });
                    if now != last {
                        lines.push(format!("{}:{now}", t as i32));
                        last = now;
                        due = due.min(i + 100).max(i);
                        if shots.len() < 40 {
                            shots.push(i + 100);
                        }
                    }
                }
                // pictures of the quiet and the absent mouse, one row each: at set seconds
                let at: &[usize] = if house {
                    if what == 0 {
                        &[4, 9, 15, 22, 40, 60, 100]
                    } else {
                        &[4, 9, 24, 34, 50, 75, 130]
                    }
                } else if what == 0 {
                    &[3, 26, 47, 53, 90, 96, 100]
                } else {
                    &[3, 14, 27, 41, 66, 92, 135]
                };
                if what != 2 && taken < columns && i == at[taken] * 60 {
                    let p = s.pixel(b.place());
                    let (x0, y0) = (p.0 as i32 - cw_ as i32 / 2, p.1 as i32 - ch as i32 / 2);
                    let mut cellp: Vec<u8> = (0..cw_ * ch)
                        .flat_map(|k| {
                            let (x, y) = (x0 + (k % cw_) as i32, y0 + (k / cw_) as i32);
                            if x < 0 || y < 0 || x >= 1920 || y >= 1080 {
                                [20, 20, 90, 255]
                            } else {
                                [205, 208, 212, 255]
                            }
                        })
                        .collect();
                    let mut lay = |px: &[u8], w: i32, h: i32, at: (i32, i32), up: bool| {
                        for y in 0..ch as i32 {
                            for x in 0..cw_ as i32 {
                                let (sx, sy) = (x + x0 - at.0, y + y0 - at.1);
                                let (gx, gy) = (x + x0, y + y0);
                                if sx < 0
                                    || sy < 0
                                    || sx >= w
                                    || sy >= h
                                    || gx < 0
                                    || gy < 0
                                    || gx >= 1920
                                    || gy >= 1080
                                {
                                    continue;
                                }
                                let o =
                                    (((if up { h - 1 - sy } else { sy }) * w + sx) * 4) as usize;
                                let z = ((y * cw_ as i32 + x) * 4) as usize;
                                for k in 0..3 {
                                    cellp[z + k] = (px[o + k] as u32
                                        + cellp[z + k] as u32 * (255 - px[o + 3] as u32) / 255)
                                        .min(255)
                                        as u8;
                                }
                            }
                        }
                    };
                    if let Some(q) = web.as_mut() {
                        let mut px = vec![0u8; q.w * q.h * 4];
                        q.draw(&mut px);
                        lay(&px, q.w as i32, q.h as i32, q.at(), false);
                    }
                    s.draw(&*b, 4, (0, 0), None);
                    let (a, th) = s.sheet();
                    let px = s.pixels();
                    lay(&px, a, th, (s.cell0.0 * s.cw, s.cell0.1 * s.cw * 2), true);
                    if let Some(f) = fly.as_ref() {
                        let n = crate::fly::SIZE;
                        let mut px = vec![0u8; n * n * 4];
                        let c = f.draw(s.unit, &mut px);
                        lay(&px, n as i32, n as i32, c, false);
                    }
                    for y in 0..ch {
                        let o = ((row * ch + y) * cw_ * columns + taken * cw_) * 4;
                        sheet[o..o + (cw_ - 2) * 4]
                            .copy_from_slice(&cellp[y * cw_ * 4..(y * cw_ + cw_ - 2) * 4]);
                    }
                    taken += 1;
                }
            }
            println!(
                "{}, {name}: {}",
                crate::desk::WHO[kind as usize],
                lines.join(" · ")
            );
            if what != 2 {
                row += 1;
            }
        }
    }
    std::fs::write(file, sheet).unwrap();
}

/// the cellar spider coming out of letters and in a fright: the signs at falling strength, dark wall and light
fn torn(g: &crate::gl::Gl, file: &str) {
    let c = 200usize;
    let (w, h) = (c * 5, c * 2);
    let whole = (1920, 1080);
    let mut all = vec![0u8; w * h * 4];
    for row in 0..2 {
        let (mut b, mut s) = born(
            g,
            3,
            whole,
            UNIT,
            if row == 0 { 0.1 } else { 0.9 },
            -FRAC_PI_2,
        );
        b.placed = true;
        for _ in 0..60 {
            frame(&mut b, &mut s, None, whole);
        }
        for (i, k) in [1.7f32, 1.0, 0.6, 0.3, 0.].iter().enumerate() {
            s.torn = *k;
            let mut cellp = wall(row == 1, (c, c));
            let p = s.pixel(b.place());
            let (a, t) = (s.sheet().0 as usize, s.sheet().1 as usize);
            s.draw(&b, 4, (0, 0), None);
            let px = s.pixels();
            let (x0, y0) = (
                p.0 as i32 - (s.cell0.0 * s.cw) as i32 - c as i32 / 2,
                p.1 as i32 - (s.cell0.1 * s.cw * 2) as i32 - c as i32 / 2,
            );
            for y in 0..c {
                for x in 0..c {
                    let (sx, sy) = (x as i32 + x0, y as i32 + y0);
                    if sx < 0 || sy < 0 || sx >= a as i32 || sy >= t as i32 {
                        continue;
                    }
                    let o = ((t as i32 - 1 - sy) as usize * a + sx as usize) * 4;
                    let z = (y * c + x) * 4;
                    for q in 0..3 {
                        cellp[z + q] = (px[o + q] as u32
                            + cellp[z + q] as u32 * (255 - px[o + 3] as u32) / 255)
                            .min(255) as u8;
                    }
                }
            }
            for y in 0..c {
                let o = ((row * c + y) * w + i * c) * 4;
                all[o..o + c * 4].copy_from_slice(&cellp[y * c * 4..(y + 1) * c * 4]);
            }
        }
    }
    std::fs::write(file, all).unwrap();
}

/// ten minutes each: a quiet mouse beside it, one that keeps rushing at it
fn trusts(g: &crate::gl::Gl) {
    let whole = (1920, 1080);
    for (what, name) in ["quiet beside it", "restless", "none"].iter().enumerate() {
        for own in [0, 3] {
            let mut b = crate::desk::beast(crate::pholcus::KIND, 5);
            let mut s = Stage::new(g.clone(), &*b, 2);
            s.size(whole.0, whole.1, 3, UNIT);
            let mut m = crate::mind::Mind::new(9);
            let (mut whirls, mut was) = (0, false);
            let mut at = (960., 540.);
            let mut goal = at;
            for i in 0..36000 {
                let t = i as f32 * DT;
                s.camera();
                if i % 1800 == 0 {
                    goal = s.pixel(s.world_of(&*b));
                    if i == 0 {
                        at = goal;
                    }
                }
                at = (
                    at.0 + (goal.0 - at.0).clamp(-40. * DT, 40. * DT),
                    at.1 + (goal.1 - at.1).clamp(-40. * DT, 40. * DT),
                );
                let side = if at.0 < 960. { 1. } else { -1. };
                let mouse = match what {
                    0 => (at.0 + side * 200., at.1 + 60.),
                    1 => {
                        if t % 20. < 1. {
                            (at.0 + side * 60., at.1)
                        } else {
                            (960., 900.)
                        }
                    }
                    _ => (-4000., -4000.),
                };
                m.step(
                    crate::pholcus::KIND as usize,
                    15,
                    own,
                    &mut *b,
                    &mut s,
                    mouse,
                    whole,
                    None,
                    DT,
                );
                s.step(&mut *b, DT, None);
                let now = b.mood().starts_with("Whirl");
                whirls += (now && !was) as i32;
                was = now;
            }
            println!(
                "mouse {name}, nature {own}: trust {:.0} %, whirls {whirls}",
                m.trust * 100.
            );
        }
    }
}

/// the golden knees beside its own colours at sizes 10 and 20, on a light and on a dark wall: 8 pictures of 320 x 320
fn knees(g: &crate::gl::Gl, file: &str) {
    let c = 320usize;
    let whole = (1920, 1080);
    let mut all = vec![0u8; c * 4 * c * 2 * 4];
    for row in 0..2 {
        for (col, (skin, unit)) in [(4, 10.), (0, 10.), (4, 20.), (0, 20.)]
            .into_iter()
            .enumerate()
        {
            let (mut b, mut s) = born(
                g,
                3,
                whole,
                unit,
                if row == 0 { 0.9 } else { 0. },
                -FRAC_PI_2,
            );
            s.skin = skin;
            b.placed = true;
            for _ in 0..60 {
                frame(&mut b, &mut s, None, whole);
            }
            let mut cellp = wall(row == 0, (c, c));
            let p = s.pixel(b.place());
            let (a, t) = (s.sheet().0 as usize, s.sheet().1 as usize);
            s.draw(&b, 4, (0, 0), None);
            let px = s.pixels();
            let (x0, y0) = (
                p.0 as i32 - s.cell0.0 * s.cw - c as i32 / 2,
                p.1 as i32 - s.cell0.1 * s.cw * 2 - c as i32 / 2,
            );
            for y in 0..c {
                for x in 0..c {
                    let (sx, sy) = (x as i32 + x0, y as i32 + y0);
                    if sx < 0 || sy < 0 || sx >= a as i32 || sy >= t as i32 {
                        continue;
                    }
                    let o = ((t as i32 - 1 - sy) as usize * a + sx as usize) * 4;
                    let z = (y * c + x) * 4;
                    for k in 0..3 {
                        cellp[z + k] = (px[o + k] as u32
                            + cellp[z + k] as u32 * (255 - px[o + 3] as u32) / 255)
                            .min(255) as u8;
                    }
                }
            }
            for y in 0..c {
                let z = ((row * c + y) * c * 4 + col * c) * 4;
                all[z..z + c * 4].copy_from_slice(&cellp[y * c * 4..][..c * 4]);
            }
        }
    }
    std::fs::write(file, all).unwrap();
}
