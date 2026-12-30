"""Batch 6: dinosaurs."""
from batch_06_parts import *  # noqa: F401,F403


DI = 'open-world-adventure survival-crafting tycoon'
CLAW, TOOTH = 'gloss#2c2620', 'bone#f2ead2'


def hide(size, dark, light=None, amp=.12, stripes=0., seed=1, spots=0.):
    """Relief and colouring of scaly skin: cells `size` across, a dark back, optional bands and blotches."""
    lo = lin(dark)

    def bump(V, N):
        c, _ = cell(V, size, seed, (1, 1.25, 1))
        return size*amp*(np.minimum(c, .7)-.35)+size*.12*waves(V, .55/size, seed+1)

    def paint(V, N, C):
        c, t = cell(V, size, seed, (1, 1.25, 1))
        up = np.clip(N[:, 2]*.9+.25, 0, 1)
        q = .75*up**1.5
        if stripes:
            band = np.sin(V[:, 1]*stripes+1.3*waves(V, 2.2, seed+2)+V[:, 2]*1.2)
            q = q+.75*np.clip(band*2.2-.7, 0, 1)*np.clip(N[:, 2]+.75, 0, 1)
        if spots:
            q = q+.6*np.clip((cell(V, spots, seed+5)[0]-.62)*5, 0, 1)*np.clip(N[:, 2]+.6, 0, 1)
        C = C+(lo-C)*np.clip(q, 0, .92)[:, None]
        if light:
            C = mix(C, light, np.clip(waves(V, 1.6, seed+4)-.35, 0, .4))
        return C*(.62+.38*np.clip(c*2.2, 0, 1)+.2*(t-.5))[:, None]
    return bump, paint


def settle(part, want, gap, seed=1, most=400):
    """Evenly spread points on a skin where want(V, N) is true: positions and normals."""
    from scipy.spatial import cKDTree
    V, N = part.local, normals(part.local, part.F)
    k = np.flatnonzero(want(V, N))
    k = k[np.random.default_rng(seed).permutation(len(k))]
    near = cKDTree(V[k]).query_ball_point(V[k], gap)
    out, gone = [], np.zeros(len(k), bool)
    for i in range(len(k)):
        if not gone[i]:
            out.append(k[i])
            gone[near[i]] = True
            if len(out) == most:
                break
    return V[out], N[out]


def scutes(P, N, r, h, m, lean=.35, n=7, keel=.35, seed=2):
    """Keeled horny plates on skin points, one mesh: r and h may be functions of position."""
    g = np.random.default_rng(seed)
    V, F, C = [], [], []
    base = lin('#'+m.split('#')[1])
    for i, (p, w) in enumerate(zip(P, N)):
        R, H = (q(p) if callable(q) else q for q in (r, h))
        R *= g.uniform(.85, 1.12)
        b = np.array([0, 1., 0])-w*w[1]
        b /= np.linalg.norm(b)+1e-9
        a = np.cross(b, w)
        t = np.arange(n)*TAU/n
        o = lambda k, z: p+w*z+k*R*(np.cos(t)[:, None]*a*.82+np.sin(t)[:, None]*b*1.1)
        j = sum(map(len, V))
        V.append(np.vstack([o(1, -.12*R), o(.92, .22*H), o(.45, .62*H)+b*R*lean*.5, [p+w*H+b*R*lean]]))
        for q in range(2):
            for s in range(n):
                x, y = j+q*n+s, j+q*n+(s+1) % n
                F += [(x, y, y+n), (x, y+n, x+n)]
        F += [(j+2*n+s, j+2*n+(s+1) % n, j+3*n) for s in range(n)]
        k = g.uniform(.82, 1.12)
        C.append(np.vstack([np.tile(base*.45*k, (n, 1)), np.tile(base*.85*k, (n, 1)), np.tile(base*1.1*k, (n, 1)), [base*1.35*k]]))
    return emit(np.vstack(V), F, m.split('#')[0]+'#ffffff', soft=42, tint=np.clip(np.vstack(C), 0, 1))


def coat(P, N, L, w, tint, lift=.18, back=(0, 1, -.15), seed=3):
    """Overlapping feathers lying back along a skin. L, w and tint may be functions of position."""
    g = np.random.default_rng(seed)
    V, F, C = [], [], []
    back = np.asarray(back, float)
    for p, n in zip(P, N):
        l, W = (q(p) if callable(q) else q for q in (L, w))
        l *= g.uniform(.8, 1.2)
        d = back-n*(back @ n)+g.normal(0, .08, 3)
        d /= np.linalg.norm(d)+1e-9
        a = np.cross(d, n)
        c0, c1 = tint(p) if callable(tint) else tint
        j = sum(map(len, V))
        up = lambda t: n*(l*lift*t-.12*l*t*t+.012*l)
        V.append([p-n*.05*l, p+d*l*.4+a*W*.5+up(.4)-n*W*.12, p+d*l*.4+up(.4)+n*W*.08, p+d*l*.4-a*W*.5+up(.4)-n*W*.12,
                  p+d*l*.78+a*W*.38+up(.78)-n*W*.1, p+d*l*.78+up(.78)+n*W*.05, p+d*l*.78-a*W*.38+up(.78)-n*W*.1, p+d*l+up(1)])
        q = [(0, 1, 2), (0, 2, 3), (1, 4, 5), (1, 5, 2), (2, 5, 6), (2, 6, 3), (4, 7, 5), (5, 7, 6)]
        F += [(j+x, j+y, j+z) for x, y, z in q]
        c0, c1 = lin(c0), lin(c1)
        k = g.uniform(.8, 1.15)
        C.append([c0*.55*k]+[(c0*(1-t)+c1*t)*k*e for t, e in ((.25, .9), (.25, 1.15), (.25, .9), (.8, .95), (.8, 1.15), (.8, .95), (1, 1.05))])
    return emit(np.vstack(V), F, 'cloth#ffffff', soft=60, tint=np.clip(np.vstack(C), 0, 1))


def shield(outline, T, m, paint, bend=None, rings=6, bump=None):
    """Lens-shaped plate in local x/z: thickness 2T in the middle, thin at the rim, optionally bent by bend(x, z) -> y."""
    o = np.asarray(outline, float)
    n, c = len(o), np.asarray(outline, float).mean(0)
    V, F, K = [], [], []
    for s in (-1, 1):
        j = len(V)
        V.append((c[0], s*T, c[1]))
        K.append(0)
        for i in range(1, rings+1):
            q = i/rings
            for p in c+(o-c)*q:
                V.append((p[0], s*T*max(0, 1-q**2.4)**.6, p[1]))
                K.append(q)
        f = [(j, j+1+i, j+1+(i+1) % n) for i in range(n)]
        for i in range(rings-1):
            for k in range(n):
                a, b = j+1+i*n+k, j+1+i*n+(k+1) % n
                f += [(a, a+n, b+n), (a, b+n, b)]
        F += f if s < 0 else [x[::-1] for x in f]
    V, K = np.array(V), np.array(K)
    p, q = o, np.roll(o, -1, 0)
    if np.sum(p[:, 0]*q[:, 1]-p[:, 1]*q[:, 0]) < 0:
        F = [x[::-1] for x in F]
    x, z = V[:, 0]-c[0], V[:, 2]-c[1]
    a = np.arctan2(z, x)
    if bump:
        V[:, 1] += np.sign(V[:, 1])*bump(a, K)
    if bend:
        V[:, 1] += bend(V[:, 0], V[:, 2])
    return emit(V, F, m+'#ffffff', soft=60, tint=np.clip(paint(a, K, V), 0, 1))


def eye(V, y, z, r, iris, slit=True):
    """Pair of side-set eyes seated on the head skin V: dark lids, coloured iris, slit pupil, highlight."""
    x = flank(V, y, z)
    for s in sides():
        ball(r*1.16, (s*(x-r*.62), y, z), 'gloss#1c1814', s=(1, 1.12, .95), seg=16, rows=10)
        ball(r, (s*(x-r*.34), y, z), 'gloss'+iris, seg=16, rows=11)
        ball(r*.5, (s*(x+r*.27), y, z), 'black', s=(.62, .42 if slit else .95, 1.35 if slit else .95), seg=10, rows=8)
        ball(r*.16, (s*(x+r*.6), y-r*.22, z+r*.36), 'glow#ffffff', seg=6, rows=4)


def fangs(a, b, n, h, way=-1, both=True, m=TOOTH, back=.25):
    """Curved teeth from a to b on both jaws' sides, uneven in length."""
    a, b = np.array(a, float), np.array(b, float)
    for s in sides() if both else (1,):
        for i in range(n):
            t = (i+.5)/n
            p = a*(1-t)+b*t
            l = h*(.62+.38*abs(math.sin(i*2.1+1)))*(1-.35*t)
            q = [p*[s, 1, 1], p*[s, 1, 1]+[s*.06*l, .02*l, way*l*.55], p*[s, 1, 1]+[s*.0*l, back*l, way*l]]
            tube(q, [l*.2, l*.16, l*.02], m, 6, 3)


def claws(tips, r, L, m=CLAW, drop=.55):
    """Hooked claws: each tip is (point, heading in degrees from -Y)."""
    for p, a in tips:
        a = math.radians(a)
        d = np.array([math.sin(a), -math.cos(a), 0])
        p = np.asarray(p, float)
        tube([p-d*L*.2, p+d*L*.45+[0, 0, r*.35], p+d*L-[0, 0, L*drop*.6]], [r, r*.8, r*.08], m, 8, 4)


def leg3(s, hip, knee, ank, foot, r, c, toe, spread=24, n=3):
    """Bird-hipped striding leg: prims, and toe tips for claws. Points are for the left side; s mirrors them."""
    w = np.array([s, 1, 1])
    hip, knee, ank, foot = (np.array(q, float)*w for q in (hip, knee, ank, foot))
    P = [(hip, (hip+knee)/2, r, r*.86, c), ((hip+knee)/2, knee, r*.86, r*.52, c), (knee, knee*.45+ank*.55+[0, r*.06, 0], r*.52, r*.36, c), (knee*.45+ank*.55, ank, r*.36, r*.24, c), (ank, foot, r*.25, r*.23, c)]
    T = []
    for i in range(n):
        a = (i-(n-1)/2)*spread+s*4
        d = np.array([math.sin(math.radians(a)), -math.cos(math.radians(a)), 0])
        k = 1 if i == (n-1)/2 else .82
        m_, e = foot+d*toe*.5*k+[0, 0, -.02*r], foot+d*toe*k
        e[2] = r*.15
        P += [(foot, m_, r*.21, r*.18, c), (m_, e, r*.19, r*.135, c)]
        T.append((e+d*r*.08, a))
    return P, T


def pillar(s, top, knee, foot, r, c, n=4):
    """Heavy column leg with stubby toes: prims, and nail positions."""
    w = np.array([s, 1, 1])
    top, knee, foot = (np.array(q, float)*w for q in (top, knee, foot))
    P = [(top, knee, r, r*.68, c), (knee, foot+[0, 0, r*.95], r*.66, r*.52, c), (foot+[0, 0, r*.95], foot+[0, 0, r*.62], r*.52, r*.56, c), (foot+[0, 0, r*.34], None, (r*.7, r*.7, r*.36), 0, c)]
    T = []
    for i in range(n):
        a = (i-(n-1)/2)*34
        d = np.array([math.sin(math.radians(a)), -math.cos(math.radians(a)), 0])
        q = foot+d*r*.62
        q[2] = r*.2
        P.append((q, None, (r*.2, r*.26, r*.21), 0, c))
        T.append((q+d*r*.24, a))
    return P, T


def nails(T, r, m='bone#5a5040'):
    for p, a in T:
        with at(*p, rot=(0, 0, a)):
            ball(r, (0, 0, 0), m, s=(1.1, .7, 1.05), seg=10, rows=7)


def both(f):
    """Gather prims and tips for the two sides."""
    P, T = [], []
    for s in sides():
        p, t = f(s)
        P += p
        T += t
    return P, T


@asset('creatures', 'dinosaur-tyrannosaurus', DI, 't-rex jurassic predator')
def _():
    c, b, pk = '#8a6a42', '#d4be94', '#a8484a'
    H = hide(.085, '#3a2a1c', '#a88858', stripes=5.2, seed=3)
    L, T = both(lambda s: leg3(s, (.36, .3, 2.1), (.52, -.28, 1.35), (.5, .42, .72), (.5, .12, .16), .43, c, .52))
    P = [((0, .4, 2.38), (0, -.5, 2.6), .6, .52, c), ((0, -.4, 2.5), (0, -.8, 2.72), .5, .42, c), ((0, .15, 2.05), (0, -.6, 2.28), .46, .4, b), ((0, -.75, 2.72), (0, -1.12, 3.12), .42, .33, c), ((0, -1.1, 3.1), (0, -1.45, 3.42), .33, .27, c),
         ((0, -.95, 2.6), (0, -1.35, 3.05), .3, .22, b), ((0, .6, 2.38), (0, 1.5, 2.4), .5, .33, c), ((0, 1.5, 2.4), (0, 2.6, 2.42), .33, .17, c), ((0, 2.6, 2.42), (.12, 3.7, 2.62), .17, .035, c), ((0, .7, 2.12), (0, 1.5, 2.22), .36, .22, b)]
    A = []
    for s in sides():
        P += [((s*.38, -.72, 2.42), (s*.46, -.92, 2.16), .13, .085, c), ((s*.46, -.92, 2.16), (s*.4, -1.16, 2.24), .075, .05, c)]
        for i in sides():
            P.append(((s*.4, -1.16, 2.24), (s*(.4+.05*i), -1.28, 2.22), .035, .026, c))
            A.append(((s*(.4+.05*i), -1.29, 2.215), 0))
    sculpt([*P, *L], .05, 112, 'skin', *H)
    body = S.parts[-1]
    claws(T, .062, .2)
    claws(A, .022, .1, drop=1)
    HP = [((0, -1.1, 3.1), (0, -1.45, 3.44), .325, .28, c), ((0, -1.42, 3.46), (0, -1.75, 3.5), .29, .27, c), ((0, -1.8, 3.47), (0, -2.42, 3.38), .215, .16, c), ((0, -2.42, 3.38), (0, -2.5, 3.34), .155, .13, c), ((0, -1.75, 3.68), (0, -2.35, 3.53), .07, .05, c),
          ((0, -1.7, 3.29), (0, -2.42, 3.24), .13, .1, pk), ((0, -1.35, 3.12), (0, -1.6, 2.98), .22, .14, b), ((0, -1.6, 3.0), (0, -2.3, 2.8), .11, .085, b), ((0, -1.7, 3.05), (0, -2.25, 2.87), .08, .06, pk)]
    for s in sides():
        HP += [((s*.17, -1.45, 3.36), (s*.15, -1.95, 3.36), .18, .13, c), ((s*.19, -1.62, 3.71), (s*.19, -1.92, 3.68), .075, .045, c), ((s*.15, -1.95, 3.28), (s*.09, -2.45, 3.26), .075, .06, c), ((s*.2, -1.42, 3.14), (s*.08, -2.28, 2.83), .1, .07, c)]
    V = sculpt(HP, .035, 96, 'skin', *hide(.045, '#3a2a1c', '#a88858', stripes=5.2, seed=3),
               cuts=[((s*.27, -1.79, 3.55), None, (.05, .075, .055), 0, '#2a1c14') for s in sides()]+[((s*.13, -2.5, 3.45), None, (.035, .04, .028), 0, '#2a1c14') for s in sides()]+[((s*.25, -2.08, 3.46), None, (.05, .11, .06), 0, c) for s in sides()])
    head = S.parts[-1]
    eye(V, -1.79, 3.56, .05, '#f0a818')
    fangs((.19, -1.85, 3.235), (.09, -2.52, 3.215), 9, .19)
    fangs((.055, -2.6, 3.235), (.02, -2.62, 3.235), 1, .14)
    fangs((.15, -1.85, 3.02), (.07, -2.34, 2.89), 8, .12, 1)
    tube([(0, -1.65, 3.12), (0, -1.95, 3.03), (0, -2.2, 2.98), (0, -2.33, 3.0)], [.07, .075, .06, .025], 'skin#b85a62', 12, 4, flat=.4)
    p, n = settle(body, lambda V, N: (N[:, 2] > .55) & (V[:, 2] > 2.35) & (np.abs(V[:, 0]) < .3), .15, most=90)
    scutes(p, n, lambda p: .055, lambda p: .06+.03*(abs(p[0]) < .06), 'skin#4a3422')
    for i in range(20):
        y = -1.25+i*.235
        q = body.V[(np.abs(body.V[:, 1]-y) < .09) & (np.abs(body.V[:, 0]) < .14)]
        if len(q):
            p = q[q[:, 2].argmax()]
            scutes([p*[0, 1, 1]], [np.array([0, 0, 1.])], .075-.0018*i, .12-.003*i, 'skin#4a3422', .9, seed=i)
    p, n = settle(head, lambda V, N: (N[:, 2] > .3) & (V[:, 2] > 3.5) & (V[:, 1] > -2.45) & (V[:, 1] < -1.5), .075, most=60)
    scutes(p, n, .03, .025, 'skin#5a4028')


@asset('creatures', 'dinosaur-triceratops', DI, 'horned jurassic herbivore')
def _():
    c, b, k = '#7d8260', '#c4bc94', '#5a5646'
    H = hide(.075, '#3c4232', '#9a9a70', seed=5, spots=.3)
    F1, N1 = both(lambda s: pillar(s, (.46, .85, 1.05), (.52, .72, .52), (.52, .88, 0), .34, c))
    F2, N2 = both(lambda s: pillar(s, (.5, -.75, .98), (.56, -.72, .5), (.52, -.82, 0), .28, c))
    P = [((0, .75, 1.42), (0, -.1, 1.52), .68, .72, c), ((0, -.1, 1.52), (0, -.8, 1.38), .72, .58, c), ((0, .6, 1.05), (0, -.6, 1.05), .58, .53, b), ((0, -.85, 1.36), (0, -1.4, 1.38), .5, .4, c), ((0, 1.15, 1.34), (0, 1.9, .98), .42, .2, c), ((0, 1.9, .98), (.06, 2.6, .68), .2, .04, c)]
    sculpt([*P, *F1, *F2], .055, 98, 'skin', *H)
    body = S.parts[-1]
    nails(N1+N2, .062)
    HP = [((0, -1.35, 1.42), (0, -1.75, 1.32), .4, .33, c), ((0, -1.75, 1.3), (0, -2.12, 1.1), .3, .19, c), ((0, -2.1, 1.1), (0, -2.34, .98), .17, .075, k), ((0, -2.3, 1.02), (0, -2.4, .84), .075, .025, k), ((0, -1.75, 1.0), (0, -2.24, .85), .16, .07, k), ((0, -1.5, 1.08), (0, -1.9, .98), .24, .15, b)]
    for s in sides():
        HP += [((s*.3, -1.5, 1.2), (s*.5, -1.42, 1.06), .15, .05, c), ((s*.24, -1.68, 1.56), (s*.25, -1.8, 1.66), .13, .1, c), ((s*.1, -2.02, 1.24), (s*.1, -2.16, 1.16), .09, .06, c)]
    V = sculpt(HP, .045, 88, 'skin', *hide(.045, '#3c4232', '#9a9a70', seed=6), cuts=[((s*.17, -2.14, 1.14), None, (.05, .05, .035), 0, '#241c14') for s in sides()]+[((s*.15, -2.0, .985), (s*.06, -2.32, .92), .012, .012, k) for s in sides()]+[((s*.34, -1.84, 1.38), None, (.05, .06, .05), 0, '#241c14') for s in sides()])
    eye(V, -1.84, 1.39, .042, '#d88a20', False)
    # frill with a painted display pattern and horn studs round the rim
    with at(0, -1.38, 1.62, (-30, 0, 0)):
        o = spline([(-.98, .12), (-.88, .72), (-.5, 1.08), (0, 1.16), (.5, 1.08), (.88, .72), (.98, .12), (.5, -.36), (-.5, -.36)][::-1], 5, True)
        bend = lambda x, z: .26*x*x-.06*np.clip(z, 0, 2)

        def paint(a, K, V):
            e = np.minimum(np.hypot(V[:, 0]-.5, V[:, 2]-.5), np.hypot(V[:, 0]+.5, V[:, 2]-.5))+.02*np.sin(a*17)
            ray = np.clip(np.sin(a*23)*1.6-.3, 0, 1)*np.clip((K-.35)*3, 0, 1)*np.clip((.9-K)*8, 0, 1)
            C = mix(mix('#8a8a64', '#6a6e4c', K), '#a84a2c', ray*.7)
            C = mix(C, '#b8502e', np.clip((.29-e)*14, 0, 1)*.9)
            C = mix(C, '#e4bc64', np.clip((.2-e)*16, 0, 1)*.9)
            C = mix(C, '#2a2a22', np.clip((.1-e)*22, 0, 1)*.9)
            return mix(C, '#3c4232', np.clip((K-.86)*7, 0, .8))*(.8+.2*np.cos(a*46)[:, None]*K[:, None])
        shield(o, .1, 'skin', paint, bend, 9, lambda a, K: .012*np.cos(a*26)*K*(K < .99))
        for i in range(17):
            t = math.pi*(-.06+1.12*i/16)
            j = np.argmin(np.abs(np.arctan2(o[:, 1]-.1, o[:, 0])-math.atan2(math.sin(t), math.cos(t))))
            x, z = o[j]
            d = np.array([x, 0, z-.25])/math.hypot(x, z-.25)
            p = np.array([x, bend(x, z), z])
            rod(tuple(p-d*.05), tuple(p+d*.13), .065, 'bone#cfc2a0', .008, 9)
    for s in sides():
        q = spline([(s*.25, -1.76, 1.66), (s*.33, -2.05, 1.92), (s*.37, -2.42, 2.1), (s*.36, -2.8, 2.18)], 5)
        tube(q, np.interp(np.linspace(0, 1, len(q)), [0, .1, .6, 1], [.115, .1, .06, .004])*(1+.05*(np.arange(len(q)) % 2)), 'bone#e4d8b8', 16, 0)
        lathe([(.14, -.03), (.135, .03), (.1, .07)], (s*.25, -1.76, 1.65), 'skin#5a5a42', 16, (48, 0, s*12))
    q = spline([(0, -2.04, 1.22), (0, -2.15, 1.42), (0, -2.3, 1.56)], 5)
    tube(q, np.linspace(.095, .006, len(q)), 'bone#e4d8b8', 14, 0)
    p, n = settle(body, lambda V, N: (N[:, 2] > .35) & (V[:, 2] > 1.2) & (V[:, 1] < 1.7), .2, most=70)
    scutes(p, n, .062, .035, 'skin#565a40')


@asset('creatures', 'dinosaur-stegosaurus', DI, 'plated jurassic herbivore')
def _():
    c, b = '#6a8250', '#cdc28c'
    F1, N1 = both(lambda s: pillar(s, (.4, .8, 1.35), (.46, .6, .7), (.45, .8, 0), .34, c, 3))
    F2, N2 = both(lambda s: pillar(s, (.38, -.78, 1.0), (.48, -.68, .5), (.42, -.82, 0), .24, c))
    P = [((0, .85, 1.66), (0, .1, 1.72), .62, .64, c), ((0, .1, 1.72), (0, -.75, 1.36), .64, .46, c), ((0, .7, 1.25), (0, -.6, 1.12), .52, .42, b), ((0, -.8, 1.32), (0, -1.45, 1.06), .4, .22, c), ((0, -1.45, 1.06), (0, -1.85, .96), .22, .16, c),
         ((0, 1.15, 1.55), (0, 2.0, 1.28), .46, .24, c), ((0, 2.0, 1.28), (.05, 2.95, 1.1), .24, .05, c), ((0, -.9, 1.1), (0, -1.5, .92), .26, .15, b)]
    sculpt([*P, *F1, *F2], .055, 108, 'skin', *hide(.07, '#2f4428', '#9aa860', seed=7, stripes=4.4))
    body = S.parts[-1]
    nails(N1+N2, .06)
    HP = [((0, -1.6, 1.02), (0, -1.9, .98), .17, .15, c), ((0, -1.9, .98), (0, -2.14, .9), .13, .085, c), ((0, -2.14, .9), (0, -2.26, .85), .08, .05, '#4a4434'), ((0, -1.85, .88), (0, -2.2, .8), .09, .045, b)]+[((s*.09, -1.88, 1.07), (s*.08, -2.0, 1.05), .04, .03, c) for s in sides()]
    V = sculpt(HP, .025, 62, 'skin', *hide(.03, '#2f4428', '#9aa860', seed=8, stripes=4.4), cuts=[((s*.05, -2.21, .91), None, (.018, .022, .015), 0, '#1a1410') for s in sides()]+[((s*.09, -2.0, .865), (s*.04, -2.26, .83), .007, .007, '#2a2418') for s in sides()])
    eye(V, -1.95, 1.02, .026, '#e0a828')
    # alternating plates, veined and fading to bright rims
    n = 17
    for i in range(n):
        y = -1.5+i*.245
        q = body.V[(np.abs(body.V[:, 1]-y) < .1) & (np.abs(body.V[:, 0]) < .12)]
        z = q[:, 2].max()
        h = .17+.62*math.exp(-((y-.45)/.95)**2)
        s = 1 if i % 2 else -1
        o = spline([(0, -.1), (-.24*h-.03, .06*h), (-.47*h, .42*h), (-.2*h, .86*h), (.06*h, 1.2*h), (.26*h, .8*h), (.45*h, .38*h), (.24*h+.03, .05*h)][::-1], 3, True)

        def paint(a, K, V, h=h, i=i):
            r = np.clip(K*1.05, 0, 1)
            v = np.sin(a*13+i)*.5+.5
            return mix(mix('#5a3a26', '#c8622e', r**1.6), '#f0b450', np.clip((r-.8)*4, 0, 1)*.85)*(.72+.28*v**.5)[:, None]
        with at(s*.085, y, z-.03, (0, s*13, 90)):
            shield(o, .028+.03*h, 'skin', paint, None, 5, lambda a, K: .006*np.sin(a*13)*K*(K < .95))
    for s in sides():
        for y, z in ((2.42, 1.2), (2.72, 1.15)):
            q = spline([(s*.06, y, z), (s*.3, y+.1, z+.14), (s*.62, y+.28, z+.36)], 4)
            tube(q, np.linspace(.062, .004, len(q)), 'bone#e4d8b8', 11, 0)
            lathe([(.085, -.02), (.08, .03), (.055, .05)], (s*.1, y+.015, z+.02), 'skin#3c4a2c', 12, (0, s*58, 0))
    p, nn = settle(body, lambda V, N: (N[:, 2] > .0) & (N[:, 2] < .8) & (V[:, 2] > 1.1) & (V[:, 1] < 1.9) & (V[:, 1] > -.9), .19, most=70)
    scutes(p, nn, .05, .028, 'skin#4a5a34')
    p, nn = settle(body, lambda V, N: (N[:, 2] < -.1) & (V[:, 1] < -.95) & (V[:, 1] > -1.6), .06, most=60)
    scutes(p, nn, .026, .02, 'skin#5a6a40')


@asset('creatures', 'dinosaur-brachiosaurus', DI, 'long neck sauropod jurassic')
def _():
    c, b = '#7890a0', '#c8c8b8'
    F1, N1 = both(lambda s: pillar(s, (.56, 1.0, 2.0), (.62, .9, 1.0), (.62, 1.05, 0), .42, c))
    F2, N2 = both(lambda s: pillar(s, (.56, -.85, 2.25), (.66, -.92, 1.15), (.6, -.88, 0), .38, c))
    P = [((0, .9, 2.5), (0, .0, 2.72), .88, .98, c), ((0, .0, 2.72), (0, -.8, 2.9), .98, .82, c), ((0, .7, 2.05), (0, -.7, 2.3), .8, .7, b), ((0, -.95, 3.05), (0, -1.6, 3.85), .66, .42, c), ((0, -1.6, 3.85), (0, -2.05, 4.85), .42, .29, c), ((0, -2.05, 4.85), (0, -2.35, 5.85), .29, .2, c),
         ((0, -1.3, 3.05), (0, -1.95, 4.1), .4, .24, b), ((0, 1.5, 2.4), (0, 2.7, 1.85), .58, .32, c), ((0, 2.7, 1.85), (0, 3.8, 1.45), .32, .13, c), ((0, 3.8, 1.45), (.15, 4.9, 1.35), .13, .03, c)]
    sculpt([*P, *F1, *F2], .09, 128, 'skin', *hide(.12, '#3c5060', '#98a8a8', seed=9, spots=.42, amp=.22))
    body = S.parts[-1]
    nails(N1+N2, .085, 'bone#6a6458')
    HP = [((0, -2.3, 5.68), (0, -2.38, 5.98), .215, .18, c), ((0, -2.4, 6.0), (0, -2.62, 6.02), .18, .15, c), ((0, -2.62, 5.96), (0, -2.92, 5.88), .13, .125, c), ((0, -2.45, 5.86), (0, -2.85, 5.78), .1, .085, b), ((0, -2.42, 6.16), (0, -2.58, 6.17), .1, .07, c)]+[((s*.12, -2.52, 6.09), (s*.1, -2.68, 6.05), .05, .04, c) for s in sides()]
    V = sculpt(HP, .04, 72, 'skin', *hide(.045, '#3c5060', '#98a8a8', seed=10), cuts=[((s*.07, -2.62, 6.17), None, (.028, .04, .028), 0, '#1a1410') for s in sides()]+[((s*.13, -2.62, 5.845), (s*.09, -2.99, 5.82), .012, .012, '#2a2420') for s in sides()]+[((s*.17, -2.62, 6.02), None, (.03, .042, .036), 0, '#1a1410') for s in sides()])
    eye(V, -2.62, 6.02, .034, '#a86a28', False)
    # leafy sprig in the mouth, ridge of soft spines
    tube([(.16, -2.88, 5.83), (.0, -2.95, 5.83), (-.3, -2.98, 5.74)], [.012, .012, .006], 'bark', 6, 3)
    foliage([((-.28, -2.98, 5.75), (-1, 0, -.3)), ((.18, -2.88, 5.84), (1, 0, 0))], .16, 12, .13, .06)
    for i in range(44):
        t = i/43
        y = np.interp(t, [0, .42, 1], [-2.28, .2, 4.4])
        q = body.V[(np.abs(body.V[:, 1]-y) < .12) & (np.abs(body.V[:, 0]) < .14)]
        if t < .42:
            q = q[q[:, 2] > np.interp(y, [-2.3, -1.5, -.7, 0], [5.6, 3.9, 3.4, 3.2])] if len(q) else q
        if len(q):
            p = q[q[:, 2].argmax()]*[0, 1, 1]
            scutes([p], [np.array([0, .75 if y < -.9 else 0, 1.])/math.hypot(1, .75 if y < -.9 else 0)], .07 if t > .2 else .05, .15*(1-.55*t), 'skin#4a6272', .8, 6, seed=i)
    p, n = settle(body, lambda V, N: (N[:, 2] > .3) & (V[:, 2] > 2.4) & (V[:, 1] > -.8) & (V[:, 1] < 1.8), .33, most=45)
    scutes(p, n, .1, .045, 'skin#5a7080')


@asset('creatures', 'dinosaur-velociraptor', DI+' boomer-shooter', 'raptor pack predator feathers')
def _():
    c, b, pk = '#5a7a70', '#dccba0', '#a8484a'
    L, T = both(lambda s: leg3(s, (.1, .1, .8), (.15, -.1, .56), (.145, .15, .3), (.145, .05, .05), .125, '#b89a5a', .15, 26))
    A = []
    P = [((0, .14, .85), (0, -.2, .93), .175, .16, c), ((0, -.2, .93), (0, -.34, 1.02), .15, .11, c), ((0, .05, .77), (0, -.22, .83), .14, .12, b), ((0, -.34, 1.02), (0, -.48, 1.24), .1, .075, c), ((0, -.48, 1.24), (0, -.58, 1.36), .075, .07, c),
         ((0, .22, .87), (0, .6, .93), .14, .07, c), ((0, .6, .93), (0, 1.6, 1.06), .06, .012, c)]
    for s in sides():
        P += [((s*.13, -.24, .88), (s*.19, -.1, .74), .048, .036, c), ((s*.19, -.1, .74), (s*.17, -.36, .7), .032, .022, c)]
        for i in (-1, 0, 1):
            P.append(((s*.17, -.36, .7), (s*(.17+i*.022), -.45, .685), .013, .009, '#b89a5a'))
            A.append(((s*(.17+i*.022), -.455, .684), i*8*s))
    sculpt([*P, *L], .016, 124, 'skin', *hide(.026, '#26403c', seed=11, stripes=14))
    body = S.parts[-1]
    claws(T, .013, .045)
    claws(A, .009, .045, drop=1.1)
    HP = [((0, -.5, 1.27), (0, -.6, 1.4), .073, .072, c), ((0, -.6, 1.4), (0, -.72, 1.405), .07, .058, c), ((0, -.72, 1.4), (0, -.95, 1.36), .045, .027, c), ((0, -.7, 1.365), (0, -.95, 1.345), .03, .02, pk), ((0, -.6, 1.335), (0, -.92, 1.265), .032, .018, b), ((0, -.7, 1.325), (0, -.9, 1.283), .02, .013, pk)]+[p for s in sides() for p in (((s*.045, -.66, 1.45), (s*.035, -.76, 1.435), .018, .011, c), ((s*.045, -.62, 1.335), (s*.016, -.92, 1.27), .02, .012, c))]
    V = sculpt(HP, .013, 84, 'skin', *hide(.015, '#26403c', seed=12, stripes=14), cuts=[((s*.066, -.705, 1.42), None, (.014, .022, .018), 0, '#1a1410') for s in sides()]+[((s*.024, -.945, 1.38), None, (.008, .011, .006), 0, '#1a1410') for s in sides()])
    eye(V, -.705, 1.42, .0165, '#f4c020')
    fangs((.036, -.74, 1.347), (.014, -.965, 1.335), 11, .032)
    fangs((.03, -.72, 1.33), (.012, -.925, 1.285), 10, .022, 1)
    tube([(0, -.68, 1.325), (0, -.8, 1.312), (0, -.89, 1.302)], [.014, .013, .004], 'skin#b85a62', 8, 3, flat=.4)
    for s in sides():
        tube([(s*.105, .03, .07), (s*.1, -.015, .125), (s*.1, -.075, .12), (s*.1, -.1, .07)], [.02, .019, .012, .002], CLAW, 9, 4)
    # plumage: body coat, crest, arm fans and tail fan
    def tone(p):
        return ('#1e3834', '#3f8078') if math.sin(p[1]*16+p[2]*4) > -.1 else ('#8a4a22', '#e08a3a')
    p, n = settle(body, lambda V, N: (V[:, 2] > .74) & (V[:, 1] < .75) & (N[:, 2] > -.35) & (V[:, 2]+V[:, 1]*.2 > .7) & ~((np.abs(V[:, 0]) > .165) & (V[:, 2] < .8)), .026, most=620)
    coat(p, n, lambda p: .085, .034, tone, back=(0, .8, -.45))
    p, n = settle(body, lambda V, N: (V[:, 1] > .7) & (V[:, 1] < 1.62), .045, most=110, seed=4)
    coat(p, n, lambda p: .1, .024, tone, back=(0, 1, .05))
    for i in range(9):
        leaf(.15-.009*i, .026, (0, -.6+.026*i, 1.462-.012*i-.0016*i*i), 'cloth'+('#e0762e', '#c8542a')[i % 2], (0, -52+2*i, 90), n=4, t=.002)
    for s in sides():
        for i in range(11):
            t = i/10
            p = np.array([s*.17, -.38, .705])*(1-t)+np.array([s*.19, -.1, .75])*t
            leaf(.24-.07*abs(t-.35), .042, tuple(p), 'cloth'+('#2f6a62', '#e08a3a')[i % 3 == 2], (s*38, 12, 90-s*(38-28*t)), n=5, t=.002, droop=.25)
            leaf(.13, .038, tuple(p+[s*.004, 0, .012]), 'cloth#1e3834', (s*38, 6, 90-s*(30-24*t)), n=4, t=.002)
        for i in range(9):
            y = 1.12+i*.058
            leaf(.24-.008*i, .045, (0, y, .998+(y-1.12)*.13), 'cloth'+('#2f6a62', '#e08a3a')[i % 3 == 2], (0, -4, 90-s*(46-3.6*i)), n=5, t=.002, droop=.12)


@asset('creatures', 'dinosaur-pterodactyl', DI, 'flying pterosaur jurassic wings')
def _():
    c, b, bk = '#a07a50', '#dcc89c', '#c8a050'
    P = [((0, .3, 1.5), (0, -.25, 1.62), .13, .19, c), ((0, .2, 1.42), (0, -.25, 1.52), .1, .15, b), ((0, -.35, 1.66), (0, -.62, 1.8), .11, .075, c), ((0, -.62, 1.8), (0, -.8, 1.9), .075, .075, c), ((0, .35, 1.49), (0, .62, 1.47), .07, .015, c)]
    T = []
    for s in sides():
        P += [((s*.08, .3, 1.47), (s*.17, .6, 1.4), .062, .04, c), ((s*.17, .6, 1.4), (s*.15, .92, 1.36), .038, .022, c), ((s*.1, -.25, 1.66), (s*.2, -.28, 1.7), .09, .07, c)]
        for i in (-1, 0, 1):
            P.append(((s*.15, .92, 1.36), (s*(.15+i*.035), 1.05, 1.34), .016, .009, c))
            T.append(((s*(.15+i*.035), 1.05, 1.34), 180-i*12*s))
    sculpt(P, .04, 84, 'skin', *hide(.03, '#4a3020', seed=13, stripes=9))
    body = S.parts[-1]
    claws(T, .009, .04)
    HP = [((0, -.7, 1.84), (0, -.86, 1.93), .076, .085, c), ((0, -.86, 1.92), (0, -1.05, 1.89), .08, .055, c), ((0, -1.02, 1.9), (0, -1.82, 1.73), .05, .009, bk), ((0, -.95, 1.835), (0, -1.65, 1.655), .032, .008, bk), ((0, -.8, 1.99), (0, -.42, 2.24), .055, .03, '#c8482a'), ((0, -.42, 2.24), (0, -.12, 2.32), .03, .008, '#c8482a'), ((0, -1.0, 1.95), (0, -1.3, 1.88), .02, .008, '#c8482a')]
    V = sculpt(HP, .02, 128, 'skin', *hide(.022, '#4a3020', seed=14), cuts=[((s*.074, -.93, 1.945), None, (.014, .024, .02), 0, '#1a1410') for s in sides()]+[((s*.035, -1.14, 1.89), None, (.01, .03, .008), 0, '#1a1410') for s in sides()])
    eye(V, -.93, 1.945, .019, '#f4c020')
    fangs((.026, -1.12, 1.835), (.008, -1.72, 1.735), 11, .03, back=.0)
    fangs((.02, -1.12, 1.81), (.006, -1.6, 1.69), 10, .022, 1, back=.0)
    p, n = settle(body, lambda V, N: (V[:, 1] < .35) & (V[:, 1] > -.72) & (np.abs(V[:, 0]) < .2), .036, most=330)
    coat(p, n, .07, .02, lambda p: ('#5a3a22', '#b08a58') if p[2] > 1.55 else ('#a88a5a', '#f0e0b8'), back=(0, 1, -.1))
    for s in sides():
        with node('wing_l' if s > 0 else 'wing_r', s*.12, -.25, 1.65):
            K = [(0, 0, 0), (s*.55, -.02, .16), (s*1.05, -.42, .24), (s*2.0, -.12, .32), (s*3.0, .62, .14)]
            Q = np.vstack([np.linspace(K[0], K[1], 6)[:-1], np.linspace(K[1], K[2], 6)[:-1], spline([K[2], (s*1.55, -.36, .3), K[3], (s*2.55, .22, .27), K[4]], 5)])
            tube(Q, np.interp(np.arange(len(Q)), [0, 5, 10, len(Q)-1], [.07, .045, .042, .007]), 'skin#8a6440', 10, 0)
            for q, r in ((K[1], .058), (K[2], .055), (K[3], .032)):
                ball(r, q, 'skin#6a4a30', seg=12, rows=8)
            m = len(Q)-1
            E = spline([(s*.02, .62, -.14), (s*.5, .66, -.04), (s*1.05, .62, .06), (s*1.7, .72, .12), (s*2.35, .82, .13), (s*3.0, .62, .14)], 8)
            E = np.c_[tuple(np.interp(np.linspace(0, 1, m*2+1), np.linspace(0, 1, len(E)), E[:, i]) for i in range(3))]
            G = np.c_[tuple(np.interp(np.linspace(0, 1, m*2+1), np.linspace(0, 1, m+1), Q[:, i]) for i in range(3))]

            def web(u, v):
                i = int(round(u*m*2))
                w = math.sin(math.pi*v)*math.sin(math.pi*min(1, u*1.02))
                return tuple(G[i]*(1-v)+E[i]*v+np.array([0, .05*abs(math.sin(u*math.pi*5))*-v*v, .1*w+.012*math.sin(u*40+v*3)*v]))
            sheet(web, m*2, 9, 'skin', .008, soft=70)
            x0 = S.parts[-1]

            def vein(V, N, C):
                a = np.arctan2(V[:, 1]+.6, np.abs(V[:, 0])+.2)
                f = np.abs(np.sin(a*24+.6*waves(V, 2, 4)))
                e = np.clip((V[:, 1]-.25)*1.6, 0, 1)
                return mix(mix('#c8925a', '#7a3c22', np.clip(1-f*3.2, 0, 1)*.7), '#4a2418', e*.65)*(1+.14*waves(V, 4, 6))[:, None]
            rework(x0, None, vein)
            for i in range(5):
                j = 14+i*4
                if j < len(G):
                    tube([web(j/(m*2), v) for v in (.02, .3, .6, .97)], [.011, .009, .007, .003], 'skin#7a4c2e', 6, 3)
            for i in range(3):
                q = [(s*1.04, -.44, .24), (s*(1.0+i*.055), -.56, .23), (s*(1.0+i*.065), -.64, .18)]
                tube(q, [.017, .014, .01], 'skin#8a6440', 7, 3)
                claws([(q[-1], s*(i-1)*8)], .011, .06, drop=.9)


@asset('creatures', 'dinosaur-ankylosaurus', DI, 'armoured club tail jurassic')
def _():
    c, b = '#8a7a5c', '#c4b48c'
    F1, N1 = both(lambda s: pillar(s, (.56, .7, .78), (.68, .62, .4), (.66, .74, 0), .25, c))
    F2, N2 = both(lambda s: pillar(s, (.55, -.65, .72), (.68, -.6, .36), (.64, -.7, 0), .22, c))
    P = [((0, .1, .92), None, (.98, 1.25, .52), 0, c), ((0, .8, .88), (0, -.7, .86), .5, .46, c), ((0, .5, .6), (0, -.5, .6), .45, .4, b), ((0, -.95, .85), (0, -1.35, .78), .34, .26, c), ((0, 1.05, .8), (0, 1.8, .66), .36, .16, c), ((0, 1.8, .66), (0, 2.45, .62), .15, .11, c),
         ((0, 2.62, .62), None, (.2, .28, .15), 0, '#5a4c3a')]+[((s*.19, 2.66, .62), None, (.19, .22, .15), 0, '#5a4c3a') for s in sides()]
    sculpt([*P, *F1, *F2], .05, 104, 'skin', *hide(.06, '#4a4030', '#a89870', seed=15))
    body = S.parts[-1]
    nails(N1+N2, .05)
    HP = [((0, -1.25, .82), (0, -1.55, .8), .28, .26, c), ((0, -1.55, .78), (0, -1.84, .68), .23, .13, c), ((0, -1.84, .66), (0, -1.93, .62), .13, .09, '#4a4030'), ((0, -1.5, .64), (0, -1.85, .56), .18, .09, b)]+[p for s in sides() for p in (((s*.15, -1.5, .93), (s*.14, -1.66, .91), .08, .06, c), ((s*.2, -1.4, .72), (s*.26, -1.42, .66), .1, .05, c))]
    V = sculpt(HP, .035, 78, 'skin', *hide(.04, '#4a4030', '#a89870', seed=16, amp=.2), cuts=[((s*.07, -1.94, .7), None, (.03, .025, .02), 0, '#1a1410') for s in sides()]+[((s*.24, -1.64, .83), None, (.03, .045, .035), 0, '#1a1410') for s in sides()]+[((s*.18, -1.72, .625), (s*.06, -1.97, .6), .009, .009, '#2a2418') for s in sides()])
    head = S.parts[-1]
    eye(V, -1.64, .83, .032, '#e89a20')
    # rows of keeled osteoderms, cervical half rings, flank spikes, club lobes
    top = lambda V, N: (V[:, 2] > .85) & (N[:, 2] > .3) & (V[:, 1] < 1.2) & (V[:, 1] > -1.0)
    big = []
    for y in np.arange(-.78, 1.1, .31):
        for x in (-.72, -.44, -.15, .15, .44, .72):
            i = np.argmin(np.hypot(body.V[:, 0]-x*(1-.18*abs(y-.1)), body.V[:, 1]-y-.05*(abs(x) > .4))+9*(body.V[:, 2] < .8))
            big.append(i)
    NN = normals(body.local, body.F)
    scutes(body.V[big], NN[big], lambda p: .125+.02*(abs(p[0]) < .5), lambda p: .11+.05*(abs(p[0]) > .55), 'bone#a8946c', .55, 9)
    p, n = settle(body, top, .075, most=330)
    d = np.min(np.linalg.norm(p[:, None]-body.V[big][None], axis=2), 1)
    scutes(p[d > .12], n[d > .12], .034, .022, 'bone#8a7858', .1, 5)
    for y, r, z in ((-.95, .38, .84), (-1.2, .325, .81)):
        for i in range(7):
            a = math.radians(-66+i*22)
            q = np.array([math.sin(a), 0, math.cos(a)])
            scutes([np.array([0, y, z])+q*r], [q], .085, .1+.05*(i in (0, 6)), 'bone#b8a47a', .5, 8, seed=i)
    for s in sides():
        for i in range(8):
            y = -.72+i*.25
            x = .96*math.sqrt(max(.1, 1-((y-.1)/1.27)**2))
            q = spline([(s*(x-.08), y, .8), (s*(x+.12), y+.03, .8), (s*(x+.27-.012*abs(i-3)*2), y+.12, .85)], 4)
            tube(q, np.linspace(.085, .005, len(q)), 'bone#d8c8a0', 9, 0, flat=.7)
        for y, z, x, l in ((-1.36, .96, .2, .22), (-1.4, .72, .24, .18)):
            tube([(s*x, y, z), (s*(x+l*.6), y+.08, z+.04*(1 if z > .8 else -1)), (s*(x+l), y+.17, z+.1*(1 if z > .8 else -1))], [.07, .045, .005], 'bone#d8c8a0', 9, 4)
        for i in range(4):
            y = 1.35+i*.27
            r = np.interp(y, [1.05, 1.8, 2.45], [.36, .16, .11])
            z = np.interp(y, [1.05, 1.8, 2.45], [.8, .66, .62])
            rod((s*r*.8, y, z), (s*(r+.13), y+.09, z+.02), .05, 'bone#d8c8a0', .004, 8)
    p, n = settle(head, lambda V, N: (V[:, 2] > .8) & (N[:, 2] > .2) & (V[:, 1] > -1.85) & (V[:, 1] < -1.3), .062, most=50)
    scutes(p, n, .036, .028, 'bone#a8946c', .2, 6)
    p, n = settle(body, lambda V, N: (V[:, 1] > 2.42), .1, most=40)
    scutes(p, n, .06, .04, 'bone#7a6a50', .0, 7)


@asset('creatures', 'dinosaur-spinosaurus', DI+' fishing', 'sail back crocodile predator')
def _():
    c, b, pk = '#5a7a82', '#d4c6a2', '#a8484a'
    L, T = both(lambda s: leg3(s, (.3, .42, 1.5), (.42, .0, 1.02), (.4, .5, .5), (.4, .28, .12), .31, c, .4))
    A = []
    P = [((0, .45, 1.72), (0, -.3, 1.82), .5, .5, c), ((0, -.3, 1.82), (0, -.8, 1.84), .5, .42, c), ((0, .3, 1.45), (0, -.7, 1.52), .4, .34, b), ((0, -.85, 1.88), (0, -1.25, 2.2), .36, .26, c), ((0, -1.25, 2.2), (0, -1.6, 2.44), .26, .2, c), ((0, -1.0, 1.7), (0, -1.5, 2.2), .22, .15, b),
         ((0, .75, 1.7), (0, 1.7, 1.58), .44, .28, c), ((0, 1.7, 1.58), (0, 2.8, 1.42), .28, .13, c), ((0, 2.8, 1.42), (.1, 3.7, 1.4), .13, .03, c)]
    for s in sides():
        P += [((s*.32, -.78, 1.68), (s*.44, -.72, 1.3), .15, .1, c), ((s*.44, -.72, 1.3), (s*.4, -1.05, 1.04), .1, .065, c)]
        for i in (-1, 0, 1):
            P.append(((s*.4, -1.05, 1.04), (s*(.4+i*.06), -1.2, .98), .04, .03, c))
            A.append(((s*(.4+i*.06), -1.21, .975), i*10*s))
    sculpt([*P, *L], .055, 120, 'skin', *hide(.07, '#24383e', '#88a0a0', seed=17, stripes=4.8))
    body = S.parts[-1]
    claws(T, .046, .15)
    claws(A, .03, .2, drop=1.1)
    HP = [((0, -1.3, 2.23), (0, -1.62, 2.46), .25, .2, c), ((0, -1.62, 2.47), (0, -1.85, 2.48), .195, .165, c), ((0, -1.85, 2.45), (0, -2.55, 2.32), .13, .075, c), ((0, -2.55, 2.32), (0, -2.78, 2.27), .085, .08, c), ((0, -1.9, 2.37), (0, -2.7, 2.24), .085, .055, pk), ((0, -1.6, 2.28), (0, -2.0, 2.16), .13, .075, b), ((0, -2.0, 2.15), (0, -2.66, 1.96), .068, .06, b), ((0, -1.85, 2.23), (0, -2.6, 2.02), .05, .04, pk), ((0, -1.85, 2.62), (0, -2.1, 2.55), .04, .015, '#c8582a')]
    for s in sides():
        HP += [((s*.12, -1.78, 2.6), (s*.1, -1.98, 2.55), .05, .03, c), ((s*.12, -1.62, 2.28), (s*.045, -2.62, 1.98), .07, .045, c), ((s*.07, -2.0, 2.37), (s*.05, -2.75, 2.25), .055, .045, c)]
    V = sculpt(HP, .025, 104, 'skin', *hide(.035, '#24383e', '#88a0a0', seed=18, stripes=4.8), cuts=[((s*.16, -1.88, 2.52), None, (.03, .05, .04), 0, '#1a1410') for s in sides()]+[((s*.075, -2.35, 2.41), None, (.02, .035, .015), 0, '#1a1410') for s in sides()])
    eye(V, -1.88, 2.525, .037, '#f4c020')
    fangs((.105, -1.98, 2.33), (.055, -2.84, 2.2), 13, .12, back=.05)
    fangs((.085, -1.95, 2.215), (.045, -2.7, 2.02), 11, .09, 1, back=.05)
    tube([(0, -1.8, 2.24), (0, -2.1, 2.17), (0, -2.45, 2.09)], [.04, .04, .015], 'skin#b85a62', 9, 3, flat=.4)
    # sail: membrane sagging between tall spines, banded colours
    f = lambda y: 1.25*max(0, math.sin(math.pi*min(1, max(0, (y+1.0)/2.85))))**.75
    zb = lambda y: np.interp(y, [-1.0, -.8, .5, 1.9], [1.95, 2.1, 2.1, 1.72])
    ns = 15
    Y = np.linspace(-.92, 1.78, ns)

    def sail(u, v):
        y = -.92+2.7*u
        q = (u*(ns-1)) % 1
        h = f(y)*(1-.09*math.sin(math.pi*q))
        return .045*math.sin(math.pi*v)*math.sin(u*9)+.012*math.sin(TAU*q)*v, y+.14*v*h, zb(y)+v*h
    sheet(sail, (ns-1)*4, 9, 'skin', .035, soft=65)

    def show(V, N, C):
        h = np.array([f(y) for y in V[:, 1]])
        t = np.clip((V[:, 2]-2.0)/np.maximum(h, .2), 0, 1)
        q = np.sin(V[:, 1]*7+t*2.4+.6*waves(V, 3, 5))
        C = mix(mix('#3a5a62', '#d8602a', np.clip(t*1.6-.15, 0, 1)), '#f4c050', np.clip(q*2.4-1.0, 0, 1)*np.clip(t*2-.4, 0, 1)*.85)
        return mix(C, '#1c2c30', np.clip((t-.86)*6, 0, .85))*(1+.12*waves(V, 9, 7))[:, None]
    rework(S.parts[-1], lambda V, N: .004*waves(V, 14, 8), show)
    for i, y in enumerate(Y):
        if 0 < i < ns-1:
            q = [np.array(sail(i/(ns-1), v))+[0, 0, .03*v] for v in np.linspace(-.05, 1, 6)]
            tube(q, np.linspace(.05, .016, 6), 'skin#3c565c', 9, 0)
    p, n = settle(body, lambda V, N: (N[:, 2] > .3) & (V[:, 2] > 1.5) & (np.abs(V[:, 0]) > .1) & (V[:, 1] < 2.6), .16, most=90)
    scutes(p, n, .045, .035, 'skin#34484e')
    for i in range(12):
        y = 1.9+i*.15
        z = np.interp(y, [1.7, 2.8, 3.7], [1.84, 1.53, 1.42])
        scutes([np.array([.1*max(0, y-2.8), y, z])], [np.array([0, 0, 1.])], .07-.003*i, .13-.006*i, 'skin#34484e', .9, seed=i)


@asset('creatures', 'dinosaur-egg-nest', DI+' idle-and-incremental', 'hatching baby jurassic')
def _():
    n0 = len(S.parts)
    lathe([(0, .07), (.3, .08), (.44, .13), (.52, .12), (.62, .03), (.7, 0)][::-1], m='soil', seg=56, sm=3, soft=70)
    rework(S.parts[n0], lambda V, N: .016*waves(V, 11, 3)+.01*waves(V, 27, 4), lambda V, N, C: mix('#4a3826', '#7a6040', .5+.5*waves(V, 9, 5)))
    # woven twigs in rising rings, with leaves and down
    for i in range(110):
        a, k = i*2.4, i % 5
        r, z = .44+.035*math.sin(i*1.7)+.015*k, .1+.035*k
        b = rand(.5, .95)*(1 if i % 3 else -1)
        q = [(r*math.cos(a+b*t)*(1+.06*(t in (0, 1))), r*math.sin(a+b*t)*(1+.06*(t in (0, 1))), z+rand(-.02, .035)) for t in (0, .5, 1)]
        tube(q, [.012, .011, .006], 'bark'+('#8a6a44', '#6a4e32', '#a08458')[i % 3], 5, 3)
    for i in range(44):
        a = i*2.4
        r = rand(.1, .4)
        leaf(rand(.13, .2), .05, (r*math.cos(a), r*math.sin(a), rand(.085, .12)), 'leaf'+('#6a8a3a', '#a8903a', '#8a5a2a')[i % 3], (rand(-20, 20), rand(-12, 6), rand(0, 360)), t=.0, n=4)
    ring_ = [(.5*math.cos(i*2.4), .5*math.sin(i*2.4), rand(.2, .25)) for i in range(16)]
    foliage([(p, (p[0], p[1], .5)) for p in ring_[::2]], .13, 7, .11, .05)

    def shell(V, N, C):
        s = cell(V, .021, 7)[0]
        t = waves(V, 22, 6)
        return mix(mix('#eadfbe', '#c4b486', np.clip(.4+.5*t, 0, 1)), '#6a6a3c', np.clip((waves(V, 60, 9)-.42)*4, 0, .85))*(.88+.12*s)[:, None]
    pr = [(0, -.145), (.045, -.137), (.085, -.112), (.112, -.06), (.119, 0), (.108, .06), (.082, .115), (.045, .15), (0, .162)]
    for x, y, rx, ry, rz in ((-.19, .08, 12, 24, 0), (.2, .11, 8, -26, 40), (.02, .25, -22, 4, 80), (-.27, -.17, 30, 30, 20)):
        with at(x, y, .215, (rx, ry, rz)):
            lathe(pr, m='gloss', seg=34, sm=3, soft=80)
            rework(S.parts[-1], lambda V, N: .0011*waves(V, 45, 3), shell)
    # cracks on the egg that hatches next
    with at(.2, .11, .215, (8, -26, 40)):
        q, a, z = [], -2.2, .03
        for i in range(9):
            a += .2
            z += (-1)**i*rand(.012, .032)
            w = np.interp(z, [p[1] for p in pr], [p[0] for p in pr])+.001
            q.append((w*math.cos(a), w*math.sin(a), z))
        tube(q, .0022, 'black', 5, 0)
    # open shell with a jagged rim and a hatchling
    with at(.03, -.17, .1):
        def cup(u, v):
            a = u*TAU
            r = np.interp(v, [0, .2, .5, .8, 1], [.02, .075, .108, .119, .117])
            z = np.interp(v, [0, .2, .5, .8, 1], [0, .012, .05, .1, .13])
            return r*math.cos(a), r*math.sin(a), z+(v > .99)*(.028*abs(math.sin(a*5.5))+.012*math.sin(a*13))
        sheet(cup, 66, 8, 'gloss', .005, soft=60)
        rework(S.parts[-1], None, shell)
        c, b = '#7aa85a', '#e4dca8'
        P = [((0, .01, .08), (0, -.01, .17), .078, .056, c), ((0, -.035, .1), (0, -.045, .17), .05, .038, b), ((0, -.01, .19), (0, -.025, .235), .045, .045, c)]+[p for s in sides() for p in (((s*.052, -.045, .15), (s*.075, -.09, .142), .017, .012, c), ((s*.075, -.09, .142), (s*.072, -.118, .15), .012, .009, c))]
        sculpt(P, .018, 52, 'skin', *hide(.012, '#33552a', seed=21, stripes=38))
        HP = [((0, -.01, .2), (0, -.02, .255), .045, .058, c), ((0, -.03, .262), (0, -.06, .262), .06, .05, c), ((0, -.07, .25), (0, -.125, .242), .042, .028, c), ((0, -.05, .222), (0, -.11, .205), .03, .02, b), ((0, -.07, .23), (0, -.115, .22), .02, .015, '#c05a62')]+[((s*.036, -.055, .3), (s*.034, -.085, .292), .014, .009, c) for s in sides()]
        V = sculpt(HP, .012, 62, 'skin', *hide(.011, '#33552a', seed=22, stripes=38), cuts=[((s*.014, -.153, .25), None, (.004, .005, .003), 0, '#1a1410') for s in sides()])
        eye(V, -.078, .268, .0175, '#f0b020', False)
        for s in sides():
            for i in (-1, 0, 1):
                claws([((s*(.072+i*.007), -.124, .152), i*12*s)], .0035, .014)
        fangs((.02, -.112, .224), (.008, -.148, .222), 3, .009)
        with at(.012, .0, .318, (14, 10, 0)):
            sheet(lambda u, v: (.054*math.sin(v*1.5)*(1+.13*math.sin(u*TAU*5)*(v > .99))*math.cos(u*TAU), .054*math.sin(v*1.5)*(1+.13*math.sin(u*TAU*5)*(v > .99))*math.sin(u*TAU), .034*math.cos(v*1.5)-.0+.007*math.sin(u*TAU*7)*(v > .99)), 40, 5, 'gloss', .004, soft=60)
            rework(S.parts[-1], None, shell)
    for i in range(9):
        a = i*2.4
        with at(.03+.18*math.cos(a), -.2+.12*math.sin(a), .125, (rand(-40, 40), rand(-40, 40), rand(0, 360))):
            extr([(-.018, -.01), (.012, -.016), (.022, .006), (-.004, .018)], .004, m='gloss#e4d8b4', plane='xy', b=0)
    for i in range(9):
        a = i*2.4+.7
        rock(rand(.05, .1), rand(.05, .08), rand(.03, .06), (.63*math.cos(a), .63*math.sin(a), .005), 'stone#8a8478', sub=2, seed=i)
        tuft(8, .15, .012, .04, at_=(.6*math.cos(a+.4), .6*math.sin(a+.4), .02))


@asset('creatures', 'dinosaur-skeleton-museum', DI+' escape-room-and-hidden-object', 'fossil bones exhibit t-rex')
def _():
    B = 'bone#ffffff'
    aged = lambda V, N, C: mix(mix('#e0cfa4', '#a88a5a', np.clip(.35+.55*waves(V, 7, 3), 0, 1)), '#5a4428', np.clip(.5*(waves(V, 19, 5)-.35), 0, .5))

    def bones(P, k, res, cuts=(), amp=.004):
        return sculpt([(*p[:4], '#ffffff') for p in P], k, int(res*.54), 'bone', lambda V, N: amp*waves(V, 24, 6), aged, cuts)
    # plinth with sand bed, brass plaque, rope barrier and lamps
    box(1.9, 5.3, .1, m='walnut', b=.015)
    box(1.76, 5.16, .09, (0, 0, .1), 'walnut', b=.015)
    sheet(lambda u, v: ((u-.5)*1.66, (v-.5)*5.06, .218+.012*math.sin(u*9+v*14)+.01*math.sin(v*31)), 14, 34, 'sand', 0, soft=70)
    for s in sides():
        box(.05, 5.16, .05, (s*.855, 0, .19), 'brass', b=.008)
        box(1.66, .05, .05, (0, s*2.555, .19), 'brass', b=.008)
    with at(0, -2.7, .09, (-24, 0, 0)):
        box(.9, .03, .34, m='brass', b=.008)
        box(.82, .02, .27, (0, -.012, .035), 'black', b=.003)
        text('T REX', .13, (0, -.026, .13), 'brass', t=.012)
        box(.5, .012, .014, (0, -.024, .09), 'brass', b=0)
        box(.36, .012, .014, (0, -.024, .062), 'brass', b=0)
    for x, y in ((-.72, -1.7), (.72, -1.7), (-.72, 1.9), (.72, 1.9)):
        with at(x, y, .2, (0, 0, math.degrees(math.atan2(-x, y)))):
            cyl(.05, .03, m='black', seg=18)
            rod((0, 0, .03), (0, 0, .1), .012, 'black', seg=8)
            with at(0, 0, .14, (-50, 0, 0)):
                lathe([(0, -.05), (.03, -.05), (.05, .03), (.045, .035), (0, .02)], m='black', seg=18)
                cyl(.04, .004, (0, 0, .024), 'glow#fff0c8*1.6', seg=16)
    sp = spline([(0, -1.5, 2.62), (0, -1.28, 2.42), (0, -.95, 2.12), (0, -.5, 1.98), (0, .1, 1.95), (0, .7, 1.86), (0, 1.4, 1.74), (0, 2.1, 1.78), (.05, 2.6, 1.92)], 6)
    d = np.r_[0, np.cumsum(np.linalg.norm(np.diff(sp, axis=0), axis=1))]
    n = 42
    t = np.linspace(0, d[-1], n)
    sp = np.c_[tuple(np.interp(t, d, sp[:, i]) for i in range(3))]
    V0 = [((0, -.035, 0), (0, .035, 0), .052, .052), ((0, .0, .045), (0, .035, .16), .022, .016), ((.02, 0, .03), (.12, .03, .05), .018, .012), ((-.02, 0, .03), (-.12, .03, .05), .018, .012), ((.03, -.03, .055), (.035, -.06, .075), .014, .01), ((-.03, -.03, .055), (-.035, -.06, .075), .014, .01)]
    bones(V0, .016, 22, amp=.002)
    vert = S.parts.pop()
    for i in range(n):
        k = np.interp(i, [0, 8, 20, 30, n-1], [.85, 1.05, 1.15, .75, .22])
        a = sp[min(i+1, n-1)]-sp[max(i-1, 0)]
        with at(*sp[i], rot=(math.degrees(math.atan2(a[2], a[1])), 0, 0), s=k):
            emit(vert.local, vert.F, B, soft=60, tint=np.clip(vert.tint*rand(.9, 1.06), 0, 1))
        if i > 27 and i < 41:
            q = sp[i]
            rod(tuple(q-[0, 0, .03]), tuple(q+[0, .05, -.03-.2*k]), .016*k, 'bone#c8b484', .007, 7)
    # rib cage, belly ribs, hips, shoulders
    for i in range(12):
        p = sp[10+i]
        R = [.2, .25, .29, .31, .325, .33, .325, .31, .29, .26, .22, .17][i]
        for s in sides():
            q = spline([p+[s*.04, 0, .02], p+[s*R*.72, .02, .0], p+[s*R, .05, -R*.75], p+[s*R*.8, .03, -R*1.6], p+[s*R*.28, -.05, -R*2.05]], 4)
            tube(q, np.interp(np.linspace(0, 1, len(q)), [0, .2, .8, 1], [.024, .02, .017, .012]), 'bone#d8c698', 8, 0, flat=.75)
    for i in range(8):
        p = sp[12+i]
        w = .16-.008*abs(i-3)
        z = p[2]-.66+.03*abs(i-3)
        tube([(-w, p[1]+.02, z+.07), (0, p[1]-.06, z), (w, p[1]+.02, z+.07)], .009, 'bone#c8b484', 6, 4)
    H = []
    for s in sides():
        H += [((s*.1, .18, 1.98), (s*.12, .55, 2.0), .07, .06), ((s*.13, .4, 1.98), (s*.13, .3, 1.8), .055, .045), ((s*.12, .3, 1.8), (s*.04, -.05, 1.42), .04, .035), ((s*.12, .4, 1.82), (s*.05, .78, 1.45), .038, .024), ((s*.13, .28, 1.98), (s*.12, .15, 2.1), .04, .02), ((s*.13, .5, 2.0), (s*.12, .6, 2.1), .04, .02)]
    H += [((-.04, -.1, 1.39), (.04, -.1, 1.39), .05, .05), ((-.05, .1, 1.39), (.05, -.16, 1.37), .03, .045)]
    bones(H, .04, 56)

    def bone(a, b, r):
        """Long bone with double-knobbed ends."""
        a, b = np.array(a, float), np.array(b, float)
        x = np.array([r*.75, 0, 0])
        m_ = (a+b)/2+[0, r*.25, 0]
        return [(a, m_, r*.8, r*.62), (m_, b, r*.62, r*.72), (a-x, None, (r*.95, r*1.05, r*.95), 0), (a+x, None, (r*.95, r*1.05, r*.95), 0), (b-x, None, (r*.85, r, r*.85), 0), (b+x, None, (r*.85, r, r*.85), 0)]
    for s, st in ((1, -.22), (-1, .28)):
        hip, knee, ank, ft = (s*.24, .3, 1.8), (s*.29, .02+st*.55, 1.18), (s*.28, .42+st, .66), (s*.28, .2+st, .29)
        bones(bone(hip, knee, .062), .025, 40)
        ball(.05, (s*.17, .3, 1.8), 'bone#d8c698', seg=12, rows=8)
        bones(bone(np.array(knee)+[0, 0, -.09], np.array(ank)+[0, 0, .06], .048), .02, 38)
        rod((s*.345, knee[1]+.05, 1.1), (s*.325, ank[1], .72), .017, 'bone#c8b484', .012, 8)
        for i in (-1, 0, 1):
            bones(bone(np.array(ank)+[i*.035, 0, -.03], np.array(ft)+[i*.05, 0, 0], .024), .012, 24, amp=.001)
            a = math.radians(i*22)
            u = np.array([math.sin(a), -math.cos(a), 0])
            q = np.array(ft)+[i*.05, 0, -.02]
            for j, l in enumerate((.12, .1, .08)):
                e = q+u*l+[0, 0, -.018]
                bones(bone(q+u*.012, e-u*.008, .021-.002*j), .01, 18, amp=.001)
                q = e
            claws([(q, i*22)], .02, .1, 'bone#8a7048')
        bones([((s*.17, -.62, 1.98), (s*.24, -.9, 1.6), .035, .03), ((s*.24, -.9, 1.6), (s*.1, -1.0, 1.5), .035, .022), ((s*.24, -.9, 1.6), None, (.045, .05, .05), 0)], .02, 34)
        bones(bone((s*.25, -.92, 1.56), (s*.28, -.82, 1.36), .022), .012, 22, amp=.001)
        bones(bone((s*.28, -.83, 1.34), (s*.26, -.98, 1.25), .016), .01, 20, amp=.001)
        for i in sides():
            claws([((s*.26+i*.018, -1.0, 1.24), i*10)], .011, .09, 'bone#8a7048', 1)
    # skull with openings, teeth and a dropped jaw
    with at(0, -1.52, 2.68, (-4, 0, 0)):
        P = [((0, .02, .06), (0, -.22, .1), .13, .13), ((0, -.22, .09), (0, -.85, .0), .13, .075), ((0, -.35, .15), (0, -.8, .08), .045, .04), ((0, .06, -.02), None, (.07, .06, .07), 0)]
        for s in sides():
            P += [((s*.13, .04, .1), (s*.13, .06, -.12), .05, .04), ((s*.14, .0, -.06), (s*.12, -.4, -.05), .035, .045), ((s*.12, -.4, -.05), (s*.055, -.88, -.05), .045, .042), ((s*.12, -.16, .19), (s*.11, -.34, .19), .045, .035), ((s*.13, -.3, .12), (s*.13, -.33, -.05), .032, .03)]
        Q = [((s*.17, -.22, .08), None, (.1, .055, .062), 0, '#ffffff') for s in sides()]+[((s*.17, -.08, .04), None, (.09, .05, .08), 0, '#ffffff') for s in sides()]+[((s*.15, -.47, .055), None, (.075, .1, .05), 0, '#ffffff') for s in sides()]+[((s*.08, -.83, .065), None, (.05, .05, .024), 0, '#ffffff') for s in sides()]+[((0, -.1, -.08), (0, -.75, -.08), .07, .04, '#ffffff')]
        bones(P, .022, 84, Q)
        fangs((.125, -.34, -.085), (.05, -.92, -.085), 10, .1, m='bone#efe2c0')
        with at(0, .05, -.13, (17, 0, 0)):
            J = [p for s in sides() for p in (((s*.13, .0, .0), (s*.12, -.3, -.02), .04, .06), ((s*.12, -.3, -.02), (s*.035, -.86, -.0), .055, .036))]+[((-.03, -.87, .0), (.03, -.87, .0), .036, .036)]
            bones(J, .02, 62, [((s*.12, -.2, -.0), None, (.09, .05, .022), 0, '#ffffff') for s in sides()])
            fangs((.115, -.34, .03), (.035, -.88, .03), 9, .065, 1, m='bone#efe2c0')
    # steel armature and an ammonite with its label in the sand
    for y, z in ((-.62, 1.92), (1.0, 1.72)):
        cyl(.07, .02, (0, y, .2), 'darksteel', seg=20)
        rod((0, y, .2), (0, y, z), .017, 'darksteel', seg=10)
        torus(.05, .009, (0, y, z+.04), 'darksteel', axis='y', seg=18, seg2=6)
    with at(.5, -1.0, .23, (12, 0, 30)):
        q = np.linspace(0, 3.2*TAU, 90)
        r = .02+.12*(q/q[-1])**1.5
        tube(np.c_[r*np.cos(q), r*np.sin(q), 0*q], (.006+.034*(q/q[-1])**1.5)*(1+.1*np.sin(q*9)), 'stone#a8906a', 9, 0)
