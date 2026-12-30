"""Finer building blocks for batch 7: soft-edged boxes, worn surfaces, fasteners, hoses, eyes and lettering."""
from families import *  # noqa: F401,F403
from forge import S

FACE = {'z': (0, 0, 0), '-z': (180, 0, 0), '-y': (90, 0, 0), 'y': (-90, 0, 0), 'x': (0, 90, 0), '-x': (0, -90, 0)}


def thrift(k):
    """Ask a builder's round parts and skins for fewer triangles."""
    S.lean *= k


def few(n, lo=2, r=None):
    """Fewer steps when the model has to save triangles, or when the feature of size r is tiny on screen."""
    k = S.lean**-.5
    if r is not None and S.size:
        k *= min(1, (seen(r)*S.lean/.006)**.5)
    return max(lo, int(round(n*k)))


# ---- working on parts already made ---------------------------------------------------------------
def dense(p, edge):
    """Split every edge longer than edge until none is left, keeping the surface."""
    for _ in range(8):
        V, F = p.local, p.F
        e = np.sort(np.stack([F, np.roll(F, -1, 1)], -1).reshape(-1, 2), 1)
        L = np.linalg.norm(V[e[:, 0]]-V[e[:, 1]], axis=1)
        if not (L > edge).any():
            break
        u, inv = np.unique(e, axis=0, return_inverse=True)
        cut = np.linalg.norm(V[u[:, 0]]-V[u[:, 1]], axis=1) > edge
        new = np.where(cut, len(V)+np.cumsum(cut)-1, -1)
        mid = u[cut]
        half = lambda A: np.vstack([A, (A[mid[:, 0]]+A[mid[:, 1]])/2])
        M = new[inv.reshape(-1)].reshape(-1, 3)
        out = []
        for (a, b, c), (x, y, z) in zip(F.tolist(), M.tolist()):
            k = (x >= 0)+(y >= 0)+(z >= 0)
            if k == 0:
                out.append((a, b, c))
            elif k == 3:
                out += [(a, x, z), (x, b, y), (z, y, c), (x, y, z)]
            else:
                for _r in range(3):
                    if (k == 1 and x >= 0) or (k == 2 and z < 0):
                        break
                    a, b, c, x, y, z = b, c, a, y, z, x
                out += [(a, x, c), (x, b, c)] if k == 1 else [(x, b, y), (a, x, y), (a, y, c)]
        if isinstance(p.tint, np.ndarray):
            p.tint = half(p.tint)
        p.local, p.V, p.F = half(V), half(p.V), np.array(out)
    return p


def noise3(P, freq, seed):
    return np.stack([waves(P, freq, seed+k) for k in range(3)], 1)


def rough(p, amp, freq=6., edge=None, seed=None, only=None):
    """Push a surface about by smooth noise. freq is in waves per metre-ish; only masks by local position."""
    if edge:
        dense(p, edge)
    k = S.count*13+3 if seed is None else seed
    d = noise3(p.local, freq, k)*amp
    if only:
        d *= only(p.local)[:, None]
    return move(p, d)


def move(p, d):
    """Shift the vertices of a part by d in its own frame."""
    A = np.c_[p.local, np.ones(len(p.V))]
    M = np.linalg.lstsq(A, p.V, rcond=None)[0] if np.linalg.matrix_rank(p.local-p.local.mean(0), 1e-7) == 3 else None
    if M is None:
        M = np.vstack([S.stack[-1][:3, :3].T, [0, 0, 0]])
    p.V = p.V+d @ M[:3]
    p.local = p.local+d
    return p


def swell(p, fn):
    """Move each vertex along its smooth normal by fn(local positions)."""
    V, F = p.local, p.F
    _, vid = np.unique(np.round(V, 6), axis=0, return_inverse=True)
    vid = vid.reshape(-1)
    a, b, c = V[F].transpose(1, 0, 2)
    fn_ = np.cross(b-a, c-a)
    N = np.zeros((vid.max()+1, 3))
    for k in range(3):
        np.add.at(N, vid[F[:, k]], fn_)
    N /= np.maximum(np.linalg.norm(N, axis=1), 1e-12)[:, None]
    return move(p, N[vid]*fn(V)[:, None])


def hue(p, fn):
    """Multiply the vertex colour by fn(local positions): one value, or a linear RGB row, per vertex."""
    k = np.asarray(fn(p.local), float)
    k = k[:, None] if k.ndim == 1 else k
    base = p.tint if isinstance(p.tint, np.ndarray) else np.ones((len(p.V), 3))
    p.tint = np.clip(base*k, 0, 1)
    return p


def worn(p, dark=.35, freq=4., edge=None, foot=0., seed=None):
    """Uneven tone: blotches, and grime rising foot metres from the lowest point."""
    if edge:
        dense(p, edge)
    k = S.count*7+1 if seed is None else seed

    def f(V):
        t = 1-dark*np.clip(.5+.5*waves(V, freq, k), 0, 1)
        if foot:
            z = p.V[:, 2]-p.V[:, 2].min()
            t *= 1-.45*np.exp(-z/foot)
        return t
    return hue(p, f)


def mix(c0, c1, t):
    """Linear RGB rows between two hex colours."""
    a, b = lin(c0), lin(c1)
    return a+(b-a)*np.clip(t, 0, 1)[:, None]


def paint(p, *layers, base='#ffffff'):
    """Colour a part from (hex, weight function of local positions) layers, painted in order."""
    C = np.tile(lin(base), (len(p.V), 1))
    for h, f in layers:
        w = np.clip(f(p.local), 0, 1)[:, None]
        C = C+(lin(h)-C)*w
    p.tint = C
    if '#' not in p.mat:
        p.mat += '#ffffff'
    return p


def step(x, a, b):
    t = np.clip((x-a)/(b-a), 0, 1)
    return t*t*(3-2*t)


# ---- solids -------------------------------------------------------------------------------------
def rbox(sx, sy, sz, at_=(0, 0, 0), m='paint', rot=(0, 0, 0), r=None, n=3, c=False, nd=(1, 1, 1), puff=0., taper=1, grain=None, tint=None):
    """Box with rounded edges of radius r in n steps. nd splits the flats; puff bulges them like a cushion."""
    h = np.array([sx, sy, sz])/2
    r = min(.12*min(sx, sy, sz), .03) if r is None else min(r, .499*min(sx, sy, sz))
    nd = (nd,)*3 if np.isscalar(nd) else nd
    n, nd = few(n, 1, r), [k if k < 3 else few(k) for k in nd]
    arc_ = r*np.tan(np.linspace(0, math.pi/4, n+1))
    T = []
    for a in range(3):
        k = h[a]-r
        T.append(np.r_[-k-arc_[::-1], np.linspace(-k, k, nd[a]+1)[1:-1], k+arc_] if k > 1e-6 else np.r_[-arc_[::-1], arc_[1:]])
    V, F, s = [], [], 0
    for a in range(3):
        o, q = (a+1) % 3, (a+2) % 3
        U, W = np.meshgrid(T[o], T[q], indexing='ij')
        nu, nw = U.shape
        i, j = np.meshgrid(np.arange(nu-1), np.arange(nw-1), indexing='ij')
        A = (i*nw+j).ravel()
        quad = np.c_[A, A+nw, A+nw+1, A+nw+1, A+1, A].reshape(-1, 3)
        for g in (-1, 1):
            P = np.zeros((nu*nw, 3))
            P[:, o], P[:, q], P[:, a] = U.ravel(), W.ravel(), g*h[a]
            V.append(P)
            F.append((quad if g > 0 else quad[:, ::-1])+s)
            s += len(P)
    V, F = np.vstack(V), np.vstack(F)
    core = np.clip(V, -(h-r), h-r)
    d = V-core
    V = core+r*d/np.maximum(np.linalg.norm(d, axis=1), 1e-12)[:, None]
    if puff:
        k = np.clip(V/h, -1, 1)
        w = np.sqrt(np.clip(1-k**4, 0, 1))
        V = V+np.c_[k[:, 0]*w[:, 1]*w[:, 2], k[:, 1]*w[:, 0]*w[:, 2], k[:, 2]*w[:, 0]*w[:, 1]]*puff
    tx, ty = (taper, taper) if np.isscalar(taper) else taper
    k = V[:, 2]/sz+.5
    V[:, 0] *= 1+(tx-1)*k
    V[:, 1] *= 1+(ty-1)*k
    if not c:
        V[:, 2] += sz/2
    key = np.round(V/max(sx, sy, sz), 6)
    _, first, inv = np.unique(key, axis=0, return_index=True, return_inverse=True)
    F = inv.reshape(-1)[F]
    F = F[(F[:, 0] != F[:, 1]) & (F[:, 1] != F[:, 2]) & (F[:, 0] != F[:, 2])]
    p = emit(V[first], F, m, at_, rot, grain, tint=tint)
    p.block = True
    return p


def frame_(a, b, up=(0, 0, 1)):
    """Matrix whose x axis runs from a to b with its origin in the middle, and the length."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = np.linalg.norm(b-a)
    x = (b-a)/L
    up = np.asarray(up, float) if abs(x @ np.asarray(up, float)) < .98 else np.array([0, 1., 0] if abs(x[1]) < .9 else [0, 0, 1.])
    y = np.cross(up, x)
    y /= np.linalg.norm(y)
    M = np.eye(4)
    M[:3, :3], M[:3, 3] = np.c_[x, y, np.cross(x, y)], (a+b)/2
    return M, L


@contextlib.contextmanager
def along(a, b, up=(0, 0, 1)):
    M, L = frame_(a, b, up)
    S.stack.append(S.stack[-1] @ M)
    try:
        yield L
    finally:
        S.stack.pop()


def log(a, b, w, t, m='oak', up=(0, 0, 1), wear=.05, r=None, tone=.3):
    """Hewn timber between two points: uneven faces, soft worn edges and its own tone."""
    with along(a, b, up) as L:
        q = min(w, t)
        p = rbox(L, w, t, m=m, c=True, r=q*.1 if r is None else r, n=2, nd=(max(2, min(14, int(L/q/1.2))), 2, 2), grain='x')
        rough(p, q*wear, 1.6/q)
        tone_ = 1-rand(0, tone)
        end = L/2
        return hue(p, lambda V: tone_*(1-.3*np.clip(.5+.5*waves(V, .9/q, S.count), 0, 1))*(1-.35*step(np.abs(V[:, 0]), end-q*.5, end)))


def board(sx, sy, sz, at_=(0, 0, 0), m='oak', rot=(0, 0, 0), wear=.12, tone=.35, c=False, warp=0.):
    """Sawn board with bowed faces, rounded arrises and its own tone; the long side carries the grain."""
    s = (sx, sy, sz)
    q, a = min(s), int(np.argmax(s))
    nd = [max(1, min(8, int(k/max(q*4, max(s)/8)))) for k in s]
    p = rbox(sx, sy, sz, at_, m, rot, r=q*.16, n=2, c=c, nd=nd, grain='xyz'[a])
    rough(p, q*wear, 5/max(s))
    if warp:
        th = int(np.argmin(s))
        d = np.zeros_like(p.local)
        d[:, th] = warp*((p.local[:, a]/s[a])*2-(0 if c or a != 2 else 1))**2*pick(-1, 1)
        move(p, d)
    k = 1-rand(0, tone)
    return hue(p, lambda V: k*(1-.25*np.clip(.5+.5*waves(V, 9/max(s), S.count), 0, 1)))


def deck(w, d, t, n, at_=(0, 0, 0), m='oak', gap=.008, along_='x', nails=None, tone=.35):
    """Boards side by side with uneven ends, and a pair of nails at both ends of each."""
    x, y, z = at_
    span = d if along_ == 'x' else w
    p = span/n
    for i in range(n):
        o = -span/2+p*(i+.5)
        L = (w if along_ == 'x' else d)*(1-rand(0, .025))
        T = t*(1-rand(0, .12))
        if along_ == 'x':
            board(L, p-gap, T, (x, y+o, z), m, tone=tone)
        else:
            board(p-gap, L, T, (x+o, y, z), m, tone=tone)
        for s in sides() if nails else ():
            for q in sides():
                u, v = s*(L/2-t*1.4), o+q*p*.27
                rivet(nails, (x+u, y+v, z+T-.001) if along_ == 'x' else (x+v, y+u, z+T-.001), 'z', 'blackiron')


def ashlar(sx, sy, sz, at_=(0, 0, 0), m='stone', rot=(0, 0, 0), c=False, chip=.12, cuts=5, edge=None, tone=.25, rgh=.02):
    """Dressed stone block with knocked corners and a pitted face."""
    q = min(sx, sy, sz)
    p = rbox(sx, sy, sz, (0, 0, 0), m, r=q*.07, n=1, c=True, nd=[max(1, min(7, int(k/q*2.5))) for k in (sx, sy, sz)])
    S.parts.pop()
    V = p.local.copy()
    h = np.array([sx, sy, sz])/2
    for _ in range(cuts):
        s = np.sign(S.rng.normal(size=3))
        n = s*S.rng.uniform(.25, 1, 3)
        if S.rng.random() < .5:
            n[S.rng.integers(3)] *= .1
        n /= np.linalg.norm(n)
        top = n @ (s*h)-q*S.rng.uniform(.25, 1)*chip
        k = V @ n-top
        V -= np.where(k > 0, k, 0)[:, None]*n
    V += noise3(V, 3/q, S.count*3)*q*rgh
    o = np.array(at_, float)+(0 if c else rotm(rot) @ [0, 0, sz/2])
    p = emit(V, p.F, m, o, rot, soft=35)
    k = 1-rand(0, tone)
    return hue(p, lambda V: k*(1-.2*np.clip(.5+.5*waves(V, 4/q, S.count), 0, 1)))


# ---- fasteners and fittings ----------------------------------------------------------------------
def rivet(r, at_, face='z', m='steel'):
    lathe([(r, 0), (r*.86, r*.42), (0, r*.7)], at_, m, 7, FACE[face], soft=80)


def rivets(a, b, n, r, face='-y', m='steel', kind=None):
    a, b = np.asarray(a, float), np.asarray(b, float)
    for t in np.linspace(0, 1, n):
        (kind or rivet)(r, tuple(a+(b-a)*t), face, m)


def bolt(r, at_, face='z', m='steel'):
    """Hex head on a washer."""
    with at(*at_, rot=FACE[face]):
        lathe([(r*1.45, 0), (r*1.45, r*.16), (0, r*.16)], m=m, seg=12)
        lathe([(r, r*.14), (r, r*.68), (r*.86, r*.82), (0, r*.82)], m=m, seg=6, rot=(0, 0, rand(0, 60)), soft=20)


def screw(r, at_, face='-y', m='steel'):
    with at(*at_, rot=FACE[face]):
        lathe([(r, 0), (r*.95, r*.3), (r*.6, r*.45), (0, r*.5)], m=m, seg=10)
        box(r*1.4, r*.22, r*.1, (0, 0, r*.44), 'black', (0, 0, rand(0, 180)), b=0)


def corners4(w, h):
    return [(x*w/2, z*h/2) for x in (-1, 1) for z in (-1, 1)]


@contextlib.contextmanager
def wall(at_=(0, 0, 0), face='-y', turn=0.):
    """Frame for a panel: x to the right, y up and z out of the wall, seen from outside."""
    R = {'-y': (90, 0, 0), 'y': (90, 0, 180), 'x': (90, 0, 90), '-x': (90, 0, -90), 'z': (0, 0, 0)}[face]
    with at(*at_, rot=R):
        with at(rot=(0, 0, turn)):
            yield


def plate(w, h, t, m, x=0., y=0., z=0., r=None, screws=0., sm='steel', b=None, kind=None):
    """Rounded cover plate inside a wall() frame."""
    r = min(w, h)*.12 if r is None else r
    p = extr(rrect(w, h, r, 5, x, y), t, (0, 0, z), m, 'xy', b=min(t*.35, .02) if b is None else b)
    if screws:
        for u, v in corners4(w-max(r, screws*2)*1.5, h-max(r, screws*2)*1.5):
            (kind or screw)(screws, (x+u, y+v, z+t-screws*.02), 'z', sm)
    return p


def vent(w, h, n, m='gunmetal', x=0., y=0., z=0., back='black', rim=None, d=None):
    """Louvred grille inside a wall() frame."""
    d = d or min(w, h)*.08
    rim = rim or min(w, h)*.08
    extr(rrect(w, h, rim, 4, x, y), d, (0, 0, z), m, 'xy', b=d*.25, holes=[rrect(w-2*rim, h-2*rim, rim*.4, 3, x, y)])
    box(w-1.8*rim, h-1.8*rim, d*.2, (x, y, z), back, b=0)
    p = (h-2*rim)/n
    for i in range(n):
        box(w-1.9*rim, p*.85, d*.16, (x, y-h/2+rim+p*(i+.5), z+d*.55), m, (38, 0, 0), c=True, b=d*.04)


def pull(w, r, at_, face='-y', m='chrome', out=None, turn=0):
    """Bow handle standing on two feet."""
    o = out or r*4.5
    with wall(at_, face, turn):
        tube([(-w/2, 0, 0), (-w/2, 0, o*.7), (-w/2+o*.3, 0, o), (w/2-o*.3, 0, o), (w/2, 0, o*.7), (w/2, 0, 0)], r, m, 10, 4)
        for s in sides():
            lathe([(r*1.9, 0), (r*1.8, r*.5), (r*1.1, r*.8), (0, r*.8)], (s*w/2, 0, 0), m, 14)


def hose(pts, r, m='rubber', ribs=0, ends='steel', seg=12, sm=6):
    """Bent hose with crimped couplings; ribs makes it corrugated."""
    P = spline(pts, sm)
    if ribs:
        d = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
        t = np.linspace(0, d[-1], ribs*4+1)
        P = np.stack([np.interp(t, d, P[:, i]) for i in range(3)], 1)
        tube(P, list(r*np.tile([.86, .96, 1.06, .96], ribs))+[r*.86], m, seg, 0, soft=75)
    else:
        tube(P, r, m, seg, 0)
    for a, b in ((P[0], P[1]), (P[-1], P[-2])) if ends else ():
        d = (b-a)/np.linalg.norm(b-a)
        for q0, q1, k in ((-.3, 1.7, 1.28), (.1, .5, 1.5), (.9, 1.3, 1.5)):
            rod(tuple(a+d*r*q0), tuple(a+d*r*q1), r*k, ends, seg=max(8, seg))


def ladder(a, b, w, n, r=.02, m='steel', out=(1, 0, 0), rung=None):
    """Two rails and n rungs from a to b, w wide along out."""
    a, b, o = (np.asarray(x, float) for x in (a, b, out))
    for s in sides():
        rod(tuple(a+o*s*w/2), tuple(b+o*s*w/2), r, m, seg=8)
    for t in (np.arange(n)+.5)/n:
        p = a+(b-a)*t
        rod(tuple(p-o*w/2), tuple(p+o*w/2), rung or r*.7, m, seg=7)


def stitch(pts, n, m='cloth#c8b48a', r=.0015, closed=False):
    """Thread dashes along a path."""
    P = np.asarray(pts, float)
    if closed:
        P = np.vstack([P, P[:1]])
    d = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    at_ = lambda t: np.array([np.interp(t, d, P[:, i]) for i in range(3)])
    for i in range(n):
        rod(tuple(at_(d[-1]*(i+.18)/n)), tuple(at_(d[-1]*(i+.82)/n)), r, m, seg=5)


def coil(R, r, n, at_=(0, 0, 0), m='steel', rot=(0, 0, 0), pitch=None, R2=None, seg=7, step_=14):
    """Helical spring, winding or lashing along z."""
    t = np.linspace(0, n*TAU, int(n*few(step_, 8, r))+1)
    seg = few(seg, 5, r)
    q = np.interp(t, [0, n*TAU], [R, R2 or R])
    return tube(np.c_[q*np.cos(t), q*np.sin(t), t/TAU*(pitch or r*2.05)], r, m, seg, 0, at_=at_, rot=rot, soft=75)


def lash(a, b, R, r=.012, m='rope'):
    """Rope wound tightly round a bar from a to b."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = np.linalg.norm(b-a)
    S.stack.append(S.stack[-1] @ frame_(a, b)[0] @ mat4((-L/2, 0, 0), (0, 90, 0)))
    try:
        return coil(R, r, L/(r*2.05), m=m, seg=6, step_=12)
    finally:
        S.stack.pop()


def cord(pts, r, m='rope', strands=3, turns=None, sm=6, closed=False):
    """Laid rope: strands twisted round each other along a path."""
    P = spline(pts, sm, closed)
    if closed:
        P = np.vstack([P, P[:1]])
    d = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    turns = turns or d[-1]/(r*7)
    n = int(max(8, turns*few(6, 4, r)))
    t = np.linspace(0, d[-1], n)
    P = np.stack([np.interp(t, d, P[:, i]) for i in range(3)], 1)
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
    for k in range(strands):
        a = np.linspace(0, turns*TAU, n)+k*TAU/strands
        tube(P+(np.cos(a)[:, None]*U+np.sin(a)[:, None]*W)*r*.5, r*.58, m, 5, 0, soft=80)


def link(a, b, size=.05, r=.008, m='iron', sag=0.):
    """Chain of oval links laid at right angles to one another."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    n = max(2, round(np.linalg.norm(b-a)/(size*1.35)))
    t = np.linspace(0, 1, n+1)
    P = a+(b-a)*t[:, None]-np.c_[t*0, t*0, sag*4*t*(1-t)]
    k = np.linspace(0, TAU, few(12, 8, r), endpoint=False)
    for i in range(n):
        with along(P[i], P[i+1], (0, 0, 1) if abs((b-a)[2]) < .9*np.linalg.norm(b-a) else (0, 1, 0)) as L:
            q = np.c_[np.sign(np.cos(k))*np.abs(np.cos(k))**.7*(L*.5+r*1.1), np.sin(k)*size*.36, k*0]
            tube(q if i % 2 else q[:, [0, 2, 1]], r, m, few(7, 5, r), 0, True, soft=80)


# ---- looks ---------------------------------------------------------------------------------------
def eyeball(r, at_, look, iris='#c8a020', pupil='round', sclera=None, lid=None, lm='scale', seg=20, ps=.42, gm='gem'):
    """Glossy eye turned towards look, with a ringed iris, a pupil, a glint and an optional lid rim."""
    d = np.asarray(look, float)/np.linalg.norm(look)
    M, _ = frame_(np.asarray(at_)-d, np.asarray(at_)+d)
    S.stack.append(S.stack[-1] @ M @ mat4(rot=(0, 90, 0)))
    try:
        a = np.radians([0, 4, 13, 18, 23, 30, 37, 42, 47, 55, 66, 85, 110, 150, 180])
        prof = [(r*math.sin(x), r*math.cos(x)) for x in a][::-1]
        p = lathe(prof, m=gm+'#ffffff', seg=seg, soft=80)
        g = np.arctan2(np.hypot(p.local[:, 0], p.local[:, 1]), p.local[:, 2])
        c0, c1 = lin(iris), lin(iris)*.35
        t = np.clip((g-.2)/.55, 0, 1)[:, None]
        C = np.where(t < .5, c0*.6+(c0*1.35-c0*.6)*t*2, c0*1.35+(c1-c0*1.35)*(t*2-1))
        C = np.where((g > .78)[:, None], lin(sclera) if sclera else c1*.5, C)
        if pupil == 'round':
            C = np.where((g < ps)[:, None], .004, C)
        p.tint = np.clip(C, 0, 1)
        if pupil == 'slit':
            ball(r, (0, 0, r*.17), 'gloss#050506', s=(.66, .15, .93), seg=14, rows=10)
        elif pupil == 'bar':
            ball(r, (0, 0, r*.17), 'gloss#050506', s=(.2, .6, .93), seg=14, rows=10)
        ball(r*.13, (r*.42, r*.3, r*.86), 'glow#ffffff', seg=8, rows=6)
        if lid:
            torus(r*.93, r*.24, (0, 0, r*.32), lm+lid if '#' not in lm else lm, seg=seg, seg2=8)
    finally:
        S.stack.pop()


@functools.lru_cache(None)
def _outline(s, bold, font):
    from PIL import Image, ImageDraw, ImageFont
    from scipy.ndimage import gaussian_filter
    from skimage.measure import approximate_polygon, find_contours
    f = ImageFont.load_default(220)
    w = int(f.getlength(s))+80
    im = Image.new('L', (w, 340), 0)
    ImageDraw.Draw(im).text((40, 250), s, fill=255, font=f, anchor='ls', stroke_width=int(bold), stroke_fill=255)
    a = gaussian_filter(np.asarray(im, float)/255, 1.2)
    cap = 220*.70+bold*2
    out = []
    for q in find_contours(a, .5):
        q = approximate_polygon(q, .75)[:-1]
        if len(q) > 2:
            out.append(np.c_[(q[:, 1]-w/2)/cap, (250+bold-q[:, 0])/cap])
    big = [q for q in out if area2(q)*area2(max(out, key=lambda z: abs(area2(z)))) > 0]
    small = [q for q in out if not any(q is b for b in big)]

    def inside(p, q):
        x, y = q.T
        x1, y1 = np.roll(q, -1, 0).T
        k = (y > p[1]) != (y1 > p[1])
        return np.sum(k & (p[0] < (x1-x)*(p[1]-y)/np.where(y1 == y, 1, y1-y)+x)) % 2 == 1
    return [(b, [h for h in small if inside(h[0], b)]) for b in big]


def sign(s, h, at_=(0, 0, 0), m='white', rot=(0, 0, 0), t=None, bold=9, arc_=None, b=None):
    """Real lettering facing -Y, centred on x with its foot at at_. arc_ bends the line round a radius."""
    t = t or h*.06
    with at(*at_, rot=rot):
        for o, holes in _outline(s, bold, 0):
            f = (lambda q: np.c_[(arc_+q[:, 1]*h)*np.sin(q[:, 0]*h/arc_), (arc_+q[:, 1]*h)*np.cos(q[:, 0]*h/arc_)-arc_]) if arc_ else (lambda q: q*h)
            extr(f(o), t, m=m, b=min(t*.2, h*.012) if b is None else b, holes=[f(q) for q in holes])


def scatter(n, R, size, m, z=0., r0=0., flat=.6, at_=(0, 0, 0), sub=2, ry=1.):
    """Loose stones on the ground, seated in it."""
    for i in range(n):
        a, r = rand(0, TAU), math.sqrt(rand((r0/R)**2, 1))*R
        k = size*rand(.4, 1.2)
        rock(k, k*rand(.7, 1.1), k*flat, (at_[0]+r*math.cos(a), at_[1]+r*ry*math.sin(a), at_[2]+z-k*flat*.2), m, (0, 0, rand(0, 360)), sub=sub)


def ground(R, h, m='sand', ry=1., n=.35, seg=56, rings=12, amp=.3, seed=5, f=2.):
    """Low mound with a ragged rim: a natural base for a plant or prop. Returns its height function."""
    g = lambda x, y: h*(1+amp*waves(np.array([[x/R*f, y/R*f, .3]]), 1., seed)[0])*(1-step(np.array([math.hypot(x/R, y/R/ry)]), .25, 1.)[0])
    V, F = [(0, 0, g(0, 0))], []
    for i in range(1, rings+1):
        for j in range(seg):
            a = j*TAU/seg
            k = i/rings*R*(1+.09*float(waves(np.array([[math.cos(a), math.sin(a), 0]]), 2.2, seed+9)[0])*(i/rings)**2)
            x, y = k*math.cos(a), k*math.sin(a)*ry
            V.append((x, y, g(x, y) if i < rings else -.002))
    F = [(0, 1+j, 1+(j+1) % seg) for j in range(seg)]
    for i in range(rings-1):
        for j in range(seg):
            a, b = 1+i*seg+j, 1+i*seg+(j+1) % seg
            F += [(a, a+seg, b+seg), (a, b+seg, b)]
    p = emit(V, F, m, soft=60)
    hue(p, lambda V: 1-.3*np.clip(.5+.5*waves(V, 5/R, seed+3), 0, 1))
    return g


def gem(r, at_, m='gem', rot=(0, 0, 0), s=(1, 1, 1), n=8, setting=None, claws=4):
    """Brilliant-cut stone with its table along +z, in an optional claw setting."""
    with at(*at_, rot=rot, s=s):
        a = np.arange(n)*TAU/n
        o = math.pi/n
        P = np.vstack([np.c_[.55*np.cos(a+o), .55*np.sin(a+o), np.full(n, .42)], np.c_[.86*np.cos(a), .86*np.sin(a), np.full(n, .24)],
                       np.c_[np.cos(a+o), np.sin(a+o), np.full(n, .04)], np.c_[np.cos(a+o), np.sin(a+o), np.full(n, -.04)], [[0, 0, -.6]]])*r
        hull(P, m)
        if setting:
            torus(r*1.03, r*.12, (0, 0, -r*.06), setting, seg=max(16, n*2), seg2=8)
            for i in ring(claws, r*1.0, 45):
                tube([(r*.08, 0, -r*.2), (r*.1, 0, r*.1), (-r*.14, 0, r*.32)], [r*.13, r*.12, r*.08], setting, 7, 4)


def candle(h, r, at_=(0, 0, 0), m='wax#e8dcc0', lit=True):
    """Burnt candle: slumped rim, runs of wax, wick and flame."""
    with at(*at_):
        p = lathe([(0, 0), (r*1.25, 0), (r*1.2, h*.05), (r*1.0, h*.12), (r, h*.92), (r*.93, h), (r*.75, h*.985), (r*.5, h*.95), (0, h*.94)], m=m, seg=few(16, 9, r), sm=2)
        rough(p, r*.07, 1.6/r)
        for i in range(6):
            a, l = i*TAU/6+rand(-.4, .4), h*rand(.25, .8)
            c, s = math.cos(a), math.sin(a)
            tube([(c*r*.9, s*r*.9, h*.99), (c*r*1.04, s*r*1.04, h*.95), (c*r*1.05, s*r*1.05, h-l*.6), (c*r*1.05, s*r*1.05, h-l)], [r*.1, r*.16, r*.13, r*.2], m, 5, 3)
        tube([(0, 0, h*.93), (0, 0, h+r*.4), (r*.12, 0, h+r*.75)], r*.07, 'black', 5, 3)
        if lit:
            lathe([(0, 0), (r*.22, r*.25), (r*.3, r*.7), (r*.2, r*1.4), (r*.07, r*2.1), (0, r*2.5)], (r*.08, 0, h+r*.45), 'glow#ffc04a*1.6', 10, sm=2)


def acanthus(L, w, at_=(0, 0, 0), rot=(0, 0, 0), m='gold', curl=.5, lobes=4, t=None, n=10):
    """Carved leaf along +x with lobed edges and a curling tip."""
    def f(u, v):
        half = w/2*(math.sin(math.pi*min(1, u*.92+.08))**.7)*(.72+.28*abs(math.sin(u*math.pi*lobes)))+1e-4
        y = (2*v-1)*half
        a = curl*2.6*u*u
        rib = .16*w*math.cos((2*v-1)*math.pi/2)*(1-u)+.05*w*math.cos((2*v-1)*math.pi*3)*(1-u)
        return L*(u-.18*curl*u**3), y, L*.32*math.sin(a*.9)*u+rib
    return sheet(f, few(n, 5, w), few(6, 4, w), m, t or w*.08, at_, rot)


def volute(R, r, at_=(0, 0, 0), rot=(0, 0, 0), m='gold', turns=1.6, tail=1.2, seg=9, flip=1):
    """Scroll in the XZ plane: a tail that winds into a boss."""
    t = np.linspace(0, 1, few(36, 18, R))
    a = t*turns*TAU
    k = R*(1-.8*t)
    P = np.c_[k*np.cos(a), a*0, k*np.sin(a)*flip]
    q = np.linspace(tail*R, 0, 8, endpoint=False)
    P = np.vstack([np.c_[R+.12*q**2/R, q*0, -q*flip], P])
    tube(P, list(np.r_[np.linspace(r*.3, r, 10), np.linspace(r, r*.6, len(P)-10)]), m, seg, 0, at_=at_, rot=rot, soft=75)
    ball(r*1.25, tuple(np.asarray(at_)+rotm(rot) @ P[-1]), m, seg=12, rows=8)


def quilt(fn, na, nb, depth, m='cloth', button='gold', res=8, br=None, mask=None):
    """Diamond-tufted padding over a surface fn(u, v) -> xyz, puffed along its normal, with buttons in the folds."""
    nu, nv = max(2, few(na*res)), max(2, few(nb*res))

    def n_(u, v):
        e = 1e-3
        a = np.subtract(fn(min(u+e, 1), v), fn(max(u-e, 0), v))
        b = np.subtract(fn(u, min(v+e, 1)), fn(u, max(v-e, 0)))
        n = np.cross(a, b)
        return n/max(np.linalg.norm(n), 1e-12)

    def f(u, v):
        a, b = u*na, v*nb
        h = (abs(math.sin(math.pi*(a+b)/1))*abs(math.sin(math.pi*(a-b)/1)))**.42
        return tuple(np.asarray(fn(u, v), float)+n_(u, v)*depth*h)
    sheet(f, nu, nv, m, 0)
    if button:
        r = br or depth*.32
        for i in range(int(na*2)+1):
            for j in range(int(nb*2)+1):
                u, v = i*.5/na, j*.5/nb
                if (i+j) % 2 == 0 and .03 < u < .97 and .03 < v < .97 and (not mask or mask(u, v)):
                    ball(r, tuple(np.asarray(fn(u, v), float)+n_(u, v)*depth*.12), button, seg=8, rows=6)


def skull(r, at_=(0, 0, 0), m='bone#e2d6bb', glow=None, jaw=True, res=42, rot=(0, 0, 0)):
    """Human skull facing -Y; r is about the half width of the cranium and at_ the middle of the head."""
    w = '#ffffff'
    with at(*at_, rot=rot, s=r):
        P = [((0, .2, .3), None, (.92, 1.12, .86), 0, w), ((0, -.35, .35), None, (.74, .72, .62), 0, w), ((0, -.62, -.42), None, (.42, .42, .34), 0, w)]
        C = []
        for s in sides():
            P += [((s*.62, -.62, -.18), (s*.86, .1, -.12), .15, .09, w), ((s*.42, -.86, -.22), (s*.62, -.62, -.2), .15, .17, w), ((s*.2, -.95, .3), (s*.62, -.72, .27), .11, .1, w), ((s*.62, .15, -.35), None, (.16, .2, .26), 0, w)]
            C += [((s*.36, -1.0, .04), None, (.25, .5, .21), 0, w), ((s*.09, -1.12, -.26), None, (.085, .3, .14), 0, w), ((s*.05, -1.12, -.13), None, (.06, .3, .1), 0, w), ((s*.92, -.28, -.05), None, (.17, .3, .2), 0, w)]
        P.append(((0, -.98, -.02), (0, -1.02, -.1), .09, .05, w))
        sdf(P, .09, res, m, cuts=C)
        k = S.parts[-1]
        rough(k, .012, 5)
        hue(k, lambda V: np.where(np.abs(waves(V, 3.1, 8)) < .02, .55, 1)*(1-.25*np.clip(.5+.5*waves(V, 2.5, 5), 0, 1)))
        ts = np.linspace(-1.15, 1.15, 12)
        for up in (1, 0) if jaw else (1,):
            for i, t in enumerate(ts):
                x, y = .37*math.sin(t), -.66-.33*math.cos(t)
                h = .15+.03*(abs(t) < .4 or .55 < abs(t) < .8)
                with at(x, y, -.64 if up else -.815, (0, 0, math.degrees(t))):
                    rbox(.078, .07, h, (0, 0, -h/2), m, r=.026, n=2, taper=1.15 if up else .85)
        if jaw:
            J = [((x, y, -1.03), (x2, y2, -1.03), .12, .12, w) for (x, y), (x2, y2) in zip([(.4*math.sin(t), -.62-.34*math.cos(t)) for t in ts[::3]], [(.4*math.sin(t), -.62-.34*math.cos(t)) for t in [*ts[3::3], ts[-1]]])]
            for s in sides():
                J += [((s*.38, -.72, -1.02), (s*.62, -.12, -.88), .13, .12, w), ((s*.62, -.12, -.88), (s*.7, -.02, -.32), .12, .075, w)]
            J.append(((0, -.98, -1.08), None, (.2, .12, .1), 0, w))
            sdf(J, .05, 28, m)
            rough(S.parts[-1], .01, 6)
        if glow:
            for s in sides():
                ball(.15, (s*.35, -.68, .04), glow, seg=16, rows=10)


def corner_top(V, F):
    """How far each vertex of a welded mesh faces up, 0..1."""
    a, b, c = V[F].transpose(1, 0, 2)
    n = np.cross(b-a, c-a)
    N = np.zeros_like(V)
    for k in range(3):
        np.add.at(N, F[:, k], n)
    return np.clip(N[:, 2]/np.maximum(np.linalg.norm(N, axis=1), 1e-12), 0, 1)


# ---- vehicles, wheels, bodies, grass --------------------------------------------------------------
def outward(p):
    """Turn a closed part right side out."""
    a, b, c = (p.V-p.V.mean(0))[p.F].transpose(1, 0, 2)
    if np.einsum('ij,ij->i', a, np.cross(b, c)).sum() < 0:
        p.F = p.F[:, ::-1].copy()
    return p


def body(keys, n, seg, m, pw=2.4, soft=70, x=0.):
    """Smooth hull along y from key sections (y, z, half width, height above z, depth below z[, x])."""
    K = np.array([(*k, 0.)[:6] for k in keys], float)
    d = np.r_[0, np.cumsum(np.linalg.norm(np.diff(K, axis=0), axis=1))]
    from scipy.interpolate import PchipInterpolator
    n, seg = few(n, 6), few(seg, 10)
    Q = PchipInterpolator(d, K)(np.linspace(0, d[-1], n))
    a = np.arange(seg)*TAU/seg
    c, s = np.cos(a), np.sin(a)
    X, Z = np.sign(c)*np.abs(c)**(2/pw), np.sign(s)*np.abs(s)**(2/pw)
    return outward(loft([np.c_[x+q[5]+q[2]*X, np.full(seg, q[0]), q[1]+np.where(Z > 0, q[3], q[4])*Z] for q in Q], m, soft=soft))


def blades(n, R, h, at_=(0, 0, 0), m='leaf#5f8f3a', w=.05, r0=0.):
    """Grass: n bent blades in one light mesh."""
    V, F = [], []
    for i in range(n):
        a, q, b = rand(0, TAU), math.sqrt(rand((r0/R)**2 if R else 0, 1))*R, rand(0, TAU)
        o, H = np.array([q*math.cos(a), q*math.sin(a), -.02*h]), h*rand(.55, 1.15)
        s, l = np.array([-math.sin(b), math.cos(b), 0])*H*w, np.array([math.cos(b), math.sin(b), 0])*H*rand(.15, .6)
        k = len(V)
        V += [o-s, o+s, o+l*.3+[0, 0, H*.6]-s*.7, o+l*.3+[0, 0, H*.6]+s*.7, o+l+[0, 0, H]]
        F += [(k, k+1, k+3), (k, k+3, k+2), (k+2, k+3, k+4)]
    p = emit(V, F, m, at_, soft=80)
    return hue(p, lambda V: .55+.45*np.clip(V[:, 2]/h, 0, 1))


def tyre(R, w, hub, m='rubber', tread=0, seg=40, groove=0, at_=(0, 0, 0), rot=(0, 0, 0), lite=False):
    """Tyre about z: bulged side walls, moulded ridge, shoulders and optional tread blocks."""
    h, t = w/2, R-hub
    side = [(hub, -h*.72), (hub+t*.12, -h*.86), (hub+t*.45, -h), (hub+t*.5, -h*1.03), (hub+t*.55, -h), (hub+t*.84, -h*.95), (R*.99, -h*.78)]
    if lite:
        side = [(hub, -h*.8), (hub+t*.45, -h), (hub+t*.84, -h*.95)]
    mid = []
    for i in range(groove):
        z = h*.78*((i+1)*2/(groove+1)-1)
        g = h*.05
        mid += [(R, z-g), (R*.965, z-g*.8), (R*.965, z+g*.8), (R, z+g)]
    prof = side+[(R, -h*.7)]+mid+[(R, h*.7)]+[(r, -z) for r, z in side[::-1]]
    seg = few(seg, 12)
    return lathe(prof+[(hub*.97, 0), prof[0]], at_, m, seg if not tread else max(seg, tread*2), rot, soft=40, **({'flute': (tread, .012)} if tread else {}))


def rim(r, w, n, m='gunmetal', nut='chrome', lip=None, dish=.25):
    """Spoked racing wheel about z facing +z."""
    lathe([(r*.9, -w*.5), (r*1.02, -w*.5), (r*1.02, w*.5), (r*.95, w*.5), (r*.9, w*.36), (r*.88, -w*.3)], m=m, seg=few(36, 16))
    if lip:
        torus(r*.985, r*.03, (0, 0, w*.5), lip, seg=few(36, 16), seg2=6)
    z = w*(.5-dish)
    lathe([(0, z-w*.15), (r*.9, -w*.42), (r*.9, -w*.38), (r*.3, z-w*.1)], m='black', seg=few(24, 12))
    for i in ring(n, 0):
        for s in (-1, 1):
            tube([(r*.16, s*r*.05, z), (r*.5, s*r*.07, z+w*.02), (r*.91, s*r*.17, w*.34)], [r*.07, r*.05, r*.06], m, 7, 3, flat=1.4)
    lathe([(r*.27, z-w*.12), (r*.27, z+w*.02), (r*.2, z+w*.06), (0, z+w*.06)], m=m, seg=20)
    cyl(r*.12, w*.12, (0, 0, z+w*.05), nut, seg=6)


def cartw(r, w, n=8, m='oak', hub='walnut'):
    """Wooden spoked wheel about x: felloes, iron tyre with nails, turned hub."""
    with at(rot=(0, 90, 0)):
        k = n//2 if n > 7 else n
        for i in range(k):
            a = np.linspace(i*TAU/k+.012, (i+1)*TAU/k-.012, few(8, 4))
            o = [(r*.955*math.cos(t), r*.955*math.sin(t)) for t in a]+[(r*.8*math.cos(t), r*.8*math.sin(t)) for t in a[::-1]]
            p = extr(o, w*.8, (0, 0, -w*.4), m, 'xy', b=w*.07)
            hue(p, lambda V, q=rand(.68, 1): V[:, 0]*0+q)
        lathe([(r*.95, -w*.45), (r, -w*.45), (r, w*.45), (r*.95, w*.45), (r*.95, -w*.45)], m='blackiron', seg=few(40, 18), soft=30)
        for i in ring(k*2, r*.875, 11):
            rivet(r*.022, (0, 0, w*.4), 'z', 'blackiron')
        for i in ring(n):
            tube([(r*.12, 0, 0), (r*.3, 0, 0), (r*.62, 0, 0), (r*.83, 0, 0)], [r*.052, r*.05, r*.036, r*.042], m, 8, 2)
        lathe([(0, -w*.95), (r*.1, -w*.95), (r*.125, -w*.7), (r*.18, -w*.35), (r*.18, w*.35), (r*.125, w*.7), (r*.1, w*.95), (0, w*.95)], m=hub, seg=few(20, 10), sm=1)
        for z in (-.62, .62):
            lathe([(r*.13, z*w-w*.09), (r*.155, z*w-w*.09), (r*.155, z*w+w*.09), (r*.13, z*w+w*.09)], m='blackiron', seg=few(20, 10))
        lathe([(0, w*.94), (r*.06, w*.94), (r*.05, w*1.1), (0, w*1.12)], m='blackiron', seg=10)


def timber(a, b, r, m='bark', tip=None, seg=14, rings=8, cut='pine', wob=.06):
    """Round log: slightly crooked, knotted, with pale sawn ends or a sharpened point."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    M, L = frame_(a, b, (0, 1, 0))
    S.stack.append(S.stack[-1] @ M @ mat4((-L/2, 0, 0), (0, 90, 0)))
    try:
        n, q = few(seg, 7, r), few(rings, 3)
        p = lathe([(r*1.04, 0)]+[(r*(1-.08*i/q), L*i/q) for i in range(1, q)]+[(r*.92, L)], m=m, seg=n)
        rough(p, r*wob, 1.3/r)
        hue(p, lambda V, k=rand(.7, 1): k*(1-.25*np.clip(waves(V, .8/r, 4), 0, 1)))
        lathe([(0, .0), (r*1.0, .0)][::-1] if False else [(0, -r*.02), (r*.99, -r*.02), (r*1.0, r*.06)], m=cut, seg=n)
        if tip:
            c = lathe([(r*.95, L-r*.03), (r*.55, L+tip*.45), (r*.1, L+tip*.97), (0, L+tip)], m=cut, seg=few(8, 6), soft=20)
            rough(c, r*.03, 2/r)
        else:
            lathe([(r*.92, L-r*.06), (r*.88, L+r*.02), (0, L+r*.02)], m=cut, seg=n)
    finally:
        S.stack.pop()


# ---- animals --------------------------------------------------------------------------------------
def facing(p):
    """Smooth unit normals of a part in its own frame."""
    V, F = p.local, p.F
    _, vid = np.unique(np.round(V, 6), axis=0, return_inverse=True)
    vid = vid.reshape(-1)
    a, b, c = V[F].transpose(1, 0, 2)
    f = np.cross(b-a, c-a)
    N = np.zeros((vid.max()+1, 3))
    for k in range(3):
        np.add.at(N, vid[F[:, k]], f)
    N /= np.maximum(np.linalg.norm(N, axis=1), 1e-12)[:, None]
    return N[vid]


def beast(prims, k, res, fn, m='scale#ffffff', cuts=(), bump=0., freq=30.):
    """One blended skin coloured by fn(positions, normals); returns its points for seating eyes."""
    V = sdf(prims, k, res, m, cuts=cuts)
    p = S.parts[-1]
    if bump:
        rough(p, bump, freq, seed=4)
    p.tint = np.clip(fn(p.local, facing(p)), 0, 1)
    return V


def lay(C, h, w):
    """Paint hex h over the rows C where w is 1."""
    return C+(lin(h)-C)*np.clip(w, 0, 1)[:, None]


def onpath(p, q):
    """For every vertex of a part, how far along the path q it lies, 0..1."""
    from scipy.spatial import cKDTree
    q = np.asarray(q, float)
    d = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]
    return d[cKDTree(q).query(p.local)[1]]/d[-1]


def finray(base, tip, m='leaf#ffffff', c0='#e07020', c1='#f8c080', n=14, nv=4, wave=0., t=0., notch=.06, rib=.0, x=0.):
    """Fin between a base line and a tip line, both (x, y, z) points, with rays, a ragged hem and a ripple."""
    B, T = spline(base, 8), spline(tip, 8)
    ip = lambda P, u: np.array([np.interp(u, np.linspace(0, 1, len(P)), P[:, i]) for i in range(3)])
    n, nv = few(n, 5), few(nv, 2)
    L = float(np.linalg.norm(T-B[np.linspace(0, len(B)-1, len(T)).round().astype(int)], axis=1).max())
    e = np.cross(ip(B, 1)-ip(B, 0), ip(T, .5)-ip(B, .5))
    e /= max(np.linalg.norm(e), 1e-9)

    def f(u, v):
        a, b = ip(B, u), ip(T, u)
        k = 1-notch*(int(round(u*n)) % 2)*v
        return a+(b-a)*v*k+e*(wave*math.sin(u*9+v*2)*v*L+rib*(1 if int(round(u*n)) % 2 else -1)*(1-.5*v)*L)
    p = sheet(f, n, nv, m, t)
    v = np.tile(np.repeat(np.linspace(0, 1, nv+1), n+1), 2 if t else 1)[:len(p.V)]
    r = np.tile(np.arange(n+1) % 2, (nv+1)*(2 if t else 1))[:len(p.V)]
    p.tint = mix(c0, c1, v)*(1-.22*r*(1-.4*v))[:, None]
    return p


def scute(L, w, h, at_, m='scale#3f5028', rot=(0, 0, 0)):
    """Keeled horny plate along y: domed sides, a sharp ridge that rises towards the back, a hooked end."""
    V, F, C = [], [], []
    ys, xs = np.linspace(0, 1, 6), (-1, -.62, -.2, 0, .2, .62, 1)
    for v in ys:
        k = math.sin(math.pi*min(1, .16+.8*v))**.5
        for u in xs:
            z = h*((1-abs(u)**1.6)*.42*k+max(0, 1-abs(u)*4)*(.12+.62*v**1.4)*(1-max(0, v-.86)*2.4))
            V.append((u*w/2*k, (v-.5)*L+.14*L*max(0, 1-abs(u)*4)*v**4, z))
            C.append(.62+.5*max(0, 1-abs(u)*3.5)+.12*v)
    n = len(xs)
    for i in range(5):
        for j in range(n-1):
            q = i*n+j
            F += [(q, q+1, q+n+1), (q, q+n+1, q+n)]
    return emit(V, F, m, at_, rot, soft=40, tint=np.array(C)[:, None]*np.ones(3))


def claw(at_, L, r, a, m='bone#4a4234', down=.5):
    """Curved nail pointing along the ground at angle a."""
    x, y, z = at_
    c, s = math.cos(a), math.sin(a)
    return tube([(x, y, z), (x+c*L*.5, y+s*L*.5, z+L*.12), (x+c*L, y+s*L, z-L*down)], [r, r*.75, r*.12], m, 7, 3)


def beads(R, z, r, n, m, per=3, squash=.95):
    """Piped shell border: one tube round a circle that swells n times."""
    k = {1: (1, .5), 3: (.55, 1, .92)}[per]
    N = n*len(k)
    a = np.arange(N)*TAU/N
    return tube(np.c_[R*np.cos(a), R*np.sin(a), np.full(N, z)], [r*k[i % len(k)] for i in range(N)], m, 6, 0, True, flat=squash)


def gaussian_filter1d_(x, s=.6):
    from scipy.ndimage import gaussian_filter1d
    return gaussian_filter1d(np.asarray(x, float), s, mode='nearest')
