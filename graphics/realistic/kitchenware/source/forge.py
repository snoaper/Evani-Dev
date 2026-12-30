"""Shapes, procedural materials, baking and GLB export for the realistic kitchenware set.

Every model is built from code in Blender (the bpy package), its node materials are baked to
one atlas (colour, normal, occlusion/roughness/metal) and the result is written as plain glTF 2.0.
Glass is alpha blended, so any reader can draw it, and also carries the optional transmission extension.
Units are metres and Z is up while building; the exporter turns the model to Y up, front +Z.
"""
import io, json, math, os, struct, time
import bpy, bmesh
import numpy as np
from mathutils import Vector, Matrix, noise as mnoise
from PIL import Image

PARTS = []          # parts of the model being built
MATS = {}           # name -> material function

# ---------------------------------------------------------------- numpy helpers

def rng(seed): return np.random.default_rng(seed)

def fbm(p, scale=1.0, octaves=4, seed=0.0, rough=.5):
    """Fractal noise in about -1..1 at points p (n,3)."""
    p = np.asarray(p, float).reshape(-1, 3) * scale + seed * 17.31
    out = np.empty(len(p))
    H = -math.log2(rough)
    for i, q in enumerate(p):
        out[i] = mnoise.fractal(q, H, 2.0, octaves, noise_basis='PERLIN_ORIGINAL')
    return out

def smooth(a, b, x):
    t = np.clip((np.asarray(x, float) - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)

def spline(pts, n):
    """Centripetal-ish Catmull-Rom through pts, resampled to n points of even arc length."""
    P = np.asarray(pts, float)
    if len(P) == 2:
        return P[0] + (P[1] - P[0]) * np.linspace(0, 1, n)[:, None]
    from scipy.interpolate import PchipInterpolator, CubicSpline
    d = np.r_[0, np.cumsum(np.sqrt(np.linalg.norm(np.diff(P, axis=0), axis=1)))]
    cs = CubicSpline(d, P, bc_type='natural')
    f = cs(np.linspace(0, d[-1], max(n * 8, 200)))
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(f, axis=0), axis=1))]
    t = np.linspace(0, s[-1], n)
    return np.stack([np.interp(t, s, f[:, k]) for k in range(P.shape[1])], 1)

def fillet(pts, seg=5, closed=False):
    """Polyline whose points may carry a corner radius: (x, y[, radius])."""
    P = [(np.array(p[:2], float), p[2] if len(p) > 2 else 0.0) for p in pts]
    n = len(P); out = []
    for i, (c, r) in enumerate(P):
        if r <= 0 or (not closed and i in (0, n - 1)):
            out.append(c); continue
        a, b = P[i - 1][0], P[(i + 1) % n][0]
        u, v = a - c, b - c
        lu, lv = np.linalg.norm(u), np.linalg.norm(v)
        u, v = u / lu, v / lv
        ang = math.acos(np.clip(u @ v, -1, 1))
        if ang > math.pi - 1e-3: out.append(c); continue
        t = min(r / math.tan(ang / 2), lu * .49, lv * .49)
        r2 = t * math.tan(ang / 2)
        ctr = c + (u + v) / np.linalg.norm(u + v) * (r2 / math.sin(ang / 2))
        s, e = c + u * t - ctr, c + v * t - ctr
        w = math.acos(np.clip(s @ e / (r2 * r2), -1, 1))
        for k in range(seg + 1):
            f = k / seg
            out.append(ctr + (math.sin((1 - f) * w) * s + math.sin(f * w) * e) / math.sin(w))
    return np.array(out)

def subdivide(poly, step, closed=False):
    """Split long runs of a polyline so no piece is longer than step."""
    poly = np.asarray(poly, float); out = []
    m = len(poly)
    for i in range(m if closed else m - 1):
        a, b = poly[i], poly[(i + 1) % m]
        k = max(1, math.ceil(np.linalg.norm(b - a) / step))
        out += [a + (b - a) * j / k for j in range(k)]
    if not closed: out.append(poly[-1])
    return np.array(out)

# ---------------------------------------------------------------- parts

class Part:
    def __init__(s, v, f, mat, node='body', sharp=40):
        s.v = np.asarray(v, float); s.f = f; s.mat = mat; s.node = node; s.sharp = sharp
        s.lc = s.v.copy(); s.attr = {}; s.var = None
        PARTS.append(s)
    def move(s, x=0, y=0, z=0): s.v = s.v + (x, y, z); return s
    def scale(s, x, y=None, z=None):
        s.v = s.v * (x, x if y is None else y, x if z is None else z); return s
    def rot(s, axis, deg, at=(0, 0, 0)):
        R = np.array(Matrix.Rotation(math.radians(deg), 3, axis))
        s.v = (s.v - at) @ R.T + at; return s
    def warp(s, fn): s.v = np.asarray(fn(s.v.copy()), float); return s
    def relocal(s): s.lc = s.v.copy(); return s
    def set(s, name, val): s.attr[name] = np.broadcast_to(np.asarray(val, float), (len(s.v),)).copy(); return s
    def on(s, node): s.node = node; return s
    def copy(s):
        p = Part(s.v.copy(), s.f, s.mat, s.node, s.sharp); p.lc = s.lc.copy()
        p.attr = {k: a.copy() for k, a in s.attr.items()}; return p
    def normals(s):
        m = bpy.data.meshes.new('t'); m.from_pydata(s.v.tolist(), [], s.f)
        n = np.empty(len(s.v) * 3); m.vertices.foreach_get('normal', n); bpy.data.meshes.remove(m)
        return n.reshape(-1, 3)
    def push(s, d): s.v = s.v + s.normals() * np.asarray(d)[:, None]; return s

def grid_faces(nu, nv, wrap_u=True, wrap_v=False, flip=False):
    """Faces of a grid stored as rows v of nu points."""
    F = []
    for j in range(nv if wrap_v else nv - 1):
        for i in range(nu if wrap_u else nu - 1):
            a, b = j * nu + i, j * nu + (i + 1) % nu
            c, d = ((j + 1) % nv) * nu + (i + 1) % nu, ((j + 1) % nv) * nu + i
            F.append((d, c, b, a) if flip else (a, b, c, d))
    return F

def lathe(prof, mat, seg=96, **k):
    """Turn a profile of (r, z) about Z. Go up the outside so faces look out; r=0 ends close."""
    prof = np.asarray(prof, float)
    a = np.linspace(0, 2 * np.pi, seg, endpoint=False)
    V, rows = [], []
    for r, z in prof:
        if r < 1e-7: rows.append((len(V), 1)); V.append((0, 0, z))
        else:
            rows.append((len(V), seg)); V += list(zip(r * np.cos(a), r * np.sin(a), np.full(seg, z)))
    F = []
    for (s0, n0), (s1, n1) in zip(rows, rows[1:]):
        for i in range(seg):
            j = (i + 1) % seg
            if n0 == 1 and n1 == 1: continue
            if n0 == 1: F.append((s0, s1 + j, s1 + i))
            elif n1 == 1: F.append((s0 + i, s0 + j, s1))
            else: F.append((s0 + i, s0 + j, s1 + j, s1 + i))
    return Part(V, F, mat, **k)

def frames(P, up=(0, 0, 1)):
    T = np.gradient(P, axis=0); T /= np.linalg.norm(T, axis=1)[:, None]
    n = np.cross(np.cross(T[0], up), T[0])
    if np.linalg.norm(n) < 1e-6: n = np.cross(np.cross(T[0], (1, 0, 0)), T[0])
    N = [n / np.linalg.norm(n)]
    for i in range(1, len(P)):
        n = N[-1] - T[i] * (N[-1] @ T[i]); N.append(n / np.linalg.norm(n))
    N = np.array(N); return T, N, np.cross(T, N)

def sweep(path, sec, mat, n=48, scale=None, up=(0, 0, 1), closed=False, cap=True, **k):
    """Sweep a closed section (points (side, up)) or a radius along a path.
    scale is None or a list of (width, height) factors spread along it."""
    P = np.asarray(path, float)
    if not closed and n: P = spline(P, n)
    if np.isscalar(sec):
        a = np.linspace(0, 2 * np.pi, 20, endpoint=False); sec = np.stack([np.cos(a), np.sin(a)], 1) * sec
    sec = np.asarray(sec, float); m = len(P)
    if closed:
        Q = np.vstack([P[-1:], P, P[:1]]); T, N, B = [x[1:-1] for x in frames(Q, up)]
    else: T, N, B = frames(P, up)
    if scale is None: S = np.ones((m, 2))
    else:
        sc = np.asarray(scale, float)
        if sc.ndim == 1: sc = np.stack([sc, sc], 1)
        from scipy.interpolate import PchipInterpolator
        S = PchipInterpolator(np.linspace(0, 1, len(sc)), sc)(np.linspace(0, 1, m))
    V = (P[:, None] + B[:, None] * (sec[None, :, :1] * S[:, None, :1]) + N[:, None] * (sec[None, :, 1:] * S[:, None, 1:])).reshape(-1, 3)
    q = len(sec); F = grid_faces(q, m, True, closed, flip=True)
    area = np.sum(sec[:, 0] * np.roll(sec[:, 1], -1) - np.roll(sec[:, 0], -1) * sec[:, 1])
    V = list(V)
    if cap and not closed:
        F.append(tuple(range(q))); F.append(tuple(range((m - 1) * q, m * q))[::-1])
    if area < 0: F = [f[::-1] for f in F]
    p = Part(V, F, mat, **k)
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    p.lc = np.stack([np.repeat(L, q), np.tile(sec[:, 0], m) * np.repeat(S[:, 0], q), np.tile(sec[:, 1], m) * np.repeat(S[:, 1], q)], 1)
    return p

def rrect(w, h, r, seg=5):
    x, y = w / 2, h / 2
    return fillet([(-x, -y, r), (x, -y, r), (x, y, r), (-x, y, r)], seg, True)

def ellipse(w, h, n=24):
    a = np.linspace(0, 2 * np.pi, n, endpoint=False); return np.stack([np.cos(a) * w / 2, np.sin(a) * h / 2], 1)

def ball_caps(n, end=.5):
    """Scale factors that round both ends of a sweep of n stations."""
    t = np.linspace(-1, 1, n); return np.sqrt(np.clip(1 - np.abs(t) ** (1 / end * 2), 1e-4, 1))

def plate(outline, th, mat, bevel=.0008, seg=3, holes=(), sub=None, **k):
    """Extrude an outline (x, y) to thickness th about z=0, with rounded edges."""
    cu = bpy.data.curves.new('o', 'CURVE'); cu.dimensions = '2D'; cu.fill_mode = 'BOTH'
    cu.extrude = max(th / 2 - bevel, 1e-6); cu.bevel_depth = bevel; cu.bevel_resolution = seg; cu.offset = -bevel
    for o in [outline, *holes]:
        if sub: o = subdivide(np.asarray(o)[:, :2], sub, True)   # even runs keep the rounded edge regular
        sp = cu.splines.new('POLY'); sp.points.add(len(o) - 1); sp.use_cyclic_u = True
        for q, (x, y) in zip(sp.points, np.asarray(o)[:, :2]): q.co = (x, y, 0, 1)
    ob = bpy.data.objects.new('o', cu); bpy.context.collection.objects.link(ob)
    dg = bpy.context.evaluated_depsgraph_get(); me = bpy.data.meshes.new_from_object(ob.evaluated_get(dg))
    bm = bmesh.new(); bm.from_mesh(me); bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-6)
    if sub:
        flat = lambda f: abs(f.normal.z) > .9999
        bm.normal_update(); caps = [f for f in bm.faces if flat(f)]; bmesh.ops.triangulate(bm, faces=caps)
        for _ in range(8):   # refine only inside the flat faces
            bm.normal_update(); E = [e for e in bm.edges if e.calc_length() > sub * 1.5 and all(flat(f) for f in e.link_faces)]
            if not E: break
            bmesh.ops.subdivide_edges(bm, edges=E, cuts=1); bm.normal_update(); bmesh.ops.triangulate(bm, faces=[f for f in bm.faces if flat(f) and len(f.verts) > 3])
        bm.normal_update(); caps = [f for f in bm.faces if flat(f)]; bmesh.ops.beautify_fill(bm, faces=caps, edges=[e for e in bm.edges if all(flat(f) for f in e.link_faces)])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces); bm.verts.ensure_lookup_table()
    V = [tuple(v.co) for v in bm.verts]; F = [tuple(v.index for v in f.verts) for f in bm.faces]
    bm.free(); bpy.data.objects.remove(ob); bpy.data.curves.remove(cu); bpy.data.meshes.remove(me)
    return Part(V, F, mat, **k)

def blob(fn, mat, nu=192, nv=120, **k):
    """Closed surface from fn(theta, phi) -> (n,3); theta round Z, phi 0 (top) .. pi (bottom)."""
    th = np.linspace(0, 2 * np.pi, nu, endpoint=False); ph = np.linspace(0, np.pi, nv)
    T, H = np.meshgrid(th, ph[1:-1]); V = np.asarray(fn(T.ravel(), H.ravel()), float)
    top = np.asarray(fn(th, np.full(nu, 1e-3))).mean(0); bot = np.asarray(fn(th, np.full(nu, np.pi - 1e-3))).mean(0)
    F = grid_faces(nu, nv - 2, flip=True); m = len(V); V = np.vstack([V, top, bot]); L = (nv - 3) * nu
    for i in range(nu):
        j = (i + 1) % nu; F.append((m, i, j)); F.append((m + 1, L + j, L + i))
    return Part(V, F, mat, sharp=180, **k)

def box(w, d, h, mat, r=.002, seg=4, sub=None, **k):
    return plate(rrect(w, d, max(r, 1e-4), seg), h, mat, bevel=min(r, h * .45), seg=seg, sub=sub, **k)

def isosurf(fn, lo, hi, step, mat, **k):
    """Mesh the zero level of a distance-like function fn(points) by marching cubes."""
    from skimage.measure import marching_cubes
    ax = [np.arange(a, b + step, step) for a, b in zip(lo, hi)]
    X = np.stack(np.meshgrid(*ax, indexing='ij'), -1)
    V, F, _, _ = marching_cubes(fn(X.reshape(-1, 3)).reshape(X.shape[:3]), 0, spacing=(step,) * 3)
    return Part(V + np.array(lo), [tuple(f[::-1]) for f in F.tolist()], mat, sharp=180, **k)

def smin(a, b, k):
    h = np.clip(.5 + .5 * (b - a) / k, 0, 1); return b + (a - b) * h - k * h * (1 - h)

# ---------------------------------------------------------------- node materials

class S:
    """A node socket with arithmetic."""
    def __init__(s, n, sock): s.n, s.s = n, sock
    def _m(s, op, *a, clamp=False): return s.n.math(op, s, *a, clamp=clamp)
    def __add__(s, o): return s._m('ADD', o)
    __radd__ = __add__
    def __mul__(s, o): return s._m('MULTIPLY', o)
    __rmul__ = __mul__
    def __sub__(s, o): return s._m('SUBTRACT', o)
    def __rsub__(s, o): return s.n.math('SUBTRACT', o, s)
    def __truediv__(s, o): return s._m('DIVIDE', o)
    def __pow__(s, o): return s._m('POWER', o)
    def abs(s): return s._m('ABSOLUTE')
    def sin(s): return s._m('SINE')
    def min(s, o): return s._m('MINIMUM', o)
    def max(s, o): return s._m('MAXIMUM', o)
    def clamp(s): return s._m('ADD', 0.0, clamp=True)
    def step(s, a, b): return s.n.step(s, a, b)

def srgb(h):
    if isinstance(h, str):
        c = [int(h[i:i + 2], 16) / 255 for i in (1, 3, 5)]
        return tuple(x / 12.92 if x <= .04045 else ((x + .055) / 1.055) ** 2.4 for x in c) + (1,)
    return tuple(h) + (1,) if len(h) == 3 else tuple(h)

class Nodes:
    def __init__(s, mat): s.t = mat.node_tree; s.nd = s.t.nodes
    def new(s, kind): return s.nd.new(kind)
    def put(s, sock, v):
        if isinstance(v, S): s.t.links.new(v.s, sock)
        elif isinstance(v, (str, tuple)): 
            c = srgb(v); sock.default_value = c if len(sock.default_value) == 4 else c[:3]
        else: sock.default_value = v
    def math(s, op, *a, clamp=False):
        n = s.new('ShaderNodeMath'); n.operation = op; n.use_clamp = clamp
        for i, x in enumerate(a): s.put(n.inputs[i], x)
        return S(s, n.outputs[0])
    def attr(s, name, vec=False):
        n = s.new('ShaderNodeAttribute'); n.attribute_name = name
        return S(s, n.outputs['Vector' if vec else 'Fac'])
    @property
    def lc(s): return s.attr('lc', True)
    @property
    def pos(s): return S(s, s.new('ShaderNodeNewGeometry').outputs['Position'])
    @property
    def var(s): return s.attr('var')
    def xyz(s, v):
        n = s.new('ShaderNodeSeparateXYZ'); s.put(n.inputs[0], v); return [S(s, o) for o in n.outputs]
    def vec(s, x, y, z):
        n = s.new('ShaderNodeCombineXYZ')
        for i, a in enumerate((x, y, z)): s.put(n.inputs[i], a)
        return S(s, n.outputs[0])
    def stretch(s, v, x, y, z):
        n = s.new('ShaderNodeVectorMath'); n.operation = 'MULTIPLY'; s.put(n.inputs[0], v); n.inputs[1].default_value = (x, y, z)
        return S(s, n.outputs[0])
    def shift(s, v, by):
        n = s.new('ShaderNodeVectorMath'); n.operation = 'ADD'; s.put(n.inputs[0], v); s.put(n.inputs[1], by) if isinstance(by, S) else setattr(n.inputs[1], 'default_value', by)
        return S(s, n.outputs[0])
    def noise(s, scale=10, detail=4, rough=.5, dist=0, at=None, dim='4D', w=None):
        n = s.new('ShaderNodeTexNoise'); n.noise_dimensions = '4D'
        s.put(n.inputs['Vector'], at or s.lc); s.put(n.inputs['Scale'], scale); s.put(n.inputs['Detail'], detail)
        s.put(n.inputs['Roughness'], rough); s.put(n.inputs['Distortion'], dist); s.put(n.inputs['W'], s.var * 37.0 if w is None else w)
        return S(s, n.outputs[0])
    def voro(s, scale=10, feature='F1', at=None, rand=1, out='Distance', smooth=None):
        n = s.new('ShaderNodeTexVoronoi'); n.feature = feature
        s.put(n.inputs['Vector'], at or s.lc); s.put(n.inputs['Scale'], scale); s.put(n.inputs['Randomness'], rand)
        o = S(s, n.outputs[out])
        return s.xyz(o)[0] if out == 'Color' else o
    def step(s, x, a, b):
        n = s.new('ShaderNodeMapRange'); n.interpolation_type = 'SMOOTHSTEP'
        s.put(n.inputs[0], x); s.put(n.inputs[1], a); s.put(n.inputs[2], b); return S(s, n.outputs[0])
    def ramp(s, x, *stops):
        n = s.new('ShaderNodeValToRGB'); e = n.color_ramp.elements
        for i, (p, c) in enumerate(stops):
            q = e[i] if i < 2 else e.new(p)
            q.position = p; q.color = srgb(c)
        s.put(n.inputs[0], x); return S(s, n.outputs[0])
    def mix(s, a, b, f, mode='MIX'):
        n = s.new('ShaderNodeMix'); n.data_type = 'RGBA'; n.blend_type = mode; n.clamp_factor = True
        s.put(n.inputs[0], f); s.put(n.inputs[6], a); s.put(n.inputs[7], b); return S(s, n.outputs[2])
    def tint(s, c, f):
        """Multiply a colour by a grey value."""
        n = s.new('ShaderNodeVectorMath'); n.operation = 'SCALE'; s.put(n.inputs[0], c); s.put(n.inputs['Scale'], f); return S(s, n.outputs[0])
    def cavity(s, dist=.01, power=1.0):
        n = s.new('ShaderNodeAmbientOcclusion'); n.samples = 8; n.inputs['Distance'].default_value = dist
        return S(s, n.outputs['AO']) ** power
    def edge(s, r=.001):
        """1 on convex or concave edges narrower than r, else 0."""
        b = s.new('ShaderNodeBevel'); b.samples = 8; b.inputs[0].default_value = r
        g = s.new('ShaderNodeNewGeometry'); d = s.new('ShaderNodeVectorMath'); d.operation = 'DOT_PRODUCT'
        s.t.links.new(b.outputs[0], d.inputs[0]); s.t.links.new(g.outputs['Normal'], d.inputs[1])
        return (1.0 - S(s, d.outputs['Value'])) * 6.0

def material(fn):
    """Register fn(n) -> dict(color, rough, metal, height[metres]) as a baked material."""
    MATS[fn.__name__] = fn; return fn

GLASS = {}
def glass(name, color='#ffffff', alpha=.2, rough=.03, ior=1.5): GLASS[name] = dict(color=color, alpha=alpha, rough=rough, ior=ior)

# ---------------------------------------------------------------- assemble, bake, export

def to_object(parts, name, weld=False):
    V, F, LC, MI, ND, VAR, names, SM = [], [], [], [], [], [], [], []
    keys = {k for p in parts for k in p.attr}; A = {k: [] for k in keys}
    mats, nodes, off = [], [], 0
    for i, p in enumerate(parts):
        if p.mat not in mats: mats.append(p.mat)
        if p.node not in nodes: nodes.append(p.node)
        V.append(p.v); LC.append(p.lc); F += [tuple(a + off for a in f) for f in p.f]
        MI += [mats.index(p.mat)] * len(p.f); ND += [nodes.index(p.node)] * len(p.f); SM += [p.sharp] * len(p.f)
        VAR += [(i * .6180339 % 1) if p.var is None else p.var] * len(p.v); off += len(p.v)
        for k in keys: A[k].append(p.attr.get(k, np.zeros(len(p.v))))
    me = bpy.data.meshes.new(name); me.from_pydata(np.vstack(V).tolist(), [], F)
    me.polygons.foreach_set('material_index', MI); me.polygons.foreach_set('use_smooth', [True] * len(F))
    a = me.attributes.new('lc', 'FLOAT_VECTOR', 'POINT'); a.data.foreach_set('vector', np.vstack(LC).ravel().astype('f4'))
    a = me.attributes.new('var', 'FLOAT', 'POINT'); a.data.foreach_set('value', np.array(VAR, 'f4'))
    for k in keys: a = me.attributes.new(k, 'FLOAT', 'POINT'); a.data.foreach_set('value', np.concatenate(A[k]).astype('f4'))
    a = me.attributes.new('node_id', 'INT', 'FACE'); a.data.foreach_set('value', ND)
    bm = bmesh.new(); bm.from_mesh(me)
    if weld: bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-7); bm.faces.index_update(); SM = [180] * len(bm.faces)
    for e in bm.edges:
        if len(e.link_faces) == 2:
            lim = min(SM[f.index] for f in e.link_faces)
            e.smooth = e.calc_face_angle(0) < math.radians(lim)
    bmesh.ops.triangulate(bm, faces=[f for f in bm.faces if len(f.verts) > 3])
    bm.to_mesh(me); bm.free()
    ob = bpy.data.objects.new(name, me); bpy.context.collection.objects.link(ob)
    # weight normals by face area so flat faces stay flat beside small rounded edges
    w = ob.modifiers.new('wn', 'WEIGHTED_NORMAL'); w.keep_sharp = True; w.weight = 60
    me2 = bpy.data.meshes.new_from_object(ob.evaluated_get(bpy.context.evaluated_depsgraph_get())); ob.modifiers.clear(); ob.data = me2
    for m in mats: me2.materials.append(node_material(m))
    return ob, nodes, mats

def node_material(name):
    m = bpy.data.materials.new(name); m.use_nodes = True; m.node_tree.nodes.clear(); n = Nodes(m)
    d = dict(color='#808080', rough=.5, metal=0.0, height=None); d.update(MATS[name](n))
    em = n.new('ShaderNodeEmission'); em.name = 'EM'
    rm = n.new('ShaderNodeCombineColor'); rm.name = 'RM'; n.put(rm.inputs[1], d['rough']); n.put(rm.inputs[2], d['metal'])
    col = n.new('ShaderNodeMix'); col.data_type = 'RGBA'; col.name = 'COL'; col.inputs[0].default_value = 0; n.put(col.inputs[6], d['color'])
    df = n.new('ShaderNodeBsdfDiffuse'); df.name = 'DF'; n.new('ShaderNodeBsdfDiffuse').name = 'PLAIN'
    if d['height'] is not None:
        b = n.new('ShaderNodeBump'); b.inputs['Distance'].default_value = 1.0; b.inputs['Strength'].default_value = 1
        n.put(b.inputs['Height'], d['height']); n.t.links.new(b.outputs[0], df.inputs['Normal'])
    out = n.new('ShaderNodeOutputMaterial'); out.name = 'OUT'
    tx = n.new('ShaderNodeTexImage'); tx.name = 'TX'
    return m

def bake(ob, full):
    sc = bpy.context.scene; sc.render.engine = 'CYCLES'; sc.cycles.device = 'CPU'; sc.cycles.use_denoising = False
    sc.render.bake.use_selected_to_active = False
    res = {}
    for what in ('color', 'rm', 'normal', 'ao'):
        t0 = time.time(); size = full if what in ('color', 'normal') else full // 2
        sc.render.bake.margin = max(4, size // 128)
        img = bpy.data.images.new('bk', size, size, alpha=True, float_buffer=True); img.colorspace_settings.name = 'Non-Color'
        for m in ob.data.materials:
            N, L = m.node_tree.nodes, m.node_tree.links
            N['TX'].image = img; N.active = N['TX']
            if what in ('color', 'rm'):
                L.new(N['COL'].outputs[2] if what == 'color' else N['RM'].outputs[0], N['EM'].inputs[0]); L.new(N['EM'].outputs[0], N['OUT'].inputs[0])
            else: L.new(N['DF' if what == 'normal' else 'PLAIN'].outputs[0], N['OUT'].inputs[0])
        sc.cycles.samples = {'color': 3, 'rm': 3, 'normal': 3, 'ao': 24}[what]
        bpy.ops.object.bake(type={'normal': 'NORMAL', 'ao': 'AO'}.get(what, 'EMIT'))
        a = np.empty(size * size * 4, 'f4'); img.pixels.foreach_get(a); res[what] = a.reshape(size, size, 4)[::-1, :, :3].copy()
        bpy.data.images.remove(img)
        if os.environ.get('TIMES'): print('PASS', what, round(time.time() - t0, 1), flush=True)
    return res

def enc(a, kind, q, half=False):
    if half: a = a.reshape(a.shape[0] // 2, 2, a.shape[1] // 2, 2, 3).mean((1, 3))
    im = Image.fromarray((np.clip(a, 0, 1) * 255 + .5).astype('u1'), 'RGB'); b = io.BytesIO()
    im.save(b, 'JPEG', quality=q, subsampling=0 if kind != 'color' else 2, optimize=True); return b.getvalue()

def to_srgb(x): x = np.clip(x, 0, 1); return np.where(x <= .0031308, x * 12.92, 1.055 * x ** (1 / 2.4) - .055)

def unwrap(ob, size, angle=66):
    bpy.ops.object.select_all(action='DESELECT'); ob.select_set(True); bpy.context.view_layer.objects.active = ob
    bpy.ops.object.mode_set(mode='EDIT'); bpy.ops.mesh.select_all(action='SELECT')
    bpy.ops.uv.smart_project(angle_limit=math.radians(angle), island_margin=3 / size, area_weight=.3, scale_to_bounds=False)
    bpy.ops.uv.select_all(action='SELECT')
    bpy.ops.uv.average_islands_scale(); bpy.ops.uv.pack_islands(margin=4 / size, rotate=True)
    bpy.ops.object.mode_set(mode='OBJECT')

def arrays(me, sel_poly):
    """Split, deduplicated vertex arrays for the triangles of the chosen polygons."""
    me.calc_loop_triangles(); T = me.loop_triangles; n = len(T)
    lp = np.empty(n * 3, 'i4'); T.foreach_get('loops', lp); pi = np.empty(n, 'i4'); T.foreach_get('polygon_index', pi)
    lp = lp.reshape(-1, 3)[sel_poly[pi]].ravel(); L = len(me.loops)
    vi = np.empty(L, 'i4'); me.loops.foreach_get('vertex_index', vi)
    co = np.empty(len(me.vertices) * 3, 'f4'); me.vertices.foreach_get('co', co); co = co.reshape(-1, 3)
    no = np.empty(L * 3, 'f4'); me.corner_normals.foreach_get('vector', no); no = no.reshape(-1, 3)
    uv = np.zeros(L * 2, 'f4'); tg = np.zeros((L, 4), 'f4')
    if me.uv_layers:
        me.uv_layers[0].data.foreach_get('uv', uv)
        t = np.empty(L * 3, 'f4'); me.loops.foreach_get('tangent', t); s = np.empty(L, 'f4'); me.loops.foreach_get('bitangent_sign', s)
        tg[:, :3] = t.reshape(-1, 3); tg[:, 3] = s
    uv = uv.reshape(-1, 2)
    R = np.hstack([co[vi], no, uv, tg])[lp].astype('f4')
    key = np.round(R * (1e6, 1e6, 1e6, 500, 500, 500, 1e5, 1e5, 0, 0, 0, 1)).astype('i8')
    _, first, inv = np.unique(key, axis=0, return_index=True, return_inverse=True)
    order = np.argsort(first); rank = np.empty_like(order); rank[order] = np.arange(len(order))
    R = R[first[order]]; idx = rank[inv.ravel()]
    tri = idx.reshape(-1, 3); tri = tri[(tri[:, 0] != tri[:, 1]) & (tri[:, 1] != tri[:, 2]) & (tri[:, 0] != tri[:, 2])]
    up = lambda a: np.stack([a[:, 0], a[:, 2], -a[:, 1]], 1)     # Z up -> Y up, -Y (front) -> +Z
    R[:, 7] = 1 - R[:, 7]
    return up(R[:, :3]), up(R[:, 3:6]), R[:, 6:8], np.hstack([up(R[:, 8:11]), R[:, 11:]]), tri.ravel()

def export(path, name, opaque, clear, tex, pivots, meta):
    buf = bytearray(); J = dict(asset=dict(version='2.0', generator='lexi-assets realistic kitchenware'), scene=0, scenes=[dict(name=name, nodes=[0])],
        nodes=[dict(name=name, children=[], extras=meta)], meshes=[], materials=[], accessors=[], bufferViews=[], buffers=[], extensionsUsed=[])
    def view(b, target=None):
        while len(buf) % 4: buf.append(0)
        J['bufferViews'].append(dict(buffer=0, byteOffset=len(buf), byteLength=len(b), **({'target': target} if target else {}))); buf.extend(b)
        return len(J['bufferViews']) - 1
    def acc(a, typ, ct, target, mm=False):
        d = dict(bufferView=view(a.tobytes(), target), componentType=ct, count=len(a), type=typ)
        if mm: d['min'] = a.min(0).tolist(); d['max'] = a.max(0).tolist()
        J['accessors'].append(d); return len(J['accessors']) - 1
    if tex:
        J['images'] = [dict(name=f'{name}_{k}', mimeType='image/jpeg', bufferView=view(b)) for k, b in tex.items()]
        J['samplers'] = [dict(magFilter=9729, minFilter=9987, wrapS=10497, wrapT=10497)]
        J['textures'] = [dict(source=i, sampler=0) for i in range(3)]
        J['materials'].append(dict(name=name, pbrMetallicRoughness=dict(baseColorTexture=dict(index=0), metallicRoughnessTexture=dict(index=2)),
            normalTexture=dict(index=1), occlusionTexture=dict(index=2)))
    prims = {}
    def add(me, sel, node, mi, textured):
        if not sel.any(): return 0
        P, N, U, T, I = arrays(me, sel); piv = np.array(pivots.get(node, (0, 0, 0)), 'f4'); P = P - np.array([piv[0], piv[2], -piv[1]], 'f4')
        N /= np.maximum(np.linalg.norm(N, axis=1), 1e-9)[:, None]
        at = dict(POSITION=acc(P.astype('f4'), 'VEC3', 5126, 34962, True), NORMAL=acc(N.astype('f4'), 'VEC3', 5126, 34962))
        if textured:
            at['TEXCOORD_0'] = acc(U.astype('f4'), 'VEC2', 5126, 34962)
        ix = acc(I.astype('u4') if len(P) > 65535 else I.astype('u2'), 'SCALAR', 5125 if len(P) > 65535 else 5123, 34963)
        prims.setdefault(node, []).append(dict(attributes=at, indices=ix, material=mi)); return len(I) // 3
    tris = 0
    for obj, nodes, mats, textured in ([(*opaque, True)] if opaque else []) + ([(*clear, False)] if clear else []):
        me = obj.data; n = len(me.polygons); nd = np.empty(n, 'i4'); me.attributes['node_id'].data.foreach_get('value', nd)
        mi = np.empty(n, 'i4'); me.polygons.foreach_get('material_index', mi)
        for k, node in enumerate(nodes):
            if textured: tris += add(me, nd == k, node, 0, True)
            else:
                for q, m in enumerate(mats):
                    g = GLASS[m]; ids = [x['name'] for x in J['materials']]
                    if m not in ids:
                        J['materials'].append(dict(name=m, alphaMode='BLEND', doubleSided=False, pbrMetallicRoughness=dict(
                            baseColorFactor=[*srgb(g['color'])[:3], g['alpha']], metallicFactor=0, roughnessFactor=g['rough']),
                            extensions=dict(KHR_materials_transmission=dict(transmissionFactor=1.0), KHR_materials_ior=dict(ior=g['ior']))))
                        J['extensionsUsed'] = ['KHR_materials_transmission', 'KHR_materials_ior']
                        ids.append(m)
                    tris += add(me, (nd == k) & (mi == q), node, ids.index(m), False)
    for node, pr in prims.items():
        J['meshes'].append(dict(name=node, primitives=pr)); x, y, z = pivots.get(node, (0, 0, 0))
        J['nodes'].append(dict(name=node, mesh=len(J['meshes']) - 1, translation=[float(x), float(z), float(-y)])); J['nodes'][0]['children'].append(len(J['nodes']) - 1)
    if not J['extensionsUsed']: del J['extensionsUsed']
    while len(buf) % 4: buf.append(0)
    J['buffers'] = [dict(byteLength=len(buf))]; js = json.dumps(J, separators=(',', ':')).encode(); js += b' ' * (-len(js) % 4)
    data = struct.pack('<4sII', b'glTF', 2, 28 + len(js) + len(buf)) + struct.pack('<I4s', len(js), b'JSON') + js + struct.pack('<I4s', len(buf), b'BIN\0') + bytes(buf)
    open(path, 'wb').write(data); return tris, len(data)

def build(name, fn, path, size=1024, meta=None):
    """Run a model function and write its GLB. Returns (triangles, bytes, size in metres)."""
    PARTS.clear(); bpy.ops.wm.read_factory_settings(use_empty=True)
    info = fn() or {}; size = info.get('size', size)
    allv = np.vstack([p.v for p in PARTS]); lo, hi = allv.min(0), allv.max(0)
    shift = np.array([-(lo[0] + hi[0]) / 2, -(lo[1] + hi[1]) / 2, -lo[2]])
    for p in PARTS: p.v = p.v + shift
    pivots = {k: np.array(v) + shift for k, v in info.get('pivots', {}).items()}
    op = [p for p in PARTS if p.mat not in GLASS]; cl = [p for p in PARTS if p.mat in GLASS]
    opaque = clear = tex = None
    if op:
        ob, nodes, mats = to_object(op, name)
        if info.get('tris'):
            k = sum(len(f.vertices) - 2 for f in ob.data.polygons)
            if k > info['tris']: raise SystemExit(f'{name}: {k} triangles, over its {info["tris"]} limit')
        unwrap(ob, size, info.get('angle', 66)); r = bake(ob, size)
        if info.get('smooth'): r['normal'][:] = (.5, .5, 1)   # polished parts keep only their mesh normals
        ao = np.clip(r['ao'][..., :1], 0, 1) ** .9
        tex = dict(color=enc(to_srgb(r['color']), 'color', 90 if size <= 1024 else 85), normal=enc(r['normal'], 'normal', 88, size > 1024), orm=enc(np.concatenate([ao, r['rm'][..., 1:]], -1), 'orm', 85))
        ob.data.calc_tangents(); opaque = (ob, nodes, mats)
    if cl:
        for p in cl:
            if p.mat not in MATS: MATS[p.mat] = lambda n: {}
        ob2, n2, m2 = to_object(cl, name + '_glass', True); clear = (ob2, n2, m2)
    tris, by = export(path, name, opaque, clear, tex, pivots, meta or {})
    return tris, by, (hi - lo)
