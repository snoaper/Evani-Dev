"""Batch 6: ancient temples and landmarks."""
from batch_06_parts import *  # noqa: F401,F403


AN = 'open-world-adventure metroidvania city-builder grand-strategy'


@asset('buildings', 'temple-greek-columns', AN, 'ancient ruin marble acropolis')
def _():
    m = 'marble'
    for i in range(3):
        box(9.6-i*.6, 14.6-i*.6, .3, (0, 0, i*.3), m, b=.02)
    P = [(x, y) for y in (-6.0, 6.0) for x in np.linspace(-3.5, 3.5, 6)]+[(x, y) for x in (-3.5, 3.5) for y in np.linspace(-6, 6, 9)[1:-1]]
    for x, y in P:
        lathe([(.42, 0), (.42, .08), (.36, .12), (.35, 1.5), (.29, 4.1), (.29, 4.15), (.42, 4.35), (.42, 4.38)], (x, y, .9), m, 20, flute=(20, .035)); box(.95, .95, .16, (x, y, 5.27), m)
    box(4.6, 9.2, 4.5, (0, 0, .9), 'stone#d8d2c4'); box(1.6, .1, 3.2, (0, -4.6, .9), 'walnut'); box(2.0, .08, 3.4, (0, -4.6, .9), m)
    box(8.0, 13.0, .55, (0, 0, 5.43), m); box(8.4, 13.4, .2, (0, 0, 6.35), m)
    for y in (-6.35, 6.35):
        for i in range(15):
            box(.28, .24, .36, (-3.65+i*.521, y, 5.985), m, b=.01)
    box(7.7, 12.7, .37, (0, 0, 5.98), 'paint#3f6a98'); gable(13.4, 8.4, 1.7, (0, 0, 6.55), 'terracotta', m, .15, .14, (0, 0, 90))
    for y in sides():
        ball(.35, (0, y*6.8, 8.45), 'gold', s=(1, .5, 1.2))


@asset('buildings', 'pyramid-egypt-great', AN, 'ancient desert tomb')
def _():
    n = 18
    for i in range(n):
        w = 12*(1-i/n)
        box(w, w, 12*.64/n, (0, 0, i*12*.64/n), 'sandstone', b=.03)
    hull([(0, 0, 7.7), (.62, .62, 7.05), (-.62, .62, 7.05), (.62, -.62, 7.05), (-.62, -.62, 7.05)], 'gold')
    box(1.8, 1.4, 1.5, (0, -5.9, 0), 'sandstone'); box(1.9, .3, .3, (0, -6.6, 1.5), 'sandstone'); extr([(-.4, 0), (.4, 0), (.32, 1.2), (-.32, 1.2)], .1, (0, -6.6, 0), 'black')
    for s in sides():
        extr([(-.28, 0), (.28, 0), (.18, 2.6), (0, 2.95), (-.18, 2.6)], .4, (s*1.6, -7.2, 0), 'sandstone'); box(.7, .6, .2, (s*1.6, -7.2, 0), 'sandstone')
        for i in range(4):
            box(.18, .42, .12, (s*1.6, -7.2, .6+i*.4), 'paint#3f7a98', b=.01)
    for i in range(14):
        a = rand(0, TAU)
        rock(rand(.3, .7), rand(.3, .6), rand(.2, .4), (7*math.cos(a), 7*math.sin(a), .05), 'sandstone', sub=1)


@asset('buildings', 'sphinx-desert-statue', AN, 'ancient egypt monument lion')
def _():
    m = 'stone#c8a877'
    box(3.6, 9.0, .4, m=m)
    sdf([((0, 2.6, 1.3), (0, -1.2, 1.5), 1.1, .95, '#ffffff'), ((0, -1.6, 1.6), (0, -1.9, 2.6), .8, .55, '#ffffff'), ((0, -2.0, 3.3), None, (.55, .55, .7), 0, '#ffffff')]+[p for s in sides() for p in (((s*.85, 2.4, .9), (s*.95, 1.3, .7), .7, .4, '#ffffff'), ((s*.95, 1.4, .6), (s*1.0, .1, .55), .3, .25, '#ffffff'), ((s*.65, -1.4, .75), (s*.65, -3.9, .65), .38, .3, '#ffffff'))]+[((1.0, 3.0, .8), (1.35, 1.6, .55), .14, .16, '#ffffff')], .22, 56, m)
    extr(spline([(-.55, .78), (0, .95), (.55, .78), (.95, -.5), (.75, -.9), (.5, -.7), (.45, .1), (-.45, .1), (-.5, -.7), (-.75, -.9), (-.95, -.5)], 3, True), .75, (0, -1.8, 3.25), 'paint#3f7a98', b=.1)
    for i in range(6):
        for s in sides():
            box(.36, .79, .06, (s*(.7+.02*i), -1.8, 2.55+i*.17), 'gold', (0, s*(8), 0), b=.01)
    box(1.1, .5, .16, (0, -2.05, 3.85), 'gold', b=.04); eyes(.2, -2.48, 3.42, .09, 'stone#3a3026', 'stone#e8dcc0'); extr([(-.09, 0), (.09, 0), (.04, .35), (-.04, .35)], .15, (0, -2.52, 3.12), m); box(.32, .06, .06, (0, -2.5, 2.96), m, b=.02); box(.16, .16, .45, (0, -2.45, 2.4), 'paint#3f7a98', b=.03)
    for s in sides():
        for i in range(4):
            box(.12, .25, .22, (s*(.65)+(i-1.5)*.15, -4.18, .4), m, b=.05)


@asset('buildings', 'aztec-step-temple', AN, 'ancient maya jungle pyramid')
def _():
    for i in range(5):
        w = 9-i*1.5
        extr([(-w/2, 0), (w/2, 0), (w/2-.22, 1.0), (-w/2+.22, 1.0)], w-.4, (0, 0, i*1.0), 'stone#8f8a74', b=.04); box(w-.2, w-.2, .14, (0, 0, i*1.0+.9), 'stone#a8a288')
    for i in range(20):
        box(1.7, .3, .25*(i+1)+.02, (0, -5.6+i*.18*1.02, 0), 'stone#a39c84', b=.01)
    for s in sides():
        beam((s*1.0, -5.75, .1), (s*1.0, -2.0, 5.15), .3, .35, 'stone#8f8a74', (1, 0, 0)); ball(.32, (s*1.0, -5.9, .3), 'stone#8f8a74', s=(1, 1.4, 1)); lathe([(0, 0), (.28, 0), (.35, .3), (.28, .3), (0, .1)], (s*1.35, -1.35, 5.04), 'stone#8f8a74', 18); flame(.45, .16, (s*1.35, -1.35, 5.25))
    box(2.2, 1.8, 1.3, (0, .1, 5.03), 'stone#a39c84'); box(.7, .1, .95, (0, -.8, 5.03), 'black'); box(2.5, 2.1, .25, (0, .1, 6.33), 'paint#a8402a'); extr([(-1.0, 0), (1.0, 0), (.7, .8), (-.7, .8)], .4, (0, .2, 6.58), 'stone#a39c84')
    for i in range(5):
        box(.18, .06, .3, (-.6+i*.3, -.03, 6.75), 'paint#3f9a8a')
    for i in range(14):
        a = rand(0, TAU)
        k = int(rand(0, 4))
        w = (9-k*1.5)/2-.45
        x, y = max(-w, min(w, 9*math.cos(a))), max(-w, min(w, 9*math.sin(a)))
        if abs(x) > 1.4 or y > 0:
            tuft(14, .4, .04, .15, at_=(x, y, k+1.03))
    pass


@asset('buildings', 'colosseum-arena-roman', AN, 'ancient amphitheatre ruin')
def _():
    m = 'stone#d8c8a4'
    n = 24
    el = lambda a, k: (8*k*math.cos(a), 6.4*k*math.sin(a))
    extr([el(a, .55) for a in np.arange(48)*TAU/48], .06, m='sand', plane='xy', b=0)
    for j in range(7):
        k0, z = .57+j*.055, .5+j*.42
        P = [el(a, k0+.055) for a in np.arange(56)*TAU/56]
        extr(P, z, m=m, plane='xy', b=0, holes=[[el(a, k0) for a in np.arange(56)*TAU/56]])
    for i in range(n):
        a = (i+.5)*TAU/n
        t = math.degrees(math.atan2(6.4*math.cos(a), -8*math.sin(a)))
        x, y = el(a, 1.0)
        L = math.hypot(8*math.sin(a), 6.4*math.cos(a))*TAU/n
        fl = 3 if i < 15 else 2
        for f in range(fl):
            with at(x, y, f*1.35, (0, 0, t+180)):
                o = np.array([(-L/2-.02, 0), (L/2+.02, 0), (L/2+.02, 1.35), (-L/2-.02, 1.35)])
                w = L*.3
                hole = np.vstack([[(-w, .1), (w, .1)], [(w*math.cos(q), .7+w*math.sin(q)) for q in np.linspace(0, math.pi, 7)]])
                extr(o, .3, m=m, b=0, holes=[hole]); cyl(.09, 1.15, (-L/2, -.17, .1), m, seg=8); box(L+.06, .44, .1, (0, 0, 1.27), m, b=.01)
    for i in range(9):
        a = TAU*(15+i*1.2)/n
        x, y = el(a, 1.08)
        rock(rand(.3, .7), rand(.3, .6), rand(.25, .5), (x, y, .1), m, sub=1)


@asset('buildings', 'stone-circle-henge', AN+' walking-sim', 'ancient megalith druid monument')
def _():
    lathe([(0, 0), (5.2, 0), (4.8, .12), (0, .16)], m='grass', seg=40)
    n = 12
    for i in range(n):
        a = i*TAU/n
        if i in (4, 9):
            rock(.9, 2.2, .5, (3.7*math.cos(a), 3.7*math.sin(a), .3), 'stone#8a8a84', rot=(0, 0, rand(0, 180)))
            continue
        with at(3.7*math.cos(a), 3.7*math.sin(a), .05, (rand(-3, 3), rand(-3, 3), math.degrees(a)+90)):
            box(.85+rand(-.1, .1), .5, 2.4, m='stone#8a8a84', b=.09, taper=.88)
    for i in (0, 1, 2, 5, 6, 10):
        a = (i+.5)*TAU/n
        with at(3.6*math.cos(a), 3.6*math.sin(a), 2.42, (rand(-1, 1), rand(-1, 1), math.degrees(a)+90)):
            box(2.35, .56, .42, m='stone#94948c', b=.09)
    for a in (60, 120, 270):
        with at(1.7*math.cos(math.radians(a)), 1.7*math.sin(math.radians(a)), .1, (0, 0, a+90)):
            [box(.7, .5, 2.9, (s*.6, 0, 0), 'stone#7f807a', b=.09, taper=.9) for s in sides()]; box(2.0, .6, .5, (0, 0, 2.88), 'stone#8a8a84', b=.1)
    box(1.5, .7, .35, (0, 0, .13), 'stone#94948c', b=.08)
    for i in range(24):
        a, r = rand(0, TAU), rand(.8, 4.8)
        tuft(12, .3, .025, .12, at_=(r*math.cos(a), r*math.sin(a), .1))


@asset('buildings', 'obelisk-rune-ancient', AN+' '+RPG, 'magic monument portal pillar')
def _():
    for i in range(3):
        box(2.4-i*.5, 2.4-i*.5, .28, (0, 0, i*.28), 'stone#4a4e58', b=.03)
    loft([[(x*w, y*w, z) for x, y in ((1, 1), (-1, 1), (-1, -1), (1, -1))] for w, z in ((.45, .84), (.32, 4.4), (.02, 4.95))], 'stone#3a3e48', soft=10)
    for k in range(4):
        with at(rot=(0, 0, k*90)):
            for i in range(6):
                z = 1.25+i*.52
                y = -(.45-.13*(z-.84)/3.56)-.004
                S1 = [[(-.12, 0), (0, .3), (.12, 0)], [(0, 0), (0, .3), (.12, .18)], [(-.12, .3), (.12, 0)], [(-.12, 0), (-.12, .3), (.12, 0), (.12, .3)], [(0, 0), (0, .3)], [(-.12, .15), (0, .3), (.12, .15), (0, 0), (-.12, .15)]][(i+k*2) % 6]
                tube([(x, y+.036*(v)*.0, z+v) for x, v in S1], .016, 'glow#6fd0ff*1.5', 6, 0)
    ball(.2, (0, 0, 5.35), 'gem#8fe0ff', s=(.7, .7, 1.4), seg=6, rows=4); torus(.4, .02, (0, 0, 5.35), 'gold', rot=(20, 10, 0), seg=36, seg2=6)
    for s in range(4):
        with at(rot=(0, 0, s*90+45)):
            lathe([(0, 0), (.13, 0), (.16, .4), (.13, .42), (0, .3)], (1.35, 0, .28), 'stone#4a4e58', 14); ball(.08, (1.35, 0, .72), 'glow#6fd0ff*1.4', seg=14, rows=9)


@asset('buildings', 'easter-island-head', AN, 'moai statue ancient monolith')
def _():
    lathe([(0, 0), (1.3, 0), (1.0, .15), (0, .22)], m='grass', seg=28)
    m = 'stone#6f6a62'
    c = '#ffffff'
    sdf([((0, .05, .2), (0, .05, .9), .62, .46, c), ((0, 0, 2.0), None, (.5, .42, .9), 0, c), ((-.36, -.33, 2.42), (.36, -.33, 2.42), .13, .13, c), ((0, -.4, 2.35), (0, -.55, 1.75), .09, .16, c), ((-.16, -.42, 1.45), (.16, -.42, 1.45), .07, .07, c), ((-.16, -.43, 1.3), (.16, -.43, 1.3), .06, .06, c), ((0, -.35, 1.1), None, (.3, .14, .12), 0, c)]+[((s*.5, .02, 2.45), (s*.52, .02, 1.55), .07, .09, c) for s in sides()], .06, 54, m, cuts=[((s*.22, -.47, 2.22), None, (.13, .1, .09), 0, c) for s in sides()])
    cyl(.42, .4, (0, .02, 2.78), 'stone#8a4a34', b=.05)
    for i in range(16):
        a = i*2.4
        tuft(12, .25, .025, .1, at_=(.85*math.cos(a), .85*math.sin(a), .1))


@asset('buildings', 'triumphal-arch', AN+' open-world-crime-sandbox', 'roman gate monument')
def _():
    m = 'stone#d6ccb4'
    o = np.array([(-3.6, 0), (3.6, 0), (3.6, 5.2), (-3.6, 5.2)])
    def ho(cx, w, h): return np.vstack([[(cx-w, .02), (cx+w, .02)], [(cx+w*math.cos(t), h+w*math.sin(t)) for t in np.linspace(0, math.pi, 13)]])
    extr([(-3.6, 0), (3.6, 0), (3.6, 5.2), (-3.6, 5.2)], 2.0, m=m, b=0, holes=[ho(0, 1.05, 2.9), ho(-2.35, .55, 1.8), ho(2.35, .55, 1.8)])
    box(7.6, 2.4, .3, (0, 0, 5.2), m); box(7.0, 1.9, 1.4, (0, 0, 5.5), m); box(7.4, 2.2, .22, (0, 0, 6.9), m)
    for k in sides():
        with at(rot=(0, 0, 0 if k > 0 else 180)):
            for x in (-3.3, -1.42, 1.42, 3.3):
                box(.5, .4, .7, (x, -1.2, 0), m); lathe([(.2, 0), (.2, .08), (.15, .12), (.13, 3.7), (.2, 4.0), (.22, 4.05)], (x, -1.2, .7), m, 16, flute=(12, .04)); box(.5, .4, .18, (x, -1.2, 4.75), m); box(.5, .45, .3, (x, -1.2, 4.92), m)
            text('VICTORIA', .5, (0, -.96, 6.2), 'bronze', t=.05)
            for x in (-2.35, 2.35):
                torus(.45, .07, (x, -1.0, 3.6), m, axis='y', seg=26, seg2=8); extr(star(8, .32, .14), .08, (x, -1.0, 3.6), m)
    for s in sides():
        ball(.25, (s*3.2, 0, 7.4), 'bronze'); lathe([(0, 0), (.25, 0), (.12, .2), (0, .22)], (s*3.2, 0, 7.12), 'bronze', 18)


@asset('buildings', 'windmill-greek-island', AN+' '+TOWN, 'white mill mediterranean')
def _():
    lathe([(0, 0), (2.9, 0), (2.6, .5), (0, .55)], m='stone#b8b0a0', seg=18, flute=(5, .05)); lathe([(1.75, .4), (1.55, 4.0), (1.62, 4.05), (1.62, 4.15), (0, 4.15)], m='plaster#f8f6f0', seg=32); lathe([(1.85, 0), (1.2, 1.0), (0, 1.9)], (0, 0, 4.1), 'straw', 28)
    with at(0, -1.7, .5):
        door(.85, 1.8, m='enamel#2f6fb0', frame='enamel#2f6fb0'); window(.5, .6, (0, .07, 2.4), frame='enamel#2f6fb0')
    with node('sails', 0, -1.95, 4.4):
        rod((0, 1.2, 0), (0, -.35, 0), .1, 'oak')
        for i in ring(10, 0, 0, 'y'):
            rod((0, 0, 0), (2.7, 0, 0), .035, 'oak', seg=7); sheet(lambda u, v: (1.1+1.5*u, -.06-.1*math.sin(u*math.pi), .03+(.15+.6*u)*v), 6, 3, 'cloth#f4efe0', .015)
        tube([(2.68*math.cos(i*TAU/10), 0, 2.68*math.sin(i*TAU/10)) for i in range(10)], .012, 'rope', 5, 0, True)
    for i in range(5):
        ball(.22, (1.9+rand(-.15, .15), -1.1+i*.3, .62), 'leaf#e0407a', s=(1, 1, .8), seg=10, rows=7)
