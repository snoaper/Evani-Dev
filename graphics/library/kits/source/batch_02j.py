"""Batch 2: four-legged animals sculpted from joints and muscles, with real eyes, combed fur and locks of hair. Faces -Y."""
import forge
from batch_02_kit import *  # noqa: F401,F403
from batch_04_lib import cone, ell, sculpt

AN = 'open-world-adventure farming-sim virtual-pet'


def mottle(V, C, amp=.1, f=3, seed=2, dark=None):
    """Uneven coat: soft patches, a finer grain and dirt near the feet."""
    n = waves(V, f, seed)*.5+waves(V, f*4.3, seed+1)*.3
    C = C*(1+amp*n)[:, None]
    if dark is not None:
        C = mix(C, C*.55, dark(V))
    return C


# ---- anatomy
def scaled(P, sx, sy, sz, c=None):
    """Stretch primitives about the ground point below the animal; c recolours them."""
    k = np.array([sx, sy, sz])
    out = []
    for q in P:
        q = dict(q, a=q['a']*k)
        if q['t'] == 'c':
            m = (sx*sy*sz)**(1/3)
            q.update(b=q['b']*k, r=(q['r'][0]*m, q['r'][1]*m))
        else:
            q['r'] = q['r']*k
        if q['k']:
            q['k'] = q['k']*k.mean()
        if c:
            q['c'] = c(q['c']) if callable(c) else c
        out.append(q)
    return out


def local(P, p0, pitch, s=1.):
    """World primitives seen from a head frame, so that neck and head share one surface."""
    R = rotm((pitch, 0, 0))
    out = []
    for q in P:
        q = dict(q, a=(q['a']-p0) @ R/s)
        q.update(dict(b=(q['b']-p0) @ R/s, r=(q['r'][0]/s*.97, q['r'][1]/s*.97)) if q['t'] == 'c' else dict(r=q['r']/s))
        out.append(q)
    return out


def foreleg(s, x, y, H, r0, r1, c, sock, foot='hoof', dy=0., carpus=.335, fet=.125, elbow=.57, sho=.70, bow=0.):
    """Shoulder blade, arm, forearm with its muscle, knee, cannon with tendon, fetlock and pastern. Returns (parts, foot)."""
    X = s*x
    z = lambda k: k*H
    E = np.array([X, y+.050*H, z(elbow)])
    K = np.array([X*(1+bow), y+.030*H+dy*.45, z(carpus)])
    if foot == 'hoof':
        T = np.array([X, y+.035*H+dy*.85, z(fet)])
        G = np.array([X, y+.010*H+dy, z(.045)])
        P = [cone((X*.80, y+.055*H, z(.80)), (X, y-.035*H, z(sho)), r0*1.05, r0*1.35, c), cone((X, y-.035*H, z(sho)), E, r0*1.45, r0*1.2, c), ell(E+[s*r0*.15, -.012*H, -.055*H], (r0*.98, r0*1.25, .095*H), c),
             cone(E-[0, 0, .03*H], K+[0, 0, .03*H], r0*.92, r1*1.18, c), ell(K, (r1*1.32, r1*1.38, r1*1.75), c, r1*.8), ell(K+[0, r1*1.0, r1*.7], (r1*.6, r1*.7, r1*.9), c, r1*.8),
             cone(K, T, r1*1.04, r1*.92, sock, r1*.8), cone(K+[0, r1*.95, 0], T+[0, r1*.85, 0], r1*.62, r1*.6, sock, r1*.7), ell(T, (r1*1.28, r1*1.38, r1*1.30), sock, r1*.7), ell(T+[0, r1*1.1, -r1*.35], (r1*.75, r1*.6, r1*.8), sock, r1*.6),
             cone(T, G, r1*1.04, r1*1.22, sock, r1*.7)]
        return P, G
    G = np.array([X, y-.012*H+dy, 0.])
    W = np.array([X, y+.035*H+dy*.9, z(carpus)])
    P = [cone((X*.80, y+.055*H, z(.80)), (X, y-.03*H, z(sho)), r0*1.05, r0*1.35, c), cone((X, y-.03*H, z(sho)), E, r0*1.4, r0*1.15, c), ell(E+[s*r0*.12, -.01*H, -.045*H], (r0*.95, r0*1.2, .09*H), c),
         cone(E-[0, 0, .02*H], W, r0*.86, r1*1.08, c), ell(W+[0, r1*.35, 0], (r1*1.12, r1*1.2, r1*1.3), sock, r1), cone(W, G+[0, .010*H, r1*.9], r1*1.0, r1*1.12, sock)]
    return P, G


def hindleg(s, x, y, H, r0, r1, c, sock, foot='hoof', dy=0., stifle=.60, hock=.355, fet=.13, hip=.86):
    """Haunch, thigh, gaskin, angled hock with its point, cannon, fetlock and pastern."""
    X = s*x
    z = lambda k: k*H
    A = np.array([X*.80, y-.02*H, z(hip-.10)])
    S_ = np.array([X*1.06, y-.095*H+dy*.2, z(stifle)])
    K = np.array([X, y+.105*H+dy*.55, z(hock)])
    if foot == 'hoof':
        T = np.array([X, y+.070*H+dy*.9, z(fet)])
        G = np.array([X, y+.035*H+dy, z(.045)])
        P = [cone(A, S_, r0*1.45, r0*1.22, c), ell((X*.92, y+.055*H, z(.70)), (r0*1.25, r0*1.75, .165*H), c), cone(S_, K+[0, -.012*H, .035*H], r0*1.18, r1*1.25, c), ell((S_+K)/2+[s*r0*.1, .022*H, .035*H], (r0*.72, r0*.95, .085*H), c),
             cone((X, y+.120*H, z(.56)), K+[0, r1*1.25, r1*1.2], r1*1.1, r1*.62, c, r1*1.2), ell(K, (r1*1.22, r1*1.5, r1*1.75), c, r1*.8), ell(K+[0, r1*1.35, r1*1.35], (r1*.62, r1*.62, r1*.95), c, r1*.7),
             cone(K, T, r1*1.12, r1*.96, sock, r1*.8), cone(K+[0, r1*1.05, 0], T+[0, r1*.85, 0], r1*.64, r1*.6, sock, r1*.7), ell(T, (r1*1.28, r1*1.38, r1*1.30), sock, r1*.7), ell(T+[0, r1*1.1, -r1*.35], (r1*.75, r1*.6, r1*.8), sock, r1*.6),
             cone(T, G, r1*1.04, r1*1.22, sock, r1*.7)]
        return P, G
    G = np.array([X, y+.045*H+dy, 0.])
    P = [cone(A, S_, r0*1.45, r0*1.22, c), ell((X*.95, y+.045*H, z(.68)), (r0*1.2, r0*1.7, .15*H), c), cone(S_, K+[0, -.01*H, .03*H], r0*1.12, r1*1.2, c), ell((S_+K)/2+[s*r0*.1, .02*H, .03*H], (r0*.7, r0*.9, .08*H), c),
         cone((X, y+.110*H, z(.53)), K+[0, r1*.9, r1*.9], r1*1.0, r1*.6, c, r1), ell(K, (r1*1.05, r1*1.25, r1*1.4), sock, r1*.8), cone(K, G+[0, .015*H, r1*.95], r1*1.02, r1*1.1, sock)]
    return P, G


def paw(G, r, c, front=True, long_=1.):
    """Four furred toes and a heel pad, as blend parts."""
    x, y, _ = G
    s = 1 if x > 0 else -1
    w = 1.12 if front else 1.
    P = [ell((x, y-r*.35, r*.78), (r*1.22*w, r*1.35*long_, r*.80), c)]
    for i, (a, b) in enumerate(((-.86, .75), (-.30, 1.0), (.30, 1.0), (.86, .75))):
        P.append(ell((x+a*r*w, y-r*(1.12+.34*b)*long_, r*.55), (r*.40*w, r*.66, r*.52), c, r*.22))
    return P


def nails(G, r, front=True, m='gloss#2a2420', l=.6, long_=1.):
    x, y, _ = G
    w = 1.12 if front else 1.
    for a, b in ((-.86, .75), (-.30, 1.0), (.30, 1.0), (.86, .75)):
        p = np.array([x+a*r*w, y-r*(1.70+.34*b)*long_, r*.55])
        tube([p+[0, r*.18, r*.05], p+[0, -r*l*.45, r*.02], p+[0, -r*l*.9, -r*.36]], [r*.17, r*.13, r*.02], m, 8, 3)


def hoofs(G, r, h, m='gloss~.4#2b221c', cloven=False, yaw=0):
    """Trimmed hoof: sloping wall with growth rings, coronet, and a cleft with dew claws when cloven."""
    x, y, _ = G
    with at(x, y, 0, (0, 0, yaw)):
        parts = ((-1, .52), (1, .52)) if cloven else ((0, 1.),)
        for sd, k in parts:
            n = 26
            a = np.arange(n)*TAU/n
            rows = []
            for i, t in enumerate(np.linspace(0, 1, 8)):
                z = h*t
                f = 1.22-.30*t+(.022 if i % 2 else 0)
                q = np.c_[r*f*k*1.02*np.cos(a), r*f*1.12*np.sin(a)]
                q[:, 1] = np.where(q[:, 1] < 0, q[:, 1]*(1.12-.10*t), q[:, 1]*.92)-r*.42*(1-t)
                if cloven:  # flat inner wall, pointed toe
                    q[:, 0] = np.where(q[:, 0]*sd < 0, q[:, 0]*.45, q[:, 0])+sd*r*.36
                    q[:, 0] -= sd*np.clip(-q[:, 1]/r, 0, 2)*r*.10
                rows.append(np.c_[q, np.full(n, z)])
            loft(rows, m, soft=38)
        if cloven:
            for sd in sides():
                ball(r*.26, (sd*r*.42, r*1.25, h*1.35), m, s=(.8, .8, 1.25), seg=12, rows=7)


def cupear(l, w, at_, rot, fn, inner, cup=.6, tip=.30, t=.05, m='fur~.4', wide=.45):
    """Cupped ear: base at at_, tip along local +Z, opening towards local -Y; fur outside, bare skin inside."""
    def f(u, v):
        a = math.pi*(u-.5)*(1.15-.35*v)
        h = w/2*max(1e-3, (math.sin(math.pi*min(1, (v*(1-wide)/(1-0)+wide*.72))**.9))**.8*(1-max(0, v-.02)**(2.2/tip*.6)))
        h = max(h, w*.012)
        return h*math.sin(a), cup*w*.5*(1-math.cos(a))*(-1)*(1-v*.75)+cup*w*.30, l*v
    with at(*at_, rot=rot):
        p = sheet(f, 14, 12, m+'#ffffff', w*t, soft=70)
        half = len(p.V)//2
        k = np.arange(len(p.V)) < half
        ya, yb = p.local[:half], p.local[half:]
        front = (ya[:, 1] < yb[:, 1]).mean() > .5
        ins = k if front else ~k
        z = np.clip(p.local[:, 2]/l, 0, 1)[:, None]
        p.tint = np.clip(np.where(ins[:, None], lin(inner)*(.55+.5*z), lin(fn)*(1.05-.25*z)), 0, 1)
        return p


def eyes_(x, y, z, r, look, iris, pupil=.5, slit=1., lid='skin#1d1512', open_=.8, size=.74, white='#d9cbb8'):
    for s in sides():
        eyeball((s*x, y, z), (s*look[0], look[1], look[2]), r, iris, pupil, size, white, slit, lid=lid, open_=open_, seg=22)


def lashes(P, l, m='black', r=.0006):
    for a, b in P:
        tube([a, (np.asarray(a)+b)/2+[0, 0, l*.05], b], [r, r*.8, r*.2], m, 4, 2)


# the horse's skull in metres; other hoofed animals stretch it
def skull(c, mz, chin=None):
    P = [ell((0, -.02, 0), (.080, .110, .088), c), cone((0, -.06, .018), (0, -.30, .004), .076, .058, c), cone((0, -.28, .014), (0, -.50, -.014), .046, .038, c), ell((0, -.555, -.040), (.052, .062, .054), mz),
         ell((0, -.590, -.062), (.036, .030, .030), mz), ell((0, -.550, -.100), (.030, .040, .021), chin or mz)]
    for s in sides():
        P += [ell((s*.044, -.105, -.092), (.040, .100, .086), c), cone((s*.012, -.18, -.070), (s*.010, -.53, -.070), .046, .030, c), cone((s*.030, -.16, -.138), (s*.018, -.46, -.090), .029, .021, c), ell((s*.034, -.572, -.020), (.021, .030, .026), mz, .012), ell((s*.070, -.158, .034), (.022, .044, .020), c, .018),
              cone((s*.064, -.19, -.022), (s*.047, -.36, -.026), .012, .008, c, .016), ell((s*.052, -.045, .035), (.030, .055, .040), c)]
    C = []
    for s in sides():
        C += [ell((s*.094, -.170, .020), (.017, .025, .017), k=.008), cone((s*.050, -.604, -.030), (s*.036, -.590, -.006), .0105, .0075, k=.008), cone((s*.046, -.49, -.080), (s*.004, -.625, -.083), .0040, .0040, k=.006)]
    return P, C


# the horse's trunk in metres, 1.58 m at the withers
def trunk(c, b):
    P = [ell((0, .05, 1.17), (.262, .52, .285), c), ell((0, -.40, 1.17), (.205, .25, .30), c), cone((0, -.36, 1.44), (0, -.08, 1.385), .080, .085, c), ell((0, .28, 1.29), (.195, .30, .185), c), ell((0, .30, 1.03), (.165, .26, .17), b)]
    for s in sides():
        P += [ell((s*.085, -.575, 1.14), (.095, .10, .135), c, .03), ell((s*.095, .47, 1.29), (.145, .25, .20), c), ell((s*.175, -.33, 1.20), (.06, .14, .20), c, .03), cone((s*.13, -.22, .90), (s*.16, .25, .99), .10, .09, b)]
    return P


@asset('creatures', 'horse-chestnut', AN+' open-world-rpg', 'animal mount farm ride')
def _():
    S.budget = 40000
    c, dk, b = '#7a4220', '#241712', '#8f5a34'
    H = 1.58
    P, F = trunk(c, b), []
    for s, d1, d2 in ((1, -.05, .06), (-1, .07, -.07)):
        q, g = foreleg(s, .150, -.40, H, .066, .029, c, dk, dy=d1)
        P += q
        F.append(g)
        q, g = hindleg(s, .155, .52, H, .078, .032, c, dk, dy=d2)
        P += q
        F.append(g)
    P0 = np.array([0, -1.00, 1.93])
    N = [cone((0, -.42, 1.24), (0, -.90, 1.72), .165, .088, c), cone((0, -.34, 1.40), (0, -.90, 1.88), .085, .062, c), cone((0, -.50, 1.12), (0, -.92, 1.62), .135, .072, c)]
    dock = np.array([0, .72, 1.37])
    P += N+[cone(dock-[0, .10, 0], dock+[0, .06, -.10], .055, .036, c)]
    sculpt(P, .055, .0145, 'fur~.35', tol=.0016, blur=.03)
    tinted(lambda V, C: mix(mottle(V, C, .12), C*1.5, step(waves(V, 13, 7), .55, 1.0)*step(V[:, 2], .9, 1.1)*.22))
    with at(*P0, rot=(47, 0, 0)):
        Q, cuts = skull(c, '#33211a')
        sculpt(Q+local(N, P0, 47), .034, .0066, 'fur~.25', cuts, tol=.0007, blur=.02)
        blaze = lambda V: step(.026+.010*waves(V, 14, 3)-np.hypot(V[:, 0], np.maximum(0, abs(V[:, 1]+.29)-.17)*.35), 0, .006)*step(V[:, 2], .005, .02)
        tinted(lambda V, C: mix(mix(mottle(V, C, .1, 8), '#efe8dc', blaze(V)), '#150e0b', np.exp(-(np.linalg.norm((V-[0, -.168, .020])*[0, 1, 1.2]+np.c_[np.abs(V[:, 0])-.09, 0*V[:, 0], 0*V[:, 0]], axis=1)/.030)**2)*.8))
        eyes_(.0765, -.170, .020, .0205, (1, -.42, .02), '#3a1f0e', .62, .62, 'skin#17100d', .74, .86)
        for s in sides():
            cupear(.150, .074, (s*.048, .026, .060), (-14, s*13, s*24), c, '#3a241a', cup=.75)
            lashes([((s*(.100), -.185+.008*i, .034), np.array([s*.122, -.198+.012*i, .032])) for i in range(5)], .02)
        g = [[(rand(-.035, .035), .035, .085), (rand(-.045, .045), -.05, .105), (rand(-.055, .055), -.14, .092), (rand(-.06, .06), rand(-.24, -.18), .070)] for _ in range(34)]
        hair(g, .030, ('#120c0a', '#33211a'), (0, -.08, -.05))
    # mane: a cap along the crest, then three layers of locks falling to the near side
    crest = lambda t: np.array([0, -.36-.58*t, 1.475+.50*t+.030*math.sin(math.pi*t)])
    for k, (o, l, n) in enumerate(((.0, .34, 80), (.012, .30, 80), (.020, .24, 70))):
        li = []
        for i in range(n):
            t = (i+rand())/n
            a = crest(t)
            s = -1 if k < 2 or i % 3 else 1
            w = np.interp(t, [0, 1], [.105, .070])+o
            q = l*rand(.75, 1.12)*(1.1-.3*t)
            li.append([a+[-s*.01, 0, .004], a+[s*w*.55, .01, .012+o*.4], a+[s*w*1.05, .035, -q*.35], a+[s*(w*1.18+rand(0, .015)), .07+rand(-.02, .03), -q]])
        hair(li, .046, ('#0f0a08', '#36231b'), (0, -.55, 1.55), sm=3)
    for r_, l, n in ((.022, 1.0, 60), (.034, .92, 60), (.012, .84, 30)):
        li = []
        for i in range(n):
            a = i*2.4
            o = np.array([math.cos(a), math.sin(a)*.8, 0])*r_
            q = l*rand(.82, 1.06)
            b_ = dock+[0, .045, -.05]
            li.append([b_+o*.6, b_+o*1.4+[0, .055, -.12*q], b_+o*2.0+[rand(-.015, .015), .075, -.40*q], b_+o*1.9+[rand(-.02, .02), .045, -.74*q], b_+o*rand(.6, 1.6)+[rand(-.02, .02), .01, -1.0*q]])
        hair(li, .048, ('#0f0a08', '#38251c'), (0, .77, .9))
    for g in F:
        hoofs(g, .054, .078)


@asset('creatures', 'cow-dairy', AN, 'animal cattle farm milk')
def _():
    S.budget = 40000
    c, bk, pk = '#ece6da', '#1c1917', '#dca594'
    H = 1.42
    P = scaled(trunk(c, c), 1.16, 1.04, .90)
    P += [ell((0, .10, .92), (.30, .50, .27), c), ell((0, -.62, .92), (.07, .12, .20), c), cone((0, -.30, 1.315), (0, .52, 1.325), .075, .080, c), ell((0, .40, .66), (.15, .17, .14), '#e8b8a8', .03)]
    for s in sides():
        P += [ell((s*.215, .40, 1.300), (.045, .070, .040), c, .035), ell((s*.09, .74, 1.255), (.045, .060, .040), c, .03)]
    F = []
    for s, d1, d2 in ((1, -.03, .03), (-1, .04, -.05)):
        q, g = foreleg(s, .165, -.42, H, .068, .033, c, c, dy=d1, carpus=.31, fet=.115)
        P += q
        F.append(g)
        q, g = hindleg(s, .175, .54, H, .080, .036, c, c, dy=d2, hock=.355, fet=.12)
        P += q
        F.append(g)
    P0 = np.array([0, -1.04, 1.36])
    N = [cone((0, -.46, 1.08), (0, -.92, 1.28), .185, .115, c), cone((0, -.36, 1.27), (0, -.94, 1.36), .080, .075, c), cone((0, -.56, .92), (0, -.94, 1.18), .10, .065, c)]
    folds = lambda q: .006*np.maximum(0, np.sin(q[..., 1]*70+q[..., 2]*20))*np.exp(-((q[..., 1]+.72)/.12)**2)*(np.abs(q[..., 0]) < .15)
    sculpt(P+N, .06, .0155, 'fur~.35', tol=.0017, blur=.03, disp=folds)
    R_ = rotm((38, 0, 0))

    def patches(V, C):
        n = waves(V*[1, 1, .8], 2.6, 11, 4)+.25*waves(V, 9, 5)+.12*waves(V, 26, 6)
        k = step(n, .13, .165)*step(V[:, 2], .50, .58)*(1-step(np.abs(C-lin('#e8b8a8')).sum(1), .3, .08))
        return mix(mix(mottle(V, C, .07), '#a08a68', step(-V[:, 2]+.12*waves(V, 8, 3), -.34, -.10)*.45), bk, k)
    tinted(patches)
    with at(*P0, rot=(38, 0, 0)):
        Q = [ell((0, .005, .020), (.118, .090, .090), bk), cone((0, -.04, .022), (0, -.26, .0), .098, .078, bk), cone((0, -.25, .0), (0, -.41, -.022), .072, .060, c), ell((0, -.475, -.036), (.080, .062, .064), pk), ell((0, -.465, -.104), (.048, .050, .022), pk),
             ell((0, .010, .095), (.075, .050, .040), bk)]
        C = []
        for s in sides():
            Q += [ell((s*.062, -.10, -.090), (.044, .095, .082), bk), cone((s*.022, -.16, -.070), (s*.026, -.45, -.078), .056, .040, bk), cone((s*.042, -.15, -.125), (s*.030, -.40, -.095), .034, .027, bk), ell((s*.086, -.145, .034), (.024, .044, .022), bk, .020), ell((s*.050, -.505, -.022), (.030, .032, .030), pk, .014)]
            C += [ell((s*.106, -.155, .020), (.016, .025, .016), k=.008), cone((s*.062, -.548, -.036), (s*.040, -.538, -.004), .0125, .0090, k=.008), cone((s*.074, -.39, -.082), (s*.004, -.545, -.088), .0045, .0045, k=.006)]
        sculpt(Q+local([dict(q, c=bk) for q in N], P0, 38), .036, .0072, 'fur~.25', C, tol=.0008, blur=.016)
        blaze = lambda V: step(.040+.012*waves(V, 12, 3)-np.abs(V[:, 0])*np.interp(V[:, 1], [-.42, -.30, -.1, .02], [.35, .8, 1, 1.3]), 0, .008)*step(V[:, 2]-.06*np.clip(-V[:, 1]-.2, 0, 1), -.05, .0)
        tinted(lambda V, C: np.where((V[:, 1] > .03+.02*waves(V, 20, 3))[:, None], patches(V @ R_.T+P0, np.repeat(lin(c)[None], len(V), 0)), mix(mottle(V, C, .08, 8), '#efe9de', blaze(V)*step(V[:, 1], -.415, -.405))))
        wet = S.parts[-1]
        wet.tint = np.clip(mix(wet.tint, '#4a2c28', step(waves(wet.local, 30, 8), .5, .9)*step(-wet.local[:, 1], .44, .48)*.45), 0, 1)
        eyes_(.0905, -.155, .020, .0215, (1, -.45, .02), '#2a160c', .66, .6, 'skin#17100d', .74, .86)
        for s in sides():
            cupear(.185, .105, (s*.108, .005, .040), (6, s*96, s*4), bk, '#d9a595', cup=.55)
            tube([(s*.066, .012, .110), (s*.112, .015, .128), (s*.160, -.008, .162), (s*.170, -.050, .212)], [.0250, .0220, .0150, .0020], 'gloss~.6#cdbf9c', 14, 5)
            tube([(s*.158, -.010, .160), (s*.168, -.032, .185), (s*.170, -.051, .213)], [.0158, .0108, .0024], 'gloss#3a332b', 12, 4)
            with at(s*.205, -.018, .020, (6, 0, s*8)):
                rextr(rrect(.036, .046, .008), .004, .0015, m='plastic#f0c020')
                text('27', .018, (0, -.0022, -.010), 'black', t=.0008)
            lashes([((s*.130, -.172+.009*i, .036), np.array([s*.154, -.188+.013*i, .032])) for i in range(6)], .02)
        g = [[(rand(-.05, .05), .02, .125), (rand(-.06, .06), -.03, .134), (rand(-.065, .065), -.075, .118), (rand(-.07, .07), -.115, .102)] for _ in range(40)]
        hair(g, .026, ('#0f0d0c', '#2e2825'), (0, -.05, 0))
    t = np.array([0, .775, 1.27])
    q = [t-[0, .10, .01], t+[0, .015, .0], t+[0, .055, -.16], t+[0, .045, -.50], t+[0, .055, -.76]]
    p = tube(q, [.046, .034, .023, .016, .013], 'fur~.35'+c, 12)
    e = np.array(q[-1])
    for r_, n in ((.010, 26), (.018, 30)):
        hair([[e+[0, 0, .06], e+[math.cos(i*2.4)*r_*1.6, math.sin(i*2.4)*r_*1.4, -.04], e+[math.cos(i*2.4)*r_*2.3, math.sin(i*2.4)*r_*2, -.14], e+[math.cos(i*2.4)*r_*rand(.4, 1.6), math.sin(i*2.4)*r_, -rand(.22, .30)]] for i in range(n)], .028, ('#141110', '#3a322e'), tuple(e-[0, 0, .1]))
    for i in sides():
        for j in sides():
            x, y = i*.062, .40+j*.066
            tube([(x, y, .565), (x*1.05, y, .520), (x*1.05, y, .485), (x*1.05, y, .474)], [.022, .0165, .0135, .008], 'skin#dfa898', 12, 4)
    for g in F:
        hoofs(g, .060, .070, 'gloss~.4#2b2520', True)


@asset('creatures', 'pig-pink', AN, 'animal farm')
def _():
    S.budget = 40000
    c, d = '#dfa08f', '#c97f72'
    H = .80
    P = [ell((0, .06, .53), (.215, .46, .225), c), ell((0, -.30, .53), (.205, .25, .225), c), ell((0, .40, .55), (.195, .22, .205), c), cone((0, -.25, .685), (0, .30, .700), .075, .080, c), ell((0, .06, .39), (.17, .38, .12), '#e8b3a3')]
    F = []
    for s, d1, d2 in ((1, -.03, .025), (-1, .03, -.03)):
        q, g = foreleg(s, .125, -.31, H, .058, .0275, c, c, dy=d1, carpus=.255, fet=.115, elbow=.46, sho=.60)
        P += q
        F.append(g)
        q, g = hindleg(s, .130, .36, H, .070, .0285, c, c, dy=d2, hock=.285, fet=.12, stifle=.47, hip=.76)
        P += q
        F.append(g)
    for i in range(12):  # two rows of teats
        P.append(ell(((-1)**i*.055, -.16+(i//2)*.082, .278-.010*math.cos((i//2-2.5)*.7)), (.0085, .0085, .016), d, .010))
    P0 = np.array([0, -.62, .60])
    N = [cone((0, -.36, .56), (0, -.55, .585), .205, .150, c), cone((0, -.40, .46), (0, -.56, .50), .165, .115, c)]
    fold = lambda q: -.007*np.exp(-((q[..., 1]+.455+.10*(q[..., 2]-.55))/.010)**2)-.005*np.exp(-((q[..., 1]+.405+.16*(q[..., 2]-.55))/.009)**2)
    sculpt(P+N, .045, .0105, 'skin', tol=.0012, blur=.02, disp=fold)
    mud = lambda V: step(.19+.05*waves(V, 11, 3), V[:, 2], V[:, 2]+.05)
    tinted(lambda V, C: mix(mix(mottle(V, C, .10, 5), '#c8705f', step(waves(V, 7, 9), .4, 1.1)*.25), '#7a5a44', np.clip(mud(V)*.6+step(waves(V, 5, 12), .75, 1.0)*step(-V[:, 2], -.62, -.40)*.4, 0, .8)))
    body = S.parts[-1]
    with at(*P0, rot=(17, 0, 0)):
        Q = [ell((0, -.01, .010), (.118, .115, .120), c), cone((0, -.08, -.004), (0, -.235, -.046), .092, .058, c), ell((0, -.272, -.052), (.057, .017, .050), d, .010), cone((0, -.10, -.098), (0, -.225, -.104), .060, .031, c)]
        C = []
        for s in sides():
            Q += [ell((s*.072, -.045, -.080), (.066, .095, .075), c), ell((s*.066, -.108, .046), (.026, .034, .012), c, .022), cone((s*.055, -.14, -.030), (s*.035, -.24, -.040), .030, .022, c)]
            C += [ell((s*.0205, -.296, -.050), (.0095, .022, .0140), k=.006), ell((s*.090, -.128, .030), (.013, .016, .0115), k=.007), cone((s*.080, -.135, -.092), (s*.010, -.262, -.0935), .0038, .0038, k=.006)]
        ridges = lambda q: -.0022*np.maximum(0, np.cos((q[..., 1]+.17)*230))*np.exp(-((q[..., 1]+.185)/.035)**2)*(q[..., 2] > -.045)
        sculpt(Q+local(N, P0, 17), .030, .0056, 'skin', C, tol=.0006, blur=.012, disp=ridges)
        tinted(lambda V, C: mix(mottle(V, C, .10, 9), '#8a4a40', np.clip(np.exp(-(np.linalg.norm(np.c_[np.abs(V[:, 0])-.0205, V[:, 1]+.292, V[:, 2]+.050], axis=1)/.013)**2)+.6*np.exp(-(np.linalg.norm(np.c_[np.abs(V[:, 0])-.086, V[:, 1]+.125, V[:, 2]-.030], axis=1)/.017)**2), 0, 1)*.75))
        face = S.parts[-1]
        eyes_(.0815, -.122, .0300, .0128, (.95, -1, .06), '#5a3a22', .5, 1., 'skin~.5#cf8c7c', .66, .74)
        for s in sides():
            p = cupear(.150, .135, (s*.070, -.005, .095), (30, s*30, s*8), c, '#d98a7c', cup=.42, m='skin')
            V = p.local  # the tip flops forward
            f = np.clip(V[:, 2]/.15-.35, 0, 1)
            M = S.stack[-1]
            q = p.V.copy()
            q += (M[:3, :3] @ np.array([0, -1., -.55]))[None]*(f**1.6*.085)[:, None]
            p.V = q
            lashes([((s*.090+s*.004*i, -.138+.004*i, .041), np.array([s*.097+s*.007*i, -.154+.004*i, .041])) for i in range(4)], .01, 'skin#e8cdb8', .0005)
    t = np.linspace(0, 1, 44)
    a = t*2.1*TAU
    r = .010+.024*np.minimum(1, t*3)*(1-.45*t)
    tube(np.c_[r*np.sin(a), .59+t*.085, .62+r*np.cos(a)-.02*t], [.017, .012, .010, .0085, .003], 'skin'+c, 10, 0)
    back = lambda P: np.tile([0, .95, -.25], (len(P), 1))
    fur(.026, back, [body], 1500, .20, .22, lambda P: (P[:, 2] > .42), tip=1.25)
    fur(.016, lambda P: np.tile([0, .9, -.2], (len(P), 1)), [face], 420, .2, .25, lambda P: (P[:, 1] > -.78), tip=1.25)
    for g in F:
        hoofs(g, .0385, .044, 'gloss~.4#4a3630', True)


@asset('creatures', 'sheep-woolly', AN, 'animal farm wool lamb')
def _():
    S.budget = 44000
    w, dk = '#ece4d2', '#2b2522'
    H = .78
    P = [ell((0, .04, .52), (.205, .39, .205), w), ell((0, -.27, .53), (.185, .19, .205), w), ell((0, .34, .53), (.185, .18, .19), w)]
    N = [cone((0, -.34, .60), (0, -.50, .76), .155, .098, w), cone((0, -.36, .50), (0, -.50, .68), .13, .085, w)]
    L_, F = [], []
    for s, d1, d2 in ((1, -.03, .03), (-1, .03, -.03)):
        q, g = foreleg(s, .105, -.27, H, .036, .0185, dk, dk, dy=d1, carpus=.30, fet=.115)
        L_ += q[2:]
        F.append(g)
        q, g = hindleg(s, .108, .33, H, .044, .0195, dk, dk, dy=d2, hock=.33, fet=.12)
        L_ += q[2:]
        F.append(g)
    sculpt(L_, .03, .0085, 'fur~.3', tol=.0009, blur=.01)
    tinted(lambda V, C: mottle(V, C, .14, 9))
    # fleece: packed curls pushed out of a soft cushion, fuzz over the top
    from scipy.spatial import cKDTree
    G_ = S.rng.uniform((-.30, -.62, .25), (.30, .62, .95), (5200, 3))
    keep, tr = [], None
    for i in range(0, len(G_), 400):  # thin out to an even spacing
        q = G_[i:i+400]
        if keep:
            q = q[cKDTree(np.vstack(keep)).query(q)[0] > .034]
        q = q[[j for j in range(len(q)) if not any(np.linalg.norm(q[j]-q[:j], axis=1) < .034)]]
        keep.append(q)
    tr = cKDTree(np.vstack(keep))

    def curl(q):
        p_ = q.reshape(-1, 3)
        d_, j = tr.query(p_)
        o = p_-tr.data[j]
        u = np.sin(d_*420+np.arctan2(o[:, 2], o[:, 1])*pick_sign[j])
        return (.022*np.sqrt(np.clip(1-(d_/.031)**2, 0, 1))+.0028*u+.008*waves(p_, 9, 4)).reshape(q.shape[:-1])
    pick_sign = np.where(np.arange(len(tr.data)) % 2, 1, -1)
    sculpt(P+N+[ell((s*.115, .33, .50), (.10, .14, .13), w) for s in sides()]+[ell((s*.105, -.27, .47), (.085, .10, .12), w) for s in sides()]+[ell((0, .55, .56), (.052, .050, .085), w)], .05, .0088, 'fur~.3', tol=.0011, disp=curl)
    tinted(lambda V, C: mix(C*(.66+.42*np.clip((curl(V)-.004)/.020, 0, 1))[:, None], '#a89470', step(-V[:, 2]+.05*waves(V, 9, 3), -.44, -.30)*.5))
    fur(.024, lambda P: S.rng.normal(0, 1, P.shape), None, 1500, .8, .30, vary=.10, tip=1.05)
    P0 = np.array([0, -.565, .855])
    with at(*P0, rot=(36, 0, 0)):
        Q, C = skull(dk, '#3a302c')
        k_ = (.78, .50, .66)
        Q, C = scaled(Q, *k_), scaled(C, *k_)
        Q += [ell((0, -.17, .022), (.030, .070, .022), dk)]
        sculpt(Q+local([dict(q, c=dk, r=tuple(np.array(q['r'])*.75)) for q in N], P0, 36), .020, .0046, 'fur~.2', C, tol=.0005, blur=.008)
        tinted(lambda V, C: mottle(V, C, .16, 14))
        eyes_(.0555, -.0850, .0140, .0135, (1, -.5, .05), '#c79a3e', .62, 1, 'skin#15110f', .78, .84)
        for s in sides():
            cupear(.115, .056, (s*.052, .008, .034), (14, s*104, s*6), dk, '#7a5a50', cup=.6)
        for i in range(30):  # woolly topknot
            a, r = i*2.4, .056*math.sqrt(i/30)
            blob(rand(.013, .020), (r*math.cos(a), .012+r*math.sin(a), .066-3.2*r*r), 'fur~.3'+pick('#c9bfa9', '#bfb49c'), n=.22, freq=5, sub=2)
    for g in F:
        hoofs(g, .0265, .034, 'gloss~.4#1b1715', True)


def dogskull(c, w, wide=1.):
    """Wolf skull in metres, .30 long; foxes narrow it."""
    P = [ell((0, 0, .012), (.074, .085, .066), c), cone((0, -.04, .022), (0, -.105, .006), .054, .040, c), cone((0, -.10, -.004), (0, -.215, -.020), .033, .0225, c), ell((0, -.222, -.020), (.0215, .024, .021), c)]
    C = []
    for s in sides():
        P += [ell((s*.046, -.010, -.026), (.038, .060, .044), w), cone((s*.022, -.055, -.054), (s*.010, -.200, -.0495), .019, .0115, w), ell((s*.0335, -.080, .036), (.017, .024, .0105), c, .010), ell((s*.0155, -.165, -.034), (.0135, .050, .0145), w, .010)]
        C += [ell((s*.0440, -.1035, .0165), (.0125, .0125, .0090), k=.006), cone((s*.036, -.098, -.0455), (s*.004, -.236, -.0400), .0026, .0026, k=.004)]
    return P, C


def nose(p, s, m='gloss~.3#17110f'):
    with at(*p, s=s):
        sculpt([ell((0, 0, .003), (.0165, .0105, .0095)), ell((0, -.002, -.007), (.0095, .009, .0075))], .006, .0022, m, [ell((q*.0085, -.0090, .001), (.0042, .006, .0034), k=.002) for q in sides()], tol=.0002)


def whisk(s, x, y, z, l, m='black', n=6, r=.0006):
    for i in range(n):
        a = math.radians(-30+60*(i % 3)/2)
        q = np.array([s*x, y+l*.10*(i//3), z-l*.05*(i % 3)])
        tube([q, q+[s*l*.5, -l*.05, l*.12*math.sin(a)], q+[s*l*.95, l*.18, l*.36*math.sin(a)-l*.08]], [r, r*.8, r*.25], m, 4, 3)


def canid(k, coat, belly, sock, iris, thin, legs, tail, tail_r, tipc, dark, furl, ear, earin, neck, n1, n2, stripe=.5, lids='skin#17100d'):
    """Fox or wolf: wolf bones scaled by k, with thin the sideways share."""
    kx = k*thin
    H = .84*k
    B = scaled([ell((0, -.27, .585), (.112, .195, .165), coat), ell((0, -.02, .600), (.105, .27, .135), coat), ell((0, .19, .645), (.082, .17, .092), coat), ell((0, .33, .655), (.092, .13, .105), coat), cone((0, -.28, .745), (0, .02, .725), .050, .050, coat),
                ell((0, -.405, .575), (.075, .080, .115), belly), ell((0, -.20, .470), (.070, .20, .060), belly)], kx, k, k)
    F = []
    for s, d1, d2 in ((1, -.07*k, .05*k), (-1, .05*k, -.07*k)):
        q, g = foreleg(s, .082*kx, -.29*k, H, .040*k*legs, .0205*k*legs, coat, sock, 'paw', d1, carpus=.19, elbow=.55)
        B += q+paw(g, .030*k*legs, sock)
        F.append((g, True))
        q, g = hindleg(s, .085*kx, .32*k, H, .046*k*legs, .0205*k*legs, coat, sock, 'paw', d2, hock=.27, stifle=.55, hip=.80)
        B += q+paw(g, .028*k*legs, sock, False)
        F.append((g, False))
    P0 = np.array([0, *neck])
    N = [cone((0, -.31*k, .665*k), P0+[0, .055*k, -.010*k], .112*k*(thin+1)/2, .072*k, coat), cone((0, -.36*k, .570*k), P0+[0, .045*k, -.055*k], .095*k*(thin+1)/2, .058*k, belly)]
    Tq = spline([np.array([0, *q]) for q in tail], 4)
    r = np.interp(np.linspace(0, 1, len(Tq)), [0, .15, .5, .82, 1], np.array([.42, .55, .80, .60, .18])*tail_r)
    B += [cone(a, b, ra, rb, coat if i < len(Tq)*.70 else tipc) for i, (a, b, ra, rb) in enumerate(zip(Tq, Tq[1:], r, r[1:]))]
    sculpt(B+N, .030*k, .0088*k**.8, 'fur~.4', tol=.0011*k, blur=.022*k)

    def coatmap(V, C):
        C = mottle(V, C, .12, 5/H)
        if dark:
            top = step(V[:, 2], H*.70, H*.92)*step(V[:, 1], -.52*k, -.30*k)*step(-V[:, 1], -.42*k, -.30*k)
            C = mix(C, dark, np.clip(top*(stripe+.35*waves(V, 11/H, 8)), 0, .9))
        return C
    tinted(coatmap)
    body = S.parts[-1]
    t0 = Tq[len(Tq)//6]

    def flow(P):
        f = np.tile([0, .9, -.35], (len(P), 1))+np.c_[np.sign(P[:, 0])*0, 0*P[:, 0], -.5*step(np.abs(P[:, 0]), .05*kx, .12*kx)]
        q = (P[:, 1] > t0[1]) & (P[:, 1] > .40*k)
        if q.any():
            i = np.argmin(((P[q][:, None]-Tq[None, :-1])**2).sum(-1), 1)
            f[q] = (Tq[1:]-Tq[:-1])[i]/np.linalg.norm(Tq[1:]-Tq[:-1], axis=1)[i][:, None]
        chest = (P[:, 1] < -.36*k) & (P[:, 2] < P0[2]-.02*k)
        f[chest] = [0, .10, -1]
        f[P[:, 2] < H*.40] = [0, .12, -1]
        return f

    def length(P):
        z = P[:, 2]/H
        l = furl*np.interp(z, [0, .12, .35, .55, .9], [.16, .26, .50, 1.0, 1.0])
        l = np.where((P[:, 1] < -.30*k) & (z > .62), l*1.35, l)
        q = (P[:, 1] > t0[1]) & (P[:, 1] > .40*k)
        return np.where(q, furl*1.45, l)
    fur(length, flow, [body], n1, .72, .17, lambda P: (P[:, 2] > H*.25), vary=.18)
    fur(lambda P: length(P)*.8, flow, [body], n1//2, .6, .28, lambda P: (P[:, 2] > H*.45), vary=.22, tip=1.25)
    with at(*P0, rot=(17, 0, 0), s=k):
        Q, C = dogskull(coat, belly)
        ks = (thin**.5, 1.08 if thin < .9 else 1., 1)
        Q, C = scaled(Q, *ks), scaled(C, *ks)
        sculpt(Q+local(N, P0, 17, k), .020, .0040, 'fur~.3', C, tol=.00045, blur=.009)

        def face(V, C):
            C = mottle(V, C, .10, 16)
            x = np.abs(V[:, 0])
            if dark:
                C = mix(C, dark, step(V[:, 2], .040, .062)*step(V[:, 1], -.13, -.05)*.45)
                C = mix(C, dark, np.exp(-(x/.010)**2)*step(-V[:, 1], .06, .11)*step(V[:, 2], -.004, .01)*.35)
            C = mix(C, belly, np.exp(-(np.linalg.norm(np.c_[x-.030, V[:, 1]+.096, V[:, 2]-.040], axis=1)/.011)**2)*.75)
            e = np.linalg.norm(np.c_[x-.041*ks[0], (V[:, 1]+.100*ks[1])*.85, (V[:, 2]-.0165)*1.25], axis=1)
            C = mix(C, '#120d0b', step(-e, -.0185, -.0125))
            return mix(C, '#1a1310', np.exp(-((V[:, 2]+.0445-.055*(V[:, 1]+.10)*-1*.0)/.0022)**2)*step(-V[:, 1], .10, .12)*step(.034-x, 0, .005)*.7)
        tinted(face)
        head = S.parts[-1]
        eyes_(.0385*ks[0], -.0985*ks[1], .0165, .0118, (.62, -1, .05), iris, .42, 1, lids, .74, .80)
        nose((0, -.2435*ks[1], -.0125), 1.0)
        el, ew = ear
        for s in sides():
            cupear(el, ew, (s*.040*ks[0], .008, .058), (-6, s*14, s*18), coat, earin, cup=.68, tip=.42, m='fur~.3')
            e = S.parts[-1]
            whisk(s, .017*ks[0], -.200*ks[1], -.030, .075)
        G = lambda P: (np.asarray(P)-P0) @ rotm((17, 0, 0))/k

        def fflow(P):
            q = G(P)
            f = np.c_[np.sign(q[:, 0])*np.clip(np.abs(q[:, 0])*9, 0, .7), np.ones(len(q)), .10-np.clip(-q[:, 2]*14, 0, 1.1)]
            f[q[:, 1] > .02] += [0, .1, -.5]
            return f @ rotm((17, 0, 0)).T

        def flen(P):
            q = G(P)
            return k*np.interp(q[:, 1], [-.24, -.15, -.09, -.03, .05], [.007, .010, .016, .030, .050])*np.where((np.abs(q[:, 0]) > .040) & (q[:, 2] < .02) & (q[:, 1] > -.06), 1.35, 1)

        def fok(P):
            q = G(P)
            x = np.abs(q[:, 0])
            return (np.linalg.norm(np.c_[x-.041*ks[0], q[:, 1]+.100*ks[1], (q[:, 2]-.0165)*1.2], axis=1) > .0175) & (q[:, 1] > -.045-.6*np.clip(-q[:, 2], 0, .05)) & (q[:, 1] < .085)
        fur(flen, fflow, [head], n2, .62, .16, fok, vary=.12, tip=1.04)
        # hair filling the ears
        for s in sides():
            hair([[(s*(.040*ks[0]+rand(-.016, .016)), -.010, .064), (s*(.044*ks[0]+rand(-.012, .014)), -.020, .064+el*rand(.25, .4)), (s*(.050*ks[0]+rand(-.010, .012)), -.018, .064+el*rand(.45, .75))] for _ in range(16)], .010, (earin, '#f3ebdf'), (0, .05, .08))
    for g, f in F:
        nails(g, (.030 if f else .028)*k*legs, f)


@asset('creatures', 'red-fox', AN+' stealth-action', 'animal forest wild')
def _():
    S.budget = 46000
    canid(.50, '#c4622a', '#efe6d8', '#231914', '#c98a2a', .84, .80, [(.17, .335), (.25, .325), (.36, .255), (.48, .190), (.60, .185), (.68, .215)], .078, '#f4ede0', '#8a3c18', .034, (.092, .066), '#efe2cc',
          (-.335, .490), 1900, 900, .22)


@asset('creatures', 'grey-wolf', AN+' survival-crafting', 'animal forest enemy wild')
def _():
    S.budget = 46000
    canid(1.0, '#8d877d', '#d6cdbc', '#b3a890', '#d8a634', 1.0, 1.0, [(.40, .690), (.47, .665), (.54, .540), (.57, .400), (.59, .270), (.61, .200)], .072, '#33302c', '#2e2b28', .068, (.090, .062), '#c9baa2',
          (-.62, .930), 2000, 950, .62)


@asset('creatures', 'red-deer-stag', AN+' survival-crafting', 'animal forest wild antlers')
def _():
    S.budget = 40000
    c, b, sk = '#8a5630', '#c9aa84', '#6a4630'
    H = 1.24
    P = scaled(trunk(c, b), .66, .74, .785)
    F = []
    for s, d1, d2 in ((1, -.05, .05), (-1, .06, -.06)):
        q, g = foreleg(s, .100, -.29, H, .042, .0180, c, sk, dy=d1, carpus=.345, fet=.12)
        P += q
        F.append(g)
        q, g = hindleg(s, .105, .385, H, .054, .0195, c, sk, dy=d2, hock=.385, fet=.13)
        P += q
        F.append(g)
    P0 = np.array([0, -.66, 1.625])
    m_ = '#5f3b24'
    N = [cone((0, -.30, 1.02), (0, -.60, 1.52), .125, .062, m_), cone((0, -.26, 1.12), (0, -.60, 1.59), .070, .046, m_), cone((0, -.36, .92), (0, -.60, 1.46), .100, .052, m_)]
    P += N+[ell((0, .575, 1.075), (.032, .034, .060), '#dcc49c')]
    sculpt(P, .040, .0112, 'fur~.3', tol=.0012, blur=.024)
    tinted(lambda V, C: mix(mix(mottle(V, C, .13, 5), '#e0caa2', step(V[:, 1], .475, .52)*step(V[:, 2], .86, .92)*.9), '#3f2616', np.exp(-(V[:, 0]/.022)**2)*step(V[:, 2], 1.0, 1.1)*step(V[:, 1], -.3, -.1)*.6))
    body = S.parts[-1]
    nk = lambda P: (P[:, 1] < -.27) & (P[:, 2] > .86)
    fur(lambda P: np.where(nk(P), .105, .030), lambda P: np.where(nk(P)[:, None], [0, .25, -1.], [0, .8, -.55]), [body], 1300, .62, .15, lambda P: nk(P) & (P[:, 2] < 1.60), vary=.22)
    fur(.028, (0, .85, -.5), [body], 1500, .7, .10, lambda P: ~nk(P) & (P[:, 2] > .62), vary=.12, tip=1.06)
    with at(*P0, rot=(33, 0, 0)):
        Q, C = skull(c, '#4a3222', b)
        k_ = (.72, .60, .60)
        Q, C = scaled(Q, *k_), scaled(C, *k_)
        Q += [cone((s*.026, .0, .035), (s*.034, .008, .068), .020, .017, c, .012) for s in sides()]
        sculpt(Q+local(N, P0, 33), .020, .0046, 'fur~.2', C, tol=.0005, blur=.010)
        tinted(lambda V, C: mix(mix(mottle(V, C, .1, 14), '#17100d', step(.026-np.hypot(V[:, 0]*.8, (V[:, 1]+.360)*.9), 0, .006)*step(V[:, 2], -.046, -.036)), '#17100d', np.exp(-(np.linalg.norm(np.c_[np.abs(V[:, 0])-.062, (V[:, 1]+.102)*.8, V[:, 2]-.012], axis=1)/.0155)**2)*.8))
        eyes_(.0580, -.1020, .0125, .0150, (1, -.42, .04), '#2f1a0e', .66, .62, 'skin#17100d', .76, .86)
        for s in sides():
            cupear(.150, .066, (s*.046, .030, .040), (-4, s*66, s*8), c, '#d9c3a2', cup=.62)
            hair([[(s*(.055+rand(0, .02)), .018+rand(-.01, .01), .046), (s*(.09+rand(0, .02)), .010, .062), (s*(.125+rand(0, .03)), .012, .074+rand(-.01, .01))] for _ in range(14)], .010, ('#cdb490', '#efe2c8'), (0, .05, 0))
    hm = 'wood~.18#8a7050'
    for s in sides():
        a = P0+np.array([s*.036, -.022, .062])
        beam_ = spline([a, a+[s*.035, .035, .075], a+[s*.13, .125, .22], a+[s*.215, .125, .42], a+[s*.225, .045, .62], a+[s*.19, -.03, .75]], 7)
        n = len(beam_)
        r = np.interp(np.linspace(0, 1, n), [0, .08, .55, .9, 1], [.0215, .0185, .0145, .009, .002])
        # beam with pearled ridges running along it
        T = np.gradient(beam_, axis=0)
        T /= np.linalg.norm(T, axis=1)[:, None]
        v = np.cross([0, 1., .2], T)
        v /= np.linalg.norm(v, axis=1)[:, None]
        u = np.cross(T, v)
        aa = np.arange(20)*TAU/20
        rows = [beam_[i]+v[i]*(np.cos(aa)*r[i]*(1+.085*np.cos(5*aa+i*.22)+.04*np.sin(i*2.1+3*aa)))[:, None]+u[i]*(np.sin(aa)*r[i]*(1+.085*np.cos(5*aa+i*.22)))[:, None] for i in range(n)]
        loft(rows, hm, soft=45)
        for i in range(13):  # burr
            with at(*(a+[s*.004, .003, .010]), rot=(0, s*24, i*360/13)):
                blob(.0062, (.0235, 0, 0), hm, (1.1, 1, .8), n=.25, freq=4, sub=1)
        for f, d in ((.045, (.030, -.185, .060)), (.17, (.035, -.150, .085)), (.44, (.050, -.150, .090)), (.72, (.080, .055, .140)), (.80, (-.018, -.115, .125)), (.90, (.045, .065, .095))):
            c0 = beam_[int(f*(n-1))]
            d = np.array(d)*[s, 1, 1]
            tube([c0-d*.02, c0+d*.40-[0, 0, .018], c0+d*.78+[0, 0, .004], c0+d+[0, 0, .038]], [.0128, .0105, .0068, .0012], 'wood~.18#a88f68', 11, 5)
            tube([c0+d*.78+[0, 0, .004], c0+d*.92+[0, 0, .024], c0+d*1.002+[0, 0, .040]], [.0070, .0044, .0010], 'gloss#e4d8bc', 9, 4)
    for g in F:
        hoofs(g, .0300, .046, 'gloss~.4#1e1814', True)


@asset('creatures', 'brown-bear', AN+' survival-crafting', 'animal forest enemy wild grizzly')
def _():
    S.budget = 46000
    c, d, lt = '#5f4027', '#33221a', '#8a6540'
    H = 1.08
    P = [ell((0, -.34, .74), (.265, .30, .285), c), ell((0, .05, .72), (.285, .42, .275), c), ell((0, .42, .75), (.265, .27, .255), c), ell((0, -.28, 1.02), (.165, .25, .135), lt), cone((0, -.10, .96), (0, .40, .92), .13, .15, c), ell((0, .05, .53), (.21, .36, .15), d)]
    F = []
    for s, d1, d2 in ((1, -.10, .07), (-1, .08, -.08)):
        q, g = foreleg(s, .190, -.36, H, .100, .062, c, d, 'paw', d1, carpus=.13, elbow=.50)
        P += q+paw(g, .066, d, True, 1.1)
        F.append((g, True))
        q, g = hindleg(s, .195, .42, H, .112, .060, c, d, 'paw', d2, hock=.165, stifle=.42, hip=.72)
        P += q+paw(g, .062, d, False, 1.35)
        F.append((g, False))
    P0 = np.array([0, -.90, .93])
    N = [cone((0, -.42, .80), (0, -.78, .90), .235, .165, c), cone((0, -.36, .98), (0, -.80, .97), .13, .11, c), cone((0, -.50, .66), (0, -.80, .82), .17, .11, c)]
    P += N+[ell((0, .70, .80), (.055, .055, .075), c)]
    sculpt(P, .07, .0175, 'fur~.5', tol=.0022, blur=.05)
    tinted(lambda V, C: mix(mottle(V, C, .18, 4), '#a07a4c', step(V[:, 2], .84, 1.12)*.40))
    body = S.parts[-1]

    def flow(P):
        f = np.tile([0, .8, -.45], (len(P), 1))-np.c_[0*P[:, 0], 0*P[:, 0], .9*step(np.abs(P[:, 0]), .10, .28)]
        f[P[:, 2] < .42] = [0, .15, -1]
        f[(P[:, 1] < -.55) & (P[:, 2] < .85)] = [0, .15, -1]
        return f
    ln = lambda P: np.interp(P[:, 2], [0, .08, .25, .45, .8, 1.15], [.018, .03, .075, .105, .100, .115])
    fur(ln, flow, [body], 2300, .66, .16, lambda P: P[:, 2] > .055, vary=.24)
    fur(lambda P: ln(P)*.75, flow, [body], 1100, .55, .27, lambda P: P[:, 2] > .40, vary=.28, tip=1.35)
    with at(*P0, rot=(14, 0, 0)):
        m2 = '#93704c'
        Q = [ell((0, .005, .022), (.128, .125, .112), c), cone((0, -.06, .034), (0, -.150, .004), .092, .066, c), cone((0, -.145, -.008), (0, -.285, -.034), .056, .042, m2), ell((0, -.292, -.032), (.041, .036, .038), m2), cone((0, -.10, -.070), (0, -.255, -.078), .052, .024, m2)]
        C = []
        for s in sides():
            Q += [ell((s*.082, -.015, -.038), (.066, .092, .076), c), ell((s*.052, -.128, .056), (.032, .036, .014), c, .016), ell((s*.024, -.215, -.052), (.024, .060, .022), m2, .012)]
            C += [ell((s*.0625, -.1640, .0275), (.0135, .0140, .0110), k=.007), cone((s*.056, -.145, -.0700), (s*.006, -.318, -.0640), .0036, .0036, k=.006)]
        sculpt(Q+local(N, P0, 14), .032, .0066, 'fur~.3', C, tol=.0008, blur=.018)
        tinted(lambda V, C: mix(mottle(V, C, .13, 9), '#120c0a', np.exp(-(np.linalg.norm(np.c_[np.abs(V[:, 0])-.058, V[:, 1]+.155, (V[:, 2]-.0275)*1.2], axis=1)/.017)**2)*.9))
        head = S.parts[-1]
        eyes_(.0560, -.1560, .0275, .0130, (.72, -1, .06), '#4a2a12', .50, 1, 'skin#17100d', .78, .84)
        nose((0, -.3270, -.0120), 1.75)
        for s in sides():
            cupear(.082, .092, (s*.088, .012, .105), (-6, s*30, s*24), c, '#3f2a1c', cup=.5, tip=.9, t=.10, m='fur~.4')
            fur(.034, (s*.3, .2, 1), [S.parts[-1]], 130, .7, .22, vary=.2)
        R = rotm((14, 0, 0))
        G = lambda P: (np.asarray(P)-P0) @ R

        def ff(P):
            q = G(P)
            return np.c_[np.sign(q[:, 0])*np.clip(np.abs(q[:, 0])*6, 0, .7), np.ones(len(q)), .15-np.clip(-q[:, 2]*8, 0, 1)] @ R.T
        fl = lambda P: np.interp(G(P)[:, 1], [-.32, -.22, -.14, -.05, .08], [.010, .015, .026, .055, .090])
        ok = lambda P: (np.linalg.norm(np.c_[np.abs(G(P)[:, 0])-.058, G(P)[:, 1]+.158, (G(P)[:, 2]-.0275)*1.15], axis=1) > .0235) & (G(P)[:, 1] > -.075) & (G(P)[:, 1] < .12)
        fur(fl, ff, [head], 1300, .62, .15, ok, vary=.2)
    for g, f in F:
        nails(g, .066 if f else .062, f, 'gloss#4a3d32', 1.25 if f else .7, 1.1 if f else 1.35)


@asset('creatures', 'lion-male', AN+' survival-crafting', 'animal savanna wild cat')
def _():
    S.budget = 48000
    c, b = '#bf9152', '#e2cba2'
    H = 1.08
    P = [ell((0, -.36, .755), (.165, .25, .215), c), ell((0, .02, .765), (.150, .38, .175), c), ell((0, .30, .800), (.130, .24, .140), c), ell((0, .48, .815), (.140, .18, .155), c), cone((0, -.36, .955), (0, .05, .915), .070, .070, c), ell((0, .12, .650), (.105, .30, .085), b), ell((0, -.54, .72), (.115, .10, .15), c)]
    F = []
    for s, d1, d2 in ((1, -.11, .08), (-1, .08, -.10)):
        q, g = foreleg(s, .128, -.38, H, .068, .0405, c, c, 'paw', d1, carpus=.18, elbow=.54)
        P += q+paw(g, .052, c)
        F.append((g, True))
        q, g = hindleg(s, .130, .46, H, .078, .0370, c, c, 'paw', d2, hock=.265, stifle=.54, hip=.78)
        P += q+paw(g, .048, c, False)
        F.append((g, False))
    P0 = np.array([0, -.84, 1.10])
    N = [cone((0, -.42, .84), (0, -.76, 1.05), .170, .120, c), cone((0, -.48, .72), (0, -.76, .98), .130, .095, c)]
    t0 = np.array([0, .60, .88])
    Tq = spline([t0-[0, .08, 0], t0+[0, .05, -.06], t0+[0, .13, -.32], t0+[0, .19, -.58], t0+[0, .33, -.68], t0+[0, .43, -.62]], 5)
    P += N+[cone(p, q, .032-.018*i/len(Tq), .032-.018*(i+1)/len(Tq), c) for i, (p, q) in enumerate(zip(Tq, Tq[1:]))]
    ribs = lambda q: .0022*np.maximum(0, np.sin(q[..., 1]*62+q[..., 2]*14))*np.exp(-((q[..., 1]-.06)/.16)**2-((q[..., 2]-.76)/.12)**2)
    sculpt(P, .045, .0125, 'fur~.3', tol=.0014, blur=.03, disp=ribs)
    tinted(lambda V, C: mix(mottle(V, C, .11, 4), '#8a6030', np.exp(-(V[:, 0]/.035)**2)*step(V[:, 2], .9, .98)*.4))
    fur(.022, lambda P: np.where((P[:, 2] < .45)[:, None], [0, .1, -1.], [0, .9, -.4]), None, 1900, .75, .08, lambda P: (P[:, 2] > .06), vary=.10, tip=1.05)
    e = Tq[-1]
    dr = np.array([0, .8, .45])
    hair([[e-dr*.05, e+dr*.02+[math.cos(i*2.4)*.030, 0, math.sin(i*2.4)*.030], e+dr*.09+[math.cos(i*2.4)*.034, 0, math.sin(i*2.4)*.034-.01], e+dr*rand(.13, .18)+[math.cos(i*2.4)*.012, 0, math.sin(i*2.4)*.012-.03]] for i in range(46)], .026, ('#24160e', '#5a3a20'), tuple(e+dr*.04))
    with at(*P0, rot=(12, 0, 0), s=1.10):
        w = '#f0e4ca'
        Q = [ell((0, .005, .022), (.100, .115, .090), c), cone((0, -.05, .034), (0, -.165, .014), .073, .054, c), cone((0, -.150, .014), (0, -.262, -.004), .040, .034, c), ell((0, -.245, -.080), (.033, .036, .024), w), cone((0, -.06, -.070), (0, -.215, -.074), .055, .032, w)]
        C = []
        for s in sides():
            Q += [ell((s*.0305, -.262, -.0400), (.0345, .043, .0315), w, .010), ell((s*.066, -.060, -.030), (.045, .075, .058), c), cone((s*.045, -.05, -.072), (s*.020, -.215, -.070), .038, .024, c), ell((s*.048, -.130, .0500), (.028, .032, .0125), c, .014)]
            C += [ell((s*.0600, -.1720, .0235), (.0165, .0160, .0120), k=.007), cone((s*.058, -.195, -.0720), (s*.004, -.292, -.0660), .0036, .0032, k=.005), cone((0, -.302, -.060), (0, -.304, -.030), .0030, .0024, k=.004)]
        sculpt(Q+local(N, P0, 12, 1.10), .026, .0056, 'fur~.25', C, tol=.0006, blur=.013)

        def face(V, C):
            C = mottle(V, C, .09, 12)
            x = np.abs(V[:, 0])
            u = np.c_[x-.0545, V[:, 1]+.165, V[:, 2]-.0235]
            C = mix(C, w, np.exp(-(np.linalg.norm(u-[0, 0, -.022], axis=1)/.016)**2)*.7)
            C = mix(C, '#1a100b', step(-np.linalg.norm(u*[1, .9, 1.35], axis=1), -.0225, -.0165))
            tear = np.exp(-((x-.030-.10*np.clip(V[:, 2]+.02, -.05, .05))/.0045)**2)*step(-V[:, 1], .165, .175)*step(V[:, 2], -.022, -.012)*step(-V[:, 2], -.022, -.014)
            C = mix(C, '#3a2416', tear*.75)
            C = mix(C, '#8f5a2c', np.exp(-(x/.012)**2)*step(-V[:, 1], .12, .2)*step(V[:, 2], .0, .02)*.4)
            dot = (np.abs((V[:, 2]+.050) % .0115-.0057) < .0021) & (x > .020) & (V[:, 2] < -.024) & (V[:, 2] > -.066) & (V[:, 1] < -.245) & (np.abs((V[:, 1]*1.0+x*.6) % .013-.0065) < .0032)
            return mix(C, '#3a2416', dot*.75)
        tinted(face)
        head = S.parts[-1]
        eyes_(.0545, -.1640, .0235, .0155, (.50, -1, .06), '#c08a26', .36, 1, 'skin#1a100b', .72, .82)
        with at(0, -.3000, -.0065):
            sculpt([ell((0, 0, .004), (.0285, .0150, .0095)), ell((0, -.003, -.010), (.0125, .012, .0110)), *[ell((s*.0185, .003, -.001), (.0105, .012, .0085)) for s in sides()]], .008, .0026, 'gloss~.3#7a463a', [ell((s*.0160, -.0110, -.0035), (.0060, .009, .0036), k=.003) for s in sides()], tol=.0003)
        for s in sides():
            cupear(.084, .092, (s*.080, -.040, .086), (-2, s*36, s*26), c, '#e6d3ae', cup=.5, tip=.9, t=.09, m='fur~.3')
            fur(.022, (s*.3, .1, 1), [S.parts[-1]], 90, .7, .2)
            whisk(s, .046, -.270, -.036, .125, 'white', 9, .0009)
        R = rotm((12, 0, 0))
        G = lambda P: (np.asarray(P)-P0) @ R/1.10
        ff = lambda P: np.c_[np.sign(G(P)[:, 0])*np.clip(np.abs(G(P)[:, 0])*8, 0, .8), np.ones(len(P)), .2-np.clip(-G(P)[:, 2]*8, 0, 1)] @ R.T
        ok = lambda P: (np.linalg.norm((np.c_[np.abs(G(P)[:, 0]), G(P)[:, 1:]]-[.0545, -.165, .0235])*[1, 1, 1.2], axis=1) > .026) & (G(P)[:, 1] > -.045) & (G(P)[:, 1] < .02)
        fur(lambda P: np.interp(G(P)[:, 1], [-.25, -.12, 0], [.008, .016, .036]), ff, [head], 650, .62, .12, ok, vary=.1)
        # mane: a dark cap, then five overlapping rings of locks swept back and down, tawny by the face and black below
        ball(1, (0, .165, -.010), 'fur~.5#3a2314', s=(.165, .190, .200), seg=26, rows=16)
        cen = np.array([0, .10, -.02])
        for g_, (r0, y0, l, n, wd) in enumerate(((.200, .330, .330, 90, .048), (.200, .240, .330, 100, .048), (.185, .140, .300, 110, .045), (.160, .050, .250, 110, .040), (.108, -.030, .180, 110, .030))):
            li = []
            for i in range(n):
                a = (i+rand(-.4, .4))*TAU/n
                x, z = math.sin(a), math.cos(a)
                q = l*rand(.75, 1.15)*(1.30 if z < -.3 else .85)
                o = np.array([x*r0*.88, y0+rand(-.02, .02), z*r0*(1. if z > 0 else 1.15)+.005])
                dn = np.array([x*.62, .72, z*.50-.18])
                li.append([o*[.66, 1, .66]-[0, .015, 0], o*[.93, 1, .93], o+dn*q*.30+[0, 0, .008], o+dn*q*.62+[0, 0, -.10*q], o+dn*q*[.80, 1.0, .75]+[0, 0, -.52*q]])
            lo, hi = (('#1c110b', '#45290f'), ('#24150c', '#5a3718'), ('#3a2210', '#7d4f22'), ('#6a421d', '#a8702f'), ('#8f6029', '#c99446'))[g_]
            hair(li, wd, (lo, hi), tuple(cen), sm=3)
        li = []
        for i in range(120):  # chest beard
            x, y = rand(-.10, .10), rand(-.02, .20)
            o = np.array([x, y, -.095-.12*max(0, y)])
            q = rand(.14, .27)
            li.append([o, o+[x*.35, -.012, -q*.4], o+[x*.45, .012, -q*.75], o+[x*.35+rand(-.02, .02), .045, -q]])
        hair(li, .040, ('#22140c', '#5e3a1a'), (0, .14, -.05))
        hair([[(rand(-.028, .028), -.235+rand(-.02, .02), -.094), (rand(-.030, .030), -.236, -.115), (rand(-.022, .022), -.225, -.138-rand(0, .02))] for _ in range(26)], .014, ('#c7aa78', '#efe2c4'), (0, -.2, -.05))
    for g, f in F:
        nails(g, .052 if f else .048, f, 'gloss#3a3029', .30)


@asset('creatures', 'african-elephant', AN+' tycoon', 'animal savanna wild giant')
def _():
    g, d = '#847d75', '#5f5852'
    L, H = 1.75, 3.0
    P = [((0, .05, 2.02), None, (.80, 1.22, .84), 0, g), ((0, .28, 1.72), None, (.76, .98, .74), 0, g), ((0, -.72, 2.18), None, (.62, .55, .72), 0, g), ((0, .95, 2.12), None, (.62, .5, .66), 0, g),
         ((0, -.6, 2.72), (0, .8, 2.68), .20, .26, g), ((0, .1, 2.82), None, (.25, .7, .16), 0, g)]
    feet = []
    for s in sides():
        for y, f in ((-.82, 1), (.86, 0)):
            x = s*(.42 if f else .40)
            e = .1*s*(1 if f else -1)
            P += [((x, y, 1.75), (x*1.02, y+(.02 if f else -.10), 1.05), .37 if f else .43, .25, g), ((x*1.02, y+(.02 if f else -.10), 1.05), (x, y+e*.5, .38), .245, .205, g), ((x, y+e*.5, .42), (x, y+e*.6, .16), .205, .235, g)]
            P.append(((x, y+e*.6-.05, .12), None, (.265, .285, .15), 0, d))
            feet.append((x, y+e*.6-.05, f))
    P += [((0, 1.42, 2.35), (0, 1.55, 1.7), .075, .05, g), ((0, 1.55, 1.7), (0, 1.53, 1.05), .05, .03, g)]
    P0 = np.array([0, -1.62, 2.62])
    # head, trunk and body share one skin so there is no seam
    T = spline([(0, -2.02, 2.36), (0, -2.26, 2.02), (0, -2.36, 1.55), (0, -2.36, 1.05), (0, -2.40, .62), (0, -2.58, .38), (0, -2.75, .46)], 4)
    r = np.interp(np.linspace(0, 1, len(T)), [0, .2, .5, .8, 1], [.275, .215, .16, .115, .085])
    HD = [((0, -.9, 2.35), (0, -1.45, 2.55), .48, .42, g), ((0, -1.58, 2.72), None, (.40, .40, .42), 0, g), *[((s*.16, -1.62, 2.98), None, (.22, .27, .2), 0, g) for s in sides()], ((0, -1.7, 2.45), (0, -2.0, 2.36), .36, .275, g),
          *[((s*.24, -1.62, 2.42), None, (.17, .3, .3), 0, g) for s in sides()], ((0, -1.62, 2.14), (0, -1.98, 1.98), .16, .075, g), *[((s*.27, -1.85, 2.70), None, (.09, .15, .07), 0, g) for s in sides()],
          *[((s*.21, -1.92, 2.28), (s*.255, -2.12, 2.05), .105, .09, g) for s in sides()]]
    HD += [(a, b, ra, rb, g) for a, b, ra, rb in zip(T, T[1:], r, r[1:])]
    V, p = skin(P+HD, .055, 92, 'leather', cuts=[((s*.032, -2.86, .50), (s*.03, -2.74, .44), .026, .02) for s in sides()])

    def hide(V, C):
        C = mottle(V, C, .13, 2)
        # dust on the back, mud on the legs
        C = mix(C, '#a8876a', step(V[:, 2]+.12*waves(V, 5, 9), 2.4, 3.0)*.45)
        return mix(C, '#5a4636', step(-V[:, 2]+.1*waves(V, 6, 4), -.55, -.1)*.5)
    tinted(hide)
    # wrinkles: rings pressed round the trunk and folds at knees and elbows
    Q = p.local
    ti = np.argmin(((Q[:, None]-T[None])**2).sum(-1), 1)
    near = np.linalg.norm(Q-T[ti], axis=1) < r[ti]*1.35
    w = near*np.where(ti > 2, 1, 0)*.008*np.sin((ti+((Q-T[ti])*np.gradient(T, axis=0)[ti]).sum(1)/np.maximum((np.gradient(T, axis=0)[ti]**2).sum(1), 1e-9))*TAU*1.0)
    fold = .009*np.sin(Q[:, 2]*46+3*waves(Q, 3, 5))*np.maximum(np.exp(-((Q[:, 2]-1.0)/.16)**2), np.exp(-((Q[:, 2]-.42)/.12)**2))*(Q[:, 1] > -1.4)
    crease = .010*np.abs(waves(Q, 7, 12))*step(Q[:, 2], 1.0, 1.4)*(Q[:, 1] > -1.3)
    a, b, c_ = Q[p.F].transpose(1, 0, 2)
    fn = np.cross(b-a, c_-a)
    Nn = np.zeros_like(Q)
    for i in range(3):
        np.add.at(Nn, p.F[:, i], fn)
    Nn /= np.maximum(np.linalg.norm(Nn, axis=1), 1e-12)[:, None]
    p.local = Q+Nn*(w+fold-crease)[:, None]
    p.V = p.local.copy()
    p.tint = np.clip(p.tint*(1+18*(w+fold)-6*crease)[:, None], 0, 1)
    for s in sides():
        q_ = V[(np.hypot(V[:, 1]+1.88, V[:, 2]-2.62) < .07) & (V[:, 0] > 0), 0]
        eyeball((s*(q_.max()-.012), -1.88, 2.62), (s, -.35, -.05), .040, '#6a4420', .5, .7, '#cdbca8', lid='leather'+d, open_=.72, seg=22)
    for s in sides():  # great ears: rippled sheets with veins and a ragged hem
        def f(u, v, s=s):
            a = math.radians(84-204*v)
            e = 1+.05*math.sin(v*21)+.03*math.sin(v*43)
            R = (.98 if v < .45 else .98+.30*math.sin((v-.45)/.55*math.pi)**1.2)*e
            R *= .62+.38*min(1, v/.16)**.5 if v < .16 else 1
            h = u*R
            return s*(.36+.10*u+h*.84*max(0, math.cos(a))**.8*.92+.02), -1.38+.20*h+.055*math.sin(v*9+u*2)*u+.12*u*u*(v > .4), 2.55+h*math.sin(a)*.98
        q = sheet(f, 12, 26, 'leather'+g, .035, soft=70)
        q.mat = 'leather#ffffff'
        u = np.tile(np.linspace(0, 1, 13), 27)
        col = mix(np.repeat(lin(g)[None], len(u), 0), '#a48377', step(u, .5, 1.)*.45)
        q.tint = np.clip(np.vstack([col, col])*(1+.1*waves(q.V, 5, 3))[:, None], 0, 1)
        for v in (.12, .28, .45, .6, .76):
            tube([np.array(f(u, v+.05*u))+[0, -.02, 0] for u in np.linspace(.05, .82, 8)], [.013, .005], 'leather#7a736b', 6, 2)
        tube([(s*.25, -2.08, 2.10), (s*.30, -2.32, 1.80), (s*.32, -2.66, 1.60), (s*.28, -3.0, 1.66), (s*.24, -3.18, 1.80)], [.078, .072, .058, .036, .006], 'bone#e6dcc2', 16, 6)
        torus(.084, .016, (s*.25, -2.09, 2.09), 'leather'+d, (-42, 0, 0), seg=18, seg2=7)
    for x, y, f in feet:  # toenails
        for i in range(4 if f else 3):
            t = math.radians(-90+(i-(1.5 if f else 1))*27)
            with at(x+.25*math.cos(t), y+.27*math.sin(t), .02, (-8, 0, math.degrees(t)+90)):
                rbox(.105, .05, .12, m='gloss#a89a86', r=.024, seg=3)
    e = np.array([0, 1.53, 1.05])
    strands([[e, e+[rand(-.03, .03), rand(-.03, .03), -.15], e+[rand(-.05, .05), rand(-.04, .04), -.36]] for _ in range(40)], .018, 'fur', ('#1d1917', '#3a332e'))
    strands([[(rand(-.05, .05), y, 3.0-.10*abs(y)), (rand(-.06, .06), y+.03, 3.05-.10*abs(y)), (rand(-.07, .07), y+.07, 3.09-.10*abs(y))] for y in np.linspace(-1.7, -1.4, 40)], .008, 'fur', ('#3a332e', '#5a5048'))
