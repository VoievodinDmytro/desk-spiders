use crate::lang::{kept, of_id, LANG}; use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::Relaxed};
pub static KIND: AtomicI32 = AtomicI32::new(0); pub static SKIN: AtomicI32 = AtomicI32::new(0); pub static MAY: AtomicI32 = AtomicI32::new(15); pub static BENT: AtomicI32 = AtomicI32::new(0); pub static LIGHT: AtomicI32 = AtomicI32::new(100); pub static CLEAR: AtomicI32 = AtomicI32::new(100); pub static MODE: AtomicI32 = AtomicI32::new(20); pub static SIZE: AtomicI32 = AtomicI32::new(62); pub static BACK: AtomicI32 = AtomicI32::new(4); pub static CLICK: AtomicI32 = AtomicI32::new(1); pub static HIDE: AtomicI32 = AtomicI32::new(0); pub static QUIT: AtomicI32 = AtomicI32::new(0);
/// what it is at heart: 1 a real spider, 0 a cartoon
pub static JERKS: AtomicI32 = AtomicI32::new(1);
static KEPT: [&AtomicI32; 14] = [&KIND, &MODE, &SIZE, &BACK, &CLICK, &SKIN, &LIGHT, &CLEAR, &MAY, &BENT, &OWN, &NOISE, &JERKS, &LANG]; pub static NOISE: AtomicI32 = AtomicI32::new(1); pub static OWN: AtomicI32 = AtomicI32::new(0);
pub static FORGET: AtomicI32 = AtomicI32::new(0);
const SIZES: [i32; 3] = [42, 62, 90]; const LIGHTS: [i32; 4] = [140, 100, 65, 40]; const CLEARS: [i32; 4] = [100, 75, 50, 28];
/// a setting of the menu by its number: do it; is it on
pub fn act(id: u32) { let i = id as i32 % 10; match id {
    130..=133 => match of_id(id) { Some(l) => LANG.store(l, Relaxed), None => return }, 15 | 16 => { JERKS.store(16 - id as i32, Relaxed); if MODE.load(Relaxed) != 20 { MODE.store(20, Relaxed); } } 120..=122 => { NOISE.fetch_xor(1 << i, Relaxed); } 10..=12 => SIZE.store(SIZES[i as usize], Relaxed), 19 => { CLICK.fetch_xor(1, Relaxed); } 20..=24 => BACK.store(i, Relaxed), 39 => MODE.store(if MODE.load(Relaxed) == 20 { 4 } else { 20 }, Relaxed), 30..=38 => MODE.store(if MODE.load(Relaxed) != i { i } else { 20 }, Relaxed), 40..=44 => KIND.store(i, Relaxed), 50..=58 => SKIN.store(i, Relaxed), 60..=63 => LIGHT.store(LIGHTS[i as usize], Relaxed), 70..=73 => CLEAR.store(CLEARS[i as usize], Relaxed),
    80..=83 => { MAY.fetch_xor(1 << i, Relaxed); alive(); } 100..=108 => { let m = if i == 8 { 7 } else { 10 + i }; MODE.store(if MODE.load(Relaxed) != m { m } else { 20 }, Relaxed); } 110..=116 => { OWN.store(i, Relaxed); if i == 5 { JERKS.store(0, Relaxed); } MODE.store(20, Relaxed); } _ => return } if !TRIAL.load(Relaxed) { keep(); } }
/// temper is only for the living ones
fn alive() { MODE.store(20, Relaxed); }
pub fn on(id: u32) -> bool { let i = id as i32 % 10; let v = |a: &AtomicI32| a.load(Relaxed); match id { 130..=133 => of_id(id) == Some(v(&LANG)), 15 | 16 => v(&JERKS) == 16 - id as i32, 120..=122 => v(&NOISE) >> i & 1 == 1, 10..=12 => v(&SIZE) == SIZES[i as usize], 19 => v(&CLICK) == 1, 20..=24 => v(&BACK) == i, 39 => v(&MODE) == 20, 30..=38 => v(&MODE) == i, 40..=44 => v(&KIND) == i, 50..=58 => v(&SKIN) == i, 60..=63 => v(&LIGHT) == LIGHTS[i as usize], 70..=73 => v(&CLEAR) == CLEARS[i as usize], 80..=83 => v(&MAY) >> i & 1 == 1, 110..=116 => v(&OWN) == i, 100..=108 => v(&MODE) == if i == 8 { 7 } else { 10 + i }, _ => false } }
pub static TRIAL: AtomicBool = AtomicBool::new(false); pub fn state() -> String { format!("mode {} may {} bent {}", MODE.load(Relaxed), MAY.load(Relaxed), BENT.load(Relaxed)) }
/// every kind with every character is an animal of its own, with its own memory; which = kind * 7 + character
pub fn memory(which: usize) -> Option<std::path::PathBuf> { Some(crate::sys::file()?.with_file_name(memory_name(which))) }
fn memory_name(which: usize) -> String { let (kind, own) = (which / 7, which % 7); if own == 0 { format!("spiders-memory-{kind}.txt") } else { format!("spiders-memory-{kind}-{own}.txt") } }
// what was chosen last time
fn keep() { if let Some(f) = crate::sys::file() { let _ = std::fs::write(f, KEPT.iter().map(|k| k.load(Relaxed).to_string()).collect::<Vec<_>>().join(" ")); } }
pub fn recall() { let most = [(0, 4), (0, 20), (42, 90), (0, 4), (0, 1), (0, 8), (25, 140), (25, 100), (0, 15), (0, 4), (0, 6), (0, 7), (0, 1), (0, 3)]; if let Some(s) = crate::sys::file().and_then(|f| std::fs::read_to_string(f).ok()) { for (i, v) in s.split_whitespace().filter_map(|x| x.parse::<i32>().ok()).take(14).enumerate() { KEPT[i].store(v.clamp(most[i].0, most[i].1), Relaxed); } LANG.store(kept(LANG.load(Relaxed)), Relaxed); } }
#[cfg(test)] mod tests { use super::*;
    #[test] fn every_animal_has_a_file_of_its_own() { for (which, name) in [(0, "spiders-memory-0.txt"), (6, "spiders-memory-0-6.txt"), (7, "spiders-memory-1.txt"), (34, "spiders-memory-4-6.txt")] { assert_eq!(memory_name(which), name); } }
}
