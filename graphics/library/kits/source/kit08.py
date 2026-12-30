"""Sculpting, plumage, rope and joinery helpers for batch 8, built on the shared kit."""
import contextlib

import numpy as np

from families import *  # noqa: F401,F403
from families import GLYPH as _G
from shapes import S


GLYPH = dict(_G, A='0026 4026 1232')


# ---- tone ------------------------------------------------------------------------------------
def shade(p, c):
    """Multiply a part's vertex colour by c, one colour or one per vertex."""
    t = p.tint if isinstance(p.tint, np.ndarray) else np.ones((len(p.V), 3))
    p.tint = np.clip(t*c, 0, 1)
    return p


@contextlib.contextmanager
def tone(amount=.25, hue=.05):
    """Give every part made inside its own slightly darker, slightly shifted tone, like boards from different trees."""
    n = len(S.parts)
    yield
    g = np.random.default_rng(len(S.parts)*7+n)
    for p in S.parts[n:]:
        if not isinstance(p.tint, tuple):
            shade(p, (1-amount*g.random())*(1-hue*g.random(3)))


@contextlib.contextmanager
def grime(z0, z1, dark=.55, colour=(1, .94, .86)):
    """Darken what is made inside towards height z0, clean from z1 up."""
    n = len(S.parts)
    yield
    for p in S.parts[n:]:
        if not isinstance(p.tint, tuple):
            k = np.clip((p.V[:, 2]-z0)/(z1-z0), 0, 1)[:, None]
            shade(p, (dark+(1-dark)*k)*(np.asarray(colour)*(1-k)+k))


def mottle(p, amount=.25, freq=6., seed=3, colour=(1, 1, 1)):
    """Break up a part's colour with soft noise. Needs enough vertices to show."""
    k = np.clip(.5+.6*waves(p.V, freq, seed), 0, 1)[:, None]
    return shade(p, 1-amount*k*(1.25-.75*np.asarray(colour)))


# ---- sculpting -------------------------------------------------------------------------------
def C(a, b, ra, rb=None, col=None, k=None):
    """Round cone from a to b."""
    return dict(t='c', a=a, b=b, r=(ra, ra if rb is None else rb), col=col, k=k)


def E(c, r, col=None, k=None, rot=None):
    """Ellipsoid by centre and radii."""
    return dict(t='e', a=c, r=(r,)*3 if np.isscalar(r) else r, col=col, k=k, rot=rot)


def L(pts, r, col=None, k=None, sm=4):
    """Limb along a curve with radii spread over it."""
    return dict(t='l', a=spline(pts, sm), r=np.atleast_1d(r).astype(float), col=col, k=k)


def B(c, s, r=.01, col=None, k=None, rot=None):
    """Rounded box by centre and full size."""
    return dict(t='b', a=c, r=s, rd=r, col=col, k=k, rot=rot)


def cut(q, k=None):
    """Turn a primitive into a carving tool."""
    return dict(q, cut=True, k=q['k'] if k is None else k)


def mir(*qs):
    """The primitives and their mirror images across x = 0."""
    out = []
    for q in qs:
        out.append(q)
        w = dict(q)
        w['a'] = np.asarray(q['a'], float)*[-1, 1, 1]
        if 'b' in q:
            w['b'] = np.asarray(q['b'], float)*[-1, 1, 1]
        if q.get('rot') is not None:
            x, y, z = q['rot']
            w['rot'] = (x, -y, -z)
        out.append(w)
    return out


def _dist(P, q):
    a = np.asarray(q['a'], float)
    if q['t'] in 'eb':
        d = P-a
        if q.get('rot') is not None:
            d = d @ rotm(q['rot'])
        s = np.asarray(q['r'], float)
        if q['t'] == 'e':
            e = np.linalg.norm(d/s, axis=-1)
            return e*(e-1)/np.maximum(np.linalg.norm(d/(s*s), axis=-1), 1e-6)
        w = np.abs(d)-s/2+q['rd']
        return np.linalg.norm(np.maximum(w, 0), axis=-1)+np.minimum(w.max(-1), 0)-q['rd']
    if q['t'] == 'c':
        A, R = np.array([a, np.asarray(q['b'], float)]), np.array(q['r'], float)
    else:
        A = a
        R = np.interp(np.linspace(0, 1, len(A)), np.linspace(0, 1, len(q['r'])), q['r'])
    best = None
    for i in range(len(A)-1):
        d = A[i+1]-A[i]
        t = np.clip(((P-A[i]) @ d)/max(d @ d, 1e-12), 0, 1)
        f = np.linalg.norm(P-A[i]-t[..., None]*d, axis=-1)-(R[i]+(R[i+1]-R[i])*t)
        best = f if best is None else np.minimum(best, f)
    return best


def _field(P, prims, k0, colour=False):
    f, c = None, None
    for q in prims:
        d = _dist(P, q)
        k = max(k0 if q['k'] is None else q['k'], 1e-6)
        col = lin(q['col']) if q['col'] else None
        if f is None:
            f = d
            c = np.ones(P.shape)*(1 if col is None else col) if colour else None
            continue
        if q.get('cut'):
            h = np.clip(.5-.5*(f+d)/k, 0, 1)
            f = f*(1-h)-d*h+k*h*(1-h)
        else:
            h = np.clip(.5+.5*(f-d)/k, 0, 1)
            f = f*(1-h)+d*h-k*h*(1-h)
        if colour and col is not None:
            c += (col-c)*np.clip(h*1.0, 0, 1)[..., None]
    return f, c


_DONE = {}  # skins already worked out for this model: the leaner passes ask for the same ones again


def sculpt(prims, k=.05, res=90, m='skin#ffffff', at_=(0, 0, 0), rot=(0, 0, 0), relief=None, paint=None, tol=.12, soft=75, clip=None):
    """Sculpt one skin by blending primitives in order; each may carve, and carries its own blend width and colour.

    relief(P, N) moves the skin along its normal and paint(P, N, C) returns its vertex colour, both in local metres.
    Flat areas are thinned to tol grid cells. Returns the skin's local vertices, triangles and normals.
    """
    import manifold3d as mf
    from skimage.measure import marching_cubes
    res, tol = int(res/min(S.lean, 2)**.3), tol*min(S.lean, 2)  # thinner when the model must save triangles
    key = repr(prims), k, res, tol, S.count, S.size > 0, [f.__code__.co_code if f else 0 for f in (relief, paint)].__repr__()
    if key in _DONE:
        V, F, N, T = _DONE[key]
        emit(V, F, m, at_, rot, soft=soft, tint=T)
        return _DONE[key]
    pts = []
    for q in prims:
        if q.get('cut'):
            continue
        a = np.asarray(q['a'], float)
        if q['t'] in 'eb':
            r = np.linalg.norm(q['r'])/(1 if q['t'] == 'e' else 2) if q.get('rot') is not None else np.asarray(q['r'], float)/(1 if q['t'] == 'e' else 2)
            pts += [a-r, a+r]
        else:
            r = max(q['r'])
            for p in (np.vstack([a, q['b']]) if q['t'] == 'c' else a):
                pts += [p-r, p+r]
    if not S.size:
        res = max(24, res//3)  # the first pass only measures
    lo, hi = np.min(pts, 0)-k*.6, np.max(pts, 0)+k*.6
    if clip is not None:
        lo = np.maximum(lo, clip[0])
        hi = np.minimum(hi, clip[1])
    h = float(np.max(hi-lo))/res
    dims = np.ceil((hi-lo)/h).astype(int)+1
    # only work out the field near the skin: a coarse grid says where that is
    J = 4
    m3 = np.ceil(dims/J).astype(int)
    c0 = np.stack(np.meshgrid(*[lo[i]+(np.arange(m3[i])*J+(J-1)/2)*h for i in range(3)], indexing='ij'), -1)
    fc = _field(c0.reshape(-1, 3), prims, k)[0].reshape(m3)
    big = np.kron(fc, np.ones((J, J, J)))[:dims[0], :dims[1], :dims[2]]
    f = big.copy()
    on = np.nonzero(np.abs(big) < J*h*2.2)
    f[on] = _field(np.stack([lo[i]+on[i]*h for i in range(3)], -1), prims, k)[0]
    V, F, _, _ = marching_cubes(np.pad(f, 1, constant_values=h), 0, spacing=(h, h, h))
    V = V-h+lo

    def normals(V, F):
        a, b, c = V[F].transpose(1, 0, 2)
        n = np.cross(b-a, c-a)
        N = np.stack([np.bincount(F.reshape(-1), np.repeat(n[:, j], 3), len(V)) for j in range(3)], 1)
        return N/np.maximum(np.linalg.norm(N, axis=1), 1e-12)[:, None]
    a, b, c = V[F].transpose(1, 0, 2)
    if np.einsum('ij,ij->i', a, np.cross(b, c)).sum() < 0:
        F = F[:, ::-1]
    if relief:
        V = V+normals(V, F)*np.asarray(relief(V, normals(V, F)))[:, None]
    s = mf.Manifold(mf.Mesh64(V.astype(float), F.astype(np.uint64)))
    if s.status() == mf.Error.NoError and tol:
        g = s.simplify(tol*h).to_mesh64()
        V, F = np.asarray(g.vert_properties)[:, :3], np.asarray(g.tri_verts).astype(int)
    N = normals(V, F)
    T = _field(V, prims, k, True)[1]
    if paint:
        T = np.clip(paint(V, N, T), 0, 1)
    emit(V, F, m, at_, rot, soft=soft, tint=T)
    if S.size:
        _DONE[key] = V, F, N, T
    return V, F, N, T


def ripple(P, freq, seed=1, stretch=(1, 1, 1), n=5):
    return waves(np.asarray(P)*np.asarray(stretch, float), freq, seed, n)


def folds(axis=2, freq=9., depth=.006, seed=4):
    """Relief for cloth: long soft creases that run along an axis."""
    s = np.ones(3)
    s[axis] = .22
    return lambda P, N: depth*(1-np.abs(np.clip(ripple(P, freq, seed, s), -1, 1))*1.6)


def sample(V, F, n, seed=5, where=None):
    """n random spots on a skin: positions, triangle ids and barycentric weights."""
    g = np.random.default_rng(seed)
    a, b, c = V[F].transpose(1, 0, 2)
    w = np.linalg.norm(np.cross(b-a, c-a), axis=1)
    if where is not None:
        w = w*np.maximum(where((a+b+c)/3), 0)
    i = np.sort(g.choice(len(F), n, p=w/w.sum()))
    u = g.random((n, 2))
    u = np.where(u.sum(1)[:, None] > 1, 1-u, u)
    q = np.c_[1-u.sum(1), u]
    return (V[F[i]]*q[..., None]).sum(1), i, q


def hairs(skin, n, length, width, flow, lift=.25, m='fur#ffffff', seed=5, where=None, curl=.0, tips=1.25, at_=(0, 0, 0), rot=(0, 0, 0), scale=None, root=.62):
    """Lay n tapering tufts over a skin from sculpt(). flow(P) gives the direction they are combed in."""
    V, F, N, T = skin
    n = int(n*1.7/min(S.lean, 4)**.5)
    P, i, q = sample(V, F, n, seed, where)
    nn = (N[F[i]]*q[..., None]).sum(1)
    nn /= np.maximum(np.linalg.norm(nn, axis=1), 1e-9)[:, None]
    col = (T[F[i]]*q[..., None]).sum(1)
    g = np.random.default_rng(seed+1)
    d = np.asarray(flow(P), float)*np.ones((n, 3))+g.normal(0, .22, (n, 3))
    d -= nn*(d*nn).sum(1)[:, None]
    d /= np.maximum(np.linalg.norm(d, axis=1), 1e-9)[:, None]
    l = length*g.uniform(.7, 1.2, n)*(1 if scale is None else scale(P))
    w = np.maximum(width*1.5, l*.42)
    U = d*(1-lift)+nn*lift
    U /= np.linalg.norm(U, axis=1)[:, None]
    s = np.cross(U, nn)
    s /= np.maximum(np.linalg.norm(s, axis=1), 1e-9)[:, None]
    j = g.uniform(.86, 1.08, n)[:, None]
    X, uv, nr, c = [], [], [], []
    for t in (0, .5, 1):
        q = P+nn*(l*.03)[:, None]+U*(l*t)[:, None]-nn*(l*lift*(.5+curl)*t*t)[:, None]
        for e in (-.5, .5):
            X.append(q+s*(w*e)[:, None])
            uv.append(np.tile([e+.5, 1-t], (n, 1)))
            nr.append(nn+d*.25*t+s*e*.35)
            c.append(col*j*(max(root, .93)+(tips-max(root, .93))*t))
    st = lambda q: np.stack(q, 1).reshape(n*6, -1)
    F = np.vstack([np.arange(n)[:, None]*6+q for q in ((0, 1, 3), (0, 3, 2), (2, 3, 5), (2, 5, 4))])
    return emit(st(X), F, 'furs', at_, rot, tint=np.clip(st(c), 0, 1), uv=st(uv), nrm=st(nr))


# ---- people ----------------------------------------------------------------------------------
def head(c, h=.23, sk='#d9a07a', eye='#3a5a6a', brow='#3a2618', rot=(0, 0, 0), age=0., fem=0., ears=1., nose=1., jaw=1., lip='#b06a5c', lid=1., neck=.055, res=104, smile=0.):
    """Sculpted human head by its centre, h tall, facing -Y, with lidded eyes, ears, nose, lips and brows."""
    u = h/.23
    x, y, z = c
    dk = '#%02x%02x%02x' % tuple(int(int(sk[i:i+2], 16)*q) for i, q in ((1, .84), (3, .7), (5, .66)))
    with at(x, y, z, rot, u):
        J = .001*(1-fem)
        P = [E((0, .014, .03), (.074, .09, .084), sk), E((0, -.02, -.022), (.06, .062, .07), sk, .03),
             C((0, -.055, -.083), (0, -.04, -.07), (.021-.004*fem)*jaw, .03, sk, .03)]
        P += mir(C((.052*jaw-.004*fem, .012, -.04), (.018, -.052, -.082), .017, .015, sk, .03), E((.041, -.056, -.022), (.022, .019, .018), sk, .022),
                 C((.012, -.083+.004*fem, .028), (.047, -.066, .029), .009-.003*fem, .008, sk, .012),
                 cut(E((.031, -.09, .01), (.02, .014, .013)), .016))
        P += [L([(0, -.079, .022), (0, -.093*1, -.002), (0, -.103-.006*(nose-1), -.019)], [.0075, .0085, .0105*nose], sk, .012), E((0, -.1-.004*(nose-1), -.022), (.0105*nose, .0105, .009), sk, .006)]
        P += mir(E((.0115*nose, -.091, -.0245), (.0068*nose, .0085, .0062), sk, .006), cut(E((.0055*nose, -.1, -.0305), (.0034, .005, .0035)), .002))
        P += [E((0, -.071, -.048), (.032, .02, .024), sk, .014), cut(C((0, -.0975, -.034), (0, -.095, -.041), .0025, .0035), .005)]
        P += mir(C((.004, -.089, -.0465), (.0245, -.0745, -.0502+.006*smile), .0042+.0012*fem, .0014, lip, .003), C((0, -.0885, -.0558), (.02, -.0765, -.0528+.005*smile), .0048+.0012*fem, .002, lip, .003))
        P += [cut(L([(-.027, -.0765, -.051+.008*smile), (-.012, -.0905, -.0513), (0, -.0945, -.0508), (.012, -.0905, -.0513), (.027, -.0765, -.051+.008*smile)], .0011), .002),
              cut(C((-.012, -.0935, -.0665), (.012, -.0935, -.0665), .005), .008)]
        # lids: a shell round each eye, opened by an almond
        P += mir(E((.031, -.0695, .009), (.0158, .0158, .0142), sk, .006), cut(E((.0315, -.089, .0085), (.0135, .016, .0056*lid), rot=(0, -5, 0)), .0022))
        if age:
            P += mir(cut(L([(.016, -.092, -.026), (.03, -.082, -.04), (.034, -.074, -.056)], .0016), .006))
            P += [cut(L([(-.03, -.084, zz), (0, -.093, zz+.002), (.03, -.084, zz)], .0012), .006) for zz in (.052, .064)]
        if ears:
            e = ears
            P += mir(E((.076, .016, -.002), (.0075, .02*e, .031*e), sk, .008, (0, 10, -14)), cut(E((.085, .012, .001), (.006, .0115*e, .02*e), rot=(0, 10, -14)), .005), E((.078, .003, -.005), (.004, .004, .006), sk, .003))
        P.append(C((0, .018, -.05), (0, .024, -.125), neck*.93, neck, sk, .025))
        warm = lin(dk)

        def paint(V, N, T):
            k = np.zeros(len(V))
            for q, r, a in (((.044, -.07, -.022), .024, .5), ((.0, -.106, -.022), .015, .5), ((.084, .012, 0), .022, .45), ((.031, -.086, -.006), .016, .4)):
                k = np.maximum(k, a*np.exp(-((np.abs(V[:, 0])-q[0])**2+(V[:, 1]-q[1])**2+(V[:, 2]-q[2])**2)/r**2))
            return T*(1-k[:, None])+T*warm/lin(sk)*k[:, None]
        sculpt(P, .02, res, 'skin#ffffff', relief=lambda V, N: .00035*ripple(V, 70, 4), paint=paint, tol=.1, clip=((-1, -1, -.13), (1, 1, 1)))
        for s in sides():
            X = s*.031
            ball(.0132, (X, -.0695, .009), 'gloss#f3efe8', seg=20, rows=14)
            with at(X, -.0695, .009, (0, 0, s*2)):
                cyl(.0066, .0012, (0, -.0127, 0), 'gloss'+eye, axis='y', seg=20)
                cyl(.0032, .0014, (0, -.0131, 0), 'gloss#0c0a0a', axis='y', seg=14)
                ball(.0013, (.002, -.0139, .0025), 'glow#ffffff', seg=6, rows=4)
            if brow:
                for i in range(9):
                    t = i/8
                    p = np.array((s*(.013+.037*t), -.0925+.024*t**2, .034+.007*math.sin(t*2.4)-.004*fem*0))
                    tube([p, p+[s*.007, .001, .0035], p+[s*.014, .005, .002]], [.0022, .0028*(1-.4*t), .0004], 'leaf'+brow, 5, 2)


def S_hair(G, w, c):
    """Strand locks in shades of the linear colour c."""
    hx = lambda v: '#'+''.join(f'{int(round(255*min(1, max(0, float(x)))**(1/2.2))):02x}' for x in v)
    hair(G, w, (hx(c*.8), hx(np.minimum(c*1.6+.006, 1))), (0, .02, .02), sm=2)


def cap_hair(c, h, m, style='short', n=70, length=.1, rot=(0, 0, 0), seed=3, line=.052, puff=1.):
    """Hair as overlapping swept locks from the crown over a scalp cap. The head is given as in head()."""
    u = h/.23
    g = np.random.default_rng(seed)
    with at(*c, rot, u):
        ball(1, (0, .02, .032), m, s=(.0775*puff, .0915*puff, .0865*puff), rot=(-24, 0, 0), seg=26, rows=18, lo=-2)
        ball(1, (0, .034, .012), m, s=(.0765*puff, .078*puff, .088*puff), seg=22, rows=14)
        G = []
        for i in range(n):
            a = i*2.39996
            e = 1-.92*((i+.5)/n)
            top = np.array((0, .035, .118*puff))
            d = np.array((math.cos(a), math.sin(a)))
            fr = max(0, -d[1])
            R = lambda t: np.array((d[0]*.081*math.sin(t), .018+d[1]*.094*math.sin(t), .03+.09*math.cos(t)))*[puff, puff, puff]
            t0 = .15+1.0*(1-e)
            t1 = t0+.75
            lim = 1.28 if fr > .35 else 2.25
            t1 = min(t1, lim)
            p = [R(t0), R((t0+t1)/2)*1.03, R(t1)*1.02+[0, 0, -.004]]
            if style == 'long' and fr < .75:
                q = p[-1]
                sway = g.normal(0, .008, 2)
                p += [q+[d[0]*.012+sway[0], .012, -length*.45], q+[d[0]*.006+sway[0]*2, .02+sway[1], -length]]
            elif style == 'swept':
                p[-1] = p[-1]+[0, .03, .006]
            G.append(p)
        h_ = lin(m[m.index('#'):] if '#' in m else '#3a2618')
        S_hair(G, .026 if style != 'long' else .03, h_)


def hand(p, d, n, s=1., sk='#d9a07a', curl=(18, 22, 16), side=1, spread=6, thumb=30, m='skin#ffffff', nails=True, res=62, grip=False, claw=None):
    """Five-fingered hand. p is the wrist, d points along the fingers, n out of the back of the hand, side is 1 for a left hand."""
    d = np.asarray(d, float)/np.linalg.norm(d)
    n = np.asarray(n, float)-d*(np.asarray(n, float) @ d)
    n /= np.linalg.norm(n)
    M = np.eye(4)
    M[:3, :3] = np.c_[np.cross(d, n)*1, n*1, d][:, :]  # local x across, y back, z fingers
    M[:3, 3] = p
    if grip:  # round a handle of about 15 mm radius that crosses the palm at y -.03, z .068
        curl, thumb = (66, 84, 50), 62
    S.stack.append(S.stack[-1] @ M @ np.diag([s*side*-1, s, s, 1]))
    try:
        P = [C((0, 0, -.03), (0, 0, .02), .024, .026, sk), B((0, 0, .052), (.078, .026, .075), .012, sk, .014), E((.026, -.01, .035), (.016, .016, .027), sk, .012)]
        for i, (x, l) in enumerate(((.03, .92), (.0105, 1.02), (-.0095, .95), (-.028, .76))):
            q = np.array((x, .001, .086-.004*abs(i-1)))
            a = 0.
            f = math.radians((x/.03)*spread)
            for j, (seg, c) in enumerate(zip((.043, .028, .022), curl)):
                a += math.radians(c)
                w = np.array((math.sin(f)*math.cos(a), -math.sin(a), math.cos(a)*math.cos(f)))
                e = q+w*seg*l
                r = (.0098, .0089, .0082)[j]*(.88 if i == 3 else 1)
                P.append(C(q, e, r, r*.93, sk, .004))
                q = e
            if claw:
                rod(q, q+w*.03*claw[1], .0065, claw[0], .0006, 7)
            elif nails:
                up = np.array((0, math.cos(a), math.sin(a)))
                nail = q+up*.0052-w*.001
                P.append(E(nail, (.0052, .0035, .0068), '#ecc6b0', .001, (math.degrees(a), 0, 0)))
        t = math.radians(thumb)
        q = np.array((.03, -.006, .02))
        w = np.array((math.sin(1.0)*math.cos(t*.6), -math.sin(t), math.cos(1.0)))
        w /= np.linalg.norm(w)
        q1 = q+w*.042
        w2 = np.array((w[0]*.5-.35*math.sin(t), w[1]-.45*math.sin(t), w[2]+.45))
        w2 /= np.linalg.norm(w2)
        P += [C(q, q1, .0135, .0108, sk, .01), C(q1, q1+w2*.032, .0105, .0088, sk, .004)]
        if claw:
            rod(q1+w2*.03, q1+w2*.055, .0065, claw[0], .0006, 7)
        sculpt(P, .006, res, m, tol=.14)
    finally:
        S.stack.pop()


# ---- plumage -----------------------------------------------------------------------------------
def feather(l, w, at_=(0, 0, 0), rot=(0, 0, 0), c=('#8a5a2a', '#c8924a'), m='leaf#ffffff', bend=.15, cup=.12, seed=0, n=7, M=None, notch=.12):
    """One vane with a raised shaft, split barbs along its edges and a tone that runs from root to tip. Grows along +X."""
    if M is not None:
        S.stack.append(S.stack[-1] @ M)
    try:
        with at(*at_, rot=rot):
            plumage((0, 0, 0), (1, 0, 0), (0, 0, 1), l, w*1.45, lin(c[0]), lin(c[1]), .02, bend*.8, cup=cup*.6, seg=3 if l > w*3 else 2)
    finally:
        if M is not None:
            S.stack.pop()


def frame(o, x, up):
    """Matrix with its X axis along x and its Z axis close to up."""
    x = np.asarray(x, float)/np.linalg.norm(x)
    y = np.cross(up, x)
    y /= np.linalg.norm(y)
    M = np.eye(4)
    M[:3, :3] = np.c_[x, y, np.cross(x, y)]
    M[:3, 3] = o
    return M


def wing_of(q, s, rows, n=16, t0=78, t1=5, back=0., up=(0, -1, 0), m='leaf#ffffff', bone=None, r=(.08, .025)):
    """Layered feathers hanging from an arm curve q, s the side. rows: (length, width, colours, layer lift)."""
    q = np.asarray(q, float)
    if bone:
        tube(q, list(np.linspace(*r, len(q))), bone, 10, 0)
    k = np.linspace(0, 1, len(q))
    up = np.asarray(up, float)
    for row, (l, w, c, off) in enumerate(rows):
        for i in range(n):
            t = i/(n-1)
            p = np.array([np.interp(t, k, q[:, j]) for j in range(3)])
            a = math.radians(t0+(t1-t0)*t**1.25)
            d = np.array((s*math.cos(a), back*(1-t), -math.sin(a)))
            L_ = l*(.52+.55*math.sin(t*math.pi*.5+.05))*(.94+.06*(i % 2))
            feather(L_, w, M=frame(p+up*(off+.0025*(i % 3)), d, up), c=c, m=m, seed=i+row*50, bend=.12)


# ---- joinery, rope, small parts -------------------------------------------------------------------
def boards(a, b, n, t, at_=(0, 0, 0), m='oak', gap=.006, along='x', vert=False, amount=.35, wob=.01, nails=None, rot=(0, 0, 0)):
    """Separate boards filling a (along x) by b. Flat by default; vert stands them on edge facing -Y. Each has its own tone."""
    with at(*at_, rot=rot), tone(amount):
        span = b if along == 'x' else a
        p = span/n
        for i in range(n):
            o = -span/2+p*(i+.5)
            l = (a if along == 'x' else b)*(1-rand(0, wob))
            d = t*rand(.86, 1.08)
            q = rand(-wob, wob)*20
            sz = (l, p-gap) if along == 'x' else (p-gap, l)
            if vert:
                box(sz[0], d, sz[1], (0 if along == 'x' else o, -(d-t)/2, (o+span/2-(p-gap)/2) if along == 'x' else 0), m, (0, q*.3 if along == 'x' else 0, 0), grain='x' if along == 'x' else 'z', b=min(.006, t*.2))
            else:
                box(sz[0], sz[1], d, (0 if along == 'x' else o, o if along == 'x' else 0, 0), m, grain=along, b=min(.006, t*.2))
    if nails:
        with at(*at_, rot=rot):
            for i in range(n):
                o = -span/2+p*(i+.5)
                for e in nails:
                    for f in (-.25, .25):
                        if along == 'x':
                            pt = (e, -t*.56, o+span/2+f*p) if vert else (e, o+f*p, t*1.02)
                        else:
                            pt = (o+f*p, -t*.56, e) if vert else (o+f*p, e, t*1.02)
                        ball(min(.012, p*.07), pt, 'blackiron', s=(1, .5, 1) if vert else (1, 1, .5), seg=7, rows=4)


def bolt(p, r, axis='z', m='darksteel', s=1):
    """Hexagonal bolt head on a washer."""
    x, y, z = p
    with at(x, y, z, {'z': (0, 0, 0), 'y': (90, 0, 0), 'x': (0, 90, 0)}[axis] if s > 0 else {'z': (180, 0, 0), 'y': (-90, 0, 0), 'x': (0, -90, 0)}[axis]):
        cyl(r*1.35, r*.25, m=m, seg=10)
        cyl(r, r*.8, (0, 0, r*.2), m, seg=6)


def cord(pts, r, m='rope', sm=5, closed=False, pitch=None, lobes=3, seg=9, at_=(0, 0, 0), rot=(0, 0, 0)):
    """Laid rope: strands that twist round each other along a curve."""
    P = spline(pts, sm, closed) if sm else np.asarray(pts, float)
    if closed:
        P = np.vstack([P, P[:1]])
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]
    pitch = pitch or r*7
    n = max(6, int(s[-1]/pitch*5))
    t = np.linspace(0, s[-1], n+1)
    P = np.stack([np.interp(t, s, P[:, i]) for i in range(3)], 1)
    T = np.gradient(P, axis=0)
    T /= np.maximum(np.linalg.norm(T, axis=1), 1e-9)[:, None]
    u = np.cross(T[0], (0, 0, 1) if abs(T[0][2]) < .9 else (0, 1, 0))
    U = []
    for d in T:
        u = u-d*(u @ d)
        u /= np.linalg.norm(u)
        U.append(u)
    U = np.array(U)
    W = np.cross(T, U)
    a = np.arange(seg)*TAU/seg
    ph = (t/pitch*TAU/lobes*1.0)[:, None]
    k = r*(.78+.24*np.abs(np.cos((a[None]-ph)*lobes/2)))
    V = P[:, None]+k[..., None]*(np.cos(a)[None, :, None]*U[:, None]+np.sin(a)[None, :, None]*W[:, None])
    C_ = np.clip(.5+.55*(k/r-.78)/.24, 0, 1)
    p = loft(V, m, at_, rot, soft=70)
    c = np.r_[C_.reshape(-1), .6, .6][:, None]
    p.tint = np.repeat(c, 3, 1)
    return p


def barrel(r, h, at_=(0, 0, 0), m='oak', hoop='iron', n=16, rot=(0, 0, 0), lid=True, bulge=1.16):
    """Coopered barrel: separate bulged staves, hoops with rivets, a recessed boarded head and a bung."""
    with at(*at_, rot=rot):
        z = np.linspace(0, 1, 7)
        R = r*(1+(bulge-1)*np.sin(np.pi*z))
        with tone(.35):
            for i in range(n):
                a0, a1 = (i+.02)*TAU/n, (i+.98)*TAU/n
                am = (a0+a1)/2
                sec = []
                for rr, zz in zip(R, z*h):
                    sec.append([((rr+o)*math.cos(a), (rr+o)*math.sin(a), zz) for a, o in ((a0, -r*.09), (a1, -r*.09), (a1, -r*.006), (am, 0), (a0, -r*.006))])
                loft(sec, m, soft=20, grain='z')
        for zz, ww in ((.06, .07), (.27, .05), (.73, .05), (.94, .07)):
            q0, q1 = (np.interp(zz+d, z, R)+r*.004 for d in (-ww/2, ww/2))
            lathe([(q0*.985, (zz-ww/2)*h), (q0+r*.02, (zz-ww/2)*h), (q1+r*.02, (zz+ww/2)*h), (q1*.985, (zz+ww/2)*h)], m=hoop, seg=n*2)
            ball(r*.03, (np.interp(zz, z, R)+r*.02, 0, zz*h), hoop, seg=7, rows=5)
        for zz in (.05, .95) if lid else (.05,):
            with at(0, 0, zz*h), tone(.3):
                for i in range(5):
                    y0, y1 = (-1+.4*i)*r*.93, (-1+.4*(i+1))*r*.93
                    p = [(math.sqrt(max(0, (r*.95)**2-y*y)), y) for y in np.linspace(y0+r*.006, y1-r*.006, 5)]
                    extr(p+[(-x, y) for x, y in p[::-1]], h*.025, (0, 0, -h*.0125), m, 'xy', b=0, grain='x')
        cyl(r*.09, r*.06, (0, -r*bulge*.99, h*.5), 'pine', axis='y', seg=12)


def bow(w, m, at_=(0, 0, 0), rot=(0, 0, 0), tails=1., loops=2, t=.0):
    """Tied ribbon bow facing up: full loops, a knot and two swallow-tailed ends. w is its width."""
    with at(*at_, rot=rot):
        r = w*.13
        for k in range(loops):
            for s in sides():
                with at(rot=(0, 0, k*180/loops+(0 if s > 0 else 180))):
                    def f(u, v):
                        a = u*TAU
                        x = w*.25*(1-math.cos(a))
                        return x, (v-.5)*r*2*(.45+.55*math.sin(a/2)), w*.14*math.sin(a)*math.sin(a/2)+w*.10*math.sin(a/2)+w*.02
                    sheet(f, 18, 4, m, 0)
        for s in sides() if tails else ():
            with at(rot=(0, 0, -90+s*28)):
                l = w*.62*tails
                sheet(lambda u, v: (l*u-(.16*l*(1-abs(2*v-1)) if u > .99 else 0), (v-.5)*r*1.5*(.55+.45*u), w*.075*(1-u)*math.cos(u*7)+w*.012), 9, 2, m, 0)
        ball(w*.075, (0, 0, w*.07), m, s=(1, 1.15, .85), seg=12, rows=7)


def lamp(h, at_=(0, 0, 0), m='brass', glow='glow#ffc060*1.4', rot=(0, 0, 0)):
    """Hurricane lantern with a caged globe, burner, vented cap and bail."""
    with at(*at_, rot=rot, s=h):
        lathe([(0, 0), (.24, 0), (.26, .03), (.26, .13), (.2, .18), (.11, .2), (.11, .24), (0, .24)], m=m, seg=16)
        lathe([(.1, .24), (.17, .36), (.16, .5), (.1, .62)], m='glass', seg=16, sm=2)
        lathe([(0, .25), (.035, .27), (.05, .34), (.02, .44), (0, .49)], m=glow, seg=12, sm=2)
        lathe([(.11, .62), (.17, .64), (.15, .7), (.09, .74), (.1, .78), (.06, .84), (0, .85)], m=m, seg=16)
        for s in sides():
            tube([(s*.23, 0, .1), (s*.27, 0, .3), (s*.26, 0, .55), (s*.13, 0, .7)], .018, m, 7)
        torus(.185, .008, (0, 0, .43), m, seg=22, seg2=5)
        tube([(-.2, 0, .68), (-.17, 0, .92), (0, 0, 1.0), (.17, 0, .92), (.2, 0, .68)], .009, m, 6)


def sign(s, h, at_=(0, 0, 0), m='white', rot=(0, 0, 0), t=None, w=None, serif=False, edge=None, wide=1.):
    """Lettering facing -Y cut as one clean outline per letter, optionally with slab serifs and a wider backing in another colour."""
    import manifold3d as mf
    t, w, k = t or h*.12, w or h*.17, h/6
    adv = {'I': 2.6 if not serif else 3.4, ' ': 3., '1': 4., '!': 2.6, 'M': 6.2, 'W': 6.2}
    total = sum(adv.get(c, 5.6) for c in s)*k*wide
    size = h*float(np.linalg.norm(S.stack[-1][:3, 0]))/S.size if S.size else 0  # small print needs fewer points
    fine_, nc = size > .045, 10 if size > .045 else 7
    with at(*at_, rot=rot):
        x = -total/2
        for c in s:
            a = adv.get(c, 5.6)*k*wide
            cs = mf.CrossSection()
            for st in GLYPH.get(c, '').split():
                p = [(int(st[i])*k*wide+x+(a-4*k*wide)/2, int(st[i+1])*k) for i in range(0, len(st)-1, 2)]
                for q, r in zip(p, p[1:]):
                    q, r = np.array(q), np.array(r)
                    d = (r-q)/max(np.linalg.norm(r-q), 1e-9)
                    e = np.array((-d[1], d[0]))*w/2
                    cs += mf.CrossSection([np.array([q-e, r-e, r+e, q+e])])
                    for z in (q, r):
                        cs += mf.CrossSection([circ(w/2, nc, *z)])
                if serif and c not in 'OCGSQ&0':
                    for z in (p[0], p[-1]):
                        if z[1] < k*.5 or z[1] > 5.5*k:
                            cs += mf.CrossSection([rrect(w*2.0, w*.62, w*.1, 2, *z)])
            if not cs.is_empty():
                for d, o, mm, tt in ((0, 0, m, t),)+(((w*.32, t*.35, edge, t*.6),) if edge else ()):
                    q = cs.offset(d, mf.JoinType.Round, 2, 12) if d else cs
                    v = [np.asarray(l) for l in q.simplify(h*(.003 if fine_ else .007)).to_polygons()]
                    outer = [l for l in v if area2(l) > 0]
                    inner = [l for l in v if area2(l) < 0]
                    for l in outer:
                        extr(l, tt, (0, o, 0), mm, b=min(tt*.25, w*.08) if fine_ and d == 0 else 0, holes=[i for i in inner if inside(i[0], l)])
            x += a


def area2(p):
    return .5*float(np.sum(p[:, 0]*np.roll(p[:, 1], -1)-np.roll(p[:, 0], -1)*p[:, 1]))


def inside(q, poly):
    x, y = q
    a, b = poly, np.roll(poly, -1, 0)
    with np.errstate(divide='ignore', invalid='ignore'):
        c = ((a[:, 1] > y) != (b[:, 1] > y)) & (x < (b[:, 0]-a[:, 0])*(y-a[:, 1])/(b[:, 1]-a[:, 1])+a[:, 0])
    return bool(c.sum() % 2)


def fir(Q, n, l, w=.01, tint=('#1c4429', '#56945a'), seed=1, m='leaf#ffffff', tip=.4, splay=.75):
    """Needles combed along twigs. Q holds polylines from base to tip, n needles go on each, l long at the base."""
    lo, hi, X, T, k = lin(tint[0]), lin(tint[1]), [], [], 0
    g = np.random.default_rng(seed); n = max(4, int(n/min(S.lean, 3)**.5)); w = w*min(S.lean, 3)**.3
    for q in Q:
        q = np.asarray(q, float); e = np.linspace(0, 1, len(q)); d0 = np.gradient(q, axis=0)
        for i in range(n):
            t = (i+.5)/n; p = np.array([np.interp(t, e, q[:, j]) for j in range(3)]); d = np.array([np.interp(t, e, d0[:, j]) for j in range(3)]); d /= np.linalg.norm(d)+1e-9
            u = np.cross(d, (.13, .2, 1.)); u /= np.linalg.norm(u)+1e-9; a = i*2.4+k; r = u*math.cos(a)+np.cross(d, u)*math.sin(a); o = d*(1-splay*.45)+r*splay+g.normal(0, .08, 3); o /= np.linalg.norm(o); s = np.cross(o, r+d*.3); s /= np.linalg.norm(s)+1e-9
            L_ = l*(1-(1-tip)*t)*g.uniform(.8, 1.15); X += [p-s*w/2, p+s*w/2, p+o*L_]; c = lo+(hi-lo)*np.clip(.15+.55*t+.35*g.random(), 0, 1); T += [c*.75, c*.75, c*1.1]
        k += 1
    return emit(np.array(X), np.arange(len(X)).reshape(-1, 3), m, soft=5, tint=np.clip(np.array(T), 0, 1))


def leg4(s, x, y, z, r, c, sock=None, hind=False, swing=0., lift=0., k=.03):
    """One leg of a hoofed or pawed animal for sculpt(). Returns the primitives, the foot point and its direction."""
    P = [(0, 1, 2.4), (-.1, .73, 1.75), (.125, .5, .86), (.09, .3, .6), (.085, .15, .68), (.045, .07, .62)] if hind else [(0, 1, 2.0), (.035, .74, 1.4), (-.01, .5, .85), (0, .3, .55), (0, .15, .66), (-.04, .07, .6)]
    q = []
    for dy, dz, rr in P:
        f = max(0, .6-dz)/.6; q.append((s*x*(1-.12*(1-dz)), y+z*(dy+swing*(1-dz)+(.55 if not hind else -.1)*lift*f*f), z*(dz+lift*f)))
    R = [p[2]*r for p in P]; a = [L(q[:4], R[:4], c, k, 5), L(q[3:], R[3:], sock or c, k*.4, 4)]
    a[1]['a'][0] = a[0]['a'][-1]
    return a, np.array(q[-1]), np.array(q[-1])-np.array(q[-2])


def hoof(p, d, r, m='gloss#2a2019', cloven=False):
    """Hoof below the pastern end p."""
    d = np.asarray(d, float)/np.linalg.norm(d); M = frame(p-d*r*.35, d, (0, -1, .01)); S.stack.append(S.stack[-1] @ M)
    for q in (sides() if cloven else (0,)):
        S.stack.append(S.stack[-1] @ mat4((0, q*r*.5, 0))); lathe([(r*.95, 0), (r*1.0, r*.3), (r*1.3, r*1.55), (r*1.22, r*1.7), (0, r*1.7)], m=m, seg=16, axis='x') if not cloven else ball(r*.72, (r*.75, 0, r*.18), m, s=(1.35, .72, 1.25), seg=12, rows=8); S.stack.pop()
    S.stack.pop()


def grains(skin, n, r, col, m='gloss#ffffff', seed=5, s=(1, .5, .5), where=None, sink=.3, at_=(0, 0, 0), rot=(0, 0, 0)):
    """Scatter n stretched grains (rice, seeds, sprinkles, salt) over a skin. col is one colour or a list to pick from."""
    V, F, N, _ = skin
    n = int(n/min(S.lean, 3)**.6); P, i, q = sample(V, F, n, seed, where); nn = (N[F[i]]*q[..., None]).sum(1); nn /= np.maximum(np.linalg.norm(nn, axis=1), 1e-9)[:, None]
    g = np.random.default_rng(seed); d = g.normal(0, 1, (n, 3)); d -= nn*(d*nn).sum(1)[:, None]*.85; d /= np.linalg.norm(d, axis=1)[:, None]; w = np.cross(nn, d); w /= np.maximum(np.linalg.norm(w, axis=1), 1e-9)[:, None]; u = np.cross(d, w)
    k = r*g.uniform(.8, 1.15, n)[:, None]; c = P+nn*k*(.5-sink); X = np.stack([c+d*k*s[0], c-d*k*s[0], c+w*k*s[1], c-w*k*s[1], c+u*k*s[2], c-u*k*s[2]], 1).reshape(-1, 3)
    o = np.array([(0, 2, 4), (2, 1, 4), (1, 3, 4), (3, 0, 4), (2, 0, 5), (1, 2, 5), (3, 1, 5), (0, 3, 5)]); T = (np.arange(n)[:, None, None]*6+o).reshape(-1, 3)
    C_ = np.array([lin(x) for x in ([col] if isinstance(col, str) else col)]); t = np.repeat(C_[g.integers(len(C_), size=n)]*g.uniform(.88, 1.06, n)[:, None], 6, 0)
    return emit(X, T, m, at_, rot, soft=80, tint=np.clip(t, 0, 1))


def eaves(w, d, h, over, at_=(0, 0, 0), m='tile#3a4048', top=(.3, .3), lift=.35, sag=.18, ribs=12, rib=None, trim=None, r=None, nu=16):
    """Upswept temple roof on a w x d box: four curved sides, round tile ribs with end caps, hip ridges."""
    r = r or .022*w; rib = rib or m
    with at(*at_):
        for k in range(4):
            a, b = (w, d) if k % 2 == 0 else (d, w); ta, tb = (top[0], top[1]) if k % 2 == 0 else (top[1], top[0])
            def f(u, v, o=0., a=a, b=b, ta=ta, tb=tb):
                x = 2*u-1; e = v; X = x*(ta/2+(a/2+over-ta/2)*e); Y = tb/2+(b/2+over-tb/2)*e
                return X, -Y-(.0)*e, h*(1-e)-sag*h*math.sin(math.pi*e)+lift*abs(x)**3.2*e**2.5+o
            with at(rot=(0, 0, k*90)):
                sheet(f, nu, 6, m, .05*h); sheet(lambda u, v: (f(u, .35+.65*v)[0], f(u, .35+.65*v)[1], f(u, .35+.65*v)[2]-.12*h), nu, 1, trim or 'wood#5a3020', 0) if trim else None
                n = int(ribs*(a/w)**.8); X = np.linspace(-1, 1, n+2)[1:-1]*(a/2+over)
                for x in X:
                    v0 = max(0, (abs(x)-ta/2)/(a/2+over-ta/2)); q = [f(.5+.5*x/(ta/2+(a/2+over-ta/2)*max(v, 1e-3)), v, r*.5) for v in np.linspace(min(v0+.02, .97), 1, 4)]; tube(q, r, rib, 5, 0); cyl(r*1.35, r*.6, tuple(np.array(q[-1])+[0, -r*.2, 0]), rib, axis='y', c=True, seg=8, b=0)
                q = [np.array(f(1, v, r*1.1)) for v in np.linspace(0, 1, 7)]; q.append(q[-1]+(q[-1]-q[-2])*.25+[0, 0, r*2.2]); tube(q, [r*1.7]*7+[r*.7], rib, 8, 2)


def torso(o, arms=None, s=1., c='#d9a07a', fem=0., bulk=1., belly=0.):
    """Bare human upper body for sculpt(): pelvis centre o, 1.8 m proportions at s=1, facing -Y. arms: (elbow, wrist) right then left."""
    o = np.array(o, float); p = lambda x, y, z: tuple(o+np.array((x, y, z))*s); b = bulk; w = 1-.16*fem; u = s
    P = [E(p(0, .0, .02), (.15*b*u, .108*b*u, .1*u), c), E(p(0, .0, .14), (.122*w*b*u, .088*b*u, .12*u), c, .06*u), E(p(0, .008, .3), (.155*w*b*u, .112*b*u, .16*u), c, .05*u), C(p(0, .012, .46), p(0, -.006, .58), .058*(.6+.4*b)*w*u, .052*(.6+.4*b)*w*u, c, .05*u)]
    P += [q for t in sides() for q in (C(p(t*.05, .02, .5), p(t*.165*b*w, .018, .455), .036*b*w*u, .042*b*w*u, c, .04*u), E(p(t*.19*b*w, .008, .43), (.06*b*w*u, .062*b*w*u, .068*b*w*u), c, .03*u), E(p(t*.105*b*w, .045, .28), (.052*b*u, .06*b*u, .13*u), c, .04*u))]
    if fem:
        P += [E(p(t*.068, -.088, .325), (.055*u, .054*u, .055*u), c, .022*u) for t in sides()]
    else:
        P += [E(p(t*.072*b, -.075*b, .345), (.08*b*u, .042*b*u, .058*u), c, .016*u) for t in sides()]+[E(p(t*.033, -.086*b-.01*belly, z), (.031*u, .014*u, .027*u), c, .012*u) for t in sides() for z in (.085, .148, .212)]
    if belly:
        P.append(E(p(0, -.05, .1), (.13*b*u, .1*belly*u, .11*u), c, .05*u))
    out = []
    for t, (e, h) in zip((-1, 1), arms or ()):
        a, e, h = np.array(p(t*.198*b*w, .008, .42)), np.array(e, float), np.array(h, float); d = (h-e)/np.linalg.norm(h-e); f = b*w*u; ax = (e-a)/np.linalg.norm(e-a); fw = d-ax*(d @ ax); fw /= np.linalg.norm(fw)+1e-6
        P += [C(tuple(a), tuple(e), .047*f, .037*f, c, .025*u), E(tuple(a+(e-a)*.52+fw*.02*f), (.038*f, .038*f, .06*u) if abs(ax[2]) > .7 else (.046*f,)*3, c, .02*u), L([tuple(e), tuple(e+(h-e)*.3), tuple(h)], [.036*f, .044*f, .028*f], c, .02*u)]; out.append((h, d))
    return P, out


def batwing(s, A, E_, W, tips, root, m='skin#ffffff', c=('#7a1a16', '#d85a30'), bone='#5a1410', r=.06, claw=.18, bow=.12, sag=.1, bm='scale#ffffff', n=9):
    """Leathery wing: jointed arm A-E-W, fingers bowed out to tips, scalloped membrane between them and back to root on the body."""
    A, E_, W, root = (np.array(q, float) for q in (A, E_, W, root)); tips = [np.array(t, float) for t in tips]; lo, hi = lin(c[0]), lin(c[1])
    k = np.cross(tips[0]-W, tips[-1]-W); k /= np.linalg.norm(k); up = np.array((0, 0, 1.))
    def fin(t):
        v = t-W; o = np.cross(k, v); o *= -np.sign(o @ (root-W)) if (o @ (root-W)) != 0 else 1; o /= np.linalg.norm(o); return lambda u: W+v*u+o*np.linalg.norm(v)*bow*math.sin(u*math.pi)*(1-.3*u)
    F_ = [fin(t) for t in tips]
    sculpt([L([tuple(A), tuple((A+E_)/2+[0, 0, r*.3]), tuple(E_)], [r*1.5, r*1.15, r], bone, sm=5), L([tuple(E_), tuple((W+E_)/2+[0, 0, r*.2]), tuple(W)], [r, r*.8, r*.85], bone, r*.4, 5)]+[L([tuple(f(u)) for u in (0, .3, .62, 1)], [r*.62, r*.42, r*.3, r*.08], bone, r*.3, 3) for f in F_], r, 128, bm, tol=.3)
    tube([W, W+up*claw*.55-(tips[-1]-W)/np.linalg.norm(tips[-1]-W)*claw*.2, W+up*claw-(tips[-1]-W)/np.linalg.norm(tips[-1]-W)*claw*.75], [r*.6, r*.4, r*.03], 'bone#2a2420', 9, 4)
    G = [(F_[i], F_[i+1]) for i in range(len(F_)-1)]; q = lambda u: E_+(A-E_)*(0 if u < 0 else 0); g = lambda u: W+(E_-W)*min(1, u*2.2)+(root-E_)*max(0, (u*2.2-1)/1.2)
    G.append((F_[-1], g))
    for i, (f, h) in enumerate(G):
        def pt(a, b, f=f, h=h):
            z = a*(1-.2*math.sin(math.pi*b)**.8); p = f(z)*(1-b)+h(z)*b; return p+k*sag*r*9*math.sin(math.pi*b)*z*(1-.5*z)*(-1 if k[2] > 0 else 1)
        V = np.array([pt(a/n, b/8) for a in range(n+1) for b in range(9)]); T = np.array([(lo+(hi-lo)*(a/n)**1.3)*(1-.22*abs(math.sin(b*2.1+a*1.3))*(.4+.6*a/n)) for a in range(n+1) for b in range(9)]); F = [t for a in range(n) for b in range(8) for t in ((a*9+b, (a+1)*9+b, (a+1)*9+b+1), (a*9+b, (a+1)*9+b+1, a*9+b+1))]
        emit(V, F+[x[::-1] for x in F] if False else F, m, soft=70, tint=np.clip(T, 0, 1)); nn = np.cross(V[10]-V[0], V[1]-V[0]); emit(V+k*.012*r/.06*(-1 if nn @ k < 0 else -1)*0+np.sign(-(np.cross(V[F[20][1]]-V[F[20][0]], V[F[20][2]]-V[F[20][0]]) @ k) or 1)*k*r*.12, [x[::-1] for x in F], m, soft=70, tint=np.clip(T*.8, 0, 1))
    return F_


def claws(p, d, n, l, r, spread=60, m='bone#2a2420', drop=.6):
    """Fan of curved talons leaving p along d."""
    d = np.array(d, float); d /= np.linalg.norm(d)
    for i in range(n):
        a = math.radians(-spread/2+spread*i/max(1, n-1)); v = np.array((d[0]*math.cos(a)-d[1]*math.sin(a), d[0]*math.sin(a)+d[1]*math.cos(a), d[2])); p0 = np.array(p, float)+v*l*.1
        tube([p0, p0+v*l*.5+[0, 0, l*.12], p0+v*l+[0, 0, -l*drop*.35]], [r, r*.72, r*.05], m, 9, 4)


def isocut(V, F, f):
    """Split a mesh exactly along f = 0. Returns vertices, faces where f > 0, faces where f < 0."""
    V, F, f = [tuple(v) for v in np.asarray(V, float)], np.asarray(F), np.where(np.abs(f) < 1e-9, 1e-9, f)
    s = f > 0; n = s[F].sum(1); up, dn, new = [tuple(t) for t in F[n == 3]], [tuple(t) for t in F[n == 0]], {}

    def mid(a, b):
        q = (min(a, b), max(a, b))
        if q not in new:
            t = np.clip(f[q[0]]/(f[q[0]]-f[q[1]]), .06, .94); new[q] = len(V); V.append(tuple(np.array(V[q[0]])*(1-t)+np.array(V[q[1]])*t))
        return new[q]
    for t in F[(n == 1) | (n == 2)]:
        k = next(i for i in range(3) if (s[t[i]] != s[t[(i+1) % 3]]) and (s[t[i]] != s[t[(i+2) % 3]])); a, b, c = (int(t[(k+j) % 3]) for j in range(3)); p, q = mid(a, b), mid(a, c)
        (up if s[a] else dn).append((a, p, q)); (dn if s[a] else up).extend([(p, b, c), (p, c, q)])
    return np.array(V), np.array(up or np.zeros((0, 3)), int), np.array(dn or np.zeros((0, 3)), int)


# ---- clothed figures -----------------------------------------------------------------------------
def boot(p, h, col, yaw=0., r=.055, sole='#1a1412', cuff=None, m='leather~.5#ffffff', toe=1., lean=(0, 0), s=1.):
    """Shaped boot with creased ankle, stitched sole and heel. p is the ground under the ankle, h the shaft height."""
    with at(*p, rot=(0, 0, yaw), s=s):
        P = [L([(0, .012, .07), (0, .015, .16), (lean[0], .015+lean[1], h)], [.046, .05, r], col), C((0, .025, .05), (0, -.03, .065), .038, .04, col, .03),
             L([(0, -.03, .065), (0, -.1, .046), (0, -.165*toe, .036)], [.041, .039, .03], col, .025), cut(B((0, 0, -.03), (.4, .7, .085), .001), .004), cut(B((lean[0], lean[1], h+.1), (.5, .5, .2), .001), .004)]
        crease = lambda V, N: -.003*np.clip(np.sin(V[:, 2]*120+V[:, 1]*25), 0, 1)*np.exp(-((V[:, 2]-.12)/.045)**2)
        sculpt(P, .02, 60, m, relief=crease, paint=lambda V, N, T: T*np.clip(.6+3*V[:, 2], .6, 1)[:, None])
        o = spline([(-.032, .06), (-.034, .0), (-.043, -.09), (-.03, -.165*toe-.01), (0, -.165*toe-.037), (.03, -.165*toe-.01), (.043, -.09), (.034, 0), (.032, .06), (0, .072)], 3, True)
        extr(o, .013, (0, 0, .006), 'leather~.5'+sole, 'xy', b=.004)
        box(.066, .065, .016, (0, .034, 0), 'leather~.5'+sole, b=.003)
        if cuff:
            lathe([(r*.98, 0), (r*1.22, .008), (r*1.3, .06), (r*1.24, .066), (r*1.02, .012)], (lean[0], .015+lean[1], h-.05), 'leather~.5'+cuff, 24)


def figure(sk='#d9a07a', top='#7a1f24', low='#2f2a2a', arms=None, legs=None, girth=1., top_m='cloth', low_m='cloth', fold=1., sleeve=None, front=None, res=76, chest=0., shoulders=1., bare_arms=False):
    """Clothed body 1.8 m tall facing -Y, without head, hands or boots. arms holds (elbow, wrist) for the right (-X) and
    left arm, legs (knee, ankle). Returns the neck, hands' wrists and directions."""
    A = arms or (((-.3, .03, 1.2), (-.33, -.06, .96)), ((.3, .03, 1.2), (.33, -.06, .96)))
    G = legs or (((-.115, -.03, .52), (-.13, .02, .1)), ((.115, -.03, .52), (.13, .02, .1)))
    g = girth
    P = [E((0, .005, 1.33), (.165*g, .108*g, .17), top), E((0, 0, 1.12), (.138*g, .1*g, .14), top, .06), E((0, .005, .98), (.158*g, .118*g, .11), top, .05), C((-.14*shoulders, .015, 1.45), (.14*shoulders, .015, 1.45), .058, .058, top, .05), C((0, .015, 1.46), (0, .01, 1.535), .075, .058, top, .03)]
    if chest:
        P += mir(E((.062, -.075, 1.33), (.062, .05*chest, .06), top, .03))
    out = []
    for s, (e, w) in zip(sides(), A):
        a, e, w = np.array((s*.185*shoulders, .015, 1.45)), np.array(e, float), np.array(w, float)
        c = sleeve or top
        P += [L([a, (a+e)/2+[s*.004, .004, 0], e, (e+w)/2+[0, -.004, 0], w], [.064*g, .056*g, .05, .049, .039], c, .035, sm=3)]
        out.append((w, (w-e)/np.linalg.norm(w-e)))
    f1, f2 = folds(2, 15, .0075*fold, 4), folds(0, 34, .004*fold, 9)

    def rel(V, N):
        # creases gather at the elbows, armpits and waist
        k = np.full(len(V), .35)
        for s, (e, w) in zip(sides(), A):
            k = np.maximum(k, np.exp(-np.linalg.norm(V-np.asarray(e), axis=1)**2/.0045)*1.1)
            k = np.maximum(k, np.exp(-np.linalg.norm(V-[s*.15, 0, 1.36], axis=1)**2/.005))
        k = np.maximum(k, np.exp(-((V[:, 2]-1.04)/.05)**2))
        return f1(V, N)*k+f2(V, N)*k*.8

    def paint(V, N, T):
        # an open coat shows the shirt down the front, with a clean edge
        k = (V[:, 1] < .0) & (np.abs(V[:, 0]) < front[1]) & (V[:, 2] < 1.6)
        return np.where(k[:, None], lin(front[0]), T)
    sculpt(P, .035, res, top_m+'#ffffff', relief=rel, tol=.18, paint=paint if front else None)
    Q = [E((0, .005, .95), (.152*g, .115*g, .1), low)]
    for s, (k, a) in zip(sides(), G):
        Q.append(L([(s*.085, .005, .92), ((s*.085+k[0])/2, (k[1]+.005)/2-.008, (.92+k[2])/2), k, ((k[0]+a[0])/2, (k[1]+a[1])/2+.016, (k[2]+a[2])/2), a], [.09*g, .08*g, .058, .057, .046], low, .025, sm=3))

    def rel2(V, N):
        k = np.full(len(V), .35)
        for kn, an in G:
            k = np.maximum(k, np.exp(-np.linalg.norm(V-np.asarray(kn), axis=1)**2/.006))
            k = np.maximum(k, np.exp(-np.linalg.norm(V-np.asarray(an)-[0, 0, .1], axis=1)**2/.006))
        return folds(2, 15, .008*fold, 6)(V, N)*k+folds(0, 34, .005*fold, 2)(V, N)*k
    sculpt(Q, .02, res, low_m+'#ffffff', relief=rel2, tol=.18)
    return out


def around(rx, ry, z, a0, a1, cx=0., cy=0.):
    """Point function for wraps round a body: angle from a0 to a1 in degrees, 0 at the front (-Y), positive towards +X."""
    def f(u, o=0.):
        a = math.radians(a0+(a1-a0)*u)
        return cx+(rx+o)*math.sin(a), cy-(ry+o)*math.cos(a), z
    return f


def geo(n):
    """Evenly spaced unit ball: each face of an icosahedron split into n by n triangles."""
    V, F = ico(0)
    V, P, T = np.asarray(V, float), [], []
    for t in np.asarray(F):
        a, b, c = V[t]
        k = len(P)
        ix = {}
        for i in range(n+1):
            for j in range(n+1-i):
                ix[i, j] = k+len(ix)
                P.append(a+(b-a)*i/n+(c-a)*j/n)
        for i in range(n):
            for j in range(n-i):
                T.append((ix[i, j], ix[i+1, j], ix[i, j+1]))
                if i+j < n-1:
                    T.append((ix[i+1, j], ix[i+1, j+1], ix[i, j+1]))
    P = np.array(P)
    P /= np.linalg.norm(P, axis=1)[:, None]
    _, first, inv = np.unique(np.round(P, 6), axis=0, return_index=True, return_inverse=True)
    return P[first], inv.reshape(-1)[np.array(T)]


def fbm(P, freq, seed=1, o=4):
    """Layered noise with finer and fainter octaves, about -1..1."""
    return sum(waves(P, freq*2**i, seed+i*13)*.55**i for i in range(o))/1.6


def ramp(t, *stops):
    """Colours along t from (position, hex) stops."""
    x = [s[0] for s in stops]
    c = np.array([lin(s[1]) for s in stops])
    return np.stack([np.interp(t, x, c[:, k]) for k in range(3)], 1)


def cut4(V, F, h, lo):
    """isocut that also carries the value h, returned as a fourth column."""
    P, up, dn = isocut(V, F, h-lo)
    n, f = len(V), np.where(np.abs(h-lo) < 1e-9, 1e-9, h-lo)
    H = np.full(len(P), float(lo))
    H[:n] = h
    return np.c_[P, H], up, dn


def snapped(skin, pts, off=.001):
    """Points moved onto a skin from sculpt() (its four nearest corners), then lifted off it by `off`."""
    V, N = skin[0], skin[2]
    out = []
    for p in np.atleast_2d(np.asarray(pts, float)):
        for _ in range(3):
            p, n = _settle(V, N, p)
        out.append(p+n*off)
    return np.array(out)


def _settle(V, N, p):
    d = np.linalg.norm(V-p, axis=1)
    i = np.argpartition(d, 4)[:4]
    w = 1/(d[i]+1e-6)
    w /= w.sum()
    n = w @ N[i]
    n /= max(np.linalg.norm(n), 1e-9)
    return p-n*((p-w @ V[i]) @ n), n  # keeps the drawn position along the skin


def seam(skin, pts, r, m, off=None, pitch=None, closed=False):
    """A line sewn on a skin: a raised cord, or separate stitches when a pitch is given."""
    q = snapped(skin, pts, r*.4 if off is None else off)
    if pitch is None:
        return tube(q, r, m, 5, 0, closed, flat=.8)
    if closed:
        q = np.vstack([q, q[:1]])
    l = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]
    at_l = lambda t: np.stack([np.interp(t, l, q[:, j]) for j in range(3)], -1)
    for a in np.arange(0, l[-1]-pitch*.5, pitch):
        tube([at_l(a), at_l(a+pitch*.33), at_l(a+pitch*.66)], [r*.6, r, r*.6], m, 4, 0, flat=.8)


def scales(skin, n, size, flow, m='scale~.8#ffffff', seed=7, where=None, lift=.22, vary=.14, tip=.78):
    """Overlapping keeled scales on a skin from sculpt(): size is the length or a function of the points. Four triangles each."""
    V, F, N, T = skin
    n = int(n/min(S.lean, 4)**.6)
    P, i, q = sample(V, F, n*3, seed, where)
    L_ = size(P) if callable(size) else np.full(len(P), float(size))
    # thin the sample so that scales sit side by side instead of in heaps
    cell, keep, near = {}, [], float(L_.max())*.62
    key = np.floor(P/near).astype(int)
    for j in range(len(P)):
        a, b, c = key[j]
        if all(((P[j]-P[o])**2).sum() > (.62*min(L_[j], L_[o]))**2 for x in (-1, 0, 1) for y in (-1, 0, 1) for z in (-1, 0, 1) for o in cell.get((a+x, b+y, c+z), ())):
            cell.setdefault((a, b, c), []).append(j)
            keep.append(j)
            if len(keep) >= n:
                break
    P, L_ = P[keep], L_[keep]
    f, w = F[i[keep]], q[keep]
    nn = (N[f]*w[..., None]).sum(1)
    nn /= np.maximum(np.linalg.norm(nn, axis=1), 1e-9)[:, None]
    g = np.random.default_rng(seed)
    d = np.asarray(flow(P), float)*np.ones((len(P), 3))+g.normal(0, .06, (len(P), 3))
    d -= nn*(d*nn).sum(1)[:, None]
    d /= np.maximum(np.linalg.norm(d, axis=1), 1e-9)[:, None]
    s = np.cross(nn, d)
    l = L_[:, None]*g.uniform(.9, 1.1, (len(P), 1))
    X = np.stack([P-d*l*.55-nn*l*.03, P+s*l*.5+nn*l*.01, P+d*l*.75+nn*l*lift, P-s*l*.5+nn*l*.01, P+d*l*.12+nn*l*(lift*.5+.1)], 1).reshape(-1, 3)
    c = (T[f]*w[..., None]).sum(1)*g.uniform(1-vary, 1+vary, (len(P), 1))
    H = np.stack([c*.7, c*.85, c*tip*1.3, c*.85, c*1.12], 1).reshape(-1, 3)
    o = np.array([(0, 1, 4), (1, 2, 4), (2, 3, 4), (3, 0, 4)])
    return emit(X, (np.arange(len(P))[:, None, None]*5+o).reshape(-1, 3), m, soft=25, tint=np.clip(H, 0, 1))


def bough(Q, w, tint=('#1d4a2c', '#6aa866'), seed=1, centre=None, cross=False, over=1.12, bend=.12):
    """Fir twigs as cut-out pictures: one per polyline of Q, w wide at the root, plus a second one stood on edge when cross."""
    g = np.random.default_rng(seed)
    lo, hi = lin(tint[0]), lin(tint[1])
    C, U, N, Ln, W, K = [], [], [], [], [], []
    for q in Q:
        q = np.asarray(q, float)
        d = q[-1]-q[0]
        l = float(np.linalg.norm(d))
        d /= l+1e-9
        side = np.cross(d, (0, 0, 1.))
        side = side/np.linalg.norm(side) if np.linalg.norm(side) > .05 else np.array((1., 0, 0))
        up = np.cross(side, d)
        for k in range(2 if cross else 1):
            a = g.normal(0, .3)+k*1.4
            C.append(q[0])
            U.append(d)
            N.append(up*math.cos(a)+side*math.sin(a))
            Ln.append(l*over*g.uniform(.92, 1.1))
            W.append(w*g.uniform(.85, 1.15))
            K.append((lo+(hi-lo)*g.random())*g.uniform(.85, 1.1))
    C, N = np.array(C), np.array(N)
    o = C+np.array(U)*np.array(Ln)[:, None]*.6-(np.array((0, 0, C[:, 2].mean())) if centre is None else np.asarray(centre, float))
    if centre is None:
        o[:, 2] = np.linalg.norm(o[:, :2], axis=1)*.45
    o /= np.maximum(np.linalg.norm(o, axis=1), 1e-9)[:, None]
    return cards(C, U, N, np.array(Ln), np.array(W), 'needles#ffffff', np.clip(np.array(K), 0, 1), bend, smooth=o+N*.25)
