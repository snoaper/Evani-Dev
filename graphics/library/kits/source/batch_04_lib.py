"""Sculpting and hard-surface helpers for batch 4: blended solids with painted colour, posed people, panels and fasteners."""
from families import *  # noqa: F401,F403
from forge import S


def save(k):
    """Call first in a builder with many parts: spends fewer triangles on each."""
    S.lean *= k


# ---- blended solids ----------------------------------------------------------------------------
def rich(k=1.3):
    """Call first in a builder whose detail should not be thinned past k: the model may use the room up to 60,000 triangles."""
    S.lean = min(S.lean, k)


def cone(a, b, ra, rb=None, c=None, k=None, w=1.):
    """Round cone between two points. w under 1 only paints: the shape is left alone within that share."""
    return dict(t='c', a=np.asarray(a, float), b=np.asarray(b, float), r=(ra, ra if rb is None else rb), c=c, k=k, w=w)


def ell(p, r, c=None, k=None, rot=None, w=1.):
    return dict(t='e', a=np.asarray(p, float), r=np.asarray(r, float)*np.ones(3), c=c, k=k, R=None if rot is None else rotm(rot), w=w)


def slab(p, half, r=.01, c=None, k=None, rot=None, w=1.):
    """Box with rounded edges, by centre and half size."""
    return dict(t='b', a=np.asarray(p, float), h=np.asarray(half, float), r=r, c=c, k=k, R=None if rot is None else rotm(rot), w=w)


def paint(q):
    """Turn a primitive into colour only."""
    return dict(q, w=0.)


def _dist(P, q):
    d = P-q['a']
    if q.get('R') is not None:
        d = d @ q['R']
    if q['t'] == 'e':
        s = q['r']
        e, g = np.sqrt((d*d/(s*s)).sum(-1)), np.sqrt((d*d/s**4).sum(-1))
        return e*(e-1)/np.maximum(g, 1e-6)
    if q['t'] == 'b':
        m = np.abs(d)-q['h']+q['r']
        return np.linalg.norm(np.maximum(m, 0), axis=-1)+np.minimum(m.max(-1), 0)-q['r']
    u = q['b']-q['a']
    t = np.clip((d @ u)/max(u @ u, 1e-12), 0, 1)
    return np.linalg.norm(d-t[..., None]*u, axis=-1)-(q['r'][0]+(q['r'][1]-q['r'][0])*t)


def _field(P, prims, k, cuts, disp):
    f = None
    for q in prims:
        if not q['w']:
            continue
        d = _dist(P, q)
        if f is None:
            f = d
            continue
        kk = q['k'] or k
        h = np.maximum(kk-np.abs(f-d), 0)/kk
        f = np.minimum(f, d)-h*h*h*kk/6
    for q in cuts:
        d = -_dist(P, q)
        kk = q['k'] or k
        h = np.maximum(kk-np.abs(f-d), 0)/kk
        f = np.maximum(f, d)+h*h*h*kk/6
    return f-disp(P) if disp else f


def sculpt(prims, k=.02, cell=.01, m='skin', cuts=(), disp=None, tol=None, at_=(0, 0, 0), rot=(0, 0, 0), soft=80, blur=None, base='#ffffff', shade=None):
    """Blend primitives into one closed skin with cells of the given size. disp(P) raises the surface, tol is the
    simplification error, blur the softness of the painted colour and shade(P) a last colour multiplier."""
    from skimage.measure import marching_cubes
    import manifold3d as mf
    grow = S.lean**.35 if S.size else 1.7
    cell, tol = cell*grow, (cell*.07 if tol is None else tol)*S.lean
    lo, hi = np.full(3, 1e9), np.full(3, -1e9)
    for q in prims:
        if q['w']:
            r = np.full(3, max(q['r'])) if q['t'] == 'c' else q['r'] if q['t'] == 'e' else q['h']
            if q.get('R') is not None:
                r = np.full(3, np.linalg.norm(r))
            for c in (q['a'], q.get('b', q['a'])):
                lo, hi = np.minimum(lo, c-r), np.maximum(hi, c+r)
    lo, hi = lo-cell*3-k*.3, hi+cell*3+k*.3
    dims = np.ceil((hi-lo)/cell).astype(int)+1
    if np.prod(dims) > 9e6:
        raise ValueError(f'sculpt grid {dims}')
    f = np.empty(dims)
    y, z = np.meshgrid(*[lo[i]+np.arange(dims[i])*cell for i in (1, 2)], indexing='ij')
    for i in range(dims[0]):
        P = np.stack([np.full_like(y, lo[0]+i*cell), y, z], -1)
        f[i] = _field(P, prims, k, cuts, None)
        if disp:  # relief matters only near the skin
            q = np.abs(f[i]) < cell*8
            if q.any():
                f[i][q] -= disp(P[q])
    V, F, _, _ = marching_cubes(np.pad(f, 1, constant_values=cell), 0, spacing=(cell,)*3)
    V = V-cell+lo
    fn = lambda P: _field(P, prims, k, cuts, disp)

    def settle(V, n):
        e = cell*.25
        for _ in range(n):
            d = fn(V)
            g = np.stack([fn(V+e*np.eye(3)[i])-fn(V-e*np.eye(3)[i]) for i in range(3)], 1)/(2*e)
            V = V-np.clip(d, -cell*.5, cell*.5)[:, None]*g/np.maximum((g*g).sum(1), .3)[:, None]
        return V
    # weld slivers, then drop the triangles flat areas do not need
    q = np.round(V/(cell*.34)).astype(int)
    _, inv = np.unique(q, axis=0, return_inverse=True)
    inv = inv.reshape(-1)
    cnt = np.bincount(inv)
    V = np.stack([np.bincount(inv, V[:, i])/cnt for i in range(3)], 1)
    F = inv[F]
    F = F[(F[:, 0] != F[:, 1]) & (F[:, 1] != F[:, 2]) & (F[:, 0] != F[:, 2])]
    V = settle(V, 2)
    a, b, c = V[F].transpose(1, 0, 2)
    if np.einsum('ij,ij->i', a, np.cross(b, c)).sum() < 0:
        F = F[:, ::-1]
    s = mf.Manifold(mf.Mesh64(V, F.astype(np.uint64)))
    if s.status() == mf.Error.NoError:
        g = s.simplify(tol).to_mesh64()
        V, F = np.asarray(g.vert_properties)[:, :3], np.asarray(g.tri_verts).astype(int)
    T = None
    if any(q['c'] for q in prims) or shade:
        T = np.broadcast_to(lin(base), V.shape).copy()
        w0 = blur or k*.5
        body = [q for q in prims if q['w']]
        ds = np.stack([_dist(V, q) for q in body])
        w = np.exp(-np.minimum((ds-ds.min(0))/w0, 60))
        T = (w.T @ np.array([lin(q['c'] or base) for q in body]))/w.sum(0)[:, None]
        for q in prims:
            if not q['w']:
                t = np.clip(.5-_dist(V, q)/(q['k'] or w0), 0, 1)
                t = (t*t*(3-2*t))[:, None]
                T = T+(lin(q['c'])-T)*t
        if shade:
            s_ = np.asarray(shade(V))
            T = T*(s_[:, None] if s_.ndim == 1 else s_)
        T = np.clip(T, 0, 1)
    if '#' not in m and (T is not None or base != '#ffffff'):
        m += '#ffffff' if T is not None else base
    emit(V, F, m, at_, rot, soft=soft, tint=T)
    return V


def wrinkles(spots, base=0., freq=22., seed=3):
    """Cloth folds for sculpt: each spot is (centre, radius, direction, height[, waves per metre])."""
    def fn(P):
        q = P.reshape(-1, 3)
        n = waves(q, 7., seed, 3)
        out = base*waves(q, freq, seed+1, 3) if base else np.zeros(len(q))
        for c, r, d, h, *fr in spots:
            e = q-np.asarray(c, float)
            d = np.asarray(d, float)
            d = d/np.linalg.norm(d)
            g = np.exp(-(e*e).sum(1)/(r*r))
            s = np.sin((e @ d+.040*n)*TAU*(fr[0] if fr else 26))
            out += h*g*(1-2*np.abs(s)**.7)
        return out.reshape(P.shape[:-1])
    return fn


def mottled(lo=.88, hi=1.06, freq=6., seed=5):
    return lambda P: lo+(hi-lo)*np.clip(.5+.6*waves(P, freq, seed, 4), 0, 1)


def frame(p, x, z):
    """Matrix with its origin at p, local X along x and local Z as near z as it can be."""
    x = np.asarray(x, float)/np.linalg.norm(x)
    z = np.asarray(z, float)
    z = z-x*(z @ x)
    z /= np.linalg.norm(z)
    M = np.eye(4)
    M[:3, :3], M[:3, 3] = np.c_[x, np.cross(z, x), z], p
    return M


@contextlib.contextmanager
def within(M):
    S.stack.append(S.stack[-1] @ M)
    try:
        yield
    finally:
        S.stack.pop()


# ---- people ----------------------------------------------------------------------------------------
def hand(p, d, thumb, side, sk='#d9a07a', curl=.35, s=1., glove=None, spread=1., cell=.0036):
    """Hand from the wrist p with fingers along d and the thumb side towards thumb. side is -1 for the right hand.
    curl goes from flat (0) to a fist (1). Returns the middle of the grip."""
    z = -np.asarray(d, float)/np.linalg.norm(d)
    if curl < .7:  # an open hand follows the forearm, a fist follows what it holds
        thumb = np.asarray(thumb, float)-z*(z @ np.asarray(thumb, float))
    M = frame(p, thumb, z)
    # palms face local -Y; mirror one hand so both do
    fl = -1 if (M[:3, 1] @ np.cross(M[:3, 0], -z))*side < 0 else 1
    M[:3, 1] *= -fl
    arm_ = M[:3, :3].T @ z*.055
    M[:3, :3] *= s
    G = [slab((0, 0, -.052), (.040, .0135, .046), .013), cone(arm_, (0, 0, -.025), .0265, .025), ell((.024, -.008, -.035), (.018, .015, .03)), ell((-.026, -.006, -.05), (.014, .013, .033))]
    nails = []
    for i, (x, l) in enumerate(((.030, .074), (.0105, .083), (-.0095, .077), (-.0285, .061))):
        q, a = np.array([x, -.001, -.094+.004*abs(i-1.2)]), 0.
        r = .0092-.0006*i
        fan = math.radians((1.3-i)*4*spread*(1-curl))
        for j, f in enumerate((.42, .32, .26)):
            a += math.radians((78, 88, 58)[j]*curl+(4, 6, 4)[j])
            e = q+l*f*np.array([math.sin(fan), -math.sin(a), -math.cos(a)])
            G.append(cone(q, e, r*(1-.08*j), r*(.92-.08*j), k=.004))
            q = e
        nails.append((q, a, r))
    t = [(.026, -.004, -.02), (.047, -.016-.01*curl, -.048), (.047-.018*curl, -.024-.026*curl, -.076), (.047-.040*curl, -.030-.032*curl, -.096+.008*curl)]
    for a, b, r in zip(t, t[1:], (.0135, .0112, .0098)):
        G.append(cone(a, b, r, r*.9, k=.006))
    c = glove or sk
    dark = '#%02x%02x%02x' % tuple(int(int(c[i:i+2], 16)*.86) for i in (1, 3, 5))
    with within(M):
        sculpt([dict(g, c=c) for g in G]+[paint(ell((x, .016, -.094), (.007, .006, .007), dark)) for x in (.03, .0105, -.0095, -.0285)], .009, cell, 'skin' if not glove else 'leather', tol=.0004)
        if not glove:
            for q, a, r in nails:
                n = np.array([0, math.cos(a), -math.sin(a)])
                ball(r*.7, tuple(q+n*r*.52), 'skin'+sk, s=(.8, .3, 1.1), rot=(-math.degrees(a), 0, 0), seg=8, rows=5)
    k = np.array([.002, -.034, -.092, 1.])
    return (M @ k)[:3]


def head(c, h=1., sk='#d9a07a', hair='#3a2618', hs='short', eye='#5a3a22', fem=False, beard=None, brow=None, jaw=1., old=0., yaw=0., pitch=0., grin=.3, lips=None, scalp=None, stubble=None, cell=.0044, neck=True, hat=None, ears=True):
    """Head centred on the skull with eyes, lids, ears, lips and sculpted hair, facing -Y."""
    n_ = lambda s, f: '#%02x%02x%02x' % tuple(int(np.clip(int(s[i:i+2], 16)*f[j], 0, 255)) for j, i in enumerate((1, 3, 5)))
    warm, dark = n_(sk, (1.01, .92, .90)), n_(sk, (.90, .85, .83))
    lip = lips or n_(sk, (.86, .68, .65))
    brow = brow or hair or '#4a3a2a'
    j = jaw*(.90 if fem else 1.)
    with at(*c, rot=(pitch, 0, yaw), s=h):
        G = [ell((0, .012, .034), (.0755, .096, .086)), ell((0, -.034, -.028), (.060, .056, .072)), ell((0, -.077, -.098), (.021*j, .016, .015)), ell((0, -.083, -.060), (.030, .015, .026)),
             cone((-.040, -.079, .0235), (.040, -.079, .0235), .0085 if fem else .0105), cone((0, -.087, .018), (0, -.109, -.024), .0072, .0095, k=.012), ell((0, -.111, -.0275), (.0098, .0098, .0085), k=.006),
             ell((.0068, -.0975, -.0515), (.0140, .0040, .0030), lip, .004, (0, 12, 0)), ell((-.0068, -.0975, -.0515), (.0140, .0040, .0030), lip, .004, (0, -12, 0)),
             ell((0, -.0958, -.0596), (.0180, .0050, .0040), lip, .005)]
        if neck:
            G.append(cone((0, .018, -.07), (0, .030, -.19), .050 if fem else .057, .052 if fem else .061))
        for s in sides():
            G += [cone((s*.050*j, .004, -.058), (s*.012, -.066, -.100), .017*j, .016), ell((s*.043, -.056, -.016), (.021, .018, .017), k=.03), ell((s*.0105, -.099, -.0305), (.0072, .0078, .0062), k=.005),
                  ell((s*.064, .008, -.02), (.010, .03, .03))]
            G += [paint(ell((s*.044, -.082, -.026), (.022, .03, .018), warm, .03)), paint(ell((s*.032, -.094, .0045), (.0185, .02, .0135), dark, .010))]
        G += [paint(ell((0, -.113, -.027), (.012, .012, .010), warm, .016)), paint(cone((-.018-.005*grin, -.0985, -.0558), (.018+.005*grin, -.0985, -.0558), .0010, .0010, n_(lip, (.42, .36, .36)), .0034))]
        if stubble:
            G += [paint(ell((0, -.06, -.088), (.062, .06, .036), stubble, .03))]
        if scalp:
            G.append(paint(ell((0, .03, .075), (.09, .11, .06), scalp, .02)))
        G += [paint(cone((s*.018, -.095, .0325), (s*.047, -.079, .033), .0032 if fem else .0044, .0018, n_(sk, (.62, .55, .52)), .006)) for s in sides()]
        G += [paint(cone((s*.019, -.0965, -.0555), (s*(.025+.003*grin), -.093, -.0550+.0045*grin), .0008, .0006, n_(lip, (.45, .4, .4)), .0034)) for s in sides()]
        cuts = [cone((-.021, -.1025, -.0556), (.021, -.1025, -.0556), .0022, None, k=.003)]+[ell((s*.032, -.101, .0035), (.0165, .0185, .0098), k=.012) for s in sides()]+[ell((s*.0055, -.108, -.0375), (.0030, .006, .0030), k=.002) for s in sides()]
        creases = [((0, -.09, .052), .045, (0, 0, 1), .0012*old, 90)]+[((s*.036, -.09, -.045), .022, (s*1., 0, .8), .0014*old, 70) for s in sides()] if old else []
        V = sculpt([dict(g, c=g['c'] or sk) for g in G], .022, cell, 'skin', cuts, wrinkles(creases) if creases else None, tol=.00028, blur=.0035)
        q = .003*grin
        tube([(-.026, -.0905, -.0555+q), (-.013, -.0972, -.0535), (-.0045, -.0992, -.0518), (0, -.0992, -.0528), (.0045, -.0992, -.0518), (.013, -.0972, -.0535), (.026, -.0905, -.0555+q)], [.0006, .0024, .0031, .0028, .0031, .0024, .0006], 'skin'+n_(lip, (.93, .90, .90)), 8, 3)
        tube([(-.024, -.0905, -.0563+q), (-.012, -.0968, -.0594), (0, -.0982, -.0603), (.012, -.0968, -.0594), (.024, -.0905, -.0563+q)], [.0006, .0036, .0041, .0036, .0006], 'skin'+lip, 8, 4)
        tube([(-.0275, -.0905, -.0555+q*1.6), (-.013, -.0988, -.0562), (0, -.1010, -.0560), (.013, -.0988, -.0562), (.0275, -.0905, -.0555+q*1.6)], [.0005, .0010, .0011, .0010, .0005], 'skin'+n_(lip, (.38, .32, .32)), 5, 4)
        for s in sides():
            e = np.array([s*.0318, -.0782, .0042])
            ball(.0126, e, 'gloss#f1ece4', seg=18, rows=12)
            out = np.array([s*.05, -1., 0])/math.hypot(.05, 1)
            with within(frame(e+out*.0072, (1, 0, 0), out)):
                ball(.0060, (0, 0, .0020), 'gloss'+eye, s=(1.08, 1.08, .66), seg=18, rows=9)
                ball(.0033, (0, 0, .0044), 'gloss#0c0a09', s=(1, 1, .55), seg=12, rows=6)
                ball(.0011, (-.0020, -.0022, .0062), 'gloss#ffffff', s=(1, 1, .5), seg=8, rows=5)
            for up, z0, lo_, r_ in ((1, 0, 40 if not fem else 44, 0), (-1, 0, 44, 0)):
                # lids: bands of a slightly larger ball
                a = np.linspace(-68, 68, 11)
                rows = []
                for t in np.linspace(0, 1, 5):
                    el = np.radians(up*(lo_*(1-.45*(a/68)**2)*(.62 if up > 0 else .60)+t*58))
                    az = np.radians(a)+s*.05
                    R = .01375-.0004*(t > .1)
                    rows.append(np.c_[e[0]+R*np.sin(az)*np.cos(el)*1.12, e[1]-R*np.cos(az)*np.cos(el), e[2]+R*np.sin(el)])
                rows = np.array(rows)
                F = [f for i in range(4) for q in range(10) for f in ((i*11+q, i*11+q+1, (i+1)*11+q+1), (i*11+q, (i+1)*11+q+1, (i+1)*11+q))]
                F = np.array(F) if up > 0 else np.array(F)[:, ::-1]
                T = np.tile(lin(n_(sk, (.93, .88, .86))), (55, 1))
                emit(rows.reshape(-1, 3), F, 'skin#ffffff', soft=80, tint=T)
                q = rows[0]
                tube(q[1:-1], [.0004, .0009 if up < 0 else (.0017 if fem else .0011), .0005], 'skin'+n_(lip, (.8, .75, .75)) if up < 0 else 'fur#1d1512', 5, 2)
            # brow
            bz = .0355+(.002 if fem else 0)
            tube([(s*.013, -.0965, bz-.002), (s*.027, -.0925, bz+.0025), (s*.046, -.0785, bz-.001)], [.0028, .0036 if not fem else .0024, .0010], 'hair'+brow, 7, 4, flat=.7)
            # ear: rim, bowl and lobe
            if not ears:
                continue
            with at(s*.0715, .014, .000, (0, 0, s*-14), .94):
                sculpt([ell((s*.006, 0, 0), (.0055, .0155, .027), sk), cone((s*.010, .012, .016), (s*.009, .013, -.008), .0042, .0036, warm), cone((s*.010, .012, .016), (s*.007, -.004, .025), .0042, .004, warm), cone((s*.007, -.004, .025), (s*.003, -.012, .012), .004, .003, warm),
                        ell((s*.007, -.002, -.023), (.0045, .008, .0085), warm), ell((s*.008, -.010, -.004), (.004, .004, .006), sk)], .006, .0030, 'skin', [ell((s*.0125, .001, .002), (.0065, .0085, .014), k=.005)], tol=.0002)
        if hair and hs:
            hairdo(hair, hs, fem, hat)
        if beard:
            col, ln, st = (*beard, 'full')[:3]
            strand = lambda P: .0022*np.sin(P[..., 0]*640+18*np.sin(P[..., 2]*38+P[..., 0]*20))*np.clip((-.02-P[..., 2])/.02, 0, 1)
            B = []
            if st in ('full', 'long', 'braid'):
                for s in sides():
                    B += [cone((s*.066, -.004, -.012), (s*.058, -.022, -.062), .009, .017), cone((s*.058, -.022, -.062), (0, -.082, -.106), .018, .024)]
                B += [cone((0, -.084, -.106), (0, -.080, -.106-.05*ln), .030, .012), ell((0, -.097, -.080), (.018, .010, .010))]
            if st in ('full', 'long', 'braid', 'tache', 'goatee'):
                for s in sides():
                    B.append(cone((s*.004, -.1055, -.0432), (s*.027, -.092, -.0535 if st != 'tache' else -.046), .0062, .0048 if st != 'tache' else .0035, k=.004))
                    if st == 'tache':
                        B.append(cone((s*.027, -.092, -.046), (s*.046, -.080, -.036), .0038, .0012, k=.003))
                    elif st != 'goatee':
                        B.append(cone((s*.027, -.092, -.0535), (s*.036, -.078, -.082), .006, .012))
            if st == 'goatee':
                B.append(cone((0, -.090, -.090), (0, -.086, -.100-.035*ln), .017, .005))
            tone = lambda P: .78+.3*np.clip(.5+.5*np.sin(P[:, 0]*640+18*np.sin(P[:, 2]*38+P[:, 0]*20)), 0, 1)
            sculpt([dict(b, c=col) for b in B], .010, .0042, 'hair', [ell((0, -.106, -.0565), (.024, .016, .0092), k=.004)] if st != 'tache' else (), strand, tol=.0006, shade=tone)
    return V


def hairdo(col, hs, fem=False, hat=None):
    """Hair volume over the skull in the head's own frame, with combed strands."""
    def comb(P):
        a = np.arctan2(P[..., 0], -(P[..., 1]-.02))
        r = np.hypot(P[..., 0], P[..., 1]-.02)
        return .0030*np.sin(a*30+5*np.sin(P[..., 2]*26+a*3)+r*40)+.0022*np.sin(a*13+P[..., 2]*30)
    G = [ell((0, .020, .046), (.083, .102, .086))]
    face = [ell((0, -.115, -.030), (.066, .085, .086), k=.012), ell((0, -.02, -.112), (.12, .13, .085), k=.012)]
    face += [ell((s*.085, -.018, -.010), (.024, .036, .040), k=.010) for s in sides()]
    if hs == 'short':
        G += [cone((-.045, -.052, .092), (.040, -.060, .090), .024, .027), ell((0, .0645, -.017), (.0615, .048, .055))]
    elif hs == 'buzz':
        G = [ell((0, .015, .041), (.0790, .0985, .0875))]
    elif hs in ('long', 'pony', 'bun', 'bob'):
        for s in sides():
            G += [cone((s*.012, -.070, .098), (s*.068, -.050, .040), .020, .015)]
            if hs in ('long', 'bob'):
                e = -.24 if hs == 'long' else -.09
                G += [cone((s*.070, -.032, .035), (s*.078, .012, -.07), .018, .024), cone((s*.078, .012, -.07), (s*.062, .036, e), .026, .016)]
        if hs in ('long', 'bob'):
            G += [cone((0, .075, .02), (0, .080, -.24 if hs == 'long' else -.08), .070, .045)]
            face = [ell((0, -.115, -.030), (.063, .085, .092), k=.012), cone((0, -.05, -.12), (0, -.05, -.34), .062, .07)]
        if hs == 'pony':
            G += [cone((0, .108, .066), (0, .150, .050), .020, .026), cone((0, .150, .050), (0, .165, -.060), .030, .026), cone((0, .165, -.060), (0, .150, -.17), .026, .004)]
        if hs == 'bun':
            G += [ell((0, .100, .096), (.040, .038, .038))]
    elif hs == 'curly':
        g = np.random.default_rng(4)
        for i in range(46):
            a, e = i*2.39996, -.25+1.75*(i/46)
            q = np.array([.080*math.cos(a)*math.cos(e), .02+.098*math.sin(a)*math.cos(e), .046+.082*math.sin(e)])
            G.append(ell(q, g.uniform(.019, .026), k=.008))
    elif hs == 'fringe':
        G += [cone((-.050, -.062, .088), (.046, -.086, .058), .024, .016), ell((0, .0645, -.017), (.0615, .048, .055))]
    if hat is not None:
        face.append(slab((0, .02, hat+.2), (.3, .3, .2), .004, k=.004))
    tone = lambda P: .72+.36*np.clip(.5+.5*np.sin(np.arctan2(P[:, 0], -(P[:, 1]-.02))*30+5*np.sin(P[:, 2]*26+np.arctan2(P[:, 0], -(P[:, 1]-.02))*3)+np.hypot(P[:, 0], P[:, 1]-.02)*40), 0, 1)
    sculpt([dict(g, c=col) for g in G], .022, .0056, 'hair', face, comb if hs != 'buzz' else None, tol=.0005, shade=tone)
    if hs == 'pony':
        torus(.024, .006, (0, .128, .060), 'cloth#6a2a22', rot=(74, 0, 0), seg=18, seg2=7)


def boot(knee, ankle, sk='#4a3222', sole='#1d1916', toe=(0, -1, 0), h=.0, shaft=.0, s=1., laces=True, m='leather', cuff=None, w=1.):
    """Boot or shoe under an ankle point. shaft is how far the leg part climbs from the ankle."""
    a = np.asarray(ankle, float)
    f = np.asarray(toe, float)
    f = f/np.linalg.norm(f)
    M = frame((a[0], a[1], 0), np.cross(f, (0, 0, 1)), (0, 0, 1))  # local -Y is not needed: y runs forward
    M[:3, :3] = np.c_[np.cross(f, (0, 0, 1.)), f, (0, 0, 1.)]
    with within(M):
        z = a[2]
        G = [ell((0, -.035, .046), (.036*w, .042, .040), sk), cone((0, -.01, .058), (0, .085, .044), .040*w, .034*w, sk), ell((0, .125, .038), (.043*w, .056, .031), sk), cone((0, -.012, .06), (0, -.012, z+.02), .040*w, .042*w, sk)]
        fold = [((0, .035, .075), .05, (0, .8, 1), .0022, 45)]
        if shaft:
            d = (np.asarray(knee, float)-a)
            d = np.linalg.inv(M[:3, :3]) @ (d/np.linalg.norm(d))
            b = np.array([0, -.012, z])+d*shaft
            G.append(cone((0, -.012, z), b, .044*w, .056*w, sk))
            fold += [((0, .02, z+.02), .06, (0, .3, 1), .003, 34)]
        sculpt([dict(g) for g in G], .02, .0070, m, [slab((0, .04, -.05), (.2, .3, .062), .002, k=.003)], wrinkles(fold), tol=.0008)
        o = spline([(0, -.082), (.034*w, -.066), (.035*w, -.01), (.040*w, .05), (.047*w, .12), (.034*w, .175), (0, .192), (-.034*w, .175), (-.045*w, .12), (-.036*w, .05), (-.034*w, -.01), (-.034*w, -.066)], 3, True)
        extr(o, .016, (0, 0, .004), 'leather'+sole, 'xy', b=.003)
        extr(rrect(.066*w, .075, .02, 4, 0, -.043), .010, (0, 0, 0), 'leather'+sole, 'xy', b=.002)
        extr(rrect(.08*w, .11, .035, 4, 0, .115), .005, (0, 0, 0), 'leather'+sole, 'xy', b=.001)
        tube([(x*1.0, y, .0215) for x, y in o[::2]], .0022, m+'#c9a86a' if m == 'leather' else 'leather'+sole, 4, 0, True)
        if laces:
            for i in range(4):
                y = .030+i*.017
                zz = .101-.011*i
                for s_ in sides():
                    ball(.0033, (s_*.017, y+.002, zz-.004), 'brass', seg=7, rows=5)
                tube([(-.017, y, zz-.002), (0, y+.004, zz+.004), (.017, y+.008*(1 if i < 3 else 0), zz-.002)], .0022, 'rope#d8c8a0', 5, 3)
        if cuff and shaft:
            tube([tuple(b+np.array([math.cos(t), math.sin(t), 0])*.058*w) for t in np.arange(20)*TAU/20], .010, m+cuff, 8, 0, True)


ARM = dict(down=((.265, .015, 1.135), (.285, -.055, .885)), hip=((.36, .06, 1.16), (.215, -.07, 1.0)), hold=((.27, -.02, 1.13), (.235, -.24, 1.10)))


def figure(H=1.75, w=1., sk='#d9a07a', top='#3f6a9a', low='#3a3f4a', shoe='#4a3222', arms=(None, None), feet=None, sleeve='long', m='cloth~.5', lm='cloth~.5', belly=0., fem=False, robe=None, trim=None, belt='#3a2618', cuffs=None,
           grips=(None, None), curl=(.35, .35), shaft=.0, glove=None, hem=.0, laces=True, chest=0., pads=0., collar=None, headed=True, toes=None, waist=1., boots=True, muscle=0., **hd):
    """Clothed standing figure facing -Y. arms lists (elbow, wrist) in metres at 1.75 m for the right (-X) and left arm,
    grips the direction of a held bar for each hand, feet the (knee, ankle) points. hd goes to head().
    Returns dict(head, r, l): the skull centre and the middle of each grip, in model space."""
    h = H/1.75
    A = [arms[i] or tuple((x*s, y, z) for x, y, z in ARM['down']) for i, s in enumerate((-1, 1))]
    L = feet or [((s*.115, -.022, .51), (s*.128, .02, .095)) for s in sides()]
    sw = (.158 if fem else .176)*w
    out = {}
    with at(s=h):
        # upper body
        sh = [np.array([s*sw, .012, 1.388]) for s in sides()]
        G = [slab((0, .008, 1.300), (.148*w, .088*w+chest*.3, .125), .085, top), slab((0, .002, 1.10), ((.122 if fem else .138)*w*waist, .094*w*waist, .16), .09, top), ell((0, .010, .985), (.150*w, .108*w, .085), top), cone((-.05*w, .016, 1.445), (.05*w, .016, 1.445), .052, None, top)]
        if belly:
            G.append(ell((0, -.055-belly*.2, 1.09), (.155*w, belly, .165), top))
        if fem:
            G += [ell((s*.062, -.072, 1.315), (.058, .055, .055), top) for s in sides()]
        elif chest or muscle:
            G += [ell((s*.066*w, -.056*w, 1.335), (.080*w, .037*w+chest*.8, .078), top, k=.07) for s in sides()]
        folds = [((0, -.09, 1.02), .13, (.15, 0, 1), .0075, 12), ((0, .10, 1.04), .13, (.1, 0, 1), .0055, 12)]
        folds += [((s*.13*w, -.02, 1.06), .10, (s*.7, 0, 1), .0048, 11) for s in sides()]+[((s*.125*w, -.055, 1.315), .075, (s*1., .2, -.75), .0040, 12) for s in sides()]
        bare = sleeve in ('short', 'none')
        skinny = []
        for i, s in enumerate(sides()):
            e, q = np.array(A[i][0], float), np.array(A[i][1], float)
            a = sh[i]
            u, v = (e-a)/np.linalg.norm(e-a), (q-e)/np.linalg.norm(q-e)
            r = .0545*w**.8+pads+muscle*.012
            G.append(ell(a, (.057*w+pads, .061*w+pads, .060*w+pads), top))
            G.append(cone((s*.040*w, .018, 1.470), a+[-s*.012, 0, .002], .040*w, .049*w, top))
            if bare:
                cut = a+(e-a)*(.55 if sleeve == 'short' else .12)
                G.append(cone(a, cut, r*1.14, r*max(1.17, (.97+.25*muscle)*1.12), top))
                skinny += [cone(a, a+(e-a)*.5, r*.93, r*(.95+.25*muscle), sk), cone(a+(e-a)*.5, e, r*(.93+.25*muscle), r*.74, sk), cone(e, e+(q-e)*.38, r*.80, r*(.80+.1*muscle), sk), cone(e+(q-e)*.38, q, r*(.78+.08*muscle), .0285, sk)]
            else:
                f = q+v*.004 if not glove else q-v*.012
                G += [cone(a, e, r*1.06, r*.92, top), cone(e, f, r*.93, .0400*w**.5+pads*.6, top)]
                folds += [(e, .095, u*.6+v*.4+[.12*s, 0, 0], .0085, 13), (e+v*.17, .075, v+[0, .5, 0], .0036, 13), (a+u*.13, .085, u+[0, 0, .9], .0040, 11)]
                G += [cone(f-v*.016, f-v*.006, .0425*w**.5+pads*.6, .0430*w**.5+pads*.6, top, k=.006)]
        if hem:
            G += [cone((0, .008, .98), (0, .008, .98-hem), .14*w, .165*w, top)]
            folds += [((0, 0, .98-hem*.7), .24, (1, .35, 0), .008, 13)]
        cuts = [cone((0, -.004, 1.505), (0, .012, 1.62), .060, .075, k=.006)]
        for i in range(2) if sleeve == 'short' else ():
            e = np.array(A[i][0], float)
            u = (e-sh[i])/np.linalg.norm(e-sh[i])
            cuts.append(cone(sh[i]+(e-sh[i])*.66+u*.082, e+u*.05, .084, .084, k=.003))
        if hem:
            cuts.append(slab((0, 0, .98-hem-.30), (.6, .6, .25), .01, k=.004))
        elif not robe:
            cuts.append(slab((0, 0, .93-.25), (.5, .5, .25), .01, k=.004)) if belt is not None else None
        if not robe:
            sculpt(G, .045, .0100, m, cuts, wrinkles(folds, .0008), tol=.0011, shade=mottled(.90, 1.05))
        if skinny:
            n = len(skinny)//2
            for p in (skinny[:n], skinny[n:]):
                sculpt(p, .03, .0075, 'skin', tol=.0005)
        # lower body
        if robe:
            nf = 11

            def drape(P):
                a = np.arctan2(P[..., 0], -P[..., 1])
                k = np.clip((1.02-P[..., 2])/.9, 0, 1)
                return k**1.2*.017*(np.sin(a*nf+2.1*np.sin(a*2+1))+.35*np.sin(a*23+1))
            fd = wrinkles(folds, .0008)
            G += [cone((0, .008, .98), (0, .012, .16), .138*w+belly*.12, .225*w, robe, .06)]+([paint(slab((0, 0, .035), (.5, .5, .078), .002, trim, .006))] if trim else [])
            sculpt(G, .05, .0115, m, cuts+[slab((0, 0, -.2), (.6, .6, .235), .01, k=.006)], lambda P: fd(P)+drape(P), tol=.0012, shade=lambda P: mottled(.90, 1.05)(P)*np.clip(.62+P[:, 2]*1.4, .62, 1))
            for i, s in enumerate(sides()):
                boot(None, (s*.095, -.075, .08), shoe, laces=False)
        else:
            G = [ell((0, .006, .955), (.150*w, .108*w, .082), low), ell((0, .035, .90), (.135*w, .09*w, .075), low)]
            F = [((0, -.09, .90), .10, (1, 0, .3), .004, 22)]
            for i, s in enumerate(sides()):
                k_, a_ = np.array(L[i][0], float), np.array(L[i][1], float)
                hip = np.array([s*.082*w, .004, .905])
                d, f = (k_-hip)/np.linalg.norm(k_-hip), (a_-k_)/np.linalg.norm(a_-k_)
                G += [cone(hip, k_, .088*w, .062*w**.7, low), cone(k_, k_+f*.14, .062*w**.7, .062*w**.7, low), cone(k_+f*.14, a_-f*(.0 if not shaft else .1), .062*w**.7, (.048 if shaft else .055)*w**.5, low)]
                F += [(k_+[0, -.02, 0], .11, d+[s*.15, 0, 0], .0075, 12), (a_-f*.05, .11, f+[s*.1, 0, 0], .0075, 15), (hip+d*.08, .12, d+[s*.9, 0, 0], .0072, 12), (hip+d*.24, .10, d+[-s*.6, 0, 0], .0030, 9)]
            sculpt(G, .035, .0104, lm, [slab((0, 0, 1.30), (.5, .5, .30), .01, k=.004), ell((0, -.02, .70), (.012, .10, .10), k=.03)], wrinkles(F, .0008), tol=.0011, shade=mottled(.88, 1.05))
            for i, s in enumerate(sides()) if boots else ():
                boot(L[i][0], L[i][1], shoe, toe=toes[i] if toes else (s*.22, -1, 0), shaft=shaft, laces=laces, cuff=cuffs)
        # belt
        if belt:
            z = .985
            P = circ(1, 34)*[.156*w, .115*w]+[0, .008]
            if belly:
                P[:, 1] = np.where(P[:, 1] < 0, P[:, 1]*(1+belly*.75), P[:, 1])
            q = np.c_[P*1.012, np.full(34, z)]
            R = [np.c_[q[:, 0]*k, q[:, 1]*k, np.full(34, z+dz)] for k, dz in ((.985, -.021), (1.02, -.019), (1.02, .019), (.985, .021))]
            loft(R, 'leather'+belt if '#' == belt[0] else belt, caps=False, soft=50)
            y = P[:, 1].min()*1.03
            for a in sides():
                box(.006, .008, .046, (a*.025, y-.004, z-.023), 'brass', b=.002)
                box(.05, .008, .006, (0, y-.004, z-.003+a*.020), 'brass', b=.002)
            box(.004, .006, .034, (.004, y-.009, z-.017), 'brass', (0, 80, 0), b=.001)
            box(.034, .006, .032, (-.045, y+.002, z-.016), 'leather'+belt if '#' == belt[0] else belt, (0, 0, -6), b=.002)
            for a in (40, 140, 215, 325):
                t = math.radians(a)
                box(.012, .010, .052, (.161*w*math.cos(t), .006+.121*w*math.sin(t)*(1+belly*.75 if math.sin(t) < 0 else 1), z-.026), lm+low if not robe else 'leather'+belt if belt[0] == '#' else belt, (0, 0, a-90), b=.002)
        # hands
        for i, s in enumerate(sides()):
            e, q = np.array(A[i][0], float), np.array(A[i][1], float)
            v = (q-e)/np.linalg.norm(q-e)
            g = grips[i]
            th = g if g is not None else np.array([-s*.35, -1, .1])
            c = hand(q+v*.012, v, th, s, sk, curl[i], 1.0 if not fem else .92, glove)
            M = S.stack[-1]
            out['rl'[i]] = (M[:3, :3] @ c+M[:3, 3])
        if collar:
            for s in sides():
                loft([[(s*.012, -.080, 1.468), (s*.050, -.094, 1.425), (s*.056, -.086, 1.424), (s*.018, -.072, 1.472)], [(s*.064, -.040, 1.512), (s*.092, -.050, 1.462), (s*.096, -.040, 1.462), (s*.066, -.030, 1.512)], [(s*.060, .062, 1.530), (s*.082, .078, 1.480), (s*.080, .084, 1.480), (s*.056, .068, 1.530)], [(s*.0, .088, 1.532), (s*.0, .106, 1.482), (s*.0, .112, 1.482), (s*0, .094, 1.532)]], collar, sm=4, soft=45)
        hc = np.array([0, -.014, 1.624])
        if headed:
            head(hc, 1.07, sk, fem=fem, **hd)
        M = S.stack[-1]
        out['head'] = M[:3, :3] @ hc+M[:3, 3]
        out['h'] = h
    return out


def arm(e, q):
    return tuple(e), tuple(q)


# ---- hard surface ------------------------------------------------------------------------------------
def bolts(pts, r=.01, m='darksteel', n=(0, 0, 1), hexa=True):
    """Hex heads on washers standing on a surface with normal n."""
    n = np.asarray(n, float)
    for p in pts:
        x = (1, 0, 0) if abs(n[0])/np.linalg.norm(n) < .9 else (0, 1, 0)
        with within(frame(p, np.cross(np.cross(n, x), n), n)):
            if hexa and S.lean > 1.5:
                lathe([(r*1.1, 0), (r, r*.7), (0, r*.8)], m=m, seg=6, soft=20)
            elif hexa:
                lathe([(0, 0), (r*1.35, 0), (r*1.35, r*.18), (r, r*.2), (r, r*.75), (r*.8, r*.9), (0, r*.9)], m=m, seg=6, soft=20)
            else:
                lathe([(r, 0), (r*.92, r*.3), (r*.55, r*.55), (0, r*.62)], m=m, seg=9)


def panel(w, h, d=.01, at_=(0, 0, 0), m='paint', rot=(0, 0, 0), cut=.18, bolt=None, holes=()):
    """Armour or access plate facing -Y with clipped corners, centred on at_."""
    c = min(w, h)*cut
    p = [(-w/2+c, -h/2), (w/2-c, -h/2), (w/2, -h/2+c), (w/2, h/2-c), (w/2-c, h/2), (-w/2+c, h/2), (-w/2, h/2-c), (-w/2, -h/2+c)]
    with at(*at_, rot=rot):
        extr(p, d, m=m, b=d*.35, holes=holes)
        if bolt:
            bolts([(x*(w/2-c*.75), -d/2, z*(h/2-c*.75)) for x in sides() for z in sides()], bolt, n=(0, -1, 0))


def vent(w, h, n=5, at_=(0, 0, 0), m='gunmetal', rot=(0, 0, 0), d=.02):
    """Louvred grille facing -Y."""
    with at(*at_, rot=rot):
        extr(rrect(w, h, min(w, h)*.12, 3), d, m=m, holes=[rrect(w*.86, h*.82, min(w, h)*.05, 2)], b=d*.2)
        box(w*.87, d*.3, h*.83, (0, d*.3, 0), 'black', c=True, b=0)
        for i in range(n):
            box(w*.87, d*.9, h*.80/n*.28, (0, 0, (i-(n-1)/2)*h*.82/n), m, (35, 0, 0), c=True, b=d*.05)


def hose(a, b, r, m='rubber', sag=(0, 0, -.1), rings=0, sm=6, mid=None):
    """Flexible line between two points with end fittings and optional ribs."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    P = spline([a, mid if mid is not None else (a+b)/2+np.asarray(sag, float), b], sm)
    tube(P, r, m, 9, 0)
    for q, d in ((P[0], P[1]-P[0]), (P[-1], P[-2]-P[-1])):
        with within(frame(q, np.cross(d, (.3, .8, .2)), d)):
            lathe([(0, -r*.3), (r*1.45, -r*.3), (r*1.45, r*1.3), (0, r*1.3)], m='steel', seg=8)
    if rings:
        t = np.linspace(.08, .92, rings)
        k = np.linspace(0, 1, len(P))
        for u in t:
            c = np.array([np.interp(u, k, P[:, i]) for i in range(3)])
            d = np.array([np.interp(min(u+.05, 1), k, P[:, i])-np.interp(u-.05, k, P[:, i]) for i in range(3)])
            with within(frame(c, np.cross(d, (.3, .8, .2)), d)):
                lathe([(r*.9, -r*.3), (r*1.2, -r*.12), (r*1.2, r*.12), (r*.9, r*.3)], m=m, seg=11, soft=80)


def piston(a, b, r, m='gunmetal', rod_m='chrome', f=.55, ends=True):
    """Hydraulic ram: a barrel from a, a polished rod to b and an eye at each end."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = b-a
    L = np.linalg.norm(d)
    x = np.cross(d, (1, 0, 0) if abs(d[0])/L < .8 else (0, 1, 0))
    with within(frame(a, np.cross(x, d), d)):
        lathe([(0, 0), (r*.8, 0), (r, r*.3), (r, L*f-r*.5), (r*1.18, L*f-r*.45), (r*1.18, L*f), (r*.7, L*f+r*.2), (0, L*f+r*.2)], m=m, seg=11 if S.lean > 1.5 else 16)
        lathe([(r*.52, L*f), (r*.52, L)], m=rod_m, seg=9)
        for z in (0, L) if ends else ():
            with at(0, 0, z):
                if S.lean > 1.5:
                    lathe([(0, -r*.7), (r*.95, -r*.7), (r*.95, r*.7), (0, r*.7)], m=m, seg=10, axis='y')
                    continue
                cyl(r*.95, r*1.3, m=m, axis='y', seg=14)
                cyl(r*.45, r*1.7, m='steel', axis='y', seg=10)


def joint(r, w, at_=(0, 0, 0), m='gunmetal', cap='darksteel', axis='x', n=6, rot=(0, 0, 0)):
    """Mechanical pivot: a drum with stepped, bolted caps at both ends."""
    with at(*at_, rot=rot):
        with at(rot={'x': (0, 90, 0), 'y': (-90, 0, 0), 'z': (0, 0, 0)}[axis]):
            b = r*.08
            lathe([(0, -w/2), (r*.45, -w/2), (r*.5, -w/2+b), (r*.82, -w/2+b), (r*.9, -w/2+b*2), (r*.9, -w/2+w*.1), (r, -w/2+w*.13), (r, w/2-w*.13), (r*.9, w/2-w*.1), (r*.9, w/2-b*2), (r*.82, w/2-b), (r*.5, w/2-b), (r*.45, w/2), (0, w/2)][::2 if S.lean > 1.5 else 1]+([(0, w/2)] if S.lean > 1.5 else []), m=m, seg=20 if S.lean > 1.5 else 28, soft=35)
            for s in sides():
                bolts([(r*.68*math.cos(t), r*.68*math.sin(t), s*(w/2-b)) for t in np.arange(n)*TAU/n], r*.085, cap, (0, 0, s))


def decal(w, h, at_=(0, 0, 0), rot=(0, 0, 0), a='paint#e0b020', b='paint#1c1c1e', n=6, t=None):
    """Hazard stripe panel facing -Y."""
    t = t or max(.002, S.size*.0012)
    with at(*at_, rot=rot):
        box(w, t, h, m=a, c=True, b=0)
        s = w/n
        for i in range(n):
            x = -w/2+s*i
            k = min(h, s*.5)
            extr([(x+s*.04, -h*.48), (x+s*.5, -h*.48), (min(x+s*.5+k*.5, w*.49), h*.48), (x+k*.5, h*.48)], t*1.6, m=b, b=0)


def seam(pts, r=.003, m='black', closed=False, sm=0):
    """Dark gasket or panel gap laid along a surface."""
    tube(pts, r, m, 4, sm, closed)


def stitches(pts, l=.008, r=.0011, m='rope#d8c8a0', gap=.6):
    """Running stitch along a path."""
    P = np.asarray(pts, float)
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    n = max(1, int(s[-1]/(l*(1+gap))))
    at_ = lambda t: np.array([np.interp(t, s, P[:, i]) for i in range(3)])
    for i in range(n):
        a = s[-1]*(i+.2)/n
        rod(at_(a), at_(min(a+l, s[-1])), r, m, seg=4)


# ---- aircraft ----------------------------------------------------------------------------------------
class Body:
    """Fuselage skinned over (half width, half height, y, z offset[, squareness]) stations, with places on its surface.

    Angles are degrees round the section: 0 is the +X side, 90 the top."""
    def __init__(self, R, m='paint', n=40, sm=7, sq=1., caps=True, make=True, tint=None):
        R = np.array([(*r, sq)[:5] for r in R], float)
        self.R = spline(R, sm)
        self.R[:, :2] = np.maximum(self.R[:, :2], .002)
        self.y = self.R[:, 2]
        if make:
            loft([self.ring(y, n) for y in self.y], m, caps=caps, soft=55, tint=tint)

    def at(self, y, a, off=0.):
        w, h, _, dz, sq = [np.interp(y, self.y, self.R[:, i]) for i in range(5)]
        t, e = math.radians(a), 2/(1+sq)
        c, s = math.cos(t), math.sin(t)
        return np.array([math.copysign(abs(c)**e, c)*(w+off), y, math.copysign(abs(s)**e, s)*(h+off)+dz])

    def ring(self, y, n=40, off=0., a0=0., a1=360.):
        full = a1-a0 >= 360
        return np.array([self.at(y, a, off) for a in (a0+(a1-a0)*np.arange(n)/(n if full else n-1))])

    def normal(self, y, a):
        e = .02*(self.y[-1]-self.y[0])
        u = self.at(y, a+2)-self.at(y, a-2)
        v = self.at(y+e, a)-self.at(y-e, a)
        n = np.cross(u, v)
        n = n/np.linalg.norm(n)
        return n if n @ (self.at(y, a)-np.array([0, y, np.interp(y, self.y, self.R[:, 3])])) > 0 else -n

    def seam(self, y, r, m='black', a0=0., a1=360., n=44):
        tube(self.ring(y, n, 0, a0, a1), r, m, 4, 0, a1-a0 >= 360)

    def line(self, y0, y1, a, r, m='black', n=16, a2=None):
        tube([self.at(y, np.interp(y, (y0, y1), (a, a if a2 is None else a2))) for y in np.linspace(y0, y1, n)], r, m, 4, 0)

    def patch(self, y0, y1, a0, a1, m, off=.01, nu=8, nv=8, r=0.):
        """Skin-hugging panel between two stations and two angles, corners cut by r (0..1)."""
        def f(u, v):
            q = (2*u-1, 2*v-1)
            k = 1-r*max(0, abs(q[1])-.4)/.6*.5 if r else 1
            return self.at(y0+(y1-y0)*(.5+q[0]*k/2), a0+(a1-a0)*v, off)
        sheet(f, nu, nv, m, 0)

    def sign(self, s, y, words, h, m, el=0., t=.01, off=.01):
        """Lettering on the side s (+1 or -1) at el degrees above the middle, upright and readable."""
        F, first = self.frame(y, 90-s*(90-el), off), len(S.parts)
        with within(F):
            with at(rot=(-90, 0, 0) if s > 0 else (-90, 0, 180)):
                lettering(words, h, m, (0, 0, -h*.4), t=t)
        # bend the letters to the skin, so that none sinks into a curved or tapering body
        I, B = np.linalg.inv(S.stack[-1]), S.stack[-1]
        for p in S.parts[first:]:
            q = p.V @ I[:3, :3].T+I[:3, 3]
            d = (q-F[:3, 3]) @ F[:3, 2]
            for i, (_, y_, z_) in enumerate(q):
                w_, h_, _, dz, sq = [np.interp(y_, self.y, self.R[:, j]) for j in range(5)]
                e = 2/(1+sq)
                k = min(1, abs(z_-dz)/h_)**(1/e)
                q[i, 0] = s*max(s*q[i, 0], w_*max(0, 1-k*k)**(e/2)+off+d[i])
            p.V = q @ B[:3, :3].T+B[:3, 3]

    def frame(self, y, a, off=0.):
        """Local +Z leaves the skin, local X runs along the body to the rear."""
        n = self.normal(y, a)
        return frame(self.at(y, a)+n*off, np.cross(np.cross(n, (0, 1, 0)), n), n)


def foil(t=.12, n=9):
    """Closed wing section over a unit chord, from the trailing edge over the top."""
    x = .5-.5*np.cos(np.linspace(0, math.pi, n))
    h = 5*t*(.2969*np.sqrt(x)-.126*x-.3516*x**2+.2843*x**3-.1036*x**4)
    return np.vstack([np.c_[x, h*1.15][::-1], np.c_[x, -h*.75][1:-1]])


class Wing:
    """Aerofoil wing from (leading y, trailing y) at the root and tip. side is -1, 1 or 0 for a fin standing on +Z."""
    def __init__(self, root, tip, span, m='paint', at_=(0, 0, 0), side=1, dihedral=0., x0=0., t=.12, t2=None, ns=7, n=9, bend=None, round_=.12, cant=0.):
        self.a = dict(root=root, tip=tip, span=span, o=np.asarray(at_, float), side=side, dih=dihedral, x0=x0, bend=bend, rnd=round_, cant=cant)
        self.t, self.t2 = t, t2 or t*.8
        u = np.r_[np.linspace(0, 1-round_*.6, ns), 1-round_*.6*(1-np.sin(np.linspace(0, math.pi/2, 5)[1:]))]
        rows = []
        for q in u:
            f = foil(self.t+(self.t2-self.t)*q, n)
            rows.append([self.p(q, x, z) for x, z in f])
        loft(rows, m, soft=45)

    def chord(self, u):
        a = self.a
        k = a['bend'](u) if a['bend'] else u
        y0, y1 = a['root'][0]+(a['tip'][0]-a['root'][0])*k, a['root'][1]+(a['tip'][1]-a['root'][1])*k
        e = max(0, (u-(1-a['rnd']*.6))/(a['rnd']*.6))
        s = 1-.55*(1-math.sqrt(max(0, 1-e*e)))
        m = y0+(y1-y0)*.45
        return m+(y0-m)*s, m+(y1-m)*s, s

    def p(self, u, v, z=0.):
        """Point at span share u, chord share v and z chords off the mean line."""
        a = self.a
        y0, y1, s = self.chord(u)
        h, w = z*(y1-y0), a['x0']+a['span']*u
        if a['side'] == 0:
            c, d = math.cos(math.radians(a['cant'])), math.sin(math.radians(a['cant']))
            return a['o']+[h*c+w*d, y0+(y1-y0)*v, w*c-h*d]
        return a['o']+[a['side']*w, y0+(y1-y0)*v, h+a['dih']*u]

    def top(self, u, v, off=0., low=False):
        t = self.t+(self.t2-self.t)*u
        h = 5*t*(.2969*math.sqrt(v)-.126*v-.3516*v*v+.2843*v**3-.1036*v**4)
        c = self.chord(u)
        return self.p(u, v, (-.75*h if low else 1.15*h)+(off/(c[1]-c[0]))*(-1 if low else 1))

    def flap(self, u0, u1, v, r, m='black', n=8):
        """Outline of a control surface behind chord share v, on both faces."""
        for low in (False, True):
            q = [self.top(u0, .985, r*.6, low)]+[self.top(u, v, r*.6, low) for u in np.linspace(u0, u1, n)]+[self.top(u1, .985, r*.6, low)]
            tube(q, r, m, 4, 0)

    def rib(self, u, r, m='black', v0=.03, v1=.97, n=9, low=(False, True), off=0.):
        for l in low:
            tube([self.top(u, v, off, l) for v in np.linspace(v0, v1, n)], r, m, 4, 0)

    def spar(self, v, r, m='black', u0=.02, u1=.95, low=(False, True)):
        for l in low:
            tube([self.top(u, v, 0, l) for u in np.linspace(u0, u1, 9)], r, m, 4, 0)

    def patch(self, u0, u1, v0, v1, m, off=.004, nu=6, nv=6, low=(False,)):
        for l in low:
            sheet(lambda a, b: self.top(u0+(u1-u0)*a, v0+(v1-v0)*b, off, l), nu, nv, m, 0)

    def disc(self, u, v, rings, off=.004, low=(False,), n=28):
        """Roundel: (radius, material) from the outside in, laid on the skin."""
        for l in low:
            c = self.top(u, v, 0, l)
            for i, (r, m) in enumerate(rings):
                y0, y1, _ = self.chord(u)
                du = r/self.a['span']
                dv = r/(y1-y0)
                P = [self.top(u, v, off*(i+1), l)]+[self.top(u+du*k*math.cos(a), v+dv*k*math.sin(a), off*(i+1), l) for k in (.5, 1) for a in np.arange(n)*TAU/n]
                F = [f for j in range(n) for f in ((0, 1+j, 1+(j+1) % n), (1+j, 1+n+j, 1+n+(j+1) % n), (1+j, 1+n+(j+1) % n, 1+(j+1) % n))]
                e = np.cross(P[2]-P[1], P[0]-P[1])
                up = (e[2] if self.a['side'] else e[0])*(-1 if l else 1)
                emit(P, F if up > 0 else np.array(F)[:, ::-1], m)


def airscrew(r, n=2, at_=(0, 0, 0), m='walnut', hub='chrome', name='propeller', w=.09, spin=.16, tip=None, twist=46, root=.1):
    """Propeller turning about Y with twisted aerofoil blades and a spinner."""
    with node(name, *at_):
        k = r*spin
        lathe([(0, -k*.35), (k*.92, -k*.35), (k, -k*.2), (k*.96, k*.3), (k*.72, k*.95), (k*.38, k*1.4), (0, k*1.58)], m=hub, seg=32, rot=(90, 0, 0), sm=2)
        f = foil(.13, 4 if S.size > 14 else 5)
        for i in range(n):
            with at(rot=(0, 360*i/n, 0)):
                def sec(z, c):
                    a = math.radians(twist*(1-z)**1.4+12)
                    q = (f-[.42, 0])*[w*r*c*2, w*r*2*max(c, .4)*(1.6-1.0*z)]
                    return [(x*math.cos(a)+y*math.sin(a), -y*math.cos(a)+x*math.sin(a), r*z) for x, y in q]
                S_ = ((root, .42), (.22, .72), (.4, 1.05), (.62, 1.10), (.80, .95))
                E_ = ((.80, .95), (.90, .82), (.965, .58), (1., .16))
                if tip:
                    loft([sec(*s) for s in S_], m, sm=3)
                    loft([sec(*s) for s in E_], tip, sm=3)
                else:
                    loft([sec(*s) for s in S_+E_[1:]], m, sm=2)
                cyl(k*.36, r*.05, (0, 0, k*.80), hub, seg=14)


def tyre(r, w, at_=(0, 0, 0), hub='steel', side=0, m='tyre', rim=.56, holes=5, name=None):
    """Aircraft wheel turning about X with ribbed tyre and a dished hub."""
    far = S.size > 14

    def go():
        R = r*rim
        pr = [(R, -w*.40), (r*.80, -w*.50), (r*.94, -w*.44), (r*.99, -w*.28)]
        for q in (() if far else (-.17, 0, .17)):
            pr += [(r, (q-.055)*w), (r*.975, (q-.03)*w), (r*.975, (q+.03)*w), (r, (q+.055)*w)]
        pr += [(r*.99, w*.28), (r*.94, w*.44), (r*.80, w*.50), (R, w*.40)]+([] if far else [(R*.95, 0), (R, -w*.40)])
        lathe(pr, m='plastic#1f2022' if far and m == 'tyre' else m, seg=24 if far else 36, axis='x', soft=40)
        for s in sides():
            lathe([(0, w*.24), (R*.24, w*.24), (R*.28, w*.18), (R*.78, w*.13), (R*.90, w*.36), (R*1.02, w*.41)][::-1], m=hub, seg=20 if far else 30, axis='x', rot=(0, 0, 0 if s > 0 else 180))
            for i in range(holes):
                a = i*TAU/holes
                cyl(R*.12, w*.02, (s*w*.165, R*.53*math.cos(a), R*.53*math.sin(a)), 'black', axis='x', seg=6 if far else 10)
    if name:
        with node(name, *at_):
            go()
    else:
        with at(*at_):
            go()


# ---- boats -------------------------------------------------------------------------------------------
class Hull:
    """Boat hull facing -Y. Places are (side, q, t, o): q 0 bow..1 stern, t 0 gunwale..1 keel, o metres outward."""
    def __init__(self, L, W, D, bow=.38, stern=.75, sheer=.3, aft=.15, rake=.2, rise=.35, lift=0., z=0., keel=.6, fine=.62, double=False, arake=0.):
        self.__dict__.update({k: v for k, v in locals().items() if k != 'self'})

    def wf(self, q):
        if self.double:
            return self.W/2*max(0, 1-abs(2*q-1)**2.3)**self.fine
        return self.W/2*((max(q, 0)/self.bow)**self.fine if q < self.bow else 1-(1-self.stern)*((q-self.bow)/(1-self.bow))**2)

    def top(self, q):
        return self.z+self.D+(self.sheer if q < .5 else self.aft)*abs(2*q-1)**2.2

    def bot(self, q):
        e = max(0, 1-q/self.bow)**3
        if self.double:
            return self.z+self.D*self.rise*(abs(2*q-1)**6)
        return self.z+self.D*(self.rise*e+self.lift*max(0, (q-.6)/.4)**2)

    def p(self, s, q, t, o=0.):
        a = t*math.pi/2
        c, k = math.cos(a), math.sin(a)
        w, T, B = self.wf(q), self.top(q), self.bot(q)
        x = max(0, w*c**self.keel+o*max(c, .15)) if w > .004 or o > 0 else 0
        e = max(0, 1-q/self.bow)**2
        y = -self.L/2+self.L*q-self.rake*(1-t)*e
        if self.double:
            y += self.rake*(1-t)*max(0, 1-(1-q)/self.bow)**2
        y += self.arake*(1-t)*max(0, (q-.8)/.2)
        return np.array([s*x, y, T-(T-B)*k**.8-o*k])

    def q(self, y):
        return (y+self.L/2)/self.L

    def half(self, q, z, o=0.):
        """Half width at height z."""
        T, B = self.top(q), self.bot(q)
        k = np.clip((T-z)/(T-B), 0, 1)**1.25
        return max(0, self.wf(q)*math.sqrt(max(0, 1-k*k))**self.keel+o)

    def t_at(self, q, z):
        T, B = self.top(q), self.bot(q)
        return math.asin(np.clip((T-z)/(T-B), 0, 1)**1.25)/(math.pi/2)

    def skin(self, m, rows, nq=26, inside=False, soft=50, tint=None, grain='y', q0=0., q1=1.):
        """One shell from (t, o) rows, both sides."""
        Q = q0+(q1-q0)*np.linspace(0, 1, nq)**(1 if self.double else 1.35)
        k = len(rows)
        F = [f for i in range(nq-1) for j in range(k-1) for f in ((i*k+j, (i+1)*k+j+1, i*k+j+1), (i*k+j, (i+1)*k+j, (i+1)*k+j+1))]
        for s in sides():
            V = np.array([self.p(s, q, t, o) for q in Q for t, o in rows])
            emit(V, np.array(F)[:, ::(-1 if (s > 0) ^ inside ^ True else 1)], m, grain=grain, soft=soft, tint=tint)

    def strakes(self, m, n=7, lap=.012, nq=26, t0=0., t1=1., tones=None):
        """Lapped planks: each one stands proud of the plank below."""
        T = np.linspace(t0, t1, n+1)
        for i in range(n):
            rows = [(T[i], 0.), ((T[i]+T[i+1])/2, lap*.5), (T[i+1], lap), (T[i+1], -.001)]
            self.skin(tones[i % len(tones)] if tones else m, rows, nq, soft=30)

    def transom(self, m, o=0., n=9, q=1., inside=False, wall=0.):
        T = np.linspace(0, 1, n)
        P = [self.p(1, q, t, -wall) for t in T]+[self.p(-1, q, t, -wall) for t in T[::-1][1:]]
        c = np.mean(P, axis=0)
        V = np.vstack([P, c])+[0, o, 0]
        k = len(P)
        F = [(i, k, (i+1) % k) if inside else (i, (i+1) % k, k) for i in range(k)]
        a, b, d = V[np.array(F[2])]
        if (np.cross(b-a, d-a)[1] > 0) == inside:
            F = [f[::-1] for f in F]
        emit(V, F, m, grain='x', soft=20)

    def rail(self, r, m, nq=22, t=0., o=0., flat=1., n=8, q0=0., q1=1., dz=0.):
        for s in sides():
            tube([self.p(s, q, t, o)+[0, 0, dz] for q in q0+(q1-q0)*np.linspace(0, 1, nq)**1.2], r, m, n, 0, flat=flat)

    def spine(self, w, m, nq=12, o=0., q1=1.):
        """Keel and stem post along the centreline."""
        P = [self.p(1, q, 1., o)*[0, 1, 1] for q in np.linspace(q1, 0, nq)]+[self.p(1, 0, t, o)*[0, 1, 1] for t in np.linspace(.9, 0, 6)]
        if self.double:
            P = [self.p(1, 1, t, o)*[0, 1, 1] for t in np.linspace(0, .9, 6)]+P
        tube(P, w, m, 8, 0)
        return P

    def ribs(self, n, r, m, wall, q0=.12, q1=.95, t0=.02, t1=1., k=8):
        for q in np.linspace(q0, q1, n):
            tube([self.p(-1, q, t, -wall-r*.4) for t in np.linspace(t0, t1, k)]+[self.p(1, q, t, -wall-r*.4) for t in np.linspace(t1, t0, k)[1:]], r, m, 5, 0)

    def deck(self, z, m, n=9, q0=.04, q1=.985, wall=.03, nq=16, tones=None, gap=.05, seam='black', t=.0):
        """Tapered planks over a dark bed, z a height or a function of q."""
        zf = z if callable(z) else (lambda q: z)
        Q = np.linspace(q0, q1, nq)
        H = [self.half(q, zf(q), -wall) for q in Q]
        Y = [-self.L/2+self.L*q for q in Q]
        up = [f for i in range(nq-1) for f in ((2*i, 2*i+1, 2*i+3), (2*i, 2*i+3, 2*i+2))]
        emit(np.array([(a*h, y, zf(q)-.004*self.W) for q, h, y in zip(Q, H, Y) for a in (-1, 1)]), up, seam)
        for i in range(n):
            a, b = -1+2*(i+gap)/n, -1+2*(i+1-gap)/n
            emit(np.array([(c*h, y, zf(q)) for q, h, y in zip(Q, H, Y) for c in (a, b)]), up, tones[i % len(tones)] if tones else m, grain='y')

    def names(self, s, q, t, words, h, m, th=.01, o=.01):
        """Lettering on the topsides."""
        with within(self.frame(s, q, t, o)):
            with at(rot=(-90, 0, 0) if s > 0 else (-90, 0, 180)):
                lettering(words, h, m, (0, 0, -h*.4), t=th)

    def frame(self, s, q, t, o=0.):
        """Local +Z leaves the skin, local X runs aft."""
        P = self.p(s, q, t, o)
        dy = self.p(s, q+.03, t, o)-self.p(s, q-.03, t, o)
        dt = self.p(s, q, t+.05, o)-self.p(s, q, max(0, t-.05), o)
        n = np.cross(dy, dt)
        n = n*(1 if n[0]*s > 0 else -1)
        return frame(P, np.cross(np.cross(n, dy), n), n)


def on(f, u, v, off=0.):
    """Point on a sheet function raised along its normal."""
    e = .01
    P = np.asarray(f(u, v), float)
    n = np.cross(np.subtract(f(u+e, v), f(u-e, v)), np.subtract(f(u, v+e), f(u, v-e)))
    return P+n/max(np.linalg.norm(n), 1e-9)*off


def printed(f, shape_, m, off, lift=1):
    """Flat (u, v) polygon, star-shaped about its middle, printed on a sheet function."""
    P = np.asarray(shape_, float)
    c = P.mean(0)
    k = len(P)
    V = [on(f, *c, off)]+[on(f, *(c+(p-c)*.5), off) for p in P]+[on(f, *p, off) for p in P]
    F = [t for i in range(k) for t in ((0, 1+i, 1+(i+1) % k), (1+i, 1+k+i, 1+k+(i+1) % k), (1+i, 1+k+(i+1) % k, 1+(i+1) % k))]
    if (area2(P) > 0) != (off > 0):
        F = [t[::-1] for t in F]
    emit(np.array(V), F, m)


def sailcloth(f, m, nu=10, nv=10, seams=6, edge=.012, rope='rope', t=.008, across=True, reef=0, sm='canvas#b8a888'):
    """Sail from f(u, v) with stitched cloths, a bolt rope and reef points."""
    sheet(f, nu, nv, m, t)
    ring_ = [(u, 0) for u in np.linspace(0, 1, 9)]+[(1, v) for v in np.linspace(0, 1, 9)[1:]]+[(u, 1) for u in np.linspace(1, 0, 9)[1:]]+[(0, v) for v in np.linspace(1, 0, 9)[1:-1]]
    tube([f(*q) for q in ring_], edge, rope, 5, 0, True)
    for k in np.linspace(0, 1, seams+1)[1:-1]:
        tube([f(k, v) if across else f(u, k) for u, v in zip(np.linspace(0, 1, 10), np.linspace(0, 1, 10))], max(edge*.45, t*.75), sm, 4, 0)
    if reef:
        for u in np.linspace(.08, .92, 9):
            P = np.asarray(f(u, reef), float)
            for off in (-1, 1):
                rod(on(f, u, reef, off*edge*.6), on(f, u, reef, off*edge*1.6)-[0, 0, edge*9], edge*.35, rope, seg=4)


def shrouds(base, top, r=.012, rungs=8, m='rope', to=.92):
    """Stays from several feet to one masthead, joined by ratlines."""
    B, T = [np.asarray(b, float) for b in base], np.asarray(top, float)
    for b in B:
        rod(b, T, r, m, seg=5)
    for k in np.linspace(.06, to, rungs):
        tube([b+(T-b)*k for b in (B if len(B) > 2 else (B[0], (B[0]+B[-1])/2-[0, 0, r*2], B[-1]))], r*.6, m, 4, 0)


def lifebuoy(r, w=.28, a='paint#e8602a', b='paint#f2f0ea', at_=(0, 0, 0), rot=(0, 0, 0)):
    """Ring buoy in the XZ plane with four bands and a grab line."""
    with at(*at_, rot):
        torus(r, r*w, m=a, axis='y', seg=28, seg2=9)
        for i in range(4):
            c = i*math.pi/2
            tube([(r*math.cos(c+d), 0, r*math.sin(c+d)) for d in np.linspace(-.17, .17, 5)], r*w*1.06, b, 10, 0)
            c += math.pi/4
            tube([(k*r*math.cos(c+d), -r*w*.4, k*r*math.sin(c+d)) for d, k in ((-.62, 1.24), (0, 1.36), (.62, 1.24))], r*.035, 'rope', 5, 3)


def fender(at_, r=.24, axis='x', rot=(0, 0, 0)):
    """Old tyre hung as a fender."""
    with at(*at_, rot):
        lathe([(r*.62, -r*.24), (r*.80, -r*.34), (r*.96, -r*.28), (r, -r*.10), (r, r*.10), (r*.96, r*.28), (r*.80, r*.34), (r*.62, r*.24), (r*.72, 0), (r*.62, -r*.24)], m='tyre', seg=22, axis=axis, soft=45)


def handrail(P, h, r=.018, m='steel', bars=2, posts=True, n=7):
    """Rail standing on a path."""
    P = [np.asarray(q, float) for q in P]
    for k in range(bars):
        tube([q+[0, 0, h*(k+1)/bars] for q in P], r if k == bars-1 else r*.7, m, n, 0)
    if posts:
        for q in P:
            rod(q, q+[0, 0, h], r*.9, m, seg=n)


def outboard(h=1., c='gloss#1d1f24', band='gloss#c8302a', name='motor', at_=(0, 0, 0)):
    """Outboard motor hanging from its clamp, with a turning propeller."""
    with node(name, *at_):
        with at(s=h):
            sculpt([slab((0, .16, .28), (.17, .27, .20), .11), slab((0, .22, .06), (.15, .22, .06), .05)], .06, .024, c.split('#')[0], tol=.0016, base='#'+c.split('#')[1])
            loft([[(x*1.0, y, z) for x, y in rrect(.352, .55, .11, 4, 0, .16)] for z in (.10, .135)], band)
            for s in sides():
                vent(.16, .05, 3, (s*.165, .22, .36), rot=(0, 0, s*90), d=.012)
            loft([[(a*w, y0+(y1-y0)*b, z) for a, b in ((0, 0), (1, .25), (1, .75), (0, 1), (-1, .75), (-1, .25))] for z, w, y0, y1 in ((.04, .085, .04, .38), (-.30, .060, .08, .34), (-.62, .045, .10, .34))], 'gunmetal', soft=40)
            extr([(-.02, -.60), (.44, -.60), (.46, -.635), (-.02, -.635)], .17, m='gunmetal', plane='yz', b=.006)
            lathe([(0, -.24), (.035, -.21), (.062, -.10), (.066, .06), (.050, .17), (0, .17)], (0, .20, -.80), 'gunmetal', 20, (-90, 0, 0), sm=2)
            extr([(.12, -.60), (.32, -.60), (.28, -.86), (.17, -.86)], .035, m='gunmetal', plane='yz', b=.010)
            extr([(.12, -.84), (.27, -.84), (.24, -1.02), (.18, -1.02)], .022, m='gunmetal', plane='yz', b=.006)
            box(.20, .07, .30, (0, -.02, -.20), 'darksteel', b=.016)
            for s in sides():
                box(.045, .11, .24, (s*.075, -.075, -.10), 'darksteel', b=.012)
                rod((s*.075, -.13, -.02), (s*.075, -.20, -.02), .010, 'steel')
                beam((s*.075, -.20, -.055), (s*.075, -.20, .015), .010, .014, 'steel')
            with node(name+'_propeller', 0, .40, -.80):
                lathe([(0, -.02), (.05, -.02), (.044, .10), (.02, .13), (0, .13)], m='steel', seg=16, rot=(-90, 0, 0))
                for i in ring(3, 0, 0, 'y'):
                    sheet(lambda u, v: (.085*(u-.5)*2*math.sin(math.pi*min(1, .22+.70*v))**.7, .03+.05*(u-.5)*2*(1-.4*v), .03+.135*v), 5, 6, 'steel', .008)


def ironball(p, r, m='blackiron'):
    ball(r, p, m, seg=12, rows=8)


def cannon(L=1.2, at_=(0, 0, 0), rot=(0, 0, 0), m='blackiron', carriage='oak', seg=26):
    """Ship's gun pointing -Y, trunnions at the origin, on a wheeled truck."""
    k = L
    with at(*at_, rot):
        P = ((0, -.40), (.030, -.395), (.040, -.37), (.026, -.345), (.030, -.33), (.105, -.30), (.112, -.28), (.104, -.265), (.100, -.05), (.108, -.04), (.108, -.02), (.090, 0), (.078, .30), (.086, .31), (.086, .33), (.072, .34), (.066, .52), (.088, .57), (.086, .60), (.050, .60), (.046, .45), (0, .45))
        lathe([(r*k, z*k) for r, z in (P if carriage else P[11:-2]+((0, .56),))], m=m, seg=seg, rot=(90, 0, 0))
        rod((-k*.14, 0, 0), (k*.14, 0, 0), k*.030, m)
        if carriage:
            for s in sides():
                extr([(k*a, k*b) for a, b in ((-.18, -.20), (.36, -.20), (.36, -.12), (.24, -.12), (.24, -.07), (.12, -.07), (.12, -.02), (.04, -.02), (.03, .0), (-.03, .0), (-.04, -.02), (-.18, -.02))], k*.045, (s*k*.115, 0, 0), carriage, 'yz', b=k*.006)
                for y in (-.12, .28):
                    lathe([(0, -k*.022), (k*.060, -k*.022), (k*.064, 0), (k*.060, k*.022), (0, k*.022)], (s*k*.165, k*y, -k*.20), 'walnut', 16, axis='x')
            box(k*.20, k*.42, k*.035, (0, k*.08, -k*.16), carriage, b=k*.006)


def foil_(t, n=7):
    """Upright foil section as (half thickness side, chord share) pairs."""
    f = foil(t, n)
    return [(z, x) for x, z in f]


# ---- toned surfaces, for food, creatures and ground ---------------------------------------------------
LETTERS = dict(GLYPH, **{'6': '46160501103041423303', '8': '031405163645341403011030413334', '9': '433313040516364541301001', '.': '2021', ':': '2122 2425', '/': '0046'})


def lettering(words, h, m='white', at_=(0, 0, 0), rot=(0, 0, 0), w=None, t=0.):
    """Lettering facing -Y with its foot at at_. t = 0 prints it flat, one quad a stroke."""
    k, w = h/6, w or h*.16
    adv = {'I': 2.6, ' ': 3., '1': 4., '!': 2.6, '.': 2.4, ':': 2.4, 'M': 6.2, 'W': 6.2}
    x = -sum(adv.get(c, 5.6) for c in words)*k/2
    V, F = [], []
    with at(*at_, rot=rot):
        for c in words:
            a = adv.get(c, 5.6)*k
            for st in LETTERS.get(c, '').split():
                p = [(int(st[i])*k+x+(a-4*k)/2, int(st[i+1])*k) for i in range(0, len(st)-1, 2)]
                for q, r in zip(p, p[1:]):
                    d = np.subtract(r, q)
                    e = d/max(np.linalg.norm(d), 1e-9)*w*.5
                    if t:
                        beam((q[0]-e[0], 0, q[1]-e[1]), (r[0]+e[0], 0, r[1]+e[1]), w, t, m, (0, -1, 0))
                        continue
                    o = np.array([-e[1], e[0]])
                    j = len(V)
                    V += [(*(u_), 0) for u_ in (np.subtract(q, e)-o, np.add(r, e)-o, np.add(r, e)+o, np.subtract(q, e)+o)]
                    F += [(j, j+1, j+2), (j, j+2, j+3)]
            x += a
        if V:
            V = np.array(V)
            emit(np.c_[V[:, 0], V[:, 2], V[:, 1]], F, m)


def blend(a, b, k):
    """Colour between two hex colours, linear."""
    k = min(1., max(0., float(k)))
    a, b = [lin(c) if isinstance(c, str) else np.asarray(c) for c in (a, b)]
    return a*(1-k)+b*k


def toned(f, nu, nv, m, tone, soft=70, flip=False, loop=False, us=None, vs=None):
    """Surface f(u, v) coloured point by point with tone(u, v). loop joins u = 0 and u = 1."""
    U = us if us is not None else np.linspace(0, 1, nu+1)[:-1] if loop else np.linspace(0, 1, nu+1)
    Vs = np.linspace(0, 1, nv+1) if vs is None else vs
    w, h = len(U), len(Vs)
    P = np.array([f(u, v) for v in Vs for u in U], float)
    T = np.array([tone(u, v) for v in Vs for u in U], float)
    F = []
    for j in range(h-1):
        for i in range(w if loop else w-1):
            a, b, c, d = j*w+i, j*w+(i+1) % w, (j+1)*w+(i+1) % w, (j+1)*w+i
            F += [(a, b, c), (a, c, d)]
    F = np.array(F)
    return emit(P, F[:, ::-1] if flip else F, m+('' if '#' in m else '#ffffff'), soft=soft, tint=np.clip(T, 0, 1))


def sweep(P, R, m, tone=None, n=16, sm=0, flat=1., soft=75, spin=0., up=(0, 0, 1), closed=False):
    """Skin along a path with radius R(t, a) and colour tone(t, a); a runs 0..2 pi from the side over the top."""
    P = spline(P, sm, closed) if sm else np.asarray(P, float)
    k = len(P)
    D = np.gradient(P, axis=0)
    if closed:
        D = np.roll(P, -1, 0)-np.roll(P, 1, 0)
    D /= np.maximum(np.linalg.norm(D, axis=1), 1e-9)[:, None]
    A = np.arange(n)*TAU/n
    V, T = [], []
    X = np.cross(D[0], up)
    if np.linalg.norm(X) < 1e-3:
        X = np.cross(D[0], (1, 0, 0))
    for i in range(k):
        X = X-D[i]*(X @ D[i])
        X /= np.linalg.norm(X)
        Z = np.cross(X, D[i])
        t = i/(k-1 if not closed else k)
        for a in A:
            r = R(t, a) if callable(R) else float(np.interp(t, np.linspace(0, 1, len(R)), R)) if np.ndim(R) else R
            b = a+spin*t
            V.append(P[i]+X*math.cos(b)*r+Z*math.sin(b)*r*flat)
            if tone:
                T.append(tone(t, a))
    F = [f for i in range(k if closed else k-1) for j in range(n) for f in ((i*n+j, i*n+(j+1) % n, ((i+1) % k)*n+(j+1) % n), (i*n+j, ((i+1) % k)*n+(j+1) % n, ((i+1) % k)*n+j))]
    if not closed:
        V += [P[0], P[-1]]
        if tone:
            T += [tone(0, 0), tone(1, 0)]
        F += [f for j in range(n) for f in ((k*n, (j+1) % n, j), (k*n+1, (k-1)*n+j, (k-1)*n+(j+1) % n))]
    V, F = np.array(V), np.array(F)
    a, b, c = V[F].transpose(1, 0, 2)
    if np.einsum('ij,ij->i', a-V.mean(0), np.cross(b-V.mean(0), c-V.mean(0))).sum() < 0:
        F = F[:, ::-1]
    return emit(V, F, m+('#ffffff' if tone and '#' not in m else ''), soft=soft, tint=np.clip(np.array(T), 0, 1) if tone else None)


def pill(p, d, l, r, m, seg=6):
    """Small capsule, for sprinkles, seeds and grains."""
    d = np.asarray(d, float)
    d = d/np.linalg.norm(d)
    with within(frame(p, np.cross(d, (.3, .5, .81)), d)):
        lathe([(0, -l/2), (r*.75, -l/2+r*.35), (r, -l/2+r), (r, l/2-r), (r*.75, l/2-r*.35), (0, l/2)], m=m, seg=seg, soft=80)


def bumps(p, f, k=3, seed=0):
    """Smooth noise of about -1..1 at frequency f."""
    p = np.asarray(p, float)
    g = np.random.default_rng(seed+71)
    s, a = 0., 1.
    for _ in range(k):
        d = g.normal(size=(3, 3))
        d /= np.linalg.norm(d, axis=1)[:, None]
        q = p @ (d.T*f)+g.uniform(0, TAU, 3)
        s = s+a*np.sin(q).sum(-1)/3
        a, f = a*.55, f*2.1
    return s/1.4


# ---- towers and rock
def facet(a, n):
    """How far a regular n-gon with corners at radius 1 reaches at angle a; n = 0 is a circle."""
    return math.cos(math.pi/n)/math.cos(a % (TAU/n)-math.pi/n) if n else 1.


def masonry(r0, r1, z0, z1, rows, n, tones=('#8d8a83', '#a39e92', '#77746c'), m='stone', ns=0, gap=.014, rough=.02, holes=(), seed=1, dirt=.35, arc=(0, 360)):
    """Courses of separate dressed blocks round a tower, tapering from r0 to r1. holes are (degrees, half width, z0, z1)
    openings; ns = 0 is round, else the number of straight sides."""
    g = np.random.default_rng(seed)
    full = arc[1]-arc[0] >= 360
    V, F, T = [], [], []
    H = g.uniform(.86, 1.14, rows)
    H = np.r_[0, np.cumsum(H)/H.sum()]*(z1-z0)+z0
    for i in range(rows):
        lo, hi = H[i]+gap/2, H[i+1]-gap/2
        w = np.ones(n) if ns else g.uniform(.75, 1.25, n)
        A = math.radians(arc[0])+math.radians(arc[1]-arc[0])*(np.r_[0, np.cumsum(w)/w.sum()])+(math.pi/n*(i % 2) if full else 0)
        for j in range(n):
            a0, a1 = A[j], A[j+1]
            mid = math.degrees((a0+a1)/2)
            rz = lambda z: r0+(r1-r0)*(z-z0)/(z1-z0)
            r = rz((lo+hi)/2)
            l, h = lo, hi
            out = False
            for q, hw, b, t in holes:
                d = math.radians((mid-q+180) % 360-180)*r
                half = (a1-a0)*r/2
                if h > b and l < t and abs(d) < hw+half:
                    if abs(d)+.3*half < hw:
                        out = True
                    elif d > 0:
                        a0 = max(a0, math.radians(q)+hw/r+(round((mid-q)/360)*TAU))
                    else:
                        a1 = min(a1, math.radians(q)-hw/r+(round((mid-q)/360)*TAU))
            if out or (a1-a0)*r < gap*2:
                continue
            e = gap/2/r
            a0, a1 = a0+e, a1-e
            j_ = g.uniform(-.5, 1)*rough
            b = min(.022, (h-l)*.16)
            k = len(V)
            tone = blend(tones[g.integers(len(tones))], tones[g.integers(len(tones))], g.uniform())*g.uniform(.86, 1.1)
            for inn, dr in ((0, -.05), (0, j_-b*.6), (1, j_+.006)):
                for z in (l+b*inn, h-b*inn):
                    for a in (a0+b*inn/r, (a0+a1)/2, a1-b*inn/r):
                        R = rz(z)*facet(a, ns)+dr
                        V.append((R*math.cos(a), R*math.sin(a), z))
                        T.append(tone*(1-dirt*math.exp(-(z-z0)/max(.01, (z1-z0)*.22)))*(1 if inn else .8))
            loop = (0, 1, 2, 5, 4, 3)
            for s in (0, 6):
                for x, y in zip(loop, loop[1:]+loop[:1]):
                    F += [(k+s+x, k+s+y, k+s+6+y), (k+s+x, k+s+6+y, k+s+6+x)]
            t = k+12
            F += [(t, t+1, t+4), (t, t+4, t+3), (t+1, t+2, t+5), (t+1, t+5, t+4)]
    emit(np.array(V), np.array(F), m+'#ffffff', soft=32, tint=np.clip(np.array(T), 0, 1))


def shingles(r0, z0, r1, z1, rows, w, tones=('#7a3a2a', '#8e4632', '#66301f'), m='wood~.5', ns=0, t=.03, seed=1, arc=(0, 360)):
    """Overlapping hand-split shingles over a cone or pyramid roof."""
    g = np.random.default_rng(seed)
    V, F, T = [], [], []
    L = math.hypot(r0-r1, z1-z0)
    out = np.array([(z1-z0)/L, (r0-r1)/L])
    for i in range(rows):
        u0, u1 = i/rows, min(1, (i+1.45)/rows)
        rr = lambda u: r0+(r1-r0)*u
        n = max(5, round(math.radians(arc[1]-arc[0])*rr(u0)/w))
        if ns:
            n = max(ns, round(n/ns)*ns)
        for j in range(n):
            s = math.radians(arc[1]-arc[0])/n
            a0 = math.radians(arc[0])+(j+(0 if ns else .5*(i % 2)+g.uniform(-.08, .08)))*s
            a1 = a0+s*.95
            d = g.uniform(-.12, .1)/rows
            tone = blend(tones[g.integers(len(tones))], tones[g.integers(len(tones))], g.uniform())*g.uniform(.82, 1.12)
            k = len(V)
            for u, lift in ((u0+d, t*1.1), (u1, .004)):
                for a in (a0, a1):
                    for q in (lift, lift-t):
                        R = rr(u)*facet(a, ns)+out[0]*q
                        V.append((R*math.cos(a), R*math.sin(a), z0+(z1-z0)*u+out[1]*q))
                        T.append(tone*(.72 if u == u0+d else 1.))
            # 0/1 low left top/bottom, 2/3 low right, 4/5 high left, 6/7 high right
            F += [(k, k+2, k+6), (k, k+6, k+4), (k+1, k+3, k+2), (k+1, k+2, k), (k+1, k, k+4), (k+1, k+4, k+5), (k+2, k+3, k+7), (k+2, k+7, k+6)]
    emit(np.array(V), np.array(F), m+'#ffffff', soft=20, tint=np.clip(np.array(T), 0, 1))


def crown(r, z, n=10, m='stone', tones=('#8d8a83', '#a39e92', '#77746c'), h=.34, ns=0, out=.16, deck='oak', seed=5):
    """Corbelled battlement with a boarded floor. Returns the height of the floor."""
    for i in ring(n*2, r-.02):
        extr([(-.12, -.02), (out*.35, .10), (out*.55, .11), (out+.01, .24), (-.12, .24)], .11, (0, 0, z), m+tones[2], b=.012)
    masonry(r+out, r+out, z+.24, z+.44, 1, n*2, tones, m, ns, seed=seed, dirt=0, rough=.01)
    R = r+out
    cyl(R-.03, .17, (0, 0, z+.24), m+tones[2], seg=max(24, n*3), b=0)
    lim = R-.17
    for i in range(9):
        x = -lim+(i+.5)*2*lim/9
        l = 2*math.sqrt(max(.01, lim**2-(abs(x)+lim/18)**2))
        box(2*lim/9-.012, l, .035, (x, 0, z+.405), deck, b=.004)
    g = np.random.default_rng(seed)
    w = TAU*R/n*.56
    for i in ring(n, R-.09, 180/n):
        box(.20, w, h, (0, 0, z+.44), m+tones[g.integers(2)], b=.02)
        extr([(-.13, 0), (.13, 0), (.13, .03), (0, .085), (-.13, .03)], w*1.12, (0, 0, z+.44+h), m+tones[2], b=.01)
    return z+.44


def torch(at_, h=.5, k=1., rot=(0, 0, 0)):
    """Iron wall torch leaning out towards -Y."""
    with at(*at_, rot, k):
        box(.09, .025, .16, (0, 0, -.02), 'blackiron', b=.005)
        tube([(0, 0, .02), (0, -.10, -.01), (0, -.16, .06)], .014, 'blackiron', 7)
        with at(0, -.16, 0, (10, 0, 0)):
            lathe([(0, -.16), (.018, -.16), (.026, .10), (.045, .16), (.040, .20), (0, .20)], m='walnut', seg=12)
            for z in (.06, .15):
                torus(.040 if z > .1 else .030, .007, (0, 0, z), 'blackiron', seg=16, seg2=5)
            ball(.042, (0, 0, .20), 'glow#ff9a3a*1.4', seg=10, rows=6)
            flame(h*.7, h*.16, (0, 0, .19), 4)


def crag(scale, amp, seed=0, stretch=(1, 1, 1), crack=.35):
    """Broken-rock relief for sculpt: tilted facets with dark joints between them."""
    from scipy.spatial import cKDTree
    st = np.asarray(stretch, float)

    def f(P):
        Q = np.asarray(P, float).reshape(-1, 3)/(scale*st)
        lo, hi = np.floor(Q.min(0)).astype(int)-1, np.ceil(Q.max(0)).astype(int)+2
        # one seed point per unit cell, the same whatever part of the rock is asked for
        I = np.stack(np.meshgrid(*[np.arange(a, b) for a, b in zip(lo, hi)], indexing='ij'), -1).reshape(-1, 3)
        h = lambda k: np.modf(np.abs(np.sin(I @ np.array([12.9898, 78.233, 37.719])+k*4.1414+seed)*43758.5453))[0]
        C = I+np.c_[h(1), h(2), h(3)]*.86+.07
        N = np.c_[h(4), h(5), h(6)]*2-1
        d, j = cKDTree(C).query(Q, k=2)
        a = ((Q-C[j[:, 0]])*N[j[:, 0]]).sum(1)*.9+h(7)[j[:, 0]]-.5
        b = ((Q-C[j[:, 1]])*N[j[:, 1]]).sum(1)*.9+h(7)[j[:, 1]]-.5
        e = d[:, 1]-d[:, 0]
        w = .5*np.clip(1-e/.10, 0, 1)
        return ((a*(1-w)+b*w)-crack*np.exp(-(e/.055)**2)).reshape(np.shape(P)[:-1])*amp
    return f


def beds(h, amp, seed=0, tilt=(0, 0), wob=.25):
    """Layered-rock relief: ledges of uneven thickness, some hard and some worn back."""
    g = np.random.default_rng(seed)
    T = np.r_[0, np.cumsum(g.uniform(.4, 1.6, 80))]*h-8*h
    R = g.uniform(-1, 1, 82)

    def f(P):
        Q = np.asarray(P, float).reshape(-1, 3)
        z = Q[:, 2]+Q[:, 0]*tilt[0]+Q[:, 1]*tilt[1]+wob*h*waves(Q, 1.6/max(h, .2), seed+3)
        i = np.clip(np.searchsorted(T, z), 1, 79)
        t = (z-T[i-1])/(T[i]-T[i-1])
        return (R[i]*amp+amp*.55*np.sin(np.pi*np.clip(t, 0, 1))**.5-amp*.4).reshape(np.shape(P)[:-1])
    f.layer = lambda P: np.clip(np.searchsorted(T, P[:, 2]+P[:, 0]*tilt[0]+P[:, 1]*tilt[1]+wob*h*waves(P, 1.6/max(h, .2), seed+3)), 1, 79)
    return f


def both(*fs):
    return lambda P: sum(f(P) for f in fs)


def rocktone(tones, seed=1, freq=1.2, dirt=None, low=0., top=1., streak=0.):
    """Colour for sculpted stone: patches of several tones, dark run-off streaks and soil towards the ground."""
    C = np.array([lin(c) for c in tones])

    def f(P):
        a = np.clip(.5+.55*waves(P, freq*2.2, seed), 0, .999)*(len(C)-1)
        i = a.astype(int)
        t = (a-i)[:, None]
        q = C[i]*(1-t)+C[np.minimum(i+1, len(C)-1)]*t
        q = q*(1+.16*waves(P, freq*9, seed+1))[:, None]
        if streak:
            q = q*(1-streak*np.clip(waves(P*[1, 1, .08], freq*7, seed+2), 0, 1))[:, None]
        if dirt:
            k = np.clip(1-(P[:, 2]-low)/max(1e-6, top-low)+.35*waves(P, freq*4, seed+4), 0, 1)[:, None]
            q = q*(1-k*.8)+np.array(lin(dirt))*k*.8
        return q
    return f


def ground(f, nu, nv, tone, m='soil', loop=False, skirt=None):
    """Terrain from f(u, v) with a colour for each point from tone(P, u, v); skirt closes the rim down to that height."""
    g = (lambda u, v: f(u, v)) if skirt is None else (lambda u, v: f(u, v) if v <= 1 else (*f(u, 1)[:2], skirt))
    vs = np.linspace(0, 1, nv+1) if skirt is None else np.r_[np.linspace(0, 1, nv+1), 1.05]
    return toned(g, nu, nv, m, lambda u, v: tone(np.array(g(u, v)), u, min(v, 1)), loop=loop, vs=vs)


def icespike(r, h, p, rot, m, g, n=6):
    """Ice prism with uneven sides and a skewed point."""
    a = np.arange(n)*TAU/n+g.uniform(-.25, .25, n)
    k = g.uniform(.82, 1.12, n)
    b = np.c_[np.cos(a)*k, np.sin(a)*k]*r
    hull(np.vstack([np.c_[b*.72, np.zeros(n)], np.c_[b, h*g.uniform(.60, .80, n)], [[*g.uniform(-.2, .2, 2)*r, h]]]), m, p, rot)


_moss = moss


def moss(r, p, s=(1, 1, .22), tint=('#4a6426', '#9ab04a')):  # noqa: F811
    """The shared moss, shown only the ground it can reach: the same cushion, far sooner on a big rock."""
    M = S.stack[-1]
    o = (M @ [*p, 1])[:3]
    R = r*float(np.linalg.norm(M[:3, 0]))*max(s[:2])*1.45
    parts, near = S.parts, []
    for q in parts:
        if q.uv is None:
            T = q.V[q.F][:, :, :2]
            k = ((T.max(1) >= o[:2]-R) & (T.min(1) <= o[:2]+R)).all(1)
            if k.any():
                c = Part()
                c.V, c.F, c.uv = q.V, q.F[k], None
                near.append(c)
    S.parts, n = near, len(near)
    try:
        out = _moss(r, p, s, tint)
        new = S.parts[n:]
    finally:
        S.parts = parts
    S.parts += new
    return out
