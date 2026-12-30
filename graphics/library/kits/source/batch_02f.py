"""Batch 2: furniture with real joinery, turned and bent wood, piped upholstery, tufting and fittings."""
from batch_02_kit import *  # noqa: F401,F403


def frame_at(T, ref):
    v = np.cross(ref, T)
    v /= np.maximum(np.linalg.norm(v, axis=1), 1e-9)[:, None]
    return v, np.cross(T, v)


def limb(pts, w, d, m='oak', sm=5, ref=(0, 1, 0), r=.28, seg=2, soft=40):
    """Squared, softly rounded timber following a curve. w across ref, d along it; both may be lists."""
    p = spline(pts, sm) if sm and len(pts) > 2 else np.asarray(pts, float)
    t = np.linspace(0, 1, len(p))
    f = lambda x: np.full(len(p), x) if np.isscalar(x) else np.interp(t, np.linspace(0, 1, len(x)), x)
    W, D = f(w), f(d)
    T = np.gradient(p, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    v, u = frame_at(T, np.asarray(ref, float))
    rows = []
    for i in range(len(p)):
        q = np.asarray(rrect(W[i], D[i], r*min(W[i], D[i]), seg))
        rows.append(p[i]+q[:, :1]*v[i]+q[:, 1:]*u[i])
    # soften both ends
    def cap(a, k):
        c = a.mean(0)
        return c+(a-c)*k
    e = .25*min(W[0], D[0])
    f_ = .25*min(W[-1], D[-1])
    rows = [cap(rows[0], .8)]+[rows[0]+T[0]*e*.35]+rows[1:-1]+[rows[-1]-T[-1]*f_*.35]+[cap(rows[-1], .8)]
    return loft(rows, m, soft=soft, grain='z')


def turned(h, prof, at_=(0, 0, 0), m='oak', rot=(0, 0, 0), seg=18, sm=3):
    """Turned spindle from (height share, radius) pairs."""
    P = [(r, h*z) for z, r in prof]
    P = [(0, P[0][1])]+(list(map(tuple, spline(P, sm))) if sm else P)+[(0, P[-1][1])]
    return lathe(P, at_, m, seg, rot, sm=0, grain='z')


def spin(a, b, prof, m, seg=12, sm=3):
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = b-a
    L = np.linalg.norm(d)
    with at(*a, rot=(math.degrees(math.atan2(-d[1], math.hypot(d[0], d[2]))) if abs(d[2]) > 1e-9 or abs(d[0]) > 1e-9 else -math.copysign(90, d[1]), math.degrees(math.atan2(d[0], d[2])), 0)):
        turned(L, prof, m=m, seg=seg, sm=sm)


def puffy(sx, sy, sz, at_=(0, 0, 0), m='cloth', rot=(0, 0, 0), puff=(.01, .01, .03), n=9, r=None, wr=.004, pipe_=None, dent=None, seed=1, seams=True, buttons=()):
    """Stuffed cushion: swollen faces, gathers along the seams, soft wrinkles and piping."""
    H = np.array([sx, sy, sz])/2
    r = .42*min(sx, sy, sz) if r is None else r

    def f(V):
        U = V/H
        e = np.max(np.abs(U[:, :2]), 1)
        g = waves(V/max(sx, sy)*1.0, 5, seed)*wr*(1.1-np.clip(e, 0, 1)**3)
        ang = np.arctan2(V[:, 1]/H[1], V[:, 0]/H[0])
        g = g+.35*wr*np.sin(ang*26+3*np.sin(ang*3+seed))*np.clip((e-.55)/.4, 0, 1)*np.clip(1.02-e, 0, .3)*4
        V = V.copy()
        V[:, 2] += g*np.sign(U[:, 2])*np.clip(np.abs(U[:, 2])*1.6, 0, 1)
        for (bx, by, bd) in buttons:
            q = np.exp(-(np.hypot(V[:, 0]-bx, V[:, 1]-by)/(.055))**1.3)
            V[:, 2] -= bd*q*(U[:, 2] > 0)
        if dent:
            q = np.exp(-(((V[:, 0]-dent[0])/dent[2])**2+((V[:, 1]-dent[1])/dent[3])**2))
            V[:, 2] -= dent[4]*q*(U[:, 2] > 0)
        return V
    with at(*at_, rot=rot):
        rbox(sx, sy, sz, (0, 0, 0), m, r, 3, c=True, puff=puff, n=n, warp=f)
        if pipe_:
            w, c = pipe_
            q = np.array(rrect(sx-2*w, sy-2*w, r*.75, 5))
            for s in sides():
                e = .30*sz
                tube(np.c_[q*(1-.0), np.full(len(q), s*e)], w, c, 6, 0, True)
        for bx, by, bd in buttons:
            ball(.012, (bx, by, sz/2+puff[2]*(1-(bx/H[0])**2)*(1-(by/H[1])**2)-bd*.96), m, s=(1, 1, .5), seg=12, rows=6)


def peg(p, r=.004, rot=(90, 0, 0), m='wood~.2#4a3018'):
    with at(*p, rot=rot):
        lathe([(r, 0), (r, r*.3), (r*.7, r*.55), (0, r*.6)], m=m, seg=10)


def pad_feet(xy, r=.014, z=0, m='rubber'):
    for x, y in xy:
        cyl(r, .006, (x, y, z), m, seg=16, b=.001)


def scoop(w, d, t, at_, m, wf=None, dip=.012, r=.05, n=15, nose=.012):
    """Carved wooden seat: rounded outline, two shallow hollows and a rolled front edge."""
    def outline(k):
        return np.array(rrect(w, d, r, 5))
    def f(V):
        V = V.copy()
        u, v = V[:, 0]/(w/2), V[:, 1]/(d/2)
        if wf:
            V[:, 0] *= 1+(wf-1)*(1-v)/2
        top = V[:, 2] > 0
        q = np.exp(-(((np.abs(u)-.40)/.36)**2+((v-.12)/.55)**2))
        V[:, 2] -= dip*q*top
        V[:, 2] -= nose*np.clip(-(v+.6)/.4, 0, 1)**2
        # round the plan corners
        e = np.clip(np.abs(u)-.72, 0, 1)/.28*np.clip(np.abs(v)-.72, 0, 1)/.28
        V[:, 0] *= 1-.10*e
        V[:, 1] *= 1-.10*e
        return V
    with at(*at_):
        rbox(w, d, t, m=m, r=t*.42, seg=3, n=n, c=True, warp=f, grain='y')


@asset('home', 'dining-chair-oak', HOME, 'seat furniture')
def _():
    w = 'oak'
    for s in sides():
        limb([(s*.205, -.2, 0), (s*.2, -.195, .22), (s*.196, -.19, .435)], [.026, .034, .04], [.026, .034, .04], w)
        limb([(s*.185, .245, 0), (s*.182, .205, .24), (s*.18, .195, .45), (s*.186, .225, .7), (s*.19, .285, .93)], [.026, .034, .036, .032, .026], [.03, .036, .042, .032, .022], w, ref=(0, 1, 0))
        limb([(s*.198, -.17, .405), (s*.182, .18, .405)], .02, .058, w, 0, ref=(0, 0, 1))
        limb([(s*.2, -.175, .2), (s*.183, .195, .2)], .016, .026, w, 0, ref=(0, 0, 1))
        for y, z in ((-.2125, .418), (-.2125, .392)):
            peg((s*.197, y+.0025, z))
    limb([(-.185, -.192, .405), (.185, -.192, .405)], .02, .058, w, 0, ref=(0, 0, 1))
    limb([(-.17, .195, .405), (.17, .195, .405)], .02, .058, w, 0, ref=(0, 0, 1))
    limb([(-.192, .02, .2), (.192, .02, .2)], .016, .026, w, 0, ref=(0, 0, 1))
    scoop(.45, .43, .03, (0, -.008, .45), w, .0+1.06, .011)
    # steam-bent crest, lower rail and tapered slats
    arcy = lambda x, z: np.interp(z, [.45, .7, .93], [.195, .225, .285])+.032*(1-(x/.19)**2)
    limb([(x, arcy(x, .895), .895+.012*(1-(x/.19)**2)) for x in np.linspace(-.192, .192, 9)], .02, [.066, .076, .08, .076, .066], w, 0, ref=(0, .28, 1))
    limb([(x, arcy(x, .56), .56) for x in np.linspace(-.18, .18, 9)], .017, .036, w, 0, ref=(0, .1, 1))
    for x in np.linspace(-.118, .118, 5):
        limb([(x*.94, arcy(x*.94, .57), .568), (x, arcy(x, .7)-.012, .71), (x*1.04, arcy(x*1.04, .87), .868)], [.026, .032, .036], .010, w, 4)
    for s in sides():
        peg((s*.188, .262, .9))
        cyl(.014, .003, (s*.205, -.2, -.003), 'cloth~.5#6a6258', seg=12, b=0)
        cyl(.014, .003, (s*.185, .247, -.003), 'cloth~.5#6a6258', seg=12, b=0)


@asset('home', 'cafe-chair-bistro', HOME+' cooking-and-time-management', 'seat furniture restaurant')
def _():
    e, c = 'enamel#2e5f58', 'enamel#2a5750'
    r = .0115
    # one continuous hoop makes the back legs and rounded back
    hoop = [(-.19, .215, .004), (-.182, .185, .24), (-.178, .178, .45), (-.18, .205, .66), (-.165, .245, .80), (-.10, .262, .868), (0, .268, .888), (.10, .262, .868), (.165, .245, .80), (.18, .205, .66), (.178, .178, .45), (.182, .185, .24), (.19, .215, .004)]
    tube(hoop, r, e, 14, 6)
    for s in sides():
        tube([(s*.196, -.205, .004), (s*.186, -.185, .24), (s*.176, -.168, .425), (s*.15, -.15, .447), (s*.10, -.14, .449)], r, e, 14, 5)
        # crossed flat straps, riveted where they meet
        a = 1 if s > 0 else -1
        y0 = .004*s
        limb([(-a*.176, .19+y0, .53), (-a*.09, .216+y0, .62), (0, .232+y0, .69), (a*.09, .246+y0, .765), (a*.148, .25+y0, .82)], .0045, .024, c, 4, ref=(0, 0, 1))
        rod((s*.189, -.192, .19), (s*.185, .19, .19), .007, e, seg=12)
    tube([(-.186, -.19, .27), (-.15, -.205, .275), (0, -.212, .278), (.15, -.205, .275), (.186, -.19, .27)], .007, e, 12, 4)
    limb([(-.178, .19, .53), (-.09, .213, .53), (0, .22, .53), (.09, .213, .53), (.178, .19, .53)], .004, .022, c, 4, ref=(0, 0, 1))
    lathe([(.012, 0), (.012, .002), (.008, .005), (0, .006)], (0, .2265, .69), 'brass', 16, rot=(90, 0, 0))
    # pressed seat: dished pan, rolled rim, radiating slots
    with at(0, 0, .452):
        N = 72
        a = np.linspace(0, TAU, N, endpoint=False)
        sq = lambda k: np.c_[.205*k*np.sign(np.cos(a))*np.abs(np.cos(a))**.72, .2*k*np.sign(np.sin(a))*np.abs(np.sin(a))**.72]
        rows = [np.c_[sq(k), np.full(N, z)] for k, z in ((.93, -.016), (.985, -.018), (1.0, -.010), (1.0, .0), (.985, .007), (.95, .009), (.90, .006), (.86, -.001), (.7, -.004), (.35, -.006), (.02, -.0065))]
        loft(rows, e, soft=45, caps=True)
        for i in ring(14):
            limb([(.055, 0, -.0045), (.10, 0, -.0035), (.15, 0, -.0018)], .011, .0024, 'black', 0, ref=(0, 0, 1), r=.45)
        lathe([(.034, 0), (.034, .002), (.028, .003), (.022, .0022), (0, .0022)], (0, 0, -.007), 'brass', 28)
    for s in sides():
        for y, x in ((-.205, .196), (.215, .19)):
            lathe([(.0145, 0), (.016, .003), (.0145, .024), (.0118, .027)], (s*x, y, 0), 'rubber', 16)
        for p in ((s*.1786, .177, .447), (s*.1765, -.169, .43)):
            ball(.0085, p, 'enamel#274f49', s=(1.6, 1.6, .7), seg=14, rows=8)
        screw((s*.12, .2475-.0+.0125, .792), .0045, (-100, 0, 0), 'brass')


@asset('home', 'carver-chair-upholstered', HOME+' visual-novel', 'seat furniture armchair')
def _():
    w, c, c2 = 'mahogany', 'cloth#9a3b3a', 'cloth#7c2c2c'
    for s in sides():
        with at(s*.245, -.215, 0):  # turned, fluted front legs on brass castors
            turned(.33, [(0, .012), (.03, .016), (.1, .016), (.16, .021), (.55, .027), (.72, .029), (.77, .022), (.80, .031), (.85, .031), (.88, .022), (1, .027)], (0, 0, .055), w, seg=22, sm=3)
            for i in ring(10):
                tube([(.0190, 0, .125), (.0236, 0, .2), (.0268, 0, .275)], .0022, w, 5, 2)
            rbox(.056, .056, .075, (0, 0, .372), w, .005)
            for i in ring(4):
                with at(.0285, 0, .41, (0, 90, 0)):
                    lathe([(.018, 0), (.018, .002), (.013, .002), (.010, .005), (0, .006)], m=w, seg=18)
            lathe([(.015, .038), (.0175, .042), (.0165, .062), (.018, .066), (.012, .068)], m='brass', seg=18)
            tube([(0, .0, .042), (0, .013, .034), (0, .013, .018)], .0045, 'brass', 8, 3)
            lathe([(.0045, -.008), (.0155, -.008), (.0175, -.004), (.0175, .004), (.0155, .008), (.0045, .008)], (0, .013, .0176), 'brass', 24, axis='x')
        limb([(s*.215, .275, 0), (s*.215, .235, .2), (s*.218, .215, .42), (s*.226, .245, .7), (s*.232, .325, 1.0)], [.03, .036, .04, .036, .03], [.03, .036, .042, .034, .026], w)
        limb([(s*.245, -.19, .405), (s*.222, .2, .405)], .026, .075, w, 0, ref=(0, 0, 1))
        # scrolled arm on a raked support, with a stuffed pad
        limb([(s*.245, -.135, .43), (s*.262, -.12, .5), (s*.276, -.15, .58), (s*.277, -.19, .655)], [.034, .028, .026, .03], [.034, .03, .028, .032], w)
        limb([(s*.232, .262, .715), (s*.262, .16, .70), (s*.28, .02, .675), (s*.28, -.12, .665), (s*.278, -.205, .672), (s*.277, -.246, .66), (s*.277, -.25, .632), (s*.277, -.228, .625)], [.026, .032, .038, .04, .042, .04, .036, .028], [.026, .026, .024, .024, .026, .024, .02, .014], w, ref=(0, 0, 1))
        with at(s*.2775, -.02, .694, (-2.5, 0, 0)):
            rbox(.05, .22, .03, m=c, r=.0145, seg=3, c=True, puff=(.002, .003, .008), n=5)
            q = np.array(rrect(.0505, .2205, .016, 4))
            tube(np.c_[q, np.full(len(q), -.008)], .0022, c2, 6, 0, True)
    limb([(-.22, -.215, .405), (.22, -.215, .405)], .026, .075, w, 0, ref=(0, 0, 1))
    limb([(-.2, .215, .405), (.2, .215, .405)], .026, .075, w, 0, ref=(0, 0, 1))
    puffy(.525, .47, .10, (0, -.005, .475), c, puff=(.006, .008, .028), n=11, r=.036, wr=.003, dent=(0, 0, .13, .12, .010), seed=3)
    # brass nails and gimp along the seat
    for s in sides():
        q = [np.array([s*(.2625-.0*t), -.215+.42*t, .443]) for t in np.linspace(0, 1, 24)]
        tube([(s*.2645, -.225, .4345), (s*.2645, .2, .4345)], .004, c2, 6, 0)
        for p in q:
            ball(.0052, p, 'brass', s=(.6, 1, 1), seg=8, rows=5)
    tube([(-.255, -.243, .4345), (.255, -.243, .4345)], .004, c2, 6, 0)
    for x in np.linspace(-.245, .245, 28):
        ball(.0052, (x, -.242, .443), 'brass', s=(1, .6, 1), seg=8, rows=5)
    # deep-buttoned back in a moulded frame
    tilt = -math.degrees(math.atan2(.08, .3))
    with at(0, .268, .775, (90+tilt, 0, 0)):
        bt = [(x, y, .024) for y, xs in ((-.13, (-.11, 0, .11)), (-.045, (-.055, .055)), (.04, (-.11, 0, .11)), (.125, (-.055, .055))) for x in xs]
        puffy(.42, .445, .06, (0, .004, .012), c, puff=(.0, .0, .03), n=21, r=.022, wr=.001, buttons=bt, seed=5)
        q = np.array(rrect(.427, .452, .02, 5))
        tube(np.c_[q, np.full(len(q), .016)], .0035, c2, 6, 0, True)
        rbox(.43, .45, .014, (0, .004, -.026), 'cloth#6a2626', .004, c=True)
    limb([(x, .326-.0*x, .996+.036*math.cos(x/.25*math.pi/2)**1.5+.012*math.exp(-(x/.06)**2)) for x in np.linspace(-.25, .25, 25)], [.026, .03, .034, .03, .026], [.034, .044, .058, .07, .058, .044, .034], w, 0, ref=(0, .25, 1))
    limb([(-.21, .228, .545), (.21, .228, .545)], .024, .04, w, 0, ref=(0, .2, 1))
    for s in sides():
        scroll((s*.052, 1.025), .017, .003, w, 1.3, math.pi/2, -s, .304, .5)
        ball(.012, (s*.236, .326, 1.003), w, seg=14, rows=8)
    lathe([(.013, 0), (.013, .003), (.008, .006), (0, .007)], (0, .308, 1.04), w, 16, rot=(105, 0, 0))


@asset('home', 'rocking-chair', HOME+' psychological-horror', 'seat furniture porch')
def _():
    w = 'walnut'
    rk = lambda y: .018+.36*(y-.02)**2
    for s in sides():
        limb([(s*.235, y, rk(y)) for y in np.linspace(-.42, .55, 17)], [.026, .03, .03, .024], [.022, .034, .034, .02], w, 0, ref=(0, 0, 1))
        leg = [(0, .012), (.08, .016), (.22, .021), (.3, .015), (.34, .023), (.38, .015), (.6, .022), (.85, .017), (1, .013)]
        spin((s*.235, -.205, rk(-.205)+.01), (s*.205, -.165, .425), leg, w, 16)
        spin((s*.235, .235, rk(.235)+.01), (s*.19, .165, .425), leg, w, 16)
        st = [(0, .008), (.3, .011), (.5, .016), (.7, .011), (1, .008)]
        spin((s*.224, -.19, .2), (s*.216, .2, .215), st, w, 12)
        # arm, its turned post and short spindles
        spin((s*.225, -.145, .445), (s*.262, -.19, .665), [(0, .011), (.12, .016), (.3, .021), (.5, .013), (.55, .02), (.6, .013), (.85, .017), (1, .011)], w, 14)
        for k in range(3):
            y = -.07+k*.075
            spin((s*(.222-k*.006), y, .445), (s*(.264-k*.004), y+.0, .668-.0*k), [(0, .006), (.35, .0095), (1, .006)], w, 9, 2)
        with at(s*.262, .0, .672):
            p = spline([(-.03, -.255), (-.012, -.272), (.018, -.268), (.034, -.235), (.03, -.17), (.018, -.05), (.012, .1), (.004, .24), (-.020, .24), (-.022, .1), (-.024, -.05), (-.036, -.17)], 5, True)
            rextr(np.c_[p[:, 0]*s, p[:, 1]], .022, .008, plane='xy', m=w, grain='y')
        # back posts
        spin((s*.185, .175, .44), (s*.222, .335, 1.115), [(0, .013), (.06, .019), (.2, .019), (.24, .013), (.27, .021), (.31, .013), (.6, .017), (.85, .015), (.89, .021), (.92, .012), (1, .013)], w, 16)
        lathe([(.009, 0), (.015, .006), (.017, .017), (.012, .03), (.005, .036), (.006, .041), (0, .047)], (s*.2222, .336, 1.113), w, 16, rot=(-13, s*3, 0), sm=0)
    spin((-.232, -.195, .15), (.232, -.195, .15), [(0, .008), (.3, .013), (.45, .013), (.5, .02), (.55, .013), (.7, .013), (1, .008)], w, 14)
    spin((-.22, -.18, .25), (.22, -.18, .25), [(0, .008), (.5, .012), (1, .008)], w, 12, 2)
    spin((-.22, .21, .2), (.22, .21, .2), [(0, .008), (.5, .014), (1, .008)], w, 12, 2)
    scoop(.52, .47, .036, (0, -.005, .435), w, 1.06, .012)
    by = lambda z, x: .175+(z-.44)*.237+.030*(1-(x/.21)**2)
    for z, h in ((.985, .125), (.545, .045)):
        limb([(x, by(z, x), z+(.022*(1-(x/.2)**2) if h > .1 else 0)) for x in np.linspace(-.2, .2, 11)], .016, [h*.75, h, h*.75] if h > .1 else h, w, 0, ref=(0, .237, 1))
    for i, x in enumerate(np.linspace(-.15, .15, 7)):
        spin((x*.96, by(.56, x), .555), (x*1.06, by(.945, x*1.06), .945), [(0, .006), (.1, .008), (.42, .0125), (.5, .008), (.55, .0125), (.9, .008), (1, .006)], w, 10, 2)
    # carved wheat mark on the crest
    for k in range(5):
        for s in sides():
            z = .965+k*.013
            ball(.0085, (s*.0085, by(z, 0)-.0095, z), w, s=(.45, .35, 1), rot=(0, s*32, 0), seg=10, rows=6)
    tube([(0, by(.945, 0)-.0095, .94), (0, by(1.03, 0)-.0095, 1.03)], .0016, w, 6, 0)
    puffy(.42, .38, .05, (0, -.012, .478), 'cloth#c8a86a', puff=(.004, .004, .016), n=9, r=.022, wr=.004, pipe_=(.0035, 'cloth#8a6a3a'), dent=(0, .02, .11, .1, .010), seed=4, buttons=((-.09, -.07, .010), (.09, -.07, .010), (-.09, .08, .010), (.09, .08, .010)))
    for s in sides():  # ties round the posts
        tube([(s*.185, .165, .475), (s*.215, .185, .478), (s*.2, .21, .48), (s*.17, .2, .478)], .003, 'cloth#8a6a3a', 6, 4, True)
        for q in sides():
            tube([(s*.21, .17, .478), (s*(.222+.008*q), .15, .47), (s*(.23+.014*q), .145, .435)], .0028, 'cloth#8a6a3a', 6, 4)


@asset('home', 'bar-stool-chrome', HOME+' cooking-and-time-management', 'seat furniture diner')
def _():
    c = 'gloss#8e1f1c'
    lathe([(0, .004), (.205, .004), (.21, .008), (.21, .013), (.2, .019), (.165, .024), (.11, .032), (.065, .046), (.044, .066), (.037, .092), (.036, .11), (.041, .113), (.041, .121), (.031, .124), (.031, .40), (.036, .403), (.036, .413), (.0245, .416), (.0245, .62), (.03, .625), (.045, .655), (.075, .67), (0, .672)], m='shine', seg=48)
    torus(.198, .006, (0, 0, .006), 'rubber', seg=48, seg2=6)
    # foot ring on curved spokes
    torus(.158, .0115, (0, 0, .27), 'shine', seg=52, seg2=12)
    lathe([(.031, -.022), (.039, -.02), (.041, -.014), (.041, .014), (.039, .02), (.031, .022)], (0, 0, .27), 'shine', 28)
    for i in ring(4, 0, 45):
        tube([(.036, 0, .27), (.08, 0, .262), (.125, 0, .262), (.153, 0, .27)], [.009, .0075, .0075, .009], 'shine', 12, 5)
        screw((.0405, 0, .283), .003, (0, 90, 0), 'steel')
    # gas-lift lever
    tube([(.03, .02, .658), (.09, .05, .655), (.15, .085, .643)], .0045, 'shine', 8, 4)
    lathe([(0, 0), (.007, 0), (.0085, .01), (.0085, .035), (.006, .042), (0, .042)], (.143, .081, .6455), 'black', 14, rot=(0, 104, 30))
    # ribbed chrome band round the seat
    lathe([(.16, 0), (.184, .002), (.19, .006), (.1895, .010), (.1865, .013), (.19, .016), (.19, .020), (.1865, .023), (.19, .026), (.19, .030), (.1865, .033), (.1895, .036), (.19, .040), (.186, .044), (.15, .045)], (0, 0, .668), 'shine', 64)
    lathe([(.0, 0), (.165, 0), (.165, .006), (0, .006)], (0, 0, .664), 'black', 40)
    # piped, pleated cushion with a centre button
    n = 96
    a = np.arange(n)*TAU/n
    rows = []
    for r, z, k in ((.176, .70, 0), (.189, .712, 0), (.193, .727, .3), (.188, .744, .7), (.174, .758, 1), (.15, .767, 1), (.115, .7715, 1), (.08, .7715, 1), (.05, .768, .9), (.026, .761, .6), (.012, .757, 0), (.003, .756, 0)):
        g = np.abs(np.sin(a*8))**.55
        rows.append(np.c_[(r-.004*k*(1-g))*np.cos(a), (r-.004*k*(1-g))*np.sin(a), z-.0085*k*(1-g)])
    loft(rows, c, soft=50)
    torus(.1905, .0048, (0, 0, .7165), 'gloss#f0e6d6', seg=56, seg2=8)
    ball(.0165, (0, 0, .7585), c, s=(1, 1, .45), seg=18, rows=8)
    for i in ring(4, 0, 0):
        screw((.1895, 0, .7055-.0165), .0028, (0, 90, 0), 'shine')


@asset('home', 'sofa-three-seat', HOME, 'couch seat furniture lounge')
def _():
    c, c2 = 'cloth#5a7186', 'cloth#475a6c'
    # frame, plinth rail and splayed walnut feet with brass tips
    rbox(1.94, .80, .13, (0, .0, .135), c, .03, 3, n=5)
    rbox(1.90, .74, .02, (0, 0, .117), 'cloth#2c343c', .004)
    for s in sides():
        for y in sides():
            with at(s*.86, y*.32, .125, (y*-9, s*9, 0)):
                with at(rot=(180, 0, 0)):
                    lathe([(.026, 0), (.0255, .02), (.0165, .088)], m='walnut', seg=18, grain='z')
                    lathe([(.0172, .086), (.0165, .115), (.013, .119), (0, .119)], m='brass', seg=18)
        # rolled arm with a pleated, piped front panel
        with at(s*.965, 0, 0):
            q = np.vstack([[(-.085, .15), (-.09, .36), (-.088, .45)], arc(.112, 172, -32, 12, .022*s*0, .50), [(.09, .36), (.085, .15)]])
            q = q*np.array([1, 1])
            rextr(q, .82, .022, (0, .01, 0), c, 'xz', 4, crown=0)
            q2 = np.asarray(q)
            m_ = q2.mean(0)
            tube(np.c_[(q2[:, 0])*.965, np.full(len(q2), -.401), m_[1]+(q2[:, 1]-m_[1])*.975], .0055, c2, 6, 2, True)
            f = m_+(q2-m_)*.90
            rextr(f, .016, .007, (0, -.402, 0), c, 'xz', 3)
            for i in range(9):
                a = math.radians(170-20*i)
                tube([(.034*math.cos(a), -.411, .50+.034*math.sin(a)), (.09*math.cos(a), -.4125, .50+.09*math.sin(a))], .0025, c2, 5, 0)
            lathe([(.017, 0), (.017, .003), (.010, .008), (0, .009)], (0, -.409, .50), c2, 18, rot=(90, 0, 0))
    # back
    with at(0, .335, .24, (-9, 0, 0)):
        rbox(1.78, .17, .62, m=c, r=.06, seg=4, n=7, puff=(0, .012, .012))
        tube([(-.86, -.075, .575), (.86, -.075, .575)], .005, c2, 6, 0)
    for i in range(3):
        x = (i-1)*.572
        puffy(.565, .62, .165, (x, -.082, .345), c, puff=(.0, .014, .028), n=13, r=.05, wr=.005, pipe_=(.0052, c2), dent=(0, -.02, .16, .15, .014), seed=i+2)
        puffy(.562, .42, .17, (x, .185, .60), c, (74, 0, 0), puff=(.0, .012, .034), n=13, r=.055, wr=.007, pipe_=(.0052, c2), dent=((-1)**i*.05, -.04, .13, .11, .012), seed=i+7)
    # throw pillows, plus a knitted throw over the arm
    for s in sides():
        q = 'cloth#d8a24a' if s > 0 else 'cloth#e6ddca'

        def corner(V, s=s):
            u, v = V[:, 0]/.21, V[:, 1]/.21
            k = 1-.62*np.maximum(np.abs(u), np.abs(v))**2.6
            V = V.copy()
            V[:, 2] = V[:, 2]*k+.004*waves(V/.2, 5, 5+s)
            V[:, 0] *= 1-.10*(1-np.abs(v)**1.5)*np.abs(u)
            V[:, 1] *= 1-.10*(1-np.abs(u)**1.5)*np.abs(v)
            return V
        with at(s*.655, .035, .628, (62, 0, 0)):
            with at(rot=(0, 0, s*9), x=0):
                rbox(.42, .42, .17, m=q, r=.05, seg=3, c=True, n=11, puff=(0, 0, .012), warp=corner)
                e = np.array([(-.212, -.212), (0, -.19), (.212, -.212), (.19, 0), (.212, .212), (0, .19), (-.212, .212), (-.19, 0)])
                tube(np.c_[e, 0*e[:, 0]], .004, 'cloth#a87828' if s > 0 else 'cloth#5a7186', 6, 5, True)
                if s < 0:
                    for k in (-.07, 0, .07):
                        for sg in sides():
                            t = np.linspace(-.15, .15, 9)
                            tube(np.c_[t, np.full(9, k), sg*(.094*(1-.62*np.maximum(np.abs(t)/.21, abs(k)/.21)**2.6)+.0045)], .0035, 'cloth#5a7186', 5, 2, flat=1)
    y = np.linspace(-.24, .10, 15)
    P = lambda u: spline([(-1.072, .21), (-1.083, .36), (-1.084, .50), (-1.045, .588), (-.965, .623), (-.885, .588), (-.848, .50), (-.856, .455)], 5)[int(round(u*35))]
    sheet(lambda u, v: (P(u)[0]+.0035*math.sin(v*22+u*5)*(1 if u < .5 else -1), -.27+.34*v+.012*math.sin(u*6), P(u)[1]+.0035*math.sin(v*18+u*3)), 35, 16, 'cloth~1.6#d9cdb8', .008, soft=70)
    for v in np.linspace(0, 1, 22):
        p = P(0)
        tube([(p[0], -.27+.34*v, p[1]+.003), (p[0]-.004+rand(-.004, .004), -.27+.34*v+rand(-.005, .005), p[1]-.022), (p[0]+rand(-.004, .004), -.27+.34*v+rand(-.008, .008), p[1]-.045)], [.0028, .0028, .0036], 'cloth#d9cdb8', 5, 2)


@asset('home', 'coffee-table-live-edge', HOME, 'furniture lounge')
def _():
    p = spline([(-.6, -.25), (-.42, -.285), (-.2, -.315), (.02, -.275), (.2, -.255), (.42, -.30), (.62, -.28), (.655, -.05), (.64, .2), (.45, .285), (.3, .275), (.1, .235), (-.1, .25), (-.35, .315), (-.58, .29), (-.625, .05)], 8, True)
    n = len(p)
    k = np.arange(n)
    w = 1+.010*np.sin(k*1.7)+.008*np.sin(k*.61)
    # slab with an undercut natural edge carrying a strip of bark
    top = inset(p*w[:, None], .0)
    rows = []
    for o, z in ((.05, .0), (.028, .002), (.014, .012), (.008, .024), (.0045, .038), (.001, .049), (.003, .054), (.010, .0562)):
        j = .004*np.sin(k*1.3+z*300)*(0 < z < .045)
        rows.append(np.c_[inset(top, o)-0*j[:, None], np.full(n, .37+z)])
    s = loft([r for r in rows], 'walnut', soft=40, grain='x')
    side = [np.c_[inset(top, o-.0035), np.full(n, .37+z)+.0025*np.sin(k*2.1)] for o, z in ((.016, .010), (.009, .020), (.0055, .034), (.0035, .045))]
    B = np.vstack(side)
    F = [f for i in range(3) for j in range(n) for f in ((i*n+j, i*n+(j+1) % n, (i+1)*n+(j+1) % n), (i*n+j, (i+1)*n+(j+1) % n, (i+1)*n+j))]
    emit(B, F, 'bark~.4#5d4431', soft=40)
    # growth figure: pale sapwood rim and flowing dark lines, laid as thin inlay
    for o, w_, c in ((.026, .012, '#a9835a'), (.043, .005, '#7d5a3a')):
        a, b = inset(top, o-w_), inset(top, o+w_)
        V = np.vstack([np.c_[a, np.full(n, .4266)], np.c_[b, np.full(n, .4266)]])
        F = [f for j in range(n) for f in ((j, (j+1) % n, n+(j+1) % n), (j, n+(j+1) % n, n+j))]
        emit(V, F, 'wood'+c, soft=40)
    for y0, a_, ph in ((-.12, .022, 0), (-.055, .03, .4), (.02, .034, .7), (.09, .024, 1.1)):
        x = np.linspace(-.54, .56, 34)
        y = y0+a_*np.sin(x*4+ph)+.008*np.sin(x*13+ph)
        wd = .0016+.0012*np.sin(x*9+ph)
        V = np.vstack([np.c_[x, y-wd, np.full(34, .4266)], np.c_[x, y+wd, np.full(34, .4266)]])
        F = [f for j in range(33) for f in ((j, j+1, 35+j), (j, 35+j, 34+j))]
        emit(V, F, 'wood#3f2717', soft=40)
    # filled crack with bow-tie keys
    x = np.linspace(.30, .60, 18)
    y = -.03+.012*np.sin(x*40)+.02*(x-.3)
    wd = np.interp(x, [.3, .5, .6], [.0004, .005, .009])
    V = np.vstack([np.c_[x, y-wd, np.full(18, .4270)], np.c_[x, y+wd, np.full(18, .4270)]])
    emit(V, [f for j in range(17) for f in ((j, j+1, 19+j), (j, 19+j, 18+j))], 'gloss#16211f', soft=40)
    for x_, r_ in ((.40, 4), (.52, -6)):
        yy = np.interp(x_, x, y)
        extr([(-.013, -.034), (.013, -.034), (.005, 0), (.013, .034), (-.013, .034), (-.005, 0)], .0009, (x_, yy, .4268), 'wood#c79a63', 'xy', b=0, rot=(0, 0, r_), grain='y')
    with at(-.33, .13, .4262):
        for r_, c in ((.017, '#3a2416'), (.011, '#5a3a22'), (.006, '#2a1a10')):
            cyl(r_, .0010+.0006*(.017-r_)/.006, m='wood~.3'+c, seg=16, b=0)
    # hairpin legs, three rods each on a screwed plate
    for sx in sides():
        for sy in sides():
            with at(sx*.44, sy*.17, 0, (0, 0, 45 if sx*sy > 0 else -45)):
                q = sx
                rbox(.10, .10, .005, (0, 0, .3655), 'blackiron', .002)
                for i in range(3):
                    a = i*120
                    c_, s_ = math.cos(math.radians(a))*.036, math.sin(math.radians(a))*.036
                    tube([(c_, s_, .366), (q*.028+c_*.35, s_*.35, .08), (q*.034+c_*.16, s_*.16, .014)], .0055, 'blackiron', 8, 3)
                lathe([(0, 0), (.011, 0), (.013, .004), (.0125, .02), (.008, .024), (0, .025)], (q*.034, 0, 0), 'blackiron', 14)
    with at(.2, .06, .4265):  # glazed mug on a cork coaster
        cyl(.05, .005, m='wood~.3#b98f5c', seg=30, b=.001)
        lathe([(0, 0), (.031, 0), (.034, .003), (.040, .012), (.0425, .035), (.042, .065), (.0435, .078), (.0425, .0805), (.040, .079), (.0385, .064), (.0385, .016), (0, .012)], (0, 0, .005), 'ceramic#5f8a8c', 36)
        lathe([(.0423, 0), (.0428, .003), (.0428, .010), (.0432, .013)], (0, 0, .069), 'ceramic#c9b48c', 36)
        cyl(.0385, .001, (0, 0, .062), 'gloss#3a1f12', seg=30, b=0)
        tube([(.041, 0, .066), (.062, 0, .068), (.071, 0, .048), (.06, 0, .027), (.041, 0, .024)], [.0058, .0048, .0045, .0048, .006], 'ceramic#5f8a8c', 10, 5, flat=1.5)
    z = .4265
    for i, (c, w_, d_, h_) in enumerate((('#c8553d', .25, .18, .024), ('#35506a', .235, .165, .018), ('#e8e0cc', .215, .15, .021))):
        with at(-.24, -.06, z, (0, 0, 8+i*13-4*i*i)):
            for q in (0, h_-.0025):
                rbox(w_, d_, .0025, (0, 0, q), 'leather'+c, .0008)
            q = np.vstack([arc(h_/2*1.02, 90, 270, 8, -w_/2+.004, h_/2)])
            q = np.vstack([q, q[::-1]*[1, 1]*.0+(q[::-1]-[-w_/2+.004, h_/2])*.8+[-w_/2+.004, h_/2]])
            extr(q, d_, m='leather'+c, plane='xz', b=0)
            box(w_-.012, d_-.010, h_-.0052, (.002, 0, .0026), 'paper#efe8d6', b=0)
            for k_ in range(3):
                box(w_-.0112, d_-.0092, .0004, (.002, 0, .0026+(h_-.0052)*(k_+1)/4), 'paper#cfc6b0', b=0)
        z += h_+.0003


@asset('home', 'dining-table-farmhouse', HOME+' cooking-and-time-management', 'furniture kitchen')
def _():
    ws = [.142, .158, .149, .155, .146, .15]
    y = -.45
    for i, w_ in enumerate(ws):  # scrubbed planks, each its own tone
        c = ('#c79a63', '#bd8f59', '#cda370', '#c29560', '#d0a878', '#ba8c58')[i]
        rbox(1.70, w_-.003, .042, (rand(-.001, .001), y+w_/2, .72+rand(-.0006, .0006)), 'wood'+c, .004, 2, grain='x')
        for _k in range(1 if i % 2 else 2):
            kx = rand(-.75, .75)
            with at(kx, y+w_*rand(.35, .65), .7624, s=(1.5, 1, 1)):
                cyl(.010, .0007, m='wood~.3#6a4526', seg=14, b=0)
                cyl(.0055, .0010, m='wood~.3#45290f', seg=12, b=0)
        for s in sides():
            for q in (.3, .7):
                with at(s*.925, y+w_*q, .762):
                    cyl(.0075, .0009, m='wood~.3#8a6238', seg=12, b=0)
        y += w_
    for s in sides():  # breadboard ends
        rbox(.102, .904, .043, (s*.9025, 0, .7195), 'wood#c29560', .005, 2, grain='y')
    # painted apron with a bead, corner blocks and a drawer
    for s in sides():
        rbox(1.52, .022, .095, (0, s*.355, .625), 'white', .003)
        rbox(1.52, .006, .008, (0, s*.367, .627), 'white', .002)
        rbox(.022, .60, .095, (s*.80, 0, .625), 'white', .003)
        rbox(.006, .60, .008, (s*.812, 0, .627), 'white', .002)
    rbox(.42, .012, .076, (0, -.371, .636), 'white', .005, 3)
    for s in sides():
        lathe([(.010, 0), (.007, .005), (.007, .012), (.0145, .018), (.016, .024), (.012, .029), (0, .03)], (s*.12, -.377, .674), 'wood~.3#8a6238', 18, rot=(90, 0, 0))
    leg = [(.030, 0), (.033, .008), (.033, .022), (.024, .034), (.029, .05), (.024, .062), (.036, .11), (.049, .19), (.052, .25), (.046, .33), (.034, .42), (.027, .465), (.036, .478), (.039, .49), (.036, .502), (.028, .512), (.040, .53), (.046, .545), (.046, .55)]
    for x in sides():
        for y_ in sides():
            with at(x*.80, y_*.355, 0):
                lathe([(0, 0)]+leg+[(0, .55)], m='white', seg=28)
                rbox(.098, .098, .172, (0, 0, .5485), 'white', .006, 2)
                for z in (.655, .69):
                    peg((0, -.0485 if y_ < 0 else .0485, z), .0055, (90, 0, 0) if y_ < 0 else (-90, 0, 0), 'paint#d8d4ca')
                lathe([(.0306, .001), (.0336, .008), (.0336, .012)], m='wood~.3#b98f5c', seg=20)
    # linen runner, a crock with wooden spoons and a bread board
    with at(-.38, .08, .7625):
        lathe([(0, 0), (.055, 0), (.062, .006), (.068, .05), (.068, .11), (.060, .135), (.064, .142), (.066, .15), (.060, .152), (.055, .143), (.055, .135), (.060, .108), (.060, .02), (0, .012)], m='ceramic#cdbb98', seg=36)
        lathe([(.0683, .058), (.0690, .062), (.0690, .072), (.0683, .076)], m='ceramic#35506a', seg=36)
        for i, (a, l) in enumerate(((20, .27), (110, .29), (205, .26), (290, .3))):
            with at(0, 0, .015, (0, 0, a)):
                with at(.012, 0, 0, (0, 11, 0)):
                    turned(l, [(0, .0045), (.5, .006), (.78, .005), (1, .004)], m=pick('oak', 'birch', 'walnut'), seg=9, sm=2)
                    ball(.024, (0, 0, l+.02), pick('oak', 'birch'), s=(.28, .85, 1.35), seg=16, rows=10)
    with at(.22, -.10, .7625, (0, 0, 12)):
        q = np.vstack([rrect(.34, .20, .03, 5)])
        with at(0, 0, 0):
            rextr(q, .018, .005, plane='xy', m='walnut', grain='x')
            rextr(np.array(rrect(.12, .045, .02, 5))+[.21, 0], .018, .005, plane='xy', m='walnut', grain='x')
            torus(.009, .0015, (.25, 0, .018), 'leather', seg=14, seg2=5)
        with at(-.03, 0, .018):  # crusty loaf, scored
            p_ = ball(1, (0, 0, .034), 'food#ffffff', s=(.118, .058, .044), seg=48, rows=24)
            V = p_.V
            o = V.mean(0)
            u = (V-o) @ S.stack[-1][:3, :3]
            cut = sum(np.exp(-(((u[:, 0]-k-.35*u[:, 1])/.009)**2)) for k in (-.066, -.022, .022, .066))*np.clip(u[:, 2]/.03, 0, 1)
            V[:] = o+(V-o)*(1+.02*waves(u/.05, 4, 4))[:, None]
            V[:, 2] -= .0055*cut
            p_.tint = np.clip(mix(mix(np.repeat(lin('#b87432')[None], len(V), 0), '#8a4f1e', np.clip(.5+.5*waves(u/.05, 5, 9), 0, 1)*.5), '#ecd3a0', np.clip(cut, 0, 1)*.85)*1.25, 0, 1)


@asset('home', 'writing-desk-antique', HOME+' cinematic-choice-adventure', 'furniture office study')
def _():
    w, d = 'mahogany', 'wood#64301f'
    # moulded top with gilt-tooled leather
    with at(0, 0, .735):
        for sx, sy, z, h, r in ((1.27, .62, 0, .010, .003), (1.30, .65, .009, .022, .0095), (1.28, .63, .030, .005, .002)):
            rbox(sx, sy, h, (0, 0, z), w, r, 3, grain='x')
        rbox(1.12, .49, .002, (0, 0, .0342), 'leather#2f4f3c', .0008)
        for o, t in ((.018, .0022), (.028, .0010)):
            q = np.array(rrect(1.12-2*o, .49-2*o, .012, 4))
            tube(np.c_[q, np.full(len(q), .0361)], t, 'gold', 5, 0, True, flat=.35)
        for x in sides():
            for y in sides():
                for a in (0, 90):
                    scroll_ = np.linspace(0, 1, 14)
                    r = .024*(1-scroll_*.8)
                    th = math.radians(a)+scroll_*5
                    tube(np.c_[x*(.505-r*np.cos(th)), y*(.19-r*np.sin(th)), np.full(14, .0363)], .0009, 'gold', 5, 0, flat=.4)
    for s in sides():
        with at(s*.435, 0, 0):
            rbox(.39, .60, .05, (0, 0, .0), w, .004)
            rbox(.375, .585, .014, (0, 0, .049), w, .006, 3)
            rbox(.355, .565, .675, (0, 0, .062), d, .003)
            rbox(.372, .58, .012, (0, 0, .7235), w, .005, 3)
            for x in sides():  # reeded corner stiles
                for k in range(3):
                    tube([(x*(.166+.0065*(k-1)), -.2845, .085), (x*(.166+.0065*(k-1)), -.2845, .70)], .0035, w, 6, 0)
            for i in range(3):
                z = .088+i*.21
                rbox(.302, .016, .196, (0, -.2865, z), w, .0055, 3, grain='x')
                # raised burr panel inside a string inlay
                rbox(.262, .006, .156, (0, -.2965, z+.02), 'wood~.5#8a4a2a', .003, 2, grain='x')
                q = np.array(rrect(.28, .174, .004, 2))
                tube(np.c_[q[:, 0], np.full(len(q), -.2943), q[:, 1]+z+.098], .0011, 'wood#d9bd92', 4, 0, True, flat=.6)
                for x in sides():  # drop handle
                    with at(x*.045, -.2995, z+.105, (90, 0, 0)):
                        lathe([(.012, 0), (.012, .0015), (.0075, .0035), (.004, .006), (.004, .011), (.0055, .0125), (0, .0145)], m='brass', seg=18)
                tube([(-.045, -.309, z+.105), (-.045, -.313, z+.092), (-.03, -.316, z+.077), (0, -.317, z+.072), (.03, -.316, z+.077), (.045, -.313, z+.092), (.045, -.309, z+.105)], [.0022, .0026, .003, .0042, .003, .0026, .0022], 'brass', 8, 4)
                with at(0, -.2995, z+.142, (90, 0, 0)):
                    lathe([(.0075, 0), (.0075, .0014), (.0045, .0018), (0, .0018)], m='brass', seg=16)
                    box(.0018, .0062, .0006, (0, -.0008, .0016), 'black', b=0)
            for x in sides():
                for z0 in (.12, .42):
                    rbox(.008, .44, .26, (x*.1765, 0, z0), w, .0035, 2, grain='y')
            rbox(.30, .008, .56, (0, .2835, .12), w, .0035, 2)
            for x in sides():
                for y in sides():
                    cyl(.012, .004, (x*.165, y*.27, -.004), 'brass', seg=12)
    rbox(.50, .52, .018, (0, .02, .70), d, .002)
    rbox(.505, .018, .095, (0, -.2865, .638), w, .004, grain='x')
    rbox(.44, .006, .062, (0, -.2975, .6545), 'wood~.5#8a4a2a', .003, 2, grain='x')
    for x in sides():
        with at(x*.10, -.3005, .686, (90, 0, 0)):
            lathe([(.010, 0), (.010, .0015), (.005, .004), (.005, .009), (.010, .014), (.0095, .018), (0, .02)], m='brass', seg=18)
    # arched knee brackets
    for x in sides():
        rextr([(0, 0), (0, -.10)]+[(.10-.10*math.cos(t), -.10+.10*math.sin(t)) for t in np.linspace(.12, math.pi/2, 9)], .014, .003, (-x*.2525, -.285, .637), w, 'xz') if x < 0 else rextr([(0, 0), (0, -.10)][::1]+[(-.10+.10*math.cos(t), -.10+.10*math.sin(t)) for t in np.linspace(.12, math.pi/2, 9)], .014, .003, (.2525, -.285, .637), w, 'xz')
    Z = .7722
    with at(-.12, -.06, Z, (0, 0, 6)):  # letter, blotter and seal
        for i in range(3):
            sheet(lambda u, v: (.21*(u-.5), .29*(v-.5), .0009*i+.0012+.010*max(0, u+v-1.65)**1.6*3*(i == 2)), 10, 12, 'paper' if i < 2 else 'paper#f4ecd6', .0007, rot=(0, 0, (i-1)*3.5), soft=60)
        for k in range(11):
            l = .16*(.45 if k == 10 else rand(.86, 1))
            x = np.linspace(-.08, -.08+l, 26)
            tube(np.c_[x, .105-k*.018+.0016*np.sin(x*900+k)*np.cos(x*310+k*2), np.full(26, .0041)], .00055, 'black', 3, 0, flat=.3)
    with at(.33, .15, Z):  # inkstand and quill
        rbox(.19, .10, .014, m='walnut', r=.005, seg=3)
        for x, c in ((-.045, '#14203a'), (.045, '#3a1414')):
            lathe([(0, 0), (.024, 0), (.027, .003), (.027, .024), (.022, .032), (.013, .036), (.013, .043), (.0155, .045), (.0155, .049), (.010, .049), (.010, .036), (0, .034)], (x, .008, .0135), 'gloss'+c, 24)
            lathe([(.0158, .0425), (.017, .044), (.017, .049), (.0145, .051), (.0145, .0485)], (x, .008, .0135), 'brass', 22)
        c_ = spline([(-.045, .008, .050), (-.03, .012, .10), (.0, .02, .17), (.045, .03, .245)], 6)
        tube(c_, [.0016, .0018, .0012, .0006], 'paper#f0e6cc', 7, 0)
        T = np.gradient(c_, axis=0)
        T /= np.linalg.norm(T, axis=1)[:, None]
        for s in sides():  # feather vanes made of overlapping barbs
            V, F, C = [], [], []
            for i in range(44):
                t = .32+.66*i/43
                p0 = np.array([np.interp(t*(len(c_)-1), np.arange(len(c_)), c_[:, k]) for k in range(3)])
                T0 = T[min(len(c_)-1, int(t*(len(c_)-1)))]
                sd = np.cross(T0, [0, 1., .25])
                sd /= np.linalg.norm(sd)
                l = (.018 if s > 0 else .012)*min(1, (t-.28)*9)*min(1, (1.06-t)*5)*rand(.9, 1.04)
                q0, q1 = p0-T0*.0014, p0+T0*.0042
                e = p0+s*sd*l+T0*l*1.0+np.array([0, .0025, 0])*l/.018
                o = len(V)
                V += [q0, q1, e+T0*.0016, e-T0*.0012]
                F += [(o, o+3, o+2), (o, o+2, o+1)]
                C += [lin('#efe6d2')*rand(.86, 1.05)]*4
            emit(np.array(V), F, 'paper#ffffff', tint=np.clip(np.array(C)*1.1, 0, 1), soft=60)
    with at(-.47, .13, Z):  # candlestick
        lathe([(0, 0), (.045, 0), (.047, .004), (.040, .009), (.018, .014), (.010, .024), (.0085, .05), (.014, .058), (.0085, .066), (.011, .11), (.018, .118), (.0185, .124), (.0115, .125), (.0115, .118), (0, .118)], m='brass', seg=28)
        lathe([(0, .10), (.0108, .10), (.0108, .205), (.0095, .212), (.004, .209), (0, .209)], m='wax', seg=18)
        for a, l in ((0.4, .03), (2.2, .045), (4.1, .022)):
            tube([(.0102*math.cos(a), .0102*math.sin(a), .21), (.0112*math.cos(a), .0112*math.sin(a), .20-l*.4), (.0112*math.cos(a), .0112*math.sin(a), .205-l)], [.0022, .0016, .0026], 'wax', 6, 3)
        rod((0, 0, .207), (.001, 0, .218), .0009, 'black', seg=5)
    with at(.36, -.12, Z, (0, 0, -14)):
        z = 0
        for c, a, b, h in (('#5a2a22', .15, .21, .03), ('#2c3f58', .135, .195, .024)):
            for q in (0, h-.003):
                rbox(a, b, .003, (0, 0, z+q), 'leather'+c, .001)
            q = arc(h/2*1.03, 90, 270, 8, -a/2+.004, z+h/2)
            q = np.vstack([q, (q[::-1]-[-a/2+.004, z+h/2])*.8+[-a/2+.004, z+h/2]])
            extr(q, b, m='leather'+c, plane='xz', b=0)
            box(a-.010, b-.008, h-.0062, (.002, 0, z+.0031), 'paper#e6dcc2', b=0)
            for y_ in (-.35, -.18, .18, .35):
                tube(np.c_[arc(h/2*1.07, 95, 265, 7, -a/2+.004, z+h/2)[:, 0], np.full(7, y_*b), arc(h/2*1.07, 95, 265, 7, -a/2+.004, z+h/2)[:, 1]], .0014, 'gold', 5, 0)
            z += h+.0004


@asset('home', 'bean-bag-purple', HOME+' tap-rhythm', 'seat lounge')
def _():
    c, c2 = 'leather~.55#6a3f8c', 'leather#4f2c6b'
    n, m_ = 120, 44
    pr = spline([(0, .0), (.30, .0), (.40, .012), (.468, .07), (.485, .15), (.462, .25), (.40, .35), (.31, .44), (.21, .525), (.12, .60), (.062, .645), (.045, .662), (0, .664)], 8)
    d = np.r_[0, np.cumsum(np.linalg.norm(np.diff(pr, axis=0), axis=1))]
    t = np.linspace(0, 1, m_+1)
    R, Z = np.interp(t, d/d[-1], pr[:, 0]), np.interp(t, d/d[-1], pr[:, 1])

    def shape(a, r, z, tt, seam=0.):
        """Point on the slumped bag: six swollen panels, puckered seams, a seat hollow and sag folds."""
        x, y = r*np.cos(a), r*np.sin(a)
        g = np.abs(np.sin(3*a))
        mid = np.sin(np.clip(tt, 0, 1)*math.pi)
        k = 1+mid*(.035*g**.6-.030)+mid*.0055*np.sin(tt*92+6*g+3*np.sin(3*a))*(1-g)**3*(1-seam)
        k = k+.010*mid*waves(np.stack([x/.5, y/.5, z/.5], -1).reshape(-1, 3), 4, 6).reshape(np.shape(a))
        fold = np.exp(-((z-.115-.02*np.sin(2*a+1))/.022)**2)*np.clip(np.sin(a*2.5+.6), 0, 1)
        k = k-.030*fold*(1-seam*.2)
        x, y = x*k, y*k
        hol = np.exp(-(((x)/.23)**2+((y+.20)/.17)**2))*(z > .12)
        z = z-.13*hol*np.clip((z-.12)/.25, 0, 1)
        y = y+.13*np.clip(z-.25, 0, 1)*1.1
        y = y+.05*hol
        return np.stack([x, y, np.maximum(z, 0)], -1)
    A, T = np.meshgrid(np.arange(n)*TAU/n, t)
    P = shape(A, np.repeat(R[:, None], n, 1), np.repeat(Z[:, None], n, 1), T)
    loft([p+[1e-5*math.cos(i), 0, 0] for i, p in enumerate(P)][1:-1], c, soft=75)
    for i in range(6):  # double-stitched welts along every seam
        a = i*TAU/6
        q = shape(np.full(m_-5, a), R[4:-2], Z[4:-2], t[4:-2], 1.)
        nrm = np.c_[np.cos(a)*np.ones(len(q)), np.sin(a)*np.ones(len(q)), np.zeros(len(q))]
        tube(q+nrm*.001, .0055, c2, 6, 0)
        tg = np.array([-math.sin(a), math.cos(a), 0])
        for s in sides():
            u = shape(np.full(m_-5, a+s*.03), R[4:-2], Z[4:-2], t[4:-2], 1.)
            for j in range(3, m_-8):
                if R[4+j] > .1:
                    aa = u[j]+nrm[j]*.0008
                    bb = u[j]+(u[j+1]-u[j])*.6+nrm[j]*.0008
                    rod(aa, bb, .0011, 'cloth#c9a8e0', seg=4)
    top = shape(np.zeros(1), np.zeros(1), np.array([.664]), np.ones(1), 1.)[0]
    with at(*top, rot=(-6, 0, 0)):
        lathe([(.052, -.010), (.054, .0), (.047, .008), (.018, .012), (0, .0125)], m=c2, seg=30)
        for i in ring(16):
            rod((.043, 0, .0095), (.047, 0, .0075), .0011, 'cloth#c9a8e0', seg=4)
        tube([(-.03, 0, .010), (-.034, 0, .045), (0, 0, .062), (.034, 0, .045), (.03, 0, .010)], .0055, c2, 10, 5, flat=2.2)
    # zip and woven label
    with at(.0, .0, .0):
        q = shape(np.array([math.radians(-78)]), np.array([.478]), np.array([.17]), np.array([.55]))[0]
        with at(*(q+[.004, -.014, 0]), rot=(-4, 0, 12)):
            rbox(.05, .0025, .03, m='cloth#e6ddca', r=.001, c=True)
            text('EV', .013, (0, -.0014, -.0065), 'cloth#4f2c6b', t=.0008)
