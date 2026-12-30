"""Batch 2's own builders: rounded solids, forged blades, and the fine parts its models share."""
from families import *  # noqa: F401,F403
from families import S
from forge import KINDS, WEAR, seen


# ---- rounded solids
def rbox(sx, sy, sz, at_=(0, 0, 0), m='oak', r=None, seg=None, rot=(0, 0, 0), c=False, puff=(0, 0, 0), n=0, taper=1, grain=None, tint=None, warp=None):
    """Box with truly round edges. puff bulges each pair of faces, n adds rows to bend, warp(V) reshapes the mesh."""
    H = np.array([sx, sy, sz])/2
    r = min(.18*min(sx, sy, sz), .03) if r is None else min(r, .98*H.min())
    k = seen(r)
    seg = (2 if not S.size else 1 if k < .003 else 2 if k < .02 else 3) if seg is None else seg
    a = np.tan(np.linspace(0, math.pi/4, seg+1))*r
    ax = [np.r_[-(h-r)-a[::-1], np.linspace(-(h-r), h-r, n+2)[1:-1], h-r+a] for h in H]
    V, F = [], []
    for k in range(3):
        i, j = (k+1) % 3, (k+2) % 3
        A, B = np.meshgrid(ax[i], ax[j], indexing='ij')
        for s in (-1, 1):
            P = np.zeros((*A.shape, 3))
            P[..., k], P[..., i], P[..., j] = s*H[k], A, B
            o, (u, v) = sum(map(len, V)), A.shape
            V.append(P.reshape(-1, 3))
            g = o+np.arange(u*v).reshape(u, v)
            q = np.stack([g[:-1, :-1], g[1:, :-1], g[1:, 1:], g[:-1, 1:]], -1).reshape(-1, 4)
            q = q if s > 0 else q[:, ::-1]
            F += [q[:, [0, 1, 2]], q[:, [0, 2, 3]]]
    V = np.vstack(V)
    core = np.clip(V, -(H-r), H-r)
    d = V-core
    V = core+d/np.maximum(np.linalg.norm(d, axis=1), 1e-12)[:, None]*r
    U = np.clip(V/H, -1, 1)
    if any(puff):
        V = V+np.stack([puff[k]*U[:, k]*(1-U[:, (k+1) % 3]**2)*(1-U[:, (k+2) % 3]**2) for k in range(3)], 1)
    tx, ty = (taper, taper) if np.isscalar(taper) else taper
    k = (U[:, 2]+1)/2
    V[:, 0] *= 1+(tx-1)*k
    V[:, 1] *= 1+(ty-1)*k
    if not c:
        V[:, 2] += sz/2
    if warp:
        V = warp(V)
    return emit(V, np.vstack(F), m, at_, rot, grain, tint=tint)


def rextr(poly, d, r, at_=(0, 0, 0), m='oak', plane='xz', seg=3, rot=(0, 0, 0), grain=None, crown=0., soft=50, tint=None):
    """Extrude an outline with round edges. crown swells the middle of both faces."""
    p = np.asarray(poly, float)
    p = p[np.linalg.norm(p-np.roll(p, 1, 0), axis=1) > 1e-6]
    p = p if area2(p) > 0 else p[::-1]
    r = min(r, .49*d)
    a = np.linspace(0, math.pi/2, seg+1)
    lv = [(r*(1-math.sin(t)), r*(1-math.cos(t))) for t in a]
    lv += [(o, d-z) for o, z in lv[::-1]]
    z0 = 0 if plane == 'xy' else -d/2
    V = np.vstack([np.c_[inset(p, o) if o > 1e-9 else p, np.full(len(p), z0+z)] for o, z in lv])
    k, F = len(p), []
    for i in range(len(lv)-1):
        for j in range(k):
            A, B, C, D = i*k+j, i*k+(j+1) % k, (i+1)*k+(j+1) % k, (i+1)*k+j
            F += [(A, B, C), (A, C, D)]
    import mapbox_earcut as earcut
    q = V[:k, :2]
    t = np.asarray(earcut.triangulate_float64(q, np.array([k], np.uint32)), int).reshape(-1, 3)
    e, f = q[t[:, 1]]-q[t[:, 0]], q[t[:, 2]]-q[t[:, 0]]
    neg = e[:, 0]*f[:, 1]-e[:, 1]*f[:, 0] < 0
    t[neg] = t[neg][:, ::-1]
    F = np.vstack([F, t[:, ::-1], t+(len(lv)-1)*k])
    return emit(V @ PLANE[plane].T, F, m, at_, rot, grain, soft, tint)


def helix(r, h, turns, w, at_=(0, 0, 0), m='brass', r2=None, start=0., n=12, seg=5, flat=1.):
    """Wire wound round Z; r may be a function of height 0..1."""
    f = r if callable(r) else (lambda t: r+((r if r2 is None else r2)-r)*t)
    k = max(4, int(abs(turns)*n))
    t = np.linspace(0, 1, k+1)
    a = start+t*turns*TAU
    R = np.array([f(x) for x in t])
    return tube(np.c_[R*np.cos(a), R*np.sin(a), t*h], w, m, seg, 0, at_=at_, flat=flat)


def screw(p, r, rot=(0, 0, 0), m='steel', hexa=False):
    """Domed slot screw or hex bolt whose head points along local +Z."""
    with at(*p, rot=rot):
        if hexa:
            lathe([(r*1.25, 0), (r*1.25, r*.2), (r, r*.24), (r, r*.85), (r*.82, r), (0, r)], m=m, seg=6, soft=20)
        else:
            lathe([(r, 0), (r, r*.25), (r*.8, r*.5), (0, r*.6)], m=m, seg=12)
            box(r*1.5, r*.24, r*.12, (0, 0, r*.52), 'black', b=0)


def bend(q, n=8):
    return spline(q, n)


def swirl(pts, r, m, seg=8, sm=5, **kw):
    return tube(pts, r, m, seg, sm, **kw)


# ---- forged weapons
SECTION = {
    'diamond': [(-1, .04), (-.8, .28), (0, 1), (.8, .28), (1, .04)],
    'fuller': [(-1, .04), (-.8, .5), (-.3, 1), (-.24, .92), (-.14, .5), (0, .36), (.14, .5), (.24, .92), (.3, 1), (.8, .5), (1, .04)],
    'twin': [(-1, .04), (-.78, .62), (-.56, 1), (-.48, .6), (-.36, .45), (-.24, .6), (-.16, 1), (.16, 1), (.24, .6), (.36, .45), (.48, .6), (.56, 1), (.78, .62), (1, .04)],
    'sabre': [(-1, .55), (-.94, .95), (-.8, 1), (-.72, .62), (-.5, .42), (-.28, .5), (-.18, .84), (.55, .52), (.6, .46), (1, .03)],
    'katana': [(-1, .05), (-.9, .72), (-.35, 1), (.42, .5), (1, .03)],
}
PLAIN = {'fuller': 'diamond', 'twin': 'diamond', 'sabre': None, 'katana': None, 'diamond': None}


def forged(st, t, section='diamond', at_=(0, 0, 0), m='shine~.3#a9b1b9', edge='shine~.1#f0f3f6', bend_=None, upto=.6, n=9, waves=0., cut=1, tip=.35):
    """Ground blade growing along +Z with a separate bright edge. st lists (half width, z); section names the cross
    section; upto is where a fuller runs out; bend_(z) gives the sideways curve."""
    P = spline(st, n)
    H = P[-1, 1]
    Q = np.array(SECTION[section], float)
    Qp = np.array(SECTION['diamond'], float)
    plain = np.c_[Q[:, 0], np.interp(Q[:, 0], Qp[:, 0], Qp[:, 1])]
    double = section in ('diamond', 'fuller', 'twin')
    up, dn = [], []
    w0 = P[0, 0]
    for w, z in P:
        w = max(w, 2e-4)
        f = np.clip((z/H-upto)/.05, 0, 1) if PLAIN[section] or section == 'sabre' else 0
        s = Q*(1-f)+(plain if section != 'sabre' else np.c_[Q[:, 0], np.interp(Q[:, 0], [-1, -.94, -.8, 1], [.55, .95, 1, .03])])*f
        k = t/2*(1-tip*z/H)*min(1, (w/w0*1.4)**.8)
        x = s[:, 0].copy()
        if waves:
            x[-2] += waves*math.sin(z*95)*(.6+.4*math.sin(z*41))
        o = bend_(z) if bend_ else 0
        up.append(np.c_[o+x*w, -s[:, 1]*k, np.full(len(s), z)])
        dn.append(np.c_[o+x*w, s[:, 1]*k, np.full(len(s), z)])
    up, dn = np.array(up), np.array(dn)
    N = len(Q)
    a, b = (cut if double else 0), N-cut
    kw = dict(at_=at_, closed=False, caps=False, soft=14)
    loft(up[:, a:b], m, **kw)
    loft(dn[:, a:b][:, ::-1], m, **kw)
    loft(up[:, b-1:], edge, **kw)
    loft(dn[:, b-1:][:, ::-1], edge, **kw)
    if double:
        loft(up[:, :a+1], edge, **kw)
        loft(dn[:, :a+1][:, ::-1], edge, **kw)
    else:
        loft(np.stack([dn[:, 0], up[:, 0]], 1), m, **kw)


def wrapgrip(r, h, at_=(0, 0, 0), m='leather', wire=None, turns=11, swell=.12, flat=.82):
    """Bound handle: a swelling core, an overlapping spiral wrap and an optional twisted wire in the groove."""
    x, y, z = at_
    f = lambda t: r*(.9+swell*math.sin(math.pi*min(1, t*1.05)))
    with at(x, y, z, s=(1, flat, 1)):
        lathe([(0, 0)]+[(f(t), h*t) for t in np.linspace(0, 1, 9)]+[(0, h)], m=m, seg=18)
        helix(lambda t: f(t)*.985, h, turns, h/turns*.36, m=m, n=16, seg=6)
        if wire:
            for o in (0, .32):
                helix(lambda t: f(t)*1.09, h, turns, r*.05, m=wire, start=math.pi+o, n=16, seg=4)
        for q in (.0, 1.):
            torus(f(q)*1.04, r*.13, (0, 0, h*q), wire or 'brass', seg=20, seg2=6)


def rivets(pts, r, rot=(0, 0, 0), m='steel'):
    for p in pts:
        with at(*p, rot=rot):
            lathe([(r*1.25, 0), (r*1.25, r*.18), (r, r*.24), (r*.8, r*.62), (r*.4, r*.85), (0, r*.9)], m=m, seg=10)


def scroll(c, r, w, m, turns=1.4, start=0., s=1, y=0., lift=.6):
    """Raised spiral ornament on a wall facing -Y."""
    t = np.linspace(0, 1, 22)
    a = start+s*t*turns*TAU
    k = r*(1-t*.86)
    return tube(np.c_[c[0]+k*np.cos(a), np.full(22, y), c[1]+k*np.sin(a)], list(w*np.linspace(.5, 1, 6)), m, 6, 0, flat=lift)


def shaft(h, r, m='walnut', at_=(0, 0, 0), swell=((0, 1.0), (.3, .96), (.55, 1.05), (1, .94)), seg=16, oval=.85):
    """Slightly irregular oval wooden shaft."""
    x, y, z = at_
    R = [(np.interp(t, [a for a, _ in swell], [b for _, b in swell])*r*(1+.012*math.sin(t*37)), h*t) for t in np.linspace(0, 1, 14)]
    with at(x, y, z, s=(1, oval, 1)):
        lathe([(0, 0)]+R+[(0, h)], m=m, seg=seg, grain='z')


# ---- road vehicles
# tyre walls: matt, with a fine grain
KINDS['tread'] = ('#1c1c1e', 0, .86, 'grain', .25)
# large painted plates that still chip at the edges
KINDS['shine'] = ('#e8eaec', 1, .12, None, 1)  # flawless plating for broad mirror surfaces
KINDS['hull'] = ('#c03a2b', .1, .4, 'coat', 2.)
WEAR['hull'] = ('#b4b8bc', .8)
def road(r, w, side=1, rim='silver#c4c8cc', spokes=5, hub=.68, style='split', caliper='paint#b3261e', disc=True, tread=0, lugs=5, wall=None):
    """Wheel turning about X at the origin, its face toward side: grooved tyre, dished rim, spokes, brake disc."""
    R = r*hub
    t = 'tread'
    with at(rot=(0, 0, 0 if side > 0 else 180)):
        h = w/2
        pr = [(R*.99, -h*.74), (R*1.03, -h*.86), (r*.5+R*.5, -h), (r*.93, -h*.93), (r*.985, -h*.76)]
        for a, b in ((-.76, -.36), (-.28, .28), (.36, .76)):
            pr += [(r*(.985 if abs(a) > .7 else 1), h*a), (r*(.985 if abs(b) > .7 else 1), h*b)]
            if b < .7:
                pr += [(r*.965, h*(b+.012)), (r*.965, h*(b+.068))]
        pr += [(r*.985, h*.76), (r*.93, h*.93), (r*.5+R*.5, h), (R*1.03, h*.86), (R*.99, h*.74), (R*.95, 0), (R*.99, -h*.74)]
        lathe(pr, m=t, seg=32, axis='x', soft=35, sm=1)
        if tread:  # shoulder blocks
            for i in ring(tread, 0, axis='x'):
                for s in sides():
                    box(h*.34, r*.05, r*.05, (s*h*.76, 0, r*.955), t, (0, s*18, 0), c=True, b=.002)
        if wall:
            pipe(R*1.16, R*1.06, .006, (h*.985, 0, 0), wall, 36, axis='x')
        lathe([(R*.93, -h*.8), (R*1.0, -h*.84), (R*1.03, -h*.8), (R*1.0, -h*.7), (R*.95, -h*.5), (R*.95, h*.5), (R*1.0, h*.7), (R*1.03, h*.8), (R*1.02, h*.9),
               (R*.97, h*.88), (R*.93, h*.7), (R*.9, h*.45), (R*.9, -h*.5), (R*.93, -h*.8)], m=rim, seg=32, axis='x', sm=1)
        if disc:
            pipe(R*.76, R*.3, .012, (-h*.05, 0, 0), 'silver#9a9da1', 24, axis='x')
            lathe([(0, 0), (R*.34, 0), (R*.3, .03), (0, .03)], (-h*.02, 0, 0), 'silver#4a4d52', 20, axis='x')
            rextr(np.vstack([arc(R*.86, 20, 78, 7), arc(R*.5, 78, 20, 7)]), .07, .012, (-h*.05, 0, 0), caliper, 'yz')
        f = h*.62
        if style == 'steel':  # pressed disc with round holes and a small cap
            hol = [circ(R*.1, 12, R*.66*math.cos(a), R*.66*math.sin(a)) for a in np.arange(10)*TAU/10]
            extr(circ(R*.93, 40), .012, (f*.55, 0, 0), rim, 'yz', b=.003, holes=hol)
            lathe([(R*.5, 0), (R*.44, .03), (R*.24, .045), (R*.22, .08), (R*.18, .095), (0, .1)], (f*.55, 0, 0), rim, 28, axis='x')
        else:
            n, wd = {'split': (spokes*2, .1), 'star': (spokes, .24), 'fine': (spokes, .07)}[style]
            for i in range(n):
                a = 360*(i//2)/spokes+(i % 2-.5)*(26 if spokes <= 6 else 17) if style == 'split' else 360*i/n
                with at(rot=(a, 0, 0)):
                    k = R*wd
                    q = [(f*.72, R*.12, 1.15), (f*.86, R*.32, 1), (f*.96, R*.66, .82), (f*1.02, R*.94, 1.05)]
                    loft([[(x-.022*g, -k*g, z), (x-.022*g, k*g, z), (x, k*g*.62, z), (x+.004, 0, z), (x, -k*g*.62, z)] for x, z, g in q], rim, sm=2, soft=30)
            lathe([(0, 0), (R*.27, 0), (R*.27, .03), (R*.22, .042), (R*.15, .044), (R*.14, .052), (0, .055)], (f*.62, 0, 0), rim, 28, axis='x')
            lathe([(R*.135, 0), (R*.12, .004), (0, .005)], (f*.62+.054, 0, 0), 'black', 20, axis='x')
        for i in ring(lugs, R*.205, 18, 'x'):
            cyl(R*.035, .016, b=0, at_= (f*.62+(.05 if style != 'steel' else .1), 0, 0) if style != 'steel' else (f*.55+.055, 0, R*.14), m='chrome', axis='x', seg=6)
        with at(0, 0, 0, (55, 0, 0)):
            rod((h*.6, 0, R*.9), (h*.86, 0, R*.84), .004, 'black', seg=6)


def outline(p, w):
    """Closed ring of width w along an outline, as (outer, inner) for extr with a hole."""
    p = np.asarray(p, float)
    p = p if area2(p) > 0 else p[::-1]
    return inset(p, -w/2), inset(p, w/2)


def motorcar(c, L=4.4, W=1.8, wb=2.65, r=.33, tw=.22, clear=.17, belt=.93, roof=1.43, hood=(.80, .93), deck=(.98, .93), screen=(-.78, .02), back=(1.05, 1.72), ax0=None,
             nose=.62, tail=.72, tumble=.17, doors=2, wheels=None, lamps='slim', grille='wide', trim='black', arch=1.15, stance=.02, interior='plastic#2b2724', front_round=.32,
             tail_round=.2, flare=.045, bpillar=None, cargo=False, exhaust=2, plate='LX 204', crease=.035, handles=True, mirrors=True, extra_cut=None, bed=None, fog=True):
    """Complete car facing -Y. screen and back are (foot y, top y) of the windscreen and rear glass, hood and deck the
    heights (outer end, cabin end). bed=(y0, y1, floor z) opens a pickup bed."""
    c = c if '#' in c[1:] else 'carpaint'+c
    f, b = -L/2, L/2
    a0 = ax0 if ax0 is not None else f+.86
    axl = (a0, a0+wb)
    y0, y1 = screen
    y3, y2 = back[1], back[0]
    hw = W/2

    def plan(y):  # half width in plan, rounded at both ends
        d0, d1 = (y-f)/front_round, (b-y)/tail_round
        k = 1.
        for d, q in ((d0, .2), (d1, .14)):
            if d < 1:
                k -= q*(1-math.sqrt(max(0, 1-(1-max(d, 0))**2)))
        near = max(math.exp(-((y-a)/(r*1.35))**2) for a in axl)
        return (hw-flare)*k*(1-.012*((y)/(L/2))**2)+flare*near

    def top(y):
        ys = [f, f+.05, f+.16, f+.42, y0-.02, y3+.02, b-.3, b-.07, b]
        zs = [nose-.08, nose, nose+(hood[0]-nose)*.72, hood[0]+.03, hood[1], deck[0], deck[1], deck[1]-.03, tail]
        return float(np.interp(y, ys, zs))

    def low(y):
        return float(np.interp(y, [f, f+.12, f+.5, b-.5, b-.1, b], [clear+.12, clear+.02, clear, clear, clear+.06, clear+.16]))
    ys = np.unique(np.r_[f+np.array([0, .012, .035, .07, .12, .18, .26, .36, .48]), np.linspace(f+.6, b-.5, 26), b-np.array([.4, .28, .2, .13, .08, .04, .015, 0])])

    def section(y):
        w, z0, z1 = plan(y), low(y), top(y)
        zs = min(z1-.035, belt-.02 if y0 < y < y3 else z1-.04)
        rise = max(r+stance+r*arch+.05-(abs(y-a)/(1.25*r))**2.4*.14 for a in axl)
        zs = max(zs, rise)
        h = zs-z0
        fen = math.exp(-((y-axl[0])/(r*1.7))**2)+.6*math.exp(-((y-axl[1])/(r*1.5))**2)*(y > y3)
        P = [(w-.12, z0), (w-.035, z0+.012), (w-.020, z0+.07), (w-.046, z0+.13), (w-.020, z0+h*.36), (w-.001, z0+h*.56), (w-.002, z0+h*.72), (w-.010-crease*.55, z0+h*.785),
             (w-.012-crease, z0+h*.92), (w-.035-crease, zs+.012), (w-.09-crease, zs+(z1-zs)*(.72 if z1 > zs else .2)+(.012 if z1 < zs else 0)+.026*fen), (w*.70, z1+.012*fen-.006), (w*.62, z1-.004-.010*fen), (w*.50, z1+.012), (w*.3, z1+.026), (0, z1+.030)]
        return P+[(-x, z) for x, z in P[-2::-1]]
    rings = np.array([[(x, y, z) for x, z in section(y)] for y in ys])

    def cabin(o, z_lo, roofup=0.):
        """Loft of the glasshouse pushed out by o."""
        out = []
        for t in np.r_[np.linspace(0, .86, 7), .93, .975, 1.]:
            z = z_lo+(roof+roofup+o-z_lo)*t
            q = np.clip((z-belt)/(roof-belt), -.2, 1.1)
            dome = 0 if t <= .86 else (1-math.sqrt(max(0, 1-((t-.86)/.14)**2)))
            ya = y0+(y1-y0)*q-o+dome*.16
            yb = y3+(y2-y3)*q+o-dome*.16
            w = (hw-.075-crease)-(tumble*(max(q, 0)*.8+.2*max(q, 0)**2)+(-.02 if q < 0 else 0))+o-dome*.13
            m_ = []
            n = 12
            for i in range(n):  # screen, bowed forward
                x = -1+2*i/(n-1)
                m_.append((x*(w-.035), ya+.075*abs(x)**2.6))
            for i in range(9):
                y = ya+.075+.05+(yb-ya-.075-.05-.05-.05)*i/8
                m_.append((w-.018*abs(2*i/8-1)**4, y))
            for i in range(n):
                x = 1-2*i/(n-1)
                m_.append((x*(w-.035), yb-.05*abs(x)**2.6))
            for i in range(9):
                y = yb-.05-.05-(yb-ya-.075-.05-.05-.05)*i/8
                m_.append((-(w-.018*abs(2*i/8-1)**4), y))
            out.append([(x, y, z+.035*(1-(x/w)**2)*(t > .8)*(t-.8)/.2) for x, y in m_])
        q = np.array(out[-1])  # crowned middle of the roof
        mid = q.mean(0)
        for k, dz in ((.7, .036), (.35, .05)):
            e = mid+(q-mid)*k
            e[:, 2] = np.maximum(roof+roofup+o+dz, q[:, 2]*k+(roof+roofup+o+.05)*(1-k))
            out.append(e)
        return out

    def slope(y, q):  # belt-to-roof point on the front or rear glass line
        return belt+(roof-belt)*q
    A = lambda q, o=0: y0+(y1-y0)*q+o
    B = lambda q, o=0: y3+(y2-y3)*q+o
    ymid = bpillar if bpillar is not None else (y1+(y2-y1)*(.56 if doors == 2 else .48))
    lo, hi = .06, .87

    def zq(q):
        return belt+(roof-belt)*q
    side1 = [(A(lo, .16), zq(lo)), (ymid-.04, zq(lo)), (ymid-.06, zq(hi)), (A(hi, .13), zq(hi))]
    side2 = [(ymid+.045, zq(lo)), (B(lo, -.2), zq(lo)), (B(hi, -.15), zq(hi)), (ymid+.025, zq(hi))]
    wf = lambda q: hw-.075-crease-tumble*q
    scr = lambda k: [(-wf(.1)+k, zq(.03)), (wf(.1)-k, zq(.03)), (wf(.9)-k, zq(.9)), (-wf(.9)+k, zq(.9))]
    rnd = lambda p, d=.05: roundpoly(p, d)
    pane = 'glass#51666c'

    def tools():
        extr(rnd(side1), W*2, m='black', plane='yz', b=0)
        if y2-ymid > .25 or cargo:
            extr(rnd(side2), W*2, m='black', plane='yz', b=0)
        extr(rnd(scr(.075)), 1.6, (0, y1-.04-.8, 0), 'black', 'xz', b=0)
        extr(rnd(scr(.09)), 1.6, (0, y2+.04+.8, 0), 'black', 'xz', b=0)
    carve(lambda: loft(cabin(0, belt-.05), c), lambda: loft(cabin(-.035, belt-.2, -.0), c), tools, m=c)
    loft(cabin(-.012, belt-.03), pane, caps=False, soft=40)
    # rubber lines round the windows
    for s in sides():
        for p in (side1, side2) if y2-ymid > .25 or cargo else (side1,):
            q = rnd(p)
            xs = [s*(np.interp((z-belt)/(roof-belt), [0, 1], [wf(0), wf(1)])-.004) for _, z in q]
            tube(np.c_[xs, q[:, 0], q[:, 1]], .008, 'rubber', 6, 0, True)
    # doors, hood and boot shut lines are real gaps
    zb = clear+.12
    ds = [(y0+.12, ymid)]+([(ymid, min(axl[1]-r*.35, y3-.12))] if doors == 4 else [])

    def door_line(p, q, last):
        w1 = min(q, axl[1]-r*1.24)
        return roundpoly([(p, zb), (w1, zb), (q, r*1.9 if last and q > axl[1]-r*1.2 else zb+.1), (q, belt+.1), (p, belt+.1)], .07)

    def gaps():
        for i, (p, q) in enumerate(ds):
            o, n = outline(door_line(p, q, i == len(ds)-1 and doors == 4), .010)
            for s in sides():
                extr(o, .1, (s*(hw+.012), 0, 0), 'black', 'yz', b=0, holes=[n])
        hz = (hood[0]+hood[1])/2
        with at(0, (f+.4+y0)/2, hz-.045, (math.degrees(math.atan2(hood[1]-hood[0], y0-f-.4)), 0, 0)):
            l = y0-f-.42
            o, n = outline(roundpoly([(-hw*.74, -l/2+.02), (hw*.74, -l/2+.02), (hw*.80, l/2-.03), (-hw*.80, l/2-.03)], .06), .007)
            extr(o, .2, m='black', plane='xy', b=0, holes=[n])
        if not bed and not cargo:
            l = b-.1-y3
            if l > .2:
                o, n = outline(roundpoly([(-hw*.74, y3+.05), (hw*.74, y3+.05), (hw*.72, b+.1), (-hw*.72, b+.1)], .05), .007)
                extr(o, .4, (0, 0, tail-.06), 'black', 'xy', b=0, holes=[n])
        if cargo:
            o, n = outline(roundpoly([(-hw*.78, tail-.22), (hw*.78, tail-.22), (hw*.76, belt+.1), (-hw*.76, belt+.1)], .05), .007)
            extr(o, .5, (0, b, 0), 'black', 'xz', b=0, holes=[n])
        pipe(.075, .069, .06, (hw-.02, axl[1]+.12, belt-.17), 'black', 24, axis='x')

    def wells():
        for a in axl:
            for s in sides():
                cyl(r*arch, .36, (s*(hw-.1), a, r+stance), axis='x', seg=40, b=0)

    lampz = nose-.1 if lamps != 'round' else nose-.09
    lx = hw*.70

    def lamp_shape(s):
        if lamps == 'round':
            return [circ(.088, 24, s*lx, lampz), ] if grille != 'quad' else [circ(.075, 22, s*(lx+.08), lampz), circ(.075, 22, s*(lx-.09), lampz)]
        w, h = (.36, .125) if lamps == 'slim' else (.32, .17)
        p = np.array([(-w/2, -h*.32), (w*.3, -h*.5), (w/2, -h*.1), (w/2, h*.5), (-w/2, h*.28)])*[s, 1]+[s*lx, lampz]
        return [roundpoly(p, .035)]

    def pockets():
        for s in sides():
            for p in lamp_shape(s):
                extr(p, .5, (0, f-.25+.15, 0), 'black', 'xz', b=0)
        gz = (clear+nose)/2-.02
        for p in grille_shapes():
            extr(p, .5, (0, f-.25+.09, 0), 'black', 'xz', b=0)
        for s in sides():
            extr(tail_shape(s), .5, (0, b+.25-.07, 0), 'black', 'xz', b=0)
        extr(rrect(.56, .15, .02, 3, 0, tail-.23 if not cargo else tail-.3), .5, (0, b+.25-.035, 0), 'black', 'xz', b=0)

    def grille_shapes():
        z = clear+.17
        if grille == 'wide':
            return [roundpoly([(-.5, z-.06), (.5, z-.06), (.58, z+.1), (-.58, z+.1)], .035), roundpoly([(-.36, nose-.15), (.36, nose-.15), (.39, nose-.06), (-.39, nose-.06)], .02)]
        if grille == 'full':
            return [roundpoly([(-lx+.13, nose-.2), (lx-.13, nose-.2), (lx-.13, nose-.03), (-lx+.13, nose-.03)], .025), rrect(1.0, .1, .03, 4, 0, z)]
        if grille == 'quad':
            return [roundpoly([(-lx+.19, nose-.19), (lx-.19, nose-.19), (lx-.19, nose-.0), (-lx+.19, nose-.0)], .02), rrect(1.1, .11, .03, 4, 0, z)]
        if grille == 'tall':
            return [roundpoly([(-.3, nose-.3), (.3, nose-.3), (.36, nose-.03), (-.36, nose-.03)], .03), rrect(1.2, .1, .03, 4, 0, z-.02)]
        return [roundpoly([(-.36, z-.07), (.36, z-.07), (.42, z+.09), (-.42, z+.09)], .04), *[roundpoly([(s*.52, z-.06), (s*.76, z-.03), (s*.78, z+.1), (s*.56, z+.11)], .03) for s in sides()]]

    def tail_shape(s):
        z = tail-.14
        p = np.array([(-.38, -.05), (0, -.07), (0, .055), (-.38, .04)]) if not cargo else np.array([(-.2, -.3), (0, -.3), (0, .06), (-.14, .06)])
        return roundpoly(p*[s, 1]+[s*(plan(b-.05)-.05), z], .03)
    cy0, cy1 = y0+.06, min(y3-.08, bed[0]-.12 if bed else 9)

    def hollow():
        rbox(W-.42, cy1-cy0, 1, (0, (cy0+cy1)/2, clear+.13), 'black', r=.08)
        if bed:
            box(W-.24, bed[1]-bed[0], 2, (0, (bed[0]+bed[1])/2, bed[2]), 'black', b=0)
    carve(lambda: loft(rings, c), wells, gaps, pockets, hollow, *([extra_cut] if extra_cut else []), m=c)
    # inside: tub, seats, dash and wheel
    k = interior
    zf = clear+.135
    box(W-.44, cy1-cy0-.02, .02, (0, (cy0+cy1)/2, zf), 'plastic#26272a', b=0)
    rows = [y1+.42] if (y2-y1 < .75 or bed) and not cargo else [y1+.42, min(y2+.02, y1+1.32)]
    if L > 7:
        rows = [y1+.42, y1+1.3, y1+2.45, y2-.05]
    sh = belt-.44-zf
    for i, y in enumerate(rows):
        for s in sides():
            rbox(.5, .5, .16, (s*.36, y, zf+sh-.1), k, r=.05, puff=(0, 0, .02), n=2)
            rbox(.48, .13, .56, (s*.36, y+.27, zf+sh), k, r=.055, rot=(-14, 0, 0), puff=(0, .025, 0), n=2)
            rbox(.25, .08, .16, (s*.36, y+.43, zf+sh+.56), k, r=.035)
            box(.4, .4, sh-.08, (s*.36, y, zf), 'black')
    rbox(W-.46, .36, .22, (0, y0+.26, belt-.2), 'plastic#1e2023', r=.06)
    rbox(.32, .1, .1, (-.36, y0+.38, belt-.02), 'plastic#1e2023', r=.04)
    with at(-.36, y0+.56, belt-.06, (62, 0, 0)):
        torus(.175, .015, m='plastic#1b1b1d', seg=28, seg2=8)
        lathe([(0, -.01), (.055, -.01), (.05, .018), (0, .022)], m='black', seg=18)
        for q in (0, 180, 270):
            with at(rot=(0, 0, q)):
                box(.13, .03, .012, (.1, 0, 0), 'black', c=True)
    rod((-.36, y0+.56, belt-.06), (-.36, y0+.3, belt-.18), .025, 'black')
    box(.18, .7, .2, (0, y1+.3, zf), 'plastic#1e2023', b=.03)
    # nose: lamps, grille, bumper trim, plate
    for s in sides():
        for p in lamp_shape(s):
            mid = p.mean(0)
            hh, ww = np.ptp(p[:, 1]), np.ptp(p[:, 0])
            extr(inset(p if area2(p) > 0 else p[::-1], .003), .012, (0, f+.142, 0), 'black', 'xz', b=0)
            rr = min(hh*.40, .06) if lamps != 'round' else hh*.44
            for q in ((0,) if lamps == 'round' else (-.09*s, .055*s)):
                yy = f+.135
                lathe([(rr, .045), (rr*.96, .046), (rr*.72, .012), (0, .003)][::-1], (mid[0]+q, yy, mid[1]), 'chrome', 22, rot=(90, 0, 0))
                ball(rr*.55, (mid[0]+q, yy-.018, mid[1]), 'glow#f2f6ff', s=(1, .7, 1), seg=16, rows=8)
            if lamps != 'round':
                o = inset(p if area2(p) > 0 else p[::-1], .012)
                i0 = o[o[:, 1] < mid[1]]
                i0 = i0[np.argsort(i0[:, 0])]
                tube(np.c_[i0[:, 0], np.full(len(i0), f+.105), i0[:, 1]], .0055, 'glow#f7faff', 6, 0)
            else:
                torus(rr*1.1, .012, (mid[0], f+.05, mid[1]), 'chrome', axis='y', seg=26, seg2=8)
            P = p if area2(p) > 0 else p[::-1]
            g = [ (x, f+.02+max(0, abs(x)-hw*.55)*.42, z) for x, z in inset(P, .002)]
            loft([g, [(x*.999, y-.006, z) for x, y, z in g]], 'glass#e6f1f6', soft=30)
        q = tail_shape(s)
        q = q if area2(q) > 0 else q[::-1]
        extr(inset(q, .003), .03, (0, b-.055, 0), 'gloss#6e0c0c', 'xz', b=.004)
        o = inset(q, .022)
        tube(np.c_[o[:, 0], np.full(len(o), b-.036), o[:, 1]], .007, 'glow#ff2a1f', 6, 0, True)
        rbox(.06, .012, .035, (s*(plan(b-.05)-.33 if not cargo else plan(b-.05)-.13), b-.04, tail-.15-.2*cargo), 'gloss#e8902a' if not cargo else 'white', r=.004)
        rbox(.012, .09, .02, (s*(plan(a0-r*1.35)+.001), a0-r*1.42, nose-.13), 'gloss#e8902a', r=.005)
    for n, p in enumerate(grille_shapes()):
        p = p if area2(p) > 0 else p[::-1]
        x0_, z0_ = p.min(0)
        x1_, z1_ = p.max(0)
        extr(p, .01, (0, f+.088, 0), 'plastic#0e0f10', 'xz', b=0)
        N = max(2, int((z1_-z0_)/.026))
        for i in range(1, N):
            z = z0_+(z1_-z0_)*i/N
            e = [(a, d) for a, d in zip(p, np.roll(p, -1, 0)) if (a[1]-z)*(d[1]-z) < 0]
            xs = sorted(a[0]+(d[0]-a[0])*(z-a[1])/(d[1]-a[1]) for a, d in e)
            if len(xs) > 1:
                box(xs[-1]-xs[0], .028, .007, ((xs[0]+xs[-1])/2, f+.066, z), 'chrome' if trim == 'chrome' and n == 0 else 'black', c=True, b=.002)
        o = inset(p, -.004)
        dy = lambda x: f+.012+.1*max(0, abs(x)-hw*.45)**1.5
        tube([(x, dy(x), z) for x, z in o], .0075, 'chrome' if trim == 'chrome' else 'black', 6, 0, True)
    ball(.034, (0, f+.02, nose-.02) if grille not in ('full', 'quad', 'tall') else (0, f+.045, nose-.11), 'chrome', s=(1, .35, 1), seg=20)
    pz = clear+.075
    if plate:
        for y, z, a in ((f-.012, pz+.10 if grille in ('split', 'wide') else pz+.03, 0), (b-.03, tail-.23 if not cargo else tail-.3, 180)):
            with at(0, y, z, (0, 0, a)):
                rbox(.46, .012, .11, m='white', r=.004, c=True)
                text(plate, .055, (0, -.007, -.0275), 'black', t=.002, w=.008)
    # splitter, sills, rear valance, exhausts, floor
    P = [(plan(y)*.985, y) for y in np.linspace(f+.0, f+.5, 9)]
    rextr(np.array([(x, y+.004) for x, y in P]+[(-x, y+.004) for x, y in P[::-1]]), .035, .012, (0, 0, clear-.012), trim if trim == 'black' else 'black', 'xy')
    P = [(plan(y)*.985, y) for y in np.linspace(b-.4, b, 9)]
    rextr(np.array([(x, y+.012) for x, y in P]+[(-x, y+.012) for x, y in P[::-1]]), .11, .02, (0, 0, clear+.02), 'black', 'xy')
    for s in sides():
        l = axl[1]-axl[0]-2*r*arch-.06
        rbox(.06, l, .06, (s*(hw-flare-.045), (axl[0]+axl[1])/2, clear-.015), 'black', r=.02)
    box(W-.5, L-.7, .06, (0, 0, clear-.02), 'black')
    for i in range(exhaust):
        x = (hw*.55)*(1 if i else -1) if exhaust <= 2 else hw*.5*(1 if i > 1 else -1)+.045*(1 if i % 2 else -1)
        pipe(.036, .030, .2, (x, b-.06, clear+.03), 'chrome', 20, axis='y')
        cyl(.03, .02, (x, b-.12, clear+.03), 'black', axis='y')
    # wheel wells, arch lips, wheels
    for i, a in enumerate(axl):
        for s in sides():
            R = r*arch
            zc = r+stance
            q = [t for t in np.linspace(-35, 215, 26)]
            sheet(lambda u, v, a=a, s=s: (s*(hw-.27+.25*u), a+(R-.004)*math.cos(math.radians(-35+250*v)), zc+(R-.004)*math.sin(math.radians(-35+250*v))), 1, 26, 'plastic#121314', 0)
            cyl(R*.99, .012, (s*(hw-.272), a, zc), 'plastic#121314', axis='x', seg=36, b=0)
            # painted lip following the bodyside
            p = [(s*(plan(a+R*math.cos(t))-.004), a+(R+.004)*math.cos(t), zc+(R+.004)*math.sin(t)) for t in np.radians(np.linspace(-22, 202, 30))]
            p = [q for q in p if q[2] > clear+.1]
            tube(p, .0115, c if trim != 'cladding' else 'black', 8, 0)
            with node(f"wheel_{'fr'[i]}{'l' if s > 0 else 'r'}", s*(hw-tw/2-.012), a, r):
                road(r, tw, s, **(wheels or {}))
    # mirrors, handles, wipers, aerial
    for s in sides():
        if mirrors:
            mx = hw-.075-crease-tumble*.12
            tube([(s*(mx-.01), y0+.33, belt+.03), (s*(mx+.09), y0+.31, belt+.065)], [.022, .014], 'black', 10, 0)
            rbox(.19, .1, .125, (s*(mx+.17), y0+.31, belt+.105), c, r=.042, seg=4, c=True, rot=(0, 0, -s*8))
            rbox(.16, .006, .095, (s*(mx+.168), y0+.3625, belt+.105), 'chrome', r=.002, c=True, rot=(0, 0, -s*8))
        if handles:
            for p, q in ds:
                h = q-.17
                x = s*(plan(h)-.006-crease*.6)
                rbox(.03, .15, .024, (x+s*.012, h, belt-.13), 'chrome' if trim == 'chrome' else c, r=.01, c=True, seg=3)
                rbox(.006, .17, .05, (x, h, belt-.135), 'black', r=.002, c=True)
    for x in (-.42, .16):
        q = [(x, y0-.03, belt-.01), (x+.03, y0+.05, zq(.07)+.02), (x+.34, y0+(y1-y0)*.14, zq(.15)+.02)]
        tube(q, [.008, .006, .004], 'black', 6, 2)
    tube([(0, y2-.06, roof+.025), (0, y2+.03, roof+.075), (0, y2+.075, roof+.09)], [.02, .012, .006], 'black', 8, flat=.5)
    def skin(x, y):
        q = section(y)[:16][::-1]
        return float(np.interp(abs(x), [a for a, _ in q[:7]], [z for _, z in q[:7]]))

    def roofz(x):
        w = hw-.075-crease-tumble-.13
        return roof+float(np.interp(abs(x), [0, .35*w, .7*w, w], [.05, .05, .04, .012]))
    return dict(skin=skin, roofz=roofz, f=f, b=b, axl=axl, plan=plan, top=top, hw=hw)


def roundpoly(p, d, n=4):
    """Round the corners of an outline by up to d."""
    p = np.asarray(p, float)
    out = []
    for a, b, c in zip(np.roll(p, 1, 0), p, np.roll(p, -1, 0)):
        u, v = a-b, c-b
        lu, lv = np.linalg.norm(u), np.linalg.norm(v)
        k = min(d, lu*.45, lv*.45)
        s, e = b+u/lu*k, b+v/lv*k
        t = np.linspace(0, 1, n+1)[:, None]
        out.append((1-t)**2*s+2*t*(1-t)*b+t*t*e)
    q = np.vstack(out)
    q = q[np.linalg.norm(q-np.roll(q, 1, 0), axis=1) > 1e-5]
    u, v = q-np.roll(q, 1, 0), np.roll(q, -1, 0)-q
    return q[np.abs(u[:, 0]*v[:, 1]-u[:, 1]*v[:, 0]) > 1e-6*np.linalg.norm(u, axis=1)*np.linalg.norm(v, axis=1)]


# ---- animals
def strands(lines, width, m, tint, seg=1.):
    """Flat tapered locks along polylines, merged into one two-sided mesh. tint is (root, tip) or a list of pairs."""
    V, F, C = [], [], []
    for n, q in enumerate(lines):
        q = np.asarray(q, float)
        a, b = tint[n] if isinstance(tint, list) else tint
        a, b = (lin(x) if isinstance(x, str) else np.asarray(x) for x in (a, b))
        T = np.gradient(q, axis=0)
        T /= np.maximum(np.linalg.norm(T, axis=1), 1e-9)[:, None]
        u = np.cross(T[0], S.rng.normal(size=3))
        w = width[n] if isinstance(width, list) else width
        k = len(q)
        g = float(S.rng.uniform(.8, 1.2))
        for s in (0, 1):
            o = len(V)
            for i in range(k):
                t = i/(k-1)
                d = u-T[i]*(u @ T[i])
                d /= max(np.linalg.norm(d), 1e-9)
                h = w*(1-t**2.2)*(.55+.45*min(1, t*4))+w*.03
                V += [q[i]-d*h/2, q[i]+d*h/2]
                C += [(a+(b-a)*t)*g]*2
            for i in range(k-1):
                r = o+2*i
                f = [(r, r+1, r+3), (r, r+3, r+2)]
                F += f if s else [x[::-1] for x in f]
    return emit(V, F, m, soft=70, tint=np.clip(np.array(C), 0, 1))


def pelt(V, F, C, n, L, w, flow, m, lift=.25, mask=None, vary=.18, seg=1, droop=0.):
    """Lay n tufts on a skin. flow(p) gives the lie of the coat, L the length (or a function of place)."""
    n = int(n*.84)
    w = w*1.06
    P = V[F]
    fn = np.cross(P[:, 1]-P[:, 0], P[:, 2]-P[:, 0])
    ar = np.linalg.norm(fn, axis=1)
    k = ar/ar.sum() if mask is None else ar*np.clip(mask(P.mean(1)), 0, None)
    i = S.rng.choice(len(F), n, p=k/k.sum())
    r = np.sqrt(S.rng.random((n, 1)))
    t = S.rng.random((n, 1))
    bc = np.hstack([1-r, r*(1-t), r*t])
    p = (P[i]*bc[..., None]).sum(1)
    c = (C[F][i]*bc[..., None]).sum(1)
    N = fn[i]/np.maximum(ar[i], 1e-12)[:, None]
    d = flow(p)+S.rng.normal(0, .22, (n, 3))
    d = d-N*np.einsum('ij,ij->i', d, N)[:, None]
    d /= np.maximum(np.linalg.norm(d, axis=1), 1e-9)[:, None]
    l = (L(p) if callable(L) else np.full(n, L))[:, None]*S.rng.uniform(.7, 1.3, (n, 1))
    W = np.minimum(w, l*.45)
    u = np.cross(N, d)*W/2
    g = 1+S.rng.uniform(-vary, vary, (n, 1))
    rows, cols = [], []
    for j in range(seg+1):
        q = j/seg
        ctr = p-N*W*.15+d*l*q+N*lift*l*q*(1.25-.6*q)-np.array([0, 0, droop])*l*q*q
        if j < seg:
            h = 1-q**1.6*.6
            rows += [ctr-u*h, ctr+u*h]
            cols += [c*(.9+.15*q)*g]*2
        else:
            rows.append(ctr)
            cols.append(c*1.12*g)
    k_ = len(rows)
    X = np.stack(rows, 1).reshape(-1, 3)
    o = np.arange(n)[:, None]*k_
    fs = []
    for j in range(seg-1):
        a = 2*j
        fs += [o+[a+1, a, a+2], o+[a+1, a+2, a+3]]
    a = 2*(seg-1)
    fs.append(o+[a+1, a, a+2])
    return emit(X, np.vstack(fs), m, soft=30, tint=np.clip(np.stack(cols, 1).reshape(-1, 3), 0, 1))


def tinted(fn):
    """Recolour the skin just made: fn(V, C) -> C, in the skin's own coordinates."""
    p = S.parts[-1]
    if not isinstance(p.tint, np.ndarray):
        p.tint = np.ones((len(p.V), 3))
    p.tint = np.clip(fn(p.local, p.tint), 0, 1)
    if '#' not in p.mat:
        p.mat += '#ffffff'
    return p


def mix(a, b, t):
    """Blend colour b into a by t, all arrays or hex."""
    a, b = (lin(x) if isinstance(x, str) else x for x in (a, b))
    return a+(b-a)*np.clip(t, 0, 1)[:, None]


def step(x, lo, hi):
    t = np.clip((x-lo)/(hi-lo), 0, 1)
    return t*t*(3-2*t)


def eye(V, y, z, r, coat, iris='#5a3312', at_x=None, pupil='round', yaw=0, sink=.35):
    """Pair of seated eyes with iris, pupil, catchlight and lids, in the head's frame."""
    x = at_x if at_x is not None else flank(V, y, z)
    for s in sides():
        with at(s*(x-r*sink), y, z, (0, 0, s*yaw)):
            ball(r, m='gloss#'+iris[1:], seg=18, rows=12)
            ball(r*.62, (s*r*.44, 0, 0), 'gloss#060505', s=(1, 1 if pupil == 'round' else 1.25, 1 if pupil != 'bar' else .55), seg=14, rows=9)
            ball(r*.16, (s*r*.88, -r*.3, r*.42), 'glow#ffffff', seg=8, rows=5)
            for q, a, t in ((1, 38, coat), (-1, 34, coat)):  # upper and lower lid
                with at(rot=(0, s*q*(-a-8 if q > 0 else -a), 0)):
                    ball(r*1.16, m=t, s=(1, 1.12, q), lo=26, seg=18, rows=14)


def ear(l, w, at_, rot, m, inner, cup=.55, tip=.35, t=.03, back=0.):
    """Cupped ear growing along +Z and opening toward -Y. tip sets how pointed it is."""
    nu, nv = 9, 8

    def f(u, v):
        h = w/2*math.sqrt(max(0, 1-(u*1.3-.3)**2)) if tip < .2 else w/2*(math.sin(math.pi*min(1, (u*.86+.14))**(1.0))**.65 if tip < .5 else (1-u)**.7*(.55+.45*min(1, u*4)))
        a = (v*2-1)*1.25
        return h*math.sin(a)*(1-.15*cup), w*cup*(-math.cos(a)*-.5-.5)*-1*(1-u*.6)+back*l*u*u, l*u
    p = sheet(f, nu, nv, m, t*w, at_, rot, tint=('#ffffff', '#ffffff'))
    n = len(p.V)//2
    base = lin('#'+m.partition('#')[2])
    p.mat = m.partition('#')[0]+'#ffffff'
    C = np.repeat(base[None], len(p.V), 0)
    v = np.tile(np.linspace(0, 1, nv+1)[:, None], (1, nu+1)).reshape(-1)
    u = np.tile(np.linspace(0, 1, nu+1), nv+1)
    k = step(1-abs(v*2-1), .12, .4)*step(1-u, .04, .25)
    front_ = p.local[:n, 1].mean() < p.local[n:, 1].mean()
    C[:n] = mix(C[:n], inner, k) if front_ else C[:n]
    C[n:] = mix(C[n:], inner, k) if not front_ else C[n:]
    p.tint = C
    return p


def hoof(x, y, r, h, m='gloss#241d18', cloven=False, yaw=0):
    """Hoof resting on the ground with its toe forward."""
    with at(x, y, 0, (0, 0, yaw)):
        for s in (-1, 1) if cloven else (0,):
            a = np.arange(16)*TAU/16
            w = .52 if cloven else 1
            rings = []
            for z, k, d in ((0, 1.14, -.16), (h*.12, 1.15, -.15), (h*.7, .96, -.02), (h, .88, .03), (h*1.08, .7, .04)):
                rings.append(np.c_[s*r*.5+r*k*w*np.cos(a), r*d+r*k*1.12*np.sin(a)*np.where(np.sin(a) > 0, .8, 1), np.full(16, z)])
            loft(rings, m, soft=45)


def frame(P, pitch, scale, slim=.94):
    """World matrix of a head frame and a function that brings world cones into it."""
    M = mat4(P, (pitch, 0, 0), scale)
    I = np.linalg.inv(M)

    def into(q):
        a = (I @ np.r_[np.asarray(q[0], float), 1])[:3]
        if q[1] is None:
            return (a, None, tuple(np.asarray(q[2])/scale), 0, *q[4:])
        return (a, (I @ np.r_[np.asarray(q[1], float), 1])[:3], q[2]/scale*slim, q[3]/scale*slim, *q[4:])
    return into


def torso(L, H, Hr, Dc, wc, wb, coat, leg, belly=None, Db=None, sock=None, hoofed=True, sway=.0, thigh=1., hock=.36, knee=.30, stance=(0, .03, -.02, .02), neck=(), ankle=.09, paw=1.,
          shoulder=1., rump=1., lean=0.):
    """Primitives for the body and legs of a standing quadruped facing -Y. Returns them with the foot places."""
    sy, hy = -L/2, L/2
    b, k = belly or coat, sock or coat
    Db = Db or Dc*.85
    P = [((0, sy+.24*L, H-Dc*.56), None, (wc, .40*L, Dc*.54), 0, coat),
         ((0, .16*L, (H+Hr)/2-Db*.56-sway), None, (wb, .42*L, Db*.5), 0, coat),
         ((0, .05*L, (H+Hr)/2-Db*.74-sway), None, (wb*.8, .42*L, Db*.36), 0, b),
         ((0, sy+.02*L, H-Dc*.13), (0, hy-.02*L, Hr-Dc*.20-sway*.3), Dc*.12, Dc*.19, coat),
         ((0, sy-.05*L, H-Dc*.55), None, (wc*.72, .20*L, Dc*.40), 0, coat)]
    feet = []
    for s in sides():
        P += [((s*wb*.38, hy-.03*L, Hr-Dc*.38), None, (wb*.60*rump, .24*L*rump, Dc*.32*rump), 0, coat),
              ((s*wc*.62, sy+.10*L, H-Dc*.28), (s*wc*.80, sy-.03*L, H-Dc*.62), wc*.40*shoulder, wc*.38*shoulder, coat)]
        # foreleg: elbow, knee, fetlock, foot
        x = s*wc*.72
        d = s*stance[3 if s > 0 else 2]*L
        e = (x*1.05, sy+.08*L, H-Dc*.88)
        kn = (x, sy+.02*L+d*.5, H*knee)
        ft = (x, sy+.03*L+d, H*ankle)
        P += [((s*wc*.8, sy-.0*L, H-Dc*.66), e, leg*1.75*shoulder, leg*1.45, coat), (e, kn, leg*1.4, leg*.98, coat), ((kn[0], kn[1]-leg*.12, kn[2]), None, (leg*.90, leg*1.0, leg*1.35), 0, k),
              (kn, ft, leg*.80, leg*.70, k), (ft, None, (leg*.78, leg*.86, leg*.85), 0, k)]
        fy = ft[1]-leg*(.75 if hoofed else .5)
        P.append((ft, (x, fy, leg*(.95 if hoofed else .75)), leg*.72, leg*(.80 if hoofed else .95), k))
        feet.append((x, fy-leg*.12, 1))
        # hind leg: hip, stifle, hock, fetlock, foot
        x = s*wb*.70
        d = s*stance[1]*L
        st = (s*wb*.80, hy-.13*L, Hr-Dc*.98)
        hk = (x, hy+.13*L+d, Hr*hock)
        ft = (x, hy+.075*L+d, Hr*ankle)
        P += [((s*wb*.55, hy-.0*L, Hr-Dc*.42), st, leg*3.0*thigh, leg*2.0*thigh, coat), ((s*wb*.62, hy+.08*L, Hr-Dc*.6), (x, hy+.09*L+d*.6, Hr*hock+.2*(Hr-Dc)), leg*2.0*thigh, leg*1.3, coat),
              (st, hk, leg*1.7*thigh, leg*.88, coat), ((hk[0], hk[1]+leg*.25, hk[2]+leg*.15), None, (leg*.8, leg*1.1, leg*1.15), 0, k), (hk, ft, leg*.86, leg*.72, k), (ft, None, (leg*.80, leg*.88, leg*.85), 0, k)]
        fy = ft[1]-leg*(.7 if hoofed else .5)
        P.append((ft, (x, fy, leg*(.95 if hoofed else .75)), leg*.74, leg*(.80 if hoofed else .95), k))
        feet.append((x, fy-leg*.12, 0))
    return P, feet


def paws(feet, leg, coat, m='fur', paw=1.):
    """Feet with four separate toes, sculpted finer than the body."""
    for x, y, f in feet:
        r = leg*paw*(1. if f else .92)
        P = [((x, y+r*.35, r*1.5), (x, y+r*.1, r*.8), r*.86, r*1.02, coat), ((x, y+r*.15, r*.62), None, (r*1.18, r*1.25, r*.66), 0, coat)]
        for i in range(4):
            q = i-1.5
            P.append(((x+q*r*.60, y-r*(1.28-.15*q*q), r*.46), (x+q*r*.52, y-r*.3, r*.85), r*.36, r*.3, coat))
        sdf(P, r*.10, 17, m)


def claws(feet, leg, paw=1., m='gloss#2a2420', l=.5):
    for x, y, f in feet:
        r = leg*paw*(1. if f else .92)
        for i in range(4):
            q = i-1.5
            yy = y-r*(1.28-.15*q*q)-r*.32
            tube([(x+q*r*.60, yy+r*.1, r*.52), (x+q*r*.61, yy-r*l*.5, r*.46), (x+q*r*.62, yy-r*l, r*.14)], [r*.12, r*.09, r*.01], m, 6, 2)


def skin(P, k, res, m='fur', cuts=()):
    """sdf() that also hands back the mesh as (V, F, C) for pelt()."""
    V = sdf(P, k, res, m, cuts=cuts)
    return V, S.parts[-1]


# ---- plants
def leaves(P, N, L, W, tint=('#3f7a2e', '#8cc152'), m='leaf', wide=.45, fold=.28, droop=.3, up=None, size=(.75, 1.25)):
    """One merged mesh of folded leaves at points P facing along N. up steers where the tips point."""
    P, N = np.asarray(P, float), np.asarray(N, float)
    n = len(P)
    if not n:
        return None
    N = N/np.maximum(np.linalg.norm(N, axis=1), 1e-9)[:, None]
    N = N+S.rng.normal(0, .3, (n, 3))
    N /= np.linalg.norm(N, axis=1)[:, None]
    D = S.rng.normal(size=(n, 3)) if up is None else np.broadcast_to(np.asarray(up, float), (n, 3))+S.rng.normal(0, .35, (n, 3))
    u = D-N*(D*N).sum(1)[:, None]
    u /= np.maximum(np.linalg.norm(u, axis=1), 1e-9)[:, None]
    v = np.cross(N, u)
    k = S.rng.uniform(*size, (n, 1))
    l, w = L*k, W*k
    V = np.stack([P, P+u*l*wide+v*w/2+N*fold*w, P+u*l-N*droop*l*.4, P+u*l*wide-v*w/2+N*fold*w], 1).reshape(-1, 3)
    F = (np.arange(n)[:, None, None]*4+np.array([(0, 1, 2), (0, 2, 3)])).reshape(-1, 3)
    a, b = lin(tint[0]), lin(tint[1])
    t = np.clip(.5+.4*N[:, 2:3]+S.rng.uniform(-.35, .35, (n, 1)), 0, 1)
    C = np.repeat(a+(b-a)*t, 4, 0)*np.tile([[.8], [1.], [1.12], [1.]], (n, 1))
    return emit(V, F, m, soft=25, tint=np.clip(C, 0, 1))


def sprays(tips, size, n, L, tint=('#3f7a2e', '#8cc152'), kind='spray', flat=.8, droop=.3, wide=.95, deep=.45, sun=.0):
    """Fill a crown with n small flat twig pictures gathered round the branch ends, shaded as one round mass."""
    P = np.array([t[0] for t in tips], float)
    k = S.rng.integers(0, len(P), n)
    o = S.rng.normal(size=(n, 3))
    o /= np.linalg.norm(o, axis=1)[:, None]
    q = deep+(1-deep)*S.rng.random(n)**.6
    c = P[k]+o*(size*q)[:, None]*[1, 1, flat]
    mid = P.mean(0)
    ext = np.ptp(P, axis=0)/2+size
    out = (c-mid)/ext
    far = np.clip(np.linalg.norm(out, axis=1), 0, 1.2)
    N = o*.6+out*.8+[0, 0, .35]
    N /= np.maximum(np.linalg.norm(N, axis=1), 1e-9)[:, None]
    u = o*.8+out*.4+S.rng.normal(0, .45, (n, 3))+[0, 0, .25-droop]
    u /= np.linalg.norm(u, axis=1)[:, None]
    f = N+S.rng.normal(0, .45, (n, 3))
    f -= (f*u).sum(1)[:, None]*u
    f /= np.maximum(np.linalg.norm(f, axis=1), 1e-9)[:, None]
    lo, hi = lin(tint[0]), lin(tint[1])
    t = np.clip(.38+.32*N[:, 2]+.3*(far-.7)+S.rng.uniform(-.22, .22, n)+sun*out[:, 2], 0, 1)
    T = (lo+(hi-lo)*t[:, None])*np.clip(.45+.6*far, .45, 1.05)[:, None]*S.rng.uniform(.88, 1.1, (n, 1))
    return flats(c, u, f, L*S.rng.uniform(.75, 1.25, n), wide, kind, T, N)


def flats(C, U, N, L, wide, kind, tint, nrm):
    """Two-triangle picture cards rooted at C, growing along U and facing N; nrm is the shading normal."""
    C, U, N, nrm = (np.asarray(a, float) for a in (C, U, N, nrm))
    n = len(C)
    U = U/np.linalg.norm(U, axis=1)[:, None]
    N = N-(N*U).sum(1)[:, None]*U
    N /= np.maximum(np.linalg.norm(N, axis=1), 1e-9)[:, None]
    R = np.cross(U, N)
    L = np.broadcast_to(L, n)[:, None]
    W = L*wide/2
    V = np.stack([C-R*W, C+R*W, C+R*W+U*L, C-R*W+U*L], 1).reshape(-1, 3)
    F = (np.arange(n)[:, None, None]*4+np.array([(0, 1, 2), (0, 2, 3)])).reshape(-1, 3)
    uv = np.tile([[0, 1], [1, 1], [1, 0], [0, 0]], (n, 1)).astype(float)
    nrm = nrm/np.maximum(np.linalg.norm(nrm, axis=1), 1e-9)[:, None]
    return emit(V, F, kind+'#ffffff', tint=np.clip(np.repeat(tint, 4, 0), 0, 1), uv=uv, nrm=np.repeat(nrm, 4, 0))
