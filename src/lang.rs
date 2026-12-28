// The words of the menu are written in Russian; Ukrainian and English are beside them. Unless one is chosen in the menu, the language is that of the system, and English for all the rest.
use std::sync::atomic::{AtomicI32, Ordering::Relaxed};
/// chosen in the menu: 0 as in the system, 1 Russian, 2 Ukrainian, 3 English
pub static LANG: AtomicI32 = AtomicI32::new(0);
#[cfg(windows)] fn system() -> i32 { #[link(name = "kernel32")] extern "system" { fn GetUserDefaultUILanguage() -> u16; } by_id(unsafe { GetUserDefaultUILanguage() }) }
#[cfg(any(windows, test))] fn by_id(id: u16) -> i32 { match id & 0x3FF { 0x19 | 0x23 => 1, 0x22 => 2, _ => 3 } }
#[cfg(target_os = "macos")] fn system() -> i32 { static ONCE: std::sync::OnceLock<i32> = std::sync::OnceLock::new(); *ONCE.get_or_init(|| by_tag(&crate::mac::tongue())) }
#[cfg(any(target_os = "macos", test))] fn by_tag(tag: &str) -> i32 { match tag.split(['-', '_']).next().unwrap_or("") { "ru" | "be" => 1, "uk" => 2, _ => 3 } }
const WORDS: &[(&str, &str)] = &[
    ("Кто", "Who"), ("Тарантул", "Tarantula"), ("Чёрная вдова: бегает", "Black widow: runs about"), ("Чёрная вдова: висит на нитке", "Black widow: hangs on her thread"), ("Сенокосец", "Harvestman"),
    ("Цвет", "Colour"), ("Свой, как у породы", "Its own, as the species has"), ("Синий кобальт", "Cobalt blue"), ("Бирюза с огненным брюхом", "Greenbottle: turquoise with a fiery belly"), ("Антильская роза", "Antilles pink"), ("Золотые колени", "Golden knees"), ("Кость", "Bone"), ("Кровь", "Blood"), ("Фосфор", "Phosphor"), ("Лёд", "Ice"),
    ("Характер", "Character"), ("Нрав", "Temper"), ("Смелее", "Bolder"), ("Пугливее", "Shyer"), ("Веселее", "Merrier"), ("Ленивее", "Lazier"), ("Крадётся за мышкой", "Stalks the mouse"), ("Пугается", "Gets frightened"), ("Танцует", "Dances"), ("Спит", "Sleeps"), ("Только одно:", "One thing only:"),
    ("Живой: сам решает", "Alive: decides for itself"), ("Охотник: крадётся за мышкой", "Hunter: stalks the mouse"), ("Пугливый: удирает от мышки", "Shy: runs from the mouse"), ("Спит, пока не тронешь", "Sleeps until touched"), ("Гуляет сам, бежит на клик", "Walks about, runs to a click"), ("Пугает, потом уходит", "Threatens, then leaves"), ("Танцует, на клик перебегает", "Dances, moves to a click"), ("Первый танец: трясётся на ногах", "The first dance: shakes on its legs"), ("Мемные танцы подряд", "Meme dances, one after another"),
    ("Один танец или поза", "One dance or pose"), ("Танец с фигурами", "The dance with figures"), ("Палочник", "Stick bug"), ("Крабий рейв", "Crab rave"), ("Микроволновка", "Microwave"), ("Кивающий кот", "Nodding cat"), ("Киношная смерть", "Dies as in a film"), ("Машет лапкой", "Waves a leg"), ("Отжимается", "Press-ups"), ("Трясётся на ногах", "Shakes on its legs"),
    ("Живой: привыкает к тебе", "Alive: gets used to you"), ("Забыть всё и начать жизнь заново", "Forget everything and begin a new life"), ("сидит и слушает", "sits and listens"), ("охотится", "hunts"), ("спасается", "flees"), ("спит", "sleeps"), ("изучает новое место", "explores a new place"), ("идёт домой", "goes home"), ("танцует", "dances"), ("идёт к тебе", "comes to you"), ("идёт на зов", "answers your call"),
    ("Злой", "Evil"), ("Добрый", "Kind"), ("Трус", "Coward"), ("Любопытный", "Curious"), ("Клоун", "Clown"), ("Соня", "Sleepyhead"),
    ("Эффекты", "Effects"), ("Собирается из букв при появлении", "Comes together out of letters"), ("Помехи от испуга", "Glitches when frightened"), ("След из букв на бегу", "A trail of letters when it runs"), ("Скакун", "Jumping spider"), ("Как настоящий паук", "Like a real spider"), ("Мультяшный: танцует и дурачится", "Cartoon: dances and plays the fool"), ("Размер", "Size"), ("Маленький", "Small"), ("Средний", "Medium"), ("Большой", "Big"), ("Подложка", "Behind the letters"), ("Только символы", "Nothing"), ("Символы с тонкой обводкой", "A thin outline"), ("Тёмное тело", "A dark body"), ("Цветное тело", "A coloured body"), ("Сама: на светлом с тёмным телом", "By itself: a dark body on light places"),
    ("Яркость", "Brightness"), ("Ярче", "Brighter"), ("Обычная", "Usual"), ("Темнее", "Darker"), ("Совсем тусклая", "Very dim"), ("Прозрачность", "Transparency"), ("Нет", "None"), ("Немного", "A little"), ("Наполовину", "Half"), ("Призрак", "Ghost"),
    ("Бежит на клик (живой: на двойной)", "Runs to a click (alive: to a double one)"), ("Спрятать", "Hide"), ("Выход", "Quit"), ("Паук", "Spider"), ("Язык", "Language"), ("Как в Windows", "As in Windows"), ("Как в macOS", "As in macOS"), ("Русский", "Русский"), ("Українська", "Українська"), ("English", "English"),
];
const UKRAINIAN: &[(&str, &str)] = &[
    ("Кто", "Хто"), ("Тарантул", "Тарантул"), ("Чёрная вдова: бегает", "Чорна вдова: бігає"), ("Чёрная вдова: висит на нитке", "Чорна вдова: висить на нитці"), ("Сенокосец", "Косарик"), ("Скакун", "Павук-скакун"),
    ("Цвет", "Колір"), ("Свой, как у породы", "Свій, як у породи"), ("Синий кобальт", "Синій кобальт"), ("Бирюза с огненным брюхом", "Бірюза з вогняним черевцем"), ("Антильская роза", "Антильська троянда"), ("Золотые колени", "Золоті коліна"),
    ("Кость", "Кістка"), ("Кровь", "Кров"), ("Фосфор", "Фосфор"), ("Лёд", "Лід"), ("Характер", "Характер"), ("Нрав", "Вдача"),
    ("Смелее", "Сміливіший"), ("Пугливее", "Полохливіший"), ("Веселее", "Веселіший"), ("Ленивее", "Лінивіший"), ("Крадётся за мышкой", "Скрадається за мишкою"), ("Пугается", "Лякається"),
    ("Танцует", "Танцює"), ("Спит", "Спить"), ("Только одно:", "Лише одне:"), ("Живой: сам решает", "Живий: сам вирішує"), ("Охотник: крадётся за мышкой", "Мисливець: скрадається за мишкою"), ("Пугливый: удирает от мышки", "Полохливий: тікає від мишки"),
    ("Спит, пока не тронешь", "Спить, поки не торкнешся"), ("Гуляет сам, бежит на клик", "Гуляє сам, біжить на клік"), ("Пугает, потом уходит", "Лякає, потім іде геть"), ("Танцует, на клик перебегает", "Танцює, на клік перебігає"), ("Первый танец: трясётся на ногах", "Перший танець: трясеться на ногах"), ("Мемные танцы подряд", "Мемні танці поспіль"),
    ("Один танец или поза", "Один танець або поза"), ("Танец с фигурами", "Танець із фігурами"), ("Палочник", "Паличник"), ("Крабий рейв", "Крабовий рейв"), ("Микроволновка", "Мікрохвильовка"), ("Кивающий кот", "Кіт, що киває"),
    ("Киношная смерть", "Смерть як у кіно"), ("Машет лапкой", "Махає лапкою"), ("Отжимается", "Віджимається"), ("Трясётся на ногах", "Трясеться на ногах"), ("Живой: привыкает к тебе", "Живий: звикає до тебе"), ("Забыть всё и начать жизнь заново", "Забути все й почати життя спочатку"),
    ("сидит и слушает", "сидить і слухає"), ("охотится", "полює"), ("спасается", "рятується"), ("спит", "спить"), ("изучает новое место", "вивчає нове місце"), ("идёт домой", "іде додому"),
    ("танцует", "танцює"), ("идёт к тебе", "іде до тебе"), ("идёт на зов", "іде на поклик"), ("Злой", "Злий"), ("Добрый", "Добрий"), ("Трус", "Боягуз"),
    ("Любопытный", "Цікавий"), ("Клоун", "Клоун"), ("Соня", "Сонько"), ("Эффекты", "Ефекти"), ("Собирается из букв при появлении", "Збирається з літер, коли з'являється"), ("Помехи от испуга", "Перешкоди з переляку"),
    ("След из букв на бегу", "Слід із літер на бігу"), ("Как настоящий паук", "Як справжній павук"), ("Мультяшный: танцует и дурачится", "Мультяшний: танцює й клеїть дурня"), ("Размер", "Розмір"), ("Маленький", "Маленький"), ("Средний", "Середній"),
    ("Большой", "Великий"), ("Подложка", "Підкладка"), ("Только символы", "Лише символи"), ("Символы с тонкой обводкой", "Символи з тонким обведенням"), ("Тёмное тело", "Темне тіло"), ("Цветное тело", "Кольорове тіло"),
    ("Сама: на светлом с тёмным телом", "Сама: на світлому з темним тілом"), ("Яркость", "Яскравість"), ("Ярче", "Яскравіше"), ("Обычная", "Звичайна"), ("Темнее", "Темніше"), ("Совсем тусклая", "Зовсім тьмяна"),
    ("Прозрачность", "Прозорість"), ("Нет", "Немає"), ("Немного", "Трохи"), ("Наполовину", "Наполовину"), ("Призрак", "Привид"), ("Бежит на клик (живой: на двойной)", "Біжить на клік (живий: на подвійний)"),
    ("Спрятать", "Сховати"), ("Выход", "Вихід"), ("Паук", "Павук"), ("Язык", "Мова"), ("Как в Windows", "Як у Windows"), ("Как в macOS", "Як у macOS"), ("Русский", "Русский"),
    ("Українська", "Українська"), ("English", "English"),
];
/// 1 Russian, 2 Ukrainian, 3 English
pub fn now() -> i32 { match LANG.load(Relaxed) { 0 => system(), l => l } }
pub fn tr(s: &str) -> &str { match now() { 1 => s, 2 => ukrainian(s).unwrap_or(s), _ => english(s).unwrap_or(s) } }
pub fn pick<'a>(ru: &'a str, uk: &'a str, en: &'a str) -> &'a str { match now() { 1 => ru, 2 => uk, _ => en } }
pub fn ukrainian(s: &str) -> Option<&'static str> { UKRAINIAN.iter().find(|w| w.0 == s).map(|w| w.1) }
pub fn english(s: &str) -> Option<&'static str> { WORDS.iter().find(|w| w.0 == s).map(|w| w.1) }
#[cfg(test)] mod tests { use super::*; use crate::menu::{tree, Item};
    /// what the menu would show without a translation
    #[test] fn every_word_is_there() {
        fn words(m: &[Item], all: &mut Vec<&'static str>) { for i in m { match i { Item::Set(_, s) | Item::Order(_, s, _) | Item::Head(s) => all.push(s), Item::More(s, m) => { all.push(s); words(m, all); } Item::Said(_) | Item::Line => {} } } }
        let mut all = vec!["Паук", "Как в Windows", "Как в macOS"]; words(&tree(), &mut all); assert!(all.len() > 70);
        for s in all.into_iter().chain(crate::mode::NAMES).chain(crate::mind::WANTS).chain(crate::mode::BENT) { assert!(english(s).is_some() && ukrainian(s).is_some(), "{s}"); } }
    #[test] fn the_language_of_windows() { for (id, l) in [(0x0422, 2), (0x0419, 1), (0x0423, 1), (0x0409, 3), (0x0407, 3)] { assert_eq!(by_id(id), l, "{id:#x}"); } }
    #[test] fn the_language_of_the_system() { for (tag, l) in [("uk-UA", 2), ("uk", 2), ("ru_RU", 1), ("be-BY", 1), ("en-US", 3), ("de", 3), ("", 3)] { assert_eq!(by_tag(tag), l, "{tag}"); } }
}
