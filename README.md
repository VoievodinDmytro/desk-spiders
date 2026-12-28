# desk-spiders

Spiders made of plain characters that live on your desktop, over your windows. For Windows and macOS. They walk, hunt the mouse, get frightened, sleep and dance.

![A tarantula drawn with characters walks over a night desktop onto a white window; a black widow comes down on her thread.](docs/walk.gif)

![The real one: a tarantula waits, dashes and rocks as it stops; a jumping spider runs in short bursts and leaps.](docs/real.gif)

![Four dances: a harvestman sways like a stick insect, a blue tarantula does the crab rave, a pale harvestman spins, a turquoise tarantula nods.](docs/dances.gif)

[The whole film, 28 seconds](docs/spiders.mp4)

## Run

**Windows:** take `desk-spiders.exe` from [Releases](../../releases) and start it. There is nothing to install. The program is not signed, so Windows may ask whether you trust it.

**macOS 11 or later:** build it yourself, see [below](#build), and open `target/desk-spiders.app`.

Clicks go through the spider, so it does not get in the way of your work. Everything is in the menu: right click on the spider near the clock, on a Mac any click on the spider in the menu bar. The menu is in English, Ukrainian and Russian: it follows your system, or choose the language in the menu.

- **Five animals:** a tarantula, a black widow that runs about, a black widow on her thread, a harvestman and a jumping spider.
- **A real one or a cartoon.** The real one waits like a stone, creeps and dashes. The speeds and the steps come from papers on [tarantulas](https://cob.silverchair.com/jeb/article-split/218/7/977/14524/Effect-of-temperature-on-leg-kinematics-in) and [harvestmen](https://pmc.ncbi.nlm.nih.gov/articles/PMC7426809); the pauses between the dashes are set by eye. The cartoon one dances and plays the fool.
- **It remembers you.** Be gentle and it grows tame and comes to you; chase it with the mouse and it grows wild. It also remembers the places where it was frightened.
- **Alive by default.** It decides for itself what to do, and every species has its own temper. Double click anywhere and it comes to you. Seven characters, from evil to sleepyhead, each with a memory of its own. You can forbid it to sleep, to stalk the mouse, to be frightened or to dance.
- **Or one thing only:** hunter, shy, asleep, always dancing, meme dances one after another.
- **Nine colours**, from cobalt blue to bone, three sizes, brightness and transparency.
- On light places the spider gets a dark body, on dark ones it is only letters.
- **Effects:** it comes together out of letters, glitches when frightened, leaves a trail of letters when it runs.
- It hides when a game or a video takes the whole screen.

The settings are kept in `spiders.txt` next to the program, what it remembers in `spiders-memory-*.txt`; on a Mac both are in `~/Library/Application Support/desk-spiders`. To know how light the place under the spider is, it looks at the brightness of the screen around it; it keeps no pictures and never goes online.

On a Mac (macOS 14 or later) it may look at the screen only with your leave. It asks for it when you choose *Behind the letters → By itself* in the menu, and never before; the leave works after a restart of the program. Without it the body goes by the light or dark theme of the system.

## What it costs

Version 0.2.0, medium size, on a small laptop: Intel i3-1115G4, its built-in graphics, 8 GB of memory, Windows 10.

| | Processor, of one core | Video card |
|---|---|---|
| Ordinary life: sits, looks about, sometimes walks | 0.5-1.4 % | about 2-3 % |
| The heaviest case: dances without a stop | 6-7 % | not measured |

Memory: 47 MB of its own (92 MB with the shared libraries of Windows), and 50 MB for the video card. The program is one file of 0.7 MB. When the spider is still it is redrawn only a few times a second, when it moves about 30 times, in a fast dash up to 60.

## Build

Rust 1.89 or later, no dependencies, only OpenGL 3.3 and the API of the system:

```
cargo build --release
```

On a Mac this makes a program for the terminal; `tools/mac-app.sh` builds it and puts it into `target/desk-spiders.app`. It is signed only for this Mac, so after a new build macOS may ask for the leave to see the screen again.

What the system has to do is in `src/win.rs` and `src/mac.rs`, everything else is common.

The body is computed in 3D on the video card, and then for every cell the shader picks the character whose shape fits best.

The film is made by the program itself, without recording the screen: `tools/film.py` (needs numpy, Pillow and ffmpeg).

## Українською

Павуки із символів, які живуть поверх робочого столу: гуляють, полюють на мишку, лякаються, сплять, танцюють і звикають до тебе. На Windows: завантажити `desk-spiders.exe` у [Releases](../../releases) і запустити. На Mac: зібрати через `tools/mac-app.sh` і відкрити `target/desk-spiders.app`. Усі налаштування й мова меню за правою кнопкою на значку павука біля годинника (на Mac за будь-якою, у рядку меню), покликати павука можна подвійним клацанням.

## По-русски

Пауки из символов, которые живут поверх рабочего стола: гуляют, охотятся за мышкой, пугаются, спят, танцуют и привыкают к тебе. На Windows: скачать `desk-spiders.exe` в [Releases](../../releases) и запустить. На Mac: собрать через `tools/mac-app.sh` и открыть `target/desk-spiders.app`. Все настройки по правой кнопке на значке паука возле часов (на Mac по любой, в строке меню), позвать паука можно двойным щелчком.

MIT
