"""Batch 2: trees grown limb by limb, with flared roots, true branching and leafy twigs."""
from batch_02_kit import *  # noqa: F401,F403

NAT = 'open-world-adventure survival-crafting farming-sim'


def bole(pts, rr, m, seg=22, lobes=5, flare=.0, knots=0, twist=0., rough=.05, n=5, tint=None):
    """Trunk as one lofted skin: flutes that spread into roots, uneven girth and healed knots."""
    P = spline(pts, n)
    q = np.linspace(0, 1, len(P))
    R = np.interp(q, np.linspace(0, 1, len(rr)), rr)
    T = np.gradient(P, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    a = np.arange(seg)*TAU/seg
    u = np.array([1., 0, 0])
    ph = S.rng.uniform(0, TAU, 4)
    K = [(rand(.15, .8), rand(0, TAU), rand(.12, .2)) for _ in range(knots)]
    rows = []
    d0 = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    for i in range(len(P)):
        u = u-T[i]*(u @ T[i])
        u /= np.linalg.norm(u)
        v = np.cross(T[i], u)
        b = a+twist*q[i]
        low = math.exp(-d0[i]/max(R[0]*1.3, 1e-6))
        k = 1+rough*np.sin(3*b+ph[0]+q[i]*7)+rough*.8*np.sin(5*b+ph[1]-q[i]*11)+rough*.5*np.sin(9*b+ph[2]+q[i]*23)
        k = k+flare*low*(.35+.65*np.clip(np.cos(lobes*b+ph[3]), 0, 1)**1.5)
        for kq, ka, kr in K:
            da = (b-ka+math.pi) % TAU-math.pi
            k = k+.32*np.exp(-((da/.38)**2+((q[i]-kq)*d0[-1]/(R[0]*.55))**2))
        r = R[i]*k
        rows.append(P[i]+u*(r*np.cos(a))[:, None]+v*(r*np.sin(a))[:, None])
    loft(rows, m, soft=70, grain='z', tint=tint)
    return P, R


def limb(p, d, L, r, m, seg, k=5, gnarl=.08, lift=.0, r1=.25, sm=2):
    """One tapering branch. Returns its points and end direction."""
    pts = [np.asarray(p, float)]
    d = np.asarray(d, float)/np.linalg.norm(d)
    for i in range(k):
        d = d+S.rng.normal(0, gnarl, 3)+[0, 0, lift]
        d /= np.linalg.norm(d)
        pts.append(pts[-1]+d*L/k)
    tube(pts, [r*(1-(1-r1)*(i/k)**.85) for i in range(k+1)], m, seg, sm)
    return np.array(pts), d


def crown(trunk, R, m, n=8, start=.45, L=1.6, sub=(4, 3), spread=55, gnarl=.1, lift=.05, ratio=(.55, .45), r=.45, taper=.55, seg=(9, 6, 4), end=1.):
    """Branch out from a trunk in up to three orders. Returns the twig ends for foliage."""
    tips = []
    q = np.linspace(0, 1, len(trunk))

    def out(p, d, s, a):
        u = np.cross(d, (.31, .77, .13))
        u /= np.linalg.norm(u)
        v = np.cross(d, u)
        return d*math.cos(s)+(u*math.cos(a)+v*math.sin(a))*math.sin(s)

    def fork(pts, d, l, rad, lv):
        k = len(pts)-1
        for i in range(sub[lv-1]):
            f = min(1, .38+.62*(i+.7)/sub[lv-1])
            c = np.array([np.interp(f*k, range(k+1), pts[:, j]) for j in range(3)])
            a0 = pts[min(k, int(f*k)+1)]-pts[max(0, min(k, int(f*k)+1)-1)]
            nd = out(c, a0/np.linalg.norm(a0), math.radians(spread*rand(.6, .95)), i*2.4+rand(-.5, .5))
            nl, nr = l*ratio[lv-1]*rand(.8, 1.15)*(1.2-.4*f), rad*(1-.7*f)*.72
            q_, e = limb(c, nd, nl, max(nr, .006), m, seg[min(lv, len(seg)-1)], 4, gnarl*1.2, lift, .3, 1)
            if lv < len(sub):
                fork(q_, e, nl, nr, lv+1)
            tips.append((q_[-1], e))
            if lv == len(sub):
                tips.append((q_[2], e))
    for i in range(n):
        f = start+(end-start)*(i+.4)/n
        c = np.array([np.interp(f, q, trunk[:, j]) for j in range(3)])
        t = trunk[min(len(trunk)-1, int(f*len(trunk))+1)]-trunk[max(0, int(f*len(trunk))-1)]
        rad = np.interp(f, q, R)
        l = L*rand(.85, 1.15)*(1.15-taper*(f-start)/(end-start+1e-9))
        d = out(c, t/np.linalg.norm(t), math.radians(spread*(1.2-.45*(f-start)/(end-start+1e-9))), i*2.4+rand(-.3, .3))
        pts, e = limb(c-t/np.linalg.norm(t)*rad*.4, d, l, rad*r*rand(.85, 1.1), m, seg[0], 6, gnarl, lift, .3, 2)
        fork(pts, e, l, rad*r, 1)
        tips.append((pts[-1], e))
    return tips


def grass(r, n=5, tint=('#3f5f28', '#8fae4c')):
    for i in range(n):
        a = i*TAU/n+rand(-.4, .4)
        tuft(16, rand(.14, .24), .012, .07, at_=(r*math.cos(a), r*math.sin(a), 0), tint=tint)


def fallen(n, r0, r1, L, W, tint):
    a, q = S.rng.uniform(0, TAU, n), np.sqrt(S.rng.uniform(r0**2, r1**2, n))
    leaves(np.c_[q*np.cos(a), q*np.sin(a), S.rng.uniform(.012, .03, n)], np.tile([0, 0, 1.], (n, 1)), L, W, tint, fold=.12, droop=.1)


@asset('nature', 'birch-tree', NAT, 'tree forest white bark')
def _():
    S.budget = 9000
    m = 'plaster#ddd8cc'
    P, R = bole([(0, 0, -.02), (.03, .02, 1.2), (-.05, .05, 2.6), (.06, -.02, 4.0), (.02, .04, 5.4), (.08, 0, 6.5)], [.2, .16, .135, .11, .075, .025], m, 16, 5, .5, 0, 0, .025, 6)
    # dark rough foot, lenticels and branch scars
    bole([(0, 0, -.03), (.012, .008, .3), (.022, .015, .62)], [.206, .176, .162], 'bark#4a443e', 16, 6, .55, 0, .3, .06, 5)
    for i in range(74):
        z = rand(.6, 5.4)
        k = np.interp(z, P[:, 2], range(len(P)))
        c = [np.interp(k, range(len(P)), P[:, j]) for j in range(3)]
        r = np.interp(k, range(len(P)), R)*1.035
        a, w, h = rand(0, TAU), rand(.25, .95), rand(.007, .02)*(2.2 if i % 9 == 0 else 1)
        q = np.linspace(-1, 1, 5)
        V = np.vstack([[(c[0]+r*math.cos(a+w*x), c[1]+r*math.sin(a+w*x), z+s*h*(1-x*x)**.5+.01*x) for x in q] for s in (-1, 1)])
        F = [f for j in range(4) for f in ((j, j+1, j+6), (j, j+6, j+5))]
        emit(V, F, 'paint#2f2a27', soft=60)
    tips = crown(P, R, 'wood#6f6259', 13, .34, 1.55, (4, 2), 44, .09, .09, (.5, .5), .34, .62, (6, 5, 3), .97)
    sprays(tips, .36, 5600, .25, ('#4f7f28', '#cbe070'), flat=1.05, droop=.75)
    grass(.32, 6)


@asset('nature', 'maple-tree-autumn', NAT, 'tree fall orange leaves')
def _():
    S.budget = 9000
    P, R = bole([(0, 0, -.05), (.03, -.03, .7), (-.04, .04, 1.6), (.05, .06, 2.6), (0, 0, 3.7), (.05, 0, 4.6)], [.31, .27, .24, .2, .13, .05], 'bark#6a5646', 24, 6, .85, 3, .5, .045, 5)
    tips = crown(P, R, 'bark#6a5646', 10, .4, 1.9, (4, 3), 56, .11, .11, (.55, .5), .5, .5, (8, 5, 3), .98)
    sprays(tips, .42, 5200, .30, ('#98240f', '#f59a22'), flat=.8)
    sprays(tips[::4], .44, 1500, .28, ('#c25a14', '#ffd24a'), flat=.8)
    fallen(150, .35, 2.4, .13, .12, ('#a8381c', '#f0a02e'))
    grass(.5, 5, ('#4f5a28', '#a8a04c'))


@asset('nature', 'cherry-blossom-tree', NAT, 'tree sakura spring pink')
def _():
    S.budget = 9000
    m = 'bark#4f3c36'
    P, R = bole([(0, 0, -.05), (.1, -.02, .45), (.02, .1, 1.0), (.16, .04, 1.6), (.1, .1, 2.3), (.2, .05, 3.0)], [.29, .25, .235, .2, .13, .06], m, 24, 5, .8, 3, 1.2, .07, 6)
    for i in range(9):  # bark rings typical of cherry
        k = 6+i*2
        if k < len(P)-6:
            torus(R[k]*1.02, .008, tuple(P[k]), 'wood#6d5048', (rand(-6, 6), rand(-6, 6), 0), 22, 5)
    tips = crown(P, R, m, 9, .5, 1.85, (4, 3), 62, .14, .10, (.55, .45), .6, .45, (8, 5, 3), .99)
    sprays(tips, .38, 6000, .21, ('#e088a8', '#fff0f4'), flat=.72)
    sprays(tips[::7], .32, 260, .17, ('#8a5a3c', '#b9a05a'), flat=.7)
    # single blossoms standing clear of the clouds
    T = np.array([t[0] for t in tips])[S.rng.integers(0, len(tips), 150)]
    N = S.rng.normal(size=T.shape)+[0, 0, .3]
    N /= np.linalg.norm(N, axis=1)[:, None]
    T = T+N*[.44, .44, .32]*S.rng.uniform(.85, 1.1, (len(T), 1))
    leaves(np.repeat(T, 5, 0), np.repeat(N, 5, 0), .05, .045, ('#f4b6c9', '#fff2f5'), wide=.6, fold=.15)
    fallen(230, .3, 2.2, .035, .03, ('#f0a8c0', '#ffe6ee'))
    grass(.46, 5)


@asset('nature', 'dead-tree-gnarled', NAT, 'tree horror spooky bare')
def _():
    S.budget = 14000
    m = 'bark#5a5048'
    pts = [(0, 0, -.06), (.12, -.05, .6), (-.1, .08, 1.3), (.16, .1, 2.0), (.02, -.08, 2.8), (.3, .05, 3.6), (.24, .1, 4.3)]
    P, R = bole(pts, [.36, .3, .28, .24, .19, .12, .045], m, 30, 7, 1.0, 6, 2.6, .1, 7)
    # surface roots
    for i in range(8):
        a = i*TAU/8+rand(-.25, .25)
        d = np.array([math.cos(a), math.sin(a)])
        s = np.array([-d[1], d[0]])*rand(-.25, .25)
        l = rand(.7, 1.25)
        tube([(*(d*.26), .2), (*(d*.45+s*.3), .08), (*(d*l*.75+s), .03), (*(d*l+s*1.6), -.05)], [.12, .085, .05, .015], m, 9, 4)
    q = np.linspace(0, 1, len(P))
    crown(P, R, m, 9, .36, 1.75, (4, 3), 66, .24, .03, (.6, .55), .52, .35, (10, 7, 5), .97)
    # snapped limb with a splintered end
    k = 13
    c = P[k]
    e = c+[-.55, -.2, .25]
    tube([c, c+[-.28, -.08, .06], e], [.13, .105, .09], m, 12, 4)
    for i in range(7):
        a = i*TAU/7
        o = np.array([0, math.cos(a), math.sin(a)])*.055
        rod(e+o-[-.02, 0, 0], e+o*.8+np.array([-rand(.06, .2), -.03, .05]), .024, 'wood#b09a7c', .002, 5)
    # hollow
    with at(*(P[9]+[.02, -R[9]*1.02, 0]), rot=(4, 0, 0)):
        with at(s=(1, .4, 1.55)):
            torus(.095, .032, (0, 0, 0), m, axis='y', seg=22, seg2=8)
            ball(.092, (0, .02, 0), 'plastic#0c0a09', s=(1, .35, 1), seg=18)
    for i in range(5):  # bracket fungus
        z = .55+i*.13
        k = np.interp(z, P[:, 2], range(len(P)))
        c = np.array([np.interp(k, range(len(P)), P[:, j]) for j in range(3)])
        with at(*(c+[-.27+.01*i, -.12+.05*math.sin(i*2), 0]), rot=(0, -8, 200+i*7), s=(1, 1, .38)):
            lathe([(0, 0), (.08, .02), (.11, .06), (.1, .1), (.04, .11), (0, .1)], m='food#b08a5e', seg=16, soft=50)
    fallen(30, .5, 1.5, .09, .06, ('#5a4630', '#8a7350'))
    for i in range(5):
        a = rand(0, TAU)
        rod((1.0*math.cos(a), 1.0*math.sin(a), .02), (1.0*math.cos(a)+rand(-.4, .4), 1.0*math.sin(a)+rand(-.4, .4), .025), .018, m, .006, 6)
    grass(.62, 5, ('#5a5638', '#a89c6a'))


@asset('nature', 'olive-tree-ancient', NAT, 'tree mediterranean')
def _():
    S.budget = 12000
    m = 'bark#7d7263'
    ends = []
    # several stems wound together, as old olives grow
    for i in range(6):
        a = i*TAU/6+rand(-.2, .2)
        pts = []
        for t in np.linspace(0, 1, 7):
            b = a+t*2.3
            k = .40*(1-t)**1.5+.16+.22*max(0, t-.6)
            pts.append((k*math.cos(b)+.12*t, k*math.sin(b)*.85, -.05+1.45*t*rand(.94, 1.06)))
        P, R = bole(pts, [.21, .18, .16, .145, .13, .11], m, 14, 4, .7, 2, 1.5, .12, 5)
        ends.append((P, R))
    blob(.3, (.05, 0, .55), m, (1, .9, 2.1), n=.2, freq=3, sub=3)
    for x, z, w in ((-.12, .62, .11), (.16, .95, .08)):  # hollows
        ball(w, (x, -.36, z), 'plastic#14100c', s=(.75, .5, 1.7), seg=16)
    tips = []
    for P, R in ends:
        d = P[-1]-P[-4]
        d /= np.linalg.norm(d)
        pts, e = limb(P[-1]-d*.08, d*.5+np.array([P[-1][0], P[-1][1], .15])*1.4, rand(.8, 1.1), R[-1]*.95, m, 10, 6, .2, .12, .5, 3)
        r = np.linspace(R[-1]*.95, R[-1]*.45, len(pts))
        tips += crown(pts, r, m, 3, .4, .85, (3, 2), 56, .18, .09, (.6, .5), .62, .3, (6, 5, 3), 1.)
    sprays(tips, .27, 4600, .19, ('#4b5e36', '#bcc8a0'), 'needles', flat=.85)
    sprays(tips, .27, 1800, .14, ('#66764c', '#c6cfae'), flat=.85)
    T = np.array([t[0] for t in tips])
    for i in S.rng.choice(len(T), 40):
        ball(.016, tuple(T[i]+S.rng.normal(0, .13, 3)), pick('gloss#3b3a2a', 'gloss#5d6a2c', 'gloss#2f2430'), s=(1, 1, 1.3), seg=8, rows=5)
    for i in range(6):
        a = i*1.1
        rock(rand(.12, .28), rand(.12, .22), rand(.08, .14), (.95*math.cos(a), .85*math.sin(a), -.01), 'stone#a89f8c', sub=2)
    grass(.75, 6, ('#6a6a38', '#c2b878'))


@asset('nature', 'willow-tree-weeping', NAT, 'tree lake')
def _():
    S.budget = 9000
    m = 'bark#6d5f4e'
    P, R = bole([(0, 0, -.05), (.1, 0, .7), (-.03, .06, 1.5), (.12, 0, 2.4), (.05, .02, 3.2), (.12, 0, 3.9)], [.36, .31, .28, .24, .17, .07], m, 26, 6, .9, 4, .8, .08, 5)
    tips = crown(P, R, m, 10, .42, 1.75, (4, 2), 52, .1, .11, (.55, .5), .52, .5, (8, 5, 3), .99)
    sprays(tips, .42, 2300, .22, ('#547a2c', '#bcd36a'), flat=.55)
    # hanging withes, each a chain of leafy sprays on a thin stem
    C, U, N, L, W, T = [], [], [], [], [], []
    lo, hi = lin('#557a2e'), lin('#bdd36c')
    A = [np.asarray(t[0]) for t in tips]
    for k in range(420):
        p = A[k % len(A)]+S.rng.normal(0, .2, 3)*[1, 1, .5]
        o = np.array([p[0], p[1], 0])
        o /= max(np.linalg.norm(o), .2)
        o = o+S.rng.normal(0, .25, 3)*[1, 1, 0]
        n = max(3, min(9, int((p[2]-rand(.35, 1.4))/.27)))
        q = [p]
        for i in range(n):
            t = i/n
            q.append(q[-1]+np.array([o[0]*.2*(1-t)**2.2+S.rng.normal(0, .02), o[1]*.2*(1-t)**2.2+S.rng.normal(0, .02), -.27*min(1, .25+t*1.9)]))
        q = np.array(q)
        if k % 4 == 0:
            tube(q, [.008, .003], 'wood#8a8a4a', 3, 0)
        c = lo+(hi-lo)*rand(.15, .95)
        for i in range(n):
            C.append(q[i])
            d = q[i+1]-q[i]
            U.append(d)
            N.append(o+S.rng.normal(0, .5, 3)*[1, 1, .3])
            L.append(np.linalg.norm(d)*1.35)
            W.append(.24*(1-.35*i/n))
            T.append(np.clip(c*rand(.82, 1.15)*(1+.18*i/n), 0, 1))
    N = np.array(N)
    flats(C, U, N, np.array(L), .62, 'spray', np.array(T), N+[0, 0, .3])
    grass(.7, 6)


@asset('nature', 'cypress-tree-italian', NAT, 'tree tall narrow')
def _():
    S.budget = 9000
    m = 'bark#6a5442'
    H = 7.2
    P, R = bole([(0, 0, -.04), (.02, 0, 1), (-.02, .02, 3), (.02, 0, 5), (0, 0, 6.9)], [.17, .14, .11, .07, .02], m, 18, 6, .7, 1, .4, .05, 4)
    f = lambda t: .62*math.sin(math.pi*min(1, (t*.93+.07))**.62)**.8*(1-.18*t)
    # dark core so no light leaks through
    lathe([(0, .5)]+[(max(.0, f(t)*.72), .5+(H-.55)*t) for t in np.linspace(.02, .98, 14)]+[(0, H-.1)], m='leaf#1e3420', seg=16)
    C, U, N, L, T = [], [], [], [], []
    lo, hi = lin('#25442a'), lin('#6f9650')
    n = 3000
    for i in range(n):
        t = (i+.5)/n
        a = i*2.39996
        g = 1+.13*math.sin(a*3+t*19)+.08*math.sin(t*43+a)
        r = f(t)*g*rand(.72, .96)
        o = np.array([math.cos(a), math.sin(a), 0])
        C.append(o*r+[0, 0, .38+(H-.6)*t])
        U.append(o*rand(.12, .42)+[0, 0, 1]+S.rng.normal(0, .1, 3))
        N.append(o+S.rng.normal(0, .25, 3))
        L.append(rand(.26, .42)*(1-.35*t))
        T.append((lo+(hi-lo)*rand(.05, .8))*rand(.85, 1.1))
    N = np.array(N)
    flats(C, U, N, np.array(L), .7, 'needles', T, N+[0, 0, .25])
    for i in range(26):  # cones
        a, t = rand(0, TAU), rand(.15, .8)
        r = f(t)*1.02
        blob(.03, (r*math.cos(a), r*math.sin(a), .5+(H-.6)*t), 'wood#8a7a5a', n=.18, freq=6, sub=1)
    for i in range(7):
        a = i*TAU/7
        limb((.1*math.cos(a), .1*math.sin(a), .35+.05*i), (math.cos(a), math.sin(a), 1.3), .7, .03, m, 6, 4, .1, .1)
    grass(.34, 6, ('#5a6434', '#b0ae6a'))


@asset('nature', 'baobab-tree', NAT, 'tree savanna africa')
def _():
    S.budget = 14000
    m = 'bark#8f7a68'
    P, R = bole([(0, 0, -.08), (.04, 0, .8), (-.04, .05, 2.0), (.06, 0, 3.3), (0, .02, 4.3), (.03, 0, 4.9)], [1.02, 1.04, .98, .84, .62, .34], m, 44, 9, .42, 5, .25, .06, 6)
    for i in range(9):  # buttress roots
        a = i*TAU/9+rand(-.15, .15)
        d = np.array([math.cos(a), math.sin(a)])
        l = rand(1.75, 2.2)
        s = np.array([-d[1], d[0]])*rand(-.3, .3)
        tube([(*(d*.95), .55), (*(d*1.25), .2), (*(d*l*.86+s*.5), .05), (*(d*l+s), -.08)], [.26, .2, .11, .03], m, 10, 4)
    tips = []
    for i in range(9):
        a = i*2.4
        up = i/9
        z = 3.5+1.25*up
        r = np.interp(z, P[:, 2], R)*.6
        d = np.array([math.cos(a), math.sin(a), .55+up*1.0])
        pts, e = limb((r*math.cos(a), r*math.sin(a), z), d, rand(1.35, 1.8)*(1-.15*up), .27*(1-.35*up), m, 12, 7, .15, .06, .3, 3)
        rr = np.linspace(.27*(1-.35*up), .08, len(pts))
        tips += crown(pts, rr, m, 4, .5, .8, (3, 2), 52, .19, .12, (.55, .5), .6, .3, (5, 4, 3), 1.)
    sprays(tips, .24, 3900, .2, ('#4f6d34', '#b2c872'), flat=.6)
    T = [t[0] for t in tips]
    for i in S.rng.choice(len(T), 12, replace=False):  # hanging fruit pods
        p = T[i]
        l = rand(.18, .4)
        rod(p, p-[0, 0, l], .006, 'wood#6b5a40', seg=4)
        ball(.055, tuple(p-[0, 0, l+.08]), 'fur#8a8a52', s=(1, 1, 1.75), seg=12, rows=8)
    for i in range(5):
        a = i*1.3+.4
        rock(rand(.25, .5), rand(.2, .4), rand(.14, .28), (2.0*math.cos(a), 1.9*math.sin(a), -.02), 'stone#a08a72', sub=2)
    grass(1.75, 9, ('#8a7a3c', '#d8c47a'))


@asset('nature', 'bonsai-pine', HOME+' walking-sim', 'tree japanese pot')
def _():
    m = 'bark~.3#5f4636'
    # glazed tray with a lipped rim, cloud feet and an unglazed foot line
    g = 'ceramic#2f5566'
    o = lambda k, d: rrect(.44*k, .29*k, .05*k, 6)
    rows = [np.c_[o(k, 0), np.full(len(o(k, 0)), z)] for k, z in ((.84, .022), (.9, .03), (.955, .06), (.985, .085), (.99, .092), (1.05, .096), (1.06, .104), (1.05, .112), (.985, .112), (.965, .106), (.95, .08), (.3, .078))]
    loft(rows, g, soft=40)
    for sx in sides():
        for sy in sides():
            with at(sx*.15, sy*.09, 0):
                rextr(roundpoly([(-.045, 0), (.045, 0), (.05, .03), (-.05, .03)], .014), .05, .008, m=g)
    for sy in sides():  # incised panel on the long sides
        extr(rrect(.3, .036, .01, 4, 0, .062), .004, (0, sy*.1405, 0), 'ceramic#3f6b7d', b=.001, holes=[rrect(.288, .026, .008, 4, 0, .062)])
    blob(1, (0, 0, .088), 'soil~.3', (.205, .132, .03), n=.12, freq=6, sub=3)
    # trunk sweeps left and back over the pot
    pts = [(.07, 0, .09), (.045, -.012, .15), (-.03, .0, .2), (-.05, .012, .26), (.01, .01, .315), (.045, 0, .37), (.02, -.005, .43), (.0, 0, .47)]
    P, R = bole(pts, [.040, .034, .031, .027, .022, .017, .012, .006], m, 22, 6, .95, 5, 2.2, .11, 7)
    for i in range(7):
        a = i*TAU/7+.3
        d = np.array([math.cos(a), math.sin(a)*.8])
        tube([(.07+d[0]*.022, d[1]*.022, .118), (.07+d[0]*.05, d[1]*.05, .106), (.07+d[0]*.088, d[1]*.085, .092)], [.013, .009, .003], m, 8, 4)
    with at(-.045, -.022, .205, (10, -20, 0)):  # bleached deadwood
        tube([(0, 0, 0), (-.02, -.02, .03), (-.05, -.026, .045), (-.07, -.02, .075)], [.009, .006, .004, .0008], 'wood~.3#d8cdb8', 8, 4)
    pads = [((-.05, .012, .27), (-.19, -.03, .285), .078, 1), ((.012, .01, .32), (.165, .02, .325), .076, 1), ((.045, 0, .375), (-.075, .05, .395), .062, .9), ((.03, 0, .40), (.10, -.045, .42), .056, .9), ((-.03, 0, .22), (-.105, -.09, .22), .05, .8), ((.0, 0, .47), (.0, 0, .492), .072, 1)]
    C, U, N, T, L = [], [], [], [], []
    lo, hi = lin('#24472a'), lin('#7fa648')
    for a, b, r, k in pads:
        a, b = np.array(a), np.array(b)
        mid = (a+b)/2+[0, 0, .012]
        if np.linalg.norm(b-a) > .03:
            tube([a, mid, b-[0, 0, .012]], [.009, .0065, .003], m, 8, 5)
            for q in range(6):
                t = q*TAU/6
                e = b+[r*.75*math.cos(t), r*.6*math.sin(t), -.004]
                tube([mid+(b-mid)*.5, (b+e)/2-[0, 0, .012], e], [.004, .003, .001], m, 5, 2)
        ball(r*.8, tuple(b), 'leaf#1c3420', s=(1, .85, .26), seg=14, rows=8)
        for i in range(int(330*k)):
            t = i*2.4
            q = math.sqrt((i+.5)/(330*k))
            o = np.array([q*math.cos(t), q*.86*math.sin(t), 0])
            C.append(b+o*r+[0, 0, r*.42*(1-q*q)**.7-.008+rand(-.006, .004)])
            U.append(o*.9+[0, 0, 1-.35*q]+S.rng.normal(0, .18, 3))
            N.append(o*.5+[0, 0, .6]+S.rng.normal(0, .4, 3))
            T.append((lo+(hi-lo)*rand(.15, 1))*rand(.85, 1.1))
            L.append(rand(.02, .031))
    N = np.array(N)
    flats(C, U, N, np.array(L), .9, 'needles', T, N*.6+[0, 0, .6])
    # moss, stones, raked gravel edge
    for x, y, r in ((-.1, -.04, .07), (.0, .06, .06), (.14, -.05, .05), (-.04, -.085, .05)):
        moss(r, (x, y, .12), (1.3, .9, .3))
    rock(.075, .05, .05, (-.135, .045, .1), 'stone~.3#77787c', sub=3)
    rock(.04, .035, .025, (-.09, .08, .1), 'stone~.3#8a867d', sub=2)


@asset('nature', 'bamboo-grove', NAT+' stealth-action', 'plant asia')
def _():
    S.budget = 9000
    P, N, Q, M = [], [], [], []
    for i in range(17):
        a, q = i*2.4, .16*math.sqrt(i+.5)
        x, y = 1.35*q*math.cos(a), 1.1*q*math.sin(a)
        h, r = rand(3.6, 5.4)*(1-.12*(i > 11)), rand(.032, .052)
        lx, ly = x*rand(.25, .6)+rand(-.2, .2), y*rand(.25, .6)+rand(-.2, .2)
        c = pick('#7f9a3c', '#8fa84a', '#6f8c38', '#a5ad58')
        f = lambda t: np.array([x+lx*t**2.2, y+ly*t**2.2, h*t*(1-.06*t)])
        n = int(h/.32)
        zs = np.linspace(0, 1, n+1)**.93
        pts, rr = [], []
        for j in range(n):  # one skin with a swollen, pale ring at each node
            t0, t1 = zs[j], zs[j+1]
            k = r*(1-.62*t0)
            for t, g in ((t0+.0005, 1.0), (t0+.003, 1.18), (t0+.008, .97)):
                pts.append(f(t))
                rr.append(k*g)
        pts.append(f(1))
        rr.append(.004)
        tube(pts, rr, 'paint'+c, 9, 0, soft=50)
        for j in range(1, n):
            k = r*(1-.62*zs[j])
            with at(*f(zs[j])):
                lathe([(k*1.02, -.014), (k*1.1, -.004), (k*1.0, .0)], m='paint#d8d6b0', seg=9)
            if j > n*.3:
                for s in range(2 if j > n*.5 else 1):
                    b = rand(0, TAU)
                    d = np.array([math.cos(b), math.sin(b), rand(.45, .9)])
                    l = rand(.45, .85)*(1.1-.4*zs[j])
                    e = np.array([f(zs[j])+d*l*u+[0, 0, -.22*l*u*u] for u in np.linspace(0, 1, 5)])
                    tube(e, [.0065, .0015], 'paint#8a9a4a', 3, 0)
                    for u in np.linspace(.4, 1, 4):
                        w = [np.interp(u, np.linspace(0, 1, 5), e[:, v]) for v in range(3)]
                        for _ in range(3):
                            P.append(np.array(w)+S.rng.normal(0, .015, 3))
                            N.append(np.array([d[0]*.2, d[1]*.2, 1])+S.rng.normal(0, .3, 3))
                            Q.append(d*[1, 1, 0]*.9+[0, 0, -.45])
    leaves(P, N, .21, .034, ('#3f6a26', '#b2cc5c'), wide=.32, fold=.18, droop=.35, up=np.array(Q))
    for i in range(6):  # new shoots in papery sheaths
        a = i*1.1+.3
        with at(.62*math.cos(a), .55*math.sin(a), 0, (0, rand(-8, 8), 0)):
            h = rand(.2, .5)
            lathe([(.045, 0), (.042, h*.3), (.026, h*.7), (0, h)], m='wood~.4#8a6f45', seg=12, soft=50)
            for k in range(4):
                with at(0, 0, h*.18*k, (0, 0, k*137)):
                    leaf(h*.55, .07, (.034-.006*k, 0, 0), 'leaf#a08a50', (0, -78, 0), .1, .3, 3)
    blob(1, (0, 0, -.01), 'soil', (.95, .85, .07), n=.12, freq=4, sub=3)
    fallen(130, .1, .95, .16, .028, ('#a08a4c', '#d2bd78'))
    for i in range(5):
        a = i*1.3
        rock(rand(.14, .28), rand(.12, .24), rand(.1, .18), (.82*math.cos(a), .74*math.sin(a), 0), 'stone#7d7f78', sub=2)
        moss(.1, (.82*math.cos(a), .74*math.sin(a), .16), (1.1, .9, .4))
