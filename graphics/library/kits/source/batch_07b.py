"""Batch 7: race-track parts, siege engines, factory buildings and machines, reptiles and fish, magic relics."""
from families import *  # noqa: F401,F403

RT = 'sim-racer arcade-racer kart-racer top-down-racer'


def kerb(pts, w=.5, n=None):
    """Red and white kerb stones along a path."""
    P = spline(pts, 6)
    for i, (a, b) in enumerate(zip(P, P[1:])):
        beam(tuple(np.array(a)+[0, 0, .05]), tuple(np.array(b)+[0, 0, .05]), w, .07, 'paint#d03028' if i % 2 else 'white')


# ---- race track
@asset('city', 'race-start-gantry', RT+' rally-and-off-road', 'finish line lights banner')
def _():
    for s in sides():
        box(1.2, 1.2, .3, (s*5.4, 0, 0), 'concrete')
        for x in sides():
            for y in sides():
                rod((s*5.4+x*.3, y*.3, .3), (s*5.4+x*.3, y*.3, 6.2), .05, 'steel')
        for i in range(9):
            for y in sides():
                rod((s*5.4-.3, y*.3, .4+i*.64), (s*5.4+.3, y*.3, 1.04+i*.64), .025, 'steel', seg=6); rod((s*5.4+y*.3, -.3, .4+i*.64), (s*5.4+y*.3, .3, 1.04+i*.64), .025, 'steel', seg=6)
    box(11.6, .7, 1.4, (0, 0, 4.9), 'gunmetal', b=.03); box(11.0, .06, 1.1, (0, -.37, 5.05), 'paint#d03028'); text('START', .7, (0, -.41, 5.25), 'white')
    for i in range(12):
        for j in range(2):
            for s in sides():
                box(.2, .03, .2, (s*(2.9+i*.2), -.41, 5.4+j*.2), 'white' if (i+j) % 2 else 'black', b=0)
    for i in range(5):
        box(.42, .3, .85, ((i-2)*.62, -.2, 4.0), 'black', b=.04); [cyl(.14, .06, ((i-2)*.62, -.37, 4.22+k*.38), 'glow#ff2a1a*1.6', axis='y', seg=20) for k in range(2)]
    for i in range(20):
        for j in range(2):
            box(.5, .5, .012, (-4.75+i*.5, -.25+j*.5, 0), 'white' if (i+j) % 2 else 'black', b=0)


@asset('city', 'race-track-corner', RT, 'road modular tile kerb asphalt')
def _():
    def A(r, a, b, n=22): return [(r*math.cos(t), r*math.sin(t)) for t in np.linspace(a, b, n)]
    H = math.pi/2
    o = [(-6, -6)]
    extr(rrect(12, 12, .02, 1), .14, (0, 0, -.14), 'grass', 'xy', b=.01)
    with at(-6, -6, 0):
        extr(A(9.5, .02, H-.02)+A(3.5, .02, H-.02)[::-1], .04, m='concrete#4a4d52', plane='xy', b=0); [extr(A(r+.07, .02, H-.02)+A(r-.07, .02, H-.02)[::-1], .012, (0, 0, .038), 'white', 'xy', b=0) for r in (3.75, 9.25)]
        for r in (3.2, 9.8):
            n = int(r*2.4)
            for i in range(n):
                a0, a1 = H*i/n, H*(i+1)/n
                hull([(q*math.cos(t), q*math.sin(t), z) for t in (a0, a1) for q, z in ((r-.28, .02), (r+.28, .02), (r-.18, .1), (r+.18, .1))], 'paint#d03028' if i % 2 else 'white')
        for i in range(11):
            a = .1+i*.137
            with at(10.9*math.cos(a), 10.9*math.sin(a), 0):
                [torus(.2, .11, (0, 0, .1+k*.2), 'rubber' if (i+k) % 3 else 'gloss#e8e8e4', seg=16, seg2=8) for k in range(3)]
        pass


@asset('city', 'tyre-barrier-stack', RT, 'race track safety wall')
def _():
    for i in range(6):
        for j in range(2):
            for k in range(3):
                torus(.21, .11, ((i-2.5)*.64+(.0), (j-.5)*.62, .11+k*.205), 'gloss#d03028' if k == 1 and i % 2 == 0 else ('gloss#eeeeea' if k == 1 else 'rubber'), seg=18, seg2=9)
    for z in (.22, .5):
        tube([(-1.95, -.65, z), (1.95, -.65, z), (1.95, .65, z), (-1.95, .65, z)], .02, 'steel', 5, 0, True, flat=.4)


@asset('vehicles', 'race-car-formula', RT, 'single seater open wheel')
def _():
    c, w = 'gloss#d8242a', 'gloss#f2f2f0'
    loft([[(x*a, y, z0+z*b) for x, z in rrect(2, 2, .6, 4)] for y, a, b, z0 in ((-2.45, .1, .07, .3), (-1.9, .16, .11, .34), (-1.1, .26, .19, .4), (-.4, .34, .25, .45), (.3, .38, .28, .47), (1.1, .3, .3, .48), (1.9, .14, .16, .42), (2.2, .08, .1, .4))], c, soft=60)
    for s in sides():
        hull([(s*x, y, z) for x, y, z in ((.3, -.25, .2), (.75, -.15, .2), (.72, 1.0, .2), (.25, 1.5, .2), (.3, -.2, .58), (.72, -.05, .55), (.6, 1.0, .42), (.2, 1.5, .4))], c, .01); box(.36, .03, .26, (s*.52, -.2, .24), 'black', b=.01)
        for y, r, wd, x in ((-1.65, .33, .3, .78), (1.6, .34, .38, .76)):
            with node(f"wheel_{'f' if y < 0 else 'r'}{'l' if s > 0 else 'r'}", s*x, y, r):
                cyl(r, wd, m='rubber', axis='x', seg=34, b=.04); cyl(r*.58, wd+.02, m='gunmetal', axis='x', seg=28); [torus(r*.8, .012, (s*(wd/2+.0), 0, 0), 'gloss#f0c020', axis='x', seg=34, seg2=5)]; cyl(.05, wd+.05, m='gold', axis='x')
            for z in (.28, .45):
                rod((s*(x-wd*.4), y, z), (s*.16, y-.25, z), .014, 'carbon', seg=6); rod((s*(x-wd*.4), y, z), (s*.18, y+.3, z), .014, 'carbon', seg=6)
        box(.03, .5, .3, (s*.86, -2.45, .1), c, b=.01); box(.03, .55, .6, (s*.5, 2.15, .55), c, b=.01); box(.06, .1, .08, (s*.5, -.6, .72), c, b=.02); rod((s*.3, -.5, .62), (s*.5, -.58, .74), .008, 'carbon')
    for i in range(3):
        box(1.7, .16, .02, (0, -2.6+i*.15, .13+i*.05), w if i == 1 else c, (8+i*5, 0, 0), b=.006)
    box(1.0, .3, .03, (0, 2.15, 1.05), w, (12, 0, 0), b=.01); box(1.0, .2, .03, (0, 2.25, .85), c, (12, 0, 0), b=.01); box(1.3, 3.0, .03, (0, .2, .1), 'carbon'); rod((0, 2.1, .4), (0, 2.15, .85), .03, 'carbon')
    loft([[(x*a, y, z0+z*b) for x, z in rrect(2, 2, .7, 4)] for y, a, b, z0 in ((.35, .14, .16, .85), (.7, .16, .19, .84), (1.4, .05, .1, .7))], c, soft=60); box(.2, .02, .16, (0, .345, .78), 'black', b=.01)
    lathe([(.2, 0), (.26, 0), (.27, .04), (.2, .04)], (0, -.05, .7), 'black', 26); ball(.15, (0, .02, .82), w, s=(.9, 1.1, 1)); box(.22, .05, .06, (0, -.12, .8), 'black', b=.02); tube([(0, -.42, .7), (0, -.3, .93), (-.0, -.1, 1.0)], .02, 'carbon'); tube([(-.24, .3, .85), (-.24, -.0, 1.0), (0, -.24, .98), (.24, 0, 1.0), (.24, .3, .85)], .022, 'carbon', 8)
    for s in sides():
        text('7', .2, (s*.0+0, -1.55, .55), w, rot=(-62, 0, 0)) if s > 0 else None


@asset('vehicles', 'kart-go-racing', RT, 'go-kart small')
def _():
    c = 'gloss#2f7fd8'
    tube([(-.3, -.75, .12), (.3, -.75, .12), (.42, -.2, .12), (.38, .6, .12), (-.38, .6, .12), (-.42, -.2, .12)], .025, 'steel', 9, 4, True); box(.6, 1.1, .02, (0, -.2, .1), 'carbon')
    hull([(x*a, y, z) for x in sides() for a, y, z in ((.32, -1.0, .1), (.22, -1.05, .2), (.28, -.6, .1), (.2, -.62, .34))], c, .01)
    for s in sides():
        hull([(s*x, y, z) for x, y, z in ((.42, -.4, .08), (.62, -.35, .08), (.62, .35, .08), (.42, .4, .08), (.44, -.3, .26), (.58, -.25, .24), (.58, .3, .24), (.44, .3, .26))], c, .01)
        for y, r, wd in ((-.68, .13, .15), (.55, .15, .2)):
            with node(f"wheel_{'f' if y < 0 else 'r'}{'l' if s > 0 else 'r'}", s*.52, y, r):
                cyl(r, wd, m='rubber', axis='x', seg=28, b=.03); cyl(r*.55, wd+.01, m='gold', axis='x', seg=20); cyl(.02, wd+.03, m='steel', axis='x')
    cyl(.018, 1.0, (0, .55, .15), 'steel', axis='x'); rod((-.5, -.68, .13), (.5, -.68, .13), .015, 'steel')
    extr(spline([(-.2, .0), (.18, .0), (.33, .45), (.27, .45), (.12, .07), (-.18, .05)], 4, True), .38, (0, .12, .14), 'gloss#22252c', 'yz', b=.03)
    with at(0, -.28, .5, (52, 0, 0)):
        torus(.13, .016, m='rubber', seg=28, seg2=8); [rod((0, 0, 0), (.12*math.cos(a), .12*math.sin(a), 0), .01, 'steel') for a in (.5, 2.64, 4.71)]
    rod((0, -.28, .5), (0, -.7, .14), .013, 'steel'); box(.22, .2, .2, (.28, .42, .16), 'gunmetal', b=.02); [box(.24, .015, .2, (.28, .34+i*.03, .18), 'steel', b=.002) for i in range(6)]; cyl(.04, .2, (.28, .62, .3), 'chrome', axis='x')
    box(.3, .02, .16, (0, -1.03, .12), 'white', (-18, 0, 0), b=.004); text('3', .12, (0, -1.05, .13), 'black', rot=(-18, 0, 0)); tube([(-.45, .78, .14), (.45, .78, .14)], .035, c, 9, 0); [rod((s*.3, .6, .12), (s*.3, .78, .14), .02, 'steel') for s in sides()]


@asset('city', 'grandstand-race-seats', RT+' football-soccer team-sports-sim', 'stadium audience tribune')
def _():
    for i in range(7):
        box(9, .85, .4*(i+1), (0, -2.6+i*.85, 0), 'concrete')
        for j in range(17):
            if abs(j-8) < 1:
                continue
            with at(-4.1+j*.512, -2.5+i*.85, .4*(i+1)):
                c = 'plastic'+('#d03028' if (i+j) % 5 else '#f0f0ec')
                box(.42, .38, .05, (0, 0, .28), c, b=0); box(.42, .05, .36, (0, .2, .3), c, b=.012); box(.3, .1, .28, (0, .05, 0), 'gunmetal', b=0)
    for x in (-4.3, 0, 4.3):
        rod((x, 3.3, 0), (x, 3.3, 5.6), .1, 'steel'); beam((x, 3.4, 5.5), (x, -3.2, 6.1), .14, .22, 'steel')
    sheet(lambda u, v: ((u-.5)*9.6, 3.6-7.0*v, 5.68+.65*v), 30, 1, 'paint#e8eaec', .06); box(9.6, .1, .4, (0, -3.42, 6.1), 'paint#d03028')
    rail([(-4.4, -3.0, .4), (4.4, -3.0, .4)], .03, 9, .9)
    for i in range(5):
        rod((-3.6+i*1.8, -3.45, 6.4), (-3.6+i*1.8, -3.45, 7.4), .02, 'steel'); sheet(lambda u, v: (-3.6+i*1.8+.6*u, -3.45+.05*math.sin(u*6), 7.0+.38*v), 6, 1, 'cloth'+('#d03028', '#f0c020', '#2f7fd8', '#f0f0ec', '#3fa050')[i], .012)


@asset('city', 'pit-stop-garage', RT, 'race mechanic workshop')
def _():
    box(6, 5, .12, m='concrete#8a8d92'); box(6, .15, 3.2, (0, 2.42, .1), 'white'); [box(.15, 5, 3.2, (s*2.92, 0, .1), 'white') for s in sides()]; box(6.2, 5.4, .25, (0, -.1, 3.3), 'gunmetal'); box(6.0, .2, .7, (0, -2.6, 2.75), 'paint#d03028'); text('PIT 1', .4, (0, -2.72, 2.9), 'white')
    for s in sides():
        box(.4, .08, .5, (s*2.4, -2.7, 2.2), 'black')
    for i in range(3):
        box(1.0, .45, .9, (-1.6+i*1.05, 2.05, .12), 'gloss#d03028', b=.02); [box(.9, .02, .13, (-1.6+i*1.05, 1.82, .2+k*.16), 'gloss#b82620', b=.006) for k in range(5)]; [box(.4, .02, .015, (-1.6+i*1.05, 1.8, .28+k*.16), 'chrome') for k in range(5)]
    box(3.2, .5, .05, (-.55, 2.05, 1.02), 'steel')
    for i in range(3):
        for k in range(3):
            torus(.22, .11, (2.2, 1.5-i*.75, .23+k*.22), 'rubber', seg=20, seg2=8)
            cyl(.13, .16, (2.2, 1.5-i*.75, .15+k*.22), 'gunmetal', seg=16)
    box(1.4, .05, .9, (.6, 2.32, 1.7), 'black'); box(1.3, .02, .8, (.6, 2.29, 1.75), 'glow#6ab8f0*.7'); [cyl(.02, .3+.1*(i % 3), (-2.0+i*.22, 2.3, 1.5), 'chrome') for i in range(6)]
    cyl(.3, .95, (-2.3, .8, .12), 'paint#2f7fd8', b=.02); torus(.305, .02, (-2.3, .8, .55), 'paint#2f7fd8', seg=26, seg2=6); [box(1.8, .2, .05, (0, -.6+y*1.0, 3.22), 'glow#f4f8ff*1.4', b=0) for y in (-1, 0, 1)]; box(3.0, .08, .01, (0, -2.0, .115), 'paint#f0c020', b=0)


@asset('city', 'podium-winners', RT+' team-sports-sim party-minigames', 'trophy ceremony stage')
def _():
    for x, h, c, n in ((0, .9, 'gold', '1'), (-1.15, .62, 'silver', '2'), (1.15, .42, 'bronze', '3')):
        box(1.1, 1.0, h, (x, 0, 0), 'gloss#f0f0ee', b=.02); box(1.14, 1.04, .05, (x, 0, h-.02), c, b=.01); text(n, min(.34, h*.6), (x, -.52, h*.2), c, t=.03)
    box(4.0, .1, 2.2, (0, .85, 0), 'paint#1f3f7a', b=.01); text('WINNER', .32, (0, .78, 1.7), 'gold', t=.03)
    for i in range(18):
        with at(rand(-1.9, 1.9), rand(-.9, .4), .003, (rand(-20, 20), rand(-20, 20), rand(0, 180))):
            box(.06, .03, .003, (0, 0, .01), 'gloss'+pick('#e84a4a', '#f0c83a', '#4a9ae8', '#5ac05a'), b=0)
    with at(0, .05, .93):
        lathe([(0, 0), (.09, 0), (.09, .05), (.03, .08), (.025, .14), (.09, .22), (.13, .38), (.125, .38), (.08, .23), (0, .18)], m='gold', seg=30); [tube([(s*.115, 0, .34), (s*.2, 0, .33), (s*.17, 0, .22), (s*.07, 0, .19)], .012, 'gold', 8) for s in sides()]


@asset('city', 'boost-pad-arrow', RT+' anti-gravity-racer car-soccer', 'speed track power-up')
def _():
    extr(rrect(2.0, 2.6, .2, 4), .08, m='gunmetal', plane='xy', b=.025); extr(rrect(1.75, 2.35, .15, 4), .03, (0, 0, .065), 'gloss#101820', 'xy', b=.008)
    for i in range(3):
        y = .75-i*.72
        extr([(-.7, y+.18), (0, y-.42), (.7, y+.18), (.7, y+.42), (0, y-.14), (-.7, y+.42)], .025, (0, 0, .088), ('glow#ff8a1a*1.6', 'glow#ffb02a*1.4', 'glow#ffe05a*1.3')[i], 'xy', b=0)
    for s in sides():
        box(.08, 2.2, .1, (s*.93, 0, .06), 'glow#ff8a1a*1.5', b=.02)


@asset('city', 'track-loop-ramp', RT+' skate-and-extreme-sports speed-platformer physics-driving', 'stunt jump toy loop')
def _():
    R, w = 2.4, 1.3
    c = 'gloss#f08020'
    P = [(-1.0+0*t, 5.0-t*5.0, .1) for t in np.linspace(0, 1, 6)][:-1]
    P += [(-1.0+2.0*t/TAU, -R*math.sin(t), .1+R*(1-math.cos(t))) for t in np.linspace(0, TAU, 44)]
    P += [(1.0, -t*5.0, .1) for t in np.linspace(.2, 1, 5)]
    P = np.array(P); n = len(P)
    f = lambda k: lambda u, v: tuple(P[int(round(v*(n-1)))]+[(u-.5)*w, 0, 0])
    sheet(f(0), 3, n-1, c, .06)
    for s in sides():
        T = np.gradient(P, axis=0); T /= np.linalg.norm(T, axis=1)[:, None]
        N = np.cross(np.tile([1., 0, 0], (n, 1)), T)
        tube([tuple(p+[s*w/2, 0, 0]-q*.08) for p, q in zip(P, N)], .06, 'gloss#2f6fd0', 7, 0)
    for s in sides():
        for y in (-1.9, 1.9):
            rod((s*2.2, y*1.2, 0), (s*(1.0 if s*y < 0 else 1.0), y*.93, 3.6 if abs(y) else 3), .08, 'steel')
        box(.5, 5.4, .08, (s*2.2, 0, 0), 'gunmetal')
    kerb([(-1.0, 5.2, 0), (-1.0, 5.6, 0)], 1.3)


# ---- siege engines
SG = 'grand-strategy base-building-rts real-time-tactics turn-based-wargame'


def frame_wheels(x, ys, r=.4):
    for i, y in enumerate(ys):
        for s in sides():
            with node(f"wheel_{'l' if s > 0 else 'r'}{i+1}", s*x, y, r):
                cartwheel(r, .12, spokes=8)
        cyl(.05, 2*x, (0, y, r), 'walnut', axis='x')


@asset('military', 'trebuchet-siege', SG, 'medieval catapult weapon castle')
def _():
    o = 'oak'
    for s in sides():
        beam((s*.8, -2.0, .15), (s*.8, 2.6, .15), .22, .26, o); beam((s*.8, -1.1, .25), (s*.62, 0, 3.6), .18, .2, o, (1, 0, 0)); beam((s*.8, 1.3, .25), (s*.62, 0, 3.6), .18, .2, o, (1, 0, 0)); beam((s*.72, -.5, 1.6), (s*.72, .62, 1.6), .1, .14, o); beam((s*1.5, 0, .1), (s*.68, 0, 2.4), .12, .12, o, (0, 1, 0)); cyl(.12, .1, (s*.62, 0, 3.6), 'iron', axis='x')
    for y in (-1.8, 0, 1.4, 2.4):
        beam((-1.6 if y == 0 else -.95, y, .12), (1.6 if y == 0 else .95, y, .12), .2, .18, o)
    cyl(.07, 1.5, (0, 0, 3.6), 'iron', axis='x')
    with node('arm', 0, 0, 3.6, (-52, 0, 0)):
        beam((0, -1.5, 0), (0, 4.2, 0), .2, .24, 'walnut'); [torus(.17, .025, (0, y, 0), 'iron', axis='y', seg=14, seg2=5) for y in (-1.3, -.5, .6, 1.8, 3.2)]
        rod((0, 4.2, 0), (0, 4.4, .05), .03, 'iron')
    a = math.radians(-52)
    c = np.array([0, -1.4*math.cos(a), 3.6-1.4*math.sin(a)])
    tip = np.array([0, 4.3*math.cos(a), 3.6+4.3*math.sin(a)])
    with node('counterweight', *c):
        [beam((s*.2, 0, 0), (s*.42, 0, -.6), .08, .08, 'iron', (0, 1, 0)) for s in sides()]; box(1.0, .9, .8, (0, 0, -1.4), 'walnut'); [box(1.04, .1, .84, (0, y*.3, -1.42), 'iron') for y in sides()]
        [rock(.4, .35, .3, (rand(-.25, .25), rand(-.2, .2), -.62), 'stone', sub=1) for i in range(5)]
    for s in sides():
        rope([tuple(tip), (s*.12, 1.4, .35), (s*.1, -.3, .3)], .02)
    ball(.22, (0, -.35, .42), 'stone'); sheet(lambda u, v: ((u-.5)*.5, -.35+(v-.5)*.6, .27+.35*(u-.5)**2), 5, 4, 'leather', .02)
    cyl(.12, 1.7, (0, 2.3, .55), 'walnut', axis='x'); [box(.12, .3, .5, (s*.72, 2.3, .2), o) for s in sides()]


@asset('military', 'catapult-mangonel', SG, 'medieval siege weapon castle')
def _():
    o = 'oak'
    frame_wheels(.95, (-1.1, 1.1), .42)
    for s in sides():
        beam((s*.65, -1.6, .55), (s*.65, 1.6, .55), .2, .24, o); beam((s*.65, -.55, .65), (s*.65, -.55, 2.0), .18, .18, o, (0, 1, 0)); beam((s*.65, .8, .65), (s*.65, -.5, 1.7), .12, .12, o, (1, 0, 0)); cyl(.22, .08, (s*.79, -.1, .6), 'iron', axis='x')
    for y in (-1.5, 1.5):
        beam((-.75, y, .55), (.75, y, .55), .18, .2, o)
    beam((-.75, -.55, 1.95), (.75, -.55, 1.95), .22, .26, o); box(.6, .1, .22, (0, -.42, 1.86), 'leather'); cyl(.15, 1.2, (0, -.1, .6), 'rope', axis='x')
    with node('arm', 0, -.1, .6, (28, 0, 0)):
        beam((0, -.1, 0), (0, 2.3, 0), .14, .16, 'walnut'); lathe([(0, 0), (.2, .03), (.3, .16), (.28, .17), (.18, .06), (0, .04)], (0, 2.45, .02), 'walnut', 22); ball(.2, (0, 2.45, .24), 'stone', seg=16, rows=11)
    cyl(.09, 1.46, (0, 1.35, .85), 'walnut', axis='x'); [box(.1, .2, .4, (s*.65, 1.35, .65), o) for s in sides()]; rope([(0, 1.35, .95), (0, 1.5, 1.5)], .02); [rod((.68, 1.35, .85), (.68, 1.35+.3*math.cos(a), .85+.3*math.sin(a)), .02, o) for a in (.6, 2.2, 3.7, 5.3)]


@asset('military', 'battering-ram-covered', SG, 'medieval siege weapon castle gate')
def _():
    o = 'oak'
    frame_wheels(1.0, (-1.4, 0, 1.4), .38)
    for s in sides():
        beam((s*.75, -2.0, .5), (s*.75, 2.0, .5), .16, .2, o); [beam((s*.75, y, .5), (s*.75, y, 1.9), .14, .14, o, (0, 1, 0)) for y in (-1.8, 0, 1.8)]; beam((s*.75, -2.0, 1.95), (s*.75, 2.0, 1.95), .14, .16, o)
        for i in range(10):
            y = -2.05+i*.455
            hull([(s*x, y+d, z+t) for x, z in ((1.12, 1.72), (.0, 2.62)) for d in (-.21, .21) for t in (0, .07)], 'wood#7a5a3a')
        for i in range(5):
            hull([(s*x, -1.9+i*.92+d, z+t) for x, z in ((1.05, 1.86), (.12, 2.6)) for d in (-.38, .38) for t in (0, .035)], 'leather#5a3a28')
    [beam((-.75, y, 1.95), (.75, y, 1.95), .14, .14, o) for y in (-1.8, 0, 1.8)]
    with node('ram', 0, 0, 1.15):
        cyl(.2, 4.4, m='bark#6a4a34', axis='y', seg=18); [torus(.21, .03, (0, y, 0), 'iron', axis='y', seg=20, seg2=6) for y in (-1.9, -1.0, 1.0, 1.9)]
        sdf([((0, -2.15, 0), (0, -2.5, 0), .24, .2, '#ffffff'), ((0, -2.5, -.05), (0, -2.72, -.1), .15, .11, '#ffffff')], .05, 34, 'iron')
        for s in sides():
            tube([(s*.14, -2.35, .16), (s*.34, -2.3, .26), (s*.42, -2.45, .06), (s*.3, -2.62, -.02)], [.08, .07, .05, .015], 'iron', 10)
    for y in (-1.0, 1.0):
        for s in sides():
            chain((s*.35, y, 1.9), (s*.15, y, 1.3), .1, .014)


@asset('military', 'siege-tower-wheeled', SG, 'medieval castle assault')
def _():
    o = 'oak'
    frame_wheels(1.35, (-1.0, 1.0), .5)
    H = 6.2
    for x in sides():
        for y in sides():
            beam((x*1.1, y*1.1, .6), (x*.95, y*.95, H), .2, .2, o, (0, 1, 0))
    for k in range(4):
        z = .7+k*1.8
        w = 1.12-.04*k
        planks(2*w, 2*w, .08, 5, (0, 0, z), 'driftwood', along='y')
        if k < 3:
            for s in sides():
                for i in range(7):
                    box(.07, .285, 1.75, (s*(w+.06), -w+.16+i*(2*w-.3)/6, z+.1), 'wood#7a5a3a', b=.008)
            for i in range(7):
                box(.285, .07, 1.75, (-w+.16+i*(2*w-.3)/6, -w-.06, z+.1), 'wood#7a5a3a', b=.008) if k < 2 else None
            [box(.18, .09, .5, (x*.55, -w-.085, z+.7), 'black') for x in sides()] if k < 2 else None
            rod((-.25, w-.2, z+.1), (-.25, w-.5, z+1.9), .03, o); rod((.25, w-.2, z+.1), (.25, w-.5, z+1.9), .03, o); [rod((-.25, w-.2-.3*t, z+.1+1.8*t), (.25, w-.2-.3*t, z+.1+1.8*t), .02, o, seg=6) for t in (.12, .3, .48, .66, .84)]
    with node('bridge', 0, -1.05, 4.35, (-58, 0, 0)):
        for i in range(5):
            box(.32, .07, 1.9, (-.7+i*.35, 0, 0), 'wood#7a5a3a')
        [box(1.8, .1, .12, (0, -.05, z), 'iron') for z in (.3, 1.5)]
    for s in sides():
        chain((s*.8, -1.0, 5.9), (s*.8, -2.45, 5.2), .22, .018)
        for i in range(4):
            box(.08, .34, .6 if i % 2 else .4, (s*1.0, -.8+i*.53, H-.05), 'wood#7a5a3a')
            box(.34, .08, .6 if i % 2 else .4, (-.8+i*.53, s*1.0, H-.05), 'wood#7a5a3a')
    rod((0, .9, H), (0, .9, H+1.5), .03, o); sheet(lambda u, v: (.04+.9*u, .9+.08*math.sin(u*7), H+.8+.6*v*(1-.5*u)+.15*u), 8, 1, 'cloth#a82a2a', .015)


@asset('military', 'ballista-field', SG, 'medieval siege crossbow bolt')
def _():
    o = 'oak'
    frame_wheels(.75, (.35,), .5)
    beam((0, -.4, .5), (0, 1.9, .08), .2, .2, o); beam((-.5, .35, .62), (.5, .35, .62), .2, .2, o); beam((0, .2, .6), (0, .2, 1.05), .22, .22, o, (0, 1, 0))
    with node('bow', 0, .2, 1.1, (-10, 0, 0)):
        beam((0, -1.0, 0), (0, 1.3, 0), .2, .16, 'walnut'); box(.05, 2.2, .02, (0, .12, .085), 'iron'); box(.9, .14, .5, (0, -.75, -.2), o); [cyl(.09, .56, (s*.34, -.75, -.23), 'rope') for s in sides()]; [box(.24, .2, .04, (s*.34, -.75, z), 'iron') for s in sides() for z in (-.25, .3)]
        for s in sides():
            tube([(s*.34, -.75, .06), (s*.8, -.72, .06), (s*1.25, -.5, .06)], [.06, .05, .03], 'walnut', 9); rod((s*1.25, -.5, .06), (0, .7, .11), .01, 'rope')
        rod((0, .7, .12), (0, -1.3, .12), .025, 'pine'); rod((0, -1.3, .12), (0, -1.58, .12), .055, 'iron', .002, 8); [box(.012, .3, .1, (0, .52, .12), 'cloth#a82a2a', rot=(0, a, 0)) for a in (0, 120, 240)]
        cyl(.07, .5, (0, 1.2, .02), 'iron', axis='x'); [rod((s*.27, 1.2, .02), (s*.27, 1.2+.2*math.cos(a), .02+.2*math.sin(a)), .014, o) for s in sides() for a in (.4, 2.0, 3.6, 5.1)]
    for i in range(4):
        rod((.95+i*.08, .9, .04), (.95+i*.08, -.6, .04), .02, 'pine'); rod((.95+i*.08, -.6, .04), (.95+i*.08, -.8, .04), .035, 'iron', .002, 8)


@asset('military', 'cannonball-pyramid', SG+' naval-combat', 'ammunition stack pirate')
def _():
    box(1.0, 1.0, .06, m='oak'); [box(1.04, .06, .12, (0, s*.49, 0), 'walnut') for s in sides()]; [box(.06, 1.04, .12, (s*.49, 0, 0), 'walnut') for s in sides()]
    r = .11
    for k in range(4):
        for i in range(4-k):
            for j in range(4-k):
                ball(r, ((i-(3-k)/2)*2*r, (j-(3-k)/2)*2*r, .06+r+k*r*1.414), 'blackiron', seg=18, rows=12)


@asset('military', 'palisade-wall-gate', SG+' survival-crafting tower-defense', 'wooden fort defence stakes')
def _():
    for i in range(23):
        x = -3.3+i*.3
        if abs(x) < 1.2:
            continue
        h = 2.6+rand(-.12, .12)
        cyl(.15, h, (x, 0, 0), 'bark#7a5a3c', seg=10); lathe([(.15, 0), (.0, .35)], (x, 0, h), 'pine', 10)
    for s in sides():
        for z in (.8, 1.9):
            beam((s*3.4, .18, z), (s*1.2, .18, z), .12, .1, 'walnut')
        cyl(.2, 3.63, (s*1.3, 0, -.03), 'bark#6a4a30', seg=12); lathe([(.2, 0), (0, .4)], (s*1.3, 0, 3.6), 'pine', 12)
        with node('gate_l' if s > 0 else 'gate_r', s*1.08, 0, .1):
            for i in range(4):
                box(.25, .1, 2.4, (-s*(.13+i*.26), 0, 0), 'wood#7a5a3a')
            [box(1.0, .05, .12, (-s*.52, -.07, z), 'iron') for z in (.35, 1.9)]
            torus(.07, .012, (-s*.9, -.1, 1.2), 'iron', axis='y', seg=18, seg2=6)
    beam((-1.6, 0, 3.1), (1.6, 0, 3.1), .2, .24, 'walnut'); [rod((x, -.25-.0, .0), (x*1.02, -1.2, 1.1), .06, 'bark#7a5a3c', .01, 8) for x in (-3.0, -2.4, -1.8, 1.8, 2.4, 3.0)]
    sdf([((0, -.18, 3.2), None, (.14, .16, .15), 0, '#ffffff'), ((0, -.26, 3.08), None, (.08, .09, .08), 0, '#ffffff')], .04, 32, 'bone'); [ball(.035, (s*.055, -.33, 3.22), 'black', seg=9, rows=6) for s in sides()]


@asset('military', 'weapon-rack-stocked', SG+' '+RPG, 'armoury swords spears shield')
def _():
    o = 'walnut'
    for s in sides():
        box(.1, .1, 1.5, (s*.9, 0, 0), o); box(.12, .7, .08, (s*.9, 0, 0), o)
    [box(1.9, .1, .1, (0, 0, z), o) for z in (.35, 1.2)]; box(1.9, .3, .05, (0, -.1, .08), o)
    for i in range(4):
        x = -.72+i*.2
        with at(x, -.13, .13, (-5, 0, 0)):
            if i < 2:
                rod((0, 0, 0), (0, 0, 1.85), .016, 'oak'); extr([(-.05, 0), (.05, 0), (0, .28)], .015, (0, 0, 1.85), 'steel')
            else:
                rod((0, 0, 0), (0, 0, 1.4), .018, 'oak'); extr(spline([(0, 0), (.22, -.06), (.24, .26), (0, .16)], 4, True), .02, (0, 0, 1.12), 'steel')
    for i in range(3):
        with at(.2+i*.2, -.12, .16, (-5, 0, 0)):
            loft([[(-w, 0, z), (0, -.007, z), (w, 0, z), (0, .007, z)] for w, z in ((.002, 0), (.028, .1), (.034, .85))], 'steel', soft=10); box(.22, .03, .03, (0, 0, .85), 'brass'); cyl(.015, .15, (0, 0, .88), 'leather'); ball(.025, (0, 0, 1.05), 'brass')
    with at(.78, -.24, .45, (-12, 0, 0)):
        lathe([(0, .07), (.1, .06), (.28, .015), (.28, 0), (0, .03)], m='paint#a82a2a', rot=(90, 0, 0), seg=32); torus(.28, .014, (0, 0, 0), 'iron', axis='y', seg=34, seg2=6); ball(.06, (0, -.06, 0), 'brass', s=(1, .7, 1))


@asset('military', 'ammunition-wagon', SG+' open-world-rpg', 'supply cart war')
def _():
    frame_wheels(.85, (-.9, .9), .45)
    planks(1.4, 2.6, .07, 7, (0, 0, .75), 'oak', along='y')
    for s in sides():
        for k in range(3):
            box(.05, 2.6, .16, (s*.7, 0, .84+k*.19), 'wood#7a5a3a')
        [box(.08, .08, .7, (s*.75, y, .72), 'walnut') for y in (-1.1, 0, 1.1)]
        box(1.4, .05, .5, (0, s*1.28, .84), 'wood#7a5a3a')
    beam((0, -1.3, .6), (0, -2.8, .5), .1, .12, 'walnut'); beam((-.5, -2.7, .55), (.5, -2.7, .55), .07, .08, 'walnut')
    for i in range(2):
        with at(-.3+i*.6, -.8, .82):
            lathe([(0, 0), (.2, 0), (.25, .3), (.2, .6), (0, .6)], m='oak', seg=20); [torus(r, .012, (0, 0, z), 'iron', seg=20, seg2=5) for r, z in ((.225, .12), (.225, .48))]
    for i in range(3):
        for j in range(3):
            ball(.13, (-.3+i*.28, .1+j*.27, .95), 'blackiron', seg=14, rows=10)
    for i in range(2):
        for j in range(2):
            ball(.13, (-.16+i*.28, .23+j*.27, 1.14), 'blackiron', seg=14, rows=10)
    box(.9, .32, .4, (0, 1.05, .83), 'pine', b=.01); [rod((-.35+i*.1, .95+.03*(i % 2), 1.2), (-.38+i*.11, .9, 1.75), .012, 'oak') for i in range(8)]; [box(.012, .05, .14, (-.38+i*.11, .9, 1.62), 'cloth#e8e0c8', b=0) for i in range(8)]


@asset('military', 'war-banner-standard', SG+' '+RPG, 'flag heraldry army')
def _():
    lathe([(0, 0), (.3, 0), (.2, .12), (.06, .18), (0, .18)], m='stone', seg=20); rod((0, 0, .1), (0, 0, 3.4), .032, 'walnut'); rod((-.62, 0, 3.05), (.62, 0, 3.05), .024, 'walnut'); [ball(.045, (s*.64, 0, 3.05), 'gold') for s in sides()]; lathe([(.03, 0), (.06, .04), (.03, .1), (.07, .18), (0, .42)], (0, 0, 3.38), 'gold', 6)
    f = lambda y0: lambda u, v: ((u-.5)*1.1, -.05+y0+.05*math.sin(u*9+v*3)*v, 3.02-1.75*v-(.25*(1-abs(2*u-1)) if v > .99 else 0))
    sheet(f(0), 20, 14, 'cloth#8a1f2a', .012)
    with at(0, -.1, 2.35):
        extr([(-.05, -.55), (.05, -.55), (.05, .45), (-.05, .45)], .05, m='cloth#e8c050', b=.004); extr([(-.35, .05), (.35, .05), (.35, .16), (-.35, .16)], .051, m='cloth#e8c050', b=.004)
        for s in sides():
            extr(star(4, .09, .04), .05, (s*.26, 0, -.25), 'cloth#e8c050', b=.004)
    [rope([(s*.6, 0, 3.0), (s*.62, -.02, 2.7), (s*.6, 0, 2.55)], .012) for s in sides()]; [lathe([(0, 0), (.02, 0), (.035, -.15), (0, -.15)], (s*.6, 0, 2.55), 'cloth#e8c050', 10) for s in sides()]


# ---- industry
ID = 'factory-automation tycoon city-builder job-simulator'


@asset('buildings', 'warehouse-corrugated', ID, 'storage depot factory')
def _():
    w = 'paint#5a7a8a'
    box(9, 7, .2, m='concrete'); box(8.4, 6.4, 3.6, (0, 0, .2), w)
    for i in range(42):
        for s in sides():
            box(.1, .06, 3.6, (-4.1+i*.2, s*3.22, .2), w, b=0)
    for i in range(32):
        for s in sides():
            box(.06, .1, 3.6, (s*4.22, -3.1+i*.2, .2), w, b=0)
    gable(8.4, 6.4, 1.2, (0, 0, 3.8), 'paint#c8ccce', w, .2, .1)
    for x in (-2.4, .2):
        box(2.1, .1, 2.7, (x, -3.26, .2), 'gunmetal'); [box(1.9, .06, .27, (x, -3.32, .24+i*.29), 'paint#d8a030', b=.01) for i in range(9)]
    with at(2.9, -3.26, .2):
        door(.95, 2.1, m='paint#4a5a64', frame='gunmetal', panels=0)
    text('DEPOT', .5, (-.9, -3.32, 3.1), 'white'); [cyl(.3, .4, (x, 0, 4.85), 'steel') for x in (-2, 2)]
    box(1.2, 1.0, .12, (2.6, -4.3, 0), 'oak'); [box(.5, .45, .45, (2.35+i*.5, -4.3+(.0), .12), 'paper#b08a5c') for i in range(2)]; box(.5, .45, .45, (2.6, -4.3, .575), 'paper#b08a5c')


@asset('buildings', 'oil-pumpjack', ID, 'nodding donkey well petroleum')
def _():
    m, r = 'paint#c8402a', 'paint#22262a'
    box(1.6, 6.4, .25, (0, .6, 0), 'concrete')
    for s in sides():
        beam((s*.6, -.7, .25), (s*.12, 0, 3.4), .12, .16, m, (0, 1, 0)); beam((s*.6, .8, .25), (s*.12, 0, 3.4), .12, .16, m, (0, 1, 0)); beam((s*.35, -.35, 1.6), (s*.35, .42, 1.6), .07, .1, m)
    with node('beam', 0, 0, 3.5, (6, 0, 0)):
        box(.22, 5.4, .38, (0, .1, -.05), m, b=.01); cyl(.12, .5, m='steel', axis='x')
        extr([(-2.4, -.9), (-2.9, -.75), (-3.12, 0), (-3.0, .7), (-2.55, 1.15), (-2.4, .6)][::-1], .3, m=m, plane='yz', b=.02)
    [rod((s*.08, -3.12, 3.7), (s*.05, -3.12, 1.7), .015, 'steel') for s in sides()]; box(.3, .12, .08, (0, -3.12, 1.65), 'steel'); cyl(.03, 1.3, (0, -3.12, .4), 'steel'); cyl(.14, .5, (0, -3.12, 0), 'gunmetal'); cyl(.2, .1, (0, -3.12, .5), 'gunmetal'); tube([(0, -3.12, .25), (.5, -3.12, .25), (.7, -2.6, .15), (.7, -1.0, .15)], .06, 'gunmetal', 9)
    box(.7, 1.0, .9, (0, 2.6, .25), r, b=.03)
    with node('crank', 0, 2.55, 1.2, (40, 0, 0)):
        for s in sides():
            extr([(-.18, -.3), (.18, -.3), (.18, .8), (-.18, .8)], .1, (s*.45, 0, 0), m, 'yz'); extr([(-.45, .5), (.45, .5), (.3, 1.2), (-.3, 1.2)], .2, (s*.55, 0, 0), r, 'yz', b=.03); cyl(.05, .3, (s*.4, 0, -.2), 'steel', axis='x')
        cyl(.1, 1.2, m='steel', axis='x')
    [rod((s*.3, 2.6, 1.05), (s*.2, 2.72, 3.75), .05, m) for s in sides()]; cyl(.05, .6, (0, 2.72, 3.75), 'steel', axis='x'); cyl(.35, .8, (0, 3.6, .7), 'paint#3a6a8a', axis='x'); box(.6, .5, .3, (0, 3.6, .25), r)


@asset('buildings', 'cooling-tower-plant', ID, 'nuclear power station')
def _():
    lathe([(2.95, .6), (2.5, 2.0), (2.05, 4.0), (1.95, 5.2), (2.1, 6.6), (2.15, 6.8), (2.02, 6.8), (1.85, 5.2), (1.95, 4.0), (2.4, 2.0), (2.8, .65)], m='concrete#c8c8c4', seg=44, sm=2)
    for i in range(20):
        a, b = i*TAU/20, (i+.5)*TAU/20
        for q in (b, b-TAU/20):
            rod((3.2*math.cos(a), 3.2*math.sin(a), 0), (2.85*math.cos(q), 2.85*math.sin(q), .68), .06, 'concrete', seg=6)
    cyl(3.5, .12, m='concrete', seg=44); torus(2.12, .07, (0, 0, 6.35), 'paint#d03028', seg=44, seg2=7); blob(1.0, (0, .1, 7.3), 'cloth#f4f6f8', (1.6, 1.5, .8), n=.2, sub=3); blob(.8, (.8, .3, 8.2), 'cloth#f4f6f8', (1.5, 1.3, .8), n=.2, sub=3)
    box(2.4, 1.8, 1.53, (3.6, -2.4, -.03), 'paint#d8dad8'); box(2.5, 1.9, .12, (3.6, -2.4, 1.5), 'gunmetal'); [window(.4, .5, (2.8+i*.55, -3.31, .7)) for i in range(4)]; tube([(3.6, -1.5, .5), (3.4, -.6, .5), (2.6, -.3, .5)], .18, 'steel', 12)


@asset('buildings', 'storage-tank-farm', ID, 'oil silo fuel refinery')
def _():
    box(9, 6, .12, m='concrete')
    for k, (x, y, r, h, c) in enumerate(((-2.4, .8, 1.7, 2.6, 'white'), (1.4, 1.1, 1.4, 3.2, 'paint#c8ccc8'), (3.4, -.9, .8, 2.2, 'paint#d8a030'))):
        with at(x, y, .12):
            cyl(r, h, m=c, seg=40); lathe([(r, 0), (r*.6, .22), (0, .32)], (0, 0, h), c, 40); [torus(r+.01, .025, (0, 0, z), 'steel', seg=40, seg2=5) for z in (h*.33, h*.66, h)]
            tube([(r*1.09*math.cos(t), r*1.09*math.sin(t), h*(t+2.4)/2.9) for t in np.linspace(-2.4, .5, 14)], .05, 'gunmetal', 6, 0) if k < 2 else None
            [box(.35, .2, .04, (r*1.1*math.cos(t), r*1.1*math.sin(t), h*(t+2.4)/2.9-.02), 'steel', (0, 0, math.degrees(t)), b=0) for t in np.linspace(-2.35, .45, int(h*6))] if k < 2 else None
    for y, z, c in ((-1.6, .4, 'paint#d8a030'), (-1.95, .4, 'steel'), (-1.6, .75, 'paint#3f8a5a')):
        tube([(-4.0, y, z), (4.0, y, z)], .1, c, 12, 0); [torus(.12, .03, (x, y, z), 'gunmetal', axis='x', seg=16, seg2=6) for x in (-2.8, 0, 2.6)]
    [box(.1, .7, .7, (x, -1.75, .1), 'gunmetal') for x in (-3.4, -1.0, 1.4, 3.7)]; tube([(-2.4, -.85, .4), (-2.4, -1.6, .4)], .1, 'steel', 12, 0); tube([(1.4, -.3, .4), (1.4, -1.2, .4), (1.4, -1.6, .72)], .1, 'paint#3f8a5a', 12, 3); torus(.18, .03, (0, -1.6, 1.05), 'gloss#d03028'); rod((0, -1.6, .75), (0, -1.6, 1.05), .03, 'steel')
    rail([(-4.4, -2.8, .1), (4.4, -2.8, .1), (4.4, 2.8, .1), (-4.4, 2.8, .1), (-4.4, -2.8, .1)], .025, 22, .8)


@asset('buildings', 'wind-turbine-modern', ID, 'renewable energy power')
def _():
    lathe([(0, 0), (.9, 0), (.85, .25), (0, .25)], m='concrete', seg=30); lathe([(.32, .2), (.17, 8.4), (0, 8.4)], m='white', seg=28); box(.24, .05, .6, (0, -.31, .25), 'paint#8a9298')
    loft([[(x*a, y, 8.6+z*b) for x, z in rrect(2, 2, .6, 4)] for y, a, b in ((-.6, .22, .22), (-.3, .28, .28), (.6, .27, .28), (1.2, .18, .2))], 'white', soft=50)
    with node('rotor', 0, -.65, 8.6):
        lathe([(.24, 0), (.2, .22), (0, .38)], m='white', rot=(90, 0, 0), seg=24)
        for i in ring(3, 0, 90, 'y'):
            loft([[(x, p*c*math.cos(t)-q*c*math.sin(t), p*c*math.sin(t)+q*c*math.cos(t)) for p, q in ((-.35, 0), (-.2, .09), (.15, .09), (.65, 0), (.15, -.06), (-.2, -.07))] for x, c, t in ((.15, .18, 1.0), (.7, .42, .8), (1.5, .4, .5), (3.0, .26, .25), (4.6, .1, .1))], 'white', soft=50, sm=2); None
    ball(.05, (0, .8, 8.92), 'glow#ff3a2a*1.6')


@asset('buildings', 'water-tower-steel', ID+' '+CITY, 'tank town rooftop')
def _():
    m = 'paint#8aa8b4'
    for i in ring(6, 0, 0):
        beam((1.7, 0, 0), (1.25, 0, 5.2), .14, .14, 'steel', (0, 1, 0)); box(.4, .4, .15, (1.7, 0, 0), 'concrete')
    for z, r in ((1.7, 1.55), (3.5, 1.4)):
        P = [(r*math.cos(i*TAU/6), r*math.sin(i*TAU/6), z) for i in range(6)]
        [rod(a, b, .04, 'steel') for a, b in zip(P, P[1:]+P[:1])]
        [rod(a, (b[0]*.97, b[1]*.97, z+1.6), .018, 'steel', seg=5) for a, b in zip(P, P[1:]+P[:1])]
    lathe([(0, 4.5), (.9, 4.75), (1.6, 5.3), (1.75, 5.9), (1.75, 7.6), (1.68, 7.75), (.9, 8.4), (0, 8.65)], m=m, seg=40); torus(1.9, .03, (0, 0, 6.2), 'steel', seg=40, seg2=6); extr(circ(1.95, 40), .06, (0, 0, 5.3), 'steel', 'xy', b=0, holes=[circ(1.55, 40)]); [rod((1.9*math.cos(a), 1.9*math.sin(a), 5.35), (1.9*math.cos(a), 1.9*math.sin(a), 6.2), .02, 'steel', seg=5) for a in np.arange(20)*TAU/20]
    cyl(.16, 4.6, m=m); ball(.12, (0, 0, 8.7), 'paint#d03028')
    [rod((s*.16, -1.86, 0), (s*.16, -1.86, 5.4), .025, 'steel') for s in sides()]; [rod((-.16, -1.86, .3+i*.3), (.16, -1.86, .3+i*.3), .016, 'steel', seg=5) for i in range(17)]
    text('H2O', .6, (0, -1.78, 6.5), 'white', t=.14)


@asset('tools', 'conveyor-belt-section', ID, 'factory automation machine')
def _():
    for s in sides():
        box(.06, 2.4, .16, (s*.4, 0, .6), 'paint#d8a030', b=.01); [box(.07, .07, .62, (s*.38, y, 0), 'gunmetal') for y in (-.9, .9)]
    [box(.76, .06, .06, (0, y, .2), 'gunmetal') for y in (-.9, .9)]
    o = [(y, .72) for y in np.linspace(-1.12, 1.12, 20)]+[(1.12+.07*math.sin(t), .65+.07*math.cos(t)) for t in np.linspace(.3, 2.8, 6)]+[(y, .58) for y in np.linspace(1.12, -1.12, 12)]+[(-1.12-.07*math.sin(t), .65-.07*math.cos(t)) for t in np.linspace(.3, 2.8, 6)]
    extr(o[::-1], .7, m='rubber', plane='yz', b=0); [cyl(.045, .8, (0, -1.0+i*.25, .65), 'steel', axis='x') for i in range(9)]
    [box(.68, .02, .012, (0, -1.05+i*.21, .717), 'black', b=0) for i in range(11)]
    for i, (y, c) in enumerate(((-.7, 'paper#b08a5c'), (0, 'paint#3f8fd0'), (.65, 'paper#b08a5c'))):
        box(.36, .32, .28, (0, y, .728), c, (0, 0, i*8-8), b=.008); box(.05, .325, .283, (0, y, .7285), 'paper#e0c080', (0, 0, i*8-8), b=0) if i != 1 else None
    box(.2, .3, .22, (.52, .7, .5), 'paint#3f6a8a', b=.02); cyl(.03, .02, (.52, .6, .72), 'glow#4ae06a*1.3'); cyl(.03, .02, (.52, .72, .72), 'gloss#d03028')


@asset('tools', 'robot-arm-industrial', ID+' mech-combat', 'welding factory machine')
def _():
    o, d = 'paint#e87a20', 'gunmetal'
    cyl(.5, .1, m=d, seg=32); cyl(.38, .25, (0, 0, .1), o, seg=32, b=.02)
    with node('base', 0, 0, .35):
        box(.5, .55, .35, m=o, b=.05); cyl(.24, .62, (0, -.05, .35), d, axis='x', seg=26)
        with node('upper_arm', 0, -.05, .35, (12, 0, 0)):
            extr(spline([(-.2, 0), (0, -.2), (.2, 0), (.13, 1.1), (0, 1.25), (-.13, 1.1)], 3, True), .3, m=o, plane='yz', b=.04); cyl(.17, .52, (0, 0, 1.1), d, axis='x', seg=24)
            with node('forearm', 0, 0, 1.1, (-100, 0, 0)):
                box(.32, .36, .4, (0, 0, -.18), o, b=.05); lathe([(.15, .15), (.11, .95), (0, .95)], m=o, seg=22); cyl(.1, .3, (0, 0, 1.02), d, axis='x')
                with node('tool', 0, 0, 1.02, (-65, 0, 0)):
                    cyl(.07, .2, m=o); cyl(.09, .04, (0, 0, .2), 'steel'); box(.3, .1, .08, (0, 0, .24), d, b=.01)
                    for s in sides():
                        extr([(s*.13-.025, .3), (s*.13+.025, .3), (s*.13+.025, .45), (s*.06+.02, .56), (s*.06-.02, .56), (s*.13-.025, .43)], .07, m='steel', b=.006)
    tube([(.2, .2, .5), (.32, .3, 1.0), (.26, .0, 1.5), (.2, -.4, 1.7)], .03, 'rubber', 8)


@asset('tools', 'generator-diesel-portable', ID+' survival-crafting', 'power engine machine')
def _():
    r = 'paint#d03028'
    for s in sides():
        tube([(s*.3, -.42, .06), (s*.3, .42, .06), (s*.3, .45, .62), (s*.3, -.45, .62)], .018, 'black', 9, 4, True); cyl(.09, .06, (s*.35, .3, .09), 'rubber', axis='x', seg=22)
    [rod((-.3, y, .62), (.3, y, .62), .018, 'black') for y in (-.42, .42)]; [rod((-.3, y, .06), (.3, y, .06), .018, 'black') for y in (-.3, .3)]
    box(.46, .7, .2, (0, 0, .42), r, b=.05); cyl(.035, .03, (0, 0, .62), 'black'); box(.36, .3, .3, (0, .18, .1), 'gunmetal', b=.02); [box(.38, .012, .26, (0, .06+i*.035, .12), 'steel', b=0) for i in range(7)]; cyl(.14, .3, (0, -.16, .25), 'gunmetal', axis='y'); cyl(.06, .16, (.2, .34, .3), 'chrome', axis='y')
    box(.4, .05, .26, (0, -.38, .13), 'plastic#2a2d32', b=.01); [cyl(.035, .012, (-.1+i*.1, -.41, .2), 'black', axis='y') for i in range(3)]; [torus(.036, .006, (-.1+i*.1, -.412, .2), 'steel', axis='y', seg=18, seg2=5) for i in range(3)]; cyl(.03, .012, (-.1, -.41, .32), 'white', axis='y'); box(.05, .015, .05, (.05, -.41, .3), 'gloss#d03028', b=.004); cyl(.012, .012, (.13, -.41, .32), 'glow#4ae06a*1.4', axis='y')


@asset('tools', 'pallet-jack-loaded', ID, 'warehouse pump truck boxes')
def _():
    for s in sides():
        box(.15, 1.15, .05, (s*.18, .1, .09), 'paint#d8a030', b=.012); cyl(.04, .1, (s*.18, .58, .04), 'plastic#d8d4c8', axis='x')
    box(.52, .22, .3, (0, -.58, .1), 'paint#d8a030', b=.03); [cyl(.09, .05, (s*.06, -.7, .09), 'rubber', axis='x', seg=22) for s in sides()]; cyl(.06, .2, (0, -.68, .25), 'steel')
    with node('handle', 0, -.72, .35, (18, 0, 0)):
        rod((0, 0, 0), (0, 0, .7), .022, 'paint#d8a030'); tube([(0, 0, .7), (-.14, 0, .78), (-.14, 0, .95), (.14, 0, .95), (.14, 0, .78)], .018, 'black', 9, 3, True); rod((0, 0, .75), (0, -.0, .9), .01, 'steel')
    for i in range(7):
        box(.95, .1, .022, (0, -.36+i*.155, .26), 'pine', b=.003)
    for x in (-.42, 0, .42):
        [box(.09, .1, .09, (x, y, .17), 'pine', b=.003) for y in (-.35, .1, .56)]; box(.1, 1.02, .02, (x, .1, .145), 'pine', b=.003)
    for k in range(2):
        for i in range(2):
            for j in range(2):
                with at((i-.5)*.45, .1+(j-.5)*.48, .285+k*.33, (0, 0, rand(-2, 2))):
                    box(.43, .46, .32, m='paper#b08a5c', b=.006); box(.06, .464, .324, (0, 0, -.001), 'paper#dcbc84', b=0); box(.1, .003, .07, (-.12, -.2315, .18), 'white', b=0)


# ---- reptiles, amphibians and fish
RP = 'open-world-adventure survival-crafting tycoon virtual-pet'


@asset('creatures', 'crocodile-green', RP+' fishing', 'reptile alligator swamp')
def _():
    c, b = '#55693a', '#c0b880'
    P = [((0, .7, .3), (0, -.6, .32), .27, .27, c), ((0, .6, .2), (0, -.6, .2), .24, .24, b), ((0, -.6, .34), (0, -1.0, .36), .22, .19, c), ((0, -1.0, .37), (0, -1.25, .36), .19, .14, c), ((0, -1.25, .34), (0, -1.85, .3), .12, .085, c), ((0, -1.1, .24), (0, -1.8, .22), .11, .07, b), ((0, .7, .3), (0, 1.7, .22), .23, .11, c), ((0, 1.7, .22), (.25, 2.5, .14), .11, .02, c)]
    for s in sides():
        for y, d in ((-.5, -.12), (.6, .1)):
            P += [((s*.2, y, .28), (s*.48, y+d*.4, .24), .1, .07, c), ((s*.48, y+d*.4, .24), (s*.52, y+d, .05), .06, .05, c), ((s*.52, y+d, .045), (s*.56, y+d-.12, .03), .05, .035, c)]
        P += [((s*.1, -1.05, .53), None, (.055, .07, .05), 0, c), ((s*.045, -1.84, .37), None, (.03, .035, .025), 0, c)]
    V = sdf(P, .06, 80, 'scale#ffffff'); eyes(flank(V, -1.09, .55), -1.09, .55, .032, 'gem#e8c020')
    for i in range(17):
        y = -.55+i*.17
        z = np.interp(y, [-.55, .7, 1.7, 2.5], [.59, .57, .34, .17])
        for x in ((-.12, 0, .12) if y < .9 else (-.05, .05) if y < 1.7 else (0,)):
            extr([(-.055, 0), (.06, 0), (.045, .075)], .025, (x+(max(0, y-1.7)*.3), y, z-.02-abs(x)*.12), 'scale#3f5028', 'yz', b=.004)
    for s in sides():
        for i in range(9):
            t = i/8
            rod((s*(.115-.035*t), -1.28-.55*t, .285-.01*t), (s*(.12-.035*t), -1.29-.55*t, .22-.01*t), .013, 'bone#f4eed8', .001, 5)


@asset('creatures', 'cobra-king-raised', RP+' '+RPG, 'snake reptile venom')
def _():
    q = spline([(.55*math.cos(t)*(1-t/22), .5*math.sin(t)*(1-t/22), .07+.055*t/6) for t in np.linspace(0, 10.5, 18)]+[(-.1, .15, .3), (0, .1, .6), (0, .02, .95), (0, -.08, 1.18)], 4)
    n = len(q)
    r = np.interp(np.linspace(0, 1, n), [0, .15, .7, .9, 1], [.012, .06, .085, .065, .06])
    tube(q, list(r), 'scale#5a5a34', 12, 0)
    loft([[(w*math.cos(a), y+(.03*math.sin(a)-.05*abs(math.cos(a))**2*k), z) for a in np.arange(18)*TAU/18] for z, w, y, k in ((.55, .06, .1, 0), (.7, .13, .08, .6), (.88, .2, .03, 1), (1.02, .19, -.03, 1), (1.14, .1, -.07, .5), (1.2, .06, -.09, 0))], 'scale#6a6a3a', sm=3)
    for i in range(7):
        z = .62+i*.075
        w = np.interp(z, [.55, .88, 1.14], [.05, .1, .06])
        y = np.interp(z, [.55, .7, .88, 1.02, 1.14], [.1, .08, .03, -.03, -.07])
        box(w*1.5, .02, .055, (0, y-.032, z), 'scale#d8c890', b=.008)
    V = sdf([((0, -.08, 1.22), (0, -.22, 1.24), .075, .06, '#6a6a3a'), ((0, -.22, 1.24), (0, -.31, 1.22), .055, .04, '#6a6a3a'), ((0, -.2, 1.19), (0, -.29, 1.185), .045, .03, '#d8c890')], .03, 40, 'scale#ffffff'); eyes(flank(V, -.24, 1.265), -.24, 1.265, .014, 'gem#e84a1a')
    tube([(0, -.34, 1.2), (0, -.42, 1.2)], .005, 'gloss#c02a3a', 6, 0); [rod((0, -.42, 1.2), (s*.022, -.47, 1.205), .004, 'gloss#c02a3a', .001, 5) for s in sides()]


@asset('creatures', 'tortoise-giant', RP, 'turtle shell reptile slow')
def _():
    c = '#7a7a5a'
    P = [((0, .3, .3), (0, -.3, .3), .34, .34, c), ((0, -.5, .34), (0, -.8, .55), .11, .09, c), ((0, -.82, .58), (0, -.95, .57), .1, .075, c), ((0, .6, .25), (0, .78, .15), .06, .015, c)]
    for s in sides():
        P += [((s*.34, -.38, .3), (s*.44, -.45, .1), .14, .11, c), ((s*.34, .38, .3), (s*.42, .45, .1), .14, .12, c)]
    sdf(P, .05, 60, 'scale#ffffff'); eyes(.078, -.9, .62, .018, 'black')
    lathe([(.6, 0), (.66, .05), (.62, .1), (.5, .32), (.28, .5), (0, .56)], (0, 0, .27), 'scale#5a4a2a', 40, sm=2)
    def hexa(p, r, n):
        with at(*p[:3], rot=p[3]):
            extr(circ(r, 6), .035, m='scale#8a7238', plane='xy', b=.012); extr(circ(r*.62, 6), .046, (0, 0, .004), m='scale#a88a48', plane='xy', b=.012); extr(circ(r*.25, 6), .052, (0, 0, .008), m='scale#5a4a2a', plane='xy', b=.01)
    hexa((0, 0, .815, (0, 0, 0)), .19, 6)
    for i in range(6):
        a = i*60+30
        q = math.radians(a)
        hexa((.33*math.cos(q), .33*math.sin(q), .7, (-33*math.sin(q), 33*math.cos(q), 0)), .17, 6)
    for i in range(11):
        q = i*TAU/11
        hexa((.565*math.cos(q), .565*math.sin(q), .465, (-60*math.sin(q), 60*math.cos(q), 0)), .13, 6)
    for s in sides():
        for y, yy in ((-.45, -.56), (.45, .36)):
            [ball(.022, (s*(.4+i*.045), yy-.0, .03), 'bone', seg=8, rows=6) for i in range(3)]


@asset('creatures', 'chameleon-on-branch', RP, 'lizard reptile rainbow jungle')
def _():
    tube([(0, .95, .3), (0, .3, .36), (0, -.4, .34), (.06, -.95, .42)], [.05, .06, .055, .035], 'bark', 10); [leaf(.22, .11, (.06, -.9+.25*i, .42-.02*i), 'leaf#4a9a3a', (0, -20, i*110), t=.003) for i in range(4)]
    c = '#4ab05a'
    P = [((0, .2, .62), (0, -.15, .66), .12, .14, c), ((0, -.2, .7), (0, -.38, .74), .1, .09, c), ((0, -.42, .74), (0, -.58, .7), .09, .035, c), ((0, -.36, .82), (0, -.26, .92), .06, .02, '#e8a030')]
    for s in sides():
        for y in (-.14, .18):
            P += [((s*.08, y, .58), (s*.15, y-.02, .5), .035, .028, c), ((s*.15, y-.02, .5), (s*.05, y-.02, .42), .027, .025, c)]
        P += [((s*.085, -.44, .78), None, (.045, .045, .045), 0, '#e0d060')]
    sdf(P, .035, 72, 'scale#ffffff')
    [ball(.016, (s*.128, -.46, .785), 'black', seg=9, rows=7) for s in sides()]
    t = np.linspace(0, 11.5, 60)
    tube([(0, .3+.0, .6), (0, .42, .58)]+[(0, .52+.16*math.sin(a)*math.exp(-a*.12), .4+.17*math.cos(a)*math.exp(-a*.12)) for a in t], list(np.linspace(.07, .012, 62)), 'scale#3a9a7a', 9, 0)
    for i in range(7):
        y = -.22+i*.08
        for s in sides():
            ball(.03, (s*(.128-.012*abs(i-2)), y, .64+.03*(i % 2)), 'scale'+('#e8a030', '#3f8fd0', '#e06a4a')[i % 3], s=(.3, .7, 1.5), seg=9, rows=7)
    [rod((0, -.2+i*.055, .8-.012*i), (0, -.18+i*.055, .83-.012*i), .012, 'scale#e8d060', .001, 6) for i in range(8)]


@asset('creatures', 'iguana-spiny', RP, 'lizard reptile desert')
def _():
    c, b = '#7a9a4a', '#c8c890'
    P = [((0, .3, .2), (0, -.3, .24), .13, .14, c), ((0, .25, .14), (0, -.28, .17), .1, .11, b), ((0, -.35, .27), (0, -.55, .36), .09, .08, c), ((0, -.58, .38), (0, -.76, .34), .08, .045, c), ((0, -.6, .28), None, (.02, .06, .08), 0, b), ((0, .35, .19), (.1, 1.1, .08), .1, .035, c), ((.1, 1.1, .08), (-.15, 1.8, .03), .035, .006, c)]
    for s in sides():
        for y, d in ((-.25, -.1), (.28, .1)):
            P += [((s*.1, y, .2), (s*.27, y+d, .2), .05, .035, c), ((s*.27, y+d, .2), (s*.29, y+d*.3, .03), .032, .022, c)]
    V = sdf(P, .035, 74, 'scale#ffffff'); eyes(flank(V, -.65, .4), -.65, .4, .017, 'gem#e8a020')
    for i in range(24):
        y = -.55+i*.06
        z = np.interp(y, [-.55, -.3, .3, .9], [.43, .37, .32, .16])
        h = np.interp(y, [-.55, -.3, .4, .9], [.07, .11, .08, .03])
        rod((max(0, y-.35)*.13, y, z-.015), (max(0, y-.35)*.13, y+.03, z+h), .018, 'scale#c86a3a', .001, 6)
    for s in sides():
        for y in (-.29, .31):
            [tube([(s*.29, y, .025), (s*(.29+.045*(i-1)), y-.09, .012)], [.012, .004], 'scale#5a7a34', 6, 0) for i in range(4)]
    rock(.9, 1.5, .1, (0, .1, -.05), 'stone#b09a78', sub=2)


@asset('creatures', 'frog-tree-red-eyed', RP, 'amphibian jungle')
def _():
    leaf(1.1, .7, (0, .45, .1), 'leaf#3a7a34', (0, 6, -90), droop=.25, n=8, t=.006)
    c, b = '#5ac03a', '#f4f0d8'
    P = [((0, .12, .2), (0, -.08, .26), .11, .12, c), ((0, .08, .15), (0, -.1, .19), .09, .1, b), ((0, -.14, .3), (0, -.24, .28), .1, .075, c), ((0, -.16, .25), (0, -.25, .24), .08, .055, b)]
    for s in sides():
        P += [((s*.085, -.16, .37), None, (.05, .05, .05), 0, c), ((s*.08, .14, .2), (s*.22, -.02, .22), .055, .045, c), ((s*.22, -.02, .22), (s*.2, .17, .12), .04, .025, '#3f8fd0'), ((s*.2, .17, .12), (s*.27, .02, .11), .022, .018, '#f08a2a'), ((s*.09, -.1, .2), (s*.17, -.16, .16), .032, .026, c), ((s*.17, -.16, .16), (s*.15, -.24, .11), .022, .018, '#3f8fd0')]
    sdf(P, .025, 72, 'gloss#ffffff')
    for s in sides():
        ball(.042, (s*.108, -.185, .378), 'gem#e02a1a', seg=18, rows=12); ball(.02, (s*.138, -.205, .38), 'black', s=(.5, .5, 1.5), seg=10, rows=8); ball(.007, (s*.14, -.215, .398), 'glow#ffffff', seg=6, rows=4)
        for x, y in ((.27, .02), (.15, -.24)):
            for i in range(4):
                a = math.radians(-90+(i-1.5)*32)
                p = (s*x+.055*math.cos(a), y+.055*math.sin(a), .108)
                rod((s*x, y, .11), p, .008, 'gloss#f08a2a', seg=6); ball(.013, p, 'gloss#f08a2a', s=(1, 1, .6), seg=9, rows=6)
    tube([(-.07, -.285, .265), (0, -.32, .26), (.07, -.285, .265)], .003, 'gloss#2a5a20', 5)


@asset('creatures', 'anglerfish-deep-sea', RP+' fishing', 'monster ocean dark lure')
def _():
    c = '#3a3440'
    sdf([((0, .25, .6), (0, -.15, .6), .24, .36, c), ((0, -.3, .4), None, (.32, .22, .16), 0, c), ((0, .3, .6), (0, .75, .6), .2, .06, c)], .08, 60, 'skin#ffffff', cuts=[((0, -.5, .6), None, (.25, .3, .15), 0, '#6a2a34')])
    ball(.22, (0, -.12, .58), 'gloss#7a2030', s=(1, .6, .8))
    for k, (z, s1, n) in enumerate(((.74, -1, 11), (.47, 1, 12))):
        for i in range(n):
            a = -1.2+2.4*i/(n-1)
            h = .13 if i % 2 else .2
            x, y = .25*math.sin(a), -.18-.27*math.cos(a)
            rod((x, y, z), (x*.92, y-.02, z+s1*h), .015, 'gem#e8f0e8', .001, 6)
    eyes(.24, -.3, .85, .05, 'gem#a8e0d0'); tube([(0, -.15, .92), (0, -.3, 1.25), (0, -.65, 1.32), (0, -.85, 1.12)], [.03, .018, .012, .01], 'skin'+c, 8); ball(.065, (0, -.86, 1.07), 'glow#8fffe0*2')
    sheet(lambda u, v: (.02*math.sin(v*9), .7+.4*u, .6+(v-.5)*(.2+.5*u)), 5, 8, 'leaf#4a3a50', .008); [sheet(lambda u, v: (s*(.3+.22*u), .05+.25*u+.1*v, .5+(v-.5)*(.12+.3*u)), 4, 6, 'leaf#4a3a50', .008) for s in sides()]
    for i in range(6):
        rod((0, .0+i*.09, .93-.03*i), (0, .08+i*.1, 1.1-.05*i), .01, 'skin#4a3a50', .002, 5)
    for i in range(22):
        a, y = i*2.4, rand(-.1, .45)
        r = np.interp(y, [-.15, .25, .75], [.355, .26, .07])
        ball(.016, (r*math.cos(a), y, .6+r*math.sin(a)), 'skin#5a5064', seg=7, rows=5)


@asset('creatures', 'goldfish-in-bowl', RP+' life-sim', 'pet aquarium glass')
def _():
    lathe([(0, 0), (.09, 0), (.14, .05), (.155, .12), (.13, .2), (.1, .23), (.112, .245), (.107, .247), (.094, .23), (.124, .198), (.149, .12), (.135, .053), (.088, .006), (0, .006)], m='glass', seg=40); cyl(.126, .003, (0, 0, .188), 'glass', seg=36)
    [ball(.011, (.07*math.sqrt(i/60)*math.cos(i*2.4)*1.2, .07*math.sqrt(i/60)*math.sin(i*2.4)*1.2, .016+.004*(i % 3)), 'gloss'+('#f08ab0', '#8ac0f0', '#f4f0e0')[i % 3], seg=7, rows=5) for i in range(60)]
    with at(0, -.0, .115, (0, 0, 28)):
        fish(.1, [(.004, .006, 0, 0), (.016, .02, .25, 0), (.017, .025, .45, 0), (.009, .013, .75, 0), (.003, .008, 1, 0)], m='gloss#f07a1a', fin='leaf#f8a040', eye=.005, dorsal=(.3, .7, .022), tail=.05, pec=.02, anal=.012)
    for i in range(4):
        tube([(-.06+.012*i, .05, .02), (-.065+.014*i, .055, .08), (-.05+.01*i, .05, .13+.01*i)], [.004, .005, .001], 'leaf#4aa04a', 6, 4, flat=.4)
    with at(.055, .05, .02):
        box(.04, .035, .04, m='stone#c8b088', b=.002); [box(.012, .012, .012, (x*.014, y*.011, .04), 'stone#c8b088', b=.001) for x in sides() for y in sides()]; extr(circ(.009, 12, y=.012), .037, m='black', b=0)
    [ball(.0035, (.03, -.03, .13+i*.013), 'glass', seg=7, rows=5) for i in range(4)]


@asset('creatures', 'swordfish-blue', RP+' fishing', 'marlin ocean game')
def _():
    fish(2.2, [(.02, .025, 0, .02), (.1, .13, .14, .02), (.17, .25, .35, 0), (.12, .19, .62, 0), (.05, .07, .88, 0), (.03, .05, 1, 0)], m='gloss#2f5a8a', fin='leaf#1f3f6a', eye=.035, dorsal=(.24, .5, .42), tail=.65, sweep=.8, pec=.4, anal=.2, z=.8)
    rod((0, -1.08, .82), (0, -1.95, .86), .035, 'gloss#2f5a8a', .004, 12); None


@asset('creatures', 'koi-pair-pond', RP+' life-sim fishing', 'japanese fish water garden')
def _():
    o = spline([(1.1*math.cos(a)*(1+.1*math.sin(a*3)), .85*math.sin(a), 0) for a in np.arange(8)*TAU/8], 5, True)[:, :2]
    extr(o*1.05, .06, m='stone#6a7068', plane='xy'); extr(o, .02, (0, 0, .055), 'gloss#2f6a78', 'xy', b=0)
    for i in range(18):
        a = i*TAU/18
        rock(rand(.26, .4), rand(.22, .32), rand(.16, .24), (1.18*math.cos(a), .95*math.sin(a), .03), 'stone#8a8c84', sub=1)
    for k, (x, y, a, c, d) in enumerate(((-.3, .1, 40, '#f4f0e8', '#e8582a'), (.35, -.1, 215, '#f0a030', '#22252c'))):
        with at(x, y, .12, (0, 0, a)):
            fish(.62, [(.02, .02, 0, 0), (.055, .05, .2, 0), (.06, .06, .4, 0), (.035, .04, .75, 0), (.01, .02, 1, 0)], m='gloss'+c, fin='leaf'+c, eye=.011, dorsal=(.35, .65, .05), tail=.17, pec=.13, anal=.05)
            [ball(.05, (rand(-.015, .015), yy, .022), 'gloss'+d, s=(.85, 1.1, .8), seg=12, rows=8) for yy in (-.2, -.02, .13)]
    for x, y, r in ((.55, .45, .17), (.75, .25, .12), (-.65, -.4, .15), (-.1, -.55, .11)):
        extr([(0, 0)]+[(r*math.cos(t), r*math.sin(t)) for t in np.linspace(.25, TAU-.25, 20)], .008, (x, y, .085), 'leaf#4a8a4a', 'xy', b=0)
    [leaf(.1, .05, (.55, .45, .095), 'leaf#f0a0c0', (0, -40-20*(i % 2), i*45), t=.002) for i in range(8)]; ball(.018, (.55, .45, .115), 'gloss#f0d040')


# ---- magic relics
MG = RPG+' turn-based-jrpg digital-card-game'


@asset('fantasy', 'staff-fire-phoenix', MG, 'wizard magic weapon')
def _():
    q = spline([(0, 0, 0), (.015, 0, .5), (-.01, 0, 1.0), (0, 0, 1.4)], 6)
    tube(q, list(np.linspace(.018, .024, len(q))), 'wood#5a2a1a', 10, 0); lathe([(0, 0), (.025, 0), (.02, .06), (0, .06)], (0, 0, -.02), 'gold', 14); [torus(.027, .006, (0, 0, z), 'gold', seg=18, seg2=6) for z in (.72, .95, 1.38)]
    ball(.065, (0, 0, 1.52), 'glow#ff8a2a*1.8', seg=20, rows=13); flame(.2, .05, (0, 0, 1.54))
    for s in sides():
        for i in range(5):
            leaf(.3-.03*i, .06, (s*.025, .0, 1.42), 'gold' if i % 2 == 0 else 'gloss#e04a1a', (0, -78+i*17, 0 if s > 0 else 180), droop=-.35, t=.004)
    for i in range(3):
        tube([(0, .0, 1.38), (.02*(i-1), .04, 1.25), (.045*(i-1), .05, 1.08)], [.01, .012, .002], 'gloss#e04a1a', 7, flat=.4)


@asset('fantasy', 'staff-nature-druid', MG, 'wizard magic weapon wood')
def _():
    q = spline([(0, 0, 0), (.02, .01, .4), (-.02, 0, .85), (.015, 0, 1.3)], 6)
    tube(q, list(np.linspace(.016, .026, len(q))), 'bark#6a4a30', 10, 0)
    for i in range(3):
        a = i*2.1
        c, s = math.cos(a), math.sin(a)
        tube([(.015, 0, 1.28), (.015+.09*c, .09*s, 1.4), (.015+.1*math.cos(a+.6), .1*math.sin(a+.6), 1.56), (.015+.03*math.cos(a+1.5), .03*math.sin(a+1.5), 1.7), (.015+.08*math.cos(a+2.2), .08*math.sin(a+2.2), 1.74)], [.02, .016, .013, .01, .003], 'bark#6a4a30', 8)
    ball(.058, (.015, 0, 1.5), 'glow#7aff6a*1.5', s=(1, 1, 1.25), seg=16, rows=11)
    tube([(.025*math.cos(t), .025*math.sin(t), .35+t*.055) for t in np.linspace(0, 17, 50)], .005, 'leaf#4a7a30', 5, 0)
    for i in range(18):
        t = i*.95
        leaf(.075, .04, (.028*math.cos(t), .028*math.sin(t), .35+t*.055), 'leaf#5aa03a', (0, -25, math.degrees(t)), t=.0015)
    for i in range(4):
        a = i*1.7
        [leaf(.03, .02, (.1*math.cos(a), .1*math.sin(a), 1.42+.05*i), 'leaf#f4c0d8', (0, -30, k*72), t=.0008) for k in range(5)]; ball(.008, (.1*math.cos(a), .1*math.sin(a), 1.425+.05*i), 'gloss#f0d040', seg=8, rows=5)


@asset('fantasy', 'spellbook-ancient-floating', MG, 'magic grimoire tome open')
def _():
    with node('book', 0, 0, .5, (28, 0, 0)):
        for s in sides():
            box(.24, .33, .012, (s*.125, 0, -.01), 'leather#5a1f3a', (0, s*-10, 0), b=.004)
            sheet(lambda u, v: (s*.23*u, (v-.5)*.31, .012+.035*math.sin(min(1, u*1.4)*math.pi*.75)+.03*u), 12, 1, 'paper#ecdcb0', .03)
            for i in range(8):
                u0 = .2+.0*i
                box(.15 if i % 3 else .11, .008, .002, (s*.125, .115-i*.032, .0655), 'black', (0, s*-3, 0), b=0) if s < 0 else None
            for x, y in ((.235, .155), (.235, -.155)):
                box(.035, .035, .02, (s*x, y, .022 if s else 0), 'gold', (0, s*-10, 0), b=.004)
        torus(.07, .0035, (.125, .02, .068), 'glow#c86aff*1.8', seg=30, seg2=5); extr(star(6, .064, .037), .003, (.125, .02, .069), 'glow#c86aff*1.6', 'xy', b=0)
        box(.03, .335, .02, (0, 0, -.018), 'leather#4a1830', b=.006); tube([(0, -.15, .03), (.01, -.22, .02), (.0, -.28, -.04)], .008, 'cloth#d8b040', 6, flat=.3)
    for i in range(7):
        a = i*.9
        r = .26+.04*(i % 3)
        with at(r*math.cos(a), r*math.sin(a)*.7, .72+.07*i % .3, (0, 0, math.degrees(a)+90)):
            tube([[(-.02, 0, 0), (0, 0, .05), (.02, 0, 0)], [(0, 0, 0), (0, 0, .05), (.02, 0, .03)], [(-.02, 0, .05), (.02, 0, 0), (.0, 0, .025), (-.02, 0, 0), (.02, 0, .05)]][i % 3], .004, 'glow#c86aff*1.8', 5, 0)
    lathe([(0, 0), (.2, 0), (.16, .03), (.05, .06), (.04, .16), (.09, .2), (0, .2)], m='stone#5a5468', seg=6); lathe([(0, .0), (.06, .02), (.0, .14)], (0, 0, .2), 'glow#c86aff*.9', 12)


@asset('fantasy', 'amulet-eye-ruby', MG, 'necklace jewel relic')
def _():
    with at(0, 0, .02, (76, 0, 0)):
        pass
    extr(spline([(-.09, .1), (-.045, .14), (0, .152), (.045, .14), (.09, .1), (.045, .06), (0, .048), (-.045, .06)][::-1], 4, True), .014, m='gold', b=.004)
    extr(spline([(-.07, .1), (-.036, .128), (0, .136), (.036, .128), (.07, .1), (.036, .072), (0, .064), (-.036, .072)][::-1], 4, True), .018, m='white', b=.004)
    ball(.03, (0, -.008, .1), 'gem#d8182a', s=(1, .5, 1), seg=24, rows=14); ball(.012, (0, -.0215, .1), 'black', s=(.6, .4, 1.4), seg=12, rows=8); torus(.031, .004, (0, -.008, .1), 'gold', axis='y', seg=28, seg2=7)
    for i in range(3):
        lathe([(0, 0), (.007, .008), (0, .03)], ((i-1)*.035, 0, .025-.008*(i == 1)), 'gem#d8182a', 8); torus(.005, .0015, ((i-1)*.035, 0, .056-.0*(i)), 'gold', axis='y', seg=12, seg2=5)
    torus(.01, .003, (0, 0, .162), 'gold', axis='x', seg=16, seg2=6); P = spline([(0, 0, .17), (-.06, .0, .28), (-.09, .01, .42), (-.05, .02, .52), (0, .02, .55), (.05, .02, .52), (.09, .01, .42), (.06, 0, .28)], 7, True)
    for i, p in enumerate(P):
        q = P[(i+1) % len(P)]
        d = q-p
        torus(.007, .0018, tuple((p+q)/2), 'gold', rot=(90*(i % 2), 0, 0), seg=10, seg2=5)


@asset('fantasy', 'portal-stone-swirling', MG+' metroidvania', 'gate teleport magic arch')
def _():
    n = 13
    lathe([(0, 0), (1.9, 0), (1.75, .16), (1.5, .16), (1.5, .3), (0, .3)], m='stone#6a6a74', seg=24)
    for i in range(n):
        a = math.radians(-42+264*i/(n-1))
        with at(1.35*math.cos(a), 0, 1.72+1.35*math.sin(a), (0, -math.degrees(a), 0)):
            box(.5, .62, .56, (0, 0, 0), 'stone#7a7a84', c=True, b=.05); box(.12, .64, .12, (.02, 0, 0), 'glow#a05aff*1.6', c=True, b=.02) if i % 2 == 0 else None
    for k in range(7):
        R = 1.12-.155*k
        tube([(R*(1-.13*t/TAU*1.0)*math.cos(t+k*1.1), .06*math.sin(t*2+k), 1.72+R*(1-.13*t/TAU)*math.sin(t+k*1.1)) for t in np.linspace(0, TAU*.95, 36)], list(np.r_[np.linspace(.01, .075, 18), np.linspace(.075, .005, 18)]), 'glow'+('#6a2ad8', '#a05aff', '#d8a0ff')[k % 3]+'*1.4', 7, 0)
    cyl(1.12, .03, (0, .1, 1.72), 'glow#2a0f5a*.8', axis='y', seg=40)
    for i in range(6):
        a = rand(0, TAU)
        rock(.2, .18, .16, (1.7*math.cos(a), 1.6*math.sin(a), .2), 'stone#6a6a74', sub=1)


@asset('fantasy', 'holy-grail-chalice', MG, 'cup gold relic treasure')
def _():
    lathe([(0, 0), (.055, 0), (.055, .006), (.035, .018), (.014, .035), (.011, .06), (.02, .07), (.011, .08), (.013, .1), (.035, .115), (.05, .15), (.053, .19), (.05, .19), (.046, .15), (.03, .12), (0, .115)], m='gold', seg=44); cyl(.0475, .003, (0, 0, .17), 'liquid#8a1224', seg=36)
    for i, a in enumerate(np.arange(8)*TAU/8):
        ball(.0075, (.0505*math.cos(a), .0505*math.sin(a), .152), 'gem'+('#d8182a', '#2a6ad8')[i % 2], s=(.8, .8, 1.2), seg=10, rows=7); ball(.005, (.021*math.cos(a), .021*math.sin(a), .07), 'gem#2ac06a', seg=8, rows=6)
    torus(.0525, .0022, (0, 0, .172), 'gold', seg=44, seg2=6); None; torus(.055, .003, (0, 0, .004), 'gold', seg=44, seg2=6)


@asset('fantasy', 'magic-mirror-ornate', MG+' point-and-click-adventure', 'fairy tale enchanted')
def _():
    o = np.c_[circ(1, 44)*[.42, .62]]+[0, 1.05]
    extr(o, .05, m='gold', b=.015, holes=[(o-[0, 1.05])*.86+[0, 1.05]]); extr((o-[0, 1.05])*.88+[0, 1.05], .025, (0, .01, 0), 'chrome', b=0)
    for i in range(22):
        a = i*TAU/22
        with at(.42*math.cos(a), -.02, 1.05+.62*math.sin(a), (0, -math.degrees(a), 0)):
            lathe([(0, .03), (.02, .022), (.032, 0)], m='gold', seg=10, rot=(90, 0, 0)); leaf(.09, .05, (.02, -.0, 0), 'gold', (90, 0, 0), droop=.4, t=.004)
    ball(.05, (0, -.04, 1.73), 'gem#7a3ae0', s=(1, .6, 1.2)); [tube([(0, 0, 1.68), (s*.12, 0, 1.8), (s*.24, 0, 1.72), (s*.18, 0, 1.64), (s*.13, 0, 1.7)], [.025, .022, .016, .012, .006], 'gold', 9) for s in sides()]
    ball(.2, (0, .002, 1.08), 'glow#7ad8b0*.6', s=(.85, .12, 1.15), seg=22, rows=14)
    for s in sides():
        ball(.034, (s*.07, -.02, 1.13), 'black', s=(1.1, .4, .7), seg=12, rows=8)
        tube([(s*.38, .0, .72), (s*.3, 0, .35), (s*.42, -.0, .06), (s*.5, 0, .03)], [.03, .035, .03, .015], 'gold', 10); rod((s*.3, 0, .3), (s*.22, .35, .02), .02, 'gold')
    ball(.05, (0, -.02, .98), 'black', s=(1.0, .4, 1.0), seg=14, rows=9); rod((-.31, 0, .33), (.31, 0, .33), .025, 'gold')


@asset('fantasy', 'hourglass-time-relic', MG, 'time magic sand')
def _():
    for z in (0, .37):
        lathe([(0, 0), (.13, 0), (.135, .015), (.12, .035), (0, .035)], (0, 0, z), 'bronze', 32); torus(.128, .006, (0, 0, z+.018), 'gold', seg=36, seg2=6)
    lathe([(.095, .035), (.1, .07), (.085, .14), (.012, .2), (.012, .206), (.085, .265), (.1, .335), (.095, .37)], m='glass', seg=34, sm=2); lathe([(0, .036), (.09, .036), (.093, .07), (.05, .09), (0, .125)], m='glow#5ad8ff*.9', seg=28); lathe([(0, .215), (.01, .212), (.07, .26), (.076, .275), (0, .27)], m='glow#5ad8ff*.9', seg=28); rod((0, 0, .1), (0, 0, .215), .0035, 'glow#a8f0ff*1.5')
    for i in ring(3, .118, 30):
        tube([(0, 0, .03), (.02, 0, .1), (-.0, 0, .2), (.02, 0, .3), (0, 0, .375)], [.012, .009, .013, .009, .012], 'gold', 9); ball(.014, (.012, 0, .2), 'gem#2a9ad8', seg=12, rows=8)
    for k, (R, rot) in enumerate(((.2, (70, 0, 15)), (.215, (105, 0, 75)))):
        torus(R, .005, (0, 0, .2), 'gold', rot, seg=48, seg2=6)


@asset('fantasy', 'wand-star-fairy', MG+' match-3', 'magic princess sparkle')
def _():
    tube([(.008*math.cos(t*2.2), .008*math.sin(t*2.2), t*.02) for t in np.linspace(0, 14, 50)], .005, 'gloss#f4b0d8', 7, 0); rod((0, 0, 0), (0, 0, .29), .006, 'white'); ball(.013, (0, 0, -.005), 'gem#f06ab8')
    with node('star', 0, 0, .37):
        loft([[(x*k, y, z*k) for x, z in star(5, .08, .038)] for y, k in ((-.028, .05), (0, 1), (.028, .05))], 'glow#ffe45a*.9', soft=5)
        torus(.1, .003, m='gold', axis='y', seg=40, seg2=6)
        for i in range(5):
            a = math.pi/2+i*TAU/5
            ball(.007, (.1*math.cos(a), 0, .1*math.sin(a)), 'gem#f06ab8', seg=10, rows=7)
    for s in sides():
        for i in range(2):
            tube([(0, 0, .275), (s*(.03+.02*i), -.01, .26), (s*(.035+.03*i), .0, .19-.03*i), (s*(.055+.025*i), 0, .14-.03*i)], .005, 'cloth'+('#f06ab8', '#b88af0')[i], 6, 5, flat=.25)
        torus(.018, .005, (s*.02, -.008, .28), 'cloth#f06ab8', rot=(90, 0, s*20), seg=16, seg2=6)
    for i in range(7):
        a = i*2.4
        extr(star(4, .012, .004), .004, (.14*math.cos(a), .03*math.sin(a), .37+.12*math.sin(a)), 'glow#fff0a0*1.5', b=0)


@asset('fantasy', 'skull-necromancer-orb', MG+' survival-horror', 'dark magic artefact')
def _():
    lathe([(0, 0), (.16, 0), (.15, .03), (.08, .06), (.07, .1), (.1, .12), (0, .12)], m='darksteel', seg=8)
    sdf([((0, .01, .27), None, (.105, .125, .105), 0, '#ffffff'), ((0, -.055, .185), None, (.07, .07, .055), 0, '#ffffff')], .03, 50, 'bone#b8ae94', cuts=[((s*.043, -.11, .255), None, (.028, .055, .026), 0, '#fff') for s in sides()]+[((0, -.125, .212), None, (.013, .035, .018), 0, '#fff')])
    [ball(.02, (s*.043, -.085, .255), 'glow#6aff5a*2.2', seg=12, rows=8) for s in sides()]; [box(.011, .014, .022, (x, -.118+abs(x)*.4, .128), 'bone#b8ae94', b=.002) for x in np.linspace(-.042, .042, 7)]
    for i in ring(4, .0, 45):
        tube([(.1, 0, .1), (.17, 0, .18), (.16, 0, .33), (.07, 0, .42)], [.016, .014, .011, .002], 'darksteel', 9)
    ball(.055, (0, .01, .44), 'gem#4ae04a', seg=20, rows=13); ball(.03, (0, .01, .44), 'glow#c8ffb0*2', seg=12, rows=8)
    for i in range(3):
        t = np.linspace(0, 3.2, 14)
        tube([((.15+.02*math.sin(a*2))*math.cos(a+i*2.1), (.15+.02*math.sin(a*2))*math.sin(a+i*2.1), .16+.1*a) for a in t], list(np.linspace(.011, .001, 14)), 'glow#5aff6a*1.1', 6, 0)
