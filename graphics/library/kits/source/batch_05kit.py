"""Parts shared by the batch 5 models: sculpted skins, bodies, masonry, roofs, wheels, tracks and cabs."""
from families import *  # noqa: F401,F403
import forge
from families import text as lettering
from forge import S
import contextlib

UP = np.array([0, 0, 1.])
# the shared kinds again with finer tiles, for things looked at from closer than a building
KINDS.update({
    'derma': ('#d9a07a', 0, .55, 'pores', .075), 'weave': ('#8c3b3b', 0, .93, 'cloth', .04), 'wrap': ('#cdb98c', 0, .95, 'cloth', .05),
    'strap': ('#6b4226', 0, .62, 'leather', .13), 'pelt': ('#8a6a48', 0, .95, 'fur', .16), 'board': ('#9a6b3f', 0, .72, 'wood', .34),
    'ivory': ('#ded3b8', 0, .42, 'glaze', .3), 'horn': ('#3a2f28', 0, .5, 'glaze', .3),
    'drab': ('#5d6844', 0, .68, 'coat', .9), 'body': ('#e8a41a', 0, .4, 'coat', .9), 'trim': ('#1d1f22', 0, .55, 'coat', .6),
    'clay': ('#a5513a', 0, .8, 'plaster', .7), 'forged': ('#3a3b3f', .6, .6, 'coat', .5),
    'crumb': ('#d8a45a', 0, .72, 'plaster', .05), 'plate': ('#7d8288', 1, .45, 'worn', .22), 'grit': ('#8d8a83', 0, .9, 'stone', .4),
})

WEAR['body'] = ('#a4a8ac', .8)  # painted machinery: clean faces, chipped edges
WEAR['drab'] = ('#8a8c88', .72)


def unit(v):
    v = np.asarray(v, float)
    return v/max(np.linalg.norm(v), 1e-12)


# ---- sculpted skins ------------------------------------------------------------------------------
def _dist(P, q):
    a = np.asarray(q[0], float)
    if q[1] is None:
        s = np.asarray(q[2], float)*np.ones(3)
        e = np.linalg.norm((P-a)/s, axis=-1)
        g = np.linalg.norm((P-a)/(s*s), axis=-1)
        return np.where(e < 1e-4, -s.min(), e*(e-1)/np.maximum(g, 1e-6))
    d = np.asarray(q[1], float)-a
    t = np.clip(((P-a) @ d)/max(d @ d, 1e-12), 0, 1)
    return np.linalg.norm(P-a-t[..., None]*d, axis=-1)-(q[2]+(q[3]-q[2])*t)


def smooth(P, freq, seed, n=5):
    """waves() for points in any array shape."""
    P = np.asarray(P, float)
    return waves(P.reshape(-1, 3), freq, seed, n).reshape(P.shape[:-1])


_SKINS = {}


def _surface(field, lo, hi, res):
    """Marching cubes that samples finely only where a coarse pass finds the surface near."""
    from skimage.measure import marching_cubes
    h = float(np.max(hi-lo))/res
    c = 4
    n = np.ceil((hi-lo)/(h*c)).astype(int)+1
    A = [lo[i]+np.arange(n[i]+1)*h*c for i in range(3)]
    g = field(np.stack(np.meshgrid(*A, indexing='ij'), -1))
    f = np.repeat(np.repeat(np.repeat(np.where(g > 0, h, -h)[:-1, :-1, :-1], c, 0), c, 1), c, 2).astype(float)
    # a cell is near when any of its corners is within its own diagonal of the surface
    m = np.abs(g) < h*c*1.9
    q = np.zeros_like(m[:-1, :-1, :-1])
    for i in (0, 1):
        for j in (0, 1):
            for k in (0, 1):
                q |= m[i:m.shape[0]-1+i, j:m.shape[1]-1+j, k:m.shape[2]-1+k]
    I = np.argwhere(np.repeat(np.repeat(np.repeat(q, c, 0), c, 1), c, 2))
    for i in range(0, len(I), 200000):
        J = I[i:i+200000]
        f[J[:, 0], J[:, 1], J[:, 2]] = field(lo+J*h)
    V, F, _, _ = marching_cubes(np.pad(f, 1, constant_values=h), 0, spacing=(h, h, h))
    V = np.asarray(V, float)-h+lo
    a, b, d = (V[F]-V.mean(0)).transpose(1, 0, 2)
    if np.einsum('ij,ij->i', a, np.cross(b, d)).sum() < 0:
        F = F[:, ::-1]
    return V, F, h


def sculpt(prims, k=.03, res=120, m='skin', cuts=(), clip=(), bump=None, grow=0., tol=None, tint=None, soft=75, at_=(0, 0, 0), rot=(0, 0, 0), tris=0):
    """sdf() with fine sampling thinned out where the surface is flat, so small folds keep their triangles.

    prims are as in sdf(). cuts are subtracted with a blend of k/2 (or a trailing number); clip holds planes
    (point, normal) whose front side is removed; bump(P) is added to the distance; grow inflates everything.
    tint is fn(V, colour) -> colour. Returns the vertices.
    """
    import manifold3d as mf
    cols = [q[-1] if isinstance(q[-1], str) else None for q in prims]

    def field(P, full=False):
        lo, acc, ds = None, None, []
        ds = [_dist(P, q)-grow for q in prims]
        lo = np.minimum.reduce(ds)
        acc = sum(np.exp(-np.minimum((d-lo)/k, 40)) for d in ds)
        f = lo-k*np.log(acc)
        for q in cuts:
            kk = q[-1] if len(q) == 5 or (q[1] is None and len(q) == 4) else k*.5
            c = -_dist(P, q)
            h = np.clip(.5+.5*(c-f)/kk, 0, 1)
            f = f*(1-h)+c*h+kk*h*(1-h)
        if bump is not None:
            f = f+bump(P)
        for p, n in clip:
            f = np.maximum(f, (P-np.asarray(p, float)) @ unit(n))
        return (f, ds) if full else f
    pts = []
    for q in prims:
        r = np.asarray(q[2], float)*np.ones(3) if q[1] is None else np.full(3, max(q[2], q[3]))
        for c in (q[0], q[0] if q[1] is None else q[1]):
            pts += [np.asarray(c)-r, np.asarray(c)+r]
    lo, hi = np.min(pts, 0)-k*1.5-grow, np.max(pts, 0)+k*1.5+grow
    # every pass over a model asks for the same skins in the same order: only the first has to sample them
    key = (S.count, res, k, grow, str(prims))
    if S.size and key in _SKINS:
        V, F, h = _SKINS[key]
    else:
        if not S.size and S.count == 0:
            _SKINS.clear()
        V, F, h = _surface(field, lo, hi, res)
        _SKINS[key] = V, F, h
    s = mf.Manifold(mf.Mesh64(V, F.astype(np.uint64)))
    want = (tris or .38*res*res)/S.lean**.25
    if s.status() == mf.Error.NoError:
        e = h*.09 if tol is None else tol
        g = s.simplify(e)
        while g.num_tri() > want:
            e *= 1.4
            g = g.simplify(e)
        g = g.to_mesh64()
        V, F = np.asarray(g.vert_properties)[:, :3].copy(), np.asarray(g.tri_verts).astype(int)
    else:
        raise ValueError(f'open skin: {s.status()}')
    C = None
    if any(cols) or tint:
        _, ds = field(V, True)
        ds = np.stack(ds)
        T = np.array([lin(c) if c else (1, 1, 1) for c in cols])
        w = np.exp(-np.minimum((ds-ds.min(0))/(k*.28), 40))
        C = (w.T @ T)/w.sum(0)[:, None]
        if tint:
            C = np.clip(tint(V, C), 0, 1)
    emit(V, F, m, at_, rot, soft=soft, tint=C)
    return V


def blotch(freq=9., amt=.25, seed=3, dark=None):
    """Tint function: uneven pigment."""
    d = lin(dark) if dark else None

    def f(V, C):
        n = np.clip(.5+.5*smooth(V, freq, seed)+.25*smooth(V, freq*3.1, seed+1), 0, 1)[:, None]
        return C*(1-amt*n) if d is None else C*(1-amt*n)+d*amt*n
    return f


def frame(p, d, n):
    """Push a frame at p with local -Z along d and local -Y towards n."""
    z = -unit(d)
    y = -np.asarray(n, float)
    y = unit(y-z*(y @ z))
    M = np.eye(4)
    M[:3, :3], M[:3, 3] = np.c_[np.cross(y, z), y, z], p
    return M


@contextlib.contextmanager
def framed(p, d, n):
    S.stack.append(S.stack[-1] @ frame(p, d, n))
    try:
        yield
    finally:
        S.stack.pop()


def hand(p, d, n, side, col, size=1., curl=.35, m='derma', claw=None, spread=.12, clawl=.03, res=64, tint=None):
    """Hand from the wrist p along d with its palm facing n. side is 1 for the left. curl runs 0..1."""
    q = size
    P = [((0, 0, .012*q), (0, 0, -.02*q), .026*q, .029*q, col), ((0, 0, -.052*q), None, (.041*q, .0165*q, .044*q), 0, col)]
    tips = []
    for i in range(4):
        x = (i-1.5)*.0205*q*side
        L = (.034, .040, .037, .028)[i if side > 0 else i]*q
        a, r = np.array([x, 0, -.088*q]), (.0098, .0102, .0098, .0086)[i]*q
        ang = math.radians(8+curl*70)
        sp = (i-1.5)*spread*side
        for j in range(3):
            v = np.array([math.sin(sp), -math.sin(ang), -math.cos(ang)])
            b = a+v*L*(1, .72, .55)[j]
            P.append((tuple(a), tuple(b), r*(1.03-.12*j), r*(.95-.12*j), col))
            a = b
            ang += math.radians(12+curl*72)
        tips.append((a, v))
    a = np.array([-side*.03*q, -.006*q, -.022*q])
    for L, v, r in ((.036, (-side*.62, -.35, -.7), .0135), (.031, (-side*(.4-.5*curl), -.55, -.72), .0112), (.024, (-side*(.1-.7*curl), -.6, -.75), .0098)):
        v = unit(v)
        b = a+v*L*q
        P.append((tuple(a), tuple(b), r*q, r*.92*q, col))
        a = b
    tips.append((a, v))
    with framed(p, d, n):
        sculpt(P, .0055*q, res, m, tint=tint)
        for a, v in tips:
            if claw:
                tube([tuple(a), tuple(a+v*clawl*.5*q), tuple(a+v*clawl*q+[0, -.006*q, 0])], [.0075*q, .0055*q, .0008], claw, 7, 3)


def head(c, col, r=1., m='derma', brow=1., jaw=1., cheek=1., nose=1., eye=('#efe6da', '#6a4a2c'), glow=None, ears='round', age=0., res=142, tint=None, mouth='#7a3a34', gape=0., extra=(), cuts=(),
         sunk=0., lid=None, look=0., bump=None, wide=1., slit=1., open_=.46, scowl=0.):
    """Face looking along -Y with its centre at c; r = 1 is an adult about 24 cm tall. eye holds the white and the iris."""
    ex, ez = .0315*wide, .0085
    P = [((0, .018, .045), None, (.074*wide, .093, .082), 0, col), ((0, -.028, -.012), None, (.059*wide, .060, .085), 0, col), ((0, -.034, -.073), None, (.047*jaw*wide, .046, .034), 0, col),
         ((0, -.076, -.099-gape*.5), None, (.019*jaw, .015, .015), 0, col), ((0, -.074, -.052), None, (.025, .017, .023), 0, col),
         ((0, -.086, .022), (0, -.1085*max(nose, .85), -.0185), .0066, .0092*nose, col), ((0, -.070, .050), None, (.046*wide, .020, .034), 0, col)]
    for s in sides():
        P += [((s*.011, -.0815, .0275-.003*scowl), (s*.052*wide, -.066, .0335+.004*scowl), .0078*brow, .0062*brow, col), ((s*.044*wide, -.057, -.020), None, (.0195*cheek, .021, .0125), 0, col), ((s*.0115*nose, -.0915, -.0250), None, (.0070*nose, .0100, .0062), 0, col),
              ((s*.050*jaw*wide, -.010, -.064), None, (.013*jaw, .025, .022), 0, col), ((s*.030, -.070, -.045), None, (.012, .012, .016), 0, col)]
    for t in (-.6, 0, .6):
        P += [((t*.022, -.0928+.007*t*t, -.0545-.0012*t*t), None, (.0085, .0050, .0030), 0, col)]
    P += [((0, -.0908, -.0655-gape), None, (.0145, .0052, .0036), 0, col), *extra]
    C = [((s*ex, -.0955, ez), None, (.0178, .0165, .0112+sunk), .005) for s in sides()]
    C += [((-.0225, -.0965, -.0598-gape*.5), (0, -.1035, -.0592-gape*.5), .0021+gape*.5, .0021+gape*.5, .0012), ((.0225, -.0965, -.0598-gape*.5), (0, -.1035, -.0592-gape*.5), .0021+gape*.5, .0021+gape*.5, .0012), ((0, -.0935, -.0595-gape*.5), None, (.0215, .0145, .0023+gape*.5), .0010)]
    C += [((s*.0060*nose, -.1045*max(nose, .85), -.0325), None, (.0030*nose, .005, .0042), .0012) for s in sides()]
    C += [((0, -.0985, -.0475), (0, -.1015, -.0385), .0018, .0014, .004)]
    if age:
        C += [((s*.0185, -.0945, -.029), (s*.031, -.084, -.055), .0008*age, .0010*age, .005) for s in sides()]
        C += [((-.034, -.0915, .056+.012*i), (.034, -.0915, .056+.012*i), .0007*age, .0007*age, .005) for i in range(3)]
    lips, socket = lin(mouth), lin(lid or col)

    def paint(V, K):
        if tint is not None:
            K = tint(V, K)
        x, y, z = V.T
        zc = -.0598-gape*.5
        u = np.clip(1-(x/.0245)**2, 0, 1)
        k = np.clip(1.5*(1-((z-zc)/(.0011+gape*.5+.0088*np.sqrt(u)+1e-6))**2), 0, 1)*(y < -.066)*(u > 0)
        q = np.exp(-(((np.abs(x)-ex)/.022)**2+((z-ez)/.0135)**2)**1.5)*(y < -.045)*.62
        K = K*(1-q[:, None])+socket*q[:, None]
        return K*(1-.8*k[:, None])+lips*.8*k[:, None]
    with at(*c, s=r):
        was, S.lean = S.lean, min(S.lean, 1.25)
        V = sculpt(P, .0078, res, m, cuts=[*C, *cuts], tint=paint, bump=bump)
        S.lean = was
        for s in sides():
            e = np.array([s*(ex-.0006), -.0728, ez])
            if glow:
                ball(.0132, tuple(e), glow, seg=18, rows=12)
            else:
                eyeball(e, (s*look+s*.05, -1, 0), .0142, eye[1], .42, .56, eye[0], slit, lid=m+(lid or col), open_=open_, seg=26)
            if ears:
                n = {'round': 0, 'point': 1, 'long': 2.4}[ears]
                x = s*.07*wide
                E = [((x+s*.006, .008, -.014), None, (.0075, .0125, .014), 0, col), ((x+s*.01, .014, .01), None, (.0085, .018, .023), 0, col)]
                if n:
                    E.append(((x+s*.012, .018, .018), (x+s*(.02+.03*n), .034+.012*n, .036+.022*n), .0125, .0022, col))
                sculpt(E, .005, 46, m, cuts=[((x+s*.019, .008, .008), None, (.0065, .0105, .0165), .003)], tint=tint)
    return V


def locks(c, n, L, w, col, where, rx=.078, ry=.099, rz=.090, comb=(0, .5, -1), drop=.6, lift=.10, up=.045, k=5, sm=2):
    """Strand hair on a head() at c: n locks rooted on the skull where where(unit direction) holds, combed along comb."""
    G, c = [], np.asarray(c, float)
    o = np.array([0, .018, up])
    R = np.array([rx, ry, rz])
    j = 0
    while len(G) < n and j < n*12:
        j += 1
        a, z = j*2.39996, 1-1.5*((j*.41421) % 1)
        d = np.array([math.cos(a)*math.sqrt(max(0, 1-z*z)), math.sin(a)*math.sqrt(max(0, 1-z*z)), z])
        if not where(d):
            continue
        l = (L(d) if callable(L) else L)*rand(.8, 1.15)
        f = np.asarray(comb(d) if callable(comb) else comb, float)+[rand(-.12, .12), rand(-.12, .12), 0]
        p, g = d.copy(), []
        for i in range(k):
            t = i/(k-1)
            g.append(c+o+p*R*(1+lift*math.sin(min(1, t*1.6)*math.pi/2)*rand(.8, 1.2))+np.array([0, 0, -l*drop*max(0, t-.45)**1.5]))
            q = f-p*(f @ p)
            p = p+q/max(np.linalg.norm(q), 1e-6)*l/(k-1)/.09
            s = np.linalg.norm(p)
            p = p/s if s > 1 else p
        G.append(g)
    return hair(G, w, col, centre=tuple(c+o), sm=sm)


def body(col, H=1.8, w=1., arms=None, legs=None, belly=0., lean=0., top=None, low=None, muscle=1., res=150, m='derma', neck=1., bump=None, tint=None, shoulder=1., limb=1., part='all', grow=0., k=.026, clip=(), only=None):
    """Muscled standing figure facing -Y without its head, hands or feet. Returns the joints.

    arms holds (elbow, wrist) and legs (knee, ankle) for the right (-X) and left side, in metres at a height of 1.8.
    part picks 'torso', 'arms', 'legs' or 'all', so clothes can be cut from the same shape with grow.
    """
    h = H/1.8
    A = arms or (((-.29, .03, 1.14), (-.31, -.05, .89)), ((.29, .03, 1.14), (.31, -.05, .89)))
    L = legs or (((-.115, -.015, .5), (-.13, .02, .1)), ((.115, -.015, .5), (.13, .02, .1)))
    top, low = top or col, low or col
    u = muscle
    sw = .185*w*shoulder
    y = lambda z: lean*max(0, z-.95)/.5  # noqa: E731
    T = [((0, 0, .97), None, (.15*w, .105*w, .1), 0, low), ((0, y(1.1)-.008, 1.1), None, (.13*w, .092*w, .13), 0, top), ((0, y(1.3), 1.3), None, (.16*w, .112*w, .165), 0, top),
         ((0, y(1.45)+.018, 1.44), (0, y(1.58)+.002, 1.6), .06*neck, .053*neck, col)]
    if belly:
        T.append(((0, y(1.1)-.05-belly*.3, 1.07), None, (.15*w+belly*.35, .1+belly, .16), 0, top))
    X, Y = [], []
    J = {'arms': [], 'legs': []}
    for i, s in enumerate(sides()):
        T += [((s*.076*w, y(1.36)-.075*w, 1.355), None, (.078*w, .043*w*u, .06), 0, top), ((s*.115*w, y(1.27)+.045, 1.27), None, (.055*w*u, .065*w, .14), 0, top),
              ((s*.04, y(1.5)+.02, 1.52), (s*sw*.85, y(1.45)+.01, 1.455), .042*neck, .045*w*u, top)]
        if u > 1.05 and not belly:
            T += [((s*.032*w, y(1.0+.07*j)-.088*w, 1.04+.062*j), None, (.03*w, .022*w, .029), 0, top) for j in range(4)]
        e, q = (np.array(v, float) for v in A[i])
        a = np.array([s*sw, y(1.44), 1.435])
        d, g = unit(e-a), unit(q-e)
        X += [(tuple(a+[s*.012, 0, .0]), None, (.066*w*u, .066*w*u, .074), 0, top), (tuple(a), tuple(e), .052*limb*w, .038*limb*w, col), (tuple(a+(e-a)*.52-[0, .017*u, 0]), None, (.04*limb*w*u, .042*limb*w*u, .078), 0, col),
              (tuple(a+(e-a)*.5+[0, .02*u, 0]), None, (.04*limb*w*u, .04*limb*w*u, .088), 0, col), (tuple(e), tuple(q), .037*limb*w, .0245*limb*w, col), (tuple(e+(q-e)*.12), tuple(e+(q-e)*.5), .043*limb*w*u, .031*limb*w*u, col)]
        J['arms'].append((q*h, g, e*h, a*h))
        kn, an = (np.array(v, float) for v in L[i])
        hp = np.array([s*.082*w, .0, .93])
        Y += [((s*.07*w, .062*w, .945), None, (.082*w, .078*w, .088), 0, low), (tuple(hp), tuple(kn), .087*w, .053*w, low), (tuple(hp+(kn-hp)*.45-[0, .025*w, 0]), None, (.066*w*u, .055*w*u, .15), 0, low),
              (tuple(kn-[0, .012, 0]), None, (.047*w, .045*w, .05), 0, low), (tuple(kn), tuple(an), .049*w, .035*w, low), (tuple(kn+(an-kn)*.3+[0, .032*w, 0]), None, (.045*w*u, .043*w*u, .105), 0, low)]
        J['legs'].append((an*h, unit(an-kn), kn*h))
    P = {'all': T+X+Y, 'torso': T+X[:1]+X[6:7], 'arms': X, 'legs': Y+T[:2], 'shirt': T, 'coat': T+X}[part]
    if only:
        P = only(P)
    with at(s=h):
        sculpt(P, k, res, m, bump=bump, tint=tint, grow=grow, clip=clip)
    J['neck'] = np.array([0, y(1.58), 1.6])*h
    J['head'] = np.array([0, y(1.7)-.012, 1.7])*h
    return J


def folds(freq=(9, 9, 3), amp=.006, seed=2):
    """Cloth creases for bump=: noise stretched along the drop."""
    q = np.asarray(freq, float)
    return lambda P: amp*smooth(P*q, 2.2, seed)


def boot(p, s, m='strap#2a2018', size=1., h=.2, toe=0., sole='rubber#17140f', cuff=None, res=52):
    """Boot under an ankle p, pointing along -Y and turned out a little."""
    q = size
    with at(p[0], p[1], 0, (0, 0, s*10)):
        sculpt([((0, .012*q, h), (0, .012*q, .06*q), .05*q, .042*q), ((0, .025*q, .045*q), None, (.041*q, .05*q, .042*q)), ((0, -.03*q, .05*q), (0, -.12*q, .035*q+toe), .042*q, .036*q), ((0, -.135*q, .033*q+toe), None, (.043*q, .05*q, .03*q))], .018*q, res, m,
               clip=[((0, 0, .014*q), (0, 0, -1)), ((0, 0, h), (0, 0, 1))], bump=lambda P: .0022*np.sin(P[..., 2]*95/q)*np.exp(-((P[..., 2]-.1*q)/(.05*q))**2)+.0012*smooth(P, 26, 4))
        o = spline([(0, .073*q), (-.04*q, .05*q), (-.034*q, -.03*q), (-.047*q, -.12*q), (-.028*q, -.18*q), (0, -.19*q), (.028*q, -.18*q), (.047*q, -.12*q), (.034*q, -.03*q), (.04*q, .05*q)], 3, True)
        extr(o, .017*q, (0, 0, 0), sole, 'xy', b=.003)
        box(.074*q, .062*q, .012*q, (0, .038*q, -.0005), sole, b=.003)
        if cuff:
            torus(.052*q, .009*q, (0, .012*q, h), cuff, seg=24, seg2=8)


# ---- merged solids -------------------------------------------------------------------------------
def slabs(items, m, soft=20, bev=0., grain='x'):
    """Many small boxes in one mesh. Each is (centre, 3x3 axes or None, (sx, sy, sz), shade). bev chamfers the +Z face.
    The -Z face lies against something and is left out."""
    V, F, C = [], [], []
    m = ALIAS.get(m, m)
    if '#' not in m:
        m += KINDS[m][0]
    box8 = np.array([(x, y, z) for z in (-.5, .5) for x, y in ((-.5, -.5), (.5, -.5), (.5, .5), (-.5, .5))])
    q = [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]
    top = [(8, 9, 10, 11), (4, 5, 9, 8), (5, 6, 10, 9), (6, 7, 11, 10), (7, 4, 8, 11)]
    for c, A, s, t in items:
        s = np.asarray(s, float)
        v = box8*s
        quads = q[1:]
        if bev:
            b = min(bev, .3*min(s))
            hi = v[4:].copy()
            v[4:, 2] -= b
            hi[:, :2] -= np.sign(hi[:, :2])*b
            v = np.vstack([v, hi])
            quads = [*q[2:], *top]
        if A is not None:
            v = v @ np.asarray(A, float).T
        k = sum(map(len, V))
        V.append(v+np.asarray(c, float))
        F += [(k+a, k+b_, k+c_) for a, b_, c_, d in quads]+[(k+a, k+c_, k+d) for a, b_, c_, d in quads]
        t = np.ones(3)*t if np.isscalar(t) else np.asarray(t, float)
        C.append(np.tile(t, (len(v), 1)))
    return emit(np.vstack(V), F, m, soft=soft, tint=np.clip(np.vstack(C), 0, 1), grain=grain)


def masonry(w, h, m='stone', course=.3, block=.55, depth=.09, gap=.014, holes=(), at_=(0, 0, 0), rot=(0, 0, 0), vary=.28, rough=.03, top=None, bev=.03, seed=None):
    """Facing of separate stones on a wall whose surface is the XZ plane at y = 0, looking along -Y.

    holes are (x0, x1, z0, z1) openings; top(x) gives the wall's height where it is not level.
    """
    A = np.array([[1, 0, 0], [0, 0, -1.], [0, 1, 0]])
    out = []
    n = max(1, round(h/course))
    ch = h/n
    for r in range(n):
        z0, z1 = r*ch, (r+1)*ch
        x = -w/2-(rand(.2, .8)*block if r % 2 else 0)
        while x < w/2-1e-6:
            l = block*rand(.65, 1.4)
            a, b = max(x, -w/2), min(x+l, w/2)
            if w/2-b < block*.3:
                b = w/2
            x = b if b == w/2 else x+l
            parts = [(a, b)]
            for hx0, hx1, hz0, hz1 in holes:
                if hz0 < z1-ch*.35 and hz1 > z0+ch*.35:
                    parts = [q for p0, p1 in parts for q in ((p0, min(p1, hx0)), (max(p0, hx1), p1)) if q[1]-q[0] > .04]
            for p0, p1 in parts:
                if p1-p0 < .05:
                    continue
                zt = z1
                if top is not None:
                    zt = min(z1, top(p0), top(p1))
                    if zt-z0 < ch*.3:
                        continue
                d = depth*rand(.75, 1.25)
                out.append((((p0+p1)/2, -d/2+.02+rand(-rough, rough)*.3, (z0+zt)/2), A, (p1-p0-gap, zt-z0-gap, d), rand(1-vary, 1)*np.array([1, rand(.97, 1), rand(.93, 1)])))
    with at(*at_, rot=rot):
        return slabs(out, m, bev=bev, soft=52)


def shingles(P0, u, v, L, H, m='clay', tw=.26, th=.3, t=.03, lap=1.35, vary=.35, rag=.02, clip=None):
    """Overlapping roof tiles on the rectangle from P0 along u (length L, level) and v (length H, uphill)."""
    P0, u, v = np.asarray(P0, float), unit(u), unit(v)
    n = np.cross(u, v)
    rows, cols = max(1, round(H/th)), max(1, round(L/tw))
    dh, dw = H/rows, L/cols
    tilt = math.atan2(t*1.1, dh)
    w = v*math.cos(tilt)-n*math.sin(tilt)
    A = np.c_[u, w, np.cross(u, w)]
    out = []
    for r in range(rows):
        for c in range(cols+(r % 2)):
            a, b = (c-.5*(r % 2))*dw, (c+1-.5*(r % 2))*dw
            a, b = max(a, 0), min(b, L)
            if clip:
                lo, hi = clip((r+.35)*dh)
                a, b = max(a, lo), min(b, hi)
            if b-a < dw*.2:
                continue
            drop = rand(-rag, rag)
            l = dh*lap if r < rows-1 else dh*1.02
            c0 = P0+u*(a+b)/2+v*(r*dh+l/2-drop-.25*t)+n*t*rand(.95, 1.25)
            out.append((c0, A, (b-a-dw*.05, l, t), rand(1-vary, 1)*np.array([1, rand(.9, 1), rand(.86, 1)])))
    return slabs(out, m, bev=t*.35, soft=52, grain='y')


def gable2(w, d, h, at_=(0, 0, 0), m='clay', wall=None, over=.35, t=.05, rot=(0, 0, 0), tw=.26, th=.3, frame='walnut', barge=True, ridge=None, vary=.35, rafters=0, deck='wood#4a3626'):
    """Pitched roof of separate tiles with its ridge along X: deck, bargeboards, rafter ends and ridge caps."""
    with at(*at_, rot=rot):
        L, a = math.hypot(d/2, h), math.atan2(h, d/2)
        k = over/math.cos(a)
        W = w+2*over
        for s in sides():
            foot = np.array([0, s*(d/2+over), -over*math.tan(a)])
            v = np.array([0, -s*math.cos(a), math.sin(a)])
            u = np.array([-s*-1., 0, 0])*(-1 if s < 0 else 1)
            u = np.array([1., 0, 0]) if s < 0 else np.array([-1., 0, 0])
            beam(tuple(foot+v*.01), tuple(foot+v*(L+k)), W-.02, .05, deck, tuple(np.cross(u, v)))
            shingles(foot-u*W/2+np.cross(u, v)*.03, u, v, W, L+k, m, tw, th, t, vary=vary)
            if barge:
                for x in sides():
                    beam(tuple(foot+[x*(W/2+.012), 0, 0]-v*.03+np.cross(u, v)*-.03), tuple(foot+[x*(W/2+.012), 0, 0]+v*(L+k)+np.cross(u, v)*-.03), .055, .2 if w > 3 else .1, frame, tuple(np.cross(u, v)))
            for i in range(rafters):
                x = -w/2+w*(i+.5)/rafters
                q = foot+[x, 0, 0]-np.cross(u, v)*.09
                beam(tuple(q-v*-.02), tuple(q+v*(k+.15)), .1, .13, frame, tuple(np.cross(u, v)))
        n = max(2, round(W/(tw*1.4)))
        for i in range(n):
            x = -W/2+W*(i+.5)/n
            with at(x, 0, h+t*1.2+rand(-.004, .004), (0, rand(-1, 1), 0)):
                r = t*2.6
                extr(np.vstack([arc(r, 198, -18, 8), arc(r*.72, -18, 198, 8)]), W/n*1.06, m=ridge or m, plane='yz', b=t*.15, soft=40)
        if wall:
            extr([(-d/2, 0), (d/2, 0), (0, h)], w, (0, 0, 0), wall, 'yz', b=0)


def archstones(r, n, at_=(0, 0, 0), m='stone', w=.3, d=.2, a0=0, a1=180, rot=(0, 0, 0), vary=.2):
    """Wedge stones round an arch in the XZ plane."""
    with at(*at_, rot=rot):
        for i in range(n):
            p, q = a0+(a1-a0)*(i+.03)/n, a0+(a1-a0)*(i+.97)/n
            k = rand(.97, 1.06)
            extr(np.vstack([arc(r, p, q, 4), arc(r+w*k, q, p, 4)]), d*rand(.95, 1.08), m=m, b=min(.02, w*.07))


def thatch(P, Q, rows=5, n=70, m='straw', t=.1, lap=.45, rag=.1, tint=('#8a6c34', '#e8cf8c'), closed=False, eave=.12):
    """Straw laid in courses between two rows of points, eave P to ridge Q, each course ending in a ragged fringe."""
    P, Q = np.asarray(P, float), np.asarray(Q, float)
    k = len(P)
    f = np.linspace(0, k if closed else k-1, n+1)[:n if closed else n+1]
    ip = lambda A: np.c_[tuple(np.interp(f, np.arange(k+1 if closed else k), np.r_[A[:, j], A[:1, j]] if closed else A[:, j]) for j in range(3))]  # noqa: E731
    P, Q = ip(P), ip(Q)
    N = len(P)
    side = np.roll(P, -1, 0)-np.roll(P, 1, 0) if closed else np.gradient(P, axis=0)
    up = Q-P
    L = np.linalg.norm(up, axis=1).mean()
    nor = np.cross(side, up)
    nor /= np.linalg.norm(nor, axis=1)[:, None]
    if nor[:, 2].mean() < 0:
        nor = -nor
    V, F, C = [], [], []
    a, b = lin(tint[0]), lin(tint[1])
    for r in range(rows):
        lo, hi = r/rows, min(1, (r+1+lap)/rows)
        jag = np.array([rand(-1, 1) for _ in range(N)])*rag/L*(1 if r else 1.3)
        fat = np.array([rand(.7, 1.25) for _ in range(N)])*t
        shade = np.array([rand(.15, 1) for _ in range(N)])
        o = len(V)
        for q, h, c in ((lo-jag, 0*fat+.004-(eave if r == 0 else 0)*0, .25), (lo-jag+.004, fat*.55, .75), (lo+.25/rows*np.ones(N), fat, 1), (hi*np.ones(N), 0*fat+t*.25, .8)):
            V += list(P+up*np.asarray(q)[:, None]+nor*np.asarray(h)[:, None])
            C += [(a+(b-a)*s)*c for s in shade]
        for g in range(3):
            for i in range(N if closed else N-1):
                x, y = o+g*N+i, o+g*N+(i+1) % N
                F += [(x, y, y+N), (x, y+N, x+N)]
    F = np.array(F)
    V = np.array(V)
    T = V[F]
    if np.cross(T[:, 1]-T[:, 0], T[:, 2]-T[:, 0])[:, 2].sum() < 0:
        F = F[:, ::-1]
    return emit(V, F, m+'#ffffff', soft=40, tint=np.array(C), grain='y')


def nails(pts, r=.009, m='forged', n=(0, -1, 0)):
    """Forged nail heads facing n."""
    n = unit(n)
    a = math.degrees(math.acos(np.clip(n[2], -1, 1)))
    b = math.degrees(math.atan2(n[1], n[0]))
    for p in pts:
        with at(*p, rot=(0, 0, b)):
            with at(rot=(0, a, 0)):
                lathe([(r, -r*.3), (r*.92, r*.25), (r*.4, r*.55), (0, r*.6)], m=m, seg=7, soft=30)


def bolts(pts, r=.02, m='darksteel', n=(0, -1, 0), washer=True):
    """Hexagon bolt heads facing n."""
    n = unit(n)
    a, b = math.degrees(math.acos(np.clip(n[2], -1, 1))), math.degrees(math.atan2(n[1], n[0]))
    for p in pts:
        with at(*p, rot=(0, 0, b)):
            with at(rot=(0, a, 0)):
                if washer:
                    cyl(r*1.35, r*.35, m=m, seg=9, b=0)
                lathe([(r, 0), (r, r*.7), (r*.8, r*.95), (0, r*.95)], m=m, seg=6, soft=20)


def pipe(r, r_in, h, at_=(0, 0, 0), m='steel', seg=24, rot=(0, 0, 0), axis='z', b=None):
    """Tube wall; its lips are only rounded where that could be seen."""
    b = min(.2*(r-r_in), .01) if b is None else b
    if b and seen(b) > .0011:
        return forge.pipe(r, r_in, h, at_, m, seg, rot, axis, b)
    z = 0 if axis == 'z' else -h/2
    return lathe([(r_in, z+h), (r_in, z), (r, z), (r, z+h), (r_in, z+h)], at_, m, seg, rot, axis=axis)


# ---- old buildings ---------------------------------------------------------------------------------
def _shaded(fn):
    """Let tint be one colour for the whole part as well as a colour per point."""
    def run(*a, tint=None, **k):
        p = fn(*a, **k) if tint is None or np.ndim(tint) == 1 else fn(*a, tint=tint, **k)
        if tint is not None and np.ndim(tint) == 1:
            p.tint = np.tile(np.asarray(tint, float), (len(p.V), 1))
        return p
    return run


extr, box = _shaded(forge.extr), _shaded(forge.box)


FACE = np.array([[1, 0, 0], [0, 0, -1.], [0, 1, 0]])  # box axes with +Z towards -Y


def walls(w, d, h, at_=(0, 0, 0), m='stone', course=.3, block=.55, holes=((), (), (), ()), core=None, quoin=None, depth=.08, bev=.025, tops=(None, None, None, None), skip=()):
    """Four faced walls. holes and tops are per face: front, right, back, left."""
    with at(*at_):
        box(w, d, h, m=core or m, b=0)
        for f in range(4):
            if f in skip:
                continue
            l, o = (w, d/2) if f % 2 == 0 else (d, w/2)
            with at(rot=(0, 0, f*90)):
                masonry(l, h, m, course, block, depth, holes=holes[f], at_=(0, -o, 0), bev=bev, top=tops[f])
        if quoin:
            out, n = [], max(1, round(h/(course*1.25)))
            for i in range(n):
                for x in sides():
                    for y in sides():
                        a, b = (.62, .36) if (i+(x*y > 0)) % 2 else (.36, .62)
                        k = course/.3
                        out.append(((x*(w/2+.1-a*k/2), y*(d/2+.1-b*k/2), h*(i+.5)/n), None, (a*k, b*k, h/n-.02), rand(.8, 1)))
            slabs(out, quoin, bev=.02, soft=52)


def drum(r, h, at_=(0, 0, 0), m='stone', course=.4, block=.6, depth=.09, holes=(), bev=.025, vary=.28, r2=None):
    """Round tower of separate stones. holes are (angle from -Y in degrees, half width in degrees, z0, z1)."""
    out, r2 = [], r2 or r
    n = max(1, round(h/course))
    with at(*at_):
        cyl(r, h, m=m, r2=r2, seg=28, b=0)
        for i in range(n):
            R = r+(r2-r)*(i+.5)/n
            k = max(6, round(TAU*R/block))
            for j in range(k):
                a = TAU*(j+.5*(i % 2))/k-math.pi/2
                z, g = h*(i+.5)/n, math.degrees(a)+90
                if any(abs((g-a0+180) % 360-180) < aw and z0 < z < z1 for a0, aw, z0, z1 in holes):
                    continue
                e, t = np.array([math.cos(a), math.sin(a), 0]), np.array([-math.sin(a), math.cos(a), 0])
                out.append((e*(R+depth*.3)+[0, 0, z], np.c_[t, [0, 0, 1.], e], (TAU*R/k-.015, h/n-.015, depth*rand(.8, 1.4)), rand(1-vary, 1)*np.array([1, rand(.97, 1), rand(.93, 1)])))
        return slabs(out, m, bev=bev, soft=52)


def conetiles(r, h, at_=(0, 0, 0), m='clay', tw=.26, th=.3, t=.035, rag=.02, vary=.35, r2=.03, lap=1.4, deck='wood#4a3626'):
    """Round roof of overlapping tiles or straw bundles."""
    L = math.hypot(r-r2, h)
    rows, out = max(1, round(L/th)), []
    dh = L/rows
    q = math.atan2(t*1.1, dh)
    with at(*at_):
        lathe([(0, 0), (r-.02, 0), (r2, h-.01), (0, h-.01)], m=deck, seg=24)
        for i in range(rows):
            R = r+(r2-r)*(i+.4)/rows
            k = max(5, round(TAU*R/tw))
            for j in range(k):
                a = TAU*(j+.5*(i % 2)+rand(-.06, .06))/k
                e, s = np.array([math.cos(a), math.sin(a), 0]), np.array([-math.sin(a), math.cos(a), 0])
                v = unit(-e*(r-r2)+[0, 0, h])
                n = np.cross(s, v)
                w = v*math.cos(q)-n*math.sin(q)
                l = dh*lap if i < rows-1 else dh
                p = e*(r+(r2-r)*(i*dh)/L)+[0, 0, h*i*dh/L]
                out.append((p+v*(l/2-rand(-rag, rag)-.25*t)+n*t*rand(.8, 1.3), np.c_[s, w, np.cross(s, w)], (TAU*R/k*rand(.92, 1.02), l, t), rand(1-vary, 1)*np.array([1, rand(.9, 1), rand(.86, 1)])))
        return slabs(out, m, bev=t*.35, soft=52, grain='y')


def spire(w, h, at_=(0, 0, 0), m='slate', tw=.26, th=.3, t=.03, deck='wood#4a3626', cap=.0, hips='trim'):
    """Four-sided tiled roof."""
    with at(*at_):
        L = math.hypot(w/2, h)
        hull([(x*(w/2-.03), y*(w/2-.03), 0) for x in sides() for y in sides()]+[(0, 0, h-.04)], deck)
        for f in range(4):
            with at(rot=(0, 0, f*90)):
                v = np.array([0, w/2, h])/L
                shingles((-w/2, -w/2, 0), (1, 0, 0), v, w, L, m, tw, th, t, clip=lambda q: (w/2*q/L, w-w/2*q/L))
                beam((-w/2, -w/2, .02), (0, 0, h+.04), .12, .07, hips, (-1, -1, 1.))


def tframe(w, h, at_=(0, 0, 0), rot=(0, 0, 0), nx=4, holes=(), infill='plaster#e6dcc4', m='walnut', t=.16, brace=True, mid=.5, top=None):
    """Timber frame with plaster panels on the XZ plane, facing -Y. holes are kept free of rails and braces."""
    free = lambda x0, x1, z0, z1: all(x1 < a or x0 > b or z1 < c or z0 > d for a, b, c, d in holes)  # noqa: E731
    with at(*at_, rot=rot):
        box(w-.03, .1, h-.04, (0, .05, .02), infill, b=0)
        X = [-w/2+t/2+(w-t)*i/nx for i in range(nx+1)]
        for z in (0, h-t):
            box(w, .11, t, (0, -.025, z), m, b=.012, grain='x')
        for i, x in enumerate(X):
            if 0 < i < nx and not free(x-t/2, x+t/2, .1, h-.1):
                continue
            x += rand(-.02, .02)*(0 < i < nx)
            box(t*rand(.9, 1.1), .1, h-2*t+.01, (x, -.022, t-.005), m, (0, rand(-.5, .5), 0), b=.012, grain='z')
            nails([(x, -.075, z) for z in (t*.55, h-t*.55)], .02, m)
        for i in range(nx):
            a, b = X[i]+t/2, X[i+1]-t/2
            if mid and free(a, b, h*mid-t/2, h*mid+t/2):
                box(b-a+.02, .085, t*.8, ((a+b)/2, -.018, h*mid-t*.4), m, b=.01, grain='x')
            if brace and i in (0, nx-1) and free(a, b, .2, h-.2):
                s = 1 if i == 0 else -1
                x0, x1 = (a, b) if s > 0 else (b, a)
                q = np.array([(x0, h*mid+t*.3), (x0+(x1-x0)*.35, h*mid+(h-t-h*mid)*.62), (x1, h-t)])
                p = spline(q, 4)
                extr(np.vstack([p+[0, t*.42], p[::-1]-[0, t*.42]]), .08, (0, -.016, 0), m, b=.01)
                q[:, 1] = h*mid-(q[:, 1]-h*mid)
                p = spline(q, 4)
                extr(np.vstack([p+[0, t*.42], p[::-1]-[0, t*.42]]), .08, (0, -.016, 0), m, b=.01)


def leaded(w, h, at_=(0, 0, 0), rot=(0, 0, 0), lit='glow#ffb050*.55', m='walnut', n=4, shutters=None, sill=True, box_=None):
    """Casement with diamond panes, its foot at at_, standing out from the wall towards -Y."""
    with at(*at_, rot=rot):
        t = .085
        box(w, .03, h, (0, -.005, 0), lit, b=0)
        out, s = [], w/n
        for k in range(-int(h/s)-1, n+2):
            for q in sides():
                x0, x1 = (k*s, k*s+h) if q > 0 else (w-k*s-h, w-k*s)
                a, b = max(x0, 0), min(x1, w)
                if b-a < s*.2:
                    continue
                f = (lambda x: x-x0) if q > 0 else (lambda x: x1-x)
                P, Q = np.array([a-w/2, -.024, f(a)]), np.array([b-w/2, -.024, f(b)])
                d = unit(Q-P)
                out.append(((P+Q)/2, np.c_[d, np.cross([0, -1., 0], d), [0, -1., 0]], (np.linalg.norm(Q-P), .014, .020), 1))
        slabs(out, 'trim#3a3a3c', soft=20)
        for x in (-w/2, 0, w/2):
            box(t if x else t*.7, .1, h+t, (x, -.045, -t/2), m, b=.01, grain='z')
        for z in (-t/2, h-t/2):
            box(w+t*1.6, .11, t, (0, -.047, z), m, b=.01, grain='x')
        if sill:
            box(w+t*3, .19, .06, (0, -.08, -t/2-.05), m, b=.012, grain='x')
        for q in sides() if shutters else ():
            with at(q*(w/2+t*.6), -.05, 0, (0, 0, q*7)):
                for i in range(3):
                    box(w*.15, .035, h, (q*(w*.08+i*w*.158), 0, 0), shutters, b=.006, grain='z')
                for z in (.16, .78):
                    box(w*.48, .03, .07, (q*w*.24, -.03, h*z), shutters, b=.006); box(w*.4, .012, .035, (q*w*.2, -.05, h*z+.017), 'forged', b=.004)
        if box_:
            box(w*1.1, .22, .16, (0, -.16, -.27), m, b=.012); V = foliage([(np.array([x, -.18, -.1]), 0) for x in np.linspace(-w*.48, w*.48, 6)], .13, 90, .07, .035, tint=('#3a6a2a', '#8aba4a'))  # noqa: F841
            for i in range(14):
                ball(.032, (rand(-w*.5, w*.5), -.2-rand(0, .08), rand(-.05, .08)), 'leaf'+pick(*box_), s=(1, 1, .7), seg=7, rows=5)


def plankdoor(w, h, at_=(0, 0, 0), rot=(0, 0, 0), m='wood#6a4326', frame='walnut', arch=0., n=5, iron='forged', ajar=0.):
    """Boarded door on strap hinges in a heavy frame; arch is the rise of a round head."""
    with at(*at_, rot=rot):
        top = lambda x: h+arch*math.sqrt(max(0, 1-(2*x/w)**2))-(arch*0)  # noqa: E731
        for i in range(n):
            a, b = -w/2+w*i/n+.006, -w/2+w*(i+1)/n-.006
            x = np.linspace(b, a, 4)
            extr([(a, .01), (b, .01), *[(q, top(q)) for q in x]], .06, (0, -.03, 0), m, b=.007, grain='z', tint=np.ones(3)*rand(.78, 1))
        for z in (h*.17, h*.8):
            extr([(-w/2+.01, -.04), (w*.2, -.035), (w*.3, -.06), (w*.42, 0), (w*.3, .06), (w*.2, .035), (-w/2+.01, .04)], .02, (0, -.068, z), iron, b=.005)
            nails([(-w*.42+w*.2*i, -.078, z) for i in range(4)], .018, iron)
            cyl(.028, .13, (-w/2+.0, -.075, z-.065), iron, seg=10, b=0)
        torus(.06, .012, (w*.34, -.095, h*.45), iron, axis='y', seg=16, seg2=6); extr(circ(.05, 10), .015, (w*.34, -.068, h*.51), iron, b=.004); box(.05, .012, .09, (w*.34, -.066, h*.36), iron, b=.003)
        if frame:
            for s in sides():
                box(.14, .16, h, (s*(w/2+.07), -.03, 0), frame, b=.014, grain='z')
            if arch:
                P = np.array([(x, top(x)) for x in np.linspace(w/2+.0, -w/2-.0, 13)]); O = np.array([(x*(1+.28/w), h+(arch+.14)*math.sqrt(max(0, 1-(2*x/w)**2))) for x in np.linspace(-w/2, w/2, 13)])
                extr(np.vstack([P[::-1], O[::-1]])[::-1], .16, (0, -.03, 0), frame, b=.012)
            else:
                box(w+.44, .18, .17, (0, -.035, h), frame, b=.016, grain='x')


def cask(r, h, at_=(0, 0, 0), m='oak', rot=(0, 0, 0), lid=True, hoop='forged', fill=None):
    """Coopered barrel with raised staves and iron hoops."""
    with at(*at_, rot=rot):
        R = lambda z: r*(.8+.2*math.sin(math.pi*min(1, max(0, .08+.84*z/h))))  # noqa: E731
        rim = [(R(h)-.03, h), (R(h)-.035, h-.05)] if lid else [(R(h)-.03, h), (R(h)-.05, h*.3)]
        lathe([(0, 0), *[(R(h*i/6), h*i/6) for i in range(7)], *rim, (0, rim[-1][1])], m=m, seg=26, flute=(13, .012), soft=35)
        for t in (.08, .27, .73, .92):
            pipe(R(h*t)+.013, R(h*t)-.02, h*.052, (0, 0, h*t-h*.026), hoop, 22, b=0)
        if fill:
            cyl(R(h*.7)-.03, .02, (0, 0, h*.82), fill, seg=20, b=0)


def lantern(at_, s=1., rot=(0, 0, 0), m='forged', glow='glow#ffb648*1.6'):
    with at(*at_, rot=rot, s=s):
        cyl(.075, .02, (0, 0, 0), m, seg=10); cyl(.045, .16, (0, 0, .02), glow, seg=10, b=0); lathe([(.09, 0), (.03, .07), (.0, .08)], (0, 0, .18), m, 10); torus(.025, .006, (0, 0, .28), m, axis='y', seg=12, seg2=5)
        for i in ring(5, .066):
            box(.01, .01, .165, (0, 0, .018), m, b=0)


def cobbles(w, d, at_=(0, 0, 0), m='stone', s=.3, h=.07, vary=.35, inside=None, round_=False):
    """Paving of rounded setts on level ground."""
    out = []
    ny = max(1, round(d/s))
    for j in range(ny):
        x = -w/2+rand(0, s*.4)-s*.2
        while x < w/2-.05:
            l = s*rand(.75, 1.4)
            a, b = max(x, -w/2), min(x+l, w/2)
            x += l
            c = ((a+b)/2, -d/2+d*(j+.5)/ny)
            if b-a < .05 or (inside and not inside(*c)):
                continue
            out.append((np.array([*c, h/2+rand(-.012, .012)]), rotm((rand(-3, 3), rand(-3, 3), rand(-3, 3))), (b-a-.02, d/ny-.02, h), rand(1-vary, 1)*np.array([1, rand(.96, 1), rand(.92, 1)])))
    with at(*at_):
        return slabs(out, m, bev=h*.3, soft=52)


# letters the shared alphabet lacks
_MORE = {'6': '453616050110304142331302', '8': '130405163645443313 130201103041423313', '9': '443313040516364541301001', ':': '2122 2425', '.': '2021', '/': '0046', '%': '0046 0516 3041'}


def text(*a, **k):
    """Raised lettering whose crossing strokes are fused, so no stroke casts a shadow inside another."""
    import manifold3d as mf
    n = len(S.parts)
    new = {c: v for c, v in _MORE.items() if c not in GLYPH}
    GLYPH.update(new)
    lettering(*a, **k)
    [GLYPH.pop(c) for c in new]
    P = S.parts[n:]
    if not P:
        return None
    del S.parts[n:]
    c = np.mean([p.V.mean(0) for p in P], axis=0)
    z = 1/max(np.ptp(np.vstack([p.V for p in P]), axis=0).max(), 1e-9)
    M = []
    for p in P:
        V, inv = np.unique(np.round((p.V-c)*z, 7), axis=0, return_inverse=True)
        M.append(mf.Manifold(mf.Mesh64(V, inv.reshape(-1)[p.F].astype(np.uint64))))
    g = mf.Manifold.batch_boolean(M, mf.OpType.Add).to_mesh64()
    keep, S.stack = S.stack, [np.eye(4)]
    try:
        return emit(np.asarray(g.vert_properties)[:, :3]/z+c, np.asarray(g.tri_verts).astype(int), P[0].mat, soft=30)
    finally:
        S.stack = keep


# ---- growing things --------------------------------------------------------------------------------
def strew(proto, items, m='leaf', soft=60, at_=(0, 0, 0)):
    """Many copies of one small shape in a single mesh: items are (point, 3x3 axes or None, scale, colour)."""
    V0, F0 = proto
    V0, F0 = np.asarray(V0, float), np.asarray(F0, int)
    V, F, C = [], [], []
    for i, (p, A, s, c) in enumerate(items):
        v = V0*s
        V.append((v if A is None else v @ np.asarray(A).T)+p)
        F.append(F0+i*len(V0))
        C.append(np.tile(lin(c) if isinstance(c, str) else c, (len(V0), 1)))
    return emit(np.vstack(V), np.vstack(F), m, at_, soft=soft, tint=np.vstack(C))


def facing(n, spin=0.):
    """Axes whose +Z points along n, turned by spin radians."""
    n = unit(n)
    a = unit(np.cross([0, 0, 1.] if abs(n[2]) < .95 else [0, 1., 0], n))
    b = np.cross(n, a)
    c, s = math.cos(spin), math.sin(spin)
    return np.c_[a*c+b*s, b*c-a*s, n]


def bud_(n=4, r=.5, h=1.):
    """Small pointed floret standing on z = 0."""
    return [(r*math.cos(i*TAU/n), r*math.sin(i*TAU/n), 0) for i in range(n)]+[(0, 0, h)], [(i, (i+1) % n, n) for i in range(n)]


def star_flower(n=5, r=1., w=.42, lift=.25):
    """Flat blossom of n petals, two triangles each, round a raised eye."""
    V, F = [(0, 0, .1)], []
    for i in range(n):
        a = i*TAU/n
        c, s = math.cos(a), math.sin(a)
        k = len(V)
        V += [(r*.55*c-w*r*s, r*.55*s+w*r*c, lift*.45), (r*c, r*s, lift), (r*.55*c+w*r*s, r*.55*s-w*r*c, lift*.45)]
        F += [(0, k+2, k+1), (0, k+1, k)]
    return V, F


def whorl(n, L, w, tilt, r=0., z=0., start=0., m='leaf', jit=4, **k):
    """Ring of petal()s leaning up by tilt degrees."""
    for i in range(n):
        a = start+i*360/n+rand(-jit, jit)
        with at(rot=(0, 0, a)):
            petal(L*rand(.94, 1.05), w*rand(.94, 1.05), m, (r, 0, z), (rand(-jit, jit), -tilt+rand(-jit, jit), 0), phase=rand(0, 6), **k)


def fir(x, y, z, h, tint=('#1f4528', '#5c8f4a'), snow=0., spread=.26, tiers=10):
    """Conifer of drooping cut-out sprays round a tapered trunk."""
    tube([(x, y, z), (x+rand(-.01, .01)*h, y, z+h*.5), (x, y, z+h*.93)], [h*.028, h*.018, h*.003], 'wood#5a4432', 7, 2)
    C, U, N, L, T, G = [], [], [], [], [], []
    a_, b_ = lin(tint[0]), lin(tint[1])
    for t in range(tiers):
        f = t/(tiers-1)
        n = round(12-6*f)
        for i in range(n):
            a = TAU*(i+.5*(t % 2)+rand(-.12, .12))/n
            d = np.array([math.cos(a), math.sin(a), 0])
            l = h*spread*(1.16-.8*f)*rand(.85, 1.12)
            C.append([x, y, z+h*(.13+.76*f+rand(-.015, .015))])
            U.append(d+[0, 0, -.5+.35*f+(.9*f if f > .85 else 0)])
            N.append([0, 0, 1.]+d*.6)
            L.append(l)
            k = min(1, .25+.5*f+rand(-.12, .3))
            c = a_+(b_-a_)*k
            T.append(c+(lin('#eef4fa')-c)*(snow*rand(.55, 1) if snow else 0))
            G.append(unit(d*.75+[0, 0, .55]))
    C.append([x, y, z+h*.84]); U.append([0, 0, 1.]); N.append([0, -1., 0]); L.append(h*.17); T.append(b_ if not snow else lin('#eef4fa')); G.append(np.array([0, -.5, .8]))
    L = np.array(L)
    cards(C, U, N, L, L*.85, 'needles#ffffff', np.array(T), .3, smooth=np.array(G))


def hexdist(X, Y):
    """0 at the centre of a hexagon with corners at 1 on the X axis, 1 at its rim."""
    X, Y = np.abs(X), np.abs(Y)
    return np.maximum(Y, Y*.5+X*.8660254)/.8660254


def hexbase(h=.2, strata=(('#5a4632', .3), ('#6f5539', .38), ('#7f6243', .32)), stones=('#8d877b', '#756f64'), m='stone', R=1.):
    """Cut block of ground under a tile: strata with stones showing in the cut. Nothing reaches past the hexagon."""
    z = 0.
    rings, C = [], []
    n = 8
    P = np.vstack([circ(R, 6)[i]+(circ(R, 6)[(i+1) % 6]-circ(R, 6)[i])*j/n for i in range(6) for j in range(n)])
    k = len(P)
    V, F = [], []
    lv = [(0., strata[0][0], 0)]
    for i, (c, t) in enumerate(strata):
        lv += [(z+.004 if i else 0., c, i), (z+h*t, c, i)]
        z += h*t
    for z_, c, i in lv[1:]:
        w = .01*np.array([math.sin(j*1.7+i*2) for j in range(k)])*(0 < z_ < h-.001)
        V += [np.c_[P*(.988+.006*(i % 2) if z_ < h-.001 else .996), z_+w]]
        C += [np.array([lin(c)*rand(.85, 1.05) for _ in range(k)])]
    for r in range(len(V)-1):
        F += [f for j in range(k) for f in ((r*k+j, r*k+(j+1) % k, (r+1)*k+(j+1) % k), (r*k+j, (r+1)*k+(j+1) % k, (r+1)*k+j))]
    b = len(V)*k
    F += [(b, (j+1) % k, j) for j in range(k)]
    emit(np.vstack([*V, [[0, 0, 0]]]), F, m, soft=40, tint=np.vstack([*C, [lin(strata[0][0])]]))
    if stones:
        a = circ(R, 6)
        for i in range(6):
            p, q = a[i], a[(i+1) % 6]
            o = unit(p+q)
            for _ in range(4):
                t = rand(.1, .9)
                s = rand(.03, .075)
                c = p+(q-p)*t-o*(s*.32+.004)
                rock(s*rand(1.1, 1.6), s*.6, s*.8, (c[0], c[1], rand(.03, h*.62)), m+pick(*stones), (0, 0, math.degrees(math.atan2(o[1], o[0]))+90), sub=1)
    return h


def ground(fn, n=26, z=.2, m='moss', edge=.12, soft=65, skirt=.03, R=1.):
    """Relief for a tile: fn(X, Y) gives height above the rim and colour; heights fade to nothing at the rim so tiles meet."""
    def f(X, Y):
        h, c = fn(X, Y)
        e = np.clip((1-hexdist(X, Y))/edge, 0, 1)
        return z+h*e*e*(3-2*e), c
    return terrain(f, R, n, m=m, hexa=True, skirt=skirt, soft=soft)


def lawn(X, Y, freq=2.2, a='#4f7f2e', b='#86b04a', c='#a8a558', seed=3):
    P = np.c_[X, Y, X*0]
    k = .5+.5*smooth(P, freq, seed)
    q = np.clip(smooth(P, freq*2.4, seed+4)*1.6-.55, 0, 1)
    return mix(a, b, k)*(1-q[:, None])+lin(c)*q[:, None]


def inhex_(k=.86, clear=()):
    """Random point inside the tile, outside the circles (x, y, r) in clear."""
    while True:
        x, y = rand(-1, 1), rand(-.87, .87)
        if hexdist(x, y) < k and all((x-a)**2+(y-b)**2 > r*r for a, b, r in clear):
            return x, y


def minispire(w, h, at_=(0, 0, 0), m='slate', q=.055):
    """spire() for a tile, with its boards and tiles brought down to size."""
    with at(*at_, s=q):
        spire(w/q, h/q, m=m, tw=w/q/6, th=h/q/6, t=.08, hips='gloss#2a3038')


def cottage(w, d, h, at_, rot=0., roof='clay#8a4a36', wall='plaster#e6dcc4', smoke=True, cols=8, rows=4):
    """Small house for a tile: framed walls, tiled roof, lit windows, door and chimney."""
    with at(*at_, rot=(0, 0, rot)):
        box(w*1.05, d*1.06, h*.12, (0, 0, -h*.04), 'stone#8f8878', b=0); box(w, d, h, m=wall, b=0)
        t = h*.09
        for a in sides():
            for b in sides():
                box(t, t, h, (a*w/2, b*d/2, 0), 'walnut', b=0)
            box(w, t*.6, t*.8, (0, a*(d/2), h*.48), 'walnut', b=0); box(t*.6, d, t*.8, (a*w/2, 0, h*.5), 'walnut', b=0); box(w+t*.6, t*.7, t, (0, a*d/2, h*.92), 'walnut', b=0); box(t*.7, d+t*.6, t, (a*w/2, 0, h*.925), 'walnut', b=0)
        r = d*.52
        gable2(w, d, r, (0, 0, h), roof, wall, w*.09, w*.025, tw=w*1.18/cols, th=math.hypot(d/2, r)*1.15/rows)
        box(w*.17, t*.8, h*.66, (0, -d/2, .0), 'wood#6a4326', b=0); box(w*.23, t*.5, h*.72, (0, -d/2, 0), 'walnut', b=0)
        for s in sides():
            box(w*.15, t*.9, h*.3, (s*w*.3, -d/2, h*.36), 'glow#ffcf7a*.8', b=0); box(w*.2, t*.6, h*.4, (s*w*.3, -d/2, h*.31), 'walnut', b=0); box(w*.02, t*1.1, h*.28, (s*w*.3, -d/2, h*.37), 'walnut', b=0)
        if smoke:
            box(w*.13, w*.13, r*1.0, (w*.26, d*.12, h+r*.35), 'stone#8f8878', b=0); box(w*.17, w*.17, r*.09, (w*.26, d*.12, h+r*1.35), 'stone#6f695d', b=0)


# ---- machines --------------------------------------------------------------------------------------
def tyre(r, w, at_=(0, 0, 0), rim='steel', hub=.55, side=1, tread='block', dish=.1, nuts=8, m='rubber#1b1b1d', n=None, cap=None, holes=0, beads='darksteel'):
    """Machine wheel turning about X with moulded tread, bead, dished rim and wheel nuts."""
    x, y, z = at_
    R = r*hub
    d = r*{'block': .035, 'lug': .075, 'road': .018}[tread]
    q = r-d
    with at(x, y, z):
        # the inner face is hardly seen, so it gets a plain profile
        face = [(q, w*.3), (q*.985, w*.43), (q*.93, w*.49), (q*.86, w*.5), (q*.82, w*.52), (R*1.12, w*.45), (R*1.06, w*.46), (R*.98, w*.4)]
        back = [(R*.98, -w*.4), (q*.86, -w*.5), (q*.985, -w*.43), (q, -w*.3)]
        lathe(back+face if side > 0 else [(p, -t) for p, t in (back+face)[::-1]], m=m, seg=24, axis='x', soft=35, sm=1)
        out = []
        if tread == 'lug':
            n = n or 18
            for i in range(n):
                for s in sides():
                    a = TAU*(i+.5*(s > 0))/n
                    e, t = np.array([0, math.cos(a), math.sin(a)]), np.array([0, -math.sin(a), math.cos(a)])
                    ax = unit(np.array([s, 0, 0])*1.0-t*.75)
                    A = np.c_[ax, np.cross(e, ax), e]
                    out.append((np.array([s*w*.25, 0, 0])-t*w*.0+e*(q+d*.35), A, (w*.6, r*.075, d*1.5), 1))
                    out.append((np.array([s*w*.485, 0, 0])-t*w*.19+e*(q*.965), A, (w*.09, r*.075, r*.09), 1))
        else:
            n = n or (30 if tread == 'block' else 44)
            for i in range(n):
                for j, (xx, ww) in enumerate(((-.38, .19), (-.13, .2), (.13, .2), (.38, .19))):
                    a = TAU*(i+.5*(j % 2))/n
                    e, t = np.array([0, math.cos(a), math.sin(a)]), np.array([0, -math.sin(a), math.cos(a)])
                    c, s = math.cos(.25), math.sin(.25)*(1 if j < 2 else -1)
                    ux = np.array([c, 0, 0])+t*s
                    A = np.c_[ux, np.cross(e, ux), e]
                    out.append((np.array([xx*w, 0, 0])+e*(q*(1 if j in (1, 2) else .985)+d*.35), A, (w*ww, TAU*r/n*.68, d*1.4), 1))
        slabs(out, m, soft=20, bev=d*.25 if tread == 'lug' else 0)
        o = side
        face = [(R*.94, w*.3), (R*1.02, w*.4), (R*1.06, w*.43), (R*1.02, w*.45), (R*.9, w*.36), (R*.87, 0)]
        back = [(R*.87, 0), (R*.9, -w*.4), (R*1.0, -w*.4), (R*.94, -w*.3)]
        lathe(back+face if side > 0 else [(p, -t) for p, t in (back+face)[::-1]], m=rim, seg=20, axis='x', soft=35, sm=1)
        with at(rot=(0, 0, 0 if o > 0 else 180)):
            lathe([(R*.9, -w*.05), (R*.9, w*(.1+dish)), (R*.8, w*(.13+dish)), (R*.68, w*(.06+dish*.3)), (R*.5, w*.06), (R*.44, w*.12), (0, w*.12)], m=rim, seg=20, axis='x', soft=30, sm=1)
            for i in ring(holes, R*.66, axis='x'):
                cyl(R*.1, w*.06, (w*(.075+dish*.3), 0, 0), 'trim', axis='x', seg=14)
            cyl(R*.27, w*.24, (w*.17, 0, 0), cap or beads, axis='x', seg=20, b=w*.03)
            cyl(R*.17, w*.1, (w*.3, 0, 0), cap or beads, axis='x', seg=16, b=w*.02)
            for i in ring(nuts, R*.41, axis='x'):
                cyl(R*.05, w*.12, (w*.15, 0, 0), beads, axis='x', seg=6, b=0)
            rod((w*.15, R*.78, 0), (w*.26, R*.82, 0), R*.022, 'rubber', seg=6)


def crawler(L, w, h, at_=(0, 0, 0), m='darksteel', side=1, shoes=38, frame='gunmetal', rollers=6, front=1.):
    """Crawler track along Y: grouser shoes, chain, sprocket, idler, rollers and side frame."""
    x, y, z = at_
    r = h*.44
    a, b = -L/2+r, L/2-r
    with at(x, y, z+h/2):
        P = np.vstack([np.c_[np.linspace(a, b, 24), np.full(24, -r)], np.c_[b+r*np.cos(np.linspace(-math.pi/2, math.pi/2, 16)), r*np.sin(np.linspace(-math.pi/2, math.pi/2, 16))][1:],
                       np.c_[np.linspace(b, a, 24), r-.035*h*np.sin(np.linspace(0, math.pi, 24))][1:], np.c_[a-r*np.cos(np.linspace(math.pi/2, -math.pi/2, 16)), r*np.sin(np.linspace(math.pi/2, -math.pi/2, 16))][1:]])
        l = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
        p = l[-1]/shoes
        out, link = [], []
        for i in range(shoes):
            c, c2 = (np.array([np.interp((t % l[-1]), l, P[:, j]) for j in (0, 1)]) for t in (p*i, p*i+p*.5))
            d = unit(c2-c)
            t, n = np.array([0, d[0], d[1]]), np.array([0, d[1], -d[0]])
            A = np.c_[[1, 0, 0], np.cross(n, [1, 0, 0]), n]
            q = np.array([0, *c])
            out.append((q+n*h*.03, A, (w, p*.93, h*.035), rand(.75, 1)))
            out.append((q+n*h*.062+t*p*.3, A, (w*.98, p*.13, h*.05), rand(.75, 1)))
            for s in sides():
                link.append((q-n*h*.03+[s*w*.17, 0, 0], A, (w*.09, p*1.02, h*.085), .8))
        slabs(out, m, soft=20)
        slabs(link, 'gunmetal', soft=20)
        for e, k in ((a, 1), (b, 0)):
            if k:
                cyl(r*.8, w*.24, (0, e, 0), frame, axis='x', seg=28)
                cyl(r*.86, w*.08, (0, e, 0), 'darksteel', axis='x', seg=28)
            else:
                extr(gear(15, r*.93, r*.13), w*.14, (0, e, 0), 'darksteel', 'yz')
                cyl(r*.62, w*.5, (0, e, 0), frame, axis='x', seg=26)
            cyl(r*.34, w*.86, (0, e, 0), frame, axis='x', seg=20)
            with at(0, e, 0):
                for i in ring(8, r*.24, axis='x'):
                    cyl(r*.045, w*.92, m='darksteel', axis='x', seg=6, b=0)
        box(w*.44, (b-a)*.9, h*.3, (0, (a+b)/2, -h*.2), frame, b=.02)
        box(w*.62, (b-a)*.55, h*.07, (0, (a+b)/2, h*.1), frame, b=.01)
        for i in range(rollers):
            yy = a+(b-a)*(i+.7)/(rollers+.4)
            cyl(h*.13, w*.5, (0, yy, -r+h*.13), 'darksteel', axis='x', seg=18)
            cyl(h*.07, w*.62, (0, yy, -r+h*.13), frame, axis='x', seg=12)
        for f in (.33, .67):
            cyl(h*.075, w*.42, (0, a+(b-a)*f, r-h*.11), 'darksteel', axis='x', seg=14)


def seat(at_=(0, 0, 0), w=.5, m='rubber#26272a', rot=(0, 0, 0), h=.62):
    with at(*at_, rot=rot):
        box(w*.5, w*.6, .1, (0, 0, -.1), 'gunmetal')
        box(w, w*.98, .11, (0, 0, 0), m, b=.035)
        for i in (-1, 1):
            box(w*.17, w*.9, .05, (i*w*.42, 0, .075), m, b=.022)
        with at(0, w*.44, .06, (-10, 0, 0)):
            box(w*.96, .1, h, (0, 0, 0), m, b=.04)
            for i in (-1, 1):
                box(w*.15, .06, h*.8, (i*w*.41, -.055, .06), m, b=.022)
            box(w*.55, .09, .15, (0, 0, h+.02), m, b=.035)


def steering(at_, r=.19, tilt=-55, col=None, m='trim', spokes=3):
    x, y, z = at_
    with at(x, y, z, (tilt, 0, 0)):
        torus(r, r*.085, m=m, seg=16, seg2=6)
        cyl(r*.24, .03, (0, 0, -.02), m, seg=18)
        for i in ring(spokes, 0, 90):
            box(r*.95, r*.14, .012, (r*.5, 0, -.012), 'gunmetal')
        if col:
            rod((0, 0, -col), (0, 0, 0), r*.11, m, seg=12)


def lamp(at_, r=.09, n=(0, -1, 0), m='trim', lit='glow#fff2d0', guard=False, square=False):
    """Headlamp with a housing, bezel and lens facing n."""
    n = unit(n)
    a, b = math.degrees(math.acos(np.clip(n[2], -1, 1))), math.degrees(math.atan2(n[1], n[0]))
    with at(*at_, rot=(0, 0, b)):
        with at(rot=(0, a, 0)):
            if square:
                with at(rot=(0, 0, 90)):
                    box(r*2.4, r*1.7, r*.7, (0, 0, -r*.55), m, b=r*.14)
                    box(r*2.05, r*1.35, r*.1, (0, 0, r*.1), lit, b=r*.05)
                    for i in range(3):
                        box(r*.03, r*1.36, r*.04, ((i-1)*r*.6, 0, r*.19), 'silver', b=0)
            else:
                lathe([(0, -r*.95), (r*.5, -r*.9), (r*.98, -r*.25), (r*1.08, r*.05), (r*1.08, r*.16), (r*.93, r*.18), (r*.9, r*.05), (0, r*.05)], m=m, seg=28, soft=35)
                lathe([(r*.91, r*.07), (r*.6, r*.17), (0, r*.22)], m=lit, seg=24)
                if guard:
                    for i in range(3):
                        rod((-r, (i-1)*r*.5, r*.27), (r, (i-1)*r*.5, r*.27), r*.045, m, seg=6)


def beacon(at_, r=.07, col='glow#ff9a1a*1.2'):
    x, y, z = at_
    with at(x, y, z):
        cyl(r*1.15, r*.45, m='trim', seg=20)
        lathe([(r, r*.45), (r, r*1.7), (r*.8, r*2.05), (0, r*2.15)], m=col, seg=20, sm=2)
        for i in range(3):
            torus(r*1.0, r*.035, (0, 0, r*(.75+.35*i)), 'gloss#c8701a', seg=20, seg2=4)


def mirror(a, b, w=.18, h=.34, m='trim'):
    a, b = np.asarray(a, float), np.asarray(b, float)
    tube([tuple(a), tuple((a+b)/2+[0, -.02, .05]), tuple(b)], .014, m, 7)
    box(w, .06, h, (b[0], b[1], b[2]-h/2), m, b=.022)
    box(w*.84, .006, h*.88, (b[0], b[1]+.031, b[2]-h*.44), 'chrome', b=0)


def ram(a, b, r, split=.55, m='gunmetal', rodm='chrome'):
    """Hydraulic cylinder from a to b with gland, clevises and a hose."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = b-a
    c = a+d*split
    rod(tuple(a), tuple(c), r, m, seg=18)
    rod(tuple(c-unit(d)*r*.5), tuple(c+unit(d)*r*.35), r*1.16, 'darksteel', seg=18)
    rod(tuple(c), tuple(b), r*.55, rodm, seg=16)
    for p in (a, b):
        cyl(r*.95, r*2.1, tuple(p), 'darksteel', axis='x', seg=16)
        cyl(r*.45, r*2.6, tuple(p), 'steel', axis='x', seg=12)
    s = np.array([r*1.15, 0, 0])
    tube([tuple(a+d*.08+s), tuple(a+d*.2+s*1.25), tuple(c-d*.06+s)], r*.17, 'rubber', 6, 4)


def cab(w, d, h, at_=(0, 0, 0), m='paint#e8a820', roof=None, sill=.36, post=.075, glass='glass#9fc0c8', rake=.06, inside=True, door=1, black='trim', lights=True, wiper=True, wheelm=True):
    """Operator cab facing -Y with real window openings, seat, controls, handles, wiper and work lights."""
    x, y, z = at_
    hs = h*sill
    with at(x, y, z):
        box(w, d, .06, (0, 0, 0), m, b=.015)
        t = .05
        for s in sides():
            box(t, d, hs, (s*(w/2-t/2), 0, 0), m, b=.012)
            box(w-2*t, t, hs, (0, s*(d/2-t/2), 0), m, b=.012)
        F = lambda s: (np.array([s*(w/2-post/2), -d/2+post/2, hs-.02]), np.array([s*(w/2-post/2-.03), -d/2+post/2+rake, h-.05]))  # noqa: E731
        B = lambda s: (np.array([s*(w/2-post/2), d/2-post/2, hs-.02]), np.array([s*(w/2-post/2-.03), d/2-post/2-.02, h-.05]))  # noqa: E731
        for s in sides():
            for f in (F, B):
                beam(*map(tuple, f(s)), post, post, m, (0, 1, 0))
            a, b = [(p+q)/2 for p, q in zip(F(s), B(s))]
            beam(tuple(a), tuple(b), post*.7, post*.8, black, (0, 1, 0))
            f0, f1, b0, b1 = F(s)[0], F(s)[1], B(s)[0], B(s)[1]
            for p0, p1, q0, q1 in ((f0, f1, a, b), (a, b, b0, b1)):
                hull([p+[e, 0, 0] for p in (p0, p1, q0, q1) for e in (-.006, .006)], glass)
                for i, j in ((p0+[0, 0, .035], q0+[0, 0, .035]), (p1-[0, 0, .03], q1-[0, 0, .03])):
                    beam(tuple(i), tuple(j), .02, .03, black)
        for f, e in ((F, -1), (B, 1)):
            p0, p1, q0, q1 = *f(-1), *f(1)
            hull([p+[0, i, 0] for p in (p0, p1, q0, q1) for i in (-.006, .006)], glass)
            for i, j in ((p0+[0, 0, .035], q0+[0, 0, .035]), (p1-[0, 0, .03], q1-[0, 0, .03])):
                beam(tuple(i), tuple(j), .03, .04, black)
        box(w*1.04, d*1.04, .05, (0, .01, h-.07), black, b=.02)
        box(w*1.08, d*1.1, .09, (0, 0, h-.03), roof or m, b=.035)
        box(w*.7, d*.6, .035, (0, .02, h+.05), roof or m, b=.015)
        for s in sides():
            for q in ((-d/2+.07, hs*.5), (d/2-.07, hs*.5)):
                pass
            xx = s*(w/2+.004)
            for zz in (hs*.12, hs*.95):
                box(.008, d*.5, .012, (xx, -d*.22, zz), black, b=0)
            for yy in (-d*.47, .03*d):
                box(.008, .012, hs*.84, (xx, yy, hs*.12), black, b=0)
            box(.03, .13, .03, (s*(w/2+.018), -.03*d, hs*.78), black, b=.008)
            tube([(s*(w/2+.0), -d*.46, hs*.7), (s*(w/2+.06), -d*.49, hs*.75), (s*(w/2+.06), -d*.47, h*.72), (s*(w/2-.03), -d*.44, h*.74)], .013, black, 7, 3)
            if lights:
                lamp((s*w*.34, -d*.57, h+.0), .05, (0, -1, -.15), black, square=True)
        if wiper:
            tube([(w*.05, -d/2-.012, hs+.02), (-w*.12, -d/2+rake*.4-.02, hs+(h-hs)*.42)], .008, black, 6, 0)
            beam((-w*.1, -d/2-.018, hs+.09), (-w*.17, -d/2+rake*.8-.018, h*.86), .012, .02, 'rubber', (0, 1, 0))
        if inside:
            seat((0, d*.16, h*.2), min(.5, w*.45), h=h*.32)
            box(w*.55, .16, hs*.95, (0, -d/2+.15, .04), black, b=.03)
            if wheelm:
                steering((0, -d*.22, hs+.12), min(.19, w*.17), -52, .3)
            for s in sides():
                box(w*.12, d*.34, h*.2, (s*w*.31, d*.02, .06), black, b=.02)
                rod((s*w*.31, -d*.08, h*.24), (s*w*.3, -d*.13, h*.36), .011, 'gunmetal')
                ball(.024, (s*w*.3, -d*.13, h*.37), 'rubber', seg=10, rows=7)


def grille(w, h, at_=(0, 0, 0), rot=(0, 0, 0), n=7, m='trim', frame=None, t=.03, upright=False):
    """Recessed louvred panel facing -Y, its foot at at_."""
    with at(*at_, rot=rot):
        f = min(w, h)*.07
        box(w-f, t*.4, h-f, (0, t*.2, f/2), 'trim', b=0)
        for s in sides():
            box(f, t, h, (s*(w/2-f/2), 0, 0), frame or m, b=t*.2)
        for z in (0, h-f):
            box(w-2*f+.002, t*.96, f, (0, 0, z), frame or m, b=t*.2)
        for i in range(n):
            if upright:
                box((w-2*f)/n*.45, t*.5, h-2*f, (-w/2+f+(w-2*f)*(i+.5)/n, -.0, f), m, b=t*.1)
            else:
                box(w-2*f, t*.16, (h-2*f)/n*.8, (0, 0, f+(h-2*f)*(i+.1)/n), m, (-32, 0, 0), b=0)


def rails(pts, r=.02, m='paint#e8a81c', posts=True, h=1., mid=True):
    """Handrail through floor points with posts and a middle bar."""
    P = [np.asarray(p, float) for p in pts]
    tube([tuple(p+[0, 0, h]) for p in P], r, m, 8, 0)
    if mid:
        tube([tuple(p+[0, 0, h*.52]) for p in P], r*.8, m, 7, 0)
    for p in P if posts else ():
        rod(tuple(p), tuple(p+[0, 0, h]), r, m, seg=8)
        cyl(r*2, .012, tuple(p), m, seg=10)


def ladder(a, b, w=.4, n=6, m='steel', r=.018, across=(1, 0, 0)):
    a, b, u = np.asarray(a, float), np.asarray(b, float), unit(across)
    for s in sides():
        rod(tuple(a+u*s*w/2), tuple(b+u*s*w/2), r, m, seg=9)
    for i in range(n):
        p = a+(b-a)*(i+.5)/n
        rod(tuple(p-u*w/2), tuple(p+u*w/2), r*.85, m, seg=8)


# ---- plants ------------------------------------------------------------------------------------------
def petal(L, w, m='leaf', at_=(0, 0, 0), rot=(0, 0, 0), cup=.3, curl=.2, shape=.6, tip=.0, ruffle=0., nu=7, nv=6, c0='#a01020', c1='#d83040', edge=None, vein=0., base=.12, t=0., phase=0.):
    """Curved petal along +X with a colour ramp from its foot to its rim."""
    V, F, C = [], [], []
    a, b = lin(c0), lin(c1)
    e = lin(edge) if edge else b
    for i in range(nu+1):
        u = 1-(1-i/nu)**1.55
        k = (u/shape if u < shape else (1-u)/(1-shape))
        half = w/2*max(base*(1-u), math.sin(min(max(k, 0), 1)*math.pi/2)**(.75 if u < shape else .54))
        for j in range(nv+1):
            v = 2*j/nv-1
            n = tip*L*max(0, u-.75)*(1-abs(v)*2)*2
            z = cup*w*(v*v)*(.35+.65*math.sin(math.pi*min(1, u*1.05)))+curl*L*u*u+ruffle*w*u*u*math.sin(v*7+phase)*abs(v)-vein*w*.02*math.cos(v*math.pi*4)
            V.append((L*u*(1-.18*abs(curl)*u)+n, v*half, z))
            q = u**.8
            col = a+(b-a)*q
            col = col+(e-col)*max(0, max(abs(v), u)**5)
            C.append(col*(1-.12*vein*(j % 2)))
    w_ = nv+1
    F = [f for i in range(nu) for j in range(nv) for f in ((i*w_+j, (i+1)*w_+j, (i+1)*w_+j+1), (i*w_+j, (i+1)*w_+j+1, i*w_+j+1))]
    return emit(V, F, m, at_, rot, soft=80, tint=np.array(C))


def blade_leaf(L, w, at_=(0, 0, 0), rot=(0, 0, 0), c0='#2f6a2a', c1='#6fae45', droop=.4, fold=.25, shape=.4, serr=0., nu=9, wave=0., m='leaf', veins=5):
    """Leaf along +X with a pale midrib, side veins pressed into it and an optional toothed edge."""
    V, C = [], []
    a, b, r = lin(c0), lin(c1), lin('#b8cf8a')
    X = (-1, -.52, -.06, 0, .06, .52, 1)
    for i in range(nu+1):
        u = i/nu
        k = (u/shape if u < shape else (1-u)/(1-shape))
        half = w/2*math.sin(min(k, 1)*math.pi/2)**.85+.0008*w
        if serr and 0 < i < nu:
            half *= 1+serr*(1 if i % 2 else -1)
        for j, v in enumerate(X):
            y = v*half
            z = abs(y)*fold-droop*L*u*u+wave*w*math.sin(u*9+v*2)*abs(v)-(.03*w if v == 0 else 0)*(1-u)
            V.append((L*u*(1-.2*droop*u), y, z))
            g = b if abs(v) > .9 else a+(b-a)*(.35+.3*u)
            g = g*(1-.12*((i*veins//nu) % 2)*(abs(v) > .3))
            C.append(r*(1-.3*u) if v == 0 else g)
    n = len(X)
    F = [f for i in range(nu) for j in range(n-1) for f in ((i*n+j, (i+1)*n+j, (i+1)*n+j+1), (i*n+j, (i+1)*n+j+1, i*n+j+1))]
    return emit(V, F, m, at_, rot, soft=60, tint=np.array(C))


def stalk(pts, r, c0='#4a7a30', c1='#7aa84a', seg=8, sm=5, m='leaf'):
    p = tube(pts, r, m, seg, sm)
    z = p.local[:, 2]
    k = ((z-z.min())/max(np.ptp(z), 1e-9))[:, None]
    p.tint, p.mat = lin(c0)*(1-k)+lin(c1)*k, m+'#ffffff'
    return p


def grass(n, R, h, w=.012, at_=(0, 0, 0), tint=('#3f6a26', '#a8c860'), inside=None, clump=5, lean=.45, dry=.08):
    """Lawn of bent blades scattered over a disc or wherever inside(x, y) holds."""
    V, F, C = [], [], []
    a_, b_, dr = lin(tint[0]), lin(tint[1]), lin('#c8b86a')
    made = 0
    while made < n:
        r, a = R*math.sqrt(rand()), rand(0, TAU)
        cx, cy = r*math.cos(a), r*math.sin(a)
        if inside and not inside(cx, cy):
            continue
        for _ in range(clump):
            made += 1
            a = rand(0, TAU)
            d, s = np.array([math.cos(a), math.sin(a), 0]), np.array([-math.sin(a), math.cos(a), 0])
            o = np.array([cx, cy, 0])+d*rand(0, h*.18)
            H, l = h*rand(.5, 1.1), lean*rand(.3, 1.3)
            tip = b_ if rand() > dry else dr
            k = len(V)
            for j, t in enumerate((0, .55, 1)):
                c = o+d*H*l*t*t+[0, 0, H*t*(1-.3*l*t)]
                ww = w*(1, .8, 0)[j]/2
                V += [c-s*ww, c+s*ww] if j < 2 else [c]
                C += [a_+(tip-a_)*t]*(2 if j < 2 else 1)
            F += [(k, k+1, k+3), (k, k+3, k+2), (k+2, k+3, k+4)]
    return emit(V, F, m='leaf', at_=at_, soft=60, tint=np.array(C))


def loft(rings, m='paint', *a, tint=None, **k):
    """loft whose colours may leave out the two cap centres."""
    if isinstance(tint, np.ndarray) and tint.ndim == 2 and k.get('caps', True) and k.get('closed', True) and len(tint) == len(rings)*len(rings[0]):
        n = len(rings[0])
        tint = np.vstack([tint, tint[:n].mean(0), tint[-n:].mean(0)])
    return forge.loft(rings, m, *a, tint=tint, **k)


def bed(R, h, tint, m='stone', amp=.0035, freq=45, seed=3, clods=120, size=.012):
    """A patch of earth or turf with a ragged rolled rim, crumbs of soil lying on it and spilling over the edge.

    tint is a pair of colours or a function of X, Y.
    """
    nr, na = 13, 72
    a = np.arange(na)*TAU/na
    q = np.c_[np.cos(a), np.sin(a), a*0]
    rim = R*(.95+.07*smooth(q*2.1, 1, seed)+.045*smooth(q*6, 1, seed+1)+.02*smooth(q*15, 1, seed+2))
    k = np.r_[0, np.linspace(.12, .86, nr-5), .92, .96, .985, 1.]
    X = np.vstack([rim*t*np.cos(a) for t in k[1:]]).ravel()
    Y = np.vstack([rim*t*np.sin(a) for t in k[1:]]).ravel()
    t = np.repeat(k[1:], na)
    n = smooth(np.c_[X, Y, X*0], freq, seed)
    z = (h*(1-.55*t*t)+amp*n)*np.sqrt(np.clip(1-t**9, 0, 1))-.0008*(t > .99)
    col = tint(X, Y) if callable(tint) else mix(*tint, .5+.5*smooth(np.c_[X, Y, X*0], freq*.8, seed+4))
    col = np.asarray(col)*(1-.35*(t > .95))[:, None]
    V = np.vstack([[0, 0, h], np.c_[X, Y, z]])
    F = [(0, 1+i, 1+(i+1) % na) for i in range(na)]
    for j in range(len(k)-2):
        for i in range(na):
            u, v = 1+j*na+i, 1+j*na+(i+1) % na
            F += [(u, u+na, v+na), (u, v+na, v)]
    emit(V, F, m, soft=70, tint=np.vstack([col[:1], col]))
    if clods:
        it = []
        for i in range(clods):
            g = rand(0, TAU)
            e = float(np.interp(g, np.r_[a, TAU], np.r_[rim, rim[0]]))
            f = rand(.93, 1.07) if i % 3 else math.sqrt(rand(0, .9))
            o = size*rand(.35, 1.)**1.5
            zz = h*(1-.55*f*f)*math.sqrt(max(0, 1-f**9))
            it.append(((e*f*math.cos(g), e*f*math.sin(g), zz+o*.18), facing(S.rng.normal(0, 1, 3), rand(0, 3)), (o, o*rand(.7, 1), o*rand(.6, .9)), lin('#4a3422')*rand(.7, 1.5)))
        strew(([(1, 0, .1), (.3, .95, -.1), (-.8, .6, .2), (-.85, -.55, -.1), (.3, -.95, .15), (.1, .1, 1), (-.1, 0, -1)], [f for i in range(5) for f in ((i, (i+1) % 5, 5), ((i+1) % 5, i, 6))]), it, m if m != 'moss' else 'stone', 30)


def terrain(fn, R=1., n=26, at_=(0, 0, 0), m='leaf', hexa=True, skirt=.03, soft=60):
    """Height field fn(X, Y) -> (z, colour) over a hexagon with its corners at R (or a disc), closed at the rim."""
    V, idx = [], {}
    a = np.array([[math.cos(i*TAU/6), math.sin(i*TAU/6)] for i in range(6)])
    P, F = [(0., 0.)], []
    ringi = [[0]]
    for k in range(1, n+1):
        row = []
        for s in range(6):
            p, q = a[s]*k/n, a[(s+1) % 6]*k/n
            for j in range(k):
                row.append(len(P))
                P.append(tuple((p+(q-p)*j/k)*R))
        ringi.append(row)
        prev = ringi[k-1]
        for s in range(6):
            for j in range(k):
                o0, o1 = row[s*k+j], row[(s*k+j+1) % (6*k)]
                i0 = prev[(s*(k-1)+j) % max(1, 6*(k-1))] if k > 1 else 0
                F.append((o0, o1, i0))
                if j < k-1:
                    i1 = prev[(s*(k-1)+j+1) % (6*(k-1))]
                    F.append((o1, i1, i0))
    P = np.array(P)
    if not hexa:
        ang = np.arctan2(P[:, 1], P[:, 0]) % (math.pi/3)-math.pi/6
        P = P*(np.cos(ang)/math.cos(math.pi/6))[:, None]
    z, C = fn(P[:, 0], P[:, 1])
    rim = ringi[-1]
    V = np.c_[P, z]
    low = V[rim]-np.array([0, 0, 1.])*np.maximum(skirt, 0)
    k = len(V)
    m_ = len(rim)
    for i in range(m_):
        j = (i+1) % m_
        F += [(rim[i], k+i, k+j), (rim[i], k+j, rim[j])]
    return emit(np.vstack([V, low]), F, m, at_, soft=soft, tint=np.vstack([C, C[rim]*.8]))


def mix(a, b, t):
    a, b = (lin(c) if isinstance(c, str) else np.asarray(c, float) for c in (a, b))
    t = np.clip(np.asarray(t, float), 0, 1)[..., None]
    return a+(b-a)*t


def thrift(k, budget=30000):
    """Spend fewer triangles on the small round parts of a model that has very many of them."""
    S.lean *= k
    S.budget = budget


def hazard(w, h, at_, rot=(0, 0, 0), n=6, a='paint#e8b41c', t=.006):
    """Black and yellow warning strip facing -Y."""
    with at(*at_, rot=rot):
        box(w, t, h, (0, 0, 0), a, b=0)
        for i in range(n):
            x = -w/2+w*(i+.5)/n
            k = w/n*.26
            extr([(x-k-h*.22, .0), (x+k-h*.22, .0), (x+k+h*.22, h), (x-k+h*.22, h)], t*.6, (0, -t*.6, 0), 'trim', b=0) if x-k-h*.22 > -w/2 and x+k+h*.22 < w/2 else None


def hoses(P, n=2, gap=.05, r=.016):
    for i in range(n):
        tube([(x+(i-(n-1)/2)*gap, y, z) for x, y, z in P], r, 'rubber', 8, 5)


def exhaust(at_, r=.05, h=.6, m='metal#5a5550'):
    x, y, z = at_
    with at(x, y, z):
        cyl(r*1.7, h*.55, m=m, seg=20, b=r*.4)
        tube([(0, 0, h*.5), (0, 0, h*.86), (0, r*1.2, h)], r, m, 14, 5)
        pipe(r*1.12, r*.8, r*.7, (0, r*1.1, h-.012), 'darksteel', 16, (-50, 0, 0))
        for i in range(3):
            pipe(r*1.78, r*1.66, r*.22, (0, 0, h*(.1+.17*i)), 'darksteel', 20)


def soiled(top, mud='#7d6a50', amount=.8, seed=3, tris=6000):
    """Call last: dried mud and road dust over everything below height top, splashed higher in patches.

    Dark materials get a lighter base so that dust can show on them; their own colour then sits in the vertices.
    """
    mud = lin(mud)
    low = min(float(p.V[:, 2].min()) for p in S.parts)
    skip = {'glow', 'screen', 'glass', 'liquid', 'jelly', 'gem', 'chrome', 'spray', 'needles', 'fire', 'furs', 'strands', 'feather', 'barred', 'gloss'}
    near = [p for p in S.parts if spec_kind(p.mat) not in skip and p.uv is None and not isinstance(p.tint, (tuple, list)) and p.V[:, 2].min() < low+top]
    size = float(np.ptp(np.vstack([p.V for p in S.parts]), axis=0).max())
    start = sum(len(p.F) for p in S.parts)
    for p in sorted(near, key=lambda p: -float(np.ptp(p.V, axis=0).max())):   # points for the dust to sit on
        if sum(len(q.F) for q in S.parts)-start > tris:
            break
        if len(p.F) < 400:
            refine(p, size/22)
    dusty = {p.mat for p in near}
    for m in sorted(dusty):   # parts that shared a material keep sharing one
        name, k = plain(m)
        head_, _, hx = forge.ALIAS.get(name, name).partition('*')[0].partition('#')
        own = lin('#'+hx) if hx else lin(forge.KINDS[head_][0])
        kin = [p for p in S.parts if p.mat == m and p.uv is None and not isinstance(p.tint, (tuple, list))]
        want = []
        for p in kin:
            h = (p.V[:, 2]-low)/top
            n = smooth(p.V/top, 2.2, seed)*.6+smooth(p.V/top, 7, seed+1)*.4
            a = np.clip(np.clip((1-h+.55*n)*1.25, 0, 1)**1.4*amount*(.8+.35*n), 0, 1)[:, None]
            c = own*(p.tint if isinstance(p.tint, np.ndarray) else np.ones((len(p.V), 3)))
            want.append(c+(mud*(1+.25*n[:, None])-c)*a)
        base = np.maximum(np.vstack(want).max(0), .02)
        g = np.where(base <= .0031308, base*12.92, 1.055*base**(1/2.4)-.055)
        g = np.ceil(np.clip(g, 0, 1)*15)/15   # few distinct bases, so few materials
        hexa = '#'+''.join(f'{int(round(v*255)):02x}' for v in g)
        for p, c in zip(kin, want):
            p.tint = c/lin(hexa)
            p.mat = head_+(f'~{k:g}' if k != 1 else '')+hexa
