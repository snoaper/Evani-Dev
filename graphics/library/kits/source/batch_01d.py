"""Batch 1: play and military."""
from batch_01_kit import *  # noqa: F401,F403
import batch_04_lib as M4
import batch_05kit as K
from batch_05kit import text


def slab_text(s, h, p, m, a=0, face='front', t=.002, tilt=0):
    """Lettering on an upright face: front, back, left (-x) or right (+x)."""
    z = {'front': 0, 'back': 180, 'right': 90, 'left': -90}[face]
    with at(*p, rot=(0, 0, z)):
        with at(rot=(tilt, a, 0)):
            text(s, h, (0, 0, 0), m, t=t)


def seamed(fn, nu, nv, m, cols):
    """A closed or open surface coloured per point by cols(P)."""
    return paint(sheet(fn, nu, nv, m, 0, soft=80), cols)


FRONT = np.c_[[1., 0, 0], [0, 0, 1.], [0, -1., 0]]
cone_ = M4.cone


# ---- sports, toys and arcade
@asset('play', 'football-classic', 'football-soccer team-sports-sim car-soccer', 'ball soccer sport')
def _():
    V, F = ico(0)
    P = np.unique(np.round([V[i]*2/3+V[j]/3 for f in F for i in f for j in f if i != j], 6), axis=0)
    P /= np.linalg.norm(P, axis=1)[:, None]
    ball(.1072, m='rubber#1a1a1a', seg=30, rows=20)
    tilt = np.array([[1, 0, 0], [0, math.cos(.5), -math.sin(.5)], [0, math.sin(.5), math.cos(.5)]])
    P, V = P @ tilt.T, V @ tilt.T
    g = np.random.default_rng(4)

    def panel(n, k, dark):
        near = P[np.argsort(-(P @ n))[:k]]
        u = near[0]-n*(near[0] @ n)
        u /= np.linalg.norm(u)
        v = np.cross(n, u)
        q = near[np.argsort(np.arctan2(near @ v, near @ u))]
        c0 = q.mean(0)
        e = np.vstack([q[i]+(q[(i+1) % k]-q[i])*t for i in range(k) for t in np.arange(8)/8])
        R = []
        for f, r in ((.988, .1068), (.978, .1084), (.955, .1098), (.90, .1104), (.75, .1107), (.5, .1109), (.25, .1110), (.01, .1110)):
            w = c0+(e-c0)*f
            R.append(w/np.linalg.norm(w, axis=1)[:, None]*r)
        p = loft(R, 'leather~.15#ffffff', soft=75)
        s = g.integers(99)
        grass_ = lambda X: np.clip(waves(X, 26, 5)*1.4-.62, 0, 1)[:, None]*.55+np.clip(waves(X, 60, 8)-.55, 0, 1)[:, None]*.7
        tone_ = lin('#15161a') if dark else lin('#f0eee6')*g.uniform(.94, 1.02)
        paint(p, lambda X: (tone_*(1-.10*np.clip(waves(X, 40, s), 0, 1))[:, None])*(1-grass_(X))+lin('#7d8250')*grass_(X))
        # stitches pulled across each seam
        for i in range(k):
            a, b = q[i], q[(i+1) % k]
            if tuple(a) > tuple(b):
                continue
            for t in np.linspace(.08, .92, 9):
                c = a+(b-a)*t
                c = c/np.linalg.norm(c)
                d = np.cross(c, b-a)
                d /= np.linalg.norm(d)
                tube([c*.1092-d*.0034, c*.1099, c*.1092+d*.0034], .00055, 'rope#d8d2c0', 4, 0)
    for v in V:
        panel(v, 5, True)
    for f in F:
        n = V[f].mean(0)
        panel(n/np.linalg.norm(n), 6, False)
    n = V[F[7]].mean(0)
    n /= np.linalg.norm(n)
    lathe([(0, .1105), (.0030, .1105), (.0032, .1112), (.0014, .1114), (.0010, .1108), (0, .1108)], m='rubber#202024', seg=14, rot=(math.degrees(math.acos(n[2])), 0, math.degrees(math.atan2(n[0], -n[1]))))


@asset('play', 'basketball-hoop-stand', 'basketball team-sports-sim', 'court sport')
def _():
    o, g, wh = 'enamel#e2561f', 'enamel#2a3038', 'paint#f2f2ee'
    # weighted base with wheels, filler caps and a padded post
    loft([[(x*k, y*k+.95, z) for x, y in rrect(1.02, 1.42, .14, 6)] for z, k in ((.045, .97), (.06, 1), (.20, 1), (.27, .95), (.30, .84))], 'rubber#1f2226', soft=30)
    for s in sides():
        for i in range(3):
            box(.012, .9, .05, (s*(.512-.001*i), .95, .085+i*.045), 'rubber#2c3036', b=.004) if i < 2 else None
        with at(s*.40, .24, .055):
            pipe(.055, .02, .05, m='rubber#141416', seg=22, axis='x')
            cyl(.022, .06, m='steel', axis='x', seg=14)
        box(.03, .12, .10, (s*.355, .27, .05), g, b=.006)
        box(.03, .12, .10, (s*.445, .27, .05), g, b=.006)
        lathe([(0, 0), (.045, 0), (.045, .012), (.030, .014), (.030, .026), (0, .026)], (s*.28, 1.36, .292), 'plastic#b8321e', 18)
    text('COURT KING', .085, (0, .232, .115), 'paint#e8e6de', t=.004)
    mast = [(0, .98, .27), (0, .97, 1.0), (0, .95, 2.2), (0, .92, 2.75)]
    tube(mast, .062, g, 18, 4)
    loft([[(x, y+.975, z) for x, y in rrect(.21*k, .24*k, .05, 5)] for z, k in ((.34, .94), (.36, 1), (1.90, 1), (1.92, .94))], 'leather#b8321e', soft=40)
    for z in (.62, 1.12, 1.62):
        loft([[(x, y+.975, z+q) for x, y in rrect(.216, .246, .052, 5)] for q in (-.018, .018)], 'cloth#17181a', soft=40, caps=False)
    text('HOME', .052, (0, .851, 1.38), 'paint#f2f2ee', t=.003)
    # parallel arms, gas strut and crank
    for s in sides():
        for z in (2.62, 2.30):
            beam((s*.105, .93, z), (s*.105, .20, z+.62), .035, .07, g)
            lathe([(0, 0), (.026, 0), (.024, .010), (.012, .018), (0, .019)], (s*.122, .93, z), 'steel', 14, (0, s*90, 0))
            lathe([(0, 0), (.026, 0), (.024, .010), (.012, .018), (0, .019)], (s*.122, .22, z+.605), 'steel', 14, (0, s*90, 0))
    K.ram((0, .92, 2.02), (0, .42, 2.78), .032)
    tube([(.07, .93, 1.95), (.16, .93, 1.95), (.16, .93, 1.80), (.22, .93, 1.80)], .010, 'steel', 8, 3)
    # clear board in a frame with painted target, padding and bracing
    box(1.80, .012, 1.05, (0, .100, 2.90), 'glass#cfe2ea', b=0)
    for s in sides():
        box(.045, .055, 1.14, (s*.905, .100, 2.855), 'metal#c9ced2', b=.006)
        box(1.80, .055, .045, (0, .100, 2.855 if s < 0 else 3.95), 'metal#c9ced2', b=.006)
        box(.05, .004, 1.00, (s*.845, .092, 2.925), wh, b=0)
        box(1.64, .004, .05, (0, .092, 2.925 if s < 0 else 3.875), wh, b=0)
        box(.05, .004, .45, (s*.28, .0915, 3.02), 'paint#d8452b', b=0)
        box(.51, .004, .05, (0, .0915, 3.02 if s < 0 else 3.42), 'paint#d8452b', b=0)
        beam((s*.105, .20, 2.94), (s*.72, .145, 3.80), .035, .03, g); beam((s*.105, .20, 3.22), (s*.72, .145, 2.95), .035, .03, g)
        loft([[(s*.905+x, .100+y, z) for x, y in rrect(.062, .075, .02, 4)] for z in (2.80, 3.16)], 'rubber#20232a', soft=40)
    box(1.87, .075, .062, (0, .100, 2.80), 'rubber#20232a', b=.02)
    box(.36, .05, .46, (0, .165, 2.96), g, b=.008)
    # breakaway rim with springs, net hooks and a real knotted net
    box(.17, .02, .15, (0, .082, 3.00), o, b=.004)
    box(.13, .10, .045, (0, .035, 3.045), o, b=.008)
    for s in sides():
        beam((s*.05, .07, 3.02), (s*.12, -.035, 3.045), .012, .05, o)
        for z in (3.02, 3.125):
            bolt((s*.062, .072, z), .010, (90, 0, 0))
        tube([(s*.03+.011*math.cos(t), -.0+.0032*t, 3.022+.011*math.sin(t)) for t in np.linspace(0, 9*TAU, 80) if t < 30], .0022, 'steel', 5, 0)
    torus(.228, .0095, (0, -.225, 3.05), o, seg=48, seg2=10)
    n = 12
    for i in range(n):
        a = (i+.5)*TAU/n
        x, y = .228*math.cos(a), -.225+.228*math.sin(a)
        tube([(x, y, 3.044), (x*1.02, -.225+(y+.225)*1.02, 3.030), (x*.98, -.225+(y+.225)*.98, 3.026)], .0026, o, 6, 3)
    rr = lambda t: .222*(1-.55*t+.25*t*t)
    P = [[(rr(j/7)*math.cos((i+.5+(j % 2)*.5)*TAU/n), -.225+rr(j/7)*math.sin((i+.5+(j % 2)*.5)*TAU/n), 3.03-.45*j/7-.012*math.sin(i*2.1+j)) for i in range(n)] for j in range(8)]
    for i in range(n):
        for s in (0, 1):
            q = []
            k = i
            for j in range(8):
                q.append(P[j][k % n])
                k += (s if j % 2 else s-1)
            tube(q, .0035, 'rope#f2efe6', 5, 2)
    for j in range(1, 8):
        for i in range(n):
            ball(.0058, P[j][i], 'rope#f2efe6', seg=6, rows=4)


@asset('play', 'tennis-racket', 'tennis-and-racket-sports', 'sport equipment')
def _():
    c, w_, k_ = 'gloss#c4202a', 'gloss#f2f0ea', 'gloss#17181b'
    A, B, H = .131, .172, .505
    with at(0, 0, H):
        t = np.linspace(0, TAU, 73)[:-1]
        O = np.array([(A*math.cos(a), 0, B*math.sin(a)) for a in t])
        N_ = np.array([(math.cos(a)/A, 0, math.sin(a)/B) for a in t])
        N_ /= np.linalg.norm(N_, axis=1)[:, None]
        # box beam with a string groove, painted in three colours round the head
        sec = [(-.0062, -.0088), (-.0030, -.0112), (.0044, -.0108), (.0072, -.0070), (.0060, -.0022), (.0060, .0022), (.0072, .0070), (.0044, .0108), (-.0030, .0112), (-.0062, .0088)]
        p = loft([[o+n*a+np.array([0, b, 0]) for a, b in sec] for o, n in zip(np.vstack([O, O[:1]]), np.vstack([N_, N_[:1]]))], 'gloss#ffffff', caps=False, soft=50)
        paint(p, lambda P: np.where((np.abs(np.arctan2(P[:, 2], np.abs(P[:, 0]))-.62) < .22)[:, None], lin('#f2f0ea'), np.where((P[:, 2] > .115)[:, None], lin('#17181b'), lin('#c4202a'))))
        # grommet strip and bumper guard
        loft([[o+n*a+np.array([0, b, 0]) for a, b in ((.0060, -.0026), (.0090, -.0022), (.0090, .0022), (.0060, .0026))] for o, n in list(zip(O, N_))[8:29]], 'plastic#141416', soft=40)
        # woven strings, crossing over and under, with a stencil
        ys = [(-9+i)*.0172 for i in range(19)]
        xs = [(-7.5+i)*.0150 for i in range(16)]
        for i, x in enumerate(xs):
            h = (B-.004)*math.sqrt(1-(x/(A-.003))**2)
            z = np.linspace(-h, h, 21)
            tube([(x, .0011*(-1)**i*math.cos(q/.0172*math.pi), q) for q in z], .00075, 'plastic#e8e4d2', 4, 0)
        for j, z in enumerate(ys):
            w = (A-.004)*math.sqrt(max(0, 1-(z/(B-.003))**2))
            x = np.linspace(-w, w, 17)
            tube([(q, -.0011*(-1)**j*math.sin(q/.0150*math.pi), z) for q in x], .00075, 'plastic#e8e4d2', 4, 0)
        with at(0, .0, -.137):
            lathe([(0, 0), (.0062, 0), (.0062, .009), (0, .009)], (0, .0045, 0), 'rubber#e8c81e', 12, (90, 0, 0)); lathe([(0, 0), (.0062, 0), (.0062, .009), (0, .009)], (.018, .0045, 0), 'rubber#e8c81e', 12, (90, 0, 0)); box(.018, .003, .004, (.009, 0, -.002), 'rubber#e8c81e', b=.001)
        for s in sides():
            text('VOLT', .0115, (0, s*.0113, B-.004), 'gloss#f2f0ea', (0, 0, 0 if s < 0 else 180), t=.0006)
    for s in sides():
        p = spline([(s*.083, 0, H-.133), (s*.050, 0, .318), (s*.024, 0, .262), (s*.012, 0, .222)], 6)
        loft([[(x+a, b, z) for a, b in rrect(.0150, .0205, .005, 4)] for x, _, z in p], c, soft=50)
    loft([[(x, y, z) for x, y in rrect(.034*k, .024*k, .007, 5)] for z, k in ((.180, 1), (.232, 1.05), (.240, .92))], k_, soft=45)
    for s in sides():
        text('PRO 98', .0085, (0, s*.0128, .200), w_, (0, 0, 0 if s < 0 else 180), t=.0006)
    # wrapped grip over an eight-sided handle, butt cap with a badge
    lathe([(0, 0), (.0170, 0), (.0178, .02), (.0165, .05), (.0160, .16), (.0150, .172), (0, .172)], (0, 0, .012), 'leather~.3#1d1d21', 8, soft=20, rot=(0, 0, 22.5))
    K_ = [((.0178 if z < .03 else .0166)*np.array([math.cos(a), math.sin(a), 0])+[0, 0, .018+z]) for z, a in ((q*.158, q*9*TAU) for q in np.linspace(0, 1, 150))]
    tube(K_, .0014, 'leather~.3#2c2c32', 5, 0)
    torus(.0158, .0024, (0, 0, .186), 'rubber#c4202a', seg=22, seg2=8)
    lathe([(0, 0), (.0195, 0), (.0205, .004), (.0195, .014), (.0175, .018), (0, .018)], m='rubber#111113', seg=8, soft=20, rot=(0, 0, 22.5))
    # felt balls, seamed
    for q, rot in (((.150, -.055, .0335), (20, 30, 0)), ((.095, -.105, .0335), (70, 10, 50))):
        with at(*q, rot=rot):
            ball(.0332, m='velvet~.3#ffffff', seg=30, rows=20)
            p = S.parts[-1]
            paint(p, lambda P: blend(np.clip(.5+.4*waves(P, 60, 3), 0, 1), '#b7cc2a', '#d8ea52'))
            fur(.0024, lambda X: np.cross(X, [.3, .5, .8])+X*.3, [p], 420, .9, .5)
            a = np.linspace(0, TAU, 49)[:-1]
            e = np.c_[np.cos(a)+.35*np.cos(3*a), np.sin(a)-.35*np.sin(3*a), 1.0*np.sin(2*a)]
            tube(e/np.linalg.norm(e, axis=1)[:, None]*.0336, .0012, 'rubber#eeeade', 5, 0, True, flat=1.4)


@asset('play', 'arcade-cabinet-retro', 'classic-arcade-shooter pinball party-minigames', 'machine game')
def _():
    navy, bk = 'gloss#1b2558', 'plastic#17181c'
    o = soften([(.38, 0), (.38, 1.74), (.32, 1.80), (-.24, 1.80), (-.33, 1.74), (-.33, 1.50), (-.13, 1.42), (-.04, .99), (-.35, .85), (-.375, .76), (-.25, .66), (-.25, 0)], .02)
    for s in sides():
        extr(o, .024, (s*.336, 0, 0), navy, 'yz', b=.002)
        # printed side art: sunset bands, planet, rocket and stars, all within the panel
        x = s*.3486
        bands = ((0, .30, '#f0447a'), (.30, .44, '#f4703e'), (.44, .55, '#f8a03a'), (.55, .63, '#fbd05a'))
        for i_, (a, b, c) in enumerate(bands):
            extr([(.352, a+.03), (.352, b+.012), (-.225, b-.10+.012 if b > .1 else b), (-.225, max(.03, a-.10+.0))], .0012, (x+s*.0003*i_, 0, 0), 'gloss'+c, 'yz', b=0)
        extr(circ(.155, 40)+np.array([.15, 1.12]), .0012, (x, 0, 0), 'gloss#3fd2d8', 'yz', b=0)
        extr(circ(.115, 36)+np.array([.175, 1.145]), .0012, (x+s*.0010, 0, 0), 'gloss#8af0e6', 'yz', b=0)
        a = np.linspace(-.25, math.pi+.25, 26)
        ring_ = np.r_[np.c_[.255*np.cos(a), .060*np.sin(-a)], np.c_[.215*np.cos(a), .036*np.sin(-a)][::-1]]
        r_ = math.radians(24)
        extr(ring_ @ np.array([[math.cos(r_), math.sin(r_)], [-math.sin(r_), math.cos(r_)]])+[.13, 1.11], .0012, (x+s*.0020, 0, 0), 'gloss#fbd05a', 'yz', b=0)
        for y, z, k in ((-.02, 1.60, .030), (.27, 1.66, .040), (.02, 1.42, .018), (.30, 1.42, .022), (-.20, 1.64, .022), (.10, .80, .024), (.30, .82, .030)):
            extr(star(4, k, k*.28)+np.array([y, z]), .0012, (x, 0, 0), 'gloss#f7f3e2', 'yz', b=0)
        # T-moulding round the edge
        tube([(s*.336, y, z) for y, z in o], .0125, 'gloss#f2c230', 8, 0, True, flat=1.0)
        for y in (-.18, .31):
            lathe([(0, 0), (.028, 0), (.030, .012), (.014, .016), (.012, .03), (0, .03)], (s*.27, y, -.0), 'steel', 14)
    box(.65, .59, .66, (0, .07, .025), bk, b=.004)
    box(.65, .34, 1.70, (0, .20, .05), bk, b=.004)
    # control deck: laminate, two sticks, buttons with rings, printed labels
    with at(0, -.195, .828, (24, 0, 0)):
        box(.65, .345, .030, (0, 0, -.010), 'gloss#23306b', b=.004)
        box(.60, .30, .002, (0, 0, .020), 'gloss#10122a', b=0)
        for s, c in ((-1, '#e23a3a'), (1, '#3a8ae2')):
            with at(s*.165, 0, .021):
                cyl(.034, .003, (-.085, 0, 0), 'steel', seg=26)
                lathe([(0, .002), (.018, .002), (.014, .010), (.007, .014), (.006, .062), (0, .062)], (-.085, 0, 0), 'black', 16, (4, -5*s, 0))
                ball(.0195, (-.090, -.004, .078), 'gloss'+c, seg=22, rows=14)
                for i in range(6):
                    p = (.000+(i % 3)*.050, .032-(i//3)*.055+.012*(i % 3 == 1), 0)
                    lathe([(0, 0), (.0195, 0), (.0195, .006), (.0165, .009), (.0155, .006), (0, .006)], p, 'gloss#0c0c10', 20)
                    lathe([(0, .004), (.0145, .004), (.0145, .0115), (.0125, .0135), (0, .0120)], p, 'gloss'+(c, '#f0c030', '#f2f2ee')[i % 3], 20)
                text('P1' if s < 0 else 'P2', .020, (-.085, .062, .0), 'paint#f2f2ee', (-90, 0, 0), t=.0012)
        for s in sides():
            lathe([(0, 0), (.013, 0), (.013, .005), (.010, .010), (0, .009)], (s*.028, .118, .021), 'glow#ffffff*.7', 16)
    # curved screen in a deep bezel, showing a game
    with at(0, -.012, .985, (12, 0, 0)):
        loft([[(x, y, z+.232) for x, z in rrect(w, h, .02, 4)] for y, w, h in ((-.062, .63, .455), (-.058, .60, .43), (.010, .50, .37))], bk, caps=False, soft=30)
        cr = lambda x, z: .010-.020*(1-(x/.26)**2)*(1-(z/.20)**2)
        sheet(lambda u, v: ((u-.5)*.51, cr((u-.5)*.51, (v-.5)*.38), .232+(v-.5)*.38), 14, 10, 'screen#0c1236', 0, soft=80)
        px = .0092
        SPR = {'a': ('00100100', '00011000', '01111110', '11011011', '11111111', '10111101', '10100101', '00011000'), 'b': ('00111100', '01111110', '11111111', '11011011', '11111111', '00100100', '01011010', '10100101'),
               's': ('00011000', '00011000', '00111100', '10111101', '11111111', '11111111', '11011011', '10000001')}

        def sprite(k, x, z, c, s=px*.42):
            it = [((x+(i-3.5)*s, cr(x+(i-3.5)*s, z-(j-3.5)*s)-.0016, .232+z-(j-3.5)*s), FRONT, (s*.96, s*.96, .0010), 1) for j, row in enumerate(SPR[k]) for i, q in enumerate(row) if q == '1']
            K.slabs(it, 'glow'+c+'*1.2', soft=20)
        for i in range(7):
            for j, (k, c) in enumerate((('a', '#ff5a7a'), ('b', '#5affb0'), ('b', '#ffd84a'))):
                if (i, j) not in ((2, 2), (5, 2), (5, 1)):
                    sprite(k, -.165+i*.055, .118-j*.050, c)
        sprite('s', .035, -.135, '#7fe0ff', px*.5)
        for x, z in ((.035, -.085), (.036, -.03), (-.09, -.05), (.12, -.07)):
            box(.0035, .001, .016, (x, cr(x, z)-.0018, .232+z), 'glow#ffffff*1.3', b=0)
        for x in (-.15, -.02, .13):
            K.slabs([((x+a*px, cr(x, -.095)-.0014, .232-.098+b*px), FRONT, (px*.96, px*.96, .001), 1) for a in range(-2, 3) for b in range(2) if not (b == 0 and abs(a) < 1)], 'glow#48e06a', soft=20)
        text('SCORE 08450', .014, (-.12, cr(-.12, .165)-.0025, .232+.156), 'glow#ffffff', t=.0008); text('HI 21900', .014, (.14, cr(.14, .165)-.0025, .232+.156), 'glow#ff5a7a', t=.0008)
    # marquee, speaker panel, coin door
    box(.645, .02, .235, (0, -.318, 1.527), 'glow#ff8a2a*.75', b=0)
    extr([(-.322, 1.53), (.322, 1.53), (.322, 1.60), (-.322, 1.56)], .003, (0, -.330, 0), 'glow#e8306a*.9', 'xz', b=0)
    text('STAR RAID', .074, (0, -.336, 1.625), 'glow#fff6c8*1.4', t=.006)
    for z in (1.518, 1.756):
        box(.65, .034, .016, (0, -.320, z), 'chrome', b=.003)
    with at(0, -.232, 1.466, (68, 0, 0)):
        box(.648, .20, .012, (0, 0, -.006), bk, b=.002)
        for s in sides():
            for r in range(4):
                for i in ring(max(1, r*6), r*.013):
                    with at(s*.19, 0, .006):
                        cyl(.0042, .0016, (0, 0, 0), 'steel', seg=6, b=0) if r else None
            torus(.052, .0035, (s*.19, 0, .006), 'steel', seg=28, seg2=6)
    with at(0, -.226, .20):
        box(.33, .018, .36, (0, 0, 0), 'gunmetal', b=.004)
        for s in sides():
            box(.145, .012, .19, (s*.076, -.012, .15), 'darksteel', b=.004)
            box(.046, .010, .064, (s*.076, -.021, .235), 'glow#ff4030*1.1', b=.004)
            box(.003, .004, .030, (s*.076, -.027, .252), 'black', b=0)
            pipe(.013, .006, .008, (s*.076, -.022, .195), 'chrome', 16, axis='y')
            box(.055, .010, .040, (s*.076, -.019, .155), 'black', b=.003)
        box(.29, .010, .10, (0, -.012, .025), 'darksteel', b=.004)
        lathe([(0, 0), (.012, 0), (.012, .005), (.009, .008), (0, .008)], (0, -.017, .075), 'brass', 16, (90, 0, 0))
        text('INSERT COIN', .022, (0, -.018, .037), 'paint#f2c230', t=.0012)
    box(.62, .006, .10, (0, -.227, .045), 'darksteel', b=.002)
    for i in range(16):
        box(.012, .004, .06, (-.27+i*.036, -.231, .065), 'black', b=0)


@asset('play', 'chess-knight-black', 'digital-board-game turn-based-wargame logic-puzzle', 'piece board')
def _():
    m = 'gloss#241a16'
    lathe([(0, -.0002), (.0165, -.0002), (.0165, .0008), (0, .0008)], m='cloth#1f5a38', seg=40)
    lathe([(0, .0008), (.0186, .0008), (.0196, .0016), (.0199, .0036), (.0194, .0056), (.0178, .0066), (.0182, .0074), (.0176, .0090), (.0150, .0108), (.0134, .0136), (.0124, .0166), (.0122, .0180), (.0136, .0188), (.0140, .0200), (.0134, .0212), (.0118, .0218), (0, .0218)], m=m, seg=48, sm=1)
    cone, ell = M4.cone, M4.ell
    s_ = .001
    Q = lambda *p: np.array(p, float)*s_
    # head carved in the round: arched neck, cheek, muzzle, ears
    B = [cone(Q(0, 2.5, 20), Q(0, 4.2, 30), .0092, .0082), cone(Q(0, 4.2, 30), Q(0, 2.5, 39), .0082, .0068), cone(Q(0, 2.5, 39), Q(0, -1.0, 45), .0068, .0056), cone(Q(0, -1.0, 45), Q(0, -8.0, 38.5), .0058, .0042),
         cone(Q(0, -8, 38.5), Q(0, -13.0, 33.0), .0042, .0036), ell(Q(0, -14.0, 32.0), (.0036, .0032, .0034)), ell(Q(0, -1.5, 41.5), (.0062, .0066, .0070)), cone(Q(0, -4, 25), Q(0, -1, 34), .0060, .0050)]
    for s in sides():
        B += [ell(Q(s*3.9, -2.2, 40.2), (.0026, .0052, .0054)), cone(Q(s*2.6, -5.2, 44.6), Q(s*2.0, -9.6, 40.6), .0016, .0012), cone(Q(s*2.6, .6, 48.5), Q(s*3.4, 1.0, 54.5), .0023, .0007),
              ell(Q(s*2.7, -15.4, 33.6), (.0014, .0014, .0012)), cone(Q(s*4.8, 1.5, 24), Q(s*4.0, -2.2, 33), .0024, .0018)]
    C = [ell(Q(s*4.0, -6.2, 42.9), (.0013, .0021, .0014), k=.0006) for s in sides()]+[ell(Q(s*3.4, -16.2, 33.8), (.0010, .0009, .0008), k=.0005) for s in sides()]
    C += [cone(Q(-4.5, -16.5, 30.6), Q(4.5, -16.5, 30.6), .00045, .00045, k=.0004), cone(Q(-4.5, -11.5, 31.0), Q(4.5, -11.5, 31.0), .0005, .0005, k=.0004)]
    C += [cone(Q(s*3.6, -16.6, 30.6), Q(s*3.6, -11.2, 31.2), .00055, .00045, k=.0004) for s in sides()]+[ell(Q(s*3.6, -.2, 51.0), (.0010, .0012, .0030), k=.0006) for s in sides()]
    M4.sculpt(B, .0034, .00075, m, C, None, .00002, soft=70)
    # mane as overlapping carved locks, forelock, eyes, collar beads
    for i in range(9):
        t = i/8
        z, y = 50.5-27.0*t, 5.6+4.6*math.sin(t*math.pi*.80+.25)
        for s in sides():
            tube([Q(s*.6, y-2.4, z+1.4), Q(s*2.6, y+.4, z-.6), Q(s*2.4, y+2.2, z-3.4), Q(s*.7, y+3.0+.6*(i % 2), z-6.2)], [.0010, .0021, .0017, .0003], m, 7, 4, flat=1.5)
    for x in (-1.1, 0, 1.1):
        tube([Q(x, .8, 51.6), Q(x*1.4, -3.2, 50.4), Q(x*1.2, -6.4, 46.8)], [.0012, .0013, .0003], m, 7, 4)
    for s in sides():
        ball(.00125, Q(s*3.75, -6.1, 42.9), 'gloss#c9a45a', s=(.7, 1.2, 1), seg=14, rows=8)
        ball(.0006, Q(s*4.5, -6.3, 42.9), 'gloss#0a0706', seg=8, rows=6)


@asset('play', 'skateboard-street', 'skate-and-extreme-sports', 'sport ride')
def _():
    def deck(u, v, o=0., k_=1.):
        y = -.405+.81*u
        k = max(0, abs(y)-.275)
        e = max(0, abs(y)-.300)/.105
        w = (.1025*math.sqrt(max(0, 1-e*e))+.0004)*k_
        x = (2*v-1)*w
        return x, y*(1 if k_ > .9 else .97), .108+k*(.30+k*1.1)+.0075*abs(x/.1)**2.4+o
    # seven-ply edge: a stack of thin veneers, two of them dyed
    for i, c in enumerate(('#c99a5c', '#b9854a', '#2f6fb0', '#c99a5c', '#b9854a', '#d8a868', '#c4302a')):
        sheet(lambda u, v: deck(u, v, .0048-i*.0016, 1-.004*(abs(i-3) == 3)), 44, 8, 'wood~.4'+c, .0016)
    p = sheet(lambda u, v: deck(u, v, .0068, .985), 60, 10, 'rubber~.25#ffffff', .0012)
    paint(p, lambda P: lin('#1c1c20')*(1+.12*waves(P, 30, 3)+2.6*np.clip(waves(P*[1, .5, 1], 14, 9)-.55, 0, 1)*(np.abs(P[:, 1]) > .16))[:, None])
    # bottom graphic: flames and a skull-less lightning bolt, scraped by rails
    U = lambda x, y: deck((y+.405)/.81, .5+x/.205, -.0062)[2]

    def decal(poly, c, d=0.):
        """A printed shape pressed onto the curved underside."""
        k = len(S.parts)
        extr(poly, .0006, (0, 0, 0), c, 'xy', b=0)
        for q in S.parts[k:]:
            for _ in range(2):
                forge_split(q)
            q.V[:, 2] += np.array([U(x, y) for x, y in q.V[:, :2]])-.0019-d

    decal([(-.093, -.29), (.093, -.29), (.093, .29), (-.093, .29)], 'gloss#16264f')
    fl = [(-.088, -.285), (.088, -.285), (.088, .02), (.070, -.10), (.055, .09), (.036, -.07), (.012, .17), (-.012, -.06), (-.034, .10), (-.052, -.09), (-.070, .05), (-.088, -.12)]
    decal(fl, 'gloss#e8402a', .0004)
    decal([(x*.80, -.285+(y+.285)*.72) for x, y in fl], 'gloss#f5a32a', .0008)
    decal([(.010, .275), (-.052, .165), (-.008, .172), (-.034, .085), (.046, .200), (.004, .194), (.044, .275)], 'gloss#f7f1dc', .0008)
    for k in sides():
        with at(0, k*.215, 0, (0, 0, 0 if k < 0 else 180)):
            # riser, baseplate, kingpin with two bushings, winged hanger
            box(.056, .082, .004, (0, 0, .0985), 'rubber#c4302a', b=.001)
            extr(rrect(.054, .080, .008, 4), .007, (0, 0, .0915), 'metal#b8bcc0', 'xy', b=.0012)
            with at(0, .010, .092, (-28, 0, 0)):
                cyl(.0045, .048, (0, 0, -.044), 'steel', seg=12)
                for z, c in ((-.014, '#e8c81e'), (-.034, '#e8c81e')):
                    lathe([(0, 0), (.0115, 0), (.0130, .004), (.0125, .010), (.0110, .013), (0, .013)], (0, 0, z), 'rubber'+c, 20)
                for z in (-.0385, -.0005):
                    cyl(.0135, .002, (0, 0, z), 'steel', seg=20, b=.0004)
                cyl(.0085, .006, (0, 0, -.0455), 'steel', seg=6, b=.0008)
            M4.sculpt([cone_((-.052, .004, .030), (.052, .004, .030), .0098, .0098), M4.ell((0, .002, .044), (.020, .013, .020)), cone_((0, 0, .050), (0, -.024, .078), .0100, .0062), cone_((-.045, .004, .030), (0, .002, .052), .0075, .0095), cone_((.045, .004, .030), (0, .002, .052), .0075, .0095)], .010, .0036, 'metal#b8bcc0', tol=.00022)
            cyl(.0040, .226, (0, .004, .030), 'steel', axis='x', seg=12)
            for x in sides():
                for y in (-.028, .028):
                    lathe([(0, 0), (.0042, 0), (.0040, .0012), (.0020, .0014), (0, .0008)], (x*.0205, y, .1158), 'steel', 12)
                    cyl(.0042, .004, (x*.0205, y, .0880), 'steel', seg=6, b=.0004)
        for s in sides():
            with node(f"wheel_{'f' if k < 0 else 'b'}{'l' if s > 0 else 'r'}", s*.090, k*.215-k*0+(.004 if k < 0 else -.004), .030):
                with at(rot=(0, 90*s, 0)):
                    lathe([(.0110, -.0170), (.0205, -.0170), (.0262, -.0135), (.0278, -.0080), (.0280, 0), (.0278, .0080), (.0262, .0135), (.0205, .0170), (.0185, .0150), (.0110, .0135), (.0110, -.0170)], m='gloss#efe6cc', seg=36, sm=1)
                    lathe([(.0040, .0120), (.0055, .0126), (.0108, .0126), (.0110, .0115), (.0110, -.0115), (.0040, -.0115)], m='steel', seg=26)
                    torus(.0082, .0009, (0, 0, .0128), 'plastic#c4302a', seg=22, seg2=6)
                    lathe([(0, .0126), (.0066, .0126), (.0066, .0175), (.0040, .0190), (0, .0190)], m='steel', seg=6, soft=20)
                    for i in ring(3, .0222):
                        box(.0024, .0125, .0006, (0, 0, .0163), 'gloss#c4302a', (0, 14, 0), b=0)


@asset('play', 'toy-robot-windup', 'idle-and-incremental puzzle-platformer escape-room-and-hidden-object', 'toy tin')
def _():
    c, d, e, st = 'enamel#b8321f', 'enamel#3f7590', 'enamel#e6d49a', 'chrome'
    # pressed-tin torso: rounded shell, seams, tabs, printed dial panel
    loft([[(x, y, z) for x, y in rrect(.096*k, .066*k, .012, 5)] for z, k in ((.072, .93), (.0745, .985), (.079, 1), (.168, 1), (.1735, .97), (.1765, .88))], c, soft=40)
    for z in (.084, .163):
        loft([[(x, y, z+q) for x, y in rrect(.0985+h, .0685+h, .013, 5)] for q, h in ((-.0016, -.001), (-.001, 0), (.001, 0), (.0016, -.001))], c, soft=60, caps=False)
    extr(rrect(.066, .058, .006, 4), .0022, (0, -.0335, .126), e, 'xz', b=.0008)
    with at(-.0155, -.0352, .137):
        lathe([(0, 0), (.0125, 0), (.0125, .003), (.0112, .0036), (.0108, .0018), (0, .0018)], m='chrome', seg=26, rot=(90, 0, 0))
        cyl(.0106, .0006, (0, -.0021, 0), 'paint#f4efdc', axis='y', seg=22, b=0)
        for a in range(-120, 121, 40):
            with at(0, -.0028, 0, (0, a, 0)):
                box(.0008, .0005, .0024, (0, 0, .0070), 'black', b=0)
        with at(0, -.0032, 0, (0, 48, 0)):
            box(.0009, .0006, .0085, (0, 0, -.0010), 'paint#c4281e', b=0)
    with at(.0165, -.0352, .137):
        for i in range(4):
            box(.024, .0014, .0026, (0, 0, -.0095+i*.0058), 'black', b=0)
    for i, c2 in enumerate(('#ff5545', '#ffd84a', '#5ae07a', '#5ab0ff')):
        with at(-.0225+i*.015, -.0350, .1155):
            lathe([(0, 0), (.0056, 0), (.0056, .0018), (.0044, .0024), (0, .0024)], m='chrome', seg=16, rot=(90, 0, 0))
            ball(.0040, (0, -.0024, 0), 'glow'+c2+'*.9', s=(1, .7, 1), seg=12, rows=7)
    text('ZX-7', .0065, (0, -.0350, .0985), 'paint#b8321f', t=.0006)
    for x in sides():
        for z in (.0785, .1690):
            ball(.0020, (x*.040, -.0335, z), 'steel', s=(1, .5, 1), seg=10, rows=6)
        for z in (.10, .125, .15):   # rivets and folded tabs on the flanks
            box(.0012, .010, .004, (x*.0485, .015, z), c, b=.0004)
    # head: rounded tin box, lamp eyes, grille mouth, ears, sprung aerial
    lathe([(0, .1755), (.0235, .1755), (.0245, .178), (.0205, .180), (.0215, .1825), (.0205, .185), (.0190, .187), (0, .187)], m='steel', seg=30)
    with node('head', 0, 0, .187):
        loft([[(x, y, z) for x, y in rrect(.076*k, .060*k, .013, 5)] for z, k in ((0, .92), (.0025, .985), (.006, 1), (.052, 1), (.0585, .95), (.0625, .82), (.0640, .62))], d, soft=45)
        lathe([(0, 0), (.016, 0), (.014, .004), (.006, .007), (.005, .010), (0, .010)], (0, 0, .0635), c, 22)
        for s in sides():
            with at(s*.0175, -.0300, .0385):
                lathe([(.0110, 0), (.0148, 0), (.0152, .0025), (.0142, .0058), (.0122, .0062), (.0112, .0040), (.0110, 0)], m='chrome', seg=30, rot=(90, 0, 0))
                ball(.0116, (0, -.0008, 0), 'glow#ffdf86*.85', s=(1, .42, 1), seg=20, rows=10)
                ball(.0042, (0, -.0050, 0), 'gloss#20160c', s=(1, .5, 1), seg=12, rows=7)
            box(.017, .0025, .0032, (s*.0175, -.0312, .0565), c, (0, s*-12, 0), b=.0008)
            lathe([(0, 0), (.0150, 0), (.0155, .003), (.0125, .0055), (.0085, .0065), (.0070, .0120), (.0035, .0135), (0, .0135)], (s*.0375, 0, .030), 'chrome', 26, (0, s*90, 0))
        extr(rrect(.036, .0135, .003, 4), .0022, (0, -.0305, .0135), 'black', 'xz', b=0)
        for i in range(7):
            box(.0018, .0022, .0125, (-.0150+i*.0050, -.0322, .0072), 'chrome', b=.0005)
        t = np.linspace(0, 1, 90)
        tube(np.c_[.0034*np.cos(t*9*TAU), .0034*np.sin(t*9*TAU), .0725+.024*t], .0007, 'steel', 5, 0)
        rod((0, 0, .072), (0, 0, .106), .0011, 'steel', seg=6)
        ball(.0062, (0, 0, .108), 'gloss#e23a2a', seg=18, rows=12)
    for s in sides():
        n = 'l' if s > 0 else 'r'
        with node('leg_'+n, s*.0245, 0, .076):
            lathe([(0, .002), (.0125, .002), (.0125, -.004), (0, -.004)][::-1], m='steel', seg=20)
            loft([[(x, y, z) for x, y in rrect(.031*k, .036*k, .007, 4)] for z, k in ((-.058, .97), (-.056, 1), (-.006, 1), (-.003, .92))], d, soft=40)
            for z in (-.022, -.040):
                loft([[(x, y, z+q) for x, y in rrect(.0325, .0375, .007, 4)] for q in (-.0012, .0012)], st, soft=50, caps=False)
            # shoe with toe cap and drive wheels
            loft([[(x*k, y*k-.008, z) for x, y in rrect(.041, .072, .013, 5)] for z, k in ((-.076, .98), (-.0745, 1), (-.066, 1), (-.0605, .93), (-.057, .74))], c, soft=40)
            loft([[(x, y-.008, z) for x, y in rrect(.0425, .0735, .013, 5)] for z in (-.0735, -.0705)], st, soft=50, caps=False)
            for q in (-.030, .012):
                cyl(.0055, .044, (0, q, -.0725), 'rubber#1a1a1c', axis='x', seg=14)
        with node('arm_'+n, s*.0505, 0, .152):
            lathe([(0, 0), (.0165, 0), (.0170, .003), (.0150, .0080), (.0090, .0110), (0, .0118)], m='chrome', seg=26, rot=(0, s*90, 0))
            loft([[(s*.0100+x, y, z) for x, y in rrect(.0185*k, .0240*k, .006, 4)] for z, k in ((-.056, .96), (-.054, 1), (.004, 1), (.008, .86))], c, soft=40)
            for z in (-.014, -.022, -.030):
                loft([[(s*.0100+x, y, z+q) for x, y in rrect(.0198, .0253, .006, 4)] for q in (-.0010, .0010)], st, soft=50, caps=False)
            lathe([(0, -.056), (.0065, -.056), (.0065, -.063), (0, -.063)][::-1], (s*.0100, 0, 0), 'steel', 14)
            a = np.radians(np.linspace(-150, 150, 16))
            for q in (0,):
                loft([[(s*.0100+r*math.sin(t_), y, -.0725+r*math.cos(t_)) for r, y in ((.0068, -.0055), (.0110, -.0055), (.0110, .0055), (.0068, .0055))] for t_ in a], 'chrome', soft=40)
    with node('key', 0, .033, .128):
        lathe([(0, 0), (.0075, 0), (.0075, .002), (.0036, .003), (.0036, .020), (0, .020)], m='brass', seg=18, rot=(-90, 0, 0))
        for s in sides():
            tube([(s*(.0115+.0100*math.cos(t)), .0225, .0100*math.sin(t)*1.15) for t in np.linspace(0, TAU, 21)[:-1]], .0027, 'brass', 8, 0, True, flat=.8)


@asset('play', 'pinball-table', 'pinball classic-arcade-shooter', 'machine arcade')
def _():
    n = 'gloss#1a2454'
    red, yel, cy = 'gloss#e2352f', 'gloss#f5c22e', 'gloss#36b8c8'
    with at(0, 0, .80, (6.5, 0, 0)):
        for s in sides():
            box(.032, 1.32, .30, (s*.338, 0, -.03), n, b=.004)
            # stencilled flames down each side
            x = s*.3552
            fl = [(-.62, .02), (.55, .02), (.30, .06), (.48, .13), (.12, .09), (.25, .20), (-.10, .12), (-.02, .235), (-.32, .14), (-.28, .25), (-.62, .16)]
            extr(fl, .0016, (x, 0, -.01), red, 'yz', b=0); extr([(y*.92-.04, .02+(z-.02)*.66) for y, z in fl], .0016, (x+s*.0012, 0, -.01), yel, 'yz', b=0)
            box(.034, 1.34, .016, (s*.338, 0, .270), 'chrome', b=.004)
            lathe([(0, 0), (.024, 0), (.024, .006), (.017, .010), (.016, .022), (0, .022)], (s*.352, -.55, .175), 'chrome', 20, (0, s*90, 0)); lathe([(0, .010), (.013, .010), (.013, .028), (.010, .031), (0, .031)], (s*.352, -.55, .175), red, 18, (0, s*90, 0))
        box(.645, .032, .30, (0, .645, -.03), n, b=.004)
        box(.645, .032, .235, (0, -.645, -.03), n, b=.004)
        box(.70, .060, .026, (0, -.650, .205), 'chrome', b=.008)
        # playfield with printed art under lacquer
        def art(P):
            x, y = P[:, 0], P[:, 1]
            a, r = np.arctan2(y+.02, x), np.hypot(x, y+.02)
            c = np.where((np.sin(a*14) > 0)[:, None], lin('#1f6f86'), lin('#17506e'))
            c = np.where((r < .115)[:, None], lin('#f5c22e'), c); c = np.where((r < .085)[:, None], lin('#e2352f'), c); c = np.where((r < .05)[:, None], lin('#f7efdc'), c)
            c = np.where((np.abs(np.hypot(x, y-.33)-.235) < .012)[:, None], lin('#f5c22e'), c)
            c = np.where((np.abs(x) > .245)[:, None], lin('#c98a3e'), c)
            return np.where((y < -.44)[:, None], lin('#231a4a'), c)
        paint(sheet(lambda u, v: ((u-.5)*.645, (v-.5)*1.26, .130), 60, 110, 'gloss#ffffff', 0, soft=80), art)
        box(.645, 1.26, .012, (0, 0, .115), 'wood#a87c4a', b=0)
        # pop bumpers with skirts and lit caps
        for i, (x, y, c) in enumerate(((-.115, .33, '#ff5a6a'), (.095, .37, '#ffd84a'), (-.005, .20, '#5ad0ff'))):
            with at(x, y, .131):
                lathe([(0, 0), (.054, 0), (.050, .006), (.040, .010), (.038, .030), (0, .030)], m='gloss#f2f0ea', seg=30)
                torus(.046, .0032, (0, 0, .020), 'chrome', seg=30, seg2=6)
                lathe([(0, .036), (.046, .036), (.057, .041), (.056, .046), (.030, .054), (0, .056)], m='glow'+c+'*.85', seg=30)
                extr(star(8, .038, .020), .003, (0, 0, .0535), 'gloss#f7f3e2', 'xy', b=0)
        # flippers, slings, lanes, targets
        for s in sides():
            with node(f"flipper_{'l' if s < 0 else 'r'}", s*.112, -.43, .134):
                q = np.vstack([arc(.0135, 90, 270, 8) if s > 0 else arc(.0135, -90, 90, 8)])
                w = [(0, .0135), (-s*.078, -.0265), (-s*.0825, -.0335), (-s*.076, -.040), (0, -.0135), (s*.0125, -.005), (s*.0125, .005)]
                extr(w if s > 0 else w[::-1], .022, m='gloss#f0ede2', plane='xy', b=.002)
                tube([(x*1.03, y*1.03, .011) for x, y in w], .0032, red, 6, 0, True)
                lathe([(0, .020), (.009, .020), (.009, .026), (0, .027)], m='chrome', seg=16)
            T = [(s*.205, -.19), (s*.205, -.335), (s*.128, -.385)]
            extr(T if s < 0 else T[::-1], .030, (0, 0, .131), 'gloss#f2f0ea', 'xy', b=.003)
            tube([(x, y, .150) for x, y in inset(np.array(T if s < 0 else T[::-1]), -.007)], .0040, red, 6, 0, True)
            for x, y in T:
                lathe([(0, 0), (.006, 0), (.006, .034), (.0075, .036), (.005, .042), (0, .043)], (x, y, .131), 'chrome', 12)
            tube([(s*.245, -.12, .146), (s*.245, -.34, .146), (s*.215, -.41, .146), (s*.150, -.450, .146)], .0034, 'chrome', 8, 4)
            for x, y in ((s*.245, -.14), (s*.243, -.33), (s*.155, -.448)):
                rod((x, y, .13), (x, y, .146), .003, 'chrome', seg=8)
            for k in range(3):
                with at(s*.236, .02+k*.052, .131, (0, 0, s*72)):
                    box(.040, .006, .030, m=(red, yel, cy)[k], b=.002); box(.030, .010, .006, (0, .006, 0), 'steel', b=0)
        # habitrail ramp, orbit guide, spinner, inserts
        R_ = spline([(-.262, -.05, .150), (-.262, .22, .165), (-.225, .43, .205), (-.05, .525, .222), (.13, .50, .218), (.215, .36, .205), (.232, .12, .185), (.232, -.08, .160)], 7)
        T_ = np.gradient(R_, axis=0)
        X_ = np.cross(T_, [0, 0, 1.])
        X_ /= np.linalg.norm(X_, axis=1)[:, None]
        for o, z in ((-.018, .014), (.018, .014), (-.009, 0), (.009, 0)):
            tube(R_+X_*o+[0, 0, z], .0021, 'chrome', 6, 0)
        for i in range(2, len(R_), 6):
            p, x = R_[i], X_[i]
            tube([p+x*.018+[0, 0, .014], p+x*.013+[0, 0, .004], p-[0, 0, .003], p-x*.013+[0, 0, .004], p-x*.018+[0, 0, .014]], .0018, 'chrome', 5, 0)
            if i % 12 == 2:
                rod((p[0], p[1], .13), p-[0, 0, .003], .003, 'chrome', seg=8)
        extr(np.vstack([arc(.305, 0, 180, 26, 0, .30), arc(.298, 180, 0, 26, 0, .30)]), .026, (0, 0, .131), 'chrome', 'xy', b=0)
        for i in range(9):
            a = math.radians(200+i*17.5)
            cyl(.0095, .0014, (.155*math.cos(a), -.02+.155*math.sin(a), .1302), 'glow'+('#ff5a6a', '#ffd84a', '#5ad0ff')[i % 3]+'*.9', seg=16, b=0)
        for i in range(3):
            extr([(-.010, 0), (.010, 0), (0, .022)], .0014, (-.05+i*.05, -.30, .1302), 'glow#ffe9a0*.9', 'xy', b=0)
        ball(.0135, (.291, -.42, .1445), 'chrome', seg=22, rows=14)
        box(.006, .82, .028, (.268, -.18, .131), 'steel', b=.001)
        extr([(-.225, -.62), (.225, -.62), (.225, -.50), (.115, -.475), (-.115, -.475), (-.225, -.50)], .040, (0, 0, .131), 'gloss#14142a', 'xy', b=.003)
        text('3 BALLS  1 COIN', .021, (0, -.56, .172), 'paint#f7f3e2', (-90, 0, 0), t=.0015)
        box(.645, 1.262, .005, (0, 0, .262), 'glass#cfe0e6', b=0)
        # plunger and coin door on the front
        with at(.285, -.662, .105):
            lathe([(0, 0), (.026, 0), (.026, .006), (.014, .010), (.012, .030), (.0045, .032), (.0045, .085), (.012, .088), (.015, .096), (.013, .106), (0, .110)], m='chrome', seg=22, rot=(90, 0, 0))
        with at(-.02, -.663, -.010):
            box(.30, .010, .190, m='gunmetal', b=.003)
            for s in sides():
                box(.055, .008, .065, (s*.07, -.008, .10), 'glow#ff4030*.9', b=.003); box(.055, .008, .045, (s*.07, -.008, .035), 'black', b=.003)
            lathe([(0, 0), (.011, 0), (.010, .006), (0, .006)], (0, -.005, .09), 'brass', 14, (90, 0, 0))
        lathe([(0, 0), (.015, 0), (.015, .008), (.011, .010), (0, .010)], (-.25, -.661, .11), 'glow#ffd84a', 16, (90, 0, 0))
    # back box: lit glass, score reels, topper
    with at(0, .640, 1.13):
        box(.74, .21, .72, (0, 0, 0), n, b=.008)
        box(.68, .008, .655, (0, -.107, .035), 'black', b=.002)
        box(.645, .005, .44, (0, -.1125, .225), 'glow#3a1a78*.9', b=0)
        for i in range(12):
            a, b = math.radians(i*30-5), math.radians(i*30+7)
            f = lambda t: np.array([math.cos(t), math.sin(t)])
            L = lambda t: min(.318/max(abs(math.cos(t)), 1e-6), .215/max(abs(math.sin(t)), 1e-6))
            extr([f(a)*.05, f(a)*L(a), f(b)*L(b), f(b)*.05], .0018, (0, -.1155, .445), 'glow#ff7a2a*.85', 'xz', b=0)
        extr(circ(.120, 40), .0018, (0, -.1170, .465), 'glow#ffd84a*.9', 'xz', b=0)
        extr(star(9, .100, .062), .0018, (0, -.1185, .465), 'glow#ff3a5a*.9', 'xz', b=0)
        text('NOVA', .088, (0, -.121, .425), 'glow#fff8dc*1.2', t=.004)
        text('STRIKE', .046, (0, -.119, .265), 'glow#8af0ff*1.2', t=.003)
        for s in sides():
            box(.250, .006, .070, (s*.165, -.112, .085), 'gloss#0c0c10', b=.002)
            text(('024650', '118300')[s > 0], .038, (s*.165, -.1165, .101), 'glow#ff8a3a*1.3', t=.0015)
        for x in sides():
            box(.020, .218, .72, (x*.366, 0, 0), 'chrome', b=.005)
        box(.75, .22, .022, (0, 0, .720), 'chrome', b=.006)
        lathe([(0, 0), (.050, 0), (.050, .012), (.038, .016), (.036, .060), (.022, .082), (0, .088)], (0, 0, .742), 'glow#ff3a2a*.9', 24)
        torus(.050, .005, (0, 0, .750), 'chrome', seg=26, seg2=6)
    box(.50, .15, .10, (0, .635, 1.045), n, b=.006)
    for x in sides():
        for y in sides():
            h = .800 if y < 0 else .945
            box(.046, .046, h-.045, (x*.326, y*.632, .045), 'chrome', b=.008)
            lathe([(0, 0), (.028, 0), (.030, .008), (.012, .014), (.010, .05), (0, .05)], (x*.326, y*.632, 0), 'steel', 18)
            for z in (h-.03, h-.09):
                lathe([(0, 0), (.010, 0), (.009, .005), (0, .007)], (x*.350, y*.632, z), 'steel', 12, (0, x*90, 0))


@asset('play', 'dice-set-polyhedral', 'digital-board-game isometric-crpg deckbuilder-roguelike tactics-rpg', 'rpg tabletop')
def _():
    from scipy.spatial import ConvexHull
    g, e = (1+5**.5)/2, (-1, 1)
    cube = [(x, y, z) for x in e for y in e for z in e]
    d10 = [(math.cos(i*TAU/10), math.sin(i*TAU/10), .1055*(-1)**i) for i in range(10)]+[(0, 0, 1.0), (0, 0, -1.0)]
    sets = (('d4', [(1, 1, 1), (1, -1, -1), (-1, 1, -1), (-1, -1, 1)], .0165, '#5a1f9a', '#c07ae8'), ('d6', cube, .0140, '#8a1220', '#e0483a'),
            ('d8', [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)], .0145, '#0f5a38', '#46b87a'), ('d10', d10, .0140, '#23262e', '#6a7280'),
            ('d12', cube+[t for a in e for b in e for t in ((0, a/g, b*g), (a/g, b*g, 0), (b*g, 0, a/g))], .0145, '#b8620e', '#f7b83a'),
            ('d20', [tuple(v) for v in ico(0)[0]], .0160, '#123f8a', '#58a8f0'))
    spots = ((-.034, .022), (.004, .034), (.040, .014), (-.040, -.018), (.030, -.024), (-.006, -.010))
    yaw = (12, 28, -20, 40, 5, -14)
    for i, ((nm, P, R0, c0, c1), (x0, y0)) in enumerate(zip(sets, spots)):
        P = np.array(P, float)
        P = P/np.linalg.norm(P, axis=1).max()*R0
        H = ConvexHull(P)
        eq = []
        for q in H.equations:
            if not any(np.allclose(q, w, atol=1e-4) for w in eq):
                eq.append(q)
        eq = np.array(eq)
        # rest on a face
        N = eq[0, :3]
        ax = np.cross(N, (0, 0, -1.))
        sn, cs = np.linalg.norm(ax), -N[2]
        if sn > 1e-9:
            k = ax/sn
            M = np.array([[0, -k[2], k[1]], [k[2], 0, -k[0]], [-k[1], k[0], 0]])
            M = np.eye(3)+sn*M+(1-cs)*M @ M
            P, eq = P @ M.T, np.c_[eq[:, :3] @ M.T, eq[:, 3]]
        with at(x0, y0, -P[:, 2].min(), (0, 0, yaw[i])):
            # rounded body: every face shrunk a little, joined by a bevel, in swirled resin
            b = R0*.055
            pts = []
            for q in eq:
                f = P[np.abs(P @ q[:3]+q[3]) < R0*.02]
                c = f.mean(0)
                r = np.linalg.norm(f-c, axis=1).min()
                pts.append(c+(f-c)*(1-b*1.7/r))
                pts.append(c+(f-c)*(1-b*.7/r)-q[:3]*b*.28)
            n0 = len(S.parts)
            hull(np.vstack(pts), 'gloss#ffffff', soft=20)
            p = S.parts[n0]
            for _ in range(2):
                forge_split(p)
            s1 = 90+i
            paint(p, lambda X: blend(np.clip(.5+1.1*waves(X+.004*np.c_[waves(X, 90, s1), waves(X, 90, s1+1), waves(X, 90, s1+2)], 70, s1+5), 0, 1), c0, c0, c1, c0))
            # engraved, gilded numbers
            for j, q in enumerate(eq):
                f = P[np.abs(P @ q[:3]+q[3]) < R0*.02]
                c, nn = f.mean(0), q[:3]
                r = np.linalg.norm(f-c, axis=1).min()
                if nn[2] < -.5:
                    continue
                u = f[np.argmax(f[:, 2])]-c if nn[2] < .95 else np.array([.3, 1, 0])
                u = u-nn*(u @ nn)
                u /= np.linalg.norm(u)
                v = np.cross(u, nn)   # text runs along v with u up
                num = str((j*7+3) % len(eq)+1) if nm != 'd10' else str((j*3) % 10)
                h = r*{'d4': .55, 'd6': .80, 'd8': .52, 'd10': .50, 'd12': .62, 'd20': .42}[nm]
                M = np.c_[v, -nn, u]
                k = len(S.parts)
                text(num, h, (0, 0, -h/2), 'gold', t=R0*.03)
                for t in S.parts[k:]:
                    place_(t, M, c+nn*R0*.006)
    # a leather dice cup and a velvet pouch cord behind them
    lathe([(0, .002), (.0235, .002), (.0250, .006), (.0245, .044), (.0262, .0475), (.0252, .050), (.0232, .0485), (.0222, .010), (0, .009)], (-.004, .078, 0), 'leather~.15#5a3018', 40)
    for z in (.008, .040):
        torus(.0254, .0013, (-.004, .078, z), 'leather~.15#3a1c0c', seg=36, seg2=6)
    for i in range(26):
        a = i*TAU/26
        tube([(-.004+.0252*math.cos(a), .078+.0252*math.sin(a), .0445), (-.004+.0258*math.cos(a), .078+.0258*math.sin(a), .0462)], .0004, 'rope#d8c08a', 4, 0)
    with at(-.004, .078, .024):
        extr(star(6, .0085, .0042), .0008, (0, -.0252, 0), 'gold', 'xz', b=0)


def forge_split(p):
    """Every triangle into four, keeping flat faces flat."""
    V, F = p.V, p.F
    a, b, c = (V[F[:, k]] for k in range(3))
    W = np.vstack([V, (a+b)/2, (b+c)/2, (c+a)/2])
    n, m = len(V), len(F)
    ab, bc, ca = n+np.arange(m), n+m+np.arange(m), n+2*m+np.arange(m)
    L = p.local
    p.local = np.vstack([L]+[(L[F[:, i]]+L[F[:, (i+1) % 3]])/2 for i in range(3)])
    p.V = W
    p.F = np.vstack([np.c_[F[:, 0], ab, ca], np.c_[ab, F[:, 1], bc], np.c_[ca, bc, F[:, 2]], np.c_[ab, bc, ca]])
    p.edge, p.tint, p.uv, p.nrm = None, None, None, None


def place_(p, M, c):
    """Move a part built at the current frame's origin onto a face with axes M at c, both in that frame."""
    A = np.asarray(S.stack[-1])
    R, o = A[:3, :3], A[:3, 3]
    X = (p.V-o) @ np.linalg.inv(R).T
    p.V = (X @ M.T+c) @ R.T+o


@asset('play', 'golf-hole-flag', 'golf-and-mini-golf', 'sport course')
def _():
    # a mown green with stripes, a fringe of longer grass, a bunker edge and a cup with a liner
    H = lambda x, y: .070+.030*np.sin(x*1.9+.5)*np.cos(y*1.6)+.018*np.sin(y*3.1+x)
    R1 = lambda a: 1.02+.07*np.sin(a*3+.6)+.05*np.sin(a*5)

    def turf(u, v):
        a = u*TAU
        r = .056+(R1(a)-.056)*v**.9
        x, y = r*math.cos(a), r*math.sin(a)
        e = max(0, v-.93)/.07
        return x, y, H(x, y)*(1-e**2)+.0
    p = sheet(turf, 90, 34, 'leaf#ffffff', 0, soft=80)

    def green(P):
        r = np.hypot(P[:, 0], P[:, 1])/R1(np.arctan2(P[:, 1], P[:, 0]))
        st = np.sin((P[:, 0]*.8+P[:, 1]*.6)*TAU/.30)
        c = blend(np.clip(.5+.5*np.tanh(st*4)+.18*waves(P, 9, 3), 0, 1), '#4f8f34', '#6cab46')
        f = np.clip((r-.70)/.06, 0, 1)[:, None]
        return np.where((P[:, 2] < .012)[:, None], lin('#5a4028'), c*(1-f)+lin('#3f7228')*f*(1+.2*waves(P, 14, 6))[:, None])
    paint(p, green)
    a_ = np.arange(48)*TAU/48
    loft([[(R1(a)*k*math.cos(a), R1(a)*k*math.sin(a), z) for a in a_] for z, k in ((0, .99), (.02, 1.0), (.034, .985))], 'soil#5a4028', soft=60)
    z0 = float(H(0, 0))
    lathe([(.0540, -.006), (.0575, .0008), (.0560, .0015), (.0540, .0005), (.0532, -.055), (0, -.056), (0, -.058), (.0545, -.058)], (0, 0, z0), 'gloss#f2f2ee', 44)
    g_ = S.rng
    pts = []
    while len(pts) < 330:
        a, q = g_.uniform(0, TAU), g_.uniform(.80, .985)
        r = R1(a)*q
        pts.append((r*math.cos(a), r*math.sin(a)))
    for x, y in pts[:130]:
        tuft(16, .060, .0055, .045, at_=(x, y, float(H(x, y))*(1-(max(0, math.hypot(x, y)/R1(math.atan2(y, x))-.93)/.07)**2)-.006), tint=('#2f6420', '#8fbf52'))
    # daisies and a few leaves in the rough
    for i, (x, y) in enumerate(pts[130:150]):
        with at(x, y, float(H(x, y))+.01):
            rod((0, 0, 0), (.004, 0, .045), .0011, 'leaf#5f9a3a', seg=5)
            for k in ring(8, .0045):
                extr([(0, -.0016), (.0075, -.0022), (.0095, 0), (.0075, .0022), (0, .0016)], .0005, (0, 0, .045), 'leaf#f4f2ea', 'xy', b=0)
            ball(.0036, (0, 0, .046), 'leaf#f0c030', s=(1, 1, .6), seg=8, rows=5)
    # tapered pin with bands, knob, and a flag that flies
    lathe([(0, -.05), (.0095, -.05), (.0095, 0), (.0088, .9), (.0062, 2.10), (0, 2.10)], (0, 0, z0), 'gloss#f2f2ee', 18)
    for z in (.45, .85, 1.25):
        lathe([(.0070, 0), (.0101-.0011*z, .001), (.0101-.0012*z, .199), (.0070, .20)], (0, 0, z0+z), 'gloss#d8352b', 18)
    lathe([(0, 0), (.010, 0), (.013, .008), (.012, .018), (.006, .026), (0, .027)], (0, 0, z0+2.10), 'brass', 18)

    def cloth_(u, v):
        w = .050*math.sin(u*7.5-v*1.2)*u**.7+.016*math.sin(u*15+v*4)*u
        return .010+.50*u-.025*u*u, w, z0+1.735+.34*v-.055*u*u-.018*math.sin(u*6+v)*u
    p = sheet(cloth_, 44, 18, 'cloth~.5#ffffff', .0025, soft=80)
    paint(p, lambda P: np.where((np.hypot((P[:, 0]-.25)*1.0, (P[:, 2]-z0-1.893)) < .098)[:, None], lin('#f4f2ea'), lin('#cf2f26'))*(1+.05*waves(P, 14, 2))[:, None])
    for s in sides():
        with at(.25, 0, z0+1.835):
            k = len(S.parts)
            text('18', .115, (0, 0, 0), 'cloth~.5#1d2a5c', (0, 0, 0 if s < 0 else 180), t=.002)
            for q in S.parts[k:]:
                for _ in range(2):
                    forge_split(q)
                u = np.clip((q.V[:, 0]-.010)/.48, 0, 1)
                v = np.clip((q.V[:, 2]-z0-1.735+.055*u*u)/.34, 0, 1)
                q.V[:, 1] += .050*np.sin(u*7.5-v*1.2)*u**.7+.016*np.sin(u*15+v*4)*u+s*.0050
    for v in (.06, .94):
        torus(.0095, .0022, (0, 0, z0+1.735+.34*v), 'brass', seg=16, seg2=6)
    # ball by the cup, pitch mark, marker coin
    bx, by = .30, -.36
    bz = float(H(bx, by))
    with at(bx, by, bz+.0208, (20, 30, 0)):
        Vb, Fb = ico(4)
        from scipy.spatial import cKDTree
        D_ = ico(2)[0]
        d, _ = cKDTree(D_).query(Vb)
        k = 1-.030*np.clip(1-(d/.120)**2, 0, 1)
        emit(Vb*.0214*k[:, None], Fb, 'gloss#f6f6f2', soft=80)
    cyl(.012, .0016, (.42, -.30, float(H(.42, -.30))), 'gold', seg=20)


# ---- military
@asset('military', 'assault-rifle-carbine', WAR+' battle-royale tactical-fps', 'weapon gun firearm')
def _():
    g, b = 'gunmetal', 'black'
    box(.034, .2, .055, (0, .02, .0), g, b=.006)
    box(.03, .18, .045, (0, .03, -.04), g, b=.006)
    box(.022, .4, .012, (0, -.08, .053), b)
    for i in range(18):
        box(.024, .011, .007, (0, -.27+i*.022, .064), b, b=.001)
    box(.044, .24, .05, (0, -.2, .003), b, b=.012)
    for i in range(5):
        for s in sides():
            box(.006, .028, .012, (s*.022, -.29+i*.045, .022), 'rubber', b=.002)
    cyl(.009, .24, (0, -.42, .028), 'darksteel', axis='y', seg=14)
    cyl(.013, .05, (0, -.54, .028), 'darksteel', axis='y', seg=12)
    box(.01, .015, .05, (0, -.34, .045), b)
    q = np.array([(-.03, 0), (.03, 0), (.022, -.09), (.002, -.17), (-.058, -.155), (-.036, -.08)])
    extr(q, .022, (0, -.03, -.035), g, 'yz', b=.004)
    extr(q*[.6, .8]+[-.005, -.02], .025, (0, -.03, -.035), g, 'yz', b=.002)
    extr([(.055, -.03), (.09, -.03), (.12, -.13), (.085, -.14)], .028, m=b, plane='yz', b=.008)
    tube([(0, .055, -.035), (0, .05, -.075), (0, 0, -.075), (0, -.004, -.035)], .003, g, 6)
    box(.006, .008, .025, (0, .03, -.066), 'darksteel')
    cyl(.014, .14, (0, .19, .025), g, axis='y')
    extr([(.16, .05), (.33, .05), (.335, -.075), (.29, -.075), (.24, -.01), (.16, 0)], .036, m=b, plane='yz', b=.01)
    box(.036, .012, .13, (0, .338, -.08), 'rubber')
    box(.036, .07, .035, (0, .0, .068), b, b=.006)
    cyl(.013, .072, (0, .0, .1), b, axis='y')
    cyl(.0115, .074, (0, .0, .1), 'gloss#a8322a', axis='y')
    box(.003, .05, .018, (.018, .0, .03), 'darksteel')


@asset('military', 'frag-grenade', WAR, 'weapon explosive throwable')
def _():
    g = 'enamel#4c5a34'

    def f(u, v):
        t, p = v*math.pi, u*TAU
        k = .029*(1-.09*(abs(math.sin(p*4)) < .25)-.09*(abs(math.sin(t*4)) < .28))
        return k*math.sin(t)*math.cos(p), k*math.sin(t)*math.sin(p), .038-1.25*k*math.cos(t)
    sheet(f, 48, 24, g, 0, soft=35)
    cyl(.012, .018, (0, 0, .07), 'darksteel', seg=14)
    box(.018, .018, .014, (0, 0, .086), 'gunmetal')
    tube([(-.004, 0, .102), (.016, 0, .102), (.031, 0, .088), (.038, 0, .05), (.036, 0, .02)], .0045, g, 6, 4, flat=.35)
    torus(.0125, .0011, (-.016, -.012, .088), 'steel', axis='y', seg=20, seg2=6)
    rod((-.012, 0, .093), (.012, 0, .093), .0012, 'steel', seg=5)


@asset('military', 'main-battle-tank', WAR+' base-building-rts vehicular-combat', 'vehicle armour')
def _():
    g = 'enamel#5b6340'
    hull([(x, y, z) for x in (-1.1, 1.1) for y, z in ((-3.3, 1.05), (-2.7, .5), (3.1, .5), (3.4, 1.2))], g)
    hull([(x, y, z) for x in (-1.75, 1.75) for y, z in ((-3.4, 1.05), (-3.35, 1.15), (-1.9, 1.42), (3.45, 1.42), (3.45, 1.05))], g)
    for s in sides():
        q = np.vstack([arc(.36, 100, 250, 7, -2.95, .7), [(-1.95, .02), (1.95, .02)], arc(.36, -70, 80, 7, 2.95, .7)])
        extr(q, .52, (s*1.43, 0, 0), 'rubber#26241f', 'yz', b=.02)
        p = np.vstack([q, q[:1]])
        L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))]
        for t in np.linspace(0, L[-1], 54, endpoint=False):
            (y, z), (y2, z2) = [[np.interp((t+d) % L[-1], L, p[:, i]) for i in range(2)] for d in (0, .02)]
            box(.6, .14, .05, (s*1.43, y, z), 'blackiron', (math.degrees(math.atan2(z2-z, y2-y)), 0, 0), c=True)
        for i in range(6):
            for r, w, m in ((.33, .3, g), (.24, .32, 'rubber'), (.1, .36, g)):
                cyl(r, w, (s*1.6, -1.95+i*.78, .38), m, axis='x', seg=22)
        for y in (-2.95, 2.95):
            cyl(.3, .34, (s*1.6, y, .7), g, axis='x', seg=12)
        for i in range(5):
            box(.05, 1.18, .42, (s*1.77, -2.4+i*1.2, .85), g, b=.015)
        box(.3, .12, .2, (s*1.2, -3.2, 1.22), 'black')
        cyl(.07, .05, (s*1.2, -3.27, 1.32), 'glow#fff2cc', axis='y')
        cyl(.09, .3, (s*.9, 3.45, 1.2), 'rust', axis='y')
    with node('turret', 0, .1, 1.42):
        b = np.array([(-.7, -1.35), (.7, -1.35), (1.35, -.3), (1.3, 1.3), (.9, 1.7), (-.9, 1.7), (-1.3, 1.3), (-1.35, -.3)])
        cyl(1.05, .1, (0, 0, -.02), 'blackiron', seg=32)
        hull(np.vstack([np.c_[b, np.full(8, .06)], np.c_[b*1.04, np.full(8, .3)], np.c_[b*.78+[0, .12], np.full(8, .78)]]), g)
        cyl(.32, .16, (.45, .35, .76), g, seg=20)
        cyl(.28, .05, (.45, .35, .92), g, seg=20)
        cyl(.27, .06, (-.5, .3, .77), g, seg=20)
        box(.08, .55, .12, (.45, -.1, 1.0), 'gunmetal')
        cyl(.022, .7, (.45, -.6, 1.07), 'gunmetal', axis='y')
        box(2.0, .5, .4, (0, 1.85, .25), g, b=.03)
        for s in sides():
            for i in range(4):
                cyl(.045, .24, (s*1.22, -.35+i*.13, .5), 'gunmetal', rot=(0, s*50, 0))
        rod((-.9, 1.4, .7), (-.95, 1.6, 2.6), .012, 'black')
    with node('gun', 0, -1.15, 1.82):
        box(.62, .5, .46, (0, .02, -.23), g, b=.08)
        cyl(.1, 4.0, (0, -2.1, 0), g, axis='y', seg=18)
        cyl(.14, .7, (0, -2.1, 0), g, axis='y', seg=18)
        pipe(.13, .066, .18, (0, -4.12, 0), g, 18, axis='y')
    for i in range(6):
        box(1.8, .08, .03, (0, 2.2+i*.17, 1.415), 'black')


@asset('military', 'sandbag-barricade', WAR+' extraction-shooter', 'cover defence')
def _():
    for r in range(5):
        n = 6-(r % 2)
        for i in range(n):
            x = (i-(n-1)/2)*.44
            with at(x, .14*(x/1.2)**2, .09+r*.145, (0, rand(-4, 4), rand(-6, 6)-10*x)):
                c = pick('canvas#a48f67', 'canvas#998660', 'canvas#ad9a72')
                blob(.24, m=c, s=(1, .62, .37), n=.05, freq=5, sub=2)
                tube([(.2, -.05, 0), (.25, 0, .01), (.2, .05, 0)], .012, c, 6)
    for x in (-.95, -.3, .5):
        tuft(8, .16, .012, .08, at_=(x, -.2, 0))


@asset('military', 'ammo-crate-open', WAR, 'supply loot')
def _():
    g = 'wood#6b6b45'
    for s in sides():
        box(.7, .02, .26, (0, s*.17, .02), g)
        box(.02, .32, .26, (s*.34, 0, .02), g)
        for x in sides():
            box(.05, .015, .28, (x*.27, s*.187, .01), 'blackiron')
        tube([(s*.35, -.07, .2), (s*.39, -.06, .18), (s*.39, .06, .18), (s*.35, .07, .2)], .009, 'rope')
    box(.66, .32, .02, (0, 0, .01), g)
    with node('lid', 0, .185, .28, (-105, 0, 0)):
        box(.72, .37, .025, (0, -.185, 0), g)
        for x in sides():
            box(.05, .36, .01, (x*.27, -.185, .025), 'blackiron')
    for r in range(3):
        for i in range(14):
            with at(-.29+i*.0445, -.105+r*.105, .1):
                lathe([(0, 0), (.0165, 0), (.0165, .1), (.0125, .115), (.0125, .13), (0, .13)], m='brass', seg=12)
                lathe([(.012, .13), (.0115, .15), (.006, .175), (0, .182)], m='copper', seg=12)
    box(.64, .31, .08, (0, 0, .03), 'soil')
    for i in range(4):
        box(.05, .006, .06, (-.14+i*.09, -.181, .13), 'paint#e8d9a0', b=.001)


@asset('military', 'radio-field-set', WAR+' point-and-click-adventure', 'communications electronics')
def _():
    box(.34, .18, .26, (0, 0, 0), 'enamel#59603f', b=.012)
    box(.31, .012, .22, (0, -.09, .02), 'gunmetal')
    box(.1, .01, .07, (-.08, -.098, .15), 'glow#ffd88a')
    rod((-.08, -.105, .155), (-.06, -.105, .205), .0012, 'black', seg=4)
    for x, z, r in ((.06, .18, .022), (.12, .18, .016), (.03, .11, .014), (.08, .11, .014), (.13, .11, .014)):
        cyl(r, .022, (x, -.104, z), 'black', axis='y', seg=16)
        box(.003, .004, r*.8, (x, -.116, z), 'white', b=0)
    for i in range(6):
        box(.09, .006, .005, (-.085, -.098, .05+i*.012), 'black', b=0)
    for x in (.03, .07, .11):
        cyl(.005, .02, (x, -.105, .06), 'steel', axis='y', seg=8, rot=(20, 0, 0))
    tube([(-.1, 0, .255), (-.1, 0, .3), (.1, 0, .3), (.1, 0, .255)], .008, 'leather', sm=0)
    cyl(.012, .04, (.14, .06, .255), 'black')
    rod((.14, .06, .29), (.17, .1, 1.05), .003, 'steel', r2=.0015)
    with at(.27, -.06, .035, (0, 80, 20)):
        box(.045, .04, .15, (0, 0, -.06), 'black', b=.015)
        for z in (-.075, .085):
            cyl(.032, .035, (0, -.015, z), 'black', axis='y')
    tube([(.17, -.08, .05), (.21, -.12, .02), (.24, -.1, .06), (.22, -.06, .03), (.26, -.06, .04)], .004, 'rubber', 6, 6)


@asset('military', 'watchtower-wooden', WAR+' '+TOWN, 'building lookout')
def _():
    for x in sides():
        for y in sides():
            beam((x*1.5, y*1.5, 0), (x*1.05, y*1.05, 4.6), .18, .18, 'pine')
            beam((x*1.0, y*1.0, 4.5), (x*1.0, y*1.0, 6.8), .12, .12, 'pine')
    for k in range(2):
        z0, z1 = .3+k*2.1, 2.3+k*2.1
        w0, w1 = 1.5-.45*z0/4.6, 1.5-.45*z1/4.6
        for i in ring(4):
            beam((w0, -w0, z0), (w1, w1, z1), .05, .12, 'pine', (1, 0, 0))
            beam((w0+.06, w0, z0), (w1+.06, -w1, z1), .05, .12, 'pine', (1, 0, 0))
            beam((w1, -w1, z1), (w1, w1, z1), .07, .12, 'pine')
    planks(2.9, 2.9, .07, 12, (0, 0, 4.6), 'oak', wob=.04)
    for i in ring(4):
        for k in range(8):
            if i == 0 and k in (3, 4):
                continue
            box(.03, .3, .95, (1.32, -1.2+k*.343, 4.67), 'oak', (0, 0, rand(-1, 1)))
        box(.1, 2.7, .08, (1.32, 0, 5.62), 'pine')
    hip(2.4, 2.4, 1.1, (0, 0, 6.8), 'straw', .4)
    for i in range(11):
        x = 1.72-.028*i
        rod((x, -.22, .3+i*.42), (x, .22, .3+i*.42), .025, 'oak', seg=7)
    for s in sides():
        rod((1.76, s*.22, 0), (1.4, s*.22, 5.3), .035, 'oak', seg=8)
    cyl(.2, .2, (0, -1.35, 5.85), 'gunmetal', axis='y')
    cyl(.17, .21, (0, -1.36, 5.85), 'glow#fff2c8', axis='y')


@asset('military', 'jerry-can-fuel', WAR+' survival-crafting', 'container petrol')
def _():
    g = 'enamel#5c5f3e'
    extr([(-.17, 0), (.17, 0), (.175, .02), (.175, .36), (.1, .44), (-.17, .44), (-.175, .42), (-.175, .02)], .15, m=g, b=.03)
    for s in sides():
        for a, b in (((-.12, .06), (.12, .34)), ((.12, .06), (-.12, .34))):
            beam((a[0], s*.077, a[1]), (b[0], s*.077, b[1]), .03, .014, g, (0, 1, 0))
        tube([(-.14, s*.077, .04), (.14, s*.077, .04), (.14, s*.077, .36), (-.14, s*.077, .36)], .006, g, 6, 0, True)
    for y in (-.05, 0, .05):
        tube([(-.13, y, .435), (-.12, y, .48), (.02, y, .48), (.03, y, .435)], .009, g, 8, 0)
    cyl(.028, .05, (.125, 0, .39), 'darksteel', rot=(0, 42, 0))
    cyl(.034, .018, (.157, 0, .427), 'darksteel', rot=(0, 42, 0))
    beam((.12, 0, .46), (.185, 0, .42), .02, .008, 'steel')


@asset('military', 'parachute-supply-drop', 'battle-royale extraction-shooter military-fps', 'airdrop crate')
def _():
    box(1.2, 1.2, .9, (0, 0, .12), 'wood#7a6a45', b=.02)
    for i in ring(4):
        for y in (-.5, .5):
            box(.03, .12, .94, (.61, y, .1), 'pine')
        for z in (.12, .9):
            box(.03, 1.2, .12, (.614, 0, z), 'pine')
        box(.012, .1, .98, (.634, 0, .1), 'cloth#c98a2a')
    planks(1.3, 1.3, .03, 6, (0, 0, .09), 'pine')
    for y in (-.5, 0, .5):
        box(1.3, .1, .09, (0, y, 0), 'pine')
    n = 16

    def canopy(a, v):
        t = v*1.45
        r = 2.1*math.sin(t)*(1-.05*abs(math.cos(a*n/2))*v)
        return r*math.cos(a), r*math.sin(a), 3.7+1.5*math.cos(t)
    for k in range(n):
        sheet(lambda u, v: canopy((k+u)*TAU/n, .06+.94*v), 3, 8, 'cloth#d8622a' if k % 2 else 'cloth#efe8d8', .012)
        rod(canopy(k*TAU/n, 1), (.06*math.cos(k*TAU/n), .06*math.sin(k*TAU/n), 1.93), .006, 'rope', seg=4)
    for x in sides():
        for y in sides():
            rod((0, 0, 1.95), (x*.58, y*.58, 1.02), .014, 'cloth#3a3a34', seg=6)
    cyl(.08, .1, (0, 0, 1.88), 'gunmetal')


@asset('military', 'cannon-field-bronze', 'grand-strategy artillery naval-combat real-time-tactics', 'weapon historic napoleonic')
def _():
    w = 'wood#7a8a8a'
    for s in sides():
        with node(f"wheel_{'l' if s > 0 else 'r'}", s*.72, 0, .7):
            cartwheel(.7, .09, m=w, spokes=12)
        beam((s*.2, -.35, .74), (s*.15, 1.0, .42), .09, .2, w)
    cyl(.05, 1.5, (0, 0, .7), 'iron', axis='x')
    beam((0, .75, .48), (0, 2.1, .1), .24, .16, w)
    torus(.09, .018, (0, 2.18, .12), 'iron', seg=18, seg2=6)
    cyl(.045, .54, (0, -.12, .95), 'bronze', axis='x')
    with node('barrel', 0, -.1, .95, (94, 0, 0)):
        lathe([(0, -.78), (.03, -.78), (.045, -.74), (.03, -.7), (.05, -.66), (.17, -.62), (.175, -.55), (.155, -.53), (.15, -.1), (.158, -.08), (.158, -.05), (.14, -.03), (.12, .85),
               (.13, .87), (.13, .9), (.115, .92), (.12, 1.0), (.145, 1.06), (.135, 1.1), (.062, 1.1), (.06, .6), (0, .6)], m='bronze', seg=32)
    for x, y, z in ((.95, .8, .055), (1.06, .8, .055), (1.005, .9, .055), (1.005, .83, .145)):
        ball(.056, (x, y, z), 'blackiron', seg=16)
