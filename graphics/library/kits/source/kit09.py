"""Batch 9's own building blocks: soft edges, cushions, fixings, fur, faces, hands and figures."""
import families
import forge
from families import *  # noqa: F401,F403
from forge import S, inset, ico, waves, seen, refine

V3 = np.array
SK, HAIR = 'skin', 'hair'  # kinds for bare skin and for hair


# ---- outlines and turned shapes
def fil(P, r=.01, n=4, closed=False):
    """Round the corners of a polyline. r is one radius or one for each point."""
    P = np.asarray(P, float)
    R = np.broadcast_to(np.asarray(r, float), len(P))
    out = [] if closed else [P[:1]]
    t = np.linspace(0, 1, n+1)[:, None]
    for i in range(len(P)) if closed else range(1, len(P)-1):
        a, b, c = P[i-1], P[i], P[(i+1) % len(P)]
        la, lc = np.linalg.norm(a-b), np.linalg.norm(c-b)
        if min(la, lc) < 1e-9 or R[i] <= 0:
            out.append(P[i:i+1])
            continue
        p, q = b+(a-b)*min(R[i]/la, .48), b+(c-b)*min(R[i]/lc, .48)
        out.append((1-t)**2*p+2*t*(1-t)*b+t*t*q)
    if not closed:
        out.append(P[-1:])
    return np.vstack(out)


def turn(P, m='steel', at_=(0, 0, 0), r=.004, seg=0, rot=(0, 0, 0), axis='z', n=3, sm=0, **k):
    """Lathe with its corners rounded by r, using as many sides and steps as its size on screen deserves."""
    P = np.asarray(P, float)
    big, e = seen(np.max(P[:, 0])), seen(np.max(r))
    seg = max(seg if seg < 12 else 0, 2*int(4+16*big**.4)) if S.size else 14
    n = min(n, 0 if e < .0007 else 1 if e < .0025 else 2 if e < .02 else 3)
    if n == 1:  # one flat bevel
        q = [P[:1]]
        for x, y, z in zip(P, P[1:], P[2:]):
            lx, lz = np.linalg.norm(x-y), np.linalg.norm(z-y)
            q.append(np.array([y+(x-y)*min(r/max(lx, 1e-9), .45), y+(z-y)*min(r/max(lz, 1e-9), .45)]))
        P = np.vstack(q+[P[-1:]])
    elif n:
        P = fil(P, r, n)
    return lathe(P, at_, m, seg, rot, sm=max(sm, 1), axis=axis, **k)


def plate(P, d, m='steel', at_=(0, 0, 0), r=.01, plane='xz', b=None, rot=(0, 0, 0), holes=(), n=4, **k):
    """Extrusion of an outline with rounded corners."""
    return extr(fil(P, r, n, True), d, at_, m, plane, b, rot, holes, **k)


def rbox(sx, sy, sz, at_=(0, 0, 0), m='plastic', r=None, k=0, rot=(0, 0, 0), c=False, taper=1, tint=None):
    """Box with truly round edges. at_ is the middle of its base, or its centre with c=True."""
    h = V3([sx, sy, sz])/2
    r = min(h)*.4 if r is None else min(r, min(h)*.999)
    e = seen(r)
    k = k or (1 if e < .0035 else 2 if e < .02 else 3)
    g = np.tan(np.linspace(-math.pi/4, 0, k+1))
    u = np.r_[g, -g[::-1]]
    s = np.r_[-np.ones(k+1), np.ones(k+1)]
    n = len(u)
    V, F = [], []
    for a in range(3):
        for sg in (-1, 1):
            b, d = (a+1) % 3, (a+2) % 3
            P, Q = np.zeros((n*n, 3)), np.zeros((n*n, 3))
            P[:, a], P[:, b], P[:, d] = sg, np.repeat(u, n), np.tile(u, n)
            Q[:, a], Q[:, b], Q[:, d] = sg, np.repeat(s, n), np.tile(s, n)
            o = len(V)*n*n
            V.append(Q*(h-r)+P/np.linalg.norm(P, axis=1)[:, None]*r)
            i, j = (x.ravel() for x in np.meshgrid(np.arange(n-1), np.arange(n-1), indexing='ij'))
            A, B, C, D = o+i*n+j, o+(i+1)*n+j, o+(i+1)*n+j+1, o+i*n+j+1
            f = np.vstack([np.c_[A, B, C], np.c_[A, C, D]])
            F.append(f if sg > 0 else f[:, ::-1])
    V = np.vstack(V)
    V[:, :2] *= (1+(taper-1)*(V[:, 2:]/sz+.5))
    if not c:
        V[:, 2] += sz/2
    p = emit(V, np.vstack(F), m, at_, rot, soft=60, tint=tint)
    p.block = True
    return p


def normals(p):
    """Smooth normals of a part, one for each vertex, with coincident vertices sharing theirs."""
    _, inv = np.unique(np.round(p.V, 5), axis=0, return_inverse=True)
    inv = inv.reshape(-1)
    a, b, c = p.V[p.F].transpose(1, 0, 2)
    f = np.cross(b-a, c-a)
    N = np.stack([np.bincount(inv[p.F].ravel(), np.repeat(f[:, i], 3), inv.max()+1) for i in range(3)], 1)
    return (N/np.maximum(np.linalg.norm(N, axis=1), 1e-15)[:, None])[inv]


def bump(p, amp, freq=20., seed=None, fn=None):
    """Push a part's surface in and out by smooth noise, or by fn(points) in model space."""
    N = normals(p)
    k = fn(p.V) if fn else waves(p.V, freq, S.count if seed is None else seed)
    p.V = p.V+N*(amp*k)[:, None]
    return p


def paint(p, fn):
    """Colour a part by fn(points in its own frame) -> linear colour."""
    p.tint = np.clip(np.asarray(fn(p.local), float), 0, 1)
    p.mat = p.mat.partition('#')[0]+'#ffffff'
    return p


def mix(a, b, t):
    t = np.clip(np.asarray(t, float), 0, 1)[..., None]
    return np.asarray(a)*(1-t)+np.asarray(b)*t


def tone(m, k):
    """A colour spec such as 'cloth#808080' made k times lighter, or darker below 1."""
    a, _, h = m.partition('#')
    c = [int(h[i:i+2], 16) for i in (0, 2, 4)]
    return a+'#'+''.join(f'{int(min(255, max(0, x*k))):02x}' for x in c)


def last():
    return S.parts[-1]


# ---- soft goods
def cushion(w, d, h, at_=(0, 0, 0), m='cloth', rot=(0, 0, 0), piping=None, sag=.0, crease=.004, n=0, e=6, tuft=(), flat=.35):
    """Stuffed pad resting on its base, crowned on top, with an optional piped seam and buttoned dips."""
    n = n or (16 if seen(max(w, d)) > .15 else 12)
    q = np.sin(np.linspace(-1, 1, n+1)*math.pi/2)
    X, Y = np.meshgrid(q, q, indexing='ij')
    k = np.clip((1-np.abs(X)**e)*(1-np.abs(Y)**e), 0, 1)**.42
    r = 1-.05*(np.abs(X*Y))**3
    P = np.stack([X*w/2*r, Y*d/2*r, k], -1)
    wv = waves(np.c_[P[..., 0].ravel()/max(w, d)*2, P[..., 1].ravel()/max(w, d)*2, np.zeros(k.size)], 4.5, S.count+3).reshape(k.shape)
    top = h*flat+h*(1-flat)*k*(1-sag*np.exp(-3*(X**2+Y**2)))+crease*wv*k
    for x, y in tuft:
        top -= h*.3*np.exp(-(((P[..., 0]-x)**2+(P[..., 1]-y)**2)/(min(w, d)*.09)**2))
    bot = h*flat*(1-k)
    N = (n+1)**2
    V = np.vstack([np.dstack([P[..., :2], top]).reshape(-1, 3), np.dstack([P[..., :2], bot]).reshape(-1, 3)])
    i, j = (x.ravel() for x in np.meshgrid(np.arange(n), np.arange(n), indexing='ij'))
    A, B, C, D = i*(n+1)+j, (i+1)*(n+1)+j, (i+1)*(n+1)+j+1, i*(n+1)+j+1
    F = np.vstack([np.c_[A, B, C], np.c_[A, C, D]])
    p = emit(V, np.vstack([F, F[:, ::-1]+N]), m, at_, rot, soft=70)
    if piping:
        rim = np.vstack([P[:, 0], P[-1, 1:], P[-2::-1, -1], P[0, -2:0:-1]])
        rim[:, 2] = h*flat
        rim = rim[::2]
        tube(rim, min(h*.07, .007), piping, 6, 0, True, at_=at_, rot=rot)
    return p


def drape(fn, nu, nv, m='cloth', t=.006, amp=.006, freq=12, **k):
    """Cloth surface with soft irregular folds."""
    p = sheet(fn, nu, nv, m, t, **k)
    if t:  # both faces move together, so thin cloth never folds through itself
        h = len(p.V)//2
        N = normals(p)[:h]*(amp*waves(p.V[:h], freq, S.count))[:, None]
        p.V = p.V+np.vstack([N, N])
        return p
    return bump(p, amp, freq)


def ribbon(Q, t, a, b, m='cloth', axis='x', n=1, **k):
    """A strip that follows the flat path Q, t thick and reaching from a to b along an axis. Rolls and curls keep clean edges."""
    Q = np.asarray(Q, float)
    d = np.gradient(Q, axis=0)
    d /= np.linalg.norm(d, axis=1)[:, None]
    o = np.c_[-d[:, 1], d[:, 0]]*t/2
    L = np.vstack([Q-o, (Q+o)[::-1]])
    w, h = len(L), len(Q)
    X = np.linspace(a, b, n+1)
    V = np.array([(x, *q) if axis == 'x' else (q[0], x, q[1]) if axis == 'y' else (*q, x) for x in X for q in L])
    F = [f for j in range(n) for i in range(w) for i2 in ((i+1) % w,) for f in ((j*w+i, j*w+i2, (j+1)*w+i2), (j*w+i, (j+1)*w+i2, (j+1)*w+i))]
    for i in range(h-1):
        c = (i, w-1-i, w-2-i, i+1)
        F += [(c[0], c[1], c[2]), (c[0], c[2], c[3])]
        e = [q+n*w for q in c]
        F += [(e[0], e[2], e[1]), (e[0], e[3], e[2])]
    F = np.array(F)
    p, q, r = V[F].transpose(1, 0, 2)
    if np.einsum('ij,ij->i', p, np.cross(q, r)).sum() < 0:
        F = F[:, ::-1]
    return emit(V, F, m, soft=50, **k)


def stitch(pts, m='cloth#e8e0d0', L=.012, r=.0012, gap=.6, sm=4):
    """Row of thread stitches along a path."""
    P = spline(pts, sm) if sm else np.asarray(pts, float)
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    at_s = lambda t: V3([np.interp(t, s, P[:, i]) for i in range(3)])
    n = max(1, int(s[-1]/(L*(1+gap))))
    for i in range(n):
        a = (i+.5*gap/(1+gap))*s[-1]/n
        rod(at_s(a), at_s(a+L*s[-1]/n/(L*(1+gap))), r, m, seg=4)


def strap(pts, w, t, m='leather', up=(0, 0, 1), sm=5):
    """Flat band along a path, w across and t thick."""
    P = spline(pts, sm) if sm else np.asarray(pts, float)
    T = np.gradient(P, axis=0)
    T /= np.maximum(np.linalg.norm(T, axis=1), 1e-9)[:, None]
    U = np.broadcast_to(np.asarray(up, float), P.shape)
    side = np.cross(T, U)
    side /= np.maximum(np.linalg.norm(side, axis=1), 1e-9)[:, None]
    nn = np.cross(side, T)
    e = t*.3
    sec = ((-w/2, -t/2+e), (-w/2+e, -t/2), (w/2-e, -t/2), (w/2, -t/2+e), (w/2, t/2-e), (w/2-e, t/2), (-w/2+e, t/2), (-w/2, t/2-e))
    return loft([[p+s*a+q*b for a, b in sec] for p, s, q in zip(P, side, nn)], m, soft=40)


# ---- fixings and fittings. All face -Y at their origin unless turned.
def screw(x, y, z, r=.004, m='steel', rot=(0, 0, 0), hexa=False):
    with at(x, y, z, rot):
        if hexa:
            cyl(r*1.45, r*.3, (0, -r*.15, 0), m, axis='y', seg=14, b=r*.08)
            extr(circ(r*1.1, 6, start=rand(0, 60)), r*.8, (0, -r*.6, 0), m, b=r*.15)
        else:
            lathe([(0, r*.55), (r*.55, r*.48), (r*.9, r*.22), (r, 0), (0, 0)], (0, 0, 0), m, 12, (90, 0, 0))
            box(r*1.3, r*.12, r*.26, (0, -r*.52, 0), 'black', (0, rand(0, 180), 0), c=True, b=0)


def screws(pts, r=.004, m='steel', rot=(0, 0, 0), hexa=False):
    for p in pts:
        screw(*p, r, m, rot, hexa)


def corners4(w, h, x=0, y=0, z=0):
    return [(x+a*w/2, y, z+b*h/2) for a in (-1, 1) for b in (-1, 1)]


def grille(w, h, n, at_=(0, 0, 0), m='black', frame='gunmetal', rot=(0, 0, 0), f=None, back='black', tilt=28):
    """Framed louvres centred on at_."""
    f = f or min(w, h)*.07
    with at(*at_, rot=rot):
        box(w-f, f*.3, h-f, (0, f*.15, 0), back, c=True, b=0)
        plate([(-w/2, -h/2), (w/2, -h/2), (w/2, h/2), (-w/2, h/2)], f*.9, frame, (0, -f*.3, 0), r=f, b=f*.2,
              holes=[np.array(rrect(w-2*f, h-2*f, f*.5, 3))])
        for i in range(n):
            box(w-2*f, f*.8, (h-2*f)/n*.34, (0, -f*.25, -h/2+f+(h-2*f)*(i+.5)/n), m, (tilt, 0, 0), c=True, b=f*.06)


def mesh_grille(r, at_=(0, 0, 0), m='gunmetal', n=9, rot=(0, 0, 0), t=.0025, dome=.12):
    """Domed round wire grille facing -Y."""
    with at(*at_, rot=rot):
        z = lambda q: -dome*r*(1-(q/r)**2)
        for i in range(1, n+1):
            q = r*i/n
            torus(q, t, (0, z(q), 0), m, axis='y', seg=36, seg2=5)
        for a in range(8):
            c, s = math.cos(a*TAU/8), math.sin(a*TAU/8)
            tube([(q*c, z(q), q*s) for q in np.linspace(0, r, 5)], t, m, 5, 0)


def knob(r, h, at_=(0, 0, 0), m='black', mark='white', rot=(0, 0, 0), ribs=16, cap=None):
    """Fluted control knob on a surface facing -Y."""
    with at(*at_, rot=rot):
        lathe(fil([(0, 0), (r*1.15, 0), (r*1.15, h*.18), (r, h*.22), (r*.9, h), (0, h)], h*.1, 2), m=m, seg=ribs*2, rot=(90, 0, 0), flute=(ribs, .035))
        if cap:
            cyl(r*.66, h*.06, (0, -h*1.02, 0), cap, axis='y', seg=20)
        a = rand(-120, 120)
        box(r*.12, h*.1, r*.7, (0, -h*1.02, 0), mark, (0, a, 0), b=0)


def lamp(r, at_=(0, 0, 0), c='#ff3020', k=1.5, rim='steel', rot=(0, 0, 0)):
    """Indicator lamp with a bezel, facing -Y."""
    with at(*at_, rot=rot):
        turn([(r*.95, 0), (r*1.4, 0), (r*1.3, r*.45), (r, r*.5), (r*.95, 0)], rim, r=r*.1, seg=16, rot=(90, 0, 0), n=2)
        ball(r, (0, -r*.25, 0), f'glow{c}*{k}', s=(1, .6, 1), seg=12, rows=8)


def caster(r, at_=(0, 0, 0), side=1, m='chrome', tyre='rubber', brake=False, yaw=0, w=None):
    """Swivel castor whose stem comes down to at_, at twice its radius above the floor."""
    w = w or r*.5
    x, y, z = at_
    with at(x, y, z, (0, 0, yaw)):
        with at(0, r*.35, -r*1.15):
            turn([(r*.62, -w*.5), (r*.95, -w*.5), (r, -w*.3), (r, w*.3), (r*.95, w*.5), (r*.62, w*.5), (r*.62, -w*.5)], tyre, r=r*.05, seg=30, axis='x', n=2)
            turn([(0, -w*.42), (r*.3, -w*.55), (r*.32, -w*.3), (r*.62, -w*.34), (r*.62, w*.34), (r*.32, w*.3), (r*.3, w*.55), (0, w*.42)], 'plastic#8a9298', r=r*.03, seg=26, axis='x', n=2)
            cyl(r*.12, w*1.75, m='steel', axis='x', seg=12)
            for s in sides():
                plate([(-r*.24, -r*.2), (r*.24, -r*.2), (r*.18, r*.75), (-r*.55, r*1.12), (-r*.75, r*1.12), (-r*.4, r*.5)], w*.14, m, (s*w*.72, 0, 0), r=r*.12, plane='yz')
            if brake:
                beam((0, r*.3, r*1.0), (0, r*1.2, r*.72), w*1.3, r*.09, 'gloss#c8302a')
        cyl(w*.9, r*.14, (0, 0, -r*.08), m, seg=20)
        cyl(w*.62, r*.22, (0, 0, 0), m, seg=18)


def hose(pts, r, m='rubber', pitch=None, depth=.14, seg=12, sm=6):
    """Corrugated hose."""
    P = spline(pts, sm)
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    n = max(4, int(s[-1]/(pitch or r*.7)))*4
    t = np.linspace(0, s[-1], n+1)
    Q = np.stack([np.interp(t, s, P[:, i]) for i in range(3)], 1)
    return tube(Q, r*(1-depth*(np.arange(n+1) % 4 >= 2)), m, seg, 0, soft=40)


def spring(r, h, turns, w, at_=(0, 0, 0), m='steel', rot=(0, 0, 0), seg=6):
    t = np.linspace(0, 1, int(turns*14)+1)
    return tube(np.c_[r*np.cos(t*TAU*turns), r*np.sin(t*TAU*turns), h*t], w, m, seg, 0, at_=at_, rot=rot)


def twist(pts, r, m='rope', strands=3, pitch=6., sm=5, seg=6, closed=False):
    """Laid rope: strands wound round a path. pitch is the length of one turn in radii."""
    P = spline(pts, sm, closed)
    if closed:
        P = np.vstack([P, P[:1]])
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    turns = max(1, round(s[-1]/(pitch*r)))
    n = max(8, turns*(7 if S.lean < 2 else 5))
    strands, seg = (strands, seg) if S.lean < 2 else (2, 5)
    t = np.linspace(0, s[-1], n+1)
    Q = np.stack([np.interp(t, s, P[:, i]) for i in range(3)], 1)
    T = np.gradient(Q, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    u = np.cross(T[0], (0, 0, 1) if abs(T[0][2]) < .9 else (0, 1, 0))
    U = []
    for d in T:
        u = u-d*(u @ d)
        u /= np.linalg.norm(u)
        U.append(u)
    U = V3(U)
    W = np.cross(T, U)
    for k in range(strands):
        a = t/s[-1]*turns*TAU+k*TAU/strands
        tube(Q+r*.5*(np.cos(a)[:, None]*U+np.sin(a)[:, None]*W), r*.56, m, seg, 0)


def lines(w, n, dz, at_=(0, 0, 0), m='plastic#50565e', rot=(0, 0, 0), h=None, t=.0006, last_=.55, seed=0):
    """Rows of printed text shown as thin bars broken into words, facing -Y, starting at the top left."""
    g = np.random.default_rng(seed+n)
    h = h or dz*.42
    with at(*at_, rot=rot):
        for i in range(n):
            x, end = 0., w*(last_ if i == n-1 else g.uniform(.86, 1.))
            while x < end-h:
                q = min(g.uniform(2, 6)*h*.62, end-x)
                box(q, t, h, (x+q/2, 0, -i*dz-h), m, b=0)
                x += q+h*.55


def stars(w, h, d, m, n, seed=1):
    """Random points on a rectangle."""
    g = np.random.default_rng(seed)
    return g.uniform(-.5, .5, (n, 2))*[w, h]


def dial(r, at_=(0, 0, 0), rot=(0, 0, 0), face='gloss#f4f2ea', rim='chrome', ink='black', needle='gloss#d02a2a', n=10, a=None, glass=True):
    """Round gauge facing -Y."""
    with at(*at_, rot=rot):
        cyl(r*.96, r*.12, (0, r*.0, 0), face, axis='y', seg=32)
        turn([(r*.92, 0), (r*1.1, 0), (r*1.1, r*.2), (r*1.0, r*.28), (r*.92, r*.2), (r*.92, 0)], rim, r=r*.04, seg=36, rot=(90, 0, 0), n=2)
        for i in range(n+1):
            t = math.radians(225-270*i/n)
            box(r*.035, r*.02, r*(.17 if i % 2 == 0 else .1), (r*.76*math.cos(t), -r*.065, r*.76*math.sin(t)), ink, (0, 90-math.degrees(t), 0), c=True, b=0)
        with at(0, -r*.1, 0, (0, rand(-110, 110) if a is None else a, 0)):
            extr([(-r*.05, -r*.15), (r*.05, -r*.15), (r*.012, r*.66), (-r*.012, r*.66)], r*.02, m=needle, b=0)
        cyl(r*.09, r*.08, (0, -r*.12, 0), rim, axis='y', seg=14)


# ---- plants
def vein_leaf(L, w, at_=(0, 0, 0), m='leaf', rot=(0, 0, 0), droop=.3, tint=('#2f5f26', '#7fb04a'), n=6, curl=.25, wave=.0, shape=.42):
    """Leaf with a lighter midrib, a cupped blade and a wavy edge."""
    a, b = lin(tint[0]), lin(tint[1])
    def f(u, v):
        k = u/shape if u < shape else (1-u)/(1-shape)
        half = w/2*math.sin(min(max(k, 0), 1)*math.pi/2)**.8+1e-4
        y = (v*2-1)*half
        return L*u*(1-.15*droop*u), y, abs(y)*curl-droop*L*u*u+wave*w*math.sin(u*17+v*3)*abs(v*2-1)
    p = sheet(f, n, 4, m, 0, at_, rot, soft=60, tint=np.zeros((1, 3)))
    v = np.repeat(np.linspace(0, 1, 5), n+1)
    u = np.tile(np.linspace(0, 1, n+1), 5)
    p.tint = mix(a, b, .25+.55*np.exp(-((v-.5)/.1)**2)+.25*u)
    return p


def turf(n, R, h=.14, at_=(0, 0, 0), sq=None, tint=('#37601f', '#9cc05a')):
    """Scattered grass tufts on a disc, or on a rectangle sq=(w, d)."""
    for _ in range(n):
        if sq:
            x, y = rand(-.5, .5)*sq[0], rand(-.5, .5)*sq[1]
        else:
            a, q = rand(0, TAU), R*math.sqrt(rand())
            x, y = q*math.cos(a), q*math.sin(a)
        tuft(7, h*rand(.7, 1.2), h*.06, h*.25, at_=(at_[0]+x, at_[1]+y, at_[2]), tint=tint)


def sdf(prims, k=.1, res=34, *a, **kw):
    """forge.sdf with coarser cells the more triangles a model has to save."""
    return forge.sdf(prims, k, res*min(1, (2/S.lean)**.4), *a, **kw)


_MORE = {'6': '453616050110304142331302', '8': '130201103041423313040516364544 4433', '9': '011030414536160504133344', '.': '2021', ':': '2122 2425', '/': '0046', '%': '0046 0616 3040'}


def text(s, h, *a, **k):
    """families.text with the figures and signs its alphabet lacks, added only while this call runs."""
    new = {c: v for c, v in _MORE.items() if c not in GLYPH}
    GLYPH.update(new)
    try:
        return families.text(s, h, *a, **k)
    finally:
        for c in new:
            del GLYPH[c]


# ---- animals
def pelt(p, n, L, w, flow=(0, .3, -1), seed=1, keep=None, lift=.22, col=None, m=HAIR+'#ffffff', vary=.16):
    """Cover a part with flat fur clumps lying along flow(points) or one direction. Colours follow the part's own."""
    g = np.random.default_rng(seed)
    N = normals(p)
    a, b, c = p.V[p.F].transpose(1, 0, 2)
    ar = np.linalg.norm(np.cross(b-a, c-a), axis=1)
    if keep is not None:
        ar = ar*keep((a+b+c)/3)
    f = g.choice(len(ar), n, p=ar/ar.sum())
    t = g.dirichlet((1, 1, 1), n)
    P = np.einsum('ij,ijk->ik', t, p.V[p.F[f]])
    M = np.einsum('ij,ijk->ik', t, N[p.F[f]])
    M /= np.maximum(np.linalg.norm(M, axis=1), 1e-9)[:, None]
    C = np.einsum('ij,ijk->ik', t, p.tint[p.F[f]]) if p.tint is not None else np.ones((n, 3))
    if col is not None:
        C = np.broadcast_to(col, C.shape)
    D = flow(P) if callable(flow) else np.broadcast_to(np.asarray(flow, float), P.shape)
    D = D+g.normal(0, .22, P.shape)*np.linalg.norm(D, axis=1)[:, None]
    D = D-M*np.einsum('ij,ij->i', D, M)[:, None]
    D /= np.maximum(np.linalg.norm(D, axis=1), 1e-9)[:, None]
    X = np.cross(D, M)
    l = (L*g.uniform(.65, 1.3, n))[:, None]
    ww = (w*g.uniform(.7, 1.3, n))[:, None]
    up = (lift*g.uniform(.5, 1.5, n))[:, None]
    base = P-D*l*.2-M*w*.25
    V = np.stack([base-X*ww/2, base+X*ww/2, base+D*l+M*l*up], 1).reshape(-1, 3)
    V[:, 2] = np.maximum(V[:, 2], p.V[:, 2].min())  # nothing pokes through the floor
    k = g.uniform(1-vary, 1+vary, n)[:, None]
    T = np.clip(np.stack([C*k*.86, C*k*.86, C*k*1.14], 1), 0, 1).reshape(-1, 3)
    F = np.arange(3*n).reshape(-1, 3)
    S.stack.append(np.eye(4))
    try:
        q = emit(V, F, m, soft=0, tint=T)
    finally:
        S.stack.pop()
    return q


def beast(prims, k=.012, res=90, m='skin', at_=(0, 0, 0), rot=(0, 0, 0), cuts=(), coat=None, amp=0., freq=60, fur=None):
    """Animal skin from sdf primitives, repainted by coat(points, colours) and covered in fur=dict(n, L, w, flow...).
    Returns the points of the skin in its own frame."""
    V = sdf(prims, k, res, m+'#ffffff', at_, rot, cuts)
    p = last()
    p.mat = m+'#ffffff'
    if p.tint is None:
        p.tint = np.ones_like(p.local)
    if coat:
        p.tint = np.clip(coat(p.local, p.tint), 0, 1)
    if amp:
        bump(p, amp, freq)
    if fur:
        pelt(p, **fur)
    return V


def eye9(p, r, iris='#5a3a1c', look=(0, -1, 0), pupil=.5, slit=False, white='#f4f0ea', lid=None, wet=True, lidk=.45):
    """Eyeball at p looking along look: white, iris, pupil and catch light, with optional lids of colour lid."""
    d = V3(look, float)
    d /= np.linalg.norm(d)
    yaw, pitch = math.degrees(math.atan2(d[0], -d[1])), math.degrees(math.asin(d[2]))
    with at(*p, rot=(0, 0, yaw)):
        with at(rot=(-pitch, 0, 0)):
            ball(r, m='gloss'+white, seg=20, rows=14)
            for q, c, o in ((.64, tone('x'+iris, .45)[1:], .03), (.56, iris, .06), (.34, tone('x'+iris, 1.5)[1:], .09)):
                z = math.sqrt(1-q*q)
                lathe([(0, r*(1.0+o)), (r*q*.6, r*(z+(1-z)*.62+o)), (r*q, r*(z+o*.8+.004)), (0, r*z*.9)][::-1], m='gloss'+c, seg=20, rot=(90, 0, 0))
            lathe([(0, r*.9), (r*.5*pupil, r*1.05), (r*.42*pupil, r*1.12), (0, r*1.13)], m='gloss#08080a', seg=16, rot=(90, 0, 0))
            if slit:
                ball(r*.5, (0, -r*.62, 0), 'gloss#08080a', s=(.3, .92, 1.05), seg=12, rows=10)
        if wet:
            ball(r*.13, (r*.3, -r*.97, r*.34), 'glow#ffffff', seg=8, rows=6)
        if lid:
            for s, a in ((1, lidk), (-1, lidk*.6)):
                R = r*1.1
                q = [(R*math.sin(t)*1.02, -R*math.cos(t)*.94, s*R*(1-a)*.78*math.cos(t*.95)**.7) for t in np.linspace(-1.35, 1.35, 9)]
                tube(q, [r*.1, r*.2, r*.23, r*.2, r*.1], lid, 7, 2)


def claws(pts, d, r, m='gloss#2a2420'):
    for p in pts:
        tube([p, V3(p)+V3(d)*.6, V3(p)+V3(d)+[0, 0, -r]], [r, r*.8, r*.15], m, 6, 3)


# ---- people
def hand9(wrist, d, palm=(0, 0, -1), side=1, sk='#d9a07a', curl=.35, r=1., glove=None, spread=.16, thumb=.6, res=46):
    """Hand from the wrist along d, palm facing palm. curl bends the fingers: 0 flat, 1 a fist. side is +1 for the left hand.
    Returns the middle of the grip."""
    d = V3(d, float)/np.linalg.norm(d)
    n = V3(palm, float)
    n = n-d*(n @ d)
    n /= np.linalg.norm(n)
    x = np.cross(d, n)*side
    M = np.eye(4)
    M[:3, 0], M[:3, 1], M[:3, 2], M[:3, 3] = x*1., n, d, wrist
    c = glove or sk
    nail = c if glove else '#ecc4ac'
    P = [((0, 0, -.02), (0, 0, .015), .027, .027, c), ((-.02, 0, .035), (-.022, .002, .08), .0165, .014, c), ((.0, 0, .03), (.0, .0, .085), .018, .0145, c), ((.02, 0, .035), (.023, .002, .08), .0165, .014, c), ((.024, .012, .03), None, (.016, .014, .026), 0, c)]
    for i, (fx, L) in enumerate(((.031, .92), (.0105, 1.0), (-.0095, .95), (-.029, .76))):
        p, a = V3([fx, 0, .087-.004*abs(i-1)]), 0.
        f = (fx-.001)*spread*8
        for j, (l, w0, w1) in enumerate(((.044*L, .0084, .0077), (.027*L, .0078, .0072), (.021*L, .0072, .0056))):
            a += curl*(1.45, 1.75, 1.0)[j]+.06
            q = p+l*V3([f*math.cos(a), math.sin(a), math.cos(a)])
            P.append((tuple(p), tuple(q), w0, w1, c))
            p = q
    b = V3([.032, .012, .028])
    t1 = b+V3([.022, .014+.012*curl, .024])
    t2 = t1+V3([.006-.026*curl*thumb, .008+.02*curl, .026])
    t3 = t2+V3([-.004-.024*curl*thumb, .004+.006*curl, .02])
    P += [(tuple(b), tuple(t1), .0145, .0112, c), (tuple(t1), tuple(t2), .0104, .0092, c), (tuple(t2), tuple(t3), .009, .0066, c)]
    P = [(tuple(V3(p[0])*r), None if p[1] is None else tuple(V3(p[1])*r), V3(p[2])*r if p[1] is None else p[2]*r, p[3]*r, p[4]) for p in P]
    S.stack.append(S.stack[-1] @ M)
    try:
        sdf(P, .0028*r, res, ('leather' if glove else SK)+'#ffffff')
        q = last()
        if np.linalg.det(M[:3, :3]) < 0 and False:
            q.F = q.F[:, ::-1]
        knuckle = q.local
        if not glove:
            q.tint = q.tint*(1-.12*np.clip(waves(knuckle/r, 90, 3), 0, 1))[:, None]
    finally:
        S.stack.pop()
    return V3(wrist)+d*.085*r+n*.03*r


def head9(c, sk='#d9a07a', hair='#3a2618', style='short', eye='#5a3a1c', s=1., yaw=0., brow=None, lip=None, beard=None, jaw=1., neck=.1, wide=1., eyes_=True, stub=0., age=0., res=64, look=(0, -1, 0)):
    """Modelled head with its chin at c, facing -Y."""
    lip = lip or mixhex(sk, '#a0483e', .42)
    red = mixhex(sk, '#d0584a', .13)
    P = [((0, .012, .148), None, (.0735, .093, .079), 0, sk), ((0, -.032, .148), None, (.056, .05, .045), 0, sk), ((0, -.022, .086), None, (.054*wide, .056, .05), 0, sk),
         ((0, -.058, .049), None, (.031, .031, .026), 0, sk), ((0, -.018, .034), None, (.043*jaw, .056, .024), 0, sk), ((0, -.077, .015), None, (.018*jaw, .0135, .0125), 0, sk),
         ((0, -.083, .112), (0, -.099, .082), .0052, .0078, sk), ((0, -.1025, .0765), None, (.0088, .0085, .0078), 0, red),
         ((0, .03, .05), (0, .036, -neck), .046, .05, sk), ((0, .012, .02), (0, .014, -neck), .034, .042, sk)]
    for q in sides():
        P += [((q*.049*wide, .012, .046), (q*.019*jaw, -.066, .0155), .0135*jaw, .014, sk), ((q*.043*wide, -.043, .078), None, (.024, .02, .02), 0, sk), ((q*.021, -.06, .066), None, (.02, .017, .022), 0, sk),
              ((q*.012, -.0795, .1195), (q*.048, -.06, .1195), .0078, .0078, sk), ((q*.0095, -.0935, .0725), None, (.0062, .0085, .006), 0, red),
              ((q*.069*wide, .016, .086), None, (.0065, .0165, .027), 0, red), ((q*.0765*wide, .024, .097), None, (.0052, .012, .0165), 0, sk),
              ((0, -.0925, .0508), (q*.0235, -.0815, .0472), .0038, .0022, lip), ((0, -.0905, .0425), (q*.02, -.0815, .0455), .0046, .0022, lip)]
    cuts = [((q*.031, -.0865, .1), None, (.0168, .0125, .0088)) for q in sides()] + [((q*.0056, -.101, .0675), None, (.0024, .004, .0026)) for q in sides()]
    cuts += [((q*.079*wide, .013, .09), None, (.0045, .008, .0125)) for q in sides()] + [((q*.0105, -.0945, .0468), None, (.0125, .0045, .0009)) for q in sides()]
    with at(*c, rot=(0, 0, yaw), s=s):
        V = sdf(P, .0044, res, SK+'#ffffff', cuts=cuts)
        p = last()
        C, X = p.tint, p.local
        shade = lin(hair or sk)
        if stub:
            k = np.exp(-((X[:, 2]-.028)/.03)**2)*(X[:, 1] < -.0)*stub
            C = mix(C, C*.35+shade*.3, k*.55*(.75+.25*waves(X, 260, 5)))
        C = C*(1+.045*waves(X, 70, 9))[:, None]
        sock = sum(np.exp(-(((X[:, 0]-q*.0315)/.022)**2+((X[:, 2]-.096)/.012)**2))*(X[:, 1] < -.04) for q in sides())
        p.tint = np.clip(C*(1-.18*sock)[:, None], 0, 1)
        if age:
            bump(p, .0012*age, 60)
        if eyes_:
            for q in sides():
                eye9((q*.031, -.0685, .1), .0122, eye, look, lid=SK+mixhex(sk, '#a05a48', .16), lidk=.34)
                tube([(q*.0195, -.0805, .1035), (q*.031, -.083, .1085), (q*.0435, -.0755, .1045)], [.0006, .0012, .0006], 'gloss'+(brow or hair or '#2a1c14'), 5, 4)
        bm = HAIR+(brow or hair or '#4a3a2a')
        for q in sides():
            for i in range(9):
                t = i/8
                a = V3([q*(.012+.037*t), -.0868+.0195*t**1.8, .119+.006*math.sin(t*2.4)])
                tube([a, a+[q*.006, .001, .0035*(1-t)+.001]], [.0021, .0006], bm, 5, 0)
        if hair and style:
            locks9(style, hair, V)
        if beard:
            beard9(*beard)
    return V3(c)


def mixhex(a, b, t):
    p, q = ([int(h[i:i+2], 16) for i in (1, 3, 5)] for h in (a, b))
    return '#'+''.join(f'{int(x+(y-x)*t):02x}' for x, y in zip(p, q))


def lock9(p, q, r, c, bend=(0, 0, 0), flat=.45, seg=6):
    p, q = V3(p, float), V3(q, float)
    m = (p+q)/2+V3(bend)
    n = m-V3([0, .018, .125])
    n /= np.linalg.norm(n)
    return strand([p, m, q], [r*.55, r, r*.08], c, n, flat, seg)


def strand(pts, r, c, up, flat=.45, seg=6, m=HAIR):
    """Tapered lock of hair, flattened against up."""
    P = spline(pts, 4)
    r = (r, r, r*.75, r*.08) if np.isscalar(r) else r
    R = np.interp(np.linspace(0, 1, len(P)), np.linspace(0, 1, len(r)), r)
    T = np.gradient(P, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    X = np.cross(T, up)
    X /= np.maximum(np.linalg.norm(X, axis=1), 1e-9)[:, None]
    U = np.cross(X, T)
    a = np.arange(seg)*TAU/seg
    rings = P[:, None]+R[:, None, None]*(np.cos(a)[None, :, None]*X[:, None]+flat*np.sin(a)[None, :, None]*U[:, None])
    lo, hi = lin(c)*.55, np.minimum(lin(c)*1.5+.01, 1)
    k = np.r_[np.repeat(np.linspace(0, 1, len(P)), seg), 0, 1]
    j = np.r_[np.tile(.5+.5*np.sin(a), len(P)), .5, .5]
    return loft(rings, m+'#ffffff', soft=70, tint=mix(lo, hi, .15+.45*k+.4*j-.2))


def locks9(style, c, V):
    """Hair as overlapping locks on the skull ellipsoid of head9."""
    o, R = V3([0, .012, .148]), V3([.0755, .0955, .0815])
    on = lambda az, el, k=1.: o+R*k*V3([math.cos(el)*math.sin(az), math.cos(el)*math.cos(az), math.sin(el)])  # az 0 is the back
    def low(az):  # hairline latitude: high over the brow, low at the nape
        f = abs(az)/math.pi
        return -.75+.45*min(1, f/.5)**3 if f < .5 else -.3+.84*min(1, max(0, f-.6)/.2)**1.2
    sheet(lambda u, v: tuple(on((u*2-1)*math.pi, low((u*2-1)*math.pi)+(math.pi/2-.001-low((u*2-1)*math.pi))*v, 1.012)), 34, 9, HAIR+tone('x'+c, .55)[1:], .003)
    g = np.random.default_rng(5)
    if style == 'short':
        for row in range(4):  # sides and back, combed down and back
            for i in range(34):
                az = (i+.5*(row % 2)+g.uniform(-.3, .3))/34*4.5-2.25
                e = low(az)+.1+.36*row
                if e > 1.2:
                    continue
                sw = -.42*math.copysign(min(1, abs(az)/1.2), az)
                P = [on(az-sw*.4, e+.42, 1.03), on(az, e+.18, 1.055), on(az+sw*.6, e-.1, 1.035+.02*g.random())]
                strand(P, [.004, .0072, .0012], c, P[1]-o, .5, 5)
        for lay in range(2):  # top, swept back from the brow
            for i in range(19-3*lay):
                u = (i+g.uniform(-.2, .2))/(18-3*lay)*2-1
                x0 = u*.06*(1-.12*lay)
                k = math.sqrt(max(.05, 1-(x0/.0755)**2))
                P = [V3([x0*(1 if j else .92)+.008*math.sin(j*1.1), o[1]-R[1]*k*math.cos(t), o[2]+R[2]*k*math.sin(t)])+(V3([0, 0, 0]) if j == 0 else (V3([x0, 0, 1.4*R[2]*k])*.1)*(1.25-.2*j+.35*lay)) for j, t in enumerate((.52, .8, 1.25, 1.8, 2.45))]
                strand(P, [.0052, .0085, .0085, .007, .0015], c, (0, 0, 1), .55, 6)
    elif style == 'spiky':
        for i in range(74):
            az, el = i*2.399963, .02+1.5*((i+.5)/74)**.8
            az = (az+math.pi) % TAU-math.pi
            if el < low(az)+.05:
                continue
            a = on(az, el, 1.0)
            d = V3([math.cos(el)*math.sin(az), math.cos(el)*math.cos(az), math.sin(el)+.35])+g.normal(0, .16, 3)
            d /= np.linalg.norm(d)
            L = g.uniform(.042, .075)*(.7+.5*math.sin(max(el, 0)))
            strand([a-d*.006, a+d*L*.5+[0, 0, .003], a+d*L], [.011, .0095, .0006], pick(c, tone('x'+c, 1.25)[1:], tone('x'+c, .75)[1:]), V3([d[1], -d[0], .2]), .55)
    elif style == 'curly':
        for i in range(120):
            az, el = i*2.399963, -.5+2.05*((i+.5)/120)
            az = (az+math.pi) % TAU-math.pi
            if el < low(az):
                continue
            a = on(az, min(el, 1.55), 1.03)
            n = (a-o)/np.linalg.norm(a-o)
            u = np.cross(n, (0, 0, 1.)); u /= np.linalg.norm(u); w = np.cross(n, u)
            q = np.linspace(0, 5.2, 9)
            tube([a+n*.004*t/5+(u*math.cos(t)+w*math.sin(t))*.0085 for t in q], [.0045, .005, .0045, .001], HAIR+pick(c, tone('x'+c, 1.3)[1:]), 6, 0)


def beard9(c, L=.03):
    g = np.random.default_rng(8)
    for i in range(74 if S.lean < 4 else 30):
        t = g.uniform(-1, 1)
        k = g.uniform(0, 1)
        a = V3([t*.05, -.076+.07*abs(t)**1.8, .014+.05*abs(t)**1.6+.018*k-.006])
        strand([a, a+[t*.004, -.009, -L*.5], a+[t*.002, -.004+.004*abs(t), -L*(1.1-.5*abs(t))]], [.005, .0065, .0006], c, (0, -1, .2), .6, 5)
    for s in sides():
        for i in range(8 if S.lean < 4 else 5):
            a = V3([s*(.002+.0028*i), -.0955+.0014*i, .0595-.0003*i*i])
            strand([a, a+[s*.009, .001, -.004], a+[s*.018, .008, -.014]], [.0028, .0034, .0004], c, (0, -1, 0), .6, 5)


def limb(a, b, r0, r1, bulge=0., k=.4):
    """Round cones from a to b with a muscle swelling."""
    a, b = V3(a, float), V3(b, float)
    if not bulge:
        return [(tuple(a), tuple(b), r0, r1)]
    c = a+(b-a)*k
    return [(tuple(a), tuple(c), r0, max(r0, r1)*(1+bulge)), (tuple(c), tuple(b), max(r0, r1)*(1+bulge), r1)]


def folds(p, joints, amp=.006, freq=70):
    """Cloth creases that gather near the joints, given as (point, reach, axis)."""
    def f(X):
        out = .25*waves(X, 9, 4)
        for q, reach, ax in joints:
            d = X-V3(q)
            w = np.exp(-(np.linalg.norm(d, axis=1)/reach)**2)
            ax_ = V3(ax, float)/np.linalg.norm(ax)
            out = out+w*np.sin(d @ ax_*freq+2.2*waves(X, 11, 7))
        return out
    return bump(p, amp, fn=f)


def tinted(prims, c):
    return [(*q[:3], q[3] if len(q) > 3 else 0, c) for q in prims]


def boot9(x, y, yaw=0, c='#1c1a1a', sole='#101010', h=.12, L=.27, laces=None, m='leather', toe=1., heel=.02):
    """Shoe or boot under an ankle at x, y with its sole on the ground, toes to -Y."""
    with at(x, y, 0, (0, 0, yaw)):
        o = spline([(0, -.7*L), (.034*toe, -.62*L), (.043, -.42*L), (.034, -.1*L), (.032, .16*L), (.02, .27*L), (0, .295*L)], 4)
        o = np.vstack([o, (o[::-1]*[-1, 1])[1:-1]])
        extr(o*1.03, .014, (0, 0, 0), 'rubber'+sole, 'xy', b=.003)
        extr([(px, py) for px, py in rrect(.06, .075, .02, 4)], heel, (0, .16*L, 0), 'rubber'+sole, 'xy', b=.002)
        P = [((0, -.5*L, .036), (0, -.2*L, .052), .033*toe, .038, c), ((0, -.57*L, .03), None, (.034*toe, .036, .024), 0, c), ((0, -.1*L, .06), (0, .12*L, .05), .039, .037, c), ((0, .06*L, .06), (0, .02*L, h), .041, .043, c)]
        sdf(P, .012, 48, m+'#ffffff', cuts=[((0, 0, -.988), None, (3, 3, 1.0))])
        torus(.0425, .0045, (0, .02*L, h+.028), m+tone('x'+c, .7)[1:], seg=22, seg2=6)
        if laces:
            for i in range(5):
                yy, zz = -.32*L+.045*L*i, .083+.011*i
                for s in sides():
                    rod((-s*.014, yy, zz), (s*.014, yy+.008, zz+.004), .0019, laces, seg=5)


def neon(s, h, at_=(0, 0, 0), m='glow#ff3a9a*2', r=None, rot=(0, 0, 0), round_=.9, pins=True):
    """Lettering bent from glass tube, facing -Y, centred on x with its foot at at_."""
    r = r or h*.045
    k = h/6
    adv = {'I': 2.6, ' ': 3., '1': 4., 'M': 6.2, 'W': 6.2}
    total = sum(adv.get(c, 5.8) for c in s)*k
    with at(*at_, rot=rot):
        x = -total/2
        for c in s:
            a = adv.get(c, 5.8)*k
            for st in GLYPH.get(c, '').split():
                p = V3([(int(st[i])*k+x+(a-4*k)/2, 0, int(st[i+1])*k) for i in range(0, len(st)-1, 2)], float)
                shut = len(p) > 3 and np.allclose(p[0], p[-1])
                tube(fil(p[:-1] if shut else p, round_*k, 3, shut), r, m, 8, 0, shut)
                for q in (p[0], p[-1]) if pins and not shut else (p[0],) if pins else ():
                    cyl(r*1.5, r*2.4, tuple(q+[0, r*1.6, 0]), 'black', axis='y', seg=10)
            x += a


def rivets(a, b, n, r, m='steel', d=(0, -1, 0)):
    """Row of domed rivets from a to b on a surface facing d."""
    a, b = V3(a, float), V3(b, float)
    rot = (90, 0, 0) if d[1] < 0 else (-90, 0, 0) if d[1] > 0 else (0, 90*np.sign(d[0]), 0) if d[0] else (0, 0, 0)
    for t in np.linspace(0, 1, n):
        lathe([(r, 0), (r*.8, r*.42), (r*.4, r*.62), (0, r*.66)], tuple(a+(b-a)*t), m, 8, rot, sm=1)


def cable(pts, r, m='rubber', plug=None):
    tube(pts, r, m, 9, 6)
    if plug:
        turn([(0, 0), (r*2, 0), (r*2, r*2.4), (r*1.2, r*5), (0, r*5)], plug, tuple(pts[-1]), r=r*.4)


def wrap9(poly, f, a0, z0, m='gloss#1c1a1c', t=.0015, lim=.02, s=1.):
    """Lay a flat drawing (x along the wall, z up) on a turned pot whose radius at height z is f(z), a0 in radians."""
    p = extr(np.asarray(poly, float)*s, t*2, m=m, b=0)
    refine(p, lim, 900)
    X = p.V.copy()
    z = X[:, 2]+z0
    r = np.array([f(q) for q in z])
    a = a0+X[:, 0]/np.maximum(r, .02)
    r = r-X[:, 1]
    p.V = np.c_[r*np.cos(a), r*np.sin(a), z]
    return p


def capsule2(a, b, r0, r1, n=6):
    """Outline of a tapered stroke, for drawing figures."""
    a, b = V3(a, float), V3(b, float)
    w = math.atan2(b[1]-a[1], b[0]-a[0])
    return [(a[0]+r0*math.cos(t), a[1]+r0*math.sin(t)) for t in np.linspace(w+math.pi/2, w+3*math.pi/2, n)] + \
        [(b[0]+r1*math.cos(t), b[1]+r1*math.sin(t)) for t in np.linspace(w-math.pi/2, w+math.pi/2, n)]


def arm9(sh, el, wr, side, sk='#d9a07a', r=(.052, .045, .031), m=None, c=None, cuff=0., curl=.5, palm=(0, 0, -1), hand=True, glove=None, res=36, reach=.085, d=None, spread=.16):
    """Upper arm, forearm and hand; bare, or in a sleeve of m+c that stops cuff short of the wrist. Returns the grip."""
    sh, el, wr = (V3(q, float) for q in (sh, el, wr))
    f = (wr-el)/np.linalg.norm(wr-el)
    if m:
        w2 = wr-f*cuff
        sdf(tinted(limb(sh, el, r[0]*1.12, r[1]*1.12)+limb(el, w2, r[1]*1.12, r[2]*1.25), c), .016, res, m+'#ffffff')
        folds(last(), [(el, reach, f), (sh, reach, el-sh)], .0045, 85)
        if cuff:
            sdf(tinted([(tuple(w2-f*.04), tuple(wr+f*.012), r[2]*1.05, r[2]*.92)], sk), .004, 20, SK+'#ffffff')
    else:
        sdf(tinted(limb(sh, el, r[0], r[1]*.9, .06, .45)+limb(el, wr+f*.01, r[1]*.95, r[2], .06, .28), sk), .014, res, SK+'#ffffff')
    if hand:
        return hand9(tuple(wr), tuple(f if d is None else d), palm, side, sk, curl, glove=glove, spread=spread, res=38)


def rose9(p, r, c='#d02848', n=(0, -1, .3), rows=3, lm=None):
    """Open rose at p facing n: rows of cupped petals round a rolled heart."""
    n = V3(n, float)/np.linalg.norm(n)
    x = np.cross(n, (0, .3, 1.))
    x /= np.linalg.norm(x)
    y = np.cross(n, x)
    V, F, T = [], [], []
    dk, li = lin(c)*.45, np.minimum(lin(c)*1.35+.02, 1)
    for k in range(rows):
        q = (k+.6)/rows
        m = 3+k
        for i in range(m):
            a = i*TAU/m+k*.9+rand(-.15, .15)
            o = len(V)
            for v in (0, .55, 1):
                for u in (-1, 0, 1):
                    b = a+u*(.85 if v else .5)*TAU/m*.62
                    rr = r*q*(.35+.65*v)*(1+.12*(v == 1)*(u == 0))
                    h = r*(.62*(1-q)+.5*v*(1-q*.75)-.16*q*(v == 1)-.07*abs(u)*v)
                    V.append(V3(p)+x*rr*math.cos(b)+y*rr*math.sin(b)+n*h)
                    T.append(dk+(li-dk)*(.25+.75*v)*(.65+.35*q))
            F += [f for j in (0, 3) for i2 in (0, 1) for f in ((o+j+i2, o+j+i2+1, o+j+i2+4), (o+j+i2, o+j+i2+4, o+j+i2+3))]
    emit(V, F, 'leaf#ffffff', soft=75, tint=np.array(T))
    ball(r*.24, tuple(V3(p)+n*r*.6), 'leaf'+tone('x'+c, .8)[1:], seg=8, rows=6)
    if lm:
        for i in range(3):
            a = i*TAU/3+rand(0, 2)
            d = x*math.cos(a)+y*math.sin(a)
            tube([tuple(V3(p)-n*r*.1), tuple(V3(p)+d*r*.7-n*r*.12), tuple(V3(p)+d*r*1.35-n*r*.3)], [r*.12, r*.3, r*.03], lm, 5, 2, flat=.25)


def daisy9(p, r, c='#f4f0e6', eye='#e8a820', n=9, tilt=20, yaw=0.):
    """Flat flower at p looking up: n rounded petals and a domed eye."""
    with at(*p, rot=(tilt*math.cos(yaw), tilt*math.sin(yaw), 0)):
        V, F, T = [], [], []
        a_, b_ = lin(c)*.62, np.minimum(lin(c)*1.15+.02, 1)
        w = r*math.sin(math.pi/n)*1.25
        for i in range(n):
            a = i*TAU/n
            d, s = V3([math.cos(a), math.sin(a), 0]), V3([-math.sin(a), math.cos(a), 0])
            o = len(V)
            for v, k, z in ((.12, .35, 0), (.55, 1, .16), (.86, .85, .1), (1, .3, .02)):
                for u in (-1, 1):
                    V.append(d*r*v+s*w*k*u+[0, 0, r*z+r*.04*(i % 2)])
                    T.append(a_+(b_-a_)*v)
            F += [f for j in (0, 2, 4) for f in ((o+j, o+j+2, o+j+3), (o+j, o+j+3, o+j+1))]
        emit(V, F, 'leaf#ffffff', soft=70, tint=np.array(T))
        ball(r*.27, (0, 0, r*.08), 'leaf'+eye, s=(1, 1, .6), seg=9, rows=6)
