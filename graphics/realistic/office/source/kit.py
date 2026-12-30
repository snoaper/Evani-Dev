"""Modelling kit for the realistic office set: numpy shapes, generated surfaces and a GLB writer. No outside art.
Metres, Z up, front towards -Y. Builders call reset(), mat(), part() and shapes; finish() writes Y up, front +Z."""
import hashlib, io, json, math, os, random, struct
from pathlib import Path

import mapbox_earcut
import numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageFilter
from scipy.spatial import cKDTree

OUT = Path(__file__).resolve().parents[1]
CACHE = Path(os.environ.get('OFFICE_CACHE', Path.home() / '.cache/office-surfaces'))
pi, sin, cos = math.pi, math.sin, math.cos
rng = random.Random(1)
MATS, PARTS = {}, []
FONTS = '/usr/share/fonts/opentype/inter/'


def font(size, w='Medium'):
    return ImageFont.truetype(FONTS + f'Inter-{w}.otf', int(size))


def reset(seed):
    global rng
    MATS.clear(); PARTS.clear(); rng = random.Random(seed)


# ---------------------------------------------------------------- small maths
class Vector:
    __slots__ = ('x', 'y', 'z')
    def __init__(s, p=(0, 0, 0)): s.x, s.y, s.z = (float(v) for v in (*p, 0)[:3])
    def __iter__(s): return iter((s.x, s.y, s.z))
    def __len__(s): return 3
    def __getitem__(s, i): return (s.x, s.y, s.z)[i]
    def __add__(s, o): a, b, c = o; return Vector((s.x + a, s.y + b, s.z + c))
    def __sub__(s, o): a, b, c = o; return Vector((s.x - a, s.y - b, s.z - c))
    def __mul__(s, k): return Vector((s.x * k, s.y * k, s.z * k))
    __rmul__ = __mul__; __radd__ = __add__
    def __neg__(s): return s * -1
    def dot(s, o): return s.x * o.x + s.y * o.y + s.z * o.z
    def cross(s, o): return Vector((s.y * o.z - s.z * o.y, s.z * o.x - s.x * o.z, s.x * o.y - s.y * o.x))
    @property
    def length(s): return math.sqrt(s.dot(s))
    def normalized(s): return s * (1 / (s.length or 1))
    def lerp(s, o, t): return s + (o - s) * t


class Matrix:
    def __init__(s, rows): s.a = np.array(rows, float)
    @staticmethod
    def Identity(n=4): return Matrix(np.eye(4))
    @staticmethod
    def Translation(p): m = np.eye(4); m[:3, 3] = list(p); return Matrix(m)
    @staticmethod
    def Rotation(t, n, ax):
        i, j = {'X': (1, 2), 'Y': (2, 0), 'Z': (0, 1)}[ax]; m = np.eye(4); m[i, i] = m[j, j] = cos(t); m[i, j] = -sin(t); m[j, i] = sin(t); return Matrix(m)
    def __matmul__(s, o): return Matrix(s.a @ o.a) if isinstance(o, Matrix) else Vector(s.a[:3, :3] @ np.array(list(o)) + s.a[:3, 3])


def euler(r): return Matrix.Rotation(r[2], 4, 'Z') @ Matrix.Rotation(r[1], 4, 'Y') @ Matrix.Rotation(r[0], 4, 'X')


_perm = np.random.default_rng(7).permutation(256).tolist() * 2
_grad = [(1, 1, 0), (-1, 1, 0), (1, -1, 0), (-1, -1, 0), (1, 0, 1), (-1, 0, 1), (1, 0, -1), (-1, 0, -1), (0, 1, 1), (0, -1, 1), (0, 1, -1), (0, -1, -1), (1, 1, 0), (-1, 1, 0), (0, -1, 1), (0, -1, -1)]


def noise(p):
    """Gradient noise, about -1..1."""
    x, y, z = p; X, Y, Z = math.floor(x), math.floor(y), math.floor(z); x -= X; y -= Y; z -= Z; X &= 255; Y &= 255; Z &= 255
    f = lambda t: t * t * t * (t * (t * 6 - 15) + 10); u, v, w = f(x), f(y), f(z); r = []
    for i in (0, 1):
        for j in (0, 1):
            for k in (0, 1):
                g = _grad[_perm[_perm[_perm[X + i] + Y + j] + Z + k] & 15]; r.append(g[0] * (x - i) + g[1] * (y - j) + g[2] * (z - k))
    m = lambda a, b, t: a + (b - a) * t
    return m(m(m(r[0], r[1], w), m(r[2], r[3], w), v), m(m(r[4], r[5], w), m(r[6], r[7], w), v), u)


# ---------------------------------------------------------------- textures
def lin(c):
    if isinstance(c, str):
        c = [int(c.lstrip('#')[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    return tuple(c)


def fnoise(n, sx, sy, seed):
    """Tileable gaussian-filtered noise, zero mean, unit deviation."""
    r = np.random.default_rng(seed).standard_normal((n, n))
    f = np.fft.fftfreq(n)
    k = np.exp(-2 * (pi * f[None, :] * sx) ** 2 - 2 * (pi * f[:, None] * sy) ** 2)
    h = np.fft.ifft2(np.fft.fft2(r) * k).real
    h -= h.mean()
    return h / (h.std() + 1e-9)


def nmap(h, s):
    dx = (np.roll(h, -1, 1) - np.roll(h, 1, 1)) * s
    dy = (np.roll(h, -1, 0) - np.roll(h, 1, 0)) * s
    n = np.dstack([-dx, dy, np.ones_like(h)])
    n /= np.linalg.norm(n, axis=2, keepdims=True)
    return ((n * .5 + .5) * 255).astype('uint8')


def smudge(n, seed):
    """Finger-and-wipe variation, about -1..1."""
    return np.clip(.5 * fnoise(n, 40, 40, seed) + .35 * fnoise(n, 60, 6, seed + 1) + .2 * fnoise(n, 3, 3, seed + 2), -2, 2) / 2


def surface(kind, n=512):
    """height-normal, roughness delta, albedo multiplier, alpha"""
    seed = int(hashlib.md5(kind.encode()).hexdigest()[:6], 16)
    y, x = np.mgrid[0:n, 0:n] / n
    a = np.ones((n, n)); al = None; metal = None
    if kind == 'plastic':        # spark-eroded mould grain
        h = fnoise(n, 1.7, 1.7, seed) + .5 * fnoise(n, 4, 4, seed + 1)
        return nmap(h, .04), .05 * smudge(n, seed), a + .008 * fnoise(n, 1.5, 1.5, seed + 5), al, metal
    if kind == 'paint':          # sprayed enamel: soft orange peel, no visible repeat
        return nmap(fnoise(n, 3.2, 3.2, seed) + .4 * fnoise(n, 1.4, 1.4, seed + 1), .035), .02 * np.clip(fnoise(n, 3, 3, seed + 2), -2, 2), a, al, metal
    if kind == 'gloss':
        return None, .07 * smudge(n, seed), a, al, metal
    if kind == 'blast':
        return nmap(fnoise(n, 1.1, 1.1, seed), .022), .010 * np.clip(fnoise(n, 1.6, 1.6, seed), -2, 2), a + .012 * fnoise(n, 1.2, 1.2, seed + 3), al, metal
    if kind == 'brushed':
        h = fnoise(n, 60, .7, seed) + .5 * fnoise(n, 20, 1.4, seed + 1)
        return nmap(h, .032), .045 * h / 2 + .03 * smudge(n, seed), a + .02 * h, al, metal
    if kind == 'rubber':
        return nmap(fnoise(n, 2, 2, seed), .12), .06 * smudge(n, seed), a + .03 * fnoise(n, 20, 20, seed), al, metal
    if kind == 'paper':
        return nmap(fnoise(n, 1.5, 1.5, seed) + fnoise(n, 5, 5, seed + 1), .06), 0 * a, a + .012 * fnoise(n, 4, 4, seed + 2), al, metal
    if kind == 'pages':          # the cut edge of a book block, lines along x
        h = np.repeat(np.random.default_rng(seed).standard_normal(n)[:, None], n, 1)
        h = h * .7 + .5 * fnoise(n, 50, .8, seed)
        return nmap(h, .22), 0 * a, np.clip(a - .07 - .085 * h, .5, 1.04), al, metal
    if kind == 'cork':
        h = fnoise(n, 5, 5, seed) + .7 * fnoise(n, 2, 2, seed + 1); s = fnoise(n, 4, 4, seed + 2)
        return nmap(h, .25), 0 * a, np.clip(1 + .10 * h - .38 * (s > 1.5) + .1 * fnoise(n, 9, 9, seed + 4), .3, 1.4), al, metal
    if kind == 'perf':           # punched metal, 8 staggered holes a tile
        k = 8; u = x * k; v = y * k / (3 ** .5 / 2)
        k2 = round(k / (3 ** .5 / 2) / 2) * 2; v = y * k2; u = u + .5 * (np.floor(v) % 2)
        d = np.hypot(u % 1 - .5, v % 1 - .5); h = np.clip((d - .30) / .08, 0, 1)
        return nmap(ImageArr(h, 1.0), 2.0), .3 * (1 - h), .04 + .96 * h, al, h
    if kind == 'mesh':           # woven elastic chair mesh, see-through
        k = 16; u = x * k; v = y * k; row = np.floor(v) % 2
        d = np.hypot(((u + .5 * row) % 1 - .5) * 1.0, (v % 1 - .5) * 1.25)
        h = np.clip((d - .30) / .12, 0, 1); th = .5 + .5 * np.sin(u * 8 * pi) * np.sin(v * 8 * pi)
        return nmap(h + .15 * th, 1.0), 0 * a, .75 + .25 * th, (h > .35).astype(float), metal
    if kind == 'expanded':       # expanded steel mesh with diamond openings, see-through
        k = 8
        h = np.clip((np.maximum(abs((x * k + y * k / 2) % 1 - .5), abs((x * k - y * k / 2) % 1 - .5)) - .36) / .1, 0, 1)
        return nmap(h, .8), 0 * a, a, (h > .1).astype(float), metal
    if kind == 'cloth':          # speaker cloth / tight plain weave
        k = 48; u = x * k; v = y * k
        w = np.where((np.floor(u) + np.floor(v)) % 2 == 0, np.sin(pi * (u % 1)) ** .5, np.sin(pi * (v % 1)) ** .5)
        return nmap(w, .9), 0 * a, (.55 + .5 * w) * (1 + .06 * fnoise(n, 1, 14, seed) + .06 * fnoise(n, 14, 1, seed + 1)), al, metal
    if kind == 'flat':
        return None, 0 * a, a, al, metal
    raise KeyError(kind)


def ImageArr(h, blur):
    return np.asarray(Image.fromarray((h * 255).astype('uint8')).filter(ImageFilter.GaussianBlur(blur))) / 255.


def worley(n, cells, seed, stretch=1.):
    """Tileable distances to the nearest two scattered points, in cell sizes."""
    r = np.random.default_rng(seed); k = cells; g = np.stack(np.meshgrid(np.arange(k), np.arange(k)), -1).reshape(-1, 2) + .5 + r.uniform(-.42, .42, (k * k, 2)); g %= k
    y, x = np.mgrid[0:n, 0:n] * (k / n); d, _ = cKDTree(g, boxsize=k).query(np.stack([x, y], -1).reshape(-1, 2), 2, workers=1); return d[:, 0].reshape(n, n), d[:, 1].reshape(n, n)


def ramp(t, stops):
    t = np.clip(t, 0, 1) * (len(stops) - 1); i = np.minimum(t.astype(int), len(stops) - 2); f = (t - i)[..., None]; s = np.array([lin(c) for c in stops]); return s[i] * (1 - f) + s[i + 1] * f


def wood(seed, stops, rings, warp, pore, fleck=0., n=1024):
    """Sliced veneer, grain along V: warped growth rings, fibre streaks, open pores, ray flecks."""
    y, x = np.mgrid[0:n, 0:n] / n; w = fnoise(n, 95, 330, seed); arch = fnoise(n, 60, 190, seed + 1)
    ph = rings * x + warp * w + .28 * warp * arch + .05 * fnoise(n, 5, 120, seed + 2); f = ph % 1
    late = np.clip(f, 0, 1) ** 2.6 * np.clip((1 - f) / .07, 0, 1); band = .5 + .22 * np.interp(np.floor(ph) % rings, np.arange(rings), np.random.default_rng(seed).uniform(-1, 1, rings))
    fib = .55 * fnoise(n, .8, 60, seed + 3) + .5 * fnoise(n, 2.2, 130, seed + 4) + .4 * fnoise(n, 7, 260, seed + 5); big = fnoise(n, 160, 300, seed + 6)
    po = np.clip((fnoise(n, .55, 5.5, seed + 7) - 1.35 + .7 * late) * 1.2, 0, 1) * pore * (.55 + .45 * np.clip(fnoise(n, 9, 40, seed + 9) + .5, 0, 1)); t = .54 + .26 * (band - .5) - .20 * late + .075 * fib + .05 * big
    c = ramp(t, stops) * (1 - .34 * po[..., None])
    if fleck: fl = np.clip(fnoise(n, 3.5, 11, seed + 8) - 1.75, 0, 1)[..., None] * fleck; c = c + fl * .10
    return c, nmap(-1.3 * po - .25 * late + .10 * fib, .55), np.clip(.02 * fib + .16 * po - .03 * late, -.1, .25)


def hide(seed, cells, depth, mottle, n=1024):
    """Pebbled leather: cushioned cells, creases between them and fine pores."""
    y, x = np.mgrid[0:n, 0:n] / n; a, b = worley(n, cells, seed); a2, b2 = worley(n, cells * 2 + 3, seed + 1); e = np.clip((b - a) / .42, 0, 1) ** .6; e2 = np.clip((b2 - a2) / .5, 0, 1) ** .6
    big = fnoise(n, 90, 90, seed + 2); cr = np.clip(1 - abs(fnoise(n, 26, 26, seed + 3)) / .05, 0, 1) * np.clip(fnoise(n, 70, 70, seed + 4), 0, 1); h = e * (.8 + .2 * e2) - .5 * cr + .05 * fnoise(n, .8, .8, seed + 5)
    v = 1 + mottle * (.06 * big + .05 * fnoise(n, 24, 24, seed + 6)) - .13 * (1 - e) - .10 * cr; warm = 1 + mottle * .05 * big[..., None] * np.array([1, .2, -.6]); return v[..., None] * warm, nmap(h, depth), .10 * (1 - e) - .03 * big


def weave(kind, seed, n=1024):
    y, x = np.mgrid[0:n, 0:n] / n
    if kind == 'linen':
        k = 110; u = x * k + .16 * fnoise(n, 14, 14, seed); v = y * k + .16 * fnoise(n, 14, 14, seed + 1); r = np.random.default_rng(seed); tu = .8 + .32 * r.random(k)[np.floor(u).astype(int) % k]; tv = .8 + .32 * r.random(k)[np.floor(v).astype(int) % k]
        over = (np.floor(u) + np.floor(v)) % 2 == 0; h = np.where(over, abs(np.sin(pi * u)) ** .5 * tu, abs(np.sin(pi * v)) ** .5 * tv); tone = np.where(over, tu, tv); slub = np.where(over, fnoise(n, 1.2, 30, seed + 2), fnoise(n, 30, 1.2, seed + 3))
        return ((.62 + .42 * h) * (.80 + .2 * tone) * (1 + .06 * slub))[..., None] * np.ones(3), nmap(h + .15 * slub, 1.2), .05 * (1 - h)
    k = 128; u = x * k; v = y * k; col = np.floor(u / 8) % 2; d = np.where(col == 0, u + v, u - v); f = d / 4 % 1; warp_ = f < .5; h = np.where(warp_, np.sin(pi * f * 2), np.sin(pi * (f * 2 - 1))) ** .6
    fib = fnoise(n, .7, 2.5, seed) * .5 + fnoise(n, 2.5, .7, seed + 1) * .5; mel = np.random.default_rng(seed).uniform(.75, 1.25, (k, k))[np.floor(v).astype(int) % k, np.floor(u).astype(int) % k]
    return (np.where(warp_, 1.22, .74) * (.7 + .36 * h) * (.75 + .25 * mel) * (1 + .13 * fib))[..., None] * np.ones(3), nmap(h + .3 * fib, .9), .04 * fib


RICH = {
    'walnut_veneer': lambda: wood(11, ('#4a2c1b', '#6e452b', '#85573a', '#9c6d49'), 10, 1.1, .7),
    'black_walnut_veneer_01': lambda: wood(23, ('#3b2418', '#5c3b28', '#775036', '#8d6647'), 8, 1.7, .7),
    'american_walnut_veneer': lambda: wood(31, ('#2c1a12', '#5c3a28', '#83583c', '#a37a55'), 6, 2.9, .7),
    'oak_veneer_01': lambda: wood(43, ('#7d5732', '#a87c4b', '#c79d69', '#dcb988'), 14, 1.2, 1., .8),
    'white_oak_veneer': lambda: wood(57, ('#7b6146', '#a3855f', '#bfa27a', '#d3ba94'), 16, .8, .9, 1.),
    'white_maple_veneer': lambda: wood(61, ('#c4a072', '#d8b98c', '#e5cca4', '#efdcbb'), 8, 1.4, .12, .3),
    'leather_white': lambda: hide(71, 44, 1.6, .03), 'brown_leather': lambda: hide(83, 110, 1.3, .30),
    'poly_wool_herringbone': lambda: weave('herringbone', 91), 'rough_linen': lambda: weave('linen', 97)}


def rich(kind):
    """Colour, normal and roughness offset of a slow-to-make surface, kept in a local cache keyed by this file."""
    CACHE.mkdir(parents=True, exist_ok=True); src = Path(__file__).read_text(); tag = hashlib.md5(src[src.index('def fnoise'):src.index('def rich')].encode()).hexdigest()[:8]; p = CACHE / f'{kind}-{tag}.npz'
    if not p.exists():
        c, n, r = RICH[kind](); t = CACHE / f'{kind}.{os.getpid()}.npz'; np.savez(t, c=c.astype('f4'), n=n, r=r.astype('f4')); os.replace(t, p)
    z = np.load(p); return z['c'].astype(float), z['n'], z['r'].astype(float)


def mat(name, kind='plastic', color='#222222', rough=.5, metal=0., size=.1, n=1.2, coat=0., alpha=1.,
        emit=None, estr=1., pic=None, tint=1., sheen=0.):
    """size: metres one tile covers. pic: a picture used once over 0..1 UVs. emit: emissive picture or colour.
    tint pulls a wood towards `color`; leathers and cloths always take it."""
    if name in MATS: return name
    al = nor = None
    if pic is not None:
        d = np.asarray(pic.convert('RGB')) / 255.; rd = surface('gloss')[1]; orm = np.dstack([rd * 0 + 1, np.clip(rough + rd, .03, 1), rd * 0 + metal]); size = 1.
    elif kind in RICH:
        d, nor, rd = rich(kind); c = np.array(lin(color)); m = d.mean((0, 1))
        if m.min() > .55 and np.ptp(m) < .1: d = d / m.mean() * c
        else: d = (1 - tint) * d * (c / m) + tint * (d.mean(2, keepdims=True) / m.mean()) * c * .5 + tint * d * (c / m) * .5
        orm = np.dstack([rd * 0 + 1, np.clip(rough + rd, .05, 1), rd * 0 + metal])
    else:
        nor, rd, a, al, mm = surface(kind); rd = rd * (.22 if kind == 'gloss' and metal > .5 else 1); d = a[..., None] * np.array(lin(color)); orm = np.dstack([a * 0 + 1, np.clip(rough + rd, .04, 1), (mm if mm is not None else 1) * (a * 0 + metal)])
    MATS[name] = dict(name=name, size=size, color=np.clip(d * 255, 0, 255).astype('uint8'), orm=np.clip(orm * 255, 0, 255).astype('uint8'), nor=nor if n else None, n=n, al=al, coat=coat, alpha=alpha,
                      sheen=sheen, emit=emit, estr=estr, double=al is not None)
    return name


def glass(name='glass', color=(.95, .97, .97), rough=.02):
    if name not in MATS: MATS[name] = dict(name=name, size=1., glass=color, rough=rough, double=False)
    return name


# ---------------------------------------------------------------- geometry
class P:
    """A movable part: shapes made while it is current become one node with its origin at the pivot."""
    def __init__(s, name, pivot=(0, 0, 0), rot=(0, 0, 0)): s.name, s.pivot, s.rot, s.obs = name, Vector(pivot), rot, []


def part(name, pivot=(0, 0, 0), rot=(0, 0, 0)):
    p = P(name, pivot, rot); PARTS.append(p); return p


class Shape:
    """Triangles T over vertices V, with a UV and a normal at every corner, and a placement M."""
    def __init__(s, V, T, uv, N, m, M): s.V, s.T, s.uv, s.N, s.mat, s.M = V, T, uv, N, m, M


class Corner:
    def __init__(s, vert): s.vert, s.uv = vert, (0, 0)


class Vert:
    def __init__(s, co, i): s.co, s.i = Vector(co), i


class Skin:
    """Hand-built faces: vert() then face(), with optional UVs per corner."""
    def __init__(s): s.vs, s.fs = [], []
    def vert(s, co): s.vs.append(Vert(co, len(s.vs))); return s.vs[-1]
    def face(s, vs, uv=None):
        f = [Corner(v) for v in vs]; s.fs.append(f)
        for l, q in zip(f, uv or ()): l.uv = q
        return f
    def mesh(s, solid=True):
        V = np.array([tuple(v.co) for v in s.vs]); F = [[l.vert.i for l in f] for f in s.fs]; U = [[l.uv for l in f] for f in s.fs]
        if solid: F, U = outward(V, F, U)
        return V, F, U


def outward(V, F, U):
    """Make the winding agree between neighbours and face out of each closed piece."""
    E = {}
    for i, f in enumerate(F):
        for a, b in zip(f, f[1:] + f[:1]): E.setdefault((min(a, b), max(a, b)), []).append((i, a < b))
    flip = [None] * len(F)
    for s in range(len(F)):
        if flip[s] is not None: continue
        flip[s] = False; q = [s]; vol = 0
        for i in q:
            f = F[i]; p0 = V[f[0]]
            for a, b in zip(f[1:], f[2:]): vol += (-1 if flip[i] else 1) * (p0[0] * (V[a][1] * V[b][2] - V[a][2] * V[b][1]) + p0[1] * (V[a][2] * V[b][0] - V[a][0] * V[b][2]) + p0[2] * (V[a][0] * V[b][1] - V[a][1] * V[b][0]))
            for a, b in zip(f, f[1:] + f[:1]):
                for j, d in E[(min(a, b), max(a, b))]:
                    if flip[j] is None: flip[j] = flip[i] ^ (d == (a < b)); q.append(j)
        if vol < 0:
            for i in q: flip[i] = not flip[i]
    return [f[::-1] if k else f for f, k in zip(F, flip)], [u[::-1] if k else u for u, k in zip(U, flip)]


def tri2(P2, holes=()):
    """Triangulate an outline with holes; returns indices into the joined point list."""
    pts = np.vstack([P2, *holes]); ends = np.cumsum([len(P2), *map(len, holes)]).astype(np.uint32); return mapbox_earcut.triangulate_float64(pts.astype(float), ends).reshape(-1, 3).astype(int)


def shade(V, T, deg):
    """Corner normals: average the faces round a vertex that lie within `deg` of each other."""
    a, b, c = V[T[:, 0]], V[T[:, 1]], V[T[:, 2]]; n = np.cross(b - a, c - a); ar = np.linalg.norm(n, axis=1, keepdims=True); fn = n / np.maximum(ar, 1e-20)
    ang = []
    for p, q, r in ((a, b, c), (b, c, a), (c, a, b)): u, w = q - p, r - p; ang.append(np.arccos(np.clip((u * w).sum(1) / np.maximum(np.linalg.norm(u, axis=1) * np.linalg.norm(w, axis=1), 1e-20), -1, 1)))
    ang = np.stack(ang, 1).ravel(); v = T.ravel(); f = np.repeat(np.arange(len(T)), 3)
    if deg <= 0 or deg >= 180:
        s = np.zeros_like(V); np.add.at(s, v, fn[f] * ang[:, None]); N = s[v]
    else:
        o = np.argsort(v, kind='stable'); vs = v[o]; st = np.flatnonzero(np.r_[True, vs[1:] != vs[:-1]]); ct = np.diff(np.r_[st, len(vs)]); g = np.repeat(np.arange(len(st)), ct); k = ct[g]
        i = np.repeat(np.arange(len(vs)), k); j = np.arange(len(i)) - np.repeat(np.r_[0, np.cumsum(k)[:-1]], k) + st[g][i]; A, B = o[i], o[j]
        ok = (fn[f[A]] * fn[f[B]]).sum(1) > cos(math.radians(deg)); N = np.zeros((len(v), 3)); np.add.at(N, A[ok], fn[f[B[ok]]] * ang[B[ok], None])
    l = np.linalg.norm(N, axis=1, keepdims=True); return np.where(l > 1e-12, N / np.maximum(l, 1e-12), fn[f]).reshape(-1, 3, 3)


def boxuv(V, T, size, g):
    """Project from six sides in metres; the texture's V axis follows grain axis g."""
    a = V[T]; n = np.cross(a[:, 1] - a[:, 0], a[:, 2] - a[:, 0]); k = abs(n).argmax(1); uv = np.zeros((len(T), 3, 2)); ou, ov = rng.random(), rng.random()
    for x in range(3):
        s = k == x; ax = [i for i in range(3) if i != x]; u, v = ([i for i in ax if i != g][0], g) if g in ax else ax
        sg = np.where((n[s, x] > 0) == ((u, v, x) in ((0, 1, 2), (1, 2, 0), (2, 0, 1))), 1, -1)[:, None]; uv[s, :, 0] = sg * a[s][:, :, u] / size + ou; uv[s, :, 1] = a[s][:, :, v] / size + ov
    return uv


def add(me, m, loc=(0, 0, 0), rot=(0, 0, 0), g=2, uv='box', smooth=35, N=None):
    """Place a mesh (V, faces, uvs) in the current part."""
    V, F, U = me; V = np.asarray(V, float)
    if isinstance(F, np.ndarray): T, C = F, U
    else:
        T, C = [], []
        for f, u in zip(F, U):
            if len(f) > 4:
                p = V[f]; nn = sum(np.cross(p[i] - p[0], p[i + 1] - p[0]) for i in range(1, len(f) - 1)); k = abs(nn).argmax(); q = np.delete(p, k, 1); t = tri2(q); a = q[t]; area = ((a[:, 1, 0] - a[:, 0, 0]) * (a[:, 2, 1] - a[:, 0, 1]) - (a[:, 2, 0] - a[:, 0, 0]) * (a[:, 1, 1] - a[:, 0, 1])).sum()
                if (area > 0) != (nn[k] * (1, -1, 1)[k] > 0): t = t[:, ::-1]
                T += [[f[i] for i in r] for r in t]; C += [[u[i] for i in r] for r in t]
            else:
                for i in range(1, len(f) - 1): T.append((f[0], f[i], f[i + 1])); C.append((u[0], u[i], u[i + 1]))
        T, C = np.array(T, int), np.array(C, float)
    a = V[T]; ok = np.linalg.norm(np.cross(a[:, 1] - a[:, 0], a[:, 2] - a[:, 0]), axis=1) > 1e-13; T = T[ok]; C = None if C is None else C[ok]; N = shade(V, T, smooth) if N is None else N[ok]
    if uv == 'box': C = boxuv(V, T, MATS[m]['size'], g)
    e = np.sort(np.vstack([T[:, :2], T[:, 1:], T[:, ::2]]), axis=1); q = np.unique(np.round(V, 7), axis=0, return_inverse=True)[1].ravel(); e = np.sort(q[e], axis=1); e = e[e[:, 0] != e[:, 1]]
    if (np.unique(e, axis=0, return_counts=True)[1] % 2).any(): MATS[m]['double'] = True      # open skin, seen from both sides
    s = Shape(V, T, C, N, m, Matrix.Translation(loc) @ euler(rot))
    if not PARTS: part('body')
    PARTS[-1].obs.append(s); return s


def place(s, M): s.M = M @ s.M; return s


def warp(s, fn):
    """Move a shape's own vertices with fn(V) -> V, keeping its shading."""
    s.V = fn(s.V.copy()); return s


def planar_uv(s, x, z, size):
    """Map a picture flat on to a front-facing ring or dish."""
    s.uv = (s.V[s.T][:, :, [0, 2]] - (x, z)) / size + .5


AX = {'z': np.eye(3), 'x': np.array([[0, 0, 1], [1, 0, 0], [0, 1, 0]]), 'y': np.array([[1, 0, 0], [0, 0, -1], [0, 1, 0]])}


def rr(w, h, r, n=8, r2=None):
    """Rounded-rectangle outline, centred."""
    out = []; rs = [r, r, r2 if r2 is not None else r, r2 if r2 is not None else r]
    for q, (sx, sy) in enumerate(((1, 1), (-1, 1), (-1, -1), (1, -1))):
        R = max(rs[q], 1e-5)
        for i in range(n + 1):
            a = (q + i / n) * pi / 2; out.append((sx * (w / 2 - R) + R * cos(a), sy * (h / 2 - R) + R * sin(a)))
    return out


def _clean(p, ccw):
    p = np.array([tuple(q)[:2] for q in p], float); p = p[np.linalg.norm(p - np.roll(p, 1, 0), axis=1) > 1e-8]; q = np.roll(p, -1, 0); area = (p[:, 0] * q[:, 1] - q[:, 0] * p[:, 1]).sum(); return p if (area > 0) == ccw else p[::-1]


def _turn(p):
    e = np.roll(p, -1, 0) - p; L = np.linalg.norm(e, axis=1); d = e / L[:, None]; pd = np.roll(d, 1, 0); return d, L, np.arctan2(pd[:, 0] * d[:, 1] - pd[:, 1] * d[:, 0], (pd * d).sum(1))


def _round(p, b, seg):
    """Fillet corners sharper than 30 degrees with radius b."""
    d, L, t = _turn(p); n = len(p); sharp = abs(t) > math.radians(30); out = []
    for i in range(n):
        if not sharp[i]: out.append(p[i]); continue
        k = min(b * math.tan(abs(t[i]) / 2), .49 * L[i], .49 * L[i - 1]); u, v = p[i] - d[i - 1] * k, p[i] + d[i] * k; R = k / math.tan(abs(t[i]) / 2); s = 1 if t[i] > 0 else -1; c = u + R * s * np.array([-d[i - 1][1], d[i - 1][0]]); a0 = math.atan2(*(u - c)[::-1])
        m = max(1, round(seg * abs(t[i]) / (pi / 2))) if seg > 1 else 1; out += [c + R * np.array([cos(a0 + t[i] * j / m), sin(a0 + t[i] * j / m)]) for j in range(m + 1)]
    return np.array(out)


def prism(poly, d, loc, m, axis='z', b=.001, seg=2, holes=(), g=2, smooth=35, rot=(0, 0, 0)):
    """Extrude an outline by d, centred on loc, with rounded edges. x: outline is (y, z); y: (x, z)."""
    L_ = [_clean(poly, True)] + [_clean(h, False) for h in holes]; b = min(b, d * .49)
    if b > 0:
        L_ = [_round(p, b, seg) for p in L_]; lim = b
        for p in L_:
            _, L, t = _turn(p); k = np.tan(np.clip(t, -2.8, 2.8) / 2); s = k + np.roll(k, -1); q = s > 1e-9
            if q.any(): lim = min(lim, (L[q] / s[q]).min())
        b = lim
    V, T, N, off = [], [], [], 0; lay = []; ang = [pi / 2 * j / seg for j in range(seg + 1)] if b > 1e-7 else [0]
    prof = [(b * (1 - cos(a)), d / 2 - b + b * sin(a), cos(a), sin(a)) for a in ang] if b > 1e-7 else [(0, d / 2, 1, 0)]; prof = [(i, -z, c, -s) for i, z, c, s in reversed(prof)] + prof
    for p in L_:
        dr, L, t = _turn(p); nE = np.stack([dr[:, 1], -dr[:, 0]], 1); pE = np.roll(nE, 1, 0); mit = (nE + pE); mit /= np.maximum((mit * nE).sum(1), .2)[:, None]; sm = abs(t) < math.radians(smooth) if smooth else np.ones(len(p), bool); vn = nE + pE; vn /= np.maximum(np.linalg.norm(vn, axis=1), 1e-9)[:, None]
        n0 = np.where(sm[:, None], vn, nE); sm1 = np.roll(sm, -1); n1 = np.where(sm1[:, None], np.roll(vn, -1, 0), nE); n = len(p); i = np.arange(n); j = (i + 1) % n
        for z in prof: V.append(np.column_stack([p - mit * z[0], np.full(n, z[1])]))
        for k in range(len(prof) - 1):
            A, B = off + k * n, off + (k + 1) * n; c0, s0, c1, s1 = *prof[k][2:], *prof[k + 1][2:]; q = lambda nn, c, s: np.column_stack([nn * c, np.full(n, s)])
            T += [np.stack([A + i, A + j, B + j], 1), np.stack([A + i, B + j, B + i], 1)]; N += [np.stack([q(n0, c0, s0), q(n1, c0, s0), q(n1, c1, s1)], 1), np.stack([q(n0, c0, s0), q(n1, c1, s1), q(n0, c1, s1)], 1)]
        lay.append((off, off + (len(prof) - 1) * n, n)); off += n * len(prof)
    V = np.vstack(V); caps = [np.concatenate([np.arange(o[k], o[k] + o[2]) for o in lay]) for k in (0, 1)]; t = tri2(V[caps[1][:lay[0][2]], :2], [V[np.arange(o[1], o[1] + o[2]), :2] for o in lay[1:]])
    a = V[caps[1]][:, :2][t]; ar = (a[:, 1, 0] - a[:, 0, 0]) * (a[:, 2, 1] - a[:, 0, 1]) - (a[:, 2, 0] - a[:, 0, 0]) * (a[:, 1, 1] - a[:, 0, 1]); t[ar < 0] = t[ar < 0][:, ::-1]
    T += [caps[1][t], caps[0][t[:, ::-1]]]; N += [np.tile([0., 0, 1], (len(t), 3, 1)), np.tile([0., 0, -1], (len(t), 3, 1))]; R = AX[axis]
    return add((V @ R.T, np.vstack(T), None), m, loc, rot, g=g, N=np.vstack(N) @ R.T)


def box(d, loc, m, b=.002, seg=2, g=2, smooth=35, rot=(0, 0, 0)):
    b = min(b, min(d) * .49); return prism(rr(d[0], d[1], b, seg) if b > 0 else [(-d[0] / 2, -d[1] / 2), (d[0] / 2, -d[1] / 2), (d[0] / 2, d[1] / 2), (-d[0] / 2, d[1] / 2)], d[2], loc, m, b=b, seg=seg, g=g, rot=rot)


def lathe(prof, loc, m, n=48, axis='z', smooth=35, rot=(0, 0, 0)):
    """prof: (radius, height) from bottom to top. UVs wrap round the axis in metres."""
    size = MATS[m]['size']; prof = [p for i, p in enumerate(prof) if i == 0 or math.dist(p, prof[i - 1]) > 1e-9]; R = max(r for r, _ in prof); turns = max(1, round(2 * pi * R / size)); s = [0]; V, T, U, idx = [], [], [], []
    for i in range(1, len(prof)): s.append(s[-1] + math.dist(prof[i], prof[i - 1]))
    j = np.arange(n); j2 = (j + 1) % n; ou = rng.random(); a = 2 * pi * j / n; c = 0
    for r, z in prof:
        if r < 1e-6: V.append([[0, 0, z]]); idx.append(np.full(n, c)); c += 1
        else: V.append(np.column_stack([r * np.cos(a), r * np.sin(a), np.full(n, z)])); idx.append(c + j); c += n
    f = lambda k, i: np.column_stack([k * turns / n + ou, np.full(n, s[i] / size)])
    for i in range(len(prof) - 1):
        A, B = idx[i], idx[i + 1]; pa, pb = prof[i][0] < 1e-6, prof[i + 1][0] < 1e-6
        if not pa: T.append(np.stack([A, A[j2], B[j2]], 1)); U.append(np.stack([f(j, i), f(j + 1, i), f(j + (.5 if pb else 1), i + 1)], 1))
        if not pb: T.append(np.stack([A, B[j2], B], 1)); U.append(np.stack([f(j + (.5 if pa else 0), i), f(j + 1, i + 1), f(j, i + 1)], 1))
    V = np.vstack(V); T = np.vstack(T); U = np.vstack(U); q = V[T]; vol = np.einsum('ij,ij->i', q[:, 0], np.cross(q[:, 1], q[:, 2])).sum()
    closed = (prof[0][0] < 1e-6 and prof[-1][0] < 1e-6) or math.dist(prof[0], prof[-1]) < 1e-9; nz = prof[-1][1] - prof[0][1]
    if (vol < 0 if closed or abs(nz) < 1e-9 else nz < 0 and vol < 0): T, U = T[:, ::-1], U[:, ::-1]
    return add((V @ AX[axis].T, T, U), m, loc, rot, uv=None, smooth=max(smooth, 400 / n + 5) if smooth else 0)


def rcyl(r, h, b=.001, n=3):
    """Lathe profile of a cylinder with rounded rims, base at 0."""
    p = [(0, 0)] + [(r - b + b * sin(a), b - b * cos(a)) for a in [i / n * pi / 2 for i in range(n + 1)]]
    return p + [(x, h - z) for x, z in reversed(p)]


def cyl(r, h, loc, m, b=.001, axis='z', n=32, **k):
    """Cylinder centred on loc."""
    b = min(b, r * .49, h * .49); p = [(x, z - h / 2) for x, z in rcyl(r, h, b)]
    return lathe(p, loc, m, n=n, axis=axis, **k)


def smoothpath(pts, k=8):
    pts = [Vector(p) for p in pts]; out = []
    for i in range(len(pts) - 1):
        a, b, c, d = pts[max(i - 1, 0)], pts[i], pts[i + 1], pts[min(i + 2, len(pts) - 1)]
        for j in range(k):
            t = j / k; out.append(.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3))
    return out + [pts[-1]]


def fillet(pts, r, n=6):
    """Polyline with rounded corners, for bent tube."""
    pts = [Vector(p) for p in pts]; out = [pts[0]]
    for a, b, c in zip(pts, pts[1:], pts[2:]):
        u, v = (a - b), (c - b); t = min(r, u.length * .49, v.length * .49); p, q = b + u.normalized() * t, b + v.normalized() * t
        out += [(1 - s) ** 2 * p + 2 * s * (1 - s) * b + s * s * q for s in [i / n for i in range(n + 1)]]
    return out + [pts[-1]]


def tube(pts, r, m, n=12, sec=None, closed=False, caps=True, up=None, smooth=None, **k):
    """Sweep a round (or given `sec`) section along points. r may be a function of 0..1."""
    pts = [Vector(p) for p in pts]; size = MATS[m]['size']; N = len(pts); V, L = [], [0]
    u = None; S = np.array(sec or [(cos(2 * pi * j / n), sin(2 * pi * j / n)) for j in range(n)], float); M = len(S)
    for i in range(N):
        a, b = (pts[(i - 1) % N], pts[(i + 1) % N]) if closed else (pts[max(i - 1, 0)], pts[min(i + 1, N - 1)]); T = (b - a).normalized()
        if u is None: u = Vector(up) if up else (Vector((0, 0, 1)) if abs(T.z) < .9 else Vector((1, 0, 0)))
        if i: L.append(L[-1] + (pts[i] - pts[i - 1]).length)
        u = (u - T * u.dot(T)).normalized(); w = T.cross(u); R = r(i / (N - 1)) if callable(r) else r; V.append(np.array(list(pts[i])) + (S[:, 1:] * np.array(list(u)) + S[:, :1] * np.array(list(w))) * R)
    per = np.linalg.norm(V[0] - np.roll(V[0], 1, 0), axis=1).sum(); t = max(per / size, .001); V = np.vstack(V); j = np.arange(M); j2 = (j + 1) % M; F, U = [], []; ou = rng.random()
    for i in range(N if closed else N - 1):
        A, B = i * M, (i + 1) % N * M; l0 = L[i] / size; l1 = (L[i + 1] if i + 1 < N else L[i] + (pts[0] - pts[-1]).length) / size; a, b = np.column_stack([j / M * t + ou, np.full(M, l0)]), np.column_stack([(j + 1) / M * t + ou, np.full(M, l0)]); c, d = np.column_stack([(j + 1) / M * t + ou, np.full(M, l1)]), np.column_stack([j / M * t + ou, np.full(M, l1)])
        F += [np.stack([A + j, A + j2, B + j2], 1), np.stack([A + j, B + j2, B + j], 1)]; U += [np.stack([a, b, c], 1), np.stack([a, c, d], 1)]
    if caps and not closed:
        q = tri2(S); e = np.repeat((S[q] * .5 / max(size / .02, 1))[None], 2, 0); F += [q, q[:, ::-1] + (N - 1) * M]; U += [e[0], e[1]]; k0 = len(F)
    F, U = np.vstack(F), np.vstack(U); side = len(F) - (2 * len(q) if caps and not closed else 0)
    def vol(f): a = V[f] - V[0]; return np.einsum('ij,ij->i', a[:, 0], np.cross(a[:, 1], a[:, 2])).sum()
    ring = V[:M] - V[:M].mean(0); a = V[F[:side]]; nn = np.cross(a[:, 1] - a[:, 0], a[:, 2] - a[:, 0]); cen = np.repeat(np.arange(side // M) // 2, M); mid = V.reshape(N, M, 3).mean(1); flip = ((a.mean(1) - (mid[cen] + mid[(cen + 1) % N]) / 2) * nn).sum() < 0
    if flip: F[:side], U[:side] = F[:side, ::-1].copy(), U[:side, ::-1].copy()
    if side < len(F):
        h = len(q)
        for s, e, T in ((side, side + h, pts[0] - pts[1]), (side + h, side + 2 * h, pts[-1] - pts[-2])):
            a = V[F[s:e]]
            if (np.cross(a[:, 1] - a[:, 0], a[:, 2] - a[:, 0]) @ np.array(list(T))).sum() < 0: F[s:e], U[s:e] = F[s:e, ::-1].copy(), U[s:e, ::-1].copy()
    return add((V, F, U), m, uv=None, smooth=smooth or (75 if sec is None else 35), **k)


def grid(fn, nu, nv, m, thick=0, uv='metres', loc=(0, 0, 0), rot=(0, 0, 0), smooth=50):
    """Surface from fn(u, v) -> point, u, v in 0..1. thick makes it a shell."""
    G = np.array([[list(fn(i / nu, j / nv))[:3] for j in range(nv + 1)] for i in range(nu + 1)], float); size = MATS[m]['size']; su = np.r_[0, np.linalg.norm(np.diff(G[:, nv // 2], axis=0), axis=1).cumsum()]; sv = np.r_[0, np.linalg.norm(np.diff(G[nu // 2], axis=0), axis=1).cumsum()]
    if uv == 'unit': su, sv = np.arange(nu + 1) / nu, np.arange(nv + 1) / nv
    else: su, sv = su / size, sv / size
    V = G.reshape(-1, 3); W = np.stack(np.meshgrid(su, sv, indexing='ij'), -1).reshape(-1, 2); id = np.arange(len(V)).reshape(nu + 1, nv + 1); a, b, c, d = id[:-1, :-1].ravel(), id[1:, :-1].ravel(), id[1:, 1:].ravel(), id[:-1, 1:].ravel(); T = np.vstack([np.stack([a, b, c], 1), np.stack([a, c, d], 1)])
    if thick:
        N = np.zeros_like(V); np.add.at(N, T.ravel(), shade(V, T, 0).reshape(-1, 3)); N /= np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-9); k = len(V); rim = np.r_[id[:-1, 0], id[-1, :-1], id[:0:-1, -1], id[0, :0:-1]]; r2 = np.roll(rim, -1)
        V = np.vstack([V + N * thick / 2, V - N * thick / 2]); W = np.vstack([W, W]); T = np.vstack([T, T[:, ::-1] + k, np.stack([rim, rim + k, r2 + k], 1), np.stack([rim, r2 + k, r2], 1)])
    return add((V, T, W[T]), m, loc, rot, uv=None, smooth=smooth)


def cushion(w, d, h, loc, m, rot=(0, 0, 0), p=5, puff=.35, n=28, wrinkle=.004, seam=None, shape=None, g=1, dimple=()):
    """Upholstered pad: superellipse plan, crowned faces, crease noise, optional piping material."""
    c = np.linspace(-1, 1, n + 2); u, v = [q.ravel() for q in np.meshgrid(c, c, indexing='ij')]; o = np.ones_like(u); P_ = np.vstack([np.stack(q, 1) for q in ((u, v, o), (v, u, -o), (o, u, v), (-o, v, u), (v, o, u), (u, -o, v))])
    id = np.arange((n + 2) ** 2).reshape(n + 2, n + 2); a, b, e, f = id[:-1, :-1].ravel(), id[1:, :-1].ravel(), id[1:, 1:].ravel(), id[:-1, 1:].ravel(); T = np.vstack([np.stack([a, b, e], 1), np.stack([a, e, f], 1)]); T = np.vstack([T + k * (n + 2) ** 2 for k in range(6)])
    _, i, inv = np.unique(np.round(P_, 6), axis=0, return_index=True, return_inverse=True); V = P_[i]; T = inv.ravel()[T]; s0 = rng.random() * 50; out = []
    for x, y, z in V:
        q = 9; k = max(abs(x), abs(y), abs(z)) / (abs(x) ** q + abs(y) ** q + abs(z) ** q) ** (1 / q); x, y, z = x * k, y * k, z * k
        crown = max(0, 1 - abs(x) ** 2.4) ** .5 * max(0, 1 - abs(y) ** 2.4) ** .5; X, Y, Z = x * w / 2, y * d / 2, z * (1 - puff + puff * crown) * h / 2; e = max(abs(x), abs(y))
        nz = noise((X * 9 + s0, Y * 9, Z * 9)) * .6 + noise((X * 22 * (1 + abs(y)), Y * 22 * (1 + abs(x)), s0)) * .5 * e ** 3; Z += wrinkle * nz * (1 if z > 0 else .3) * (1 if abs(z) > .3 else .4)
        for dx, dy, dr, dd in dimple:
            t = math.hypot(X - dx, Y - dy) / dr
            if z > 0: Z -= dd * math.exp(-t * t)
        r = Vector((X, Y, Z)); out.append(tuple(shape(r) if shape else r))
    ob = add((np.array(out), T, None), m, loc, rot, g=g, smooth=0)
    if seam:
        pts = []
        for i in range(96):
            a = 2 * pi * i / 96; c, s = cos(a), sin(a); k = 1 / (abs(c) ** 9 + abs(s) ** 9) ** (1 / 9); q = Vector((c * k * w / 2, s * k * d / 2, 0)); pts.append(shape(q) if shape else q)
        M4 = Matrix.Translation(loc) @ euler(rot); tube([M4 @ q for q in pts], .0032, seam, n=8, closed=True)
    return ob


def decal(w, h, loc, m, rot=(0, 0, 0), poly=None):
    """A flat picture facing -Y (upright, readable from the front) before `rot`. poly: outline in metres."""
    q = _clean(poly or [(-w / 2, -h / 2), (w / 2, -h / 2), (w / 2, h / 2), (-w / 2, h / 2)], True); t = tri2(q); a = q[t]; ar = (a[:, 1, 0] - a[:, 0, 0]) * (a[:, 2, 1] - a[:, 0, 1]) - (a[:, 2, 0] - a[:, 0, 0]) * (a[:, 1, 1] - a[:, 0, 1]); t[ar < 0] = t[ar < 0][:, ::-1]; keep = MATS[m]['double']
    s = add((np.column_stack([q[:, 0], 0 * q[:, 0], q[:, 1]]), t, (q / (w, h) + .5)[t]), m, loc, rot, uv=None, smooth=0); MATS[m]['double'] = keep; return s


FLAT = (-pi / 2, 0, 0)  # lays a decal face up, its top edge towards the back


def screw(loc, r, m, axis='z', s=1):
    """Small countersunk hex-socket head. s flips it."""
    p = [(0, -r * .55), (r * .5, -r * .55), (r * .52, 0), (r * .85, 0), (r, -r * .12), (r, -r * .5)]
    return lathe([(a, z * s) for a, z in p], loc, m, n=18, axis=axis)


def ball(level):
    """Icosphere vertices and triangles."""
    p = (1 + 5 ** .5) / 2; V = np.array([(-1, p, 0), (1, p, 0), (-1, -p, 0), (1, -p, 0), (0, -1, p), (0, 1, p), (0, -1, -p), (0, 1, -p), (p, 0, -1), (p, 0, 1), (-p, 0, -1), (-p, 0, 1)], float); T = np.array([(0, 11, 5), (0, 5, 1), (0, 1, 7), (0, 7, 10), (0, 10, 11), (1, 5, 9), (5, 11, 4), (11, 10, 2), (10, 7, 6), (7, 1, 8), (3, 9, 4), (3, 4, 2), (3, 2, 6), (3, 6, 8), (3, 8, 9), (4, 9, 5), (2, 4, 11), (6, 2, 10), (8, 6, 7), (9, 8, 1)])
    for _ in range(level):
        a, b, c = V[T[:, 0]], V[T[:, 1]], V[T[:, 2]]; Q = np.concatenate([np.stack(t, 1) for t in ((a, a + b, a + c), (b, b + c, b + a), (c, c + a, c + b), (a + b, b + c, c + a))]).reshape(-1, 3); Q /= np.linalg.norm(Q, axis=1, keepdims=True); V, i = np.unique(np.round(Q, 9), axis=0, return_inverse=True); T = i.reshape(-1, 3)
    return V / np.linalg.norm(V, axis=1, keepdims=True), T


# ---------------------------------------------------------------- shared details
def blob(balls, m, loc=(0, 0, 0), voxel=.002, smooth=8, **k):
    """One skin over overlapping ellipsoids: (centre, radii, rotation). `smooth` softens the joins."""
    from scipy.ndimage import gaussian_filter
    from skimage.measure import marching_cubes
    C = np.array([b[0] for b in balls], float); R = np.array([b[1] for b in balls], float); lo = (C - R.max(1, keepdims=True)).min(0) - voxel * 6; hi = (C + R.max(1, keepdims=True)).max(0) + voxel * 6; n = np.ceil((hi - lo) / voxel).astype(int); G = np.stack(np.meshgrid(*[lo[i] + np.arange(n[i]) * voxel for i in range(3)], indexing='ij'), -1); D = np.full(G.shape[:3], 1.)
    for b in balls:
        q = (G - np.array(b[0], float)) @ euler(b[2] if len(b) > 2 else (0, 0, 0)).a[:3, :3] / np.array(b[1], float); r = np.sqrt((q ** 2).sum(-1)); D = np.minimum(D, (r - 1) * min(b[1]))
    D = gaussian_filter(np.clip(D, -voxel * 6, voxel * 6), smooth ** .5 * .55); V, T, _, _ = marching_cubes(D, 0., spacing=(voxel,) * 3); V += lo; a = V[T]
    if np.einsum('ij,ij->i', a[:, 0], np.cross(a[:, 1], a[:, 2])).sum() < 0: T = T[:, ::-1]
    return add((V, T.astype(int), None), m, loc, smooth=0, **k)


def picture(w, h, bg='#000000'):
    im = Image.new('RGB', (int(w), int(h)), bg); return im, ImageDraw.Draw(im)


def label(text, h, m, loc, rot=(0, 0, 0), ink='#e8e8e8', bg='#1a1a1c', weight='Medium', pad=.25, rough=.45, metal=0.):
    """Printed text on a tight patch the colour of what it sits on; h is the letter height in metres."""
    f = font(72, weight); w = f.getlength(text); im, d = picture(w + 144 * pad, 100, bg)
    d.text((im.width / 2, 50), text, font=f, fill=ink, anchor='mm')
    H = h * 100 / 54; return decal(H * im.width / 100, H, loc, mat(m, pic=im, rough=rough, metal=metal), rot)


def dawn(w, h, seed=3, sky=('#20304e', '#e7a06a'), land=('#6a6f8e', '#141a2a')):
    """Painted ridge-line wallpaper."""
    r = np.random.default_rng(seed); a, b = np.array(lin(sky[0])), np.array(lin(sky[1])); y = np.linspace(0, 1, h)[:, None, None]
    im = a + (b - a) * np.clip(y * 1.7, 0, 1) ** 1.4 * np.ones((h, w, 1)); x = np.linspace(0, 1, w)
    gx, gy = np.meshgrid(x, np.linspace(0, 1, h)); g = np.exp(-(((gx - .68) * w / h) ** 2 + (gy - .5) ** 2) * 9)[..., None]; im = im + g * np.array([.45, .32, .14])
    A, B = np.array(lin(land[0])), np.array(lin(land[1]))
    for i in range(6):
        t = i / 5; e = .46 + .1 * i; line = e + sum(np.sin(x * 2 * pi * f + r.random() * 9) * .09 / f ** 1.1 * (.5 + r.random()) * (1 - .4 * t) for f in (1, 2, 3, 5, 8, 13, 21, 34, 55))
        k = np.clip((gy - line[None, :]) * h / 1.5, 0, 1)[..., None]; c = A + (B - A) * t; fog = np.clip(1 - (gy - line[None, :]) * 5, 0, 1)[..., None] * .18 * (1 - t)
        im = im * (1 - k) + (c + fog) * k
    return Image.fromarray((np.clip(im, 0, 1) * 255).astype('uint8'))


WORDS = 'the of and to in a is that for it as was with be by on not he this are or his from at which but have an had they you were their one all we can her has there been if more when will would who so no'.split()
WORDS += 'garden window morning letter river number house paper light table story quiet summer record village silver winter travel music harbour'.split()


def text_block(d, x, y, w, size, lines, ink='#2a2a2c', weight='Regular', lead=1.5, seed=1):
    r = random.Random(seed); f = font(size, weight)
    for i in range(lines):
        s = ''; end = w * (r.uniform(.35, .8) if i % 6 == 5 else 1)
        while True:
            t = (s + ' ' + r.choice(WORDS)).strip()
            if f.getlength(t) > end: break
            s = t
        d.text((x, y + i * size * lead), s, font=f, fill=ink)


PENS = {  # single-stroke letters: polylines on a grid with the baseline at 0, x-height 4, ascender 8
    'a': '4,3 3,4 1,4 0,2 1,0 3,0 4,2 4,4 4,1 5,0', 'b': '0,8 0,0 2,0 4,1 4,3 2,4 0,3', 'c': '4,3 3,4 1,4 0,2 1,0 3,0 4,1', 'd': '4,3 2,4 0,3 0,1 2,0 4,1 4,8 4,0 5,0', 'e': '0,2 4,2 4,3 3,4 1,4 0,2 1,0 3,0 4,1',
    'f': '4,7 3,8 2,7 2,0|0,4 4,4', 'g': '4,3 2,4 0,3 0,1 2,0 4,1 4,4 4,-3 2,-4 0,-3', 'h': '0,8 0,0 0,2 2,4 4,3 4,0', 'i': '1,4 1,1 2,0|1,6 1,6.3', 'j': '2,4 2,-3 1,-4 -1,-3|2,6 2,6.3', 'k': '0,8 0,0|4,4 0,2 4,0', 'l': '1,8 1,1 2,0',
    'm': '0,4 0,0 0,3 1.5,4 3,3 3,0 3,3 4.5,4 6,3 6,0', 'n': '0,4 0,0 0,2 2,4 4,3 4,0', 'o': '2,4 0,3 0,1 2,0 4,1 4,3 2,4 3,4', 'p': '0,4 0,-4 0,3 2,4 4,3 4,1 2,0 0,1', 'q': '4,3 2,4 0,3 0,1 2,0 4,1 4,4 4,-4 5,-3', 'r': '0,4 0,0 0,2 2,4 3,4',
    's': '4,3.5 2,4 .5,3 3.5,1.2 2,0 0,.6', 't': '2,7 2,1 3,0 4,.5|0,4.6 4,4.6', 'u': '0,4 0,1 2,0 4,1 4,4 4,0 5,0', 'v': '0,4 2,0 4,4', 'w': '0,4 1.5,0 3,3 4.5,0 6,4', 'x': '0,4 4,0|4,4 0,0', 'y': '0,4 0,1 2,0 4,1 4,4 4,-3 2,-4 0,-3', 'z': '0,4 4,4 0,0 4,0'}


def handwrite(d, x, y, text, s, ink, r, width=3):
    """Joined-up pen writing on the baseline y; s is the x-height in pixels."""
    k = s / 4; last = None
    for ch in text:
        if ch == ' ': x += s * r.uniform(.8, 1.15); last = None; continue
        g = PENS[ch]; tilt = .22 + r.uniform(-.04, .04); q = k * r.uniform(.92, 1.08); dy = r.uniform(-.07, .07) * s; wd = max(float(p.split(',')[0]) for p in g.split('|')[0].split())
        for n, st in enumerate(g.split('|')):
            p = [tuple(map(float, a.split(','))) for a in st.split()]; p = [Vector((x + (a * .82 + b * tilt) * q + r.uniform(-.1, .1) * k, y + dy - b * q + r.uniform(-.12, .12) * k)) for a, b in p]
            if n == 0 and last is not None: p = [last] + p
            c = [(v.x, v.y) for v in smoothpath(p, 5)] if len(p) > 1 else [(p[0].x, p[0].y)] * 2
            for a, b in zip(c, c[1:]): d.line([a, b], fill=ink, width=max(1, round(width * (1.15 if b[1] > a[1] else .85))))
            if n == 0: end = p[-1]
        last = end; x += (wd * .82 + 1.5) * q * r.uniform(.93, 1.08)
    return x


def desktop(w, h, seed=3, code=True):
    """An invented desktop with wallpaper, windows and a task bar."""
    im = dawn(w, h, seed); d = ImageDraw.Draw(im); s = h / 1080
    def win(x, y, W, H, bg, title):
        d.rounded_rectangle([x + 6 * s, y + 10 * s, x + W + 6 * s, y + H + 14 * s], 14 * s, fill='#10131c'); d.rounded_rectangle([x, y, x + W, y + H], 12 * s, fill=bg)
        for i, c in enumerate(('#6d727d', '#6d727d', '#b5625a')): d.ellipse([x + W - (90 - i * 28) * s, y + 13 * s, x + W - (76 - i * 28) * s, y + 27 * s], fill=c)
        d.text((x + 20 * s, y + 10 * s), title, font=font(17 * s, 'SemiBold'), fill='#8f96a3')
    if code:
        X, Y, W, H = w * .06, h * .09, w * .5, h * .74; win(X, Y, W, H, '#1b1f29', 'notes / draft'); r = random.Random(seed)
        for i in range(27):
            yy = Y + (54 + i * 27) * s; d.text((X + 22 * s, yy), f'{i + 1:>2}', font=font(15 * s), fill='#4a5160'); xx = X + (64 + 28 * r.choice((0, 1, 1, 2))) * s
            for _ in range(r.randint(0, 5)):
                L = r.uniform(30, 130) * s
                if xx + L > X + W - 30 * s: break
                d.rounded_rectangle([xx, yy + 5 * s, xx + L, yy + 14 * s], 4 * s, fill=r.choice(['#7aa2d8', '#c8ccd6', '#d59b6a', '#8dbb8a', '#a98cc9'])); xx += L + 12 * s
        X, Y, W, H = w * .59, h * .15, w * .34, h * .56; win(X, Y, W, H, '#f4f3f0', 'Reading'); d.text((X + 34 * s, Y + 56 * s), 'Field notes', font=font(34 * s, 'Bold'), fill='#22242a')
        text_block(d, X + 34 * s, Y + 118 * s, W - 68 * s, 17 * s, int((H - 150 * s) / (17 * 1.5 * s)), '#3b3e46', seed=seed)
    d.rounded_rectangle([w * .5 - 260 * s, h - 66 * s, w * .5 + 260 * s, h - 14 * s], 16 * s, fill='#232936')
    for i, c in enumerate(('#d9dde6', '#5f8fce', '#d58a55', '#77a981', '#9b7fc0', '#c96a66', '#e0be66', '#6d7686')):
        x = w * .5 + (i - 4) * 62 * s + 12 * s; d.rounded_rectangle([x, h - 58 * s, x + 38 * s, h - 22 * s], 10 * s, fill=c)
    d.text((w - 30 * s, h - 40 * s), '9:42', font=font(20 * s, 'SemiBold'), fill='#e6e8ee', anchor='rm')
    return im


def display(w, h, pic, loc, name='display', rot=(0, 0, 0), estr=.9):
    """Lit glass panel facing -Y."""
    return decal(w, h, loc, mat(name, pic=Image.new('RGB', (64, 64), '#050506'), rough=.08, emit=pic, estr=estr), rot)


COVERS = ['#7a2f2a', '#23405c', '#2f4f3e', '#c9b48a', '#3a3a40', '#8a5a34', '#5b3a57', '#b4b0a4', '#a4482f', '#1f2a36', '#6e7f73', '#d0a14a']
TITLES = ['The Long Harbour', 'Winter Gardens', 'Notes on Light', 'Salt and Cedar', 'A Field Guide to Rivers', 'The Quiet House', 'Collected Letters', 'Practical Joinery', 'Maps of the North', 'Bread', 'Small Engines', 'The Orchard Year',
          'Atlas of Clouds', 'Seven Bridges', 'Tidal', 'On Drawing', 'The Clockmaker', 'Stone Walls', 'Essays', 'Evening Trains', 'Birds of the Coast', 'Modern Rooms', 'The Paper Mill', 'Foundations']


def spine_atlas(n, seed, cols=8):
    """Invented covers. Each cell: left quarter is the spine, the rest the front. Returns material and cell lookup."""
    r = random.Random(seed); rows = math.ceil(n / cols); cw, ch = 256, 384; im, d = picture(cw * cols, ch * rows); order = r.sample(range(len(TITLES)), min(n, len(TITLES)))
    for i in range(n):
        x, y = i % cols * cw, i // cols * ch; bg = COVERS[(i * 5 + seed) % len(COVERS)]; ink = '#1f1d1a' if sum(lin(bg)) > 1.75 else '#eadfc4'; t = TITLES[order[i % len(order)]]; d.rectangle([x, y, x + cw, y + ch], fill=bg)
        style = r.randrange(4); g = Image.new('L', (ch, 64), 0); q = ImageDraw.Draw(g); fs = 30
        while font(fs, 'SemiBold').getlength(t) > ch * .66: fs -= 1
        if style == 1: d.rectangle([x, y + ch - 60, x + 64, y + ch - 1], fill=COVERS[(i * 7 + 3) % len(COVERS)])
        q.text((ch * .10, 32), t, font=font(fs, 'SemiBold'), fill=255, anchor='lm'); q.text((ch * .95, 32), r.choice(['A. Marlow', 'R. Tane', 'J. Holt', 'M. Osei', 'L. Brandt', 'E. Nakano'])[3:], font=font(18), fill=255, anchor='rm') if style != 1 else None; g = g.rotate(-90, expand=True); im.paste(ink, (x, y), g)
        if style in (0, 2):
            for yy in (18, 26, ch - 20): d.rectangle([x, y + yy, x + 64, y + yy + 2], fill=ink)
        # front
        words = t.split(); f = font(32, 'Bold'); L = ['']
        for w in words:
            if f.getlength((L[-1] + ' ' + w).strip()) > 160: L.append(w)
            else: L[-1] = (L[-1] + ' ' + w).strip()
        for k, l in enumerate(L): d.text((x + 84, y + 40 + k * 38), l, font=f, fill=ink)
        c2 = COVERS[(i * 7 + 3) % len(COVERS)]
        if style == 0: d.ellipse([x + 100, y + 200, x + 230, y + 330], fill=c2)
        elif style == 1: d.rectangle([x + 64, y + 230, x + cw, y + 330], fill=c2)
        elif style == 2:
            for k in range(6): d.arc([x + 84 + k * 11, y + 200 + k * 11, x + 236 - k * 11, y + 352 - k * 11], 0, 360, fill=ink, width=3)
        else: d.polygon([(x + 84, y + 340), (x + 160, y + 210), (x + 236, y + 340)], fill=c2)
    a = np.asarray(im).astype(float); H, W_ = a.shape[:2]; N = max(H, W_); N += N % 2; weave = fnoise(N, .6, 3, 5)[:H, :W_] + fnoise(N, 3, .6, 6)[:H, :W_]; wear = np.clip(fnoise(N, 14, 14, 7)[:H, :W_], -2, 2)
    a = a * (1 + .035 * weave[..., None] + .035 * wear[..., None])
    for e in range(5): a[:, e::cw] = a[:, e::cw] * .8 + 40; a[e::ch] = a[e::ch] * .8 + 36; a[ch - 1 - e::ch] = a[ch - 1 - e::ch] * .8 + 36   # rubbed edges
    m = mat('book_covers', pic=Image.fromarray(a.clip(0, 255).astype('uint8')), rough=.62)
    return m, lambda i: (i % cols / cols, 1 - (i // cols + 1) / rows, 1 / cols, 1 / rows)


def book(i, atlas, T, H, D, M, pages, hard=True):
    """Standing book: spine towards -Y, thickness along X, resting on z = 0; M places it."""
    m, cell = atlas; u0, v0, du, dv = cell(i); t = .0026 if hard else .0006; o = []; rnd = .004 if hard else .0012; lip = .003 if hard else 0
    pts = [(-T / 2, D / 2), (-T / 2, -D / 2 + .004)]; fr = [.99, .955]
    for k in range(9): s = k / 8; pts.append((-T / 2 + T * s, -D / 2 + .002 - rnd * sin(pi * s) ** .8)); fr.append(-.001 - s)      # negatives index the spine
    pts += [(T / 2, -D / 2 + .004), (T / 2, D / 2)]; fr += [.27, 1.]
    c = Vector((0, 0)); inn = []
    for x, y in pts: inn.append((max(-T / 2 + t, min(T / 2 - t, x)), y + (t if y < -D / 2 + .0035 else 0)))
    bm = Skin(); U = [(.25 * (-f - .001)) if f < 0 else f for f in fr]
    lay = [[[bm.vert((x, y, z)) for x, y in P] for z in (0, H)] for P in (pts, inn)]
    n = len(pts)
    def quad(vs, uv):
        bm.face(vs, [(u0 + a * du * .992 + .004 * du, v0 + b * dv) for a, b in uv])
    for k in range(n - 1):
        a, b = U[k], U[k + 1]
        if fr[k] == .955 and fr[k + 1] < 0: a = b
        if fr[k] < 0 and fr[k + 1] == .27: b = a
        quad((lay[0][0][k], lay[0][0][k + 1], lay[0][1][k + 1], lay[0][1][k]), ((a, 0), (b, 0), (b, 1), (a, 1))); quad((lay[1][0][k + 1], lay[1][0][k], lay[1][1][k], lay[1][1][k + 1]), ((.95, .1), (.95, .1), (.95, .12), (.95, .12)))
        for z in (0, 1): quad((lay[0][z][k], lay[0][z][k + 1], lay[1][z][k + 1], lay[1][z][k]) if z else (lay[0][z][k + 1], lay[0][z][k], lay[1][z][k], lay[1][z][k + 1]), ((a, z), (b, z), (b, z), (a, z)))
    for k in (0, n - 1): quad((lay[0][0][k], lay[0][1][k], lay[1][1][k], lay[1][0][k]), ((.99, 0), (.99, 1), (.98, 1), (.98, 0)))
    o.append(add(bm.mesh(), m, uv=None, smooth=40))
    o.append(prism([(x, y) for x, y in rr(T - 2 * t - .0001, D - lip - t - .001, .0008, 2)], H - 2 * lip, (0, -lip / 2 + t / 2 + .0002, H / 2), pages, b=0, g=0))
    if hard:
        for z in (lip, H - lip): o.append(tube([(-T / 2 + t + .001, -D / 2 + t + .0035, z), (T / 2 - t - .001, -D / 2 + t + .0035, z)], .0011, mat('headband', 'cloth', '#b9a98a', .8, 0, .004), n=6))
    for q in o: place(q, M)
    return o


# ---------------------------------------------------------------- finish
def finish(id, title, tags, tex=2048):
    """Write <id>.glb and its index.json entry."""
    import fcntl
    W = [(p, [(s, (s.V @ s.M.a[:3, :3].T) + s.M.a[:3, 3]) for s in p.obs]) for p in PARTS if p.obs]; pts = np.vstack([v @ np.eye(3) if not any(p.rot) else (v - list(p.pivot)) @ euler(p.rot).a[:3, :3].T + list(p.pivot) for p, q in W for _, v in q]); lo, hi = pts.min(0), pts.max(0); shift = np.array([-(lo[0] + hi[0]) / 2, -(lo[1] + hi[1]) / 2, -lo[2]])
    Y = np.array([[1, 0, 0], [0, 0, 1], [0, -1, 0]], float); blob_ = bytearray(); views, acc, meshes, nodes, images, textures, mats, seen, mid = [], [], [], [], [], [], [], {}, {}; tris = 0; ext = set()
    def view(b, target=None):
        blob_.extend(b'\0' * (-len(blob_) % 4)); v = {'buffer': 0, 'byteOffset': len(blob_), 'byteLength': len(b)}; target and v.update(target=target); blob_.extend(b); views.append(v); return len(views) - 1
    def accessor(a, comp, kind, target): acc.append({'bufferView': view(a.tobytes(), target), 'componentType': comp, 'count': len(a), 'type': kind, **({'min': a.min(0).tolist(), 'max': a.max(0).tolist()} if kind == 'VEC3' and target == 34962 and len(acc) >= 0 else {})}); return len(acc) - 1
    def image(im, limit, q, png=False):
        im = im if isinstance(im, Image.Image) else Image.fromarray(im); k = min(1, limit / max(im.size)); im = im if k == 1 else im.resize([max(1, round(v * k)) for v in im.size], Image.LANCZOS); f = io.BytesIO()
        if png: im.quantize(256, method=Image.Quantize.FASTOCTREE, dither=Image.Dither.NONE).save(f, 'PNG', optimize=True)
        else: im.convert('RGB').save(f, 'JPEG', quality=q, subsampling=0 if q > 88 else 2)
        b = f.getvalue(); h = hashlib.md5(b).digest()
        if h not in seen: images.append({'bufferView': view(b), 'mimeType': 'image/png' if png else 'image/jpeg'}); textures.append({'sampler': 0, 'source': len(images) - 1}); seen[h] = len(textures) - 1
        return {'index': seen[h]}
    def material(name):
        if name in mid: return mid[name]
        s = MATS[name]; m = {'name': name}; e = {}
        if s['double']: m['doubleSided'] = True
        if 'glass' in s: m['pbrMetallicRoughness'] = {'baseColorFactor': [*[v ** 2.2 for v in s['glass']], 1], 'metallicFactor': 0, 'roughnessFactor': s['rough']}; e = {'KHR_materials_transmission': {'transmissionFactor': 1}, 'KHR_materials_ior': {'ior': 1.45}}
        else:
            cut = s['al'] is not None; c = np.dstack([s['color'], (s['al'] * 255).astype('uint8')]) if cut else s['color']; o = image(s['orm'], tex // 2, 85); m['pbrMetallicRoughness'] = {'baseColorTexture': image(c, tex, 90, cut), 'metallicRoughnessTexture': o}; m['occlusionTexture'] = o
            if cut: m['alphaMode'], m['alphaCutoff'] = 'MASK', .5
            if s['alpha'] < 1: m['alphaMode'] = 'BLEND'; m['pbrMetallicRoughness']['baseColorFactor'] = [1, 1, 1, s['alpha']]
            if s['nor'] is not None: m['normalTexture'] = {**image(s['nor'], tex // 2, 90), 'scale': s['n']}
            if s['emit'] is not None:
                k = s['estr']; f = min(k, 1.)
                if isinstance(s['emit'], str): m['emissiveFactor'] = [f * v ** 2.2 for v in lin(s['emit'])]
                else: m['emissiveTexture'] = image(s['emit'], 2048, 92); m['emissiveFactor'] = [f] * 3
                if k > 1: e['KHR_materials_emissive_strength'] = {'emissiveStrength': k}
            if s['coat']: e['KHR_materials_clearcoat'] = {'clearcoatFactor': s['coat'], 'clearcoatRoughnessFactor': .05}
            if s['sheen']: e['KHR_materials_sheen'] = {'sheenColorFactor': [s['sheen']] * 3, 'sheenRoughnessFactor': .5}
        if e: m['extensions'] = e; ext.update(e)
        mats.append(m); mid[name] = len(mats) - 1; return mid[name]
    for p, obs in W:
        by = {}
        for s, v in obs: by.setdefault(s.mat, []).append((s, v))
        prims = []
        for name, L in by.items():
            C = np.vstack([np.concatenate([(v - list(p.pivot))[s.T], s.N @ s.M.a[:3, :3].T, s.uv], 2).reshape(-1, 8) for s, v in L]); C = C.astype('f4'); u, i = np.unique(np.round(C, 6), axis=0, return_inverse=True); i = i.ravel(); tris += len(i) // 3
            nn = u[:, 3:6] @ Y.T; nn /= np.maximum(np.linalg.norm(nn, axis=1, keepdims=True), 1e-9); uv = u[:, 6:].copy(); uv[:, 1] = 1 - uv[:, 1]
            prims.append({'attributes': {'POSITION': accessor((u[:, :3] @ Y.T).astype('<f4'), 5126, 'VEC3', 34962), 'NORMAL': accessor(nn.astype('<f4'), 5126, 'VEC3', 34962), 'TEXCOORD_0': accessor(uv.astype('<f4'), 5126, 'VEC2', 34962)}, 'indices': accessor(i.astype('<u4' if len(u) > 65535 else '<u2'), 5125 if len(u) > 65535 else 5123, 'SCALAR', 34963), 'material': material(name)})
        meshes.append({'name': p.name, 'primitives': prims}); t = Y @ (np.array(list(p.pivot)) + shift); nd = {'name': p.name, 'mesh': len(meshes) - 1, 'translation': t.tolist()}
        if any(p.rot): r = Y @ euler(p.rot).a[:3, :3] @ Y.T; w = math.sqrt(max(1 + np.trace(r), 1e-9)) / 2; nd['rotation'] = [(r[2, 1] - r[1, 2]) / (4 * w), (r[0, 2] - r[2, 0]) / (4 * w), (r[1, 0] - r[0, 1]) / (4 * w), w]
        nodes.append(nd)
    j = {'asset': {'version': '2.0', 'generator': 'Lexi-assets office kit'}, 'scene': 0, 'scenes': [{'name': id, 'nodes': list(range(len(nodes)))}], 'nodes': nodes, 'meshes': meshes, 'materials': mats, 'accessors': acc, 'bufferViews': views, 'images': images, 'textures': textures, 'samplers': [{'magFilter': 9729, 'minFilter': 9987, 'wrapS': 10497, 'wrapT': 10497}], 'buffers': [{'byteLength': len(blob_)}]}
    if ext: j['extensionsUsed'] = sorted(ext)
    js = json.dumps(j, separators=(',', ':')).encode(); js += b' ' * (-len(js) % 4); blob_.extend(b'\0' * (-len(blob_) % 4)); data = struct.pack('<4sII', b'glTF', 2, 28 + len(js) + len(blob_)) + struct.pack('<I4s', len(js), b'JSON') + js + struct.pack('<I4s', len(blob_), b'BIN\0') + bytes(blob_); (OUT / f'{id}.glb').write_bytes(data); d = hi - lo
    with open('/tmp/office.lock', 'w') as f:
        fcntl.flock(f, fcntl.LOCK_EX); idx = OUT / 'index.json'; D = json.loads(idx.read_text()) if idx.exists() else {}; size = [round(float(d[i]), 3) for i in (0, 2, 1)]
        D[id] = {'title': title, 'tags': sorted(tags), 'size_m': size, 'triangles': tris, 'bytes': len(data), 'sources': {}, 'own_textures': True}; idx.write_text(json.dumps(dict(sorted(D.items())), indent=1, ensure_ascii=False) + '\n')
    print(f'{id}: {tris} tris, {len(data) / 1e6:.2f} MB, {size} m')
