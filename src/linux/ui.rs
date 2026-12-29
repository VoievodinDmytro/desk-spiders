// What has words: the letters (by Xft), the menu of the right button, the question and the settings window. What is drawn there and what a press does is in panel.rs and menu.rs.
use super::ffi::*;
use crate::{
    keep::QUIT,
    lang::{pick, tr},
    menu::{self, brief, sure, Item},
    panel::{self, Pen, Press, Tick, FONTS},
};
use std::{
    cell::RefCell,
    ffi::CString,
    sync::{atomic::Ordering::Relaxed, OnceLock},
    time::{Duration, Instant},
};

fn xft() -> &'static Xft {
    static ONE: OnceLock<Xft> = OnceLock::new();
    ONE.get_or_init(|| Xft::load().unwrap_or_else(|e| panic!("{e}")))
}

/// a buffer of blue-first points, the upper row first, and four letterings for it
pub struct Ink {
    px: Vec<u8>,
    w: i32,
    h: i32,
    fonts: [*mut Font; 4],
}
impl Ink {
    fn sized(w: i32, h: i32, k: f32) -> Ink {
        let x = x();
        let fonts = FONTS.map(|(size, weight)| {
            // a little smaller than the size asked: the usual monospace here is wider than Consolas
            let name = CString::new(format!(
                "monospace:pixelsize={}:weight={}:antialias=true:rgba=none",
                (size * k * 0.93).round(),
                if weight > 500 { 200 } else { 80 }
            ))
            .unwrap();
            let f = unsafe { (xft().XftFontOpenName)(x.d, x.screen, name.as_ptr()) };
            assert!(!f.is_null(), "no font for the words");
            f
        });
        Ink {
            px: vec![0; (w * h * 4) as usize],
            w,
            h,
            fonts,
        }
    }
    pub fn new(k: f32) -> Ink {
        let (w, h) = panel::size(k);
        Ink::sized(w, h, k)
    }
    fn tall(&self, font: usize) -> i32 {
        unsafe { (*self.fonts[font]).ascent + (*self.fonts[font]).descent }
    }
    /// the whole buffer, or a part of it, to a window of the usual visual
    fn put(&self, to: Id, gc: P, r: (i32, i32, i32, i32)) {
        let x = x();
        unsafe {
            let image = (x.l.XCreateImage)(
                x.d,
                (x.l.XDefaultVisual)(x.d, x.screen),
                (x.l.XDefaultDepth)(x.d, x.screen) as u32,
                2,
                0,
                self.px.as_ptr(),
                self.w as u32,
                self.h as u32,
                32,
                self.w * 4,
            );
            if image.is_null() {
                return;
            }
            let (l, t, r, b) = r;
            (x.l.XPutImage)(
                x.d,
                to,
                gc,
                image,
                l,
                t,
                l,
                t,
                (r - l) as u32,
                (b - t) as u32,
            );
            (x.l.XFree)(image as P);
        }
    }
}
impl Pen for Ink {
    fn px(&mut self) -> &mut [u8] {
        &mut self.px
    }
    fn long(&self, font: usize, s: &str) -> f32 {
        let mut e = Extents::default();
        unsafe {
            (xft().XftTextExtentsUtf8)(x().d, self.fonts[font], s.as_ptr(), s.len() as i32, &mut e)
        }
        e.x_off as f32
    }
    /// the words are drawn white on black apart, and that is how much of the colour each point takes
    fn write(&mut self, at_x: i32, at_y: i32, font: usize, c: [u8; 3], s: &str) {
        let x = x();
        let (w, h) = (self.long(font, s) as i32 + 4, self.tall(font));
        if s.is_empty() || w <= 4 || h <= 0 {
            return;
        }
        unsafe {
            let depth = (x.l.XDefaultDepth)(x.d, x.screen) as u32;
            let map = (x.l.XCreatePixmap)(x.d, x.root, w as u32, h as u32, depth);
            let gc = (x.l.XCreateGC)(x.d, map, 0, std::ptr::null_mut());
            (x.l.XSetForeground)(x.d, gc, 0);
            (x.l.XFillRectangle)(x.d, map, gc, 0, 0, w as u32, h as u32);
            let draw = (xft().XftDrawCreate)(x.d, map, (x.l.XDefaultVisual)(x.d, x.screen), 0);
            let white = Colour {
                pixel: 0xFF_FFFF,
                rgba: [0xFFFF; 4],
            };
            let ascent = (*self.fonts[font]).ascent;
            (xft().XftDrawStringUtf8)(
                draw,
                &white,
                self.fonts[font],
                0,
                ascent,
                s.as_ptr(),
                s.len() as i32,
            );
            let got = (x.l.XGetImage)(x.d, map, 0, 0, w as u32, h as u32, !0, 2);
            if !got.is_null() {
                let g = &*got;
                if g.bits_per_pixel == 32 {
                    for y in 0..h {
                        let line = g.data.add((y * g.bytes_per_line) as usize);
                        for i in 0..w {
                            let (a, b) = (at_x + i, at_y + y);
                            let much = *line.add(i as usize * 4 + 1) as u32;
                            if much == 0 || a < 0 || b < 0 || a >= self.w || b >= self.h {
                                continue;
                            }
                            let p = ((b * self.w + a) * 4) as usize;
                            for (k, v) in [c[2], c[1], c[0]].into_iter().enumerate() {
                                let was = self.px[p + k] as u32;
                                self.px[p + k] =
                                    ((was * (255 - much) + v as u32 * much) / 255) as u8;
                            }
                        }
                    }
                }
                // XDestroyImage is a macro: the data and the head are freed apart
                (x.l.XFree)(g.data as P);
                (x.l.XFree)(got as P);
            }
            (xft().XftDrawDestroy)(draw);
            (x.l.XFreeGC)(x.d, gc);
            (x.l.XFreePixmap)(x.d, map);
        }
    }
}
impl Drop for Ink {
    fn drop(&mut self) {
        for f in self.fonts {
            unsafe { (xft().XftFontClose)(x().d, f) }
        }
    }
}

fn dpi() -> u32 {
    let x = x();
    unsafe {
        let v = (x.l.XGetDefault)(x.d, c"Xft".as_ptr(), c"dpi".as_ptr());
        if v.is_null() {
            return 96;
        }
        std::ffi::CStr::from_ptr(v)
            .to_str()
            .ok()
            .and_then(|s| s.parse::<f32>().ok())
            .map_or(96, |d| d as u32)
    }
}
fn scale() -> f32 {
    panel::scale(dpi(), super::screen().1)
}

/// a window of the usual visual: managed by the window manager, or over everything for a menu
fn plain(at: (i32, i32), size: (i32, i32), over: bool, title: &str) -> (Id, P) {
    let x = x();
    unsafe {
        let a = Attributes {
            background_pixel: 0x12_1212,
            override_redirect: over as i32,
            // keys, buttons, enter and leave, motion, exposure, mapping
            event_mask: 1 | 1 << 2 | 1 << 3 | 1 << 4 | 1 << 5 | 1 << 6 | 1 << 15 | 1 << 17,
            ..Default::default()
        };
        let w = (x.l.XCreateWindow)(
            x.d,
            x.root,
            at.0,
            at.1,
            size.0 as u32,
            size.1 as u32,
            0,
            (x.l.XDefaultDepth)(x.d, x.screen),
            1,
            (x.l.XDefaultVisual)(x.d, x.screen),
            1 << 1 | 1 << 9 | 1 << 11,
            &a,
        );
        super::name(w, title);
        (w, (x.l.XCreateGC)(x.d, w, 0, std::ptr::null_mut()))
    }
}
fn close(w: Id, gc: P) {
    let x = x();
    unsafe {
        (x.l.XFreeGC)(x.d, gc);
        (x.l.XDestroyWindow)(x.d, w);
        (x.l.XFlush)(x.d);
    }
}

/// the menu: rows of words, some of them to press; also the question, with its words as dead rows
struct Menu {
    w: Id,
    gc: P,
    ink: Ink,
    rows: Vec<(String, u32)>,
    row: i32,
    size: (i32, i32),
    /// the row the keys are on
    over: i32,
    /// the row under the mouse in the question: there, as on Windows, the mouse does not move what Enter says
    hover: i32,
    asks: bool,
}
const EDGE: i32 = 6;
/// which row is under this place of the menu
fn row_at((x, y): (i32, i32), (w, h): (i32, i32), row: i32) -> Option<usize> {
    (x >= 0 && x < w && y >= EDGE && y < h - EDGE).then(|| ((y - EDGE) / row) as usize)
}
/// the next row that can be chosen, up or down, round and round; `live`: which of them can
fn step(live: &[bool], from: i32, down: bool) -> i32 {
    let n = live.len() as i32;
    let mut at = if from < 0 && !down { 0 } else { from };
    for _ in 0..n {
        at = (at + if down { 1 } else { -1 }).rem_euclid(n);
        if live[at as usize] {
            return at;
        }
    }
    from
}
impl Menu {
    fn new(at: (i32, i32), rows: Vec<(String, u32)>) -> Menu {
        let x = x();
        let k = (dpi() as f32 / 96.).max(1.);
        let probe = Ink::sized(1, 1, k);
        let row = probe.tall(1) + 10;
        let wide = rows.iter().map(|r| probe.long(1, &r.0) as i32).max();
        let size = (wide.unwrap_or(0) + 36, row * rows.len() as i32 + 2 * EDGE);
        let screen = super::desktop();
        let at = (
            at.0.min(screen.0 - size.0).max(0),
            at.1.min(screen.1 - size.1).max(0),
        );
        let (w, gc) = plain(at, size, true, "Spider menu");
        unsafe {
            (x.l.XMapRaised)(x.d, w);
            // presses, releases and motion, wherever the mouse is
            (x.l.XGrabPointer)(x.d, w, 0, 1 << 2 | 1 << 3 | 1 << 6, 1, 1, 0, 0, 0);
            // the keys too, while it is open, as a menu does everywhere
            (x.l.XGrabKeyboard)(x.d, w, 0, 1, 1, 0);
        }
        let mut m = Menu {
            w,
            gc,
            ink: Ink::sized(size.0, size.1, k),
            rows,
            row,
            size,
            over: -1,
            hover: -1,
            asks: false,
        };
        m.draw();
        m
    }
    fn draw(&mut self) {
        let (w, h) = self.size;
        for y in 0..h {
            for x in 0..w {
                let i = if y < EDGE { -1 } else { (y - EDGE) / self.row };
                let lit = i >= 0
                    && (i == self.over || i == self.hover)
                    && self.rows.get(i as usize).is_some_and(|r| r.1 > 0);
                let v = if x == 0 || y == 0 || x == w - 1 || y == h - 1 {
                    [90, 90, 90]
                } else if lit {
                    [90, 64, 48]
                } else {
                    [30, 30, 30]
                };
                self.ink.px[((y * w + x) * 4) as usize..][..3].copy_from_slice(&v);
            }
        }
        for (i, (s, id)) in self.rows.clone().iter().enumerate() {
            let y = EDGE + i as i32 * self.row + 5;
            let c = if *id > 0 { [235; 3] } else { [150; 3] };
            self.ink.write(18, y, 1, c, s);
        }
        self.ink.put(self.w, self.gc, (0, 0, w, h));
        unsafe { (x().l.XFlush)(x().d) };
    }
    /// Some: the menu is done, with the order that was chosen (0: none)
    fn event(&mut self, e: &Event) -> Option<u32> {
        let at = row_at(e.at(), self.size, self.row);
        match e.kind() {
            MOTION => {
                let live = at.filter(|i| self.rows.get(*i).is_some_and(|r| r.1 > 0));
                let to = live.map_or(-1, |i| i as i32);
                let was = (self.over, self.hover);
                if self.asks {
                    self.hover = to;
                } else if to >= 0 {
                    self.over = to;
                }
                if (self.over, self.hover) != was {
                    self.draw();
                }
                None
            }
            BUTTON_PRESS => match at {
                Some(i) => self.rows.get(i).map(|r| r.1).filter(|id| *id > 0),
                None => Some(0),
            },
            EXPOSE => {
                self.draw();
                None
            }
            KEY_PRESS => {
                let sym = unsafe { (x().l.XLookupKeysym)(e as *const Event as *mut Event, 0) };
                match sym {
                    // up, down
                    0xFF52 | 0xFF54 => {
                        let live: Vec<bool> = self.rows.iter().map(|r| r.1 > 0).collect();
                        self.over = step(&live, self.over, sym == 0xFF54);
                        self.draw();
                        None
                    }
                    // Enter, and that of the number keys; on no row it does nothing
                    0xFF0D | 0xFF8D => self
                        .rows
                        .get(self.over as usize)
                        .map(|r| r.1)
                        .filter(|id| *id > 0),
                    // Esc
                    0xFF1B => Some(0),
                    _ => None,
                }
            }
            _ => None,
        }
    }
    fn close(self) {
        unsafe {
            (x().l.XUngrabKeyboard)(x().d, 0);
            (x().l.XUngrabPointer)(x().d, 0);
        }
        close(self.w, self.gc);
    }
}

struct Panel {
    w: Id,
    gc: P,
    ink: Ink,
    k: f32,
    delete: Id,
    ticked: Instant,
}
impl Panel {
    fn new() -> Panel {
        let x = x();
        let k = scale();
        let size = panel::size(k);
        let screen = super::screen();
        let o = super::origin();
        let at = (
            o.0 + (screen.0 - size.0) / 2,
            o.1 + ((screen.1 - size.1) / 2 - 16).max(0),
        );
        let (w, gc) = plain(at, size, false, panel::title());
        unsafe {
            let mut delete = (x.l.XInternAtom)(x.d, c"WM_DELETE_WINDOW".as_ptr(), 0);
            (x.l.XSetWMProtocols)(x.d, w, &mut delete, 1);
            // XSizeHints: a place, the smallest and the biggest size
            let mut hints = [0i64; 16];
            let p = hints.as_mut_ptr() as *mut i32;
            *(hints.as_mut_ptr()) = 4 | 16 | 32;
            for (i, v) in [at.0, at.1, size.0, size.1, size.0, size.1, size.0, size.1]
                .into_iter()
                .enumerate()
            {
                *p.add(2 + i) = v;
            }
            (x.l.XSetWMNormalHints)(x.d, w, &mut hints);
            (x.l.XMapRaised)(x.d, w);
            panel::spoil();
            panel::opened();
            Panel {
                w,
                gc,
                ink: Ink::new(k),
                k,
                delete,
                ticked: Instant::now(),
            }
        }
    }
    fn draw(&mut self, only: Option<(i32, i32, i32, i32)>) {
        panel::draw(&mut self.ink, self.k);
        let (w, h) = panel::size(self.k);
        self.ink.put(self.w, self.gc, only.unwrap_or((0, 0, w, h)));
    }
}

#[derive(Default)]
struct Ui {
    menu: Option<Menu>,
    panel: Option<Panel>,
    pointed: bool,
    closed: Option<Instant>,
}
thread_local! { static UI: RefCell<Ui> = RefCell::default(); }

/// the menu of the right button
pub fn popup(at: (i32, i32)) {
    let rows = brief()
        .into_iter()
        .map(|i| match i {
            Item::Order(id, s, _) => (tr(s).to_string(), id),
            _ => (String::new(), 0),
        })
        .collect();
    UI.with(|u| {
        let mut u = u.borrow_mut();
        if let Some(m) = u.menu.take() {
            m.close();
        }
        u.menu = Some(Menu::new(at, rows));
    });
}
/// is a press meant for a window of ours with words, or has it just closed the menu
pub fn busy() -> bool {
    UI.with(|u| {
        let u = u.borrow();
        u.menu.is_some()
            || u.pointed
            || u.closed
                .is_some_and(|t| t.elapsed() < Duration::from_millis(250))
    })
}
pub fn open() {
    UI.with(|u| {
        let mut u = u.borrow_mut();
        match &u.panel {
            Some(p) => unsafe {
                (x().l.XMapRaised)(x().d, p.w);
            },
            None => u.panel = Some(Panel::new()),
        }
    });
}
fn shut() {
    UI.with(|u| {
        let mut u = u.borrow_mut();
        if let Some(p) = u.panel.take() {
            close(p.w, p.gc);
            panel::closed();
        }
        u.pointed = false;
    });
}
/// an order of the menu or of the settings window
fn order(id: u32) {
    if id == 1 {
        open();
    } else {
        menu::choose(id, ask);
    }
}
/// yes or no, and no is under the Enter key
fn ask(text: &str) -> bool {
    sure(text, |words, title| {
        let mut rows: Vec<(String, u32)> = vec![(title.to_string(), 0), (String::new(), 0)];
        rows.extend(words.lines().flat_map(|l| fold(l, 56)).map(|l| (l, 0)));
        rows.push((String::new(), 0));
        rows.push((pick("Ні", "No").to_string(), 2));
        rows.push((pick("Так", "Yes").to_string(), 1));
        let screen = super::screen();
        let origin = super::origin();
        let mut m = Menu::new(
            (origin.0 + screen.0 / 2 - 200, origin.1 + screen.1 / 3),
            rows,
        );
        // Enter means no, as on Windows
        m.asks = true;
        m.over = m
            .rows
            .iter()
            .position(|r| r.1 == 2)
            .map_or(-1, |i| i as i32);
        m.draw();
        let x = x();
        let mut e = Event::zero();
        let said = 'asked: loop {
            while unsafe { (x.l.XPending)(x.d) } > 0 {
                unsafe { (x.l.XNextEvent)(x.d, &mut e) };
                if e.window() == m.w {
                    if let Some(id) = m.event(&e) {
                        break 'asked id == 1;
                    }
                }
            }
            if QUIT.load(Relaxed) != 0 {
                break false;
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        m.close();
        UI.with(|u| u.borrow_mut().closed = Some(Instant::now()));
        said
    })
}
/// words put into lines no longer than so many letters
fn fold(s: &str, most: usize) -> Vec<String> {
    let mut all = vec![String::new()];
    for w in s.split_whitespace() {
        let last = all.last_mut().unwrap();
        if !last.is_empty() && last.chars().count() + 1 + w.chars().count() > most {
            all.push(w.to_string());
        } else {
            if !last.is_empty() {
                last.push(' ');
            }
            last.push_str(w);
        }
    }
    all
}

/// an event of the menu or of the settings window
pub fn event(e: &mut Event) {
    let x = x();
    let w = e.window();
    let chosen = UI.with(|u| {
        let mut u = u.borrow_mut();
        if u.menu.as_ref().is_some_and(|m| m.w == w) {
            let got = u.menu.as_mut().unwrap().event(e);
            if let Some(id) = got {
                u.menu.take().unwrap().close();
                u.closed = Some(Instant::now());
                return (id > 0).then_some(id);
            }
            return None;
        }
        if !u.panel.as_ref().is_some_and(|p| p.w == w) {
            return None;
        }
        match e.kind() {
            ENTER => u.pointed = true,
            LEAVE => u.pointed = false,
            _ => {}
        }
        let p = u.panel.as_mut().unwrap();
        let (a, b) = e.at();
        match e.kind() {
            // minimized, it is not in the way: the spider takes the right button again, as on Windows
            UNMAP | MAP => panel::OPEN.store(e.kind() == MAP, Relaxed),
            EXPOSE => {
                panel::spoil();
                p.draw(None);
            }
            MOTION => {
                let (over, anew) = panel::moved(a, b, p.k);
                // the hand or the usual arrow, made once: the server keeps every cursor it is asked for
                static CURSORS: OnceLock<[Id; 2]> = OnceLock::new();
                let c = CURSORS
                    .get_or_init(|| [60, 68].map(|n| unsafe { (x.l.XCreateFontCursor)(x.d, n) }));
                unsafe {
                    (x.l.XDefineCursor)(x.d, p.w, c[usize::from(!over)]);
                }
                if anew {
                    p.draw(None);
                }
            }
            LEAVE => {
                if panel::left() {
                    p.draw(None);
                }
            }
            BUTTON_PRESS if e.button() == 1 => {
                // X tells of single presses only: a second one close by and soon after is a double click
                static LAST: std::sync::Mutex<Option<(std::time::Instant, i32, i32)>> =
                    std::sync::Mutex::new(None);
                let mut last = LAST.lock().unwrap();
                let second = last.is_some_and(|(t, x, y)| {
                    t.elapsed().as_millis() < 400 && (a - x).abs() < 5 && (b - y).abs() < 5
                });
                *last = (!second).then(|| (std::time::Instant::now(), a, b));
                let got = if second {
                    panel::twice(a, b, p.k)
                } else {
                    panel::press(a, b, p.k)
                };
                p.draw(None);
                if let Press::Order(o) = got {
                    return Some(o);
                }
            }
            BUTTON_RELEASE if e.button() == 1 => {
                if panel::release() {
                    p.draw(None);
                }
            }
            KEY_PRESS => {
                if unsafe { (x.l.XLookupKeysym)(e, 0) } == 0xFF1B {
                    return Some(u32::MAX);
                }
            }
            CLIENT if e.long(56) == p.delete => return Some(u32::MAX),
            _ => {}
        }
        None
    });
    // outside of the borrow: an order may open a window or ask a question
    match chosen {
        Some(u32::MAX) => shut(),
        Some(id) => {
            order(id);
            UI.with(|u| {
                if let Some(p) = u.borrow_mut().panel.as_mut() {
                    p.draw(None);
                }
            });
        }
        None => {}
    }
}
/// the portrait and whatever changes by itself
pub fn tick() {
    UI.with(|u| {
        let mut u = u.borrow_mut();
        let Some(p) = u.panel.as_mut() else { return };
        if p.ticked.elapsed() < Duration::from_millis(90) {
            return;
        }
        p.ticked = Instant::now();
        match panel::tick() {
            Tick::Whole => p.draw(None),
            Tick::Portrait => {
                let r = panel::frame(p.k);
                p.draw(Some((r.l, r.t, r.r, r.b)));
            }
            Tick::Nothing => {}
        }
    });
}
pub fn gone() {
    shut();
    UI.with(|u| {
        if let Some(m) = u.borrow_mut().menu.take() {
            m.close();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_row_of_the_menu() {
        for (at, row) in [
            ((10, 6), Some(0)),
            ((10, 35), Some(1)),
            ((10, 3), None),
            ((-1, 20), None),
            ((10, 66), None),
        ] {
            assert_eq!(row_at(at, (100, 72), 20), row, "{at:?}");
        }
    }
    #[test]
    fn the_keys_step_over_dead_rows() {
        let live = [false, true, false, true];
        assert_eq!(step(&live, -1, true), 1);
        assert_eq!(step(&live, -1, false), 3);
        assert_eq!(step(&live, 1, true), 3);
        assert_eq!(step(&live, 3, true), 1);
        assert_eq!(step(&[false], -1, true), -1);
    }
    #[test]
    fn words_in_lines() {
        assert_eq!(fold("one two three", 7), ["one two", "three"]);
        assert_eq!(fold("", 7), [""]);
    }
}
