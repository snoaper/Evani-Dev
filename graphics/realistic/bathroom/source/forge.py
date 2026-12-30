"""Code-only modelling: shapes, procedural surfaces, texture baking and GLB export. NumPy, Pillow and kern.c, nothing else.

Model in metres with Z up and the front facing -Y. The exporter writes glTF's Y up with the front facing +Z.
Every builder adds objects to the scene S. A surface is a small graph of functions of position, normal and
'src' coordinates (arc length in metres), evaluated once per texel of a shared atlas.
"""
import copy
import ctypes
import fcntl
import hashlib
import io
import json
import math
import os
from pathlib import Path
import random
import struct
import subprocess

import numpy as np
from PIL import Image, ImageDraw

TMP = Path(os.environ.get('REAL_TMP', '/tmp/realbake'))
TMP.mkdir(parents=True, exist_ok=True)
HERE = Path(__file__).resolve().parent
pi, sin, cos = math.pi, math.sin, math.cos
S = {}


def _kernel():
    src = HERE/'kern.c'
    so = TMP/f'kern-{hashlib.sha1(src.read_bytes()).hexdigest()[:12]}.so'
    if not so.exists():
        tmp = so.with_suffix(f'.{os.getpid()}')
        subprocess.run(['cc', '-O3', '-march=native', '-ffast-math', '-fno-finite-math-only', '-fopenmp', '-shared', '-fPIC', str(src), '-o', str(tmp), '-lm'], check=True)
        tmp.replace(so)
    return ctypes.CDLL(str(so))


K = _kernel()


def fp(a):
    return a.ctypes.data_as(ctypes.c_void_p)


cf, ci = ctypes.c_float, ctypes.c_int


# ---------------------------------------------------------------- small algebra
class Vector(np.ndarray):
    def __new__(cls, v):
        return np.array(v, float).view(cls)
    x = property(lambda s: float(s[0]))
    y = property(lambda s: float(s[1]))
    z = property(lambda s: float(s[2]))
    length = property(lambda s: math.sqrt(float((np.asarray(s)**2).sum())))

    def normalized(s):
        return s/max(s.length, 1e-12)

    def angle(s, o):
        return math.acos(max(-1, min(1, float(np.dot(s, o))/max(s.length*o.length, 1e-20))))


class Matrix:
    @staticmethod
    def Translation(v):
        m = np.eye(4)
        m[:3, 3] = v
        return m

    @staticmethod
    def Rotation(a, _, axis):
        c, s, m = cos(a), sin(a), np.eye(4)
        i, j = {'X': (1, 2), 'Y': (2, 0), 'Z': (0, 1)}[axis]
        m[i, i] = m[j, j] = c
        m[i, j], m[j, i] = -s, s
        return m


def euler(r):
    return Matrix.Rotation(r[2], 4, 'Z')@Matrix.Rotation(r[1], 4, 'Y')@Matrix.Rotation(r[0], 4, 'X')


def noise(p, seed=0.):
    """Smooth noise in about -1..1 at one point."""
    a, o = np.array([p], 'f'), np.empty(1, 'f')
    K.fbm(1, fp(a), cf(1), fp(np.ones(3, 'f')), cf(0), cf(.5), cf(seed), fp(o))
    return float(o[0])*2-1


# ---------------------------------------------------------------- meshes
class Obj:
    """verts V, triangles T, metre UVs per corner, a chart number per triangle and a placement matrix."""

    def __init__(s, V, T, UV, C, mat, part='body', loc=(0, 0, 0), rot=(0, 0, 0), dens=1., angle=40, inst=None):
        s.V, s.T = np.asarray(V, float).reshape(-1, 3), np.asarray(T, np.int64).reshape(-1, 3)
        s.UV, s.C = np.asarray(UV, float).reshape(-1, 3, 2), np.asarray(C, np.int64)
        s.mat, s.part, s.dens, s.angle, s.inst = mat, part, dens, angle, inst
        s.matrix_world = Matrix.Translation(loc)@euler([math.radians(a) for a in rot])
        S['objs'].append(s)


def reset(name):
    S.clear()
    S.update(name=name, objs=[], pivots={}, mats={})
    random.seed(name)
    np.random.seed(sum(map(ord, name)))


def pivot(part, loc):
    S['pivots'][part] = Vector(loc)


def place(objs, M):
    for o in objs:
        o.matrix_world = M@o.matrix_world


def grid(P, mat, wrapu=False, wrapv=False, cap0=False, cap1=False, uv0=(0, 0), flip=False, **k):
    """Skin a (rows, cols, 3) array. The UVs are arc lengths in metres; wrapped rows centre u on column 0."""
    P = np.asarray(P, float)
    nv, nu = P.shape[:2]
    A = np.concatenate([P, P[:, :1]], 1) if wrapu else P
    A = np.concatenate([A, A[:1]], 0) if wrapv else A
    du = np.cumsum(np.concatenate([np.zeros((A.shape[0], 1)), np.linalg.norm(np.diff(A, axis=1), axis=2)], 1), 1)
    dv = np.cumsum(np.concatenate([np.zeros((1, A.shape[1])), np.linalg.norm(np.diff(A, axis=0), axis=2)], 0), 0)
    W = max(np.percentile(du[:, -1], 85), 1e-6)
    frac = (du/np.maximum(du[:, -1:], 1e-9)).mean(0) if du[:, -1].max() > 1e-9 else np.linspace(0, 1, A.shape[1])
    # each row keeps its own spacing where it is not a point
    U = np.where(du[:, -1:] > W*.02, du/np.maximum(du[:, -1:], 1e-9), frac)*W+uv0[0]
    if wrapu:
        U -= W/2
    vl = dv.mean(1)+uv0[1]
    j, i = np.mgrid[0:A.shape[0]-1, 0:A.shape[1]-1]
    j, i = j.ravel(), i.ravel()

    def idx(a, b):
        return (a % nv)*nu+(b % nu)
    q = np.stack([idx(j, i), idx(j, i+1), idx(j+1, i+1), idx(j+1, i)], 1)
    uq = np.stack([np.stack([U[a, b], vl[a]], 1) for a, b in ((j, i), (j, i+1), (j+1, i+1), (j+1, i))], 1)
    if wrapu:  # src u runs from the front both ways, so labels at u = 0 face the viewer
        h = nu/2
        far = i >= h
        uq[..., 0] += W/2-np.where(far, W, 0)[:, None]
    T = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
    UV = np.concatenate([uq[:, [0, 1, 2]], uq[:, [0, 2, 3]]])
    C = np.zeros(len(T), int)
    if wrapu:
        C[:] = np.concatenate([far, far])
    V = P.reshape(-1, 3)
    for on, row, rev in ((cap0, 0, True), (cap1, nv-1, False)):
        if not on:
            continue
        R = P[row]
        c = R.mean(0)
        n = np.cross(R-c, np.roll(R, -1, 0)-c).sum(0)
        n /= max(np.linalg.norm(n), 1e-20)
        e = np.cross([0, 0, 1.], n) if abs(n[2]) < .9 else np.array([1., 0, 0])
        e -= n*e.dot(n)
        e /= np.linalg.norm(e)
        f = np.cross(n, e)
        uv = np.stack([(R-c)@e, (R-c)@f], 1)
        V = np.concatenate([V, [c]])
        a = np.arange(nu)
        b = (a+1) % nu
        t = np.stack([a+row*nu, b+row*nu, np.full(nu, len(V)-1)], 1)
        u = np.stack([uv[a], uv[b], np.zeros((nu, 2))], 1)
        if rev:
            t, u = t[:, ::-1], u[:, ::-1]*[-1, 1]
        T, UV, C = np.concatenate([T, t]), np.concatenate([UV, u]), np.concatenate([C, np.full(nu, C.max()+1)])
    if flip:
        T, UV = T[:, ::-1], UV[:, ::-1]
    return Obj(V, T, UV, C, mat, **k)


def rnd2(pts, r, closed=False, n=5):
    """Round the corners of a polyline. r is one radius or one per point. Works in 2D and 3D."""
    pts = [Vector(p) for p in pts]
    N = len(pts)
    rs = r if isinstance(r, (list, tuple)) else [r]*N
    out = []
    for i, p in enumerate(pts):
        if (not closed and i in (0, N-1)) or rs[i] <= 0:
            out.append(p)
            continue
        a, b = pts[i-1]-p, pts[(i+1) % N]-p
        la, lb = a.length, b.length
        if la < 1e-9 or lb < 1e-9:
            out.append(p)
            continue
        a, b = a/la, b/lb
        ang = math.acos(max(-1, min(1, a.dot(b))))
        if ang > pi-.02 or ang < .02:
            out.append(p)
            continue
        t = min(rs[i]/math.tan(ang/2), la*.49, lb*.49)
        rad = t*math.tan(ang/2)
        c = p+(a+b).normalized()*(rad/sin(ang/2))
        u, v = p+a*t-c, p+b*t-c
        om = u.angle(v)
        m = max(2, int(n))
        for k in range(m+1):
            f = k/m
            out.append(c+(u*sin((1-f)*om)+v*sin(f*om))/sin(om) if om > 1e-4 else p)
    return out


def lathe(prof, mat, seg=64, r=0, n=5, cap0=False, cap1=False, sq=None, **k):
    """Turn (radius, height) points. Column 0 faces the front (-Y). sq(angle)->radius factor reshapes the section."""
    pr = rnd2(prof, r, n=n) if r else [Vector(p) for p in prof]
    P = []
    for rr, z in pr:
        row = []
        for i in range(seg):
            a = 2*pi*i/seg-pi/2
            f = sq(a) if sq else 1
            row.append((rr*f*cos(a), rr*f*sin(a), z))
        P.append(row)
    return grid(P, mat, wrapu=True, cap0=cap0, cap1=cap1, **k)


def se(a, rx, ry, n=2., ryf=None):
    """Point on a superellipse. ryf is the half length on the front (-Y) side."""
    c, s = cos(a), sin(a)
    ry = ryf if (ryf and s < 0) else ry
    return math.copysign(abs(c)**(2/n), c)*rx, math.copysign(abs(s)**(2/n), s)*ry


def ring_pts(seg, rx, ry, n, ryf):
    """Superellipse outline from the front centre, sampled closer together where it turns."""
    t = np.linspace(0, 2*pi, 3000, endpoint=False)-pi/2
    c, s = np.cos(t), np.sin(t)
    yy = np.where(s < 0, ryf, ry)
    r = (np.abs(c/rx)**n+np.abs(s/yy)**n)**(-1/n)
    p = np.stack([r*c, r*s], 1)
    d = np.roll(p, -1, 0)-p
    l = np.linalg.norm(d, axis=1)
    a = np.unwrap(np.arctan2(d[:, 1], d[:, 0]))
    turn = np.abs(np.diff(np.concatenate([a, [a[0]+2*pi]])))
    w = l/l.sum()+turn/turn.sum()
    cum = np.concatenate([[0], np.cumsum(w)])
    k = np.interp(np.arange(seg)/seg*cum[-1], cum, np.arange(3001))
    q = np.concatenate([p, p[:1]])
    return np.stack([np.interp(k, np.arange(3001), q[:, i]) for i in (0, 1)], 1)


def loft(rings, mat, seg=72, cap0=False, cap1=False, smooth=0, **k):
    """rings: dicts or tuples (z, cx, cy, rx, ry, n, ryf). smooth resamples between them with a Catmull-Rom curve."""
    R = np.array([[*r[:5], r[5] if len(r) > 5 else 2, r[6] if len(r) > 6 and r[6] else r[4]] for r in rings], float)
    if smooth:
        R = catmull(R, smooth)
    P = []
    for z, cx, cy, rx, ry, n, ryf in R:
        P.append([(cx+x, cy+y, z) for x, y in ring_pts(seg, max(rx, 1e-4), max(ry, 1e-4), max(n, 1.2), max(ryf, 1e-4))])
    return grid(P, mat, wrapu=True, cap0=cap0, cap1=cap1, **k)


def catmull(P, n, closed=False):
    P = np.asarray(P, float)
    N = len(P)
    out = []
    for i in range(N if closed else N-1):
        p1, p2 = P[i], P[(i+1) % N]
        p0 = P[i-1] if (closed or i) else 2*p1-p2
        p3 = P[(i+2) % N] if (closed or i < N-2) else 2*p2-p1
        d0, d1, d2 = (max(np.linalg.norm(b-a)**.5, 1e-6) for a, b in ((p0, p1), (p1, p2), (p2, p3)))
        m1 = (p1-p0)/d0-(p2-p0)/(d0+d1)+(p2-p1)/d1
        m2 = (p2-p1)/d1-(p3-p1)/(d1+d2)+(p3-p2)/d2
        m1, m2 = m1*d1, m2*d1
        for t in np.arange(n)/n:
            out.append((2*t**3-3*t*t+1)*p1+(t**3-2*t*t+t)*m1+(3*t*t-2*t**3)*p2+(t**3-t*t)*m2)
    if not closed:
        out.append(P[-1])
    return np.array(out)


def frames(C, closed=False):
    C = np.asarray(C, float)
    T = np.roll(C, -1, 0)-np.roll(C, 1, 0) if closed else np.gradient(C, axis=0)
    T /= np.maximum(np.linalg.norm(T, axis=1, keepdims=True), 1e-9)
    up = np.array([0, 0, 1.]) if abs(T[0][2]) < .9 else np.array([1., 0, 0])
    n = np.cross(T[0], up)
    n /= np.linalg.norm(n)
    N = [n]
    for i in range(1, len(C)):
        n = N[-1]-T[i]*np.dot(N[-1], T[i])
        N.append(n/np.linalg.norm(n))
    N = np.array(N)
    return T, N, np.cross(T, N)


def tube(pts, r, mat, seg=16, fil=0, cr=0, closed=False, n=6, flat=1., caps=True, **k):
    """Sweep a round (or flattened) section. fil rounds corners, cr passes a smooth curve through the points."""
    C = [tuple(p) for p in rnd2([Vector(p) for p in pts], fil, closed, n)] if fil else pts
    C = catmull(C, cr, closed) if cr else np.array(C, float)
    T, N, B = frames(C, closed)
    rs = np.full(len(C), r, float) if np.isscalar(r) else np.interp(np.linspace(0, 1, len(C)), np.linspace(0, 1, len(r)), r)
    rows = [[c+rr*(cos(a)*nn+flat*sin(a)*b) for a in np.arange(seg)*2*pi/seg] for c, rr, nn, b in zip(C, rs, N, B)]
    if caps and not closed:
        e = min(.35*rs[0], .002), min(.35*rs[-1], .002)
        rows[0] = [np.array(p) for p in rows[0]]
        rows = [[C[0]+(p-C[0])*((rs[0]-e[0])/rs[0]) for p in rows[0]], [p+T[0]*e[0] for p in rows[0]]]+rows[1:-1] +\
               [[p-T[-1]*e[1] for p in rows[-1]], [C[-1]+(p-C[-1])*((rs[-1]-e[1])/rs[-1]) for p in rows[-1]]]
    return grid(rows, mat, wrapu=True, wrapv=closed, cap0=caps and not closed, cap1=caps and not closed, **k)


def sheet(P, t, mat, wrapu=False, close0=False, **k):
    """A cloth, paper or metal sheet of thickness t with rounded rims, centred on the surface P."""
    P = np.asarray(P, float)
    A = np.concatenate([P[:, -1:], P, P[:, :1]], 1) if wrapu else P
    du, dv = np.gradient(A, axis=1), np.gradient(A, axis=0)
    N = np.cross(du, dv)
    N /= np.maximum(np.linalg.norm(N, axis=2, keepdims=True), 1e-12)
    if wrapu:
        N = N[:, 1:-1]
    a, b = P+N*t/2, P-N*t/2
    o = [grid(a, mat, wrapu=wrapu, cap0=close0, **k), grid(b, mat, wrapu=wrapu, cap0=close0, flip=True, **k)]

    def rim(top, bot, inner):
        mid = (top+bot)/2
        out = mid-inner
        out /= np.maximum(np.linalg.norm(out, axis=1, keepdims=True), 1e-12)
        h = np.linalg.norm(top-bot, axis=1, keepdims=True)/2
        n = (top-bot)/2
        return np.stack([mid+n*cos(q)+out*h*.8*sin(q) for q in np.linspace(0, pi, 6)])
    if wrapu:
        if not close0:
            o.append(grid(rim(a[0], b[0], P[1]), mat, wrapu=True, flip=True, **k))
        o.append(grid(rim(a[-1], b[-1], P[-2]), mat, wrapu=True, **k))
    else:
        def loop(X):
            return np.concatenate([X[0, :-1], X[:-1, -1], X[-1, :0:-1], X[:0:-1, 0]])
        i = np.concatenate([np.stack([np.zeros(P.shape[1]-1, int), np.arange(P.shape[1]-1)], 1), np.stack([np.arange(P.shape[0]-1), np.full(P.shape[0]-1, P.shape[1]-1)], 1),
                            np.stack([np.full(P.shape[1]-1, P.shape[0]-1), np.arange(P.shape[1]-1, 0, -1)], 1), np.stack([np.arange(P.shape[0]-1, 0, -1), np.zeros(P.shape[0]-1, int)], 1)])
        near = P[np.clip(i[:, 0], 1, P.shape[0]-2), np.clip(i[:, 1], 1, P.shape[1]-2)]
        o.append(grid(rim(loop(a), loop(b), near), mat, wrapu=True, flip=True, **k))
    w = weld(o)
    return w


def weld(objs):
    """Merge objects of one material into one, sharing vertices that coincide so shading runs across."""
    V = np.concatenate([o.V for o in objs])
    n = np.cumsum([0]+[len(o.V) for o in objs])
    T = np.concatenate([o.T+a for o, a in zip(objs, n)])
    c, C = 0, []
    for o in objs:
        C.append(o.C+c)
        c += int(o.C.max())+1
    _, first, inv = np.unique(np.round(V, 7), axis=0, return_index=True, return_inverse=True)
    m = objs[0]
    m.V, m.T, m.UV, m.C = V[first], inv.ravel()[T], np.concatenate([o.UV for o in objs]), np.concatenate(C)
    for o in objs[1:]:
        S['objs'].remove(o)
    return m


def box(sx, sy, sz, mat, b=.002, seg=3, **k):
    """A block with truly round edges and corners."""
    h = np.array([sx, sy, sz])/2
    b = min(b, .49*min(sx, sy, sz))
    V, T, UV, C = [], [], [], []
    n = 0
    for f, (u, v, w, sg) in enumerate(((0, 2, 1, -1), (0, 2, 1, 1), (1, 2, 0, -1), (1, 2, 0, 1), (0, 1, 2, -1), (0, 1, 2, 1))):
        if b:
            t = np.tan(np.linspace(-pi/4, pi/4, 2*seg+1))[seg:]  # half of each rounded edge belongs to this face
            a = np.concatenate([-(h[u]-b)-b*t[::-1], (h[u]-b)+b*t])
            c = np.concatenate([-(h[v]-b)-b*t[::-1], (h[v]-b)+b*t])
        else:
            a, c = np.array([-h[u], h[u]]), np.array([-h[v], h[v]])
        A, B = np.meshgrid(a, c)
        P = np.zeros((*A.shape, 3))
        P[..., u], P[..., v], P[..., w] = A, B, sg*h[w]
        if b:
            core = np.clip(P, -(h-b), h-b)
            d = P-core
            P = core+d/np.maximum(np.linalg.norm(d, axis=2, keepdims=True), 1e-12)*b
        nv, nu = A.shape
        j, i = [x.ravel() for x in np.mgrid[0:nv-1, 0:nu-1]]
        q4 = np.stack([j*nu+i, j*nu+i+1, (j+1)*nu+i+1, (j+1)*nu+i], 1)
        uv = np.stack([A.ravel(), B.ravel()], 1)
        t = np.concatenate([q4[:, [0, 1, 2]], q4[:, [0, 2, 3]]])
        if np.linalg.det(np.eye(3)[[u, v, w]])*sg < 0:
            t = t[:, ::-1]
        V.append(P.reshape(-1, 3))
        T.append(t+n)
        UV.append(uv[t])
        C.append(np.full(len(t), f))
        n += nv*nu
    o = Obj(np.concatenate(V), np.concatenate(T), np.concatenate(UV), np.concatenate(C), mat, **k)
    return weld([o])


def ears(poly, holes=()):
    """Triangulate an outline with holes by ear clipping. Returns points and index triples."""
    P = [tuple(map(float, p)) for p in poly]
    ring = list(range(len(P)))
    todo = []
    for h in sorted(holes, key=lambda h: -max(p[0] for p in h)):
        h = [tuple(map(float, p)) for p in h]
        if area2(h) > 0:
            h = h[::-1]
        m = max(range(len(h)), key=lambda i: h[i][0])
        todo.append(h[m:]+h[:m])
    while todo:
        h = todo.pop(0)
        base = len(P)
        P += h
        R = np.array([P[r] for r in ring])
        E = [np.concatenate([R, np.roll(R, -1, 0)], 1)]+[np.concatenate([np.array(q), np.roll(np.array(q), -1, 0)], 1) for q in [h]+todo]
        E = np.concatenate(E)
        c = np.array(h[0])
        for k in np.argsort(((R-c)**2).sum(1)):
            a = R[k]
            # the cut must leave the ring inside its corner and cross no edge
            u, v, d = R[k-1]-a, R[(k+1) % len(R)]-a, c-a
            x = lambda p, q: p[0]*q[1]-p[1]*q[0]
            inside = (x(v, d) > 0 and x(d, u) > 0) if x(v, u) > 0 else not (x(u, d) >= 0 and x(d, v) >= 0)
            if not inside:
                continue
            p, q = E[:, :2], E[:, 2:]
            side = lambda o, t, w: (t[..., 0]-o[..., 0])*(w[..., 1]-o[..., 1])-(t[..., 1]-o[..., 1])*(w[..., 0]-o[..., 0])
            touch = (np.abs(p-a).sum(1) < 1e-12) | (np.abs(q-a).sum(1) < 1e-12) | (np.abs(p-c).sum(1) < 1e-12) | (np.abs(q-c).sum(1) < 1e-12)
            hit = (side(a, c, p)*side(a, c, q) <= 0) & (side(p, q, a)*side(p, q, c) <= 0) & ~touch
            if not hit.any():
                break
        ring = ring[:k+1]+list(range(base, base+len(h)))+[base, ring[k]]+ring[k+1:]
    A = np.array(P)
    out = []
    while len(ring) > 3:
        R = np.array(ring)
        a, b, c = A[np.roll(R, 1)], A[R], A[np.roll(R, -1)]
        cr = (b[:, 0]-a[:, 0])*(c[:, 1]-a[:, 1])-(b[:, 1]-a[:, 1])*(c[:, 0]-a[:, 0])
        size = ((c-a)**2).sum(1)
        done = False
        for i in np.argsort(np.where(cr > 1e-16, size, 1e9)):
            if cr[i] <= 1e-16:
                break
            p, q, r = a[i], b[i], c[i]
            X = A[R]
            s1 = (q[0]-p[0])*(X[:, 1]-p[1])-(q[1]-p[1])*(X[:, 0]-p[0])
            s2 = (r[0]-q[0])*(X[:, 1]-q[1])-(r[1]-q[1])*(X[:, 0]-q[0])
            s3 = (p[0]-r[0])*(X[:, 1]-r[1])-(p[1]-r[1])*(X[:, 0]-r[0])
            ins = (s1 > -1e-14) & (s2 > -1e-14) & (s3 > -1e-14)
            for z in (p, q, r):
                ins &= ((X-z)**2).sum(1) > 1e-16
            if ins.any():
                continue
            out.append((ring[i-1], ring[i], ring[(i+1) % len(ring)]))
            ring.pop(i)
            done = True
            break
        if not done:
            ring.pop(int(np.argmin(np.abs(cr))))
    out.append(tuple(ring))
    want, got = area2(poly)-sum(abs(area2(h)) for h in holes), sum(area2(A[list(t)]) for t in out)
    if abs(want-got) > 1e-3*abs(want):
        print(f'{S["name"]}: outline did not fill ({got/want:.3f})')
    return A, np.array(out)


def area2(p):
    p = np.asarray(p, float)
    q = np.roll(p, -1, 0)
    return float((p[:, 0]*q[:, 1]-q[:, 0]*p[:, 1]).sum())


def inset(p, d):
    """Move a closed outline inwards by d along its corner bisectors."""
    p = np.asarray(p, float)
    e = np.roll(p, -1, 0)-p
    e /= np.maximum(np.linalg.norm(e, axis=1, keepdims=True), 1e-12)
    n = np.stack([-e[:, 1], e[:, 0]], 1)
    m = n+np.roll(n, 1, 0)
    return p+m*(d*2/np.maximum((m**2).sum(1, keepdims=True), .5))


def clean(p):
    p = np.asarray([tuple(q)[:2] for q in p], float)
    return p[np.linalg.norm(p-np.roll(p, 1, 0), axis=1) > 1e-7]


def prism(poly, d, mat, b=.002, seg=3, axis='z', holes=(), **k):
    """Extrude a closed outline by d, centred on the axis, with rounded rims. axis 'y' maps outline (x, y) to (x, z)."""
    f = {'z': lambda p, t: np.stack([p[:, 0], p[:, 1], t+0*p[:, 0]], 1), 'y': lambda p, t: np.stack([p[:, 0], -t+0*p[:, 0], p[:, 1]], 1), 'x': lambda p, t: np.stack([t+0*p[:, 0], p[:, 0], p[:, 1]], 1)}[axis]
    b = min(b, d*.49)
    loops = [clean(poly)]+[clean(h) for h in holes]
    loops = [l if (area2(l) > 0) == (i == 0) else l[::-1] for i, l in enumerate(loops)]
    q = np.linspace(0, pi/2, seg+1) if b else np.zeros(1)
    rows = [(b*(1-sin(a)), -d/2+b*(1-cos(a))) for a in q]+[(b*(1-sin(a)), d/2-b*(1-cos(a))) for a in q[::-1]]
    objs = [grid([f(inset(l, i), t) for i, t in rows], mat, wrapu=True, **k) for l in loops]
    P, t = ears(inset(loops[0], b), [inset(l, b) for l in loops[1:]])
    for z, tt in ((-d/2, t[:, ::-1]), (d/2, t)):
        objs.append(Obj(f(P, z), tt, P[tt]*([-1, 1] if z < 0 else [1, 1]), np.zeros(len(tt), int), mat, **k))
    return weld(objs)


def rrect(w, h, r, n=8, cx=0, cy=0):
    return [(p.x+cx, p.y+cy) for p in rnd2([(-w/2, -h/2), (w/2, -h/2), (w/2, h/2), (-w/2, h/2)], r, True, n)]


def cyl(r, h, mat, seg=48, b=.0015, axis='z', r2=None, **k):
    """Solid cylinder centred at loc with rounded rims."""
    r2 = r if r2 is None else r2
    b = min(b, h*.45, r*.45, max(r2, 1e-4)*.45)
    o = lathe([(r-b, -h/2), (r, -h/2+b), (r2, h/2-b), (r2-b, h/2)] if b else [(r, -h/2), (r2, h/2)], mat, seg, cap0=True, cap1=True, **k)
    if b:  # rounder rim
        S['objs'].pop()
        q = [(r-b+b*sin(t), -h/2+b-b*cos(t)) for t in np.linspace(0, pi/2, 4)]+[(r2-b+b*cos(t), h/2-b+b*sin(t)) for t in np.linspace(0, pi/2, 4)]
        o = lathe(q, mat, seg, cap0=True, cap1=True, **k)
    if axis != 'z':
        M = Matrix.Rotation(pi/2, 4, 'X') if axis == 'y' else Matrix.Rotation(pi/2, 4, 'Y')
        o.V = o.V@M[:3, :3].T
    return o


def ball(r, mat, seg=32, scale=(1, 1, 1), **k):
    th = np.linspace(-pi/2, pi/2, seg//2+1)
    P = [[(max(cos(t), 1e-3)*r*cos(a)*scale[0], max(cos(t), 1e-3)*r*sin(a)*scale[1], r*sin(t)*scale[2])
          for a in np.arange(seg)*2*pi/seg-pi/2] for t in th]
    return grid(P, mat, wrapu=True, cap0=True, cap1=True, **k)


def move(o, loc=(0, 0, 0), rot=(0, 0, 0), scale=1.):
    """Transform the mesh itself, before the object's own placement."""
    o.V = (o.V*np.broadcast_to(scale, 3))@euler([math.radians(a) for a in rot])[:3, :3].T+np.asarray(loc, float)
    return o


def warp(o, f):
    o.V = np.array([f(*v) for v in o.V], float)
    return o


def perimeter(rx, ry, n):
    p = np.array([se(a, rx, ry, n) for a in np.linspace(0, 2*pi, 721)])[:, :2]
    return float(np.linalg.norm(np.diff(p, axis=0), axis=1).sum())


def back_label(w, h, title, ink, paper=None, seed=1):
    """Small print for the rear of a pack: a heading, directions, a barcode."""
    p, r = Pen(w, h, 900), random.Random(seed)
    if paper:
        p.rect(0, 0, w, h, paper, w*.05)
    p.text(title, 0, h*.40, w*.052, ink, .17).line([(-w*.40, h*.345), (w*.40, h*.345)], ink, w*.005)
    y = h*.30
    for block in (4, 5, 3):
        for k in range(block):
            x = -w*.40
            end = w*(.40 if k < block-1 else r.uniform(-.1, .2))
            while x < end-w*.02:  # words as short dashes, too small to read on the real thing too
                q = min(w*r.uniform(.03, .11), end-x)
                p.rect(x+q/2, y, q, w*.013, ink)
                x += q+w*.018
            y -= h*.030
        y -= h*.022
    p.rect(w*.17, -h*.36, w*.46, h*.17, '#ffffff', w*.01)
    x = -w*.02
    while x < w*.36:
        q = w*r.choice((.005, .005, .010, .015))
        p.rect(x+q/2, -h*.35, q, h*.125, '#16181a')
        x += q+w*r.choice((.006, .006, .011))
    p.disc(-w*.27, -h*.36, w*.075, None, ink, w*.008).text('RE', -w*.27, -h*.36, w*.05, ink, .18)
    return p.image()


def plug(loc, yaw, c='#26282b', part='body'):
    """A round two-pin plug lying on its side; the cable leaves along -X before the turn."""
    n, m = len(S['objs']), plastic(c, .42)
    tube([(-.0305, 0, 0), (-.022, 0, 0), (-.010, 0, 0), (.006, 0, 0), (.0135, 0, 0)], [.0044, .0055, .0098, .0128, .0128], m, seg=32, cr=6, flat=.80, part=part)
    for k in range(4):
        tube([(-.0285+k*.0026+.0011*q, 0, 0) for q in (0, 1)], .0060+k*.0004, m, seg=20, part=part)
    for s in (-1, 1):
        tube([(.013, s*.0072, 0), (.024, s*.0074, 0)], .0021, m, seg=14, part=part)
        tube([(.024, s*.0074, 0), (.0325, s*.0076, 0)], [.0021, .0021, .0014], metal('#c9b27a', .2), seg=14, part=part)
    place(S['objs'][n:], Matrix.Translation(loc)@Matrix.Rotation(math.radians(yaw), 4, 'Z'))


def fuzz(o, n, length, c, seed=1, width=.0005):
    """Loose loops standing off a cloth surface, so its outline is soft instead of cut with a knife."""
    a, b, c_ = (o.V[o.T[:, i]] for i in range(3))
    nn = np.cross(b-a, c_-a)
    ar = np.linalg.norm(nn, axis=1)
    r = np.random.default_rng(seed)
    i = r.choice(len(ar), n, p=ar/ar.sum())
    s, t = r.random((2, n, 1))
    s, t = np.where(s+t > 1, 1-s, s), np.where(s+t > 1, 1-t, t)
    p = a[i]*(1-s-t)+b[i]*s+c_[i]*t
    nn = nn[i]/np.maximum(ar[i], 1e-12)[:, None]
    side = np.cross(nn, r.normal(size=(n, 3)))
    side /= np.linalg.norm(side, axis=1, keepdims=True)
    # threads lean over, with the lit face outwards
    tip = p+nn*length*r.uniform(.12, .38, (n, 1))+np.cross(nn, side)*length*r.uniform(.6, 1.1, (n, 1))
    v = np.stack([p-side*width, p+side*width, tip], 1).reshape(-1, 3)
    q = Obj(v, np.arange(3*n), np.zeros((n, 3, 2)), np.zeros(n, int), plain('lint', c, 1., double=True), part=o.part)
    q.matrix_world = o.matrix_world
    q.normals = np.repeat(nn, 3, 0)
    return q


# A stroke alphabet on a 4 x 6 grid: points joined by lines, '(' starts a new stroke.
GLYPHS = {k: [[tuple(map(float, p.split(','))) for p in s.split()] for s in v.split('|')] for k, v in {
    'A': '0,0 2,6 4,0|.7,2 3.3,2', 'B': '0,0 0,6 2.6,6 3.6,5.4 3.6,3.8 2.6,3.2 0,3.2|2.6,3.2 4,2.5 4,.7 2.8,0 0,0', 'C': '4,5 3,6 1.2,6 0,4.7 0,1.3 1.2,0 3,0 4,1',
    'D': '0,0 0,6 2.2,6 4,4.5 4,1.5 2.2,0 0,0', 'E': '3.7,6 0,6 0,0 3.7,0|0,3.1 3,3.1', 'F': '3.7,6 0,6 0,0|0,3.1 3,3.1', 'G': '4,5 3,6 1.2,6 0,4.7 0,1.3 1.2,0 3,0 4,1 4,2.8 2.3,2.8',
    'H': '0,0 0,6|4,0 4,6|0,3.1 4,3.1', 'I': '0,0 0,6', 'J': '3.4,6 3.4,1.2 2.4,0 1,0 0,1.2', 'K': '0,0 0,6|4,6 0,2.6|1.4,3.8 4,0', 'L': '0,6 0,0 3.6,0', 'M': '0,0 0,6 2.2,2.4 4.4,6 4.4,0',
    'N': '0,0 0,6 4,0 4,6', 'O': '1.2,0 0,1.3 0,4.7 1.2,6 2.8,6 4,4.7 4,1.3 2.8,0 1.2,0', 'P': '0,0 0,6 2.8,6 4,5.2 4,3.6 2.8,2.8 0,2.8', 'Q': '1.2,0 0,1.3 0,4.7 1.2,6 2.8,6 4,4.7 4,1.3 2.8,0 1.2,0|2.5,1.6 4.2,-.3',
    'R': '0,0 0,6 2.8,6 4,5.2 4,3.7 2.8,2.9 0,2.9|2.3,2.9 4,0', 'S': '3.8,5.1 2.8,6 1.2,6 .1,5.1 .1,4 1.1,3.3 2.9,2.8 3.9,2 3.9,.9 2.8,0 1.2,0 0,.9', 'T': '0,6 4,6|2,6 2,0', 'U': '0,6 0,1.3 1.2,0 2.8,0 4,1.3 4,6',
    'V': '0,6 2,0 4,6', 'W': '0,6 1.2,0 2.5,4.4 3.8,0 5,6', 'X': '0,0 4,6|0,6 4,0', 'Y': '0,6 2,3 4,6|2,3 2,0', 'Z': '0,6 4,6 0,0 4,0', '0': '1.2,0 0,1.3 0,4.7 1.2,6 2.8,6 4,4.7 4,1.3 2.8,0 1.2,0',
    '1': '.6,4.8 2.2,6 2.2,0', '2': '0,4.8 1.1,6 2.9,6 4,4.9 4,3.7 0,0 4,0', '3': '0,5.2 1.1,6 2.8,6 3.8,5.2 3.8,3.9 2.8,3.2 1.6,3.2|2.8,3.2 4,2.4 4,.9 2.8,0 1.1,0 0,.8', '4': '3,0 3,6 0,1.7 4,1.7',
    '5': '3.7,6 .5,6 .2,3.4 1.4,3.9 2.8,3.8 4,2.8 4,1.2 2.8,0 1.1,0 0,.9', '6': '3.6,5.4 2.7,6 1.3,6 0,4.5 0,1.3 1.2,0 2.8,0 4,1.2 4,2.4 2.8,3.5 1.2,3.5 0,2.4', '7': '0,6 4,6 1.5,0',
    '8': '1.2,3.2 .2,3.9 .2,5.1 1.2,6 2.8,6 3.8,5.1 3.8,3.9 2.8,3.2 1.2,3.2 0,2.3 0,.9 1.2,0 2.8,0 4,.9 4,2.3 2.8,3.2', '9': '.4,.6 1.3,0 2.7,0 4,1.5 4,4.7 2.8,6 1.2,6 0,4.8 0,3.6 1.2,2.5 2.8,2.5 4,3.6',
    '-': '.6,3 3.4,3', '.': '1,0 1,.2', '+': '.4,3 3.6,3|2,1.4 2,4.6', '%': '0,0 4,6|.7,5.9 .8,5|3.2,1 3.3,.1', '/': '0,-.5 3.6,6.4', '&': '4,0 .8,4.4 .8,5.3 1.5,6 2.3,6 2.9,5.3 2.8,4.4 .3,2.3 .1,1.1 1.1,0 2.3,0 4,2.4', ' ': ''}.items()}


def _round(cx, cy, rx, ry, a0, a1, n=22, k=2.5):
    a = np.radians(np.linspace(a0, a1, n))
    return [(cx+rx*np.sign(cos(t))*abs(cos(t))**(2/k), cy+ry*np.sign(sin(t))*abs(sin(t))**(2/k)) for t in a]


GLYPHS.update({
    'O': [_round(2.1, 3, 2.1, 3, 0, 360, 48)], '0': [_round(1.9, 3, 1.9, 3, 0, 360, 48)], 'Q': [_round(2.1, 3, 2.1, 3, 0, 360, 48), [(2.6, 1.4), (4.2, -.3)]],
    'C': [_round(2.1, 3, 2.1, 3, 42, 318, 40)], 'G': [_round(2.1, 3, 2.1, 3, 42, 335, 40)+[(4.1, 2.8), (2.4, 2.8)]],
    'D': [[(0, 0), (0, 6), (1.7, 6)]+_round(1.7, 3, 2.4, 3, 88, -88, 30)+[(1.7, 0), (0, 0)]],
    'U': [[(0, 6), (0, 2)]+_round(2, 2, 2, 2, 180, 360, 26)+[(4, 6)]], 'J': [[(3, 6), (3, 1.7)]+_round(1.5, 1.7, 1.5, 1.7, 0, -165, 22)],
    'P': [[(0, 0), (0, 6), (2.2, 6)]+_round(2.2, 4.4, 1.7, 1.6, 88, -88, 24)+[(0, 2.8)]], 'R': [[(0, 0), (0, 6), (2.2, 6)]+_round(2.2, 4.45, 1.65, 1.55, 88, -88, 24)+[(0, 2.9)], [(2.2, 2.9), (4, 0)]],
    'B': [[(0, 0), (0, 6), (2, 6)]+_round(2, 4.6, 1.6, 1.4, 88, -88, 20)+[(0, 3.2)], [(2, 3.2)]+_round(2.1, 1.6, 1.9, 1.6, 88, -88, 20)+[(0, 0)]],
    'S': [_round(1.95, 4.5, 1.75, 1.5, 32, 262, 26, 2.2)+_round(2, 1.55, 1.9, 1.55, 78, -148, 26, 2.2)],
    '2': [_round(1.9, 4.3, 1.8, 1.7, 165, -28, 24, 2.2)+[(0, 0), (3.9, 0)]], '3': [_round(1.8, 4.6, 1.65, 1.4, 150, -85, 22, 2.2)+[(1.4, 3.2)], [(1.9, 3.2)]+_round(1.9, 1.6, 1.95, 1.6, 85, -155, 24, 2.2)],
    '5': [[(3.5, 6), (.6, 6), (.35, 3.2)]+_round(1.9, 1.95, 1.95, 1.95, 128, -150, 28, 2.2)], '6': [_round(1.95, 1.9, 1.9, 1.9, 0, 360, 36, 2.2), _round(3.6, 2, 3.55, 4, 180, 98, 18, 2.)],
    '9': [_round(1.95, 4.1, 1.9, 1.9, 0, 360, 36, 2.2), _round(.3, 4, 3.55, 4, 0, -82, 18, 2.)], '8': [_round(1.95, 4.55, 1.6, 1.45, 0, 360, 30, 2.2), _round(1.95, 1.6, 1.9, 1.55, 0, 360, 30, 2.2)]})


class Pen:
    """Paint labels in metres: origin at the centre, y up."""

    def __init__(s, w, h, px=1200, bg=None):
        s.k, s.w, s.h = px/w, w, h
        s.im = Image.new('RGBA', (px, int(h*px/w)), bg or (0, 0, 0, 0))
        s.d = ImageDraw.Draw(s.im)

    def p(s, x, y):
        return (x+s.w/2)*s.k, (s.h/2-y)*s.k

    def text(s, t, x, y, size, fill, weight=.165, track=.32, align='c'):
        """Cap height is size. weight is the stroke width as a share of it."""
        u, w = size/6, max(1, size*weight*s.k)
        adv = [(max([p[0] for q in GLYPHS[c] for p in q] or [1.6])+6*track*.62)*u for c in t.upper()]
        x -= {'c': (sum(adv)-6*track*.62*u)/2, 'l': 0, 'r': sum(adv)-6*track*.62*u}[align]
        for c, a in zip(t.upper(), adv):
            for q in GLYPHS[c]:
                if q:
                    pts = q if len(q) > 12 else catmull_corner(q)
                    pts = [s.p(x+px*u, y-size/2+py*u) for px, py in pts]
                    s.d.line(pts, fill=fill, width=int(w), joint='curve')
                    for a_ in (pts[0], pts[-1]):
                        s.d.ellipse((a_[0]-w/2, a_[1]-w/2, a_[0]+w/2, a_[1]+w/2), fill=fill)
            x += a
        return s

    def rect(s, x, y, w, h, fill, r=0., line=None, width=.0004):
        a, b = s.p(x-w/2, y+h/2), s.p(x+w/2, y-h/2)
        s.d.rounded_rectangle((*a, *b), r*s.k, fill=fill, outline=line, width=max(1, int(width*s.k)))
        return s

    def disc(s, x, y, r, fill=None, line=None, width=.0004):
        a, b = s.p(x-r, y+r), s.p(x+r, y-r)
        s.d.ellipse((*a, *b), fill=fill, outline=line, width=max(1, int(width*s.k)))
        return s

    def poly(s, pts, fill):
        s.d.polygon([s.p(*p) for p in pts], fill=fill)
        return s

    def line(s, pts, fill, width=.0005):
        s.d.line([s.p(*p) for p in pts], fill=fill, width=max(1, int(width*s.k)), joint='curve')
        return s

    def image(s):
        return np.asarray(s.im, 'f')/255


def catmull_corner(q):
    """Soften the obtuse corners of a glyph stroke and keep its sharp ones."""
    if len(q) < 3:
        return q
    out = [q[0]]
    for a, b, c in zip(q, q[1:], q[2:]):
        u, v = np.subtract(a, b), np.subtract(c, b)
        lu, lv = np.linalg.norm(u), np.linalg.norm(v)
        if np.dot(u, v)/(lu*lv) > -.35:
            out.append(b)
        else:
            t = min(lu, lv)*.45
            p, r = np.add(b, u/lu*t), np.add(b, v/lv*t)
            out += [tuple((1-f)**2*p+2*f*(1-f)*np.array(b)+f*f*r) for f in np.linspace(0, 1, 6)]
    return out+[q[-1]]


def seven(s, h, mat, loc, up='z', **k):
    """Seven-segment figures lying on a surface that faces up ('z') or forward ('y')."""
    on = {'0': 'abcdef', '1': 'bc', '2': 'abged', '3': 'abgcd', '4': 'fgbc', '5': 'afgcd', '6': 'afgedc', '7': 'abc', '8': 'abcdefg', '9': 'abcdfg'}
    w, t = h*.5, h*.11
    x = -len(s.replace('.', '').replace(':', ''))*w*.75+w*.25
    for c in s:
        segs = []
        if c in '.:':
            segs = [(x-w*.62, y, t, t) for y in ((-h/2+t/2,) if c == '.' else (-h*.2, h*.2))]
        else:
            for q in on[c]:
                segs.append({'a': (x, h/2-t/2, w-2.6*t+t, t), 'g': (x, 0, w-1.6*t, t), 'd': (x, -h/2+t/2, w-1.6*t, t), 'b': (x+w/2-t/2, h/4, t, h/2-1.4*t), 'c': (x+w/2-t/2, -h/4, t, h/2-1.4*t),
                             'f': (x-w/2+t/2, h/4, t, h/2-1.4*t), 'e': (x-w/2+t/2, -h/4, t, h/2-1.4*t)}[q])
            x += w*1.5
        for a, b, ww, hh in segs:
            e = min(ww, hh)*.4
            pts = [(a-ww/2+e, b-hh/2), (a+ww/2-e, b-hh/2), (a+ww/2, b-hh/2+e), (a+ww/2, b+hh/2-e), (a+ww/2-e, b+hh/2), (a-ww/2+e, b+hh/2), (a-ww/2, b+hh/2-e), (a-ww/2, b-hh/2+e)]
            prism(pts, .0002, mat, b=0, axis=up, loc=loc, **k)


# ---------------------------------------------------------------- materials
def lin(c):
    if isinstance(c, str):
        c = [int(c.lstrip('#')[i:i+2], 16)/255 for i in (0, 2, 4)]
        c = [x/12.92 if x <= .04045 else ((x+.055)/1.055)**2.4 for x in c]
    return tuple(c[:3])


class Ctx:
    """The texels one material covers."""

    def __init__(s, P, N, UV, ao):
        s.P, s.N, s.UV, s.ao, s.memo = P, N, UV, ao, {}

    def shift(s, P, N, UV):
        """The same texels looked at a quarter step aside."""
        return Ctx(P.astype('f'), N.astype('f'), UV.astype('f'), s.ao)

    def __call__(s, node):
        if not callable(node):
            return np.asarray(node, 'f')
        if id(node) not in s.memo:
            s.memo[id(node)] = np.asarray(node(s), 'f')
        return s.memo[id(node)]


class Mat:
    """Builds a surface. Every method returns a node: a function of the texels, or a plain number or colour."""

    def __init__(s, name):
        s.name, s.baked = name, False

    def math(s, op, a, b=0., c=0.):
        f = {'ADD': lambda x, y: x+y, 'SUBTRACT': lambda x, y: x-y, 'MULTIPLY': lambda x, y: x*y, 'DIVIDE': lambda x, y: x/y, 'MAXIMUM': np.maximum, 'MINIMUM': np.minimum,
             'LESS_THAN': lambda x, y: (x < y).astype('f'), 'GREATER_THAN': lambda x, y: (x > y).astype('f'), 'ABSOLUTE': lambda x, y: abs(x), 'SINE': lambda x, y: np.sin(x),
             'POWER': lambda x, y: np.maximum(x, 0)**y, 'FRACT': lambda x, y: x-np.floor(x)}[op]
        return lambda t: f(t(a), t(b))

    def fn(s, f, *a):
        """Any array function of other nodes."""
        return lambda t: f(*(t(x) for x in a))

    def mix(s, f, a, b, mode='MIX'):
        def g(t):
            k, x, y = t(f), t(a), t(b)
            k = k[:, None] if k.ndim == 1 else k
            x, y = (z[:, None] if z.ndim == 1 and z.shape != (3,) else z for z in (x, y))
            return x+(y-x)*np.clip(k, 0, 1) if mode == 'MIX' else x*(1-k+k*y)
        return g

    def rng(s, v, a, b, c=0., d=1.):
        def g(t):
            x = np.clip((t(v)-a)/(b-a), 0, 1)
            return c+(d-c)*x*x*(3-2*x)
        return g

    def noise(s, period, detail=3., stretch=(1, 1, 1), rough=.5, uv=False):
        def g(t):
            p = np.concatenate([t.UV, np.zeros((len(t.UV), 1), 'f')], 1) if uv else t.P
            o = np.empty(len(p), 'f')
            K.fbm(len(p), fp(p), cf(period), fp(np.array(stretch, 'f')), cf(detail), cf(rough), cf(period*137 % 7), fp(o))
            return np.clip(.5+(o-.5)*1.5, 0, 1)
        return g

    def voro(s, period, kind='F1', stretch=(1, 1, 1), uv=False):
        def g(t):
            p = np.concatenate([t.UV, np.zeros((len(t.UV), 1), 'f')], 1) if uv else t.P
            o = np.empty(len(p), 'f')
            K.voro(len(p), fp(p), cf(period), fp(np.array(stretch, 'f')), {'F1': 0, 'DISTANCE_TO_EDGE': 1, 'CELL': 2}[kind], fp(o))
            return o
        return g

    def ao(s, dist):
        return lambda t: t.ao(dist)

    def u(s, axis):
        return lambda t: t.UV[:, axis]

    def facing(s, d):
        d = np.array(d, 'f')
        return lambda t: t.N@d

    def img(s, a, u, v, w, h):
        """Label picture (floats, RGBA) centred on src point (u, v). Returns colour and mask nodes."""
        def look(t):
            H, W = a.shape[:2]
            x, y = ((t.UV[:, 0]-u)/w+.5)*W-.5, (.5-(t.UV[:, 1]-v)/h)*H-.5
            i, j = np.floor(x).astype(int), np.floor(y).astype(int)
            fx, fy = (x-i)[:, None], (y-j)[:, None]
            r = 0
            for di, dj, k in ((0, 0, (1-fx)*(1-fy)), (1, 0, fx*(1-fy)), (0, 1, (1-fx)*fy), (1, 1, fx*fy)):
                r = r+a[np.clip(j+dj, 0, H-1), np.clip(i+di, 0, W-1)]*k
            r = np.array(r, 'f')
            r[(x < -.5) | (x > W-.5) | (y < -.5) | (y > H-.5), 3] = 0
            return r
        return (lambda t: np.where(t(look)[:, :3] <= .04045, t(look)[:, :3]/12.92, ((t(look)[:, :3]+.055)/1.055)**2.4)), (lambda t: t(look)[:, 3])

    def bump(s, *layers):
        """layers: (height node, depth in metres)."""
        return layers

    def out(s, color, rough, metal=0., normal=(), decals=(), grime=.25, gdist=.03, gcol=(.22, .19, .15), dust=0.):
        gr = s.rng(s.math('ADD', s.ao(gdist), s.math('MULTIPLY', s.noise(.02, 5), .35)), .35, .95, 1, 0)
        gr = s.math('MULTIPLY', gr, grime)
        color = s.mix(gr, color, s.mix(1., color, gcol, 'MULTIPLY'))
        rough = s.math('ADD', rough, s.math('MULTIPLY', gr, .35))
        if dust:
            d = s.math('MULTIPLY', s.rng(s.facing((0, 0, 1)), .3, 1), s.rng(s.noise(.05, 6), .3, .75, .15*dust, dust))
            color, rough = s.mix(d, color, (.45, .42, .38)), s.math('ADD', rough, s.math('MULTIPLY', d, .5))
        for pic, u, v, w, h, *o in decals:
            o = o[0] if o else {}
            c, a = s.img(pic, u, v, w, h)
            if 'face' in o:
                a = s.math('MULTIPLY', a, s.math('GREATER_THAN', s.facing(o['face']), .6))
            color = s.mix(a, color, c)
            rough = s.fn(lambda r, m, q: r*(1-m)+m*q, rough, a, o.get('rough', .3))
            if o.get('metal') is not None:
                metal = s.fn(lambda r, m, q: r*(1-m)+m*q, metal, a, o['metal'])
        s.color, s.rough, s.metal, s.height, s.baked = color, rough, metal, normal or (), True
        return s


def memo(f):
    def g(*a, **k):
        key = (f.__name__, str(a), str(sorted((i, id(v) if i == 'decals' else v) for i, v in k.items())))
        if key not in S['mats']:
            S['mats'][key] = f(*a, **k)
        return S['mats'][key]
    return g


@memo
def ceramic(c='#f1f0ec', scale=0., **k):
    m = Mat('ceramic')
    n = m.noise(.25, 4)
    col = m.mix(n, lin(c), tuple(x*.95 for x in lin(c)))
    rough = m.rng(m.noise(.06, 6), .35, .75, .05, .13)
    if scale:  # limescale runs and rings
        r = m.math('MULTIPLY', m.rng(m.noise(.02, 6, (1, 1, .12)), .52, .72), scale)
        col, rough = m.mix(r, col, (.62, .55, .42)), m.math('ADD', rough, m.math('MULTIPLY', r, .4))
    return m.out(col, rough, normal=m.bump((m.noise(.035, 2), .0004)), **{'grime': .3, 'gdist': .02, **k})


@memo
def metal(c='#d8d9da', rough=.06, spots=.5, brush=None, **k):
    """Chrome by default. brush=(x, y, z) stretches fine lines across those axes for brushed steel."""
    m = Mat('metal')
    sm = m.rng(m.noise(.03, 6), .4, .8, 0, .1*spots)
    sp = m.math('MULTIPLY', m.rng(m.voro(.006), .12, .2, 1, 0), m.rng(m.noise(.05, 3), .5, .65, 0, .22*spots))
    r = m.math('ADD', rough, m.math('ADD', sm, sp))
    nl = [(m.noise(.05, 2), .00012)] if rough > .1 else []  # a mirror finish shows every step of a normal map
    col = lin(c)
    if brush:
        h = m.noise(.0011, 3, brush)
        nl.append((h, .00005))
        r = m.math('ADD', r, m.math('MULTIPLY', h, .16))
        col = m.mix(h, tuple(x*.86 for x in col), col)
    return m.out(col, r, 1., m.bump(*nl), **{'grime': .35, 'gdist': .008, 'gcol': (.3, .27, .23), **k})


@memo
def plastic(c, rough=.32, grain=0., grainp=.0012, seam=False, **k):
    m = Mat('plastic')
    base = lin(c)
    col = m.mix(m.noise(.08, 5), tuple(x*.93 for x in base), tuple(min(1, x*1.04) for x in base))
    # hairline scuffs
    sc = m.math('MULTIPLY', m.rng(m.noise(.0016, 2, (1, .05, 1)), .66, .74), m.rng(m.noise(.05, 3), .5, .65, 0, .2))
    r = m.math('ADD', m.rng(m.noise(.03, 6), .3, .8, rough*.85, rough*1.25), sc)
    nl = [(m.noise(.03, 2), .00008)]
    if grain:
        nl.append((m.noise(grainp, 2), grain))
    if seam:  # the fine ridge where two mould halves met, on the plane y = 0
        nl.append((lambda t: np.exp(-(t.P[:, 1]/.00035)**2).astype('f'), .00016))
    return m.out(col, r, normal=m.bump(*nl), **{'grime': .3, 'gdist': .012, **k})


@memo
def enamel(c='#eef0f1', rough=.2, peel=.00005, **k):
    """Sprayed appliance paint with faint orange peel."""
    m = Mat('enamel')
    base = lin(c)
    col = m.mix(m.noise(.2, 5), tuple(x*.965 for x in base), base)
    r = m.rng(m.noise(.05, 6), .3, .8, rough*.85, rough*1.4)
    return m.out(col, r, normal=m.bump((m.noise(.0022, 2), peel)), **{'grime': .35, 'gdist': .02, **k})


@memo
def rubber(c='#26272a', rough=.62, **k):
    m = Mat('rubber')
    b = lin(c)
    col = m.mix(m.noise(.03, 6), tuple(x*.8 for x in b), tuple(min(1, x*1.25+.006) for x in b))
    return m.out(col, m.rng(m.noise(.02, 5), .3, .7, rough*.85, min(1, rough*1.2)), normal=m.bump((m.noise(.0015, 3), .0001)), **{'grime': .3, 'dust': .12, **k})


@memo
def fabric(kind, c, zoom=1., band=None, stripe=None, rough=.96):
    """Cloth from a small seamless picture of real threads (cloth.py), so it stays sharp at any distance.
    band=((v, ...), half width) weaves a flat border; stripe=(axis, period, share, colour)."""
    m = Mat(kind.replace('_', '-'))
    m.cloth, m.zoom, m.split = kind, zoom, []
    m.gltf = dict(color=lin(c), rough=rough, metal=0., alpha=1., trans=0., ior=1.5, emit=None, double=False)
    if stripe:
        axis, per, share, c2 = stripe
        m.split.append((lambda q: (q[:, axis]/per) % 1 < share, fabric(kind, c2, zoom)))
    if band:
        m.split.append((lambda q: np.min([abs(q[:, 1]-v) for v in band[0]], 0) < band[1], fabric('rib', c, rough=.8)))
    return m


WOODS = {'oak': ('#92693f', '#b8925f', '#c9a672', .0075), 'walnut': ('#3a2417', '#5f3f29', '#7c573b', .008), 'bamboo': ('#b08a56', '#cdab78', '#dcc096', .004),
         'wicker': ('#8d6e48', '#b3966c', '#cbb18a', .004), 'pine': ('#bd8a4e', '#dcb47e', '#e8c99a', .010), 'beech': ('#b9905f', '#d3b088', '#dfc19c', .008)}


@memo
def wood(kind='oak', tint=None, zoom=1., rot=0, rough=.45, depth=.00012, arch=1., **k):
    """Flat-sawn grain along v (or u with rot=90): the board cuts the growth cylinders at a slight slant, which draws the long arches.
    A small arch gives the straight grain of dowels and handles."""
    m = Mat('wood')
    dark, mid, light, ring = WOODS[kind]
    a, l = (0, 1) if not rot else (1, 0)

    def st(q):
        return (1, q, 1) if not rot else (q, 1, 1)
    bend, wob, fine = m.noise(.22*zoom, 2, st(.12), uv=True), m.noise(.03*zoom, 3, st(.08), uv=True), m.noise(.0035*zoom, 2, st(.02), uv=True)

    def growth(u, v, b, w, f):
        u, v = u/zoom, v/zoom
        depth_ = .018+arch*(.055*abs(v+.23)+.03*(b-.5))
        r = np.sqrt((u-.017+.05*arch*(b-.5))**2+depth_**2)+.0022*(w-.5)+.0004*(f-.5)
        q = r/ring
        return (q+.18*np.sin(q*1.7)+.12*np.sin(q*4.3)) % 1  # uneven years
    year = m.fn(growth, m.u(a), m.u(l), bend, wob, fine)
    late = m.fn(lambda r: np.where(r < .82, (r/.82)**3, 1-(r-.82)/.18), year)
    fib, streak = m.noise(.0007*zoom, 3, st(.010), uv=True), m.noise(.004*zoom, 3, st(.015), uv=True)
    pore, drift = m.noise(.00042*zoom, 2, st(.018), uv=True), m.noise(.12, 3, st(.12), uv=True)
    share = {'oak': .5, 'walnut': .5, 'pine': .75, 'beech': .22, 'bamboo': .15, 'wicker': .2}[kind]
    col = m.mix(m.fn(lambda d, s_: np.clip(.25+.5*d+.5*(s_-.5), 0, 1), drift, streak), lin(mid), lin(light))
    col = m.mix(m.fn(lambda e: e*share, late), col, lin(dark))
    col = m.mix(m.fn(lambda f: .34*np.clip(f-.35, 0, 1), fib), col, lin(dark))
    ringy = {'oak': (.60, .75), 'walnut': (.62, .6), 'beech': (.70, .35), 'pine': (.74, .2), 'bamboo': (.60, .45), 'wicker': (.62, .3)}[kind]
    p = m.fn(lambda q, e: np.clip((q-ringy[0])/.10, 0, 1)*ringy[1]*(.45+.55*np.clip(1-abs(e-.12)/.3, 0, 1)), pore, year)
    col = m.mix(m.fn(lambda q: .55*q, p), col, tuple(x*.5 for x in lin(dark)))
    if tint:
        col = m.mix(1., col, lin(tint), 'MULTIPLY')
    r = m.fn(lambda f, q, d: rough*(.85+.3*f+.35*q+.1*d), fib, p, drift)
    return m.out(col, r, normal=m.bump((m.fn(lambda f, q: .35*f-q, fib, p), depth)), **{'grime': .4, 'gdist': .015, **k})


def plain(name, c, rough=.2, metal=0., alpha=1., trans=0., ior=1.45, emit=None, double=False):
    """A flat, unbaked material: glass, mirrors, liquid, loose threads and lights."""
    key = ('plain', name, str(c), rough, metal, alpha, trans, str(emit), double)
    if key not in S['mats']:
        m = S['mats'][key] = Mat(name)
        m.gltf = dict(color=lin(c), rough=rough, metal=metal, alpha=alpha, trans=trans, ior=ior, emit=lin(emit) if emit else None, double=double)
    return S['mats'][key]


def glass(c='#f2f7f5', rough=.0, **k):
    return plain('glass', c, rough, trans=1., **k)


# ---------------------------------------------------------------- finish
def corner_normals(V, T, angle):
    """Area-weighted normals that stay sharp where faces meet at more than angle."""
    fn = np.cross(V[T[:, 1]]-V[T[:, 0]], V[T[:, 2]]-V[T[:, 0]])
    ar = np.linalg.norm(fn, axis=1)
    u = fn/np.maximum(ar, 1e-20)[:, None]
    c = T.ravel()
    order = np.argsort(c, kind='stable')
    cnt = np.bincount(c, minlength=len(V))
    start = np.cumsum(cnt)-cnt
    n = cnt[c]
    a = np.repeat(np.arange(len(c)), n)
    off = np.arange(len(a))-np.repeat(np.cumsum(n)-n, n)
    b = order[np.repeat(start[c], n)+off]
    fa, fb = a//3, b//3
    ok = (u[fa]*u[fb]).sum(1) > math.cos(math.radians(angle))
    out = np.stack([np.bincount(a[ok], fn[fb[ok], i], len(c)) for i in range(3)], 1)
    l = np.linalg.norm(out, axis=1, keepdims=True)
    return np.where(l > 1e-20, out/np.maximum(l, 1e-20), np.repeat(u, 3, 0))


def pack(w, h, pad):
    """Skyline packing into the unit square, the largest scale that fits. Returns scale and corners in texels."""
    n = len(w)
    order = np.argsort(-h, kind='stable')

    def attempt(s, px):
        W, H = np.ceil(w*s)+2*pad, np.ceil(h*s)+2*pad
        if W.max() > px or H.max() > px or (W*H).sum() > px*px:
            return None
        sky = [(0, 0, px)]  # x, y, width
        X = np.empty((n, 2))
        for i in order:
            best = None
            for k in range(len(sky)):
                x = sky[k][0]
                if x+W[i] > px:
                    break
                y, r, j = 0, W[i], k
                while r > 0:
                    y = max(y, sky[j][1])
                    r -= sky[j][2]
                    j += 1
                if y+H[i] <= px and (best is None or y < best[0]):
                    best = (y, x, k)
                    if y == 0:
                        break
            if best is None:
                return None
            y, x, k = best
            X[i] = x+pad, y+pad
            new = [(x, y+H[i], W[i])]
            end, out = x+W[i], sky[:k]
            for q in sky[k:]:
                if q[0]+q[2] <= end:
                    continue
                if q[0] < end:
                    q = (end, q[1], q[0]+q[2]-end)
                new.append(q)
            if out and out[-1][1] == new[0][1]:
                new[0] = (out[-1][0], new[0][1], out[-1][2]+new[0][2])
                out.pop()
            sky = out+new
        return X
    return attempt


def layout(px, objs, info, pad=2):
    """Cut long charts, share the charts of repeated parts, and place everything in the atlas."""
    boxes, shared = [], {}
    area = 0
    for o in objs:
        for c in range(int(o.C.max())+1):
            q = o.UV[o.C == c]
            if len(q):
                area += np.prod((q.max((0, 1))-q.min((0, 1)))*o.dens)*(0 if o.inst and (o.inst in shared) else 1)
        if o.inst:
            shared[o.inst] = 1
    side = math.sqrt(max(area, 1e-9))*.8
    shared, no = {}, 0
    o_chart = []
    for o in objs:
        mine = np.empty(len(o.T), int)
        if o.inst in shared and o.inst:
            o_chart.append(shared[o.inst])
            continue
        for c in range(int(o.C.max())+1):
            sel = np.nonzero(o.C == c)[0]
            if not len(sel):
                continue
            q = o.UV[sel]*o.dens
            lo, hi = q.min((0, 1)), q.max((0, 1))
            ax = int(np.argmax(hi-lo))
            k = max(1, math.ceil((hi-lo)[ax]/side))
            bins = np.minimum(((q[..., ax].mean(1)-lo[ax])/max((hi-lo)[ax], 1e-12)*k).astype(int), k-1)
            for b in range(k):
                s = sel[bins == b]
                if len(s):
                    z = o.UV[s]*o.dens
                    boxes.append((*z.min((0, 1)), *z.max((0, 1))))
                    mine[s] = no
                    no += 1
        o_chart.append(mine)
        if o.inst:
            shared[o.inst] = mine
    B = np.array(boxes)
    w, h = B[:, 2]-B[:, 0], B[:, 3]-B[:, 1]
    turn = h > w
    W, H = np.where(turn, h, w), np.where(turn, w, h)
    attempt = pack(W, H, pad)
    lo, hi = 0, px/side*1.6
    best = None
    for _ in range(11):
        s = (lo+hi)/2
        X = attempt(s, px)
        if X is None:
            hi = s
        else:
            lo, best = s, (s, X)
    if best is None:
        raise SystemExit(f'{S["name"]}: {len(B)} charts do not fit')
    s, X = best
    out = []
    for o, c in zip(objs, o_chart):
        q = o.UV*o.dens-B[c][:, None, :2]
        t = turn[c][:, None]
        # a turned chart is rotated, not mirrored
        x, y = np.where(t, q[..., 1], q[..., 0]), np.where(t, w[c][:, None]-q[..., 0], q[..., 1])
        out.append((np.stack([x*s+X[c][:, None, 0], y*s+X[c][:, None, 1]], 2)/px, c))
    return out, s


def jpeg(im, q, full=False):
    b = io.BytesIO()
    im.save(b, 'JPEG', quality=q, subsampling=0 if full else 2, optimize=True)
    return b.getvalue()


def atlas_bake(px, objs, geo, everything):
    uvs, scale = layout(px, objs, None)
    seen, use = set(), []
    for o in objs:
        use.append(not (o.inst and o.inst in seen))
        seen.add(o.inst)
    mats = list({id(o.mat): o.mat for o in objs}.values())
    T_uv, T_at, T_id = [], [], []
    for o, (P, N), (uv, c), u in zip(objs, geo, uvs, use):
        if u:
            T_uv.append(uv)
            T_at.append(np.concatenate([P, N.reshape(-1, 3, 3), o.UV, np.full((*uv.shape[:2], 1), mats.index(o.mat))], 2))
            T_id.append(c)
    T_uv, T_at, T_id = np.concatenate(T_uv).astype('f'), np.concatenate(T_at).astype('f'), np.concatenate(T_id).astype('i')
    tex, ids = np.zeros((px*px, 9), 'f'), np.full(px*px, -1, 'i')
    K.raster(px, len(T_uv), fp(T_uv), fp(T_at), 9, fp(T_id), fp(tex), fp(ids))
    on = ids >= 0
    st = max(1, px//512)
    yy, xx = np.mgrid[0:px, 0:px]
    lat = np.nonzero(on & (yy.ravel() % st == 0) & (xx.ravel() % st == 0))[0]
    cache = {}

    def ao(dist, rays=40):
        if dist not in cache:
            a, p, n, o = np.zeros(px*px, 'f'), tex[lat, :3].copy(), tex[lat, 3:6].copy(), np.empty(len(lat), 'f')
            K.occlude(len(lat), fp(p), fp(n), cf(dist), rays, fp(o))
            a[lat] = o
            K.spread(px, st, fp(ids), fp(a))
            miss = np.nonzero(on & (a < 0))[0]
            if len(miss):
                p, n, o = tex[miss, :3].copy(), tex[miss, 3:6].copy(), np.empty(len(miss), 'f')
                K.occlude(len(miss), fp(p), fp(n), cf(dist), 24, fp(o))
                a[miss] = o
            cache[dist] = a
        return cache[dist]
    col, orm, H = np.zeros((px*px, 3), 'f'), np.zeros((px*px, 3), 'f'), np.zeros(px*px, 'f')
    mid = np.rint(tex[:, 8]).astype(int)

    def step(ax):
        a, I_, Q = np.zeros((px, px, 8), 'f'), ids.reshape(px, px), tex[:, :8].reshape(px, px, 8)
        for q in (1, -1):
            same = (np.roll(I_, -q, ax) == I_) & (I_ >= 0)
            d = (np.roll(Q, -q, ax)-Q)*q
            a = np.where(same[..., None], d, a)
        return a.reshape(-1, 8)
    stepx, stepy = step(1), step(0)
    orm[:, 0] = ao(S.get('aodist', .15))
    for i, m in enumerate(mats):
        w = np.nonzero(on & (mid == i))[0]
        if not len(w):
            continue
        n = tex[w, 3:6]
        t = Ctx(tex[w, :3].copy(), n/np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-9), tex[w, 6:8].copy(), lambda d: ao(d)[w])
        orm[w, 1], orm[w, 2] = t(m.rough), t(m.metal)
        # four samples inside every texel keep patterned edges smooth
        spots = [(0, 0)] if m.name in ('ceramic', 'metal', 'plastic', 'enamel', 'rubber') else [(-.25, -.12), (.12, -.25), (.25, .12), (-.12, .25)]
        for du, dv in spots:
            q = tex[w, :8]+du*stepx[w]+dv*stepy[w]
            nn = q[:, 3:6]/np.maximum(np.linalg.norm(q[:, 3:6], axis=1, keepdims=True), 1e-9)
            col[w] += t.shift(q[:, :3], nn, q[:, 6:8])(m.color)/len(spots)
        for h, d in m.height:
            H[w] += t(h)*d
    # slope of the height field between neighbouring texels of one chart, in real metres
    I, P, Z = ids.reshape(px, px), tex[:, :3].reshape(px, px, 3), H.reshape(px, px)

    def slope(ax):
        a, b = np.roll(I, -1, ax) == I, np.roll(I, 1, ax) == I
        pa, pb = np.where(a[..., None], np.roll(P, -1, ax), P), np.where(b[..., None], np.roll(P, 1, ax), P)
        d = np.linalg.norm(pa-pb, axis=2)
        return np.where(d > 1e-7, (np.where(a, np.roll(Z, -1, ax), Z)-np.where(b, np.roll(Z, 1, ax), Z))/np.maximum(d, 1e-7), 0)
    n = np.stack([-slope(1), slope(0), np.ones((px, px), 'f')], 2)  # rows run down the picture and v runs up
    n[..., 1] *= -1
    n /= np.linalg.norm(n, axis=2, keepdims=True)
    nrm = (n*.5+.5).reshape(-1, 3)
    from scipy.ndimage import distance_transform_edt
    d, near = distance_transform_edt(~on.reshape(px, px), return_indices=True)
    fill = np.where((d < 9).ravel(), near[0].ravel()*px+near[1].ravel(), -1)
    pics = {}
    for k, a, blank in (('color', np.where(col <= .0031308, col*12.92, 1.055*np.maximum(col, 1e-9)**(1/2.4)-.055), .5), ('orm', orm, .5), ('normal', nrm, (.5, .5, 1))):
        a = np.where(fill[:, None] >= 0, a[fill], np.array(blank, 'f')).reshape(px, px, 3)
        # texture rows were counted from the bottom (v up); pictures start at the top
        im = Image.fromarray((np.clip(a[::-1], 0, 1)*255+.5).astype('uint8'))
        if k == 'orm':
            im = im.resize((px//2, px//2), Image.LANCZOS)
        pics[k] = jpeg(im, 88, k == 'normal')
        if k == 'normal' and len(pics[k]) > 700_000:  # dense weave: half size keeps the look at a quarter of the bytes
            pics[k] = jpeg(im.resize((px//2, px//2), Image.LANCZOS), 82, True)
        elif k == 'color' and len(pics[k]) > 900_000:
            pics[k] = jpeg(im, 76)
        (TMP/S['name']).mkdir(exist_ok=True)
        (TMP/S['name']/f'{k}.jpg').write_bytes(pics[k])
    return [u for u, _ in uvs], pics


def finish(path, title, tags, px=2048, ground=True, record=True):
    """Bake every surface into one atlas, write the GLB and return its index entry."""
    path = Path(path)
    for o in list(S['objs']):  # borders and stripes of a cloth become their own faces
        if getattr(o.mat, 'split', ()):
            o.normals = corner_normals(o.V, o.T, o.angle)
        for test, m in getattr(o.mat, 'split', ()):
            on = test(o.UV.mean(1))
            if on.any() and not on.all():
                q = copy.copy(o)
                q.T, q.UV, q.C, q.mat, q.normals = o.T[on], o.UV[on], o.C[on], m, o.normals.reshape(-1, 3, 3)[on]
                S['objs'].append(q)
                o.T, o.UV, o.C, o.normals = o.T[~on], o.UV[~on], o.C[~on], o.normals.reshape(-1, 3, 3)[~on]
    objs, geo = S['objs'], []
    for o in objs:
        M = o.matrix_world
        V = o.V@M[:3, :3].T+M[:3, 3]
        keep = np.linalg.norm(np.cross(V[o.T[:, 1]]-V[o.T[:, 0]], V[o.T[:, 2]]-V[o.T[:, 0]]), axis=1) > 1e-13
        o.T, o.UV, o.C = o.T[keep], o.UV[keep], o.C[keep]
        if hasattr(o, 'normals'):
            n = (o.normals.reshape(-1, 3, 3)[keep]@M[:3, :3].T).reshape(-1, 3)
        else:
            n = corner_normals(V, o.T, o.angle)
        geo.append([V[o.T], n])
    lo = np.min([g[0].min((0, 1)) for g in geo if len(g[0])], 0)
    hi = np.max([g[0].max((0, 1)) for g in geo if len(g[0])], 0)
    off = np.array([-(lo[0]+hi[0])/2, -(lo[1]+hi[1])/2, -lo[2]]) if ground else np.zeros(3)
    for g in geo:
        g[0] = g[0]+off
    tris = np.concatenate([g[0] for g, o in zip(geo, objs) if o.mat.name != 'lint']).astype('f')
    K.scene(len(tris), fp(tris))
    bi = [i for i, o in enumerate(objs) if o.mat.baked]
    uvs, pics = atlas_bake(px, [objs[i] for i in bi], [geo[i] for i in bi], geo) if bi else ([], {})
    uv_of = dict(zip(bi, uvs))
    J = dict(asset=dict(version='2.0', generator='lexi-assets forge'), scene=0, scenes=[dict(nodes=[0])], nodes=[dict(name=S['name'], children=[])], meshes=[], materials=[], accessors=[], bufferViews=[], buffers=[])
    blob = bytearray()

    def view(b, target=None):
        while len(blob) % 4:
            blob.append(0)
        J['bufferViews'].append(dict(buffer=0, byteOffset=len(blob), byteLength=len(b), **({'target': target} if target else {})))
        blob.extend(b)
        return len(J['bufferViews'])-1

    def acc(a, kind, comp, target, mm=False):
        d = dict(bufferView=view(a.tobytes(), target), componentType=comp, count=len(a), type=kind)
        if mm:
            d.update(min=[float(x) for x in a.min(0)], max=[float(x) for x in a.max(0)])
        J['accessors'].append(d)
        return len(J['accessors'])-1
    if pics:
        J['samplers'] = [dict(magFilter=9729, minFilter=9987)]
        J['images'] = [dict(name=f'{S["name"]}-{k}', mimeType='image/jpeg', bufferView=view(pics[k])) for k in ('color', 'orm', 'normal')]
        J['textures'] = [dict(sampler=0, source=i) for i in range(3)]
        J['materials'].append(dict(name=S['name'], pbrMetallicRoughness=dict(baseColorTexture=dict(index=0), metallicRoughnessTexture=dict(index=1)), normalTexture=dict(index=2), occlusionTexture=dict(index=1)))
    plains, ext, cloths = {}, set(), {}

    def material(m):
        if m.baked:
            return 0
        if id(m) not in plains:
            g = m.gltf
            d = dict(name=m.name, pbrMetallicRoughness=dict(baseColorFactor=[round(x, 5) for x in g['color']]+[g['alpha']], roughnessFactor=g['rough'], metallicFactor=g['metal']))
            if hasattr(m, 'cloth'):
                if m.cloth not in cloths:
                    import cloth
                    c, nm, size = cloth.KINDS[m.cloth]()
                    for k, a, full in (('color', np.repeat(c[..., None], 3, 2), False), ('normal', nm, True)):
                        im = Image.fromarray((np.clip(a[::-1], 0, 1)*255+.5).astype('uint8'))
                        J.setdefault('images', []).append(dict(name=f'{m.cloth}-{k}', mimeType='image/jpeg', bufferView=view(jpeg(im, 84, full))))
                        J.setdefault('samplers', [dict(magFilter=9729, minFilter=9987)])
                        J.setdefault('textures', []).append(dict(sampler=0, source=len(J['images'])-1))
                    cloths[m.cloth] = len(J['textures'])-2, size
                d['pbrMetallicRoughness']['baseColorTexture'] = dict(index=cloths[m.cloth][0])
                d['normalTexture'] = dict(index=cloths[m.cloth][0]+1)
            if g['trans']:
                d['extensions'] = dict(KHR_materials_transmission=dict(transmissionFactor=g['trans']), KHR_materials_ior=dict(ior=g['ior']))
                ext.update(d['extensions'])
            if g['alpha'] < 1:
                d['alphaMode'] = 'BLEND'
            if g['emit']:
                d['emissiveFactor'] = [round(x, 4) for x in g['emit']]
            if g['double']:
                d['doubleSided'] = True
            J['materials'].append(d)
            plains[id(m)] = len(J['materials'])-1
        return plains[id(m)]
    parts, tris = ['body']+sorted({o.part for o in objs}-{'body'}), 0
    for part in parts:
        c = (S['pivots'][part]+off) if part in S['pivots'] else np.zeros(3)
        groups = {}
        for i, o in enumerate(objs):
            if o.part == part and len(o.T):
                groups.setdefault(material(o.mat), []).append(i)
        prims = []
        for m, ii in sorted(groups.items()):
            P = np.concatenate([geo[i][0].reshape(-1, 3) for i in ii])-c
            N = np.concatenate([geo[i][1] for i in ii])
            cols = [P[:, [0, 2, 1]]*[1, 1, -1], N[:, [0, 2, 1]]*[1, 1, -1]]
            if m == 0 and pics:
                uv = np.concatenate([uv_of[i].reshape(-1, 2) for i in ii])
                cols.append(np.stack([uv[:, 0], 1-uv[:, 1]], 1))
            tile = getattr(objs[ii[0]].mat, 'cloth', None)
            if tile:  # tiled threads, with folds and dye drift in the vertex colours
                uv = np.concatenate([objs[i].UV.reshape(-1, 2) for i in ii])/(cloths[tile][1]*objs[ii[0]].mat.zoom)
                _, one, all_ = np.unique(np.round(np.concatenate([P*1e5, N*20], 1)).astype(int), axis=0, return_index=True, return_inverse=True)
                q, nn = (P+c)[one].astype('f'), N[one].astype('f')
                o_, near = np.empty(len(q), 'f'), np.empty(len(q), 'f')
                K.occlude(len(q), fp(q), fp(nn), cf(.06), 64, fp(o_))
                K.fbm(len(q), fp(q), cf(.09), fp(np.ones(3, 'f')), cf(3.), cf(.5), cf(1.3), fp(near))
                o_, near = o_[all_.ravel()], near[all_.ravel()]
                cols += [np.stack([uv[:, 0]-np.floor(uv[:, 0].min()), 1-uv[:, 1]+np.floor(uv[:, 1].min())], 1), ((.42+.58*o_)*(.94+.09*near))[:, None]]
            A = np.concatenate(cols, 1).astype('f')
            key = np.concatenate([np.round(A[:, :3]*1e6), np.round(A[:, 3:6]*500), np.round(A[:, 6:]*px*32)], 1).astype(np.int64)
            _, first, inv = np.unique(np.ascontiguousarray(key).view([('', key.dtype)]*key.shape[1]).ravel(), return_index=True, return_inverse=True)
            # keep the order the builder made, which is kinder to the vertex cache
            rank = np.argsort(first)
            back = np.empty(len(rank), int)
            back[rank] = np.arange(len(rank))
            A, idx = A[first[rank]], back[inv.ravel()]
            at = dict(POSITION=acc(A[:, :3], 'VEC3', 5126, 34962, True), NORMAL=acc(A[:, 3:6], 'VEC3', 5126, 34962))
            if tile:
                at['TEXCOORD_0'] = acc(A[:, 6:8], 'VEC2', 5126, 34962)
                v = np.rint(np.clip(A[:, 8:9], 0, 1)*255).astype('B')
                at['COLOR_0'] = acc(np.concatenate([v, v, v, np.full_like(v, 255)], 1), 'VEC4', 5121, 34962)
                J['accessors'][-1]['normalized'] = True
            elif A.shape[1] > 6:
                at['TEXCOORD_0'] = acc(np.rint(np.clip(A[:, 6:8], 0, 1)*65535).astype('H'), 'VEC2', 5123, 34962)
                J['accessors'][-1]['normalized'] = True
            small = len(A) < 65536
            prims.append(dict(attributes=at, indices=acc(idx.astype('H' if small else 'I'), 'SCALAR', 5123 if small else 5125, 34963), material=m))
            tris += len(idx)//3
        if prims:
            J['meshes'].append(dict(name=part, primitives=prims))
            J['nodes'].append(dict(name=part, mesh=len(J['meshes'])-1, **({'translation': [float(c[0]), float(c[2]), float(-c[1])]} if part in S['pivots'] else {})))
            J['nodes'][0]['children'].append(len(J['nodes'])-1)
    if ext:
        J['extensionsUsed'] = sorted(ext)
    while len(blob) % 4:
        blob.append(0)
    J['buffers'] = [dict(byteLength=len(blob))]
    j = json.dumps(J, separators=(',', ':')).encode()
    j += b' '*(-len(j) % 4)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(struct.pack('<4sII', b'glTF', 2, 28+len(j)+len(blob))+struct.pack('<I4s', len(j), b'JSON')+j+struct.pack('<I4s', len(blob), b'BIN\0')+blob)
    entry = dict(title=title, tags=sorted(tags), size_m=[round(float(x), 3) for x in (hi-lo)[[0, 2, 1]]], triangles=tris, bytes=path.stat().st_size, sources={}, own_textures=True)
    if len(J['meshes']) > 1:
        entry['parts'] = [m['name'] for m in J['meshes'] if m['name'] != 'body']
    if record:
        idx = path.parent/'index.json'
        with open(TMP/'lock', 'w') as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            data = json.loads(idx.read_text()) if idx.exists() else {}
            data[S['name']] = entry
            idx.write_text(json.dumps(dict(sorted(data.items())), indent=1, ensure_ascii=False)+'\n')
    return entry


def fbm(P, period, detail=2., stretch=(1, 1, 1)):
    """Smooth noise at an array of points, about -1 to 1."""
    q, o = np.ascontiguousarray(P.reshape(-1, 3), 'f'), np.empty(P.size//3, 'f')
    K.fbm(len(q), fp(q), cf(period), fp(np.array(stretch, 'f')), cf(detail), cf(.5), cf(period*91 % 5), fp(o))
    return ((o-.5)*3.2).reshape(P.shape[:-1])


def smin(a, b, k):
    """Blend two distance fields with a fillet of about k."""
    h = np.clip(.5+.5*(b-a)/k, 0, 1)
    return b+(a-b)*h-k*h*(1-h)


def capsule(P, a, b, r0, r1=None, flat=1.):
    """Distance from points to a tapered rod; flat < 1 squashes it in z."""
    a, b, r1 = np.array(a, float), np.array(b, float), r0 if r1 is None else r1
    s = np.array([1, 1, 1/flat])
    q, d = (P-a)*s, (b-a)*s
    t = np.clip((q@d)/max(d@d, 1e-12), 0, 1)
    return (np.linalg.norm(q-t[..., None]*d, axis=-1)-(r0+(r1-r0)*t))*min(1, flat)


def blob(field, lo, hi, cell, mat, **k):
    """Skin the zero level of a distance field (surface nets). UVs are laid flat from above and below."""
    lo, hi = np.array(lo, float), np.array(hi, float)
    n = np.ceil((hi-lo)/cell).astype(int)+1
    G = np.stack(np.meshgrid(*[lo[i]+np.arange(n[i])*cell for i in range(3)], indexing='ij'), -1)
    F = field(G)
    cn = n-1
    tot, cnt = np.zeros((*cn, 3)), np.zeros(cn)
    corners = [(i, j, l) for i in (0, 1) for j in (0, 1) for l in (0, 1)]

    def at(A, c):
        return A[c[0]:c[0]+cn[0], c[1]:c[1]+cn[1], c[2]:c[2]+cn[2]]
    for c in corners:
        for ax in range(3):
            if c[ax]:
                continue
            d = tuple(c[i]+(i == ax) for i in range(3))
            a, b = at(F, c), at(F, d)
            x = (a < 0) != (b < 0)
            t = np.where(x, a/np.where(x, a-b, 1), 0)
            p = at(G, c).copy()
            p[..., ax] += t*cell
            tot += p*x[..., None]
            cnt += x
    has = cnt > 0
    ids = np.full(cn, -1)
    ids[has] = np.arange(has.sum())
    V = tot[has]/cnt[has][:, None]
    Q = []
    for ax in range(3):
        u, v = [(1, 2), (2, 0), (0, 1)][ax]
        s0, s1 = [slice(1, m-1) for m in n], [slice(1, m-1) for m in n]
        s0[ax], s1[ax] = slice(0, n[ax]-1), slice(1, n[ax])
        a, b = F[tuple(s0)] < 0, F[tuple(s1)] < 0
        w = np.argwhere(a != b)
        ins = a[tuple(w.T)]
        base = w+1
        base[:, ax] -= 1

        def cid(du, dv):
            c = base.copy()
            c[:, u] -= du
            c[:, v] -= dv
            return ids[tuple(c.T)]
        q = np.stack([cid(1, 1), cid(0, 1), cid(0, 0), cid(1, 0)], 1)
        Q.append(np.where(ins[:, None], q, q[:, ::-1]))
    Q = np.concatenate(Q)
    T = np.concatenate([Q[:, [0, 1, 2]], Q[:, [0, 2, 3]]])
    for _ in range(2):  # relax the voxel steps
        acc, m = np.zeros_like(V), np.zeros(len(V))
        for a, b in ((0, 1), (1, 2), (2, 3), (3, 0)):
            for x, y in ((a, b), (b, a)):
                np.add.at(acc, Q[:, x], V[Q[:, y]])
                np.add.at(m, Q[:, x], 1)
        V = .5*V+.5*acc/m[:, None]
    up = np.cross(V[T[:, 1]]-V[T[:, 0]], V[T[:, 2]]-V[T[:, 0]])[:, 2] > 0
    UV = V[T][..., :2]*1.
    UV[~up] *= [-1, 1]
    return Obj(V, T, UV, up.astype(int), mat, **{'angle': 70, **k})
