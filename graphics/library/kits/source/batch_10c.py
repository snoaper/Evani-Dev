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
        flame(.17, .05, (0, 0, -.012), 5)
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
    lathe([(0, 0), (.09, 0), (.095, .006), (.09, .016), (.075, .02), (0, .02)], (0, 0, -.0065), 'rubber', 40)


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
    q = sheet(lambda u, v: ((.31+.018*math.sin(u*TAU*8)*v)*v*math.cos(u*TAU), (.31+.018*math.sin(u*TAU*8)*v)*v*math.sin(u*TAU), .006+.012*max(0, math.sin(u*TAU*8+1))*v**4+.004*math.sin(v*20+u*30)*v), 96, 16, 'velvet#6a1c40', .004, soft=75)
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
UPV = np.array([0, 0, 1.])


def body(*a, **k):
    """Clothed figure and its hands back in 1.75 m scale."""
    from batch_04_lib import figure
    f = figure(*a, **k)
    h = f['h']
    return h, f['head']/h, f['r']/h, f['l']/h


@asset('characters', 'paladin-holy-knight', CH+' loot-action-rpg', 'human armour hammer hero', 42000)
def _():
    m, g, b = 'steel#c9ced6', 'gold', 'cloth#234c9e'
    AR = (((-.355, .01, 1.15), (-.43, -.16, 1.1)), ((.33, .045, 1.15), (.255, -.09, 1.0)))
    L = [((s*.125, -.03, .51), (s*.15, .02, .095)) for s in sides()]
    h, c, r, l = body(1.86, 1.0, '#d8a47c', top='#6e747e', low='#6e747e', shoe='#8a9099', m='metal', lm='metal', arms=AR, feet=L, grips=(UPV, None), curl=(.88, .7), glove='#7c828c', belt=None, laces=False,
                      hair='#c49a4c', hs='short', beard=('#b88a40', .7, 'full'), eye='#3a6a9a', jaw=1.08, old=.6, brow='#a87c38')
    with at(s=h):
        # breastplate with a keel, fauld lames and a gorget
        wrap([(1.45, .1, .088, .012), (1.42, .155, .104), (1.33, .186, .128), (1.2, .178, .13), (1.08, .17, .124), (1.02, .172, .126)], m, 0, 360, 64, t=.006, ridge=.022, mat_edge=g, edge=.005)
        for i in range(4):
            wrap([(1.035-.036*i, .166+.008*i, .12+.006*i), (.99-.036*i, .176+.01*i, .13+.007*i)], m, 0, 360, 48, 3, .005); wrap([(.997-.036*i, .1772+.01*i, .1312+.007*i), (.989-.036*i, .178+.01*i, .132+.007*i)], g, 0, 360, 48, 2, .004)
        lathe([(.125, 1.42), (.118, 1.45), (.082, 1.485), (.078, 1.52), (.086, 1.53), (.09, 1.527)], (0, .012, 0), m, 44); torus(.088, .005, (0, .012, 1.528), g, seg=40, seg2=6)
        for s in sides():
            pauldron(s, .1, m, g, .225, .012, 1.42)
        for (e, w_) in AR:
            sh = A((math.copysign(.205, e[0]), .012, 1.4))
            sleeve(tuple(sh), e, [(.42, .058), (.48, .062), (.8, .06), (.86, .056)], m, 28)
            sleeve(e, w_, [(.2, .053), (.26, .058), (.6, .053), (.86, .046), (.98, .058), (1.0, .062)], m, 30)
            d = unit(A(w_)-A(e))
            for t, q in ((.2, .054), (1.0, .062)):
                with aim(tuple(A(e)+(A(w_)-A(e))*t), tuple(d)):
                    torus(q, .004, m=g, seg=26, seg2=6)
            ball(.056, e, m, seg=26, rows=16)
            o = unit(A(e)-(sh+A(w_))/2)
            with aim(tuple(A(e)+o*.045), tuple(o)):
                lathe([(0, .03), (.008, .024), (.02, .012), (.042, .002), (.046, -.004), (.04, -.004), (0, 0)], m=m, seg=28); torus(.044, .0035, (0, 0, -.002), g, seg=28, seg2=6)
        for (k_, a_) in L:
            sleeve((math.copysign(.09, k_[0]), 0, .88), k_, [(.18, .104), (.24, .106), (.6, .092), (.86, .08)], m, 34); greave(k_, a_, m, g, k=1.16)
            for i in range(4):          # sabaton lames over the boot
                with at(a_[0]+k_[0]*.02, a_[1]-.045-.034*i, .075-.012*i, (18, 0, math.copysign(12, k_[0]))):
                    sheet(lambda u, v: (.05*(1-.07*i)*math.sin((u-.5)*3.0), -.022+.044*v, -.03+.05*math.cos((u-.5)*3.0)), 14, 3, m, .004, soft=60)
        # tabard front and back with a gold cross and border
        for q in (-1, 1):
            def tab(u, v, q=q):
                x = (u-.5)*(.2+.07*v)
                z = 1.03-.55*v-(.035*(1-abs(2*u-1)) if v > .8 else 0)*(v-.8)/.2
                return x*(-q), .008+q*(.148+.055*v+.012*math.sin(u*11+v*3)*v-.12*abs(u-.5)**2), z
            sheet(tab, 22, 14, b, .006, soft=80)
            tube([tab(0, v) for v in np.linspace(0, 1, 12)]+[tab(u, 1) for u in np.linspace(.05, .95, 13)]+[tab(1, v) for v in np.linspace(1, 0, 12)], .0068, 'cloth#d8aa3a', 7, 0)
            if q < 0:
                for P, wd in (([(.5, v) for v in np.linspace(.3, .82, 10)], .017), ([(u, .47) for u in np.linspace(.24, .76, 10)], .017)):
                    tube([tuple(A(tab(*p))+[0, -.006, 0]) for p in P], wd, 'cloth#d8aa3a', 8, 0, flat=.2)
        # sun cross on the breast, belt with a square buckle
        extr([(-.012, -.055), (.012, -.055), (.012, -.012), (.04, -.012), (.04, .012), (.012, .012), (.012, .05), (-.012, .05), (-.012, .012), (-.04, .012), (-.04, -.012), (-.012, -.012)], .014, (0, -.147, 1.3), g, b=.003); torus(.03, .004, (0, -.149, 1.3), g, axis='y', seg=26, seg2=6); ball(.011, (0, -.156, 1.3), 'gem#3a9af0', s=(1, .6, 1), seg=16, rows=9)
        wrap([(1.05, .168, .123), (1.015, .172, .127)], 'leather#4a2c18', 0, 360, 44, 3, .006); extr(rrect(.06, .046, .008, 3), .012, (0, -.138, 1.032), g, b=.003, holes=[rrect(.036, .024, .004, 2)])
        # cape hung from the shoulders
        wrap([(1.45, .15, .1, .02), (1.42, .2, .125, .02), (1.3, .215, .165, .03), (.9, .245, .215, .05), (.45, .29, .265, .07), (.16, .32, .29, .08)], b, 112, 248, 64, 26, .007, 15, .02, 1.3, mat_edge='cloth#d8aa3a', edge=.0078)
        for s in sides():
            lathe([(0, 0), (.024, 0), (.026, .005), (.014, .011), (0, .012)], (s*.135, -.092, 1.425), g, 24, rot=(70, 0, s*30))
        tube([(-.135, -.1, 1.422), (-.06, -.135, 1.4), (0, -.143, 1.392), (.06, -.135, 1.4), (.135, -.1, 1.422)], .004, g, 7, 5)
        torus(.0885, .006, (0, c[1]+.006, c[2]+.062), g, seg=44, seg2=8, rot=(-6, 0, 0)); ball(.012, (0, c[1]-.094, c[2]+.074), 'gem#3a9af0', s=(1, .6, 1.2), seg=14, rows=8)
        # war hammer
        x, y = r[0], r[1]
        with at(x, y, 0):
            lathe([(0, .03), (.014, .036), (.02, .06), (.014, .085), (.0145, .1), (.0145, 1.45), (0, 1.45)], m='walnut', seg=20); grip(.0165, .3, (0, 0, 1.0), 'leather#3a2214', 14)
            for z in (.095, .97, 1.32, 1.47):
                lathe([(.0145, -.012), (.021, -.01), (.024, 0), (.021, .01), (.0145, .012)], (0, 0, z), g, 22)
            with at(0, 0, 1.58, (0, 0, 24)):
                rbox(.13, .1, .13, (0, 0, -.065), m, r=.012)
                for s in sides():
                    loft([[(s*x_, yy*q, zz*q) for yy, zz in rrect(2, 2, .35, 3)] for x_, q in ((.06, .042), (.085, .05), (.1, .068), (.165, .074), (.18, .066), (.182, .05))], m, soft=30)
                    for q in sides():
                        extr(star(4, .03, .009), .006, (s*.135, q*.0745, 0), g, b=.001)
                        with aim((0, q*.052, 0), (0, q, 0)):
                            lathe([(.0, 0), (.036, 0), (.036, .006), (.026, .009), (0, .006)], m=g, seg=28); ball(.021, (0, 0, .006), 'gem#3a9af0', s=(1, 1, .5), seg=22, rows=10)
                lathe([(0, .06), (.03, .06), (.024, .085), (.012, .11), (0, .15)], m=g, seg=22)


@asset('characters', 'bard-lute-player', CH+' rhythm-action', 'human musician feather hat', 36000)
def _():
    k, cr, gd = 'cloth#2f5a4a', 'cloth#e8dcc0', 'cloth#c8983a'
    AR = (((-.29, -.05, 1.15), (-.115, -.235, 1.095)), ((.295, -.065, 1.17), (.325, -.265, 1.285)))
    L = [((-.105, -.03, .51), (-.115, .02, .095)), ((.14, -.075, .515), (.185, -.03, .095))]
    h, c, r, l = body(1.74, .95, '#dda883', top='#7e2442', low='#2f5a4a', shoe='#6a4426', arms=AR, feet=L, grips=(None, (.9, -.1, .45)), curl=(.5, .72), shaft=.2, cuffs='#8a5a30', hem=.11, belt='#8a5a2a',
                      hair='#6a3a1c', hs='bob', eye='#3a6a3a', grin=1., stubble='#b07a5c')
    with at(s=h):
        # slashed puff sleeves
        for i, (e, w_) in enumerate(AR):
            s = (-1, 1)[i]
            a, b = A((s*.18, .012, 1.405)), A(e)
            q = a+(b-a)*.34
            d = unit(b-a)
            with aim(tuple(q), tuple(d)):
                R = []
                n = 60
                an = np.arange(n)*TAU/n
                for z, r_ in ((-.075, .05), (-.05, .08), (-.01, .092), (.035, .086), (.07, .06), (.08, .052)):
                    R.append(np.c_[r_*(1+.075*np.cos(an*10))*np.cos(an), r_*(1+.075*np.cos(an*10))*np.sin(an), np.full(n, z)])
                loft(R, 'cloth#7e2442', sm=2, soft=75, caps=False)
                for j in range(10):
                    with at(rot=(0, 0, 36*j+18)):
                        tube([(.052, 0, -.066), (.078, 0, -.045), (.0885, 0, -.005), (.082, 0, .035), (.056, 0, .068)], [.003, .009, .012, .009, .003], cr, 8, 4, flat=.6)
                torus(.054, .007, (0, 0, .078), gd, seg=30, seg2=6)
            sleeve(tuple(A(w_)-(A(w_)-b)*.2), w_, [(0, .046), (.5, .056), (1, .072), (1.05, .07), (.6, .05)], cr, 40)
        # doublet facing: buttons, braid and peplum tabs
        for i in range(8):
            z = 1.4-.05*i
            y = -np.interp(z, [1.0, 1.1, 1.3, 1.42], [.108, .1, .1, .085])
            ball(.0085, (0, y-.004, z), 'gold', s=(1, .7, 1), seg=14, rows=8); tube([(-.045, y+.008, z+.008), (-.02, y-.002, z), (.02, y-.002, z), (.045, y+.008, z+.008)], .003, gd, 6, 4)
        # ruffled collar and short cape on one shoulder
        n = 120
        an = np.arange(n)*TAU/n
        w_ = np.sin(an*20)
        for z, r0, r1 in ((1.482, .07, .128), (1.5, .068, .118)):
            loft([np.c_[r0*np.sin(an), .012-r0*np.cos(an), z+.004*w_], np.c_[(r0+r1)/2*np.sin(an), .012-(r0+r1)/2*np.cos(an), z+.008*w_-.002], np.c_[r1*np.sin(an), .008-r1*np.cos(an)*.95, z+.013*w_-.008], np.c_[r1*np.sin(an), .008-r1*np.cos(an)*.95, z+.013*w_-.012], np.c_[(r0+r1)/2*np.sin(an), .012-(r0+r1)/2*np.cos(an), z+.008*w_-.006], np.c_[r0*np.sin(an), .012-r0*np.cos(an), z+.004*w_-.004]], cr, soft=80, caps=False)
        wrap([(1.475, .1, .09, .015), (1.44, .19, .115, .015), (1.36, .235, .15, .025), (1.1, .25, .185, .04), (.78, .28, .215, .055)], gd, 85, 262, 60, 20, .007, 13, .018, .6, mat_edge='cloth#7e2442')
        # hat: beret crown, turned brim, sweeping plume
        with at(c[0], c[1]+.018, c[2]+.062, (-8, 9, 0)):
            wr = lambda u, v: ((.088+.075*v)*math.cos(u*TAU)*(1+.0*v), (.1+.075*v)*math.sin(u*TAU), .004+.05*v**2*max(0, math.cos(u*TAU+.4))+.012*math.sin(u*TAU*2)*v)
            sheet(wr, 56, 7, k, .006, soft=75); tube([wr(u, 1) for u in np.linspace(0, 1, 57)[:-1]], .0045, gd, 6, 0, True)
            q = loft([[(r_*math.cos(a)*1.0+dx, r_*1.1*math.sin(a), z+.006*math.sin(3*a)*(z > .02)) for a in np.arange(40)*TAU/40] for z, r_, dx in ((0, .089, 0), (.03, .094, 0), (.065, .1, -.008), (.092, .082, -.018), (.103, .045, -.022), (.1, .012, -.02))], k, sm=2, soft=75)
            lathe([(.0905, .004), (.096, .008), (.096, .026), (.0935, .03)], m='leather#8a5a2a', seg=44); 
            P = path([(.09, -.03, .02), (.13, .02, .11), (.12, .1, .2), (.05, .2, .245), (-.02, .27, .2)], 30)
            tube(P, [.0032, .0024, .0012], 'bone#f4ecd8', 6, 0)
            sp = []
            for i in range(3, 30):
                d = unit(P[min(29, i+1)]-P[i-1])
                sd = unit(np.cross(d, (1, .3, 0)))
                for s in sides():
                    sp.append((P[i], unit(s*sd+d*.7), unit(np.cross(d, sd)), .062*math.sin(math.pi*min(1, (i+2)/32))**.6+.012, .0135, .35, .0))
            blades(sp, m='cloth', cols=('#e8dcc4', '#ffffff'), nu=4)
            ball(.013, (.094, -.034, .02), 'gem#d8304a', s=(.6, 1, 1), seg=14, rows=9); torus(.013, .003, (.097, -.034, .02), 'gold', axis='x', seg=18, seg2=5)
        # lute between the hands
        d = unit(l-r)
        o = r+A((.0, -.018, -.012))
        up = unit(np.cross(d, (0, 1, 0)))
        from batch_04_lib import frame, within
        n_ = unit(np.cross(up, d))
        F_ = np.eye(4)
        fw = A((0, -1, 0))-d*(A((0, -1, 0)) @ d)
        fw = unit(fw)
        F_[:3, 0], F_[:3, 1], F_[:3, 2], F_[:3, 3] = d, -fw, np.cross(d, -fw), o
        with within(F_):               # local X along the neck, -Y out of the soundboard
            pr = [(-.205, .02), (-.2, .06), (-.17, .108), (-.1, .143), (-.02, .142), (.07, .1), (.14, .055), (.185, .03)]
            pr = spline(pr, 4)
            nr = 11
            an = np.linspace(0, math.pi, nr*3+1)
            R = []
            for x, w in pr:
                k_ = 1-.03*np.abs(np.sin(an*nr))*0
                R.append([(x, w*.95*math.sin(a)*(1-.022*(abs(((a/math.pi*nr) % 1)-.5)*2)**4), w*math.cos(a)) for a in an]+[(x, -.002, w*t) for t in (-.6, 0, .6)])
            p = loft(R, 'wood', soft=30)
            paint(p, lambda V: ramp((np.floor(np.arctan2(V[:, 1], V[:, 2])/math.pi*nr) % 2)*.9, '#7a4420', '#b97c40'))
            face = A([(x, w) for x, w in pr]+[(x, -w) for x, w in pr[::-1]])
            extr(face, .005, (0, -.004, 0), 'wood#d6a85e', b=.0012)
            for q in (.0385, .034, .029):
                torus(q, .0016, (-.02, -.0068, 0), 'walnut', axis='y', seg=36, seg2=5)
            lathe([(0, 0), (.031, 0), (.031, .0008), (0, .001)], (-.02, -.0066, 0), 'black', 30, rot=(90, 0, 0))
            for i in range(6):
                a = i*TAU/6
                tube([(-.02+.03*math.cos(a+t)*q, -.0078, .03*math.sin(a+t)*q) for t, q in ((0, 1), (.5, .55), (1.05, 1))], .0014, 'wood#b8803e', 5, 3)
            rbox(.02, .008, .1, (-.135, -.0095, -.05), 'ebony', r=.003)
            extr([(.13, -.021), (.47, -.0165), (.47, .0165), (.13, .021)], .017, (0, .002, 0), 'walnut', b=.004); extr([(.12, -.02), (.47, -.0158), (.47, .0158), (.12, .02)], .003, (0, -.0085, 0), 'ebony', b=0)
            for i in range(8):
                rod((.16+.3*(1-.89**i)*1.55, -.0105, -.02), (.16+.3*(1-.89**i)*1.55, -.0105, .02), .0013, 'brass', seg=6)
            with at(.468, .0, 0, (0, 0, 62)):          # bent-back pegbox
                extr([(0, -.017), (.13, -.012), (.13, .012), (0, .017)], .018, (0, 0, 0), 'walnut', b=.004)
                for i in range(6):
                    for s in ((1 if i % 2 else -1),):
                        rod((.016+.018*i, 0, 0), (.016+.018*i, 0, s*.036), .0028, 'ebony', seg=8); ball(.008, (.016+.018*i, 0, s*.041), 'ebony', s=(.45, 1, 1), seg=10, rows=6)
            for i in range(6):
                rod((-.135, -.019, (i-2.5)*.0095), (.468, -.012, (i-2.5)*.0048), .0007, 'gold', seg=4)
        tube([tuple(o-d*.19+A((0, .03, 0))), (-.17, .06, 1.2), (-.12, .13, 1.4), (.03, .11, 1.485), (.13, .0, 1.47), tuple(o+d*.2+A((0, .02, .02)))], .009, 'leather#8a5a2a', 8, 6, flat=.3)
        pouch(.07, .04, .08, (-.13, -.085, .87), -38)


@asset('characters', 'barbarian-fur-axe', CH+' loot-action-rpg action-roguelite', 'human warrior strong tribal', 42000)
def _():
    sk = '#c08058'
    AR = (((-.4, .02, 1.18), (-.49, -.14, 1.11)), ((.385, .03, 1.15), (.40, -.12, .95)))
    L = [((s*.14, -.045, .51), (s*.175, .015, .095)) for s in sides()]
    h, c, r, l = body(1.92, 1.25, sk, top=sk, low='#5a4230', shoe='#4a3222', m='skin', lm='leather', arms=AR, feet=L, grips=(UPV, None), curl=(.9, .72), sleeve='none', muscle=1.25, chest=.03, shaft=.26, cuffs='#6a5240', belt='#3a2416', laces=False,
                      hair='#8a3216', hs='long', beard=('#8a3216', 1.6, 'full'), brow='#6a2410', jaw=1.12, old=1.3, eye='#4a7a9a')
    g = np.random.default_rng(6)

    def fur(P, n, L_, w, cols, out=.55, seed=1, spread=.5):
        """Shaggy pelt: overlapping locks hanging from points (p, normal)."""
        sp = []
        for p, q in P:
            for _ in range(n):
                q_ = unit(q+g.normal(0, spread, 3)*[1, 1, .3])
                sp.append((A(p)+g.normal(0, .012, 3), unit(q_*out+[0, 0, -1]), q_, L_*g.uniform(.75, 1.2), w*g.uniform(.8, 1.2), .25, .0))
        C, U, N, L2, W = (A([q[k] for q in sp]) for k in range(5))
        t = g.uniform(0, 1, len(sp))[:, None]
        cards(C, U, N, L2*1.1, W*2.4, 'furs#ffffff', A(lin(cols[0]))*(1-t)+A(lin(cols[1]))*t, .35)
    with at(s=h):
        # navel, chest line and scars painted as raised strokes
        # wolf-pelt mantle
        wrap([(1.49, .1, .1, .03), (1.46, .21, .135, .03), (1.38, .29, .17, .035), (1.3, .3, .185, .045)], 'fur#4a382a', 52, 308, 48, 8, .02)
        P = []
        for t, r0, r1, z in ((0, .12, .1, 1.505), (1, .2, .135, 1.485), (2, .265, .165, 1.445), (3, .3, .185, 1.38)):
            for a in np.radians(np.linspace(48, 312, 14+4*t)):
                P.append(((r0*math.sin(a), .035-r1*math.cos(a), z), unit((math.sin(a), -math.cos(a), .3))))
        fur(P, 4, .13, .032, ('#3a2a20', '#a08468'))
        skull((.0, -.17, 1.355), .3, 0)
        tube([(-.2, -.12, 1.4), (-.08, -.165, 1.37), (.08, -.165, 1.37), (.2, -.12, 1.4)], .008, 'leather#3a2416', 8, 4)
        for i in range(7):
            q = (i-3)
            if q:
                lathe([(0, 0), (.007, .004), (.005, .022), (0, .04)], (q*.028, -.171+.0035*q*q*.9, 1.366), 'bone', 10, rot=(180, 0, 0))
        # kilt of furs over leather straps, big belt
        P = [(((.19+.006*k)*math.sin(a), .012-(.142+.006*k)*math.cos(a), .945-.03*k), unit((math.sin(a), -math.cos(a), .2))) for k in (2, 1, 0) for a in np.arange(24)*TAU/24+k*.14]
        fur(P, 5, .25, .042, ('#4a3626', '#b0906c'), .4, spread=.25)
        wrap([(1.035, .178, .128, .01), (.985, .184, .134, .01), (.94, .182, .134, .01)], 'leather#4a2c18', 0, 360, 52, 5, .008, mat_edge='leather#2c1a0e')
        for a in np.arange(14)*TAU/14+.22:
            p = (.186*math.sin(a), .01-.137*math.cos(a), .987)
            rivet(p, (math.sin(a), -math.cos(a), 0), .008, 'iron')
        with at(0, -.133, .985):
            lathe([(0, 0), (.05, 0), (.053, .006), (.046, .012), (.04, .008), (0, .008)], m='bronze', seg=36, rot=(90, 0, 0)); extr(star(6, .034, .014), .006, (0, -.012, 0), 'gold', b=.002)
        for x in (-.1, .1):
            sheet(lambda u, v: (x+(u-.5)*.055, -.142-.05*v, .955-.3*v+.0*u), 5, 9, 'leather#5a3620', .007)
            for i in range(5):
                rivet((x, -.151-.05*(.12+.19*i), .955-.3*(.12+.19*i)), (0, -1, .1), .007, 'iron')
        # bracers, arm rings, fur boot tops with cross binding
        for i, (e, w_) in enumerate(AR):
            sleeve(e, w_, [(.3, .056), (.36, .06), (.9, .047), (.98, .05), (1.0, .046)], 'leather#4a2c18', 32)
            for t in (.42, .62, .82):
                with aim(tuple(A(e)+(A(w_)-A(e))*t), tuple(A(w_)-A(e))):
                    torus(.0585-.0125*(t-.3)/.6, .005, m='iron', seg=28, seg2=6)
            sh = A((math.copysign(.232, e[0]), .012, 1.398))
            with aim(tuple(sh+(A(e)-sh)*.72), tuple(A(e)-sh)):
                torus(.073, .008, m='bronze', seg=32, seg2=8)
        for k_, a_ in L:
            p0 = A(k_)+(A(a_)-A(k_))*.3
            P = [((p0[0]+.062*math.sin(a), p0[1]-.062*math.cos(a), p0[2]), unit((math.sin(a), -math.cos(a), .4))) for a in np.arange(14)*TAU/14]
            fur(P, 4, .1, .03, ('#4a3626', '#b89a78'), .5)
            for s in sides():
                t = np.linspace(.42, .95, 40)
                R = np.interp(t, [.42, .95], [.063, .052])
                an = s*(t*17)
                q = A(k_)+(A(a_)-A(k_))*t[:, None]
                tube(q+np.c_[R*np.sin(an), -R*np.cos(an), 0*t], .0055, 'leather#2c1a0e', 6, 0, flat=.6)
        # braids in the beard
        for s in sides():
            P = path([(s*.03, c[1]-.088, c[2]-.13), (s*.036, c[1]-.095, c[2]-.2), (s*.034, c[1]-.085, c[2]-.27)], 24)
            twist(P, .011, 'hair#8a3216', turns=4, n=30, strands=3, seg=5); torus(.012, .004, tuple(P[-3]), 'gold', seg=14, seg2=5)
        # great axe with etched twin blades
        with at(r[0], r[1], 0):
            lathe([(0, .02), (.016, .03), (.022, .05), (.016, .075), (.0155, .1), (.017, .8), (.0155, 1.72), (0, 1.72)], m='wood#5a3a22', seg=20); grip(.018, .34, (0, 0, .94), 'leather#2c1a0e', 16); grip(.018, .2, (0, 0, .3), 'leather#2c1a0e', 10)
            for z in (.07, 1.36, 1.7):
                lathe([(.0155, -.014), (.024, -.011), (.024, .011), (.0155, .014)], (0, 0, z), 'iron', 20)
            with at(0, 0, 1.54, (0, 0, 28)):
                for s in sides():
                    t = np.linspace(-1, 1, 15)
                    edge = [(s*(.235-.035*abs(q)**2.2+.0), .2*q) for q in t]
                    root = [(s*.03, .055), (s*.075, .045), (s*.12, .1)][::1]
                    o = edge+[(s*.145, .125), (s*.08, .05), (s*.018, .055), (s*.018, -.055), (s*.08, -.05), (s*.145, -.125)]
                    V, F = [], []
                    n = len(o)
                    for yy, k in ((-.0008, 1), (-.011, .8), (.011, .8), (.0008, 1)):
                        for i, (x_, z_) in enumerate(o):
                            if k < 1 and i < 15:
                                x_, z_ = x_-s*.032, z_*.86
                            V.append((x_, yy if i < 15 or k < 1 else yy*12, z_))
                    extr(o[15:]+[(s*(.2-.03*abs(q)**2.2), .172*q) for q in t], .022, (0, 0, 0), 'steel#8f959c', b=.004)
                    loft([[(x_, 0, z_), (x_-s*.034, -.0105, z_*.87), (x_-s*.034, .0105, z_*.87)] for x_, z_ in edge], 'steel#e0e4e8', soft=20)
                    for q in sides():
                        tube([(s*.06, q*.0125, .02), (s*.11, q*.0125, .045), (s*.15, q*.0125, .02), (s*.13, q*.0125, -.02), (s*.095, q*.0125, -.012)], .0026, 'gold', 6, 5); torus(.012, .0024, (s*.165, q*.0118, .062), 'gold', axis='y', seg=16, seg2=5)
                rbox(.062, .052, .15, (0, 0, -.075), 'iron', r=.012)
                for q in sides():
                    ball(.016, (0, q*.027, 0), 'gem#c8302a', s=(1, .5, 1), seg=16, rows=9)
                lathe([(0, .07), (.018, .07), (.016, .1), (0, .19)], m='iron', seg=16)
            for i in range(3):          # feathers and beads tied at the head
                tube([(.018, 0, 1.38), (.04+.012*i, -.02, 1.34), (.045+.014*i, -.025, 1.27-.02*i)], .0022, 'leather#3a2416', 5, 3); ball(.008, (.045+.014*i, -.025, 1.27-.02*i), 'gloss'+('#c8302a', '#e8c050', '#2a7a8a')[i], seg=10, rows=6)
                leaf(.12, .026, (.045+.014*i, -.025, 1.262-.02*i), 'bone#d8c8a8' if i % 2 else 'bone#5a4a40', (0, 84, -30+20*i), t=.0008)


@asset('characters', 'queen-royal-gown', CH+' visual-novel grand-strategy', 'human crown throne regal', 36000)
def _():
    p, g, iv = 'velvet#5c1c74', 'gold', 'cloth#efe2c4'
    AR = (((-.262, -.02, 1.135), (-.25, -.2, 1.14)), ((.25, .0, 1.13), (.1, -.185, 1.03)))
    h, c, r, l = body(1.72, .94, '#8a5a3c', top='#5c1c74', robe='#5c1c74', shoe='#c8a040', fem=True, arms=AR, grips=((0, 0, 1.), None), curl=(.86, .3), belt=None, laces=False,
                      hair='#1c1410', hs='bun', eye='#4a2c14', brow='#1c1410', lips='#a83a44', jaw=.95, grin=.45)
    with at(s=h):
        # skirt: broad organ folds, ivory front panel, jewelled hem
        f = wrap([(1.03, .118, .088, .008), (.97, .17, .135, .012), (.75, .27, .235, .03), (.4, .37, .345, .05), (.05, .44, .43, .07)], p, 24, 336, 150, 30, .007, 19, .022, .4, mat_edge=g, edge=.007)
        fr = wrap([(1.02, .116, .087, .008), (.97, .162, .128, .012), (.75, .255, .222, .03), (.4, .352, .33, .05), (.05, .42, .412, .07)], iv, -30, 30, 40, 24, .006, 26, .006, 1.)
        for i in range(8):
            v = .12+.1*i
            for u in np.linspace(.2, .8, 3+(i % 2)):
                q = A(fr(u, v))+[0, -.008, 0]
                with at(*q, rot=(-26*(v > .1), 0, 0)):
                    for a in range(4):
                        leaf(.018, .011, (0, 0, 0), 'gold', (90, 45+90*a, 0), t=.001, n=2)
                    ball(.0045, (0, -.002, 0), 'gem#d8304a', seg=9, rows=6)
        for u in np.linspace(0, 1, 60):
            ball(.0075, tuple(A(f(u, .955))*[1.018, 1.018, 1]), 'gloss#f8f2e6', seg=8, rows=6)
        # corset with boning, gold lacing, girdle with a pendant chain
        co = wrap([(1.36, .128, .115, .0), (1.3, .142, .13, .0), (1.2, .124, .1, .004), (1.1, .112, .087, .006), (1.03, .122, .092, .008)], 'velvet#481460', 0, 360, 72, 16, .006, mat_edge=g, edge=.0045)
        for i in range(12):
            u = (i+.5)/12
            tube([tuple(A(co(u, v))*[1.02, 1.03, 1]) for v in np.linspace(.03, .97, 10)], .0028, g if i in (0, 11) else 'cloth#6a2a84', 6, 0)
        laces(co, .96, .04, .12, .9, 6, g, .002)
        wrap([(1.05, .124, .096, .008), (1.02, .132, .104, .008)], g, 0, 360, 50, 3, .006)
        for i in range(14):
            a = i*TAU/14
            ball(.0085, (.134*math.sin(a), .008-.106*math.cos(a), 1.035), 'gem#d8304a' if i % 2 else 'gem#3a8ad8', s=(1, 1, 1.1), seg=10, rows=7)
        chain((0, -.105, 1.02), (0, -.215, .7), .022, .0024, g) ; lathe([(0, 0), (.016, .012), (.02, .026), (.01, .04), (0, .044)], (0, -.222, .655), g, 20); ball(.012, (0, -.24, .68), 'gem#d8304a', seg=14, rows=9)
        # bell cuffs with lace
        for e, w_ in AR:
            d = unit(A(w_)-A(e))
            with aim(tuple(A(w_)-d*.1), tuple(d)):
                n = 72
                a = np.arange(n)*TAU/n
                rr = lambda q, k: np.c_[q*(1+k*np.sin(a*9))*np.cos(a), q*(1+k*np.sin(a*9))*np.sin(a)]
                loft([np.c_[rr(.043, 0), np.full(n, 0)], np.c_[rr(.052, .03), np.full(n, .05)], np.c_[rr(.082, .09), np.full(n, .115)], np.c_[rr(.078, .09), np.full(n, .113)], np.c_[rr(.047, .03), np.full(n, .05)]], p, sm=2, soft=80, caps=False)
                P = np.c_[rr(.0805, .09), np.full(n, .116)]
                tube(P, .0035, g, 6, 0, True); torus(.046, .005, (0, 0, -.004), g, seg=28, seg2=6)
                loft([np.c_[rr(.05, .06), np.full(n, .06)], np.c_[rr(.07, .14), np.full(n, .135)], np.c_[rr(.067, .14), np.full(n, .133)]], iv, soft=80, caps=False)
        # ermine mantle, standing lace collar, train
        q = wrap([(1.48, .085, .075, .02), (1.44, .165, .105, .015), (1.38, .215, .14, .012), (1.27, .235, .165, .012)], 'fur~.6#f4efe4', 24, 336, 80, 10, .014, 17, .005, 0)
        fur(.045, n=700, w=.7, lift=.3)
        for i in range(44):
            v, u = .35+.55*((i*.37) % 1), (i+.5)/44
            with at(*tuple(A(q(u, v))*[1.1, 1.1, 1])):
                a = math.radians(24+312*u)
                lathe([(0, 0), (.005, -.004), (.004, -.018), (0, -.034)], m='fur#16120f', seg=7)
        tr = wrap([(1.44, .16, .11, .02), (1.36, .2, .155, .025), (1.0, .235, .25, .05), (.5, .36, .46, .08), (.12, .48, .68, .12), (.03, .52, .8, .14)], 'velvet#8a1c34', 118, 242, 80, 30, .008, 17, .024, 2., mat_edge='fur#f4efe4', edge=.02)
        def ruff(u, v):
            a = math.radians(62+236*u)
            R = .07+.085*v
            return R*math.sin(a), .03-R*math.cos(a)*1.0, 1.475+.155*v**.8*(1+.05*math.sin(u*TAU*14)*v)*(1-.35*abs(2*u-1)**3)
        sheet(ruff, 84, 8, iv, .003, soft=80); tube([ruff(u, 1.01) for u in np.linspace(0, 1, 85)], .0055, g, 6, 0)
        for i in range(17):
            tube([ruff((i+.5)/17, v) for v in np.linspace(.05, .96, 6)], .0034, g, 6, 0)
        # pearls and pendant
        for i in range(25):
            a = -1.25+2.5*i/24
            ball(.0066, (.085*math.sin(a), -.018-.07*math.cos(a), 1.475-.052*math.cos(a)), 'gloss#fbf6ec', seg=10, rows=7)
        with at(0, -.1, 1.395, (-10, 0, 0)):
            lathe([(0, 0), (.02, 0), (.021, .004), (.015, .007), (0, .007)], m=g, seg=24, rot=(90, 0, 0)); ball(.014, (0, -.007, 0), 'gem#d8304a', s=(1, .6, 1.2), seg=18, rows=11)
        for s in sides():
            tube([(s*.083, c[1]+.012, c[2]-.05), (s*.084, c[1]+.01, c[2]-.066)], .0014, g, 5, 0); ball(.0075, (s*.084, c[1]+.01, c[2]-.074), 'gem#d8304a', s=(1, 1, 1.4), seg=12, rows=8)
        # crown: arched, with fleurons, velvet cap and gems
        with at(0, c[1]+.016, c[2]+.088, (-5, 0, 0)):
            lathe([(.078, -.004), (.086, -.004), (.088, 0), (.086, .006), (.087, .02), (.09, .026), (.086, .03), (.08, .03), (.078, -.004)], m=g, seg=56); blob(.076, (0, 0, .03), 'cloth#8a1c34', (1, 1, .75), n=.06, freq=5, sub=3)
            for i in range(16):
                a = i*TAU/16-math.pi/2
                ball(.0062, (.0885*math.cos(a), .0885*math.sin(a), .013), 'gem#d8304a' if i % 2 else 'gem#3ab06a', s=(1, 1, 1.2), seg=10, rows=7)
            for i in range(8):
                a = i*TAU/8-math.pi/2
                with at(.0865*math.cos(a), .0865*math.sin(a), .028, (0, 0, math.degrees(a)+90)):
                    if i % 2 == 0:
                        for t in (-48, 0, 48):
                            leaf(.05 if t == 0 else .032, .02, (0, 0, .004), g, (90, -90+t, 0), t=.0028, n=3, droop=-.12)
                        ball(.0065, (0, -.004, .016), 'gem#3a8ad8', seg=10, rows=7); ball(.0055, (0, 0, .058), 'gloss#fbf6ec', seg=10, rows=7)
                        tube([(0, 0, .03), (0, .012, .07), (0, .045, .088), (0, .0865, .076)], .0036, g, 7, 5)
                    else:
                        lathe([(0, 0), (.005, 0), (.0035, .018), (0, .02)], m=g, seg=10); ball(.0062, (0, 0, .024), 'gloss#fbf6ec', seg=10, rows=7)
            ball(.013, (0, 0, .112), g, seg=20, rows=12); extr([(-.004, -.002), (.004, -.002), (.004, .008), (.012, .008), (.012, .015), (.004, .015), (.004, .026), (-.004, .026), (-.004, .015), (-.012, .015), (-.012, .008), (-.004, .008)], .005, (0, 0, .125), g, b=.001)
        # sceptre
        with at(r[0], r[1], r[2]):
            lathe([(0, -.36), (.012, -.355), (.016, -.34), (.009, -.32), (.008, -.1), (.011, -.09), (.011, .09), (.008, .1), (.0075, .3), (.014, .31), (.018, .325), (.012, .34), (.02, .36), (0, .362)], m=g, seg=24)
            for i in range(4):
                with at(rot=(0, 0, 90*i)):
                    tube([(.016, 0, .355), (.042, 0, .39), (.038, 0, .43), (0, 0, .452)], .0034, g, 7, 5)
            ball(.03, (0, 0, .4), 'gem#d8304a', seg=24, rows=16); ball(.011, (0, 0, .462), g, seg=14, rows=9); extr(star(4, .024, .007), .006, (0, 0, .49), g, b=.001)


@asset('characters', 'dwarf-miner-pickaxe', CH+' dungeon-crawler colony-sim', 'fantasy beard helmet', 40000)
def _():
    from batch_04_lib import head
    AR = (((-.46, -.03, 1.12), (-.4, -.3, 1.08)), ((.45, .0, 1.12), (.43, -.24, 1.02)))
    L = [((s*.175, -.05, .5), (s*.21, .01, .095)) for s in sides()]
    h, c, r, l = body(1.22, 1.62, '#d89a78', top='#a8552a', low='#4a4036', shoe='#3a281a', arms=AR, feet=L, grips=(UPV, (0, -1, 0)), curl=(.9, .82), sleeve='short', muscle=.9, belly=.13, shaft=.22, cuffs='#7a5a38', belt=None, headed=False, laces=False)
    with at(s=h):
        c = A((0, -.05, 1.66))
        head(c, 1.5, '#d89a78', hair='#b8561c', hs='bob', beard=('#b8561c', 2.3, 'full'), brow='#a04814', eye='#3a6a8a', jaw=1.2, old=1.5, grin=.6, hat=.08)
        # plaited beard ends with rings, big nose already in the sculpt
        for x in (-.05, .05):
            P = path([(x, -.185, 1.38), (x*1.1, -.225, 1.26), (x*1.0, -.235, 1.13)], 26)
            twist(P, .024, 'hair#b8561c', turns=3.5, n=34, strands=3, seg=6); torus(.026, .008, tuple(P[-5]), 'gold', seg=20, seg2=7); blob(.022, tuple(P[-1]), 'hair#b8561c', (1, 1, 1.5), n=.2, sub=2)
        # brass helm: ribbed dome, riveted brow, lamp, cheek guards
        with at(0, c[1]+.03, c[2]+.085, (-5, 0, 0)):
            lathe([(.142, -.012), (.158, -.01), (.16, .02), (.15, .055), (.122, .1), (.075, .134), (.02, .148), (0, .149)], m='brass', seg=56, sm=1, soft=60); lathe([(.156, -.018), (.176, -.014), (.18, -.004), (.176, .012), (.158, .016)], m='iron', seg=56)
            for a in (0, 90):
                with at(rot=(0, 0, a)):
                    tube([(0, -.162, .014), (0, -.148, .062), (0, -.1, .118), (0, 0, .153), (0, .1, .118), (0, .148, .062), (0, .162, .014)], .013, 'iron', 9, 5, flat=.5)
            rivet_ring(20, .178, .0, .006, 'brass'); lathe([(0, .148), (.02, .15), (.022, .16), (.012, .172), (0, .176)], m='iron', seg=20)
            lamp((0, -.196, .055), (0, -1, .08), .042, 'brass', 'glow#fff0a8*2.2'); rbox(.05, .05, .05, (0, -.162, .032), 'iron', r=.01)
            for s in sides():
                with at(s*.156, -.01, -.01, (0, 0, s*90)):
                    extr([(-.04, 0), (.04, 0), (.03, -.09), (0, -.11), (-.026, -.085)], .009, m='brass', b=.003); rivet((0, -s*0-.006, -.03), (0, -1, 0), .007, 'iron')
        # leather apron with rivets, wide belt with a cast buckle
        wrap([(1.33, .17, .19, .0), (1.2, .22, .235, -.01), (1.05, .245, .262, -.012), (.9, .25, .245, -.005), (.66, .26, .24, .0)], 'leather#5a3822', -46, 46, 30, 18, .009, mat_edge='leather#3a2214', edge=.006)
        for s in sides():
            tube([(s*.12, -.175, 1.32), (s*.16, -.115, 1.44), (s*.155, .02, 1.5), (s*.1, .15, 1.38), (-s*.08, .19, 1.1)], .02, 'leather#3a2214', 8, 6, flat=.35); lathe([(0, 0), (.018, 0), (.016, .006), (0, .007)], (s*.12, -.19, 1.31), 'brass', 20, rot=(90, 0, 0))
        wrap([(1.02, .252, .262, -.01), (.95, .258, .262, -.01)], 'leather#2c1a10', 0, 360, 56, 4, .012, mat_edge='leather#4a2c18')
        extr(rrect(.13, .1, .02, 4), .022, (0, -.285, .985), 'gold', b=.006); extr(rrect(.09, .062, .012, 4), .01, (0, -.298, .985), 'iron', b=.003); ball(.02, (0, -.302, .985), 'gem#3ac0e0', s=(1, .5, 1), seg=18, rows=10)
        pouch(.1, .06, .11, (-.2, -.2, .83), -42); pouch(.09, .055, .1, (.22, -.18, .84), 48)
        for i, (e, w_) in enumerate(AR):
            sleeve(e, w_, [(.45, .066), (.5, .07), (.92, .054), (1, .06), (1.02, .054)], 'leather#5a3822', 32); d = A(w_)-A(e)
            for t in (.55, .9):
                with aim(tuple(A(e)+d*t), tuple(d)):
                    torus(.0685-.014*(t-.5)/.45, .006, m='brass', seg=28, seg2=6)
        for k_, a_ in L:
            lathe([(.075, 0), (.08, .02), (.076, .05), (.07, .06)], (k_[0], k_[1]-.004, k_[2]-.045), 'leather#7a5a38', 28); rbox(.075, .03, .09, (k_[0], k_[1]-.078, k_[2]-.04), 'iron', r=.012)
        # pickaxe with a forged head
        with at(r[0], r[1], 0, (0, 0, 0)):
            sweep(path([(0, 0, .42), (0, .004, .9), (0, -.002, 1.3), (0, 0, 1.68)], 16), lambda t, a: np.interp(t, [0, .06, .2, .85, 1], [.026, .021, .019, .021, .026]), 'wood#9a6a3a', 16, up=(0, 1, 0), flat=.8); grip(.0215, .26, (0, 0, .98), 'leather#3a2214', 11)
            with at(0, 0, 1.63, (0, 0, 24)):
                loft([[(xx*q, y, z+zz*q2) for xx, zz in rrect(2, 2, .4, 2)] for y, z, q, q2 in ((-.36, -.1, .0025, .003), (-.3, -.058, .012, .014), (-.18, -.012, .02, .023), (-.06, .012, .027, .032), (0, .015, .036, .042), (.06, .012, .027, .032), (.18, -.004, .021, .024), (.28, -.035, .03, .012), (.34, -.06, .046, .003))], 'steel#9a9fa6', sm=2, soft=40); rbox(.085, .09, .1, (0, 0, -.035), 'iron', r=.012)
                for s in sides():
                    rivet((s*.043, 0, .015), (s, 0, 0), .012, 'brass')
        # lantern
        with at(l[0], l[1], l[2]-.02):
            torus(.045, .0065, (0, 0, -.03), 'iron', axis='x', seg=26, seg2=7)
            with at(0, 0, -.32):
                lathe([(0, 0), (.066, 0), (.07, .008), (.066, .02), (.05, .026), (0, .026)], m='brass', seg=36); lathe([(.052, .15), (.07, .156), (.066, .17), (.04, .2), (.022, .212), (.02, .235), (0, .24)], m='brass', seg=36); lathe([(.045, .026), (.054, .05), (.055, .12), (.047, .15)], m='glass#f4e0a8', seg=32); flame(.075, .018, (0, 0, .04), 4)
                for i in range(4):
                    a = i*TAU/4+.4
                    tube([(.056*math.cos(a), .056*math.sin(a), .02), (.064*math.cos(a), .064*math.sin(a), .085), (.056*math.cos(a), .056*math.sin(a), .158)], .0035, 'iron', 7, 4)
        # basket of ore on the back
        with at(0, .33, .84):
            lathe([(0, 0), (.13, 0), (.15, .02), (.175, .2), (.19, .4), (.18, .4), (.165, .2), (.14, .03), (0, .03)], m='straw#8a6a3c', seg=44)
            for i in range(9):
                torus(.146+.0045*i, .0085, (0, 0, .03+.043*i), 'straw#a88450' if i % 2 else 'straw#7a5a30', seg=40, seg2=6)
            for i in range(12):
                a = i*TAU/12; tube([(.15*math.cos(a), .15*math.sin(a), .01), (.198*math.cos(a), .198*math.sin(a), .4)], .008, 'wood#7a5630', 6, 2)
            gg = np.random.default_rng(2)
            for i in range(11):
                a, q = i*2.4, .13*math.sqrt(i/11)
                rock(.1, .09, .08, (q*math.cos(a), q*math.sin(a), .39+gg.uniform(0, .03)), 'stone#5a5a60', (gg.uniform(0, 90),)*3)
                if i % 2:
                    for k in range(3):
                        crystal(.014, .075, (q*math.cos(a)+gg.uniform(-.03, .03), q*math.sin(a)+gg.uniform(-.03, .03), .42), 'gem'+('#3ac0e0', '#e04a7a', '#f0b030')[(i//2) % 3], (gg.uniform(-30, 30), gg.uniform(-30, 30), 0))


@asset('characters', 'firefighter-hose-helmet', 'job-simulator city-builder life-sim', 'human rescue uniform', 42000)
def _():
    t, rf, k = '#b8924a', 'glow#e6f05a*.45', 'leather#1c1c20'
    AR = (((-.29, -.02, 1.15), (-.15, -.255, 1.08)), ((.27, -.08, 1.16), (.1, -.33, 1.15)))
    L = [((-.115, -.03, .51), (-.14, .03, .095)), ((.14, -.09, .515), (.185, -.06, .095))]
    h, c, r, l = body(1.82, 1.1, '#d8a078', top=t, low=t, shoe='#1b1b1e', m='canvas', lm='canvas', arms=AR, feet=L, grips=((.62, -1, .18), (.62, -1, .18)), curl=(.85, .85), glove='#2a2a2e', hem=.2, belt=None, pads=.006, laces=False, shaft=.14, cuffs='#d8b030',
                      hair='#2a1c14', hs='short', eye='#4a5a3a', old=.5, stubble='#b8866a', hat=.06)
    with at(s=h):
        # reflective bands on coat, sleeves and legs
        for z, a, b in ((1.2, .168, .128), (1.03, .168, .128), (.84, .178, .142)):
            for m, d, q in ((rf, .024, .0), ('metal#c8ccd0', .009, .003)):
                wrap([(z+d, a+q, b+q, .006), (z-d, a+.002+q, b+.002+q, .006)], m, 0, 360, 48, 2, .004)
        for (e, w_) in AR:
            for q in (.45, .82):
                sleeve(tuple(A(e)+(A(w_)-A(e))*(q-.09)), tuple(A(e)+(A(w_)-A(e))*(q+.09)), [(0, .06-.007*q), (1, .058-.007*q)], rf, 26)
        for (k_, a_) in L:
            for q in (.35, .62):
                d = A(a_)-A(k_)
                sleeve(tuple(A(k_)+d*(q-.05)), tuple(A(k_)+d*(q+.05)), [(0, .075), (1, .073)], rf, 28)
            rbox(.095, .03, .13, (k_[0], k_[1]-.06, k_[2]-.05), k, r=.012)
        # coat front: storm flap, clasps, pockets, collar, radio
        tube([(.02, -.128, 1.42), (.022, -.142, 1.2), (.022, -.146, 1.0), (.022, -.162, .8)], .022, 'canvas#a8843e', 8, 4, flat=.25)
        for z in (1.36, 1.27, 1.12, .95):
            box(.055, .008, .014, (.022, -.15-.01*(z < 1), z), 'steel', b=.002); torus(.009, .0028, (.045, -.155-.01*(z < 1), z+.007), 'steel', axis='y', seg=14, seg2=5)
        for s in sides():
            pouch(.1, .035, .12, (s*.1, -.145, .865), s*24, 'canvas#a8843e', 'steel')
        wrap([(1.52, .075, .07, .012), (1.47, .095, .085, .01), (1.44, .11, .095, .01)], 'canvas#8a6a34', 14, 346, 40, 6, .008, mat_edge='canvas#6a5028')
        rbox(.05, .03, .1, (-.105, -.12, 1.27), 'plastic#17181b', r=.008); rod((-.09, -.12, 1.37), (-.09, -.12, 1.46), .005, 'black'); hose([(-.105, -.13, 1.37), (-.12, -.1, 1.45), (-.06, -.1, 1.49)], .005, 16)
        # helmet: ribbed shell, long rear brim, shield, visor, chin strap
        with at(0, c[1]+.016, c[2]+.06, (-3, 0, 0)):
            R = 'gloss#b81f18'
            q = loft([[(w*math.sin(a), -d*math.cos(a)+y, z) for a in np.arange(48)*TAU/48] for z, w, d, y in ((-.012, .1, .118, 0), (.03, .1, .118, 0), (.07, .086, .104, 0), (.1, .06, .076, 0), (.116, .03, .04, 0), (.12, .006, .008, 0))], R, sm=2, soft=70)
            def brim(u, v):
                a = u*TAU
                e = .022+.028*max(0, math.cos(a))+.085*max(0, -math.cos(a))**1.5
                return (.1+e*v)*math.sin(a), -(.118+e*v)*math.cos(a), -.008-.012*v-.05*v*v*max(0, -math.cos(a))+.0
            sheet(brim, 56, 6, R, .007, soft=70); tube([brim(u, 1) for u in np.linspace(0, 1, 57)[:-1]], .0055, 'black', 7, 0, True)
            for a in range(4):
                with at(rot=(0, 0, 45*a)):
                    tube([(0, -.114, .03), (0, -.1, .075), (0, -.055, .113), (0, 0, .123), (0, .055, .113), (0, .1, .075), (0, .114, .03)], .0055, R, 7, 5)
            extr([(-.035, 0), (.035, 0), (.042, .06), (.026, .088), (0, .1), (-.026, .088), (-.042, .06)], .008, (0, -.13, .008), 'leather#1c1c20', rot=(-16, 0, 0), b=.002)
            with at(0, -.136, .012, (-16, 0, 0)):
                extr(rrect(.06, .02, .004, 2), .003, (0, 0, .066), 'gold', b=.0008); text('7', .04, (0, 0, .016), 'gold', t=.004)
            for s in sides():
                lathe([(0, 0), (.013, 0), (.013, .008), (0, .01)], (s*.103, -.045, .0), 'black', 18, rot=(0, s*90, 0)); tube([(s*.1, -.02, -.02), (s*.088, -.045, -.1), (s*.03, -.09, -.172), (0, -.096, -.178)], .006, k, 7, 5, flat=.5)
        # breathing set: twin cylinders, harness, mask hose
        for s in sides():
            with at(s*.075, .215, .98):
                lathe([(0, 0), (.04, .002), (.064, .02), (.066, .05), (.066, .34), (.056, .375), (.03, .395), (.02, .4), (.02, .42), (0, .42)], m='gloss#e2b81c', seg=36, sm=1, soft=60); lathe([(.0665, .1), (.0675, .1), (.0675, .16), (.0665, .16)], m='black', seg=36); lathe([(0, .42), (.014, .42), (.014, .45), (.022, .452), (.022, .47), (0, .474)], m='brass', seg=18)
            tube([(s*.09, .13, 1.44), (s*.12, .0, 1.5), (s*.125, -.09, 1.43), (s*.125, -.142, 1.28), (s*.15, -.08, 1.1), (s*.13, .1, 1.05)], .019, k, 8, 6, flat=.35); box(.045, .012, .035, (s*.128, -.142, 1.25), 'steel', b=.003)
        rbox(.22, .035, .42, (0, .145, .98), 'plastic#1d1f23', r=.012); rod((-.075, .215, 1.43), (.075, .215, 1.43), .009, 'brass'); wrap([(1.075, .176, .137, .006), (1.045, .177, .138, .006)], k, 0, 360, 44, 2, .006); rbox(.05, .02, .04, (0, -.142, 1.04), 'steel', r=.006)
        hose([(.03, .22, 1.44), (.14, .12, 1.5), (.16, -.05, 1.42), (.1, -.15, 1.3)], .012, 44)
        # nozzle, coupling and hose looping to the ground
        d = unit(l-r)
        from batch_04_lib import within
        with aim(tuple(r-d*.1), tuple(d)):
            L_ = float(np.linalg.norm(l-r))
            lathe([(.0, 0), (.03, 0), (.034, .006), (.034, .035), (.03, .042), (.022, .05), (.02, .1), (.02, L_+.12), (.026, L_+.13), (.034, L_+.17), (.036, L_+.24), (.03, L_+.25), (.026, L_+.24), (.018, L_+.18), (0, L_+.18)], m='brass', seg=36)
            for i in range(10):
                box(.006, .008, .05, tuple(polar(.036, i*TAU/10, L_+.18)), 'gloss#b81f18', (0, 0, i*36), b=.001)
            knurl(.0355, .024, (0, 0, .02), 'chrome', 26); tube([(-.02, 0, L_*.5+.1), (-.06, 0, L_*.5+.12), (-.062, 0, L_*.5+.2), (-.02, 0, L_*.5+.22)], .007, 'steel', 8, 3)
        q = r-d*.11
        P = path([tuple(q), tuple(q-d*.12), (-.42, .02, .9), (-.5, .2, .42), (-.42, .42, .06), (-.1, .56, .035), (.3, .5, .035), (.48, .2, .035), (.38, -.12, .035), (.1, -.27, .035), (-.25, -.2, .035), (-.42, .06, .035), (-.36, .36, .1)], 90)
        p = sweep(P, lambda s, a: np.full_like(s, .0275), 'cloth#d6c49c', 14, soft=80); tube([tuple(v+[0, 0, .0275]) for v in P], .0035, 'cloth#b8281f', 5, 0)


@asset('characters', 'doctor-white-coat', 'life-sim job-simulator tycoon', 'human hospital medic', 36000)
def _():
    w, sc = 'cloth#eef1f3', '#3f98a8'
    AR = (((-.245, -.015, 1.135), (-.12, -.215, 1.12)), ((.262, .015, 1.135), (.262, -.075, .9)))
    h, c, r, l = body(1.72, .95, '#b07a50', top='#eef1f3', low='#2f4a5a', shoe='#e8eaec', fem=True, arms=AR, grips=((.2, -.1, 1.), None), curl=(.6, .4), belt=None, hair='#1c1614', hs='pony', eye='#3a2414', brow='#1c1410', lips='#a85a50', grin=.9)
    with at(s=h):
        wrap([(1.45, .07, .078, .008), (1.36, .12, .118, .006), (1.2, .12, .118, .006), (1.0, .13, .122, .008), (.86, .155, .132, .01)], 'cloth'+sc, -58, 58, 34, 18, .006, 5, .003, .7)
        # coat hanging open, lapels, sleeves over the arms
        f = wrap([(1.465, .075, .068, .014), (1.435, .15, .092, .012), (1.37, .176, .112, .01), (1.2, .15, .118, .008), (1.08, .148, .12, .008), (.9, .178, .145, .01), (.55, .205, .165, .018)], w, 24, 336, 90, 30, .008, 9, .008, .5, mat_edge='cloth#dfe4e8', edge=.0035)
        for i, (e, w_) in enumerate(AR):
            s = (-1, 1)[i]
            a = A((s*.162, .012, 1.402))
            sweep(path([tuple(a), tuple(a+(A(e)-a)*.5), e, tuple(A(e)+(A(w_)-A(e))*.5), tuple(A(w_)-(A(w_)-A(e))*.03)], 26), lambda t, q: np.interp(t, [0, .3, .5, 1], [.066, .06, .056, .047])*(1+.03*np.sin(t*55+3*np.cos(q))), w, 24, soft=80)
            sh = lambda u, v: (s*(.03+.055*math.sin(math.pi*min(1, v*.75+.2))*u+.028*v), -.075-.05*min(1, v*1.7)-.016*math.sin(math.pi*u)-.006, 1.475-.27*v+.03*u*(1-v))
            sheet(sh, 8, 14, w, .006, soft=70); tube([sh(1, v) for v in np.linspace(0, 1, 14)], .0022, 'cloth#d4dade', 5, 0)
            u = .13 if s > 0 else .87
            q = A(f(u, .7))
            with at(q[0], q[1], q[2]-.05, (0, 0, s*52)):
                extr(rrect(.1, .115, .012, 3), .006, (0, -.012, .05), w, b=.0015); box(.1, .009, .018, (0, -.013, .092), 'cloth#dfe4e8', b=.002)
        with at(*tuple(A(f(.075, .3))+[0, -.004, 0]), rot=(0, 0, 30)):      # breast pocket, pens, badge
            extr(rrect(.066, .07, .008, 3), .005, (0, -.008, 0), w, b=.001)
            for i, m in enumerate(('gloss#1f4fa8', 'gloss#c8281f', 'chrome')):
                rod((-.018+.012*i, -.0115, .0), (-.018+.012*i, -.0115, .052), .0036, m, seg=10); box(.0022, .002, .024, (-.018+.012*i, -.0155, .026), 'chrome', b=0)
        with at(*tuple(A(f(.925, .33))+[0, -.01, 0]), rot=(0, 0, -30)):
            extr(rrect(.052, .072, .005, 3), .004, m='plastic#f4f6f8', b=.0008); box(.052, .0015, .017, (0, -.0027, .017), 'plastic#2a6ab8', b=0); box(.02, .0012, .024, (-.012, -.0026, -.014), 'plastic#b07a50', b=0)
            for i in range(3):
                box(.018, .0012, .0032, (.012, -.0026, -.006-.008*i), 'black', b=0)
            rod((0, 0, .036), (0, 0, .05), .003, 'chrome')
        # stethoscope round the neck
        P = path([(-.052, -.125, 1.27), (-.07, -.108, 1.37), (-.076, -.03, 1.478), (-.045, .07, 1.5), (0, .085, 1.505), (.045, .07, 1.5), (.076, -.03, 1.478), (.072, -.112, 1.37), (.06, -.134, 1.24), (.05, -.137, 1.13)], 60)
        sweep(P, lambda t, a: np.full_like(t, .0068), 'rubber#1f3f6a', 10)
        for s in sides():
            tube([(-.052, -.126, 1.275), (-.052+s*.014, -.132, 1.24), (-.052+s*.03, -.134, 1.18), (-.052+s*.014, -.14, 1.125)], .0032, 'chrome', 8, 5); ball(.0065, (-.052+s*.012, -.141, 1.12), 'rubber#1b1c1e', seg=12, rows=8)
        with aim((.05, -.142, 1.105), (0, -1, .1)):
            lathe([(0, -.006), (.02, -.006), (.0245, 0), (.0245, .005), (.021, .009), (0, .008)], m='chrome', seg=32); lathe([(0, .0082), (.019, .0092), (0, .0096)], m='plastic#e8e8e4', seg=28)
        # trouser and shoe touches, watch
        # clipboard with chart
        with at(r[0]+.045, r[1]-.045, r[2]+.03, (18, 0, -14)):
            rbox(.2, .009, .28, (0, 0, -.12), 'wood#a06a3a', r=.004); extr(rrect(.18, .245, .004, 2), .003, (0, -.0058, .008), 'paper#fbfaf4', b=.0005)
            rbox(.085, .014, .024, (0, -.008, .132), 'chrome', r=.005); rod((-.04, -.012, .158), (.04, -.012, .158), .006, 'chrome')
            t = np.linspace(0, 1, 50)
            tube(np.c_[-.075+.15*t, np.full(50, -.0078), .082+.03*np.exp(-((t*4 % 1)-.5)**2*260)-.012*np.exp(-((t*4 % 1)-.62)**2*400)], .0009, 'gloss#c8281f', 4, 0)
            for i in range(7):
                box((.14, .11, .15, .09, .14, .12, .06)[i], .0008, .0036, (-.075+(.14, .11, .15, .09, .14, .12, .06)[i]/2, -.0077, .045-.02*i), 'plastic#3a4048', b=0)
            extr([(-.006, -.018), (.006, -.018), (.006, -.006), (.018, -.006), (.018, .006), (.006, .006), (.006, .018), (-.006, .018), (-.006, .006), (-.018, .006), (-.018, -.006), (-.006, -.006)], .001, (.062, -.0078, .095), 'gloss#c8281f', b=0)


@asset('characters', 'construction-worker-hardhat', 'job-simulator tycoon city-builder', 'human builder vest', 40000)
def _():
    AR = (((-.285, -.005, 1.14), (-.25, -.22, 1.12)), ((.285, .015, 1.135), (.31, -.05, .885)))
    h, c, r, l = body(1.8, 1.08, '#d09a70', top='#3f5f8c', low='#3c4a66', shoe='#8a5a2a', arms=AR, grips=((0, -.25, 1.), (0, 1., 0)), curl=(.86, .84), glove='#b8863c', sleeve='long', shaft=.13, cuffs='#6a4420', belt=None,
                      hair='#4a2f1c', hs='short', beard=('#4a2f1c', .55, 'full'), eye='#4a6a4a', old=.8, grin=.8, hat=.055)
    with at(s=h):
        # hi-vis vest: open front, reflective bands, piping
        st = [(1.47, .085, .075, .014), (1.44, .165, .104, .012), (1.37, .2, .128, .01), (1.2, .178, .13, .006), (1.05, .172, .128, .006), (.95, .178, .134, .006)]
        f = wrap(st, 'cloth#ee6a16', 9, 351, 84, 24, .007, 7, .004, 1., mat_edge='cloth#d8e02a', edge=.005)
        for v0, v1 in ((.52, .6), (.8, .88)):
            sheet(lambda u, v: tuple(A(f(.004+.992*u, v0+(v1-v0)*v))*[1.045, 1.05, 1]), 80, 2, 'glow#dfe8a0*.35', .003)
            sheet(lambda u, v: tuple(A(f(.004+.992*u, v0+(v1-v0)*(.3+.4*v)))*[1.06, 1.065, 1]), 80, 1, 'metal#d0d4d8', .002)
        for u0 in (.1, .9):
            sheet(lambda u, v: tuple(A(f(u0+.045*(u-.5), .1+.42*v))*[1.05, 1.055, 1]), 3, 14, 'glow#dfe8a0*.35', .003)
        for i in range(5):
            z = 1.32-.075*i; rbox(.03, .012, .014, (0, -.134+.004*(i > 3), z), 'plastic#1b1c1e', r=.003)
        with at(*tuple(A(f(.86, .36))+[0, -.01, 0]), rot=(0, 0, -36)):
            extr(rrect(.06, .085, .006, 3), .008, m='cloth#ee6a16', b=.002); rbox(.04, .022, .09, (0, -.006, -.025), 'plastic#e8c020', r=.006); rod((.012, -.006, .06), (.012, -.006, .12), .0035, 'black')
        # tool belt
        wrap([(1.0, .172, .126, .008), (.955, .174, .128, .008)], 'leather#7a4e26', 0, 360, 44, 3, .008, mat_edge='leather#5a3618', edge=.003); extr(rrect(.055, .05, .007, 3), .008, (0, -.135, .978), 'steel', b=.002, holes=[rrect(.036, .03, .004, 2)])
        for s in sides():
            pouch(.11, .06, .13, (s*.135, -.105, .835), s*44, 'leather#8a5a2e', 'steel')
        with at(-.18, .0, .87, (0, 0, -88)):
            torus(.024, .005, (0, -.03, .06), 'steel', seg=18, seg2=6)
            for i, (m, x) in enumerate((('gloss#d8a020', -.03), ('gloss#c8281f', .0), ('gloss#2a5ab8', .03))):
                rod((x, -.03, .02), (x, -.03, .1), .009, m, seg=12); rod((x, -.03, -.08), (x, -.03, .02), .0035, 'steel', seg=8)
        lathe([(0, 0), (.036, 0), (.038, .005), (.038, .025), (.036, .03), (0, .03)], (.19, .01, .92), 'gloss#e8b81c', 28, rot=(0, 90, 0)); box(.003, .025, .006, (.222, .01, .885), 'steel', b=0)
        # knee pads
        for s in sides():
            rbox(.1, .035, .13, (s*.118, -.082, .455), 'plastic#22242a', r=.016); rbox(.07, .02, .085, (s*.118, -.1, .48), 'plastic#3a3e46', r=.01)
        # hard hat with ribs, peak, harness band, ear defenders
        with at(0, c[1]+.014, c[2]+.05, (-5, 0, 0)):
            y = 'gloss#efb71a'
            loft([[(w*math.sin(a), -d*math.cos(a), z) for a in np.arange(48)*TAU/48] for z, w, d in ((-.006, .099, .118), (.03, .099, .117), (.068, .086, .102), (.096, .062, .076), (.113, .03, .038), (.117, .004, .005))], y, sm=2, soft=70)
            def brim(u, v):
                a = u*TAU
                e = .014+.052*max(0, math.cos(a))**2.2
                return (.098+e*v)*math.sin(a), -(.117+e*v)*math.cos(a), -.004-.016*v*max(.3, math.cos(a))
            sheet(brim, 56, 5, y, .005, soft=70)
            for x, k in ((-.03, .94), (0, 1), (.03, .94)):
                tube([(x, -.116*k, .032), (x, -.1*k, .076), (x, -.055*k, .11*k+.004), (x, 0, .119*k+.002), (x, .055*k, .11*k+.004), (x, .1*k, .076), (x, .116*k, .032)], .0075 if x == 0 else .0055, y, 8, 5)
            extr(rrect(.05, .03, .005, 3), .004, (0, -.121, .032), 'plastic#f4f4f0', rot=(-14, 0, 0), b=.001); extr(rrect(.05, .01, .002, 2), .003, (0, -.1245, .033), 'gloss#2a5ab8', rot=(-14, 0, 0), b=0)
            for s in sides():
                sweep(path([(s*.104, -.0, .02), (s*.115, .0, -.01), (s*.105, .004, -.04)], 8), lambda t, a: .006, 'steel', 8)
                with aim((s*.086, .012, -.055), (s, 0, 0)):
                    lathe([(.0, 0), (.034, 0), (.037, .008), (.034, .014)], m='rubber', seg=28); lathe([(0, .012), (.033, .012), (.036, .02), (.03, .034), (0, .038)], m='gloss#c8281f', seg=28)
        # claw hammer
        dr = unit((0, -.25, 1.))
        with aim(tuple(r-dr*.1), tuple(dr)):
            lathe([(0, 0), (.015, .003), (.0158, .03), (.0128, .09), (.0158, .13), (.0105, .17), (.0095, .3), (0, .3)], m='wood#c08a4c', seg=22, sm=1); lathe([(.0168, .008), (.0175, .01), (.0145, .09), (.0174, .13), (.012, .165)], m='rubber#1b1c1e', seg=22)
            with at(0, 0, .305):
                loft([[(xx*q, y, z+zz*q2) for xx, zz in rrect(2, 2, .5, 2)] for y, z, q, q2 in ((-.075, 0, .016, .016), (-.06, 0, .0165, .0165), (-.055, 0, .011, .011), (-.02, 0, .012, .013), (.02, .002, .013, .014), (.05, -.002, .017, .009))], 'steel', soft=40)
                for s in sides():
                    loft([[(s*(.009+dx)+xx*q, y, z+zz*q2) for xx, zz in rrect(2, 2, .5, 2)] for y, z, dx, q, q2 in ((.045, -.001, 0, .0075, .009), (.08, -.012, .002, .007, .006), (.115, -.034, .005, .005, .0025))], 'steel', sm=2, soft=40)
        # toolbox
        x, y, z = l
        with at(x+.0, y, z-.27):
            R = 'enamel#b8261c'
            rbox(.19, .42, .15, m=R, r=.012); slabs([(.15, rrect(.2, .43, .014, 3)), (.162, rrect(.2, .43, .014, 3)), (.205, rrect(.1, .42, .014, 3))], R, soft=30)
            tube([(0, -.11, .2), (0, -.105, .252), (0, -.085, .268), (0, .085, .268), (0, .105, .252), (0, .11, .2)], .01, 'plastic#17181b', 10, 4)
            for s in sides():
                for q in sides():
                    rbox(.012, .04, .06, (s*.1, q*.12, .11), 'chrome', r=.003)
                    for zz in (-.003, .13):
                        rbox(.03, .03, .024, (s*.085, q*.2, zz), 'steel', r=.005)
                with at(s*.0985, 0, .05, (0, 0, s*90)):
                    text('TOOLS', .035, (0, 0, 0), 'plastic#f0ece0', t=.004)


@asset('characters', 'fairy-winged-forest', CH+' visual-novel puzzle-platformer', 'fantasy pixie magic sprite', 40000)
def _():
    from batch_04_lib import head
    sk = '#ecc0a0'
    AR = (((-.27, -.04, 1.2), (-.36, -.2, 1.34)), ((.265, .0, 1.14), (.35, -.1, 1.0)))
    L = [((-.075, -.03, .51), (-.07, .02, .095)), ((.095, -.09, .55), (.085, .05, .2))]
    h, c, r, l = body(1.02, .82, sk, top='#5a9a3e', low='#7fb857', shoe='#4a8a34', fem=True, arms=AR, feet=L, grips=((-.3, -.3, 1.), None), curl=(.75, .2), sleeve='none', belt=None, headed=False, laces=False, hem=.05)
    g = np.random.default_rng(5)
    with at(s=h):
        c = A((0, -.02, 1.67))
        head(c, 1.38, sk, hair='#d8622a', hs='bun', eye='#3a9a5a', fem=True, brow='#b04a1c', lips='#d87a78', grin=1.1, jaw=.92)
        # bodice of overlapping leaves and a petal skirt in three tiers
        sp = []
        for j, (z, rx, ry, n, L_, w, dz) in enumerate(((1.39, .118, .1, 11, .12, .085, -1), (1.31, .13, .112, 12, .12, .085, -1), (1.22, .118, .096, 12, .12, .08, -1), (1.13, .108, .086, 12, .11, .078, -1))):
            for i in range(n):
                a = (i+.5*(j % 2))*TAU/n
                o = unit((math.sin(a), -math.cos(a), .25))
                sp.append(((rx*math.sin(a), .006-ry*math.cos(a), z), unit(o*.12+[0, 0, dz]), o, L_, w, .05, .03))
        blades(sp, cols=('#3f7a2c', '#8cc454'), nu=6, thick=.002)
        for j, (z, n, L_, w, out, cc) in enumerate(((1.05, 11, .34, .15, .55, ('#2f6a2a', '#7ab84a')), (1.055, 11, .27, .135, .75, ('#4a8a34', '#a4d45e')), (1.06, 11, .19, .11, 1.0, ('#c8508a', '#f8b8d4')))):
            blades([((.115*math.sin(a), .006-.09*math.cos(a), z), unit((math.sin(a)*out, -math.cos(a)*out, -1)), unit((math.sin(a), -math.cos(a), out)), L_, w, .45, .05) for a in (np.arange(n)+.33*j)*TAU/n], m='leaf' if j < 2 else 'cloth', cols=cc, nu=7, thick=.002)
        P = [(.118*math.sin(a), .006-.093*math.cos(a), 1.065+.006*math.sin(a*5)) for a in np.arange(36)*TAU/36]
        twist(P+P[:1], .009, 'wood#8a6a3a', turns=26, n=110, strands=2, seg=5)
        for i in range(9):
            a = i*TAU/9+.2
            with at(.13*math.sin(a), .006-.105*math.cos(a), 1.068, (0, 0, math.degrees(a))):
                for k in range(5):
                    leaf(.022, .017, (0, 0, 0), 'gloss#fbf4e8' if i % 2 else 'gloss#f4d050', (90, 72*k, 0), t=.0012, n=3)
                ball(.006, (0, -.004, 0), 'gold', seg=9, rows=6)
        # wings: veined, with scalloped edges and light spots
        for s in sides():
            for (L_, w, a, z, sw) in ((.66, .3, 38, 1.33, 14), (.46, .25, -24, 1.22, 20)):
                ca, sa = math.cos(math.radians(a)), math.sin(math.radians(a))
                def wing(u, v, s=s):
                    q = (2*v-1)
                    W = w*(math.sin(math.pi*min(1, .03+u*.97))**.62)*(.55+.55*u)*(1-.05*math.cos(u*40)*abs(q)**4)
                    x, zz = L_*u, q*W*.5*(1.0 if q > 0 else .85)
                    X, Z = x*ca-zz*sa, x*sa+zz*ca
                    return s*(.02+X), .1+X*math.tan(math.radians(sw))+.02*math.sin(u*3)*q, z+Z
                q = sheet(wing, 30, 14, 'gem', .0014, soft=80)
                paint(q, lambda V: ramp(np.clip(np.hypot(V[:, 0], V[:, 2]-z)/L_+.12*waves(V, 9, 2), 0, 1), '#8fe0e8', '#b8f0e0', '#f4c8f0'))
                for v0 in (.5, .3, .7, .14, .86):
                    tube([tuple(A(wing(u, .5+(v0-.5)*min(1, .25+u*1.6)))) for u in np.linspace(.02, .93 if v0 == .5 else .82, 14)], [.0052, .0034, .0012], 'glow#e4fff8*1.1', 5, 0)
                for v in (0, 1):
                    tube([wing(u, v) for u in np.linspace(0, 1, 30)], [.004, .003, .0024], 'glow#f8e8ff*1.1', 5, 0)
                for i in range(5):
                    p = A(wing(.86-.02*i, .22+.14*i))
                    ball(.011-.001*abs(i-2), tuple(p), 'glow#ffe9a0*1.2', s=(1, .35, 1), seg=10, rows=6)
            # pointed ears
            leaf(.1, .05, (s*(c[0]+.098), c[1]+.006, c[2]-.004), 'skin'+sk, (90, -(28 if s > 0 else 152), 0), t=.008, droop=.1)
        # flower circlet, loose curls
        for i in range(15):
            a = i*TAU/15
            with at(.107*math.sin(a), c[1]+.022-.128*math.cos(a), c[2]+.088+.01*math.cos(a), (-20*math.cos(a), 0, math.degrees(a))):
                if i % 3 == 2:
                    leaf(.045, .025, (0, 0, 0), 'leaf#4a8a34', (60, -30, 0), t=.001); leaf(.045, .025, (0, 0, 0), 'leaf#6aaa44', (60, 210, 0), t=.001)
                else:
                    for k in range(5):
                        leaf(.024, .02, (0, 0, 0), ('gloss#fbf0f4', 'gloss#f29ac0')[i % 2], (90, 72*k, 0), t=.0012, n=3)
                    ball(.0065, (0, -.004, 0), 'gloss#f4c830', seg=9, rows=6)
        for s in sides():
            tt = np.linspace(0, 1, 26)
            tube(np.c_[s*(.098+.012*np.sin(tt*15)), c[1]-.03+.012*np.cos(tt*15), c[2]+.02-.2*tt], [.008, .0075, .003], 'hair#d8622a', 7, 0)
        # vines spiralling down the arms and leg, leaf anklets
        for (e, w_) in AR:
            t = np.linspace(.1, .95, 30)
            d = A(w_)-A(e)
            u_ = unit(np.cross(d, (0, 0, 1))); v_ = unit(np.cross(d, u_))
            P = A(e)+d*t[:, None]+.041*(np.cos(t*13)[:, None]*u_+np.sin(t*13)[:, None]*v_)*np.interp(t, [0, 1], [1.05, .78])[:, None]
            tube(P, .0034, 'leaf#4a7a2c', 6, 0)
            for i in range(3, 28, 5):
                leaf(.03, .017, tuple(P[i]), 'leaf#7ab84a', (g.uniform(-40, 40), g.uniform(-50, 20), g.uniform(0, 360)), t=.0008)
        for k_, a_ in L:
            blades([((a_[0]+.03*math.sin(a), a_[1]-.03*math.cos(a), a_[2]+.03), unit((math.sin(a)*.8, -math.cos(a)*.8, 1)), unit((math.sin(a), -math.cos(a), -.5)), .07, .034, .5, .0) for a in np.arange(7)*TAU/7], cols=('#3f7a2c', '#9ad05c'), nu=5, thick=.0015)
        # wand with a star and drifting sparks
        d = unit((-.3, -.3, 1.))
        P = path([tuple(r-d*.07), tuple(r+d*.05+[.004, 0, 0]), tuple(r+d*.18), tuple(r+d*.3+[-.004, 0, 0])], 18)
        sweep(P, lambda t, a: np.interp(t, [0, 1], [.0085, .0045])*(1+.1*np.sin(t*30)), 'wood#a87848', 9)
        q = P[-1]+d*.045
        with at(*q, rot=(12, -14, 0)):
            extr(star(5, .055, .024), .016, m='glow#ffe25a*1.9', b=.005); torus(.066, .0028, (0, 0, 0), 'gold', axis='y', seg=36, seg2=5)
        for i in range(30):
            t = i/30
            a = t*9
            p = q+A((.05+.2*t)*A((math.cos(a), math.sin(a)*.8, 0)))+[-.02, 0, .05-.5*t]
            if i % 3:
                ball(.0052*(1.2-t*.6), tuple(p), 'glow#fff2b0*2', seg=7, rows=5)
            else:
                extr(star(4, .017*(1.2-t*.5), .004), .003, tuple(p), 'glow#ffe88a*2', b=0, rot=(0, i*20, 0))
        # toadstool perch under the lifted foot
    with at(.095*h*.95, .04, 0):
        z = .098*h
        lathe([(0, 0), (.022, 0), (.018, .02), (.016, z-.012), (0, z-.012)], m='bone#f0e6d0', seg=22, sm=1); lathe([(.016, z-.03), (.05, z-.028), (.062, z-.02), (.055, z-.004), (.034, z+.006), (0, z+.01)], m='gloss#c8281f', seg=36, sm=2)
        for i in range(9):
            a = i*2.4; q = .05*math.sqrt((i+.3)/9)
            ball(.0065-.0004*i, (q*math.cos(a), q*math.sin(a), z+.0085-.0105*(q/.05)**2), 'plaster#fbf6ea', s=(1, 1, .4), seg=9, rows=5)


@asset('characters', 'necromancer-hooded', CH+' dungeon-crawler action-roguelite', 'evil mage undead boss', 42000)
def _():
    k, k2, bn = '#26202e', '#3a2c48', 'bone#d8cca8'
    AR = (((-.29, -.02, 1.15), (-.31, -.235, 1.16)), ((.29, -.03, 1.17), (.34, -.25, 1.27)))
    h, c, r, l = body(1.88, 1.0, '#a4ac98', top=k, robe=k, shoe='#17141b', arms=AR, grips=(UPV, (.3, -.2, 1)), curl=(.86, .3), belt=None, laces=False,
                      hair=None, hs=None, eye='#6aff4a', brow='#3a3a34', old=2.2, jaw=.9, grin=-.2)
    g = np.random.default_rng(8)
    with at(s=h):
        # layered robe: ragged over-robe with violet lining, tattered hem
        def tat(st, m, a0, a1, seed, n, amp, cut=.12):
            s = A(spline(st, 6))
            T = np.linspace(0, 1, len(s))
            gg = np.random.default_rng(seed)
            nu = 110
            rag = np.interp(np.linspace(0, 1, nu+1), np.linspace(0, 1, 38), gg.uniform(0, 1, 38))
            def f(u, v):
                a = math.radians(a0+(a1-a0)*u)
                vv = v*(1-cut*rag[int(round(u*nu))]*(v > .7)*(v-.7)/.3)
                z, w, d, y = (np.interp(vv, T, s[:, q]) for q in range(4))
                q = amp*vv**1.2*(math.sin(n*a+seed+1.2*math.sin(a*2))+.4*math.sin(n*2.3*a))
                return (w+q)*math.sin(a), y-(d+q)*math.cos(a), z+.3*q
            sheet(f, nu, 24, m, .006, soft=75)
            return f
        tat([(1.07, .15, .115, .008), (.95, .185, .15, .012), (.6, .25, .23, .03), (.1, .34, .33, .05)], 'cloth'+k2, 0, 360, 3, 12, .02, .06)
        f = tat([(1.44, .17, .1, .012), (1.3, .19, .132, .012), (1.08, .17, .135, .012), (.9, .21, .18, .02), (.5, .29, .27, .04), (.06, .39, .37, .06)], 'cloth'+k, 26, 334, 5, 13, .024, .16)
        for u in (0, 1):
            tube([tuple(A(f(u, v))+[0, -.004, 0]) for v in np.linspace(.02, .8, 20)], .008, 'cloth#6a4a8a', 7, 0, flat=.7)
            for i in range(7):       # embroidered runes
                p = A(f(u+(.03 if u == 0 else -.03), .1+.1*i))+[0, -.01, 0]
                for q in (((-.008, -.012), (0, .012)), ((0, .012), (.008, -.012)), ((-.006, 0), (.006, 0))) if i % 2 else (((0, -.013), (0, .013)), ((0, .004), (.009, .013)), ((0, -.004), (-.009, -.012))):
                    rod((p[0]+q[0][0], p[1], p[2]+q[0][1]), (p[0]+q[1][0], p[1], p[2]+q[1][1]), .0016, 'glow#7aff5a*1.1', seg=5)
        # hood: deep cowl standing off the face, pointed back, and shoulder drape
        def hood(u, v):
            a = (u-.5)*math.radians(290)
            t = v
            R = .112+.018*math.sin(math.pi*t)
            y0 = c[1]-.115+.29*t
            sc = (1-.0*t)*(1-max(0, t-.55)**2*3.6)
            return R*sc*math.sin(a)*(1.0+.05*math.cos(a)), y0+.012*math.cos(a)*(1-t)*2.2-.03*(1-t)*(math.cos(a) > 0)*math.cos(a), c[2]+.028+(R*1.18)*sc*math.cos(a)+.035*t*(1-t)-.02*t
        sheet(hood, 48, 18, 'cloth'+k, .009, soft=75)
        tube([hood(u, 0) for u in np.linspace(0, 1, 44)], .009, 'cloth#6a4a8a', 8, 0)
        ball(.1, (0, c[1]+.09, c[2]+.03), 'cloth#17131c', s=(1.0, .75, 1.1), seg=24, rows=16)
        wrap([(1.545, .1, .095, .02), (1.49, .12, .11, .015), (1.44, .2, .135, .012), (1.34, .24, .165, .012)], 'cloth'+k, 6, 354, 80, 12, .008, 15, .008, .4, mat_edge='cloth#6a4a8a', edge=.004)
        # bone pauldrons with ribs and spikes
        for s in sides():
            skull((s*.232, -.012, 1.475), .72, s*48, bn)
            for i in range(4):
                a = math.radians(-50+34*i)
                sweep(path([(s*.25, .05*math.sin(a)*1.6, 1.5), (s*(.31+.02*i), .1*math.sin(a), 1.55+.02*math.cos(a)), (s*(.36+.02*i), .14*math.sin(a), 1.65+.03*math.cos(a))], 10), lambda t, q: .015*(1-t)**.8+.0008, bn, 10)
        # rib-cage breastplate, chain of small skulls, belt with tomes and vials
        for s in sides():
            for i in range(5):
                z = 1.36-.047*i
                tube([(s*.012, -.142, z), (s*.07, -.147, z+.006), (s*(.13-.004*i), -.112, z+.018), (s*(.165-.004*i), -.03, z+.03)], [.0085, .009, .0075, .003], bn, 9, 5)
        for i in range(8):
            rbox(.026, .02, .026, (0, -.153, 1.13+.034*i), bn, r=.007)
        wrap([(1.09, .176, .142, .012), (1.045, .18, .146, .012)], 'leather#2a1a14', 0, 360, 48, 3, .008, mat_edge='brass', edge=.003); skull((0, -.158, 1.062), .44, 0, bn)
        for i, x in enumerate((-.125, -.085)):
            with at(x, -.128+.02*i*-1, .985):
                lathe([(0, 0), (.016, 0), (.018, .006), (.018, .04), (.008, .052), (.008, .064), (0, .064)], m='gem#5aff4a' if i else 'gem#a84af0', seg=20); cyl(.009, .014, (0, 0, .062), 'wood#8a6a44', seg=12)
        with at(.13, -.115, .95, (8, 0, 38)):
            rbox(.105, .04, .14, m='leather#4a1c24', r=.006); box(.094, .034, .132, (.0085, 0, .004), 'paper#d8caa4', b=.001); skull((0, -.026, .08), .2, 0, bn)
            for z in (.012, .118):
                box(.108, .043, .01, (0, 0, z), 'brass', b=.002)
        # wide sleeves falling from the wrists
        for i, (e, w_) in enumerate(AR):
            d = unit(A(w_)-A(e))
            P0 = A(e)+[0, .01, 0]
            def slv(u, v, e=e, w_=w_, d=d):
                a = u*TAU
                p = A(e)+(A(w_)-A(e))*(.1+.86*v)
                R = .052+.05*v**1.5
                dn = max(0, -math.sin(a))
                q = p+A((1, 0, 0))*R*math.cos(a)*(1+.05*math.sin(a*7)*v)+A((0, 0, 1))*(R*math.sin(a)-dn*v**1.6*(.16+.03*math.sin(a*9)))+A((0, .05, 0))*dn*v
                return tuple(q)
            sheet(slv, 44, 12, 'cloth'+k, .006, soft=75); tube([slv(u, 1) for u in np.linspace(0, 1, 45)[:-1]], .006, 'cloth#6a4a8a', 7, 0, True)
        # eyes burning under the cowl
        for s in sides():
            ball(.0088, (s*.034, c[1]-.094, c[2]+.005), 'glow#7aff5a*2.6', s=(1.2, .6, .7), seg=12, rows=7)
        # staff: twisted root gripping a horned skull with green fire
        with at(r[0], r[1], 0):
            for j in range(3):
                t = np.linspace(0, 1, 60)
                a = t*TAU*3.4+j*TAU/3
                q = .0095+.004*np.sin(t*21+j)
                tube(np.c_[q*np.cos(a), q*np.sin(a), .01+1.66*t], [.011, .0105, .0125, .012], ('wood#4a3a34', 'wood#3a2c28', 'wood#5a463c')[j], 8, 0)
            for j in range(4):
                with at(rot=(0, 0, 90*j+20)):
                    sweep(path([(.01, 0, 1.6), (.05, 0, 1.66), (.068, 0, 1.74), (.05, 0, 1.83), (.058, 0, 1.88)], 16), lambda t, q: .013*(1-t)**.7+.0015, 'wood#4a3a34', 9)
            skull((0, -.0, 1.78), .8, 0, bn, True)
            for s in sides():
                ball(.011, (s*.026, -.066, 1.775), 'glow#7aff5a*2.6', seg=10, rows=7)
            for i in range(7):
                a = i*2.4
                sweep(path([(.03*math.cos(a), .03*math.sin(a), 1.85), (.045*math.cos(a+.4), .045*math.sin(a+.4), 1.92), (.03*math.cos(a+1.2), .03*math.sin(a+1.2), 1.99+.03*(i % 3))], 10), lambda t, q: .02*(1-t)**.8+.0008, 'glow#6aff4a*1.6' if i % 2 else 'glow#c8ffa0*1.9', 8)
            tube([(.0, .012, 1.5), (.05, .0, 1.44), (.055, -.01, 1.36)], .0025, 'leather#2a1a14', 5, 4); ball(.012, (.055, -.01, 1.35), bn, seg=10, rows=7)
        # soul fire over the open hand
        q = l+[.0, -.02, .05]
        for i in range(9):
            a = i*2.4
            R = .032*math.sqrt(i/9)
            sweep(path([tuple(q+[R*math.cos(a), R*math.sin(a), 0]), tuple(q+[R*1.5*math.cos(a+.5), R*1.5*math.sin(a+.5), .07]), tuple(q+[R*.8*math.cos(a+1.4), R*.8*math.sin(a+1.4), .17-.012*i])], 10), lambda t, q_: .021*np.sin(np.pi*np.clip(t*.86+.14, 0, 1))**.8+.0006, 'glow#5aff3a*1.5' if i % 2 else 'glow#d0ffb0*2', 9)
        for i in range(12):
            ball(g.uniform(.002, .0045), tuple(q+[g.uniform(-.09, .09), g.uniform(-.07, .07), g.uniform(.05, .28)]), 'glow#8aff6a*2', seg=6, rows=4)
        for i in range(7):      # wisps round the hem
            a = i*TAU/7+.3
            sweep(path([(.36*math.cos(a), .06+.36*math.sin(a), .03), (.43*math.cos(a+.25), .06+.43*math.sin(a+.25), .1), (.4*math.cos(a+.5), .06+.4*math.sin(a+.5), .2), (.46*math.cos(a+.62), .06+.46*math.sin(a+.62), .3)], 14), lambda t, q_: .016*np.sin(np.pi*np.clip(t*.9+.1, 0, 1))+.0006, 'glow#3adf4a*.8', 7)
