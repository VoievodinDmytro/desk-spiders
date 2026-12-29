// The huntsman's burst at its real pace: off at once, two sets of legs by turns in long strides with a moment in the air between them, and a dead stop with every foot already in its place
use super::*;

/// seconds of one whole cycle of both sets at any speed: about eight frames, so a faster burst takes longer strides, not quicker ones
const CYCLE: f32 = 0.135;
/// the ground a standing foot is passed over by the body
const SWEEP: f32 = 2.9;
/// where the feet work in a burst, before the body's middle and aside of it: drawn more to the sides than at rest, so that a long step both ways stays within the leg
const UNDER: [(f32, f32); 4] = [(2.3, 2.4), (0.9, 3.5), (-0.9, 2.9), (-2.2, 2.2)];

#[derive(Clone, Copy)]
pub struct Sprint {
    from: V,
    way: V,
    len: f32,
    gone: f32,
    top: f32,
    head: f32,
    phase: f32,
    /** how much was left when the last stride began */
    last: f32,
    /** per foot: in the air, where it left the floor (in the body's frame), the phase at which it left and at which it comes down */
    air: [bool; 8],
    lift: [V; 8],
    span: [(f32, f32); 8],
    pub pounce: bool,
}

impl Beast {
    /// sets off to `to` in one burst of at most `len`; `look` is where its face goes
    pub(super) fn bolt_off(&mut self, to: V, top: f32, len: f32, look: V, pounce: bool) {
        let d = V(to.0 - self.p.0, to.1 - self.p.1, 0.);
        let far = d.len();
        if far < 0.3 {
            return;
        }
        let ahead = V(look.0 - self.p.0, look.1 - self.p.1, 0.);
        let head = if ahead.len() > 0.3 {
            ahead.1.atan2(ahead.0)
        } else {
            self.h
        };
        self.h += self.twist;
        self.twist = 0.;
        self.dash = None;
        self.stepping = None;
        self.waving = false;
        self.lope = V(0., 0., 0.);
        self.plan = None;
        let lift = std::array::from_fn(|i| (self.feet[i].at - self.p).flat().turn(-self.h));
        let mut s = Sprint {
            from: self.p,
            way: d * (1. / far),
            len: len.min(far),
            gone: 0.,
            top,
            head,
            phase: 0.,
            last: 0.,
            air: [true; 8],
            lift,
            span: [(0., 0.); 8],
            pounce,
        };
        /* both sets leave the floor at the start: the one comes down a quarter of a cycle later, the other three quarters */
        for i in 0..8 {
            s.span[i] = (0., if (i / 2 + i % 2) % 2 == 0 { 0.35 } else { 0.75 });
        }
        self.sprint = Some(s);
    }
    /// frightened or after prey: a long way is cut into bursts with a short freeze between
    pub(super) fn burst_to(&mut self, to: V, top: f32, look: V) {
        let far = (to - self.p).flat().len();
        let top = top.min((far / 0.14).max(24.));
        let mut len = top * self.dice.from(0.20, 0.32);
        if far - len < top * 0.15 {
            len = if far <= top * 0.45 { far } else { far * 0.5 };
        }
        self.bolt_off(to, top, len, look, false);
    }
    /// it has got there: everything stops in this very frame, the feet in the places they stand in
    pub(super) fn pull_up(&mut self) {
        if self.sprint.take().is_none() {
            return;
        }
        for i in 0..8 {
            let at = self.home(i, 0.);
            let f = &mut self.feet[i];
            if f.u < 1. || (f.at - at).flat().len() > 0.05 {
                f.at = V(at.0, at.1, f.at.2);
            }
            f.old = f.at;
            f.new = f.at;
            f.u = 1.;
            f.z0 = 0.;
        }
        self.v = 0.;
        self.w = 0.;
        self.rock = [0.; 2];
        self.ran = false;
        self.last.0 = 10.;
        self.face = self.h;
        self.lag = self.h;
        self.prev = self.p;
        self.breath = self.dice.from(0.12, 0.24);
        /* arrived: or the walk would look for the way to where it already stands and turn on the spot */
        if self.mood == Mood::Walk && (self.goal - self.p).flat().len() < 0.3 {
            self.go(Mood::Feel);
        }
    }
    pub(super) fn sprinting(&mut self, dt: f32) {
        let Some(mut s) = self.sprint else { return };
        let full = s.top * dt;
        let step = if s.gone == 0. { 0.6 * full } else { full }.min(s.len - s.gone);
        s.gone += step;
        let left = s.len - s.gone;
        self.p = s.from + s.way * s.gone;
        let turn = around(s.head - self.h).clamp(-22. * dt, 22. * dt);
        self.h += turn;
        self.lag = self.h;
        self.face = self.h;
        self.v = step / dt.max(1e-4) * s.way.dot(V(self.h.cos(), self.h.sin(), 0.));
        self.w = 0.;
        self.low += (0.02 - self.low) * ez(dt, 20.);
        let stride = s.top * CYCLE;
        let duty = (SWEEP / stride).min(0.42);
        let half = duty * stride * 0.5;
        let was = s.phase;
        s.phase += step / stride;
        // the last stride: all legs are thrown forward to where they will stand, and touch down as the body stops
        let closing = stride * 0.36;
        if left < closing && s.last == 0. {
            s.last = left.max(1e-3);
            for i in 0..8 {
                s.lift[i] = (self.feet[i].at - (self.p - s.way * step))
                    .flat()
                    .turn(-self.h);
                s.air[i] = true;
            }
        }
        let way = s.way.turn(-self.h);
        for i in 0..8 {
            let (k, sd) = (i / 2, side(i));
            let l = &self.k.legs[k];
            let hip = V(l.root.0, l.root.1 * sd, 0.);
            let most = l.reach * 1.08;
            let near = |q: V| {
                let d = q - hip;
                if d.len() > most {
                    hip + d * (most / d.len())
                } else {
                    q
                }
            };
            let rest = (self.home(i, 0.) - self.p).flat().turn(-self.h);
            let rel = |at: V| (at - self.p).flat().turn(-self.h);
            let (at, u) = if s.last > 0. {
                /* from where it was to where it will stand */
                let u = (1. - left / s.last).clamp(0., 1.);
                (
                    s.lift[i] + (rest - s.lift[i]) * u,
                    u.min(if left > 1e-4 { 0.95 } else { 1. }),
                )
            } else {
                let aim = near(V(UNDER[k].0, UNDER[k].1 * sd, 0.) + way * half);
                if s.air[i] {
                    let (a, b) = s.span[i];
                    let u = ((s.phase - a) / (b - a).max(1e-3)).min(1.);
                    if u >= 1. {
                        s.air[i] = false;
                        (aim, 1.)
                    } else {
                        (s.lift[i] + (aim - s.lift[i]) * u, u)
                    }
                } else {
                    let off = if (k + i % 2) % 2 == 0 { 0.35 } else { 0.85 }; /* its set comes down at these phases */
                    let since = (s.phase - off).rem_euclid(1.);
                    let now = rel(self.feet[i].at);
                    if since >= duty && (was - off).rem_euclid(1.) < since
                        || (now - hip).len() > most + 0.15
                    {
                        s.air[i] = true;
                        s.lift[i] = now;
                        let mut wait = 1. - since;
                        if wait < 0.35 {
                            wait += 1.;
                        }
                        s.span[i] = (was, s.phase + wait.min(1. - duty));
                        (now + (aim - now) * 0.15, 0.15)
                    } else {
                        (now, 1.)
                    }
                }
            };
            let f = &mut self.feet[i];
            let z = f.at.2;
            let q = self.p + at.turn(self.h);
            f.at = V(q.0, q.1, z);
            f.u = u;
            f.soft = 1.;
            f.z0 = 0.;
            f.old = f.at;
            f.new = f.at;
            f.pace = 0.08;
        }
        self.sprint = Some(s);
        self.gone += step;
        self.prev = self.p;
        self.gait += dt / CYCLE * 0.5;
        if left <= 1e-4 {
            self.pull_up();
        }
    }
}
