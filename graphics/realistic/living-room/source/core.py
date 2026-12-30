"""Everything under the living-room models, in plain Python and numpy: vectors, objects, smooth
normals, a cloth solver, baked occlusion and a GLB writer. No modelling program and no outside files.

Axes while building: metres, Z up, front faces -Y. The writer turns that into Y up, front +Z.
"""
import fcntl
import hashlib
import io
import json
import math
from pathlib import Path
import struct

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parents[1]
MAX_BYTES, MAX_TRIS = 8_000_000, 100_000


class Vector:
    __slots__ = ('a',)

    def __init__(self, a): self.a = tuple(float(x) for x in a)
    def __iter__(self): return iter(self.a)
    def __len__(self): return len(self.a)
    def __getitem__(self, i): return self.a[i]
    def __add__(self, o): return Vector(p+q for p, q in zip(self.a, o))
    def __sub__(self, o): return Vector(p-q for p, q in zip(self.a, o))
    def __mul__(self, k): return Vector(p*k for p in self.a)
    __rmul__ = __mul__
    def __neg__(self): return self*-1
    x = property(lambda s: s.a[0]); y = property(lambda s: s.a[1]); z = property(lambda s: s.a[2])
    length = property(lambda s: math.sqrt(sum(p*p for p in s.a)))
    def normalized(self): l = self.length; return self*(1/l) if l else self
    def dot(self, o): return sum(p*q for p, q in zip(self.a, o))
    def cross(self, o): a, b = self.a, tuple(o); return Vector((a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]))
    def orthogonal(self): return self.cross((1, 0, 0) if abs(self.a[0]) < .6*self.length else (0, 1, 0))


def euler(r):
    """XYZ Euler angles in radians to a matrix."""
    (a, b, c), (d, e, f) = np.cos(r), np.sin(r)
    return np.array([[b*c, d*e*c-a*f, a*e*c+d*f], [b*f, d*e*f+a*c, a*e*f-d*c], [-e, d*b, a*b]])


def facing(n):
    """Matrix whose Z axis points along n."""
    n = Vector(n).normalized(); u = n.orthogonal().normalized()
    return np.array([tuple(u), tuple(n.cross(u)), tuple(n)]).T


class Obj:
    def __init__(self, name, v, f, uv, mat, nrm=None):
        self.name, self.mat, self.f = name, mat, [list(q) for q in f]
        self.v = np.array([tuple(p) for p in v], float); self.uv = np.asarray(uv, float).reshape(-1, 2)
        self.nrm = None if nrm is None else np.array([tuple(p) for p in nrm], float)
        self.angle = None; self.location = (0, 0, 0); self.rot = np.eye(3); self.scale = (1, 1, 1); self.kids = []

    def normal(self):
        p = self.v[self.f[0]]; q = np.roll(p, -1, 0); return np.cross(p, q).sum(0)

    def flip(self):
        o = 0; uv = self.uv.copy()
        for i, q in enumerate(self.f): n = len(q); uv[o:o+n] = self.uv[o:o+n][::-1]; self.f[i] = q[::-1]; o += n
        self.uv = uv


def ears(P):
    """Triangles of a flat outline that may be concave."""
    n = len(P)
    if n == 3: return [(0, 1, 2)]
    N = np.cross(P, np.roll(P, -1, 0)).sum(0); k = np.argmax(np.abs(N)); a, b = [(1, 2), (2, 0), (0, 1)][k]; Q = P[:, [a, b]]*(1 if N[k] > 0 else np.array((1., 1.)))
    s = 1 if N[k] > 0 else -1; idx = list(range(n)); out = []
    cr = lambda o, p, q: ((p[..., 0]-o[..., 0])*(q[..., 1]-o[..., 1])-(p[..., 1]-o[..., 1])*(q[..., 0]-o[..., 0]))*s
    while len(idx) > 3:
        best = None
        for i in range(len(idx)):
            i0, i1, i2 = idx[i-1], idx[i], idx[(i+1) % len(idx)]; A, B, C = Q[i0], Q[i1], Q[i2]; ar = cr(A, B, C)
            if ar <= 1e-14: continue
            o = Q[[j for j in idx if j not in (i0, i1, i2)]]
            if ((cr(np.broadcast_to(A, o.shape), np.broadcast_to(B, o.shape), o) > 1e-12) & (cr(np.broadcast_to(B, o.shape), np.broadcast_to(C, o.shape), o) > 1e-12) & (cr(np.broadcast_to(C, o.shape), np.broadcast_to(A, o.shape), o) > 1e-12)).any(): continue
            l = ((C-A)**2).sum(); q = ar/max(l, 1e-12)
            if best is None or q > best[0]: best = (q, i)
            if len(idx) > 40 and q > .2: break
        i = best[1] if best else 0
        if best: out.append((idx[i-1], idx[i], idx[(i+1) % len(idx)]))
        idx.pop(i)
    return out+[tuple(idx)]


def smooth(F, V, tri, who, angle):
    """Corner normals: faces around a point blend when they meet at less than `angle`."""
    n = np.cross(V[tri[:, 1]]-V[tri[:, 0]], V[tri[:, 2]]-V[tri[:, 0]]); fn = np.zeros((F, 3)); np.add.at(fn, who, n)
    un = fn/np.maximum(np.linalg.norm(fn, axis=1, keepdims=True), 1e-20)
    # one entry per face and vertex
    fv = np.unique(np.stack([np.repeat(who, 3), tri.ravel()], 1), axis=0); by = fv[np.argsort(fv[:, 1], kind='stable')]
    if angle is None:
        s = np.zeros_like(V); np.add.at(s, by[:, 1], fn[by[:, 0]]); r = s[tri]
    else:
        cnt = np.bincount(by[:, 1], minlength=len(V)); st = np.concatenate([[0], np.cumsum(cnt)]); c = tri.ravel(); w = np.repeat(who, 3); k = cnt[c]
        a = np.repeat(np.arange(len(c)), k); off = np.arange(len(a))-np.repeat(np.concatenate([[0], np.cumsum(k)[:-1]]), k); nb = by[st[c][a]+off, 0]
        ok = (un[w[a]]*un[nb]).sum(1) > math.cos(angle); r = np.zeros((len(c), 3)); np.add.at(r, a[ok], fn[nb[ok]]); r = r.reshape(-1, 3, 3)
    l = np.linalg.norm(r, axis=2, keepdims=True); r = np.where(l > 1e-20, r/np.maximum(l, 1e-20), un[who][:, None]); return r


def corners(o):
    """An object as loose triangles in its own space: positions, normals, uvs."""
    T, W, C = [], [], []; k = 0
    for i, q in enumerate(o.f):
        t = [(0, 1, 2), (0, 2, 3)] if len(q) == 4 else ears(o.v[q])
        for a, b, c in t: T.append((q[a], q[b], q[c])); W.append(i); C.append((k+a, k+b, k+c))
        k += len(q)
    T, W, C = np.array(T), np.array(W), np.array(C); P = o.v[T]; N = o.nrm[T] if o.nrm is not None else smooth(len(o.f), o.v, T, W, o.angle)
    ok = np.linalg.norm(np.cross(P[:, 1]-P[:, 0], P[:, 2]-P[:, 0]), axis=1) > 1e-12
    return P[ok], N[ok], o.uv[C][ok]


def baked(o):
    """Loose triangles of an object and its children, in world space, per material."""
    out, L = [], np.array(o.location, float)
    if o.mat:
        P, N, U = corners(o); M = o.rot*np.array(o.scale); out.append((o.mat, P@M.T+L, N@np.linalg.inv(M), U))
    out += [(m, p@o.rot.T+L, n@o.rot.T, u) for c in o.kids for m, p, n, u in baked(c)]
    return [(m, p, n/np.maximum(np.linalg.norm(n, axis=2, keepdims=True), 1e-12), u) for m, p, n, u in out]


def split(P, N, U, lim, cap):
    """Cut long edges at their middles, so flat boards have points for occlusion to live on."""
    for _ in range(6):
        e = np.linalg.norm(P-np.roll(P, -1, 1), axis=2) > lim; k = e.sum(1)
        if not k.any() or len(P)+k.sum() > cap: break
        keep = k == 0; out = [(P[keep], N[keep], U[keep])]
        for bits in range(1, 8):
            m = (e == [bool(bits & 1), bool(bits & 2), bool(bits & 4)]).all(1)
            if not m.any(): continue
            A = [np.concatenate([X[m], (X[m]+np.roll(X[m], -1, 1))/2], 1) for X in (P, N, U)]       # 0 1 2 | 3=01 4=12 5=20
            t = {1: ((0, 3, 2), (3, 1, 2)), 2: ((0, 1, 4), (0, 4, 2)), 4: ((0, 1, 5), (5, 1, 2)), 3: ((0, 3, 2), (3, 4, 2), (3, 1, 4)), 6: ((0, 1, 5), (1, 4, 5), (5, 4, 2)),
                 5: ((0, 3, 5), (3, 1, 2), (3, 2, 5)), 7: ((0, 3, 5), (3, 1, 4), (5, 4, 2), (3, 4, 5))}[bits]
            for q in t: out.append(tuple(X[:, list(q)] for X in A))
        P, N, U = (np.concatenate(x) for x in zip(*out))
    return P, N, U


def occlusion(P, N, tris, reach, rays=48):
    from embreex import rtcore_scene
    from embreex.mesh_construction import TriangleMesh
    sc = rtcore_scene.EmbreeScene(); TriangleMesh(sc, tris.astype(np.float32))
    lo, hi = tris.reshape(-1, 3).min(0), tris.reshape(-1, 3).max(0); r = 6; z = lo[2]-.0005
    TriangleMesh(sc, np.array([[(-r, -r, z), (r, -r, z), (r, r, z)], [(-r, -r, z), (r, r, z), (-r, r, z)]], np.float32))
    i = np.arange(rays)+.5; ph = i*2.399963; c = np.sqrt(1-i/rays); s = np.sqrt(i/rays); D = np.stack([s*np.cos(ph), s*np.sin(ph), c], 1)
    a = np.where(np.abs(N[:, :1]) > .8, [[0, 1., 0]], [[1., 0, 0]]); t = np.cross(N, a); t /= np.linalg.norm(t, axis=1, keepdims=True); b = np.cross(N, t); acc = np.zeros(len(P))
    for d in D:
        w = t*d[0]+b*d[1]+N*d[2]; h = sc.run((P+N*.0012).astype(np.float32), w.astype(np.float32), query='DISTANCE'); h = np.asarray(h); acc += np.clip(np.where(h > 1e6, reach, h)/reach, 0, 1)**.6
    return acc/rays


def quat(M):
    w = math.sqrt(max(0, 1+M[0, 0]+M[1, 1]+M[2, 2]))/2; x = math.sqrt(max(0, 1+M[0, 0]-M[1, 1]-M[2, 2]))/2; y = math.sqrt(max(0, 1-M[0, 0]+M[1, 1]-M[2, 2]))/2; z = math.sqrt(max(0, 1-M[0, 0]-M[1, 1]+M[2, 2]))/2
    return [math.copysign(x, M[2, 1]-M[1, 2]), math.copysign(y, M[0, 2]-M[2, 0]), math.copysign(z, M[1, 0]-M[0, 1]), w]


AX = np.array([[1, 0, 0], [0, 0, 1], [0, -1, 0]], float)      # Z up to Y up


def write(id, title, tags, objs, mats):
    """objs: top-level objects. Writes <id>.glb and its line in index.json."""
    B = {o.name: [] for o in objs}; world = []
    for o in objs:
        L, M = np.array(o.location, float), o.rot
        for m, p, n, u in baked(o): B[o.name].append([m, p, n, u]); world.append(p)
    W = np.concatenate(world); lo, hi = W.reshape(-1, 3).min(0), W.reshape(-1, 3).max(0); shift = np.array([-(lo[0]+hi[0])/2, -(lo[1]+hi[1])/2, -lo[2]]); size = hi-lo
    lim = max(.06, float(size.max())/22); room = 60000-len(W); bufs = []; views = []; acc = []; J = {'asset': {'version': '2.0', 'generator': 'Lexi-assets living-room builder'}, 'scene': 0, 'scenes': [{'nodes': []}], 'nodes': [], 'meshes': [], 'materials': [], 'textures': [], 'images': [], 'samplers': [{'magFilter': 9729, 'minFilter': 9987, 'wrapS': 10497, 'wrapT': 10497}]}
    off = [0]; ext = set()

    def view(b, target=None):
        b += b'\0'*(-len(b) % 4); v = {'buffer': 0, 'byteOffset': off[0], 'byteLength': len(b)}
        if target: v['target'] = target
        bufs.append(b); off[0] += len(b); views.append(v); return len(views)-1

    def access(a, ct, ty, target, norm=False, mm=False):
        d = {'bufferView': view(a.tobytes(), target), 'componentType': ct, 'count': len(a), 'type': ty}
        if norm: d['normalized'] = True
        if mm: d['min'], d['max'] = [float(x) for x in a.min(0)], [float(x) for x in a.max(0)]
        acc.append(d); return len(acc)-1
    seen = {}; mi = {}

    def tex(jpg):
        h = hashlib.sha1(jpg).digest()
        if h not in seen: J['images'].append({'bufferView': view(jpg), 'mimeType': 'image/png' if jpg[:4] == b'\x89PNG' else 'image/jpeg'}); J['textures'].append({'sampler': 0, 'source': len(J['images'])-1}); seen[h] = len(J['textures'])-1
        return {'index': seen[h]}

    def material(m):
        if m.name in mi: return mi[m.name]
        d = {'name': m.name, 'pbrMetallicRoughness': {'baseColorFactor': [round(c, 4) for c in m.color]+[1], 'metallicFactor': m.metal, 'roughnessFactor': m.rough}}; p = d['pbrMetallicRoughness']
        if m.maps:
            if 'color' in m.maps: p['baseColorTexture'] = tex(m.maps['color'])
            if 'glow' in m.maps: d['emissiveTexture'] = tex(m.maps['glow']); d['emissiveFactor'] = [1, 1, 1]
            if 'normal' in m.maps: d['normalTexture'] = {**tex(m.maps['normal']), 'scale': m.normal}
            if 'arm' in m.maps: t = tex(m.maps['arm']); p['metallicRoughnessTexture'] = t; d['occlusionTexture'] = t
        if m.glass: d['extensions'] = {'KHR_materials_transmission': {'transmissionFactor': 1}, 'KHR_materials_ior': {'ior': 1.45}}; ext.update(d['extensions'])
        if m.sheen: c = [min(1, m.sheen*(.35+.65*x**2.2)) for x in (m.tint or (.7, .7, .7))]; d['extensions'] = {'KHR_materials_sheen': {'sheenColorFactor': [round(x, 3) for x in c], 'sheenRoughnessFactor': .42}}; ext.add('KHR_materials_sheen')
        if getattr(m, 'cut', False): d.update(alphaMode='MASK', alphaCutoff=.5, doubleSided=True)
        if m.emit: d['emissiveFactor'] = [min(1, c*min(1, m.emit[3])) for c in m.emit[:3]]
        J['materials'].append(d); mi[m.name] = len(J['materials'])-1; return mi[m.name]
    total = 0; allp = np.concatenate([p for ps in B.values() for m, p, n, u in ps if not m.glass] or [W])
    for o in objs:
        groups = {}
        for m, p, n, u in B[o.name]: groups.setdefault(m.name, (m, []))[1].append((p, n, u))
        prims = []; L, M = np.array(o.location, float), o.rot
        for m, ps in groups.values():
            P, N, U = (np.concatenate(x) for x in zip(*ps)); k = len(P); P, N, U = split(P, N, U, lim, k+max(0, room)); room -= len(P)-k; total += len(P)
            p, n, u = P.reshape(-1, 3), N.reshape(-1, 3), U.reshape(-1, 2).astype(np.float32); n = n/np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-9)
            # keep uvs near zero so 32-bit floats stay exact
            key = np.concatenate([np.round(p*2e4), np.round(n*127), np.round(u*4096)], 1).astype(np.int64); _, i, inv = np.unique(key, axis=0, return_index=True, return_inverse=True); p, n, u = p[i], n[i], u[i]; inv = inv.ravel()
            a = 1-.82*(1-occlusion(p, n, allp, min(.55, float(size.max())*.35))) if not (m.glass or m.metal == 1 and m.rough < .05) else np.ones(len(p)); a = 1-(1-a)*.4 if getattr(m, 'cut', False) else 1-(1-a)*.45 if m.name == 'book-pages' else a; a = np.clip(a*1.06, 0, 1); q = np.stack([a, a**1.04, a**1.10, np.ones_like(a)], 1)
            lp = (p-L)@M@AX.T; ln = n@M@AX.T; idx = inv.astype(np.uint32); at = {'POSITION': access(lp.astype(np.float32), 5126, 'VEC3', 34962, mm=True), 'NORMAL': access(ln.astype(np.float32), 5126, 'VEC3', 34962), 'COLOR_0': access((q*255+.5).astype(np.uint8), 5121, 'VEC4', 34962, True)}
            if m.maps: at['TEXCOORD_0'] = access(u, 5126, 'VEC2', 34962)
            prims.append({'attributes': at, 'indices': access(idx if len(p) > 65535 else idx.astype(np.uint16), 5125 if len(p) > 65535 else 5123, 'SCALAR', 34963), 'material': material(m)})
        J['meshes'].append({'name': o.name, 'primitives': prims}); nd = {'name': o.name, 'mesh': len(J['meshes'])-1}; t = AX@(L+shift); nd['translation'] = [round(float(x), 6) for x in t]; Q = AX@M@AX.T
        if not np.allclose(Q, np.eye(3)): nd['rotation'] = quat(Q)
        J['nodes'].append(nd); J['scenes'][0]['nodes'].append(len(J['nodes'])-1)
    if not J['images']: [J.pop(k) for k in ('images', 'textures', 'samplers')]
    if ext: J['extensionsUsed'] = sorted(ext)
    J['accessors'], J['bufferViews'], J['buffers'] = acc, views, [{'byteLength': off[0]}]; js = json.dumps(J, separators=(',', ':')).encode(); js += b' '*(-len(js) % 4); bn = b''.join(bufs)
    data = struct.pack('<III', 0x46546C67, 2, 28+len(js)+len(bn))+struct.pack('<II', len(js), 0x4E4F534A)+js+struct.pack('<II', len(bn), 0x004E4942)+bn
    (HERE/f'{id}.glb').write_bytes(data)
    e = {'title': title, 'tags': sorted(tags), 'size_m': [round(float(size[i]), 3) for i in (0, 2, 1)], 'triangles': total, 'bytes': len(data), 'sources': {}, 'own_textures': True}
    with open(HERE/'source'/'.lock', 'w') as f:       # several builds may run at once
        fcntl.flock(f, fcntl.LOCK_EX); idx = HERE/'index.json'; d = json.loads(idx.read_text()) if idx.exists() else {}; d[id] = e; idx.write_text(json.dumps(dict(sorted(d.items())), indent=1, ensure_ascii=False)+'\n')
    print(f"{id}: {total} tris, {len(data)/1e6:.2f} MB, {e['size_m']} m{'  TOO BIG' if len(data) > MAX_BYTES or total > MAX_TRIS else ''}")


def jpeg(a, q=88, sub=2):
    b = io.BytesIO(); Image.fromarray(np.clip(np.asarray(a)*255+.5, 0, 255).astype('uint8')).save(b, 'JPEG', quality=q, subsampling=sub); return b.getvalue()


def inflate(V, F, pin, puff, ease, steps=80, bend=.09, seed=0):
    """Blow up a sewn cover. V rest points, F quads, pin 0..1 per point, ease spare cloth.
    Position-based cloth: air pushes out, threads resist stretch, spare length buckles into folds."""
    F = np.asarray(F); E = np.unique(np.sort(np.concatenate([F[:, [0, 1]], F[:, [1, 2]], F[:, [2, 3]], F[:, [3, 0]]]), 1), axis=0); D = np.concatenate([F[:, [0, 2]], F[:, [1, 3]]])
    n = len(V); nb = [[] for _ in range(n)]
    for a, b in E: nb[a].append(b); nb[b].append(a)
    # straight runs across a point resist folding
    S = []
    for i, l in enumerate(nb):
        if len(l) == 4:
            d = V[l]-V[i]; d /= np.linalg.norm(d, axis=1, keepdims=True); c = d@d.T
            for a in range(4):
                b = int(np.argmin(c[a]))
                if a < b and c[a, b] < -.5: S.append((l[a], l[b]))
    S = np.array(S or [(0, 0)]); C = np.concatenate([E, D, S]); L = np.linalg.norm(V[C[:, 0]]-V[C[:, 1]], axis=1); g = np.random.default_rng(seed)
    L[:len(E)] *= 1+ease; L[len(E):len(E)+len(D)] *= 1+ease; k = np.concatenate([np.full(len(E), 1.), np.full(len(D), .45), np.full(len(S), bend)]); sq = np.concatenate([np.full(len(E), .55), np.full(len(D), .2), np.full(len(S), 1.)])
    X = V+g.normal(0, .0009, V.shape); P0 = X.copy(); cnt = np.bincount(C.ravel(), np.repeat(k, 2), n)[:, None]; w = (1-pin*.97)[:, None]; h = L[:len(E)].mean()
    for s in range(steps):
        q = X[F]; fn = np.cross(q[:, 2]-q[:, 0], q[:, 3]-q[:, 1]); N = np.stack([np.bincount(F.ravel(), np.repeat(fn[:, i], 4), n) for i in range(3)], 1); N /= np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-12)
        vel = (X-P0)*.90; P0 = X; X = X+w*(vel+N*puff*.00016*min(1, s/12)*(h/.022))
        for _ in range(9):
            d = X[C[:, 1]]-X[C[:, 0]]; l = np.maximum(np.linalg.norm(d, axis=1), 1e-9); e = (l-L)/l; e = np.where(e < 0, e*sq, e)*k; d = d*e[:, None]*.5
            X = X+w*1.35*np.stack([np.bincount(C[:, 0], d[:, i], n)-np.bincount(C[:, 1], d[:, i], n) for i in range(3)], 1)/cnt
        X = X+(V-X)*(pin*.25)[:, None]
    return X
