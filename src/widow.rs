// The black widow. She lives on a thread that comes down from the upper edge of the screen, head down, the red hourglass towards you.
// Everything happens in the plane of the screen: x to the right, y up, z towards the viewer; basis() puts it into the world of the camera.
use crate::{beast::*, math::*};
use std::f32::consts::PI;
const INK: C = [0.50, 0.50, 0.78];
const DEEP: C = [0.34, 0.33, 0.56];
const SILK: C = [0.80, 0.86, 0.95];
const RED: C = [1.0, 0.16, 0.09];
struct Leg {
    root: V,
    bones: [f32; 5],
    hang: V,
    line: f32,
}
const LEGS: [Leg; 4] = [
    Leg {
        root: V(0.50, 0.17, -0.03),
        bones: [0.84, 0.21, 0.66, 0.66, 0.22],
        hang: V(1.80, 0.66, 0.05),
        line: 1.45,
    },
    Leg {
        root: V(0.38, 0.24, -0.03),
        bones: [0.64, 0.18, 0.47, 0.50, 0.20],
        hang: V(1.02, 1.28, -0.10),
        line: 0.85,
    },
    Leg {
        root: V(0.22, 0.25, -0.03),
        bones: [0.45, 0.14, 0.33, 0.35, 0.16],
        hang: V(0.02, 1.10, -0.20),
        line: 0.10,
    },
    Leg {
        root: V(0.08, 0.18, -0.03),
        bones: [0.80, 0.21, 0.58, 0.64, 0.20],
        hang: V(-1.62, 0.62, -0.10),
        line: -1.15,
    },
];
const THICK: [f32; 6] = [0.082, 0.070, 0.066, 0.052, 0.040, 0.020];
#[derive(Clone, Copy, PartialEq, Debug)]
enum Do {
    Hang,
    Climb,
    Cross,
    Drop,
    Dead,
}
pub struct Widow {
    does: Do,
    clock: f32,
    t: f32,
    wait: f32,
    x: f32,
    len: f32,
    want: f32,
    goal: V,
    room: V,
    swing: f32,
    sv: f32,
    pull: f32,
    side: f32,
    flip: f32,
    curl: f32,
    dir: f32,
    stride: f32,
    feet: [V; 8],
    grip: [f32; 8],
    body: V,
    haste: f32,
    asleep: bool,
    stays: bool,
    dice: Dice,
    limbs: Vec<Limb>,
    balls: Vec<Ball>,
    fresh: bool,
    dances: bool,
    dance: f32,
    beat: f32,
}
fn sd(i: usize) -> f32 {
    1. - 2. * (i % 2) as f32
}
fn mix(a: V, b: V, k: f32) -> V {
    a + (b - a) * k
}
/// the camera of the desktop looks from (0, -17, 30) to the middle
fn basis() -> M {
    let n = V(0., -17., 30.).unit();
    let x = V(1., 0., 0.);
    [x, n.cross(x), n]
}
fn near(from: f32, to: f32, most: f32) -> f32 {
    from + (to - from).clamp(-most, most)
}
impl Widow {
    pub fn new(seed: u64) -> Widow {
        let z = V(0., 0., 0.);
        Widow {
            does: Do::Drop,
            clock: 0.,
            t: 0.,
            wait: 16.,
            x: 3.5,
            len: 0.4,
            want: 5.2,
            goal: z,
            room: V(12., 8., 0.),
            swing: 0.,
            sv: 0.,
            pull: 0.,
            side: 0.,
            flip: 0.,
            curl: 0.,
            dir: 1.,
            stride: 0.,
            feet: [z; 8],
            grip: [0.; 8],
            body: z,
            haste: 1.,
            asleep: false,
            stays: false,
            dice: Dice(seed | 1),
            limbs: vec![],
            balls: vec![],
            fresh: true,
            dances: false,
            dance: 0.,
            beat: 0.,
        }
    }
    fn go(&mut self, d: Do) {
        self.does = d;
        self.clock = 0.;
    }
    fn send(&mut self, g: V) {
        self.goal = g;
        self.want = (self.room.1 - g.1).clamp(2.6, self.room.1 * 2. - 2.2);
        let go = if (g.0 - self.x).abs() < 0.7 {
            Do::Drop
        } else {
            Do::Climb
        };
        self.go(go);
    }
    /// how she lies: ahead, left, up (the back)
    fn frame(&self) -> M {
        let spin = self.dance * 0.95 * (self.beat * PI / 2.).sin()
            + 0.38 * (self.t * 0.43).sin() * (1. - self.side)
            + self.swing * 1.2;
        let down = V(self.swing.sin(), -self.swing.cos(), 0.);
        let f = smooth(self.flip) * PI + self.dance * 0.30 * (self.beat * PI).sin();
        let hang = down * f.cos() + V(down.1, -down.0, 0.) * -f.sin();
        let away = (V(0., 0., -1.) + V(-down.1, down.0, 0.) * spin.sin()).unit();
        let k = smooth(self.side);
        let a = (mix(hang, V(self.dir, 0.06, 0.), k)).unit();
        let u = mix(away, V(0., -0.80, -0.62), k);
        let u = (u - a * u.dot(a)).unit();
        [a, u.cross(a), u]
    }
    fn chain(root: V, tip: V, l: [f32; 5], pole: V) -> [V; 6] {
        let toe = (tip - root).unit();
        let g = tip - toe * l[4] - root;
        let (a, b) = (l[0] + l[1] * 0.94, l[2] + l[3]);
        let d = g.len().clamp((a - b).abs() + 0.05, (a + b) * 0.985);
        let x = (a * a - b * b + d * d) / (2. * d);
        let y = (a * a - x * x).max(0.).sqrt();
        let g = g.unit();
        let n = (pole - g * g.dot(pole)).unit();
        let knee = root + g * x + n * y;
        let ankle = root + g * d;
        let (up, dn) = ((knee - root).unit(), (ankle - knee).unit());
        [
            root,
            root + up * l[0] + n * 0.03,
            knee,
            knee + dn * l[2] + n * 0.045,
            ankle,
            ankle + toe * l[4],
        ]
    }
}
impl Animal for Widow {
    fn rush(&mut self, k: f32) {
        self.haste = 0.75 + 0.25 * k;
    }
    fn sleep(&mut self, yes: bool) {
        self.asleep = yes;
    }
    fn stay(&mut self, yes: bool) {
        self.stays = yes;
    }
    fn dance(&mut self, on: bool) {
        self.dances = on;
    }
    fn shake(&mut self, on: bool) {
        self.dances |= on;
    }
    fn meme(&mut self, n: i32) {
        self.dances |= n > 0;
    }
    fn step(&mut self, dt: f32, touch: Option<V>) {
        let quick = self.haste;
        self.t += dt;
        self.clock += dt;
        let was = self.x;
        let on = self.dances && self.does == Do::Hang;
        self.dance += (on as i32 as f32 - self.dance) * ez(dt, 3.);
        if self.dances {
            self.beat += dt * 1.9;
            self.clock = self.clock.min(if self.does == Do::Hang { 5. } else { 99. });
        }
        if let Some(g) = touch {
            if (g - self.body).flat().len() < 1.15 {
                if self.does != Do::Dead {
                    self.want = (self.len + 2.4).min(self.room.1 * 2. - 1.6);
                    self.go(Do::Dead);
                }
            } else if self.does != Do::Dead {
                self.send(g);
            }
        }
        let (mut side, mut flip, mut curl) = (0., 0., 0.);
        match self.does {
            Do::Hang => {
                if self.clock > self.wait && !self.asleep && !self.stays {
                    self.wait = self.dice.from(14., 30.);
                    let r = self.room;
                    let g = if self.dice.one() < 0.5 {
                        V(self.x, self.dice.from(-r.1 * 0.7, r.1 * 0.6), 0.)
                    } else {
                        V(
                            self.dice.from(-r.0 * 0.8, r.0 * 0.8),
                            self.dice.from(-r.1 * 0.6, r.1 * 0.6),
                            0.,
                        )
                    };
                    self.send(g);
                }
            }
            Do::Climb => {
                flip = 1.;
                if self.flip > 0.6 {
                    self.pull += dt * 7.5 * quick;
                    self.len -= dt * quick * (2.1 + 1.5 * self.pull.sin());
                }
                if self.len < 1.5 {
                    self.go(Do::Cross);
                }
            }
            Do::Cross => {
                side = 1.;
                self.dir = (self.goal.0 - self.x).signum();
                if self.side > 0.55 {
                    self.x = near(self.x, self.goal.0, dt * 2.7 * quick);
                }
                self.len = near(self.len, 0.95, dt * 2.);
                if (self.goal.0 - self.x).abs() < 0.05 {
                    self.go(Do::Drop);
                    self.sv += self.dir * 0.35;
                }
            }
            Do::Drop => {
                let d = self.want - self.len;
                self.len += d
                    .clamp(-1.8, (0.5 + self.clock * 5.).min(4.2 * quick))
                    .clamp(-d.abs() * 3., d.abs() * 3.)
                    * dt;
                if d < -0.3 {
                    flip = 1.;
                    self.pull += dt * 7.;
                }
                if d.abs() < 0.06 {
                    self.sv += 0.10;
                    self.go(Do::Hang);
                }
            }
            Do::Dead => {
                curl = 1.;
                self.len += (self.want - self.len) * ez(dt, 5.5);
                if self.clock > 3.6 {
                    curl = 0.;
                }
                if self.clock > 4.6 {
                    self.want = (self.len - 2.4).max(2.6);
                    self.go(Do::Drop);
                }
            }
        }
        self.side += (side - self.side) * ez(dt, 5.);
        self.flip += (flip - self.flip) * ez(dt, 4.);
        self.curl += (curl - self.curl) * ez(dt, if curl > self.curl { 16. } else { 3.5 });
        let w = (9. / self.len.max(0.8)).sqrt().min(2.4);
        self.sv +=
            (-w * w * self.swing - 0.55 * self.sv - (self.x - was) / dt.max(1e-3) * 0.05) * dt;
        self.swing += self.sv * dt;
        self.swing = self.swing.clamp(-0.5, 0.5);
        let top = self.room.1;
        if on {
            self.sv +=
                dt * 0.55 * (self.t * w).sin().signum() * (0.22 - self.swing.abs()).max(0.) * 4.;
        }
        let long = self.len + self.dance * 0.32 * (self.beat * PI).sin().abs();
        let hang = V(
            self.x + self.swing.sin() * long,
            top - self.swing.cos() * long,
            0.,
        );
        let line = top - 0.12;
        self.body = mix(hang, V(self.x, line - 0.62, 0.), smooth(self.side));
        let m = self.frame();
        let o = self.body;
        let k = smooth(self.side);
        let c = self.curl;
        let climb = smooth(self.flip) * (1. - k);
        let mut l = std::mem::take(&mut self.limbs);
        let mut bs = std::mem::take(&mut self.balls);
        l.clear();
        bs.clear();
        let b = basis();
        let put = |v: V| out(&b, v);
        for i in 0..8 {
            let (g, s) = (&LEGS[i / 2], sd(i));
            let q = (i / 2) as f32;
            let slow = V(
                0.06 * (self.t * 0.9 + q * 1.7 + s).sin(),
                0.05 * (self.t * 0.7 + q * 2.3 - s).cos(),
                0.,
            );
            let mut free = V(g.hang.0, g.hang.1 * s, g.hang.2) + slow;
            if self.dance > 0. {
                let a = (self.beat * PI + if (i / 2 + i % 2) % 2 == 0 { 0. } else { PI }).sin()
                    * self.dance;
                free = V(
                    free.0 + 0.30 * a,
                    free.1 * (1. + 0.30 * a),
                    free.2 + 0.25 * a,
                );
            }
            if i == 6 {
                free = V(-1.95, 0.02, 0.);
            } // one hind claw always keeps the thread
            if climb > 0.01 && i < 4 {
                let reach = (self.pull + if (i / 2 + i % 2) % 2 == 0 { 0. } else { PI }).sin();
                free = mix(free, V(1.55 + 0.45 * reach - 0.45 * q, 0.03 * s, 0.), climb);
            }
            let free = mix(
                o + out(&m, free),
                o + out(&m, V(0.42 - 0.10 * q, 0.10 * s, -0.36)),
                c,
            );
            let home = self.x + g.line * self.dir;
            if (self.grip[i] - home).abs() > 0.34 {
                self.grip[i] = home + self.dir * 0.30;
            }
            let on = V(self.grip[i], line, 0.05 * s);
            let want = mix(free, on, k);
            let far = (want - self.feet[i]).len();
            let e = if self.fresh { 1. } else { ez(dt, 13. + 6. * c) };
            self.feet[i] = mix(self.feet[i], want, e);
            let mut tip = self.feet[i];
            if k > 0.5 {
                tip.1 -= (far * 0.5).min(0.22);
            }
            let pole = mix(
                m[1] * s + m[0] * [0.25, 0.1, -0.1, -0.35][i / 2] - m[2] * 0.15,
                m[0] * [0.9, 0.5, -0.4, -0.9][i / 2] + V(0., -0.25, 0.75 * s),
                k,
            );
            let root = o + out(&m, V(g.root.0, g.root.1 * s, g.root.2));
            let j = Widow::chain(root, tip, g.bones, pole);
            for n in 0..5 {
                l.push(Limb {
                    a: put(j[n]),
                    ra: THICK[n],
                    b: put(j[n + 1]),
                    rb: THICK[n + 1],
                    ca: if n % 2 == 0 { INK } else { DEEP },
                    cb: if n == 1 { DEEP } else { INK },
                });
            }
        }
        for s in [1f32, -1.] {
            let w = 0.05 * (self.t * 2.2 + s).sin();
            let p = [
                V(0.60, 0.12 * s, -0.04),
                V(0.80, 0.24 * s, -0.10),
                V(0.98, 0.17 * s + w, -0.12),
            ]
            .map(|v| put(o + out(&m, v)));
            for n in 0..2 {
                l.push(Limb {
                    a: p[n],
                    ra: 0.042,
                    b: p[n + 1],
                    rb: 0.034,
                    ca: DEEP,
                    cb: INK,
                });
            }
            let f =
                [V(0.64, 0.055 * s, -0.10), V(0.76, 0.03 * s, -0.17)].map(|v| put(o + out(&m, v)));
            l.push(Limb {
                a: f[0],
                ra: 0.05,
                b: f[1],
                rb: 0.02,
                ca: DEEP,
                cb: RED,
            });
        }
        let tail = o + out(&m, V(-1.22, 0., 0.02));
        let head = o + out(&m, V(1.2, 0., 0.));
        let from = V(self.x, top + 0.4, 0.);
        if k < 0.97 {
            l.push(Limb {
                a: put(from),
                ra: 0.012,
                b: put(mix(tail, head, smooth(self.flip))),
                rb: 0.012,
                ca: SILK,
                cb: SILK,
            });
        }
        if k > 0.03 {
            l.push(Limb {
                a: put(V(self.x - 6., line, 0.)),
                ra: 0.012,
                b: put(V(self.x + 6., line, 0.)),
                rb: 0.012,
                ca: SILK,
                cb: SILK,
            });
        }
        let f = [put(m[0]), put(m[1]), put(m[2])];
        let br = 1. + 0.012 * (self.t * 1.9).sin();
        let mut add = |at: V, half: V, col: C, kind: f32| {
            bs.push(Ball {
                at: put(o + out(&m, at)),
                half,
                m: f,
                col,
                kind,
            })
        };
        add(V(-0.58, 0., 0.10), V(0.68, 0.63, 0.62) * br, INK, 3.);
        add(V(0.30, 0., 0.), V(0.38, 0.29, 0.19), INK, 4.);
        add(V(0.02, 0., 0.02), V(0.12, 0.09, 0.09), DEEP, 4.);
        add(V(-1.20, 0., 0.), V(0.12, 0.09, 0.09), DEEP, 4.);
        for (x, y, z) in [
            (0.62, 0.045, 0.10),
            (0.60, 0.13, 0.08),
            (0.56, 0.05, 0.145),
            (0.54, 0.14, 0.12),
        ] {
            for s in [1f32, -1.] {
                add(V(x, y * s, z), V(0.024, 0.024, 0.024), [0.6, 0.6, 0.7], 2.);
            }
        }
        self.limbs = l;
        self.balls = bs;
        self.fresh = false;
    }
    fn place(&self) -> V {
        out(&basis(), self.body)
    }
    fn limbs(&self) -> &[Limb] {
        &self.limbs
    }
    fn balls(&self) -> &[Ball] {
        &self.balls
    }
    fn hangs(&self) -> bool {
        true
    }
    fn room(&mut self, _: V, b: V) {
        self.room = b;
    }
    fn calm(&self) -> bool {
        self.does == Do::Hang
            && self.dance < 0.02
            && self.swing.abs() < 0.006
            && self.sv.abs() < 0.01
            && self.side < 0.01
            && self.flip < 0.01
            && self.clock > 2.
    }
    fn fur(&self) -> Vec<[f32; 11]> {
        let mut d = Dice(77);
        let mut r = vec![];
        for i in 0..40 {
            if i % 5 < 4 {
                for _ in 0..5 {
                    r.push([
                        i as f32,
                        d.one(),
                        d.one() * 6.283,
                        0.,
                        d.from(0.04, 0.09),
                        0.9,
                        d.from(0.3, 0.7),
                        0.,
                        0.,
                        0.,
                        0.,
                    ]);
                }
            }
        }
        r
    }
    fn mood(&self) -> String {
        format!("{:?} side {:.2} len {:.1}", self.does, self.side, self.len)
    }
}
