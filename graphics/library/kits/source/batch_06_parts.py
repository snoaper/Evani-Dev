"""Fine detail shared by the batch 6 models: stamped fasteners, louvres, hoses, soft boxes and sculpted skins."""
from families import *  # noqa: F401,F403
from families import S
from batch_03_parts import text  # noqa: F401  mitred strokes, so letters shade cleanly
import forge


def asset(theme, name, genres, words='', most=24000, after=None):
    """forge.asset for models built from many small parts. Extra sides and bevels are kept for what is large on screen,
    more strictly each time until the parts come to at most `most` triangles. after() then runs once over the finished parts, for weathering."""
    def wrap(fn):
        def built():
            n, c, state, lean = len(S.parts), S.count, S.rng.bit_generator.state, S.lean
            try:
                for save in (1.7, 3, 5, 9, 20) if S.size else (1,):
                    del S.parts[n:]
                    S.nodes.clear()
                    S.count, S.lean, S.rng.bit_generator.state = c, lean*save, state
                    fn()
                    if sum(len(p.F) for p in S.parts[n:]) <= most:
                        break
            finally:
                S.lean = lean
            if after:
                after()
        built.__module__ = fn.__module__
        forge.asset(theme, name, genres, words)(built)
        return fn
    return wrap


def drape(rim, p, m, thick, rings=9, n=56, reach=.05):
    """A sauce or cloth lying over what is already built: rim(angle) is its reach, p its centre, thick its thickness.
    The edge swells into a bead, as thick syrup does."""
    M = S.stack[-1]
    o = (M @ [*p, 1])[:3]
    T = np.vstack([q.V[q.F] for q in S.parts if q.uv is None])
    near = (T[:, :, :2].min(1) < o[:2]+reach).all(1) & (T[:, :, :2].max(1) > o[:2]-reach).all(1)
    a, b, c = T[near].transpose(1, 0, 2)
    det = (b[:, 1]-c[:, 1])*(a[:, 0]-c[:, 0])+(c[:, 0]-b[:, 0])*(a[:, 1]-c[:, 1])
    ok = np.abs(det) > 1e-14
    a, b, c, det = a[ok], b[ok], c[ok], det[ok]
    G = []
    for i in range(rings+1):
        for j in range(n):
            t = j*TAU/n
            k = i/rings
            r = rim(t)*k
            x, y = o[0]+r*math.cos(t), o[1]+r*math.sin(t)
            u = ((b[:, 1]-c[:, 1])*(x-c[:, 0])+(c[:, 0]-b[:, 0])*(y-c[:, 1]))/det
            v = ((c[:, 1]-a[:, 1])*(x-c[:, 0])+(a[:, 0]-c[:, 0])*(y-c[:, 1]))/det
            h = (u*a[:, 2]+v*b[:, 2]+(1-u-v)*c[:, 2])[(u >= 0) & (v >= 0) & (u+v <= 1)]
            h = h[h < o[2]]
            G.append((x, y, h.max() if len(h) else np.nan, k))
    G = np.array(G)
    Z = G[:, 2].reshape(rings+1, n)
    for i in range(1, rings+1):
        Z[i] = np.where(np.isnan(Z[i]), Z[i-1]-thick, Z[i])
    for _ in range(2):
        Z = np.maximum(Z, (np.roll(Z, 1, 1)+np.roll(Z, -1, 1))/2)
    k = G[:, 3].reshape(rings+1, n)
    top = Z+thick*(.75+.55*np.exp(-((k-.86)/.1)**2))*np.sqrt(np.clip(1-k**10, 0, 1))-thick*.25*(k == 1)
    V = np.c_[G[:, :2], top.ravel()]
    F = []
    for i in range(rings):
        for j in range(n):
            q = [i*n+j, i*n+(j+1) % n, (i+1)*n+(j+1) % n, (i+1)*n+j]
            F += [(q[0], q[3], q[2]), (q[0], q[2], q[1])]
    R = np.linalg.inv(M)
    return emit(V @ R[:3, :3].T+R[:3, 3], F, m, soft=80)


def grime(dust, h, much=.8, streak=.32, kinds=('paint', 'gloss', 'enamel', 'cloth', 'rubber', 'metal', 'iron'), seed=5, add=5000):
    """Weather the painted parts: road dust thickening towards the ground up to height h, settled dust on top faces,
    darker rain streaks down the sides and faint fading. Adds at most about `add` triangles to hold the pattern."""
    if not S.size:
        return
    P = [p for p in S.parts if p.uv is None and p.tint is None and forge.spec_kind(p.mat) in kinds and '~' not in p.mat and '*' not in p.mat]
    if not P:
        return
    z0 = min(p.V[:, 2].min() for p in S.parts)
    size = float(np.ptp(np.vstack([p.V for p in S.parts]), axis=0).max())
    kept = [(p.V, p.local, p.F, p.edge) for p in P]
    n0 = sum(len(p.F) for p in P)
    for lim in (30, 24, 18, 14, 10, 7):
        for p, k in zip(P, kept):
            p.V, p.local, p.F, p.edge = k
            forge.refine(p, size/lim)
        if sum(len(p.F) for p in P) < n0+add:
            break
    D = lin(dust)
    todo = {}
    for p in P:
        kind, _, h_ = forge.ALIAS.get(p.mat, p.mat).partition('#')
        base = lin('#'+h_ if h_ else forge.KINDS[kind][0])
        V, N = p.V, normals(p.V, p.F)
        z = V[:, 2]-z0
        up = np.clip(N[:, 2], 0, 1)
        n = waves(V, 11/size, seed)*.6+waves(V, 30/size, seed+1)*.4
        w = much*np.clip(1-z/h, 0, 1)**1.2*np.clip(.85+.7*n, 0, 1.4)+much*.55*up*np.clip(.3+.95*waves(V, 15/size, seed+2), 0, 1)
        s = np.clip(waves(V*[1, 1, .1], 45/size, seed+3)*1.5-.35, 0, 1)*(1-np.abs(N[:, 2]))*streak
        C = (base+(D-base)*np.clip(w, 0, .85)[:, None])*(1-s)[:, None]*(1+.07*n)[:, None]
        todo.setdefault(p.mat, []).append((p, kind, np.clip(C, 0, 1)))
    for rows in todo.values():
        # one lighter base colour per material, with the pattern multiplied over it, so the base still recolours the part
        top = np.clip(np.max([C.max(0) for _, _, C in rows], 0), 1e-3, 1)
        srgb = np.where(top <= .0031308, top*12.92, 1.055*top**(1/2.4)-.055)
        m = rows[0][1]+'#'+''.join(f'{math.ceil(v*255):02x}' for v in srgb)
        for p, _, C in rows:
            p.mat, p.tint = m, np.clip(C/lin('#'+m.partition('#')[2]), 0, 1)


def mirror():
    """Swap left and right of the finished model, moving parts included."""
    for p in S.parts:
        p.V, p.F = p.V*[-1, 1, 1], p.F[:, ::-1]
        if p.nrm is not None:
            p.nrm = p.nrm*[-1, 1, 1]
    for n, o in S.nodes.items():
        S.nodes[n] = np.asarray(o)*[-1, 1, 1]


def lathe(profile, at_=(0, 0, 0), m='steel', seg=24, *a, **k):
    """forge.lathe with fewer sides asked for: these models have many small turned parts, and forge adds sides to large ones."""
    return forge.lathe(profile, at_, m, seg if seg < 13 else max(12, int(seg*.62)), *a, **k)


def extr(poly, d, at_=(0, 0, 0), m='oak', plane='xz', b=None, *a, **k):
    """forge.extr that leaves out an edge bevel too small to see."""
    b = min(.12*d, .01) if b is None else b
    return forge.extr(poly, d, at_, m, plane, 0 if S.size and forge.seen(b) < .0007 else b, *a, **k)


def torus(R, r, at_=(0, 0, 0), m='steel', rot=(0, 0, 0), seg=28, seg2=10, axis='z', arc_=360):
    return forge.torus(R, r, at_, m, rot, seg if seg < 13 else max(12, int(seg*.7)), min(seg2, 8), axis, arc_)


def stamp(fn, places, spin=None):
    """Build fn once and repeat it at (position, normal[, scale]) places as merged meshes; its +Z follows the normal."""
    S.stack.append(np.eye(4))
    try:
        ps = grab(fn)
    finally:
        S.stack.pop()
    Ms = []
    for i, q in enumerate(places):
        n = np.asarray(q[1], float)
        n = n/np.linalg.norm(n)
        x = np.cross((0, 1, 0) if abs(n[1]) < .9 else (0, 0, 1), n)
        x /= np.linalg.norm(x)
        R = np.c_[x, np.cross(n, x), n]
        if spin is not None:
            R = R @ rotm((0, 0, spin[i] if np.ndim(spin) else spin))
        Ms.append((R*(q[2] if len(q) > 2 else 1), np.asarray(q[0], float)))
    for p in ps:
        if not Ms:
            break
        V = np.vstack([p.V @ R.T+t for R, t in Ms])
        F = np.vstack([p.F+i*len(p.V) for i in range(len(Ms))])
        T = np.tile(p.tint, (len(Ms), 1)) if isinstance(p.tint, np.ndarray) else p.tint
        emit(V, F, p.mat, soft=p.soft, tint=T, grain='xyz'[p.grain])


def line(a, b, n):
    """n points from a to b, both included."""
    return [tuple(p) for p in np.linspace(np.asarray(a, float), np.asarray(b, float), n)]


def rivets(pts, r, n=(0, 0, 1), m='darksteel', seg=6):
    """Domed rivet heads. n is one normal for all, or a function of the point."""
    stamp(lambda: lathe([(r, -r*.2), (r*.8, r*.36), (0, r*.62)], m=m, seg=seg),
          [(p, n(np.asarray(p)) if callable(n) else n) for p in pts])


def bolts(pts, r, n=(0, 0, 1), m='steel', washer='darksteel'):
    """Hexagon bolt heads on washers."""
    def one():
        lathe([(r*1.35, -r*.04), (r*1.3, r*.18), (0, r*.18)], m=washer, seg=10)
        lathe([(r, r*.1), (r, r*.66), (r*.84, r*.8), (0, r*.8)], m=m, seg=6, soft=20)
    stamp(one, [(p, n(np.asarray(p)) if callable(n) else n) for p in pts], spin=[(i*37) % 60 for i in range(len(pts))])


def screws(pts, r, n=(0, 0, 1), m='steel'):
    """Flush round heads with a cross slot."""
    def one():
        lathe([(r, -r*.1), (r*.9, r*.24), (0, r*.32)], m=m, seg=10)
        box(r*1.2, r*.26, r*.1, (0, 0, r*.29), 'black', b=0)
        box(r*.26, r*1.2, r*.108, (0, 0, r*.29), 'black', b=0)
    stamp(one, [(p, n(np.asarray(p)) if callable(n) else n) for p in pts], spin=[(i*53) % 90 for i in range(len(pts))])


def rbox(sx, sy, sz, r, at_=(0, 0, 0), m='paint', rot=(0, 0, 0), k=4, c=False, taper=1, tint=None):
    """Box with fully rounded edges and corners. at_ is the middle of its base, or its centre with c=True."""
    h = np.array([sx, sy, sz])/2
    r = min(r, *(h-1e-5))
    tx, ty = (taper, taper) if np.isscalar(taper) else taper
    lon = [(q, math.pi/2*(q+i/k)) for q in range(4) for i in range(k+1)]
    lat = [(s, math.radians(a)) for s, a in [(-1, -90+90*i/k) for i in range(k+1)]+[(1, 90*i/k) for i in range(k+1)]]
    V = []
    for s, b in lat:
        for q, a in lon:
            d = np.array([math.cos(b)*math.cos(a), math.cos(b)*math.sin(a), math.sin(b)])
            g = np.array([(1, 1), (-1, 1), (-1, -1), (1, -1)][q]+(s,))
            p = d*r+g*(h-r)
            t = p[2]/sz+.5
            V.append((p[0]*(1+(tx-1)*t), p[1]*(1+(ty-1)*t), p[2]+(0 if c else h[2])))
    n, F = len(lon), []
    for i in range(len(lat)-1):
        for j in range(n):
            A, B, C, D = i*n+j, i*n+(j+1) % n, (i+1)*n+(j+1) % n, (i+1)*n+j
            F += [(A, B, C), (A, C, D)]
    e = (len(lat)-1)*n
    q = [0, k+1, 2*(k+1), 3*(k+1)]
    F += [(q[0], q[2], q[1]), (q[0], q[3], q[2]), (e+q[0], e+q[1], e+q[2]), (e+q[0], e+q[2], e+q[3])]
    V, F = np.array(V), np.array(F)
    a, b, c_ = V[F].transpose(1, 0, 2)
    return emit(V, F[np.linalg.norm(np.cross(b-a, c_-a), axis=1) > 1e-14], m, at_, rot, tint=tint)


def louvres(w, h, n, at_=(0, 0, 0), rot=(0, 0, 0), m='gunmetal', back='black', depth=.03, frame=True, tilt=35):
    """Framed bank of slats on a surface facing -Y; at_ is the middle of its base."""
    with at(*at_, rot=rot):
        box(w, depth*.3, h, (0, -depth*.05, 0), back, b=0)
        p = h/n
        for i in range(n):
            box(w*.97, depth*.18, p*.95, (0, -depth*.45, p*(i+.5)), m, (tilt, 0, 0), c=True, b=min(depth*.05, p*.1))
        if frame:
            f = min(w, h)*.05
            for s in sides():
                box(f, depth, h+2*f, (s*(w/2+f/2), -depth*.4, -f), m)
                box(w+.0002, depth*.98, f, (0, -depth*.4, h if s > 0 else -f), m)


def hose(pts, r, m='rubber', pitch=1.1, seg=10, sm=8):
    """Ribbed flexible hose."""
    P = spline(pts, sm)
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    n = max(4, int(s[-1]/(r*pitch)))*2
    t = np.linspace(0, s[-1], n+1)
    return tube(np.c_[[np.interp(t, s, P[:, i]) for i in range(3)]].T, [r if i % 2 else r*.8 for i in range(n+1)], m, seg, 0)


def coil(R, r, z0, z1, turns, m='chrome', seg=8, step=14, R2=None, flat=1.):
    """Helical spring with closed ends."""
    n = int(turns*step)
    a = np.linspace(0, turns*TAU, n+1)
    t = np.linspace(0, 1, n+1)
    z = z0+(z1-z0)*np.clip((t-.5/turns)/(1-1/turns), 0, 1)
    k = R+((R if R2 is None else R2)-R)*t
    return tube(np.c_[k*np.cos(a), k*np.sin(a), z], r, m, seg, 0, flat=flat)


def gemstar(n, r, r2, h, m='gold', at_=(0, 0, 0), rot=(0, 0, 0), start=90., base=0.):
    """Star with a raised ridge to every point. It lies in XZ and rises h towards -Y."""
    p = star(n, r, r2, start)
    V = np.vstack([np.c_[p[:, 0], np.full(len(p), base), p[:, 1]], [[0, -h, 0]]])
    k = len(p)
    F = [(i, (i+1) % k, k) for i in range(k)]
    return emit(V, F, m, at_, rot, soft=4)


def normals(V, F):
    n = np.cross(V[F[:, 1]]-V[F[:, 0]], V[F[:, 2]]-V[F[:, 0]])
    N = np.zeros_like(V)
    for i in range(3):
        np.add.at(N, F[:, i], n)
    return N/np.maximum(np.linalg.norm(N, axis=1), 1e-12)[:, None]


def cell(P, size, seed=1, stretch=(1, 1, 1)):
    """Cellular pattern: 0 in the cracks between cells rising to about 1 in their middles, and a tone per cell."""
    from scipy.spatial import cKDTree
    Q = P/size/np.asarray(stretch, float)
    lo = np.floor(Q.min(0))-1
    dim = (np.ceil(Q.max(0))+2-lo).astype(int)
    g = np.random.default_rng(seed)
    grid = np.stack(np.meshgrid(*[np.arange(d) for d in dim], indexing='ij'), -1).reshape(-1, 3)+lo
    pts = grid+g.uniform(.1, .9, grid.shape)
    near = cKDTree(Q).query(pts, distance_upper_bound=2)[0] < 2
    pts, tone = pts[near], g.random(len(grid))[near]
    d, i = cKDTree(pts).query(Q, k=2)
    return np.clip((d[:, 1]-d[:, 0])*1.6, 0, 1), tone[i[:, 0]]


def rework(p, bump=None, paint=None):
    """Displace a part along its normals by bump(V, N) and recolour it with paint(V, N, colour) -> colour."""
    V, N = p.local, normals(p.local, p.F)
    if paint:
        C = p.tint if isinstance(p.tint, np.ndarray) else np.ones((len(V), 3))
        p.tint = np.clip(paint(V, N, C), 0, 1)
        if '#' not in p.mat:
            p.mat += '#ffffff'
    if bump:
        W = V+N*np.asarray(bump(V, N))[:, None]
        # recover the placing transform from the part itself
        A = np.c_[V, np.ones(len(V))]
        M = np.linalg.lstsq(A, p.V, rcond=None)[0]
        p.local, p.V = W, np.c_[W, np.ones(len(W))] @ M
    return p


def sculpt(prims, k=.1, res=90, m='leather', bump=None, paint=None, cuts=()):
    """sdf() skin with surface relief and painted colour. Returns the vertices for front() and flank()."""
    sdf(prims, k, res, m, cuts=cuts)
    return rework(S.parts[-1], bump, paint).local


def mix(a, b, t):
    """Blend two linear colours or hex strings by t (n,)."""
    a, b = (lin(c) if isinstance(c, str) else c for c in (a, b))
    return a+(b-a)*np.clip(t, 0, 1)[:, None]


def lumpy(fn, amount, freq, seed=3, paint=None):
    """Run fn and roughen everything it built with smooth noise."""
    n = len(S.parts)
    fn()
    for p in S.parts[n:]:
        rework(p, lambda V, N: amount*waves(V, freq, seed), paint)


def bracket(w, h, t, at_=(0, 0, 0), rot=(0, 0, 0), m='gunmetal', r=None):
    """Bolted plate on a surface facing -Y, centred on at_."""
    with at(*at_, rot=rot):
        extr(rrect(w, h, min(w, h)*.18, 4), t, (0, -t/2, 0), m, b=t*.25)
        q = r or min(w, h)*.09
        bolts([(x*(w/2-q*2.2), -t, z*(h/2-q*2.2)) for x in sides() for z in sides()], q, (0, -1, 0))
