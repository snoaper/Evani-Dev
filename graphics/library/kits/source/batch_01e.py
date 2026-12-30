"""Batch 1: buildings and creatures."""
from batch_01_kit import *  # noqa: F401,F403
from families import text
from batch_03_parts import rayfin
from batch_04_lib import cone, ell, slab as block_, sculpt as mould


# ---- buildings
@asset('buildings', 'cottage-half-timbered', TOWN+' open-world-rpg', 'house medieval village')
def _():
    box(6.3, 4.8, .5, m='stone', b=.05)
    timber(6, 4.5, 2.5, .5, nx=4, ny=3)
    timber(6.5, 5.0, 2.0, 3.0, nx=5, ny=3)
    gable(6.5, 5.0, 2.7, (0, 0, 5.0), 'tile', 'plaster', .4, .14)
    door(1.0, 2.0, (0, -2.3, .5))
    box(1.6, .7, .25, (0, -2.7, 0), 'stone')
    for x in (-1.95, 1.95):
        window(.9, 1.0, (x, -2.3, 1.4), frame='oak', lit='glow#ffcf7a*.5', bars=(1, 2))
        box(1.0, .28, .22, (x, -2.46, 1.08), 'oak')
        for i in range(7):
            ball(.07, (x-.42+i*.14, -2.47, 1.33), pick('leaf#d8425a', 'leaf#e8b93a', 'leaf#4f8a3a'), seg=8, rows=6)
    for x in (-2.0, 0, 2.0):
        window(.8, .95, (x, -2.55, 3.5), frame='oak', bars=(1, 2))
        for s in sides():
            box(.36, .04, .95, (x+s*.62, -2.57, 3.5), 'enamel#3f6b52')
    box(.95, .95, 5.5, (2.3, 1.0, 3.2), 'brick', b=.03)
    box(1.1, 1.1, .2, (2.3, 1.0, 8.6), 'stone')
    for s in sides():
        cyl(.13, .35, (2.3+s*.22, 1.0, 8.8), 'terracotta')


@asset('buildings', 'castle-tower-round', TOWN+' tower-defense', 'fortress medieval')
def _():
    l = 'stone#a39f94'
    lathe([(0, 0), (3.1, 0), (2.9, .8), (2.5, 1.2), (2.4, 8.2), (2.9, 8.8), (2.9, 9.7), (2.5, 9.7), (2.5, 9.0), (0, 9.0)], m='stone', seg=32)
    for i in ring(12, 2.7):
        box(.42, .8, .8, (0, 0, 9.7), 'stone', b=.04)
        box(.7, .3, .55, (-.12, 0, 8.25), 'stone#7c7972', b=.05)
    for z in (1.2, 4.4):
        torus(2.5 if z < 2 else 2.45, .12, (0, 0, z), l, seg=36, seg2=8)
    for a, z in ((-55, 5.4), (-150, 3.2), (-100, 6.4), (70, 5)):
        with at(rot=(0, 0, a)):
            box(.2, .55, 1.4, (2.36, 0, z), l)
            box(.2, .18, 1.1, (2.4, 0, z+.15), 'black')
    with at(rot=(0, 0, -90)):
        def arch(w, z):
            return np.vstack([[(-w, 0), (w, 0)], arc(w, 0, 180, 12, 0, z)])
        extr(arch(1.0, 1.6), .8, (2.55, 0, .1), l, 'yz', b=.05)
        extr(arch(.75, 1.6), .2, (2.95, 0, .1), 'walnut', 'yz')
        for z in (.5, 1.5):
            box(.03, 1.4, .12, (3.06, 0, z), 'blackiron')
        torus(.12, .02, (3.08, .4, 1.1), 'iron', axis='x', seg=16, seg2=6)
    lathe([(0, .02), (2.4, 0), (0, 3.6)], (0, 0, 10.6), 'tile#3f5e86', 24)
    for i in ring(6, 2.0):
        box(.18, .18, 1.75, (0, 0, 9.0), 'walnut')
    cyl(.05, 1.6, (0, 0, 14.0), 'iron')
    sheet(lambda u, v: (.05+1.2*u, .12*math.sin(u*6), 14.95+.55*(v-.5)*(1-u*.8)), 12, 3, 'cloth#c8342c', .02)


@asset('buildings', 'windmill-dutch', TOWN+' farming-sim', 'farm mill')
def _():
    lathe([(0, 0), (3.1, 0), (3.0, .9), (2.9, .95), (0, .95)], m='brick', seg=8, soft=20)
    lathe([(0, .9), (2.75, .95), (1.75, 7.2), (0, 7.2)], m='wood#e6dfcf', seg=8, soft=20)
    for i in ring(8):
        rod((2.77, 0, .95), (1.77, 0, 7.2), .08, 'walnut', seg=6)
        with at(rot=(0, 0, 22.5)):
            beam((2.2, 0, 2.0), (3.2, 0, 2.92), .1, .1, 'oak')
    for z, r in ((3.0, 2.44), (5.2, 2.08)):
        lathe([(0, 0), (r+.05, 0), (r+.02, .16), (0, .16)], (0, 0, z), 'walnut', 8, soft=20)
    pipe(3.5, 2.3, .12, (0, 0, 2.9), 'oak', 8)
    for i in ring(16, 3.25):
        box(.07, .07, .8, (0, 0, 3.0), 'oak')
    torus(3.25, .05, (0, 0, 3.8), 'oak', seg=32, seg2=6)
    lathe([(0, 0), (1.95, 0), (1.95, .25), (1.6, 1.0), (.8, 1.6), (0, 1.75)], (0, 0, 7.2), 'tile#6a5a4a', 16, sm=2)
    cyl(.16, 2.2, (0, -1.7, 8.0), 'iron', axis='y')
    with node('sails', 0, -2.7, 8.0, (0, 12, 0)):
        cyl(.3, .4, m='walnut', axis='y')
        for i in ring(4, 0, axis='y'):
            box(4.7, .14, .18, (2.35, 0, -.09), 'walnut')
            for k in range(11):
                box(.05, .05, 1.15, (.9+k*.37, -.02, -.08), 'oak')
            for z in (.35, .7, 1.05):
                box(3.8, .04, .05, (2.75, -.05, z), 'oak')
            box(3.7, .015, .95, (2.75, .03, .1), 'canvas#efe6d2')
    with at(rot=(0, 0, 22.5)):
        door(1.0, 1.9, (0, -2.78, .3))
        for z, y in ((3.9, -2.13), (5.9, -1.83)):
            window(.6, .8, (0, y, z), (-9, 0, 0), 'oak')


@asset('buildings', 'barn-red', TOWN+' farming-sim', 'farm building')
def _():
    r, d, t = 'wood#9e2f25', 'wood#7f251d', 'tile#4b4a4d'
    box(8.4, 10.4, .3, m='stone')
    p = [(-4, 0), (4, 0), (4, 3.4), (2.7, 5.6), (0, 6.9), (-2.7, 5.6), (-4, 3.4)]
    extr(p, 10, (0, 0, .3), r, b=.02, grain='z')
    for s in sides():
        for i in range(21):
            x = -4+.4*i
            box(.07, .05, np.interp(abs(x), [0, 2.7, 4], [6.9, 5.6, 3.4])-.05, (x*.99, s*5.01, .3), d)
        for i in range(26):
            box(.05, .07, 3.35, (s*4.01, -5+.4*i, .3), d)
        for a, b in (((4.45, 3.0), (2.72, 5.85)), ((2.72, 5.82), (0, 7.15))):
            x, z = (a[0]+b[0])/2, .3+(a[1]+b[1])/2
            beam((s*x, -5.5, z), (s*x, 5.5, z), math.hypot(a[0]-b[0], a[1]-b[1])+.05, .12, t, (s*(b[1]-a[1]), 0, a[0]-b[0]))
        for a, b in zip(p[2:6], p[3:7]):
            beam((a[0], s*5.06, a[1]+.27), (b[0], s*5.06, b[1]+.27), .1, .2, 'white')
        with node(f"door_{'l' if s > 0 else 'r'}", s*1.5, -5.1, .3):
            with at(-s*.75, 0, 0):
                box(1.45, .08, 2.9, m=r, grain='z')
                for z in (0, 1.37, 2.74):
                    box(1.45, .05, .16, (0, -.05, z), 'white')
                for x in sides():
                    box(.14, .054, 2.9, (x*.655, -.052, 0), 'white')
                for z in (.16, 1.53):
                    beam((-.58, -.048, z), (.58, -.048, z+1.2), .1, .04, 'white', (0, 1, 0))
                    beam((.58, -.055, z), (-.58, -.055, z+1.2), .1, .04, 'white', (0, 1, 0))
    window(1.1, 1.2, (0, -5.03, 4.6), frame='white')
    box(.9, .9, 1.0, (0, 1.5, 7.2), 'white')
    hip(1.0, 1.0, .8, (0, 1.5, 8.25), t, .15)
    rod((0, 1.5, 9.0), (0, 1.5, 9.8), .025, 'iron')
    beam((-.4, 1.5, 9.55), (.4, 1.5, 9.55), .02, .1, 'iron')


@asset('buildings', 'lighthouse-striped', TOWN+' naval-combat walking-sim', 'coast tower')
def _():
    red = 'plaster#c8372d'
    for i in range(16):
        a = i*TAU/16
        rock(2.4*rand(.8, 1.2), 2.0, 1.2*rand(.7, 1.3), (3.6*math.cos(a), 3.6*math.sin(a), 0), 'granite', (0, 0, i*50), sub=2)
    cyl(3.6, .9, m='stone', seg=28, r2=3.4)

    def r(z):
        return 2.2-.95*(z/14)
    for i in range(7):
        z0, z1 = i*2.0, (i+1)*2.0
        lathe([(r(z0), z0), (r(z1), z1)], (0, 0, .9), red if i % 2 else 'plaster#f0ece2', 32)
    lathe([(1.2, 0), (1.9, .5), (1.95, .7), (0, .7)], (0, 0, 14.7), 'white', 32)
    for i in ring(16, 1.85):
        rod((0, 0, 15.4), (0, 0, 16.3), .025, 'blackiron', seg=6)
    for z in (15.85, 16.3):
        torus(1.85, .03, (0, 0, z), 'blackiron', seg=36, seg2=6)
    cyl(1.05, .5, (0, 0, 15.4), red)
    cyl(1.0, 1.7, (0, 0, 15.9), 'glass', seg=12, b=0)
    for i in ring(12, 1.0):
        box(.06, .06, 1.7, (0, 0, 15.9), 'blackiron')
    lathe([(0, 0), (.2, 0), (.42, .3), (.5, .6), (.42, .9), (.2, 1.2), (0, 1.2)], (0, 0, 16.1), 'glow#fff0b0', 20)
    lathe([(0, 0), (1.25, 0), (1.2, .12), (.7, .7), (.2, .95), (.15, 1.2), (0, 1.35)], (0, 0, 17.6), 'enamel#c8372d', 24)
    ball(.16, (0, 0, 19.0), 'brass')
    door(1.0, 2.0, (0, -2.16, .9))
    for i in range(3):
        box(1.6, .4, .3*(3-i), (0, -3.4-.35*i, 0), 'stone')
    for z, a in ((4.5, 20), (8, -30), (11.5, 10)):
        with at(rot=(0, 0, a)):
            window(.55, .9, (0, -r(z-.9), z), (-4, 0, 0), 'white')


@asset('buildings', 'shop-corner-bakery', TOWN+' tycoon life-sim', 'store town')
def _():
    g, b2 = 'enamel#2f5b52', 'brick#b9795a'
    box(7.2, 6.2, .2, m='concrete')
    box(6.6, 5.4, 3.3, (0, .2, .2), 'brick')
    box(6.6, 5.4, 3.0, (0, .2, 3.6), b2)
    box(6.9, 5.7, .3, (0, .2, 3.4), 'white')
    box(7.0, 5.8, .35, (0, .2, 6.6), 'white', b=.06)
    box(6.6, 5.4, .5, (0, .2, 6.95), b2)
    box(6.8, .14, .75, (0, -2.6, 2.65), g)
    for i in range(6):
        box(.3, .06, .36, (-1.1+i*.44, -2.68, 2.85), 'gold')
    for x in (-2.1, 2.1):
        window(1.9, 1.7, (x, -2.5, .75), frame=g, bars=(1, 0), lit='glow#ffd99a*.55')
        for k in range(3):
            for j in range(4):
                blob(.1, (x-.6+j*.4, -2.62, 1.0+k*.45), 'food#c98a45', (1.4, .7, .8), n=.05, sub=1)
            box(1.7, .16, .03, (x, -2.6, .9+k*.45), 'oak')
    door(1.0, 2.1, (0, -2.5, .2), m=g, panels=2)
    for i in range(12):
        box(.55, 1.3, .03, (-3.025+i*.55, -3.2, 2.3), 'cloth#e7b04a' if i % 2 else 'cloth#f5efe0', (28, 0, 0))
    for x in (-2.2, 0, 2.2):
        window(1.0, 1.5, (x, -2.5, 4.3), frame='white', bars=(1, 1))
        box(1.3, .3, .08, (x, -2.6, 5.85), 'white')
    box(.8, .8, 1.2, (2.2, 1.5, 7.4), 'brick')
    with at(3.4, -2.6, 4.1):
        rod((-.25, 0, .3), (.9, 0, .3), .03, 'blackiron')
        cyl(.42, .08, (.5, 0, -.2), 'enamel#f5efe0', axis='y')
        torus(.2, .07, (.5, -.05, -.2), 'food#c98a45', axis='y', seg=18, seg2=8, arc_=250)


@asset('buildings', 'wizard-tower-crooked', TOWN+' mmorpg-lite god-game', 'magic fantasy')
def _():
    st, l, pl, rf, wn = 'stone#8a8494', 'stone#a8a2b4', 'plaster#d9cfe0', 'tile#4a3a86', 'glow#ffc85a'
    tube([(0, 0, 0), (.2, 0, 2.5), (-.25, 0, 5.2), (.1, 0, 7.4)], [2.0, 1.55, 1.35, 1.25], st, 20, 6)

    def arch(w, h, z=0.):
        return np.vstack([[(-w, z), (w, z)], arc(w, 0, 180, 10, 0, h)])
    with at(.1, 0, 7.3):
        lathe([(0, 0), (1.25, 0), (2.0, .6), (2.0, 2.4), (0, 2.4)], m=pl, seg=8, soft=20)
        for i in ring(8, 1.98):
            box(.14, .14, 1.9, (0, 0, .55), 'walnut')
        tube([(0, 0, 2.3), (.1, 0, 3.6), (.5, 0, 5.2), (1.2, 0, 6.2)], [2.55, 1.35, .5, .03], rf, 16, 5)
        ball(.16, (1.25, 0, 6.3), 'glow#ffe27a')
        for a in (-22.5, 22.5, 112.5, -112.5):
            with at(rot=(0, 0, a)):
                extr(arch(.3, .6), .08, (0, -1.86, .95), 'walnut')
                extr(arch(.22, .6, .06), .1, (0, -1.87, .95), wn)
    with at(1.45, 0, 4.2):
        lathe([(0, -.9), (.5, -.1), (.62, 0), (.62, 1.2), (0, 1.2)], m=pl, seg=8, soft=20, rot=(0, 0, 22.5))
        lathe([(0, .02), (.9, 0), (0, 1.6)], (0, 0, 1.15), rf, 12)
        box(.28, .05, .5, (0, -.58, .4), wn)
        box(.05, .28, .5, (.58, 0, .4), wn)
    with at(0, -1.85, 0):
        extr(arch(.7, 1.4), .5, (0, .1, 0), l)
        extr(arch(.5, 1.4), .12, (0, -.16, 0), 'walnut')
        ball(.05, (.3, -.25, .95), 'brass')
    for z, a, x in ((2.9, 35, .15), (5.4, -30, -.2)):
        with at(x, 0, 0, (0, 0, a)):
            extr(arch(.32, .55), .2, (0, -1.4, z), l)
            extr(arch(.2, .5, .1), .24, (0, -1.4, z), wn)
    for i in range(6):
        rock(.7, .6, .45, (2.1*math.cos(i+.4), 2.1*math.sin(i+.4), 0), st, sub=2)


@asset('buildings', 'viking-longhouse', TOWN+' survival-crafting', 'house norse')
def _():
    n = 13

    def wide(x):
        return 1-.16*(x/6)**2
    for s in sides():
        def roof(u, v):
            x = s*(-6+12*u)
            return x, s*2.7*wide(x)*v, (4.3+.75*(x/6)**2)*(1-v)+1.0*v+.35*math.sin(v*math.pi)
        sheet(roof, 24, 8, 'straw#a8905a', .18)
        for i in range(n):
            x = -5.6+i*11.2/(n-1)
            y = 2.35*wide(x)
            box(.18, .2, 1.52, (x, s*(y+.02), 0), 'walnut')
            beam((x, s*(y+.75), 0), (x, s*(y+.05), 1.3), .12, .12, 'walnut')
        for i in range(n-1):
            x = -5.13+i*11.2/(n-1)
            box(.95, .1, 1.38, (x, s*2.32*wide(x), .02), 'oak', grain='z')
    for e in sides():
        with at(e*5.7, 0, 0):
            for i in range(-6, 7):
                y = i*.32
                box(.1, .3, 4.6-1.45*abs(y), (0, y, 0), 'oak', grain='z')
            for s in sides():
                tube([(e*.3, s*2.7, .7), (e*.35, s*1.2, 3.1), (e*.4, 0, 5.05), (e*.55, -s*.5, 5.9), (e*.9, -s*.55, 6.2)], [.12, .12, .13, .1, .03], 'walnut', 7)
    box(.14, 1.1, 2.1, (-5.8, 0, 0), 'walnut')
    for k in (.4, 1.4):
        box(.05, 1.0, .1, (-5.88, 0, k), 'blackiron')
    for y, c in ((-1.3, 'wood#2f5a7a'), (1.3, 'wood#8f2f28')):
        with at(-5.82, y, 1.6, (0, -90, 0)):
            cyl(.38, .06, m=c, seg=20)
            ball(.1, (0, 0, .06), 'iron', lo=0, seg=12)
    box(1.0, .7, .3, (0, 0, 4.25), 'straw#7a6a45')


@asset('buildings', 'tent-market-desert', TOWN+' open-world-adventure', 'bazaar arabian')
def _():
    n = 12
    for k in range(n):
        c = 'cloth#c8522f' if k % 2 else 'cloth#ecd9ae'
        a = k/n*TAU

        def roof(u, v):
            t = (k+u)/n*TAU
            return 2.6*v*math.cos(t), 2.6*v*math.sin(t), 3.6-1.5*v**.62-.12*math.sin(math.pi*u)*v
        sheet(roof, 4, 8, c, .02)

        def skirt(u, v):
            t = (k+u)/n*TAU
            return 2.62*math.cos(t), 2.62*math.sin(t), 2.14-(.22+.16*math.sin(math.pi*u))*v
        sheet(skirt, 6, 2, c, .02)
        if k not in (8, 9, 10):
            rod((2.55*math.cos(a), 2.55*math.sin(a), 0), (2.55*math.cos(a), 2.55*math.sin(a), 2.12), .04, 'walnut')
        ball(.05, (2.64*math.cos(a), 2.64*math.sin(a), 1.88), 'gold', seg=8, rows=6)
    cyl(.07, 3.6, m='walnut')
    lathe([(0, 0), (.1, 0), (.16, .1), (.05, .2), (.09, .3), (0, .5)], (0, 0, 3.55), 'gold', 14)
    for r, z, c in ((2.3, .03, '#8a2f3c'), (1.8, .036, '#c99a4a'), (1.3, .042, '#2f4f6b')):
        cyl(r, z, m='cloth'+c, seg=36)
    for a in (40, 90, 140, 200):
        with at(rot=(0, 0, a)):
            ball(.36, (1.5, 0, .2), pick('cloth#c8522f', 'cloth#5a3a6e', 'cloth#2f7a6b'), s=(.8, 1, .45), seg=16, rows=10)
    cyl(.45, .04, (0, -.9, .3), 'brass', seg=28)
    for x in sides():
        box(.05, .5, .28, (x*.2, -.9, .03), 'walnut')
    lathe([(0, 0), (.1, 0), (.14, .08), (.1, .18), (.04, .24), (.05, .3), (0, .36)], (0, -.9, .34), 'gold', 18, sm=3)


@asset('buildings', 'factory-smokestacks', TOWN+' factory-automation', 'industrial')
def _():
    al = 'metal#aab0b4'
    box(15, 12, .3, m='concrete')
    box(13, 8, 4.5, (0, .8, .3), 'brick')
    for i in range(4):
        x = -4.875+i*3.25
        extr([(-1.625, 0), (1.625, 0), (1.625, 2.0)], 7.98, (x, .8, 4.8), 'brick', b=0)
        beam((x-1.7, .8, 4.85), (x+1.68, .8, 6.95), 8.4, .14, 'tile#5a5f66')
        box(.05, 7.4, 1.5, (x+1.64, .8, 5.05), 'gloss#4a7a90')
        for k in range(7):
            box(.08, .1, 1.6, (x+1.65, -2.7+k*1.16, 5.0), 'white')
    for x in (-5.2, -3.4, 2.6, 4.4):
        window(1.3, 1.9, (x, -3.22, 1.7), frame='white', bars=(2, 3))
    for i in range(6):
        box(.35, .2, 4.4, (-6.2+i*2.48, -3.26, .3), 'brick#8a4432')
    box(2.2, .15, 3.0, (0, -3.25, .3), 'darksteel')
    for k in range(8):
        box(2.1, .05, .06, (0, -3.34, .5+k*.36), 'steel')
    for x in (4.2, 6.4):
        lathe([(0, 0), (1.0, 0), (.9, .6), (.6, 9.5), (.72, 9.7), (.72, 10.1), (.5, 10.1), (.48, 9), (0, 9)], (x, 5.0, .3), 'brick#9a4f3a', 20)
        for z in (7.5, 8.6):
            torus(.68, .05, (x, 5.0, z+.3), 'white', seg=24, seg2=6)
    cyl(1.2, 3.9, (-6.0, -4.5, .3), al, seg=24)
    ball(1.2, (-6.0, -4.5, 4.2), al, s=(1, 1, .3), lo=0, seg=24)
    tube([(-6.0, -4.5, 1.2), (-4.3, -4.5, 1.2), (-4.3, -3.2, 1.2)], .14, al, 10, 0)
    for i in range(3):
        cyl(.35, .9, (4.4+i*.85, -4.4, .3), ('enamel#2f6aa8', 'enamel#c8772a', 'enamel#2f6aa8')[i], seg=18)


# ---- creatures
def _grain(P, f, seed=3, amt=.12):
    return 1+amt*waves(P, f, seed, 4)


@asset('creatures', 'slime-green', 'action-roguelite monster-collector turn-based-jrpg 2d-platformer', 'enemy blob')
def _():
    S.budget = 34000
    r = np.random.default_rng(4)
    drip = r.uniform(0, 1, 14)

    def skin(u, v):
        a, t = u*TAU, v
        R = .335*max(1-t**2.7, 0)**.5+.006*math.sin(a*3+1)*(1-t)
        foot = .085*math.exp(-(t/.055)**2)*(.5+.75*np.interp(u*14, range(15), np.r_[drip, drip[0]]))
        sag = .012*math.sin(a*5+t*6)*math.sin(t*math.pi)
        R += foot+sag
        return R*math.cos(a), R*math.sin(a)*.96, .43*t**.82+.012
    p = sheet(skin, 72, 34, 'jelly#ffffff', 0, soft=80)
    paint(p, lambda V: blend(V[:, 2]/.43, '#1f7a2a', '#3faa35', '#86e05a')*_grain(V, 8)[:, None])
    # a denser heart, bubbles and the things it has swallowed
    blob(.115, (.03, .06, .17), 'liquid#1c6a26', (1.1, 1, .95), n=.12, freq=6, sub=3)
    for i in range(34):
        a, q = r.uniform(0, TAU), r.uniform(.05, .27)
        ball(r.choice([.006, .009, .014, .02], p=[.4, .3, .2, .1]), (q*math.cos(a), q*math.sin(a), r.uniform(.05, .33)*(1-q)), 'glass#eaffdf', seg=10, rows=7)
    with at(-.13, -.17, .11, (68, 20, 34)):
        lathe([(0, 0), (.026, 0), (.028, .002), (.028, .005), (.022, .0045), (.021, .0055), (0, .0055)], m='gold', seg=26)
    with at(.16, -.12, .10, (20, 40, -20)):
        lathe([(0, 0), (.026, 0), (.028, .002), (.028, .005), (.022, .0045), (.021, .0055), (0, .0055)], m='gold', seg=26)
    with at(.10, .02, .27, (-24, 118, 20)):
        rod((0, 0, -.06), (0, 0, .07), .0075, 'bone#e6dcc0', seg=12)
        for z in (-.062, .072):
            for s in sides():
                ball(.0125, (s*.0085, 0, z), 'bone#e6dcc0', seg=12, rows=9)
    # wet highlights, eyes and mouth ride on the surface
    for s in sides():
        eyeball((s*.098, -.262, .262), (s*.10, -1, .06), .047, '#1d5a22', .62, .80, '#f6fbe8', seg=30)
        torus(.047, .008, (s*.099, -.278, .262), 'gloss#4fb83f', axis='y', seg=28, seg2=9)
        with at(s*.172, -.262, .178, (0, 0, s*32)):
            ball(.026, (0, .004, 0), 'gloss#e88a94', s=(1.15, .22, .62), seg=16, rows=8)
    with at(0, -.312, .176, (-14, 0, 0)):
        q = np.vstack([arc(.062, 180, 360, 16, 0, .012), [(.060, .018), (-.060, .018)]])
        extr(q, .012, (0, 0, 0), 'gloss#3a0f18', 'xz', b=.002)
        extr(np.vstack([arc(.030, 180, 360, 10, 0, -.022), [(.02, -.012), (-.02, -.012)]]), .012, (0, -.004, 0), 'gloss#e0606c', 'xz', b=.002)
        tube([(-.064, -.004, .014), (-.044, -.006, -.030), (0, -.008, -.052), (.044, -.006, -.030), (.064, -.004, .014), (0, -.007, .021)], .0055, 'gloss#4fb83f', 8, 5, True)
        for x in (-.036, .036):
            lathe([(0, 0), (.0085, .001), (.006, .012), (0, .021)], (x, -.007, .017), 'gloss#fbf8ec', 12, (180, 0, 0))
    for a, x, z in ((.6, .37, .02), (2.5, .41, .014), (4.0, .42, .017), (5.3, .43, .012)):
        ball(z*2.1, (x*math.cos(a), x*math.sin(a), z*.4), 'liquid#3faa35', s=(1.3, 1, .55), seg=18, rows=10)
    for s, y, z in ((1, .02, .385), (-1, -.05, .372)):
        ball(.032, (s*.10, y-.06, z), 'gloss#c4f59a', s=(1.4, .7, .22), rot=(18, s*28, 0), seg=16, rows=8)


@asset('creatures', 'dragon-hatchling', 'open-world-rpg monster-collector virtual-pet', 'pet fantasy')
def _():
    S.budget = 46000
    c, d, b, l = '#b8382a', '#7d1f1c', '#efc584', '#d95a38'
    G = [ell((0, .03, .20), (.128, .150, .148), c), ell((0, -.055, .175), (.098, .098, .118), b), cone((0, -.045, .285), (0, -.095, .405), .080, .062, c), cone((0, -.100, .27), (0, -.140, .385), .055, .040, b),
         ell((0, -.125, .475), (.098, .100, .088), c), ell((0, -.215, .438), (.064, .074, .046), c), ell((0, -.262, .446), (.050, .034, .034), l), ell((0, -.205, .398), (.054, .072, .026), b),
         ell((0, -.105, .535), (.060, .075, .040), d), cone((0, .13, .14), (.03, .27, .062), .090, .060, c), cone((.03, .27, .062), (.14, .36, .045), .060, .040, c), cone((.14, .36, .045), (.27, .335, .046), .040, .022, c),
         cone((.27, .335, .046), (.335, .25, .052), .022, .009, d)]
    for s in sides():
        G += [ell((s*.088, .075, .125), (.072, .098, .098), c), cone((s*.118, .015, .060), (s*.128, -.065, .034), .044, .036, c), cone((s*.098, -.055, .255), (s*.128, -.115, .165), .044, .031, c),
              cone((s*.128, -.115, .165), (s*.098, -.170, .118), .030, .024, c), ell((s*.094, -.182, .108), (.027, .029, .020), l), ell((s*.062, -.150, .455), (.040, .042, .036), l), cone((s*.030, -.196, .505), (s*.078, -.118, .528), .021, .017, d),
              ell((s*.024, -.284, .464), (.017, .015, .014), l)]
        for k in range(3):
            G += [cone((s*(.105+.024*k), -.082, .028), (s*(.102+.028*k), -.112, .020), .017, .014, l), cone((s*(.080+.014*k), -.196, .105), (s*(.074+.018*k), -.214, .094), .0115, .0095, l)]
    cut = [ell((s*.0635, -.188, .478), (.030, .030, .029), k=.010) for s in sides()]+[ell((s*.026, -.300, .466), (.0065, .010, .0055), k=.004) for s in sides()]
    cut += [cone((-.036, -.292, .418), (.036, -.292, .418), .005, None, k=.005)]+[cone((s*.036, -.290, .418), (s*.062, -.215, .424), .005, .003, k=.005) for s in sides()]
    V = mould(G, .030, .0072, 'scale~.22#ffffff', cut, tol=.0005, blur=.010, shade=lambda P: (1+.10*waves(P, 14, 3, 4))*(1-.30*np.clip((P[:, 2]-.02)/-.02, 0, 1)))
    for s in sides():
        eyeball((s*.0585, -.178, .478), (s*.55, -1, .06), .0275, '#f2a81e', .52, .86, '#ffe9a0', .42, 'scale~.2#9c2c22', .80, seg=30)
        # ridged horns, cheek frills, nostril glow
        q = spline([(s*.050, -.075, .545), (s*.066, -.020, .600), (s*.070, .045, .622), (s*.060, .090, .610)], 5)
        t = np.linspace(0, 1, len(q))
        tube(q, (.0185*(1-.88*t))*(1+.09*np.cos(t*46)), 'bone#e6d3a8', 14, 0)
        for k in range(3):
            tube([(s*(.090-.004*k), -.092+.018*k, .470-.026*k), (s*(.118-.006*k), -.062+.018*k, .472-.034*k), (s*(.134-.010*k), -.030+.016*k, .474-.040*k)], [.0085, .006, .0009], 'bone#d9b98a', 9, 4)
        for k in range(3):
            tube([(s*(.102+.028*k), -.118, .022), (s*(.101+.030*k), -.134, .020), (s*(.100+.031*k), -.146, .006)], [.0085, .006, .0008], 'gloss#2b2320', 9, 3)
            tube([(s*(.074+.018*k), -.216, .094), (s*(.073+.019*k), -.226, .088), (s*(.073+.019*k), -.230, .078)], [.0062, .0045, .0006], 'gloss#2b2320', 8, 3)
        for x, z in ((.020, .424), (.034, .425)):
            lathe([(0, 0), (.0046, 0), (.003, .008), (0, .014)], (s*x, -.293+.3*(x-.02), z), 'bone#fbf4e2', 9, (180, 0, 0))
        # wings: finger bones with a membrane that sags between them
        with node(f"wing_{'l' if s > 0 else 'r'}", s*.085, .070, .300):
            sh, wr = np.array([0, 0, 0.]), np.array([s*.130, .035, .165])
            tips = [np.array(e) for e in ((s*.300, .075, .335), (s*.385, .125, .165), (s*.345, .175, .010), (s*.205, .185, -.075), (s*.030, .120, -.095))]
            el = np.array([s*.105, .055, .045])
            tube([sh, el*.6+[0, 0, .012], el], [.027, .021, .018], 'scale~.2#8f2620', 14, 4)
            tube([el, (el+wr)/2+[s*.010, 0, 0], wr], [.018, .0145, .0135], 'scale~.2#8f2620', 13, 4)
            ball(.0165, wr, 'scale~.2#8f2620', seg=16, rows=12)
            tube([wr, wr+[s*.004, -.016, .026], wr+[0, -.030, .040]], [.0075, .005, .0007], 'gloss#2b2320', 9, 3)
            bones = []
            for e in tips[:4]:
                mid = (wr+e)/2+np.array([s*.012, -.006, .026])
                q = spline([wr, mid, e], 8)
                bones.append(q)
                tube(q, np.linspace(.0105, .0026, len(q)), 'scale~.2#8f2620', 9, 0)
            root = spline([wr, el, np.array([s*.055, .075, -.010]), tips[4]], 6)
            bones.append(root[np.linspace(0, len(root)-1, len(bones[0])).astype(int)])
            for a, e in zip(bones, bones[1:]):
                def web(u, v):
                    i = v*(len(a)-1)
                    pa, pe = (np.array([np.interp(i, range(len(z)), z[:, j]) for j in range(3)]) for z in (a, e))
                    m = math.sin(math.pi*u)
                    return (pa*(1-u)+pe*u)+(wr-(pa+pe)/2)*.24*m*v**2+np.array([0, .030*m*v, -.008*m*v])
                p = sheet(web, 12, 12, 'leather~.6#ffffff', .0022, soft=75)
                k = np.array([[u, v] for v in np.linspace(0, 1, 13) for u in np.linspace(0, 1, 13)])
                k = np.vstack([k, k])
                vein = np.exp(-((np.sin(k[:, 0]*TAU*2+k[:, 1]*5))/.22)**2)
                paint(p, lambda P: blend(np.clip(k[:, 1]*1.05-.10*vein*k[:, 1]-.16*np.abs(2*k[:, 0]-1)**6, 0, 1), '#a3321f', '#e07a34', '#f6b860'))
    # belly plates, wrapped round the chest
    for i in range(9):
        t = i/8
        z, y, w = .080+.300*t, -.128-.028*math.sin(t*2.6)+.006*t-.012*(t > .7), .078*math.sin(.45+t*2.0)
        near = V[(np.abs(V[:, 0]) < .012) & (np.abs(V[:, 2]-z) < .012) & (V[:, 1] < 0)]
        y = near[:, 1].min() if len(near) else y
        def plate(u, v):
            x = (2*u-1)*w
            q = V[(np.abs(V[:, 0]-x) < .014) & (np.abs(V[:, 2]-z) < .014) & (V[:, 1] < .02)]
            yy = q[:, 1].min() if len(q) else y
            return x, yy-.0045-.004*(1-v)+.006*abs(2*u-1)**4, z-.017+.036*v+.012*abs(2*u-1)**2
        paint(sheet(plate, 10, 3, 'leather~.5#ffffff', .003, soft=70), lambda P: blend((P[:, 2]-z+.02)/.04, '#c98f4e', '#f6dca4'))
    # spines down the back
    top = [(-.115, .562, .030), (-.060, .545, .036), (-.022, .470, .038), (.010, .398, .042), (.070, .345, .046), (.120, .295, .044), (.160, .238, .038)]
    for i, (y, z, h) in enumerate(top):
        n_ = np.array([0, .55, .84])
        q = V[(np.abs(V[:, 0]) < .012) & (np.abs(V[:, 1]-y) < .014)]
        z = q[:, 2].max() if len(q) else z
        tube([(0, y, z-.010), (0, y+.012, z+h*.55), (0, y+.034, z+h)], [h*.42, h*.26, .0008], 'bone#ecc27a', 12, 4, flat=.45)
    for i, (x, y, z, h) in enumerate(((.012, .225, .140, .030), (.040, .285, .118, .026), (.085, .330, .096, .022), (.140, .356, .084, .018), (.195, .352, .076, .015))):
        tube([(x, y, z-.012), (x+.006, y+.008, z+h*.5), (x+.018, y+.014, z+h)], [h*.42, h*.26, .0006], 'bone#ecc27a', 10, 3, flat=.5)
    with at(.345, .222, .052, (0, 0, -62)):
        extr(spline([(-.004, 0), (.018, .024), (.062, 0), (.018, -.024)], 4, True), .009, (0, 0, -.0045), 'bone#ecc27a', 'xy', b=.003)
    # its broken egg
    r = np.random.default_rng(8)
    jag = np.r_[r.uniform(.6, 1, 17)]
    p = sheet(lambda u, v: tuple(np.array([.205*math.cos(u*TAU), .205*math.sin(u*TAU), 0])*math.sin(v*1.35*np.interp(u*17, range(18), np.r_[jag, jag[0]]))+np.array([0, .06, .150-.150*math.cos(v*1.35*np.interp(u*17, range(18), np.r_[jag, jag[0]]))])), 68, 9, 'ceramic#ffffff', .005, soft=60)
    paint(p, lambda P: blend(np.clip(waves(P, 26, 4, 3)*2.4-.9, 0, 1), '#e9dfc6', '#a8785a'))


@asset('creatures', 'giant-spider', 'dungeon-crawler survival-horror loot-action-rpg', 'enemy insect monster')
def _():
    S.budget = 48000
    k, br, lt = '#2a1f1e', '#4a332a', '#8a5c38'
    rid = lambda P: .004*np.sin(P[..., 1]*95)*np.clip((P[..., 1]-.15)/.1, 0, 1)
    mould([ell((0, .43, .52), (.295, .370, .275), k), ell((0, .30, .60), (.20, .20, .17), br, .1), ell((0, .80, .46), (.055, .075, .05), k, .06)]
          + [dict(cone((s*.018, y, .80), (s*w_, y+o, .77), r_, r_*.4, '#c4281c', .014), w=0.) for s in sides() for y, o, w_, r_ in ((.33, -.055, .10, .024), (.37, .050, .12, .024), (.52, .05, .09, .016), (.60, .045, .07, .013))], .05, .012, 'fur~.6#ffffff', (), rid, tol=.0012, blur=.05, shade=lambda P: 1+.22*waves(P, 9, 3, 4))
    fur(.075, (0, .85, -.3), w=.42, n=950, lift=.46, bend=.4, where=lambda P: (P[:, 2] < .74) | (np.abs(P[:, 0]) > .13))
    mould([ell((0, -.055, .425), (.175, .195, .105), br), ell((0, -.175, .455), (.110, .085, .080), k), cone((0, -.02, .505), (0, .09, .50), .035, .02, k), cone((0, .08, .44), (0, .16, .46), .06, .06, k)]
          + [ell((s*.10, .0, .47), (.05, .11, .04), lt) for s in sides()], .03, .011, 'fur~.5#ffffff', [cone((0, .0, .545), (0, .06, .545), .012, .006, k=.012)]+[cone((s*.03, -.03, .545), (s*.15, -.07+.05*i, .50), .008, .004, k=.01) for s in sides() for i in range(3)], tol=.0008, blur=.02)
    fur(.045, (0, .8, -.2), w=.45, n=420, lift=.42, where=lambda P: (P[:, 1] > -.17) | (P[:, 2] < .40))
    for s in sides():
        for i, (y, a, up, far) in enumerate(((-.150, -56, .44, 1.05), (-.075, -20, .40, .98), (.010, 16, .40, 1.0), (.085, 50, .46, 1.12))):
            d = np.array([s*math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
            p0 = np.array([s*.125, y, .425])
            P = [p0, p0+d*.10+[0, 0, .055], p0+d*.40*far+[0, 0, up], p0+d*.56*far+[0, 0, up*.86], p0+d*.80*far+[0, 0, .02], (p0+d*.98*far)*[1, 1, 0]+[0, 0, .055], (p0+d*1.05*far)*[1, 1, 0]+[0, 0, .012]]
            R = [(.044, .040), (.041, .050), (.040, .040), (.043, .026), (.024, .017), (.017, .011)]
            cs = (k, br, lt, br, k, k)
            G = []
            for (a_, b_), (r1, r2), col in zip(zip(P, P[1:]), R, cs):
                e = (b_-a_)/np.linalg.norm(b_-a_)
                G += [cone(a_+e*.012, b_-e*.014, r1, r2*.86, col), ell((a_+b_)/2, (r1+r2)*.56, col)]
            mould(G, .012, .0125, 'fur~.4#ffffff', tol=.0010, blur=.012)
            fur(.040, tuple(d*.9+[0, 0, -.5]), w=.34, n=165, lift=.55, bend=.3)
            for j in (2, 3, 4):
                ball(R[j][0]*1.02, P[j], 'gloss#1b1312', seg=14, rows=10, s=(1, 1, .9))
            for j in sides():
                tube([P[6]+[0, 0, .014], P[6]+d*.018+[j*.010, 0, .010], P[6]+d*.030+[j*.012, 0, -.010]], [.007, .005, .0007], 'gloss#140e0d', 8, 3)
        # fangs, palps and a cluster of eyes
        mould([cone((s*.045, -.225, .440), (s*.052, -.300, .385), .044, .034, br), ell((s*.052, -.262, .425), (.041, .055, .048), k)], .02, .009, 'fur~.4#ffffff', tol=.0008)
        fur(.026, (0, -.4, -.9), w=.4, n=110, lift=.5)
        q = spline([(s*.052, -.310, .372), (s*.054, -.338, .325), (s*.044, -.330, .268), (s*.030, -.300, .232)], 5)
        tube(q, np.linspace(.0215, .0008, len(q)), 'gloss#1a0d0b', 14, 0)
        ball(.007, (s*.031, -.302, .228), 'liquid#8fe04a', s=(.8, .8, 1.5), seg=10)
        mould([cone((s*.105, -.200, .405), (s*.185, -.330, .425), .026, .024, br), cone((s*.185, -.330, .425), (s*.165, -.440, .300), .024, .021, lt), ell((s*.163, -.450, .285), (.027, .030, .034), k)], .012, .0095, 'fur~.4#ffffff', tol=.0008)
        fur(.030, (0, -.5, -.8), w=.4, n=90, lift=.5)
        for x, y, z, r_ in ((.040, -.243, .488, .0300), (.092, -.215, .492, .0205), (.040, -.208, .540, .0185), (.082, -.172, .532, .0150)):
            ball(r_*1.16, (s*x, y+r_*.42, z-r_*.04), 'gloss#1b1312', seg=18, rows=12)
            ball(r_, (s*x, y, z), 'gloss#7c0f0c', seg=20, rows=14)
            ball(r_*.62, (s*x*1.02, y-r_*.52, z+r_*.10), 'glow#ff3a22*.9', seg=14, rows=8)
            ball(r_*.2, (s*x+r_*.34, y-r_*.92, z+r_*.44), 'glow#ffffff', seg=7, rows=5)


@asset('creatures', 'corgi-dog', 'virtual-pet life-sim', 'pet animal')
def _():
    S.budget = 48000
    o, w, dk, lt = '#d07a26', '#fbf3e6', '#a85a1e', '#e6a04e'
    G = [cone((0, .20, .275), (0, -.12, .285), .112, .118, o), ell((0, .02, .300), (.108, .22, .100), dk), ell((0, .06, .185), (.088, .19, .050), w), ell((0, -.175, .255), (.096, .090, .118), w), cone((0, -.16, .33), (0, -.235, .425), .098, .080, o),
         cone((0, -.225, .33), (0, -.255, .39), .066, .058, w), ell((0, .245, .275), (.112, .085, .108), lt),
         ell((0, -.262, .480), (.106, .092, .086), o), ell((0, -.285, .452), (.104, .070, .056), o), ell((0, -.318, .440), (.066, .062, .050), w), cone((0, -.345, .450), (0, -.412, .436), .048, .032, w), ell((0, -.436, .445), (.022, .016, .016), w), ell((0, -.395, .412), (.024, .042, .014), w),
         dict(cone((0, -.300, .570), (0, -.372, .480), .009, .020, w, .012), w=0.), ell((0, .325, .325), (.034, .042, .038), w)]
    for s in sides():
        G += [cone((s*.072, -.145, .225), (s*.076, -.150, .110), .050, .032, o), cone((s*.076, -.150, .110), (s*.077, -.152, .045), .032, .029, w), cone((s*.077, -.158, .030), (s*.079, -.190, .026), .031, .027, w),
              ell((s*.072, .215, .215), (.060, .090, .092), o), cone((s*.082, .245, .150), (s*.084, .262, .085), .038, .028, lt), cone((s*.084, .262, .085), (s*.084, .245, .040), .027, .027, w), cone((s*.084, .240, .029), (s*.086, .200, .025), .030, .026, w),
              ell((s*.052, -.318, .438), (.036, .040, .032), w), ell((s*.040, -.338, .515), (.026, .022, .016), o), ell((s*.018, -.408, .432), (.017, .026, .019), w)]
        for i in range(3):
            G += [ell((s*(.079+(i-1)*.017), -.208, .020), (.0100, .015, .015), w), ell((s*(.086+(i-1)*.016), .182, .019), (.0098, .015, .0145), w)]
    cut = [ell((s*.0415, -.352, .489), (.0165, .017, .0145), k=.008) for s in sides()]+[cone((0, -.442, .422), (s*.024, -.405, .412), .0038, .003, k=.004) for s in sides()]
    V = mould(G, .026, .0085, 'fur~.35#ffffff', cut, tol=.0008, blur=.014, shade=lambda P: 1+.10*waves(P, 16, 3, 4))

    def comb(P):
        f = np.tile([0, .85, -.42], (len(P), 1))
        h = P[:, 1] < -.24
        f[h] = (P[h]-[0, -.46, .47])*[1.4, 1, .5]+[0, .02, .01]
        low = P[:, 2] < .15
        f[low] = [0, .15, -1]
        ch = (P[:, 1] < -.15) & (P[:, 2] < .37) & ~low
        f[ch] = [0, .10, -1]
        return f

    def long(P):
        L = np.full(len(P), .040)
        L[(P[:, 1] < -.13) & (P[:, 2] < .40) & (P[:, 2] > .15)] = .058
        L[(P[:, 1] > .24) & (P[:, 2] > .12)] = .054
        L[(P[:, 1] < -.27) & (P[:, 2] > .40)] = .024
        L[(P[:, 1] < -.36)] = .015
        L[P[:, 2] < .13] = .022
        return L
    clear = lambda P: (np.min([np.linalg.norm(P-[s*.0415, -.356, .489], axis=1) for s in sides()], 0) > .024) & (np.linalg.norm(P-[0, -.45, .440], axis=1) > .026) & (P[:, 2] > .02)
    fur(long, comb, n=2600, w=.70, lift=.20, where=clear, bend=.45)
    for s in sides():
        with at(s*.064, -.250, .518, (8, s*17, s*12), 1.28):
            # cupped ears: fur outside, bare pink inside
            def ear(u, v):
                a = math.pi*(u-.5)*(1.18-.3*v)
                r_ = .041*math.sqrt(max(1-v**2.3, 0))+.0008
                return r_*math.sin(a), .024*(1-v*.6)-.036*math.cos(a)*(1-v)**.5*.35+.010*v, .118*v
            p = sheet(ear, 16, 12, 'fur~.25#ffffff', .006, soft=70)
            half = len(p.V)//2
            k_ = np.arange(len(p.V)) < half
            q0 = np.array([ear(u, v)[1] for v in np.linspace(0, 1, 13) for u in np.linspace(0, 1, 17)])
            front_ = p.local[:half, 1].mean() < p.local[half:, 1].mean()
            paint(p, lambda P: np.where((~k_ if front_ else k_)[:, None], lin('#d8a392'), lin(o)*(1-.35*np.clip(P[:, 2]/.118, 0, 1)[:, None])))
            fur(.020, lambda P: np.tile([0, .1, 1.], (len(P), 1)), [p], 130, .6, .2)
            for i in range(7):
                pass
        eyeball((s*.0405, -.3455, .489), (s*.38, -1, .02), .0150, '#4a2a12', .55, .92, '#e8dccb', lid='skin#2a1a14', open_=.86)
        for i in range(5):
            a = math.radians(-24+12*i)
            q = np.array([s*.024, -.418, .432+.003*i])
            tube([q, q+[s*.040, .004, .010*math.sin(a)*2], q+[s*.078, .022, .030*math.sin(a)-.008]], [.0007, .0006, .0002], 'black', 4, 3)
        for i, (y, h) in enumerate(((-.224, .008), (.166, .008))):
            for j in range(3):
                x = s*((.079 if y < 0 else .086)+(j-1)*.017)
                tube([(x, y+.006, .018), (x, y-.004, .014), (x, y-.008, .006)], [.0042, .0035, .0008], 'gloss#3a2c26', 8, 2)
    with at(0, -.452, .449):
        mould([ell((0, 0, .003), (.0185, .011, .0105)), ell((0, -.002, -.007), (.010, .009, .008))], .006, .0022, 'gloss#1b1412', [ell((s*.0085, -.0095, .001), (.0042, .006, .0034), k=.002) for s in sides()], tol=.00015)
    paint(sheet(lambda u, v: ((2*u-1)*.0145*math.sqrt(max(0, 1-(v*1.02-.02)**6 if v < .98 else .04)), -.402-.050*v, .409-.030*v*v-.003*(1-(2*u-1)**2)), 8, 10, 'gloss#ffffff', .004, soft=75), lambda P: blend(np.exp(-(P[:, 0]/.0022)**2), '#e8707c', '#b84854'))
    with at(0, -.198, .358, (40, 0, 0)):
        torus(.0985, .0085, m='leather~.4#2f5a9a', seg=44, seg2=9)
        with at(0, -.100, -.004, (-40, 0, 0)):
            torus(.009, .0016, (0, -.004, -.008), 'steel', axis='x', seg=18, seg2=7)
            with at(0, -.007, -.034):
                extr(circ(.017, 28), .003, m='gold', plane='xz', b=.0008)
                text('B', .017, (0, -.0022, -.0085), 'gold#8a5a16', t=.0010)
    # a corgi stands low: shorten the legs
    for p in S.parts:
        p.V[:, 2] -= .062*np.clip((p.V[:, 2]-.050)/.11, 0, 1)


@asset('creatures', 'clownfish', 'fishing virtual-pet walking-sim', 'animal sea fish')
def _():
    S.budget = 30000
    oc, kc, wc = lin('#ee6f14'), lin('#14100e'), lin('#f4f3ec')
    st = [(-.0560, .0026, .0030, .0365), (-.0545, .0050, .0066, .0370), (-.0500, .0080, .0114, .0380), (-.0420, .0108, .0172, .0390), (-.0300, .0131, .0222, .0396), (-.0150, .0143, .0256, .0400), (.0000, .0137, .0258, .0402), (.0140, .0117, .0228, .0402), (.0260, .0085, .0164, .0402), (.0360, .0055, .0108, .0402), (.0430, .0034, .0088, .0402), (.0470, .0022, .0086, .0402)]
    st = np.array(st)
    from scipy.interpolate import PchipInterpolator
    f = PchipInterpolator(st[:, 0], st[:, 1:])
    Y, a = np.r_[-.0560, -.0555, np.linspace(-.0545, .047, 62)], np.arange(44)*TAU/44
    R = [np.c_[f(y)[0]*np.sign(np.cos(a))*np.abs(np.cos(a))**.95, np.full(44, y), f(y)[2]+f(y)[1]*np.sin(a)] for y in Y]
    p = loft(R, 'gloss~.2#ffffff', soft=80)

    def coat(P):
        y, z = P[:, 1], (P[:, 2]-.040)/.026
        c = np.tile(oc, (len(P), 1))*np.clip(1.02+.22*(-z)-.10*(z > .6), .7, 1.35)[:, None]
        c = c*(1+.10*np.sin(y*2300+np.where(np.sin(z*30) > 0, 0, math.pi))*np.sin(z*30))[:, None]
        for y0, w_, bow in ((-.0290, .0052, .0048), (.0040, .0070, -.0070), (.0375, .0034, .0)):
            d = np.abs(y-(y0+bow*(1-z*z)))
            wd = w_*(1+.16*np.sin(z*5+y0*90))
            c = np.where((d < wd+.0017)[:, None], kc, c)
            c = np.where((d < wd)[:, None], wc*(1-.12*np.abs(z))[:, None], c)
        return c
    paint(p, coat)
    dark, hot, edge = '#d9560c', '#ff9a34', '#120e0c'
    top = lambda y: f(y)[2]+f(y)[1]

    def dorsal(u, v):
        y = -.022+.052*v
        h = np.interp(v, (0, .12, .42, .55, .74, .92, 1), (.003, .0105, .0105, .0072, .0125, .0095, .002))
        return .0008*math.sin(v*18)*u, y+.010*u, top(y)-.0012+h*u*1.06

    def anal(u, v):
        y = .006+.024*v
        h = np.interp(v, (0, .25, .7, 1), (.002, .010, .009, .002))
        return .0006*math.sin(v*14)*u, y+.008*u, f(y)[2]-f(y)[1]+.0012-h*u

    def tail(u, v):
        q = 2*v-1
        return .0022*math.sin(q*4+u*2)*u, .0455+u*(.0235-.0035*(1-q*q)), .0402+q*(.0075+.0085*u**.8)
    rayfin(dorsal, 9, 44, 15, dark, hot, depth=.0007, t=.0006, edge=edge)
    rayfin(anal, 8, 26, 9, dark, hot, depth=.0007, t=.0006, edge=edge)
    rayfin(tail, 10, 40, 13, dark, hot, depth=.0008, t=.0007, edge=edge)
    for s in sides():
        with node(f"fin_{'l' if s > 0 else 'r'}", s*.0125, -.0175, .0350, (0, 0, -s*34)):
            rayfin(lambda u, v: (s*(.0008+.0035*u*math.sin(v*math.pi)), .021*u*(.62+.38*math.sin(v*math.pi)), (2*v-1)*(.0035+.0105*u**.7)), 9, 28, 11, dark, hot, depth=.0006, t=.0005, edge=edge)
        with at(s*.0050, -.0120, .0160, (0, s*16, 0)):
            rayfin(lambda u, v: (0, -.002+.010*v+.009*u, -.0165*u*(1-.35*v)), 7, 14, 6, dark, hot, depth=.0006, t=.0005, edge=edge)
        x = f(-.0445)[0]
        eyeball((s*(x-.0014), -.0445, .0440), (s*1, -.28, .06), .0043, '#e8872a', .62, .82, '#2a1a10', seg=26)
        torus(.0043, .0006, (s*(x+.0004), -.0446, .0440), 'gloss#c2560e', (0, 0, s*-16), 24, 7, axis='x')
        # gill cover, nostril and lips
        g = [(s*(f(y)[0]*math.cos(t)+.0002), y, f(y)[2]+f(y)[1]*math.sin(t)) for t, y in ((1.0, -.0345), (.55, -.0322), (0, -.0312), (-.55, -.0322), (-1.0, -.0352))]
        tube(g, [.0002, .0005, .0007, .0005, .0002], 'gloss#1a120e', 7, 5)
        ball(.0006, (s*.0056, -.0522, .0428), 'black', seg=7, rows=5)
    tube([(-.0046, -.0535, .0360), (-.0026, -.0560, .0356), (0, -.0568, .0356), (.0026, -.0560, .0356), (.0046, -.0535, .0360)], [.0005, .0011, .0013, .0011, .0005], 'gloss#f08a3a', 9, 4)
    tube([(-.0044, -.0532, .0347), (-.0024, -.0552, .0338), (0, -.0559, .0336), (.0024, -.0552, .0338), (.0044, -.0532, .0347)], [.0005, .0010, .0012, .0010, .0005], 'gloss#d9640f', 9, 4)


@asset('creatures', 'barn-owl', 'open-world-adventure walking-sim virtual-pet', 'animal bird')
def _():
    S.budget = 48000
    w, t, dk, gy = '#f5eee0', '#c08c4a', '#8a5a2a', '#8f8a86'
    V = mould([ell((0, .015, .215), (.074, .070, .118), t), ell((0, -.018, .200), (.064, .056, .112), w), ell((0, .0, .335), (.066, .064, .060), t), cone((0, .01, .27), (0, .0, .32), .060, .056, t), cone((0, .070, .115), (0, .115, .040), .040, .022, t)]
              + [cone((s*.034, -.008, .110), (s*.036, -.016, .052), .029, .012, w) for s in sides()], .022, .0085, 'fur~.3#ffffff', tol=.0006, blur=.012)
    P, F = S.parts[-1].V, S.parts[-1].F
    N = np.zeros_like(P)
    q = np.cross(P[F[:, 1]]-P[F[:, 0]], P[F[:, 2]]-P[F[:, 0]])
    for i in range(3):
        np.add.at(N, F[:, i], q)
    N /= np.maximum(np.linalg.norm(N, axis=1), 1e-12)[:, None]
    # body feathers in even rows, small ones first at the head
    r = np.random.default_rng(12)
    pick_, last = [], np.zeros((0, 3))
    ctr = P[F].mean(1)
    area = np.linalg.norm(q, axis=1)
    cand = r.choice(len(F), 9000, p=area/area.sum())
    bb = r.random((9000, 2))
    bb = np.where(bb.sum(1, keepdims=True) > 1, 1-bb, bb)
    C_ = P[F[cand, 0]]+(P[F[cand, 1]]-P[F[cand, 0]])*bb[:, :1]+(P[F[cand, 2]]-P[F[cand, 0]])*bb[:, 1:]
    M_ = N[F[cand, 0]]
    keep = []
    from scipy.spatial import cKDTree
    gap = np.where(C_[:, 2] > .30, .0082, .0115)
    grid = np.empty((0, 3))
    for i in range(len(C_)):
        if C_[i, 2] < .055 or (C_[i, 2] > .29 and C_[i, 1] < -.040):
            continue
        if keep and np.min(((np.array([C_[j] for j in keep[-700:]])-C_[i])**2).sum(1)) < gap[i]**2:
            continue
        keep.append(i)
        if len(keep) >= 860:
            break
    C_, M_ = C_[keep], M_[keep]
    o_ = np.argsort(C_[:, 2])
    C_, M_ = C_[o_], M_[o_]
    face = C_[:, 1]+.25*(C_[:, 2]-.2) < -.018
    back = np.where(face[:, None], lin(w), blend(np.clip(.5+.6*waves(C_, 20, 5, 4), 0, 1), dk, t, '#d9ac6c'))
    ends = np.where(face[:, None], np.where((r.random(len(C_)) < .16)[:, None], lin('#a87c48'), lin('#ffffff')), np.where((r.random(len(C_)) < .3)[:, None], lin(gy), lin('#e4c08a')))
    size = np.where(C_[:, 2] > .30, .021, .032)
    plumage(C_+M_*.0012, np.tile([0, .10, -1.], (len(C_), 1)), M_, size*1.15, size*.95, back, ends, .20, .08)
    # facial disc: rings of fine feathers round each eye, a heart-shaped rim
    for s in sides():
        c0 = np.array([s*.0285, -.0600, .3420])
        nn = np.array([s*.30, -1, .02])
        nn /= np.linalg.norm(nn)
        e1 = np.cross([0, 0, 1.], nn)
        e1 /= np.linalg.norm(e1)
        e2 = np.cross(nn, e1)
        for k_, (rr, l, m_) in enumerate(((.0315, .015, 26), (.0225, .016, 22), (.0135, .015, 18))):
            an = np.arange(m_)*TAU/m_+k_*.2
            dirs = np.cos(an)[:, None]*e1+np.sin(an)[:, None]*e2
            stretch = 1+.16*np.sin(an)-.10*(np.cos(an)*s*np.sign(e1[0]) < 0)
            plumage(c0+dirs*(rr*stretch)[:, None]-nn*(.006*rr/.03-.001), dirs, np.tile(nn, (m_, 1)), l*1.1, .0125, lin(w), lin('#c08a48') if k_ == 0 else lin('#ffffff'), .10, -.10)
        ball(.0150, c0+nn*.0005, 'cloth~.2#d8b088', s=(1, .5, 1), seg=20, rows=12)
        eyeball(c0+nn*.0022, nn, .0118, '#2a1710', .72, .94, '#1a100c', lid='cloth~.2#d9c2a4', open_=1.05)
        # folded wing: coverts, then long barred flight feathers
        with node(f"wing_{'l' if s > 0 else 'r'}", s*.068, .010, .275, (4, s*5, 0)):
            mould([ell((0, .012, -.045), (.020, .052, .062), t), cone((0, .020, -.07), (s*-.006, .075, -.165), .018, .006, t)], .02, .0085, 'fur~.3#ffffff', tol=.0008)
            for row, (z0, z1, n_, L, W, a_, b_) in enumerate(((-.075, -.150, 9, .115, .024, dk, '#b98a52'), (-.050, -.112, 9, .072, .023, '#a87038', '#e2bd84'), (-.024, -.080, 9, .046, .021, t, gy), (-.004, -.052, 9, .034, .019, '#b8803c', '#ecd3a4'), (.012, -.028, 8, .026, .016, t, '#f0dcb4'))):
                k_ = np.linspace(0, 1, n_)
                Q = np.c_[s*(.0215-.0035*np.abs(2*k_-1)**2+.0032*(row)-.005*k_), -.034+.078*k_, z0+(z1-z0)*(.25*k_)]
                D = np.c_[-s*.10*np.ones(n_), .34+.32*k_, -1.05+.1*k_]
                plumage(Q, D, np.tile([s, -.12, .06], (n_, 1)), L*(.92+.3*k_), W*1.25, blend(k_*.6+.2*(row % 2), a_, t), lin(b_), .05, .07, 'barred' if row < 2 else 'feather', seg=4)
        # feathered shanks, scaled toes, talons on the branch
        for k_ in range(9):
            a = k_*TAU/9
            plumage(np.array([[s*.035+.017*math.cos(a), -.012+.017*math.sin(a), z] for z in (.105, .080, .060)]), np.tile([.1*math.cos(a), .1*math.sin(a), -1], (3, 1)), np.tile([math.cos(a), math.sin(a), .1], (3, 1)), .032, .018, lin(w), None, .10, .10)
        for k_ in range(4):
            a = math.radians((-128, -90, -52, 90)[k_])
            dd = np.array([math.cos(a)*s if k_ < 3 else 0, math.sin(a), 0])
            b0 = np.array([s*.035, -.014, .036])
            q = spline([b0, b0+dd*.016+[0, 0, .004], b0+dd*.030+[0, 0, -.004], b0+dd*.036+[0, 0, -.018]], 4)
            u = np.linspace(0, 1, len(q))
            tube(q, (.0062-.0016*u)*(1+.08*np.cos(u*50)), 'scale~.12#c9a878', 10, 0)
            e = q[-1]
            tube([e+[0, 0, .003], e+dd*.004+[0, 0, -.007], e+dd*-.002+[0, 0, -.017]], [.0044, .0030, .0004], 'gloss#1f1916', 9, 3)
    q = spline([(0, -.0600, .3420), (0, -.0790, .3340), (0, -.0830, .3200), (0, -.0770, .3095)], 5)
    tube(q, np.linspace(.0078, .0007, len(q)), 'gloss#e9d2b4', 12, 0, flat=.8)
    plumage(np.array([[x, -.0655-.004*(1-abs(x)/.006), .352-.004*i] for i in range(4) for x in (-.006, 0, .006)]), np.tile([0, -.35, -1], (12, 1)), np.tile([0, -1, .25], (12, 1)), .018, .011, lin('#efe2cc'), lin('#ffffff'), .1, .1)
    tq = np.linspace(-1, 1, 9)
    plumage(np.c_[tq*.024, .062+.012*(1-tq**2), .105-.004*np.abs(tq)], np.c_[tq*.16, np.full(9, .42), np.full(9, -1.)], np.tile([0, 1, .42], (9, 1)), .125, .030, blend(np.abs(tq), t, dk), lin('#e4c08a'), .05, .04, 'barred', seg=4)
    # the perch
    q = spline([(-.225, -.004, .004), (-.10, -.018, .018), (0, -.012, .016), (.10, -.016, .016), (.225, .004, .010)], 8)
    u = np.linspace(0, 1, len(q))
    tube(q, .0185+.0025*np.sin(u*21)+.002*np.sin(u*47), 'bark~.5#6a5038', 18, 0)
    for s in sides():
        with at(*(q[0] if s < 0 else q[-1]), rot=(0, s*90, 0)):
            cyl(.0150, .003, m='wood~.4#caa878', seg=18)
    tube([(.13, -.018, .022), (.165, -.045, .062), (.190, -.050, .108)], [.0095, .0065, .003], 'bark~.5#6a5038', 9, 5)
    foliage([((.188, -.050, .106), 1), ((.170, -.040, .075), 1)], .030, 30, .030, .015, tint=('#3f6a2a', '#93b850'))
    moss(.034, (-.13, -.014, .040), (1.6, .8, .2))


@asset('creatures', 'stone-golem', 'soulslike loot-action-rpg god-game', 'enemy boss monster')
def _():
    S.budget = 48000
    a, b, c, e = 'stone~.6#8b877d', 'stone~.6#77736b', 'stone~.6#9c978a', 'glow#46ffd0*1.3'
    j = [0]

    def r(sx, sy, sz, x, y, z, m=None, rot=(0, 0, 0), cuts=17):
        j[0] += 1
        k = 1.16 if max(sx, sy) > .3 else 1.06
        cuts = min(cuts, 14)
        rock(sx*k, sy*k, sz*k, (x, y, max(0, z-sz*(k-1)/2)), m or (a, b, c)[j[0] % 3], rot, seed=j[0]*7, cuts=cuts, sub=3 if max(sx, sy, sz) > .59 else 2, soft=24)
    # joints glow through the cracks between the boulders
    for p, k in (((0, .02, 1.50), .36), ((0, .02, 1.05), .25), ((0, .04, 2.12), .20)):
        blob(k, p, e, (1, .8, .8), n=.1, sub=2)
    r(1.42, .98, .78, 0, .02, 1.62)
    r(.70, .52, .50, -.32, -.34, 1.56, c)
    r(.66, .50, .48, .33, -.35, 1.58, a)
    r(.98, .74, .40, 0, .02, 1.20, b)
    r(1.0, .74, .50, 0, .02, .80, a)
    r(.56, .44, .30, 0, -.16, 1.36, c)
    r(1.0, .5, .5, 0, .36, 1.75, b)
    # head: brow, cheeks and jaw as separate stones
    r(.54, .52, .40, 0, -.14, 2.24, a)
    r(.60, .22, .15, 0, -.42, 2.44, b, (10, 0, 0))
    r(.42, .30, .20, 0, -.36, 2.07, c)
    r(.15, .14, .20, 0, -.47, 2.26, a)
    for s in sides():
        r(.18, .20, .17, s*.19, -.36, 2.24, c)
        ball(.060, (s*.115, -.475, 2.395), e, s=(1.25, .7, .75), seg=16, rows=10)
        r(.13, .12, .30, s*.24, -.05, 2.52, b, (-14, s*22, 0))
        # shoulders, arms and fists
        blob(.17, (s*.80, .04, 1.76), e, n=.1, sub=2)
        r(.74, .70, .56, s*.96, .0, 1.78, a)
        r(.40, .42, .28, s*1.05, -.02, 2.20, b, (0, s*14, 0))
        blob(.105, (s*1.06, .02, 1.70), e, n=.1, sub=2)
        r(.50, .50, .52, s*1.08, -.02, 1.22, c)
        blob(.115, (s*1.10, -.04, 1.20), e, n=.1, sub=2)
        r(.60, .56, .62, s*1.13, -.12, .56, a)
        r(.30, .18, .40, s*1.24, -.36, .66, b)
        r(.52, .46, .24, s*1.12, -.18, .34, b)
        for k in range(3):
            r(.17, .24, .19, s*(.95+.175*k), -.42, .30, c)
            r(.15, .20, .17, s*(.95+.170*k), -.46, .13, a)
        r(.18, .30, .18, s*.80, -.28, .24, b, (0, 0, s*28))
        # legs
        blob(.12, (s*.34, .04, .86), e, n=.1, sub=2)
        r(.54, .58, .52, s*.36, .0, .42, c)
        r(.34, .20, .22, s*.37, -.28, .50, b)
        blob(.11, (s*.38, .03, .42), e, n=.1, sub=2)
        r(.58, .72, .36, s*.40, -.05, 0, a)
        for k in range(3):
            r(.18, .22, .17, s*.40+(k-1)*.185, -.42, 0, c)
    # carved chest: a ring of runes round a core gem
    with at(0, -.625, 1.70, (6, 0, 0)):
        torus(.150, .026, (0, 0, 0), 'stone~.6#5e5b54', axis='y', seg=36, seg2=10)
        ball(.118, (0, .010, 0), 'gem#1fc8a0', s=(1, .55, 1), seg=28, rows=16)
        ball(.070, (0, -.022, 0), e, s=(1, .6, 1), seg=18, rows=10)
        for i in range(4):
            q = math.radians(45+90*i)
            box(.05, .06, .09, (.150*math.cos(q), -.012, .150*math.sin(q)), 'bronze', (0, 45-90*i, 0), b=.010, c=True)
    for i, (x, y, z, k, tl) in enumerate(((-.46, -.545, 1.72, .17, 6), (.48, -.545, 1.74, .17, -6), (-.98, -.345, 1.98, .20, 4), (.98, -.345, 1.98, .20, -4), (-1.12, -.418, .86, .17, 0), (1.12, -.418, .86, .17, 0), (-.37, -.375, .62, .10, 0), (.37, -.375, .62, .10, 0))):
        rune(i, k, (x, y+.03, z), e, (0, tl, 0))
    for i in range(3):
        tube([(-.5+.44*i, -.34, 1.26), (-.44+.44*i, -.40, 1.36), (-.47+.44*i, -.44, 1.47)], [.004, .014, .004], e, 6, 4)
    # what has grown on it
    for x, y, z, k in ((-.34, .16, 2.40, .30), (.46, .26, 2.35, .26), (1.02, .02, 2.60, .24), (-1.02, .04, 2.60, .25), (0, .02, 2.80, .19), (-1.12, -.10, 1.28, .16), (.42, -.10, .44, .15), (.05, .42, 2.36, .24)):
        moss(k, (x, y, z), (1.1, .95, .24))
    for x, y, z, n_ in ((-1.00, .05, 2.52, 26), (.45, .28, 2.24, 24), (1.02, .05, 2.52, 20), (-.30, .28, 2.26, 22), (.02, .02, 2.68, 14)):
        tuft(n_, .20, .017, .10, at_=(x, y, z-.05), seg=4)
    for s, x, y, z in ((1, .72, -.36, 1.98), (-1, -.70, -.36, 2.0), (1, 1.30, -.12, 1.98)):
        q = spline([(x, y+.20, z+.12), (x, y, z), (x+s*.03, y-.05, z-.28), (x+s*.01, y-.02, z-.52)], 5)
        tube(q, np.linspace(.011, .004, len(q)), 'bark~.4#54462c', 7, 0)
        for i in range(1, len(q)):
            for o in sides():
                leaf(.075, .050, q[i]+[o*.01, -.012, 0], 'leaf', (20, 28+rand(-15, 15), -90+o*50), tint=('#3a5c22', '#7fa544'))
    for x, y, z in ((-.92, -.18, 2.50), (-.84, -.10, 2.50), (.40, .12, 2.28)):
        lathe([(0, 0), (.013, 0), (.009, .075), (0, .075)], (x, y, z), 'plaster#e6dac0', 10)
        lathe([(0, .012), (.045, 0), (.040, .022), (.020, .040), (0, .045)], (x, y, z+.066), 'gloss#c2482a', 16)


@asset('creatures', 'sea-turtle', 'open-world-adventure fishing walking-sim', 'animal ocean reptile')
def _():
    S.budget = 46000
    s1, s2, s3 = '#5f7a56', '#e0d6a6', '#33442f'

    def cells_(P):
        # the pale net between dark scales on head and flippers
        from scipy.spatial import cKDTree
        g = np.random.default_rng(6)
        lo, hi = P.min(0), P.max(0)
        pts = lo+(hi-lo)*g.random((1500, 3))
        d, _ = cKDTree(pts).query(P, k=2)
        return np.clip((d[:, 1]-d[:, 0])/.011, 0, 1)

    def net(P):
        e = cells_(P)[:, None]
        c = lin('#c9c690')*(1-e)+blend(np.clip(.5+.7*waves(P, 6, 4, 3), 0, 1), s3, s1)*e
        under = np.clip((.118-P[:, 2])/.03, 0, 1)[:, None]*.75
        return c*(1-under)+lin(s2)*under
    G = [ell((0, .0, .135), (.235, .305, .048)), cone((0, -.27, .150), (0, -.385, .185), .062, .052), ell((0, -.440, .196), (.054, .070, .050)), ell((0, -.492, .184), (.034, .036, .030)), cone((0, .28, .120), (0, .375, .095), .030, .008)]
    for s in sides():
        G += [cone((s*.185, -.200, .150), (s*.300, -.275, .150), .046, .040), ell((s*.022, -.462, .222), (.024, .034, .020))]
        # blade-like flippers built from flat ellipsoids
        fl = spline([(s*.290, -.270, .150), (s*.430, -.235, .128), (s*.545, -.120, .092), (s*.610, .030, .058)], 5)
        for i, q in enumerate(fl):
            t = i/(len(fl)-1)
            G.append(ell(q, (.052*(1-.62*t)+.012, .062*(1-.55*t)+.010, .021*(1-.62*t)+.004), rot=(0, s*12, s*(-28+68*t))))
        rf = spline([(s*.165, .215, .135), (s*.245, .300, .112), (s*.300, .390, .078)], 4)
        for i, q in enumerate(rf):
            t = i/(len(rf)-1)
            G.append(ell(q, (.045*(1-.25*t), .055*(1-.2*t), .020*(1-.55*t)), rot=(0, s*10, s*(-34+10*t))))
    cut = [ell((s*.047, -.468, .212), (.0135, .0165, .0135), k=.006) for s in sides()]+[cone((s*.004, -.526, .172), (s*.047, -.455, .168), .0036, .0028, k=.004) for s in sides()]+[ell((s*.010, -.525, .190), (.0036, .006, .0030), k=.002) for s in sides()]
    V = mould(G, .022, .0092, 'gloss~.3#ffffff', cut, tol=.0007)
    p = S.parts[-1]
    refine(p, .017, 24000)
    paint(p, net)
    S.parts[-1].mat = 'skin~2#ffffff'
    for s in sides():
        eyeball((s*.0425, -.467, .212), (s*1, -.30, .10), .0132, '#3a2a18', .7, .9, '#0f0b09', lid='skin#5a6a48', open_=.80)

    def top(x, y):
        q = 1-(x/.272)**2-((y-.01)/(.352-.03*(y > 0)))**2
        return .150+.128*math.sqrt(max(0, q))**.92
    ball(1, (0, .01, .150), 'gloss#2c2014', s=(.264, .338, .118), lo=0, seg=40, rows=18)

    def scute(P, key, h=.0085):
        """A horny plate: outline P draped on the dome, raised, ringed with growth lines, rayed with colour."""
        P = np.asarray(P, float)
        c = P.mean(0)
        d = np.vstack([P[i]+(P[(i+1) % len(P)]-P[i])*t for i in range(len(P)) for t in (0, .25, .5, .75)])
        f_ = (1.0, .955, .90, .72, .70, .48, .46, .22, .04)
        z_ = (-.010, .55, 1., 1.03, .93, 1.08, .98, 1.12, 1.14)
        R = [[(*(c+(q-c)*f), top(*(c+(q-c)*f))+h*z) for q in d] for f, z in zip(f_, z_)]
        k = len(S.parts)
        loft(R, 'gloss~.4#ffffff', soft=34)
        an = lambda Q: np.arctan2(Q[:, 1]-c[1]-.02, Q[:, 0]-c[0])
        rad = lambda Q: np.hypot(Q[:, 0]-c[0], Q[:, 1]-c[1])/np.abs(d-c).max()
        paint(S.parts[k], lambda Q: blend(np.clip(.42+.34*np.sin(an(Q)*9+key*2)+.24*np.sin(an(Q)*17+key)-.20*rad(Q)+.2*waves(Q, 9, key, 3), 0, 1), '#3a2412', '#6e4320', '#a8702c', '#d9a950'))
    ys = np.array([-.305, -.205, -.085, .040, .160, .262])
    hw = np.array([.045, .062, .072, .070, .058, .040])
    g = .0035
    mids = [.5*(a+b) for a, b in zip(ys, ys[1:])]
    for i in range(5):
        y0, y1, ym = ys[i]+g, ys[i+1]-g, mids[i]
        scute([(-hw[i]*.62, y0), (hw[i]*.62, y0), (hw[i]*1.10+.006, ym), (hw[i+1]*.62, y1), (-hw[i+1]*.62, y1), (-hw[i]*1.10-.006, ym)], i)
    edge = lambda y, k: k*.272*math.sqrt(max(0, 1-((y-.01)/(.352-.03*(y > 0)))**2))
    rows = np.array([-.262, -.145, -.022, .100, .212])
    for s in sides():
        for i in range(4):
            y0, y1 = rows[i]+g, rows[i+1]-g
            x = lambda y: np.interp(y, [ys[0], mids[0], ys[1], mids[1], ys[2], mids[2], ys[3], mids[3], ys[4], mids[4], ys[5]], [hw[0]*.62, hw[0]*1.1+.006, .040, hw[1]*1.1+.006, .046, hw[2]*1.1+.006, .044, hw[3]*1.1+.006, .037, hw[4]*1.1+.006, .025])+.0045
            m = .5*(y0+y1)
            P = [(x(y0), y0), (x(m), m), (x(y1), y1), (edge(y1, .80), y1), (edge(m, .815), m), (edge(y0, .80), y0)]
            P = [(s*a, b) for a, b in P]
            scute(P if s < 0 else P[::-1], 7+i+5*(s > 0))
        # marginal plates round the rim
        an = np.radians(np.linspace(-84, 86, 12))
        for i in range(11):
            a0, a1 = an[i]+.018, an[i+1]-.018
            ell_ = lambda t, k: (s*k*.290*math.cos(t), .01+k*(.366-.03*(t > 0))*math.sin(t))
            def rim(u, v):
                t = a0+(a1-a0)*u
                k = .80+.24*v
                x_, y_ = ell_(t, k)
                return x_, y_, (top(x_, y_)+.0065 if k < .92 else .150+.052*max(0, 1-(k-.80)/.24)**.7+.003)
            q = sheet(rim if s > 0 else (lambda u, v: rim(1-u, v)), 5, 6, 'gloss~.4#ffffff', .006, soft=45)
            paint(q, lambda Q: blend(np.clip(.5+.5*waves(Q, 11, i, 3)+.25*np.sin(np.arctan2(Q[:, 1], Q[:, 0])*60), 0, 1), '#3a2412', '#8a5a28', '#d0a050'))
    # pale belly plates and a few barnacles
    for i in range(5):
        for s in sides():
            y0 = -.235+i*.100
            w_ = .165*math.sqrt(1-((y0+.05)/.33)**2)
            box(w_-.006, .090, .012, (s*w_/2, y0+.05, .082), 'leather~.6#e6dcae', b=.005)
    for x, y in ((.10, .20), (.13, .17), (-.17, -.10), (.055, .235)):
        with at(x, y, top(x, y)+.006):
            lathe([(0, .003), (.004, .009), (.0065, .008), (.013, 0), (0, 0)], m='bone#d9d2c0', seg=14, flute=(7, .10))


@asset('creatures', 'skeleton-warrior', 'dungeon-crawler soulslike isometric-crpg', 'enemy undead')
def _():
    S.budget = 50000
    b, bd, lt = '#d8ccac', '#a8936a', '#e8dfc4'
    age = lambda P: (1+.14*waves(P, 11, 3, 4))*(1-.20*np.clip(waves(P, 34, 8, 3), 0, 1))

    def bone(p, q, r, ends=1.75, twist=0., k=None):
        """Long bone: thin shaft, twin knuckles at each end."""
        p, q = np.array(p, float), np.array(q, float)
        d = (q-p)/np.linalg.norm(q-p)
        x = np.cross(d, [0, 1, 0]) if abs(d[1]) < .9 else np.array([1., 0, 0])
        x /= np.linalg.norm(x)
        G = [cone(p+d*r*2, (p+q)/2, r*1.08, r*.80, b), cone((p+q)/2, q-d*r*2, r*.80, r*1.02, b)]
        for e in (p, q):
            G += [ell(e+x*r*.85, r*ends*.72, bd), ell(e-x*r*.85, r*ends*.66, bd)]
        mould(G, r*.8, max(.0058, r*.42), 'bone#ffffff', tol=.0006, blur=r, shade=age)
    # skull and jaw
    with at(0, -.020, 1.625, (6, 0, -8)):
        G = [ell((0, .018, .040), (.071, .092, .073), b), ell((0, -.040, -.006), (.052, .046, .050), b), ell((0, -.066, -.046), (.031, .026, .024), lt), cone((-.045, -.066, .032), (.045, -.066, .032), .0125, None, b), cone((0, -.076, .022), (0, -.088, .004), .007, .006, b)]
        for s in sides():
            G += [cone((s*.040, -.062, -.014), (s*.066, -.010, -.008), .0095, .0075, b), ell((s*.036, -.066, -.014), (.017, .016, .013), b), ell((s*.060, -.012, .032), (.012, .030, .030), bd)]
        cut = [ell((s*.0285, -.088, .010), (.0185, .030, .0165), k=.008) for s in sides()]+[cone((s*.004, -.098, -.020), (s*.0065, -.094, -.031), .0048, .0060, k=.004) for s in sides()]+[ell((s*.064, -.030, .012), (.008, .020, .017), k=.008) for s in sides()]
        cut += [cone((.020, -.075, .090), (.046, -.030, .108), .0022, .0012, k=.003), cone((.046, -.030, .108), (.040, .015, .112), .0012, .0018, k=.003)]
        mould(G, .012, .0044, 'bone#ffffff', cut, tol=.00025, blur=.006, shade=age)
        J = [cone((s*.056, -.012, -.022), (s*.050, -.022, -.070), .0085, .0095, bd) for s in sides()]+[cone((s*.050, -.022, -.070), (s*.014, -.076, -.094), .0105, .0115, b) for s in sides()]+[cone((-.014, -.078, -.094), (.014, -.078, -.094), .0125, None, b)]
        mould(J, .008, .0046, 'bone#ffffff', tol=.0003, blur=.006, shade=age)
        for i in range(10):
            a = math.radians(-90+(i-4.5)*14)
            x, y = .0300*math.cos(a), -.0480+.0390*math.sin(a)
            if i != 7:
                box(.0072, .0070, .0125, (x, y, -.0720), 'bone#ede3c4', (0, 0, math.degrees(a)+90), b=.0022, taper=1.25)
            if i != 2:
                box(.0068, .0066, .0120, (x*1.02, y*1.0+.001, -.0880), 'bone#e4d8b6', (0, 0, math.degrees(a)+90), b=.0022, taper=.82)
        for s in sides():
            ball(.0070, (s*.0285, -.066, .010), 'glow#5fd8ff*1.5', seg=14, rows=9)
            ball(.0165, (s*.0285, -.058, .010), 'black', seg=14, rows=9)
        # dented iron cap with a nasal bar
        p = sheet(lambda u, v: tuple(np.array([.0785*math.cos(u*TAU), .100*math.sin(u*TAU)+.018, 0])*(math.sin(.06+v*1.50)+.03*(v > .95))+np.array([0, 0, .040+.092*math.cos(.06+v*1.50)-.006*math.sin(u*TAU*2+1)*v])), 44, 12, 'rust~.6#6f6660', .0045, soft=60)
        torus(1, .055, (0, .018, .046), 'iron#5d5650', seg=44, seg2=8) if 0 else tube([(.0825*math.cos(t), .1045*math.sin(t)+.018, .0455-.006*math.sin(t*2+1)) for t in np.linspace(0, TAU, 40, endpoint=False)], .0062, 'iron#5d5650', 9, 0, True)
        extr([(-.007, .052), (.007, .052), (.0085, .010), (0, -.004), (-.0085, .010)], .006, (0, -.094, 0), 'iron#5d5650', 'xz', b=.002)
        for i in ring(10, 0):
            pass
        for t in np.arange(10)*TAU/10:
            ball(.0048, (.0880*math.cos(t), .110*math.sin(t)+.018, .0455-.006*math.sin(t*2+1)), 'rust', seg=9, rows=6)
    # spine: drum, wings and spur to every vertebra
    sp = lambda z: .030-.030*math.sin((z-.95)*5.2)
    for i in range(13):
        z = .965+i*.0445
        k = 1.15-.035*i
        with at(0, sp(z), z, (6*math.sin(i*.6), 0, 0)):
            lathe([(0, 0), (.0215*k, 0), (.0235*k, .004), (.0190*k, .013), (.0190*k, .020), (.0235*k, .029), (.0215*k, .033), (0, .033)], m='bone#cbbc96', seg=16)
            tube([(0, .014*k, .016), (0, .040*k, .008), (0, .054*k, -.006)], [.009*k, .0065*k, .003], 'bone#bba980', 8, 3)
            for s in sides():
                tube([(s*.014*k, .010, .018), (s*.036*k, .020, .020)], [.0070*k, .0035], 'bone#bba980', 8, 0)
    # ribs, each its own size, two broken
    for s in sides():
        for i, w in enumerate((.098, .120, .134, .142, .143, .136, .118, .088)):
            z = 1.135+i*.040
            y0 = sp(z)
            if (s, i) == (1, 2):
                pts = [(0, y0, z+.03), (s*w*.72, y0+.035, z+.034), (s*w, y0-.020, z+.006)]
            else:
                pts = [(0, y0, z+.03), (s*w*.72, y0+.035, z+.034), (s*w, y0-.020, z+.006), (s*w*.86, -.080, z-.020), (s*w*.42, -.112, z-.018), (s*.016, -.118+.010*(i > 5), z-.004+.012*(i < 3))]
            q = spline(pts, 6)
            u = np.linspace(0, 1, len(q))
            tube(q, .0088*(1-.25*u), 'bone#cfc19c' if i % 2 else 'bone#d8ccac', 9, 0, flat=.62)
    mould([block_((0, -.118, 1.29), (.013, .0055, .100), .005, b), ell((0, -.116, 1.405), (.024, .010, .018), b), cone((0, -.118, 1.19), (0, -.110, 1.155), .008, .003, bd)], .01, .0055, 'bone#ffffff', tol=.0003, shade=age)
    # pelvis
    G = [ell((0, .032, .955), (.038, .022, .045), bd)]
    for s in sides():
        G += [cone((s*.030, .030, .965), (s*.098, .005, 1.000), .017, .015, b), cone((s*.098, .005, 1.000), (s*.112, -.045, .965), .015, .010, b), cone((s*.112, -.045, .965), (s*.078, -.020, .895), .010, .023, b), cone((s*.078, -.020, .890), (s*.018, -.052, .875), .014, .010, b), cone((s*.074, .000, .885), (s*.040, .012, .845), .014, .010, bd), ell((s*.066, .012, .975), (.040, .014, .034), b)]
    mould(G, .016, .0065, 'bone#ffffff', tol=.0005, blur=.01, shade=age)
    for s in sides():
        tube([(s*.014, -.112, 1.425), (s*.070, -.092, 1.437), (s*.125, -.030, 1.450), (s*.175, .004, 1.442)], [.0095, .0075, .0080, .0100], 'bone#d8ccac', 10, 5)
        extr(spline([(s*.030, .02), (s*.128, .155), (s*.150, .175), (s*.070, .182), (s*.034, .160)], 4, True), .007, (0, .092, 1.265), 'bone#c4b68e', 'xz', b=.0025)
        sh, el = np.array([s*.182, .008, 1.425]), np.array([s*.232, .030, 1.150])
        wr = np.array([-.235, -.205, 1.060]) if s < 0 else np.array([.225, -.215, 1.105])
        bone(sh, el, .0165)
        o = np.array([.012, 0, .004])
        bone(el-o, wr-o*.8, .0098, 1.6)
        bone(el+o, wr+o*.8, .0086, 1.6)
        d = (wr-el)/np.linalg.norm(wr-el)
        for i in range(6):
            ball(.0085, wr+d*(.012+.012*(i // 3))+np.array([((i % 3)-1)*.013, 0, ((i % 3)-1)*.004]), 'bone#bba980', seg=9, rows=7)
        # hand closed round the grip
        c0 = wr+d*.040
        for k in range(4):
            a0 = c0+np.array([s*.018, 0, .024-.016*k])
            q = [a0, a0+np.array([s*.004, -.034, 0]), a0+np.array([-s*.022, -.050, -.002]), a0+np.array([-s*.040, -.030, -.004])]
            for i in range(3):
                e0, e1 = q[i], q[i+1]
                tube([e0, (e0+e1)/2, e1], [.0058, .0040, .0054], 'bone#d8ccac', 8, 2)
        hp, kn, an = np.array([s*.092, -.012, .892]), np.array([s*.105, -.052, .495]), np.array([s*.105, .020, .090])
        bone(hp+[s*.012, 0, .0], kn+[0, 0, .012], .0205, 1.7)
        ball(.0265, (s*.078, -.012, .905), 'bone#d8ccac', seg=16, rows=12)
        ball(.0200, kn+[0, -.026, .002], 'bone#e0d5b6', s=(1, .6, 1.1), seg=14, rows=10)
        bone(kn+[0, .002, -.022], an, .0165, 1.8)
        bone(kn+[s*.022, .012, -.030], an+[s*.022, .006, .0], .0078, 1.6)
        mould([ell((s*.106, .045, .030), (.021, .036, .025), bd), ell((s*.106, -.005, .048), (.026, .036, .024), b), cone((s*.106, -.020, .044), (s*.108, -.070, .028), .022, .018, b)], .012, .0065, 'bone#ffffff', tol=.0005, shade=age)
        for k in range(5):
            x0 = s*.107+(k-2)*.0115
            x1 = s*.110+(k-2)*.0180
            L = .125-.010*abs(k-1.5)
            tube([(x0, -.062, .028), ((x0+x1)/2, -.090, .024), (x1, -L, .013)], [.0066, .0045, .0062], 'bone#d8ccac', 8, 3)
            tube([(x1, -L-.004, .012), (x1*1.0, -L-.020, .012), (x1, -L-.034, .006)], [.0056, .0044, .0024], 'bone#d0c39e', 8, 2)
    # what is left of its armour
    with at(-.205, .010, 1.440, (0, -16, 0)):
        for i in range(3):
            sheet(lambda u, v: tuple((.078+.010*i)*np.array([math.sin((v-.08)*1.25-.25)*1.0-.05, math.cos(math.pi*u)*(.92), math.cos((v-.08)*1.25-.25)])*np.array([-1, 1, 1])*(np.array([1, 1, 1]))+np.array([-.028*i, 0, -.030*i])) if 0 else
                  (-(.030*i+.052*v+.030*math.sin(math.pi*u)*v), .080*math.cos(math.pi*u)*(1+.05*i), .064*math.sin(math.pi*u)*(1-.25*v)-.034*i-.018*v), 16, 5, 'rust~.5#7a6a5e' if i != 1 else 'iron~.6#625b55', .004, soft=60)
        for t in (.12, .5, .88):
            ball(.0055, (-.012, .078*math.cos(math.pi*t), .064*math.sin(math.pi*t)+.002), 'brass#8a6a34', seg=10, rows=6)
    tube([(-.150, -.075, 1.455), (-.045, -.128, 1.33), (.060, -.128, 1.17), (.125, -.055, 1.02), (.100, .062, .995), (-.020, .098, 1.16), (-.130, .100, 1.36), (-.165, .030, 1.475)], .012, 'leather~.5#4a3020', 9, 5, True, flat=.32)
    with at(.055, -.136, 1.180, (0, 46, 0)):
        pipe(.020, .013, .006, (0, 0, 0), 'brass#8a6a34', 20, axis='y')
    torus(1, .1, m='black', seg=3) if 0 else tube([(.128*math.cos(t), .078*math.sin(t)-.010, .985+.010*math.sin(t*2)) for t in np.linspace(0, TAU, 28, endpoint=False)], .0165, 'leather~.5#4a3020', 9, 0, True, flat=.35)
    r_ = np.random.default_rng(5)
    jag = r_.uniform(.35, 1, 34)
    for y, w0, k0 in ((-.094, .078, 1.), (.076, .070, .85)):
        p = sheet(lambda u, v: ((2*u-1)*w0*(1+.25*v), y-np.sign(-y)*0+(-1 if y < 0 else 1)*(.006+.020*v+.012*math.sin(u*15+v*2)*v), .985-.36*k0*v*np.interp(u*33, range(34), jag)), 33, 12, 'cloth#ffffff', .003, soft=70)
        paint(p, lambda P: blend(np.clip((P[:, 2]-.60)/.38+.25*waves(P, 14, 2, 3), 0, 1), '#241214', '#5a1f20', '#7a2a26'))
    # notched blade and split shield
    with at(-.232, -.262, 1.078, (32, -10, 0)):
        e = np.array([(.0235, .00), (.0230, .12), (.0170, .135), (.0228, .152), (.0222, .30), (.0150, .312), (.0212, .335), (.0200, .52), (.0140, .60), (0, .665)])
        L_ = np.vstack([e, (e*[-1, 1])[-2::-1]])
        L_[len(e)+3:len(e)+5, 0] *= .9
        q = lambda k: np.c_[L_[:, 0]*k, L_[:, 1]]
        extr(L_, .0024, (0, 0, .062), 'rust~.4#7d6a5c', 'xz', b=.0008)
        extr(np.c_[L_[:, 0]*.62, L_[:, 1]*.965+.006], .0072, (0, 0, .062), 'steel#8b8681', 'xz', b=.0028)
        tube([(-.088, 0, .066), (-.050, 0, .054), (0, 0, .052), (.050, 0, .054), (.088, 0, .066)], [.0100, .0080, .0095, .0080, .0100], 'rust#6a584a', 10, 5)
        for s in sides():
            ball(.0125, (s*.090, 0, .067), 'rust#6a584a', seg=12, rows=9)
        grip(.0125, .118, (0, 0, -.066), 'leather~.4#3a261a', 10)
        lathe([(0, -.030), (.012, -.028), (.020, -.014), (.012, 0), (0, 0)], (0, 0, -.064), 'rust#6a584a', 16)
    with at(.262, -.300, 1.105, (82, 0, 16)):
        n_ = 8
        for i in range(n_):
            x0, x1 = -.235+i*.470/n_+.0015, -.235+(i+1)*.470/n_-.0015
            h = lambda x: math.sqrt(max(.0001, .238**2-x*x))
            xs = np.linspace(x0, x1, 5)
            up_, dn_ = [h(x) for x in xs], [-h(x) for x in xs]
            if i == 6:
                up_ = [v*f_ for v, f_ in zip(up_, (.62, .55, .66, .50, .60))]
            extr([(x, y) for x, y in zip(xs, dn_)]+[(x, y) for x, y in zip(xs[::-1], up_[::-1])], .015, m='wood~.5#%s' % ('6a4e36', '5a4330', '745840')[i % 3], plane='xy', b=.003, grain='y')
        for a0, a1 in ((75, 300), (-52, 34)):
            t = np.radians(np.linspace(a0, a1, 30))
            tube(np.c_[.238*np.cos(t), .238*np.sin(t), np.full(30, .008)], .0095, 'iron#5d5650', 9, 0)
        for i in range(12):
            if i not in (1, 2):
                ball(.0060, (.222*math.cos(i*TAU/12+.2), .222*math.sin(i*TAU/12+.2), .0165), 'rust', seg=9, rows=6)
        lathe([(.082, .014), (.080, .020), (.058, .022), (.052, .040), (.030, .058), (0, .064)], m='iron#5d5650', seg=28)
        for i in range(6):
            ball(.0055, (.069*math.cos(i*TAU/6), .069*math.sin(i*TAU/6), .022), 'brass#8a6a34', seg=9, rows=6)
        for x in (-.12, .10):
            tube([(x, -.150, -.004), (x, 0, -.040), (x, .150, -.004)], .012, 'leather~.5#4a3020', 8, 5, flat=.35)


@asset('creatures', 'unicorn-plush', 'virtual-pet merge-puzzle party-minigames', 'toy cute')
def _():
    S.budget = 42000
    w, pk, sh = '#f3edf0', '#f0aac2', '#e3d5de'
    G = [ell((0, .040, .155), (.096, .122, .096), w), ell((0, -.065, .185), (.074, .068, .080), w), cone((0, -.075, .205), (0, -.110, .285), .066, .062, w), ell((0, -.125, .335), (.084, .086, .080), w), ell((0, -.210, .305), (.058, .054, .048), pk)]
    for s in sides():
        for y in (-.070, .125):
            G += [cone((s*.060, y, .115), (s*.074, y-.008, .055), .043, .042, w), cone((s*.075, y-.009, .034), (s*.075, y-.009, .026), .044, .042, pk)]
    seams = lambda P: -.0022*np.exp(-(P[..., 0]/.0026)**2)+.0010*waves(P.reshape(-1, 3), 30, 4, 4).reshape(P.shape[:-1])
    V = mould(G, .020, .0072, 'velvet~.6#ffffff', [ell((s*.070, -.178, .352), (.006, .012, .006), k=.012) for s in sides()], seams, tol=.0005, blur=.004, shade=lambda P: 1+.05*waves(P, 12, 3, 4))
    fur(.011, (0, .5, -.8), n=2300, w=1.0, lift=.35, vary=.05, bend=.3, where=lambda P: P[:, 2] > .012)
    th = 'cloth~.2#c98aa6'

    def sew(pts, n, l=.0062, r_=.0010, m=th):
        q = spline(np.asarray(pts, float), 6)
        s_ = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]
        for t in np.linspace(.02, .98, n)*s_[-1]:
            a, b_ = ([np.interp(np.clip(t+o, 0, s_[-1]), s_, q[:, i]) for i in range(3)] for o in (-l/2, l/2))
            rod(a, b_, r_, m, seg=5)
    fr = lambda x, z: (x, front(V, x, z)-.0008, z)
    # embroidered eyes with lashes, smile, nostrils and blush
    for s in sides():
        c0 = np.array([s*.0655, -.1815, .3500])
        nn = np.array([s*.62, -1, .12])
        nn /= np.linalg.norm(nn)
        eyeball(c0-nn*.0035, nn, .0165, '#6a4a9a', .55, .90, '#251c33', seg=30)
        for k in range(4):
            a = math.radians(28+k*26)
            d = np.array([s*math.cos(a)*.75, .10, math.sin(a)])
            p0 = c0+nn*.004+d*.0145
            tube([p0, p0+d*.007+nn*.002, p0+d*.013+np.array([s*.004, 0, .002])], [.0014, .0012, .0004], 'cloth~.2#3a2c48', 6, 3)
        ball(.012, (s*.066, -.1905, .3200), 'velvet~.4#f08aa8', s=(1, .35, .8), rot=(0, 0, s*40), seg=14, rows=8)
        x = s*.020
        ball(.0050, (x, front(V, x, .314)+.001, .314), 'cloth~.2#b85a80', s=(1, .5, 1.3), seg=12, rows=8)
        # ears with satin lining, bow stitching at the hooves
        with at(s*.048, -.098, .398, (6, s*22, s*-14)):
            loft([np.c_[circ(.0215*k, 14, ry=.0100*k), np.full(14, z)] for z, k in ((-.006, .85), (.008, 1.05), (.024, 1.02), (.040, .72), (.052, .34), (.057, .05))], 'velvet~.6#f3edf0', soft=75)
            loft([np.c_[circ(.0145*k, 12, ry=.0042*k)+[0, -.0080*min(1, k+.1)], np.full(12, z)] for z, k in ((.002, .7), (.012, 1.05), (.024, 1.0), (.038, .62), (.047, .10))], 'silk#f2a0bc', soft=75)
        for y in (-.070, .125):
            sew([(s*.075+.0445*math.cos(t), y-.009+.0445*math.sin(t), .0470) for t in np.linspace(0, TAU, 13)], 16)
        with at(s*.093, .062, .168, (0, 0, s*90)):
            h_ = lambda k: [(k*.0155*math.sin(t)**3, k*(.0125*math.cos(t)-.0050*math.cos(2*t)-.0020*math.cos(3*t)-.0010*math.cos(4*t))) for t in np.linspace(0, TAU, 28, endpoint=False)]
            extr(h_(1.25), .005, (0, -.0015, 0), 'velvet~.4#ef7fa6', 'xz', b=.0018)
            sew([(a, -.0045, c_) for a, c_ in h_(1.02)]+[(0, -.0045, .0055)], 16, .0045, .0007, 'cloth~.2#fff2f6')
    q = [fr(x, z) for x, z in ((-.026, .292), (-.014, .283), (0, .280), (.014, .283), (.026, .292))]
    tube(q, .0013, 'cloth~.2#b85a80', 6, 4)
    # twisted satin horn
    with at(0, -.158, .402, (24, 0, 0)):
        t = np.linspace(0, 1, 30)
        round_loft([(.0185*(1-k)**.85+.0008, .115*k) for k in t], 'gold', 24, wob=[(3, .11, 74)], soft=70)
        torus(.0175, .0035, (0, 0, .002), 'cloth~.2#e8b93a', seg=24, seg2=8)
    # yarn mane and tail in five colours
    cs = ('#ee6f9f', '#f6bf45', '#58c4ae', '#6a92ec', '#a56ede')
    g = np.random.default_rng(9)

    def yarn(pts, c_, r_=.0042):
        q = spline(np.asarray(pts, float), 6)
        k = np.arange(len(q))
        tube(q, r_*g.uniform(.9, 1.1)*(1+.10*np.sin(k*2.1+g.uniform(0, 6)))*np.interp(k/len(q), (0, .92, 1), (1, 1, .5)), 'knit~.12'+c_, 7, 0)
    for i in range(44):
        t = (i+.5)/44
        c0 = np.array([g.normal(0, .0015), -.128+.112*t**1.35, .412+.010*math.sin(t*3)-.185*t**1.5])
        s = -1 if i % 3 else 1
        if t < .16:
            yarn([c0, c0+[g.uniform(-.018, .018), -.030, .012+.0009*i], c0+[g.uniform(-.030, .030), -.058, -.018], c0+[g.uniform(-.034, .034), -.066, -.044]], cs[i % 5])
            continue
        L = g.uniform(.085, .125)
        yarn([c0, c0+[s*.030, .010, .012], c0+[s*(.062+.018*(1-t)), .008+g.normal(0, .006), -L*.45], c0+[s*(.066+.016*(1-t))+g.normal(0, .005), .012+g.normal(0, .010), -L]], cs[int(t*4.99) if i % 2 else i % 5])
    for i in range(24):
        a, k = i*2.4, math.sqrt((i+.5)/24)
        o = np.array([math.cos(a), math.sin(a), 0])*.020*k
        yarn([np.array([0, .150, .190])+o*.4, np.array([0, .200, .215])+o*.6, np.array([0, .238, .160])+o*1.4, np.array([0, .236, .085])+o*1.7+[0, 0, .012*k], np.array([0, .222+.01*k, .040+.02*k])+o*1.1], cs[i % 5])
    torus(.0125, .0042, (0, .172, .206), 'silk#ef7fa6', (58, 0, 0), 20, 8)
    # satin neck bow and a hang tag
    with at(0, -.158, .236, (-20, 0, 0)):
        for s in sides():
            pillow((s*.024, 0, 0), (90, 0, s*10), .042, .030, .014, 'silk#b478e0', n=(14, 10), square=2.4)
            sheet(lambda u, v: (s*(.004+.024*v+(2*u-1)*.008*(1+.5*v)), -.002-.004*math.sin(v*5), -.004-.048*v+.006*abs(2*u-1)*v), 6, 8, 'silk#a868d6', .0014, soft=75)
        ball(.0095, (0, -.004, 0), 'silk#c48cf0', s=(1, .8, 1.1), seg=16, rows=10)
    tube([(.064+.0*t, -.05, .18) for t in range(1)]+[(.066, -.070, .200), (.090, -.082, .176)], .0007, 'cloth~.2#ffffff', 4, 4)
    with at(.092, -.083, .160, (0, 0, 46)):
        extr(h_(1.3), .0016, (0, 0, 0), 'paper#e84f86', 'xz', b=.0004)
