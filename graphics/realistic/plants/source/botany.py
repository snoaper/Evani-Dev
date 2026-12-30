"""Leaves, stems, pots and trees for the plants category. All leaf pictures are generated here."""
import math
from pathlib import Path
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'tools'))
import bpy
import numpy as np
from PIL import Image
from scipy.ndimage import distance_transform_edt, gaussian_filter
from scipy.spatial import cKDTree
import real
import surfaces as sf

TMP = Path(tempfile.mkdtemp(prefix='botany-'))
UP = np.array([0., 0., 1.])
FLOOR = .003  # leaves and stems that reach the ground lie on it


def unit(v):
    v = np.asarray(v, float)
    return v / (np.linalg.norm(v) + 1e-12)


def rot(v, axis, a):
    axis = unit(axis)
    return v * math.cos(a) + np.cross(axis, v) * math.sin(a) + axis * np.dot(axis, v) * (1 - math.cos(a))


def side_of(d, r=None):
    s = np.cross(d, UP)
    if np.linalg.norm(s) < 1e-3:
        s = np.array([1., 0, 0])
    s = unit(s)
    return rot(s, d, r) if r is not None else s


# ---- leaf pictures -----------------------------------------------------------

def hexc(h):
    return np.array([int(h[i:i + 2], 16) for i in (0, 2, 4)]) / 255


def noise(r, n, sigma):
    a = gaussian_filter(r.standard_normal((n, n)), sigma, mode='wrap')
    return a / (a.std() + 1e-9)


def profile(a=.7, b=.9):
    """Half width along the leaf, 0 at both ends and 1 at the widest point."""
    m = a / (a + b)
    top = m ** a * (1 - m) ** b
    return lambda y: np.clip(y, 0, 1) ** a * np.clip(1 - y, 0, 1) ** b / top


def leaf_maps(name, width, seed=1, tile=512, veins=8, rise=.35, dark='2c4a1c', light='5c7a34', vein='93a765',
              vein_w=.012, mid_w=.02, relief=1., rough=.42, parallel=False, paint=None, mask=None,
              brown=.25, net=900, margin=1.06, petal=False):
    """A 2x2 picture of four leaf variants. x runs -1..1 across the widest point, y runs 0..1 base to tip."""
    n = tile
    col, hgt = np.zeros((2 * n, 2 * n, 3)), np.zeros((2 * n, 2 * n))
    alp, rgh = np.ones((2 * n, 2 * n)), np.zeros((2 * n, 2 * n))
    for k in range(4):
        r = np.random.default_rng(seed * 100 + k)
        Y, X = np.mgrid[0:n, 0:n]
        X = ((X + .5) / n * 2 - 1) * margin
        Y = ((Y + .5) / n - .5) * margin + .5
        ax, w = np.abs(X), np.maximum(width(Y), 1e-3)
        low, mid, fine = noise(r, n, n / 9), noise(r, n, n / 40), noise(r, n, 1.2)
        wob = noise(r, n, n / 14) * .004 * min(1, 8 / veins)
        dm = np.abs(X + wob * 2)
        mw = mid_w * (1.15 - .85 * np.clip(Y, 0, 1))
        if parallel:
            s = X / w * veins
            dl = np.abs(s - np.round(s)) / veins * w
            side = np.exp(-(dl / vein_w) ** 2) * .5
        else:
            off = np.where(X > 0, .5, 0.) + r.uniform(0, 1)
            s = (Y + wob * 2 - rise * ax ** .85 * .5) * veins + off
            dl = np.abs(s - np.round(s)) / veins * 2
            side = np.exp(-(dl / (vein_w * (1.25 - .8 * np.clip(ax / w, 0, 1)))) ** 2)
        mr = np.exp(-(dm / mw) ** 2)
        if petal:  # petals are thin and nearly smooth: veins only just show
            side, relief = side * .2, min(relief, .1)
        cells = np.zeros((n, n))
        if net:
            p = r.uniform(-.1, 1.1, (net, 2)) * n
            d, _ = cKDTree(p).query(np.stack(np.mgrid[0:n, 0:n], -1).reshape(-1, 2), k=2)
            cells = np.exp(-((d[:, 1] - d[:, 0]) / (n / 330)).reshape(n, n) ** 2)
        t = np.clip(.45 + .16 * low + .1 * mid + .045 * fine, 0, 1)[..., None]
        c = hexc(dark) * (1 - t) + hexc(light) * t
        c = c * (1 - (.025 if petal else .1) * np.exp(-(dl / .03) ** 2)[..., None])
        if paint:
            c = paint(c, X, Y, w, s, low, mid, r)
        c = c + (hexc(vein) - c) * (np.clip(mr * .85 + side * .5 + cells * .1, 0, 1))[..., None]
        edge = np.clip((ax / w - .93) / .07, 0, 1) * np.clip(mid + .3, 0, 1) + np.clip((Y - .965) / .03, 0, 1)
        c = c + (hexc('7a5a30') - c) * np.clip(edge * brown, 0, 1)[..., None]
        spots = np.clip((noise(r, n, n / 130) - 3.1) * 2, 0, 1) * brown
        c = c + (hexc('5a4322') - c) * spots[..., None]
        h = -(mr * 1.6 + side * .9 + cells * .05) + (.06 if parallel else .25) * np.clip(dl / .05, 0, 1) + .07 * mid + .015 * fine
        a, b = divmod(k, 2)
        sl = np.s_[a * n:(a + 1) * n, b * n:(b + 1) * n]
        col[sl], hgt[sl] = c[::-1], h[::-1]
        rgh[sl] = np.clip(rough + .05 * mid + .08 * mr + .03 * fine, .1, 1)[::-1]
        if mask:
            alp[sl] = np.clip(mask(X, Y, w, s, r) * n / 3 + .5, 0, 1)[::-1]
    return save_maps(name, col, hgt, rgh, alp if mask else None, relief * n / 512)


def save_maps(name, col, hgt, rgh, alpha=None, relief=1.):
    gy, gx = np.gradient(gaussian_filter(hgt, .7))
    nrm = np.dstack([-gx * relief * 1.6, gy * relief * 1.6, np.ones_like(hgt)])
    nrm /= np.linalg.norm(nrm, axis=2, keepdims=True)
    out = {}
    c8 = (np.clip(col, 0, 1) * 255).astype('uint8')
    if alpha is not None:
        c8 = np.dstack([c8, (alpha * 255).astype('uint8')])
    ao = np.clip(1 + .06 * (hgt - gaussian_filter(hgt, 6)), .6, 1)
    for kind, a in (('color', c8), ('normal', ((nrm * .5 + .5) * 255).astype('uint8')),
                    ('arm', (np.dstack([ao, rgh, rgh * 0]) * 255).astype('uint8'))):
        out[kind] = TMP / f'{name}-{kind}.png'
        Image.fromarray(a).save(out[kind])
    return out


# ---- geometry ----------------------------------------------------------------

def leaf_tone(seed, spread=1., old=.03):
    """Colour multiplier for one leaf: a little lighter or darker, warmer or cooler, now and then yellowing."""
    r = np.random.default_rng(seed)
    b, w = .87 + r.normal(0, .055) * spread, r.normal(0, .05) * spread
    if spread >= 1 and r.random() < old:
        return np.array([1., .86, .42])
    return np.clip(b * np.array([1 + w, 1., 1 - w * 1.6]), .3, 1)


def shade(v, strength=.5):
    """How open each point is to the sky, from the amount of foliage just above it."""
    size = np.linalg.norm(np.ptp(v, axis=0))
    R = size * .085
    keep = v[np.random.default_rng(1).permutation(len(v))[:12000]]
    cell = v if len(v) < 30000 else v[::3]
    n = cKDTree(keep).query_ball_point(cell + UP * R * .8, R, return_length=True, workers=-1).astype(float)
    if len(cell) != len(v):
        n = np.repeat(n, 3)[:len(v)]
    return 1 - strength * np.clip(n / (np.percentile(n, 97) + 1e-9), 0, 1) ** .8


class Geo:
    """Vertices gathered for one material and written as one object."""
    depth = .5   # how much crowded foliage darkens
    spread = 1.  # how much the colour varies from leaf to leaf

    def __init__(self, mat, name=None):
        self.mat, self.name = mat, name or mat.name
        self.v, self.uv, self.f, self.nrm, self.col, self.n = [], [], [], [], [], 0

    def grid(self, P, UV, normals=None, tone=None):
        """P is rows x cols x 3."""
        a, b = P.shape[:2]
        i = np.arange(a * b).reshape(a, b) + self.n
        self.f.append(np.stack([i[:-1, :-1], i[:-1, 1:], i[1:, 1:], i[1:, :-1]], -1).reshape(-1, 4))
        self.v.append(P.reshape(-1, 3))
        self.uv.append(UV.reshape(-1, 2))
        self.nrm.append(np.full((a * b, 3), np.nan) if normals is None else normals.reshape(-1, 3))
        self.col.append(np.full((a * b, 3), np.nan if tone is None else tone))
        self.n += a * b

    def build(self):
        if not self.n:
            return None
        o = real.obj(self.name, np.concatenate(self.v), np.concatenate(self.f).tolist(), self.mat,
                     np.concatenate(self.uv))
        col = np.concatenate(self.col)
        if not np.isnan(col).any():
            col = np.clip(col * shade(np.concatenate(self.v), self.depth)[:, None], 0, 1)
            layer = o.data.color_attributes.new('Col', 'FLOAT_COLOR', 'POINT')
            layer.data.foreach_set('color', np.column_stack([col, np.ones(len(col))]).astype(np.float32).ravel())
            o.data.color_attributes.active_color = layer
        nr = np.concatenate(self.nrm)
        if not np.isnan(nr).all():
            o.data.normals_split_custom_set_from_vertices(nr.tolist())
        return o


def tube(geo, pts, radii, sides=8, tile=.5, flare=0., r=None, v0=0.):
    """Round stem along points. Bark repeats every `tile` metres."""
    pts, radii = np.asarray(pts, float), np.asarray(radii, float)
    T = np.gradient(pts, axis=0)
    T /= np.linalg.norm(T, axis=1, keepdims=True) + 1e-12
    s = side_of(T[0])
    L = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))])
    rep = max(1, round(2 * math.pi * radii[0] / tile))
    ang = np.linspace(0, 2 * math.pi, sides + 1)
    ph = r.uniform(0, 6.28, 3) if r is not None else (0, 1, 2)
    P, UV = np.zeros((len(pts), sides + 1, 3)), np.zeros((len(pts), sides + 1, 2))
    for i, t in enumerate(T):
        s = unit(s - t * np.dot(s, t))
        q = np.cross(t, s)
        rad = np.full(sides + 1, radii[i])
        if flare:
            e = math.exp(-L[i] / (radii[0] * 1.7))
            rad = rad * (1 + flare * e * (.55 + .3 * np.sin(5 * ang + ph[0]) + .25 * np.sin(3 * ang + ph[1]))
                         + .035 * np.sin(4 * ang + ph[2] + L[i] * .7))
        P[i] = pts[i] + np.outer(np.cos(ang) * rad, s) + np.outer(np.sin(ang) * rad, q)
        UV[i, :, 0] = ang / (2 * math.pi) * rep
        UV[i, :, 1] = v0 + L[i] / tile
    geo.grid(P, UV)


def leaf(geo, at, d, side, length, wide, width, r, droop=.8, fold=.25, wave=.03, twist=0., rows=9, cols=4,
         full=False, margin=1.06, start=0., variant=None, cup=0.):
    """Curved leaf blade. `d` is the growing direction, `side` its left-right axis."""
    k = r.integers(4) if variant is None else variant
    d, side = unit(d), unit(side - np.dot(side, unit(d)) * unit(d))
    P, UV = np.zeros((rows, cols + 1, 3)), np.zeros((rows, cols + 1, 2))
    p, ph = np.asarray(at, float).copy(), r.uniform(0, 6.28)
    xs = np.linspace(-1, 1, cols + 1)
    ys = np.linspace(start, 1, rows)
    if not full and rows > 3:  # more rows where the outline turns fastest
        e = .5 - .5 * np.cos(np.pi * np.linspace(0, 1, rows))
        ys = start + (1 - start) * (.35 * np.linspace(0, 1, rows) + .65 * e)
    dirn, s = d, side
    for i, y in enumerate(ys):
        if i:
            step = ys[i] - ys[i - 1]
            dirn = rot(dirn, s, -droop * step * 1.5 * (.4 + y))
            s = rot(s, dirn, twist * step)
            p = p + dirn * length * step
        up = np.cross(s, dirn)
        w = 1.0 if full else max(float(width(np.array(y))), .012)
        x = xs * w
        z = fold * np.abs(x) - cup * x ** 2 + wave * np.abs(x) * np.sin(y * 11 + ph + (x > 0) * 1.7) / .5
        P[i] = p + np.outer(x * wide / 2, s) + np.outer(z * wide / 2, up)
        UV[i, :, 0] = (x / margin * .5 + .5 + k % 2) / 2
        UV[i, :, 1] = ((y - .5) / margin + .5 + (1 - k // 2)) / 2
    if at[2] > 0:
        P[..., 2] = np.maximum(P[..., 2], FLOOR)
    geo.grid(P, UV, tone=leaf_tone(geo.n, geo.spread))
    return p


def bow(a, d, length, bend, n=8, r=None, wander=.0):
    """Points on a stem that starts along d and bends toward the ground by `bend` radians."""
    d, p, out = unit(d), np.asarray(a, float), [np.asarray(a, float)]
    for _ in range(n - 1):
        s = side_of(d)
        d = rot(d, s, -bend / n)
        if r is not None:
            d = unit(d + r.normal(0, wander, 3))
        p = p + d * length / (n - 1)
        out.append(p)
    return np.array(out), d


def lathe(name, prof, mat, sides=64, tile=.3, r=None, wob=0.):
    prof = np.asarray(prof, float)
    a = np.linspace(0, 2 * math.pi, sides + 1)
    L = np.concatenate([[0], np.cumsum(np.hypot(*np.diff(prof, axis=0).T))])
    ph = 0 if r is None else r.uniform(0, 6)
    P = np.zeros((len(prof), sides + 1, 3))
    rad = prof[:, :1] * (1 + wob * np.sin(2 * a + ph))
    P[..., 0], P[..., 1], P[..., 2] = rad * np.cos(a), rad * np.sin(a), prof[:, 1:]
    rep = max(1, round(2 * math.pi * prof[:, 0].max() / tile))
    UV = np.stack(np.broadcast_arrays(a / (2 * math.pi) * rep, L[:, None] / tile), -1)
    g = Geo(mat, name)
    g.grid(P, UV)
    return g.build()


def round_profile(pts, radius=.004, n=4):
    """Round the corners of a lathe profile."""
    pts, out = [np.array(p, float) for p in pts], []
    for i, p in enumerate(pts):
        if i in (0, len(pts) - 1):
            out.append(p)
            continue
        a, b = pts[i - 1] - p, pts[i + 1] - p
        q = min(radius, np.linalg.norm(a) * .45, np.linalg.norm(b) * .45)
        a, b = p + unit(a) * q, p + unit(b) * q
        out += [(1 - t) ** 2 * a + 2 * t * (1 - t) * p + t * t * b for t in np.linspace(0, 1, n)]
    return np.array(out)


def pot(r, kind='terracotta', top=.12, height=.21, tint=None, saucer=True):
    """Pot with soil. Returns (soil height, soil radius)."""
    looks = {'terracotta': (sf.terracotta, None), 'concrete': (sf.concrete, None),
             'white': (None, (.83, .82, .79)), 'black': (None, (.03, .03, .032)), 'sage': (None, (.17, .22, .15))}
    tex, base_tint = looks[kind]
    if tex:
        m = real.material(kind, maps=tex(), tint=tint)
    else:
        m = real.material(kind + '-glaze', color=tint or base_tint, rough=.28 if kind != 'black' else .45)
    b, t = top * .7, max(.006, top * .055)
    lift = .012 if saucer else 0
    if kind == 'terracotta':
        lip = height * .19
        prof = [(0, 0), (b, 0), (top * .93, height - lip), (top * 1.03, height - lip + .003), (top * 1.06, height),
                (top * 1.06 - t * 1.3, height), (top * .9, height * .8), (top * .85, height * .7)]
    else:
        side = [(b * 1.05 + (top - b * 1.05) * math.sin(q * math.pi / 2) ** .9, height * q) for q in np.linspace(.03, 1, 14)]
        prof = [(0, 0), (b * .98, 0), *side, (top - t, height), (top - t * 1.2, height * .8), (top * .85, height * .7)]
    o = lathe('pot', round_profile(prof, top * .035), m, r=r, wob=.002)
    o.location.z = lift
    if saucer:
        lathe('saucer', round_profile([(0, 0), (b * 1.25, 0), (b * 1.5, .028), (b * 1.5 - t * .8, .028),
                                       (b * 1.22, .010), (0, .010)], .003), m, r=r)
    z = height * .87 + lift
    soil(r, top * .955, z)
    return z, top * .85


def soil(r, radius, z, n=26):
    m = real.material('soil', maps=sf.soil())
    a = np.linspace(0, 2 * math.pi, 41)
    q = np.linspace(0, 1, n)
    P = np.zeros((n, 41, 3))
    P[..., 0], P[..., 1] = np.outer(q, np.cos(a)) * radius, np.outer(q, np.sin(a)) * radius
    bumps = gaussian_filter(r.standard_normal((n, 40)), (1, 1.2), mode=('nearest', 'wrap'))
    bumps = np.concatenate([bumps, bumps[:, :1]], 1) * np.clip(q * 4, 0, 1)[:, None]
    P[..., 2] = z + bumps * .009 * min(1, radius / .1) + (1 - q[:, None] ** 2) * radius * .06
    g = Geo(m, 'soil')
    g.grid(P, P[..., :2] / .22 + .5)
    g.build()


# ---- trees -------------------------------------------------------------------

def twig_atlas(name, leafmaps, cutout, builder, size=2048, seed=1):
    """Photograph four leafy twigs from above into one 2x2 cut-out picture with a normal map.

    `builder(leaf_geo, stem_geo, origin, r)` grows a twig along +Y, about 1 long and 1 wide, near z = 0."""
    real.reset_scene()
    r = np.random.default_rng(seed)
    lg, sg = Geo(real.material('l', maps=leafmaps, cutout=cutout)), Geo(real.material('s', color=(.10, .07, .045)))
    for k in range(4):
        builder(lg, sg, np.array([k % 2 + .5, 1 - k // 2 + .02, 0.]), r)
    lg.build()
    sg.build()
    sc = bpy.context.scene
    cam = bpy.data.cameras.new('c')
    cam.type, cam.ortho_scale, cam.clip_end = 'ORTHO', 2, 50
    co = bpy.data.objects.new('c', cam)
    co.location = (1, 1, 10)
    sc.collection.objects.link(co)
    sc.camera = co
    sc.render.engine, sc.cycles.samples, sc.cycles.use_denoising = 'CYCLES', 12, False
    sc.render.film_transparent, sc.view_settings.view_transform = True, 'Standard'
    sc.render.resolution_x = sc.render.resolution_y = size
    sc.render.image_settings.file_format, sc.render.image_settings.color_mode = 'PNG', 'RGBA'
    got = {}
    for pas in ('color', 'normal'):
        for m in {m for o in real.meshes() for m in o.data.materials}:
            nt = m.node_tree
            out = next(n for n in nt.nodes if n.type == 'OUTPUT_MATERIAL')
            b = next(n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED')
            em, mix, tr = (nt.nodes.new('ShaderNode' + t) for t in ('Emission', 'MixShader', 'BsdfTransparent'))
            if pas == 'color':
                ao, mul = nt.nodes.new('ShaderNodeAmbientOcclusion'), nt.nodes.new('ShaderNodeVectorMath')
                ao.inputs['Distance'].default_value, ao.samples = .12, 8
                rng, base = nt.nodes.new('ShaderNodeMapRange'), b.inputs['Base Color']
                rng.inputs[3].default_value = .45
                nt.links.new(ao.outputs['AO'], rng.inputs[0])
                mul.operation = 'SCALE'
                if base.is_linked:
                    nt.links.new(base.links[0].from_socket, mul.inputs[0])
                else:
                    mul.inputs[0].default_value = base.default_value[:3]
                nt.links.new(rng.outputs[0], mul.inputs['Scale'])
                nt.links.new(mul.outputs[0], em.inputs[0])
            else:
                g, mad = nt.nodes.new('ShaderNodeNewGeometry'), nt.nodes.new('ShaderNodeVectorMath')
                mad.operation = 'MULTIPLY_ADD'
                mad.inputs[1].default_value = mad.inputs[2].default_value = (.5, .5, .5)
                nm = b.inputs['Normal']
                nt.links.new(nm.links[0].from_socket if nm.is_linked else g.outputs['Normal'], mad.inputs[0])
                nt.links.new(mad.outputs[0], em.inputs[0])
            al = b.inputs['Alpha']
            if al.is_linked:
                nt.links.new(al.links[0].from_socket, mix.inputs[0])
            else:
                mix.inputs[0].default_value = 1
            nt.links.new(tr.outputs[0], mix.inputs[1])
            nt.links.new(em.outputs[0], mix.inputs[2])
            nt.links.new(mix.outputs[0], out.inputs[0])
        if pas == 'normal':
            sc.view_settings.view_transform = 'Raw'
        sc.render.filepath = str(TMP / f'{name}-{pas}.png')
        bpy.ops.render.render(write_still=True)
        a = np.asarray(Image.open(sc.render.filepath).convert('RGBA')).copy()
        solid = a[..., 3] > 200
        idx = distance_transform_edt(~solid, return_distances=False, return_indices=True)
        rgb = a[..., :3][idx[0], idx[1]]
        if pas == 'normal':
            v = rgb / 127.5 - 1
            v[..., 2] = np.abs(v[..., 2]) + .25
            v /= np.linalg.norm(v, axis=2, keepdims=True)
            Image.fromarray(((v * .5 + .5) * 255).astype('uint8')).save(TMP / f'{name}-n.png')
            got['normal'] = TMP / f'{name}-n.png'
        else:
            Image.fromarray(np.dstack([rgb, a[..., 3]])).save(TMP / f'{name}-c.png')
            got['color'] = TMP / f'{name}-c.png'
    real.reset_scene()
    return got


def leafy_twig(width, n=11, size=.34, wide=.6, spread=1.0, pairs=False, droop=.5, full=False, stem=.008, tip=True,
               fold=.2, sub=0):
    """Twig builder for twig_atlas: leaves alternate (or sit in pairs) along a gently bent stem."""
    def go(lg, sg, o, r):
        def one(o, d, length, count, size):
            pts, _ = bow(o, d, length, 0, 10)
            pts[:, 0] += np.sin(np.linspace(0, 3, 10) + r.uniform(0, 6)) * .025 * length
            pts[:, 0] += pts[0, 0] * 0 + (o[0] - pts[0, 0])
            tube(sg, pts, np.linspace(stem, stem * .4, 10) * length, 6)
            for i in range(count):
                t = .16 + .84 * i / max(1, count - 1)
                p = np.array([np.interp(t, np.linspace(0, 1, 10), pts[:, j]) for j in range(3)])
                for sg_ in ((1, -1) if pairs else ((1,) if i % 2 else (-1,))):
                    a = spread * r.uniform(.75, 1.2) * (1 - .55 * t) * sg_
                    if tip and i == count - 1:
                        a = r.uniform(-.2, .2)
                    dd = unit(rot(unit(d), UP, -a) + UP * r.uniform(-.15, .45))
                    s = size * r.uniform(.75, 1.12) * (1 - .25 * abs(t - .5))
                    st, e = bow(p, dd, s * .22, .1, 4)
                    tube(sg, st, np.full(4, stem * .3), 4)
                    leaf(lg, st[-1], dd, rot(side_of(dd), dd, r.uniform(-.6, .6)), s, s * wide, width, r, droop=droop * r.uniform(.3, 1.3),
                         fold=fold, wave=.05, rows=8, cols=6 if full else 4, full=full)
        main = .97 - size * .75
        one(o, np.array([0, 1., 0]), main, n, size)
        for j in range(sub):
            t = .1 + .68 * j / max(1, sub)
            one(o + np.array([0, main * t, -.012 * (1 + j % 3)]), unit([(.85 if j % 2 else -.85), 1, 0]),
                (.52 - .3 * t) * (1 - size * .5), max(3, round(n * (.7 - .35 * t))), size * .95)
    return go


class Tree:
    crowd = 7  # most leaf cards allowed around one point

    def __init__(self, r, bark, twig, tile=1.2, card=.6, card_w=None, budget=None, centre=None, normal_mix=.5):
        self.r, self.bark, self.twig = r, bark, twig
        self.tile, self.card, self.cw, self.mix = tile, card, card_w or card, normal_mix
        self.cards, self.crown = [], centre

    def limb(self, p, d, length, radius, segs, wander=.12, lift=0., taper=.75, flare=0., sides=8, end=None):
        """Grow one limb and return its points, directions and radii."""
        r, d, p = self.r, unit(d), np.asarray(p, float)
        pts, ds = [p], [d]
        for i in range(segs):
            d = unit(d + r.normal(0, wander, 3) + UP * lift / segs)
            p = p + d * length / segs
            pts.append(p)
            ds.append(d)
        t = np.linspace(0, 1, segs + 1)
        rad = radius * (1 - taper * t ** 1.1)
        if end is not None:
            rad[-1] = end
        tube(self.bark, pts, rad, sides, self.tile, flare, r)
        return np.array(pts), np.array(ds), rad

    def leafcard(self, p, d, scale=1.):
        self.cards.append((np.asarray(p, float), unit(d), scale * self.r.uniform(.8, 1.2)))

    def at(self, L, t):
        pts, ds, rad = L
        x = t * (len(pts) - 1)
        i = min(int(x), len(pts) - 2)
        f = x - i
        return pts[i] * (1 - f) + pts[i + 1] * f, unit(ds[i] * (1 - f) + ds[i + 1] * f), rad[i] * (1 - f) + rad[i + 1] * f

    def even(self, c, most=None):
        """Thin crowded foliage and drop stray tufts, so the crown has no dark lump and no lone clumps."""
        most, tree = most or self.crowd, cKDTree(c)
        near = tree.query_ball_point(c, self.card * .55)
        kept, count = np.zeros(len(c), bool), np.zeros(len(c), int)
        for i in self.r.permutation(len(c)):
            if count[i] < most:
                kept[i] = True
                count[near[i]] += 1
        wide = tree.query_ball_point(c, self.card * 1.6, return_length=True)
        kept &= wide > np.percentile(wide, 50) * .12
        self.cards = [x for x, k in zip(self.cards, kept) if k]
        return c[kept]

    def finish(self, droop=.5):
        """Write the leaf cards, with normals that follow the crown so it shades as one volume."""
        r = self.r
        if self.cards:
            c = np.array([x[0] for x in self.cards])
            c = self.even(c)
            mid = np.array(self.crown) if self.crown is not None else (c.min(0) + c.max(0)) / 2 - UP * (np.ptp(c[:, 2]) * .15)
            for p, d, s in self.cards:
                L, W, k = self.card * s, self.cw * s, r.integers(4)
                side = side_of(d, r.normal(0, .7))
                if np.dot(np.cross(side, d), p - mid) < 0:
                    side = -side  # the front of every card looks out of the crown
                rows, dirn, q = [], d, p - d * L * .03
                nr = []
                for i in range(3):
                    up = np.cross(side, dirn)
                    rows.append([q - side * W / 2 - up * W * .1, q + up * W * .04, q + side * W / 2 - up * W * .1])
                    o = unit(unit(q - mid) + UP * .45)  # leaves glow from above, so shaded sides stay green
                    face = up if np.dot(up, o) >= 0 else -up
                    nr.append([unit(o * self.mix + face * (1 - self.mix) + side * e * .25) for e in (-1, 0, 1)])
                    dirn = rot(dirn, side, -droop * .5)
                    q = q + dirn * L / 2
                UV = np.array([[[(u + k % 2) / 2, (v + 1 - k // 2) / 2] for u in (0, .5, 1)] for v in (0, .5, 1)])
                rows = np.array(rows)
                rows[..., 2] = np.maximum(rows[..., 2], .02)  # low boughs rest on the ground
                self.twig.grid(rows, UV, np.array(nr), tone=leaf_tone(self.twig.n, 1.2, 0))
        self.bark.build()
        self.twig.build()
