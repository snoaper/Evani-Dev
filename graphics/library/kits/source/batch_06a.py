"""Batch 6: platform-game obstacles and pickups."""
from batch_06_parts import *  # noqa: F401,F403

PF = '3d-platformer 2d-platformer endless-runner speed-platformer one-tap-casual'


def hazard(L, w, at_=(0, 0, 0), rot=(0, 0, 0), t=.006, n=None, a='paint#f2b61c', b='black'):
    """Slanted warning stripes on a plate L by w lying in XY."""
    with at(*at_, rot=rot):
        box(L, w, t, m=a, b=t*.2)
        n = n or max(2, round(L/w/1.1))
        p = L/n
        k = min(w*.5, p*.5)
        for i in range(n):
            x = -L/2+p*i+p*.04
            q = [(x, -w/2+t), (x+p*.46, -w/2+t), (min(x+p*.46+k, L/2-t), w/2-t), (min(x+k, L/2-t-p*.05), w/2-t)]
            extr(q, t*.5, (0, 0, t*.8), b, 'xy', b=0)


# ---- platform-game pieces
@asset('play', 'coin-star-spinning', PF+' idle-and-incremental', 'pickup collectible gold')
def _():
    R, t = .28, .056
    with node('coin', 0, 0, .3):
        # reeded edge between two rolled rims
        lathe([(R*.985, -t*.34), (R, -t*.3), (R, t*.3), (R*.985, t*.34)], m='gold', seg=288, rot=(90, 0, 0), flute=(72, .009), soft=30)
        lathe([(0, -t*.2), (R*.3, -t*.2), (R*.45, -t*.2), (R*.55, -t*.2), (R*.64, -t*.2), (R*.74, -t*.2), (R*.775, -t*.26), (R*.79, -t*.44), (R*.83, -t*.5), (R*.93, -t*.5), (R*.97, -t*.44), (R*.988, -t*.33), (R*.988, t*.33),
               (R*.97, t*.44), (R*.93, t*.5), (R*.83, t*.5), (R*.79, t*.44), (R*.775, t*.26), (R*.74, t*.2), (R*.64, t*.2), (R*.55, t*.2), (R*.45, t*.2), (R*.3, t*.2), (0, t*.2)], m='gold', seg=72, rot=(90, 0, 0), soft=35)
        for f in (0, 180):
            with at(rot=(0, 0, f)):
                rivets([(R*.7*math.cos(a), -t*.2, R*.7*math.sin(a)) for a in np.arange(40)*TAU/40], .0062, (0, -1, 0), 'gold')
                extr(star(5, .172, .078), .012, (0, -t*.2, 0), 'gold', b=.004)
                gemstar(5, .15, .066, .034, 'gold', (0, -t*.2-.004, 0))
                for i in ring(5, 0, 126, 'y'):
                    gemstar(4, .017, .007, .01, 'gold', (.125, -t*.19, 0))


@asset('play', 'gem-pickup-heart', PF+' match-3', 'collectible health life')
def _():
    def heart(n, k=1.):
        t = np.linspace(0, TAU, n, endpoint=False)
        return np.c_[16*np.sin(t)**3, 13*np.cos(t)-5*np.cos(2*t)-2*np.cos(3*t)-np.cos(4*t)][::-1]*.0165*k
    with node('heart', 0, 0, .3):
        # step-cut stone: every ring is a scaled copy of the outline, so each facet is perfectly flat
        fine = np.vstack([heart(960), heart(960)[:1]])
        i0 = int(np.argmin(np.abs(fine[:-1, 0])+(fine[:-1, 1] > 0)*9))  # start at the foot, so that foot and notch stay sharp
        fine = np.vstack([np.roll(fine[:-1], -i0, 0), fine[i0]])
        s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(fine, axis=0), axis=1))]
        cut = np.c_[[np.interp(np.arange(22)*s[-1]/22, s, fine[:, c]) for c in (0, 1)]].T
        rows = []
        for y, k in ((-.142, .34), (-.128, .56), (-.098, .77), (-.05, .93), (-.014, .985), (.014, .985), (.05, .93), (.098, .77), (.128, .56), (.142, .34)):
            rows.append([(x*k, y, z*k+.02*(1-k)) for x, z in cut])
        loft(rows, 'gem#e0283f', soft=4)
        # bezel with a beaded edge and claws
        # the outline comes to a cusp at the foot and in the notch, so the bezel skips a few points there
        keep = [i for i in range(96) if min(abs(i-47), abs(i+1), abs(i-95)) > 2]
        extr(heart(96, 1.13)[keep], .07, m='gold', b=.012, holes=[heart(96, .97)[keep]], soft=40)
        ball(.024, (0, 0, -.318), 'gold', s=(1, 1.3, 1), seg=20, rows=12)
        g = heart(60, 1.06)
        for s in sides():
            rivets([(x, s*.034, z) for x, z in g], .0085, (0, s, 0), 'gold')
        for a in (3, 14, 24, 34, 45):
            x, z = heart(48, 1.04)[a]
            for s in sides():
                tube([(x, s*.02, z), (x*.97, s*.055, z*.97), (x*.87, s*.074, z*.87)], [.015, .013, .009], 'gold', 8, 3)


@asset('play', 'spring-pad-bouncy', PF, 'jump trampoline obstacle', after=lambda: grime('#4a4038', 3, .2, .26, add=2500))
def _():
    lathe([(0, 0), (.47, 0), (.49, .015), (.49, .045), (.475, .06), (.44, .066), (.42, .09), (.36, .1), (.34, .085), (0, .085)], m='gunmetal', seg=56, soft=35)
    lathe([(.492, .018), (.505, .024), (.505, .04), (.492, .046)], m='rubber', seg=56)
    for i in ring(8, .45, 22.5):
        with at(0, 0, .066):
            bolts([(0, 0, -.002)], .013)
    for i in ring(24, .4875):
        if i % 2:
            box(.012, .062, .028, (0, 0, .016), 'paint#f2b61c', b=.002)
    coil(.27, .026, .11, .42, 4.5, 'chrome', 10, 24)
    # telescopic guide in the middle
    cyl(.09, .16, (0, 0, .085), 'gunmetal', seg=28)
    torus(.09, .012, (0, 0, .245), 'rubber', seg=28, seg2=8)
    cyl(.06, .2, (0, 0, .24), 'chrome', seg=26)
    for z in (.1, .425):
        lathe([(.22, 0), (.3, 0), (.32, .012), (.3, .022), (.24, .022), (.22, .012)], (0, 0, z-.01), 'steel', 48)
    with node('pad', 0, 0, .44):
        lathe([(0, 0), (.36, 0), (.4, .014), (.43, .04), (.43, .066), (.4, .088), (.36, .096)], m='gunmetal', seg=64, soft=40)
        lathe([(.36, .09), (.37, .112), (.3, .134), (.16, .146), (0, .15)], m='gloss#e8402a', seg=64, soft=60)
        torus(.415, .034, (0, 0, .066), 'gloss#f4c430', seg=64, seg2=14)
        for i in ring(16, .447, 11.25):
            box(.012, .05, .026, (0, 0, .053), 'black', b=.003)
        torus(.285, .007, (0, 0, .137), 'gloss#f4f4f0', seg=56, seg2=8)
        with at(0, 0, .143, (-90, 0, 0)):
            extr(star(5, .2, .092), .018, (0, 0, 0), 'gloss#b8860f', b=.004)
            gemstar(5, .19, .086, .034, 'gloss#f8cf3a', (0, -.006, 0))
        for i in ring(4, .2, 45):
            tube([(0, -.06, -.006), (.03, 0, -.02), (0, .06, -.006)], .009, 'steel', 7)


@asset('play', 'spike-ball-chain', PF+' puzzle-platformer', 'hazard obstacle mace swinging', after=lambda: grime('#4a4038', 3, .2, .26, add=2500))
def _():
    box(.56, .56, .05, (0, 0, 2.72), 'gunmetal', b=.012)
    lathe([(.0, 0), (.1, 0), (.13, .03), (.17, .09), (.2, .11), (0, .11)], (0, 0, 2.615), 'gunmetal', 32)
    bolts([(x*.21, y*.21, 2.718) for x in sides() for y in sides()], .035, (0, 0, -1))
    for s in sides():
        extr([(-.05, -.02), (.05, -.02), (.07, .1), (-.07, .1)], .025, (s*.05, 0, 2.52), 'iron', 'yz')
    cyl(.022, .17, (0, 0, 2.54), 'steel', axis='x')
    bolts([(-.085, 0, 2.54)], .024, (-1, 0, 0))
    chain((0, 0, 2.55), (0, 0, 1.12), .17, .02, 'iron')
    # swivel on top of the ball
    torus(.06, .021, (0, 0, 1.115), 'steel', axis='y', seg=28, seg2=10)
    lathe([(.13, 0), (.12, .03), (.07, .05), (.055, .09), (0, .1)], (0, 0, 1.0), 'steel', 28)
    n0 = len(S.parts)
    ball(.42, (0, 0, .62), 'blackiron', seg=56, rows=36)
    rework(S.parts[n0], lambda V, N: .0045*waves(V, 14, 5)-.007*np.clip(waves(V, 7, 9)-1.0, 0, 1))
    for r in ((0, 0, 0), (90, 0, 0), (90, 0, 90)):
        with at(0, 0, .62, r):
            lathe([(.405, -.048), (.428, -.045), (.434, -.036), (.436, .036), (.43, .045), (.405, .048)], m='gunmetal', seg=64)
            rivets([(.435*math.cos(a), .435*math.sin(a), 0) for a in np.arange(20)*TAU/20+.157], .011, lambda p: p*[1, 1, 0], 'steel')
    dirs = [np.array(d, float) for d in ([(x, 0, 0) for x in sides()]+[(0, y, 0) for y in sides()]+[(0, 0, -1)] +
            [(x, y, z) for x in sides() for y in sides() for z in sides()])]
    dirs += [np.array([math.cos(a)*c, math.sin(a)*c, z]) for a in np.radians([0, 90, 180, 270]) for c, z in ((.71, .71), (.71, -.71))]
    dirs += [np.array([math.cos(a), math.sin(a), 0]) for a in np.radians([45, 135, 225, 315])]

    def spike():
        lathe([(.082, -.03), (.085, .012), (.074, .026), (.06, .03)], m='gunmetal', seg=20)
        lathe([(.058, .02), (.054, .04), (.03, .15), (.009, .232), (0, .245)], m='steel', seg=18, soft=40)
    stamp(spike, [(d/np.linalg.norm(d)*.418+[0, 0, .62], d) for d in dirs])


@asset('play', 'moving-platform-hover', PF, 'level lift block', after=lambda: grime('#4a4038', 3, .2, .26, add=2500))
def _():
    w = 'gloss#2f8fd0'
    with node('platform', 0, 0, .5):
        extr(rrect(2.36, 1.16, .24, 10), .12, (0, 0, -.02), 'gunmetal', 'xy', b=.03)
        extr(rrect(2.4, 1.2, .26, 10), .11, (0, 0, .07), w, 'xy', b=.035)
        extr(rrect(2.24, 1.04, .2, 10), .03, (0, 0, .172), 'gunmetal', 'xy', b=.008)
        for x in (-.732, 0, .732):
            extr(rrect(.7, .96, .1 if x else .04, 6), .03, (x, 0, .186), 'gloss#eef2f6', 'xy', b=.01)
            for y in sides():
                screws([(x+s*.3, y*.43, .216) for s in sides()], .013)
            extr([(-.17, -.24), (.02, -.24), (.2, 0), (.02, .24), (-.17, .24), (.01, 0)], .012, (x, 0, .21), 'gunmetal', 'xy', b=.004)
            extr([(-.13, -.215), (.008, -.215), (.168, 0), (.008, .215), (-.13, .215), (.032, 0)], .012, (x, 0, .218), 'glow#5fd8ff*1.2', 'xy', b=.003)
        # light strip, bumpers and edge guards
        for s in sides():
            box(1.5, .03, .03, (0, s*.592, .11), 'glow#5fd8ff*1.4', b=.006)
            for i in range(5):
                box(.03, .05, .06, (-.76+i*.38, s*.594, .095), 'gunmetal', b=.008)
            extr(rrect(.5, .07, .03, 5), .05, (s*1.195, 0, .1), 'rubber', 'xy', rot=(0, 0, 90), b=.012)
            bolts([(s*1.232, y*.17, .125) for y in sides()], .011, (s, 0, 0))
        # keel frame between the thrusters
        for y in (-.3, .3):
            box(1.9, .07, .06, (0, y, -.075), 'gunmetal', b=.012)
        for x in (-.3, 0, .3):
            box(.05, .6, .045, (x, 0, -.07), 'steel', b=.01)
        for y in sides():
            hose([(-.45, y*.17, -.05), (-.2, y*.2, -.11), (.2, y*.13, -.11), (.45, y*.17, -.05)], .02, 'rubber')
        for x in (-.7, .7):
            lathe([(0, .0), (.25, 0), (.27, -.02), (.27, -.055), (.24, -.075), (.225, -.12), (.2, -.17), (.17, -.18), (.15, -.13), (0, -.12)][::-1], (x, 0, 0), 'gunmetal', 48, soft=35)
            for i in range(18):
                a = i*20
                with at(x, 0, -.115, (0, 0, a)):
                    box(.045, .012, .07, (.235, 0, -.03), 'steel', b=.003)
            torus(.16, .014, (x, 0, -.172), 'copper', seg=40, seg2=8)
            cyl(.14, .012, (x, 0, -.145), 'glow#5fd8ff*1.5', seg=36)
            lathe([(0, -.3), (.05, -.22), (.1, -.1), (.125, 0), (0, 0)], (x, 0, -.15), 'gem#8fe4ff', 28)


@asset('play', 'question-crate-surprise', PF+' party-minigames', 'mystery block item box', after=lambda: grime('#4a4038', 3, .2, .26, add=2500))
def _():
    c = 'gloss#7a4ad0'
    Q = spline([(-.15, .13), (-.115, .235), (.02, .285), (.145, .2), (.115, .07), (.01, 0), (0, -.09)], 7)
    with node('crate', 0, 0, .5):
        rbox(.9, .9, .9, .05, m='gunmetal', c=True)
        for f in ((0, 0, 0), (0, 0, 90), (0, 0, 180), (0, 0, 270), (90, 0, 0), (-90, 0, 0)):
            with at(rot=f):
                extr(rrect(.74, .74, .05, 5), .03, (0, -.45, 0), c, b=.01)
                # raised frame inside the panel, then the mark in relief with a gold outline
                extr(rrect(.7, .7, .05, 5), .014, (0, -.466, 0), 'gloss#9a6cf0', b=.005, holes=[rrect(.64, .64, .035, 5)])
                tube([(x, -.462, z) for x, z in Q], .058, 'gold', 10, 0, flat=.45)
                tube([(x, -.478, z) for x, z in Q[2:-2]], .04, 'glow#fff0a0*.8', 12, 0, flat=.55)
                lathe([(.066, 0), (.062, .018), (.05, .022), (0, .022)], (0, -.456, -.215), 'gold', 28, (90, 0, 0))
                ball(.046, (0, -.476, -.215), 'glow#fff0a0*.8', s=(1, .5, 1), seg=20, rows=12)
                for s in sides():
                    for a in (0, 90):
                        with at(rot=(0, a, 0)):
                            box(.62, .055, .1, (0, -.458, s*.43), 'gold', c=True, b=.016)
                            box(.56, .012, .03, (0, -.484, s*.43), 'brass', c=True, b=.004)
                rivets([(x, -.485, s*.43) for x in (-.21, 0, .21) for s in sides()], .013, (0, -1, 0), 'gold')
                rivets([(s*.43, -.485, x) for x in (-.21, 0, .21) for s in sides()], .013, (0, -1, 0), 'gold')
        for x in sides():
            for y in sides():
                for z in sides():
                    rbox(.22, .22, .22, .045, (x*.4, y*.4, z*.4), 'gold', c=True)
                    p = np.array([x, y, z])*.4
                    for a in range(3):
                        d = np.zeros(3)
                        d[a] = (x, y, z)[a]
                        bolts([tuple(p+d*.111)], .032, tuple(d), 'brass', 'gold')


@asset('play', 'checkpoint-flag-goal', PF+' golf-and-mini-golf', 'finish level marker', after=lambda: grime('#4a4038', 3, .2, .26, add=2500))
def _():
    lathe([(0, 0), (.36, 0), (.38, .015), (.38, .05), (.36, .068), (.3, .075), (.27, .1), (.15, .13), (.1, .17), (.075, .24), (.075, .27), (0, .27)], m='gloss#f0f4f8', seg=56, soft=40)
    lathe([(.379, .017), (.392, .024), (.392, .041), (.379, .048)], m='rubber', seg=56)
    lathe([(.31, .073), (.305, .083), (.27, .106), (.262, .1)], m='gloss#e8402a', seg=56)
    bolts([(.335*math.cos(a), .335*math.sin(a), .07) for a in np.arange(8)*TAU/8], .014)
    cyl(.036, 2.45, (0, 0, .2), 'chrome', seg=24)
    for z in (.27, 1.72, 2.6):
        lathe([(.036, 0), (.048, .006), (.048, .036), (.036, .042)], (0, 0, z), 'gold', 28)
    for i in range(8):
        lathe([(.0362, 0), (.0375, .002), (.0375, .058), (.0362, .06)], (0, 0, .42+i*.16), 'gloss#e8402a', 24)
    lathe([(0, 0), (.055, 0), (.06, .012), (.04, .03), (.03, .05), (.05, .07), (0, .07)], (0, 0, 2.64), 'gold', 28)
    ball(.085, (0, 0, 2.77), 'gold', seg=32, rows=20)
    torus(.0855, .008, (0, 0, 2.77), 'gold', seg=36, seg2=7)
    gemstar(5, .07, .03, .03, 'gold', (0, 0, 2.905))
    with at(rot=(0, 0, 180)):
        gemstar(5, .07, .03, .03, 'gold', (0, 0, 2.905))
    # halyard, cleat and pulley
    tube([(-.045, -.02, 1.0), (-.05, -.02, 1.7), (-.045, -.02, 2.58), (0, -.045, 2.62), (.045, -.02, 2.58), (.05, -.02, 1.7), (.045, -.02, 1.0), (0, -.06, .95)], .006, 'rope', 6, 5, True)
    box(.03, .02, .06, (0, -.042, .95), 'steel', b=.004)
    tube([(0, -.055, .9), (0, -.065, .98), (0, -.055, 1.06)], .009, 'steel', 8)
    with node('flag', .05, 0, 1.76):
        nx, nz, W, H = 8, 6, 1.18, .82

        def wave(u, v):
            a = .018+.13*u
            return (u*W*.965, a*math.sin(u*7.2-v*.9)*.75+.05*u*math.sin(v*5+u*3), v*H-.12*u*u+.03*u*math.sin(u*6))
        for i in range(nx):
            for j in range(nz):
                sheet(lambda u, v: wave((i+u)/nx, (j+v)/nz), 3, 2, 'cloth#22252c' if (i+j) % 2 else 'cloth#f2f2ee', .01)
        for z in (0, 1):
            tube([wave(u, z) for u in np.linspace(0, 1, 40)], .0085, 'cloth#22252c', 7, 0)
        tube([wave(1, v) for v in np.linspace(0, 1, 16)], .0085, 'cloth#22252c', 7, 0)
        tube([(.0, 0, -.01), (.0, 0, H+.01)], .013, 'cloth#f2f2ee', 9, 0)
        for z in np.linspace(.04, H-.04, 5):
            torus(.05, .006, (-.048, 0, z), 'brass', seg=22, seg2=6)


@asset('play', 'conveyor-saw-blade', PF+' puzzle-platformer factory-automation', 'hazard obstacle circular trap', after=lambda: grime('#4a4038', 3, .2, .26, add=2500))
def _():
    for y in sides():
        extr(rrect(2.64, .18, .06, 5), .05, (0, y*.33, .11), 'gunmetal', b=.01)
        bolts([(x, y*.356, .11) for x in np.linspace(-1.18, 1.18, 9)], .016, (0, y, 0))
        hazard(2.0, .055, (0, y*.33, .198), n=22)
        for x in (-1.0, 0, 1.0):
            box(.12, .1, .06, (x, y*.34, -.02), 'rubber', b=.012)
    box(2.5, .6, .05, (0, 0, .03), 'gunmetal', b=.01)
    # slatted belt either side of the guide slot, over end rollers
    for y in sides():
        for i in range(26):
            box(.074, .235, .022, (-1.14+i*.0905, y*.17, .163), 'rubber', b=.006)
            if i % 4 == 0:
                box(.02, .2, .02, (-1.14+i*.0905, y*.17, .181), 'rubber', b=.004)
    for x in sides():
        cyl(.062, .58, (x*1.2, 0, .125), 'steel', axis='x', rot=(0, 0, 90), seg=24)
        extr(rrect(.18, .72, .04, 4), .02, (x*1.25, 0, .195), 'paint#f2b61c', 'xy', b=.005)
        screws([(x*1.25, y*.3, .216) for y in sides()], .014)
        box(.05, .3, .1, (x*1.335, 0, .06), 'gunmetal', b=.012)
        cyl(.024, .02, (x*1.365, 0, .11), 'glow#ff3a28*1.5', axis='x', seg=18)
    # carriage and motor
    for y in sides():
        extr(spline([(-.21, 0), (-.18, .06), (-.09, .085), (.09, .085), (.18, .06), (.21, 0)], 3), .03, (-.3, y*.062, .16), 'paint#e8402a', b=.007)
        bolts([(-.3+q*.13, y*.078, .19) for q in sides()], .013, (0, y, 0))
    with at(-.3, .2, .32):
        cyl(.085, .2, m='gunmetal', axis='y', seg=28)
        for i in range(7):
            torus(.086, .007, (0, -.075+i*.025, 0), 'gunmetal', axis='y', seg=28, seg2=6)
        cyl(.05, .04, (0, .11, 0), 'steel', axis='y', seg=22)
        hose([(.06, .06, -.05), (.18, .08, -.1), (.35, .02, -.145)], .016)
    with node('saw', -.3, 0, .32):
        n = 28
        e = []
        for i in range(n):
            a = TAU*i/n
            for r, d in ((.505, 0), (.5, .035), (.525, .07), (.575, .13), (.62, .2), (.605, .212)):
                e.append((r*math.cos(a+d), r*math.sin(a+d)))
        slots = []
        for i in range(7):
            a = np.linspace(0, .5, 8)+i*TAU/7
            k = np.linspace(0, 1, 8)
            mid = np.c_[(.25+.17*k)*np.cos(a), (.25+.17*k)*np.sin(a)]
            nrm = np.c_[np.cos(a+.6), np.sin(a+.6)]
            w = (.017*np.sin(np.pi*(k*.9+.05)))[:, None]
            slots.append(np.vstack([mid+nrm*w, (mid-nrm*w)[::-1]]))
        extr(e, .018, m='steel', b=.003, holes=slots)
        for i in range(n):
            a = math.degrees(TAU*i/n+.2)
            with at(rot=(0, -a, 0)):
                box(.035, .028, .02, (.6, 0, -.012), 'gold', b=.003)
        for y, r in ((.012, .2), (.02, .13)):
            cyl(r, y*2, m='paint#e8402a' if r > .15 else 'gunmetal', axis='y', seg=36, b=.005)
        cyl(.05, .11, m='steel', axis='y', seg=6, b=.006)
        for s in sides():
            bolts([(.165*math.cos(a), s*.012, .165*math.sin(a)) for a in np.arange(6)*TAU/6], .013, (0, s, 0))


@asset('play', 'power-up-lightning', PF+' kart-racer hero-shooter', 'pickup collectible energy speed', after=lambda: grime('#4a4038', 3, .2, .26, add=2500))
def _():
    B = np.array([(-.02, -.37), (.215, .07), (.06, .07), (.15, .37), (-.125, .37), (-.215, -.07), (-.06, -.07)])
    with node('bolt', 0, 0, .46):
        extr(inset(B, -.028), .07, m='gold', b=.018, soft=30)
        extr(inset(B, -.004), .1, m='gunmetal', b=.012)
        for f in (0, 180):
            with at(rot=(0, 0, f)):
                b = B if f == 0 else B[::-1]*[-1, 1]
                # bevelled core standing proud of its frame
                o, i_ = inset(b, .012), inset(b, .052)
                k = len(b)
                V = np.vstack([np.c_[o[:, 0], np.full(k, -.045), o[:, 1]], np.c_[i_[:, 0], np.full(k, -.082), i_[:, 1]]])
                F = [q for j in range(k) for q in ((j, (j+1) % k, k+(j+1) % k), (j, k+(j+1) % k, k+j))]
                emit(V, F, 'glow#ffc21a*1.0', soft=5)
                extr(i_, .006, (0, -.081, 0), 'glow#fff0a0*1.4', b=0)
        for a, r, tl in ((0, .43, (72, 0, 20)), (0, .47, (68, 0, -50))):
            with at(rot=tl):
                torus(r, .014, m='glow#5fd8ff*1.4', seg=60, seg2=8)
                for i in ring(3, r, 40):
                    rbox(.05, .075, .05, .012, (0, 0, 0), 'gunmetal', c=True)
                    ball(.022, (.02, 0, 0), 'glow#e8fbff*1.6', seg=16, rows=10)
        for i in range(12):
            a, e = i*2.4, -1+2*(i+.5)/12
            c = math.sqrt(1-e*e)*.36
            ball(.009+.005*(i % 3), (c*math.cos(a), c*math.sin(a), e*.36), 'glow#fff4b0*1.5', seg=10, rows=7)


@asset('play', 'cannon-launcher-cartoon', PF+' physics-puzzle', 'barrel blaster circus', after=lambda: grime('#4a4038', 3, .2, .26, add=2500))
def _():
    y, b, r = 'gloss#f4c430', 'gloss#2f6fd0', 'gloss#e8402a'
    for s in sides():
        with node('wheel_l' if s > 0 else 'wheel_r', s*.43, .05, .36):
            pipe(.33, .265, .085, m=y, axis='x', seg=48, b=.012)
            pipe(.362, .328, .1, m='rubber#3a4048', axis='x', seg=48, b=.01)
            stamp(lambda: box(.1, .028, .014, (0, 0, -.004), 'rubber#3a4048', b=.004), [((0, .362*math.cos(a), .362*math.sin(a)), (0, math.cos(a), math.sin(a))) for a in np.arange(26)*TAU/26])
            for i in ring(8, 0, axis='x'):
                lathe([(.03, .07), (.021, .1), (.026, .16), (.021, .22), (.032, .272)], m=y, seg=12, sm=2)
            lathe([(0, -.07), (.075, -.07), (.085, -.05), (.085, .05), (.06, .075), (.045, .1), (0, .105)], m=r, seg=32, rot=(0, s*90, 0))
            bolts([(s*.071, .062*math.cos(a), .062*math.sin(a)) for a in np.arange(6)*TAU/6], .009, (s, 0, 0), 'gold', 'gold')
            rivets([(s*.043, .3*math.cos(a), .3*math.sin(a)) for a in np.arange(16)*TAU/16+.2], .01, (s, 0, 0), 'gold')
        # stepped cheek of the carriage with a trim line
        o = spline([(-.38, .3), (-.1, .2), (.42, .08), (.62, .07), (.66, .2), (.56, .32), (.4, .37), (.36, .5), (.2, .55), (.14, .7), (0, .79), (-.14, .76), (-.24, .62), (-.4, .48)], 5, True)
        extr(o, .09, (s*.285, 0, 0), r, 'yz', b=.02)
        extr(inset(o, .045), .1, (s*.285, 0, 0), y, 'yz', b=.006, holes=[inset(o, .062)])
        lathe([(0, 0), (.085, 0), (.085, .012), (.06, .03), (0, .034)], (s*.325, 0, .68), 'gold', 28, (0, s*90, 0))
        bolts([(s*.332, q, z) for q, z in ((-.24, .4), (.25, .3), (.5, .2))], .018, (s, 0, 0), 'gold', 'gold')
    cyl(.04, .78, (0, .05, .36), 'gunmetal', axis='x')
    for q, z in ((.5, .2), (-.24, .36), (.28, .3)):
        cyl(.045, .5, (0, q, z), 'oak', axis='x', seg=18)
    with node('barrel', 0, 0, .68, (48, 0, 0)):
        lathe([(0, -.45), (.08, -.445), (.18, -.41), (.27, -.31), (.315, -.18), (.325, -.04), (.31, .14), (.28, .34), (.262, .52), (.265, .6), (.3, .64), (.345, .68), (.36, .73), (.35, .785),
               (.32, .81), (.275, .8), (.255, .76), (.24, .6), (.22, .2), (0, .15)], m=b, seg=72, soft=50)
        for z, q in ((-.2, .315), (.02, .325), (.36, .28), (.56, .266)):
            lathe([(q-.01, -.028), (q+.018, -.024), (q+.022, 0), (q+.018, .024), (q-.01, .028)], (0, 0, z), 'gold', 64)
            rivets([((q+.021)*math.cos(a), (q+.021)*math.sin(a), z) for a in np.arange(18)*TAU/18], .0095, lambda p: p*[1, 1, 0], 'gold')
        for i in range(6):
            with at(rot=(0, 0, i*60+30)):
                with at(0, -.314, .19, (-10, 0, 0)):
                    gemstar(5, .085, .037, .022, 'gloss#f8f6ee', (0, .008, 0))
        lathe([(0, -.13), (.04, -.12), (.055, -.085), (.045, -.05), (.025, -.03), (.03, 0), (.05, .01)], (0, 0, -.44), 'gold', 28)
        for s in sides():
            cyl(.07, .12, (s*.33, 0, 0), 'gunmetal', axis='x', seg=26)
        # fuse in its touch hole
        with at(0, .3, -.24, (-62, 0, 0)):
            lathe([(.045, -.02), (.045, .01), (.03, .03), (.022, .03)], m='gold', seg=22)
            q = spline([(0, 0, 0), (0, .01, .08), (.03, .02, .14), (.05, .0, .2), (.03, -.01, .26)], 6)
            hose(q[::4], .011, 'rope', pitch=1.6, seg=7)
            for i in range(9):
                d = np.array([math.cos(i*2.4), math.sin(i*2.4), .4+.1*(i % 3)])
                rod(tuple(q[-1]), tuple(q[-1]+d*.05), .008, 'glow#ff9a2a*1.6', .001, 6)
            ball(.022, tuple(q[-1]), 'glow#fff0a0*1.8', seg=14, rows=9)
