"""Modelling kit for the realistic office set, on top of ../../tools/real.py.
Metres, Z up, front towards -Y. Builders call reset(), mat(), part(), shapes, then the build script exports."""
import bpy, bmesh, fcntl, json, math, os, random, hashlib, sys, tempfile
import numpy as np
from mathutils import Vector, Matrix, Euler, noise
from PIL import Image, ImageDraw, ImageFont, ImageFilter

from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'tools'))
import real

GEN = str(real.CACHE / 'office-own') + '/'
os.makedirs(GEN, exist_ok=True)
OWN = {'plastic', 'gloss', 'blast', 'brushed', 'rubber', 'paper', 'pages', 'cork', 'perf', 'mesh', 'cloth', 'flat', 'expanded'}
pi, sin, cos = math.pi, math.sin, math.cos
rng = random.Random(1)
MATS, PARTS = {}, []
FONTS = '/usr/share/fonts/opentype/inter/'


def font(size, w='Medium'):
    return ImageFont.truetype(FONTS + f'Inter-{w}.otf', int(size))


def reset(seed):
    global rng
    real.reset()
    MATS.clear(); PARTS.clear(); rng = random.Random(seed)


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
        return nmap(h, .06), .05 * smudge(n, seed), a + .012 * fnoise(n, 30, 30, seed + 5), al, metal
    if kind == 'gloss':
        return None, .07 * smudge(n, seed), a, al, metal
    if kind == 'blast':
        return nmap(fnoise(n, 1.1, 1.1, seed), .045), .035 * np.clip(fnoise(n, 45, 45, seed), -2, 2), a + .012 * fnoise(n, 1.2, 1.2, seed + 3), al, metal
    if kind == 'brushed':
        h = fnoise(n, 60, .7, seed) + .5 * fnoise(n, 20, 1.4, seed + 1)
        return nmap(h, .06), .06 * h / 2 + .04 * smudge(n, seed), a + .035 * h, al, metal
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


def save(arr, name, q=88):
    im = arr if isinstance(arr, Image.Image) else Image.fromarray(np.clip(arr, 0, 255).astype('uint8'))
    p = GEN + name
    t = f'{p}.{os.getpid()}.{p[-3:]}'      # several builds may write the same map at once
    im.save(t, quality=q, subsampling=0) if p.endswith('jpg') else im.save(t)
    os.replace(t, p)
    return p


def photo(kind, color, tint):
    """A Poly Haven CC0 set, recoloured around its own mean by `tint` (0 keep, 1 full)."""
    f = real.haven_maps(kind)
    d = np.asarray(Image.open(f['color']).convert('RGB')) / 255.
    r = np.asarray(Image.open(f['arm']).convert('RGB').resize(d.shape[1::-1]))[..., 1] / 255.
    if color is not None:
        m = d.mean((0, 1)); c = np.array(lin(color))
        lum = d.mean(2, keepdims=True) / m.mean()
        d = (1 - tint) * d * (c / m) + tint * lum * c
    return d, r, str(f['normal'])


_wire = real._wire


def wire(m, tex=None):
    """real._wire plus what screens, lacquer and tinted glass need."""
    s = json.loads(m['real']); x = json.loads(m['office']) if 'office' in m else {}; maps = tex or s['maps']
    _wire(m, tex)
    nt = m.node_tree; b = next(n for n in nt.nodes if n.type == 'BSDF_PRINCIPLED')
    if x.get('coat'): b.inputs['Coat Weight'].default_value = x['coat']; b.inputs['Coat Roughness'].default_value = .05
    if x.get('sheen'): b.inputs['Sheen Weight'].default_value = x['sheen']; b.inputs['Sheen Roughness'].default_value = .5
    if x.get('alpha', 1) < 1: b.inputs['Alpha'].default_value = x['alpha']; m.surface_render_method = 'BLENDED'
    if 'emit' in maps:
        t = nt.nodes.new('ShaderNodeTexImage'); t.image = bpy.data.images.load(str(maps['emit']), check_existing=True)
        nt.links.new(t.outputs[0], b.inputs['Emission Color']); b.inputs['Emission Strength'].default_value = x.get('estr', 1)


_done = {}


def pack(m, tmp, size):
    """real._pack, writing a map shared by several materials once."""
    s = json.loads(m['real']); out = {}
    for kind, path in s['maps'].items():
        key = (str(tmp), kind, path)
        if key not in _done:
            keep = m['real']; m['real'] = json.dumps({**s, 'maps': {kind: path}})
            _done[key] = PACK(m, tmp, 4096 if kind == 'emit' else size)[kind]; m['real'] = keep
        out[kind] = _done[key]
    return out


PACK = real._pack
real._wire, real._pack = wire, pack


def mat(name, kind='plastic', color='#222222', rough=.5, metal=0., size=.1, n=1.2, coat=0., alpha=1.,
        emit=None, estr=1., pic=None, tint=1., sheen=0.):
    """size: metres one tile covers. pic: a picture used once over 0..1 UVs. emit: emissive picture or colour."""
    if name in MATS: return name
    tag = name + '_' + hashlib.md5(repr((kind, color, rough, metal, pic, tint)).encode()).hexdigest()[:6]
    al = nor = None
    if pic is not None:
        d = np.asarray(pic.convert('RGB')) / 255. if isinstance(pic, Image.Image) else np.asarray(Image.open(pic).convert('RGB')) / 255.
        if isinstance(pic, Image.Image): tag = name + '_' + hashlib.md5(pic.tobytes()).hexdigest()[:6]
        _, rd, _, _, _ = surface('gloss'); orm = np.dstack([rd * 0 + 1, np.clip(rough + rd, .03, 1), rd * 0 + metal])
        size = None
    elif kind not in OWN:
        d, r, nor = photo(kind, color, tint)
        r = np.clip(r * rough / max(r.mean(), .01), .05, 1); orm = np.dstack([r * 0 + 1, r, r * 0 + metal])
    else:
        nm, rd, a, al, mm = surface(kind)
        c = np.array(lin(color)); d = a[..., None] * c
        orm = np.dstack([a * 0 + 1, np.clip(rough + rd, .04, 1), (mm if mm is not None else 1) * (a * 0 + metal)])
        if nm is not None: nor = save(nm, f'nor_{kind}.jpg', 90)
    d8 = np.clip(d * 255, 0, 255).astype('uint8')
    if al is not None:
        cp = save(np.dstack([d8, (al * 255).astype('uint8')]), tag + '_c.png')
    else: cp = save(d8, tag + '_c.jpg')
    maps = {'color': cp, 'arm': save(orm * 255, tag + '_o.jpg')}
    if nor and n: maps['normal'] = nor
    glow = None
    if isinstance(emit, str): glow = [*[v ** 2.2 for v in lin(emit)], estr]
    elif emit is not None: maps['emit'] = save(emit, tag + '_e.jpg', 92)
    m = real.material(name, rough=rough, metal=metal, maps=maps, cutout=al is not None, normal=n, emit=glow)
    m['office'] = json.dumps({'coat': coat, 'sheen': sheen, 'alpha': alpha, 'estr': estr}); wire(m)
    m['size'] = size or 0.
    MATS[name] = m
    return name


# ---------------------------------------------------------------- geometry
class P:
    """A movable part: objects made while it is current are joined under one node with its origin at the pivot."""
    def __init__(s, name, pivot=(0, 0, 0), rot=(0, 0, 0)): s.name, s.pivot, s.rot, s.obs = name, Vector(pivot), rot, []


def part(name, pivot=(0, 0, 0), rot=(0, 0, 0)):
    p = P(name, pivot, rot); PARTS.append(p); return p


def boxuv(me, size, g, seed_off=True):
    """Box projection in metres; the texture's V axis follows grain axis g."""
    uv = me.uv_layers.get('UVMap') or me.uv_layers.new(name='UVMap')
    ou, ov = (rng.random(), rng.random()) if seed_off else (0, 0)
    for p in me.polygons:
        n = p.normal; k = max(range(3), key=lambda i: abs(n[i]))
        ax = [i for i in range(3) if i != k]
        if g in ax: v = g; u = [i for i in ax if i != g][0]
        else: u, v = ax
        su = 1 if (n[k] > 0) == ((u, v, k) in ((0, 1, 2), (1, 2, 0), (2, 0, 1))) else -1
        for li in p.loop_indices:
            c = me.vertices[me.loops[li].vertex_index].co
            uv.data[li].uv = (su * c[u] / size + ou, c[v] / size + ov)


def add(me, m, loc=(0, 0, 0), rot=(0, 0, 0), g=2, uv='box', b=0, seg=2, smooth=35, sub=0, name='o'):
    ob = bpy.data.objects.new(name, me); bpy.context.collection.objects.link(ob)
    for p in me.polygons: p.use_smooth = True
    if b:
        q = ob.modifiers.new('b', 'BEVEL'); q.width = b; q.segments = seg; q.limit_method = 'ANGLE'
        q.angle_limit = math.radians(30); q.harden_normals = False; q.use_clamp_overlap = True; q.miter_outer = 'MITER_ARC'
        q = ob.modifiers.new('w', 'WEIGHTED_NORMAL'); q.keep_sharp = True; q.weight = 100
    if sub: q = ob.modifiers.new('s', 'SUBSURF'); q.levels = q.render_levels = sub
    if smooth and not b: me.set_sharp_from_angle(angle=math.radians(smooth))
    if b or sub:
        dg = bpy.context.evaluated_depsgraph_get()
        ob.data = bpy.data.meshes.new_from_object(ob.evaluated_get(dg)); ob.modifiers.clear(); me = ob.data
    mt = MATS[m]; me.materials.clear(); me.materials.append(mt)
    if uv == 'box': boxuv(me, mt['size'] or .1, g)
    ob.matrix_world = Matrix.Translation(loc) @ Euler(rot).to_matrix().to_4x4()
    if not PARTS: part('body')
    PARTS[-1].obs.append(ob)
    return ob


def bm_mesh(bm):
    me = bpy.data.meshes.new('m'); bmesh.ops.recalc_face_normals(bm, faces=bm.faces); bm.to_mesh(me); bm.free(); return me


def box(d, loc, m, b=.002, seg=2, **k):
    bm = bmesh.new(); bmesh.ops.create_cube(bm, size=1); bmesh.ops.scale(bm, vec=d, verts=bm.verts)
    return add(bm_mesh(bm), m, loc, b=min(b, min(d) * .49), seg=seg, **k)


def rr(w, h, r, n=8, r2=None):
    """Rounded-rectangle outline, centred."""
    out = []; rs = [r, r, r2 if r2 is not None else r, r2 if r2 is not None else r]
    for q, (sx, sy) in enumerate(((1, 1), (-1, 1), (-1, -1), (1, -1))):
        R = max(rs[q], 1e-5)
        for i in range(n + 1):
            a = (q + i / n) * pi / 2; out.append((sx * (w / 2 - R) + R * cos(a), sy * (h / 2 - R) + R * sin(a)))
    return out


def prism(poly, d, loc, m, axis='z', b=.001, seg=2, holes=(), **k):
    """Extrude an outline by d, centred on loc. axis: extrusion direction. x: outline is (y,z); y: (x,z)."""
    bm = bmesh.new()
    vs = [bm.verts.new((x, y, -d / 2)) for x, y in poly]
    f = bm.faces.new(vs)
    top = bmesh.ops.extrude_face_region(bm, geom=[f])
    bmesh.ops.translate(bm, vec=(0, 0, d), verts=[v for v in top['geom'] if isinstance(v, bmesh.types.BMVert)])
    me = bm_mesh(bm); orient(me, axis)
    if holes:
        ob = bpy.data.objects.new('t', me); bpy.context.collection.objects.link(ob); cs = []
        for h in holes:
            bh = bmesh.new(); f = bh.faces.new([bh.verts.new((x, y, -d * 3)) for x, y in h])
            t = bmesh.ops.extrude_face_region(bh, geom=[f])
            bmesh.ops.translate(bh, vec=(0, 0, d * 6), verts=[v for v in t['geom'] if isinstance(v, bmesh.types.BMVert)])
            c = bpy.data.objects.new('c', bm_mesh(bh)); orient(c.data, axis); bpy.context.collection.objects.link(c); cs.append(c)
        me = cut(ob, cs)
    return add(me, m, loc, b=b, seg=seg, **k)


def orient(me, axis):
    if axis == 'x': me.transform(Matrix(((0, 0, 1, 0), (1, 0, 0, 0), (0, 1, 0, 0), (0, 0, 0, 1))))
    if axis == 'y': me.transform(Matrix(((1, 0, 0, 0), (0, 0, -1, 0), (0, 1, 0, 0), (0, 0, 0, 1))))


def cut(ob, cutters, op='DIFFERENCE'):
    for c in cutters:
        q = ob.modifiers.new('x', 'BOOLEAN'); q.operation = op; q.object = c; q.solver = 'EXACT'
    dg = bpy.context.evaluated_depsgraph_get(); dg.update()
    me = bpy.data.meshes.new_from_object(ob.evaluated_get(dg))
    for o in [ob, *cutters]: bpy.data.objects.remove(o)
    return me


def lathe(prof, loc, m, n=48, axis='z', vscale=None, smooth=35, **k):
    """prof: (radius, height) from bottom to top. UVs wrap round the axis in metres."""
    bm = bmesh.new(); uvl = bm.loops.layers.uv.new('UVMap'); size = MATS[m]['size'] or .1
    R = max(r for r, _ in prof); turns = max(1, round(2 * pi * R / size)); rings = []; s = [0]
    for i in range(1, len(prof)): s.append(s[-1] + math.dist(prof[i], prof[i - 1]))
    for r, z in prof:
        rings.append([bm.verts.new((0, 0, z))] if r < 1e-6 else [bm.verts.new((r * cos(2 * pi * j / n), r * sin(2 * pi * j / n), z)) for j in range(n)])
    for i in range(len(prof) - 1):
        A, B = rings[i], rings[i + 1]
        if len(A) == len(B) == 1: continue
        for j in range(n):
            j2 = (j + 1) % n; U = lambda t: t * turns / n
            if len(A) == 1: c = [(A[0], j + .5, i), (B[j2], j + 1, i + 1), (B[j], j, i + 1)]
            elif len(B) == 1: c = [(A[j], j, i), (A[j2], j + 1, i), (B[0], j + .5, i + 1)]
            else: c = [(A[j], j, i), (A[j2], j + 1, i), (B[j2], j + 1, i + 1), (B[j], j, i + 1)]
            f = bm.faces.new([v for v, _, _ in c])
            for l, (_, jj, ii) in zip(f.loops, c): l[uvl].uv = (U(jj), s[ii] / size)
    me = bpy.data.meshes.new('m'); bmesh.ops.recalc_face_normals(bm, faces=bm.faces); bm.to_mesh(me); bm.free(); orient(me, axis)
    return add(me, m, loc, uv=None, smooth=smooth, **k)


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


def tube(pts, r, m, n=12, sec=None, closed=False, caps=True, up=None, **k):
    """Sweep a round (or given `sec`) section along points. r may be a function of 0..1."""
    pts = [Vector(p) for p in pts]; bm = bmesh.new(); uvl = bm.loops.layers.uv.new('UVMap'); size = MATS[m]['size'] or .1
    N = len(pts); T = []
    for i in range(N):
        a, b = (pts[(i - 1) % N], pts[(i + 1) % N]) if closed else (pts[max(i - 1, 0)], pts[min(i + 1, N - 1)])
        T.append((b - a).normalized())
    u = Vector(up) if up else (Vector((0, 0, 1)) if abs(T[0].z) < .9 else Vector((1, 0, 0)))
    rings, L = [], [0]
    for i in range(N):
        if i: L.append(L[-1] + (pts[i] - pts[i - 1]).length)
        u = (u - T[i] * u.dot(T[i])).normalized(); w = T[i].cross(u)
        R = r(i / (N - 1)) if callable(r) else r
        S = sec or [(cos(2 * pi * j / n), sin(2 * pi * j / n)) for j in range(n)]
        rings.append([bm.verts.new(pts[i] + (u * y + w * x) * R) for x, y in S])
    M = len(rings[0]); per = sum(((rings[0][j].co - rings[0][j - 1].co).length for j in range(M)))
    for i in range(N if closed else N - 1):
        A, B = rings[i], rings[(i + 1) % N]; l0, l1 = L[i], L[i + 1] if i + 1 < N else L[i] + (pts[0] - pts[-1]).length
        for j in range(M):
            j2 = (j + 1) % M; f = bm.faces.new((A[j], A[j2], B[j2], B[j])); t = max(per / size, .001)
            for l, q in zip(f.loops, ((j / M * t, l0 / size), ((j + 1) / M * t, l0 / size), ((j + 1) / M * t, l1 / size), (j / M * t, l1 / size))): l[uvl].uv = q
    if caps and not closed: bm.faces.new(rings[0]); bm.faces.new(rings[-1])
    return add(bm_mesh(bm), m, uv=None, **k)


def grid(fn, nu, nv, m, thick=0, uv='metres', closed_u=False, loc=(0, 0, 0), rot=(0, 0, 0), sub=0, smooth=50):
    """Surface from fn(u, v) -> point, u, v in 0..1. thick makes it a shell."""
    bm = bmesh.new(); uvl = bm.loops.layers.uv.new('UVMap'); size = MATS[m]['size'] or 1
    V = [[Vector(fn(i / nu, j / nv)) for j in range(nv + 1)] for i in range(nu + 1)]
    su = [0]; sv = [0]; mj, mi = nv // 2, nu // 2
    for i in range(nu): su.append(su[-1] + (V[i + 1][mj] - V[i][mj]).length)
    for j in range(nv): sv.append(sv[-1] + (V[mi][j + 1] - V[mi][j]).length)
    B = [[bm.verts.new(p) for p in r] for r in (V[:-1] if closed_u else V)]
    for i in range(nu):
        for j in range(nv):
            q = ((i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1))
            f = bm.faces.new([B[a % len(B)][b] for a, b in q])
            for l, (a, b) in zip(f.loops, q):
                l[uvl].uv = (a / nu, b / nv) if uv == 'unit' else (su[a] / size, sv[b] / size)
    me = bpy.data.meshes.new('m'); bm.to_mesh(me); bm.free()
    if thick:
        ob = bpy.data.objects.new('t', me); bpy.context.collection.objects.link(ob)
        q = ob.modifiers.new('s', 'SOLIDIFY'); q.thickness = thick; q.offset = 0; me = cut(ob, [])
    return add(me, m, loc, rot, uv=None, sub=sub, smooth=smooth)


def cushion(w, d, h, loc, m, rot=(0, 0, 0), p=5, puff=.35, n=28, wrinkle=.004, seam=None, shape=None, g=1, dimple=()):
    """Upholstered pad: superellipse plan, crowned faces, crease noise, optional piping material."""
    bm = bmesh.new(); bmesh.ops.create_cube(bm, size=2)
    bmesh.ops.subdivide_edges(bm, edges=bm.edges, cuts=n, use_grid_fill=True); s0 = rng.random() * 50
    for v in bm.verts:
        x, y, z = v.co; q = 9
        k = max(abs(x), abs(y), abs(z)) / (abs(x) ** q + abs(y) ** q + abs(z) ** q) ** (1 / q); x, y, z = x * k, y * k, z * k
        crown = (1 - abs(x) ** 2.4) ** .5 * (1 - abs(y) ** 2.4) ** .5 if abs(x) < 1 and abs(y) < 1 else 0
        zz = z * (1 - puff + puff * crown); X, Y, Z = x * w / 2, y * d / 2, zz * h / 2
        e = max(abs(x), abs(y))
        nz = noise.noise(Vector((X * 9 + s0, Y * 9, Z * 9))) * .6 + noise.noise(Vector((X * 22 * (1 + abs(y)), Y * 22 * (1 + abs(x)), s0))) * .5 * e ** 3
        Z += wrinkle * nz * (1 if z > 0 else .3) * (1 if abs(z) > .3 else .4)
        for dx, dy, dr, dd in dimple:
            t = math.hypot(X - dx, Y - dy) / dr
            if z > 0: Z -= dd * math.exp(-t * t)
        v.co = (X, Y, Z)
        if shape: v.co = shape(v.co)
    ob = add(bm_mesh(bm), m, loc, rot, g=g, smooth=0)
    if seam:
        pts = []
        for i in range(96):
            a = 2 * pi * i / 96; c, s = cos(a), sin(a); k = 1 / (abs(c) ** 9 + abs(s) ** 9) ** (1 / 9)
            q = Vector((c * k * w / 2, s * k * d / 2, 0)); pts.append(shape(q) if shape else q)
        M4 = Matrix.Translation(loc) @ Euler(rot).to_matrix().to_4x4()
        tube([M4 @ q for q in pts], .0032, seam, n=8, closed=True)
    return ob


def decal(w, h, loc, m, rot=(0, 0, 0), poly=None):
    """A flat picture facing -Y (upright, readable from the front) before `rot`. poly: outline in metres."""
    pts = poly or [(-w / 2, -h / 2), (w / 2, -h / 2), (w / 2, h / 2), (-w / 2, h / 2)]
    bm = bmesh.new(); uvl = bm.loops.layers.uv.new('UVMap')
    f = bm.faces.new([bm.verts.new((x, 0, y)) for x, y in pts])
    for l, (x, y) in zip(f.loops, pts): l[uvl].uv = (x / w + .5, y / h + .5)
    me = bpy.data.meshes.new('m'); f.normal_update()
    if f.normal.y > 0: f.normal_flip()
    bm.to_mesh(me); bm.free()
    return add(me, m, loc, rot, uv=None, smooth=0)


FLAT = (-pi / 2, 0, 0)  # lays a decal face up, its top edge towards the back


def screw(loc, r, m, axis='z', s=1):
    """Small countersunk hex-socket head. s flips it."""
    p = [(0, -r * .55), (r * .5, -r * .55), (r * .52, 0), (r * .85, 0), (r, -r * .12), (r, -r * .5)]
    return lathe([(a, z * s) for a, z in p], loc, m, n=18, axis=axis)


def place(ob, M):
    ob.matrix_world = M @ ob.matrix_world; return ob


def glass(name='glass', color=(.95, .97, .97), rough=.02):
    if name not in MATS:
        m = real.material(name, color=color, rough=rough, glass=True); m['size'] = 1.; MATS[name] = m
    return name


# ---------------------------------------------------------------- shared details
def blob(balls, m, loc=(0, 0, 0), voxel=.002, smooth=8, **k):
    """One skin over overlapping ellipsoids: (centre, radii, rotation)."""
    bm = bmesh.new()
    for c, r, *e in balls:
        M = Matrix.Translation(c) @ Euler(e[0] if e else (0, 0, 0)).to_matrix().to_4x4() @ Matrix.Diagonal((*r, 1))
        bmesh.ops.create_uvsphere(bm, u_segments=40, v_segments=24, radius=1, matrix=M)
    me = bpy.data.meshes.new('m'); bm.to_mesh(me); bm.free()
    ob = bpy.data.objects.new('t', me); bpy.context.collection.objects.link(ob)
    q = ob.modifiers.new('r', 'REMESH'); q.mode = 'VOXEL'; q.voxel_size = voxel
    q = ob.modifiers.new('s', 'SMOOTH'); q.iterations = smooth; q.factor = .5
    return add(cut(ob, []), m, loc, smooth=0, **k)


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
        q.text((ch * .10, 32), t, font=font(fs, 'SemiBold'), fill=255, anchor='lm'); q.text((ch * .95, 32), r.choice(['A. Marlow', 'R. Tane', 'J. Holt', 'M. Osei', 'L. Brandt', 'E. Nakano'])[3:], font=font(18), fill=255, anchor='rm'); g = g.rotate(-90, expand=True); im.paste(ink, (x, y), g)
        if style in (0, 2):
            for yy in (18, 26, ch - 20): d.rectangle([x, y + yy, x + 64, y + yy + 2], fill=ink)
        if style == 1: d.rectangle([x, y + ch - 60, x + 64, y + ch - 1], fill=COVERS[(i * 7 + 3) % len(COVERS)])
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
    bm = bmesh.new(); uvl = bm.loops.layers.uv.new('UVMap'); U = [(.25 * (-f - .001)) if f < 0 else f for f in fr]
    lay = [[[bm.verts.new((x, y, z)) for x, y in P] for z in (0, H)] for P in (pts, inn)]
    n = len(pts)
    def quad(vs, uv):
        f = bm.faces.new(vs)
        for l, (a, b) in zip(f.loops, uv): l[uvl].uv = (u0 + a * du * .992 + .004 * du, v0 + b * dv)
    for k in range(n - 1):
        a, b = U[k], U[k + 1]
        if fr[k] == .955 and fr[k + 1] < 0: a = b
        if fr[k] < 0 and fr[k + 1] == .27: b = a
        quad((lay[0][0][k], lay[0][0][k + 1], lay[0][1][k + 1], lay[0][1][k]), ((a, 0), (b, 0), (b, 1), (a, 1))); quad((lay[1][0][k + 1], lay[1][0][k], lay[1][1][k], lay[1][1][k + 1]), ((.95, .1), (.95, .1), (.95, .12), (.95, .12)))
        for z in (0, 1): quad((lay[0][z][k], lay[0][z][k + 1], lay[1][z][k + 1], lay[1][z][k]) if z else (lay[0][z][k + 1], lay[0][z][k], lay[1][z][k], lay[1][z][k + 1]), ((a, z), (b, z), (b, z), (a, z)))
    for k in (0, n - 1): quad((lay[0][0][k], lay[0][1][k], lay[1][1][k], lay[1][0][k]), ((.99, 0), (.99, 1), (.98, 1), (.98, 0)))
    o.append(add(bm_mesh(bm), m, uv=None, smooth=40))
    o.append(prism([(x, y) for x, y in rr(T - 2 * t - .0001, D - lip - t - .001, .0008, 2)], H - 2 * lip, (0, -lip / 2 + t / 2 + .0002, H / 2), pages, b=0, g=0))
    for q in o: place(q, M)
    return o


# ---------------------------------------------------------------- finish
def finish(id, title, tags, tex=2048):
    """Join each part under one named object at its pivot and export through the shared tool."""
    bpy.context.view_layer.update()
    for p in PARTS:
        if not p.obs: continue
        for o in bpy.data.objects: o.select_set(False)
        for o in p.obs: o.select_set(True)
        bpy.context.view_layer.objects.active = p.obs[0]
        if len(p.obs) > 1: bpy.ops.object.join()
        o = p.obs[0]; o.name = o.data.name = p.name
        T = Matrix.Translation(p.pivot)
        o.data.transform(T.inverted() @ o.matrix_world); o.matrix_world = T @ Euler(p.rot).to_matrix().to_4x4()
        for a in list(o.data.attributes):
            if a.name.startswith('bevel') or a.name == 'crease_edge': o.data.attributes.remove(a)
    with open(real.CACHE / 'office.lock', 'w') as f:
        fcntl.flock(f, fcntl.LOCK_EX)
        real.export('office', id, title, tags, tex=tex)
        idx = real.ROOT / 'office/index.json'; d = json.loads(idx.read_text()); d[id]['own_textures'] = True
        idx.write_text(json.dumps(d, indent=1, ensure_ascii=False) + '\n')
