# desk-spiders

Spiders made of plain characters that live on your desktop, over your windows. For Windows, macOS and Linux (X11). They walk, hunt the mouse, get frightened, sleep and dance.

![A jumping spider drawn with characters steals up to a fly on a light desktop, crouches, leaps in an arc and catches it.](docs/hunt.gif)

*A jumping spider steals up and leaps.*

![Eleven spiders made of characters on a drawn desktop: tarantulas, black widows, harvestmen and jumping spiders, bright letters on the dark side and dark bodies on a white window, with a cobweb and flies.](docs/crowd.png)

*Five of the kinds together, drawn by the program and put on a made-up desktop. One copy shows one spider. The cobweb and the flies are new in 0.2.1 and are on Windows only so far.*

![A tarantula drawn with characters walks over a night desktop onto a white window; a black widow comes down on her thread.](docs/walk.gif)

![The real one: a tarantula waits, dashes and rocks as it stops; a jumping spider runs in short bursts and leaps.](docs/real.gif)

![Four dances: a harvestman sways like a stick insect, a blue tarantula does the crab rave, a pale harvestman spins, a turquoise tarantula nods.](docs/dances.gif)

[The whole film, 28 seconds](docs/spiders.mp4)

Where they came from: the first one lived in a terminal, next door to [an eye and an abyss](https://github.com/VoievodinDmytro/terminal-scenes). One day somebody left the window open. If spiders frighten you, better not let this one in.

## New in 0.2.1

- **It hunts flies** (Windows). A fly comes by now and then, or you let one out yourself. The spider watches it, stalks it, catches it, eats and washes. A tarantula takes it with its four front legs ([the grab, once more four times slower](docs/grab.gif)).
- **A cobweb** (Windows). The black widows spin it in a corner of the screen. The silk is tough: the mouse has to sweep across it a few times to break it. You can choose how well it is seen, tear it, or do without it.
- **The widow on a thread** has dances of her own: a yo-yo, a swing and, on Windows, a harp on her cobweb.
- **A settings window** (Windows), with the spider itself shown alive in it. From it you can also reset the settings to those of a first start, or have the spider forget you.
- **It notices typing** (Windows): while you write, it may stop, turn and watch from afar, and it steps off the line. It does not read the keyboard: it only asks where the text cursor is, and in programs that draw their own cursor (most browsers) it notices nothing.
- **Small sizes** (Windows): any size from 14 to 90 on a slider, and every kind keeps its own.
- **Running and turning** are redone.
- **Legs in quick strokes.** The real one does not move a leg slowly: it stands, moves it in one quick stroke and stands again.
- **Sound** (Windows), off by default: digital or natural. All of it is made by the program itself, with no recordings of anyone else.
- **macOS:** there is a port now, built from source. Flies, the cobweb and the settings window are not on macOS yet.

## Run

**Windows:** take `desk-spiders.exe` from [Releases](../../releases) and start it. There is nothing to install. The program is not signed, so Windows may ask whether you trust it.

**macOS 11 or later:** build it yourself, see [below](#build), and open `target/desk-spiders.app`.

**Linux:** build it yourself, see [Linux](#linux).

Clicks go through the spider, so it does not get in the way of your work. On Windows, click the spider near the clock to open the settings window; a right click gives a short menu. On a Mac everything is in the menu: any click on the spider in the menu bar. Both are in English and Ukrainian: they follow your system, or you choose the language there.

- **Six animals:** a tarantula, a black widow that runs about, a black widow on her thread, a harvestman, a jumping spider and a huntsman.
- **The huntsman** is flat and long-legged. It spots a fly from far off, freezes, gets closer in quick dashes and grabs it at the end of a run; frightened, it shoots beyond the edge of the screen and peeks out later.

  ![A huntsman drawn with characters lies flat and still on a light desktop while a fly sits down, crouches, rushes at it and grabs it.](docs/huntsman.gif)

  *It freezes, crouches, rushes and grabs.*

- **A real one or a cartoon.** The real ones keep still for long: the tarantula walks evenly and dashes only when frightened or hunting, the others go in short runs. The speeds and the steps come from papers on [tarantulas](https://cob.silverchair.com/jeb/article-split/218/7/977/14524/Effect-of-temperature-on-leg-kinematics-in) and [harvestmen](https://pmc.ncbi.nlm.nih.gov/articles/PMC7426809); the pauses between the dashes are set by eye. The cartoon one dances and plays the fool.
- **It remembers you.** Be gentle and it grows tame and comes to you; chase it with the mouse and it grows wild. It also remembers the places where it was frightened.
- **Alive by default.** It decides for itself what to do, and every species has its own temper. Double click anywhere and it comes to you. Seven characters, from evil to sleepyhead, each with a memory of its own. You can forbid it to sleep, to stalk the mouse, to be frightened or to dance.
- **Or one thing only:** hunter, shy, asleep, always dancing, meme dances one after another.
- **Nine colours**, from cobalt blue to bone, sizes from 14 to 90 (three of them on a Mac), brightness and transparency.
- On light places the spider gets a dark body, on dark ones it is only letters; on a Mac it goes by the light or dark theme of the system.
- **Effects:** it comes together out of letters, glitches when frightened, leaves a trail of letters when it runs.
- It hides when a game or a video takes the whole screen.

The settings are kept in `spiders.txt` next to the program, what it remembers in `spiders-memory-*.txt`; on a Mac both are in `~/Library/Application Support/desk-spiders`. It never goes online.

To know how light the place under the spider is, on Windows and Linux it looks at the brightness of the screen around it and keeps no pictures. On a Mac it never looks at the screen and needs no leave for that.

## Linux

**Needs:** an X11 session, or Wayland with XWayland; OpenGL 3.3; libX11, libXext and libXft (there on an ordinary desktop). A compositor makes the window see-through; without one it is cut to the shape of the spider, with hard edges and no half-transparency. libXi (clicks), libXinerama (several monitors) and libpulse-simple or ALSA (sound) are used when they are there.

**Run:** `cargo build --release`, then `target/release/desk-spiders`. To make a program that also starts on older systems (Ubuntu 22.04 and later), use `sh tools/linux-old-glibc.sh`.

There is no icon near the clock. A right click on the spider opens the menu, and in it the settings; a second start brings a hidden spider back and opens the settings. The settings are kept in `$XDG_CONFIG_HOME/desk-spiders`, or `~/.config/desk-spiders`.

**Not there:** no icon in the tray and no autostart; it does not notice that you are typing, for it never reads the keyboard (only its own menu and windows take keys).

**Under Wayland** it sees the mouse and full-screen windows only of the programs that run through XWayland, and staying over everything is up to the compositor.

It has been tried in a virtual X server with Openbox, not yet on a real desktop.

## What it costs

Measured on Windows on a laptop with an Intel i3-1115G4, a tarantula of size 62-70:

| | Processor, of one core |
|---|---|
| 74 minutes of ordinary life with sound, on average, while the laptop was also compiling | 1.6 % |
| With a fly and running | 3.5-6.6 % |

Memory: 49 MB of its own, after those 74 minutes.

## Build

Rust 1.89 or later, no dependencies, only OpenGL 3.3 and the API of the system:

```
cargo build --release
```

On a Mac this makes a program for the terminal; `tools/mac-app.sh` builds it and puts it into `target/desk-spiders.app`. It is signed only for this Mac.

What the system has to do is in `src/win.rs`, `src/mac.rs` and `src/linux.rs`, everything else is common.

The body is computed in 3D on the video card, and then for every cell the shader picks the character whose shape fits best.

The film is made by the program itself, without recording the screen: `tools/film.py`, the hunts (the jumper's at the top, the tarantula's grab, the huntsman's) by `tools/hunt.py` (both need numpy, Pillow and ffmpeg).

## Українською

Павуки із символів, які живуть поверх робочого столу: гуляють, полюють на мишку, лякаються, сплять, танцюють і звикають до тебе. На Windows: завантажити `desk-spiders.exe` у [Releases](../../releases) і запустити. На Mac: зібрати через `tools/mac-app.sh` і відкрити `target/desk-spiders.app`. На Windows лівий клац по значку павука біля годинника відкриває вікно налаштувань, правий дає коротке меню; на Mac усе в меню, за будь-яким клацанням по павуку в рядку меню. Покликати павука можна подвійним клацанням.

**Linux (X11):** зібрати `cargo build --release` і запустити `target/release/desk-spiders` (для старіших систем: `sh tools/linux-old-glibc.sh`). Потрібні X11 або XWayland, OpenGL 3.3, libX11, libXext, libXft; з композитором вікно прозоре, без нього обрізане по формі павука. Значка біля годинника немає: правий клац по павуку відкриває меню та налаштування, другий запуск повертає схованого. Налаштування лежать у `~/.config/desk-spiders`. Немає автозапуску й значка в треї; друкування не помічає, бо клавіатуру не читає. Під Wayland бачить мишку й повноекранні вікна лише тих програм, що працюють через XWayland. Випробуваний лише у віртуальному X-сервері, на справжньому робочому столі ще ні.

Звідки вони: перший жив у терміналі, по сусідству з [оком і безоднею](https://github.com/VoievodinDmytro/terminal-scenes). Одного разу хтось лишив вікно відчиненим. Якщо боїшся павуків, цього краще не впускай.

**Нове в 0.2.1:**

- **Полює на мух** (Windows): муха прилітає час від часу, або випусти її сам. Павук стежить, підкрадається, ловить, їсть і вмивається. Тарантул хапає її чотирма передніми лапами.
- **Павутина** (Windows): чорні вдови плетуть її в кутку екрана. Можна вибрати, наскільки її видно, порвати або обійтися без неї.
- **Вдова на нитці** має власні танці: йо-йо, гойдалку та, на Windows, арфу на павутині.
- **Вікно налаштувань** (Windows), у ньому видно самого павука, живого.
- **Помічає, що ви друкуєте** (Windows): поки ви пишете, він може спинитися, повернутися й дивитися здалеку, а з рядка відходить. Клавіатуру не читає: лише питає, де стоїть текстовий курсор, а в програмах, що малюють курсор самі (більшість браузерів), нічого не помічає.
- **Малі розміри** (Windows): повзунком від 14 до 90, у кожного виду свій.
- **Біг і повороти** перероблені.
- **Лапи рухаються ривками:** справжній не веде лапу повільно, а стоїть, переставляє її одним швидким рухом і знову стоїть.
- **Звук** (Windows), за замовчуванням вимкнений: цифровий або натуральний. Увесь синтезований самою програмою, чужих записів немає.
- **macOS:** тепер є порт, збирається з коду. Мух, павутини та вікна налаштувань на macOS поки немає.

**Полювання на відео:** [стрибун підкрадається й стрибає](docs/hunt.gif), [тарантул хапає, хватка ще раз учетверо повільніше](docs/grab.gif), [мисливець завмирає, припадає, робить ривок і хапає](docs/huntsman.gif).

MIT
