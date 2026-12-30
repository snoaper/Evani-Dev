"""Hard-surface modelling in plain code: numpy for shapes, manifold3d for cut-outs,
embreex for occlusion rays. Inputs are millimetres; x is right, y is back (the
front faces -y), z is up. Files are written in metres, y up."""
import io, json, math, struct
from pathlib import Path
import mapbox_earcut
import numpy as np
import surfaces

MM = .001
OUT = Path(__file__).resolve().parents[1]
_nodes, _cur, _mats = {}, 'body', {}


def reset():
    global _cur
    _nodes.clear(); _mats.clear(); _cur = 'body'
    _nodes['body'] = dict(pivot=(0, 0, 0), parent=None, objs=[])


class node:
    """Everything made inside `with node(...)` becomes one movable part."""
    def __init__(self, name, pivot=(0, 0, 0), parent='body'):
        self.name = name
        _nodes.setdefault(name, dict(pivot=pivot, parent=parent, objs=[]))
    def __enter__(self):
        global _cur
        self.old, _cur = _cur, self.name
    def __exit__(self, *a):
        global _cur
        _cur = self.old


class Obj:
    """Triangles with one material. uv is per corner in mm ('keep'), 0..1 ('raw') or None (projected)."""
    def __init__(self, V, T, mat, uv=None, mode='box', grain='z', sub=0, smooth=40):
        self.V, self.T, self.mat, self.uv = np.asarray(V, float), np.asarray(T, int).reshape(-1, 3), mat, uv
        self.mode, self.grain, self.sub, self.smooth = mode if uv is not None else 'box', grain, sub, smooth
    def flip(self):
        self.T = self.T[:, ::-1]
        if self.uv is not None: self.uv = self.uv[:, ::-1]
        return self
    def __repr__(self): return f'{self.mat} {len(self.T)}'
    def clone(self):
        return Obj(self.V.copy(), self.T.copy(), self.mat, None if self.uv is None else self.uv.copy(), self.mode, self.grain, self.sub, self.smooth)


def _weld(V, T, uv=None, q=1e3):
    _, first, inv = np.unique(np.round(V*q).astype(np.int64), axis=0, return_index=True, return_inverse=True)
    T = inv.reshape(-1)[T]
    ok = (T[:, 0] != T[:, 1]) & (T[:, 1] != T[:, 2]) & (T[:, 0] != T[:, 2])
    return V[first], T[ok], None if uv is None else uv[ok]


def _volume(V, T, c=None):
    if c is None: c = V.mean(0)
    a, b, d = (V[T[:, i]]-c for i in range(3))
    return np.einsum('ij,ij->', a, np.cross(b, d))


def _step(size):
    """Grid size for faces broad enough to need shading points; 0 for the rest."""
    a = np.sort(size)
    return max(90, a[2]/7) if a[2] > 220 and a[1] > 110 else 0


def _add(V, T, mat, uv=None, mode='box', grain='z', sub=0, smooth=40, face=None):
    V, T, uv = _weld(np.asarray(V, float), np.asarray(T, int), uv)
    ob = Obj(V, T, mat, uv, mode, grain, sub, smooth)
    ext_ = np.ptp(V, axis=0)
    if face is not None and ext_.min() < 1e-6:          # a flat disc: turn it toward the viewer
        n = np.cross(V[T[:, 1]]-V[T[:, 0]], V[T[:, 2]]-V[T[:, 0]]).sum(0)
        if n @ np.asarray(face) < 0: ob.flip()
    elif mode != 'raw' and _volume(V, T) < 0: ob.flip()
    if not sub and mode == 'box': ob.sub = _step(ext_)
    _nodes[_cur]['objs'].append(ob)
    return ob


def _quads(rows, n, closed=True, wrap=False):
    """Triangles for a grid of `rows` rings of n points; also the ring and point index of every corner."""
    i = np.arange(rows if wrap else rows-1)[:, None]; j = np.arange(n if closed else n-1)[None]
    i, j = (x.ravel() for x in np.broadcast_arrays(i, j))
    I = np.stack([i, i, i+1, i+1], -1); J = np.stack([j, j+1, j+1, j], -1)
    tri = [[0, 1, 2], [0, 2, 3]]
    return I[:, tri].reshape(-1, 3), J[:, tri].reshape(-1, 3)


def _earcut(P):
    P = np.asarray(P, float)
    return np.asarray(mapbox_earcut.triangulate_float64(P, np.array([len(P)], np.uint32)), int).reshape(-1, 3)


def _area(P):
    P = np.asarray(P); x, y = P[:, 0], P[:, 1]
    return .5*float(np.sum(x*np.roll(y, -1)-np.roll(x, -1)*y))


def _offset(P, d):
    """Move a counter-clockwise outline inward by d (outward when negative)."""
    P = np.asarray(P, float)
    e = np.roll(P, -1, 0)-P; e /= np.maximum(np.linalg.norm(e, axis=1), 1e-12)[:, None]
    n1 = np.c_[-e[:, 1], e[:, 0]]; n0 = np.roll(n1, 1, 0)
    m = n0+n1
    return P+d*m/np.maximum((m*m).sum(1)/2, .25)[:, None]


def _soften(P, b, seg):
    """Round the sharp corners of an outline by b, and drop repeated points."""
    P = np.asarray(P, float)
    P = P[np.linalg.norm(P-np.roll(P, 1, 0), axis=1) > 1e-6]
    if _area(P) < 0: P = P[::-1]
    if b <= 0: return P
    u = P-np.roll(P, 1, 0); v = np.roll(P, -1, 0)-P
    a = np.abs(np.arctan2(u[:, 0]*v[:, 1]-u[:, 1]*v[:, 0], (u*v).sum(1)))
    return np.array(fillet([(tuple(p), b*1.15 if x > math.radians(32) else 0) for p, x in zip(P, a)], n=seg+1, closed=True))


def box(x0, x1, y0, y1, z0, z1, mat, b=1.0, seg=2, **k):
    return ext([(x0, y0), (x1, y0), (x1, y1), (x0, y1)], z0, z1, mat, b=min(b, (x1-x0)*.49, (y1-y0)*.49, abs(z1-z0)*.49), seg=seg, **k)


def rr(w, h, r, n=8, cx=0, cy=0):
    """Rounded rectangle outline, counter-clockwise. r may be one radius or four (br, tr, tl, bl)."""
    rs = (r,)*4 if not isinstance(r, (tuple, list)) else r
    out = []
    for (sx, sy, a), q in zip(((1, -1, -90), (1, 1, 0), (-1, 1, 90), (-1, -1, 180)), rs):
        q = max(q, 0.01)
        px, py = cx+sx*(w/2-q), cy+sy*(h/2-q)
        m = n if q > .5 else 0
        for i in range(m+1):
            t = math.radians(a+(90*i/m if m else 45))
            q2 = q if m else 0
            out.append((px+q2*math.cos(t), py+q2*math.sin(t)))
    return out


def circ(r, n=48, cx=0, cy=0):
    return [(cx+r*math.cos(2*math.pi*i/n), cy+r*math.sin(2*math.pi*i/n)) for i in range(n)]


_AX = {'z': (0, 1, 2), 'y': (0, 2, 1), 'x': (2, 0, 1)}      # outline u, v and extrusion w -> world columns


def _place(u, v, w, axis):
    M = {'z': (u, v, w), 'y': (u, w, v), 'x': (w, u, v)}[axis]
    return np.stack(np.broadcast_arrays(*M), -1)


def _prism(P, a, c, b, seg, flare=False):
    """Rings (outline, height) for an extrusion with rounded rims. flare opens the rims, for a cutter."""
    s = -1 if flare else 1
    if b <= 0: return [(P, a), (P, c)]
    t = [math.pi/2*i/seg for i in range(seg+1)]
    lo = [(_offset(P, s*b*(1-math.sin(x))), a+b*(1-math.cos(x))) for x in t]
    hi = [(_offset(P, s*b*(1-math.sin(x))), c-b*(1-math.cos(x))) for x in t[::-1]]
    if flare: lo = [(lo[0][0], a-1)]+lo; hi = hi+[(hi[-1][0], c+1)]
    return lo+hi


def ext(pts, a, c, mat, axis='z', b=1.0, seg=2, _flare=False, **k):
    """Extrude an outline between a and c with rims rounded by b. axis z: points are (x, y); y: (x, z); x: (y, z)."""
    a, c = min(a, c), max(a, c)
    b = min(b, (c-a)*.49)
    P = _soften(pts, 0 if _flare else b, seg)
    R = _prism(P, a, c, b, seg, _flare)
    n = len(P)
    V = np.vstack([_place(r[:, 0], r[:, 1], np.full(n, float(h)), axis) for r, h in R])
    I, J = _quads(len(R), n)
    T = I*n+J % n
    cap = _earcut(R[0][0]); cap2 = _earcut(R[-1][0])
    if _area(R[0][0][cap[0]]) < 0: cap = cap[:, ::-1]
    if _area(R[-1][0][cap2[0]]) < 0: cap2 = cap2[:, ::-1]
    T = np.vstack([T, cap[:, ::-1], cap2+(len(R)-1)*n])
    if b > 0: k['smooth'] = max(k.get('smooth', 40), 52)
    return _add(V, T, mat, **k)


def fillet(pts, r=2, n=5, closed=False):
    """Round the corners of a 2D or 3D polyline. A point may carry its own radius: (point, r)."""
    P, R = [], []
    for p in pts:
        own = isinstance(p[0], (tuple, list, np.ndarray))
        P.append(np.array(p[0] if own else p, float)); R.append(p[1] if own else r)
    out, m = [], len(P)
    for i in range(m):
        if not closed and i in (0, m-1) or R[i] <= 0:
            out.append(P[i]); continue
        c = P[i]; u, v = P[i-1]-c, P[(i+1) % m]-c
        lu, lv = np.linalg.norm(u), np.linalg.norm(v)
        if lu < 1e-6 or lv < 1e-6: continue
        u, v = u/lu, v/lv
        ang = math.acos(max(-1, min(1, float(u @ v))))
        if ang > math.pi-.02: out.append(c); continue
        t = min(R[i]/math.tan(ang/2), lu*.499, lv*.499); q = t*math.tan(ang/2)
        w = u+v; ctr = c+w/np.linalg.norm(w)*(q/math.sin(ang/2))
        s, e = c+u*t-ctr, c+v*t-ctr; tot = math.pi-ang
        seg = n if n else 3 if q < .7 else 4 if q < 1.6 else 6 if q < 5 else 8        # n=0: finer steps on bigger curves
        k = max(2, int(math.ceil(seg*tot/(math.pi/2))))
        for j in range(k+1):
            f = j/k; out.append(ctr+(s*math.sin((1-f)*tot)+e*math.sin(f*tot))/math.sin(tot))
    return [tuple(float(x) for x in p) for p in out]


def lathe(prof, mat, at=(0, 0, 0), axis='z', n=64, r=0, **k):
    """Revolve a (radius, height) profile. Corners are rounded by r, or by their own radius: ((radius, height), r)."""
    p = np.array(fillet(prof, r, 0))
    p = p[np.r_[True, np.linalg.norm(np.diff(p, axis=0), axis=1) > 1e-6]]
    p = np.vstack([a+(b-a)*np.arange(c)[:, None]/c for a, b in zip(p, p[1:]) for c in [max(1, int(np.linalg.norm(b-a)//32)+1) if a[0] > 9 and b[0] > 9 else 1]]+[p[-1:]])
    t = 2*math.pi*np.arange(n)/n
    V = _place(p[:, :1]*np.cos(t), p[:, :1]*np.sin(t), p[:, 1:], axis).reshape(-1, 3)+np.asarray(at, float)
    I, J = _quads(len(p), n)
    arc = np.r_[0, np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))]
    uv = np.stack([2*math.pi*p[:, 0].max()*J/n, arc[I]], -1)
    k.setdefault('smooth', 35)
    return _add(V, I*n+J % n, mat, uv, 'keep', face={'z': (0, 0, 1), 'y': (0, -1, 0), 'x': (1, 0, 0)}[axis], **k)


def _fan(V, ring, uvring):
    """A cap over the last-listed ring of points."""
    n = len(ring); c = len(V)
    V = np.vstack([V, V[ring].mean(0)])
    T = np.stack([np.full(n, c), ring, np.roll(ring, -1)], -1)
    uv = np.stack([np.repeat(uvring.mean(0)[None], n, 0), uvring, np.roll(uvring, -1, 0)], 1)
    return V, T, uv


def tube(pts, rad, mat, bend=0, n=16, cap=True, closed=False, sect=None, twist=None, nb=8, b=0, seg=2, **k):
    """Sweep a round (or `sect`) section along a path. rad may be a list spread along the path."""
    P = np.array(fillet(pts, bend, nb, closed) if bend else [tuple(p) for p in pts], float)
    m = len(P)
    rs = np.asarray(rad, float) if isinstance(rad, (list, tuple)) else np.full(m, float(rad))
    if len(rs) != m: rs = np.interp(np.linspace(0, 1, m), np.linspace(0, 1, len(rs)), rs)
    if closed: T_ = np.roll(P, -1, 0)-np.roll(P, 1, 0)
    else: T_ = np.vstack([P[1]-P[0], P[2:]-P[:-2], P[-1]-P[-2]])
    T_ /= np.linalg.norm(T_, axis=1)[:, None]
    up = np.array(twist if twist else (0, 0, 1) if abs(T_[0][2]) < .9 else (0, 1, 0), float)
    if sect and b: sect = fillet([tuple(s) for s in sect], b/rs.max(), 3, True)
    S = np.array(sect or [(math.cos(2*math.pi*j/n), math.sin(2*math.pi*j/n)) for j in range(n)]); n = len(S)
    per = np.r_[0, np.cumsum(np.linalg.norm(np.roll(S, -1, 0)-S, axis=1))]
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    N = up-T_[0]*(up @ T_[0]); V = []
    for i in range(m):
        N = N-T_[i]*(N @ T_[i]); N = N/np.linalg.norm(N); B = np.cross(T_[i], N)
        V.append(P[i]+rs[i]*(S[:, :1]*N+S[:, 1:]*B))
    V = np.vstack(V)
    I, J = _quads(m, n, wrap=closed)
    L2 = np.r_[L, L[-1]+np.linalg.norm(P[0]-P[-1])]
    uv = np.stack([per[J]*rs[I % m], L2[I]], -1); T = (I % m)*n+J % n
    if cap and not closed:
        for q, s in ((0, -1), (m-1, 1)):
            V, t, u = _fan(V, q*n+np.arange(n)[::s], S[::s]*rs[q]); T = np.vstack([T, t]); uv = np.vstack([uv, u])
    k.setdefault('smooth', 50)
    return _add(V, T, mat, uv, 'keep', **k)


def _between(R, curved):
    """Add rings where they are far apart: on a smooth curve through the given ones, or along straight walls."""
    gap = np.linalg.norm(np.diff(R, axis=0), axis=2).mean(1); keep = np.r_[True, gap > 1e-6]; R = R[keep]
    gap = np.linalg.norm(np.diff(R, axis=0), axis=2).mean(1)
    if len(R) < 3 and curved: curved = False
    D = np.diff(R, axis=0)/gap[:, None, None]; T = np.zeros_like(R)
    if curved:                                          # monotone tangents: smooth, and never overshooting
        a, b = D[:-1], D[1:]; w0, w1 = (2*gap[1:]+gap[:-1])[:, None, None], (gap[1:]+2*gap[:-1])[:, None, None]
        with np.errstate(all='ignore'): t = np.where(a*b > 0, (w0+w1)/(w0/a+w1/b), 0)
        T[1:-1] = np.nan_to_num(t); T[0], T[-1] = D[0], D[-1]
    out = []
    for i, g in enumerate(gap):
        k = min(8, max(1, int(np.ceil(g/(9 if curved else 45)))))
        for j in range(k):
            s = j/k
            if curved: out.append((2*s**3-3*s**2+1)*R[i]+(s**3-2*s**2+s)*g*T[i]+(3*s**2-2*s**3)*R[i+1]+(s**3-s**2)*g*T[i+1])
            else: out.append(R[i]+(R[i+1]-R[i])*s)
    return np.array(out+[R[-1]])


def loft(rings, mat, cap=(True, True), closed=True, uv='keep', **k):
    """Skin equal-length rings of 3D points."""
    R = np.asarray(rings, float)
    if k.get('smooth', 45) >= 60 or uv == 'keep': R = _between(R, k.get('smooth', 45) >= 60)
    m, n = R.shape[:2]
    V = R.reshape(-1, 3)
    E = np.linalg.norm(np.roll(R, -1, 1)-R, axis=2); per = np.r_[0, np.cumsum(E[E.sum(1).argmax()])]
    arc = np.r_[0, np.cumsum(np.linalg.norm(np.diff(R, axis=0), axis=2).mean(1))]
    I, J = _quads(m, n, closed); T = I*n+J % n; U = np.stack([per[J], arc[I]], -1)
    for on, q, s in ((cap[0], 0, -1), (cap[1], m-1, 1)):
        if on and closed:
            c = R[q]; flat = c[:, np.argsort(np.ptp(c, axis=0))[1:]]
            V, t, u = _fan(V, q*n+np.arange(n)[::s], flat[::s]); T = np.vstack([T, t]); U = np.vstack([U, u])
    k.setdefault('smooth', 45)
    return _add(V, T, mat, U if uv == 'keep' else None, uv, **k)


def ring(w, d, r, z, n=8, cx=0, cy=0, e=None):
    """A horizontal rounded-rectangle ring at height z, or a superellipse of exponent e."""
    if e:
        m = 4*(n+1); out = []
        for i in range(m):
            t = 2*math.pi*(i+.5)/m-math.pi/2
            c, s = math.cos(t), math.sin(t)
            out.append((cx+w/2*math.copysign(abs(c)**(2/e), c), cy+d/2*math.copysign(abs(s)**(2/e), s), z))
        return out
    return [(x, y, z) for x, y in rr(w, d, r, n, cx, cy)]


def _solid(ob):
    import manifold3d as mf
    s = mf.Manifold(mf.Mesh64(ob.V, ob.T.astype(np.uint64)))
    if s.status() != mf.Error.NoError: raise ValueError(f'{ob.mat}: open solid, {s.status()}')
    return s


def cut(ob, *cutters):
    """Subtract closed solids from ob; the cutters are removed."""
    s = _solid(ob)
    for c in cutters:
        s = s-_solid(c)
        for nd in _nodes.values(): nd['objs'] = [o for o in nd['objs'] if o is not c]
    g = s.simplify(.002).to_mesh64()
    ob.V, ob.T, _ = _weld(np.asarray(g.vert_properties)[:, :3], np.asarray(g.tri_verts).astype(int))
    ob.uv, ob.mode = None, 'box'
    ob.sub = _step(np.ptp(ob.V, axis=0))
    return ob


def move(ob, d=(0, 0, 0), rot=None, about=(0, 0, 0), scale=None):
    """rot = (axis, degrees) about a point, then shift by d."""
    M = np.eye(3)
    if rot:
        c, s = math.cos(math.radians(rot[1])), math.sin(math.radians(rot[1]))
        M = {'X': [[1, 0, 0], [0, c, -s], [0, s, c]], 'Y': [[c, 0, s], [0, 1, 0], [-s, 0, c]], 'Z': [[c, -s, 0], [s, c, 0], [0, 0, 1]]}[rot[0]]
        M = np.array(M)
    for o in (ob if isinstance(ob, (list, tuple)) else [ob]):
        if scale:
            o.V = o.V*scale
            if np.prod(scale) < 0: o.flip()
        o.V = (o.V-about) @ M.T+np.asarray(about)+d
    return ob


def copy(ob, d=(0, 0, 0), **k):
    o = ob.clone(); _nodes[_cur]['objs'].append(o)
    return move(o, d, **k)


def decal(img, c, w, h, face='front', mat=None, lift=.25, rot=None, glow=0, rough=.35, about=None):
    """A printed graphic. img is a PIL RGBA picture; c is the centre on the surface."""
    name = mat or f'print-{len(_mats)}'
    if name not in _mats: _mats[name] = surfaces.decal(name, img, glow, rough)
    x, y, z = c
    if face == 'front': v = [(x-w/2, y-lift, z-h/2), (x+w/2, y-lift, z-h/2), (x+w/2, y-lift, z+h/2), (x-w/2, y-lift, z+h/2)]
    elif face == 'top': v = [(x-w/2, y-h/2, z+lift), (x+w/2, y-h/2, z+lift), (x+w/2, y+h/2, z+lift), (x-w/2, y+h/2, z+lift)]
    elif face == 'right': v = [(x+lift, y-w/2, z-h/2), (x+lift, y+w/2, z-h/2), (x+lift, y+w/2, z+h/2), (x+lift, y-w/2, z+h/2)]
    elif face == 'left': v = [(x-lift, y+w/2, z-h/2), (x-lift, y-w/2, z-h/2), (x-lift, y-w/2, z+h/2), (x-lift, y+w/2, z+h/2)]
    ob = _add(v, [(0, 1, 2), (0, 2, 3)], name, np.array([[(0, 0), (1, 0), (1, 1)], [(0, 0), (1, 1), (0, 1)]], float), 'raw')
    if rot: move(ob, rot=rot, about=about or c)
    return ob


def curved_decal(img, r, z0, z1, a, half, at=(0, 0), lift=.25, n=16, glow=0, rough=.35):
    """A print wrapped on a vertical cylinder, centred at angle a (degrees, -90 = front)."""
    name = f'print-{len(_mats)}'; _mats[name] = surfaces.decal(name, img, glow, rough)
    t = np.radians(a-half+2*half*np.arange(n+1)/n)
    V = np.vstack([np.stack([at[0]+(r+lift)*np.cos(t), at[1]+(r+lift)*np.sin(t), np.full(n+1, float(z))], -1) for z in (z0, z1)])
    I, J = _quads(2, n+1, closed=False)
    return _add(V, I*(n+1)+J, name, np.stack([J/n, I], -1).astype(float), 'raw')


def screw(c, r=3, axis='y', mat='steel-bright'):
    """A small cross-head screw facing the viewer (or up for axis z)."""
    s = -1 if axis == 'y' else 1
    pr = [(0, 0), (r, 0), (r, .6*s), (r*.8, 1.3*s), (0, 1.5*s)]
    o = lathe(pr, mat, at=c, axis=axis, n=20)
    w = r*.18
    for a, b in ((r*.55, w), (w, r*.55)):
        if axis == 'y': box(c[0]-a, c[0]+a, c[1]-1.56, c[1]-1.0, c[2]-b, c[2]+b, 'black-gap', 0)
        else: box(c[0]-a, c[0]+a, c[1]-b, c[1]+b, c[2]+1.0, c[2]+1.56, 'black-gap', 0)
    return o


def _slice(V, T, step, cuts):
    """Split large faces on a regular grid so occlusion has points to live on."""
    for ax in range(3):
        for c in cuts[ax]:
            if not len(T): break
            s = V[:, ax]-c; s = np.where(np.abs(s) < .02, 0, np.sign(s))
            q = s[T]; hit = (q.min(1) < 0) & (q.max(1) > 0)
            if not hit.any(): continue
            keep, new, pts, mid = T[~hit], [], [], {}
            def cross(a, b):
                e = (min(a, b), max(a, b))
                if e not in mid:
                    t = (c-V[e[0], ax])/(V[e[1], ax]-V[e[0], ax]); mid[e] = len(V)+len(pts); pts.append(V[e[0]]+(V[e[1]]-V[e[0]])*t)
                return mid[e]
            for t in T[hit]:
                z = s[t]
                if (z == 0).any():
                    a, b_, d = np.roll(t, -int(np.argmax(z == 0))); m = cross(b_, d); new += [(a, b_, m), (a, m, d)]
                else:
                    lone = int(np.argmax(z == -np.sign(z.sum()))); a, b_, d = np.roll(t, -lone)
                    p, r = cross(a, b_), cross(a, d); new += [(a, p, r), (p, b_, d), (p, d, r)]
            V = np.vstack([V, pts]); T = np.vstack([keep, np.array(new, int)])
    return V, T


def _loops(T):
    """Boundary loops of a triangle patch, as vertex lists."""
    e = np.vstack([T[:, [0, 1]], T[:, [1, 2]], T[:, [2, 0]]]).tolist()
    have = {tuple(x) for x in e}; nxt = {}
    for a, b in have:
        if (b, a) not in have: nxt.setdefault(a, []).append(b)
    out = []
    while nxt:
        a = s = next(iter(nxt)); loop = []
        while a in nxt:
            loop.append(a); b = nxt[a].pop()
            if not nxt[a]: del nxt[a]
            a = b
            if a == s: break
        out.append(loop)
    return out


def _tile_flats(V, T, step):
    """Cut an object into cells no larger than step, with large flat faces re-triangulated cell by cell."""
    import manifold3d as mf
    lo, hi = V.min(0), V.max(0)
    cuts = [[lo[a]+(hi[a]-lo[a])*i/(int((hi[a]-lo[a])//step)+1) for i in range(1, int((hi[a]-lo[a])//step)+1)] for a in range(3)]
    for a in range(3):                                     # extra lines near the rim, where shade changes fastest
        if hi[a]-lo[a] > 110: cuts[a] = sorted(set(cuts[a]) | {lo[a]+9, lo[a]+30, hi[a]-30, hi[a]-9})
    n = np.cross(V[T[:, 1]]-V[T[:, 0]], V[T[:, 2]]-V[T[:, 0]]); A = np.linalg.norm(n, axis=1); n = n/np.maximum(A, 1e-12)[:, None]
    ax = np.abs(n).argmax(1); flat = np.abs(n[np.arange(len(T)), ax]) > .999999
    side = np.sign(n[np.arange(len(T)), ax]); off = np.round(V[T[:, 0], ax], 2)
    keys = {}
    for i in np.flatnonzero(flat): keys.setdefault((ax[i], side[i], off[i]), []).append(i)
    rest = np.ones(len(T), bool); nv, nt, base = [], [], 0
    for (a, sg, o), idx in keys.items():
        if A[idx].sum()/2 < step*step*.5: continue
        idx = np.array(idx); u, v = {0: (1, 2), 1: (2, 0), 2: (0, 1)}[a]
        if sg < 0: u, v = v, u
        rest[idx] = False; h = V[T[idx[0], 0], a]
        reg = mf.CrossSection([V[l][:, [u, v]] for l in _loops(T[idx])])
        us, vs = [lo[u]-9]+cuts[u]+[hi[u]+9], [lo[v]-9]+cuts[v]+[hi[v]+9]
        for p, q in zip(us, us[1:]):
            strip = reg ^ mf.CrossSection([np.array([(p, lo[v]-9), (q, lo[v]-9), (q, hi[v]+9), (p, hi[v]+9)])])
            if strip.is_empty(): continue
            for r, t in zip(vs, vs[1:]):
                c = strip ^ mf.CrossSection([np.array([(p, r), (q, r), (q, t), (p, t)])])
                if c.is_empty(): continue
                P = c.to_polygons(); tri = np.asarray(mf.triangulate(P)); W = np.vstack(P); X = np.empty((len(W), 3)); X[:, u], X[:, v], X[:, a] = W[:, 0], W[:, 1], h
                nv.append(X); nt.append(tri+base); base += len(X)
    V2, T2 = _slice(V, T[rest], step, cuts)
    if nv: T2 = np.vstack([T2, np.vstack(nt)+len(V2)]); V2 = np.vstack([V2]+nv)
    return V2, T2


def _normals(V, T, deg):
    """Per-corner normals, area weighted, split where faces meet at more than deg degrees."""
    fn = np.cross(V[T[:, 1]]-V[T[:, 0]], V[T[:, 2]]-V[T[:, 0]])
    ln = np.linalg.norm(fn, axis=1); un = fn/np.maximum(ln, 1e-12)[:, None]
    vi = T.ravel(); fi = np.repeat(np.arange(len(T)), 3)
    order = np.argsort(vi, kind='stable'); start = np.searchsorted(vi[order], np.arange(len(V)+1)); deg_ = np.diff(start)
    c = np.arange(len(vi)); cnt = deg_[vi]
    A = np.repeat(c, cnt)
    B = order[np.repeat(start[vi], cnt)+np.arange(cnt.sum())-np.repeat(np.cumsum(cnt)-cnt, cnt)]
    ok = np.einsum('ij,ij->i', un[fi[A]], un[fi[B]]) > math.cos(math.radians(deg))
    out = np.zeros((len(vi), 3))
    for x in range(3): out[:, x] = np.bincount(A[ok], fn[fi[B[ok]], x], len(vi))
    l = np.linalg.norm(out, axis=1); bad = l < 1e-9
    out[bad] = un[fi[bad]]; l[bad] = 1
    return (out/l[:, None]).reshape(-1, 3, 3)


WOODS = ('oak', 'oak-dark', 'walnut', 'butcher-block')


def _boxuv(P, grain, off, wood=False):
    n = np.abs(np.cross(P[:, 1]-P[:, 0], P[:, 2]-P[:, 0])); ax = n.argmax(1); g = 'xyz'.index(grain)
    uv = np.empty(P.shape[:2]+(2,))
    for a in range(3):
        o = [i for i in range(3) if i != a]; v = g if g in o else o[1]; u = o[0] if o[1] == v else o[1]
        m = ax == a; uv[m] = P[m][:, :, [u, v]]*((1, .06) if wood and a == g else (1, 1))+off      # sawn ends: rings and strips, no long grain
    return uv


def _occlusion(tris, P, N, dist, floor, n=64):
    """How open each point is, from short rays over its hemisphere."""
    from embreex import rtcore_scene
    from embreex.mesh_construction import TriangleMesh
    sc = rtcore_scene.EmbreeScene(); TriangleMesh(sc, tris.astype(np.float32))
    i = np.arange(n)+.5; ph, r = i*2.399963, np.sqrt(i/n); D = np.c_[r*np.cos(ph), r*np.sin(ph), np.sqrt(1-i/n)]
    out = np.empty(len(P))
    for s in range(0, len(P), 20000):
        p, m = P[s:s+20000], N[s:s+20000]
        up = np.where(np.abs(m[:, 2:]) < .9, [[0, 0, 1.]], [[1., 0, 0]])
        u = np.cross(up, m); u /= np.linalg.norm(u, axis=1)[:, None]; w = np.cross(m, u)
        d = (D[None, :, :1]*u[:, None]+D[None, :, 1:2]*w[:, None]+D[None, :, 2:]*m[:, None]).reshape(-1, 3)
        t = sc.run(np.repeat(p+m*.3, n, 0).astype(np.float32), d.astype(np.float32), query='DISTANCE')
        out[s:s+20000] = 1-np.clip(1.6*(1-np.where(t > 1e6, 1e6, t)/dist), 0, 1).reshape(-1, n).mean(1)
    return floor+(1-floor)*np.clip(out*1.12, 0, 1)


def _bleed(c, T, floor):
    """Points buried inside another part would spread black over the face around them: borrow from the neighbours."""
    hid = c < floor+.03
    for _ in range(3):
        if not hid.any(): break
        s, k = np.zeros(len(c)), np.zeros(len(c))
        for a in range(3):
            for b in ((a+1) % 3, (a+2) % 3):
                ok = ~hid[T[:, b]]; s += np.bincount(T[ok, a], c[T[ok, b]], len(c)); k += np.bincount(T[ok, a], minlength=len(c))
        fix = hid & (k > 0); c = np.where(fix, np.minimum(s/np.maximum(k, 1), 1)*.80, c); hid &= ~fix
    return c


def finish(id, title, tags, ao_dist=80, ao_floor=.42):
    """Map, shade and write the GLB. Returns the index entry."""
    rng = np.random.default_rng(7)
    parts, soup = {}, []
    for name, nd in _nodes.items():
        for ob in nd['objs']:
            V, T = ob.V, ob.T
            if ob.sub and ob.uv is None: V, T = _tile_flats(V, T, ob.sub); V, T, _ = _weld(V, T, q=100)
            N, P = _normals(V, T, ob.smooth), V[T]
            if ob.mat not in _mats: _mats[ob.mat] = surfaces.make(ob.mat)
            uv = ob.uv if ob.uv is not None else _boxuv(P, ob.grain, rng.uniform(0, 997, 2), ob.mat in WOODS)
            if ob.mode != 'raw': uv = uv/surfaces.tile(ob.mat); uv = uv-np.floor(uv.reshape(-1, 2).mean(0))
            soup.append((name, ob.mat, P, N, uv))
    allP = np.concatenate([p for *_, p, _, _ in soup])
    lo, hi = allP.reshape(-1, 3).min(0), allP.reshape(-1, 3).max(0)
    solid = np.concatenate([p for _, m, p, _, _ in soup if not (_mats[m].get('ghost'))])
    mid = np.array([(lo[0]+hi[0])/2, (lo[1]+hi[1])/2, lo[2]])
    g = Glb(); names = [n for n in _nodes if _nodes[n]['objs']]
    for name in names:
        prims = {}
        for nm, m, P, N, uv in soup:
            if nm == name: prims.setdefault(m, []).append((P, N, uv))
        out = []
        for m, a in prims.items():
            P, N, uv = (np.concatenate([x[i] for x in a]) for i in range(3))
            P, N, uv = P.reshape(-1, 3), N.reshape(-1, 3), uv.reshape(-1, 2)
            key = np.c_[np.round(P*200), np.round(N*200), np.round(uv*8192)].astype(np.int64)
            _, first, inv = np.unique(key, axis=0, return_index=True, return_inverse=True)
            P, N, uv = P[first], N[first], uv[first]
            c = np.ones(len(P)) if _mats[m].get('ghost') else _bleed(_occlusion(solid, P, N, ao_dist, ao_floor), inv.reshape(-1, 3), ao_floor)
            pv = np.asarray(_nodes[name]['pivot'], float)
            out.append((m, (P-pv)*MM, N, uv, c, inv.reshape(-1)))
        parts[name] = out
    for name in names:
        nd = _nodes[name]; par = nd['parent'] if nd['parent'] in names else None
        pv = np.asarray(nd['pivot'], float)-(np.asarray(_nodes[par]['pivot'], float) if par else mid)
        g.node(name, parts[name], pv*MM, par, _mats)
    path = OUT/f'{id}.glb'; g.write(path, title)
    s = (hi-lo)*MM; tris = len(allP)
    return dict(title=title, tags=sorted(tags), size_m=[round(float(s[i]), 3) for i in (0, 2, 1)], triangles=tris,
                bytes=path.stat().st_size, parts=[p for p in names if p != 'body'], own_textures=True, sources={})


class Glb:
    """A small glTF 2.0 binary writer. Blender-style z-up input becomes y-up."""
    def __init__(self):
        self.j = dict(asset=dict(version='2.0', generator='Lexi-assets kitchen kit'), scene=0, scenes=[dict(nodes=[])], nodes=[], meshes=[], materials=[],
                      accessors=[], bufferViews=[], samplers=[dict(magFilter=9729, minFilter=9987, wrapS=10497, wrapT=10497)], textures=[], images=[])
        self.b, self.mat, self.img, self.ids, self.used = bytearray(), {}, {}, {}, set()
    def view(self, data, target=None):
        while len(self.b) % 4: self.b.append(0)
        v = dict(buffer=0, byteOffset=len(self.b), byteLength=len(data)); self.b += data
        if target: v['target'] = target
        self.j['bufferViews'].append(v); return len(self.j['bufferViews'])-1
    def acc(self, a, ctype, kind, target=34962, norm=False, box=False):
        d = dict(bufferView=self.view(a.tobytes(), target), componentType=ctype, count=len(a), type=kind)
        if norm: d['normalized'] = True
        if box: d['min'], d['max'] = a.min(0).tolist(), a.max(0).tolist()
        self.j['accessors'].append(d); return len(self.j['accessors'])-1
    def tex(self, name, data):
        if name not in self.img:
            self.j['images'].append(dict(name=name, mimeType='image/png' if data[:4] == b'\x89PNG' else 'image/jpeg', bufferView=self.view(data)))
            self.j['textures'].append(dict(sampler=0, source=len(self.j['images'])-1)); self.img[name] = len(self.j['textures'])-1
        return self.img[name]
    def material(self, name, s):
        if name in self.mat: return self.mat[name]
        p = dict(baseColorFactor=[round(float(x), 5) for x in (*s['color'], s.get('alpha', 1))], metallicFactor=float(s.get('metal', 0)), roughnessFactor=float(s.get('rough', 1)))
        m = dict(name=name, pbrMetallicRoughness=p)
        if 'col' in s: p['baseColorTexture'] = dict(index=self.tex(*s['col']))
        if 'orm' in s: p['metallicRoughnessTexture'] = dict(index=self.tex(*s['orm']))
        if 'nor' in s: m['normalTexture'] = dict(index=self.tex(*s['nor']), scale=s.get('bump', 1))
        x = {}
        if s.get('blend'): m['alphaMode'] = 'BLEND'
        if s.get('clear'): x['KHR_materials_transmission'] = dict(transmissionFactor=1); x['KHR_materials_ior'] = dict(ior=1.45)
        if 'glow' in s:
            m['emissiveFactor'] = [round(float(v), 5) for v in s.get('emit', (1, 1, 1))]
            if 'col' in s: m['emissiveTexture'] = dict(index=self.tex(*s['col']))
            x['KHR_materials_emissive_strength'] = dict(emissiveStrength=s['glow'])
        if x: m['extensions'] = x; self.used |= set(x)
        self.j['materials'].append(m); self.mat[name] = len(self.j['materials'])-1
        return self.mat[name]
    def node(self, name, prims, at, parent, mats):
        out = []
        yup = lambda a: np.stack([a[:, 0], a[:, 2], -a[:, 1]], -1)
        for m, P, N, uv, c, I in prims:
            c8 = np.clip(c*255+.5, 0, 255).astype('u1'); col = np.stack([c8, c8, c8, np.full_like(c8, 255)], -1)
            idx = I.astype('<u2') if len(P) < 65535 else I.astype('<u4')
            uv = np.c_[uv[:, 0], 1-uv[:, 1]]
            out.append(dict(attributes=dict(POSITION=self.acc(yup(P).astype('<f4'), 5126, 'VEC3', box=True), NORMAL=self.acc(yup(N).astype('<f4'), 5126, 'VEC3'),
                                            TEXCOORD_0=self.acc(uv.astype('<f4'), 5126, 'VEC2'), COLOR_0=self.acc(col, 5121, 'VEC4', norm=True)),
                            indices=self.acc(idx, 5123 if idx.dtype == '<u2' else 5125, 'SCALAR', 34963), material=self.material(m, mats[m])))
        self.j['meshes'].append(dict(name=name, primitives=out))
        self.j['nodes'].append(dict(name=name, mesh=len(self.j['meshes'])-1, translation=[round(float(v), 6) for v in (at[0], at[2], -at[1])]))
        i = self.ids[name] = len(self.j['nodes'])-1
        if parent: self.j['nodes'][self.ids[parent]].setdefault('children', []).append(i)
        else: self.j['scenes'][0]['nodes'].append(i)
    def write(self, path, title):
        self.j['scenes'][0]['name'] = title
        if self.used: self.j['extensionsUsed'] = sorted(self.used)
        for k in ('textures', 'images', 'samplers'):
            if not self.j['images']: self.j.pop(k)
        while len(self.b) % 4: self.b.append(0)
        self.j['buffers'] = [dict(byteLength=len(self.b))]
        t = json.dumps(self.j, separators=(',', ':'), ensure_ascii=False).encode(); t += b' '*(-len(t) % 4)
        path.write_bytes(struct.pack('<4sIII4s', b'glTF', 2, 28+len(t)+len(self.b), len(t), b'JSON')+t+struct.pack('<I4s', len(self.b), b'BIN\0')+bytes(self.b))


def last(k=1): return _nodes[_cur]['objs'][-k]


def knob(x, z, y=0, r=20, d=22, mat='steel', a=0, mark='gloss-black'):
    """A turned control knob on a front face, pointer at a degrees from up."""
    lathe([(0, 1), (r+1.2, 1), (r+1.2, -.6), (0, -.6)], 'black-gap', at=(x, y, z), axis='y', n=48)
    lathe([(0, -.6), ((r, -.6), .4), ((r*.94, -d), 1.6), (0, -d-.4)], mat, at=(x, y, z), axis='y', n=48, r=.5)
    o = box(x-.7, x+.7, y-d-.75, y-d+4, z+r*.35, z+r*.9, mark, 0)
    move(o, rot=('Y', a), about=(x, 0, z))


def rack(x0, x1, y0, y1, z, mat='chrome', bars=22, r=1.5):
    """A wire shelf; bars run front to back."""
    tube([(x0, y0, z), (x1, y0, z), (x1, y1, z), (x0, y1, z)], 2.7, mat, bend=10, n=8, closed=True, nb=4)
    for i in range(1, bars+1):
        x = x0+(x1-x0)*i/(bars+1); tube([(x, y0, z+2.2), (x, y1, z+2.2)], r, mat, n=6)
    ym = (y0+y1)/2; tube([(x0, ym, z-.8), (x1, ym, z-.8)], 2.4, mat, n=8)


def bar(x0, x1, z, y, r=7, mat='steel', reach=36, inset=22, post=6):
    """A straight bar handle on two posts, standing off a front face at y."""
    for x in (x0+inset, x1-inset): lathe([(0, 1), (post, 1), (post, -reach), (0, -reach)], mat, at=(x, y, z), axis='y', n=24)
    lathe([(0, x0), ((r, x0), .8), ((r, x1), .8), (0, x1)], mat, at=(0, y-reach, z), axis='x', n=32)


def bar_v(z0, z1, x, y, r=7, mat='steel', reach=36, inset=30, post=6):
    for z in (z0+inset, z1-inset): lathe([(0, 1), (post, 1), (post, -reach), (0, -reach)], mat, at=(x, y, z), axis='y', n=24)
    lathe([(0, z0), ((r, z0), .8), ((r, z1), .8), (0, z1)], mat, at=(x, y-reach, 0), n=32)


def tub(rings, mat, **k):
    """An open vessel seen from inside: rings run from the mouth to the closed end."""
    k.setdefault('smooth', 50)
    ob = loft(rings, mat, cap=(False, True), **k)
    return ob.flip()


def recess(x0, x1, z0, z1, y0, y1, mat, r=12, back=10, wall=2):
    """A cavity opening at y0 and closed at y1, with rounded corners."""
    def q(y, g=0): return [(x, y, z) for x, z in rr(x1-x0-2*g, z1-z0-2*g, max(r-g, 2), 6, (x0+x1)/2, (z0+z1)/2)]
    n = max(2, int((y1-y0)//110))
    return tub([q(y0)]+[q(y0+(y1-back-y0)*i/n) for i in range(1, n+1)]+[q(y1-back*.35, back*.3), q(y1, back)], mat)


def frame(w, h, r, w2, h2, r2, y0, y1, mat, cx=0, cz=0, cx2=None, cz2=None, **k):
    """A flat ring on the front plane: outer and inner rounded rectangles."""
    o = ext(rr(w, h, r, 6, cx, cz), y0, y1, mat, axis='y', **k)
    b = min(k.get('b', 1.), abs(y1-y0)*.49)
    return cut(o, ext(rr(w2, h2, max(r2, b+.1), 6, cx if cx2 is None else cx2, cz if cz2 is None else cz2), min(y0, y1), max(y0, y1), 'black-gap', axis='y', b=b, seg=k.get('seg', 2), _flare=b > 0))


def plug_lead(pts, r=3.4, mat='rubber', plug=True):
    """A flexible lead ending in a flat two-pin plug lying on the worktop."""
    o = tube(pts, r, mat, bend=60, n=10, nb=8)
    if plug:
        a, b = np.array(pts[-2], float), np.array(pts[-1], float); t = b-a; t[2] = 0; ang = math.degrees(math.atan2(t[1], t[0])); k = []
        def sec(x, w, h): return [(x, y, z) for y, z in rr(w, h, min(w, h)*.48, 5)]
        k.append(loft([sec(-14, 7.4, 7.4), sec(-4, 8, 8), sec(0, 9, 9), sec(8, 22, 13), sec(16, 29, 14), sec(33, 30, 14), sec(35, 28, 12)], mat, smooth=50))
        for i in range(4): k.append(tube([(-12+i*2.8, 5*math.cos(q), 5*math.sin(q)) for q in [2*math.pi*j/12 for j in range(12)]], .8, mat, n=6, closed=True, twist=(1, 0, 0)))
        for s in (-1, 1):
            k.append(lathe([(0, 34), (2, 34), (2, 44), (0, 44)], mat, at=(0, s*9, 0), axis='x', n=12)); k.append(lathe([(0, 43), (2, 43), ((2, 54), 1), (0, 54)], 'steel-bright', at=(0, s*9, 0), axis='x', n=12))
        move(k, (b[0], b[1], 7.1), rot=('Z', ang)); move(k, tuple(4*np.array([math.cos(math.radians(ang)), math.sin(math.radians(ang)), 0])))
    return o


def feet(xs, ys, h=8, r=14, mat='rubber'):
    for x in xs:
        for y in ys: lathe([(0, 0), ((r, 0), 1), (r, h), (0, h)], mat, at=(x, y, 0), n=24, r=.8)
