"""Batch 6: drinks."""
from batch_06_parts import *  # noqa: F401,F403
import forge

DR = 'cooking-and-time-management life-sim tycoon'


def straw(q, c, r=.0033, stripe='white'):
    """Paper straw along points q, open at the top, with a spiral stripe."""
    P = spline(q, 5)
    tube(P, r, 'gloss'+c, 12, 0)
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    n = int(s[-1]/.0045)
    t = np.linspace(.002, s[-1]-.001, n)
    C = np.c_[[np.interp(t, s, P[:, i]) for i in range(3)]].T
    T = np.gradient(C, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    X = np.cross(T, [.3, 1, .1])
    X /= np.linalg.norm(X, axis=1)[:, None]
    Y = np.cross(T, X)
    a = t/.0026/2.2
    tube(C+r*.93*(np.cos(a)[:, None]*X+np.sin(a)[:, None]*Y), r*.28, stripe, 5, 0, flat=1.)
    with at(*P[-1], rot=(0, math.degrees(math.atan2(math.hypot(*T[-1][:2]), T[-1][2])), 0)) if abs(T[-1][1]) < .3 else at(*P[-1]):
        cyl(r*.72, .0004, (0, 0, .0001), 'black', seg=12, b=0)


def dew(rf, z0, z1, n, s=.0011, seed=4, a0=0, a1=TAU, m='glass'):
    """Condensation beads and runs on a turned surface of radius rf(z)."""
    g = np.random.default_rng(seed)
    P = []
    for i in range(n):
        a, z = g.uniform(a0, a1), g.uniform(z0, z1)
        k = s*g.uniform(.5, 1.5)
        P.append(((rf(z)*math.cos(a), rf(z)*math.sin(a), z), (math.cos(a), math.sin(a), 0), k))
    stamp(lambda: lathe([(1, -.2), (.8, .45), (0, .75)], m=m, seg=6), P)


def cubes(P, s, m='gem#dff2fb', seed=2):
    """Rounded ice cubes, slightly hollowed on top."""
    g = np.random.default_rng(seed)
    for x, y, z in P:
        rbox(s, s*.96, s*.9, s*.2, (x, y, z), m, tuple(g.uniform(-28, 28, 3)*[1, 1, 3]), k=2, c=True, taper=.9)


def swirl(R, z0, H, turns=2.6, m='snow', ribs=6, seed=1):
    """Piped cream: a star-nozzle rope that winds up to a drawn-out tip."""
    t = np.linspace(0, 1, 90)
    a = t*turns*TAU
    r = R*(1-t)**.8
    q = np.c_[.62*r*np.cos(a), .62*r*np.sin(a), z0+H*(.13+.87*t**1.15)-.1*H*(1-t)]
    n = 14
    th = np.arange(n)*TAU/n
    rad = np.maximum(.46*R*(1-t)**.7, R*.035)
    lathe([(0, z0), (R*.7, z0), (R*.35, z0+H*.5), (0, z0+H*.8)], m=m, seg=14)
    T = np.gradient(q, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    X = np.cross(T, [0, 0, 1.])
    X /= np.maximum(np.linalg.norm(X, axis=1), 1e-6)[:, None]
    Y = np.cross(X, T)
    rings = []
    for i in range(len(t)):
        k = rad[i]*(1+.17*np.cos(th*(n/2)))
        w = th+a[i]*.5
        rings.append(q[i]+np.outer(k*np.cos(w), X[i])+np.outer(k*np.sin(w), Y[i]))
    loft(rings, m, soft=70)


def wedge(R, t, rind, flesh, at_=(0, 0, 0), rot=(0, 0, 0), n=8, pith='#fdf6dc', a0=0, a1=360):
    """Slice of citrus standing in XZ: rind, pith and juicy segments on both faces."""
    with at(*at_, rot=rot):
        k = 30
        full = a1-a0 >= 360
        o = circ(R, k) if full else np.vstack([[(0, 0)], arc(R, a0, a1, k//2)])
        extr(o, t, m='skin~'+f'{R*7:.2f}'+rind, b=t*.15)
        i_ = circ(R*.93, k) if full else np.vstack([[(0, R*.02)], arc(R*.93, a0+2, a1-2, k//2)])
        extr(i_, max(t*1.04, t+.0004), m='gloss'+pith, b=0)
        for j in range(n):
            p, q = a0+(a1-a0)*(j+.09)/n, a0+(a1-a0)*(j+.91)/n
            m_ = math.radians((p+q)/2)
            s = np.vstack([[(R*.1*math.cos(m_), R*.1*math.sin(m_))], arc(R*.86, p, q, 5)])
            extr(s, max(t*1.16, t+.0009), m='gem'+flesh, b=t*.1)


@asset('food', 'milkshake-strawberry', DR, 'drink dessert diner')
def _():
    # fluted soda glass on a stem
    lathe([(0, 0), (.037, 0), (.038, .003), (.034, .006), (.014, .012), (.011, .018), (.015, .025), (.028, .038), (.031, .052), (.043, .158), (.0445, .161), (.0425, .162), (.0405, .157), (.029, .054), (.02, .038), (0, .034)], m='glass', seg=48, soft=60)
    for i in ring(10, 0):
        tube([(.0305, 0, .05), (.0365, 0, .1), (.0425, 0, .148)], [.0012, .0022, .0008], 'glass', 7, 2)
    shake = lambda V, N, C: mix('#e8688e', '#f8b8c8', np.clip(.55+.9*waves(np.c_[V[:, :2]*1.0, V[:, 2:]*.5], 60, 5)+.3*(V[:, 2]-.1)/.05, 0, 1))
    lathe([(0, .036), (.018, .04), (.028, .055), (.0395, .152), (0, .155)], m='liquid', seg=60, sm=2)
    rework(S.parts[-1], None, shake)
    # syrup running down inside
    for i in range(7):
        a = i*.9+.2
        L = rand(.03, .075)
        c, s = math.cos(a), math.sin(a)
        R = lambda z: np.interp(z, [.054, .157], [.0288, .0403])
        tube([(R(z)*c, R(z)*s, z) for z in (.152, .152-L*.5, .152-L)], [.0026, .0016, .0024], 'liquid#b81a3a', 7, 3)
    lathe([(0, .148), (.041, .149), (.0415, .158), (.034, .166), (0, .168)], m='snow', seg=40)
    rework(S.parts[-1], lambda V, N: .0014*waves(V, 90, 3))
    swirl(.037, .158, .052)
    # sauce over the cream, sprinkles, cherry with its stalk
    lobes = [(i*TAU/7+.25*math.sin(i*3), .6+.4*abs(math.sin(i*1.9+.6))) for i in range(7)]
    drape(lambda a: .0125+.021*max(w*math.exp(-(((a-c+math.pi) % TAU-math.pi)/.2)**2) for c, w in lobes), (0, 0, .2125), 'gloss#b81432', .0021, 12, 84)
    lathe([(0, 0), (.007, .001), (.0128, .009), (.0118, .018), (.005, .0225), (.0012, .0205), (0, .0205)], (0, 0, .209), 'gloss#c81428', 28, sm=2)
    tube([(0, 0, .229), (.003, 0, .243), (.012, .002, .255), (.016, .003, .257)], [.0009, .0007, .0007, .0013], 'leaf#6a8a2a', 6, 4)
    for i in range(34):
        a = i*2.4
        r = .015+.019*(i % 9)/9
        z = .204-.75*(r-.012)
        with at(r*math.cos(a), r*math.sin(a), z, (rand(0, 180), rand(0, 180), 0)):
            lathe([(0, -.0026), (.0007, -.0022), (.0007, .0022), (0, .0026)], m='gloss'+pick('#e84a4a', '#4a9ae8', '#f0c83a', '#5ac05a', '#ffffff'), seg=6)
    straw([(.017, .008, .12), (.023, .012, .2), (.0265, .0145, .25), (.0305, .015, .2585), (.048, .017, .272)], '#e8405a')
    # strawberry on the rim
    with at(-.043, -.006, .163, (0, -22, 0)):
        lathe([(0, -.016), (.006, -.013), (.0125, -.001), (.013, .006), (.008, .0115), (0, .012)], m='gloss#d8203a', seg=26, sm=3)
        P = []
        for i in range(34):
            z = -.012+.02*(i/34)
            r = np.interp(z, [-.016, -.013, -.001, .006, .0115], [0, .006, .0125, .013, .008])
            P.append(((r*math.cos(i*2.4), r*math.sin(i*2.4), z), (math.cos(i*2.4), math.sin(i*2.4), -.3), .0007))
        stamp(lambda: ball(1, m='gloss#f8d870', s=(.7, 1.1, .5), seg=6, rows=4), P)
        for i in ring(7, .001):
            leaf(.013, .0055, (0, 0, .0118), 'leaf#4f9a3a', (0, -12, 0), droop=.5, t=.0004)
    dew(lambda z: np.interp(z, [.05, .1, .158], [.031, .0372, .043]), .05, .14, 60, .0009)


@asset('food', 'cocktail-tropical', DR+' life-sim', 'drink juice umbrella bar')
def _():
    # hurricane glass with a knopped stem
    lathe([(0, 0), (.035, 0), (.0355, .002), (.03, .0045), (.008, .009), (.005, .016), (.0085, .026), (.005, .036), (.0055, .058), (.012, .067), (.027, .083), (.04, .108), (.0385, .132), (.036, .15), (.0375, .166), (.042, .18), (.0412, .1812), (.0402, .18), (.0357, .166), (.0342, .15), (.037, .13), (.0383, .108), (.0255, .085), (.01, .0705), (0, .069)], m='glass', seg=56, sm=1, soft=70)
    sun = lambda V, N, C: mix(mix('#e02a3a', '#f89020', np.clip((V[:, 2]-.078)/.028+.25*waves(V, 55, 3), 0, 1)), '#fcc840', np.clip((V[:, 2]-.112)/.035+.2*waves(V, 55, 6), 0, 1))
    lathe([(0, .0705), (.0095, .072), (.0273, .083), (.0403, .108), (.0388, .132), (.0363, .15), (.0369, .16), (0, .1605)], m='liquid', seg=52, sm=4)
    rework(S.parts[-1], None, sun)
    cubes([(.012, .006, .15), (-.014, .01, .153), (-.002, -.016, .154), (.016, -.012, .148), (-.017, -.008, .147), (.001, .02, .149)], .0175)
    wedge(.0235, .0052, '#f09020', '#f8a838', (-.041, -.002, .185), (0, 0, 18), 9)
    # paper umbrella: ribbed canopy with painted rings
    with at(.016, -.006, .148, (6, 26, 0)):
        rod((0, 0, 0), (0, 0, .101), .0011, 'pine', seg=8)
        n = 16

        def um(u, v):
            r = .0375*v
            k = 1 if round(u*n*2) % 2 else 0
            return r*math.cos(u*TAU), r*math.sin(u*TAU), .0965-.0225*v**1.15-.0016*k*v
        sheet(um, n*2, 7, 'paper~.12', .0005, soft=20)
        rework(S.parts[-1], None, lambda V, N, C: mix(mix('#e83a80', '#ffd84a', np.clip(3-np.abs(np.hypot(V[:, 0], V[:, 1])-.021)/.0025, 0, 1)), '#4ac0b0', np.clip(3-np.abs(np.hypot(V[:, 0], V[:, 1])-.034)/.0022, 0, 1)))
        for i in ring(8, 0):
            rod((.0014, 0, .07), (.021, 0, .0835), .0005, 'pine', seg=5)
        lathe([(.0025, .066), (.0025, .072), (0, .072)], m='pine', seg=10)
        ball(.0018, (0, 0, .101), 'gloss#ffd84a', seg=10, rows=7)
    straw([(-.004, .012, .085), (.0, .019, .165), (.002, .0225, .2), (.005, .024, .2085), (.02, .027, .22)], '#3ac0a8')
    # skewer with cherry, pineapple and its leaves
    rod((-.034, -.022, .186), (.036, -.027, .19), .0009, 'pine', seg=6)
    ball(.0085, (.004, -.025, .188), 'gloss#c81428', seg=18, rows=12)
    ball(.0085, (-.0125, -.0238, .187), 'gloss#c81428', seg=18, rows=12)
    with at(.021, -.026, .189, (0, 90, 5)):
        extr(np.vstack([arc(.017, 60, 120, 8), arc(.005, 120, 60, 4)])-[0, .011], .009, m='food~.2#f8d040', b=.001)
        for i in range(5):
            b = math.radians(66+i*12)
            box(.0008, .0095, .009, (.011*math.cos(b), 0, .011*math.sin(b)-.011), 'food~.2#d8a020', (0, 0, 0), c=True, b=0)
    for i in range(4):
        leaf(.05-.006*i, .011, (.033, .006+.004*i, .176), 'leaf#4f9a4a', (0, -72+7*i, 20+i*32), droop=.25, fold=.5, t=.0006)
    dew(lambda z: np.interp(z, [.083, .108, .132, .15], [.027, .04, .0385, .036]), .088, .15, 90, .0009)
    # sugared rim
    for i in range(90):
        a = i*2.4
        ball(rand(.0006, .0012), (.0415*math.cos(a), .0415*math.sin(a), .1805+rand(-.003, .001)), 'snow', seg=5, rows=4)


@asset('food', 'hot-chocolate-marshmallow', DR, 'drink cocoa winter mug')
def _():
    knit = 'wax#e8dcc4'
    # stoneware mug with a foot ring and a glaze line, knitted cosy around its middle
    lathe([(0, .002), (.03, .002), (.031, 0), (.034, 0), (.036, .004), (.0425, .01), (.0435, .02), (.0435, .088), (.0425, .0925), (.0405, .0925), (.0395, .088), (.0395, .02), (0, .012)], m='ceramic#b83a34', seg=48, soft=60)
    lathe([(.0438, .087), (.0432, .0925), (.0416, .0942), (.0398, .0922), (.0398, .086)], m='ceramic#f0e2cc', seg=48)
    tube([(.0415, 0, .078), (.056, 0, .081), (.0705, 0, .07), (.0715, 0, .048), (.06, 0, .028), (.0415, 0, .024)], [.0072, .006, .0055, .0055, .006, .0072], 'ceramic#b83a34', 14, 6, flat=1.25)
    V0 = []
    for j in range(9):
        z = .0265+.0052*j
        for i in range(38):
            a = math.radians(24+312*(i+.5)/38)
            for s in sides():
                V0.append((a+s*.034, z, s))
    P, Fs = [], []
    for a, z, s in V0:
        # each stitch leg is a slanted, tapered bead
        c = np.array([math.cos(a), math.sin(a), 0])*.0446+[0, 0, z]
        t = np.array([-math.sin(a), math.cos(a), 0])
        up = np.array([0, 0, 1.])*.0040+t*s*.0017
        o = np.array([math.cos(a), math.sin(a), 0])*.0013
        w = np.cross(up, o)
        w *= .0021/np.linalg.norm(w)
        k = len(P)
        P += [c-up, c+w, c+o, c-w, c-o, c+up]
        Fs += [(k, k+1, k+2), (k, k+2, k+3), (k, k+3, k+4), (k, k+4, k+1), (k+5, k+2, k+1), (k+5, k+3, k+2), (k+5, k+4, k+3), (k+5, k+1, k+4)]
    emit(np.array(P), Fs, knit, soft=80)
    sheet(lambda u, v: (.0442*math.cos(math.radians(22+316*u)), .0442*math.sin(math.radians(22+316*u)), .0235+.0475*v), 48, 1, 'cloth~.2#cbbc9e', 0)
    for z in (.0215, .0735):
        for q in (0, .0022):
            tube([(.0449*math.cos(a), .0449*math.sin(a), z+q) for a in np.radians(np.linspace(22, 338, 60))], .0014, 'wax#b83a34', 7, 0)
    for i, a in enumerate((-90,)):
        with at(rot=(0, 0, a+90)):
            extr(star(6, .0125, .004, 90), .0022, (0, -.0466, .048), 'wax#b83a34', b=.0005)
    cyl(.0393, .003, (0, 0, .0795), 'liquid#5a3018', seg=44)
    for i in range(40):
        a, r = i*2.4, .0365+.0015*(i % 2)
        ball(rand(.0007, .0017), (r*math.cos(a), r*math.sin(a), .0826), 'liquid#a87048', seg=7, rows=5)
    # marshmallows, one half melted, with cocoa dust
    for i, (x, y, z, rx, ry) in enumerate(((-.014, -.012, .0835, 12, 8), (.012, -.017, .083, -14, 60), (.018, .008, .084, 8, -12), (-.003, .016, .084, -70, 10), (-.02, .009, .083, 5, 20), (.002, -.001, .0915, 14, -30), (.012, .021, .083, 30, 5))):
        with at(x, y, z, (rx, ry, i*40)):
            lathe([(0, -.0072), (.0065, -.0072), (.0086, -.0055), (.0089, .0), (.0086, .0055), (.0065, .0072), (0, .0068)], m=('wax#fdf8f2', 'wax#f8c8d4')[i % 3 == 1], seg=24, sm=2)
            for q in range(6):
                ball(.0006, (rand(-.006, .006), rand(-.006, .006), .0071), 'soil#5a3018', seg=5, rows=4)
    lathe([(0, 0), (.011, 0), (.0135, .0015), (.0135, .0025), (0, .0032)], (-.022, -.014, .0822), 'wax#fdf8f2', 24)
    # cinnamon quills and a dark stirring spoon
    for k, (a, b) in enumerate((((-.022, .018, .05), (-.05, .043, .14)), ((-.014, .024, .05), (-.036, .056, .132)))):
        a, b = np.array(a), np.array(b)
        d = (b-a)/np.linalg.norm(b-a)
        X = np.cross(d, [1, 0, 0.]); X /= np.linalg.norm(X)
        Y = np.cross(d, X)
        t = np.linspace(0, 2.2*TAU, 40)
        rr = .0014+.0042*t/t[-1]
        w = rr[:, None]*(np.cos(t)[:, None]*X+np.sin(t)[:, None]*Y)
        sheet(lambda u, v: tuple(a+(b-a)*v+w[min(39, int(round(u*39)))]), 39, 2, 'bark~.16#a0592a', .0008)
    tube([(.02, .026, .06), (.038, .034, .125), (.044, .037, .15)], [.0022, .0018, .003], 'chrome', 10, 4, flat=.6)
    # saucer napkin and a gingerbread star
    lathe([(0, 0), (.045, 0), (.062, .006), (.0655, .0095), (.0645, .0105), (.06, .0082), (.044, .003), (0, .003)], (0, 0, -.004), 'ceramic#f0e2cc', 52)
    with at(.0, -.057, .0085, (24, 0, 12)):
        extr(star(5, .014, .0075), .0036, m='food~.2#b87038', plane='xy', b=.0012)
        q = star(5, .0112, .0057)
        tube(np.c_[q, np.full(10, .002)], .0006, 'white', 5, 0, True)
        rivets([(0, 0, .0019), (.004, .002, .0019), (-.004, .002, .0019)], .0011, m='gloss#d8302a')


@asset('food', 'teapot-herbal-glass', DR, 'drink tea ceremony')
def _():
    g, w = 'glass', 'wood~.13#c8a060'
    lathe([(0, 0), (.046, 0), (.05, .002), (.069, .018), (.0785, .042), (.077, .064), (.063, .088), (.045, .101), (.0375, .105), (.0375, .11), (.0355, .11), (.0355, .1045), (.044, .0985), (.061, .0865), (.0748, .063), (.0762, .042), (.067, .0195), (.049, .0045), (0, .0045)], m=g, seg=60, soft=70)
    lathe([(0, .0052), (.051, .0055), (.0693, .018), (.0788, .042), (.0774, .064), (.0702, .0765), (0, .0768)], m='liquid#e08a1a', seg=60, soft=70)
    tube([(.069, 0, .034), (.084, 0, .042), (.094, 0, .062), (.104, 0, .088), (.119, 0, .102)], [.0155, .0125, .009, .0068, .0062], g, 16, 6)
    tube([(.07, 0, .035), (.083, 0, .043), (.092, 0, .06), (.0965, 0, .0755)], [.0158, .0128, .0094, .0076], 'liquid#e08a1a', 12, 5)
    tube([(-.05, 0, .099), (-.078, 0, .112), (-.106, 0, .1), (-.111, 0, .066), (-.094, 0, .04), (-.073, 0, .033)], [.0068, .0058, .0055, .0055, .006, .0075], g, 14, 6)
    # bamboo lid with a seal and turned knob
    lathe([(0, 0), (.034, 0), (.034, .0045), (.042, .005), (.043, .008), (.0405, .012), (.0125, .0145), (.0075, .019), (.0075, .023), (.0125, .029), (.0125, .034), (.008, .038), (0, .0385)], (0, 0, .108), w, 44, soft=50)
    lathe([(.0342, .001), (.0354, .002), (.0342, .0035)], (0, 0, .107), 'rubber#f0f0f0', 40)
    # steel infuser with drilled rows of holes
    lathe([(0, 0), (.0165, 0), (.018, .002), (.018, .058), (.02, .0595), (.02, .061), (.0172, .061)], (0, 0, .044), 'chrome', 36)
    stamp(lambda: lathe([(.00125, 0), (0, .0001)], m='black', seg=7), [((.01805*math.cos(a), .01805*math.sin(a), .052+j*.0045), (math.cos(a), math.sin(a), 0)) for j in range(9) for a in (np.arange(18)+.5*(j % 2))*TAU/18])
    # chamomile heads, mint and petals steeping
    for i, (x, y, z) in enumerate(((.045, -.02, .068), (-.03, -.046, .062), (.02, .05, .066), (-.052, .018, .058), (.03, -.05, .04), (-.045, -.02, .03), (.052, .02, .036))):
        with at(x, y, z, (rand(-35, 35), rand(-35, 35), i*50)):
            for j in ring(9, .0028):
                leaf(.0075, .0033, (0, 0, 0), 'cloth~.2#fdfaf0', (0, -8, 0), droop=.5, fold=.1, n=3, t=.0003)
            ball(.0036, (0, 0, .0008), 'food~.2#f0b820', s=(1, 1, .7), seg=12, rows=7)
    for i in range(12):
        leaf(.02, .011, (rand(-.04, .04), rand(-.04, .04), rand(.012, .06)), 'leaf#5f8f34', (rand(-40, 40), rand(-40, 40), i*77), droop=.3, t=.0005)
    # tealight warmer below: slatted bamboo trivet
    lathe([(.056, 0), (.0625, .001), (.0635, .006), (.0625, .011), (.056, .012)], (0, 0, -.0125), w, 48)
    for i in range(5):
        q = (i-2)*.0205
        box(2*math.sqrt(.057**2-q*q), .0105, .008, (0, q, -.0105), w, b=.0015, grain='x')
    # cup, saucer, honey dipper and lemon
    with at(.125, -.095, -.0125):
        lathe([(0, 0), (.03, 0), (.034, .002), (.05, .0065), (.056, .0095), (.055, .011), (.048, .009), (.033, .0045), (0, .004)], m=w, seg=48)
        lathe([(0, .0045), (.018, .0045), (.0265, .012), (.0315, .028), (.0325, .046), (.0313, .0465), (.0298, .029), (.0248, .0145), (.016, .0085), (0, .0085)], m=g, seg=44, soft=70)
        lathe([(0, .0092), (.0155, .0092), (.0268, .012), (.0317, .028), (.0322, .037), (0, .0372)], m='liquid#e08a1a', seg=40)
        with at(.004, -.002, .0385, (90, 0, 0)):
            wedge(.0155, .002, '#f0d020', '#f8e460', n=8)
        tube([(.029, 0, .036), (.043, 0, .036), (.0425, 0, .02), (.0265, 0, .0155)], .0028, g, 9, 5)
    with at(.02, -.115, -.007, (0, 90, 20)):
        lathe([(0, -.075), (.003, -.073), (.0028, -.02), (.0035, .02), (.003, .032)], m=w, seg=16)
        for i in range(6):
            r = .009*math.sin(math.pi*(i+1.2)/7.6)**.6
            lathe([(.003, 0), (r, .0004), (r, .0032), (.003, .0036)], (0, 0, .03+i*.0052), w, 22)


@asset('food', 'smoothie-green-jar', DR+'', 'drink healthy kiwi')
def _():
    g = 'glass'
    # mason jar: rounded square shoulders, screw thread and embossed panel
    lathe([(0, .002), (.03, .001), (.034, 0), (.0385, .004), (.0405, .012), (.0405, .086), (.038, .095), (.0335, .1005), (.0325, .104), (.0325, .1175), (.034, .1185), (.0335, .1205), (.031, .1205), (.0305, .104), (.0315, .0995), (.036, .0935), (.0385, .085), (.0385, .013), (.035, .006), (0, .005)], m=g, seg=60, soft=70)
    coil(.0327, .0012, .1055, .1145, 1.8, g, 6, 30)
    sm_ = lambda V, N, C: mix(mix('#4f8f24', '#a8d850', np.clip(.5+.8*waves(V, 70, 4)+4*(V[:, 2]-.06), 0, 1)), '#d8f0a0', np.clip((V[:, 2]-.093)*160, 0, .6))
    lathe([(0, .0065), (.0345, .0075), (.0407, .013), (.0407, .086), (.0365, .0945), (.031, .0985), (.0298, .104), (0, .105)], m='liquid', seg=56, sm=3, soft=70)
    rework(S.parts[-1], None, sm_)
    for i in range(46):
        a, z = rand(0, TAU), rand(.014, .085)
        ball(.0008, (.0407*math.cos(a), .0407*math.sin(a), z), 'black', s=(1, 1, 1.5), seg=5, rows=4)
    tube([(.0385, 0, .084), (.053, 0, .0865), (.066, 0, .079), (.0675, 0, .055), (.064, 0, .034), (.052, 0, .0245), (.0385, 0, .0275)], [.0068, .0055, .005, .005, .005, .0055, .0068], g, 14, 6, flat=1.2)
    with at(0, -.0405, .05):
        extr(rrect(.036, .042, .012, 6), .0018, m=g, b=.0006, holes=[rrect(.033, .039, .011, 6)])
        text('FRESH', .0065, (0, -.0006, .008), g, t=.0014)
        with at(0, -.0006, -.008):
            extr(spline([(0, -.009), (.009, .0), (.004, .009), (0, .012), (-.004, .009), (-.009, 0)], 3, True), .0014, m=g, b=.0004)
    # froth
    for i in range(60):
        a, r = i*2.4, .029*math.sqrt((i+.5)/60)
        ball(rand(.0014, .0034), (r*math.cos(a), r*math.sin(a), .1052), 'liquid#cdeb92', s=(1, 1, .7), seg=8, rows=5)
    straw([(-.004, .006, .06), (-.011, .012, .14), (-.0165, .0165, .19)], '#58a83a', .0042)
    # kiwi slice on the rim
    with at(.0275, -.014, .1235, (0, 0, -28)):
        R = .0205
        extr(circ(R, 40), .0055, m='fur~.12#7a5a34', b=.0012)
        extr(circ(R*.95, 40), .0058, m='gem#7fc42e', b=.0002)
        for j in range(20):
            a = j*TAU/20
            q = np.array([(R*.3*math.cos(a-.03), R*.3*math.sin(a-.03)), (R*.88*math.cos(a-.035), R*.88*math.sin(a-.035)), (R*.88*math.cos(a+.035), R*.88*math.sin(a+.035)), (R*.3*math.cos(a+.03), R*.3*math.sin(a+.03))])
            extr(q, .0062, m='gem#b8e460', b=0)
        extr(np.c_[circ(1, 26)*[R*.27, R*.33]], .0064, m='food~.2#eef4c8', b=.0002)
        P = [((R*(.4+.09*(j % 2))*math.cos(a), s*.0029, R*(.4+.09*(j % 2))*math.sin(a)), (0, s, 0), .0011) for s in sides() for j, a in enumerate((np.arange(24)+.5)*TAU/24)]
        stamp(lambda: ball(1, m='gloss#17120e', s=(.6, 1, .5), seg=6, rows=4), P)
    for i, (L, r, a) in enumerate(((.03, -52, 100), (.027, -38, 175), (.026, -34, 40), (.022, -60, 250), (.018, -70, 330))):
        leaf(L, L*.62, (-.012, -.008, .106), 'leaf#4faa3f', (0, r, a), droop=.45, fold=.3, n=7, t=.0006)
    rod((-.012, -.008, .1), (-.012, -.008, .118), .001, 'leaf#6aaa4a', seg=6)
    dew(lambda z: .0408, .014, .085, 70, .001, 5)
    # gingham cloth tag tied at the neck
    t = np.arange(40)*TAU/40
    tube(np.c_[.0338*np.cos(t), .0338*np.sin(t), .1015+.0004*np.sin(9*t)], .0011, 'rope#c8a870', 6, 0, True)
    for s in sides():
        tube([(-.0, .034, .1015), (s*.009, .042, .106), (s*.016, .04, .1015), (s*.008, .037, .099), (0, .0345, .101)], .0009, 'rope#c8a870', 5, 4)
        tube([(0, .0345, .101), (s*.006, .043, .09), (s*.01, .0425, .076)], .0009, 'rope#c8a870', 5, 4)


@asset('food', 'soda-can-cola', DR+' escape-room-and-hidden-object', 'drink fizzy aluminium')
def _():
    c = 'chrome'
    # real can profile: domed base, stand rim, necked shoulder, rolled seam
    lathe([(0, .0085), (.012, .0075), (.019, .004), (.0225, .0003), (.0245, 0), (.026, .0012), (.0285, .0065), (.0328, .012)], m=c, seg=60)
    n = 60
    forge.lathe([(.0328, .012)]+[(.0331, z) for z in np.linspace(.0145, .103, 38)]+[(.0326, .1065), (.031, .1105), (.0286, .1142), (.0268, .1165)], m='gloss', seg=n, soft=70)

    def art(V, N, C):
        z = V[:, 2]
        b = np.clip((.016-z)/.0015, 0, 1)
        return mix(mix('#cc1620', '#8a0a14', np.clip((.05-z)/.05, 0, 1)), '#1a1214', b*.9)
    rework(S.parts[-1], None, art)
    for off, w, c_ in ((0, .0062, 'gloss#f8f6f2'), (-.0105, .0013, 'gloss#f8f6f2'), (.0092, .0009, 'gloss#e8b83a')):
        sheet(lambda u, v: (.03322*math.sin(u*TAU), -.03322*math.cos(u*TAU), .056+.0105*math.sin(u*TAU*2-.4)+off*(1+.25*math.sin(u*TAU*2+1))+(v-.5)*2*w*(.55+.45*math.sin(u*TAU*2+1.2))), 90, 2, c_, 0, soft=70)
    lathe([(.0268, .1163), (.0276, .1178), (.0276, .1198), (.0268, .1207), (.0257, .1204), (.0254, .1178), (.0246, .1155), (.0236, .1153), (.0226, .1172), (0, .1172)], m=c, seg=60)
    with at(0, 0, .11725):
        # scored mouth, stiffening bead, tab with a finger hole and rivet
        q = np.c_[circ(1, 30)*[.0088, .0066]]+[0, -.0118]
        tube(np.c_[q, np.zeros(30)], .00035, 'darksteel', 5, 0, True)
        tube(np.vstack([np.c_[arc(.0205, -160, -20, 18), np.zeros(18)], np.c_[arc(.0205, 20, 160, 18), np.zeros(18)]]), .0005, c, 5, 0, True)
        tab = spline([(0, -.0085), (.0058, -.006), (.0072, .0), (.0068, .0085), (.004, .0125), (0, .0133), (-.004, .0125), (-.0068, .0085), (-.0072, 0), (-.0058, -.006)], 4, True)
        hole = np.c_[circ(1, 18)*[.0043, .0032]]+[0, .0077]
        extr(tab, .0011, (0, 0, .0012), c, 'xy', b=.0003, holes=[hole])
        tube(np.c_[inset(tab, .0006), np.full(len(tab), .0018)], .0007, c, 6, 0, True)
        lathe([(.0032, .001), (.003, .0021), (.0014, .0026), (0, .0022)], m=c, seg=20)
        for s in sides():
            box(.0004, .006, .0004, (s*.0042, -.0015, .0018), 'darksteel', b=0)
    # raised lettering, ring of stars and a nutrition panel at the back
    for ch, a in zip('COLA', (-33, -11, 11, 33)):
        with at(rot=(0, 0, a*1.05)):
            text(ch, .0155, (0, -.03325, .0835), 'white', t=.0005)
    for k in range(5):
        with at(rot=(0, 0, (k-2)*13)):
            extr(star(5, .0024, .001), .0005, (0, -.0332, .0325), 'gloss#ffd84a', b=0)
    with at(rot=(0, 0, 180)):
        sheet(lambda u, v: (.03322*math.sin((u-.5)*.62), -.03322*math.cos((u-.5)*.62), .02+.022*v), 8, 1, 'white', .0002)
        for i in range(18):
            a = (i-8.5)*.031
            box(.0004+.0005*(i*7 % 3 == 0), .0003, .009, (.0334*math.sin(a), -.0334*math.cos(a), .0225), 'black', (0, 0, math.degrees(a)), b=0)
        for i in range(4):
            sheet(lambda u, v: (.03338*math.sin((u-.5)*.5), -.03338*math.cos((u-.5)*.5), .0338+.0019*i+.0006*v), 6, 1, 'black', .0001)
    dew(lambda z: .0331, .014, .1, 190, .0011, 6)
    for i in range(9):
        a, z, L = i*2.4+.4, .03+.06*(i*.618 % 1), rand(.008, .02)
        tube([(.0331*math.cos(a), .0331*math.sin(a), z+L), (.0331*math.cos(a+.02), .0331*math.sin(a+.02), z+L*.4), (.0332*math.cos(a+.01), .0332*math.sin(a+.01), z)], [.0002, .0005, .0012], 'glass', 6, 3, flat=1.)
    lathe([(.022, 0), (.036, .0002), (.034, .0008), (.024, .0008)], (0, 0, -.0002), 'liquid#dff0f8', 40)


@asset('food', 'juice-carton-orange', DR+'', 'drink breakfast box')
def _():
    w = .0375
    # printed body with green top band and an orange wave
    o = rrect(2*w, 2*w, .003, 3)
    loft([np.c_[o, np.full(len(o), z)] for z in np.linspace(.001, .17, 45)], 'gloss', soft=30)

    def art(V, N, C):
        return mix('#fdfbf4', '#f0e8d8', np.clip(.4*waves(V, 30, 2), 0, .4))
    rework(S.parts[-1], None, art)
    o2 = rrect(2*w+.0005, 2*w+.0005, .0032, 3)
    s_ = np.r_[0, np.cumsum(np.linalg.norm(np.diff(np.vstack([o2, o2[:1]]), axis=0), axis=1))]
    o2 = np.vstack([o2, o2[:1]])
    wave = lambda d: .053+.0065*math.sin(d/s_[-1]*TAU*4+.6)

    def band(lo, hi, m):
        n = 120
        sheet(lambda u, v: (np.interp(u*s_[-1], s_, o2[:, 0]), np.interp(u*s_[-1], s_, o2[:, 1]), lo(u*s_[-1])*(1-v)+hi(u*s_[-1])*v), n, 3, m, 0, soft=30)
    band(lambda d: .0012, wave, 'gloss#f08418')
    band(lambda d: wave(d)+.0022, lambda d: wave(d)+.0052, 'gloss#3f9a3a')
    band(lambda d: wave(d)+.0068, lambda d: wave(d)+.0078, 'gloss#f8b83a')
    band(lambda d: .152, lambda d: .1702, 'gloss#3f9a3a')
    # gable: two sloping panels, tucked triangular ends, crimped seam
    G = 'gloss#3f9a3a'
    z0, z1, d = .17, .2, .0032
    for s in sides():
        V = [(-w+.0005, s*(w-.0005), z0), (w-.0005, s*(w-.0005), z0), (w-.0005, s*.0016, z1), (-w+.0005, s*.0016, z1)]
        emit(np.array(V+[(x, y-s*.0012, z-.001) for x, y, z in V]), [(0, 1, 2), (0, 2, 3), (4, 6, 5), (4, 7, 6), (0, 4, 1), (1, 4, 5), (1, 5, 2), (2, 5, 6), (2, 6, 3), (3, 6, 7), (3, 7, 0), (0, 7, 4)] if s < 0 else [(0, 2, 1), (0, 3, 2), (4, 5, 6), (4, 6, 7), (0, 1, 4), (1, 5, 4), (1, 2, 5), (2, 6, 5), (2, 3, 6), (3, 7, 6), (3, 0, 7), (0, 4, 7)], G, soft=10)
        with at(rot=(0, 0, 0)):
            T = np.array([(s*(w-.0008), -w+.001, z0), (s*(w-.0008), w-.001, z0), (s*(w-.016), 0, z1-.001), (s*(w-.0195), 0, z0)])
            emit(T, [(0, 1, 2), (0, 2, 3), (1, 3, 2), (0, 3, 1)] if s > 0 else [(0, 2, 1), (0, 3, 2), (1, 2, 3), (0, 1, 3)], G, soft=5)
    box(.0745, .0034, .017, (0, 0, .1985), G, b=.0008)
    for i in range(24):
        for s in sides():
            box(.0014, .0006, .009, (-.0345+i*.003, s*.0018, .2035), 'gloss#348430', b=.0002)
    # screw cap with knurled grip on the front slope
    with at(0, -.0205, .1845, (math.degrees(math.atan2(.03, .036)), 0, 0)):
        lathe([(.0165, -.002), (.0165, .0012), (.0125, .002)], m='white', seg=36)
        lathe([(.0132, .002), (.0132, .0045)], m='gloss#f08418', seg=36)
        lathe([(0, .0165), (.0095, .0165), (.0122, .0155), (.0132, .0135), (.0134, .005), (.0128, .0045)][::-1], m='gloss#f08418', seg=40)
        stamp(lambda: box(.0011, .001, .0092, (0, 0, -.0046), 'gloss#f08418', b=.0003), [((.01345*math.cos(a), .01345*math.sin(a), .0095), (0, 0, 1)) for a in np.arange(30)*TAU/30], spin=None)
    # cut orange, leaf and splash in relief on the front
    with at(0, -.0382, .0985):
        wedge(.0245, .0016, '#f08418', '#f8a42a', n=10)
        for s, L in ((-1, .021), (1, .017)):
            with at(-.004+s*.004, -.0006, .0245, (90, 0, 0)):
                leaf(L, .01, (0, 0, 0), 'leaf#4faa3a', (0, 0, 90-s*48), droop=.1, t=.0006, n=6)
        for a, r, k in ((205, .029, .0022), (222, .0315, .0032), (240, .029, .0017), (-20, .03, .0026), (-38, .0325, .0018)):
            ball(k, (r*math.cos(math.radians(a)), 0, r*math.sin(math.radians(a))), 'gloss#f8a42a', s=(1, .35, 1), seg=14, rows=8)
    text('JUICE', .0155, (0, -.0384, .029), 'white', t=.0005)
    text('100', .0065, (-.0085, -.0384, .0155), 'white', t=.0005)
    text('PURE', .0065, (.014, -.0384, .0155), 'white', t=.0005)
    # tumbler of juice with pulp, and half an orange
    with at(.092, -.024, 0):
        lathe([(0, 0), (.0235, 0), (.025, .002), (.031, .094), (.0302, .0955), (.0292, .094), (.0235, .009), (0, .0075)], m='glass', seg=48, soft=60)
        for i in ring(10, 0):
            tube([(.0256, 0, .003), (.0268, 0, .0265), (.0276, 0, .038)], [.0014, .0018, .0004], 'glass', 7, 2)
        lathe([(0, .0085), (.0256, .009), (.0299, .074), (0, .0745)], m='liquid#ff9c10', seg=44)
        for i in range(22):
            a, r = i*2.4, .028*math.sqrt(i/22)
            ball(rand(.0012, .0026), (r*math.cos(a), r*math.sin(a), .0745), 'liquid#fcc860', s=(1, 1, .5), seg=8, rows=5)
    with at(.052, -.062, .024, (62, 0, 18)):
        n1 = len(S.parts)
        lathe([(0, -.0255), (.0085, -.024), (.018, -.018), (.0238, -.009), (.0255, 0), (.0245, .0004), (0, .0004)], m='skin~.16#f0861a', seg=40, sm=3, soft=70)
        rework(S.parts[n1], lambda V, N: .00035*np.sin(V[:, 0]*2600)*np.sin(V[:, 1]*2600)*(V[:, 2] < -.001))
        with at(0, 0, .0008, (90, 0, 0)):
            wedge(.0247, .001, '#f0861a', '#f8a42a', n=10)


@asset('food', 'coconut-drink-beach', DR+' survival-crafting', 'drink tropical fruit')
def _():
    husk = lambda V, N, C: mix('#3f2716', '#a5774a', np.clip(.42+.9*waves(np.c_[V[:, :2]*1., V[:, 2:]*.25], 95, 4)+.35*waves(V, 30, 2), 0, 1))
    lathe([(0, 0), (.03, .001), (.052, .013), (.0675, .035), (.071, .058), (.066, .083), (.0555, .1), (.0525, .101), (.0545, .092), (.057, .075), (.05, .065), (0, .06)], m='fur~.12', seg=72, sm=4, soft=70)
    rework(S.parts[-1], lambda V, N: .0011*waves(np.c_[V[:, :2], V[:, 2:]*.2], 130, 3)*(V[:, 2] < .099), husk)
    # white flesh with an uneven cut edge, and coconut water
    lathe([(.0532, .1008), (.0538, .1032), (.0505, .1044), (.0478, .102), (.0475, .09), (.042, .076), (0, .07)], m='wax#fdfcf6', seg=56, sm=2, soft=70)
    rework(S.parts[-1], lambda V, N: .0007*waves(V, 60, 4)*(V[:, 2] > .1))
    cyl(.0472, .003, (0, 0, .087), 'liquid#eaf4f2', seg=48)
    cubes([(.018, .016, .091), (-.012, .024, .0915), (.026, -.01, .0915)], .017)
    P, F = [], []
    for i in range(210):
        a, z = i*2.4, .008+.09*((i*.618) % 1)
        r = np.interp(z, [0, .013, .035, .058, .083, .1], [.03, .052, .0675, .071, .066, .0555])
        c, s = math.cos(a), math.sin(a)
        L = rand(.006, .015)
        o = np.array([c, s, 0])
        t = np.array([-s, c, 0])*.0005
        p = np.array([r*c, r*s, z])
        k = len(P)
        up = np.array([rand(-.004, .004), rand(-.004, .004), L])
        P += [p-o*.0005-t, p-o*.0005+t, p+o*.0004, p+up+o*rand(.0008, .004)]
        F += [(k, k+1, k+3), (k+1, k+2, k+3), (k+2, k, k+3), (k, k+2, k+1)]
    emit(np.array(P), F, 'fur~.12#b08a5c', soft=40)
    # hibiscus with veined petals and a pistil
    with at(-.044, -.032, .104, (24, -26, 20)):
        for i in ring(5, .002):
            def pet(u, v):
                s = 2*v-1
                k = math.sin(math.pi*(.1+.8*u))**.7
                return .036*u, s*.0155*k, .017*u-.02*u*u*u+.0016*math.sin(s*9+u*5)*u+.004*s*s
            sheet(pet, 10, 8, 'wax', .0007, soft=70)
            rework(S.parts[-1], None, lambda V, N, C: mix(mix('#a8123f', '#f8709a', np.clip(V[:, 0]/.02, 0, 1)), '#ffd0dc', np.clip((V[:, 0]-.022)/.02+.25*np.sin(V[:, 1]*1500), 0, .6)))
        tube([(0, 0, 0), (.003, 0, .015), (.009, 0, .029)], [.0016, .0011, .0009], 'gloss#f8c0a0', 8, 3)
        for i in range(16):
            t = .45+.55*i/16
            ball(.0011, (.009*t*t+.0024*math.cos(i*2.4), .0024*math.sin(i*2.4), .029*t), 'gloss#f8d030', seg=7, rows=5)
    straw([(.008, .006, .075), (.018, .016, .13), (.0225, .0205, .152), (.028, .024, .16), (.045, .033, .17)], '#f07030', .0036)
    wedge(.024, .0052, '#5fa82e', '#c8e860', (.038, -.037, .108), (0, 0, 42), 8, '#f0f6d0')
    # paper umbrella
    with at(-.012, .02, .082, (-16, -12, 0)):
        rod((0, 0, 0), (0, 0, .083), .001, 'pine', seg=8)
        sheet(lambda u, v: (.033*v*math.cos(u*TAU), .033*v*math.sin(u*TAU), .08-.019*v**1.15-.0014*v*(round(u*32) % 2)), 32, 6, 'paper~.12', .0005, soft=20)
        rework(S.parts[-1], None, lambda V, N, C: mix('#30a8c0', '#fff0b0', np.clip(3-np.abs(np.hypot(V[:, 0], V[:, 1])-.021)/.003, 0, 1)))
        for i in ring(8, 0):
            rod((.0013, 0, .056), (.018, 0, .0685), .0005, 'pine', seg=5)
    # sand with shells and a starfish
    lathe([(0, .004), (.045, .005), (.075, .0035), (.098, 0)], (0, 0, -.0035), 'sand', 48, sm=3, flute=(5, .06), soft=70)
    rework(S.parts[-1], lambda V, N: .0013*waves(V, 60, 3)*(V[:, 2] > .0012))
    with at(.066, -.052, .0035, (0, 0, 20)):
        sculpt([((0, 0, 0), (.0145*math.cos(a), .0145*math.sin(a), 0), .0042, .0018) for a in np.arange(5)*TAU/5], .003, 48, 'leather', None, lambda V, N, C: mix('#e8703a', '#fcd8a0', np.clip(waves(V, 900, 3)*1.5, 0, 1)))
    with at(-.074, -.03, .001, (-62, 0, 40)):
        for i in range(9):
            a = math.radians(30+i*15)
            tube([(0, 0, 0), (.0075*math.cos(a), .0035, .0075*math.sin(a)), (.015*math.cos(a), .001, .015*math.sin(a))], [.0008, .0017, .0019], 'ceramic'+('#f8dcc8', '#e8a890')[i % 2], 7, 3)
    t = np.linspace(0, 3.2*TAU, 50)
    with at(.02, -.083, .0065, (90, 0, 25)):
        k = 1-t/t[-1]*.96
        tube(np.c_[.0052*k*np.cos(t), .0052*k*np.sin(t), .017*(1-k)], list(.0038*k), 'ceramic#e8c8a0', 8, 0)


@asset('food', 'coffee-iced-takeaway', DR, 'drink cup cafe to go')
def _():
    lathe([(0, .003), (.024, .0025), (.026, 0), (.0285, .0005), (.0295, .004), (.0405, .1185), (.0425, .12), (.0425, .1225), (.0405, .123), (.0392, .1185), (.0282, .006), (0, .005)], m='glass', seg=56, soft=60)
    # coffee and milk swirling together
    forge.lathe([(0, .0062)]+list(np.linspace((.0299, .0068), (.0394, .104), 34))+[(0, .1045)], m='liquid', seg=60, soft=70)

    def swirl_(V, N, C):
        a = np.arctan2(V[:, 1], V[:, 0])
        n = waves(np.c_[V[:, :2]*1.2, V[:, 2:]*.55], 75, 3)
        k = np.clip((V[:, 2]-.045)/.04+.85*n+.12*np.sin(a*3+V[:, 2]*110), 0, 1)
        return mix('#3a1a0c', '#e0b98a', k)
    rework(S.parts[-1], None, swirl_)
    cubes([(.016*math.cos(i*2.4)*(i > 0), .016*math.sin(i*2.4)*(i > 0), .101+.004*(i % 3)) for i in range(7)], .0178)
    cubes([(.021*math.cos(i*1.3), .021*math.sin(i*1.3), .075+.006*(i % 2)) for i in range(5)], .018, seed=8)
    # dome lid: stacking rim, vents, cross-cut straw hole
    lathe([(.0418, .1195), (.0442, .1205), (.0448, .1245), (.0438, .1275), (.0405, .1285), (.0395, .134), (.0335, .1475), (.0225, .156), (.0125, .1585), (.0095, .1583), (.0095, .1573), (.0125, .1573), (.022, .1548), (.0325, .1465), (.0385, .1335)], m='glass', seg=56, soft=70)
    for i in ring(20, 0):
        box(.0012, .0016, .0035, (.0447, 0, .1222), 'glass', b=.0003)
    straw([(-.003, .0, .02), (.002, .001, .15), (.006, .002, .225)], '#2f7a4a', .0042, 'gloss#2f7a4a')
    # corrugated sleeve with an embossed badge, lettering and a glued seam
    n = 72
    lathe([(.0333, .035), (.0338, .035), (.0386, .0845), (.0381, .0848)], m='paper~.12#b98a58', seg=n)
    for i in range(n):
        a = i*TAU/n
        if abs((i+18) % n) < 9 or abs((i+18) % n-n) < 9:
            continue
        c, s = math.cos(a), math.sin(a)
        tube([(.0338*c, .0338*s, .036), (.0385*c, .0385*s, .0835)], .0008, 'paper~.12#a87a4a', 5, 0)
    with at(0, -.0366, .06, (5.6, 0, 0)):
        extr(circ(.0165, 44), .0012, m='paint#2f6a48', b=.0003)
        extr(circ(.0152, 44), .0016, m='paper~.12#f0e6d0', b=0, holes=[circ(.0144, 44)])
        # bean and steam mark
        for s in sides():
            with at(s*.0036, -.0007, -.003, (0, s*22, 0)):
                extr(np.c_[circ(1, 26)*[.0033, .0054]], .0014, m='paper~.12#f0e6d0', b=.0004)
                tube([(0, -.0009, -.0046), (.0008, -.0009, 0), (0, -.0009, .0046)], .0005, 'paint#2f6a48', 5, 3)
        for k in range(3):
            tube([((k-1)*.0036, -.0008, .005), ((k-1)*.0036+.0011, -.0008, .0068), ((k-1)*.0036-.0008, -.0008, .0086), ((k-1)*.0036, -.0008, .0102)], .0005, 'paper~.12#f0e6d0', 5, 4)
    dew(lambda z: np.interp(z, [.004, .1185], [.0296, .0405]), .006, .033, 46, .001, 3)
    dew(lambda z: np.interp(z, [.004, .1185], [.0296, .0405]), .087, .116, 60, .001, 5)
    # beans and a napkin
    rbox(.07, .055, .0012, .0005, (.045, -.052, -.0002), 'paper~.12#f0e8d8', (0, 0, 14))
    for i, (x, y) in enumerate(((.045, -.05), (.056, -.042), (.05, -.064), (.034, -.06), (.066, -.056))):
        with at(x, y, .0042, (rand(-12, 12), 0, i*70)):
            ball(.0056, m='gloss#4a2614', s=(.72, 1, .58), seg=20, rows=12)
            tube([(0, -.0047, .0018), (.0006, 0, .0032), (0, .0047, .0018)], .0006, 'black', 5, 3)


@asset('food', 'champagne-bucket-ice', DR, 'drink party celebration bottle')
def _():
    c = 'chrome'
    lathe([(0, .004), (.052, .004), (.056, 0), (.066, 0), (.069, .004), (.066, .012), (.0585, .02), (.0585, .026), (.07, .038), (.081, .07), (.0925, .165), (.0945, .185), (.1, .188), (.1035, .193), (.1, .1985), (.0945, .197), (.0915, .188), (.088, .165), (.0765, .072), (.066, .044), (0, .038)], m=c, seg=72, soft=60)
    # engraved bands, beaded rim, lion-ring handles
    for z, r in ((.074, .0818), (.079, .0824), (.16, .0921), (.165, .0927)):
        torus(r, .0011, (0, 0, z), 'gold', seg=64, seg2=6)
    rivets([(.0995*math.cos(a), .0995*math.sin(a), .1985) for a in np.arange(56)*TAU/56], .0025, (0, 0, 1), c)
    for i in ring(18, 0):
        with at(.0877, 0, .12, (0, 7, 0)):
            with at(rot=(0, 0, 90)):
                extr(spline([(0, -.028), (.006, -.01), (.007, .008), (0, .028), (-.007, .008), (-.006, -.01)], 3, True), .002, m='gold' if i % 2 else c, b=.0008)
    for s in sides():
        with at(s*.0925, 0, .15, (0, 0, 90*s)):
            sculpt([((0, -.004, 0), None, (.013, .009, .014), 0), ((0, -.013, -.004), None, (.007, .006, .006), 0)]+[((q*.009, -.004, .011), None, (.004, .004, .004), 0) for q in sides()]+[((.0145*math.cos(a), -.001, .0145*math.sin(a)), None, (.005, .004, .005), 0) for a in np.arange(9)*TAU/9], .003, 46, c)
            for q in sides():
                ball(.0014, (q*.0045, -.013, .003), 'black', seg=8, rows=5)
            t = np.linspace(0, TAU, 34, endpoint=False)
            tube(np.c_[.0215*np.cos(t), -.0165+.003*np.sin(t)*0, -.0275+.0215*np.sin(t)], list(.0032+.0012*np.r_[np.clip(-np.sin(t), 0, 1)]), c, 10, 0, True)
    g = np.random.default_rng(3)
    P = []
    for i in range(30):
        a, k = i*2.4, math.sqrt((i+.5)/30)
        P.append((.074*k*math.cos(a), .074*k*math.sin(a), .185+.016*(1-k)+g.uniform(-.004, .008)))
    cubes(P, .029)
    # bottle: punt, sloping shoulders, foil with pleats, wire muselet, labels
    with at(.012, .012, .06, (4, 14, 20)):
        lathe([(0, .012), (.022, .006), (.036, 0), (.0425, .004), (.044, .012), (.044, .118), (.0425, .138), (.037, .162), (.026, .194), (.0195, .216), (.0165, .24), (0, .241)], m='gem#1f4a2a', seg=52, sm=2, soft=70)
        lathe([(.0272, .1935), (.0205, .2165), (.0172, .24), (.0185, .2505), (.0195, .252), (.0195, .257), (.018, .259), (.0178, .263), (.0215, .272), (.0218, .283), (.016, .29), (0, .2915)], m='gold', seg=48, sm=2, soft=70)
        rework(S.parts[-1], lambda V, N: .00045*np.sin(np.arctan2(V[:, 1], V[:, 0])*24+waves(V, 60, 2)*2))
        for i in ring(4, 0, 45):
            tube([(.0194, 0, .2545), (.0228, 0, .272), (.0205, 0, .287), (.0085, 0, .2925)], .0008, 'steel', 6, 3)
        torus(.0198, .001, (0, 0, .2545), 'steel', seg=36, seg2=6)
        lathe([(.0095, .2915), (.0085, .2935), (0, .2938)], m='gloss#a01828', seg=24)
        lathe([(.0442, .036), (.0446, .0365), (.0446, .1), (.0442, .1005)], m='paper~.12#f4ecd4', seg=52)
        for z in (.0395, .097):
            torus(.0446, .0007, (0, 0, z), 'gold', seg=52, seg2=5)
        for k, ch in enumerate('BRUT'):
            with at(rot=(0, 0, (k-1.5)*17-24)):
                text(ch, .0125, (0, -.0448, .064), 'gold', t=.0006)
        with at(rot=(0, 0, -24)):
            extr(star(8, .0075, .0035), .0008, (0, -.0449, .0865), 'gold', b=.0002)
            tube([(-.016, -.0418, .053), (0, -.0448, .0505), (.016, -.0418, .053)], .0007, 'gold', 5, 4)
        lathe([(.0362, .166), (.0325, .1765)], m='gold', seg=48)
        dew(lambda z: .0441, .101, .13, 46, .0012)
    # two flutes, bubbles rising
    for s in sides():
        with at(.165, s*.045-.06, 0):
            lathe([(0, .0005), (.0305, 0), (.0312, .0012), (.026, .0032), (.006, .0075), (.0032, .014), (.0031, .07), (.0045, .084), (.0115, .098), (.0185, .12), (.0225, .155), (.021, .186), (.0198, .202), (.0192, .2025), (.0189, .202), (.0201, .186), (.0215, .155), (.0175, .1205), (.0105, .1), (0, .0885)], m='glass', seg=44, sm=1, soft=70)
            lathe([(0, .0895), (.0098, .101), (.0168, .121), (.0207, .15), (.0207, .162), (0, .1622)], m='liquid#f0d070', seg=40, sm=2)
            for i in range(26):
                a = i*2.4
                k = (i*.618) % 1
                ball(rand(.0005, .0011), (.006*math.cos(a)*(1+k), .006*math.sin(a)*(1+k), .096+.064*k), 'white', seg=6, rows=4)
            for i in range(18):
                a = i*TAU/18
                ball(.0011, (.0199*math.cos(a), .0199*math.sin(a), .1625), 'white', seg=6, rows=4)
    # folded napkin over the rim
    def nap(u, v):
        q = spline([(.062, .2), (.082, .206), (.1, .2045), (.111, .19), (.1115, .15), (.11, .11)], 4)
        i = u*(len(q)-1)
        r, z = [np.interp(i, range(len(q)), q[:, j]) for j in (0, 1)]
        a = math.radians(-62)+(v-.5)*(.62+.35*u)
        r += .0035*math.sin(v*22)*(.2+u)
        return r*math.cos(a), r*math.sin(a), z-.02*abs(v-.5)*u
    sheet(nap, 26, 26, 'cloth~.2#faf6ee', .0022, soft=70)
