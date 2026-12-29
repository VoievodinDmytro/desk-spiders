// The huntsman (Sparassidae, after Heteropoda venatoria): pressed flat to the floor, legs turned sideways like a crab's, the second pair longest.
use crate::beast::Animal;
use crate::beast::{Ball, Coat, Kind, Leg, Lump, C};
use crate::math::*;
use crate::stage::Stage;
use std::f32::consts::FRAC_PI_2;

/// only the huntsman carries its body this low: that is how the shared code knows it, no field in Kind for it
pub fn flat(k: &Kind) -> bool {
    k.high < 0.4
}

pub fn huntsman() -> Kind {
    // a negative blue asks the limb shader for dark speckles
    // taken with a pipette from the photo of a male: cream (210,175,130), the patch (70,34,12), the tips dark brown; a negative blue asks for the two dark marks on a bone
    const CREAM: C = [0.94, 0.70, 0.40];
    const SPOTTED: C = [0.94, 0.70, -0.40];
    const PALE: C = [0.94, 0.70, -0.40];
    const WORN: C = [0.70, 0.47, -0.24];
    const BROWN: C = [0.42, 0.25, -0.12];
    const SHIELD: C = [0.90, 0.65, 0.36];
    const BELLY: C = [0.88, 0.66, 0.39];
    const RUST: C = [0.55, 0.34, 0.22];
    let leg = |x, y, angle, reach, bones| Leg {
        root: V(x, y, -0.09),
        angle,
        reach,
        bones,
    };
    let lump = |tail, at, half, col, kind| Lump {
        tail,
        at,
        half,
        col,
        kind,
    };
    // measured on top-view photos of Heteropoda venatoria, in carapace widths (0.85 here): legs 5.3, 5.8, 4.0, 4.6 long; 0.22 thick at the thigh, 0.05 at the tip
    Kind {
        high: 0.30,
        speed: 1.6,
        turn: 2.0,
        lift: 0.20,
        pace: 0.14,
        up: 3,
        legs: [
            leg(0.19, 0.31, 20., 4.10, [1.40, 0.36, 1.19, 1.15, 0.38]),
            leg(0.06, 0.37, 50., 4.50, [1.53, 0.38, 1.36, 1.28, 0.38]),
            leg(-0.10, 0.37, 118., 3.10, [1.15, 0.32, 0.89, 0.81, 0.26]),
            leg(-0.23, 0.29, 155., 3.55, [1.32, 0.32, 1.06, 0.94, 0.30]),
        ],
        thick: [0.096, 0.094, 0.074, 0.060, 0.046, 0.030],
        paint: [
            (SPOTTED, SPOTTED),
            (PALE, PALE),
            (SPOTTED, SPOTTED),
            (PALE, WORN),
            (WORN, BROWN),
        ],
        fuzz: (14, 0.07),
        body: vec![
            lump(false, V(0.0, 0., 0.13), V(0.46, 0.46, 0.20), SHIELD, 10.),
            lump(true, V(-1.02, 0., 0.05), V(0.62, 0.40, 0.21), BELLY, 11.),
            lump(false, V(-0.40, 0., 0.), V(0.11, 0.09, 0.08), DUN_BALL, 1.),
            lump(false, V(0.45, 0.085, -0.07), V(0.13, 0.085, 0.08), RUST, 1.),
            lump(
                false,
                V(0.45, -0.085, -0.07),
                V(0.13, 0.085, 0.08),
                RUST,
                1.,
            ),
            lump(
                false,
                V(0.445, 0., 0.170),
                V(0.085, 0.35, 0.095),
                CREAM,
                12.,
            ),
            lump(
                true,
                V(-1.63, 0.07, 0.03),
                V(0.09, 0.038, 0.038),
                DUN_BALL,
                1.,
            ),
            lump(
                true,
                V(-1.63, -0.07, 0.03),
                V(0.09, 0.038, 0.038),
                DUN_BALL,
                1.,
            ),
        ],
        beads: vec![],
        coats: vec![
            Coat {
                lump: 0,
                count: 90,
                long: 0.05,
                col: SHIELD,
            },
            Coat {
                lump: 1,
                count: 220,
                long: 0.09,
                col: BELLY,
            },
            Coat {
                lump: 3,
                count: 24,
                long: 0.07,
                col: SHIELD,
            },
            Coat {
                lump: 4,
                count: 24,
                long: 0.07,
                col: SHIELD,
            },
        ],
        feeler: 0.058,
        palps: [CREAM, WORN, WORN, BROWN],
        gloss: false,
        stride: 1.4,
        jaw: 0.55,
        probe: false,
        leap: false,
        quick: [12., 20.],
    }
}
const DUN_BALL: C = [0.76, 0.60, 0.42];

/// a foot planted far out must not be dragged along: the leg gives, up to a fifth, sooner than be bent more at rest, which would cross the knees
pub fn stretch(k: &Kind, to: f32, a: f32, c: f32, la: f32, lb: f32) -> (f32, f32, f32, f32) {
    let s = if flat(k) {
        (to / ((la + lb) * 0.965)).clamp(1., 1.10)
    } else {
        1.
    };
    (a * s, c * s, la * s, lb * s)
}

/// which way a knee bulges: flat along the floor, back for the two front pairs and forward for the two hind ones, so that all stick out sideways. `g`: from the hip to the ankle
pub fn knee(g: V, k: usize, sd: f32) -> V {
    let w: f32 = [0.0, 0.0, 0.3, 0.4][k]; /* knees that bulge along the floor cross their neighbours in a turn */
    let bulge = g.flat().unit().turn(if k < 2 {
        sd * FRAC_PI_2
    } else {
        -sd * FRAC_PI_2
    }) * w;
    let n = bulge + V(0., 0., if k < 2 { 0.55 } else { 1.3 });
    (n - g * n.dot(g)).unit()
}

/// of the eight only the two that read among letters: dark dots on the pale forehead
pub fn eyes(o: V, m: &M, balls: &mut Vec<Ball>) {
    for (x, y, z, r) in [(0.290, 0.150, 0.340, 0.105)] {
        for q in [1f32, -1.] {
            balls.push(Ball {
                at: o + out(m, V(x, y * q, z)),
                half: V(r, r, r),
                m: *m,
                col: [0.5, 0.5, 0.5],
                kind: 13.,
            });
        }
    }
}

/// how long it runs and how long it then stands like a stone: a short dash, a long wait
pub fn rest(run: bool, hurried: bool, d: &mut Dice) -> f32 {
    if run {
        if hurried {
            d.from(1.2, 2.5) /* one dash all the way */
        } else {
            d.from(1.0, 2.6)
        }
    } else if hurried {
        d.from(0.08, 0.30)
    } else {
        d.from(0.7, 2.0)
    }
}

/// frightened, it shoots to the nearest edge of the screen and hides beyond it with only the leg tips showing
pub struct Lurk {
    edge: (f32, f32),
    out: (f32, f32),
    phase: u8,
    t: f32,
    wait: f32,
    /** how bad the fright was, 0..1 */
    pub hard: f32,
}
/// how far beyond the edge the middle of the body lies, in units: hidden, peeking, and out again
const DEPTH: [f32; 4] = [2.7, 2.7, 0.5, -4.5];

impl Lurk {
    pub fn new(at: (f32, f32), whole: (i32, i32), wait: f32) -> Lurk {
        let (w, h) = (whole.0 as f32, whole.1 as f32);
        let (x, y) = (at.0.clamp(0., w), at.1.clamp(0., h));
        let (edge, out) = [
            (x, (0., y), (-1., 0.)),
            (w - x, (w, y), (1., 0.)),
            (y, (x, 0.), (0., -1.)),
            (h - y, (x, h), (0., 1.)),
        ]
        .into_iter()
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|e| (e.1, e.2))
        .unwrap();
        Lurk {
            edge,
            out,
            phase: 0,
            t: 0.,
            wait,
            hard: 0.,
        }
    }
    fn spot(&self, s: &Stage, depth: f32) -> Option<V> {
        s.world(
            self.edge.0 + self.out.0 * depth * s.unit,
            self.edge.1 + self.out.1 * depth * s.unit,
        )
    }
    /// moves on through hiding, peeking and coming out; true once it is back
    pub fn done(
        &mut self,
        b: &mut dyn Animal,
        s: &Stage,
        stirred: bool,
        d: &mut Dice,
        dt: f32,
    ) -> bool {
        self.t += dt;
        let at = s.world_of(b);
        let near = self
            .spot(s, DEPTH[self.phase as usize])
            .map_or(true, |p| (p - V(at.0, at.1, 0.)).flat().len() < 0.5);
        if stirred && self.phase >= 1 {
            if self.phase > 1 {
                self.phase = 0;
            }
            self.t = 0.;
            return false;
        }
        match self.phase {
            0 => {
                if near || self.t > 2. {
                    self.phase = 1;
                    self.t = 0.;
                }
            }
            1 => {
                if self.t > self.wait {
                    self.phase = 2;
                    self.t = 0.;
                }
            }
            2 => {
                if self.t > 2.5 {
                    self.phase = 3;
                    self.t = 0.;
                    self.wait = d.from(3., 8.);
                }
            }
            _ => {
                if near || self.t > 3. {
                    b.hide(false);
                    return true;
                }
            }
        }
        false
    }
    pub fn act(&self, b: &mut dyn Animal, s: &Stage) {
        b.hide(true);
        b.fear(None);
        b.sleep(false);
        b.dance(false);
        b.shake(false);
        b.meme(0);
        b.stay(true);
        let (Some(to), Some(look)) = (self.spot(s, DEPTH[self.phase as usize]), self.spot(s, -9.))
        else {
            return;
        };
        let dash = if b.jerks() && self.hard > 0.15 {
            30. + 38. * self.hard.min(1.)
        } else {
            28.
        }; /* a light alarm is run from as before */
        let speed = [dash, 0., 1.6, 3.][self.phase as usize];
        if self.phase == 0 {
            b.rush(2.4);
        }
        let at = s.world_of(b);
        b.drive(
            if speed > 0. { to } else { V(at.0, at.1, 0.) },
            speed,
            look,
            0.02,
        );
    }
}
