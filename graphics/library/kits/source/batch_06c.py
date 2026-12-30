"""Batch 6: trains and railway."""
from batch_06_parts import *  # noqa: F401,F403


RL = 'tycoon driving-and-truck-sim city-builder job-simulator'


def railwheels(ys, r=.45, m='gunmetal', x=.72, n0=0):
    for i, y in enumerate(ys):
        with node(f'axle_{n0+i+1}', 0, y, r+.12):
            cyl(.07, x*2, m='darksteel', axis='x')
            for s in sides():
                lathe([(0, -.05), (r, -.05), (r, .04), (r*1.1, .05), (r*1.1, .08), (r*.8, .08), (r*.75, .02), (r*.3, .02), (r*.25, .09), (0, .09)], (s*x, 0, 0), m, 28, (0, -s*90, 0))


def rails(L):
    for s in sides():
        box(.07, L, .12, (s*.72, 0, 0), 'steel#8a7468')
    for i in range(int(L/.65)):
        box(2.3, .24, .1, (0, -L/2+.33+i*.65, -.1), 'walnut')


@asset('vehicles', 'steam-locomotive', RL+' open-world-adventure', 'train railway engine western')
def _():
    rails(9.4)
    k, r = 'paint#23282e', 'paint#a8302a'
    railwheels((-3.3, -2.5), .32); railwheels((-1.1, .25, 1.6), .62, r, n0=2)
    box(1.1, 7.6, .25, (0, 0, .95), 'gunmetal'); lathe([(0, -3.9), (.6, -3.85), (.72, -3.7), (.72, 1.5), (0, 1.5)], (0, 0, 1.95), k, 32, (-90, 0, 0)); cyl(.7, .06, (0, -3.88, 1.95), 'gunmetal', axis='y', seg=32); cyl(.22, .08, (0, -3.93, 1.95), 'brass', axis='y')
    for y in (-3.0, -1.4, .2, 1.3):
        torus(.725, .025, (0, y, 1.95), 'brass', axis='y', seg=36, seg2=6)
    lathe([(.2, 0), (.17, .5), (.2, .8), (.38, 1.05), (.38, 1.15), (.28, 1.15), (.16, .8), (0, .7)], (0, -3.1, 2.6), k, 24); lathe([(.3, 0), (.24, .1), (.24, .35), (.12, .5), (0, .52)], (0, -1.9, 2.6), 'brass', 22); lathe([(.3, 0), (.26, .3), (.1, .42), (0, .42)], (0, -.6, 2.6), k, 22)
    box(2.0, 1.9, 1.0, (0, 2.6, 1.2), r, b=.03)
    for x in sides():
        for y in (1.72, 3.48):
            box(.12, .12, 1.0, (x*.94, y, 2.2), r)
        rod((x*.85, -3.6, 2.2), (x*.85, 1.6, 2.2), .02, 'brass'); cyl(.28, .9, (x*.85, -2.9, .85), k, axis='y'); beam((x*.98, -2.5, .72), (x*.98, 1.6, .74), .06, .1, 'steel'); None
        cyl(.07, .1, (x*1.0, .25, .74), 'steel', axis='x')
    [box(.5, .05, .8, (x*.68, 1.72, 2.25), 'gloss#22384a') for x in sides()]
    beam((0, 1.4, 3.25), (0, 3.9, 3.25), 2.3, .1, k)
    box(.36, .3, .4, (0, -3.65, 2.75), 'brass'); cyl(.14, .06, (0, -3.82, 2.95), 'glow#fff0c0*1.4', axis='y')
    for i in range(9):
        x = (i-4)*.2
        beam((x*.9, -3.95, .95), (x*1.05, -4.55+.1*abs(i-4), .15), .06, .06, r, (0, 1, 0))
    beam((-1.0, -4.42, .16), (1.0, -4.42, .16), .1, .1, r)


@asset('vehicles', 'diesel-locomotive', RL, 'train railway engine freight')
def _():
    rails(11.4)
    y, d = 'paint#e8a020', 'paint#2a3a5a'
    railwheels((-4.0, -2.7, 2.7, 4.0), .45)
    box(2.4, 10.4, .3, (0, 0, 1.15), 'gunmetal'); box(1.7, 6.4, 1.7, (0, 1.6, 1.45), y, b=.08); box(2.4, 1.9, 2.3, (0, -2.6, 1.45), y, b=.08); box(1.7, 1.4, 1.1, (0, -4.2, 1.45), y, b=.1); box(1.72, 6.42, .4, (0, 1.6, 1.8), d); box(2.42, 1.92, .4, (0, -2.6, 1.8), d); box(2.6, 2.1, .12, (0, -2.6, 3.75), d)
    for s in sides():
        box(.8, .04, .7, (s*.55, -3.56, 2.75), 'gloss#1c2c38'); box(.04, 1.3, .7, (s*1.2, -2.6, 2.75), 'gloss#1c2c38'); rod((s*1.15, -1.5, 2.3), (s*1.15, 5.0, 2.3), .025, 'white')
        for i in range(6):
            rod((s*1.15, -1.4+i*1.25, 1.45), (s*1.15, -1.4+i*1.25, 2.3), .022, 'white', seg=6)
        for i in range(8):
            box(.03, .5, .6, (s*.86, -.9+i*.72, 2.35), 'black', b=.004)
        for k in sides():
            box(.2, 2.6, .5, (s*1.0, k*3.35, .5), 'gunmetal')
        cyl(.12, .05, (s*.55, -4.92, 2.2), 'glow#fff0c0*1.4', axis='y')
    for i in range(3):
        cyl(.5, .12, (0, 0+i*1.7, 3.12), 'gunmetal', seg=26)
    box(1.4, 3.2, .5, (0, .2, .5), 'black', b=.1); extr([(-1.0, .3), (1.0, .3), (1.1, 1.1), (-1.1, 1.1)], .12, (0, -5.25, 0), d); box(.3, .3, .3, (0, -5.35, .85), 'darksteel'); box(.3, .3, .3, (0, 5.3, .85), 'darksteel')


@asset('vehicles', 'bullet-train-nose', RL+' speed-platformer', 'high speed rail engine')
def _():
    rails(14)
    w = 'gloss#f2f4f5'
    e = np.arange(24)*TAU/24
    def sec(y, hw, h0, h1):
        zc, hh = (h0+h1)/2, (h1-h0)/2
        c, s = np.cos(e), np.sin(e)
        return np.c_[np.sign(c)*np.abs(c)**.5*hw, np.full(24, y), zc+np.sign(s)*np.abs(s)**.5*hh]
    loft([sec(-6.9, .35, .5, .85), sec(-6.2, .85, .4, 1.3), sec(-4.6, 1.3, .35, 2.2), sec(-2.6, 1.45, .35, 3.1), (sec(-.5, 1.48, .35, 3.4)), sec(3, 1.48, .35, 3.4), sec(6.8, 1.48, .35, 3.4)], w, sm=3)
    railwheels((-4.0, -2.9, 4.0, 5.1), .4)
    hull([(x*a, y, z) for x in sides() for a, y, z in ((.62, -4.75, 2.16), (.8, -3.4, 2.98), (.95, -3.2, 2.75), (.85, -4.4, 2.05))], 'gloss#16222c')
    for s in sides():
        for i in range(8):
            box(.04, .8, .6, (s*1.47, -.9+i*.95, 2.1), 'gloss#16222c')
        tube([(s*.9, -6.0, 1.05), (s*1.31, -4.6, 1.25), (s*1.47, -2.6, 1.35), (s*1.5, -.5, 1.35), (s*1.5, 6.75, 1.35)], .09, 'gloss#1f5ab8', 6, 4, flat=.35)
        extr([(-.3, 0), (.25, .08), (.3, .18), (-.2, .1)], .05, (s*.62, -6.32, .82), 'glow#f4f8ff*1.5', 'xz', rot=(0, 0, s*-52))


@asset('vehicles', 'passenger-carriage-red', RL, 'train railway coach')
def _():
    rails(10.4)
    r = 'paint#9a2a2a'
    railwheels((-3.9, -2.8, 2.8, 3.9), .42); box(2.4, 9.8, .25, (0, 0, 1.0), 'gunmetal'); box(2.5, 9.4, 1.15, (0, 0, 1.25), r, b=.03); box(2.5, 9.4, .35, (0, 0, 3.1), r, b=.03); box(2.42, 9.3, .75, (0, 0, 2.38), 'gloss#22384a', b=0); box(2.54, 9.42, .06, (0, 0, 2.32), 'gold')
    extr(np.vstack([[(-1.3, 0), (1.3, 0)], [(x, .42*math.sqrt(max(0, 1-(x/1.32)**2))) for x in np.linspace(1.28, -1.28, 14)]]), 9.7, (0, 0, 3.44), 'paint#3f444a')
    for s in sides():
        for i in range(10):
            box(.05, .14, .76, (s*1.235, -4.63+i*1.029, 2.375), r)
        box(.05, .8, 1.9, (s*1.24, -4.1, 1.3), 'paint#7a2020'); rod((s*1.29, -3.75, 1.9), (s*1.29, -3.75, 2.3), .02, 'gold')
        for k in sides():
            box(.14, 1.9, .4, (s*.95, k*3.35, .45), 'gunmetal')
            box(.7, .3, .05, (s*1.3, k*4.1, .7), 'gunmetal')
    for i in range(4):
        cyl(.16, .14, (0, -3.3+i*2.2, 3.84), 'gunmetal')
    for k in sides():
        box(.2, .4, .2, (0, k*5.05, .95), 'darksteel')
        for s in sides():
            cyl(.16, .3, (s*.75, k*5.0, 1.05), 'gunmetal', axis='y')


@asset('vehicles', 'freight-wagon-box', RL, 'train railway boxcar cargo')
def _():
    rails(8.4)
    w = 'wood#8a4a30'
    railwheels((-3.0, -2.0, 2.0, 3.0), .4); box(2.4, 8.0, .22, (0, 0, .95), 'gunmetal'); box(2.4, 7.8, 2.4, (0, 0, 1.17), 'wood#5a3020')
    for s in sides():
        for i in range(26):
            if abs(i-12.5) > 3.2:
                box(.05, .28, 2.4, (s*1.21, -3.75+i*.3, 1.17), w)
        with node('door_l' if s > 0 else 'door_r', s*1.26, .15, 1.2):
            box(.06, 1.9, 2.3, m=w); beam((s*.04, -.9, .1), (s*.04, .9, 2.2), .12, .04, 'gunmetal', (1, 0, 0)); beam((s*.04, .9, .1), (s*.04, -.9, 2.2), .12, .04, 'gunmetal', (1, 0, 0))
        box(.08, 5.2, .08, (s*1.29, 1.0, 3.5), 'gunmetal')
        for i in range(4):
            rod((s*1.27, -3.7, 1.5+i*.4), (s*1.27, -3.3, 1.5+i*.4), .02, 'gunmetal', seg=6)
    for k in sides():
        box(2.4, .06, 2.4, (0, k*3.9, 1.17), w); box(.25, .4, .2, (0, k*4.15, .95), 'darksteel')
    gable(7.8, 2.4, .35, (0, 0, 3.57), 'paint#4a4f55', w, .12, .06, (0, 0, 90)); box(.5, 7.8, .05, (0, 0, 3.98), 'walnut')


@asset('vehicles', 'tanker-wagon-oil', RL, 'train railway cargo fuel')
def _():
    rails(8.6)
    railwheels((-3.1, -2.1, 2.1, 3.1), .4); box(2.0, 8.2, .22, (0, 0, .95), 'gunmetal')
    lathe([(0, -3.8), (.7, -3.7), (1.1, -3.4), (1.15, -3.2), (1.15, 3.2), (1.1, 3.4), (.7, 3.7), (0, 3.8)], (0, 0, 2.3), 'gloss#23262b', 36, (-90, 0, 0))
    for y in (-2.6, 0, 2.6):
        torus(1.16, .03, (0, y, 2.3), 'steel', axis='y', seg=40, seg2=6); box(1.5, .25, .35, (0, y, 1.1), 'gunmetal')
    lathe([(.42, 0), (.42, .3), (.36, .4), (0, .42)], (0, 0, 3.38), 'gloss#23262b', 26); None
    for s in sides():
        rod((s*1.12, -3.6, 1.9), (s*1.12, 3.6, 1.9), .025, 'white'); box(.02, 1.8, .8, (s*1.145, 1.4, 1.95), 'paint#e8a020', b=0); beam((s*1.15, -.25, 1.1), (s*.55, -.25, 3.45), .05, .05, 'white', (0, 1, 0)); beam((s*1.15, .25, 1.1), (s*.55, .25, 3.45), .05, .05, 'white', (0, 1, 0))
        for i in range(7):
            t = i/6
            rod((s*(1.15-.6*t), -.25, 1.1+2.35*t), (s*(1.15-.6*t), .25, 1.1+2.35*t), .018, 'white', seg=6)
    for k in sides():
        box(.25, .4, .2, (0, k*4.25, .95), 'darksteel')


@asset('vehicles', 'mine-cart-ore', RL+' dungeon-crawler endless-runner', 'mining rail trolley gold')
def _():
    for s in sides():
        box(.05, 2.4, .07, (s*.36, 0, 0), 'steel#8a7468')
    for i in range(5):
        box(1.05, .18, .08, (0, -.96+i*.48, -.08), 'walnut')
    n = 0
    for y in (-.4, .4):
        for s in sides():
            n += 1
            with node(f'wheel_{n}', s*.38, y, .22):
                cyl(.16, .05, m='iron', axis='x', seg=24); cyl(.18, .015, (-s*.03, 0, 0), 'iron', axis='x', seg=24); cyl(.05, .08, m='darksteel', axis='x')
    box(.62, 1.1, .1, (0, 0, .3), 'gunmetal')
    A = [(-.36, -.52, .4), (.36, -.52, .4), (.36, .52, .4), (-.36, .52, .4)]
    B = [(-.5, -.72, .98), (.5, -.72, .98), (.5, .72, .98), (-.5, .72, .98)]
    for i in range(4):
        a, b, c, d = (np.array(q) for q in (A[i], A[(i+1) % 4], B[(i+1) % 4], B[i]))
        sheet(lambda u, v: (a+(b-a)*u)*(1-v)+(d+(c-d)*u)*v, 4, 3, 'rust#7a5a48', .035)
    box(.72, 1.04, .04, (0, 0, .39), 'rust#7a5a48'); tube([(*p[:2], .98) for p in B], .03, 'iron', 8, 0, True)
    for i in range(24):
        a, k = i*2.4, math.sqrt(i/24)
        rock(rand(.16, .28), rand(.16, .28), rand(.14, .22), (.38*k*math.cos(a), .58*k*math.sin(a), .8+.2*(1-k)), 'stone#6a6560', sub=1) if i % 4 else rock(.17, .15, .14, (.38*k*math.cos(a), .58*k*math.sin(a), .9+.18*(1-k)), 'gold', sub=1)


@asset('vehicles', 'tram-city-vintage', RL+' open-world-crime-sandbox', 'streetcar trolley public transport')
def _():
    for s in sides():
        box(.08, 9.4, .05, (s*.72, 0, 0), 'steel#8a7468')
    railwheels((-1.6, 1.6), .36)
    g, c = 'paint#2f6a4a', 'paint#f0e6cc'
    box(2.2, 8.0, .3, (0, 0, .5), 'gunmetal'); box(2.3, 8.2, 1.0, (0, 0, .8), g, b=.12); box(2.2, 8.0, .85, (0, 0, 1.8), 'gloss#22384a', b=.05); box(2.3, 8.2, .3, (0, 0, 2.62), c, b=.08); box(1.6, 6.4, .3, (0, 0, 2.9), c, b=.1); box(2.32, 8.22, .06, (0, 0, 1.74), c)
    for s in sides():
        for i in range(8):
            box(.08, .16, .86, (s*1.11, -3.92+i*1.12, 1.79), c)
        box(.05, .9, 1.75, (s*1.15, -3.3, .85), c, b=.01); box(.06, .7, .8, (s*1.155, -3.3, 1.7), 'gloss#22384a')
        for k in sides():
            box(.1, .1, .86, (s*.6, k*4.02, 1.79), c); box(.1, .1, .86, (s*1.08, k*4.0, 1.79), c)
    for k in sides():
        cyl(.16, .08, (0, k*4.12, 1.3), 'glow#fff0c0*1.3', axis='y'); box(.9, .06, .22, (0, k*4.12, 2.65), 'black'); extr([(-.9, .25), (.9, .25), (.7, .6), (-.7, .6)], .1, (0, k*4.2, 0), 'gunmetal')
    text('CITY 7', .14, (0, -4.17, 2.69), 'glow#ffd84a')
    rod((0, .3, 3.2), (0, 2.8, 4.6), .03, 'gunmetal'); cyl(.25, .15, (0, .3, 3.2), 'gunmetal'); cyl(.09, .05, (0, 2.8, 4.6), 'copper', axis='x')


@asset('city', 'railway-crossing-signal', RL, 'level crossing barrier lights')
def _():
    box(.6, .6, .15, m='concrete'); cyl(.06, 3.2, (0, 0, .15), 'white')
    for a in (45, -45):
        with at(0, -.09-.03*(a > 0), 2.9, (0, a, 0)):
            box(1.3, .025, .18, m='white', c=True)
            for s in sides():
                box(.3, .031, .192, (s*.505, 0, 0), 'paint#c8302a', c=True, b=.003)
    for s in sides():
        cyl(.24, .02, (s*.36, -.05, 2.2), 'black', axis='y', seg=28); cyl(.12, .06, (s*.36, -.09, 2.2), 'glow#ff3020*1.4' if s > 0 else 'gloss#5a1410', axis='y', seg=22); rod((0, 0, 2.2), (s*.36, 0, 2.2), .03, 'gunmetal')
    lathe([(0, .16), (.08, .15), (.13, .02), (.14, 0), (0, .02)], (0, 0, 3.35), 'gunmetal', 20)
    with node('barrier', 0, .2, 1.0, (0, 0, 0)):
        box(.3, .3, .5, (0, 0, -.35), 'gunmetal'); box(.5, .2, .3, (-.4, 0, -.15), 'gunmetal')
        for i in range(8):
            box(.5, .06, .12, (.4+i*.5, 0, -.06), 'paint#c8302a' if i % 2 else 'white', b=.004)
        for i in range(3):
            cyl(.04, .06, (1.3+i*1.3, 0, .06), 'glow#ff3020*1.3')


@asset('buildings', 'railway-station-small', RL, 'train platform building')
def _():
    box(12, 5.6, .9, m='brick#9a6a52'); box(12.1, 5.7, .12, (0, 0, .85), 'concrete'); box(12, .3, .02, (0, -2.5, .97), 'paint#e8c040', b=0)
    box(6.4, 3.0, 3.0, (0, 1.1, .97), 'brick', b=.02); gable(6.4, 3.0, 1.5, (0, 1.1, 3.97), 'slate', 'brick', .3, .12)
    with at(0, -.4, .97):
        door(1.2, 2.2, (0, 0, 0), m='enamel#2f5a4a', frame='white'); [window(.9, 1.3, (x, 0, .8), bars=(1, 1), lit='glow#ffe0a0*.4') for x in (-2.4, -1.35, 1.35, 2.4)]
    beam((0, -.3, 3.75), (0, -2.3, 3.45), 7.6, .1, 'paint#2f5a4a')
    for x in (-3.5, -1.2, 1.2, 3.5):
        lathe([(0, 0), (.13, 0), (.07, .15), (.06, 2.2), (.12, 2.4), (0, 2.4)], (x, -2.05, .97), 'paint#2f5a4a', 14)
    for i in range(25):
        extr([(-.15, 0), (.15, 0), (0, -.22)], .03, (-3.65+i*.304, -2.34, 3.42), 'white')
    for x in (-4.8, 4.8):
        rod((x, .8, .97), (x, .8, 3.6), .05, 'blackiron'); ball(.18, (x, .8, 3.75), 'glow#fff0c0*1.1'); [box(1.5, .1, .05, (x*.98, .2+i*.12, 1.4), 'oak') for i in range(4)]
        for s in sides():
            box(.06, .45, .43, (x*.98+s*.6, .38, .97), 'blackiron')
    cyl(.42, .12, (0, -.75, 3.0), 'white', axis='y', seg=32); torus(.42, .05, (0, -.75, 3.0), 'blackiron', axis='y', seg=32, seg2=7); box(.03, .14, .3, (0, -.75, 3.0), 'black'); box(.2, .14, .03, (.09, -.75, 3.0), 'black'); None
    text('STATION', .34, (0, -2.4, 3.62), 'white')
