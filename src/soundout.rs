// Sound out: a thread that owns the mixer and the device. What it is told comes from audio.rs; the device is of the system: winmm here on Windows, linux/sound.rs on Linux.
use crate::audio::{obey, Cmd, Counts};
#[cfg(target_os = "linux")]
use crate::linux::sound::Device;
use crate::sound::*;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};
#[cfg(windows)]
use winmm::Device;

#[cfg(windows)]
mod winmm {
    use crate::audio::Counts;
    use crate::sound::*;
    use std::ffi::c_void;
    use std::sync::atomic::Ordering::Relaxed;
    use std::time::{Duration, Instant};

    type H = *mut c_void;
    #[repr(C)]
    struct Format {
        tag: u16,
        channels: u16,
        rate: u32,
        bytes: u32,
        align: u16,
        bits: u16,
        extra: u16,
    }
    #[repr(C)]
    struct Header {
        data: *mut i16,
        length: u32,
        recorded: u32,
        user: usize,
        flags: u32,
        loops: u32,
        next: *mut c_void,
        reserved: usize,
    }
    #[link(name = "winmm")]
    extern "system" {
        fn waveOutOpen(
            out: *mut H,
            device: u32,
            format: *const Format,
            callback: usize,
            instance: usize,
            flags: u32,
        ) -> u32;
        fn waveOutPrepareHeader(out: H, header: *mut Header, size: u32) -> u32;
        fn waveOutUnprepareHeader(out: H, header: *mut Header, size: u32) -> u32;
        fn waveOutWrite(out: H, header: *mut Header, size: u32) -> u32;
        fn waveOutReset(out: H) -> u32;
        fn waveOutClose(out: H) -> u32;
    }

    const FRAMES: usize = 1024;
    const BUFFERS: usize = 4;
    const HEAD: u32 = std::mem::size_of::<Header>() as u32;

    pub struct Device {
        h: H,
        heads: Vec<Box<Header>>,
        data: Vec<Vec<i16>>,
        pub fed: Instant,
    }
    impl Device {
        pub fn open() -> Option<Device> {
            let f = Format {
                tag: 1,
                channels: 2,
                rate: RATE as u32,
                bytes: RATE as u32 * 4,
                align: 4,
                bits: 16,
                extra: 0,
            };
            let mut h: H = std::ptr::null_mut();
            if unsafe {
                waveOutOpen(
                    &mut h,
                    u32::MAX, /* whatever is the default now */
                    &f,
                    0,
                    0,
                    0,
                )
            } != 0
            {
                return None;
            }
            let mut d = Device {
                h,
                heads: vec![],
                data: (0..BUFFERS).map(|_| vec![0i16; FRAMES * 2]).collect(),
                fed: Instant::now(),
            };
            for i in 0..BUFFERS {
                let mut head = Box::new(Header {
                    data: d.data[i].as_mut_ptr(),
                    length: (FRAMES * 4) as u32,
                    recorded: 0,
                    user: 0,
                    flags: 0,
                    loops: 0,
                    next: std::ptr::null_mut(),
                    reserved: 0,
                });
                if unsafe { waveOutPrepareHeader(h, &mut *head, HEAD) } != 0 {
                    return None;
                }
                head.flags |= 1; // done, that is free
                d.heads.push(head);
            }
            Some(d)
        }
        /// fills what has been played; false when the device does not take it any more
        pub fn feed(&mut self, mixer: &mut Mixer, seen: &Counts) -> bool {
            let mut mix = [0f32; FRAMES * 2];
            for i in 0..BUFFERS {
                let flags = unsafe { std::ptr::read_volatile(&self.heads[i].flags) };
                if flags & 1 == 0 {
                    continue;
                }
                mixer.mix(&mut mix);
                for (to, x) in self.data[i].iter_mut().zip(mix) {
                    *to = (x * 32767.) as i16;
                }
                seen.blocks.fetch_add(1, Relaxed);
                seen.loud.fetch_add(
                    self.data[i].iter().filter(|x| **x != 0).count() as u32,
                    Relaxed,
                );
                self.heads[i].flags &= !1;
                if unsafe { waveOutWrite(self.h, &mut *self.heads[i], HEAD) } != 0 {
                    return false;
                }
                self.fed = Instant::now();
            }
            self.fed.elapsed() < Duration::from_secs(1) // a device pulled out may simply stop returning buffers
        }
    }
    impl Drop for Device {
        fn drop(&mut self) {
            unsafe {
                waveOutReset(self.h);
                for head in &mut self.heads {
                    waveOutUnprepareHeader(self.h, &mut **head, HEAD);
                }
                if waveOutClose(self.h) != 0 {
                    // a driver that will not let go may still read the memory: better lose it than free it
                    std::mem::forget(std::mem::take(&mut self.data));
                    std::mem::forget(std::mem::take(&mut self.heads));
                }
            }
        }
    }
}

/// the thread that owns the mixer and the device; sleeps on the channel while there is nothing to play.
/// When the sender is dropped it fades out, closes the device and ends
pub struct Player {
    to: mpsc::Sender<Cmd>,
    thread: Option<std::thread::JoinHandle<()>>,
    pub seen: Arc<Counts>,
}
impl Player {
    pub fn new(style: Style, volume: f32) -> Player {
        let (to, from) = mpsc::channel::<Cmd>();
        let seen = Arc::new(Counts::default());
        let count = seen.clone();
        let thread = std::thread::Builder::new()
            .name("sound".into())
            .spawn(move || {
                let mut mixer = Mixer::new(style, volume);
                let mut device: Option<Device> = None;
                let mut quiet = Instant::now();
                let mut not_before = Instant::now();
                let mut level = volume;
                loop {
                    let mut gone = false;
                    let first = if device.is_none() && !mixer.busy() {
                        match from.recv() {
                            Ok(c) => Some(c),
                            Err(_) => return,
                        }
                    } else {
                        match from.recv_timeout(Duration::from_millis(8)) {
                            Ok(c) => Some(c),
                            Err(mpsc::RecvTimeoutError::Timeout) => None,
                            Err(_) => {
                                gone = true;
                                None
                            }
                        }
                    };
                    for c in first.into_iter().chain(from.try_iter()) {
                        if let Cmd::Volume(v) = c {
                            level = v;
                        }
                        obey(&mut mixer, c);
                    }
                    if gone {
                        if let Some(d) = &mut device {
                            // down to nought, then what is in the buffers plays out
                            mixer.volume(0.);
                            let t = Instant::now();
                            while t.elapsed() < Duration::from_millis(220)
                                && d.feed(&mut mixer, &count)
                            {
                                std::thread::sleep(Duration::from_millis(8));
                            }
                            std::thread::sleep(Duration::from_millis(100));
                            count.closed.fetch_add(1, Relaxed);
                        }
                        return;
                    }
                    if mixer.busy() {
                        quiet = Instant::now();
                    }
                    if device.is_none() && mixer.busy() {
                        if Instant::now() >= not_before {
                            device = Device::open();
                        }
                        match &mut device {
                            Some(d) => {
                                d.fed = Instant::now();
                                count.opened.fetch_add(1, Relaxed);
                            }
                            None => {
                                if Instant::now() >= not_before {
                                    count.failed.fetch_add(1, Relaxed);
                                    not_before = Instant::now() + Duration::from_secs(3);
                                }
                                mixer = Mixer::new(style, level);
                            } // no device: what was to sound is dropped
                        }
                    }
                    if let Some(d) = &mut device {
                        let alive = d.feed(&mut mixer, &count);
                        if !alive {
                            count.failed.fetch_add(1, Relaxed);
                            not_before = Instant::now() + Duration::from_secs(3);
                        }
                        if !alive || quiet.elapsed() > Duration::from_millis(1500) {
                            device = None;
                            count.closed.fetch_add(1, Relaxed);
                        }
                    }
                }
            })
            .ok();
        Player { to, thread, seen }
    }
    pub fn send(&self, c: Cmd) {
        let _ = self.to.send(c);
    }
    /// for the end of the program: waits for the fade out, or the process would cut it off with a click
    pub fn end(self) {
        let Player { to, thread, .. } = self;
        drop(to);
        if let Some(t) = thread {
            let _ = t.join();
        }
    }
}
