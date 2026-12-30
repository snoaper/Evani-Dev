"""Detail sub-assemblies for batch 10, built on families: fasteners, fittings, tyres, bodywork and drapery."""
from families import *  # noqa: F401,F403
from families import S
from forge import KINDS

A = np.array
# finer versions of shared materials for things seen from close by
KINDS.setdefault('felt', ('#2c2226', 0, .95, 'fur', .1))
KINDS.setdefault('weave', ('#8c3b3b', 0, .93, 'cloth', .05))
KINDS.setdefault('hide', ('#6b4226', 0, .6, 'leather', .12))
KINDS.setdefault('grainwood', ('#9a6b3f', 0, .62, 'wood', .3))


def tiny(r, k=.006):
    """True when r is under a share k of the finished model, so that it can be drawn with few triangles."""
    return bool(S.size) and r*float(np.linalg.norm(S.stack[-1][:3, 0]))/S.size < k


def mark(w, h, x=0., y=0., z=0., m='black', a=0.):
    """Flat printed mark by its centre in the local XY plane, facing local +Z."""
    return emit([(-w/2, -h/2, 0), (w/2, -h/2, 0), (w/2, h/2, 0), (-w/2, h/2, 0)], [(0, 1, 2), (0, 2, 3)], m, (x, y, z), (0, 0, a))


def unit(v):
    v = np.asarray(v, float)
    return v/max(np.linalg.norm(v), 1e-12)


@contextlib.contextmanager
def aim(p, n, spin=0.):
    """Frame at p with local Z along n. On a wall facing -Y, local X is right and local Y is up."""
    n = unit(n)
    u = unit(np.cross((0, 0, 1), n)) if abs(n[2]) < .999 else A((1., 0, 0))
    M = np.eye(4)
    M[:3, :3], M[:3, 3] = np.c_[u, np.cross(n, u), n], p
    S.stack.append(S.stack[-1] @ M @ mat4(rot=(0, 0, spin)))
    try:
        yield
    finally:
        S.stack.pop()


def path(pts, n, sm=8, closed=False):
    """n points spaced evenly along a smoothed path."""
    q = spline(pts, sm, closed) if sm else np.asarray(pts, float)
    if closed:
        q = np.vstack([q, q[:1]])
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]
    t = np.linspace(0, s[-1], n+1)[:-1] if closed else np.linspace(0, s[-1], n)
    return np.c_[tuple(np.interp(t, s, q[:, i]) for i in range(q.shape[1]))]


def polar(r, a, z=0.):
    return A((r*math.cos(a), r*math.sin(a), z))


# ---- fasteners and fittings
def bolt(p, n=(0, -1, 0), r=.01, m='steel', washer=True, h=.7):
    with aim(p, n, rand(0, 60)):
        small = tiny(r)
        if washer:
            cyl(r*1.45, r*.3, m=m, seg=8 if small else 12, b=0)
        extr(circ(r, 6), r*h, (0, 0, r*.2), m, 'xy', b=0 if small else r*.12)


def rivet(p, n=(0, -1, 0), r=.01, m='steel'):
    with aim(p, n):
        if tiny(r):
            lathe([(r, 0), (r*.75, r*.45), (0, r*.65)], m=m, seg=6, soft=80)
        else:
            lathe([(r, 0), (r*.92, r*.3), (r*.55, r*.55), (0, r*.65)], m=m, seg=9, soft=70)


def screw(p, n=(0, -1, 0), r=.006, m='brass'):
    with aim(p, n, rand(0, 180)):
        if tiny(r, .004):
            lathe([(r, 0), (r*.9, r*.45), (0, r*.5)], m=m, seg=8, soft=30)
        else:
            cyl(r, r*.5, m=m, seg=12, b=r*.2)
        mark(r*1.5, r*.28, z=r*.6)


def rivet_ring(n, R, z, r, m='brass', start=0., slope=0.):
    for i in range(n):
        a = start+i*TAU/n
        rivet(polar(R, a, z), (math.cos(a), math.sin(a), slope), r, m)


def rivet_line(a, b, n, dirn, r, m='steel'):
    a, b = A(a, float), A(b, float)
    for t in np.linspace(0, 1, n):
        rivet(a+(b-a)*t, dirn, r, m)


def fitting(p, d, r, m='brass', nut=True):
    """Compression fitting round a pipe of radius r at p along d."""
    with aim(p, d):
        if nut:
            extr(circ(r*1.55, 6), r*1.1, (0, 0, -r*.55), m, 'xy', b=r*.12)
        for s in sides():
            lathe([(r*.95, -r*.3), (r*1.32, -r*.3), (r*1.38, 0), (r*1.32, r*.3), (r*.95, r*.3)], (0, 0, s*r*.85), m, 16)


def clamp(p, d, r, m='steel'):
    with aim(p, d):
        pipe(r*1.12, r*.96, r*.6, (0, 0, -r*.3), m, 18, b=r*.03)
        box(r*.5, r*.5, r*.6, (r*1.25, 0, -r*.3), m, b=r*.05)
        cyl(r*.14, r*.75, (r*1.3, 0, 0), m, axis='y', seg=8)


def hose(pts, r, n=40, m='rubber', seg=10, depth=.16):
    """Corrugated hose with n ribs."""
    q = path(pts, 2*n+1)
    R = [r*(1 if i % 2 else 1-depth) for i in range(len(q))]
    return tube(q, R, m, seg, 0, soft=35)


def coil(a, b, R, r, turns, m='steel', seg=6, k=10):
    """Spring between two points."""
    a, b = A(a, float), A(b, float)
    L = np.linalg.norm(b-a)
    with aim(a, b-a):
        t = np.linspace(0, 1, int(turns*k)+1)
        tube(np.c_[R*np.cos(t*turns*TAU), R*np.sin(t*turns*TAU), t*L], r, m, seg, 0)


def twist(pts, r, m='rope', turns=None, n=None, strands=3, seg=6):
    """Laid rope: strands wound round a path."""
    q = spline(pts, 6)
    L = float(np.linalg.norm(np.diff(q, axis=0), axis=1).sum())
    turns = turns or L/(r*7)
    n = n or max(8, int(turns*7))
    P = path(pts, n)
    T = np.gradient(P, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    u = np.cross(T[0], (0, 0, 1) if abs(T[0][2]) < .9 else (0, 1, 0))
    U = []
    for t in T:
        u = unit(u-t*(u @ t))
        U.append(u)
    U = A(U)
    W = np.cross(T, U)
    for k in range(strands):
        a = np.linspace(0, turns*TAU, n)+k*TAU/strands
        tube(P+r*.5*(np.cos(a)[:, None]*U+np.sin(a)[:, None]*W), r*.56, m, seg, 0)


def stitches(pts, n, L, r, m='cloth#d8c8a0', closed=False, lift=(0, 0, 0)):
    q = path(pts, n, closed=closed)+A(lift)
    T = np.roll(q, -1, 0)-np.roll(q, 1, 0) if closed else np.gradient(q, axis=0)
    for p, t in zip(q, T):
        t = unit(t)*L/2
        rod(p-t, p+t, r, m, seg=5)


def ticks(r, n, L, w, m='black', a0=-135., a1=135., z=0., major=5, skip=False):
    """Dial marks in the local XY plane, clockwise from a0 with 0 up."""
    for i in range(n):
        a = math.radians(a0+(a1-a0)*i/(n if skip else n-1))
        l = L if i % major == 0 else L*.55
        mark(w*(1.6 if i % major == 0 else 1), l, math.sin(a)*(r-l/2), math.cos(a)*(r-l/2), z+w*.4, m, -math.degrees(a))


def gauge(p, n, r, m='brass', val=.3, face='gloss#f4ecd4', red=.75, screws=6, label=None):
    """Pressure gauge: stepped bezel, dial with marks and red band, needle, lens and screws."""
    with aim(p, n):
        lathe([(0, 0), (r*.92, 0), (r*.96, r*.12), (r*.96, r*.3), (r*1.12, r*.34), (r*1.14, r*.44), (r*1.04, r*.56), (r*.9, r*.56), (r*.86, r*.44), (0, r*.42)], m=m, seg=40)
        cyl(r*.86, r*.03, (0, 0, r*.41), face, seg=36, b=0)
        ticks(r*.8, 31, r*.16, r*.018, z=r*.44)
        a = np.radians(np.linspace(-135+270*red, 135, 9))
        o = np.vstack([np.c_[np.sin(a), np.cos(a)]*r*.6, np.c_[np.sin(a[::-1]), np.cos(a[::-1])]*r*.54])
        extr(o[::-1], r*.012, (0, 0, r*.44), 'gloss#c8302a', 'xy', b=0)
        with at(0, 0, r*.46, (0, 0, 135-270*val)):
            extr([(-r*.03, -r*.22), (r*.03, -r*.22), (r*.022, 0), (0, r*.66), (-r*.022, 0)], r*.02, m='black', plane='xy', b=0)
            cyl(r*.07, r*.05, m='brass', seg=14)
        if label:
            text(label, r*.15, (0, -r*.36, r*.445), 'black', (-90, 0, 0), t=r*.012, w=r*.028)
        lathe([(r*.88, 0), (r*.6, r*.07), (0, r*.11)], (0, 0, r*.5), 'glass', 28, soft=80)
        for i in range(screws):
            q = polar(r*.98, i*TAU/screws+.3, r*.54)
            screw(q, (0, 0, 1), r*.05, m)


def handwheel(p, n, r, m='gloss#b8281f', spokes=5, stem=.0, hub='brass'):
    """Cast valve wheel with a scalloped rim, tapered spokes and a retaining nut."""
    with aim(p, n):
        a = np.arange(96)*TAU/96
        tube(np.c_[r*np.cos(a), r*np.sin(a), 0*a], r*.105*(1+.12*np.cos(a*24)), m, 8, 0, True)
        for i in range(spokes):
            b = i*TAU/spokes
            tube([polar(r*.15, b, -r*.12), polar(r*.55, b, -r*.1), polar(r*.96, b, 0)], [r*.1, r*.065, r*.085], m, 8, 4, flat=.7)
        lathe([(0, -r*.24), (r*.2, -r*.24), (r*.22, -r*.1), (r*.17, .02*r), (0, .02*r)], m=m, seg=18)
        extr(circ(r*.11, 6), r*.12, (0, 0, .01*r), hub, 'xy', b=r*.015)
        if stem:
            cyl(r*.09, stem, (0, 0, -r*.2-stem), hub, seg=12)


def knurl(r, h, p=(0, 0, 0), m='brass', n=28, axis='z', depth=.05):
    b = min(r, h)*.12
    return lathe([(0, -h/2), (r*.86, -h/2), (r, -h/2+b), (r, h/2-b), (r*.86, h/2), (0, h/2)], p, m, n*4, axis=axis, flute=(n, depth), soft=30)


def cog(n, r, depth, t, m='brass', spokes=5, hub=.24, face='y', bore=True):
    """Machined gear standing in the local XZ plane: rim, webbed spokes, raised hub and lands."""
    rw = r-depth
    w = []
    if spokes:
        for j in range(spokes):
            g = .14
            w.append([(q*math.cos(a), q*math.sin(a)) for q, T in ((rw*.8, np.linspace(j*TAU/spokes+g, (j+1)*TAU/spokes-g, 8)),
                      (rw*.36, np.linspace((j+1)*TAU/spokes-g*2.1, j*TAU/spokes+g*2.1, 5))) for a in T])
    extr(gear(n, r, depth), t, m=m, holes=w, b=t*.08)
    small = tiny(r, .05)
    for s in (-1,) if small else sides():
        with aim((0, s*t*.5, 0), (0, s, 0)):
            if small:
                lathe([(r*hub*1.25, 0), (r*hub, t*.2), (r*hub*.9, t*.5), (0, t*.5)], m=m, seg=10)
                continue
            lathe([(rw*.84, -t*.1), (rw*.84, t*.06), (rw*.87, t*.12), (rw*.95, t*.12), (rw*.97, t*.06), (rw*.97, -t*.1)], m=m, seg=48)
            lathe([(0, 0), (r*hub*1.25, 0), (r*hub*1.2, t*.14), (r*hub, t*.2), (r*hub*.94, t*.45), (r*hub*.8, t*.5), (0, t*.5)], m=m, seg=26)
            if bore:
                extr(circ(r*hub*.42, 6), t*.3, (0, 0, t*.45), 'steel', 'xy', b=t*.05)
                for i in range(max(3, spokes)):
                    screw(polar(r*hub*.68, i*TAU/max(3, spokes), t*.5), (0, 0, 1), r*hub*.1, 'steel')


# ---- bodies
def rhull(pts, m, r=.02, sub=1, at_=(0, 0, 0), rot=(0, 0, 0), soft=50):
    """Convex body with edges rounded to radius r. pts are the outer corners."""
    P = np.asarray(pts, float)
    c = P.mean(0)
    d = P-c
    q = c+d*np.maximum(1-r*1.1/np.maximum(np.abs(d), 1e-9), 0)
    return hull((q[:, None]+ico(sub)[0][None]*r).reshape(-1, 3), m, at_, rot, soft=soft)


def rbox(sx, sy, sz, at_=(0, 0, 0), m='oak', rot=(0, 0, 0), r=.02, c=False, sub=1):
    """Box with fully rounded edges; at_ is the middle of its base."""
    r = min(r, .49*min(sx, sy, sz))
    P = [(x*(sx/2-r), y*(sy/2-r), z*(sz/2-r)+(0 if c else sz/2)) for x in (-1, 1) for y in (-1, 1) for z in (-1, 1)]
    return hull((A(P)[:, None]+ico(sub)[0][None]*r).reshape(-1, 3), m, at_, rot, soft=50)


def cushion(w, d, h, at_=(0, 0, 0), m='leather', rot=(0, 0, 0), puff=.5, tufts=None, e=5., nu=22, nv=22, seam=True):
    """Upholstered pad by its centre: superellipse outline, crowned faces, optional (nx, ny) buttoned tufts and piping."""
    with at(*at_, rot=rot):
        T = []
        if tufts:
            nx, ny = tufts
            T = [((i+.5)/nx*2-1, (j+.5)/ny*2-1) for i in range(nx) for j in range(ny)]

        def f(s):
            def g(u, v):
                x, y = u*2-1, v*2-1
                # square to rounded-square map
                k = (abs(x)**e+abs(y)**e)**(1/e)
                q = max(abs(x), abs(y))
                X, Y = (x*q/k, y*q/k) if k > 1e-9 else (0, 0)
                z = h/2*(1-puff+puff*(1-q**4))*(1-q**14)**.5
                for a, b in T:
                    z -= h*.16*math.exp(-(((X-a)*w)**2+((Y-b)*d)**2)/(min(w/tufts[0], d/tufts[1])*.2)**2)
                return X*w/2, Y*d/2*s, s*z
            return g
        for s in sides():
            sheet(f(s), nu, nv, m, 0, soft=80)
        if seam:
            t = np.linspace(0, TAU, 57)[:-1]
            c_, s_ = np.cos(t), np.sin(t)
            k = (np.abs(c_)**e+np.abs(s_)**e)**(-1/e)
            tube(np.c_[c_*k*w/2, s_*k*d/2, 0*t], min(h*.07, .008 if w > .2 else h*.07), m, 6, 0, True)
        for a, b in T:
            ball(min(w/tufts[0], d/tufts[1])*.07, (a*w/2, b*d/2, h*.5-h*.17), m, s=(1, 1, .5), seg=10, rows=6)


def section(w, zb, zt, y, n=28, e=3., crown=0., tuck=0.):
    """Superellipse body section at y between two heights; crown narrows the top, tuck the bottom."""
    t = np.arange(n)*TAU/n
    c, s = np.cos(t), np.sin(t)
    k = 2/e
    x, z = np.sign(c)*np.abs(c)**k, np.sign(s)*np.abs(s)**k
    x = x*np.where(z > 0, 1-crown*z**2, 1-tuck*z**2)
    return np.c_[x*w, np.full(n, y), (zb+zt)/2+z*(zt-zb)/2]


def bodyshell(st, m, sm=5, n=32, e=3., crown=0., tuck=0.):
    """Smooth body from (y, half width, bottom, top[, e, crown, tuck]) stations, front to back."""
    s = spline([(*q, *(e, crown, tuck)[len(q)-4:]) for q in st], sm)
    return loft([section(w, zb, zt, y, n, max(ee, 1.6), cr, tu) for y, w, zb, zt, ee, cr, tu in s], m, soft=60)


def tyre(r, w, R, m='tyre', kind='road', seg=48, lugs=22):
    """Tyre turning about local X, hub radius R."""
    h = r-R
    side = [(R, -w*.4), (R+h*.1, -w*.44), (R+h*.18, -w*.42), (R+h*.5, -w*.5), (R+h*.62, -w*.5), (R+h*.66, -w*.485), (R+h*.86, -w*.45)]
    if kind == 'road':
        top = []
        g = [-.36, -.16, .0, .16, .36]
        for k in g[1:-1]:
            top += [(r, (k-.035)*w), (r-h*.11, (k-.025)*w), (r-h*.11, (k+.025)*w), (r, (k+.035)*w)]
        top = [(r-h*.03, -w*.4), (r, -w*.33)]+top+[(r, w*.33), (r-h*.03, w*.4)]
    else:
        top = [(r-h*.18, -w*.4), (r-h*.12, -w*.2), (r-h*.11, 0), (r-h*.12, w*.2), (r-h*.18, w*.4)]
    lathe(side+top+[(q, -z) for q, z in side[::-1]]+[(R*.97, 0), (R, -w*.4)], m=m, seg=seg, axis='x', soft=40)
    if kind == 'road':
        for i in ring(lugs*2, r-h*.02, axis='x'):
            for s in sides():
                box(w*.17, h*.05, h*.06, (s*w*.38, 0, 0), 'black', (0, 0, s*20), c=True, b=0)
    else:
        for i in ring(lugs, r-h*.07, axis='x'):
            for s in sides():
                o = .5*TAU*r/lugs*(s > 0)
                with at(0, o, -o*o/(2*r)):
                    box(w*.4, TAU*r/lugs*.42, h*.3, (s*w*.24, 0, 0), m, (0, 0, s*16), c=True, b=h*.03)
                    box(w*.07, TAU*r/lugs*.5, h*.42, (s*w*.475, 0, -h*.14), m, c=True, b=h*.02)


def alloy(R, w, side=1, m='steel', spokes=5, split=True, nuts=5, cap='chrome', disc=True, barrel=None):
    """Rim with a stepped lip, tapered spokes, wheel nuts and a brake disc, turning about local X."""
    f = side
    lathe([(R*.9, -w*.42), (R*1.02, -w*.45), (R*1.03, -w*.4), (R*.93, -w*.34), (R*.86, 0), (R*.93, w*.34), (R*1.03, w*.4), (R*1.02, w*.45), (R*.9, w*.42), (R*.82, 0), (R*.9, -w*.42)],
          m=barrel or m, seg=44, axis='x', soft=35)
    for i in ring(spokes, 0, axis='x'):
        for q in (sides() if split else (0,)):
            loft([[(f*w*(x0+.05*b), q*y0+a*wy, z) for a, b in rrect(2, 2, .7, 2)] for z, x0, y0, wy in
                  ((R*.18, .2, R*.05, R*.07), (R*.5, .24, R*.07, R*.05), (R*.91, .33, R*.16, R*.055))], m, sm=3)
    with aim((f*w*.12, 0, 0), (f, 0, 0)):
        lathe([(0, 0), (R*.3, 0), (R*.28, w*.1), (R*.2, w*.17), (0, w*.17)], m=m, seg=26)
        lathe([(R*.12, w*.15), (R*.115, w*.24), (R*.08, w*.27), (0, w*.28)], m=cap, seg=20)
        for i in range(nuts):
            extr(circ(R*.035, 6), w*.05, tuple(polar(R*.19, i*TAU/nuts, w*.155)), 'steel', 'xy', b=0)
    if disc:
        cyl(R*.68, w*.05, (-f*w*.08, 0, 0), 'darksteel', axis='x', seg=36)


def moto_spokes(R, w, n=36, m='chrome', r=.0022, hub=.16):
    for i in range(n):
        a, s = i*TAU/n, 1 if i % 2 else -1
        b = a+(.5 if i % 4 < 2 else -.5)
        rod((s*w*.45, R*hub*math.cos(b), R*hub*math.sin(b)), (s*w*.05, R*.96*math.cos(a), R*.96*math.sin(a)), r, m, seg=5)


def lamp(p, n, r, bezel='chrome', glow='glow#fff6d8*1.6', depth=.5, ribs=True):
    """Round headlamp with a stepped bezel, reflector, bulb and lens."""
    with aim(p, n):
        lathe([(0, -r*depth), (r*.5, -r*depth*.9), (r*.92, -r*depth*.2), (r, 0), (r*1.08, r*.06), (r*1.1, r*.16), (r*1.02, r*.24), (r*.9, r*.24), (r*.88, r*.12), (r*.5, -r*depth*.3), (0, -r*depth*.4)], m=bezel, seg=32)
        cyl(r*.86, r*.04, (0, 0, r*.02), glow, seg=28, b=0)
        if ribs:
            for i in range(-3, 4):
                x = i*r*.22
                box(r*.03, 2*math.sqrt(max(.01, (.84*r)**2-x*x)), r*.05, (x, 0, r*.05), 'white', b=0)
        lathe([(r*.89, 0), (r*.6, r*.1), (0, r*.15)], (0, 0, r*.16), 'glass', 28, soft=80)


def drape(prof, m, folds=14, amp=.06, seg=120, at_=(0, 0, 0), flat=.8, a0=0., a1=TAU, t=.008, sm=4, seed=3, grow=1.):
    """Hanging cloth round an axis from (radius, z) stations, top first, with irregular folds that deepen downward."""
    q = spline(prof, sm)
    g = np.random.default_rng(seed)
    ph, am = g.uniform(0, TAU, 5), g.uniform(.5, 1, 5)
    k = np.linspace(0, 1, len(q))
    n = len(q)-1

    def f(u, v):
        r, z = np.interp(v, k, q[:, 0]), np.interp(v, k, q[:, 1])
        a = a0+(a1-a0)*u
        w = sum(am[i]*math.sin((folds+(-2, 0, 0, 1, 3)[i])*a+ph[i]+v*(.6*i-1)) for i in range(5))/3
        r = r*(1+amp*w*v**grow)
        return r*math.sin(a), -flat*r*math.cos(a), z+.15*amp*r*w*v
    full = abs(a1-a0) > 6.28
    return sheet(f, seg, n, m, t, at_, soft=80) if not full else sheet(lambda u, v: f(u*.99999, v), seg, n, m, t, at_, soft=80)


def mossy(pts, r, m='leaf', tint=('#3c5a22', '#93ad4c'), n=9, h=.035):
    for p in pts:
        blob(r*rand(.7, 1.2), p, m, (1, 1, .25), n=.3, freq=4, sub=2, tint=tint)
        for _ in range(n):
            a, q = rand(0, TAU), r*math.sqrt(rand(0, .7))
            tuft(3, h*rand(.6, 1.2), h*.12, h*.2, at_=(p[0]+q*math.cos(a), p[1]+q*math.sin(a), p[2]+r*.12), tint=tint, seg=2)


def rubble(n, w, d, lo, hi, mats, at_=(0, 0, 0), bias=0.):
    """Broken pieces scattered over a w by d patch, small ones last."""
    for i in range(n):
        k = hi*(lo/hi)**(i/max(1, n-1))
        x, y = rand(-.5, .5)*w, rand(-.5, .5)*d
        rock(k*rand(.8, 1.4), k*rand(.7, 1.1), k*rand(.45, .8), (at_[0]+x, at_[1]+y, at_[2]-k*.06), pick(*mats), (rand(-12, 12), rand(-12, 12), rand(0, 360)), sub=1 if k < hi*.5 else 2, cuts=9)


def smoke(pts, r, m='plaster#5a5a60', seed=1, n=4):
    """Billowing column: overlapping lumps growing along a path."""
    P = path(pts, len(r))
    for i, (p, q) in enumerate(zip(P, r)):
        for k in range(n):
            a = k*TAU/n+i*1.1
            blob(q*rand(.75, 1), p+A((math.cos(a), math.sin(a), rand(-.4, .4)))*q*.5, m, n=.09, freq=4, sub=2, soft=90)


def archway(w, h, n=12):
    """Doorway outline standing on z = 0 with a round head; h is the full height."""
    r = w/2
    return np.vstack([[(-r, 0), (r, 0)], arc(r, 0, 180, n, 0, h-r)])


def surround(w, h, f, d, m, at_=(0, 0, 0), blocks=9, n=12):
    """Arched stone surround of width f with proud voussoirs and a keystone, on a wall facing -Y."""
    with at(*at_):
        o, i = archway(w+2*f, h+f, n), archway(w, h, n)
        i = i.copy()
        i[:2, 1] = -.001
        o = np.vstack([o[1:], o[:1], i[:1], i[1:][::-1]])
        extr(o, d, m=m, b=min(f, d)*.12)
        for k in range(blocks):
            a = math.pi*(k+.5)/blocks
            big = 1.35 if k == blocks//2 else 1.08
            with at((w/2+f*.5)*math.cos(a), 0, h-w/2+(w/2+f*.5)*math.sin(a), (0, 90-math.degrees(a), 0)):
                box(w*.5*math.pi/blocks*1.25, d*big*1.12, f*big, m=m, c=True, b=f*.07, taper=(1.12, 1))
        for s in sides():
            for k in range(max(1, int((h-w/2)/(f*1.6)))):
                box(f*(1.12 if k % 2 else 1.3), d*1.12, f*1.5, (s*(w/2+f*.5), 0, k*f*1.6), m, b=f*.07)


# ---- organic forms with colour in the vertices
def ramp(k, *cols):
    """Colours for shares k in 0..1 along evenly spaced hex stops."""
    C = A([lin(c) for c in cols])
    k = np.clip(np.asarray(k, float), 0, 1)
    s = np.linspace(0, 1, len(C))
    return np.stack([np.interp(k, s, C[:, i]) for i in range(3)], -1)


def paint(p, fn):
    """Colour a part's vertices from fn(local positions) -> rows of linear rgb."""
    p.tint = np.clip(fn(p.local if len(p.local) == len(p.V) else p.V), 0, 1)
    if '#' not in p.mat:
        p.mat += '#ffffff'
    return p


def sweep(P, rad, m, seg=14, col=None, flat=1., up=None, caps=True, soft=70):
    """Skin a path with a section whose radius and colour vary: rad(t, a) and col(t, a) take arrays of share and angle."""
    P = np.asarray(P, float)
    n = len(P)
    T = np.gradient(P, axis=0)
    T /= np.maximum(np.linalg.norm(T, axis=1), 1e-9)[:, None]
    u = unit(np.cross(T[0], up if up is not None else ((0, 0, 1) if abs(T[0][2]) < .9 else (0, 1, 0))))
    U = []
    for t in T:
        u = unit(np.cross(t, up)) if up is not None else unit(u-t*(u @ t))
        U.append(u)
    U = A(U)
    W = np.cross(T, U)
    t, a = np.meshgrid(np.linspace(0, 1, n), np.arange(seg)*TAU/seg, indexing='ij')
    R = rad(t, a) if callable(rad) else np.interp(t, np.linspace(0, 1, np.size(rad)), np.atleast_1d(rad))
    V = P[:, None]+(R*np.cos(a))[..., None]*U[:, None]+flat*(R*np.sin(a))[..., None]*W[:, None]
    C = col(t, a) if col else None
    i, j = np.meshgrid(np.arange(n-1), np.arange(seg), indexing='ij')
    p, q, r, s = i*seg+j, i*seg+(j+1) % seg, (i+1)*seg+(j+1) % seg, (i+1)*seg+j
    F = np.stack([np.stack([p, q, r], -1), np.stack([p, r, s], -1)], 2).reshape(-1, 3)
    V = V.reshape(-1, 3)
    if C is not None:
        C = C.reshape(-1, 3)
    if caps:
        V = np.vstack([V, P[0], P[-1]])
        j = np.arange(seg)
        F = np.vstack([F, np.c_[0*j+n*seg, (j+1) % seg, j], np.c_[0*j+n*seg+1, (n-1)*seg+j, (n-1)*seg+(j+1) % seg]])
        if C is not None:
            C = np.vstack([C, C[:seg].mean(0), C[-seg:].mean(0)])
    return emit(V, F, m, soft=soft, tint=C)


def blades(specs, m='leaf', cols=('#3f6a26', '#9ab04a'), nu=6, soft=70, thick=0.):
    """Many leaves in one mesh. Each spec is (root, direction, up, length, width, droop, ruffle)."""
    V, F, C = [], [], []
    u = np.linspace(0, 1, nu+1)
    for p, d, up, L, w, droop, ruf in specs:
        d = unit(d)
        s = unit(np.cross(d, up))
        n = np.cross(s, d)
        ph = rand(0, TAU)
        half = w/2*np.sin(np.pi*np.clip(u*.94+.05, 0, 1))**.7
        half[-1] = w*.02
        mid = A(p)+u[:, None]*L*d-(droop*L*u**2)[:, None]*A((0, 0, 1))
        k0 = len(V)*0+sum(len(x) for x in V)
        for e in (-1, 0, 1):
            V.append(mid+(e*half)[:, None]*s+n*((abs(e)*(ruf*w*np.sin(u*17+ph+e)+.12*half)))[:, None])
            C.append(ramp(np.clip(.15+.7*u+(.12 if e else -.1)+rand(-.1, .1), 0, 1), *cols))
        k = nu+1
        for e in range(2):
            i = np.arange(nu)
            a, b = k0+e*k+i, k0+(e+1)*k+i
            F.append(np.vstack([np.c_[a, a+1, b+1], np.c_[a, b+1, b]]))
    return emit(np.vstack(V), np.vstack(F), m, soft=71 if soft == 70 else soft, tint=np.vstack(C))  # 71 tells thin() to leave it


def barnacles(pts, r, m='bone'):
    for p, n in pts:
        q = r*rand(.6, 1.2)
        with aim(p, n, rand(0, 90)):
            lathe([(q, -q*.3), (q*.75, q*.55), (q*.45, q*.8), (q*.35, q*.7), (q*.25, q*.3), (0, q*.3)], m=m, seg=10, flute=(5, .08), soft=40)


def reef_fish(at_, yaw=0., L=.2, body=('#f07820', '#ffa040'), band='#f8f4ec', edge='#15151a', bands=((.27, .035), (.52, .05), (.8, .03)), fin='#f08a28', deep=.42, tilt=0.):
    """Small fish facing -Y with colour bands, rayed fins, gill cover and eyes."""
    with at(*at_, rot=(tilt, 0, yaw), s=L):
        n, k = 28, 16
        t = np.linspace(0, 1, n)
        h = deep*.5*np.interp(t, [0, .06, .2, .38, .6, .8, .9, 1], [.12, .42, .85, 1, .82, .42, .27, .3])
        w = h*np.interp(t, [0, .3, .7, 1], [.8, .52, .42, .16])
        a = np.arange(k)*TAU/k
        V = np.stack([w[:, None]*np.cos(a), np.repeat((t-.5)[:, None], k, 1), h[:, None]*np.sin(a)], -1)
        q = loft(V, 'scale')

        def col(p):
            y = p[:, 1]+.5
            c = ramp(.5+p[:, 2]/deep, *body[::-1])
            y = y+.05*np.cos(p[:, 2]/deep*5)
            for b, hw in bands:
                d = np.abs(y-b)
                c = np.where((d < hw+.018)[:, None], lin(edge), c)
                c = np.where((d < hw)[:, None], lin(band), c)
            return c
        paint(q, col)

        def fan(o, d0, d1, l, wv=.03, nr=9):
            """Rayed fin fanning from o between two directions in the local YZ plane."""
            def f(u, v):
                d = unit(A(d0)*(1-u)+A(d1)*u)
                return A(o[0])*(1-u)+A(o[1])*u+d*l*v*(1+.1*math.cos(u*math.pi*nr*2))*(.75+.4*math.sin(u*math.pi))+A((wv*v*math.sin(u*9), 0, 0))
            p = sheet(f, nr*3, 4, 'leaf', .006, soft=70)
            v_ = np.r_[np.repeat(np.linspace(0, 1, 5), nr*3+1), np.repeat(np.linspace(0, 1, 5), nr*3+1)]
            c = ramp(v_*.8+.1, body[0], fin)
            c[v_ > .95] = lin(edge)
            p.tint, p.mat = c, 'leaf#ffffff'
        zt = lambda y: float(np.interp(y, t, h))
        fan(((0, -.22, zt(.28)*.95), (0, .27, zt(.77)*.9)), (0, .1, 1), (0, .8, .7), .13)
        fan(((0, .06, -zt(.56)*.95), (0, .27, -zt(.77)*.9)), (0, .3, -1), (0, .9, -.6), .12)
        fan(((0, .47, .05), (0, .47, -.05)), (0, 1, .75), (0, 1, -.75), .22)
        for s in sides():
            fan(((s*w[9]*.95, -.17, -.02), (s*w[9]*.95, -.16, -.09)), (s*.6, .8, .25), (s*.6, .7, -.5), .15, 0, 6)
            fan(((s*.03, -.1, -zt(.4)*.93), (s*.03, -.03, -zt(.47)*.93)), (s*.2, .3, -1), (s*.2, .8, -.8), .14, 0, 5)
            x = float(np.interp(.12, t, w))
            with aim((s*x*.86, -.385, deep*.1), (s, -.25, .1)):
                ball(.036, m='gloss#f4e8c0', s=(1, 1, .5), seg=14, rows=8)
                ball(.024, (0, 0, .009), 'gloss#101014', s=(1, 1, .6), seg=12, rows=8)
            tube([(s*float(np.interp(.24, t, w))*.99*math.cos(b), -.26+.035*math.cos(b*1.0), .8*zt(.24)*math.sin(b)) for b in np.linspace(-1.0, 1.0, 7)], .005, 'gloss'+edge, 6, 2)
        tube([(-.03, -.488, -.028), (0, -.508, -.022), (.03, -.488, -.028)], .008, 'skin#c86a30', 7, 3)


def seabed(w, d, h, m='stone#6f7a78', seed=1, bumps=3, sub=3):
    """Reef rock with a spread of smaller stones and barnacles round its foot."""
    rock(w, d, h, (0, 0, -h*.15), m, seed=seed, sub=sub)
    for i in range(bumps):
        a = i*TAU/bumps+seed
        rock(w*.3, d*.28, h*rand(.5, .8), (w*.42*math.cos(a), d*.42*math.sin(a), -h*.08), m, seed=seed+i+5, sub=2)


# ---- weathering, wire and fire
def weather(p, c, amt=.5, lim=None, rust=('#5a2c18', '#8a4a24'), seed=2, f=3., streak=True, m='enamel'):
    """Colour a part as old paint with rust breaking through, more toward its lower edge."""
    from forge import refine
    if lim:
        refine(p, lim, 5000)
    V = p.V
    q = V*[1, 1, .45 if streak else 1]*f
    n = .5+.36*waves(q, 1.3, seed)+.2*waves(q, 4.1, seed+1)
    z = (V[:, 2]-V[:, 2].min())/max(np.ptp(V[:, 2]), 1e-6)
    k = np.clip((n+.35*(1-z)-(1.12-amt))*4.5, 0, 1)[:, None]
    tone = (lin(c)*(.86+.22*np.clip(n, 0, 1))[:, None])
    p.tint = np.clip(tone*(1-k)+ramp(.5+.5*waves(q, 6, seed+2), *rust)*k, 0, 1)
    p.mat = m+'#ffffff'
    return p


def corrugated(w, h, at_=(0, 0, 0), c='#6f7f80', n=9, amt=.5, rot=(0, 0, 0), seed=1, t=.006, torn=.04, d=.016, axis='z'):
    """Corrugated iron panel standing on its base, with a ragged top."""
    g = np.random.default_rng(seed)
    e = g.uniform(-torn, torn, 60)
    bend = g.uniform(-.03, .03)

    def f(u, v):
        x = (u-.5)*w
        top = h+np.interp(u*20, range(60), e)*(v > .9)
        return x, d*math.sin(u*n*TAU)+bend*v*v, top*v
    return weather(sheet(f, n*8, 10, 'enamel', t, at_, rot, soft=50), c, amt, seed=seed)


def barbed(pts, r=.0035, step=.14, m='rust#7a6a5c', barb=.03):
    P = path(pts, 60)
    tube(P, r, m, 5, 0)
    L = float(np.linalg.norm(np.diff(P, axis=0), axis=1).sum())
    for q in path(pts, max(3, int(L/step)))[1:-1]:
        for _ in range(2):
            d = unit(S.rng.normal(size=3))
            tube([q-d*barb, q, q+d*barb], [r*.2, r*.9, r*.2], m, 4, 0)


def fire(h, r, at_=(0, 0, 0), n=9, seed=1):
    """Licking flames: hot cores inside curling tongues, with loose sparks above."""
    g = np.random.default_rng(seed)
    with at(*at_):
        for i in range(n):
            a, q = i*2.4, r*.8*math.sqrt((i+.3)/n)
            k = (1.1-.75*(q/r)**1.5)*g.uniform(.75, 1.1)
            x, y = q*math.cos(a), q*math.sin(a)
            b, c = g.uniform(-.3, .3, 2)*r
            P = path([(x, y, 0), (x*1.12+b*.3, y*1.12, h*.22*k), (x*.85-b, y*.85+c, h*.55*k), (x*.5+b, y*.5-c*.6, h*.82*k), (x*.4+b*1.7, y*.4, h*k)], 16)
            w = r*(.42 if i < 3 else .3)
            tw = g.uniform(0, 6)
            for s, m, z in ((1., 'glow#ff5a10*1.3' if i % 2 else 'glow#ff7a18*1.5', 1.), (.62, 'glow#ffc040*1.9', .72)):
                sweep(P[:int(16*z)] if z < 1 else P, lambda t, a_, s=s: w*s*np.interp(t, [0, .12, .3, .6, 1], [.55, .95, 1, .5, .02])*(1+.22*np.cos(a_*2+tw+t*4)), m, 10)
        for _ in range(12):
            z = g.uniform(.7, 1.5)*h
            ball(r*g.uniform(.015, .04), (g.uniform(-.9, .9)*r, g.uniform(-.9, .9)*r, z), 'glow#ffb040*2', s=(1, 1, 1.5), seg=6, rows=4)


def log(a, b, r, m='bark#4a3828', end='wood#b48a58', charred=False):
    a, b = A(a, float), A(b, float)
    P = path([a, (a+b)/2+S.rng.normal(0, r*.25, 3), b], 7)
    ph = rand(0, 6)
    sweep(P, lambda t, q: r*(1+.08*np.sin(q*3+ph)+.05*np.sin(q*7+t*9)), 'bark#1c1614' if charred else m, 12)
    if not charred:
        for p, d in ((a, a-b), (b, b-a)):
            with aim(p+unit(d)*r*.02, d):
                cyl(r*.86, r*.04, m=end, seg=12, b=0)
                for k in (.3, .55, .75):
                    torus(r*k, r*.012, (0, 0, r*.045), 'wood#7a5634', seg=14, seg2=4)


def skull(at_, s=1., yaw=0., m='bone#e4dac2', horns=False):
    """Human skull by the middle of its cranium, facing -Y."""
    with at(*at_, rot=(0, 0, yaw), s=s):
        sdf([((0, .015, .02), None, (.072, .088, .072)), ((0, -.05, -.02), None, (.056, .04, .045)), ((0, -.066, -.062), None, (.032, .028, .03))]
            + [((q*.048, -.045, -.028), (q*.062, .0, -.03), .012, .01) for q in sides()], .012, 44, m,
            cuts=[((q*.027, -.088, -.012), None, (.0195, .034, .0185)) for q in sides()]+[((0, -.096, -.046), None, (.009, .026, .015)), ((0, .01, -.09), None, (.035, .05, .035))])
        for q in sides():
            ball(.017, (q*.027, -.062, -.012), 'black', seg=12, rows=8)
        for i in range(8):
            a = (i-3.5)*.23
            box(.0072, .007, .013, (.034*math.sin(a), -.06-.03*math.cos(a), -.088), m, (0, 0, math.degrees(a)), b=.002)
        # jaw
        tube([(-.052, -.005, -.045), (-.046, -.03, -.095), (-.022, -.078, -.112), (.022, -.078, -.112), (.046, -.03, -.095), (.052, -.005, -.045)], [.007, .011, .013, .013, .011, .007], m, 10, 4)
        for i in range(8):
            a = (i-3.5)*.22
            box(.0066, .006, .012, (.032*math.sin(a), -.056-.03*math.cos(a), -.104), m, (0, 0, math.degrees(a)), b=.0018)


def ragged(w, h, step, seed=1, jag=.5):
    """Broken upper edge from (0, 0) to (w, 0) in brick steps; h(x share) gives the mean height."""
    g = np.random.default_rng(seed)
    out, x = [], 0.
    while x < w-1e-6:
        x1 = min(w, x+step*g.choice([1, 1.5, 2]))
        z = max(step*.5, round((h((x+x1)/2/w)+g.uniform(-jag, jag)*step)/(step*.5))*step*.5)
        if out and abs(out[-1][1]-z) < 1e-6:
            out[-1] = (x1, z)
        else:
            out += [(x, z), (x1, z)]
        x = x1
    return out


def bag(w, d, h, at_=(0, 0, 0), m='canvas#a89468', rot=(0, 0, 0), tie=True):
    """Filled sack lying flat, tied at one end."""
    with at(*at_, rot=rot):
        def f(s):
            def g(u, v):
                x, y = u*2-1, v*2-1
                k = max(0, 1-abs(x)**4)*max(0, 1-abs(y)**3.2)
                return x*w/2*(1-.09*y*y), y*d/2*(1-.12*x*x), h/2+s*h/2*k**.45*(1+.05*math.sin(x*7+y*5))
            return g
        for s in sides():
            sheet(f(s), 14, 10, m, 0, soft=80)
        if tie:
            tube([(-w*.5, -d*.42, h*.5), (-w*.53, 0, h*.5), (-w*.5, d*.42, h*.5)], h*.05, 'rope', 6, 3)


def garment(c, L=.72, w=.42, t=.05, sleeve=.5, m='cloth', collar=True, buttons=None, seed=1, hang=1., flare=1.):
    """Shirt, jacket or coat on a hanger: shoulders at z = 0, width along X, front at -Y."""
    M = m+c
    g = np.random.default_rng(seed)
    p1, p2 = g.uniform(0, 6, 2)

    def body(u, v):
        a = u*TAU
        z = -L*v
        hw = w/2*np.interp(v, [0, .05, .16, .3, .55, 1], [.32, .72, .9, .84, .86, .97*flare])
        th = t*np.interp(v, [0, .06, .2, 1], [.35, .6, 1, 1.15])
        f = .013*v*math.sin(a*6+p1+v*2)+.008*v*math.sin(a*11+p2)
        x = np.sign(math.cos(a))*abs(math.cos(a))**.75*(hw+f)
        return x, (th*.5+f*1.4)*math.sin(a), z-.09*w*(abs(x)/(w*.5))**1.6*max(0, 1-v*4)
    sheet(body, 56, 18, M, .003, soft=80)
    for s in sides() if sleeve else ():
        P = path([(s*w*.40, 0, -.035), (s*w*.53, .004, -.1), (s*w*.585, .0, -.1-sleeve*.55), (s*w*.575, -.012, -.08-sleeve)], 18)
        sweep(P, lambda q, a: t*np.interp(q, [0, .12, .6, 1], [.62, .85, .7, .6])*(1+.09*np.sin(a*4+q*13+p1)+.06*np.sin(q*34)), M, 14, flat=1.35)
        sweep(P[-2:]-[0, 0, .0], [t*.66, t*.66], M, 14, flat=1.35)
    if collar:
        for s in sides():
            sheet(lambda u, v, s=s: (s*(.012+.052*u), -t*.32-.012*v+.03*u, .012-.018*u-.045*v*(1-.35*u)), 6, 4, M, .004)
        sheet(lambda u, v: (.062*math.cos(math.pi*u), .018+.018*math.sin(math.pi*u), .012-.035*v), 12, 2, M, .004)
    if buttons:
        for k in range(5):
            z = -L*(.14+.17*k)
            ball(.0065, (0, -t*.62-.004*k, z), buttons, s=(1, .35, 1), seg=10, rows=6)
        tube([(.012, -t*.56, -L*.05), (.014, -t*.6, -L*.5), (.014, -t*.64, -L*.98)], .0022, M, 5, 3)


def hanger(w=.4, m='wood#c79a63'):
    tube([(0, 0, .0), (0, 0, .045), (.022, 0, .07), (.012, 0, .1), (-.012, 0, .1), (-.02, 0, .085)], .0022, 'chrome', 7, 5)
    tube([(-w*.5, 0, -.055), (-w*.3, 0, -.02), (0, 0, .004), (w*.3, 0, -.02), (w*.5, 0, -.055)], [.007, .009, .011, .009, .007], m, 10, 4, flat=.7)


# ---- triangle budget
def thin(target=22000):
    """Bring a finished model near a triangle budget by simplifying its densest parts, keeping form, colour and seams."""
    import bpy
    ps = S.parts
    n = A([len(p.F) for p in ps], float)
    target = max(15000, target-450*max(0, len({p.mat for p in ps})-12))  # many materials cost file size too
    if n.sum() <= target:
        return
    span = A([max(float(np.linalg.norm(np.ptp(p.V, axis=0))), 1e-6) for p in ps])
    area = A([np.linalg.norm(np.cross(p.V[p.F[:, 1]]-p.V[p.F[:, 0]], p.V[p.F[:, 2]]-p.V[p.F[:, 0]]), axis=1).sum()/2 for p in ps])
    w = (np.maximum(area, 1e-9)*span**.6)**.42
    # wires and ropes lose their run long before they look too fine
    low = np.minimum(n, np.maximum(n*np.where(area < .06*span*span, .5, .16), 24))
    # patterns painted into the points need the points
    fancy = A([isinstance(p.tint, np.ndarray) and float(np.std(p.tint, axis=0).max()) > .13 for p in ps])
    low = np.where(fancy, np.maximum(low, np.minimum(n, 4200)*.75), low)
    low = np.where([p.soft == 71 or getattr(p, 'uv', None) is not None for p in ps], n, low)  # small food, letters and pictures stay whole
    a, b = 0., 1e9
    for _ in range(70):
        c = (a+b)/2
        if np.clip(c*w, low, n).sum() > target:
            b = c
        else:
            a = c
    goal = np.clip(a*w, low, n)
    seen_ = {}
    for p, k, g in zip(ps, n, goal):
        if g > k*.93 or k < 40 or p.block or p.edge is not None:
            continue
        L = p.local if len(p.local) == len(p.V) else p.V
        T = p.tint if isinstance(p.tint, np.ndarray) and len(p.tint) == len(p.V) else None
        key = (np.round(L, 5).tobytes(), p.F.tobytes(), round(g/k, 2), T is None or T.tobytes())
        if key not in seen_:
            me = bpy.data.meshes.new('t')
            me.from_pydata(L.tolist(), [], p.F.tolist())
            ob = bpy.data.objects.new('t', me)
            bpy.context.collection.objects.link(ob)
            md = ob.modifiers.new('d', 'DECIMATE')
            md.ratio, md.use_collapse_triangulate = g/k, True
            dg = bpy.context.evaluated_depsgraph_get()
            e = ob.evaluated_get(dg).to_mesh()
            V = np.empty(len(e.vertices)*3, np.float32)
            e.vertices.foreach_get('co', V)
            F = np.empty(len(e.polygons)*3, np.int32)
            e.polygons.foreach_get('vertices', F) if len(e.loops) == len(F) else None
            bpy.data.objects.remove(ob)
            bpy.data.meshes.remove(me)
            V, F = V.reshape(-1, 3).astype(float), F.reshape(-1, 3).astype(int)
            tint = None
            if T is not None and len(V):
                from mathutils.kdtree import KDTree
                kd = KDTree(len(L))
                for i, v in enumerate(L.tolist()):
                    kd.insert(v, i)
                kd.balance()
                tint = np.empty((len(V), 3))
                for i, v in enumerate(V.tolist()):
                    q = kd.find_n(v, 3)
                    s = A([1/(d+1e-7) for _, _, d in q])
                    tint[i] = (T[[j for _, j, _ in q]]*s[:, None]).sum(0)/s.sum()
            seen_[key] = V, F, tint
        V, F, tint = seen_[key]
        if len(F) < 4:
            continue
        # the part's own placement, recovered from its points
        c0 = L.mean(0)
        if p.local is L:
            M = np.linalg.lstsq(np.c_[L-c0, np.ones(len(L))], p.V, rcond=None)[0]
            p.V = np.c_[V-c0, np.ones(len(V))] @ M
        else:
            p.V = V
        p.local, p.F = V, F.copy()
        if tint is not None:
            p.tint = tint


def asset(theme, name, genres, words='', target=36000):
    """Register a builder whose result is brought to a triangle budget."""
    from forge import asset as register

    def wrap(fn):
        def build():
            fn()
            if S.size and (S.lean >= 4 or sum(len(p.F) for p in S.parts) < 90000):
                thin(target)
        build.__module__ = fn.__module__
        register(theme, name, genres, words)(build)
        return fn
    return wrap


def pad(r, m='gunmetal', glow='#3ac8ff', seg=8, h=.05):
    """Machined pickup base: stepped foot, lit segments, a dark dish and screws."""
    lathe([(0, 0), (r*.96, 0), (r, h*.12), (r, h*.38), (r*.95, h*.5), (r*.9, h*.52), (r*.885, h*.42), (r*.845, h*.42), (r*.83, h*.52), (r*.8, h*.95), (r*.76, h), (r*.62, h), (r*.6, h*.8), (0, h*.78)], m=m, seg=56, soft=35)
    lathe([(r*.888, h*.43), (r*.888, h*.5), (r*.842, h*.5), (r*.842, h*.43)], m='glow'+glow+'*1.8', seg=56)
    lathe([(r*.5, h*.77), (r*.5, h*.83), (r*.47, h*.83), (r*.47, h*.77)], m='glow'+glow+'*1.6', seg=44)
    lathe([(0, h*.77), (r*.3, h*.77), (r*.28, h*.9), (r*.2, h*.95), (0, h*.95)], m='steel', seg=32)
    for i in range(seg):
        a = i*TAU/seg+.2
        with at(0, 0, 0, (0, 0, math.degrees(a))):
            box(r*.09, r*.16, h*.3, (r*.94, 0, h*.3), m, b=h*.05)
            screw((r*.69, 0, h), (0, 0, 1), r*.022, 'steel')
            box(r*.1, r*.03, h*.03, (r*.69, r*.2, h*.985), 'black', b=0)


def band_text(t, r, z, h, m='white', d=.002, step=.72, a0=0.):
    """Lettering bent round a cylinder about Z, readable from -Y."""
    w = h*step/r
    for i, q in enumerate(t):
        a = a0+(i-(len(t)-1)/2)*w
        with at(r*math.sin(a), -r*math.cos(a), z, (0, 0, math.degrees(a))):
            text(q, h, (0, 0, 0), m, t=d)


# ---- lettering
_LETTERS = {}


def _letter(c, w):
    """Outline and holes of one glyph on its 4 by 6 grid, strokes merged; w is the stroke width in grid units."""
    import manifold3d as mf
    from families import GLYPH
    if (c, w) not in _LETTERS:
        shapes = []
        for st in GLYPH.get(c, '').split():
            p = [A((int(st[i]), int(st[i+1])), float) for i in range(0, len(st)-1, 2)]
            if len(p) > 2 and np.allclose(p[0], p[-1]):
                p = p+[p[1]]
            for a, b in zip(p, p[1:]):
                d = unit(b-a)*w/2
                n = A((-d[1], d[0]))
                shapes.append(mf.CrossSection([A([a-n, b-n, b+n, a+n])]))
            ends = (0, len(p)-1)
            for i, q in enumerate(p):
                k = 8 if i not in ends else 4
                t = np.arange(k)*TAU/k+math.pi/k
                if i in ends:
                    d = unit((p[1]-p[0]) if i == 0 else (p[-1]-p[-2]))
                    t = t+math.atan2(d[1], d[0])
                r = w/2/math.cos(math.pi/k)
                shapes.append(mf.CrossSection([np.c_[q[0]+r*np.cos(t), q[1]+r*np.sin(t)]]))
        out = []
        if shapes:
            u = shapes[0]
            for q in shapes[1:]:
                u = u+q
            for part in u.simplify(.02).decompose():
                P = sorted((np.asarray(x, float) for x in part.to_polygons()), key=lambda x: -abs(area2(x)))
                out.append((P[0], P[1:]))
        _LETTERS[c, w] = out
    return _LETTERS[c, w]


def text(s, h, at_=(0, 0, 0), m='white', rot=(0, 0, 0), t=None, w=None):
    """Raised lettering with merged strokes, facing -Y, centred on x with its foot at at_. h is the capital height."""
    t = t or h*.12
    k = h/6
    w = round((w or h*.15)/k, 3)
    adv = {'I': 2.6, ' ': 3., '1': 4., '!': 2.6, 'M': 6.2, 'W': 6.2}
    x = -sum(adv.get(c, 5.6) for c in s)*k/2
    with at(*at_, rot=rot):
        for c in s:
            a = adv.get(c, 5.6)*k
            for o, hs in _letter(c, w):
                extr(o*k+[x+(a-4*k)/2, 0], t, (0, 0, 0), m, b=0, holes=[q*k+[x+(a-4*k)/2, 0] for q in hs], soft=71)
            x += a


# ---- plants and ground
def turf(w, d, h, seed=1, cols=('#3f5a26', '#6f8f3c'), n=90, L=.2, hole=None, edge='#5a4430', res=26, tips=('#35521f', '#a8c45c')):
    """Mound of ground with an earth rim and grass blades; returns the surface height function."""
    def z(x, y):
        r = math.hypot(x/w, y/d)
        return h*max(0, 1-r**3)*(1+.18*math.sin(x*3.1/w+seed)*math.cos(y*2.7/d+seed*2))

    def f(u, v):
        a = u*TAU
        q = v*(1+.06*math.sin(a*3+seed)+.04*math.sin(a*7+seed*3))
        x, y = w*q*math.cos(a), d*q*math.sin(a)
        return x, y, z(x, y) if v < 1 else 0.
    p = sheet(f, res*2, max(6, res//2), 'soil', 0, soft=80)
    paint(p, lambda P: np.where((np.hypot(P[:, 0]/w, P[:, 1]/d) > .93)[:, None], lin(edge), ramp(.5+.5*waves(P/max(w, d), 7, seed), *cols)))
    g = np.random.default_rng(seed+90)
    B = []
    for i in range(n*3):
        a, r = i*2.39996, .96*math.sqrt((i+.5)/(n*3))
        x, y = w*r*math.cos(a), d*r*math.sin(a)
        if hole and hole(x, y):
            continue
        B.append(((x+g.uniform(-.04, .04)*w, y+g.uniform(-.04, .04)*d, z(x, y)-.01), (g.uniform(-.5, .5), g.uniform(-.5, .5), 1), (math.cos(i), math.sin(i), .2), L*g.uniform(.5, 1.15), L*.075, .3, .12))
    if B:
        blades(B, cols=tips, nu=3)
    return z


def crown(tips, r, n, L, W, cols, seed=1, m='leaf', droop=.25):
    """Leaves in clusters round branch tips, darker inside; tips are (x, y, z) points."""
    g = np.random.default_rng(seed)
    T = A([t[:3] if len(t) > 2 and np.ndim(t[0]) == 0 else t[0] for t in tips], float)
    c = T.mean(0)
    B = []
    for t in T:
        for _ in range(n):
            d = unit(g.normal(size=3))
            q = t+d*r*g.uniform(.3, 1)**.6*A((1, 1, .75))
            o = unit((q-c)*A((1, 1, .8))+d*r*.8+[0, 0, .25])
            f = unit(o+g.normal(size=3)*.55+[0, 0, -droop])
            B.append((q, f, o, L*g.uniform(.75, 1.25), W, .35, droop))
    return blades(B, cols=cols, nu=2)


# ---- hard-surface science fiction
def slabs(rings, m, sm=0, soft=35, b=0):
    """Hull through outlines given as (z, [(x, y), ...]); all outlines need the same number of points."""
    return loft([np.c_[A(o, float), np.full(len(o), z)] for z, o in rings], m, sm=sm, soft=soft)


def panel(w, h, t, at_=(0, 0, 0), m='metal', r=.02, screws=True, inset_=0., sm='steel'):
    """Chamfered plate in the local XZ plane, centred, its face toward -Y, with corner screws."""
    x, y, z = at_
    c = r*.9
    o = A([(-w/2+c, -h/2), (w/2-c, -h/2), (w/2, -h/2+c), (w/2, h/2-c), (w/2-c, h/2), (-w/2+c, h/2), (-w/2, h/2-c), (-w/2, -h/2+c)])
    extr(o+[0, z], t, (x, y, 0), m, b=min(t*.35, r*.3))
    if screws:
        for i in sides():
            for j in sides():
                screw((x+i*(w/2-r*1.3), y-t/2, z+j*(h/2-r*1.3)), r=min(r*.32, .008), m=sm)


def vent(w, h, n, at_=(0, 0, 0), m='gunmetal', d=.02):
    """Louvred grille in the local XZ plane facing -Y."""
    x, y, z = at_
    extr(rrect(w, h, min(w, h)*.12, 3), d, (x, y, z), m, b=d*.2, holes=[rrect(w*.86, h*.82, min(w, h)*.05, 2)])
    box(w*.88, d*.3, h*.84, (x, y+d*.3, z-h*.42), 'black', b=0)
    for i in range(n):
        box(w*.86, d*.8, h*.82/n*.5, (x, y, z-h*.41+h*.82*(i+.5)/n), m, (32, 0, 0), c=True, b=0)


def screen(w, h, at_=(0, 0, 0), c='#3ad8ff', seed=1, rot=(0, 0, 0), frame='gunmetal'):
    """Lit display facing -Y: bezel, dark glass, graph, bars and text rows."""
    g = np.random.default_rng(seed)
    with at(*at_, rot=rot):
        extr(rrect(w, h, min(w, h)*.08, 3), .02, m=frame, b=.003)
        extr(rrect(w*.92, h*.88, min(w, h)*.05, 3), .004, (0, -.0105, 0), 'gloss#071018', b=0)
        y = -.0135
        t = np.linspace(0, 1, 18)
        tube(np.c_[-w*.42+t*w*.46, np.full(18, y), h*.12+h*.16*np.sin(t*9+seed)*(.4+t*.6)], h*.008, 'glow'+c+'*1.6', 4, 0)
        for i in range(4):
            box(w*.46, .0006, h*.004, (-w*.19, y, -h*.08+h*.11*i), 'glow'+c+'*.4', b=0)
        for i in range(7):
            k = h*.26*g.uniform(.25, 1)
            box(w*.035, .0008, k, (w*.12+w*.05*i, y, -h*.02), 'glow'+(c if i % 3 else '#ffb03a')+'*1.3', b=0)
        for j in range(4):
            x = -w*.42
            for _ in range(4):
                l = w*g.uniform(.05, .2)
                if x+l > w*.42:
                    break
                box(l, .0008, h*.028, (x+l/2, y, -h*.2-h*.065*j), 'glow'+c+'*.8', b=0)
                x += l+w*.03


# ---- vehicles
def shell(st, m, sm=5, n=36, e=3., crown=0., tuck=0.):
    """bodyshell() that returns x(y, z), the half width of the skin there, for seating trim and decals."""
    s = spline([(*q, *(e, crown, tuck)[len(q)-4:]) for q in st], sm)
    R = [section(w, zb, zt, y, n, max(ee, 1.6), cr, tu) for y, w, zb, zt, ee, cr, tu in s]
    loft(R, m, soft=60)
    Y = A([r[0][1] for r in R])

    def x(y, z):
        i = int(np.clip(np.searchsorted(Y, y)-1, 0, len(Y)-2))
        o = []
        for r in R[i:i+2]:
            q = r[r[:, 0] >= -1e-6]
            q = q[np.argsort(q[:, 2])]
            o.append(np.interp(z, q[:, 2], q[:, 0]))
        t = np.clip((y-Y[i])/max(Y[i+1]-Y[i], 1e-9), 0, 1)
        return float(o[0]*(1-t)+o[1]*t)
    return x


def decal(x, pts, w, s, m, off=.003, n=26, t=0., across=2):
    """Stripe on a shell()'s side: pts are (y, z), w is a width or widths along it."""
    P = path([(0, *p) for p in pts], n)[:, 1:]
    d = np.gradient(P, axis=0)
    d = d/np.linalg.norm(d, axis=1)[:, None]
    w = np.interp(np.linspace(0, 1, n), np.linspace(0, 1, len(w)), w) if np.ndim(w) else np.full(n, w)
    T = np.linspace(0, 1, n)

    def f(u, v):
        y, z = (np.interp(u, T, P[:, k]) for k in (0, 1))
        dy, dz = (np.interp(u, T, d[:, k]) for k in (0, 1))
        h = np.interp(u, T, w)*(v-.5)
        y, z = y-dz*h, z+dy*h
        return s*(x(y, z)+off), y, z
    return sheet(f, n-1, across, m, t, soft=75)


def fender(y, z, r, w, at_x, a0, a1, m='carpaint', t=.012, crown_=.18, lip=True, n=26, rr=None):
    """Arched mudguard round an axle at (y, z); angles in degrees from +Y, front of the vehicle at 180. rr(k) scales the radius."""
    a0, a1 = math.radians(a0), math.radians(a1)
    g = rr or (lambda k: 1.)
    f = lambda u, v: (at_x+(v-.5)*w, *(lambda q, a: (y+q*math.cos(a), z+q*math.sin(a)))(r*g(u)*(1-crown_*.5*abs(2*v-1)**2.6), a0+(a1-a0)*u))
    sheet(f, n, 10, m, t, soft=70)
    if lip:
        for v in (0, 1):
            tube([f(u, v) for u in np.linspace(0, 1, n)], t*.75, m, 7, 0)
    return f


def disc_wheel(r, w, R, side=1, m='enamel#d8dadc', holes=8, nuts=8, kind='road', hub='steel', cap=None, lugs=20):
    """Tyre on a pressed steel disc with hand holes and wheel nuts, turning about local X."""
    tyre(r, w, R, kind=kind, lugs=lugs)
    with aim((0, 0, 0), (side, 0, 0)):
        lathe([(R*.98, -w*.44), (R*1.04, -w*.46), (R*1.05, -w*.4), (R*.92, -w*.3), (R*.88, w*.3), (R*1.04, w*.4), (R*1.05, w*.46), (R*.97, w*.44), (R*.84, w*.3), (R*.8, w*.1), (R*.7, w*.16), (R*.5, w*.24), (R*.42, w*.2), (0, w*.2)], m=m, seg=48, soft=40)
        lathe([(R*.84, -w*.3), (R*.5, -w*.1), (0, -w*.1)][::-1], m='gunmetal', seg=30)
        for i in range(holes):
            with at(*polar(R*.62, i*TAU/holes, w*.2), rot=(0, 24, math.degrees(i*TAU/holes))):
                lathe([(0, 0), (R*.085, 0), (R*.1, R*.012), (R*.115, 0)], m='black', seg=16)
        for i in range(nuts):
            extr(circ(R*.045, 6), R*.09, tuple(polar(R*.32, i*TAU/nuts, w*.2+R*.045)), hub, 'xy', b=R*.008)
        lathe([(R*.2, w*.2), (R*.19, w*.34), (R*.15, w*.4), (0, w*.41)], m=cap or hub, seg=26)


def damper(a, b, r, m='enamel#e8b020', body='steel', turns=7):
    """Coil-over shock absorber."""
    a, b = A(a, float), A(b, float)
    d = b-a
    rod(tuple(a), tuple(a+d*.55), r*.55, body, seg=14); rod(tuple(a+d*.5), tuple(b), r*.3, 'chrome', seg=12)
    coil(tuple(a+d*.12), tuple(a+d*.9), r, r*.19, turns, m, 7, 12)
    for k in (.1, .91):
        with aim(tuple(a+d*k), tuple(d)):
            lathe([(0, -r*.12), (r*1.15, -r*.12), (r*1.15, r*.12), (0, r*.12)], m=body, seg=20)
    for p in (a, b):
        ball(r*.5, tuple(p), 'rubber', seg=12, rows=8)


def handlegrip(a, b, r=.018, m='rubber#1b1c1e'):
    """Ribbed bar grip with end flanges from a to b."""
    a, b = A(a, float), A(b, float)
    L = float(np.linalg.norm(b-a))
    with aim(tuple(a), tuple(b-a)):
        lathe([(0, 0), (r*1.5, 0), (r*1.55, r*.3), (r*1.05, r*.6)]+[(r*(1.0 if i % 2 else 1.1), r*.8+(L-r*1.8)*i/12) for i in range(13)]+[(r*1.25, L-r*.4), (r*1.1, L), (0, L)], m=m, seg=22, soft=40)


# ---- clothing and armour over batch_04_lib figures, in metres at 1.75 m scale
def wrap(st, m, a0=0., a1=360., nu=56, nv=None, t=.007, folds=0, amp=.0, seed=0, ridge=0., mat_edge=None, edge=.005, e=2.):
    """Garment or plate round the body from (z, half width, half depth[, y centre]) stations, top first.
    Angles run from the front (0) over the left side (+X, 90). folds deepen toward the hem. Returns f(u, v)."""
    s = A(spline([(q[0], q[1], q[2], q[3] if len(q) > 3 else .008) for q in st], 6))
    T = np.linspace(0, 1, len(s))
    a0, a1 = math.radians(a0), math.radians(a1)
    full = abs(a1-a0-TAU) < 1e-6

    def f(u, v):
        a = a0+(a1-a0)*u
        z, w, d, y = (float(np.interp(v, T, s[:, k])) for k in range(4))
        q = amp*v**1.3*(math.sin(folds*a+seed+1.3*math.sin(a*2+seed))+.4*math.sin(folds*2.3*a+seed*2)) if folds else 0
        c, n = math.cos(a), math.sin(a)
        k = (abs(c)**e+abs(n)**e)**(-1/e)
        p = ridge*max(0, c)**14*math.sin(math.pi*min(1, v*1.1))
        return (w+q)*n*k, y-(d+q+p)*c*k, z+(.35*q if folds else 0)
    sheet(f, nu, nv or max(8, len(s)), m, t, soft=75)
    if mat_edge:
        E = [[f(u, v) for u in np.linspace(0, 1, nu+1)] for v in (0, 1)]
        for P in E:
            tube(P[:-1] if full else P, edge, mat_edge, 6, 0, full)
        if not full:
            for u in (0, 1):
                tube([f(u, v) for v in np.linspace(0, 1, 14)], edge, mat_edge, 6, 0)
    return f


def sleeve(a, b, prof, m, seg=30, soft=50, flat=1.):
    """Turned piece round a limb from a to b; prof is (share along, radius)."""
    a, b = A(a, float), A(b, float)
    L = float(np.linalg.norm(b-a))
    with aim(tuple(a), tuple(b-a)):
        return lathe([(r, t*L) for t, r in prof], m=m, seg=seg, soft=soft)


def pauldron(s, R=.09, m='steel', trim='gold', x=.2, y=.012, z=1.415, lames=3, tilt=38):
    """Layered shoulder guard on side s."""
    with at(s*x, y, z, (0, s*tilt, 0)):
        for i in range(lames, -1, -1):
            r = R*(1.0-.0*i+(.03 if i else 0)-.05*i)
            z0 = -.026*i-.004
            def cap(u, v, r=r, i=i, z0=z0):
                a = u*TAU
                p = (0 if i == 0 else math.radians(58))+(math.radians(84)-(0 if i == 0 else math.radians(58)))*v
                return r*math.sin(p)*math.cos(a), r*1.06*math.sin(p)*math.sin(a), z0+r*.82*math.cos(p)
            sheet(cap, 34, 9 if i == 0 else 3, m, .004, soft=65)
            tube([cap(u, 1) for u in np.linspace(0, 1, 35)[:-1]], .0042, trim if i in (0, lames) else m, 6, 0, True)
        for k in range(5):
            ball(.0055, (R*.9*math.cos(k*TAU/5+.3), R*.95*math.sin(k*TAU/5+.3), R*.22), trim, seg=8, rows=5)


def greave(knee, ankle, m='steel', trim='gold', cop=True, k=1.):
    """Shin plate and knee cop."""
    sleeve(knee, ankle, [(.14, .063*k), (.2, .066*k), (.36, .071*k), (.6, .06*k), (.85, .05*k), (.97, .056*k), (.98, .062*k)], m, 32)
    a, b = A(knee, float), A(ankle, float)
    for t, r in ((.14, .064), (.98, .062)):
        with aim(tuple(a+(b-a)*t), tuple(b-a)):
            torus(r*k, .004, m=trim, seg=30, seg2=6)
    if cop:
        with at(knee[0], knee[1]-.012, knee[2]):
            ball(.064*k, (0, -.012, 0), m, s=(.98, 1, 1.02), seg=26, rows=16)
            for z in (-.036, .036):
                torus(.058*k, .005, (0, -.006, z), trim, seg=28, seg2=6)
            extr([(-.018, 0), (0, .05), (.018, 0), (0, -.05)], .012, (0, -.076*k, 0), trim, b=.003)


def laces(f, u0, u1, v0, v1, n, m='leather#c8a878', r=.0024):
    """Criss-cross lacing between two edges of a wrap()."""
    for i in range(n):
        a, b = v0+(v1-v0)*i/n, v0+(v1-v0)*(i+1)/n
        for p, q in (((u0, a), (u1, b)), ((u1, a), (u0, b))):
            P, Q = A(f(*p)), A(f(*q))
            tube([tuple(P), tuple((P+Q)/2-[0, .006, 0]), tuple(Q)], r, m, 5, 2)


def pouch(w, d, h, at_, yaw=0., m='leather#5a3a22', buckle='brass'):
    """Belt pouch with a flap."""
    with at(*at_, rot=(0, 0, yaw)):
        rbox(w, d, h, m=m, r=min(w, d)*.22)
        rbox(w*1.05, d*1.1, h*.42, (0, -.001, h*.6), m, r=min(w, d)*.2)
        box(w*.2, .004, h*.3, (0, -d*.57, h*.45), m, b=.001); lathe([(0, 0), (w*.09, 0), (w*.07, .003), (0, .004)], (0, -d*.57-.003, h*.52), buckle, 14, rot=(90, 0, 0))


def smoke(pts, r, m='plaster#5a5a60', seed=1, n=4):
    """Billowing column: soft cauliflower lumps, darker underneath and paler toward the top."""
    P = path(pts, max(len(r), 6))
    r = np.interp(np.linspace(0, 1, len(P)), np.linspace(0, 1, len(r)), r)
    base = A(lin('#'+m.split('#')[1]))
    g = np.random.default_rng(seed+len(P))
    for i, (p, q) in enumerate(zip(P, r)):
        for k in range(n):
            a = k*TAU/n+i*1.1
            c = p+A((math.cos(a), math.sin(a), g.uniform(-.35, .35)))*q*.5
            b = blob(q*g.uniform(.75, 1), tuple(c), m.split('#')[0], n=.12, freq=2.4, sub=3, soft=90)
            k_ = i/max(1, len(P)-1)
            paint(b, lambda V: np.clip(base*(.7+.55*k_+.4*np.clip((V[:, 2]-c[2])/q, -1, 1)+.18*waves(V, 5/q, 3))[:, None], 0, 1))
