// The animals: skeleton, gait and temper. Every kind is a table of its own; nothing here knows about the screen.
use crate::math::*;
use std::f32::consts::{FRAC_PI_2, PI};
pub type C = [f32; 3];
const COAL: C = [0.34, 0.30, 0.42];
const SOOT: C = [0.22, 0.20, 0.30];
const EMBER: C = [1.0, 0.42, 0.13];
const SAND: C = [0.95, 0.72, 0.45];

pub struct Leg {
    pub root: V,
    pub angle: f32,
    pub reach: f32,
    pub bones: [f32; 5],
}
/// tail: hangs on the lagging part; kind: 0 shell, 1 velvet, 2 eye
pub struct Lump {
    pub tail: bool,
    pub at: V,
    pub half: V,
    pub col: C,
    pub kind: f32,
}
pub struct Coat {
    pub lump: usize,
    pub count: usize,
    pub long: f32,
    pub col: C,
}
pub struct Kind {
    pub high: f32,
    pub speed: f32,
    pub turn: f32,
    pub lift: f32,
    pub pace: f32,
    pub up: usize,
    pub legs: [Leg; 4],
    pub thick: [f32; 6],
    pub paint: [(C, C); 5],
    pub fuzz: (usize, f32),
    pub body: Vec<Lump>,
    pub beads: Vec<[f32; 4]>,
    pub coats: Vec<Coat>,
    pub feeler: f32,
    pub palps: [C; 4],
    pub gloss: bool,
    /// how long the steps are, how big the mouth is
    pub stride: f32,
    pub jaw: f32,
    /// a harvestman: the second legs feel the way and carry nothing; frightened, it does not rear but sways
    pub probe: bool,
    /// a jumper: looks round in jerks, sits down and flies
    pub leap: bool,
    /// how fast a real one creeps and dashes, in its own units a second
    pub quick: [f32; 2],
}
/// outside: how far beyond the part of the screen it keeps to; act: how far into a dance or a pose of one; feet: where they stand, how far into a step, whether held by something else than walking
#[derive(Default, Clone, Copy)]
pub struct Probe {
    pub h: f32,
    pub p: V,
    pub hop: f32,
    pub dash: bool,
    pub meme: i32,
    pub act: f32,
    pub outside: V,
    pub feet: [(V, f32, bool); 8],
    pub v: f32,
}
/// what a spider with a mind of its own is told each frame: the mouse, the screen, a click, where somebody types, its nature and the one thing asked of it
pub struct Ways {
    /** how used it is to the person, -1..1 */
    pub trust: f32,
    pub mouse: Option<(f32, f32)>,
    pub whole: (i32, i32),
    pub click: Option<(f32, f32)>,
    pub typing: Option<(f32, f32)>,
    pub own: usize,
    pub only: i32,
    pub dt: f32,
}
pub trait Animal {
    /// how hard she shakes her web just now, 0..1
    fn tremor(&mut self) -> f32 {
        0.
    }
    /// while she mends in the web: where her front is, and how high above it the claws work
    fn mend_from(&mut self) -> Option<(V, f32)> {
        None
    }
    fn mend_to(&mut self, _: V) {}
    /// told once, when the mending is done
    fn mended(&mut self) -> bool {
        false
    }
    /// set down somewhere else at once, facing that way, feet and all
    fn put(&mut self, _: V, _: f32) {}
    /// its size has changed: every place it keeps is that many times as far from the middle of the screen, and it stays where it is seen
    fn resized(&mut self, _: f32) {}
    fn loose(&mut self, _: bool) {}
    /// one with a mind of its own begins its first minutes; and the fly it asks for in them
    fn first_minutes(&mut self) {}
    fn call_fly(&mut self) -> bool {
        false
    }
    /// the dances it has where it is now, as numbers of memes; none: all of the common ones
    fn repertoire(&self) -> &'static [i32] {
        &[]
    }
    /// the harp: where the two front claws rest, how far each has drawn its string now and which of its two strings that is
    fn harp(&self) -> Option<([V; 2], [(f32, usize); 2])> {
        None
    }
    /// the strings of the web that the claws have got hold of: the point and the way it is pulled
    fn strung(&mut self, _silk: [[(V, V); 2]; 2]) {}
    /// a place well inside the web, among its threads
    fn nature_of(&mut self, _own: i32, _near: Option<(f32, f32)>) {}
    fn harp_seat(&mut self, _at: V) {}
    /// small and thin: solid under its letters, or it looks like smoke
    fn solid(&self) -> bool {
        false
    }
    /// draws the feet in towards the body by this part of their reach
    fn tuck(&mut self, _: f32) {}
    /// in place: 1 drumming, 2 swaying, 3 treading round, 4 asleep with the legs drawn in, 0 none
    fn jig(&mut self, _: u8) {}
    fn step(&mut self, dt: f32, touch: Option<V>);
    fn place(&self) -> V;
    fn limbs(&self) -> &[Limb];
    fn balls(&self) -> &[Ball];
    fn fur(&self) -> Vec<[f32; 11]>;
    /// nothing moves but the breath
    fn calm(&self) -> bool;
    /// for the search of breakage (edge.rs)
    fn probe(&self) -> Probe {
        Probe::default()
    }
    /// for the sounds (audio.rs): which feet stand, one bit each; which dance it is at and how many seconds into its movement; whether it threatens or has something to flee from
    fn planted(&self) -> u8 {
        255
    }
    /// which help a tiny one needs to be read: 1 the tarantula, 2 the jumper
    fn tiny(&self) -> u8 {
        0
    }
    fn dancing(&self) -> Option<(usize, f32)> {
        None
    }
    fn span(&self) -> f32 {
        8.8
    }
    fn threat(&self) -> bool {
        false
    }
    fn afraid(&self) -> bool {
        false
    }
    /// corners of the place it may walk to
    fn room(&mut self, a: V, b: V);
    /// lives on a thread in front of the screen, not on the ground
    fn hangs(&self) -> bool {
        false
    }
    /// small, pale and thin-legged: drawn by its own branch of the veil, and it has a mind of its own
    fn thin(&self) -> bool {
        false
    }
    /** a prey lies there (None: it is gone); gives how much of it is wound, how fast it turns, whether it is in the fangs and being eaten */
    fn dine(&mut self, _: Option<V>) -> Option<(f32, f32, bool, bool)> {
        None
    }
    /** a trail of letters round a whirling body, see Pholcus::ring */
    fn ring(&self) -> Option<[V; 5]> {
        None
    }
    /// one frame of that mind; what it is busy with, in the words of mind::WANTS
    fn own_ways(&mut self, _: &crate::stage::Stage, _: &Ways) -> usize {
        0
    }
    /// lacquer instead of velvet
    fn glossy(&self) -> bool {
        self.hangs()
    }
    fn mood(&self) -> String;
    /// how much of a hurry it is in: 1 is its own pace
    fn rush(&mut self, k: f32);
    fn sleep(&mut self, yes: bool);
    /// something frightening is there: never forward at it, first a jump back
    fn fear(&mut self, _: Option<V>) {}
    fn dance(&mut self, _: bool) {}
    /// dashes and stops like a real one, or strolls
    fn jerky(&mut self, _: bool) {}
    /// where the head looks; and whether it waits to be told where to go
    fn face(&self) -> f32 {
        -FRAC_PI_2
    }
    fn stay(&mut self, _: bool) {}
    /// 1 the stick insect that sways, 2 the crab with its claws up, 3 the rat that turns and turns, 4 the cat that nods, 5 dies as in a film, 6 waves a leg, 7 press-ups, 8 plays dead as real ones do; 0 none
    fn meme(&mut self, _: i32) {}
    /// the first dance: the feet stand, the body shakes on them
    fn shake(&mut self, _: bool) {}
    /// its cobweb, two corners of the place: there it walks on the threads and does not hang
    fn nest(&mut self, _: Option<(V, V)>) {}
    /// along the edges of the screen to the place nearest to the point; where the floor is
    fn rim(&mut self, _: V, _: f32) {}
    /// dances or is on the way to the thread: not to be called home
    fn away(&self) -> bool {
        false
    }
    /// something moves there: only a jumper sees it
    fn look(&mut self, _: Option<V>) {}
    /// the hunt leads it, one frame at a time: to this place at this speed, the face towards `look`, the body this low; false: it cannot be led now
    fn drive(&mut self, _: V, _: f32, _: V, _: f32) -> bool {
        false
    }
    /// it only watches, one frame at a time: a small way aside it looks with the body alone, and after a turn it stands a while
    fn patient(&mut self) {}
    /// how many times quicker than the screen's its own clock goes (the small ones)
    fn tempo(&mut self, _k: f32) {}
    /// for --stutter: turning on the spot, led by somebody, and what lifted each foot last
    fn why(&self) -> (bool, bool, [u8; 8]) {
        (false, false, [0; 8])
    }
    /// the strike: all at once to this place
    fn lunge(&mut self, _: V) {}
    /// the prey is reached in the middle of a run: stop here
    fn halt(&mut self) {}
    /// running from somebody, this badly (0..1): the huntsman goes in bursts
    fn bolt(&mut self, _: f32) {}
    fn lunging(&self) -> bool {
        false
    }
    /// the front legs close round this point, one frame at a time
    fn prey(&mut self, _: V) {}
    /// waits for the fly to come instead of stalking it
    fn ambushes(&self) -> bool {
        false
    }
    /// lets it go beyond the edge of the screen
    fn hide(&mut self, _: bool) {}
    /// gathers itself before a strike, one frame at a time: 1 as a live one does
    fn coil(&mut self, _: f32) {}
    /// a snap turn: how fast it may turn this frame while it is led
    fn swift(&mut self, _: f32) {}
    /// it has seen something, one frame at a time: stands taller, front legs up, eyes open wide (0 to 1)
    fn alert(&mut self, _: f32) {}
    /// how high above its usual place a leap has carried it
    fn lift(&self) -> f32 {
        0.
    }
    /// dashes like a real one and not like a cartoon
    fn jerks(&self) -> bool {
        true
    }
    /// how far before the middle of its body the prey is, at the jaws
    fn bite(&self) -> f32 {
        1.2
    }
    /// where the fangs are drawn just now, in the same world as `place`: what is held is held there
    fn jaws(&self) -> Option<V> {
        None
    }
    /// from how far it strikes at a fly on the floor
    fn strike(&self) -> f32 {
        8.6
    }
    /// takes the prey with its four front legs
    fn grabs(&self) -> bool {
        false
    }
    /// cleans itself now: draws the legs through the mouth
    fn wash(&mut self) {}
    /// clean its legs although it is being held still; `start`: begin now. Tells whether it is still at it
    fn preen(&mut self, _: bool) -> bool {
        false
    }
    fn washes(&self) -> bool {
        false
    }
    fn state(&self) -> String {
        String::new()
    }
    /// the prey is under it
    fn caught(&mut self) {}
    /// turns where it stands to face a place
    fn turn_to(&mut self, _: V) {}
    /// lifts a long leg and feels about, if it is one that does
    fn feel(&mut self) {}
    /// its own little habit, the one the species is known by: asked for now; whether it is at it; something new has turned up
    fn habit(&mut self) {}
    fn habits(&self) -> bool {
        false
    }
    fn notice(&mut self) {}
    /// puts off cleaning for its own sake, so that it does not clean itself all through the first show
    fn neat(&mut self) {}
}
pub fn tarantula() -> Kind {
    let leg = |x, y, angle, reach, bones| Leg {
        root: V(x, y, -0.05),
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
    Kind {
        high: 0.50,
        speed: 0.95,
        turn: 1.1,
        lift: 0.34,
        pace: 0.36,
        up: 3,
        legs: [
            leg(0.40, 0.26, 33., 2.25, [0.92, 0.42, 0.72, 0.62, 0.34]),
            leg(0.18, 0.34, 68., 1.95, [0.84, 0.40, 0.62, 0.56, 0.32]),
            leg(-0.06, 0.34, 107., 1.90, [0.78, 0.38, 0.60, 0.58, 0.32]),
            leg(-0.26, 0.26, 146., 2.35, [0.95, 0.42, 0.76, 0.74, 0.34]),
        ],
        thick: [0.150, 0.158, 0.150, 0.118, 0.098, 0.070],
        paint: [
            (SOOT, COAL),
            (EMBER, EMBER),
            (COAL, SAND),
            (SOOT, SAND),
            (SOOT, SOOT),
        ],
        fuzz: (46, 0.17),
        body: vec![
            lump(
                false,
                V(0.08, 0., 0.06),
                V(0.60, 0.47, 0.25),
                [0.52, 0.42, 0.40],
                0.,
            ),
            lump(true, V(-1.24, 0., 0.18), V(0.86, 0.66, 0.60), COAL, 1.),
            lump(false, V(-0.42, 0., 0.02), V(0.20, 0.15, 0.14), SOOT, 1.),
            lump(false, V(0.60, 0.13, -0.04), V(0.27, 0.135, 0.20), COAL, 1.),
            lump(false, V(0.60, -0.13, -0.04), V(0.27, 0.135, 0.20), COAL, 1.),
            lump(false, V(0.46, 0., 0.285), V(0.105, 0.115, 0.070), SOOT, 0.),
            lump(true, V(-2.02, 0.12, 0.12), V(0.20, 0.05, 0.05), SOOT, 1.),
            lump(true, V(-2.02, -0.12, 0.12), V(0.20, 0.05, 0.05), SOOT, 1.),
        ],
        beads: vec![
            [0.560, 0.046, 0.330, 0.044],
            [0.515, 0.120, 0.300, 0.040],
            [0.455, 0.072, 0.355, 0.030],
            [0.420, 0.125, 0.320, 0.032],
        ],
        coats: vec![
            Coat {
                lump: 1,
                count: 900,
                long: 0.26,
                col: [1.0, 0.46, 0.20],
            },
            Coat {
                lump: 0,
                count: 170,
                long: 0.07,
                col: SAND,
            },
            Coat {
                lump: 3,
                count: 90,
                long: 0.15,
                col: EMBER,
            },
            Coat {
                lump: 4,
                count: 90,
                long: 0.15,
                col: EMBER,
            },
        ],
        feeler: 0.098,
        palps: [COAL, EMBER, COAL, SAND],
        gloss: false,
        stride: 1.,
        jaw: 1.,
        probe: false,
        leap: false,
        quick: [2.2, 11.5],
    }
}
/// the black widow off her thread: thin lacquered legs with high knees, a small front and a heavy round abdomen
pub fn widow() -> Kind {
    const INK: C = [0.50, 0.50, 0.78];
    const DEEP: C = [0.34, 0.33, 0.56];
    let leg = |x, y, angle, reach, bones| Leg {
        root: V(x, y, -0.03),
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
    Kind {
        high: 0.62,
        speed: 1.15,
        turn: 1.6,
        lift: 0.30,
        pace: 0.27,
        up: 3,
        legs: [
            leg(0.36, 0.17, 30., 2.30, [1.10, 0.26, 0.90, 0.86, 0.26]),
            leg(0.22, 0.23, 66., 1.75, [0.84, 0.22, 0.66, 0.64, 0.22]),
            leg(0.05, 0.23, 108., 1.40, [0.64, 0.18, 0.52, 0.50, 0.20]),
            leg(-0.10, 0.17, 149., 2.30, [1.08, 0.26, 0.86, 0.90, 0.26]),
        ],
        thick: [0.088, 0.076, 0.070, 0.056, 0.044, 0.024],
        paint: [
            (INK, INK),
            (DEEP, DEEP),
            (INK, INK),
            (DEEP, INK),
            (INK, INK),
        ],
        fuzz: (5, 0.07),
        body: vec![
            lump(false, V(0.14, 0., 0.02), V(0.40, 0.30, 0.20), INK, 4.),
            lump(false, V(-0.26, 0., 0.05), V(0.13, 0.10, 0.10), DEEP, 4.),
            lump(true, V(-0.92, 0., 0.26), V(0.70, 0.64, 0.64), INK, 3.),
            lump(true, V(-1.56, 0., 0.08), V(0.12, 0.09, 0.09), DEEP, 4.),
        ],
        beads: vec![
            [0.50, 0.045, 0.110, 0.026],
            [0.48, 0.130, 0.090, 0.026],
            [0.44, 0.050, 0.165, 0.026],
            [0.42, 0.140, 0.140, 0.026],
        ],
        coats: vec![],
        feeler: 0.042,
        palps: [DEEP, DEEP, INK, INK],
        gloss: true,
        stride: 1.,
        jaw: 1.,
        probe: false,
        leap: false,
        quick: [2.0, 7.5],
    }
}
/// the harvestman: no spider at all. One small body without a waist, two eyes on a hump, and legs like hairs with the knees high above it
pub fn harvestman() -> Kind {
    const BARK: C = [0.62, 0.47, 0.36];
    const PALE: C = [0.98, 0.86, 0.66];
    const DARK: C = [0.42, 0.32, 0.28];
    let leg = |x, y, angle, reach, bones| Leg {
        root: V(x, y, -0.02),
        angle,
        reach,
        bones,
    };
    let lump = |at, half, col, kind| Lump {
        tail: false,
        at,
        half,
        col,
        kind,
    };
    Kind {
        high: 0.80,
        speed: 1.35,
        turn: 1.7,
        lift: 0.42,
        pace: 0.34,
        up: 2,
        legs: [
            leg(0.27, 0.20, 36., 2.70, [1.60, 0.24, 1.50, 0.70, 0.55]),
            leg(0.10, 0.27, 63., 3.40, [2.00, 0.26, 1.90, 0.90, 0.80]),
            leg(-0.08, 0.27, 104., 2.55, [1.50, 0.24, 1.42, 0.66, 0.52]),
            leg(-0.24, 0.20, 146., 3.05, [1.85, 0.25, 1.72, 0.80, 0.62]),
        ],
        thick: [0.050, 0.040, 0.038, 0.030, 0.022, 0.012],
        paint: [
            (DARK, BARK),
            (PALE, PALE),
            (BARK, PALE),
            (DARK, PALE),
            (BARK, BARK),
        ],
        fuzz: (0, 0.05),
        body: vec![
            lump(V(-0.08, 0., 0.05), V(0.62, 0.45, 0.35), BARK, 5.),
            lump(V(0.17, 0., 0.38), V(0.095, 0.090, 0.090), DARK, 0.),
        ],
        beads: vec![[0.185, 0.070, 0.405, 0.050]],
        coats: vec![],
        feeler: 0.036,
        palps: [BARK, BARK, PALE, PALE],
        gloss: false,
        stride: 2.1,
        jaw: 0.60,
        probe: true,
        leap: false,
        quick: [5.0, 9.0],
    }
}

/// the jumping spider: a box of a head with two huge eyes in front, short strong legs, a red back and green jaws
pub fn jumper() -> Kind {
    const FELT: C = [0.30, 0.27, 0.28];
    const MILK: C = [0.96, 0.94, 0.90];
    const COAT: C = [0.15, 0.13, 0.15];
    const JADE: C = [0.16, 0.50, 0.34];
    const PITCH: C = [0.14, 0.13, 0.14];
    let leg = |x, y, angle, reach, bones| Leg {
        root: V(x, y, -0.10),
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
    Kind {
        high: 0.50,
        speed: 1.5,
        turn: 6.5,
        lift: 0.20,
        pace: 0.13,
        up: 4,
        legs: [
            leg(0.32, 0.38, 38., 1.42, [0.62, 0.26, 0.44, 0.38, 0.20]),
            leg(0.14, 0.42, 72., 1.20, [0.48, 0.22, 0.34, 0.32, 0.18]),
            leg(-0.08, 0.40, 110., 1.24, [0.50, 0.22, 0.36, 0.34, 0.18]),
            leg(-0.26, 0.28, 143., 1.42, [0.60, 0.25, 0.44, 0.42, 0.20]),
        ],
        thick: [0.098, 0.108, 0.094, 0.072, 0.058, 0.046],
        paint: [
            (PITCH, PITCH),
            (PITCH, PITCH),
            (MILK, PITCH),
            (PITCH, PITCH),
            (MILK, PITCH),
        ],
        fuzz: (20, 0.10),
        body: vec![
            lump(false, V(0.08, 0., 0.10), V(0.58, 0.56, 0.42), COAT, 9.),
            lump(true, V(-0.96, 0., 0.10), V(0.64, 0.50, 0.43), COAT, 6.),
            lump(false, V(-0.42, 0., 0.02), V(0.16, 0.14, 0.13), SOOT, 1.),
            lump(false, V(0.60, 0.150, -0.24), V(0.14, 0.120, 0.21), JADE, 8.),
            lump(
                false,
                V(0.60, -0.150, -0.24),
                V(0.14, 0.120, 0.21),
                JADE,
                8.,
            ),
            lump(
                false,
                V(0.44, 0., 0.08),
                V(0.21, 0.55, 0.36),
                [0.74, 0.68, 0.62],
                1.,
            ),
        ],
        beads: vec![
            [0.600, 0.235, 0.140, 0.205],
            [0.490, 0.525, 0.190, 0.120],
            [0.160, 0.500, 0.340, 0.045],
            [-0.12, 0.450, 0.370, 0.075],
        ],
        coats: vec![
            Coat {
                lump: 1,
                count: 260,
                long: 0.12,
                col: FELT,
            },
            Coat {
                lump: 0,
                count: 260,
                long: 0.10,
                col: FELT,
            },
            Coat {
                lump: 5,
                count: 50,
                long: 0.09,
                col: MILK,
            },
        ],
        feeler: 0.074,
        palps: [COAT, MILK, MILK, MILK],
        gloss: false,
        stride: 0.7,
        jaw: 0.66,
        probe: false,
        leap: true,
        quick: [4.5, 9.0],
    }
}

/// when a habit comes by itself: seconds of quiet till the next one, how far the present one has gone, how much of its pose is on
pub struct Habit {
    due: f32,
    t: f32,
    on: bool,
    pub k: f32,
    pub side: f32,
    since: f32,
    asked: bool,
}
impl Habit {
    pub fn new(seed: u64) -> Habit {
        Habit {
            due: 12. + (seed % 17) as f32,
            t: 0.,
            on: false,
            k: 0.,
            side: 1.,
            since: 0.,
            asked: false,
        }
    }
    /// `calm`: nothing else is going on; anything else stops it at once, and the pose goes off from where it was
    pub fn step(&mut self, dt: f32, calm: bool, settled: bool, long: f32, dice: &mut Dice) {
        self.since += dt;
        if !calm {
            if self.on {
                self.on = false;
                self.due = dice.from(15., 40.);
            }
            self.due = self.due.max(6.);
        } else if !self.on {
            self.due -= dt;
            if (self.asked || self.due < 0.) && settled && self.k == 0. {
                self.on = true;
                self.asked = false;
                self.t = 0.;
                self.side = -self.side;
                self.since = 0.;
                self.due = dice.from(22., 55.);
            }
        } else {
            self.t += dt;
            if self.t > long {
                self.on = false;
            }
        }
        self.k += (self.on as i32 as f32 - self.k) * ez(dt, if self.on { 12. } else { 14. });
        if !self.on && self.k < 0.004 {
            self.k = 0.;
        }
    }
    pub fn time(&self) -> f32 {
        self.t
    }
    pub fn busy(&self) -> bool {
        self.on
    }
    pub fn still(&self) -> bool {
        !self.on && self.k == 0.
    }
    pub fn ask(&mut self) {
        self.asked = true;
    }
    pub fn later(&mut self) {
        if !self.asked && !self.on {
            self.due = self.due.max(20.);
        }
    }
    /// something new: the habit answers it soon, if it was not shown a short while ago
    pub fn notice(&mut self) {
        if !self.on && self.since > 30. {
            self.due = self.due.min(1.2);
        }
    }
}
/// a way through points in time: between two it goes and stops, a real one sharper and so longer still at the ends
pub fn path(t: f32, real: bool, keys: &[(f32, V)]) -> V {
    let mut a = keys[0];
    for &b in &keys[1..] {
        if t < b.0 {
            let u = smooth(((t - a.0) / (b.0 - a.0)).clamp(0., 1.));
            return a.1 + (b.1 - a.1) * if real { smooth(u) } else { u };
        }
        a = b;
    }
    a.1
}
/// the same for one number
pub fn curve(t: f32, real: bool, keys: &[(f32, f32)]) -> f32 {
    let mut a = keys[0];
    for &b in &keys[1..] {
        if t < b.0 {
            let u = smooth(((t - a.0) / (b.0 - a.0)).clamp(0., 1.));
            return a.1 + (b.1 - a.1) * if real { smooth(u) } else { u };
        }
        a = b;
    }
    a.1
}
/// quick taps inside a window of time, 0 outside, soft at both ends
pub fn burst(t: f32, from: f32, to: f32) -> f32 {
    smooth(((t - from) / 0.12).clamp(0., 1.)) * smooth(((to - t) / 0.12).clamp(0., 1.))
}

/// a real one never moves a limb slowly: it stands, goes in one quick stroke and stands again. This holds a pose and lets it follow a slow target only by such strokes;
/// a quick target it follows as it is. N points of one limb in the frame of the body, `tip` the one that is watched
#[derive(Clone, Copy)]
pub struct Stroke<const N: usize> {
    s: [V; N],
    from: [V; N],
    u: f32,
    long: f32,
    rest: f32,
    was: V,
    n: u32,
    on: bool,
    /** since the last stroke began */
    since: f32,
    gap: f32,
}
impl<const N: usize> Stroke<N> {
    pub fn new() -> Self {
        let z = [V(0., 0., 0.); N];
        Stroke {
            s: z,
            from: z,
            u: 1.,
            long: 0.1,
            rest: 1.,
            was: z[0],
            n: 0,
            on: false,
            since: 1.,
            gap: 0.36,
        }
    }
    /// `held`: the limb does something of its own now; else it is the gait's, and goes through unchanged once it is back there. `step`: how far the target gets ahead before a stroke
    pub fn run(
        &mut self,
        to: [V; N],
        tip: usize,
        dt: f32,
        step: f32,
        held: bool,
    ) -> Option<[V; N]> {
        let tv = (to[tip] - self.was).len() / dt.max(1e-4);
        self.was = to[tip];
        if dt <= 0. || !held && !self.on {
            self.s = to;
            self.u = 1.;
            self.on = false;
            return None;
        }
        self.on = true;
        self.rest += dt;
        self.since += dt;
        if self.u >= 1. {
            let d = (to[tip] - self.s[tip]).len();
            let pause = 0.09 + 0.11 * (self.n as f32 * 0.618).fract();
            if tv > 3. && (self.rest < 0.05 /* already on its way */ || self.since >= self.gap) {
                if self.rest >= 0.05 {
                    self.since = 0.;
                    self.n = self.n.wrapping_add(1);
                } /* a quick target it simply follows, and catches up with it in a frame or two */
                let most = (tv * dt * 1.2).max(0.3);
                let k = (most / d.max(most)).min(1.);
                for i in 0..N {
                    self.s[i] = self.s[i] + (to[i] - self.s[i]) * k;
                }
                self.rest = 0.;
            } else if tv <= 3.
                && self.since >= self.gap
                && (!held && d >= 0.015
                    || d > step && self.rest >= pause
                    || d > 3. * step
                    || d > step * 0.3 && (tv < 0.2 && self.rest > 0.1 || self.rest > 0.45))
            {
                self.since = 0.;
                self.from = self.s;
                self.u = 0.;
                self.n = self.n.wrapping_add(1);
                self.long = (d / 6.).clamp(0.05, 0.10);
            }
        }
        let mut out = self.s;
        if self.u < 1. {
            self.u = (self.u + dt / self.long).min(1.);
            if self.u > 0.999 {
                self.u = 1.;
            }
            let e = self.u + (smooth(self.u) - self.u) * 0.3;
            for i in 0..N {
                self.s[i] = self.from[i] + (to[i] - self.from[i]) * e;
            }
            self.rest = 0.;
            out = self.s;
            /* along the floor it does not drag the foot: a little arc */
            let way = (to[tip] - self.from[tip]).flat().len();
            if self.from[tip].2 < 0.10 && to[tip].2 < 0.10 && way > 0.008 && way < 3. * step {
                out[tip].2 += (0.06 + way * 0.5).min(0.12) * (PI * self.u.min(0.9)).sin();
            }
        }
        if !held && self.u >= 1. && (to[tip] - self.s[tip]).len() < 0.015 {
            self.on = false;
            self.s = to;
            return None;
        }
        Some(out)
    }
    pub fn resting(&self) -> bool {
        self.u >= 1.
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood {
    Rest,
    Notice,
    Walk,
    Feel,
    Threat,
}
#[derive(Clone, Copy)]
struct Foot {
    at: V,
    old: V,
    new: V,
    u: f32,
    pace: f32,
    /** how high it was when this step began */
    z0: f32,
    /** how much of the ease in and out its step has */
    soft: f32,
}
impl Foot {
    /** on along its step; below nought it has not started yet */
    fn fly(&mut self, dt: f32) {
        self.u += dt / self.pace;
        if self.u > 0.999 {
            self.u = 1.;
        }
        let u = self.u.max(0.);
        self.at = self.old + (self.new - self.old) * (u + (smooth(u) - u) * self.soft);
    }
}
/// one step of a turn: how far along, how long, how much the body turns in it, which set of legs goes, where the middle was and will be
#[derive(Clone, Copy)]
struct Pivot {
    u: f32,
    long: f32,
    by: f32,
    set: usize,
    c0: V,
    c1: V,
    begun: bool,
}
/// one limb: ends with radii, two colours
#[derive(Clone, Copy, Default)]
#[repr(C)]
pub struct Limb {
    pub a: V,
    pub ra: f32,
    pub b: V,
    pub rb: f32,
    pub ca: C,
    pub cb: C,
}
#[derive(Clone, Copy, Default)]
#[repr(C)]
pub struct Ball {
    pub at: V,
    pub half: V,
    pub m: M,
    pub col: C,
    pub kind: f32,
}
#[path = "sprint.rs"]
mod sprint;
/// how long the legs take from the mouth back to their places
const SNATCH_BACK: f32 = 0.22;
pub struct Beast {
    /** the huntsman's burst, the freeze after it, how badly it wants to run from something (0..1) */
    sprint: Option<sprint::Sprint>,
    breath: f32,
    bolting: f32,
    /** seconds since a snatch began, negative: none */
    snatch: f32,
    /** where the snatched prey is */
    quarry: V,
    hidden: bool,
    fangs: V,
    /** may be beyond the edge of the screen: the little one in its first minutes */
    loose: bool,
    waving: bool,
    aim: f32,
    more: bool,
    /** see Animal::jig: which, is it still wanted, how far in (0..1), seconds of it, the step of the treading and its set of four */
    jigging: u8,
    jig_on: bool,
    jig_k: f32,
    jig_t: f32,
    tread_u: f32,
    tread_set: usize,
    pub quirk: Habit,
    /** the thing it looks at, how long it still minds it, till the next turn, where the retinas point, the head aside */
    seen: Option<V>,
    keen: f32,
    fix: f32,
    gaze: [f32; 2],
    tilt: f32,
    /** a cartoon one in a dash */
    bolts: bool,
    /** a standing harvestman feels round itself with one long leg, then with the other: how far each is out, which one now, seconds left */
    idle: [f32; 2],
    one: i32,
    fumble: f32,
    /** what it still has to clean: 0-7 a leg, 8 the hind pair rubbed together, 9 the face with the palps; what it does now, since when, how long; how far each leg is at the mouth */
    wash: Vec<i32>,
    act: i32,
    acted: f32,
    long: f32,
    groom: [f32; 8],
    wipe: f32,
    /** till the next time; it has eaten and will do it as soon as it sits still */
    clean: f32,
    soiled: bool,
    told: bool,
    pub k: Kind,
    pub p: V,
    pub h: f32,
    pub mood: Mood,
    pub hurry: f32,
    asleep: bool,
    stays: bool,
    afraid: Option<V>,
    room: [V; 2],
    v: f32,
    w: f32,
    t: f32,
    rear: f32,
    low: f32,
    bend: f32,
    sway: f32,
    reach: f32,
    dances: bool,
    /** it has been running: when it halts it stands as it stopped; since when it has halted */
    ran: bool,
    halted: f32,
    shakes: bool,
    meme: i32,
    m: f32,
    mt: f32,
    go: [f32; 5],
    over: f32,
    film: bool,
    dance: f32,
    beat: f32,
    arms: [f32; 8],
    lag: f32,
    clock: f32,
    wait: f32,
    goal: V,
    face: f32,
    feet: [Foot; 8],
    dice: Dice,
    /** 0 on the ground, to 1 sitting down, to 2 in the air */
    hop: f32,
    from: V,
    to: V,
    rest: f32,
    sky: f32,
    glance: f32,
    run: bool,
    fast: bool,
    jerks: bool,
    /** the running gait: four legs down, four in the air */
    gait: f32,
    into: f32,
    /** the body swings on its planted legs after a jerk: how far and how fast */
    rock: [f32; 2],
    /** of the running gait: how long ago a set of legs was lifted, and which */
    last: (f32, usize),
    /** what the hunt wants in this frame: place, speed, where to look, how low */
    led: Option<(V, f32, V, f32)>,
    driven: bool,
    /** a strike on the ground: from, to, seconds gone, seconds in all */
    dash: Option<(V, V, f32, f32)>,
    /** the prey between the front legs, and how far they have closed */
    held: Option<V>,
    at_prey: V,
    grab: f32,
    /** how much the hunt asks it to gather itself, and how much it has */
    wound: f32,
    coil: f32,
    quickly: f32,
    called_up: f32,
    upright: f32,
    /** how fast a broken-off habit is letting go */
    fading: f32,
    stepping: Option<Pivot>,
    /** a drawn one swings past where it turns to, the body only: how far and how fast */
    whip: [f32; 2],
    /** how much of the feeling legs is off the floor while it turns */
    aloft: f32,
    limbs: Vec<Limb>,
    balls: Vec<Ball>,
    tucked: f32,
    /** of a slow led one: the way still to go of its burst, the stand after it and how long that will be */
    lope: V,
    hush: f32,
    then: f32,
    /** how fast a slow led one goes over its little way */
    pace: f32,
    /** where the burst ends and how many sets of legs have been lifted for it */
    plan: Option<V>,
    lifted: u8,
    /** the body looks aside over its standing feet */
    twist: f32,
    patient: bool,
    /** this turn is one big step; the stand after a turn */
    broad: bool,
    poise: f32,
    /** this stretch the huntsman walks instead of running */
    stroll: bool,
    /** the strokes of the real one, legs and palps; the time of this frame */
    legs: [Stroke<5>; 8],
    palps: [Stroke<3>; 2],
    dt: f32,
    cause: [u8; 8],
    tempo: f32,
    /** the way the body has gone */
    gone: f32,
    prev: V,
    /** how fast what it watches goes round it, rad/s, and where that was */
    whirl: f32,
    bearing: f32,
    /** when each foot went up the last two times, and how far the body was */
    ups: [[(f32, f32); 2]; 8],
    /** when a real one last began to turn on the spot, and when each foot last went up */
    spun: f32,
}
impl Animal for Beast {
    fn tempo(&mut self, k: f32) {
        self.tempo = k;
    }
    fn solid(&self) -> bool {
        crate::house::is(&self.k)
    }
    fn jig(&mut self, which: u8) {
        self.jig_on = which != 0;
        if which != 0 && which != self.jigging {
            self.jigging = which;
            self.jig_t = 0.;
            self.jig_k = 0.;
            self.tread_u = 1.;
            if which == 3 {
                for f in &mut self.feet {
                    f.u = 1.;
                    f.z0 = 0.;
                }
            }
        }
    }
    fn tuck(&mut self, k: f32) {
        self.tucked += (k - self.tucked) * 0.3;
        if self.tucked < 0.005 {
            self.tucked = 0.;
        }
    }
    fn why(&self) -> (bool, bool, [u8; 8]) {
        let mut c = self.cause;
        for i in 0..8 {
            if self.legs[i].on {
                c[i] = 8;
            }
        }
        (self.stepping.is_some(), self.driven, c)
    }
    fn step(&mut self, dt: f32, touch: Option<V>) {
        self.go_on(dt, touch)
    }
    fn drive(&mut self, to: V, speed: f32, look: V, low: f32) -> bool {
        if speed > 30.
            && self.jerks
            && crate::huntsman::flat(&self.k)
            && self.hop == 0.
            && self.dash.is_none()
        {
            if self.sprint.is_some() {
                return true;
            }
            let goal = if self.hidden { to } else { self.inside(to) };
            if (goal - self.p).flat().len() > 1.5 {
                if self.breath <= 0. {
                    self.burst_to(goal, speed, look);
                } else {
                    self.led = Some((self.p, 0., look, low));
                }
                return true;
            }
            self.led = Some((to, 28., look, low));
            return true;
        }
        self.led = Some((to, speed, look, low));
        true
    }
    fn halt(&mut self) {
        self.pull_up();
    }
    fn bolt(&mut self, k: f32) {
        self.bolting = k;
    }
    fn lunge(&mut self, to: V) {
        let to = V(to.0, to.1, self.p.2);
        let away = (to - self.p).flat().len();
        if self.jerks && crate::huntsman::flat(&self.k) && away > 3. {
            let top = (away / 0.14).clamp(30., 58.) + self.dice.from(0., 7.);
            self.bolt_off(to, top, away, to + (to - self.p), true);
        } else if self.k.leap {
            self.from = self.p;
            self.to = to;
            self.hop = 1.;
        } else if self.grabs() {
            let way = (to - self.p).flat().unit();
            self.quarry = to + way * self.bite();
            self.snatch = 0.;
            let slow = if self.jerks { 1. } else { 1.8 };
            self.dash = Some((
                self.p,
                to,
                -0.08 * slow, /* the legs go first */
                0.16 * slow,
            ));
        } else {
            let far = (to - self.p).flat().len();
            self.dash = Some((
                self.p,
                to,
                0.,
                if crate::huntsman::flat(&self.k) {
                    0.02 + far / 30.
                } else if self.jerks {
                    0.07 + far / 30.
                } else {
                    0.16 + far / 14.
                },
            ));
        }
    }
    fn lunging(&self) -> bool {
        self.sprint.map_or(false, |s| s.pounce)
            || self.dash.is_some()
            || self.hop >= 1.
            || self.snatch >= 0. && self.snatch < self.snatch_long()
    }
    fn jerks(&self) -> bool {
        self.jerks
    }
    fn coil(&mut self, k: f32) {
        self.wound = k;
    }
    fn swift(&mut self, k: f32) {
        self.quickly = k;
    }
    fn alert(&mut self, k: f32) {
        self.called_up = k;
    }
    fn lift(&self) -> f32 {
        self.sky
    }
    fn prey(&mut self, at: V) {
        self.held = Some(at);
    }
    fn ambushes(&self) -> bool {
        crate::huntsman::flat(&self.k)
    }
    fn hide(&mut self, yes: bool) {
        self.hidden = yes;
        if yes && self.mood == Mood::Threat {
            self.go(Mood::Rest);
        } /* no rearing up: it is gone at once */
    }
    fn grabs(&self) -> bool {
        !self.k.leap && !self.k.probe && !self.k.gloss && !crate::huntsman::flat(&self.k)
    }
    fn strike(&self) -> f32 {
        if crate::house::is(&self.k) {
            4.5
        } else if self.grabs() {
            3.3 /* from ambush, short and straight: the body goes less than its length */
        } else if self.k.probe {
            5.6 /* a harvestman only pounces */
        } else {
            8.6
        }
    }
    fn jaws(&self) -> Option<V> {
        Some(self.fangs)
    }
    fn bite(&self) -> f32 {
        if self.k.leap {
            1.25
        } else if self.k.probe {
            1.1
        } else if self.k.gloss {
            1.3
        } else {
            1.4
        }
    }
    fn place(&self) -> V {
        V(self.p.0, self.p.1, 0.4)
    }
    fn limbs(&self) -> &[Limb] {
        &self.limbs
    }
    fn balls(&self) -> &[Ball] {
        &self.balls
    }
    fn fur(&self) -> Vec<[f32; 11]> {
        fur(&self.k)
    }
    fn tiny(&self) -> u8 {
        if self.k.leap {
            2
        } else if crate::house::is(&self.k)
            || self.k.probe
            || self.k.gloss
            || crate::huntsman::flat(&self.k)
        {
            0
        } else {
            1
        }
    }
    fn calm(&self) -> bool {
        self.still()
    }
    fn planted(&self) -> u8 {
        (0..8).fold(0, |m, i| m | ((self.feet[i].u >= 1.) as u8) << i)
    }
    fn threat(&self) -> bool {
        self.mood == Mood::Threat
    }
    fn afraid(&self) -> bool {
        self.afraid.is_some()
    }
    fn span(&self) -> f32 {
        if crate::huntsman::flat(&self.k) {
            11.8 /* its feet were measured 5.6 away */
        } else {
            8.8
        }
    }
    fn dancing(&self) -> Option<(usize, f32)> {
        if (1..8).contains(&self.meme) && self.m > 0.3 {
            Some((1 + self.meme as usize, self.mt))
        } else if self.shakes && self.mood == Mood::Rest {
            Some((1, self.t))
        } else if self.dances && self.mood == Mood::Rest && self.dance > 0.3 {
            Some((0, self.beat / 1.9))
        } else {
            None
        }
    }
    fn probe(&self) -> Probe {
        let r = self.room;
        let (w, h) = (r[1].0 - r[0].0, r[1].1 - r[0].1);
        let q = V(
            self.p
                .0
                .clamp(r[0].0 - w * 0.158 + 2.0, r[1].0 + w * 0.158 - 2.0),
            self.p
                .1
                .clamp(r[0].1 - h * 0.231 + 1.4, r[1].1 + h * 0.308 - 2.2),
            self.p.2,
        );
        Probe {
            h: self.h,
            p: self.p,
            hop: self.hop,
            dash: self.dash.is_some(),
            meme: self.meme,
            act: self.m.max(self.dance),
            outside: if w > 8. { self.p - q } else { V(0., 0., 0.) },
            feet: std::array::from_fn(|i| {
                (
                    self.feet[i].at,
                    self.feet[i].u,
                    self.arms[i] > 0.01
                        || self.groom[i] > 0.01
                        || self.quirk.k > 0. && i < 4
                        || self.rear > 0.01 && i < 4
                        || self.upright > 0. && i < 2
                        || self.coil > 0. && i < 4
                        || self.grab > 0. && i < 2
                        || self.over > 0.
                        || self.k.probe && i / 2 == 1,
                )
            }),
            v: self.v,
        }
    }
    fn glossy(&self) -> bool {
        self.k.gloss
    }
    fn loose(&mut self, on: bool) {
        self.loose = on;
    }
    fn resized(&mut self, k: f32) {
        let by = (self.p * (k - 1.)).flat();
        self.put(self.p + by, self.h);
        for q in [
            &mut self.goal,
            &mut self.from,
            &mut self.to,
            &mut self.prev,
            &mut self.fangs,
            &mut self.quarry,
            &mut self.at_prey,
        ] {
            *q = *q + by;
        }
        if let Some(q) = &mut self.dash {
            q.0 = q.0 + by;
            q.1 = q.1 + by;
        }
        if let Some(q) = &mut self.plan {
            *q = *q + by;
        }
        if let Some(q) = &mut self.stepping {
            q.c0 = q.c0 + by;
            q.c1 = q.c1 + by;
        }
        self.seen = None;
        self.room = [self.room[0] * k, self.room[1] * k];
    }
    fn put(&mut self, at: V, head: f32) {
        let (from, turn) = (self.p, head - self.h);
        let go = |q: V| {
            let d = V(q.0 - from.0, q.1 - from.1, 0.).turn(turn);
            V(at.0 + d.0, at.1 + d.1, q.2)
        };
        for f in &mut self.feet {
            f.at = go(f.at);
            f.old = go(f.old);
            f.new = go(f.new);
        }
        self.p = V(at.0, at.1, self.p.2);
        self.h = head;
    }
    fn room(&mut self, a: V, b: V) {
        self.room = [a, b];
    }
    fn mood(&self) -> String {
        format!("{:?}", self.mood)
    }
    fn rush(&mut self, k: f32) {
        self.hurry = k;
    }
    fn sleep(&mut self, yes: bool) {
        self.asleep = yes;
    }
    fn jerky(&mut self, yes: bool) {
        self.jerks = yes;
    }
    fn face(&self) -> f32 {
        self.h + self.twist
    }
    fn patient(&mut self) {
        self.patient = true;
    }
    fn stay(&mut self, yes: bool) {
        self.stays = yes;
    }
    fn fear(&mut self, at: Option<V>) {
        self.afraid = at;
    }
    fn caught(&mut self) {
        self.go(Mood::Threat);
        self.clean = 1.5;
    }
    fn preen(&mut self, start: bool) -> bool {
        self.told = true;
        if start {
            self.clean = 0.;
        }
        self.act >= 0 || !self.wash.is_empty()
    }
    fn wash(&mut self) {
        self.soiled = true;
        self.clean = 0.6;
    }
    fn washes(&self) -> bool {
        self.act >= 0
    }
    fn turn_to(&mut self, at: V) {
        let d = (at - self.p).flat();
        if d.len() > 0.4 && matches!(self.mood, Mood::Rest | Mood::Feel) {
            self.face = d.1.atan2(d.0);
            self.glance = 3.;
            self.keen = 0.;
            self.go(Mood::Rest);
        }
    }
    fn neat(&mut self) {
        if !self.soiled && self.act < 0 {
            self.clean = self.clean.max(20.);
        }
        self.quirk.later();
    }
    fn habit(&mut self) {
        self.quirk.ask();
    }
    fn habits(&self) -> bool {
        !crate::huntsman::flat(&self.k) && self.quirk.busy()
    }
    fn notice(&mut self) {
        self.quirk.notice();
    }
    fn feel(&mut self) {
        if self.k.probe {
            self.one = 0;
            self.fumble = 3.5;
        }
    }
    fn state(&self) -> String {
        format!("act {} {:.2} of {:.2} groom {:.2?} idle {:.2?} turning {:.1} hop {:.2} steps {:.2?} {:?}", self.act, self.acted, self.long, self.groom, self.idle, self.w, self.hop, self.feet.iter().map(|f| f.u).collect::<Vec<_>>(), self.mood)
    }
    fn look(&mut self, at: Option<V>) {
        if !self.k.leap {
            return;
        }
        if let Some(a) = at {
            let near = (a - self.p).flat().len() < 11.;
            if near && self.seen.map_or(true, |s| (s - a).len() > 0.25) {
                if self.keen <= 0. {
                    self.fix = self.dice.from(0.10, 0.30);
                }
                self.keen = self.dice.from(2.5, 5.);
                self.seen = Some(a);
            }
        }
    }
    fn meme(&mut self, n: i32) {
        if n > 0 && self.meme == 0 {
            self.go(Mood::Rest);
        }
        if n != self.meme {
            self.mt = 0.;
        }
        self.meme = n;
    }
    fn shake(&mut self, on: bool) {
        if on && !self.shakes {
            self.go(Mood::Rest);
        }
        self.shakes = on;
    }
    fn dance(&mut self, on: bool) {
        if on && !self.dances {
            self.go(Mood::Rest);
        }
        self.dances = on;
    }
}
/// the fit of a dying one: comes at once, fades, comes again weaker
fn fit(t: f32) -> f32 {
    let p = |from: f32, k: f32| {
        if t < from {
            0.
        } else {
            k * (-(t - from) * 3.2).exp()
        }
    };
    (p(4.2, 1.) + p(5.0, 0.55) + p(7.55, 0.35)).min(1.)
}
fn side(i: usize) -> f32 {
    1. - 2. * (i % 2) as f32
}
impl Beast {
    pub fn new(k: Kind, p: V, h: f32, seed: u64) -> Beast {
        let f = Foot {
            at: V(0., 0., 0.),
            old: V(0., 0., 0.),
            new: V(0., 0., 0.),
            u: 1.,
            pace: 0.3,
            z0: 0.,
            soft: 1.,
        };
        let mut s = Beast {
            sprint: None,
            breath: 0.,
            bolting: 0.,
            jigging: 0,
            jig_on: false,
            jig_k: 0.,
            jig_t: 0.,
            tread_u: 1.,
            tread_set: 1,
            tucked: 0.,
            snatch: -1.,
            quarry: V(0., 0., 0.),
            hidden: false,
            fangs: V(0., 0., 0.),
            loose: false,
            waving: false,
            aim: 0.,
            more: false,
            quirk: Habit::new(seed.wrapping_mul(2654435761) >> 7),
            k,
            p,
            h,
            mood: Mood::Rest,
            hurry: 0.,
            asleep: false,
            stays: false,
            afraid: None,
            room: [V(-2.4, -1.3, 0.), V(2.4, 1.6, 0.)],
            v: 0.,
            w: 0.,
            t: 0.,
            rear: 0.,
            low: 0.,
            bend: 0.,
            sway: 0.,
            reach: 0.,
            dances: false,
            ran: false,
            halted: 0.,
            shakes: false,
            meme: 0,
            m: 0.,
            mt: 0.,
            go: [0.; 5],
            over: 0.,
            film: true,
            seen: None,
            keen: 0.,
            fix: 0.,
            gaze: [0.; 2],
            tilt: 0.,
            bolts: false,
            idle: [0.; 2],
            one: -1,
            fumble: 4.,
            wash: vec![],
            act: -1,
            acted: 0.,
            long: 0.,
            groom: [0.; 8],
            wipe: 0.,
            clean: 25.,
            soiled: false,
            told: false,
            dance: 0.,
            beat: 0.,
            arms: [0.; 8],
            lag: h,
            clock: 0.,
            wait: 11.,
            goal: p,
            face: h,
            feet: [f; 8],
            dice: Dice(seed | 1),
            hop: 0.,
            from: p,
            to: p,
            rest: 0.,
            sky: 0.,
            glance: 1.,
            run: false,
            fast: false,
            jerks: false,
            gait: 0.,
            into: 0.,
            rock: [0.; 2],
            last: (10., 0),
            led: None,
            driven: false,
            dash: None,
            held: None,
            at_prey: V(0., 0., 0.),
            grab: 0.,
            wound: 0.,
            coil: 0.,
            quickly: 0.,
            called_up: 0.,
            upright: 0.,
            fading: 0.,
            stepping: None,
            whip: [0.; 2],
            aloft: 0.,
            limbs: vec![],
            balls: vec![],
            lope: V(0., 0., 0.),
            hush: 0.,
            then: 0.,
            pace: 0.,
            plan: None,
            lifted: 0,
            twist: 0.,
            patient: false,
            broad: false,
            poise: 0.,
            stroll: false,
            cause: [0; 8],
            tempo: 1.,
            gone: 0.,
            prev: V(0., 0., 0.),
            whirl: 0.,
            bearing: 0.,
            ups: [[(-9., 0.); 2]; 8],
            spun: -9.,
            legs: [Stroke::new(); 8],
            palps: [Stroke::new(); 2],
            dt: 0.,
        };
        s.land();
        s.pose();
        s
    }
    pub fn land(&mut self) {
        for i in 0..8 {
            let j = V(self.dice.from(-0.08, 0.08), self.dice.from(-0.08, 0.08), 0.);
            self.feet[i].at = self.home(i, 0.) + j;
            self.feet[i].u = 1.;
        }
    }
    /// where a foot likes to stand if the body goes on like this for a while
    fn home(&self, i: usize, later: f32) -> V {
        let l = &self.k.legs[i / 2];
        let a = l.angle.to_radians() * side(i);
        self.p
            + V(self.v * later, 0., 0.).turn(self.h + self.w * later / 2.)
            + V(a.cos() * l.reach, a.sin() * l.reach, 0.).turn(self.h + self.w * later)
                * (1. - self.tucked)
                * if i < 2 && crate::house::is(&self.k) {
                    /* on the run its first feet come down nearer: the knee has to bend */
                    1. - 0.18 * (self.v.abs() / self.k.quick[0]).min(1.)
                } else {
                    1.
                }
    }
    fn go(&mut self, m: Mood) {
        self.mood = m;
        self.clock = 0.;
    }
    fn still(&self) -> bool {
        self.jigging == 0
            && self.quirk.still()
            && self.rock == [0.; 2]
            && self.gaze == [0.; 2]
            && self.act < 0
            && self.wipe == 0.
            && self.groom == [0.; 8]
            && self.legs.iter().all(|x| x.resting())
            && self.mood == Mood::Rest
            && self.v < 0.03
            && self.w.abs() < 0.03
            && self.rear < 0.02
            && self.sway < 0.02
            && self.dance < 0.02
            && self.m < 0.02
            && self.over < 0.01
            && self.reach < 0.02
            && self.idle == [0.; 2]
            && self.hop == 0.
            && self.low.abs() < 0.03 + 0.4 * self.asleep as i32 as f32
            && self.feet.iter().all(|f| f.u >= 1.)
    }
    /// the nearest place to `v` it is let to stand on
    fn inside(&self, v: V) -> V {
        let r = self.room;
        let (w, h) = (r[1].0 - r[0].0, r[1].1 - r[0].1);
        if w > 8. && !self.hidden {
            V(
                v.0.clamp(r[0].0 - w * 0.158 + 2.0, r[1].0 + w * 0.158 - 2.0),
                v.1.clamp(r[0].1 - h * 0.231 + 1.4, r[1].1 + h * 0.308 - 2.2),
                v.2,
            )
        } else {
            v
        }
    }
    fn go_on(&mut self, dt: f32, touch: Option<V>) {
        self.t += dt;
        self.dt = dt;
        self.clock += dt;
        let (mut goal, mut face, mut low, mut rear) = (None, None, 0., 0.);
        // even in fright she does not leave the screen; the room is the inner part of it
        let r = self.room;
        let (w, h) = (r[1].0 - r[0].0, r[1].1 - r[0].1);
        if w > 8. && self.hop == 0. && !self.hidden && !self.loose {
            let q = V(
                self.p
                    .0
                    .clamp(r[0].0 - w * 0.158 + 2.0, r[1].0 + w * 0.158 - 2.0),
                self.p
                    .1
                    .clamp(r[0].1 - h * 0.231 + 1.4, r[1].1 + h * 0.308 - 2.2),
                self.p.2,
            );
            if (q - self.p).len() > 0. {
                self.p = self.p + (q - self.p) * ez(dt, 10.);
            }
        }
        // a goal beyond that edge is never reached: it would march on the spot, pushed there and pulled back, so it walks up to the edge and stops
        self.breath -= dt;
        if !matches!(self.mood, Mood::Walk | Mood::Notice) {
            self.bolting = 0.;
        }
        if self.bolting > 0.25
            && self.mood == Mood::Walk
            && self.jerks
            && crate::huntsman::flat(&self.k)
            && self.sprint.is_none()
            && self.breath <= 0.
            && self.hop == 0.
        {
            let goal = self.inside(self.goal);
            if (goal - self.p).flat().len() > 2.5 {
                self.burst_to(goal, 20. + 46. * self.bolting, goal);
            }
        }
        if self.sprint.is_some() {
            if touch.is_some() || self.mood == Mood::Threat {
                self.pull_up();
            } else {
                self.led = None;
                self.held = None;
                self.quickly = 0.;
                self.called_up = 0.;
                self.wound = 0.;
                self.patient = false;
                self.sprinting(dt);
                self.pose();
                return;
            }
        }
        let led = self
            .led
            .take()
            .filter(|_| self.mood != Mood::Threat)
            .map(|l| (self.inside(l.0), l.1, l.2, l.3));
        self.driven = led.is_some() || self.dash.is_some();
        if self.driven {
            self.mood = Mood::Rest;
            self.clock = 0.;
            self.goal = self.p;
        }
        let swift = std::mem::take(&mut self.quickly);
        if swift > 0. {
            self.face = self.h; /* it stays turned where it looked */
        }
        let up = std::mem::take(&mut self.called_up);
        self.upright += (up - self.upright) * ez(dt, if up > self.upright { 14. } else { 6. });
        if self.upright < 0.01 {
            self.upright = 0.;
        }
        let wound = std::mem::take(&mut self.wound);
        self.coil += (wound - self.coil) * ez(dt, if wound > self.coil { 14. } else { 30. });
        if self.coil < 0.01 {
            self.coil = 0.;
        }
        if self.snatch >= 0. {
            self.snatch += dt;
            if self.snatch > self.snatch_long() + SNATCH_BACK
                || self.mood == Mood::Threat
                || self.over > 0.
            {
                self.snatch = -1.;
            } else {
                for i in 0..4 {
                    let at = self.home(i, 0.);
                    let f = &mut self.feet[i];
                    f.at = at;
                    f.old = at;
                    f.new = at;
                    f.u = 1.;
                }
            }
        }
        match self.held.take() {
            Some(at) => {
                self.at_prey = at;
                self.grab += (1. - self.grab) * ez(dt, 16.);
            }
            None => {
                self.grab -= self.grab * ez(dt, 7.);
                if self.grab < 0.01 {
                    self.grab = 0.;
                }
            }
        }
        if let Some(t) = touch {
            if (t - self.p).flat().len() < 1.25 {
                self.go(Mood::Threat);
            } else {
                self.goal = t;
                let m = if matches!(self.mood, Mood::Rest | Mood::Feel) {
                    Mood::Notice
                } else {
                    Mood::Walk
                };
                self.go(m);
            }
        }
        self.goal = self.inside(self.goal);
        match self.mood {
            Mood::Rest => {
                if self.k.leap && !self.asleep {
                    self.watch(dt);
                }
                face = Some(self.face);
                if self.asleep {
                    low = 0.32 * self.k.high;
                }
                if self.clock > self.wait && !self.asleep && !self.stays {
                    let r = self.room;
                    self.goal = V(
                        self.dice.from(r[0].0, r[1].0),
                        self.dice.from(r[0].1, r[1].1),
                        0.,
                    );
                    self.wait = self.dice.from(9., 18.)
                        * if crate::huntsman::flat(&self.k) {
                            3.5
                        } else {
                            1.
                        };
                    self.go(Mood::Walk);
                }
            }
            Mood::Notice => {
                low = 0.14;
                if self.clock > if self.jerks { 0.13 } else { 0.55 } {
                    self.go(Mood::Walk);
                }
            }
            Mood::Walk => {
                goal = Some(self.goal);
                if (self.goal - self.p).flat().len() < 0.30 {
                    self.go(Mood::Feel);
                }
            }
            Mood::Feel => {
                low = 0.05;
                if self.clock > 2.4 {
                    self.face = -FRAC_PI_2 + self.dice.from(-0.75, 0.75);
                    self.go(Mood::Rest);
                }
            }
            Mood::Threat => {
                if self.k.probe {
                    face = Some(self.h);
                } else {
                    rear = 1.;
                    face = Some(-FRAC_PI_2 - 0.15);
                }
                if self.clock > 3.4 {
                    self.face = -FRAC_PI_2 + self.dice.from(-0.5, 0.5);
                    self.go(Mood::Rest);
                }
            }
        }
        if self.dances && self.mood == Mood::Feel {
            self.go(Mood::Rest);
        }
        let on = self.dances && self.mood == Mood::Rest;
        self.dance += (on as i32 as f32 - self.dance) * ez(dt, 3.);
        self.beat = if on || self.dance > 0.02 {
            self.beat + dt * 1.9
        } else {
            0.
        };
        let figure = (self.beat / 8.) as i32 % 4;
        let slide = if (self.beat / 4.) as i32 % 2 == 0 {
            1.
        } else {
            -1.
        }; // 114 beats a minute, a figure lasts eight of them
        if on {
            self.clock = 0.;
            goal = None;
            face = Some(-FRAC_PI_2 + 0.35 * (self.beat * PI / 4.).sin());
        }
        if self.meme > 0 && self.mood == Mood::Feel {
            self.go(Mood::Rest);
        }
        let fun = if self.mood == Mood::Rest {
            self.meme
        } else {
            0
        };
        self.m += ((fun > 0) as i32 as f32 - self.m) * ez(dt, 5.);
        self.mt += dt;
        if fun == 5 && self.mt > 10.8 {
            self.mt = 0.;
        }
        let (t, long) = (self.mt, if self.k.probe { 1.0 } else { 0.55 });
        let hop = (t * 2.08 * PI).sin().abs();
        let aim = match fun {
            // side, up, forward, roll, nod
            1 => {
                let s = (t * 6.6).sin();
                let s = s * (1.25 - 0.25 * s * s);
                [
                    0.86 * long * s,
                    -0.10 * long * (1. - s * s) - 0.10,
                    0.06 * (t * 13.2).sin(),
                    -0.26 * s,
                    0.,
                ]
            }
            2 => [
                0.,
                -0.16 + 0.26 * hop,
                0.,
                0.10 * (t * 2.08 * PI).sin(),
                -0.12,
            ],
            3 => [0., 0.10, 0., 0., 0.],
            4 => {
                let n = (t * 2.0 * PI).sin().max(0.).powf(0.7);
                [
                    0.10 * (t * PI).sin(),
                    -0.13 * n,
                    0.10 * n,
                    0.16 * (t * PI).sin(),
                    0.42 * n,
                ]
            }
            5 => {
                let q = fit(t);
                [
                    0.05 * q * (t * 31.).sin(),
                    0.10 * q * (t * 26.).sin().abs(),
                    0.,
                    0.16 * q * (t * 29.).sin(),
                    0.10 * q * (t * 23.).sin(),
                ]
            }
            8 => [0., 0., 0., 0.07 * (t * 2.3).sin(), 0.05 * (t * 1.7).sin()],
            6 => [
                0.10 * (t * 4.4).sin(),
                0.08,
                0.,
                0.10 * (t * 4.4).sin(),
                -0.10,
            ],
            7 => {
                let s = 0.5 - 0.5 * (t * 1.5 * PI).cos();
                [0., 0.10 - 0.62 * s, 0.05 * s, 0., 0.06]
            }
            _ => [0.; 5],
        };
        let leans = self.k.leap && fun == 0;
        for (n, (g, a)) in self.go.iter_mut().zip(aim).enumerate() {
            if leans && n == 3 {
                continue;
            }
            *g += (a - *g) * ez(dt, 18.);
            if a == 0. && g.abs() < 1e-3 {
                *g = 0.;
            }
        }
        if self.k.leap {
            let awake = self.mood == Mood::Rest && !self.asleep && fun == 0;
            let minds = awake && self.keen > 0. && self.seen.is_some();
            let want = if minds {
                let d = (self.seen.unwrap() - self.p).flat();
                let off = around(d.1.atan2(d.0) - self.h);
                [
                    (off * 0.9).clamp(-0.55, 0.55) + 0.16 * (self.t * 4.3).sin(),
                    0.13 * (self.t * 2.9).sin(),
                ]
            } else {
                [0.; 2]
            };
            for (g, w) in self.gaze.iter_mut().zip(want) {
                *g += (w - *g) * ez(dt, 16.);
                if w == 0. && g.abs() < 0.01 {
                    *g = 0.;
                }
            }
            let lean = if awake { self.tilt } else { 0. };
            self.go[3] += (lean - self.go[3]) * ez(dt, 14.) * (fun == 0) as i32 as f32;
            if lean == 0. && self.go[3].abs() < 1e-3 && fun == 0 {
                self.go[3] = 0.;
            }
        }
        if fun > 0 {
            self.clock = 0.;
            goal = None;
            face = if fun == 3 { None } else { Some(-FRAC_PI_2) };
        }
        if fun == 3 {
            let a = 2.3 * dt * self.m;
            self.h += a;
            self.lag += a;
            self.face = self.h;
            let p = self.p;
            for f in &mut self.feet {
                for v in [&mut f.at, &mut f.old, &mut f.new] {
                    *v = p + (*v - p).turn(a);
                }
            }
        } // all of it at once, as on a plate, with a stone face
        let lie = matches!(fun, 5 | 8) && t < 8.6;
        if lie {
            self.film = fun == 5;
        }
        self.over = if lie {
            (self.over + dt / 0.42).min(1.)
        } else {
            (self.over - dt / 0.36).max(0.)
        };
        if fun == 2 {
            let to = if (t * 2.08 / 4.) as i32 % 2 == 0 {
                1.
            } else {
                -1.
            };
            self.p = self.p + V(0., to * self.m * 0.62 * self.k.speed * dt, 0.).turn(self.h);
        }
        for i in 0..8 {
            let (k, s, wave) = (i / 2, side(i), (self.beat * PI).sin());
            let up = if fun == 2 && k == 0 {
                0.80 + 0.20 * hop
            } else if fun == 4 && i == 0 {
                0.16 * (t * 4. * PI).sin().max(0.)
            } else if fun == 6 && i == 0 {
                1.
            } else if !on {
                0.
            } else {
                match (figure, k) {
                    (0, 0) => (wave * s * 1.6).clamp(0., 1.),
                    (1, 0) => 0.62,
                    (2, 0) => 1.,
                    (2, 1) if !self.k.probe => 0.45,
                    (3, 0) if s == slide => 1.,
                    _ => 0.,
                }
            };
            self.arms[i] += (up - self.arms[i]) * ez(dt, 11.);
            if self.arms[i] < 0.004 {
                self.arms[i] = 0.;
            }
        }
        self.habit_step(dt);
        self.washing(dt);
        if self.shakes && self.mood == Mood::Feel {
            self.go(Mood::Rest);
        }
        let still = self.shakes && self.mood == Mood::Rest;
        if still {
            self.clock = 0.;
        }
        let shaken = (still || self.k.probe && self.mood == Mood::Threat) as i32 as f32;
        self.sway += (shaken - self.sway) * ez(dt, if shaken > 0. { 9. } else { 2.4 });
        let feel = (self.k.probe && self.mood != Mood::Rest) as i32 as f32;
        self.reach += (feel - self.reach) * ez(dt, 3.);
        if self.k.probe {
            let free = self.mood == Mood::Rest && self.quirk.still() && self.hurry > 0.3 /* not while it steals up to somebody */ && !self.asleep && self.act < 0 && self.over == 0. && !self.dances && !self.shakes && self.meme == 0;
            self.fumble -= dt;
            if !free {
                self.one = -1;
                self.fumble = self.fumble.max(1.5);
            } else if self.fumble < 0. {
                if self.one < 0 {
                    self.one = (self.dice.one() < 0.5) as i32;
                    self.fumble = self.dice.from(3., 5.);
                } else if self.dice.one() < 0.35 {
                    self.one = 1 - self.one;
                    self.fumble = self.dice.from(3., 5.);
                } else {
                    self.one = -1;
                    self.fumble = self.dice.from(16., 36.);
                }
            }
            for k in 0..2 {
                let to = (self.one == k as i32) as i32 as f32;
                let v = &mut self.idle[k];
                *v += (to - *v) * ez(dt, 3.);
                if to == 0. && *v < 0.01 {
                    *v = 0.;
                }
            }
        }
        self.low += (low - self.low) * ez(dt, if self.jerks { 16. } else { 7. });
        self.rear += (rear - self.rear)
            * ez(
                dt,
                if rear > self.rear {
                    if self.jerks {
                        13.
                    } else {
                        7.
                    }
                } else if self.jerks {
                    11.
                } else {
                    2.2
                },
            );
        let (mut want, mut turn) = (0f32, 0f32);
        if let Some(g) = goal {
            let d = (g - self.p).flat();
            turn = around(d.1.atan2(d.0) - self.h);
            let l = d.len();
            want = (self.k.speed * (1. + self.hurry * (l * 0.3).min(1.8))).min(l * 1.6)
                * turn.cos().max(0.).powi(2)
                * (0.80 + 0.20 * (self.t * 2.3).sin());
            /* the drawn one eases in as before, but not for ever: it crept the last stretch and its legs went on treading. The heavy one is slow, so its floor is higher in its own measure */
            if !self.jerks && !self.k.leap && !self.k.probe {
                let last = if self.k.gloss || crate::huntsman::flat(&self.k) {
                    1.0
                } else {
                    1.5
                };
                want = want.max(last * self.k.speed * turn.cos().max(0.).powi(2));
            }
        } else if let Some(f) = face {
            turn = around(f - self.h);
            if turn.abs() < 0.06 {
                turn = 0.;
            }
        }
        if on && figure == 1 {
            turn = if (self.beat / 32.) as i32 % 2 == 0 {
                0.70
            } else {
                -0.70
            };
        }
        if on && figure == 3 {
            let q = self.dance * 0.55 * self.k.speed * (self.beat * PI).sin().abs() * slide;
            self.p = self.p + V(0., q * dt, 0.).turn(self.h);
        }
        let mut brake = 4.;
        if let (Some(a), Mood::Walk | Mood::Notice) = (self.afraid, self.mood) {
            let d = (a - self.p).flat();
            let ahead = d.unit().dot(V(self.h.cos(), self.h.sin(), 0.));
            if d.len() < 5.5 && ahead > -0.1 {
                want = -1.5 * self.k.speed * (0.25 + ahead.max(0.));
                brake = 16.;
            }
        }
        // the true pace, by measurements: a tarantula runs 20-50 cm a second and hurries by more steps, not by longer ones. They stand like a stone, creep or dash, and stand again
        if self.jerks && self.hop == 0. && matches!(self.mood, Mood::Walk) {
            let (long, hurried) = (self.k.probe, self.hurry > 1.2);
            self.rest -= dt; /* the heavy one walks slowly and evenly, with rare short stands; it dashes only when frightened, called or after prey */
            let calm =
                !hurried && !self.k.leap && !long && self.k.high > 0.4 && !self.k.coats.is_empty();
            let left = goal.map_or(0., |g| (g - self.p).flat().len());
            let aimed = turn.abs() < 0.12;
            if self.k.leap && self.rest <= 0. && !self.run && !aimed {
                self.rest = 0.03;
            }
            // first it turns its face there
            else if self.k.leap
                && self.rest <= 0.
                && !self.run
                && left > 3.4
                && self.dice.one() < if hurried { 0.85 } else { 0.55 }
            {
                let far = (left - 0.05).min(self.dice.from(5.0, 11.0));
                self.from = self.p;
                self.to = self.p + (goal.unwrap() - self.p).flat().unit() * far;
                self.hop = 0.001;
                self.rest = 0.1;
            } else if self.rest <= 0. {
                self.run = !self.run;
                if self.run {
                    self.fast = hurried
                        || !calm
                            && self.hurry > 0.5
                            && self.dice.one()
                                < if (self.goal - self.p).flat().len() > 5. {
                                    0.75
                                } else {
                                    0.35
                                };
                }
                self.rest = if crate::huntsman::flat(&self.k) {
                    self.fast = hurried;
                    if self.run {
                        self.stroll = self.dice.one() < 0.4;
                    } /* it runs or walks evenly; it bursts only when frightened, called or after prey */
                    crate::huntsman::rest(self.run, hurried, &mut self.dice)
                } else {
                    match (self.run, long) {
                        (true, _) if calm => self.dice.from(5., 12.),
                        (false, _) if calm => self.dice.from(0.25, 0.6),
                        (true, true) => self.dice.from(0.7, 2.4),
                        // the widow is slow between her stands: a short stretch took her less than half her own width, a twitch and not a walk
                        (true, _) if self.k.gloss && !self.k.leap && !crate::house::is(&self.k) => {
                            if self.fast {
                                self.dice.from(0.7, 1.4)
                            } else {
                                self.dice.from(3.0, 6.0)
                            }
                        }
                        (true, _) if self.k.leap => self.dice.from(0.10, 0.38),
                        (_, false) if self.k.leap => {
                            if hurried {
                                self.dice.from(0.04, 0.16)
                            } else {
                                self.dice.from(0.08, 0.70)
                            }
                        }
                        (true, _) => {
                            if self.fast {
                                self.dice.from(0.30, 0.80)
                            } else {
                                self.dice.from(0.9, 2.6)
                            }
                        }
                        (_, true) => self.dice.from(0.10, 0.6),
                        _ => {
                            if hurried {
                                self.dice.from(0.05, 0.25)
                            } else {
                                self.dice.from(0.35, 1.5)
                            }
                        }
                    }
                };
            }
            if want >= 0. {
                if let Some(g) = goal {
                    let l = (g - self.p).flat().len();
                    want = if self.run {
                        (self.k.quick[self.fast as usize]
                            * if self.stroll && !self.fast { 0.45 } else { 1. })
                        .min(l * 8.)
                            * if crate::huntsman::flat(&self.k) && turn.abs() > 0.45 {
                                0. /* first it faces the way: at a run it could not come round any more and would go askew */
                            } else {
                                turn.cos().max(0.).powi(2)
                            }
                            * if calm {
                                /* brisk over a long way, slower towards the end of it; stealing up to the mouse it is quicker than a creep too */
                                (if self.hurry < 0.5 {
                                    1.7
                                } else {
                                    1.7 + 0.9 * ((l - 1.5) / 4.).clamp(0., 1.)
                                }) * (0.95 + 0.10 * (self.t * 0.9).sin())
                            } else {
                                1.
                            }
                    } else {
                        0.
                    };
                    brake = if calm {
                        if self.run {
                            7.
                        } else {
                            9.
                        }
                    } else if self.run {
                        if crate::huntsman::flat(&self.k) {
                            if self.fast {
                                24. /* off at once */
                            } else {
                                12.
                            }
                        } else {
                            11.
                        }
                    } else {
                        15.
                    };
                }
            }
            if !self.run && !self.k.leap {
                turn = 0.;
            }
            if self.bolting > 0.25 && self.breath > 0. && crate::huntsman::flat(&self.k) {
                want = 0.;
                turn = 0.;
                brake = 40.;
            }
        } else if !self.k.leap {
            self.run = false;
            self.rest = 0.;
        }
        if self.k.leap {
            self.rest -= dt;
            if self.hop == 0. && self.jerks {
            } else if self.hop == 0. {
                if let (Some(g), Mood::Walk) = (goal, self.mood) {
                    let d = (g - self.p).flat();
                    let l = d.len();
                    if l > 0.9 && turn.abs() < 0.10 {
                        want = 0.;
                        if self.rest <= 0. {
                            let far = (l - 0.05).min(self.dice.from(3.2, 6.5));
                            self.from = self.p;
                            self.to = self.p + d.unit() * far;
                            self.hop = 0.001;
                        }
                    } else if l > 0.9 {
                        want = 0.;
                    }
                }
            } else if self.hop < 1. {
                want = 0.;
                turn = 0.;
                self.low += (0.24 - self.low) * ez(dt, 22.);
                self.hop += dt / if self.jerks { 0.13 } else { 0.20 };
                if self.hop >= 1. {
                    self.hop = 1.;
                    self.from = self.p;
                }
            } else {
                want = 0.;
                turn = 0.;
                self.v = 0.;
                self.w = 0.;
                let far = (self.to - self.from).len();
                self.hop += dt
                    / if self.jerks {
                        0.07 + far / 34.
                    } else {
                        0.14 + far / 17.
                    };
                let u = (self.hop - 1.).min(1.);
                self.p = self.from + (self.to - self.from) * u;
                self.sky = 4. * (0.20 + if self.jerks { 0.13 } else { 0.20 } * far) * u * (1. - u);
                self.low += (-0.04 - self.low) * ez(dt, 20.);
                let ahead = V(self.h.cos(), self.h.sin(), 0.);
                for i in 0..8 {
                    let reach = if i < 4 { 0.30 } else { -0.34 } * (1. - u * u);
                    let at = self.home(i, 0.) + ahead * reach;
                    let f = &mut self.feet[i];
                    f.at = at;
                    f.old = at;
                    f.new = at;
                    f.u = 1.;
                }
                if u >= 1. {
                    self.run = false;
                    self.hop = 0.;
                    self.sky = 0.;
                    self.low = 0.17;
                    self.rest = if self.hurry > 1.2 {
                        self.dice.from(0.02, 0.10)
                    } else {
                        self.dice.from(0.12, 0.75)
                    };
                }
            }
        }
        if let Some((_, _, look, deep)) = led {
            let d = (look - self.p).flat();
            turn = if d.len() > 0.05 {
                around(d.1.atan2(d.0) - self.h)
            } else {
                0.
            };
            if turn.abs() < 0.03 {
                turn = 0.;
            }
            want = 0.;
            self.low += (deep - self.low) * ez(dt, 12.);
        }
        let patient = std::mem::take(&mut self.patient);
        self.poise -= dt;
        /* wound up by something going round and round it, a harvestman spins without a stop, as it always did: that is its trick */
        {
            let a = if led.is_some() {
                self.h + turn
            } else {
                self.bearing
            };
            let rate = around(a - self.bearing).clamp(
                -0.5, 0.5, /* a jump to something else is not going round */
            ) * self.tempo
                / dt.max(1e-4);
            self.bearing = a;
            self.whirl += (rate - self.whirl) * ez(dt / self.tempo, 2.);
        }
        match led {
            Some((_, speed, _, _))
                if self.jerks && speed < 2.0 && self.hop == 0. && self.dash.is_none() =>
            {
                if self.stepping.is_some() {
                    self.twist -= self.twist * ez(dt, 20.);
                } else {
                    self.broad = false;
                    let most = if patient { 0.45 } else { 0.36 };
                    if crate::huntsman::flat(&self.k) {
                        self.twist = 0.; /* no leaning: it comes round in a jerk, then stands a second or more */
                        if self.waving {
                            turn = around(self.aim - self.h); /* the way is fixed when it sets off: what moves on meanwhile waits for the next turn */
                        } else if turn.abs() > 0.28 && self.t - self.spun > 1.3 {
                            /* one jerk takes it this far at most, or each leg would have to patter */
                            self.more = turn.abs() > 1.8;
                            self.aim = self.h + turn.clamp(-1.8, 1.8);
                        } else {
                            turn = 0.;
                        }
                    } else if turn.abs() <= most
                        || patient && self.poise > 0.
                        || !self.whirls() && self.t - self.spun < 0.65 * self.tempo
                    /* just turned: it leans and waits */
                    {
                        let to = turn.clamp(-most, most);
                        if (to - self.twist).abs() > 0.05 {
                            self.twist += (to - self.twist) * ez(dt, 30.);
                        }
                        turn = 0.;
                    } else if patient {
                        self.broad = true;
                        self.poise = 9.;
                    }
                }
            }
            _ => {
                self.h += self.twist;
                self.lag += self.twist;
                self.twist = 0.;
                if led.is_none() {
                    self.lope = V(0., 0., 0.);
                    self.plan = None;
                }
            }
        }
        let was_at = self.p;
        let was_low = self.low; /* by where it really got, a frame late: at the edge it may be held */
        self.gone += (was_at - self.prev).flat().len();
        self.prev = was_at;
        /* nothing drives it any more: a real one stands at once, its legs as they are, and only the body swings on them; the cartoon one brakes softer */
        if want == 0. && led.is_none() && self.dash.is_none() {
            brake = if self.jerks { 40. } else { 12. };
        }
        /* a standing harvestman does not shuffle round after every little thing: it lets it go by, and when it does turn, it is one turn worth seeing */
        if self.k.probe
            && want == 0.
            && led.is_none()
            && !matches!(self.mood, Mood::Walk | Mood::Threat)
            && !self.dances
            && self.hop == 0.
            && self.dash.is_none()
            && self.stepping.is_none()
            && self.w.abs() < 0.2
        {
            if turn.abs() < 0.6 || self.t - self.spun < 3. {
                turn = 0.;
            } else {
                self.spun = self.t;
            }
        }
        let quick = self.driven || self.jerks && !self.k.leap;
        if self.jerks
            && !self.k.leap
            && !self.driven
            && self.mood == Mood::Rest
            && turn.abs() < 0.18
            && !self.dances
        {
            turn = 0.; /* no creeping round: it turns in steps or not at all */
        }
        let snap = swift > 0. && self.hop == 0. && self.dash.is_none();
        let before = self.v;
        self.v += (want - self.v) * ez(dt, brake);
        if self.jerks && self.hop == 0. {
            let [x, u] = &mut self.rock;
            *u += if led.is_some() {
                0. /* the hunt stops it softly, or it would bob after every burst */
            } else {
                (before - self.v) * 0.20
            } - (400. * *x + 22. * *u) * dt;
            *x = (*x + *u * dt).clamp(-0.17, 0.17);
            if x.abs() < 0.002 && u.abs() < 0.03 {
                *x = 0.;
                *u = 0.;
            }
        } else {
            self.rock = [0.; 2];
        }
        let were = self.w;
        let stride = self.stepping.is_some()
            || !crate::house::is(&self.k) /* it comes round on the run */ && (snap || quick || self.k.leap) && self.hop == 0. && self.dash.is_none() && turn.abs() > if self.v.abs() >= 1.5 { 0.5 } else { 0.14 };
        if !stride {
            self.w += ({
                let most = if snap {
                    swift.min(23. / self.k.legs.iter().map(|l| l.reach).fold(0., f32::max) /* long legs swing wider: no leaps of a foot in a frame */)
                } else if quick {
                    9.
                } else {
                    self.k.turn * (1. + 0.35 * (self.hurry - 1.).max(0.))
                };
                (turn
                    * if snap && self.jerks {
                        24.
                    } else if self.k.leap || quick {
                        9.
                    } else {
                        2.2
                    })
                .clamp(-most, most)
            } - self.w)
                * ez(
                    dt,
                    if snap {
                        if self.jerks {
                            34.
                        } else {
                            13. /* overshoots a little, as drawn ones do */
                        }
                    } else if self.k.leap || quick {
                        22.
                    } else {
                        4.
                    },
                );
            self.h += self.w * dt;
        }
        self.p = self.p + V(self.v * dt, 0., 0.).turn(self.h);
        self.lag += around(self.h - self.lag) * ez(dt, if self.jerks { 14. } else { 3.2 });
        // led by the hunt: it goes straight to its place, forwards, backwards or aside, and stops there exactly
        if let (Some((to, speed, _, _)), true) = (led, self.hop == 0. && self.dash.is_none()) {
            let d = (to - was_at).flat();
            let l = d.len();
            let far = (speed * dt).min(l * ez(dt, 14.).max(0.5 * dt));
            /* slowly it goes evenly: each start still carries it a fixed little way, as the hunt is timed for, but without the old dash and stand, which looked like twitching. The jumper keeps the hops */
            let mut step = if l > 0.001 {
                d * (far / l)
            } else {
                V(0., 0., 0.)
            };
            self.hush -= dt;
            if self.jerks && speed < 2.0 && (speed > 0. || self.lope.len() > 0.) {
                if self.lope.len() <= 0. && self.hush <= 0. && l > 0.02 {
                    let whole = 0.45 * self.k.legs.iter().map(|q| q.reach).fold(9., f32::min);
                    let long = if l < 0.3 * whole { l } else { whole };
                    self.lope = d * (long / l);
                    self.pace = long
                        / (long / 3.5
                            + (long / speed - long / 3.5)
                                .clamp(0.15, 0.5)
                                .max(0.38 * self.tempo - long / 3.5));
                    self.then = (long / speed - long / 3.5).clamp(0.15, 0.5).max(
                        0.38 * self.tempo - long / 3.5, /* or the same leg is up again too soon */
                    );
                    if self.k.leap && long > 0.25 {
                        self.plan = Some(was_at + self.lope);
                        self.lifted = 0;
                    }
                }
                let rest = self.lope.len();
                let fast = if self.k.leap {
                    3.5
                } else if speed > 0. {
                    self.pace
                } else {
                    0.5 * self.pace /* told to freeze: it glides to the end of its way */
                };
                step = if rest > 0. {
                    self.lope * ((fast * dt).min(rest) / rest)
                } else {
                    V(0., 0., 0.)
                };
                if rest > 0. {
                    if !self.k.leap && speed > 0. && rest < fast * dt && l > rest {
                        step = d * ((fast * dt).min(l) / l); /* or it halts for a frame between two ways */
                    }
                    if rest <= fast * dt {
                        self.lope = V(0., 0., 0.);
                        self.hush = if self.k.leap { self.then } else { 0. };
                    } else {
                        self.lope = self.lope - step;
                    }
                }
            } else {
                self.lope = V(0., 0., 0.);
                self.plan = None;
            }
            self.p = was_at + step;
            self.v = step.dot(V(self.h.cos(), self.h.sin(), 0.)) / dt.max(1e-3);
            self.low = was_low;
        }
        if let Some((from, to, t, long)) = self.dash {
            let t = t + dt;
            let u = (t / long).clamp(0., 1.);
            let next = from
                + (to - from)
                    * if crate::huntsman::flat(&self.k) {
                        u * (1.5 - 0.5 * u) /* it comes in running: no standing start */
                    } else {
                        smooth(u)
                    };
            self.v = (next - was_at).dot(V(self.h.cos(), self.h.sin(), 0.)) / dt.max(1e-3);
            self.p = next;
            self.dash = if u < 1. {
                Some((from, to, t, long))
            } else {
                self.v = 0.;
                None
            };
        }
        let was_waving = self.waving;
        self.waving = stride
            && crate::huntsman::flat(&self.k)
            && self.stepping.is_none()
            && self.hop == 0.
            && self.dash.is_none()
            && self.v.abs() < 1.5;
        if was_waving && !self.waving {
            self.spun = if self.more {
                self.t - 0.7 /* the rest of a long turn follows after 0.6 s */
            } else {
                self.t
            }; /* and now it stands */
        }
        if stride || self.jigging != 0 || self.hop != 0. {
            self.ran = false;
        }
        if self.waving {
            self.wave(dt, turn);
        } else if stride {
            self.pivot(dt, turn, true);
            for i in 0..8 {
                if self.feet[i].u < 1. && self.stepping.is_some() {
                    self.cause[i] = 6;
                }
            }
            if self.broad && self.stepping.is_none() {
                self.broad = false;
                self.poise = self.dice.from(0.65, 0.95);
            }
        }
        {
            let [x, u] = &mut self.whip;
            if !self.jerks {
                *u += (were - self.w) * 0.22 - (320. * *x + 15. * *u) * dt;
                *x = (*x + *u * dt).clamp(-0.2, 0.2);
            }
            if self.jerks || x.abs() < 0.003 && u.abs() < 0.04 {
                *x = 0.;
                *u = 0.;
            }
        }
        let up = self.stepping.is_some() as i32 as f32;
        self.aloft += (up - self.aloft) * ez(dt, 14.);
        if self.aloft < 0.01 {
            self.aloft = 0.;
        }
        let rush = self.v.abs() + self.w.abs() * 1.5;
        let pace = (0.42 * self.k.pace).max(if rush > 0.1 {
            self.k.pace.min(0.30 * self.k.stride / rush)
        } else {
            self.k.pace
        });
        if self.jigging != 0 {
            self.jig_t += dt;
            self.jig_k += (self.jig_on as i32 as f32 - self.jig_k)
                * ez(
                    dt,
                    if self.jigging == 4 && self.jig_on {
                        2.2
                    } else {
                        8.
                    },
                );
            if !self.jig_on && (self.jigging == 3 || self.jig_k < 0.02) {
                self.jigging = 0;
                self.jig_k = 0.;
            }
        }
        if self.jigging == 3 {
            self.tread(dt);
        }
        if self.jigging == 4 {
            for i in 0..8 {
                let to = self.p + (self.home(i, 0.) - self.p) * (1. - 0.30 * self.jig_k);
                let f = &mut self.feet[i];
                let z = f.at.2;
                f.at = f.at + (V(to.0, to.1, z) - f.at) * ez(dt, 6.);
                f.u = 1.;
                f.z0 = 0.;
            }
        }
        let held_still = self.jigging == 3 || self.jigging == 4;
        // the real gait, one for every speed and for turning: four legs stand like nails while the other four fly, then they change. The clock is the ground that passes under the feet
        self.bolts = !self.k.leap && self.v.abs() > if self.bolts { 3.3 } else { 3.95 }; /* the cartoon walks in its own way, but in a dash the slow wave cannot keep up and the hind legs would drag */
        let race = self.stepping.is_none()
            && !self.waving
            && (self.jerks
                || self.bolts
                || snap && self.w.abs() > 4.
                // the cartoon huntsman too: its long legs cannot wait for the slow wave
                || crate::huntsman::flat(&self.k))
            && self.hop == 0.
            && self.dance < 0.02
            && self.m < 0.02
            && self.over < 0.01
            && !held_still;
        if race {
            let reach = self.k.legs.iter().map(|l| l.reach).fold(9., f32::min);
            let ground = self.v.abs()
                + 0.95 /* the long hind legs sweep more than the shortest */ * self.w.abs() * reach;
            let half = reach
                * (if self.jerks && !self.driven /* the hunt is timed for its own steps */ && !self.k.probe && !self.k.leap && !crate::house::is(&self.k)
                {
                    if self.v.abs() < 1.5 {
                        0.25 /* stealing: its steps are rare anyway, and a longer one would leave a leg stretched out behind */
                    } else {
                        0.31 /* a real one that walks takes a long step seldom, not a short one often */
                    }
                } else {
                    0.23
                } + 0.13 * (self.v.abs() / self.k.quick[1]).min(1.))
                * if crate::huntsman::flat(&self.k) {
                    if self.jerks {
                        0.80
                    } else {
                        0.70 /* legs this far out have little to spare */
                    }
                } else {
                    1.
                };
            let widow = self.jerks
                && self.k.gloss
                && !self.k.leap
                && !self.k.probe
                && !crate::house::is(&self.k)
                && !crate::huntsman::flat(&self.k);
            let half = half
                * if widow {
                    1.3 /* her shortest legs are far shorter than the rest, and the step was measured by them */
                } else {
                    1.
                };
            let going = ground > 0.25 || self.dash.is_some() || self.plan.is_some();
            let behind = if self.jerks
                && self.v > 0.05
                && self.v < 3.5
                && !self.k.gloss
                && !self.k.leap
                && !self.k.probe
                && !crate::house::is(&self.k)
                && !crate::huntsman::flat(&self.k)
            {
                0.6 * half
            } else {
                0.
            };
            /* running spiders move two sets of four by turns (Spagna et al. 2011, J. Arachnol. 39:84); they leave the floor altogether only above some fifty body lengths a second, far beyond these. So a set lifts only when every foot is down.
            The period is the time of one set; whole frames, or a part of one is lost in each swing */
            let soon = self.dash.map_or(want.abs() * 0.8, |(from, to, _, long)| {
                (to - from).len() / long * 1.5
            }); /* setting off it steps already as for the speed it is after, or the first four take too long */
            let period = half / (0.58 * ground.max(soon).max(0.01));
            let swing = (period.min(if crate::huntsman::flat(&self.k) {
                0.10 /* a stroke, then it stands */
            } else {
                0.15
            }) / dt.max(1e-4))
            .round()
            .max(if self.dash.is_some() {
                2. /* a dash outruns longer steps than the legs have */
            } else {
                3.
            }) * dt;
            if going {
                self.gait += dt * 0.5 / period.max(swing);
                self.last.0 += dt;
            }
            self.into -= dt;
            let set = |i: usize| {
                let k = i / 2;
                (if self.k.probe && k > 1 { k - 1 } else { k } + i % 2) % 2
            };
            let free = |i: usize, b: &Self| {
                !(b.k.probe && i / 2 == 1)
                    && b.arms[i].max(b.groom[i]) < 0.25
                    && !(b.rear > 0.25 && i < 4)
            };
            /* a front foot set down with the knee bent is where it should be: counted as a miss it was lifted again at once, and it pattered */
            let bent = crate::house::is(&self.k) && self.v.abs() < 3. /* house: stealing */;
            let miss: Vec<f32> = (0..8)
                .map(|i| {
                    if free(i, self) {
                        let mut h = self.home(i, 0.);
                        if bent && i < 2 {
                            let d = (h - self.p).flat();
                            let most = self.k.legs[0].reach * FRONT;
                            if d.len() > most {
                                h = h - d * (1. - most / d.len());
                            }
                        }
                        (self.feet[i].at - h).len()
                    } else {
                        0.
                    }
                })
                .collect();
            let sets: Vec<usize> = (0..8).map(set).collect();
            // a run that is over, or has no more than a hair's way to go, ends as it is: only a leg left badly out of place takes one more step
            let halt = self.ran
                && self.plan.is_none()
                && self.dash.is_none()
                && (!going
                    || want == 0.
                        && led.is_none()
                        && self.v.abs() / brake < 0.12 * reach
                        && self.w.abs() < 0.3);
            let gross = GROSS * reach;
            if !halt {
                self.halted = self.t;
            }
            // right at the halt a leg badly out of place may take a last step; later only one that is hopelessly off does
            let fresh = self.t - self.halted < 0.15;
            let poor: Vec<bool> = (0..8)
                .map(|i| {
                    free(i, self)
                        && (fresh
                            && (miss[i] > gross
                                || (self.feet[i].at - self.p).flat().len()
                                    > STRETCH * self.k.legs[i / 2].reach)
                            || miss[i] > HOPELESS * reach
                            || fresh && self.crossed(i))
                })
                .collect();
            let landed = (0..8).all(|i| !free(i, self) || self.feet[i].u >= 1.);
            let worst = (0..8).max_by(|a, b| miss[*a].total_cmp(&miss[*b])).unwrap();
            let lift = if !landed {
                None
            } else if halt {
                (0..8)
                    .filter(|i| poor[*i])
                    .max_by(|a, b| miss[*a].total_cmp(&miss[*b]))
                    .map(|i| sets[i])
            } else if self.plan.is_some() {
                if self.lifted < 2 {
                    self.lifted += 1;
                    Some(self.last.1 ^ 1)
                } else {
                    if self.lope.len() == 0. {
                        self.plan = None;
                    }
                    None
                }
            } else if !going {
                if self.into <= 0.
                    && miss[worst]
                        > if self.jerks && self.driven {
                            0.30 /* one that is led slowly does not tidy its feet by little steps */
                        } else {
                            0.13
                        } * reach
                {
                    self.into = 0.16;
                    Some(sets[worst])
                } else {
                    None
                }
            }
            /* stopped in the middle of a step: puts its legs in order, one set after the other */
            else if self.last.0 > 9. {
                Some(sets[worst])
            } else if miss[worst] > 0.62 * reach {
                Some(sets[worst])
            } else if self.last.0 >= period - 0.5 * dt {
                Some(self.last.1 ^ 1)
            } else {
                None
            };
            if !going {
                self.last.0 = 10.;
            } else if !halt {
                self.ran = true;
            }
            if let Some(n) = lift {
                let code = if halt {
                    4
                } else if self.plan.is_some() {
                    5
                } else if !going {
                    4
                } else if self.last.0 > 9. {
                    1
                } else if miss[worst] > 0.62 * reach {
                    2
                } else {
                    3
                };
                if going {
                    self.last = (0., n);
                }
                for i in 0..8 {
                    if !free(i, self)
                        || sets[i] != n
                        || self.plan.map_or(false, |to| {
                            (self.feet[i].at - self.home(i, 0.) - (to - self.p)).len()
                                <= 0.3 * reach
                        })
                        || halt && !poor[i]
                        || !going
                            && !halt
                            && miss[i]
                                <= if self.jerks && self.driven {
                                    0.30
                                } else {
                                    0.05
                                } * reach
                    {
                        continue;
                    }
                    if !self.may_lift(i)
                        || code == 4 && !halt && self.t - self.ups[i][0].0 < 0.5 * self.tempo
                    {
                        continue;
                    }
                    self.went_up(i);
                    self.cause[i] = code;
                    let f = &mut self.feet[i];
                    f.old = f.at;
                    /* the four are not quite together: some start a hair later and all land at once */
                    let late = if going {
                        swing * [0.00, 0.04, 0.06, 0.00, 0.02, 0.08, 0.08, 0.04][i]
                    } else {
                        0.
                    };
                    f.pace = if going {
                        swing - late
                    } else if crate::huntsman::flat(&self.k) {
                        0.09
                    } else {
                        0.13
                    };
                    if self.plan.is_some() {
                        f.pace = 0.10;
                    }
                    f.u = if self.plan.is_some() {
                        0.
                    } else {
                        -late / f.pace
                    };
                    f.soft = if going {
                        ((swing - 0.05) / 0.10).clamp(0.3, 1.) /* a short swing goes more evenly, or its middle is one leap */
                    } else {
                        1.
                    };
                }
            }
            for i in 0..8 {
                if !free(i, self) || self.feet[i].u >= 1. {
                    continue;
                }
                if going && !self.jerks {
                    self.feet[i].pace = self.feet[i].pace.min(swing); /* legs still in a slower step of the walk come down now */
                }
                let left = (1. - self.feet[i].u) * self.feet[i].pace;
                if self.feet[i].u < 0.7 {
                    let later = left + 0.5 * period.max(swing);
                    let new = match self.dash {
                        _ if self.plan.is_some() => {
                            self.home(i, 0.) + (self.plan.unwrap() - self.p)
                        }
                        , /* where a dash takes the body is known: no guessing by the speed of the moment */
                        Some((from, to, t, long)) => {
                            self.home(i, 0.)
                                + (from + (to - from) * smooth(((t + later) / long).min(1.))
                                    - self.p)
                        }
                        None => {
                            // it steps far ahead when it goes slowly, or its legs trail behind it
                            let far = if self.jerks && !self.k.leap && self.v.abs() < 1.5 {
                                1.4
                            } else {
                                0.45
                            };
                            let at = self.home(i, if going { later.min(far) } else { 0. });
                            // setting off: by the time a hind foot stands the body is faster than now, and
                            // aimed by the present speed it would be left out of reach and dragged; a front
                            // one aimed further would be out of reach if the run is cut short
                            if self.k.leap && going && i / 2 == 3 {
                                let gain = (want * 0.8 - self.v).max(0.) * later.min(0.45) * 0.65;
                                at + V(gain, 0., 0.).turn(self.h)
                            } else {
                                at
                            }
                        }
                    }
                    // a hind leg comes down further forward, or it is a straight stick before its next step
                    + V(if i >= 6 && going { behind } else { 0. }, 0., 0.).turn(self.h);
                    self.feet[i].new = if going && i < 2 && crate::house::is(&self.k) {
                        /* a front foot put down far ahead leaves the leg a straight stick: it comes down where the knee stays bent */
                        let d = (new - self.p).flat();
                        let most = self.k.legs[0].reach * FRONT;
                        if d.len() > most {
                            new - d * (1. - most / d.len())
                        } else {
                            new
                        }
                    } else {
                        new
                    };
                }
                self.feet[i].fly(dt);
            }
        }
        if !race && self.k.probe {
            self.gait += dt * self.v.abs() / 3.6;
        }
        if !race && !held_still && self.stepping.is_none() {
            for f in &mut self.feet {
                if f.u < 1. {
                    f.fly(dt);
                }
            }
        }
        // a foot goes up only while its neighbours and the one opposite stand: the wave runs by itself
        let still = self.ran
            && want == 0.
            && led.is_none()
            && self.dash.is_none()
            && (rush <= 0.12
                || self.v.abs() / brake < 0.12 * self.k.legs[0].reach && self.w.abs() < 0.3);
        if !race && !still {
            self.halted = self.t;
            if rush > 0.12 {
                self.ran = true;
            }
        }
        let least = self.k.legs.iter().map(|l| l.reach).fold(9., f32::min);
        let mut order: Vec<(f32, usize)> = (if self.rear > 0.25 { 4 } else { 0 }..8)
            .filter(|i| !(self.k.probe && i / 2 == 1) && self.arms[*i].max(self.groom[*i]) < 0.25)
            .map(|i| ((self.feet[i].at - self.home(i, 0.)).len(), i))
            .collect();
        order.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (miss, i) in order {
            if self.hop >= 1. || race || held_still || self.waving || self.stepping.is_some() {
                break;
            }
            let air = |j: usize| self.feet[j].u < 0.82;
            let near = (i >= 2 && air(i - 2)) || (i < 6 && air(i + 2)) || air(i ^ 1);
            if self.feet[i].u >= 1.
                && (if still {
                    self.t - self.halted < 0.15
                        && (miss > GROSS * least
                            || (self.feet[i].at - self.p).flat().len()
                                > STRETCH * self.k.legs[i / 2].reach)
                        || miss > HOPELESS * least
                        || self.t - self.halted < 0.15 && self.crossed(i)
                } else {
                    miss > self.k.stride * if rush > 0.12 { 0.24 } else { 0.30 }
                })
                && !near
                && self.may_lift(i)
                && self.feet.iter().filter(|f| f.u < 1.).count() < self.k.up
            {
                self.cause[i] = 7;
                self.went_up(i);
                let new = self.home(i, pace * 1.6)
                    + V(self.dice.from(-0.05, 0.05), self.dice.from(-0.05, 0.05), 0.);
                let f = &mut self.feet[i];
                f.old = f.at;
                f.new = new;
                f.u = 0.;
                f.pace = pace;
                f.soft = 1.;
            }
        }
        let up: f32 = (0..8)
            .map(|i| {
                if self.feet[i].u < 1. {
                    (PI * self.feet[i].u).sin() * side(i)
                } else {
                    0.
                }
            })
            .sum();
        for i in 0..8 {
            if self.arms[i].max(self.groom[i]) > 0.6 {
                self.feet[i].at = self.home(i, 0.);
                self.feet[i].u = 1.;
            }
        }
        for f in &mut self.feet {
            if f.u >= 1. {
                f.z0 = 0.;
            }
        }
        self.bend +=
            (up * 0.035 + 0.13 * self.dance * (self.beat * PI).sin() - self.bend) * ez(dt, 6.);
        self.pose();
    }
    /// a real one does not patter: no foot goes up a third time in 0.7 s unless the body gets on a step with each, nor twice at once when it hardly moves
    /// does this leg's foot stand past the foot of the next one on its side
    fn crossed(&self, i: usize) -> bool {
        let at = |i: usize| {
            let d = (self.feet[i].at - self.p).flat();
            (around(d.1.atan2(d.0) - self.h) * side(i)).abs()
        };
        !self.k.probe /* the harvestman's legs are not in this order to begin with */ && (i < 6 && at(i) > at(i + 2) || i > 1 && at(i - 2) > at(i))
    }
    fn may_lift(&self, i: usize) -> bool {
        let [a, b] = self.ups[i];
        let reach = self.k.legs.iter().map(|l| l.reach).fold(9., f32::min);
        !self.jerks
            || !self.slow()
            || (self.t - b.0 >= 0.8 * self.tempo || self.gone - b.1 >= 1.8 * reach)
                && self.t - a.0 >= 0.25 * self.tempo
    }
    fn whirls(&self) -> bool {
        self.k.probe && self.whirl.abs() > 1.7
    }
    /// a real one that goes slowly or stands: the rules against pattering hold
    fn slow(&self) -> bool {
        self.v.abs() * self.tempo < 1.5
            && self.mood != Mood::Threat
            && self.hurry <= 1.2
            && self.dash.is_none()
            && !self.lunging()
            && !self.whirls()
    }
    fn went_up(&mut self, i: usize) {
        self.ups[i] = [(self.t, self.gone), self.ups[i][0]];
    }
    /// treading round on the spot: two fours by turns; the body turns a little at each step and every foot is put down again in its own sector,
    /// half a step ahead, so no leg comes within some 25 degrees of its neighbour
    fn tread(&mut self, dt: f32) {
        const LONG: f32 = 0.20;
        const BY: f32 = 0.24;
        let set = |i: usize| (i / 2 + i % 2) % 2;
        if self.tread_u >= 1. {
            self.tread_set ^= 1;
            self.tread_u = 0.;
            for i in 0..8 {
                if set(i) == self.tread_set {
                    let l = &self.k.legs[i / 2];
                    let a = l.angle.to_radians() * side(i) + self.h + BY * 1.5;
                    let new = self.p + V(a.cos(), a.sin(), 0.) * l.reach;
                    let f = &mut self.feet[i];
                    f.old = f.at;
                    f.new = V(new.0, new.1, f.at.2);
                    f.z0 = 0.;
                    f.pace = LONG;
                    f.soft = 1.;
                }
            }
        }
        let u = (self.tread_u + dt.min(1. / 30.) / LONG).min(1.);
        let dh = BY * (u - self.tread_u);
        self.tread_u = u;
        self.h += dh;
        self.face = self.h;
        self.w = 0.;
        for i in 0..8 {
            if set(i) != self.tread_set {
                self.feet[i].u = 1.;
                continue;
            }
            let p = self.p;
            let f = &mut self.feet[i];
            let (a, b, e) = ((f.old - p).flat(), (f.new - p).flat(), smooth(u));
            let from = a.1.atan2(a.0);
            let at = from + around(b.1.atan2(b.0) - from) * e;
            let r = a.len() + (b.len() - a.len()) * e;
            f.at = V(p.0 + at.cos() * r, p.1 + at.sin() * r, f.at.2);
            f.u = u;
        }
    }
    /// turning where it stands, as real ones do: two sets of legs by turns. The standing set holds its points on the floor while the body swings round over it,
    /// the other goes by an arc a little ahead of the turn. The body turns only as far as the step goes, so no foot has to leap after it.
    /// `turn`: how far is still to go; `want`: whether a turn may begin; `wide`: the most the body turns in one step
    fn pivot(&mut self, dt: f32, turn: f32, want: bool) {
        let may = self.hop == 0.
            && self.dash.is_none()
            && self.dance < 0.02
            && self.m < 0.02
            && self.over < 0.01
            && self.v.abs() < 6.;
        let free: [bool; 8] = std::array::from_fn(|i| {
            !(self.k.probe && i / 2 == 1)
                && self.arms[i].max(self.groom[i]) < 0.25
                && !(self.rear > 0.25 && i < 4)
        });
        let set = |probe: bool, i: usize| {
            let k = i / 2;
            (if probe && k > 1 { k - 1 } else { k } + i % 2) % 2
        };
        let probe = self.k.probe;
        if !may {
            if self.stepping.take().is_some() {
                for i in 0..8 {
                    if self.feet[i].u < 1. {
                        let z = self.height(i);
                        let f = &mut self.feet[i];
                        f.old = f.at;
                        f.z0 = z;
                        f.u = 0.;
                        f.pace = if self.k.leap && self.v.abs() >= 6. {
                            0.05 /* it is off at a run: the standing four must get their turn */
                        } else {
                            0.09
                        };
                        f.soft = 1.;
                    }
                }
            }
            return;
        }
        let big = self.broad || self.jerks && self.slow();
        let (wide, most) = if big {
            (
                if self.k.leap && !self.broad {
                    0.52
                } else if self.broad {
                    0.85
                } else {
                    0.60
                },
                11.,
            )
        } else if self.jerks {
            (0.46, 11.)
        } else {
            (0.52, 9.)
        };
        let calmer = if self.jerks { 1. } else { 0.90 };
        // a long leg takes a bigger part of the screen in a step: that is what limits how fast the whole can turn
        let fast = calmer
            * if probe {
                0.80
            } else if self.k.leap {
                0.55
            } else {
                0.64
            };
        let mut s = match self.stepping {
            Some(s) => s,
            None => {
                if !want || self.jerks && self.slow() && self.t - self.spun < 0.65 * self.tempo
                /* a real one turns in one go, then stands */
                {
                    return;
                }
                self.spun = self.t;
                let up = |set_: usize| {
                    (0..8)
                        .filter(|i| set(probe, *i) == set_ && self.feet[*i].u < 1.)
                        .count()
                };
                let first = if up(0) != up(1) {
                    (up(1) > up(0)) as usize
                } else {
                    (turn < 0.) as usize
                };
                Pivot {
                    u: 1.,
                    long: 0.1,
                    by: 0.,
                    set: first ^ 1,
                    c0: self.p,
                    c1: self.p,
                    begun: false,
                }
            }
        };
        if s.u >= 1. {
            let turn = if self.jerks && self.slow() && self.t - self.spun > 0.34 * self.tempo {
                0. /* time is up: put the feet down */
            } else {
                turn
            };
            let split = |a: f32, wide: f32| a / (a.abs() / wide).ceil().max(1.);
            let first = if self.broad { 1. } else { 0.55 };
            let by = split(turn, wide).clamp(
                -wide * if s.begun { 1. } else { first },
                wide * if s.begun { 1. } else { first },
            );
            let by = if by.abs() < 0.02 { 0. } else { by };
            let lead = split(turn - by, wide) * 0.42;
            let ahead = |i: usize, b: &Self, long: f32, lead: f32| {
                let l = &b.k.legs[i / 2];
                let a = l.angle.to_radians() * side(i) + b.h + by + lead;
                let go = V(b.v * long, 0., 0.).turn(b.h + by / 2.);
                b.p + go
                    + V(a.cos(), a.sin(), 0.)
                        * (l.reach * if lead.abs() > 0.05 { 0.90 } else { 1. })
            };
            let off = |set_: usize, b: &Self| {
                (0..8)
                    .filter(|i| free[*i] && set(probe, *i) == set_)
                    .map(|i| (b.feet[i].at - ahead(i, b, 0., 0.)).len())
                    .fold(0., f32::max)
            };
            let next = s.set ^ 1;
            let near = if self.broad
                || !self.k.probe
                    && self.jerks
                    && self.slow()
                    && self.t - self.spun > 0.28 * self.tempo
            {
                (if self.k.leap { 0.30 } else { 0.45 })
                    * self.k.legs.iter().map(|l| l.reach).fold(9., f32::min)
            } else {
                0.16
            };
            if by == 0.
                && (off(0, self) < near && off(1, self) < near
                    || self.jerks && s.begun && self.v.abs() > 0.3/* turned and off it goes: that is the walking gait's work, this one would patter after it for ever */)
            {
                self.stepping = None;
                return;
            }
            s.set = if by == 0. && off(next, self) < near {
                s.set
            } else {
                next
            };
            let mut far = 0f32;
            for i in 0..8 {
                if free[i] && set(probe, i) == s.set {
                    let (a, b) = (
                        self.feet[i].at - self.p,
                        ahead(i, self, 0.05, lead) - self.p,
                    );
                    let arc = around(b.1.atan2(b.0) - a.1.atan2(a.0)).abs()
                        * (a.flat().len() + b.flat().len())
                        / 2.;
                    far = far.max(arc.hypot(b.flat().len() - a.flat().len()) + self.v.abs() * 0.05);
                }
            }
            s.long = (far / fast)
                .max(by.abs() / most * 60.)
                .max(if by == 0. { 4. } else { 3. })
                .ceil()
                / 60.;
            for i in 0..8 {
                if free[i] && set(probe, i) == s.set {
                    self.went_up(i);
                    let new = ahead(i, self, s.long, lead);
                    let z = self.height(i);
                    let f = &mut self.feet[i];
                    f.old = f.at;
                    f.new = new;
                    f.z0 = z;
                    f.u = 0.;
                    f.pace = s.long;
                    f.soft = 1.;
                }
            }
            s.u = 0.;
            s.by = by;
            s.c0 = self.p;
            s.c1 = self.p + V(self.v * s.long, 0., 0.).turn(self.h + by / 2.);
            s.begun = true;
        }
        // never more of a step than one frame of sixty gives: the small ones live on a quicker clock and would leap
        let dt = dt.min(1. / 60.);
        let soft = if self.jerks { 0.2 } else { 0.45 };
        let ease = |u: f32| u + (smooth(u) - u) * soft;
        let u = (s.u + dt / s.long).min(1.);
        let u = if u > 0.999 { 1. } else { u };
        let dh = s.by * (ease(u) - ease(s.u));
        s.u = u;
        self.h += dh;
        self.w = dh / dt;
        for i in 0..8 {
            let moving = set(probe, i) == s.set && free[i];
            let f = &mut self.feet[i];
            if f.u >= 1. {
                continue;
            }
            if !moving {
                f.fly(dt);
                continue;
            }
            f.u = u;
            let (a, b, e) = ((f.old - s.c0).flat(), (f.new - s.c1).flat(), ease(u));
            let (from, r) = (a.1.atan2(a.0), a.len() + (b.len() - a.len()) * e);
            let at = from + around(b.1.atan2(b.0) - from) * e;
            f.at = s.c0 + (s.c1 - s.c0) * e + V(at.cos(), at.sin(), 0.) * r;
            f.at.2 = f.new.2;
        }
        self.stepping = Some(s);
    }
    /// the flat one turns with a wave down each side: one leg of a side in the air at a time, and no foot is put closer than 12 degrees to a neighbour's
    fn wave(&mut self, dt: f32, turn: f32) {
        const GAP: f32 = 0.35;
        const TRAIL: f32 = 0.5; /* how far a standing foot may be left behind by the body */
        let way = turn.signum();
        let p = self.p;
        let angle = |v: V| {
            let d = (v - p).flat();
            d.1.atan2(d.0)
        };
        let nominal: [f32; 8] =
            std::array::from_fn(|i| self.k.legs[i / 2].angle.to_radians() * side(i));
        let mut ring: [usize; 8] = std::array::from_fn(|i| i);
        ring.sort_by(|a, b| nominal[*a].total_cmp(&nominal[*b]));
        let trail = |b: &Self, i: usize| around(b.h + nominal[i] - angle(b.feet[i].at)) * way;
        // the body goes only as far as the foot left furthest behind lets it
        let room = (0..8)
            .filter(|i| self.feet[*i].u >= 1.)
            .map(|i| TRAIL - trail(self, i))
            .fold(9., f32::min)
            .max(0.);
        let dh = (6.5 * dt).min(turn.abs()).min(room) * way;
        self.h += dh;
        self.w = 0. /* nothing carries it on once the wave stops */;
        for s in [1f32, -1.] {
            if (0..8).any(|i| side(i) == s && self.feet[i].u < 1.) {
                continue;
            }
            let lead = (turn.abs() - dh.abs()).clamp(0., 0.33) * way;
            let mut best: Option<(f32, usize, f32)> = None;
            for n in 0..8 {
                let i = ring[n];
                if side(i) != s || self.arms[i].max(self.groom[i]) >= 0.25 {
                    continue;
                }
                // where it may be put: between its two neighbours, counting where one in the air is going
                let of = |j: usize| {
                    angle(if self.feet[j].u < 1. {
                        self.feet[j].new
                    } else {
                        self.feet[j].at
                    })
                };
                let now = angle(self.feet[i].at);
                let lo = around(of(ring[(n + 7) % 8]) + GAP - now);
                let hi = around(of(ring[(n + 1) % 8]) - GAP - now);
                let want = around(self.h + nominal[i] + lead - now);
                let to = if lo <= hi {
                    want.clamp(lo, hi)
                } else {
                    (lo + hi) / 2.
                };
                if to.abs() < 0.09 {
                    continue;
                }
                // the most left behind goes first, and of those the one with free floor ahead
                let score = trail(self, i) + 0.5 * to * way;
                if best.map_or(true, |b| score > b.0) {
                    best = Some((score, i, now + to));
                }
            }
            if let Some((_, i, a)) = best {
                let r = self.k.legs[i / 2].reach;
                let c = self.k.legs[i / 2].angle.to_radians() * s;
                let h = self.home(i, 0.);
                let _ = c;
                let r = if (h - p).flat().len() > 0.1 {
                    (h - p).flat().len()
                } else {
                    r
                };
                self.went_up(i);
                self.cause[i] = 6 /* turning on the spot */;
                let z = self.height(i);
                let f = &mut self.feet[i];
                f.old = f.at;
                f.new = p + V(a.cos(), a.sin(), 0.) * r;
                f.new.2 = f.at.2;
                f.z0 = z;
                f.u = 0.;
                f.pace = 0.05;
                f.soft = 0.3;
            }
        }
    }
    fn snatch_long(&self) -> f32 {
        if self.jerks {
            0.30
        } else {
            0.55
        }
    }
    /// a tarantula's grab, filmed at 500 frames a second: the two front pairs go up, come down BEHIND the prey and rake it to the mouth.
    /// `rest`: where the foot would be otherwise. The first pair stays inside the second, so they never cross
    fn snatched(&self, i: usize, rest: V) -> V {
        let (k, sd) = (i / 2, side(i));
        let wide = if self.jerks { 1. } else { 1.3 };
        let fwd = V(self.h.cos(), self.h.sin(), 0.);
        let out = V(-self.h.sin(), self.h.cos(), 0.) * sd;
        let q = V(self.quarry.0, self.quarry.1, 0.);
        let behind = q + fwd * [0.75, 0.25][k] + out * ([0.50, 1.35][k] * wide) + V(0., 0., 0.05);
        let mouth = q + fwd * [0.10, -0.25][k] + out * [0.28, 1.0][k] + V(0., 0., [0.14, 0.08][k]);
        let t = self.snatch / self.snatch_long();
        if t < 0.6 {
            let u = t / 0.6;
            rest + (behind - rest) * smooth(u) + V(0., 0., [1.05, 0.95][k] * wide * (PI * u).sin())
        } else if t < 1. {
            behind + (mouth - behind) * smooth((t - 0.6) / 0.4)
        } else {
            let u = smooth(((self.snatch - self.snatch_long()) / SNATCH_BACK).clamp(0., 1.));
            mouth + (rest - mouth) * u
        }
    }
    /// how high the foot is in its step
    fn height(&self, i: usize) -> f32 {
        let f = &self.feet[i];
        if f.u < 1. {
            let u = f.u.max(0.);
            self.k.lift
                * if self.k.leap || self.k.probe {
                    1.
                } else {
                    0.4 + 0.6 * f.soft /* a quick step of a heavy one is a low one */
                }
                * (PI * u).sin()
                + f.z0 * (1. - u)
        } else {
            0.
        }
    }
    /// a jumper sees with four side eyes that something moves, turns there in one go, without correcting on the way, and stands like a stone while the retinas of the big eyes feel the thing over
    fn watch(&mut self, dt: f32) {
        self.keen -= dt;
        self.fix -= dt;
        self.glance -= dt;
        let to = self.seen.filter(|_| self.keen > 0.).map(|s| {
            let d = (s - self.p).flat();
            (d.1.atan2(d.0), d.len())
        });
        if let Some((a, l)) = to {
            let off = around(a - self.h);
            if l > 0.8 && self.fix <= 0. && off.abs() > 0.17 && self.act < 0 {
                self.face = a + self.dice.from(-0.06, 0.06);
                self.fix = self.dice.from(0.22, 0.75);
                self.tilt = if self.dice.one() < 0.3 {
                    self.dice.from(-0.16, 0.16)
                } else {
                    0.
                };
            }
            self.glance = self.dice.from(1.2, 4.);
        } else if self.glance < 0. {
            self.glance = self.dice.from(0.7, 4.5);
            self.face = -FRAC_PI_2 + self.dice.from(-1.1, 1.1) * self.dice.one();
            self.tilt = if self.dice.one() < 0.2 {
                self.dice.from(-0.14, 0.14)
            } else {
                0.
            };
        }
    }
    /// every animal in its own way: a harvestman threads the long second pair first and longest, a jumper wipes its eyes with the palps, a widow also rubs the hind pair together
    fn washing(&mut self, dt: f32) {
        let told = std::mem::take(&mut self.told);
        let calm = (!self.driven || told)
            && self.mood == Mood::Rest
            && !self.asleep
            && !self.dances
            && !self.shakes
            && self.meme == 0
            && self.v.abs() < 0.05
            && self.hop == 0.
            && self.over == 0.
            && self.rear < 0.05;
        if !calm {
            self.wash.clear();
            self.act = -1;
            self.clean = if self.soiled { 1.2 } else { self.clean.max(6.) };
        } else if self.act < 0 && self.quirk.still() {
            self.clean -= dt;
            if self.clean < 0. {
                let one = |d: &mut Dice, k: i32| {
                    if d.one() < 0.5 {
                        [k * 2, k * 2 + 1]
                    } else {
                        [k * 2 + 1, k * 2]
                    }
                };
                let d = &mut self.dice;
                let mut w = vec![];
                if self.k.leap {
                    w.push(9);
                    w.extend(one(d, 0));
                    w.push(9);
                    if d.one() < 0.5 {
                        w.extend(one(d, 1));
                    }
                } else if self.k.probe {
                    w.extend(one(d, 1));
                    if d.one() < 0.7 {
                        w.push(one(d, 0)[0]);
                    }
                    w.push(one(d, 2)[0]);
                    w.push(9);
                    if d.one() < 0.4 {
                        w.push(one(d, 1)[0]);
                    }
                } else {
                    w.extend(one(d, 0));
                    w.extend(one(d, 1));
                    w.push(9);
                    if self.k.gloss || d.one() < 0.4 {
                        w.push(8);
                    }
                    if d.one() < 0.5 {
                        w.push(one(d, 2)[0]);
                    }
                }
                w.reverse();
                self.wash = w;
                self.soiled = false;
                self.clean = self.dice.from(50., 130.);
            }
        }
        if self.act >= 0 {
            self.acted += dt;
            if self.acted > self.long {
                self.act = -1;
            } /* acted stays: the leg goes down from where it is, not from the beginning */
        }
        if self.act < 0 && self.groom.iter().all(|g| *g < 0.25) {
            if let Some(a) = self.wash.pop() {
                self.act = a;
                self.acted = 0.;
                self.long = if a == 9 {
                    self.dice.from(1.2, 2.2)
                } else if a == 8 {
                    self.dice.from(2., 3.2)
                } else if self.k.probe && a / 2 == 1 {
                    self.dice.from(4.5, 6.)
                } else {
                    self.dice.from(2.2, 3.4)
                };
            }
        }
        for i in 0..8 {
            let to = (self.act == i as i32 || self.act == 8 && i > 5) as i32 as f32;
            let g = &mut self.groom[i];
            *g += (to - *g)
                * ez(
                    dt,
                    if self.k.probe {
                        4.5
                    } else if to > 0. {
                        7.
                    } else {
                        9.
                    },
                );
            if *g < 0.004 {
                *g = 0.;
            }
        }
        let to = if self.act == 9 {
            1.
        } else if (0..8).contains(&self.act) {
            0.5
        } else {
            0.
        };
        self.wipe += (to - self.wipe) * ez(dt, 8.);
        if self.wipe < 0.004 {
            self.wipe = 0.;
        }
    }
    /// every species has one habit of its own, seen when it sits in peace
    fn habit_step(&mut self, dt: f32) {
        if crate::huntsman::flat(&self.k) {
            return;
        } /* it only sits, flat and still */
        let calm = !self.driven
            && self.mood == Mood::Rest
            && !self.asleep
            && !self.dances
            && !self.shakes
            && self.meme == 0
            && self.v.abs() < 0.05
            && self.hop == 0.
            && self.over == 0.
            && self.rear < 0.05
            && self.act < 0
            && self.wipe < 0.05
            && self.afraid.is_none()
            && self.grab == 0.
            && self.coil == 0.
            && self.hurry > 0.3;
        let long = if self.k.probe {
            4.0
        } else if self.k.leap {
            4.8
        } else if self.k.gloss {
            6.0
        } else {
            6.4
        };
        let (was, on_it) = (self.quirk.time(), self.quirk.k);
        self.quirk.step(
            dt,
            calm,
            self.w.abs() < 0.05 && self.groom.iter().all(|g| *g == 0.) && self.idle == [0.; 2],
            long,
            &mut self.dice,
        );
        /* broken off in the middle: the pose lets go gently at both ends, or the leg that was held out jerks back in one frame. Nothing else waits for it */
        if !self.quirk.busy() && on_it > 0. {
            let w = 15.;
            self.fading += (-w * w * on_it - 2. * w * self.fading) * dt;
            let k = on_it + self.fading * dt;
            self.quirk.k = if k < 0.004 { 0. } else { k.min(1.) };
        }
        if self.quirk.busy() || self.quirk.k == 0. {
            self.fading = 0.;
        }
        if !self.quirk.busy() {
            return;
        }
        self.clock = 0.;
        let now = self.quirk.time();
        if self.k.leap {
            self.keen = 0.;
            self.glance = self.glance.max(1.);
            self.face = self.h;
        }
        // the widow turns on her threads between two goes, to feel another one
        if self.k.gloss && was < 2.9 && now >= 2.9 {
            self.face = self.h + 0.75 * self.quirk.side;
        }
    }
    /// what the habit does with one leg, in the frame of the body: ahead, left, up
    fn habit_leg(&self, i: usize) -> V {
        let (k, sd, t, real) = (i / 2, side(i), self.quirk.time(), self.jerks);
        let big = if real { 1. } else { 1.3 };
        if self.k.leap {
            // as it rises the front pair comes off the floor, spread, and stirs in small jerks
            if k > 0 {
                return V(0., 0., 0.);
            }
            let q = path(
                t,
                real,
                &[
                    (0.5, V(0., 0., 0.)),
                    (0.75, V(0.05, 0.45, 1.15)),
                    (1.25, V(0.05, 0.45, 1.15)),
                    (1.45, V(0.25, 0.30, 0.70)),
                    (1.65, V(0.0, 0.55, 1.30)),
                    (2.30, V(0.0, 0.55, 1.30)),
                    (2.55, V(0.20, 0.35, 0.60)),
                    (2.80, V(0.05, 0.45, 1.05)),
                    (3.35, V(0.05, 0.45, 1.05)),
                    (3.80, V(0., 0., 0.)),
                ],
            );
            return V(q.0, q.1 * sd, q.2) * big;
        }
        if self.k.probe {
            return V(0., 0., 0.);
        }
        if self.k.gloss {
            // the widow: the claws reach out, take the threads and give them two sharp tugs towards herself, then she waits for the answer
            if k > 1 {
                return V(0., 0., 0.);
            }
            let one = |t: f32| {
                path(
                    t,
                    real,
                    &[
                        (0., V(0., 0., 0.)),
                        (0.25, V(0.20, 0.05, 0.55)),
                        (0.55, V(0.40, 0.10, 0.12)),
                        (0.95, V(0.40, 0.10, 0.12)),
                        (1.06, V(-0.42, -0.08, 0.20)),
                        (1.30, V(0.30, 0.08, 0.12)),
                        (1.48, V(0.30, 0.08, 0.12)),
                        (1.59, V(-0.48, -0.10, 0.22)),
                        (1.86, V(0.22, 0.05, 0.10)),
                        (2.50, V(0.22, 0.05, 0.10)),
                        (2.72, V(0.10, 0.02, 0.35)),
                        (2.95, V(0., 0., 0.)),
                    ],
                )
            };
            let q = if t < 3.0 { one(t) } else { one(t - 3.0) };
            return V(q.0, q.1 * sd, q.2) * (big * if k == 0 { 1. } else { 0.55 });
        }
        // the tarantula: one front leg goes slowly ahead, touches the floor, stands dead still, touches again at the side; then the other one
        if k != 0 {
            return V(0., 0., 0.);
        }
        let first = (sd > 0.) == (self.quirk.side > 0.);
        let q = if first {
            path(
                t,
                real,
                &[
                    (0., V(0., 0., 0.)),
                    (0.80, V(0.35, 0.55, 1.05)),
                    (1.15, V(0.75, 0.40, 0.)),
                    (1.85, V(0.75, 0.40, 0.)),
                    (2.20, V(0.40, 0.75, 0.70)),
                    (2.50, V(0.0, 1.05, 0.)),
                    (3.05, V(0.0, 1.05, 0.)),
                    (3.55, V(0.10, 0.50, 0.55)),
                    (3.95, V(0., 0., 0.)),
                ],
            )
        } else {
            path(
                t,
                real,
                &[
                    (3.0, V(0., 0., 0.)),
                    (3.75, V(0.30, 0.55, 1.0)),
                    (4.10, V(0.70, 0.45, 0.)),
                    (4.75, V(0.70, 0.45, 0.)),
                    (5.05, V(0.45, 0.75, 0.55)),
                    (5.30, V(0.20, 0.85, 0.)),
                    (5.65, V(0.20, 0.85, 0.)),
                    (6.25, V(0., 0., 0.)),
                ],
            )
        };
        V(q.0, q.1 * sd, q.2) * big
    }
    /// the body in the habit: shift, nose up, lean to a side, the abdomen up
    fn habit_body(&self) -> (V, f32, f32, f32) {
        let (t, real, k) = (self.quirk.time(), self.jerks, self.quirk.k);
        let none = (V(0., 0., 0.), 0., 0., 0.);
        if k == 0. {
            return none;
        }
        let big = if real { 1. } else { 1.3 };
        if self.k.probe {
            // the harvestman bobs: up and down on its long legs, two rounds, each dying away
            let round = |from: f32, long: f32, size: f32| {
                let u = t - from;
                if u <= 0. || u >= long {
                    return 0.;
                }
                let s = (u * if real { 3.1 } else { 2.4 } * 2. * PI).sin();
                let s = if real {
                    s.signum() * s.abs().powf(0.85)
                } else {
                    s
                };
                -s * size * smooth((u / 0.10).min(1.)) * smooth(((long - u) / (long * 0.6)).min(1.))
            };
            let b = (round(0., 2.3, 1.) + round(2.65, 1.3, 0.7)) * big * k;
            return (V(0.12 * b, 0., 0.56 * b), 0.18 * b, 0., -0.12 * b);
        }
        if self.k.leap {
            // the jumper rises on its front legs to look, and cocks its head to one side and the other
            let up = curve(t, real, &[(0., 0.), (0.22, 1.), (4.1, 1.), (4.6, 0.)]) * k;
            let lean = curve(
                t,
                real,
                &[
                    (1.25, 0.),
                    (1.42, 1.),
                    (2.35, 1.),
                    (2.55, -1.),
                    (3.55, -1.),
                    (3.75, 0.),
                ],
            ) * k
                * self.quirk.side;
            return (
                V(-0.05 * up, 0., 0.26 * up * big),
                0.42 * up * big,
                0.40 * lean * big,
                -0.14 * up,
            );
        }
        if self.k.gloss {
            // each tug goes through the whole of her
            let one = |t: f32| {
                curve(
                    t,
                    real,
                    &[
                        (0.95, 0.),
                        (1.06, 1.),
                        (1.28, 0.),
                        (1.48, 0.),
                        (1.59, 1.),
                        (1.84, 0.),
                    ],
                )
            };
            let q = (if t < 3.0 { one(t) } else { one(t - 3.0) }) * k * big;
            return (V(-0.13 * q, 0., -0.10 * q), 0.10 * q, 0., 0.26 * q);
        }
        // the tarantula leans after the leg it reaches with
        let lean = curve(
            t,
            real,
            &[
                (0.1, 0.),
                (1.15, 1.),
                (3.0, 1.),
                (3.6, 0.3),
                (4.1, 1.),
                (5.5, 1.),
                (6.2, 0.),
            ],
        ) * k;
        (V(0.10 * lean * big, 0., -0.05 * lean), -0.04 * lean, 0., 0.)
    }
    /// the palps in the habit: how far the tip of one goes from its usual place
    fn habit_palp(&self, q: f32) -> V {
        let (t, real, k) = (self.quirk.time(), self.jerks, self.quirk.k);
        if k == 0. || self.k.probe || self.k.gloss {
            return V(0., 0., 0.);
        }
        let beat = |rate: f32| {
            let s = (t * rate * PI + if q > 0. { 0. } else { PI / 2. }).sin();
            s * s
        };
        if self.k.leap {
            let on = burst(t, 0.35, 1.20) + burst(t, 1.65, 2.25) + burst(t, 2.75, 3.50);
            let w = beat(if real { 5.5 } else { 3.6 });
            return V(0.85, q * (0.30 + 0.25 * w), 0.70 * w - 0.50)
                * (on * k * if real { 1. } else { 1.25 });
        }
        let on = burst(t, 1.15, 2.05) + burst(t, 2.45, 3.05) + burst(t, 4.10, 5.60);
        let w = beat(if real { 4.5 } else { 3.0 });
        V(0.50, 0.50 * q, 0.75 * w) * (on * k * if real { 1. } else { 1.25 })
    }
    fn mouth(&self) -> V {
        V(0.80, 0., -0.20) * self.k.jaw
    }
    /// the tip of a leg that is being cleaned and where its last joint looks: the leg lies across the mouth and is pulled through it by small bites, from the middle to the claw
    fn threaded(&self, i: usize, o: V, m: &M) -> (V, V) {
        let (sd, reach) = (side(i), self.k.legs[i / 2].reach);
        if i > 5 {
            let w = (self.t * 8.5).sin() * sd;
            return (
                o + out(m, V(-reach * (0.80 + 0.09 * w), sd * 0.07, 0.10 + 0.10 * w)),
                out(m, V(-0.8, -0.35 * sd, -0.2)).unit(),
            );
        }
        let u = if self.act >= 0 && self.act != i as i32 {
            1.
        } else {
            (self.acted / self.long.max(0.1)).clamp(0., 1.)
        };
        let bites = (self.long * 2.6).floor().max(1.);
        let u = ((u * bites).floor()
            + smooth(((u * bites).fract() * if self.jerks { 4. } else { 1. }).min(1.)))
            / bites;
        let left = reach * 0.42 * (1. - u).max(0.);
        let way = out(m, V(0.52, -0.80 * sd, -0.10 + 0.05 * (self.t * 11.).sin())).unit();
        (o + out(m, self.mouth()) + way * left, way)
    }
    /// the harvestman washes one long leg at a time: a high loop, the knee up on its own side, the end comes to the mouth from above and in front and is drawn through from the middle to the claw.
    /// Only the directions of the joints go over from standing to this, the lengths stay, so no joint stretches or jumps across
    fn looped(&self, i: usize, _o: V, m: &M, stand: [V; 6], s: f32) -> [V; 6] {
        let (sd, l) = (side(i), &self.k.legs[i / 2]);
        let [a, b, c, d, e] = l.bones;
        let u = if self.act >= 0 && self.act != i as i32 {
            1.
        } else {
            (self.acted / self.long.max(0.1)).clamp(0., 1.)
        };
        let bites = (self.long * 2.6).floor().max(1.);
        let u = ((u * bites).floor()
            + smooth(((u * bites).fract() * if self.jerks { 2. } else { 1. }).min(1.)))
            / bites;
        let way = V(0.85, -0.42 * sd, -0.16).unit();
        let left = e * 0.9 + (l.reach * 0.34 - e * 0.9).max(0.) * (1. - u);
        let ankle = self.mouth() + way * (left - e);
        let top = ankle + V(0.45, 0.35 * sd, 0.82).unit() * d; // above and in front of the mouth
        let root = V(l.root.0, l.root.1 * sd, l.root.2);
        let g = top - root;
        let (la, lb) = (a + b, c);
        let len = g.len().clamp((la - lb).abs() + 0.15, (la + lb) * 0.97);
        let g = g.unit();
        let x = (la * la - lb * lb + len * len) / (2. * len);
        let y = (la * la - x * x).max(0.).sqrt();
        let n = V(0.15, 0.55 * sd, 1.6);
        let n = (n - g * n.dot(g)).unit();
        let thigh = (g * x + n * y).unit();
        let knee = root + thigh * la;
        let dirs = [
            thigh + n * 0.03,
            thigh - n * 0.12,
            (top - knee).unit(),
            (ankle - top).unit(),
            way,
        ];
        let mut at = [stand[0]; 6];
        let lift = V(0., 0., 0.45 * (PI * s).sin());
        let aside = out(m, V(0., sd * 0.45 * (PI * s).sin(), 0.)); /* the shin goes round by its own side: straight across it would have no direction half way */
        for j in 0..5 {
            let was = stand[j + 1] - stand[j];
            let to = out(m, dirs[j]).unit();
            let dir = was.unit() * (1. - s) + to * s + if j < 2 { lift } else { aside };
            let (mut dir, long) = (dir.unit(), was.len());
            let floor = ((0.05 - at[j].2) / long.max(0.01)).min(0.9);
            if dir.2 < floor
            /* on the way there the shin would sweep under the ground */
            {
                let flat = dir.flat().unit() * (1. - floor * floor).sqrt();
                dir = V(flat.0, flat.1, floor);
            }
            at[j + 1] = at[j] + dir * long;
        }
        at
    }
    fn chain(&self, i: usize, o: V, m: &M) -> [V; 6] {
        let (k, sd, f) = (i / 2, side(i), &self.feet[i]);
        let l = &self.k.legs[k];
        let [a, b, c, d, e] = l.bones;
        let root = o + out(m, V(l.root.0, l.root.1 * sd, l.root.2));
        let mut z = self.height(i);
        let mut tip = V(f.at.0, f.at.1, 0.05 + z + self.sky * 0.93);
        if self.k.probe && k == 1 {
            let q = self.reach.max(self.idle[i % 2]);
            let w = self.t * 2.0 + if sd > 0. { PI } else { 0. }; /* by turns, like the stick of a blind man: a touch far ahead, an arc in the air, a touch at the side */
            z = q * 0.55 * w.cos().abs().powf(1.5);
            let a = (l.angle.to_radians() * (1. - q) + q * (0.66 + 0.48 * w.sin())) * sd;
            z += 0.22 * self.aloft * (1. - q);
            tip = self.p
                + V(a.cos(), a.sin(), 0.).turn(self.h)
                    * (l.reach * (1. - q * (0.04 + 0.05 * w.sin())))
                + V(0., 0., 0.05 + z);
        }
        if self.mood == Mood::Feel && k == 0 {
            let s = (self.t * 7. + sd).sin();
            tip.2 +=
                0.16 * if self.jerks {
                    ((s - 0.3) * 5.).clamp(0., 1.) /* a tap: up at once, down at once */
                } else {
                    s.max(0.)
                } * smooth((self.clock * 2.).min(1.))
                    * smooth((2.4 - self.clock).clamp(0., 1.));
        }
        let r = (self.rear * [1., 0.55, 0., 0.][k]).max(self.arms[i]);
        let kf = k as f32;
        let big = if self.k.probe { 1.25 } else { 1. };
        let w = self.dance * (self.beat * PI).sin();
        let claw = if self.meme == 2 {
            self.m * 0.45 * (self.mt * 2.08 * PI).sin() * sd
        } else if self.meme == 6 {
            -0.62 * self.m * (self.mt * 9.5).sin()
        } else {
            0.
        };
        if r > 0.01 {
            let c = if self.meme == 2 {
                self.m * if self.k.probe { 1. } else { 0.45 }
            } else {
                0.
            };
            let air = o + V(
                (1.15 - 0.55 * kf) * big - 1.35 * c,
                (1.45 + 0.55 * kf) * sd * big + 0.42 * w - claw + 0.10 * sd * c,
                (1.95 - 0.75 * kf + 0.07 * (self.t * 5. + sd).sin()) * big
                    + 0.22 * w * sd
                    + 1.25 * c,
            )
            .turn(self.h);
            tip = tip + (air - tip) * smooth(r);
        }
        let dead = smooth(self.over);
        if dead > 0. {
            let up = o + out(
                m,
                if self.film {
                    self.thrown(i)
                } else {
                    self.curled(i)
                },
            );
            tip = tip + (up - tip) * dead;
        } // legs in the air, folded over the belly
        let wash = smooth(self.groom[i]);
        let at_mouth = if self.k.probe { 0. } else { wash };
        let (clean, way) = if at_mouth > 0. {
            let c = self.threaded(i, o, m);
            (c.0, c.1)
        } else {
            (tip, V(0., 0., 0.))
        };
        tip = tip + (clean - tip) * at_mouth + V(0., 0., 0.5 * self.k.high * (PI * at_mouth).sin());
        if self.quirk.k > 0. {
            tip = tip + self.habit_leg(i).turn(self.h) * self.quirk.k;
        }
        if self.coil > 0. && k < 2 && self.grab < 0.5 && !self.jerks
        /* a real one does not drag its feet while it aims: the body alone goes back */
        {
            let pull = self.coil.min(1.2) * if k == 0 { 0.34 } else { 0.14 };
            tip = tip + V(root.0 - tip.0, root.1 - tip.1, 0.) * pull;
        } // the front legs are drawn in under it
        if self.upright > 0. && k == 0 && self.grab < 0.5 {
            let u = self.upright;
            tip = tip
                + if crate::house::is(&self.k) {
                    /* thrown up and apart, or it is not seen from above */
                    V(0.9, 0.9 * sd, 1.3) * u
                } else {
                    V(0.18 * u, 0., 0.62 * u)
                }
                .turn(self.h);
        } // the front pair is raised: ready
          // drumming: the first pair held up, striking by turns in bursts of three to five, then a rest
        if self.jigging == 1 && k == 0 {
            let (hit, on) = drum(self.jig_t);
            let down = if on && (hit.floor() as i32 + (sd < 0.) as i32) % 2 == 0 {
                (PI * hit.fract()).sin()
            } else {
                0.
            }; /* up is also forward and apart: from above height alone is not seen */
            tip = tip
                + (V(0.35, 1.1 * sd, 1.45) * (1. - down) + V(-0.1, -0.2 * sd, 0.05) * down)
                    .turn(self.h)
                    * self.jig_k;
        }
        if self.grab > 0. && k == 0 {
            let q = self.at_prey + V(0.16, 0.30 * sd, 0.04).turn(self.h);
            let g = smooth(self.grab);
            tip = tip + (q - tip) * g + V(0., 0., 0.45 * (PI * g).sin());
        } // the front legs come down on the prey from above
        if self.snatch >= 0. && k < 2 {
            tip = self.snatched(i, tip);
        }
        let flat = (tip - root).flat().unit();
        let toe = (flat * (1. - 0.55 * r - if self.film { 0. } else { 1.75 * dead })
            + V(
                0.,
                0.,
                -if self.k.probe { 0.62 } else { 0.18 } * (1. - r) - 1.6 * z * (1. - dead)
                    + 1.1 * r
                    - 0.2 * dead,
            ))
        .unit();
        let toe = (toe + (way - toe) * at_mouth).unit();
        let g = tip - toe * e - root;
        let (a, c, la, lb) = crate::huntsman::stretch(&self.k, g.len(), a, c, a + b * 0.92, c + d);
        let len = g
            .len()
            .min((la + lb) * 0.975)
            .max((la - lb).abs() * 1.06 + 0.04); /* a foot right under its root: the knee must not fly away */
        let x = (la * la - lb * lb + len * len) / (2. * len);
        let y = (la * la - x * x).max(0.).sqrt();
        let g = g.unit();
        let n = (V(0., 0., 1.) - g * g.2 + V(1e-6, 1e-6, 1e-6)).unit();
        let n = if crate::huntsman::flat(&self.k) {
            crate::huntsman::knee(g, k, sd)
        } else if crate::house::is(&self.k) && k == 0 {
            /* a little outwards too, or from above an upright bend reads as a straight stick; more and the legs cross */
            let aside = V(-g.1, g.0, 0.).unit();
            let aside = if aside.dot(out(m, V(0., sd, 0.))) < 0. {
                aside * -1.
            } else {
                aside
            }; /* on the run a knee that bends down the screen is undone by the lean of the eye, which lifts it: there it is left upright */
            (n + aside
                * (0.22 - 0.34 * (-aside.1).max(0.) * (self.v.abs() / self.k.quick[0]).min(1.)))
            .unit()
        } else {
            n
        };
        let n = if dead > 0. && self.film {
            let limp =
                V(-g.1, g.0, 0.).unit() * sd * [0.55, 0.55, -0.55, -0.55][k] + V(0., 0., 0.62);
            let limp = (limp - g * limp.dot(g)).unit();
            (n + (limp - n) * dead).unit()
        } else {
            n
        };
        let n = if at_mouth > 0. && self.act != 8 {
            let wide = out(m, V(0.45, 0.95 * sd, 0.45));
            let wide = (wide - g * wide.dot(g)).unit();
            (n + (wide - n) * at_mouth).unit()
        } else {
            n
        };
        let knee = root + g * x + n * y;
        let ankle = root + g * len;
        let (up, dn) = ((knee - root).unit(), (ankle - knee).unit());
        let stand = [
            root,
            root + up * a + n * 0.05,
            knee,
            knee + dn * c + (n + flat * 0.6).unit() * 0.075,
            ankle,
            ankle + toe * e,
        ];
        if self.k.probe && wash > 0. {
            self.looped(i, o, m, stand, wash)
        } else {
            stand
        }
    }
    /// the death from a film: flat on its back, the legs thrown out like a star; one leg jerks, a fit takes all of them, one rises slowly, trembles and drops
    fn thrown(&self, i: usize) -> V {
        let (sd, l, t) = (side(i), &self.k.legs[i / 2], self.mt);
        let full: f32 = l.bones.iter().sum();
        let q = (full * 0.90).min(l.reach * 1.34);
        let floor = self
            .k
            .body
            .iter()
            .map(|u| u.at.2 + u.half.2)
            .fold(0., f32::max)
            * 0.94
            - 0.05;
        let jerk = |rate: f32, shift: f32| {
            let p = (t * rate + shift).fract();
            (-p * 5.5).exp() * (0.6 + 0.4 * (p * 44.).cos())
        };
        let up = |from: f32, till: f32| {
            smooth(((t - from) * 0.9).clamp(0., 1.)) * smooth(((till - t) * 6.).clamp(0., 1.))
        };
        let mut far = [1.00, 0.93, 1.00, 0.86, 0.90, 1.00, 0.96, 1.00][i];
        let mut a =
            l.angle.to_radians() * sd + [0.05, 0.02, -0.06, 0.10, 0.12, -0.04, -0.06, 0.08][i];
        let mut z = floor;
        let j = if i == 3 {
            jerk(0.85, 0.55) * smooth(((4.0 - t) * 3.).clamp(0., 1.))
        } else if i == 6 {
            0.7 * jerk(0.5, 0.1)
        } else {
            0.
        };
        far -= 0.30 * j;
        z -= q * 0.42 * j;
        let s = fit(t) * (0.5 + 0.5 * (t * 34. + i as f32 * 2.3).sin());
        far -= 0.35 * s;
        z -= q * 0.34 * s;
        a += 0.16 * s * sd;
        if i == 0 {
            let r = up(5.7, 7.5);
            far -= 0.72 * r;
            z -= q * r * (0.86 + 0.035 * (t * 38.).sin());
        }
        V(a.cos() * q * far, a.sin() * q * far, z)
    }
    /// where the tip of a leg is when the animal lies on its back, seen from the body: first one leg twitches, then all of them run as in a dream, then another one twitches
    fn curled(&self, i: usize) -> V {
        let (k, sd, l, t) = ((i / 2) as f32, side(i), &self.k.legs[i / 2], self.mt);
        let q = l.reach;
        let jerk = |rate: f32, shift: f32| {
            let p = (t * rate + shift).fract();
            (-p * 5.).exp() * (0.55 + 0.45 * (p * 46.).cos())
        };
        let run = smooth(((t - 3.6) * 2.).clamp(0., 1.)) * smooth(((6.3 - t) * 2.).clamp(0., 1.));
        let one = if i == 3 && t < 3.6 {
            jerk(0.95, 0.1)
        } else if i == 4 && t > 6.3 {
            jerk(1.3, 0.2)
        } else {
            0.10 * jerk(0.4, 0.13 * i as f32)
        };
        let far =
            one + run * (0.5 + 0.5 * (t * 12. + k * 1.7 + if sd > 0. { 0. } else { PI }).sin());
        let a = (l.angle.to_radians() + 0.30 * run * (t * 12. + k * 1.7).cos()) * sd;
        let r = q * (0.50 + 0.36 * far);
        V(
            a.cos() * r,
            a.sin() * r,
            -q * (0.34 + 0.05 * (t * 1.3 + k).sin() - 0.10 * far),
        )
    }
    /// the skeleton of this moment as limbs and balls
    fn pose(&mut self) {
        let (s, c) = (self.h + self.whip[0] + self.twist).sin_cos();
        let pitch = |p: f32| -> M {
            [
                V(p.cos(), 0., p.sin()),
                V(0., 1., 0.),
                V(-p.sin(), 0., p.cos()),
            ]
        };
        let a: M = [V(c, s, 0.), V(-s, c, 0.), V(0., 0., 1.)];
        let dead = smooth(self.over);
        let habit = self.habit_body();
        let r = self.bend + self.go[3] + habit.2 + dead * PI;
        let roll: M = [
            V(1., 0., 0.),
            V(0., r.cos(), r.sin()),
            V(0., -r.sin(), r.cos()),
        ];
        let ra = mul(&roll, &a);
        let m = mul(
            &mul(
                &roll,
                &pitch(
                    0.10 + if self.k.leap {
                        0.58 * (1. - dead) * (1. - 0.5 * self.rear)
                            + if self.hop >= 1. {
                                0.45 * (1.5 - self.hop)
                            } else {
                                0.
                            }
                    } else {
                        0.
                    } - self.go[4]
                        - 1.3 * self.rock[0]
                        + habit.1
                        + 0.62 * self.rear
                        + 0.20 * self.upright
                        - self.low * 0.4,
                ),
            ),
            &a,
        );
        let d = around(self.lag - self.h) * 0.8 + self.dance * 0.30 * (self.beat * PI + 0.6).sin();
        let yaw: M = [
            V(d.cos(), d.sin(), 0.),
            V(-d.sin(), d.cos(), 0.),
            V(0., 0., 1.),
        ];
        let t = mul(&mul(&pitch(-0.05 - 0.30 * self.rear + habit.3), &yaw), &ra); /* the abdomen trembles before the strike, as a cat wags its hind end; the cartoon does it for all to see */
        let t = if self.coil > 0. {
            let a = (self.t * 38.).sin() * self.coil * if self.jerks { 0.07 } else { 0.22 };
            mul(
                &[
                    V(a.cos(), a.sin(), 0.),
                    V(-a.sin(), a.cos(), 0.),
                    V(0., 0., 1.),
                ],
                &t,
            )
        } else {
            t
        };
        let mut o = V(
            self.p.0,
            self.p.1,
            self.k.high - self.low
                + if self.jerks {
                    -0.35 * self.rock[0].abs()
                } else {
                    0.012 * (self.t * 1.6).sin()
                }
                + 0.20 * self.rear
                + 0.30 * self.k.high * self.upright
                + self.sky
                - if self.k.probe { 0.3 * self.wipe } else { 0. },
        ); // it squats a little while it washes a leg
        if self.rock[0] != 0. {
            o = o + V(self.rock[0], 0., 0.).turn(self.h);
        }
        o = o + habit.0.turn(self.h);
        if self.go.iter().any(|x| *x != 0.) {
            let q = self.go;
            o = o + V(q[2], q[0], 0.).turn(self.h) + V(0., 0., q[1] * self.k.high);
        }
        if self.dance > 0. {
            let (q, w) = (self.dance, self.beat * PI);
            let deep = if (self.beat / 8.) as i32 % 4 == 2 {
                1.5
            } else {
                1.
            };
            o = o
                + V(0.05 * (w * 2.).sin(), 0.17 * w.sin(), 0.).turn(self.h) * q
                + V(
                    0.,
                    0.,
                    q * self.k.high * (0.06 - 0.24 * deep * (w.cos() * w.cos())),
                );
        }
        if self.coil > 0. {
            o = o
                + V(-0.34 * self.coil, 0., 0.).turn(self.h)
                + V(0., 0., -0.30 * self.k.high * self.coil);
        } // down and back, like a spring
        if dead > 0. {
            let back = self
                .k
                .body
                .iter()
                .map(|u| u.at.2 + u.half.2)
                .fold(0., f32::max);
            o.2 += (back * 0.94 - o.2) * dead + 0.55 * (PI * self.over).sin();
        }
        if self.k.probe || self.sway > 0. {
            let s = self.sway * if self.k.probe { 1. } else { 0.55 };
            let go = if self.k.probe {
                (self.v.abs() / self.k.speed).min(1.)
            } else {
                0.
            };
            o = o + V(
                0.20 * s * (self.t * 11.).sin(),
                0.13 * s * (self.t * 11.).cos(),
                0.17 * s * (self.t * 15.).sin()
                    - 0.17 * go / (1. + 0.10 * self.v.abs()) * (self.gait * 4. * PI).cos(),
            );
        } // on such legs the body rocks as if on springs
        if self.jigging == 2 {
            let w = self.jig_t * 3.1;
            o = o + V(0., 0.82 * w.sin(), -0.10 * w.cos().abs()).turn(self.h) * self.jig_k;
        }
        let mut l = std::mem::take(&mut self.limbs);
        let mut bs = std::mem::take(&mut self.balls);
        l.clear();
        bs.clear();
        let own = self.sprint.is_none()
            && self.jerks
            && self.jigging == 0
            && self.go.iter().all(|x| *x == 0.)
            && self.meme == 0
            && self.dance < 0.02
            && self.over == 0.;
        /* the frame the strokes are held in: on the floor under the middle, turned with the body */
        let base = V(self.p.0, self.p.1, 0.);
        let (hs, hc) = self.h.sin_cos();
        let inside = |v: V| (v - base).turn(-self.h);
        let back = |v: V| base + V(v.0 * hc - v.1 * hs, v.0 * hs + v.1 * hc, v.2);
        for i in 0..8 {
            let mut j = self.chain(i, o, &m);
            let k = i / 2;
            let held = own
                && (self.arms[i] > 0.
                    || self.groom[i] > 0.
                    || self.quirk.k > 0. && k < 2
                    || self.rear > 0.01 && k < 2
                    || self.upright > 0. && k == 0
                    || self.coil > 0. && k < 2
                    || self.grab > 0. && k == 0
                    || self.snatch >= 0. && k < 2
                    || self.k.probe && k == 1 && (self.reach > 0.01 || self.idle[i % 2] > 0.));
            /* the feeling pair of a harvestman stands on nothing, so a slow turn of the body would drag it round: held by the world, not by the body */
            let free = self.k.probe && k == 1;
            let base = if free {
                base - V(0., 0., 0.3 * self.wipe)
            } else {
                base
            }; /* and goes down with the squat, or its thigh would be drawn out */
            let was = [1, 2, 3, 4, 5].map(|n| if free { j[n] - base } else { inside(j[n]) });
            self.legs[i].gap = if self.may_lift(i) {
                0.25 * self.tempo
            } else {
                f32::MAX
            };
            let strokes = self.legs[i].n;
            let now = self.legs[i].run(
                was,
                4,
                if own { self.dt } else { 0. },
                if self.k.probe { 0.32 } else { 0.22 },
                held || own && free,
            );
            if self.legs[i].n != strokes {
                self.ups[i] = [(self.t, self.gone), self.ups[i][0]];
            }
            if let Some(now) = now {
                for n in 0..5 {
                    j[n + 1] = if free { base + now[n] } else { back(now[n]) };
                }
            }
            for q in 0..5 {
                l.push(Limb {
                    a: j[q],
                    ra: self.k.thick[q],
                    b: j[q + 1],
                    rb: self.k.thick[q + 1],
                    ca: self.k.paint[q].0,
                    cb: self.k.paint[q].1,
                });
            }
        }
        for q in [1f32, -1.] {
            let b = if self.jerks {
                /* no wave: a tap now and then, and still in between */
                let n = (self.t * 2.3 + q * 0.37).floor();
                let luck = ((n * 12.9898 + q * 78.233).sin() * 43758.55).abs().fract();
                if luck < 0.45 {
                    0.
                } else {
                    luck * 3.6 - 2.6
                }
            } else {
                (self.t * 2.7 + q * 1.3).sin()
            };
            let (w, r) = (self.k.feeler, self.rear);
            let jaw = self.k.jaw;
            let r = r + 0.7 * self.upright;
            let p = [
                V(0.52, q * 0.26, -0.02),
                V(0.82, q * 0.42, 0.20),
                V(1.08, q * 0.38, 0.12 + 0.05 * b + 0.3 * r),
                V(1.26, q * 0.30, -0.16 + 0.09 * b + 0.6 * r),
            ];
            let wash = self.wipe;
            let eyes = self.act == 9;
            let s = (self.t * 9. + q * 0.9).sin();
            let to = if eyes && self.k.leap {
                let s = (self.t * 8. + q * 1.571).sin();
                let c = 1. / jaw; /* in front of the big eyes, by turns, from the lower edge over the glass */
                [
                    p[0],
                    V(0.74, q * 0.40, -0.12) * c,
                    V(0.98, q * (0.42 + 0.03 * s), 0.08 + 0.12 * s) * c,
                    V(
                        0.93 - 0.08 * s.max(0.),
                        q * (0.24 - 0.05 * s),
                        0.24 + 0.20 * s,
                    ) * c,
                ]
            } else if eyes {
                [
                    p[0],
                    V(0.84, q * 0.34, 0.16),
                    V(0.98, q * 0.26, 0.22 + 0.10 * s),
                    V(0.86 - 0.05 * s, q * 0.13, 0.20 + 0.20 * s),
                ]
            } else {
                [
                    p[0],
                    V(0.80, q * 0.34, 0.06),
                    V(0.98, q * 0.26, -0.06),
                    V(0.90, q * 0.08, -0.20 + 0.03 * s),
                ]
            };
            let k_ = wash.min(1.) * if eyes { 1. } else { 1.6 };
            let p = [0, 1, 2, 3]
                .map(|n| p[n] + (to[n] - p[n]) * k_.min(1.))
                .map(|v| o + out(&m, v * jaw));
            /* a jumper has its nose up: its palps reach out level with the floor, or they would only cover its own face */
            let tap = self.habit_palp(q) * jaw;
            let tap = if self.k.leap {
                tap.turn(self.h)
            } else {
                out(&m, tap)
            };
            let tap = if self.jigging == 1 {
                tap + V(0.45, 0.25 * q, 0.9).turn(self.h)
                    * (self.t * 20. + q * 1.57).sin().max(0.)
                    * self.jig_k
            } else {
                tap
            };
            let mut p = [p[0], p[1] + tap * 0.25, p[2] + tap * 0.7, p[3] + tap];
            {
                /* in the frame of the body itself, or every dip of it would drag them */
                let inside = |v: V| {
                    let d = v - o;
                    V(d.dot(m[0]), d.dot(m[1]), d.dot(m[2]))
                };
                let back = |v: V| o + out(&m, v);
                let was = [1, 2, 3].map(|n| inside(p[n]));
                self.palps[(q < 0.) as usize].gap = 0.36 * self.tempo;
                let now = self.palps[(q < 0.) as usize].run(
                    was,
                    2,
                    if own && self.jigging != 1 {
                        self.dt
                    } else {
                        0.
                    },
                    0.07,
                    own && self.jigging != 1,
                );
                if let Some(now) = now {
                    for n in 0..3 {
                        p[n + 1] = back(now[n]);
                    }
                }
            }
            for i in 0..3 {
                let f = i as f32;
                l.push(Limb {
                    a: p[i],
                    ra: w * (1. + 0.10 * f),
                    b: p[i + 1],
                    rb: w * (1.1 + 0.10 * f - if i == 2 { 0.35 } else { 0. }),
                    ca: self.k.palps[i],
                    cb: self.k.palps[if i == 2 { 3 } else { i }],
                });
            }
            let g = [
                V(0.74, q * 0.13, -0.16),
                V(0.80, q * 0.13, -0.32 - 0.06 * r),
                V(0.68 + 0.22 * r, q * 0.10, -0.44 - 0.12 * r),
            ]
            .map(|v| o + out(&m, v * jaw));
            for i in 0..2 {
                let f = i as f32;
                l.push(Limb {
                    a: g[i],
                    ra: (0.05 - 0.02 * f) * jaw,
                    b: g[i + 1],
                    rb: (0.032 - 0.026 * f) * jaw,
                    ca: [0.9, 0.35, 0.25],
                    cb: [0.9, 0.35, 0.25],
                });
            }
        }
        let br = 1. + 0.012 * (self.t * 1.6).sin();
        for u in &self.k.body {
            let f = if u.tail { &t } else { &m };
            bs.push(Ball {
                at: o
                    + out(f, u.at)
                    + if self.jigging == 1 && u.tail {
                        V(0., 0.20 * (self.t * 30.).sin(), 0.).turn(self.h) * self.jig_k
                    } else {
                        V(0., 0., 0.)
                    },
                half: u.half * if u.tail { br } else { 1. },
                m: *f,
                col: u.col,
                kind: u.kind,
            });
        }
        if crate::huntsman::flat(&self.k) {
            crate::huntsman::eyes(o, &m, &mut bs);
        }
        for (n, e) in self.k.beads.iter().enumerate() {
            for q in [1f32, -1.] {
                let big = !self.k.leap && n == 0;
                bs.push(Ball { at: o + out(&m, V(e[0], if big { 0.21 * self.k.jaw } else { e[1] } * q, e[2] + if big { 0.12 } else { 0. }) + V(if big { 0.08 } else { 0. }, 0., 0.)), half: V(e[3], e[3], e[3]) * if self.k.leap { 1. } else { /* small eyes are lost among the letters: the front pair is big enough to be seen looking */ if n == 0 { (if self.jerks { 0.145 } else { 0.18 }) * self.k.jaw / e[3] + self.upright * if self.jerks { 0.4 } else { 0.8 } } else { 1. } }, m, col: if self.k.leap && e[3] > 0.15 { [0.5 + 0.5 * self.gaze[0], 0.5 + 0.5 * self.gaze[1], 0.5] } else { [0.5, 0.5, if self.k.leap { 0.5 } else if n == 0 { 2. + self.upright * 0.9 /* the shader lights these up when it watches */ } else { 0.6 }] }, kind: if self.k.leap && e[3] > 0.08 { 7. } else { 2. } });
            }
        }
        // between the tips of the chelicerae, but never under the front of the head: a small jaw hides there
        let front = self
            .k
            .body
            .iter()
            .filter(|u| !u.tail)
            .fold(0f32, |x, u| x.max(u.at.0 + u.half.0));
        self.fangs = o + out(
            &m,
            V((0.80 * self.k.jaw).max(front), 0., -0.28 * self.k.jaw),
        );
        self.limbs = l;
        self.balls = bs;
    }
}
/// a hair knows its bone and its place on it; the video card grows it. s0: bone, place; s1: length, lean, light, on a ball?
pub fn fur(k: &Kind) -> Vec<[f32; 11]> {
    let mut d = Dice(0x9E3779B97F4A7C15);
    let mut r = vec![];
    for i in 0..50 {
        let bare = [43, 44, 48, 49].contains(&i);
        let n = if bare {
            0
        } else if i >= 40 {
            k.fuzz.0 / 2
        } else {
            k.fuzz.0
        };
        for _ in 0..n {
            r.push([
                i as f32,
                d.one(),
                d.one() * 6.2831853,
                0.,
                k.fuzz.1 * d.from(0.45, 1.35),
                d.from(0.45, 1.1),
                d.from(0.35, 1.),
                0.,
                0.,
                0.,
                0.,
            ]);
        }
    }
    for c in &k.coats {
        for _ in 0..c.count {
            let v = d.ball();
            r.push([
                c.lump as f32,
                v.0,
                v.1,
                v.2,
                c.long * d.from(0.4, 1.5),
                0.,
                d.from(0.30, 1.),
                1.,
                c.col[0],
                c.col[1],
                c.col[2],
            ]);
        }
    }
    r
}

/// a set of colours for any animal: the coat, the bright marks, the long hair, the edge of the shield, the sign on the belly. Light and dark stay its own
pub struct Skin {
    pub name: &'static str,
    base: C,
    mark: C,
    hair: C,
    pub edge: C,
    pub sign: C,
}
pub const SKINS: [Skin; 9] = [
    Skin {
        name: "Its own, as the species has",
        base: [0.; 3],
        mark: [0.; 3],
        hair: [0.; 3],
        edge: [1.0, 0.70, 0.44],
        sign: [1.0, 0.13, 0.07],
    },
    Skin {
        name: "Cobalt blue",
        base: [0.20, 0.40, 1.0],
        mark: [0.50, 0.76, 1.0],
        hair: [0.42, 0.44, 0.66],
        edge: [0.62, 0.80, 1.0],
        sign: [1.0, 0.13, 0.07],
    },
    Skin {
        name: "Greenbottle: turquoise with a fiery belly",
        base: [0.12, 0.56, 1.0],
        mark: [0.20, 1.0, 0.80],
        hair: [1.0, 0.44, 0.10],
        edge: [0.30, 1.0, 0.72],
        sign: [1.0, 0.45, 0.05],
    },
    Skin {
        name: "Antilles pink",
        base: [0.72, 0.34, 0.62],
        mark: [1.0, 0.46, 0.70],
        hair: [1.0, 0.15, 0.24],
        edge: [0.38, 1.0, 0.62],
        sign: [0.38, 1.0, 0.62],
    },
    Skin {
        name: "Golden knees",
        base: [0.62, 0.50, 0.44],
        mark: [1.0, 0.76, 0.14],
        hair: [0.70, 0.52, 0.34],
        edge: [1.0, 0.84, 0.40],
        sign: [1.0, 0.76, 0.14],
    },
    Skin {
        name: "Bone",
        base: [1.0, 0.94, 0.84],
        mark: [1.0, 0.97, 0.90],
        hair: [0.92, 0.86, 0.76],
        edge: [1.0, 0.97, 0.90],
        sign: [1.0, 0.13, 0.07],
    },
    Skin {
        name: "Blood",
        base: [1.0, 0.10, 0.08],
        mark: [1.0, 0.42, 0.30],
        hair: [0.95, 0.08, 0.06],
        edge: [1.0, 0.50, 0.36],
        sign: [1.0, 0.86, 0.80],
    },
    Skin {
        name: "Phosphor",
        base: [0.12, 1.0, 0.34],
        mark: [0.66, 1.0, 0.70],
        hair: [0.12, 0.92, 0.32],
        edge: [0.66, 1.0, 0.70],
        sign: [0.90, 1.0, 0.90],
    },
    Skin {
        name: "Ice",
        base: [0.46, 0.72, 1.0],
        mark: [0.88, 0.97, 1.0],
        hair: [0.62, 0.84, 1.0],
        edge: [0.90, 0.98, 1.0],
        sign: [0.30, 0.45, 1.0],
    },
];
impl Skin {
    /// the joint of the cellar spider's leg in the skin that is named after its knees
    pub fn golden(&self, c: C) -> bool {
        c == crate::pholcus::JOINT && self.name == "Golden knees"
    }
    /// how the settings show it
    pub fn color(&self) -> [u8; 3] {
        let c = if self.name.starts_with("Golden") {
            self.mark
        } else {
            self.base
        };
        c.map(|v| (v * 255.) as u8)
    }
    pub fn on(&self, c: C, hair: bool) -> C {
        if self.golden(c) {
            return [0.86, 0.56, 0.16]; /* old gold: the mark itself glows like a lemon on such a thin leg */
        }
        if c[2] < 0. {
            /* the sign is the speckle flag */
            let mut r = self.on([c[0], c[1], -c[2]], hair);
            r[2] = -r[2];
            return r;
        }
        if self.base == [0.; 3] {
            return c;
        }
        let top = c[0].max(c[1]).max(c[2]);
        let warm = c[0] > c[2] * 1.45 && c[0] > 0.8;
        let k = if warm {
            1.
        } else {
            0.30 + 0.80 * top.min(0.875)
        };
        (if hair {
            self.hair
        } else if warm {
            self.mark
        } else {
            self.base
        })
        .map(|v| (v * k).min(1.))
    }
}

/// how far from the middle of the body the little house spider puts a front foot on the run, in reaches of that leg
/// how far out of its place, in reaches of the shortest leg, a foot may be left when the run is over
const GROSS: f32 = 0.6;
/// and how far from the body, in reaches of its own, before it reads as stretched
const STRETCH: f32 = 1.2;
const HOPELESS: f32 = 0.95;
const FRONT: f32 = 0.72;
/// where the drumming is, `t` seconds from its start: the number of the stroke and the part of it, and is it a burst or the rest after one
fn drum(t: f32) -> (f32, bool) {
    const STROKE: f32 = 0.30;
    let mut left = t;
    let mut n = 0u32;
    loop {
        let strokes = 3 + (n * 7 + 1) % 3;
        let burst = strokes as f32 * STROKE;
        if left < burst {
            return (left / STROKE, true);
        }
        left -= burst + 0.75;
        if left < 0. {
            return (0., false);
        }
        n += 1;
    }
}
