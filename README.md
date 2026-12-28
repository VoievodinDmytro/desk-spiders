# desk-spiders

Spiders made of plain characters that live on your Windows desktop, over your windows. They walk, hunt the mouse, get frightened, sleep and dance.

![A tarantula drawn with characters walks over a night desktop onto a white window; a black widow comes down on her thread.](docs/walk.gif)

![Four dances: a harvestman sways like a stick insect, a blue tarantula does the crab rave, a pale harvestman spins, a turquoise tarantula nods.](docs/dances.gif)

[The whole film, 28 seconds](docs/spiders.mp4)

## Run

Take `desk-spiders.exe` from [Releases](../../releases) and start it. There is nothing to install. The program is not signed, so Windows may ask whether you trust it.

Clicks go through the spider, so it does not get in the way of your work. Everything is in the menu: right click on the spider near the clock. The menu is in English, or in Russian if your Windows is in Russian, Ukrainian or Belarusian.

- **Four animals:** a tarantula, a black widow that runs about, a black widow on her thread, a harvestman.
- **Alive by default.** It decides for itself what to do, and every species has its own temper. Double click anywhere and it comes to you. You can make it bolder, shyer, merrier or lazier, or forbid it to sleep, to stalk the mouse, to be frightened or to dance.
- **Or one thing only:** hunter, shy, asleep, always dancing, meme dances one after another.
- **Nine colours**, from cobalt blue to bone, three sizes, brightness and transparency.
- On light places the spider gets a dark body, on dark ones it is only letters.
- It hides when a game or a video takes the whole screen.

The settings are kept in `spiders.txt` next to the program. To know how light the place under the spider is, it looks at the brightness of the screen around it; it keeps no pictures and never goes online.

## Build

Rust, no dependencies, only the Windows API and OpenGL 3.3:

```
cargo build --release
```

The body is computed in 3D on the video card, and then for every cell the shader picks the character whose shape fits best. On a laptop with an Intel i3-1115G4 it took 3-5 % of one core.

The film is made by the program itself, without recording the screen: `tools/film.py` (needs numpy, Pillow and ffmpeg).

## По-русски

Пауки из символов, которые живут поверх рабочего стола: гуляют, охотятся за мышкой, пугаются, спят и танцуют. Скачать `desk-spiders.exe` в [Releases](../../releases) и запустить. Все настройки по правой кнопке на значке паука возле часов, позвать паука можно двойным щелчком.

MIT
