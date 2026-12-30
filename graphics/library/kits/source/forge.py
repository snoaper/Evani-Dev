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
    'steel': ('#b9bec4', 1, .32, 'brushed', .4), 'iron': ('#6a6c70', 1, .55, 'worn', .6),
    'gold': ('#e2ab3c', 1, .28, None, 1), 'brass': ('#c99a4a', 1, .36, 'worn', .6),
    'copper': ('#c1734a', 1, .38, 'worn', .6), 'bronze': ('#8f6a3c', 1, .45, 'worn', .6),
    'silver': ('#dcdfe3', 1, .22, None, 1), 'chrome': ('#e8eaec', 1, .08, None, 1),
    'rust': ('#8a4f30', .4, .85, 'worn', .5), 'metal': ('#888c92', 1, .42, 'worn', .6),
    'paint': ('#c03a2b', 0, .38, None, 1), 'enamel': ('#c03a2b', .1, .42, 'worn', .8),
    'plastic': ('#3a3d42', 0, .5, None, 1), 'rubber': ('#1c1c1e', 0, .88, None, 1),
    'stone': ('#8d8a83', 0, .88, 'stone', 1.2), 'marble': ('#e6e2da', 0, .25, 'marble', 1.5),
    'brick': ('#a3533b', 0, .9, 'brick', 1.0), 'concrete': ('#a5a39c', 0, .9, 'stone', 2.0),
    'plaster': ('#e4d9c3', 0, .92, 'plaster', 1.6), 'tile': ('#a5513a', 0, .7, 'shingle', 1.2),
    'cloth': ('#8c3b3b', 0, .93, 'cloth', .16), 'canvas': ('#b8a582', 0, .95, 'cloth', .3),
    'leather': ('#6b4226', 0, .62, 'leather', .35), 'fur': ('#8a6a48', 0, .95, 'fur', .35),
    'straw': ('#cfae62', 0, .95, 'fur', .5), 'rope': ('#a98d5d', 0, .95, 'cloth', .08),
    'skin': ('#d9a07a', 0, .55, None, 1), 'scale': ('#4f7f4a', 0, .5, 'scales', .4),
    'ceramic': ('#e9e4da', 0, .18, None, 1), 'paper': ('#ece2c8', 0, .95, 'plaster', .5),
    'food': ('#d8a45a', 0, .6, 'plaster', .2), 'gloss': ('#c0392b', 0, .22, None, 1),
    'soil': ('#5b4230', 0, .97, 'stone', .8), 'sand': ('#d8bf8a', 0, .97, 'plaster', .8),
    'snow': ('#eef3f8', 0, .8, 'plaster', 1), 'bone': ('#ded3b8', 0, .65, 'plaster', .5),
    'leaf': ('#4f8a3a', 0, .7, None, 1), 'wax': ('#ead9ae', 0, .45, None, 1),
    'carbon': ('#2b2d31', .3, .4, 'cloth', .1), 'gem': ('#c0243a', .1, .06, None, 1),
    'glass': ('#bcd6dc', 0, .05, None, 1), 'liquid': ('#3a7bd0', 0, .08, None, 1),
    'glow': ('#ffd27a', 0, .5, None, 1), 'screen': ('#3fc8ff', 0, .3, None, 1),
}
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
    full = ALIAS.get(spec, spec)
    body, _, boost = full.partition('*')
    kind, _, h = body.partition('#')
    base = KINDS[kind]
    c = lin('#'+h if h else base[0])
    out = {'name': spec, 'pbrMetallicRoughness': {'metallicFactor': base[1], 'roughnessFactor': base[2]}}
    if base[3]:
        c = np.minimum(c/detail.mean(base[3]), 1)
    alpha = {'glass': .2, 'liquid': .9}.get(kind, 1)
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
    out, tex = _material(spec)
    return copy.deepcopy(out), tex


def tile_of(spec):
    return KINDS[ALIAS.get(spec, spec).partition('*')[0].partition('#')[0]][4]


# ---- state ---------------------------------------------------------------------------------
class Part:
    __slots__ = 'V F mat node local grain soft tint uvo block'.split()


class State:
    parts, stack, nodes, node, rng, count = [], [np.eye(4)], {}, None, None, 0


S = State


def begin(name):
    S.parts, S.stack, S.nodes, S.node, S.count = [], [np.eye(4)], {}, None, 0
    S.rng = np.random.default_rng(zlib.crc32(name.encode()))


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


def emit(V, F, m, at_=(0, 0, 0), rot=(0, 0, 0), grain=None, soft=50, tint=None):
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


# ---- solids ------------------------------------------------------------------------------------
def box(sx, sy, sz, at_=(0, 0, 0), m='oak', rot=(0, 0, 0), b=None, taper=1, c=False, grain=None, tint=None):
    """Chamfered box. at_ is the middle of its base, or its centre with c=True."""
    b = min(.12*min(sx, sy, sz), .02) if b is None else min(b, .49*min(sx, sy, sz))
    tx, ty = (taper, taper) if np.isscalar(taper) else taper
    V, idx = [], {}
    for kx in (-1, 1):
        for ky in (-1, 1):
            for kz in (-1, 1):
                for a in range(3):
                    p = np.array([kx*sx/2, ky*sy/2, kz*sz/2])
                    for o in range(3):
                        if o != a:
                            p[o] -= (kx, ky, kz)[o]*b
                    k = p[2]/sz+.5
                    p[:2] *= [1+(tx-1)*k, 1+(ty-1)*k]
                    if not c:
                        p[2] += sz/2
                    idx[kx, ky, kz, a] = len(V)
                    V.append(p)
    V = np.array(V)
    F = []
    mid = V.mean(0)

    def face(*q):
        q = [idx[i] for i in q]
        n = np.cross(V[q[1]]-V[q[0]], V[q[2]]-V[q[0]])
        if n @ (V[q].mean(0)-mid) < 0:
            q = q[::-1]
        F.extend([[q[0], q[i], q[i+1]] for i in range(1, len(q)-1)])
    for a in range(3):
        o, p = [i for i in range(3) if i != a]
        for s in (-1, 1):
            q = []
            for u, v in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
                k = [0, 0, 0]
                k[a], k[o], k[p] = s, u, v
                q.append((*k, a))
            face(*q)
        for u in (-1, 1):
            for v in (-1, 1):
                k0, k1 = [0]*3, [0]*3
                k0[a], k1[a] = -1, 1
                k0[o] = k1[o] = u
                k0[p] = k1[p] = v
                face((*k0, o), (*k1, o), (*k1, p), (*k0, p))
    for kx in (-1, 1):
        for ky in (-1, 1):
            for kz in (-1, 1):
                face(*[(kx, ky, kz, a) for a in range(3)])
    p = emit(V, F, m, at_, rot, grain, tint=tint)
    p.block = b < .1*min(sx, sy, sz)+1e-9 or b <= .02
    return p


AXIS = {'z': (0, 0, 0), 'x': (0, 90, 0), 'y': (-90, 0, 0)}


def lathe(profile, at_=(0, 0, 0), m='steel', seg=24, rot=(0, 0, 0), sm=0, axis='z', soft=50, tint=None,
          flute=None, grain=None):
    """Turn an (r, z) profile listed from the base up its outer side. sm subdivides it as a spline."""
    p = spline(profile, sm) if sm else np.asarray(profile, float)
    p[:, 0] = np.maximum(p[:, 0], 0)
    keep = np.r_[True, np.abs(np.diff(p, axis=0)).sum(1) > 1e-7]
    p = p[keep]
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
    a = np.linspace(0, TAU, seg2+1)-math.pi/2
    p = np.c_[R+r*np.cos(a), r*np.sin(a)]
    p[-1] = p[0]
    return lathe(p, at_, m, seg, rot, axis=axis, soft=80)


def ball(r, at_=(0, 0, 0), m='steel', s=(1, 1, 1), rot=(0, 0, 0), seg=20, rows=12, lo=-90, hi=90, tint=None):
    """Sphere or ellipsoid by centre. lo and hi cut it to a dome or band, in degrees of latitude."""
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
    P = spline(pts, sm, closed) if sm else np.asarray(pts, float)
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
    levels = [(b, 0), (0, b), (0, d-b), (b, d)] if b > 1e-6 else [(0, 0), (0, d)]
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
    return emit(np.vstack(V) @ PLANE[plane].T, F, m, at_, rot, grain, soft, tint)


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


def sdf(prims, k=.1, res=34, m='skin', at_=(0, 0, 0), rot=(0, 0, 0), cuts=()):
    """Blend rounded primitives into one skin.

    Each is (a, b, ra, rb[, '#hex']), a round cone between points, or (centre, None, (x, y, z)[, 0, '#hex']),
    an ellipsoid. k is the blend width; res the cells along the longest side; cuts are subtracted.
    """
    from skimage.measure import marching_cubes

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


def corners(p):
    """Per-corner position, normal, uv and colour of one part."""
    a, b, c = p.V[p.F].transpose(1, 0, 2)
    area = np.linalg.norm(np.cross(b-a, c-a), axis=1)
    F = p.F[area > 1e-10]
    pos = p.V[F].reshape(-1, 3)
    nor = corner_normals(p.V, F, p.soft)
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
        if KINDS[ALIAS.get(p.mat, p.mat).partition('*')[0].partition('#')[0]][3] in ('brick', 'shingle', 'scales'):
            # courses stay level: u runs sideways and v runs down
            uv[sel] = q[sel][:, [1 if k == 0 else 0, 1 if k == 2 else 2]]*[1, -1]
        else:
            uv[sel] = q[sel][:, [g, o]]
    # keep texture density in metres when the part or its frame is scaled
    ext = np.ptp(p.V, axis=0).max()/max(np.ptp(L, axis=0).max(), 1e-9)
    uv = uv.reshape(-1, 2)*min(max(ext, .01), 100)/tile_of(p.mat)+p.uvo
    if not material(p.mat)[1]:
        uv[:] = 0
    if p.tint is None:
        col = np.ones((len(pos), 3))
    elif isinstance(p.tint, np.ndarray):
        col = p.tint[F].reshape(-1, 3)
    else:
        lo, hi = lin(p.tint[0]), lin(p.tint[1])
        z = q.reshape(-1, 3)[:, 0 if len(p.tint) > 2 else 2]
        t = ((z-z.min())/max(np.ptp(z), 1e-9))[:, None]
        col = lo+(hi-lo)*t
    return pos, nor, uv, col


def finish():
    """Merge parts into {node: {material: arrays}} with occlusion, resting on z = 0."""
    if not S.parts:
        raise ValueError('empty model')
    data = [(p, *corners(p)) for p in S.parts]
    lift = min(float(d[1][:, 2].min()) for d in data)
    groups = {}
    for p, pos, nor, uv, col in data:
        pos = pos-[0, 0, lift]
        groups.setdefault(p.node, {}).setdefault(p.mat, []).append((pos, nor, uv, col, len(groups)))
    solid = [x[0] for g in groups.values() for m, xs in g.items() for x in xs if 'alphaMode' not in material(m)[0]]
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
            if 'emissiveFactor' not in material(m)[0]:
                col = col*trace(pos/size, nor)[:, None]
            off = S.nodes[nd]-[0, 0, lift] if nd else np.zeros(3)
            out[nd][m] = (pos-off, nor, uv, np.clip(col, 0, 1), idx, off)
    return out


def tracer(tri):
    from embreex import rtcore_scene
    from embreex.mesh_construction import TriangleMesh
    scene = rtcore_scene.EmbreeScene()
    TriangleMesh(scene, tri.astype(np.float32))
    n = 40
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
        ao = 1-near.mean(1)
        return .3+.7*ao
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
            images.append({'name': f'{kind}-{which}', 'mimeType': 'image/jpeg', 'bufferView': view(detail.jpeg(kind, which))})
            textures.append({'source': len(images)-1, 'sampler': 0})
            img_id[k] = len(textures)-1
        return img_id[k]

    def mat(spec):
        if spec not in mat_id:
            d, tex = material(spec)
            if tex:
                d['pbrMetallicRoughness']['baseColorTexture'] = {'index': texture(tex, 'base')}
                d['normalTexture'] = {'index': texture(tex, 'normal')}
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
            C = np.c_[np.round(col*255), np.full(len(col), 255)].astype(np.uint8)
            at_ = {'POSITION': add(P, 5126, 'VEC3', 34962, min=[float(x) for x in P.min(0)], max=[float(x) for x in P.max(0)]),
                   'NORMAL': add(N, 5126, 'VEC3', 34962), 'COLOR_0': add(C, 5121, 'VEC4', 34962, normalized=True)}
            mi = mat(spec)
            if 'normalTexture' in mats[mi]:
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
