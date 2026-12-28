// small vectors; a body frame is three rows: ahead, left, up
use std::ops::*;
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct V(pub f32, pub f32, pub f32);
impl Add for V {
    type Output = V;
    fn add(self, o: V) -> V {
        V(self.0 + o.0, self.1 + o.1, self.2 + o.2)
    }
}
impl Sub for V {
    type Output = V;
    fn sub(self, o: V) -> V {
        V(self.0 - o.0, self.1 - o.1, self.2 - o.2)
    }
}
impl Mul<f32> for V {
    type Output = V;
    fn mul(self, k: f32) -> V {
        V(self.0 * k, self.1 * k, self.2 * k)
    }
}
impl V {
    pub fn dot(self, o: V) -> f32 {
        self.0 * o.0 + self.1 * o.1 + self.2 * o.2
    }
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn unit(self) -> V {
        self * (1. / (self.len() + 1e-9))
    }
    pub fn cross(self, o: V) -> V {
        V(
            self.1 * o.2 - self.2 * o.1,
            self.2 * o.0 - self.0 * o.2,
            self.0 * o.1 - self.1 * o.0,
        )
    }
    pub fn flat(self) -> V {
        V(self.0, self.1, 0.)
    }
    pub fn turn(self, a: f32) -> V {
        let (s, c) = a.sin_cos();
        V(c * self.0 - s * self.1, s * self.0 + c * self.1, self.2)
    }
}
pub type M = [V; 3];
/// from the frame of the body into the world
pub fn out(m: &M, v: V) -> V {
    m[0] * v.0 + m[1] * v.1 + m[2] * v.2
}
pub fn mul(a: &M, b: &M) -> M {
    [out(b, a[0]), out(b, a[1]), out(b, a[2])]
}
pub fn ez(dt: f32, v: f32) -> f32 {
    1. - (-dt * v).exp()
}
pub fn smooth(x: f32) -> f32 {
    x * x * (3. - 2. * x)
}
pub fn around(a: f32) -> f32 {
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}
pub struct Dice(pub u64);
impl Dice {
    pub fn one(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn from(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.one()
    }
    pub fn ball(&mut self) -> V {
        loop {
            let v = V(self.from(-1., 1.), self.from(-1., 1.), self.from(-1., 1.));
            if v.len() < 1. && v.len() > 0.1 {
                return v.unit();
            }
        }
    }
}
