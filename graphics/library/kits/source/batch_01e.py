"""Batch 1: buildings and creatures."""
from batch_01_kit import *  # noqa: F401,F403
from families import text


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
@asset('creatures', 'slime-green', 'action-roguelite monster-collector turn-based-jrpg 2d-platformer', 'enemy blob')
def _():
    k = 'gloss#13201a'
    lathe([(0, 0), (.3, 0), (.36, .03), (.36, .1), (.3, .27), (.17, .4), (.05, .46), (0, .47)], m='liquid#5fd04a', seg=36, sm=4)
    ball(.13, (.02, .04, .17), 'liquid#2f8a2c', seg=20)
    for i in range(9):
        a = i*2.4
        ball(rand(.012, .03), (.2*math.cos(a), .2*math.sin(a), rand(.06, .28)), 'glass#eaffdf', seg=8, rows=6)
    eyes(.095, -.285, .24, .04, k)
    tube([(-.06, -.335, .155), (-.03, -.35, .135), (.03, -.35, .135), (.06, -.335, .155)], .009, k, 7)
    for s in sides():
        ball(.03, (s*.17, -.285, .175), 'gloss#f2a0a8', s=(1, .3, .6), rot=(0, 0, s*30), seg=10, rows=6)


@asset('creatures', 'dragon-hatchling', 'open-world-rpg monster-collector virtual-pet', 'pet fantasy')
def _():
    c, b, w = '#c8402f', '#f0c98a', 'scale#a83226'
    P = [((0, .02, .22), None, (.14, .17, .15), 0, c), ((0, -.07, .2), None, (.1, .12, .12), 0, b), ((0, -.08, .33), (0, -.14, .44), .08, .07, c),
         ((0, -.17, .5), None, (.115, .11, .1), 0, c), ((0, -.27, .465), None, (.065, .07, .05), 0, c), ((0, -.25, .435), None, (.055, .07, .03), 0, b),
         ((0, .15, .17), (.05, .34, .1), .09, .055, c), ((.05, .34, .1), (.18, .44, .07), .055, .025, c)]
    for s in sides():
        P += [((s*.1, .07, .15), (s*.13, .05, .06), .07, .05, c), ((s*.13, .03, .035), (s*.14, -.06, .03), .045, .035, c),
              ((s*.09, -.09, .24), (s*.13, -.16, .17), .042, .032, c), ((s*.13, -.16, .17), (s*.11, -.21, .15), .032, .028, c)]
    sdf(P, .03, 58)
    eyes(.07, -.25, .53, .024, 'gloss#1a1208', 'gloss#ffe27a')
    for s in sides():
        tube([(s*.06, -.1, .57), (s*.09, -.03, .65), (s*.08, .04, .7)], [.022, .014, .002], 'bone', 8)
        ball(.007, (s*.022, -.335, .485), 'black', seg=6, rows=4)
        with node(f"wing_{'l' if s > 0 else 'r'}", s*.09, .08, .33):
            m0 = np.array((s*.14, .02, .2))
            E_ = [np.array(e) for e in ((s*.34, .05, .3), (s*.38, .12, .1), (s*.26, .16, -.02), (s*.08, .14, -.06))]
            tube([(0, 0, 0), m0, E_[0]], [.02, .014, .005], w, 7, 3)
            for e in E_[1:]:
                tube([m0, (m0+e)/2+[0, 0, .015], e], [.009, .003], w, 5, 2)
            for a, e in zip(E_, E_[1:]):
                def web(u, v):
                    q = a*(1-u)+e*u
                    return m0*(1-v)+(q+(m0-q)*.3*math.sin(math.pi*u))*v
                sheet(web, 6, 4, 'leather#e59a52', .004)
        for k in range(3):
            tube([(s*(.115+.025*k), -.085, .03), (s*(.115+.025*k), -.115, .008)], [.01, .001], 'bone', 6, 0)
    for i, (y, z) in enumerate(((-.07, .6), (.0, .47), (.08, .39), (.17, .3), (.26, .2), (.34, .165))):
        extr([(-.035, 0), (.035, 0), (.015, .07-.006*i)], .014, (0 if i < 5 else .05, y, z-.02), 'bone#e8b05a', 'yz')
    extr([(0, 0), (.05, .04), (.1, 0), (.05, -.04)], .014, (.17, .43, .07), 'bone#e8b05a', 'xy', rot=(0, 0, 40))


@asset('creatures', 'giant-spider', 'dungeon-crawler survival-horror loot-action-rpg', 'enemy insect monster')
def _():
    blob(.34, (0, .42, .5), 'fur#3a2c2a', (.9, 1.15, .82), n=.03, freq=4, sub=3)
    ball(.2, (0, -.05, .42), 'fur#4a3834', s=(1, 1.1, .75), seg=22)
    for i in range(3):
        ball(.07-.012*i, (0, .26+.17*i, .755+.02*(i == 1)-.012*(i == 2)), 'gloss#c02a20', s=(1.1, .7, .35), seg=10, rows=6)
    for s in sides():
        for y, a in ((-.16, -52), (-.08, -20), (0, 14), (.08, 46)):
            d = np.array([s*math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
            p0 = np.array([s*.14, y, .42])
            j1, j2, j3 = p0+d*.38+[0, 0, .42], p0+d*.85+[0, 0, .06], (p0+d*1.05)*[1, 1, 0]
            for a_, b_, r1, r2 in ((p0, j1, .05, .042), (j1, j2, .045, .03), (j2, j3, .03, .008)):
                tube([a_, (a_+b_)/2, b_], [r1*.8, r1, r2], 'fur#3a2c2a', 8, 3)
            ball(.044, j1, 'fur#8a5a34', seg=10, rows=7)
            ball(.034, j2, 'fur#8a5a34', seg=10, rows=7)
        tube([(s*.06, -.2, .38), (s*.08, -.31, .36), (s*.05, -.33, .24)], [.04, .035, .004], 'gloss#201514', 9)
        for x, y, z, r in ((.045, -.245, .46, .028), (.105, -.21, .47, .02), (.05, -.215, .515, .018), (.12, -.215, .43, .014)):
            ball(r, (s*x, y, z), 'glow#e0302a', seg=10, rows=7)
        tube([(s*.1, -.2, .38), (s*.2, -.36, .42), (s*.18, -.46, .3)], [.025, .02, .012], 'fur#4a3834', 7)


@asset('creatures', 'corgi-dog', 'virtual-pet life-sim', 'pet animal')
def _():
    o, w = '#d08a42', '#f5ecdc'
    P = [((0, .22, .27), (0, -.12, .28), .125, .125, o), ((0, -.16, .25), None, (.11, .1, .12), 0, w), ((0, -.16, .32), (0, -.25, .43), .1, .085, o),
         ((0, -.28, .47), None, (.1, .095, .088), 0, o), ((0, -.37, .44), (0, -.43, .43), .05, .034, w), ((0, -.33, .5), (0, -.36, .47), .03, .03, w), ((0, .34, .33), (0, .4, .39), .04, .03, o)]
    for s in sides():
        P += [((s*.075, -.14, .2), (s*.08, -.15, .05), .05, .035, w), ((s*.08, -.15, .035), (s*.08, -.19, .03), .035, .03, w),
              ((s*.075, .22, .22), (s*.085, .25, .1), .08, .038, o), ((s*.085, .25, .08), (s*.085, .24, .04), .036, .034, w), ((s*.085, .23, .033), (s*.085, .19, .03), .034, .028, w)]
    sdf(P, .022, 62, 'fur')
    for s in sides():
        with at(s*.062, -.255, .53, (8, s*14, 0)):
            loft([np.c_[circ(.042*k, 10, ry=.02*k), np.full(10, z)] for z, k in ((0, 1), (.05, .95), (.09, .6), (.115, .08))], 'fur'+o, soft=70)
            ball(.03, (0, -.014, .04), 'skin#e8b8a0', s=(.9, .4, 1.5), seg=12, rows=8)
    eyes(.044, -.358, .49, .0135, 'gloss#1c1210')
    ball(.018, (0, -.462, .443), 'gloss#1c1614', s=(1.2, .8, .9), seg=12, rows=8)
    tube([(-.03, -.435, .405), (-.012, -.452, .398), (0, -.458, .41), (.012, -.452, .398), (.03, -.435, .405)], .003, 'gloss#3a2420', 5)
    leaf(.05, .028, (0, -.44, .403), 'gloss#e8788a', (0, 55, -90), t=.004, droop=.3)
    torus(.101, .012, (0, -.2, .355), 'leather#3a6ab0', (38, 0, 0), 24, 8)
    cyl(.018, .005, (0, -.295, .29), 'gold', axis='y')


@asset('creatures', 'skeleton-warrior', 'dungeon-crawler soulslike isometric-crpg', 'enemy undead')
def _():
    b = 'bone'

    def bone(p, q, r):
        p, q = np.array(p, float), np.array(q, float)
        tube([p, (p+q)/2, q], [r*1.2, r*.75, r*1.1], b, 8, 3)
        ball(r*1.7, p, b, seg=10, rows=7)
        ball(r*1.6, q, b, seg=10, rows=7)
    ball(.1, (0, 0, 1.62), b, s=(.88, 1.02, 1), seg=22, rows=16)
    box(.1, .09, .07, (0, -.055, 1.49), b, b=.025, taper=1.15)
    extr([(-.012, 0), (.012, 0), (0, .03)], .01, (0, -.1, 1.55), 'black')
    for i in range(6):
        box(.011, .008, .018, (-.03+i*.012, -.103, 1.508), 'bone#f0e8d0')
    for i in range(12):
        cyl(.024, .032, (0, .03-.02*math.sin(i*.35), .95+i*.045), b, seg=10)
    box(.035, .015, .24, (0, -.115, 1.15), b)
    for s in sides():
        ball(.027, (s*.036, -.083, 1.61), 'black', s=(1, .6, 1), seg=12, rows=8)
        ball(.008, (s*.036, -.1, 1.61), 'glow#59d8ff', seg=8, rows=6)
        for i, w in enumerate((.115, .135, .145, .145, .13, .1)):
            z = 1.16+i*.05
            tube([(0, .05, z+.02), (s*w*.85, .05, z+.02), (s*w, -.03, z-.01), (s*w*.6, -.1, z-.025), (s*.02, -.11, z-.02)], .0095, b, 6, 4)
        tube([(s*.02, -.1, 1.42), (s*.1, -.06, 1.45), (s*.19, 0, 1.43)], .012, b, 7)
        extr([(s*.05, 1.25), (s*.14, 1.4), (s*.04, 1.42)], .012, (0, .075, 0), b)
        bone((s*.2, 0, 1.42), (s*.25, .02, 1.14), .018)
        bone((s*.25, .02, 1.14), (s*.26, -.2, 1.0), .015)
        for k in range(4):
            tube([(s*(.245+.012*k), -.22, 1.0), (s*(.24+.014*k), -.28, .995), (s*(.24+.014*k), -.29, .955)], .006, b, 5, 0)
        ball(.075, (s*.06, .01, .94), b, s=(1, .6, 1), seg=14, rows=10)
        bone((s*.09, 0, .9), (s*.1, -.03, .5), .024)
        bone((s*.1, -.03, .5), (s*.1, .02, .08), .02)
        box(.05, .16, .035, (s*.1, -.04, .0), b, b=.012)
        for k in range(4):
            tube([(s*.1+(k-1.5)*.014, -.1, .025), (s*.1+(k-1.5)*.018, -.17, .01)], .007, b, 5, 0)
        lathe([(.055, 0), (.075, .02), (.06, .09), (0, .11)], (s*.21, 0, 1.4), 'rust', 14)
    with at(-.265, -.27, .985, (78, 0, 0)):
        blade([(.022, 0), (.02, .55), (0, .7)], .008, 'rust', (0, 0, .07))
        box(.14, .02, .02, (0, 0, .06), 'rust')
        cyl(.012, .16, (0, 0, -.09), 'leather')
    with at(.33, -.24, 1.05, (90, 0, 25)):
        cyl(.24, .025, m='wood#5c4a38', seg=24)
        torus(.24, .012, (0, 0, .012), 'rust', seg=28, seg2=6)
        ball(.055, (0, 0, .02), 'rust', lo=0, seg=14)


@asset('creatures', 'clownfish', 'fishing virtual-pet walking-sim', 'animal sea fish')
def _():
    c, k = 'gloss#f07a1c', 'gloss#1a1512'
    R = spline([(-.055, .003, .004), (-.05, .008, .011), (-.035, .0125, .02), (-.01, .0145, .0265), (.015, .012, .024), (.038, .006, .012), (.048, .004, .009)], 7)
    q = circ(1, 20)
    p = loft([np.c_[q[:, 0]*w, np.full(20, y), q[:, 1]*h+.04] for y, w, h in R], 'gloss#ffffff', soft=80)
    y = p.local[:, 1]
    col = np.tile(lin('#f07a1c'), (len(y), 1))
    for a, b in ((-.034, -.024), (-.002, .009), (.034, .041)):
        col[(y > a-.003) & (y < b+.003)] = lin('#1a1512')
        col[(y > a) & (y < b)] = lin('#f6f4ee')
    p.tint = col

    def fin(o, pos, rot=(0, 0, 0)):
        o = spline(o, 4, True)
        extr(o, .0014, pos, c, 'yz', rot=rot, b=.0004)
        extr(o*1.1, .0008, pos, k, 'yz', rot=rot, b=0)
    fin([(-.02, 0), (.022, 0), (.03, .012), (.012, .013), (0, .009), (-.014, .012)], (0, 0, .062))
    fin([(0, 0), (.02, 0), (.024, -.012), (.008, -.012)], (0, .008, .02))
    fin([(0, -.006), (.02, -.014), (.026, -.006), (.022, 0), (.026, .006), (.02, .014), (0, .006)], (0, .045, .04))
    for s in sides():
        fin([(0, -.004), (.014, -.01), (.022, 0), (.014, .01), (0, .004)], (s*.013, -.02, .034), (0, 0, -s*28))
        ball(.0045, (s*.0085, -.044, .046), 'gloss#f0ead8', seg=12, rows=8)
        ball(.003, (s*.0112, -.0452, .0462), 'gloss#101010', seg=10, rows=7)


@asset('creatures', 'barn-owl', 'open-world-adventure walking-sim virtual-pet', 'animal bird')
def _():
    w, t = '#f3ead8', '#c0925a'
    sdf([((0, .02, .2), None, (.085, .08, .14), 0, t), ((0, -.022, .19), None, (.07, .055, .13), 0, w), ((0, -.005, .345), None, (.075, .068, .07), 0, t),
         ((0, .09, .08), (0, .13, .03), .035, .022, t)]+[((s*.035, -.01, .09), (s*.035, -.015, .055), .03, .016, w) for s in sides()], .02, 46, 'fur')
    for s in sides():
        ball(.046, (s*.03, -.058, .35), 'fur'+w, s=(.95, .3, 1.15), rot=(0, 0, -s*18), seg=20, rows=12)
        ball(.0135, (s*.029, -.0715, .355), 'gloss#120d0a', seg=14, rows=10)
        ball(.003, (s*.029+.004, -.084, .36), 'glow#ffffff', seg=6, rows=4)
        with node(f"wing_{'l' if s > 0 else 'r'}", s*.082, 0, .27):
            for r in range(4):
                for k in range(4-(r == 0)):
                    ball(.03, (s*(.004+.004*(3-r)), -.03+k*.028+r*.006, -.02-.047*r), 'fur'+('#b98a52', '#a87c48', '#c8a068', '#8f683a')[r],
                         s=(.22, .55, 1.15+.45*r), seg=10, rows=8, rot=(-10, 0, 0))
        for k in range(3):
            tube([(s*.035+(k-1)*.008, -.018, .038), (s*.035+(k-1)*.017, -.042, .02), (s*.035+(k-1)*.019, -.052, .004)], [.007, .006, .001], 'bone#c9a86a', 6)
    lathe([(0, 0), (.01, 0), (.007, .014), (0, .03)], (0, -.07, .345), 'bone#e8c98a', 10, rot=(155, 0, 0))
    with at(0, 0, .012):
        rod((-.2, -.02, 0), (.2, -.02, 0), .017, 'bark')
        tube([(.12, -.02, .01), (.16, -.05, .05), (.19, -.05, .1)], [.009, .004], 'bark', 6)
        leaf(.05, .025, (.185, -.05, .09), 'leaf', (0, -30, 20))


@asset('creatures', 'stone-golem', 'soulslike loot-action-rpg god-game', 'enemy boss monster')
def _():
    def r(sx, sy, sz, x, y, z):
        rock(sx, sy, sz, (x, y, z), pick('stone', 'stone#7f7c76'), cuts=16, sub=3 if sx > .8 else 2)
    e = 'glow#59ffd0'
    r(1.35, .95, 1.0, 0, 0, 1.35)
    r(.85, .7, .55, 0, .02, .95)
    r(.52, .5, .48, 0, -.28, 2.12)
    box(.4, .06, .07, (0, -.52, 2.42), 'stone#6a675f', b=.02)
    for s in sides():
        ball(.045, (s*.1, -.5, 2.35), e, seg=10, rows=7)
        r(.62, .6, .55, s*.85, 0, 1.85)
        r(.42, .42, .62, s*.98, -.05, 1.25)
        r(.6, .58, .75, s*1.02, -.16, .55)
        for k in range(3):
            r(.18, .24, .24, s*(.86+.17*k), -.34, .42)
        r(.48, .5, .62, s*.36, 0, .45)
        r(.58, .74, .48, s*.4, -.08, 0)
    for i in range(3):
        box(.05, .05, .3-.05*i, (-.3+i*.3, -.45, 1.85), e, (0, 25*(i-1), 0), b=.008)
    ball(.12, (0, -.44, 1.66), e, s=(1, .5, 1), seg=14)
    for x, y, z, k in ((-.25, .1, 2.28, .3), (.85, .0, 2.36, .2), (-.86, .0, 2.36, .18)):
        moss(k, (x, y, z-.05), (1.0, .9, .2))
        tuft(12, .16, .018, .1, at_=(x, y, z-.03))


@asset('creatures', 'sea-turtle', 'open-world-adventure fishing walking-sim', 'animal ocean reptile')
def _():
    s1, s2 = '#7d9a68', '#d8cf9a'
    P = [((0, 0, .15), None, (.24, .31, .06), 0, s2), ((0, -.28, .17), (0, -.4, .2), .055, .05, s1), ((0, -.44, .205), None, (.055, .07, .048), 0, s1), ((0, .28, .13), (0, .35, .11), .03, .012, s1)]
    for s in sides():
        P += [((s*.2, -.18, .15), (s*.38, -.2, .13), .042, .035, s1), ((s*.38, -.2, .13), (s*.58, -.02, .09), .035, .014, s1), ((s*.42, -.14, .12), (s*.5, -.02, .1), .03, .014, s1),
              ((s*.17, .22, .14), (s*.27, .36, .11), .038, .02, s1), ((s*.23, .3, .12), (s*.22, .38, .1), .03, .014, s1)]
    sdf(P, .018, 64, 'scale')

    def top(x, y):
        return .16+.127*math.sqrt(max(0, 1-(x/.268)**2-(y/.338)**2))
    ball(1, (0, 0, .16), 'gloss#4a3420', s=(.268, .338, .127), lo=0, seg=30, rows=16)

    def plate(cx, cy, rx, ry, k=6, rot=0):
        a = np.radians(rot)+np.arange(k)*TAU/k
        d = np.c_[rx*np.cos(a), ry*np.sin(a)]
        loft([[(cx+x*f, cy+y*f, top(cx+x*f, cy+y*f)+h) for x, y in d] for f, h in ((1, -.006), (.93, .004), (.5, .007))], 'gloss#8a6a3a', soft=30)
    for i in range(5):
        plate(0, -.24+i*.12, .066, .058 if i % 4 else .046)
        if i < 4:
            for s in sides():
                plate(s*.128, -.18+i*.12, .06, .058)
                plate(s*.213, -.12+i*.08, .024, .036, 4)
    tube([(.268*math.cos(t), .338*math.sin(t), .162) for t in np.linspace(0, TAU, 40, endpoint=False)], .014, 'gloss#8a6a3a', 7, 0, True)
    eyes(.04, -.472, .222, .011, 'gloss#120d0a')


@asset('creatures', 'unicorn-plush', 'virtual-pet merge-puzzle party-minigames', 'toy cute')
def _():
    w = '#f6f1f4'
    P = [((0, .04, .15), None, (.1, .13, .1), 0, w), ((0, -.07, .2), (0, -.12, .3), .07, .07, w), ((0, -.14, .34), None, (.085, .085, .08), 0, w), ((0, -.225, .315), None, (.058, .06, .048), 0, '#f7cdd8')]
    for s in sides():
        for y in (-.07, .13):
            P += [((s*.062, y, .11), (s*.075, y-.01, .045), .043, .04, w), ((s*.076, y-.01, .025), (s*.076, y-.012, .02), .042, .042, '#f2a8c0')]
    sdf(P, .02, 50, 'cloth')
    lathe([(0, 0), (.02, 0), (.015, .035), (.009, .07), (0, .105)], (0, -.185, .405), 'gold', 12, rot=(22, 0, 0), flute=(4, .12))
    for s in sides():
        loft([np.c_[circ(.022*k, 8, ry=.011*k), np.full(8, z)] for z, k in ((0, 1), (.03, 1), (.055, .15))], 'cloth'+w, (s*.052, -.11, .405), (0, s*20, 0), soft=70)
        ball(.0115, (s*.055, -.212, .355), 'gloss#1d1722', seg=12, rows=8)
        ball(.0035, (s*.055+.004, -.2215, .36), 'glow#ffffff', seg=6, rows=4)
    cs = ('cloth#f28ab2', 'cloth#f7c95a', 'cloth#7fd0c0', 'cloth#8aa8f0', 'cloth#b98ae8')
    for i in range(9):
        t = i/8
        ball(.031, (.022*(-1)**i, -.12+.13*t**1.3, .425-.2*t), cs[i % 5], s=(1.1, .9, 1.1), seg=12, rows=8)
    ball(.028, (0, -.175, .415), cs[0], seg=12, rows=8)
    for i in range(5):
        tube([(0, .155, .19), ((i-2)*.012, .22, .2), ((i-2)*.022, .25, .12), ((i-2)*.02, .235, .07)], [.012, .016, .014, .004], cs[i], 7)
