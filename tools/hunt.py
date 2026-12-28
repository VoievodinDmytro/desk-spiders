# Makes the film of a hunt: the program gives the frames and the sound (--promo), this puts them on the drawn desktop of film.py.
# hunt.py <the program> <ffmpeg> <folder for hunt.mp4 and hunt.gif> [seed] [a second mp4 with the sound]
# KIND=5 hunt.py ...: the huntsman's film, huntsman.mp4 and huntsman.gif, on a light desktop
import os, subprocess, sys, tempfile
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
from film import desktop, ARROW, LOW_PRIORITY
EXE, FF, OUT = sys.argv[1:4]
HUNTSMAN = os.environ.get('KIND') == '5'
NAME = 'huntsman' if HUNTSMAN else 'hunt'
SEED = sys.argv[4] if len(sys.argv) > 4 else '12' if HUNTSMAN else '20'
W, H, FPS = 1280, 720, 60
LOOK = dict(os.environ, UNIT='100', SKIN='5')  # big enough to be read in a small window; a bone coloured one shows on the night sky
if HUNTSMAN:
    LOOK = dict(os.environ, UNIT='56', SKIN='0')  # all of it with its long legs fits the picture; its own colours show on a light desktop
def run(*a):
    subprocess.run([FF, '-y', '-loglevel', 'error', *a], check=True, creationflags=LOW_PRIORITY)
# the part of the desktop where the white window only shows its edge
base = desktop()[250:250 + H, 0:W].astype(np.uint16)
wav = os.path.join(tempfile.mkdtemp(), 'hunt.wav')
mp4 = os.path.join(OUT, NAME + '.mp4')
def light():
    y = np.linspace(0, 1, H)[:, None, None]
    im = Image.fromarray(np.broadcast_to(np.array([214, 224, 232.]) * (1 - y) + np.array([236, 230, 220.]) * y, (H, W, 3)).astype(np.uint8))
    shade = Image.new('L', (W, H))
    ImageDraw.Draw(shade).rounded_rectangle([866, 106, 1214, 640], 14, 70)
    im.paste((60, 66, 80), mask=shade.filter(ImageFilter.GaussianBlur(18)))
    q = ImageDraw.Draw(im)
    q.rounded_rectangle([870, 90, 1210, 620], 10, (250, 250, 248))
    q.rounded_rectangle([870, 90, 1210, 128], 10, (228, 228, 226))
    for i in range(3):
        q.ellipse([1180 - i * 24, 103, 1192 - i * 24, 115], (178, 178, 176))
    for i in range(16):
        if i % 6 != 5:
            q.rounded_rectangle([912, 162 + i * 27, 912 + (180 if i == 0 else 130 if i % 6 == 4 else 236 + i * 37 % 40), 170 + i * 27], 4, (150, 150, 148) if i == 0 else (214, 214, 210))
    return np.asarray(im)
# when the huntsman takes fright and where it stands then: the program says so before the film is made
startle = None
if HUNTSMAN:
    base = light().astype(np.uint16)
    said = subprocess.run([EXE, '--promo', wav, SEED], env=dict(LOOK, PROBE='1'), capture_output=True, text=True, check=True, creationflags=LOW_PRIORITY).stdout
    startle = [float(x) for x in next(l for l in said.split('\n') if l.startswith('flee ')).split()[1:]]
def mouse(im, i):
    # it lies still in a corner, then rushes at the spider: the fright is at the frame of startle[0]
    at, x, y = startle
    go = min(1, max(0, (i - at + 14) / 17))
    go = go * go * (3 - 2 * go)
    px, py = 1120 + (x + 30 - 1120) * go, 650 + (y + 40 - 650) * go
    q = ImageDraw.Draw(im)
    q.polygon([(px + u * 1.5, py + v * 1.5) for u, v in ARROW], (250, 250, 250), (20, 20, 20))
p = subprocess.Popen([EXE, '--promo', wav, SEED], env=LOOK, stdout=subprocess.PIPE, creationflags=LOW_PRIORITY)
v = subprocess.Popen([FF, '-y', '-loglevel', 'error', '-f', 'rawvideo', '-pix_fmt', 'rgb24', '-s', f'{W}x{H}', '-r', str(FPS), '-i', '-', '-c:v', 'libx264', '-crf', '20', '-preset', 'medium', '-threads', '2', '-pix_fmt', 'yuv420p', '-movflags', '+faststart', mp4], stdin=subprocess.PIPE, creationflags=LOW_PRIORITY)
n = 0
while len(data := p.stdout.read(W * H * 4)) == W * H * 4:
    q = np.frombuffer(data, np.uint8).reshape(H, W, 4)
    im = base.copy()
    at = q[..., 3] > 0
    s = q[at].astype(np.uint16)
    im[at] = np.minimum(im[at] * (255 - s[:, 3:]) // 255 + s[:, 2::-1], 255)
    im = im.astype(np.uint8)
    if startle:
        im = Image.fromarray(im)
        mouse(im, n)
        im = np.asarray(im)
    v.stdin.write(im.tobytes())
    n += 1
v.stdin.close()
if v.wait() or p.wait():
    sys.exit('the film was not made')
run('-i', mp4, '-filter_complex', 'fps=20,scale=720:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=128:stats_mode=diff[p];[b][p]paletteuse=dither=none:diff_mode=rectangle', '-loop', '0', os.path.join(OUT, NAME + '.gif'))
if len(sys.argv) > 5:
    run('-i', mp4, '-i', wav, '-c:v', 'copy', '-c:a', 'aac', '-b:a', '160k', '-shortest', sys.argv[5])
print(n, 'frames,', n / FPS, 's')
