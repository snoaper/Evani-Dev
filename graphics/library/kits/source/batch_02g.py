"""Batch 2: sports gear and prizes with modelled seams, stitches, laces, grips and engraved metal."""
from batch_02_kit import *  # noqa: F401,F403
from batch_02f import limb, puffy
import detail

CT = np.linspace(0, TAU, 160, endpoint=False)


def unit(q):
    q = np.asarray(q, float)
    return q/np.linalg.norm(q, axis=1)[:, None]


def globe(sub=5):
    from forge import ico
    V, F = ico(sub)
    return np.asarray(V, float), np.asarray(F)


def near(U, curves):
    """Angular distance from unit points to the closest of several curves."""
    Q = np.vstack([unit(c) for c in curves])
    d = np.concatenate([(U[i:i+4000] @ Q.T).max(1) for i in range(0, len(U), 4000)])
    return np.arccos(np.clip(d, -1, 1))


@asset('play', 'basketball-ball', 'basketball arcade-racer', 'ball sport')
def _():
    r = .12
    o = 0*CT
    C = [np.c_[np.cos(CT), np.sin(CT), o], np.c_[np.cos(CT), o, np.sin(CT)]]
    C += [np.c_[o+s*.55, .84*np.cos(CT)*(1-.25*np.sin(CT)**2), .84*np.sin(CT)] for s in sides()]
    fine_ = [spline(unit(c), 3, True) for c in C]
    with at(0, 0, r, (14, -22, 18)):
        U, F = globe(5)
        d = near(U, fine_)*r
        g = np.exp(-(d/.0030)**2)
        p = emit(U*(r-.0022*g+.0004*np.exp(-((d-.006)/.003)**2))[:, None], F, 'leather~.3#ffffff', soft=80)
        c = np.repeat(lin('#c8601f')[None], len(U), 0)*(1+.06*waves(U, 3, 4))[:, None]
        c = mix(c, '#9a4614', np.clip(waves(U, 2.2, 8)-.2, 0, 1)*.4)
        c = mix(c, '#1a1512', step(-d, -.0024, -.0012))
        p.tint = np.clip(c/detail.mean('leather'), 0, 1)
        for c in C:
            tube(unit(c)*(r-.0012), .0022, 'rubber~.3#1c1917', 6, 0, True)
        # moulded lettering that follows the ball
        for w, el, h in (('EVANI', 16, .017), ('OFFICIAL SIZE 7', -16, .0066)):
            step_ = h*.86/r
            for i, ch in enumerate(w):
                if ch == ' ':
                    continue
                a = (i-(len(w)-1)/2)*step_/math.cos(math.radians(el))
                with at(rot=(0, 0, math.degrees(a))):
                    with at(rot=(-el, 0, 0)):
                        text(ch, h, (0, -r+.0002, -h/2), 'rubber~.3#1c1917', t=.0011)
        with at(rot=(0, 90, 0)):
            lathe([(.0042, r-.0012), (.0042, r+.0002), (.0026, r+.0004), (.0012, r-.0006), (0, r-.0006)], m='rubber#1c1917', seg=16)


@asset('play', 'baseball-ball', 'team-sports-sim', 'ball sport')
def _():
    r = .037
    q = np.c_[np.cos(CT)+.35*np.cos(3*CT), np.sin(CT)-.35*np.sin(3*CT), 1.02*np.sin(2*CT)]
    f = unit(spline(unit(q), 3, True))
    with at(0, 0, r, (24, -12, 30)):
        U, F = globe(5)
        d = near(U, [f])*r
        p = emit(U*(r-.0007*np.exp(-(d/.00055)**2)+.00045*np.exp(-((d-.0016)/.0011)**2)+.00008*waves(U, 7, 3))[:, None], F, 'skin~.4#ffffff', soft=80)
        c = np.repeat(lin('#efe9da')[None], len(U), 0)
        c = mix(c, '#b89a72', np.clip(waves(U, 2.6, 5)*.9-.1, 0, 1)*.55)
        c = mix(c, '#8a6a48', step(waves(U, 9, 8), .7, 1.3)*.45)
        c = mix(c, '#7a6248', np.exp(-(d/.0005)**2)*.7)
        p.tint = np.clip(c/detail.mean('pores'), 0, 1)
        L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(f, axis=0, append=f[:1]), axis=1))]
        n = 108
        at_ = np.linspace(0, L[-1], n, endpoint=False)
        P = unit(np.c_[[np.interp(at_, L, np.r_[f[:, k], f[0, k]]) for k in range(3)]].T)
        T = unit(np.roll(P, -1, 0)-np.roll(P, 1, 0))
        X = np.cross(P, T)
        for p_, t, x in zip(P, T, X):  # 108 double stitches in a chevron
            for s in sides():
                a = p_*(r-.0002)+t*.00055
                b = p_*(r+.00045)+x*s*.0013-t*.0002
                e = p_*(r-.0001)+x*s*.0027-t*.0010
                tube([a, b, e], [.00042, .00047, .00036], 'cloth~.3#c2221f', 6, 1)
                ball(.00042, tuple(e), 'gloss#4a1512', seg=6, rows=4)
        # printed marks
        for i, ch in enumerate('OFFICIAL'):
            a = (i-3.5)*.0046/r
            with at(rot=(0, 0, 100+math.degrees(a))):
                with at(rot=(-8, 0, 0)):
                    text(ch, .0040, (0, -r+.00015, 0), 'paint#27407a', t=.0003)


@asset('play', 'american-football', 'team-sports-sim', 'ball gridiron sport')
def _():
    S.budget = 24000
    prof = np.array([(0, -.140), (.010, -.1365), (.030, -.122), (.054, -.095), (.0735, -.058), (.0835, -.020), (.0850, 0), (.0835, .020), (.0735, .058), (.054, .095), (.030, .122), (.010, .1365), (0, .140)])
    pr = spline(prof, 8)
    with at(0, 0, .0845, (0, 0, -20)):
        with at(rot=(0, 90, 0)):
            n = 128
            a = np.arange(n)*TAU/n+TAU/n/2
            rows = []
            for R, z in pr[1:-1]:
                g = np.min(np.abs((a[:, None]-np.arange(5)*TAU/4+math.pi) % TAU-math.pi), 1)*max(R, .008)
                k = R-.0011*np.exp(-(g/.0011)**2)+.0006*np.exp(-((g-.0034)/.002)**2)*(R > .02)
                rows.append(np.c_[k*np.cos(a), k*np.sin(a), np.full(n, z)])
            p = loft(rows, 'leather~.55#ffffff', soft=70)
            V = p.local
            aa = np.arctan2(V[:, 1], V[:, 0])
            g = np.abs((aa+math.pi/4) % (math.pi/2)-math.pi/4)*np.hypot(V[:, 0], V[:, 1])
            c = np.repeat(lin('#6e3318')[None], len(V), 0)*(1+.10*waves(V/.08, 3, 5))[:, None]
            c = mix(c, '#2a120a', np.exp(-(g/.0013)**2)*.85)
            c = mix(c, '#4a2110', np.clip((np.abs(V[:, 2])-.11)/.03, 0, 1)*.5)
            p.tint = np.clip(c/detail.mean('leather'), 0, 1)
            # painted half stripes on the top panels
            for s in sides():
                for q in sides():
                    z = np.linspace(.0700, .0880, 6)*s
                    th = np.linspace(.055, math.pi/2-.055, 22)
                    Z, H = np.meshgrid(z, th, indexing='ij')
                    R = np.interp(np.abs(Z), pr[len(pr)//2:, 1], pr[len(pr)//2:, 0])+.0009
                    A = math.pi+q*H
                    W = np.stack([R*np.cos(A), R*np.sin(A), Z], -1).reshape(-1, 3)
                    F = [f for i in range(5) for j in range(21) for f in ((i*22+j, i*22+j+1, i*22+j+23), (i*22+j, i*22+j+23, i*22+j+22))]
                    F = [f if s*q < 0 else f[::-1] for f in F]
                    emit(W, F, 'skin~.4#f1ece0', soft=70)
        # lacing: two parallel tapes and eight cross laces over a stitched placket
        top = lambda x: np.interp(np.abs(x), pr[len(pr)//2:, 1], pr[len(pr)//2:, 0])
        xs = np.linspace(-.062, .062, 26)
        for w, h, c, y0 in ((.0125, .0010, 'leather~.4#5d2a13', 0),):
            Q = [np.array([(x, y, math.sqrt(max(top(x)**2-y*y, 0))+h*(1-abs(y/w)**6)) for y in np.linspace(-w, w, 9)]) for x in xs]
            V = np.vstack(Q)
            emit(V, [f for i in range(25) for j in range(8) for f in ((i*9+j, (i+1)*9+j, (i+1)*9+j+1), (i*9+j, (i+1)*9+j+1, i*9+j+1))], c, soft=60)
        m = 'skin~.4#efeadd'
        for y in sides():
            tube([(x, y*.0026, top(x)+.0022) for x in np.linspace(-.052, .052, 14)], .0021, m, 8, 2, flat=.6)
        for i in range(8):
            x = -.0455+i*.013
            z = top(x)
            tube([(x, -.0135, z-.0012), (x, -.0122, z+.0008), (x, -.006, z+.0036), (x, 0, z+.0050), (x, .006, z+.0036), (x, .0122, z+.0008), (x, .0135, z-.0012)], .0021, m, 8, 3, flat=.75)
            for y in sides():
                torus(.0022, .0005, (x, y*.0128, z-.0004), 'leather#2a120a', (y*-9, 0, 0), seg=10, seg2=4)
        for y in sides():
            for x in np.linspace(-.058, .058, 24):
                rod((x, y*.0112, math.sqrt(top(x)**2-.0112**2)+.0010), (x+.003, y*.0112, math.sqrt(top(x+.003)**2-.0112**2)+.0010), .0004, 'cloth#d8c8a8', seg=4)
        # stamped maker's mark on the front panel
        for i, ch in enumerate('EVANI'):
            x = (i-2)*.0155
            with at(x, 0, 0, (0, 0, 0)):
                with at(rot=(-38, 0, 0)):
                    text(ch, .0145, (0, -top(x)-.0002, -.007), 'gold#d8c08a', t=.0026)


@asset('play', 'bowling-set', 'party-minigames', 'ball pins sport')
def _():
    S.budget = 14000
    P = [(0, 0), (.0225, 0), (.0258, .0025), (.0275, .010), (.0362, .040), (.0500, .075), (.0603, .114), (.0578, .149), (.0452, .184), (.0312, .216), (.0238, .247), (.0229, .262), (.0258, .285), (.0305, .312), (.0323, .3365), (.0296, .358), (.0215, .3735), (.0105, .3803), (0, .381)]
    for r in range(4):
        for i in range(r+1):
            with at((i-r/2)*.305, r*.264, 0, (0, 0, rand(0, 360))):
                lathe(P, m='gloss#f3f1e9', seg=26, sm=2)
                lathe([(.0262, .0001), (.0285, .004), (.0292, .012), (.0274, .013)], m='plastic#d8d2c0', seg=26)
                for z, h in ((.2395, .0085), (.2590, .0085)):
                    rz = np.interp([z, z+h/2, z+h], [q[1] for q in P[8:14]], [q[0] for q in P[8:14]])
                    lathe([(rz[0]-.0004, z), (rz[0]+.0006, z+.0006), (rz[1]+.0007, z+h/2), (rz[2]+.0006, z+h-.0006), (rz[2]-.0004, z+h)], m='gloss#c0201f', seg=26, sm=0)
                star_ = star(5, .0135, .0058)
                with at(0, -.0590, .125, (0, 0, 0)):
                    extr(star_, .0050, m='gloss#c0201f', b=.0004)
    with at(-.15, -.65, .108, (0, 0, 0)):
        U, F = globe(5)
        v = waves(U+.45*np.c_[waves(U, 2, 3), waves(U, 2, 4), waves(U, 2, 5)], 3.4, 7)
        p = emit(U*.108, F, 'gloss#ffffff', soft=80)
        c = np.repeat(lin('#142a66')[None], len(U), 0)
        c = mix(c, '#3f6fd0', step(v, -.1, .9)*.9)
        c = mix(c, '#9fd0ee', np.exp(-((v-.35)/.11)**2)*.75)
        c = mix(c, '#0a1230', step(-v, .3, 1.)*.8)
        p.tint = np.clip(c, 0, 1)
        with at(rot=(28, 0, 14)):  # drilled holes with bevelled inserts
            for x, y, q in ((-.0135, .012, .0125), (.0145, .014, .0125), (.002, -.036, .0145)):
                b, a = math.degrees(math.asin(x/.108)), -math.degrees(math.asin(y/.108))
                with at(rot=(a, b, 0)):
                    lathe([(q*1.16, .1062), (q*1.14, .1079), (q, .1083), (q*.90, .1074), (q*.88, .1066), (0, .1066)], m='plastic#0b0c10', seg=28)


def ferrule(z, r, m='gloss#121315'):
    lathe([(r*1.02, z-.022), (r*1.25, z-.004), (r*1.25, z), (r, z)], m=m, seg=14)


def iron(k, m='silver#c9cdd2'):
    """Cavity-back iron head: sole at the bottom, hosel at the origin, toe along +X."""
    d = .004*k
    q = spline([(-.008, .012), (.004, -.012), (.022, -.030-d*.3), (.052, -.036-d*.3), (.076, -.028), (.084, -.004), (.076, .020+d*.5), (.050, .006), (.02, -.002), (.004, .010)], 4, True)
    rextr(q, .009, .0028, (0, 0, 0), m, 'xz', 2)
    rextr(inset(q if area2(q) > 0 else q[::-1], .008), .003, .001, (0, .0058, 0), 'steel#5d6268', 'xz', 1)
    for i in range(7):
        z = -.026+i*.0042
        box(.040, .0004, .0008, (.048, -.0046, z), 'steel#4a4e54', b=0)
    lathe([(.0066, -.004), (.0068, .03), (.0062, .046), (.0062, .048)], (-.001, 0, 0), m, 16)


@asset('play', 'golf-bag-clubs', 'golf-and-mini-golf', 'sport equipment')
def _():
    g, w, k = 'canvas#234a38', 'canvas#e8e0cc', 'leather~.6#1b1c1f'
    with at(0, 0, .012, (-10, 0, 0)):
        lathe([(0, 0), (.108, 0), (.122, .004), (.127, .014), (.126, .05), (.119, .058)], m='plastic#17181b', seg=40)
        n = 72  # body with soft panel seams and slight sag
        a = np.arange(n)*TAU/n
        rows = []
        for z in np.linspace(.055, .765, 24):
            t = (z-.055)/.71
            r = .118+.004*np.sin(t*3)-.003*np.abs(np.sin(3*a))**8+.0018*np.sin(t*40+3*np.sin(a*2))*np.exp(-((t-.55)/.25)**2)
            rows.append(np.c_[r*np.cos(a), r*np.sin(a), np.full(n, z)])
        loft(rows, g, soft=60, caps=False)
        for z, h in ((.055, .03), (.40, .018), (.735, .035)):
            lathe([(.112, z-.004), (.1215, z), (.1225, z+h/2), (.1215, z+h), (.112, z+h+.004)], m=k, seg=48)
            for q in (z+.003, z+h-.003):
                for i in ring(26, .1224, 2):
                    rod((0, -.0045, q), (0, .0045, q), .0006, 'cloth#d8c8a0', seg=4)
        # padded collar with a five-way divider
        lathe([(.112, .765), (.126, .762), (.137, .772), (.142, .80), (.140, .835), (.133, .858), (.124, .864), (.116, .858), (.113, .84), (.111, .72), (0, .715)], m=k, seg=44, sm=0)
        torus(.1405, .0035, (0, 0, .789), 'leather#c9a24a', seg=48, seg2=6)
        for i in (0, 60, 120):
            rbox(.222, .009, .012, (0, 0, .842), k, .0045, rot=(0, 0, i))
        cyl(.108, .004, (0, 0, .76), 'cloth#101113', seg=30, b=0)
        # pockets: big apparel, ball and valuables, piped and zipped
        for sx, sy, sz, p, rz in ((.185, .075, .30, (0, -.142, .235), 0), (.12, .055, .17, (0, -.140, .545), 0), (.10, .05, .34, (.128, -.02, .30), 80), (.10, .045, .22, (-.130, -.01, .27), -80)):
            with at(p[0], p[1], p[2], (0, 0, rz)):
                rbox(sx, sy, sz, m=w if sz in (.30, .17) else g, r=.024, seg=3, c=True, n=6, puff=(.004, .014, .003), warp=lambda V: V+np.c_[0*V[:, 0], .0022*waves(V/.1, 4, 5), 0*V[:, 0]])
                q = np.array(rrect(sx*.985, sz*.99, .024, 5))
                tube(np.c_[q[:, 0], np.full(len(q), -sy*.23), q[:, 1]], .0035, k, 6, 0, True)
                q = q[(q[:, 1] > -sz*.12)]
                q = q[np.argsort(np.arctan2(q[:, 1]+sz*.12, q[:, 0]))]
                tube(np.c_[q[:, 0]*1.004, np.full(len(q), sy*.05), q[:, 1]*1.003], .0042, 'steel#8a8d92', 6, 0, flat=.6)
                tube([(sx*.5, sy*.05, -sz*.08), (sx*.52, sy*.0, -sz*.12), (sx*.51, -sy*.1, -sz*.17)], .0032, k, 6, 3, flat=.6)
        text('EVANI', .024, (0, -.1935, .245), 'leather#234a38', t=.0022)
        torus(.018, .0022, (0, -.1935, .315), 'leather#c9a24a', axis='y', seg=26, seg2=6)
        # strap, with pads and a buckle, plus a carry handle and towel ring
        st = spline([(.118, .03, .74), (.17, .02, .715), (.235, -.01, .62), (.262, -.02, .48), (.245, -.01, .34), (.19, .01, .235), (.125, .03, .19)], 7)
        limb(st, [.030, .034, .062, .070, .062, .034, .030], [.006, .009, .016, .018, .016, .009, .006], k, 0, ref=(0, 1, 0), r=.42)
        limb(st[12:31]+[.0125, 0, .001], [.02, .036, .02], .004, g, 0, ref=(0, 1, 0), r=.4)
        for j in (6, 36):
            with at(*st[j], rot=(0, 40 if j < 20 else -40, 0)):
                q = np.array(rrect(.012, .042, .004, 3))
                tube(np.c_[np.full(len(q), 0.004), q[:, 1], q[:, 0]], .0022, 'silver', 7, 0, True)
        tube([(0, .118, .72), (0, .155, .70), (0, .165, .64), (0, .155, .58), (0, .118, .56)], .010, k, 10, 5)
        torus(.022, .0025, (-.144, 0, .775), 'silver', (90, 0, 90), seg=24, seg2=7)
        def towel(u, v):
            x = -.150-.012*math.sin(v*2)-.010*math.cos(u*13)*(.3+.7*v)
            return x, (u-.5)*(.05+.11*min(1, v*3)), .757-.30*v
        sheet(towel, 26, 18, 'cloth~1.6#e9e4d8', .005, soft=70)
        for v in (.84, .9):
            sheet(lambda u, q: (towel(u, v+.02*q)[0]-.0030, towel(u, v+.02*q)[1], towel(u, v+.02*q)[2]), 26, 1, 'cloth#a83232', .001, soft=70)
        # clubs: four irons, a putter, three covered woods
        slot = [(-.06, .055), (.0, .072), (.06, .055), (-.078, .0), (0, .012), (.078, 0), (-.045, -.06), (.045, -.06)]
        for i, (x, y) in enumerate(slot):
            h = (1.17, 1.21, 1.15, 1.04, 1.07, 1.02, .985, .965)[i]
            top = np.array([x*1.22, y*1.18, h])
            rod((x*.95, y*.95, .765), top, .0046, 'steel#c8ccd0' if i > 2 else 'gloss#1a1c22', seg=10)
            for j in range(4 if i > 2 else 0):
                torus(.0049, .0006, tuple(np.array([x, y, .765])*[.95, .95, 1]+(top-np.array([x*.95, y*.95, .765]))*(.45+j*.09)), 'steel', seg=10, seg2=4)
            yaw = (150, 95, 30, 185, 260, -10, 215, -40)[i]
            with at(*top, rot=(0, 0, yaw)):
                if i < 3:  # knitted head covers
                    c, c2 = (('#7a1f24', '#e8e0cc'), ('#234a38', '#e8e0cc'), ('#1f2f55', '#c9a24a'))[i]
                    sdf([((0, 0, -.075), (0, 0, -.02), .017, .022), ((.022, 0, .012), None, (.058, .042, .036))], .02, 22, 'cloth~1.2'+c)
                    for z, r in ((-.07, .0195), (-.058, .0203), (-.046, .0208), (-.034, .022)):
                        torus(r, .0035, (0, 0, z), 'cloth~1.2'+c2, seg=16, seg2=5)
                    blob(.017, (.022, 0, .058), 'cloth~1.2'+c2, n=.18, freq=5, sub=2)
                    extr(star(5, .014, .006), .005, (.03, -.041, .01), 'cloth'+c2, b=.001)
                elif i == 4:
                    rbox(.10, .024, .024, (.036, 0, -.002), 'silver#b8bcc2', .006, 3)
                    rbox(.07, .003, .016, (.036, -.0125, .002), 'steel#4a4e54', .001)
                    box(.002, .012, .0008, (.036, .001, .0218), 'paint#d23a2a', b=0)
                    lathe([(.0056, -.03), (.0062, .004)], m='silver', seg=14)
                else:
                    with at(rot=(180, 0, 0)):
                        with at(0, 0, -.0, (0, 0, 0)):
                            iron(i-3)
                    ferrule(-.045, .0050)
    for s in sides():  # stand legs
        a, b = np.array([s*.045, .10, .74]), np.array([s*.215, .42, .008])
        rod(a, a+(b-a)*.45, .0072, 'steel', seg=12)
        rod(a+(b-a)*.44, b, .0056, 'gloss#17181b', seg=12)
        ball(.012, tuple(b+[0, 0, .003]), 'plastic#1a1a1c', s=(1.1, 1.1, .85), seg=14, rows=8)
        ball(.011, tuple(a), 'plastic#17181b', seg=12, rows=8)
        rod(a+(b-a)*.34, (s*.05, .115, .36), .0028, 'steel', seg=8)
    rbox(.13, .02, .035, (0, .106, .725), 'plastic#17181b', .006)


@asset('play', 'hockey-stick-puck', 'team-sports-sim', 'ice sport')
def _():
    d = np.array([.505, 0, 1.365])
    L = np.linalg.norm(d)
    d /= L
    base = np.array([0, 0, .062])
    P = lambda t: base+d*L*t
    limb([P(t) for t in np.linspace(0, 1, 14)], .020, .030, 'gloss#17181c', 0, r=.3, seg=3)
    # printed panels wrapped just proud of the shaft
    for t0, t1, c in ((.16, .40, '#c4302a'), (.415, .425, '#e9e6de'), (.44, .45, '#e9e6de'), (.62, .635, '#c4302a')):
        limb([P(t0), P((t0+t1)/2), P(t1)], .0207, .0307, 'gloss'+c, 0, r=.3, seg=3)
    ang = math.degrees(math.atan2(d[0], d[2]))
    with at(*P(.28), rot=(0, ang, 0)):
        for s in sides():
            with at(rot=(0, -90, 0 if s > 0 else 180)):
                text('EVANI', .020, (0, -.0108, -.010), 'gloss#f0ede4', t=.0010)
    # spiral tape with a knob at the butt end
    for i in range(24):
        t = .775+i*.0083
        with at(*P(t), rot=(rand(-1, 1), ang+7, 0)):
            rbox(.0338-.0004*(i % 2), .0238-.0004*(i % 2), .0145, m='cloth~.6#ece8dc', r=.007, seg=2, c=True)
    for i, r in enumerate((.0195, .0215, .021, .019)):
        with at(*P(.972+i*.0075), rot=(0, ang, 0)):
            torus(r-.006, .0062, m='cloth~.6#ece8dc', seg=20, seg2=8)
    with at(*P(1.0), rot=(0, ang, 0)):
        lathe([(.018, -.004), (.017, .003), (.010, .006), (0, .0065)], m='cloth~.6#ece8dc', seg=20)
    # curved blade: thin, cupped, with a rounded toe
    n = 34
    rows = []
    c = spline([(.028, 0, .098), (.010, 0, .064), (-.018, -.001, .044), (-.06, -.003, .0385), (-.13, -.009, .0385), (-.20, -.020, .040), (-.262, -.036, .043), (-.293, -.047, .046)], 6)
    hs = spline([(0, .015), (.10, .021), (.2, .030), (.35, .036), (.6, .0365), (.82, .0350), (.94, .029), (1, .016)], 5)
    ts = np.linspace(0, 1, len(c))
    h = np.interp(ts, hs[:, 0], hs[:, 1])
    T = unit(np.gradient(c, axis=0))
    a = np.arange(n)*TAU/n
    for i in range(len(c)):
        up = np.cross(T[i], [0, 1., 0])
        up = up if up[2] > 0 or i < 8 and up[2]+up[0] > 0 else -up
        up /= np.linalg.norm(up)
        nr = np.cross(up, T[i])
        w = np.interp(ts[i], [0, .15, .5, 1], [.0105, .0078, .0052, .0042])
        q = np.c_[np.sign(np.cos(a))*np.abs(np.cos(a))**.55*h[i], np.sign(np.sin(a))*np.abs(np.sin(a))**.55*w]
        lie = .0035*np.interp(ts[i], [.2, .6, 1], [0, 0, 1])*0
        rows.append(c[i]+q[:, :1]*up+q[:, 1:]*nr+[0, 0, lie])
    p = loft(rows, 'gloss#1a1b1f', soft=50)
    p.V[:, 2] = np.maximum(p.V[:, 2], .0015)
    # cloth tape turns across the blade
    for i in range(15):
        t = .36+i*.040
        j = np.interp(t, ts, np.arange(len(c)))
        k = int(j)
        q0 = c[k]+(c[min(k+1, len(c)-1)]-c[k])*(j-k)
        hh = np.interp(t, ts, h)
        w = np.interp(t, [0, .15, .5, 1], [.0105, .0078, .0052, .0042])
        tt = T[k]
        yaw = math.degrees(math.atan2(tt[1], tt[0]))
        with at(*q0, rot=(0, rand(3, 7), yaw)):
            rbox(.0142, w*2+.0020+.0005*(i % 2), hh*2+.0020, m='cloth~.6#26272b', r=.0036, seg=2, c=True)
    with at(-.20, -.17, 0):  # puck: knurled edge and a printed top
        lathe([(0, .0), (.0355, 0), (.0381, .0022), (.0381, .0232), (.0355, .0254), (.030, .0254), (.0296, .0249), (0, .0249)], m='rubber~.4#17171a', seg=64)
        for i in ring(72, .0380):
            for z in (.0062, .0104, .0146, .0188):
                with at(0, 0, z, (45, 0, 0)):
                    box(.0011, .0021, .0021, m='rubber#17171a', c=True, b=0)
        for r, w in ((.0275, .0008), (.0255, .0004)):
            torus(r, w, (0, 0, .0250), 'paint#c4302a', seg=48, seg2=4)
        with at(0, 0, .0249, (0, 0, 24)):
            extr(star(5, .019, .0085), .0005, m='paint#e9e6de', plane='xy', b=0)
            extr(star(5, .012, .0054), .0008, m='paint#c4302a', plane='xy', b=0)


@asset('play', 'boxing-gloves-red', 'boxing-and-combat-sports 3d-fighting', 'sport equipment')
def _():
    S.budget = 24000
    c, d, w = '#b51d1a', '#7e1412', 'skin~.6#e6dfd0'
    for s in sides():
        with at(s*.108, 0, .0, (0, 0, s*14)):
            V = sdf([((0, .004, .085), (0, .0, .15), .054, .064), ((0, -.006, .165), (0, -.010, .200), .068, .070), ((-.026, -.030, .222), (.026, -.030, .222), .050, .050), ((0, -.052, .185), None, (.056, .040, .045)),
                     ((-s*.050, -.022, .108), (-s*.082, -.066, .150), .022, .027), ((-s*.082, -.066, .150), (-s*.070, -.098, .190), .027, .023)], .007, 54, 'gloss#ffffff')
            q = S.parts[-1]
            u = V/.1
            t_ = np.repeat(lin(c)[None], len(V), 0)*(1+.05*waves(u, 4, 3+s))[:, None]
            # crease where the fist folds, darker seams and worn knuckles
            fold = np.exp(-((V[:, 2]-.150-.25*(V[:, 1]+.05))/.007)**2)*np.clip((-V[:, 1]-.035)/.02, 0, 1)
            side = np.exp(-((V[:, 1]-.012)/.0016)**2)*(V[:, 2] > .09)
            wear_ = np.exp(-(((V[:, 2]-.245)/.03)**2+((V[:, 1]+.045)/.035)**2))*np.clip(waves(u, 12, 6), 0, 1)
            q.tint = np.clip(mix(mix(mix(t_, d, np.clip(fold+side*.8, 0, 1)*.85), '#d86a55', wear_*.5), '#6a100f', np.clip(waves(u, 3, 9)-.3, 0, 1)*.35), 0, 1)
            q.V = q.V-(q.V-(S.stack[-1] @ [0, 0, .17, 1])[:3])*(.03*fold+.012*side)[:, None]
            # laced cuff
            lathe([(.047, .001), (.053, .0), (.0565, .004), (.0575, .02), (.0585, .055), (.0595, .082), (.0575, .090), (.052, .092)], m=w, seg=44)
            lathe([(.0475, .0), (.046, .01), (.046, .05), (0, .055)], m='cloth#2a1a18', seg=30)
            for z, r in ((.0035, .0560), (.0875, .0592)):
                torus(r, .0042, (0, 0, z), 'gloss'+d, seg=44, seg2=8)
            for z in (.010, .080):
                for i in ring(48, .0582 if z < .05 else .0602):
                    rod((0, -.0022, z), (0, .0022, z), .0005, 'cloth#8a1a18', seg=4)
            rbox(.030, .010, .098, (0, .058, .002), 'leather~.5#d8d0c0', .004)
            for i in range(5):
                z = .014+i*.018
                for x in sides():
                    torus(.0034, .0010, (x*.0098, .0637, z), 'brass', axis='y', seg=14, seg2=5)
                if i < 4:
                    for x in sides():
                        tube([(-x*.0098, .0630, z), (0, .0672+.0014*x, z+.009), (x*.0098, .0630, z+.018)], .0019, 'cloth~.5#f3efe4', 7, 4, flat=.7)
            tube([(-.0098, .0635, .086), (0, .068, .087), (.0098, .0635, .086)], .0019, 'cloth~.5#f3efe4', 7, 4)
            for x in sides():  # bow
                tube([(0, .069, .087), (x*.018, .075, .097), (x*.030, .076, .088), (x*.017, .074, .080), (0, .069, .087)], .0018, 'cloth~.5#f3efe4', 7, 5)
                tube([(0, .069, .087), (x*.010, .076, .070), (x*.017, .075, .048), (x*.014, .074, .034)], .0018, 'cloth~.5#f3efe4', 7, 5)
            ball(.0036, (0, .0695, .087), 'cloth~.5#f3efe4', seg=12, rows=8)
            # maker's patch on the cuff front
            with at(0, -.0592, .045):
                rbox(.052, .004, .030, m='leather~.5#1b1c1f', r=.0015, c=True)
                text('EVANI', .0115, (0, -.0021, -.0058), 'gold', t=.0010)


@asset('play', 'trophy-cup-gold', 'team-sports-sim arcade-racer platform-fighter', 'award prize')
def _():
    g, g2 = 'gold#e0b04a', 'gold#c9922e'
    # stepped black marble plinth with plates
    for sx, z, h, r in ((.196, 0, .014, .003), (.180, .0135, .040, .003), (.168, .053, .010, .0045)):
        rbox(sx, sx, h, (0, 0, z), 'gloss#141317', r, 3)
    for i in ring(4):
        rbox(.003, .10, .026, (.0912, 0, .0205), g, .0012)
        for y in sides():
            ball(.0022, (.093, y*.045, .0335), g2, s=(.6, 1, 1), seg=10, rows=6)
    text('CHAMPION', .0105, (0, -.0928, .0285), 'black', t=.0006)
    prof = [(0, 0), (.056, 0), (.0575, .003), (.0555, .0065), (.050, .008), (.046, .013), (.030, .021), (.0165, .031), (.0115, .042), (.0105, .052), (.0145, .056), (.0145, .059), (.011, .062), (.017, .068), (.0235, .076), (.0245, .083), (.021, .091), (.0125, .097), (.0105, .100), (.0165, .103), (.0165, .106), (.0125, .109), (.018, .114)]
    lathe(prof, (0, 0, .063), g, 56)
    # gadrooned lower bowl
    n = 144
    a = np.arange(n)*TAU/n
    rows = []
    for t in np.linspace(0, 1, 13):
        r = .018+.053*math.sin(t*math.pi/2)**.9
        z = .176+.045*t**1.5
        f = np.abs(np.sin(a*12))**.6*.0038*math.sin(math.pi*min(1, t*.96+.04))
        rows.append(np.c_[(r+f)*np.cos(a), (r+f)*np.sin(a), np.full(n, z)])
    loft(rows, g, soft=50, caps=True)
    lathe([(.070, .220), (.0738, .2215), (.0738, .2255), (.0712, .2275), (.0725, .245), (.0765, .275), (.0825, .305), (.0878, .325), (.0905, .3305), (.0935, .3325), (.0935, .3355), (.0905, .337), (.0870, .3345), (.0835, .322), (.0775, .300), (.071, .270), (.064, .235), (.045, .205), (0, .190)], m=g, seg=72)
    torus(.0765, .0016, (0, 0, .2775), g2, seg=64, seg2=6)
    for i in ring(48, .0748, 0):  # beaded girdle
        ball(.0019, (0, 0, .2235), g2, seg=8, rows=5)
    # scrolled handles with acanthus leaves
    for s in sides():
        tube([(s*.0845, 0, .312), (s*.104, 0, .330), (s*.128, 0, .327), (s*.140, 0, .300), (s*.131, 0, .268), (s*.108, 0, .243), (s*.088, 0, .234), (s*.078, 0, .240), (s*.080, 0, .250), (s*.087, 0, .249)], [.0036, .0048, .0058, .0062, .006, .0052, .0044, .0036, .003, .0026], g, 14, 6)
        ball(.0052, (s*.087, 0, .2492), g2, seg=14, rows=8)
        tube([(s*.124, 0, .329), (s*.134, 0, .343), (s*.128, 0, .352), (s*.121, 0, .347), (s*.124, 0, .341)], [.0046, .0036, .003, .0024, .0018], g, 10, 6)
        for t, l, r_ in ((.306, .024, 62), (.278, .022, 100), (.258, .018, 128)):
            x = np.interp(t, [.243, .268, .300, .327], [.108, .131, .140, .128])
            leaf(l, .010, (s*(x+.003), .002, t), g2, (0, -r_, 0 if s > 0 else 180), droop=.35, fold=.4, t=.0012, n=6)
    # embossed star in a laurel wreath
    with at(0, -.0765, .2775, (-11, 0, 0)):
        lathe([(.0245, 0), (.0245, .002), (.0228, .0032), (.0214, .0022), (0, .0022)], (0, .0035, .0), g2, 44, rot=(90, 0, 0))
        extr(star(5, .0145, .0062), .0042, (0, -.0005, 0), g, b=.0012)
        for s in sides():
            for i in range(9):
                b = math.radians(-82+i*17.5)
                p = (s*.0295*math.cos(b), .0012-.004*abs(math.cos(b))*-1, .0295*math.sin(b))
                with at(*p, rot=(0, -math.degrees(b)*s+(0 if s > 0 else 180), 0)):
                    for q in sides():
                        ball(.0048, (q*.0024, 0, .0025), g, s=(.38, .28, 1), rot=(0, q*30, 0), seg=10, rows=6)


@asset('play', 'surfboard-tropical', 'skate-and-extreme-sports', 'sport beach')
def _():
    S.budget = 24000
    hw = lambda y: .262*np.maximum(0, 1-(np.abs(y+.08)/np.where(y > -.08, 1.09, .925))**2.5)**.62
    rock_ = lambda y: .118+.115*np.maximum(0, -y-.35)**1.8+.028*np.maximum(0, y-.55)**1.6
    nu = 84
    ys = -np.cos(np.linspace(.035, math.pi-.06, nu+1))
    ys[0], ys[-1] = -.9995, .9985
    def art(X, Y):
        """Sunset over palms: painted deck."""
        c = tone_(np.clip((Y+1)/2, 0, 1))
        d_ = np.hypot(X, (Y+.12)*1.0)
        c = mix(c, '#ffe9a8', step(-d_, -.150, -.140))
        c = mix(c, '#ffc24a', step(-d_, -.165, -.155)*step(d_, .148, .152))
        sea = step(Y, .055+.012*np.sin(X*24), .060+.012*np.sin(X*24))
        c = np.where(sea[:, None] > .5, tone2(np.clip((Y-.05)/.9, 0, 1)), c)
        for k, (y0, a_) in enumerate(((.16, .020), (.27, .026), (.40, .030), (.55, .034))):
            q = np.exp(-((Y-y0-a_*np.sin(X*(26-k*3)+k*1.7))/(.007+.002*k))**2)
            c = mix(c, '#eafaf4', q*.85)
        return c
    tone_ = lambda t: np.stack([np.interp(t, [0, .22, .38, .53], [lin(h)[k] for h in ('#3a1f5c', '#c2356a', '#f2703a', '#ffb347')]) for k in range(3)], -1)
    tone2 = lambda t: np.stack([np.interp(t, [0, .25, .6, 1], [lin(h)[k] for h in ('#1f9aa8', '#157a98', '#0f4f78', '#0a2f52')]) for k in range(3)], -1)
    # finer deck so the artwork stays crisp
    def grid(nu, nv, face):
        ys2 = np.interp(np.linspace(0, nu, nu+1)/nu, np.linspace(0, 1, len(ys)), ys)
        v2 = np.linspace(-1, 1, nv+1)
        v2 = np.sign(v2)*(1-(1-np.abs(v2))**1.45)
        Y, X = np.meshgrid(ys2, v2, indexing='ij')
        W = np.maximum(hw(Y), .004)
        th = np.minimum(1, W/.13)**.8
        if face > 0:
            Z = rock_(Y)+(.034*(1-np.abs(X)**2.6)**.62+.0035*np.exp(-(X/.5)**2))*th
        else:
            Z = rock_(Y)-(.026*(1-np.abs(X)**4.5)**.6-.0035*np.exp(-(X/.35)**2))*th
        i, j = np.meshgrid(np.arange(nu), np.arange(nv), indexing='ij')
        A = (i*(nv+1)+j).ravel()
        F = np.vstack([np.c_[A, A+nv+1, A+nv+2], np.c_[A, A+nv+2, A+1]])
        return np.stack([X*W, Y, Z], -1).reshape(-1, 3), F
    V, F = grid(170, 64, 1)
    n = np.cross(V[F[:, 1]]-V[F[:, 0]], V[F[:, 2]]-V[F[:, 0]]).sum(0)[2]
    c = art(V[:, 0], V[:, 1])
    e = np.abs(V[:, 0])/np.maximum(hw(V[:, 1]), .004)
    c = mix(c, '#f6efdc', step(e, .955, .97))
    emit(V, F if n > 0 else F[:, ::-1], 'gloss#ffffff', soft=80, tint=np.clip(c, 0, 1))
    V, F = grid(60, 24, -1)
    n = np.cross(V[F[:, 1]]-V[F[:, 0]], V[F[:, 2]]-V[F[:, 0]]).sum(0)[2]
    c = mix(np.repeat(lin('#f6efdc')[None], len(V), 0), '#1f9aa8', step(-V[:, 1], .35, .37)*.9)
    emit(V, F if n < 0 else F[:, ::-1], 'gloss#ffffff', soft=80, tint=np.clip(c, 0, 1))
    zt = lambda x, y: float(rock_(np.array(y))+(.034*(1-min(1, abs(x)/max(float(hw(np.array(y))), .004))**2.6)**.62+.0035*math.exp(-(x/max(float(hw(np.array(y))), .004)/.5)**2))*min(1, float(hw(np.array(y)))/.13)**.8)
    # wooden stringer
    y = np.linspace(-.985, .975, 60)
    V = np.vstack([[(s*.0022, q, zt(0, q)+.0007) for q in y] for s in (-1, 1)])
    emit(V, [f for k in range(59) for f in ((k, 60+k, 61+k), (k, 61+k, k+1))], 'wood~.4#b98f5c', soft=60)
    # palms painted on the deck as thin inlays
    for s, x0, y0, h in ((-1, -.135, .06, .30), (1, .150, .07, .22)):
        q = spline([(x0, y0), (x0-s*.004, y0-h*.35), (x0-s*.02, y0-h*.7), (x0-s*.05, y0-h)], 6)
        w_ = np.interp(np.linspace(0, 1, len(q)), [0, .2, 1], [.011, .007, .0045])
        V = np.vstack([[(a+z*b, c_, zt(a+z*b, c_)+.0010) for (a, c_), b in zip(q, w_)] for z in (-1, 1)])
        m = len(q)
        F = [f for k in range(m-1) for f in ((k, m+k, m+k+1), (k, m+k+1, k+1))]
        nz = np.cross(V[F[0][1]]-V[F[0][0]], V[F[0][2]]-V[F[0][0]])[2]
        emit(V, F if nz > 0 else [f[::-1] for f in F], 'gloss#1c1430', soft=60)
        for k in range(8):
            a = math.radians(-100+k*51+rand(-8, 8))
            l = h*rand(.34, .46)
            t = np.linspace(0, 1, 11)
            cx = q[-1][0]+l*t*np.cos(a)
            cy = q[-1][1]+l*t*np.sin(a)+.30*l*t**2
            nx, ny = -np.sin(a), np.cos(a)
            wd = .013*np.sin(math.pi*t**.7)*(1+.35*np.where(np.arange(11) % 2, -1, 1))+.0004
            V = np.vstack([[(X, Y_, zt(X, Y_)+.0014+k*.00012) for X, Y_ in zip(cx+z*wd*nx, cy+z*wd*ny)] for z in (-1, 1)])
            F = [f for u in range(10) for f in ((u, 11+u, 12+u), (u, 12+u, u+1))]
            nz = np.cross(V[F[0][1]]-V[F[0][0]], V[F[0][2]]-V[F[0][0]])[2]
            emit(V, F if nz > 0 else [f[::-1] for f in F], 'gloss#1c1430', soft=60)
    # traction pad, leash plug, leash and fins
    for k in (-1, 0, 1):
        for r_ in range(4):
            y0 = .640+r_*.056
            sx = .062 if y0 < .78 else .052
            rbox(sx, .050, .0055, (k*(sx+.005), y0, zt(k*.066, y0)-.0012), 'rubber~.5#22252b', .002, 2, rot=(-2-r_*.8, k*5, 0))
            for q in range(5):
                box(sx*.88, .003, .0034, (k*(sx+.005), y0-.018+q*.009, zt(k*.066, y0)+.0024), 'rubber#22252b', b=0, rot=(-2-r_*.8, k*5, 0))
    rbox(.17, .022, .024, (0, .862, zt(0, .862)-.004), 'rubber~.5#22252b', .008, 3, rot=(-6, 0, 0))
    with at(0, .915, zt(0, .915)-.0006):
        lathe([(.013, 0), (.013, .0015), (.0105, .002), (.0095, .0006), (0, .0002)], m='plastic#e9e6de', seg=24)
        rod((-.0095, 0, .0012), (.0095, 0, .0012), .0014, 'steel', seg=8)
    for s in (-1, 0, 1):
        y0 = .80 if s == 0 else .62
        x0 = s*.155
        zb = float(rock_(np.array(y0)))-.0215
        q = spline([(0, 0), (.055, -.045), (.098, -.108), (.135, -.128), (.142, -.118), (.128, -.075), (.122, -.035), (.125, 0)], 5)
        k_ = 1 if s == 0 else .86
        with at(x0, y0, zb+.004, (0, s*-7, s*4)):
            nq = len(q)
            ce = q.mean(0)
            rows = []
            for sg, o in ((-1, 1), (-1, .86), (-1, .45)):
                rows.append(np.c_[np.full(nq, sg*(.0011+.0042*(1-o)**.6))[:, None]*1, (ce+(q-ce)*o)*k_])
            rows = [r for r in rows[::-1]]+[np.c_[-r[:, :1], r[:, 1:]] for r in rows]
            loft(rows, 'gloss#17181c' if s else 'gloss#e2563a', soft=40)
            rbox(.012, .125*k_, .006, (0, .062*k_, -.004), 'plastic#e9e6de', .002)


@asset('play', 'dartboard-classic', 'party-minigames table-sports', 'pub game')
def _():
    blk, cr, rd, gr = '#15161a', '#e3d6b4', '#b0231f', '#1f6a3c'
    with at(0, 0, .26, (90, 0, 0)):
        # surround cabinet ring of rubber with a lip
        lathe([(.2255, -.036), (.2275, -.0362), (.2285, -.034), (.2285, .0005), (.2265, .0028), (.2245, .0028), (.2235, .0012)], m='steel#8d9298', seg=96)
        lathe([(0, -.036), (.2255, -.036), (.2255, -.002)], m='wood~.6#6a4a30', seg=60, sm=1)
        lathe([(.2245, -.004), (.2245, .0008), (.1712, .0008), (.1712, -.004)], m='cloth~.6'+blk, seg=100, sm=1)
        for i in range(20):  # sisal beds pressed between the wires
            a0 = i*18-9
            for r0, r1, k in ((.0162, .0985, 0), (.0995, .1065, 1), (.1075, .1615, 0), (.1625, .1700, 1)):
                m = ((blk, cr), (rd, gr))[k][i % 2]
                q = np.vstack([arc(r1, a0+.25, a0+17.75, 7), arc(r0, a0+17.75, a0+.25, 7 if r0 > .05 else 3)])
                q = q[np.linalg.norm(q-np.roll(q, 1, 0), axis=1) > 1e-6]
                extr(q, .0035, (0, 0, -.0027+rand(0, .0003)), 'cloth~.7'+m, plane='xy', b=0)
        lathe([(.0157, -.002), (.0157, .0010), (.0066, .0010)], m='cloth~.7'+gr, seg=40, sm=1)
        lathe([(.0064, .0010), (.0056, .0014), (0, .0014)], m='cloth~.7'+rd, seg=28, sm=1)
        # spider: thin blades and rings
        for r in (.00635, .0159, .0990, .1070, .1620, .1706):
            lathe([(r-.0005, .0004), (r-.0001, .0028), (r+.0001, .0028), (r+.0005, .0004)], m='silver#c9cdd2', seg=112 if r > .05 else 36, sm=1)
        for i in ring(20, 0, 9):
            V = [(.0159, -.0005, .0004), (.0159, .0005, .0004), (.0159, 0, .0027), (.1765, -.0005, .0004), (.1765, .0005, .0004), (.1765, 0, .0027)]
            emit(np.array(V), [(0, 3, 5), (0, 5, 2), (1, 2, 5), (1, 5, 4), (3, 4, 5)], 'silver#c9cdd2', soft=30)
        # wire number ring
        num = (20, 1, 18, 4, 13, 6, 10, 15, 2, 17, 3, 19, 7, 16, 8, 11, 14, 9, 12, 5)
        seg_ = {'0': [(0, 0), (1, 0), (1, 2), (0, 2), (0, 0)], '1': [(.2, 1.6), (.6, 2), (.6, 0)], '2': [(0, 1.7), (.3, 2), (.8, 2), (1, 1.6), (.9, 1.1), (0, 0), (1, 0)], '3': [(0, 1.8), (.4, 2), (.9, 1.8), (.9, 1.3), (.4, 1.05), (.9, .8), (1, .3), (.5, 0), (0, .2)], '4': [(.75, 0), (.75, 2), (0, .6), (1, .6)], '5': [(1, 2), (.1, 2), (0, 1.1), (.6, 1.25), (1, .8), (.9, .2), (.4, 0), (0, .2)], '6': [(.9, 1.9), (.4, 1.8), (0, 1), (0, .3), (.5, 0), (1, .3), (1, .8), (.5, 1.1), (0, .8)], '7': [(0, 2), (1, 2), (.4, 0)], '8': [(.5, 1.05), (.05, 1.4), (.2, 1.9), (.8, 1.9), (.95, 1.4), (.5, 1.05), (0, .6), (.1, .1), (.9, .1), (1, .6), (.5, 1.05)], '9': [(1, 1.2), (.5, .95), (0, 1.2), (0, 1.75), (.5, 2), (1, 1.7), (1, 1), (.6, .2), (.1, .1)]}
        for i, nu_ in enumerate(num):
            a = 90-i*18
            with at(.1965*math.cos(math.radians(a)), .1965*math.sin(math.radians(a)), .0030, (0, 0, a-90)):
                s_ = str(nu_)
                for k, ch in enumerate(s_):
                    x0 = (k-(len(s_)-1)/2)*.0125-.0045
                    tube([(x0+p*.009, -.0105+q*.0105, 0) for p, q in seg_[ch]], .00095, 'silver#dfe3e7', 6, 2)
        for r in (.1825, .2115):
            torus(r, .0009, (0, 0, .0024), 'silver#dfe3e7', seg=96, seg2=5)
        for i in ring(10, 0, 9):
            rod((.1706, 0, .0020), (.2235, 0, .0020), .0009, 'silver#dfe3e7', seg=5)
        # three darts: treble twenty, bull and a near miss
        for x, y, rx, ry, c in ((.004, .1030, 7, 4, '#c4302a'), (-.012, .0940, 4, -6, '#c4302a'), (.002, .0010, 6, 2, '#c4302a')):
            with at(x, y, 0, (rx, ry, rand(0, 90))):
                lathe([(0, -.006), (.0011, .002), (.0011, .028), (.0024, .031), (.0032, .036), (.0036, .046), (.0036, .070), (.0030, .080), (.0024, .084)], m='steel', seg=16)
                for k in range(11):
                    lathe([(.0035, .043+k*.0032), (.0042, .0436+k*.0032), (.0042, .0451+k*.0032), (.0035, .0457+k*.0032)], m='brass' if k in (0, 10) else 'metal#5d6268', seg=16, sm=1)
                lathe([(.0023, .083), (.0030, .086), (.0022, .092), (.0020, .122), (.0026, .126), (0, .129)], m='gloss#17181c', seg=12)
                for k in ring(4):
                    q = [(.0015, .1075), (.0060, .1090), (.0195, .1230), (.0205, .1300), (.0195, .1420), (.0160, .1455), (.0015, .1480)]
                    extr(q, .0006, m='gloss'+c, plane='xz', b=0)
                    extr([(.0060, .1200), (.0165, .1290), (.0165, .1350), (.0060, .1270)], .0009, m='gloss#f0ede4', plane='xz', b=0)
        for p in ((.0, .1030), (-.05, .06), (.03, -.13), (.09, .03), (-.12, -.04), (.02, .07), (-.03, .11)):  # old dart holes
            cyl(.0010, .0004, (p[0]+.006, p[1]+.004, .0010), 'black', seg=8, b=0)
    # oak wall plaque with a brass maker's plate
    rbox(.50, .018, .50, (0, .048, .01), 'oak', .008, 3, grain='z')
    for x in sides():
        for z in sides():
            screw((x*.225, .039, .26+z*.225), .006, (90, 0, 0), 'brass')
    rbox(.09, .004, .020, (0, .038, .020), 'brass', .0015)
    text('EVANI', .010, (0, .0360, .025), 'black', t=.0006)
