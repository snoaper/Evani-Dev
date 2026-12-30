"""Batch 10: world kitchen and vehicles."""
from parts10 import *  # noqa: F401,F403


# ---- world
FO = 'cooking-and-time-management life-sim tycoon'


def dish(r, h=.022, m='ceramic', band=None, at_=(0, 0, 0), well=.62, seg=64):
    """Coupe plate with a foot ring, a rolled lip and an optional painted band."""
    x, y, z = at_
    f = lambda q: z+h*(.28 if q < well else .28+.72*((q-well)/(1-well))**1.35)
    lathe([(0, z+.0015), (r*.5, z+.0015), (r*.5, z), (r*.55, z), (r*.57, z+h*.16), (r*.8, z+h*.35), (r*.985, z+h*.9), (r, z+h*.97), (r*.995, z+h*1.04), (r*.975, z+h*1.02)]+[(r*q, f(q)) for q in (.93, .86, .78, .7, well, well-.06)]+[(0, z+h*.26)], (x, y, 0), m, seg, soft=70)
    if band:
        lathe([(r*.9, f(.9)+.0002), (r*.9, f(.9)+.0006), (r*.945, f(.945)+.0008), (r*.945, f(.945)+.0002)], (x, y, 0), band, seg)
    return z+h*.27


def baked(p, *cols, f=22., seed=3, top=.0):
    """Toasted colouring that varies over a crust."""
    return paint(p, lambda V: ramp(.5+.42*waves(V, f, seed)+.18*waves(V, f*3.1, seed+1)+top, *cols))


def grains(pts, L=.0075, w=.0016, m='food', cols=('#e8a82a', '#f8d670'), seed=1):
    """Many rice grains in one mesh: eight-sided spindles lying at random."""
    g = np.random.default_rng(seed)
    P = A(pts, float)
    n = len(P)
    a, b = g.uniform(0, TAU, n), g.normal(0, .35, n)
    d = np.c_[np.cos(a)*np.cos(b), np.sin(a)*np.cos(b), np.sin(b)]
    u = np.c_[-np.sin(a), np.cos(a), np.zeros(n)]
    v = np.cross(d, u)
    k = np.repeat(ramp(g.uniform(0, 1, n), *cols), 5, 0)
    c, h = math.cos(TAU/3), math.sin(TAU/3)
    V = np.stack([P-d*L/2, P+w*u, P+w*(c*u+h*v), P+w*(c*u-h*v), P+d*L/2], 1).reshape(-1, 3)
    F = [(5*i+a_, 5*i+b_, 5*i+c_) for i in range(n) for a_, b_, c_ in ((0, 2, 1), (0, 3, 2), (0, 1, 3), (4, 1, 2), (4, 2, 3), (4, 3, 1))]
    q = emit(V, F, m+'#ffffff', soft=71)
    q.tint = k
    return q


def herb(p, L=.016, seed=0, m='leaf#4f9a34', n=3):
    """Parsley or coriander sprig."""
    g = np.random.default_rng(seed)
    a = g.uniform(0, TAU)
    for i in range(n):
        t = a+(i-(n-1)/2)*.75
        leaf(L, L*.7, tuple(A(p)+[0, 0, .0005*i]), m, (g.uniform(-15, 15), -12-g.uniform(0, 16), math.degrees(t)), t=0, droop=.35, n=3)


def lettuce(r, z, seed=1, col=('#4f8f2a', '#b8dc74'), at_=(0, 0), ruff=.006, tri=None):
    """Ruffled leaf sticking out round the edge of a filling."""
    def f(u, v):
        a = u*TAU
        q = r*(.45+.55*v)*(tri(a) if tri else 1)*(1+.05*math.sin(a*5+seed)*v)
        return at_[0]+q*math.cos(a), at_[1]+q*math.sin(a), z+ruff*v**2*math.sin(a*11+seed*2)+ruff*.6*v**2*math.sin(a*17+seed)-ruff*.8*v**3
    return paint(sheet(f, 66, 6, 'leaf', .0008, soft=80), lambda V: ramp(((np.hypot(V[:, 0]-at_[0], V[:, 1]-at_[1])/r)-.45)*1.7, col[1], col[0]))


@asset('food', 'club-sandwich-stack', FO, 'lunch bread bacon tomato', 18000)
def _():
    z0 = dish(.15, .02, band='gloss#2f5f8a')
    # triangle with rounded corners
    T = A([(-.056, -.045), (.056, -.045), (.0615, -.041), (.061, -.035), (.005, .058), (0, .061), (-.005, .058), (-.061, -.035), (-.0615, -.041)])
    tri = lambda a: float(np.interp(a % TAU, np.linspace(0, TAU, 73), _tri))
    pts = np.r_[T, T[:1]]
    _tri = []
    for a in np.linspace(0, TAU, 73):
        d = A((math.cos(a), math.sin(a)))
        best = 0
        for p, q in zip(pts, pts[1:]):
            M = np.c_[d, p-q]
            if abs(np.linalg.det(M)) > 1e-12:
                t, s = np.linalg.solve(M, p)
                if t > 0 and -1e-6 <= s <= 1+1e-6:
                    best = max(best, t)
        _tri.append(best/.05)

    def bread(z, k=1.):
        P = T*k
        p = loft([np.c_[P*q, np.full(len(P), z+h)] for q, h in ((.965, 0), (1, .0018), (1.0, .0035), (.985, .007), (1.0, .0105), (1, .0125), (.965, .0142))], 'food', soft=45, sm=1)
        baked(p, '#b87a38', '#d9a256', '#efc988', f=70)
        extr(P*.93, .001, (0, 0, z+.0141), 'food#e2b46c', 'xy', b=0)
        g = np.random.default_rng(int(z*1e4))
        for i in range(9):         # open crumb on the cut side
            t = g.uniform(-.045, .045)
            ball(g.uniform(.0008, .0018), (t, -.0445*k, z+g.uniform(.004, .01)), 'food#a8702e', s=(1.4, .3, 1), seg=6, rows=4)
        return z+.0142

    def bacon(z, y, seed):
        g = np.random.default_rng(seed)
        p = sheet(lambda u, v: (-.066+.132*u, y+(v-.5)*.021, z+.0032*math.sin(u*24+seed)+.0012*math.sin(v*8+u*9)), 40, 6, 'food', .0016, soft=80)
        paint(p, lambda V: ramp(.5+.5*np.sin((V[:, 1]-y)*620+1.2*np.sin(V[:, 0]*60+seed)), '#8a2a18', '#c04a30', '#eeb090'))

    def half():
        z = bread(0)
        lettuce(.055, z+.002, 1, tri=tri); z += .0045
        for x in (-.029, .029):
            tomato((x*.9, -.018, z+.0012*(x > 0)), .027, .005)
        tomato((0, .02, z+.0018), .024, .005); z += .0065
        p = sheet(lambda u, v: (-.064+.128*u, -.05+.1*v, z-.004*max(0, abs(u-.5)*2-.75)*5-.007*max(0, 1-v*6)), 20, 14, 'food#f4c248', .0016, soft=75)
        z = bread(z+.0028)
        p = lettuce(.054, z+.002, 4, tri=tri)
        for k in range(3):       # carved turkey, folded
            q = sheet(lambda u, v: (-.055+.11*u+.004*k, -.044+.07*v+.004*k, z+.004+.003*k+.002*math.sin(u*9+k*2)+.0015*math.sin(v*11)), 18, 10, 'food', .0024, soft=75)
            paint(q, lambda V: ramp(.5+.4*waves(V, 60, k), '#d8a888', '#f2d8c0'))
        z += .0125
        bacon(z, -.03, 1); bacon(z+.001, -.008, 2); bacon(z+.0003, .014, 3)
        z = bread(z+.0055)
        rod((0, -.004, z-.03), (0, -.004, z+.042), .0011, 'wood#d8b070', .0009, 7)
        with at(0, -.004, z):
            lathe([(0, 0), (.006, .0008), (.0092, .007), (.009, .013), (.0055, .0185), (.0025, .019), (.0022, .0175), (0, .0175)], m='gloss#7d8c2c', seg=24, sm=1); lathe([(0, .0172), (.0024, .0176), (.0028, .019), (0, .0205)], m='gloss#c8301e', seg=12)
            for i in range(5):          # frill pick
                for s in range(14):
                    a = s*TAU/14+i
                    leaf(.009, .0022, (0, 0, .034+.0016*i), 'paper#d8342a' if i % 2 else 'paper#f4d23a', (0, -50+18*i, math.degrees(a)), t=0, n=2)

    def tomato(p, r, h):
        x, y, z = p
        with at(x, y, z):
            lathe([(0, 0), (r*.96, 0), (r, h*.3), (r, h*.7), (r*.96, h), (r*.88, h), (r*.86, h*.93), (0, h*.93)], m='gloss#c9281a', seg=30)
            for i in range(6):
                a = i*TAU/6
                extr([tuple(polar(r*.3, a+.12)[:2]), tuple(polar(r*.76, a+.2)[:2]), tuple(polar(r*.8, a+.52)[:2]), tuple(polar(r*.76, a+.84)[:2]), tuple(polar(r*.3, a+.92)[:2])], h*.2, (0, 0, h*.88), 'gem#e8603a', 'xy', b=0)
    with at(-.05, .012, z0, (0, 0, 24)):
        half()
    with at(.056, .018, z0, (0, 0, -156)):
        half()
    # crinkle of crisps and a gherkin at the front
    for i in range(15):
        with at(.025+rand(-.05, .055), -.092+rand(-.018, .012), z0+.004+.0045*(i//4), (rand(-24, 24), rand(-24, 24), rand(0, 180))):
            q = sheet(lambda u, v: (.0185*math.sqrt(v)*math.cos(u*TAU), .0145*math.sqrt(v)*math.sin(u*TAU), .004*v*math.cos(2*u*TAU)+.0007*math.sin(v*17)), 16, 3, 'food', .0008, soft=80)
            baked(q, '#c8862a', '#f0c050', '#f6d67c', f=130, seed=i)
    with at(-.085, -.075, z0+.007, (0, 0, -28)):
        lathe([(0, -.03), (.005, -.027), (.0085, -.015), (.009, .005), (.007, .02), (.003, .029), (0, .031)], m='gloss#5f7a22', seg=22, axis='x', sm=2)


@asset('food', 'fish-and-chips-newspaper', FO, 'british seaside fried lunch', 34000)
def _():
    # paper tray made from a folded, printed sheet
    H = lambda x, y: .004+.05*(abs(x)/.17)**4+.036*(abs(y)/.125)**4
    for k in range(2):
        with at(rot=(0, 0, 13*k-6), z=.0016*k):
            sheet(lambda u, v: (lambda x, y: (x, y, H(x, y)+.0025*math.sin(u*19+v*8+k)*abs(u-.5)*2+.002*math.sin(v*23)*abs(v-.5)*2))((u-.5)*.35, (v-.5)*.26), 34, 26, 'paper#e9e2d0' if k else 'paper#cdc4ae', .0012)
    g = np.random.default_rng(5)
    with at(rot=(0, 0, 7), z=.0016):     # columns of print on the raised ends
        for s in sides():
            for r_ in range(8):
                y = -.105+.03*(r_ % 8)
                for l in range(3):
                    x = s*(.128+.0115*l)
                    w = g.uniform(.016, .026)
                    zc = H(x, y)
                    sl = math.degrees(math.atan2(H(x+.002, y)-H(x-.002, y), .004))
                    box(.0032, w, .0004, (x, y+g.uniform(-.002, .002), zc+.0014), 'black', (0, -sl, 0), b=0)
    # battered fish: puffed, blistered crust
    def crust(P, r, seed):
        n = 34
        q = path(P, n)
        p = sweep(q, r, 'food', 30, flat=.62, up=(0, 0, 1))
        c = p.V.mean(0)
        k = waves(p.V, 55, seed)+.6*waves(p.V, 130, seed+3)
        ax = q[np.argmin(((p.V[:, None]-q[None])**2).sum(-1), 1)]
        d = p.V-ax
        p.V = p.V+d/np.maximum(np.linalg.norm(d, axis=1), 1e-6)[:, None]*(.0024*k+.0012)[:, None]
        p.tint = ramp(np.clip(.52+.36*k, 0, 1), '#9a5216', '#c98228', '#e6ab4a', '#f4cb78')
        p.mat = 'food#ffffff'
        return q
    for (P, w, s_) in (([(-.115, .02, .036), (-.06, .034, .046), (0, .04, .05), (.055, .034, .045), (.1, .046, .036), (.128, .062, .032)], (.012, .03, .036, .031, .017, .021), 1), ([(-.085, -.008, .058), (-.03, .002, .072), (.03, .006, .071), (.08, -.004, .056), (.108, -.018, .045)], (.012, .027, .029, .02, .012), 7)):
        crust(P, lambda t, a, w=w: np.interp(t, np.linspace(0, 1, len(w)), w)*np.minimum(1, np.minimum(t, 1-t)*11+.25), s_)
        for i in range(26):
            t = g.uniform(.08, .92)
            c = path(P, 40)[int(t*39)]
            r0 = np.interp(t, np.linspace(0, 1, len(w)), w)
            a = g.uniform(.1, math.pi-.1)
            blob(g.uniform(.002, .0045), (c[0], c[1]+r0*math.cos(a), c[2]+r0*.62*math.sin(a)), 'food#eebc62', (1, 1, .7), n=.3, sub=1)
    # chips: square-cut, slightly bent, browned at the ends
    for i in range(44):
        L, w = g.uniform(.045, .078), g.uniform(.0095, .0125)
        with at(g.uniform(-.075, .08), g.uniform(-.072, -.026) if i < 34 else g.uniform(.055, .072), .02+.0078*(i % 34//8), (g.uniform(-8, 8), g.uniform(-9, 9), g.uniform(0, 180))):
            b = g.uniform(-.004, .004)
            p = loft([[(x, y*w/2*k+b*(2*x/L)**2, z*w/2*k) for y, z in rrect(2, 2, .45, 2)] for x, k in ((-L/2, .7), (-L*.46, .96), (-L*.2, 1), (L*.2, .97), (L*.46, .93), (L/2, .66))], 'food', soft=55)
            baked(p, '#eab040', '#f8d068', '#ffe89a', f=60, seed=i)
            p.tint = p.tint*(1-.38*np.clip(np.abs(p.local[:, 0])/(L/2)-.72, 0, 1)*3.5)[:, None]
    # tartare pot, mushy peas, lemon wedge, wooden fork
    with at(.132, -.028, .012, (4, 6, 0)):
        lathe([(0, 0), (.021, 0), (.0225, .002), (.0275, .023), (.0285, .024), (.028, .0255), (.0262, .025), (.021, .004), (0, .004)], m='paper#f6f4ee', seg=56, flute=(28, .022)); q = blob(.0255, (0, 0, .0195), 'food#f4f1d8', (1, 1, .16), n=.2, freq=3, sub=3)
        for i in range(10):
            ball(.0013, (*polar(.02*math.sqrt(i/10), i*2.4)[:2], .0238), 'food#5f8f34', seg=6, rows=4)
    for i in range(46):
        a = i*2.4; q = .026*math.sqrt(i/30)
        ball(.0046, (.108+q*math.cos(a), .075+q*math.sin(a)*.7, .016+.0065*(i < 16)), 'gloss#6d9c36' if i % 3 else 'gloss#82b044', seg=9, rows=6)
    with at(-.1, -.066, .034, (30, 0, 24)):
        n = 15
        A_ = np.linspace(0, math.pi, n)
        loft([[(x, .026*k*math.cos(a), .026*k*math.sin(a)) for a in A_]+[(x, 0, -.001)] for x, k in ((-.024, .15), (-.021, .55), (-.012, .88), (0, 1), (.012, .88), (.021, .55), (.024, .15))][::1], 'gloss#f0cf2c', soft=45)
    with at(.02, -.118, .046, (-10, 6, 74)):
        extr([(-.0045, -.055), (.0045, -.055), (.0038, .01), (.0095, .026), (.0095, .05), (.0062, .052), (.0048, .032), (.0018, .032), (.0018, .053), (-.0018, .053), (-.0018, .032), (-.0048, .032), (-.0062, .052), (-.0095, .05), (-.0095, .026), (-.0038, .01)], .0018, m='wood#dcbc84', plane='xy', b=.0004)


def prawn(R=.036, r=.0125, c=('#d9481f', '#f7a074', '#fbe2cc')):
    """Whole cooked prawn curled on its side: ringed tail, head, legs, feelers and eyes."""
    t = np.linspace(-.35, 3.7, 56)
    P = np.c_[R*np.cos(t), R*.86*np.sin(t), np.full(56, r*.8)]
    p = sweep(P, lambda s, a: r*np.interp(s, [0, .06, .2, .3, .62, .9, 1], [.12, .5, 1.02, 1.0, .82, .42, .3])*(1+.045*np.where(s > .3, np.abs(((s-.3)*9.5) % 1-.5)*2-.5, 0)), 'gloss', 16, col=lambda s, a: ramp(np.where(s < .3, .32+.25*np.sin(s*60), ((s-.3)*9.5) % 1)*.8+.12*np.cos(a), *c), flat=.88, up=(0, 0, 1))
    e = P[-1]
    for k in (-1, 0, 1):
        leaf(r*2.0, r*.95, tuple(e), 'gloss#d9481f', (0, -8, math.degrees(3.7+math.pi/2)+k*30), t=.0006, n=3)
    h = P[0]
    for s in sides():
        ball(r*.2, (P[4][0]+.001, P[4][1]-.002, r*.8+s*r*.5), 'gloss#101010', seg=8, rows=6)
        tube([tuple(P[2]), tuple(P[2]+[.012, -.02, .004*s]), tuple(P[2]+[-.004, -.046, .003*s+.004]), tuple(P[2]+[-.034, -.06, .002])], [.0007, .0005, .0004, .0002], 'gloss#d9481f', 4, 4)
    for k in range(7):
        q = P[10+4*k]
        i = A((-q[0], -q[1], 0))/max(np.hypot(q[0], q[1]), 1e-6)
        tube([tuple(q+i*r*.7), tuple(q+i*r*1.5+[0, 0, .002]), tuple(q+i*r*1.9-[0, 0, r*.5])], [.0011, .0008, .0004], 'gloss#e8683c', 4, 2)


def mussel(L=.03, gape=30, meat=True):
    """Open mussel: two ribbed shells hinged at the back, with a pearly lining."""
    for s in sides():
        with at(rot=(s*gape/2+(0 if s < 0 else 0), 0, 0)):
            def f(u, v, k=1.):
                a = u*TAU
                x, y = math.cos(a), math.sin(a)
                w = .5*(1-.24*x)
                return L*x*v, s*-.0+L*w*(y*v+1)*1.0-L*.5*0, s*L*.42*(1-v**2.2)*k
            q = sheet(lambda u, v: f(u, v), 26, 7, 'gloss', .0006, soft=80)
            paint(q, lambda V: ramp(np.clip(.5+.5*np.sin(np.hypot(V[:, 0]+L*.9, V[:, 1])*900), 0, 1)*.4+np.clip(np.abs(V[:, 2])/(L*.42), 0, 1)*.4, '#0f121c', '#232c46', '#4a5478'))
            sheet(lambda u, v: tuple(A(f(u, v*.95, .9))-[0, 0, s*.0008]), 20, 5, 'gloss#c9cede', .0003, soft=80)
    if meat:
        blob(L*.42, (0, L*.55, 0), 'gloss#e8923a', (1.35, .8, .5), n=.18, freq=3, sub=2); tube([(-L*.45, L*.3, .002), (0, L*.2, .004), (L*.45, L*.32, .002)], .0016, 'gloss#8a4a1c', 6, 4)


@asset('food', 'paella-pan-seafood', FO, 'spanish rice prawn mussels', 26000)
def _():
    lathe([(0, 0), (.165, 0), (.172, .003), (.198, .037), (.2035, .0385), (.2045, .041), (.2015, .0425), (.1965, .0405), (.168, .0065), (0, .0045)], m='steel#8a8c8e', seg=88, soft=40)
    for i in range(46):       # hammered dimples round the wall
        with aim(polar(.1845, i*TAU/46, .019), (math.cos(i*TAU/46), math.sin(i*TAU/46), -.75)):
            ball(.0052, (0, 0, 0), 'steel#7a7c7e', s=(1, 1, .16), seg=9, rows=4)
    for s in sides():
        tube([(s*.196, -.036, .034), (s*.222, -.034, .044), (s*.236, -.018, .051), (s*.238, 0, .053), (s*.236, .018, .051), (s*.222, .034, .044), (s*.196, .036, .034)], .0048, 'enamel#c0281c', 12, 4)
        for y in (-.036, .036):
            for k in (-.007, .007):
                rivet((s*.196, y+k, .031), (s, 0, -.6), .003, 'steel')
    q = blob(.172, (0, 0, .025), 'food', (1, 1, .042), n=.1, freq=5, sub=4)
    paint(q, lambda V: ramp(.5+.5*waves(V, 40, 3), '#e09a28', '#f2b83e'))
    g = np.random.default_rng(2)
    n = 900
    k = np.sqrt(np.arange(n)/n)*.176
    a = np.arange(n)*2.39996
    grains(np.c_[k*np.cos(a), k*np.sin(a), .0315-.006*(k/.178)**3*.4+.0005+g.uniform(0, .0035, n)], .0088, .0018, cols=('#e8a020', '#f8c43c', '#ffe48c'))
    for i in range(6):
        a = i*TAU/6
        with at(*polar(.103, a, .034), rot=(g.uniform(-6, 6), g.uniform(-6, 6), math.degrees(a)+80)):
            prawn()
    for i in range(7):
        a = (i+.5)*TAU/7+.1
        with at(*polar(.148, a, .04), rot=(74, 0, math.degrees(a)+90+g.uniform(-30, 30))):
            mussel(.025, 46)
    for i in range(5):           # squid rings
        a = i*2.4+.6
        with at(*polar(.032+.012*(i % 2), a, .037+.003*(i % 2)), rot=(g.uniform(-22, 22), g.uniform(-22, 22), 0)):
            lathe([(.0085, -.003), (.0125, -.0034), (.0135, 0), (.0125, .0034), (.0085, .003), (.0078, 0), (.0085, -.003)], m='gloss#f1dcc0', seg=26)
    for i in range(9):          # strips of roast pepper
        a = i*TAU/9+.25
        p0 = polar(.066, a, .038)
        d = polar(.024, a+1.2)
        sweep(path([tuple(p0-d), tuple(p0+[0, 0, .004]), tuple(p0+d-[0, 0, .001])], 9), lambda t, q: .0046, 'gloss#c9261a' if i % 3 else 'gloss#3f8f34', 8, up=(0, 0, 1), flat=.3)
    for i in range(38):
        a, r = g.uniform(0, TAU), .165*math.sqrt(g.uniform(.02, 1))
        ball(.0044, (*polar(r, a)[:2], .035), 'gloss#69a336', seg=9, rows=6)
    for i in range(16):
        a, r = g.uniform(0, TAU), .15*math.sqrt(g.uniform(.02, 1))
        herb((*polar(r, a)[:2], .041), .011, i)
    for i in range(4):              # lemon wedges on the rim
        with at(*polar(.172, i*TAU/4+.45, .043), rot=(0, 0, i*90+26)):
            lemon_wedge(.03)
    # serving spoon
    with at(-.03, -.215, .004, (0, 0, 6)):
        spoon(.24, 'wood#a8713c')


def lemon_wedge(r=.03, c='#f1cd2a'):
    """Wedge standing on its rind: length along X, cut faces up."""
    A_ = np.linspace(-math.pi*.82, -math.pi*.18, 11)
    X = ((-1.12, .06), (-1.02, .3), (-.75, .68), (-.4, .92), (0, 1), (.4, .92), (.75, .68), (1.02, .3), (1.12, .06))
    loft([[(x*r, r*k*math.cos(a), r*k*math.sin(a)+r*.98) for a in A_]+[(x*r, 0, r*.98)] for x, k in X], 'gloss'+c, soft=40)
    for s in sides():
        with at(0, 0, r*.98, (0, 0, 0)):
            e = A((0, s*math.cos(math.pi*.18), -math.sin(math.pi*.18)))
            nn = A((0, s*math.sin(math.pi*.18), math.cos(math.pi*.18)))
            def face(k, off, m):
                V = [tuple(A((x*r*k, 0, 0))+e*r*k*(h if h > .06 else .02)*1.0+nn*off+e*r*(1-k)*.35) for x, h in X]+[tuple(e*r*(1-k)*.35+nn*off+[x*r*k, 0, 0]) for x, h in X[::-1]]
                V = A(V)
                m_ = len(X)
                F = [(i, i+1, 2*m_-2-i, 2*m_-1-i) for i in range(m_-1)]
                emit(V, [t for f_ in F for t in ((f_[0], f_[1], f_[2]), (f_[0], f_[2], f_[3]))]+[t[::-1] for f_ in F for t in ((f_[0], f_[1], f_[2]), (f_[0], f_[2], f_[3]))][:0] if s < 0 else [t[::-1] for f_ in F for t in ((f_[0], f_[1], f_[2]), (f_[0], f_[2], f_[3]))], m, soft=80)
            face(.97, .0004, 'food#f8f2cc')
            for i in range(5):       # juicy segments
                x0, x1 = -.92+.37*i, -.92+.37*i+.33
                h = lambda x: float(np.interp(x, [q[0] for q in X], [q[1] for q in X]))
                B = [(x0*.15, .06), (x1*.15, .06), (x1, h(x1)*.84), ((x0+x1)/2, h((x0+x1)/2)*.88), (x0, h(x0)*.84)]
                c0 = np.mean(B, 0)
                hull([tuple(A((x*r, 0, 0))+e*r*y+nn*.0006) for x, y in B]+[tuple(A((x*r, 0, 0))+e*r*y+nn*.0016) for x, y in (A(B)-c0)*.82+c0], 'gem#f8e058')


def spoon(L=.2, m='wood#a8713c', w=.026):
    """Wooden spoon lying along X, bowl at -X."""
    p = sheet(lambda u, v: (-L/2+w*1.35*(1-math.cos(math.pi*v)), (2*u-1)*w*math.sin(math.pi*v)**.7*(1-.12*v), .012-.009*(1-(2*u-1)**2)*math.sin(math.pi*v)**.8), 14, 16, m, .003, soft=75)
    sweep(path([(-L/2+w*2.55, 0, .0125), (-L*.1, 0, .0135), (L*.3, 0, .012), (L/2, 0, .01)], 14), lambda t, a: np.interp(t, [0, .1, .8, 1], [.0085, .0055, .0062, .0042]), m, 12, up=(0, 0, 1), flat=.75)


@asset('food', 'dumplings-bamboo-steamer', FO, 'chinese dim sum bao', 24000)
def _():
    b, b2 = 'wood#cfa565', 'wood#a87c42'

    def rim(z, h=.05, R=.12):
        lathe([(R-.006, 0), (R, 0), (R+.0008, h*.02), (R+.0008, h*.98), (R, h), (R-.006, h), (R-.006, 0)], (0, 0, z), b, 72, soft=30)
        for q in (.09, .82):         # outer hoops with a lashed seam
            lathe([(R+.0008, h*q), (R+.0045, h*q), (R+.0045, h*(q+.1)), (R+.0008, h*(q+.1))], (0, 0, z), b2, 72, soft=30)
        for k in range(3):
            with at(rot=(0, 0, -34+k*120)):
                for i in range(4):
                    box(.0016, .0025, h*.84, (-.008+.0052*i, -R-.0052, z+h*.08), 'rope#7a5628', b=0)
                for q in (.2, .5, .8):
                    box(.022, .0018, .0022, (0, -R-.0064, z+h*q), 'rope#7a5628', b=0)

    def tier(z):
        rim(z)
        for x in np.linspace(-.1, .1, 15):
            L = 2*math.sqrt(.1145**2-x*x)
            box(.0088, L, .0028, (x, 0, z+.012), b, b=.0006)
        for y in (-.045, .045):
            box(2*math.sqrt(.1145**2-y*y), .008, .005, (0, y, z+.0068), b2, b=.001)
    tier(0); tier(.0505)
    # lotus leaf liner with radial folds
    paint(sheet(lambda u, v: (.1085*v*math.cos(u*TAU), .1085*v*math.sin(u*TAU), .0668+.0022*v*math.sin(u*TAU*9)+.002*v**4), 72, 5, 'leaf', .0008, soft=70), lambda V: ramp(.5+.5*np.sin(np.arctan2(V[:, 1], V[:, 0])*18), '#4f7a30', '#86aa52'))
    g = np.random.default_rng(4)

    def bao(p, seed, s=1.):
        n, m_ = 84, 18
        pl = 14
        prof = A(spline([(.004, 0), (.02, .0008), (.0278, .008), (.0275, .0165), (.0205, .026), (.0105, .0325), (.0052, .036), (.0062, .0395), (.0035, .0385), (.0006, .036)], 3))
        R = []
        for i, (r, z) in enumerate(prof):
            t = i/len(prof)
            dp = np.clip((z-.012)/.02, 0, 1)*.13*(1 if t < .85 else .6)
            tw = 1.5*np.clip((z-.014)/.024, 0, 1)**1.4
            a = np.arange(n)*TAU/n
            w = np.abs(np.sin((a*pl)/2))**.7
            q = r*(1+dp*(w-.55))
            R.append(np.c_[q*np.cos(a+tw), q*np.sin(a+tw), np.full(n, z)])
        with at(*p, rot=(0, 0, seed*50), s=s):
            q = loft(R, 'food', soft=85)
            paint(q, lambda V: ramp(.55+.3*waves(V, 60, seed)-.45*np.clip((V[:, 2]-.031)/.006, 0, 1), '#d9c6a0', '#f3e9d4', '#fdf8ec'))
    for i, (x, y) in enumerate([(0, 0)]+[tuple(polar(.068, k*TAU/6+.2)[:2]) for k in range(6)]):
        if i in (2, 5):           # crescent potstickers among the buns
            with at(x, y, .069, (0, 0, i*60+10)):
                for d in (-.0125, .0125):
                    P = path([(-.031, d+.004, .004), (-.016, d-.003, .009), (0, d-.005, .01), (.016, d-.003, .009), (.031, d+.004, .004)], 26)
                    q = sweep(P, lambda t, a: .0115*np.sin(np.pi*np.clip(t, .03, .97))**.55, 'food', 16, up=(0, 0, 1)); baked(q, '#e2c48c', '#f6e6c4', '#fbf2de', f=50, seed=i)
                    q.tint = q.tint*np.clip(.55+(q.local[:, 2]-.0)/.012, .55, 1)[:, None]**[.6, 1, 1.5]
                    e = P+[0, 0, .0095]
                    sheet(lambda u, v: (P[0][0]*.98+(P[-1][0]-P[0][0])*.98*u, float(np.interp(u, np.linspace(0, 1, 26), P[:, 1]))+.0018*math.sin(u*TAU*8)*v, .0125+.007*v*math.sin(math.pi*u)**.4+.004*math.sin(math.pi*u)), 40, 3, 'food#f4e4c2', .0014, soft=80)
        else:
            bao((x, y, .069), i)
    for i in range(12):
        a, r = g.uniform(0, TAU), .09*math.sqrt(g.uniform(.1, 1))
        torus(.0026, .0008, (*polar(r, a)[:2], .0705), 'gloss#5fa036', seg=10, seg2=5)
    # woven lid leaning on the side
    with at(.196, .035, .122, (0, -61, 10)):
        rim(-.022, .026, .122)
        W_ = .0166
        for ax in (0, 1):
            for i in range(-6, 7):
                c = i*.0184
                L_ = math.sqrt(max(1e-6, .1185**2-c*c))
                def strip(u, v):
                    t, q = (2*u-1)*L_, c+(v-.5)*W_
                    z = .005+.011*(1-(t*t+q*q)/.0146)+.0012*math.cos(math.pi*(t/.0184+i+ax))
                    return (t, q, z) if ax else (q, -t, z)
                sheet(strip, max(6, int(L_*230)), 1, 'wood#d4ab68' if ax else 'wood#bb8c4a', .0009, soft=60)
        lathe([(.115, .003), (.121, .001), (.1235, .004), (.121, .007), (.115, .0065)], m=b2, seg=64)
        tube([(-.024, 0, .015), (-.018, 0, .03), (0, 0, .035), (.018, 0, .03), (.024, 0, .015)], .0035, 'rope#8a6430', 9, 5)
    # dip bowl, spoon rest, chopsticks
    with at(-.175, -.075, 0):
        lathe([(0, .002), (.014, .002), (.015, 0), (.019, 0), (.0205, .003), (.031, .012), (.0365, .021), (.036, .0225), (.0345, .0215), (.029, .0135), (.018, .006), (0, .005)], m='ceramic#f1efe6', seg=48)
        lathe([(.0322, .0135), (.0352, .0185), (.0356, .0183), (.0326, .0131)], m='gloss#27508f', seg=48); lathe([(0, .013), (.0285, .013), (.0288, .0133), (0, .0138)], m='gloss#2a0f08', seg=36)
        for i in range(5):
            torus(.0028, .0009, (*polar(.012*math.sqrt(i), i*2.4)[:2], .0141), 'gloss#6fae3a', seg=10, seg2=5)
        for i in range(8):
            ball(.0012, (*polar(.022*math.sqrt(i/8), i*2.4+1)[:2], .014), 'food#f4e8c4', s=(1.7, 1, .7), seg=6, rows=4)
    with at(-.19, .045, 0):
        rbox(.05, .014, .009, m='ceramic#27508f', r=.004)
    for i in range(2):
        e = A((-.198+.016*i, -.03, .0035))
        a = A((-.2+.018*i, .145, .0185))
        rod(tuple(a), tuple(e), .0032, 'gloss#7a1f1a', .0018, 14)
        d = (e-a)/np.linalg.norm(e-a)
        for k in (.0, .012, .018):
            with aim(tuple(a+d*(k+.004)), tuple(d)):
                lathe([(.0031, 0), (.0035, .0004), (.0035, .0026), (.003, .003)], m='gold', seg=14)


@asset('food', 'curry-rice-naan-plate', FO, 'indian thali spicy dinner', 24000)
def _():
    lathe([(0, 0), (.15, 0), (.156, .003), (.168, .018), (.1735, .0205), (.174, .023), (.171, .0242), (.1665, .0222), (.153, .0055), (.148, .0042), (0, .0042)], m='brass', seg=88, soft=40)
    for i in range(54):
        with aim(polar(.1625, i*TAU/54, .0165), (-math.cos(i*TAU/54), -math.sin(i*TAU/54), .9)):
            ball(.0026, (0, 0, 0), 'brass', s=(1, 1, .4), seg=8, rows=4)
    g = np.random.default_rng(8)

    def katori(x, y, r, sauce, kind):
        with at(x, y, .0042):
            h = r*.78
            lathe([(0, .001), (r*.55, .001), (r*.56, 0), (r*.62, 0), (r*.72, h*.16), (r*.93, h*.62), (r*.985, h), (r*1.01, h*1.02), (r, h*1.06), (r*.955, h*1.03), (r*.9, h*.62), (r*.66, h*.14), (0, h*.1)], m='brass', seg=56)
            torus(r*.965, r*.018, (0, 0, h*.8), 'brass', seg=56, seg2=6)
            z = h*.82
            q = sheet(lambda u, v: (r*.94*v*math.cos(u*TAU), r*.94*v*math.sin(u*TAU), z+r*.03*math.sin(u*TAU*3+v*7)*v*(1-v)*2+r*.025*v**8), 44, 8, 'gloss', .0008, soft=80)
            paint(q, lambda V: ramp(.5+.5*waves(V, 1.8/r, int(r*1e4))+.25*waves(V, 6/r, 3), *sauce))
            if kind == 'tikka':
                for i in range(8):
                    a, d = i*2.4, r*.66*math.sqrt(i/8)
                    q = blob(r*.23, (*polar(d, a)[:2], z+r*.05), 'gloss', (1.15, .85, .7), (0, 0, i*40), n=.3, freq=2.5, sub=3); baked(q, '#6a200c', '#b84a18', '#dd7a2c', f=70, seed=i)
                P = path([(r*.7*math.cos(t)*(1-t/9), r*.7*math.sin(t)*(1-t/9), z+r*.03) for t in np.linspace(0, 7.5, 18)], 50)
                tube(P+[0, 0, r*.02], r*.02, 'gloss#f8ead0', 6, 0)
            elif kind == 'palak':
                for i in range(8):
                    a, d = i*2.4+1, r*.68*math.sqrt(i/8)
                    q = rbox(r*.32, r*.3, r*.24, (*polar(d, a)[:2], z-r*.05), 'food', (g.uniform(-14, 14), g.uniform(-14, 14), g.uniform(0, 90)), r=r*.04); baked(S.parts[-1], '#d8a860', '#f6ecd4', '#fdf8ec', f=60, seed=i)
            else:
                for i in range(26):
                    a, d = i*2.4, r*.82*math.sqrt(i/26)
                    ball(r*.075, (*polar(d, a)[:2], z+r*.01), 'gloss#e2a83a', s=(1, 1, .55), seg=9, rows=6)
                for i in range(3):
                    tube([(*polar(r*.4, i*2+.4)[:2], z+.001), (*polar(r*.55, i*2+.8)[:2], z+.004), (*polar(r*.45, i*2+1.2)[:2], z+.002)], [.0016, .0022, .0006], 'gloss#8a1c12', 8, 4)
                for i in range(14):
                    rod((*polar(r*.6*math.sqrt(i/14), i*2.4)[:2], z+.0022), (*(polar(r*.6*math.sqrt(i/14), i*2.4)[:2]+[.003, .001]), z+.0022), .0005, 'food#5a3a1c', seg=5)
            for k in range(4):
                herb((*polar(r*.2, k*1.6+g.uniform(0, 1))[:2], z+r*.12), r*.34, k+int(r*1e3))
    katori(-.088, .066, .05, ('#a8340c', '#d8621a', '#ee9238'), 'tikka')
    katori(.03, .106, .043, ('#27511c', '#4a7c26', '#7aa03c'), 'palak')
    katori(.118, .046, .038, ('#c88414', '#e8b030', '#f6d066'), 'dal')
    # rice mound with saffron grains and whole spices
    q = blob(.056, (-.052, -.052, .0065), 'food#efe6d0', (1.03, .98, .6), n=.05, freq=4, sub=3); q.V[:, 2] = np.maximum(q.V[:, 2], .0046)
    n = 700
    i = np.arange(n)
    k = np.sqrt(i/n)
    a = i*2.39996
    r = .0575*np.sin(k*math.pi/2)
    P = np.c_[-.052+1.05*r*np.cos(a), -.052+r*np.sin(a), .0045+.0355*np.cos(k*math.pi/2)]
    s = g.uniform(size=n) < .16
    grains(P[~s], .0095, .0014, cols=('#e8dcc0', '#fffaf0'), seed=1); grains(P[s]+[0, 0, .0006], .0095, .0014, cols=('#e0941c', '#f4c040'), seed=2)
    with at(-.045, -.055, .0395, (0, 0, 30)):
        for i in range(8):
            leaf(.0085, .0045, (0, 0, .001), 'wood#5a3218', (0, -14, i*45), t=.0014, n=2)
        for i in range(8):
            ball(.0011, (*polar(.0045, i*TAU/8)[:2], .0024), 'gloss#7a4420', s=(1.5, 1, 1), rot=(0, 0, i*45), seg=6, rows=4)
    leaf(.03, .011, (-.09, -.052, .034), 'leaf#7a8a4a', (0, 35, 160), t=.0005)
    # naan: blistered, folded over itself
    def naan(at_, yaw, seed, tilt):
        with at(*at_, rot=(tilt[0], tilt[1], yaw)):
            def f(u, v):
                a = u*TAU
                R = (.082+.012*math.cos(a)+.006*math.cos(3*a+seed))*v
                x, y = R*math.cos(a)*1.15, R*math.sin(a)*.66
                bub = max(0, math.sin(x*95+seed)*math.sin(y*110+seed*2))**1.5
                return x, y, .0045*(1-v**6)+.0045*bub*(1-v**4)+.003*math.sin(x*30)
            q = sheet(f, 52, 13, 'food', .0035, soft=80)
            def col(V):
                b = np.clip(np.sin(V[:, 0]*95+seed)*np.sin(V[:, 1]*110+seed*2), 0, 1)**2
                return ramp(np.clip(.25+.2*waves(V, 40, seed)-.0+b*.75+.2*waves(V, 90, seed+2)*b, 0, 1), '#f6e3b8', '#e6bd7a', '#b06a2a', '#5a2e12')
            paint(q, col)
            for i in range(9):
                herb((g.uniform(-.06, .06), g.uniform(-.03, .03), .011), .006, i+seed, n=2)
    naan((.082, -.068, .017), -28, 1, (0, -4)); naan((.1, -.05, .026), -52, 4, (6, -7))
    with at(-.118, -.004, .0045, (0, 0, 60)):
        lemon_wedge(.017, '#8fbf34')
    for i in range(2):
        tube([(.012+.012*i, -.118, .009), (.03+.012*i, -.128+.004*i, .012), (.052+.01*i, -.132+.006*i, .009)], [.0042, .0044, .0008], 'gloss#c8201a' if i else 'gloss#3f8f2c', 12, 5); tube([(.012+.012*i, -.118, .009), (.004+.012*i, -.113, .014)], .0012, 'leaf#5a8a34', 6, 2)
    for i in range(5):           # red onion rings
        with at(-.012+.008*i, -.113+.006*(i % 2), .006+.0015*i, (g.uniform(-16, 16), g.uniform(-16, 16), 0)):
            lathe([(.0095, -.0012), (.0108, -.0012), (.0108, .0012), (.0095, .0012), (.0095, -.0012)], m='gloss#a0387a', seg=26); lathe([(.0075, -.0011), (.0092, -.0011), (.0092, .0011), (.0075, .0011), (.0075, -.0011)], m='gloss#f0dce8', seg=26)


@asset('food', 'greek-salad-bowl', FO, 'healthy feta olives cucumber', 26000)
def _():
    lathe([(0, .002), (.052, .002), (.053, 0), (.066, 0), (.068, .006), (.105, .026), (.134, .062), (.145, .092), (.1455, .095), (.143, .0965), (.1405, .094), (.129, .063), (.1, .031), (.06, .013), (0, .011)], m='ceramic#f2efe6', seg=88, soft=70)
    prof = lambda z: float(np.interp(z, [.026, .062, .092], [.105, .134, .145]))
    for z0, z1, m in ((.084, .0885, 'gloss#1f4f94'), (.058, .0605, 'gloss#1f4f94')):
        lathe([(prof(z0)+.0002, z0), (prof(z0)+.0006, z0), (prof(z1)+.0006, z1), (prof(z1)+.0002, z1)], m=m, seg=88)
    for i in range(20):              # meander key between the bands
        a = i*TAU/20
        with aim(polar(prof(.072)+.0007, a, .072), (math.cos(a), math.sin(a), -.38)):
            for x0, y0, x1, y1 in ((-.017, -.008, -.017, .007), (-.017, .007, .009, .007), (.009, .007, .009, -.003), (.009, -.003, -.004, -.003), (-.004, -.003, -.004, .002), (-.017, -.008, .023, -.008)):
                box(abs(x1-x0)+.0026, abs(y1-y0)+.0026, .0006, ((x0+x1)/2, (y0+y1)/2, -.0003), 'gloss#1f4f94', b=0)
    g = np.random.default_rng(6)
    blob(.108, (0, 0, .066), 'food#5a8a34', (1, 1, .26), n=.1, sub=3)
    specs = []
    for i in range(64):           # torn lettuce, ruffled
        a = i*2.4
        r = .112*math.sqrt((i+1)/64)
        specs.append((polar(r, a, .074+.012*(1-r/.112)+g.uniform(0, .006)), unit((math.cos(a+g.uniform(-1, 1)), math.sin(a+g.uniform(-1, 1)), g.uniform(.1, .7))), (0, 0, 1), g.uniform(.038, .06), g.uniform(.03, .044), g.uniform(.1, .5), .22))
    blades(specs, cols=('#3f7a24', '#a8d060'), nu=7)
    spots = [polar(.105*math.sqrt((i+.5)/40), i*2.39996+.4) for i in range(40)]
    order = g.permutation(40)
    for j, i in enumerate(order):
        p = spots[i]
        d = np.hypot(*p[:2])
        z = .101-.014*(d/.105)**2+g.uniform(0, .004)
        rot = (g.uniform(-30, 30), g.uniform(-30, 30), g.uniform(0, 360))
        k = j % 5
        with at(p[0], p[1], z, rot):
            if k == 0:             # cucumber slice with seeds
                lathe([(0, -.0026), (.0215, -.0026), (.0222, -.0018), (.0222, .0018), (.0215, .0026), (.0205, .0026), (0, .0022)], m='gloss#2f6a24', seg=36); lathe([(0, .0024), (.0202, .0027), (.0203, .0024), (0, .002)], m='food#d8e8a4', seg=36); lathe([(0, -.0024), (.0202, -.0027), (.0203, -.0024)], m='food#d8e8a4', seg=36); lathe([(0, .003), (.012, .0029), (.0125, .0024), (0, .0022)], m='gem#b8d888', seg=30)
                for s in range(9):
                    ball(.0016, (*polar(.0092, s*TAU/9)[:2], .003), 'gloss#eef0c8', s=(1.7, .8, .4), rot=(0, 0, s*40), seg=7, rows=4)
            elif k == 1:
                q = 1.0
                n_ = 9
                T = np.linspace(-.52, .52, n_)
                loft([[(.028*k_*math.cos(t), .028*k_*math.sin(t), z_) for t in T]+[(.003, 0, z_*.4)] for z_, k_ in ((-.0195, .3), (-.017, .62), (-.01, .9), (0, 1), (.01, .9), (.017, .62), (.0195, .3))], 'gloss#c4241a', soft=40)
                for s in sides():
                    with at(rot=(0, 0, s*29.8)):
                        hull([(.007, s*.0003, -.007), (.007, s*.0003, .007), (.021, s*.0003, .011), (.021, s*.0003, -.011), (.0085, s*.0014, -.005), (.0085, s*.0014, .005), (.0195, s*.0014, .009), (.0195, s*.0014, -.009)], 'gem#e8643c')
            elif k == 2:           # kalamata olive
                lathe([(0, -.0135), (.004, -.0125), (.0088, -.006), (.0096, .001), (.0075, .008), (.003, .0125), (0, .0135)], m='gloss#2c1420', seg=22, sm=1); ball(.0014, (0, 0, -.0132), 'food#8a6a5a', seg=7, rows=4)
            elif k == 3:           # onion rings
                for r_ in (.0225, .0185, .014):
                    lathe([(r_-.0018, -.0016), (r_, -.0017), (r_+.0004, 0), (r_, .0017), (r_-.0018, .0016), (r_-.0018, -.0016)], (0, 0, .0008*r_*100-.001), 'gloss#a23a78', 36); lathe([(r_-.003, -.0013), (r_-.0018, -.0015), (r_-.0018, .0015), (r_-.003, .0013), (r_-.003, -.0013)], (0, 0, .0008*r_*100-.0014), 'gloss#f2e2ec', 36)
            else:
                q = [(x*.0105*g.uniform(.8, 1.1), y*.0105*g.uniform(.8, 1.1), zz*.0085*g.uniform(.8, 1.1)) for x in sides() for y in sides() for zz in sides()]
                rhull(q, 'plaster#f7f3e6', .0022)
    # slab of feta dusted with oregano, oil and a pepper ring
    with at(-.005, -.01, .106, (4, -5, 28)):
        q = rbox(.066, .05, .018, m='plaster#faf6ea', r=.004)
        for i in range(60):
            x, y = g.uniform(-.029, .029), g.uniform(-.021, .021)
            leaf(g.uniform(.0022, .0042), .0016, (x, y, .0184), 'leaf#5f7a34', (0, -6, g.uniform(0, 360)), t=0, n=2)
        for i in range(9):
            ball(.0008, (g.uniform(-.028, .028), g.uniform(-.02, .02), .0184), 'black', seg=5, rows=4)
        t = np.linspace(0, TAU, 40)[:-1]
        tube([(.021*math.cos(a)*(1+.13*math.cos(3*a)), .021*math.sin(a)*(1+.13*math.cos(3*a)), .021) for a in t], .0026, 'gloss#4a9a34', 8, 0, True, flat=1.)
    for s in sides():            # olive-wood servers
        with at(.135, s*.03+.03, .098, (0, -26, s*16)):
            sheet(lambda u, v: (-.055+.06*v, (2*u-1)*.02*math.sin(math.pi*min(1, .12+v*.8))**.6, .005*(2*u-1)**2-.004+.006*v), 14, 10, 'wood#9a6a34', .003, soft=70); sweep(path([(.002, 0, .003), (.05, 0, .006), (.12, 0, .003), (.15, 0, 0)], 14), lambda t, a: np.interp(t, [0, .15, .8, 1], [.0085, .0048, .0062, .004]), 'wood#9a6a34', 12, up=(0, 0, 1), flat=.7)


@asset('food', 'pineapple-tropical', FO+' farming-sim', 'fruit whole spiky', 24000)
def _():
    H = .165
    f = lambda z: .056*(max(0., 1-abs((z-.08)/.09)**2.5))**.5
    lathe([(max(.012, f(z))-.004, z) for z in np.linspace(.0, H, 20)]+[(0, H)], m='gloss#7a4a18', seg=48)
    # eyes in opposing spirals: bulging hexagonal scale with a bract and a spine
    rows, n = 11, 13
    V, F, C = [], [], []
    g = np.random.default_rng(3)
    for j in range(rows):
        z = .010+j*(H-.02)/(rows-1)
        for i in range(n):
            a = (i+(j % 2)/2)*TAU/n
            r = f(z)
            s = max(.42, r/.056)
            sl = math.atan2(f(z-.004)-f(z+.004), .008)
            N = A((math.cos(a)*math.cos(sl), math.sin(a)*math.cos(sl), math.sin(sl)))
            U = A((-math.sin(a), math.cos(a), 0))
            W = np.cross(N, U)
            o = A((r*math.cos(a), r*math.sin(a), z))
            w, h = .0142*s, .0098
            hexa = [(1, 0), (.55, .82), (-.55, .82), (-1, 0), (-.55, -.82), (.55, -.82)]
            base = len(V)
            green = np.clip(.75-z/H*1.0+g.uniform(-.2, .2), 0, 1)
            for k, up, cc in ((1.0, -.0035, 0), (.93, .0012, .3), (.66, .0038, .75), (.3, .0036, .55)):
                for x, y in hexa:
                    V.append(o+U*x*w*k+W*y*h*k+N*up)
                    C.append(lin('#6a3f14')*(1-cc)+cc*(lin('#e0a02e')*green+lin('#8f8a34')*(1-green)))
            V.append(o+N*.0022); C.append(lin('#a8702a'))
            for q in range(3):
                for e in range(6):
                    b, c_ = base+q*6+e, base+q*6+(e+1) % 6
                    F.append((b, c_, c_+6, b+6))
            for e in range(6):
                F.append((base+18+e, base+18+(e+1) % 6, base+24))
            b = len(V)
            for p, cc in ((o-U*w*.42-W*h*.55+N*.003, '#8a7a3a'), (o+U*w*.42-W*h*.55+N*.003, '#8a7a3a'), (o-W*h*.5+N*.0055, '#a89a50'), (o+W*h*.5+N*.0075, '#6a4a1c')):
                V.append(p); C.append(lin(cc))
            F += [(b, b+2, b+3), (b+2, b+1, b+3), (b+1, b, b+3)]
    T = []
    for q in F:
        T += [q] if len(q) == 3 else [(q[0], q[1], q[2]), (q[0], q[2], q[3])]
    p = emit(A(V), T, 'gloss#ffffff', soft=42)
    p.tint = np.clip(A(C), 0, 1)
    lathe([(0, -.004), (.011, -.004), (.014, .002), (.016, .008), (0, .008)], m='wood#a8874c', seg=20)
    # crown: tiers of stiff channelled leaves, saw-edged, arching outward
    specs = []
    for j, (m_, L, up, z, w) in enumerate(((13, .062, .35, H-.006, .017), (13, .085, .75, H, .018), (12, .105, 1.3, H+.004, .018), (10, .12, 2.1, H+.009, .017), (8, .125, 3.6, H+.014, .015), (5, .115, 8, H+.018, .012))):
        for i in range(m_):
            a = (i+.5*(j % 2)+g.uniform(-.12, .12))*TAU/m_
            d = A((math.cos(a), math.sin(a), up))
            specs.append((polar(.017-.002*j, a, z), unit(d), unit((-math.cos(a)*up, -math.sin(a)*up, 1)), L*g.uniform(.9, 1.08), w, .75-.1*j, .02))
    blades(specs, cols=('#2f5a2c', '#7f9f58'), nu=9, thick=.0009)
    lathe([(.0, H-.004), (.021, H-.006), (.017, H+.012), (.01, H+.03), (0, H+.034)], m='leaf#5a7a3a', seg=20)


@asset('food', 'avocado-lemon-halves', FO, 'fruit healthy cut fresh', 22000)
def _():
    # end-grain board with a juice groove and a hanging hole
    o = rrect(.35, .225, .018, 6)
    extr(o, .016, (0, 0, .008), 'wood#6e472a', 'xy', b=.003, holes=[circ(.009, 24, .152, .088)])
    q = A(rrect(.318, .193, .012, 6))
    q = A([p if not (p[0] > .1 and p[1] > .06) else (p[0]-.032, p[1]) for p in q])
    tube(np.c_[q, np.full(len(q), .0163)], .0022, 'wood#4a2c18', 8, 0, True, flat=.3)
    prof = [(-1.0, .0), (-.93, .42), (-.7, .78), (-.35, .98), (0, 1.0), (.35, .87), (.65, .64), (.88, .4), (.97, .22), (1.0, 0)]
    L, W = .056, .037
    def ring_(k, z, n=48):
        a = np.arange(n)*TAU/n
        x = -np.cos(a)
        y = np.interp(x, [p[0] for p in prof], [p[1] for p in prof])*np.sign(np.sin(a))
        # smooth outline by arc fit
        P = np.c_[x*L*k, y*W*k, np.full(n, z)]
        return P
    out = A(spline([(p[0]*L, p[1]*W) for p in prof]+[(p[0]*L, -p[1]*W) for p in prof[-2:0:-1]], 4, True))

    def avocado(pit):
        n = len(out)
        sk = loft([np.c_[out*k, np.full(n, z)] for z, k in ((-.031, .08), (-.0305, .3), (-.027, .56), (-.02, .78), (-.01, .94), (-.002, 1.0), (0, .995))], 'gloss', soft=70)
        # pebbled dark skin
        k = waves(sk.V, 150, 2)
        paint(sk, lambda V: ramp(.45+.4*waves(V, 45, 2)+.2*waves(V, 90, 5), '#141f0f', '#2c3f1a', '#56682c'))
        # flesh: green edge fading to butter, with a bowl for the stone
        c = A((-.012, 0))
        rs, cols = [], []
        for t, zz in ((.985, 0), (.96, .0006), (.9, .0009), (.75, .0009), (.6, .0009), (.45, .0009)):
            rs.append((out*t if t > .8 else (out-c)*t+c*(1-(t-.8)*0), zz))
        rr = .0175
        a = np.arctan2((out-c)[:, 1], (out-c)[:, 0])
        rings = [np.c_[p, np.full(n, z)] for p, z in rs]
        for r_, z in ((rr*1.04, .0009), (rr, 0), (rr*.92, -.007), (rr*.7, -.0125), (rr*.35, -.016), (rr*.03, -.017)):
            if pit and r_ < rr*.9:
                break
            rings.append(np.c_[c[0]+r_*np.cos(a), c[1]+r_*np.sin(a), np.full(n, z)])
        V = np.concatenate(rings)
        F = []
        for i in range(len(rings)-1):
            for j in range(n):
                e = (j+1) % n
                F += [(i*n+j, i*n+e, (i+1)*n+e), (i*n+j, (i+1)*n+e, (i+1)*n+j)]
        p = emit(V, F, 'food#ffffff', soft=60)
        d = np.repeat([0, .06, .24, .6, .8, .95, 1, 1, .9, .85, .82, .8][:len(rings)], n)
        p.tint = np.clip(ramp(d+.05*waves(V, 70, 3), '#5f8a22', '#a9c044', '#dcdc74', '#f0e798'), 0, 1)
        if pit:
            q = ball(.0168, (c[0], 0, .0006), 'gloss', s=(1.0, 1, 1), seg=36, rows=24); paint(q, lambda V: ramp(.5+.45*waves(V*[1, 3, 1], 60, 4), '#4a240e', '#7a4220', '#a86a38'))
    with at(-.088, -.02, .0475, (0, 0, 118)):
        avocado(True)
    with at(-.022, .052, .05, (24, 12, 62)):
        avocado(False)

    def lemon_half(r=.029):
        sk = lathe([(0, -.036), (.0035, -.0355), (.0062, -.0315), (.0145, -.0265), (.0235, -.016), (.0282, -.005), (.029, 0), (.0282, .0006), (0, .0006)], m='gloss', seg=60, sm=1); paint(sk, lambda V: ramp(.55+.5*waves(V, 38, 1), '#e6b41a', '#f3cb28', '#f8d844'))
        lathe([(0, .0006), (.0274, .0006), (.0274, .0011), (0, .0011)], m='food#f8f3d6', seg=52)
        for i in range(9):
            a = i*TAU/9
            B = [(.0032*math.cos(a), .0032*math.sin(a))]+[tuple(polar(.0248-.0012*abs(t)/.3, a+t)[:2]) for t in (-.3, -.24, -.12, 0, .12, .24, .3)]
            B = A(B)
            c = B.mean(0)
            hull([(*p, .0011) for p in B]+[(*((p-c)*.86+c), .0021) for p in B], 'gem#f5dc4e')
            for k in (-.12, .06):
                rod((*polar(.008, a+k*1.4)[:2], .0021), (*polar(.022, a+k)[:2], .0021), .00035, 'gem#fdf0a0', seg=4)
        for i in range(4):
            ball(.0022, (*polar(.0095, i*1.7+.3)[:2], .0022), 'gloss#f2e6bc', s=(1.7, .8, .5), rot=(0, 0, math.degrees(i*1.7+.3)), seg=9, rows=5)
    with at(.072, -.042, .0515, (0, 0, 0)):
        lemon_half()
    with at(.118, .04, .0455, (0, -48, 24)):
        lemon_half()
    with at(.012, -.05, .044, (0, 90, 16)):
        q = lathe([(0, -.045), (.0035, -.0445), (.006, -.0405), (.015, -.034), (.0245, -.02), (.0282, 0), (.0245, .02), (.014, .033), (.006, .038), (.0045, .0405), (0, .041)], m='gloss', seg=52, sm=2); paint(q, lambda V: ramp(.55+.5*waves(V, 38, 1)-.25*np.clip((np.abs(V[:, 2])-.034)*90, 0, 1), '#a8a024', '#efc424', '#f8d844'))
        lathe([(0, .0405), (.003, .0405), (.0026, .0435), (0, .044)], m='wood#6a6a34', seg=10)
    # paring knife
    with at(.075, -.099, .0222, (0, 0, 183)):
        extr([(0, -.0085), (.095, -.0085), (.088, -.002), (.07, .0045), (.04, .008), (0, .0085)], .0016, m='steel', plane='xy', b=.0005); loft([[(x, y*w_, z*.0052) for y, z in rrect(2, 2, .7, 3)] for x, w_ in ((-.09, .006), (-.082, .0098), (-.06, .008), (-.03, .0095), (0, .0085))], 'wood#2c1c14', sm=2)
        for x in (-.02, -.045, -.07):
            for s in sides():
                lathe([(0, 0), (.0024, 0), (.002, .0005), (0, .0006)], (x, 0, s*.0050), 'brass', 12, rot=(0 if s > 0 else 180, 0, 0))
    for i in range(3):
        herb((.03+.012*i, .02-.008*i, .0166), .018, i+3)


@asset('food', 'strawberry-basket-punnet', FO+' farming-sim', 'fruit berries summer red', 30000)
def _():
    # woven chip basket: flared strips over and under uprights, bound rim, hoop handle
    c1, c2 = 'wood#d2ab6c', 'wood#b98c4c'
    ns = 28
    def P(u, z):
        k = 1+.13*z/.09
        q = A(rrect(.2*k, .14*k, .028, 6))
        q = np.r_[q, q[:1]]
        s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]
        t = (u % 1)*s[-1]
        return A((np.interp(t, s, q[:, 0]), np.interp(t, s, q[:, 1])))
    def out(u, z):
        d = P(u+.003, z)-P(u-.003, z)
        return unit((d[1], -d[0]))
    for j in range(4):
        z0 = .009+.0205*j
        def f(u, v, j=j, z0=z0):
            z = z0+.0185*v
            p = P(u, z)+out(u, z)*.0022*math.sin(u*ns*math.pi+math.pi*j)
            return p[0], p[1], z
        sheet(f, 112, 1, c1 if j % 2 else 'wood#dcb87c', .0013, soft=60)
    for i in range(ns):
        u = (i+.5)/ns
        a, b = P(u, 0), P(u, .092)
        n = out(u, .05)
        with at():
            beam((*a, .002), (*b, .092), .0125, .0012, c2, (n[0], n[1], 0))
    box(.196, .136, .005, m='wood#a87c42', b=.001)
    for s, z in ((1, .088), (-1, .088)):
        def f(u, v, s=s):
            p = P(u, z)+out(u, z)*(.0042 if s > 0 else -.0036)
            return p[0], p[1], z-.008+.014*v
        sheet(f, 60, 1, c2, .0014, soft=60)
    t = np.linspace(0, math.pi, 25)
    sweep(np.c_[.113*np.cos(t), np.zeros(25), .06+.125*np.sin(t)**.8], lambda q, a: .0075, c2, 10, up=(0, 1, 0), flat=.22)
    for s in sides():
        rivet((s*.1185, 0, .083), (s, 0, 0), .003, 'brass')

    def berry(p, r, s, seed):
        with at(*p, r, s):
            pr = A(spline([(0, 0), (.0055, .0015), (.0118, .0095), (.0168, .0215), (.0172, .0295), (.0128, .036), (.005, .0372), (0, .0362)], 3))
            q = lathe(list(map(tuple, pr)), m='gloss', seg=22)
            paint(q, lambda V: ramp(np.clip(V[:, 2]/.037*1.1-.1+.12*waves(V, 90, seed), 0, 1)**2.2, '#b80d14', '#cc1a22', '#e8786a'))
            V, F = [], []
            for j in range(7):
                z = .005+.0044*j
                rr = float(np.interp(z, np.maximum.accumulate(pr[:16, 1]), pr[:16, 0]))
                for i in range(9):
                    a = (i+.5*(j % 2))*TAU/9
                    n_ = A((math.cos(a), math.sin(a), 0)); u_ = A((-math.sin(a), math.cos(a), 0))
                    o = n_*rr*1.0+[0, 0, z]
                    b = len(V)
                    V += [o+[0, 0, .0013], o+u_*.0007, o-[0, 0, .001], o-u_*.0007, o+n_*.0007]
                    F += [(b+1, b, b+4), (b+2, b+1, b+4), (b+3, b+2, b+4), (b, b+3, b+4)]
            emit(A(V), F, 'gloss#eec860', soft=20)
            sp = [(polar(.0015, i*TAU/8, .0368), unit((math.cos(i*TAU/8), math.sin(i*TAU/8), .25)), (0, 0, 1), .0155, .0068, 1.0 if i % 2 else .4, .03) for i in range(8)]
            blades(sp, cols=('#3f7f28', '#8fc458'), nu=4); tube([(0, 0, .037), (.001, 0, .044), (.004, .002, .05)], .0009, 'leaf#7ab04a', 5, 2)
    g = np.random.default_rng(9)
    blob(.08, (0, 0, .045), 'gloss#7a1014', (1.1, .74, .45), n=.12, sub=2)
    for i in range(23):
        a = i*2.39996
        q = math.sqrt((i+.5)/23)
        berry((.082*q*math.cos(a), .05*q*math.sin(a), .099+.013*(1-q*q)), (g.uniform(95, 135) if i else 160, g.uniform(-30, 30), math.degrees(a)+90+g.uniform(-60, 60)), g.uniform(.92, 1.15), i)
    berry((.158, -.052, .018), (97, 0, 40), 1.12, 40); berry((.125, -.11, .018), (97, 0, -75), 1.0, 41)
    with at(-.03, -.115, .0015, (0, 0, 20)):        # flower and leaf
        for i in range(5):
            leaf(.013, .012, (0, 0, .003), 'gloss#fbf8f2', (0, -14, i*72), t=.0004, shape=.65)
        ball(.004, (0, 0, .005), 'food#e8c030', s=(1, 1, .6), seg=14, rows=8)
        for k in (-1, 0, 1):
            leaf(.034, .024, (-.008, .004, .001), 'leaf#4a8430', (0, -7, 160+k*46), t=.0004)


@asset('food', 'afternoon-tea-stand', FO+' visual-novel', 'british cakes scones teapot', 34000)
def _():
    P_, G = 'ceramic#f7f3ee', 'gold'

    def fluted(r, z, h=.014):
        n = 96
        a = np.arange(n)*TAU/n
        R = []
        for q, dz in ((.0, .0), (.5, 0), (.62, h*.12), (.85, h*.55), (1.0, h), (1.005, h*1.12), (.985, h*1.1), (.84, h*.72), (.6, h*.3), (.48, h*.24), (.02, h*.22)):
            w = 1+.028*np.cos(a*16)*q**6
            R.append(np.c_[r*max(q, .02)*w*np.cos(a), r*max(q, .02)*w*np.sin(a), z+dz+.0012*np.cos(a*16)*q**6])
        loft(R, P_, soft=75)
        w = 1+.028*np.cos(a*16)
        tube(np.c_[r*w*np.cos(a), r*w*np.sin(a), z+h*1.15+.0008+.0012*np.cos(a*16)], .0019, G, 6, 0, True)
        for i in range(8):       # painted roses on the rim
            c = polar(r*.8, (i+.5)*TAU/8, z+h*.68)
            with at(*c, rot=(0, -14, math.degrees((i+.5)*TAU/8))):
                for k, (q, cc) in enumerate(((.0052, '#e89ab0'), (.0034, '#d86a8a'), (.0018, '#b84468'))):
                    lathe([(0, 0), (q, 0), (q*.9, .0005), (0, .0006)], (0, 0, .0003*k), 'gloss'+cc, 14)
                for s in sides():
                    leaf(.008, .004, (0, s*.004, .0002), 'gloss#5f9a58', (0, -3, s*70), t=0)
        return z+h*.23
    lathe([(0, 0), (.046, 0), (.047, .003), (.04, .007), (.022, .011), (.009, .02), (.006, .028), (.006, .03), (0, .03)], m=G, seg=48, sm=1)
    zz = [fluted(r, z) for z, r in ((.03, .142), (.16, .112), (.28, .082))]
    for z0, z1 in ((.034, .16), (.164, .28), (.284, .352)):
        lathe([(0, z0), (.011, z0), (.0115, z0+.002), (.006, z0+.006), (.0036, z0+.016), (.0036, z0+.4*(z1-z0)), (.0068, z0+.47*(z1-z0)), (.0076, z0+.5*(z1-z0)), (.0068, z0+.53*(z1-z0)), (.0036, z0+.6*(z1-z0)), (.0036, z1-.012), (.009, z1-.003), (.0095, z1), (0, z1)], m=G, seg=26)
    t = np.linspace(-1.35, math.pi+1.35, 30)
    tube(np.c_[.021*np.cos(t), np.zeros(30), .376+.024*np.sin(t)], .0026, G, 10, 0)
    for s in sides():
        tube([(s*.0046, 0, .353), (s*.013, 0, .356), (s*.016, 0, .364), (s*.01, 0, .366)], .0018, G, 8, 4)
    # finger sandwiches with visible fillings
    g = np.random.default_rng(3)
    F_ = (('#8fbf4c', '#d8e8a4'), ('#ee9070', '#f8f0e0'), ('#f4d870', '#fbf4e4'), ('#d88a90', '#f4c248'))
    for i in range(9):
        a = (i+.5)*TAU/9
        with at(*polar(.092, a, zz[0]), rot=(0, 0, math.degrees(a)+90)):
            b = 'food#f3e2bd' if i % 3 else 'food#b98450'
            rbox(.026, .056, .009, (0, 0, .0004), b, r=.002)
            c0, c1 = F_[i % 4]
            p = sheet(lambda u, v: ((u-.5)*.029+.0005*math.sin(v*40), (v-.5)*.06+.0005*math.sin(u*30), .0108+.0008*math.sin(u*17+v*23)), 8, 14, 'gloss'+c0, .0024, soft=60)
            box(.0265, .0565, .0022, (0, 0, .0122), 'food'+c1, b=.0005)
            rbox(.026, .056, .009, (0, 0, .0145), b, r=.002)
    herb((.02, -.055, zz[0]+.001), .014, 2); herb((-.03, -.05, zz[0]+.001), .014, 5)
    # scones split with cream and jam
    for i in range(5):
        a = i*TAU/5+.3
        with at(*polar(.071, a, zz[1]), rot=(0, 0, i*50)):
            q = lathe([(0, 0), (.0205, 0), (.0225, .003), (.0215, .007), (.0232, .011), (.022, .0135), (0, .0135)], m='food', seg=34, sm=1); baked(q, '#b87428', '#dca256', '#f0cd90', f=80, seed=i)
            blob(.0205, (0, 0, .0158), 'food#fdf8ea', (1, 1, .24), n=.22, freq=4, sub=3); blob(.0145, (0, 0, .0192), 'gloss#a8141e', (1, 1, .22), n=.3, freq=3, sub=3)
            with at(.002, .001, .0215, (7, -5, 20)):
                q = lathe([(0, 0), (.021, 0), (.0228, .004), (.0215, .01), (.014, .0145), (0, .0155)], m='food', seg=34, sm=1); baked(q, '#9a5418', '#cc8a38', '#eabf78', f=70, seed=i+9)
    # petits fours: macarons, cupcakes, tart
    for i in range(7):
        a = i*TAU/7
        p = polar(.05, a, zz[2])
        k = i % 3
        with at(*p, rot=(0, 0, math.degrees(a))):
            if k == 0:
                c = ('#e88aa4', '#9ccf98', '#b898d4')[i//3]
                for s in (0, 1):
                    with at(0, 0, .0056+.0076*s, (0 if s else 180, 0, 0)):
                        lathe([(0, -.0002), (.0135, -.0002), (.0145, .0012), (.0138, .0022), (.0145, .003), (.0138, .0068), (.0095, .0092), (0, .01)], m='food'+c, seg=36, sm=1)
                lathe([(0, .0052), (.0128, .0052), (.0134, .0068), (.0128, .0084), (0, .0084)], m='food#fdf2dc', seg=30)
            elif k == 1:
                lathe([(0, 0), (.0105, 0), (.0145, .0135), (.0135, .0135), (0, .012)], m='paper#e8b8c4', seg=56, flute=(20, .07))
                T = np.linspace(0, 1, 54)
                th = T*TAU*3.1
                R_ = .0098*(1-T)**.8
                sweep(np.c_[R_*np.cos(th), R_*np.sin(th), .0155+.0165*T], lambda s, b: .0054*(1-s*.75), 'food#fdeef2', 10); ball(.0034, (0, 0, .034), 'gloss#b8101c', seg=14, rows=9); tube([(0, 0, .037), (.003, .001, .043)], .0005, 'leaf#5a7a34', 5, 2)
            else:
                q = lathe([(0, 0), (.0125, 0), (.0165, .0085), (.0155, .0088), (.012, .003), (0, .003)], m='food', seg=60, flute=(20, .05)); baked(q, '#c08a3c', '#e4b768', '#f2d294', f=90); lathe([(0, .0068), (.0148, .0068), (.0148, .0074), (0, .0078)], m='gloss#f3cf58', seg=28)
                for s in range(5):
                    ball(.0038, (*polar(.0082, s*TAU/5)[:2], .0092), 'gloss#4a3a7a' if s % 2 else 'gloss#c4182a', seg=12, rows=8)
                ball(.0036, (0, 0, .0098), 'gloss#c4182a', seg=12, rows=8); leaf(.007, .004, (0, 0, .013), 'leaf#5f9a3a', (0, -20, 40), t=0)
    # teapot
    with at(.245, -.045, 0, (0, 0, -30)):
        n = 72
        a = np.arange(n)*TAU/n
        pr = A(spline([(.03, 0), (.032, .003), (.029, .006), (.044, .014), (.0575, .032), (.0605, .05), (.053, .071), (.036, .084), (.028, .087), (.029, .09), (.025, .09)], 4))
        loft([np.c_[r*(1+.022*np.cos(a*12)*min(1, max(0, (r-.028)*60)))*np.cos(a), r*(1+.022*np.cos(a*12)*min(1, max(0, (r-.028)*60)))*np.sin(a), np.full(n, z)] for r, z in pr], P_, soft=75)
        torus(.029, .0014, (0, 0, .0895), G, seg=48, seg2=6); torus(.0325, .0013, (0, 0, .003), G, seg=48, seg2=6)
        lathe([(0, .089), (.0265, .0895), (.026, .092), (.018, .1), (.008, .1035), (.0045, .106), (.0062, .11), (.0072, .114), (.005, .1185), (0, .12)], m=P_, seg=44, sm=1); torus(.0262, .001, (0, 0, .0915), G, seg=44, seg2=5); ball(.0032, (0, 0, .121), G, seg=14, rows=8)
        sweep(path([(-.05, 0, .03), (-.072, 0, .04), (-.084, 0, .06), (-.091, 0, .08), (-.105, 0, .092)], 24), lambda t, a: np.interp(t, [0, .25, .6, .9, 1], [.0165, .0125, .0082, .0062, .0075]), P_, 20, up=(0, 1, 0)); torus(.0072, .0011, (-.1045, 0, .0915), G, rot=(0, -48, 0), seg=22, seg2=5)
        sweep(path([(.049, 0, .072), (.068, 0, .085), (.088, 0, .079), (.093, 0, .058), (.08, 0, .037), (.057, 0, .032)], 28), lambda t, a: .0046+.0014*np.sin(np.pi*t), P_, 14, up=(0, 1, 0)); ball(.0035, (.075, 0, .0875), G, seg=12, rows=7)
        for s in sides():
            for k, (x, z, q) in enumerate(((0, .048, .013), (-.018, .04, .0085), (.017, .056, .008))):
                rr = float(np.interp(z, pr[4:, 1][:24], pr[4:, 0][:24]))
                y = math.sqrt(max(1e-6, rr*rr*1.02-x*x))
                with aim((x, -s*y, z), (x, -s*y, .1*(z-.045))):
                    for r_ in range(3):
                        for i in range(5):
                            blob(q*.36*(1-.25*r_), (*polar(q*(.62-.27*r_), i*TAU/5+r_*.6)[:2], q*.12*r_), 'gloss'+('#eeaabc', '#dd7894', '#bf4a6c')[r_], (1.15, 1.15, .32), n=.05, sub=1)
                    for i in range(3):
                        leaf(q*1.25, q*.62, (*polar(q*.7, i*2.1+k)[:2], .0002), 'gloss#6aa262', (0, -10, math.degrees(i*2.1+k)), t=0)
    # cup, saucer, tea and spoon
    with at(-.215, -.09, 0):
        lathe([(0, .001), (.028, .001), (.029, 0), (.032, 0), (.034, .002), (.056, .009), (.0575, .0105), (.055, .0106), (.032, .0045), (.02, .004), (0, .004)], m=P_, seg=60, sm=1); torus(.0572, .0012, (0, 0, .0114), G, seg=56, seg2=5)
        with at(0, 0, .0045):
            lathe([(0, .001), (.015, .001), (.0155, 0), (.018, 0), (.0175, .004), (.024, .011), (.032, .024), (.0365, .038), (.0372, .0388), (.0358, .039), (.031, .0245), (.022, .0115), (0, .007)], m=P_, seg=56, sm=1); torus(.0368, .0009, (0, 0, .0389), G, seg=52, seg2=5)
            q = lathe([(0, .0318), (.0335, .0318), (.0338, .0322), (0, .0322)], m='gloss#9a5318', seg=44); ball(.0045, (.009, .006, .0318), 'gloss#c88a48', s=(2, 1, .2), seg=14, rows=6)
            sweep(path([(.034, 0, .033), (.047, 0, .037), (.054, 0, .029), (.048, 0, .018), (.03, 0, .0155)], 20), lambda t, a: .0024+.0006*np.cos(t*TAU), P_, 10, up=(0, 1, 0))
        with at(.004, -.044, .0112, (4, -4, 12)):
            ball(.0075, (-.024, 0, .001), G, s=(1.4, 1, .28), seg=18, rows=9); sweep(path([(-.015, 0, .001), (0, 0, .003), (.03, 0, .001), (.038, 0, .001)], 14), lambda t, a: np.interp(t, [0, .3, .8, 1], [.0022, .0014, .0026, .0034]), G, 10, up=(0, 0, 1), flat=.5)


# ---- vehicles
VE = 'driving-and-truck-sim open-world-adventure arcade-racer'


@asset('vehicles', 'quad-bike-atv', VE+' rally-and-off-road', 'off road four wheeler', 30000)
def _():
    c, k, f = 'plastic#cf2a1c', 'plastic#1a1b1e', 'enamel#2a2c30'
    for y in (-.62, .62):
        for s in sides():
            with node('wheel_'+'fb'[y > 0]+'lr'[s > 0], s*.44, y, .28):
                tyre(.28, .24, .145, kind='mud', lugs=16); alloy(.145, .24, s, 'steel', 5, False, 4, 'gloss#1a1b1e')
            # wishbones, half shaft in a boot, coil-over
            for z, q in ((.25, .0), (.35, .02)):
                for e in sides():
                    tube([(s*.12, y+e*.14, z+.05), (s*.24, y+e*.09, z+.02), (s*.345, y+q, z)], .013, 'enamel#cf2a1c', 9, 3)
            rod((s*.1, y, .33), (s*.36, y, .285), .013, 'steel'); hose([(s*.12, y, .325), (s*.2, y, .312)], .036, 6); hose([(s*.29, y, .297), (s*.35, y, .287)], .032, 5)
            damper((s*.3, y*.93, .36), (s*.17, y*.86, .66), .032)
            cyl(.1, .012, (s*.33, y, .28), 'darksteel', axis='x', c=True, seg=28)
            # fenders with a rolled edge and flare
            g = fender(y, .28, .4, .42, s*.365, 8 if y > 0 else 35, 145 if y > 0 else 172, c, .012, .24, rr=lambda u: 1+.06*math.sin(u*math.pi))
    # tubular frame and engine
    for s in sides():
        tube([(s*.12, -.78, .36), (s*.15, -.4, .24), (s*.15, .4, .24), (s*.13, .78, .4)], .019, f, 12, 4); tube([(s*.1, -.8, .38), (s*.12, -.62, .72), (s*.13, .1, .66), (s*.13, .82, .72), (s*.12, .84, .5)], .017, f, 12, 4)
        rod((s*.15, -.32, .24), (s*.13, -.3, .7), .015, f); rod((s*.15, .32, .24), (s*.13, .34, .67), .015, f)
    rbox(.26, .42, .2, (0, .0, .25), 'metal#7a7e84', r=.03)
    for s in sides():
        lathe([(0, 0), (.085, 0), (.09, .008), (.085, .022), (.06, .03), (0, .03)], (s*.13, .04, .34), 'metal#9a9ea4', 34, rot=(0, s*90, 0))
        for i in range(6):
            bolt((s*.153, .04+.075*math.cos(i*TAU/6), .34+.075*math.sin(i*TAU/6)), (s, 0, 0), .007, 'steel', washer=False)
    for i in range(9):
        box(.2-.004*abs(i-4), .2, .007, (0, -.08, .455+.017*i), 'metal#9a9ea4', b=.002)
    sweep(path([(.08, -.18, .52), (.15, -.26, .42), (.17, -.1, .28), (.18, .3, .3), (.19, .5, .42)], 24), lambda t, a: .021, 'copper', 12)
    with aim((.2, .46, .46), (0, 1, .1)):
        lathe([(0, 0), (.03, 0), (.055, .03), (.058, .32), (.05, .35), (.025, .355), (.025, .39), (.019, .39), (.019, .34), (0, .34)], m='steel', seg=32)
        for z in (.07, .28):
            torus(.058, .005, (0, 0, z), 'darksteel', seg=30, seg2=6)
    # plastics: nose, tank cover, side panels
    X = shell([(-.98, .1, .62, .7), (-.92, .19, .56, .78, 3, .2), (-.72, .2, .58, .86, 3, .3), (-.45, .165, .62, .93, 2.8, .35), (-.18, .13, .64, .9, 2.8, .3), (.02, .11, .64, .8, 2.8, .2)], c)
    for s in sides():
        decal(X, [(-.86, .7), (-.6, .76), (-.3, .82), (-.1, .83)], [.03, .055, .05, .004], s, k)
        decal(X, [(-.84, .645), (-.55, .69), (-.25, .74), (-.08, .76)], [.012, .02, .018, .003], s, 'plastic#f0ece2')
        lamp((s*.115, -.985, .7), (s*.12, -1, 0), .046, k, ribs=False)
    lathe([(0, 0), (.035, 0), (.037, .012), (.03, .02), (0, .022)], (0, -.42, .925), k, 26)
    # seat
    sb = shell([(-.16, .09, .72, .85), (.0, .12, .7, .83, 2.8, .1), (.3, .15, .69, .82, 3, .1), (.6, .16, .7, .87, 3, .1), (.74, .13, .74, .87)], 'leather#1d1e22')
    for s in sides():
        tube([(s*(sb(y, .775)+.001), y, .775+.03*max(0, y-.3)) for y in np.linspace(-.1, .68, 14)], .0035, 'cloth#cf2a1c', 6, 0)
    X2 = shell([(.62, .16, .6, .74), (.8, .2, .58, .76, 3, .2), (1.0, .15, .62, .74, 3, .2), (1.05, .08, .65, .7)], c)
    box(.22, .02, .045, (0, 1.045, .655), 'gloss#c8121a', b=.006)
    # steering, clocks, levers
    rod((0, -.42, .85), (0, -.34, 1.03), .022, f); tube([(-.4, -.24, 1.05), (-.24, -.3, 1.07), (-.12, -.34, 1.03), (.12, -.34, 1.03), (.24, -.3, 1.07), (.4, -.24, 1.05)], .0125, 'steel', 12, 5); rod((-.13, -.325, 1.065), (.13, -.325, 1.065), .009, 'steel'); rbox(.15, .05, .05, (0, -.335, 1.04), c, r=.015)
    with at(0, -.4, .985, (-38, 0, 180)):
        screen(.12, .075, seed=3, c='#ffb03a')
    for s in sides():
        handlegrip((s*.27, -.288, 1.067), (s*.41, -.236, 1.048)); tube([(s*.25, -.31, 1.07), (s*.28, -.35, 1.07), (s*.4, -.29, 1.05)], .0055, 'steel', 8, 5); rbox(.035, .05, .04, (s*.245, -.3, 1.05), k, r=.008)
        tube([(s*.245, -.33, 1.07), (s*.17, -.5, 1.02), (s*.1, -.5, .9)], .005, 'rubber', 7, 5)
        sheet(lambda u, v, s=s: (s*(.25+.17*u), -.335-.05*math.sin(u*2.6)-.012*math.sin(v*3), 1.0+.1*v), 14, 6, k, .006)      # hand guards
        # foot wells
        rbox(.17, .5, .022, (s*.3, .0, .27), k, r=.008)
        for i in range(7):
            box(.13, .014, .012, (s*.3, -.18+.06*i, .29), 'steel', b=.003)
        extr([(-.3, .27), (.3, .27), (.3, .3), (.24, .42), (.2, .3), (-.2, .3), (-.24, .42), (-.3, .3)], .012, (s*.385, 0, 0), k, 'yz', b=.003)
    # racks and bull bar
    for y0, z0 in ((-.68, .93), (.78, .84)):
        o = rrect(.62, .4, .06, 4, y=y0)
        tube([(x, y, z0) for x, y in o], .011, f, 10, 0, True)
        for x in np.linspace(-.22, .22, 6):
            rod((x, y0-.195, z0), (x, y0+.195, z0), .007, f)
        for s in sides():
            for q in sides():
                tube([(s*.2, y0+q*.12, z0), (s*.18, y0+q*.12, z0-.12), (s*.12, y0+q*.1, z0-.2)], .009, f, 8, 3)
    for x in (-.17, .17):
        tube([(x, -.78, .36), (x, -1.02, .38), (x, -1.06, .5), (x, -1.02, .82), (x*.9, -.86, .92)], .015, f, 10, 4)
    for z, y in ((.44, -1.058), (.72, -1.045)):
        rod((-.24, y, z), (.24, y, z), .014, f)
    rbox(.2, .1, .1, (0, -.95, .39), 'gunmetal', r=.015); torus(.022, .006, (0, -1.09, .46), 'steel', axis='x', seg=18, seg2=6)


@asset('vehicles', 'snowmobile-racing', VE+' skate-and-extreme-sports', 'winter sled snow', 30000)
def _():
    c, k, w = 'carpaint#1f52c8', 'plastic#17181c', 'plastic#eef0f2'
    X = shell([(-1.24, .04, .42, .47), (-1.16, .13, .38, .53, 3, .1, .1), (-.95, .26, .33, .66, 3, .2, .2), (-.65, .31, .32, .8, 3, .3, .25), (-.35, .27, .34, .88, 3, .4, .2), (-.12, .19, .38, .84, 3, .3, .1), (.05, .15, .42, .72, 3, .2)], c)
    for s in sides():
        decal(X, [(-1.05, .46), (-.8, .53), (-.5, .66), (-.2, .74), (0, .68)], [.02, .09, .12, .08, .004], s, w)
        decal(X, [(-1.05, .41), (-.75, .46), (-.4, .57), (-.1, .63)], [.02, .045, .05, .004], s, 'plastic#e03a20')
        for i in range(4):          # side louvres
            y = -.62+.075*i
            with at(s*(X(y, .43)+.001), y, .43, (0, 0, s*90)):
                box(.05, .012, .075, (0, 0, -.03), 'black', (0, 24, 0), b=.004)
        lamp((s*.115, -1.12, .56), (s*.28, -1, .18), .045, k, ribs=False)
    vent(.17, .06, 3, (0, -1.19, .44), k)
    top = lambda y: float(np.interp(y, [-1.24, -1.16, -.95, -.65, -.35], [.47, .53, .66, .8, .88]))
    for s in sides():          # bonnet scoops, stripes and brow over the lamps
        tube([(s*.055, y, top(y)+.004) for y in np.linspace(-1.12, -.72, 12)], .016, w, 8, 0, flat=.3)
        with at(s*.14, -.8, top(-.8)-.028, (28, s*16, 0)):
            rbox(.09, .16, .03, (0, 0, 0), k, r=.012)
            for i in range(4):
                box(.066, .012, .012, (0, -.05+.032*i, .027), 'metal#9aa0a8', (30, 0, 0), b=.002)
    with at(0, -.93, top(-.93)+.003, (32, 0, 0)):
        lathe([(0, 0), (.072, 0), (.072, .006), (0, .007)], m=w, seg=36); text('27', .07, (0, -.03, .0085), 'plastic#17181c', t=.004, rot=(-90, 0, 0))
    # windshield
    sheet(lambda u, v: ((u-.5)*(.44-.18*v**1.5), -.78+.27*v+.25*(2*u-1)**2, .79+.23*v-.07*(2*u-1)**2*(1-v)-.05*(2*u-1)**4*v), 22, 10, 'gem#1c2836', .006, soft=80)
    # tunnel, running boards and seat
    loft([[(x*.2, y, .36+z) for x, z in ((-1, 0), (-1, .2), (-.85, .24), (.85, .24), (1, .2), (1, 0), (.96, 0), (.96, .19), (.82, .225), (-.82, .225), (-.96, .19), (-.96, 0))] for y in (-.1, 1.32)], 'metal#9aa0a8', soft=25)
    for s in sides():
        rbox(.13, 1.02, .016, (s*.262, .5, .352), 'metal#8a9098', r=.005)
        for i in range(13):
            for j in sides():
                lathe([(.008, 0), (.014, .006), (.018, .006), (.02, 0)], (s*.262+j*.03, .05+.075*i, .368), 'steel', 10)
        tube([(s*.325, .02, .36), (s*.345, .4, .372), (s*.325, .99, .362)], .009, k, 8, 5); rbox(.02, .16, .2, (s*.32, -.05, .36), k, r=.008)
    sb = shell([(-.14, .1, .68, .84), (.05, .14, .6, .8, 3, .1), (.5, .16, .59, .77, 3, .1), (.85, .16, .6, .79, 3, .1), (1.02, .12, .64, .78, 3, .1)], 'leather#1b1c20')
    for s in sides():
        tube([(s*(sb(y, .72)+.002), y, .72) for y in np.linspace(-.05, .95, 14)], .004, 'cloth#2f62d8', 6, 0)
    for y in (.3, .62):
        tube([(x, y, .786-.03*(x/.15)**4) for x in np.linspace(-.14, .14, 9)], .003, 'cloth#2f62d8', 6, 0)
    X2 = shell([(.92, .15, .6, .73, 3, .1), (1.15, .18, .6, .74, 3, .15), (1.38, .15, .6, .7, 3, .1), (1.44, .1, .62, .67)], c)
    box(.22, .016, .04, (0, 1.437, .622), 'glow#ff2a22*1.7', b=.005)
    # endless track: belt with lugs, slides and bogie wheels
    e = A(spline([(-.32, .24), (-.18, .06), (.05, .012), (1.12, .012), (1.33, .07), (1.4, .19), (1.3, .31), (1.05, .335), (.2, .335), (-.2, .34)], 5, True))
    q = np.r_[e, e[:1]]
    l = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]
    c_ = e.mean(0)
    n_ = np.array([unit((d[1], -d[0], 0))[:2] for d in np.roll(e, -1, 0)-np.roll(e, 1, 0)])
    if (n_*(e-c_)).sum() < 0:
        n_ = -n_
    V = np.concatenate([np.c_[np.full(len(e), x), e-n_*t] for x, t in ((-.18, 0), (.18, 0), (.18, .016), (-.18, .016))])
    m_ = len(e)
    F = [t for a in range(4) for i in range(m_) for b_, j in (((a+1) % 4, (i+1) % m_),) for t in ((a*m_+i, b_*m_+i, b_*m_+j), (a*m_+i, b_*m_+j, a*m_+j))]
    v0 = V[F[0][1]]-V[F[0][0]]
    nn = np.cross(v0, V[F[0][2]]-V[F[0][0]])
    if nn[1:] @ n_[0] < 0:
        F = [t[::-1] for t in F]
    emit(V, F, 'rubber#1a1b1d', soft=35)
    for i in range(44):
        t = l[-1]*i/44
        a = A([np.interp(t, l, q[:, j]) for j in (0, 1)]); b = A([np.interp((t+.02) % l[-1], l, q[:, j]) for j in (0, 1)])
        with at(0, a[0], a[1], (math.degrees(math.atan2(b[1]-a[1], b[0]-a[0]))+180, 0, 0)):
            for x in ((-.12, 0, .12) if i % 2 else (-.06, .06)):
                box(.085, .012, .032, (x, 0, -.002), 'rubber#1a1b1d', b=.003)
            for x in (-.07, .07):
                box(.03, .02, .008, (x, 0, -.02), 'steel', b=.002)
    for s in sides():
        tube([(s*.09, -.05, .1), (s*.09, .1, .045), (s*.09, 1.1, .045)], .013, 'metal#9aa0a8', 8, 4)
        for y, z, r in ((1.24, .185, .115), (.95, .285, .035), (.55, .285, .035), (.75, .085, .055), (.35, .085, .055), (-.17, .21, .085)):
            with aim((s*.1, y, z), (s, 0, 0)):
                lathe([(0, -.012), (r*.9, -.012), (r, -.008), (r, .008), (r*.9, .012), (r*.8, .005), (r*.35, .006), (r*.3, .016), (0, .016)], m='plastic#2b2d33', seg=30)
                lathe([(0, .012), (r*.18, .012), (r*.16, .024), (0, .024)], m='steel', seg=14)
        damper((s*.05, .3, .09), (s*.05, .62, .32), .026, 'enamel#e03a20'); rod((s*.1, .2, .07), (s*.12, .42, .34), .012, 'steel')
        # front suspension and ski
        for y in (-.93, -.68):
            tube([(s*.2, y, .42), (s*.33, y*.55-.37, .27), (s*.44, -.86, .22)], .014, 'enamel#1f2024', 9, 3); tube([(s*.22, y, .52), (s*.36, y*.5-.42, .4), (s*.43, -.86, .34)], .012, 'enamel#1f2024', 9, 3)
        rod((s*.45, -.88, .1), (s*.425, -.85, .38), .022, 'metal#9aa0a8', seg=16); damper((s*.4, -.83, .3), (s*.22, -.72, .62), .034, 'enamel#e03a20')
        with at(s*.45, 0, 0):
            def ski(u, v):
                y = -1.62+1.32*u
                z = .03+.17*max(0, (.3-u)/.3)**2+.02*max(0, (u-.92)/.08)
                wd = .075*min(1, .35+u*5)*(1-.25*max(0, (u-.85)/.15))
                x = (v-.5)*2
                return x*wd, y, z+.03*abs(x)**5-.018*math.exp(-(x*5)**2)
            sheet(ski, 30, 16, c, .012, soft=60)
            tube([(0, -1.6, .2), (0, -1.5, .235), (0, -1.36, .15), (0, -1.2, .075)], .01, k, 8, 5); rod((0, -1.25, .01), (0, -.45, .01), .006, 'steel', seg=8)
            rbox(.06, .2, .07, (0, -.87, .045), k, r=.012); bolt((s*.032, -.87, .085), (s, 0, 0), .014, 'steel')
        # bars and hand warmers
        tube([(0, -.24, .98), (s*.12, -.24, 1.0), (s*.24, -.18, 1.04), (s*.4, -.1, 1.0)], .012, 'steel', 12, 4); handlegrip((s*.27, -.165, 1.035), (s*.404, -.098, .999)); tube([(s*.24, -.2, 1.045), (s*.28, -.23, 1.04), (s*.39, -.17, 1.0)], .0055, 'steel', 8, 4); rbox(.035, .05, .045, (s*.235, -.19, 1.015), k, r=.008)
    rod((0, -.34, .84), (0, -.24, .98), .02, 'gunmetal'); rbox(.16, .06, .05, (0, -.245, .97), c, r=.018)
    with at(0, -.33, .925, (-34, 0, 180)):
        screen(.17, .08, seed=6)


@asset('vehicles', 'jet-ski-watercraft', VE, 'water scooter beach summer', 30000)
def _():
    c, w, k = 'carpaint#e6c21a', 'carpaint#f2f3f3', 'plastic#17181c'
    # water patch with wake, foam along the hull
    def water(u, v):
        x, y = (u-.5)*2.5, -1.95+v*4.3
        d = math.hypot(x/.55, (y+.1)/1.55)
        z = .13+.03*math.sin(x*4.2+y*2.1)+.02*math.sin(y*5.3-x*3.1)+.012*math.sin(x*11+y*7)
        z += .09*math.exp(-((abs(x)-.55-.24*max(0, y+1.1))/.12)**2)*min(1, max(0, (y+1.5)))
        e = max(abs(u-.5)*2, abs(v-.5)*2)
        return x, y, z*(1-.35*max(0, e-.8)*5) if e < 1 else z*.65
    p = sheet(water, 58, 84, 'gloss', .0, soft=85)
    paint(p, lambda V: ramp(np.clip((V[:, 2]-.1)*6.5+.06*waves(V, 9, 2)+np.clip(1-np.abs(np.abs(V[:, 0])-.52)*9, 0, 1)*(V[:, 1] > -1)*.4*np.clip(.6+waves(V, 11, 4), 0, 1), 0, 1), '#0f5a84', '#1f86a8', '#49b4c4', '#eafaff'))
    lo = p.V
    t = np.linspace(0, 1, 41)
    bot = np.c_[(t-.5)*2.5, np.full(41, -1.95), np.zeros(41)]
    o = np.array([(-1.25, -1.95), (1.25, -1.95), (1.25, 2.35), (-1.25, 2.35)])
    extr(o*.994, .036, (0, 0, .018), 'gloss#0c4a70', 'xy', b=.01)
    for a, b in zip(o, np.roll(o, -1, 0)):          # cut faces of the water block
        n = 60
        L = [(a+(b-a)*i/n) for i in range(n+1)]
        top = [water((q[0]/2.5+.5), (q[1]+1.95)/4.3)[2] for q in L]
        V = [(*q, .035) for q in L]+[(*q, z) for q, z in zip(L, top)]
        F = [t_ for i in range(n) for t_ in ((i, i+1, n+2+i), (i, n+2+i, n+1+i))]
        emit(A(V), F, 'gloss#14608a', soft=60)
    # hull and deck
    H = shell([(-1.52, .02, .5, .56), (-1.42, .12, .36, .6, 3, 0, .3), (-1.15, .29, .2, .62, 3, 0, .5), (-.7, .44, .1, .6, 3, 0, .5), (0, .52, .07, .56, 3.2, 0, .4), (.8, .52, .07, .53, 3.4, 0, .35), (1.3, .49, .09, .52, 3.6, 0, .3), (1.42, .46, .12, .5, 3.6, 0, .3)], w)
    for s in sides():
        tube([(s*(H(y, z)+.006), y, z) for y, z in ((-1.49, .54), (-1.38, .56), (-1.1, .565), (-.7, .55), (0, .515), (.8, .49), (1.38, .475))], .022, k, 10, 5)
        decal(H, [(-1.2, .44), (-.7, .4), (0, .34), (.7, .34), (1.2, .38)], [.02, .09, .12, .09, .02], s, c)
        decal(H, [(-1.05, .34), (-.6, .3), (0, .235), (.6, .24)], [.01, .04, .045, .01], s, k)
        # foot well and tread mat, boarding edge
        rbox(.15, 1.25, .03, (s*.35, .55, .515), 'rubber#33363c', r=.01)
        for i in range(15):
            box(.12, .02, .01, (s*.35, .0+.08*i, .545), 'rubber#24262a', (0, 0, s*18), b=.003)
        rbox(.055, 1.5, .1, (s*.46, .52, .5), c, r=.024)
    D = shell([(-1.4, .06, .56, .6), (-1.2, .2, .54, .7, 3, .2), (-.85, .32, .52, .84, 3, .35), (-.5, .33, .5, .95, 3, .5), (-.25, .25, .5, .98, 3, .4), (.0, .17, .5, .86, 3, .2), (.3, .17, .5, .72, 3, .1), (1.2, .18, .5, .7, 3, .1), (1.36, .15, .5, .62, 3, .1)], c)
    for s in sides():
        decal(D, [(-1.12, .62), (-.8, .7), (-.45, .8), (-.15, .82)], [.01, .07, .09, .004], s, k); decal(D, [(-1.05, .575), (-.7, .62), (-.35, .69), (-.08, .7)], [.01, .03, .035, .004], s, w)
        with at(s*(D(-.62, .6)+.002), -.62, .6, (0, 0, s*82)):
            vent(.2, .07, 3, d=.02)
        # mirrors
        sweep(path([(s*.26, -.62, .9), (s*.33, -.66, .95), (s*.38, -.64, .97)], 10), lambda t, a: np.interp(t, [0, 1], [.02, .03]), c, 12); ball(.055, (s*.4, -.63, .98), c, s=(1.2, .6, .75), seg=22, rows=12); ball(.05, (s*.4, -.603, .98), 'chrome', s=(1.15, .2, .66), seg=20, rows=8)
    sheet(lambda u, v: ((u-.5)*(.42-.12*v), -.74+.26*v+.2*(2*u-1)**2, .905+.17*v-.05*(2*u-1)**2*(1-v)), 20, 8, 'gem#28384a', .006, soft=80)
    # seat in two parts
    sb = shell([(-.2, .1, .82, .97, 3, .1), (.0, .15, .68, .9, 3, .15), (.35, .19, .64, .84, 3, .15), (.58, .18, .66, .9, 3, .15), (.62, .17, .68, .91, 3, .1)], 'leather#202227')
    sb2 = shell([(.63, .17, .68, .92, 3, .1), (.7, .18, .66, .93, 3, .15), (1.0, .18, .66, .93, 3, .15), (1.2, .14, .68, .93, 3, .1)], 'leather#202227')
    for s in sides():
        tube([(s*(sb(y, .78)+.002), y, .78) for y in np.linspace(-.05, .58, 9)], .004, 'cloth#e6c21a', 6, 0); tube([(s*(sb2(y, .8)+.002), y, .8) for y in np.linspace(.66, 1.14, 7)], .004, 'cloth#e6c21a', 6, 0)
    tube([(-.14, 1.2, .72), (-.14, 1.32, .84), (.14, 1.32, .84), (.14, 1.2, .72)], .014, 'steel', 10, 3)
    # handlebar pod
    rod((0, -.34, .95), (0, -.24, 1.05), .034, k); rbox(.2, .09, .07, (0, -.25, 1.03), k, r=.025)
    with at(0, -.4, 1.0, (-36, 0, 180)):
        screen(.15, .075, seed=8)
    for s in sides():
        tube([(s*.07, -.25, 1.07), (s*.2, -.22, 1.09), (s*.38, -.13, 1.06)], .013, 'steel', 12, 4); handlegrip((s*.25, -.197, 1.083), (s*.39, -.126, 1.058)); tube([(s*.22, -.235, 1.09), (s*.26, -.265, 1.085), (s*.37, -.2, 1.06)], .0055, k, 8, 4)
    with aim((0, 1.42, .24), (0, 1, 0)):
        lathe([(.0, 0), (.13, 0), (.135, .015), (.11, .04), (.095, .14), (.08, .14), (.085, .05), (0, .05)], m='gunmetal', seg=36)
    # jet spray
    g = np.random.default_rng(3)
    for i in range(46):
        t = g.uniform(0, 1)**.8
        blob(.02+.055*t*g.uniform(.5, 1), (g.normal(0, .05+.2*t), 1.55+.62*t, .24+.2*math.sin(math.pi*min(1, t*1.15))+g.normal(0, .035)), 'gloss#eaf8fc', (1, 1.2, .9), n=.25, sub=1)


@asset('vehicles', 'roadster-vintage-green', VE, 'classic 1930s convertible car', 36000)
def _():
    c, k, L_ = 'carpaint#123f29', 'chrome', 'leather#7d4524'
    for y in (-1.35, 1.2):
        for s in sides():
            with node('wheel_'+'fb'[y > 0]+'lr'[s > 0], s*.72, y, .36):
                tyre(.36, .13, .255, seg=52)
                torus(.25, .014, m=k, axis='x', seg=52, seg2=8); lathe([(.25, -.05), (.236, -.03), (.236, .03), (.25, .05)], m=k, seg=52, axis='x'); moto_spokes(.24, .11, 44, k, .0028, .2)
                with aim((0, 0, 0), (s, 0, 0)):
                    lathe([(0, -.055), (.05, -.055), (.055, -.045), (.04, -.03), (.04, .035), (.052, .05), (.05, .06), (.03, .066), (.028, .085), (0, .088)], m=k, seg=32)
                    for a in range(2):
                        box(.095, .018, .014, (0, 0, .07), k, (0, 0, 90*a+30), b=.004)
                cyl(.13, .02, (-s*.045, 0, 0), 'darksteel', axis='x', c=True, seg=30)
    # one flowing wing per side: front arch, running board, rear arch
    for s in sides():
        P = path([(0, -1.86, .36), (0, -1.8, .58), (0, -1.6, .775), (0, -1.35, .83), (0, -1.05, .74), (0, -.8, .54), (0, -.58, .36), (0, -.4, .315), (0, .4, .315), (0, .7, .35), (0, .8, .56), (0, .95, .74), (0, 1.2, .81), (0, 1.48, .73), (0, 1.68, .53), (0, 1.76, .34)], 90)
        N = np.gradient(P, axis=0)
        N = np.c_[np.zeros(90), -N[:, 2], N[:, 1]]
        N /= np.linalg.norm(N, axis=1)[:, None]
        def wing(u, v, s=s):
            i = u*89
            p = A([np.interp(i, np.arange(90), P[:, j]) for j in range(3)]); n = A([np.interp(i, np.arange(90), N[:, j]) for j in range(3)])
            q = 2*v-1
            wd = .15*(1-.32*max(0, 1-u*9)-.3*max(0, (u-.9)*10))
            arch = min(1, max(0, (p[2]-.33)*4))
            p = p-n*(.055*abs(q)**2.4*arch+.004)
            return s*(.735+q*wd), p[1], p[2]
        sheet(wing, 88, 12, c, .012, soft=70)
        for v in (0, 1):
            tube([wing(u, v) for u in np.linspace(0, 1, 70)], .009, c, 7, 0)
        for i in range(9):          # running board strips
            box(.012, .8, .006, (s*(.625+.0275*i), .0, .322), 'rubber', b=.002)
        for x in (.6, .872):
            box(.01, .84, .012, (s*x, 0, .32), k, b=.003)
        # inner arch panel joining wing and body
    rbox(.66, 3.4, .13, (0, -.05, .3), 'enamel#1a1c1e', r=.02)
    # bonnet with hinge, louvres and straps
    B = shell([(-1.52, .235, .42, 1.0, 3.2, .35), (-1.3, .26, .42, 1.015, 3.2, .35), (-.9, .33, .42, 1.03, 3.2, .3), (-.52, .4, .42, 1.045, 3.4, .25), (-.36, .43, .42, 1.05, 3.6, .22)], c)
    rod((0, -1.5, 1.001), (0, -.4, 1.052), .006, k)
    for s in sides():
        tube([(s*(B(y, .86)+.001), y, .86) for y in np.linspace(-1.48, -.55, 8)], .005, k, 7, 0)
        for i in range(15):
            y = -1.38+.054*i
            with at(s*(B(y, .68)+.001), y, .68, (0, 0, s*85)):
                with at(rot=(0, 0, 0)):
                    hull([(-.011, .004, -.1), (-.011, .004, .1), (.011, .004, -.1), (.011, .004, .1), (.011, -.011, -.092), (.011, -.011, .092)], c, soft=30)
        for y in (-1.42, -.6):
            tube([(s*(B(y, z)+.004) if z < .95 else s*.12, y, z if z < .95 else B(y, .5)*0+1.012+.02*(y > -1)) for z in (.5, .62, .75, .88)], .012, L_, 8, 3, flat=.35); rbox(.012, .035, .045, (s*(B(y, .6)+.012), y, .58), k, r=.004)
    # radiator shell and slats
    G = A([(-.235, -.27), (.235, -.27), (.25, -.1), (.25, .16), (.2, .27), (.08, .32), (-.08, .32), (-.2, .27), (-.25, .16), (-.25, -.1)])
    G = A(spline(list(map(tuple, G)), 3, True))
    extr(G+[0, .72], .09, (0, -1.56, 0), k, b=.004, holes=[inset(G, .032)+[0, .72]]); extr(inset(G, .03)+[0, .72], .01, (0, -1.55, 0), 'black', b=0)
    for i in range(13):
        x = -.198+.033*i
        h = np.interp(abs(x), [0, .08, .17, .21], [.285, .275, .225, .16])
        box(.009, .02, h+.235, (x, -1.588, .485), k, b=0)
    lathe([(0, 0), (.03, 0), (.032, .012), (.02, .02), (.012, .035), (0, .037)], (0, -1.56, 1.035), k, 24); extr(star(5, .03, .012), .008, (0, -1.56, 1.095), k, b=.002)
    # scuttle, doors, tail around an open cockpit
    sheet(lambda u, v: (.43*math.cos(math.pi*(1-u))*(1+.02*v), -.37+.24*v, .78+.275*math.sin(math.pi*u)**.62*(1+.04*v)), 34, 5, c, .02, soft=60)
    for s in sides():
        def side(u, v, s=s):
            y = -.38+1.42*u
            top = np.interp(y, [-.38, -.18, .05, .35, .7, 1.04], [.96, .92, .79, .77, .86, .97])
            return s*(.435+.035*math.sin(v*math.pi)*math.sin(min(1, u*1.1)*math.pi)-.0*v), y, .4+(top-.4)*v
        sheet(side, 34, 10, c, .022, soft=60); tube([side(u, 1) for u in np.linspace(0, 1, 26)], .019, L_, 10, 0)
        for u0, u1 in ((.15, .55),):          # door shut lines, handle and hinges
            for u in (u0, u1):
                tube([tuple(A(side(u, v))+[s*.012, 0, 0]) for v in np.linspace(.08, .98, 9)], .0025, 'black', 5, 0)
            tube([tuple(A(side(u, .08))+[s*.012, 0, 0]) for u in np.linspace(u0, u1, 9)], .0025, 'black', 5, 0)
        p = A(side(.5, .72)); tube([tuple(p+[s*.012, -.05, 0]), tuple(p+[s*.04, -.04, 0]), tuple(p+[s*.04, .03, -.004])], .007, k, 8, 3)
        lamp((s*.41, -1.62, .83), (0, -1, .02), .118, k); rod((s*.41, -1.57, .72), (s*.41, -1.5, .56), .016, k); lamp((s*.69, -1.62, .8), (0, -1, 0), .035, k, ribs=False)
        rod((s*.5, -1.52, .52), (s*.24, -1.52, .56), .014, k)
    T = shell([(.84, .43, .42, .97, 3.2, .3), (1.0, .43, .41, .97, 3.2, .35), (1.3, .39, .41, .9, 3, .4), (1.6, .3, .42, .74, 3, .4), (1.8, .22, .45, .6, 3, .3)], c)
    for s in sides():
        tube([(s*(T(y, .7 if y < 1.5 else .6)+.002), y, .7 if y < 1.5 else .6) for y in (.95, 1.15, 1.35)], .004, k, 6, 3)
        lathe([(0, 0), (.036, 0), (.038, .02), (.03, .05), (0, .05)], (s*.52, 1.72, .62), k, 24, rot=(-90, 0, 0)); ball(.03, (s*.52, 1.77, .62), 'gloss#c8141a', s=(1, .5, 1), seg=18, rows=10); rod((s*.52, 1.73, .62), (s*.4, 1.66, .5), .01, k)
    # interior
    rbox(.82, 1.2, .03, (0, .25, .42), 'cloth#2a2420', r=.01)
    cushion(.78, .46, .15, (0, .4, .56), L_, tufts=(7, 3))
    with at(0, .72, .82, (76, 0, 0)):
        cushion(.78, .48, .15, m=L_, tufts=(7, 3))
    extr(A(rrect(.82, .2, .06, 4)), .025, (0, -.15, .9), 'walnut', b=.006)
    for x, r in ((.2, .045), (.3, .035), (.08, .035), (-.05, .03)):
        with aim((x, -.135, .905), (0, 1, 0)):
            lathe([(r*.86, 0), (r*1.05, 0), (r*1.05, .01), (r*.9, .014), (r*.86, .006)], m=k, seg=28); cyl(r*.88, .003, (0, 0, .002), 'gloss#f4efe0', seg=24); box(r*.06, r*.8, .002, (0, r*.25, .006), 'black', (0, 0, 40), b=0, c=True)
    with aim((-.2, .08, .88), (0, .82, .57)):
        torus(.165, .0125, (0, 0, 0), 'walnut', seg=46, seg2=10)
        for a in range(4):
            with at(rot=(0, 0, 45+90*a)):
                box(.16, .014, .005, (.08, 0, -.0025), k, b=.001)
        lathe([(0, -.012), (.03, -.012), (.03, .006), (.018, .014), (0, .015)], m='black', seg=24); rod((0, 0, 0), (0, 0, -.36), .013, k)
    tube([(.03, .1, .43), (.03, .08, .6), (.03, .1, .66)], .007, k, 8, 3); ball(.018, (.03, .1, .675), 'black', seg=14, rows=9)
    # folding windscreen, mirror, wiper
    with at(0, -.24, 1.05, (-14, 0, 0)):
        o = rrect(.86, .33, .04, 4, y=.17)
        tube([(x, 0, z) for x, z in o], .011, k, 9, 0, True); extr(inset(o, .006), .006, m='glass', b=0)
        for s in sides():
            rod((s*.43, 0, -.06), (s*.43, 0, .14), .015, k); lathe([(0, -.012), (.022, -.012), (.022, .012), (0, .012)], (s*.445, 0, .03), k, 18, axis='x')
        rod((-.2, -.014, .33), (-.12, -.016, .1), .004, 'black'); rod((-.16, -.02, .02), (-.05, -.02, .28), .0045, 'black')
    ball(.05, (.5, -.3, 1.12), k, s=(1, .45, 1), seg=22, rows=12); rod((.5, -.3, 1.08), (.44, -.26, .98), .007, k)
    # hood folded behind the seats
    for i in range(3):
        sweep(path([(-.4, .93, .95+.028*i), (-.36, 1.05, .975+.03*i), (0, 1.1, .985+.034*i), (.36, 1.05, .975+.03*i), (.4, .93, .95+.028*i)], 24), lambda t, a: .035*(1+.08*np.sin(t*40)), 'canvas#b8a07a', 12, up=(0, 0, 1), flat=.55)
    # spare wheel, bumpers, plate, exhaust
    with at(0, 1.87, .68, (0, 0, 90)):
        tyre(.3, .12, .21, seg=48); torus(.205, .012, m=k, axis='x', seg=44, seg2=7); moto_spokes(.2, .09, 36, k, .0026, .2); lathe([(0, -.05), (.045, -.05), (.05, 0), (.04, .055), (0, .06)], m=k, seg=26, axis='x')
    for y, q in ((-1.98, -1), (2.02, 1)):
        for z in (.36, .43):
            tube([(-.8, y-q*.12, z), (-.66, y-q*.015, z), (0, y, z), (.66, y-q*.015, z), (.8, y-q*.12, z)], .02, k, 12, 6, flat=1.)
        for s in sides():
            tube([(s*.3, y-q*.36, .36), (s*.3, y-q*.12, .37), (s*.3, y, .395)], .014, 'enamel#1a1c1e', 8, 3); rbox(.035, .035, .12, (s*.3, y+q*.01, .335), k, r=.008)
    extr(rrect(.4, .1, .01, 3), .008, (0, -2.01, .52), 'enamel#15171a', b=.002); text('EV 134', .06, (0, -2.0145, .49), 'plastic#e8e4d8', t=.004)
    rod((.26, .3, .29), (.26, 1.98, .29), .022, k, seg=16)


@asset('city', 'garbage-truck-green', 'city-builder driving-and-truck-sim job-simulator', 'waste refuse lorry', 36000)
def _():
    g, g2, d, w, k = 'enamel#2f7d42', 'enamel#25663a', 'gunmetal', 'enamel#eceeee', 'plastic#17181b'
    for s in sides():
        beam((s*.4, -3.0, .74), (s*.4, 2.9, .74), .1, .24, d, (0, 0, 1))
        for y in (-2.1, 1.1, 2.15):
            with at(s*(1.09 if y < 0 else .96), y, .5):
                disc_wheel(.5, .36 if y < 0 else .32, .29, s, 'enamel#d4d6d6', 8, 8)
            if y > 0:
                fender(y, .5, .6, .36, s*.97, 20, 160, k, .02, .1, lip=False, n=16)
        for y in (-2.1, 1.6):
            beam((0, y, .5), (s*.8, y, .5), .16, .16, d, (0, 0, 1))
        # tanks, battery box, side guard, mudflaps
        with at(s*.95, -.75, .66):
            if s > 0:
                lathe([(0, -.42), (.24, -.42), (.26, -.4), (.26, .4), (.24, .42), (0, .42)], m='metal#b4b8bc', seg=40, axis='y')
                for y in (-.25, .25):
                    torus(.264, .012, (0, y, 0), 'darksteel', axis='y', seg=36, seg2=6)
        for z in (.45, .62, .79):
            rbox(.03, .75, .06, (s*1.12, .16, z), 'metal#b4b8bc', r=.01)
        box(.34, .015, .4, (s*.97, 2.83, .18), 'rubber', b=.003)
    # cab: shell, glass standing slightly proud, doors, grille
    o = lambda y0, y1, w_: [(-w_, y0), (w_, y0), (w_+.0, y1), (-w_, y1)]
    def ring_(y0, y1, w_, z, r=.12):
        return np.c_[A(rrect(2*w_, y1-y0, r, 5, y=(y0+y1)/2)), np.full(len(rrect(2, 2, .1, 5)), z)]
    loft([ring_(-3.16, -1.76, 1.13, .56), ring_(-3.2, -1.74, 1.16, .66), ring_(-3.2, -1.74, 1.17, 1.6), ring_(-3.18, -1.74, 1.165, 1.72), ring_(-2.96, -1.74, 1.11, 2.68), ring_(-2.9, -1.76, 1.07, 2.77), ring_(-2.7, -1.85, .9, 2.82)], w, soft=45)
    for s in sides():       # front wheel arch in the cab
        fender(-2.1, .5, .63, .24, s*1.14, -2, 182, k, .025, .05, n=20)
        extr([(-2.1+.61*math.cos(a), .5+.61*math.sin(a)) for a in np.linspace(0, math.pi, 20)], .02, (s*1.165, 0, 0), 'black', 'yz', b=0)
        q = [(-2.93, 1.77), (-1.95, 1.77), (-1.95, 2.52), (-2.79, 2.52)]
        x = lambda z: 1.165-(z-1.72)*.0573
        V = [(s*(x(z)+.012), y, z) for y, z in inset(A(q), .0)]
        hull(V+[(s*(x(z)-.03), y, z) for y, z in q], 'gloss#121a20', soft=20)
        tube([(s*(x(z)+.012), y, z) for y, z in q], .018, k, 8, 0, True)
        for P in ([(-2.99, .75), (-2.99, 1.72), (-2.83, 2.58), (-1.88, 2.58), (-1.88, 1.05)], [(-2.72, .75), (-2.99, .75)]):
            tube([(s*(1.172 if z < 1.72 else x(z)+.004), y, z) for y, z in P], .006, 'black', 5, 0)
        rbox(.03, .16, .035, (s*1.18, -2.02, 1.5), k, r=.01); rbox(.02, .5, .05, (s*1.175, -2.45, 1.32), g, r=.004)
        # steps, mirrors, grab rail, lights
        for i in range(2):
            rbox(.12, .34, .04, (s*1.13, -2.93, .42+.24*i), d, r=.012)
        tube([(s*1.12, -3.02, 2.5), (s*1.32, -3.2, 2.52), (s*1.36, -3.22, 2.4), (s*1.36, -3.22, 1.85), (s*1.17, -3.08, 1.82)], .018, k, 9, 3)
        rbox(.2, .07, .42, (s*1.37, -3.24, 1.95), k, r=.03); box(.16, .01, .34, (s*1.37, -3.2, 1.99), 'chrome', b=.004); rbox(.2, .07, .16, (s*1.37, -3.24, 1.74), k, r=.03)
        tube([(s*1.19, -1.84, 1.25), (s*1.24, -1.84, 1.3), (s*1.24, -1.84, 2.2), (s*1.15, -1.84, 2.25)], .014, 'steel', 9, 2)
        rbox(.34, .06, .22, (s*.93, -3.215, .74), k, r=.03); lamp((s*1.0, -3.235, .85), (0, -1, 0), .075, 'steel'); lamp((s*.83, -3.235, .85), (0, -1, 0), .06, 'steel'); rbox(.05, .05, .12, (s*1.13, -3.2, .8), 'gloss#e8841a', r=.012)
    hull([(sx*a, y, z) for sx in sides() for a, y, z in ((1.0, -3.178, 1.82), (.95, -3.012, 2.55), (1.0, -3.1, 1.82), (.95, -2.93, 2.55))], 'gloss#121a20', soft=20)
    tube([(sx*a, y, z) for sx, a, y, z in ((-1, 1.02, -3.17, 1.8), (1, 1.02, -3.17, 1.8), (1, .97, -3.0, 2.57), (-1, .97, -3.0, 2.57))], .02, k, 8, 0, True)
    for x in (-.55, .15):
        tube([(x, -3.19, 1.79), (x+.05, -3.185, 1.86), (x+.42, -3.08, 2.36)], .009, k, 7, 2)
    extr(rrect(1.5, .62, .06, 4), .03, (0, -3.21, 1.33), k, b=.008)
    for i in range(6):
        box(1.38, .03, .045, (0, -3.23, 1.08+.09*i), 'metal#9aa0a4', (22, 0, 0), b=.006)
    extr(circ(.1, 36), .02, (0, -3.25, 1.33), g, b=.004); extr(star(3, .075, .03), .012, (0, -3.262, 1.33), 'chrome', b=.003)
    rbox(2.34, .16, .34, (0, -3.2, .42), k, r=.05); rbox(.5, .02, .13, (0, -3.285, .53), 'plastic#e8e6dc', r=.004); text('CITY 27', .08, (0, -3.297, .555), 'black', t=.005)
    for x in np.linspace(-.8, .8, 5):
        rbox(.12, .1, .05, (x, -2.72, 2.8), 'glow#ffa02a*1.4' if abs(x) > .5 else 'gloss#d87a1a', r=.015)
    rbox(1.3, .2, .05, (0, -2.4, 2.81), k, r=.02)
    for s in sides():
        lathe([(0, 0), (.09, 0), (.09, .03), (.075, .04), (.07, .13), (.045, .16), (0, .165)], (s*.5, -2.4, 2.85), 'glow#ff9a1a*1.8', 28)
    tube([(.75, -1.63, .8), (.75, -1.63, 2.75), (.75, -1.6, 2.95), (.75, -1.5, 3.02)], .055, 'chrome', 16, 3); rbox(.22, .16, .7, (.75, -1.63, 1.3), 'steel', r=.05)
    # compactor body: barrel-sided box with pressed ribs
    B = lambda y, k_=0: [(-1.17-k_, y, 1.0), (-1.2-k_, y, 1.6), (-1.18-k_, y, 2.75), (-1.02-k_, y, 3.12), (-.8, y, 3.2+k_), (.8, y, 3.2+k_), (1.02+k_, y, 3.12), (1.18+k_, y, 2.75), (1.2+k_, y, 1.6), (1.17+k_, y, 1.0), (1.05, y, .9-k_*.5), (-1.05, y, .9-k_*.5)]
    loft([B(-1.42), B(1.95)], g, soft=35)
    for i in range(7):
        y = -1.36+.54*i
        loft([B(y-.05, .035), B(y+.05, .035)], g2, soft=30)
    for s in sides():
        rbox(.05, 3.24, .1, (s*1.2, .28, 1.0), 'metal#9aa0a4', r=.015)
        for i in range(12):
            box(.004, .12, .05, (s*1.2265, -1.25+.28*i, 1.025), 'gloss#e8c020' if i % 2 else 'gloss#c8281c', b=0)
        extr(rrect(1.5, .78, .05, 4, x=.27, y=2.15), .012, (s*1.243, 0, 0), 'enamel#eceeee', 'yz', b=.003)
        with at(s*1.252, .27, 2.17, (0, 0, s*90)):
            for q in range(3):
                with at(rot=(0, q*120, 0)):
                    extr([(-.1, .13), (.05, .13), (.05, .095), (.13, .155), (.05, .215), (.05, .18), (-.1, .18)], .01, (-.0, 0, 0), g, b=.002)
        for z in (1.45,):
            rbox(.03, .5, .03, (s*1.235, -.55, z), 'steel', r=.01)
    # tailgate hopper with side cheeks, packer blade and rams
    for s in sides():
        extr([(1.96, .8), (3.1, .72), (3.3, .95), (3.3, 1.45), (2.95, 2.45), (2.55, 3.1), (1.96, 3.18)], .1, (s*1.13, 0, 0), g, 'yz', b=.03)
        tube([(s*1.19, y, z) for y, z in ((2.06, .92), (3.04, .84), (3.2, 1.02), (3.2, 1.42), (2.87, 2.38), (2.5, 2.99), (2.06, 3.06))], .022, g2, 7, 0, True)
        rod((s*1.23, 2.12, 2.85), (s*1.23, 2.62, 1.95), .055, 'enamel#e8b020', seg=20); rod((s*1.23, 2.62, 1.95), (s*1.23, 2.9, 1.45), .03, 'chrome', seg=16)
        for y, z in ((2.12, 2.85), (2.9, 1.45)):
            cyl(.07, .12, (s*1.22, y, z), 'steel', axis='x', c=True, seg=22)
        hose([(s*1.25, 2.1, 2.7), (s*1.29, 2.2, 2.3), (s*1.26, 2.45, 2.1)], .018, 24)
        rbox(.12, .05, .34, (s*1.13, 3.31, .98), k, r=.02); [lathe([(0, 0), (.045, 0), (.045, .02), (0, .03)], (s*1.13, 3.335, z), 'gloss'+m, 20, rot=(-90, 0, 0)) for z, m in ((1.06, '#c8141a'), (1.15, '#e8841a'), (1.24, '#c8141a'))]
        rbox(.34, .34, .05, (s*.86, 3.42, .46), 'metal#9aa0a4', r=.012); rod((s*.86, 3.3, .5), (s*.86, 3.25, .78), .03, d); tube([(s*1.13, 3.31, 1.5), (s*1.13, 3.42, 1.55), (s*1.13, 3.3, 1.95), (s*1.13, 3.14, 2.0)], .018, 'enamel#e8c020', 9, 2)
    extr([(1.96, 3.16), (2.55, 3.08), (2.92, 2.5), (2.85, 2.44), (2.5, 2.98), (1.96, 3.06)], 2.2, (0, 0, 0), g, 'yz', b=.015)
    extr([(2.0, .82), (3.1, .74), (3.28, .95), (3.28, 1.1), (3.2, 1.1), (3.18, .98), (3.06, .84), (2.0, .9)], 2.2, (0, 0, 0), g2, 'yz', b=.015)
    box(2.16, .04, 2.1, (0, 2.0, .95), 'enamel#1d2a22', b=0)
    extr([(2.75, 2.42), (2.82, 2.36), (2.5, 1.75), (2.62, 1.35), (2.52, 1.32), (2.36, 1.75)], 2.1, (0, 0, 0), 'metal#8a9094', 'yz', b=.02)
    for i in range(9):
        box(.24, .03, .13, (-.96+.24*i, 3.3, .98), 'gloss#e8c020' if i % 2 else 'black', b=0)
    gg = np.random.default_rng(4)
    for i in range(9):            # sacks in the hopper
        q = blob(gg.uniform(.16, .24), (-.85+.21*i, 2.85+gg.uniform(-.1, .1), 1.08+gg.uniform(0, .12)), 'gloss'+pick('#1c1e22', '#24272c', '#3a5a8a'), (1, .9, .9), n=.35, freq=3, sub=3)


@asset('vehicles', 'motor-scooter-mint', VE+' life-sim', 'italian moped retro city', 32000)
def _():
    c, k, L_ = 'carpaint#7cc9ae', 'chrome', 'leather#8a4a2a'
    for y, n in ((-.62, 'wheel_front'), (.55, 'wheel_back')):
        with node(n, 0, y, .22):
            tyre(.22, .095, .13, seg=44)
            for s in sides():
                lathe([(.128, .0), (.136, s*.03), (.13, s*.04), (.115, s*.03), (.1, s*.012), (.07, s*.016), (.045, s*.03), (.04, s*.045), (0, s*.047)][::s], m=c, seg=44, axis='x')
                torus(.131, .005, (s*.038, 0, 0), k, axis='x', seg=40, seg2=6)
                for i in range(5):
                    bolt((s*.018, .078*math.cos(i*TAU/5), .078*math.sin(i*TAU/5)), (s, 0, 0), .009, 'steel', washer=False)
    # front guard, fork, badge
    f = lambda u, v: (.072*math.sin((v-.5)*2.9), -.62+(.262-.03*(1-math.cos((v-.5)*2.9)))*math.cos(math.radians(28+160*u)), .225+(.262-.035*(1-math.cos((v-.5)*2.9)))*math.sin(math.radians(28+160*u)))
    sheet(f, 30, 14, c, .009, soft=75)
    for v in (0, 1):
        tube([f(u, v) for u in np.linspace(0, 1, 26)], .0075, k, 7, 0)
    tube([(0, -.68, .492), (0, -.77, .47), (0, -.84, .39)], .009, k, 9, 4); ball(.012, (0, -.68, .497), k, s=(1, 1.6, 1), seg=12, rows=8)
    sweep(path([(.075, -.62, .22), (.085, -.6, .32), (.05, -.55, .46), (0, -.52, .58), (0, -.45, .92)], 22), lambda t, a: .021, 'metal#b4b8bc', 14)
    damper((.09, -.575, .25), (.075, -.52, .43), .022, 'steel')
    # leg shield: curved panel with rolled chrome edge and glovebox
    def shield(u, v):
        x = 2*u-1
        wd = .2+.05*math.sin(min(1, v*1.15)*math.pi)-.045*max(0, v-.8)*5
        return x*wd, -.385-.115*v-.05*(1-x*x)+.03*x**4, .275+.6*v+.02*(1-x*x)*(v > .5)*(v-.5)*2
    sheet(shield, 26, 18, c, .012, soft=75)
    tube([shield(0, v) for v in np.linspace(0, 1, 14)]+[shield(u, 1) for u in np.linspace(.06, .94, 12)]+[shield(1, v) for v in np.linspace(1, 0, 14)], .0085, k, 8, 0)
    sweep(path([(0, -.455, .3), (0, -.49, .5), (0, -.53, .7), (0, -.545, .84)], 16), lambda t, a: np.interp(t, [0, .5, 1], [.03, .045, .04]), c, 18, flat=.55, up=(0, 1, 0))
    for i in range(6):
        box(.05-.003*i, .012, .008, (0, -.522-.007*i, .54+.025*i), k, (-10, 0, 0), b=.002)
    with at(0, -.425, .66, (11, 0, 180)):
        rbox(.3, .07, .17, (0, -.03, -.08), c, r=.03); rbox(.24, .012, .12, (0, -.07, -.055), c, r=.005); lathe([(0, 0), (.011, 0), (.01, .006), (0, .007)], (0, -.077, .035), k, 16, rot=(90, 0, 0))
    # floor with rubber strips
    sheet(lambda u, v: ((u-.5)*(.36+.03*math.sin(v*3.1)), -.39+.52*v, .27-.03*math.sin(math.pi*min(1, v*1.3))+.012*(2*u-1)**4), 14, 14, c, .014, soft=60)
    for i in range(6):
        tube([(-.125+.05*i, y, .285-.03*math.sin(math.pi*min(1, (y+.39)/.52*1.3))) for y in np.linspace(-.33, .08, 8)], .007, 'rubber', 7, 0, flat=.8)
    # body: tunnel under the seat and swelling side cowls
    B = shell([(.06, .1, .27, .5, 3, .1), (.14, .13, .27, .64, 3, .1), (.3, .145, .28, .68, 3, .1), (.6, .13, .3, .69, 3, .15), (.8, .1, .34, .64, 3, .2), (.9, .055, .38, .56, 3, .1)], c)
    for s in sides():
        def cowl(u, v, s=s):
            a = u*TAU
            r = v
            x = .245*math.sqrt(max(0, 1-r**2.3))
            y = .47+.36*r*math.cos(a)*(1+.0*math.sin(a))
            z = .455+.0*r+(.175 if math.sin(a) > 0 else .17)*r*math.sin(a)-.05*r*math.cos(a)
            return s*max(.05, x), y, z
        sheet(cowl, 48, 14, c, .008, soft=80)
        for i in range(5):
            box(.012, .055, .007, (s*.241, .55+.012*i, .5-.022*i), 'black', (-8, 0, 0), b=.002)
        sweep(path([(s*.246, .22, .47), (s*.252, .38, .47), (s*.248, .52, .435) ], 14), lambda t, a: .006*np.sin(np.pi*np.clip(t, .05, .95))+.001, k, 8)
        with at(s*.232, .34, .54, (0, 0, s*90)):
            text('EVA', .04, (0, -.024, -.02), k, t=.012)
    # seat with piping and springs, chrome grab strap
    S_ = shell([(.05, .07, .705, .76, 3, .1), (.12, .12, .69, .79, 3, .15), (.35, .135, .685, .785, 3, .15), (.42, .135, .685, .775, 3, .15), (.6, .13, .69, .81, 3, .15), (.75, .1, .7, .8, 3, .1), (.79, .05, .72, .77, 3, .1)], L_)
    for s in sides():
        tube([(s*(S_(y, .705)+.002), y, .705) for y in np.linspace(.08, .76, 18)], .005, 'leather#ead9b8', 7, 0)
    tube([(-.14, .41, .7), (-.13, .41, .775), (0, .41, .79), (.13, .41, .775), (.14, .41, .7)], .011, 'leather#5a2c18', 8, 4, flat=.4)
    for i in range(6):
        for y0 in (.14, .47):
            tube([(x, y0+.042*i, .792-.07*(x/.13)**4+(.012 if y0 > .4 else 0)) for x in np.linspace(-.1, .1, 7)], .0016, 'leather#5a2c18', 5, 0)
    # headset: nacelle, lamp, clock, bars, levers, mirrors
    shell([(-.62, .05, .905, 1.0), (-.6, .066, .89, 1.015, 2.6), (-.52, .075, .885, 1.02, 2.6), (-.43, .06, .9, .99, 2.6), (-.38, .02, .93, .96, 2.6)], c, n=28)
    lamp((0, -.622, .953), (0, -1, 0), .058, k); lathe([(0, 0), (.034, 0), (.036, .006), (.03, .01), (0, .009)], (0, -.485, 1.012), k, 28); cyl(.028, .002, (0, -.485, 1.0215), 'gloss#f2efe2', seg=26); box(.003, .022, .001, (.003, -.482, 1.0236), 'gloss#c8201a', (0, 0, 24), b=0)
    for s in sides():
        sweep(path([(s*.05, -.5, .95), (s*.14, -.47, .965), (s*.24, -.43, .97)], 10), lambda t, a: np.interp(t, [0, 1], [.03, .018]), c, 14); handlegrip((s*.235, -.432, .97), (s*.35, -.385, .965), .0165, 'rubber#e8dfc8'); tube([(s*.19, -.475, .965), (s*.23, -.49, .963), (s*.34, -.45, .95)], .005, k, 8, 4); ball(.007, (s*.342, -.449, .95), k, seg=10, rows=6)
        tube([(s*.17, -.46, .98), (s*.19, -.5, 1.1), (s*.24, -.52, 1.19)], .0045, k, 8, 4)
        with aim((s*.245, -.52, 1.215), (0, 1, .05)):
            lathe([(0, -.022), (.03, -.018), (.05, -.004), (.053, .004), (.049, .006), (0, .004)], m=k, seg=36)
        tube([(s*.15, -.49, .945), (s*.09, -.58, .88), (s*.03, -.55, .75)], .0045, 'rubber', 6, 4)
        ball(.018, (s*.115, .8, .6), 'gloss#e8841a', s=(1.1, 1, 1), seg=14, rows=9)
    # tail: lamp, plate, rack with a strapped case
    rbox(.07, .04, .06, (0, .88, .5), k, r=.012); rbox(.06, .03, .048, (0, .9, .506), 'gloss#c8121a', r=.01)
    with at(0, .885, .38, (-10, 0, 180)):
        extr(rrect(.17, .12, .012, 3), .006, m='plastic#f0eee4', b=.0015); text('RM 58', .036, (0, -.004, -.018), 'black', t=.003)
    for s in sides():
        tube([(s*.08, .72, .66), (s*.1, .86, .72), (s*.1, 1.12, .725)], .008, k, 9, 4); rod((s*.09, 1.08, .725), (s*.06, .84, .55), .007, k)
    for i in range(6):
        rod((-.1, .87+.05*i, .726), (.1, .87+.05*i, .726), .0055, k, seg=8)
    rbox(.29, .24, .19, (0, .985, .733), L_, r=.022)
    for i in sides():
        for j in sides():
            for z in (.735, .905):
                rbox(.035, .035, .02, (i*.13, .985+j*.105, z-.002), 'brass', r=.007)
        rbox(.026, .25, .2, (i*.07, .985, .728), 'leather#4c2513', r=.006); rbox(.03, .01, .03, (i*.07, .857, .84), 'brass', r=.003)
    tube([(-.04, .858, .845), (-.035, .835, .85), (.035, .835, .85), (.04, .858, .845)], .006, 'leather#4c2513', 8, 3)
    box(.293, .243, .004, (0, .985, .87), 'leather#4c2513', b=0)
    # engine side, exhaust, stand, kick start
    rbox(.12, .2, .14, (.06, .55, .16), 'metal#9aa0a4', r=.03)
    for i in range(6):
        box(.03, .15, .006, (.125, .55, .185+.018*i), 'metal#9aa0a4', b=.001)
    with aim((.12, .42, .13), (.05, 1, .06)):
        lathe([(0, 0), (.02, 0), (.042, .03), (.044, .3), (.035, .34), (.018, .345), (.018, .42), (.013, .42), (.013, .34), (0, .34)], m=k, seg=28)
    tube([(-.05, .18, .24), (-.09, .15, .13), (-.1, .13, .02), (-.17, .13, .012)], .011, 'steel', 9, 3); tube([(.13, .4, .27), (.19, .36, .29), (.2, .3, .36)], .009, k, 9, 4); knurl(.013, .06, (.21, .3, .365), 'rubber', 14, 'x')


@asset('vehicles', 'tuk-tuk-auto-rickshaw', VE+' job-simulator', 'asian taxi three wheeler street', 34000)
def _():
    y_, g, k = 'enamel#e8b41c', 'enamel#1f6b45', 'plastic#17181b'
    with node('wheel_front', 0, -1.15, .24):
        disc_wheel(.24, .13, .14, 1, y_, 6, 4)
    for s in sides():
        with at(s*.56, .75, .25):
            disc_wheel(.25, .14, .14, s, y_, 6, 4)
    # front fork and guard
    fender(-1.15, .24, .31, .19, 0, 12, 178, y_, .01, .3)
    for s in sides():
        tube([(s*.095, -1.15, .24), (s*.1, -1.13, .5), (s*.05, -1.05, .72)], .018, 'steel', 10, 3); damper((s*.1, -1.1, .3), (s*.08, -1.05, .56), .026, 'enamel#c8281c')
    # nose cowl: narrow snout widening to the body
    N = shell([(-1.44, .12, .6, .98, 3, .2), (-1.38, .2, .52, 1.03, 3, .2), (-1.15, .32, .5, 1.05, 3.2, .15), (-.9, .46, .42, 1.04, 3.6, .1), (-.72, .56, .34, 1.02, 4, .06), (-.66, .58, .33, 1.01, 4, .05)], g)
    for s in sides():
        decal(N, [(-1.36, .82), (-1.1, .84), (-.85, .85), (-.68, .85)], [.05, .09, .1, .1], s, y_)
        for i in range(5):
            with at(s*(N(-.95+.045*i, .6)), -.95+.045*i, .6, (0, 0, s*72)):
                box(.02, .012, .14, (0, 0, -.07), 'black', b=.003)
        ball(.03, (s*.47, -.95, .86), 'gloss#e8841a', s=(1, 1, .8), seg=16, rows=10)
    lamp((0, -1.44, .84), (0, -1, 0), .085, 'chrome')
    extr(circ(.05, 26), .012, (0, -1.45, .69), 'chrome', b=.003); tube([(-.3, -1.28, .5), (-.16, -1.52, .5), (.16, -1.52, .5), (.3, -1.28, .5)], .018, 'chrome', 10, 4)
    # floor pan, flanks and rear bodywork
    rbox(1.14, 1.9, .1, (0, .25, .3), g, r=.03); rbox(.96, .55, .015, (0, -.45, .4), 'rubber', r=.004)
    for i in range(8):
        box(.9, .016, .01, (0, -.67+.06*i, .414), 'rubber#2c2e32', b=.003)
    for s in sides():
        o = [(.04, .34), (.42, .34)]+[(.75+.33*math.cos(a), .3+.33*math.sin(a)) for a in np.linspace(math.pi-.15, .15, 12)]+[(1.2, .34), (1.2, 1.0), (.24, 1.0), (.1, .92), (.04, .74)]
        extr(o, .06, (s*.59, 0, 0), g, 'yz', b=.015); fender(.75, .3, .345, .14, s*.62, -4, 184, y_, .012, .08, n=20)
        extr([(.1, .78), (1.19, .78), (1.19, .88), (.12, .88)], .012, (s*.624, 0, 0), y_, 'yz', b=.003)
        with at(s*.631, .52, .905, (0, 0, s*90)):
            text('TAXI', .07, (0, -.0, -.005), 'plastic#f0ece0', t=.012)
        rod((s*.62, .06, 1.01), (s*.62, 1.18, 1.01), .017, 'chrome')
        # posts and roof frame
        tube([(s*.54, -.72, 1.0), (s*.53, -.62, 1.5), (s*.52, -.55, 1.82)], .02, k, 10, 3); rod((s*.6, .1, 1.0), (s*.56, .1, 1.84), .017, k); rod((s*.6, 1.16, 1.0), (s*.56, 1.13, 1.82), .018, k)
        tube([(s*.56, -.62, 1.8), (s*.57, .1, 1.84), (s*.56, 1.16, 1.8)], .014, k, 9, 4)
        # mirrors, tail lamps, step
        tube([(s*.56, -.78, 1.05), (s*.68, -.86, 1.14), (s*.7, -.86, 1.2)], .009, 'chrome', 8, 4); rbox(.1, .035, .15, (s*.7, -.865, 1.19), 'chrome', r=.016); box(.08, .004, .125, (s*.7, -.846, 1.2025), 'gloss#aebcc4', b=.001)
        rbox(.1, .03, .17, (s*.5, 1.21, .56), k, r=.01); [lathe([(0, 0), (.034, 0), (.034, .012), (0, .02)], (s*.5, 1.225, z), 'gloss'+m, 20, rot=(-90, 0, 0)) for z, m in ((.605, '#c8121a'), (.685, '#e8841a'))]
        rbox(.1, .4, .025, (s*.62, -.25, .3), 'metal#9aa0a4', r=.008)
    for i in range(5):
        box(.5, .02, .014, (0, 1.198, .46+.035*i), 'black', b=.003)
    extr(rrect(.34, .11, .01, 3), .008, (0, 1.2, .72), 'plastic#e8c020', b=.002); tube([(-.5, 1.16, .34), (-.45, 1.27, .34), (.45, 1.27, .34), (.5, 1.16, .34)], .02, 'chrome', 10, 3)
    # canvas hood: ribs show through, scalloped fringe
    def hood(u, v):
        x = 2*u-1
        z = 1.83+.15*(1-abs(x)**3.2)-.03*(abs(2*v-1))**4+.011*math.cos(v*TAU*4)*(1-x*x)
        return x*(.63+.0*v), -.86+2.08*v, z
    q = sheet(hood, 30, 40, 'canvas', .014, soft=75)
    paint(q, lambda V: np.where((np.abs(V[:, 0]) > .47)[:, None] & (np.abs(V[:, 0]) < .57)[:, None], lin('#1f6b45'), lin('#e8b41c'))*(.9+.12*np.cos((V[:, 1]+.86)/2.08*TAU*4))[:, None])
    for s in sides():
        for i in range(22):
            y = -.82+.0945*i
            leaf(.075, .085, (s*.632, y, 1.822), 'cloth#c8281c' if i % 2 else 'cloth#f0e6d0', (0, 88 if s > 0 else 92, 0), t=.003, droop=.05, fold=0., shape=.4)
        tube([(s*.632, -.86, 1.826), (s*.632, 1.22, 1.826)], .008, 'cloth#c8281c', 7, 0)
    sheet(lambda u, v: ((u-.5)*1.14, 1.165+.012*math.sin(u*25)*(1-v), 1.0+.83*v), 26, 8, 'canvas#e8b41c', .01); extr(rrect(.6, .3, .05, 4, y=1.5), .02, (0, 1.17, 0), 'gem#5a7078', b=.003)
    # windscreen
    with at(0, -.725, 1.02, (-9, 0, 0)):
        o = rrect(1.02, .72, .06, 4, y=.37)
        tube([(x, 0, z) for x, z in o], .016, k, 9, 0, True); extr(inset(o, .01), .006, m='glass', b=0); tube([(-.05, -.02, .02), (-.12, -.022, .18), (-.32, -.02, .46)], .006, k, 7, 2)
    rbox(.6, .05, .13, (0, -.8, 1.83), k, r=.02); box(.54, .006, .1, (0, -.8275, 1.845), 'glow#ffe9a8*1.1', b=.002); text('TAXI', .075, (0, -.832, 1.857), 'black', t=.004)
    for i in range(12):
        ball(.017, (-.53+.0965*i, -.845, 1.795-.02*math.sin(i*.285*math.pi/3.14*1.0)), 'glow'+('#ff5a3a', '#5aff8a', '#5ab8ff', '#ffd23a')[i % 4]+'*1.5', seg=12, rows=8)
    tube([(-.55, -.85, 1.815), (0, -.85, 1.80), (.55, -.85, 1.815)], .003, k, 5, 4)
    # seats, bars, garland
    cushion(.42, .36, .13, (0, -.32, .7), 'leather#7a2222', tufts=(3, 2)); rbox(.4, .33, .24, (0, -.32, .4), g, r=.02)
    with at(0, -.13, .88, (78, 0, 0)):
        cushion(.4, .26, .08, m='leather#7a2222', tufts=(3, 1))
    cushion(1.04, .46, .15, (0, .72, .7), 'leather#7a2222', tufts=(7, 2)); rbox(1.04, .42, .24, (0, .76, .38), g, r=.02)
    with at(0, 1.04, .94, (80, 0, 0)):
        cushion(1.04, .44, .13, m='leather#7a2222', tufts=(7, 2))
    rod((0, -.98, .95), (0, -.76, 1.12), .024, k); tube([(-.34, -.62, 1.13), (-.18, -.73, 1.15), (.18, -.73, 1.15), (.34, -.62, 1.13)], .013, 'chrome', 11, 4)
    for s in sides():
        handlegrip((s*.23, -.7, 1.147), (s*.34, -.62, 1.13)); tube([(s*.2, -.75, 1.15), (s*.23, -.77, 1.145), (s*.33, -.7, 1.125)], .005, 'chrome', 7, 4)
    gauge((0, -.79, 1.13), (0, .8, .5), .06, 'chrome', .5)
    g_ = np.random.default_rng(2)
    for i in range(26):
        t = i/25
        blob(.017, (-.4+.8*t, -.68, 1.66-.17*math.sin(math.pi*t)), 'food'+('#f08a1c' if i % 3 else '#f4c020'), n=.3, freq=5, sub=1)


@asset('vehicles', 'monster-truck-crusher', 'physics-driving vehicular-combat arcade-racer', 'big wheels stunt flames', 38000)
def _():
    c, k, f = 'carpaint#5a1fc0', 'plastic#17181b', 'enamel#e8b41c'
    for y in (-1.45, 1.45):
        for s in sides():
            with node('wheel_'+'fb'[y > 0]+'lr'[s > 0], s*1.2, y, .85):
                tyre(.85, .7, .42, kind='mud', lugs=18); alloy(.42, .7, s, 'chrome', 8, False, 8, 'gloss#5a1fc0', disc=False)
                for i in range(16):
                    bolt((s*.31, .4*math.cos(i*TAU/16), .4*math.sin(i*TAU/16)), (s, 0, 0), .014, 'steel', washer=False)
            for q in sides():
                damper((s*.72, y+q*.2, .95), (s*.46, y+q*.34, 1.72), .075, 'enamel#c8281c', 'chrome', 8)
            tube([(s*.36, y*.2, 1.38), (s*.4, y*.6, 1.15), (s*.5, y*.94, .82)], .042, f, 12, 3); tube([(s*.3, y*.2, 1.52), (s*.32, y*.6, 1.4), (s*.36, y*.96, 1.08)], .034, f, 12, 3)
            hose([(s*.4, y*.8, 1.5), (s*.6, y*.86, 1.25), (s*.78, y*.93, 1.0)], .018, 30)
        lathe([(0, -.95), (.1, -.95), (.12, -.9), (.12, -.4), (.15, -.28), (.24, -.16), (.27, 0), (.24, .16), (.15, .28), (.12, .4), (.12, .9), (.1, .95), (0, .95)], (0, y, .85), 'metal#8a8f96', 30, axis='x', sm=1)
        with aim((0, y+math.copysign(.24, y), .85), (0, y, 0)):
            lathe([(0, 0), (.2, 0), (.2, .03), (.15, .06), (0, .07)], m='chrome', seg=36)
            for i in range(10):
                bolt(polar(.175, i*TAU/10, .03), (0, 0, 1), .014, 'steel', washer=False)
        rod((0, y*.86, .9), (0, 0, 1.32), .045, 'steel', seg=16)
    # tube chassis
    for s in sides():
        tube([(s*.42, -2.1, 1.62), (s*.42, -1.5, 1.68), (s*.4, 0, 1.55), (s*.42, 1.5, 1.68), (s*.42, 2.15, 1.62)], .05, f, 14, 4); tube([(s*.38, -1.7, 1.42), (s*.34, -.6, 1.26), (s*.34, .6, 1.26), (s*.38, 1.7, 1.42)], .045, f, 14, 4)
        for i in range(8):
            a = -1.7+.4857*i; rod((s*.36, a, np.interp(abs(a), [0, .6, 1.7], [1.24, 1.26, 1.42])), (s*.41, a+(.24 if i % 2 else -.24), 1.62), .024, f, seg=10)
    for y in (-1.7, -.6, .6, 1.7):
        rod((-.38, y, 1.38), (.38, y, 1.38), .034, f, seg=12)
    rbox(.55, .8, .28, (0, 0, 1.28), 'metal#8a8f96', r=.05)
    # pickup body
    B = shell([(-2.32, .8, 1.78, 2.05, 4, .05), (-2.26, .9, 1.68, 2.13, 4, .06), (-1.7, .95, 1.66, 2.25, 4, .08), (-.85, .97, 1.64, 2.32, 4, .08), (.0, .975, 1.64, 2.34, 4, .06), (.72, .975, 1.64, 2.34, 4, .06), (.78, .97, 1.64, 2.33, 4, .06)], c, n=40)
    for s in sides():
        # wheel openings are dark arches with flared lips
        for y in (-1.45, 1.52):
            extr([(y+.62*math.cos(a), 1.62+.46*math.sin(a)) for a in np.linspace(-.1, math.pi+.1, 20)], .03, (s*(.955 if y < 0 else .945), 0, 0), 'black', 'yz', b=0) if y < 0 else None
        fender(-1.45, 1.6, .62, .2, s*.98, -6, 186, c, .022, .15, rr=lambda u: 1-.22*math.sin(u*math.pi)); fender(1.5, 1.6, .62, .2, s*.98, -6, 186, c, .022, .15, rr=lambda u: 1-.22*math.sin(u*math.pi))
    # greenhouse with separate panes and pillars
    q = lambda w0, y0, y1, z, r=.1: np.c_[A(rrect(2*w0, y1-y0, r, 5, y=(y0+y1)/2)), np.full(20, z)]
    loft([q(.86, -.74, .76, 2.28), q(.84, -.68, .75, 2.36), q(.7, -.2, .68, 2.92), q(.68, -.15, .66, 2.98), q(.62, -.08, .6, 3.01)], c, soft=45)
    P = lambda z: np.interp(z, [2.36, 2.92], [0, 1])
    hull([(sx*np.interp(z, [2.36, 2.92], [.74, .62]), np.interp(z, [2.36, 2.92], [-.68, -.2])-o_, z+o_*.8) for sx in sides() for z in (2.42, 2.87) for o_ in (.012, -.03)], 'gloss#0f1418', soft=20)
    for s in sides():
        W = [(-.5, 2.41), (.05, 2.41), (.05, 2.86), (-.16, 2.86)]
        for W in ([(-.5, 2.41), (.08, 2.41), (.08, 2.86), (-.15, 2.86)], [(.17, 2.41), (.62, 2.41), (.58, 2.86), (.17, 2.86)]):
            hull([(s*(np.interp(z, [2.36, 2.92], [.84, .7])+o_), y, z+.2*o_) for y, z in W for o_ in (.01, -.03)], 'gloss#0f1418', soft=20); tube([(s*(np.interp(z, [2.36, 2.92], [.84, .7])+.01), y, z) for y, z in W], .012, k, 7, 0, True)
        # door lines, handle
        tube([(s*(B(y, z)+.002), y, z) for y, z in ((-.62, 1.72), (-.66, 2.05), (-.62, 2.28))], .005, 'black', 5, 3); tube([(s*(B(y, z)+.002), y, z) for y, z in ((.13, 1.72), (.14, 2.0), (.13, 2.29))], .005, 'black', 5, 3); rbox(.03, .14, .035, (s*(B(.02, 2.2)+.008), .02, 2.18), 'chrome', r=.01)
        # licks of flame along the side, orange under yellow
        for m, dz, sc, off in (('gloss#e8641a', 0, 1.0, .011), ('gloss#f6c81c', -.008, .55, .018)):
            for i, (y0, z0, y1, z1, w_) in enumerate(((-2.2, 1.98, -1.0, 2.24, .17), (-2.1, 1.9, -.45, 2.12, .15), (-.95, 1.75, .1, 1.98, .15), (-.8, 1.72, .5, 1.8, .11), (-1.05, 2.05, -.15, 2.25, .08), (-.4, 1.9, .62, 2.1, .08))):
                decal(B, [(y0, z0), (y0+(y1-y0)*.35, z0+(z1-z0)*.15+.03), (y0+(y1-y0)*.7, z0+(z1-z0)*.75), (y1-(1-sc)*.3, z1+dz)], [w_*sc*.7, w_*sc, w_*sc*.5, .003], s, m, off, 22)
        lamp((s*.68, -2.31, 1.96), (s*.05, -1, 0), .1, 'chrome'); rbox(.12, .04, .06, (s*.68, -2.3, 1.78), 'gloss#e8841a', r=.012)
        # zoomie exhausts through the bonnet, side bar
        for i in range(4):
            y = -1.68+.16*i; tube([(s*.24, y, 2.3), (s*.42, y+.03, 2.42), (s*.52, y+.12, 2.56), (s*.56, y+.2, 2.68)], .036, 'chrome', 14, 4); lathe([(.024, 0), (.036, 0), (.036, .006), (.024, .006), (.024, 0)], (s*.56, y+.2, 2.68), 'darksteel', 16, rot=(-34, s*14, 0))
        tube([(s*.86, -.85, 1.58), (s*1.02, -.7, 1.5), (s*1.02, .6, 1.5), (s*.86, .75, 1.58)], .045, 'chrome', 14, 3)
    # truck bed with ribbed liner, tailgate
    for s in sides():
        rbox(.1, 1.52, .7, (s*.925, 1.54, 1.64), c, r=.035); rbox(.13, 1.54, .03, (s*.925, 1.54, 2.335), k, r=.012)
    rbox(1.95, .1, .7, (0, 2.32, 1.64), c, r=.035); rbox(1.75, 1.5, .08, (0, 1.54, 1.66), k, r=.02); text('CRUSHER', .2, (0, 2.375, 1.86), 'gloss#f6c81c', rot=(0, 0, 180), t=.02)
    for i in range(9):
        box(.06, 1.42, .02, (-.72+.18*i, 1.54, 1.74), k, b=.006)
    for s in sides():
        rbox(.07, .03, .24, (s*.9, 2.38, 1.86), 'gloss#c8121a', r=.01)
    # roll cage and light bar
    for s in sides():
        tube([(s*.74, .84, 1.74), (s*.74, .84, 2.8), (s*.62, .84, 3.06), (0, .84, 3.08)], .042, 'chrome', 14, 4); tube([(s*.66, .84, 3.0), (s*.74, 1.6, 2.55), (s*.76, 2.2, 1.76)], .038, 'chrome', 14, 3); rod((s*.72, .84, 1.8), (-s*.6, .84, 2.98), .026, 'chrome')
    for i in range(5):
        lamp((-.5+.25*i, .76, 3.16), (0, -1, 0), .085, k)
    # supercharged V8 bursting out of the bonnet
    rbox(.6, .72, .16, (0, -1.44, 2.24), 'metal#8a8f96', r=.03); rbox(.34, .6, .2, (0, -1.44, 2.38), 'chrome', r=.05)
    for i in range(7):
        box(.36, .018, .19, (0, -1.68+.08*i, 2.385), 'chrome', b=.005)
    for i, (x, z, r) in enumerate(((0, 2.47, .11), (0, 2.2, .13), (.18, 2.32, .06))):
        lathe([(0, -.03), (r, -.03), (r*1.05, -.02), (r*.96, 0), (r*1.05, .02), (r, .03), (0, .03)], (x, -1.8, z), 'chrome', 32, axis='y')
    tube([(-.1, -1.8, 2.47), (-.13, -1.8, 2.22), (0, -1.8, 2.065), (.13, -1.8, 2.2), (.1, -1.8, 2.47), (0, -1.8, 2.585)], .012, 'rubber', 7, 4, True)
    slabs([(2.57, rrect(.4, .48, .06, 3, y=-1.44)), (2.62, rrect(.42, .5, .06, 3, y=-1.44)), (2.82, rrect(.48, .4, .06, 3, y=-1.5)), (2.86, rrect(.46, .36, .06, 3, y=-1.52))], 'gloss#c8201a', soft=30)
    for i in range(3):
        box(.12, .02, .15, (-.14+.14*i, -1.712, 2.66), 'black', (-10, 0, 0), b=.004)
    # grille and bumper
    extr(rrect(1.12, .26, .04, 3), .03, (0, -2.315, 1.95), k, b=.008)
    for i in range(12):
        box(.03, .03, .2, (-.5+.091*i, -2.335, 1.85), 'chrome', b=.006)
    tube([(-1.0, -2.2, 1.62), (-.85, -2.48, 1.64), (.85, -2.48, 1.64), (1.0, -2.2, 1.62)], .06, 'chrome', 16, 3); tube([(-.45, -2.47, 1.66), (-.4, -2.52, 2.06), (.4, -2.52, 2.06), (.45, -2.47, 1.66)], .035, 'chrome', 12, 3)
    for s in sides():
        torus(.06, .018, (s*.6, -2.55, 1.62), 'gloss#c8201a', axis='x', seg=22, seg2=8); rod((s*.35, -2.45, 1.63), (s*.4, -2.1, 1.62), .04, f)


@asset('vehicles', 'cable-car-gondola', 'tycoon city-builder walking-sim', 'ski lift mountain resort', 32000)
def _():
    r, w, k = 'carpaint#c8201c', 'carpaint#eef0f0', 'plastic#1b1c20'
    with node('cabin', 0, 0, 2.6):
        with at(0, 0, -2.6):
            R = lambda a, b, z, q=.28: np.c_[A(rrect(2*a, 2*b, q, 7)), np.full(28, z)]
            loft([R(.55, .65, .04), R(.74, .84, .07), R(.84, .94, .16), R(.89, .99, .35), R(.915, 1.015, .6), R(.92, 1.02, .8), R(.905, 1.005, .815)], r, soft=50)
            lathe_ = lambda z0, z1, m, e: loft([R(.915+e, 1.015+e, z0), R(.92+e, 1.02+e, z1)], m, soft=40)
            loft([R(.9195, 1.0195, .56), R(.9245, 1.0245, .565), R(.9285, 1.0285, .655), R(.924, 1.024, .66)], w, soft=40); loft([R(.93, 1.03, .8), R(.94, 1.04, .81), R(.94, 1.04, .84), R(.915, 1.015, .855), R(.88, .98, .855)], k, soft=40)
            # pillars and curved corner glass
            for s in sides():
                for q in sides():
                    sweep(path([(s*.82, q*.92, .83), (s*.815, q*.915, 1.3), (s*.79, q*.885, 1.76)], 8), lambda t, a: .04, r, 14)
                for y in (-.32, .32):
                    beam((s*.905, y, .84), (s*.865, y, 1.77), .05, .05, r, (0, 1, 0))
                beam((0, s*1.005, .84), (0, s*.965, 1.77), .05, .05, r, (1, 0, 0))
                gl = lambda u, v, s=s: (s*(.9-.04*v), (u-.5)*1.62, .845+.93*v)
                sheet(gl, 6, 2, 'glass', .008); sheet(lambda u, v, s=s: ((u-.5)*1.42, s*(1.0-.04*v), .845+.93*v), 6, 2, 'glass', .008)
            loft([R(.87, .97, 1.755), R(.9, 1.0, 1.77), R(.905, 1.005, 1.84), R(.87, .97, 1.93), R(.7, .8, 2.0), R(.4, .5, 2.035), R(.1, .12, 2.04, .08)], r, soft=55); loft([R(.9045, 1.0045, 1.78), R(.91, 1.01, 1.785), R(.911, 1.011, 1.825), R(.906, 1.006, 1.83)], w, soft=40)
            # doors on the right: seals, handles, hinge arms and window bars
            for y0, y1 in ((-.31, -.012), (.012, .31)):
                tube([(.93-(z > .9)*.04*(z-.84)/.93*1.0+(0 if z > .8 else .0), y, z) for y, z in ((y0, .3), (y1, .3), (y1, 1.72), (y0, 1.72))], .012, k, 7, 0, True)
                rod((.955, (y0+y1)/2+(.09 if y0 < 0 else -.09), .7), (.945, (y0+y1)/2+(.09 if y0 < 0 else -.09), 1.05), .012, 'chrome')
            # numbers and stripe
            for s in sides():
                with at(0, s*1.027, .27, (0, 0, 0 if s < 0 else 180)):
                    text('07', .24, (0, .012, 0), 'plastic#f2f0e8', rot=(-4, 0, 0), t=.03)
            # cabin interior
            rbox(1.5, 1.7, .03, (0, 0, .2), 'rubber#3a3d42', r=.01)
            for s in sides():
                cushion(.36, 1.5, .09, (s*.56, 0, .56), 'leather#3a4250', tufts=(1, 4)); rbox(.3, 1.44, .3, (s*.58, 0, .22), w, r=.02)
                with at(s*.76, 0, .85, (0, s*82, 0)):
                    cushion(.42, 1.5, .07, m='leather#3a4250', tufts=(1, 4))
            tube([(0, -.7, 1.99), (0, -.7, 1.72), (0, .7, 1.72), (0, .7, 1.99)], .014, 'chrome', 9, 0)
            for y in (-.4, 0, .4):
                torus(.05, .009, (0, y, 1.65), k, axis='y', seg=20, seg2=6)
            # ski rack with skis and poles
            for z in (.42, .95):
                rbox(.03, .56, .05, (-.965, 0, z), 'gunmetal', r=.01)
                for i in range(5):
                    rbox(.1, .015, .04, (-1.01, -.24+.12*i, z), 'gunmetal', r=.005)
            for i, m in enumerate(('gloss#2a5ac8', 'gloss#2a5ac8', 'gloss#e8b41c', 'gloss#e8b41c')):
                y = -.18+.12*i
                P = path([(-1.01, y, .3), (-1.012, y, .9), (-1.012, y, 1.62), (-1.03, y, 1.78), (-1.075, y, 1.86)], 22)
                loft([[(p[0]+x*.006, p[1]+q*wd, p[2]) for x, q in rrect(2, 2, .4, 2)] for p, wd in zip(P, np.interp(np.linspace(0, 1, 22), [0, .5, .85, 1], [.038, .03, .042, .012]))], m, soft=50)
                rbox(.045, .05, .16, (-1.035, y, .82), k, r=.01)
        # hanger: yoke, curved arm and damper
        for q in sides():
            tube([(0, q*.52, -.62), (0, q*.42, -.36), (0, q*.12, -.24), (0, 0, -.22)], .04, 'metal#9aa0a6', 14, 4); lathe([(0, 0), (.08, 0), (.085, .015), (.05, .04), (0, .045)], (0, q*.52, -.635), 'gunmetal', 26)
        lathe([(0, -.31), (.07, -.3), (.085, -.26), (.085, -.16), (.06, -.13), (0, -.13)], m='gunmetal', seg=30)
        sweep(path([(0, 0, -.2), (0, 0, .15), (.05, 0, .38), (.17, 0, .56), (.19, 0, .78), (.12, 0, .95), (0, 0, 1.05)], 34), lambda t, a: np.interp(t, [0, 1], [.062, .05]), 'metal#9aa0a6', 18)
        damper((.09, .12, -.12), (.16, .06, .48), .03, 'steel')
        # grip carriage: sheaves under the rope, jaw, springs
        for s in sides():
            extr(A([(-.5, 1.05), (.5, 1.05), (.44, 1.22), (.2, 1.3), (-.2, 1.3), (-.44, 1.22)]), .018, (s*.055, 0, 0), 'enamel#e8b41c', 'yz', b=.005)
        for y in (-.38, -.13, .13, .38):
            with at(0, y, 1.285):
                lathe([(0, -.03), (.1, -.03), (.11, -.025), (.088, 0), (.11, .025), (.1, .03), (0, .03)], m='rubber', seg=36, axis='x'); lathe([(0, -.075), (.022, -.075), (.022, .075), (0, .075)], m='chrome', seg=16, axis='x')
        for s in sides():
            coil((s*.095, -.14, 1.17), (s*.095, .14, 1.17), .028, .006, 6, 'steel')
        twist([(0, -3.0, 1.405), (0, -1, 1.402), (0, 1, 1.402), (0, 3.0, 1.405)], .03, 'steel', turns=36, n=150, strands=3, seg=5); S.parts[-1].soft = S.parts[-2].soft = S.parts[-3].soft = 71


@asset('vehicles', 'hovercraft-orange-rescue', VE+' naval-combat', 'amphibious boat fan', 38000)
def _():
    o, k, w = 'enamel#e05a14', 'rubber#1d1e20', 'enamel#eef0ee'
    P = A(rrect(2.4, 4.6, .9, 9))
    n = len(P)
    c0 = P
    # inflated skirt: bag over ribbed fingers
    q = np.vstack([P, P[:1]])
    l = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]
    N_ = 288
    s_ = np.linspace(0, l[-1], N_+1)[:-1]
    B = np.c_[np.interp(s_, l, q[:, 0]), np.interp(s_, l, q[:, 1])]
    T = np.roll(B, -2, 0)-np.roll(B, 2, 0)
    Nn = np.c_[T[:, 1], -T[:, 0]]
    Nn = Nn/np.linalg.norm(Nn, axis=1)[:, None]
    if (Nn*B).sum() < 0:
        Nn = -Nn
    fg = np.abs(np.sin(np.arange(N_)*math.pi/6))
    R = []
    for z, off, amp in ((.0, -.16, .0), (.02, -.1, .05), (.12, -.02, .065), (.24, .05, .055), (.32, .06, .03), (.36, .085, .012), (.46, .12, .008), (.56, .1, .008), (.63, .03, .004), (.67, -.05, 0)):
        R.append(np.c_[B+Nn*(off+amp*(fg-.5))[:, None], np.full(N_, z)])
    loft(R, k, soft=60)
    # deck and bulwark
    extr(P*.97, .1, (0, 0, .7), o, 'xy', b=.025); extr(P*.9, .02, (0, 0, .757), 'metal#7f868c', 'xy', b=0)
    tube([(x, y, .72) for x, y in P*.985], .035, w, 10, 0, True)
    for i in range(26):          # lashing points along the deck edge
        a = B[int(i*N_/26)]*.93
        lathe([(0, 0), (.03, 0), (.025, .012), (0, .013)], (*a, .767), 'steel', 14)
    for i in range(7):
        box(1.3, .03, .008, (0, -2.02+.09*i, .768), 'rubber#33363a', b=.002)
    # wheelhouse
    H = shell([(-1.62, .5, .77, .95, 4, .05), (-1.52, .7, .77, 1.12, 4, .06), (-1.2, .8, .77, 1.24, 4.5, .05), (0, .84, .77, 1.28, 4.5, .04), (.55, .84, .77, 1.28, 4.5, .04), (.62, .8, .77, 1.26, 4.5, .04)], o)
    q_ = lambda a, y0, y1, z, r=.12: np.c_[A(rrect(2*a, y1-y0, r, 5, y=(y0+y1)/2)), np.full(20, z)]
    loft([q_(.75, -1.2, .55, 1.22), q_(.74, -1.16, .54, 1.28), q_(.6, -.76, .46, 1.8), q_(.62, -.84, .48, 1.815), q_(.62, -.84, .48, 1.85), q_(.55, -.72, .42, 1.89)], w, soft=40)
    lerp = lambda z, a, b: a+(b-a)*(z-1.28)/.52
    for i in range(3):
        x0, x1 = -.66+.45*i, -.66+.45*i+.42
        hull([(x*lerp(z, 1, .81), lerp(z, -1.16, -.76)-e, z+e*.7) for x in (x0, x1) for z in (1.33, 1.76) for e in (.012, -.02)], 'gloss#10222c', soft=20)
        tube([(x*lerp(z, 1, .81), lerp(z, -1.16, -.76)-.012, z+.008) for x, z in ((x0, 1.33), (x1, 1.33), (x1, 1.76), (x0, 1.76))], .009, k, 6, 0, True)
        if i != 1:
            tube([(x0*.9+.2, -1.15, 1.31), (x0*.9+.24, -1.0, 1.52), (x0*.9+.1, -.87, 1.68)], .006, k, 6, 0)
    for s in sides():
        for y0, y1, y2, y3 in ((-1.0, -.45, -.45, -.68), (-.37, .02, .02, -.37), (.1, .44, .41, .1)):
            W = [(y0, 1.33), (y1, 1.33), (y2, 1.75), (y3, 1.75)]
            hull([(s*(lerp(z, .74, .6)+e), y, z) for y, z in W for e in (.01, -.02)], 'gloss#10222c', soft=20); tube([(s*(lerp(z, .74, .6)+.01), y, z) for y, z in W], .009, k, 6, 0, True)
        decal(H, [(-1.35, 1.0), (-.8, 1.02), (0, 1.03), (.5, 1.03)], [.14, .16, .16, .16], s, w)
        with at(s*(H(-.55, 1.03)+.008), -.55, .972, (0, 0, s*90)):
            text('RESCUE', .115, (0, -.016, 0), 'enamel#c8301a', t=.01)
        # lifebuoy, door handle, grab rail
        with at(s*.865, .28, 1.02):
            torus(.15, .042, (0, 0, 0), 'gloss#f2efe6', axis='x', seg=44, seg2=12)
            for a in range(4):
                with at(rot=(90*a+45, 0, 0)):
                    box(.092, .07, .09, (0, 0, .105), 'gloss#d8401a', b=.028)
        rod((s*.66, -.62, 1.9), (s*.66, .36, 1.9), .012, 'steel'); [rod((s*.6, y, 1.86), (s*.66, y, 1.9), .008, 'steel') for y in (-.6, -.13, .34)]
        lamp((s*.42, -.86, 1.94), (0, -1, -.05), .075, k)
    # roof: beacon, radar, aerials, raft canister
    lathe([(0, 0), (.07, 0), (.07, .02), (.055, .03), (.05, .12), (.03, .145), (0, .15)], (0, -.55, 1.885), 'glow#3a8aff*2', 28)
    rod((0, .1, 1.88), (0, .1, 2.2), .03, w)
    with node('radar', 0, .1, 2.22):
        rbox(.62, .07, .07, (0, 0, 0), w, r=.02); box(.56, .004, .035, (0, -.037, .018), 'enamel#c8301a', b=0)
    for s in sides():
        lathe([(0, 0), (.018, 0), (.012, .06), (0, .06)], (s*.4, .32, 1.87), k, 14); tube([(s*.4, .32, 1.92), (s*.4, .36, 2.4), (s*.4, .44, 2.8)], [.007, .005, .002], 'steel', 6, 4)
    # ducted propellers with guards and twin rudders
    for s in sides():
        with at(s*.56, 1.55, 1.42):
            lathe([(.5, -.2), (.53, -.235), (.57, -.23), (.595, -.16), (.6, .02), (.575, .2), (.55, .235), (.525, .22), (.505, .1), (.5, -.05), (.5, -.2)], m=w, seg=72, rot=(-90, 0, 0), soft=50)
            lathe([(.594, -.13), (.603, -.12), (.604, -.02), (.6, -.01)], m=o, seg=72, rot=(-90, 0, 0))
            for r_ in (.14, .26, .38, .48):
                torus(r_, .005, (0, -.225, 0), 'steel', axis='y', seg=44, seg2=5)
            for i in range(8):
                a = i*TAU/8+.2
                rod((.05*math.cos(a), -.225, .05*math.sin(a)), (.52*math.cos(a), -.225, .52*math.sin(a)), .006, 'steel', seg=6)
            for a in (.52, 2.62, 4.71):
                rod((.05*math.cos(a), -.09, .05*math.sin(a)), (.51*math.cos(a), -.09, .51*math.sin(a)), .018, 'gunmetal', seg=8)
            with node('fan_'+'lr'[s > 0], 0, .02, 0):
                lathe([(0, -.13), (.05, -.12), (.085, -.06), (.09, .06), (.07, .1), (0, .11)], m='gunmetal', seg=30, axis='y')
                for i in range(5):
                    with at(rot=(0, i*72, 0)):
                        R_ = []
                        for z, c_, tw in ((.07, .045, 58), (.16, .07, 46), (.3, .075, 33), (.42, .06, 24), (.475, .035, 20)):
                            t = np.arange(14)*TAU/14
                            x, y = c_*np.cos(t), .012*np.sin(t)*(1-.4*np.cos(t))
                            b = math.radians(tw)
                            R_.append(np.c_[x*math.cos(b)-y*math.sin(b), x*math.sin(b)+y*math.cos(b), np.full(14, z)])
            for x in (-.19, .19):
                loft([[(x+xx*.022*(1-.7*abs(v)), .4+.17*v, z) for xx, v in ((-1, -.6), (0, -1), (1, -.6), (.8, .2), (0, 1), (-.8, .2))] for z in (-.5, .5)], o, soft=40); rod((x, .33, -.56), (x, .33, .56), .012, 'steel')
            for z in (-.54, .54):
                rod((-.26, .33, z), (.26, .33, z), .014, 'steel')
    # engine housing between the ducts, stairs and rails
    for s in sides():
        rbox(.62, .75, .22, (s*.56, 1.35, .77), 'gunmetal', r=.03); vent(.4, .12, 4, (s*.56, .96, .88))
        rp = [(s*.98, 1.0), (s*.99, .1), (s*.99, -.8), (s*.95, -1.45), (s*.72, -1.9), (s*.3, -2.05)]
        for z in (1.0, 1.26):
            tube([(x, y, z) for x, y in rp], .014, 'steel', 9, 4)
        Q = path([(x, y, .76) for x, y in rp], 9)
        for p in Q:
            rod(tuple(p), (p[0], p[1], 1.26), .013, 'steel', seg=8); lathe([(0, 0), (.03, 0), (.026, .012), (0, .013)], tuple(p), 'steel', 12)
        rbox(.2, .3, .16, (s*.45, -1.78, .77), 'enamel#c8301a', r=.03); lathe([(0, -.05), (.035, -.05), (.035, .05), (0, .05)], (s*.8, -1.62, .83), 'steel', 14, axis='x')
