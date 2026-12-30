"""Shapes, cloth simulation, computed materials and GLB export for the realistic bedroom set (Blender's bpy module)."""
from contextlib import contextmanager
import fcntl
import json
import math
import os
from pathlib import Path
import random
import sys
import tempfile


import bpy
import bmesh
from mathutils import Matrix, Vector, noise
import numpy as np
from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parents[2]/'tools'))
import real
import cloth
import finishes as sf

OWN = Path(tempfile.gettempdir())/'bedroom-maps'
RND = random.Random(1)
PART = [None]
ORIGIN = {}
SKIN = {}
CUT = {}

def reset(seed):
    real.reset()
    RND.seed(seed)
    PART[0] = None
    ORIGIN.clear()
    SKIN.clear()
    CUT.clear()


def use(m):
    """Blender material for a computed surface (see finishes.py)."""
    if m.name in bpy.data.materials:
        return bpy.data.materials[m.name]
    OWN.mkdir(parents=True, exist_ok=True)
    maps = {}
    for kind, data in sf.pictures(m).items():
        p = OWN/f'{m.name}-{os.getpid()}-{kind}.png'
        Image.fromarray(data).save(p, compress_level=1)
        maps[kind] = p
    rough = m.rough if isinstance(m.rough, (int, float)) else .5
    o = real.material(m.name, color=tuple(m.factor), rough=rough, metal=m.metal, maps=maps, cutout=m.alpha is not None, glass=bool(m.glass), emit=m.emit)
    o['tu'], o['tv'] = m.size
    return o


def link(me, name, mat, smooth=True):
    o = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(o)
    if PART[0]:
        o['part'] = PART[0]
    if mat:
        me.materials.append(mat)
    if smooth:
        me.shade_smooth()
    return o


def apply(o):
    dg = bpy.context.evaluated_depsgraph_get()
    me = bpy.data.meshes.new_from_object(o.evaluated_get(dg), depsgraph=dg)
    o.modifiers.clear()
    old = o.data
    o.data = me
    bpy.data.meshes.remove(old)
    return o


def finish(o, bevel=0, seg=3, angle=35):
    """Round the hard edges, then weight normals so flat faces stay flat."""
    if bevel:
        m = o.modifiers.new('b', 'BEVEL')
        m.width, m.segments, m.limit_method, m.angle_limit = bevel, seg, 'ANGLE', math.radians(angle)
        m.harden_normals = False
        w = o.modifiers.new('w', 'WEIGHTED_NORMAL')
        w.keep_sharp = True
        apply(o)
    return o


def boxmap(o, grain=None):
    """Metre-true box projection. `grain` is the local axis (0, 1, 2) the scan's grain follows; default the longest."""
    me = o.data
    co = np.empty(len(me.vertices)*3, np.float32)
    me.vertices.foreach_get('co', co)
    co = co.reshape(-1, 3)
    if grain is None:
        grain = int(np.argmax(np.ptp(co, axis=0)))
    m = me.materials[0]
    tu, tv = m['tu'], m['tv']
    uv = me.uv_layers.get('UVMap') or me.uv_layers.new(name='UVMap')
    off = [RND.random(), RND.random(), RND.random()]
    li = np.empty(len(me.loops), np.int32)
    me.loops.foreach_get('vertex_index', li)
    n = np.empty(len(me.polygons)*3, np.float32)
    me.polygons.foreach_get('normal', n)
    tot = np.empty(len(me.polygons), np.int32)
    me.polygons.foreach_get('loop_total', tot)
    ax = np.repeat(np.argmax(np.abs(n.reshape(-1, 3)), axis=1), tot)
    p = co[li]
    out = np.empty((len(li), 2), np.float32)
    for a in range(3):
        s = ax == a
        r = [i for i in range(3) if i != a]
        along = grain if grain != a else r[0]
        cross = [i for i in r if i != along][0]
        out[s, 0] = p[s, along]/tu+off[along]
        out[s, 1] = p[s, cross]/tv+off[cross]+a*.37
    uv.data.foreach_set('uv', out.ravel())
    return o


def place(o, loc=(0, 0, 0), rot=(0, 0, 0)):
    o.matrix_world = Matrix.Translation(loc) @ Matrix.Rotation(math.radians(rot[2]), 4, 'Z') @ Matrix.Rotation(math.radians(rot[1]), 4, 'Y') @ Matrix.Rotation(math.radians(rot[0]), 4, 'X')
    return o


def board(size, loc, mat, bevel=.002, rot=(0, 0, 0), grain=None, seg=3, name='board'):
    """Solid timber or panel, `loc` is its centre. A hair is planed off each side so that no two boards share a plane."""
    size = [s-min(.0007, s*.02)*RND.uniform(.2, 1) for s in size]
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1)
    bmesh.ops.scale(bm, vec=size, verts=bm.verts)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    o = link(me, name, mat)
    finish(o, min(bevel, min(size)*.45), seg)
    boxmap(o, grain)
    return place(o, loc, rot)


def prism(pts, depth, loc, mat, rot=(0, 0, 0), bevel=.002, seg=2, grain=None, name='prism', angle=35, holes=()):
    """Outline in the local XZ plane, extruded along Y and centred on it."""
    from mathutils.geometry import tessellate_polygon
    depth -= min(.0007, depth*.02)*RND.uniform(.2, 1)
    loops = [[Vector((x, 0, z)) for x, z in p] for p in (pts, *holes)]
    bm = bmesh.new()
    flat = [p for lp in loops for p in lp]
    a = [bm.verts.new((p.x, -depth/2, p.z)) for p in flat]
    b = [bm.verts.new((p.x, depth/2, p.z)) for p in flat]
    if holes:
        for t in tessellate_polygon(loops):
            bm.faces.new([a[i] for i in t])
            bm.faces.new([b[i] for i in reversed(t)])
    else:
        bm.faces.new(a)
        bm.faces.new(b[::-1])
    k = 0
    for lp in loops:
        n = len(lp)
        for i in range(n):
            j = (i+1) % n
            bm.faces.new([a[k+j], a[k+i], b[k+i], b[k+j]])
        k += n
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    if holes:
        bmesh.ops.dissolve_limit(bm, angle_limit=.01, verts=bm.verts, edges=bm.edges)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    o = link(me, name, mat)
    finish(o, bevel, seg, angle)
    if not bevel:
        me.set_sharp_from_angle(angle=math.radians(30))
    boxmap(o, grain)
    return place(o, loc, rot)


def lathe(profile, loc, mat, rot=(0, 0, 0), seg=40, name='turned', smooth_angle=40, caps=True):
    """Turned part from (radius, height) points, bottom to top."""
    bm = bmesh.new()
    rings = []
    for r, z in profile:
        rings.append([bm.verts.new((r*math.cos(t), r*math.sin(t), z)) for t in (2*math.pi*i/seg for i in range(seg))] if r > 1e-6 else [bm.verts.new((0, 0, z))])
    uvl = bm.loops.layers.uv.new('UVMap')
    tu, tv = mat['tu'], mat['tv']
    s = [0]
    for (r0, z0), (r1, z1) in zip(profile, profile[1:]):
        s.append(s[-1]+math.hypot(r1-r0, z1-z0))
    rm = max(r for r, _ in profile)
    off = RND.random()
    for k, (A, B) in enumerate(zip(rings, rings[1:])):
        for i in range(seg):
            j = (i+1) % seg
            q = [(A, i, i, k), (A, j, i+1, k), (B, j, i+1, k+1), (B, i, i, k+1)]
            if len(A) == 1:
                q = [q[0], q[2], q[3]]
            elif len(B) == 1:
                q = q[:3]
            f = bm.faces.new([R[ii % len(R)] for R, ii, _, _ in q])
            for lp, (_, _, u, kk) in zip(f.loops, q):
                lp[uvl].uv = (s[kk]/tu+off, u/seg*max(.25, round(2*math.pi*rm/tv*8)/8))
    for R, flip in ((rings[0], 1), (rings[-1], 0)):
        if caps and len(R) > 2:
            f = bm.faces.new(R[::-1] if flip else R)
            for lp in f.loops:
                lp[uvl].uv = (lp.vert.co.x/tu+off, lp.vert.co.y/tv)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    o = link(me, name, mat)
    me.set_sharp_from_angle(angle=math.radians(smooth_angle))
    return place(o, loc, rot)


def rounded(profile, n=4):
    """Catmull-Rom smoothing of a lathe profile."""
    P = [Vector(p) for p in profile]
    out = []
    for i in range(len(P)-1):
        a, b, c, d = P[max(i-1, 0)], P[i], P[i+1], P[min(i+2, len(P)-1)]
        for k in range(n):
            t = k/n
            v = .5*((2*b)+(c-a)*t+(2*a-5*b+4*c-d)*t*t+(3*b-a-3*c+d)*t**3)
            out.append((max(v.x, 0), v.y))
    return out+[tuple(P[-1])]


def tube(pts, r, mat, seg=12, closed=False, smooth=True, name='tube', caps=True):
    """Round bar along points; smoothed through them unless `smooth` is off."""
    cu = bpy.data.curves.new(name, 'CURVE')
    cu.dimensions, cu.bevel_depth, cu.bevel_resolution, cu.use_fill_caps = '3D', r, max(1, seg//4-1), caps
    sp = cu.splines.new('BEZIER' if smooth else 'POLY')
    P = sp.bezier_points if smooth else sp.points
    P.add(len(pts)-1)
    for p, c in zip(P, pts):
        if smooth:
            p.co = c
            p.handle_left_type = p.handle_right_type = 'AUTO'
        else:
            p.co = (*c, 1)
    sp.use_cyclic_u = closed
    cu.resolution_u = 8
    o = bpy.data.objects.new(name, cu)
    bpy.context.scene.collection.objects.link(o)
    dg = bpy.context.evaluated_depsgraph_get()
    me = bpy.data.meshes.new_from_object(o.evaluated_get(dg))
    bpy.data.objects.remove(o)
    me.materials.clear()
    o = link(me, name, mat)
    return boxmap(o)


def sweep(path, section, mat, closed=False, name='moulding', up=(0, 0, 1), bevel=0):
    """Mitred moulding: `section` points are (out, up) offsets carried along a polyline `path` (left side is out)."""
    P = [Vector(p) for p in path]
    up = Vector(up)
    n = len(P)
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new('UVMap')
    tu, tv = mat['tu'], mat['tv']
    rings, dist, d = [], [], 0
    for i in range(n):
        a = P[i]-P[i-1] if (i or closed) else P[1]-P[0]
        b = P[(i+1) % n]-P[i] if (i < n-1 or closed) else P[-1]-P[-2]
        na, nb = up.cross(a).normalized(), up.cross(b).normalized()
        m = na+nb
        m = m/max(m.dot(na), .2) if m.length > 1e-6 else na
        rings.append([bm.verts.new(P[i]+m*x+up*z) for x, z in section])
        dist.append(d)
        d += b.length
    sl = [0]
    for (x0, z0), (x1, z1) in zip(section, section[1:]+section[:1]):
        sl.append(sl[-1]+math.hypot(x1-x0, z1-z0))
    off = RND.random()
    k = len(section)
    for i in range(n if closed else n-1):
        A, B = rings[i], rings[(i+1) % n]
        da, db = dist[i], dist[i]+(P[(i+1) % n]-P[i]).length
        for j in range(k):
            f = bm.faces.new([A[j], B[j], B[(j+1) % k], A[(j+1) % k]])
            for lp, (u, v) in zip(f.loops, ((da, sl[j]), (db, sl[j]), (db, sl[j+1]), (da, sl[j+1]))):
                lp[uvl].uv = (u/tu+off+i*.31, v/tv+off)
    if not closed:
        bm.faces.new(rings[0][::-1])
        bm.faces.new(rings[-1])
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    o = link(me, name, mat)
    if bevel:
        finish(o, bevel, 2)
    else:
        me.set_sharp_from_angle(angle=math.radians(35))
    return o


# ---------------------------------------------------------------- upholstery and cloth

def cushion(size, loc, mat, r=.05, step=.03, crown=.0, lump=.004, tuft=None, rot=(0, 0, 0), name='cushion', seed=0, piping=None):
    """Soft block: rounded, crowned, slightly uneven. `tuft` = (columns, rows, depth) pulls in buttons on the top."""
    sx, sy, sz = size
    r = min(r, sz*.48, sx*.48, sy*.48)
    bm = bmesh.new()

    def ticks(s):
        n = max(2, round((s-2*r)/step))
        c = [r*(1-math.cos(math.pi/2*i/5)) for i in range(5)]
        return [-s/2+x for x in c]+[-s/2+r+(s-2*r)*i/n for i in range(n+1)]+[s/2-x for x in c[::-1]]
    T = [ticks(s) for s in size]
    cache = {}

    def vert(p):
        k = tuple(round(x, 5) for x in p)
        if k not in cache:
            cache[k] = bm.verts.new(p)
        return cache[k]
    for a in range(3):
        u, v = [i for i in range(3) if i != a]
        for side in (0, 1):
            for i in range(len(T[u])-1):
                for j in range(len(T[v])-1):
                    q = []
                    for di, dj in ((0, 0), (1, 0), (1, 1), (0, 1)):
                        p = [0, 0, 0]
                        p[a] = T[a][-1] if side else T[a][0]
                        p[u], p[v] = T[u][i+di], T[v][j+dj]
                        q.append(vert(p))
                    bm.faces.new(q)
    half = Vector(size)/2
    for vt in bm.verts:
        c = Vector([max(-half[i]+r, min(half[i]-r, vt.co[i])) for i in range(3)])
        d = vt.co-c
        if d.length > 1e-9:
            # the ticks already follow a cosine, so project radially
            vt.co = c+d.normalized()*r
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.normal_update()
    tufts = []
    if tuft:
        nx, ny, dep = tuft
        for j in range(ny):
            sh = .5 if j % 2 else 0
            for i in range(nx-(j % 2)):
                tufts.append(((i+sh+.5)/nx*sx-sx/2, (j+.5)/ny*sy-sy/2))
        px, py = sx/nx, sy/ny
    for vt in bm.verts:
        x, y, z = vt.co
        w = (1-(2*x/sx)**2)*(1-(2*y/sy)**2)
        nrm = vt.normal.copy()
        if abs(nrm.z) > .5:
            vt.co.z += math.copysign(crown*max(w, 0), z)
        vt.co += nrm*lump*noise.noise(Vector((x*5+seed*7.3, y*5, z*5)))
        if tufts and nrm.z > .3:
            pull = 0
            for tx, ty in tufts:
                d = math.hypot((x-tx)/px, (y-ty)/py)
                pull = max(pull, math.exp(-(d/.19)**1.0))
            a, b = (x+sx/2)/px-.5, (y+sy/2)/py-.5
            e1, e2 = a-b/2, a+b/2
            cr = max(math.exp(-(abs(e-round(e))/.045)) for e in (e1, e2))
            vt.co.z -= dep*(pull*.85+cr*.22)*min(1, max(0, w)*6)
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    o = link(me, name, mat)
    boxmap(o)
    place(o, loc, rot)
    if tufts:
        for tx, ty in tufts:
            hit = min(me.vertices, key=lambda v: (v.co.x-tx)**2+(v.co.y-ty)**2+(0 if v.co.z > 0 else 9))
            b = lathe([(0, -.004), (.011, -.003), (.0125, .001), (.010, .005), (.005, .0068), (0, .0072)], (0, 0, 0), mat, seg=16, name='button')
            b.matrix_world = o.matrix_world @ Matrix.Translation((tx, ty, hit.co.z+.001))
    if piping:
        for s in (1, -1):
            pts = []
            q = r*.29
            for cx, cy, a0 in ((1, 1, 0), (-1, 1, 90), (-1, -1, 180), (1, -1, 270)):
                for k in range(5):
                    a = math.radians(a0+k*22.5)
                    pts.append((cx*(sx/2-r)+(r-q)*math.cos(a)*1.02, cy*(sy/2-r)+(r-q)*math.sin(a)*1.02, s*(sz/2-q)))
            t = tube(pts, .0045, piping, seg=8, closed=True, smooth=False, name='piping')
            t.matrix_world = o.matrix_world.copy()
    return o


def sheet(w, l, step, mat, pose, thick=0.0, name='cloth', mat2=None):
    """Cloth grid; pose(u, v) -> (position, normal) places the flat piece (metres). `thick` > 0 makes a sealed two-layer quilt."""
    nx, ny = round(w/step), round(l/step)
    bm = bmesh.new()
    uvl = bm.loops.layers.uv.new('UVMap')
    fl = bm.loops.layers.float_vector.new('flat3')
    layers = []
    for s in ((1, -1) if thick else (1,)):
        g = []
        for j in range(ny+1):
            row = []
            for i in range(nx+1):
                edge = i in (0, nx) or j in (0, ny)
                if s == -1 and edge:
                    row.append(layers[0][j][i])
                    continue
                u, v = w*i/nx-w/2, l*j/ny
                p, n = pose(u, v)
                row.append(bm.verts.new(Vector(p)+Vector(n)*(0 if edge else s*thick/2)))
            g.append(row)
        layers.append(g)
    for k, g in enumerate(layers):
        m = mat2 if (k and mat2) else mat
        ox, oy = RND.random(), RND.random()
        for j in range(ny):
            for i in range(nx):
                q = [(i, j), (i+1, j), (i+1, j+1), (i, j+1)]
                if k:
                    q = q[::-1]
                f = bm.faces.new([g[b][a] for a, b in q])
                f.material_index = 1 if (k and mat2) else 0
                for lp, (a, b) in zip(f.loops, q):
                    lp[uvl].uv = (w*a/nx/m['tu']+ox, l*b/ny/m['tv']+oy)
                    lp[fl] = (w*a/nx, l*b/ny, 0)
    bm.verts.index_update()
    back = [v.index for row in layers[1] for v in row] if thick else []
    me = bpy.data.meshes.new(name)
    bm.to_mesh(me)
    o = link(me, name, mat)
    CUT[o.name] = (nx, ny, bool(thick)), (w/nx, l/ny), back
    if mat2:
        me.materials.append(mat2)
    return o


def solid(o):
    return o


def skin(o, gap=.011):
    """Points and normals spread evenly over an object, for the cloth solver."""
    if 'skin' in SKIN.get(o.name, {}):
        return SKIN[o.name]['skin']
    me = o.data
    me.calc_loop_triangles()
    mw = np.array(o.matrix_basis)
    co = np.empty(len(me.vertices)*3)
    me.vertices.foreach_get('co', co)
    co = co.reshape(-1, 3)@mw[:3, :3].T+mw[:3, 3]
    t = np.empty(len(me.loop_triangles)*3, np.int32)
    me.loop_triangles.foreach_get('vertices', t)
    A, B, C = (co[t.reshape(-1, 3)[:, i]] for i in range(3))
    n = np.cross(B-A, C-A)
    area = np.linalg.norm(n, axis=1)
    ok = area > 1e-12
    A, B, C, n, area = A[ok], B[ok], C[ok], n[ok]/area[ok][:, None], area[ok]/2
    k = np.maximum(1, np.ceil(area/(gap*gap)*1.3)).astype(int)
    i = np.repeat(np.arange(len(k)), k)
    seq = np.arange(len(i))-np.repeat(np.cumsum(k)-k, k)
    r1, r2 = np.sqrt((seq+.5)/k[i]), (seq*.7548776662+.33) % 1
    p = A[i]*(1-r1)[:, None]+B[i]*(r1*(1-r2))[:, None]+C[i]*(r1*r2)[:, None]
    SKIN[o.name] = {'skin': (p, n[i])}
    return SKIN[o.name]['skin']


def drape(o, solids, secs=1.6, stretch=0.0, bend=.12, pressure=0.0, grow=0.0, gap=.004, own=True, gravity=9.8, mu=.6, fill=None, drag=.996, sub=600):
    """Let a cloth settle on the solids. `grow` cuts the cloth larger than it lies, so it wrinkles; `fill` limits the loft of a quilt."""
    me = o.data
    x = np.empty(len(me.vertices)*3)
    me.vertices.foreach_get('co', x)
    x = x.reshape(-1, 3)
    q = np.empty(len(me.loops), np.int32)
    me.loops.foreach_get('vertex_index', q)
    q = q.reshape(-1, 4).astype(np.int64)
    uv = np.empty(len(me.loops)*3)
    me.attributes['flat3'].data.foreach_get('vector', uv)
    uv = uv.reshape(-1, 4, 3)[..., :2]
    e, L, d, D = cloth.links(uv, q, bend)
    # looser, unevenly cut cloth gathers into creases
    mid = (x[e[:, 0]]+x[e[:, 1]])/2
    loose = 1+grow*(1+.8*np.array([(noise.noise(Vector(m)*2.6)+.6*noise.noise(Vector(m)*7)) for m in mid]))
    (nx, ny, two), (su, sv), back = CUT[o.name]
    side = []
    n1 = (nx+1)*(ny+1)
    g = np.arange(n1).reshape(ny+1, nx+1)
    sheets = [g]
    if two:
        h = np.array(back, np.int64).reshape(ny+1, nx+1)
        sheets.append(h)
    b, B = [], []
    for s in sheets:
        b += [np.stack([s[:, :-2].ravel(), s[:, 2:].ravel()], 1), np.stack([s[:-2].ravel(), s[2:].ravel()], 1)]
        B += [np.full(b[-2].shape[0], 2*su), np.full(b[-1].shape[0], 2*sv)]
    b, B = np.concatenate(b), np.concatenate(B)
    dt = 1/sub
    E = np.concatenate([e, d, b])
    R = np.concatenate([L*loose, D*(1+grow), B*(1+grow)])
    C = np.concatenate([np.full(len(e), stretch), np.full(len(d), 6.), np.full(len(b), 2/max(bend, 1e-3))])
    T, tm = np.zeros((0, 2), np.int64), np.zeros(0)
    if two and fill is not None:
        m = np.zeros(g.shape, bool)
        m[1:-1, 1:-1] = True
        T = np.stack([g[m], h[m]], 1)
        vv, uu = np.mgrid[0:ny+1, 0:nx+1]
        tm = np.array([fill(u*su, v*sv) for u, v in zip(uu[m], vv[m])], float)
    tri = np.concatenate([q[:, [0, 1, 2]], q[:, [0, 2, 3]]])
    sk = [skin(s) for s in solids]
    lo, hi = x.min(0)-.12, x.max(0)+.12
    lo[2] = 0
    f = cloth.field(lo, hi, sk)
    w = np.ones(len(x))
    rs = min(su, sv)*.8 if own else 0.
    x0 = np.zeros_like(x)
    # flat position, so neighbours in the cut cloth never repel
    for c in range(4):
        x0[q[:, c], :2] = uv[:, c]
    if two:
        x0[h[1:-1, 1:-1].ravel(), 2] = 1.
    x = cloth.solve(x, w, E, R, C, T, tm, tri, pressure, f, lo, cloth.H, gap, mu, int(secs*sub), dt, drag, gravity, rs, x0, 0)
    me.vertices.foreach_set('co', x.ravel())
    me.update()
    if two and fill is not None:
        # keep the lining under the cover where the quilt is squeezed flat
        n = np.empty(len(x)*3)
        me.vertices.foreach_get('normal', n)
        n = n.reshape(-1, 3)[T[:, 0]]
        gap2 = np.sum((x[T[:, 0]]-x[T[:, 1]])*n, 1)
        x[T[:, 1]] -= n*np.clip(.005-gap2, 0, .03)[:, None]
        me.vertices.foreach_set('co', x.ravel())
        me.update()
    me.shade_smooth()
    return o


def smooth(o, it=2, fac=.5):
    m = o.modifiers.new('s', 'SMOOTH')
    m.iterations, m.factor = it, fac
    return apply(o)


def thicken(o, t=.006, rim=True):
    m = o.modifiers.new('t', 'SOLIDIFY')
    m.thickness, m.offset, m.use_rim = t, 1, rim
    apply(o)
    return finish(o)


def subdivide(o, n=1):
    m = o.modifiers.new('s', 'SUBSURF')
    m.levels = n
    return apply(o)


def ease(o, limit):
    """Even out pinches where something sharp has dented settled cloth; ordinary folds stay."""
    (nx, ny, two), _, back = CUT[o.name]
    x = np.array([v.co for v in o.data.vertices])
    grids = [np.arange((nx+1)*(ny+1)).reshape(ny+1, nx+1)]
    if two:
        grids.append(np.array(back).reshape(ny+1, nx+1))
    for q in grids:
        for _ in range(14):
            p = x[q]
            mean = (p[:-2, 1:-1]+p[2:, 1:-1]+p[1:-1, :-2]+p[1:-1, 2:])/4
            hot = np.pad((np.linalg.norm(mean-p[1:-1, 1:-1], axis=2) > limit).astype(float), 1)
            n, m = hot.shape
            hot = np.pad(hot, 1)
            near = np.clip(sum(hot[1+i:1+i+n, 1+j:1+j+m] for i in (-1, 0, 1) for j in (-1, 0, 1)), 0, 1)[1:-1, 1:-1]
            p[1:-1, 1:-1] += (mean-p[1:-1, 1:-1])*near[..., None]*.6
            x[q] = p
    o.data.vertices.foreach_set('co', x.ravel())
    o.data.update()


def pillow(w, l, loc, rot, mat, solids, fill=1.0, step=.018, flange=0.0, secs=.9, name='pillow', grow=.02, welt=0):
    """Two sewn panels, inflated and dropped where they lie, so creases run off the seams as they do on a real pillow."""
    M = Matrix.Translation(loc) @ Matrix.Rotation(math.radians(rot[2]), 4, 'Z') @ Matrix.Rotation(math.radians(rot[1]), 4, 'Y') @ Matrix.Rotation(math.radians(rot[0]), 4, 'X')
    N = (M.to_3x3() @ Vector((0, 0, 1))).normalized()

    def pose(u, v):
        a, b = 2*u/w, 2*v/l-1
        return M @ Vector((u*(1-.04*b*b), (v-l/2)*(1-.05*a*a), 0)), N*(.1+1.2*max(0, (1-a*a)*(1-b*b)))
    o = sheet(w, l, step, mat, pose, .13*fill, name)
    drape(o, [], .35, bend=.02, pressure=60*fill, grow=grow, own=False, gravity=0, drag=.985)
    drape(o, solids, secs, bend=.05, pressure=42*fill, grow=grow, own=False, gravity=5, drag=.99, gap=.009)
    # a stitched seam cannot kink from one stitch to the next
    (nx, ny, _), _, _ = CUT[o.name]
    g = np.arange((nx+1)*(ny+1)).reshape(ny+1, nx+1)
    for side in (g[0], g[-1], g[:, 0], g[:, -1]):
        for _ in range(4):
            p = [o.data.vertices[int(i)].co.copy() for i in side]
            for k in range(1, len(side)-1):
                o.data.vertices[int(side[k])].co = p[k]*.4+(p[k-1]+p[k+1])*.3
    ease(o, .16*step)
    # tuck in any corner of an earlier pillow that this one now leans on, so its tip cannot come through
    from mathutils.bvhtree import BVHTree
    tree = BVHTree.FromPolygons([v.co for v in o.data.vertices], [p.vertices for p in o.data.polygons])
    for s in solids:
        if not s.name.startswith('pillow') or s.name not in CUT:
            continue
        (mx, my, _), (du, dv), _ = CUT[s.name]
        co = [v.co.copy() for v in s.data.vertices]
        mid = sum(co, Vector())/len(co)
        f = np.arange((mx+1)*(my+1)).reshape(my+1, mx+1)
        for c in (f[0, 0], f[0, -1], f[-1, 0], f[-1, -1]):
            tip = co[int(c)]
            if tree.find_nearest(tip, .045)[0] is None:
                continue
            for k, q in enumerate(co):
                w = max(0, 1-(q-tip).length/.13)
                if w:
                    s.data.vertices[k].co += (mid-q).normalized()*.055*w
            for v in (bpy.data.objects[s['welt']].data.vertices if 'welt' in s else ()):
                w = max(0, 1-(v.co-tip).length/.13)
                v.co += (mid-v.co).normalized()*.055*w
    if welt:
        # piping sewn into the seam all the way round
        ring = [*g[0, :-1], *g[:-1, -1], *g[-1, :0:-1], *g[:0:-1, 0]]
        o['welt'] = tube([o.data.vertices[int(i)].co.copy() for i in ring], welt, mat, seg=6, closed=True, smooth=False, name='welt').name
    return o


def mattress(w, l, h, loc, mat, lump=.003, r=.055):
    return cushion((w, l, h), loc, mat, r=r, step=.05, crown=.012, lump=lump, name='mattress')


# ---------------------------------------------------------------- output

@contextmanager
def part(name, origin):
    """Everything made inside becomes one movable object whose origin is the hinge, runner or axle."""
    old, PART[0], ORIGIN[name] = PART[0], name, Vector(origin)
    yield
    PART[0] = old


def cull(o, solids, dist=.05):
    """Drop cloth faces nobody can see: undersides pressed against what lies below."""
    from mathutils.bvhtree import BVHTree
    trees = [(BVHTree.FromPolygons([s.matrix_world @ v.co for v in s.data.vertices], [p.vertices for p in s.data.polygons])) for s in solids]
    bm = bmesh.new()
    bm.from_mesh(o.data)
    bm.verts.ensure_lookup_table()
    dead = []
    for f in bm.faces:
        c, n = f.calc_center_median(), f.normal
        if n.z < -.5 and any(t.ray_cast(c+n*.001, n, dist)[0] is not None for t in trees):
            dead.append(f)
    bmesh.ops.delete(bm, geom=dead, context='FACES')
    bm.to_mesh(o.data)
    bm.free()
    return o


def budget(tris):
    """Trim the finest cloth so the whole model stays near a triangle count."""
    obs = [o for o in bpy.context.scene.objects if o.type == 'MESH']
    n = {o: sum(len(p.vertices)-2 for p in o.data.polygons) for o in obs}
    tot = sum(n.values())
    if tot > tris:
        big = [o for o in obs if n[o] > 4000]
        s = sum(n[o] for o in big)
        k = max(.3, (tris-(tot-s))/s)
        for o in big:
            m = o.modifiers.new('d', 'DECIMATE')
            m.ratio = k
            apply(o)


def deliver(id, title, tags, tris=70000):
    """Join each part, set its origin and hand the model to the shared exporter."""
    sc = bpy.context.scene
    bpy.context.view_layer.update()
    budget(tris)
    groups = {}
    for o in list(sc.objects):
        if o.type == 'MESH':
            groups.setdefault(o.get('part', id), []).append(o)
    for g, obs in groups.items():
        org = ORIGIN.get(g, Vector((0, 0, 0)))
        for o in obs:
            o.modifiers.clear()
            o.data.transform(Matrix.Translation(-org) @ o.matrix_world)
            o.matrix_world = Matrix.Identity(4)
        bpy.ops.object.select_all(action='DESELECT')
        for o in obs:
            o.select_set(True)
        bpy.context.view_layer.objects.active = obs[0]
        if len(obs) > 1:
            bpy.ops.object.join()
        j = bpy.context.view_layer.objects.active
        j.name = j.data.name = g
        j.location = org
        for k in [k for k in j.keys()]:
            del j[k]
    for m in bpy.data.materials:
        for k in ('tu', 'tv'):
            if k in m:
                del m[k]
    OWN.mkdir(parents=True, exist_ok=True)
    with open(OWN/'lock', 'w') as f:
        fcntl.flock(f, fcntl.LOCK_EX)
        glb = real.export('bedroom', id, title, tags, tex=1024)
        idx = glb.parent/'index.json'
        d = json.loads(idx.read_text())
        d[id]['own_textures'] = True
        idx.write_text(json.dumps(d, indent=1, ensure_ascii=False)+'\n')
