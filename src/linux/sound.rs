// The sound device on Linux: PulseAudio (PipeWire answers for it too) through libpulse-simple, else ALSA. Both are taken at run time; with neither there is no sound and nothing is said.
use super::ffi::library;
use crate::audio::Counts;
use crate::sound::*;
use std::{
    ffi::{c_char, c_int, c_void},
    sync::{atomic::Ordering::Relaxed, OnceLock},
    time::{Duration, Instant},
};

const FRAMES: usize = 1024;
/// how far ahead of the ear the sound is made, seconds: the same four blocks as on Windows
const AHEAD: f64 = 4. * FRAMES as f64 / RATE as f64;
type P = *mut c_void;

macro_rules! from {
    ($t:ident, $file:literal, $($n:ident($($a:ty),*) -> $r:ty;)*) => {
        #[allow(non_snake_case)]
        struct $t { $($n: unsafe extern "C" fn($($a),*) -> $r,)* }
        impl $t {
            fn get() -> Option<&'static $t> {
                static ONE: OnceLock<Option<$t>> = OnceLock::new();
                ONE.get_or_init(|| {
                    let m = library($file)?;
                    Some($t { $($n: unsafe {
                        let p = super::ffi::symbol(m, concat!(stringify!($n), "\0"))?;
                        std::mem::transmute::<P, unsafe extern "C" fn($($a),*) -> $r>(p)
                    },)* })
                }).as_ref()
            }
        }
    };
}
/// pa_sample_spec
#[repr(C)]
struct Spec {
    format: c_int,
    rate: u32,
    channels: u8,
}
/// pa_buffer_attr
#[repr(C)]
struct Buffers {
    most: u32,
    target: u32,
    before: u32,
    least: u32,
    fragment: u32,
}
from!(Pulse, c"libpulse-simple.so.0",
    pa_simple_new(*const c_char, *const c_char, c_int, *const c_char, *const c_char, *const Spec, P, *const Buffers, *mut c_int) -> P;
    pa_simple_write(P, *const u8, usize, *mut c_int) -> c_int;
    pa_simple_drain(P, *mut c_int) -> c_int;
    pa_simple_free(P) -> ();
);
from!(Alsa, c"libasound.so.2",
    snd_pcm_open(*mut P, *const c_char, c_int, c_int) -> c_int;
    snd_pcm_set_params(P, c_int, c_int, u32, u32, c_int, u32) -> c_int;
    snd_pcm_writei(P, *const i16, std::ffi::c_ulong) -> std::ffi::c_long;
    snd_pcm_recover(P, c_int, c_int) -> c_int;
    snd_pcm_drain(P) -> c_int;
    snd_pcm_close(P) -> c_int;
    snd_lib_error_set_handler(P) -> c_int;
);
/// ALSA writes its complaints to the terminal by itself: here they are not wanted
extern "C" fn mute(_: P, _: c_int, _: P, _: c_int, _: P) {}

enum Out {
    Pulse(&'static Pulse, P),
    Alsa(&'static Alsa, P),
}
impl Out {
    fn open() -> Option<Out> {
        Out::pulse().or_else(Out::alsa)
    }
    fn pulse() -> Option<Out> {
        let p = Pulse::get()?;
        // signed 16 bits, little end first
        let spec = Spec {
            format: 3,
            rate: RATE as u32,
            channels: 2,
        };
        let buffers = Buffers {
            most: u32::MAX,
            target: (4 * FRAMES * 4) as u32,
            before: u32::MAX,
            least: u32::MAX,
            fragment: u32::MAX,
        };
        let mut error = 0;
        // 1: playback
        let s = unsafe {
            (p.pa_simple_new)(
                std::ptr::null(),
                c"desk-spiders".as_ptr(),
                1,
                std::ptr::null(),
                c"spider".as_ptr(),
                &spec,
                std::ptr::null_mut(),
                &buffers,
                &mut error,
            )
        };
        // not then_some: it would make, and drop, a stream that is not there
        (!s.is_null()).then(|| Out::Pulse(p, s))
    }
    fn alsa() -> Option<Out> {
        let a = Alsa::get()?;
        let mut h: P = std::ptr::null_mut();
        unsafe {
            (a.snd_lib_error_set_handler)(mute as *const () as P);
            // playback, not to wait for a device that is taken
            if (a.snd_pcm_open)(&mut h, c"default".as_ptr(), 0, 1) < 0 {
                return None;
            }
            // S16_LE, interleaved, two channels, resampling allowed, a tenth of a second
            if (a.snd_pcm_set_params)(h, 2, 3, 2, RATE as u32, 1, 100_000) < 0 {
                (a.snd_pcm_close)(h);
                return None;
            }
        }
        Some(Out::Alsa(a, h))
    }
    fn write(&mut self, data: &[i16; FRAMES * 2]) -> bool {
        unsafe {
            match *self {
                Out::Pulse(p, s) => {
                    let mut error = 0;
                    (p.pa_simple_write)(s, data.as_ptr() as _, FRAMES * 4, &mut error) >= 0
                }
                Out::Alsa(a, h) => {
                    let n = (a.snd_pcm_writei)(h, data.as_ptr(), FRAMES as _);
                    // a full buffer is no fault, an underrun is mended
                    n >= 0 || n == -11 || (a.snd_pcm_recover)(h, n as c_int, 1) >= 0
                }
            }
        }
    }
}
impl Drop for Out {
    fn drop(&mut self) {
        unsafe {
            match *self {
                Out::Pulse(p, s) => {
                    let mut error = 0;
                    (p.pa_simple_drain)(s, &mut error);
                    (p.pa_simple_free)(s);
                }
                Out::Alsa(a, h) => {
                    (a.snd_pcm_drain)(h);
                    (a.snd_pcm_close)(h);
                }
            }
        }
    }
}

/// how many blocks are due, when so many seconds of sound have been written over so many of the clock; after a gap the count starts anew
fn due(written: f64, gone: f64) -> (usize, bool) {
    let anew = written < gone;
    let ahead = if anew { 0. } else { written - gone };
    let block = FRAMES as f64 / RATE as f64;
    (((AHEAD - ahead) / block).max(0.) as usize, anew)
}
pub struct Device {
    out: Out,
    start: Instant,
    written: f64,
    pub fed: Instant,
}
impl Device {
    pub fn open() -> Option<Device> {
        Some(Device {
            out: Out::open()?,
            start: Instant::now(),
            written: 0.,
            fed: Instant::now(),
        })
    }
    /// makes what is due by the clock, so a write never waits long; false when the device does not take it any more
    pub fn feed(&mut self, mixer: &mut Mixer, seen: &Counts) -> bool {
        let gone = self.start.elapsed().as_secs_f64();
        let (n, anew) = due(self.written, gone);
        if anew {
            (self.start, self.written) = (Instant::now(), 0.);
        }
        let mut mix = [0f32; FRAMES * 2];
        for _ in 0..n {
            mixer.mix(&mut mix);
            let data: [i16; FRAMES * 2] = std::array::from_fn(|i| (mix[i] * 32767.) as i16);
            seen.blocks.fetch_add(1, Relaxed);
            seen.loud
                .fetch_add(data.iter().filter(|x| **x != 0).count() as u32, Relaxed);
            if !self.out.write(&data) {
                return false;
            }
            self.written += FRAMES as f64 / RATE as f64;
            self.fed = Instant::now();
        }
        self.fed.elapsed() < Duration::from_secs(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_more_is_made_than_four_blocks_ahead() {
        let block = FRAMES as f64 / RATE as f64;
        assert_eq!(due(0., 0.), (4, false));
        assert_eq!(due(4. * block, 0.), (0, false));
        assert_eq!(due(4. * block, 2.5 * block), (2, false));
        assert_eq!(due(block, 9.), (4, true));
    }
}
