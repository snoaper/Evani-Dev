"""Batch 6: toys and playgrounds."""
from batch_06_parts import *  # noqa: F401,F403


TY = 'physics-sandbox party-minigames escape-room-and-hidden-object'


@asset('play', 'toy-robot-tin', TY, 'tin toy retro')
def _():
    b, r = 'enamel#7aa8b8', 'gloss#d8402a'
    b = 'gloss#6aa0b4'
    box(.09, .06, .1, (0, 0, .07), b, b=.008); box(.07, .055, .055, (0, 0, .182), b, b=.008); cyl(.015, .014, (0, 0, .169), 'chrome')
    for s in sides():
        cyl(.011, .008, (s*.017, -.029, .212), 'glow#ffd84a*1.1', axis='y', seg=18); torus(.012, .0025, (s*.017, -.03, .212), 'chrome', axis='y', seg=20, seg2=6); cyl(.008, .012, (s*.04, 0, .21), r, axis='x')
        box(.032, .045, .055, (s*.024, 0, .016), 'chrome', b=.004); box(.038, .07, .02, (s*.024, -.008, 0), r, b=.006)
        with node('arm_l' if s > 0 else 'arm_r', s*.054, 0, .15):
            cyl(.014, .016, m='chrome', axis='x'); rod((s*.008, 0, 0), (s*.02, -.045, -.04), .008, 'chrome'); torus(.013, .005, (s*.022, -.056, -.05), r, axis='x', seg=16, seg2=7, arc_=260)
    box(.06, .004, .05, (0, -.031, .1), 'white', b=.001); [cyl(.006, .006, ((i-1)*.018, -.034, .135), 'gloss'+c, axis='y') for i, c in enumerate(('#e84a3a', '#f0c83a', '#4ab05a'))]; cyl(.017, .003, (0, -.034, .115), 'black', axis='y'); rod((0, -.036, .113), (.01, -.036, .122), .0012, r)
    rod((0, 0, .237), (0, 0, .262), .002, 'chrome'); ball(.006, (0, 0, .265), r)
    with node('key', 0, .032, .12):
        rod((0, 0, 0), (0, .025, 0), .004, 'brass'); [torus(.011, .0035, (0, .034, s*.012), 'brass', axis='x', seg=18, seg2=6) for s in sides()]


@asset('play', 'building-blocks-alphabet', TY, 'wooden toy cubes nursery')
def _():
    C = ('#d8402a', '#3f7fc0', '#e8b030', '#4a9a4a')
    for i, (x, y, z, a, t) in enumerate(((-.062, 0, 0, 8, 'A'), (.0, .01, 0, -5, 'B'), (.063, -.005, 0, 12, 'C'), (-.03, .005, .056, -8, 'D'), (.034, 0, .056, 14, 'E'), (.004, 0, .112, 4, 'F'))):
        with at(x, y, z, (0, 0, a)):
            box(.054, .054, .054, m='pine', b=.004)
            for k in range(4):
                with at(rot=(0, 0, k*90)):
                    extr(np.array(rrect(.047, .047, .004, 3)), .002, (0, -.027, .0275), 'paint'+C[(i+k) % 4], b=.0004, holes=[np.array(rrect(.039, .039, .002, 3))]); text(t if k % 2 == 0 else str(i+1), .026, (0, -.0272, .0275), 'paint'+C[(i+k) % 4], t=.0025)


@asset('play', 'rocking-horse-wooden', TY+' survival-horror', 'nursery toy antique')
def _():
    m, c = 'wood#c89a62', 'gloss#c8402a'
    for s in sides():
        extr(np.vstack([[(y, .3-math.sqrt(1.0-y*y)+.72) for y in np.linspace(-.55, .55, 22)], [(y, .36-math.sqrt(1.0-y*y)+.72) for y in np.linspace(.55, -.55, 22)]])-[0, .02], .035, (s*.15, 0, 0), c, 'yz')
        for y in (-.24, .26):
            tube([(s*.08, y*.8, .42), (s*.13, y*1.1, .25), (s*.15, y*1.15, .09)], [.045, .028, .03], m, 10)
    sdf([((0, -.22, .46), (0, .24, .47), .12, .125, '#c89a62'), ((0, -.24, .5), (0, -.36, .72), .085, .06, '#c89a62'), ((0, -.36, .74), (0, -.5, .66), .06, .036, '#c89a62')]+[((s*.03, -.34, .78), (s*.035, -.335, .83), .016, .006, '#c89a62') for s in sides()], .03, 40, 'wood#ffffff')
    for i in range(9):
        t = i/8
        ball(.035, (0, -.2-.13*t+.03, .56+.26*t), 'rope#f0e0b8', s=(.5, 1, 1.1), seg=10, rows=7)
    tube([(0, .33, .52), (0, .43, .5), (0, .46, .38), (0, .43, .3)], [.02, .04, .035, .008], 'rope#f0e0b8', 9)
    extr(spline([(-.1, .0), (.0, -.02), (.12, .03), (.12, .055), (0, .015), (-.09, .045)], 3, True), .2, (0, .02, .59), c, 'yz', b=.02); rod((-.15, -.27, .66), (.15, -.27, .66), .015, m); eyes(.056, -.42, .755, .012, 'black') ; torus(.05, .007, (0, -.44, .7), c, (65, 0, 0), seg=22, seg2=6)


@asset('play', 'dolls-house-pink', TY, 'toy miniature home')
def _():
    w, p = 'white', 'paint#f0a8bc'
    box(.8, .4, .03, m='pine'); box(.76, .02, .62, (0, .18, .03), p); [box(.02, .36, .62, (x, 0, .03), p) for x in (-.37, .37)]; box(.02, .34, .6, (.02, 0, .035), w); box(.72, .34, .02, (0, 0, .33), 'pine'); box(.76, .38, .02, (0, 0, .65), 'pine')
    gable(.8, .4, .3, (0, 0, .67), 'paint#c85a7a', p, .03, .02)
    window(.12, .14, (0, -.2, .7), frame='white', t=.02, lit='glow#ffe0a0*.6')
    with at(-.18, .06, .35):
        box(.13, .2, .05, m=w); box(.12, .19, .025, (0, 0, .045), 'cloth#a8c8e8', b=.01); box(.13, .015, .12, (0, .1, 0), w); box(.07, .04, .02, (0, .065, .068), 'white', b=.008)
    with at(.2, .08, .35):
        cyl(.04, .07, m='white'); box(.13, .06, .05, (.0, .06, 0), 'gloss#f4f4f0', b=.012)
    with at(-.2, .02, .04):
        cyl(.07, .01, (0, 0, .08), 'oak'); cyl(.01, .08, m='oak'); [cyl(.022, .045, (x, 0, 0), 'paint#e86a8a') for x in (-.1, .1)]
    with at(.2, .1, .04):
        box(.2, .07, .05, m='cloth#7ac0b8', b=.015); box(.2, .025, .11, (0, .04, 0), 'cloth#7ac0b8', b=.012)
    for x, z in ((-.18, .5), (.2, .5), (-.18, .18), (.2, .2)):
        box(.1, .006, .09, (x, .168, z), 'glow#cfe8ff*.5'); [box(.11, .01, .01, (x, .166, z+q), w) for q in (-.005, .09)]
    cyl(.03, .12, (.28, .08, .8), 'brick')


@asset('play', 'spinning-top-striped', TY+' one-tap-casual', 'tin toy')
def _():
    with node('top', 0, 0, .005, (12, 0, 0)):
        lathe([(0, 0), (.008, .008), (.012, .03), (.06, .06)], m='chrome', seg=26)
        for i, (a, b, c) in enumerate((((.06, .06), (.09, .085), '#d8402a'), ((.09, .085), (.092, .1), '#f0c030'), ((.092, .1), (.075, .12), '#3f7fc0'), ((.075, .12), (.045, .135), '#f4f0e4'), ((.045, .135), (.012, .142), '#4a9a4a'))):
            lathe([a, ((a[0]+b[0])/2*1.01, (a[1]+b[1])/2), b], m='gloss'+c, seg=40)
        cyl(.008, .09, (0, 0, .14), 'chrome'); lathe([(0, 0), (.014, 0), (.02, .012), (.016, .03), (0, .034)], (0, 0, .225), 'gloss#d8402a', 20)
        for i in ring(10, .0835):
            ball(.006, (0, 0, .111), 'gold', s=(.6, 1, 1), seg=8, rows=6)


@asset('play', 'yo-yo-and-marbles', TY+' physics-puzzle', 'toy glass balls')
def _():
    with at(-.03, 0, .03, (0, 0, 25)):
        for s in sides():
            lathe([(0, .004), (.012, .004), (.028, .006), (.03, .01), (.024, .018), (0, .02)], (0, 0, 0), 'gloss#d8302a', 34, (0, s*90, 0)); lathe([(0, .0195), (.012, .02), (0, .0212)], (0, 0, 0), 'gold', 20, (0, s*90, 0))
        cyl(.01, .01, m='white', axis='x')
    tube([(-.02, 0, .04), (.0, -.03, .058), (.02, -.06, .003), (.0, -.09, .002), (-.04, -.08, .002), (-.05, -.06, .002)], .0011, 'white', 6); torus(.009, .0011, (-.058, -.056, .002), 'white', seg=16, seg2=5)
    for i, (x, y, r, c, d) in enumerate(((.03, .0, .012, '#4aa8e0', '#f4f4f0'), (.055, -.02, .012, '#5ac06a', '#f0d03a'), (.05, .03, .015, '#e8703a', '#f8e8c0'), (.08, .01, .012, '#a05ad0', '#f0a0d0'), (.03, -.035, .009, '#e0c030', '#d0402a'))):
        ball(r, (x, y, r), 'gem'+c, seg=20, rows=14)
        for k in range(3):
            a = k*TAU/3
            tube([(x+r*1.005*math.cos(a+t)*math.sin(t+.3), y+r*1.005*math.sin(a+t)*math.sin(t+.3), r+r*1.005*math.cos(t+.3)) for t in np.linspace(0, 2.5, 9)], [.0004]+[.0016]*7+[.0004], 'gloss'+d, 6, 0)


@asset('play', 'toy-train-wooden', TY, 'nursery railway')
def _():
    for k, (y, c) in enumerate(((-.12, '#d8402a'), (.02, '#3f7fc0'), (.15, '#4a9a4a'))):
        with node(f'car_{k+1}', 0, y, 0):
            box(.06, .11, .016, (0, 0, .02), 'pine', b=.004)
            for s in sides():
                for q in sides():
                    cyl(.017, .01, (s*.034, q*.034, .017), 'paint#e8b030' if k else 'paint#3a3f48', axis='x', seg=22, b=.002); cyl(.004, .012, (s*.034, q*.034, .017), 'pine', axis='x', seg=10)
            if k == 0:
                cyl(.022, .068, (0, -.02, .06), 'paint'+c, axis='y', b=.003); box(.052, .038, .058, (0, .034, .036), 'paint'+c, b=.003); box(.062, .05, .01, (0, .034, .094), 'paint#3a3f48', b=.003); lathe([(0, 0), (.008, 0), (.008, .018), (.014, .032), (0, .032)], (0, -.036, .078), 'paint#e8b030', 18); cyl(.012, .006, (0, -.056, .06), 'paint#e8b030', axis='y')
            elif k == 1:
                [cyl(.018, .036, (0, q*.027, .036), 'pine') for q in sides()]; [cyl(.0185, .01, (0, q*.027, .05), 'paint'+c) for q in sides()]
            else:
                box(.052, .1, .03, (0, 0, .036), 'paint'+c, b=.003); [extr([(-.018, 0), (.018, 0), (0, .03)], .03, (0, q*.027, .066), 'pine') for q in sides()]
            if k:
                rod((0, -.05, .028), (0, -.075, .028), .003, 'steel')


@asset('play', 'slide-playground-tower', TY+' life-sim', 'park climbing frame children')
def _():
    r, b, y = 'gloss#d8402a', 'gloss#3f7fc0', 'gloss#f0c030'
    for x in sides():
        for q in sides():
            cyl(.06, 2.9, (x*.65, q*.65, 0), b); ball(.08, (x*.65, q*.65, 2.92), y)
    box(1.3, 1.3, .08, (0, 0, 1.4), 'rubber#3a3f48'); hip(1.6, 1.6, .7, (0, 0, 2.75), 'gloss#d8402a')
    for s in sides():
        for i in range(6):
            rod((s*.65, -.5+i*.2, 1.48), (s*.65, -.5+i*.2, 2.2), .02, y, seg=8)
        rod((s*.65, -.65, 2.2), (s*.65, .65, 2.2), .03, y); rod((s*.65, -.65, 1.58), (s*.65, .65, 1.58), .03, y)
    P = spline([(0, -.65, 1.5), (0, -1.0, 1.4), (0, -2.3, .5), (0, -2.75, .28), (0, -3.1, .26)], 5)
    n = len(P)
    sheet(lambda u, v: tuple(np.array(P[min(n-1, int(round(v*(n-1))))])+[(u-.5)*.62, 0, .16*(2*u-1)**4]), 14, n-1, r, .03)
    [tube([(x*.31, p[1]+.012, p[2]+.17) for p in P], .034, y, 8, 0) for x in sides()]; [rod((x*.25, -2.75, 0), (x*.25, -2.75, .28), .03, b) for x in sides()]
    for s in sides():
        beam((s*.3, 1.35, 0), (s*.3, .65, 1.48), .05, .09, y, (1, 0, 0))
    for i in range(6):
        t = (i+.5)/6
        box(.6, .16, .04, (0, 1.35-.7*t, 1.48*t), 'rubber#3a3f48')
    tube([(.65, 0, 2.6), (1.0, 0, 2.55), (1.05, 0, 2.3), (1.05, 0, 0)], .03, y, 9)


@asset('play', 'swing-set-double', TY+' walking-sim', 'park playground children')
def _():
    for x in sides():
        for q in sides():
            rod((x*1.7, q*.8, 0), (x*1.5, 0, 2.3), .05, 'gloss#3f9a5a')
        rod((x*1.63, .5, .85), (x*1.63, -.5, .85), .035, 'gloss#3f9a5a')
    cyl(.06, 3.3, (0, 0, 2.3), 'gloss#f0c030', axis='x')
    for k, x in enumerate((-.65, .65)):
        with node(f'swing_{k+1}', x, 0, 2.24, (14 if k else -9, 0, 0)):
            for s in sides():
                torus(.05, .015, (s*.24, 0, .06), 'steel', axis='x', seg=20, seg2=6); chain((s*.24, 0, 0), (s*.24, 0, -1.72), .07, .008)
            sheet(lambda u, v: ((u-.5)*.5, (v-.5)*.2, -1.72-.05*(1-(2*u-1)**2)), 10, 2, 'rubber#d8402a', .03)
    for s in sides():
        for q in sides():
            cyl(.12, .06, (s*1.7, q*.8, 0), 'concrete')


@asset('play', 'seesaw-playground', TY, 'park children teeter')
def _():
    extr([(-.3, 0), (.3, 0), (.08, .5), (-.08, .5)], .3, m='gloss#3f7fc0', plane='yz', b=.02); cyl(.05, .4, (0, 0, .5), 'steel', axis='x')
    with node('plank', 0, 0, .54, (12, 0, 0)):
        box(.24, 3.0, .06, (0, 0, .03), 'gloss#f0c030', b=.02)
        for s in sides():
            box(.34, .36, .05, (0, s*1.28, .09), 'gloss#d8402a', b=.02); tube([(-.18, s*.98, .3), (-.1, s*.98, .34), (.1, s*.98, .34), (.18, s*.98, .3)], .018, 'rubber', 9); rod((0, s*.98, .08), (0, s*.98, .34), .02, 'steel')
    for s in sides():
        torus(.14, .06, (0, s*1.4, .02), 'rubber', axis='x', seg=22, seg2=9, arc_=360)
