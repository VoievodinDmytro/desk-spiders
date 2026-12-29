// Pictures and numbers of the house spider: --house look|film|numbers <file>
use crate::beast::Animal;
use crate::house::{born, Act, Life, UNIT};
use crate::math::*;
use crate::stage::Stage;

const W: usize = 960;
const H: usize = 600;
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

/// every frame raw BGRA, W x H
fn film(g: &crate::gl::Gl, file: &str) {
    use std::io::Write;
    let whole = (W as i32, H as i32);
    let (mut b, mut s) = born(g, 3, whole, UNIT, 0.9, -1.1);
    let mut life = Life::new(11);
    let mut out = std::io::BufWriter::new(std::fs::File::create(file).unwrap());
    let (mut last, mut mouse) = (Act::Sit, (900f32, 560f32));
    let mut bolt: Option<(f32, f32, f32)> = None;
    for i in 0..60 * 16 {
        s.camera();
        let at = s.pixel(s.world_of(&b));
        // at the ninth second the mouse rushes at it
        if i == 540 {
            bolt = Some(((at.0 - mouse.0) / 14., (at.1 - mouse.1) / 14., 0.));
        }
        if let Some((dx, dy, n)) = &mut bolt {
            if *n < 13. {
                mouse = (mouse.0 + *dx, mouse.1 + *dy);
                *n += 1.;
            }
        }
        life.step(&mut b, &mut s, Some(mouse), whole, false, DT);
        s.step(&mut b, DT, None);
        if life.act != last {
            println!("frame {i}: {:?} at {:.0} {:.0}", life.act, at.0, at.1);
            last = life.act;
        }
        let mut pic = wall(true, (W, H));
        put(&b, &mut s, &mut pic, (W, H));
        for y in -5i32..=5 {
            for x in -5i32..=5 {
                let (px, py) = (mouse.0 as i32 + x, mouse.1 as i32 + y);
                if x * x + y * y <= 25 && px >= 0 && py >= 0 && px < W as i32 && py < H as i32 {
                    let z = (py as usize * W + px as usize) * 4;
                    pic[z..z + 3].copy_from_slice(&[40, 40, 220]);
                }
            }
        }
        out.write_all(&pic).unwrap();
    }
}

/// light above and dark below, at the size it has on the screen: letters of 4, 3 and 2 pixels, then other leans with the letters of 2
fn look(g: &crate::gl::Gl, file: &str) {
    let c = 130usize;
    let cases = [(4, 18.), (3, 18.), (2, 18.), (2, 0.), (2, 10.)];
    let (w, h) = (c * cases.len(), c * 2);
    let mut all = vec![0u8; w * h * 4];
    for (row, light) in [true, false].into_iter().enumerate() {
        for (col, (cell, lean)) in cases.into_iter().enumerate() {
            let (mut b, mut s) = born(
                g,
                3,
                (c as i32, c as i32),
                UNIT,
                if light { 0.9 } else { 0. },
                1.25,
            );
            s.size(c as i32, c as i32, cell, UNIT);
            s.lean = Some(lean);
            let mut life = Life::new(1);
            for _ in 0..90 {
                life.step(&mut b, &mut s, None, (c as i32, c as i32), false, DT);
                s.step(&mut b, DT, None);
            }
            let mut pic = wall(light, (c, c));
            put(&b, &mut s, &mut pic, (c, c));
            for y in 0..c {
                let z = ((row * c + y) * w + col * c) * 4;
                all[z..z + c * 4].copy_from_slice(&pic[y * c * 4..][..c * 4]);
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

/// the gait over ten minutes of its life with the mouse rushing at it now and then, and the cost at rest and on the run
fn numbers(g: &crate::gl::Gl) {
    let whole = (1920, 1080);
    let (mut b, mut s) = born(g, 3, whole, UNIT, 0.9, -1.1);
    let mut life = Life::new(5);
    let (mut was, mut down): (Vec<V>, u8) = (vec![], 0);
    let (mut slid, mut worst, mut n, mut over) = (0f64, 0f32, 0u64, 0u64);
    let mut crossing = [0u64; 3];
    let mut stick = [0u64; 2];
    let mut danced = [[0u64; 2]; 3];
    let (mut run, mut feet, mut least, mut crossed, mut still) = (0u64, 0u64, 8u32, 0u64, 0u64);
    let (mut frights, mut flights, mut far) = (0, 0, vec![]);
    let (mut from, mut last) = ((0f32, 0f32), Act::Sit);
    let (mut top, mut outside) = (0f32, 0);
    let mut mouse = (-500f32, -500f32);
    let mut prev = None::<(f32, f32)>;
    let (mut rushed, mut off_at, mut delays, mut flee_top) = (0, (0f32, 0f32), vec![], vec![]);
    let mut peak = 0f32;
    for i in 0..60 * 600 {
        s.camera();
        let at = s.pixel(s.world_of(&b));
        // every 40 s the mouse comes at it from somewhere, in a fifth of a second
        let k = i % 2400;
        if k == 1200 {
            let a = life.dice.from(-3.14, 3.14);
            mouse = (at.0 + a.cos() * 450., at.1 + a.sin() * 450.);
            frights += 1;
            rushed = i;
            off_at = at;
        }
        if rushed > 0 && (at.0 - off_at.0).hypot(at.1 - off_at.1) > 0.25 * 6.07 * UNIT {
            delays.push((i - rushed) as f32 * DT);
            rushed = 0;
        }
        let near = (1200..1214).contains(&k);
        if near {
            mouse = (
                mouse.0 + (at.0 - mouse.0) * 0.2,
                mouse.1 + (at.1 - mouse.1) * 0.2,
            );
        }
        if k == 1300 {
            mouse = (-500., -500.);
        }
        life.step(
            &mut b,
            &mut s,
            if mouse.0 > -400. { Some(mouse) } else { None },
            whole,
            false,
            DT,
        );
        s.step(&mut b, DT, None);
        if life.act != last {
            if life.act == Act::Flee {
                from = at;
                flights += 1;
            }
            if last == Act::Flee {
                flee_top.push(peak / (6.07 * UNIT));
                peak = 0.;
                far.push((at.0 - from.0).hypot(at.1 - from.1) / (6.07 * UNIT));
            }
            last = life.act;
        }
        if let Some(p) = prev {
            let v = (at.0 - p.0).hypot(at.1 - p.1) * 60.;
            top = top.max(v);
            if life.act == Act::Flee {
                peak = peak.max(v);
            }
        }
        prev = Some(at);
        if at.0 < 0. || at.1 < 0. || at.0 > 1920. || at.1 > 1080. {
            outside += 1;
        }
        let tips: Vec<V> = (0..8).map(|i| b.limbs()[i * 5 + 4].a).collect();
        let now = b.planted();
        if !was.is_empty() {
            for i in 0..8 {
                if now & down & 1 << i != 0
                    && !(life.act == Act::Sleep
                        || life.act == Act::Dance && life.dance == 1 && i < 2)
                {
                    let d = (tips[i] - was[i]).flat().len() * UNIT;
                    slid += d as f64;
                    worst = worst.max(d);
                    if d > 13.4 && std::env::var("SLIDE").is_ok() {
                        println!("slide {d:.1} px leg {i} {:?} frame {}", life.act, n);
                    }
                    n += 1;
                    over += (d > 1.) as u64;
                }
            }
        }
        (was, down) = (tips, now);
        if matches!(life.act, Act::Run | Act::Flee) {
            run += 1;
            feet += now.count_ones() as u64;
            least = least.min(now.count_ones());
        } else {
            still += 1;
        }
        // thighs and shins of different legs; the hips are under the body
        let l = b.limbs();
        // on the run, is a front leg seen as a straight stick: the knee off the line from hip to ankle by less than a tenth of it, the lean of the eye counted
        if matches!(life.act, Act::Run | Act::Flee) {
            for i in 0..2 {
                let seen = |p: V| (p.0, p.1 + 0.325 * p.2);
                let (a, k, z) = (seen(l[i * 5].a), seen(l[i * 5 + 1].b), seen(l[i * 5 + 3].b));
                let (d, e) = ((z.0 - a.0, z.1 - a.1), (k.0 - a.0, k.1 - a.1));
                let long = d.0.hypot(d.1).max(1e-3);
                stick[0] += ((d.0 * e.1 - d.1 * e.0).abs() / long < 0.1 * long) as u64;
                stick[1] += 1;
            }
        }
        if (0..8).any(|i| {
            (i + 1..8).any(|j| {
                (1..4).any(|p| {
                    (1..4).any(|q| {
                        cross(
                            l[i * 5 + p].a,
                            l[i * 5 + p].b,
                            l[j * 5 + q].a,
                            l[j * 5 + q].b,
                        )
                    })
                })
            })
        }) {
            crossed += 1;
            match life.act {
                Act::Run | Act::Flee => crossing[0] += 1,
                Act::Dance | Act::Sleep => crossing[1] += 1,
                _ => crossing[2] += 1,
            }
        }
        if life.act == Act::Dance {
            let d = life.dance as usize - 1;
            danced[d][0] += 1;
            if (0..8).any(|i| {
                (i + 1..8).any(|j| {
                    (1..4).any(|p| {
                        (1..4).any(|q| {
                            cross(
                                l[i * 5 + p].a,
                                l[i * 5 + p].b,
                                l[j * 5 + q].a,
                                l[j * 5 + q].b,
                            )
                        })
                    })
                })
            }) {
                danced[d][1] += 1;
            }
        }
    }
    println!("standing feet slide: mean {:.3} px a frame, worst {worst:.1} px, over 1 px {:.3} % of the time", slid / n.max(1) as f64, over as f32 * 100. / n.max(1) as f32);
    println!(
        "on the run ({:.0} s): feet down mean {:.1}, least {least}",
        run as f32 * DT,
        feet as f32 / run.max(1) as f32
    );
    println!(
        "frames with legs of two sides or pairs crossing: {:.2} %",
        crossed as f32 * 100. / (run + still) as f32
    );
    println!("  of them on the run {:.2} % of the running frames; frames: run {}, dance or sleep {}, else {}", crossing[0] as f32 * 100. / run.max(1) as f32, crossing[0], crossing[1], crossing[2]);
    println!(
        "  crossing in the dances (drums, treads, sways): {:?} of {:?} frames",
        danced.map(|d| d[1]),
        danced.map(|d| d[0])
    );
    println!(
        "  a front leg seen as a stick on the run: {:.1} %",
        stick[0] as f32 * 100. / stick[1].max(1) as f32
    );
    println!(
        "rushes of the mouse {frights}, flights {flights}, their length in spans {:?}",
        far.iter()
            .map(|x: &f32| (x * 10.).round() / 10.)
            .collect::<Vec<_>>()
    );
    delays.sort_by(|a, b| a.total_cmp(b));
    println!("from the start of a rush (it takes 0.23 s) to a quarter span gone: median {:.2} s, worst {:.2} s; flights in spans a second {:.1}", delays.get(delays.len() / 2).unwrap_or(&0.), delays.last().unwrap_or(&0.), flee_top.iter().sum::<f32>() / flee_top.len().max(1) as f32);
    println!("fastest {top:.0} px/s, frames off the screen {outside}");
    // a mouse that creeps up to it, 40 px a second: it must freeze and move off, not bolt
    let (mut b, mut s) = born(g, 4, whole, UNIT, 0.9, -1.1);
    let mut life = Life::new(9);
    life.step(&mut b, &mut s, None, whole, false, DT);
    let mut mouse = (700., 540.);
    let (mut acts, mut began) = (vec![], None);
    for i in 0..60 * 12 {
        s.camera();
        let at = s.pixel(s.world_of(&b));
        let d = (at.0 - mouse.0).hypot(at.1 - mouse.1).max(1.);
        if d > 70. {
            mouse = (
                mouse.0 + (at.0 - mouse.0) / d * 40. * DT,
                mouse.1 + (at.1 - mouse.1) / d * 40. * DT,
            );
        }
        life.step(&mut b, &mut s, Some(mouse), whole, false, DT);
        s.step(&mut b, DT, None);
        if acts.last().map_or(true, |a: &(Act, i32)| a.0 != life.act) {
            acts.push((life.act, i));
        }
        if life.act == Act::Back && began.is_none() {
            began = Some(at);
        }
    }
    println!("slow mouse: {acts:?}");
    for (name, moving) in [("at rest, drawn every frame", false), ("on the run", true)] {
        let (mut b, mut s) = born(g, 3, whole, UNIT, 0.9, -1.1);
        let frames = 1200;
        let (start, clock) = (crate::sys::cpu(), std::time::Instant::now());
        for i in 0..frames {
            s.camera();
            let side = if (i / 90) % 2 == 0 { 6. } else { -6. };
            let body = s.world_of(&b);
            if moving {
                b.drive(V(side, 0., 0.), 13., V(side, 0., 0.), 0.04);
            } else {
                b.drive(body, 0., body + V(1., 0., 0.), 0.04);
            }
            s.step(&mut b, DT, None);
            s.draw(&b, 4, (0, 0), None);
            std::hint::black_box(s.pixels());
            std::thread::sleep(std::time::Duration::from_secs_f32(
                ((i + 1) as f32 * DT - clock.elapsed().as_secs_f32()).max(0.),
            ));
        }
        println!(
            "{name}: {:.1} % of one core",
            (crate::sys::cpu() - start) / clock.elapsed().as_secs_f64() * 100.
        );
    }
}

pub fn check(mode: &str, file: &str) {
    let g = crate::sys::card();
    match mode {
        "look" => look(&g, file),
        "film" => film(&g, file),
        "natures" => natures(&g, file),
        "den" => den(&g, file),
        "dances" => dances(&g, file),
        "light" => light(&g, file),
        _ => numbers(&g),
    }
}

/// every nature and every "one thing": what it does in words and a strip of frames round a rush of the mouse
fn natures(g: &crate::gl::Gl, file: &str) {
    const NAMES: [&str; 7] = [
        "own", "evil", "kind", "coward", "curious", "clown", "sleepy",
    ];
    const C: usize = 150;
    let whole = (1920, 1080);
    let cases: [(usize, i32); 10] = [
        (0, 0),
        (1, 0),
        (3, 0),
        (4, 0),
        (5, 0),
        (6, 0),
        (0, 1),
        (0, 2),
        (0, 3),
        (0, 4),
    ];
    let marks = [-6i32, 14, 34, 54, 80, 130, 240, 400];
    let mut all = vec![0u8; C * marks.len() * C * cases.len() * 4];
    for (row, (nature, only)) in cases.into_iter().enumerate() {
        // ten minutes of each on its own, with a rush every half a minute
        let (mut b, mut s) = born(g, 3, whole, UNIT, 0.9, -1.1);
        let mut life = Life::new(21 + row as u64);
        life.nature(nature);
        life.only = only;
        let (mut time, mut counts) = ([0f32; 15], [0u32; 15]);
        let (mut last, mut mouse, mut rushes) = (Act::Sit, None::<(f32, f32)>, 0);
        let (mut edge, mut ends, mut aim) = (0f32, 0u32, (0f32, 0f32));
        for i in 0..60 * 600 {
            s.camera();
            let at = s.pixel(s.world_of(&b));
            let k = i % 3600;
            if k == 2400 {
                aim = at;
                mouse = Some((
                    at.0 + if at.0 < 960. { 420. } else { -420. },
                    at.1 + if at.1 < 540. { 120. } else { -120. },
                ));
                rushes += 1;
            }
            if let (Some(m), true) = (mouse, (2400..2414).contains(&k)) {
                mouse = Some((m.0 + (aim.0 - m.0) * 0.2, m.1 + (aim.1 - m.1) * 0.2));
            }
            if k == 2430 {
                mouse = None;
            }
            if only == 1 && mouse.is_none() {
                mouse = Some((960., 540.));
            }
            life.step(&mut b, &mut s, mouse, whole, false, DT);
            s.step(&mut b, DT, None);
            time[life.act as usize] += DT;
            if life.act != last {
                counts[life.act as usize] += 1;
                if last == Act::Flee {
                    edge += at.0.min(1920. - at.0).min(at.1).min(1080. - at.1);
                    ends += 1;
                }
                last = life.act;
            }
        }
        let n = |a: Act| (counts[a as usize], time[a as usize]);
        println!("{} only {only}: rushes {rushes}, flights {}, ends {:.0} px from an edge; sits {:.0} s of 600 in {} sits; runs {}, rears {} ({:.2} s each), peeks {}, circles {}, stalks {}, still {}, dances {}, sleeps {} ({:.0} s)",
            NAMES[nature], n(Act::Flee).0, edge / ends.max(1) as f32, n(Act::Sit).1, n(Act::Sit).0, n(Act::Run).0, n(Act::Rear).0, n(Act::Rear).1 / n(Act::Rear).0.max(1) as f32, n(Act::Peek).0, n(Act::Circle).0, n(Act::Stalk).0, n(Act::Still).0, n(Act::Dance).0, n(Act::Sleep).0, n(Act::Sleep).1);
        // the strip: one rush, the frames round it
        let (mut b, mut s) = born(g, 3, whole, UNIT, 0.9, -0.6);
        let mut life = Life::new(4);
        life.nature(nature);
        life.only = only;
        let start = 120i32;
        let mut mouse = None::<(f32, f32)>;
        let mut aim = (0f32, 0f32);
        for i in 0..start + marks[marks.len() - 1] + 1 {
            s.camera();
            let at = s.pixel(s.world_of(&b));
            let k = i - start;
            if k == 0 {
                aim = at;
                mouse = Some((at.0 + 300., at.1 + 90.));
            }
            if let (Some(m), true) = (mouse, (0..14).contains(&k)) {
                mouse = Some((m.0 + (aim.0 - m.0) * 0.2, m.1 + (aim.1 - m.1) * 0.2));
            }
            if k == 30 {
                mouse = None;
            }
            // the clown is shown at its game, which nobody rushing about would let it play
            if nature == 5 && k == -60 {
                while life.act != Act::Circle {
                    life.step(&mut b, &mut s, None, whole, false, DT);
                    s.step(&mut b, DT, None);
                    if life.act == Act::Sit {
                        life.hurry();
                    }
                }
            }
            life.step(
                &mut b,
                &mut s,
                if nature == 5 { None } else { mouse },
                whole,
                false,
                DT,
            );
            s.step(&mut b, DT, None);
            if let Some(col) = marks.iter().position(|m| *m == k) {
                let mut pic = wall(true, (1920, 1080));
                put(&b, &mut s, &mut pic, (1920, 1080));
                let at = s.pixel(s.world_of(&b));
                let (x0, y0) = (
                    (at.0 as i32 - C as i32 / 2).clamp(0, 1920 - C as i32) as usize,
                    (at.1 as i32 - C as i32 / 2).clamp(0, 1080 - C as i32) as usize,
                );
                for y in 0..C {
                    let z = ((row * C + y) * C * marks.len() + col * C) * 4;
                    all[z..z + C * 4].copy_from_slice(&pic[((y0 + y) * 1920 + x0) * 4..][..C * 4]);
                }
            }
        }
    }
    // somebody types at 1, 2.8 and 6 spans from it: the span is that of its legs
    for spans in [1.0f32, 2.8, 6.] {
        let (mut b, mut s) = born(g, 3, whole, UNIT, 0.9, -0.6);
        let mut life = Life::new(4);
        for _ in 0..30 {
            s.camera();
            life.step(&mut b, &mut s, None, whole, false, DT);
            s.step(&mut b, DT, None);
        }
        s.camera();
        let from = s.pixel(s.world_of(&b));
        let span = UNIT * crate::house::WIDE;
        let caret = (from.0 - spans * span, from.1);
        life.typing = Some(caret);
        let mut seen = Vec::new();
        for _ in 0..180 {
            s.camera();
            life.step(&mut b, &mut s, None, whole, false, DT);
            s.step(&mut b, DT, None);
            if seen.last() != Some(&life.act) {
                seen.push(life.act);
            }
        }
        let to = s.pixel(s.world_of(&b));
        println!(
            "typing {spans} spans away: {seen:?}, {:.0} -> {:.0} px from the caret",
            (from.0 - caret.0).hypot(from.1 - caret.1),
            (to.0 - caret.0).hypot(to.1 - caret.1)
        );
    }
    std::fs::write(file, all).unwrap();
}

/// how bright it comes out on a light and on a dark wall at several sizes of the slider: the mean of what it covers
fn light(g: &crate::gl::Gl, file: &str) {
    const C: usize = 260;
    let sizes = [10., 13., 16., 20., 25., 30.];
    let mut all = vec![0u8; C * sizes.len() * C * 2 * 4];
    for (row, light) in [true, false].into_iter().enumerate() {
        let mut line = String::new();
        for (col, unit) in sizes.into_iter().enumerate() {
            let (mut b, mut s) = born(
                g,
                3,
                (C as i32, C as i32),
                unit,
                if light { 0.9 } else { 0. },
                1.25,
            );
            let mut life = Life::new(1);
            for _ in 0..90 {
                life.step(&mut b, &mut s, None, (C as i32, C as i32), false, DT);
                s.step(&mut b, DT, None);
            }
            let bare = wall(light, (C, C));
            let mut pic = bare.clone();
            put(&b, &mut s, &mut pic, (C, C));
            let (mut sum, mut n) = (0f64, 0u32);
            for (p, q) in pic.chunks_exact(4).zip(bare.chunks_exact(4)) {
                if p.iter()
                    .zip(q)
                    .map(|(a, b)| a.abs_diff(*b) as u32)
                    .sum::<u32>()
                    > 45
                {
                    sum += (p[0] as f64 + p[1] as f64 + p[2] as f64) / 3.;
                    n += 1;
                }
            }
            line += &format!("  {unit}: {:.0}", sum / n.max(1) as f64);
            for y in 0..C {
                let z = ((row * C + y) * C * sizes.len() + col * C) * 4;
                all[z..z + C * 4].copy_from_slice(&pic[y * C * 4..][..C * 4]);
            }
        }
        println!(
            "{} wall, mean of its points by size:{line}",
            if light { "light" } else { "dark" }
        );
    }
    std::fs::write(file, all).unwrap();
}

/// the funnel in the upper right corner with it at home, on a light and on a dark wall: 600 x 300 each
fn den(g: &crate::gl::Gl, file: &str) {
    let whole = (1920, 1080);
    let mut all = vec![];
    for (light, level) in [
        (true, 0usize),
        (true, 1),
        (true, 2),
        (false, 0),
        (false, 1),
        (false, 2),
    ] {
        let level = crate::desk::WEBS[level] as u32;
        let (mut b, mut s) = born(g, 3, whole, UNIT, if light { 0.9 } else { 0. }, 2.3);
        let mut q =
            crate::web::Web::funnel(9, whole, (true, false), 1040., crate::house::WIDE * UNIT);
        let mut web = vec![0u8; q.w * q.h * 4];
        q.step((-999., -999.), false, DT);
        q.draw(&mut web);
        let mut mind = crate::mind::Mind::new(2);
        let web_ = Some(q);
        mind.den = crate::web::den(&web_);
        let q = web_.unwrap();
        // sent home by a mouse from below
        let mouse = (760., 700.);
        for i in 0..900 {
            s.camera();
            let m = if (60..74).contains(&i) {
                let at = s.pixel(s.world_of(&b));
                Some((
                    mouse.0 + (at.0 - mouse.0) * (i - 60) as f32 / 14.,
                    mouse.1 + (at.1 - mouse.1) * (i - 60) as f32 / 14.,
                ))
            } else {
                None
            };
            mind.step(
                6,
                15,
                0,
                &mut b,
                &mut s,
                m.unwrap_or((5000., 5000.)),
                whole,
                None,
                DT,
            );
            s.step(&mut b, DT, None);
        }
        let at = s.pixel(s.world_of(&b));
        let home = q.mouth();
        println!(
            "after a fright it is {:.0} px from the mouth of its funnel, ",
            (at.0 - home.0).hypot(at.1 - home.1)
        );
        let mut pic = wall(light, (1920, 1080));
        let (x0, y0) = q.at();
        for y in 0..q.h {
            for x in 0..q.w {
                let o = (y * q.w + x) * 4;
                let z = ((y0 as usize + y) * 1920 + x0 as usize + x) * 4;
                for c in 0..3 {
                    pic[z + c] = (web[o + c] as u32 * level / 255
                        + pic[z + c] as u32 * (255 - web[o + 3] as u32 * level / 255) / 255)
                        .min(255) as u8;
                }
            }
        }
        put(&b, &mut s, &mut pic, (1920, 1080));
        for y in 0..300 {
            all.extend_from_slice(&pic[(y * 1920 + 1320) * 4..][..600 * 4]);
        }
    }
    std::fs::write(file, all).unwrap();
}

/// ten minutes of every nature with the mouse away, at rest near by, and moving near by: how often it dances; then a strip of each dance
fn dances(g: &crate::gl::Gl, file: &str) {
    const NAMES: [&str; 7] = [
        "own", "evil", "kind", "coward", "curious", "clown", "sleepy",
    ];
    let whole = (1920, 1080);
    for nature in [0usize, 1, 3, 4, 5, 6] {
        let mut line = format!("{}:", NAMES[nature]);
        for case in 0..3 {
            let (mut b, mut s) = born(g, 3, whole, UNIT, 0.9, -1.1);
            let mut life = Life::new(31 + nature as u64);
            life.nature(nature);
            let (mut n, mut time, mut last, mut caught) = (0, 0f32, Act::Sit, 0);
            for i in 0..60 * 600 {
                s.camera();
                let at = s.pixel(s.world_of(&b));
                let t = i as f32 * DT;
                // none; circling two spans from it
                let mouse = match case {
                    0 => None,
                    _ => Some((at.0 + 170. * t.cos(), at.1 + 170. * t.sin())),
                };
                let mouse = if case == 1 {
                    Some((at.0 + 900. * if at.0 < 960. { 1. } else { -1. }, at.1))
                } else {
                    mouse
                };
                life.step(&mut b, &mut s, mouse, whole, false, DT);
                s.step(&mut b, DT, None);
                if life.act == Act::Dance {
                    time += DT;
                }
                if life.act != last {
                    if life.act == Act::Dance {
                        n += 1;
                    }
                    if last == Act::Dance && life.act == Act::Flinch {
                        caught += 1;
                    }
                    last = life.act;
                }
            }
            line += &format!(
                "  {} {n} dances {time:.0} s, caught {caught};",
                ["no mouse", "mouse far", "mouse moving near"][case]
            );
        }
        println!("{line}");
    }
    // caught: the mouse moves four spans off while it drums
    let (mut b, mut s) = born(g, 3, (1920, 1080), UNIT, 0.9, -1.1);
    let mut life = Life::new(3);
    life.only = 24;
    let (mut seen, mut began) = (vec![], None::<i32>);
    for i in 0..600 {
        s.camera();
        let at = s.pixel(s.world_of(&b));
        if began.is_none() && i > 60 && life.act == Act::Dance {
            began = Some(i);
        }
        let mouse = began.map(|b| (at.0 - 330. + (i - b) as f32 * 1.5, at.1));
        life.step(&mut b, &mut s, mouse, whole, false, DT);
        s.step(&mut b, DT, None);
        if let Some(b) = began {
            if seen.last() != Some(&life.act) {
                seen.push(life.act);
                if seen.len() < 5 {
                    println!(
                        "  {:.2} s after the mouse stirs: {:?}",
                        (i - b) as f32 * DT,
                        life.act
                    );
                }
            }
        }
    }
    // the strips: seven moments of each dance and of sleep, 110 x 110 each
    const C: usize = 110;
    let mut all = vec![0u8; C * 7 * C * 4 * 4];
    for (row, only) in [24, 25, 26, 3].into_iter().enumerate() {
        let (mut b, mut s) = born(g, 3, (1920, 1080), UNIT, 0.9, -0.6);
        let mut life = Life::new(4);
        life.only = only;
        life.hurry();
        for i in 0..400 {
            s.camera();
            life.step(&mut b, &mut s, None, whole, false, DT);
            s.step(&mut b, DT, None);
            let marks = if only == 3 {
                [1, 20, 40, 60, 100, 200, 399]
            } else if only == 25 {
                [1, 20, 40, 60, 80, 100, 120]
            } else if only == 26 {
                [20, 36, 52, 68, 84, 100, 116]
            } else {
                [20, 25, 30, 35, 40, 70, 85]
            };
            if let Some(col) = marks.iter().position(|m| *m == i) {
                let mut pic = wall(true, (1920, 1080));
                put(&b, &mut s, &mut pic, (1920, 1080));
                let at = s.pixel(s.world_of(&b));
                let (x0, y0) = (at.0 as usize - C / 2, at.1 as usize - C / 2);
                for y in 0..C {
                    let z = ((row * C + y) * C * 7 + col * C) * 4;
                    all[z..z + C * 4].copy_from_slice(&pic[((y0 + y) * 1920 + x0) * 4..][..C * 4]);
                }
            }
        }
    }
    std::fs::write(file, all).unwrap();
}

/// the funnel in the living loop: spun from nothing, torn by the mouse half way and when whole, torn from the menu, and moved to another corner
pub fn spinning(g: &crate::gl::Gl, file: &str) {
    use crate::{stage::Stage, web::Web};
    let whole = (1920, 1080);
    let dt = 1. / 60.;
    let mut b = crate::desk::beast(crate::house::KIND, 5);
    b.jerky(true);
    let mut s = Stage::new(g.clone(), &*b, 2);
    s.size(
        whole.0,
        whole.1,
        crate::desk::cell(crate::house::KIND, crate::house::UNIT),
        crate::house::UNIT,
    );
    s.behind(0.8);
    let span = crate::house::WIDE * s.unit;
    let mut web = Web::funnel(7, whole, (false, true), 1040., span);
    let mut m = crate::mind::Mind::new(9);
    m.real = true;
    let (cw, ch) = (300usize, 270usize);
    let mut sheet = vec![0u8; cw * 4 * ch * 2 * 4];
    let (mut taken, mut next) = (0, 0.02f32);
    let (mut faults, mut stood, mut idle, mut phase, mut since, mut sweep) =
        (0, 0f32, 0f32, 0, 0f32, 0f32);
    let (mut long, mut farthest) = (0f32, 0f32);
    let mut whole_foot = 0f32;
    let (mut worst_body, mut worst_toe) = (0f32, 0f32);
    let mut last = web.grown;
    let mut old = b.place();
    let mut notes: Vec<String> = vec![];
    let mut story: Vec<String> = vec![];
    for i in 0..60 * 400 {
        let t = i as f32 * dt;
        since += dt;
        sweep -= dt;
        let mouth = web.mouth();
        match phase {
            0 if i == 60 => {
                m.rip(1.);
                web.grown = 0.;
                last = 0.;
                phase = 1;
                since = 0.;
                story.push(format!("{t:.0} s: from nothing"));
            }
            1 if m.silk > 0.55 && since > 3. => {
                sweep = 1.8;
                phase = 2;
                since = 0.;
                story.push(format!(
                    "{t:.0} s: the mouse in the middle of the spinning at {:.0} %",
                    m.silk * 100.
                ));
            }
            2 if m.silk >= 1. && since > 6. => {
                story.push(format!("{t:.0} s: the mouse through the whole one"));
                sweep = 1.8;
                phase = 3;
                since = 0.;
            }
            3 if m.silk >= 1. && since > 8. => {
                web.tear();
                story.push(format!("{t:.0} s: torn from the menu"));
                phase = 4;
                since = 0.;
            }
            4 if m.silk >= 1. && since > 8. => {
                web = Web::funnel(7, whole, (true, true), 1040., span);
                web.grown = m.silk;
                phase = 5;
                since = 0.;
                story.push(format!("{t:.0} s: another corner"));
            }
            5 if m.silk >= 1. && since > 10. => {
                story.push(format!("{t:.0} s: all spun"));
                phase = 6;
                break;
            }
            _ => {}
        }
        // a sweep over the sheet, much faster than a hand that only passes
        let mouse = if sweep > 0. {
            (
                mouth.0 + (t * 14.).sin() * span * 1.2,
                mouth.1 + (t * 9.).cos() * span * 0.6,
            )
        } else {
            (960., 200.)
        };
        m.den = Some(web.mouth());
        m.tip = Some(web.tip());
        let go = m.step(
            crate::house::KIND as usize,
            15,
            0,
            &mut *b,
            &mut s,
            mouse,
            whole,
            None,
            dt,
        );
        s.step(&mut *b, dt, go);
        s.camera();
        web.step(mouse, false, dt);
        let lost = std::mem::take(&mut web.lost);
        if lost > 0. {
            m.rip(lost);
            story.push(format!("  {t:.1} s torn {:.0} %", lost * 100.));
            last = web.grown;
        }
        let paid = web.tip(); // where the thread ended while it was being paid out
        if (m.silk - web.grown).abs() > 0.006 || m.silk == 1. {
            web.grown = m.silk;
        }
        // the faults
        let p = b.place();
        let px = s.pixel(s.world_of(&*b));
        let far = (px.0 - web.mouth().0).hypot(px.1 - web.mouth().1);
        let moving = (p - old).len() / dt > 0.3;
        let mut fault = |what: String, faults: &mut i32| {
            *faults += 1;
            if notes.len() < 8 {
                notes.push(format!("{t:.1} s {what}, {}", b.mood()));
            }
        };
        // silk that grows with nobody at the end of it
        let end = paid;
        let from_end = (px.0 - end.0).hypot(px.1 - end.1) / span;
        if web.grown > last + 0.0001 && phase > 0 && web.grown < 1. {
            let toe = b
                .limbs()
                .iter()
                .filter(|l| l.ra > 0.0121)
                .map(|l| {
                    let f = s.pixel(l.b);
                    (f.0 - end.0).hypot(f.1 - end.1) / span
                })
                .fold(f32::MAX, f32::min);
            (worst_body, worst_toe) = (worst_body.max(from_end), worst_toe.max(toe));
            // the start of the next thread may be far from the end of the one before
            if far > 2.3 * span {
                fault(
                    format!(
                        "the thread by itself: the spider {:.1} spans from the mouth",
                        far / span
                    ),
                    &mut faults,
                );
            }
        }
        let _ = moving;
        if web.grown > last + 0.045 && phase > 0 {
            fault(
                format!("the thread jumps by {:.0} %", (web.grown - last) * 100.),
                &mut faults,
            );
        }
        if web.grown < 1. && far < 0.5 * span && !moving {
            stood += dt;
            if stood > 4. {
                fault("sits on what is not spun".into(), &mut faults);
                stood = -30.;
            }
        } else {
            stood = 0.;
        }
        if web.grown < 1. && web.grown <= last && far < 2.3 * span {
            idle += dt;
            if idle > 14. {
                fault(format!("stuck: {:.0} %", web.grown * 100.), &mut faults);
                idle = -30.;
            }
        } else {
            idle = 0.;
        }
        if !(p.len() < 1e4) || i > 5 && (p - old).len() > 1.5 {
            fault("a jump or NaN".into(), &mut faults);
        }
        for l in b.limbs().iter().filter(|l| l.ra > 0.0121) {
            let x = (l.a - l.b).len();
            if x < 6. {
                long = long.max(x);
            }
            farthest = farthest.max((l.b - p).len());
            if web.grown >= 1. && phase != 1 {
                whole_foot = whole_foot.max((l.b - p).len());
            }
        }
        // eight pictures of the first spinning
        if (phase == 1 || phase == 2) && taken < 8 && m.silk >= next {
            let at = web.mouth();
            let (x0, y0) = (at.0 as i32 - 110, at.1 as i32 - 170);
            let mut cell: Vec<u8> = (0..cw * ch)
                .flat_map(|k| {
                    let (x, y) = (x0 + (k % cw) as i32, y0 + (k / cw) as i32);
                    if x < 0 || y >= 1080 {
                        [60, 50, 40, 255]
                    } else {
                        [238, 240, 245, 255]
                    }
                })
                .collect();
            let mut lay = |src: &[u8], w: i32, h: i32, from: (i32, i32), up: bool| {
                for y in 0..ch as i32 {
                    for x in 0..cw as i32 {
                        let (u, v) = (x + x0 - from.0, y + y0 - from.1);
                        if u < 0 || v < 0 || u >= w || v >= h {
                            continue;
                        }
                        let o = (((if up { h - 1 - v } else { v }) * w + u) * 4) as usize;
                        let z = ((y * cw as i32 + x) * 4) as usize;
                        for k in 0..3 {
                            cell[z + k] = (src[o + k] as u32
                                + cell[z + k] as u32 * (255 - src[o + 3] as u32) / 255)
                                .min(255) as u8;
                        }
                    }
                }
            };
            let mut silk = vec![0u8; web.w * web.h * 4];
            web.draw(&mut silk);
            lay(&silk, web.w as i32, web.h as i32, web.at(), false);
            s.draw(&*b, 4, (0, 0), None);
            let (a, th) = s.sheet();
            let shot = s.pixels();
            lay(&shot, a, th, (s.cell0.0 * s.cw, s.cell0.1 * s.cw * 2), true);
            let (row, col) = (taken / 4, taken % 4);
            for y in 0..ch {
                let o = ((row * ch + y) * cw * 4 + col * cw) * 4;
                sheet[o..o + (cw - 2) * 4]
                    .copy_from_slice(&cell[y * cw * 4..(y * cw + cw - 2) * 4]);
            }
            taken += 1;
            next = (taken as f32 / 7.).min(1.);
        }
        last = web.grown;
        old = p;
    }
    if file.len() > 1 {
        std::fs::write(file, sheet).unwrap();
    }
    for n in notes {
        println!("{n}");
    }
    println!("{}", story.join("\n"));
    println!("funnel: stage {phase} of 6, {faults} faults; longest joint {long:.2}, farthest foot {farthest:.2} ({whole_foot:.2} with the funnel whole), while silk grew the body was at most {worst_body:.2} and the nearest foot {worst_toe:.2} spans from its end, {taken} pictures");
}

/// a quiet quarter of an hour at home, and the sheet of it: six moments of the cleaning, the pull at a thread, deep in the funnel; below, the cellar spider hanging and whirling
pub fn calm(g: &crate::gl::Gl, file: &str) {
    use crate::{math::*, stage::Stage, web::Web};
    let whole = (1920, 1080);
    let dt = 1. / 60.;
    let (cw, ch) = (240usize, 220usize);
    let mut sheet = vec![0u8; cw * 6 * ch * 3 * 4];
    let put = |sheet: &mut Vec<u8>,
               row: usize,
               col: usize,
               s: &mut Stage,
               b: &dyn crate::beast::Animal,
               web: Option<&mut Web>,
               middle: (f32, f32)| {
        let (x0, y0) = (
            middle.0 as i32 - cw as i32 / 2,
            middle.1 as i32 - ch as i32 / 2,
        );
        let mut cell: Vec<u8> = (0..cw * ch)
            .flat_map(|k| {
                let (x, y) = (x0 + (k % cw) as i32, y0 + (k / cw) as i32);
                if x < 0 || y < 0 || x >= 1920 || y >= 1080 {
                    [60, 50, 40, 255]
                } else {
                    [222, 224, 228, 255]
                }
            })
            .collect();
        let mut lay = |src: &[u8], w: i32, h: i32, from: (i32, i32), up: bool| {
            for y in 0..ch as i32 {
                for x in 0..cw as i32 {
                    let (u, v) = (x + x0 - from.0, y + y0 - from.1);
                    if u < 0 || v < 0 || u >= w || v >= h {
                        continue;
                    }
                    let o = (((if up { h - 1 - v } else { v }) * w + u) * 4) as usize;
                    let z = ((y * cw as i32 + x) * 4) as usize;
                    for k in 0..3 {
                        cell[z + k] = (src[o + k] as u32
                            + cell[z + k] as u32 * (255 - src[o + 3] as u32) / 255)
                            .min(255) as u8;
                    }
                }
            }
        };
        if let Some(q) = web {
            let mut silk = vec![0u8; q.w * q.h * 4];
            q.draw(&mut silk);
            lay(&silk, q.w as i32, q.h as i32, q.at(), false);
        }
        s.draw(b, 4, (0, 0), None);
        let (a, th) = s.sheet();
        let shot = s.pixels();
        lay(&shot, a, th, (s.cell0.0 * s.cw, s.cell0.1 * s.cw * 2), true);
        for y in 0..ch {
            let o = ((row * ch + y) * cw * 6 + col * cw) * 4;
            sheet[o..o + (cw - 2) * 4].copy_from_slice(&cell[y * cw * 4..(y * cw + cw - 2) * 4]);
        }
    };
    // the house spider, long undisturbed
    let mut b = crate::desk::beast(crate::house::KIND, 5);
    b.jerky(true);
    let mut s = Stage::new(g.clone(), &*b, 2);
    s.size(
        whole.0,
        whole.1,
        crate::desk::cell(crate::house::KIND, crate::house::UNIT),
        crate::house::UNIT,
    );
    s.behind(0.8);
    let mut web = Web::funnel(7, whole, (false, true), 1040., crate::house::WIDE * s.unit);
    let mut m = crate::mind::Mind::new(9);
    m.real = true;
    let (mut washed, mut shots, mut count, mut was) = (0f32, 0, [0u32; 4], 0u8);
    let (mut mended, mut deep) = (false, false);
    let mouth = web.mouth();
    for i in 0..60 * 3600 {
        m.den = Some(mouth);
        m.tip = Some(web.tip());
        m.rim = Some(web.strand(m.pick));
        let go = m.step(
            crate::house::KIND as usize,
            15,
            0,
            &mut *b,
            &mut s,
            (960., 200.),
            whole,
            None,
            dt,
        );
        web.pull = (m.pick % 9, m.tug);
        s.step(&mut *b, dt, go);
        s.camera();
        let chore = m.chore();
        if chore != was && chore > 0 {
            count[chore as usize] += 1;
        }
        was = chore;
        let px = s.pixel(s.world_of(&*b));
        if b.washes() {
            washed += dt;
            if shots < 6 && washed > shots as f32 * 1.7 + 0.4 {
                put(&mut sheet, 0, shots, &mut s, &*b, Some(&mut web), px);
                shots += 1;
            }
        }
        if chore == 2 && m.tug > 7. && !mended {
            put(&mut sheet, 1, 0, &mut s, &*b, Some(&mut web), px);
            mended = true;
        }
        if chore == 3
            && !deep
            && (px.0 - mouth.0).hypot(px.1 - mouth.1) > 0.4 * crate::house::WIDE * s.unit
        {
            put(&mut sheet, 1, 1, &mut s, &*b, Some(&mut web), px);
            deep = true;
        }
        if i == 60 * 3600 - 1 {
            put(&mut sheet, 1, 2, &mut s, &*b, Some(&mut web), px);
        }
    }
    println!("house, an hour in peace: cleaned {} times for {washed:.0} s, pulled threads {} times, went deep {} times", count[1], count[2], count[3]);
    // the cellar spider: at rest, then troubled
    let (mut p, mut s) = crate::pholcus::born(
        g,
        3,
        whole,
        crate::pholcus::UNIT,
        0.8,
        -std::f32::consts::FRAC_PI_2,
    );
    p.placed = true;
    for i in 0..400 {
        if i == 200 {
            p.scare();
        }
        s.camera();
        s.step(&mut p, dt, None);
        let at = s.pixel(V(0., 0., 0.));
        for (k, when) in [199, 215, 240, 262, 300, 399].iter().enumerate() {
            if i == *when {
                put(&mut sheet, 2, k, &mut s, &p, None, at);
            }
        }
    }
    std::fs::write(file, sheet).unwrap();
}
