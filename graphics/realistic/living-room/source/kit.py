"""Living-room kit: joinery, turning, sewn upholstery and small props, all from code (see core.py, surfaces.py).

Every part is mapped in metres with the grain along its length and its own offset.
Upholstery is a sewn cover blown up by core.inflate, then held back by "foam" (the k blend).
"""
import io
import math
import random

import numpy as np
from PIL import Image

import core
from core import Obj, Vector, euler, facing, inflate
from surfaces import KINDS, maps, noise as _field

R = random.Random(1)
MATS = {}
WOODS = ('oak', 'ash', 'walnut', 'mahogany', 'maple', 'pine', 'planks')
OBJS = []


class Mat: pass


def reset(seed=1):
    MATS.clear()
    OBJS.clear()
    R.seed(seed)
    np.random.seed(seed)


def mat(name, tex=None, tint=None, gain=1, rough=None, metal=0, nor=1.0, color=(.8, .8, .8), tile=None, glass=False, emit=None, size=1024, shade=None):
    """Generated surface `tex` (surfaces.KINDS) coloured to `tint` (sRGB), or a plain one from color, rough and metal."""
    if name in MATS:
        return MATS[name]
    m = Mat(); m.name, m.normal, m.glass, m.emit, m.metal = name, nor, glass, emit, metal
    m.maps = maps(tex, tint, gain, rough or 1, 512 if name.endswith('-throw') else size) if tex else None
    m.kind = tex; m.color = tuple(shade or (1, 1, 1)) if tex else tuple(c ** 2.2 for c in color); m.rough = 1 if tex else .5 if rough is None else rough; m.metal = 1 if tex else metal
    m.sheen = {'velvet': .75, 'boucle': .3, 'felt': .3, 'herringbone': .22, 'basket': .15, 'linen': .12}.get(tex, 0); m.tint = tint
    m.tile = tile or (KINDS[tex][1] if tex else 1)
    MATS[name] = m
    return m


def mesh(name, v, f, uv, m, normals=None):
    """uv: one pair per face corner, in metres, V along the grain."""
    o = Obj(name, v, f, np.asarray(uv, float).reshape(-1, 2) / m.tile * (1, -1), m, normals)
    OBJS.append(o)
    return o


def child(o, parent):
    OBJS.remove(o); parent.kids.append(o)


def _lines(s, r, seg, res):
    h = s/2
    if r <= 0: e = [-h]; i0 = -h
    else: e = [-h+r*k/seg for k in range(seg)]; i0 = -h+r
    n = max(1, round((s-2*r)/res)) if res else 1
    mid = [i0+(-2*i0)*k/n for k in range(n+1)]
    return e+mid+[-x for x in reversed(e)] if r > 0 else mid

def gridbox(size, r=0, seg=3, res=None, grain=None, sawn=False):
    """Rounded box as one closed quad mesh. Returns v, f, uv (metres), normals, seam loops."""
    L = [_lines(s, r, seg, res) for s in size]; ids = {}; v = []; nrm = []
    half = [s/2 for s in size]
    def vid(p):
        k = tuple(round(c, 5) for c in p)
        if k not in ids:
            q = [max(-h+r, min(h-r, c)) for c, h in zip(p, half)]; d = Vector([a-b for a, b in zip(p, q)])
            if r > 0:
                t = Vector([math.tan(c/r*math.pi/4) if abs(c) < r*1.001 else c for c in d]); t = t.normalized(); w = Vector(q)+t*r
            else: t = Vector([a/h for a, h in zip(p, half)]).normalized(); w = Vector(p)
            ids[k] = len(v); v.append(w); nrm.append(t); pr.append(p)
        return ids[k]
    gridbox.param = pr = []
    f = []; uv = []; long = max(range(3), key=lambda i: size[i]) if grain is None else grain
    off = (R.random(), R.random())
    for ax in range(3):
        a, b = (ax+1) % 3, (ax+2) % 3
        # texture V runs along the grain axis
        if long == a: U, V = b, a
        else: U, V = a, b
        for sgn in (-1, 1):
            for i in range(len(L[a])-1):
                for j in range(len(L[b])-1):
                    q = []
                    for di, dj in ((0,0),(1,0),(1,1),(0,1)):
                        p = [0]*3; p[ax] = sgn*half[ax]; p[a] = L[a][i+di]; p[b] = L[b][j+dj]; q.append(p)
                    if sgn < 0: q.reverse()
                    f.append([vid(p) for p in q])
                    uv += [(p[U]+off[0]+ax*.37, p[V]*(.18 if sawn and ax == long else 1)+off[1]) for p in q]
    return v, f, uv, nrm

def put(o, at=(0,0,0), rot=(0,0,0)):
    o.location = tuple(at); o.rot = euler([math.radians(a) for a in rot]); return o

def block(size, m, at=(0,0,0), rot=(0,0,0), r=.003, seg=2, grain=None, name='block', res=None):
    if res is None and max(size) > .2 and sorted(size)[1] > .06: res = .085       # points for the baked shading to live on
    v, f, uv, n = gridbox(size, min(r, min(size)*.49), seg, res, grain, getattr(m, 'kind', None) in WOODS)
    o = mesh(name, v, f, uv, m, n if r > 0 else None)
    if r <= 0: o.angle = .5
    return put(o, at, rot)

def turned(P, lo=5, hi=42):
    """Round off the coarse steps of a turned profile, keeping corners sharper than `hi` degrees."""
    P = [tuple(p) for p in P]
    if len(P) > 24 or len(P) < 4: return P
    D = [(b[0]-a[0], b[1]-a[1]) for a, b in zip(P, P[1:])]; T = [abs((math.degrees(math.atan2(a[0]*b[1]-a[1]*b[0], a[0]*b[0]+a[1]*b[1])))) for a, b in zip(D, D[1:])]; T = [180]+T+[180]; L = [math.hypot(*d) for d in D]; out = [P[0]]
    curve = lambda k: lo < T[k] < hi and max(L[k-1], L[k]) < 3.2*min(L[k-1], L[k])
    for i in range(len(P)-1):
        a, b = P[i], P[i+1]; ca, cb = curve(i), curve(i+1); l = math.dist(a, b)
        if (ca or cb) and l > .004:
            def tan(k):
                u, v = D[k-1], D[k]; lu, lv = math.hypot(*u), math.hypot(*v); t = ((u[0]*lv/lu+v[0]*lu/lv), (u[1]*lv/lu+v[1]*lu/lv)); n = math.hypot(*t) or 1; return t[0]/n*l, t[1]/n*l
            d = D[i]; ta = tan(i) if ca else None; tb = tan(i+1) if cb else None; ta, tb = ta or d, tb or d
            for t in (.25, .5, .75): h = (2*t**3-3*t*t+1, t**3-2*t*t+t, 3*t*t-2*t**3, t**3-t*t); out.append((max(0, h[0]*a[0]+h[1]*ta[0]+h[2]*b[0]+h[3]*tb[0]), h[0]*a[1]+h[1]*ta[1]+h[2]*b[1]+h[3]*tb[1]))
        out.append(b)
    return out

def lathe(prof, m, at=(0,0,0), rot=(0,0,0), n=32, name='turned'):
    """prof: [(radius, z)] bottom to top."""
    prof = turned(prof) if n > 12 else prof; v = []; f = []; uv = []; s = [0]
    for (a, b), (c, d) in zip(prof, prof[1:]): s.append(s[-1]+math.hypot(c-a, d-b))
    rm = max(p[0] for p in prof); W = len(prof)
    for i in range(n):
        t = 2*math.pi*i/n; v += [(r*math.cos(t), r*math.sin(t), z) for r, z in prof]
    for i in range(n):
        for j in range(W-1):
            k = (i+1) % n; q = [i*W+j, k*W+j, k*W+j+1, i*W+j+1]; U = [i/n, (i+1)/n]
            f.append(q); uv += [(U[0]*rm*6.28, s[j]), (U[1]*rm*6.28, s[j]), (U[1]*rm*6.28, s[j+1]), (U[0]*rm*6.28, s[j+1])]
    o = mesh(name, v, f, uv, m); o.angle = math.radians(40); return put(o, at, rot)

def smooth_path(pts, sub=6, closed=False):
    P = [Vector(p) for p in pts]; n = len(P); out = []
    for i in range(n if closed else n-1):
        g = lambda k: P[k % n] if closed else P[max(0, min(n-1, k))]
        a, b, c, d = g(i-1), g(i), g(i+1), g(i+2)
        for s in range(sub):
            t = s/sub; out.append(.5*((2*b)+(c-a)*t+(2*a-5*b+4*c-d)*t*t+(3*b-a-3*c+d)*t**3))
    if not closed: out.append(P[-1])
    return out

def sweep(path, m, r=.004, n=8, closed=False, name='tube', sec=None, cap=True):
    """Tube (or section sec=[(x,y)]) along a path; r may be a function of 0..1."""
    P = [Vector(p) for p in path]; N = len(P); v = []; f = []; uv = []
    T = [((P[(i+1) % N] if closed or i < N-1 else P[i])-(P[i-1] if closed or i else P[i])).normalized() for i in range(N)]
    u = T[0].orthogonal().normalized(); fr = []
    if abs(T[0].z) < .9: u = (Vector((0,0,1))-T[0]*T[0].z).normalized()
    for t in T: u = (u-t*u.dot(t)).normalized(); fr.append((u, t.cross(u)))
    n = len(sec) if sec else n; S = 0; acc = [0]
    for i in range(1, N+1): S += (P[i % N]-P[i-1]).length if i < N or closed else 0; acc.append(S)
    for i in range(N):
        k = r(acc[i]/S) if callable(r) else r
        for j in range(n):
            x, y = sec[j] if sec else (math.cos(6.28318*j/n), math.sin(6.28318*j/n))
            if not sec or callable(r): x, y = x*k, y*k
            v.append(P[i]+fr[i][0]*x+fr[i][1]*y)
    per = 6.28*(r(.5) if callable(r) else r) if not sec else 2*sum(math.dist(sec[j], sec[j-1]) for j in range(n))/2
    for i in range(N if closed else N-1):
        for j in range(n):
            a, b = i*n+j, i*n+(j+1) % n; c, d = ((i+1) % N)*n+(j+1) % n, ((i+1) % N)*n+j
            f.append([a, b, c, d]); uv += [(j/n*per, acc[i]), ((j+1)/n*per, acc[i]), ((j+1)/n*per, acc[i+1]), (j/n*per, acc[i+1])]
    if cap and not closed:
        for ring, sg in ((list(range(n)), -1), (list(range((N-1)*n, N*n)), 1)):
            f.append(ring if sg > 0 else ring[::-1]); uv += [(0, 0)]*n
    o = mesh(name, v, f, uv, m); o.angle = math.radians(50); return o


def cushion(size, m, at=(0,0,0), rot=(0,0,0), puff=1., k=.6, hold=.6, ease=.012, r=.02, res=.02, piping=None, pipe_r=.0035,
            shape=None, dent=0, both=True, folds=0, stitch=None, name='cushion'):
    """Sewn cover. puff: air pressure. k: how far it leaves the foam block. hold: how firmly seams stay put.
    ease: spare cloth, which makes wrinkles. dent: metres pressed into the top middle by sitting."""
    v, f, uv, _ = gridbox(size, r, 2, res)
    base = np.array([tuple(p) for p in v])
    h = np.array(size)/2
    if shape: v = [Vector(shape(Vector(p))) for p in v]
    rest = np.array([tuple(p) for p in v])
    o = mesh(name, v, f, uv, m)
    e = np.abs(np.array(gridbox.param)) >= h-1e-5
    edge = e.sum(1) >= 2
    soft = np.abs(np.array(gridbox.param)) >= h-r*1.01
    seam = np.where(edge, 1, np.where(soft.sum(1) >= 2, .5, 0))
    co = rest+(inflate(rest, f, seam*hold, puff, ease, seed=R.randrange(9999))-rest)*k if puff > 0 else rest.copy()
    if folds:                                 # creases pulled from the corners and seams towards the middle
        g = np.random.default_rng(R.randrange(9999)); top = np.clip(base[:, 2]/h[2]*2, 0, 1); d = np.zeros(len(co)); XY = base[:, :2]
        for i in range(int(10+6*size[0]*size[1]/.4)):
            if i < 8: sx, sy = [(1, 1), (-1, 1), (1, -1), (-1, -1)][i % 4]; p = np.array((sx*h[0]*g.uniform(.80, .97), sy*h[1]*g.uniform(.80, .97))); a = math.atan2(-sy*h[1], -sx*h[0])+g.normal(0, .35); L = g.uniform(.10, .24)
            else: k_ = g.integers(4); t = g.uniform(-.8, .8); p = np.array([(t*h[0], h[1]*.96), (t*h[0], -h[1]*.96), (h[0]*.96, t*h[1]), (-h[0]*.96, t*h[1])][k_]); a = math.radians((270, 90, 180, 0)[k_])+g.normal(0, .4); L = g.uniform(.05, .14)
            u = np.array((math.cos(a), math.sin(a))); q = XY-p; s = q@u; w = q@np.array((-u[1], u[0]))-g.normal(0, .25)*s**2/L; wd = .013+.03*np.clip(s/L, 0, 1); d += np.exp(-np.clip(-s, 0, None)/.01)*np.clip(1-s/L, 0, 1)**.7*(s > -.03)*(np.exp(-((w-wd*1.5)/wd)**2)*.6+np.exp(-((w+wd*1.5)/wd)**2)*.6-np.exp(-(w/wd)**2))*g.uniform(.5, 1)
        co[:, 2] += d*top*folds*.0055*~edge*np.minimum(1, (h[2]-np.abs(base[:, 2]) < r*.9)+.0)
    if dent:
        t = np.exp(-((base[:, 0]/h[0]/.6)**2+((base[:, 1]/h[1]+.1)/.65)**2)); co[:, 2] -= dent*t*(base[:, 2]/h[2]*.5+.5)
    o.v = co
    if stitch:                                # a row of thread just inside the top seam
        stitches(o, co, base, h, stitch)
    if piping:
        for sg in ((1, -1) if both else (1,)):
            ring = [i for i in range(len(base)) if e[i, 2] and base[i, 2]*sg > 0 and (e[i, 0] or e[i, 1])]
            ring.sort(key=lambda i: math.atan2(base[i][1]/h[1], base[i][0]/h[0]))
            P = [co[i] for i in ring]
            if len(P) < 8: continue
            c0 = co.mean(0); P = [(P[i-1]+2*P[i]+P[(i+1) % len(P)])/4 for i in range(len(P))]
            P = [p+(p-c0)/np.linalg.norm(p-c0)*pipe_r*.5 for p in P]
            q = sweep(P, piping, pipe_r, 6, True, 'piping'); child(q, o)
    return put(o, at, rot)


def stitches(o, co, base, h, m, inset=.012, pitch=.0075):
    top = base[:, 2] > h[2]*.6; q = np.array([tuple(co[i]) for i in np.where(top)[0]]); b = base[top]; g = o.f; t = inset+.012; P = []
    from scipy.interpolate import LinearNDInterpolator
    f = LinearNDInterpolator(b[:, :2], q); w, d = h[0]-t, h[1]-t; c = .018; path = [Vector((x, y, 0)) for x, y in rrect(2*w, 2*d, c, 5)]; path.append(path[0])
    s = np.concatenate([[0], np.cumsum([(b_-a_).length for a_, b_ in zip(path, path[1:])])]); L = s[-1]; n = int(L/pitch); xy = np.array([p[:2] for p in path])
    at = lambda u: np.stack([np.interp(u, s, xy[:, 0]), np.interp(u, s, xy[:, 1])], 1)
    a, z = f(at((np.arange(n)+.18)*pitch % L)), f(at((np.arange(n)+.82)*pitch % L))
    for i in range(n):
        if np.isnan(a[i]).any() or np.isnan(z[i]).any(): continue
        u, v = Vector(a[i]), Vector(z[i]); e = Vector((0, 0, .0009)); child(sweep([u, (u+v)*.5+e, v], m, .0007, 4, cap=False, name='stitch'), o)


def pad(size, m, at=(0,0,0), rot=(0,0,0), r=.03, res=.035, **kw):
    """Tight upholstery over a frame: arms, rails and backs."""
    a = dict(puff=.6, k=.3, hold=.9, ease=.006, r=r, res=res); a.update(kw)
    return cushion(size, m, at, rot, **a)


def join(name, objs, origin=None):
    """One object from many. origin: hinge or slide point for a moving part."""
    g = Obj(name, np.zeros((0, 3)), [], np.zeros((0, 2)), None); g.origin = tuple(origin or (0, 0, 0))
    for o in objs: OBJS.remove(o); o.location = tuple(np.array(o.location)-g.origin); g.kids.append(o)
    g.location = g.origin; g.done = True; OBJS.append(g); return g


def new(fn, *a, **k):
    """Objects made while running fn, for join()."""
    before = set(map(id, OBJS)); fn(*a, **k)
    return [o for o in OBJS if id(o) not in before]


def finish(id, title, tags):
    rest = [o for o in OBJS if not getattr(o, 'done', False)]
    if rest: join(id, rest)
    core.write(id, title, tags, sorted(OBJS, key=lambda o: o.name != id), MATS)


# ---- registry ------------------------------------------------------------------

MODELS = {}


def model(id, title, *tags):
    def add(fn):
        MODELS[id] = (fn, title, tags)
        return fn
    return add


# ---- shaped surfaces -----------------------------------------------------------

def surf(P, m, name='panel', closed_u=False, closed_v=False, flip=None, across=False, planar=False):
    """Grid of points P[u][v] as a surface, mapped by its real lengths."""
    P = np.asarray(P, float); nu, nv = P.shape[:2]
    du = np.linalg.norm(np.diff(P, axis=0, append=P[:1]), axis=2).mean(1); dv = np.linalg.norm(np.diff(P, axis=1, append=P[:, :1]), axis=2).mean(0)
    U = np.concatenate([[0], np.cumsum(du)])+R.random(); V = np.concatenate([[0], np.cumsum(dv)])+R.random(); f = []; uv = []
    for i in range(nu if closed_u else nu-1):
        for j in range(nv if closed_v else nv-1):
            a, b = (i+1) % nu, (j+1) % nv; q = [i*nv+j, a*nv+j, a*nv+b, i*nv+b]; t = [(U[i], V[j]), (U[i+1], V[j]), (U[i+1], V[j+1]), (U[i], V[j+1])]
            if across: t = [(y, x) for x, y in t]
            if flip: q.reverse(); t.reverse()
            f.append(q); uv += t
    if planar: Q = P.reshape(-1, 3)[:, :2]+(R.random(), R.random()); uv = [tuple(Q[i]) for q in f for i in q]      # sawn from one flat board
    o = mesh(name, P.reshape(-1, 3), f, uv, m)
    if flip is None and (closed_u or closed_v):   # a tube or bowl: make sure it faces outwards
        q = o.v[np.array(o.f)]-o.v.mean(0)
        if (np.cross(q[:, 2]-q[:, 0], q[:, 3]-q[:, 1])*q.mean(1)).sum() < 0: o.flip()
    return o


def push(P, D, flip=False):
    """Move grid points along their normals by D."""
    n = np.cross(np.gradient(P, axis=0), np.gradient(P, axis=1)); n /= np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-9)
    return P+n*np.asarray(D)[..., None]*(-1 if flip else 1), n*(-1 if flip else 1)


def tuft(u, v, pu, pv, depth=.03):
    """Diamond buttoning: pleats run between buttons and the cloth swells inside each diamond."""
    a, b = u/pu+v/pv, u/pu-v/pv
    s = np.abs(np.sin(math.pi*a)*np.sin(math.pi*b))**.42
    ra, rb = a-np.round(a), b-np.round(b)
    return depth*s-depth*.55*np.exp(-(ra**2+rb**2)/.012)


def slab(outline, z0, z1, m, r=.004, name='slab', across=None):
    """Flat board of any outline (x, y), with eased edges. across: grain along y; None picks the longer side."""
    if across is None: Q = np.ptp(np.array([p[:2] for p in outline], float), axis=0); across = bool(Q[1] > Q[0]*1.15)
    c = Vector((sum(p[0] for p in outline)/len(outline), sum(p[1] for p in outline)/len(outline))); n = len(outline)
    def inset(d):
        out = []
        for i, p in enumerate(outline):
            a, b = Vector(outline[i-1][:2]), Vector(outline[(i+1) % n][:2]); t = (b-a).normalized(); out.append((p[0]-t.y*d, p[1]+t.x*d))
        return out
    k = (0, .3, 1); prof = [(r*(1-math.sin(x*math.pi/2)), z0+r*(1-math.cos(x*math.pi/2))) for x in k]+[(r*(1-math.sin(x*math.pi/2)), z1-r*(1-math.cos(x*math.pi/2))) for x in reversed(k)]
    v = []; f = []; uv = []; L = [0]; o = (R.random(), R.random())
    for i in range(n): L.append(L[-1]+math.dist(outline[i], outline[(i+1) % n]))
    for d, z in prof: v += [(x, y, z) for x, y in inset(d)]
    g = (lambda p: (p[0]+o[0], p[1]+o[1])) if across else (lambda p: (p[1]+o[1], p[0]+o[0]))
    for i in range(n):                        # the edge shows the same board: long grain on the sides, end grain on the ends
        q = (i+1) % n; e = Vector(outline[q][:2])-Vector(outline[i][:2]); l = max(e.length, 1e-9); a = abs(e.y if across else e.x)/l; end = a < .5
        def w(k, z): u_ = g(outline[k]); return (u_[0]+z, u_[1]) if not end else (u_[0], u_[1]*.25+z*.15)
        for j in range(len(prof)-1): f.append([j*n+i, j*n+q, (j+1)*n+q, (j+1)*n+i]); uv += [w(i, prof[j][1]), w(q, prof[j][1]), w(q, prof[j+1][1]), w(i, prof[j+1][1])]
    for ring, rv in ((range(n), True), (range((len(prof)-1)*n, len(prof)*n), False)):
        q = list(ring); q = q[::-1] if rv else q; f.append(q); uv += [g(v[i]) for i in q]
    ob = mesh(name, v, f, uv, m); ob.angle = math.radians(50); return ob


def circle(r, n=64, ry=None): return [(r*math.cos(2*math.pi*i/n), (ry or r)*math.sin(2*math.pi*i/n)) for i in range(n)]


def rrect(w, d, r, n=8):
    o = []
    for cx, cy, a in ((w/2-r, d/2-r, 0), (-w/2+r, d/2-r, 90), (-w/2+r, -d/2+r, 180), (w/2-r, -d/2+r, 270)):
        o += [(cx+r*math.cos(math.radians(a+90*k/n)), cy+r*math.sin(math.radians(a+90*k/n))) for k in range(n+1)]
    return o


def glass(name='glass'): return mat(name, color=(.96, .985, .975), rough=.02, glass=True)
def brass(): return mat('brass', color=(.85, .74, .53), rough=.26, metal=1)
def steel(): return mat('steel', color=(.78, .78, .78), rough=.25, metal=1)
def black(): return mat('black-metal', color=(.13, .13, .135), rough=.45, metal=.6)
def dark(): return mat('shadow-lining', color=(.12, .11, .10), rough=.95)


# ---- own painted maps ----------------------------------------------------------

def _noise(n, beta, seed): return _field(n, beta, seed)


def own(name, key, make, tile=1., rough=.5, quality=88):
    """Material from a picture painted by make()."""
    if name in MATS: return MATS[name]
    m = mat(name, rough=rough); f = io.BytesIO(); make().save(f, 'JPEG', quality=quality); m.maps = {'color': f.getvalue()}; m.color, m.tile = (1, 1, 1), tile; return m


def marble(dark=False):
    def make():
        n = 1024; x = np.arange(n)/n; X, Y = np.meshgrid(x, x); c = np.zeros((n, n))
        for i, (a, b, w, k) in enumerate(((1, 1, .09, 1), (1, 2, .05, .7), (3, -2, .02, .45), (5, 4, .014, .35))):
            t = np.sin(2*math.pi*(a*X+b*Y)+_noise(n, 3.4, 10+i)*1.15)/1.2; c += k*np.exp(-np.abs(t)/w)*np.clip(.75+_noise(n, 3, 30+i)*.4, .12, 1.3)
        cl = _noise(n, 3.2, 50)*.022+_noise(n, 1.2, 51)*.004; c = np.clip(c*1.25+.10*np.exp(-np.abs(_noise(n, 3, 61))/.25), 0, 1)[..., None]
        lo, hi = ((.075, .08, .08), (.80, .77, .70)) if dark else ((.90, .895, .88), (.50, .50, .51))
        return Image.fromarray((np.clip(np.array(lo)+cl[..., None]+(np.array(hi)-lo)*c*(.7 if dark else .8), 0, 1)*255).astype('uint8'))
    return own('black-marble' if dark else 'white-marble', f'marble3-{dark}', make, 1.1, .16)


def cane():
    """Woven chair cane, cut out: pairs of strands both ways and two diagonals. One repeat is 4 x 4 holes."""
    def make():
        n = 1024; z = 4; x = (np.arange(n)+.5)/n*z; X, Y = np.meshgrid(x, x); A = np.zeros((n, n)); C = np.zeros((n, n, 3)); H = np.full((n, n), -1.)
        def strand(d, w, along, lift, k):
            on = np.abs(d) < w; h = np.sqrt(np.clip(1-(d/w)**2, 0, 1))*.6+lift; top = on & (h > H); H[top] = h[top]; A[on] = 1
            g = (.80+.20*np.sqrt(np.clip(1-(d/w)**2, 0, 1)))*(1+.035*np.sin(d/w*9+k)+_noise(n, 2.2, 70+k % 3)*.05); C[top] = (np.array((.80, .655, .44))*g[..., None])[top]
        for i in range(z+1):
            for q in (-.105, .105):
                strand(Y-i-q, .062, X, .34*np.cos(math.pi*(X*2+(q > 0))), i % z); strand(X-i-q, .062, Y, -.34*np.cos(math.pi*(Y*2+(q > 0))), i % z+3)
        for s, l in ((1, .5), (-1, .55)): D = ((X-s*Y+.5) % 1-.5)/math.sqrt(2); strand(D, .058, Y, l*np.cos(2*math.pi*(X+Y*.0))*.8, 5+s)
        C[A == 0] = (.62, .49, .31); e = C*np.clip(.72+.28*(H[..., None]+.4), .55, 1.05); gy, gx = np.gradient(np.where(A > 0, H, -.3), 4/n); nn = np.stack([-gx*.10, gy*.10, np.ones_like(gx)], 2); nn = np.clip(nn, -2, 2); nn /= np.linalg.norm(nn, axis=2, keepdims=True)
        half = lambda a: (a[::2, ::2]+a[1::2, ::2]+a[::2, 1::2]+a[1::2, 1::2])/4
        return half(np.dstack([e, A])), half(nn)
    if 'cane' in MATS: return MATS['cane']
    im, nn = make(); m = mat('cane', rough=.55); f = io.BytesIO(); Image.fromarray((np.clip(im, 0, 1)*255).astype('uint8')).save(f, 'PNG', optimize=True); m.maps = {'color': f.getvalue(), 'normal': core.jpeg(nn*.5+.5, 88, 0)}; m.color, m.tile, m.cut = (1, 1, 1), .074, True; return m


def ember():
    def make():
        n = 256; a = np.abs(_noise(n, 1.8, 91)); g = np.exp(-(a/.5)**2)*np.clip(.6+_noise(n, 2.4, 92)*.5, 0, 1.2); return Image.fromarray((np.clip(np.stack([g*1.0, g**1.9*.42, g**4*.12], 2)+.03, 0, 1)*255).astype('uint8'))
    if 'ember' in MATS: return MATS['ember']
    m = own('ember', 'ember', make, .06, .95); m.maps['glow'] = m.maps['color']; m.color = (.5, .5, .5); return m


def ends():
    """Sawn end of a log: rings, cracks and a dark rim. One repeat is one log end."""
    def make():
        n = 512; x = (np.arange(n)+.5)/n*2-1; X, Y = np.meshgrid(x, x); r = np.hypot(X+.06, Y-.04)+_noise(n, 3.2, 4)*.03; a = np.arctan2(Y, X)
        q = (r+.016*np.sin(r*23)+.008*np.sin(r*51+1))*17; g = (q % 1)**2.5; c = np.array((.74, .57, .38))*(1-(.10+.20*np.clip(.5+.5*np.sin(np.floor(q)*2.4), 0, 1))[..., None]*g[..., None]); hw = np.clip((.52+_noise(n, 3, 6)*.03-r)/.06, 0, 1)[..., None]; c = c*(1-hw*np.array((.14, .22, .28))); c *= (1+_noise(n, 1.0, 11, )*.05)[..., None]; c *= (1-.35*np.exp(-((r-.95)/.05)**2))[..., None]
        for t, l, w in ((.5, .86, .011), (1.5, .3, .004), (2.3, .42, .006), (3.5, .55, .005), (4.1, .25, .004), (5.4, .36, .005)): d = np.abs((a-t+_noise(n, 2.4, 7)*.07+math.pi) % (2*math.pi)-math.pi)*r; c *= (1-.75*np.exp(-(d/(w*np.clip(1.15-r/l, .05, 1)))**2)*np.clip((l-r)/.08, 0, 1))[..., None]
        return Image.fromarray((np.clip(c+_noise(n, .5, 8)[..., None]*.02, 0, 1)*255).astype('uint8'))
    return own('log-end', 'log-end2', make, 1, .85)


TITLES = ('GARDEN BIRDS', 'COLLECTED ESSAYS', 'THE LONG HARBOUR', 'NORTHERN LIGHT', 'A HISTORY OF BREAD', 'RIVER ATLAS', 'WINTER LETTERS', 'THE CLOCKMAKER',
          'FIELD NOTES', 'SALT AND STONE', 'HOUSE PLANTS', 'SHORT STORIES', 'THE ORCHARD', 'MAPS OF THE COAST', 'QUIET ROOMS', 'EVENING TRAINS',
          'STAR CHARTS', 'WOODEN BOATS', 'THE GLASS HILL', 'COUNTRY COOKING', 'OLD ROADS', 'POEMS', 'PAPER CITIES', 'THE TIDE TABLE')


def spines():
    """24 book jackets side by side; the spine is the left third of each cell and the boards use the rest."""
    def make():
        from PIL import ImageDraw, ImageFont
        W, H = 2048, 1024; im = Image.new('RGB', (W, H)); d = ImageDraw.Draw(im); g = random.Random(5)
        C = [(120,38,34),(34,52,78),(214,203,178),(48,72,56),(176,128,58),(60,56,54),(226,222,210),(108,72,50),(82,102,112),(150,84,60),(28,30,34),(190,176,150)]
        for i in range(24):
            x, y, w, h = i % 12*W//12, i//12*H//2, W//12+1, H//2; c = C[(i*5+i//12*3) % 12]; d.rectangle((x, y, x+w, y+h), fill=c)
            ink = (205, 172, 96) if sum(c) < 330 else (52, 44, 40)
            s = Image.new('RGB', (h, 56), c); q = ImageDraw.Draw(s); font = ImageFont.load_default(26 if len(TITLES[i]) < 14 else 22); q.text((h*.44, 27), TITLES[i], fill=ink, font=font, anchor='mm')
            st = i % 4
            if st < 3:
                for e in ((26, 30), (h-60, h-56)) + (((36, 38), (h-50, h-48)) if st else ()): q.rectangle((e[0], 0, e[1], 56), fill=ink)
            if st == 2: q.rectangle((70, 0, h-190, 56), outline=ink)
            q.ellipse((h-46, 20, h-30, 36), outline=ink, width=2); im.paste(s.rotate(-90, expand=True), (x, y))
        a = np.asarray(im, np.float32); n = _noise(1024, 1.2, 9); n = np.hstack([n, n[:, ::-1]]); wv = np.random.default_rng(3).normal(size=(H, W)); a = a*(1+n[..., None]*.045+wv[..., None]*.03)
        for i in range(2):                                    # rubbed head and tail
            for y0, sg in ((i*H//2, 1), ((i+1)*H//2-1, -1)):
                for k in range(9): a[y0+sg*k] += (150-a[y0+sg*k])*np.clip(.5-k*.055+n[y0+sg*k, :, None]*.2, 0, .6)
        return Image.fromarray(np.clip(a, 0, 255).astype('uint8'))
    return own('book-cloth', 'spines2', make, 1, .72, 78)


def pages():
    """Edge of a paper block: hundreds of leaves, some proud, some yellowed."""
    def make():
        g = np.random.default_rng(12); l = g.normal(0, 1, 256); l = np.convolve(np.r_[l, l[:4]], (.25, .5, .25))[2:258]; a = np.array((.87, .83, .735))*(1+l[None, :, None]*.10+_noise(256, 2.2, 13)[..., None]*.025); return Image.fromarray((np.clip(a, 0, 1)*255).astype('uint8'))
    return own('book-pages', 'pages', make, .035, .9, 80)


def book(at, w, h, d, i, rot=(0, 0, 0)):
    """Standing book: spine towards -Y, left edge at `at`."""
    m = spines(); pg = pages(); cx, cy = i % 12/12, 1-(i//12+1)/2; t = .0025; x, y, z = at
    S = [(0, d), (0, .004), (w*.12, .0008), (w*.5, -.0035), (w*.88, .0008), (w, .004), (w, d)]; inn = [(t, d), (t, .008), (w-t, .008), (w-t, d)]
    v = []; f = []; uv = []; su = [.99, .0, .03, .165, .30, .345, .99]
    for zz in (0, h): v += [(a, b, zz) for a, b in S]+[(a, b, zz) for a, b in inn]
    n = 11; U = lambda k, top: (cx+(.005+su[k]*.98)/12, cy+(.004+.492*top))
    for k in range(6): f.append([k, k+1, n+k+1, n+k]); uv += [U(k, 0), U(k+1, 0), U(k+1, 1), U(k, 1)] if 0 < k < 5 else [(cx+.5/12, cy+.1), (cx+.9/12, cy+.1), (cx+.9/12, cy+.4), (cx+.5/12, cy+.4)]
    for a, b in ((7, 8), (8, 9), (9, 10)): f.append([b, a, n+a, n+b]); uv += [(cx+.6/12, cy+.2)]*4
    for q in ([0, 7, 8, 1], [1, 8, 9, 5, 4, 3, 2], [5, 9, 10, 6]):
        f.append(q); uv += [(cx+.6/12, cy+.2)]*len(q); f.append([n+c for c in reversed(q)]); uv += [(cx+.6/12, cy+.2)]*len(q)
    o = mesh('book', v, f, uv, m); o.angle = math.radians(45)
    b = block((w-2*t, d-.010, h-.007), pg, (w/2, .006+(d-.010)/2, h/2), r=0, name='pages'); child(b, o)
    return put(o, at, rot)


def books(x0, x1, y, z, hmax=.25, seed=0, d=.17, lean=True):
    """Row of books from x0 towards x1, spines at y."""
    g = random.Random(seed); x = x0
    while True:
        w = g.uniform(.016, .046)
        if x+w > x1: break
        h = min(hmax, g.uniform(.19, .27)); book((x, y+g.uniform(0, .012), z), w, h, min(d, h*.72), g.randrange(24)); x += w+g.uniform(.0004, .0015)
    if lean and x1-x < .001: return x
    if lean and x1-x0 > .3: book((x+.004, y+.006, z), .022, .21, d*.85, g.randrange(24), (0, -7, 0))
    return x


def pile(x, y, z, n=3, seed=0):
    g = random.Random(seed)
    for k in range(n):
        w, h, d = g.uniform(.018, .034), .27-.02*k, .19-.014*k
        o = book((0, 0, 0), w, h, d, g.randrange(24)); put(o, (x+h/2, y-d/2+g.uniform(-.006, .006), z), (0, -90, g.uniform(-5, 5))); z += w+.0005
    return z


def vase(m, x, y, z, s=1., kind=0):
    P = (((0, 0), (.045, 0), (.05, .004), (.075, .05), (.085, .10), (.07, .16), (.035, .21), (.028, .235), (.036, .26), (.032, .26), (.024, .235), (.03, .2), (0, .19)),
         ((0, 0), (.05, 0), (.054, .004), (.056, .12), (.056, .22), (.052, .224), (.05, .22), (.05, .05), (0, .04)),
         ((0, 0), (.035, 0), (.04, .008), (.09, .035), (.12, .07), (.117, .072), (.085, .042), (.03, .018), (0, .016)))[kind]
    q = [(p.x, p.y) for p in smooth_path([(a, b, 0) for a, b in P[1:]], 4)]
    return lathe([(0, 0)]+[(max(a, .0005)*s, b*s) for a, b in q]+[(0, P[-1][1]*s)], m, (x, y, z), n=40, name='vase')


# ---- cabinet work --------------------------------------------------------------

def case(w, d, h, m, z=0, t=.02, back=None, r=.0015, bottom=True, top=True, y=0, x=0):
    for s in (-1, 1): block((t, d, h), m, (x+s*(w/2-t/2), y, z+h/2), r=r, grain=2)
    if top: block((w-2*t, d, t), m, (x, y, z+h-t/2), r=r)
    if bottom: block((w-2*t, d, t), m, (x, y, z+t/2), r=r)
    block((w-2*t, .006, h-2*t), back or m, (x, y+d/2-.0035, z+h/2), r=0, grain=2)


def knob(m, at, r=.014, l=.024):
    return lathe([(0, 0), (r*.7, 0), (r*.7, .002), (r*.38, .005), (r*.36, l*.5), (r*.8, l*.68), (r, l*.82), (r*.9, l*.95), (r*.5, l), (0, l)], m, at, (90, 0, 0), 20, 'knob')


def bar_pull(m, at, w=.14, up=False, r=.005, out=.028):
    x, y, z = at; e = w/2; g = (lambda a, b: (x, y-b, z+a)) if up else (lambda a, b: (x+a, y-b, z))
    sweep([g(-e, out), g(e, out)], m, r, 12, name='pull')
    for s in (-1, 1): sweep([g(s*e*.75, 0), g(s*e*.75, out)], m, r*.8, 10, name='post')


def drawer(name, w, h, d, at, m, pull=None, inner=None, t=.02, r=.002):
    """at: centre of the front face."""
    x, y, z = at; inner = inner or mat('drawer-pine', 'maple')
    def go():
        block((w, t, h), m, (x, y+t/2, z), r=r, grain=0)
        for s in (-1, 1): block((.012, d, h-.05), inner, (x+s*(w/2-.022), y+t+d/2, z-.005), r=.001)
        block((w-.056, .012, h-.05), inner, (x, y+t+d-.006, z-.005), r=.001); block((w-.056, d-.012, .006), inner, (x, y+t+d/2-.006, z-h/2+.028), r=0)
        if pull: pull(x, y, z)
    return join(name, new(go), at)


def door(name, w, h, at, m, side=-1, style='flat', pull=None, t=.02, panel=None, rail=.06, r=.002):
    """at: centre of the front face. side: which edge the hinge is on. styles: flat, frame, glass, slat."""
    x, y, z = at
    def go():
        if style == 'flat': block((w, t, h), m, (x, y+t/2, z), r=r, grain=2)
        elif style == 'slat':
            n = round(w/.022); p = w/n; block((w, .008, h), m, (x, y+t-.004, z), r=0, grain=2)
            for i in range(n): block((p*.62, t-.006, h), m, (x-w/2+(i+.5)*p, y+(t-.006)/2, z), r=.0025, grain=2)
        else:
            for s in (-1, 1): block((rail, t, h), m, (x+s*(w/2-rail/2), y+t/2, z), r=r, grain=2)
            for s in (-1, 1): block((w-2*rail, t, rail), m, (x, y+t/2, z+s*(h/2-rail/2)), r=r, grain=0)
            if style == 'glass': block((w-2*rail+.01, .004, h-2*rail+.01), glass(), (x, y+t*.6, z), r=0)
            else:
                block((w-2*rail+.01, .008, h-2*rail+.01), panel or m, (x, y+t*.62, z), r=0, grain=2)
                for s in (-1, 1): block((.009, .008, h-2*rail), m, (x+s*(w/2-rail-.0045), y+.009, z), r=.003, grain=2); block((w-2*rail, .008, .009), m, (x, y+.009, z+s*(h/2-rail-.0045)), r=.003, grain=0)
        if pull: pull(x, y, z)
    return join(name, new(go), (x+side*w/2, y+t, z-h/2))


def taper(m, x, y, h, r0=.012, r1=.022, splay=0, z=0, n=24):
    """Round tapered leg, thin at the floor, leaning out from the middle."""
    o = lathe([(0, 0), (r0*.85, 0), (r0, .003), (r1, h), (0, h)], m, n=n, name='leg')
    a, b = math.copysign(splay, x) if x else 0, math.copysign(splay, y) if y else 0
    return put(o, (x+math.tan(math.radians(a))*h, y+math.tan(math.radians(b))*h, z), (b, -a, 0))


def log(at, r, l, rot=(0, 0, 0), seed=0):
    g = np.random.default_rng(seed); n, k = 22, 14; a = np.arange(n)/n*2*math.pi; ph = g.uniform(0, 6, 3)
    rr = r*(1+.05*np.sin(2*a+ph[0])+.035*np.sin(3*a+ph[1])); T = np.linspace(-l/2, l/2, k)
    P = np.array([[(t, (rr[j]*(1+.03*math.sin(t*9+j)))*math.cos(a[j])+.012*math.sin(t*5+ph[2]), rr[j]*(1+.03*math.sin(t*11+j*2))*math.sin(a[j])) for j in range(n)] for t in T])
    o = surf(P, mat('bark', 'bark', tile=.8, tint=(.36, .29, .22)), 'log', closed_v=True, across=True)
    for q, s in ((0, -1), (k-1, 1)):
        c = P[q].mean(0); f = [list(range(n))[::s]]; w = g.uniform(0, 6.28); cw, sw = math.cos(w)/r/2.15, math.sin(w)/r/2.15; uv = [((P[q, j, 1]-c[1])*cw-(P[q, j, 2]-c[2])*sw+.5, (P[q, j, 1]-c[1])*sw+(P[q, j, 2]-c[2])*cw+.5) for j in f[0]]; e = mesh('end', P[q], f, uv, ends()); child(e, o)
    return put(o, at, rot)
