"""Surfaces for the bedroom set, computed from noise and weave formulas. No photographs or scans go in."""
import functools
import math

import numpy as np
from PIL import Image
from scipy.spatial import cKDTree

PX = 1024


def lin(c):
    """Linear RGB from '#rrggbb'."""
    if isinstance(c, str):
        c = [int(c[i:i+2], 16)/255 for i in (1, 3, 5)]
    c = np.asarray(c, float)
    return np.where(c <= .04045, c/12.92, ((c+.055)/1.055)**2.4)


def srgb(a):
    a = np.clip(a, 0, 1)
    return np.where(a <= .0031308, a*12.92, 1.055*a**(1/2.4)-.055)


@functools.lru_cache(64)
def noise(seed, fx, fy, beta=1.8, px=PX):
    """Tileable noise, unit variance. fx, fy are the coarsest features per tile along u and v."""
    g = np.random.default_rng(seed)
    f = np.fft.fftfreq(px)*px
    k = np.hypot(f[None, :]/fx, f[:, None]/fy)
    amp = np.where(k < .5, 0, 1/np.maximum(k, 1)**beta)
    n = np.fft.ifft2(np.fft.fft2(g.normal(size=(px, px)))*amp).real.astype(np.float32)
    return (n-n.mean())/n.std()


def uv(px=PX):
    v, u = np.mgrid[0:px, 0:px]/px
    return u, v


def cells(seed, n, px=PX, jitter=.9, sx=1.0):
    """Distances to the nearest two of about n*n scattered points, in cell units, and the nearest index."""
    g = np.random.default_rng(seed)
    m = max(1, round(n/sx))
    j, i = np.mgrid[0:n, 0:m]
    p = np.stack([(i+.5+jitter*(g.random((n, m))-.5))/m, (j+.5+jitter*(g.random((n, m))-.5))/n], -1).reshape(-1, 2)
    a = np.array([m, n])
    tiles = np.concatenate([p+(dx, dy) for dx in (-1, 0, 1) for dy in (-1, 0, 1)])
    u, v = uv(px)
    d, ix = cKDTree(tiles*a).query(np.stack([u.ravel(), v.ravel()], 1)*a, k=2, workers=1)
    return d[:, 0].reshape(px, px), d[:, 1].reshape(px, px), (ix[:, 0] % len(p)).reshape(px, px)


def bump(h, depth, size):
    """OpenGL normal map of a height field: `depth` metres high over a (u, v) tile of `size` metres."""
    px = h.shape[0]
    gx = (np.roll(h, -1, 1)-np.roll(h, 1, 1))/2*depth*px/size[0]
    gy = (np.roll(h, -1, 0)-np.roll(h, 1, 0))/2*depth*px/size[1]
    n = np.dstack([-gx, gy, np.ones_like(gx)])
    return n/np.linalg.norm(n, axis=2, keepdims=True)


def mix(a, b, t):
    t = np.clip(t, 0, 1)[..., None]
    return lin(a)*(1-t)+lin(b)*t


def step(a, b, x):
    t = np.clip((x-a)/(b-a), 0, 1)
    return t*t*(3-2*t)


# ---------------------------------------------------------------- materials

class Mat:
    def __init__(self, name, size=(1, 1), colour=None, normal=None, rough=.5, metal=0., occ=None, alpha=None,
                 factor=(1, 1, 1), sheen=None, glass=0., emit=None, px=1024):
        self.__dict__.update(locals())
        del self.self


ALL = {}


def once(f):
    @functools.wraps(f)
    def g(name, *a, **k):
        if name not in ALL:
            ALL[name] = f(name, *a, **k)
        return ALL[name]
    return g


WOODS = {
    # light, dark line, heart shade, rings per tile, pores, figure
    'oak': ('#c39a6b', '#93683c', '#b1844f', 32, .95, .85), 'walnut': ('#7a563b', '#3f281a', '#5d3d28', 30, .8, 1.0),
    'mahogany': ('#6b3a26', '#3b1c12', '#54291a', 18, .5, .8), 'cherry': ('#93603f', '#6b3d25', '#835034', 16, .15, 1.0),
    'pine': ('#dcb27a', '#b0713a', '#cf9c5f', 18, 0, 1.0), 'black': ('#2c2826', '#121010', '#211d1b', 26, .9, 1.0),
    'ash': ('#d6bf9d', '#a98a62', '#cbb08a', 26, .8, .9), 'birch': ('#dcc6a0', '#c2a67b', '#d4bb92', 14, .1, .7),
    'beech': ('#d5ad80', '#b98a5b', '#cda274', 16, .35, .6), 'teak': ('#a8733f', '#6d4322', '#935f31', 20, .5, 1.1)}


@once
def wood(name, kind, rough=.42, seed=0):
    """Plain-sawn boards: wandering growth rings, fibres and open pores; grain runs along u."""
    light, dark, heart, rings, pores, fig = WOODS[kind]
    s = sum(map(ord, kind))+seed
    size = (1.5, .5)
    u, v = uv()
    warp = noise(s, 1.0, 1.6, 3.2)*1.9*fig+noise(s+1, 5, 6, 2.6)*.10*fig
    ph = v*rings+warp
    f = ph % 1
    line = step(.35, .93, f)*(1-step(.95, 1., f))
    idx = np.floor(ph).astype(int) % 997
    vary = np.random.default_rng(s).random(997)[idx]
    fibre = noise(s+2, 6, 260, .9)
    fine = noise(s+3, 24, 400, .5)
    broad = noise(s+4, 1.5, 3, 2.)
    c = mix(light, heart, .45+.32*broad)
    c = c*(1-(line*(.22+.50*vary))[..., None])+lin(dark)*(line*(.22+.50*vary))[..., None]
    c = c*np.exp(.075*fibre+.05*fine)[..., None]
    h = .5-.18*line+.05*fibre
    if pores:
        p = noise(s+5, 60, 480, .3)+.8*line
        d = step(1.55, 2.3, p)*pores
        c = c*(1-.55*d)[..., None]
        h = h-.75*d
    if kind == 'pine':
        d1, _, ix = cells(s, 3, sx=1.0)
        on = np.random.default_rng(s).random(9)[ix] < .28
        r = d1*(1+.12*noise(s+8, 4, 4))
        k = np.where(on, 1-step(.05, .075, r), 0)
        halo = np.where(on, 1-step(.06, .2, r), 0)
        c = c*(1-.35*halo)[..., None]*(1-(k*.55*(1+.3*np.sin(r*260)))[..., None])
        h -= .4*k
    rm = np.clip(rough+.05*broad+.06*line+.02*fine, .08, 1)
    return Mat(name, size, c, bump(h, .00022, size), rm)


@once
def painted(name, colour, rough=.42):
    """Brushed satin paint: faint strokes along the board and a little dirt in the lows."""
    size = (.8, .4)
    st = noise(31, 3, 130, 1.0)
    b = noise(32, 2, 3, 2.)
    c = lin(colour)*np.exp(.010*st+.009*b)[..., None]
    return Mat(name, size, c, bump(st+.4*noise(33, 60, 60, 1.), .000035, size), np.clip(rough+.05*b+.03*st, .1, 1))


@once
def metal(name, colour, rough=.3, spread=.05, metallic=1., brushed=0.):
    """Metal or hard coating with soft hand marks and fine scratches."""
    size = (.25, .25)
    m = noise(41, 3, 3, 1.7)
    s = noise(42, 4, 300, .7) if brushed else noise(42, 90, 90, .5)
    return Mat(name, size, None, bump(s, .00001+brushed*.00002, size), np.clip(rough+spread*m+spread*.3*s, .05, 1), metallic, factor=tuple(lin(colour)))


@once
def plain(name, colour, rough=.5, metal=0., emit=None, glass=0., sheen=None):
    return Mat(name, factor=tuple(lin(colour)), rough=rough, metal=metal, glass=glass, emit=(*lin(colour), emit) if emit else None, sheen=sheen)


def yarns(n, seed, style='plain', slub=.25, warp=None, weft=None, mask=None):
    """Height and colour of a cloth with n yarns each way. `warp`, `weft` map yarn numbers to linear RGB."""
    u, v = uv()
    g = np.random.default_rng(seed)
    wob = .16
    x = u*n+wob*noise(seed+1, 6, 30, 1.2)
    y = v*n+wob*noise(seed+2, 30, 6, 1.2)
    i, j = np.floor(x).astype(int) % n, np.floor(y).astype(int) % n
    fx, fy = x % 1*2-1, y % 1*2-1
    tw = 1+slub*.5*(g.normal(size=n)[i]*.7+noise(seed+3, n, 5, .8)*.6)
    tf = 1+slub*.5*(g.normal(size=n)[j]*.7+noise(seed+4, 5, n, .8)*.6)
    if style == 'plain':
        over = (i+j) % 2 == 0
        wu, wv = np.cos(math.pi*fy/2), np.cos(math.pi*fx/2)
    elif style == 'twill':
        over = (i+j) % 4 < 2
        wu = wv = .8
    elif style == 'satin':
        over = (i*2+j) % 5 != 0
        wu = wv = .85
    else:
        over = np.where(mask, (i*2+j) % 5 != 0, (i*2+j) % 5 == 0)
        wu = wv = .85
    pw = np.sqrt(np.clip(1-(fx/np.clip(.92*tw, .3, 1.2))**2, 0, 1))
    pf = np.sqrt(np.clip(1-(fy/np.clip(.92*tf, .3, 1.2))**2, 0, 1))
    hw = pw*(.55+.45*wu)*np.where(over, 1, .42)
    hf = pf*(.55+.45*wv)*np.where(over, .42, 1)
    top = hw >= hf
    h = np.maximum(hw, hf)
    tone = np.where(top, tw, tf)
    ply = np.where(top, np.sin((y*2.0+fx*.9)*math.pi), np.sin((x*2.0+fy*.9)*math.pi))
    a = (warp if warp is not None else np.ones((n, 3)))[i]
    b = (weft if weft is not None else np.ones((n, 3)))[j]
    c = np.where(top[..., None], a, b)*(np.clip(.50+.55*h, 0, 1.05)*(1+.16*(tone-1)/max(slub, .05)*slub*2)*(1+.05*ply))[..., None]
    return h+.05*ply, c


def quilting(n, style):
    """Height of stitched padding, n pads per tile."""
    u, v = uv()
    u, v = u*n, v*n
    w = .10*noise(77, 6, 6, 2.)
    if style == 'diamond':
        h = np.abs(np.sin(math.pi*(u+v))*np.sin(math.pi*(u-v)))**.42
    elif style == 'channel':
        h = np.abs(np.sin(math.pi*v))**.5
    else:
        h = np.abs(np.sin(math.pi*u)*np.sin(math.pi*v))**.38
    return h*(1+w)


def finish(name, size, h, c, colour, depth, rough, quilt, sheen, px):
    """Cloth material; quilting works at a coarser scale by repeating the weave inside each tile."""
    k = 1
    if quilt:
        pads, deep, style, k = quilt
        half = PX//k
        idx = np.arange(PX)*k % PX
        h, c = h[np.ix_(idx, idx)], c[np.ix_(idx, idx)]
        size = (size[0]*k, size[1]*k)
        pad = quilting(pads, style)
        n1, n2 = bump(h, depth, size), bump(pad, deep, size)
        nrm = np.dstack([n1[..., :2]+n2[..., :2], n1[..., 2]*n2[..., 2]])
        nrm /= np.linalg.norm(nrm, axis=2, keepdims=True)
        c = c*(.66+.34*np.clip(pad*1.5, 0, 1))[..., None]
    else:
        nrm = bump(h, depth, size)
    c = c*lin(colour)
    return Mat(name, size, c, nrm, np.clip(rough+.06*(1-np.clip(h, 0, 1)), 0, 1), sheen=sheen, px=px)


@once
def cloth(name, colour, style='plain', n=120, size=.10, slub=.25, rough=.86, stripes=None, checks=None, quilt=None, sheen=None, damask=None):
    """Woven cloth. `stripes`/`checks` = (second colour, yarns per band); `damask` = second tone, 0 to 1."""
    warp = weft = None
    mask = None
    seed = sum(map(ord, name))
    if stripes or checks:
        c2, band = stripes or checks
        r = lin(c2)/np.maximum(lin(colour), .004)
        k = np.arange(n)
        on = ((k//band) % 2 == 1) if checks else np.isin(k % (band*4), [0, 1, 2, 3, band//2+4, band//2+5])
        warp = np.where(on[:, None], r, 1.)
        weft = warp if checks else None
    if damask is not None:
        u, v = uv()
        mask = np.zeros(u.shape, bool)
        for ox, oy in ((0, 0), (.5, .5)):
            x, y = (u+ox) % 1-.5, (v+oy) % 1-.5
            r, t = np.hypot(x, y*.8), np.arctan2(x, y)
            petal = .115+.05*np.cos(6*t)+.018*np.cos(18*t)
            mask ^= (r < petal) & (r > .035) & (np.abs(np.sin(3*t)) > .10)
            vine = np.abs(np.abs(x)-.20-.05*np.cos(4*math.pi*y))
            mask |= vine < .007
            for k in range(-3, 4):
                yy = y-k/7
                s = np.where(x > 0, 1, -1)*(1 if k % 2 else -1)
                lx = np.abs(x)-.20-.05*np.cos(4*math.pi*k/7)
                a, b = lx*s*np.sign(x)*.8+yy*.6, -lx*s*np.sign(x)*.6+yy*.8
                mask ^= (((a-.045)/.045)**2+(b/.018)**2 < 1) & (np.abs(b) > .002)
    h, c = yarns(n, seed, 'mask' if mask is not None else style, slub, warp, weft, mask)
    if mask is not None:
        c = c*np.where(mask, 1, damask)[..., None]
    return finish(name, (size, size), h, c, colour, .00030 if style == 'plain' else .00018, rough, quilt, sheen, 1024 if quilt or damask or n > 130 else 512)


@once
def velvet(name, colour, crush=1.0):
    """Short dense pile: dark face on, lighter where it lies over; the sheen does the rest."""
    size = (.5, .5)
    lay = noise(51, 4, 3, 2.1)
    pile = noise(52, 260, 260, .3)
    c = lin(colour)*np.exp(.09*crush*lay+.10*pile)[..., None]
    n = bump(.35*pile+.35*noise(53, 40, 30, 1.2), .00022, size)
    return Mat(name, size, c, n, np.clip(.80+.05*lay, 0, 1), sheen=(tuple(np.clip(lin(colour)*2.2+.05, 0, 1)), .38), px=512)


@once
def knit(name, colour, n=22, size=.16, rough=.92):
    """Stocking stitch: columns of V-shaped loops in soft plied yarn."""
    u, v = uv()
    rows = round(n*1.25)
    w1, w2 = noise(61, 8, 8, 1.6)*.05, noise(62, 8, 8, 1.6)*.05
    x, y = u*n+w1, v*rows+w2
    fx = x % 1-.5
    h = np.zeros_like(u)
    twist = np.zeros_like(u)
    for s in (-1, 1):
        t = (y+s*fx*1.5) % 1-.5
        ax = fx-s*.25
        d = (ax/.27)**2+(t/.56)**2
        z = np.sqrt(np.clip(1-d, 0, 1))
        m = z > h
        twist = np.where(m, np.sin((t*3+ax*5*s)*2*math.pi), twist)
        h = np.maximum(h, z)
    fuzz = noise(63, 200, 200, .4)
    var = noise(64, 3, 12, 1.4)
    c = lin(colour)*((.34+.70*h)*(1+.07*twist)*np.exp(.06*fuzz+.04*var))[..., None]
    return Mat(name, (size, size), c, bump(h+.10*twist+.03*fuzz, .0016, (size, size)), np.full_like(u, rough), sheen=(tuple(np.clip(lin(colour)*1.2, 0, 1)), .6), px=512)


@once
def waffle(name, colour, n=16, size=.16, rough=.9):
    """Honeycomb weave: raised ridges round square pits."""
    h, c = yarns(160, 7, 'plain', .25)
    u, v = uv()
    x, y = np.abs(u*n % 1*2-1), np.abs(v*n % 1*2-1)
    pit = np.maximum(x, y)**2.2
    c = lin(colour)*c*(.52+.5*pit)[..., None]
    nrm = bump(pit, .0014, (size, size))+bump(h, .0002, (size, size))*(1, 1, 0)
    nrm /= np.linalg.norm(nrm, axis=2, keepdims=True)
    return Mat(name, (size, size), c, nrm, np.full_like(u, rough), px=512)


@once
def fleece(name, colour, n=48, size=.30, depth=.0021):
    """Curly pile such as sherpa, boucle or terry loops."""
    d1, d2, ix = cells(71, n)
    e1, e2, _ = cells(72, n*3)
    b = np.sqrt(np.clip(1-(d1/.85)**2, 0, 1))
    curl = np.sqrt(np.clip(1-(e1/.8)**2, 0, 1))
    h = .62*b+.38*curl+.05*noise(73, 200, 200, .4)
    g = np.random.default_rng(5).random(n*n+9)[ix]
    c = lin(colour)*((.70+.32*np.clip(h, 0, 1))*(.95+.08*g))[..., None]
    return Mat(name, (size, size), c, bump(h, depth, (size, size)), np.full_like(h, .95), sheen=(tuple(np.clip(lin(colour)*.8, 0, 1)), .7), px=512)


@once
def leather(name, colour, rough=.46, n=130, size=.30, wear=1.):
    """Pebbled hide with creases and a waxed, uneven tone."""
    d1, d2, _ = cells(81, n)
    e1, e2, _ = cells(82, n//5)
    gap = step(.02, .30, d2-d1)
    fold = step(.0, .10, e2-e1)
    b = noise(83, 2, 2, 2.0)
    h = gap*(.75+.25*np.clip(1-d1, 0, 1))+.25*fold
    c = lin(colour)*((.80+.20*gap)*np.exp(.10*wear*b+.05*noise(84, 60, 60, 1)))[..., None]
    return Mat(name, (size, size), c, bump(h, .00020, (size, size)), np.clip(rough+.16*(1-gap)-.05*b, .1, 1))


@once
def marble(name, base='#e9e7e3', vein='#7e7d80', rough=.16):
    size = (.9, .9)
    c = mix(base, '#cfccc8', .3+.25*noise(91, 2, 2, 2.2))
    for s, f, w, k in ((92, 2, .035, .75), (94, 4, .025, .45), (96, 8, .03, .22)):
        r = np.abs(noise(s, f, f*.7, 2.1))
        t = np.exp(-r/w)*np.clip(.5+.6*noise(s+1, 3, 3, 1.8), 0, 1)*k
        c = c*(1-t[..., None])+lin(vein)*t[..., None]
    return Mat(name, size, c, None, np.clip(rough+.02*noise(98, 5, 5, 1.6), .05, 1))


@once
def rush(name, colour='#b8ab74', n=44, size=.26):
    """Tatami facing: tightly packed rushes over hidden warps."""
    u, v = uv()
    f = v*n*2 % 1*2-1
    j = np.floor(v*n*2).astype(int)
    g = np.random.default_rng(9).random(n*2)
    warp = np.cos(2*math.pi*(u*10+.5*(j % 2)))
    h = np.sqrt(np.clip(1-f*f, 0, 1))*(.8+.2*warp)
    c = mix(colour, '#8f9560', g[j]*.6)*((.5+.55*h)*np.exp(.08*noise(101, 6, 180, 1.)))[..., None]
    return Mat(name, (size, size), c, bump(h, .0007, (size, size)), np.full_like(u, .7))


@once
def cane(name, tint='#cda873'):
    """Six-way woven chair cane, cut out with alpha."""
    n = 6
    u, v = uv()
    x, y = u*n, v*n
    top = np.full_like(u, -1.)
    shade, hgt, al = np.zeros_like(u), np.zeros_like(u), np.zeros(u.shape, bool)
    for t, s, w, lev in ((x-.13, y*2, .085, .2), (x+.13, y*2, .085, .2), (y-.13, x*2+1, .085, .2), (y+.13, x*2+1, .085, .2), (x+y, (x-y)*2, .11, .8), (x-y, (x+y)*2+1, .11, .8)):
        d = np.abs(t-np.round(t))/w
        z = lev+.4*np.cos(math.pi*s)
        win = (d < 1) & (z > top)
        r = np.sqrt(np.clip(1-d*d, 0, 1))
        top = np.where(win, z, top)
        shade = np.where(win, .55+.45*r+.04*np.sin(s*37), shade)
        hgt = np.where(win, z*.6+r*.5, hgt)
        al |= d < 1
    c = lin(tint)*(shade*np.exp(.08*noise(111, 5, 5, 1.6)))[..., None]
    c = np.where(al[..., None], c, lin(tint)*.6)
    return Mat(name, (.078, .078), c, bump(np.where(al, hgt, .3), .0012, (.078, .078)), np.full_like(u, .5), alpha=al.astype(np.float32))


@once
def glaze(name, colour, pool, rough=.13):
    """Glassy stoneware glaze that breaks darker and speckled."""
    size = (.5, .5)
    n = noise(121, 3, 5, 2.)
    sp = noise(122, 120, 120, .5)
    t = step(-.6, 1.6, n+.25*noise(123, 14, 20, 1.4))
    c = mix(colour, pool, t*.75)
    c = np.where((sp > 2.6)[..., None], c*.35, c)
    return Mat(name, size, c, bump(noise(124, 6, 6, 2.), .0006, size), np.clip(rough+.04*t+.02*n, .05, 1))


@once
def willow(name, colour):
    """Split willow: long fibres, darker nodes and uneven drying."""
    size = (.4, .1)
    f = noise(131, 5, 120, 1.0)
    b = noise(132, 5, 3, 1.6)
    c = lin(colour)*np.exp(.16*f+.22*b)[..., None]
    return Mat(name, size, c, bump(f, .0002, size), np.clip(.55+.05*f, 0, 1), px=512)


# ---------------------------------------------------------------- packing

def small(a, px):
    """Box-filter a square map down to px."""
    k = a.shape[0]//px
    return a if k <= 1 else a.reshape(px, k, px, k, *a.shape[2:]).mean((1, 3))


def pictures(m):
    """8-bit pictures of one material: colour (sRGB), normal (OpenGL) and occlusion/roughness/metal."""
    def b(a):
        return (np.clip(a, 0, 1)*255+.5).astype(np.uint8)
    out = {}
    if m.colour is not None:
        c = srgb(small(np.asarray(m.colour), m.px))
        out['color'] = b(c if m.alpha is None else np.dstack([c, m.alpha]))
    if m.normal is not None:
        n = small(m.normal, 512)
        out['normal'] = b(n/np.linalg.norm(n, axis=2, keepdims=True)*.5+.5)
    if isinstance(m.rough, np.ndarray):
        r = small(m.rough, 512)
        out['arm'] = b(np.dstack([np.ones_like(r), r, np.full_like(r, m.metal)]))
    return out
