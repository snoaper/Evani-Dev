"""Batch 10: pickups and people."""
from parts10 import *  # noqa: F401,F403


# ---- pickups
PU = '3d-platformer endless-runner party-minigames'


@asset('play', 'magnet-horseshoe-pickup', PU+' idle-and-incremental', 'power up attract coins')
def _():
    pad(.24, glow='#5ad0ff')
    with node('magnet', 0, 0, .33):
        Ro, Ri = .19, .092
        o = [(Ro*math.cos(t), Ro*math.sin(t)) for t in np.linspace(math.pi, TAU, 40)]
        q = [(Ri*math.cos(t), Ri*math.sin(t)) for t in np.linspace(TAU, math.pi, 32)]
        extr([(-Ro, .12)]+o+[(Ro, .12), (Ri, .12)]+q+[(-Ri, .12)], .105, m='enamel#c81e24', b=.014, soft=40)
        # raised rib and bolts along the bend, front and back
        for s in sides():
            y = s*.0535
            tube([((Ro+Ri)/2*math.cos(t), y, (Ro+Ri)/2*math.sin(t)) for t in np.linspace(math.pi*1.03, TAU*.985, 30)], .008, 'enamel#8e1418', 10, 0, flat=1.8)
            for t in (1.12, 1.5, 1.88):
                with aim(((Ro+Ri)/2*math.cos(t*math.pi), y+s*.004, (Ro+Ri)/2*math.sin(t*math.pi)), (0, s, 0)):
                    lathe([(0, 0), (.021, 0), (.021, .006), (.017, .009), (0, .009)], m='steel', seg=28)
                    extr(circ(.0115, 6), .008, (0, 0, .012), 'chrome', 'xy', b=.0015)
        for s in sides():
            x = s*(Ro+Ri)/2
            loft([[(x+a*w, b*d, z) for a, b in rrect(2, 2, .22, 4)] for z, w, d in ((.1, .0515, .055), (.108, .0535, .057), (.116, .0535, .057), (.12, .051, .0545), (.2, .051, .0545), (.209, .047, .0505))], 'chrome', soft=35)
            for k in range(3):
                for y in sides():
                    box(.06, .003, .004, (x, y*.0545, .137+.02*k), 'black', b=0)
            with at(x, -.0555, .165):
                text('N' if s < 0 else 'S', .034, (0, -.001, -.012), 'enamel#c81e24', t=.003)
            torus(.03, .0035, (x, 0, .211), 'glow#5ad0ff*2', seg=28, seg2=6)
            # field arcs
            for k in range(4):
                t = np.linspace(0, 1, 26)
                a = k*TAU/4+.5
                r = .018+.02*np.sin(t*math.pi)
                jag = np.interp(t*9 % 1, [0, .5, 1], [-1, 1, -1])*.008*np.sin(t*math.pi)
                tube(np.c_[x+r*np.cos(a+t*2.2)+jag, r*np.sin(a+t*2.2)*1.2, .212+.15*t+.02*(k % 2)*t], np.linspace(.0035, .0008, 26), 'glow#5ad0ff*2', 6, 0)
        for k in range(3):       # field line between the poles
            h = .11+.055*k
            tube([((Ro+Ri)/2*math.cos(t), .0, .23+h*math.sin(t)) for t in np.linspace(.12, math.pi-.12, 34)], [.0008, .003, .0012, .0035, .0012, .003, .0008], 'glow#8ae4ff*1.7', 6, 0)
        for x, y, z, r in ((0, -.02, .37, .03), (-.09, .03, .3, .024), (.1, -.03, .285, .024)):    # coins on their way in
            with at(x, y, z, (72, rand(-30, 30), 0)):
                lathe([(0, -.0025), (r*.82, -.0025), (r*.86, -.004), (r, -.004), (r, .004), (r*.86, .004), (r*.82, .0025), (0, .0025)], m='gold', seg=64, flute=(32, .02))
                extr(star(5, r*.5, r*.21), .009, m='gold', plane='xy', b=.0008)


@asset('play', 'bomb-round-fuse', PU+' action-roguelite', 'explosive cartoon weapon')
def _():
    k = 'iron#2a2c34'
    n = 72
    t = np.linspace(-math.pi/2, math.pi/2-.32, 34)
    r = .2*np.cos(t)
    z = .2+.2*np.sin(t)
    lathe([(0, 0)]+[(a, b) for a, b in zip(r[1:], z[1:])]+[(0, z[-1])], m=k, seg=n, soft=70)
    # casting seam, riveted belts
    torus(.2, .0032, (0, 0, .2), k, seg=n, seg2=8)
    for rot in ((90, 0, 45), (90, 0, -45)):
        with at(0, 0, .2, rot):
            lathe([(.1985, -.017), (.204, -.015), (.2045, 0), (.204, .015), (.1985, .017)], m='steel#6a6e78', seg=n)
            for i in range(20):
                a = i*TAU/20+.157
                if math.sin(a) < .93:
                    rivet((.2045*math.cos(a), .2045*math.sin(a), 0), (math.cos(a), math.sin(a), 0), .0062, 'brass')
    lathe([(.062, .374), (.074, .374), (.078, .38), (.078, .392), (.07, .398), (.066, .43), (.071, .436), (.071, .45), (.064, .455), (.03, .455), (.026, .444), (0, .442)], m='brass', seg=44)
    for i in range(6):
        bolt(polar(.0715, i*TAU/6, .398), (0, 0, 1), .0065, 'steel', washer=False)
    P = path([(0, 0, .44), (.008, 0, .49), (.045, .01, .54), (.1, .012, .55), (.14, -.004, .592)], 40)
    twist(P[::4], .0115, 'rope#c8b088', turns=11)
    # ember and flame
    e = P[-1]
    ball(.0165, e, 'glow#ff6a18*2', s=(1, 1, 1.15), seg=14, rows=10)
    with at(e[0], e[1], e[2]-.005):
        fire(.13, .03, n=6, seed=4)
    for i in range(14):
        a = i*2.4
        d = unit((math.cos(a), math.sin(a)*.6, .35+.8*math.sin(i*1.7)))
        l = rand(.05, .1)
        tube([e+d*.028, e+d*(.028+l*.6), e+d*(.028+l)], [.0012, .003, .0004], 'glow#ffd860*2.2', 5, 0)
        if i % 3 == 0:
            extr(star(4, .011, .003), .003, tuple(e+d*(l+.045)), 'glow#fff0b0*2', b=0)
    # painted skull on the front, following the curve
    def on(x, z_, o=.0035):
        rr = math.sqrt(max(0, .2**2-(z_-.2)**2-x*x))
        return A((x, -rr-o, z_))

    def patch(pts, m, o):
        q = A(spline(pts, 4, True))
        c = q.mean(0)
        R = [np.array([on(*(c+(p-c)*f), o) for p in q]) for f in (1, .72, .42, .12)]
        V = np.vstack(R+[[on(*c, o)]])
        n_ = len(q)
        F = []
        for i in range(3):
            for j in range(n_):
                a_, b_ = i*n_+j, i*n_+(j+1) % n_
                F += [(a_, b_, b_+n_), (a_, b_+n_, a_+n_)]
        F += [(3*n_+j, 3*n_+(j+1) % n_, 4*n_) for j in range(n_)]
        F = A(F)
        c_ = np.cross(V[F[0][1]]-V[F[0][0]], V[F[0][2]]-V[F[0][0]])
        emit(V, F if c_[1] < 0 else F[:, ::-1], m, soft=70)
    w = 'gloss#f2ecdc'
    patch([(-.062, .235), (-.05, .285), (0, .305), (.05, .285), (.062, .235), (.05, .205), (.032, .195), (.03, .172), (-.03, .172), (-.032, .195), (-.05, .205)], w, .003)
    for s in sides():
        patch([(s*.026-.017, .235), (s*.026, .252), (s*.026+.017, .237), (s*.026+.004, .217), (s*.026-.013, .22)], 'black', .0055)
        patch([(s*-.075, .152), (s*-.06, .166), (s*.0, .135), (s*.062, .108), (s*.077, .096), (s*.066, .084), (0, .115), (s*-.068, .14)], w, .003 if s > 0 else .0042)
    patch([(-.007, .2), (0, .216), (.007, .2)], 'black', .0055)
    for x in (-.018, -.006, .006, .018):
        patch([(x-.0013, .174), (x-.0013, .188), (x+.0013, .188), (x+.0013, .174)], 'black', .0055)
    lathe([(0, 0), (.09, 0), (.095, .006), (.09, .016), (.075, .02), (0, .02)], (0, 0, -.004), 'rubber', 40)


@asset('play', 'shield-bubble-pickup', PU+' twin-stick-shooter', 'power up protection sphere')
def _():
    pad(.25, glow='#3ac8ff')
    for i in range(3):       # emitter prongs
        with at(rot=(0, 0, 120*i+30)):
            sweep(path([(.17, 0, .045), (.235, 0, .08), (.262, 0, .15), (.245, 0, .21)], 14), lambda t, a: .017-.008*t, 'gunmetal', 14, up=(0, 1, 0), flat=1.5)
            with aim((.243, 0, .212), (-.6, 0, .4)):
                lathe([(0, 0), (.015, 0), (.015, .008), (.009, .014), (0, .014)], m='chrome', seg=22); ball(.008, (0, 0, .014), 'glow#5ad8ff*2.2', seg=14, rows=8)
    with node('shield', 0, 0, .45):
        o = spline([(0, .175), (.045, .158), (.1, .158), (.145, .165), (.15, .06), (.135, -.04), (.085, -.125), (0, -.185), (-.085, -.125), (-.135, -.04), (-.15, .06), (-.145, .165), (-.1, .158), (-.045, .158)], 4, True)

        def dome(k0, k1, y0, y1, m, back=False):
            """Shield skin between two insets of the outline, bulging forward."""
            R = []
            for t in np.linspace(0, 1, 6):
                k = k0+(k1-k0)*t
                q = o*k
                y = -(y0+(y1-y0)*math.sin(t*math.pi/2))
                R.append(np.c_[q[:, 0], np.full(len(q), y)+q[:, 0]**2*1.5, q[:, 1]])
            loft(R, m, soft=55)
        loft([np.c_[o[:, 0]*k, y+o[:, 0]**2*1.5, o[:, 1]*k] for k, y in ((.94, .02), (1, .012), (1.0, -.01), (.975, -.02), (.9, -.024), (.88, -.014))], 'chrome', soft=35)
        dome(.885, .02, .012, .036, 'enamel#1f62b8')
        # inlaid gold line, winged cross and gem
        q = o*.76
        tube(np.c_[q[:, 0], -.0265+q[:, 0]**2*1.5, q[:, 1]], .003, 'gold', 8, 0, True)
        c = [(-.024, -.098), (0, -.11), (.024, -.098), (.02, -.012), (.085, -.016), (.094, .008), (.085, .032), (.02, .028), (.024, .098), (0, .108), (-.024, .098), (-.02, .028), (-.085, .032), (-.094, .008), (-.085, -.016), (-.02, -.012)]
        extr(c, .022, (0, -.036, 0), 'gloss#f2f6fc', b=.004)
        lathe([(0, 0), (.025, 0), (.025, .006), (.02, .01), (.016, .008), (0, .008)], (0, -.046, .008), 'gold', 32, rot=(90, 0, 0))
        ball(.0155, (0, -.055, .008), 'glow#5ad8ff*1.6', s=(1, .6, 1), seg=20, rows=12)
        for i in range(0, len(o), 4):
            p = o[i]*.945
            rivet((p[0], -.0225+p[0]**2*1.5, p[1]), (0, -1, 0), .0055, 'gold')
        for s in sides():        # grip on the back
            tube([(s*.05, .015, .06), (s*.05, .045, .04), (s*.05, .045, -.04), (s*.05, .015, -.06)], .006, 'leather#4a3020', 9, 4)
        # bubble with hexagonal energy cells
        ball(.292, m='glass#9adcff', seg=52, rows=34)
        phi = (1+5**.5)/2
        P = [unit(p) for p in [(0, s*1, t*phi) for s in sides() for t in sides()]+[(s*1, t*phi, 0) for s in sides() for t in sides()]+[(t*phi, 0, s*1) for s in sides() for t in sides()]]
        cells = list(P)
        for i in range(12):
            for j in range(i+1, 12):
                if P[i] @ P[j] > .4:
                    cells += [unit(P[i]*2+P[j]), unit(P[i]+P[j]*2)]
        for i, d in enumerate(cells):
            with aim(d*.2915, d):
                n = 5 if i < 12 else 6
                e = circ(.05 if n == 6 else .042, n)
                tube([(*p, -.0044) for p in e], .0013, 'glow#5ad8ff*1.5', 5, 0, True)
                if i % 7 == 3:
                    emit([(x, y, -.004) for x, y in e*.9], [(0, a, a+1) for a in range(1, n-1)], 'glow#2a9ae0*.7')


@asset('play', 'clock-bonus-time', PU+' match-3', 'power up alarm timer')
def _():
    r, g = 'enamel#d8382a', 'gold'
    with at(0, 0, .3):
        with aim((0, 0, 0), (0, -1, 0)):
            lathe([(0, -.075), (.13, -.075), (.172, -.066), (.196, -.042), (.204, -.01), (.204, .02), (.197, .045), (.188, .052), (.17, .052), (.166, .04), (0, .04)], m=r, seg=72, soft=45)
            lathe([(.166, .05), (.192, .05), (.196, .056), (.194, .064), (.184, .069), (.174, .067), (.166, .056)], m=g, seg=72)
            lathe([(0, .041), (.166, .041), (.166, .043), (0, .043)], m='ceramic#fbf7ea', seg=56)
            lathe([(.12, .0435), (.121, .0445), (.123, .0445), (.124, .0435)], m='paint#c8342a', seg=56)
            lathe([(.166, .06), (.12, .066), (.06, .07), (0, .071)], m='glass', seg=48)
            for i in range(60):
                a = i*TAU/60
                mark(.0035 if i % 5 else .006, .009 if i % 5 else .016, .15*math.sin(a), .15*math.cos(a), .0438, 'black', -math.degrees(a))
            lathe([(0, -.0755), (.05, -.0755), (.05, -.082), (.045, -.085), (0, -.085)], m='steel', seg=32)
        for i in range(12):
            a = (i+1)*TAU/12
            text(str(i+1), .03 if i != 11 else .032, (.102*math.sin(a), -.0445, .102*math.cos(a)-.011), 'black', t=.0012)
        for s in sides():        # keys and grille at the back
            with aim((s*.03, .087, .0), (0, 1, 0)):
                rod((0, 0, -.01), (0, 0, .02), .004, g); extr(rrect(.03, .014, .006, 4), .005, (0, 0, .024), g, 'xy', b=.001)
        with node('hands', 0, -.049, 0):
            with at(rot=(0, 52, 0)):
                extr([(-.005, -.025), (.005, -.025), (.0055, .06), (.011, .068), (0, .088), (-.011, .068), (-.0055, .06)], .003, m='black', b=.0008)
            with at(0, -.004, 0, (0, 0, 0)):
                extr([(-.004, -.03), (.004, -.03), (.0045, .1), (.009, .107), (0, .132), (-.009, .107), (-.0045, .1)], .003, m='black', b=.0008)
            with at(0, -.0075, 0, (0, 215, 0)):
                extr([(-.0015, -.035), (.0015, -.035), (.001, .13), (-.001, .13)], .002, m='paint#d8382a', b=0)
            lathe([(0, -.003), (.011, -.003), (.011, .009), (.007, .012), (0, .012)], m=g, seg=24, rot=(90, 0, 0))
        for s in sides():
            with at(s*.118, 0, .172, (0, s*34, 0)):
                rod((0, 0, -.02), (0, 0, .05), .006, 'steel')
                lathe([(.076, .02), (.078, .024), (.074, .042), (.06, .066), (.036, .082), (.012, .088), (0, .089), (0, .085), (.034, .078), (.057, .062), (.07, .04), (.073, .02)], m=g, seg=44)
                lathe([(0, .086), (.009, .088), (.009, .094), (.0125, .1), (.009, .11), (0, .113)], m=g, seg=20)
            with at(s*.118, .0, -.158, (0, s*-32, 0)):
                lathe([(0, .02), (.02, .015), (.024, .0), (.016, -.012), (.012, -.05), (.017, -.075), (.0245, -.1), (.022, -.12), (0, -.13)], m=g, seg=26)
        tube([(0, 0, .19), (0, 0, .245)], .006, 'steel', 10, 0)
        for s in sides():
            lathe([(0, 0), (.02, 0), (.021, .005), (.021, .026), (.018, .03), (0, .03)], (0, 0, .262), 'steel', 26, rot=(0, 90*s, 0))
        tube([(-.082, 0, .272), (-.078, 0, .325), (-.04, 0, .358), (0, 0, .366), (.04, 0, .358), (.078, 0, .325), (.082, 0, .272)], .0088, g, 14, 6)
        for s in sides():        # ringing strokes
            for k in range(3):
                b = math.radians(18+22*k)
                q = A((s*.205, 0, .255))
                d = A((s*math.cos(b), 0, math.sin(b)))
                tube([q+d*.045, q+d*(.075+.012*(k == 1))], [.0055, .003], 'glow#ffe070*1.8', 8, 0)
        with node('bonus', .285, 0, .05):
            c = [(-.017, -.052), (.017, -.052), (.017, -.017), (.052, -.017), (.052, .017), (.017, .017), (.017, .052), (-.017, .052), (-.017, .017), (-.052, .017), (-.052, -.017), (-.017, -.017)]
            extr(c, .034, m='gloss#3aa838', b=.006); extr(A(c)*.72, .04, m='glow#9aff6a*1.5', b=.002)


@asset('play', 'map-pin-marker', PU+' open-world-adventure city-builder', 'location waypoint ui')
def _():
    r = 'enamel#d62c24'
    # terrain tile the pin stands in
    q = sheet(lambda u, v: ((.3*v+.0)*math.cos(u*TAU), .3*v*math.sin(u*TAU), .03+(.014*math.sin(3*v*math.cos(u*TAU)*2.2+1)+.012*math.cos(5*v*math.sin(u*TAU)+.6))*(1-v**4)), 72, 18, 'plaster', 0, soft=70)

    def col(p):
        x, y = p[:, 0], p[:, 1]
        d = np.abs(y-.09*np.sin(x*9+.5)+.06)
        road = np.abs(x*.6+y*.8-.05+.04*np.sin(y*14))
        c = ramp(.5+.5*waves(p, 9, 3), '#7ea85a', '#a8c878')
        c = np.where((road < .014)[:, None], lin('#efe6cc'), c)
        c = np.where((d < .032)[:, None], lin('#5aa8d8'), c)
        return c
    from forge import refine
    refine(q, .012, 9000)
    paint(q, col)
    lathe([(0, 0), (.3, 0), (.306, .006), (.306, .026), (.3, .032), (.292, .03)], m='walnut', seg=64)
    for x, y, s in ((-.17, .13, 1), (-.21, .06, .8), (-.12, .19, .85), (.19, -.14, .9), (.14, -.19, .7)):
        with at(x, y, .03, s=s):
            cyl(.006, .03, m='bark', seg=8)
            for k in range(3):
                lathe([(0, .05), (.022-.005*k, .0), (.015-.004*k, -.004), (0, 0)], (0, 0, .025+.02*k), 'leaf#3f7a3a', 14, flute=(7, .1))
    for x, y, c in ((.18, .1, '#e8dcc8'), (.22, .04, '#d8c4a8')):
        with at(x, y, .03, (0, 0, 20)):
            box(.04, .034, .026, m='plaster'+c, b=.001); extr([(-.024, 0), (.024, 0), (0, .02)], .042, (0, 0, .026), 'plaster#a8482e', b=.001)
    for R, w in ((.075, .005), (.115, .0035)):
        torus(R, w, (0, 0, .056), 'glow#ff6a4a*1.6', seg=52, seg2=7)
    with node('pin', 0, 0, .045):
        lathe([(0, 0), (.006, .008), (.02, .05), (.052, .14), (.1, .235), (.148, .325), (.166, .4), (.162, .455), (.138, .51), (.095, .55), (.045, .57), (0, .574)], m=r, seg=72, sm=3, soft=75)
        for s in sides():
            with aim((0, s*.128, .405), (0, s, 0)):
                lathe([(.105, -.03), (.108, .02), (.104, .032), (.094, .036), (.086, .032), (.084, .022), (.084, -.02)], m='chrome', seg=52)
                lathe([(0, .02), (.085, .02), (.085, .024), (.07, .029), (0, .034)], m='ceramic#faf6ee', seg=44)
                with at(0, 0, .035, (-90, 0, 0)):
                    extr(star(5, .052, .0225), .012, m=r, b=.002)
        lathe([(.0195, .046), (.026, .046), (.028, .052), (.0265, .058), (.0225, .06)], m='chrome', seg=32)


@asset('play', 'arrow-pointer-3d', PU, 'direction waypoint guide ui')
def _():
    pad(.22, glow='#4affa8')
    with node('arrow', 0, 0, .52):
        o = A([(0, -.32), (.25, -.05), (.215, -.018), (.105, -.075), (.105, .22), (.07, .255), (-.07, .255), (-.105, .22), (-.105, -.075), (-.215, -.018), (-.25, -.05)])
        extr(o, .11, m='enamel#1f8a56', b=.014)
        for s in sides():
            with at(rot=(0, 0, 0 if s < 0 else 180)):
                i_ = A([(0, -.262), (.185, -.056), (.083, -.112), (.083, .2), (.06, .228), (-.06, .228), (-.083, .2), (-.083, -.112), (-.185, -.056)])
                extr(i_, .014, (0, -.056, 0), 'steel#aab4b0', b=.004)
                j_ = A([(0, -.235), (.14, -.082), (.062, -.13), (.062, .185), (.045, .205), (-.045, .205), (-.062, .185), (-.062, -.13), (-.14, -.082)])
                extr(j_, .006, (0, -.064, 0), 'black', b=.001)
                for k in range(4):       # running chevrons, brighter toward the tip
                    z = .135-.085*k
                    w = .052 if k < 3 else .078
                    extr([(0, z-.042), (w, z), (w, z+.024), (0, z-.016), (-w, z+.024), (-w, z)], .006, (0, -.0675, 0), 'glow#5affb0*%.1f' % (.7+.5*k), b=0)
                for x, z in ((.225, -.045), (-.225, -.045), (.094, .215), (-.094, .215)):
                    screw((x*.985, -.0555, z*.985), r=.0075, m='steel')
        for s in sides():        # side vents and light strips
            box(.004, .05, .2, (s*.105, 0, -.02), 'glow#5affb0*1.6', b=0)
            for k in range(4):
                box(.008, .066, .012, (s*.106, 0, .0+.045*k), 'steel#aab4b0', b=.002)
        with at(0, 0, .262):
            lathe([(0, 0), (.04, 0), (.044, .006), (.036, .016), (0, .018)], m='steel', seg=30); torus(.026, .005, (0, 0, .036), 'steel', axis='y', seg=26, seg2=8)
    tube([(.0, 0, .05), (0, 0, .175)], [.012, .001], 'glow#5affb0*1', 12, 0)


@asset('scifi', 'battery-energy-pickup', PU+' arena-fps', 'power up charge cell')
def _():
    pad(.18, glow='#3af08a', seg=6)
    with node('battery', 0, 0, .062):
        g, k = 'gunmetal', 'chrome'
        lathe([(0, 0), (.085, 0), (.1, .008), (.105, .016), (.105, .036), (.1, .042), (.094, .046), (.094, .05), (0, .05)], m=k, seg=60)
        lathe([(0, .31), (.094, .31), (.094, .314), (.1, .318), (.105, .324), (.105, .344), (.1, .352), (.08, .358), (.056, .359), (.052, .366), (.05, .39), (.044, .396), (0, .396)], m=k, seg=60)
        lathe([(.02, .3965), (.03, .3965), (.03, .399), (.02, .399)], m='black', seg=32)
        # inner glass cell with coloured charge stages and a plasma core
        lathe([(.088, .05), (.09, .055), (.09, .305), (.088, .31)], m='glass', seg=52)
        for i, c in enumerate(('#ff4a30', '#ffb428', '#a8f038', '#30f088')):
            z = .058+.061*i
            lathe([(0, z), (.066, z), (.074, z+.006), (.074, z+.044), (.066, z+.05), (0, z+.05)], m='glow'+c+'*1.35', seg=44)
            lathe([(.05, z+.05), (.083, z+.05), (.085, z+.052), (.085, z+.059), (.083, z+.061), (.05, z+.061)], m=g, seg=48) if i < 3 else None
        for i in range(4):
            a = i*TAU/4+TAU/8
            with at(rot=(0, 0, math.degrees(a))):
                loft([[(.098+x*.0085, y*w, z) for x, y in rrect(2, 2, .5, 3)] for z, w in ((.03, .02), (.055, .02), (.075, .011), (.285, .011), (.305, .02), (.33, .02))], g, soft=40)
                for z in (.043, .317):
                    bolt((.1065, 0, z), (1, 0, 0), .0065, 'steel', washer=False)
                for j in range(5):
                    box(.003, .012, .006, (.107, 0, .1+.036*j), 'black', b=0)
        with at(0, -.1, .18):        # badge
            extr(circ(.052, 6, start=30), .012, (0, .0, 0), g, b=.003)
            extr(circ(.043, 6, start=30), .003, (0, -.0065, 0), 'black', b=0)
            extr([(.012, .036), (-.022, -.004), (-.003, -.004), (-.011, -.036), (.022, .006), (.004, .006)], .006, (0, -.0095, 0), 'glow#fff2a0*1.7', b=.001)
        band_text('12V', .1055, .322, .016, 'black', .0012, a0=.95)
        band_text('+', .1055, .322, .02, 'paint#c8302a', .0012, a0=-.95)


@asset('play', 'easter-eggs-painted', PU+' life-sim', 'spring basket holiday')
def _():
    # woven basket: stakes with weavers passing in and out
    rr = lambda z: .165+.062*(z/.15)**.8
    lathe([(0, .004), (.16, .004), (.16, .014), (0, .014)], m='straw#a87a42', seg=44)
    ns = 22
    for i in range(ns):
        a = i*TAU/ns
        tube([polar(rr(z)-.001, a, z) for z in (.004, .05, .1, .15)], .0042, 'straw#b8894c', 7, 3)
    for k in range(13):
        z = .01+.0108*k
        n = ns*6
        a = np.arange(n)*TAU/n
        r = rr(z)+.0062*np.cos(a*ns/2+k*math.pi)
        tube(np.c_[r*np.cos(a), r*np.sin(a), np.full(n, z)], .0056, 'straw#cfa15c' if k % 4 else 'straw#8a5a2e', 7, 0, True)
    for off in (0, math.pi):
        n = 150
        a = np.arange(n)*TAU/n
        for z0, R in ((.155, rr(.15)), ):
            tube(np.c_[(R+.007*np.cos(a*18+off))*np.cos(a), (R+.007*np.cos(a*18+off))*np.sin(a), z0+.007*np.sin(a*18+off)], .0068, 'straw#cfa15c', 8, 0, True)
    H = path([(-.224, 0, .1), (-.226, 0, .2), (-.19, 0, .34), (-.1, 0, .425), (0, 0, .45), (.1, 0, .425), (.19, 0, .34), (.226, 0, .2), (.224, 0, .1)], 18)
    twist(H, .013, 'straw#c8984f', turns=17)
    # ribbon bow
    c = 'cloth~.5#d85a8a'
    with at(-.15, -.0, .39, (0, -40, 0)):
        for s in sides():
            def loop(u, v, s=s):
                a = u*TAU
                return s*(.045-.045*math.cos(a)), (v-.5)*.03*(1-.45*math.cos(a)*.5)-.012, .022*math.sin(a)*(1-.2*math.cos(a))+.01
            sheet(loop, 28, 5, c, .0018, soft=75)
            sheet(lambda u, v, s=s: (s*(.008+.05*v)+.006*math.sin(v*9), -.012+(u-.5)*.026-.02*v, -.09*v), 5, 14, c, .0018)
        rbox(.024, .036, .026, (0, -.012, -.004), c, r=.009)
    B = []
    for i in range(210):       # paper grass
        a, q = i*2.4, .165*math.sqrt(i/210)
        B.append(((q*math.cos(a), q*math.sin(a), .1+.02*(1-q/.165)), (rand(-1, 1), rand(-1, 1), rand(.3, 1.2)), (math.cos(a), math.sin(a), .4), rand(.05, .1), .0045, .3, .12))
    blades(B, cols=('#4f9a3a', '#a8d868'), nu=5)

    def egg(p, r, base, pat):
        from forge import refine
        with at(*p, r):
            n, m = 60, 44
            f = lambda z: .052*np.sqrt(np.maximum(0, 1-(z/.068)**2))*(1-.17*z/.068)
            z = -.068*np.cos(np.linspace(0, math.pi, m))
            a = np.arange(n)*TAU/n
            loft([np.c_[max(f(q), 1e-5)*np.cos(a), max(f(q), 1e-5)*np.sin(a), np.full(n, q)] for q in z], 'gloss', soft=80)
            paint(S.parts[-1], lambda P: pat(np.arctan2(P[:, 1], P[:, 0]), P[:, 2]/.068, np.tile(lin(base), (len(P), 1))))

    def over_(c, mask, col):
        k = np.clip(mask, 0, 1)[:, None]
        return c*(1-k)+lin(col)*k
    band = lambda z, z0, w: (w-np.abs(z-z0))*22+.5

    def zig(a, z, c):
        w = .09*np.abs((a*7/TAU*2) % 2-1)
        for z0, q in ((-.5, '#fbf4e0'), (0, '#f8d84a'), (.45, '#fbf4e0')):
            c = over_(c, band(z, z0+w, .055), q)
        return over_(over_(c, band(z, -.26, .03), '#e05a88'), band(z, .27, .03), '#e05a88')

    def dots(a, z, c):
        for j, z0 in enumerate((-.62, -.3, .02, .34, .64)):
            n = (6, 9, 10, 8, 5)[j]
            d = np.hypot(((a*n/TAU+.5*(j % 2)) % 1-.5)*TAU/n*np.sqrt(np.maximum(1-z*z, .05))*.76, z-z0)
            c = over_(c, (.115-d)*22+.5, ('#f8e060', '#fbf4e0')[j % 2])
            c = over_(c, (.045-d)*22+.5, '#e8607a')
        return c

    def petals_(a, z, c):
        c = over_(c, band(z, -.5, .06), '#fbf4e0'); c = over_(c, band(z, .5, .06), '#fbf4e0')
        u = ((a*5/TAU) % 1-.5)*TAU/5*.76*np.sqrt(np.maximum(1-z*z, .05))
        r_, t_ = np.hypot(u, z), np.arctan2(z, u)
        c = over_(c, (.13+.07*np.cos(5*t_)-r_)*20+.5, '#ffffff')
        return over_(c, (.06-r_)*24+.5, '#f0a020')

    def swirl(a, z, c):
        w = np.sin(a*3+z*7)
        c = over_(c, (w-.45)*5+.5, '#fbe88a')
        c = over_(c, (np.abs(w-.45) < .16)*1., '#ffffff')
        return c

    def stripes(a, z, c):
        for i, z0 in enumerate(np.linspace(-.75, .75, 7)):
            c = over_(c, band(z, z0+.025*np.sin(a*8), .055), ('#ffffff', '#3a9ab8', '#f8c840')[i % 3])
        return c
    egg((-.092, -.055, .175), (24, 28, 0), '#f07aa0', zig)
    egg((.045, -.1, .172), (34, -16, 0), '#4ab0e4', dots)
    egg((.108, .03, .175), (-16, -30, 30), '#f6b23c', petals_)
    egg((-.05, .088, .178), (-30, 14, 0), '#7ac860', stripes)
    egg((.012, -.004, .212), (28, 6, 10), '#9a70dc', swirl)
    egg((.31, -.12, .0495), (0, 84, 25), '#ec7a3a', stripes)
    egg((-.285, -.16, .0495), (0, 86, 130), '#58c0a8', petals_)
    for x, y in ((.25, -.2), (-.2, -.25), (.35, .02)):
        for i in range(5):
            leaf(.022, .014, (x, y, .004), 'gloss#fff4f8', (0, -14, 72*i), droop=.1, n=3)
        ball(.006, (x, y, .006), 'gloss#f0b830', s=(1, 1, .6), seg=10, rows=6)


@asset('play', 'wheel-of-fortune-prize', 'party-minigames idle-and-incremental one-tap-casual', 'spin lucky casino carnival')
def _():
    w, g = 'mahogany', 'gold'
    for z, h, sx, sy, r in ((0, .05, 1.2, .7, .012), (.05, .07, 1.1, .6, .01), (.12, .03, 1.16, .64, .012)):
        box(sx, sy, h, (0, 0, z), w, b=r)
    extr(rrect(.9, .045, .02, 4), .006, (0, -.302, .085), g, b=.0015)
    text('LUCKY SPIN', .036, (0, -.306, .068), 'enamel#8a1a20', t=.002)
    for s in sides():
        for q in (-1, 1):
            ball(.035, (s*.52, q*.27, .015), g, s=(1, 1, .6), seg=18, rows=10)
        extr([(.44, 0), (.56, 0), (.13, 1.28), (.045, 1.28)] if s > 0 else [(-.56, 0), (-.44, 0), (-.045, 1.28), (-.13, 1.28)], .075, (0, .13, .15), w, b=.01)
        sweep(path([(s*.5, .13, .32), (s*.62, .13, .42), (s*.6, .13, .55), (s*.5, .13, .52), (s*.49, .13, .45), (s*.53, .13, .44)], 26), lambda t, a: .017-.01*t, g, 10)
        for z in (.35, .75, 1.1):
            x = s*(.5-.41*z/1.28)
            bolt((x, .09, .15+z), r=.017, m='brass')
    box(.52, .06, .07, (0, .13, .62), w, b=.01)
    with aim((0, .17, 1.42), (0, -1, 0)):
        lathe([(0, -.02), (.09, -.02), (.09, .05), (.07, .08), (.05, .12), (0, .12)], m='iron', seg=36)
    C = ('#c8262a', '#e8902a', '#ecc83a', '#3a9a48', '#2a7ac0', '#7a48b8')
    with node('wheel', 0, -.03, 1.42):
        n = 12
        with aim((0, 0, 0), (0, -1, 0)):
            lathe([(0, -.045), (.74, -.045), (.79, -.035), (.8, -.01), (.8, .015), (.785, .036), (.765, .044), (.745, .044), (.725, .036), (.72, .022), (0, .02)], m=w, seg=84, soft=40)
            for r0, r1, z in ((.735, .75, .046), (.8, .806, .003)):
                lathe([(r0, z-.006), (r1, z-.006), (r1, z), (r0, z)], m=g, seg=84)
        for i in range(n):
            a, b = i*TAU/n, (i+1)*TAU/n
            t = np.linspace(a, b, 8)
            o = [(.16*math.sin(q), .16*math.cos(q)) for q in t[::-1]]+[(.715*math.sin(q), .715*math.cos(q)) for q in t]
            extr(o, .008, (0, -.026, 0), 'enamel'+C[i % 6], b=0)
            q = (a+b)/2
            with at(0, -.0345, 0, (0, math.degrees(q), 0)):
                s = ('10', '50', '5', '99', '20', 'WIN')[i % 6]
                text(s, .1 if s != 'WIN' else .085, (0, 0, .51), 'gloss#fff8e4', t=.007)
                extr(star(5, .032, .0135) if s != 'WIN' else star(8, .045, .022), .006, (0, -.001, .4), g, b=.001)
                extr([(-.01, .2), (.01, .2), (.003, .33), (-.003, .33)], .004, (0, 0, 0), g, b=0)
            rod((.16*math.sin(a), -.032, .16*math.cos(a)), (.717*math.sin(a), -.032, .717*math.cos(a)), .0065, g, seg=8)
            with aim((.757*math.sin(a), -.07, .757*math.cos(a)), (0, -1, 0)):
                lathe([(0, 0), (.014, 0), (.014, .01), (.0095, .018), (.0095, .055), (.0125, .062), (.009, .073), (0, .075)], m='brass', seg=16)
            for k in (.33, .67):
                q = a+(b-a)*k
                p = (.757*math.sin(q), -.073, .757*math.cos(q))
                lathe([(0, 0), (.013, 0), (.013, .006), (0, .006)], p, 'brass', 14, rot=(90, 0, 0)); ball(.0115, (p[0], p[1]-.011, p[2]), 'glow#fff0b0*1.9', seg=12, rows=8)
        with aim((0, -.03, 0), (0, -1, 0)):
            lathe([(0, 0), (.165, 0), (.17, .008), (.165, .018), (.14, .024), (.115, .026), (.1, .05), (.075, .066), (.03, .074), (0, .075)], m=g, seg=52)
            for i in range(12):
                ball(.009, polar(.152, i*TAU/12+.26, .022), 'gem#d8283a', s=(1, 1, .7), seg=12, rows=7)
        extr(star(5, .062, .026), .02, (0, -.108, 0), 'enamel#c8262a', b=.004)
    # flapper on its bracket and a crest
    beam((0, .14, 1.4), (0, .14, 2.32), .1, .05, w, (0, 1, 0))
    beam((0, .165, 2.31), (0, -.13, 2.31), .1, .05, w)
    with node('flapper', 0, -.115, 2.27):
        extr([(-.05, .02), (0, .05), (.05, .02), (.016, -.12), (0, -.15), (-.016, -.12)], .022, m='leather#a82428', b=.005)
        bolt((0, -.012, .015), r=.018, m=g)
    o = spline([(-.27, 0), (-.23, .055), (-.14, .05), (-.09, .11), (0, .165), (.09, .11), (.14, .05), (.23, .055), (.27, 0)], 5)
    extr(np.vstack([o, [(.27, -.02), (-.27, -.02)]]), .045, (0, -.05, 2.35), 'enamel#c8262a', b=.008, soft=40)
    tube([(x, -.075, 2.35+z) for x, z in o*.9+[0, .004]], .007, g, 9, 0)
    extr(star(5, .055, .023), .02, (0, -.078, 2.43), g, b=.004)
    for x, z in ((-.2, .025), (-.11, .045), (.11, .045), (.2, .025)):
        ball(.013, (x, -.08, 2.35+z), 'glow#fff0b0*1.9', seg=12, rows=8)
    # gifts on the plinth
    for x, y, s_, c, c2 in ((-.4, -.18, .13, '#2a7ac0', '#f4e8c0'), (.38, -.19, .15, '#3a9a48', '#e8c83a'), (.24, -.22, .085, '#c8262a', '#f4e8c0')):
        with at(x, y, .15, (0, 0, x*50)):
            box(s_, s_, s_*.8, m='paper'+c, b=.003); box(s_*1.07, s_*1.07, s_*.2, (0, 0, s_*.72), 'paper'+c, b=.003)
            for a in (0, 90):
                with at(rot=(0, 0, a)):
                    box(s_*.16, s_*1.085, s_*.93, (0, 0, .0005), 'cloth'+c2, b=0)
            for s in sides():
                tube([(0, 0, s_*.94), (s*s_*.22, 0, s_*1.2), (s*s_*.36, 0, s_*1.08), (0, 0, s_*.94)], s_*.02, 'cloth'+c2, 8, 6, flat=4)


@asset('play', 'gem-pile-loot', PU+' match-3 dungeon-crawler', 'jewels treasure diamonds emerald')
def _():
    # velvet cloth with a tasselled, folded edge
    q = sheet(lambda u, v: ((.31+.018*math.sin(u*TAU*8)*v)*v*math.cos(u*TAU), (.31+.018*math.sin(u*TAU*8)*v)*v*math.sin(u*TAU), .006+.012*max(0, math.sin(u*TAU*8+1))*v**4+.004*math.sin(v*20+u*30)*v), 96, 16, 'fur~.3#5e1836', .004, soft=75)
    e = [((.312+.018*math.sin(u*TAU*8))*math.cos(u*TAU), (.312+.018*math.sin(u*TAU*8))*math.sin(u*TAU), .008+.012*max(0, math.sin(u*TAU*8+1))) for u in np.arange(90)/90]
    tube(e, .0042, 'gold', 8, 0, True)
    G = ('#d8283c', '#22a860', '#2a62d8', '#e89c1c', '#9a38d0', '#e4f2ff', '#18a8b8')

    def brilliant(n=8):
        """Round brilliant: table, star, kite, girdle and pavilion facets."""
        a = np.arange(n)*TAU/n
        h = a+TAU/n/2
        return np.vstack([np.c_[np.cos(a)*.56, np.sin(a)*.56, np.full(n, .36)], np.c_[np.cos(h)*.8, np.sin(h)*.8, np.full(n, .24)], np.c_[np.cos(np.r_[a, h]), np.sin(np.r_[a, h]), np.full(2*n, .06)],
                          np.c_[np.cos(np.r_[a, h]), np.sin(np.r_[a, h]), np.full(2*n, .0)], np.c_[np.cos(h)*.52, np.sin(h)*.52, np.full(n, -.42)], [[0, 0, -.86]]])

    def step(l=1.35):
        """Emerald cut."""
        o = A([(-.75, -1), (.75, -1), (1, -.75), (1, .75), (.75, 1), (-.75, 1), (-1, .75), (-1, -.75)])*[.78, .78*l]
        return np.vstack([np.c_[o*k, np.full(8, z)] for k, z in ((.62, .34), (.84, .24), (1, .06), (1, 0), (.7, -.36), (.3, -.62))])

    def pear():
        t = np.arange(14)*TAU/14
        o = np.c_[np.sin(t)*.82*(1-.32*np.cos(t)), np.cos(t)*1.05]
        return np.vstack([np.c_[o*k, np.full(14, z)] for k, z in ((.55, .34), (.8, .22), (1, .05), (1, 0), (.5, -.4))]+[[[0, -.1, -.75]]])

    def gem(p, r, s, c, kind):
        with at(*p, r, s):
            hull((brilliant(8), step(), pear(), brilliant(6))[kind], 'gem'+c)
    k = 0
    for z, q, n in ((.04, .2, 13), (.045, .12, 9), (.05, .04, 4), (.092, .135, 9), (.1, .055, 5), (.142, .07, 5), (.18, .02, 2)):
        for i in range(n):
            a = i*TAU/n+z*31
            gem((q*math.cos(a)+rand(-.01, .01), q*math.sin(a)+rand(-.01, .01), z), (rand(-55, 55), rand(-55, 55), rand(0, 360)), rand(.034, .05), G[(k*3+k//7) % 7], k % 4)
            k += 1
    gem((.0, -.01, .235), (24, 0, 12), .066, '#d8283c', 0)
    # coins, a crown-like ring and a pearl string
    for i in range(17):
        a = i*2.4
        q = .2+.075*((i*7) % 10)/10
        with at(q*math.cos(a), q*math.sin(a), .017+.004*(i % 3), (rand(-14, 14), rand(-14, 14), rand(0, 360))):
            lathe([(0, -.0015), (.02, -.0015), (.021, -.003), (.0255, -.003), (.0255, .003), (.021, .003), (.02, .0015), (0, .0015)], m='gold' if i % 4 else 'silver', seg=60, flute=(30, .02))
            extr(star(5, .012, .005), .0052, m='gold' if i % 4 else 'silver', plane='xy', b=0)
    with at(.17, -.215, .05, (68, 8, -20)):
        torus(.034, .0045, m='gold', seg=40, seg2=10)
        with at(0, .036, 0, (-90, 0, 0)):
            lathe([(0, -.003), (.009, -.002), (.0135, .009), (.012, .009), (0, .003)], m='gold', seg=24)
            for i in range(4):
                tube([polar(.012, i*TAU/4+.4, .006), polar(.0125, i*TAU/4+.4, .013), polar(.0095, i*TAU/4+.4, .0165)], .0016, 'gold', 7, 3)
            with at(0, 0, .011, s=.0125):
                hull(brilliant(8), 'gem#e4f2ff')
    for i, p in enumerate(path([(-.27, -.1, .02), (-.22, -.17, .03), (-.14, -.16, .07), (-.08, -.2, .055), (-.02, -.25, .025), (.06, -.27, .02), (.1, -.24, .025)], 38)):
        ball(.0078, p, 'ceramic#f8f2ea', seg=12, rows=8)


# ---- people
CH = 'open-world-rpg life-sim'


@asset('characters', 'paladin-holy-knight', CH+' loot-action-rpg', 'human armour hammer hero')
def _():
    c, r, l = person(1.85, top='#c8ccd4', low='#8a90a0', shoe='#8a90a0', hair='#c8a050', hs='short', sleeve='#aab0bc', belt='leather#5a3a20', beard=('#c8a050', .6), arms=(((-.25, 0, .63), (-.26, -.15, .62)), ((.25, 0, .63), (.24, -.17, .56))))
    m, g = 'chrome', 'gold'
    loft([[(x*w, y*d+.01, z) for x, y in rrect(2, 2, .8, 4)] for z, w, d in ((1.0, .17, .14), (1.12, .17, .14), (1.32, .22, .165), (1.47, .2, .14), (1.53, .1, .09))], m, sm=2)
    for s in sides():
        ball(.13, (s*.26, 0, 1.47), m, s=(1.05, 1, .8), rot=(0, s*24, 0), seg=24, rows=13); torus(.125, .012, (s*.275, 0, 1.44), g, rot=(0, s*24, 0), seg=26, seg2=6); loft([[(s*.1+x*w, y*w-.01, z) for x, y in circ(1, 16)] for z, w in ((.1, .06), (.3, .078), (.48, .072), (.53, .08), (.58, .07))], m); ball(.055, (s*.1, -.05, .53), g, seg=14, rows=9)
    sheet(lambda u, v: ((u-.5)*(.2+.04*v), -.165-.03*v+.01*math.cos(u*9), 1.02-.5*v), 10, 8, 'cloth#2a4a9a', .01); extr([(-.02, 0), (.02, 0), (.02, .1), (.06, .1), (.06, .14), (.02, .14), (.02, .2), (-.02, .2), (-.02, .14), (-.06, .14), (-.06, .1), (-.02, .1)], .03, (0, -.165, 1.2), g, b=.004)
    sheet(lambda u, v: ((u-.5)*(.42+.35*v), .16+.14*v+.03*math.cos(u*16)*v, 1.52-1.35*v), 26, 10, 'cloth#2a4a9a', .012)
    x, y, z = r
    rod((x, y, z-.75), (x, y, z+.75), .02, 'walnut'); [torus(.022, .008, (x, y, z+q), g, seg=14, seg2=6) for q in (-.7, .5)]; box(.34, .17, .18, (x, y, z+.66), m, b=.02); [box(.03, .19, .2, (x+s*.12, y, z+.65), g, b=.006) for s in sides()]; ball(.04, (x, y-.09, z+.75), 'gem#4ab0ff', s=(1, .5, 1), seg=16, rows=10)


@asset('characters', 'bard-lute-player', CH+' rhythm-action', 'human musician feather hat')
def _():
    c, r, l = person(1.72, top='#8a2a4a', low='#3a5a4a', shoe='#5a3a20', hair='#6a3a1c', hs='long', sleeve='#e8dcc0', belt='leather#c89a4a', arms=(((-.21, .0, .63), (-.03, -.18, .62)), ((.22, -.02, .63), (.28, -.17, .72))))
    r_, k = .115, 'cloth#3a5a4a'
    with at(0, .02, c[2]+.05, (-10, 6, 0)):
        lathe([(0, .12), (.07, .115), (.105, .03), (.11, .0), (.19, .012), (.2, .005), (.19, 0), (0, 0)], m=k, seg=34); torus(.107, .012, (0, 0, .02), 'leather#c89a4a', seg=30, seg2=6); leaf(.32, .06, (.1, .03, .04), 'leaf#f0e8d8', (0, -50, 60), droop=.5, t=.002)
    o = A(l)-A(r); d = o/np.linalg.norm(o)
    p = A(r)+[0, -.02, -.02]; a = math.degrees(math.atan2(d[2], d[0]))
    with at(*p, rot=(0, -a, 0)):
        loft([[(x, y*w*.55-.0, z*w) if y > 0 else (x, y*w*.06, z*w) for z, y in circ(1, 22)] for x, w in ((-.2, .02), (-.18, .08), (-.1, .14), (0, .135), (.1, .08), (.17, .03))], 'wood#c08a48', sm=2); cyl(.038, .006, (-.05, -.012, 0), 'black', axis='y', c=True, seg=22); box(.34, .02, .035, (.31, -.004, -.017), 'ebony', b=.004); box(.1, .02, .05, (.5, .025, -.025), 'walnut', (0, 0, 40), b=.004); [rod((-.15, -.018, (i-2)*.008), (.47, -.018, (i-2)*.006), .0011, 'white', seg=4) for i in range(5)]; box(.012, .012, .07, (-.15, -.012, -.035), 'ebony', b=.002)
    lathe([(.1, .02), (.16, -.03), (.17, -.05), (.1, -.02)], (0, 0, 1.44), 'cloth#e8dcc0', 34, flute=(12, .1)); sheet(lambda u, v: ((u-.5)*(.34+.2*v), .14+.1*v+.025*math.cos(u*13)*v, 1.4-.75*v), 20, 8, 'cloth#c89a3a', .01)


@asset('characters', 'barbarian-fur-axe', CH+' loot-action-rpg action-roguelite', 'human warrior strong tribal')
def _():
    c, r, l = person(1.9, sk='#c88a62', top='#c88a62', low='#6a4a30', shoe='#5a4030', hair='#7a2a14', hs='long', w=1.18, beard=('#7a2a14', 1.4), sleeve='#c88a62', belt='leather#4a2f1c', stance=.14, arms=(((-.29, 0, .63), (-.31, -.15, .6)), ((.29, .01, .62), (.33, -.08, .5))))
    for i in range(34):
        a = i*2.4; q = rand(.13, .25); leaf(.2, .075, (q*math.cos(a), .04+q*.75*math.sin(a), 1.67-.25*q-rand(0, .04)), 'fur'+pick('#6a5240', '#8a6e54', '#4a382c'), (0, 38+rand(-12, 12), math.degrees(a)), droop=.25, t=.006)
    [leaf(.3, .12, (.15*math.cos(a), .115*math.sin(a), .98), 'fur'+('#6a5240', '#8a6e54')[i % 2], (0, 82, math.degrees(a)), droop=0, t=.01) for i, a in enumerate(np.arange(12)*TAU/12)]
    beam((.2, -.17, 1.52), (-.14, -.19, 1.05), .05, .015, 'leather#4a2f1c', (0, 1, 0)); torus(.035, .008, (.03, -.2, 1.28), 'iron', axis='y', seg=16, seg2=6); [(torus(.062, .02, tuple(A(h)+[0, .05, .05]), 'leather#4a2f1c', axis='z', seg=18, seg2=7)) for h in (r, l)]; [tube([(s*.11, -.0+.06*math.cos(t), .12+.03*t), (s*.11+.07*math.sin(t+1), .06*math.cos(t+1), .15+.03*t)], .008, 'leather#3a2416', 5, 0) for s in sides() for t in range(9)]; [tube([(s*.045, c[1]-.113, c[2]+.03), (s*.06, c[1]-.108, c[2]-.05)], .008, 'paint#2a5a9a', 6, 0) for s in sides()]
    x, y, z = r
    with at(x, y, z, (12, 0, 0)):
        rod((0, 0, -.5), (0, 0, .8), .022, 'walnut'); [extr([(0, -.09), (.1, -.05), (.2, -.17), (.25, 0), (.2, .17), (.1, .05), (0, .09)], .025, (0, 0, .66), 'steel', b=.007, rot=(0, a, 0)) for a in (0, 180)] ; cyl(.035, .2, (0, 0, .56), 'iron'); rope([(.024*math.cos(t), .024*math.sin(t), -.1+.012*t) for t in np.linspace(0, 18, 50)], .006)


@asset('characters', 'queen-royal-gown', CH+' visual-novel grand-strategy', 'human crown throne regal')
def _():
    c, r, l = person(1.72, sk='#8a5a3c', top='#5a1a6a', low='#5a1a6a', shoe='#d8b040', hair='#1c1410', hs='bun', sleeve='#5a1a6a', robe='#5a1a6a', belt='gold', arms=(((-.2, .0, .64), (-.24, -.14, .66)), ((.2, .0, .62), (.08, -.17, .6))))
    g = 'gold'
    lathe([(.135, 0), (.16, -.2), (.24, -.5), (.36, -.85), (.42, -1.0), (.4, -1.0), (.2, -.45), (.12, 0)], (0, .0, 1.02), 'cloth#6a2080', 90, flute=(16, .035)); torus(.415, .014, (0, 0, .03), g, seg=60, seg2=6); sheet(lambda u, v: ((u-.5)*(.13+.16*v), -.15-.215*v**1.1-.02*math.cos(u*3), .98-.92*v), 8, 12, 'cloth#e8d8b0', .01)
    [ball(.012, (0, -.2-.215*v**1.1, .98-.92*v), g, seg=8, rows=6) for v in np.linspace(.08, .92, 9)]
    with at(0, .015, c[2]+.085):
        lathe([(.088, 0), (.098, 0), (.1, .03), (.09, .03), (.088, 0)], m=g, seg=36)
        for i in range(8):
            a = i*TAU/8-math.pi/2
            extr([(-.032, 0), (.032, 0), (.018, .045), (0, .085 if i % 2 else .11), (-.018, .045)], .008, (.095*math.cos(a), .095*math.sin(a), .025), g, b=.001, rot=(0, 0, math.degrees(a)+90)); ball(.011, (.099*math.cos(a), .099*math.sin(a), .14 if i % 2 == 0 else .113), 'gem#e03a5a' if i % 2 == 0 else 'gloss#f8f4ec', seg=10, rows=7)
    lathe([(.09, .0), (.15, .1), (.2, .13), (.2, .12), (.15, .085), (.1, -.02)], (0, .03, 1.44), 'cloth#f4ecdc', 40, flute=(18, .05)); [ball(.009, (.075*math.sin(a), -.075*math.cos(a)-.02, 1.42-.045*math.cos(a)), 'gloss#f8f4ec', seg=8, rows=6) for a in np.linspace(-1.4, 1.4, 13)]; ball(.018, (0, -.14, 1.36), 'gem#e03a5a', s=(1, .5, 1.3), seg=14, rows=9)
    x, y, z = r
    rod((x, y, z-.35), (x, y, z+.4), .011, g); ball(.035, (x, y, z+.43), 'gem#e03a5a', seg=18, rows=12); [torus(.036, .005, (x, y, z+.43), g, axis=q, seg=20, seg2=5) for q in 'xy']; ball(.014, (x, y, z+.48), g, seg=10, rows=7)


@asset('characters', 'dwarf-miner-pickaxe', CH+' dungeon-crawler colony-sim', 'fantasy beard helmet')
def _():
    c, r, l = person(1.2, top='#8a5a2a', low='#4a4038', shoe='#3a2a1e', hair='#c8702a', hs='short', w=1.45, belly=.06, beard=('#c8702a', 2.3), sleeve='#c8b890', belt='leather#3a2416', stance=.13, head=1.35, arms=(((-.28, 0, .6), (-.31, -.18, .58)), ((.28, 0, .6), (.3, -.17, .5))))
    with at(0, .01, c[2]+.03):
        lathe([(0, .125), (.06, .115), (.115, .06), (.128, 0), (.145, -.005), (.14, -.015), (0, -.015)], m='brass', seg=34); cyl(.034, .04, (0, -.135, .055), 'iron', axis='y', c=True, seg=22); cyl(.029, .008, (0, -.157, .055), 'glow#fff0a0*2', axis='y', c=True, seg=20); torus(.124, .008, (0, 0, .02), 'copper', seg=34, seg2=6)
    x, y, z = r
    with at(x, y, z, (24, 0, 0)):
        rod((0, 0, -.35), (0, 0, .45), .018, 'oak'); tube([(0, -.3, .33), (0, -.16, .42), (0, 0, .45), (0, .16, .42), (0, .3, .33)], [.004, .022, .03, .022, .004], 'steel', 8, 4); box(.05, .06, .08, (0, 0, .41), 'iron', b=.01)
    x, y, z = l
    torus(.03, .005, (x, y, z-.03), 'iron', axis='x', seg=14, seg2=5); cyl(.045, .11, (x, y, z-.2), 'glow#ffc860*1.4', seg=16); [cyl(.052, .016, (x, y, z-.2+q), 'iron', seg=16) for q in (-.012, .11)]
    cyl(.17, .3, (0, .26, .5), 'canvas#7a6a4a', seg=20); [ball(.05, (-.09+.06*i, .26+.05*(-1)**i, .8), 'gem'+q, seg=6, rows=4) for i, q in enumerate(('#3ac0e0', '#e04a7a', '#7ae04a', '#f0b030'))]


@asset('characters', 'firefighter-hose-helmet', 'job-simulator city-builder life-sim', 'human rescue uniform')
def _():
    k, y_ = '#c8a04a', 'glow#e8f05a*.5'
    c, r, l = person(1.8, top=k, low=k, shoe='#1c1c20', hair='#2a1c14', hs='short', sleeve=k, belt='leather#1c1c20', stance=.12, w=1.08, arms=(((-.24, 0, .62), (-.12, -.22, .58)), ((.24, 0, .62), (.1, -.27, .6))))
    for z, a, b in ((1.12, .172, .15), (1.3, .19, .165)):
        tube([(a*math.cos(t), b*math.sin(t), z) for t in np.linspace(0, TAU, 25)][:-1], .013, y_, 7, 2, True)
    [torus(.075, .012, (s*.112, 0, z), y_, seg=22, seg2=6) for s in sides() for z in (.3, .55)]
    with at(0, .015, c[2]+.062):
        R = 'gloss#c8241c'; ball(.125, m=R, s=(1.05, 1.17, 1.02), seg=30, rows=14, lo=-4); sheet(lambda u, v: ((.12+.05*v)*math.sin(u*TAU), (.135+(.05+.055*max(0, math.cos(u*TAU)))*v)*math.cos(u*TAU), .0-.02*v), 40, 3, R, .008); tube([(0, -.13, .04), (0, -.06, .118), (0, .06, .118), (0, .14, .03)], .011, R, 8); extr([(-.035, 0), (.035, 0), (.04, .07), (0, .1), (-.04, .07)], .012, (0, -.142, .015), 'gold', rot=(-14, 0, 0), b=.003)
    [cyl(.07, .42, (s*.0+s*.085, .22, 1.02), 'gloss#e8c020', seg=22) for s in sides()]; [ball(.07, (s*.085, .22, 1.44), 'gloss#e8c020', seg=20, rows=12) for s in sides()]; [tube([(s*.1, .15, 1.45), (s*.13, -.0, 1.53), (s*.13, -.15, 1.38), (s*.15, -.05, 1.1), (s*.12, .15, 1.05)], .016, 'leather#1c1c20', 7, flat=2) for s in sides()]
    h = (A(r)+A(l))/2
    rod(tuple(h+[0, .1, -.0]), tuple(h+[0, -.32, .02]), .024, 'brass', .017); cyl(.034, .05, tuple(h+[0, -.33, .02]), 'chrome', axis='y', c=True); torus(.032, .008, tuple(h+[0, .06, 0]), 'chrome', axis='y', seg=18, seg2=6); tube([tuple(h+[0, .1, 0]), (-.3, .1, .85), (-.42, .3, .3), (-.3, .45, .04), (.1, .5, .04), (.42, .3, .04), (.3, .02+.6, .04), (-.2, .68, .04)], .026, 'cloth#d8c8a0', 9, 5)


@asset('characters', 'doctor-white-coat', 'life-sim job-simulator tycoon', 'human hospital medic')
def _():
    c, r, l = person(1.72, sk='#b07a50', top='#6ab0c0', low='#3a4a5a', shoe='#e8e8e8', hair='#1c1614', hs='pony', sleeve='#f4f6f8', belt='cloth#f4f6f8', arms=(((-.2, .01, .63), (-.1, -.19, .62)), ((.2, .01, .62), (.21, -.04, .47))))
    w = 'cloth#f4f6f8'
    def coat(u, v):
        a = .34+(TAU-.68)*u; q = float(np.interp(v, [0, .25, .5, 1], [.125, .165, .165, .235])); return (q*math.sin(a), .01-q*.8*math.cos(a), 1.42-.86*v)
    sheet(coat, 40, 12, w, .012); [hull([(s*x, y, z) for x, y, z in ((.035, -.115, 1.46), (.1, -.13, 1.39), (.055, -.155, 1.22), (.045, -.145, 1.22), (.05, -.11, 1.46))], w) for s in sides()]; [box(.075, .012, .08, (s*.105, -.155, .93), w, (0, 0, s*28), b=.003) for s in sides()]; box(.05, .01, .035, (.095, -.143, 1.27), 'plastic#3a7ac0', (0, 0, 22), b=.002)
    tube([(-.07, .03, 1.46), (-.085, -.1, 1.42), (-.06, -.165, 1.28), (0, -.175, 1.2)], .008, 'rubber#2a2e36', 7); tube([(.07, .03, 1.46), (.085, -.1, 1.42), (.06, -.17, 1.25), (.05, -.175, 1.12)], .008, 'rubber#2a2e36', 7); cyl(.02, .01, (.05, -.182, 1.11), 'chrome', axis='y', c=True, seg=18)
    with at(*(A(r)+[.02, -.03, .02]), rot=(28, 0, 12)):
        box(.2, .012, .28, (0, 0, -.06), 'wood#a87848', b=.003); box(.18, .006, .24, (0, -.008, -.05), 'white', b=0); box(.07, .02, .025, (0, -.008, .19), 'chrome', b=.004); [box(.13, .002, .006, (0, -.0125, .13-.03*i), 'black', b=0) for i in range(5)]


@asset('characters', 'construction-worker-hardhat', 'job-simulator tycoon city-builder', 'human builder vest')
def _():
    c, r, l = person(1.78, sk='#d8a078', top='#3a5a8a', low='#3a4458', shoe='#a8702a', hair='#4a2f1c', hs='short', beard=('#4a2f1c', .5), belt='leather#8a5a2a', w=1.05, arms=(((-.23, 0, .62), (-.2, -.16, .66)), ((.23, .0, .6), (.25, -.05, .46))))
    def vest(u, v):
        a = .16+(TAU-.32)*u; q = float(np.interp(v, [0, .2, 1], [.165, .212, .19])); return (q*1.02*math.sin(a), .01-q*.88*math.cos(a), 1.44-.42*v)
    sheet(vest, 40, 8, 'cloth#f07a1a', .012); [tube([tuple(A(vest(u, v))*[1.05, 1.05, 1]) for u in np.linspace(.01, .99, 25)], .016, 'glow#e8f05a*.5', 6, 0, flat=.4) for v in (.5, .85)]
    with at(0, .015, c[2]+.06):
        y = 'gloss#f0c020'; ball(.128, m=y, s=(1, 1.1, .95), seg=32, rows=15, lo=-2); sheet(lambda u, v: ((.115+.03*v)*math.sin(u*TAU), (.13+(.02+.06*max(0, -math.cos(u*TAU)))*v)*math.cos(u*TAU), .0-.01*v), 40, 3, y, .008); [tube([(x, -.12, .05), (x, -.06, .112), (x, .06, .112), (x, .12, .05)], .008, y, 7) for x in (-.03, 0, .03)]
    x, y, z = r
    with at(x, y, z, (30, 0, 0)):
        rod((0, 0, -.12), (0, 0, .22), .014, 'wood#c89a5a'); box(.05, .14, .05, (0, 0, .2), 'steel', b=.008); tube([(0, .06, .225), (0, .12, .22), (0, .16, .19)], [.02, .014, .004], 'steel', 7)
    x, y, z = l
    box(.2, .42, .16, (x+.01, y, z-.22), 'gloss#c8302a', b=.01); tube([(x, y-.09, z-.06), (x, y-.08, z-.005), (x, y+.08, z-.005), (x, y+.09, z-.06)], .012, 'black', 8); [box(.21, .03, .044, (x+.01, y+q, z-.1), 'chrome', b=.004) for q in (-.13, .13)]; [box(.07, .04, .1, (q, -.165, .88), 'leather#8a5a2a', b=.012) for q in (-.13, .13)]


@asset('characters', 'fairy-winged-forest', CH+' visual-novel puzzle-platformer', 'fantasy pixie magic sprite')
def _():
    c, r, l = person(1.0, sk='#e8b898', top='#6ab04a', low='#e8b898', shoe='#6ab04a', hair='#e8703a', hs='bun', w=.85, head=1.35, sleeve='#e8b898', belt='gold', arms=(((-.2, .0, .66), (-.27, -.12, .74)), ((.19, .0, .62), (.26, -.04, .55))))
    for i in range(18):
        a = i*TAU/18; leaf(.24, .11, (.06*math.cos(a), .05*math.sin(a), .6-.02*(i % 2)), 'leaf'+('#5aa040', '#8ac85a')[i % 2], (0, 62-8*(i % 2), math.degrees(a)), droop=-.1, t=.003)
    for s in sides():
        for L, w, a, z in ((.52, .24, 40, .84), (.36, .2, -22, .78)):
            with at(s*.02, .075, z, (0, 0, -12*s)):
                leaf(L, w, (0, 0, 0), 'gem#a8e8f8', (90, -a if s > 0 else -(180-a), 0), droop=.05, t=.002, fold=.02); tube([(0, .004, 0), (s*L*.5*math.cos(math.radians(a)), .006, L*.5*math.sin(math.radians(a))), (s*L*.95*math.cos(math.radians(a)), .0, L*.95*math.sin(math.radians(a)))], [.005, .003, .001], 'glow#e0fbff*1.2', 5)
        lathe([(0, .07), (.012, .02), (.018, 0), (0, -.01)], (s*(c[0]+.098), c[1]+.01, c[2]-.005), 'skin#e8b898', 10, (0, s*62, 0))
    [ball(.014, (.075*math.cos(a), c[1]+.01+.075*math.sin(a), c[2]+.075), ('leaf#f8a0c0', 'leaf#fbf4e0')[i % 2], seg=8, rows=5) for i, a in enumerate(np.arange(12)*TAU/12)]
    x, y, z = r
    rod((x, y, z-.03), (x-.03, y-.08, z+.2), .005, 'wood#c89a5a'); extr(star(5, .035, .015), .012, (x-.031, y-.083, z+.215), 'glow#ffe86a*2', b=.002); [ball(rand(.004, .009), (x-.03+rand(-.12, .12), y-.08+rand(-.1, .1), z+.22+rand(-.12, .14)), 'glow#fff0a0*2', seg=6, rows=4) for _ in range(14)]


@asset('characters', 'necromancer-hooded', CH+' dungeon-crawler action-roguelite', 'evil mage undead boss')
def _():
    c, r, l = person(1.85, sk='#a8b0a0', top='#2a2432', low='#2a2432', hair='#1c1820', hs='short', robe='#2a2432', sleeve='#2a2432', eye='glow#7aff5a*2', belt='bone', arms=(((-.24, .0, .63), (-.32, -.17, .64)), ((.23, .0, .64), (.3, -.24, .7))))
    k = 'cloth#241e2c'
    lathe([(.15, 0), (.17, -.25), (.24, -.7), (.33, -1.05), (.31, -1.05), (.2, -.6), (.12, 0)], (0, .0, 1.08), k, 80, flute=(13, .05)); z = c[2]
    sheet(lambda u, v: ((.132+.03*v)*math.sin((u-.5)*4.4)*(1-.95*(1-min(1, v*2.2))**2), .03+(.145+.02*v)*math.cos((u-.5)*4.4)*(1-.6*(1-min(1, v*2.2))**2)-.02*(1-v), z+.2-.36*v), 28, 14, k, .012)
    for s in sides():
        lathe([(.06, 0), (.12, .05), (.13, .08), (.1, .07), (.05, .03)], (s*.23, 0, 1.44), 'bone', 18, (0, s*30, 0)); [rod((s*.25+s*.03*i, -.05+.05*i, 1.5), (s*.32+s*.05*i, -.07+.07*i, 1.66), .014, 'bone', .001) for i in range(3)]
        h = (r, l)[s > 0]; e = A(h); lathe([(.05, 0), (.07, -.1), (.11, -.26), (.1, -.26), (.05, -.05)], tuple(e+[0, .06, .06]), k, 24, (-60, s*-20, 0), flute=(6, .08))
    [ball(.022, (0, -.155, 1.35-.0*i), 'bone', seg=12, rows=8) for i in range(1)]; [torus(.03+.008*i, .008, (0, -.145, 1.3-.055*i), 'bone', axis='y', seg=14, seg2=5, arc_=360) for i in range(3)]
    x, y, zz = r
    tube([(x, y, .02), (x+.015, y, .7), (x-.01, y, 1.3), (x, y, 1.85)], [.02, .018, .02, .024], 'bark#3a2e2c', 9); sdf([((0, 0, .1), None, (.07, .08, .075), 0, '#ffffff'), ((0, -.045, .03), None, (.045, .045, .03), 0, '#ffffff')], .015, 34, 'bone', at_=(x, y, 1.86), cuts=[((s*.028, -.085, .1), None, (.02, .03, .022), 0, '#ffffff') for s in sides()]); [ball(.012, (x+s*.028, y-.062, 1.96), 'glow#7aff5a*2.2', seg=8, rows=6) for s in sides()]; [tube([(x+s*.03, y, 1.84), (x+s*.12, y, 1.9), (x+s*.13, y, 2.04), (x+s*.09, y-.0, 2.12)], [.018, .016, .011, .002], 'bark#3a2e2c', 8) for s in sides()]
    x, y, zz = l
    [lathe([(0, 0), (.03*q, .02*q), (.024*q, .07*q), (0, .17*q)], (x+dx, y-.03+dy, zz+.05), 'glow#6aff4a*1.8', 9) for dx, dy, q in ((0, 0, 1.3), (.035, .01, .8), (-.03, .015, .9))]
