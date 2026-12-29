use crate::lang::{kept, of_id, LANG};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::Relaxed};
pub static KIND: AtomicI32 = AtomicI32::new(0);
pub static SKIN: AtomicI32 = AtomicI32::new(0);
pub static MAY: AtomicI32 = AtomicI32::new(15);
pub static BENT: AtomicI32 = AtomicI32::new(0);
pub static LIGHT: AtomicI32 = AtomicI32::new(100);
pub static CLEAR: AtomicI32 = AtomicI32::new(100);
pub static MODE: AtomicI32 = AtomicI32::new(ALIVE);
pub static SIZE: AtomicI32 = AtomicI32::new(SIZE_OF[0]);
pub static BACK: AtomicI32 = AtomicI32::new(ITSELF);
pub static CLICK: AtomicI32 = AtomicI32::new(1);
pub static HIDE: AtomicI32 = AtomicI32::new(0);
pub static QUIT: AtomicI32 = AtomicI32::new(0);
pub const ALIVE: i32 = 20;
/// behind the letters: it decides for itself
pub const ITSELF: i32 = 4;
/// what it is at heart: 1 a real spider, 0 a cartoon
pub static JERKS: AtomicI32 = AtomicI32::new(1);
/// every kind has its own size: SIZE is that of the kind OF, the others wait in BY
const SIZE_OF: [i32; 8] = [
    48, 52, 50, 38, 70, 32, 13, /* house::UNIT */
    10, /* pholcus::UNIT */
];
/// what a file written before these were saved had them at
const SIZE_BEFORE: [i32; 8] = [62, 42, 42, 50, 30, 56, 13, 10];
static BY: [AtomicI32; 8] = [
    AtomicI32::new(SIZE_OF[0]),
    AtomicI32::new(SIZE_OF[1]),
    AtomicI32::new(SIZE_OF[2]),
    AtomicI32::new(SIZE_OF[3]),
    AtomicI32::new(SIZE_OF[4]),
    AtomicI32::new(SIZE_OF[5]),
    AtomicI32::new(SIZE_OF[6]),
    AtomicI32::new(SIZE_OF[7]),
];
static OF: AtomicI32 = AtomicI32::new(0);
/// another kind has been chosen: its size is put away and the new one takes its own
pub fn sized() {
    let kind = KIND.load(Relaxed);
    // the house spider and the others have dances of their own: one asked of the other is dropped
    let (house, mode) = (kind == crate::house::KIND, MODE.load(Relaxed));
    if house && matches!(mode, 5..=8 | 10..=17 | 21..=23) || !house && mode >= 24 {
        MODE.store(ALIVE, Relaxed);
    }
    // the cellar spider only runs away, sleeps, walks about or whirls
    if kind == crate::pholcus::KIND && !matches!(MODE.load(Relaxed), 2 | 3 | 4 | 7 | ALIVE) {
        MODE.store(ALIVE, Relaxed);
    }
    let was = OF.swap(kind, Relaxed);
    if was != kind {
        BY[was as usize].store(SIZE.load(Relaxed), Relaxed);
        SIZE.store(BY[kind as usize].load(Relaxed), Relaxed);
    }
}
/// the letters: 0 as the size asks, 1 fine, 2 medium, 3 large; one for all the spiders
pub static LETTERS: AtomicI32 = AtomicI32::new(0);
/// what is saved, in its order in the file, and what may come back from there
static KEPT: [(&AtomicI32, fn(i32) -> i32); 18] = [
    (&KIND, |v| v.clamp(0, 7)),
    (&MODE, |v| if v <= 0 { ALIVE } else { v.min(LAST) }),
    (&SIZE, |v| v.clamp(10, 90)),
    (&BACK, |v| v.clamp(0, 4)),
    (&CLICK, |v| v.clamp(0, 1)),
    (&SKIN, |v| v.clamp(0, 8)),
    (&LIGHT, |v| v.clamp(25, 140)),
    (&CLEAR, |v| v.clamp(25, 100)),
    (&MAY, |v| v.clamp(0, 15)),
    (&BENT, |v| v.clamp(0, 4)),
    (&OWN, |v| v.clamp(0, 6)),
    (&NOISE, |v| v.clamp(0, 47)),
    (&JERKS, |v| v.clamp(0, 1)),
    (&LANG, kept),
    (&FLIES, |v| v.clamp(0, 1)),
    (&SOUND, |v| v.clamp(0, 2)),
    (&LOUD, |v| v.clamp(0, 100)),
    (&LETTERS, |v| v.clamp(0, 3)),
];
/// the last mode there is: the house spider dances in 24-26
const LAST: i32 = 26;
/// the sound: 0 off, 1 digital, 2 natural; and how loud
pub static SOUND: AtomicI32 = AtomicI32::new(0);
pub static LOUD: AtomicI32 = AtomicI32::new(60);
/// flies come by themselves
pub static FLIES: AtomicI32 = AtomicI32::new(1);
/// one was let out from the menu
pub static GIFT: AtomicI32 = AtomicI32::new(0);
/// the cobweb is to be torn
pub static TEAR: AtomicI32 = AtomicI32::new(0);
/// the effects in the bits 0-2; 8: no cobweb; from 16 on: how well the cobweb is seen
pub static NOISE: AtomicI32 = AtomicI32::new(3);
pub static OWN: AtomicI32 = AtomicI32::new(0);
pub static FORGET: AtomicI32 = AtomicI32::new(0);
const SIZES: [i32; 3] = [42, 62, 90];
const LIGHTS: [i32; 4] = [140, 100, 65, 40];
const CLEARS: [i32; 4] = [100, 75, 50, 28];
/// what a row of the menu does to its setting: puts one value of several; turns a bit over; puts a value and, chosen again, another
#[derive(Clone, Copy, PartialEq, Debug)]
enum How {
    Is(i32),
    Bit(i32),
    Or(i32, i32),
    /// the cobweb, seen so well: written in the upper bits of the effects
    Web(i32),
    NoWeb,
}
use How::*;
impl How {
    fn next(self, v: i32) -> i32 {
        match self {
            Is(n) => n,
            Bit(n) => v ^ 1 << n,
            Web(n) => v & 7 | n << 4,
            NoWeb => v | 8,
            Or(n, other) => {
                if v == n {
                    other
                } else {
                    n
                }
            }
        }
    }
    fn ticked(self, v: i32) -> bool {
        match self {
            Is(n) | Or(n, _) => v == n,
            Bit(n) => v >> n & 1 == 1,
            Web(n) => v & 8 == 0 && v >> 4 == n,
            NoWeb => v & 8 != 0,
        }
    }
}
/// the setting behind a number of the menu
fn setting(id: u32) -> Option<(&'static AtomicI32, How)> {
    let i = id as i32 % 10;
    Some(match id {
        10..=12 => (&SIZE, Is(SIZES[i as usize])),
        15 | 16 => (&JERKS, Is(16 - id as i32)),
        18 => (&FLIES, Bit(0)),
        19 => (&CLICK, Bit(0)),
        20..=24 => (&BACK, Is(i)),
        30..=38 => (&MODE, Or(i, ALIVE)),
        39 => (&MODE, Or(ALIVE, 4)),
        40..=47 => (&KIND, Is(i)),
        50..=58 => (&SKIN, Is(i)),
        60..=63 => (&LIGHT, Is(LIGHTS[i as usize])),
        70..=73 => (&CLEAR, Is(CLEARS[i as usize])),
        80..=83 => (&MAY, Bit(i)),
        100..=108 => (&MODE, Or(if i == 8 { 7 } else { 10 + i }, ALIVE)),
        110..=116 => (&OWN, Is(i)),
        160..=165 => (&MODE, Or(21 + i, ALIVE)),
        120..=122 => (&NOISE, Bit(i)),
        140..=142 => (&NOISE, Web(i)),
        143 => (&NOISE, NoWeb),
        150..=152 => (&SOUND, Is(i)),
        170..=173 => (&LETTERS, Is(i)),
        _ => (&LANG, Is(of_id(id)?)),
    })
}
/// what goes with a row: temper is only for the living ones, and a clown is never a real spider
fn also(id: u32) -> Vec<(&'static AtomicI32, i32)> {
    match id {
        115 => vec![(&JERKS, 0), (&MODE, ALIVE)],
        15 | 16 | 80..=83 | 110..=116 => vec![(&MODE, ALIVE)],
        _ => vec![],
    }
}
/// a setting of the menu by its number: do it; is it on
pub fn act(id: u32) {
    factory();
    turn(id);
    for (a, v) in also(id) {
        a.store(v, Relaxed);
    }
    keep();
}
/// as the settings window does it: nothing else changes with the one that is pressed
pub fn turn(id: u32) {
    factory();
    let Some((a, how)) = setting(id) else { return };
    a.store(how.next(a.load(Relaxed)), Relaxed);
    sized();
    keep();
}
pub fn on(id: u32) -> bool {
    setting(id).is_some_and(|(a, how)| how.ticked(a.load(Relaxed)))
}
pub static TRIAL: AtomicBool = AtomicBool::new(false);
#[cfg_attr(windows, allow(dead_code))]
pub fn state() -> String {
    format!(
        "mode {} may {} bent {}",
        MODE.load(Relaxed),
        MAY.load(Relaxed),
        BENT.load(Relaxed)
    )
}
/// what a first start has: the statics as they were born, taken before a file or a press can change them
/// the sizes a kind may have
fn ends(kind: i32) -> (i32, i32) {
    if kind == crate::house::KIND {
        crate::house::SIZES
    } else if kind == crate::pholcus::KIND {
        crate::pholcus::SIZES
    } else {
        (14, 90)
    }
}
/// what a first start has on the slider `i` of the window; the size is that of the chosen spider
pub fn fresh(i: usize) -> i32 {
    let (all, by) = factory();
    match i {
        0 => by[KIND.load(Relaxed) as usize],
        1 => all[6],
        2 => all[7],
        _ => all[16],
    }
}
fn factory() -> &'static ([i32; 18], [i32; 8]) {
    static FRESH: std::sync::OnceLock<([i32; 18], [i32; 8])> = std::sync::OnceLock::new();
    FRESH.get_or_init(|| {
        (
            std::array::from_fn(|i| KEPT[i].0.load(Relaxed)),
            std::array::from_fn(|i| BY[i].load(Relaxed)),
        )
    })
}
/// this spider's size and every setting but the language and which spider it is; memory is for "forget me"
pub fn reset(yes: impl FnOnce() -> bool) -> bool {
    let (all, by) = factory();
    if !yes() {
        return false;
    }
    for ((a, _), v) in KEPT.iter().zip(all) {
        if !std::ptr::eq(*a, &KIND) && !std::ptr::eq(*a, &LANG) {
            a.store(*v, Relaxed);
        }
    }
    SIZE.store(by[KIND.load(Relaxed) as usize], Relaxed);
    true
}
fn file(name: &str) -> Option<std::path::PathBuf> {
    Some(crate::sys::folder()?.join(name))
}
const SETTINGS: &str = "spiders.txt";
/// what is read for a file that is written; on Windows it may still lie beside the program, see place.rs
pub fn text(f: &std::path::Path) -> Option<String> {
    #[cfg(windows)]
    let f = &crate::sys::read_from(f);
    std::fs::read_to_string(f).ok()
}
/// every kind with every character is an animal of its own, with its own memory
pub fn memory(kind: usize, own: usize) -> Option<std::path::PathBuf> {
    file(&memory_name(kind, own))
}
fn memory_name(kind: usize, own: usize) -> String {
    if own == 0 {
        format!("spiders-memory-{kind}.txt")
    } else {
        format!("spiders-memory-{kind}-{own}.txt")
    }
}
/// every saved number as it is now
pub fn values() -> Vec<i32> {
    KEPT.iter().map(|k| k.0.load(Relaxed)).collect()
}
/// the file of settings: the numbers in the order of KEPT
fn line(values: impl Iterator<Item = i32>) -> String {
    values.map(|v| v.to_string()).collect::<Vec<_>>().join(" ")
}
/// the sizes of all the kinds are a second line, which older versions do not read
fn written() -> String {
    let now = OF.load(Relaxed) as usize;
    let sizes = BY
        .iter()
        .enumerate()
        .map(|(i, v)| if i == now { &SIZE } else { v }.load(Relaxed));
    format!("{}\nsizes {}", line(values().into_iter()), line(sizes))
}
/// a power cut in the middle of writing must not empty the file: the new one is written beside it, reaches the disk and only then takes its place
pub fn write(f: &std::path::Path, text: &str) {
    use std::io::Write;
    let mut new = f.as_os_str().to_owned();
    new.push(".new");
    let done = std::fs::File::create(&new)
        .and_then(|mut n| {
            n.write_all(text.as_bytes())?;
            n.sync_all()
        })
        .and_then(|_| std::fs::rename(&new, f));
    if done.is_err() {
        // somebody holds it, or the folder takes no new files
        let _ = std::fs::write(f, text);
    }
}
// what was chosen last time; a check writes nothing
pub fn keep() {
    if TRIAL.load(Relaxed) || cfg!(test) {
        return;
    }
    if let Some(f) = file(SETTINGS) {
        write(&f, &written());
    }
}
fn saved(s: &str) -> Vec<(&'static AtomicI32, i32)> {
    KEPT.iter()
        .zip(
            s.lines()
                .next()
                .unwrap_or("")
                .split_whitespace()
                .filter_map(|x| x.parse().ok()),
        )
        .map(|((a, fit), v)| (*a, fit(v)))
        .collect()
}
pub fn recall() {
    factory();
    if let Some(s) = file(SETTINGS).and_then(|f| text(&f)) {
        restore(&s);
    }
}
/// a file without the second line: the size in it is that of the kind in it, the others stay as they are
fn restore(s: &str) {
    factory(); /* somebody's file: what it does not name is what the program that wrote it had, not what a new start has now */
    NOISE.store(1, Relaxed);
    LETTERS.store(0, Relaxed);
    for (by, v) in BY.iter().zip(SIZE_BEFORE) {
        by.store(v, Relaxed);
    }
    for (a, v) in saved(s) {
        a.store(v, Relaxed);
    }
    OF.store(KIND.load(Relaxed), Relaxed);
    let (a, b) = ends(KIND.load(Relaxed));
    SIZE.store(SIZE.load(Relaxed).clamp(a, b), Relaxed);
    if let Some(sizes) = s.lines().find_map(|l| l.strip_prefix("sizes ")) {
        for (k, (by, v)) in BY
            .iter()
            .zip(
                sizes
                    .split_whitespace()
                    .filter_map(|x| x.parse::<i32>().ok()),
            )
            .enumerate()
        {
            let (a, b) = ends(k as i32);
            by.store(v.clamp(a, b), Relaxed);
        }
    }
}
#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::menu::{flat, tree, Item};
    #[test]
    fn every_animal_has_a_file_of_its_own() {
        for (kind, own, name) in [
            (0, 0, "spiders-memory-0.txt"),
            (0, 6, "spiders-memory-0-6.txt"),
            (1, 0, "spiders-memory-1.txt"),
            (4, 6, "spiders-memory-4-6.txt"),
        ] {
            assert_eq!(memory_name(kind, own), name);
        }
    }
    #[test]
    fn a_file_is_replaced_whole() {
        let name = format!("spiders-test-{}.txt", std::process::id());
        let f = std::env::temp_dir().join(name);
        write(&f, "1 2 3");
        write(&f, "4");
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "4");
        let mut new = f.clone().into_os_string();
        new.push(".new");
        assert!(!std::path::Path::new(&new).exists());
        let _ = std::fs::remove_file(&f);
    }
    #[test]
    fn what_a_row_does_to_its_setting() {
        for (how, was, next, ticked) in [
            (Is(4), 1, 4, false),
            (Is(4), 4, 4, true),
            (Bit(2), 1, 5, false),
            (Bit(2), 5, 1, true),
            (Or(7, 20), 20, 7, false),
            (Or(7, 20), 7, 20, true),
        ] {
            assert_eq!(
                (how.next(was), how.ticked(was)),
                (next, ticked),
                "{how:?} {was}"
            );
        }
    }
    #[test]
    fn the_setting_behind_a_row() {
        for (id, a, how) in [
            (12, &SIZE, Is(90)),
            (15, &JERKS, Is(1)),
            (16, &JERKS, Is(0)),
            (19, &CLICK, Bit(0)),
            (24, &BACK, Is(4)),
            (31, &MODE, Or(1, 20)),
            (39, &MODE, Or(20, 4)),
            (44, &KIND, Is(4)),
            (58, &SKIN, Is(8)),
            (60, &LIGHT, Is(140)),
            (73, &CLEAR, Is(28)),
            (82, &MAY, Bit(2)),
            (103, &MODE, Or(13, 20)),
            (108, &MODE, Or(7, 20)),
            (115, &OWN, Is(5)),
            (121, &NOISE, Bit(1)),
            (132, &LANG, Is(2)),
        ] {
            let (b, h) = setting(id).unwrap();
            assert!(std::ptr::eq(a, b), "{id}");
            assert_eq!(h, how, "{id}");
        }
        for id in [0, 4, 13, 17, 59, 117, 129, 131, 134] {
            assert!(setting(id).is_none(), "{id}");
        }
    }
    #[test]
    fn every_row_of_the_menu_has_a_setting() {
        for i in flat(tree()) {
            if let Item::Set(id, s) = i {
                assert!(setting(id).is_some(), "{id} {s}");
            }
        }
    }
    #[test]
    fn what_goes_with_a_row() {
        let at = |v: Vec<(&'static AtomicI32, i32)>| {
            v.into_iter()
                .map(|(a, v)| (a as *const _, v))
                .collect::<Vec<_>>()
        };
        for (id, goes) in [
            (15, vec![(&MODE, 20)]),
            (80, vec![(&MODE, 20)]),
            (110, vec![(&MODE, 20)]),
            (115, vec![(&JERKS, 0), (&MODE, 20)]),
            (40, vec![]),
            (31, vec![]),
        ] {
            assert_eq!(at(also(id)), at(goes), "{id}");
        }
    }
    /// spiders.txt as the version 0.2.0 wrote it has 14 numbers: nothing is reset, the newer ones stay as they are
    #[test]
    fn the_settings_of_0_2_0_are_read_as_they_were() {
        for (file, lang) in [
            ("3 13 90 2 0 8 65 50 7 4 6 5 0 2", 2),
            ("1 4 42 1 1 2 100 75 15 0 0 1 1 1", 0),
        ] {
            let read = saved(file);
            assert_eq!(read.len(), 14, "{file}");
            for (i, (word, (a, v))) in file.split(' ').zip(read).enumerate() {
                assert!(std::ptr::eq(a, KEPT[i].0), "{i}");
                let was: i32 = word.parse().unwrap();
                assert_eq!(v, if i == 13 { lang } else { was }, "{i}: {file}");
            }
        }
    }
    /// a file of 15 numbers says nothing of the sound: it stays off and at its volume
    #[test]
    fn a_file_without_the_sound_leaves_it_off() {
        let _alone = SETTINGS.lock().unwrap_or_else(|e| e.into_inner());
        let read = saved("4 20 90 4 1 2 100 75 15 0 3 1 1 3 1");
        assert_eq!(read.len(), 15);
        assert!(read
            .iter()
            .all(|(a, _)| !std::ptr::eq(*a, &SOUND) && !std::ptr::eq(*a, &LOUD)));
        assert_eq!(KEPT[15].0.load(Relaxed), 0);
    }
    /// the file as it is written now has 17 numbers; all of them come back
    #[test]
    fn the_settings_of_now_are_read_as_they_were() {
        for values in [
            [2, 20, 14, 4, 0, 3, 140, 25, 7, 0, 5, 43, 0, 3, 0, 2, 0, 0],
            [4, 18, 90, 0, 1, 8, 25, 100, 15, 4, 6, 8, 1, 0, 1, 1, 100, 3],
        ] {
            let read = saved(&line(values.into_iter()));
            assert_eq!(read.iter().map(|x| x.1).collect::<Vec<_>>(), values);
        }
    }
    /// every setting of the window and of the menu goes to the file and back, and no other number of the file moves with it
    #[test]
    fn every_setting_goes_to_the_file_and_back() {
        // 30 is the mode 0, which only the checks have
        let ids = (10..=199).filter(|id| *id != 30 && setting(*id).is_some());
        let mut seen = 0;
        for id in ids {
            let (a, how) = setting(id).unwrap();
            let slot = KEPT.iter().position(|k| std::ptr::eq(k.0, a)).unwrap();
            for was in [
                [0, 20, 42, 4, 1, 0, 100, 100, 15, 0, 0, 1, 1, 0, 1, 0, 60, 0],
                [4, 4, 90, 0, 0, 8, 25, 25, 0, 4, 6, 47, 0, 3, 0, 2, 0, 3],
            ] {
                let mut now = was;
                now[slot] = how.next(was[slot]);
                let read = saved(&line(now.into_iter()));
                let back: Vec<i32> = read.iter().map(|x| x.1).collect();
                assert_eq!(back, now, "{id}");
                if !matches!(how, Bit(_) | Or(..)) {
                    assert!(how.ticked(back[slot]), "{id}");
                } else {
                    assert_ne!(back[slot], was[slot], "{id}");
                }
            }
            seen += 1;
        }
        assert!(seen > 70, "{seen}");
    }
    /// the sliders: their ends are within what the file gives back
    #[test]
    fn the_ends_of_the_sliders_are_kept() {
        for (slot, ends) in [
            (2, [14, 90]),
            (6, [25, 140]),
            (7, [25, 100]),
            (16, [0, 100]),
        ] {
            for v in ends {
                assert_eq!((KEPT[slot].1)(v), v);
            }
        }
    }
    /// held by the tests that change the settings themselves
    pub(crate) static SETTINGS: std::sync::Mutex<()> = std::sync::Mutex::new(());
    #[test]
    fn reset_to_factory() {
        let _alone = SETTINGS.lock().unwrap();
        let by_size = || written().split_once("\nsizes ").unwrap().1.to_string();
        let (fresh, by) = factory();
        restore("3 12 33 1 0 5 65 50 2 3 4 17 0 2 0 2 15 2\nsizes 70 71 72 33 74 75 22 10");
        crate::mind::TRUST.store(54, Relaxed);
        crate::mind::AGE.store(200, Relaxed);
        for (i, v) in values().into_iter().enumerate() {
            if i != 0 && i != 13 {
                assert_ne!(v, fresh[i], "setting {i} was not spoiled");
            }
        }
        let spoiled = written();
        assert!(!reset(|| false));
        assert_eq!(written(), spoiled);
        assert!(reset(|| true));
        for (i, v) in values().into_iter().enumerate() {
            let want = match i {
                0 => 3,
                2 => by[3],
                13 => 2,
                _ => fresh[i],
            };
            assert_eq!(v, want, "setting {i}");
        }
        assert_eq!(by_size(), format!("70 71 72 {} 74 75 22 10", by[3]));
        assert_eq!(
            [
                crate::mind::TRUST.load(Relaxed),
                crate::mind::AGE.load(Relaxed),
                FORGET.load(Relaxed)
            ],
            [54, 200, 0]
        );
        // back to a first start for the other test
        KIND.store(0, Relaxed);
        OF.store(0, Relaxed);
        SIZE.store(by[0], Relaxed);
        LANG.store(fresh[13], Relaxed);
        BY.iter().zip(by).for_each(|(b, v)| b.store(*v, Relaxed));
    }
    #[test]
    fn one_slider_back() {
        let _alone = SETTINGS.lock().unwrap();
        factory();
        let sliders = [&SIZE, &LIGHT, &CLEAR, &LOUD];
        let all = || {
            (
                values(),
                BY.iter().map(|k| k.load(Relaxed)).collect::<Vec<_>>(),
            )
        };
        restore("4 20 33 1 0 5 65 50 2 3 4 17 0 2 0 2 15 2\nsizes 70 71 72 73 33 75");
        for (i, a) in sliders.iter().enumerate() {
            let before = all();
            a.store(fresh(i), Relaxed);
            let after = all();
            let at = [2, 6, 7, 16][i];
            assert_eq!(after.0[at], [70, 100, 100, 60][i], "slider {i}");
            assert_eq!(after.1, before.1);
            for k in 0..18 {
                if k != at {
                    assert_eq!(after.0[k], before.0[k], "slider {i} moved setting {k}");
                }
            }
        }
        reset(|| true);
    }
    #[test]
    fn letters_are_kept_last() {
        let _alone = SETTINGS.lock().unwrap();
        factory();
        let cells = |u: [f32; 3]| u.map(|u| crate::desk::cell(0, u));
        restore("1 20 42 4 1 2 100 75 15 0 3 1 1 2 0 2 15 3");
        assert_eq!(LETTERS.load(Relaxed), 3);
        assert_eq!(cells([30., 62., 90.]), [4, 4, 5]);
        restore("1 20 42 4 1 2 100 75 15 0 3 1 1 2 0 2 15");
        assert_eq!(LETTERS.load(Relaxed), 0);
        assert_eq!(cells([47., 48., 80.]), [3, 4, 5]);
        LETTERS.store(1, Relaxed);
        assert_eq!(cells([90.; 3]), [2; 3]);
        LETTERS.store(2, Relaxed);
        assert_eq!(cells([90.; 3]), [3; 3]);
        assert!(reset(|| true));
        assert_eq!(LETTERS.load(Relaxed), 0);
    }
    /// a file written before the cellar spider came, with seven sizes, and one that has all eight
    #[test]
    fn sizes_of_seven_and_of_eight_are_read() {
        let _alone = SETTINGS.lock().unwrap();
        factory();
        let at = |i: usize| BY[i].load(Relaxed);
        restore("7 20 90 4 1 0 100 100 15 0 0 0 1 0 1 0 60 0\nsizes 48 52 50 38 70 32 13");
        assert_eq!(
            (KIND.load(Relaxed), SIZE.load(Relaxed), at(6), at(7)),
            (7, 20, 13, 10)
        );
        restore("7 20 12 4 1 0 100 100 15 0 0 0 1 0 1 0 60 0\nsizes 48 52 50 38 70 32 13 99");
        assert_eq!((SIZE.load(Relaxed), at(7)), (12, 20));
        assert!(reset(|| true));
        KIND.store(0, Relaxed);
        OF.store(0, Relaxed);
        SIZE.store(SIZE_OF[0], Relaxed);
    }
    #[test]
    fn first_start_and_saved() {
        let _alone = SETTINGS.lock().unwrap();
        let at = |a: &AtomicI32| a.load(Relaxed);
        let by = || std::array::from_fn::<i32, 8, _>(|i| BY[i].load(Relaxed));
        let (fresh, sizes) = factory();
        assert_eq!(
            [fresh[2], fresh[11], fresh[12], fresh[15]],
            [48, 3, 1, 0],
            "size, assembling and fright without trail, like a real one, silent"
        );
        assert_eq!(*sizes, SIZE_OF);
        let now = || [at(&SIZE), at(&NOISE), at(&SOUND), at(&JERKS)];
        restore("0 20 62 4 1 2 100 75 15 0 0 1");
        assert_eq!(now(), [62, 1, 0, 1]);
        assert_eq!(by(), SIZE_BEFORE);
        restore("0 20 90 4 1 2 100 75 15 0 0 5 0 2 0 2 15\nsizes 90 20 21 22 23 24");
        assert_eq!(now(), [90, 5, 2, 0]);
        assert_eq!(by(), [90, 20, 21, 22, 23, 24, 13, 10]);
        assert!(reset(|| true));
        assert_eq!(now(), [48, 3, 0, 1]);
        // back to a first start for the other tests
        // a file with six sizes leaves the seventh alone; the house spider has its own ends
        restore("5 20 56 4 1 2 100 75 15 0 3 1 1 3 1 2 35\nsizes 61 41 41 51 31 55");
        assert_eq!([at(&KIND), at(&BY[5]), at(&BY[6])], [5, 55, 13]);
        restore("6 20 12 4 1 2 100 75 15 0 3 1 1 3 1 2 35\nsizes 61 41 41 51 31 55 90");
        assert_eq!([at(&KIND), at(&SIZE), at(&BY[6])], [6, 12, 30]);
        assert!(reset(|| true));
        LANG.store(fresh[13], Relaxed);
        BY.iter().zip(sizes).for_each(|(b, v)| b.store(*v, Relaxed));
    }
    #[test]
    fn every_kind_has_its_own_size() {
        let _alone = SETTINGS.lock().unwrap();
        let fresh = || {
            (KIND.store(0, Relaxed), OF.store(0, Relaxed));
            SIZE.store(SIZE_OF[0], Relaxed);
            BY.iter()
                .zip(SIZE_OF)
                .for_each(|(b, v)| b.store(v, Relaxed));
        };
        let sizes = || written().split_once("\nsizes ").unwrap().1.to_string();
        // the files of before: 14 and 15 numbers, the size is that of the kind in the file
        for old in [
            "3 20 90 4 1 0 100 100 15 0 0 1 1 2",
            "3 20 90 4 1 0 100 100 15 0 0 1 1 2 1",
        ] {
            fresh();
            restore(old);
            sized();
            assert_eq!(
                (SIZE.load(Relaxed), sizes()),
                (90, "62 42 42 90 30 56 13 10".into())
            );
        }
        // the file of now, with more numbers in the first line too, there and back
        for text in [
            "3 20 90 4 1 0 100 100 15 0 0 1 1 2 1\nsizes 20 21 22 23 24",
            "3 20 90 4 1 0 100 100 15 0 0 1 1 2 1 1 60\nsizes 20 21 22 23 24",
        ] {
            fresh();
            restore(text);
            assert_eq!(
                (SIZE.load(Relaxed), sizes()),
                (90, "20 21 22 90 24 56 13 10".into())
            );
            let again = written();
            fresh();
            restore(&again);
            assert_eq!(written(), again);
        }
        // the kinds in turn, each with a size of its own, and only the one chosen changes
        fresh();
        for (kind, size) in SIZE_OF.into_iter().enumerate() {
            turn(40 + kind as u32);
            assert_eq!(SIZE.load(Relaxed), size, "{kind}");
            SIZE.store(70 + kind as i32, Relaxed);
        }
        for round in 0..3 {
            for kind in 0..8 {
                act(40 + kind);
                assert_eq!(SIZE.load(Relaxed), 70 + kind as i32, "{round} {kind}");
            }
        }
        // the files above had the sound in them: the other tests expect it as at a first start
        SOUND.store(0, Relaxed);
        LOUD.store(60, Relaxed);
        act(42);
        act(12);
        act(40);
        assert_eq!(sizes(), "70 71 90 73 74 75 76 77");
        fresh();
    }
    #[test]
    fn what_is_saved_comes_back_within_its_limits() {
        let read = |s| saved(s).into_iter().map(|x| x.1).collect::<Vec<_>>();
        for (s, now) in [
            (
                "4 13 62 2 0 8 65 50 7 4 6 5 0 2",
                &[4, 13, 62, 2, 0, 8, 65, 50, 7, 4, 6, 5, 0, 2][..],
            ),
            (
                "9 99 999 9 9 99 999 999 99 9 9 99 9 1 9",
                &[7, 26, 90, 4, 1, 8, 140, 100, 15, 4, 6, 47, 1, 0, 1],
            ),
            (
                "-1 0 -1 -1 -1 -1 -1 -1 -1 -1 -1 -1 -1 -1 5 5",
                &[0, 20, 10, 0, 0, 0, 25, 25, 0, 0, 0, 0, 0, 0, 1, 2],
            ),
            ("1 2", &[1, 2]),
            ("", &[]),
        ] {
            assert_eq!(read(s), now, "{s}");
        }
    }
}
