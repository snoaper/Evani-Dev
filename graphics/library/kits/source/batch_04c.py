"""Batch 4: food and tabletop games."""
from batch_04_lib import *  # noqa: F401,F403

BK = FOOD+' tycoon'

# ---- baked goods
CRUST = ('#f0c878', '#d8953e', '#a85c1e', '#6e3510')


def bake(k):
    """Crust colour from pale dough (0) to nearly burnt (1)."""
    k = min(.999, max(0., float(k)))*3
    i = int(k)
    return blend(CRUST[i], CRUST[i+1], k-i)


@asset('food', 'croissant-butter', BK, 'bakery pastry breakfast')
def _():
    # rolled layers: each wrap climbs to a crisp edge and drops onto the next one
    n = 230
    T = np.linspace(-1, 1, n)
    P = [(.086*math.sin(t*1.75), .076*(1-math.cos(t*1.75))-.02, .0335-.0075*abs(t)) for t in T]
    def wrap(t, a):
        q = abs(2*t-1)
        s = 1 if t > .5 else -1
        k = q*4.6+.30*math.sin(a+s*.8)*(1-q*.5)+.5
        return q, k-math.floor(k), math.floor(k)
    def R(t, a):
        q, e, k = wrap(t, a)
        r = (.0355*(1-q**1.75)+.0062)
        lip = max(0, 1-e/.16)
        return r*(.90+.17*(1-e)**.55+.02*lip)*(1+.012*math.sin(a*11+k*4+t*30)+.02*math.sin(a*3+k*2)+.010*abs(math.sin(a*19+k*3+2.2*math.sin(e*5+k)))+.012*bumps((t*22, math.cos(a)*4, math.sin(a)*4), 3, 2, 8))*(1 if math.sin(a) > -.6 else .93)
    def tone(t, a):
        q, e, k = wrap(t, a)
        p = bumps((t*4, math.cos(a), math.sin(a)), 5, 2, 3)
        streak = .10*math.sin(a*17+k*5+3*e)
        return bake(.16+.58*(1-e)**1.1+.22*q**3+.10*max(0, math.sin(a))+.10*p+streak*.7+.16*bumps((t*26, math.cos(a)*5, math.sin(a)*5), 3, 3, 9)-(.26 if math.sin(a) < -.75 else 0)-.22*(e > .82))
    sweep(P, R, 'gloss~.3', tone, 64)
    # laminated flakes lifting along the edges, and crumbs
    g = np.random.default_rng(2)
    for i in range(13):
        t, a = g.uniform(.10, .90), g.uniform(.25, 2.9)
        j = int(t*(n-1))
        d = np.subtract(P[j+1], P[j])
        d /= np.linalg.norm(d)
        x = np.cross(d, (0, 0, 1))
        c = np.array(P[j])+(x*math.cos(a)+np.array([0, 0, 1])*math.sin(a))*R(t, a)*1.0
        with within(frame(c, d, x*math.cos(a)+np.array([0, 0, 1])*math.sin(a))):
            w, l = g.uniform(.002, .005), g.uniform(.004, .009)
            sheet(lambda u, v: ((u-.5)*w*math.sin(.5+2.4*v), (v-.5)*l, .0004+.0014*abs(u-.5)*2+.0006*math.sin(v*6)), 2, 3, 'gloss'+('#d8953e', '#c07a2c', '#e2ab58')[i % 3], .0003)
    for i in range(16):
        a, r = g.uniform(0, TAU), g.uniform(.05, .115)
        with at(r*math.cos(a), r*math.sin(a)*.75+.02, .0008, (g.uniform(-20, 20), g.uniform(-20, 20), g.uniform(0, 360))):
            w = g.uniform(.0016, .0045)
            sheet(lambda u, v: ((u-.5)*w*2, (v-.5)*w, .0006*math.sin(u*5+v*3)), 2, 2, 'gloss'+('#c07a2c', '#e2ab58')[i % 2], .0004)


@asset('food', 'donut-pink-sprinkles', BK+' match-3', 'bakery dessert sweet')
def _():
    g = np.random.default_rng(4)
    ph = g.uniform(0, TAU, 6)
    wob = lambda a: .0012*math.sin(2*a+ph[0])+.0009*math.sin(3*a+ph[1])
    def dough(u, v, o=0.):
        a, b = u*TAU, v*TAU
        c = np.array([math.cos(a), math.sin(a), 0])
        p = c*(.0365+wob(a))
        r = .0202+.0005*math.sin(5*a+ph[2])+o
        q = p+c*r*1.05*math.cos(b)
        q[2] = .0195+r*.96*math.sin(b)
        return q+.00035*bumps(q, 700, 2, 1)
    def crumb(u, v):
        b = v*TAU
        belt = math.exp(-((math.sin(b)+.05)/.20)**2)
        return bake(.62-.52*belt+.10*bumps((math.cos(u*TAU), math.sin(u*TAU), math.sin(b)), 7, 3, 2))
    toned(dough, 110, 48, 'food~.35', crumb, loop=True)
    # poured icing: thick rounded lip that sags in drips
    out = lambda a: .20+.20*math.sin(5*a+ph[3])+.13*math.sin(8*a+ph[4])+.10*math.sin(13*a+ph[5])
    inn = lambda a: math.pi-.15-.12*math.sin(4*a+ph[1])
    def ice(u, v):
        a = u*TAU
        b0, b1 = out(a), inn(a)
        k = 2*v-1
        lift = .0026*(1-abs(k)**7)**.5+.0009*math.exp(-((abs(k)-.86)/.09)**2)
        b = b0+(b1-b0)*v
        return dough(u, b/TAU, lift-.0006)
    toned(ice, 170, 26, 'gloss~.2', lambda u, v: blend('#f47fae', '#fba6c6', .5+.5*bumps((math.cos(u*TAU), math.sin(u*TAU), v), 4, 2, 5)), loop=True, vs=.5-.5*np.cos(np.linspace(0, math.pi, 27)))
    c = ('#f4e04a', '#4ab0e0', '#fbf6f0', '#7ad05a', '#e0503a', '#9a6ad8')
    for i in range(78):
        for _ in range(9):
            u, v = g.uniform(0, 1), g.uniform(.12, .86)
            b = out(u*TAU)+(inn(u*TAU)-out(u*TAU))*v
            if .25 < b < 2.75:
                break
        p = np.array(ice(u, v))
        du, dv = np.subtract(ice(u+.01, v), p), np.subtract(ice(u, v+.01), p)
        w = g.uniform(0, TAU)
        n = np.cross(du, dv)
        n /= np.linalg.norm(n)
        d = du/np.linalg.norm(du)*math.cos(w)+dv/np.linalg.norm(dv)*math.sin(w)+n*g.uniform(-.12, .12)
        pill(p+n*.0006, d, .0062, .00095, 'gloss'+c[i % 6])


@asset('food', 'cupcake-cherry', BK+' match-3', 'bakery dessert frosting')
def _():
    # pleated paper case with a printed band
    N = 40
    def case(u, v, o=0.):
        a = u*TAU
        f = 2*abs((u*N) % 1-.5)
        r = .0245+(.0365-.0245)*v+(.0017*f)*(.35+.65*v)+o
        return r*math.cos(a), r*math.sin(a), .0385*v
    us = np.arange(N*2)/(N*2)
    for v0, v1, c in ((0, .30, '#c23f58'), (.30, .42, '#f6e6d8'), (.42, .86, '#c23f58'), (.86, 1., '#f6e6d8')):
        toned(lambda u, v: case(u, v0+(v1-v0)*v), 0, 0, 'paper~.3', lambda u, v: blend(c, '#7a1c30' if c != '#f6e6d8' else '#c8a890', .55*(1-2*abs((u*N) % 1-.5))), loop=True, us=us, vs=[0, 1], soft=20)
    toned(lambda u, v: case(u, 1-.25*v, -.0008), 0, 0, 'paper~.3', lambda u, v: lin('#e8cdb8'), loop=True, us=us, vs=[0, 1], soft=20)
    cyl(.0245, .0006, m='paper~.3#c23f58', seg=40)
    # muffin top rising over the rim
    def top(u, v):
        a = u*TAU
        q = v*math.pi*.62
        r = .0392*math.sin(q)**.8 if q < math.pi/2 else .0392*(1-.10*(q-math.pi/2)/(.12*math.pi))
        p = np.array([r*math.cos(a), r*math.sin(a), .0385+.0095*math.cos(q)])
        return p*(1+.018*bumps(p, 260, 3, 6))
    toned(top, 52, 14, 'food~.35', lambda u, v: bake(.52-.22*(v > .8)+.16*bumps((math.cos(u*TAU), math.sin(u*TAU), v*2), 5, 3, 7)), loop=True, flip=True)
    # piped star-nozzle swirl: six ridges twisting up the coil
    turns = 3.55
    t = np.linspace(0, 1, 132)
    path = [(max(.0004, .0262*(1-q)**.80)*math.cos(q*TAU*turns), max(.0004, .0262*(1-q)**.80)*math.sin(q*TAU*turns), .0515+.0445*q**.92) for q in t]
    rad = lambda q, a: (.0128*(1-q)**.55+.0024)*(1+.17*math.cos(6*a+q*22))*(min(1, .25+q*14))
    sweep(path, rad, 'gloss~.25', lambda q, a: blend('#e8a9bd', '#fdeef1', .5+.62*math.cos(6*a+q*22)), 24)
    # cherry in a dimple, with a stem
    def cherry(u, v):
        a, b = u*TAU, v*math.pi
        r = .0098*(1-.20*math.exp(-(b/.42)**2))*(1-.05*math.exp(-((a-1)/.25)**2)*math.sin(b))
        return r*math.sin(b)*math.cos(a), r*math.sin(b)*math.sin(a), .1035+r*math.cos(b)
    toned(cherry, 32, 18, 'gloss~.3', lambda u, v: blend('#7a0c18', '#d01c2c', .55+.45*math.sin(v*math.pi)*math.cos(u*TAU+2)), loop=True, flip=True)
    tube([(0, 0, .1105), (.0012, 0, .1175), (.0055, .001, .127), (.0150, .002, .1335)], [.0010, .0007, .0007, .0013], 'gloss#6a7a2a', 9, 5)
    g = np.random.default_rng(6)
    for i in range(46):
        q, a = g.uniform(.03, .80), g.uniform(0, TAU)
        j = int(q*131)
        c = np.array(path[j])
        o = np.array([c[0], c[1], 0])
        o = o/np.linalg.norm(o)
        n = o*math.cos(a % 1.2)+np.array([0, 0, 1])*math.sin(a % 1.2)
        p = c+n*(.0128*(1-q)**.55+.0024)*1.08
        if i % 3:
            pill(p, np.cross(n, g.normal(size=3)), .0046, .00075, 'gloss'+('#4ab0e0', '#f4e04a', '#7ad05a', '#e0503a')[i % 4])
        else:
            ball(.0013, p, 'gold', seg=10, rows=6)


@asset('food', 'pie-apple-lattice', BK, 'bakery dessert baked')
def _():
    g = np.random.default_rng(8)
    # spun tin with a rolled rim
    lathe([(0, 0), (.090, 0), (.0925, .0012), (.1245, .0365), (.134, .0385), (.1365, .0400), (.1355, .0418), (.1330, .0412), (.1225, .0385), (.0905, .0030), (0, .0022)], m='silver#b9bec4', seg=64, soft=50)
    # glossy filling with apple slices showing between the strips
    def fill(u, v):
        x, y = .114*v*math.cos(u*TAU), .114*v*math.sin(u*TAU)
        return x, y, .0385+.0055*(1-v*v)+.0011*bumps((x, y, 0), 110, 3, 2)
    toned(fill, 44, 14, 'gloss~.3', lambda u, v: blend('#7a3a10', '#d08a30', .5+.55*bumps((v*math.cos(u*TAU), v*math.sin(u*TAU), 0), 9, 3, 3)), loop=True)
    for i in range(26):
        a, r = g.uniform(0, TAU), .100*math.sqrt(g.uniform(0, 1))
        with at(r*math.cos(a), r*math.sin(a), .0405+.0050*(1-(r/.114)**2), (g.uniform(-14, 14), g.uniform(-14, 14), g.uniform(0, 360))):
            A_ = np.linspace(.2, math.pi-.2, 8)
            G = [(k*math.cos(t), k*math.sin(t)-.012, z) for k, z in ((.011, .0016), (.0205, .0036), (.0215, .0004)) for t in A_]
            emit(np.array(G), [f for j in range(2) for k in range(7) for f in ((j*8+k, (j+1)*8+k, (j+1)*8+k+1), (j*8+k, (j+1)*8+k+1, j*8+k+1))], 'gloss#e2b25a', soft=60)
    # woven lattice: strips dip under and over, browned on the crests
    X = np.arange(-3, 4)*.0315
    def strip(x, k, way):
        l = math.sqrt(max(1e-4, .1165**2-x*x))
        nv = 40
        def f(u, v):
            y = -l+2*l*v
            s = 1 if way else -1
            up = s*math.cos(math.pi*(y/.0315+k))
            z = .0470+.0050*(1-(x*x+y*y)/.0136)+.0028*up
            z -= .006*max(0, abs(2*v-1)-.90)/.10
            w = .0205
            e = 2*u-1
            z += .0019*(1-abs(e)**5)
            p = (x+w*e/2, y)
            z += .0004*bumps((p[0], p[1], 0), 420, 2, 5)
            return (p[0], p[1], z) if way else (p[1], p[0], z)
        def tone(u, v):
            y = -l+2*l*v
            s = 1 if way else -1
            up = s*math.cos(math.pi*(y/.0315+k))
            return bake(.30+.26*up+.10*abs(2*u-1)+.18*bumps((x*30, y*30, 0), 1.7, 3, 9))
        toned(f, 0, nv, 'food~.35', tone, us=[0, .06, .28, .5, .72, .94, 1], flip=not way)
        # strip sides
        for e in (0, 1):
            toned(lambda u, v: np.add(f(e, v), (0, 0, -.0032*u)), 1, nv, 'food~.35', lambda u, v: bake(.18), flip=way ^ (e == 0))
    for i, x in enumerate(X):
        for way in (True, False):
            strip(x, i, way)
    # hand-crimped rim
    def rim(t, a):
        return .0098*(1+.05*math.sin(3*a))
    M = 200
    P = []
    for i in range(M):
        a = i*TAU/M
        w = math.sin(a*28)
        P.append(((.1215+.0038*w)*math.cos(a), (.1215+.0038*w)*math.sin(a), .0465+.0032*w))
    sweep(P, rim, 'food~.35', lambda t, a: bake(.40+.22*math.sin(t*TAU*28)*max(0, math.sin(a))+.16*bumps((math.cos(t*TAU)*3, math.sin(t*TAU)*3, math.sin(a)), 2.4, 3, 4)-.2*(math.sin(a) < -.4)), 12, closed=True)
    # sugar and three pastry leaves
    for i in range(60):
        a, r = g.uniform(0, TAU), .118*math.sqrt(g.uniform(0, 1))
        x, y = r*math.cos(a), r*math.sin(a)
        if min(abs(X-x).min(), abs(X-y).min()) < .007:
            box(.0014, .0014, .0014, (x, y, .0545+.0045*(1-(r/.117)**2)), 'gloss#fbf4e0', (g.uniform(0, 60), g.uniform(0, 60), g.uniform(0, 90)), b=0)
    for i in range(3):
        with at(0, 0, .0560, (0, 0, 120*i+20)):
            def leaf(u, v):
                e = 2*u-1
                w = .0115*math.sin(math.pi*min(1, v*.96+.02))**.8
                return e*w, .004+.034*v, .0045*(1-e*e)-.0012*math.exp(-(e/.12)**2)+.0025*math.sin(v*3)-.0006*math.cos(v*50+abs(e)*5)*(1-abs(e))
            toned(leaf, 10, 18, 'food~.35', lambda u, v: bake(.36+.25*abs(2*u-1)**2+.15*v))
    ball(.0052, (0, 0, .0610), 'food~.35#c8842f', seg=16)


@asset('food', 'pretzel-salted', BK, 'bakery snack')
def _():
    g = np.random.default_rng(10)
    q = [(-.034, -.050, .0125), (-.014, -.012, .0215), (.029, .034, .0150), (.0625, .031, .0125), (.0680, -.010, .0125), (.037, -.047, .0140), (0, -.0610, .0150), (-.037, -.047, .0140), (-.0680, -.010, .0125), (-.0625, .031, .0125), (-.029, .034, .0150), (.014, -.012, .0290), (.034, -.050, .0165)]
    P = spline(q, 18)
    n = len(P)
    env = lambda t: float(np.interp(t, [0, .04, .12, .3, .5, .7, .88, .96, 1], [.0045, .0085, .0092, .0112, .0148, .0112, .0092, .0085, .0045]))
    crack = lambda t, a: math.exp(-((a-1.75-.20*math.sin(t*60))/.30)**2)*max(0, 1-((t-.5)/.115)**2)**.5
    R = lambda t, a: env(t)*(1+.022*math.sin(9*t*TAU+2*a)+.020*bumps((t*60, math.cos(a)*2.4, math.sin(a)*2.4), 3, 3, 11)-.10*crack(t, a)+.10*math.exp(-((a-1.75-.20*math.sin(t*60))/.52)**2)*max(0, 1-((t-.5)/.125)**2)**.5)
    def tone(t, a):
        c = bake(.66+.17*bumps((t*14, math.cos(a), math.sin(a)), 3, 3, 4)+.10*bumps((t*80, math.cos(a)*3, math.sin(a)*3), 3, 2, 12)-.18*(math.sin(a) < -.7)+.08*math.sin(a))
        k = crack(t, a)
        return blend(c, '#f6dfae', min(1, k*1.5)*(.86+.14*math.sin(t*900+a*5)))
    sweep(P, R, 'gloss~.3', tone, 34)
    for i in range(74):
        j = int(g.uniform(12, n-14))
        t = j/(n-1)
        if .39 < t < .61 and g.uniform() < .55:
            continue
        d = P[j+1]-P[j]
        d /= np.linalg.norm(d)
        x = np.cross(d, (0, 0, 1))
        a = g.uniform(.45, 2.7)
        p = P[j]+(x*math.cos(a)+np.array([0, 0, 1])*math.sin(a))*(env(t)+.0008)
        s = g.uniform(.0018, .0032)
        with at(*p, rot=tuple(g.uniform(0, 90, 3))):
            box(s, s*g.uniform(.7, 1), s*.8, m='gloss#f7f6f2', c=True, b=s*.14)


@asset('food', 'baguette-basket', BK, 'bakery bread french')
def _():
    rich(1.0)
    g = np.random.default_rng(12)
    # woven basket: stakes with wands passing in and out, plaited rim
    r_ = lambda z: .128+.034*(z/.235)+.008*math.sin(z/.235*math.pi)
    ns = 22
    for i in range(ns):
        a = i*TAU/ns
        tube([(r_(z)*math.cos(a), r_(z)*math.sin(a), z) for z in np.linspace(.002, .238, 6)], .0042, 'straw~.3#8a5a2a', 6, 0)
    rows = 14
    for j in range(rows):
        z = .011+.0162*j
        M = ns*4
        tube([((r_(z)+.0062*math.cos(i*TAU/M*ns/2+math.pi*(j % 2)))*math.cos(i*TAU/M), (r_(z)+.0062*math.cos(i*TAU/M*ns/2+math.pi*(j % 2)))*math.sin(i*TAU/M), z) for i in range(M)], .0080, 'straw~.3'+('#b07c40', '#a8743a', '#b88648')[j % 3], 5, 0, True)
    for k in range(3):
        M = 96
        tube([((r_(.235)+.0062*math.cos(i*TAU/M*16+k*TAU/3))*math.cos(i*TAU/M), (r_(.235)+.0062*math.cos(i*TAU/M*16+k*TAU/3))*math.sin(i*TAU/M), .233+.0062*math.sin(i*TAU/M*16+k*TAU/3)) for i in range(M)], .0052, 'straw~.3#8a5a2a', 6, 0, True)
    cyl(.126, .010, (0, 0, 0), 'straw~.3#8a5a2a', seg=36)
    # gingham liner folded over the rim
    def liner(u, v):
        a = u*TAU
        w = .0045*math.sin(a*9)+.003*math.sin(a*14+1)
        if v < .7:
            k = v/.7
            return (r_(.24)-.012+w*k)*math.cos(a), (r_(.24)-.012+w*k)*math.sin(a), .15+.100*k
        k = (v-.7)/.3
        q = k*(1+.35*math.sin(a*4+.5))
        r = r_(.24)-.012+w+.026*math.sin(min(1, k*1.6)*math.pi/2)+.004*k
        return r*math.cos(a), r*math.sin(a), .250+.006*math.sin(math.pi*min(1, k*1.6))-.050*max(0, q-.25)
    chk = lambda u, v: blend('#f4eee2', '#b8303a', (.5 if int(u*48) % 2 else 0)+(.5 if int(v*10) % 2 else 0))
    toned(liner, 96, 20, 'cloth~.5', chk, loop=True)
    toned(liner, 96, 20, 'cloth~.5', chk, loop=True, flip=True)
    # scored loaves with raised ears and floury cuts
    def loaf(L, r, sd):
        n = 58
        def cut(t, a):
            m_ = 0.
            for k, c in enumerate(np.linspace(.17, .86, 6)):
                x = (t-c)*L
                y = (a-1.57)*r
                u_, v_ = x*.90+y*.44, -x*.44+y*.90
                m_ = max(m_, max(0, 1-(u_/.040)**2-(v_/.0105)**2))
            return m_
        env_ = lambda t: r*max(0, 1-abs(2*t-1)**4.2)**.55+.0015
        R = lambda t, a: env_(t)*(1+.10*(cut(t, a) > 0)*(cut(t, a)**.4)-.0+.014*math.sin(a*3+sd)+.012*math.sin(t*40+sd))
        def tone(t, a):
            c = cut(t, a)
            b = bake(.42+.20*bumps((t*9, math.cos(a), math.sin(a)), 2.6, 3, sd)+.25*abs(2*t-1)**6-.2*(math.sin(a) < -.5))
            return blend(b, '#f8e8c0', min(1, c*2.2)) if c > .05 else b*(1-.35*(c > 0))
        sweep([(.006*math.sin(t*3), 0, L*t) for t in np.linspace(0, 1, n)], R, 'food~.45', tone, 26, up=(0, -1, 0))
    for i, (x, y, rx, ry, rz, L) in enumerate(((0, .012, 3, -2, 10, .52), (-.066, -.030, 7, -9, -35, .48), (.064, -.034, 8, 10, 30, .50), (-.058, .060, -9, -8, -150, .47), (.060, .058, -10, 9, 160, .49))):
        with at(x, y, .035, (rx, ry, 0)):
            with at(rot=(0, 0, rz)):
                loaf(L, .033-.001*(i % 3), i)


@asset('food', 'cinnamon-roll-iced', BK, 'bakery pastry sweet')
def _():
    g = np.random.default_rng(14)
    # one strip of dough wound three times, puffed up between the cinnamon seams
    turns, r0, r1 = 3.2, .006, .0530
    n = 300
    W = (r1-r0)/turns
    def f(u, v):
        t = v
        a = t*TAU*turns
        r = r0+(r1-r0)*t
        e = 2*u-1
        prof = max(0, 1-abs(e)**2.6)**.5
        k = 1-.18*t-.10*(1-min(1, t*9))
        z = .0375*k*(.72+.28*prof)+.004*math.sin(a*.5)*(1-t)+.0004*bumps((r*math.cos(a), r*math.sin(a), e*.01), 500, 2, 3)
        rr = r+e*W*.5*(1-.04)
        return rr*math.cos(a), rr*math.sin(a), z
    dough = lambda u, v: blend(bake(.30+.16*bumps((v*26, u, 0), 1.5, 3, 5)+.14*v), '#5a2a10', max(0, abs(2*u-1)-.74)/.26)
    toned(f, 0, n, 'food~.35', dough, us=[0, .05, .14, .28, .5, .72, .86, .95, 1], flip=False)
    cyl(.046, .020, (0, 0, .0115), 'food~.35#4a220e', seg=40, b=.002)
    # outer wall and base
    def wall(u, v):
        t = 1-(1-u)/turns
        a = t*TAU*turns
        r = (r0+(r1-r0)*t)+W*.48
        z = f(1, t)[2]
        return (r+.0022*math.sin(math.pi*v))*math.cos(a), (r+.0022*math.sin(math.pi*v))*math.sin(a), z*(1-v)+.0004
    toned(wall, 84, 8, 'food~.35', lambda u, v: bake(.42-.20*math.sin(math.pi*v)+.12*bumps((u*20, v*2, 0), 1.6, 3, 6)), flip=True)
    e0, e1 = np.array(wall(1, 0)), np.array(wall(1, 1))
    sculpt([cone(e0+[-.004, -.001, -.004], e1+[-.004, -.001, .005], .0050, .0060, '#c07a34')], .003, .0016, 'food~.35', tol=.0002)
    # thick icing poured across the top, running down the side
    pr = []
    # icing drizzled to and fro, pooling a little at each turn, so the swirl shows between the passes
    Z = []
    for i in range(9):
        y = -.036+.009*i
        w = math.sqrt(max(1e-6, .044**2-y*y))
        Z += [(sg*w*k, y+.0045*k*(1 if i % 2 else 1), .0372-.003*(w*abs(k)/.05)) for sg, k in (((1, -1), (1, 0), (1, 1)) if i % 2 else ((1, 1), (1, 0), (1, -1)))]
    Z = spline(Z, 4)
    for i, (p, q) in enumerate(zip(Z, Z[1:])):
        k = .0026+.0007*math.sin(i*.9)+.0004*math.sin(i*2.3)
        pr.append(cone(p, q, k, k))
    for a, l in ((.4, .020), (1.25, .030), (2.2, .014), (3.1, .025), (4.0, .031), (4.9, .018), (5.7, .027)):
        c = np.array([math.cos(a), math.sin(a), 0])
        rw = np.linalg.norm(wall((a/TAU-.2) % 1, .5)[:2])
        q = [c*.030+[0, 0, .0372], c*(rw-.008)+[0, 0, .0338], c*(rw-.0005)+[0, 0, .0285], c*(rw+.0010)+[0, 0, .0335-l]]
        for p0, p1, k0, k1 in zip(q, q[1:], (.0026, .0032, .0028), (.0032, .0028, .0036)):
            pr.append(cone(p0, p1, k0, k1))
    sculpt(pr, .004, .0013, 'gloss~.3', disp=lambda P: .0003*waves(P.reshape(-1, 3), 260, 4).reshape(P.shape[:-1]), tol=.00008, base='#f8efe0')
    for i in range(26):
        a, r = g.uniform(0, TAU), g.uniform(0, .044)
        ball(g.uniform(.0006, .0011), (r*math.cos(a), r*math.sin(a), .0410-.003*(r/.05)), 'gloss#8a4a1c', s=(1, 1, .6), seg=6, rows=4)


@asset('food', 'macarons-stack', BK+' match-3', 'french dessert colourful')
def _():
    rich(1.0)
    def shell(c, up, sd):
        # smooth dome over a ruffled foot
        def f(u, v):
            a = u*TAU
            if v < .62:
                q = v/.62
                r, z = .0238*math.sin(q*math.pi/2)**.92, .0125-.0085*(1-math.cos(q*math.pi/2))
            else:
                q = (v-.62)/.38
                r = .0238+.0010*math.sin(q*math.pi)+(.0007*math.sin(a*19+sd)+.0006*math.sin(a*27+2*sd))*math.sin(q*math.pi)
                z = .0040*(1-q)
            return r*math.cos(a), r*math.sin(a), (z if up else -z)
        def tone(u, v):
            k = .06*bumps((math.cos(u*TAU), math.sin(u*TAU), v), 9, 3, sd)
            base = blend(c, '#ffffff', .10+k) if v < .62 else blend(c, '#fff4e0', .34)
            return base*(1-.18*max(0, (v-.9)/.1))
        toned(f, 88, 20, 'gloss~.2', tone, loop=True, flip=up)
        g = np.random.default_rng(sd)
        for i in range(9):
            a, r = g.uniform(0, TAU), .018*math.sqrt(g.uniform(0, 1))
            z = .0125-.0085*(1-math.sqrt(max(0, 1-(r/.0238)**2.1)))
            ball(.0005, (r*math.cos(a), r*math.sin(a), z if up else -z), 'gloss'+c, seg=5, rows=3)
    def macaron(c, cream, sd):
        with at(0, 0, .0125):
            shell(c, False, sd)
        with at(0, 0, .0205):
            shell(c, True, sd+7)
        def fill(u, v):
            a = u*TAU
            r = .0218+.0014*math.sin(math.pi*v)+.0005*math.sin(a*9+sd)
            return r*math.cos(a), r*math.sin(a), .0118+.0095*v
        toned(fill, 44, 6, 'gloss~.3', lambda u, v: lin(cream), loop=True)
    L = ((-.0265, 0, 0, (0, 0, 0), '#ee92aa', '#fbe4e0'), (.0265, .002, 0, (0, 0, 0), '#9ad092', '#f6f2dc'), (0, .0475, 0, (0, 0, 0), '#f0cf66', '#fdf4e2'), (0, .0165, .0335, (3, -2, 0), '#ab92d6', '#e8dcf4'), (.004, .012, .0675, (-4, 5, 0), '#8a5232', '#4a2616'))
    for i, (x, y, z, r, c, cr) in enumerate(L):
        with at(x, y, z, r):
            macaron(c, cr, i+1)
    # one leaning on the stack, one broken half and crumbs
    with at(.036, -.0465, .0245, (62, 0, 20)):
        with at(0, 0, -.0165):
            macaron('#7fc6d0', '#fbf4e4', 9)
    g = np.random.default_rng(3)
    for i in range(7):
        a, r = g.uniform(3.4, 5.6), g.uniform(.045, .085)
        ball(g.uniform(.0008, .0018), (r*math.cos(a), r*math.sin(a), .0010), 'gloss'+('#ee92aa', '#7fc6d0', '#f0cf66')[i % 3], s=(1, .8, .7), seg=6, rows=4)


@asset('food', 'gingerbread-man', BK+' virtual-pet', 'cookie christmas')
def _():
    p = spline(mirror2([(0, .006), (.010, -.003), (.030, -.004), (.0365, .010), (.0265, .034), (.0265, .048), (.050, .0465), (.0635, .061), (.050, .0775), (.0230, .0765), (.0165, .0815), (.0300, .096), (.0265, .124), (0, .1365)])[:-1], 5, True)
    ic = 'gloss#fbf6ec'
    with at(0, 0, .003, (-14, 0, 0)):
        # soft pillowy cookie with darker baked edges
        P = p if area2(p) > 0 else p[::-1]
        N = len(P)
        rings = [(.0014, -.0058, .85), (0., -.0035, 1.), (0., .0018, .95), (.0008, .0046, .80), (.0026, .0064, .52), (.0056, .0073, .30), (.0100, .0077, .22)]
        V, T = [], []
        for d, y, k in rings:
            q = inset(P, d) if d else P
            for j, (x, z) in enumerate(q):
                V.append((x, -y-.0003*bumps((x, y, z), 420, 2, 3)*(y > .004), z))
                T.append(blend('#cc8848', '#7a3c14', k*.72+.10*bumps((x*60, z*60, y), 1.6, 3, 4)))
        F = [f for i in range(len(rings)-1) for j in range(N) for f in ((i*N+j, i*N+(j+1) % N, (i+1)*N+(j+1) % N), (i*N+j, (i+1)*N+(j+1) % N, (i+1)*N+j))]
        import mapbox_earcut as ear
        for i, rev in ((len(rings)-1, 0), (0, 1)):
            q = np.array(V[i*N:(i+1)*N])[:, [0, 2]]
            t = ear.triangulate_float64(q, np.array([N], dtype=np.uint32)).reshape(-1, 3).astype(int)
            a_, b_, c_ = q[t].transpose(1, 0, 2)
            s = np.sign((b_[:, 0]-a_[:, 0])*(c_[:, 1]-a_[:, 1])-(b_[:, 1]-a_[:, 1])*(c_[:, 0]-a_[:, 0]))
            t = np.array([x if (k > 0) != bool(rev) else x[::-1] for x, k in zip(t, s)])
            F += [tuple(x+i*N) for x in t]
        emit(np.array(V), np.array(F), 'food~.35#ffffff', soft=60, tint=np.clip(np.array(T), 0, 1))
        y = -.0080
        def pipe_(q, r=.0013, sm=5, closed=False):
            tube([(a, y, b) for a, b in q], r, ic, 9, sm, closed)
        # icing: scalloped cuffs, squiggles, face, bow tie, gumdrop buttons
        for s in sides():
            pipe_([(s*(.0475+.0028*(i % 2)), .0500+.0050*i) for i in range(6)])
            pipe_([(s*(.0520+.0028*(i % 2)), .0495+.0055*i) for i in range(6)])
            pipe_([(s*(.0085+.0045*i), .0165+.0028*(i % 2)) for i in range(6)])
            pipe_([(s*(.0090+.0045*i), .0110+.0028*(i % 2)) for i in range(6)])
            lathe([(.0036, 0), (.0034, .0010), (.0020, .0020), (0, .0024)], (s*.0092, y+.0008, .1160), 'gloss#1c1412', 20, (90, 0, 0))
            ball(.0008, (s*.0092-.0010, y-.0014, .1172), 'gloss#fbf6ec', seg=8, rows=5)
            ball(.0044, (s*.0165, y+.0012, .1070), 'gloss#e8788a', s=(1, .28, .8), seg=14, rows=7)
            loft([[(s*x_, y+.0004-d, z_) for x_, z_, d in ((x, .0835-h, 0), (x, .0835, .0024*(h > .003)+.0010), (x, .0835+h, 0))] for x, h in ((.0012, .0018), (.0070, .0050), (.0118, .0062), (.0132, .0050))], 'gloss#c8303a', caps=False)
        pipe_([(.0125*math.cos(t), .1095+.0100*math.sin(t)) for t in np.linspace(math.pi+.35, TAU-.35, 9)], .0012, 0)
        ball(.0030, (0, y, .0835), 'gloss#a82430', s=(1, .8, 1), seg=14, rows=8)
        for i, c_ in enumerate(('#d8302a', '#3fa84a', '#d8302a')):
            with at(0, y+.0014, .0390+i*.0135, (90, 0, 0)):
                lathe([(.0048, 0), (.0047, .0016), (.0036, .0040), (.0018, .0052), (0, .0055)], m='gloss'+c_, seg=22)
                for k in range(16):
                    a, h = k*2.4, .0008+.0045*((k*.618) % 1)
                    r = float(np.interp(h, [0, .0016, .0040, .0052], [.0048, .0047, .0036, .0018]))
                    box(.0006, .0006, .0006, (r*math.cos(a), r*math.sin(a), h), 'gloss#ffffff', (k*31, k*47, 0), b=0)
        for i in range(9):
            t = np.linspace(.35, math.pi-.35, 9)[i]
            ball(.0017, (.0215*math.cos(t), y+.0010, .1125+.0170*math.sin(t)), ic, s=(1, .7, 1), seg=9, rows=6)


@asset('food', 'waffles-syrup-plate', BK, 'breakfast dessert plate')
def _():
    rich(1.0)
    g = np.random.default_rng(16)
    lathe([(0, .0020), (.052, .0020), (.056, 0), (.060, .0004), (.066, .0040), (.100, .0085), (.1290, .0190), (.1310, .0205), (.1300, .0222), (.1270, .0218), (.0990, .0118), (.0720, .0082), (.0660, .0066), (0, .0062)], m='ceramic~.4#eef0ec', seg=72, soft=60)
    for r, z in ((.1255, .0214), (.1215, .0200)):
        torus(r, .0006, (0, 0, z), 'gloss#2a5a9a', seg=72, seg2=4)
    # crisp waffles: raised grid with tapered pockets
    p = .0205
    def waffle(sd):
        R = .0830
        cyl(R-.003, .0075, (0, 0, .0035), 'food~.35#c98a38', seg=48)
        def outer(u, v):
            a = u*TAU
            q = v*math.pi
            r = R+.0032*math.sin(q)+.0008*math.sin(a*7+sd)
            return r*math.cos(a), r*math.sin(a), .0145*(.5-.5*math.cos(q))
        toned(outer, 72, 8, 'food~.35', lambda u, v: bake(.46+.20*bumps((math.cos(u*TAU)*2, math.sin(u*TAU)*2, v), 2.5, 3, sd)-.12*math.sin(math.pi*v)), loop=True)
        for face in (0, 1):
            for way in (0, 1):
                for i in range(-4, 5):
                    x = i*p*.96
                    l = math.sqrt(max(0, R*R-x*x))
                    if l < .015:
                        continue
                    nv = max(4, int(l/.0055))
                    def f(u, v, x=x, l=l):
                        e = (-.0050, -.0026, .0026, .0050)[int(round(u*3))]
                        zz = (.0098, .0150, .0150, .0098)[int(round(u*3))]+(.0001 if way else 0)
                        y = -l+2*l*v
                        zz += .0003*bumps((x, y, 0), 300, 2, sd)
                        zz = zz if not face else .0145-zz
                        return (x+e, y, zz) if way else (y, x+e, zz)
                    def tone(u, v, x=x, l=l):
                        y = -l+2*l*v
                        return bake((.50 if 0 < round(u*3) < 3 else .22)+.22*bumps((x*40, y*40, sd), 1.4, 3, sd))
                    toned(f, 3, nv, 'food~.35', tone, flip=bool(way ^ face ^ 1), soft=40)
    for k in range(3):
        with at(g.uniform(-.005, .005), g.uniform(-.005, .005), .0075+k*.0165, (0, 0, k*23)):
            waffle(k+1)
    top = .0075+2*.0165+.0150
    # syrup pooling in the pockets and running over
    pr = [ell((0, 0, top-.0002), (.040, .037, .0030)), ell((-.022, .016, top), (.024, .020, .0028)), ell((.026, -.014, top), (.024, .019, .0028)), ell((.010, .028, top), (.018, .016, .0026))]
    for a, l in ((20, .040), (75, .022), (140, .046), (200, .026), (250, .043), (318, .030)):
        c = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
        q = [c*.034+[0, 0, top+.0003], c*.070+[0, 0, top+.0006], c*.0862+[0, 0, top-.0030], c*.0878+[0, 0, top-.0110], c*.0885+[0, 0, top-l]]
        for a0, a1, r0, r1 in zip(q, q[1:], (.0060, .0050, .0046, .0040), (.0050, .0046, .0040, .0054)):
            pr.append(cone(a0, a1, r0*.8, r1*.8))
        if l > .038:
            pr.append(ell(c*.0905+[0, 0, .0125], (.013, .013, .0028)))
    sculpt(pr, .008, .0026, 'liquid', tol=.00016, base='#8a4212')
    # butter pat, softening into a puddle
    sculpt([slab((.004, -.004, top+.0085), (.0125, .0125, .0060), .0022, '#fbe98c', rot=(0, 4, 20)), ell((.006, -.004, top+.0028), (.0200, .0180, .0020), '#f8dc6a')], .005, .0016, 'gloss~.3', tol=.0001)
    # strawberries with seeds and leaves, blueberries with crowns, mint
    def strawberry(x, y, z, rot, s=1.):
        with at(x, y, z, rot, s):
            prof = lambda v: .0118*math.sin(math.pi*min(1, .06+.90*v))**.62*(1.06-.55*v)
            f = lambda u, v: (prof(v)*math.cos(u*TAU), prof(v)*math.sin(u*TAU), -.0240*v)
            toned(f, 26, 14, 'gloss~.3', lambda u, v: blend('#f0c8a0', blend('#d8202e', '#a80f20', v), min(1, v*7)), loop=True, flip=True)
            for j in range(6):
                for i in range(9):
                    u, v = (i+.5*(j % 2))/9, .14+.13*j
                    q = np.array(f(u, v))*[1.005, 1.005, 1]
                    ball(.00075, q, 'gloss#f0d070', s=(1, 1, 1.5), seg=5, rows=3)
            for i in range(7):
                with at(0, 0, -.0006, (0, 0, i*360/7)):
                    sheet(lambda u, v: ((u-.5)*.0055*math.sin(math.pi*min(1, v*.9+.12)), .0125*v, .0030*math.sin(v*2.6)-.0018*v), 2, 5, 'leaf#4f8a30', .0003)
            tube([(0, 0, 0), (0, .001, .0050), (.001, .002, .0085)], .0008, 'leaf#5a9438', 6, 2)
    strawberry(-.0700, -.0660, .0245, (-74, 0, 40))
    strawberry(-.0900, -.0420, .0265, (-80, 0, -40), .92)
    strawberry(-.0480, -.0880, .0275, (-70, 0, 100), .88)
    for x, y, z in ((.0800, -.0610, .0228), (.0640, -.0790, .0222), (.0920, -.0450, .0240), (.0790, -.0740, .0320), (-.024, .024, top+.0090), (-.034, .008, top+.0085)):
        with at(x, y, z, (g.uniform(-40, 40), g.uniform(-40, 40), 0)):
            toned(lambda u, v: (.0090*math.sin(v*math.pi)*math.cos(u*TAU), .0090*math.sin(v*math.pi)*math.sin(u*TAU), .0083*math.cos(v*math.pi)-.0016*math.exp(-(v/.14)**2)), 20, 12, 'gloss~.3', lambda u, v: blend('#26315e', '#5d6fa8', .5+.5*bumps((math.cos(u*TAU), math.sin(u*TAU), v*3), 3, 3, 3)), loop=True, flip=True)
            for i in ring(5, .0024):
                box(.0012, .0020, .0014, (.0, 0, .0068), 'gloss#1c2448', (0, 18, 0), b=.0002)
    for i, a in enumerate((20, 150, 260)):
        with at(-.024, .016, top+.0060, (0, 0, a)):
            def mint(u, v):
                e = 2*u-1
                w = .0085*math.sin(math.pi*min(1, v*.95+.03))**.75*(1+.06*math.cos(v*60))
                return e*w, .002+.024*v, .0040*math.sin(v*2.4)+.0022*abs(e)-.0006*math.cos(v*44-abs(e)*6)
            toned(mint, 8, 16, 'gloss~.3', lambda u, v: blend('#3f8a3a', '#7cc05a', .5-.4*math.cos(v*44-abs(2*u-1)*6)))
            toned(mint, 8, 16, 'gloss~.3', lambda u, v: lin('#5a9a48'), flip=True)


# ---- tabletop
TT = 'digital-board-game turn-based-wargame party-minigames logic-puzzle'
BASE = [(0, 0), (.0178, 0), (.0192, .0006), (.0200, .0022), (.0198, .0040), (.0186, .0052), (.0180, .0058), (.0186, .0066), (.0186, .0082), (.0172, .0094), (.0156, .0100), (.0150, .0112), (.0154, .0122), (.0142, .0136), (.0118, .0160), (.0100, .0195)]


def staunton(kind, m, h=1., seg=48, hero=True, trim=None):
    """Turned chess piece on a felted base. Heights follow the king at .098 h."""
    sm = 2 if hero else 0
    pr = lambda P: [(r*h, z*h) for r, z in P]
    b = BASE if hero else [(0, 0), (.0195, 0), (.0200, .0035), (.0180, .0058), (.0186, .0080), (.0152, .0112), (.0118, .0160), (.0100, .0195)]
    if hero:
        cyl(.0174*h, .0010, (0, 0, -.0008), 'cloth~.3#2f6a44', seg=36)
    if kind == 'k':
        P = b+[(.0084, .0260), (.0072, .0360), (.0070, .0470), (.0076, .0535), (.0098, .0550), (.0132, .0562), (.0136, .0576), (.0112, .0588), (.0094, .0594), (.0110, .0606), (.0112, .0618), (.0088, .0632), (.0084, .0648), (.0092, .0700), (.0118, .0780), (.0136, .0830), (.0140, .0842), (.0130, .0852), (.0104, .0870), (.0060, .0890), (.0034, .0900), (.0040, .0912), (.0036, .0926), (0, .0930)]
        lathe(pr(P), m=m, seg=seg, soft=38)
        c = trim or m
        for r in (0, 90, 180, 270):
            with at(0, 0, .0985*h, (0, r, 0)):
                extr([(-.0011*h, .0004*h), (.0011*h, .0004*h), (.0016*h, .0032*h), (.0030*h, .0066*h), (-.0030*h, .0066*h), (-.0016*h, .0032*h)], .0034*h, m=c, b=.0006*h if hero else 0)
        if hero:
            ball(.0017*h, (0, 0, .0985*h), c, s=(1, 1.25, 1), seg=14, rows=8)
    elif kind == 'q':
        P = b+[(.0084, .0255), (.0070, .0350), (.0068, .0440), (.0074, .0490), (.0096, .0504), (.0128, .0516), (.0130, .0530), (.0106, .0542), (.0090, .0548), (.0106, .0560), (.0106, .0572), (.0082, .0586), (.0080, .0610), (.0092, .0670), (.0118, .0735), (.0142, .0775), (.0146, .0790), (.0134, .0798), (.0112, .0782), (.0086, .0790), (.0070, .0812), (.0040, .0830), (0, .0836)]
        lathe(pr(P), m=m, seg=seg, soft=38)
        c = trim or m
        n = 11 if hero else 8
        for i in ring(n, .0133*h):
            if hero:
                lathe(pr([(.0024, 0), (.0022, .0030), (.0012, .0052), (0, .0058)]), (0, 0, .0776*h), m, 10, (0, 8, 0))
                ball(.0014*h, (.0010*h, 0, .0843*h), c, seg=10, rows=7)
            else:
                ball(.0025*h, (0, 0, .0800*h), m, seg=6, rows=4)
        ball(.0036*h, (0, 0, .0866*h), c, seg=22 if hero else 8, rows=14 if hero else 6)
        lathe(pr([(.0022, .0826), (.0030, .0834), (.0020, .0842)]), m=c, seg=18 if hero else 8)
    elif kind == 'b':
        P = b+[(.0080, .0245), (.0064, .0330), (.0064, .0400), (.0072, .0425), (.0110, .0438), (.0112, .0450), (.0086, .0462), (.0076, .0474), (.0090, .0530), (.0092, .0575), (.0080, .0630), (.0052, .0690), (.0026, .0722), (.0030, .0738), (.0024, .0756), (0, .0764)]
        lathe(pr(P), m=m, seg=seg)
        box(.0012*h, .0175*h, .0085*h, (.0044*h, 0, .0590*h), 'black', (0, 34, 0), b=0)
    elif kind == 'r':
        P = b+[(.0094, .0245), (.0084, .0330), (.0086, .0380), (.0110, .0400), (.0124, .0412), (.0128, .0430), (.0128, .0470), (.0096, .0470), (.0092, .0445), (0, .0445)]
        lathe(pr(P), m=m, seg=seg, soft=38)
        for i in ring(6, .0111*h):
            box(.0036*h, .0072*h, .0052*h, (0, 0, .0466*h), m, b=.0004*h if hero else 0)
    elif kind == 'p':
        P = b[:-1]+[(.0072, .0215), (.0062, .0265), (.0066, .0290), (.0096, .0302), (.0096, .0314), (.0070, .0326)]+[(.0092*math.sin(t), .0402-.0092*math.cos(t)) for t in np.linspace(.75, math.pi, 8)]
        lathe(pr([(r*.88, z) for r, z in P]), m=m, seg=seg)
    else:
        lathe(pr(b+[(.0104, .0215), (0, .0225)]), m=m, seg=seg)
        N = [cone((0, .0030, .0200), (0, .0050, .0350), .0098, .0078), cone((0, .0050, .0350), (0, -.0010, .0500), .0076, .0062), ell((0, -.0025, .0510), (.0062, .0085, .0072)), cone((0, -.0060, .0490), (0, -.0150, .0420), .0056, .0038), ell((0, -.0158, .0410), (.0040, .0040, .0038)), cone((0, -.0020, .0440), (0, -.0010, .0330), .0050, .0080), cone((.0030, .0010, .0560), (.0034, .0030, .0615), .0022, .0008), cone((-.0030, .0010, .0560), (-.0034, .0030, .0615), .0022, .0008)]
        for q in N:
            for k in ('a', 'b', 'r'):
                if k in q:
                    q[k] = tuple(np.asarray(q[k])*h) if isinstance(q[k], tuple) else q[k]*h
        mane = lambda P: .0010*h*np.sin(P[..., 2]/h*900+P[..., 1]/h*500)*(P[..., 1] > .0055*h)*(P[..., 2] > .026*h)
        kind_, _, col = m.partition('#')
        sculpt(N, .0035*h, (.0011 if hero else .0021)*h, kind_, [cone(np.array((-.01, -.0190, .0392))*h, np.array((.01, -.0190, .0392))*h, .0011*h, .0011*h)], mane, tol=(.00008 if hero else .00032)*h, base='#'+col)
        for s in sides():
            ball(.0011*h, (s*.0052*h, -.0068*h, .0522*h), 'black', seg=6, rows=4)


@asset('play', 'chess-king-ivory', TT, 'chessman board game')
def _():
    staunton('k', 'gloss#efe4c8', 1., 72)
    for z, r in ((.0082, .0187), (.0570, .0136)):
        torus(r*1.0, .00035, (0, 0, z), 'gloss#b89a62', seg=60, seg2=5)
    # crown carved with a band of flutes
    for i in ring(20, 0):
        tube([(.0094, 0, .0700), (.0109, 0, .0745), (.0126, 0, .0795), (.0136, 0, .0826)], [.0002, .0007, .0009, .0003], 'gloss#d9c79c', 6, 3)


@asset('play', 'chess-queen-ebony', TT, 'chessman board game')
def _():
    staunton('q', 'gloss#2a201c', 1.06, 72)
    for z, r in ((.0087, .0198), (.0555, .0138)):
        torus(r, .00035, (0, 0, z), 'gloss#8a6238', seg=60, seg2=5)
    for i in ring(11, 0, 16):
        tube([(.0092, 0, .0665), (.0112, 0, .0715), (.0132, 0, .0770), (.0150, 0, .0812)], [.0002, .0007, .0009, .0003], 'gloss#4a382e', 6, 3)


@asset('play', 'chess-set-board', TT, 'chessboard complete board game')
def _():
    save(1.5)
    L, D = 'gloss#efe0bc', 'gloss#4a2f22'
    # framed board: bevelled border, inlay line, veneered squares with alternating grain, felt feet
    for f in range(4):
        with at(rot=(0, 0, 90*f)):
            V = [(k*(.236-o), -.236+o, z0) for o, z0 in ((0, .001), (0, .017), (.004, .0215), (.031, .0235), (.0325, .0225)) for k in (-1, 1)]
            emit(V, [t for i in range(4) for t in ((2*i, 2*i+1, 2*i+3), (2*i, 2*i+3, 2*i+2))], 'wood~.6#7a3b26', grain='x', soft=30)
            box(.4085, .0022, .0004, (0, -.2055, .0236), 'gloss#d8b878', b=0)
            for i in range(8):
                lettering('ABCDEFGH'[i] if f % 2 == 0 else str(i+1), .0095, 'gloss#d8b878', ((i-3.5)*.05*(1 if f in (0, 1) else -1), -.2185, .02345), (-86, 0, 0))
    box(.468, .468, .004, (0, 0, 0), 'walnut', b=.001)
    for i in range(8):
        for j in range(8):
            c = 'wood~.4'+('#f7bd94', '#eeb088')[(i*3+j) % 2] if (i+j) % 2 else 'wood~.4'+('#5a3625', '#65402b')[(i+j*3) % 4 > 1]
            x, y = (i-3.5)*.05, (j-3.5)*.05
            emit([(x-.0249, y-.0249, .0228), (x+.0249, y-.0249, .0228), (x+.0249, y+.0249, .0228), (x-.0249, y+.0249, .0228)], [(0, 1, 2), (0, 2, 3)], c, grain='xy'[(i+j) % 2])
    emit([(-.2055, -.2055, .0224), (.2055, -.2055, .0224), (.2055, .2055, .0224), (-.2055, .2055, .0224)], [(0, 1, 2), (0, 2, 3)], 'black')
    H = dict(k=.80, q=.80, b=.80, n=.80, r=.80, p=.80)
    def put(k, i, j, m, r=0, z=.0230):
        with at((i-3.5)*.05, (j-3.5)*.05, z, (0, 0, r)):
            staunton(k, m, H[k], 14 if k != 'p' else 11, False)
    # a game in progress: a few pieces developed and two captured
    white = {(0, 0): 'r', (1, 0): 'n', (2, 0): 'b', (3, 0): 'q', (4, 0): 'k', (7, 0): 'r', (5, 2): 'n', (2, 3): 'b', **{(i, 1): 'p' for i in (0, 1, 2, 3, 5, 6, 7)}, (4, 3): 'p'}
    black = {(0, 7): 'r', (2, 7): 'b', (3, 7): 'q', (4, 7): 'k', (5, 7): 'b', (6, 7): 'n', (7, 7): 'r', (2, 5): 'n', **{(i, 6): 'p' for i in (0, 1, 2, 3, 5, 6, 7)}, (4, 4): 'p'}
    for S_, m, r in ((white, L, 180), (black, D, 0)):
        for (i, j), k in S_.items():
            put(k, i, j, m, r)


@asset('play', 'checkers-stack', TT, 'draughts board game')
def _():
    rich(1.9)
    g = np.random.default_rng(21)
    def man(c, crown=False, faces=(0, 1)):
        m, dk = 'gloss'+c[0], 'gloss'+c[1]
        n = 30
        def edge(u, v):
            a = u*TAU
            r = .0200+.00055*math.cos(a*30)*max(0, math.sin(math.pi*v))**.5
            return r*math.cos(a), r*math.sin(a), .0012+.0062*v
        toned(edge, n*3, 2, 'gloss~.3', lambda u, v: blend(c[1], c[0], .5+.5*math.cos(u*TAU*30)), loop=True)
        for s in faces:
            P = [(.0200, .0012), (.0196, .0004), (.0188, 0), (.0166, 0), (.0160, .0004), (.0152, .0014), (.0138, .0016), (.0132, .0011), (.0124, .0011), (.0118, .0016), (.0062, .0016), (.0056, .0010), (.0046, .0010), (0, .0010)]
            lathe([(r, z) for r, z in P][::-1] if not s else [(r, .0086-z) for r, z in P], m=m, seg=40, soft=35)
        if 1 not in faces:
            lathe([(.0158, .0080), (.0186, .0086), (.0196, .0082), (.0200, .0074)][::-1], m=m, seg=30, soft=35)
            return
        if crown:
            extr([(-.0064, -.0036), (.0064, -.0036), (.0076, .0038), (.0036, .0008), (0, .0054), (-.0036, .0008), (-.0076, .0038)], .0012, (0, 0, .0072), 'gold', 'xy', b=.0003)
            for x, y in ((-.0076, .0042), (0, .0058), (.0076, .0042)):
                ball(.0009, (x, y, .0080), 'gold', seg=10, rows=6)
        else:
            for i in ring(12, .0090):
                ball(.0014, (0, 0, .0071), dk, s=(1.9, .8, .5), seg=8, rows=5)
            ball(.0034, (0, 0, .0072), dk, s=(1, 1, .35), seg=18, rows=8)
    R, K = ('#b8242a', '#7a1418'), ('#26252a', '#0e0e10')
    for x, y, c, n in ((-.029, 0, R, 4), (.021, .004, K, 3)):
        for i in range(n):
            with at(x+g.uniform(-.0022, .0022), y+g.uniform(-.0022, .0022), i*.00745, (0, 0, g.uniform(0, 60))):
                man(c, i == n-1 and c is R, (1,) if i == n-1 else ())
    with at(.021, -.0262, .0204, (67, 0, 0)):
        with at(0, .0, -.004):
            man(K)
    with at(-.013, -.053, .0, (0, 0, 20)):
        man(R)
    with at(-.057, -.043, .0):
        man(K, True)


@asset('play', 'playing-cards-fan', 'card-and-solitaire digital-card-game party-minigames', 'poker deck casino')
def _():
    R, K, W, G = 'gloss#c42430', 'gloss#1c1c20', 'gloss#f6f3ea', 'gloss#d8a83a'
    w, h = .063, .088
    t = np.arange(26)*TAU/26
    heart = np.c_[16*np.sin(t)**3, 13*np.cos(t)-5*np.cos(2*t)-2*np.cos(3*t)-np.cos(4*t)]/17
    bend = lambda x, z: -.0045*(1-(x/(w/2))**2)*.55-.0030*((z-h/2)/(h/2))**2
    def flat(P, m, o, flip=False):
        """Print an outline on the bowed face of a card."""
        P = np.asarray(P, float)
        if area2(P) < 0:
            P = P[::-1]
        c = P.mean(0)
        k = len(P)
        V = [c]+[c+(p-c)*.55 for p in P]+list(P)
        F = [f for i in range(k) for f in ((0, 1+i, 1+(i+1) % k), (1+i, 1+k+i, 1+k+(i+1) % k), (1+i, 1+k+(i+1) % k, 1+(i+1) % k))]
        emit([(x, bend(x, z)-o, z) for x, z in V], F if not flip else np.array(F)[:, ::-1], m)
    def pip(x, z, r, up=1, o=.0004, m=R):
        flat(heart*[1, up]*r+[x, z], m, o)
    def index(s, o=.0004):
        for q in sides():
            x, z = -q*.0258, h/2+q*.0345
            for L_ in ([s] if s != '10' else ['1', '0']):
                dx = 0 if s != '10' else (-.0022 if L_ == '1' else .0014)
                for st in LETTERS[L_].split():
                    p = [((int(st[i])-2)*.0011*(.75 if s == '10' else 1)+dx, (int(st[i+1])-3)*.0013) for i in range(0, len(st)-1, 2)]
                    for a, b in zip(p, p[1:]):
                        a, b = np.array(a), np.array(b)
                        d = (b-a)/np.linalg.norm(b-a)
                        n = np.array([-d[1], d[0]])*.00062
                        flat([q*(c)+[x, z] for c in (a-n-d*.0004, b-n+d*.0004, b+n+d*.0004, a+n-d*.0004)], R, o)
            pip(x, z-q*.0085, .0034, q, o)
    outl = rrect(w, h, .0042, 5, 0, h/2)
    def card(face):
        k = len(outl)
        V, F = [], []
        # one bowed slab, front and back, with a rim
        for o in (0., -.00055):
            c0 = len(V)
            V += [(0, bend(0, h/2)-o, h/2)]
            for q in (.35, .7, 1.):
                V += [((x)*q, bend(x*q, h/2+(z-h/2)*q)-o, h/2+(z-h/2)*q) for x, z in outl]
            for i in range(k):
                j = (i+1) % k
                f = [(c0, c0+1+i, c0+1+j)]+[t_ for r in (0, 1) for t_ in ((c0+1+r*k+i, c0+1+(r+1)*k+i, c0+1+(r+1)*k+j), (c0+1+r*k+i, c0+1+(r+1)*k+j, c0+1+r*k+j))]
                F += f if o == 0. else [x[::-1] for x in f]
        n = len(V)//2
        for i in range(k):
            a, b = 1+2*k+i, 1+2*k+(i+1) % k
            F += [(a, a+n, b+n), (a, b+n, b)]
        F = np.array(F)
        if area2(np.array(outl)) < 0:
            F = F[:, ::-1]
        emit(V, F, W, soft=40)
        # patterned back
        q = np.array(inset(outl, .0035))
        P = q if area2(q) > 0 else q[::-1]
        flat(P, 'gloss#2a4a9a', -.0011, True)
        for i in range(-3, 4):
            for j in range(-4, 5):
                x, z = i*.0072, h/2+j*.0084
                flat([(x, z-.0030), (x+.0024, z), (x, z+.0030), (x-.0024, z)], W, -.0019, True)
        index(face)
        if face == 'A':
            pip(0, h/2, .0150)
            pip(0, h/2+.0008, .0100, o=.0006, m='gloss#e85a62')
        elif face == '10':
            for x in (-.0125, .0125):
                for z, u in ((.0165, -1), (.0345, -1), (.0535, 1), (.0715, 1)):
                    pip(x, z, .0052, u)
            pip(0, .0255, .0052, -1)
            pip(0, .0625, .0052, 1)
        else:
            q = np.array([(-.0195, .0125), (.0195, .0125), (.0195, .0755), (-.0195, .0755)])
            for i in range(4):
                a, b = q[i], q[(i+1) % 4]
                d = (b-a)/np.linalg.norm(b-a)*.0003
                nn = np.array([-d[1], d[0]])
                flat([a-d-nn, b+d-nn, b+d+nn, a-d+nn], 'gloss#2a4a9a', .0004)
            for u in sides():
                T_ = lambda P: [(u*x, h/2+u*z) for x, z in P]
                robe = {'K': 'gloss#c42430', 'Q': 'gloss#2f5fb0', 'J': 'gloss#2f8a5a'}[face]
                flat(T_([(-.0180, .0006), (.0180, .0006), (.0165, .0100), (.0060, .0148), (-.0060, .0148), (-.0165, .0100)]), robe, .0005)
                flat(T_([(-.0050, .0006), (.0050, .0006), (.0032, .0135), (-.0032, .0135)]), G, .0008)
                for z in (.0035, .0075, .0110):
                    flat(T_([(0, z-.0013), (.0013, z), (0, z+.0013), (-.0013, z)]), K, .0011)
                hair = {'K': 'gloss#e8e2d4', 'Q': 'gloss#d8a83a', 'J': 'gloss#8a5a2a'}[face]
                flat(T_([(-.0066, .0128), (.0066, .0128), (.0074, .0200), (.0050, .0250), (-.0050, .0250), (-.0074, .0200)]), hair, .0008)
                flat(T_([(-.0042, .0150), (0, .0132), (.0042, .0150), (.0046, .0200), (.0036, .0236), (-.0036, .0236), (-.0046, .0200)]), 'gloss#f0d0b0', .0011)
                for s in sides():
                    flat(T_([(s*.0018-.0007, .0198), (s*.0018+.0007, .0198), (s*.0018+.0007, .0207), (s*.0018-.0007, .0207)]), K, .0014)
                flat(T_([(-.0013, .0166), (.0013, .0166), (.0009, .0158), (-.0009, .0158)]), R, .0014)
                if face == 'K':
                    flat(T_([(-.0036, .0158), (.0036, .0158), (.0020, .0112), (0, .0100), (-.0020, .0112)]), hair, .00125)
                crown = {'K': [(-.0058, .0240), (.0058, .0240), (.0068, .0300), (.0030, .0268), (0, .0312), (-.0030, .0268), (-.0068, .0300)], 'Q': [(-.0050, .0240), (.0050, .0240), (.0060, .0276), (.0030, .0262), (0, .0290), (-.0030, .0262), (-.0060, .0276)], 'J': [(-.0060, .0232), (.0060, .0232), (.0078, .0262), (-.0040, .0282)]}[face]
                # fan the crown from its base so the points stay sharp
                C_ = np.array(crown)
                for a, b in zip(range(1, len(C_)-1), range(2, len(C_))):
                    tri = np.array(T_([C_[0] if a > 2 else (C_[0]+C_[1])/2, C_[a], C_[b]]))
                    if abs(area2(tri)) > 1e-8 and face == 'J':
                        flat(tri, G, .0010)
                if face != 'J':
                    base_ = C_[:2]
                    flat(T_([base_[0], base_[1], base_[1]+[0, .0022], base_[0]+[0, .0022]]), G, .0012)
                    for i, x in enumerate((-.0044, 0, .0044)):
                        flat(T_([(x-.0017, .0258), (x+.0017, .0258), (x*1.3, .0300 if i != 1 else .0312)]), G, .0012)
                pip(u*-.0135, h/2+u*.0245, .0036, u, .0005)
    for i, f in enumerate(('10', 'J', 'Q', 'K', 'A')):
        a = (i-2)*17
        with at(0, .0138-.0030*i, .0175, (-13, 0, 0)):
            with at(0, 0, -.052, (0, a, 0)):
                with at(0, 0, .052):
                    card(f)
    # slotted walnut stand with a brass line
    carve(lambda: extr(np.vstack([[(-.062, 0), (.062, 0)], spline([(.062, .010), (.050, .0205), (.020, .0250), (-.020, .0250), (-.050, .0205), (-.062, .010)], 4)]), .046, (0, .012, 0), 'wood~.5#6a3f28', b=.003),
          lambda: box(.110, .0165, .040, (0, .0078, .0120), 'wood~.5#6a3f28', (-13, 0, 0), b=0))
    # tuck box with the rest of the deck squared up beside it
    with at(-.052, -.062, 0, (0, 0, 14)):
        for i in range(12):
            with at(np.random.default_rng(i).uniform(-.0005, .0005), np.random.default_rng(i+40).uniform(-.0005, .0005), .0013*i):
                extr(rrect(w, h, .0042, 4), .00105, m=W, plane='xy', b=0)
        z = .0157
        extr(rrect(w-.007, h-.007, .002, 4), .0002, (0, 0, z-.0004), 'gloss#2a4a9a', 'xy', b=0)
        for i in range(-3, 4):
            for j in range(-4, 5):
                extr([(i*.0072, j*.0084-.0030), (i*.0072+.0024, j*.0084), (i*.0072, j*.0084+.0030), (i*.0072-.0024, j*.0084)], .0002, (0, 0, z-.0002), W, 'xy', b=0)


@asset('play', 'poker-chips-stacks', 'card-and-solitaire party-minigames tycoon', 'casino gambling')
def _():
    g = np.random.default_rng(23)
    save(1.2)
    rich(1.0)
    def chip(c, val=None, face=True, foot=True):
        m, lt = 'gloss~.3'+c, 'gloss~.3#f4f0e4'
        # clay body: eight edge spots inlaid flush round the rim
        for k in range(16):
            e = .11
            a0, a1 = k*TAU/16+(e if k % 2 else -e), (k+1)*TAU/16+(-e if k % 2 else e)
            A = np.linspace(a0, a1, 5 if k % 2 == 0 else 3)
            pr = [(.0140, .0033), (.0188, .0033), (.0195, .0029), (.0195, .0005), (.0188, .0001), (.0140, .0001)]
            if not face:
                pr = pr[1:]
            if not foot:
                pr = pr[:-2]+[(.0191, .0003)]
            q = len(pr)
            V = [(r*math.cos(a), r*math.sin(a), z) for a in A for r, z in pr]
            emit(V, [f for i in range(len(A)-1) for j in range(q-1) for f in ((i*q+j, i*q+j+1, (i+1)*q+j+1), (i*q+j, (i+1)*q+j+1, (i+1)*q+j))], m if k % 2 == 0 else lt, soft=40)
        if not face:
            return
        lathe([(.0141, .0033), (.0136, .0030), (.0118, .0030), (.0116, .0032), (0, .0032)][::-1], m=m, seg=40, soft=30)
        torus(.0127, .00035, (0, 0, .0031), 'gold', seg=44, seg2=4)
        cyl(.0112, .0006, (0, 0, .0029), lt, seg=36, b=0)
        for i in ring(12, .0127):
            box(.0010, .0010, .0004, (0, 0, .0031), lt, (0, 0, 45), b=0)
        if val:
            lettering(val, .0072, 'gloss'+c, (0, -.0036, .00362), (-90, 0, 0), t=0.)
    for x, y, c, v, n in ((-.048, .004, '#b8262c', '5', 8), (0, .014, '#24488f', '10', 11), (.047, .006, '#1e1e22', '100', 6), (-.022, -.034, '#2a7f44', '25', 5), (.028, -.032, '#6a3a8a', '500', 3)):
        for i in range(n):
            with at(x+g.uniform(-.0013, .0013), y+g.uniform(-.0013, .0013), i*.00345, (0, 0, g.uniform(-22, 22))):
                chip(c, v, i == n-1, i == 0)
    with at(.0585, -.0385, .0005, (0, 16, 25)):
        chip('#b8262c', '5')
    with at(-.060, -.050, 0, (0, 0, -20)):
        chip('#24488f', '10')
    # brass dealer button
    with at(.004, -.066, 0, (0, 0, 6)):
        lathe([(0, 0), (.0232, 0), (.0245, .0012), (.0245, .0054), (.0232, .0066), (.0205, .0066), (.0200, .0062), (0, .0062)], m='gloss#f4f0e4', seg=52)
        torus(.0215, .0006, (0, 0, .0066), 'gold', seg=48, seg2=5)
        lettering('DEALER', .0060, 'gloss#1c1c20', (0, -.0030, .0063), (-90, 0, 0), t=.0006)


@asset('play', 'domino-row-falling', TT+' physics-puzzle', 'dominoes tiles')
def _():
    P = {0: [], 1: [(0, 0)], 2: [(-1, 1), (1, -1)], 3: [(-1, 1), (0, 0), (1, -1)], 4: [(x, y) for x in (-1, 1) for y in (-1, 1)], 5: [(x, y) for x in (-1, 1) for y in (-1, 1)]+[(0, 0)], 6: [(x, y) for x in (-1, 1) for y in (-1, 0, 1)]}
    W, T_, H = .0240, .0076, .0480
    def tile(a, b):
        # ivory face bonded to an ebony back, brass spinner, drilled pips
        extr(rrect(W, H, .0024, 5, 0, H/2), T_*.62, (0, -T_*.19, 0), 'gloss#f2ead6', b=.0009)
        extr(rrect(W-.0008, H-.0010, .0024, 5, 0, H/2), T_*.40, (0, T_*.30, 0), 'gloss#2a201c', b=.0009)
        y = -T_*.5-.00002
        box(.0196, .0005, .0009, (0, y+.0001, H/2-.00045), 'gloss#2a201c', b=0)
        lathe([(0, .0010), (.0008, .0010), (.0018, .0006), (.0019, 0)][::-1], (0, y, H/2), 'brass', 16, (90, 0, 0))
        for z0, n in ((.0365, a), (.0115, b)):
            for px, pz in P[n]:
                with at(px*.0063, y, z0+pz*.0063, (90, 0, 0)):
                    lathe([(.00205, .0002), (.00195, .00035), (.0017, .0002), (.0011, .00012), (0, .00010)][::-1], m='gloss#17171a', seg=16, soft=50)
    ang = [77, 66, 54, 41, 26, 10, 0, 0, 0]
    num = [(6, 6), (5, 3), (4, 2), (6, 1), (3, 3), (2, 5), (1, 4), (0, 6), (5, 5)]
    for i, (a, (p, q)) in enumerate(zip(ang, num)):
        with at(-.088+i*.0215, 0, 0, (0, 0, -90)):
            # each tile pivots on its lower front edge, falling along the row
            with at(0, T_/2, 0, (-a, 0, 0)):
                with at(0, -T_/2, 0):
                    tile(p, q)
    with at(.028, -.052, T_*.5, (0, 0, 35)):
        with at(rot=(-90, 0, 0)):
            with at(0, 0, -H/2):
                tile(4, 6)
    with at(-.045, -.048, T_*.5, (0, 0, -28)):
        with at(rot=(-90, 0, 0)):
            with at(0, 0, -H/2):
                tile(1, 2)


@asset('play', 'meeple-family', TT, 'board game pawn wooden')
def _():
    p = spline(mirror2([(0, .0045), (.0030, .0022), (.0048, -.0002), (.0135, -.0002), (.0148, .0014), (.0122, .0088), (.0100, .0148), (.0162, .0158), (.0186, .0184), (.0172, .0214), (.0090, .0262), (.0078, .0290), (.0082, .0330), (.0056, .0382), (0, .0400)])[:-1], 4, True)
    P = p if area2(p) > 0 else p[::-1]
    N = len(P)
    import mapbox_earcut as ear
    def meeple(c, th=.0125):
        # rounded painted edge, sawn-wood faces a shade lighter, worn corners
        R = [(.0016, -th/2, .6), (.0006, -th/2+.0004, .9), (0, -th/2+.0014, 1), (0, th/2-.0014, 1), (.0006, th/2-.0004, .9), (.0016, th/2, .6)]
        V, T = [], []
        for d, y, k in R:
            for j, (x, z) in enumerate(inset(P, d) if d else P):
                V.append((x, y, z))
                e = .5+.5*bumps((x*420, y*260, z*420), 1., 2, 6)
                T.append(blend(c, '#e2c496', (.42*max(0, e-.55)/.45 if k == .9 else 0)))
        F = [f for i in range(5) for j in range(N) for f in ((i*N+j, i*N+(j+1) % N, (i+1)*N+(j+1) % N), (i*N+j, (i+1)*N+(j+1) % N, (i+1)*N+j))]
        for i, rev in ((5, True), (0, False)):
            q = np.array(V[i*N:(i+1)*N])[:, [0, 2]]
            t = ear.triangulate_float64(q, np.array([N], dtype=np.uint32)).reshape(-1, 3).astype(int)
            a_, b_, c_ = q[t].transpose(1, 0, 2)
            s = np.sign((b_[:, 0]-a_[:, 0])*(c_[:, 1]-a_[:, 1])-(b_[:, 1]-a_[:, 1])*(c_[:, 0]-a_[:, 0]))
            F += [tuple((x if (k > 0) != rev else x[::-1])+i*N) for x, k in zip(t, s)]
        emit(np.array(V), np.array(F), 'paint~.3#ffffff', soft=45, tint=np.clip(np.array(T), 0, 1), grain='z')
    for i, (x, y, c, k, r) in enumerate(((-.050, 0, '#c8302a', 1.15, -24), (-.013, .012, '#2a5fa8', 1.15, -6), (.021, -.002, '#e0b02a', .92, 14), (.047, .009, '#3f9a4a', .76, 26), (-.006, -.034, '#f0eade', .88, -10), (.030, -.036, '#2a2a2e', .66, 20))):
        with at(x, y, 0, (0, 0, r), k):
            meeple(c)
    with at(-.040, -.042, .0062, (90, 0, 0)):
        with at(rot=(0, 0, 0)):
            with at(0, 0, 0, (0, 40, 0)):
                meeple('#e8802a')
    # a wooden die to scale
    with at(.062, -.022, 0, (0, 0, 28)):
        box(.0150, .0150, .0150, m='wood~.22#f3bb92', b=.0016)
        for f, n in (((0, 0, 0), 5), ((0, 0, 90), 3), ((0, 0, 180), 2), ((0, 0, 270), 4)):
            with at(0, 0, .0075, f):
                for a, b in {2: [(-1, -1), (1, 1)], 3: [(-1, -1), (0, 0), (1, 1)], 4: [(-1, -1), (1, 1), (-1, 1), (1, -1)], 5: [(-1, -1), (1, 1), (-1, 1), (1, -1), (0, 0)]}[n]:
                    cyl(.0013, .0003, (a*.0038, -.0075, b*.0038), 'gloss#1c1c20', axis='y', seg=14)
        for a in sides():
            for b in (-1, 0, 1):
                cyl(.0013, .0003, (a*.0034, b*.0040, .01485), 'gloss#1c1c20', seg=14)


@asset('play', 'hourglass-sand-timer', TT+' escape-room-and-hidden-object', 'clock time sandglass')
def _():
    rich(1.9)
    wd = 'wood~.4#7a3b26'
    for z, s in ((0, 1), (.166, -1)):
        q = [(0, 0), (.0440, 0), (.0470, .0010), (.0480, .0030), (.0474, .0052), (.0450, .0062), (.0444, .0072), (.0456, .0084), (.0446, .0102), (.0410, .0116), (.0330, .0122), (.0322, .0112), (0, .0112)]
        lathe([(r, z+s*h) for r, h in (q if s > 0 else q[::-1])], m=wd, seg=64, soft=38)
        torus(.0452, .0008, (0, 0, z+s*.0070), 'brass', seg=60, seg2=6)
        lathe([(.0315, z+s*.0112), (.0315, z+s*.0150), (.0290, z+s*.0168), (.0262, z+s*.0168)][::s], m='brass', seg=52)
    # turned columns with brass collars
    for i in ring(4, .0385, 45):
        lathe([(0, .0110), (.0042, .0112), (.0046, .0130), (.0036, .0150), (.0030, .0165), (.0044, .0185), (.0044, .0200), (.0030, .0215), (.0026, .0300), (.0036, .0460), (.0048, .0620), (.0050, .0700), (.0036, .0760), (.0046, .0790), (.0056, .0830), (.0046, .0870), (.0036, .0900), (.0050, .0960), (.0048, .1040), (.0036, .1200), (.0026, .1360), (.0030, .1445), (.0044, .1460), (.0044, .1475), (.0030, .1495), (.0036, .1510), (.0046, .1530), (.0042, .1548), (0, .1550)], m=wd, seg=20, sm=0, soft=60)
        for z in (.0192, .0830, .1468):
            torus(.0050 if z != .083 else .0058, .0007, (0, 0, z), 'brass', seg=20, seg2=5)
    # blown glass with thickness at the waist, brass binding, sand and its trickle
    G = spline([(.0255, .0150), (.0290, .0200), (.0312, .0320), (.0300, .0480), (.0230, .0640), (.0110, .0750), (.0042, .0810), (.0034, .0830), (.0042, .0850), (.0110, .0910), (.0230, .1020), (.0300, .1180), (.0312, .1340), (.0290, .1460), (.0255, .1510)], 4)
    lathe(G, m='glass#d8ecee', seg=52, soft=80)
    lathe([(.0052, .0800), (.0066, .0808), (.0066, .0852), (.0052, .0860)], m='brass', seg=28)
    for z in (.0818, .0830, .0842):
        torus(.0067, .0005, (0, 0, z), 'rope~.2#c8a868', seg=26, seg2=5)
    inn = lambda z: float(np.interp(z, G[:, 1], G[:, 0]))-.0011
    lo, hi = .0152, .0350
    pile = [(0, lo), (inn(lo+.0005), lo+.0005)]+[(inn(z), z) for z in np.linspace(.019, hi, 5)]+[(.0215, .0395), (.0110, .0465), (.0045, .0505), (.0012, .0520), (0, .0521)]
    sd = lambda c: lambda u, v: blend('#d8a85a', '#f0d090', .5+.5*bumps((math.cos(u*TAU)*3, math.sin(u*TAU)*3, v*8), 3, 3, c))
    pl = np.array(pile)
    toned(lambda u, v: (np.interp(v, np.linspace(0, 1, len(pl)), pl[:, 0])*math.cos(u*TAU), np.interp(v, np.linspace(0, 1, len(pl)), pl[:, 0])*math.sin(u*TAU), np.interp(v, np.linspace(0, 1, len(pl)), pl[:, 1])), 40, len(pl)-1, 'sand~.2', sd(1), loop=True, soft=40)
    tp = np.array([(0, .0840), (.0024, .0852)]+[(inn(z), z) for z in np.linspace(.0880, .1140, 7)]+[(.0215, .1115), (.0110, .1060), (.0030, .1010), (0, .1000)])
    toned(lambda u, v: (np.interp(v, np.linspace(0, 1, len(tp)), tp[:, 0])*math.cos(u*TAU), np.interp(v, np.linspace(0, 1, len(tp)), tp[:, 0])*math.sin(u*TAU), np.interp(v, np.linspace(0, 1, len(tp)), tp[:, 1])), 40, len(tp)-1, 'sand~.2', sd(2), loop=True, soft=40)
    tube([(0, 0, .0850), (0, 0, .0700), (0, 0, .0515)], [.0014, .0007, .0010], 'sand~.2#e8c078', 8, 0)
    # engraved plate
    with at(0, -.0466, .0036):
        for i in range(5):
            box(.0007, .0008, .0026 if i % 2 == 0 else .0016, ((i-2)*.0050, -.0008, -.0006), 'brass', b=0)


@asset('play', 'roulette-wheel-casino', 'party-minigames tycoon open-world-crime-sandbox', 'gambling game')
def _():
    wd, gd = 'wood~1#5a2f1c', 'gold'
    save(1.2)
    rich(1.0)
    lathe([(0, 0), (.330, 0), (.345, .004), (.352, .014), (.392, .030), (.410, .046), (.418, .066), (.418, .092), (.412, .106), (.398, .114), (.384, .114), (.374, .108)], m=wd, seg=84, soft=40)
    lathe([(.374, .108), (.366, .100), (.318, .074), (.300, .066), (.286, .058), (.284, .050), (0, .046)][::-1], m='gloss#6a3a22', seg=84, soft=40)
    for r, z, k in ((.392, .1150, .0030), (.374, .1085, .0022), (.300, .0668, .0022), (.4185, .079, .0026), (.352, .0145, .0024)):
        torus(r, k, (0, 0, z), gd, seg=84, seg2=6)
    # ball deflectors, alternately upright and flat
    for i in ring(8, .343, 11):
        with at(0, 0, .0905, (0, -29, 0)):
            q = (1.9, .62, .5) if i % 2 else (.62, 1.9, .5)
            for a in range(4):
                d = np.array([[1, 0], [0, 1], [-1, 0], [0, -1]][a])*[q[0]*.013, q[1]*.013]
                e = np.array([[0, 1], [-1, 0], [0, -1], [1, 0]][a])*[q[0]*.013, q[1]*.013]
                emit([(d[0], d[1], 0), (e[0], e[1], 0), (0, 0, .0085)], [(0, 1, 2)], 'chrome', soft=5)
    order = [0, 32, 15, 19, 4, 21, 2, 25, 17, 34, 6, 27, 13, 36, 11, 30, 8, 23, 10, 5, 24, 16, 33, 1, 20, 14, 31, 9, 22, 18, 29, 7, 28, 12, 35, 3, 26]
    with node('wheel', 0, 0, .052):
        n = 37
        w = math.pi/n
        for i, num in enumerate(order):
            c = 'gloss#1a8446' if i == 0 else ('gloss#b41e28' if i % 2 else 'gloss#17171b')
            with at(rot=(0, 0, -360*i/n)):
                A = np.linspace(-w, w, 3)
                R = [(.172, .0045), (.212, .0010), (.218, .0085), (.262, .0170), (.280, .0205)]
                V = [(r*math.sin(a), -r*math.cos(a), z) for r, z in R for a in A]
                emit(V, [f for a in range(4) for b in range(2) for f in ((a*3+b, (a+1)*3+b, (a+1)*3+b+1), (a*3+b, (a+1)*3+b+1, a*3+b+1))], c, soft=20)
                s = math.degrees(math.atan2(.0085, .044))
                with at(0, -.2415, .01345, (-s, 0, 0)):
                    lettering(str(num), .0190, 'gloss#f6f2e8', (0, -.0095, .0009), (-90, 0, 0), w=.0032)
            with at(rot=(0, 0, -360*(i+.5)/n)):
                hull([(x*.0011, -y, z) for x in sides() for y, z in ((.172, .002), (.216, .001), (.172, .0135), (.214, .0135))], gd)
        for r, z, k in ((.2165, .0110, .0020), (.2805, .0212, .0022), (.1715, .0135, .0018)):
            torus(r, k, (0, 0, z), gd, seg=74, seg2=6)
        # polished cone with inlaid rays, turret and handles
        lathe([(0, -.002), (.170, -.002), (.170, .013), (.160, .0175), (.120, .0260), (.060, .0420), (.040, .0500), (0, .0520)], m='gloss#6a3a22', seg=74, soft=45)
        for i in ring(12):
            hull([(.158, 0, .0184), (.110, -.0065, .0292), (.110, .0065, .0292), (.058, 0, .0434), (.110, 0, .0302)], 'gloss#d8a85a' if i % 2 else 'gloss#2a1a14')
        lathe([(.046, .048), (.048, .052), (.040, .056), (.030, .058), (.024, .066), (.022, .082), (.028, .090), (.034, .096), (.034, .104), (.026, .110), (.016, .114), (.012, .124), (.018, .130), (.021, .138), (.018, .147), (.009, .153), (0, .155)], m=gd, seg=44, soft=50)
        for i in ring(4, 0, 22):
            lathe([(.0056, .026), (.0046, .040), (.0064, .060), (.0050, .078), (.0040, .086), (.0062, .090), (.0118, .098), (.0130, .105), (.0110, .113), (.0050, .118), (0, .119)], (0, 0, .100), gd, 18, (0, 82, 0), sm=0, soft=70)
    a = -TAU*(11.0/37)+.0
    ball(.0085, (.197*math.sin(-a), -.197*math.cos(a), .0640), 'gloss#fbfaf4', seg=28, rows=18)
