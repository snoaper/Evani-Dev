"""Batch 1: food and home."""
from shapes import *  # noqa: F401,F403


# ---- food
@asset('food', 'cheeseburger-deluxe', FOOD, 'fast food meal')
def _():
    lathe([(0, 0), (.052, 0), (.057, .008), (.056, .018), (0, .02)], m='food#c98a45', seg=28)
    sheet(lambda u, v: ((.02+.046*v)*math.cos(u*TAU), (.02+.046*v)*math.sin(u*TAU), .023+.006*v*math.sin(u*TAU*11)), 66, 2, 'leaf#7fb344', .0015)
    lathe([(0, 0), (.057, .0), (.06, .008), (.056, .016), (0, .016)], (0, 0, .027), 'food#5a3421', 39, flute=(13, .02))

    def slice_(u, v):
        x, y = (u-.5)*.116, (v-.5)*.116
        r = math.hypot(x, y)
        return x, y, .0455-max(0, r-.056)*1.1
    sheet(slice_, 10, 10, 'gloss#f5b52e', .003, rot=(0, 0, 25))
    for i in ring(3, .025):
        cyl(.027, .007, (0, 0, .047), 'gloss#cf3527', seg=18)
    pr = [(0, 0), (.054, 0), (.0585, .008), (.055, .022), (.037, .037), (0, .044)]
    lathe(pr, (0, 0, .055), 'food#cf8d43', 32, sm=3)
    for i in range(34):
        a, r = i*2.4, .046*math.sqrt((i+.5)/34)
        z = np.interp(r, [0, .02, .037, .055], [.044, .0425, .037, .022])
        ball(.0022, (r*math.cos(a), r*math.sin(a), .0553+z), 'food#f3e2b8', s=(1.5, .9, .6), rot=(0, 0, i*50), seg=6, rows=4)


@asset('food', 'pizza-pepperoni-sliced', FOOD, 'italian meal')
def _():
    cyl(.19, .012, m='birch', seg=40)
    box(.16, .05, .012, (.24, 0, 0), 'birch')
    for i in range(8):
        with at(0, 0, .013, (0, 0, i*45+22.5)):
            with at(.006 if i != 6 else .05, 0, 0 if i != 6 else .004):
                a = np.radians(np.linspace(-21.6, 21.6, 6))
                w = np.array([(0, 0)]+[(.15*math.cos(t), .15*math.sin(t)) for t in a])
                extr(w, .008, (0, 0, 0), 'food#dba55a', 'xy', b=.001)
                extr(w*.93+[.004, 0], .003, (0, 0, .008), 'food#f3c45c', 'xy', b=.001)
                tube([(.156*math.cos(t), .156*math.sin(t), .008) for t in a], [.009, .012, .011, .012, .009], 'food#c4833a', 8, 2)
                for x, y in ((.115, .022), (.1, -.022), (.062, .003)):
                    cyl(.0145, .0025, (x, y, .0108), 'gloss#a8291c', seg=14, r2=.0135)
                for k in range(3):
                    leaf(.013, .008, (rand(.05, .13), rand(-.02, .02), .0135), 'leaf#4c8a38', (0, 0, rand(0, 360)), droop=.1, n=2)


@asset('food', 'birthday-cake-tiered', FOOD+' party-minigames', 'dessert party candles')
def _():
    lathe([(0, 0), (.09, 0), (.05, .02), (.03, .05), (.05, .085), (.19, .095), (.195, .102), (0, .102)], m='ceramic', seg=36)
    for r, z, c in ((.155, .102, '#f6d3dc'), (.105, .2, '#fbf1e2')):
        lathe([(0, 0), (r, 0), (r, .09), (r-.01, .1), (0, .1)], (0, 0, z), 'wax'+c, 40)
        for i in ring(int(r*150), r):
            ball(.011, (0, 0, z+.008), 'wax#fffaf0', seg=8, rows=6)
            tube([(-.006, 0, z+.099), (.004, 0, z+.09), (.003, 0, z+.06+.02*math.sin(i*2.6))], [.009, .0085, .006], 'gloss#d8486a', 7, 2)
        torus(r-.012, .009, (0, 0, z+.1), 'wax#fffaf0', seg=36, seg2=8)
    for i in ring(7, .07):
        cyl(.0035, .06, (0, 0, .3), ('wax#5ab0e8', 'wax#f0c040', 'wax#7ac86a')[i % 3], seg=8)
        flame(.018, .005, (0, 0, .361), 1)
    for i in ring(9, .128):
        ball(.012, (0, 0, .207), 'gloss#c8202e', seg=12, rows=8)
        tube([(0, 0, .217), (.006, 0, .235)], .0008, 'leaf#5d7a2f', 4, 0)


@asset('food', 'sushi-platter', FOOD, 'japanese meal')
def _():
    box(.34, .17, .012, (0, 0, .018), 'walnut')
    for s in sides():
        box(.02, .15, .018, (s*.12, 0, 0), 'walnut')
    for i in range(4):
        with at(-.13+i*.052, .035, .03, (0, 0, 12)):
            blob(.018, (0, 0, .013), 'food#f7f3ea', (.75, 1.45, .75), n=.08, freq=9, sub=2)

            def top(u, v, o=0.):
                return (u-.5)*.031, (v-.5)*.066, .029+.004*math.cos((u-.5)*2.6)-.012*(2*v-1)**2+o
            sheet(top, 5, 8, ('gloss#f2814e', 'gloss#c93a3f', 'gloss#f2814e', 'gloss#f3d9b0')[i], .006)
            for k in range(3):
                sheet(lambda u, v: top(u, .22+k*.26+.05*u+.03*v, .0034), 4, 1, 'food#f9d3b8', 0)
    for i in range(6):
        with at(-.11+i*.041, -.045, .03):
            pipe(.0185, .0168, .022, m='leaf#1e3326', seg=20)
            cyl(.0168, .0225, m='food#f7f3ea', seg=16)
            cyl(.007, .0236, m=('gloss#f2814e', 'leaf#8cc152')[i % 2], seg=8)
    blob(.013, (.125, .045, .037), 'food#a5bf5a', (1, 1, .8), n=.2)
    for i in range(6):
        cyl(.014, .001, (.122+.003*i, .002+.002*i, .031+.0014*i), 'food#f3b9a8', seg=12, b=0, rot=(12, 6, i*24))
    for y in (-.074, -.066):
        rod((.17, y, .038), (-.1, y+.004, .033), .0025, 'wood#b0402e', r2=.0017, seg=6)
    cup(.022, .018, .0025, (.13, -.05, .03), 'ceramic#2e3b4a', r2=.027)
    cyl(.0225, .001, (.13, -.05, .043), 'liquid#2a120a', b=0)


@asset('food', 'apple-red', FOOD+' virtual-pet', 'fruit')
def _():
    lathe([(0, .012), (.008, .006), (.018, .0), (.031, .014), (.039, .04), (.036, .06), (.024, .073), (.01, .069), (0, .06)], m='gloss#c4201f', seg=30, sm=5, flute=(5, .018))
    tube([(0, 0, .06), (.001, 0, .075), (.006, 0, .09)], [.0014, .0012, .002], 'bark', 6)
    leaf(.036, .018, (.002, 0, .079), 'leaf#5b9a38', (10, -28, -30), t=.0008, n=6)


@asset('food', 'bread-loaf-rustic', FOOD+' survival-crafting', 'bakery')
def _():
    blob(.1, (0, 0, .045), 'food', (1.5, .82, .56), n=.04, freq=3, sub=4, tint=('#e3b67a', '#a65f2a'))
    for i in range(4):
        x = -.085+i*.056
        ball(.045, (x, 0, .054+.045*math.sqrt(max(0, 1-(x/.155)**2))), 'food#ecc98f', s=(.17, 1, .16), rot=(0, x*160, 32), seg=12, rows=8)
    for i in range(7):
        ball(.004, (.12+rand(-.02, .06), rand(-.11, -.07), .002), 'food#c98a4a', seg=6, rows=4)


@asset('food', 'soup-pot-stew', FOOD+' job-simulator', 'kitchen cookware')
def _():
    lathe([(0, 0), (.13, 0), (.14, .01), (.14, .17), (.146, .176), (.14, .18), (.134, .174), (.134, .012), (0, .01)], m='steel', seg=40)
    cyl(.133, .004, (0, 0, .135), 'food#c9572a', seg=36, b=0)
    for i in range(16):
        a, r = i*2.4, .118*math.sqrt((i+.5)/16)
        p = (r*math.cos(a), r*math.sin(a), .137)
        if i % 3 == 0:
            cyl(.013, .008, p, 'gloss#ef8a2a', seg=10, rot=(rand(-20, 20), rand(-20, 20), 0))
        elif i % 3 == 1:
            box(.02, .018, .014, p, 'food#efd98f', (rand(-20, 20), 0, i*30), b=.004)
        else:
            leaf(.022, .012, (p[0], p[1], .142), 'leaf#4f8d3a', (0, -5, i*50), n=2)
    for s in sides():
        tube([(s*.138, -.04, .14), (s*.175, -.03, .145), (s*.175, .03, .145), (s*.138, .04, .14)], .007, 'black')
        for y in sides():
            ball(.009, (s*.141, y*.04, .14), 'steel', seg=8, rows=6)
    tube([(.05, .03, .13), (.12, .07, .2), (.24, .15, .32)], [.007, .006, .009], 'pine', 8)


@asset('food', 'ice-cream-cone-triple', FOOD+' bubble-shooter', 'dessert sweet')
def _():
    lathe([(0, 0), (.004, 0), (.026, .105), (.028, .108), (.024, .108), (0, .09)], m='food#d9a254', seg=24)
    for i in range(12):
        for s in sides():
            tube([((.004+.0225*t)*1.04*math.cos(i*TAU/12+s*t*1.6), (.004+.0225*t)*1.04*math.sin(i*TAU/12+s*t*1.6), .105*t) for t in np.linspace(0, .97, 7)],
                 .0009, 'food#b97f36', 4, 0)
    for i, (x, y, z, c) in enumerate(((-.016, 0, .124, '#f4a7b9'), (.017, .004, .125, '#7a4a30'), (0, 0, .155, '#f6ecc8'))):
        blob(.027, (x, y, z), 'food'+c, n=.05, freq=7, sub=3, seed=i)
        torus(.022, .006, (x, y, z-.017), 'food'+c, seg=18, seg2=6)
    for i in range(18):
        a, e = i*2.4, rand(.1, 1.2)
        d = [np.array([math.sin(e)*math.cos(a+k), math.sin(e)*math.sin(a+k), math.cos(e)])*.028+[0, 0, .155] for k in (0, .2)]
        rod(*d, .0011, 'gloss'+pick('#e23a4a', '#3a8ae2', '#f0c030', '#5ac05a'), seg=5)
    ball(.009, (0, 0, .188), 'gloss#c01626', seg=14, rows=10)
    tube([(0, 0, .195), (.006, 0, .212), (.016, 0, .22)], .0007, 'leaf#5d7a2f', 4)


@asset('food', 'coffee-cup-latte', FOOD+' visual-novel', 'drink cafe')
def _():
    lathe([(0, 0), (.05, 0), (.075, .012), (.078, .014), (.05, .006), (.03, .006), (0, .006)], m='ceramic', seg=36)
    lathe([(0, 0), (.022, 0), (.024, .004), (.037, .025), (.042, .056), (.0405, .058), (.039, .055), (.034, .025), (.02, .006), (0, .006)], (0, 0, .007), 'ceramic', 36)
    cyl(.0385, .002, (0, 0, .055), 'food#a8683a', b=0, seg=32)
    for k, (y, r) in enumerate(((-.012, .019), (.002, .014), (.014, .009))):
        extr(spline([(0, y-r*.9), (r*.9, y), (r*.8, y+r*.55), (0, y+r*.25), (-r*.8, y+r*.55), (-r*.9, y)], 5, True), .0006+.0004*k, (0, 0, .057),
             'food#f6ead6' if k != 1 else 'food#c08a58', 'xy', b=0)
    tube([(.039, 0, .052), (.058, 0, .05), (.057, 0, .03), (.034, 0, .025)], .0038, 'ceramic', 8)
    with at(-.052, -.035, .013, (0, 0, 35)):
        rod((-.03, 0, 0), (.04, 0, .002), .0018)
        ball(.009, (-.036, 0, .001), 'steel', s=(1.4, 1, .35), seg=12, rows=6)


@asset('food', 'market-stall-fruit', FOOD+' tycoon', 'shop farm')
def _():
    legs(2.2, 1.0, .75, .08, 'oak')
    box(2.3, 1.1, .05, (0, 0, .75), 'oak')
    for x in sides():
        for y in sides():
            box(.06, .06, 1.65 if y > 0 else 1.3, (x*1.08, y*.5, .8), 'oak')
    for i in range(10):
        with at(-1.125+i*.25, 0, 0):
            c = 'cloth#cf3a30' if i % 2 else 'cloth#f3ede0'
            sheet(lambda u, v: ((u-.5)*.249, -.72+1.4*v, 2.02+.44*v-.05*math.sin(math.pi*v)), 1, 6, c, .012)
            extr([(-.124, 0), (.124, 0), (.124, -.1), (.06, -.17), (-.06, -.17), (-.124, -.1)], .012, (0, -.72, 2.02), c)
    for i, (c, r) in enumerate((('#d2342a', .045), ('#f08a24', .045), ('#7fae3a', .042), ('#f0cc3a', .04), ('#7a2f6a', .036))):
        with at(-.88+i*.44, -.06, .88, (12, 0, 0)):
            for s in sides():
                box(.4, .02, .12, (0, s*.36, 0), 'pine')
                box(.02, .7, .12, (s*.2, 0, 0), 'pine')
            box(.38, .7, .015, m='pine')
            n = int(.36/(2*r))
            for a in range(n):
                for b in range(int(.68/(2*r))):
                    ball(r*rand(.92, 1.05), (-.18+r+a*2*r, -.33+r+b*2*r, .09+rand(0, .03)), 'gloss'+c, seg=8, rows=6)
    box(1.0, .03, .24, (0, -.57, .46), 'walnut')
    for i in range(5):
        box(.1, .012, .1, (-.32+i*.16, -.588, .53), 'paint#f0e2b8')


# ---- home
@asset('home', 'armchair-wingback', HOME+' visual-novel', 'seat furniture')
def _():
    c = 'cloth#3f6b5c'
    box(.62, .58, .16, (0, -.03, .24), c, b=.05)
    box(.6, .6, .15, (0, -.06, .39), c, b=.06)
    with at(0, .27, .3, (-10, 0, 0)):
        extr(mirror2([(0, 0), (.33, 0), (.35, .45), (.3, .72), (.15, .8), (0, .78)]), .15, (0, 0, 0), c, b=.05)
        for x in (-.16, 0, .16):
            for z in (.36, .54):
                ball(.014, (x+(.04 if z > .4 else -.04), -.078, z), 'brass', seg=8, rows=6)
    for s in sides():
        extr([(-.34, .22), (.3, .22), (.38, .95), (.22, 1.0), (.1, .66), (-.3, .6), (-.36, .5)], .11, (s*.36, 0, 0), c, 'yz', b=.045)
        cyl(.07, .6, (s*.37, -.05, .6), c, axis='y')
        for y in (-.26, .28):
            lathe([(0, 0), (.016, 0), (.02, .04), (.032, .2), (.034, .24), (0, .24)], (s*.32, y, 0), 'walnut', 12)
    box(.4, .14, .34, (.02, .1, .55), 'cloth#d8b25a', (-20, 0, 6), b=.06)


@asset('home', 'bookshelf-filled', HOME+' tycoon', 'furniture library')
def _():
    for s in sides():
        box(.03, .3, 1.9, (s*.45, 0, 0), 'walnut')
    box(.96, .32, .035, (0, 0, 1.9), 'walnut')
    box(.87, .012, 1.8, (0, .14, .08), 'walnut')
    box(.87, .28, .07, (0, .0, 0), 'walnut')
    for k in range(5):
        z = .07+k*.365
        box(.87, .28, .025, (0, 0, z), 'walnut')
        x = -.425
        while True:
            w, h = rand(.02, .045), rand(.2, .29)
            if k == 2 and -.1 < x < .12:
                x = .12
            if x+w > .43:
                break
            lean = 0 if rand() < .92 else 4
            box(w-.002, rand(.17, .21), h, (x+w/2+lean*.002, -.02, z+.025), 'leather'+pick('#8a2f2a', '#2f4a6b', '#4a6b3f', '#c9a24a', '#5b3a5e', '#d8cdb4', '#2b2b30', '#b0602e'),
                (0, lean, 0), b=.003)
            if w > .03 and not lean:
                box(w*.9, .02, .008, (x+w/2, -.118, z+.025+h*.75), 'gold', b=.001)
            x += w+.001+lean*.004
    lathe([(0, 0), (.04, 0), (.06, .05), (.03, .11), (.02, .15), (.035, .17), (.028, .17), (0, .1)], (.01, -.02, .825), 'ceramic#4f86a8', 20, sm=3)


@asset('home', 'bed-double-cosy', HOME, 'bedroom furniture')
def _():
    box(1.7, 2.1, .2, (0, 0, .14), 'oak')
    legs(1.7, 2.1, .16, .08, 'oak')
    box(1.62, 2.02, .2, (0, 0, .32), 'cloth#f0ece2', b=.06)
    with at(0, 1.08, 0):
        extr(mirror2([(0, .2), (.88, .2), (.88, 1.0), (.8, 1.1), (.45, 1.12), (0, 1.22)]), .07, m='oak', b=.02)
        for x in (-.55, 0, .55):
            box(.46, .03, .5, (x, -.035, .5), 'oak')

    def quilt(u, v, o=0.):
        t = (u-.5)*2.3
        a = abs(t)
        x = min(a, .84)+.02*min(1, max(0, a-.84)*8)
        d = max(0, a-.84)
        y = -1.06+1.4*v
        return math.copysign(x+o, t) if a > .1 else t, y, .55+o-d-.012*(1+math.sin(u*26)*math.sin(v*17))*(d <= 0)-.25*max(0, .05-v)*20*.05
    sheet(quilt, 34, 18, 'cloth#4a6f94', .04)
    sheet(lambda u, v: quilt(u, .84+.18*v, .03), 34, 3, 'cloth#e9e2d2', .025)
    for s in sides():
        ball(.34, (s*.4, .74, .6), 'cloth#f7f4ec', s=(1, .62, .27), rot=(18, 0, s*3), seg=20, rows=12)
        with at(s*1.12, .85, 0):
            box(.42, .4, .45, (0, 0, .05), 'oak')
            box(.36, .02, .17, (0, -.205, .27), 'oak')
            ball(.014, (0, -.225, .35), 'brass', seg=10, rows=6)
            cyl(.07, .02, (0, 0, .5), 'brass')
            cyl(.012, .2, (0, 0, .5), 'brass')
            lathe([(.13, 0), (.08, .18), (.076, .18), (.126, 0), (.13, 0)], (0, 0, .68), 'glow#ffe2ad*.6', 24)


@asset('home', 'floor-lamp-tripod', HOME, 'light furniture')
def _():
    for i in ring(3):
        rod((.3, 0, 0), (.03, 0, 1.2), .014, 'oak', r2=.012)
        rod((.17, 0, .55), (0, 0, .5), .005, 'brass')
        rod((0, 0, 1.36), (.232, 0, 1.33), .003, 'brass', seg=5)
    cyl(.05, .05, (0, 0, 1.17), 'brass')
    cyl(.01, .2, (0, 0, 1.2), 'brass')
    lathe([(.24, 0), (.19, .32), (.186, .32), (.236, 0), (.24, 0)], (0, 0, 1.3), 'cloth#efe3c8', 32)
    ball(.05, (0, 0, 1.44), 'glow#fff0c0', seg=16)


@asset('home', 'grandfather-clock', HOME+' survival-horror psychological-horror', 'antique furniture')
def _():
    w = 'mahogany'
    box(.56, .32, .12, m=w)
    box(.5, .28, .42, (0, 0, .12), w)
    box(.36, .015, .26, (0, -.143, .2), w)
    box(.54, .31, .05, (0, 0, .54), w)
    for s in sides():
        box(.05, .24, .95, (s*.165, 0, .59), w)
        lathe([(0, 0), (.016, 0), (.012, .02), (.012, .4), (.016, .42), (0, .42)], (s*.215, -.15, 1.63), 'brass', 12)
    box(.34, .02, .95, (0, .1, .59), w)
    box(.3, .008, .92, (0, -.115, .6), 'glass')
    box(.52, .3, .05, (0, 0, 1.54), w)
    box(.44, .26, .48, (0, 0, 1.59), w)
    extr(mirror2([(0, 0), (.27, 0), (.27, .05), (.2, .08), (.1, .2), (.04, .22), (.04, .14), (0, .12)]), .3, (0, 0, 2.07), w, b=.012)
    lathe([(0, 0), (.018, 0), (.03, .03), (.012, .06), (0, .1)], (0, 0, 2.19), 'brass', 14)
    cyl(.17, .015, (0, -.133, 1.83), 'paper', axis='y', seg=36)
    torus(.17, .012, (0, -.14, 1.83), 'brass', axis='y', seg=36, seg2=8)
    with at(0, -.143, 1.83):
        for i in ring(12, .14, axis='y'):
            box(.026, .003, .007, m='black', c=True, b=0)
    with node('hand_hour', 0, -.146, 1.83):
        box(.012, .003, .085, rot=(0, -60, 0), m='black', b=0)
    with node('hand_minute', 0, -.151, 1.83):
        box(.008, .003, .125, rot=(0, 60, 0), m='black', b=0)
    with node('pendulum', 0, 0, 1.5):
        rod((0, 0, 0), (.05, 0, -.62), .005, 'brass')
        cyl(.07, .015, (.055, 0, -.68), 'gold', axis='y', seg=28)
    for x in (-.08, .09):
        rod((x, .04, 1.5), (x, .04, 1.05), .002, 'brass', seg=5)
        cyl(.022, .2, (x, .04, .87), 'brass')


@asset('home', 'kitchen-stove-range', HOME+' cooking-and-time-management', 'appliance oven')
def _():
    c = 'paint#e8e4da'
    box(.75, .62, .86, (0, 0, .05), c, b=.015)
    box(.68, .54, .06, m='black')
    box(.77, .65, .03, (0, 0, .91), 'black')
    for x in sides():
        for y in sides():
            with at(x*.185, y*.15, .94):
                cyl(.05, .012, m='darksteel')
                torus(.085, .006, (0, 0, .025), 'blackiron', seg=24, seg2=6)
                for i in ring(4, .07):
                    box(.075, .01, .012, (0, 0, .014), 'blackiron')
    box(.75, .04, .14, (0, .3, .94), c)
    box(.16, .01, .06, (0, .276, .985), 'screen#4affc0')
    with node('oven_door', 0, -.315, .2):
        box(.66, .03, .5, (0, 0, 0), c, b=.01)
        box(.48, .012, .28, (0, -.014, .1), 'gloss#15181b')
        tube([(-.26, -.01, .45), (-.26, -.05, .45), (.26, -.05, .45), (.26, -.01, .45)], .01, 'chrome', sm=0)
    for i in range(5):
        cyl(.024, .03, (-.26+i*.13, -.32, .81), 'black', axis='y')
        box(.005, .008, .02, (-.26+i*.13, -.337, .812), 'white', b=0)


@asset('home', 'retro-television', HOME+' psychological-horror', 'electronics crt vintage')
def _():
    box(.62, .4, .46, (0, 0, .22), 'walnut', b=.03)
    for x in sides():
        for y in sides():
            rod((x*.24, y*.14, .23), (x*.3, y*.18, 0), .014, 'oak', r2=.008)
    box(.4, .03, .36, (-.075, -.195, .27), 'black', b=.012)
    with at(-.075, -.2, .45, (90, 0, 0)):
        q = rrect(.34, .3, .06, 5)
        loft([np.c_[q*k, np.full(len(q), z)] for k, z in ((1, 0), (.95, .014), (.75, .022), (.4, .027), (.1, .028))], 'screen#7fc4c8*.5')
    box(.12, .02, .36, (.225, -.2, .27), 'metal#b59a6a')
    for z in (.57, .49):
        cyl(.034, .03, (.225, -.22, z), 'black', axis='y')
        cyl(.022, .036, (.225, -.222, z), 'chrome', axis='y')
    for i in range(6):
        box(.09, .006, .006, (.225, -.212, .3+i*.022), 'black', b=0)
    cyl(.05, .02, (0, .05, .68), 'black', r2=.035)
    for s in sides():
        rod((s*.01, .05, .7), (s*.26, .08, 1.08), .003, 'chrome')
        ball(.007, (s*.26, .08, 1.08), 'chrome', seg=8, rows=6)


@asset('home', 'potted-monstera', HOME+' idle-and-incremental', 'plant decor')
def _():
    lathe([(0, 0), (.12, 0), (.13, .02), (.17, .25), (.175, .27), (.155, .27), (.15, .23), (0, .22)], m='terracotta', seg=28)
    cyl(.15, .02, (0, 0, .215), 'soil', seg=20)
    half = [(0, .012), (.03, .1), (.08, .145), (.085, .07), (.105, .068), (.115, .15), (.155, .15), (.15, .06), (.17, .058), (.19, .13), (.225, .115), (.21, .045), (.23, .04), (.255, .075), (.28, .05)]
    o = np.vstack([[(.02, 0)], half, [(.33, 0)], (np.array(half)*[1, -1])[::-1]])
    for i in range(11):
        h = .3+.045*i
        r = .34-.02*i+rand(-.03, .03)
        with at(0, 0, .22, (0, 0, i*137.5)):
            tube([(.02, 0, 0), (r*.4, 0, h*.65), (r, 0, h)], [.009, .005], 'leaf#4a7f3c', 6)
            with at(r-.02, 0, h, (rand(-12, 12), 28, 0)):
                extr(o, .002, (0, 0, 0), 'leaf#3a7a3c', 'xy', b=0)
                rod((0, 0, .002), (.31, 0, .002), .003, 'leaf#7faa5c', r2=.001, seg=5)


@asset('home', 'haunted-doll', 'survival-horror psychological-horror escape-room-and-hidden-object', 'toy horror porcelain')
def _():
    r, sk = 'cloth#5c2632', 'ceramic#eadccb'
    lathe([(0, .06), (.13, .06), (.135, .07), (.1, .16), (.055, .23), (.045, .28), (0, .3)], m=r, seg=42, flute=(14, .05))
    torus(.128, .008, (0, 0, .07), 'cloth#d8cdb8', seg=28, seg2=6)
    ball(.07, (0, 0, .365), sk, s=(1, .92, 1.08), seg=24, rows=16)
    blob(.079, (0, .021, .385), 'fur#2a1c16', (1, .95, .98), n=.05, freq=9, sub=3)
    for s in sides():
        tube([(s*.065, .01, .4), (s*.1, .0, .33), (s*.085, -.01, .26)], [.025, .022, .012], 'fur#2a1c16', 10)
        ball(.018, (s*.024, -.06, .36), 'black', s=(1, .4, 1), seg=14, rows=10)
        ball(.006, (s*.024, -.0675, .362), 'glow#e02a20', seg=8, rows=6)
        tube([(s*.05, 0, .27), (s*.11, -.03, .21), (s*.105, -.09, .19)], [.024, .02, .014], r, 9)
        ball(.015, (s*.105, -.1, .19), sk, seg=10, rows=8)
        tube([(s*.035, -.02, .07), (s*.04, -.12, .04), (s*.045, -.19, .035)], [.022, .02, .017], 'cloth#d8cdb8', 9)
        ball(.024, (s*.046, -.21, .04), 'gloss#1b1517', s=(.8, 1, 1.2), seg=12, rows=8)
        extr([(0, 0), (s*.03, .015), (s*.03, -.015)], .01, (0, -.058, .285), 'cloth#c9b27a', b=0)
    tube([(-.016, -.0605, .333), (0, -.063, .327), (.016, -.0605, .333)], .0022, 'gloss#7a1f22', 5)
    for a, b in (((.03, -.058, .39), (.042, -.055, .376)), ((.042, -.055, .376), (.036, -.057, .345)), ((.042, -.055, .376), (.055, -.045, .37))):
        rod(a, b, .0012, 'black', seg=4)


@asset('home', 'grand-piano', HOME+' tap-rhythm rhythm-action', 'music instrument')
def _():
    k = 'gloss#121214'
    body = np.vstack([[(-.74, -.55), (.74, -.55)], spline([(.74, -.3), (.7, .1), (.45, .42), (.22, .75), (.0, 1.15), (-.35, 1.32), (-.66, 1.18), (-.74, .8)], 5)])
    extr(body, .3, (0, 0, .62), k, 'xy', b=.015)
    extr(inset(body, .05), .02, (0, 0, .912), 'gold', 'xy')
    for i in range(20):
        rod((-.6+i*.055, -.2, .94), (-.62+i*.035, 1.05-.04*i, .94), .002, 'steel', seg=4)
    with node('lid', -.74, .3, .94, (0, -38, 0)):
        with at(.74, -.3, 0):
            extr(np.vstack([[(-.74, -.2), (.735, -.2)], body[3:]]), .02, (0, 0, 0), k, 'xy')
    rod((.5, .1, .93), (.17, .1, 1.62), .01, k)
    box(1.48, .3, .06, (0, -.68, .64), k)
    for s in sides():
        box(.08, .3, .14, (s*.7, -.68, .69), k)
    for i in range(36):
        box(.0355, .15, .02, (-.64+i*.0366, -.74, .705), 'gloss#f4f1e8', b=.002)
    for i in range(35):
        if i % 7 not in (2, 6):
            box(.018, .095, .02, (-.622+i*.0366, -.7, .72), 'gloss#101012', b=.003)
    box(1.4, .02, .13, (0, -.56, .72), k)
    box(.7, .02, .24, (0, -.42, .95), k, (-15, 0, 0))
    for x, y in ((-.6, -.4), (.6, -.4), (-.3, .9)):
        lathe([(0, .04), (.03, .04), (.025, .1), (.05, .5), (.055, .62), (0, .62)], (x, y, 0), k, 16)
        ball(.028, (x, y, .028), 'brass', seg=12, rows=8)
    box(.2, .03, .5, (0, -.1, .12), k)
    for x in (-.06, 0, .06):
        box(.025, .14, .012, (x, -.17, .13), 'brass')
