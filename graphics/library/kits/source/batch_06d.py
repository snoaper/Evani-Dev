"""Batch 6: bedroom and bathroom."""
from batch_06_parts import *  # noqa: F401,F403

BB = HOME+' colony-sim'
CER = 'gloss#f6f6f2'


def cushion(w, d, h, at_=(0, 0, 0), m='cloth#f4f1ea', rot=(0, 0, 0), puff=1., seed=3, n=16):
    """Soft pillow with pinched corners and creases; at_ is the middle of its base."""
    def f(sgn):
        def g(u, v):
            a, b = 2*u-1, 2*v-1
            e = max(0, 1-abs(a)**3.2)**.5*max(0, 1-abs(b)**3.2)**.5
            k = 1-.07*(1-abs(b)**2)*abs(a)**6-.0
            q = 1-.07*(1-abs(a)**2)*abs(b)**6
            c = .012*w*math.sin(9*a+seed)*math.sin(7*b+2*seed)*e
            return a*w/2*k, b*d/2*q, h/2+sgn*(h/2*e**.8*puff+c+.0006)
        return g
    with at(*at_, rot=rot):
        sheet(f(1), n, n, m, 0)
        sheet(lambda u, v: f(-1)(1-u, v), n, n, m, 0)


def drape(fn, nu, nv, m, t=.008, wrinkle=.006, freq=9., seed=5):
    """Cloth sheet with folds pressed into it."""
    sheet(fn, nu, nv, m, t)
    P = S.parts[-1]
    N = len(P.V)//2
    d = wrinkle*waves(P.local[:N], freq, seed)
    nr = normals(P.local[:N], P.F[(P.F < N).all(1)])
    s = (nr*d[:, None])
    s = np.vstack([s, s])
    M = np.linalg.lstsq(np.c_[P.local, np.ones(len(P.local))], P.V, rcond=None)[0]
    P.local = P.local+s
    P.V = np.c_[P.local, np.ones(len(P.local))] @ M


def tap(at_, m='chrome', h=.2, reach=.13, rot=(0, 0, 0)):
    """Basin mixer: base flange, swan neck, aerator and two cross handles."""
    with at(*at_, rot=rot):
        lathe([(.028, 0), (.028, .006), (.02, .012), (.017, .03), (.014, .04)], m=m, seg=26)
        tube([(0, 0, .03), (0, 0, h*.75), (0, -reach*.3, h), (0, -reach*.8, h*.98), (0, -reach, h*.72)], .0115, m, 12, 6)
        lathe([(0, 0), (.0135, 0), (.0135, .018), (.012, .02)], (0, -reach-.0015, h*.72-.016), m, 20, (4, 0, 0))
        for s in sides():
            with at(s*.095, 0, 0):
                lathe([(.024, 0), (.024, .006), (.015, .012), (.012, .032), (.016, .036), (.016, .044), (0, .048)], m=m, seg=24)
                for a in (20, 110):
                    with at(0, 0, .04, (0, 0, a)):
                        lathe([(0, -.034), (.0065, -.033), (.0075, -.027), (.0045, -.02), (.0045, .02), (.0075, .027), (.0065, .033), (0, .034)], m=m, seg=12, rot=(0, 90, 0))
                cyl(.009, .003, (0, 0, .047), 'ceramic#c84a40' if s < 0 else 'ceramic#3a6ab0', seg=14)


def bottle_(r, h, m, cap='white', at_=(0, 0, 0), label=None, pump=False, neck=.35):
    with at(*at_):
        lathe([(0, 0), (r*.92, 0), (r, r*.12), (r, h*.76), (r*.8, h*.86), (r*neck, h*.9), (r*neck, h)], m=m, seg=22)
        if label:
            lathe([(r*1.004, h*.2), (r*1.015, h*.21), (r*1.015, h*.6), (r*1.004, h*.61)], m=label, seg=22)
        if pump:
            lathe([(r*.42, 0), (r*.42, h*.07), (r*.14, h*.08), (r*.14, h*.18), (0, h*.18)], (0, 0, h*.98), cap, 16)
            tube([(0, r*.2, h*1.17), (0, -r*.5, h*1.18), (0, -r*.95, h*1.13)], [r*.2, r*.17, r*.1], cap, 8, 3)
        else:
            lathe([(r*.42, 0), (r*.44, .002), (r*.42, h*.14), (0, h*.145)], (0, 0, h*.97), cap, 18)


def duck(at_, k=1., rot=0):
    with at(*at_, rot=(0, 0, rot), s=k):
        c = '#f4c430'
        sculpt([((0, .01, .03), None, (.04, .052, .032), 0, c), ((0, .05, .042), (0, .068, .06), .02, .007, c), ((0, -.028, .078), None, (.028, .029, .027), 0, c),
                ((0, -.015, .045), (0, -.025, .07), .022, .02, c)]+[((s*.034, .012, .036), (s*.03, .045, .046), .017, .007, c) for s in sides()], .009, 40, 'gloss')
        sculpt([((0, -.05, .074), (0, -.069, .071), .011, .008, '#e8702a'), ((-.009, -.066, .071), (.009, -.066, .071), .006, .006, '#e8702a')], .004, 20, 'gloss')
        for s in sides():
            ball(.0045, (s*.0125, -.0525, .085), 'black', seg=10, rows=7)


def folded(w, d, n, t, at_, m, rot=(0, 0, 0)):
    """Stack of folds of a towel."""
    with at(*at_, rot=rot):
        for i in range(n):
            z = t*(i+.5)
            o = np.vstack([arc(t*.46, -90, 90, 7, w/2-t*.4), arc(t*.46, 90, 270, 7, -w/2+t*.4)])
            extr(o+[0, z], d*(1-.02*(i % 2)), m=m, b=t*.18, soft=60)


@asset('home', 'bathtub-clawfoot', BB, 'bathroom furniture')
def _():
    def f(o):
        def g(u, v):
            c, s = math.cos(u*TAU), math.sin(u*TAU)
            q = v**1.3
            return ((.385-o)*(.7+.3*v**.6)*math.copysign(abs(c)**.85, c), (.83-o)*(.78+.22*v**.6)*math.copysign(abs(s)**.85, s), .17+o*.6+(.47-o*.6)*q+.05*v**4*s*s)
        return g
    # shell: enamel inside, rolled rim, a darker painted outside
    sheet(f(0), 56, 12, 'paint#2f4a58', 0, soft=80)
    sheet(lambda u, v: f(.035)(1-u, v), 56, 12, CER, 0, soft=80)
    ring_ = lambda o, v, k=1.: np.array([f(o)(u, v) for u in np.arange(56)/56])*[k, k, 1]
    for o, z, m in ((0, .172, 'paint#2f4a58'), (.035, .195, CER)):
        extr(ring_(o, 0)[:, :2]*1.002, .008, (0, 0, z-.004), m, 'xy', b=0)
    r = ring_(.012, 1)
    tube(r*[1.045, 1.02, 1]-[0, 0, .006], .033, CER, 12, 0, True, flat=1.)
    tube(ring_(-.001, .93)*[1.004, 1.004, 1], .006, 'gold', 7, 0, True)
    # water with a soft swell and foam
    w = ring_(.037, .74)
    k = len(w)
    V = np.vstack([[w[:, :2].mean(0)]]+[w[:, :2]*q for q in (.35, .7, 1.)])
    z = .475+.004*waves(np.c_[V, V[:, :1]*0], 14, 4)
    F = [(0, 1+i, 1+(i+1) % k) for i in range(k)]
    for q in range(2):
        a = 1+q*k
        for i in range(k):
            j = (i+1) % k
            F += [(a+i, a+k+i, a+k+j), (a+i, a+k+j, a+j)]
    emit(np.c_[V, z], F, 'liquid#8fd0e0', soft=60)
    for i in range(48):
        a = i*2.4
        c = (.02, -.42) if i < 26 else ((-.12, .2) if i < 40 else (.17, .05))
        q = math.sqrt((i % 26)/26)*(.23 if i < 26 else .13)
        x, y = c[0]+q*math.cos(a)*.95, c[1]+q*math.sin(a)*1.1
        s = rand(.018, .042)*(1.25-q*2)
        ball(s, (max(-.27, min(.27, x)), max(-.62, min(.62, y)), .478+s*.35+.05*max(0, .16-q)), 'snow', s=(1, 1, .8), seg=10, rows=7)
    duck((.14, .36, .468), 1.05, 200)
    # cast claw feet: scrolled knee, ball and four toes
    for x in sides():
        for y in sides():
            with at(x*.27, y*.56, 0, (0, 0, math.degrees(math.atan2(y*.8, x))+90)):
                sculpt([((0, .05, .235), (0, -.03, .19), .035, .042), ((0, -.03, .19), (0, -.05, .11), .036, .022), ((0, -.05, .11), (0, -.045, .065), .021, .03)] +
                       [((q*.017, -.055, .062), (q*.027, -.085, .03), .013, .010) for q in (-1.4, -.45, .45, 1.4)], .012, 40, 'gold')
                ball(.034, (0, -.055, .034), 'gold', seg=20, rows=12)
                for q in (-1, 1):
                    t = np.linspace(0, 1.5*TAU, 20)
                    tube(np.c_[q*(.03+.0*t), -.0+.03*(1-t/12)*np.cos(t), .205+.03*(1-t/12)*np.sin(t)], .006, 'gold', 6, 0)
    # floor-standing mixer with hand shower
    for s in sides():
        tube([(s*.075, .93, 0), (s*.075, .93, .66), (s*.06, .925, .72)], .013, 'gold', 12, 3)
        lathe([(.034, 0), (.034, .006), (.02, .014), (.015, .03)], (s*.075, .93, 0), 'gold', 24)
        for z in (.2, .5):
            lathe([(.013, -.012), (.019, -.008), (.019, .008), (.013, .012)], (s*.075, .93, z), 'gold', 20)
    lathe([(0, -.11), (.017, -.1), (.022, -.07), (.017, -.04), (.019, 0), (.017, .04), (.022, .07), (.017, .1), (0, .11)], (0, .925, .735), 'gold', 22, (0, 90, 0))
    tube([(0, .925, .74), (0, .92, .86), (0, .86, .9), (0, .77, .88), (0, .745, .82)], [.016, .015, .015, .015, .017], 'gold', 12, 5)
    for s in sides():
        with at(s*.125, .925, .735, (0, s*90, 0)):
            lathe([(.012, -.02), (.02, 0), (.014, .012), (.014, .03), (.02, .034), (0, .04)], m='gold', seg=20)
            for a in (0, 90):
                with at(0, 0, .026, (0, 0, a+15)):
                    lathe([(0, -.038), (.0085, -.036), (.0055, -.024), (.0055, .024), (.0085, .036), (0, .038)], m='white', seg=12, rot=(0, 90, 0))
    tube([(0, .95, .76), (0, .965, .93), (0, .95, .99)], .009, 'gold', 8)
    tube([(-.05, .945, .985), (0, .935, .97), (.05, .945, .985)], .008, 'gold', 8)
    with at(0, .95, 1.0, (0, 78, 0)):
        lathe([(.0, -.08), (.011, -.078), (.013, -.03), (.011, .03), (.014, .05), (.012, .07), (0, .072)], m='white', seg=18)
        with at(0, 0, .085, (0, 35, 0)):
            lathe([(0, -.012), (.016, -.012), (.03, .012), (.034, .02), (.031, .026), (0, .024)], m='gold', seg=24)
    hose([(-.02, .95, .985), (-.1, 1.0, .86), (-.09, 1.02, .5), (-.02, 1.0, .33), (.05, .99, .5), (.03, .95, .68)], .0075, 'chrome', pitch=1.4, seg=8, sm=7)
    # bath rack with soap and sponge, and a towel over the side
    for y in (-.1, .06):
        tube([(-.42, y, .642), (-.35, y, .655), (.35, y, .655), (.42, y, .642)], .007, 'gold', 8, 3)
    for i in range(7):
        rod((-.17+i*.055, -.1, .652), (-.17+i*.055, .06, .652), .0045, 'gold', seg=7)
    rbox(.075, .05, .026, .012, (-.1, -.02, .658), 'wax#cfe0b0')
    lumpy(lambda: rbox(.1, .065, .04, .016, (.06, -.02, .658), 'food#e8c050', k=5), .003, 60)
    lathe([(0, 0), (.02, 0), (.024, .004), (.024, .045), (.02, .05), (0, .05)], (-.2, .0, .657), 'wax', 18)
    rod((-.2, 0, .705), (-.198, 0, .716), .0012, 'black', seg=5)
    flame(.018, .006, (-.198, 0, .714), 1)

    def towel(u, v):
        x = (v-.5)*2
        q = [(.36, .3), (.37, .52), (.385, .668), (.425, .672), (.455, .6), (.448, .38), (.44, .25)]
        p = spline(q, 4)
        i = u*(len(p)-1)
        a = [np.interp(i, range(len(p)), p[:, j]) for j in (0, 1)]
        return a[0]+.007*math.sin(x*9)*(u > .5), -.38+.14*x*(1+.05*math.cos(6*u)), a[1]+.012*math.sin(x*5+1)*(abs(u-.5) > .3)
    drape(towel, 30, 14, 'cloth#d8848a', .012, .003, 22)


@asset('home', 'toilet-ceramic', BB, 'bathroom wc')
def _():
    w = CER

    def sec(z, a, b, c, p=.9, n=36):
        t = np.arange(n)*TAU/n
        x, y = np.cos(t), np.sin(t)
        return np.c_[np.sign(x)*np.abs(x)**p*a, c+np.sign(y)*np.abs(y)**p*b*np.where(y > 0, .92, 1.05), np.full(n, z)]
    # pedestal, waisted trap and bowl; the rim rolls over into the pan
    loft([sec(*q) for q in ((0, .128, .235, .04, .8), (.02, .13, .238, .04, .8), (.035, .122, .23, .04), (.12, .104, .205, .045), (.2, .115, .205, .02), (.29, .155, .222, -.02), (.355, .187, .25, -.045), (.385, .193, .257, -.05),
                            (.4, .19, .254, -.05), (.405, .178, .242, -.05), (.398, .15, .205, -.05), (.36, .136, .188, -.055), (.29, .108, .15, -.06), (.23, .07, .09, -.04), (.21, .035, .045, -.02))], w, sm=3, soft=80)
    extr(sec(0, .099, .138, -.06)[:, :2], .006, (0, 0, .268), 'liquid#b8dce6', 'xy', b=0)
    for s in sides():
        lathe([(0, 0), (.013, 0), (.013, .006), (.008, .01), (0, .011)], (s*.117, .1, .03), 'white', 16, (0, s*62, 0))
        # trapway relief on the flank
        tube([(s*.07, .16, .3), (s*.08, .05, .26), (s*.076, .06, .17), (s*.08, .15, .11), (s*.09, .19, .05)], [.02, .036, .034, .022, .006], w, 12, 6)
    with at(0, 0, .412):
        o, i_ = sec(0, .196, .262, -.05)[:, :2], sec(0, .118, .172, -.065)[:, :2]
        extr(o, .02, m='gloss#ffffff', plane='xy', b=.008, holes=[i_])
        for x, y in ((-.1, -.2), (.1, -.2), (-.12, .1), (.12, .1)):
            box(.03, .02, .012, (x, y, -.009), 'rubber', b=.003)
    for s in sides():
        lathe([(0, -.024), (.012, -.023), (.012, .023), (0, .024)], (s*.075, .195, .431), 'chrome', 18, (0, 90, 0))
    with node('lid', 0, .195, .433, (-80, 0, 0)):
        o = sec(0, .196, .262, -.262+.0)[:, :2]
        loft([np.c_[inset(o, q), np.full(len(o), z)] for q, z in ((.012, 0), (.002, .004), (0, .01), (.004, .016), (.03, .021), (.08, .0235))], 'gloss#ffffff', soft=70)
    # cistern
    def tank(k, z):
        return np.c_[rrect(.41-2*k, .185-2*k, .045, 6, 0, .315), np.full(24, z)]
    loft([tank(*q) for q in ((.02, .4), (.006, .41), (0, .43), (-.004, .6), (-.008, .755))], w, soft=60)
    loft([tank(*q) for q in ((-.006, .757), (-.02, .762), (-.022, .775), (-.02, .787), (-.006, .797), (.03, .8))], w, soft=60)
    lathe([(.034, 0), (.034, .005), (.029, .008), (.027, .005)], (0, .315, .8), 'chrome', 30)
    for s in sides():
        extr(arc(.025, -86, 86, 12)*[s, s] if s > 0 else arc(.025, 94, 266, 12), .009, (s*.0008, .315, .8), 'chrome', 'xy', b=.002)
    lathe([(.0, 0), (.055, 0), (.05, .02), (.045, .06), (0, .06)], (0, .26, .36), w, 24)
    # water supply, paper and brush
    hose([(-.17, .33, .42), (-.19, .36, .33), (-.21, .37, .2), (-.24, .4, .15)], .007, 'chrome', pitch=1.3, seg=8)
    lathe([(.022, 0), (.022, .004), (.012, .007), (.012, .04), (0, .04)], (-.24, .43, .15), 'chrome', 20, (90, 0, 0))
    lathe([(0, 0), (.013, 0), (.013, .014), (0, .016)], (-.24, .4, .16), 'chrome', 12, flute=(6, .08))
    with at(.34, .12, 0):
        lathe([(.0, 0), (.07, 0), (.072, .006), (.06, .012), (.012, .016), (.01, .5), (0, .505)], m='chrome', seg=26)
        for z in (.02, .122, .224):
            lathe([(.02, 0), (.054, .002), (.055, .008), (.055, .092), (.054, .098), (.02, .1), (.02, 0)], (0, 0, z), 'paper#f6f4ee', 30)
    with at(-.34, .2, 0):
        lathe([(0, 0), (.045, 0), (.048, .005), (.042, .06), (.044, .13), (.038, .132), (.036, .02), (0, .018)], m=w, seg=26)
        lathe([(.008, .06), (.007, .3), (.011, .34), (.008, .38), (0, .385)], m='chrome', seg=14)
        lathe([(.03, .1), (.036, .13), (.014, .15)], m='white', seg=18, flute=(12, .1))


@asset('home', 'shower-cabin-glass', BB, 'bathroom', after=mirror)
def _():
    G, c = 'glass', 'chrome'
    # tray with raised lip, textured floor and slotted drain
    extr(rrect(.96, .96, .03, 5), .1, m=CER, plane='xy', b=.012)
    extr(rrect(.96, .96, .03, 5), .03, (0, 0, .098), CER, 'xy', b=.008, holes=[rrect(.86, .86, .05, 5)])
    stamp(lambda: lathe([(.011, 0), (.009, .0025), (0, .003)], m='gloss#e4e8e8', seg=8), [((-.36+i*.06, -.36+j*.06, .1), (0, 0, 1)) for i in range(13) for j in range(13) if math.hypot(-.36+i*.06, -.36+j*.06) > .1])
    lathe([(.062, 0), (.062, .005), (.054, .007), (.05, .003), (0, .003)], (0, 0, .1), c, 28)
    for a in range(12):
        with at(0, 0, .103, (0, 0, a*30)):
            box(.026, .005, .0015, (.031, 0, 0), 'black', b=0)
    # tiled walls: marble slabs with fine joints, trim on the open edges
    for wall in (0, 1):
        with at(0, 0, 0, (0, 0, 90*wall)):
            box(.944, .026, 2.095, (0, .463, .1), 'white', b=0)
            for i in range(3):
                for j in range(5):
                    box(.311, .014, .413, ((i-1)*.314, .444, .102+j*.418), 'marble', b=.0025)
            box(.012, .05, 2.1, (.474 if wall == 0 else -.474, .455, .1), c, b=.002)
    box(.98, .06, .02, (0, .46, 2.2), c, b=.004)
    box(.06, .98, .02, (-.46, 0, 2.2), c, b=.004)
    # recessed shelf with bottles
    with at(-.18, .432, 1.15):
        box(.34, .1, .012, (0, -.045, 0), 'glass#9fc8c4', b=.002)
        for s in sides():
            box(.014, .1, .02, (s*.15, -.045, -.02), c, b=.003)
        tube([(-.165, .0, .035), (-.165, -.09, .035), (.165, -.09, .035), (.165, 0, .035)], .004, c, 8, 0)
        bottle_(.026, .17, 'gloss#e86aa0', 'white', (-.11, -.05, .013), 'white')
        bottle_(.028, .15, 'gloss#4aa8d0', 'white', (-.035, -.045, .013), 'paint#f2f0e4', pump=True)
        bottle_(.022, .13, 'gem#e8b040', 'black', (.04, -.05, .013))
        rbox(.07, .045, .02, .009, (.115, -.05, .013), 'wax#d8e4c0')
    # riser rail, rain head, hand shower and thermostatic bar
    with at(.12, .43, 0):
        tube([(0, -.02, 1.0), (0, -.02, 2.08), (0, -.06, 2.14), (0, -.16, 2.15), (0, -.26, 2.14), (0, -.28, 2.1)], .011, c, 12, 5)
        for z in (1.15, 1.95):
            lathe([(.022, 0), (.022, .004), (.01, .008), (.01, .025)], (0, .008, z), c, 20, (90, 0, 0))
        with at(0, -.28, 2.055):
            lathe([(0, .0), (.112, 0), (.116, .004), (.114, .01), (.04, .02), (.02, .034), (.016, .05), (0, .05)], m=c, seg=36)
            stamp(lambda: lathe([(.0032, 0), (.0022, .004), (0, .004)], m='rubber', seg=6), [((r*math.cos(a), r*math.sin(a), 0), (0, 0, -1)) for r, n in ((.03, 8), (.06, 15), (.09, 22)) for a in np.arange(n)*TAU/n])
        with at(0, -.02, 1.0):
            lathe([(0, -.13), (.022, -.128), (.026, -.12), (.026, -.085), (.021, -.08), (.021, .08), (.026, .085), (.026, .12), (.022, .128), (0, .13)], m=c, seg=26, rot=(0, 90, 0))
            for s in sides():
                stamp(lambda: box(.03, .003, .004, (0, 0, .025), 'rubber', b=.0008), [((s*.103, 0, 0), (0, math.cos(a), math.sin(a))) for a in np.arange(10)*TAU/10])
                lathe([(.02, 0), (.02, .006), (.012, .012), (.012, .025)], (s*.05, .028, 0), c, 18, (90, 0, 0))
        with at(0, -.045, 1.52, (28, 0, 0)):
            lathe([(0, -.13), (.009, -.128), (.012, -.05), (.013, .02), (.011, .05), (0, .055)], m=c, seg=18)
            lathe([(0, 0), (.046, 0), (.05, .005), (.047, .014), (.02, .024), (0, .026)], (0, -.018, .078), c, 28, (100, 0, 0))
        box(.03, .045, .035, (0, -.03, 1.49), c, b=.007)
        hose([(-.03, -.03, .975), (-.09, -.04, .7), (-.03, -.06, .52), (.07, -.06, .75), (.03, -.07, 1.2), (0, -.05, 1.395)], .0075, c, pitch=1.5, seg=8)
    # frame, fixed screen and hinged door with handle and seals
    for x, y in ((.462, -.462), (-.462, -.462), (.462, .462)):
        extr(rrect(.044, .044, .008, 3, x, y), 2.09, (0, 0, .125), c, 'xy', b=.003)
        lathe([(.012, 0), (.01, .006), (0, .008)], (x, y, 2.215), c, 14)
    for z in (.127, 2.18):
        box(.885, .036, .034, (0, -.462, z), c, b=.005)
        box(.036, .885, .034, (.462, 0, z), c, b=.005)
    box(.885, .009, 2.02, (0, -.462, .16), G, b=0)
    for s in sides():
        box(.01, .014, 2.02, (s*.436, -.462, .16), 'rubber', b=.002)
    with node('door', .462, .43, .165):
        box(.009, .86, 2.0, (0, -.435, 0), G, b=0)
        for z in (.2, 1.72):
            box(.028, .07, .09, (0, -.035, z), c, b=.006)
            screws([(.0145, -.05, z+.02), (.0145, -.05, z+.07)], .006, (1, 0, 0))
        box(.012, .008, 2.0, (0, -.866, 0), 'rubber', b=.002)
        for s in sides():
            tube([(s*.004, -.8, .85), (s*.04, -.8, .87), (s*.045, -.8, 1.0), (s*.04, -.8, 1.13), (s*.004, -.8, 1.15)], .0085, c, 10, 4)
    # towel on the top rail and a bath mat
    drape(lambda u, v: (.05+.32*(v-.5), -.462+.03*math.cos(min(math.pi, max(0, (u-.42)/.16*math.pi)))*-1, 2.222-(abs(u-.5) > .08)*(abs(u-.5)-.08)*1.2+.006*math.sin(9*v)), 30, 10, 'cloth#7ab0a8', .012, .003, 20)


@asset('home', 'washbasin-mirror', BB, 'bathroom sink vanity')
def _():
    wd, c = 'wood~.32#a87a48', 'brass'
    box(.64, .4, .09, (0, .01, 0), 'black', b=.004)
    for s in sides():
        box(.02, .45, .68, (s*.35, 0, .08), 'wood~.32#9c6d3e', b=.003)
    box(.68, .43, .02, (0, .005, .08), 'wood~.32#9c6d3e', b=.002)
    box(.68, .02, .66, (0, .215, .1), 'wood~.32#9c6d3e', b=0)
    box(.68, .4, .02, (0, 0, .73), 'wood~.32#9c6d3e', b=0)
    # two framed doors below a drawer, all with reveals and brass pulls
    for s in sides():
        for k, (z, h) in enumerate(((.1, .43), (.545, .19))):
            with at(s*.17, -.222, z):
                f = .045
                for q in sides():
                    box(f, .02, h, (q*(.33/2-f/2), 0, 0), wd, b=.003, grain='z')
                    box(.33-2*f, .02, f, (0, 0, 0 if q < 0 else h-f), wd, b=.003, grain='x')
                box(.33-2*f+.004, .01, h-2*f+.004, (0, .003, f-.002), 'wood~.32#9c6d3e', b=.001, grain='z')
                for q in sides():
                    box(.004, .006, h-2*f, (q*(.33/2-f-.002), -.005, f), 'wood~.32#9c6d3e', b=.001)
                if k:
                    tube([(-.05, -.008, h/2), (-.045, -.03, h/2), (.045, -.03, h/2), (.05, -.008, h/2)], .0055, c, 9, 4)
                else:
                    lathe([(.012, 0), (.012, .003), (.006, .006), (.006, .014), (.013, .02), (.012, .026), (0, .029)], (-s*.128, -.01, h*.8), c, 20, (90, 0, 0))
    extr(rrect(.78, .5, .008, 3), .032, (0, 0, .752), 'marble', 'xy', b=.005, holes=[circ(.028, 20, 0, -.02)])
    box(.78, .015, .08, (0, .242, .782), 'marble', b=.003)
    # vessel basin
    lathe([(0, .003), (.05, 0), (.08, .004), (.13, .03), (.172, .072), (.19, .118), (.192, .128), (.189, .133), (.183, .13), (.16, .082), (.12, .042), (.06, .02), (.024, .016), (0, .015)], (0, -.02, .784), CER, 56, soft=70)
    lathe([(.024, 0), (.022, .003), (.017, .002), (.014, .0035), (0, .004)], (0, -.02, .8), c, 24)
    tap((0, .185, .784), c, .24, .14)
    # round mirror: stepped frame, bevelled glass, shelf light above
    with at(0, .21, 1.6):
        lathe([(.285, -.012), (.318, -.012), (.326, -.004), (.326, .006), (.316, .016), (.302, .018), (.296, .012), (.288, .01)], m=c, seg=72, rot=(90, 0, 0))
        lathe([(.291, .004), (.27, .009), (0, .009)], m='chrome', seg=64, rot=(90, 0, 0), soft=8)
        rivets([(.31*math.cos(a), -.0175, .31*math.sin(a)) for a in np.arange(36)*TAU/36], .0045, (0, -1, 0), c)
        lathe([(.05, 0), (.05, .008), (.03, .014), (0, .015)], (0, .012, .4), c, 26, (90, 0, 0))
        tube([(0, 0, .4), (0, -.09, .42)], .008, c, 10, 0)
        lathe([(0, -.13), (.012, -.128), (.016, -.115), (.016, .115), (.012, .128), (0, .13)], (0, -.095, .42), c, 20, (0, 90, 0))
        for s in sides():
            lathe([(.018, 0), (.022, .01), (.036, .03), (.045, .065), (.043, .095), (.034, .11), (0, .118)], (s*.1, -.095, .415), 'glow#fff2d0*1.0', 26, (180, 0, 0))
            lathe([(.02, -.012), (.024, .004), (.019, .012)], (s*.1, -.095, .418), c, 22, (180, 0, 0))
    # toothbrush cup, soap pump, folded towel, plant
    cup(.031, .095, .004, (.275, .06, .784), 'ceramic#7aa8a8', .034)
    for i, col in enumerate(('#e84a4a', '#4a8ae8')):
        with at(.268+i*.014, .06, .79, (6-8*i, -14+30*i, 0)):
            tube([(0, 0, 0), (0, 0, .1), (.002, 0, .15), (0, 0, .185)], [.0045, .0045, .003, .0045], 'gloss'+col, 8, 3)
            box(.009, .006, .026, (0, -.001, .162), 'gloss'+col, b=.002)
            for q in range(5):
                box(.008, .01, .0035, (0, -.008, .164+q*.005), 'white', b=.0005)
    bottle_(.03, .13, 'gem#d8a060', c, (-.27, .07, .784), 'paper', pump=True)
    folded(.15, .12, 3, .022, (-.28, -.1, .784), 'cloth#d8c8b0', (0, 0, 8))
    with at(.29, -.1, .784):
        lathe([(0, 0), (.028, 0), (.036, .05), (.034, .05), (.03, .042), (0, .042)], m='ceramic#e8e0d0', seg=22)
        for i in range(11):
            leaf(.075+.01*(i % 3), .018, (0, 0, .04), 'leaf#5f9a5a', (0, -55+14*(i % 4), i*137), droop=.5, t=.001)


@asset('home', 'wardrobe-antique', BB+' survival-horror', 'bedroom furniture closet')
def _():
    m, p = 'wood~.32#7a3b26', 'wood~.32#8a4630'
    # moulded plinth, carcass and stepped cornice
    for z, h, k, b in ((.1, .1, .0, .008), (.2, .03, .03, .012), (.23, .02, .015, .008)):
        box(1.3+k, .58+k, h, (0, 0, z), m, b=b)
    for s in sides():
        box(.05, .54, 1.68, (s*.605, 0, .24), m, b=.004)
        for y0, z, h in ((0, .32, .62), (0, 1.02, .82)):
            extr(rrect(.4, h, .01, 2, y0, z+h/2), .012, (s*.632, 0, 0), m, 'yz', b=.005)
            extr(rrect(.34, h-.06, .01, 2, y0, z+h/2), .02, (s*.632, 0, 0), p, 'yz', b=.008)
    box(1.2, .02, 1.66, (0, .26, .25), m, b=0)
    box(1.2, .52, .03, (0, 0, .25), m, b=0)
    for z, h, k, b in ((1.91, .03, .01, .008), (1.935, .035, .05, .014), (1.968, .035, .09, .015), (2.0, .02, .12, .006)):
        box(1.3+k, .58+k, h, (0, 0, z), m, b=b)
    stamp(lambda: box(.026, .02, .022, (0, 0, 0), m, b=.003), [((-.63+i*.045, -.31, 1.945), (0, 0, 1)) for i in range(29)])
    # carved pediment with scrolls and a finial
    o = spline([(-.62, 0), (-.6, .05), (-.42, .07), (-.27, .15), (-.16, .24), (-.07, .2), (0, .13), (.07, .2), (.16, .24), (.27, .15), (.42, .07), (.6, .05), (.62, 0)], 5)
    extr(o, .04, (0, -.27, 2.01), m, b=.008)
    for s in sides():
        q = spline([(-s*.61, .045), (-s*.42, .075), (-s*.27, .155), (-s*.15, .245)], 6)
        tube([(x, -.295, 2.01+z) for x, z in q], .012, p, 8, 0)
        t = np.linspace(0, 1.7*TAU, 26)
        R = .045*(1-t/13)
        tube(np.c_[s*(.115+R*np.cos(t)), 0*t-.297, 2.205+R*np.sin(t)], .009, p, 7, 0)
        rivets([(s*.115, -.295, 2.205)], .017, (0, -1, 0), 'brass', 10)
        for i in range(5):
            with at(s*(.2+.055*i), -.292, 2.115-.018*i, (0, s*(28+i*9), 0)):
                with at(rot=(90, 0, 0)):
                    leaf(.075-.007*i, .03, (0, 0, 0), p, (0, 0, 90), droop=-.1, t=.005, fold=.5)
    lathe([(.03, 0), (.045, .012), (.02, .03), (.018, .04), (.04, .065), (.042, .09), (.025, .12), (.008, .14), (.012, .15), (0, .165)], (0, -.27, 2.13), m, 24, sm=2)
    # bun feet and turned corner columns
    for x in sides():
        for y in sides():
            lathe([(.03, 0), (.05, .015), (.058, .04), (.05, .07), (.035, .08), (.045, .09), (.045, .105)], (x*.58, y*.23, 0), m, 24)
        lathe([(.03, 0), (.03, .04), (.02, .05), (.026, .07), (.02, .09), (.019, .5)], (x*.615, -.285, .25), m, 18)
        lathe([(.0195, 0), (.0215, .04), (.0215, .84), (.0195, .88)], (x*.615, -.285, .75), m, 24, flute=(8, .09))
        lathe([(.02, 0), (.027, .02), (.02, .035), (.02, .1), (.03, .12), (.03, .16)], (x*.615, -.285, 1.63+.03), m, 18)
        with node('door_l' if x < 0 else 'door_r', x*.585, -.275, .265):
            W, f = .575, .07
            cx = -x*W/2
            for q in sides():
                box(f, .032, 1.64, (cx+q*(W/2-f/2), 0, 0), m, b=.004, grain='z')
            for z, h in ((0, .1), (.66, .09), (1.55, .09)):
                box(W-2*f, .032, h, (cx, 0, z), m, b=.004, grain='x')
            for z, h, top in ((.1, .56, 0), (.75, .8, .08)):
                w = W-2*f
                a = np.linspace(0, math.pi, 13)
                o = np.vstack([[(-w/2, 0), (w/2, 0), (w/2, h-top)], np.c_[w/2*np.cos(a[1:-1]), h-top+top*np.sin(a[1:-1])], [(-w/2, h-top)]]) if top else np.array([(-w/2, 0), (w/2, 0), (w/2, h), (-w/2, h)])
                extr(o, .012, (cx, .004, z), p, b=0)
                if top:
                    extr(np.vstack([[(w/2, h), (w/2, h-top)], np.c_[w/2*np.cos(a), h-top+top*np.sin(a)], [(-w/2, h)]]), .03, (cx, 0, z), m, b=.003)
                extr(inset(o, .035), .024, (cx, -.002, z), p, b=.009)
                extr(inset(o, .002), .02, (cx, -.008, z), m, b=.005, holes=[inset(o, .016)])
                with at(cx, -.0155, z+h*.5):
                    for q in ring(4, 0, 45, 'y'):
                        with at(rot=(90, 0, 0)):
                            leaf(.075, .035, (.008, 0, 0), m, (0, 0, 0), droop=0, fold=.35, t=.004)
                    rivets([(0, -.003, 0)], .013, (0, -1, 0), m, 12)
            # escutcheon with key, drop handle, hinges
            with at(cx-x*(W/2-f/2), -.017, .74):
                extr(spline([(0, -.055), (.014, -.03), (.01, 0), (.018, .025), (0, .05), (-.018, .025), (-.01, 0), (-.014, -.03)], 4, True), .005, m='brass', b=.0015)
                extr(circ(.004, 10)+[0, .012], .006, m='black', b=0)
                if x < 0:
                    rod((0, 0, .012), (0, -.03, .012), .003, 'brass', seg=8)
                    torus(.01, .0025, (0, -.038, .012), 'brass', axis='x', seg=18, seg2=6)
                tube([(-.016, -.006, -.018), (-.02, -.014, -.04), (0, -.017, -.055), (.02, -.014, -.04), (.016, -.006, -.018)], .0035, 'brass', 8, 4)
            for z in (.2, 1.35):
                lathe([(0, -.045), (.004, -.043), (.0075, -.035), (.0075, .035), (.004, .043), (0, .045)], (x*.003, -.018, z), 'brass', 14)


@asset('home', 'bunk-bed-kids', BB, 'bedroom furniture children')
def _():
    m = 'wood~.32#c79a63'
    for x in sides():
        for y in sides():
            extr(rrect(.08, .08, .014, 4, x*.48, y*.98), 1.72, m=m, plane='xy', b=.008, grain='z')
            lathe([(.025, 0), (.018, .01), (.03, .03), (.024, .05), (0, .056)], (x*.48, y*.98, 1.72), m, 20)
        for z in (.26, 1.1):
            box(.03, 1.88, .16, (x*.48, 0, z), m, b=.007, grain='y')
            bolts([(x*.497, s*.98, z+q) for s in sides() for q in (.04, .11)], .011, (x, 0, 0))
    for s in sides():
        for z, h in ((.5, .08), (.64, .08), (1.34, .08), (1.48, .08), (1.6, .07)):
            box(.88, .026, h, (0, s*.98, z), m, b=.007, grain='x')
        for z in (.26, 1.1):
            box(.88, .03, .16, (0, s*.98, z), m, b=.007, grain='x')
    # slats, mattress with piping and buttons, sheet, quilt, pillow
    for k, (z, c, c2) in enumerate(((.33, '#3f7fc0', '#e8c04a'), (1.17, '#e0703a', '#f0e4c8'))):
        for i in range(10):
            box(.9, .09, .018, (0, -.84+i*.187, z), m, b=.003, grain='x')
        rbox(.89, 1.87, .15, .045, (0, 0, z+.018), 'cloth#f2efe6', k=5)
        for q in (.045, .14):
            o = rrect(.885, 1.865, .05, 5)
            tube(np.c_[o, np.full(len(o), z+q)], .005, 'cloth'+c, 6, 0, True)
        zt = z+.168

        def quilt(u, v):
            """Hangs over both sides; the squares puff up between their seams."""
            a, b = 2*u-1, v
            y = -.9+1.32*b
            over = max(0, abs(a)-.78)/.22
            x = math.copysign(min(abs(a)/.78, 1)*.442+.014*math.sin(min(1, over*2.5)*math.pi/2), a)
            zz = zt+.018-over*.17-.03*max(0, over-.1)
            pf = (abs(math.sin(u*math.pi*8))*abs(math.sin(v*math.pi*8)))**.45*.017
            if over > .3:
                return x+math.copysign(pf*.7+.012*math.sin(v*19), a), y, zz
            return x, y, zz+pf
        n0 = len(S.parts)
        sheet(quilt, 32, 32, 'cloth', .008, soft=70)
        P = S.parts[n0]
        V = P.local
        uu = np.tile(np.tile(np.linspace(0, 1, 33), 33), 2)[:len(V)]
        vv = np.tile(np.repeat(np.linspace(0, 1, 33), 33), 2)[:len(V)]
        ch = (np.floor(np.clip(uu, 0, .999)*8)+np.floor(np.clip(vv, 0, .999)*8)) % 2
        P.tint = np.where(ch[:, None] > 0, lin(c), lin(c2))
        P.mat = 'cloth#ffffff'
        with at(0, .43, zt+.012):
            drape(lambda u, v: ((u-.5)*.95*(1+0*v), -.02+.15*v, .03*math.sin(math.pi*v)+.004-(abs(2*u-1) > .94)*.02), 24, 6, 'cloth#f6f3ea', .012, .004, 14)
        cushion(.58, .36, .15, (.02, .72, zt-.012), 'cloth#f6f3ea', (-6, 0, 4), seed=k+2, n=14)
    # guard rail on the ladder side and ladder with grips
    for x, y0, y1 in ((1, -.32, .94), (-1, -.94, .94)):
        for z in (1.4, 1.52):
            box(.024, y1-y0, .07, (x*.505, (y0+y1)/2, z), m, b=.007, grain='y')
        for y in np.linspace(y0+.05, y1-.05, 3 if x > 0 else 4):
            box(.024, .06, .4, (x*.482, y, 1.2), m, b=.006, grain='z')
            screws([(x*.518, y, z+.035) for z in (1.4, 1.52)], .007, (x, 0, 0))
    for s in sides():
        beam((.56, -.63+s*.18, 0), (.528, -.63+s*.18, 1.68), .034, .06, m, (1, 0, 0))
        rbox(.05, .075, .015, .006, (.56, -.63+s*.18, 0), 'rubber')
    for i in range(5):
        z = .22+i*.27
        box(.075, .33, .024, (.556-.019*z, -.63, z), m, b=.007, grain='y')
        for q in (-.02, 0, .02):
            box(.006, .28, .004, (.556-.019*z+q, -.63, z+.023), 'rubber', b=.001)
    # teddy on the lower bunk
    with at(-.2, .42, .545, (12, 0, 24)):
        c, c2 = '#a8743f', '#e0bd88'
        sculpt([((0, 0, .07), None, (.062, .055, .072), 0, c), ((0, -.018, .07), None, (.045, .045, .052), 0, c2), ((0, -.008, .175), None, (.055, .05, .05), 0, c), ((0, -.05, .163), None, (.025, .02, .02), 0, c2)] +
               [q for s in sides() for q in (((s*.043, .004, .215), None, (.02, .011, .02), 0, c), ((s*.052, -.01, .11), (s*.09, -.045, .075), .021, .024, c), ((s*.035, -.03, .025), (s*.055, -.1, .022), .027, .028, c), ((s*.056, -.122, .025), None, (.018, .008, .02), 0, c2))],
               .009, 64, 'fur', lambda V, N: .0016*waves(V, 90, 3))
        for s in sides():
            ball(.0065, (s*.02, -.056, .187), 'black', seg=10, rows=7)
        ball(.008, (0, -.07, .171), 'black', s=(1.3, .7, .9), seg=10, rows=7)


@asset('home', 'dressing-table-mirror', BB+' visual-novel', 'bedroom furniture vanity')
def _():
    w, g = 'paint#f2eee4', 'gold'
    o = spline([(-.56, .22), (.56, .22), (.57, 0), (.55, -.17), (.42, -.225), (.2, -.2), (0, -.235), (-.2, -.2), (-.42, -.225), (-.55, -.17), (-.57, 0)], 6, True)
    extr(o, .026, (0, 0, .735), w, 'xy', b=.009)
    extr(inset(o, .02), .018, (0, 0, .72), w, 'xy', b=.006)
    tube(np.c_[inset(o, .004), np.full(len(o), .748)], .0035, g, 6, 0, True)
    box(1.02, .38, .13, (0, .01, .592), w, b=.004)
    for i in range(3):
        with at((i-1)*.338, -.183, .602):
            box(.318, .016, .108, m=w, b=.004)
            extr(rrect(.28, .072, .012, 4, 0, .054), .012, (0, -.006, 0), w, b=.004)
            extr(rrect(.282, .074, .012, 4, 0, .054), .0135, (0, -.006, 0), g, b=.0015, holes=[rrect(.272, .064, .01, 4, 0, .054)])
            lathe([(.013, 0), (.012, .003), (.005, .006), (.005, .012), (.0115, .018), (.01, .024), (0, .026)], (0, -.012, .054), g, 22, (90, 0, 0))
    # cabriole legs with gilt knees
    for x in sides():
        for y in sides():
            with at(x*.49, y*.155+.01, 0):
                d = np.array([x, y*.8])/1.28
                tube([(0, 0, .62), (d[0]*.022, d[1]*.022, .54), (d[0]*.012, d[1]*.012, .36), (-d[0]*.004, -d[1]*.004, .16), (d[0]*.004, d[1]*.004, .06), (d[0]*.026, d[1]*.026, .014)], [.031, .033, .022, .014, .013, .021], w, 12, 6)
                lathe([(.016, 0), (.018, .006), (.012, .012)], (d[0]*.026, d[1]*.026, 0), g, 18)
                with at(d[0]*.05, d[1]*.05, .555, (0, 0, math.degrees(math.atan2(d[1], d[0])))):
                    for a in (-32, 0, 32):
                        with at(rot=(a, 0, 0)):
                            leaf(.05, .02, (0, 0, .015), g, (0, 80, 0), droop=.25, t=.003)
    # triple mirror: hinged wings, arched frames, carved crest
    for k, (x, a, W, H) in enumerate(((0, 0, .5, .74), (-.392, 27, .27, .62), (.392, -27, .27, .62))):
        with at(x, .175-.055*(k > 0), .775, (0, 0, a)):
            t = np.linspace(0, math.pi, 18)
            ot = np.vstack([[(-W/2, 0), (W/2, 0)], np.c_[W/2*np.cos(t), H-W*.28+W*.28*np.sin(t)]])
            extr(ot, .026, m=g, b=.007, holes=[inset(ot, .024)], soft=40)
            extr(inset(ot, .0065), .034, m=g, b=.003, holes=[inset(ot, .017)], soft=40)
            extr(inset(ot, .022), .01, (0, .004, 0), 'chrome', b=0)
            bead = inset(ot, .012)[2:]
            rivets([(p[0], -.0165, p[1]) for p in spline(bead, 2)], .0036, (0, -1, 0), g)
            with at(0, -.012, H-.004):
                for b in (-62, -31, 0, 31, 62):
                    with at(rot=(0, b, 0)):
                        with at(rot=(90, 0, 0)):
                            leaf(.062-.0004*abs(b), .026, (0, 0, 0), g, (0, 0, 90), droop=-.15, fold=.4, t=.004)
                ball(.0115, (0, -.008, .006), g, seg=16, rows=10)
            for s in sides():
                if k == 0:
                    for z in (.1, .42):
                        lathe([(0, -.02), (.005, -.018), (.005, .018), (0, .02)], (s*(W/2+.004), -.006, z), g, 12)
    # stool with buttoned seat
    with at(0, -.5, 0):
        lathe([(.0, .37), (.165, .37), (.172, .378), (.172, .4), (.165, .405)], m=w, seg=36)
        n0 = len(S.parts)
        ball(.17, (0, 0, .405), 'cloth#d88aa0', s=(1, 1, .42), seg=40, rows=24, lo=-5)
        P = [(0, 0)]+[(.09*math.cos(a), .09*math.sin(a)) for a in np.arange(6)*TAU/6]
        rework(S.parts[n0], lambda V, N: -sum(.022*np.exp(-((V[:, 0]-x)**2+(V[:, 1]-y)**2)/.00035)*(V[:, 2] > .02) for x, y in P))
        for x, y in P:
            ball(.008, (x, y, .405+.0714*math.sqrt(1-(x*x+y*y)/.0289)-.017), 'cloth#c06a84', s=(1, 1, .6), seg=10, rows=7)
        for i in range(40):
            a = i*TAU/40
            rivets([(.1705*math.cos(a), .1705*math.sin(a), .399)], .0045, (math.cos(a), math.sin(a), 0), g)
        for i in ring(4, 0, 45):
            tube([(.12, 0, .38), (.145, 0, .32), (.115, 0, .17), (.115, 0, .06), (.14, 0, .012)], [.021, .023, .014, .011, .017], w, 10, 5)
        for a in (45, 135):
            with at(rot=(0, 0, a)):
                tube([(-.12, 0, .16), (0, 0, .125), (.12, 0, .16)], .008, w, 8)
    # brush, scent bottles, powder, lipstick, pearls
    with at(-.4, -.05, .761):
        lathe([(0, 0), (.02, 0), (.027, .012), (.029, .03), (.018, .044), (.007, .048), (.007, .056)], m='gem#e8a0c0', seg=8, soft=8)
        lathe([(.01, 0), (.01, .012), (.004, .016), (.011, .026), (.012, .036), (0, .044)], (0, 0, .055), g, 18)
        tube([(.006, 0, .075), (.03, -.002, .078), (.045, -.004, .07)], .0025, g, 7)
        blob(.014, (.056, -.005, .062), 'cloth#c86a8a', n=.06, sub=2)
    with at(-.3, .0, .761):
        rbox(.034, .022, .05, .005, m='gem#8ac0e0')
        lathe([(.007, 0), (.007, .008), (.011, .01), (.011, .022), (0, .024)], (0, 0, .05), g, 16)
    with at(-.24, -.11, .761):
        lathe([(0, 0), (.033, 0), (.035, .004), (.035, .024), (.031, .027)], m=w, seg=28)
        lathe([(.036, 0), (.036, .008), (.025, .014), (.006, .016), (.006, .02), (.01, .026), (0, .03)], (0, 0, .026), g, 28)
    for i, col in enumerate(('#c42a4a', '#e86a8a')):
        with at(.36+i*.035, -.09+.02*i, .761):
            lathe([(0, 0), (.0095, 0), (.0095, .028), (.0085, .029), (.0085, .04), (.0065, .041)], m='black' if i else g, seg=18)
            lathe([(.0062, 0), (.0062, .012), (.004, .02), (0, .0215)], (0, 0, .04), 'wax'+col, 14)
    with at(.22, -.12, .7625, (0, 0, 24)):
        tube([(-.055, 0, .008), (.02, 0, .008), (.07, 0, .009)], [.008, .0065, .01], g, 9, 4)
        rbox(.075, .03, .014, .007, (.105, 0, .002), g)
        for i in range(7):
            for j in range(3):
                rod((.076+i*.0095, -.009+j*.009, .014), (.076+i*.0095, -.009+j*.009, .029), .0022, 'fur#e8dcc0', .0016, 5)
    q = spline([(.38, .02, 0), (.46, .06, 0), (.5, 0, 0), (.44, -.03, 0), (.46, -.08, 0), (.52, -.09, 0)], 10)
    stamp(lambda: ball(.0052, m='ceramic#f4ece4', seg=8, rows=6), [((x, y, .766), (0, 0, 1)) for x, y, _z in q[::1]])


@asset('home', 'cot-baby-mobile', BB, 'bedroom nursery crib furniture')
def _():
    w, n = 'paint#f4f2ea', 'wood~.32#c79a63'
    for x in sides():
        for y in sides():
            extr(rrect(.05, .05, .01, 4, x*.33, y*.62), .93, (0, 0, .04), w, 'xy', b=.006)
            lathe([(.026, 0), (.028, .006), (.012, .016), (.012, .022), (.03, .04), (.031, .056), (.018, .074), (0, .08)], (x*.33, y*.62, .97), n, 24)
            with at(x*.33, y*.62, 0):
                lathe([(.012, .04), (.012, .034), (.018, .03)][::-1], m='steel', seg=12)
                cyl(.02, .016, (0, 0, .02), 'rubber', axis='x', seg=20)
                box(.026, .012, .022, (0, 0, .024), 'steel', b=.003)
        for z, h in ((.27, .045), (.86, .05)):
            box(.034, 1.2, h, (x*.33, 0, z), w, b=.01)
        tube([(x*.33, -.58, .915), (x*.33, .58, .915)], .02, n, 10, 0)
        for i in range(13):
            lathe([(.0085, 0), (.0085, .1), (.013, .16), (.0095, .22), (.0095, .34), (.013, .4), (.0085, .46), (.0085, .56)], (x*.33, -.516+i*.086, .305), w, 12)
    for y in sides():
        # solid ends with a shaped top and a heart cut-out over spindles
        o = np.vstack([[(-.31, .8), (.31, .8), (.31, .88)], spline([(.31, .9), (.2, .92), (.1, .99), (0, 1.01), (-.1, .99), (-.2, .92), (-.31, .9)], 5), [(-.31, .88)]])
        t = np.linspace(0, TAU, 24, endpoint=False)
        ht = np.c_[16*np.sin(t)**3, 13*np.cos(t)-5*np.cos(2*t)-2*np.cos(3*t)-np.cos(4*t)][::-1]*.0024+[0, .905]
        extr(o, .03, (0, y*.62, 0), w, b=.008, holes=[ht])
        box(.62, .034, .045, (0, y*.62, .27), w, b=.01)
        for i in range(6):
            lathe([(.0085, 0), (.0085, .1), (.013, .16), (.0095, .22), (.0095, .3), (.013, .36), (.0085, .42), (.0085, .5)], (-.215+i*.086, y*.62, .305), w, 12)
    for i in range(12):
        box(.62, .06, .014, (0, -.54+i*.098, .3), n, b=.003)
    rbox(.6, 1.17, .1, .03, (0, 0, .314), 'cloth#f4f1ea', k=5)
    # knitted blanket with a scalloped edge and printed stars, pillow, bunny
    def bl(u, v):
        a = 2*u-1
        return a*.29, -.56+.72*v, .428+.016*(1-abs(a)**6)+.008*math.sin(v*11+a*3)*math.sin(a*6)+.004*math.sin(u*math.pi*16)*0
    drape(bl, 36, 40, 'cloth#a8d0e0', .014, .004, 16)
    drape(lambda u, v: ((2*u-1)*.292, .06+.13*v, .447+.012*math.sin(math.pi*v)), 26, 6, 'cloth#f8f4e8', .014, .003, 18)
    for i in range(9):
        x, y = -.2+.2*(i % 3), -.47+.17*(i//3)+.05*(i % 2)
        extr(star(5, .036, .017), .012, (x, y, .4445+.008*math.sin((y+.56)/.72*11+x/.29*3)*math.sin(x/.29*6)), 'cloth#f8e6a8', 'xy', b=.003)
    cushion(.4, .25, .09, (0, .42, .408), 'cloth#f8e8b0', n=16)
    with at(.17, .23, .44, (-12, 0, -25)):
        c, c2 = '#f4e8e0', '#f0b8c0'
        sculpt([((0, 0, .05), None, (.042, .04, .05), 0, c), ((0, -.006, .125), None, (.036, .034, .034), 0, c), ((0, -.032, .117), None, (.014, .012, .011), 0, c)] +
               [q for s in sides() for q in (((s*.016, .008, .15), (s*.028, .016, .23), .012, .011, c), ((s*.0165, 0, .165), (s*.028, .007, .222), .006, .006, c2), ((s*.036, -.01, .08), (s*.055, -.035, .05), .014, .015, c), ((s*.024, -.02, .015), (s*.034, -.065, .014), .018, .019, c))], .007, 56, 'fur')
        for s in sides():
            ball(.0045, (s*.0135, -.036, .133), 'black', seg=10, rows=7)
        ball(.004, (0, -.045, .122), 'cloth#e87a8a', seg=8, rows=6)
        tube([(-.03, -.028, .092), (0, -.04, .09), (.03, -.028, .092)], .005, 'cloth#7ac0d8', 7)
    # clamp arm and mobile
    rbox(.05, .06, .09, .012, (0, .625, .84), w)
    cyl(.012, .03, (0, .665, .885), n, axis='y', seg=14)
    tube([(0, .64, .92), (0, .655, 1.4), (0, .56, 1.64), (0, .34, 1.7), (0, .1, 1.66), (0, .1, 1.62)], [.014, .013, .012, .011, .01, .009], w, 10, 6)
    lathe([(0, 0), (.055, 0), (.065, .01), (.06, .03), (.03, .045), (.012, .06), (0, .06)], (0, .1, 1.575), 'cloth#f0c040', 28)
    with node('mobile', 0, .1, 1.57):
        for a in (0, 90):
            with at(rot=(0, 0, a+20)):
                tube([(-.2, 0, -.03), (-.1, 0, 0), (.1, 0, 0), (.2, 0, -.03)], .006, n, 8)
                for s in sides():
                    ball(.011, (s*.2, 0, -.03), n, seg=12, rows=8)
        for i, c in enumerate(('#f0c040', '#e87a8a', '#7ac0d8', '#a8d07a')):
            with at(rot=(0, 0, 20+i*90)):
                with at(.2, 0, -.2, (0, 0, 35*i)):
                    rod((0, 0, .02), (0, 0, .17), .0016, 'rope', seg=5)
                    ball(.008, (0, 0, .075), 'cloth'+c, seg=10, rows=7)
                    if i == 0:
                        for f in (0, 180):
                            with at(rot=(0, 0, f)):
                                gemstar(5, .055, .027, .017, 'cloth'+c)
                    elif i == 1:
                        ball(.032, (0, 0, -.005), 'cloth'+c, s=(1, 1, 1), seg=20, rows=12)
                        for q in range(5):
                            torus(.0325*math.cos((q-2)*.45), .0022, (0, 0, -.005+.0325*math.sin((q-2)*.45)), 'cloth#f8f4e8', seg=24, seg2=5)
                    elif i == 2:
                        sculpt([((q*.022, 0, z), None, (r, r*.7, r), 0) for q, z, r in ((-1.4, -.01, .02), (-.5, .006, .027), (.6, .002, .029), (1.5, -.01, .019))], .006, 34, 'cloth'+c)
                    else:
                        q = np.vstack([arc(.045, 60, 300, 14), arc(.038, 290, 70, 12, .018)])
                        extr(q, .022, m='cloth'+c, b=.007)


@asset('home', 'vacuum-cleaner-upright', BB+' job-simulator', 'cleaning appliance')
def _():
    r, d, g = 'gloss#c8322a', 'plastic#2b2d31', 'plastic#8a8f96'
    # floor head: moulded shell, clear window over the brush roll, bumper, wheels
    def pl(k, z, sy=0.):
        return np.c_[rrect(.33-2*k, .27-2*k, .06, 6, 0, -.06+sy), np.full(24, z)]
    loft([pl(.012, .016), pl(0, .024), pl(0, .05), pl(.004, .066, .002), pl(.022, .085, .012), pl(.06, .1, .03), (pl(.1, .107, .045))], r, soft=60)
    loft([pl(-.006, .02), pl(-.009, .027), pl(-.006, .035)], 'rubber', soft=60)
    extr(rrect(.29, .21, .04, 5), .012, (0, -.06, .008), d, 'xy', b=.003)
    with at(0, -.128, .066, (-28, 0, 0)):
        extr(rrect(.2, .07, .012, 5), .014, (0, 0, .003), d, 'xy', b=.004)
        extr(rrect(.186, .056, .008, 5), .016, (0, 0, .003), 'gem#5a2a2a', 'xy', b=.003)
    with node('brush', 0, -.15, .03):
        cyl(.02, .28, m=d, axis='x', seg=16)
        for q in (0, 1):
            t = np.linspace(-.13, .13, 26)
            a = t*28+q*math.pi
            stamp(lambda: rod((0, 0, .018), (0, 0, .03), .0035, 'fur#3a2a24', .002, 5), [((x, 0, 0), (0, math.cos(b), math.sin(b))) for x, b in zip(t, a)])
    for s in sides():
        with node('wheel_l' if s > 0 else 'wheel_r', s*.15, .07, .05):
            lathe([(0, -.014), (.044, -.014), (.05, -.009), (.05, .009), (.044, .014), (0, .014)], m='rubber', seg=30, rot=(0, 90, 0))
            lathe([(0, .012), (.032, .012), (.028, .018), (.01, .02), (0, .02)], m=g, seg=26, rot=(0, s*90, 0))
            for i in ring(5, 0, axis='x'):
                box(.003, .008, .02, (s*.0185, 0, .009), d, b=.001)
        ball(.012, (s*.1, -.14, .012), 'rubber', seg=12, rows=8)
    box(.05, .012, .02, (.1, .06, .09), 'paint#f2b61c', b=.004)
    # upright body leaning back on its pivot
    with node('body', 0, .06, .075, (-14, 0, 0)):
        cyl(.045, .17, m=d, axis='x', seg=26)
        rbox(.12, .1, .12, .03, (0, .0, .0), d)
        # cyclone bin: clear shell, inner cone, dust, rings
        lathe([(.045, .1), (.07, .115), (.074, .125), (.074, .14)], m=r, seg=36)
        lathe([(0, .14), (.069, .14), (.071, .37), (.069, .37), (.067, .143), (0, .143)], m='glass', seg=36)
        lathe([(.02, .15), (.04, .24), (.044, .36), (0, .36)], m=g, seg=26)
        stamp(lambda: cyl(.0032, .003, m='black', seg=6, b=0), [((q*math.cos(a), q*math.sin(a), z), (math.cos(a), math.sin(a), 0)) for z, q in ((.26, .0405), (.28, .0415), (.3, .0422), (.32, .043), (.34, .0435)) for a in np.arange(14)*TAU/14+z*30])
        lumpy(lambda: lathe([(0, .144), (.064, .144), (.064, .185), (.05, .2), (.03, .19), (0, .195)], m='fur#8a8278', seg=26), .006, 45)
        lathe([(.075, .365), (.079, .372), (.079, .395), (.076, .4)], m=d, seg=36)
        # motor housing with filter vents and controls
        lathe([(.076, .4), (.082, .42), (.084, .47), (.076, .52), (.055, .56), (.035, .585), (0, .59)], m=r, seg=36, soft=60)
        for i in range(12):
            a = -90+(i-5.5)*9+180
            with at(0, 0, .43, (0, 0, a)):
                box(.004, .005, .06, (.0825, 0, 0), 'black', b=.001)
        box(.05, .03, .08, (0, -.07, .43), d, b=.01)
        cyl(.012, .006, (0, -.088, .487), 'glow#5aff8a*1.2', axis='y', seg=18)
        lathe([(0, 0), (.013, 0), (.012, .008), (0, .009)], (0, -.085, .455), 'chrome', 20, (90, 0, 0))
        tube([(-.045, -.066, .37), (-.04, -.1, .36), (0, -.112, .33), (.04, -.1, .36), (.045, -.066, .37)], .009, d, 9)
        # telescopic wand, cable hooks, wound cable, loop handle
        cyl(.016, .5, (0, .015, .55), 'chrome', seg=22)
        lathe([(.018, 0), (.025, .006), (.025, .05), (.018, .06)], (0, .015, .77), d, 24)
        cyl(.0125, .28, (0, .015, .83), 'chrome', seg=20)
        for z, q in ((.64, 1), (.92, -1)):
            tube([(0, .02, z), (0, .055, z), (0, .065, z-q*.025)], .008, d, 8, 3)
        for i in range(4):
            tube([(q*(.012+.004*(i % 2)), .042+.006*i, z) for q, z in ((-1, .65), (-1.6, .78), (-1, .91), (1, .91), (1.6, .78), (1, .65))], .0036, 'rubber', 6, 4, True)
        tube([(0, .015, 1.08), (0, .02, 1.16), (0, 0, 1.24), (0, -.05, 1.265), (0, -.085, 1.22), (0, -.07, 1.15), (0, -.01, 1.09)], [.016, .016, .015, .015, .015, .015, .016], d, 12, 6)
        tube([(0, .034, 1.13), (0, .033, 1.19), (0, .014, 1.24)], [.007, .009, .006], 'rubber', 8)
        cyl(.006, .012, (0, -.012, 1.13), r, axis='x', seg=12)
        # stretch hose down the back and clipped tools
        hose([(.04, .05, .06), (.075, .085, .2), (.08, .09, .5), (.05, .075, .72), (.015, .05, .8), (.0, .03, .82)], .017, g, pitch=.85, seg=10, sm=7)
        with at(-.082, .02, .42):
            tube([(0, 0, 0), (0, .01, .12), (0, .02, .22)], [.013, .011, .012], d, 10, 3, flat=.6)


@asset('home', 'laundry-basket-iron', BB+' job-simulator', 'ironing board washing')
def _():
    # board: padded cover with a drawn hem on a mesh top
    o = spline([(-.16, .62), (.16, .62), (.19, .56), (.19, .1), (.17, -.25), (.1, -.52), (0, -.66), (-.1, -.52), (-.17, -.25), (-.19, .1), (-.19, .56)], 5, True)
    c = '#7aa8c8'
    k = len(o)
    rings = [np.c_[inset(o, q), np.full(k, z)] for q, z in ((.03, .8), (.004, .803), (-.003, .815), (0, .832), (.01, .841), (.05, .845), (.1, .846))]
    loft(rings, 'cloth'+c, soft=70)
    rework(S.parts[-1], lambda V, N: .0016*waves(V, 26, 4)*(V[:, 2] > .81))
    for i in range(7):
        y = -.42+i*.16
        W = float(np.interp(y, o[:, 1][np.argsort(o[:, 1])], np.abs(o[:, 0])[np.argsort(o[:, 1])]))-.02
        box(2*W, .02, .003, (0, y, .8445), 'cloth#e8eef0', b=.001)
    tube(np.c_[inset(o, .016), np.full(k, .799)], .006, 'steel', 7, 0, True)
    for s in sides():
        rod((s*.07, -.45, .795), (s*.07, .58, .795), .008, 'steel')
    # crossed legs with pivot, feet and height catch
    for a, b, x in (((-.2, .5, .012), (-.055, -.36, .79), 1), ((.2, .5, .012), (.055, -.36, .79), 1), ((-.13, -.46, .012), (-.085, .42, .79), 1), ((.13, -.46, .012), (.085, .42, .79), 1)):
        rod(a, b, .0115, 'steel', seg=12)
    for y, w in ((.5, .2), (-.46, .13)):
        tube([(-w, y, .012), (w, y, .012)], .0115, 'steel', 12, 0)
        for s in sides():
            lathe([(0, 0), (.0155, 0), (.0165, .005), (.0165, .035), (.0125, .04)], (s*(w+.004), y, .012), 'rubber', 16, (0, -s*90, 0))
    cyl(.008, .24, (0, .035, .43), 'steel', axis='x', seg=12)
    tube([(-.14, .36, .77), (-.02, .4, .76), (.1, .44, .77)], .005, 'paint#c8302a', 7)
    # iron rest and iron
    with at(0, .5, .845):
        for i in range(4):
            tube([(-.1, -.06+i*.05, .0), (-.1, -.06+i*.05, .012), (.1, -.06+i*.05, .012), (.1, -.06+i*.05, 0)], .0035, 'steel', 6, 0)
    with at(0, .2, .8485, (0, 0, 18)):
        so = spline([(-.057, .115), (.057, .115), (.064, .06), (.05, -.05), (0, -.14), (-.05, -.05), (-.064, .06)], 6, True)
        q = len(so)
        extr(so, .006, m='chrome', plane='xy', b=.0015)
        extr(inset(so, .003), .008, (0, 0, .006), 'plastic#e4e8ea', 'xy', b=.002)
        b_ = 'gloss#3f8ac0'
        loft([np.c_[inset(so, i)*[1, 1]+[0, dy], np.full(q, z)] for i, z, dy in ((.004, .014, 0), (.003, .028, 0), (.008, .045, .004), (.018, .06, .012), (.03, .068, .022))], b_, soft=60)
        tube([(0, -.05, .062), (0, -.045, .1), (0, -.01, .122), (0, .05, .122), (0, .092, .108), (0, .1, .06)], [.012, .013, .015, .016, .015, .014], b_, 12, 6)
        tube([(0, -.02, .137), (0, .05, .1395), (0, .075, .133)], [.006, .009, .005], 'rubber', 8)
        lathe([(0, 0), (.022, 0), (.023, .004), (.021, .012), (0, .013)], (0, .02, .066), 'plastic#e4e8ea', 26)
        box(.003, .012, .002, (0, .008, .079), 'paint#c8302a', b=.0005)
        lathe([(.0065, 0), (.0065, .006), (0, .0075)], (0, -.032, .116), 'plastic#d8dce0', 14, (32, 0, 0))
        stamp(lambda: cyl(.0022, .001, m='black', seg=6, b=0), [((x, .1, .024), (0, 1, 0)) for x in (-.03, 0, .03)])
        tube([(.02, .11, .05), (.04, .16, .05), (.08, .24, -.0), (.15, .3, -.12), (.2, .28, -.5), (.24, .22, -.82), (.3, .1, -.844)], [.007, .005, .004, .004, .004, .004, .004], 'rubber', 7, 7)
    # woven wicker basket
    with at(.56, .02, 0):
        R = lambda z: .17+.075*(z/.33)**.8
        n = 20
        for i in range(n):
            a = i*TAU/n
            rod((R(0)*math.cos(a), R(0)*math.sin(a), .004), (R(.33)*math.cos(a), R(.33)*math.sin(a), .33), .0045, 'rope#c8a468', seg=6)
        for j in range(13):
            z = .012+j*.0248
            t = np.arange(n*2)*TAU/(n*2)
            q = R(z)+.0058*np.cos(t*n/1+(j % 2)*math.pi)*1.
            tube(np.c_[q*np.cos(t), q*np.sin(t), np.full(len(t), z)], .012, 'rope#d8b878' if j % 5 else 'rope#a87a48', 5, 0, True, flat=.6)
        lathe([(0, 0), (.17, 0), (.17, .008), (0, .008)], m='rope#c8a468', seg=28)
        for q in range(2):
            t = np.linspace(0, TAU, 90, endpoint=False)
            tube(np.c_[(R(.33)+.007*np.cos(t*14+q*math.pi))*np.cos(t), (R(.33)+.007*np.cos(t*14+q*math.pi))*np.sin(t), .336+.007*np.sin(t*14+q*math.pi)], .0085, 'rope#a87a48', 6, 0, True)
        for s in sides():
            tube([(s*.24, -.06, .32), (s*.265, -.05, .385), (s*.27, 0, .405), (s*.265, .05, .385), (s*.24, .06, .32)], .01, 'rope#a87a48', 8)
        # crumpled washing with a sock and a shirt sleeve hanging out
        for i, (x, y, z, s, col) in enumerate(((0, 0, .27, .19, '#f4f0e4'), (-.1, -.05, .33, .12, '#e86a6a'), (.09, -.08, .33, .12, '#6a9ae0'), (.06, .09, .34, .12, '#e8c04a'), (-.07, .09, .34, .11, '#7ab88a'), (0, 0, .39, .1, '#f4f0e4'))):
            V, F = ico(3)
            f = np.abs(waves(V, 2.4, 11+i))
            V = V*(1+.3*np.sqrt(f)-.16)[:, None]*[s, s*.95, s*.55]
            emit(V+[x, y, z], F, 'cloth'+col, soft=60)
        drape(lambda u, v: (.05+(v-.5)*.09*(1+.3*u), -.14-.115*math.sin(min(1, u*1.7)*math.pi/2)-.014*u, .39-.02*(u < .3)-.27*max(0, u-.36)**.9), 20, 8, 'cloth#6a9ae0', .012, .004, 24)
        tube([(-.17, -.1, .37), (-.225, -.13, .36), (-.245, -.145, .3), (-.24, -.15, .24), (-.265, -.17, .215)], [.026, .027, .025, .025, .02], 'cloth#e8e4da', 10, 4, flat=.6)
        for z in (.33, .345):
            tube([(-.246+.0*z, -.146, z-.03)]*1+[(-.247, -.147, z-.033)], .0275, 'cloth#c8403a', 10, 0, flat=.6)
