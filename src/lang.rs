// The words of the menu are written in English; Ukrainian is beside them. Unless one is chosen in the menu, the language is that of the system, and English for all the rest.
use std::sync::atomic::{AtomicI32, Ordering::Relaxed};
/// chosen in the menu: 0 as in the system, 2 Ukrainian, 3 English
pub static LANG: AtomicI32 = AtomicI32::new(0);
const UK: i32 = 2;
const EN: i32 = 3;
#[cfg(any(windows, test))]
pub fn by_id(id: u16) -> i32 {
    match id & 0x3FF {
        0x22 => UK,
        _ => EN,
    }
}
#[cfg(any(target_os = "macos", target_os = "linux", test))]
pub fn by_tag(tag: &str) -> i32 {
    match tag.split(['-', '_']).next().unwrap_or("") {
        "uk" => UK,
        _ => EN,
    }
}
const UKRAINIAN: &[(&str, &str)] = &[
    ("Who", "Хто"),
    ("Tarantula", "Тарантул"),
    ("Black widow: runs about", "Чорна вдова: бігає"),
    (
        "Black widow: hangs on her thread",
        "Чорна вдова: висить на нитці",
    ),
    ("Harvestman", "Косарик"),
    ("Jumping spider", "Павук-скакун"),
    ("House spider", "Домовик"),
    ("Cellar spider", "Фолькус"),
    ("Huntsman", "Павук-мисливець"),
    ("Colour", "Колір"),
    ("Its own, as the species has", "Свій, як у породи"),
    ("Cobalt blue", "Синій кобальт"),
    (
        "Greenbottle: turquoise with a fiery belly",
        "Бірюза з вогняним черевцем",
    ),
    ("Antilles pink", "Антильська троянда"),
    ("Golden knees", "Золоті коліна"),
    ("Bone", "Кістка"),
    ("Blood", "Кров"),
    ("Phosphor", "Фосфор"),
    ("Ice", "Лід"),
    ("Character", "Характер"),
    ("Temper", "Вдача"),
    ("Stalks the mouse", "Скрадається за мишкою"),
    ("Gets frightened", "Лякається"),
    ("Dances", "Танцює"),
    ("Sleeps", "Спить"),
    ("One thing only:", "Лише одне:"),
    ("Alive: decides for itself", "Живий: сам вирішує"),
    (
        "Hunter: stalks the mouse",
        "Мисливець: скрадається за мишкою",
    ),
    ("Shy: runs from the mouse", "Полохливий: тікає від мишки"),
    ("Sleeps until touched", "Спить, поки не торкнешся"),
    ("Walks about, runs to a click", "Гуляє сам, біжить на клік"),
    ("Threatens, then leaves", "Лякає, потім іде геть"),
    ("Dances, moves to a click", "Танцює, на клік перебігає"),
    (
        "The first dance: shakes on its legs",
        "Перший танець: трясеться на ногах",
    ),
    ("Meme dances, one after another", "Мемні танці поспіль"),
    ("One dance or pose", "Один танець або поза"),
    ("The dance with figures", "Танець із фігурами"),
    ("Stick bug", "Паличник"),
    ("Crab rave", "Крабовий рейв"),
    ("Microwave", "Мікрохвильовка"),
    ("Nodding cat", "Кіт, що киває"),
    ("Dies as in a film", "Смерть як у кіно"),
    ("Waves a leg", "Махає лапкою"),
    ("Press-ups", "Віджимається"),
    ("Shakes on its legs", "Трясеться на ногах"),
    ("Yo-yo on the thread", "Йо-йо на нитці"),
    ("Swing", "Гойдалка"),
    ("Harp on the cobweb", "Арфа на павутині"),
    ("Plucks the silk", "Смикає нитки"),
    ("Alive: gets used to you", "Живий: звикає до тебе"),
    (
        "Forget everything and begin a new life",
        "Забути все й почати життя спочатку",
    ),
    ("sits and listens", "сидить і слухає"),
    ("hunts", "полює"),
    ("flees", "рятується"),
    ("sleeps", "спить"),
    ("explores a new place", "вивчає нове місце"),
    ("goes home", "іде додому"),
    ("dances", "танцює"),
    ("comes to you", "іде до тебе"),
    ("answers your call", "іде на поклик"),
    ("Evil", "Злий"),
    ("Kind", "Добрий"),
    ("Coward", "Боягуз"),
    ("Curious", "Цікавий"),
    ("Clown", "Клоун"),
    ("Sleepyhead", "Сонько"),
    ("Effects", "Ефекти"),
    (
        "Comes together out of letters",
        "Збирається з літер, коли з'являється",
    ),
    ("Glitches when frightened", "Перешкоди з переляку"),
    ("A trail of letters when it runs", "Слід із літер на бігу"),
    ("Like a real spider", "Як справжній павук"),
    (
        "Cartoon: dances and plays the fool",
        "Мультяшний: танцює й клеїть дурня",
    ),
    ("Size", "Розмір"),
    ("Small", "Маленький"),
    ("Medium", "Середній"),
    ("Big", "Великий"),
    ("Behind the letters", "Підкладка"),
    ("Nothing", "Лише символи"),
    ("A thin outline", "Символи з тонким обведенням"),
    ("A dark body", "Темне тіло"),
    ("A coloured body", "Кольорове тіло"),
    (
        "By itself: a dark body on light places",
        "Сама: на світлому з темним тілом",
    ),
    (
        "By itself: a dark body in the light theme",
        "Сама: у світлій темі з темним тілом",
    ),
    ("Brightness", "Яскравість"),
    ("Brighter", "Яскравіше"),
    ("Usual", "Звичайна"),
    ("Darker", "Темніше"),
    ("Very dim", "Зовсім тьмяна"),
    ("Transparency", "Прозорість"),
    ("None", "Немає"),
    ("A little", "Трохи"),
    ("Half", "Наполовину"),
    ("Ghost", "Привид"),
    (
        "Runs to a click (alive: to a double one)",
        "Біжить на клік (живий: на подвійний)",
    ),
    ("Hide", "Сховати"),
    ("Quit", "Вихід"),
    ("Let out a fly", "Випустити муху"),
    ("Settings…", "Налаштування…"),
    ("Show", "Показати"),
    (
        "Spider: click for the settings",
        "Павук: клацання відкриває налаштування",
    ),
    ("Spider", "Павук"),
    ("Language", "Мова"),
    ("As in Windows", "Як у Windows"),
    ("As in macOS", "Як у macOS"),
    ("As in the system", "Як у системі"),
    (
        "By itself: a dark body behind the letters",
        "Сама: темне тіло за літерами",
    ),
    ("Українська", "Українська"),
    ("English", "English"),
    (
        "Spider: right click for the menu",
        "Павук: правий клік відкриває меню",
    ),
];
/// 2 Ukrainian, 3 English
fn now() -> i32 {
    match LANG.load(Relaxed) {
        0 => crate::sys::tongue(),
        l => l,
    }
}
pub const LANGS: [(i32, &str); 2] = [(UK, "Українська"), (EN, "English")];
const FIRST_ID: u32 = 130;
pub fn id_of(l: i32) -> u32 {
    FIRST_ID + l as u32
}
pub fn of_id(id: u32) -> Option<i32> {
    let l = id.checked_sub(FIRST_ID)? as i32;
    (kept(l) == l).then_some(l)
}
pub fn kept(l: i32) -> i32 {
    if LANGS.iter().any(|x| x.0 == l) {
        l
    } else {
        0
    }
}
pub fn tr(s: &str) -> &str {
    match now() {
        UK => ukrainian(s).unwrap_or(s),
        _ => s,
    }
}
pub fn pick<'a>(uk: &'a str, en: &'a str) -> &'a str {
    if speaks_ukrainian() {
        uk
    } else {
        en
    }
}
pub fn speaks_ukrainian() -> bool {
    now() == UK
}
fn ukrainian(s: &str) -> Option<&'static str> {
    UKRAINIAN.iter().find(|w| w.0 == s).map(|w| w.1)
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu::{flat, tree, Item};
    /// what the menu would show without a translation
    #[test]
    fn every_word_is_there() {
        let mut all = vec![
            "Spider",
            "Spider: right click for the menu",
            "Spider: click for the settings",
            "Show",
            "As in Windows",
            "As in macOS",
            "As in the system",
            "By itself: a dark body behind the letters",
            "By itself: a dark body on light places",
            "By itself: a dark body in the light theme",
        ];
        all.extend(
            flat(tree())
                .into_iter()
                .chain(crate::menu::brief())
                .filter_map(|i| match i {
                    Item::Set(_, s) | Item::Order(_, s, _) | Item::Head(s) => Some(s),
                    Item::More(..) | Item::Said(_) | Item::Line => None,
                }),
        );
        assert!(all.len() > 70);
        for s in all
            .into_iter()
            .chain(crate::mode::NAMES)
            .chain(crate::mind::WANTS)
        {
            assert!(ukrainian(s).is_some(), "{s}");
        }
    }
    #[test]
    fn a_language_that_is_gone_becomes_that_of_the_system() {
        for (saved, now) in [(0, 0), (1, 0), (2, 2), (3, 3)] {
            assert_eq!(kept(saved), now, "{saved}");
        }
    }
    #[test]
    fn the_language_of_a_menu_row() {
        for (id, l) in [
            (129, None),
            (130, Some(0)),
            (131, None),
            (132, Some(2)),
            (133, Some(3)),
            (134, None),
        ] {
            assert_eq!(of_id(id), l, "{id}");
        }
        for l in [0, 2, 3] {
            assert_eq!(of_id(id_of(l)), Some(l));
        }
    }
    #[test]
    fn the_language_of_windows() {
        for (id, l) in [(0x0422, 2), (0x0409, 3), (0x0407, 3)] {
            assert_eq!(by_id(id), l, "{id:#x}");
        }
    }
    #[test]
    fn the_language_of_the_system() {
        for (tag, l) in [
            ("uk-UA", 2),
            ("uk", 2),
            ("uk_UA", 2),
            ("en-US", 3),
            ("de", 3),
            ("", 3),
        ] {
            assert_eq!(by_tag(tag), l, "{tag}");
        }
    }
}
