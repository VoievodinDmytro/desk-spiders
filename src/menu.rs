// The menu as words and numbers: what stands in it and in what order. How it is shown is the business of win.rs and mac.rs.
use crate::{beast::SKINS, desk::WHO, keep::*, mind::{SELVES, status}, mode::{DANCES, MAY as CAN, NAMES}};
use std::sync::atomic::{AtomicI32, Ordering::Relaxed};
pub enum Item { /** a setting: a click changes it, and the menu stays open */ Set(u32, &'static str), /** an order: the menu closes after it; has it a tick */ Order(u32, &'static str, bool), /** words that cannot be chosen */ Head(&'static str), /** the same, already in the language of the menu */ Said(String), More(&'static str, Vec<Item>), Line }
use Item::*;
/// how the choice «the language of the system» is called
pub const SYSTEM: &str = if cfg!(target_os = "macos") { "Как в macOS" } else { "Как в Windows" };
fn row(first: u32, names: &[&'static str]) -> Vec<Item> { names.iter().zip(first..).map(|(n, i)| Set(i, n)).collect() }
pub fn tree() -> Vec<Item> {
    let mut how = vec![Set(39, "Живой: привыкает к тебе")]; if MODE.load(Relaxed) == 20 { how.extend([Said(status()), Order(4, "Забыть всё и начать жизнь заново", false)]); }
    how.extend([Line, More("Нрав", row(110, &SELVES))]); how.extend(row(80, &CAN)); how.extend([Line, Head("Только одно:")]);
    how.extend(NAMES.iter().zip(30..).skip(1).filter(|x| x.1 != 37).map(|(n, i)| Set(i, n))); how.push(More("Один танец или поза", row(100, &DANCES)));
    vec![Set(15, "Как настоящий паук"), Set(16, "Мультяшный: танцует и дурачится"), Line,
        More("Кто", row(40, &WHO)), More("Цвет", SKINS.iter().zip(50..).map(|(k, i)| Set(i, k.name)).collect()), More("Характер", how), Line,
        More("Размер", row(10, &["Маленький", "Средний", "Большой"])),
        More("Подложка", row(20, &["Только символы", "Символы с тонкой обводкой", "Тёмное тело", "Цветное тело", "Сама: на светлом с тёмным телом"])),
        More("Яркость", row(60, &["Ярче", "Обычная", "Темнее", "Совсем тусклая"])), More("Прозрачность", row(70, &["Нет", "Немного", "Наполовину", "Призрак"])),
        Set(19, "Бежит на клик (живой: на двойной)"), More("Эффекты", row(120, &["Собирается из букв при появлении", "Помехи от испуга", "След из букв на бегу"])),
        More("Язык", row(130, &[SYSTEM, "Русский", "Українська", "English"])), Order(2, "Спрятать", HIDE.load(Relaxed) == 1), Line, Order(3, "Выход", false)]
}
/// an order by its number; `sure` is asked only before it forgets everything
pub fn order(id: i32, sure: impl FnOnce() -> bool) { match id { 4 => if sure() { FORGET.store(1, Relaxed); }, 2 => { HIDE.fetch_xor(1, Relaxed); } 3 => QUIT.store(1, Relaxed), _ => {} } }
/// the question before it forgets: `ask` gets the text and the title. While it is asked, it is not asked again
pub fn sure(ask: impl FnOnce(&str, &str) -> bool) -> bool {
    static BUSY: AtomicI32 = AtomicI32::new(0); if BUSY.swap(1, Relaxed) == 1 { return false; }
    let k = KIND.load(Relaxed); let t = crate::mind::farewell(k == 1 || k == 2, OWN.load(Relaxed) == 1); let yes = ask(&t, crate::lang::pick("Точно?", "Точно?", "Are you sure?")); BUSY.store(0, Relaxed); yes
}
/// the spider of the icon: 32 x 32 points, blue first, from the upper row down
pub fn badge() -> [u8; 4096] {
    let mut px = [0u8; 32 * 32 * 4]; let seg = |x: f32, y: f32, a: (f32, f32), b: (f32, f32)| { let (dx, dy) = (b.0 - a.0, b.1 - a.1); let k = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0., 1.); (x - a.0 - dx * k).hypot(y - a.1 - dy * k) };
    for y in 0..32 { for x in 0..32 { let (u, v) = (x as f32 - 15.5, y as f32 - 15.5); let a = u.abs(); let mut d = 9f32; for (k, e) in [(-6f32, -13f32), (-3., -6.), (2., 4.), (6., 13.)] { d = d.min(seg(a, v, (3., -1.), (10., k * 1.4 - 1.))).min(seg(a, v, (10., k * 1.4 - 1.), (14.5, e))); }
        let c = if (u / 5.).hypot((v - 6.) / 6.5) < 1. { [120, 90, 100, 255] } else if (u / 4.2).hypot((v + 4.) / 4.) < 1. { [140, 160, 190, 255] } else { [40, 130, 255, ((1.7 - d).clamp(0., 1.) * 255.) as u8] }; px[(y * 32 + x) * 4..][..4].copy_from_slice(&c); } }
    px
}
#[cfg(test)] mod tests { use super::*;
    fn ids(items: &[Item], all: &mut Vec<u32>) { for i in items { match i { Set(id, _) | Order(id, ..) => all.push(*id), More(_, m) => ids(m, all), _ => {} } } }
    #[test] fn no_number_stands_twice_and_settings_begin_at_ten() { let mut all = vec![]; ids(&tree(), &mut all); let n = all.len(); all.sort(); all.dedup(); assert_eq!(all.len(), n); fn check(m: &[Item]) { for i in m { match i { Set(id, _) => assert!(*id >= 10), Order(id, ..) => assert!(*id < 10), More(_, m) => check(m), _ => {} } } } check(&tree()); }
    #[test] fn it_forgets_only_when_you_are_sure() { FORGET.store(0, Relaxed); order(4, || false); assert_eq!(FORGET.load(Relaxed), 0); order(4, || true); assert_eq!(FORGET.swap(0, Relaxed), 1); }
    #[test] fn it_is_not_asked_twice_at_once() { let mut inner = None; assert!(sure(|_, _| { inner = Some(sure(|_, _| true)); true })); assert_eq!(inner, Some(false)); assert!(!sure(|_, _| false)); }
}
