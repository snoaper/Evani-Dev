"""Batch 6: ancient temples and landmarks."""
from batch_06_parts import *  # noqa: F401,F403

AN = 'open-world-adventure metroidvania city-builder grand-strategy'
BOX = np.array([(x, y, z) for z in (0, 1) for y in (-.5, .5) for x in (-.5, .5)])
BF = np.array([(4, 5, 7), (4, 7, 6), (0, 1, 5), (0, 5, 4), (2, 6, 7), (2, 7, 3), (0, 4, 6), (0, 6, 2), (1, 3, 7), (1, 7, 5)])  # no underside
BN = np.repeat([(0, 0, 1), (0, -1, 0), (0, 1, 0), (-1, 0, 0), (1, 0, 0)], 2, 0)


def masonry(B, m, tone=.12, wear=.05, seed=1, gap=.012, core=False):
    """Many cut stones as one mesh. B holds (x, y, z, sx, sy, sz[, turn]); z is the base. Stones differ in tone and
    lose a corner here and there. core: stones wrap a solid middle, so faces turned towards it are left out."""
    g = np.random.default_rng(seed)
    V, F, C = [], [], []
    base = lin('#'+m.split('#')[1])*1.12
    for i, b in enumerate(B):
        x, y, z, sx, sy, sz = b[:6]
        s = np.array([max(sx-gap, .01), max(sy-gap, .01), max(sz-gap*.6, .01)])
        k = min(s)*wear
        P = BOX*s+np.c_[-np.sign(BOX[:, 0])*g.uniform(0, k, 8), -np.sign(BOX[:, 1])*g.uniform(0, k, 8), np.where(BOX[:, 2] > .5, -g.uniform(0, k, 8), 0)]
        if g.random() < .3 and wear > .02:
            j = g.integers(4, 8)
            P[j] -= np.r_[np.sign(BOX[j, :2]), 1]*k*g.uniform(1, 3.2)
        a = math.radians((b[6] if len(b) > 6 else 0)+g.uniform(-.25, .25)*(wear > .02))
        M = np.array([[math.cos(a), math.sin(a), 0], [-math.sin(a), math.cos(a), 0], [0, 0, 1]])
        V.append(P @ M+[x, y, z])
        F.append(BF[(BN @ M @ [x, y, 0] > -.05) | (not core)]+8*i)
        C.append(np.tile(base*g.uniform(1-tone, 1+tone*.6)*(1+np.array([.35, 0, -.35])*g.uniform(-tone, tone)*.5), (8, 1)))
    return emit(np.vstack(V), np.vstack(F), m.split('#')[0]+'#ffffff', soft=8, tint=np.clip(np.vstack(C), 0, 1))


def course(a, b, z, h, d, L, off=0.):
    """One row of stones from a to b (plan points) as masonry entries: h high, d deep, about L long."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    D = np.linalg.norm(b-a)
    n = max(1, round(D/L))
    e = np.unique(np.clip(np.r_[0, (np.arange(n)+off+(off == 0))/n, 1], 0, 1))
    t = math.degrees(math.atan2(*(b-a)[::-1]))
    return [(*(a+(b-a)*(p+q)/2), z, D*(q-p), d, h, t) for p, q in zip(e, e[1:]) if q-p > .02]


def ground(rx, ry, h, m, seed=2, n=48, rows=8, rough=.09, bump=.12):
    """Uneven terrain patch thinning out to its edge."""
    g = np.random.default_rng(seed)
    p = g.uniform(0, TAU, 4)

    def f(u, v):
        a = u*TAU
        k = 1+rough*(math.sin(3*a+p[0])+.6*math.sin(5*a+p[1])+.2*math.sin(9*a+p[2]))
        q = 1-v
        return rx*k*q*math.cos(a), ry*k*q*math.sin(a), h*(1-q**4)
    sheet(f, n, rows, m, 0, soft=70)
    R = max(rx, ry)
    rework(S.parts[-1], lambda V, N: bump*h*waves(V, 9/R, seed)*np.clip(V[:, 2]/h*2, 0, 1),
           lambda V, N, C: mix(mix(lin('#'+m.split('#')[1])*.72, lin('#'+m.split('#')[1])*1.25, np.clip(.5+.55*waves(V, 14/R, seed+3)+.3*waves(V, 40/R, seed+4), 0, 1)), '#6e5f3e', np.clip(2.2*(waves(V, 7/R, seed+6)-.45), 0, .7)*('moss' in m)))
    if '#' in m:
        S.parts[-1].mat = m.split('#')[0]+'#ffffff'


def stair(w, y0, y1, z0, z1, n, m, seed=3):
    """Straight flight rising from y0 to y1, each step cut from a few slabs."""
    B = []
    dy = (y1-y0)/n
    for i in range(n):
        z = z0+(z1-z0)*i/n
        for j in range(3):
            B.append(((j-1)*w/3, y0+dy*(i+.5)+.0, z, w/3, abs(dy)*1.5, (z1-z0)/n+.02))
    masonry(B, m, .1, .05, seed, .008)


@asset('buildings', 'temple-greek-columns', AN, 'ancient ruin marble acropolis')
def _():
    m, w = 'marble', 'stone#e2dccf'
    ground(6.6, 9.2, .12, 'soil#a89a7c', 4)
    # three-step platform laid in separate blocks
    for i in range(3):
        W, D, z = 9.6-i*.6, 14.6-i*.6, .08+i*.29
        box(W-.6, D-.6, .262, (0, 0, z), w, b=0)
        B = []
        for s in sides():
            B += course((-W/2, s*(D/2-.3)), (W/2, s*(D/2-.3)), z, .29, .6, 1.2, .5*(i % 2))
            B += course((s*(W/2-.3), -D/2+.6), (s*(W/2-.3), D/2-.6), z, .29, .6, 1.2, .5*(i % 2))
        masonry(B, w, .08, .05, i+3, core=True)
    B = [(-3.9+i*1.3+.65, -6.3+j*1.26+.63, .93, 1.3, 1.26, .03) for i in range(6) for j in range(10)]
    masonry(B, w, .1, 0, 9, .012)
    z0 = .95
    P = [(x, y) for y in (-6.0, 6.0) for x in np.linspace(-3.5, 3.5, 6)]+[(x, y) for x in (-3.5, 3.5) for y in np.linspace(-6, 6, 9)[1:-1]]

    def drum(n0, n1, r0, r1):
        """Fluted shaft from height n0 to n1 with sharp arrises."""
        k = 20
        t = np.arange(k*2)*TAU/(k*2)
        f = np.where(np.arange(k*2) % 2 == 0, 1.0, .935)
        loft([np.c_[np.cos(t)*f*r, np.sin(t)*f*r, np.full(len(t), z)] for r, z in ((r0, n0), (r1, n1))], w, soft=22)
    def col():
        for a, b, r0, r1 in ((0, 1.34, .42, .4), (1.36, 2.7, .399, .362), (2.72, 4.05, .361, .315)):
            drum(a, b, r0, r1)
        lathe([(.315, 4.05), (.34, 4.08), (.34, 4.12), (.45, 4.24), (.475, 4.3), (.46, 4.32)], m=w, seg=22, soft=50)
        box(1.0, 1.0, .17, (0, 0, 4.32), w, b=.015)
    stamp(col, [((x, y, z0), (0, 0, 1)) for x, y in P])
    # cella with coursed walls, bronze doors and a porch of two columns
    B = []
    for j in range(9):
        z, o = z0+j*.5, .5*(j % 2)
        for s in sides():
            B += course((s*2.2, -4.4), (s*2.2, 4.4), z, .5, .36, 1.5, o)
        B += course((-2.02, 4.4), (2.02, 4.4), z, .5, .36, 1.0, o)
        if j < 7:
            B += course((-2.02, -4.4), (-.95, -4.4), z, .5, .36, .6, o)+course((.95, -4.4), (2.02, -4.4), z, .5, .36, .6, o)
        else:
            B += course((-2.02, -4.4), (2.02, -4.4), z, .5, .36, 1.35, o)
    masonry(B, w, .07, .03, 11)
    for s in sides():
        box(.16, .5, 3.5, (s*.87, -4.42, z0), m, b=.01)
        with at(s*.4, -4.3, z0):
            box(.78, .08, 3.36, m='gold', b=.01)
            for i in range(4):
                box(.58, .03, .62, (0, -.05, .16+i*.8), 'gold', b=.012)
                rivets([(x*.33, -.045, .14+i*.8+q) for x in sides() for q in (0, .33, .66)], .022, (0, -1, 0), 'gold')
            torus(.085, .016, (-s*.22, -.1, 1.75), 'gold', axis='y', seg=24, seg2=6)
    box(2.2, .56, .24, (0, -4.44, z0+3.5), m, b=.02)
    box(2.4, .62, .09, (0, -4.46, z0+3.74), m, b=.02)
    # architrave blocks, triglyphs and painted metopes, dentils, cornice
    z1 = z0+4.49
    B = []
    for s in sides():
        B += course((-3.95, s*6.0), (3.95, s*6.0), z1, .56, .8, 1.4)
        B += course((s*3.55, -5.6), (s*3.55, 5.6), z1, .56, .8, 1.5)
    masonry(B, w, .06, .03, 5)
    for a, b in ((8.06, 13.0),):
        for s in sides():
            box(a, .86, .06, (0, s*(b/2-.43), z1+.56), m, b=.006)
            box(.86, b-1.72, .06, (s*(a/2-.43), 0, z1+.56), m, b=.006)
    z2 = z1+.62
    box(7.7, 12.6, .5, (0, 0, z2), 'paint#2f5a8e', b=0)

    def tri():
        for k in (-1, 0, 1):
            box(.11, .05, .44, (k*.14, 0, 0), w, b=0)
        box(.44, .07, .06, (0, 0, .44), w, b=0)
        box(.4, .05, .04, (0, -.02, -.12), w, b=0)
    for s in sides():
        for k in range(11):
            with at(-3.6+k*.72, s*6.325, z2, (0, 0, 0 if s < 0 else 180)):
                tri()
        for k in range(17):
            with at(s*3.875, -6.0+k*.75, z2, (0, 0, 90*s)):
                tri()
        for k in range(10):
            with at(-3.24+k*.72, s*6.31, z2+.25, (0, 0, 0 if s < 0 else 180)):
                extr(circ(.115, 11), .05, m='gold', b=0)
                extr(star(6, .09, .04), .07, m='gold', b=0)
    box(8.4, 13.3, .09, (0, 0, z2+.5), m, b=.01)
    stamp(lambda: box(.13, .13, .09, (0, 0, 0), w, b=0), [((x, s*6.6, z2+.59), (0, 0, 1)) for s in sides() for x in np.arange(-4.0, 4.05, .25)]+[((s*4.1, y, z2+.59), (0, 0, 1)) for s in sides() for y in np.arange(-6.35, 6.4, .25)])
    box(8.7, 13.6, .13, (0, 0, z2+.68), m, b=.02)
    # pediments with a sculpted relief; roof of pan and cover tiles; akroteria
    z3 = z2+.81
    H, hw = 1.65, 4.25
    for s in sides():
        with at(0, s*6.35, z3, (0, 0, 0 if s < 0 else 180)):
            extr([(-hw+.25, 0), (hw-.25, 0), (0, H-.1)], .3, (0, .12, 0), 'paint#2f5a8e', b=0)
            for e in sides():
                with at(0, -.12, 0):
                    beam((e*(hw+.05), 0, .05), (0, 0, H+.06), .5, .16, m, (0, 1, 0))
                    beam((e*(hw-.3), -.05, .0), (0, -.05, H-.13), .5, .07, 'gold', (0, 1, 0))
            # figures: a standing pair, two seated, two reclining
            for e in sides():
                for x, h, ln in ((.32, 1.0, 0), (1.15, .72, .25), (2.2, .42, .8)):
                    k = h/1.0
                    sculpt([((e*x, -.06, h*.42), (e*(x+ln*.1), -.06, h*.72), .115*k**.5, .13*k**.5), ((e*x, -.1, h*.92), None, (.085*k**.4, .09, .1*k**.4), 0),
                            ((e*x, -.06, h*.4), (e*(x+ln), -.08, .06), .11*k**.5, .06), ((e*(x-.1), -.08, h*.68), (e*(x-.24), -.12, h*.45), .05, .04), ((e*(x+.1), -.08, h*.68), (e*(x+.25), -.13, h*.55+.1), .05, .04)], .05, 14, 'marble')
    L = math.hypot(H, hw+.2)
    for s in sides():
        a = math.degrees(math.atan2(H, hw))
        with at(0, 0, z3+H+.14, (0, s*a, 0)):
            box(L+.02, 13.2, .06, (s*L/2, 0, -.025), 'terracotta', b=0)
            n = 12
            for j in range(n):
                box(L/n*1.12, 13.3+.02*(j % 2), .035, (s*(j+.55)*L/n, 0, .037), 'plaster'+('#b9643f', '#aa583a')[j % 2], (0, s*-3, 0), b=0)
            stamp(lambda: extr(arc(.085, 0, 180, 4), L+.02, (0, 0, 0), 'plaster#c06c46', 'yz', b=0), [((s*L/2, -6.5+i*.5, .06), (0, 0, 1)) for i in range(27)])
            for i in range(27):
                extr(np.vstack([[(-.09, 0), (.09, 0)], arc(.09, 0, 180, 5, 0, .1)]), .05, (s*(L+.03), -6.5+i*.5, .02), 'plaster#c8764e', 'yz', b=0)
    cyl(.12, 13.4, (0, 0, z3+H+.2), 'plaster#c06c46', axis='y', seg=12)
    for y in sides():
        with at(0, y*6.7, z3+H+.18):
            for a in (-60, -30, 0, 30, 60):
                with at(rot=(0, a, 0)):
                    extr(spline([(-.03, .05), (-.085, .4), (0, .62-.0014*abs(a)), (.085, .4), (.03, .05)], 3, True), .05, m='gold', b=.012)
            ball(.1, (0, 0, .06), 'gold', seg=16, rows=10)
        for e in sides():
            with at(e*4.3, y*6.65, z3+.05):
                lathe([(.16, 0), (.18, .06), (.06, .12), (.17, .3), (.19, .42), (.15, .5), (.19, .54), (0, .54)], m=w, seg=20)
    # altar with a fire and offering steps
    with at(0, -8.0, .1):
        box(1.3, .9, .16, m=w, b=.02)
        box(.95, .6, .62, (0, 0, .16), w, b=.02)
        box(1.15, .78, .12, (0, 0, .78), w, b=.03)
        lathe([(0, 0), (.16, 0), (.3, .12), (.32, .15), (.27, .13), (0, .06)], (0, 0, .9), 'gold', 28)
        flame(.5, .2, (0, 0, .98))
    for i, (x, y, r_) in enumerate(((-4.9, -7.2, 20), (4.8, -6.6, -50))):
        with at(x, y, .28, (90, 0, r_)):
            drum(-.45, .45, .4, .385)
    for i in range(12):
        a = i*2.4
        tuft(12, .32, .035, .1, at_=(5.55*math.cos(a), 8.0*math.sin(a), .08), tint=('#6a7a34', '#b8b860'))


@asset('buildings', 'pyramid-egypt-great', AN, 'ancient desert tomb')
def _():
    c = 'stone#d0ae7a'
    ground(9.6, 9.6, .16, 'sand#d8bf8a', 3, rough=.05)
    n, W, H = 20, 12., 7.7
    B = []
    hh = H*.93/n
    for i in range(n):
        w = W*(1-i/(n+1.5))
        z = .1+i*hh
        box(w-.7, w-.7, hh, (0, 0, z), c, b=0)
        L = .62 if i < 6 else .5
        for s in sides():
            B += course((-w/2, s*(w/2-.24)), (w/2, s*(w/2-.24)), z, hh, .48, L, .5*(i % 2))
            B += course((s*(w/2-.24), -w/2+.48), (s*(w/2-.24), w/2-.48), z, hh, .48, L, .5*(i % 2))
    g = np.random.default_rng(3)
    B = [b if g.random() > .1 else (b[0]*rand(1, 1.012), b[1]*rand(1, 1.012), *b[2:]) for b in B if g.random() > .014 or b[2] < .3 or b[1] < -4]
    masonry(B, c, .15, .13, 5, .016, True)
    # smooth casing still in place under a gilded capstone
    zt = .1+n*hh
    wt = W*(1-(n-3)/(n+1.5))
    k = [(-1, -1), (1, -1), (1, 1), (-1, 1)]
    apex = zt+.85
    zb = .1+(n-3)*hh
    r0 = wt/2+.08
    q = lambda z: r0*(apex-z)/(apex-zb)
    zc = zt+.12
    loft([[(x*q(z), y*q(z), z) for x, y in k] for z in (zb, zb+.32)], 'stone#e8d8b4', soft=5)
    loft([[(x*q(z), y*q(z), z) for x, y in k] for z in (zb+.335, zb+.66)], 'stone#e2d0a8', soft=5)
    loft([[(x*q(z), y*q(z), z) for x, y in k] for z in (zb+.675, zc)], 'stone#e8d8b4', soft=5)
    loft([[(x*q(z)*1.05, y*q(z)*1.05, z) for x, y in k] for z in (zc+.01, zc+.07, apex)], 'gold', soft=5)
    # entrance: causeway, inner passage, corbelled gable, winged sun
    with at(0, -5.85, .1):
        for s in sides():
            masonry([b for j in range(5) for b in course((s*.72, -.9), (s*.72, .6), j*.34, .34, .5, .6, .5*(j % 2))], c, .1, .06, 7)
        box(.96, .1, 1.7, (0, .35, 0), 'black', b=0)
        extr([(-.6, 0), (.6, 0), (.48, 1.5), (-.48, 1.5)], .14, (0, .15, 0), 'stone#e2d0a8', b=.01, holes=[[(-.36, .02), (.36, .02), (.3, 1.25), (-.3, 1.25)]])
        box(2.3, 1.55, .3, (0, -.15, 1.7), 'stone#e2d0a8', b=.02)
        extr(spline([(-1.2, 0), (1.2, 0)], 1).tolist()+[(1.3, .16), (1.34, .3), (-1.34, .3), (-1.3, .16)], 1.7, (0, -.15, 2.0), 'stone#e2d0a8', b=.01)
        with at(0, -.95, 1.86):
            extr(circ(.1, 22), .06, m='gold', b=.015)
            for s in sides():
                for i in range(6):
                    with at(s*.1, 0, .055-i*.022, (0, s*(i*3.5), 0)):
                        box(.72-.09*i, .035, .019, (s*(.36-.045*i), 0, 0), ('paint#2f6a98', 'gold', 'paint#a83a2a')[i % 3], b=.003)
        for s in sides():
            with at(s*1.18, -.62, 0):
                # torches in bronze stands
                for i in ring(3, 0, 30):
                    rod((.16, 0, 0), (.03, 0, .75), .016, 'bronze')
                lathe([(.02, 0), (.12, .06), (.14, .12), (.12, .12), (0, .05)], (0, 0, .74), 'bronze', 20)
                flame(.4, .11, (0, 0, .82))
    masonry([((i-1.5)*.62, -6.9-j*.5, .06, .62, .5, .11) for i in range(4) for j in range(5)], c, .15, .08, 6)
    # obelisks with cut glyphs, and seated jackals
    for s in sides():
        with at(s*1.95, -7.6, .12):
            box(.95, .95, .2, m=c, b=.02)
            box(.75, .75, .18, (0, 0, .2), c, b=.02)
            loft([[(x*r, y*r, z) for x, y in k] for r, z in ((.27, .38), (.18, 3.15))], 'stone#d8b888', soft=5)
            loft([[(x*r, y*r, z) for x, y in k] for r, z in ((.185, 3.15), (.0, 3.5))], 'gold', soft=5)
            for f in range(4):
                with at(rot=(0, 0, f*90)):
                    for i in range(9):
                        z = .62+i*.27
                        y = -(.27-.09*(z-.38)/2.77)-.001
                        t = (i+f*2) % 6
                        with at(0, y, z, (-1.9, 0, 0)):
                            mm = 'paint'+('#3a5f78', '#8a3a28')[i % 2]
                            if t == 0:
                                torus(.05, .011, (0, 0, .07), mm, axis='y', seg=16, seg2=5)
                            elif t == 1:
                                extr([(-.09, 0), (.09, 0), (.0, .15)], .014, m=mm, b=0)
                            elif t == 2:
                                tube([(-.1, 0, .05), (-.05, 0, .09), (0, 0, .05), (.05, 0, .09), (.1, 0, .05)], .011, mm, 5, 0)
                                box(.2, .012, .02, (0, 0, .0), mm, b=0)
                            elif t == 3:
                                torus(.032, .01, (0, 0, .12), mm, axis='y', seg=14, seg2=5)
                                box(.02, .014, .1, (0, 0, -.0), mm, b=0)
                                box(.11, .014, .02, (0, 0, .07), mm, b=0)
                            elif t == 4:
                                extr(spline([(-.1, .06), (0, .11), (.1, .06), (0, .015)], 3, True), .014, m=mm, b=0)
                                ball(.018, (0, -.006, .062), 'black', seg=8, rows=5)
                            else:
                                for q in (-1, 0, 1):
                                    box(.024, .014, .14, (q*.05, 0, 0), mm, b=0)
        with at(s*3.3, -7.2, .12):
            box(.72, 1.5, .5, m=c, b=.02)
            sculpt([((0, .45, .72), (0, -.2, .74), .17, .16), ((0, -.25, .78), (0, -.38, 1.08), .12, .09), ((0, -.4, 1.13), (0, -.68, 1.1), .09, .04)]+[p for e in sides() for p in (((e*.1, -.3, .68), (e*.1, -.68, .57), .065, .055), ((e*.15, .45, .66), (e*.17, .2, .58), .11, .07), ((e*.045, -.36, 1.2), (e*.06, -.34, 1.4), .032, .012))]+[((0, .6, .66), (.1, .72, .3), .04, .03)], .035, 60, 'gloss#26282c')
            torus(.115, .022, (0, -.31, .93), 'gold', rot=(-28, 0, 0), seg=26, seg2=6)
            for e in sides():
                ball(.014, (e*.058, -.48, 1.155), 'gold', seg=8, rows=5)
    # sand banked against the lower steps, fallen blocks, palms
    for a, r, sx, sy, h in ((-45, 7.9, 2.6, 1.1, .5), (50, 8.0, 2.2, 1.0, .45), (135, 8.0, 2.8, 1.1, .55), (-130, 7.8, 2.2, 1.0, .4), (180, 6.3, 1.2, 2.4, .5), (90, 6.3, 2.5, 1.2, .45)):
        with at(r*math.cos(math.radians(a)), r*math.sin(math.radians(a)), .02, (0, 0, a+90 if a % 90 else 0)):
            sheet(lambda u, v: ((1-v)*sx*math.cos(u*TAU), (1-v)*sy*math.sin(u*TAU), h*(1-(1-v)**2)**1.2+.03*math.sin(9*(1-v)*sx*math.cos(u*TAU))*v), 26, 6, 'sand', 0, soft=70)
    masonry([(rand(6.4, 8.2)*math.cos(a), rand(6.4, 8.2)*math.sin(a), .1, rand(.35, .6), rand(.3, .45), rand(.25, .36), rand(0, 90)) for a in np.arange(13)*2.4+.4 if math.sin(a) > -.6], c, .15, .2, 8)
    for x, y, h, ln in ((-5.6, -7.2, 2.2, .4), (-6.5, -6.3, 1.7, -.3), (6.4, -6.6, 2.4, .35)):
        q = spline([(x, y, .05), (x+ln*.3, y, h*.5), (x+ln, y, h)], 9)
        tube(q, [.15 if i % 2 else .12 for i in range(len(q))], 'bark#8a6a48', 10, 0)
        for i in range(9):
            a = i*2.4
            d = np.array([math.cos(a), math.sin(a), 0])
            p = q[-1]
            plume([p, p+d*.45+[0, 0, .25], p+d*.95+[0, 0, .05], p+d*1.25+[0, 0, -.4]], .3, 10, 'leaf', ('#4a6a2a', '#a0b050'), .05, .3, .5, (.02, .005))


@asset('buildings', 'sphinx-desert-statue', AN, 'ancient egypt monument lion')
def _():
    m, g, b = 'stone#c8a877', 'gold', 'paint#2f6a98'
    ground(3.2, 6.0, .1, 'sand#d8bf8a', 5)
    B = []
    for j in range(2):
        W, D, z = 3.7-j*.25, 9.2-j*.25, .06+j*.24
        box(W-.6, D-.6, .24, (0, 0, z), m, b=0)
        for s in sides():
            B += course((-W/2, s*(D/2-.2)), (W/2, s*(D/2-.2)), z, .24, .4, .8, .5*j)+course((s*(W/2-.2), -D/2+.4), (s*(W/2-.2), D/2-.4), z, .24, .4, .85, .5*j)
    masonry(B, m, .12, .08, 3, core=True)
    box(3.2, 8.7, .03, (0, 0, .53), m, b=.005)
    Z = .56
    w = '#ffffff'
    pr = [((0, 2.5, 1.2), (0, -.9, 1.35), .82, .74), ((0, 2.7, 1.05), None, (.95, .85, .85), 0), ((0, -1.3, 1.35), (0, -1.7, 2.2), .74, .5), ((0, -1.85, 2.4), (0, -1.9, 2.85), .32, .3)]
    for s in sides():
        pr += [((s*.78, 2.5, .72), (s*.95, 1.5, .55), .58, .36), ((s*1.0, 1.5, .28), (s*1.05, .55, .22), .24, .19), ((s*1.05, .45, .2), None, (.24, .25, .18), 0),
               ((s*.62, -1.2, 1.0), (s*.66, -2.0, .42), .42, .32), ((s*.66, -1.9, .34), (s*.66, -3.75, .28), .31, .26), ((s*.66, -3.85, .24), None, (.32, .34, .22), 0)]
        for i in range(4):
            pr.append(((s*.66+(i-1.5)*.15, -4.05, .15), None, (.085, .16, .13), 0))
        for i in range(3):
            pr.append(((s*1.05+(i-1)*.13, .25, .13), None, (.07, .14, .11), 0))
    pr += [((.75, 3.2, .5), (1.25, 2.6, .2), .14, .12), ((1.25, 2.6, .2), (1.42, 1.2, .2), .12, .13)]

    def bump(V, N):
        ribs = np.maximum(0, np.sin(V[:, 1]*7))**2*np.exp(-((V[:, 2]-1.35)/.45)**2)*np.clip((np.abs(V[:, 0])-.45)*4, 0, 1)*(V[:, 1] > -.7)*(V[:, 1] < 1.6)
        strata = np.sin(V[:, 2]*17+1.5*waves(V, 1.5, 3))
        return -.022*ribs+.010*strata*(.4+.6*(V[:, 1] > -1.2))+.018*waves(V, 5, 4)
    with at(0, 0, Z):
        sculpt([(a, c, r, q, w) for a, c, r, q in pr], .13, 78, 'stone', bump, lambda V, N, C: mix('#b8965f', '#dcbf8c', .55+.28*np.sin(V[:, 2]*17+1.5*waves(V, 1.5, 3))+.2*waves(V, 2.5, 8)))
        # royal head: face, brow, nose, lips, chin, ears
        sculpt([((0, -1.95, 3.3), None, (.46, .5, .58), 0, w), ((0, -2.12, 3.02), None, (.33, .33, .3), 0, w), ((0, -2.42, 3.47), (0, -2.62, 3.21), .045, .075, w), ((-.06, -2.55, 3.18), (.06, -2.55, 3.18), .055, .055, w),
                ((-.12, -2.45, 3.06), (.12, -2.45, 3.06), .042, .042, w), ((-.1, -2.45, 2.965), (.1, -2.45, 2.965), .046, .046, w), ((0, -2.36, 2.8), None, (.15, .11, .09), 0, w)]
               + [p for s in sides() for p in (((s*.07, -2.4, 3.5), (s*.32, -2.28, 3.5), .055, .045, w), ((s*.22, -2.28, 3.17), None, (.14, .14, .12), 0, w), ((s*.46, -1.98, 3.42), (s*.46, -1.95, 3.2), .06, .05, w), ((s*.12, -2.42, 2.9), None, (.0101, .0101, .0101), 0, w))], .03, 72, 'stone', lambda V, N: .003*waves(V, 14, 3), lambda V, N, C: mix('#c09c64', '#e2c896', .55+.3*waves(V, 5, 3)), [((s*.185, -2.5, 3.39), None, (.13, .1, .06), 0, w) for s in sides()]+[((-.16, -2.5, 3.013), (.16, -2.5, 3.013), .012, .012, w)])
        for s in sides():
            extr(spline([(-.1, 0), (0, .035), (.1, 0), (0, -.035)], 4, True), .03, (s*.18, -2.418, 3.39), 'stone#f0e2c0', rot=(0, 0, s*10), b=.006)
            ball(.028, (s*.18, -2.43, 3.39), 'black', s=(1, .5, 1.1), seg=14, rows=8)
            tube([(s*.05, -2.45, 3.4), (s*.17, -2.44, 3.44), (s*.29, -2.4, 3.395), (s*.42, -2.26, 3.38)], .011, 'paint#26486a', 6, 4)
            tube([(s*.05, -2.49, 3.53), (s*.18, -2.45, 3.565), (s*.33, -2.36, 3.53), (s*.42, -2.26, 3.47)], .018, 'paint#26486a', 6, 4)
        # striped headcloth: crown, wings, lappets on the chest and plait behind
        def nem(u, v):
            a = math.pi*(1.08-1.16*u)
            t = v
            wx = np.interp(t, [0, .3, .62, 1], [.5, .55, .86, .98])
            zz = np.interp(t, [0, .3, .62, 1], [1, 1, .72, .5])
            x, z = math.cos(a), math.sin(a)
            fl = np.interp(z, [-.25, .15, .6, 1], [1.5, 1.35, 1.06, 1.0])
            y = -2.15+1.05*t-.25*max(0, -z)
            return x*.56*fl*(1-.55*max(0, t-.55)), y, 3.36+.62*z*(1 if z > 0 else 3.4)-.35*max(0, t-.5)
        sheet(nem, 92, 7, 'paint', .07, soft=60)
        P = S.parts[-1]
        uu = np.tile(np.tile(np.linspace(0, 1, 93), 8), 2)[:len(P.local)]
        P.tint = np.where((np.floor(uu*23) % 2)[:, None] > 0, lin('#2f6a98'), lin('#d8a838'))
        P.mat = 'paint#ffffff'
        tube([nem(u, 0) for u in np.linspace(.07, .93, 24)], .045, g, 8, 0, flat=1.)
        for s in sides():
            for i in range(12):
                box(.3-.006*i, .1, .092, (s*(.55-.016*i), -2.15-.012*i, 3.03-.1*i), g if i % 2 else b, (6, 0, 0), b=.012)
        hose([(0, -1.05, 3.1), (0, -.85, 2.75), (0, -.72, 2.3)], .16, b, pitch=.7, seg=14)
        # rearing cobra, false beard, broad collar
        tube([(0, -2.42, 3.72), (0, -2.52, 3.82), (0, -2.44, 3.95), (0, -2.55, 4.06), (0, -2.63, 4.07)], [.03, .055, .075, .045, .025], g, 12, 4)
        ball(.02, (0, -2.6, 4.09), 'gem#c83a2a', seg=8, rows=6)
        lathe([(.075, 0), (.07, -.1), (.085, -.42), (.1, -.5), (.06, -.54), (0, -.54)][::-1], (0, -2.42, 2.76), b, 20, flute=(8, .05))
        for i in range(5):
            t = np.linspace(math.radians(200), math.radians(340), 22)
            tube([((.34+.075*i)*math.cos(a), -2.2-.045*i+.2*(1+math.sin(a)), 2.52+(.36+.085*i)*math.sin(a)*.8) for a in t], .034, (g, b, 'paint#a83a2a')[i % 3], 7, 0, flat=.8)
        for s in sides():
            for i in range(4):
                hull([(s*.66+(i-1.5)*.15+x, y, z) for x, y, z in ((-.03, -4.18, .1), (.03, -4.18, .1), (0, -4.18, .19), (0, -4.29, .07))], 'stone#e2cda0', .004)
        # stele between the paws, and an offering brazier
        with at(0, -2.45, .0):
            o = np.vstack([[(-.34, 0), (.34, 0), (.34, 1.0)], arc(.34, 10, 170, 10, 0, 1.0), [(-.34, 1.0)]])
            extr(o, .12, m='stone#a8a098', b=.015)
            extr(circ(.085, 20), .03, (0, -.06, 1.12), g, b=.006)
            for j in range(7):
                for i in range(6):
                    k = (i*3+j*5) % 4
                    x, z = -.23+i*.092, .14+j*.115
                    if k == 0:
                        box(.05, .012, .016, (x, -.063, z+.02), 'paint#4a4238', b=0)
                    elif k == 1:
                        torus(.02, .005, (x, -.062, z+.03), 'paint#4a4238', axis='y', seg=10, seg2=4)
                    elif k == 2:
                        extr([(-.025, 0), (.025, 0), (0, .06)], .012, (x, -.061, z), 'paint#4a4238', b=0)
                    else:
                        box(.014, .012, .06, (x, -.063, z), 'paint#4a4238', b=0)
        with at(0, -3.55, 0):
            for i in ring(3, 0, 30):
                rod((.18, 0, 0), (.05, 0, .42), .018, 'bronze')
            lathe([(.03, 0), (.18, .08), (.2, .15), (.17, .15), (0, .07)], (0, 0, .4), 'bronze', 24)
            flame(.42, .14, (0, 0, .5))
    for i in range(7):
        a = i*2.4+.6
        rock(rand(.25, .5), rand(.2, .4), rand(.16, .3), (2.6*math.cos(a), 5.1*math.sin(a), .04), m, sub=2, seed=i)


@asset('buildings', 'aztec-step-temple', AN, 'ancient maya jungle pyramid')
def _():
    m, l = 'stone#8f8a74', 'stone#a8a288'
    ground(6.4, 6.6, .12, 'soil#5a5236', 6)
    B = []
    T = []
    for i in range(5):
        w, z = 9-i*1.5, .08+i*1.0
        box(w-.7, w-.7, .95, (0, 0, z), m, b=0)
        # battered coursed walls, recessed panels and an overhanging cornice
        for j in range(4):
            q = w/2-.02-j*.05
            for s in sides():
                B += course((-q, s*(q-.16)), (q, s*(q-.16)), z+j*.2, .2, .34, .7, .5*(j % 2))
                B += course((s*(q-.16), -q+.3), (s*(q-.16), q-.3), z+j*.2, .2, .34, .7, .5*(j % 2))
        q = w/2+.02
        for s in sides():
            T += course((-q, s*(q-.25)), (q, s*(q-.25)), z+.8, .2, .5, .8)
            T += course((s*(q-.25), -q+.5), (s*(q-.25), q-.5), z+.8, .2, .5, .8)
        for f in range(4):
            with at(0, 0, z, (0, 0, f*90)):
                xs = [x for x in np.arange(-w/2+.6, w/2-.4, .84) if f != 0 or abs(x) > 1.55]
                for k, x in enumerate(xs):
                    # greca step-fret panel
                    with at(x, -(w/2-.09), .24):
                        box(.46, .08, .42, m=l, b=0)
                        c = 'paint#a8402a' if (k+i) % 2 else 'paint#3f8a7a'
                        extr([(-.18, .05), (.18, .05), (.18, .35), (-.05, .35), (-.05, .16), (.06, .16), (.06, .21), (0, .21), (0, .3), (.13, .3), (.13, .1), (-.13, .1), (-.13, .35), (-.18, .35)], .03, (0, -.045, 0), c, b=0)
    masonry(B, m, .17, .1, 4, .016, True)
    masonry(T, l, .12, .1, 5, .014, True)
    # great stair with balustrades, serpent heads and braziers
    stair(1.75, -6.15, -1.9, .08, 5.08, 20, 'stone#aaa48a', 6)
    for s in sides():
        B = []
        for i in range(15):
            t = (i+.5)/15
            B.append((s*1.08, -6.15+4.25*t, .02+5.0*t-.18, .4, .36, .58))
        masonry(B, m, .12, .07, 9+s, .012)
        with at(s*1.08, -6.55, .08):
            g, r = '#7f8a6a', '#a8402a'
            sculpt([((0, .35, .36), (0, -.1, .4), .26, .27, g), ((0, -.2, .5), (0, -.62, .46), .19, .12, g), ((0, -.1, .2), (0, -.55, .14), .17, .1, g), ((0, -.3, .3), (0, -.66, .24), .07, .05, r)]
                   + [((e*.17, -.18, .62), None, (.08, .09, .08), 0, g) for e in sides()]+[((e*.2, .12, .5), (e*.42, .32, .72), .07, .03, r) for e in sides()]+[((0, .15, .66), (0, .4, .95), .08, .03, r)], .04, 38, 'stone', lambda V, N: .012*cell(V, .09, 3)[0])
            for e in sides():
                ball(.05, (e*.2, -.24, .65), 'gloss#e8b030', seg=14, rows=9)
                for i in range(4):
                    rod((e*(.13-.012*i), -.28-.1*i, .38), (e*(.13-.012*i), -.3-.1*i, .27), .025, 'stone#ece4cc', .002, 6)
                    rod((e*(.12-.012*i), -.26-.09*i, .22), (e*(.12-.012*i), -.27-.09*i, .31), .02, 'stone#ece4cc', .002, 6)
        with at(s*1.32, -1.42, 5.08):
            lathe([(0, 0), (.24, 0), (.17, .08), (.2, .2), (.33, .34), (.36, .42), (.31, .42), (.24, .33), (0, .28)], m=m, seg=28, sm=1)
            for a in np.arange(8)*TAU/8:
                ball(.035, (.3*math.cos(a), .3*math.sin(a), .3), 'paint#a8402a', seg=7, rows=5)
            flame(.62, .22, (0, 0, .36))
    # shrine: pillared doorway, painted frieze of skulls, roof comb
    z = 5.08
    B = [b for j in range(6) for s in sides() for b in course((s*1.0, -.55), (s*1.0, .95), z+j*.22, .22, .3, .4, .5*(j % 2))+(course((-.85, .8), (.85, .8), z+j*.22, .22, .3, .42, .5*(j % 2)) if s > 0 else [])]
    masonry(B, 'stone#b0a88e', .13, .07, 12)
    box(1.7, .06, 1.3, (0, .35, z), 'black', b=0)
    for x in (-.98, -.36, .36, .98):
        box(.27, .27, .1, (x, -.66, z), l, b=.012)
        box(.21, .21, 1.1, (x, -.66, z+.1), 'paint#a8402a' if abs(x) < .5 else l, b=.012)
        for q in (.3, .6, .9):
            box(.225, .225, .06, (x, -.66, z+q), 'paint#d8a838', b=.006)
        box(.29, .29, .12, (x, -.66, z+1.2), l, b=.015)
    box(2.45, 1.95, .16, (0, .1, z+1.32), l, b=.02)
    box(2.3, 1.8, .4, (0, .1, z+1.48), 'paint#a8402a', b=.01)
    box(2.55, 2.05, .13, (0, .1, z+1.88), l, b=.025)
    for f, (n, ox, oy) in enumerate(((7, 0, -.8), (6, 1.15, .1), (7, 0, 1.0), (6, -1.15, .1))):
        for i in range(n):
            with at(ox+((i-(n-1)/2)*.31 if f % 2 == 0 else 0), oy+((i-(n-1)/2)*.29 if f % 2 else 0), z+1.68, (0, 0, f*90)):
                if i % 2 == 0:
                    ball(.1, (0, 0, .02), 'stone#ece4cc', s=(1, .65, 1), seg=10, rows=7)
                    box(.1, .08, .07, (0, -.02, -.1), 'stone#ece4cc', b=.012)
                    for e in sides():
                        ball(.028, (e*.038, -.055, .02), 'black', s=(1, .6, 1), seg=8, rows=6)
                else:
                    extr(circ(.095, 14), .05, m='paint#3f8a7a', b=0)
                    extr(circ(.045, 10), .08, m='paint#d8a838', b=0)
    with at(0, .2, z+2.01):
        for i in range(4):
            box(1.9-.28*i, .34, .24, (0, 0, i*.24), 'stone#b0a88e', b=.015)
            for k in range(5-i):
                box(.13, .37, .13, ((k-(4-i)/2)*.36, 0, i*.24+.055), 'black' if i < 3 else 'paint#d8a838', b=0)
        for i in range(7):
            extr([(-.055, 0), (.055, 0), (.055, .14), (0, .24), (-.055, .14)], .1, ((i-3)*.145, 0, .96), 'paint#3f8a7a' if i % 2 else 'paint#d8a838', b=.01)
    # jungle taking hold: creepers down the steps, moss and shrubs on the ledges
    for i in range(16):
        a = i*2.4
        k = i % 4
        w = (9-k*1.5)/2-.32
        x, y = max(-w, min(w, 9*math.cos(a))), max(-w, min(w, 9*math.sin(a)))
        if abs(x) < 1.6 and y < 0:
            continue
        zt = .08+(k+1)*1.0
        n = np.array([1., 0, 0])*np.sign(x) if abs(x) > abs(y) else np.array([0, 1., 0])*np.sign(y)
        p = np.array([x, y, zt])
        if i % 2:
            L = rand(.7, 1.3)
            t = np.cross(n, [0, 0, 1])
            q = [p, p+n*.4+[0, 0, .02], p+n*.42+t*.1-[0, 0, L*.5], p+n*.46-t*.08-[0, 0, L]]
            tube(q, [.03, .025, .01], 'stone#5a4a2a', 6, 4)
            foliage([(tuple(c), (0, 0, 1)) for c in spline(q, 3)[3:]], .2, 9, .16, .12, tint=('#2f5a22', '#7ab040'))
        else:
            foliage([((x, y, zt+.16), (0, 0, 1)), ((x+rand(-.25, .25), y, zt+.12), (0, 0, 1))], .36, 14, .28, .18, tint=('#2f5a22', '#8ac04a'))
    for i in range(9):
        a = i*2.4+.3
        r = 5.6
        x, y = r*math.cos(a)*1.02, r*math.sin(a)*1.02
        if abs(x) > 1.8 or y > 0:
            rock(rand(.4, .8), rand(.3, .6), rand(.3, .5), (x, y, .02), m, sub=2, seed=i)
            tuft(14, .5, .05, .16, at_=(x+.4, y+.2, .06))


@asset('buildings', 'colosseum-arena-roman', AN, 'ancient amphitheatre ruin')
def _():
    m, c2 = 'stone#d8c8a4', 'stone#c4b28c'
    A_, B_ = 8., 6.4
    el = lambda a, k: (A_*k*math.cos(a), B_*k*math.sin(a))
    ground(9.9, 8.3, .1, 'soil#b8a67e', 7, rough=.03)
    extr([el(a, .54) for a in np.arange(56)*TAU/56], .062, (0, 0, .055), 'sand', 'xy', b=0)
    # arena wall, then raked seating cut by stairways and a corridor
    N = 72
    ang = np.arange(N)*TAU/N
    ringwall = lambda k0, k1, z0, z1, m_: extr([el(a, k1) for a in ang], z1-z0, (0, 0, z0), m_, 'xy', b=0, holes=[[el(a, k0) for a in ang]])
    ringwall(.53, .56, .06, .75, c2)
    for i in range(36):
        a = i*TAU/36
        x, y = el(a, .5285)
        t = math.degrees(math.atan2(B_*math.cos(a), -A_*math.sin(a)))
        with at(x, y, .1, (0, 0, t+180)):
            if i % 9 == 0:
                extr([(-.2, 0), (.2, 0), (.2, .36), (0, .5), (-.2, .36)], .06, m='black', b=0)
                for q in (-.12, -.04, .04, .12):
                    box(.02, .03, .42, (q, -.04, 0), 'black', b=0)
            else:
                box(.4, .04, .4, (0, 0, .08), m, b=0)
    rows = 14
    Q = [(.56, .58)]
    for j in range(rows):
        z = .75+j*.17+(.35 if j >= 7 else 0)
        Q += [(.56+j*.0245, z), (.5845+j*.0245, z)]
    Q = np.array(Q+[(.95, Q[-1][1]), (.95, .1)])
    ang = np.arange(60)*TAU/60
    V = np.array([(*el(a, k), z) for k, z in Q for a in ang])
    i, j = np.meshgrid(np.arange(len(Q)-1), np.arange(60), indexing='ij')
    a, b, c_, d = (x.ravel() for x in (i*60+j, i*60+(j+1) % 60, i*60+60+(j+1) % 60, i*60+60+j))
    emit(V, np.r_[np.c_[a, d, c_], np.c_[a, c_, b]], c2, soft=25)
    for i in range(12):
        a = (i+.5)*TAU/12
        t = math.degrees(math.atan2(B_*math.cos(a), -A_*math.sin(a)))
        for j in range(rows):
            x, y = el(a, .558+j*.0245)
            z = .75+j*.17+(.35 if j >= 7 else 0)
            with at(x, y, z-.17, (0, 0, t+180)):
                box(.36, .11, .09, (0, .0, .0), 'stone#ece0c0', b=0)
        x, y = el(a, .7265)
        with at(x, y, 1.77, (0, 0, t+180)):
            extr(np.vstack([[(-.14, 0), (.14, 0)], arc(.14, 0, 180, 7, 0, .3)]), .05, (0, -.0, 0), 'black', b=0) if i % 2 else None
    # facade: storeys of arches with engaged columns, entablatures and statues; the top breaks away
    n = 40
    a_ = (np.arange(n)+.5)*TAU/n
    hgt = [4 if i < 21 else (3 if i < 26 else (2 if i < 31 else (3 if i < 33 else 4))) for i in range(n)]
    # keep the tall side behind, so the arena can be seen from the front
    off = -2
    H = 1.32
    blocks = []
    for i in range(n):
        a = a_[(i+off) % n]
        x, y = el(a, 1.0)
        t = math.degrees(math.atan2(B_*math.cos(a), -A_*math.sin(a)))
        L = math.hypot(A_*math.sin(a), B_*math.cos(a))*TAU/n
        for f in range(hgt[i]):
            with at(x, y, .08+f*H, (0, 0, t+180)):
                if f < 3:
                    w = L*.29
                    hole = np.vstack([[(-w, .1), (w, .1)], [(w*math.cos(q), .68+w*math.sin(q)) for q in np.linspace(0, math.pi, 7)]])
                    extr([(-L/2-.01, 0), (L/2+.01, 0), (L/2+.01, H-.16), (-L/2-.01, H-.16)], .5, (0, .12, 0), m if f % 2 == 0 else c2, b=0, holes=[hole])
                    # archivolt and impost, keystone, pier column
                    arch = np.vstack([[(w*1.17*math.cos(q), .68+w*1.17*math.sin(q)) for q in np.linspace(0, math.pi, 7)], [(w*1.04*math.cos(q), .68+w*1.04*math.sin(q)) for q in np.linspace(math.pi, 0, 7)]])
                    extr(arch, .05, (0, -.145, 0), 'stone#ece0c0', b=0)
                    if f and (i+f) % 4 == 0:
                        lathe([(.085, 0), (.06, .06), (.075, .2), (.055, .36), (.065, .42), (.03, .46), (.042, .52), (0, .57)], (0, .06, .1), 'stone#ece0c0', 8)
                        for e in sides():
                            rod((e*.055, .06, .5), (e*.1, .02, .34), .02, 'stone#ece0c0', seg=6)
                else:
                    extr([(-L/2-.01, 0), (L/2+.01, 0), (L/2+.01, H-.16), (-L/2-.01, H-.16)], .4, (0, .12, 0), m, b=0)
                    if i % 2:
                        box(.26, .06, .32, (0, -.09, .4), 'black', b=0)
                        box(.36, .07, .05, (0, -.1, .35), 'stone#ece0c0', b=0)
                    box(.09, .14, .1, (0, -.12, .9), 'stone#ece0c0', b=0)
                lathe([(.105, 0), (.075, .08), (.063, .95), (.1, 1.08)], (-L/2, -.14, .02), 'stone#ece0c0', 7)
                extr([(-.23, 0), (.4, 0), (.44, .16), (-.27, .16), (-.27, .07), (-.23, .07)], L+.03, (0, 0, H-.16), 'stone#ece0c0', 'yz', b=0)
                stamp(lambda: box(.06, .05, .05, m=c2, b=0), [((q*L/6, -.255, H-.15), (0, 0, 1)) for q in (-2, 0, 2)]) if f == hgt[i]-1 else None
        # broken edges where storeys stop
        nx = hgt[(i+1) % n]
        if nx != hgt[i]:
            lo, hi = min(nx, hgt[i]), max(nx, hgt[i])
            a2 = a_[(i+off) % n]+TAU/n/2
            for f in range(lo, hi):
                for q in range(4):
                    x, y = el(a2+(1 if nx < hgt[i] else -1)*(.012+.018*(3-q)), 1.0-.012)
                    blocks.append((x, y, .08+f*H+q*.3, .34-.03*q, .5, .3, math.degrees(math.atan2(B_*math.cos(a2), -A_*math.sin(a2)))))
    if blocks:
        masonry(blocks, m, .12, .16, 5)
    # awning masts on the whole part, rubble below the break, grand entrance
    for i in range(0, n):
        if hgt[i] == 4 and i % 2 == 0:
            x, y = el(a_[(i+off) % n], 1.035)
            rod((x, y, 4.6), (x, y, 5.95), .03, 'stone#8a6a48', seg=7)
            ball(.045, (x, y, 5.97), 'stone#ece0c0', seg=8, rows=6)
            box(.13, .13, .12, (x, y, 4.75), 'stone#ece0c0', b=0)
    R = []
    for i in range(24):
        a = a_[(28+off) % n]+rand(-.42, .42)
        x, y = el(a, rand(1.07, 1.2))
        R.append((x, y, .06, rand(.2, .5), rand(.18, .4), rand(.15, .34), rand(0, 90)))
    masonry(R, m, .15, .25, 6)
    for i in range(10):
        x, y = el(i*2.4, 1.17)
        tuft(10, .28, .035, .1, at_=(x, y, .05), tint=('#6a7a34', '#b8b860'))
    for a in (0, math.pi):
        x, y = el(a, 1.09)
        with at(x, y, .08, (0, 0, math.degrees(a)+90)):
            for e in sides():
                lathe([(.16, 0), (.16, .06), (.11, .1), (.1, 1.25), (.15, 1.38), (.16, 1.42)], (e*.55, 0, 0), 'stone#ece0c0', 18, flute=(10, .04))
            box(1.6, .5, .16, (0, .08, 1.42), 'stone#ece0c0', b=.015)
            extr([(-.82, 0), (.82, 0), (0, .36)], .42, (0, .08, 1.58), 'stone#ece0c0', b=.015)


@asset('buildings', 'stone-circle-henge', AN+' walking-sim', 'ancient megalith druid monument')
def _():
    ground(5.7, 5.7, .16, 'moss#5f7836', 5, n=60, rows=14, rough=.04, bump=.3)
    # worn ring of bare soil and a shallow processional path
    for r0, r1, z in ((3.35, 4.15, .166),):
        sheet(lambda u, v: ((r0+(r1-r0)*v+.12*math.sin(u*31)+.08*math.sin(u*TAU*7))*math.cos(u*TAU), (r0+(r1-r0)*v+.12*math.sin(u*TAU*5))*math.sin(u*TAU), z+.022*math.sin(v*math.pi)-.02), 60, 4, 'soil#7a6a48', 0, soft=70)

    def stone(sx, sy, h, seed, m='#8a8a84', at_=(0, 0, 0), rot=(0, 0, 0), flat_=False):
        """Weathered megalith: a tapered slab pitted, grooved by rain, stained and spotted with lichen."""
        n0 = len(S.parts)
        g = np.random.default_rng(seed)
        with at(*at_, rot=rot):
            V, F = ico(3 if h > 1.2 or flat_ else 2)
            d = np.abs(V)
            q = V/np.maximum((d**7).sum(1)**(1/7), 1e-9)[:, None]
            t = q[:, 2]*.5+.5
            k = 1-.16*t*(not flat_)-.05*np.abs(2*t-1)**4
            q = np.c_[q[:, 0]*sx/2*k, q[:, 1]*sy/2*k, t*h]
            q += .055*np.c_[waves(q, 1.6, seed), waves(q, 1.6, seed+1), waves(q, 1.4, seed+2)*.8]
            emit(q, F, 'stone', soft=50)
        rework(S.parts[-1], lambda V, N: .022*waves(V, 5, seed+4)-.016*np.maximum(0, waves(V*[1, 1, .18], 9, seed+5))-.03*np.maximum(0, waves(V, 11, seed+6)-.75),
               lambda V, N, C: mix(mix(mix('#6a6c68', '#a5a49a', .5+.45*waves(V, 2.2, seed+7)), '#4f5348', np.clip((.35-V[:, 2])*1.8, 0, .7)), '#c0a848', np.clip(4*(waves(V, 6, seed+9)-.62), 0, .85)))
    N = 14
    P = lambda i, r=3.75: (r*math.cos(i*TAU/N), r*math.sin(i*TAU/N))
    fallen, gone = (4, 9), (10,)
    for i in range(N):
        a = i*TAU/N
        if i in gone:
            continue
        x, y = P(i)
        if i in fallen:
            stone(.9, .5, 2.3, i+20, at_=(x-1.0*math.cos(a+1), y-1.0*math.sin(a+1), .36), rot=(86, 3, math.degrees(a)+140))
        else:
            stone(.95+rand(-.1, .1), .54, 2.45, i+2, at_=(x, y, .08), rot=(rand(-2.5, 2.5), rand(-2, 2), math.degrees(a)+90))
    for i in (0, 1, 2, 6, 7, 12, 13):
        p, q = np.array(P(i)), np.array(P(i+1))
        c = (p+q)/2
        stone(np.linalg.norm(q-p)*1.04, .6, .44, i+40, at_=(*c, 2.46), rot=(0, rand(-.8, .8), math.degrees(math.atan2(*(q-p)[::-1]))), flat_=True)
    # inner trilithons, altar slab, bluestones
    for a, h in ((55, 2.9), (125, 3.15), (195, 2.9)):
        c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
        with at(1.95*c, 1.95*s, .1, (0, 0, a+90)):
            for e in sides():
                stone(.72, .52, h, int(a)+(e > 0), at_=(e*.62, 0, 0), rot=(0, -e*1.2, 0))
            stone(2.1, .64, .5, int(a)+5, at_=(0, 0, h-.05), flat_=True)
    stone(1.7, .8, .42, 71, at_=(.1, -.1, .1), rot=(2, 0, 14), flat_=True)
    for i in range(7):
        a = math.radians(20+i*37)
        stone(.34, .28, rand(.7, 1.05), 80+i, at_=(2.75*math.cos(a), 2.75*math.sin(a), .1), rot=(rand(-6, 6), rand(-6, 6), rand(0, 90)))
    # ritual fire with ring of pebbles, candles on the altar
    with at(.35, -1.9, .16):
        for i in ring(11, .42):
            rock(.2, .17, .15, m='stone#77776f', sub=1, cuts=6)
        lathe([(0, .03), (.3, .02), (.36, 0)][::-1], m='soil#2a2624', seg=22)
        for i in range(6):
            a = i*TAU/6+.3
            rod((.33*math.cos(a), .33*math.sin(a), .04), (-.05*math.cos(a), -.05*math.sin(a), .3), .035, 'bark#3a2a20', .03, 8)
        flame(.75, .22, (0, 0, .08))
    for i, (x, y, h) in enumerate(((-.45, -.2, .16), (-.3, .05, .11), (.65, .0, .14))):
        lathe([(0, 0), (.04, 0), (.036, h), (.02, h-.01), (0, h-.012)], (x, y, .53), 'wax', 12)
        flame(.09, .02, (x, y, .53+h), 3)
    moss(.3, (.4, .1, .53))
    for i in (1, 6, 12):
        x, y = P(i+.5)
        moss(.3, (x, y, 2.86))
    for i in range(64):
        a, r = i*2.4, 1.0+4.3*math.sqrt((i+.5)/64)
        tuft(13, rand(.2, .45), .032, .2, at_=(r*math.cos(a), r*math.sin(a), .11))
    for i in range(26):
        a, r = i*2.4+1, 1.4+3.7*((i*.618) % 1)
        x, y = r*math.cos(a), r*math.sin(a)
        rod((x, y, .1), (x, y, .3), .006, 'leaf#5a8a3a', seg=5)
        lathe([(0, 0), (.035, .02), (.03, .025), (0, .012)], (x, y, .29), 'gloss'+pick('#f8f4e8', '#f0c83a', '#b07ae0'), 8)


@asset('buildings', 'obelisk-rune-ancient', AN+' '+RPG, 'magic monument portal pillar')
def _():
    d, k, gl = 'stone#4a4e58', 'stone#3a3e48', 'glow#6fd0ff*1.5'
    ground(1.95, 1.95, .07, 'soil#4a4a42', 3)
    # broken circular dais of wedge stones round square steps
    B = []
    for r, n, z, h in ((1.62, 20, .04, .16),):
        for i in range(n):
            a = i*360/n
            B.append((r*math.cos(math.radians(a)), r*math.sin(math.radians(a)), z, .46, .47, h+rand(-.03, .02), a))
    masonry(B, d, .18, .12, 3)
    lathe([(0, .16), (1.4, .16), (1.4, .05)][::-1], m=d, seg=48)
    torus(1.18, .018, (0, 0, .165), gl, seg=72, seg2=6)
    for i in ring(12, 1.29):
        with at(0, 0, .163, (0, 0, 90)):
            for q in ([(-.05, 0), (0, .08), (.05, 0)], [(0, -.03), (0, .08)]):
                tube([(x, y, 0) for x, y in q], .009, gl, 5, 0)
    for i in range(3):
        w, z = 1.75-i*.36, .16+i*.22
        q = []
        for s in sides():
            q += course((-w/2, s*(w/2-.12)), (w/2, s*(w/2-.12)), z, .22, .24, .5, .5*(i % 2))+course((s*(w/2-.12), -w/2+.24), (s*(w/2-.12), w/2-.24), z, .22, .24, .5, .5*(i % 2))
        masonry(q, d, .14, .09, i+6)
        box(w-.4, w-.4, .215, (0, 0, z), d, b=0)
    # shaft of four leaning drums with bronze bands; chamfered edges and carved borders
    z0, z1 = .82, 4.5
    R = lambda z: .47-.17*(z-z0)/(z1-z0)

    def sec(z, r=None, ch=.12):
        r = r or R(z)
        c = r*ch
        return [(r, -r+c, z), (r, r-c, z), (r-c, r, z), (-r+c, r, z), (-r, r-c, z), (-r, -r+c, z), (-r+c, -r, z), (r-c, -r, z)]
    Z = [z0, 1.75, 2.7, 3.62, z1]
    for i, (a, b) in enumerate(zip(Z, Z[1:])):
        loft([sec(z) for z in np.linspace(a, b-.02, 9)], 'stone', soft=16)
        rework(S.parts[-1], lambda V, N: -.012*np.maximum(0, waves(V, 6, i+3)-.4), lambda V, N, C: mix('#32353f', '#565b68', .5+.45*waves(V, 3, i+5)))
        if i:
            loft([sec(a-.05, R(a)+.02), sec(a-.04, R(a)+.03), sec(a+.03, R(a)+.03), sec(a+.04, R(a)+.02)], 'bronze', soft=10)
            for f in range(4):
                with at(rot=(0, 0, f*90)):
                    rivets([(x*R(a), -R(a)-.03, a-.005) for x in (-.7, -.25, .25, .7)], .018, (0, -1, 0), 'gold')
    loft([sec(z1-.02, .34), sec(z1+.06, .34), sec(z1+.07, .3), sec(z1+.12, .24)], 'bronze', soft=10)
    for s in range(4):
        with at(0, 0, z1+.08, (0, 0, s*90+45)):
            # horns that cradle the crystal
            tube([(.2, 0, 0), (.42, 0, .2), (.45, 0, .5), (.3, 0, .8), (.2, 0, .92)], [.075, .07, .05, .03, .006], 'stone#4a4e58', 10, 5)
            for q in (.25, .45, .62):
                torus(.07-.045*q, .012, (.44-.1*(q > .6), 0, q-.02), 'gold', rot=(0, (q-.35)*-70, 0), seg=18, seg2=5)
    runes = [[[(-.1, 0), (0, .28), (.1, 0)], [(-.055, .12), (.055, .12)]], [[(0, 0), (0, .3)], [(0, .3), (.12, .18), (0, .1)]], [[(-.1, .3), (.1, 0)], [(-.1, 0), (.1, .3)]], [[(-.1, 0), (-.1, .3), (.1, .02), (.1, .3)]],
             [[(0, 0), (0, .3)], [(-.12, .2), (0, .3), (.12, .2)], [(-.1, .06), (.1, .06)]], [[(-.12, .15), (0, .3), (.12, .15), (0, 0), (-.12, .15)], [(0, .1), (0, .2)]], [[(-.08, 0), (-.08, .3), (.1, .22), (-.08, .14), (.1, 0)]], [[(-.1, .3), (-.1, .1), (0, 0), (.1, .1), (.1, .3)], [(0, 0), (0, .24)]]]
    for f in range(4):
        with at(rot=(0, 0, f*90)):
            for i in range(8):
                z = 1.0+i*.43
                if any(abs(z+.15-q) < .19 for q in Z[1:4]):
                    z += .03
                y = -R(z)-.003
                with at(0, y, z, (-2.65, 0, 0)):
                    for q in runes[(i*3+f*5) % 8]:
                        tube([(x*.95, .004, v*.86) for x, v in q], .0145, gl, 6, 0)
            for e in sides():
                tube([(e*(R(z)*.72), -R(z)+.002, z) for z in (Z[0]+.08, Z[1]-.09)], .008, gl, 5, 0)
                tube([(e*(R(z)*.72), -R(z)+.002, z) for z in (Z[3]+.08, Z[4]-.09)], .008, gl, 5, 0)
    # floating crystal with shards and orbiting rings
    with node('crystal', 0, 0, 5.42):
        for sgn in sides():
            with at(0, 0, 0, (0 if sgn > 0 else 180, 0, 0)):
                loft([[(r*math.cos(a), r*math.sin(a), z) for a in np.arange(6)*TAU/6+.26] for r, z in ((.215, 0), (.2, .12), (.012, .48))], 'gem#8fe0ff', soft=5)
        ball(.09, m='glow#e0f8ff*1.6', seg=14, rows=9)
        for i in ring(6, .38, 15):
            with at(0, 0, .1*math.sin(i*2.2), (20*i, 30, 0)):
                crystal(.035, .16, (0, 0, -.08), 'gem#8fe0ff', n=5, tip=.45, base=.3)
        for rx, ry, r in ((18, 8, .5), (-24, 14, .58)):
            with at(rot=(rx, ry, 0)):
                t = np.arange(56)*TAU/56
                tube(np.c_[r*np.cos(t), r*np.sin(t), 0*t], .014, 'gold', 6, 0, True, flat=1.8)
                for i in ring(8, r):
                    ball(.024, m=gl, seg=8, rows=6)
    # four low pillars holding blue flames, chains, rubble and moss
    for s in range(4):
        with at(rot=(0, 0, s*90+45)):
            with at(1.55, 0, .18):
                box(.36, .36, .1, m=d, b=.015)
                loft([[(x*r, y*r, z) for x, y in ((1, -1), (1, 1), (-1, 1), (-1, -1))] for r, z in ((.14, .1), (.12, .52))], k, soft=10)
                lathe([(.1, 0), (.17, .05), (.2, .14), (.17, .15), (0, .06)], (0, 0, .52), 'bronze', 22)
                for i in range(5):
                    a = i*TAU/5
                    crystal(.032, rand(.16, .26), (.06*math.cos(a), .06*math.sin(a), .58), 'glow#6fd0ff*1.4', (rand(-14, 14), rand(-14, 14), 0), n=5, tip=.5)
                tube([(0, -.125, .3), (0, -.14, .38)], .015, gl, 5, 0)
    for i in range(12):
        a = i*2.4
        rock(rand(.1, .24), rand(.1, .2), rand(.07, .15), (1.78*math.cos(a), 1.78*math.sin(a), .03), d, sub=2, seed=i)
        tuft(8, .16, .014, .05, at_=(1.7*math.cos(a+.3), 1.7*math.sin(a+.3), .04), tint=('#2f4a3a', '#6a9a6a'))
    moss(.22, (.6, -.55, .6))
    moss(.2, (-.55, .5, .6))


@asset('buildings', 'easter-island-head', AN, 'moai statue ancient monolith')
def _():
    ground(1.75, 1.7, .22, 'moss#667d38', 4, rows=12, rough=.07, bump=.25)
    c = '#ffffff'
    pr = [((0, .08, .15), (0, .06, .95), .62, .44, c), ((0, .04, 1.35), None, (.38, .36, .4), 0, c), ((0, .0, 2.05), None, (.43, .37, .86), 0, c), ((0, .05, 2.62), None, (.4, .33, .22), 0, c),
          # overhanging brow, long nose with flared nostrils, pursed lips, jutting jaw
          ((-.34, -.3, 2.43), (.34, -.3, 2.43), .1, .1, c), ((0, -.36, 2.38), (0, -.52, 1.82), .07, .115, c), ((-.09, -.5, 1.8), (.09, -.5, 1.8), .085, .085, c),
          ((-.17, -.38, 1.53), (.17, -.38, 1.53), .055, .055, c), ((-.15, -.38, 1.42), (.15, -.38, 1.42), .058, .058, c), ((-.2, -.32, 1.2), (.2, -.32, 1.2), .12, .12, c)]
    for s in sides():
        pr += [((s*.23, -.33, 1.92), None, (.13, .1, .22), 0, c), ((s*.44, .02, 2.42), (s*.47, .02, 1.72), .06, .075, c), ((s*.47, .0, 1.72), (s*.45, -.02, 1.5), .06, .075, c),
               ((s*.5, .06, .85), (s*.52, -.15, .3), .15, .13, c), ((s*.5, -.2, .3), (s*.12, -.5, .22), .1, .07, c)]
        for i in range(4):
            pr.append(((s*.14, -.5, .2+i*.045), (s*.03, -.56, .19+i*.045), .024, .018, c))
    cuts = [((s*.215, -.42, 2.27), None, (.125, .085, .07), 0, c) for s in sides()]+[((0, -.46, 1.475), None, (.2, .05, .012), 0, c)]+[((s*.515, -.02, 2.08), None, (.03, .035, .22), 0, c) for s in sides()]
    sculpt(pr, .05, 112, 'stone', lambda V, N: .008*waves(V, 9, 3)-.016*np.maximum(0, waves(V, 20, 5)-.55)-.02*np.maximum(0, waves(V*[1, 1, .25], 6, 8)-.5),
           lambda V, N, C: mix(mix(mix('#57534c', '#918a7d', .5+.45*waves(V, 3, 4)), '#3d3a36', np.clip(1.6*(waves(V*[1, 1, .15], 7, 9)-.3), 0, .6)), '#a8a060', np.clip(3.5*(waves(V, 5.5, 12)-.62), 0, .8)), cuts=cuts)
    # inlaid coral eyes with obsidian pupils
    for s in sides():
        with at(s*.215, -.352, 2.27, (6, 0, s*8)):
            extr(spline([(-.1, 0), (0, .045), (.1, 0), (0, -.04)], 4, True), .035, m='bone#f0ead8', b=.008)
            extr(circ(.032, 18), .045, m='gloss#8a2a1a', b=.004)
            extr(circ(.017, 14), .055, m='black', b=0)
    # red scoria topknot
    n0 = len(S.parts)
    lathe([(0, 0), (.4, 0), (.47, .05), (.48, .3), (.44, .36), (.28, .38), (.26, .5), (.2, .53), (0, .53)], (0, .04, 2.76), 'stone', 48, sm=2, soft=60)
    rework(S.parts[n0], lambda V, N: .016*waves(V, 8, 3)-.02*np.maximum(0, waves(V, 22, 4)-.5), lambda V, N, C: mix('#6a3022', '#a8583c', .5+.5*waves(V, 5, 6)))
    # carved petroglyph on the chest, stone platform, grass, flowers and a shell offering
    with at(0, -.505, .62, (-12, 0, 0)):
        t = np.linspace(0, 2.2*TAU, 40)
        tube(np.c_[.13*t/t[-1]*np.cos(t), .02+0*t, .13*t/t[-1]*np.sin(t)], .009, 'stone#c8bca0', 5, 0)
    masonry([(x, -1.18+.02*math.sin(x*5), .1, .34, .3, .2+.03*math.sin(x*9), 4*math.sin(x*3)) for x in np.linspace(-1.0, 1.0, 7)]+[(x, -.9, .12, .36, .3, .24, 3*math.sin(x*7)) for x in np.linspace(-.85, .85, 6)], 'stone#77736a', .16, .2, 4)
    for i in range(8):
        a = i*2.4+1.2
        rock(rand(.14, .34), rand(.12, .28), rand(.1, .2), (1.35*math.cos(a), 1.3*math.sin(a), .1), 'stone#6a665e', sub=2, seed=i)
    moss(.2, (-.2, -.95, .36))
    moss(.15, (.12, -.02, 3.29))
    for i in range(64):
        a, r = i*2.4, rand(.7, 1.6)
        if r*math.sin(a) > -.8:
            tuft(13, rand(.14, .3), .022, .1, at_=(r*math.cos(a), r*math.sin(a), .16))
    for i in range(10):
        a, r = i*2.4+.8, rand(1.0, 1.45)
        x, y = r*math.cos(a), abs(r*math.sin(a))-.5
        rod((x, y, .15), (x, y, .33), .005, 'leaf#5a8a3a', seg=5)
        with at(x, y, .33):
            for j in ring(5, .004):
                leaf(.05, .034, (0, 0, 0), 'cloth#f0607a', (0, -20, 0), droop=.5, n=3, t=.001)
            ball(.011, (0, 0, .005), 'gloss#f8d84a', seg=8, rows=5)


@asset('buildings', 'triumphal-arch', AN+' open-world-crime-sandbox', 'roman gate monument')
def _():
    m, c = 'stone#d6ccb4', 'marble'
    ground(5.4, 2.9, .07, 'soil#a89a7c', 3)
    masonry([(-4.4+.55+i*1.1, -1.6+j*.8, .04, 1.1, .8, .1) for i in range(8) for j in range(5)], 'stone#a8a090', .13, .06, 3)
    zb = .13
    A = [(0, 1.05, 2.9), (-2.35, .55, 1.75), (2.35, .55, 1.75)]

    def ho(cx, w, h, k=1.):
        return np.vstack([[(cx-w*k, .02), (cx+w*k, .02)], [(cx+w*k*math.cos(t), h+w*k*math.sin(t)) for t in np.linspace(0, math.pi, 17)]])
    with at(0, 0, zb):
        extr([(-3.6, 0), (3.6, 0), (3.6, 5.2), (-3.6, 5.2)], 1.9, m=m, b=0, holes=[ho(*q) for q in A])
        # coffered vault linings
        for cx, w, h in A:
            for y in (-.7, 0, .7):
                o = np.vstack([[(cx+w*math.cos(t)*.999, h+w*math.sin(t)*.999) for t in np.linspace(0, math.pi, 13)], [(cx+w*.95*math.cos(t), h+w*.95*math.sin(t)) for t in np.linspace(math.pi, 0, 13)]])
                extr(o, .1, (0, y, 0), c, b=0)
            for t in np.linspace(.35, math.pi-.35, 5):
                with at(cx+w*.965*math.cos(t), 0, h+w*.965*math.sin(t), (0, 90-math.degrees(t), 0)):
                    box(.09, 1.5, .04, c=True, m=c, b=0)
                    for y in (-.35, .35):
                        with at(.17*w, y, 0):
                            box(.08, .08, .02, m='gold', b=0)
        for k in sides():
            with at(rot=(0, 0, 0 if k > 0 else 180)):
                # ashlar facing laid as real blocks around the openings
                B = []
                for j in range(13):
                    z = .02+j*.4
                    xs = np.arange(-3.6, 3.61, .72)+(.36 if j % 2 else 0)
                    for a, b in zip(np.r_[-3.6, xs], np.r_[xs, 3.6]):
                        a, b = max(a, -3.6), min(b, 3.6)
                        if b-a < .06:
                            continue
                        seg = [(a, b)]
                        for cx, w, h in A:
                            zz = z+.2
                            hw = w*1.2 if zz < h else (w*1.2*math.sqrt(max(0, 1-((zz-h-.2)/(w*1.2))**2)) if zz-.2 < h+w*1.2 else 0)
                            if hw:
                                seg = [q for p in seg for q in ((p[0], min(p[1], cx-hw)), (max(p[0], cx+hw), p[1])) if q[1]-q[0] > .06]
                        B += [((p+q)/2, -.965, z, q-p, .07, .4) for p, q in seg]
                masonry(B, m, .09, .12, 5, .014)
                for cx, w, h in A:
                    # voussoirs, keystone with a scroll, impost mouldings
                    n = 13 if w > 1 else 9
                    for i in range(n):
                        t0, t1 = math.pi*(i+.03)/n, math.pi*(i+.97)/n
                        o = [(cx+w*.98*math.cos(t0), h+w*.98*math.sin(t0)), (cx+w*1.22*math.cos(t0), h+w*1.22*math.sin(t0)), (cx+w*1.22*math.cos(t1), h+w*1.22*math.sin(t1)), (cx+w*.98*math.cos(t1), h+w*.98*math.sin(t1))]
                        extr(o, .14, (0, -.975, 0), c, b=.01)
                    extr([(cx-.11, h+w*.96), (cx+.11, h+w*.96), (cx+.17, h+w*1.36), (cx-.17, h+w*1.36)], .3, (0, -.98, 0), c, b=.02)
                    cyl(.07, .24, (cx, -1.13, h+w*1.27), c, axis='x', seg=16)
                    for e in sides():
                        box(.24, .16, .06, (cx+e*w*1.1, -.985, h-.12), c, b=.01)
                        box(.28, .2, .06, (cx+e*w*1.1, -.985, h-.06), c, b=.01)
                # engaged fluted columns on pedestals, Corinthian capitals, projecting entablature
                for x in (-3.3, -1.42, 1.42, 3.3):
                    with at(x, -1.3, 0):
                        box(.64, .62, .12, m=c, b=.015)
                        box(.54, .52, .66, (0, 0, .12), m, b=.012)
                        box(.36, .03, .44, (0, -.265, .23), c, b=.01)
                        box(.62, .6, .1, (0, 0, .78), c, b=.02)
                        lathe([(.25, 0), (.27, .03), (.25, .07), (.21, .09), (.23, .13), (.2, .16)], (0, 0, .88), c, 28)
                        t = np.arange(48)*TAU/48
                        f = np.where(np.arange(48) % 4 == 0, 1, .93)
                        loft([np.c_[np.cos(t)*f*r, np.sin(t)*f*r, np.full(48, z)] for r, z in ((.195, 1.04), (.195, 2.2), (.165, 4.02))], c, soft=24)
                        lathe([(.165, 0), (.185, .02), (.165, .04), (.17, .2), (.25, .4), (0, .4)], (0, 0, 4.02), c, 24)
                        for r, z, L, n in ((.165, .05, .2, 7), (.175, .15, .23, 7)):
                            for i in ring(n, r, 22 if z > .1 else 0):
                                leaf(L, .13, (0, 0, 4.02+z), 'marble', (0, -76, 0), droop=.65, fold=.25, t=.012, n=3)
                        for i in ring(4, .24, 45):
                            torus(.045, .016, (.0, 0, 4.37), c, rot=(90, 0, 0), seg=16, seg2=6)
                        extr([(.29, .29), (.0, .235), (-.29, .29), (-.235, 0), (-.29, -.29), (0, -.235), (.29, -.29), (.235, 0)], .07, (0, 0, 4.42), c, 'xy', b=.01)
                        box(.56, .66, .28, (0, .03, 4.49), m, b=.012)
                        box(.6, .72, .24, (0, .02, 4.77), 'paint#8a3a2a', b=0)
                        box(.8, .9, .16, (0, .03, 5.02), c, b=.025)
                        # captive warrior statue on the attic
                        with at(0, .3, 5.4):
                            box(.46, .42, .16, m=c, b=.015)
                            sculpt([((0, 0, .7), (0, 0, 1.02), .14, .18), ((0, -.01, 1.32), None, (.09, .1, .12), 0), ((0, .01, 1.1), (0, 0, 1.24), .07, .06), ((0, 0, .72), (0, .02, .3), .16, .2), ((-.17, 0, 1.08), (-.22, -.05, .8), .055, .045), ((.17, 0, 1.08), (.24, -.08, .86), .055, .045), ((.24, -.08, .86), (.1, -.17, .9), .045, .04), ((-.12, .1, 1.05), (-.16, .13, .25), .08, .1)], .045, 18, 'marble', lambda V, N: .01*np.sin(np.arctan2(V[:, 1], V[:, 0])*14)*(V[:, 2] < .75))
                # roundels with relief, frieze panels, festoons
                for x in (-2.35, 2.35):
                    with at(x, -1.02, 3.62):
                        lathe([(.36, 0), (.38, .05), (.44, .07), (.49, .04), (.5, 0)][::-1], m=c, seg=44, rot=(90, 0, 0))
                        extr(circ(.37, 36), .03, m='paint#3a4a6a', b=0)
                        ball(.13, (0, -.05, .06), 'marble', s=(.85, .8, 1.15), seg=18, rows=12)
                        ball(.17, (0, -.03, -.2), 'marble', s=(1.2, .5, .7), seg=16, rows=10)
                        for i in range(11):
                            with at(rot=(0, -125+i*25, 0)):
                                leaf(.09, .035, (0, -.03, .22), 'gold', (0, -60, 0), n=3, t=.006)
                    extr(rrect(1.15, .5, .02, 2, x, 2.73-.0), .07, (0, -.99, 0), c, b=.012, holes=[rrect(1.03, .38, .02, 2, x, 2.73)])
                    for i in range(5):
                        with at(x-.4+i*.2, -1.0, 2.57):
                            sculpt([((0, 0, .06), (0, 0, .2), .035, .04), ((0, -.01, .285), None, (.026, .028, .032), 0), ((0, 0, .06), (.03, 0, -.02), .025, .018), ((.03, 0, .21), (.075, -.02, .3 if i % 2 else .14), .015, .012)], .015, 12, 'marble')
                # inscription on the attic
                box(2.2, .06, .7, (0, -.98, 5.88), c, b=.015)
                text('VICTORIA', .3, (0, -1.02, 6.08), 'bronze', t=.06)
    z = zb+5.2
    for w, d, h, q in ((7.36, 2.1, .1, 0), (7.5, 2.24, .08, .1), (7.75, 2.5, .13, .18)):
        box(w, d, h, (0, 0, z+q), c, b=.02)
    stamp(lambda: box(.1, .1, .09, m=c, b=0), [((x, s*1.2, z+.09), (0, 0, 1)) for s in sides() for x in np.arange(-3.7, 3.72, .264)])
    box(7.0, 1.9, 1.35, (0, 0, z+.3), m, b=.02)
    for w, d, h, q in ((7.2, 2.1, .1, 1.65), (7.45, 2.35, .13, 1.75)):
        box(w, d, h, (0, 0, z+q), c, b=.025)
    # bronze four-horse chariot
    zt = z+1.88
    with at(0, 0, zt):
        box(2.7, 1.5, .16, m=c, b=.02)
        for i in range(4):
            x = (i-1.5)*.52
            k = 1 if i % 2 else -1
            with at(x, -.3, .16, (0, 0, (i-1.5)*-7)):
                sculpt([((0, .3, .66), (0, -.25, .7), .15, .16), ((0, -.28, .78), (0, -.45, 1.08), .11, .075), ((0, -.46, 1.12), (0, -.64, 1.0), .068, .042), ((0, .42, .66), (0, .52, .35), .045, .03)]
                       + [((e*.03, -.43, 1.18), (e*.03, -.42, 1.24), .018, .008) for e in sides()]
                       + [p for e in sides() for p in (((e*.075, .32, .58), (e*.085, .4, .3), .07, .035), ((e*.085, .4, .3), (e*.085, .34, .02), .034, .028))]
                       + [((k*.075, -.27, .58), (k*.085, -.5, .52), .055, .035), ((k*.085, -.5, .52), (k*.085, -.46, .3), .032, .026), ((-k*.075, -.27, .58), (-k*.085, -.3, .3), .055, .033), ((-k*.085, -.3, .3), (-k*.085, -.32, .02), .032, .028)]
                       + [((0, -.24+.0, .9), (0, -.4, 1.18), .03, .02)], .035, 28, 'bronze')
        with at(0, .5, .16):
            for e in sides():
                torus(.2, .025, (e*.33, 0, .21), 'bronze', axis='x', seg=28, seg2=7)
                for a in np.arange(3)*60:
                    with at(e*.33, 0, .21, (a, 0, 0)):
                        rod((0, 0, -.19), (0, 0, .19), .014, 'bronze', seg=8)
            sheet(lambda u, v: (.3*math.cos(math.pi*(1+u)), .12+.32*math.sin(math.pi*(1+u)), .2+.42*v*(.75+.25*math.sin(math.pi*u))), 18, 3, 'bronze', .03, soft=60)
            sculpt([((0, .02, .75), (0, 0, 1.02), .13, .16), ((0, -.02, 1.34), None, (.085, .095, .11), 0), ((0, 0, 1.1), (0, 0, 1.26), .06, .055), ((0, .02, .74), (0, .06, .3), .16, .2), ((-.16, 0, 1.08), (-.3, -.22, .98), .05, .04), ((.16, 0, 1.08), (.32, -.1, 1.34), .05, .04)], .045, 30, 'bronze')
            rod((.32, -.1, 1.0), (.32, -.1, 1.75), .014, 'gold')
            for i in range(9):
                with at(.32, -.1, 1.72, (0, i*40, 0)):
                    leaf(.12, .04, (.03, 0, 0), 'gold', (0, 0, 0), n=3, t=.005)
            for e in sides():
                for i in range(5):
                    with at(e*.08, .1, 1.05, (0, 0, 0)):
                        leaf(.55-.06*i, .13, (0, 0, -.05*i), 'bronze', (0, -48+15*i, 0 if e > 0 else 180), droop=.3, t=.008, n=4)
    for i in range(8):
        a = i*2.4
        tuft(10, .22, .03, .09, at_=(4.8*math.cos(a), 2.4*math.sin(a), .04), tint=('#6a7a34', '#b8b860'))


@asset('buildings', 'windmill-greek-island', AN+' '+TOWN, 'white mill mediterranean')
def _():
    wh, bl = 'plaster#f8f6f0', 'enamel#2f6fb0'
    rock(6.4, 6.2, .9, (0, 0, -.28), 'stone#b8b0a0', sub=4, cuts=20, seed=3)
    # dry-stone terrace with whitewashed joints
    B = []
    for j in range(3):
        n = 34
        for i in range(n):
            a = (i+.5*(j % 2))*360/n
            r = 2.5-.05*j
            B.append((r*math.cos(math.radians(a)), r*math.sin(math.radians(a)), .28+j*.17, .3, .48, .18, a))
    masonry(B, 'stone#c0b8a6', .16, .16, 4, core=True)
    lathe([(0, .8), (2.36, .8), (2.4, .74), (2.4, .3)][::-1], m='stone#d8d2c4', seg=48)
    Z = .8
    # lime-washed tower with a soft uneven face
    n0 = len(S.parts)
    prof = [(1.72, 0), (1.72, .1)]+[(1.7-.17*t**1.2, .1+3.55*t) for t in np.linspace(.05, 1, 12)]+[(1.6, 3.72), (1.6, 3.84), (0, 3.86)]
    lathe(prof, (0, 0, Z), 'plaster', 60, soft=50)
    rework(S.parts[n0], lambda V, N: .016*waves(V, 2.4, 3)*(V[:, 2] < 3.5), lambda V, N, C: mix(mix('#fbf9f4', '#e6e0d2', np.clip(.35+.5*waves(V, 1.6, 5), 0, 1)), '#b8ae98', np.clip((.3-V[:, 2])*2, 0, .6)))
    lathe([(1.73, 0), (1.755, .02), (1.75, .26), (1.72, .28)], (0, 0, Z), bl, 56)
    # patches where the plaster has fallen off the stones
    for a, z, k in ((-35, 1.1, 1), (-150, 2.3, .8), (40, 2.7, .7)):
        r = 1.7-.17*(z/3.6)**1.2
        with at(0, 0, Z+z, (0, 0, a+90)):
            q = []
            for j in range(3):
                for i in range(3-(j != 1)):
                    q.append(((i-1+.5*(j != 1))*.24*k, -r+.02, (j-1)*.15*k, .22*k, .12, .14*k))
            masonry(q, 'stone#b0a48e', .15, .2, int(a) % 7+2)
    # thatched cap in ragged layers, rope ties and finial
    for i in range(6):
        t = i/6
        r = 1.98*(1-t)**.92+.1
        z = Z+3.72+1.75*t
        n = 40

        def lay(u, v, r=r, z=z, i=i):
            a = u*TAU
            j = .035*math.sin(a*11+i*2)+.03*math.sin(a*17+i)
            q = r*(1-.42*v)+(j if v < .01 else 0)
            return q*math.cos(a), q*math.sin(a), z+(.52*v)+(j*.6 if v < .01 else 0)+.03*math.sin(math.pi*v)
        sheet(lay, 68, 3, 'straw~.6#b7a274' if i % 2 else 'straw~.6#9f8a5e', .045, soft=60)
    lathe([(.2, 0), (.22, .06), (.1, .2), (0, .3)], (0, 0, Z+5.35), 'straw~.6#9f8a5e', 18)
    for i in ring(8, 0, 11):
        tube([(.16, 0, Z+5.5), (1.02, 0, Z+4.86), (1.9, 0, Z+3.93), (2.02, 0, Z+3.7)], .015, 'cloth#a98d5d', 5, 3)
        box(.1, .08, .16, (2.0, 0, Z+3.52), 'stone#a89c86', b=.02)
    # stairs curling up to a blue door
    B = []
    for i in range(7):
        a = -95+i*8.5
        q = math.radians(a)
        B.append((2.08*math.cos(q), 2.08*math.sin(q), Z, .72, .34, .13*(7-i), a))
    masonry(B, 'stone#ece6da', .06, .08, 8, .006)
    a = -100
    with at(1.66*math.cos(math.radians(a)), 1.66*math.sin(math.radians(a)), Z+.9, (-2, 0, a+90)):
        o = np.vstack([[(-.46, 0), (.46, 0), (.46, 1.35)], arc(.46, 8, 172, 12, 0, 1.35), [(-.46, 1.35)]])
        extr(o, .26, m='stone#ece6da', b=.02, holes=[np.vstack([[(-.36, .01), (.36, .01), (.36, 1.35)], arc(.36, 8, 172, 12, 0, 1.35), [(-.36, 1.35)]])])
        for i in range(5):
            x = (i-2)*.142
            box(.137, .06, 1.32+math.sqrt(max(0, .355**2-(abs(x)+.06)**2)), (x, -.02, .01), bl, b=.008)
        for z in (.22, 1.1):
            box(.62, .03, .06, (-.02, -.06, z), 'paint#3a3c40', b=.006)
            rivets([(x, -.077, z+.03) for x in (-.28, -.14, 0, .14)], .014, (0, -1, 0), 'paint#3a3c40')
        torus(.045, .01, (.25, -.085, .72), 'paint#3a3c40', axis='y', seg=20, seg2=6)
    for a, z, wd in ((-52, 2.55, .42), (20, 1.75, .42), (150, 2.2, .42), (-140, 1.6, .36)):
        r = 1.7-.17*((z+.2)/3.6)**1.2
        with at(r*math.cos(math.radians(a)), r*math.sin(math.radians(a)), Z+z, (-3, 0, a+90)):
            window(wd, .56, (0, -.0, 0), frame=bl, t=.1)
            box(wd+.2, .16, .07, (0, -.05, -.078), wh, b=.015)
            for s in sides():
                with at(s*(wd/2+.02), -.05, .0, (0, 0, -s*22)):
                    louvres(wd*.46, .54, 8, (s*wd*.26, -.02, 0), m=bl, back=bl, depth=.03)
            if a in (-52, 20):
                box(wd+.05, .15, .13, (0, -.16, -.13), 'plaster#b9643f', b=.015)
                foliage([((x, -.18, .06), (0, 0, 1)) for x in (-.13, .13)], .11, 12, .07, .05, tint=('#3f7a34', '#8ac050'))
                for q in range(9):
                    ball(.024, (rand(-.22, .22), -.18+rand(-.07, .05), .06+rand(0, .1)), 'cloth#e8304a', seg=7, rows=5)
    # sail wheel: turned shaft, twelve spars, triangular canvas wrapped at the leading edge, tension rope
    with node('sails', 0, -1.95, Z+3.98):
        lathe([(0, -.42), (.05, -.4), (.09, -.3), (.14, -.24), (.17, -.12), (.17, .06), (.1, .1), (.1, 1.4)], m='oak', seg=24, rot=(-90, 0, 0))
        for y in (-.2, .02):
            lathe([(.172, -.02), (.18, -.018), (.18, .018), (.172, .02)], (0, y, 0), 'paint#3a3c40', 24, (90, 0, 0))
        rod((0, -.38, 0), (0, -1.0, 0), .035, 'oak', .02, 12)
        n = 12
        for i in ring(n, 0, 0, 'y'):
            rod((.1, 0, 0), (2.75, 0, 0), .042, 'oak', .026, 10)
            rod((2.7, 0, 0), (0, -.97, 0), .006, 'cloth#a98d5d', seg=5)

            def sail_(u, v):
                x = .75+1.9*u
                w = (.12+.92*u)*v
                return x, -.045-.17*math.sin(v*math.pi)*(.3+.7*u)*math.sin(min(1, u*1.25)*math.pi*.55+.3), .035+w
            sheet(sail_, 12, 7, 'cloth#f6f0e0', .012, soft=70)
            tube([sail_(1, v) for v in np.linspace(0, 1, 6)], .014, 'cloth#a98d5d', 5, 0)
            for q in (.1, .35, .6, .85):
                torus(.047, .009, (.75+1.9*q, 0, 0), 'cloth#a98d5d', axis='x', seg=14, seg2=5)
        tube([(2.7*math.cos(i*TAU/n), -.0, 2.7*math.sin(i*TAU/n)) for i in range(n)], .014, 'cloth#a98d5d', 6, 0, True)
    # millstones, sacks, oil jar, bougainvillea over the terrace, low wall
    with at(1.75, 1.75, .8, (0, 0, 30)):
        lathe([(.09, 0), (.44, 0), (.46, .03), (.46, .15), (.43, .18), (.09, .18)], (0, 0, 0), 'stone#a89c86', 34)
    with at(2.15, -.55, .8):
        lathe([(0, 0), (.13, 0), (.24, .18), (.25, .34), (.15, .52), (.11, .58), (.14, .63), (.1, .63), (0, .5)], m='plaster#b9643f', seg=30, sm=1)
        for s in sides():
            tube([(s*.13, 0, .6), (s*.25, 0, .57), (s*.24, 0, .42)], .018, 'plaster#b9643f', 8, 4)
    for i, (x, y) in enumerate(((-2.0, -.35), (-1.98, -.75), (-1.9, -.5))):
        with at(x, y, .8+(.36 if i == 2 else 0), (0, 0, i*40)):
            lumpy(lambda: lathe([(0, 0), (.17, .01), (.21, .1), (.2, .28), (.11, .38), (.07, .41), (.12, .47), (0, .45)], m='cloth#c8b48a', seg=26, sm=1), .012, 12, i)
            torus(.08, .012, (0, 0, .41), 'cloth#a98d5d', seg=16, seg2=5)
    q = [(-1.35, -1.55, .5), (-1.3, -1.5, 1.3), (-1.05, -1.45, 2.2), (-.75, -1.52, 2.75), (-.35, -1.62, 2.95)]
    tube([(x-.05, y-.1, z+.15) for x, y, z in q], [.06, .05, .035, .015], 'oak', 9, 5)
    T = [(tuple(np.array(p)+[rand(-.2, .2), -.14, .15+rand(-.1, .15)]), (0, -1, 0)) for p in spline(q, 3)[4:]]
    foliage(T, .3, 20, .14, .1, tint=('#3f7a34', '#8ac050'))
    foliage([(tuple(np.array(p)+[rand(-.12, .12), -.12, rand(0, .12)]), n) for p, n in T], .26, 14, .11, .1, tint=('#c02a70', '#ff6ab0'))
    for i in range(12):
        a = i*2.4
        tuft(10, .25, .028, .1, at_=(2.85*math.cos(a), 2.8*math.sin(a), .38), tint=('#7a8a44', '#c8c070'))
