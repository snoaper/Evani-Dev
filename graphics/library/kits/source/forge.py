"""Small deterministic modelling kit behind the genre kits. Units are metres, Z is up, -Y is the front.

Parts are appended to the current model through a transform stack. write() exports a plain
glTF 2.0 GLB (Y up, front +Z) with PBR materials, metre-scale UVs, embedded detail maps and
ambient occlusion baked into COLOR_0. Needs numpy, scipy, Pillow, embreex, manifold3d,
mapbox_earcut and scikit-image; see requirements.txt.
"""
import contextlib
import copy
import functools
import json
import math
import struct
import zlib

import numpy as np

import detail

TAU = math.tau
ASSETS = []


def asset(theme, name, genres, words=''):
    """Register a builder. genres are ids from catalog/genres.json."""
    def wrap(fn):
        ASSETS.append(dict(theme=theme, name=name, genres=list(dict.fromkeys(genres.split())), words=words, build=fn,
                           batch=fn.__module__))
        return fn
    return wrap


# ---- materials -----------------------------------------------------------------------------
# kind: default colour, metallic, roughness, detail map, metres per tile, alpha, detail strength
KINDS = {
    'wood': ('#9a6b3f', 0, .72, 'wood', .8), 'bark': ('#6b5440', 0, .92, 'bark', .7),
    'steel': ('#b9bec4', 1, .32, 'brushed', .12), 'iron': ('#6a6c70', 1, .55, 'worn', .6),
    'gold': ('#e2ab3c', 1, .28, 'smudge', .5), 'brass': ('#c99a4a', 1, .36, 'worn', .6),
    'copper': ('#c1734a', 1, .38, 'worn', .6), 'bronze': ('#8f6a3c', 1, .45, 'worn', .6),
    'silver': ('#dcdfe3', 1, .22, 'smudge', .5), 'chrome': ('#e8eaec', 1, .1, 'smudge', .5),
    'rust': ('#8a4f30', .4, .85, 'worn', .5), 'metal': ('#888c92', 1, .42, 'worn', .6),
    'paint': ('#c03a2b', 0, .36, 'coat', .7), 'enamel': ('#c03a2b', .1, .42, 'coat', .8),
    'carpaint': ('#c03a2b', 0, .16, 'coat', .7), 'plastic': ('#3a3d42', 0, .5, 'grain', .25), 'rubber': ('#1c1c1e', 0, .85, 'rubber', .4),
    'stone': ('#8d8a83', 0, .88, 'stone', 1.2), 'marble': ('#e6e2da', 0, .25, 'marble', 1.5),
    'brick': ('#a3533b', 0, .9, 'brick', 1.0), 'concrete': ('#a5a39c', 0, .9, 'stone', 2.0),
    'plaster': ('#e4d9c3', 0, .92, 'plaster', 1.6), 'tile': ('#a5513a', 0, .7, 'shingle', 1.2),
    'cloth': ('#8c3b3b', 0, .93, 'cloth', .055), 'canvas': ('#b8a582', 0, .95, 'cloth', .09),
    'leather': ('#6b4226', 0, .62, 'leather', .11), 'fur': ('#8a6a48', 0, .95, 'fur', .35),
    'hair': ('#3a2618', 0, .5, 'brushed', .12), 'straw': ('#cfae62', 0, .95, 'fur', .5), 'rope': ('#a98d5d', 0, .95, 'cloth', .04),
    'skin': ('#d9a07a', 0, .55, 'pores', .05), 'scale': ('#4f7f4a', 0, .5, 'scales', .4),
    'ceramic': ('#e9e4da', 0, .18, 'glaze', .4), 'paper': ('#ece2c8', 0, .95, 'plaster', .5),
    'food': ('#d8a45a', 0, .6, 'plaster', .2), 'gloss': ('#c0392b', 0, .22, 'glaze', .5),
    'soil': ('#5b4230', 0, .97, 'stone', .8), 'sand': ('#d8bf8a', 0, .97, 'plaster', .8),
    'snow': ('#eef3f8', 0, .8, 'plaster', 1), 'bone': ('#ded3b8', 0, .65, 'plaster', .5),
    'leaf': ('#4f8a3a', 0, .7, None, 1), 'moss': ('#5f7f2f', 0, .97, 'moss', .26),
    # cards: one picture with a cut-out outline per face, laid out by emit(..., uv=)
    'spray': ('#4f8a3a', 0, .62, 'spray', 1), 'needles': ('#3a6a48', 0, .7, 'needles', 1), 'fire': ('#ffffff', 0, 1, 'fire', 1), 'wax': ('#ead9ae', 0, .45, None, 1),
    'feather': ('#ffffff', 0, .8, 'feather', 1), 'barred': ('#ffffff', 0, .8, 'barred', 1),
    'furs': ('#ffffff', 0, .9, 'furs', 1), 'strands': ('#ffffff', 0, .46, 'strands', 1),
    'knit': ('#b9b2a2', 0, .95, 'knit', .10), 'denim': ('#3d5676', 0, .93, 'twill', .07), 'velvet': ('#6a1f2c', 0, .88, 'nap', .16),
    'silk': ('#c9b48a', 0, .38, 'twill', .03),
    'carbon': ('#2b2d31', .3, .4, 'cloth', .05), 'gem': ('#c0243a', .1, .06, None, 1),
    'glass': ('#bcd6dc', 0, .05, None, 1), 'liquid': ('#3a7bd0', 0, .08, None, 1), 'jelly': ('#5fd04a', 0, .08, None, 1),
    'glow': ('#ffd27a', 0, .5, None, 1), 'screen': ('#3fc8ff', 0, .3, None, 1),
}
CARDS = 'spray', 'needles', 'fire', 'furs', 'strands', 'feather', 'barred'
# kinds whose edges rub through, with the bare colour and how readily
WEAR = {'enamel': ('#b4b8bc', .8), 'metal': ('#c9ccd0', .74), 'iron': ('#a9abaf', .72), 'rust': ('#a98a72', .7)}
ALIAS = {
    'oak': 'wood#9c6d3e', 'walnut': 'wood#5a3a25', 'pine': 'wood#c79a63', 'birch': 'wood#d9bd92',
    'ebony': 'wood#33251d', 'mahogany': 'wood#7a3b26', 'driftwood': 'wood#94877a',
    'black': 'plastic#1d1f22', 'white': 'paint#ece9e2', 'darksteel': 'steel#5d636b',
    'gunmetal': 'metal#43474d', 'blackiron': 'iron#3b3c40', 'slate': 'stone#5c6066',
    'sandstone': 'stone#c8a877', 'granite': 'stone#77787c', 'grass': 'leaf#5d9440',
    'tyre': 'rubber#1a1a1c', 'terracotta': 'plaster#b9643f',
}


def lin(hexa):
    c = np.array([int(hexa[i:i+2], 16)/255 for i in (1, 3, 5)])
    return np.where(c <= .04045, c/12.92, ((c+.055)/1.055)**2.4)


@functools.lru_cache(None)
def _material(spec):
    full = plain(spec)[0]
    full = ALIAS.get(full, full)
    body, _, boost = full.partition('*')
    kind, _, h = body.partition('#')
    base = KINDS[kind]
    c = lin('#'+h if h else base[0])
    out = {'name': spec, 'pbrMetallicRoughness': {'metallicFactor': base[1], 'roughnessFactor': base[2]}}
    if kind in CARDS:
        look = {'baseColorFactor': [round(float(x), 4) for x in np.minimum(c*1.25, 1)]+[1], 'metallicFactor': 0, 'roughnessFactor': base[2]}
        out.update(pbrMetallicRoughness=look, doubleSided=True, alphaMode='MASK', alphaCutoff=.42)
        if kind == 'fire':
            out.update(alphaMode='BLEND', emissiveFactor=[1, 1, 1])
            look['baseColorFactor'] = [.25, .25, .25, 1]
            del out['alphaCutoff']
        return out, kind
    if base[3]:
        c = np.minimum(c/detail.mean(base[3]), 1)
        out['pbrMetallicRoughness']['roughnessFactor'] = round(min(1, base[2]/detail.mean_rough(base[3])), 4)
    alpha = {'glass': .2, 'liquid': .9, 'jelly': .62}.get(kind, 1)
    out['pbrMetallicRoughness']['baseColorFactor'] = [round(float(x), 4) for x in c]+[alpha]
    if alpha < 1:
        out['alphaMode'] = 'BLEND'
    if kind in ('leaf', 'glass'):
        out['doubleSided'] = True
    if kind in ('glow', 'screen'):
        out['emissiveFactor'] = [round(float(x), 4) for x in np.minimum(c*float(boost or 1), 1)]
        out['pbrMetallicRoughness']['baseColorFactor'] = [round(float(x), 4) for x in c*.4]+[1]
    return out, base[3]


def material(spec):
    if spec.startswith('wear#'):
        c = lin(spec[4:])
        return {'name': spec, 'alphaMode': 'MASK', 'alphaCutoff': .5, 'pbrMetallicRoughness': {
            'baseColorFactor': [round(float(x), 4) for x in c]+[1], 'metallicFactor': 1, 'roughnessFactor': .38}}, 'chips'
    out, tex = _material(spec)
    return copy.deepcopy(out), tex


def plain(spec):
    """A spec without its optional ~scale, as in 'leather~.5#6b4226', which shrinks or grows the detail pattern."""
    a, _, b = spec.partition('~')
    i = next((i for i, c in enumerate(b) if c in '#*'), len(b))
    return a+b[i:], float(b[:i] or 1)


def tile_of(spec):
    if spec.startswith('wear#'):
        return .35
    spec, k = plain(spec)
    kind = KINDS[ALIAS.get(spec, spec).partition('*')[0].partition('#')[0]]
    if kind[3] in ('wood', 'bark', 'stone', 'plaster', 'marble', 'worn') and S.size:
        k *= min(1, max(.25, (S.size/.7)**.6))  # small things have finer grain
    return kind[4]*k


# ---- state ---------------------------------------------------------------------------------
class Part:
    __slots__ = 'V F mat node local grain soft tint uvo block edge uv nrm'.split()


BUDGET = 28000  # triangles a model may reach when faces are split for shading


class State:
    parts, stack, nodes, node, rng, count = [], [np.eye(4)], {}, None, None, 0
    size, lean = 0., 1.  # the model's extent once known, and how hard to save triangles
    budget = BUDGET  # a builder may set S.budget for itself; begin() resets it


S = State


def begin(name):
    S.parts, S.stack, S.nodes, S.node, S.count = [], [np.eye(4)], {}, None, 0
    S.budget = BUDGET
    S.rng = np.random.default_rng(zlib.crc32(name.encode()))


def shape(name, fn, limit=36000):
    """Build a model twice: once to learn its size, then with detail spent where it shows."""
    S.size, S.lean = 0., 1.
    begin(name)
    fn()
    size = float(np.ptp(np.vstack([p.V for p in S.parts]), axis=0).max())
    for S.lean in (1., 1.6, 2.6, 4.5, 8.):
        S.size = size
        begin(name)
        fn()
        if sum(len(p.F) for p in S.parts) <= limit:
            break


def seen(x):
    """How large x is on screen when the model fills it, 0..1, less when the model must save triangles."""
    return x*float(np.linalg.norm(S.stack[-1][:3, 0]))/S.size/S.lean if S.size else 0.


def rand(a=0., b=1.):
    return float(S.rng.uniform(a, b))


def pick(*xs):
    return xs[int(S.rng.integers(len(xs)))]


def rotm(r):
    x, y, z = (math.radians(a) for a in r)
    cx, sx, cy, sy, cz, sz = math.cos(x), math.sin(x), math.cos(y), math.sin(y), math.cos(z), math.sin(z)
    return (np.array([[cz, -sz, 0], [sz, cz, 0], [0, 0, 1]]) @ np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]])
            @ np.array([[1, 0, 0], [0, cx, -sx], [0, sx, cx]]))


def mat4(at=(0, 0, 0), rot=(0, 0, 0), scale=1):
    m = np.eye(4)
    m[:3, :3] = rotm(rot)*np.broadcast_to(scale, 3)
    m[:3, 3] = at
    return m


@contextlib.contextmanager
def at(x=0, y=0, z=0, rot=(0, 0, 0), s=1):
    S.stack.append(S.stack[-1] @ mat4((x, y, z), rot, s))
    try:
        yield
    finally:
        S.stack.pop()


@contextlib.contextmanager
def node(name, x=0, y=0, z=0, rot=(0, 0, 0)):
    """A separately movable part. Its origin is the pivot; it does not nest."""
    with at(x, y, z, rot):
        S.nodes[name] = S.stack[-1][:3, 3].copy()
        old, S.node = S.node, name
        try:
            yield
        finally:
            S.node = old


def ring(n, r=0., start=0., axis='z', arc=360.):
    """Yield i with the frame turned to each of n places around an axis, moved out by r along local X."""
    full = abs(arc) >= 360
    for i in range(n):
        a = start + arc*i/(n if full else max(1, n-1))
        rot = {'z': (0, 0, a), 'y': (0, a, 0), 'x': (a, 0, 0)}[axis]
        off = rotm(rot) @ np.array([0, r, 0] if axis == 'x' else [r, 0, 0])
        with at(*off, rot=rot):
            yield i


def sides(*signs):
    """Yield -1 and 1 for hand-placed mirrored pairs."""
    yield from (signs or (-1, 1))


def emit(V, F, m, at_=(0, 0, 0), rot=(0, 0, 0), grain=None, soft=50, tint=None, uv=None, nrm=None):
    V, F = np.asarray(V, float).reshape(-1, 3), np.asarray(F, int).reshape(-1, 3)
    M = S.stack[-1] @ mat4(at_, rot)
    p = Part()
    p.local, p.F = V, F
    p.V = V @ M[:3, :3].T + M[:3, 3]
    if np.linalg.det(M[:3, :3]) < 0:
        p.F = F[:, ::-1]
    p.mat, p.node, p.soft, p.tint = m, S.node, soft, tint
    p.grain = int(np.argmax(np.ptp(V, axis=0))) if grain is None else 'xyz'.index(grain)
    if tint is not None and '#' not in m:
        p.mat = m+'#ffffff'  # the vertex colours carry the whole colour
    S.count += 1
    p.uvo = np.array([S.count*.377 % 1, S.count*.619 % 1])
    p.block = False
    p.edge = None
    # optional hand-laid texture coordinates and normals, one per vertex
    p.uv = uv
    p.nrm = None if nrm is None else np.asarray(nrm, float) @ np.linalg.inv(M[:3, :3])
    S.parts.append(p)
    return p


# ---- 2D outlines -----------------------------------------------------------------------------
def spline(pts, n=6, closed=False):
    p = np.asarray(pts, float)
    if len(p) < 3 or n < 2:
        return p
    q = np.vstack([p[-1:], p, p[:2]]) if closed else np.vstack([2*p[:1]-p[1:2], p, 2*p[-1:]-p[-2:-1]])
    out = []
    t = np.linspace(0, 1, n, endpoint=False)[:, None]
    for i in range(len(p) if closed else len(p)-1):
        a, b, c, d = q[i:i+4]
        out.append(.5*(2*b+(c-a)*t+(2*a-5*b+4*c-d)*t*t+(3*b-a-3*c+d)*t**3))
    if not closed:
        out.append(p[-1:])
    return np.vstack(out)


def circ(r, n=24, x=0., y=0., ry=None, start=0.):
    a = math.radians(start)+np.arange(n)*TAU/n
    return np.c_[x+r*np.cos(a), y+(r if ry is None else ry)*np.sin(a)]


def arc(r, a, b, n=12, x=0., y=0.):
    t = np.radians(np.linspace(a, b, n))
    return np.c_[x+r*np.cos(t), y+r*np.sin(t)]


def rrect(w, h, r, n=4, x=0., y=0.):
    r = min(r, w/2-1e-4, h/2-1e-4)
    cs = [(w/2-r, h/2-r, 0), (r-w/2, h/2-r, 90), (r-w/2, r-h/2, 180), (w/2-r, r-h/2, 270)]
    return np.vstack([arc(r, a, a+90, n, x+cx, y+cy) for cx, cy, a in cs])


def star(n, r, r2, start=90.):
    a = np.radians(start)+np.arange(2*n)*math.pi/n
    k = np.where(np.arange(2*n) % 2 == 0, r, r2)
    return np.c_[k*np.cos(a), k*np.sin(a)]


def gear(n, r, depth, w=.5):
    out = []
    for i in range(n):
        for f, k in ((-.5*w-.1, r-depth), (-.5*w+.08, r), (.5*w-.08, r), (.5*w+.1, r-depth)):
            a = (i+f)*TAU/n
            out.append((k*math.cos(a), k*math.sin(a)))
    return np.array(out)


def mirror2(pts):
    """Close a right-hand half outline (listed bottom to top) by mirroring it across x = 0."""
    p = np.asarray(pts, float)
    left = p[::-1]*[-1, 1]
    return np.vstack([p, left[np.abs(left[:, 0]) > 1e-9]])


def area2(p):
    return .5*float(np.sum(p[:, 0]*np.roll(p[:, 1], -1)-np.roll(p[:, 0], -1)*p[:, 1]))


def inset(p, d):
    e = np.roll(p, -1, 0)-p
    n = np.c_[-e[:, 1], e[:, 0]]/np.maximum(np.linalg.norm(e, axis=1), 1e-12)[:, None]
    m = n+np.roll(n, 1, 0)
    return p + m*(d/np.maximum((m*m).sum(1)/2, .35))[:, None]


def fine(n, r=1.):
    """Side count for a round thing of radius r. Counts under 12 are left alone: they are often meant to be seen, as on a nut."""
    k = seen(r)
    return n if n < 12 or k < .012 else min(int(n*(2.2 if k > .12 else 1.7 if k > .04 else 1.3)/2)*2, 112)


def fillet(p, k):
    """Round the hard corners of an open (r, z) profile."""
    out = [p[0]]
    for a, b, c in zip(p, p[1:], p[2:]):
        u, v = a-b, c-b
        lu, lv = np.linalg.norm(u), np.linalg.norm(v)
        if min(lu, lv) < 1e-9 or (u @ v)/(lu*lv) < -.9 or b[0] < 1e-6:
            out.append(b)
            continue
        d = min(k, lu*.3, lv*.3)
        s, e = b+u/lu*d, b+v/lv*d
        out += [s, .25*s+.5*b+.25*e, e]
    return np.array(out+[p[-1]])


# ---- solids ------------------------------------------------------------------------------------
def box(sx, sy, sz, at_=(0, 0, 0), m='oak', rot=(0, 0, 0), b=None, taper=1, c=False, grain=None, tint=None):
    """Chamfered box. at_ is the middle of its base, or its centre with c=True."""
    b = min(.12*min(sx, sy, sz), .02) if b is None else min(b, .49*min(sx, sy, sz))
    tx, ty = (taper, taper) if np.isscalar(taper) else taper
    wear = spec_kind(m) in WEAR and min(sx, sy, sz) > 6*b and b > 0
    # knots run from the middle of one rounded edge, over the flat face, to the middle of the next
    k = seen(b)
    n = 0 if b < 1e-6 or (S.size and k < .0005) else 1 if k < .004 else 2
    wear = wear and k > .001
    b = b if n else 0.
    ang = [math.tan(math.radians(45*(1-i/n))) for i in range(n)] if n else []
    kn = [(-1, -x, 0) for x in ang]+[(-1, 0, 0)]+([(-1, 0, 1), (1, 0, 1)] if wear else [])+[(1, 0, 0)]+[(1, x, 0) for x in ang[::-1]]
    H = np.array([sx, sy, sz])/2
    V, F, E = [], [], []
    for a_ in range(3):
        u, v = (a_+1) % 3, (a_+2) % 3
        for s_ in (-1, 1):
            o0 = len(V)
            for su, tu, iu in kn:
                for sv, tv, iv in kn:
                    d = np.zeros(3)
                    d[a_], d[u], d[v] = s_, tu, tv
                    d /= np.linalg.norm(d)
                    q = np.zeros(3)
                    q[a_], q[u], q[v] = s_*(H[a_]-b), su*(H[u]-b*(1+1.6*iu)), sv*(H[v]-b*(1+1.6*iv))
                    V.append(q+d*b)
                    E.append(0. if (iu and not tv) or (iv and not tu) else 1. if tu or tv else .8)
            w = len(kn)
            for i in range(w-1):
                for j in range(w-1):
                    p0 = o0+i*w+j
                    q = [p0, p0+w, p0+w+1, p0+1]
                    q = q if s_ > 0 else q[::-1]
                    F += [(q[0], q[1], q[2]), (q[0], q[2], q[3])]
    V = np.array(V)
    k = V[:, 2:]/sz+.5
    V[:, :2] *= 1+(np.array([[tx, ty]])-1)*k
    if not c:
        V[:, 2] += sz/2
    p = emit(V, F, m, at_, rot, grain, tint=tint)
    p.block = b < .1*min(sx, sy, sz)+1e-9 or b <= .02
    if wear:
        p.edge = np.array(E)
    return p


def spec_kind(m):
    m = plain(m)[0]
    return ALIAS.get(m, m).partition('*')[0].partition('#')[0]


AXIS = {'z': (0, 0, 0), 'x': (0, 90, 0), 'y': (-90, 0, 0)}


def lathe(profile, at_=(0, 0, 0), m='steel', seg=24, rot=(0, 0, 0), sm=0, axis='z', soft=50, tint=None,
          flute=None, grain=None):
    """Turn an (r, z) profile listed from the base up its outer side. sm subdivides it as a spline."""
    p = spline(profile, sm) if sm else np.asarray(profile, float)
    p[:, 0] = np.maximum(p[:, 0], 0)
    keep = np.r_[True, np.abs(np.diff(p, axis=0)).sum(1) > 1e-7]
    p = p[keep]
    if not sm and 2 < len(p) < 15 and seg >= 12:
        p = fillet(p, .03*max(np.ptp(p[:, 0]), np.ptp(p[:, 1])*.5)) if seen(np.max(p[:, 0])) > .008 else p
    seg = max(fine(seg, np.max(p[:, 0])), 6*flute[0] if flute else 0)
    V, rows = [], []
    a = np.arange(seg)*TAU/seg
    for r, z in p:
        if r < 1e-6:
            rows.append([len(V)]*seg)
            V.append((0, 0, z))
        else:
            k = r*(1+flute[1]*np.cos(a*flute[0])) if flute else np.full(seg, r)
            rows.append(list(range(len(V), len(V)+seg)))
            V.extend(np.c_[k*np.cos(a), k*np.sin(a), np.full(seg, z)])
    F = []
    for lo, hi in zip(rows, rows[1:]):
        for i in range(seg):
            j = (i+1) % seg
            if lo[i] != lo[j]:
                F.append((lo[i], lo[j], hi[j]))
            if hi[i] != hi[j]:
                F.append((lo[i], hi[j], hi[i]))
    V = np.array(V, float) @ rotm(AXIS[axis]).T
    return emit(V, F, m, at_, rot, grain, soft, tint)


def cyl(r, h, at_=(0, 0, 0), m='steel', r2=None, seg=20, b=None, rot=(0, 0, 0), axis='z', c=False, tint=None):
    """Chamfered cylinder or cone from its base centre; along x or y it is centred, as with c=True."""
    r2 = r if r2 is None else r2
    b = min(.1*min(max(r, r2), h), .015) if b is None else b
    z0 = -h/2 if c or axis != 'z' else 0
    pr = [(0, z0), (max(r-b, 0), z0), (r, z0+min(b, h/3)), (r2, z0+h-min(b, h/3)), (max(r2-b, 0), z0+h), (0, z0+h)]
    return lathe(pr, at_, m, seg, rot, axis=axis, tint=tint)


def pipe(r, r_in, h, at_=(0, 0, 0), m='steel', seg=24, rot=(0, 0, 0), axis='z', b=None):
    b = min(.2*(r-r_in), .01) if b is None else b
    z = 0 if axis == 'z' else -h/2
    pr = [(r_in, z+h-b), (r_in, z+b), (r_in+b, z), (r-b, z), (r, z+b), (r, z+h-b), (r-b, z+h), (r_in+b, z+h), (r_in, z+h-b)]
    return lathe(pr, at_, m, seg, rot, axis=axis)


def cup(r, h, t, at_=(0, 0, 0), m='ceramic', r2=None, seg=24, rot=(0, 0, 0)):
    """Open vessel with a floor."""
    r2 = r if r2 is None else r2
    return lathe([(0, 0), (r*.96, 0), (r, h*.03), (r2, h-t/2), (r2-t/2, h), (r2-t, h-t/2), (r-t, t), (0, t)], at_, m, seg, rot)


def torus(R, r, at_=(0, 0, 0), m='steel', rot=(0, 0, 0), seg=28, seg2=10, axis='z', arc_=360):
    if arc_ < 360:
        q = arc(R, 0, arc_, max(4, int(seg*arc_/360)))
        return tube(np.c_[q, np.zeros(len(q))] @ rotm(AXIS[axis]).T, r, m, seg2, 0, at_=at_, rot=rot)
    seg2 = max(seg2, 8) if seg2 < 12 and seen(r) > .003 else fine(seg2, r)
    a = np.linspace(0, TAU, seg2+1)-math.pi/2
    p = np.c_[R+r*np.cos(a), r*np.sin(a)]
    p[-1] = p[0]
    return lathe(p, at_, m, seg, rot, axis=axis, soft=80)


def ball(r, at_=(0, 0, 0), m='steel', s=(1, 1, 1), rot=(0, 0, 0), seg=20, rows=12, lo=-90, hi=90, tint=None):
    """Sphere or ellipsoid by centre. lo and hi cut it to a dome or band, in degrees of latitude."""
    big = r*max(s)
    rows = fine(rows, big)
    seg = 12 if seg == 8 and seen(big) > .01 else seg
    t = np.radians(np.linspace(lo, hi, max(3, int(rows*(hi-lo)/180)+1)))
    p = [(r*math.cos(x), r*math.sin(x)) for x in t]
    if lo > -89:
        p = [(0, p[0][1])]+p
    if hi < 89:
        p = p+[(0, p[-1][1])]
    with at(*at_, rot=rot, s=s):
        return lathe(p, m=m, seg=seg, soft=60, tint=tint)


def tube(pts, r, m='steel', seg=8, sm=5, closed=False, at_=(0, 0, 0), rot=(0, 0, 0), flat=1., soft=60, tint=None):
    """Sweep a round section along points. r is a number or a list spread along the path."""
    big = seen(np.max(r))
    P = spline(pts, sm+2 if sm > 2 and big > .008 else sm, closed) if sm else np.asarray(pts, float)
    seg = {7: 10, 8: 12, 9: 14, 10: 16}.get(seg, fine(seg, np.max(r))) if big > .008 else seg
    n = len(P)
    R = np.interp(np.linspace(0, 1, n), np.linspace(0, 1, np.size(r)), np.atleast_1d(r))
    T = (np.roll(P, -1, 0)-np.roll(P, 1, 0)) if closed else np.gradient(P, axis=0)
    T /= np.maximum(np.linalg.norm(T, axis=1), 1e-9)[:, None]
    u = np.cross(T[0], (0, 0, 1) if abs(T[0][2]) < .9 else (0, 1, 0))
    u /= np.linalg.norm(u)
    U = []
    for t in T:
        u = u-t*(u @ t)
        u /= np.linalg.norm(u)
        U.append(u)
    U = np.array(U)
    if closed:
        end = U[-1]-T[0]*(U[-1] @ T[0])
        tw = math.atan2(np.cross(end, U[0]) @ T[0], end @ U[0])
        k = np.arange(n)/n*tw
        U = U*np.cos(k)[:, None]+np.cross(T, U)*np.sin(k)[:, None]
    W = np.cross(T, U)
    a = np.arange(seg)*TAU/seg
    V = (P[:, None]+R[:, None, None]*(np.cos(a)[None, :, None]*U[:, None]+flat*np.sin(a)[None, :, None]*W[:, None])).reshape(-1, 3)
    F = []
    for i in range(n if closed else n-1):
        for j in range(seg):
            A, B = i*seg+j, i*seg+(j+1) % seg
            C, D = ((i+1) % n)*seg+(j+1) % seg, ((i+1) % n)*seg+j
            F += [(A, B, C), (A, C, D)]
    if not closed:
        V = np.vstack([V, P[0], P[-1]])
        for j in range(seg):
            F += [(n*seg, (j+1) % seg, j), (n*seg+1, (n-1)*seg+j, (n-1)*seg+(j+1) % seg)]
    return emit(V, F, m, at_, rot, soft=soft, tint=tint)


def rod(a, b, r, m='steel', r2=None, seg=10):
    """Straight chamfer-free bar between two points."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    return tube([a, b], [r, r if r2 is None else r2], m, seg, 0)


def beam(a, b, w, t, m='oak', up=(0, 0, 1)):
    """Rectangular bar between two points: w across, t along the up direction."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = np.linalg.norm(b-a)
    x = (b-a)/L
    up = np.asarray(up, float) if abs(x @ np.asarray(up, float)) < .98 else np.array([0, 1., 0])
    y = np.cross(up, x)
    y /= np.linalg.norm(y)
    M = np.eye(4)
    M[:3, :3] = np.c_[x, y, np.cross(x, y)]
    M[:3, 3] = (a+b)/2
    S.stack.append(S.stack[-1] @ M)
    try:
        return box(L, w, t, m=m, c=True)
    finally:
        S.stack.pop()


PLANE = {'xy': np.eye(3), 'xz': np.array([[1, 0, 0], [0, 0, -1], [0, 1, 0.]]), 'yz': np.array([[0, 0, 1], [1, 0, 0], [0, 1, 0.]])}


def extr(poly, d, at_=(0, 0, 0), m='oak', plane='xz', b=None, rot=(0, 0, 0), holes=(), grain=None, tint=None, soft=50):
    """Extrude an outline. xy sits on its base; xz and yz stand up, centred on the thickness."""
    import mapbox_earcut as earcut
    loops = []
    for i, p in enumerate([poly, *holes]):
        p = np.asarray(p, float)
        p = p[np.linalg.norm(p-np.roll(p, 1, 0), axis=1) > 1e-6]
        loops.append(p if (area2(p) > 0) == (i == 0) else p[::-1])
    b = min(.12*d, .01) if b is None else min(b, .49*d)
    z0 = 0 if plane == 'xy' else -d/2
    V, F, n = [], [], sum(map(len, loops))
    q = b*.293
    arcs = b > 1e-6 and (not S.size or seen(b) > .0012)
    levels = [(b, 0), (q, q), (0, b), (0, d-b), (q, d-q), (b, d)] if arcs else [(b, 0), (0, b), (0, d-b), (b, d)] if b > 1e-6 else [(0, 0), (0, d)]
    for off, z in levels:
        V.append(np.vstack([np.c_[inset(p, off) if off else p, np.full(len(p), z0+z)] for p in loops]))
    s = 0
    for p in loops:
        k = len(p)
        for lv in range(len(levels)-1):
            for i in range(k):
                j = (i+1) % k
                A, B, C, D = lv*n+s+i, lv*n+s+j, (lv+1)*n+s+j, (lv+1)*n+s+i
                F += [(A, B, C), (A, C, D)]
        s += k
    cap = V[0][:, :2]
    tri = np.asarray(earcut.triangulate_float64(cap, np.cumsum([len(p) for p in loops]).astype(np.uint32)), int).reshape(-1, 3)
    e, f = cap[tri[:, 1]]-cap[tri[:, 0]], cap[tri[:, 2]]-cap[tri[:, 0]]
    neg = e[:, 0]*f[:, 1]-e[:, 1]*f[:, 0] < 0
    tri[neg] = tri[neg][:, ::-1]
    F = np.vstack([F, tri[:, ::-1], tri+(len(levels)-1)*n])
    p = emit(np.vstack(V) @ PLANE[plane].T, F, m, at_, rot, grain, soft, tint)
    if arcs and spec_kind(m) in WEAR:
        p.edge = np.repeat([.8, 1, .8, .8, 1, .8], n)
    return p


def loft(rings, m='paint', at_=(0, 0, 0), rot=(0, 0, 0), caps=True, soft=50, closed=True, tint=None, sm=0, grain=None):
    """Skin equal-length 3D sections, listed counter-clockwise when seen looking back along the path."""
    R = np.asarray(rings, float)
    if sm:
        R = spline(R.reshape(len(R), -1), sm).reshape(-1, R.shape[1], 3)
    n, k = R.shape[:2]
    F = []
    for i in range(n-1):
        for j in range(k if closed else k-1):
            A, B, C, D = i*k+j, i*k+(j+1) % k, (i+1)*k+(j+1) % k, (i+1)*k+j
            F += [(A, B, C), (A, C, D)]
    V = R.reshape(-1, 3)
    if caps and closed:
        V = np.vstack([V, R[0].mean(0), R[-1].mean(0)])
        for j in range(k):
            F += [(n*k, (j+1) % k, j), (n*k+1, (n-1)*k+j, (n-1)*k+(j+1) % k)]
    F = np.array(F)
    if caps and closed:
        a, b, c = V[F].transpose(1, 0, 2)
        if np.einsum('ij,ij->i', a, np.cross(b, c)).sum() < 0:
            F = F[:, ::-1]
    return emit(V, F, m, at_, rot, soft=soft, tint=tint, grain=grain)


def sheet(fn, nu, nv, m='cloth', t=.01, at_=(0, 0, 0), rot=(0, 0, 0), soft=60, tint=None):
    """Thickened surface fn(u, v) -> xyz for u, v in 0..1. t=0 keeps one double-faced layer."""
    g = np.array([[fn(u, v) for u in np.linspace(0, 1, nu+1)] for v in np.linspace(0, 1, nv+1)], float)
    dv, du = np.gradient(g, axis=(0, 1))
    n = np.cross(du, dv)
    n /= np.maximum(np.linalg.norm(n, axis=2), 1e-9)[..., None]
    w = nu+1
    q = [(j*w+i, j*w+i+1, (j+1)*w+i+1, (j+1)*w+i) for j in range(nv) for i in range(nu)]
    top = np.array([f for a, b, c, d in q for f in ((a, b, c), (a, c, d))])
    V = (g+n*t/2).reshape(-1, 3)
    if not t:
        return emit(V, top, m, at_, rot, soft=soft, tint=tint)
    N = len(V)
    edge = [(i, i+1) for i in range(nu)]+[(j*w+nu, (j+1)*w+nu) for j in range(nv)] + \
        [(nv*w+i+1, nv*w+i) for i in range(nu)]+[((j+1)*w, j*w) for j in range(nv)]
    rim = [f for a, b in edge for f in ((b, a, a+N), (b, a+N, b+N))]
    return emit(np.vstack([V, (g-n*t/2).reshape(-1, 3)]), np.vstack([top, top[:, ::-1]+N, rim]), m, at_, rot, soft=soft, tint=tint)


_ICO = {}


def ico(sub):
    if sub not in _ICO:
        p = (1+5**.5)/2
        V = [(-1, p, 0), (1, p, 0), (-1, -p, 0), (1, -p, 0), (0, -1, p), (0, 1, p), (0, -1, -p), (0, 1, -p),
             (p, 0, -1), (p, 0, 1), (-p, 0, -1), (-p, 0, 1)]
        F = [(0, 11, 5), (0, 5, 1), (0, 1, 7), (0, 7, 10), (0, 10, 11), (1, 5, 9), (5, 11, 4), (11, 10, 2), (10, 7, 6),
             (7, 1, 8), (3, 9, 4), (3, 4, 2), (3, 2, 6), (3, 6, 8), (3, 8, 9), (4, 9, 5), (2, 4, 11), (6, 2, 10), (8, 6, 7), (9, 8, 1)]
        V = [np.array(v)/np.linalg.norm(v) for v in V]
        for _ in range(sub):
            seen, G = {}, []

            def mid(a, b):
                k = (min(a, b), max(a, b))
                if k not in seen:
                    v = V[a]+V[b]
                    seen[k] = len(V)
                    V.append(v/np.linalg.norm(v))
                return seen[k]
            for a, b, c in F:
                x, y, z = mid(a, b), mid(b, c), mid(c, a)
                G += [(a, x, z), (b, y, x), (c, z, y), (x, y, z)]
            F = G
        _ICO[sub] = np.array(V), np.array(F)
    return _ICO[sub]


def waves(P, freq, seed, n=5):
    """Cheap smooth 3D noise in about -1..1."""
    g = np.random.default_rng(seed)
    out = np.zeros(len(P))
    for i in range(n):
        d = g.normal(size=(3, 3))
        out += np.prod(np.sin(P @ d.T*freq*(1+.35*i)+g.uniform(0, TAU, 3)), axis=1)/(1+.35*i)
    return out


def blob(r, at_=(0, 0, 0), m='stone', s=(1, 1, 1), rot=(0, 0, 0), n=.12, freq=2., sub=3, seed=None, soft=60, tint=None):
    """Lumpy ball by centre."""
    V, F = ico(sub)
    V = V*(1+n*waves(V, freq, S.count+7 if seed is None else seed))[:, None]*r*np.asarray(s, float)
    return emit(V, F, m, at_, rot, soft=soft, tint=tint)


def rock(sx, sy, sz, at_=(0, 0, 0), m='stone', rot=(0, 0, 0), seed=None, cuts=14, sub=3, soft=28, tint=None):
    """Chiselled boulder resting on its base; the size is the full extent."""
    V, F = ico(sub)
    g = np.random.default_rng(S.count*31+5 if seed is None else seed)
    V = V.copy()
    for d in g.normal(size=(cuts, 3)):
        d /= np.linalg.norm(d)
        k = V @ d-g.uniform(.55, .85)
        V -= np.where(k > 0, k, 0)[:, None]*d
    V *= (1+.03*waves(V, 5, int(g.integers(1e6))))[:, None]
    V = (V-(V.max(0)+V.min(0))/2)/np.ptp(V, axis=0)*[sx, sy, sz*1.12]
    V[:, 2] = np.maximum(V[:, 2]+sz*.44, 0)
    return emit(V, F, m, at_, rot, soft=soft, tint=tint)


def hull(pts, m='gem', at_=(0, 0, 0), rot=(0, 0, 0), soft=5, tint=None):
    from scipy.spatial import ConvexHull
    P = np.asarray(pts, float)
    h = ConvexHull(P)
    F = h.simplices.copy()
    a, b, c = P[F].transpose(1, 0, 2)
    flip = np.einsum('ij,ij->i', np.cross(b-a, c-a), h.equations[:, :3]) < 0
    F[flip] = F[flip][:, ::-1]
    use = np.unique(F)
    back = np.zeros(len(P), int)
    back[use] = np.arange(len(use))
    return emit(P[use], back[F], m, at_, rot, soft=soft, tint=tint)


def crystal(r, h, at_=(0, 0, 0), m='gem', rot=(0, 0, 0), n=6, tip=.3, base=.8):
    a = circ(1, n, start=rand(0, 60))
    P = np.vstack([np.c_[a*r*base, np.zeros(n)], np.c_[a*r, np.full(n, h*(1-tip))], [[r*.12, r*.08, h]]])
    return hull(P, m, at_, rot)


def leaf(L, w, at_=(0, 0, 0), m='leaf', rot=(0, 0, 0), droop=.3, fold=.25, n=4, shape=.45, t=0, tint=None):
    """One curved leaf growing along +X from its stem. shape sets where it is widest."""
    def f(u, v):
        k = (u/shape if u < shape else (1-u)/(1-shape))
        half = w/2*math.sin(min(k, 1)*math.pi/2)**.8+1e-4
        y = (v*2-1)*half
        return L*u*(1-.15*droop*u), y, abs(y)*fold-droop*L*u*u
    return sheet(f, n, 2, m, t, at_, rot, tint=tint)


SKIN = 1.45


def sdf(prims, k=.1, res=34, m='skin', at_=(0, 0, 0), rot=(0, 0, 0), cuts=()):
    """Blend rounded primitives into one skin.

    Each is (a, b, ra, rb[, '#hex']), a round cone between points, or (centre, None, (x, y, z)[, 0, '#hex']),
    an ellipsoid. k is the blend width; res the cells along the longest side; cuts are subtracted.
    """
    from skimage.measure import marching_cubes
    res = int(res*SKIN/min(S.lean, 2)**.5)

    def dist(P, q):
        a = np.asarray(q[0], float)
        if q[1] is None:
            s = np.asarray(q[2], float)
            e = np.linalg.norm((P-a)/s, axis=-1)
            g = np.linalg.norm((P-a)/(s*s), axis=-1)
            return e*(e-1)/np.maximum(g, 1e-6)
        d = np.asarray(q[1], float)-a
        t = np.clip(((P-a) @ d)/max(d @ d, 1e-12), 0, 1)
        return np.linalg.norm(P-a-t[..., None]*d, axis=-1)-(q[2]+(q[3]-q[2])*t)

    def field(P):
        ds = np.stack([dist(P, q) for q in prims])
        lo = ds.min(0)
        f = lo-k*np.log(np.exp(-np.minimum((ds-lo)/k, 60)).sum(0))
        for q in cuts:
            f = np.maximum(f, -dist(P, q))
        return f, ds
    pts = []
    for q in prims:
        r = np.asarray(q[2], float)*np.ones(3) if q[1] is None else np.full(3, max(q[2], q[3]))
        for c in (q[0], q[0] if q[1] is None else q[1]):
            pts += [np.asarray(c)-r, np.asarray(c)+r]
    lo, hi = np.min(pts, 0)-k*2, np.max(pts, 0)+k*2
    h = float(np.max(hi-lo))/res
    dims = np.ceil((hi-lo)/h).astype(int)+1
    G = np.stack(np.meshgrid(*[lo[i]+np.arange(dims[i])*h for i in range(3)], indexing='ij'), -1)
    f, _ = field(G)
    V, F, _, _ = marching_cubes(np.pad(f, 1, constant_values=h), 0, spacing=(h, h, h))
    V = V-h+lo
    # weld the sliver triangles that marching cubes leaves
    q = np.round(V/(h*.34)).astype(int)
    _, first, inv = np.unique(q, axis=0, return_index=True, return_inverse=True)
    inv = inv.reshape(-1)
    cnt = np.bincount(inv)
    V = np.stack([np.bincount(inv, V[:, i])/cnt for i in range(3)], 1)
    F = inv[F]
    F = F[(F[:, 0] != F[:, 1]) & (F[:, 1] != F[:, 2]) & (F[:, 0] != F[:, 2])]
    a, b, c = V[F].transpose(1, 0, 2)
    if np.einsum('ij,ij->i', a, np.cross(b, c)).sum() < 0:
        F = F[:, ::-1]
    _, ds = field(V)
    cols = [q[-1] if isinstance(q[-1], str) else None for q in prims]
    tint = None
    if any(cols):
        C = np.array([lin(c) if c else (1, 1, 1) for c in cols])
        w = np.exp(-np.minimum((ds-ds.min(0))/(k*.6), 60))
        tint = (w.T @ C)/w.sum(0)[:, None]
    emit(V, F, m, at_, rot, soft=80, tint=tint)
    return V


def front(V, x, z):
    """How far forward (y) a skin from sdf() reaches at x, z: where to seat an eye or a nose."""
    d = np.hypot(V[:, 0]-x, V[:, 2]-z)
    near = V[d < np.sort(d)[min(len(d)-1, 7)]*1.5]
    return float(near[near[:, 1] < near[:, 1].min()+np.ptp(V[:, 1])*.06, 1].mean())


def flank(V, y, z):
    """How far out (x) a skin from sdf() reaches at y, z: where to seat the eye of an animal seen from the side."""
    d = np.hypot(V[:, 1]-y, V[:, 2]-z)
    near = V[(d < np.sort(d)[min(len(d)-1, 11)]*1.5) & (V[:, 0] > 0), 0]
    return float(np.sort(near)[-4:].mean())


def grab(fn):
    """Run fn and take the parts it made off the model."""
    n = len(S.parts)
    fn()
    out, S.parts[n:] = S.parts[n:], []
    return out


def carve(body, *tools, m=None):
    """Subtract closed solids from closed solids. body and tools are functions that build parts."""
    import manifold3d as mf

    def solid(ps):
        out = mf.Manifold()
        for p in ps:
            q = np.round(p.V, 6)
            V, inv = np.unique(q, axis=0, return_inverse=True)
            F = inv.reshape(-1)[p.F]
            F = F[(F[:, 0] != F[:, 1]) & (F[:, 1] != F[:, 2]) & (F[:, 0] != F[:, 2])]
            s = mf.Manifold(mf.Mesh64(V, F.astype(np.uint64)))
            if s.status() != mf.Error.NoError:
                raise ValueError(f'open solid in carve: {s.status()}')
            out += s
        return out
    A = grab(body)
    r = solid(A)
    for t in tools:
        r -= solid(grab(t))
    g = r.to_mesh64()
    V, F = np.asarray(g.vert_properties)[:, :3], np.asarray(g.tri_verts).astype(int)
    if not len(F):
        raise ValueError('carve left nothing')
    S.stack.append(np.eye(4))
    try:
        return emit(V, F, m or A[0].mat, soft=40, grain='xyz'[A[0].grain])
    finally:
        S.stack.pop()


# ---- finishing -----------------------------------------------------------------------------------
def corner_normals(V, F, soft):
    from scipy.sparse import csr_matrix
    _, vid = np.unique(np.round(V, 5), axis=0, return_inverse=True)
    vid = vid.reshape(-1)[F].reshape(-1)
    a, b, c = V[F].transpose(1, 0, 2)
    fa = np.cross(b-a, c-a)
    ln = np.maximum(np.linalg.norm(fa, axis=1), 1e-15)
    unit = np.repeat(fa/ln[:, None], 3, 0)
    n = len(vid)
    A = csr_matrix((np.ones(n), (np.arange(n), vid)), shape=(n, vid.max()+1))
    P = (A @ A.T).tocoo()
    ok = np.einsum('ij,ij->i', unit[P.row], unit[P.col]) >= math.cos(math.radians(soft))
    i, j = P.row[ok], P.col[ok]
    w = np.repeat(fa, 3, 0)
    N = np.stack([np.bincount(i, w[j, k], n) for k in range(3)], 1)
    L = np.linalg.norm(N, axis=1)
    return np.where(L[:, None] > 1e-14, N/np.maximum(L, 1e-15)[:, None], unit)


def refine(p, lim, cap=6000):
    """Split long edges in place, so shading baked per vertex has somewhere to live."""
    loc = p.local if len(p.local) == len(p.V) else p.V
    if p.uv is not None:
        return
    n = len(p.V)
    tint = p.tint if isinstance(p.tint, np.ndarray) else np.zeros((n, 3))
    edge = np.zeros(n) if p.edge is None else p.edge
    A = np.c_[p.V, loc, tint, edge]
    F = p.F
    for _ in range(7):
        # weld by place so that both sides of a seam split alike
        E = np.sort(np.stack([F, np.roll(F, -1, 1)], -1).reshape(-1, 2), 1)
        E, inv = np.unique(E, axis=0, return_inverse=True)
        L = np.linalg.norm(A[E[:, 0], :3]-A[E[:, 1], :3], axis=1)
        cut = L > lim
        if not cut.any() or len(F) > cap:
            break
        new = np.full(len(E), -1)
        new[cut] = len(A)+np.arange(cut.sum())
        A = np.vstack([A, (A[E[cut, 0]]+A[E[cut, 1]])/2])
        M = new[inv.reshape(-1)].reshape(-1, 3)
        k = (M >= 0).sum(1)
        out = [F[k == 0]]
        f, m = F[k == 3], M[k == 3]
        out += [np.c_[f[:, 0], m[:, 0], m[:, 2]], np.c_[f[:, 1], m[:, 1], m[:, 0]], np.c_[f[:, 2], m[:, 2], m[:, 1]], m]
        for want in (1, 2):
            f, m = F[k == want], M[k == want]
            if not len(f):
                continue
            r = np.argmax(m >= 0, 1) if want == 1 else (np.argmax(m < 0, 1)+1) % 3
            i = np.arange(len(f))
            f = np.stack([f[i, (r+j) % 3] for j in range(3)], 1)
            m = np.stack([m[i, (r+j) % 3] for j in range(3)], 1)
            if want == 1:
                out += [np.c_[f[:, 0], m[:, 0], f[:, 2]], np.c_[m[:, 0], f[:, 1], f[:, 2]]]
            else:
                out += [np.c_[m[:, 0], f[:, 1], m[:, 1]], np.c_[f[:, 0], m[:, 0], m[:, 1]], np.c_[f[:, 0], m[:, 1], f[:, 2]]]
        F = np.vstack(out)
    p.V, p.local, p.F = A[:, :3], A[:, 3:6], F
    if isinstance(p.tint, np.ndarray):
        p.tint = A[:, 6:9]
    if p.edge is not None:
        p.edge = A[:, 9]


def rubbed(p, size):
    """A thin skin over the edges of p that shows bare metal through chips."""
    bare, much = WEAR[spec_kind(p.mat)]
    e = p.edge[p.F]
    F = p.F[(e.max(1) > .05) & ~(np.abs(e-.8) < .011).all(1)]
    N = np.zeros_like(p.V)
    _, vid = np.unique(np.round(p.V, 6), axis=0, return_inverse=True)
    a, b, c = p.V[p.F].transpose(1, 0, 2)
    fn = np.cross(b-a, c-a)
    sm = np.zeros((vid.max()+1, 3))
    for k in range(3):
        np.add.at(sm, vid.reshape(-1)[p.F[:, k]], fn)
    N = sm[vid.reshape(-1)]
    N /= np.maximum(np.linalg.norm(N, axis=1), 1e-15)[:, None]
    q = copy.copy(p)
    q.V, q.F, q.mat, q.edge, q.tint = p.V+N*size*2.5e-4, F, 'wear'+bare, p.edge*much, None
    return q


def corners(p):
    """Per-corner position, normal, uv and colour of one part."""
    a, b, c = p.V[p.F].transpose(1, 0, 2)
    area = np.linalg.norm(np.cross(b-a, c-a), axis=1)
    F = p.F[area > 1e-10]
    pos = p.V[F].reshape(-1, 3)
    al = np.ones(len(pos)) if p.edge is None or not p.mat.startswith('wear#') else p.edge[F].reshape(-1)
    nor = corner_normals(p.V, F, p.soft)
    if p.nrm is not None:
        nor = p.nrm[F].reshape(-1, 3)
        nor = nor/np.maximum(np.linalg.norm(nor, axis=1), 1e-12)[:, None]
    L = p.local if len(p.local) == len(p.V) else p.V
    q = L[F]
    fn = np.cross(q[:, 1]-q[:, 0], q[:, 2]-q[:, 0])
    ax = np.repeat(np.argmax(np.abs(fn), axis=1)[:, None], 3, 1)
    if p.block:
        # chamfers borrow the mapping of the face beside them, which keeps their corners shared
        ax = np.argmax(np.abs(corner_normals(L, F, p.soft)), axis=1).reshape(-1, 3)
    uv = np.zeros((len(F), 3, 2))
    for k in range(3 if material(p.mat)[1] else 0):
        g = p.grain if p.grain != k else (k+1) % 3
        o = 3-k-g
        sel = ax == k
        if material(p.mat)[1] in ('brick', 'shingle', 'scales'):
            # courses stay level: u runs sideways and v runs down
            uv[sel] = q[sel][:, [1 if k == 0 else 0, 1 if k == 2 else 2]]*[1, -1]
        else:
            uv[sel] = q[sel][:, [g, o]]
    # keep texture density in metres when the part or its frame is scaled
    ext = np.ptp(p.V, axis=0).max()/max(np.ptp(L, axis=0).max(), 1e-9)
    uv = uv.reshape(-1, 2)*min(max(ext, .01), 100)/tile_of(p.mat)+p.uvo
    if not material(p.mat)[1]:
        uv[:] = 0
    if p.uv is not None:
        uv = p.uv[F].reshape(-1, 2)
    if p.tint is None:
        col = np.ones((len(pos), 3))
    elif isinstance(p.tint, np.ndarray):
        col = p.tint[F].reshape(-1, 3)
    else:
        lo, hi = lin(p.tint[0]), lin(p.tint[1])
        z = q.reshape(-1, 3)[:, 0 if len(p.tint) > 2 else 2]
        t = ((z-z.min())/max(np.ptp(z), 1e-9))[:, None]
        col = lo+(hi-lo)*t
    return pos, nor, uv, np.c_[col, al]


def finish():
    """Merge parts into {node: {material: arrays}} with occlusion, resting on z = 0."""
    if not S.parts:
        raise ValueError('empty model')
    ext = np.vstack([p.V for p in S.parts])
    size = float(np.ptp(ext, axis=0).max())
    # give big faces enough points for shading, as finely as the triangle budget allows
    kept = [(p.V, p.local, p.F, p.tint, p.edge) for p in S.parts]
    base = sum(len(p.F) for p in S.parts)
    most = max(base*1.12, min(base*2.5, 9000), min(base*1.4, S.budget))
    for lim in (14, 10, 7, 4, 2):
        for p, k in zip(S.parts, kept):
            p.V, p.local, p.F, p.tint, p.edge = k
            refine(p, size/lim)
        if sum(len(p.F)*(1.3 if p.edge is not None else 1) for p in S.parts) < most:
            break
    S.parts += [rubbed(p, size) for p in S.parts if p.edge is not None]
    data = [(p, *corners(p)) for p in S.parts]
    lift = min(float(d[1][:, 2].min()) for d in data)
    groups = {}
    for p, pos, nor, uv, col in data:
        pos = pos-[0, 0, lift]
        groups.setdefault(p.node, {}).setdefault(p.mat, []).append((pos, nor, uv, col, len(groups)))
    solid = [x[0] for g in groups.values() for m, xs in g.items() for x in xs if 'alphaMode' not in material(m)[0]]
    high = max(float(d[1][:, 2].max()) for d in data)-lift
    tri = np.vstack(solid or [x[0] for g in groups.values() for xs in g.values() for x in xs]).reshape(-1, 3, 3)
    size = float(np.max(np.ptp(tri.reshape(-1, 3), axis=0)))
    trace = tracer(tri/size)
    out = {}
    for nd, g in groups.items():
        out[nd] = {}
        for m, xs in g.items():
            pos, nor, uv, col = (np.vstack([x[i] for x in xs]) for i in range(4))
            key = np.c_[np.round(pos/size, 5), np.round(nor, 2), np.round(uv, 4), np.round(col, 2)]
            _, first, inv = np.unique(key, axis=0, return_index=True, return_inverse=True)
            order = np.argsort(first)
            rank = np.empty(len(first), int)
            rank[order] = np.arange(len(first))
            keep = first[order]
            idx = rank[inv.reshape(-1)].reshape(-1, 3)
            idx = idx[(idx[:, 0] != idx[:, 1]) & (idx[:, 1] != idx[:, 2]) & (idx[:, 0] != idx[:, 2])]
            pos, nor, uv, col = pos[keep], nor[keep], uv[keep], col[keep]
            look = material(m)[0]
            if 'emissiveFactor' not in look:
                k = unburied(trace(pos/size, nor), idx)
                if spec_kind(m) in ('furs', 'strands', 'feather', 'barred'):
                    k = np.clip(.72+.28*k, .72, 1)  # hair grows out of the skin, so its roots would come out black
                if look.get('alphaMode') != 'BLEND':
                    k *= grime(pos, size, high, spec_kind(m))
                col[:, :3] *= bounced(k, np.array(look['pbrMetallicRoughness']['baseColorFactor'][:3])*col[:, :3], spec_kind(m))
            off = S.nodes[nd]-[0, 0, lift] if nd else np.zeros(3)
            out[nd][m] = (pos-off, nor, uv, np.clip(col, 0, 1), idx, off)
    return out


def unburied(k, idx):
    """Points sunk inside a neighbour see nothing; give them the shade of the visible points they connect to."""
    for _ in range(2):
        dark = k < .05
        if not dark.any():
            break
        s, w = np.zeros(len(k)), np.zeros(len(k))
        for a, b in ((0, 1), (1, 2), (2, 0), (1, 0), (2, 1), (0, 2)):
            ok = ~dark[idx[:, b]]
            np.add.at(s, idx[ok, a], k[idx[ok, b]])
            np.add.at(w, idx[ok, a], 1)
        k = np.where(dark & (w > 0), .7*s/np.maximum(w, 1), k)
    return (k**4+.2**4)**.25  # even a deep crease gets some light


def bounced(k, base, kind):
    """Occlusion with the light that bounces between the walls of a crease: bright and coloured things keep their hue."""
    k, c = np.clip(k, 0, 1.06)[:, None], np.clip(base, 0, 1)
    out = np.maximum(k, ((k*(2.0404*c-.3324)-4.7951*c+.6417)*k+2.7552*c+.6903)*k)
    out = np.where(k < 1, out, k)
    if kind in ('skin', 'food', 'wax'):  # light that soaks in comes out warm
        out = out**[.70, 1.04, 1.12]
    return out


def grime(pos, size, high, kind):
    """Uneven tone and a little dust toward the ground, so big plain surfaces are not one flat value."""
    q = pos/size
    n = waves(q, 9, 5)*.5+waves(q, 27, 6)*.5
    f = {'snow': .4, 'ceramic': .3, 'gloss': .12, 'paint': .45, 'skin': .5, 'chrome': .4, 'gold': .5, 'food': .4, 'paper': .5}.get(kind, 1)
    low = np.clip(1-pos[:, 2]/max(.16*high, 1e-6), 0, 1)
    return np.clip(1+f*(.07*n-.16*low*(.8+.6*n)), .5, 1.06)


def tracer(tri):
    from embreex import rtcore_scene
    from embreex.mesh_construction import TriangleMesh
    scene = rtcore_scene.EmbreeScene()
    TriangleMesh(scene, tri.astype(np.float32))
    n = 64
    i = np.arange(n)+.5
    ph, r = i*2.399963, np.sqrt(i/n)
    D = np.c_[r*np.cos(ph), r*np.sin(ph), np.sqrt(1-i/n)]

    def run(pos, nor):
        up = np.where(np.abs(nor[:, 2:]) < .9, [[0, 0, 1.]], [[1., 0, 0]])
        u = np.cross(up, nor)
        u /= np.linalg.norm(u, axis=1)[:, None]
        w = np.cross(nor, u)
        d = (D[None, :, :1]*u[:, None]+D[None, :, 1:2]*w[:, None]+D[None, :, 2:]*nor[:, None]).reshape(-1, 3)
        o = np.repeat(pos+nor*.004, n, 0)
        t = scene.run(o.astype(np.float32), d.astype(np.float32), query='DISTANCE')
        near = np.clip(1-np.where(t > 1e6, 9, t)/.35, 0, 1).reshape(-1, n)
        # a second, short reach darkens the creases where parts meet
        tight = np.clip(1-np.where(t > 1e6, 9, t)/.05, 0, 1).reshape(-1, n)
        return (.3+.7*(1-near.mean(1)))*(.62+.38*(1-tight.mean(1))**1.5)
    return run


def snap(a, step):
    return (np.round(a/step)*step+0.).astype(np.float32)


def write(path, name, extras):
    groups = finish()
    blob_, views, acc, mats, mat_id, images, textures, img_id = bytearray(), [], [], [], {}, [], [], {}

    def view(raw, target=None):
        while len(blob_) % 4:
            blob_.append(0)
        v = {'buffer': 0, 'byteOffset': len(blob_), 'byteLength': len(raw)}
        if target:
            v['target'] = target
        blob_.extend(raw)
        views.append(v)
        return len(views)-1

    def add(arr, comp, type_, target, **kw):
        acc.append({'bufferView': view(arr.tobytes(), target), 'componentType': comp, 'count': len(arr), 'type': type_, **kw})
        return len(acc)-1

    def texture(kind, which):
        k = kind, which
        if k not in img_id:
            raw = detail.chips() if kind == 'chips' else detail.card(kind) if kind in CARDS else detail.jpeg(kind, which)
            images.append({'name': f'{kind}-{which}', 'mimeType': 'image/png' if kind == 'chips' or kind in CARDS else 'image/jpeg', 'bufferView': view(raw)})
            textures.append({'source': len(images)-1, 'sampler': 0})
            img_id[k] = len(textures)-1
        return img_id[k]

    def mat(spec):
        if spec not in mat_id:
            d, tex = material(spec)
            if tex:
                d['pbrMetallicRoughness']['baseColorTexture'] = {'index': texture(tex, 'base')}
                if tex == 'fire':
                    d['emissiveTexture'] = {'index': texture(tex, 'base')}
                if tex != 'chips' and tex not in CARDS:
                    d['normalTexture'] = {'index': texture(tex, 'normal')}
                    i = texture(tex, 'orm')
                    d['occlusionTexture'] = {'index': i}
                    d['pbrMetallicRoughness']['metallicRoughnessTexture'] = {'index': i}
            mat_id[spec] = len(mats)
            mats.append(d)
        return mat_id[spec]
    nodes, meshes, tris, verts = [{'name': name}], [], 0, 0
    lo, hi = np.full(3, 1e9), np.full(3, -1e9)
    span = max(float(np.max(np.ptp(d[0]+d[5], axis=0))) for g in groups.values() for d in g.values())
    for nd, g in groups.items():
        prims, off = [], np.zeros(3)
        for spec, (pos, nor, uv, col, idx, off) in g.items():
            tris += len(idx)
            verts += len(pos)
            lo, hi = np.minimum(lo, (pos+off).min(0)), np.maximum(hi, (pos+off).max(0))
            P = np.c_[pos[:, 0], pos[:, 2], -pos[:, 1]].astype(np.float32)
            N = np.c_[nor[:, 0], nor[:, 2], -nor[:, 1]].astype(np.float32)
            N /= np.linalg.norm(N, axis=1)[:, None]
            # drop digits nobody can see: the files pack to about half the size
            P = snap(P, 2.**(math.floor(math.log2(span))-14))
            N, uv = snap(N, 1/512), snap(uv, 1/2048)
            C = np.round(col*255).astype(np.uint8)
            at_ = {'POSITION': add(P, 5126, 'VEC3', 34962, min=[float(x) for x in P.min(0)], max=[float(x) for x in P.max(0)]),
                   'NORMAL': add(N, 5126, 'VEC3', 34962), 'COLOR_0': add(C, 5121, 'VEC4', 34962, normalized=True)}
            mi = mat(spec)
            if 'baseColorTexture' in mats[mi]['pbrMetallicRoughness']:
                at_['TEXCOORD_0'] = add(uv.astype(np.float32), 5126, 'VEC2', 34962)
            big = len(P) > 65535
            prims.append({'attributes': at_, 'material': mi,
                          'indices': add(idx.reshape(-1).astype(np.uint32 if big else np.uint16), 5125 if big else 5123, 'SCALAR', 34963)})
        meshes.append({'name': nd or name, 'primitives': prims})
        if nd is None:
            nodes[0]['mesh'] = len(meshes)-1
        else:
            nodes.append({'name': nd, 'mesh': len(meshes)-1, 'translation': [round(float(x), 6) for x in (off[0], off[2], -off[1])]})
            nodes[0].setdefault('children', []).append(len(nodes)-1)
    doc = {'asset': {'version': '2.0', 'generator': 'Lexi-assets kit forge', 'extras': extras}, 'scene': 0, 'scenes': [{'nodes': [0]}],
           'nodes': nodes, 'meshes': meshes, 'materials': mats, 'accessors': acc, 'bufferViews': views}
    if images:
        doc.update(images=images, textures=textures, samplers=[{'magFilter': 9729, 'minFilter': 9987, 'wrapS': 10497, 'wrapT': 10497}])
    while len(blob_) % 4:
        blob_.append(0)
    doc['buffers'] = [{'byteLength': len(blob_)}]
    js = json.dumps(doc, separators=(',', ':')).encode()
    js += b' '*(-len(js) % 4)
    raw = struct.pack('<4sII', b'glTF', 2, 28+len(js)+len(blob_))+struct.pack('<I4s', len(js), b'JSON')+js + \
        struct.pack('<I4s', len(blob_), b'BIN\0')+bytes(blob_)
    path.write_bytes(raw)
    return {'triangles': tris, 'vertices': verts, 'size_m': [round(float(x), 3) for x in (hi-lo)], 'bytes': len(raw),
            'nodes': [n for n in groups if n]}


def overlaps():
    """Find coplanar faces of different materials fighting for the same place. Returns material pairs."""
    from embreex import rtcore_scene
    from embreex.mesh_construction import TriangleMesh
    T, own = [], []
    for i, p in enumerate(S.parts):
        if p.uv is not None:
            continue
        T.append(p.V[p.F])
        own += [i]*len(p.F)
    T, own = np.vstack(T), np.array(own)
    size = float(np.max(np.ptp(T.reshape(-1, 3), axis=0)))
    T = T/size
    a, b, c = T.transpose(1, 0, 2)
    n = np.cross(b-a, c-a)
    ar = np.linalg.norm(n, axis=1)
    g = np.random.default_rng(1)
    big = np.flatnonzero(ar > 2e-5)
    if not len(big):
        return {}
    cnt = np.clip((ar[big]*1500).astype(int), 2, 60)
    t = np.repeat(big, cnt)
    u, v = g.random((2, len(t)))
    fl = u+v > 1
    u[fl], v[fl] = 1-u[fl], 1-v[fl]
    N = n[t]/ar[t][:, None]
    o = a[t]+(b-a)[t]*u[:, None]+(c-a)[t]*v[:, None]
    scene = rtcore_scene.EmbreeScene()
    TriangleMesh(scene, T.astype(np.float32))
    bad = {}
    # a face counts only where the outside can see it
    seen = np.zeros(len(o), bool)
    for d in g.normal(size=(10, 3)):
        d = N+.9*d/np.linalg.norm(d)
        seen |= np.asarray(scene.run((o+N*.0004).astype(np.float32), d.astype(np.float32), query='INTERSECT')) < 0
    r = np.asarray(scene.run((o+N*.002).astype(np.float32), (-N).astype(np.float32), query='INTERSECT'))
    ok = r >= 0
    hit = np.where(ok, r, 0)
    A, B = own[t], own[hit]
    dist = np.einsum('ij,ij->i', o-a[hit], n[hit]/np.maximum(ar[hit], 1e-12)[:, None])
    par = np.einsum('ij,ij->i', N, n[hit]/np.maximum(ar[hit], 1e-12)[:, None]) > .999
    ground = (N[:, 2] < -.99) & (o[:, 2] < T[..., 2].min()+2e-3)
    z = ok & (A != B) & par & (np.abs(dist) < 1.5e-4) & ~ground & seen
    for i in np.flatnonzero(z):
        p, q = S.parts[A[i]], S.parts[B[i]]
        if p.mat != q.mat:
            k = tuple(sorted((p.mat, q.mat)))
            bad.setdefault(k, []).append([*(o[i]*size), *N[i]])
    return {k: (len(v), np.round(np.median(v, 0), 3).tolist()) for k, v in bad.items() if len(v) >= 3}
