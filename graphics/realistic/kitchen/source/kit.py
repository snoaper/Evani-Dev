"""Hard-surface modelling helpers for the kitchen set. Inputs are millimetres;
x is right, y is back (the front faces -y), z is up. Files are written in metres."""
import math, os
import bpy, bmesh
import numpy as np
from mathutils import Vector, Matrix
from mathutils.geometry import interpolate_bezier
import surfaces
import real

MM = 0.001
_nodes, _cur, _mats = {}, 'body', {}


def reset():
    global _cur
    real.reset()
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


def _add(me, mat, b=0, seg=2, uv='box', grain='z', sub=0, smooth=40):
    ob = bpy.data.objects.new(mat, me)
    bpy.context.scene.collection.objects.link(ob)
    ob['b'], ob['seg'], ob['uv'], ob['grain'], ob['sub'], ob['smooth'] = b, seg, uv, grain, sub, smooth
    ob['mat'] = mat
    if not sub and uv == 'box' and max(ob.dimensions) > 220: ob['sub'] = 90
    _nodes[_cur]['objs'].append(ob)
    return ob


def _mesh(verts, faces, uvs=None):
    me = bpy.data.meshes.new('m')
    me.from_pydata([tuple(v) for v in verts], [], faces)
    if uvs is not None:
        lay = me.uv_layers.new(name='UVMap')
        i = 0
        for f in uvs:
            for u in f:
                lay.data[i].uv = u; i += 1
    me.validate(clean_customdata=False)
    return me


def box(x0, x1, y0, y1, z0, z1, mat, b=1.0, seg=2, **k):
    v = [(x, y, z) for z in (z0, z1) for y in (y0, y1) for x in (x0, x1)]
    f = [(0, 2, 3, 1), (4, 5, 7, 6), (0, 1, 5, 4), (2, 6, 7, 3), (0, 4, 6, 2), (1, 3, 7, 5)]
    return _add(_mesh(v, f), mat, b, seg, **k)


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


_AX = {'z': lambda u, v, w: (u, v, w), 'y': lambda u, v, w: (u, w, v), 'x': lambda u, v, w: (w, u, v)}


def ext(pts, a, b_, mat, axis='z', b=1.0, seg=2, **k):
    """Extrude an outline. axis z: points are (x, y); y: (x, z); x: (y, z)."""
    n, m = len(pts), _AX[axis]
    v = [m(p[0], p[1], a) for p in pts]+[m(p[0], p[1], b_) for p in pts]
    f = [tuple(range(n))[::-1], tuple(range(n, 2*n))]+[(i, (i+1) % n, n+(i+1) % n, n+i) for i in range(n)]
    me = _mesh(v, f)
    bm = bmesh.new(); bm.from_mesh(me); bmesh.ops.recalc_face_normals(bm, faces=bm.faces); bm.to_mesh(me); bm.free()
    return _add(me, mat, b, seg, **k)


def fillet(pts, r=2, n=5, closed=False):
    """Round the corners of a 2D or 3D polyline. A point may carry its own radius: (point, r)."""
    P, R = [], []
    for p in pts:
        if isinstance(p[0], (tuple, list)):
            P.append(Vector(p[0])); R.append(p[1])
        else:
            P.append(Vector(p)); R.append(r)
    out, m = [], len(P)
    for i in range(m):
        if not closed and i in (0, m-1) or R[i] <= 0:
            out.append(P[i]); continue
        a, c, d = P[i-1], P[i], P[(i+1) % m]
        u, v = (a-c), (d-c)
        if u.length < 1e-6 or v.length < 1e-6:
            continue
        ang = u.angle(v)
        if ang > math.pi-.02:
            out.append(c); continue
        t = min(R[i]/math.tan(ang/2), u.length*.499, v.length*.499)
        q = t*math.tan(ang/2)
        u.normalize(); v.normalize()
        ctr = c+(u+v).normalized()*(q/math.sin(ang/2))
        s, e = c+u*t-ctr, c+v*t-ctr
        tot = s.angle(e)
        k = max(2, int(math.ceil(n*tot/(math.pi/2))))
        for j in range(k+1):
            w = j/k
            out.append(ctr+(s*math.sin((1-w)*tot)+e*math.sin(w*tot))/math.sin(tot))
    return out


def lathe(prof, mat, at=(0, 0, 0), axis='z', n=64, r=0, a0=0, sharp=False, **k):
    """Revolve a (radius, height) profile; corners are filleted by r."""
    p = [tuple(q) for q in fillet([((a[0][0], a[0][1]), a[1]) if isinstance(a[0], tuple) else a for a in prof], r)] if r else [a[0] if isinstance(a[0], tuple) else a for a in prof]
    m = _AX[axis]
    flip = -1 if axis == 'y' else 1
    verts, faces, uvs = [], [], []
    rmax = max(q[0] for q in p)
    arc = [0]
    for i in range(1, len(p)):
        arc.append(arc[-1]+math.dist(p[i], p[i-1]))
    for q in p:
        for j in range(n):
            t = a0+2*math.pi*j/n
            verts.append(Vector(m(q[0]*math.cos(t), flip*q[0]*math.sin(t), q[1]))+Vector(at))
    for i in range(len(p)-1):
        for j in range(n):
            j2 = (j+1) % n
            a, b, c, d = i*n+j, i*n+j2, (i+1)*n+j2, (i+1)*n+j
            ua, ub = 2*math.pi*rmax*j/n, 2*math.pi*rmax*(j+1)/n
            if p[i][0] < 1e-4 and p[i+1][0] < 1e-4: continue
            if p[i][0] < 1e-4:
                faces.append((a, c, d)); uvs.append(((ua, arc[i]), (ub, arc[i+1]), (ua, arc[i+1])))
            elif p[i+1][0] < 1e-4:
                faces.append((a, b, d)); uvs.append(((ua, arc[i]), (ub, arc[i]), (ua, arc[i+1])))
            else:
                faces.append((a, b, c, d)); uvs.append(((ua, arc[i]), (ub, arc[i]), (ub, arc[i+1]), (ua, arc[i+1])))
    me = _mesh(verts, faces, uvs)
    bm = bmesh.new(); bm.from_mesh(me)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-4)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(me); bm.free()
    k.setdefault('smooth', 35)
    return _add(me, mat, 0, uv='keep', **k)


def tube(pts, rad, mat, bend=0, n=16, cap=True, closed=False, sect=None, twist=None, nb=8, **k):
    """Sweep a round (or `sect` outline) section along a path. rad may be a list per point (then bend must be 0)."""
    P = fillet(pts, bend, nb, closed) if bend else [Vector(p) for p in pts]
    m = len(P)
    rs = list(rad) if isinstance(rad, (list, tuple)) else [rad]*m
    if len(rs) != m: rs = list(np.interp(np.linspace(0, 1, m), np.linspace(0, 1, len(rs)), rs))
    T = []
    for i in range(m):
        a = P[i-1] if (i or closed) else P[0]
        b = P[(i+1) % m] if (i < m-1 or closed) else P[-1]
        T.append((b-a).normalized())
    up = Vector((0, 0, 1)) if abs(T[0].z) < .9 else Vector((0, 1, 0))
    if twist: up = Vector(twist)
    N = (up-T[0]*up.dot(T[0])).normalized()
    sec = sect or [(math.cos(2*math.pi*j/n), math.sin(2*math.pi*j/n)) for j in range(n)]
    n = len(sec)
    per = [0]
    for j in range(n):
        per.append(per[-1]+math.dist(sec[j], sec[(j+1) % n]))
    verts, faces, uvs, L = [], [], [], 0
    Ls = []
    for i in range(m):
        if i:
            N = (N-T[i]*N.dot(T[i])).normalized()
            L += (P[i]-P[i-1]).length
        Ls.append(L)
        B = T[i].cross(N)
        for s in sec:
            verts.append(P[i]+N*(s[0]*rs[i])+B*(s[1]*rs[i]))
    for i in range(m if closed else m-1):
        i2 = (i+1) % m
        L2 = Ls[i2] if i2 else L+(P[0]-P[-1]).length
        for j in range(n):
            j2 = (j+1) % n
            faces.append((i*n+j, i*n+j2, i2*n+j2, i2*n+j))
            u0, u1 = per[j]*rs[i], per[j+1]*rs[i]
            uvs.append(((u0, Ls[i]), (u1, Ls[i]), (u1, L2), (u0, L2)))
    if cap and not closed:
        faces.append(tuple(range(n))[::-1]); uvs.append([(s[0], s[1]) for s in sec][::-1])
        faces.append(tuple((m-1)*n+j for j in range(n))); uvs.append([(s[0], s[1]) for s in sec])
    me = _mesh(verts, faces, uvs)
    bm = bmesh.new(); bm.from_mesh(me); bmesh.ops.recalc_face_normals(bm, faces=bm.faces); bm.to_mesh(me); bm.free()
    k.setdefault('b', 0)
    return _add(me, mat, uv='keep', **k)


def loft(rings, mat, cap=(True, True), closed=True, uv='keep', **k):
    """Skin equal-length rings of 3D points."""
    n = len(rings[0])
    verts = [p for r in rings for p in r]
    faces, uvs = [], []
    R = [[Vector(p) for p in r] for r in rings]
    big = max(R, key=lambda r: sum((r[j]-r[j-1]).length for j in range(n)))
    per = [0]
    for j in range(n): per.append(per[-1]+(big[(j+1) % n]-big[j]).length)
    arc = [0]
    for i in range(1, len(R)): arc.append(arc[-1]+sum((R[i][j]-R[i-1][j]).length for j in range(n))/n)
    for i in range(len(R)-1):
        for j in range(n if closed else n-1):
            j2 = (j+1) % n
            faces.append((i*n+j, i*n+j2, (i+1)*n+j2, (i+1)*n+j))
            uvs.append(((per[j], arc[i]), (per[j+1], arc[i]), (per[j+1], arc[i+1]), (per[j], arc[i+1])))
    if cap[0]: faces.append(tuple(range(n))[::-1]); uvs.append([(p.x, p.y) for p in R[0]][::-1])
    if cap[1]: faces.append(tuple((len(R)-1)*n+j for j in range(n))); uvs.append([(p.x, p.y) for p in R[-1]])
    me = _mesh(verts, faces, uvs)
    bm = bmesh.new(); bm.from_mesh(me)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-4)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces); bm.to_mesh(me); bm.free()
    return _add(me, mat, uv=uv, **k)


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


def cut(ob, *cutters, op='DIFFERENCE'):
    """Boolean the cutters into ob; the cutters are removed."""
    bpy.context.view_layer.update()
    for c in cutters:
        md = ob.modifiers.new('c', 'BOOLEAN'); md.operation = op; md.object = c; md.solver = 'EXACT'
    dg = bpy.context.evaluated_depsgraph_get()
    me = bpy.data.meshes.new_from_object(ob.evaluated_get(dg))
    ob.modifiers.clear(); ob.data = me
    for c in cutters:
        for nd in _nodes.values():
            if c in nd['objs']: nd['objs'].remove(c)
        bpy.data.objects.remove(c)
    bm = bmesh.new(); bm.from_mesh(me)
    bmesh.ops.dissolve_limit(bm, angle_limit=.002, verts=bm.verts, edges=bm.edges)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-3)
    bm.to_mesh(me); bm.free()
    return ob


def move(ob, d=(0, 0, 0), rot=None, about=(0, 0, 0), scale=None):
    """rot = (axis, degrees) about a point, then shift by d."""
    M = Matrix.Translation(Vector(d))
    if rot: M = M @ Matrix.Translation(Vector(about)) @ Matrix.Rotation(math.radians(rot[1]), 4, rot[0]) @ Matrix.Translation(-Vector(about))
    if scale: M = M @ Matrix.Diagonal((*scale, 1))
    for o in (ob if isinstance(ob, (list, tuple)) else [ob]):
        o.data.transform(M)
        if scale and scale[0]*scale[1]*scale[2] < 0: o.data.flip_normals()
    return ob


def copy(ob, d=(0, 0, 0), **k):
    o = ob.copy(); o.data = ob.data.copy()
    bpy.context.scene.collection.objects.link(o)
    _nodes[_cur]['objs'].append(o)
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
    ob = _add(_mesh(v, [(0, 1, 2, 3)], [((0, 0), (1, 0), (1, 1), (0, 1))]), name, 0, uv='raw')
    if rot: move(ob, rot=rot, about=about or c)
    return ob


def curved_decal(img, r, z0, z1, a, half, at=(0, 0), lift=.25, n=16, glow=0, rough=.35):
    """A print wrapped on a vertical cylinder, centred at angle a (degrees, -90 = front)."""
    name = f'print-{len(_mats)}'; _mats[name] = surfaces.decal(name, img, glow, rough)
    v, f, u = [], [], []
    for i in range(n+1):
        t = math.radians(a-half+2*half*i/n)
        for z in (z0, z1): v.append((at[0]+(r+lift)*math.cos(t), at[1]+(r+lift)*math.sin(t), z))
    for i in range(n):
        f.append((2*i, 2*i+2, 2*i+3, 2*i+1)); u.append(((i/n, 0), ((i+1)/n, 0), ((i+1)/n, 1), (i/n, 1)))
    return _add(_mesh(v, f, u), name, 0, uv='raw')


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


def _grid(ob, step):
    bm = bmesh.new(); bm.from_mesh(ob.data)
    for ax in range(3):
        lo = min(v.co[ax] for v in bm.verts); hi = max(v.co[ax] for v in bm.verts)
        k = int((hi-lo)//step)
        no = [0, 0, 0]; no[ax] = 1
        for i in range(1, k+1):
            c = [0, 0, 0]; c[ax] = lo+(hi-lo)*i/(k+1)
            bmesh.ops.bisect_plane(bm, geom=bm.verts[:]+bm.edges[:]+bm.faces[:], plane_co=c, plane_no=no, dist=.02)
    bm.to_mesh(ob.data); bm.free()


def _boxuv(me, grain, off):
    lay = me.uv_layers.get('UVMap') or me.uv_layers.new(name='UVMap')
    g = 'xyz'.index(grain)
    n = np.empty(len(me.polygons)*3, 'f'); me.polygons.foreach_get('normal', n); n = np.abs(n.reshape(-1, 3))
    co = np.empty(len(me.vertices)*3, 'f'); me.vertices.foreach_get('co', co); co = co.reshape(-1, 3)
    vi = np.empty(len(me.loops), 'i'); me.loops.foreach_get('vertex_index', vi)
    tot = np.empty(len(me.polygons), 'i'); me.polygons.foreach_get('loop_total', tot)
    ax = np.repeat(n.argmax(1), tot)
    p = co[vi]
    uv = np.empty((len(vi), 2), 'f')
    for a in range(3):
        o = [i for i in range(3) if i != a]
        v = g if g in o else o[1]
        u = o[0] if o[1] == v else o[1]
        m = ax == a
        uv[m, 0], uv[m, 1] = p[m, u]+off[0], p[m, v]+off[1]
    lay.data.foreach_set('uv', uv.ravel())


def finish(id, title, tags, ao=True, ao_dist=.12, ao_floor=.35):
    """Bevel, map, bake occlusion to vertex colour and write the GLB. Returns facts for the index."""
    sc = bpy.context.scene
    rng = np.random.default_rng(7)
    parts = {}
    for name, nd in _nodes.items():
        made = []
        for ob in nd['objs']:
            mat = ob['mat']
            if ob['sub']: _grid(ob, ob['sub'])
            if ob['b'] > 0:
                md = ob.modifiers.new('b', 'BEVEL'); md.width = ob['b']; md.segments = int(ob['seg'])
                md.limit_method = 'ANGLE'; md.angle_limit = math.radians(32); md.use_clamp_overlap = True
                md.miter_outer = 'MITER_ARC'
            dg = bpy.context.evaluated_depsgraph_get()
            me = bpy.data.meshes.new_from_object(ob.evaluated_get(dg))
            ob.modifiers.clear(); ob.data = me
            tile = surfaces.tile(mat)
            if ob['uv'] == 'box': _boxuv(me, ob['grain'], rng.uniform(0, 997, 2))
            if ob['uv'] != 'raw':
                lay = me.uv_layers['UVMap']
                a = np.empty(len(me.loops)*2, 'f'); lay.data.foreach_get('uv', a)
                a = a.reshape(-1, 2)/tile
                if len(a): a -= np.floor(a.mean(0))
                lay.data.foreach_set('uv', a.ravel())
            me.shade_smooth(); me.set_sharp_from_angle(angle=math.radians(ob['smooth']))
            md = ob.modifiers.new('w', 'WEIGHTED_NORMAL'); md.keep_sharp = True; md.weight = 60
            dg = bpy.context.evaluated_depsgraph_get()
            me = bpy.data.meshes.new_from_object(ob.evaluated_get(dg)); ob.modifiers.clear(); ob.data = me
            if mat not in _mats: _mats[mat] = surfaces.make(mat)
            me.materials.clear(); me.materials.append(_mats[mat])
            made.append(ob)
        if not made: continue
        bpy.ops.object.select_all(action='DESELECT')
        for o in made: o.select_set(True)
        bpy.context.view_layer.objects.active = made[0]
        if len(made) > 1: bpy.ops.object.join()
        o = bpy.context.view_layer.objects.active
        o.name = name; o.data.name = name
        o.data.transform(Matrix.Scale(MM, 4) @ Matrix.Translation(-Vector(nd['pivot'])))
        parts[name] = o
    for name, o in parts.items():
        nd = _nodes[name]
        par = parts.get(nd['parent'])
        pp = _nodes[nd['parent']]['pivot'] if par else (0, 0, 0)
        if par: o.parent = par
        o.location = (Vector(nd['pivot'])-Vector(pp))*MM
    bpy.context.view_layer.update()
    if ao: _bake_ao(parts.values(), ao_dist, ao_floor)
    tris = 0
    lo, hi = Vector((9e9,)*3), Vector((-9e9,)*3)
    for o in parts.values():
        o.data.calc_loop_triangles(); tris += len(o.data.loop_triangles)
        for c in o.bound_box:
            w = o.matrix_world @ Vector(c)
            lo = Vector(map(min, lo, w)); hi = Vector(map(max, hi, w))
    bpy.ops.object.select_all(action='SELECT')
    path = str(real.ROOT/'kitchen'/f'{id}.glb')
    bpy.ops.export_scene.gltf(filepath=path, export_format='GLB', export_image_format='AUTO', export_jpeg_quality=86,
        export_yup=True, export_vertex_color='NAME' if ao else 'NONE', export_vertex_color_name='AO', export_all_vertex_colors=False,
        export_animations=False, export_tangents=False, export_extras=False)
    s = hi-lo
    if abs(lo.z) > .0006: print(f'  {id}: rests at {lo.z*1000:.1f} mm')
    entry = dict(title=title, tags=sorted(tags), size_m=[round(s.x, 3), round(s.z, 3), round(s.y, 3)], triangles=tris,
                 bytes=os.path.getsize(path), parts=[p for p in parts if p != 'body'], own_textures=True, sources=dict(sorted(real._sources.items())))
    print(f"{id}: {tris} tris, {entry['bytes']/1e6:.2f} MB, {entry['size_m']}, parts {entry['parts']}")
    return entry


def _bake_ao(obs, dist, floor):
    sc = bpy.context.scene
    sc.render.engine = 'CYCLES'; sc.cycles.samples = 48; sc.cycles.device = 'CPU'
    sc.world = sc.world or bpy.data.worlds.new('w')
    sc.world.light_settings.distance = dist
    sc.render.bake.target = 'VERTEX_COLORS'
    for o in obs:
        a = o.data.color_attributes.new('AO', 'FLOAT_COLOR', 'POINT')
        o.data.color_attributes.active_color = a
        bpy.ops.object.select_all(action='DESELECT'); o.select_set(True)
        bpy.context.view_layer.objects.active = o
        bpy.ops.object.bake(type='AO')
        a = o.data.color_attributes['AO']
        c = np.empty(len(a.data)*4, 'f'); a.data.foreach_get('color', c); c = c.reshape(-1, 4)
        v = np.clip(c[:, 0], 0, 1); v = floor+(1-floor)*np.clip(v*1.15, 0, 1)
        c[:, :3] = v[:, None]; c[:, 3] = 1
        a.data.foreach_set('color', c.ravel())


def last(k=1): return _nodes[_cur]['objs'][-k]


def knob(x, z, y=0, r=20, d=22, mat='steel', a=0, mark='gloss-black'):
    """A turned control knob on a front face, pointer at a degrees from up."""
    lathe([(0, 1), (r+1.2, 1), (r+1.2, -.6), (0, -.6)], 'black-gap', at=(x, y, z), axis='y', n=48)
    lathe([(0, -.6), ((r, -.6), .4), ((r*.94, -d), 1.6), (0, -d-.4)], mat, at=(x, y, z), axis='y', n=64, r=.5)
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
    c = sum((Vector(p) for r in rings for p in r), Vector())/sum(map(len, rings))
    s = 0
    for p in ob.data.polygons: s += p.normal.dot(c-p.center)*p.area
    if s < 0: ob.data.flip_normals()
    return ob


def recess(x0, x1, z0, z1, y0, y1, mat, r=12, back=10, wall=2):
    """A cavity opening at y0 and closed at y1, with rounded corners."""
    def q(y, g=0): return [(x, y, z) for x, z in rr(x1-x0-2*g, z1-z0-2*g, max(r-g, 2), 6, (x0+x1)/2, (z0+z1)/2)]
    n = max(2, int((y1-y0)//110))
    return tub([q(y0)]+[q(y0+(y1-back-y0)*i/n) for i in range(1, n+1)]+[q(y1-back*.35, back*.3), q(y1, back)], mat)


def frame(w, h, r, w2, h2, r2, y0, y1, mat, cx=0, cz=0, cx2=None, cz2=None, **k):
    """A flat ring on the front plane: outer and inner rounded rectangles."""
    o = ext(rr(w, h, r, 6, cx, cz), y0, y1, mat, axis='y', **k)
    return cut(o, ext(rr(w2, h2, r2, 6, cx if cx2 is None else cx2, cz if cz2 is None else cz2), min(y0, y1)-9, max(y0, y1)+9, 'black-gap', axis='y', b=0))


def plug_lead(pts, r=3.4, mat='rubber'): return tube(pts, r, mat, bend=60, n=10, nb=8)


def feet(xs, ys, h=8, r=14, mat='rubber'):
    for x in xs:
        for y in ys: lathe([(0, 0), ((r, 0), 1), (r, h), (0, h)], mat, at=(x, y, 0), n=24, r=.8)
