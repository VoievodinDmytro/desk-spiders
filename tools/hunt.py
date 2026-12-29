# Makes the films of the hunts: the program gives the frames and the sound (--promo), this puts them on a drawn light desktop.
# hunt.py <the program> <ffmpeg> <folder> [seed] [a second mp4 with the sound]
# KIND=4 (the default): the jumper's leap, hunt.mp4 and hunt.gif. KIND=0: the tarantula's grab and once more four times slower, grab.*
# KIND=5: the huntsman freezes, crouches, runs and takes it, huntsman.*
import os, subprocess, sys, tempfile
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont
from film import LOW_PRIORITY
EXE, FF, OUT = sys.argv[1:4]
KIND = int(os.environ.get('KIND', '4'))
# name, seed of the take, pixels in one unit: all of the spider and of its leap fits the picture
NAME, TAKE, UNIT, SKIP = {0: ('grab', '34', '70', 190), 4: ('hunt', '40', '48', 0), 5: ('huntsman', '39', '50', 0)}[KIND]
SEED = sys.argv[4] if len(sys.argv) > 4 else TAKE
SKIP = int(os.environ.get('SKIP', SKIP))  # frames at the start left out: the fly only flies about
W, H, FPS = 1280, 720, 60
GIF = 15 if KIND == 0 else 20  # the longest one has to stay under 3 MB
LOOK = dict(os.environ, KIND=str(KIND), UNIT=UNIT, SKIN='0')  # its own colours show on a light desktop
def run(*a):
    subprocess.run([FF, '-y', '-loglevel', 'error', *a], check=True, creationflags=LOW_PRIORITY)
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
base = light().astype(np.uint16)
# when things happen and where: the program says so before the film is made
said = subprocess.run([EXE, '--promo', wav, SEED], env=dict(LOOK, PROBE='1'), capture_output=True, text=True, check=True, creationflags=LOW_PRIORITY).stdout
def told(word):
    return next(([float(x) for x in l.split()[1:4] if x.replace('.', '').isdigit()] for l in said.split('\n') if l.startswith(word + ' ')), None)
# the tarantula's grab is over in a third of a second: the frames of it are kept and shown again, nearer and slower
grab = told('grab') if KIND == 0 else None
first = int(told('lunge')[0]) - 10 if grab else 0
kept = []
reach = [W, H, 0, 0]  # what the spider takes up over those frames
def again():
    w = min(max(reach[2] - reach[0] + 80, (reach[3] - reach[1] + 80) * W // H, 700), W)
    h = w * H // W
    x, y = min(max((reach[0] + reach[2] - w) // 2, 0), W - w), min(max((reach[1] + reach[3] - h) // 2, 0), H - h)
    for im in kept:
        big = Image.fromarray(im).crop((x, y, x + w, y + h)).resize((W, H), Image.LANCZOS)
        ImageDraw.Draw(big).text((40, 34), '4x slower', fill=(70, 74, 90), font=ImageFont.load_default(40))
        data = big.tobytes()
        for _ in range(4):
            v.stdin.write(data)
    return 4 * len(kept)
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
    if n >= SKIP:
        v.stdin.write(im.tobytes())
    if grab and first <= n < first + 44:
        kept.append(np.array(im))
        ys, xs = np.nonzero(q[..., 3] > 200)
        reach[:] = min(reach[0], xs.min()), min(reach[1], ys.min()), max(reach[2], xs.max()), max(reach[3], ys.max())
    n += 1
if grab:
    n += again()
v.stdin.close()
if v.wait() or p.wait():
    sys.exit('the film was not made')
run('-i', mp4, '-filter_complex', f'fps={GIF},scale=720:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=128:stats_mode=diff[p];[b][p]paletteuse=dither=none:diff_mode=rectangle', '-loop', '0', os.path.join(OUT, NAME + '.gif'))
if len(sys.argv) > 5:
    run('-i', mp4, '-i', wav, '-c:v', 'copy', '-c:a', 'aac', '-b:a', '160k', '-shortest', sys.argv[5])
print(n - SKIP, 'frames,', (n - SKIP) / FPS, 's')
