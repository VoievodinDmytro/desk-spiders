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
        "rest" => rest(&g),
        "modes" => modes(&g),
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
