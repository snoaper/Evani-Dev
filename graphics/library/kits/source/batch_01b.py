"""Batch 1: city and nature."""
from batch_01_kit import *  # noqa: F401,F403
from families import text


# ---- city
@asset('city', 'sedan-family-blue', CITY+' arcade-racer', 'car vehicle')
def _():
    saloon('#1f4f96')


@asset('city', 'taxi-yellow', CITY, 'car cab vehicle')
def _():
    car('#f2b71f', rim='gunmetal', spokes=0, L=4.6, wb=2.75)
    box(.5, .2, .15, (0, .4, 1.45), 'glow#fff2b8', b=.03)
    box(.52, .22, .03, (0, .4, 1.435), 'black')
    for s in sides():
        for i in range(16):
            for j in range(2):
                if (i+j) % 2:
                    box(.012, .1, .05, (s*.89, -.9+i*.12, .62+j*.05), 'black', b=0)


@asset('city', 'city-bus', CITY, 'public transport vehicle')
def _():
    c = 'paint#c8372d'
    carve(lambda: box(2.5, 11, 2.75, (0, 0, .35), c, b=.16),
          *[lambda y=y: cyl(.6, 4, (0, y, .5), axis='x', seg=32) for y in (-3.6, 2.9)],
          *[lambda s=s: box(.1, 10.2, .95, (s*1.25, .1, 1.75), b=.03) for s in sides()], lambda: box(2.2, .12, 1.35, (0, -5.5, 1.4), b=.05),
          lambda: box(2.0, .14, .8, (0, 5.5, 1.85), b=.05))
    box(2.45, 10.9, 1.3, (0, 0, 1.6), 'gloss#1c2830', b=.02)
    box(2.42, 10.6, .3, (0, 0, .3), 'black')
    for s in sides():
        for i in range(7):
            box(.03, .1, .95, (s*1.235, -4+i*1.4, 1.75), 'black')
        for y in (-3.6, 2.9):
            with node(f"wheel_{'f' if y < 0 else 'r'}{'l' if s > 0 else 'r'}", s*1.08, y, .5):
                wheel(.5, .3, rim='silver', spokes=0, side=s, hub=.58)
        box(.4, .06, .22, (s*.85, -5.5, .8), 'glow#f4f7ff')
        box(.25, .06, .4, (s*1.0, 5.5, .9), 'glow#d01f1f')
        tube([(s*1.2, -5.4, 2.5), (s*1.5, -5.7, 2.5), (s*1.5, -5.72, 2.3)], .025, 'black')
        box(.2, .08, .4, (s*1.5, -5.74, 1.95), 'black', b=.03)
    box(1.5, .07, .3, (0, -5.49, 2.78), 'glow#ffb23a')
    for y in (-4.8, .3):
        for k in sides():
            box(.05, .62, 2.1, (1.24, y+k*.33, .5), 'black')
            box(.03, .5, 1.75, (1.256, y+k*.33, .7), 'gloss#2a3b46')
    box(1.6, 2.2, .22, (0, 2, 3.09), 'white', b=.06)
    box(2.53, 9.5, .1, (0, 0, 1.35), 'white', b=.01)


@asset('city', 'street-lamp-modern', CITY, 'light road furniture')
def _():
    cyl(.13, .5, m='gunmetal', r2=.11)
    tube([(0, 0, .45), (0, 0, 3.5), (0, 0, 5.4), (0, -.5, 6.0), (0, -1.5, 6.1)], [.075, .06, .05, .045, .04], 'gunmetal', 12, 8)
    box(.24, .75, .09, (0, -1.75, 6.05), 'gunmetal', b=.03, taper=.85)
    box(.18, .58, .02, (0, -1.75, 6.036), 'glow#fff0c8', b=0)
    box(.1, .02, .24, (0, -.115, .15), 'darksteel')
    for i in ring(4, .17, 45):
        cyl(.018, .05, m='steel', seg=6)
    cyl(.22, .025, m='gunmetal')


@asset('city', 'traffic-light-post', CITY, 'signal road furniture')
def _():
    cyl(.16, .06, m='gunmetal')
    cyl(.055, 3.4, (0, 0, .05), 'gunmetal', seg=16)
    box(.3, .16, .92, (0, -.12, 2.5), 'black', b=.03)
    box(.46, .015, 1.08, (0, -.05, 2.42), 'black')
    for i, c in enumerate(('gloss#14552a', 'gloss#6b4a10', 'glow#ff3b2e')):
        cyl(.095, .03, (0, -.205, 2.65+i*.28), c, axis='y')
        with at(0, -.2, 2.65+i*.28, (90, 0, 0)):
            extr(np.vstack([arc(.12, -10, 190, 14), arc(.108, 190, -10, 14)]), .14, m='black', plane='xy', b=0)
    box(.2, .12, .34, (0, -.09, 1.9), 'black', b=.02)
    box(.12, .02, .11, (0, -.152, 2.08), 'gloss#6b1a14')
    box(.12, .02, .11, (0, -.152, 1.93), 'glow#2fe06a')
    box(.12, .1, .2, (0, -.08, 1.0), 'paint#f0b429', b=.02)
    cyl(.03, .02, (0, -.135, 1.1), 'steel', axis='y')


@asset('city', 'fire-hydrant-red', CITY, 'street furniture water')
def _():
    c, w, st = 'enamel~.6#b3241b', 'enamel~.6#dcd8cc', 'iron#6b665f'

    def bolt(p, r=.011, rot=(0, 0, 0)):
        with at(*p, rot=rot):
            cyl(r*1.45, r*.25, (0, 0, 0), st, seg=16)
            cyl(r, r*.85, (0, 0, r*.25), st, seg=6, b=r*.12)
            cyl(r*.55, r*1.5, (0, 0, r*.25), 'rust', seg=12, b=r*.15)
    # base flange, barrel with cast seams, bonnet flange
    lathe([(0, 0), (.168, 0), (.172, .004), (.172, .026), (.166, .032), (.134, .036), (.122, .05), (.117, .075), (.1165, .11), (0, .11)], m=c, seg=36)
    lathe([(0, .10), (.1165, .10), (.1175, .115), (.1215, .122), (.1215, .134), (.1165, .141), (.1125, .16), (.1115, .395), (.1155, .405), (.134, .412), (.137, .416), (.137, .434), (.133, .438), (0, .438)], m=c, seg=36)
    for i in ring(8, .150, 22.5):
        bolt((0, 0, .032), .0115)
    for i in ring(8, .1245, 22.5):
        bolt((0, 0, .468), .0085)
        cyl(.007, .03, (0, 0, .392), st, seg=6)
    lathe([(0, .441), (.133, .441), (.137, .445), (.137, .463), (.133, .467), (.114, .472), (.1115, .50), (.106, .53), (.094, .562), (.074, .592), (.05, .613), (.044, .617), (.046, .624), (.046, .636), (.042, .641), (0, .641)], m=c, seg=36)
    for i in ring(8):
        tube([(.1115*math.cos(0), 0, .478), (.108, 0, .53), (.095, 0, .566), (.075, 0, .597), (.052, 0, .616)], [.006, .0075, .0075, .007, .004], c, 8, 4)
    # operating nut
    lathe([(0, .641), (.036, .641), (.038, .645), (.036, .652), (.026, .656), (0, .656)], m=st, seg=28)
    cyl(.0215, .045, (0, 0, .654), st, seg=5, b=.004)
    # raised cast lettering plate and seam
    for s in sides():
        box(.006, .004, .26, (s*.113, .0, .15), c, (0, 0, 0), b=.0015)
    with at(0, 0, 0):
        extr(soften([(-.05, -.032), (.05, -.032), (.05, .032), (-.05, .032)], .008), .008, (0, .1115, .29), c, 'xz', b=.002)
        text('1927', .032, (0, .1165, .276), w, (0, 0, 180), .003)

    def outlet(r, L, cap, lugs):
        """Nozzle along -Y from the barrel surface, with a lugged cap and its chain."""
        with at(0, 0, 0, (90, 0, 0)):
            lathe([(0, .07), (r*1.42, .07), (r*1.36, .112), (r*1.16, .120), (r*1.12, .128), (r*1.12, L), (r*1.3, L+.002), (r*1.34, L+.006), (r*1.34, L+.016), (r*1.3, L+.02), (0, L+.02)], m=c, seg=32)
            lathe([(0, L+.021), (r*1.22, L+.021), (r*1.26, L+.025), (r*1.26, L+cap*.72), (r*1.18, L+cap*.9), (r*.7, L+cap), (r*.55, L+cap*1.05), (0, L+cap*1.05)], m=w, seg=32)
            for i in ring(lugs, r*1.27, 20):
                box(r*.22, r*.34, cap*.52, (0, 0, L+.026), w, b=.003, taper=(.8, .8))
            cyl(r*.36, cap*.55, (0, 0, L+cap), st, seg=5, b=.003)
            for i in ring(6, r*1.23, 10):
                cyl(.0042, .010, (0, 0, L+.016), st, seg=6)
    for z, rot, r, L, cap, n in ((.30, 0, .056, .165, .05, 4), (.325, 90, .040, .15, .042, 3), (.325, -90, .040, .15, .042, 3)):
        with at(0, 0, z, (0, 0, rot)):
            outlet(r, L, cap, n)
            ball(.009, (.074, -.0835, -.055), st, seg=12)
            chain((r*1.24, -L-.030, -r*.35), (.075, -.09, -.06), .017, .0021, st, sag=.03)


@asset('city', 'park-bench-slatted', CITY+' life-sim', 'seat furniture')
def _():
    m = 'blackiron'
    for x in (-.75, 0, .75):
        tube([(x, -.28, 0), (x, -.24, .2), (x, -.27, .42)], .022, m)
        tube([(x, .3, 0), (x, .16, .22), (x, .17, .42), (x, .32, .9)], .022, m)
        beam((x, -.27, .41), (x, .18, .395), .035, .03, m)
        tube([(x, -.26, .42), (x, -.28, .62), (x, -.1, .66), (x, .24, .64)], .016, m)
        for y in (-.28, .3):
            cyl(.045, .02, (x, y, 0), m, seg=12)
    for i in range(5):
        box(1.8, .075, .03, (0, -.23+i*.092, .428-.003*i), 'oak')
    for i in range(4):
        t = .12+i*.1
        box(1.8, .03, .078, (0, .15+t*.36, .43+t), 'oak', (-17, 0, 0))


@asset('city', 'newspaper-kiosk', CITY+' tycoon', 'shop stall building')
def _():
    g = 'enamel#2d5a45'
    box(2.6, 1.8, .12, (0, 0, 0), 'concrete')
    box(2.4, 1.6, 1.0, (0, 0, .12), g)
    for x in sides():
        for y in sides():
            box(.1, .1, 1.35, (x*1.15, y*.75, 1.1), g)
        box(.04, 1.4, 1.2, (x*1.16, 0, 1.12), g)
    box(2.3, .04, 1.2, (0, .76, 1.12), g)
    box(2.5, .5, .05, (0, -.95, 1.08), 'oak')
    box(2.7, 1.9, .16, (0, 0, 2.42), g, b=.05)
    lathe([(0, 0), (.9, 0), (.85, .1), (.45, .3), (.12, .4), (.05, .55), (0, .6)], (0, 0, 2.58), g, 8, soft=20)
    for i in range(9):
        box(.28, .9, .02, (-1.12+i*.28, -1.3, 2.12), 'cloth#d9482f' if i % 2 else 'cloth#f2ead8', (30, 0, 0))
    for i in range(7):
        for j in range(2):
            box(.26, .02, .33, (-1.0+i*.33, -.83, .3+j*.38), 'paper'+pick('#d8574a', '#4a86c8', '#e8c44a', '#efe9da', '#5aa57a'), (6, 0, 0))
    for i in range(8):
        box(.24, .32, rand(.03, .12), (-1.05+i*.3, -1.0, 1.13), 'paper'+pick('#e8e2d2', '#c8d4dc', '#e4c9b0'), (0, 0, rand(-4, 4)))
    for r in range(3):
        box(2.1, .25, .03, (0, .6, 1.3+r*.35), 'oak')
        for i in range(10):
            box(.15, .12, .22, (-.95+i*.21, .58, 1.33+r*.35), 'paper'+pick('#c8574a', '#4a76b8', '#e0b84a', '#7a5aa5', '#5aa57a'))
    box(1.6, .05, .3, (0, -.97, 2.62), 'enamel#f2ead8', b=.02)
    for i in range(6):
        box(.14, .03, .16, (-.55+i*.22, -.988, 2.69), g)


@asset('city', 'bicycle-commuter', CITY+' life-sim', 'bike transport')
def _():
    c = 'paint#2b8a7a'
    for y, n in ((-.52, 'front'), (.52, 'rear')):
        with node(f'wheel_{n}', 0, y, .34):
            torus(.325, .018, m='tyre', axis='x', seg=40, seg2=8)
            torus(.302, .009, m='silver', axis='x', seg=40, seg2=6)
            cyl(.018, .09, m='steel', axis='x', seg=12)
            for i in ring(18, 0, axis='x'):
                rod((.02 if i % 2 else -.02, 0, .015), (0, 0, .3), .0012, 'steel', seg=4)
    bb, st = (0, .09, .28), (0, .22, .78)
    rod(bb, st, .016, c)
    rod(bb, (0, -.375, .74), .018, c)
    rod((0, .2, .72), (0, -.36, .84), .016, c)
    rod((0, -.39, .7), (0, -.345, .92), .02, c)
    for s in sides():
        rod((s*.03, .52, .34), (s*.012, .2, .7), .008, c)
        rod((s*.04, .52, .34), (s*.012, .09, .28), .009, c)
        tube([(s*.035, -.52, .34), (s*.035, -.45, .56), (s*.012, -.395, .7)], .01, c)
        tube([(s*.0, -.335, .985), (s*.18, -.36, 1.0), (s*.28, -.25, 1.01)], .011, 'steel')
        cyl(.016, .1, (s*.28, -.22, 1.01), 'rubber', axis='y')
        rod((s*.02, .09, .28), (s*.075, .09+s*.12, .28-s*.1), .009)
        box(.09, .06, .02, (s*.12, .09+s*.12, .27-s*.1), 'black')
    rod((0, -.345, .9), (0, -.335, .985), .013)
    rod((0, .22, .78), (0, .235, .9), .012)
    extr([(0, -.13), (.02, -.1), (.035, 0), (.075, .08), (.06, .13), (-.06, .13), (-.075, .08), (-.035, 0), (-.02, -.1)], .05, (0, .24, .9), 'leather', 'xy', b=.02)
    extr(gear(32, .09, .008), .006, (.03, .09, .28), 'steel', 'yz', holes=[circ(.05, 20)])
    for z in (.085, -.085):
        rod((.036, .09, .28+z), (.036, .52, .34+z*.35), .004, 'gunmetal', seg=5)
    for y, a, b in ((-.52, 10, 140), (.52, -5, 155)):
        def guard(u, v):
            t = math.radians(a+(b-a)*u) if y < 0 else math.radians(180-(a+(b-a)*u))
            return -.025+.05*v, y+.36*math.cos(t)*(1 if y > 0 else -1)*-1, .34+.36*math.sin(t)
        sheet(guard, 16, 2, c, .004)
    planks(.13, .36, .012, 3, (0, .52, .77), 'steel', along='y', gap=.03)
    for s in sides():
        rod((s*.05, .62, .77), (s*.03, .52, .34), .005)
    cyl(.03, .04, (0, -.42, .84), 'glow#fff4d0', axis='y')


@asset('city', 'office-tower-glass', TOWN+' tycoon', 'building skyscraper')
def _():
    box(24, 24, .4, m='concrete')
    box(20, 20, 5, (0, 0, .4), 'gloss#20303c')
    for i in ring(4):
        for k in range(6):
            box(.7, .7, 5, (9.9, -9+k*3.6, .4), 'concrete')
    box(22, 22, .8, (0, 0, 5.4), 'white')
    for w, n, z in ((19, 11, 6.2), (15, 8, 6.2+11*3.6)):
        box(w, w, n*3.6, (0, 0, z), 'gloss#2c5672', b=.05)
        for f in range(n):
            box(w+.35, w+.35, .5, (0, 0, z+f*3.6), 'paint#d3d9dd', b=.05)
        for i in ring(4):
            for j in range(9):
                box(.22, .22, n*3.6, (w/2+.12, -w/2+w*(j+.5)/9, z), 'paint#d3d9dd', b=.03)
        box(w+.6, w+.6, .7, (0, 0, z+n*3.6), 'paint#d3d9dd')
    t = 6.2+19*3.6+.7
    box(6, 5, 3, (-2, 1, t), 'concrete')
    for i in range(3):
        box(2, 1.6, 1.4, (4.5, -4+i*3, t), 'metal#aab0b4')
        cyl(.6, .2, (4.5, -4+i*3, t+1.4), 'black')
    cyl(.16, 9, (-3, 1, t+3), 'steel', r2=.05)
    ball(.25, (-3, 1, t+12), 'glow#ff3b30', seg=10, rows=8)
    box(5.6, .4, 3.6, (0, -10.12, .4), 'glow#ffe3a8')
    box(8, 3, .3, (0, -11, 4.2), 'steel')


# ---- nature
@asset('nature', 'oak-tree-broad', WILD+' farming-sim', 'tree foliage')
def _():
    t = branches(5.2, .3, 2, 7, spread=62)
    foliage(t, 1.05, 62, .4, .28, flat=.75)


@asset('nature', 'pine-tree-tall', WILD+' battle-royale', 'tree conifer evergreen')
def _():
    tube([(0, 0, 0), (.05, 0, 4), (0, .03, 9.4)], [.26, .15, .02], 'bark', 10)
    for i in range(58):
        f = i/57
        L = 2.3*(1-f)**.8+.2
        with at(0, 0, 1.6+7.4*f**.92, (0, 0, i*137.5+rand(-10, 10))):
            plume([(L*t, 0, -.32*L*t*t+.1*L*t) for t in np.linspace(0, 1, 6)], .42*L+.1, 11, tint=('#24472e', '#6a9a5c'), w=.06*L+.03, sweep=.8, droop=.2,
                  r=(.02, .004), stem='bark', ends=.45)


@asset('nature', 'palm-tree-coastal', WILD+' 3d-platformer', 'tree tropical beach')
def _():
    p = [(0, 0, 0), (.35, 0, 1.5), (.8, 0, 3.2), (1.0, 0, 5)]
    tube(p, [.22, .16, .14, .13], 'bark#9a8160', 12, 8)
    q = spline(p, 7)
    for i in range(1, len(q)):
        torus(.165-.04*i/len(q), .022, q[i], 'bark#7d6748', (0, 14, 0), 12, 5)
    with at(1.0, 0, 5.0):
        for i in range(13):
            e = math.radians(50-i*7)
            with at(rot=(0, 0, i*137.5)):
                plume([(2.5*t*math.cos(e*.4), 0, 2.5*(t*math.sin(e)*1.1-1.15*t*t)) for t in np.linspace(0, 1, 9)], .66, 27)
        for i in ring(5, .16):
            ball(.12, (0, 0, -.16), 'wood#6b4a2a', s=(1, 1, 1.15), seg=12, rows=8)


@asset('nature', 'mossy-boulder', WILD, 'rock stone')
def _():
    rock(1.9, 1.5, 1.15, m='stone', seed=5, sub=4, cuts=20)
    rock(.7, .6, .42, (1.05, -.4, 0), 'stone', seed=8)
    rock(.42, .5, .28, (-.95, -.62, 0), 'stone', seed=11)
    for x, y, z, r in ((-.2, .1, 1.0, .5), (.35, .2, .93, .36), (-.55, -.05, .84, .3), (1.05, -.38, .37, .2)):
        moss(r, (x, y, z))
    for p in ((-1.05, -.2, 0), (.4, -.85, 0), (1.35, .1, 0)):
        tuft(14, .3, .025, .08, at_=p)


@asset('nature', 'red-toadstool-cluster', WILD+' 3d-platformer', 'mushroom fungus fairy')
def _():
    c = 'food#efe6cf'
    for x, y, h, r, le in ((0, 0, .26, .13, 4), (.16, -.06, .16, .08, -12), (-.13, -.08, .12, .062, 14), (.05, -.16, .07, .035, 5)):
        with at(x, y, 0, (0, le, 0)):
            lathe([(0, 0), (r*.36, 0), (r*.32, h*.12), (r*.2, h*.4), (r*.19, h*.92), (0, h*.95)], m=c, seg=16)
            lathe([(r*.19, h*.62), (r*.42, h*.6), (r*.2, h*.7)], m=c, seg=16)
            lathe([(r*.18, h*.9), (r*.9, h*.86), (r, h*.87), (r*.98, h*.93), (r*.82, h+r*.36), (r*.45, h+r*.62), (0, h+r*.7)], m='gloss#c8281f', seg=28, sm=2)
            for i in ring(28):
                box(r*.7, r*.012, r*.07, (r*.53, 0, h*.88-r*.07), c, b=0)
            for i in range(13):
                a, t = i*2.4, math.sqrt((i+.5)/14)
                rr = r*.93*t
                z = np.interp(rr, [0, r*.45, r*.82, r*.98], [h+r*.7, h+r*.62, h+r*.36, h*.95])
                ball(r*rand(.06, .13), (rr*math.cos(a), rr*math.sin(a), z), 'food#f6f0e0', s=(1, 1, .45), rot=(0, t*60, math.degrees(a)), seg=8, rows=6)
    tuft(26, .11, .008, .2)


@asset('nature', 'fallen-log-hollow', WILD, 'wood forest dead tree')
def _():
    with at(0, 0, .3, (0, 90, 0)):
        lathe([(.2, -1.2), (.19, -.4), (.2, .6), (.21, 1.25), (.3, 1.22), (.31, .6), (.285, -.3), (.32, -1.22), (.2, -1.2)][::-1], m='bark', seg=28, flute=(7, .035))
    for x, a, l in ((-.4, 40, .45), (.5, -35, .35)):
        with at(x, 0, .5, (a, 15, 0)):
            tube([(0, 0, 0), (.02, 0, l*.6), (.08, 0, l)], [.07, .05, .035], 'bark', 8)
    for i in range(5):
        ball(.075, (-.7+i*.33, -.27, .28+.06*(i % 2)), 'food#c98a4b', s=(1.2, .9, .3), lo=-20, seg=14, rows=8)
    moss(.42, (.25, .02, .56), (1.5, .55, .16))
    moss(.25, (-.75, .05, .58), (1.3, .7, .15))
    for x in (-1.1, .1, 1.0):
        tuft(12, .28, .02, .1, at_=(x, -.36, 0))


@asset('nature', 'wildflower-patch', WILD+' farming-sim', 'flowers meadow plants')
def _():
    tuft(90, .24, .01, .42)
    for i in range(17):
        r, a = .4*math.sqrt(rand()), rand(0, TAU)
        x, y, h = r*math.cos(a), r*math.sin(a), rand(.22, .42)
        lx, ly = rand(-.05, .05), rand(-.05, .05)
        tube([(x, y, 0), (x+lx*.3, y+ly*.3, h*.6), (x+lx, y+ly, h)], .0025, 'leaf#4f8a3a', 4, 2)
        k = i % 4
        with at(x+lx, y+ly, h, (rand(-22, 22), rand(-22, 22), 0)):
            for _ in ring(8 if k != 3 else 5, .008):
                leaf(.034 if k != 3 else .04, .014 if k != 3 else .034, m=('leaf#e8e4f0', 'leaf#e4b72e', 'leaf#7a58c2', 'leaf#d84a5a')[k], rot=(0, -12, 0), n=2)
            ball(.0095, (0, 0, .003), 'leaf#d99a22' if k != 3 else 'black', s=(1, 1, .6), seg=8, rows=6)


@asset('nature', 'campfire-lit', WILD+' colony-sim', 'fire camp light')
def _():
    stones(10, .42, .2)
    cyl(.36, .03, m='soil#2a2422', seg=18)
    for i in ring(6, .02):
        beam((.3, 0, .05), (0, .01, .34), .07, .07, 'bark')
    for i in range(3):
        a = i*1.1
        rod((-.25*math.cos(a), -.25*math.sin(a), .07), (.25*math.cos(a), .25*math.sin(a), .1), .035, 'bark#3a2d26', seg=8)
    flame(.6, .17, (0, 0, .1), 6)
    for i in range(9):
        a = rand(0, TAU)
        rock(.05, .05, .035, (.2*math.cos(a), .2*math.sin(a), .03), 'glow#ff5a1c', sub=1)


@asset('nature', 'cactus-saguaro', WILD+' open-world-rpg', 'desert plant')
def _():
    def limb(p, r):
        q = spline(p, 6)
        k = 24
        d = np.gradient(q, axis=0)
        R = []
        for j, c in enumerate(np.vstack([q, q[-1:]+d[-1:]/np.linalg.norm(d[-1])*r*.45, q[-1:]+d[-1:]/np.linalg.norm(d[-1])*r*.62])):
            e = d[min(j, len(q)-1)]
            e = e/np.linalg.norm(e)
            u = np.cross(e, (0, 1, 0))
            u /= np.linalg.norm(u)
            v = np.cross(e, u)
            f = 1 if j < len(q) else (.75 if j == len(q) else .25)
            a = np.arange(k*2)*TAU/(k*2)
            rr = r*f*(1+.09*np.cos(a*12))
            R.append(c+np.outer(rr*np.cos(a), u)+np.outer(rr*np.sin(a), v))
        loft(R, 'leaf#5a8c4e', soft=70)
        for c, ring_ in list(zip(q, R))[1:-1:2]:
            for i in range(0, k*2, 4):
                o = ring_[i]-c
                rod(ring_[i], ring_[i]+o*.2+[0, 0, .02], .006, 'bone', r2=.001, seg=4)
    limb([(0, 0, 0), (0, 0, 1), (0, 0, 2), (0, 0, 2.9)], .22)
    limb([(.1, 0, 1.0), (.52, 0, 1.05), (.68, 0, 1.4), (.68, 0, 2.2)], .14)
    limb([(-.1, 0, 1.35), (-.45, 0, 1.4), (-.58, 0, 1.7), (-.58, 0, 2.1)], .12)
    for x, z in ((0, 3.02), (.68, 2.27)):
        with at(x, 0, z):
            for i in ring(7, .02):
                leaf(.11, .06, m='leaf#e86aa0', rot=(0, -40, 0))
            ball(.03, (0, 0, .03), 'leaf#f2c84a', seg=8, rows=6)
    for i in range(4):
        rock(.16, .14, .1, (rand(-.5, .5), rand(-.45, -.25), 0), 'sandstone', sub=2)


@asset('nature', 'stone-cairn-trail', WILD, 'marker rock landmark')
def _():
    z = 0
    for w, h in ((.62, .2), (.5, .16), (.42, .17), (.32, .12), (.24, .13), (.15, .1)):
        rock(w, w*rand(.75, .95), h*1.06, (rand(-.03, .03), rand(-.03, .03), z), pick('stone', 'granite', 'stone#a1917a'), (0, 0, rand(0, 180)))
        z += h*.94
    for i in range(6):
        a = i*1.05
        rock(.14, .12, .08, (.42*math.cos(a), .42*math.sin(a), 0), 'stone', (0, 0, i*40), sub=2)
    tuft(18, .2, .012, .1, at_=(.3, -.25, 0))
    tuft(14, .16, .012, .1, at_=(-.35, .1, 0))
