# Makes the preview: the program gives frames (--film), this puts them on a drawn desktop. Nothing is taken from the screen.
# film.py <the program> <ffmpeg> <folder>      film.py <the program> - <folder> <scene>   four stills of one scene
# Writes walk, real and dances (.mp4 and .gif) and spiders.mp4 with all of them. Run it through little.py: it makes a
# program whose --film has the letters and the size of a first start.
import os, struct, subprocess, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
LOW_PRIORITY = 0x4000 if os.name == 'nt' else 0
EXE, FF, OUT = sys.argv[1:4]; W, H = 1920, 1080; VW, VH = 1280, 720; FPS = 30
# title, animal, skin, seed, seconds, corner of the view, events
SCENES = [
    ('walk', 'desk', 0, 7, 9.0, (330, 190), ['c0.1,.30,.62', 'c1.2,.42,.45', 'c3.4,.69,.52', 'l4.2,.9']),
    ('thread', 'thread', 0, 4, 6.5, (300, 0), ['c0.1,.40,.45', 'd2.6']),
    ('wait', 'desk', 0, 5, 7.0, (330, 190), ['l0,.9', 'c0.1,.30,.55', 'c0.3,.64,.50', 'c3.5,.36,.60']),
    ('leap', 'jump', 0, 3, 6.0, (330, 190), ['l0,.9', 'c0.1,.62,.50', 'c2.0,.32,.48', 'c4.0,.62,.62']),
    ('stick', 'harvest', 0, 9, 4.0, (625, 335), ['c0.0,.45,.55', 'm0.8,1']),
    ('crab', 'hunts', 1, 9, 4.0, (625, 335), ['c0.0,.45,.55', 'm0.8,2']),
    ('rat', 'harvest', 5, 9, 4.0, (625, 335), ['c0.0,.45,.55', 'm0.8,3']),
    ('cat', 'desk', 2, 9, 4.0, (625, 335), ['c0.0,.45,.55', 'm0.8,4']),
]
SKIP = dict(stick=1.0, crab=1.0, rat=1.0, cat=1.0)
def desktop():
    y, x = np.mgrid[0:H, 0:W]; k = (y / H)[..., None]; sky = np.array([10, 13, 28.]) * (1 - k) + np.array([52, 60, 92.]) * k; d = np.hypot(x - 420, y - 250); sky += (np.exp(-(d / 260) ** 2) * 46)[..., None] * [.8, .9, 1.]; sky += (np.clip(58 - d, 0, 1.5) / 1.5 * 150)[..., None] * [1, .98, .9]
    r = np.random.default_rng(3)
    for n, (base, amp, c) in enumerate(((760, 110, (34, 40, 64)), (860, 90, (22, 26, 44)), (960, 60, (11, 13, 24)))): t = np.arange(W); h = base - amp * sum(np.sin(t * f + r.random() * 6) * a for f, a in ((.0031, .6), (.0083, .3), (.021, .12), (.057, .05))); m = np.clip(y - h, 0, 1)[..., None]; sky = sky * (1 - m) + np.array(c) * m
    for _ in range(220): a, b = r.integers(0, W), r.integers(0, 620); sky[b, a] += r.random() * 110
    im = Image.fromarray(np.clip(sky, 0, 255).astype('u1')); 
    for box, fill, bar in (((1130, 300, 1800, 900), (246, 246, 243), (225, 225, 222)),): 
        sh = Image.new('L', (W, H)); ImageDraw.Draw(sh).rounded_rectangle([box[0] - 4, box[1] + 10, box[2] + 4, box[3] + 22], 14, 150); im.paste((0, 0, 0), mask=sh.filter(ImageFilter.GaussianBlur(20))); q = ImageDraw.Draw(im); q.rounded_rectangle(box, 10, fill); q.rounded_rectangle([box[0], box[1], box[2], box[1] + 38], 10, bar); q.rectangle([box[0], box[1] + 28, box[2], box[1] + 38], bar)
        for i in range(3): q.ellipse([box[2] - 30 - i * 24, box[1] + 13, box[2] - 18 - i * 24, box[1] + 25], (175, 175, 172))
        for i in range(17): 
            if i % 6 != 5: q.rounded_rectangle([box[0] + 48, box[1] + 76 + i * 29, box[0] + 48 + (300 if i == 0 else 380 + int(r.random() * 180)) * (.5 if i % 6 == 4 else 1), box[1] + (90 if i == 0 else 84) + i * 29], 4, (120, 120, 118) if i == 0 else (208, 208, 204))
    return np.asarray(im)
ARROW = [(0, 0), (0, 19), (4.5, 15), (7.5, 22), (10.5, 20.6), (7.6, 14), (13.5, 14)]
def cursor(im, t, clicks):
    if not clicks: return
    q = ImageDraw.Draw(im, 'RGBA'); k = [(-1., clicks[0][1] + 160, clicks[0][2] + 260)] + clicks; i = max(j for j in range(len(k)) if k[j][0] <= t) if t >= -1 else 0; a, b = k[i], k[min(i + 1, len(k) - 1)]; go = 1 if b is a else min(1, max(0, (t - (b[0] - .7)) / .65)); go = go * go * (3 - 2 * go); x, y = a[1] + (b[1] - a[1]) * go, a[2] + (b[2] - a[2]) * go
    for c in clicks:
        if 0 <= t - c[0] < .45: r = 6 + (t - c[0]) * 60; q.ellipse([c[1] - r, c[2] - r, c[1] + r, c[2] + r], outline=(255, 170, 90, int(230 * (1 - (t - c[0]) / .45))), width=3)
    p = [(x + u, y + v) for u, v in ARROW]; q.polygon(p, (250, 250, 250, 255), (20, 20, 20, 255))
def frames(s, base):
    name, kind, skin, seed, secs, (vx, vy), ev = s; p = subprocess.Popen([EXE, '--film', kind, str(secs), str(skin), str(seed), *ev], stdout=subprocess.PIPE, creationflags=LOW_PRIORITY, env=dict(os.environ, JERKS='1') if name in ('wait', 'leap') else None); clicks = [(float(a), float(b) * W, float(c) * H) for a, b, c in (e[1:].split(',') for e in ev if e[0] == 'c')] if name in ('walk', 'thread', 'wait', 'leap') else []; i = 0
    while len(h := p.stdout.read(16)) == 16:
        x, y, a, b = struct.unpack('<4i', h); px = np.frombuffer(p.stdout.read(a * b * 4), 'u1').reshape(b, a, 4)[::-1]; t = i / FPS; i += 1
        if t < SKIP.get(name, 0): continue
        im = base.copy(); near = name in SKIP; x0, y0, x1, y1 = max(x, 0), max(y, 0), min(x + a, W), min(y + b, H); q = px[y0 - y:y1 - y, x0 - x:x1 - x].astype('f4'); im[y0:y1, x0:x1] = np.clip(im[y0:y1, x0:x1] * (1 - q[..., 3:] / 255) + q[..., 2::-1], 0, 255).astype('u1'); im = Image.fromarray(im); cursor(im, t, clicks); yield im.crop((vx, vy, vx + VW // 2, vy + VH // 2)) if near else im.crop((vx, vy, vx + VW, vy + VH))
    p.wait()
# the films: what each is made of
FILMS = dict(walk=('walk', 'thread'), real=('wait', 'leap'), dances=('stick', 'crab', 'rat', 'cat'))
def encoder(name, w, h):
    return subprocess.Popen([FF, '-y', '-loglevel', 'error', '-f', 'rawvideo', '-pix_fmt', 'rgb24', '-s', f'{w}x{h}', '-r', str(FPS), '-i', '-', '-c:v', 'libx264', '-crf', '20', '-preset', 'medium', '-threads', '2', '-pix_fmt', 'yuv420p', '-movflags', '+faststart', os.path.join(OUT, name + '.mp4')], stdin=subprocess.PIPE, creationflags=LOW_PRIORITY)
def gif(name, flags):
    for fps, w, colours in ((20, 640, 128), (15, 640, 96), (12, 640, 64), (10, 480, 64)):
        subprocess.run([FF, '-y', '-loglevel', 'error', '-i', os.path.join(OUT, name + '.mp4'), '-filter_complex', f'fps={fps},scale={w}:-1:flags={flags},split[a][b];[a]palettegen=max_colors={colours}:stats_mode=diff[p];[b][p]paletteuse=dither=none:diff_mode=rectangle', '-loop', '0', os.path.join(OUT, name + '.gif')], check=True, creationflags=LOW_PRIORITY)
        if os.path.getsize(os.path.join(OUT, name + '.gif')) < 3_000_000:
            break
if __name__ == '__main__':
    base = desktop()
    if FF == '-':
        for s in SCENES:
            if s[0] == sys.argv[4]: f = list(frames(s, base)); n = len(f); print(s[0], n); im = Image.new('RGB', (VW, VH)); [im.paste(f[min(n - 1, int(n * k))].resize((VW // 2, VH // 2), 3), (j % 2 * VW // 2, j // 2 * VH // 2)) for j, k in enumerate((.12, .4, .65, .97))]; im.save(os.path.join(OUT, s[0] + '.png'))
    else:
        whole = encoder('spiders', VW, VH)
        for name, parts in FILMS.items():
            v = encoder(name, VW, VH)
            for s in SCENES:
                if s[0] not in parts:
                    continue
                for f in frames(s, base):
                    data = (f.resize((VW, VH), 0) if s[0] in SKIP else f).tobytes()  # the dances, letter for letter
                    v.stdin.write(data)
                    whole.stdin.write(data)
            v.stdin.close()
            v.wait()
            gif(name, 'neighbor' if name == 'dances' else 'lanczos')
        whole.stdin.close()
        whole.wait()
