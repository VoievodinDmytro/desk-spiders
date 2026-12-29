# Everything in docs/ made anew, without a window and with nothing taken from the screen.
#   python tools/little.py <ffmpeg> [film] [hunt] [house] [cellar] [meal] [typing] [crowd] [kinds] [settings]
# The films need things the program's own checks do not give (scenes.rs, animals at their first size in --film and
# --promo), so a copy of the sources is made with those few lines in it, in BUILD (a folder for temporary files if not
# told), and built there. SHEETS: a folder for sheets of frames of every film, to look them through.
import os, shutil, struct, subprocess, sys, tempfile
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
DOCS = os.path.join(ROOT, 'docs')
BUILD = os.environ.get('BUILD') or os.path.join(tempfile.gettempdir(), 'desk-spiders-film')
SHEETS = os.environ.get('SHEETS')
# the films the README does not show are kept out of docs/, beside the sheets
FILMS = SHEETS or os.path.join(BUILD, 'films')
LOW = 0x4000 if os.name == 'nt' else 0
EXE = os.path.join(BUILD, 'target', 'release', 'desk-spiders' + ('.exe' if os.name == 'nt' else ''))
NAMES = ['tarantula', 'widow', 'thread', 'harvest', 'jump', 'hunts', 'house', 'pholcus']
LABELS = ['tarantula', 'black widow', 'widow on a thread', 'harvestman', 'jumping spider', 'huntsman', 'house spider', 'cellar spider']


def patch(file, old, new, times=1):
    p = os.path.join(BUILD, file)
    s = open(p, encoding='utf-8').read()
    assert s.count(old) == times, (file, old, s.count(old))
    open(p, 'w', encoding='utf-8', newline='').write(s.replace(old, new))


def build():
    os.makedirs(BUILD, exist_ok=True)
    for d in ('src', 'data', 'icon'):
        shutil.copytree(os.path.join(ROOT, d), os.path.join(BUILD, d), dirs_exist_ok=True, copy_function=shutil.copyfile)
    for f in ('Cargo.toml', 'Cargo.lock', 'build.rs'):
        if os.path.exists(os.path.join(ROOT, f)):
            shutil.copyfile(os.path.join(ROOT, f), os.path.join(BUILD, f))
    shutil.copyfile(os.path.join(HERE, 'scenes.rs'), os.path.join(BUILD, 'src', 'scenes.rs'))
    patch('src/main.rs', 'mod panel;\n', 'mod panel;\nmod scenes;\n')
    patch('src/main.rs', '        "--shot"\n            if', '        "--scene" => scenes::run(w(1), kind(w(2)), w(3).parse().unwrap_or(1)),\n        "--shot"\n            if')
    patch('src/stage.rs', '    pub fn sheet(&self)', '    pub fn widen(&mut self, k: f32) {\n        self.span *= k;\n    }\n    pub fn sheet(&self)')
    # --film and --promo: letters and size as at a first start
    patch('src/trial.rs', '    let (mut b, mut s) = scene(&g, kind, seed);\n    s.skin = skin;', '''    let unit = [48., 52., 50., 38., 70., 32., 13., 10.][kind as usize];
    let mut b = beast(kind, seed);
    let mut s = Stage::new(g.clone(), &*b, 2);
    s.size(w, h, cell(kind, unit), unit);
    s.skin = skin;''')
    patch('src/trial.rs', 's.size(W as i32, H as i32, 4, small());', 's.size(W as i32, H as i32, cell(kind, small()), small());')
    # the sliders of the settings stay where a first start has them
    patch('src/trial.rs', '    move_off();\n    for page', '    for page')
    cargo = shutil.which('cargo') or os.path.expanduser('~/.cargo/bin/cargo')
    subprocess.run([cargo, 'build', '--release', '-j2'], cwd=BUILD, check=True, env=dict(os.environ, CARGO_TARGET_DIR=os.path.join(BUILD, 'target')), creationflags=LOW, capture_output=False)


def run(args, **env):
    return subprocess.run(args, check=True, env=dict(os.environ, **env), creationflags=LOW, capture_output=True)


def encoder(path, w=1280, h=720, fps=30):
    return subprocess.Popen([FF, '-y', '-loglevel', 'error', '-f', 'rawvideo', '-pix_fmt', 'rgb24', '-s', f'{w}x{h}', '-r', str(fps), '-i', '-', '-c:v', 'libx264', '-crf', '20', '-preset', 'medium', '-threads', '2', '-pix_fmt', 'yuv420p', '-movflags', '+faststart', path], stdin=subprocess.PIPE, creationflags=LOW)


def gif(mp4, out, width=640, flags='neighbor', rates=None, most=3_000_000):
    for fps, w, colours in rates or ((20, width, 128), (15, width, 96), (12, width, 64), (10, width * 3 // 4, 64)):
        run([FF, '-y', '-loglevel', 'error', '-i', mp4, '-filter_complex', f'fps={fps},scale={w}:-1:flags={flags},split[a][b];[a]palettegen=max_colors={colours}:stats_mode=diff[p];[b][p]paletteuse=dither=none:diff_mode=rectangle', '-loop', '0', out])
        if os.path.getsize(out) < most:
            return


def sheet(mp4, name, n=16):
    """n frames of the film side by side, to look it through"""
    if not SHEETS:
        return
    os.makedirs(SHEETS, exist_ok=True)
    said = subprocess.run([FF, '-i', mp4, '-map', '0:v', '-f', 'null', '-'], capture_output=True, text=True, creationflags=LOW).stderr
    frames = int(said.rsplit('frame=', 1)[1].split()[0])
    step = max(frames // n, 1)
    run([FF, '-y', '-loglevel', 'error', '-i', mp4, '-vf', f"select='not(mod(n\\,{step}))',scale=480:-1,tile=4x{(n + 3) // 4}", '-frames:v', '1', os.path.join(SHEETS, name + '.png')])


def films():
    os.makedirs(FILMS, exist_ok=True)
    return FILMS


def docs(*names):
    for n in names:
        shutil.copyfile(os.path.join(FILMS, n), os.path.join(DOCS, n))


def scene(name, kind='tarantula', seed=1, **env):
    """the frames of scenes.rs: (mouse, letters typed, layers of (x, y, premultiplied RGBA with the upper row first))"""
    p = subprocess.Popen([EXE, '--scene', name, kind, str(seed)], stdout=subprocess.PIPE, env=dict(os.environ, **env), creationflags=LOW)
    while len(head := p.stdout.read(16)) == 16:
        n, mx, my, typed = struct.unpack('<4i', head)
        layers = []
        for _ in range(n):
            x, y, w, h, up = struct.unpack('<5i', p.stdout.read(20))
            a = np.frombuffer(p.stdout.read(w * h * 4), np.uint8).reshape(h, w, 4)
            a = a[::-1] if up else a
            layers.append((x, y, a[..., [2, 1, 0, 3]]))
        yield (None if mx == -1 and my == -1 else (mx, my)), typed, layers
    if p.wait():
        sys.exit('the scene was not made')


def lay(im, x, y, a, level=1.0):
    """premultiplied a over the picture im at x, y"""
    H, W = im.shape[:2]
    h, w = a.shape[:2]
    x0, y0, x1, y1 = max(x, 0), max(y, 0), min(x + w, W), min(y + h, H)
    if x1 <= x0 or y1 <= y0:
        return
    q = a[y0 - y:y1 - y, x0 - x:x1 - x].astype(np.float32) * level
    part = im[y0:y1, x0:x1]
    im[y0:y1, x0:x1] = np.clip(part * (1 - q[..., 3:] / 255) + q[..., :3], 0, 255)


def paint(W, H, top, bottom):
    k = np.linspace(0, 1, H)[:, None, None]
    return np.broadcast_to(np.array(top, np.float32) * (1 - k) + np.array(bottom, np.float32) * k, (H, W, 3)).astype(np.uint8).copy()


def night(W, H, floor=True):
    """a corner of a room at night, drawn"""
    im = paint(W, H, (27, 29, 40), (42, 43, 56))
    y, x = np.mgrid[0:H, 0:W]
    glow = np.exp(-(((x - W * .3) / (W * .35)) ** 2 + ((y - H * .25) / (H * .45)) ** 2))
    return np.clip(im + glow[..., None] * np.array([14, 12, 8.]), 0, 255).astype(np.uint8)


def font(size, mono=False, bold=False):
    for f in (('consolab.ttf' if bold else 'consola.ttf') if mono else ('segoeuib.ttf' if bold else 'segoeui.ttf'), 'DejaVuSansMono.ttf' if mono else 'DejaVuSans.ttf'):
        try:
            return ImageFont.truetype(f, size)
        except OSError:
            pass
    return ImageFont.load_default(size)


ARROW = [(0, 0), (0, 19), (4.5, 15), (7.5, 22), (10.5, 20.6), (7.6, 14), (13.5, 14)]


def arrow(im, at, k=1.3):
    ImageDraw.Draw(im).polygon([(at[0] + u * k, at[1] + v * k) for u, v in ARROW], (250, 250, 250), (20, 20, 20))


def small(name, seed):
    """house.gif, on a light wall: a small piece of the screen, enlarged by a whole number"""
    w, h, k = 320, 180, 4
    base = paint(w, h, (242, 240, 234), (242, 240, 234))
    mp4 = os.path.join(films(), name + '.mp4')
    v = encoder(mp4, w * k, h * k, 30)
    for mouse, _, layers in scene(name, seed=seed):
        im = base.copy()
        for i, (x, y, a) in enumerate(layers):
            # the silk as strong as the program shows it at a first start
            lay(im, x, y, a, 165 / 255 if i == 0 else 1.0)
        big = Image.fromarray(im).resize((w * k, h * k), Image.NEAREST)
        if mouse:
            arrow(big, (mouse[0] * k, mouse[1] * k), 1.8)
        v.stdin.write(big.tobytes())
    v.stdin.close()
    v.wait()
    gif(mp4, os.path.join(DOCS, name + '.gif'), w * 2)
    sheet(mp4, name, 16)


def cellar(name, scene_name, seed, most):
    """cellar.gif and cellar-fly.gif, on a dark wall, twice the size: a window close round the spider that follows it
    softly, over faint specks that stay where they are on the wall. They come out of the dark and go back into it, so
    that the film begins again without a jump"""
    W, H = 500, 380
    frames, aims, bodies = [], [], []
    for mouse, told, layers in scene(scene_name, seed=seed):
        body = np.array(divmod(told, 10000), float)
        bodies.append(body)
        # between the spider and the fly while both are about
        fly = [np.array((x + a.shape[1] / 2, y + a.shape[0] / 2)) for x, y, a in layers[1:] if a[..., 3].any()]
        aims.append((body + fly[0]) / 2 if fly else body)
        frames.append((mouse, layers))
    aims = np.array(aims)
    soft = np.exp(-0.5 * (np.arange(-40, 41) / 16.0) ** 2)
    soft /= soft.sum()
    path = np.stack([np.convolve(np.pad(aims[:, i], 40, 'edge'), soft, 'valid') for i in (0, 1)], 1)
    # never so far behind that a leg leaves the picture
    reach = np.array((W / 2 - 125, H / 2 - 115))
    path = np.clip(path, np.array(bodies) - reach, np.array(bodies) + reach)
    mp4 = os.path.join(films(), name + '.mp4')
    v = encoder(mp4, W * 2, H * 2, 25)
    wall = np.array((34, 36, 48), np.uint8)
    cut = 0
    for i, ((mouse, layers), c) in enumerate(zip(frames, path)):
        left, upper = int(round(c[0])) - W // 2, int(round(c[1])) - H // 2
        im = np.empty((H, W, 3), np.uint8)
        im[:] = wall
        for y in range((-upper) % 48, H - 1, 48):
            shift = 24 if ((y + upper) // 48) % 2 else 0
            for x in range((shift - left) % 48, W - 1, 48):
                im[y:y + 2, x:x + 2] = wall + 16
        for x, y, a in layers:
            lay(im, x - left, y - upper, a)
        # whatever of the spider is in the outermost points, apart from its thread at the top, is counted
        x, y, a = layers[0]
        ys, xs = np.nonzero(a[..., 3] > 60)
        ys, xs = ys + y - upper, xs + x - left
        cut += int(((xs < 0) | (xs >= W) | (ys >= H)).any())
        big = Image.fromarray(im).resize((W * 2, H * 2), Image.NEAREST)
        if mouse:
            arrow(big, ((mouse[0] - left) * 2, (mouse[1] - upper) * 2), 2.6)
        k = min((i + 1) / 10, (len(frames) - i) / 10, 1)
        v.stdin.write(Image.blend(Image.new('RGB', big.size, tuple(int(q) for q in wall)), big, k).tobytes())
    v.stdin.close()
    v.wait()
    print(name, 'frames with the spider over the side or bottom edge:', cut)
    # every picture of the whirl, 25 a second
    gif(mp4, os.path.join(DOCS, name + '.gif'), W * 2, rates=((25, W * 2, 64), (25, W * 2, 32), (25, W * 2, 16), (25, W * 3 // 2, 32), (25, W, 64), (25, W, 32), (20, W, 24)), most=most)
    sheet(mp4, name, 32)


TEXT = ['Notes on the garden', '', 'The tomatoes by the south wall did well this year, and the', 'beans climbed higher than the fence. Next spring I will try']
TYPED = 'two rows of peas, move the mint into a pot and leave the corner to the spiders.'


def typing():
    back = paint(1280, 720, (196, 210, 222), (226, 218, 204))
    im = Image.fromarray(back)
    shade = Image.new('L', (1280, 720))
    ImageDraw.Draw(shade).rounded_rectangle([126, 116, 1154, 652], 16, 90)
    im.paste((60, 66, 80), mask=shade.filter(ImageFilter.GaussianBlur(20)))
    q = ImageDraw.Draw(im)
    q.rounded_rectangle([130, 100, 1150, 636], 12, (252, 252, 250))
    q.rounded_rectangle([130, 100, 1150, 142], 12, (230, 230, 228))
    for i in range(3):
        q.ellipse([1116 - i * 26, 114, 1130 - i * 26, 128], (178, 178, 176))
    q.text((150, 110), 'notes.txt', (96, 96, 96), font(17))
    mono = font(20, mono=True)
    wide = mono.getlength('m')
    for n, line in enumerate(TEXT):
        for i, c in enumerate(line):
            q.text((170 + i * 11, 228 + n * 32), c, (70, 70, 68), mono)
    mp4 = os.path.join(films(), 'typing.mp4')
    v = encoder(mp4)
    for i, (_, typed, layers) in enumerate(scene('typing', seed=int(os.environ.get('SEED_TYPING', 3)))):
        page = im.copy()
        d = ImageDraw.Draw(page)
        # one letter every 11 pixels: where the program is told the cursor is
        for j, c in enumerate(TYPED[:typed]):
            d.text((170 + j * 11, 360), c, (30, 30, 30), mono)
        if (i // 16) % 2 == 0 or typed:
            d.rectangle([170 + typed * 11, 361, 171 + typed * 11, 383], (20, 20, 20))
        a = np.array(page)
        for x, y, l in layers:
            lay(a, x, y, l)
        v.stdin.write(a.tobytes())
    v.stdin.close()
    v.wait()
    gif(mp4, os.path.join(DOCS, 'typing.gif'), flags='lanczos')
    sheet(mp4, 'typing')


def standing(kind, behind):
    """one animal cut to itself, and where the middle of its canvas is"""
    _, _, [(_, _, a)] = next(scene('still', NAMES[kind], 77 if kind != 2 else 12, BEHIND=str(behind)))
    ys, xs = np.nonzero(a[..., 3] > 24)
    return a[ys.min():ys.max() + 1, xs.min():xs.max() + 1]


def crowd():
    W, H = 1600, 900
    im = np.asarray(night(W, H)).copy()
    light = Image.new('RGB', (W, H))
    light.paste((244, 243, 239), [800, 0, W, H])
    im[:, 800:] = np.asarray(light)[:, 800:]
    _, _, [widow, funnel, bug] = next(scene('webs'))
    lay(im, 0, 0, widow[2], 0.75)
    h, w = funnel[2].shape[:2]
    lay(im, W - w, H - h, funnel[2], 165 / 255)
    # where the middle of each comes: the big ones apart, the small ones beside the tarantula
    places = [(360, 560), (1070, 250), (640, None), (1340, 500), (240, 250), (960, 680), (1400, 775), (1220, 110)]
    for kind, (cx, cy) in enumerate(places):
        a = standing(kind, 0.1 if cx < 800 else 0.9)
        # by the middle of the animal itself, not of it with its shadow
        ys, xs = np.nonzero(a[..., 3] > 200)
        lay(im, cx - int(xs.min() + xs.max()) // 2, 0 if cy is None else cy - int(ys.min() + ys.max()) // 2, a)
    for x, y in ((640, 470), (1010, 450), (130, 760)):
        lay(im, x, y, bug[2])
    Image.fromarray(im).save(os.path.join(DOCS, 'crowd.png'), optimize=True)


def kinds():
    cut = [[standing(k, b) for k in range(8)] for b in (0.1, 0.9)]
    wide = [max(cut[0][k].shape[1], cut[1][k].shape[1], int(font(19).getlength(LABELS[k]))) + 26 for k in range(8)]
    # the thread is long: it counts only from where the widow on it begins
    a = cut[1][2]
    body = a.shape[0] - int(np.argmax((a[..., 3] > 200).sum(1) > 24))
    tall = max(body + 34, max(a.shape[0] for k, a in enumerate(cut[0]) if k != 2)) + 30
    rows = tall + 46
    W = sum(wide) + 20
    im = np.asarray(paint(W, rows * 2, (30, 32, 43), (30, 32, 43))).copy()
    im[rows:] = (244, 243, 239)
    for r in range(2):
        x = 10
        for k, a in enumerate(cut[r]):
            h, w = a.shape[:2]
            if k == 2:
                # its thread comes from the upper edge; what does not fit is cut off the thread
                a = a[max(h - tall, 0):]
                h = a.shape[0]
                lay(im, x + (wide[k] - w) // 2, r * rows, a[:, :])
            else:
                lay(im, x + (wide[k] - w) // 2, r * rows + (tall - h) // 2, a)
            x += wide[k]
    out = Image.fromarray(im)
    q = ImageDraw.Draw(out)
    for r in range(2):
        x = 10
        for k in range(8):
            q.text((x + (wide[k] - font(19).getlength(LABELS[k])) / 2, r * rows + tall + 6), LABELS[k], (190, 188, 182) if r == 0 else (90, 90, 88), font(19))
            x += wide[k]
    out.save(os.path.join(DOCS, 'kinds.png'), optimize=True)


def settings():
    tmp = tempfile.mkdtemp()
    for tongue, name in ((3, 'settings'), (2, 'settings-uk')):
        run([EXE, '--panel', os.path.join(tmp, name), 'tarantula'], TONGUE=str(tongue), UNIT='48')
        Image.open(os.path.join(tmp, name + '1.bmp')).convert('RGB').save(os.path.join(DOCS, name + '.png'), optimize=True)


def film():
    subprocess.run([sys.executable, os.path.join(HERE, 'film.py'), EXE, FF, films()], check=True, creationflags=LOW)
    docs('walk.gif', 'real.gif', 'dances.gif', 'spiders.mp4')
    for n in ('walk', 'real', 'dances', 'spiders'):
        sheet(os.path.join(FILMS, n + '.mp4'), n, 24 if n == 'spiders' else 16)


def hunt():
    for kind, name in (('4', 'hunt'), ('0', 'grab'), ('5', 'huntsman')):
        subprocess.run([sys.executable, os.path.join(HERE, 'hunt.py'), EXE, FF, films()], check=True, env=dict(os.environ, KIND=kind), creationflags=LOW)
        docs(name + '.gif')
        sheet(os.path.join(FILMS, name + '.mp4'), name)


ALL = dict(film=film, hunt=hunt, house=lambda: small('house', int(os.environ.get('SEED_HOUSE', 3))), cellar=lambda: cellar('cellar', 'cellar', int(os.environ.get('SEED_CELLAR', 3)), 2_190_000), meal=lambda: cellar('cellar-fly', 'meal', int(os.environ.get('SEED_MEAL', 6)), 2_690_000), typing=typing, crowd=crowd, kinds=kinds, settings=settings)

if __name__ == '__main__':
    FF = sys.argv[1]
    build()
    for what in sys.argv[2:] or list(ALL):
        ALL[what]()
        print(what, 'done', flush=True)
