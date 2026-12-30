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
    for i, c in enumerate(('#c99a5c', '#b9854a', '#2f6fb0', '#c99a5c', '#b9854a', '#d8a868', '#16264f')):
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
            q.V[:, 2] += np.array([U(x, y) for x, y in q.V[:, :2]])-.0032-d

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
    g, b, st = 'gunmetal', 'plastic#1c1d20', 'darksteel'
    X = lambda *q: [(y, z) for y, z in q]
    # receivers: milled profiles with the magazine well, brass deflector, forward assist and dust cover
    extr(soften(X((-.105, .008), (.118, .008), (.122, .020), (.118, .050), (-.105, .050)), .004), .030, m=g, plane='yz', b=.0025)
    extr(soften(X((-.098, .010), (-.098, -.012), (-.092, -.060), (-.026, -.064), (-.020, -.022), (.060, -.024), (.100, -.012), (.128, .004), (.122, .012)), .004), .0265, m=g, plane='yz', b=.0022)
    extr(soften(X((-.100, -.058), (-.096, -.068), (-.018, -.073), (-.018, -.060)), .002), .0305, m=g, plane='yz', b=.002)
    box(.0025, .062, .020, (.0158, -.020, .020), st, b=.001)
    rod((.0172, -.052, .0195), (.0172, .012, .0195), .0018, st, seg=8)
    extr([(0, 0), (.012, 0), (.004, .014), (0, .014)], .014, (.0195, .026, .022), g, 'yz', b=.002)
    with at(.0165, .070, .030, (0, 0, 0)):
        lathe([(0, 0), (.0075, 0), (.0075, .016), (.0060, .018), (.0060, .022), (.0068, .023), (.0060, .027), (0, .027)], m=st, seg=18, rot=(0, 62, 0))
    for y, z in ((-.086, -.002), (.092, .001)):
        for s in sides():
            lathe([(0, 0), (.0042, 0), (.0040, .0016), (.0018, .0020), (0, .0010)], (s*.0132, y, z), st, 14, (0, s*90, 0))
    # controls: selector, bolt catch, magazine button, charging handle
    for s in sides():
        with at(s*.0136, .062, -.002, (0, 0, 0)):
            lathe([(0, 0), (.0058, 0), (.0052, .0030), (0, .0032)], m=st, seg=16, rot=(0, s*90, 0))
            box(.0036, .021, .0055, (s*.0022, -.010, -.0022), st, (-14, 0, 0), b=.001, c=False)
        for i, c in enumerate(('paint#e8e6de', 'paint#d8352b')):
            box(.0004, .0016, .0036, (s*.01335, .0735+.0*i, .0040-.011*i), c, b=0)
    box(.004, .009, .022, (-.0145, -.004, -.014), st, b=.0012)
    lathe([(0, 0), (.0050, 0), (.0050, .0024), (.0036, .0030), (0, .0026)], (.0135, -.012, -.012), st, 16, (0, 90, 0))
    box(.034, .014, .008, (0, .124, .044), st, b=.002)
    box(.016, .040, .006, (0, .105, .045), st, b=.0015)
    # full-length rail with real cross slots
    box(.0155, .435, .0060, (0, -.100, .0495), g, b=.0008)
    K.slabs([((0, .110-i*.0100, .0575), np.eye(3), (.0212, .0054, .0060), .95) for i in range(43)], g, soft=20)
    # slotted handguard: eight flats with long cut-outs, barrel, gas block, brake
    sec = np.array([(.0195*math.cos(a), .0205*math.sin(a)) for a in np.radians(np.arange(8)*45+22.5)])
    loft([[(x*k, y, .029+z*k) for x, z in sec] for y, k in ((-.318, .955), (-.316, 1), (-.102, 1), (-.100, .955))], g, soft=20)
    for s in sides():
        for i in range(6):
            with at(s*.0181, -.295+i*.0355, .029):
                box(.0008, .026, .0068, (0, .013, -.0034), 'black', b=0)
        box(.004, .060, .012, (s*.0195, -.135, .023), 'rubber#17181a', b=.0015)
        for i in range(7):
            box(.0012, .0040, .012, (s*.0218, -.160+i*.0084, .023), 'rubber#17181a', b=0)
    lathe([(0, 0), (.0072, 0), (.0072, .170), (.0086, .172), (.0086, .190), (.0072, .192), (.0070, .200), (0, .200)][::1], (0, -.315, .029), st, 20, (90, 0, 0))
    lathe([(.0036, .0), (.0105, .0), (.0112, .003), (.0112, .010), (.0092, .012), (.0092, .017), (.0112, .019), (.0112, .026), (.0092, .028), (.0092, .033), (.0112, .035), (.0112, .046), (.0100, .050), (.0045, .050), (.0045, .020), (0, .020)], (0, -.513, .029), g, 26, (90, 0, 0), soft=30)
    # folding sights and a tube optic with coated lenses
    for y, h in ((-.300, .020), (.096, .020)):
        box(.020, .024, .008, (0, y, .0600), b, b=.002)
        extr([(-.007, 0), (.007, 0), (.006, h), (.0035, h), (.0032, .007), (-.0032, .007), (-.0035, h), (-.006, h)], .005, (0, y, .067), b, 'xz', b=.0008)
    with at(0, -.005, .100):
        lathe([(.0145, -.034), (.0175, -.034), (.0185, -.030), (.0185, -.016), (.0165, -.012), (.0165, .014), (.0180, .018), (.0180, .034), (.0145, .034), (.0135, .028), (.0135, -.028), (.0145, -.034)], m=g, seg=36, rot=(90, 0, 0))
        for y, c in ((-.026, 'gloss#7a1f2a'), (.026, 'gloss#1f3a5a')):
            lathe([(0, 0), (.0138, 0), (.0138, .001), (0, .0025)], (0, y, 0), c, 26, (90 if y < 0 else -90, 0, 0))
        for r_, d_ in ((0, 90), (90, 0)):
            lathe([(0, .015), (.0075, .015), (.0075, .023), (.0068, .0245), (0, .0245)], m=g, seg=20, rot=(0, r_, 0))
        box(.024, .032, .020, (0, 0, -.036), g, b=.003)
        box(.030, .040, .010, (0, 0, -.0405), g, b=.002)
        for y in (-.011, .011):
            lathe([(0, 0), (.0050, 0), (.0050, .005), (0, .005)], (.0145, y, -.0355), st, 6, (0, 90, 0), soft=20)
    # curved magazine with ribs, trigger and guard
    bow = lambda z: -.058-.95*(z+.05)**2
    loft([[(x*k, y+bow(z), z) for x, y in rrect(.0215, .062, .005, 3)] for z, k in ((-.045, .96), (-.075, 1), (-.10, 1), (-.13, 1), (-.16, 1), (-.188, 1), (-.196, 1), (-.198, 1.18), (-.208, 1.18), (-.210, 1.1))][::-1], b, soft=35)
    for s in sides():
        for d in (-.018, 0, .018):
            tube([(s*.0112, bow(z)+d, z) for z in np.linspace(-.084, -.188, 7)], .0018, b, 6, 0)
        text('30', .012, (s*.0112, -.092, -.090), 'paint#8a8c88', (0, 0, s*90), t=.0005)
    tube([(0, .062, -.022), (0, .058, -.046), (0, .030, -.056), (0, -.010, -.056), (0, -.020, -.040)], .0030, g, 8, 5, flat=1.7)
    tube([(0, .020, -.018), (0, .013, -.030), (0, .010, -.040), (0, .014, -.047)], [.0036, .0030, .0028, .0018], st, 8, 4, flat=1.6)
    # textured pistol grip and angled foregrip
    r_ = [[(x*w, y0+y*d, z) for x, y in rrect(.027, .046, .011, 5)] for z, y0, w, d in ((-.018, .080, .92, .95), (-.030, .083, 1, 1), (-.055, .094, 1.04, .92), (-.085, .108, 1.06, .92), (-.112, .120, 1.08, 1.02), (-.119, .123, 1.02, .98))]
    loft(r_[::-1], b, soft=55)
    for s in sides():
        K.slabs([((s*(.0136+.0002*j), .0745+j*.0066*.45*.98+i*.0062, -.038-j*.0066), np.c_[[0, 1., 0], [0, 0, 1.], [s, 0, 0]] if s > 0 else np.c_[[0, -1., 0], [0, 0, 1.], [-1., 0, 0]], (.0044, .0044, .0016), .9) for j in range(11) for i in range(5)], b, soft=20)
    loft([[(x*k, y, z) for x, y in [(a*.026, -.215+c+(z+.02)*.55) for a, c in ((-.5, -.018), (.5, -.018), (.5, .018), (-.5, .018))]] for z, k in ((.008, 1), (-.02, 1), (-.052, .92), (-.058, .8))][::-1], b, soft=35)
    # buffer tube and a six-position stock
    lathe([(0, 0), (.0170, 0), (.0170, .006), (.0148, .007), (.0148, .150), (.0130, .153), (0, .153)], (0, .122, .028), g, 26, (-90, 0, 0))
    for i in range(6):
        cyl(.0035, .001, (0, .160+i*.018, .0135), 'black', seg=10, b=0)
    o = soften(X((.176, .050), (.318, .050), (.326, .046), (.334, -.078), (.316, -.084), (.286, -.050), (.232, .000), (.186, .006), (.176, .012)), .006)
    extr(o, .032, m=b, plane='yz', b=.004, holes=[soften(X((.262, .006), (.306, .006), (.312, -.050), (.300, -.050)), .005)])
    for s in sides():
        loft([[(s*x, y, z) for y, z in soften(X((.182, .046), (.312, .046), (.312, .022), (.182, .018)), .004)] for x in (.015, .0205, .0215)], b, soft=40)
        lathe([(0, 0), (.0055, 0), (.0045, .0012), (.0020, .0012), (0, -.001)], (s*.0162, .322, -.010), st, 14, (0, s*90, 0))
    loft([[(x*k, y, z) for x, z in [(a, -.018+c) for a, c in rrect(.034, .140, .010, 4)]] for y, k in ((.330, .96), (.333, 1), (.345, 1), (.349, .93))], 'rubber#141416', soft=45)
    for i in range(8):
        box(.028, .0016, .0045, (0, .3495, -.072+i*.0145), 'black', b=0)
    # two-point sling folded along the side
    tube([(-.020, -.255, .012), (-.030, -.160, -.030), (-.034, .0, -.052), (-.030, .160, -.030), (-.020, .285, -.004)], .0052, 'cloth~.3#4a4c3a', 8, 8, flat=.28)
    for y, z in ((-.255, .012), (.285, -.004)):
        torus(.0085, .0017, (-.0195, y, z), st, axis='x', seg=18, seg2=6)


@asset('military', 'frag-grenade', WAR, 'weapon explosive throwable')
def _():
    g, st = 'enamel#46532d', 'darksteel'

    # cast body: rows of rounded segments with deep, cast grooves
    def f(u, v):
        t = math.pi*(.045+.91*v)
        p = u*TAU
        a = abs(math.sin(p*4))
        b = abs(math.sin((v*5.0)*math.pi))
        k = .0290*(1-.115*math.exp(-(a/.20)**2)-.105*math.exp(-(b/.22)**2)*(math.sin(t)**.5))
        q = math.sin(t)**.82
        return k*q*math.cos(p), k*q*math.sin(p), .0385-1.28*k*math.cos(t)
    p = sheet(f, 112, 56, 'enamel#ffffff', 0, soft=60)

    def tone(P):
        r = np.hypot(P[:, 0], P[:, 1])
        env = .0290*np.sqrt(np.clip(1-((P[:, 2]-.0385)/.0372)**2, .02, 1))**.82
        deep = np.clip((1-r/env)*7, 0, 1)
        n = waves(P, 160, 4)
        c = lin('#4a5a30')*(1+.10*n)[:, None]
        return c*(1-.55*deep)[:, None]+lin('#6a4a2a')*(.10*deep*np.clip(n, 0, 1))[:, None]
    paint(p, tone)
    lathe([(0, .0005), (.0090, .0005), (.0100, .0022), (.0085, .0040), (0, .0040)], m=g, seg=24)
    lathe([(0, .069), (.0130, .069), (.0136, .0705), (.0136, .0735), (.0126, .0750), (0, .0750)], m='enamel#c8a22a', seg=36)
    # fuze: threaded collar, cast head, striker spring window
    for i in range(3):
        torus(.0106, .0008, (0, 0, .0762+i*.0016), st, seg=30, seg2=6)
    lathe([(0, .075), (.0112, .075), (.0112, .0815), (.0100, .0830), (0, .0830)], m=st, seg=30)
    M4.sculpt([M4.slab((0, 0, .0885), (.0080, .0085, .0068), .0020), M4.slab((-.0075, 0, .0930), (.0060, .0050, .0030), .0012), M4.cone((0, 0, .0820), (0, 0, .0860), .0092, .0085)], .0030, .0011, 'metal#8a8c88', [M4.cone((-.0095, -.02, .0930), (-.0095, .02, .0930), .0014, .0014, k=.0004)], tol=.00005)
    lathe([(0, 0), (.0038, 0), (.0034, .0016), (0, .0022)], (.001, 0, .0950), 'brass', 18)
    # spoon: pressed steel strip that follows the body, with a raised rib and stamped letters
    path = spline([(-.0105, 0, .0975), (.0040, 0, .0985), (.0170, 0, .0965), (.0265, 0, .0870), (.0330, 0, .0700), (.0350, 0, .0480), (.0335, 0, .0290), (.0290, 0, .0140)], 5)
    T_ = np.gradient(path, axis=0)
    T_ /= np.linalg.norm(T_, axis=1)[:, None]
    N_ = np.c_[-T_[:, 2], np.zeros(len(T_)), T_[:, 0]]
    w = np.interp(np.linspace(0, 1, len(path)), [0, .12, .3, 1], [.0060, .0072, .0066, .0056])
    loft([[c+np.array([0, y, 0])+n*h for y, h in ((-k, -.0022), (-k, -.0002), (-k*.72, .0008), (-k*.30, .0008), (-k*.18, .0015), (k*.18, .0015), (k*.30, .0008), (k*.72, .0008), (k, -.0002), (k, -.0022), (k*.86, -.0022), (k*.80, -.0002), (-k*.80, -.0002), (-k*.86, -.0022))] for c, n, k in zip(path, N_, w)], g, soft=45)
    # split pin, pull ring, safety clip and yellow stencilling
    rod((-.0095, -.0105, .0930), (-.0095, .0105, .0930), .0011, 'steel', seg=8)
    for q in sides():
        tube([(-.0095, .0095, .0930), (-.0095+q*.0008, .0120, .0930+q*.0010), (-.0095+q*.0020, .0142, .0930+q*.0026)], .0007, 'steel', 6, 3)
    torus(.0022, .0006, (-.0095, -.0122, .0930), 'steel', axis='x', seg=16, seg2=6)
    with at(-.0098, -.0140, .0800, (8, 0, 24)):
        t = np.linspace(0, 2*TAU*.98, 72)
        tube(np.c_[.0135*np.cos(t), .0011*t/TAU-.001, .0135*np.sin(t)], .00095, 'steel', 7, 0)
    tube([(.0245, -.0085, .0880), (.0275, -.0075, .0850), (.0290, 0, .0835), (.0275, .0075, .0850), (.0245, .0085, .0880)], .0007, 'steel', 6, 5)


@asset('military', 'main-battle-tank', WAR+' base-building-rts vehicular-combat', 'vehicle armour')
def _():
    S.budget = 46000
    K.thrift(1.6)
    g, dk, bk = 'enamel#535c38', 'enamel#434b2d', 'blackiron'
    cam = lambda P: blend(np.clip(.5+1.6*waves(P*[1, .8, 1.3], .55, 4), 0, 1), '#4b5532', '#4b5532', '#6d6a44', '#3a3b2a')

    def plate(pts, m='enamel#ffffff', soft=8):
        k = len(S.parts)
        hull(pts, m, soft=soft)
        for _ in range(2):
            forge_split(S.parts[k])
        paint(S.parts[k], lambda P: cam(P)*(1+.10*waves(P, 3, 2))[:, None])
    plate([(x, y, z) for x in (-1.12, 1.12) for y, z in ((-3.25, 1.06), (-2.75, .50), (3.05, .50), (3.35, 1.18))])
    plate([(x*k, y, z) for x in sides() for k, y, z in ((1.72, -3.25, 1.06), (1.72, -3.18, 1.16), (1.62, -1.80, 1.44), (1.66, 3.42, 1.44), (1.72, 3.42, 1.10), (1.72, -.5, 1.38), (1.72, 3.2, 1.38))])
    for s in sides():
        K.crawler(6.7, .58, 1.02, (s*1.42, .02, .02), side=s, shoes=46, rollers=0, frame='blackiron')
        for i in range(7):   # dished road wheels in pairs with rubber tyres and hub bolts
            y = -2.22+i*.72
            for x, w in ((1.62, .13), (1.30, .13)):
                lathe([(0, .035), (.075, .035), (.085, .015), (.20, -.012), (.235, .040), (.262, .040), (.262, -.055), (0, -.055)], (s*x, y, .40), dk, 18, (0, s*90, 0))
                pipe(.325, .262, .11, (s*(x-.055 if s > 0 else x-.055), y, .40), 'rubber#1c1b19', 20, axis='x', b=0)
            with at(s*1.655, y, .40):
                cyl(.062, .035, (0, 0, 0), dk, axis='x', seg=16, c=True)
                for a in np.arange(6)*TAU/6:
                    cyl(.012, .02, (-s*.012, .115*math.cos(a), .115*math.sin(a)), 'steel', axis='x', seg=6, b=0)
        # armoured skirts with hinges, stowage on the fenders
        for i in range(6):
            y = -2.62+i*1.0
            k = len(S.parts)
            extr(soften([(-.48, -.23), (.48, -.23), (.48, .26), (-.48, .26)], .03), .045, (s*1.765, y+.05, 1.03), 'enamel#ffffff', 'yz', b=.008)
            for q in S.parts[k:]:
                paint(q, lambda P: cam(P)*(1-.30*np.clip((1.0-P[:, 2])/.25, 0, 1)*(.7+.3*waves(P, 5, 2)))[:, None])
            for e in (-.32, .32):
                box(.03, .10, .05, (s*1.795, y+.05+e, 1.22), dk, b=0)
                lathe([(0, 0), (.022, 0), (.016, .012), (0, .012)], (s*1.788, y+.05+e, .88), 'steel', 10, (0, s*90, 0))
        for y, L, h in ((-.55, .95, .20), (.60, 1.05, .24), (2.1, 1.2, .22)):
            box(.40, L, h, (s*1.45, y, 1.44), dk, b=.02)
            for e in (-.3, .3):
                box(.015, .06, .10, (s*1.655, y+e*L, 1.52), 'steel', b=.003)
        extr([(-.30, 0), (.22, .02), (.22, .05), (-.30, .03)], .58, (s*1.42, -3.36, 1.04), dk, 'yz', b=.006)
        # headlight clusters behind guards, tow hooks, horn
        with at(s*1.12, -2.90, 1.26):
            K.lamp((0, -.05, .09), .075, m=dk); K.lamp((-s*.18, -.05, .08), .055, m=dk, lit='glow#ff9a3a*.8')
            for x in (-.26, -.09, .10):
                tube([(s*x, .05, -.02), (s*x, -.18, .04), (s*x, -.18, .20), (s*x, .05, .22)], .014, dk, 6, 3)
        K_t = [(s*.62, -3.24, .80), (s*.62, -3.40, .78), (s*.62, -3.42, .68), (s*.62, -3.30, .64)]
        tube(K_t, .035, 'steel', 10, 4)
        for z in (.62,):
            box(.16, .10, .22, (s*.62, -3.10, .62), dk, b=.02)
        with at(s*1.25, 3.44, 1.20):
            box(.34, .03, .16, (0, 0, 0), bk, b=.005)
            for i in range(4):
                box(.32, .05, .012, (0, .01, .025+i*.035), dk, (25, 0, 0), b=0)
            box(.09, .04, .07, (-s*.30, 0, .04), 'glow#ff3a2a*.7', b=.008)
    # splash board, driver's hatch with periscopes, tow cable, tools, engine deck
    extr([(-1.2, 0), (0, -.35), (1.2, 0), (1.2, .03), (0, -.31), (-1.2, .03)], .10, (0, -2.15, 1.36), dk, 'xy', b=.006, rot=(11, 0, 0))
    with at(-.42, -1.85, 1.405, (11, 0, 0)):
        lathe([(0, 0), (.30, 0), (.30, .035), (.26, .055), (0, .06)], m=dk, seg=30)
        for x in (-.18, 0, .18):
            box(.13, .09, .09, (x, -.36+.5*x*x, .0), dk, b=.012); box(.10, .008, .045, (x, -.407+.5*x*x, .030), 'gloss#1c3446', b=0)
        box(.05, .12, .03, (.18, .05, .055), 'steel', b=.006)
    tube([(1.05, -2.6, 1.33), (1.16, -1.6, 1.46), (1.12, -.4, 1.47), (1.18, .9, 1.47), (1.1, 1.6, 1.47)], .022, 'metal#5a5a56', 8, 5)
    for x in (-.62, .62):
        box(1.05, 1.15, .04, (x, 2.60, 1.44), dk, b=.008)
        K.slabs([((x, 2.12+i*.088, 1.488), rotm((24, 0, 0)), (.96, .062, .012), .9) for i in range(12)], bk, soft=20)
    box(2.4, .10, .05, (0, 1.92, 1.44), dk, b=.008)
    rod((-1.30, 1.45, 1.70), (-1.30, 2.55, 1.70), .022, 'enamel#8a6a3e', seg=8); box(.14, .30, .03, (-1.30, 1.30, 1.685), 'steel', b=.01)
    for y in (1.6, 2.4):
        box(.12, .04, .06, (-1.30, y, 1.66), bk, b=.004)
    for s in sides():   # rear fuel drums
        with at(s*.72, 3.72, 1.22):
            lathe([(0, -.52), (.25, -.52), (.265, -.50), (.265, -.20), (.28, -.18), (.265, -.16), (.265, .16), (.28, .18), (.265, .20), (.265, .50), (.25, .52), (0, .52)], m=g, seg=28, rot=(0, 90, 0))
            for x in (-.33, .33):
                tube([(x, -.32, .10), (x, .0, .295), (x, .28, .10), (x, .28, -.12), (x, 0, -.295), (x, -.32, -.12)], .014, 'steel', 6, 4, flat=2)
    with node('turret', 0, .10, 1.44):
        lathe([(0, 0), (1.16, 0), (1.16, .06), (1.08, .08), (0, .08)], m=bk, seg=44)
        # cast dome, thicker at the cheeks, with add-on blocks
        def dome(u, v):
            a, t = u*TAU, v*math.pi/2
            q = math.cos(t)**.55
            k = 1+.10*math.cos(a+math.pi/2)**2*(math.sin(a) < 0)-.10*max(0, math.sin(a))
            return 1.34*q*k*math.cos(a), (1.46 if math.sin(a) < 0 else 1.30)*q*math.sin(a)-.02, .08+.70*math.sin(t)**.9*(1-.10*math.sin(a)*math.cos(t))
        p = sheet(dome, 56, 16, 'enamel#ffffff', 0, soft=80)
        paint(p, lambda P: cam(P+[4, 2, 0])*(1+.10*waves(P, 6, 2))[:, None])
        for i in range(12):   # reactive armour bricks on the front quarter
            for j in range(2):
                a = math.radians(-162+i*13.1)
                if abs(math.degrees(a)+90) < 17:
                    continue
                r0 = np.array(dome(a % TAU/TAU, .16+.24*j))
                n = np.array([math.cos(a), math.sin(a), .55+.5*j]); n /= np.linalg.norm(n)
                x = np.array([-math.sin(a), math.cos(a), 0])
                c = r0+n*.055
                k = len(S.parts)
                box(.27, .17, .085, (0, 0, -.0425), 'enamel#ffffff', b=.010)
                place_(S.parts[k], np.c_[x, np.cross(n, x), n], c)
                paint(S.parts[k], lambda P: cam(P+[4, 2, 0]))
                for e in (0,):
                    k = len(S.parts)
                    cyl(.018, .012, (e*.10, 0, .042), 'steel', seg=6, b=0)
                    place_(S.parts[k], np.c_[x, np.cross(n, x), n], c)
        for s in sides():   # smoke launchers and grab rails, stowage bins behind
            for i in range(4):
                a = math.radians(-22+i*9)
                d = np.array([s*math.cos(a), math.sin(a), 0])
                c = np.array(dome((math.atan2(d[1], d[0]) % TAU)/TAU, .20))*[1.0, 1.0, 1]+[0, .25, .10]
                tube([c, c+d*.10+[0, 0, .05], c+d*.26+[0, 0, .16]], .044, bk, 12, 2)
            tube([(s*1.02, .75, .46), (s*1.14, .74, .56), (s*.96, 1.12, .54), (s*.88, 1.06, .44)], .014, dk, 7, 4)
        for x, w in ((-.62, .62), (.05, .60), (.68, .56)):
            box(w, .40, .36, (x, 1.36-.12*abs(x), .16), dk, b=.02, rot=(0, 0, -x*22))
        pillow((-.45, 1.40, .60), (0, 0, 6), .80, .34, .22, 'cloth#6a6444', 'cloth#4a4630', 3, (12, 8))
        with at(.42, 1.36, .62, (0, 90, 8)):
            lathe([(0, -.30), (.09, -.30), (.11, -.27), (.11, .27), (.09, .30), (0, .30)], m='cloth#7a6e4c', seg=18)
            for z in (-.16, .16):
                torus(.112, .010, (0, 0, z), 'cloth#3a2a1c', seg=20, seg2=5)
        # commander's cupola, hatch, heavy machine gun, sights, whip aerials
        with at(.46, .30, .70):
            lathe([(0, 0), (.36, 0), (.36, .10), (.32, .14), (.27, .145), (0, .145)], m=dk, seg=32)
            for a in range(-150, 151, 50):
                with at(rot=(0, 0, a)):
                    box(.13, .07, .07, (0, -.325, .055), dk, b=.01); box(.10, .008, .035, (0, -.362, .070), 'gloss#1c3446', b=0)
            with at(0, .26, .145, (-72, 0, 0)):
                lathe([(0, 0), (.255, 0), (.255, .025), (.20, .045), (0, .05)], (0, .25, 0), dk, 28)
        with node('machine_gun', .46, -.02, 1.00):
            rod((0, 0, -.18), (0, 0, 0), .028, bk)
            box(.10, .46, .13, (0, -.12, -.02), bk, b=.012)
            lathe([(0, 0), (.034, 0), (.034, .34), (.022, .36), (.020, .82), (.030, .84), (.030, .95), (.012, .95), (.012, .80), (0, .80)], (0, -.34, .045), bk, 14, (90, 0, 0))
            for i in range(9):
                torus(.036, .005, (0, -.36-i*.035, .045), bk, axis='y', seg=12, seg2=5)
            box(.18, .24, .16, (-.14, -.10, -.06), g, b=.01)
            for s in sides():
                tube([(s*.04, .12, .05), (s*.05, .22, .05), (s*.05, .24, -.03)], .012, bk, 8, 3)
        lathe([(0, 0), (.27, 0), (.27, .05), (.22, .07), (0, .075)], (-.48, .26, .70), dk, 28)
        box(.34, .30, .24, (-.42, -.55, .60), dk, b=.02); box(.26, .012, .14, (-.42, -.705, .67), 'gloss#4a1f2a', b=0)
        for x, y, h in ((-.86, .88, 1.9), (.92, .92, 1.6)):
            lathe([(0, 0), (.045, 0), (.040, .08), (.018, .12), (0, .12)], (x, y, .50), bk, 14)
            rod((x, y, .60), (x*1.04, y+.12, .60+h), .008, 'black', r2=.003, seg=6)
        with node('gun', 0, -1.26, .36):
            M4.sculpt([M4.slab((0, .05, 0), (.36, .26, .24), .09), M4.cone((0, -.10, 0), (0, -.34, 0), .20, .15)], .06, .035, 'enamel#535c38', tol=.003)
            lathe([(0, 0), (.115, 0), (.112, .55), (.105, .56), (.105, 1.55), (.150, 1.58), (.155, 1.62), (.155, 2.10), (.150, 2.14), (.100, 2.17), (.092, 3.75), (.115, 3.77), (.115, 4.02), (.105, 4.04), (.062, 4.04), (.062, 3.5), (0, 3.5)], (0, -.30, 0), g, 30, (90, 0, 0), soft=30)
            for y in (.35, .95, 1.35, 2.55, 3.15):
                torus(.108 if y < 2 else .097, .010, (0, -.30-y, 0), dk, axis='y', seg=24, seg2=6)
            box(.09, .14, .07, (0, -4.18, .11), bk, b=.01)
            cyl(.030, .06, (.24, -.24, .06), 'black', axis='y', seg=14)
            K.lamp((-.42, -.10, .22), .13, m=dk, lit='gloss#3a1418')
    for s in sides():
        extr(star(5, .17, .068), .008, (s*1.794, .38, 1.05), 'paint#d8d4be', 'yz', b=0)


@asset('military', 'sandbag-barricade', WAR+' extraction-shooter', 'cover defence')
def _():
    g = np.random.default_rng(5)

    def bag(x, y, z, yaw, tone_, seed, sag=0., W=.50, D=.30, H=.155):
        """Filled hessian bag: slumped body, bound neck with frayed ends, seam and stains."""
        with at(x, y, z, (g.uniform(-3, 3), g.uniform(-3, 3), yaw)):
            def f(u, v):
                a, t = u*TAU, (v-.5)*2
                e = max(0, 1-abs(t)**3.4)**.42
                w = 1+.05*math.sin(a*2+seed)+.035*math.sin(a*5+t*7+seed)
                c_, s_ = math.cos(a), math.sin(a)
                q = lambda k, p: math.copysign(abs(k)**p, k)
                zz = q(s_, .72)*H/2*e*w
                return t*W/2*(1-.02*math.cos(a*3+seed)), q(c_, .80)*D/2*(e*.93+.02)*w, zz+H/2+(-.012*math.cos(t*3)-sag*math.cos(t*1.6) if s_ > 0 else 0)+.004*math.sin(t*23+a*2+seed)*e
            p = sheet(f, 18, 12, 'canvas~1.4#ffffff', 0, soft=80)
            paint(p, lambda P: lin(tone_)*np.clip(1+.16*waves(P/.3, 2.2, seed)-.22*np.clip((.05-P[:, 2])/.05, 0, 1)-.35*np.exp(-((P[:, 1]+D*.40)/.010)**2)*(np.abs(P[:, 0]) < W*.42), .3, 1.25)[:, None])
            for s in sides():
                if s < 0 or seed % 3 == 0:   # gathered neck, twine and a frayed tail
                    lathe([(.030, 0), (.020, .018), (.034, .045), (.030, .050), (0, .040)], (s*(W/2-.012), 0, H*.46), 'canvas~1.4'+tone_, 12, (0, s*90, 0), flute=(6, .16))
                    torus(.0215, .0050, (s*(W/2+.008), 0, H*.46), 'rope#b8a06a', axis='x', seg=10, seg2=4)
            tube([(xx, -D*.455, H*.50+.004*math.sin(xx*60)) for xx in np.linspace(-W*.40, W*.40, 9)], .0026, 'rope#8a7448', 3, 0)
    tones_ = ('#a58f66', '#93815a', '#b39c72', '#8a7c58', '#a08c60')
    # two staggered faces with headers across, an opening to fire through and a few slipped bags
    for r in range(5):
        n = 6-(r % 2)
        for i in range(n):
            x = (i-(n-1)/2)*.475
            if r == 4 and abs(x) < .30:
                continue
            bag(x, .16*(x/1.2)**2-.02*r, .002+r*.128, -13*x+g.uniform(-3, 3), tones_[g.integers(5)], r*10+i, .012 if r == 4 else 0)
    for r in range(3):
        for i in range(4-r % 2):
            x = (i-(3-r % 2)/2)*.52
            bag(x, .33+.12*(x/1.2)**2-.03*r, .002+r*.128, 6*x+g.uniform(-6, 6), tones_[g.integers(5)], 60+r*10+i)
    bag(1.28, -.36, .0, 38, tones_[1], 91)
    bag(-1.22, -.30, .0, -24, tones_[2], 93)
    # planks bridging the loophole, spent cases, a helmet and an ammunition tin
    box(.98, .26, .040, (0, .02, .640), 'wood#7a6244', b=.006); box(1.02, .10, .036, (.03, -.10, .642), 'wood#6a543a', (0, 0, 2), b=.006)
    lathe([(.128, -.020), (.140, -.022), (.142, -.016), (.136, .010), (.126, .055), (.100, .098), (.058, .124), (0, .134), (0, .122), (.10, .085), (.128, -.020)], (-.32, .02, .710), 'enamel#4e5636', 34, (4, -6, 30), sm=1)
    with at(-.32, .02, .705, (4, -6, 30)):
        tube([(.137*math.cos(a), .157*math.sin(a), -.018-.008*math.sin(a)) for a in np.linspace(0, TAU, 33)[:-1]], .0065, 'enamel#434a2e', 6, 0, True)
        tube([(-.125, -.01, -.02), (-.10, -.09, -.045), (0, -.13, -.052), (.10, -.10, -.045), (.125, -.01, -.02)], .006, 'leather#4a3220', 6, 5, flat=2)
    with at(.72, -.34, 0, (0, 0, -18)):
        loft([[(x*k, y*k, z) for x, y in rrect(.15, .28, .012, 3)] for z, k in ((0, .97), (.004, 1), (.160, 1), (.163, .97))], 'enamel#4e5636', soft=35)
        loft([[(x*k, y*k, z) for x, y in rrect(.158, .288, .014, 3)] for z, k in ((.150, 1), (.182, 1), (.187, .95))], 'enamel#434a2e', soft=35)
        tube([(0, -.07, .187), (0, -.06, .215), (0, .06, .215), (0, .07, .187)], .006, 'steel', 8, 3)
        box(.05, .012, .06, (0, -.149, .125), 'steel', b=.003)
        text('7.62', .045, (-.0765, 0, .06), 'paint#e2c65a', (0, 0, -90), t=.002)
    for i in range(16):
        x, y = g.uniform(-.75, .60), g.uniform(-.62, -.30)
        with at(x, y, .006, (90, 0, g.uniform(0, 360))):
            lathe([(0, 0), (.0058, 0), (.0060, .001), (.0048, .002), (.0058, .0035), (.0056, .036), (.0042, .041), (.0042, .050), (.0032, .050), (.0032, .02), (0, .02)], m='brass', seg=10)
    for x, y in ((-1.45, -.12), (-.85, -.32), (-.12, -.30), (.38, -.26), (1.46, .02), (1.05, .62), (-.9, .55)):
        tuft(26, .20, .010, .10, at_=(x, y, 0), tint=('#4a5a28', '#b0b060'))


@asset('military', 'ammo-crate-open', WAR, 'supply loot')
def _():
    gr = np.random.default_rng(8)
    wd = lambda: pick('wood~.6#66683f', 'wood~.6#5c5e39', 'wood~.6#6e7047')
    bare = 'wood~.6#a8844e'
    # boarded sides, battens, corner irons and rope beckets
    for s in sides():
        for i in range(3):
            box(.74, .020, .086, (0, s*.182, .022+i*.0885), wd(), b=.003, grain='x')
            box(.020, .344, .086, (s*.360, 0, .022+i*.0885), wd(), b=.003, grain='y')
        for x in (-.25, .25):
            box(.055, .016, .252, (x, s*.200, .020), wd(), b=.003, grain='z')
            for z in (.05, .15, .24):
                lathe([(0, 0), (.0055, 0), (.0048, .0018), (0, .0024)], (x, s*.208, z), 'steel', 10, (-s*90, 0, 0))
        box(.016, .300, .050, (s*.378, 0, .205), wd(), b=.003, grain='y')
        for y in sides():
            for z in (.028, .235):
                box(.050, .003, .040, (s*.352, y*.1935, z), 'iron#4a4c4e', b=.001); box(.003, .050, .040, (s*.3715, y*.172, z), 'iron#4a4c4e', b=.001)
                for q in (.340, .362):
                    lathe([(0, 0), (.004, 0), (.003, .0018), (0, .002)], (s*q, y*.195, z+.020), 'steel', 8, (-y*90, 0, 0))
        q = spline([(s*.386, -.085, .230), (s*.410, -.080, .205), (s*.418, 0, .165), (s*.410, .080, .205), (s*.386, .085, .230)], 6)
        t = np.arange(len(q))
        for a in range(3):   # laid rope: three strands
            tube([p+.0065*np.array([math.cos(i*.9+a*2.094), 0, math.sin(i*.9+a*2.094)]) for i, p in enumerate(q)], .0066, 'rope~.6#b89c62', 6, 0)
        for y in sides():
            ball(.016, (s*.390, y*.086, .232), 'rope~.6#b89c62', seg=12, rows=8)
    for i in range(3):
        box(.74, .118, .018, (0, -.121+i*.121, .004), wd(), b=.003, grain='x')
    for x in (-.26, .26):
        box(.07, .384, .022, (x, 0, -.018), wd(), b=.004, grain='y')
    # hasps, hinges and the raised lid with a stay chain
    for x in (-.17, .17):
        box(.045, .005, .055, (x, -.1955, .205), 'steel', b=.0015)
        tube([(x-.014, -.200, .245), (x-.014, -.208, .222), (x+.014, -.208, .222), (x+.014, -.200, .245)], .0030, 'steel', 7, 2)
    with node('lid', 0, .196, .290, (-108, 0, 0)):
        for i in range(3):
            box(.760, .128, .020, (0, -.068-i*.1305, 0), wd(), b=.003, grain='x')
        for x in (-.27, .27):
            box(.060, .380, .016, (x, -.198, -.016), bare, b=.003, grain='y')
        for x in (-.25, .25):
            box(.040, .150, .004, (x, -.070, .020), 'iron#4a4c4e', b=.001)
            cyl(.0075, .055, (x, .004, .010), 'steel', axis='x', seg=14)
            for y in (-.05, -.10, -.135):
                lathe([(0, 0), (.0045, 0), (.0036, .002), (0, .0026)], (x, y, .024), 'steel', 9)
        for x in (-.17, .17):
            box(.030, .030, .006, (x, -.398, .004), 'steel', b=.0015)
        with at(0, -.200, .0205, (0, 0, 180)):
            text('7.62 MM', .052, (0, .055, 0), 'paint#ddd3a6', (-90, 0, 0), t=.0012); text('240 CARTRIDGES', .030, (0, 0, 0), 'paint#ddd3a6', (-90, 0, 0), t=.0012)
        with at(0, -.17, -.0025, (180, 0, 0)):   # packing slip inside the lid
            box(.17, .12, .0016, (0, 0, 0), 'paper#e6dcc0', b=0)
            for i in range(6):
                box(.13-(i % 3)*.02, .0045, .0006, (-.008, .042-i*.0155, .0016), 'paint#4a463c', b=0)
    chain((.345, .16, .262), (.352, .28, .56), .022, .0024, 'steel', .03)
    text('LOT 4471', .034, (0, -.1935, .062), 'paint#ddd3a6', t=.0012); text('AMMUNITION', .040, (0, -.1935, .128), 'paint#ddd3a6', t=.0012)
    # cartridges stood in a wooden block, a few on the ground, belts at one side and straw
    box(.700, .344, .006, (0, 0, .024), 'soil#5a452c', b=0)
    box(.440, .330, .095, (-.125, 0, .028), bare, b=.002)

    def shell(tip='copper'):
        lathe([(0, 0), (.0108, 0), (.0112, .0012), (.0094, .0024), (.0094, .0042), (.0110, .0056), (.0106, .0900), (.0078, .1020), (.0076, .1180), (0, .1180)], m='brass', seg=14)
        lathe([(.0072, .1150), (.0072, .1220), (.0066, .1350), (.0040, .1500), (.0012, .1570), (0, .1575)], m=tip, seg=12)
    for r in range(6):
        for i in range(9):
            if gr.random() < .07:
                cyl(.0112, .0012, (-.317+i*.048, -.135+r*.054, .1232), 'black', seg=12, b=0)
                continue
            with at(-.317+i*.048, -.135+r*.054, .092, (gr.uniform(-1.5, 1.5), gr.uniform(-1.5, 1.5), 0)):
                shell('paint#b8321e' if (r*9+i) % 5 == 0 else 'copper')
    for k in range(5):   # folded belt
        for i in range(7):
            with at(.150+(k % 2)*.004, -.125+i*.041, .040+k*.034, (0, 90, 0)):
                with at(rot=(0, 0, 0)):
                    lathe([(0, 0), (.0108, 0), (.0100, .003), (.0106, .0900), (.0078, .1020), (.0076, .1180), (.0066, .1350), (.0012, .1570), (0, .1575)], m='brass', seg=9)
            box(.024, .036, .024, (.200, -.125+i*.041, .028+k*.034), 'darksteel', b=.002)
    for x, y, a in ((-.46, -.32, 20), (-.36, -.36, 65), (.10, -.34, -30)):
        with at(x, y, -.007, (90, 0, a)):
            shell()


@asset('military', 'radio-field-set', WAR+' point-and-click-adventure', 'communications electronics')
def _():
    g, k = 'enamel#57603a', 'plastic#17181a'
    # case with pressed corners, bumper feet, latches and a hinged front frame
    loft([[(x, y, z) for x, z in [(a, .155+c) for a, c in rrect(.350*q, .270*q, .020, 5)]] for y, q in ((-.092, .975), (-.088, 1), (.088, 1), (.094, .975), (.096, .90))], g, soft=40)
    for y in (-.055, .055):
        loft([[(a, y+d, .155+c) for a, c in rrect(.3535+h, .2735+h, .021, 5)] for d, h in ((-.005, -.002), (-.003, .002), (.003, .002), (.005, -.002))], g, soft=45, caps=False)
    for x in sides():
        for y in sides():
            lathe([(0, 0), (.016, 0), (.018, .006), (.016, .022), (0, .022)], (x*.145, y*.062, 0), 'rubber#17171a', 16)
        box(.007, .030, .050, (x*.1785, -.068, .200), 'steel', b=.002)
        tube([(x*.181, -.080, .225), (x*.187, -.080, .195), (x*.187, -.056, .195), (x*.181, -.056, .225)], .0022, 'steel', 6, 3)
        lathe([(0, 0), (.009, 0), (.009, .006), (.005, .010), (0, .010)], (x*.175, .0, .245), 'steel', 14, (0, x*90, 0))
    P = -.0930
    loft([[(a, P+d, .155+c) for a, c in rrect(.322*q, .242*q, .012, 4)] for d, q in ((.002, 1), (-.004, 1), (-.006, .985))], 'gunmetal', soft=35)
    F = P-.006
    for x in sides():
        for z in (.045, .265):
            lathe([(0, 0), (.0042, 0), (.0038, .0016), (.0012, .0016), (0, .0004)], (x*.150, F, z), 'steel', 12, (90, 0, 0))
    lab = lambda s, x, z, h=.0072: text(s, h, (x, F-.0002, z), 'paint#e6e2d0', t=.0005)
    # lit tuning scale with a hairline, signal meter
    with at(-.070, F, .225):
        extr(rrect(.150, .056, .005, 4), .006, (0, -.002, 0), k, 'xz', b=.0015)
        box(.136, .002, .042, (0, -.006, -.021), 'glow#ffcf7a*.75', b=0)
        for i in range(27):
            box(.0009, .0008, .010 if i % 5 == 0 else .006, (-.060+i*.0046, -.0074, .004), 'black', b=0)
        for i, t in enumerate(('30', '40', '50', '60', '70')):
            text(t, .0070, (-.052+i*.025, -.0074, -.010), 'black', t=.0004)
        box(.0012, .0010, .038, (.018, -.0085, -.019), 'glow#ff3a1a', b=0)
        box(.140, .0012, .046, (0, -.0100, -.023), 'glass#dfe8e4', b=0)
    with at(.092, F, .222):
        lathe([(0, 0), (.036, 0), (.036, .005), (.033, .008), (.031, .006), (0, .006)], m=k, seg=32, rot=(90, 0, 0))
        cyl(.0305, .0010, (0, -.0062, 0), 'paint#f0ead2', axis='y', seg=30, b=0)
        for i in range(9):
            with at(0, -.0072, -.010, (0, -52+i*13, 0)):
                box(.0010, .0006, .0050, (0, 0, .0235), 'black' if i < 6 else 'paint#c4281e', b=0)
        with at(0, -.0080, -.010, (0, 18, 0)):
            box(.0010, .0008, .0270, (0, 0, 0), 'paint#c4281e', b=0)
        lathe([(0, 0), (.0045, 0), (.0035, .0028), (0, .003)], (0, -.0070, -.010), k, 12, (90, 0, 0))
        text('SIGNAL', .0048, (0, -.0070, -.0225), 'black', t=.0003)
    # knobs with skirts, pointers and engraved scales
    for x, z, r, n, t in ((-.112, .140, .026, 'TUNE', 30), (-.030, .140, .020, 'VOLUME', -60), (.036, .140, .017, 'SQUELCH', 100), (.092, .140, .017, 'BAND', -20)):
        with at(x, F, z):
            for i in range(11):
                with at(0, -.0004, 0, (0, -135+i*27, 0)):
                    box(.0009, .0006, .0040, (0, 0, r+.0030), 'paint#e6e2d0', b=0)
            with at(rot=(0, t, 0)):
                lathe([(0, 0), (r, 0), (r, .004), (r*.80, .006), (r*.76, .018), (r*.68, .020), (r*.60, .0188), (0, .0188)], m=k, seg=40, rot=(90, 0, 0), flute=(20, .025))
                box(.0018, .0014, r*.60, (0, -.0197, r*.05), 'paint#e6e2d0', b=0)
                lathe([(0, .0188), (r*.42, .0188), (r*.42, .0196), (0, .0200)], m='steel', seg=22, rot=(90, 0, 0))
        lab(n, x, z-r-.0145, .0062)
    # speaker with a punched cover, toggles, sockets with caps, lamps
    with at(-.092, F, .066):
        extr(rrect(.116, .066, .008, 4), .003, (0, -.001, 0), g, 'xz', b=.001)
        K.slabs([((-.046+i*.0092, -.0030, -.024+j*.0096), FRONT, (.0070, .0032, .0006), .5) for j in range(6) for i in range(11)], 'black', soft=20)
    for i, (x, n) in enumerate(((-.006, 'PWR'), (.024, 'LIGHT'), (.054, 'VOICE'))):
        with at(x, F, .082):
            lathe([(0, 0), (.0072, 0), (.0072, .002), (.0044, .003), (.0044, .007), (0, .007)], m='steel', seg=6, rot=(90, 0, 0), soft=20)
            tube([(0, -.006, 0), (0, -.017, (-1)**i*.007)], [.0018, .0030], 'chrome', 10, 0)
        lab(n, x, .064, .0050)
        lathe([(0, 0), (.0045, 0), (.0040, .003), (0, .0048)], (x, F, .104), ('glow#ff5a3a', 'glow#ffd05a', 'glow#6af08a')[i], 14, (90, 0, 0))
    for x, c in ((.092, 0), (.130, 1)):
        with at(x, F, .074):
            lathe([(0, 0), (.0150, 0), (.0150, .003), (.0120, .004), (.0120, .012), (.0095, .012), (.0095, .005), (0, .005)], m='metal#a8aaa6', seg=26, rot=(90, 0, 0))
            for a in np.arange(5)*TAU/5:
                cyl(.0011, .006, (.0055*math.cos(a), -.009, .0055*math.sin(a)), 'gold', axis='y', seg=6, b=0)
    lab('HANDSET', .092, .046, .0050); lab('POWER', .134, .046, .0050)
    # carrying strap, aerial base with a sprung whip
    tube([(-.120, 0, .288), (-.112, 0, .318), (0, 0, .332), (.112, 0, .318), (.120, 0, .288)], .0085, 'leather~.5#4a2f1c', 10, 6, flat=.55)
    for x in sides():
        box(.024, .034, .010, (x*.120, 0, .284), 'steel', b=.002)
        lathe([(0, 0), (.004, 0), (.003, .0024), (0, .003)], (x*.120, -.011, .294), 'steel', 10); lathe([(0, 0), (.004, 0), (.003, .0024), (0, .003)], (x*.120, .011, .294), 'steel', 10)
    with at(.140, .055, .288):
        lathe([(0, 0), (.0200, 0), (.0200, .006), (.0140, .010), (.0130, .022), (.0090, .026), (0, .026)], m=k, seg=24)
        t = np.linspace(0, 1, 100)
        tube(np.c_[.0062*np.cos(t*10*TAU), .0062*np.sin(t*10*TAU), .026+.040*t], .0013, 'steel', 6, 0)
        rod((0, 0, .064), (.004, .006, .34), .0030, 'darksteel', seg=8); rod((.004, .006, .34), (.020, .024, .80), .0018, 'darksteel', r2=.0010, seg=7)
        lathe([(0, 0), (.0042, 0), (.0042, .010), (0, .010)], (0, 0, .062), 'brass', 12); ball(.0032, (.020, .024, .802), 'brass', seg=10, rows=7)
    # handset lying in front on a coiled lead
    with at(.262, -.085, .020, (0, 0, 62)):
        M4.sculpt([M4.cone((-.075, 0, .012), (0, 0, .034), .0135, .0145), M4.cone((0, 0, .034), (.075, 0, .012), .0145, .0135), M4.cone((-.082, 0, -.002), (-.082, 0, .012), .0270, .0190), M4.cone((.082, 0, -.002), (.082, 0, .012), .0270, .0190)], .016, .0050, k, [M4.slab((0, 0, -.045), (.2, .1, .030), .002, k=.002)], tol=.00028)
        box(.050, .012, .008, (0, -.012, .032), 'rubber#b8321e', b=.002)
    c = spline([(.092, F-.012, .074), (.110, -.175, .040), (.165, -.205, .012), (.215, -.190, .010), (.232, -.158, .016)], 40)
    s_ = np.linspace(0, 1, len(c))
    T_ = np.gradient(c, axis=0); T_ /= np.linalg.norm(T_, axis=1)[:, None]
    U_ = np.cross(T_, [.1, .2, 1.]); U_ /= np.linalg.norm(U_, axis=1)[:, None]
    W_ = np.cross(T_, U_)
    a = s_*26*TAU
    r = .0055*np.clip(np.minimum(s_, 1-s_)*12, .15, 1)
    tube(c+U_*(r*np.cos(a))[:, None]+W_*(r*np.sin(a))[:, None]+[0, 0, .004], .0021, 'rubber#17171a', 6, 0)


@asset('military', 'watchtower-wooden', WAR+' '+TOWN, 'building lookout')
def _():
    S.budget = 42000
    K.thrift(1.5)
    pole, pl = 'wood#7a5c3a', 'wood#8c6b45'
    gr = np.random.default_rng(3)

    def log(a, b, r, m=pole, seg=9):
        a, b = np.asarray(a, float), np.asarray(b, float)
        w = [a+(b-a)*t+np.r_[gr.normal(0, .012, 3)]*(0 < t < 1) for t in np.linspace(0, 1, 5)]
        tube(w, [r*1.06, r*1.02, r, r*.98, r*.94], m, seg, 0)

    def lash(p, r):
        for q in range(3):
            torus(r+.012, .012, (p[0], p[1], p[2]-.03+q*.026), 'rope#b09660', (gr.uniform(-12, 12), gr.uniform(-12, 12), 0), 12, 5)
    leg = lambda x, y, z: np.array([x*(1.5-.45*z/4.6), y*(1.5-.45*z/4.6), z])
    for x in sides():
        for y in sides():
            log(leg(x, y, 0), leg(x, y, 4.62), .105, seg=12)
            slabstone(.55, .55, .22, (x*1.5, y*1.5, 0), 'stone', (0, 0, gr.uniform(0, 40)), rough=.03, n=5, seed=int(x*2+y)+5)
            log((x*1.03, y*1.03, 4.5), (x*1.03, y*1.03, 6.95), .070)
            for z in (.35, 2.3, 4.35):
                lash(leg(x, y, z), .105)
    # cross-braced sides
    for i in range(4):
        a = i*math.pi/2
        R = lambda p: np.array([p[0]*math.cos(a)-p[1]*math.sin(a), p[0]*math.sin(a)+p[1]*math.cos(a), p[2]])
        for z0, z1 in ((.35, 2.3), (2.3, 4.35)):
            log(R(leg(1, -1, z0)+[.10, 0, 0]), R(leg(1, 1, z1)+[.10, 0, 0]), .045); log(R(leg(1, 1, z0)+[.17, 0, 0]), R(leg(1, -1, z1)+[.17, 0, 0]), .045)
        for z in (2.3, 4.35):
            log(R(leg(1, -1.14, z)+[-.0, 0, .03]), R(leg(1, 1.14, z)+[0, 0, .03]), .060)
        for s in sides():   # brackets carrying the overhanging deck
            log(R(leg(1, s*.7, 3.75)), R((1.42, s*.76, 4.55)), .045)
    for y in (-1.15, -.4, .4, 1.15):
        log((-1.55, y, 4.60), (1.55, y, 4.60), .070)
    for i in range(14):
        box(.205, 3.02, .050, (-1.40+i*.2155, gr.uniform(-.03, .03), 4.675), pick(pl, 'wood#7c5e3c', 'wood#9a784f'), b=.008, grain='y')
    # boarded parapet with sandbags, rails, a gap for the ladder
    for i in range(4):
        with at(rot=(0, 0, i*90)):
            for k in range(12):
                if i == 0 and k in (5, 6):
                    continue
                box(.035, .225, .98+gr.uniform(-.05, .05), (1.43, -1.33+k*.242, 4.70), pick(pl, 'wood#7c5e3c', 'wood#6e5436', 'wood#9a784f'), (gr.uniform(-1.5, 1.5), 0, 0), b=.006, grain='z')
            for z in (4.95, 5.50):
                for y0, y1 in (((-1.42, -.26), (.26, 1.42)) if i == 0 else ((-1.42, 1.42),)):
                    beam((1.39, y0, z), (1.39, y1, z), .05, .10, pole)
            if i:
                box(.16, 2.96, .05, (1.42, 0, 5.70), pl, b=.01, grain='y')
                for k in range(5):
                    c = pick('#a58f66', '#93815a', '#b39c72')
                    with at(1.43, -1.10+k*.55, 5.75, (0, 0, gr.uniform(-5, 5))):
                        blob(.27, (0, 0, .085), 'canvas~2#a08c62', (.52, .98, .34), n=.07, freq=4, sub=2, seed=k+i*7); S.parts[-1].mat = 'canvas~2'+c
    # thatched roof on rafters, with a ridge cap
    for s in sides():
        log((s*1.10, -1.35, 6.92), (s*1.10, 1.35, 6.92), .055); log((-1.35, s*1.10, 6.98), (1.35, s*1.10, 6.98), .055)
    z1 = 8.25
    for i in range(8):
        a = i*math.pi/4+math.pi/8*0
        k = 1.62 if i % 2 == 0 else 2.05
        log((k*math.cos(a), k*math.sin(a), 6.86), (.05*math.cos(a), .05*math.sin(a), z1-.05), .035, seg=7)
    E_ = [(1.78*max(-1, min(1, 1.32*math.cos(t))), 1.78*max(-1, min(1, 1.32*math.sin(t))), 6.88) for t in np.linspace(0, TAU, 41)[:-1]]
    M_ = [(x*.52, y*.52, 7.58) for x, y, z in E_]
    T_ = [(x*.04, y*.04, z1) for x, y, z in E_]
    K.thatch(E_, M_, 4, 78, 'straw~.8', closed=True, tint=('#6b5630', '#cbab68'), t=.14, eave=.20, rag=.14)
    K.thatch(M_, T_, 3, 50, 'straw~.8', closed=True, tint=('#6b5630', '#cbab68'), t=.12, eave=.12, rag=.12)
    lathe([(0, 0), (.17, -.06), (.15, .06), (.06, .18), (.05, .30), (.09, .34), (0, .42)], (0, 0, z1-.02), 'straw~.8#8a6e3c', 14)
    torus(.075, .016, (0, 0, z1+.18), 'rope#b09660', seg=14, seg2=5)
    # pole ladder, searchlight on a yoke, alarm bell, flag, telephone wire
    for s in sides():
        log((1.86, s*.24, 0), (1.52, s*.24, 5.75), .042)
    for i in range(14):
        t = (i+.6)/14.2
        x = 1.86-.34*t
        log((x+.03, -.31, 5.75*t), (x+.03, .31, 5.75*t), .026, 'wood#9a784f', 7)
    with node('searchlight', -.55, -1.42, 6.02):
        lathe([(0, -.22), (.10, -.22), (.07, -.19), (.035, -.17), (.035, 0), (0, 0)], m='gunmetal', seg=16)
        tube([(-.25, 0, .24), (-.25, 0, .06), (-.12, 0, 0), (.12, 0, 0), (.25, 0, .06), (.25, 0, .24)], .018, 'gunmetal', 8, 3)
        with at(0, 0, .24, (12, 0, 0)):
            lathe([(0, -.20), (.09, -.19), (.17, -.10), (.215, .06), (.215, .16), (.230, .165), (.230, .185), (.200, .185), (.200, .10), (0, .10)], m='enamel#59623c', seg=30, rot=(90, 0, 0))
            lathe([(0, .13), (.200, .13), (.200, .14), (0, .165)], m='glow#fff2c8*1.3', seg=28, rot=(90, 0, 0))
            for x in (-.10, 0, .10):
                rod((x, -.180, -.17), (x, -.180, .17), .006, 'gunmetal', seg=5)
    with at(.80, -1.18, 6.62):
        tube([(0, .16, .25), (0, .02, .25), (0, 0, .20)], .012, 'iron', 7, 3)
        lathe([(0, .19), (.03, .18), (.055, .13), (.065, .05), (.095, .0), (.085, .005), (.055, .05), (0, .15)], m='brass', seg=22)
        ball(.018, (0, 0, -.01), 'iron', seg=10, rows=6); rod((0, 0, -.02), (0, 0, -.30), .006, 'rope', seg=5)
    rod((-1.03, 1.03, 6.8), (-1.10, 1.10, 9.3), .028, 'wood#9a784f', seg=8)
    p = sheet(lambda u, v: (-1.10+.75*u, 1.10+.06*math.sin(u*8+v)*u**.6, 8.72+.48*v-.10*u*u+.02*math.sin(u*9)), 20, 6, 'cloth#ffffff', .006, soft=75)
    paint(p, lambda P: np.where((np.abs(P[:, 2]-8.94+.05*(P[:, 0]+1.1)) < .085)[:, None], lin('#e6e0cc'), lin('#8a2f26')))
    K.cask(.24, .62, (.7, .75, 4.725), 'oak')
    for x, y in ((1.75, -1.55), (-1.7, -1.75), (-1.65, 1.7), (1.62, 1.78), (.3, -1.8)):
        tuft(20, .34, .022, .20, at_=(x, y, 0))


@asset('military', 'jerry-can-fuel', WAR+' survival-crafting', 'container petrol')
def _():
    g = 'enamel#566038'
    o = soften([(-.172, 0), (.172, 0), (.176, .010), (.176, .345), (.098, .432), (-.166, .432), (-.176, .420), (-.176, .010)], .022, 5)

    # pressed halves: a face that bulges, sunk X with rounded ribs, weld flange round the middle
    def press(x, z):
        """How far the side face stands out at (x, z): cushion shape with a sunken X and frame."""
        e = min(.176-abs(x), z, (.432-z) if x < .098 else (.432-z-(x-.098)*1.1)*.75)
        q = .0135*(1-math.exp(-max(e, 0)/.016))
        bx, bz = x/.128, (z-.196)/.150
        if max(abs(bx), abs(bz)) < 1:
            f = min(1, (1-max(abs(bx), abs(bz)))/.10)
            f = f*f*(3-2*f)
            d = min(abs(bx-bz), abs(bx+bz))/1.42*.138
            rib = math.exp(-(d/.0155)**4)
            q += -.0085*f*(1-rib)+.0010*rib*f
        return q
    for s in sides():
        nx, nz = 72, 88
        V, F = [], []
        for j in range(nz+1):
            z = .432*j/nz
            hw = .176 if z < .345 else np.interp(z, [.345, .432], [.176, .098])
            for i in range(nx+1):
                x = -.176+(.176+hw)*i/nx
                r = .020
                for cx, cz, sx, sz in ((-.176+r, r, -1, -1), (.176-r, r, 1, -1), (-.176+r, .432-r, -1, 1)):
                    if (x-cx)*sx > 0 and (z-cz)*sz > 0:
                        dx, dz = x-cx, z-cz
                        l = max(abs(dx), abs(dz))/max(math.hypot(dx, dz), 1e-9)
                        x, z_ = cx+dx*l, cz+dz*l
                        V.append((x, s*(.064+press(x, z_)), z_)); break
                else:
                    V.append((x, s*(.064+press(x, z)), z))
        w = nx+1
        for j in range(nz):
            for i in range(nx):
                a, b, c, d = j*w+i, j*w+i+1, (j+1)*w+i+1, (j+1)*w+i
                F += [(a, b, c), (a, c, d)] if s < 0 else [(a, c, b), (a, d, c)]
        emit(V, F, 'enamel#ffffff', soft=80)
        paint(S.parts[-1], lambda P: lin('#566038')*np.clip(1+.12*waves(P, 14, 4)-.30*np.clip(waves(P*[1, 1, .35], 22, 9)-.45, 0, 1), .4, 1.2)[:, None])
    loft([[(x*k, y, .216+(z-.216)*k) for x, z in o] for y, k in ((-.0645, 1), (-.052, 1.004), (.052, 1.004), (.0645, 1))], g, soft=45, caps=False)
    loft([[(x*k, y, .216+(z-.216)*k) for x, z in o] for y, k in ((-.0022, 1.0), (-.0022, 1.030), (.0022, 1.030), (.0022, 1.0))], g, soft=40, caps=False)
    # three-bar carrying handle
    for y in (-.040, 0, .040):
        tube([(-.140, y, .425), (-.136, y, .468), (-.118, y, .480), (.022, y, .480), (.040, y, .468), (.044, y, .425)], .0078, g, 12, 3)
    for x in (-.139, .043):
        tube([(x, -.040, .452), (x, .040, .452)], .0060, g, 10, 0)
    # spout with a cam-lever cap, gasket, pin and chain
    with at(.122, 0, .394, (0, 42, 0)):
        lathe([(0, 0), (.036, 0), (.036, .006), (.0275, .010), (.0265, .030), (.030, .032), (.030, .036), (0, .036)], m=g, seg=36)
        lathe([(0, .036), (.0285, .036), (.0285, .039), (0, .039)], m='rubber#8a2a1e', seg=34)
        lathe([(0, .039), (.0330, .039), (.0345, .041), (.0345, .049), (.0310, .053), (.0180, .055), (0, .0535)], m='steel', seg=40)
        for s in sides():
            extr([(-.045, .014), (-.030, .012), (.034, .036), (.036, .046), (.028, .048), (-.040, .028)], .0040, (0, s*.0330, 0), 'steel', 'xz', b=.0008)
            lathe([(0, 0), (.0060, 0), (.0050, .0030), (0, .0040)], (-.038, s*.0350, .021), 'steel', 14, (-s*90, 0, 0)); lathe([(0, 0), (.0050, 0), (.0042, .0026), (0, .0034)], (.029, s*.0350, .042), 'steel', 14, (-s*90, 0, 0))
        box(.020, .070, .0045, (.036, 0, .043), 'steel', (0, -14, 0), b=.0014)
    chain((.150, -.030, .398), (.040, -.052, .428), .010, .0011, 'steel', .012)
    # stencils, embossed maker's plate, fuel drip and a webbing strap
    text('PETROL', .032, (0, -.0795, .372), 'paint#e2c65a', t=.0012)
    with at(0, .0795, .366, (0, 0, 180)):
        text('20 L', .038, (0, 0, 0), 'paint#e2c65a', t=.0012)
    with at(-.1775, 0, .30):
        box(.0015, .070, .045, (0, 0, 0), 'brass', b=.0005)
        text('1943', .016, (-.0012, 0, .012), 'black', (0, 0, -90), t=.0004)
        for y in sides():
            ball(.0026, (-.0008, y*.030, .0225), 'steel', seg=8, rows=5)


@asset('military', 'parachute-supply-drop', 'battle-royale extraction-shooter military-fps', 'airdrop crate')
def _():
    S.budget = 46000
    gr = np.random.default_rng(6)
    wd = lambda: pick('wood#7d6b45', 'wood#73623e', 'wood#87754d')
    # skids, boarded crate, frame, diagonal braces and steel corners
    for y in (-.46, 0, .46):
        box(1.30, .11, .10, (0, y, 0), 'wood#8f7146', b=.01, grain='x')
    for i in range(7):
        box(.165, 1.28, .030, (-.54+i*.18, 0, .10), 'wood#9a7c50', b=.005, grain='y')
    box(1.10, 1.10, .84, (0, 0, .13), 'soil#3a2c1c', b=0)
    for i in range(4):
        with at(rot=(0, 0, i*90)):
            for k in range(5):
                box(.028, 1.14, .164, (.565, 0, .135+k*.169), wd(), b=.005, grain='y')
            for y in sides():
                box(.034, .12, .86, (.592, y*.535, .125), 'wood#a3834f', b=.006, grain='z')
            for z in (.125, .870):
                box(.034, .95, .115, (.592, 0, z), 'wood#a3834f', b=.006, grain='y')
            beam((.592, -.47, .28), (.592, .47, .85), .030, .10, 'wood#a3834f', (0, .6, -1))
            for y in sides():
                for z in (.155, .925):
                    extr([(0, 0), (.13, 0), (.13, .035), (.035, .13), (0, .13)] if y < 0 else [(0, 0), (0, .13), (-.035, .13), (-.13, .035), (-.13, 0)], .006, (.612, y*.590, z-.035 if z < .5 else z+.055), 'iron#55585a', 'yz', b=.001) if z < .5 else extr([(0, 0), (0, -.13), (.035, -.13), (.13, -.035), (.13, 0)] if y < 0 else [(0, 0), (-.13, 0), (-.13, -.035), (-.035, -.13), (0, -.13)], .006, (.612, y*.590, z+.055), 'iron#55585a', 'yz', b=.001)
                    for q in (.03, .09):
                        lathe([(0, 0), (.010, 0), (.008, .005), (0, .006)], (.614, y*(.590-q), z), 'steel', 9, (0, 90, 0))
    for i in range(7):
        box(.165, 1.16, .030, (-.498+i*.166, 0, .970), wd(), b=.005, grain='y')
    # webbing straps with ratchets, red cross-free stencils, smoke canister, lantern beacon
    for x in (-.33, .33):
        for p, q in (((x, -.625, .12), (x, -.625, 1.012)), ((x, .625, .12), (x, .625, 1.012))):
            beam(p, q, .070, .010, 'cloth#c4842a', (0, 1, 0))
        beam((x, -.630, 1.008), (x, .630, 1.008), .070, .010, 'cloth#c4842a')
        with at(x, -.632, .66):
            box(.085, .030, .13, (0, -.012, 0), 'steel', b=.004); cyl(.016, .10, (0, -.030, .09), 'steel', axis='x', seg=12); tube([(-.03, -.030, .03), (-.03, -.065, -.03), (.03, -.065, -.03), (.03, -.030, .03)], .007, 'steel', 7, 2)
    text('SUPPLY', .085, (0, -.6115, .54), 'paint#e8dfc0', t=.004)
    with at(.6125, 0, .62, (0, 0, 90)):
        extr(star(5, .15, .060), .004, (0, 0, 0), 'paint#e8dfc0', 'xz', b=0)
    with at(.42, -.40, 1.0):
        lathe([(0, 0), (.055, 0), (.055, .13), (.045, .14), (.02, .145), (.02, .17), (0, .17)], m='enamel#b8321e', seg=20)
        lathe([(.056, .04), (.056, .08)], m='paint#e8dfc0', seg=20)
    with at(-.42, -.40, 1.0):
        lathe([(0, 0), (.06, 0), (.06, .02), (.045, .025), (.045, .05), (0, .05)], m='black', seg=20); ball(.040, (0, 0, .055), 'glow#ff3a2a*1.4', lo=0, seg=18)
    # four webbing slings to a swivel, riser and a gored round canopy with vent and skirt band
    top = np.array([0, 0, 1.98])
    for x in sides():
        for y in sides():
            p = np.array([x*.53, y*.53, 1.0])
            tube([p, p+(top-p)*.5+[x*.01, y*.01, 0], top], .020, 'cloth#3a3d2e', 6, 2, flat=.35)
            tube([(x*.53-.03, y*.53, .985), (x*.53-.02, y*.53, 1.045), (x*.53+.02, y*.53, 1.045), (x*.53+.03, y*.53, .985)], .008, 'steel', 7, 2)
    lathe([(0, 0), (.035, .01), (.050, .04), (.035, .07), (.022, .09), (.045, .12), (.050, .15), (.03, .18), (0, .18)], (0, 0, 1.93), 'steel', 18)
    n, R = 16, 2.15
    a0 = lambda k: k*TAU/n

    def canopy(u, v):
        """Inflated dome: each gore billows between its seams and the hem scallops."""
        t = v*1.52
        s = abs(math.sin(u*n*math.pi))
        r = R*math.sin(t)**.94*(1+.055*s*v**.6)
        z = 4.05+1.42*math.cos(t)+.07*s*v**2-.16*max(0, v-.86)*4*(1-s)
        wob = .035*math.sin(u*TAU*3+1)*v
        return r*math.cos(u*TAU)*(1+wob*.5), r*math.sin(u*TAU)*(1-wob*.4), z+wob
    p = sheet(lambda u, v: canopy(u, .075+.925*v), n*6, 14, 'cloth~3#ffffff', .012, soft=80)

    def gores(P):
        k = np.floor((np.arctan2(P[:, 1], P[:, 0]) % TAU)/TAU*n-1e-6).astype(int)
        c = np.where((k % 2 == 0)[:, None], lin('#d2571f'), lin('#ece3cd'))
        r = np.hypot(P[:, 0], P[:, 1])
        c = np.where((r < .34)[:, None], lin('#8a2f18'), c)
        return c*np.clip(1+.07*waves(P, 3, 5), .8, 1.1)[:, None]
    paint(p, gores)
    for k in range(n):
        L_ = [canopy(k/n, v) for v in np.linspace(.075, 1, 12)]
        tube(np.array(L_)*[1.003, 1.003, 1]+[0, 0, .008], .010, 'rope#d8ccaa', 5, 0)
        e = np.array(canopy(k/n, 1))
        b = np.array([.10*math.cos(a0(k)), .10*math.sin(a0(k)), 2.42])
        rod(e, b, .0065, 'rope#d8ccaa', seg=5); rod(b, (b[0]*.35, b[1]*.35, 2.10), .0065, 'rope#d8ccaa', seg=5)
    torus(.165, .014, (0, 0, canopy(0, .075)[2]+.005), 'rope#d8ccaa', seg=26, seg2=6)
    tube([canopy(u, 1) for u in np.linspace(0, 1, 97)[:-1]], .013, 'rope#d8ccaa', 5, 0, True)
    lathe([(.092, 0), (.108, 0), (.108, .035), (.092, .035), (.092, 0)], (0, 0, 2.40), 'cloth#3a3d2e', 18)


@asset('military', 'cannon-field-bronze', 'grand-strategy artillery naval-combat real-time-tactics', 'weapon historic napoleonic')
def _():
    S.budget = 48000
    w, w2, ir = 'wood#5f7668', 'wood#54695c', 'iron#45484b'
    # dished, spoked wheels: turned nave, felloes with joints, iron tyre and bolts
    for s in sides():
        with node(f"wheel_{'l' if s > 0 else 'r'}", s*.76, 0, .70):
            for i in range(6):
                a = np.radians(np.linspace(i*60+.7, i*60+59.3, 9))
                loft([[(x, r*math.cos(t), r*math.sin(t)) for r, x in ((.575, -.036), (.575, .036), (.665, .040), (.665, -.040))] for t in a], w if i % 2 else w2, soft=30)
            lathe([(.664, -.040), (.690, -.043), (.698, -.036), (.698, .036), (.690, .043), (.664, .040), (.664, -.040)], m=ir, seg=56, rot=(0, 90, 0))
            for i in range(12):
                t = i*TAU/12+.13
                d = np.array([0, math.cos(t), math.sin(t)])
                tube([d*.08+[s*.030, 0, 0], d*.20+[s*.022, 0, 0], d*.42+[s*.008, 0, 0], d*.585], [.033, .026, .023, .026], w, 9, 2, flat=.85)
                lathe([(0, 0), (.011, 0), (.009, .005), (0, .006)], tuple(d*.697), 'steel', 8, (math.degrees(t)-90, 0, 0)) if i % 2 == 0 else None
            lathe([(.045, -.17), (.075, -.17), (.082, -.15), (.088, -.10), (.112, -.055), (.112, .055), (.090, .10), (.080, .15), (.072, .18), (.045, .18), (.045, -.17)], m=w2, seg=26, rot=(0, 90, 0))
            for x in (-.135, -.068, .068, .125):
                torus(.088 if abs(x) > .1 else .110, .0085, (x, 0, 0), ir, axis='x', seg=26, seg2=6)
            lathe([(0, .16), (.044, .16), (.044, .215), (.034, .225), (0, .225)], m=ir, seg=18, rot=(0, s*90, 0)); rod((s*.198, 0, -.062), (s*.198, 0, .062), .008, ir, seg=7)
    lathe([(0, -.60), (.050, -.60), (.050, .60), (0, .60)], (0, 0, .70), ir, 18, (0, 90, 0))
    box(1.16, .17, .16, (0, 0, .66), w, b=.012, grain='x')
    # stepped cheeks and trail with iron straps, elevating screw, handspike rings, tools
    for s in sides():
        extr(soften([(-.44, .72), (-.40, .92), (-.22, .955), (-.05, .945), (.16, .86), (.34, .80), (.62, .62), (.98, .44), (.98, .28), (.52, .42), (.10, .62), (-.20, .66)], .03), .085, (s*.185, 0, 0), w, 'yz', b=.010, grain='y')
        for y, z, a in ((-.30, .955, -4), (.02, .925, 16), (.52, .705, 30)):
            with at(s*.185, y, z, (-a, 0, 0)):
                box(.100, .060, .008, (0, 0, -.004), ir, b=.002)
                for q in sides():
                    box(.008, .060, .17, (q*.0480, 0, -.170), ir, b=.002)
                    lathe([(0, 0), (.011, 0), (.009, .005), (0, .006)], (q*.052, 0, -.11), 'steel', 9, (0, q*90, 0))
        # trunnion cap
        with at(s*.185, -.12, .965):
            loft([[(x, r*math.cos(t), r*math.sin(t)) for r, x in ((.056, -.040), (.056, .040), (.070, .040), (.070, -.040))] for t in np.radians(np.linspace(0, 180, 13))], ir, soft=35)
            for q in sides():
                box(.080, .055, .012, (0, q*.088, -.012), ir, b=.002); cyl(.012, .018, (0, q*.092, 0), 'steel', seg=6, b=.002)
    loft([[(x*k, y, z0+z*h) for x, z in rrect(.285, .150, .02, 3)] for y, k, z0, h in ((.58, 1, .56, 1), (1.0, .92, .38, 1), (1.6, .74, .235, .95), (2.05, .62, .120, .85), (2.16, .55, .095, .75))], w2, soft=35, grain='y')
    for y, z, k in ((1.12, .352, .88), (1.62, .230, .74), (2.02, .127, .63)):
        with at(0, y, z, (-15, 0, 0)):
            loft([[(a*1.0, q, c) for a, c in rrect(.300*k, .160, .02, 3)] for q in (-.028, .028)], ir, soft=35, caps=False)
    torus(.075, .016, (0, 2.235, .085), ir, (12, 0, 0), 26, 8)
    for y, z in ((1.40, .355), (1.86, .235)):
        torus(.042, .009, (0, y, z), ir, (90-15, 0, 0), 18, 6)
    lathe([(0, 0), (.020, 0), (.020, .28), (0, .28)], (0, .42, .62), 'steel', 14)
    t = np.linspace(0, 1, 90)
    tube(np.c_[.0215*np.cos(t*9*TAU), .42+.0215*np.sin(t*9*TAU), .63+.22*t], .0034, 'steel', 5, 0)
    with at(0, .42, .74):
        lathe([(0, 0), (.040, 0), (.040, .022), (0, .022)], m=ir, seg=20)
        for i in range(4):
            a = i*math.pi/2+.4
            rod((0, 0, .011), (.105*math.cos(a), .105*math.sin(a), .011), .008, ir, r2=.011, seg=7)
    box(.27, .09, .06, (0, .42, .575), w, b=.008)
    for s, m, L in ((1, 'brush', 1.75), (-1, 'worm', 1.65)):   # sponge staff and worm under the axle
        rod((s*.33, -.62, .60), (s*.33, -.62+L, .56), .017, 'wood#a88a58', seg=10)
        if s > 0:
            lathe([(0, 0), (.050, .004), (.056, .02), (.056, .16), (.045, .18), (0, .18)], (s*.33, -.62, .60), 'velvet#d8cdb0', 18, (90, 0, 0)); lathe([(0, 0), (.052, 0), (.052, .06), (0, .06)], (s*.33, -.62+L, .56), 'wood#a88a58', 18, (-90, 0, 0))
        else:
            q = np.linspace(0, 1, 40)
            tube(np.c_[s*.33+.030*np.cos(q*3*TAU), -.62-.16*q, .60+.030*np.sin(q*3*TAU)], .006, ir, 6, 0)
        for y in (-.02, .62):
            tube([(s*.23, y, .60), (s*.30, y, .555), (s*.355, y, .575), (s*.355, y, .615)], .007, ir, 6, 3)
    with node('barrel', 0, -.12, .965, (94, 0, 0)):
        # turned tube: cascabel, base ring, vent field, reinforces, astragals, muzzle swell
        lathe([(0, -.830), (.022, -.828), (.040, -.812), (.046, -.790), (.040, -.768), (.024, -.752), (.024, -.742), (.050, -.728), (.095, -.712), (.140, -.690), (.158, -.672), (.172, -.668), (.178, -.652), (.178, -.628), (.170, -.614), (.158, -.610),
               (.157, -.560), (.162, -.556), (.162, -.546), (.157, -.542), (.150, -.150), (.156, -.146), (.160, -.134), (.156, -.122), (.146, -.118), (.141, .060), (.147, .064), (.147, .078), (.138, .082), (.112, .800), (.118, .806), (.121, .816), (.118, .826), (.110, .832),
               (.110, .905), (.120, .950), (.140, 1.000), (.146, 1.020), (.142, 1.038), (.128, 1.050), (.110, 1.056), (.066, 1.056), (.064, .620), (0, .620)], m='bronze', seg=56, soft=38)
        lathe([(0, -.27), (.047, -.27), (.047, .27), (0, .27)], m='bronze', seg=24, rot=(0, 90, 0)); lathe([(.062, -.165), (.062, .165)], m='bronze', seg=24, rot=(0, 90, 0))
        for s in sides():   # dolphins: arched lifting handles
            tube([(s*.050, .140, -.070), (s*.060, .190, -.050), (s*.062, .212, .000), (s*.060, .190, .060), (s*.050, .130, .085)], [.018, .015, .013, .016, .010], 'bronze', 10, 5)
        with at(0, .1545, -.50, (-90, 0, 0)):
            lathe([(0, 0), (.016, 0), (.016, .006), (.006, .006), (.005, .002), (0, .002)], m='steel', seg=16)
        with at(0, .1500, -.34, (-91, 0, 0)):   # raised cipher and wreath on the reinforce
            for s in sides():
                for i in range(7):
                    a = math.radians(-70+i*22)
                    with at(s*.052*math.cos(a), .056*math.sin(a), -.002-.10*(.052*math.cos(a))**2/.02*.2, (0, s*18*math.cos(a), math.degrees(a)*s+(0 if s > 0 else 180)+90*0)):
                        ball(.013, (0, 0, 0), 'bronze', s=(.42, 1.1, .35), seg=8, rows=5)
            extr(star(6, .024, .011), .008, (0, 0, -.004), 'bronze', 'xy', b=.001)
        with at(0, .1645, -.655):
            box(.040, .010, .014, (0, .012, 0), 'bronze', b=.002)
    # pyramid of shot on a rope ring, leather bucket
    r = .058
    P = [(1.10+x*r*2.02, .62+y*r*1.76, r) for x, y in ((-1, -.66), (0, -.66), (1, -.66), (-.5, .34), (.5, .34), (0, 1.34))]+[(1.10+x*r*2.02, .62+y*r*1.76, r*2.64) for x, y in ((-.5, -.33), (.5, -.33), (0, .67))]+[(1.10, .62, r*4.28)]
    for p in P:
        blob(r, p, 'iron#33363a', n=.012, freq=4, sub=3, seed=int(p[0]*99))
    torus(.19, .022, (1.10, .62, .018), 'rope#a08a5a', seg=30, seg2=7)
    with at(-1.12, .55, 0):
        lathe([(0, .004), (.105, .004), (.112, .012), (.128, .235), (.134, .24), (.134, .25), (.122, .25), (.104, .03), (0, .03)], m='leather#4a2f1c', seg=30)
        for z in (.05, .20):
            torus(.114+.016*z/.2, .006, (0, 0, z), 'leather#2f1c10', seg=26, seg2=6)
        cyl(.114, .004, (0, 0, .19), 'liquid#3a4a4a', seg=26, b=0)
        tube([(.128*math.cos(a), 0, .24+.15*math.sin(a)) for a in np.linspace(0, math.pi, 11)], .007, 'rope#a08a5a', 6, 0)
