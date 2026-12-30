"""Helpers for the batch 1 models: flush panels in curved bodies, car shells, wheels and hands."""
from shapes import *  # noqa: F401,F403
from forge import S


def _solid(ps):
    import manifold3d as mf
    out = mf.Manifold()
    for p in ps:
        V, inv = np.unique(np.round(p.V, 6), axis=0, return_inverse=True)
        F = inv.reshape(-1)[p.F]
        F = F[(F[:, 0] != F[:, 1]) & (F[:, 1] != F[:, 2]) & (F[:, 0] != F[:, 2])]
        s = mf.Manifold(mf.Mesh64(V, F.astype(np.uint64)))
        if s.status() != mf.Error.NoError:
            raise ValueError(f'open solid: {s.status()}')
        out += s
    return out


def _put(s, m, soft=35, grain='y', tol=0):
    g = s.simplify(tol).to_mesh64() if tol else s.to_mesh64()
    V, F = np.asarray(g.vert_properties)[:, :3], np.asarray(g.tri_verts).astype(int)
    if not len(F):
        return None
    S.stack.append(np.eye(4))
    try:
        return emit(V, F, m, soft=soft, grain=grain)
    finally:
        S.stack.pop()


def panels(body, m, zones=(), cuts=(), soft=35, tol=0):
    """Split the skin of a closed body into flush pieces.

    zones are (tool, material, gap): tool(g) builds a closed solid grown by g, the piece inside it takes the material
    and a groove of that width is left round it. material None keeps the body colour. cuts are plain subtractions.
    """
    B = _solid(grab(body))
    for t in cuts:
        B -= _solid(grab(t))
    for tool, mat, gap in zones:
        T = _solid(grab(lambda: tool(0)))
        piece = B ^ T
        B -= _solid(grab(lambda: tool(gap))) if gap else T
        _put(piece, mat or m, soft, tol=tol)
    return _put(B, m, soft, tol=tol)


def grow(poly, g):
    p = np.asarray(poly, float)
    if area2(p) < 0:
        p = p[::-1]
    return inset(p, -g) if g else p


def slab(poly, x0, x1, plane='yz', r=0):
    """Tool: an outline pushed along the third axis from x0 to x1. r rounds its corners."""
    if r:
        poly = soften(poly, r)

    def f(g):
        at_ = {'yz': ((x0+x1)/2, 0, 0), 'xz': (0, (x0+x1)/2, 0), 'xy': (0, 0, x0)}[plane]
        extr(grow(poly, g), abs(x1-x0), at_, 'iron', plane, b=0)
    return f


def soften(poly, r, n=4):
    p = np.asarray(poly, float)
    out = []
    for a, b, c in zip(np.roll(p, 1, 0), p, np.roll(p, -1, 0)):
        u, v = a-b, c-b
        lu, lv = np.linalg.norm(u), np.linalg.norm(v)
        d = min(r, lu*.45, lv*.45)
        s, e = b+u/lu*d, b+v/lv*d
        t = np.linspace(0, 1, n)[:, None]
        out.append((1-t)**2*s+2*t*(1-t)*b+t*t*e)
    return np.vstack(out)


def curve(keys, t):
    """Smooth 1D interpolation through (t, value) keys."""
    from scipy.interpolate import PchipInterpolator
    k = np.asarray(keys, float)
    return PchipInterpolator(k[:, 0], k[:, 1])(t)


def alloy(r, w, side=1, rim='steel', hub=.66, spokes=5, style='twin', caliper='paint#b3261e'):
    """Detailed road wheel about X at the current frame, face toward side."""
    R = r*hub
    lathe([(R*1.0, -w*.40), (R*1.05, -w*.47), (r*.86, -w*.52), (r*.94, -w*.47), (r*.985, -w*.36), (r, -w*.22), (r, -w*.2), (r*.972, -w*.195), (r*.972, -w*.155),
           (r, -w*.15), (r, -w*.03), (r*.972, -w*.025), (r*.972, w*.025), (r, w*.03), (r, w*.15), (r*.972, w*.155), (r*.972, w*.195), (r, w*.2), (r, w*.22),
           (r*.985, w*.36), (r*.94, w*.47), (r*.86, w*.52), (R*1.05, w*.47), (R, w*.40), (R*.97, 0), (R, -w*.40)], m='tyre', seg=36, axis='x')
    for i in ring(30, r*.985, axis='x'):
        for s in sides():
            box(w*.17, r*.012, r*.03, (s*w*.3, 0, 0), 'black', (0, 0, s*20), c=True, b=0)
    lathe([(R*.9, -w*.42), (R*1.03, -w*.46), (R*1.05, -w*.42), (R*1.0, -w*.3), (R*1.0, w*.3), (R*1.05, w*.42), (R*1.03, w*.46), (R*.95, w*.44), (R*.92, w*.3), (R*.9, 0), (R*.9, -w*.42)],
          m=rim, seg=36, axis='x')
    cyl(R*.72, w*.06, (side*w*.02, 0, 0), 'steel', axis='x', seg=32)
    cyl(R*.34, w*.3, (side*w*.05, 0, 0), 'gunmetal', axis='x', seg=20)
    with at(side*w*.02, 0, 0, (28, 0, 0)):
        extr([(R*.74*math.cos(a), R*.74*math.sin(a)) for a in np.linspace(-.5, .5, 7)]+[(R*.45*math.cos(a), R*.45*math.sin(a)) for a in np.linspace(.5, -.5, 7)],
             w*.26, (0, 0, 0), caliper, 'yz')
    with at(side*w*.3, 0, 0, (0, 0, 0 if side > 0 else 180)):
        cyl(R*.24, w*.14, (0, 0, 0), rim, axis='x', seg=20)
        cyl(R*.13, w*.17, (0, 0, 0), 'chrome', axis='x', seg=16)
        for i in ring(5, R*.185, 36, axis='x'):
            cyl(R*.026, w*.17, (0, 0, 0), 'darksteel', axis='x', seg=6)
        for i in ring(spokes, 0, axis='x'):
            for k in ((-1, 1) if style == 'twin' else (0,)):
                o = k*R*.11
                loft([[(-w*.04+x*w*.05-c, y0+y*q, z) for x, y in ((-1, -1), (.6, -1), (1, -.6), (1, .6), (.6, 1), (-1, 1))]
                      for z, y0, q, c in ((R*.16, o*.55, R*.06, -w*.02), (R*.45, o*.85, R*.05, 0), (R*.8, o*1.5, R*.05, w*.03), (R*.96, o*2.1, R*.075, w*.05))], rim, soft=30)
    tube([(side*w*.42, 0, R*.98), (side*w*.5, 0, R*.92)], R*.014, 'black', 6, 0)


def saloon(c, L=4.55, W=1.82, r=.335, wb=2.72, rim='steel', taxi=False, spokes=5, trim='chrome'):
    """Modern four-door: lofted lower body and cabin with flush glass, lights, doors, grille and bumpers."""
    c = c if '#' in c[1:] else 'carpaint'+c
    f, b, w = -L/2, L/2, W/2
    ax = (-wb/2-.02, wb/2-.02)
    n = 34
    ys = np.unique(np.r_[f+np.array([0, .012, .035, .08]), np.linspace(f+.15, b-.15, n), b-np.array([.08, .035, .012, 0])])
    top = curve([(f, .60), (f+.06, .66), (f+.25, .745), (f+.6, .82), (-.85, .925), (0, .94), (1.2, .965), (b-.35, .99), (b-.1, .985), (b-.03, .955), (b, .9)], ys)
    half = curve([(f, .60), (f+.03, .685), (f+.12, .775), (f+.35, .855), (f+.8, .9), (0, .905), (b-.8, .905), (b-.35, .87), (b-.12, .80), (b-.03, .73), (b, .66)], ys)*w/.905
    low = curve([(f, .33), (f+.05, .25), (f+.3, .2), (0, .19), (b-.4, .22), (b-.06, .29), (b, .37)], ys)
    R = []
    for y, t, h, z in zip(ys, top, half, low):
        d = t-z
        q = np.array([(0, z), (h*.7, z), (h*.9, z+.012), (h*.955, z+.05*d/.7), (h*.965, z+.2*d), (h*.985, z+.42*d), (h, z+.66*d), (h*.995, z+.76*d),
                      (h*.972, z+.86*d), (h*.93, z+.945*d), (h*.84, t), (h*.6, t+.016), (h*.3, t+.024), (0, t+.026)])
        q = np.vstack([q[:3], spline(q[2:], 4)[1:]])
        q = np.vstack([q, (q*[-1, 1])[-2:0:-1]])
        R.append(np.c_[q[:, 0], np.full(len(q), y), q[:, 1]])
    F0, F1 = ax[0]-r*1.2, ax[0]+r*1.2
    G0 = ax[1]-r*1.2
    door = [soften([(F1+.06, .30), (F1+.02, .60), (-.80, 1.1), (.10, 1.1), (.12, .30)], .05), soften([(.135, .30), (.115, 1.1), (1.2, 1.1), (1.17, .82), (G0+.02, .56), (G0-.08, .30)], .05)]
    zones = []
    for s in sides():
        zones += [(slab(d, s*(w-.12), s*(w+.2)), None, .006) for d in door]
        # lamps wrap the corners
        zones += [(slab(soften([(s*.40, .585), (s*.44, .69), (s*.80, .765), (s*.95, .75), (s*.95, .66), (s*.70, .605)], .02), f-.1, f+.5, 'xz'), 'glass#dfe9f2', .004),
                  (slab(soften([(s*.42, .74), (s*.42, .86), (s*.95, .90), (s*.95, .76)], .02), b-.42, b+.1, 'xz'), 'gloss#b0141a', .004),
                  (slab(rrect(.17, .13, .03, x=ax[1]+.02, y=.78), s*(w-.1), s*(w+.2)), None, .005)]
    zones += [(slab(soften([(-.78, f+.10), (-.70, -.93), (.70, -.93), (.78, f+.10)], .06), .55, 1.2, 'xy'), None, .006),
              (slab(soften([(-.68, b-.55), (-.66, b-.02), (.66, b-.02), (.68, b-.55)], .05), .7, 1.2, 'xy'), None, .006)]
    grille = soften([(-.33, .47), (-.38, .665), (.38, .665), (.33, .47)], .03)
    lowin = soften([(-.62, .27), (-.52, .40), (.52, .40), (.62, .27)], .03)
    cuts = [lambda y=y: cyl(r*1.17, W*2, (0, y, r+.01), axis='x', seg=64) for y in ax]
    cuts += [lambda: slab(grille, f-.2, f+.1, 'xz')(0), lambda: slab(lowin, f-.2, f+.13, 'xz')(0),
             lambda: slab(rrect(.56, .15, .02, x=0, y=.70), b-.03, b+.2, 'xz')(0)]
    panels(lambda: loft(R, c), c, zones, cuts, tol=.0005)
    box(W-.36, L-.5, .4, (0, 0, .212), 'black')
    for y in ax:
        for s in sides():
            a = np.radians(np.linspace(-8, 188, 25))
            hw = float(np.interp(y, ys, half))
            tube([(s*(hw-.012-.02*abs(math.cos(t))), y+r*1.175*math.cos(t), r+.01+r*1.175*math.sin(t)) for t in a], .012, c, 8, 0)
    # lamp internals behind clear lenses
    for s in sides():
        for i, x in enumerate((.56, .72)):
            y = float(np.interp(.0, [0], [f+.10+i*.07]))
            cyl(.045, .05, (s*x, y+.03, .668+i*.02), 'chrome', axis='y', seg=20)
            ball(.034, (s*x, y+.004, .668+i*.02), 'glow#f4f8ff', s=(1, .5, 1), seg=16)
        cyl(.04, .02, (s*.6, f+.075, .335), 'glow#fff3d0', axis='y', seg=16)
    # grille, plates and trim
    for i in range(6):
        box(.72-.012*i, .012, .008, (0, f+.05, .64-i*.031), trim, c=True, b=.002)
    for i in range(23):
        box(.006, .01, .19, (-.33+i*.03, f+.06, .57), 'black', c=True, b=0)
    tube(np.c_[grille[:, 0], np.full(len(grille), f+.012), grille[:, 1]], .009, trim, 8, 0, True)
    for i in range(5):
        box(1.05+.03*i, .012, .007, (0, f+.09, .385-i*.025), 'black', c=True, b=0)
    cyl(.045, .012, (0, f-.0, .69), 'chrome', axis='y', seg=24)
    for y, z in ((f-.012, .43), (b-.028, .70)):
        box(.5, .012, .115, (0, y, z), 'paint#eceae2', c=True, b=.004)
        box(.52, .01, .135, (0, y+(.006 if y < 0 else -.006), z), 'black', c=True, b=.004)
        for i, ch in enumerate((-.17, -.105, -.04, .06, .12, .18)):
            box(.034, .006, .062, (ch, y-(.007 if y < 0 else -.007), z), 'black', c=True, b=0)
    box(1.1, .1, .07, (0, b-.045, .33), 'black', c=True, b=.03)
    for s in sides():
        pipe(.036, .029, .16, (s*.5, b-.05, .30), 'chrome', axis='y')
    # cabin
    y0, y1, z0, z1 = -1.02, 1.62, .88, 1.415
    rows = []
    for k in np.r_[np.linspace(0, 1, 15), 1.03, 1.055, 1.07]:
        e = min(k, 1)
        q = 1-(1-e)**1.0
        cy0 = y0+(.0+1.02)*(e**.92)-.0
        cy1 = y1-.70*(e**1.25)
        hw = .80-.215*e**1.35
        o = {1.03: .05, 1.055: .14, 1.07: .3}.get(round(float(k), 3), 0)
        z = z0+(z1-z0)*q+{1.03: .016, 1.055: .030, 1.07: .040}.get(round(float(k), 3), 0)
        p = rrect(2*(hw-o), cy1-cy0-2*o, .16-.02*e, 7)
        # bow the screens out
        p = np.vstack([np.linspace(p[i], p[(i+1) % 28], 9)[:-1] if i % 7 == 6 else p[i:i+1] for i in range(28)])
        bow = .10*(1-e*.4)*(1-(p[:, 0]/max(hw-o, .01))**2)
        p[:, 1] += np.where(p[:, 1] < 0, -bow, bow)+(cy0+cy1)/2
        rows.append(np.c_[p, np.full(len(p), z)])
    rows = np.array(rows)
    g = .022
    side = soften([(-.68, .985), (-.02, 1.355), (.86, 1.355), (1.30, 1.0), (1.2, .985)], .05)
    split = [np.array(side)[np.array(side)[:, 0] < .09], np.array(side)[np.array(side)[:, 0] > .15]]
    split = [soften([(-.70, .985), (-.03, 1.36), (.075, 1.36), (.075, .985)], .025), soften([(.145, .985), (.145, 1.36), (.80, 1.36), (1.00, 1.22), (1.06, .985)], .025),
             soften([(1.09, .985), (1.04, 1.19), (1.34, 1.0), (1.33, .985)], .015)]
    gl = 'gloss#10181d'
    zs = [(slab(soften([(-.70, .95), (-.505, 1.375), (.505, 1.375), (.70, .95)], .05), -1.4, .12, 'xz'), gl, .004),
          (slab(soften([(-.66, 1.02), (-.50, 1.36), (.50, 1.36), (.66, 1.02)], .05), .86, 1.9, 'xz'), gl, .004)]
    for s in sides():
        zs += [(slab(q, s*.30, s*1.0), gl, .004) for q in split]
    panels(lambda: loft(rows, c, soft=50), c, zs, tol=.0005)
    for s in sides():
        # belt line, mirrors, handles, sills
        tube([(s*(.823-.0*abs(y)), y, .968+.012*(y+.7)/2) for y in np.linspace(-.72, 1.36, 12)], .007, trim, 6, 0)
        with at(s*.93, -.62, 1.0):
            sdf([((0, 0, .02), None, (.105, .06, .065)), ((s*.02, .01, .01), None, (.085, .06, .055))], .02, 30, c)
            box(.15, .008, .09, (s*.005, .06, -.022), 'chrome', b=.003)
            tube([(-s*.12, .01, -.05), (-s*.06, 0, -.02), (0, 0, 0)], [.022, .016, .018], 'black', 8)
        for y in (-.02, 1.0):
            hw = float(np.interp(y, ys, half))
            ball(.05, (s*(hw-.004), y, .80), 'black', s=(.3, 1.3, .5), seg=14, rows=8)
            tube([(s*(hw-.004), y-.08, .802), (s*(hw+.022), y-.055, .806), (s*(hw+.022), y+.055, .806), (s*(hw-.004), y+.08, .802)], .0095, c if not taxi else 'black', 8)
        box(.05, wb-r*2.7, .06, (s*(w*.945), -.02, .2), 'black', b=.02)
    # wipers, aerial
    for x in (-.45, .08):
        tube([(x, -1.09, .93), (x+.18, -1.0, 1.0), (x+.5, -.98, .985)], .0055, 'black', 6)
    extr([(0, 0), (.13, 0), (.13, .05), (.1, .055)], .03, (0, .72, 1.452), c, 'yz', b=.008)
    for s in sides():
        for i, y in enumerate(ax):
            with node(f"wheel_{'fr'[i]}{'l' if s > 0 else 'r'}", s*(w-.115), y, r):
                alloy(r, .215, s, rim, spokes=spokes)


def digits(at_, d, n=4, L=.05, r=.009, spread=.02, curl=0., up=(0, 0, 1), col=None, thumb=1):
    """Round cones for a hand: a palm from at_ along d with curled fingers, for use inside sdf()."""
    p, d, u = np.asarray(at_, float), np.asarray(d, float), np.asarray(up, float)
    d = d/np.linalg.norm(d)
    u = u-d*(u @ d)
    u /= np.linalg.norm(u)
    w = np.cross(d, u)
    k = (col,) if col else ()
    out = [(p, p+d*L*.55, r*1.9, r*1.7, *k), (p+w*r*1.3, p+w*r*1.6+d*L*.6, r*1.3, r*1.2, *k), (p-w*r*1.3, p-w*r*1.6+d*L*.6, r*1.3, r*1.2, *k)]
    for i in range(n):
        o = (i-(n-1)/2)*spread/max(n-1, 1)*2
        a = p+d*L*.7+w*o
        q, e = a, d+w*o*4
        for j, (f, g) in enumerate(((.42, 1), (.34, .9), (.26, .8))):
            t = curl*(j+.6)
            dd = e*math.cos(t)-u*math.sin(t)
            dd /= np.linalg.norm(dd)
            b = q+dd*L*f*(1-.12*abs(i-(n-1)/2))
            out.append((q, b, r*g, r*g*.88, *k))
            q = b
    if thumb:
        a = p+d*L*.12+w*thumb*r*2.2
        b = a+(d*.55+w*thumb*.7-u*curl*.35)*L*.42
        out += [(a, b, r*1.15, r, *k), (b, b+(d*.85+w*thumb*.1-u*curl*.6)*L*.32, r, r*.8, *k)]
    return out


def wrap(pts, r, turns, w, m='cloth', t=.004, tint=None):
    """Bandage or leather strip wound round a limb given as points with radii."""
    P = spline(pts, 6)
    n = turns*14
    s = np.linspace(0, 1, n)
    C = np.stack([np.interp(s, np.linspace(0, 1, len(P)), P[:, i]) for i in range(3)], 1)
    rr = np.interp(s, np.linspace(0, 1, np.size(r)), r)
    T = np.gradient(C, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    u = np.cross(T, (.31, .9, .2))
    u /= np.linalg.norm(u, axis=1)[:, None]
    v = np.cross(T, u)
    a = s*turns*TAU
    N = np.cos(a)[:, None]*u+np.sin(a)[:, None]*v
    R = []
    for i in range(n):
        c = C[i]+N[i]*(rr[i]+.0012*math.sin(i*1.7))
        R.append([c-T[i]*w/2, c-T[i]*w*.3+N[i]*t, c+T[i]*w*.3+N[i]*t*1.2, c+T[i]*w/2])
    return loft(R, m, soft=60, tint=tint)


def fuller_blade(L, w, t, tip=.12, fuller=.62, m='steel', at_=(0, 0, 0), rot=(0, 0, 0), taper=.72, fw=.3):
    """Double-edged blade with a hollow-ground fuller, ridge and honed edge bevels."""
    z = np.r_[np.linspace(0, L-tip, 16), L-tip*(1-np.array([.25, .5, .72, .88, .97, 1.]))]
    R = []
    for q in z:
        k = 1-(1-taper)*min(q/(L-tip), 1)
        e = 1 if q <= L-tip else max(1-((q-L+tip)/tip)**1.8, .004)
        a, h = w/2*k*e, t/2*(1-.35*q/L)*max(e, .06)**.6
        f = h*.55*np.clip((fuller*L-q)/(.06*L), 0, 1)
        half = [(a, 0), (a*.80, h*.62), (a*fw*1.25, h), (a*fw*.8, h-f*.7), (0, h-f if f > 1e-6 else h*1.04), (-a*fw*.8, h-f*.7), (-a*fw*1.25, h), (-a*.80, h*.62)]
        ring_ = half+[(-x, -y) for x, y in half]
        R.append([(x, y, q) for x, y in ring_])
    return loft(R, m, at_, rot, soft=16, grain='z')


def rivet(p, r, rot=(0, 0, 0), m='iron#5b5d63'):
    with at(*p, rot=rot):
        lathe([(0, 0), (r*1.25, 0), (r*1.2, r*.2), (r*.95, r*.55), (r*.5, r*.85), (0, r*.95)], m=m, seg=10, soft=60)


def bolt(p, r, rot=(0, 0, 0), m='steel', washer=True):
    """Hex head on a washer, standing along local Z."""
    with at(*p, rot=rot):
        if washer:
            cyl(r*1.45, r*.25, (0, 0, 0), m, seg=14, b=0)
        cyl(r, r*.85, (0, 0, r*.2), m, seg=6, b=r*.12)


def screw(p, r, rot=(0, 0, 0), m='steel'):
    with at(*p, rot=rot):
        lathe([(0, 0), (r, 0), (r, r*.3), (r*.8, r*.5), (r*.32, r*.5), (r*.28, r*.2), (0, r*.2)], m=m, seg=12)


def tinted(fn, lo=.75, hi=1.08):
    """Give the parts fn makes one shared tone, so neighbouring boards or stones differ."""
    n = len(S.parts)
    fn()
    k = np.array([rand(lo, hi)]*3)*[1, rand(.95, 1.), rand(.87, .99)]
    for p in S.parts[n:]:
        old = p.tint if isinstance(p.tint, np.ndarray) else 1.
        p.tint = np.ones((len(p.V), 3))*old*k


def louvres(w, h, n, at_=(0, 0, 0), m='black', rot=(0, 0, 0), d=.01, frame=None):
    """Slatted vent in the XZ plane facing -Y."""
    with at(*at_, rot=rot):
        box(w, d*.4, h, (0, d*.3, 0), 'black', c=True, b=0)
        for i in range(n):
            box(w*.94, d, h/n*.5, (0, 0, -h/2+(i+.5)*h/n), m, (35, 0, 0), c=True, b=d*.12)
        if frame:
            for s in sides():
                box(w+h*.12, d*1.3, h*.06, (0, 0, s*h*.53), frame, c=True, b=d*.2)
                box(h*.06, d*1.3, h*1.12, (s*(w/2+h*.03), 0, 0), frame, c=True, b=d*.2)


def slabstone(w, d, h, at_=(0, 0, 0), m='stone', rot=(0, 0, 0), rough=.012, n=9, taper=1., seed=None, chips=5, soft=32):
    """Hewn block: a finely divided box with worn, wandering edges and knocked-off corners. at_ is its base centre."""
    e = max(n, 5)
    size = np.array([w, d, h])
    V, F = [], []
    g = np.linspace(-1, 1, e)
    for a in range(3):
        u, v = (a+1) % 3, (a+2) % 3
        for s in (-1, 1):
            o = len(V)
            for i in g:
                for j in g:
                    p = np.zeros(3)
                    p[a], p[u], p[v] = s, i, j
                    V.append(p)
            for i in range(e-1):
                for j in range(e-1):
                    q = [o+i*e+j, o+(i+1)*e+j, o+(i+1)*e+j+1, o+i*e+j+1]
                    q = q if s > 0 else q[::-1]
                    F += [(q[0], q[1], q[2]), (q[0], q[2], q[3])]
    V = np.array(V)
    sd = S.count+11 if seed is None else seed
    r = np.random.default_rng(sd)
    k = min(size)*.09
    H = size/2
    inner = H-k
    P = V*H
    c = np.clip(P, -inner, inner)
    o = P-c
    L = np.linalg.norm(o, axis=1)
    P = np.where(L[:, None] > 1e-9, c+o/np.maximum(L, 1e-9)[:, None]*np.minimum(L, k)[:, None], P)
    for _ in range(chips):
        q = np.sign(r.normal(size=3))*H
        q[r.integers(3)] *= r.uniform(-1, 1)
        q[r.integers(3)] *= r.choice([1, r.uniform(-1, 1)])
        dn = q/H+r.normal(0, .35, 3)
        dn /= np.linalg.norm(dn)
        t = P @ dn-(q @ dn-min(size)*r.uniform(.03, .11))
        P -= np.where(t > 0, t, 0)[:, None]*dn
    nr = P/np.maximum(np.linalg.norm(P/H, axis=1), 1e-9)[:, None]/H
    P += (V*.5+nr*.0)*rough*np.minimum(waves(P/max(size), 7, sd), 1)[:, None]
    P[:, :2] *= 1+(taper-1)*(P[:, 2:]/h+.5)
    P[:, 2] += h/2
    return emit(P, np.array(F), m, at_, rot, soft=soft)


def rune(kind, s, at_, m, rot=(0, 0, 0), t=.004):
    """Angular glyph made of strokes, in the XZ plane, s tall."""
    G = {0: [(0, 0, 0, 1), (0, 1, .5, .7), (0, .6, .5, .3)], 1: [(0, 0, 0, 1), (.5, 0, .5, 1), (0, .7, .5, .3)], 2: [(.25, 0, .25, 1), (0, .75, .25, 1), (.5, .75, .25, 1)],
         3: [(0, 0, .5, 1), (0, 1, .5, 0), (0, 0, 0, 1)], 4: [(0, .5, .25, 1), (.25, 1, .5, .5), (.5, .5, .25, 0), (.25, 0, 0, .5)], 5: [(0, 0, 0, 1), (0, 1, .5, .5), (.5, .5, 0, .35), (0, .35, .5, 0)],
         6: [(.25, 0, .25, 1), (0, .3, .5, .7)], 7: [(0, 0, .3, .5), (.3, .5, 0, 1), (.3, 0, .6, .5), (.6, .5, .3, 1)]}[kind % 8]
    with at(*at_, rot=rot):
        for x0, z0, x1, z1 in G:
            beam(((x0-.25)*s, 0, z0*s), ((x1-.25)*s, 0, z1*s), t*2, s*.11, m, up=(0, 1, 0)) if 0 else rod(((x0-.25)*s, 0, z0*s), ((x1-.25)*s, 0, z1*s), s*.055, m, seg=6)


def candle(h, r, at_=(0, 0, 0), lit=True, m='wax'):
    with at(*at_):
        a = [(0, 0), (r*1.02, 0), (r, h*.1), (r*.98, h*.8), (r*1.03, h-.12*r), (r*.92, h), (r*.55, h-r*.35), (0, h-r*.45)]
        lathe(a, m=m, seg=20, sm=2, soft=70)
        for i in range(5):
            t = rand(0, TAU)
            L = rand(.25, .7)*h
            tube([(r*.93*math.cos(t), r*.93*math.sin(t), h-.05*r), (r*1.04*math.cos(t), r*1.04*math.sin(t), h-L*.5), (r*1.03*math.cos(t), r*1.03*math.sin(t), h-L)], [r*.1, r*.13, r*.2], m, 8, 3)
        blobs = [ball(rand(.16, .3)*r, (r*1.12*math.cos(q), r*1.12*math.sin(q), rand(0, .1)*r), m, s=(1.3, 1.3, .6), seg=10, rows=6) for q in (rand(0, TAU) for _ in range(5))]
        tube([(0, 0, h-r*.5), (r*.04, 0, h), (r*.12, 0, h+r*.4)], r*.06, 'black', 6)
        if lit:
            lathe([(0, 0), (r*.3, r*.35), (r*.36, r*.8), (r*.2, r*1.6), (r*.06, r*2.3), (0, r*2.6)], (r*.08, 0, h+r*.1), 'glow#ffc46a*1.6', 14, sm=3)
    return blobs


def round_loft(rows, m, seg=48, at_=(0, 0, 0), soft=60, wob=(), tint=None, caps=True):
    """A turned shape whose rings may wander: rows of (radius, height), wob of (lobes, depth, twist)."""
    a = np.arange(seg)*TAU/seg
    R = []
    for r, z in rows:
        k = 1+sum(d*np.sin(a*n+t*z) for n, d, t in wob)
        R.append(np.c_[r*k*np.cos(a), r*k*np.sin(a), np.full(seg, z)])
    k = len(S.parts)
    loft(R, m, at_, soft=soft, caps=caps)
    if tint is not None:
        paint(S.parts[k], tint)
    return S.parts[k]


def paint(p, fn):
    """Colour one part by a function of its local points: fn(V) gives one hex-free linear rgb row each."""
    p.tint = np.clip(np.asarray(fn(p.local), float), 0, 1.6)
    if '#' not in p.mat:
        p.mat += '#ffffff'
    return p


def blend(t, *cols):
    """Mix hex colours along t in 0..1."""
    c = np.array([lin(x) for x in cols])
    t = np.clip(np.asarray(t, float), 0, 1)*(len(c)-1)
    return np.stack([np.interp(t, range(len(c)), c[:, i]) for i in range(3)], -1)


def dots(n, r, start=0.):
    """Even scatter on a disc of radius r."""
    return [(r*math.sqrt((i+.5)/n)*math.cos(i*2.39996+start), r*math.sqrt((i+.5)/n)*math.sin(i*2.39996+start)) for i in range(n)]


def pillow(at_, rot, W, D, T, m, trim=None, seed=0, n=(30, 22), square=3.2, crown=.42):
    """A stuffed cushion lying in its own xy plane, corners drawn out, creased at the seams, piped if trim is given."""
    with at(*at_, rot=rot):
        def side(top):
            def g(u, v):
                a, b = 2*u-1, 2*v-1
                k = max((1-abs(a)**square)*(1-abs(b)**square), 0)
                pa, pb = 1-.075*(1-b*b)*abs(a)**4, 1-.055*(1-a*a)*abs(b)**4
                r = .03*T*math.sin(a*9+seed+b*4)*math.sin(b*8-a*3)+.03*T*math.sin(a*19+seed)*b*b
                return a*W/2*pa, b*D/2*pb, top*(T/2*k**crown+r*k**.5)
            return g
        top = side(1)
        sheet(top, *n, m, 0, soft=75)
        first = len(S.parts)-1
        sheet(lambda u, v: side(-1)(1-u, v), n[0]*2//3, n[1]*2//3, m, 0, soft=75)
        rim = [top(u, 0)[:2] for u in np.linspace(0, 1, 15)]+[top(1, v)[:2] for v in np.linspace(0, 1, 11)[1:]] + \
            [top(u, 1)[:2] for u in np.linspace(1, 0, 15)[1:]]+[top(0, v)[:2] for v in np.linspace(1, 0, 11)[1:-1]]
        tube([(a, b, 0) for a, b in rim], min(.006, T*.035+.002), trim or m, 6, 0, True)
    return S.parts[first]
