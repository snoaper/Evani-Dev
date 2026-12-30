"""Batch 2: fruit and vegetables with modelled skins, painted ripeness and real calyxes, stems and leaves."""
import detail
from batch_02_kit import *  # noqa: F401,F403


def tone(*stops):
    """Colour ramp f(t) in linear light from (position, hex) stops."""
    x = [s[0] for s in stops]
    c = np.array([lin(s[1]) for s in stops])
    return lambda t: np.stack([np.interp(np.asarray(t, float), x, c[:, k]) for k in range(3)], -1)


def even(kind, c):
    """Undo the darkening a detail map brings, for painted skins."""
    m = forge_kind(kind)
    return np.clip(c/(detail.mean(m) if m else 1), 0, 1)


def forge_kind(kind):
    return KINDS[kind.partition('~')[0]][3]


def skin(P, m, col, seg=40, sm=3, warp=None, soft=75, at_=(0, 0, 0), rot=(0, 0, 0)):
    """Turned skin with a free warp(V, angle, t) and a painted colour col(V, angle, t)."""
    P = spline(P, sm) if sm else np.asarray(P, float)
    P[:, 0] = np.maximum(P[:, 0], 0)
    n = len(P)
    d = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    t = np.repeat(d/d[-1], seg)
    a = np.tile(np.arange(seg)*TAU/seg, n)
    r, z = np.repeat(P[:, 0], seg), np.repeat(P[:, 1], seg)
    V = np.c_[r*np.cos(a), r*np.sin(a), z]
    if warp:
        V = warp(V, a, t)
    i, j = np.meshgrid(np.arange(n-1), np.arange(seg), indexing='ij')
    A, B = (i*seg+j).ravel(), (i*seg+(j+1) % seg).ravel()
    F = np.vstack([np.c_[A, B, B+seg], np.c_[A, B+seg, A+seg]])
    return emit(V, F, m+'#ffffff', at_, rot, soft=soft, tint=even(m, col(V, a, t)))


def speckle(V, f, seed, lo=.55, hi=.8):
    return step(.5+.5*waves(V, f, seed), lo, hi)


def greenleaf(L, W, at_=(0, 0, 0), rot=(0, 0, 0), shape=.4, droop=.3, fold=.2, veins=7, c=('#3c6b28', '#a3c668'), lobes=0, teeth=0., curl=0., nu=16, nv=10, t=0):
    """Leaf blade along +X with a painted midrib and side veins, optionally lobed or toothed."""
    u, v = np.meshgrid(np.linspace(0, 1, nu+1), np.linspace(-1, 1, nv+1), indexing='ij')
    if lobes:
        # palmate: polar sheet round the stalk end
        th = v*math.radians(152)
        k = .5+.5*np.abs(np.cos(th*lobes/2*180/152*.98))**.75
        k = k*(1-.28*np.abs(v)**2)
        k = k*(1+teeth*np.sin(np.abs(th)*34)*u**3)
        x, y = L*u*k*np.cos(th)*.8+L*.12*u, W*u*k*np.sin(th)*.72
        rib = np.abs(np.sin(th*lobes/2*180/152*.98))
        vein = np.exp(-(rib/.10)**2)*(1-.4*u)
        z = -droop*L*u**2*(.5+.5*np.abs(v))+fold*L*.10*np.abs(rib)*u+curl*L*.05*np.sin(th*5)*u**2
    else:
        s = np.where(u < shape, u/shape, (1-u)/(1-shape))
        h = W/2*np.sin(np.clip(s, 0, 1)*math.pi/2)**.85+W*.006
        h = h*(1+teeth*np.sin(u*70)*(np.abs(v) > .8))
        x, y = L*(u-.12*droop*u*u)+np.abs(v)*0, v*h
        z = np.abs(y)*fold-droop*L*u*u+curl*W*.09*np.sin(u*17+np.sign(v))*np.abs(v)**2
        q = (u*veins-np.abs(v)*1.15) % 1
        vein = np.maximum(np.exp(-(np.abs(v)/.07)**2), .55*np.exp(-((q-.5)/.14)**2)*(1-np.abs(v)**4))
        z = z+W*.012*(vein-.3)
    V = np.stack([x, y, z], -1).reshape(-1, 3)
    i, j = np.meshgrid(np.arange(nu), np.arange(nv), indexing='ij')
    A = (i*(nv+1)+j).ravel()
    F = np.vstack([np.c_[A, A+nv+1, A+nv+2], np.c_[A, A+nv+2, A+1]])
    a, b = lin(c[0]), lin(c[1])
    k = np.clip(np.ravel(vein)*.75+.18*waves(V/L, 5, 2)+.1, 0, 1).reshape(-1, 1)
    return emit(V, F, 'leaf#ffffff', at_, rot, soft=70, tint=np.clip(a+(b-a)*k, 0, 1))


def stalk(pts, r, c='#6b7a38', m='leaf', seg=9, sm=5):
    return tube(pts, r, m+c if m != 'leaf' else 'skin~.5'+c, seg, sm, soft=70)


@asset('food', 'orange-citrus', FOOD+' virtual-pet', 'fruit')
def _():
    col = tone((0, '#d9741a'), (.3, '#f28a1c'), (.8, '#f59a26'), (.95, '#d9952e'), (1, '#9aa040'))

    def warp(V, a, t):
        k = 1+.012*np.sin(3*a+1)+.004*waves(V/.04, 3, 4)
        V = V*np.c_[k, k, np.ones_like(k)]
        V[:, 2] -= .0022*np.exp(-((1-t)/.05)**2)*(1+.4*np.cos(9*a))
        V[:, 2] += .0014*np.exp(-(t/.035)**2)*(1+.5*np.cos(7*a))
        return V
    a_ = np.linspace(-math.pi/2, math.pi/2, 37)
    skin(np.c_[.04*np.cos(a_), .0385+.0385*np.sin(a_)], 'skin', lambda V, a, t: col(t)*(1+.05*waves(V/.04, 5, 9))[:, None], 72, 2, warp)
    with at(0, 0, .0752):
        for i in ring(5, .0012, 10):
            with at(rot=(0, 78, 0)):
                extr([(-.0016, 0), (.0016, 0), (.0011, .0034), (0, .0046), (-.0011, .0034)], .0007, m='skin~.3#7d8a40', plane='yz', b=.0002)
        lathe([(.0021, 0), (.0024, .001), (.0017, .0022), (.0012, .0035), (0, .0036)], m='wood~.2#7a6a3c', seg=12)
    stalk([(0, 0, .078), (.001, 0, .083), (.004, .001, .086)], [.0011, .0009], '#6b7a38')
    greenleaf(.052, .026, (.003, .001, .0855), (0, -14, 24), .45, .28, .25, 9, ('#2f6424', '#9cc256'), curl=.6)
    greenleaf(.036, .018, (.002, 0, .084), (0, -30, 190), .45, .3, .25, 8, ('#38702a', '#a8ca62'), curl=.5)


@asset('food', 'pear-green', FOOD+' virtual-pet', 'fruit')
def _():
    col = tone((0, '#8f9a3a'), (.12, '#a9b842'), (.45, '#b7c650'), (.8, '#c3c95c'), (.97, '#a99a4c'))

    def paint(V, a, t):
        c = col(t)
        blush = np.clip(np.cos(a-.6), 0, 1)**1.6*np.exp(-((t-.42)/.24)**2)
        c = mix(c, '#cf6a3a', np.clip(blush*(.8+.35*waves(V/.03, 6, 3)), 0, .72))
        c = mix(c, '#7f6a34', speckle(V/.03, 34, 6, .8, .97)*.22)
        return mix(c, '#8a6f3c', np.exp(-((1-t)/.035)**2)*.6)

    def warp(V, a, t):
        k = 1+.018*np.sin(2*a+.4)+.02*np.sin(5*a)*np.exp(-(t/.16)**2)
        V = V*np.c_[k, k, np.ones_like(k)]
        V[:, 0] += .004*np.clip(t-.45, 0, 1)**1.5*3
        return V
    skin([(0, .006), (.007, .003), (.013, .0), (.026, .006), (.0345, .02), (.0365, .036), (.032, .054), (.0235, .071), (.0175, .085), (.0125, .0955), (.006, .0995), (0, .0985)], 'gloss', paint, 52, 4, warp)
    for i in ring(5, .004, 0):
        with at(0, 0, .004, (0, 140, 0)):
            extr([(-.0013, 0), (.0013, 0), (0, .0045)], .0004, m='wood~.2#4f4226', plane='yz', b=0)
    tube([(.0045, 0, .097), (.0055, .0005, .106), (.0095, .001, .117), (.0145, .0015, .1245)], [.0021, .0014, .0015, .0021], 'wood~.2#6a4d2c', 10, 5)
    greenleaf(.055, .028, (.0065, 0, .108), (0, -22, -28), .42, .3, .22, 10, ('#3a6f28', '#a6cb62'), teeth=.03, curl=.7)


def tomato(r, p, rot=(0, 0, 0), ripe=1., seed=1, n=44):
    x, y, z = p
    with at(x, y, z, rot):
        col = tone((0, '#c2261a'), (.6, '#d8331f'), (.88, '#d9502a'), (1, '#a8762c')) if ripe > .8 else tone((0, '#d9822a'), (.55, '#dd7a2a'), (.85, '#b99a3a'), (1, '#7f9a3c'))

        def warp(V, a, t):
            s = np.clip((t-.45)/.55, 0, 1)**1.2
            k = 1-.05*s*(np.cos(6*a+seed) < 0)*np.abs(np.cos(6*a+seed))+.012*np.sin(3*a+seed)
            V = V*np.c_[k, k, np.ones_like(k)]
            V[:, 2] -= r*.05*s*np.clip(-np.cos(6*a+seed), 0, 1)
            return V
        skin(np.array([(0, -.80), (.2, -.82), (.62, -.68), (.94, -.28), (1.0, .08), (.88, .46), (.58, .71), (.3, .75), (.1, .66), (0, .62)])*r, 'gloss', lambda V, a, t: col(t)*(1+.04*waves(V/r, 4, seed))[:, None], n, 3, warp)
        ball(r*.04, (0, 0, -r*.8), 'wood~.2#7a5a34', s=(1, 1, .4), seg=10, rows=6)
        # calyx of five curling sepals and the knuckled stalk
        for i in ring(5, 0, rand(0, 60)):
            greenleaf(r*rand(.72, .92), r*.24, (r*.03, 0, r*.66), (0, -18, rand(-8, 8)), .28, rand(.32, .55), .25, 5, ('#3f7a2a', '#86b04c'), nu=9, nv=4, curl=.4)
        lathe([(r*.10, 0), (r*.085, r*.06), (r*.06, r*.12), (0, r*.12)], (0, 0, r*.62), 'skin~.4#5f8a38', 12)
        return


@asset('food', 'tomato-vine', FOOD+' virtual-pet', 'vegetable')
def _():
    T = [(.034, (-.062, -.004, .0275), (6, -22, 0), 1.), (.036, (.002, -.03, .029), (22, -4, 40), 1.), (.034, (.066, .002, .0275), (4, 20, 80), 1.), (.031, (.014, .044, .025), (-26, 6, 20), 1.), (.025, (-.046, .056, .0202), (-24, -14, 50), .5)]
    vine = spline([(-.1, .012, .066), (-.06, .008, .072), (0, .004, .076), (.05, .006, .072), (.098, .0, .062), (.112, -.004, .058)], 5)
    tube(vine, [.0034, .003, .003, .0028, .0024, .0014], 'skin~.4#5f8a38', 10, 0)
    for k, (r, p, rot, ripe) in enumerate(T):
        tomato(r, p, rot, ripe, k)
        M = rotm(rot)
        a = np.array(p)+M @ [0, 0, r*.72]
        j = np.argmin(np.linalg.norm(vine-a*[1, .4, 1], axis=1))
        b = vine[j]
        mid = a+M @ [0, 0, r*.34]
        tube([a, mid, (mid+b)/2+[0, 0, .004], b], [.0021, .0018, .002, .0026], 'skin~.4#5f8a38', 9, 4)
        ball(.0031, tuple(mid), 'skin~.4#6f9442', s=(1, 1, .8), seg=15, rows=9)
    n = 90  # fine hairs on the vine
    k = S.rng.integers(0, len(vine), n)
    d = S.rng.normal(size=(n, 3))
    d /= np.linalg.norm(d, axis=1)[:, None]
    strands([[vine[i], vine[i]+q*.0055] for i, q in zip(k, d)], .00035, 'leaf', ('#a8c878', '#dbe8b8'))
    greenleaf(.055, .034, (-.085, .012, .071), (0, 12, 140), .4, .4, .2, 6, ('#3a7028', '#8fb850'), teeth=.12, curl=1.2)


@asset('food', 'eggplant-purple', FOOD+' virtual-pet', 'vegetable aubergine')
def _():
    with at(0, 0, .0365, (0, 0, 0)):
        L = .165
        c = spline([(-.085, 0, 0), (-.05, .004, -.001), (0, .004, .0005), (.045, 0, .0065), (.078, -.004, .014)], 8)
        rr = spline([(0, .004), (.03, .018), (.12, .0305), (.3, .0375), (.5, .0345), (.7, .0265), (.88, .0205), (1, .017)], 4)
        t = np.linspace(0, 1, len(c))
        R = np.interp(t, rr[:, 0], rr[:, 1])
        R[0] = .001
        n = 44
        a = np.arange(n)*TAU/n
        T = np.gradient(c, axis=0)
        T /= np.linalg.norm(T, axis=1)[:, None]
        rows = []
        for i in range(len(c)):
            v = np.cross([0, 0, 1.], T[i])
            v /= np.linalg.norm(v)
            w = np.cross(T[i], v)
            k = R[i]*(1+.012*np.sin(5*a)+.01*np.sin(3*a+t[i]*4))
            rows.append(c[i]+v*(k*np.cos(a))[:, None]+w*(k*np.sin(a))[:, None])
        p = loft(rows, 'gloss#ffffff', soft=80)
        q = np.clip((p.local[:, 0]+.085)/L, 0, 1)
        col = tone((0, '#2c1030'), (.1, '#35133c'), (.75, '#3d1747'), (.9, '#6a3a6c'), (1, '#b9a9a0'))(q)
        p.tint = np.clip(col*(1+.10*waves(p.local/.05, 4, 7))[:, None], 0, 1)
        # leathery cap with pointed lobes, thorns and a cut stalk
        with at(.0775, -.004, .0138, (0, 74, -6)):
            P = [(.0205, -.02), (.0195, -.008), (.0165, 0), (.011, .007), (.0068, .012), (.0055, .02), (.0056, .031), (.0064, .038), (.0056, .0392), (0, .0385)]

            def warp(V, a_, t_):
                k = 1+.07*np.cos(5*a_)*np.clip(1-t_*1.6, 0, 1)
                V = V*np.c_[k, k, np.ones_like(k)]
                V[:, 2] += -.020*np.clip(np.cos(5*a_), -1, 1)*np.clip(1-t_*3, 0, 1)
                return V
            skin(P, 'skin~.4', lambda V, a_, t_: mix(tone((0, '#4f7a30'), (.5, '#5f8a3a'), (.93, '#7a8f4a'), (1, '#c9c28a'))(t_), '#3a4a2a', speckle(V/.02, 9, 3)*.5), 40, 3, warp)
            for i in range(9):
                b, z = i*2.4, rand(-.006, .008)
                r = np.interp(z, [-.008, 0, .007], [.0195, .0165, .011])
                rod((r*math.cos(b), r*math.sin(b), z), (r*1.18*math.cos(b), r*1.18*math.sin(b), z+.003), .0006, 'skin~.4#c9c28a', .0001, 5)


@asset('food', 'pumpkin-orange', FOOD+' virtual-pet', 'vegetable halloween autumn')
def _():
    N = 11
    lob = S.rng.uniform(-.12, .12, N)
    P = [(0, .034), (.03, .014), (.065, .002), (.1, .004), (.138, .034), (.158, .08), (.156, .115), (.135, .155), (.098, .18), (.06, .182), (.032, .168), (0, .158)]

    def rib(a):
        u = a*N/TAU+.35*np.sin(a+1)*.5
        return np.abs(np.sin(u*math.pi))**.55, np.floor(u).astype(int) % N

    def warp(V, a, t):
        g, i = rib(a)
        s = np.sin(np.clip(t, 0, 1)*math.pi)**.5
        k = 1-.105*(1-g)*(.4+.6*s)+lob[i]*.25*g*s+.008*waves(V/.1, 5, 5)
        V = V*np.c_[k, k, np.ones_like(k)]
        V[:, 2] += .007*(g-.5)*np.clip((t-.6)/.4, 0, 1)+.006*np.sin(a+2)*t
        return V

    def paint(V, a, t):
        g, i = rib(a)
        c = tone((0, '#c98a3a'), (.15, '#d9761c'), (.6, '#e5801c'), (.9, '#d9741a'), (1, '#8a7a38'))(t)
        c = mix(c, '#a8500f', (1-g)*.75)
        c = mix(c, '#f0a24a', speckle(V/.1, 10, 4, .75, .95)*.35)
        return mix(c, '#b89a5a', speckle(V/.1, 22, 8, .88, .97)*.5)
    skin(P, 'skin~1.4', paint, 132, 3, warp)
    # ridged, twisted stalk flaring into the crown
    p = spline([(0, 0, .152), (.002, 0, .178), (.01, .004, .205), (.03, .008, .226), (.044, .01, .232)], 5)
    rr = np.interp(np.linspace(0, 1, len(p)), [0, .18, .45, .8, 1], [.036, .018, .0125, .0125, .0165])
    a = np.arange(30)*TAU/30
    rows = []
    T = np.gradient(p, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    for i in range(len(p)):
        v = np.cross(T[i], [0, 1., 0])
        v /= np.linalg.norm(v)
        w = np.cross(T[i], v)
        k = rr[i]*(1+.20*np.cos(5*(a+i*.09))*(1.2 if i < 5 else .8))
        rows.append(p[i]-v*(k*np.cos(a))[:, None]+w*(k*np.sin(a))[:, None])
    q = loft(rows, 'wood~.4#ffffff', soft=60, grain='z')
    z = np.repeat(np.linspace(0, 1, len(p)), 30)
    q.tint = even('wood', mix(tone((0, '#7d8a3c'), (.35, '#7a7a40'), (1, '#8a7348'))(np.resize(z, len(q.V))), '#4f4a28', np.resize(np.tile(.5-.5*np.cos(5*a), len(p)), len(q.V))*.5))
    t = np.linspace(0, 1, 46)
    tube(np.c_[.02+.10*t+.012*np.cos(t*26)*t, .02+.05*t+.012*np.sin(t*26)*t, .196+.02*np.sin(t*3)-.018*t*t+.004*np.sin(t*26)], [.0026, .0018, .0007], 'skin~.4#7f9444', 6, 0)
    greenleaf(.15, .16, (-.008, -.006, .192), (0, -2, 215), .4, .42, .3, 6, ('#3a6a2a', '#9aba5a'), lobes=5, teeth=.03, curl=1.4, nu=14, nv=36)
    tube([(0, 0, .185), (-.02, -.014, .198), (-.03, -.02, .194)], [.004, .003], 'skin~.4#7f9444', 8, 3)


@asset('food', 'banana-bunch', FOOD+' maze-chase', 'fruit')
def _():
    S.budget = 14000
    ends = []
    for i, (yaw, tilt, s) in enumerate(((-34, 4, .96), (-16, -2, 1.03), (3, 0, 1.0), (21, 3, 1.04), (40, 7, .94), (-9, 26, .86))):
        with at(0, 0, .148, (0, 0, yaw), s):
            with at(rot=(0, -tilt, 0)):
                c = spline([(.004, 0, .004), (.016, 0, -.004), (.034, 0, -.018), (.066, 0, -.052), (.079, 0, -.095), (.066, 0, -.136), (.050, 0, -.156), (.0455, 0, -.1625)], 5)
                t = np.linspace(0, 1, len(c))
                R = np.interp(t, [0, .1, .2, .32, .5, .75, .88, .95, 1], [.0062, .0062, .0078, .0145, .0182, .017, .0115, .0055, .0046])
                T = np.gradient(c, axis=0)
                T /= np.linalg.norm(T, axis=1)[:, None]
                n = 25
                a = np.arange(n)*TAU/n
                ph = rand(-.2, .2)
                f = 1+.075*np.cos(5*(a+ph))+.018*np.cos(10*(a+ph))
                rows = []
                for j in range(len(c)):
                    w = np.cross(T[j], [0, 1., 0])
                    rows.append(c[j]+w*(R[j]*f*np.cos(a))[:, None]+np.array([0, 1., 0])*(R[j]*f*np.sin(a))[:, None])
                p = loft(rows, 'gloss#ffffff', soft=40)
                V = p.local
                q = np.repeat(t, n)
                q = q if len(q) == len(V) else np.array([t[np.argmin(np.linalg.norm(c-v, axis=1))] for v in V])
                col = tone((0, '#7a7a34'), (.1, '#a3a83c'), (.22, '#d8c23c'), (.4, '#f2cd38'), (.8, '#f0c832'), (.92, '#c9b03a'), (.965, '#4a3820'), (1, '#2a1d12'))(q)
                ang = np.resize(np.tile(a, len(c)), len(V))
                col = mix(col, '#b98a28', np.clip(np.cos(5*(ang+ph)), 0, 1)**10*.35)
                col = mix(col, '#5a3a1c', speckle(V/.03, 16, 11+i, .84, .93)*.8*(q > .2)*(q < .93))
                p.tint = np.clip(col, 0, 1)
                ball(.0043*1.0, tuple(c[-1]+[-.0008, 0, -.0006]), 'wood~.2#2a1d12', s=(1, 1, .5), seg=10, rows=6)
    # crown cut from the stem
    blob(1, (.006, 0, .150), 'wood~.3#7d7a3c', (.0165, .0175, .014), n=.14, freq=3, sub=3)
    lathe([(.0105, 0), (.0098, .012), (.0092, .021), (.0086, .0222), (0, .0216)], (.0, 0, .156), 'wood~.3#8a843f', 16, rot=(0, -16, 0))
    torus(.0055, .0006, (-.0061, 0, .1772), 'wood~.3#4a3f22', (0, -16, 0), seg=14, seg2=5)


def vineleaf(r, at_, rot, seed=1):
    """Palmate vine leaf growing along +X: five toothed lobes, sunken veins, a stalk and a paler underside."""
    na, nr = 100, 9
    a = np.linspace(-math.radians(162), math.radians(162), na+1)
    lob = np.radians([0, 52, -52, 112, -112])
    size = np.array([1., .86, .86, .62, .62])
    R = np.max([s*(.50+.50*np.clip(np.cos((a-l)*2.35), 0, 1)**.8*(abs(a-l) < .67)) for s, l in zip(size, lob)], 0)
    R *= 1-.075*(np.abs((a*17/math.pi) % 1-.5)*2)+.02*np.sin(a*5+seed)
    d = np.min([np.abs(a-l) for l in lob], 0)  # angle from the nearest main vein
    t = np.linspace(0, 1, nr+1)
    x, y = np.outer(t, R*np.cos(a)), np.outer(t, R*np.sin(a))
    vein = np.exp(-(d[None]*t[:, None]/.035)**2)
    side = .5+.5*np.sin((t[:, None]*7-d[None]*5)*TAU)
    z = .16*t[:, None]**1.2*np.minimum(d, .5)[None]-.42*t[:, None]**2*(.75+.25*np.cos(a*2+seed))+.05*np.sin(a*3+seed)*t[:, None]**2+.012*side*(1-vein)
    V = np.stack([x, y, z], 2).reshape(-1, 3)*r
    c = mix(np.repeat(lin('#3f7229')[None], len(V), 0), '#7fa845', (.25*side+.25*t[:, None]).ravel())
    c = mix(c, '#b9d080', (.8*vein*(t[:, None] > 0)).ravel())
    c = mix(c, '#a8863c', (.55*np.clip(t[:, None]-.86, 0, 1)/.14*np.ones_like(a)).ravel())
    n = na+1
    F = np.array([q for i in range(nr) for j in range(na) for q in ((i*n+j, (i+1)*n+j, (i+1)*n+j+1), (i*n+j, (i+1)*n+j+1, i*n+j+1)) if i or q[0] != q[2]-1])
    with at(*at_, rot=rot):
        emit(V, F, 'skin~.5#ffffff', soft=60, tint=np.clip(c, 0, 1)/detail.mean('skin'))
        emit(V-[0, 0, r*.008], F[:, ::-1], 'skin~.6#ffffff', soft=60, tint=np.clip(mix(c, '#b4c48c', np.full(len(c), .55)), 0, 1)/detail.mean('skin'))
        tube([(-.3*r, 0, .10*r), (-.12*r, 0, .05*r), (.02*r, 0, -.004*r)], [r*.022, r*.018, r*.02], 'skin~.4#8fa850', 7, 3)


@asset('food', 'grapes-purple', FOOD, 'fruit wine')
def _():
    S.budget = 12000
    C = []
    n = 104
    for i in range(n):  # pack berries along the bunch without letting them cross
        f = (i+.5)/n
        for _ in range(40):
            z = .012+.150*f+rand(-.006, .006)
            R = .010+.046*math.sin(math.pi*min(1, f*.64+.05))**1.1
            a = rand(0, TAU)
            k = rand(.62, 1.0)
            r = rand(.0108, .0132)
            p = np.array([R*math.cos(a)*k, R*math.sin(a)*k*.92, z])
            if all(np.linalg.norm(p-q) > (r+s)*.82 for q, s in C):
                break
        C.append((p, r))
    for i, (p, r) in enumerate(C):
        h = pick('#4b1d60', '#5a2872', '#3d1650', '#64305f')
        o = np.array([p[0], p[1], 0])
        ax = np.array([0, 0, .168])-p
        rot = (math.degrees(math.atan2(-ax[1], math.hypot(ax[0], ax[2]))), math.degrees(math.atan2(ax[0], ax[2])), 0)
        with at(*p, rot=rot):
            q = ball(r, (0, 0, 0), 'gloss#ffffff', s=(1, 1, 1.12), seg=15, rows=9)
            bloom = np.clip(.5+.6*waves(q.V/.012, 2.2, 5), 0, 1)
            q.tint = np.clip(mix(np.repeat(lin(h)[None], len(q.V), 0), '#9a86b4', bloom*.42), 0, 1)
        s = p+(np.array([0, 0, min(.166, p[2]+.028)])-p)*.8
        rod(p+(s-p)*.3, s, .0008, 'skin~.4#8a8f4a', .0011, 5)
    tube([(0, 0, .02), (.002, .001, .08), (0, 0, .15), (.002, 0, .175), (.006, .002, .196)], [.0012, .002, .0028, .003, .003], 'wood~.2#7a7a42', 8, 4)
    tube([(-.034, .006, .206), (-.008, .003, .199), (.016, 0, .198), (.042, -.004, .203)], [.0044, .0040, .0040, .0046], 'wood~.2#6a4d30', 12, 5)
    for x, z, s in ((-.034, .206, -1), (.042, .203, 1)):
        cyl(.0040, .0008, (x+s*.0003, .006 if s < 0 else -.004, z), 'wood~.2#c9a878', axis='x', seg=12, b=0)
    vineleaf(.050, (.018, -.002, .199), (0, 18, -48), 1)
    vineleaf(.036, (-.02, .004, .201), (0, 14, 215), 2)
    vineleaf(.030, (.034, .002, .202), (0, 4, 60), 3)
    t = np.linspace(0, 1, 40)
    tube(np.c_[.03+.03*t+.006*np.cos(t*24)*t, .01+.02*t+.006*np.sin(t*24)*t, .2+.012*np.sin(t*3)-.01*t], [.0011, .0009, .0004], 'skin~.4#8fa850', 6, 0)


@asset('food', 'watermelon-sliced', FOOD, 'fruit summer')
def _():
    S.budget = 20000
    rind = tone((0, '#2f6a2c'), (1, '#8fbf5c'))

    def stripes(V, a, t):
        j = a+.13*waves(V/.1, 6, 3)+.05*waves(V/.1, 17, 5)
        k = np.abs(np.cos(j*5))
        c = mix(rind(.62+.25*waves(V/.1, 9, 8)), '#1d4a24', step(k, .52, .74))
        c = mix(c, '#c9cf82', np.exp(-(((a-4.4)/.5)**2+((t-.5)/.16)**2))*.75)  # field spot
        return mix(c, '#5a5a30', np.exp(-(t/.03)**2)+np.exp(-((1-t)/.03)**2))
    with at(-.005, .075, .1, (0, 90, 8)):
        th = np.linspace(-math.pi/2, math.pi/2, 27)
        skin(np.c_[.1*np.cos(th)**.86, .138*np.sin(th)], 'gloss', stripes, 100, 0)
        tube([(0, 0, .135), (.004, 0, .15), (.014, .003, .16), (.022, .008, .158)], [.0055, .0036, .003, .0034], 'wood~.3#7a7a44', 10, 5)
    # two wedges with crisp flesh, pale rim and seeds sitting in hollows
    for x, y, yaw, ang, s in ((-.075, -.105, 14, 0, 1.), (.075, -.12, -18, 0, .94)):
        with at(x, y, 0, (0, 0, yaw), s):
            R, w = .1, .021
            lv = ((.0, '#d8322c'), (.78, '#e04438'), (.86, '#ec7a66'), (.915, '#e9e6b8'), (.955, '#cfe0a0'), (.99, '#5f9440'))
            n, m_ = 40, 16
            col = tone(*lv)
            # wedge stands on its round rind: centre of the circle is above the table
            Z = R*1.0
            th = np.linspace(math.radians(188), math.radians(352), n+1)
            for sd in sides():
                g = np.linspace(0, 1, m_+1)**.75
                U, TH = np.meshgrid(g, th, indexing='ij')
                top = np.stack([np.interp(TH, [th[0], th[-1]], [-R*.985, R*.985]), np.full(U.shape, Z+R*math.sin(th[0]))], -1)
                rim = np.stack([R*.992*np.cos(TH), Z+R*.992*np.sin(TH)], -1)
                q = top+(rim-top)*U[..., None]
                rr = np.hypot(q[..., 0], q[..., 1]-Z)/R
                bump = .0010*waves(np.c_[q.reshape(-1, 2)/R, np.zeros(q[..., 0].size)], 13, 4)
                yy = sd*(w*(1-.10*rr.ravel()**6)+np.where(rr.ravel() < .86, bump, 0))
                V = np.c_[q[..., 0].ravel(), yy, q[..., 1].ravel()]
                i, j = np.meshgrid(np.arange(m_), np.arange(n), indexing='ij')
                A = (i*(n+1)+j).ravel()
                F = np.vstack([np.c_[A, A+n+1, A+n+2], np.c_[A, A+n+2, A+1]])
                F = F if sd > 0 else F[:, ::-1]
                c = col(rr.ravel())
                c = np.where((rr.ravel() < .84)[:, None], c*(1+.10*waves(V/R, 22, 6))[:, None], c)
                p = emit(V, F, 'skin~.5#ffffff', soft=60, tint=even('skin', c))
                nrm = np.cross(p.V[p.F[:, 1]]-p.V[p.F[:, 0]], p.V[p.F[:, 2]]-p.V[p.F[:, 0]]).sum(0) @ (S.stack[-1][:3, :3] @ [0, sd, 0])
                if nrm < 0:
                    p.F = p.F[:, ::-1]
                for r_, k, o in ((.60, 7, 0), (.73, 9, .4), (.45, 4, .2)):
                    for i in range(k):
                        b = math.radians(200+140*(i+.5+o*.3)/k+rand(-4, 4))
                        px, pz = R*r_*math.cos(b), Z+R*r_*math.sin(b)
                        if pz < Z+R*math.sin(th[0])-.006:
                            ball(.0036, (px, sd*(w-.0002), pz), 'gloss#1d1512' if rand() > .2 else 'gloss#8a6a48', s=(.62, .42, 1.1), rot=(0, math.degrees(-b)-90, 0), seg=10, rows=7)
            # rind and cut top
            q = sheet(lambda u, v: (R*math.cos(th[0]+(th[-1]-th[0])*u), (v*2-1)*w*.92, Z+R*math.sin(th[0]+(th[-1]-th[0])*u)-.0022*(1-(v*2-1)**4)), 72, 8, 'gloss#ffffff', 0, soft=70)
            a_ = np.arctan2(q.local[:, 2]-Z, q.local[:, 0]) if getattr(q, 'local', None) is not None else np.zeros(len(q.V))
            q.tint = mix(rind(.6+.25*waves(q.V/.1, 9, 8)), '#1d4a24', step(np.abs(np.cos(a_*9+.5*waves(q.V/.1, 9, 3))), .5, .75))
            zt = Z+R*math.sin(th[0])
            xs = np.linspace(-R*.985, R*.985, 25)
            V = np.vstack([[(q, s_*w*(.99 if abs(q) < R*.9 else .93), zt+.0008*math.sin(q*400)) for q in xs] for s_ in (-1, 1)])
            F = [f for i in range(24) for f in ((i, i+1, i+26), (i, i+26, i+25))]
            emit(V, F, 'skin~.5#ffffff', soft=60, tint=even('skin', col(np.abs(V[:, 0])/R)))


@asset('food', 'carrot-bunch', FOOD+' endless-runner', 'vegetable farm')
def _():
    S.budget = 14000
    roots = ((-.052, .004, 9, .92, 0), (-.018, -.004, 3, 1.06, 0), (.018, .003, -3, .98, 0), (.052, -.002, -10, .9, 0), (.0, .004, 1, .86, 1))
    C, U, N, L, T = [], [], [], [], []
    for i, (x, y, a, s, up) in enumerate(roots):
        with at(x*.55, .0, .0185+.030*up, (90, 0, a), s):
            # carrot runs from the crown (local z = 0) to a whiskery tip at -Y of the table
            pr = [(0, 0), (.007, .0012), (.0135, .0), (.0178, .007), (.0182, .022), (.0162, .06), (.0128, .105), (.0082, .145), (.004, .172), (.0014, .188), (.0004, .205)]
            ph = rand(0, 6)
            bend_ = rand(-.012, .012)

            def warp(V, b, t, ph=ph, bend_=bend_):
                k = 1+.022*np.sin(3*b+ph)+.03*np.sin(t*41+ph+.8*np.sin(b))*np.sin(b*1+t*9)**2+.02*np.sin(t*97+b)
                V = V*np.c_[k, k, np.ones_like(k)]
                V[:, 0] += bend_*(V[:, 2]/.2)**2*1.6
                V[:, 1] += .006*np.sin(ph)*(V[:, 2]/.2)**2
                return V

            def paint(V, b, t):
                c = tone((0, '#7f8a3a'), (.05, '#a8752a'), (.1, '#e2711a'), (.6, '#ee8426'), (.93, '#e09a4a'), (1, '#d8b888'))(t)
                ln = np.exp(-(((t*17+.35*np.sin(b*2+ph)) % 1-.5)/.10)**2)*(np.sin(b*1.5+np.floor(t*17)*2.1) > -.1)
                return mix(c, '#a84a12', ln*.55*(t > .1))
            skin(pr, 'skin~.8', paint, 26, 4, warp)
            for k in range(7):
                t = rand(.03, .19)
                b = rand(0, TAU)
                r = np.interp(t, [p[1] for p in pr[2:]], [p[0] for p in pr[2:]])
                rod((r*.95*math.cos(b), r*.95*math.sin(b), t), (r*math.cos(b)+rand(-.004, .004)+.008*math.cos(b), r*math.sin(b)+.006*math.sin(b), t+rand(0, .01)), .0005, 'skin~.4#d8a868', .0001, 4)
            for j in range(6):  # leaf stalks with feathery fronds
                b = j*1.05+ph
                l = rand(.12, .19)
                sx, sz = .35*math.cos(b), .22*math.sin(b)
                q = [np.array([.006*math.cos(b), .006*math.sin(b), .002]), np.array([.008*math.cos(b)+sx*.01, .008*math.sin(b), -.03]), np.array([sx*l*.35, sz*l*.6+.004, -l*.55]), np.array([sx*l, sz*l+.008, -l])]
                p = spline(q, 4)
                tube(p, [.0023, .0016, .0007], 'skin~.4#7fa648', 6, 0)
                M = S.stack[-1]
                for k in range(5, len(p)):
                    d = p[k]-p[k-1]
                    for sd in (-1, 1, 0) if k == len(p)-1 else (-1, 1):
                        u = d/np.linalg.norm(d)+sd*np.array([.75, .1*sd, 0])+S.rng.normal(0, .15, 3)
                        C.append((M @ [*p[k], 1])[:3])
                        U.append(M[:3, :3] @ u)
                        N.append(np.array([0, 0, 1.])+S.rng.normal(0, .5, 3))
                        L.append(rand(.035, .055)*s)
                        T.append(lin(pick('#4f8f34', '#6aa83e', '#3f7a2c'))*rand(.85, 1.15))
    flats(C, U, N, np.array(L), .8, 'needles', np.array(T), N)
    for k in range(3):  # twine
        t = np.linspace(0, TAU, 30, endpoint=False)
        tube(np.c_[.034*np.cos(t), .034+.0028*k+0*t, .026+.0215*np.sin(t)], .0015, 'rope#c9ae78', 6, 0, True)
    for sd in sides():
        tube([(0, .036, .048), (sd*.012, .03, .054), (sd*.02, .036, .05), (sd*.012, .04, .049), (0, .037, .048)], .0013, 'rope#c9ae78', 6, 4)
        tube([(0, .036, .048), (sd*.012, .046, .047), (sd*.022, .056, .042)], .0013, 'rope#c9ae78', 6, 4)


@asset('food', 'corn-cob', FOOD, 'vegetable maize farm')
def _():
    S.budget = 20000
    with at(0, 0, .034, (0, 90, 20)):
        R = lambda z: np.interp(z, [-.1, -.09, -.05, 0, .05, .085, .1, .106], [.017, .0205, .0232, .0226, .0198, .0145, .008, .003])
        zs = np.linspace(-.102, .106, 20)
        lathe([(0, -.102)]+[(R(z)-.0018, z) for z in zs]+[(0, .108)], m='food#e2c98a', seg=20, sm=1)
        V, F, C = [], [], []
        NR, NK = 16, 32
        for i in range(NR):
            for k in range(NK):
                z = -.0985+.2*(k+.5+.06*math.sin(i*2.2))/NK
                r = R(z)
                a = (i+.12*math.sin(z*60+i))*TAU/NR
                g = np.clip((z-.082)/.02, 0, 1)
                da, dz = math.pi/NR*.95, .0031*(1-.3*g)
                h = rand(.0034, .0042)*(1-.55*g)
                col = lin(pick('#f2c93a', '#f5d24c', '#ecbd2e', '#f6da66'))*rand(.93, 1.05)
                if rand() < .015:
                    col = lin('#c98a24')
                o = len(V)
                for l, kk in ((0, 1.0), (.55, .98), (.88, .74), (1.0, .34)):
                    for q in range(8):
                        t = q*TAU/8+TAU/16
                        sx, sy = np.sign(math.cos(t))*abs(math.cos(t))**.6, np.sign(math.sin(t))*abs(math.sin(t))**.6
                        rr = r-.0012+(h+.0012)*l-(.0007 if l == 1 else 0)
                        b = a+da*kk*sx
                        V.append((rr*math.cos(b), rr*math.sin(b), z+dz*kk*sy))
                        C.append(np.clip(col*(.62+.42*l), 0, 1))
                for l in range(3):
                    for q in range(8):
                        A, B = o+l*8+q, o+l*8+(q+1) % 8
                        F += [(A, B, B+8), (A, B+8, A+8)]
                F += [(o+24, o+24+q, o+25+q) for q in range(1, 7)]
        emit(V, F, 'gloss#ffffff', soft=80, tint=np.array(C))
        # peeled husk leaves with parallel veins
        for i, (yaw, op, l, w) in enumerate(((0, .04, .15, .056), (62, .1, .15, .05), (-62, .1, .15, .05), (98, .9, .2, .046), (-100, .95, .195, .046), (30, .02, .13, .05), (-33, .03, .135, .048))):
            nu, nv = 18, 12
            u, v = np.meshgrid(np.linspace(0, 1, nu+1), np.linspace(-1, 1, nv+1), indexing='ij')
            half = w/2*(np.sin(np.clip(u*1.02+.14, 0, 1)*math.pi)**.55*.9+.12*(1-u))+.0006
            r0 = .0215+.0055*np.sin(u*math.pi*.9)+.0008*i+op*(.10*u**2.0)
            th = v*half/np.maximum(.0225, .0225+op*.05*u)*(1-.15*op*u)
            rip = .0006*np.cos(v*26)+.0022*op*np.sin(u*9+v*3)*np.abs(v)
            rr = r0+rip-.012*op*np.abs(v)**2*u
            z = -.108+l*u*(1-.35*op*u)
            W = np.stack([rr*np.cos(th), rr*np.sin(th), z], -1).reshape(-1, 3)
            ii, jj = np.meshgrid(np.arange(nu), np.arange(nv), indexing='ij')
            A = (ii*(nv+1)+jj).ravel()
            G = np.vstack([np.c_[A, A+nv+1, A+nv+2], np.c_[A, A+nv+2, A+1]])
            c = tone((0, '#cfd89a'), (.25, '#a9c468'), (.8, '#8fb04c'), (1, '#b9a860'))(u.ravel())*(1+.13*np.cos(v.ravel()*26))[:, None]
            emit(W, G, 'leaf#ffffff', rot=(0, 0, yaw), soft=70, tint=np.clip(c, 0, 1))
        lathe([(0, -.142), (.0082, -.142), (.0088, -.136), (.0082, -.122), (.0115, -.112), (.0195, -.104), (.021, -.098)], m='skin~.5#a9bf6a', seg=20, sm=2)
        li = []
        for i in range(70):
            a = rand(0, TAU)
            p = np.array([.004*math.cos(a), .004*math.sin(a), .1])
            d = np.array([rand(-.022, .022), rand(-.022, .022), rand(.03, .06)])
            li.append([p, p+d*.4+[0, 0, .006], p+d*.8+S.rng.normal(0, .004, 3), p+d*1.1+S.rng.normal(0, .007, 3)])
        strands(li, .0009, 'hair', ('#d8c878', '#8a5a2c'))
