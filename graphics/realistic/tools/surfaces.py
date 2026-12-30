"""Tileable surfaces made from numbers. Each returns {'color': path, 'normal': path, 'arm': path}."""
from pathlib import Path
import tempfile

import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter
from scipy.spatial import cKDTree

TMP = Path(tempfile.mkdtemp(prefix='surfaces-'))


def rgb(h):
    return np.array([int(h[i:i + 2], 16) for i in (0, 2, 4)]) / 255


def blur(r, n, sy, sx=None):
    """Smooth random field that repeats at the edges, mean 0 and spread 1."""
    a = gaussian_filter(r.standard_normal((n, n)), (sy, sx or sy), mode='wrap')
    return (a - a.mean()) / (a.std() + 1e-9)


def cells(r, n, count, stretch=1., warp=0.):
    """Distance to the nearest cell and to its border, plus one random value per cell. `stretch` > 1 makes tall cells."""
    box = np.array([n / stretch, n])
    p = r.uniform(0, 1, (count, 2)) * box
    g = np.stack(np.mgrid[0:n, 0:n], -1).astype(float)
    if warp:
        g[..., 0] += blur(r, n, n / 25) * warp * stretch
        g[..., 1] += blur(r, n, n / 25) * warp
    g[..., 0] /= stretch
    d, i = cKDTree(p, boxsize=box).query((g % box).reshape(-1, 2) % box, k=2)
    unit = np.sqrt(box.prod() / count)
    return (d[:, 0] / unit).reshape(n, n), ((d[:, 1] - d[:, 0]) / unit).reshape(n, n), r.random(count)[i[:, 0]].reshape(n, n)


def save(name, col, h, rough, relief=6., metal=0.):
    """`h` is height in tile-independent units; `relief` scales the slope."""
    n = len(h)
    gx, gy = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) / 2, (np.roll(h, -1, 0) - np.roll(h, 1, 0)) / 2
    k = relief * n / 1024
    nr = np.dstack([-gx * k, gy * k, np.ones_like(h)])
    nr /= np.linalg.norm(nr, axis=2, keepdims=True)
    ao = np.clip(1 + .35 * (h - gaussian_filter(h, n / 60, mode='wrap')), .35, 1)
    out = {}
    for kind, a in (('color', np.clip(col, 0, 1)), ('normal', nr * .5 + .5),
                    ('arm', np.dstack([ao, np.clip(np.broadcast_to(rough, h.shape), .04, 1), np.full_like(h, metal)]))):
        out[kind] = TMP / f'{name}-{kind}.png'
        Image.fromarray((a * 255).astype('uint8')).save(out[kind])
    return out


def ramp(t, *hexes):
    t = np.clip(t, 0, 1) * (len(hexes) - 1)
    i = np.minimum(t.astype(int), len(hexes) - 2)
    c = np.array([rgb(h) for h in hexes])
    return c[i] + (c[i + 1] - c[i]) * (t - i)[..., None]


def bark(name, colors=('2b231c', '5d5044', '8d8072'), count=170, stretch=4.5, crack=.28, depth=1., moss=0., seed=1, n=1024, rough=.88):
    """Ridged bark: tall plates split by deep, wandering cracks."""
    r = np.random.default_rng(seed)
    _, e, v = cells(r, n, count, stretch, n / 90)
    _, e2, v2 = cells(r, n, count * 7, stretch * .8, n / 160)
    plate = np.clip(e / crack, 0, 1) ** .6
    fibre, fine, low = blur(r, n, n / 60, n / 420), blur(r, n, 2.2, .9), blur(r, n, n / 9)
    h = plate * (1 + .3 * v) + .22 * np.clip(e2 / .3, 0, 1) + .07 * fibre + .035 * fine
    c = ramp(.12 + .52 * plate + .2 * (v - .5) + .06 * fibre + .05 * fine + .05 * low, *colors)
    if moss:
        m = np.clip((low + .5 * blur(r, n, n / 60) - 1.4 + moss * 2) * .7, 0, .75) * (.4 + .6 * plate)
        c = c + (rgb('5c6a33') * (.8 + .1 * fine[..., None]) - c) * m[..., None]
    return save(name, c, h * depth, rough + .04 * fine, 9)


def birch(name='birch', seed=2, n=1024):
    """Pale papery bark with dark sideways marks and a few black scars."""
    r = np.random.default_rng(seed)
    low, band, fine = blur(r, n, n / 10), blur(r, n, n / 130, n / 14), blur(r, n, 1, 3)
    marks = np.clip((blur(r, n, n / 380, n / 38) - 1.75) * 2.2, 0, 1)
    scar = np.clip((blur(r, n, n / 34, n / 20) + .35 * blur(r, n, n / 150, n / 60) - 2.25) * 3, 0, 1)
    c = ramp(.62 + .13 * band + .1 * low + .03 * fine, 'a08c78', 'd6cec2', 'efebe3')
    c = c + (rgb('4a4038') - c) * marks[..., None] * .8
    c = c + (rgb('1f1b18') - c) * scar[..., None] * (.8 + .1 * fine[..., None]).clip(0, 1)
    return save(name, c, .12 * band - .35 * marks + .5 * scar * (1 + .5 * blur(r, n, 3)) + .02 * fine, .62 + .25 * scar, 8)


def smooth_bark(name, colors=('4d463d', '7c7467', 'a39b8c'), rings=.0, seed=3, n=1024, rough=.75):
    """Thin, mostly smooth bark, with sideways rings or pores if asked."""
    r = np.random.default_rng(seed)
    low, mid, fine = blur(r, n, n / 8), blur(r, n, n / 40, n / 60), blur(r, n, 1.5)
    ring = np.clip(blur(r, n, n / 260, n / 22) - 1.1, 0, 2)
    lichen = np.clip((blur(r, n, n / 34) - 1.4) * 2, 0, 1)
    c = ramp(.45 + .14 * low + .08 * mid + .04 * fine - .22 * ring * rings, *colors)
    c = c + (rgb('a9ad98') - c) * lichen[..., None] * .45
    return save(name, c, .14 * mid + .05 * fine + .3 * ring * rings + .05 * lichen, rough, 7)


def palm_trunk(name='palm-trunk', colors=('4b4034', '84765f', 'a99b82'), rings=9, seed=4, n=1024):
    """Ringed leaf scars with vertical fibre."""
    r = np.random.default_rng(seed)
    y = np.mgrid[0:n, 0:n][0] / n * rings + .10 * blur(r, n, n / 16, n / 6)
    f = y - np.floor(y)
    fibre, fine = blur(r, n, n / 24, 1.6), blur(r, n, 1.2)
    lip = np.exp(-((f - .08) / .06) ** 2)
    c = ramp(.42 + .3 * f + .09 * fibre + .03 * fine - .45 * lip, *colors)
    return save(name, c, .8 * f - .8 * lip + .08 * fibre, .85, 7)


def terracotta(name='terracotta', seed=5, n=1024):
    r = np.random.default_rng(seed)
    low, throw, fine = blur(r, n, n / 8), blur(r, n, n / 300, n / 3), blur(r, n, 1.1)
    bloom = np.clip((blur(r, n, n / 22) + .4 * blur(r, n, n / 90) - .3) * .22, 0, .42)
    pits = np.clip(blur(r, n, 1.8) - 2.5, 0, 1)
    c = ramp(.5 + .13 * low + .07 * throw + .05 * fine, '8d4a2c', 'b4663f', 'c88058')
    c = c + (rgb('d9c5b0') - c) * bloom[..., None]
    return save(name, c * (1 - .4 * pits[..., None]), .05 * throw + .03 * fine - .5 * pits + .04 * bloom, .84 + .06 * bloom, 8)


def concrete(name='concrete', seed=6, n=1024, colors=('8b8983', 'a9a7a1', 'bebcb6')):
    r = np.random.default_rng(seed)
    low, mid, fine = blur(r, n, n / 7), blur(r, n, n / 45), blur(r, n, .9)
    d, _, v = cells(r, n, 260)
    holes = np.clip((.09 * v ** 3 + .015 - d) * 60, 0, 1) * (v > .45)
    c = ramp(.5 + .15 * low + .08 * mid + .06 * fine, *colors) * (1 - .55 * holes[..., None])
    return save(name, c, .05 * mid + .025 * fine - .8 * holes, .8 + .03 * mid, 7)


def soil(name='soil', seed=7, n=1024):
    """Crumbly potting mix with bark chips and white perlite."""
    r = np.random.default_rng(seed)
    h, tone = np.zeros((n, n)), np.zeros((n, n))
    for count, amp in ((500, 1.), (2600, .55), (9000, .3)):
        d, _, v = cells(r, n, count, 1, n / 120)
        lump = np.clip(1 - d * 1.5, 0, 1) ** .7 * (.4 + v)
        h += lump * amp
        tone += (v - .5) * amp
    c = ramp(.3 + .2 * tone + .16 * (h - h.mean()) + .04 * blur(r, n, 1), '1a120c', '3d2c1f', '6a5039')
    d, _, v = cells(r, n, 700, 1, n / 160)
    p = np.clip((.30 * v - d) * 9, 0, 1) * (v > .82)
    c = c + (rgb('d8d3c8') - c) * p[..., None]
    return save(name, c, h + p * .9, .93, 9)


def wood(name='oak', colors=('8a6139', 'b58a5a', 'cfa878'), rings=11, seed=8, n=1024, rough=.5):
    """Long grain along the picture's height, with pores and cathedral arches."""
    r = np.random.default_rng(seed)
    x = np.mgrid[0:n, 0:n][1] / n
    f = x * rings + .55 * blur(r, n, n / 4, n / 9) + .1 * blur(r, n, n / 7, n / 60)
    ring = .5 + .5 * np.sin(2 * np.pi * f)
    pore = np.clip(blur(r, n, n / 40, .8) - 1.1, 0, 2) * (.35 + .65 * ring)
    fibre = blur(r, n, n / 12, 1.3)
    c = ramp(.55 + .26 * (ring ** 2 - .4) + .07 * fibre + .08 * blur(r, n, n / 5), *colors) * (1 - .22 * pore[..., None])
    return save(name, c, .04 * fibre - .22 * pore, rough + .06 * pore, 5)
