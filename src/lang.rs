// The words of the menu are written in Russian; on a Windows in another language they are shown in English.
#[link(name = "kernel32")] extern "system" { fn GetUserDefaultUILanguage() -> u16; }
const WORDS: &[(&str, &str)] = &[
    ("Кто", "Who"), ("Тарантул", "Tarantula"), ("Чёрная вдова: бегает", "Black widow: runs about"), ("Чёрная вдова: висит на нитке", "Black widow: hangs on her thread"), ("Сенокосец", "Harvestman"),
    ("Цвет", "Colour"), ("Свой, как у породы", "Its own, as the species has"), ("Синий кобальт", "Cobalt blue"), ("Бирюза с огненным брюхом", "Greenbottle: turquoise with a fiery belly"), ("Антильская роза", "Antilles pink"), ("Золотые колени", "Golden knees"), ("Кость", "Bone"), ("Кровь", "Blood"), ("Фосфор", "Phosphor"), ("Лёд", "Ice"),
    ("Характер", "Character"), ("Нрав", "Temper"), ("Смелее", "Bolder"), ("Пугливее", "Shyer"), ("Веселее", "Merrier"), ("Ленивее", "Lazier"), ("Крадётся за мышкой", "Stalks the mouse"), ("Пугается", "Gets frightened"), ("Танцует", "Dances"), ("Спит", "Sleeps"), ("Только одно:", "One thing only:"),
    ("Живой: сам решает", "Alive: decides for itself"), ("Охотник: крадётся за мышкой", "Hunter: stalks the mouse"), ("Пугливый: удирает от мышки", "Shy: runs from the mouse"), ("Спит, пока не тронешь", "Sleeps until touched"), ("Гуляет сам, бежит на клик", "Walks about, runs to a click"), ("Пугает, потом уходит", "Threatens, then leaves"), ("Танцует, на клик перебегает", "Dances, moves to a click"), ("Первый танец: трясётся на ногах", "The first dance: shakes on its legs"), ("Мемные танцы подряд", "Meme dances, one after another"),
    ("Размер", "Size"), ("Маленький", "Small"), ("Средний", "Medium"), ("Большой", "Big"), ("Подложка", "Behind the letters"), ("Только символы", "Nothing"), ("Символы с тонкой обводкой", "A thin outline"), ("Тёмное тело", "A dark body"), ("Цветное тело", "A coloured body"), ("Сама: на светлом с тёмным телом", "By itself: a dark body on light places"),
    ("Яркость", "Brightness"), ("Ярче", "Brighter"), ("Обычная", "Usual"), ("Темнее", "Darker"), ("Совсем тусклая", "Very dim"), ("Прозрачность", "Transparency"), ("Нет", "None"), ("Немного", "A little"), ("Наполовину", "Half"), ("Призрак", "Ghost"),
    ("Бежит на клик (живой: на двойной)", "Runs to a click (alive: to a double one)"), ("Спрятать", "Hide"), ("Выход", "Quit"), ("Паук", "Spider"),
];
pub fn russian() -> bool { matches!(unsafe { GetUserDefaultUILanguage() } & 0x3FF, 0x19 | 0x22 | 0x23) }
pub fn tr(s: &str) -> &str { if russian() { s } else { english(s).unwrap_or(s) } }
pub fn english(s: &str) -> Option<&'static str> { WORDS.iter().find(|w| w.0 == s).map(|w| w.1) }
/// what the menu would show without a translation
#[test] fn every_word_is_there() { let all = include_str!("win.rs"); let menu = &all[all.find("unsafe fn menu").unwrap()..all.find("match crate::stay::show").unwrap()]; for s in menu.split('"').skip(1).step_by(2).filter(|s| !s.is_empty()) { assert!(english(s).is_some(), "{s}"); } for s in crate::mode::NAMES.iter().chain(&crate::mode::MAY).chain(&crate::mode::BENT).copied().chain(crate::beast::SKINS.iter().map(|k| k.name)).chain(crate::win::WHO) { assert!(english(s).is_some(), "{s}"); } }
