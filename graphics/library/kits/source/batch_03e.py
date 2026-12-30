"""Batch 3: armour and clothing."""
from batch_03_parts import *  # noqa: F401,F403


# ---- armour
ARM = RPG+' soulslike turn-based-jrpg'


def stand(h=1.0, r=.02, R=.17):
    """Turned wooden display stand."""
    p = [(0, 0), (R, 0), (R*1.02, .008), (R*1.02, .02), (R*.92, .028), (R*.8, .032), (R*.35, .045), (r*1.9, .06), (r*1.5, .09), (r*2, .11), (r*2, .125), (r*1.1, .15), (r, .2), (r, h-.05), (r*1.4, h-.03), (r*1.4, h), (0, h)]
    turn(p, .004, m='walnut', seg=22)


def hem(f, us, v, r, m, seg=8, out=0.):
    """Rolled rim along a surface."""
    return tube([on(f, u, v, out)[0] for u in us], r, m, seg, 0)


def riv(f, u, v, r, m='brass', out=0.):
    p, n, rot = on(f, u, v, out)
    with at(*p, rot=(0, 0, rot[2])):
        with at(rot=(rot[0], 0, 0)):
            dot(r, (0, 0, 0), m, (1, .55, 1))


@asset('fantasy', 'great-helm-crusader', ARM, 'armour helmet knight head')
def _():
    def skin(z0, z1, k=1., out=0., a0=-90, a1=90, bulge=0.):
        """Plate of the helm between two heights and angles; angle 0 is the face and is keeled."""
        def f(u, v):
            z = z0+(z1-z0)*v
            a = math.radians(a0+(a1-a0)*u)
            w = float(np.interp(z, [0, .1, .19, .275], [.108, .112, .108, .092]))+out
            d = float(np.interp(z, [0, .1, .19, .275], [.135, .132, .125, .105]))+out
            keel = 1+.055*math.exp(-(a/.3)**2)*k
            zz = z-(.03*max(0, math.cos(a))**2*(1-z/.12) if z < .12 else 0)
            return w*math.sin(a), -d*math.cos(a)*keel, zz+.03
        return f
    st = 'steel'
    F1, F2 = skin(0, .172, 1, .004), skin(.19, .275, 1, .001)
    B1, B2 = skin(0, .185, 0, .0, 85, 275), skin(.17, .275, 0, .003, 85, 275)
    sheet(F1, 44, 10, st, .003)
    sheet(F2, 44, 6, st, .003)
    sheet(B1, 36, 9, st, .003)
    sheet(B2, 36, 6, st, .003)
    # bridge over the nose between the two eye slits, and side pieces beside them
    N = skin(.16, .2, 1, .0015, -7, 7)
    sheet(N, 6, 3, st, .004)
    for s in sides():
        sheet(skin(.16, .2, 1, .0015, *((60, 95) if s > 0 else (-95, -60))), 8, 2, st, .003)
    # inside: dark padded arming cap
    lathe([(.095, .03), (.103, .06), (.1, .2), (.085, .3), (0, .302)], m='cloth#2b2622', seg=22)
    # crown plate, flanged over the sides
    o = np.array([[(.0935)*math.sin(a), -.1065*math.cos(a)*(1+.05*math.exp(-(((a+math.pi) % TAU-math.pi)/.3)**2))] for a in np.linspace(0, TAU, 56, endpoint=False)])
    loft([np.c_[o*k, np.full(56, z)] for k, z in ((1.035, .291), (1.045, .296), (1.03, .306), (.97, .314), (.6, .319), (.05, .321))], st, soft=40)
    # brass cross: the bar follows the brow, the post follows the keel
    for a0, a1 in ((-64, -6.5), (6.5, 64)):
        g = skin(.183, .203, 1, .0065, a0, a1)
        sheet(g, 18, 2, 'brass', .003)
        for u in np.linspace(.06, .94, 6):
            riv(g, u, .5, .0032, 'steel', .0015)
    for s in sides():  # fleur ends
        g = skin(0, .275, 1, .008, -90, 90)
        p, n, r = on(g, .5+s*66/180, .193/.275)
        with at(*p, rot=(0, 0, r[2])):
            slab(rounded([(0, -.022), (.012, -.012), (.02, 0), (.012, .012), (0, .022), (-.012, .012), (-.02, 0), (-.012, -.012)], .003, 2, True), .004, .001, m='brass', n=1)
    g = skin(.0, .27, 1, .008, -5, 5)
    sheet(g, 4, 18, 'brass', .003)
    for v in (.06, .2, .34, .48, .62, .84, .95):
        riv(g, .5, v, .0032, 'steel', .0015)
    # breaths: a cross of holes on each cheek, dark and rimmed
    for s in sides():
        for i in range(5):
            for j in range(5):
                if (i == 2) or (j == 2):
                    p, n, r = on(skin(0, .275, 1, .0058, -90, 90), .5+s*(30+(i-2)*6.2)/180, (.085+(j-2)*.0145)/.275)
                    with at(*p, rot=(0, 0, r[2])):
                        cyl(.0036, .0014, m='black', axis='y', seg=12, b=0)
                        torus(.0038, .0007, m=st, axis='y', seg=12, seg2=5)
    for u in np.linspace(.02, .98, 21):  # rivets round the joins and rim
        riv(F2, u, .9, .003, 'steel', .0015)
        if abs(u-.5) > .06:
            riv(F1, u, .06, .003, 'steel', .0015)
            riv(B1, u, .06, .003, 'steel', .0015)
    for u in np.linspace(.04, .96, 13):
        riv(B2, u, .1, .003, 'steel', .0015)
        riv(B2, u, .9, .003, 'steel', .0015)
    hem(skin(0, .275, 1, .004), np.linspace(0, 1, 40), 0, .0028, st)
    hem(skin(0, .275, 0, .002, 88, 272), np.linspace(0, 1, 34), 0, .0028, st)
    cuts(F1, 14, .14, .0011, 'steel#f4f6f8', .0018, (.08, .12), (.92, .85), 'steel#4a4f55')
    cuts(F2, 6, .14, .0011, 'steel#f4f6f8', .0018, (.1, .2), (.9, .8), 'steel#4a4f55')
    # chain that ties it to the breastplate
    p = on(F1, .7, .1, .004)[0]
    torus(.007, .0014, tuple(p+[0, 0, -.004]), 'blackiron', axis='y', seg=16, seg2=6)
    chain(tuple(p+[0, 0, -.01]), (p[0]+.06, p[1]-.05, .006), .017, .0015, 'blackiron', sag=.008)
    chain((p[0]+.06, p[1]-.05, .006), (p[0]-.02, p[1]-.1, .004), .017, .0015, 'blackiron')


@asset('fantasy', 'viking-helmet-horned', ARM, 'armour helmet norse head')
def _():
    def sk(u, v, out=0.):
        a, b = u*TAU, v*math.pi/2
        r = math.cos(b)**.85+out/.12
        return .12*r*math.sin(a), -.136*r*math.cos(a), .075+(.132+out)*math.sin(b)**.95
    f = lambda u, v: sk(u, .001+v*.985)
    paint(sheet(f, 56, 16, 'iron', .004), lambda V: mix('#6a6c70', '#4a4844', step(V[:, 2], .16, .08)*.8))
    lathe([(.108, .066), (.112, .08), (.1, .15), (0, .19)], m='leather~.45#3a2718', seg=22)
    b = 'bronze#a57a40'
    for u in (0, .25, .5, .75):  # crossing ribs with a cast rope edge
        g = lambda s, t, u=u: sk(u+(s-.5)*.034*(1+1.6*t**3), .02+t*.95, .005)
        sheet(g, 3, 18, b, .004)
        for q in (.0, 1.):
            tube([on(g, q, t, .002)[0] for t in np.linspace(0, .93, 16)], .0022, b, 7, 0)
        for t in np.linspace(.08, .82, 7):
            riv(g, .5, t, .0042, 'iron', .0015)
    lathe(rounded([(0, 0), (.022, 0), (.024, .004), (.017, .01), (.012, .014), (.007, .03), (0, .034)], .002, 2), (0, 0, .204), b, 20)
    band = lambda u, v: (.1265*math.sin(u*TAU), -.1425*math.cos(u*TAU), .052+.036*v)
    sheet(band, 60, 2, b, .005)
    for v in (0, 1):
        tube([on(band, u, v, .002)[0] for u in np.arange(56)/56], .0034, b, 8, 0, True)
    for i in range(28):  # knotwork: two waves crossing between the rims
        riv(band, (i+.5)/28, .5, .0034, 'iron', .0035)
    for q in (0, .5):
        tube([on(band, u, .5+.36*math.sin((u*14+q)*TAU), .0035+.0012*math.cos((u*14+q)*TAU*2))[0] for u in np.arange(224)/224], .0017, 'gold#c89a3c', 5, 0, True)
    # spectacle guard and nasal
    for s in sides():
        P = [(.008, .052), (.02, .066), (.045, .068), (.066, .052), (.064, .03), (.042, .016), (.02, .022), (.009, .036)]
        q = spline(P, 4, True)
        out = lambda x: -.1425*math.sqrt(max(.05, 1-(x/.128)**2))-.004
        tube([(s*x, out(x), z) for x, z in q], .0055, b, 11, 0, True, flat=.6)
        for k in range(9):
            x, z = q[k*3+1]
            dot(.0024, (s*x, out(x)-.0045, z), 'iron')
    slab(rounded([(-.009, .075), (.009, .075), (.0085, .03), (.012, .002), (0, -.012), (-.012, .002), (-.0085, .03)], .003, 2, True), .008, .003, (0, -.149, 0), b, n=2)
    for z in (.06, .035, .01):
        dot(.003, (0, -.1535, z), 'iron', (1, .6, 1))
    # hinged cheek plates and leather neck guard
    for s in sides():
        ck = lambda u, v, s=s: (s*(.123-.012*v**2), -.052+(.034-.012*v)*(2*u-1)*s-.022*v, .046-.088*v+.012*math.sin(v*math.pi)*abs(2*u-1))
        sheet(ck, 8, 10, 'iron', .004)
        tube([on(ck, u, v)[0] for u, v in [(0, t) for t in np.linspace(0, 1, 8)]+[(t, 1) for t in np.linspace(.15, .85, 5)]+[(1, t) for t in np.linspace(1, 0, 8)]], .0028, b, 7, 0)
        for y in (-.07, -.052, -.034):
            rod((s*.127, y-.006, .049), (s*.127, y+.006, .049), .0035, b, seg=10)
        lace = [(s*.112, -.075, -.038), (s*.108, -.085, -.07), (s*.09, -.1, -.1)]
        tube(lace, .0022, 'leather~.45#6b4226', 6, 4)
    ng = lambda u, v: ((.122+.014*v)*math.sin(math.radians(92+176*u)), -(.138+.02*v)*math.cos(math.radians(92+176*u)), .05-.075*v)
    for i in range(3):
        g = lambda u, v, i=i: tuple(np.array(ng(u, (i+v*1.25)/3.2))+np.array([0, 0, 0]))
        sheet(lambda u, v, g=g, i=i: tuple(np.array(g(u, v))*[1+.012*(2-i), 1+.012*(2-i), 1]), 34, 3, 'leather~.45#5a3a22', .004)
        for u in np.linspace(.03, .97, 15):
            p, n, r = on(g, u, .8, .003+.002*(2-i))
            dot(.0032, tuple(p), b, sub=1)
    # horns: growth rings, dark tips, bronze sockets
    for s in sides():
        P = spline([(s*.112, .004, .112), (s*.15, .0, .118), (s*.196, -.008, .142), (s*.222, -.016, .19), (s*.222, -.026, .24), (s*.208, -.036, .283)], 9)
        t = np.linspace(0, 1, len(P))
        r = .029*(1-t**1.7*.97)*(1+.05*np.sin(t*70)*(t < .6)+.018*np.sin(t*151))
        p = tube(P, r, 'bone~.35', 20, 0)
        paint(p, lambda V: mix(mix('#e8dcc0', '#a98f66', .5+.5*waves(V*1., 60, 3)), '#2a211a', step(V[:, 2], .2, .275)))
        for k, R in ((2, .034), (5, .0325)):
            q, d = P[k], P[k+1]-P[k]
            torus(R, .0045, tuple(q), b, rot=(0, math.degrees(math.atan2(d[0], d[2])), 0), seg=22, seg2=8)
        d = P[5]-P[1]
        rod(tuple(P[0]), tuple(P[5]), .0345, b, .0315, seg=20)
        with at(*P[3], rot=(0, math.degrees(math.atan2(d[0], d[2])), 0)):
            for i in ring(8):
                dot(.0032, (.0335, 0, 0), 'iron')


@asset('fantasy', 'breastplate-steel', ARM, 'armour chest knight')
def _():
    stand(.62)
    tube([(0, 0, .55), (0, 0, .95)], .02, 'walnut', 12, 0)
    box(.36, .035, .04, (0, 0, .94), 'walnut', b=.012)
    lathe(rounded([(0, .95), (.03, .95), (.024, 1.0), (.045, 1.05), (.055, 1.1), (.045, 1.15), (0, 1.165)], .01, 3), m='walnut', seg=24)
    Z = [.6, .66, .74, .84, .92, .99, 1.03]
    def tor(side, out=0.):
        def f(u, v):
            a = (u-.5)*math.pi*1.0
            z = .6+.43*v
            w = float(np.interp(z, Z, [.158, .15, .172, .196, .19, .165, .125]))+out
            d = float(np.interp(z, Z, [.125, .118, .142, .158, .14, .105, .085] if side > 0 else [.105, .098, .112, .125, .12, .1, .08]))+out
            c = max(0, math.cos(a))
            k = 1+(.1*math.exp(-(a/.14)**2)*math.sin(math.pi*min(1, v*1.05)) if side > 0 else -.03*math.exp(-(a/.2)**2))
            arm = max(0, abs(math.sin(a))-.72)/.28   # cut away under the arms
            zz = z-(.12*arm**1.5*max(0, (v-.45)/.55)) if side else z
            neck = .055*max(0, 1-abs(math.sin(a))/.55)**1*max(0, (v-.8)/.2)
            return w*math.sin(a)*side, -d*c**.72*k*side, zz-neck
        return f
    F, B = tor(1), tor(-1, -.002)
    # fluted face: ridges fan out of the waist
    def fl(u, v):
        p, a = np.array(F(u, v)), (u-.5)*2
        r = .0035*math.cos(a*26/(1+1.1*v))*step(np.array([abs(a)]), .12, .2)[0]*(1-step(np.array([abs(a)]), .62, .75)[0])*step(np.array([v]), .02, .12)[0]*(1-step(np.array([v]), .5, .72)[0])
        n = np.array([p[0], p[1], 0])/max(1e-6, math.hypot(p[0], p[1]))
        return p+n*r
    sheet(fl, 80, 22, 'steel', .004)
    sheet(B, 36, 14, 'steel', .004)
    hem(F, np.linspace(.0, 1, 40), 1, .0065, 'steel', 9)
    hem(F, np.linspace(.0, 1, 36), 0, .005, 'steel')
    hem(B, np.linspace(.0, 1, 36), 1, .0055, 'steel')
    g = lambda u, v: F(.27+.46*u, .84+.05*v)
    sheet(lambda u, v: tuple(np.array(on(g, u, v, .003)[0])), 30, 2, 'gold#c89a3c', .002)
    for u in np.linspace(.03, .97, 13):
        riv(g, u, .5, .0032, 'steel', .005)
    for s in sides():  # side straps
        for z in (.68, .76):
            q = [(s*.13, -.085, z), (s*.158, -.03, z+.003), (s*.158, .02, z+.003), (s*.135, .06, z)] if z < .7 else [(s*.15, -.085, z), (s*.181, -.03, z+.003), (s*.181, .02, z+.003), (s*.152, .07, z)]
            tube(q, .011, 'leather~.45', 10, 5, flat=.25)
            with at(q[1][0]+s*.0045, q[1][1], z+.003, (0, 0, s*90)):
                buckle(.024, .03, r=.0022)
    # faulds: overlapping lames under the waist, then two hinged tassets
    for i in range(4):
        z0 = .615-.032*i
        w, d = .16+.009*i, .128+.009*i
        g = lambda u, v, z0=z0, w=w, d=d: ((w+.004-.012*v)*math.sin((u-.5)*3.2), -(d+.004-.012*v)*max(0, math.cos((u-.5)*3.05))**.8, z0-.02+.046*v-.012*math.exp(-((u-.5)/.12)**2)*(1-v))
        sheet(g, 40, 3, 'steel', .003)
        hem(g, np.linspace(0, 1, 30), 0, .0028, 'steel', 7)
        for u in (.04, .2, .8, .96):
            riv(g, u, .55, .0038, 'brass', .002)
    for s in sides():
        with at(s*.093, -.138, .5, (6, 0, s*30)):
            tq = lambda u, v: ((u-.5)*.125*(1-.38*v**2.2), -.022*math.cos((u-.5)*2.6)*(1-.3*v)-.006*math.exp(-((u-.5)/.05)**2), .012-.17*v)
            sheet(lambda u, v: tq(1-u, v), 18, 12, 'steel', .0035)
            tube([tq(u, v) for u, v in [(0, t) for t in np.linspace(0, 1, 12)]+[(t, 1) for t in np.linspace(.1, .9, 8)]+[(1, t) for t in np.linspace(1, 0, 12)]], .003, 'steel', 8, 0)
            for x in sides():
                box(.013, .005, .045, (x*.035, -.024, .0), 'leather~.45', b=.0015)
                buckle(.018, .016, (x*.035, -.0285, .016), r=.0018)
                dot(.0032, (x*.035, -.0275, -.0+.006), 'brass', (1, .6, 1))
    # gorget
    for i in range(3):
        z = 1.0+.022*i
        go = lambda u, v, z=z, i=i: ((.086-.009*i+.01*(1-v))*math.sin(u*TAU), -(.075-.007*i+.01*(1-v))*math.cos(u*TAU), z+.027*v-(.018*(1-v)*math.cos(u*TAU) if i == 0 else 0))
        sheet(go, 36, 2, 'steel', .003)
        hem(go, np.arange(36)/36, 1, .0026, 'steel', 7).F
    # pauldrons: a domed cap and lames down the arm
    for s in sides():
        with at(s*.128, .004, .975, (0, s*38, 0)):
            for i in range(5):  # shells round the arm, each tucked under the one above
                t0, t1 = (0, .42) if i == 0 else (.34+.155*(i-1), .53+.155*(i-1))
                def pf(u, v, i=i, t0=t0, t1=t1, s=s):
                    t, a = t0+(t1-t0)*v, math.radians((u-.5)*(205-14*i))*s
                    r = .094*math.sqrt(max(.02, 1-max(0, 1-t/.42)**2))*(1-.12*max(0, t-.42))-.0022*i+.003*v
                    return s*t*.15, r*1.02*math.sin(a), r*math.cos(a)+.006*math.exp(-(a/.12)**2)*(i == 0)
                sheet(pf, 30, 8 if i == 0 else 3, 'steel', .003)
                tube([pf(u, 1) for u in np.linspace(0, 1, 26)], .0026, 'brass' if i in (0, 4) else 'steel', 7, 0)
                for u in (.1, .9):
                    riv(pf, u, .55, .0036, 'brass', .001)
        tube([(s*.1, -.1, .985), (s*.125, -.055, 1.02), (s*.125, .03, 1.022), (s*.1, .08, .985)], .014, 'leather~.45', 10, 5, flat=.22)
        with at(s*.115, -.079, 1.008, (-35, 0, s*28)):
            buckle(.032, .026, r=.0024)
    cuts(F, 12, .13, .0016, 'steel#f4f6f8', .0028, (.2, .35), (.8, .75), 'steel#4a4f55')
    # etched cross on the chest
    sheet(lambda u, v: tuple(on(F, .5+(u-.5)*.018, .5+.24*v, .0025)[0]), 3, 12, 'gold#c89a3c', .002)
    sheet(lambda u, v: tuple(on(F, .5+(u-.5)*.17, .635+.026*v, .0025)[0]), 24, 2, 'gold#c89a3c', .002)


@asset('fantasy', 'kite-shield-heraldic', ARM, 'armour shield knight')
def _():
    o = spline([(0, 0), (.1, .19), (.19, .42), (.25, .66), (.265, .82), (.225, .94), (.13, 1.01), (0, 1.035)], 8)
    zs, xs = o[:, 1], o[:, 0]
    top = 1.035
    dep = lambda x, z: 1.05*x*x+.12*(z-.55)**2
    def quart(s, lo, m, off, t, c=None, shr=0.):
        """One quarter of the curved board, from the middle line to the rim."""
        def f(u, v):
            z = (.018+.6*v) if lo else (.618+(top-.632)*v)
            if v == 1 and not lo:
                z = top-.0145
            w = float(np.interp(z, zs, xs))-shr
            x = s*max(w, .002)*(u if s > 0 else 1-u)
            return x, dep(x, z)-off, z
        return sheet(f, 14, 26 if lo else 22, m, t)
    def field(m, d):
        """Aged paint: grime toward the rim and knocks through to the wood."""
        def c(V):
            w = np.interp(V[:, 2], zs, xs)
            k = step(np.abs(V[:, 0])/np.maximum(w, .02), .7, 1.)*.45+.25*(waves(V+7, 14, 5) > .55)
            return mix(m, d, k)
        return c
    with at(0, 0, .02, (-9, 0, 0)):
        for s in sides():
            for lo in (0, 1):
                blue = (s > 0) == bool(lo)
                paint(quart(s, lo, 'enamel', .0, .016, shr=.003), field('#22459a' if blue else '#e3b53a', '#141f40' if blue else '#7a5a1c'))
        q = np.vstack([o, (o*[-1, 1])[::-1][1:-1]])
        rim = lambda V: np.c_[V[:, 0], V[:, 1]+dep(V[:, 0], V[:, 2]), V[:, 2]]
        tube(rim(np.c_[q[:, 0], np.full(len(q), -.0), q[:, 1]]), .0105, 'steel', 11, 0, True)
        for s in sides():
            for lo in (0, 1):  # battle scars through the paint to bare wood
                def g(u, v, s=s, lo=lo):
                    z = (.06+.5*v) if lo else (.66+.3*v)
                    x = s*(u if s > 0 else 1-u)*(float(np.interp(z, zs, xs))-.02)
                    return x, dep(x, z)-.0088, z
                cuts(g, 8, .4, .0036, 'wood~.4#d8b080', 0, (.25, .1), (.8, .85), 'enamel#1c1c22')
        # crossing steel bands
        bz = np.linspace(.03, 1.02, 26)
        sheet(lambda u, v: (lambda x, z: (x, dep(x, z)-.0105, z))((u-.5)*.044, .02+1.0*v), 3, 30, 'steel', .005)
        w = float(np.interp(.618, zs, xs))
        sheet(lambda u, v: (lambda x, z: (x, dep(x, z)-.0095, z))((u-.5)*2*(w-.006), .597+.042*v), 26, 3, 'steel', .005)
        for z in (.07, .15, .24, .33, .42, .51, .73, .82, .91, .98):
            dot(.0065, (0, dep(0, z)-.013, z), 'brass', (1, .6, 1))
        for x in (-.22, -.17, -.12, .12, .17, .22):
            dot(.0065, (x, dep(x, .618)-.012, .618), 'brass', (1, .6, 1))
        L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(o, axis=0), axis=1))]
        for t in np.linspace(.03, .985, 15):
            x, z = np.interp(t*L[-1], L, xs), np.interp(t*L[-1], L, zs)
            for s in sides():
                X = s*max(0, x-.004)
                dot(.0058, (X, dep(X, z)-.0095, z), 'brass', (1, .7, 1))
        # boss
        with at(0, dep(0, .618)-.012, .618, (90, 0, 0)):
            lathe(spline([(.078, -.002), (.076, .004), (.06, .008), (.054, .018), (.044, .036), (.025, .05), (.008, .056), (0, .057)], 3), m='steel', seg=30)
            for i in ring(8, .067):
                dot(.0055, (0, 0, .008), 'brass')
            lathe(rounded([(0, .054), (.012, .054), (.01, .062), (0, .066)], .002, 2), m='brass', seg=18)
        # fleur-de-lis on two quarters, lion-gold bars on the others
        def fleur(x, z, k, m):
            P = [[(0, .075), (.017, .04), (.012, .01), (.008, -.012), (-.008, -.012), (-.012, .01), (-.017, .04)]]
            for s in sides():
                P.append([(s*a, b) for a, b in ((.009, -.012), (.012, .012), (.028, .034), (.046, .034), (.052, .018), (.046, .004), (.04, .012), (.034, .012), (.026, -.002), (.02, -.012))])
                P.append([(s*a, b) for a, b in ((.0, -.02), (.007, -.02), (.012, -.038), (.026, -.044), (.02, -.052), (.006, -.05), (0, -.062))])
            for q in P:
                c = np.array(spline(q, 3, True))
                bend(slab(c*k+[x, z], .006, .0025, m=m, n=2), lambda V: np.c_[V[:, 0], V[:, 1]+dep(V[:, 0], V[:, 2])-.0095, V[:, 2]])
            bend(slab(rrect(.052*k, .011*k, .004*k, 3, x, z-.016*k), .009, .003, m=m, n=2), lambda V: np.c_[V[:, 0], V[:, 1]+dep(V[:, 0], V[:, 2])-.0095, V[:, 2]])
        fleur(.125, .41, 1.05, 'gold#dca838')
        fleur(-.135, .82, 1.25, 'gold#dca838')
        fleur(.135, .82, 1.25, 'enamel#22459a')
        fleur(-.125, .41, 1.05, 'enamel#22459a')
        # inside: planks, enarmes and pad
        for i in range(-2, 3):
            x = i*.085
            zt = float(np.interp(abs(x)+.036, xs[:34], zs[:34]))+.03
            zb = 1.0-1.3*abs(x)**1.6
            bend(box(.08, .006, zb-zt, (x, .011, zt), 'walnut', b=.002), lambda V: np.c_[V[:, 0], V[:, 1]+dep(V[:, 0], V[:, 2]), V[:, 2]])
        rbox(.2, .025, .2, (0, .028, .58), 'leather~.45#6b4226', .01, .03)
        for z in (.5, .74):
            tube([(-.13, .03, z), (-.09, .075, z), (0, .1, z), (.09, .075, z), (.13, .03, z)], .02, 'leather~.45#4a2d18', 10, 5, flat=.2)
            for s in sides():
                dot(.008, (s*.132, .034, z), 'brass')


@asset('fantasy', 'gauntlets-plate', ARM, 'armour hands knight')
def _():
    st = 'steel'
    for s in sides():
        with at(-s*.095, 0, 0, (0, 0, 180-s*14)):  # the plated backs face the viewer
            # flared cuff with a pointed, fluted edge and brass rim
            cf = lambda u, v, s=s: ((.0465+.036*(1-v)**1.7+.0012*math.cos(u*TAU*12)*(1-v))*math.sin(u*TAU), -(.041+.036*(1-v)**1.7+.0012*math.cos(u*TAU*12)*(1-v))*math.cos(u*TAU), .012+.125*v-.012*(1-v)**2*max(0, math.cos(u*TAU))**2)
            sheet(cf, 48, 14, st, .003)
            hem(cf, np.arange(48)/48, 0, .0036, 'brass', 9)
            for u in np.arange(12)/12:
                riv(cf, u, .13, .0026, 'brass', .001)
            tube([on(cf, u, .26, .001)[0] for u in np.arange(40)/40], .0012, 'brass', 6, 0, True)
            lathe([(.068, .02), (.045, .07), (.038, .14), (0, .14)], m='leather~.45#4a2d18', seg=20)
            # articulated wrist
            for i in range(4):
                k = 1+.02*math.sin(i)
                w = lambda u, v, i=i: ((.0475-.0008*i+.0022*(1-v))*math.sin(u*TAU), -(.041-.002*i+.0022*(1-v))*math.cos(u*TAU), .131+.0125*i+.018*v)
                sheet(w, 36, 2, st, .0022)
                for u in (.25, .75):
                    riv(w, u, .5, .003, 'brass', .001)
            # leather hand under the plates
            fx = [(-.0345, .238, 0.92), (-.0115, .248, 1.), (.0115, .246, .97), (.0345, .234, .82)]
            sdf([((-.02, .004, .19), (.02, .004, .19), .028, .028), ((-.026, .004, .225), (.028, .004, .225), .0165, .0165), ((0, .002, .17), (0, .002, .15), .034, .036)]
                + [((x*1., -.002, z-.012), (x*1.08, -.008, z+.05*k), .0098, .0092) for x, z, k in fx]
                + [((x*1.08, -.008, z+.05*k), (x*1.09, -.03, z+.077*k), .0092, .008) for x, z, k in fx]
                + [((-s*.03, -.006, .175), (-s*.062, -.022, .213), .0155, .0125), ((-s*.062, -.022, .213), (-s*.064, -.042, .243), .0122, .0098)], .006, 34, 'leather~.45#5a3822')
            # back-of-hand plate, keeled, with knuckle ridge on +Y
            bk = lambda u, v: ((.051+.002*v)*math.sin((u-.5)*2.7), .012+.036*max(0, math.cos((u-.5)*2.7))**.75-.004*v, .172+.063*v+.004*math.cos((u-.5)*10)*v)
            sheet(lambda u, v: bk(1-u, v), 26, 8, st, .003)
            tube([bk(u, 1) for u in np.linspace(.02, .98, 22)], .003, 'brass', 8, 0)
            for q in (-.6, 0, .6):
                tube([np.array(bk(.5+q*.22*(1+.3*t), t))+[0, .001, 0] for t in np.linspace(.05, .9, 8)], [.0008, .0022, .0026], st, 7, 0)
            for x, z, k in fx:  # knuckle cop and three lames a finger
                dot(.0125, (x*1.04, .017, z-.004), 'brass', (1, .9, 1), 2)
                dot(.0035, (x*1.04, .0285, z-.004), 'brass', (1, 1.4, 1))
                P = [np.array([x*1.05, -.001, z+.006]), np.array([x*1.08, -.007, z+.047*k]), np.array([x*1.09, -.0305, z+.079*k])]
                for j, (a, b, r0, r1) in enumerate(((P[0], P[0]*.5+P[1]*.5, .0165, .0158), (P[0]*.52+P[1]*.48, P[1], .016, .0152), (P[1]*.98+P[2]*.02, P[1]*.5+P[2]*.5, .0156, .0142), (P[1]*.55+P[2]*.45, P[2], .0146, .0108))):
                    d = b-a
                    d = d/np.linalg.norm(d)
                    sx = np.array([1., 0, 0])
                    up = np.cross(sx, d)
                    up = up if up[1] > 0 else -up
                    lm = lambda u, v, a=a, b=b, r0=r0, r1=r1, up=up: a+(b-a)*v+(r0+(r1-r0)*v)*(sx*math.sin((u-.5)*3.5)+up*math.cos((u-.5)*3.5))
                    t0 = np.cross(np.array(lm(.6, .5))-lm(.4, .5), np.array(lm(.5, .6))-lm(.5, .4)) @ up > 0
                    sheet(lm if t0 else (lambda u, v, lm=lm: lm(1-u, v)), 12, 3, st, .0018)
                    tube([lm(u, 1) for u in np.linspace(.04, .96, 10)], .0011, st, 6, 0)
                    if j < 3:
                        for u in (.12, .88):
                            dot(.0019, tuple(lm(u, .3)), 'brass', sub=0)
            A, B, C = np.array([-s*.036, .0, .182]), np.array([-s*.063, -.017, .214]), np.array([-s*.066, -.04, .246])
            for a, b, r0, r1 in ((A, A*.45+B*.55, .0195, .0172), (A*.5+B*.5, B, .0172, .0155), (B, C, .0152, .011)):  # thumb
                d = (b-a)/np.linalg.norm(b-a)
                up = np.array([-s*.75, .6, .1])
                up = up-d*(up @ d)
                up /= np.linalg.norm(up)
                sx = np.cross(up, d)
                lm = lambda u, v, a=a, b=b, r0=r0, r1=r1, up=up, sx=sx: a+(b-a)*v+(r0+(r1-r0)*v)*(sx*math.sin((u-.5)*3.3)+up*math.cos((u-.5)*3.3))
                t0 = np.cross(np.array(lm(.6, .5))-lm(.4, .5), np.array(lm(.5, .6))-lm(.5, .4)) @ up > 0
                sheet(lm if t0 else (lambda u, v, lm=lm: lm(1-u, v)), 12, 3, st, .002)
                tube([lm(u, 1) for u in np.linspace(.04, .96, 10)], .0013, st, 6, 0)
            tube([(-.042, -.018, .153), (-.02, -.0395, .153), (.02, -.0395, .153), (.042, -.018, .153)], .0065, 'leather~.45#3a2415', 9, 5, flat=.3)
            buckle(.017, .017, (0, -.0415, .153), r=.0014)


@asset('fantasy', 'boots-winged', ARM+' 3d-platformer', 'armour feet speed magic')
def _():
    c = '#6d4124'
    for s in sides():
        with at(s*.095, 0, 0, (0, 0, s*8)):
            V = sdf([((0, .038, .33), (0, .036, .12), .054, .04, c), ((0, .04, .12), (0, .03, .075), .042, .044, c), ((0, .03, .07), (0, -.07, .053), .045, .04, c), ((s*.002, -.07, .053), (s*.004, -.135, .05), .04, .029, c),
                     ((0, .05, .055), None, (.04, .045, .045), 0, c), ((0, -.02, .105), (0, -.075, .075), .026, .02, c)], .016, 44, 'leather~.45')
            p = S.parts[-1]
            paint(p, lambda V: mix(c, '#38200f', np.maximum(step(V[:, 2], .06, .025), .35*step(np.abs(waves(V+5, 26, 4)), .5, 1.1))))
            # welted sole with a stacked heel
            sole = spline([(-.041, .07), (-.043, .02), (-.036, -.03), (-.043, -.09), (-.03, -.15), (0, -.171), (.032, -.15), (.045, -.09), (.037, -.03), (.043, .02), (.041, .07), (0, .098)], 5, True)
            slab(sole, .011, .003, (0, 0, .013), 'leather~.45#2a1a10', 'xy', n=2)
            stitches(np.r_[[(x, y, .0245) for x, y in inset(sole, .0035)], [(*inset(sole, .0035)[0], .0245)]], .0055, .0009)
            for i in range(3):
                slab(np.array([(x, y) for x, y in sole if y > .025])-[0, 0], .0056, .001, (0, 0, i*.0052), 'wood#4a2c18' if i % 2 else 'leather~.45#2a1a10', 'xy', n=1)
            slab(np.array([(x, y) for x, y in sole if y < -.05]), .013, .003, (0, 0, .001), 'leather~.45#2a1a10', 'xy', n=1)
            # turned-down fleece cuff
            lathe(rounded([(.054, .335), (.06, .365), (.067, .372), (.074, .355), (.071, .315), (.064, .31), (.058, .33)], .006, 3), (0, .038, 0), 'leather~.45#c9a46a', 24)
            lathe([(.05, .33), (.055, .366), (.05, .355), (0, .33)], (0, .038, 0), 'fur~.4#f0e8d8', 18)
            fur_ring(.0605, .009, .368, .02, 340, (0, .038), arc_=(-50, 200), down=.8)
            # straps with gold buckles, back seam, toe cap
            R = lambda z: float(np.mean(np.hypot(V[np.abs(V[:, 2]-z) < .006, 0], V[np.abs(V[:, 2]-z) < .006, 1]-.038)))
            for z in (.17, .225, .28):
                r = R(z)+.0025
                sheet(lambda u, v, z=z, r=r: ((r+.0006*math.sin(v*math.pi))*math.sin(u*TAU), .038-(r+.0006*math.sin(v*math.pi))*math.cos(u*TAU), z+.017*(v-.5)), 32, 3, 'leather~.45#3a2314', .003)
                buckle(.022, .025, (0, .036-r, z), 'gold', r=.0021)
                for q in (-.014, -.021):
                    dot(.0017, (s*q, .038-math.sqrt(max(1e-6, r*r-q*q))-.002, z), 'gold', sub=0)
            sdf([((s*.003, -.09, .046), (s*.004, -.137, .045), .0395, .0315, '#c89a3c')], .004, 26, 'gold#d8a23a', cuts=[((0, -.03, .05), None, (.09, .068, .09)), ((0, -.1, -.02), None, (.12, .12, .044))])
            # wings: three ranks of feathers from a gold ankle boss
            with at(s*(.047), .035, .12):
                n = np.array([s*.5, -.85, .1])
                n = n/np.linalg.norm(n)
                P, D, L, W, C = [], [], [], [], []
                for rank, (cnt, l0, l1, w, a0, a1, off) in enumerate(((8, .2, .085, .031, 68, 4, .0), (7, .125, .058, .027, 66, 0, .005), (5, .07, .04, .023, 60, 0, .01))):
                    for i in range(cnt):
                        t = i/(cnt-1)
                        a = math.radians(a0+(a1-a0)*t)
                        P.append(n*(off+.0008*i)+np.array([s*.004, .004, .03*(1-t)-.008]))
                        D.append((s*math.cos(a), .55*math.cos(a), math.sin(a)))
                        L.append(l0+(l1-l0)*t)
                        W.append(w)
                        C.append(lin('#f3efe4')*(1-.05*rank))
                feathers(P, D, np.tile(n, (len(P), 1)), L, W, C, 'wax', .1, .22, 7, .1, two=True, ends=np.tile(lin('#e6c67a'), (len(P), 1)))
                with at(rot=(0, s*90, 0)):
                    lathe(rounded([(0, 0), (.02, 0), (.021, .006), (.015, .011), (.013, .016), (0, .018)], .002, 2), (-s*.0-.014 if s > 0 else .014, .006, .0), 'gold', 24)
                    ball(.0085, (-.014 if s > 0 else .014, .006, .018), 'gem#2f8ad0', seg=16, rows=8)


@asset('fantasy', 'crown-royal-jewelled', ARM+' grand-strategy 4x-strategy', 'king queen gold')
def _():
    g = 'gold'
    lathe(rounded([(.086, .012), (.097, .012), (.0965, .05), (.0885, .05), (.086, .012)], .001, 1), m=g, seg=36)
    for z in (.0145, .0475):
        torus(.0975, .0027, (0, 0, z), g, seg=34, seg2=7)
        for i in ring(48, .0995):
            dot(.0023, (0, 0, z+(.0055 if z < .03 else -.0055)), 'gloss#f6f0e2', sub=0)
    # ermine roll under the band
    torus(.0945, .0125, (0, 0, .0145), 'cloth~.2#e8e0d0', seg=26, seg2=10)
    fur_ring(.0945, .0125, .0145, .012, 620, arc_=(-45, 95), down=.9, lo='#d8cebc')
    for i in range(22):
        a, b = i*TAU/22, (.35, 1.0)[i % 2]
        r = .0945+.017*math.cos(b)
        tube([(r*math.cos(a), r*math.sin(a), .0145+.0145*math.sin(b)), ((r+.001)*math.cos(a), (r+.001)*math.sin(a), .0075+.0145*math.sin(b-.4))], [.0012, .0022, .0004], 'gloss#1c1a1a', 7, 3)
    gem = ('gem#c0142c', 'gem#1f4fc8', 'gem#128a4a')
    for k in range(8):
        a = math.degrees(k*TAU/8)
        with at(rot=(0, 0, a)):
            with at(0, -.0975, .031):  # set stones, table cut
                w, h = (.0105, .0085) if k % 2 else (.0085, .0095)
                loft([np.c_[q[:, 0], np.full(len(q), y), q[:, 1]] for q, y in ((rrect(w*2.5, h*2.4, .004, 3), 0), (rrect(w*2.5, h*2.4, .004, 3), -.002), (rrect(w*2.15, h*2.05, .0035, 3), -.0035))], g, soft=40)
                hull([(x*w*q, y, z*h*q) for q, y in ((1, -.0032), (.98, -.0052), (.6, -.0085)) for x, z in ((-1, -.55), (-1, .55), (-.55, 1), (.55, 1), (1, .55), (1, -.55), (.55, -1), (-.55, -1))], gem[k % 3 if k % 2 else (k//2) % 3])
                for x in sides():
                    for z in sides():
                        dot(.0016, (x*w*.92, -.0045, z*h*.92), g, sub=0)
            with at(rot=(0, 0, 22.5)):  # scrolls between them
                for s in sides():
                    t = np.linspace(0, 4.6, 16)
                    P = [(s*(.0085-(.0062-.0011*q)*math.cos(q)), z) for q, z in zip(t, .031+(.0062-.0011*t)*np.sin(t))]
                    tube([(x, -math.sqrt(.0978**2-x*x), z) for x, z in P], .001, g, 6, 0)
                dot(.0024, (0, -.0985, .031), 'gloss#f6f0e2')
            if k % 2 == 0:  # fleur-de-lis
                lily = [[(0, .066), (.009, .046), (.006, .024), (.004, .004), (-.004, .004), (-.006, .024), (-.009, .046)]]
                for s in sides():
                    lily.append([(s*u, v) for u, v in ((.004, .008), (.006, .024), (.015, .038), (.025, .037), (.028, .028), (.024, .022), (.0205, .027), (.016, .026), (.012, .016), (.009, .008))])
                for q in lily:
                    slab(spline(q, 3, True), .005, .002, (0, -.0925, .046), g, rot=(-7, 0, 0), n=2)
                slab(rrect(.026, .0055, .002, 2, 0, .0135), .0075, .002, (0, -.0925, .046), g, rot=(-7, 0, 0), n=2)
                ball(.0048, (0, -.0965, .046+.033), gem[(k//2+1) % 3], (1, .7, 1.5), seg=12, rows=8)
                dot(.0048, (0, -.0855+.0005, .046+.07), 'gloss#f6f0e2', sub=2)
            else:  # cross pattee
                for q in range(4):
                    with at(0, -.0918, .076, (-7, 0, 0)):
                        with at(rot=(0, q*90, 0)):
                            slab([(-.003, .002), (.003, .002), (.0095, .019), (-.0095, .019)], .005, .0018, m=g, n=2)
                tube([(0, -.093, .046), (0, -.0925, .058)], [.006, .004], g, 9, 0)
                ball(.0052, (0, -.0955, .0765), gem[(k//2) % 3], (1, .7, 1), seg=12, rows=8)
                for q in range(4):
                    b = math.radians(q*90)
                    dot(.0024, (.0125*math.cos(b), -.0945-.0015*math.sin(b), .0762+.0125*math.sin(b)), 'gloss#f6f0e2')
    # velvet cap, gathered in eight puffs
    def cap(u, v):
        b = v*math.pi/2
        puff = 1+.07*abs(math.cos(u*TAU*2+math.pi*0))**.6*math.sin(b*2)**.8 if 0 < v < 1 else 1
        r = .0865*math.cos(b)**.62*puff
        return r*math.sin(u*TAU), -r*math.cos(u*TAU), .042+.086*math.sin(b)**.9*(1+.0*u)+.003*math.sin(u*TAU*8)*math.sin(b*2)
    paint(sheet(cap, 48, 10, 'cloth~.25', .001), lambda V: mix('#4a0d22', '#8c1f3e', step(np.hypot(V[:, 0], V[:, 1])/.0865*.5+V[:, 2]/.128*.5, .55, 1.)))
    # arches with a pearl row, orb and cross
    for a in (0, 90):
        t = np.linspace(.12, math.pi-.12, 34)
        P = np.c_[.0905*np.cos(t)*(1+.06*np.sin(2*t)**2), np.zeros(34), .052+.092*np.sin(t)**.85-.012*np.exp(-((t-math.pi/2)/.3)**2)]
        with at(rot=(0, 0, a)):
            tube(P, .0052, g, 11, 0, flat=.5)
            for w in sides():
                tube(P+[0, w*.0042, .0016], .0013, g, 6, 0)
            for i in range(2, 32):
                if abs(i-16.5) > 2:
                    n = P[i]-[0, 0, .06]
                    n = n/np.linalg.norm(n)
                    dot(.0027 if i % 3 else .0036, tuple(P[i]+n*.0046), 'gloss#f6f0e2')
    turn([(0, .13), (.013, .13), (.011, .136), (.005, .138), (0, .139)], .001, m=g, seg=22)
    ball(.0125, (0, 0, .1495), g, seg=26, rows=14)
    torus(.0127, .0015, (0, 0, .1495), g, seg=26, seg2=6)
    torus(.0127, .0013, (0, 0, .1495), g, axis='x', seg=26, seg2=6)
    for q in range(4):
        with at(0, 0, .1735, (0, q*90, 0)):
            slab([(-.0022, .001), (.0022, .001), (.007, .0135), (-.007, .0135)], .005, .0016, m=g, n=2)
    ball(.004, (0, -.0025, .1735), 'gem#c0142c', (1, .8, 1), seg=12, rows=8)
    for q in (0, 1, 3):
        b = math.radians(q*90)
        dot(.0022, (.0145*math.sin(b), 0, .1735+.0145*math.cos(b)), 'gloss#f6f0e2')


@asset('fantasy', 'wizard-hat-starry', ARM+' virtual-pet', 'clothing magic head')
def _():
    c0, c1 = '#1d1f5e', '#3d43a8'
    # spine of the slouching cone
    C = spline([(0, 0, .035), (0, 0, .1), (-.004, 0, .17), (-.002, .004, .235), (.02, .004, .29), (.058, 0, .325), (.1, -.004, .328), (.128, -.006, .3)], 6)
    t = np.linspace(0, 1, len(C))
    def tint(V):
        return mix(c0, c1, .35+.5*waves(V+2, 9, 3)+.25*step(V[:, 2], .05, .33))
    T = np.gradient(C, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    def pt(u, v, out=0.):
        i = v*(len(C)-1)
        p = np.array([np.interp(i, np.arange(len(C)), C[:, k]) for k in range(3)])
        d = np.array([np.interp(i, np.arange(len(C)), T[:, k]) for k in range(3)])
        d /= np.linalg.norm(d)
        w = np.array([0, 1., 0])
        x = np.cross(w, d)
        x /= np.linalg.norm(x)
        y = np.cross(d, x)
        a = u*TAU
        r = float(np.interp(v, [0, .12, .3, .5, .68, .85, 1], [.1, .094, .078, .058, .038, .02, .003]))
        fold = .0
        for v0, k, ph in ((.3, .007, .4), (.42, .008, 2.1), (.54, .0085, .9), (.64, .007, 3.4), (.74, .005, 1.6)):
            fold += k*math.exp(-((v-v0-.025*math.sin(a+ph))/.026)**2)*(1+.55*math.cos(a*2+ph))
        r += fold+.002*math.sin(a*3+v*9)+out
        return p+r*(x*math.sin(a)-y*math.cos(a))
    paint(sheet(pt, 48, 66, 'cloth~.45', .002), tint)
    def brim(u, v, dz=0.):
        a = u*TAU
        r = .096+.134*v**.95+.004*math.sin(a*3+.8)*v
        z = .038-.022*math.sin(v*math.pi*.55)+.02*v**3+v*v*(.013*math.sin(a*2+.6)+.007*math.sin(a*5+1.7))
        return r*math.sin(a), -r*math.cos(a), max(z+dz, .002)
    paint(sheet(brim, 80, 12, 'cloth~.45', .0035), tint)
    tube([brim(u, 1) for u in np.arange(80)/80], .0032, 'gold#c89a3c', 7, 0, True)
    for v in (.93, .86):
        tube([np.array(brim(u, v))+[0, 0, .0022] for u in np.arange(80)/80], .0007, 'gold#c89a3c', 5, 0, True)
    # leather band and buckle
    bd = lambda u, v: pt(u, .02+.105*v, .0035)
    sheet(bd, 44, 3, 'leather~.45', .004)
    for v in (.12, .88):
        tube([on(bd, u, v, .0025)[0] for u in np.arange(60)/60], .0007, 'rope#d8c79a', 5, 0, True)
    p = pt(0, .075, .009)
    with at(*p, rot=(-9, 0, 0)):
        q = rrect(.052, .046, .006, 4)
        slab(q, .006, .002, m='gold', holes=[rrect(.034, .028, .004, 4)], n=2)
        rod((-.02, -.003, 0), (.018, -.0045, 0), .0022, 'gold', seg=10)
    # tucked in the band: a feather and a sprig
    P0 = pt(.21, .1, .008)
    f_ = np.array([.32, .12, 1.])
    feathers([P0], [f_], [(1, -.6, 0)], [.17], [.042], [lin('#e9e2d0')], 'wax', .05, .3, 10, .12, two=True, ends=[lin('#b8482a')])
    tube([P0, P0+f_*.05+[.004, -.002, 0], P0+f_*.11], [.0014, .0012, .0006], 'bone', 6, 3)
    # stars and a crescent, appliqued so that they follow the cloth
    def sew(poly, u0, v0, k, rot_=0., m='gold#e0ac3c'):
        q = np.asarray(poly)*k
        ca, sa = math.cos(rot_), math.sin(rot_)
        q = np.c_[q[:, 0]*ca-q[:, 1]*sa, q[:, 0]*sa+q[:, 1]*ca]
        r = float(np.interp(v0, [0, .12, .3, .5, .68, .85, 1], [.1, .094, .078, .058, .038, .02, .003]))
        L = float(np.linalg.norm(np.diff(C, axis=0), axis=1).sum())
        c = q.mean(0)
        rings = [np.array([pt(u0+x/(TAU*r), v0+z/L, o) for x, z in c+(q-c)*s]) for s, o in ((1, .0005), (1, .003), (.85, .0042), (.02, .0042))]
        loft(rings, m, soft=40)
    S5 = lambda: [(math.cos(a)*r, math.sin(a)*r) for i in range(10) for a, r in [(math.pi/2+i*math.pi/5, 1 if i % 2 == 0 else .43)]]
    for u, v, k in ((.93, .3, .021), (.8, .17, .013), (.08, .2, .015), (.86, .49, .013), (.03, .4, .012), (.7, .32, .018), (.18, .34, .016), (.33, .2, .02), (.5, .28, .018), (.62, .16, .013), (.42, .42, .014), (.95, .6, .009), (.75, .58, .01), (.25, .52, .011)):
        sew(S5(), u, v, k, rand(-.3, .3))
    for i in range(9):  # stars on the brim
        a, v = i*TAU/9+.3, (.45, .62, .52)[i % 3]
        c = np.array(brim(a/TAU, v))
        k = (.017, .011, .014)[i % 3]
        q = [np.array(brim((a+x*k/(.096+.134*v))/TAU, v+z*k/.134))+[0, 0, .0028] for x, z in S5()]
        m = np.mean(q, 0)
        loft([np.array(q)-[0, 0, .002], np.array(q), m+(np.array(q)-m)*.85+[0, 0, .001], m+(np.array(q)-m)*.02+[0, 0, .001]][::1], 'gold#e0ac3c', soft=40)
    # silver charm hanging from the tip
    e = C[-1]
    for i in range(3):
        torus(.0035, .0008, (e[0]+.001, e[1], e[2]-.006-i*.0055), 'silver', axis='x' if i % 2 else 'y', seg=12, seg2=5)
    slab(star(5, .013, .0055), .004, .0015, (e[0]+.001, e[1], e[2]-.031), 'silver', n=1)
    # patch with crude stitches
    sew(rounded([(-1, -.9), (.9, -1), (1, .8), (-.8, 1)], .2, 2, True), .33+.24, .4, .018, .2, 'cloth~.45#6a4a8a')


@asset('fantasy', 'rogue-hood-cloak', ARM+' stealth-action', 'clothing assassin cape')
def _():
    stand(1.3, .019)
    box(.34, .04, .035, (0, .01, 1.255), 'walnut', b=.012)
    c = ('#1c2824', '#3f544b')
    def folds(a, v, n=11):
        """Hanging cloth: folds deepen toward the hem and wander."""
        d = (1-v)**.8
        x = a*n+1.2*math.sin(a*2.3)+.8*math.sin(v*3+a)
        return d*(.55*math.cos(x)+.25*math.cos(x*2.1+1)+.2*math.cos(x*.5+2))
    def cl(u, v):
        a = math.radians(26+308*u)   # open at the front
        w = float(np.interp(v, [0, .3, .6, .82, .92, 1], [.3, .265, .235, .215, .165, .1]))
        d = float(np.interp(v, [0, .3, .6, .82, .92, 1], [.235, .2, .165, .13, .1, .08]))
        r = 1+.17*folds(a, v)
        z = .06+1.25*v+.012*math.sin(a*5)*(1-v)+(.05*max(0, -math.cos(a))*(v < .02))
        sh = .02*math.exp(-((v-.82)/.09)**2)*abs(math.sin(a))
        return (w+sh)*r*math.sin(a), -d*r*math.cos(a)+.01, z
    def tint(V):
        r = np.hypot(V[:, 0]/.3, V[:, 1]/.235)
        return mix(mix(*c, step(r, .65, 1.1)), '#15140f', .55*step(V[:, 2], .16, .05)+.12*(waves(V+4, 11, 4)+1))
    p = sheet(cl, 110, 24, 'cloth', .005)
    paint(p, tint)
    for u in (0, 1):  # embroidered front borders
        g = lambda t, v, u=u: cl(u+(.022*t if u == 0 else -.022*(1-t)), v)
        sheet(lambda t, v, g=g: tuple(on(g, t, .01+v*.93, .0045)[0]), 3, 34, 'cloth#6a5a2c', .002)
        for v in np.linspace(.03, .9, 22):
            p_, n, _r = on(g, .5, v, .0062)
            dot(.0045, tuple(p_), 'gold#a88838', (1, .6, 1.5), sub=1)
    tube([cl(u, 0) for u in np.linspace(0, 1, 110)], .0045, 'cloth#6a5a2c', 7, 0)
    # shoulder mantle, two leather tiers with stitched edges
    for i, (v0, v1, o, m) in enumerate(((.79, .955, .014, 'leather~.45#3a2a20'), (.87, .985, .024, 'leather~.45#4a3527'))):
        def mt(u, v, v0=v0, v1=v1, o=o):
            a = math.radians(30+300*u)
            vv = v0+(v1-v0)*v
            w = float(np.interp(vv, [.6, .82, .92, 1], [.235, .22, .172, .1]))+o
            d = float(np.interp(vv, [.6, .82, .92, 1], [.165, .135, .108, .08]))+o
            k = 1+.02*math.cos(a*9)*(1-v)
            return w*k*math.sin(a), -d*k*math.cos(a)+.01, .06+1.25*vv-(.018*abs(math.sin(a*4.5+i))*(1-v))+.012*(1-v)*0
        sheet(mt, 48, 5, m, .005)
        tube([mt(u, 0) for u in np.linspace(0, 1, 48)], .003, 'leather~.45#241911', 7, 0)
        stitches([on(mt, u, .1, .003)[0] for u in np.linspace(0.01, .99, 60)], .008, .0012, 'rope#a08a58')
    # hood: deep, peaked, with creases that run to the nape
    H = np.array([0, .03, 1.42])
    def hood(u, v, k=1.):
        """u sweeps the opening from one jaw over the crown to the other; v goes from the rim back."""
        a = math.radians(-128+256*u)
        rim = np.array([.098*math.sin(a), -.1-.028*math.cos(a)**3*(math.cos(a) > 0), .135*math.cos(a)+.012])
        peak = .025*max(0, math.cos(a))**6
        rim[2] += peak
        b = v*math.pi/2
        crease = 1+.045*math.sin(a*4+v*4)*math.sin(b*2)+.03*math.cos(a*9)*math.sin(b*2)
        back = .1+.045*max(0, math.cos(a))
        return H+np.array([rim[0]*(math.cos(b)**.75*(1-.0*v)+.12*math.sin(b*2))*crease*k, rim[1]*(1-v)**1.0+back*math.sin(b), rim[2]*(math.cos(b)**.7)*crease*k-.05*math.sin(b)**3])
    p = sheet(hood, 46, 16, 'cloth', .006)
    paint(p, lambda V: mix(mix(*c, .35+.5*step(V[:, 2], 1.3, 1.55)), '#0b100e', step(-V[:, 1], .02, -.04)*0+.2*(waves(V+4, 16, 4) > .5)))
    tube([hood(u, 0) for u in np.linspace(0, 1, 44)], .006, 'cloth#6a5a2c', 9, 0)
    tube([hood(u, .07) for u in np.linspace(0, 1, 44)], .0048, 'cloth#6a5a2c', 7, 0)
    # collar cloth that gathers the hood into the mantle
    def neck(u, v):
        a = math.radians(24+312*u)
        r = np.interp(v, [0, .5, 1], [.125, .09, .092])*(1+.05*math.cos(a*7+v*3))
        return r*math.sin(a), .022-r*.9*math.cos(a), 1.255+.1*v+.014*math.sin(a*5)
    paint(sheet(neck, 44, 6, 'cloth', .005), tint)
    # mask over a carved head form
    lathe(spline([(0, 1.29), (.03, 1.3), (.035, 1.34), (.055, 1.375), (.068, 1.43), (.062, 1.49), (.035, 1.525), (0, 1.535)], 4), (0, .01, 0), 'walnut', 24)
    def mask(u, v):
        a = math.radians(-105+210*u)
        r = .0735*(1-.0*v)
        return r*math.sin(a)*(1-.2*(1-v)), .006-(r+.014*math.exp(-(a/.35)**2)*v**.7)*math.cos(a)*(1-.16*(1-v)), 1.335+.09*v+.006*math.cos(a*3)*v
    sheet(mask, 34, 8, 'leather~.45#2a2320', .004)
    tube([mask(u, 1) for u in np.linspace(0, 1, 30)], .0025, 'leather~.45#1c1613', 7, 0)
    # clasp: two silver wolf-tooth plates and a chain, with an emerald
    for s in sides():
        with at(s*.052, -.106, 1.268, (-28, 0, s*20)):
            lathe(rounded([(0, 0), (.02, 0), (.021, .003), (.016, .006), (.013, .005), (0, .006)], .001, 2), m='silver', seg=24, rot=(90, 0, 0))
            ball(.0085, (0, -.006, 0), 'gem#128a4a', (1, .55, 1), seg=14, rows=8)
            for q in range(8):
                b = q*TAU/8
                dot(.0021, (.0178*math.cos(b), -.0045, .0178*math.sin(b)), 'silver')
    for d in (.0, .02):
        chain((-.046, -.122, 1.262-d*.5), (.046, -.122, 1.262-d*.5), .013, .0012, 'silver', sag=.016+d)
    # belt with pouches and a dagger showing in the opening
    q = [(x, y+.01, .8) for x, y in circ(.15, 40, ry=.115)]
    sheet(lambda u, v: (.15*math.sin(u*TAU), .01-.115*math.cos(u*TAU), .78+.04*v), 44, 2, 'leather~.45#4a3020', .005)
    buckle(.05, .052, (0, -.111, .8), 'silver', r=.0036)
    with at(.062, -.108, .765, (0, 14, 24)):
        slab(rounded([(-.014, .0), (.014, .0), (.011, -.15), (0, -.175), (-.011, -.15)], .004, 2, True), .014, .005, m='leather~.45#241911', n=2)
        slab(rounded([(-.012, -.13), (.012, -.13), (.01, -.155), (0, -.178), (-.01, -.155)], .003, 2, True), .017, .005, m='silver', n=2)
        tube([(-.034, 0, .012), (-.015, 0, .008), (.015, 0, .008), (.034, 0, .012)], [.006, .005, .005, .006], 'silver', 10, 4)
        grip(.0085, .075, (0, 0, .012), 'leather~.45#5a3a24', 9)
        dot(.0125, (0, 0, .097), 'silver', (1, .7, 1), 2)
    with at(-.07, -.106, .735, (0, 0, -26)):
        rbox(.07, .035, .065, (0, 0, 0), 'leather~.45#5a3a24', .01, .012)
        slab(rounded([(-.037, .07), (.037, .07), (.034, .035), (0, .02), (-.034, .035)], .008, 2, True), .006, .002, (0, -.0195, 0), 'leather~.45#3a2415', n=2)
        dot(.005, (0, -.0235, .034), 'silver', (1, .6, 1), 2)


@asset('fantasy', 'quiver-arrows-full', ARM+' stealth-action', 'archer ammunition bow')
def _():
    lk = 'leather~.45#3a2415'
    with at(0, 0, .012, (0, 9, 0)):
        R = lambda z: .052+.026*(z/.5)**.8
        def bod(u, v):
            z = .5*v
            r = R(z)*(1+.012*math.sin(u*TAU*2+z*8)+.008*math.sin(u*TAU*5+z*23))
            return r*math.sin(u*TAU), -r*math.cos(u*TAU)*.9, z
        paint(sheet(bod, 48, 18, 'leather~.45', .005), lambda V: mix('#7d4f2c', '#432716', .45*step(V[:, 2], .1, .0)+.35*step(np.abs(waves(V+6, 15, 4)), .35, 1.)))
        lathe([(0, -.004), (.05, -.004), (.054, .006), (.05, .012), (0, .012)], m=lk, seg=22)
        lathe([(0, .3), (.07, .3)], m='black', seg=20)
        for z, h in ((.012, .04), (.215, .05), (.445, .05)):  # tooled bands
            g = lambda u, v, z=z, h=h: ((R(z+h*v)+.0055)*math.sin(u*TAU), -(R(z+h*v)+.0055)*math.cos(u*TAU)*.9, z+h*v)
            sheet(g, 44, 2, lk, .004)
            for v in (0, 1):
                tube([on(g, u, v)[0] for u in np.arange(44)/44], .0028, lk, 7, 0, True)
                tube([on(g, u, .14+.72*v, .0022)[0] for u in np.arange(44)/44], .0008, 'rope#c8a868', 5, 0, True)
            n = 10
            for i in range(n):  # diamonds and studs
                p, nn, r = on(g, i/n, .5, .002)
                with at(*p, rot=(0, 0, r[2])):
                    slab([(0, -h*.28), (.0095, 0), (0, h*.28), (-.0095, 0)], .003, .001, m='brass', n=1)
                p = on(g, (i+.5)/n, .5, .002)[0]
                dot(.0032, tuple(p), 'brass')
        zz = np.linspace(.07, .43, 15)
        tube([on(bod, .75+(.018 if i % 2 else -.018), z/.5, .003)[0] for i, z in enumerate(zz)], .0018, 'rope#c8a868', 6, 0)
        tube([on(bod, .75+(-.018 if i % 2 else .018), z/.5, .003)[0] for i, z in enumerate(zz)], .0018, 'rope#c8a868', 6, 0)
        # embossed leaf on the front
        for k, (a, l) in enumerate(((0, .075), (38, .06), (-38, .06), (72, .045), (-72, .045))):
            q = np.array(spline([(0, 0), (.011, l*.45), (0, l), (-.011, l*.45)], 4, True))
            ca, sa = math.cos(math.radians(a)), math.sin(math.radians(a))
            q = np.c_[q[:, 0]*ca+q[:, 1]*sa, -q[:, 0]*sa+q[:, 1]*ca]
            f = lambda V: np.array([on(bod, x/(TAU*.066), z/.5, -y)[0] for x, y, z in V])
            bend(slab(q+[0, .315], .005, .002, (0, -.0015, 0), 'leather~.45#a87440', n=2), f)
        tube([on(bod, .0, z/.5, .0025)[0] for z in np.linspace(.275, .33, 6)], .0026, 'leather~.45#a87440', 7, 0)
        # fur collar
        g_ = [((R(.5)+.003)*math.cos(a), (R(.5)+.003)*math.sin(a)*.9, .503) for a in np.arange(30)*TAU/30]
        torus(R(.5)+.003, .01, (0, 0, .503), 'leather~.45#6a5236', seg=30, seg2=8)
        fur_ring(R(.5)+.003, .01, .503, .026, 420, sy=.95, arc_=(-60, 200), down=.8, lo='#6f5a3c', hi='#cbb48c')
        # shoulder strap with buckle and rings
        for z in (.06, .47):
            torus(.011, .0022, (R(z)+.012, 0, z), 'brass', axis='y', seg=18, seg2=7)
        q = spline([(.092, 0, .472), (.15, .0, .44), (.19, .01, .34), (.19, .01, .2), (.15, 0, .09), (.07, 0, .056)], 8)
        P = np.array(q)
        T = np.gradient(P, axis=0)
        T /= np.linalg.norm(T, axis=1)[:, None]
        N = np.cross(T, (0, 1, 0))
        sheet(lambda u, v: tuple(P[int(round(v*(len(P)-1)))]+np.array([0, (u-.5)*.032, 0])), 3, len(P)-1, lk, .004)
        for w in (-.0125, .0125):
            stitches(P-N*-.0028+[0, w, 0], .006, .0009, 'rope#c8a868')
        with at(*P[14], rot=(0, 0, 90)):
            buckle(.042, .03, (0, -.004, 0), r=.0028)
        # arrows: shafts, bindings, vanes and nocks
        for i in range(10):
            a, r = i*2.4, .05*math.sqrt((i+.5)/10)
            x, y = r*math.cos(a), r*math.sin(a)*.9
            z = rand(.68, .77)
            tl, ax = math.degrees(math.hypot(x, y)*.9), math.atan2(y, x)
            top = np.array([x*1.45, y*1.45, z])
            low = np.array([x*.8, y*.8, .3])
            d = top-low
            L = np.linalg.norm(d)
            with at(*low, rot=(-math.degrees(math.asin(d[1]/L)), math.degrees(math.atan2(d[0], d[2])), 0)):
                rod((0, 0, 0), (0, 0, L), .0034, 'wood#cda46c', seg=9)
                lathe([(.0036, 0), (.0042, .003), (.0042, .009), (.0034, .013), (0, .013)], (0, 0, L-.003), 'ceramic', 10)
                box(.0016, .01, .007, (0, 0, L+.006), 'black', b=0)
                for zz_ in (L-.108, L-.022):
                    lathe([(.0036, 0), (.0041, .0008), (.0041, .0062), (.0036, .007)], (0, 0, zz_), 'cloth#c8a868', 9)
                cc = ('#b8302a', '#e8e0cc', '#2f4f8a')[i % 3]
                P_, D_, N_, C_ = [], [], [], []
                for k in range(3):
                    b = k*TAU/3+i
                    o = np.array([math.cos(b), math.sin(b), 0])
                    n_ = np.array([-math.sin(b), math.cos(b), 0])
                    cq = lin('#e8c23a') if k == 0 else lin(cc)
                    v = [(.0032, 0), (.0135, .018), (.0165, .045), (.0155, .066), (.0032, .076)]
                    pts = [o*a_+np.array([0, 0, L-.1+b_])+n_*.0012*math.sin(b_*70) for a_, b_ in v]
                    base = [o*.0032+np.array([0, 0, L-.1+b_]) for a_, b_ in v]
                    V, F = [], []
                    for h in (1, -1):
                        n0 = len(V)
                        V += [q_+n_*h*.0004 for q_ in pts]+[q_+n_*h*.0004 for q_ in base]
                        for j in range(4):
                            f1 = [(n0+j, n0+j+1, n0+5+j+1), (n0+j, n0+5+j+1, n0+5+j)]
                            F += f1 if h > 0 else [t_[::-1] for t_ in f1]
                    V = np.array(V)
                    if np.cross(V[F[0][1]]-V[F[0][0]], V[F[0][2]]-V[F[0][0]]) @ n_ < 0:
                        F = [f_[::-1] for f_ in F]
                    shade = np.array([1, .72, 1, .75, 1]*4)[:len(V), None]
                    emit(V, F, 'cloth~.4#ffffff', soft=60, tint=np.clip(cq*shade, 0, 1))
