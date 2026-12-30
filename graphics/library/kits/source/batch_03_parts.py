"""Batch 3's own shape helpers: filleted solids, worn masonry, feathers, animal skins and small hardware."""
from families import *  # noqa: F401,F403
from forge import S
import shapes


# ---- outlines and solids
def rounded(pts, r, n=4, closed=False):
    """Round the corners of an outline or a lathe profile. r is one radius or one for each point."""
    P = np.asarray(pts, float)
    R = np.broadcast_to(r, len(P))
    out = []
    for i, p in enumerate(P):
        if (not closed and i in (0, len(P)-1)) or R[i] <= 0:
            out.append(p)
            continue
        a, b = P[i-1]-p, P[(i+1) % len(P)]-p
        la, lb = np.linalg.norm(a), np.linalg.norm(b)
        if min(la, lb) < 1e-9:
            out.append(p)
            continue
        a, b = a/la, b/lb
        half = math.acos(np.clip(a @ b, -1, 1))/2
        if half > 1.5:
            out.append(p)
            continue
        d = min(R[i]/math.tan(half), la*.48, lb*.48)
        s, e = p+a*d, p+b*d
        for t in np.linspace(0, 1, n+1):
            out.append((1-t)**2*s+2*t*(1-t)*(p*.75+(s+e)*.125)+t*t*e)
    return np.array(out)


def turn(pts, r=.004, at_=(0, 0, 0), m='steel', seg=24, n=2, **kw):
    """Lathe with filleted corners."""
    return lathe(rounded(pts, r, n), at_, m, seg, **kw)


def rbox(sx, sy, sz, at_=(0, 0, 0), m='paint', r=.02, R=None, n=3, rot=(0, 0, 0), c=False, taper=1, tint=None, top=None):
    """Box whose upright corners (R) or top edge (top) are rounder than its other edges (r). Plain ones are box()."""
    if R is None and top is None:
        return box(sx, sy, sz, at_, m, rot, b=r, taper=taper, c=c, tint=tint)
    lim = .495*min(sx, sy, sz)
    r = min(r, lim)
    R = min(r if R is None else R, .495*min(sx, sy))
    t = r if top is None else min(top, lim)
    rings = []
    ang = np.linspace(0, math.pi/2, n+1)
    lev = [(r*(1-math.sin(a)), r*(1-math.cos(a))) for a in ang]+[(t*(1-math.sin(a)), sz-t*(1-math.cos(a))) for a in ang[::-1]]
    tx, ty = (taper, taper) if np.isscalar(taper) else taper
    for o, z in lev:
        k = z/sz
        q = rrect(sx-2*o, sy-2*o, max(R-o, 2e-4), n+1)*[1+(tx-1)*k, 1+(ty-1)*k]
        rings.append(np.c_[q, np.full(len(q), z-(sz/2 if c else 0))])
    return loft(rings, m, at_, rot, soft=42, tint=tint)


def slab(poly, d, r=.01, at_=(0, 0, 0), m='oak', plane='xz', n=3, rot=(0, 0, 0), holes=(), grain=None, tint=None, back=None):
    """Extrusion like extr() whose rims are rounded over r in n steps."""
    import mapbox_earcut as earcut
    loops = []
    for i, p in enumerate([poly, *holes]):
        p = np.asarray(p, float)
        p = p[np.linalg.norm(p-np.roll(p, 1, 0), axis=1) > 1e-6]
        loops.append(p if (area2(p) > 0) == (i == 0) else p[::-1])
    r = min(r, .49*d)
    b = r if back is None else min(back, .49*d)
    A = np.linspace(0, math.pi/2, n+1)
    lev = [(b*(1-math.sin(a)), b*(1-math.cos(a))) for a in A]+[(r*(1-math.sin(a)), d-r*(1-math.cos(a))) for a in A[::-1]]
    z0 = 0 if plane == 'xy' else -d/2
    if plane == 'xz':  # its front is -Y, the end of the sweep
        z0 = -d/2
    V = [np.vstack([np.c_[inset(p, o) if o > 1e-9 else p, np.full(len(p), z0+z)] for p in loops]) for o, z in lev]
    k0, s, F = sum(map(len, loops)), 0, []
    for p in loops:
        k = len(p)
        i = np.arange(k)
        j = (i+1) % k
        for lv in range(len(lev)-1):
            a, bb, c, e = lv*k0+s+i, lv*k0+s+j, (lv+1)*k0+s+j, (lv+1)*k0+s+i
            F += [np.c_[a, bb, c], np.c_[a, c, e]]
        s += k
    for lv in (0, len(lev)-1):
        cap = V[lv][:, :2]
        tri = np.asarray(earcut.triangulate_float64(cap, np.cumsum([len(p) for p in loops]).astype(np.uint32)), int).reshape(-1, 3)
        e, f = cap[tri[:, 1]]-cap[tri[:, 0]], cap[tri[:, 2]]-cap[tri[:, 0]]
        neg = e[:, 0]*f[:, 1]-e[:, 1]*f[:, 0] < 0
        tri[neg] = tri[neg][:, ::-1]
        F.append((tri if lv else tri[:, ::-1])+lv*k0)
    return emit(np.vstack(V) @ PLANE[plane].T, np.vstack(F), m, at_, rot, grain, 42, tint)


def gridbox(sx, sy, sz, cell, r):
    """Welded, evenly divided box with rounded edges, centred. Returns vertices and faces."""
    h = np.array([sx, sy, sz])/2
    r = min(r, .45*min(sx, sy, sz))
    ax = []
    for q in h:
        k = max(1, int(round(2*(q-r)/cell)))
        ax.append(np.r_[-q, -q+r*.45, np.linspace(-q+r, q-r, k+1), q-r*.45, q])
    V, F, n = [], [], 0
    for a in range(3):
        o, p = (a+1) % 3, (a+2) % 3
        for s in (-1, 1):
            U, W = np.meshgrid(ax[o], ax[p], indexing='ij')
            P = np.zeros((*U.shape, 3))
            P[..., a], P[..., o], P[..., p] = s*h[a], U, W
            k, l = U.shape
            i = (np.arange(k-1)[:, None]*l+np.arange(l-1)).reshape(-1)+n
            q = [i, i+l, i+l+1, i+1]
            q = q if s > 0 else q[::-1]
            F += [np.c_[q[0], q[1], q[2]], np.c_[q[0], q[2], q[3]]]
            V.append(P.reshape(-1, 3))
            n += k*l
    V, F = np.vstack(V), np.vstack(F)
    core = np.clip(V, -(h-r), h-r)
    d = V-core
    L = np.linalg.norm(d, axis=1)
    V = np.where(L[:, None] > 1e-9, core+d/np.maximum(L, 1e-9)[:, None]*np.minimum(L, r)[:, None], V)
    _, first, inv = np.unique(np.round(V, 6), axis=0, return_index=True, return_inverse=True)
    V, F = V[first], inv.reshape(-1)[F]
    return V, F[(F[:, 0] != F[:, 1]) & (F[:, 1] != F[:, 2]) & (F[:, 0] != F[:, 2])]


def block(sx, sy, sz, at_=(0, 0, 0), m='stone', rot=(0, 0, 0), cell=.09, r=.02, rough=.006, chips=3, c=False, seed=None, tint=None, grain=None):
    """Hewn stone block: rounded, uneven faces and knocked-off corners. at_ is the middle of its base."""
    g = np.random.default_rng(S.count*13+3 if seed is None else seed)
    V, F = gridbox(sx, sy, sz, cell, r)
    h = np.array([sx, sy, sz])/2
    o = g.uniform(-9, 9, 3)
    k = 2.2/max(cell*4, .12)
    nrm = np.where(np.abs(V) > h-r*1.01, np.sign(V), 0)
    nrm /= np.maximum(np.linalg.norm(nrm, axis=1), 1)[:, None]
    V = V+nrm*(waves(V+o, k, int(g.integers(1e6)))*rough)[:, None]
    for _ in range(chips):
        e = g.choice([-1, 1], 3)*h
        a = int(np.argmax(np.where(np.arange(3) == g.integers(3), 1, 0)))
        e[a] *= g.uniform(-.9, .9)
        d = np.sign(e)*g.uniform(.5, 1, 3)
        d[a] = g.uniform(-.5, .5)
        d /= np.linalg.norm(d)
        rad = min(sx, sy, sz)*g.uniform(.2, .45)
        near = np.exp(-((V-e)**2).sum(1)/(2*rad**2))
        q = (V-e) @ d+min(sx, sy, sz)*g.uniform(.05, .11)
        V = V-(np.maximum(q, 0)*(near > .2))[:, None]*d
    if not c:
        V = V+[0, 0, sz/2]
    return emit(V, F, m, at_, rot, soft=48, tint=tint, grain=grain)


def dome(r, h, at_=(0, 0, 0), m='steel', seg=32, n=6, lip=0., rot=(0, 0, 0), e=1.):
    """Shallow cap of radius r and height h."""
    t = np.linspace(0, math.pi/2, n+1)
    p = [(0, -lip), (r, -lip)]+[(r*math.cos(a), h*math.sin(a)**e) for a in t]
    return lathe(p, at_, m, seg, rot, soft=60)


def bolt(at_, r=.01, m='steel', rot=(90, 0, 0), kind='hex'):
    """Fastener standing out along its own +Z; the default turn points it to -Y."""
    with at(*at_, rot=rot):
        lathe([(0, -r*.3), (r*1.25, -r*.3), (r*1.25, r*.12), (r*1.1, r*.25), (0, r*.25)], m=m, seg=14)
        if kind == 'hex':
            lathe([(r*.86, r*.2), (r*.86, r*.72), (r*.7, r*.88), (0, r*.88)], m=m, seg=6, soft=25)
        else:
            lathe([(r, r*.2), (r*.92, r*.5), (r*.5, r*.78), (0, r*.84)], m=m, seg=12, soft=60)


def fur(P, N, D, L, n=1, W=None, lo='#b8ab92', hi='#fbf6ea', spread=.5):
    """Tufted fur: n tapering locks from each root P, leaning along D out of the skin with normal N."""
    P, N, D = (np.repeat(np.atleast_2d(np.asarray(q, float)), n, 0) for q in (P, N, D))
    k = len(P)
    J = S.rng.normal(size=(k, 3))
    P = P+J*L*.12
    d = D+J[:, ::-1]*spread
    k = S.rng.uniform(0, 1, k)
    c = lin(lo)+(lin(hi)-lin(lo))*k[:, None]
    return feathers(P, d, N, L*(.7+.6*k), W or L*.3, c*.85, 'wax', .45, .5, 3, .25, .8, ends=c, two=True)


def fur_ring(R, r, z, L, n=300, at_=(0, 0), sy=1., lo='#b8ab92', hi='#fbf6ea', down=.6, arc_=(-60, 150), W=None):
    """Fur all over a rolled rim of radius R and roll radius r."""
    i = np.arange(n)
    a = i*2.399963
    b = np.radians(arc_[0]+(arc_[1]-arc_[0])*S.rng.uniform(0, 1, n))
    N = np.c_[np.cos(b)*np.cos(a), np.cos(b)*np.sin(a), np.sin(b)]
    P = np.c_[(R+r*np.cos(b))*np.cos(a)+at_[0], (R+r*np.cos(b))*np.sin(a)*sy+at_[1], z+r*np.sin(b)]
    T = np.c_[-np.sin(a), np.cos(a), 0*a]
    return fur(P, N, np.c_[np.cos(a), np.sin(a), 0*a]*.5+T*.35-[0, 0, down], L, 1, W, lo, hi)


def cuts(f, n, L, w=.0012, m='steel#f0f2f4', out=.0005, lo=(.1, .1), hi=(.9, .9), under=None):
    """Blade marks scored across a surface f(u, v): bright slivers, each beside a darker lip."""
    for _ in range(n):
        u, v = rand(lo[0], hi[0]), rand(lo[1], hi[1])
        a, l = rand(-1.1, 1.1)+math.pi/2*(rand() < .3), L*rand(.4, 1)
        for k, mm in ((0, m), (1, under)):
            if mm:
                P = [on(f, u+(math.cos(a)*t*l)+k*.006, v+math.sin(a)*t*l+k*.006, out-k*w*.8)[0] for t in np.linspace(-.5, .5, 7)]
                tube(P, [w*.2, w, w*1.3, w*.8, w*.1], mm, 5, 0, flat=.35)


def lily(x, y, z, r, a=0, bloom=None):
    """Floating lily pad with a notch and raised rim, and a flower if bloom gives a colour."""
    def f(u, v):
        t = math.radians(a+14+332*u)
        q = r*v*(1+.03*math.sin(t*5))
        return x+q*math.cos(t), y+q*math.sin(t), z+r*.1*v**6+r*.02*math.sin(t*9)*v
    paint(sheet(f, 28, 5, 'leaf', r*.02), lambda V: mix('#7fa848', '#2f5f2c', np.hypot(V[:, 0]-x, V[:, 1]-y)/r)*(1+.12*np.cos(np.arctan2(V[:, 1]-y, V[:, 0]-x)*11))[:, None])
    if bloom:
        for k, (n, t, l) in enumerate(((9, 22, .5), (7, 48, .42), (5, 70, .32))):
            for i in range(n):
                leaf(r*l, r*.17, (x, y, z+r*.05), 'leaf', (0, -t, i*360/n+k*17), droop=-.25, n=5, tint=(bloom, '#fff4f4'))
        dot(r*.08, (x, y, z+r*.16), 'food#f0c040', sub=2)


def reeds(x, y, z, h, n=9, spread=.03):
    """Rushes standing in water, some with brown heads."""
    for i in range(n):
        a, b, l = rand(0, TAU), rand(.05, .3), h*rand(.6, 1)
        p = np.array([x+rand(-spread, spread), y+rand(-spread, spread), z])
        q = [p, p+[b*l*.25*math.cos(a), b*l*.25*math.sin(a), l*.55], p+[b*l*math.cos(a), b*l*math.sin(a), l]]
        tube(q, [h*.012, h*.01, h*.002], 'leaf'+pick('#5f8a3a', '#7a9a48', '#4a7430'), 5, 4, flat=.45)
        if i % 3 == 0:
            e, d = q[2], (q[2]-q[1])/np.linalg.norm(q[2]-q[1])
            rod(tuple(e-d*h*.14), tuple(e), h*.02, 'cloth~.3#5a3820', h*.019, 10)


def rivets(pts, r, m='iron', rot=(90, 0, 0)):
    for p in pts:
        lathe([(r*1.02, -r*.2), (r, r*.15), (r*.74, r*.55), (r*.36, r*.76), (0, r*.82)], p, m, 10, rot, soft=70)


def vent(w, h, n, at_=(0, 0, 0), m='black', fin='gunmetal', d=.02, rot=(0, 0, 0)):
    """Louvred grille facing -Y; at_ is its centre."""
    with at(*at_, rot=rot):
        slab(rrect(w, h, min(w, h)*.1), d, .003, m=fin, holes=[rrect(w*.92, h*.88, min(w, h)*.06)], n=2)
        box(w*.93, d*.3, h*.9, (0, d*.3, 0), m, c=True, b=0)
        for i in range(n):
            box(w*.93, d*.9, h*.88/n*.32, (0, 0, -h*.44+h*.88*(i+.5)/n), fin, (32, 0, 0), c=True, b=.0008)


def hose(pts, r, m='rubber', ribs=0, seg=10, sm=8, cap='steel'):
    """Flexible hose, ribbed if ribs is set, with ferrules on its ends."""
    P = spline(pts, sm)
    if ribs:
        s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
        t = np.linspace(0, s[-1], ribs*2+1)
        P = np.stack([np.interp(t, s, P[:, i]) for i in range(3)], 1)
        tube(P, [r if i % 2 else r*.82 for i in range(len(t))], m, seg, 0, soft=70)
    else:
        tube(P, r, m, seg, 0)
    if cap:
        for a, b in ((P[0], P[1]), (P[-1], P[-2])):
            d = (b-a)/np.linalg.norm(b-a)
            rod(a-d*r*.3, a+d*r*2.2, r*1.28, cap, seg=14)


def coil(R, r, turns, h, at_=(0, 0, 0), m='rope', n=18, seg=7, rot=(0, 0, 0), R2=None):
    """Cord wound round Z, climbing by h."""
    t = np.linspace(0, turns, int(turns*n)+1)
    q = R+((R if R2 is None else R2)-R)*t/turns
    a = t*TAU
    return tube(np.c_[q*np.cos(a), q*np.sin(a), h*t/turns], r, m, seg, 0, at_=at_, rot=rot)


def twist(pts, r, m='rope', strands=3, pitch=6., seg=6, sm=6, closed=False):
    """Laid rope: strands wound round a path."""
    P = spline(pts, sm, closed) if sm else np.asarray(pts, float)
    if closed:
        P = np.vstack([P, P[:1]])
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    n = int(max(8, min(260, s[-1]/(r*1.3))))
    t = np.linspace(0, s[-1], n)
    P = np.stack([np.interp(t, s, P[:, i]) for i in range(3)], 1)
    T = np.gradient(P, axis=0)
    T /= np.maximum(np.linalg.norm(T, axis=1), 1e-9)[:, None]
    u = np.cross(T[0], (0, 0, 1) if abs(T[0][2]) < .9 else (0, 1, 0))
    U = []
    for q in T:
        u = u-q*(u @ q)
        u /= np.linalg.norm(u)
        U.append(u)
    U = np.array(U)
    W = np.cross(T, U)
    turns = round(s[-1]/(r*pitch))
    for k in range(strands):
        a = (t/s[-1]*turns+k/strands)*TAU
        tube(P+(np.cos(a)[:, None]*U+np.sin(a)[:, None]*W)*r*.5, r*.56, m, seg, 0)


def stitches(pts, w=.004, r=.0009, m='rope#d8c79a', gap=1.8):
    """Dashes of thread along a path."""
    P = np.asarray(pts, float)
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    n = max(1, int(s[-1]/(w*gap)))
    f = lambda t: np.array([np.interp(t, s, P[:, i]) for i in range(3)])
    for i in range(n):
        a = (i+.5)*s[-1]/n
        tube([f(a-w/2), f(a+w/2)], r, m, 5, 0)




# ---- colouring
def paint(p, fn, m=None):
    """Colour a part by position: fn takes its local vertices and returns linear RGB rows."""
    p.tint = np.clip(np.asarray(fn(p.local), float), 0, 1)
    p.mat = (m or p.mat).partition('#')[0]+'#ffffff'
    return p


def mix(a, b, t):
    a, b = (lin(q) if isinstance(q, str) else np.asarray(q) for q in (a, b))
    t = np.clip(np.asarray(t, float), 0, 1)[:, None]
    return a+(b-a)*t


def step(x, a, b):
    t = np.clip((np.asarray(x, float)-a)/(b-a), 0, 1)
    return t*t*(3-2*t)


def normals(p):
    """Smooth vertex normals of a part in its local space."""
    V, F = p.local, p.F
    a, b, c = V[F].transpose(1, 0, 2)
    n = np.cross(b-a, c-a)
    N = np.zeros_like(V)
    for i in range(3):
        np.add.at(N, F[:, i], n)
    return N/np.maximum(np.linalg.norm(N, axis=1), 1e-12)[:, None]


def scatter(p, gap, seed=1, keep=None):
    """Evenly spread points on a part, at least gap apart, with normals. gap may be a function of position."""
    g = np.random.default_rng(seed)
    a, b, c = p.local[p.F].transpose(1, 0, 2)
    ar = np.linalg.norm(np.cross(b-a, c-a), axis=1)
    lo = gap if np.isscalar(gap) else .5*float(np.min(gap(p.local)))
    n = int(min(24000, ar.sum()/2/(lo*lo)*7))
    t = g.choice(len(ar), n, p=ar/ar.sum())
    u, v = np.sqrt(g.random(n)), g.random(n)
    w = np.c_[1-u, u*(1-v), u*v]
    P = np.einsum('ij,ijk->ik', w, p.local[p.F[t]])
    N = np.einsum('ij,ijk->ik', w, normals(p)[p.F[t]])
    N /= np.maximum(np.linalg.norm(N, axis=1), 1e-9)[:, None]
    if keep is not None:
        k = keep(P, N)
        P, N = P[k], N[k]
    from scipy.spatial import cKDTree
    tree = cKDTree(P)
    G = np.full(len(P), gap) if np.isscalar(gap) else np.asarray(gap(P), float)
    dead, out = np.zeros(len(P), bool), []
    for i in range(len(P)):
        if not dead[i]:
            out.append(i)
            dead[tree.query_ball_point(P[i], G[i])] = True
    return P[out], N[out]


# ---- feathers
def feathers(P, D, N, L, W, C, m='cloth', lift=.12, curl=.15, seg=4, cup_=.12, tip=.35, two=False, ends=None, soft=60, notch=0.):
    """One mesh of feathers: roots P, directions D, facing N, with lengths, widths and linear colours.
    ends colours the tips. two adds a back face for wings and tails."""
    P, D, N = (np.atleast_2d(np.asarray(q, float)) for q in (P, D, N))
    k = len(P)
    L, W = np.broadcast_to(L, k).astype(float), np.broadcast_to(W, k).astype(float)
    C = np.broadcast_to(np.asarray(C, float), (k, 3))
    E = C if ends is None else np.broadcast_to(np.asarray(ends, float), (k, 3))
    D = D-N*np.einsum('ij,ij->i', D, N)[:, None]
    D /= np.maximum(np.linalg.norm(D, axis=1), 1e-9)[:, None]
    B = np.cross(N, D)
    t = np.linspace(0, 1, seg+1)
    prof = np.where(t < 1-tip, .55+.45*np.sin(np.minimum(t/(1-tip), 1)*math.pi/2), np.sqrt(np.maximum(1-((t-1+tip)/tip)**2, 0)))
    prof[-1] = .1
    V, K = [], []
    for i, u in enumerate(t):
        base = P+D*(L*u)[:, None]+N*(L*(lift*u-curl*u*u))[:, None]
        for s in (-1, 0, 1):
            V.append(base+B*(s*W/2*prof[i])[:, None]-N*(abs(s)*cup_*W*prof[i])[:, None]-D*(abs(s)*W*(.25+notch)*(u > .5))[:, None]*u)
            f = np.clip((u-.45)/.5, 0, 1)
            K.append((C+(E-C)*f)*(.82 if s == 0 else 1.))
    V, K = np.stack(V, 1), np.stack(K, 1)
    q = []
    for i in range(seg):
        for j in range(2):
            a = i*3+j
            q += [(a, a+3, a+4), (a, a+4, a+1)]
    q = np.array(q)
    if two:
        off = 3*(seg+1)
        V = np.concatenate([V, V-N[:, None]*(W*.035)[:, None, None]], 1)
        K = np.concatenate([K, K*.72], 1)
        q = np.vstack([q, q[:, ::-1]+off])
    n = V.shape[1]
    F = (q[None]+np.arange(k)[:, None, None]*n).reshape(-1, 3)
    a, b, c = V.reshape(-1, 3)[F[:1]].transpose(1, 0, 2)
    if (np.cross(b-a, c-a) @ N[0])[0] < 0:
        F = F[:, ::-1]
    return emit(V.reshape(-1, 3), F, m+'#ffffff', soft=soft, tint=np.clip(K.reshape(-1, 3), 0, 1))


def eye(p, n, r, iris='#6a4a1c', pupil=.52, lid=None, slit=1.):
    """Eyeball at p looking along n, with iris, pupil, a wet highlight and an optional lid ring."""
    n = np.asarray(n, float)/np.linalg.norm(n)
    az, el = math.degrees(math.atan2(n[1], n[0])), math.degrees(math.asin(n[2]))
    with at(*p, rot=(0, -el, az)):
        # rings follow the look axis, so the pupil and iris have clean rims
        n, k = 20, .93
        th = np.r_[0, np.arcsin(pupil)*.6 if pupil else .001, *([np.arcsin(pupil)]*2 if pupil else [.002]*2), np.arcsin(k)*.8, *[np.arcsin(k)]*2, 1.6, 2.3, math.pi]
        wt = lin('#08080a')
        c = [wt, wt, wt, lin(iris)*.75, np.minimum(lin(iris)*1.25, 1), lin(iris)*.55, lin(iris)*.12, lin(iris)*.12, lin(iris)*.1, lin(iris)*.1]
        a = np.arange(n)*TAU/n
        V = np.array([(math.cos(t)*r, math.sin(t)*r*math.cos(b)*slit, math.sin(t)*r*math.sin(b)) for t in th for b in a])
        F = [f for q in range(len(th)-1) for g in range(n) for u in [(q*n+g, q*n+(g+1) % n)] for f in ((u[0], u[1]+n, u[1]), (u[0], u[0]+n, u[1]+n))]
        F = np.array(F)
        x, y, z = V[F].transpose(1, 0, 2)
        F = F[:, ::-1] if np.einsum('ij,ij->i', x, np.cross(y, z)).sum() < 0 else F
        emit(V, F, 'gloss#ffffff', soft=80, tint=np.repeat(np.array(c), n, 0))
        if lid:
            torus(r*.96, r*.2, (r*.12, 0, 0), lid, axis='x', seg=22, seg2=8)




def body(st, L, n=36, seg=40, m='skin', tint=None, e=None, at_=(0, 0, 0)):
    """Smooth creature body along Y. st lists (t, half width, up, down, z) stations; e(t) squares sections.
    Returns a function (t, angle in degrees) -> point on the skin; 0 is +X and 90 is up."""
    st = np.asarray(st, float)
    from scipy.interpolate import PchipInterpolator
    f = PchipInterpolator(st[:, 0], st[:, 1:])

    def at_pt(t, deg):
        w, u, d, z = f(t)
        c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
        return np.array([w*c, (t-.5)*L, z+(u if s > 0 else d)*s])
    ts = .5-.5*np.cos(np.linspace(0, math.pi, n))
    ts = .5*ts+.5*np.linspace(0, 1, n)
    a = np.arange(seg)*TAU/seg
    R = []
    for t in ts:
        w, u, d, z = f(t)
        R.append(np.c_[w*np.cos(a), np.full(seg, (t-.5)*L), z+np.where(np.sin(a) > 0, u, d)*np.sin(a)])
    p = loft(R, m, at_, soft=80)
    if tint:
        paint(p, tint)
    return at_pt


def fin(root, tip, t, m='skin', bow=0., n=7, k=14, tint=None, thick=.5):
    """Foil-section fin. root and tip are (lead point, trail point); bow curves its edges backward."""
    A, B, C, D = (np.asarray(q, float) for q in (*root, *tip))
    s = np.linspace(0, 1, n)
    x = (1-np.cos(np.linspace(0, math.pi, k//2+1)))/2
    y = 2.6*(.2969*np.sqrt(x)-.126*x-.3516*x**2+.2843*x**3-.1015*x**4)
    back = (B-A)/np.linalg.norm(B-A)
    nrm = np.cross(B-A, (C+D)/2-(A+B)/2)
    nrm /= np.linalg.norm(nrm)
    R = []
    for q in s:
        q2 = q
        a, b = A+(C-A)*q2+back*bow*math.sin(math.pi*q)*-.5, B+(D-B)*q2-back*bow*math.sin(math.pi*q)
        sh = 1-.75*max(0, (q-.8)/.2)**2
        mid = (a+b)/2
        a, b = mid+(a-mid)*sh, mid+(b-mid)*sh
        w = t*(1-(1-thick*.5)*q)*sh
        up = [a+(b-a)*xx+nrm*w*yy for xx, yy in zip(x, y)]
        dn = [a+(b-a)*xx-nrm*w*yy for xx, yy in zip(x, y)]
        R.append(up+dn[-2:0:-1])
    p = loft(R, m, soft=65)
    if tint:
        paint(p, tint)
    return p


# ---- rock and masonry
STONE = ('#8d8a83', '#827e77', '#979288', '#7b7872', '#8f877a')


def sl(k=0):
    return 'stone'+pick(*STONE)


def masonry(w, h, t=.4, rows=6, skip=None, z=0., cell=.17, mortar='stone#56534e', n=4, m=None):
    """Coursed wall of hewn blocks of uneven length, flush at the tile edges, round a mortar core."""
    rh = h/rows
    for r in range(rows):
        cut = [-w/2]
        base = w/n
        for i in range(1, n+(r % 2)):
            cut.append(-w/2+(i-(.5 if r % 2 else 0))*base+rand(-.16, .16)*base)
        cut.append(w/2)
        for a, b in zip(cut, cut[1:]):
            c = (a+b)/2
            if skip and skip(c, z+rh*(r+.5), a, b):
                continue
            box(b-a, t-.07, rh, (c, 0, z+rh*r), mortar, b=0)
            block(b-a-.018, t+rand(-.012, .03), rh-.018, (c, 0, z+rh*r+.009), m or sl(), cell=cell, r=.018, rough=.007, chips=3)


def cracks(p0, d, L, m='stone#3a3733', w=.004, n=7, up=(0, 0, 1)):
    """A thin wandering crack laid on a surface."""
    P = [np.asarray(p0, float)]
    d, up = np.asarray(d, float), np.asarray(up, float)
    s = np.cross(d, up)
    for i in range(n):
        P.append(P[-1]+(d+s*rand(-.8, .8))*L/n)
    tube(P, [w*.4, w, w*.7, .0004], m, 5, 0, flat=.5)


def moss_on(pts, r, tint=('#44591f', '#8a9c3c')):
    for p in pts:
        blob(r*rand(.6, 1.2), p, 'leaf', (1.3, .8, .3), n=.2, freq=5, sub=2, tint=tint)


# ---- small things, kept light because there are many of them
def dot(r, at_=(0, 0, 0), m='brass', s=(1, 1, 1), sub=1, rot=(0, 0, 0), tint=None):
    """Bead, berry, bubble or stud: a small smooth ball of 80 triangles."""
    V, F = ico(sub)
    return emit(V*r*np.asarray(s, float), F, m, at_, rot, soft=80, tint=tint)


def skull(at_, r, rot=(0, 0, 0), res=34, teeth=True, jaw=False, c='#ded3b8', m='bone~.35'):
    """Human skull of radius r facing -Y, with stained hollows."""
    with at(*at_, rot=rot, s=r):
        P = [((0, .2, .27), None, (.76, .96, .76), 0, c), ((0, -.42, -.36), None, (.4, .36, .3), 0, c), ((-.62, -.16, -.02), (-.36, -.68, -.12), .075, .13, c), ((.62, -.16, -.02), (.36, -.68, -.12), .075, .13, c),
             ((-.44, -.62, .37), (.44, -.62, .37), .12, .12, c), ((0, -.76, .22), (0, -.85, .03), .085, .065, c), ((-.5, -.5, .34), (-.56, -.56, .02), .09, .08, c), ((.5, -.5, .34), (.56, -.56, .02), .09, .08, c)]
        if jaw:
            P += [((s*.52, -.02, -.3), (s*.45, -.2, -.86), .11, .11, c) for s in sides()]+[((s*.45, -.2, -.88), (0, -.7, -1.0), .11, .14, c) for s in sides()]
        H = [((s*.29, -.86, .13), (.2, .4, .18)) for s in sides()]+[((s*.06, -.9, -.17), (.075, .26, .15)) for s in sides()]
        T = [((s*.88, -.3, .2), (.2, .34, .26)) for s in sides()]
        sdf(P, .075, res, m, cuts=[(a, None, b) for a, b in H+T])
        p = S.parts[-1]
        V = p.local
        q = (V-np.array(at_))/r if np.allclose(rot, 0) and np.abs(V).max() < r*.5 else V
        d = np.min([np.linalg.norm((q-np.array(a))/np.array(b), axis=1) for a, b in H], axis=0)
        k = 1-step(d, .9, 1.12)
        crown = step(q[:, 2], -.6, .5)
        paint(p, lambda _: mix('#a8946a', c, .35+.65*crown)*(1+.09*waves(q, 5, 3))[:, None]*(1-.9*k)[:, None])
        tube([(.03*math.sin(t*23), .2+.88*math.sin(t)*.9, .27+.765*math.cos(t)) for t in np.linspace(-.35, 1.25, 26)], .008, 'bone~.35#8f7f5c', 4, 0, flat=.5)
        for i in range(8 if teeth else 0):
            u = i-3.5
            for z in ((-.64,) if not jaw else (-.67, -.86)):
                box(.088, .09, .17, (u*.093, -.72+u*u*.017, z), 'gloss#e8dcb8', (0, 0, u*8), b=.028, c=True)


def moss(r, p, s=(1, 1, .22), sub=2):
    """Shared draped moss in darker greens that sit on grey stone."""
    return shapes.moss(r*1.25, p, s, tint=('#2c3c12', '#6f8434'))


def rayfin(fn, nu, nv, rays, lo, hi, m='gloss', depth=.003, t=.002, edge=None):
    """Soft fin stretched over rays. fn(u, v) -> xyz with u along the rays from the body and v across them."""
    p = sheet(fn, nu, nv, m, t, soft=70)
    k = np.array([[u, v] for v in np.linspace(0, 1, nv+1) for u in np.linspace(0, 1, nu+1)])
    k = np.vstack([k, k]) if t else k
    r = .5+.5*np.cos(k[:, 1]*rays*TAU)
    N = normals(p)
    p.V = p.V+(N*((r-.5)*depth*(1-.5*k[:, 0])*np.where(np.arange(len(k)) < len(k)/(2 if t else 1), 1, -1))[:, None]) @ S.stack[-1][:3, :3].T
    c = mix(lo, hi, .25+.75*k[:, 0])*(.72+.4*r)[:, None]
    if edge:
        c = c+(lin(edge)-c)*step(k[:, 0], .8, .98)[:, None]
    return paint(p, lambda V: c)


def bend(p, fn):
    """Reshape a finished part: fn takes and returns points in the space of the enclosing at()."""
    M = S.stack[-1]
    p.V = np.asarray(fn((p.V-M[:3, 3]) @ np.linalg.inv(M[:3, :3]).T), float) @ M[:3, :3].T+M[:3, 3]
    return p


def on(f, u, v, out=0.):
    """Point on a surface f(u, v), its outward normal, and the turn that lays a part's -Y front along that normal."""
    p, e = np.asarray(f(u, v), float), 1e-3
    n = np.cross(np.asarray(f(u+e, v), float)-p, np.asarray(f(u, v+e), float)-p)
    n /= np.linalg.norm(n)
    return p+n*out, n, (math.degrees(math.asin(np.clip(-n[2], -1, 1)))*1., 0, math.degrees(math.atan2(n[0], -n[1])))


def buckle(w, h, at_=(0, 0, 0), m='brass', rot=(0, 0, 0), r=.002):
    """Strap buckle with a tongue, facing -Y."""
    with at(*at_, rot=rot):
        q = rrect(w, h, min(w, h)*.2, 3)
        tube(np.c_[q[:, 0], np.zeros(len(q)), q[:, 1]], r, m, 8, 0, True)
        rod((-w/2, -r*.3, 0), (w/2, -r*1.4, 0), r*.7, m, seg=8)


def text(s, h, at_=(0, 0, 0), m='white', rot=(0, 0, 0), t=None, w=None):
    """Raised lettering like the shared text(), with each stroke swept in one mitred, chamfered piece."""
    t, w, k = t or h*.12, w or h*.15, h/6
    adv = {'I': 2.6, ' ': 3., '1': 4., '!': 2.6, 'M': 6.2, 'W': 6.2}
    x = -sum(adv.get(c, 5.6) for c in s)*k/2
    b = min(t*.35, w*.18)
    sec = [(-w/2, t/2), (-w/2, -t/2+b), (-w/2+b, -t/2), (w/2-b, -t/2), (w/2, -t/2+b), (w/2, t/2)]
    V, F = [], []
    for c in s:
        a = adv.get(c, 5.6)*k
        for j, st in enumerate(GLYPH.get(c, '').split()):
            p = np.array([(int(st[i])*k+x+(a-4*k)/2, int(st[i+1])*k) for i in range(0, len(st)-1, 2)], float)
            if len(p) < 2:
                continue
            shut = len(p) > 3 and np.allclose(p[0], p[-1])
            if shut:
                p = p[:-1]
            else:  # square ends, with a ring close by so that buried ends shade only themselves
                u, v = p[1]-p[0], p[-1]-p[-2]
                lu, lv = np.linalg.norm(u), np.linalg.norm(v)
                p = np.vstack([p[0]-u/lu*w*.45, p[0]+u/lu*min(w*.62, lu*.4), p[1:-1], p[-1]-v/lv*min(w*.62, lv*.4), p[-1]+v/lv*w*.45])
            n, n0 = len(p), len(V)
            for i in range(n):
                q0 = p[i]-p[i-1] if i or shut else p[1]-p[0]
                q1 = p[(i+1) % n]-p[i] if i < n-1 or shut else q0
                q0, q1 = q0/np.linalg.norm(q0), q1/np.linalg.norm(q1)
                nn = np.array([-q0[1]-q1[1], q0[0]+q1[0]])
                nn = nn/max(np.linalg.norm(nn), 1e-6)
                mi = min(1/max(nn @ [-q0[1], q0[0]], .3), 1.6)
                V += [(p[i][0]+nn[0]*o*mi, d-j*b*.12, p[i][1]+nn[1]*o*mi) for o, d in sec]
            for i in range(n if shut else n-1):
                A, B = n0+i*6, n0+(i+1) % n*6
                F += [f for e in range(5) for f in ((A+e, B+e, B+e+1), (A+e, B+e+1, A+e+1))]
            if not shut:
                F += [f for e in range(1, 5) for f in ((n0, n0+e, n0+e+1), (n0+(n-1)*6, n0+(n-1)*6+e+1, n0+(n-1)*6+e))]
        x += a
    if not F:
        return None
    V, F = np.array(V), np.array(F)
    q = F[4]
    if np.cross(V[q[1]]-V[q[0]], V[q[2]]-V[q[0]])[1] > 0:
        F = F[:, ::-1]
    return emit(V, F, m, at_, rot, soft=25)
