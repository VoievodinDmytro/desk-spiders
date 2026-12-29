use crate::{
    beast::SKINS,
    desk::WHO,
    keep::*,
    lang::{id_of, LANGS},
    mind::{status, SELVES},
    mode::{DANCES, MAY as CAN, NAMES},
};
use std::sync::atomic::{AtomicI32, Ordering::Relaxed};
// the long menu is shown on a Mac; on Windows only its short one and the settings window
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub enum Item {
    Set(u32, &'static str),
    Order(u32, &'static str, bool),
    Head(&'static str),
    Said(String),
    More(&'static str, Vec<Item>),
    Line,
}
use Item::*;
/// ids from FIRST on are settings; below are orders, after which the menu closes
const FIRST: u32 = 10;
pub fn is_setting(id: u32) -> bool {
    id >= FIRST
}
fn row(first: u32, names: &[&'static str]) -> Vec<Item> {
    names.iter().zip(first..).map(|(n, i)| Set(i, n)).collect()
}
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn tree() -> Vec<Item> {
    let mut how = vec![Set(39, "Alive: gets used to you")];
    if MODE.load(Relaxed) == ALIVE {
        how.extend([
            Said(status()),
            Order(4, "Forget everything and begin a new life", false),
        ]);
    }
    how.extend([Line, More("Temper", row(110, &SELVES))]);
    // the two small ones have none of these dances: see sized() in keep.rs
    let kind = KIND.load(Relaxed);
    let house = kind == crate::house::KIND;
    let thin = kind == crate::pholcus::KIND;
    how.extend(row(80, &CAN));
    if house || thin {
        how.retain(|i| !matches!(i, Set(82, _)));
    }
    how.extend([Line, Head("One thing only:")]);
    how.extend(
        NAMES
            .iter()
            .zip(30..)
            .skip(1)
            .filter(|x| x.1 != 37)
            .filter(|x| !house || x.1 <= 34)
            .filter(|x| !thin || matches!(x.1, 32..=34))
            .map(|(n, i)| Set(i, n)),
    );
    let mut dances = row(100, &DANCES);
    if KIND.load(Relaxed) == 2 {
        // figures and the microwave of the common ones, and her own; the harp needs a cobweb
        let real = JERKS.load(Relaxed) == 1;
        dances = if real {
            vec![]
        } else {
            vec![
                Set(100, DANCES[0]),
                Set(103, DANCES[3]),
                Set(160, "Yo-yo on the thread"),
                Set(161, "Swing"),
            ]
        };
        if crate::sys::GUESTS && NOISE.load(Relaxed) & 8 == 0 {
            dances.push(Set(
                162,
                if real {
                    "Plucks the silk"
                } else {
                    "Harp on the cobweb"
                },
            ));
        }
    }
    if house || thin {
        dances = vec![];
    }
    if !dances.is_empty() {
        how.push(More("One dance or pose", dances));
    }
    // a fly is for a living one that is on the screen
    let fly = (crate::sys::GUESTS && MODE.load(Relaxed) == ALIVE && HIDE.load(Relaxed) == 0)
        .then_some(Order(5, "Let out a fly", false));
    let mut all = vec![
        Set(15, "Like a real spider"),
        Set(16, "Cartoon: dances and plays the fool"),
        Line,
        More("Who", row(40, &WHO)),
        More(
            "Colour",
            SKINS
                .iter()
                .zip(50..)
                .map(|(k, i)| Set(i, k.name))
                .collect(),
        ),
        More("Character", how),
        Line,
        More("Size", row(10, &["Small", "Medium", "Big"])),
        More(
            "Behind the letters",
            row(
                20,
                &[
                    "Nothing",
                    "A thin outline",
                    "A dark body",
                    "A coloured body",
                    crate::sys::BY_ITSELF,
                ],
            ),
        ),
        More(
            "Brightness",
            row(60, &["Brighter", "Usual", "Darker", "Very dim"]),
        ),
        More(
            "Transparency",
            row(70, &["None", "A little", "Half", "Ghost"]),
        ),
        Set(19, "Runs to a click (alive: to a double one)"),
        More(
            "Effects",
            row(
                120,
                &[
                    "Comes together out of letters",
                    "Glitches when frightened",
                    "A trail of letters when it runs",
                ],
            ),
        ),
        More(
            "Language",
            [(0, crate::sys::SYSTEM)]
                .into_iter()
                .chain(LANGS)
                .map(|(l, s)| Set(id_of(l), s))
                .collect(),
        ),
        Order(2, "Hide", HIDE.load(Relaxed) == 1),
        Line,
        Order(3, "Quit", false),
    ];
    if let Some(fly) = fly {
        all.insert(all.len() - 3, fly);
    }
    all
}
/// the short menu of Windows: the rest is in the settings window
#[cfg(any(windows, target_os = "linux", test))]
pub fn brief() -> Vec<Item> {
    let hidden = HIDE.load(Relaxed) == 1;
    let mut all = vec![Order(1, "Settings…", false)];
    if MODE.load(Relaxed) == ALIVE && !hidden {
        all.push(Order(5, "Let out a fly", false));
    }
    all.push(Order(2, if hidden { "Show" } else { "Hide" }, false));
    all.extend([Line, Order(3, "Quit", false)]);
    all
}
#[derive(PartialEq, Debug)]
enum Choice {
    Setting(u32),
    Forget,
    Reset,
    Fly,
    Tear,
    Hide,
    Quit,
    Nothing,
}
fn chosen(id: u32) -> Choice {
    match id {
        2 => Choice::Hide,
        3 => Choice::Quit,
        4 => Choice::Forget,
        5 => Choice::Fly,
        6 => Choice::Tear,
        7 => Choice::Reset,
        id if is_setting(id) => Choice::Setting(id),
        _ => Choice::Nothing,
    }
}
pub fn choose(id: u32, sure: impl FnOnce(&str) -> bool) {
    match chosen(id) {
        Choice::Setting(id) => act(id),
        Choice::Forget => {
            if sure(&parting()) {
                FORGET.store(1, Relaxed);
            }
        }
        Choice::Reset => {
            if reset(|| sure(&reset_words())) {
                keep();
            }
        }
        Choice::Fly => GIFT.store(1, Relaxed),
        Choice::Tear => TEAR.store(1, Relaxed),
        Choice::Hide => {
            HIDE.fetch_xor(1, Relaxed);
        }
        Choice::Quit => QUIT.store(1, Relaxed),
        Choice::Nothing => {}
    }
}
pub fn doubt() -> &'static str {
    crate::lang::pick("Точно?", "Are you sure?")
}
/// the kind by its full name, for the questions
fn named(kind: usize) -> &'static str {
    use crate::lang::pick;
    [
        pick("тарантул", "tarantula"),
        pick("чорна вдова", "black widow"),
        pick("вдова на нитці", "widow on a thread"),
        pick("косарик", "harvestman"),
        pick("скакун", "jumping spider"),
        pick("мисливець", "huntsman"),
        pick("домовик", "house spider"),
        pick("фолькус", "cellar spider"),
    ][kind]
}
/// what is asked before it forgets: whom, and then the farewell
pub fn parting() -> String {
    let k = KIND.load(Relaxed);
    let mut c = named(k as usize).chars();
    let who: String = c
        .next()
        .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
        .unwrap_or_default();
    let farewell = crate::mind::farewell(k == 1 || k == 2, OWN.load(Relaxed) == 1);
    format!("{who}\n\n{farewell}")
}
fn reset_words() -> String {
    let who = named(KIND.load(Relaxed) as usize);
    if crate::lang::speaks_ukrainian() {
        format!("Скинути налаштування павука?\n\nЗараз вибрано павука: {who}. Заводський розмір повернеться лише в нього.\nВ усіх павуків одразу: вигляд, вдача, танець, павутина, мухи, клацання, звук та решта.\n\nПам'ять, довіра й мова залишаться.")
    } else {
        format!("Reset the spider's settings?\n\nThe chosen spider: {who}. Only this one gets its factory size back.\nAll the spiders at once: look, character, dance, cobweb, flies, clicks, sound and the rest.\n\nMemory, trust and the language stay.")
    }
}
/// yes or no to a question, and while it is asked it is not asked again
pub fn sure(text: &str, ask: impl FnOnce(&str, &str) -> bool) -> bool {
    static BUSY: AtomicI32 = AtomicI32::new(0);
    if BUSY.swap(1, Relaxed) == 1 {
        return false;
    }
    let yes = ask(text, doubt());
    BUSY.store(0, Relaxed);
    yes
}
#[cfg_attr(windows, allow(dead_code))]
pub fn badge() -> [u8; 4096] {
    let mut px = [0u8; 32 * 32 * 4];
    let seg = |x: f32, y: f32, a: (f32, f32), b: (f32, f32)| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let k = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0., 1.);
        (x - a.0 - dx * k).hypot(y - a.1 - dy * k)
    };
    for y in 0..32 {
        for x in 0..32 {
            let (u, v) = (x as f32 - 15.5, y as f32 - 15.5);
            let a = u.abs();
            let mut d = 9f32;
            for (k, e) in [(-6f32, -13f32), (-3., -6.), (2., 4.), (6., 13.)] {
                d = d.min(seg(a, v, (3., -1.), (10., k * 1.4 - 1.))).min(seg(
                    a,
                    v,
                    (10., k * 1.4 - 1.),
                    (14.5, e),
                ));
            }
            let c = if (u / 5.).hypot((v - 6.) / 6.5) < 1. {
                [120, 90, 100, 255]
            } else if (u / 4.2).hypot((v + 4.) / 4.) < 1. {
                [140, 160, 190, 255]
            } else {
                [40, 130, 255, ((1.7 - d).clamp(0., 1.) * 255.) as u8]
            };
            px[(y * 32 + x) * 4..][..4].copy_from_slice(&c);
        }
    }
    px
}
/// all the rows without the submenus; the name of a submenu is a head
#[cfg(test)]
pub fn flat(m: Vec<Item>) -> Vec<Item> {
    m.into_iter()
        .flat_map(|i| match i {
            More(s, inner) => std::iter::once(Head(s)).chain(flat(inner)).collect(),
            i => vec![i],
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_number_stands_twice_and_settings_begin_at_ten() {
        let mut all = vec![];
        for i in flat(tree()) {
            match i {
                Set(id, _) => {
                    assert!(is_setting(id));
                    all.push(id);
                }
                Order(id, ..) => {
                    assert!(!is_setting(id));
                    all.push(id);
                }
                _ => {}
            }
        }
        let n = all.len();
        all.sort();
        all.dedup();
        assert_eq!(all.len(), n);
    }
    #[test]
    fn no_dances_for_those_who_have_none() {
        let _alone = crate::keep::tests::SETTINGS.lock().unwrap();
        let was = KIND.load(Relaxed);
        for (kind, one) in [
            (0, vec![31, 32, 33, 34, 35, 36, 38]),
            (crate::house::KIND, vec![31, 32, 33, 34]),
            (crate::pholcus::KIND, vec![32, 33, 34]),
        ] {
            KIND.store(kind, Relaxed);
            let ids: Vec<u32> = flat(tree())
                .into_iter()
                .filter_map(|i| match i {
                    Set(id, _) => Some(id),
                    _ => None,
                })
                .collect();
            let modes: Vec<u32> = ids
                .iter()
                .copied()
                .filter(|id| (31..=38).contains(id))
                .collect();
            assert_eq!(modes, one, "{kind}");
            let dances = ids
                .iter()
                .any(|id| matches!(id, 82 | 100..=108 | 160..=165));
            assert_eq!(dances, kind == 0, "{kind}");
        }
        KIND.store(was, Relaxed);
    }
    #[test]
    fn it_forgets_only_when_you_are_sure() {
        FORGET.store(0, Relaxed);
        choose(4, |_| false);
        assert_eq!(FORGET.load(Relaxed), 0);
        choose(4, |_| true);
        assert_eq!(FORGET.swap(0, Relaxed), 1);
    }
    #[test]
    fn what_a_number_means() {
        for (id, choice) in [
            (0, Choice::Nothing),
            (1, Choice::Nothing),
            (2, Choice::Hide),
            (3, Choice::Quit),
            (4, Choice::Forget),
            (5, Choice::Fly),
            (6, Choice::Tear),
            (7, Choice::Reset),
            (9, Choice::Nothing),
            (10, Choice::Setting(10)),
            (133, Choice::Setting(133)),
        ] {
            assert_eq!(chosen(id), choice, "{id}");
        }
    }
    #[test]
    fn it_is_not_asked_twice_at_once() {
        let mut inner = None;
        assert!(sure("", |_, _| {
            inner = Some(sure("", |_, _| true));
            true
        }));
        assert_eq!(inner, Some(false));
        assert!(!sure("", |_, _| false));
    }
}
